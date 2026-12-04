//! What each kind of agent tells Talaria, as `Signal`s: Hermes sessions, terminals that report their
//! status, and Claude Code's hooks, which only add detail to a terminal.

use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use talaria_gateway::{prompt::PromptKind, supervisor::ConnState};
use talaria_rex::{State, Terminal};

use super::{session_key, terminal_key, tool_mood, Doing, End, Mood, Signal};
use crate::{
    app::AppState,
    session::SessionView,
    terminals::{RexView, TerminalActivity},
    transcript::{Row, ToolState, TurnEnd},
};

/// A session's signal, or None while its connection is down (what it shows could be stale).
pub fn session_signal(
    state: &AppState,
    profile: &str,
    session_id: &str,
    character: &str,
) -> Option<Signal> {
    if !matches!(state.conn, Some(ConnState::Connected { .. })) {
        return None;
    }
    let (doing, failures) = match state.open.get(session_id) {
        // A view is empty until its snapshot arrives: the list knows better.
        Some(v) if v.resumed => (view_doing(v), tool_failures(v)),
        _ if state
            .sessions
            .iter()
            .any(|r| r.session_id == session_id && r.running) =>
        {
            (Doing::Work(Mood::Working), 0)
        }
        _ => (Doing::Rest(End::Complete), 0),
    };
    let on_screen = state.looking_at(session_id);
    Some(Signal {
        key: session_key(profile, session_id),
        character: character.to_owned(),
        doing,
        failures,
        // A failure counts as seen only by looking at it.
        seen: on_screen || (doing != Doing::Rest(End::Failed) && !state.unseen_reply(session_id)),
        on_screen,
    })
}

fn view_doing(v: &SessionView) -> Doing {
    if let Some(p) = v.prompts.first() {
        return Doing::NeedsYou(match p.kind {
            PromptKind::Approval => Mood::Approval,
            PromptKind::Clarify => Mood::Question,
        });
    }
    if !v.running {
        return Doing::Rest(match v.transcript.last_end {
            Some(TurnEnd::Failed) => End::Failed,
            Some(TurnEnd::Interrupted) => End::Interrupted,
            _ => End::Complete,
        });
    }
    if v.compacting {
        return Doing::Work(Mood::Compacting);
    }
    // The newest running tool, else whether it is writing its reply.
    for row in v.transcript.rows.iter().rev() {
        match row {
            Row::User { .. } => break,
            Row::Tool {
                name,
                state: ToolState::Running,
                ..
            } => return Doing::Work(tool_mood(name)),
            _ => {}
        }
    }
    Doing::Work(match v.transcript.rows.last() {
        Some(Row::Assistant { open: true, .. }) => Mood::Replying,
        _ => Mood::Thinking,
    })
}

fn tool_failures(v: &SessionView) -> u32 {
    let mut n = 0;
    for row in v.transcript.rows.iter().rev() {
        match row {
            Row::User { .. } => break,
            Row::Tool {
                state: ToolState::Done,
                failed,
                ..
            } => {
                if !failed {
                    break;
                }
                n += 1;
            }
            _ => {}
        }
    }
    n
}

/// One hook call from Claude Code: names only, never what a tool was given or said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentEvent {
    /// The pane it runs in: `TALARIA_PANE` or `REX_BLOCK`.
    pub terminal: String,
    pub session: String,
    pub event: String,
    #[serde(default)]
    pub tool: Option<String>,
    /// From a subagent, not the agent itself.
    #[serde(default)]
    pub subagent: bool,
    /// When the hook started, in milliseconds: they run in the background and can arrive out of order.
    pub at_ms: u64,
}

struct Agent {
    session: String,
    doing: Doing,
    failures: u32,
    at_ms: u64,
    heard: Instant,
}

/// What Claude Code's hooks last said, by pane.
#[derive(Default)]
pub struct Agents(HashMap<String, Agent>);

/// With no status from the terminal itself, hooks are believed this long after the last one.
const SILENCE: Duration = Duration::from_secs(600);

const FORGET: Duration = Duration::from_secs(24 * 3600);

impl Agents {
    pub fn hear(&mut self, e: &AgentEvent, now: Instant) {
        let fresh = |a: &Agent| now.saturating_duration_since(a.heard) < SILENCE;
        if let Some(a) = self.0.get(&e.terminal) {
            // Another Claude run by this one (as a command, say) does not speak for it.
            let busy = !matches!(a.doing, Doing::Rest(_)) && fresh(a);
            if (a.session != e.session && busy) || (a.session == e.session && e.at_ms < a.at_ms) {
                return;
            }
        }
        if e.event == "SessionEnd" {
            self.0.remove(&e.terminal);
            return;
        }
        // One long command can be silent for hours; a closed terminal's agent must not stay for ever.
        self.0.retain(|_, a| {
            let working = !matches!(a.doing, Doing::Rest(_));
            fresh(a) || (working && now.saturating_duration_since(a.heard) < FORGET)
        });
        let a = self.0.entry(e.terminal.clone()).or_insert(Agent {
            session: e.session.clone(),
            doing: Doing::Rest(End::Quiet),
            failures: 0,
            at_ms: 0,
            heard: now,
        });
        if a.session != e.session {
            (a.session, a.failures) = (e.session.clone(), 0);
        }
        (a.at_ms, a.heard) = (e.at_ms, now);
        let tool = e.tool.as_deref().unwrap_or("");
        if e.subagent {
            // A background subagent may go on after the turn ended.
            if matches!(a.doing, Doing::Work(_)) {
                a.doing = Doing::Work(Mood::Delegating);
            }
            return;
        }
        a.doing = match e.event.as_str() {
            "SessionStart" => Doing::Rest(End::Quiet),
            "UserPromptSubmit" => {
                a.failures = 0;
                Doing::Work(Mood::Thinking)
            }
            "PreToolUse" if tool == "AskUserQuestion" => Doing::NeedsYou(Mood::Question),
            "PreToolUse" if tool == "ExitPlanMode" => Doing::NeedsYou(Mood::Approval),
            "PreToolUse" => Doing::Work(tool_mood(tool)),
            "PostToolUse" => {
                a.failures = 0;
                Doing::Work(Mood::Thinking)
            }
            "PostToolUseFailure" => {
                a.failures += 1;
                Doing::Work(Mood::Thinking)
            }
            "PermissionRequest" => Doing::NeedsYou(Mood::Approval),
            "PreCompact" => Doing::Work(Mood::Compacting),
            "PostCompact" => Doing::Work(Mood::Thinking),
            "SubagentStart" => Doing::Work(Mood::Delegating),
            "Stop" => Doing::Rest(End::Complete),
            "StopFailure" => Doing::Rest(End::Failed),
            _ => a.doing,
        };
    }

    fn of(&self, t: &Terminal) -> Option<&Agent> {
        std::iter::once(&t.block_id)
            .chain(&t.panes)
            .filter_map(|id| self.0.get(id))
            .max_by_key(|a| a.heard)
    }
}

/// A terminal's signal. Its own status decides working, waiting or done; hooks say what kind of work,
/// since Claude Code sends none when it is interrupted.
pub fn terminal_signal(
    rex: &RexView,
    agents: &Agents,
    t: &Terminal,
    character: &str,
    on_screen: bool,
    now: Instant,
) -> Signal {
    let status = t.status();
    let agent = agents.of(t);
    let hooked = agent.map(|a| a.doing);
    let doing = if t.reports() {
        match (status.state, hooked) {
            (State::Working, Some(Doing::Work(m))) => Doing::Work(m),
            (State::Working, _) => Doing::Work(Mood::Working),
            (State::Blocked, _) => Doing::NeedsYou(match (status.kind.as_deref(), hooked) {
                (Some("question"), _) => Mood::Question,
                (Some("auth"), _) => Mood::SignIn,
                (None, Some(Doing::NeedsYou(m))) => m,
                _ => Mood::Approval,
            }),
            (State::Error, _) => Doing::Rest(End::Failed),
            (State::Done, _) => Doing::Rest(End::Complete),
            (State::Idle, Some(Doing::Rest(end))) => Doing::Rest(end),
            (State::Idle, _) => Doing::Rest(End::Quiet),
        }
    } else {
        match agent {
            Some(a) if now.saturating_duration_since(a.heard) < SILENCE => a.doing,
            _ => Doing::Rest(End::Quiet),
        }
    };
    Signal {
        key: terminal_key(&t.block_id),
        character: character.to_owned(),
        doing,
        failures: agent.map_or(0, |a| a.failures),
        seen: on_screen || (t.reports() && rex.activity(t) == TerminalActivity::Idle),
        on_screen,
    }
}
