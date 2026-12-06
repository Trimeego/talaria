//! Talaria on the phone (ADR 0019): which phones may connect, what they may ask, and what they are told.
//! A phone is another view of the running app: it never talks to Hermes, and it can ask only for what
//! [`Ask`] lists. Nothing here is logged: it holds prompts, transcripts and pairing secrets. gpui-free.

use std::{collections::HashMap, hash::Hasher};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use talaria_gateway::{
    prompt::{PromptKind, PromptRef},
    supervisor::ConnState,
};

use crate::{
    app::{AppState, SessionRow},
    attention,
    projects::{folder_owner, ProjectSummary},
    session::{Activity, SessionView},
    terminals::{RexView, TerminalActivity},
    transcript::{Delivery, Row, ToolState},
};

/// What both sides speak. Additions need no bump: each side skips what it does not know.
pub const VERSION: u32 = 1;
/// The longest line either side accepts: a photo in base64, with room around it.
pub const MAX_LINE: usize = 24 * 1024 * 1024;
/// The largest photo or file a phone may send.
pub const MAX_FILE: usize = 16 * 1024 * 1024;
/// The largest message a phone may send.
pub const MAX_TEXT: usize = 64 * 1024;
/// How long a pairing code works.
pub const CODE_SECONDS: u64 = 300;
/// What a phone hears once it was removed.
pub const NOT_PAIRED: &str = "This phone is not paired with your Mac.";
/// Rows of a conversation a phone is sent (the latest).
pub const ROWS: usize = 200;

// ----- pairing ----------------------------------------------------------------------------------------

/// A paired phone. Its token is kept only as a hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
    hash: String,
    /// Seconds since 1970.
    pub added: u64,
}

/// What is saved (`phone.json`, owner-only).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// "Available on the go": paired phones can connect, and the Mac stays awake while plugged in.
    pub enabled: bool,
    pub devices: Vec<Device>,
}

/// The code a phone scans: one use, [`CODE_SECONDS`]. Never written to disk.
#[derive(Clone, PartialEq, Eq)]
pub struct Code {
    secret: String,
    expires: u64,
}

impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Code(..)")
    }
}

fn secret() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("the system's random numbers");
    b.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash(s: &str) -> String {
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Code {
    pub fn new(now: u64) -> Self {
        Self {
            secret: secret(),
            expires: now + CODE_SECONDS,
        }
    }

    pub fn live(&self, now: u64) -> bool {
        now < self.expires
    }

    /// What the picture says: where this Mac is on the tailnet, and the secret.
    pub fn text(&self, address: &str) -> String {
        json!({ "a": address, "s": self.secret }).to_string()
    }
}

/// A phone's first line.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct Hello {
    pub v: u32,
    pub pair: Option<String>,
    pub token: Option<String>,
    /// The phone's name, when pairing.
    pub name: String,
    /// One of Talaria's terminals, by pane id: this connection carries it and nothing else.
    pub terminal: Option<String>,
    pub cols: u16,
    pub rows: u16,
}

/// Who a phone is, and its new token when it has just paired.
#[derive(Debug, PartialEq, Eq)]
pub struct Admitted {
    pub device: String,
    pub token: Option<String>,
}

impl Config {
    pub fn parse(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }

    /// Lets a phone in by its token, or pairs it by the code on screen, which is then spent.
    pub fn admit(
        &mut self,
        h: &Hello,
        code: &mut Option<Code>,
        now: u64,
    ) -> Result<Admitted, &'static str> {
        if h.v > VERSION {
            return Err("Update Talaria on your Mac to use this version of the phone app.");
        }
        if let Some(s) = h.pair.as_deref() {
            let good = code
                .as_ref()
                .is_some_and(|c| c.live(now) && hash(&c.secret) == hash(s));
            if !good {
                return Err("That code has been used or has expired. Show a new one on your Mac.");
            }
            *code = None;
            let (id, token) = (secret()[..16].to_owned(), secret());
            let name: String = h
                .name
                .chars()
                .filter(|c| !c.is_control())
                .take(40)
                .collect();
            self.devices.push(Device {
                id: id.clone(),
                name: if name.trim().is_empty() {
                    "iPhone".into()
                } else {
                    name.trim().to_owned()
                },
                hash: hash(&token),
                added: now,
            });
            return Ok(Admitted {
                device: id,
                token: Some(token),
            });
        }
        let given = hash(h.token.as_deref().unwrap_or_default());
        self.devices
            .iter()
            .find(|d| d.hash == given)
            .map(|d| Admitted {
                device: d.id.clone(),
                token: None,
            })
            .ok_or(NOT_PAIRED)
    }
}

/// The link's state, as Settings → Phone shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Link {
    #[default]
    Off,
    Starting,
    /// Tailscale wants the user to sign in, at this address (opened on click, never logged).
    SignIn(String),
    /// Phones can connect, at this tailnet address.
    Ready(String),
    Failed(String),
}

#[derive(Debug, Clone, Default)]
pub struct View {
    pub config: Config,
    pub link: Link,
    pub code: Option<Code>,
    /// Phones connected now, by device id.
    pub connected: std::collections::BTreeSet<String>,
}

// ----- what a phone may ask ---------------------------------------------------------------------------

/// A session, and the profile it is in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct At {
    pub p: String,
    pub id: String,
}

/// Everything a phone may ask for. Deliberately short: no keys, installs, settings or removals.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Ask {
    /// Follow this session (none: only the lists).
    Watch {
        at: Option<At>,
    },
    Send {
        at: At,
        text: String,
    },
    /// A new session, in a project's folder when given.
    New {
        p: String,
        #[serde(default)]
        cwd: Option<String>,
        /// On a branch of its own, in a worktree beside the project's folder.
        #[serde(default)]
        branch: Option<String>,
        /// Provider and model; the profile's default when left out.
        #[serde(default)]
        model: Option<(String, String)>,
        text: String,
    },
    Stop {
        at: At,
    },
    /// Answer a question inside its session. `gen` is the one the phone was shown.
    Answer {
        at: At,
        prompt: String,
        #[serde(rename = "gen")]
        generation: i64,
        answer: String,
    },
    /// A photo or file, in base64. A photo joins the session's next message; a file is kept on the Mac
    /// and its path comes back.
    File {
        #[serde(default)]
        at: Option<At>,
        name: String,
        data: String,
    },
    /// A new Talaria terminal in a project's folder.
    Terminal {
        cwd: String,
        #[serde(default)]
        claude: bool,
        #[serde(default)]
        branch: Option<String>,
    },
    /// The models the user chose to offer (Settings → Models).
    Models {
        p: String,
    },
    /// The text on these terminals' screens (their panes' ids), for live tiles.
    Peek {
        panes: Vec<String>,
    },
    Artifact {
        at: At,
    },
    Tasks {
        p: String,
    },
    /// An ESP Buddy character's small face, by the `face` name a listed session or terminal carries.
    Face {
        name: String,
    },
    /// `run`, `pause` or `resume` one scheduled task.
    Task {
        p: String,
        id: String,
        action: String,
    },
    /// Ends one of Talaria's terminals, every pane, by one of its panes. Another Mac only
    /// ([`Ask::for_peer`]): a phone removes nothing.
    End {
        pane: String,
    },
}

impl Ask {
    /// Refuses what the app should never see.
    pub fn check(&self) -> Result<(), &'static str> {
        let id = |s: &str| {
            !s.is_empty()
                && s.len() <= 200
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c))
        };
        let at = |a: &At| crate::machines::is_valid_key(&a.p) && id(&a.id);
        let text = |t: &str| !t.trim().is_empty() && t.len() <= MAX_TEXT;
        let folder = |f: &str| f.starts_with('/') && !f.chars().any(char::is_control);
        let ok = match self {
            Ask::Watch { at: None } => true,
            Ask::Watch { at: Some(a) } | Ask::Stop { at: a } | Ask::Artifact { at: a } => at(a),
            Ask::Face { name } => id(name),
            Ask::Send { at: a, text: t } => at(a) && text(t),
            Ask::New {
                p,
                cwd,
                branch,
                text: t,
                ..
            } => {
                crate::machines::is_valid_key(p)
                    && cwd.as_deref().is_none_or(folder)
                    // A worktree is made on this Mac, beside the folder it branches from.
                    && (branch.is_none() || (cwd.is_some() && !p.contains('@')))
                    && text(t)
            }
            Ask::Answer {
                at: a,
                prompt,
                answer,
                ..
            } => at(a) && !prompt.is_empty() && text(answer),
            Ask::File { at: a, data, .. } => {
                a.as_ref().is_none_or(at) && data.len() <= MAX_FILE / 3 * 4 + 4
            }
            Ask::Terminal { cwd, .. } => folder(cwd),
            Ask::End { pane } => id(pane),
            Ask::Peek { panes } => panes.len() <= 12 && panes.iter().all(|p| id(p)),
            Ask::Tasks { p } | Ask::Models { p } => crate::machines::is_valid_key(p),
            Ask::Task { p, id, action } => {
                crate::machines::is_valid_key(p)
                    && crate::cron_tasks::plain_job_id(id)
                    && matches!(action.as_str(), "run" | "pause" | "resume")
            }
        };
        ok.then_some(())
            .ok_or("Talaria cannot do that from a phone.")
    }

    /// What another Mac may ask (ADR 0020): its terminals only, since its sessions come from Hermes.
    pub fn for_peer(&self) -> bool {
        matches!(
            self,
            Ask::Watch { at: None } | Ask::Peek { .. } | Ask::Terminal { .. } | Ask::End { .. }
        )
    }

    /// What a phone may ask: everything listed but ending a terminal.
    pub fn for_phone(&self) -> bool {
        !matches!(self, Ask::End { .. })
    }
}

/// The open prompt an answer names: only the very one the phone was shown.
pub fn prompt_for(
    v: &SessionView,
    prompt_id: &str,
    generation: i64,
) -> Option<(PromptKind, PromptRef)> {
    v.prompts
        .iter()
        .find(|p| p.prompt.prompt_id == prompt_id && p.prompt.execution_generation == generation)
        .map(|p| (p.kind, p.prompt.clone()))
}

// ----- what a phone is told ---------------------------------------------------------------------------

fn opt(m: &mut Value, key: &str, v: Option<impl Serialize>) {
    if let Some(v) = v {
        m[key] = json!(v);
    }
}

/// Why a session needs the user, without the command or the question: a phone answers inside the
/// session only, so lists never carry what an answer would need.
fn why(v: Option<&SessionView>) -> Option<&'static str> {
    match v?.prompts.first()?.kind {
        PromptKind::Approval => Some("Wants to run a command"),
        PromptKind::Clarify => Some("Has a question"),
    }
}

fn state(a: Activity) -> &'static str {
    match a {
        Activity::NeedsInput => "needs",
        Activity::Error => "failed",
        Activity::Working => "working",
        Activity::Idle => "idle",
    }
}

fn session_item(st: &AppState, r: &SessionRow, projects: &[&ProjectSummary]) -> Value {
    let open = st.open.get(&r.session_id);
    let mut m = json!({
        "p": st.profile, "id": r.session_id, "state": state(st.activity_of(r)),
        "title": if r.title.is_empty() { "Untitled" } else { &r.title },
        "at": r.last_active_at.unwrap_or(0.0),
    });
    opt(&mut m, "why", why(open));
    // A few words of where it stands, for a live tile.
    opt(
        &mut m,
        "text",
        r.last_reply
            .as_ref()
            .or(r.preview.as_ref())
            .map(|t| t.chars().take(240).collect::<String>()),
    );
    if st.unseen_reply(&r.session_id) {
        m["new"] = json!(true);
    }
    let listed = projects
        .iter()
        .find(|p| p.preview.iter().any(|s| s.id == r.session_id));
    let owner = match listed {
        Some(p) => Some(p.id.as_str()),
        None => r.cwd.as_deref().map(|c| folder_owner(c, projects)),
    };
    opt(&mut m, "project", owner);
    m
}

/// The name the phone asks for an assigned character's face by (`Ask::Face`): its file name, which changes
/// with the character, so a phone may keep a face it has by name.
fn face_name(buddy: &crate::buddy::View, agent: &str) -> Option<String> {
    let f = buddy.face(agent)?.file_name()?.to_str()?;
    Some(f.strip_suffix(".face.png").unwrap_or(f).to_owned())
}

/// The face file a phone asked for by name, among the made ones; None for any other name.
pub fn face_file(buddy: &crate::buddy::View, name: &str) -> Option<std::path::PathBuf> {
    buddy
        .faces
        .values()
        .find(|p| p.file_name().and_then(|f| f.to_str()) == Some(&format!("{name}.face.png")))
        .cloned()
}

/// The lists: every profile's sessions, projects and artifacts, and this Mac's terminals.
pub fn home<'a>(
    states: impl IntoIterator<Item = &'a AppState>,
    terminals: &RexView,
    shown: &str,
    buddy: &crate::buddy::View,
) -> Value {
    let (mut profiles, mut sessions, mut projects, mut artifacts) =
        (vec![], vec![], vec![], vec![]);
    let mut states: Vec<&AppState> = states.into_iter().collect();
    states.sort_by(|a, b| a.profile.cmp(&b.profile));
    for st in &states {
        let (name, machine) = crate::machines::split(&st.profile);
        let mut p = json!({
            "p": st.profile, "name": name,
            "on": matches!(st.conn, Some(ConnState::Connected { .. })),
        });
        opt(&mut p, "machine", machine);
        profiles.push(p);
        let all: Vec<&ProjectSummary> = st.projects.iter().flatten().collect();
        for r in st.sessions.iter().filter(|r| r.is_recent()).take(100) {
            let mut m = session_item(st, r, &all);
            let agent = crate::buddy::session_key(&st.profile, &r.session_id);
            opt(&mut m, "face", face_name(buddy, &agent));
            sessions.push(m);
        }
        for p in &all {
            let mut m = json!({ "p": st.profile, "id": p.id, "name": p.name, "at": p.last_active });
            opt(&mut m, "icon", p.icon.as_deref());
            opt(
                &mut m,
                "color",
                p.color
                    .as_deref()
                    .and_then(crate::projects::parse_color)
                    .map(|c| {
                        let n = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
                        format!("#{:02x}{:02x}{:02x}", n(c.r), n(c.g), n(c.b))
                    }),
            );
            opt(&mut m, "path", p.path.as_deref());
            if p.is_home {
                m["home"] = json!(true);
            }
            projects.push(m);
        }
        for a in st.artifacts.list.iter().filter(|a| !a.deleted) {
            artifacts.push(json!({
                "p": st.profile, "id": a.id, "title": a.title, "kind": a.kind, "at": a.changed(),
                "pinned": a.pinned, "project": crate::artifacts::owner(a, &all),
            }));
        }
    }
    let at = |v: &Value| v["at"].as_f64().unwrap_or(0.0);
    sessions.sort_by(|a, b| at(b).total_cmp(&at(a)));
    artifacts.sort_by(|a, b| at(b).total_cmp(&at(a)));
    // Terminals are this Mac's, so they go with the projects of a profile on this Mac.
    let local = states
        .iter()
        .filter(|s| crate::machines::split(&s.profile).1.is_none())
        .max_by_key(|s| s.profile == shown);
    let own: &[ProjectSummary] = local
        .and_then(|s| s.projects.as_deref())
        .unwrap_or_default();
    let profile = local.map_or("", |s| s.profile.as_str());
    let owner = crate::terminals::assign(&terminals.terminals, own, |_| None);
    let labels: HashMap<_, _> = attention::terminals(terminals, own, profile)
        .into_iter()
        .map(|t| (t.block_id, t.label))
        .collect();
    let list: Vec<Value> = terminals
        .terminals
        .list
        .iter()
        // Rex's own terminals can only be opened in Rex.
        .filter(|t| talaria_rex::is_embedded(&t.block_id) && !t.panes.is_empty())
        .map(|t| {
            let a = terminals.activity(t);
            let mut m = json!({
                "id": t.block_id, "panes": t.panes, "p": profile,
                "title": crate::terminals::display_name(t),
                "label": labels.get(&t.block_id),
                "state": match a {
                    TerminalActivity::NeedsYou(_) => "needs",
                    TerminalActivity::Failed => "failed",
                    TerminalActivity::Working => "working",
                    TerminalActivity::Finished | TerminalActivity::Idle => "idle",
                },
            });
            if a == TerminalActivity::Finished {
                m["new"] = json!(true);
            }
            if matches!(a, TerminalActivity::NeedsYou(_)) {
                m["why"] = json!(a.label());
            }
            opt(&mut m, "project", owner.get(&t.block_id));
            // Its folder, so another Mac places it among the projects it reads from Hermes itself.
            opt(&mut m, "cwd", t.cwd.as_deref());
            opt(
                &mut m,
                "face",
                face_name(buddy, &crate::buddy::terminal_key(&t.block_id)),
            );
            m
        })
        .collect();
    json!({
        "profiles": profiles, "sessions": sessions, "projects": projects,
        "terminals": list, "artifacts": artifacts,
    })
}

fn row(r: &Row) -> Value {
    let mut m = match r {
        Row::User { text, delivery, .. } => {
            let mut m = json!({ "t": "user", "text": text });
            opt(
                &mut m,
                "sent",
                match delivery {
                    Delivery::Sending => Some("Sending…".to_owned()),
                    Delivery::Retrying => Some("Trying again…".to_owned()),
                    Delivery::Queued => Some("Waits for the current turn".to_owned()),
                    Delivery::Persisted => None,
                    Delivery::Failed(why) => Some(format!("Not sent: {why}")),
                },
            );
            m
        }
        Row::Assistant { text, .. } => json!({ "t": "say", "text": text }),
        Row::Reasoning { text, .. } => json!({ "t": "think", "text": text }),
        Row::Tool {
            name,
            context,
            state,
            summary,
            diff,
            args,
            output,
            duration_s,
            failed,
            ..
        } => {
            let mut m = json!({
                "t": "tool", "name": name, "failed": failed,
                "running": *state == ToolState::Running,
            });
            opt(&mut m, "about", context.as_ref().or(summary.as_ref()));
            opt(&mut m, "args", args.as_ref());
            opt(&mut m, "diff", diff.as_ref());
            opt(&mut m, "output", output.as_ref());
            opt(&mut m, "took", *duration_s);
            m
        }
        Row::Notice { text, .. } | Row::Card { text, .. } => json!({ "t": "note", "text": text }),
        Row::Error { message, .. } => json!({ "t": "error", "text": message }),
    };
    m["k"] = json!(r.key().0);
    m
}

/// Scheduled tasks, without their prompts.
pub fn tasks(all: &[crate::cron_tasks::Task]) -> Vec<Value> {
    all.iter()
        .map(|t| {
            let mut m = json!({
                "id": t.id, "name": t.name, "schedule": t.schedule, "state": t.state(),
                "enabled": t.enabled, "running": t.running,
            });
            opt(&mut m, "last", t.last_run_at.as_ref());
            opt(&mut m, "next", t.next_run_at.as_ref());
            opt(&mut m, "error", t.last_error.as_ref());
            m
        })
        .collect()
}

/// What a phone already holds of the session it follows, so only changed rows are sent again.
#[derive(Default)]
pub struct Sent {
    at: Option<(String, String)>,
    rows: HashMap<u64, u64>,
}

fn print(v: &Value) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(v.to_string().as_bytes());
    h.finish()
}

/// One open session: its header, its open questions in full, every row's key in order, and the rows
/// that changed since `sent`.
pub fn session(profile: &str, v: &SessionView, sent: &mut Sent) -> Value {
    let at = (profile.to_owned(), v.session_id.clone());
    if sent.at.as_ref() != Some(&at) {
        *sent = Sent {
            at: Some(at),
            rows: HashMap::new(),
        };
    }
    let from = v.transcript.rows.len().saturating_sub(ROWS);
    let shown = &v.transcript.rows[from..];
    let order: Vec<u64> = shown.iter().map(|r| r.key().0).collect();
    let mut changed = Vec::new();
    let mut now = HashMap::with_capacity(order.len());
    for r in shown {
        let m = row(r);
        let h = print(&m);
        if sent.rows.get(&r.key().0) != Some(&h) {
            changed.push(m);
        }
        now.insert(r.key().0, h);
    }
    sent.rows = now;
    let prompts: Vec<Value> = v
        .prompts
        .iter()
        .map(|p| {
            let mut m = json!({
                "id": p.prompt.prompt_id, "gen": p.prompt.execution_generation,
                "kind": match p.kind { PromptKind::Approval => "approval", PromptKind::Clarify => "question" },
                "choices": p.choices, "many": p.multi_select,
                "busy": v.answering.contains(&p.prompt.prompt_id),
            });
            opt(&mut m, "command", p.command.as_ref());
            opt(&mut m, "about", p.description.as_ref());
            opt(&mut m, "question", p.question.as_ref());
            m
        })
        .collect();
    let mut m = json!({
        "p": profile, "id": v.session_id, "ready": v.resumed, "running": v.running,
        "state": state(v.activity()), "order": order, "rows": changed, "prompts": prompts,
        "photos": v.attachments.len(), "earlier": from,
    });
    opt(&mut m, "title", v.title.as_ref());
    opt(&mut m, "model", v.model.as_ref());
    opt(&mut m, "cwd", v.cwd.as_ref());
    opt(&mut m, "status", v.status_text.as_ref());
    opt(
        &mut m,
        "error",
        v.last_error.as_ref().or(v.attach_error.as_ref()),
    );
    m
}

#[cfg(test)]
mod tests {

    #[test]
    fn faces_go_by_file_name_and_only_made_ones_are_given() {
        let mut b = crate::buddy::View::default();
        let mut c = crate::buddy::Config {
            url: Some("http://buddy.local".into()),
            ..Default::default()
        };
        c.characters
            .extend(crate::buddy::Character::new("cat", "Cat", Some("e1")));
        let agent = crate::buddy::session_key("default", "s1");
        c.assigned.insert(agent.clone(), "cat".into());
        b.config = std::sync::Arc::new(c);
        b.faces
            .insert("cat".into(), "/x/buddy/cat-e1.face.png".into());
        assert_eq!(face_name(&b, &agent).as_deref(), Some("cat-e1"));
        assert_eq!(
            face_file(&b, "cat-e1"),
            Some("/x/buddy/cat-e1.face.png".into())
        );
        assert_eq!(face_file(&b, "../cat-e1"), None);
        assert_eq!(face_file(&b, "dog-e1"), None);
        assert!(Ask::Face {
            name: "../../etc".into()
        }
        .check()
        .is_err());
        assert!(Ask::Face {
            name: "cat-e1".into()
        }
        .check()
        .is_ok());
    }

    use super::*;

    fn hello(pair: Option<&str>, token: Option<&str>) -> Hello {
        Hello {
            v: 1,
            pair: pair.map(str::to_owned),
            token: token.map(str::to_owned),
            name: "My phone\n".into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_code_pairs_one_phone_once_and_removal_ends_it() {
        let mut c = Config::default();
        let mut code = Some(Code::new(1000));
        let s = code.as_ref().unwrap().secret.clone();
        assert!(c
            .admit(&hello(Some("wrong"), None), &mut code, 1001)
            .is_err());
        assert!(code.is_some(), "a wrong guess does not spend the code");
        let a = c.admit(&hello(Some(&s), None), &mut code, 1001).unwrap();
        let token = a.token.unwrap();
        assert_eq!(c.devices[0].name, "My phone");
        assert!(c.admit(&hello(Some(&s), None), &mut code, 1002).is_err());
        assert_eq!(
            c.admit(&hello(None, Some(&token)), &mut code, 1003)
                .unwrap()
                .device,
            a.device
        );
        assert!(c.admit(&hello(None, None), &mut code, 1003).is_err());
        let saved = serde_json::to_string(&c).unwrap();
        assert!(!saved.contains(&token), "only the token's hash is saved");
        assert_eq!(Config::parse(&saved), c);
        c.devices.clear();
        assert!(c
            .admit(&hello(None, Some(&token)), &mut code, 1004)
            .is_err());
    }

    #[test]
    fn an_old_code_is_refused_and_never_printed() {
        let mut code = Some(Code::new(0));
        let s = code.as_ref().unwrap().secret.clone();
        assert!(!format!("{code:?}").contains(&s));
        let late = CODE_SECONDS;
        assert!(Config::default()
            .admit(&hello(Some(&s), None), &mut code, late)
            .is_err());
    }

    #[test]
    fn only_plain_requests_pass() {
        let ask = |s: &str| {
            serde_json::from_str::<Ask>(s)
                .map_err(|_| "parse")
                .and_then(|a| a.check())
        };
        assert!(ask(r#"{"op":"watch","at":null}"#).is_ok());
        assert!(ask(r#"{"op":"send","at":{"p":"default","id":"s1"},"text":"hi"}"#).is_ok());
        assert!(ask(r#"{"op":"send","at":{"p":"default","id":"../x"},"text":"hi"}"#).is_err());
        assert!(ask(r#"{"op":"send","at":{"p":"default","id":"s1"},"text":" "}"#).is_err());
        assert!(ask(r#"{"op":"task","p":"default","id":"j1","action":"remove"}"#).is_err());
        assert!(ask(r#"{"op":"save_provider_key"}"#).is_err());
        assert!(ask(r#"{"op":"terminal","cwd":"relative"}"#).is_err());
    }

    #[test]
    fn another_mac_reaches_terminals_only_and_a_phone_ends_none() {
        let parse = |s: &str| serde_json::from_str::<Ask>(s).unwrap();
        let end = parse(r#"{"op":"end","pane":"19a-2f-3"}"#);
        assert!(end.check().is_ok() && end.for_peer() && !end.for_phone());
        assert!(parse(r#"{"op":"end","pane":"a/../b"}"#).check().is_err());
        for s in [
            r#"{"op":"watch","at":null}"#,
            r#"{"op":"terminal","cwd":"/tmp/kraft"}"#,
            r#"{"op":"peek","panes":["19a-2f-3"]}"#,
        ] {
            assert!(parse(s).for_peer() && parse(s).for_phone(), "{s}");
        }
        for s in [
            r#"{"op":"watch","at":{"p":"default","id":"s1"}}"#,
            r#"{"op":"send","at":{"p":"default","id":"s1"},"text":"hi"}"#,
            r#"{"op":"new","p":"default","text":"hi"}"#,
            r#"{"op":"file","name":"a.png","data":""}"#,
            r#"{"op":"task","p":"default","id":"j1","action":"run"}"#,
        ] {
            assert!(!parse(s).for_peer() && parse(s).for_phone(), "{s}");
        }
    }

    #[test]
    fn a_followed_session_sends_only_what_changed() {
        let mut st = AppState::new();
        let v = st.session_mut("s1");
        v.transcript.push_notice("one");
        v.transcript.push_notice("two");
        let mut sent = Sent::default();
        let a = session("default", v, &mut sent);
        assert_eq!(a["rows"].as_array().unwrap().len(), 2);
        v.transcript.push_notice("three");
        let b = session("default", v, &mut sent);
        assert_eq!(b["rows"].as_array().unwrap().len(), 1);
        assert_eq!(b["order"].as_array().unwrap().len(), 3);
        let c = session("default", v, &mut Sent::default());
        assert_eq!(
            c["rows"].as_array().unwrap().len(),
            3,
            "a phone that reconnects gets it all"
        );
    }
}
