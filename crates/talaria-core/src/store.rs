//! What must survive a quit: messages not yet confirmed by the gateway (with their `input_id`, so a
//! resend cannot duplicate a turn) and composer drafts. One small JSON file, written atomically with
//! owner-only permissions since it holds message text. No ticket or credential ever goes in here.

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use talaria_gateway::prompt::{PromptImage, PromptIntent};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentRecord {
    /// The profile whose gateway this message belongs to. Records from before profiles existed
    /// have none and belong to the default profile.
    #[serde(default = "default_profile")]
    pub profile: String,
    pub session_id: String,
    pub input_id: String,
    pub text: String,
    pub queued: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// Staged images that go with the message, so a resend after a quit still carries them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<PromptImage>,
}

fn default_profile() -> String {
    crate::app::DEFAULT_PROFILE.to_owned()
}

impl From<&PromptIntent> for IntentRecord {
    fn from(i: &PromptIntent) -> Self {
        Self {
            profile: default_profile(),
            session_id: i.session_id.clone(),
            input_id: i.input_id.clone(),
            text: i.text.clone(),
            queued: i.queued,
            display: i.display.clone(),
            images: i.images.clone(),
        }
    }
}

impl From<IntentRecord> for PromptIntent {
    fn from(r: IntentRecord) -> Self {
        Self {
            session_id: r.session_id,
            input_id: r.input_id,
            text: r.text,
            queued: r.queued,
            display: r.display,
            images: r.images,
        }
    }
}

/// What is kept for one profile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfileSaved {
    /// Draft text by durable session id. Empty drafts are not stored.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<String, String>,
    /// When the Inbox (scheduled-task runs) was last looked at, as a session `last_active_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inbox_seen: Option<f64>,
    /// Per scheduled job, the run whose sidebar card was dismissed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dismissed_runs: BTreeMap<String, String>,
    /// Sessions taken off their project's card, with their `last_active` then (`projects::Dismissed`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dismissed_sessions: BTreeMap<String, f64>,
    /// Artifacts taken off their project's card, with their page version then (`artifacts::Dismissed`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dismissed_artifacts: BTreeMap<String, i64>,
    /// Whether old artifacts were dismissed once when artifacts first went on cards.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub artifacts_seeded: bool,
    /// Whether old sessions were dismissed once when dismissals first applied (`projects::seed_dismissed`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cards_seeded: bool,
    /// Folder groups hidden from the Projects view, by id (`projects::Hidden`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub hidden_groups: std::collections::BTreeSet<String>,
    /// The models sessions may pick (Settings → Models).
    #[serde(default, skip_serializing_if = "crate::models::Selectable::is_empty")]
    pub models: crate::models::Selectable,
    /// Projects whose card is folded in the overview, by id.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub folded_projects: std::collections::BTreeSet<String>,
    /// The order the user gave rows inside projects, by lane (`row_order`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub row_orders: crate::row_order::RowOrders,
    /// Icons chosen in Talaria that Hermes Desktop cannot draw, by project id.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub project_icons: BTreeMap<String, crate::icon_catalog::ProjectIcon>,
    /// Sessions with a finished turn not looked at yet (`AppState::unseen`).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub unseen: std::collections::BTreeSet<String>,
    /// Each listed session's message count when last checked (`AppState::reply_counts`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reply_counts: BTreeMap<String, i64>,
    /// The pinned artifacts as last read, so the sidebar lists them while Hermes is away (ADR 0016).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pinned_artifacts: Vec<crate::artifacts::Artifact>,
    /// Artifacts whose actions the user allowed, with the page version allowed (a new page asks again).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub artifact_approvals: BTreeMap<String, i64>,
    /// MCP Apps the user allowed, by their server's `name@version` (ADR 0021).
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub app_approvals: crate::mcp_app::Approvals,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Persisted {
    #[serde(default)]
    pub unsent: Vec<IntentRecord>,
    /// Drafts from before they were kept per profile. Read once, moved to the start profile, and
    /// never written again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub drafts: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub profiles: BTreeMap<String, ProfileSaved>,
    /// The profile on screen when the app last ran.
    #[serde(default)]
    pub active_profile: Option<String>,
    /// The window layout and the sidebar's grouping.
    #[serde(
        default,
        skip_serializing_if = "crate::projects::ViewPrefs::is_default"
    )]
    pub view: crate::projects::ViewPrefs,
    /// The Rex session Talaria opens each project's terminals in, by `terminals::session_key`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rex_sessions: BTreeMap<String, String>,
    /// Icons the user chose for models and families (shown on their sessions in the sidebar).
    #[serde(
        default,
        skip_serializing_if = "crate::model_icons::ModelIcons::is_empty"
    )]
    pub model_icons: crate::model_icons::ModelIcons,
    /// How each of Talaria's own terminals lays out its panes, by block id (ADR 0012).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terminal_panes: BTreeMap<String, crate::panes::PaneTree>,
    /// The names the user gave terminals, by block id (`RexView::names`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terminal_names: BTreeMap<String, String>,
    /// The program each project tool is called by, by tool id (ADR 0015): the user's choice.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tool_pins: BTreeMap<String, String>,
    /// The program projects are opened in (an absolute path): the user's choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<PathBuf>,
}

impl Persisted {
    /// Moves drafts saved before they were kept per profile into `profile` (the one shown first).
    pub fn migrate_drafts(&mut self, profile: &str) {
        if self.drafts.is_empty() {
            return;
        }
        let into = &mut self.profiles.entry(profile.to_owned()).or_default().drafts;
        for (k, v) in std::mem::take(&mut self.drafts) {
            into.entry(k).or_insert(v);
        }
    }
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("state.json"),
        }
    }

    /// Reads the file. A missing file is an empty state; an unreadable one is moved aside (kept for
    /// the user, never deleted) and treated as empty, so a bad file cannot keep the app from starting.
    pub fn load(&self) -> Persisted {
        let Ok(bytes) = fs::read(&self.path) else {
            return Persisted::default();
        };
        match serde_json::from_slice(&bytes) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("state file unreadable ({e}); moving it aside");
                let _ = fs::rename(&self.path, self.path.with_extension("json.bad"));
                Persisted::default()
            }
        }
    }

    pub fn save(&self, state: &Persisted) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(state).map_err(std::io::Error::other)?;
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
        let mut f = opts.open(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        fs::rename(&tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn view_prefs_are_saved_only_when_changed() {
        use super::Persisted;
        use crate::projects::{Focus, ViewPrefs};
        // A file from before views (it may still name the old Manage group's setting) loads.
        let old: Persisted = serde_json::from_str(r#"{"unsent":[],"manage_open":true}"#).unwrap();
        assert!(old.view.is_default());
        let plain = serde_json::to_string(&Persisted::default()).unwrap();
        assert!(!plain.contains("view"), "defaults are not written: {plain}");
        let set = Persisted {
            view: ViewPrefs {
                focus: Focus::Projects,
                ..ViewPrefs::default()
            },
            ..Persisted::default()
        };
        let back: Persisted = serde_json::from_str(&serde_json::to_string(&set).unwrap()).unwrap();
        assert_eq!(back.view.focus, Focus::Projects);
    }

    #[test]
    fn a_record_from_before_profiles_belongs_to_the_default_profile() {
        let old = r#"{"session_id":"s","input_id":"i","text":"t","queued":false}"#;
        let r: IntentRecord = serde_json::from_str(old).unwrap();
        assert_eq!(r.profile, "default");
        let p: Persisted = serde_json::from_str(r#"{"unsent":[],"drafts":{}}"#).unwrap();
        assert_eq!(p.active_profile, None);
    }

    use super::*;

    fn temp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("talaria-store-{}", uuid_like()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn uuid_like() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        format!(
            "{}-{:?}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            std::thread::current().id()
        )
        .replace(['(', ')', ' '], "")
    }

    #[test]
    fn state_round_trips_and_keeps_the_input_id() {
        let dir = temp();
        let store = Store::new(&dir);
        let intent = PromptIntent::new("s1", "hello");
        let mut p = Persisted::default();
        p.unsent.push((&intent).into());
        let mut ps = ProfileSaved::default();
        ps.drafts.insert("s1".into(), "half typed".into());
        ps.inbox_seen = Some(12.5);
        p.profiles.insert("default".into(), ps);
        store.save(&p).unwrap();
        let back = store.load();
        assert_eq!(back, p);
        assert_eq!(PromptIntent::from(back.unsent[0].clone()), intent);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_file_is_empty_and_a_corrupt_one_is_kept_aside() {
        let dir = temp();
        let store = Store::new(&dir);
        assert_eq!(store.load(), Persisted::default());
        fs::write(dir.join("state.json"), b"{ not json").unwrap();
        assert_eq!(store.load(), Persisted::default());
        assert!(
            dir.join("state.json.bad").exists(),
            "the bad file is preserved"
        );
        assert!(!dir.join("state.json").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn the_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp();
        Store::new(&dir).save(&Persisted::default()).unwrap();
        let mode = fs::metadata(dir.join("state.json"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unknown_future_fields_are_ignored() {
        let dir = temp();
        fs::write(
            dir.join("state.json"),
            br#"{"unsent":[],"drafts":{"a":"b"},"future":1}"#,
        )
        .unwrap();
        let mut p = Store::new(&dir).load();
        assert_eq!(p.drafts["a"], "b");
        p.migrate_drafts("default");
        assert!(p.drafts.is_empty());
        assert_eq!(
            p.profiles["default"].drafts["a"], "b",
            "old drafts move to the start profile"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
