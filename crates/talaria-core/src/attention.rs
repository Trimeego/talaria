//! What needs the user across every profile: the Dock badge count, the menu-bar list, and which
//! prompts are new enough to notify about. gpui-free; the app turns it into macOS calls.

use std::collections::HashSet;

use talaria_gateway::prompt::PromptKind;

use crate::{app::AppState, session::Activity};

/// One open prompt (an approval or a question) waiting on the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub profile: String,
    pub session_id: String,
    pub title: String,
    pub prompt_id: String,
    pub kind: PromptKind,
    /// The command to approve, or the question asked. Shown in a notification.
    pub text: String,
}

/// A session doing something, for the menu-bar list. `Activity::Idle` here means it finished a
/// turn the user has not looked at yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Busy {
    pub profile: String,
    pub session_id: String,
    pub title: String,
    pub activity: Activity,
}

impl Busy {
    /// Finished a turn the user has not looked at.
    pub fn unseen(&self) -> bool {
        self.activity == Activity::Idle
    }
}

fn title_of(st: &AppState, id: &str) -> String {
    st.open
        .get(id)
        .and_then(|v| v.title.clone())
        .or_else(|| {
            st.sessions
                .iter()
                .find(|r| r.session_id == id)
                .map(|r| r.title.clone())
        })
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "Untitled".into())
}

/// Every open prompt in every profile, in a stable order (profile, then session, then prompt).
pub fn waiting<'a>(states: impl IntoIterator<Item = &'a AppState>) -> Vec<Waiting> {
    let mut out = Vec::new();
    for st in states {
        for (id, v) in &st.open {
            for p in &v.prompts {
                let text = match p.kind {
                    PromptKind::Approval => p.command.clone().or_else(|| p.description.clone()),
                    PromptKind::Clarify => p.question.clone(),
                }
                .unwrap_or_default();
                out.push(Waiting {
                    profile: st.profile.clone(),
                    session_id: id.clone(),
                    title: title_of(st, id),
                    prompt_id: p.prompt.prompt_id.clone(),
                    kind: p.kind,
                    text,
                });
            }
        }
    }
    out.sort_by(|a, b| {
        (&a.profile, &a.session_id, &a.prompt_id).cmp(&(&b.profile, &b.session_id, &b.prompt_id))
    });
    out
}

/// Sessions working, failed, or finished with a reply the user has not seen (as `Idle`); not
/// waiting: those are in `waiting`. For the menu-bar list and the badge.
pub fn busy<'a>(states: impl IntoIterator<Item = &'a AppState>) -> Vec<Busy> {
    let mut out = Vec::new();
    for st in states {
        for (id, title, a) in st.status_items() {
            let unseen = a == Activity::Idle && st.unseen_reply(&id);
            if matches!(a, Activity::Working | Activity::Error) || unseen {
                out.push(Busy {
                    profile: st.profile.clone(),
                    session_id: id,
                    title: if title.is_empty() {
                        "Untitled".into()
                    } else {
                        title
                    },
                    activity: a,
                });
            }
        }
    }
    out.sort_by(|a, b| (&a.profile, &a.title).cmp(&(&b.profile, &b.title)));
    out
}

/// The badge text: how many sessions and terminals wait on the user or finished with something
/// they have not seen, or nothing.
/// `signins` counts open sign-in requests (ADR 0022).
pub fn badge(
    waiting: &[Waiting],
    busy: &[Busy],
    terminals: &[TerminalItem],
    signins: usize,
) -> Option<String> {
    let sessions: HashSet<(&str, &str)> = waiting
        .iter()
        .map(|w| (w.profile.as_str(), w.session_id.as_str()))
        .chain(
            busy.iter()
                .filter(|b| b.unseen())
                .map(|b| (b.profile.as_str(), b.session_id.as_str())),
        )
        .collect();
    let n = sessions.len() + terminals.iter().filter(|t| t.calls()).count() + signins;
    (n > 0).then(|| n.to_string())
}

/// A Rex terminal with something to say, for the badge, the menu bar, notifications and the status
/// socket (ADR 0010). It never carries the program's message: these surfaces show on the lock screen
/// and in screen shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalItem {
    pub block_id: String,
    /// "Claude Code · Kraft": the program (or tab) and its project (or folder).
    pub label: String,
    pub activity: crate::terminals::TerminalActivity,
    /// When the deciding status was reported: a new report notifies again.
    pub updated_at: String,
}

impl TerminalItem {
    pub fn waiting(&self) -> bool {
        matches!(
            self.activity,
            crate::terminals::TerminalActivity::NeedsYou(_)
        )
    }

    /// Waiting on the user, or finished with something they have not seen: counted on the badge.
    pub fn calls(&self) -> bool {
        self.waiting() || self.activity == crate::terminals::TerminalActivity::Finished
    }
}

/// Every terminal, labelled with the project it belongs to among `projects` (the profile on screen,
/// when it is on this Mac) or else its folder's name.
pub fn terminals(
    rex: &crate::terminals::RexView,
    projects: &[crate::projects::ProjectSummary],
    profile: &str,
) -> Vec<TerminalItem> {
    let owner = crate::terminals::assign(&rex.terminals, projects, |p| {
        crate::terminals::session_key(profile, p).and_then(|k| rex.sessions.get(&k).cloned())
    });
    rex.terminals
        .list
        .iter()
        .map(|t| {
            let place = owner
                .get(&t.block_id)
                .and_then(|id| projects.iter().find(|p| &p.id == id && !p.is_home))
                .map(|p| p.name.clone())
                .or_else(|| {
                    t.cwd
                        .as_deref()
                        .and_then(|c| c.trim_end_matches('/').rsplit('/').next())
                        .filter(|n| !n.is_empty())
                        .map(str::to_owned)
                });
            let name = rex.name_of(t);
            TerminalItem {
                block_id: t.block_id.clone(),
                label: match place {
                    Some(p) => format!("{name} · {p}"),
                    None => name,
                },
                activity: rex.activity(t),
                updated_at: t.status().updated_at,
            }
        })
        .collect()
}

/// Remembers which terminal waits and unseen finishes were already notified about (by terminal and
/// report time).
#[derive(Debug, Default)]
pub struct TerminalsSeen(HashSet<(String, String)>);

impl TerminalsSeen {
    /// Terminals that started waiting, or finished unseen, since the last call.
    pub fn new_since(&mut self, now: &[TerminalItem]) -> Vec<TerminalItem> {
        let waiting: Vec<&TerminalItem> = now.iter().filter(|t| t.calls()).collect();
        let key = |t: &TerminalItem| (t.block_id.clone(), t.updated_at.clone());
        let fresh = waiting
            .iter()
            .filter(|t| !self.0.contains(&key(t)))
            .map(|t| (*t).clone())
            .collect();
        self.0 = waiting.iter().map(|t| key(t)).collect();
        fresh
    }
}

/// Remembers which unseen replies were already notified about, so each finish notifies once. A
/// session that was looked at and finishes again notifies again.
#[derive(Debug, Default)]
pub struct RepliesSeen(HashSet<(String, String)>);

impl RepliesSeen {
    /// The sessions in `busy` newly holding a reply the user has not seen.
    pub fn new_since(&mut self, busy: &[Busy]) -> Vec<Busy> {
        let unseen: Vec<&Busy> = busy.iter().filter(|b| b.unseen()).collect();
        let key = |b: &Busy| (b.profile.clone(), b.session_id.clone());
        let fresh = unseen
            .iter()
            .filter(|b| !self.0.contains(&key(b)))
            .map(|b| (*b).clone())
            .collect();
        self.0 = unseen.iter().map(|b| key(b)).collect();
        fresh
    }
}

/// Remembers which prompts were already seen, so each is notified about once.
#[derive(Debug, Default)]
pub struct Seen(HashSet<(String, String, String)>);

impl Seen {
    /// The prompts in `now` not seen before. Prompts that went away are forgotten, so a prompt id
    /// that comes back (a new turn reusing it) notifies again.
    pub fn new_since(&mut self, now: &[Waiting]) -> Vec<Waiting> {
        let key = |w: &Waiting| (w.profile.clone(), w.session_id.clone(), w.prompt_id.clone());
        let current: HashSet<_> = now.iter().map(key).collect();
        let fresh = now
            .iter()
            .filter(|w| !self.0.contains(&key(w)))
            .cloned()
            .collect();
        self.0 = current;
        fresh
    }
}

/// Remembers each tool's last state (ADR 0021 amendment), so a banner goes out only when a tool's
/// summary turns bad (from fine or working, or from one bad state to the other), at most once per
/// tool every `ALERT_GAP_SECS`. The first state seen for a tool sets the baseline: it is on the
/// dot, so a tool already failing when Talaria starts does not banner each launch. A tool whose
/// state went away (its server stopped) starts a new baseline.
#[derive(Debug, Default)]
pub struct ToolAlerts {
    last: std::collections::HashMap<std::path::PathBuf, crate::mcp_app::Summary>,
    alerted: std::collections::HashMap<std::path::PathBuf, f64>,
}

impl ToolAlerts {
    /// The roots to banner about now (seconds since the epoch).
    pub fn new_since(
        &mut self,
        now: &std::collections::BTreeMap<std::path::PathBuf, crate::mcp_app::Summary>,
        at: f64,
    ) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        for (root, s) in now {
            let before = self.last.insert(root.clone(), *s);
            let turned = before.is_some_and(|b| b != *s) && s.bad();
            let quiet = self
                .alerted
                .get(root)
                .is_none_or(|t| at - t >= crate::mcp_app::ALERT_GAP_SECS);
            if turned && quiet {
                self.alerted.insert(root.clone(), at);
                out.push(root.clone());
            }
        }
        self.last.retain(|r, _| now.contains_key(r));
        out
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use talaria_gateway::{rpc::EventFrame, supervisor::Msg};

    use super::*;

    #[test]
    fn tool_alerts_only_on_a_turn_for_the_worse_and_not_too_often() {
        use crate::mcp_app::{Summary as S, ALERT_GAP_SECS as GAP};
        use std::collections::BTreeMap;
        let r = std::path::PathBuf::from("/w/kraft");
        let at = |s: S| BTreeMap::from([(r.clone(), s)]);
        let mut a = ToolAlerts::default();
        // The first state is the baseline, even a bad one.
        assert!(a.new_since(&at(S::Failed), 0.).is_empty());
        assert!(a.new_since(&at(S::Ok), 10.).is_empty());
        assert_eq!(a.new_since(&at(S::Failed), 20.), vec![r.clone()]);
        // Unchanged: nothing more.
        assert!(a.new_since(&at(S::Failed), 30.).is_empty());
        // A flapping tool banners once per gap.
        assert!(a.new_since(&at(S::Ok), 40.).is_empty());
        assert!(a.new_since(&at(S::Attention), 50.).is_empty());
        assert!(a.new_since(&at(S::Ok), 60.).is_empty());
        assert_eq!(a.new_since(&at(S::Failed), 20. + GAP), vec![r.clone()]);
        // Gone (server stopped) and back bad: a new baseline, no banner.
        assert!(a.new_since(&BTreeMap::new(), 30. + GAP * 3.).is_empty());
        assert!(a.new_since(&at(S::Failed), 40. + GAP * 3.).is_empty());
        // Working is never a banner.
        assert!(a.new_since(&at(S::Working), 50. + GAP * 4.).is_empty());
    }

    fn ask(st: &mut AppState, session: &str, prompt: &str, command: &str) {
        let _ = st.apply(Msg::Event {
            frame: EventFrame {
                kind: "approval.request".into(),
                payload: json!({ "prompt_id": prompt, "command": command, "choices": ["once", "deny"] }),
                session_id: Some(session.into()),
                seq: None,
                replay_epoch: None,
                authority_epoch: None,
                execution_generation: Some(1),
                admission_id: None,
            },
            replayed: false,
        });
    }

    #[test]
    fn prompts_across_profiles_count_sessions_and_notify_once_each() {
        let mut a = AppState::for_profile("default");
        let mut b = AppState::for_profile("work");
        ask(&mut a, "s1", "p1", "rm -rf build");
        ask(&mut a, "s1", "p2", "git push");
        ask(&mut b, "w1", "q1", "send_email");
        let w = waiting([&a, &b]);
        assert_eq!(w.len(), 3);
        assert_eq!(
            badge(&w, &[], &[], 0).as_deref(),
            Some("2"),
            "two sessions, three prompts"
        );
        assert_eq!(w[0].text, "rm -rf build");
        assert_eq!(w[2].profile, "work");

        let mut seen = Seen::default();
        assert_eq!(seen.new_since(&w).len(), 3);
        assert!(seen.new_since(&w).is_empty(), "nothing new the second time");
        ask(&mut b, "w1", "q2", "delete_file");
        let fresh = seen.new_since(&waiting([&a, &b]));
        assert_eq!(fresh.len(), 1);
        assert_eq!(fresh[0].prompt_id, "q2");
        assert_eq!(badge(&[], &[], &[], 1).as_deref(), Some("1"));
        assert_eq!(badge(&[], &[], &[], 0), None);
    }

    #[test]
    fn unseen_replies_and_finished_terminals_count_on_the_badge() {
        let mut a = AppState::for_profile("default");
        a.unseen.insert("s1".into());
        a.session_mut("s1").title = Some("Refactor".into());
        ask(&mut a, "s2", "p1", "rm -rf build");
        let b = busy([&a]);
        assert_eq!(b.len(), 1);
        assert!(b[0].unseen() && b[0].title == "Refactor");
        let mut rex = crate::terminals::RexView::default();
        rex.set(talaria_rex::Terminals::default()); // primed: later finishes are news
        let mut t = talaria_rex::Terminal::new("block:1", "session:1");
        t.set_records(&json!({ "records": [{ "id": "", "state": "done",
            "effective_app": "claude-code", "updated_at": "1" }] }));
        rex.set(talaria_rex::Terminals { list: vec![t] });
        let items = terminals(&rex, &[], "default");
        assert_eq!(
            items[0].activity,
            crate::terminals::TerminalActivity::Finished
        );
        assert_eq!(
            badge(&waiting([&a]), &b, &items, 0).as_deref(),
            Some("3"),
            "a question, an unseen reply and a finished terminal"
        );
        let mut replies = RepliesSeen::default();
        assert_eq!(replies.new_since(&b).len(), 1);
        assert!(replies.new_since(&b).is_empty(), "once per finish");
        assert!(replies.new_since(&[]).is_empty());
        assert_eq!(replies.new_since(&b).len(), 1, "seen, then finished again");
        let mut seen = TerminalsSeen::default();
        assert_eq!(
            seen.new_since(&items).len(),
            1,
            "a terminal that finished notifies"
        );
        rex.mark_seen("block:1");
        assert_eq!(
            badge(&waiting([&a]), &b, &terminals(&rex, &[], "default"), 0).as_deref(),
            Some("2")
        );
    }

    #[test]
    fn a_waiting_terminal_counts_notifies_once_and_names_no_message() {
        let mut rex = crate::terminals::RexView::default();
        let mut t = talaria_rex::Terminal::new("block:1", "session:1");
        t.cwd = Some("/w/kraft/src".into());
        t.set_records(
            &json!({ "records": [{ "id": "", "state": "blocked", "kind": "question",
            "effective_app": "claude-code", "msg": "Deploy to prod?", "updated_at": "1" }] }),
        );
        let mut quiet = talaria_rex::Terminal::new("block:2", "session:1");
        quiet.cwd = Some("/elsewhere/notes".into());
        rex.set(talaria_rex::Terminals {
            list: vec![t.clone(), quiet],
        });
        let projects = crate::projects::parse_tree(
            &json!({ "projects": [{ "id": "p_k", "label": "Kraft", "path": "/w/kraft" }] }),
        )
        .0;
        let items = terminals(&rex, &projects, "default");
        assert_eq!(items[0].label, "Claude Code · Kraft");
        assert_eq!(
            items[1].label, "Terminal · notes",
            "no project: the folder's name"
        );
        assert!(
            items.iter().all(|i| !i.label.contains("Deploy")),
            "never the message"
        );
        assert_eq!(badge(&[], &[], &items, 0).as_deref(), Some("1"));

        let mut seen = TerminalsSeen::default();
        assert_eq!(seen.new_since(&items).len(), 1);
        assert!(seen.new_since(&items).is_empty(), "once");
        t.set_records(
            &json!({ "records": [{ "id": "", "state": "blocked", "kind": "question",
            "effective_app": "claude-code", "updated_at": "2" }] }),
        );
        rex.set(talaria_rex::Terminals { list: vec![t] });
        let again = terminals(&rex, &projects, "default");
        assert_eq!(seen.new_since(&again).len(), 1, "a new wait notifies again");
    }
}
