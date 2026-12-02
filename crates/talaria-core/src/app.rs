//! Whole-app state: connection, session list and the open sessions. The UI reads it and dispatches
//! gateway messages and user actions into it; nothing here touches the network.

use std::collections::HashMap;

use talaria_gateway::supervisor::{ConnState, Msg};
use talaria_protocol::types::CanonicalSessionListRow;

use crate::session::{Activity, SessionView};

/// One row of the sidebar.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRow {
    /// Durable id: what resume, mutate and delete address.
    pub session_id: String,
    pub title: String,
    pub preview: Option<String>,
    pub model: Option<String>,
    pub cwd: Option<String>,
    pub running: bool,
    pub pinned: bool,
    pub last_active_at: Option<f64>,
    pub message_count: i64,
    pub source: Option<String>,
}

/// Sources that are not conversations the user started: scheduled tasks, editor wakes, kanban workers,
/// one-shot runs, subagents and tool-spawned sessions. Hermes Desktop keeps these out of Recents.
const BACKGROUND_SOURCES: &[&str] = &["acp", "cron", "kanban", "oneshot", "subagent", "tool"];

impl SessionRow {
    pub fn is_scheduled(&self) -> bool {
        self.source.as_deref() == Some("cron")
    }

    /// Whether the row belongs in the Recents sidebar.
    pub fn is_recent(&self) -> bool {
        !self
            .source
            .as_deref()
            .is_some_and(|s| BACKGROUND_SOURCES.contains(&s))
    }
}

impl From<&CanonicalSessionListRow> for SessionRow {
    fn from(r: &CanonicalSessionListRow) -> Self {
        Self {
            session_id: r.session_id.clone(),
            title: r.title.clone(),
            preview: r.preview.clone(),
            model: r.model.clone(),
            cwd: r.cwd.clone(),
            running: r.running,
            pinned: r.pinned.unwrap_or(false),
            last_active_at: r.last_active_at,
            message_count: r.message_count,
            source: r.source.clone(),
        }
    }
}

/// Sidebar groups. A session appears in the first that fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// Waiting on an approval or a question: the one thing that needs the user.
    NeedsYou,
    Pinned,
    Recents,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub conn: Option<ConnState>,
    /// Sidebar order: pinned first, then most recently active.
    pub sessions: Vec<SessionRow>,
    /// Scheduled-task sessions the last refresh returned. Not shown in Recents; for a Scheduled view.
    pub scheduled: Vec<SessionRow>,
    /// Sessions only the hidden listing returns: archived (or otherwise hidden) by the user.
    pub archived: Vec<SessionRow>,
    pub show_archived: bool,
    pub open: HashMap<String, SessionView>,
    pub selected: Option<String>,
    /// Composer drafts by session, kept while the user looks at another one.
    pub drafts: HashMap<String, String>,
    list_generation: u64,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a list refresh and returns its generation. Only the newest refresh's result is applied.
    pub fn begin_list_refresh(&mut self) -> u64 {
        self.list_generation += 1;
        self.list_generation
    }

    /// Merges a list response. A response from an older refresh is dropped. Local running/title state
    /// of an open session wins over a list row that may be older than the events already applied.
    pub fn apply_list(&mut self, generation: u64, rows: &[CanonicalSessionListRow]) -> bool {
        self.apply_lists(generation, rows, &[], &[])
    }

    /// Merges the gateway's three views of sessions: those it holds live, its stored history, and
    /// stored history including hidden rows. The live and stored sets do not overlap on a real
    /// gateway, so Recents is their union. Rows only the hidden listing returns are the archived ones.
    pub fn apply_lists(
        &mut self,
        generation: u64,
        live: &[CanonicalSessionListRow],
        stored: &[CanonicalSessionListRow],
        stored_with_hidden: &[CanonicalSessionListRow],
    ) -> bool {
        if generation != self.list_generation {
            return false;
        }
        let mut seen: std::collections::HashSet<&str> =
            live.iter().map(|r| r.session_id.as_str()).collect();
        let mut all: Vec<SessionRow> = live.iter().map(SessionRow::from).collect();
        for r in stored {
            if seen.insert(r.session_id.as_str()) {
                all.push(SessionRow::from(r));
            }
        }
        let visible: std::collections::HashSet<&str> = seen;
        self.archived = stored_with_hidden
            .iter()
            .filter(|r| !visible.contains(r.session_id.as_str()))
            .map(SessionRow::from)
            .collect();
        self.scheduled = all.iter().filter(|r| r.is_scheduled()).cloned().collect();
        let mut next: Vec<SessionRow> = all.into_iter().filter(SessionRow::is_recent).collect();
        for r in &mut next {
            if let Some(v) = self.open.get(&r.session_id) {
                r.running = v.running;
                if let Some(t) = &v.title {
                    r.title = t.clone();
                }
            }
        }
        // Keep an open session the list did not return (limit, filter) rather than losing it.
        for (id, v) in &self.open {
            if !next.iter().any(|r| &r.session_id == id) {
                if let Some(old) = self.sessions.iter().find(|r| &r.session_id == id) {
                    next.push(old.clone());
                } else {
                    next.push(SessionRow {
                        session_id: id.clone(),
                        title: v.title.clone().unwrap_or_default(),
                        preview: None,
                        model: v.model.clone(),
                        cwd: None,
                        running: v.running,
                        pinned: false,
                        last_active_at: None,
                        message_count: 0,
                        source: None,
                    });
                }
            }
        }
        next.sort_by(|a, b| {
            b.pinned.cmp(&a.pinned).then(
                b.last_active_at
                    .partial_cmp(&a.last_active_at)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
        });
        self.sessions = next;
        true
    }

    /// Messages still to be (re)sent in any session. Persisted so a force-quit cannot lose or duplicate one.
    pub fn unsent_intents(&self) -> Vec<talaria_gateway::prompt::PromptIntent> {
        let mut v: Vec<_> = self
            .open
            .values()
            .flat_map(|s| s.unsettled_intents())
            .collect();
        v.sort_by(|a, b| a.input_id.cmp(&b.input_id));
        v
    }

    pub fn set_draft(&mut self, session_id: &str, text: &str) {
        if text.is_empty() {
            self.drafts.remove(session_id);
        } else {
            self.drafts.insert(session_id.to_owned(), text.to_owned());
        }
    }

    pub fn persisted(&self) -> crate::store::Persisted {
        crate::store::Persisted {
            unsent: self.unsent_intents().iter().map(Into::into).collect(),
            drafts: self
                .drafts
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        }
    }

    /// What a session is doing. Only sessions opened in this window can be known to be waiting for
    /// input or to have failed; the list says only whether one is running.
    pub fn activity_of(&self, row: &SessionRow) -> Activity {
        match self.open.get(&row.session_id) {
            Some(v) => v.activity(),
            None if row.running => Activity::Working,
            None => Activity::Idle,
        }
    }

    /// The sidebar, grouped: sessions that need the user first, then pinned, then the rest.
    pub fn sidebar_sections(&self) -> Vec<(Section, Vec<(SessionRow, Activity)>)> {
        let mut needs = Vec::new();
        let mut pinned = Vec::new();
        let mut recents = Vec::new();
        for r in &self.sessions {
            let a = self.activity_of(r);
            let item = (r.clone(), a);
            if a == Activity::NeedsInput {
                needs.push(item);
            } else if r.pinned {
                pinned.push(item);
            } else {
                recents.push(item);
            }
        }
        [
            (Section::NeedsYou, needs),
            (Section::Pinned, pinned),
            (Section::Recents, recents),
        ]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect()
    }

    pub fn session_mut(&mut self, session_id: &str) -> &mut SessionView {
        self.open
            .entry(session_id.to_owned())
            .or_insert_with(|| SessionView::new(session_id))
    }

    pub fn select(&mut self, session_id: &str) {
        self.session_mut(session_id);
        self.selected = Some(session_id.to_owned());
    }

    pub fn selected_view(&self) -> Option<&SessionView> {
        self.selected.as_ref().and_then(|id| self.open.get(id))
    }

    /// Applies one supervisor message. A server request is not handled here: it carries a one-shot
    /// responder that the gateway layer must answer.
    pub fn apply(&mut self, msg: Msg) -> Option<talaria_gateway::rpc::ServerRequest> {
        match msg {
            Msg::State(s) => self.conn = Some(s),
            Msg::Event { frame, .. } => {
                if let Some(id) = frame.session_id.clone() {
                    let v = self.session_mut(&id);
                    v.apply_event(&frame);
                    let running = v.running;
                    let title = v.title.clone();
                    if let Some(row) = self.sessions.iter_mut().find(|r| r.session_id == id) {
                        row.running = running;
                        if let Some(t) = title {
                            row.title = t;
                        }
                    }
                }
            }
            Msg::Snapshot {
                session_id,
                snapshot,
                reason,
            } => {
                self.session_mut(&session_id)
                    .apply_snapshot(&snapshot, Some(reason));
            }
            Msg::SessionGone { session_id } => {
                self.open.remove(&session_id);
                self.sessions.retain(|r| r.session_id != session_id);
                if self.selected.as_deref() == Some(session_id.as_str()) {
                    self.selected = None;
                }
            }
            Msg::ServerRequest(r) => return Some(r),
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn row(id: &str, title: &str, active: f64, pinned: bool) -> CanonicalSessionListRow {
        serde_json::from_value(json!({
            "session_id": id, "id": id, "title": title, "source": "tui", "started_at": 1.0,
            "message_count": 2, "running": false, "last_active_at": active, "pinned": pinned
        }))
        .unwrap()
    }

    #[test]
    fn unsent_messages_across_sessions_are_collected_and_drafts_drop_when_empty() {
        let mut a = AppState::new();
        let i1 = a.session_mut("a").submit("one", false);
        let i2 = a.session_mut("b").submit("two", false);
        let ids: Vec<String> = a.unsent_intents().into_iter().map(|i| i.input_id).collect();
        assert!(ids.contains(&i1.input_id) && ids.contains(&i2.input_id));
        a.set_draft("a", "typing");
        assert_eq!(a.persisted().drafts["a"], "typing");
        a.set_draft("a", "");
        assert!(a.persisted().drafts.is_empty());
    }

    #[test]
    fn the_list_sorts_pinned_first_then_most_recent() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        a.apply_list(
            g,
            &[
                row("a", "A", 1.0, false),
                row("b", "B", 9.0, false),
                row("c", "C", 0.5, true),
            ],
        );
        let ids: Vec<&str> = a.sessions.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
    }

    #[test]
    fn recents_is_live_plus_stored_and_archived_is_what_only_the_hidden_list_adds() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        let live = [row("l1", "Live", 5.0, false)];
        let stored = [
            row("s1", "Stored", 4.0, false),
            row("l1", "Live (dup)", 5.0, false),
        ];
        let hidden = [
            row("s1", "Stored", 4.0, false),
            row("old", "Archived one", 1.0, false),
        ];
        assert!(a.apply_lists(g, &live, &stored, &hidden));
        let ids: Vec<&str> = a.sessions.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(ids, ["l1", "s1"], "a session in both lists appears once");
        assert_eq!(a.sessions[0].title, "Live", "the live row wins");
        assert_eq!(a.archived.len(), 1);
        assert_eq!(a.archived[0].session_id, "old");
    }

    #[test]
    fn scheduled_and_background_sessions_stay_out_of_recents() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        let with_source = |id: &str, src: &str| {
            let mut r = row(id, id, 1.0, false);
            r.source = Some(src.to_owned());
            r
        };
        a.apply_list(
            g,
            &[
                with_source("chat", "tui"),
                with_source("nightly", "cron"),
                with_source("editor", "acp"),
                with_source("worker", "kanban"),
                with_source("tg", "telegram"),
            ],
        );
        let ids: Vec<&str> = a.sessions.iter().map(|r| r.session_id.as_str()).collect();
        assert_eq!(
            ids,
            ["chat", "tg"],
            "a messaging session is still shown until it has its own section"
        );
        assert_eq!(a.scheduled.len(), 1);
        assert_eq!(a.scheduled[0].session_id, "nightly");
    }

    #[test]
    fn the_sidebar_groups_by_what_needs_the_user() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        a.apply_list(
            g,
            &[
                row("idle", "Idle", 1.0, false),
                row("pin", "Pin", 2.0, true),
                row("ask", "Ask", 3.0, false),
            ],
        );
        // "ask" is open and waiting on an approval.
        let req = talaria_gateway::rpc::EventFrame {
            kind: "approval.request".into(),
            payload: json!({ "prompt_id": "p", "command": "ls", "choices": ["once", "deny"] }),
            session_id: Some("ask".into()),
            seq: None,
            replay_epoch: None,
            authority_epoch: None,
            execution_generation: Some(1),
            admission_id: None,
        };
        a.apply(Msg::Event {
            frame: req,
            replayed: false,
        });
        let sections = a.sidebar_sections();
        let kinds: Vec<Section> = sections.iter().map(|(k, _)| *k).collect();
        assert_eq!(
            kinds,
            [Section::NeedsYou, Section::Pinned, Section::Recents]
        );
        assert_eq!(sections[0].1[0].0.session_id, "ask");
        assert_eq!(sections[0].1[0].1, Activity::NeedsInput);
    }

    #[test]
    fn a_failed_open_session_and_a_running_listed_one_show_their_state() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        let mut running = row("run", "Run", 2.0, false);
        running.running = true;
        a.apply_list(g, &[row("bad", "Bad", 1.0, false), running]);
        let bad = a.session_mut("bad");
        bad.apply_event(&talaria_gateway::rpc::EventFrame {
            kind: "message.complete".into(),
            payload: json!({ "status": "error", "error": "boom" }),
            session_id: Some("bad".into()),
            seq: None,
            replay_epoch: None,
            authority_epoch: None,
            execution_generation: None,
            admission_id: None,
        });
        let by_id = |a: &AppState, id: &str| {
            let r = a
                .sessions
                .iter()
                .find(|r| r.session_id == id)
                .unwrap()
                .clone();
            a.activity_of(&r)
        };
        assert_eq!(by_id(&a, "bad"), Activity::Error);
        assert_eq!(by_id(&a, "run"), Activity::Working);
    }

    #[test]
    fn an_out_of_order_list_response_is_dropped() {
        let mut a = AppState::new();
        let old = a.begin_list_refresh();
        let new = a.begin_list_refresh();
        assert!(a.apply_list(new, &[row("n", "New", 2.0, false)]));
        assert!(!a.apply_list(old, &[row("o", "Old", 1.0, false)]));
        assert_eq!(a.sessions.len(), 1);
        assert_eq!(a.sessions[0].session_id, "n");
    }

    #[test]
    fn a_refresh_keeps_live_title_and_running_of_an_open_session() {
        let mut a = AppState::new();
        a.select("a");
        {
            let v = a.session_mut("a");
            v.title = Some("Live title".into());
            v.running = true;
        }
        let g = a.begin_list_refresh();
        a.apply_list(g, &[row("a", "Stale title", 1.0, false)]);
        assert_eq!(a.sessions[0].title, "Live title");
        assert!(a.sessions[0].running);
    }

    #[test]
    fn an_open_session_missing_from_the_list_is_kept() {
        let mut a = AppState::new();
        a.select("hidden");
        let g = a.begin_list_refresh();
        a.apply_list(g, &[row("a", "A", 1.0, false)]);
        assert!(a.sessions.iter().any(|r| r.session_id == "hidden"));
    }

    #[test]
    fn a_gone_session_leaves_the_list_and_deselects() {
        let mut a = AppState::new();
        a.select("a");
        let g = a.begin_list_refresh();
        a.apply_list(g, &[row("a", "A", 1.0, false)]);
        assert!(a
            .apply(Msg::SessionGone {
                session_id: "a".into()
            })
            .is_none());
        assert!(a.sessions.is_empty() && a.selected.is_none() && a.open.is_empty());
    }

    #[test]
    fn events_route_to_their_session_and_update_the_sidebar_row() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        a.apply_list(g, &[row("a", "A", 1.0, false)]);
        let frame = talaria_gateway::rpc::EventFrame {
            kind: "message.start".into(),
            payload: json!({ "turn_id": "t" }),
            session_id: Some("a".into()),
            seq: None,
            replay_epoch: None,
            authority_epoch: None,
            execution_generation: None,
            admission_id: None,
        };
        a.apply(Msg::Event {
            frame,
            replayed: false,
        });
        assert!(a.sessions[0].running);
        assert!(a.open["a"].running);
    }
}
