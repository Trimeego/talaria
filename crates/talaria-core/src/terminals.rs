//! Rex terminals in projects (ADR 0010): which project and lane each terminal belongs to, and what its
//! Rex status means in Talaria's words. Terminals are this Mac's, so they show for local profiles only.

use std::collections::HashMap;

use talaria_rex::{is_under, State, Terminal, Terminals};

use crate::projects::{ProjectDetail, ProjectSummary};

/// A terminal's state, in the same terms as a Hermes session's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalActivity {
    Idle,
    /// Finished something the user has not opened since.
    Finished,
    Working,
    /// Waiting for the user: `kind` is Rex's (`permission`, `question`, `auth`).
    NeedsYou(Option<Wait>),
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    Permission,
    Question,
    Auth,
}

impl TerminalActivity {
    /// The second line under a terminal, as a session's would read. Never the program's message here:
    /// callers that may show it (the project list) add it themselves.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Idle => "",
            Self::Finished => "Finished · not seen yet",
            Self::Working => "Working…",
            Self::NeedsYou(Some(Wait::Permission)) => "Needs your approval",
            Self::NeedsYou(Some(Wait::Auth)) => "Needs you to sign in",
            Self::NeedsYou(_) => "Waiting for your answer",
            Self::Failed => "Failed",
        }
    }
}

/// Where new terminals open (ADR 0011). Remembered with the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerminalBackend {
    /// In Talaria's own terminals. "auto" was an earlier, short-lived default.
    #[default]
    #[serde(alias = "auto")]
    Embedded,
    /// In Rex, when it is installed (otherwise in Talaria).
    Rex,
}

impl TerminalBackend {
    pub fn label(self) -> &'static str {
        match self {
            Self::Embedded => "Terminals open in Talaria",
            Self::Rex => "Terminals open in Rex",
        }
    }
}

/// What Talaria knows of its terminals: Rex's and its own, in one list (ids of its own carry
/// [`talaria_rex::EMBEDDED_PREFIX`]).
#[derive(Debug, Clone, Default)]
pub struct RexView {
    /// None until Talaria has looked; false when there is no `rex` on this Mac.
    pub available: Option<bool>,
    pub terminals: Terminals,
    /// Why the last list or terminal action failed.
    pub error: Option<String>,
    /// Why the last split failed, shown in the terminal's header until the next split.
    pub pane_error: Option<String>,
    /// The Rex session each project's new terminals open in, by [`session_key`].
    pub sessions: std::collections::BTreeMap<String, String>,
    /// The names the user gave terminals, by block id (saved by Talaria; Rex and the host never
    /// see them). One wins over the program's own name everywhere the terminal is named.
    pub names: std::collections::BTreeMap<String, String>,
    /// Per terminal, the report time of a `done` the user has seen.
    seen: HashMap<String, String>,
    primed: bool,
    primed_embedded: bool,
}

impl RexView {
    /// Takes a fresh list. On the first one, anything already `done` counts as seen: Talaria was not
    /// running when it finished, and a wall of "Finished" on launch would mean nothing.
    pub fn set(&mut self, ts: Terminals) {
        let first = !std::mem::replace(&mut self.primed, true);
        self.replace(ts, first, false);
        self.available = Some(true);
        self.error = None;
    }

    /// Takes a fresh list of Talaria's own terminals, keeping Rex's. The first list after launch is
    /// primed like Rex's: what finished while Talaria was closed is not news.
    pub fn set_embedded(&mut self, ts: Terminals) {
        let first = !std::mem::replace(&mut self.primed_embedded, true);
        self.replace(ts, first, true);
    }

    /// Replaces one kind of terminal (embedded or Rex's) with `ts`, keeping the other.
    fn replace(&mut self, ts: Terminals, prime: bool, embedded: bool) {
        if prime {
            for t in &ts.list {
                let s = t.status();
                if s.state == State::Done {
                    self.seen.insert(t.block_id.clone(), s.updated_at);
                }
            }
        }
        let mut list: Vec<Terminal> = std::mem::take(&mut self.terminals.list)
            .into_iter()
            .filter(|t| talaria_rex::is_embedded(&t.block_id) != embedded)
            .collect();
        list.extend(ts.list);
        self.seen
            .retain(|b, _| list.iter().any(|t| &t.block_id == b));
        self.terminals = Terminals { list };
    }

    /// Whether Talaria's own terminals have been listed (or found not running) since launch.
    pub fn embedded_known(&self) -> bool {
        self.primed_embedded
    }

    pub fn get(&self, block: &str) -> Option<&Terminal> {
        self.terminals.list.iter().find(|t| t.block_id == block)
    }

    /// Gives a terminal the user's name, or with None its own back; true when that changed.
    pub fn set_name(&mut self, block: &str, name: Option<String>) -> bool {
        match name {
            Some(n) => self.names.insert(block.to_owned(), n.clone()) != Some(n),
            None => self.names.remove(block).is_some(),
        }
    }

    /// The name to show for `t`: the user's, else [`display_name`].
    pub fn name_of(&self, t: &Terminal) -> String {
        self.names
            .get(&t.block_id)
            .cloned()
            .unwrap_or_else(|| display_name(t))
    }

    /// Opening a terminal from Talaria counts as seeing what it finished.
    pub fn mark_seen(&mut self, block: &str) {
        if let Some(t) = self.get(block) {
            let at = t.status().updated_at;
            self.seen.insert(block.to_owned(), at);
        }
    }

    pub fn activity(&self, t: &Terminal) -> TerminalActivity {
        let s = t.status();
        match s.state {
            State::Idle => TerminalActivity::Idle,
            State::Done if self.seen.get(&t.block_id) == Some(&s.updated_at) => {
                TerminalActivity::Idle
            }
            State::Done => TerminalActivity::Finished,
            State::Working => TerminalActivity::Working,
            State::Error => TerminalActivity::Failed,
            State::Blocked => TerminalActivity::NeedsYou(match s.kind.as_deref() {
                Some("permission") => Some(Wait::Permission),
                Some("question") => Some(Wait::Question),
                Some("auth") => Some(Wait::Auth),
                _ => None,
            }),
        }
    }
}

/// Whether a folder is too broad to own terminals: the filesystem root, `/Users`, a home folder, or
/// anything above them. A folder group Hermes made for sessions started in the home folder would
/// otherwise take every terminal on the Mac.
pub(crate) fn too_broad(folder: &str) -> bool {
    let parts: Vec<&str> = folder.split('/').filter(|c| !c.is_empty()).collect();
    match parts.as_slice() {
        [] | [_] => true,
        [top, _] => matches!(*top, "Users" | "home"),
        _ => false,
    }
}

/// A terminal's project: the one whose folder holds its working folder most closely (Home, and any
/// folder at or above a home folder, never claims terminals), or else the project whose Rex session it
/// is in. One of Talaria's own that none claims goes to Home, so it always has a place in the list
/// (Rex's stay in Rex). Returns project id per terminal block.
pub fn assign(
    terminals: &Terminals,
    projects: &[ProjectSummary],
    rex_session_of: impl Fn(&ProjectSummary) -> Option<String>,
) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for t in &terminals.list {
        let by_folder = t.cwd.as_deref().and_then(|cwd| {
            projects
                .iter()
                .filter(|p| !p.is_home)
                .flat_map(|p| p.folders.iter().map(move |f| (p, f)))
                .filter(|(_, f)| !too_broad(f) && is_under(cwd, f))
                .max_by_key(|(_, f)| f.len())
                .map(|(p, _)| p.id.clone())
        });
        let by_session = || {
            projects
                .iter()
                .find(|p| rex_session_of(p).as_deref() == Some(t.session_id.as_str()))
                .map(|p| p.id.clone())
        };
        let home = || {
            projects
                .iter()
                .find(|p| p.is_home && talaria_rex::is_embedded(&t.block_id))
                .map(|p| p.id.clone())
        };
        if let Some(id) = by_folder.or_else(by_session).or_else(home) {
            out.insert(t.block_id.clone(), id);
        }
    }
    out
}

/// Inside a project: the lane (by id) whose folder holds the terminal most closely, if any.
pub fn lane_of(detail: &ProjectDetail, t: &Terminal) -> Option<String> {
    let cwd = t.cwd.as_deref()?;
    detail
        .repos
        .iter()
        .flat_map(|r| r.lanes.iter())
        .filter_map(|l| l.path.as_deref().map(|p| (l, p)))
        .filter(|(_, p)| is_under(cwd, p))
        .max_by_key(|(_, p)| p.len())
        .map(|(l, _)| l.id.clone())
}

/// The key a project's Rex session is remembered by: its profile and primary folder (a folder group's
/// id changes when it is adopted as a project; its folder does not).
pub fn session_key(profile: &str, p: &ProjectSummary) -> Option<String> {
    let folder = p
        .path
        .as_deref()
        .or(p.folders.first().map(String::as_str))?;
    Some(format!("{profile}\n{folder}"))
}

/// The longest name a user may give a terminal, in characters.
pub const NAME_MAX: usize = 64;

/// A name the user typed for a terminal, made plain: runs of spaces become one, control characters
/// go, and it is cut to [`NAME_MAX`]. None when nothing is left (the terminal goes back to its own
/// name).
pub fn clean_name(typed: &str) -> Option<String> {
    let words: Vec<&str> = typed
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect();
    let joined: String = words.join(" ").chars().take(NAME_MAX).collect();
    let name = joined.trim_end().to_owned();
    (!name.is_empty()).then_some(name)
}

/// The name a terminal calls itself: Claude Code by its name, otherwise what Rex calls it. Use
/// [`RexView::name_of`] to show one, so the user's name wins.
pub fn display_name(t: &Terminal) -> String {
    match t.display_name().as_str() {
        "claude-code" | "claude" => "Claude Code".to_owned(),
        "codex" => "Codex".to_owned(),
        "" => "Terminal".to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_users_name_is_plain_and_wins_over_the_programs() {
        assert_eq!(
            clean_name("  build \t  logs\n"),
            Some("build logs".to_owned())
        );
        assert_eq!(clean_name("a\u{7}b"), Some("a b".to_owned()));
        assert_eq!(clean_name(" \t "), None);
        assert_eq!(
            clean_name(&"é".repeat(90)).unwrap().chars().count(),
            NAME_MAX
        );
        let mut v = RexView::default();
        let t = Terminal::new("talaria:a-1", "s");
        assert_eq!(v.name_of(&t), "Terminal");
        assert!(v.set_name("talaria:a-1", Some("Server".into())));
        assert!(!v.set_name("talaria:a-1", Some("Server".into())));
        assert_eq!(v.name_of(&t), "Server");
        assert_eq!(display_name(&t), "Terminal");
        assert!(v.set_name("talaria:a-1", None));
        assert!(!v.set_name("talaria:a-1", None));
        assert_eq!(v.name_of(&t), "Terminal");
    }

    #[test]
    fn rex_and_embedded_lists_replace_only_their_own_and_the_setting_picks_a_backend() {
        let mut v = RexView::default();
        v.set(Terminals {
            list: vec![term("block:r", "s", "/w", "idle", "1")],
        });
        v.set_embedded(Terminals {
            list: vec![term("talaria:a-1", "talaria", "/w", "done", "1")],
        });
        assert_eq!(v.terminals.list.len(), 2);
        let e = v.get("talaria:a-1").unwrap().clone();
        assert_eq!(
            v.activity(&e),
            TerminalActivity::Idle,
            "done before launch is not news"
        );
        v.set(Terminals::default());
        assert_eq!(v.terminals.list.len(), 1, "a Rex list keeps Talaria's own");
        v.set_embedded(Terminals {
            list: vec![term("talaria:a-1", "talaria", "/w", "done", "2")],
        });
        let e = v.get("talaria:a-1").unwrap().clone();
        assert_eq!(v.activity(&e), TerminalActivity::Finished);
        v.set_embedded(Terminals::default());
        assert!(v.terminals.list.is_empty());

        use TerminalBackend as B;
        let prefs: crate::projects::ViewPrefs = serde_json::from_str("{}").unwrap();
        assert_eq!(
            prefs.terminals,
            B::Embedded,
            "older state files open terminals in Talaria"
        );
        for (saved, want) in [
            ("auto", B::Embedded),
            ("embedded", B::Embedded),
            ("rex", B::Rex),
        ] {
            let json = format!(r#"{{"terminals":"{saved}"}}"#);
            let prefs: crate::projects::ViewPrefs = serde_json::from_str(&json).unwrap();
            assert_eq!(prefs.terminals, want, "{saved}");
        }
    }

    fn term(block: &str, session: &str, cwd: &str, state: &str, at: &str) -> Terminal {
        let mut t = Terminal::new(block, session);
        t.cwd = Some(cwd.to_owned());
        t.set_records(&json!({ "records": [
            { "id": "", "state": state, "kind": "permission", "effective_app": "claude-code", "updated_at": at }
        ]}));
        t
    }

    fn projects() -> Vec<ProjectSummary> {
        let tree = json!({ "projects": [
            { "id": "p_k", "label": "Kraft", "path": "/w/kraft", "folders": [{ "path": "/w/kraft" }, { "path": "/w/kraft-docs" }] },
            { "id": "p_w", "label": "Kraft web", "path": "/w/kraft/web" },
            { "id": "__no_project__", "label": "Home", "isNoProject": true, "path": "/Users/me", "sessionCount": 1 },
            { "id": "/Users/me", "label": "me", "isAuto": true, "path": "/Users/me", "sessionCount": 2 },
        ]});
        crate::projects::parse_tree(&tree).0
    }

    #[test]
    fn a_terminal_goes_to_the_closest_project_folder() {
        let ts = Terminals {
            list: vec![
                term("b1", "s9", "/w/kraft/src", "idle", "1"),
                term("b2", "s9", "/w/kraft/web/app", "idle", "1"),
                term("b3", "s9", "/w/kraft-docs", "idle", "1"),
                term("b4", "s9", "/Users/me/notes", "idle", "1"),
                term("b5", "s_kraft", "/elsewhere", "idle", "1"),
                term("talaria:b6", "talaria", "/Users/me", "idle", "1"),
                term("talaria:b7", "talaria", "/w/kraft", "idle", "1"),
            ],
        };
        let ps = projects();
        let stored = |p: &ProjectSummary| (p.id == "p_k").then(|| "s_kraft".to_owned());
        let a = assign(&ts, &ps, stored);
        assert_eq!(a.get("b1").map(String::as_str), Some("p_k"));
        assert_eq!(
            a.get("b2").map(String::as_str),
            Some("p_w"),
            "the closer folder wins"
        );
        assert_eq!(
            a.get("b3").map(String::as_str),
            Some("p_k"),
            "any of its folders"
        );
        assert_eq!(
            a.get("b4"),
            None,
            "neither Home nor a group for the home folder claims it"
        );
        assert_eq!(
            a.get("b5").map(String::as_str),
            Some("p_k"),
            "its Rex session"
        );
        assert_eq!(
            a.get("talaria:b6").map(String::as_str),
            Some("__no_project__"),
            "Talaria's own are never without a place"
        );
        assert_eq!(a.get("talaria:b7").map(String::as_str), Some("p_k"));
        assert_eq!(
            session_key("default", ps.iter().find(|p| p.id == "p_k").unwrap()).as_deref(),
            Some("default\n/w/kraft")
        );
    }

    #[test]
    fn rex_states_read_as_session_states_and_done_is_seen_once() {
        let mut v = RexView::default();
        v.set(Terminals {
            list: vec![
                term("old", "s", "/w", "done", "1"),
                term("ask", "s", "/w", "blocked", "1"),
            ],
        });
        let old = v.get("old").unwrap().clone();
        assert_eq!(
            v.activity(&old),
            TerminalActivity::Idle,
            "done before launch is not news"
        );
        let ask = v.get("ask").unwrap().clone();
        assert_eq!(
            v.activity(&ask),
            TerminalActivity::NeedsYou(Some(Wait::Permission))
        );
        assert_eq!(v.activity(&ask).label(), "Needs your approval");

        let fresh = term("old", "s", "/w", "done", "2");
        v.set(Terminals {
            list: vec![fresh.clone()],
        });
        assert_eq!(
            v.activity(&fresh),
            TerminalActivity::Finished,
            "a newer done is news"
        );
        v.mark_seen("old");
        assert_eq!(v.activity(&fresh), TerminalActivity::Idle);
        assert_eq!(display_name(&fresh), "Claude Code");
    }
}
