//! Rex terminals (ADR 0010): what each terminal is doing, where it is working, and how to reach it.
//!
//! Status comes from the Program Status Protocol (OSC 7501): a program in a terminal reports
//! `idle`, `working`, `done`, `blocked` (with a `kind`) or `error`, per record id. Rex keeps the
//! records and announces changes as `program_status_changed` / `program_status_removed` block events.
//! [`Terminals`] folds them into one [`Status`] per terminal.
//!
//! Privacy: a record's `msg` is the program's own words. It may be shown in the project list but never
//! logged, and never put in notifications, the menu bar or the status socket. Raw event lines are
//! never logged either: the same stream carries clipboard contents.

pub mod cli;

/// Marks a terminal of Talaria's own (ADR 0011) among Rex's block ids, so both kinds share one list.
pub const EMBEDDED_PREFIX: &str = "talaria:";

/// Whether a terminal is one of Talaria's own rather than Rex's.
pub fn is_embedded(block_id: &str) -> bool {
    block_id.starts_with(EMBEDDED_PREFIX)
}

use std::collections::BTreeMap;

use serde_json::Value;

/// What a terminal's program says it is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Idle,
    /// Finished a piece of work the user has not looked at yet.
    Done,
    Working,
    Error,
    /// Waiting for the user.
    Blocked,
}

impl State {
    /// Rex's schema: treat a value you don't know as idle.
    pub fn parse(s: &str) -> Self {
        match s {
            "working" => Self::Working,
            "done" => Self::Done,
            "blocked" => Self::Blocked,
            "error" => Self::Error,
            _ => Self::Idle,
        }
    }
}

/// One status record, as Rex reports it.
#[derive(Clone, PartialEq)]
pub struct Record {
    pub state: State,
    /// For `blocked`: `permission`, `question` or `auth`. An unknown value is dropped.
    pub kind: Option<String>,
    pub msg: Option<String>,
    /// The reporting program (`effective_app`: its own name or its nearest parent's).
    pub app: Option<String>,
    pub updated_at: String,
}

impl Record {
    pub fn from_json(v: &Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
        Some(Self {
            state: State::parse(v.get("state")?.as_str()?),
            kind: s("kind").filter(|k| matches!(k.as_str(), "permission" | "question" | "auth")),
            msg: s("msg").filter(|m| !m.is_empty()),
            app: s("effective_app").or_else(|| s("app")),
            updated_at: s("updated_at").unwrap_or_default(),
        })
    }
}

/// One terminal's folded status: its most pressing record.
#[derive(Clone, PartialEq)]
pub struct Status {
    pub state: State,
    pub kind: Option<String>,
    pub msg: Option<String>,
    pub app: Option<String>,
    /// When the deciding record was reported; with the block id, what "seen" remembers.
    pub updated_at: String,
}

// `msg` is the program's own words: Debug output (which can end up in a log) leaves it out.
impl std::fmt::Debug for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Record")
            .field("state", &self.state)
            .field("kind", &self.kind)
            .field("msg", &self.msg.as_ref().map(|_| "…"))
            .field("app", &self.app)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl std::fmt::Debug for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Status")
            .field("state", &self.state)
            .field("kind", &self.kind)
            .field("msg", &self.msg.as_ref().map(|_| "…"))
            .field("app", &self.app)
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

/// A Rex terminal pane.
#[derive(Debug, Clone, PartialEq)]
pub struct Terminal {
    pub block_id: String,
    pub session_id: String,
    pub window_id: Option<String>,
    /// The Rex session's name (Talaria names a project's session after the project).
    pub session_label: String,
    /// The pane's label, or its tab's: a name the user or Talaria gave it.
    pub title: String,
    /// The title the shell sets as it runs (`user@host:path`, the running command). It can hold a
    /// command line, so it never names the terminal outside the window: not in notifications, the
    /// menu bar or the status socket.
    pub live_title: Option<String>,
    /// The working folder its shell last reported, as a plain path.
    pub cwd: Option<String>,
    /// The panes of one of Talaria's own terminals, by host id, oldest first (ADR 0012). Empty for
    /// Rex's terminals; one entry for an unsplit one.
    pub panes: Vec<String>,
    records: BTreeMap<String, Record>,
}

impl Terminal {
    pub fn new(block_id: &str, session_id: &str) -> Self {
        Self {
            block_id: block_id.to_owned(),
            session_id: session_id.to_owned(),
            window_id: None,
            session_label: String::new(),
            title: String::new(),
            live_title: None,
            cwd: None,
            panes: Vec::new(),
            records: BTreeMap::new(),
        }
    }

    /// Replaces all records with what `program_status` returned.
    pub fn set_records(&mut self, v: &Value) {
        self.records = v
            .get("records")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|r| {
                let id = r.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
                Some((id, Record::from_json(r)?))
            })
            .collect();
    }

    /// Replaces all records, keyed by record id (for terminals that are not Rex's).
    pub fn replace_records(&mut self, records: BTreeMap<String, Record>) {
        self.records = records;
    }

    /// Whether a program here has reported its status (an idle one counts).
    pub fn reports(&self) -> bool {
        !self.records.is_empty()
    }

    /// Blocked beats error beats working beats done beats idle; among equals, the newest report.
    pub fn status(&self) -> Status {
        let top = self
            .records
            .values()
            .max_by(|a, b| a.state.cmp(&b.state).then(a.updated_at.cmp(&b.updated_at)));
        let app = top
            .and_then(|r| r.app.clone())
            .or_else(|| self.records.values().find_map(|r| r.app.clone()));
        match top {
            Some(r) => Status {
                state: r.state,
                kind: r.kind.clone(),
                msg: r.msg.clone(),
                app,
                updated_at: r.updated_at.clone(),
            },
            None => Status {
                state: State::Idle,
                kind: None,
                msg: None,
                app: None,
                updated_at: String::new(),
            },
        }
    }

    /// The name to show anywhere: the program when one reports itself (claude-code), else the pane's
    /// or tab's label. Never the shell's live title.
    pub fn display_name(&self) -> String {
        self.status()
            .app
            .filter(|a| !a.is_empty())
            .unwrap_or_else(|| self.title.clone())
    }
}

/// A Rex event that matters to Talaria, from one `rex events --all --json` line.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// One record changed.
    Status {
        block: String,
        id: String,
        record: Record,
    },
    /// Records went away (the program cleared them, exited, the shell showed a prompt, …).
    Removed { block: String, ids: Vec<String> },
    /// A terminal's shell reported a new working folder (OSC 7).
    Cwd { block: String, path: String },
    /// The shell set a new title (often the running command: kept apart, see `live_title`).
    Title { block: String, title: String },
    /// Sessions, windows or blocks came or went: list again.
    Structure,
    /// The event stream (re)connected: events may have been missed, so read every terminal afresh.
    Resync,
}

impl Event {
    pub fn parse(line: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(line).ok()?;
        // Sessions coming and going are top-level events; everything inside one is a session_event.
        match v.get("type")?.as_str()? {
            "session_event" => {}
            "session_created" | "session_destroyed" => return Some(Self::Structure),
            _ => return None,
        }
        let ev = v.get("payload")?.get("event")?;
        let p = ev.get("payload")?;
        match ev.get("type")?.as_str()? {
            "block_event" => {
                let block = p.get("block_id")?.as_str()?.to_owned();
                let inner = p.get("payload");
                match p.get("name")?.as_str()? {
                    "program_status_changed" => {
                        let inner = inner?;
                        Some(Self::Status {
                            block,
                            id: inner.get("id")?.as_str()?.to_owned(),
                            record: Record::from_json(inner.get("record")?)?,
                        })
                    }
                    "program_status_removed" => Some(Self::Removed {
                        block,
                        ids: inner?
                            .get("ids")?
                            .as_array()?
                            .iter()
                            .filter_map(|i| i.as_str().map(str::to_owned))
                            .collect(),
                    }),
                    "pwd_changed" => Some(Self::Cwd {
                        block,
                        path: path_from_file_url(inner?.get("pwd")?.as_str()?)?,
                    }),
                    "title_changed" => Some(Self::Title {
                        block,
                        title: inner?.get("title")?.as_str()?.to_owned(),
                    }),
                    "child_exited" => Some(Self::Structure),
                    _ => None,
                }
            }
            "block_created" | "block_closed" | "window_created" | "window_closed" => {
                Some(Self::Structure)
            }
            _ => None,
        }
    }
}

/// Every terminal Rex has, kept current from events.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Terminals {
    pub list: Vec<Terminal>,
}

impl Terminals {
    pub fn get_mut(&mut self, block: &str) -> Option<&mut Terminal> {
        self.list.iter_mut().find(|t| t.block_id == block)
    }

    /// Applies one event; true when something shown changed. Applying the same event twice is
    /// harmless (Rex can deliver one twice).
    pub fn apply(&mut self, ev: &Event) -> bool {
        match ev {
            Event::Status { block, id, record } => match self.get_mut(block) {
                Some(t) if t.records.get(id) != Some(record) => {
                    // An older report arriving late does not undo a newer one.
                    if t.records
                        .get(id)
                        .is_some_and(|r| r.updated_at > record.updated_at)
                    {
                        return false;
                    }
                    t.records.insert(id.clone(), record.clone());
                    true
                }
                _ => false,
            },
            Event::Removed { block, ids } => match self.get_mut(block) {
                Some(t) => {
                    let before = t.records.len();
                    // Removing a record removes everything beneath it too (id `a` takes `a/b`).
                    t.records.retain(|k, _| {
                        !ids.iter()
                            .any(|i| i.is_empty() || k == i || k.starts_with(&format!("{i}/")))
                    });
                    t.records.len() != before
                }
                None => false,
            },
            Event::Cwd { block, path } => match self.get_mut(block) {
                Some(t) if t.cwd.as_deref() != Some(path.as_str()) => {
                    t.cwd = Some(path.clone());
                    true
                }
                _ => false,
            },
            Event::Title { block, title } => match self.get_mut(block) {
                Some(t) if t.live_title.as_deref() != Some(title.as_str()) => {
                    t.live_title = Some(title.clone());
                    true
                }
                _ => false,
            },
            Event::Structure | Event::Resync => false,
        }
    }
}

/// A `pwd` answer's `file://host/path` as a plain path (percent escapes decoded).
pub fn path_from_file_url(url: &str) -> Option<String> {
    let rest = url.strip_prefix("file://")?;
    let path = &rest[rest.find('/')?..];
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(b) = u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).ok()?, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).ok()
}

/// macOS gives some folders two names (`/var/…` is `/private/var/…`); compare by the long one.
fn normalize(p: &str) -> String {
    let p = p.trim_end_matches('/');
    for short in ["/var", "/tmp", "/etc"] {
        if p == short || p.starts_with(&format!("{short}/")) {
            return format!("/private{p}");
        }
    }
    p.to_owned()
}

/// Whether `cwd` is `folder` or inside it.
pub fn is_under(cwd: &str, folder: &str) -> bool {
    let (c, f) = (normalize(cwd), normalize(folder));
    !f.is_empty() && (c == f || c.starts_with(&format!("{f}/")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rec(state: &str, at: &str) -> Value {
        json!({ "state": state, "app": "claude-code", "effective_app": "claude-code", "updated_at": at })
    }

    #[test]
    fn the_most_pressing_record_decides() {
        let mut t = Terminal::new("b1", "s1");
        t.set_records(&json!({ "records": [
            rec("working", "2026-12-02T10:00:00Z"),
            { "id": "build", "state": "done", "updated_at": "2026-12-02T10:01:00Z" },
            { "id": "agent", "state": "blocked", "kind": "permission", "msg": "Run rm?",
              "effective_app": "claude-code", "updated_at": "2026-12-02T09:00:00Z" },
        ]}));
        let s = t.status();
        assert_eq!(s.state, State::Blocked);
        assert_eq!(s.kind.as_deref(), Some("permission"));
        assert_eq!(s.app.as_deref(), Some("claude-code"));
        assert_eq!(t.display_name(), "claude-code");
        t.set_records(&json!({ "records": [] }));
        assert_eq!(t.status().state, State::Idle);
        assert_eq!(State::parse("mystery"), State::Idle, "unknown means idle");
        let odd = Record::from_json(&json!({ "state": "blocked", "kind": "telepathy" })).unwrap();
        assert_eq!(odd.kind, None, "an unknown kind is dropped");
    }

    // Shaped like the lines `rex events --all --json` printed in a probe.
    fn line(block: &str, name: &str, payload: Value) -> String {
        json!({ "type": "session_event", "payload": { "session_id": "session:1", "event": {
            "type": "block_event", "payload": { "block_id": block,
            "creator_name": "com.superlogical.terminal", "name": name, "payload": payload } } } })
        .to_string()
    }

    #[test]
    fn events_update_one_terminal_and_twice_is_once() {
        let mut ts = Terminals {
            list: vec![Terminal::new("b1", "s1")],
        };
        let working = Event::parse(&line(
            "b1",
            "program_status_changed",
            json!({ "id": "", "record": { "state": "working", "effective_app": "probe", "msg": "building",
                     "updated_at": "2026-12-02T09:54:27Z" } }),
        ))
        .expect("a status event");
        assert!(ts.apply(&working));
        assert!(!ts.apply(&working), "the duplicate changes nothing");
        assert_eq!(ts.list[0].status().state, State::Working);
        assert_eq!(ts.list[0].status().msg.as_deref(), Some("building"));
        let stale = Event::parse(&line(
            "b1",
            "program_status_changed",
            json!({ "id": "", "record": { "state": "idle", "updated_at": "2026-12-02T09:00:00Z" } }),
        ))
        .unwrap();
        assert!(
            !ts.apply(&stale),
            "an older report does not undo a newer one"
        );
        let child = Event::Status {
            block: "b1".into(),
            id: "build/test".into(),
            record: Record::from_json(&json!({ "state": "error", "updated_at": "z" })).unwrap(),
        };
        ts.apply(&child);
        assert_eq!(ts.list[0].status().state, State::Error);
        let removed = Event::parse(&line(
            "b1",
            "program_status_removed",
            json!({ "ids": ["build"], "reason": "clear" }),
        ))
        .unwrap();
        assert!(ts.apply(&removed));
        assert_eq!(
            ts.list[0].status().state,
            State::Working,
            "build/test went with build"
        );
        let all = Event::Removed {
            block: "b1".into(),
            ids: vec![String::new()],
        };
        ts.apply(&all);
        assert_eq!(ts.list[0].status().state, State::Idle);
        let cd = Event::parse(&line(
            "b1",
            "pwd_changed",
            json!({ "pwd": "file://host.local/Users/me/kraft", "owner": { "pid": 1, "name": "zsh" } }),
        ))
        .unwrap();
        assert!(ts.apply(&cd));
        assert!(!ts.apply(&cd));
        assert_eq!(ts.list[0].cwd.as_deref(), Some("/Users/me/kraft"));
        ts.list[0].title = "shell".into();
        ts.list[0].records.clear();
        let titled = Event::parse(&line(
            "b1",
            "title_changed",
            json!({ "title": "deploy --token abc" }),
        ))
        .unwrap();
        assert!(ts.apply(&titled));
        assert_eq!(
            ts.list[0].display_name(),
            "shell",
            "a command line in the title never names the terminal"
        );
        assert_eq!(
            Event::parse(&line("b1", "process_changed", json!({}))),
            None
        );
        let created = json!({ "type": "session_event", "payload": { "session_id": "s", "event": {
            "type": "window_created", "payload": { "window_id": "w", "label": "Probe" } } } });
        assert_eq!(Event::parse(&created.to_string()), Some(Event::Structure));
        // Names seen in a probe: sessions are top-level; a tab closing is window_closed + block_closed.
        let gone = json!({ "type": "session_destroyed", "payload": { "session_id": "s" } });
        assert_eq!(Event::parse(&gone.to_string()), Some(Event::Structure));
        let view = json!({ "type": "session_event", "payload": { "session_id": "s", "event": {
            "type": "session_view_changed", "payload": {} } } });
        assert_eq!(
            Event::parse(&view.to_string()),
            None,
            "focus moves are not structure"
        );
        let r =
            Record::from_json(&json!({ "state": "blocked", "msg": "rm -rf secrets?" })).unwrap();
        assert!(
            !format!("{r:?}").contains("secrets"),
            "Debug leaves the message out"
        );
        let clipboard = line("b1", "clipboard_written", json!({ "text": "secret" }));
        assert_eq!(Event::parse(&clipboard), None, "nothing Talaria uses");
        assert_eq!(Event::parse("not json"), None);
    }

    #[test]
    fn folders_match_across_macos_aliases() {
        assert_eq!(
            path_from_file_url("file://lab.local/Users/me/My%20Code/kraft").as_deref(),
            Some("/Users/me/My Code/kraft")
        );
        assert_eq!(path_from_file_url("http://x/y"), None);
        assert!(is_under("/Users/me/code/kraft/src", "/Users/me/code/kraft"));
        assert!(is_under("/Users/me/code/kraft", "/Users/me/code/kraft/"));
        assert!(!is_under(
            "/Users/me/code/kraft-web",
            "/Users/me/code/kraft"
        ));
        assert!(is_under("/private/var/folders/x/kraft", "/var/folders/x"));
        assert!(!is_under("/anything", ""));
    }
}
