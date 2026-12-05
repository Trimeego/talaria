//! ESP Buddy (ADR 0017): which face a desk display shows for what the agents are doing. Pure: callers
//! pass `now`, and nothing here does I/O. Signals (what each agent is doing) become moods, a mood has a
//! look (the user can change it), and one agent at a time has the display.

use std::{
    collections::{BTreeMap, HashMap},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub mod hooks;
mod sources;
pub use sources::{session_signal, terminal_signal, AgentEvent, Agents};

/// The device's expressions.
pub const STATES: [&str; 21] = [
    "neutral",
    "listening",
    "happy",
    "excited",
    "love",
    "smug",
    "curious",
    "thinking",
    "focused",
    "surprised",
    "confused",
    "skeptical",
    "embarrassed",
    "sad",
    "angry",
    "scared",
    "bored",
    "sleepy",
    "sleeping",
    "dizzy",
    "error",
];
/// The device takes at most this many timed steps.
pub const MAX_STEPS: usize = 4;
/// A lasting face goes back to neutral by itself after this long, unless renewed: a closed Talaria
/// never leaves a stale one up.
const LEASE: Duration = Duration::from_secs(300);
pub const RENEW: Duration = Duration::from_secs(120);
/// How long a working face stays before another working face may replace it.
const DWELL: Duration = Duration::from_millis(2500);
/// How long an agent keeps the display from others just as urgent.
const KEEP: Duration = Duration::from_secs(20);
/// How long a failure shows even when the user is looking at it.
const GLANCE: Duration = Duration::from_secs(8);
const CALLER: &str = "Talaria";

/// A row of the table the user can edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    Thinking,
    Replying,
    Reading,
    Searching,
    Writing,
    Running,
    Delegating,
    Compacting,
    Working,
    Approval,
    Question,
    SignIn,
    Failed,
    DoneQuick,
    Done,
    DoneLong,
    Recovered,
    Unread,
    Interrupted,
    Stumble,
    Doubt,
    Trouble,
    Idle,
}

impl Mood {
    pub const ALL: [Mood; 23] = [
        Mood::Thinking,
        Mood::Replying,
        Mood::Reading,
        Mood::Searching,
        Mood::Writing,
        Mood::Running,
        Mood::Delegating,
        Mood::Compacting,
        Mood::Working,
        Mood::Approval,
        Mood::Question,
        Mood::SignIn,
        Mood::Failed,
        Mood::DoneQuick,
        Mood::Done,
        Mood::DoneLong,
        Mood::Recovered,
        Mood::Unread,
        Mood::Interrupted,
        Mood::Stumble,
        Mood::Doubt,
        Mood::Trouble,
        Mood::Idle,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mood::Thinking => "Thinking",
            Mood::Replying => "Replying",
            Mood::Reading => "Reading files",
            Mood::Searching => "Searching, web",
            Mood::Writing => "Writing, editing",
            Mood::Running => "Running a command",
            Mood::Delegating => "Handing work to subagents",
            Mood::Compacting => "Compacting",
            Mood::Working => "Other work",
            Mood::Approval => "Needs approval",
            Mood::Question => "Asks a question",
            Mood::SignIn => "Needs sign-in",
            Mood::Failed => "Turn failed",
            Mood::DoneQuick => "Finished, under 30 seconds",
            Mood::Done => "Finished",
            Mood::DoneLong => "Finished, over 5 minutes",
            Mood::Recovered => "Finished after trouble",
            Mood::Unread => "Finished, not looked at yet",
            Mood::Interrupted => "Interrupted",
            Mood::Stumble => "A tool failed",
            Mood::Doubt => "Two failures in a row",
            Mood::Trouble => "Three or more failures in a row",
            Mood::Idle => "Idle",
        }
    }

    /// Higher takes the display from lower.
    fn rank(self) -> u8 {
        match self {
            Mood::Approval | Mood::Question | Mood::SignIn => 5,
            Mood::Failed => 4,
            Mood::DoneQuick | Mood::Done | Mood::DoneLong | Mood::Recovered | Mood::Interrupted => {
                3
            }
            Mood::Unread => 1,
            Mood::Idle => 0,
            _ => 2,
        }
    }

    /// Whether another named program on the display gives way to this.
    pub fn interrupts_others(self) -> bool {
        self.rank() >= 4
    }

    pub fn default_look(self) -> Look {
        let l = |state: &str, intensity: u8, steps: &[(u32, &str, u8)]| Look {
            state: state.into(),
            intensity,
            steps: steps
                .iter()
                .map(|(after_s, state, intensity)| Step {
                    after_s: *after_s,
                    state: (*state).into(),
                    intensity: *intensity,
                })
                .collect(),
            hold_s: 0,
            gesture: None,
        };
        let held = |look: Look, hold_s: u32| Look { hold_s, ..look };
        let moves = |look: Look, g: &str| Look {
            gesture: Some(g.into()),
            ..look
        };
        match self {
            Mood::Thinking => l(
                "thinking",
                40,
                &[(15, "thinking", 60), (60, "thinking", 80)],
            ),
            Mood::Replying => l("happy", 35, &[]),
            Mood::Reading => l("focused", 40, &[]),
            Mood::Searching => l("curious", 60, &[]),
            Mood::Writing => l("focused", 75, &[]),
            Mood::Running => l("focused", 60, &[(30, "focused", 80), (120, "bored", 50)]),
            Mood::Delegating => l("smug", 40, &[]),
            Mood::Compacting => l("dizzy", 60, &[]),
            Mood::Working => l("focused", 50, &[(60, "focused", 70)]),
            Mood::Approval => l(
                "surprised",
                70,
                &[(3, "curious", 70), (45, "angry", 35), (180, "angry", 60)],
            ),
            Mood::Question => l("confused", 60, &[(30, "confused", 75), (120, "angry", 35)]),
            Mood::SignIn => l("skeptical", 60, &[(60, "skeptical", 80)]),
            Mood::Failed => held(l("error", 70, &[(60, "sad", 50)]), 600),
            Mood::DoneQuick => held(l("happy", 50, &[]), 8),
            Mood::Done => held(l("happy", 85, &[]), 8),
            Mood::DoneLong => held(moves(l("excited", 70, &[]), "bounce"), 8),
            Mood::Recovered => held(l("smug", 70, &[]), 8),
            Mood::Unread => held(l("listening", 50, &[]), 120),
            Mood::Interrupted => held(l("embarrassed", 40, &[]), 3),
            // Only the gesture: the working face stays.
            Mood::Stumble => moves(l("", 0, &[]), "shake"),
            Mood::Doubt => held(l("skeptical", 60, &[]), 4),
            Mood::Trouble => held(l("angry", 40, &[]), 6),
            Mood::Idle => l("neutral", 70, &[]),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub after_s: u32,
    pub state: String,
    /// Percent.
    pub intensity: u8,
}

/// How a mood shows. Intensities are percent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// Empty: the expression stays as it is (a gesture only).
    pub state: String,
    pub intensity: u8,
    #[serde(default)]
    pub steps: Vec<Step>,
    /// How long a passing mood lasts; 0 for as long as the agent is in it.
    #[serde(default)]
    pub hold_s: u32,
    #[serde(default)]
    pub gesture: Option<String>,
}

impl Look {
    /// What the device would take for `mood`: known expressions, rising times.
    pub fn valid_for(&self, mood: Mood) -> bool {
        let known = |s: &str| STATES.contains(&s);
        let base = mood.default_look();
        (known(&self.state) || (self.state.is_empty() && base.state.is_empty()))
            && self.intensity <= 100
            && self.steps.len() <= MAX_STEPS
            && self
                .steps
                .iter()
                .all(|s| known(&s.state) && s.intensity <= 100 && s.after_s > 0)
            && self.steps.windows(2).all(|w| w[0].after_s < w[1].after_s)
            // A passing mood must pass, and a lasting one must not.
            && (self.hold_s > 0) == (base.hold_s > 0)
    }

    /// The expression showing after `elapsed`, and the steps still to come.
    fn at(&self, elapsed: Duration) -> (&str, u8, Vec<(Duration, &Step)>) {
        let (mut state, mut intensity, mut left) = (self.state.as_str(), self.intensity, vec![]);
        for s in &self.steps {
            let after = Duration::from_secs(s.after_s.into());
            if after <= elapsed {
                (state, intensity) = (&s.state, s.intensity);
            } else {
                left.push((after - elapsed, s));
            }
        }
        (state, intensity, left)
    }
}

/// The user's changes to the table; every other row is the default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Looks(BTreeMap<Mood, Look>);

impl Looks {
    pub fn get(&self, mood: Mood) -> Look {
        self.0
            .get(&mood)
            .cloned()
            .unwrap_or_else(|| mood.default_look())
    }

    pub fn changed(&self, mood: Mood) -> bool {
        self.0.contains_key(&mood)
    }

    /// Saves a row; the default itself is not saved. False (and no change) when it cannot be shown.
    pub fn set(&mut self, mood: Mood, look: Look) -> bool {
        if !look.valid_for(mood) {
            return false;
        }
        if look == mood.default_look() {
            self.0.remove(&mood);
        } else {
            self.0.insert(mood, look);
        }
        true
    }

    pub fn reset(&mut self, mood: Option<Mood>) {
        match mood {
            Some(m) => drop(self.0.remove(&m)),
            None => self.0.clear(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    pub name: String,
    /// Changes when the character does (it names its saved picture).
    #[serde(default)]
    pub etag: String,
}

impl Character {
    /// None for an id the device would not use: it goes into a path.
    pub fn new(id: &str, name: &str, etag: Option<&str>) -> Option<Self> {
        let plain = |s: &str| {
            s.len() <= 64
                && s.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        };
        (!id.is_empty() && plain(id)).then(|| Character {
            id: id.to_owned(),
            name: name.chars().filter(|c| !c.is_control()).take(40).collect(),
            etag: etag.filter(|e| plain(e)).unwrap_or_default().to_owned(),
        })
    }
}

/// How it goes with the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Link {
    /// Nothing registered, paused, or nothing sent yet.
    #[default]
    Off,
    Connected,
    Unreachable,
}

/// Everything the interface shows about the buddy.
#[derive(Debug, Clone, Default)]
pub struct View {
    pub config: std::sync::Arc<Config>,
    pub link: Link,
    /// A check or test the user asked for is on its way.
    pub busy: bool,
    /// How it went, for the settings screen only.
    pub note: Option<String>,
    /// Pictures fetched so far, by character id.
    pub pictures: BTreeMap<String, std::path::PathBuf>,
    /// Small icons Talaria made from them (`FACE_SIZE` square PNGs), by character id: what a session or
    /// terminal assigned that character shows in place of its usual icon. Missing means the usual icon.
    pub faces: BTreeMap<String, std::path::PathBuf>,
    /// The agent whose character was picked last, and how many picks there were.
    pub introduce: Option<(String, u64)>,
    /// A face the user asked to see, how long it takes, and how many were asked for.
    pub trial: Option<(Value, Duration, u64)>,
    pub hooks: HookState,
}

/// The side of the small icon made from a character's picture, in pixels.
pub const FACE_SIZE: u32 = 64;

impl View {
    /// Whether anything about a buddy shows outside its settings screen.
    pub fn registered(&self) -> bool {
        self.config.url.is_some()
    }

    /// The small icon of the character assigned to `agent` (`session_key` or `terminal_key`), when there
    /// is a registered buddy, an assignment and a made icon. Anything missing: None, the usual icon.
    pub fn face(&self, agent: &str) -> Option<&std::path::Path> {
        if !self.registered() {
            return None;
        }
        let id = self.config.assigned.get(agent)?;
        // Only a character the registered device has (a stale assignment from another device shows nothing).
        if !self.config.characters.iter().any(|c| &c.id == id) {
            return None;
        }
        self.faces.get(id).map(|p| p.as_path())
    }

    /// The assigned character's name, for a tooltip.
    pub fn character_name(&self, agent: &str) -> Option<&str> {
        let id = self.config.assigned.get(agent)?;
        self.config
            .characters
            .iter()
            .find(|c| &c.id == id)
            .map(|c| c.name.as_str())
    }
}

/// Claude Code's hooks (`hooks`), as installed on this Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HookState {
    #[default]
    Missing,
    Installed,
    /// Files there that Talaria did not write: left alone.
    NotOurs,
}

/// `buddy.json`: its own file, so nothing in it can ever cost the user the rest of their state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// The registered address; None: no buddy, and nothing about one shows anywhere.
    pub url: Option<String>,
    pub paused: bool,
    /// The device's characters when it last answered.
    pub characters: Vec<Character>,
    /// Character id by `session_key` or `terminal_key`.
    pub assigned: BTreeMap<String, String>,
    pub looks: Looks,
}

pub fn session_key(profile: &str, session_id: &str) -> String {
    format!("s:{profile}/{session_id}")
}

pub fn terminal_key(block_id: &str) -> String {
    format!("t:{block_id}")
}

impl Config {
    /// Reads what it can: a damaged part is left out, never an error.
    pub fn parse(text: &str) -> Config {
        fn part<T: serde::de::DeserializeOwned + Default>(v: &Value, k: &str) -> T {
            v.get(k)
                .and_then(|x| T::deserialize(x).ok())
                .unwrap_or_default()
        }
        let v: Value = serde_json::from_str(text).unwrap_or_default();
        let mut looks = Looks::default();
        for (k, look) in v
            .get("looks")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if let (Ok(m), Ok(l)) = (Mood::deserialize(&json!(k)), Look::deserialize(look)) {
                looks.set(m, l);
            }
        }
        Config {
            url: part::<Option<String>>(&v, "url").and_then(|u| valid_url(&u)),
            paused: part(&v, "paused"),
            characters: part::<Vec<Character>>(&v, "characters")
                .iter()
                .filter_map(|c| Character::new(&c.id, &c.name, Some(&c.etag)))
                .collect(),
            assigned: part(&v, "assigned"),
            looks,
        }
    }

    pub fn to_json(&self) -> String {
        let v = json!({
            "url": self.url,
            "paused": self.paused,
            "characters": self.characters,
            "assigned": self.assigned,
            "looks": self.looks.0,
        });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }
}

/// `http://host[:port]` from what the user typed (the scheme may be left out), or None.
pub fn valid_url(text: &str) -> Option<String> {
    let t = text.trim().trim_end_matches('/');
    let host = match t.split_once("://") {
        Some(("http", h)) => h,
        Some(_) => return None,
        None => t,
    };
    let (name, port) = match host.split_once(':') {
        Some((n, p)) => (n, Some(p)),
        None => (host, None),
    };
    let ok = !name.is_empty()
        && name.len() <= 253
        && !name.starts_with(['-', '.'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-.".contains(c))
        && port.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0));
    ok.then(|| format!("http://{}", host.to_ascii_lowercase()))
}

/// The kind of work a tool is, for Hermes's and Claude Code's tools.
pub fn tool_mood(name: &str) -> Mood {
    match name {
        "read_file" | "read_terminal" | "vision_analyze" | "video_analyze" | "Read"
        | "NotebookRead" => Mood::Reading,
        "search_files" | "session_search" | "Glob" | "Grep" | "WebFetch" | "WebSearch"
        | "ToolSearch" => Mood::Searching,
        "write_file" | "patch" | "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => Mood::Writing,
        "terminal" | "process_manage" | "execute_code" | "Bash" | "PowerShell" => Mood::Running,
        "delegate_task" | "Agent" | "Task" | "Workflow" => Mood::Delegating,
        n if n.starts_with("web_") || n.starts_with("browser_") => Mood::Searching,
        _ => Mood::Working,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Complete,
    Interrupted,
    Failed,
    /// Stopped without saying how: nothing to celebrate or mourn.
    Quiet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    /// One of the working moods.
    Work(Mood),
    /// Approval, Question or SignIn.
    NeedsYou(Mood),
    /// Not working; how the last turn ended.
    Rest(End),
}

/// What one agent with a character is doing now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signal {
    pub key: String,
    pub character: String,
    pub doing: Doing,
    /// Tool failures in a row in this turn.
    pub failures: u32,
    /// The user has seen how it ended.
    pub seen: bool,
    /// The user is looking at it now.
    pub on_screen: bool,
}

/// What Talaria remembers about one agent.
struct Track {
    doing: Doing,
    /// When the current turn began.
    turn: Option<Instant>,
    /// The working mood on show, and since when.
    work: (Mood, Instant),
    needs_since: Instant,
    /// When it last went quiet without saying how the turn ended.
    quiet: Instant,
    /// How the last turn ended: None when it ended before Talaria was watching.
    ended: Option<(Mood, Instant)>,
    failures: u32,
    worst: u32,
    /// A passing mood over the working one.
    moment: Option<(Mood, Instant)>,
    /// Counts gestures, so the same one can play again.
    stumbles: u32,
    stumbled: Option<Instant>,
}

/// How long after going quiet a turn's end may still be told.
const SETTLE: Duration = Duration::from_secs(3);

impl Track {
    fn new(s: &Signal, now: Instant) -> Self {
        let working = !matches!(s.doing, Doing::Rest(_));
        Track {
            doing: s.doing,
            turn: working.then_some(now),
            work: (
                match s.doing {
                    Doing::Work(m) => m,
                    _ => Mood::Thinking,
                },
                now,
            ),
            needs_since: now,
            quiet: now,
            ended: None,
            failures: s.failures,
            worst: 0,
            moment: None,
            stumbles: 0,
            stumbled: None,
        }
    }

    fn observe(&mut self, s: &Signal, now: Instant) {
        let was = std::mem::replace(&mut self.doing, s.doing);
        // A hook can say how a turn ended just after the terminal went idle. Later, the turn is over.
        if was == Doing::Rest(End::Quiet) && now.saturating_duration_since(self.quiet) >= SETTLE {
            (self.turn, self.failures, self.worst, self.moment) = (None, 0, 0, None);
        }
        match s.doing {
            Doing::Rest(End::Quiet) => {
                if was != s.doing {
                    self.quiet = now;
                }
            }
            Doing::Rest(end) => {
                if let Some(began) = self.turn.take() {
                    let took = now.saturating_duration_since(began).as_secs();
                    let mood = match end {
                        End::Failed => Mood::Failed,
                        End::Interrupted => Mood::Interrupted,
                        End::Complete if self.worst >= 3 => Mood::Recovered,
                        End::Complete if took < 30 => Mood::DoneQuick,
                        End::Complete if took <= 300 => Mood::Done,
                        End::Complete | End::Quiet => Mood::DoneLong,
                    };
                    self.ended = Some((mood, now));
                }
                (self.failures, self.worst, self.moment) = (0, 0, None);
            }
            doing => {
                if self.turn.is_none() {
                    self.turn = Some(now);
                    self.ended = None;
                    if let Doing::Work(m) = doing {
                        self.work = (m, now);
                    }
                }
                if let Doing::NeedsYou(m) = doing {
                    if was != Doing::NeedsYou(m) {
                        self.needs_since = now;
                    }
                }
                if s.failures > self.failures {
                    self.moment = match s.failures {
                        1 => {
                            self.stumbles += 1;
                            self.stumbled = Some(now);
                            None
                        }
                        2 => Some((Mood::Doubt, now)),
                        _ => Some((Mood::Trouble, now)),
                    };
                }
                self.failures = s.failures;
                self.worst = self.worst.max(s.failures);
            }
        }
    }

    /// The mood now, and since when.
    fn mood(&mut self, s: &Signal, looks: &Looks, now: Instant) -> (Mood, Instant) {
        let within = |m: Mood, since: Instant| {
            now.saturating_duration_since(since) < Duration::from_secs(looks.get(m).hold_s.into())
        };
        match self.doing {
            Doing::NeedsYou(m) => (m, self.needs_since),
            Doing::Work(wanted) => {
                if let Some((m, at)) = self.moment {
                    if within(m, at) {
                        return (m, at);
                    }
                    self.moment = None;
                }
                if wanted != self.work.0 && now.saturating_duration_since(self.work.1) >= DWELL {
                    self.work = (wanted, now);
                }
                self.work
            }
            Doing::Rest(_) => {
                let Some((m, at)) = self.ended else {
                    return (Mood::Idle, now);
                };
                let passed = now.saturating_duration_since(at);
                if within(m, at) && !(m == Mood::Failed && s.seen && passed >= GLANCE) {
                    return (m, at);
                }
                let unread = at + Duration::from_secs(looks.get(m).hold_s.into());
                let finished = !matches!(m, Mood::Failed | Mood::Interrupted);
                if finished && !s.seen && within(Mood::Unread, unread) {
                    return (Mood::Unread, unread);
                }
                self.ended = None;
                (Mood::Idle, now)
            }
        }
    }
}

/// A message for the device, and what it is about (to tell whether it changed).
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub id: (String, String, Mood, u32, u32),
    pub mood: Mood,
    pub body: Value,
    /// Keep sending it while it lasts.
    pub lasting: bool,
}

/// Follows the agents that have a character and picks the face to show.
#[derive(Default)]
pub struct Director {
    tracks: HashMap<String, Track>,
    /// Who has the display, and since when.
    holder: Option<(String, Instant)>,
}

impl Director {
    /// A character was just assigned: it takes the display, even with nothing to show.
    pub fn introduce(&mut self, key: &str, now: Instant) {
        self.holder = Some((key.to_owned(), now));
    }

    /// The face to show now. None: leave the display alone. `signals` holds every agent with a
    /// character that can be judged (a lost connection leaves its sessions out).
    pub fn frame(&mut self, signals: &[Signal], looks: &Looks, now: Instant) -> Option<Frame> {
        self.tracks
            .retain(|k, _| signals.iter().any(|s| s.key == *k));
        let mut moods = Vec::with_capacity(signals.len());
        for s in signals {
            let t = self
                .tracks
                .entry(s.key.clone())
                .or_insert_with(|| Track::new(s, now));
            t.observe(s, now);
            let (mood, since) = t.mood(s, looks, now);
            moods.push((s, mood, since));
        }
        let top = moods.iter().map(|(_, m, _)| m.rank()).max()?;
        let tied: Vec<_> = moods.iter().filter(|(_, m, _)| m.rank() == top).collect();
        let holding = self
            .holder
            .as_ref()
            .and_then(|(k, at)| tied.iter().find(|(s, ..)| s.key == *k).map(|t| (*t, *at)));
        let chosen = if top == 0 {
            // Nothing to show: whoever had the display goes neutral, and nobody new takes it.
            let key = &self.holder.as_ref()?.0;
            *moods
                .iter()
                .find(|(s, ..)| s.key == *key)
                .or_else(|| moods.first())?
        } else if let Some(t) = tied.iter().find(|(s, ..)| s.on_screen) {
            **t
        } else if let Some((t, _)) =
            holding.filter(|(_, at)| now.saturating_duration_since(*at) < KEEP)
        {
            *t
        } else {
            **tied.iter().max_by_key(|(_, _, since)| *since)?
        };
        let (s, mood, since) = chosen;
        if self.holder.as_ref().is_none_or(|(k, _)| *k != s.key) {
            self.holder = Some((s.key.clone(), now));
        }
        let t = &self.tracks[&s.key];
        let mut look = looks.get(mood);
        if mood == Mood::Trouble {
            let more = 10 * t.failures.saturating_sub(3).min(3) as u8;
            look.intensity = look.intensity.saturating_add(more).min(100);
        }
        let just = t
            .stumbled
            .is_some_and(|at| now.saturating_duration_since(at) < DWELL);
        if just && mood.rank() == 2 && look.gesture.is_none() {
            look.gesture = looks.get(Mood::Stumble).gesture;
        }
        Some(Frame {
            id: (
                s.key.clone(),
                s.character.clone(),
                mood,
                t.stumbles,
                t.failures * u32::from(mood == Mood::Trouble),
            ),
            mood,
            body: message(
                &s.character,
                mood,
                &look,
                now.saturating_duration_since(since),
            ),
            lasting: mood != Mood::Idle,
        })
    }
}

/// The message that shows a row now, its steps two seconds apart, and how long that takes.
pub fn trial(character: Option<&str>, mood: Mood, look: &Look) -> (Value, Duration) {
    let mut look = look.clone();
    for (n, s) in look.steps.iter_mut().enumerate() {
        s.after_s = 2 * (n as u32 + 1);
    }
    look.hold_s = 2 * look.steps.len() as u32 + 4;
    let time = Duration::from_secs(look.hold_s.into());
    let mut m = message(character.unwrap_or(""), mood, &look, Duration::ZERO);
    if character.is_none() {
        m.as_object_mut().map(|o| o.remove("character"));
    }
    if m.get("duration_ms").is_some() {
        m["duration_ms"] = json!(time.as_millis() as u64);
    }
    (m, time)
}

/// The `/api/express` message for a mood that began `elapsed` ago. Never any words of the agent's.
pub fn message(character: &str, mood: Mood, look: &Look, elapsed: Duration) -> Value {
    let (state, intensity, left) = look.at(elapsed);
    let pct = |i: u8| f64::from(i) / 100.;
    let mut m = json!({ "character": character, "caller": CALLER });
    if !state.is_empty() {
        m["state"] = json!(state);
        m["intensity"] = json!(pct(intensity));
    }
    if mood != Mood::Idle && !state.is_empty() {
        let lease = match look.hold_s {
            0 => LEASE,
            // A little over, so the next face is sent before this one runs out.
            s => (Duration::from_secs(s.into()).saturating_sub(elapsed) + Duration::from_secs(10))
                .min(LEASE),
        };
        m["duration_ms"] = json!(lease.as_millis() as u64);
        if !left.is_empty() {
            m["escalate"] = left
                .iter()
                .map(|(after, s)| {
                    json!({ "after_ms": after.as_millis() as u64, "state": s.state, "intensity": pct(s.intensity) })
                })
                .collect();
        }
    }
    if mood == Mood::Replying {
        m["speak"] = json!({ "mode": "babble" });
    }
    if mood.rank() == 5 {
        m["stay_awake"] = json!(true);
    }
    if let Some(g) = &look.gesture {
        m["gesture"] = json!(g);
    }
    m
}

#[cfg(test)]
mod tests;
