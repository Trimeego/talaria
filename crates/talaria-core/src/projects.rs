//! Projects (ADR 0010): Hermes's own per-profile projects, as `projects.tree` and
//! `projects.project_sessions` report them, and the sidebar's view preferences.
//!
//! Parsing is lenient (a field missing or of another type is skipped, not an error): the tree carries
//! many fields Talaria does not use, and a newer gateway may add more.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The `id` of the "Home" node: sessions that belong to no project.
pub const NO_PROJECT: &str = "__no_project__";

/// A session as a project lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectSession {
    pub id: String,
    pub title: String,
    pub preview: Option<String>,
    pub last_active: f64,
    /// The model it uses, as Hermes names it.
    pub model: Option<String>,
}

/// One project in the overview.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    /// A codicon name, as Hermes Desktop stores it (`rocket`, `beaker`, …).
    pub icon: Option<String>,
    /// A CSS colour, as Hermes Desktop stores it (`hsl(…)` or `#rrggbb`).
    pub color: Option<String>,
    pub path: Option<String>,
    /// Every folder of the project (the primary one included), when the tree lists them.
    pub folders: Vec<String>,
    /// A group Hermes made for a repo or folder that is not a project.
    pub is_auto: bool,
    /// The "Home" group: sessions that belong to no project.
    pub is_home: bool,
    pub session_count: u64,
    pub last_active: f64,
    /// The few most recent sessions, newest first.
    pub preview: Vec<ProjectSession>,
}

/// A branch or worktree of a repo, with its sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub id: String,
    pub label: String,
    pub path: Option<String>,
    pub is_main: bool,
    pub is_git: bool,
    pub sessions: Vec<ProjectSession>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Repo {
    pub id: String,
    pub label: String,
    pub path: Option<String>,
    pub lanes: Vec<Lane>,
}

/// A project the user navigated into, fully listed.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectDetail {
    pub summary: ProjectSummary,
    pub repos: Vec<Repo>,
}

impl ProjectDetail {
    /// Every session of the project, in lane order.
    pub fn session_ids(&self) -> impl Iterator<Item = &str> {
        self.repos
            .iter()
            .flat_map(|r| &r.lanes)
            .flat_map(|l| &l.sessions)
            .map(|s| s.id.as_str())
    }
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k)
        .and_then(Value::as_str)
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}

fn b(v: &Value, k: &str) -> bool {
    v.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn arr<'a>(v: &'a Value, k: &str) -> impl Iterator<Item = &'a Value> {
    v.get(k).and_then(Value::as_array).into_iter().flatten()
}

fn session(v: &Value) -> Option<ProjectSession> {
    if b(v, "archived") {
        return None;
    }
    Some(ProjectSession {
        id: s(v, "id")?,
        title: s(v, "title").unwrap_or_default(),
        preview: s(v, "preview"),
        last_active: f(v, "last_active").max(f(v, "started_at")),
        model: s(v, "model"),
    })
}

fn summary(v: &Value) -> Option<ProjectSummary> {
    let id = s(v, "id")?;
    let is_home = b(v, "isNoProject") || id == NO_PROJECT;
    let mut preview: Vec<ProjectSession> = arr(v, "previewSessions").filter_map(session).collect();
    preview.sort_by(|a, b| b.last_active.total_cmp(&a.last_active));
    Some(ProjectSummary {
        name: s(v, "label")
            .or_else(|| s(v, "name"))
            .unwrap_or_else(|| id.clone()),
        id,
        icon: s(v, "icon"),
        color: s(v, "color"),
        folders: {
            let mut all: Vec<String> = arr(v, "folders")
                .filter_map(|f| f.as_str().map(str::to_owned).or_else(|| s(f, "path")))
                .collect();
            if let Some(p) = s(v, "path") {
                if !all.contains(&p) {
                    all.insert(0, p);
                }
            }
            all
        },
        path: s(v, "path"),
        is_auto: b(v, "isAuto"),
        is_home,
        session_count: v.get("sessionCount").and_then(Value::as_u64).unwrap_or(0),
        last_active: f(v, "lastActive"),
        preview,
    })
}

/// The overview from a `projects.tree` result: what Hermes Desktop shows (an automatic group only
/// when it has sessions), real projects first by name, then automatic groups by recent activity,
/// then Home. Also returns the profile's active project.
pub fn parse_tree(v: &Value) -> (Vec<ProjectSummary>, Option<String>) {
    let mut all: Vec<ProjectSummary> = arr(v, "projects")
        .filter_map(summary)
        .filter(|p| p.is_home || !p.is_auto || p.session_count > 0)
        .collect();
    if !all.iter().any(|p| p.is_home) {
        all.push(empty_home());
    }
    sort_overview(&mut all, ProjectOrder::Name);
    (all, s(v, "active_id"))
}

/// How the Projects overview orders its cards (`ViewPrefs.project_order`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectOrder {
    /// Home, then real projects A–Z (case ignored), then folder groups A–Z.
    #[default]
    Name,
    /// Home, then every project and folder group, most recently active first.
    Recent,
}

/// The overview's order. Home (the scratch area) always leads.
pub fn sort_overview(all: &mut [ProjectSummary], order: ProjectOrder) {
    all.sort_by(|a, b| {
        (!a.is_home).cmp(&!b.is_home).then_with(|| match order {
            ProjectOrder::Recent => b.last_active.total_cmp(&a.last_active),
            ProjectOrder::Name => a
                .is_auto
                .cmp(&b.is_auto)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        })
    });
}

/// The one project a folder belongs to: the project or folder group with the deepest folder holding
/// it, else Home. A folder at or above a home folder never owns anything (as for terminals), so what is
/// made in the home folder is Home's. One owner, so an item is drawn on one card only.
pub fn folder_owner<'a>(cwd: &str, projects: &[&'a ProjectSummary]) -> &'a str {
    let mut best: Option<(&'a str, usize)> = None;
    if !cwd.is_empty() {
        for p in projects.iter().filter(|p| !p.is_home) {
            for f in p.folders.iter().filter(|f| !crate::terminals::too_broad(f)) {
                if talaria_rex::is_under(cwd, f) {
                    let depth = f.trim_end_matches('/').len();
                    if best.is_none_or(|(_, d)| depth > d) {
                        best = Some((p.id.as_str(), depth));
                    }
                }
            }
        }
    }
    best.map_or(NO_PROJECT, |(id, _)| id)
}

/// Hermes's Home group, made by Talaria when Hermes leaves it out (it does while Home has no sessions):
/// every profile has a scratch area for sessions with no project folder.
pub fn empty_home() -> ProjectSummary {
    ProjectSummary {
        id: NO_PROJECT.to_owned(),
        name: "Home".to_owned(),
        icon: None,
        color: None,
        path: None,
        folders: Vec::new(),
        is_auto: false,
        is_home: true,
        session_count: 0,
        last_active: 0.0,
        preview: Vec::new(),
    }
}

/// Folder groups the user hid from the Projects view, by id (the folder's path). Hermes makes such
/// a group for any folder with sessions and keeps no record of it, so there is nothing to remove:
/// like Hermes Desktop, Talaria remembers not to show it. A hidden folder stays hidden when new
/// sessions start in it.
pub type Hidden = std::collections::BTreeSet<String>;

/// Whether `p` is a folder group the user hid. A real project is never hidden, so making a project
/// of a hidden folder shows it again.
pub fn is_hidden(p: &ProjectSummary, hidden: &Hidden) -> bool {
    p.is_auto && !p.is_home && hidden.contains(&p.id)
}

/// A project from a `projects.project_sessions` result (`{"project": …}`), or None when the gateway
/// no longer knows it.
pub fn parse_detail(v: &Value) -> Option<ProjectDetail> {
    let p = v.get("project").filter(|p| !p.is_null())?;
    let summary = summary(p)?;
    let repos = arr(p, "repos")
        .filter_map(|r| {
            Some(Repo {
                id: s(r, "id")?,
                label: s(r, "label").unwrap_or_default(),
                path: s(r, "path"),
                lanes: arr(r, "groups")
                    .filter_map(|g| {
                        let mut sessions: Vec<ProjectSession> =
                            arr(g, "sessions").filter_map(session).collect();
                        sessions.sort_by(|a, b| b.last_active.total_cmp(&a.last_active));
                        Some(Lane {
                            id: s(g, "id")?,
                            label: s(g, "label").unwrap_or_default(),
                            path: s(g, "path"),
                            is_main: b(g, "isMain"),
                            is_git: b(g, "isGit"),
                            sessions,
                        })
                    })
                    .collect(),
            })
        })
        .collect();
    Some(ProjectDetail { summary, repos })
}

/// How many sessions per project the overview asks Hermes for: enough that a session stays on its
/// card until the user dismisses it, not only while it is one of the newest few.
pub const CARD_LIMIT: u64 = 100;

/// When dismissals start, sessions idle for longer than this begin dismissed (once per profile), so
/// the cards do not fill with months of old sessions.
pub const SEED_IDLE_SECS: f64 = 7.0 * 24.0 * 3600.0;

/// Sessions the user took off their project's card, with each one's `last_active` when they did.
/// Activity after that brings a session back.
pub type Dismissed = std::collections::BTreeMap<String, f64>;

/// Whether `s` is off its card: dismissed, and idle since.
pub fn is_dismissed(s: &ProjectSession, dismissed: &Dismissed) -> bool {
    dismissed.get(&s.id).is_some_and(|at| s.last_active <= *at)
}

/// What a project's card in the overview lists: every session Hermes sent that the user has not
/// dismissed, newest first.
pub fn card_sessions<'a>(p: &'a ProjectSummary, dismissed: &Dismissed) -> Vec<&'a ProjectSession> {
    p.preview
        .iter()
        .filter(|s| !is_dismissed(s, dismissed))
        .collect()
}

/// The first time dismissals apply to a profile: sessions idle since before `now - SEED_IDLE_SECS`
/// start dismissed. Returns how many.
pub fn seed_dismissed(projects: &[ProjectSummary], dismissed: &mut Dismissed, now: f64) -> usize {
    let mut n = 0;
    for s in projects.iter().flat_map(|p| &p.preview) {
        if s.last_active < now - SEED_IDLE_SECS && !dismissed.contains_key(&s.id) {
            dismissed.insert(s.id.clone(), s.last_active);
            n += 1;
        }
    }
    n
}

/// Forgets dismissals of sessions no card lists any more (deleted, archived, or older than the
/// newest [`CARD_LIMIT`]). One that comes back with new activity shows again anyway. Returns whether
/// anything was forgotten.
pub fn prune_dismissed(projects: &[ProjectSummary], dismissed: &mut Dismissed) -> bool {
    let listed: std::collections::HashSet<&str> = projects
        .iter()
        .flat_map(|p| &p.preview)
        .map(|s| s.id.as_str())
        .collect();
    let before = dismissed.len();
    dismissed.retain(|id, _| listed.contains(id.as_str()));
    dismissed.len() != before
}

/// The folder a new session starts in when the user did not pick one: the project the sidebar is in
/// (Projects view), else the selected session's own folder when that is inside a project, else
/// none (Hermes's default, which lands in Home). Hermes files sessions into projects by folder, so
/// without this a session made with ⌘N inside a project never shows in it.
pub fn new_session_folder(
    projects: &[ProjectSummary],
    entered: Option<&str>,
    selected_cwd: Option<&str>,
) -> Option<String> {
    let real = |p: &&ProjectSummary| !p.is_home;
    if entered == Some(NO_PROJECT) {
        return None; // Home is the scratch area: no folder, whatever is selected
    }
    if let Some(id) = entered {
        if let Some(p) = projects.iter().filter(real).find(|p| p.id == id) {
            return p.path.clone().or_else(|| p.folders.first().cloned());
        }
    }
    let cwd = selected_cwd?;
    projects
        .iter()
        .filter(real)
        .any(|p| p.folders.iter().any(|f| talaria_rex::is_under(cwd, f)))
        .then(|| cwd.to_owned())
}

/// Hermes Desktop's project colours: twelve hues, 30° apart, at its saturation and lightness.
pub fn swatches() -> Vec<String> {
    (0..12)
        .map(|i| format!("hsl({} 68% 58%)", i * 30))
        .collect()
}

/// A change to a project's name or look. `Some(None)` clears the icon or colour.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjectEdit {
    pub name: Option<String>,
    pub icon: Option<Option<String>>,
    pub color: Option<Option<String>>,
}

/// The gateway call that applies `edit` to `p`. A real project is patched with `projects.update`
/// (null leaves a field alone, `""` clears it). A folder group Hermes made automatically has no
/// record to patch, so, as Hermes Desktop does, the change adopts it: `projects.create` with the
/// folder, carrying its current look so setting one field does not wipe the other. None for Home,
/// or a group without a folder.
pub fn edit_call(p: &ProjectSummary, edit: &ProjectEdit) -> Option<(&'static str, Value)> {
    let clear = |f: &Option<Option<String>>| match f {
        None => Value::Null,
        Some(None) => Value::String(String::new()),
        Some(Some(v)) => Value::String(v.clone()),
    };
    if p.is_home {
        return None;
    }
    if !p.is_auto {
        let mut v = serde_json::json!({ "id": p.id });
        if let Some(n) = &edit.name {
            v["name"] = Value::String(n.clone());
        }
        if edit.icon.is_some() {
            v["icon"] = clear(&edit.icon);
        }
        if edit.color.is_some() {
            v["color"] = clear(&edit.color);
        }
        return Some(("projects.update", v));
    }
    let path = p.path.clone()?;
    let pick = |f: &Option<Option<String>>, now: &Option<String>| match f {
        None => now.clone(),
        Some(v) => v.clone(),
    };
    Some((
        "projects.create",
        serde_json::json!({
            "name": edit.name.clone().unwrap_or_else(|| p.name.clone()),
            "folders": [path],
            "primary_path": path,
            "icon": pick(&edit.icon, &p.icon),
            "color": pick(&edit.color, &p.color),
            "use": false,
        }),
    ))
}

/// A new project for a folder the user picked: named after the folder (renamed later if wanted).
pub fn create_call(folder: &str) -> Value {
    let name = folder
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("Project");
    serde_json::json!({ "name": name, "folders": [folder], "primary_path": folder, "use": false })
}

/// An sRGB colour, each channel 0–1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

/// Parses the colours Hermes Desktop stores: `#rgb`, `#rrggbb` and `hsl(H S% L%)` (commas allowed).
pub fn parse_color(c: &str) -> Option<Rgb> {
    let c = c.trim();
    if let Some(hex) = c.strip_prefix('#') {
        let hex: String = match hex.len() {
            3 => hex.chars().flat_map(|ch| [ch, ch]).collect(),
            6 => hex.to_owned(),
            _ => return None,
        };
        let n = u32::from_str_radix(&hex, 16).ok()?;
        let ch = |shift: u32| ((n >> shift) & 0xff) as f32 / 255.0;
        return Some(Rgb {
            r: ch(16),
            g: ch(8),
            b: ch(0),
        });
    }
    let inner = c.strip_prefix("hsl(")?.strip_suffix(')')?;
    let parts: Vec<f32> = inner
        .split(|ch: char| ch == ',' || ch.is_whitespace() || ch == '/')
        .filter(|p| !p.is_empty())
        .take(3)
        .map(|p| {
            p.trim_end_matches("deg")
                .trim_end_matches('%')
                .parse::<f32>()
        })
        .collect::<Result<_, _>>()
        .ok()?;
    let [h, sat, l] = parts[..] else { return None };
    let (h, sat, l) = (h.rem_euclid(360.0) / 360.0, sat / 100.0, l / 100.0);
    let q = if l < 0.5 {
        l * (1.0 + sat)
    } else {
        l + sat - l * sat
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    Some(Rgb {
        r: hue(h + 1.0 / 3.0),
        g: hue(h),
        b: hue(h - 1.0 / 3.0),
    })
}

/// What the sidebar's middle block lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Focus {
    #[default]
    Projects,
    Recent,
    /// Every artifact of the profile, dismissed ones included.
    Artifacts,
    Archived,
}

/// Where the session sidebar sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidebarPlace {
    #[default]
    Left,
    Right,
    Hidden,
}

/// How the main area is divided: the conversation alone (a terminal takes its place when picked), or the
/// conversation with a terminal docked beside it or below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaneLayout {
    #[default]
    Single,
    /// Conversation and terminal side by side.
    Split,
    /// Conversation over a terminal.
    Deck,
}

impl PaneLayout {
    pub const ALL: [PaneLayout; 3] = [PaneLayout::Single, PaneLayout::Split, PaneLayout::Deck];

    pub fn label(self) -> &'static str {
        match self {
            PaneLayout::Single => "One pane",
            PaneLayout::Split => "Conversation and terminal side by side",
            PaneLayout::Deck => "Conversation over terminal",
        }
    }

    /// A terminal has its own place, so picking one keeps the conversation on screen.
    pub fn docks(self) -> bool {
        self != PaneLayout::Single
    }
}

/// The chrome's colour family, in both its light and dark forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tint {
    /// Night blue in the dark, blue-tinted paper in the light: the original.
    #[default]
    Blue,
    /// Neutral greys.
    Charcoal,
    /// Near black in the dark, plain white in the light.
    Midnight,
}

impl Tint {
    pub const ALL: [Tint; 3] = [Tint::Blue, Tint::Charcoal, Tint::Midnight];

    pub fn label(self) -> &'static str {
        match self {
            Tint::Blue => "Blue",
            Tint::Charcoal => "Charcoal",
            Tint::Midnight => "Midnight black",
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }
}

/// Light or dark: macOS's choice, or one locked by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Appearance::System => "Match macOS appearance",
            Appearance::Light => "Always light",
            Appearance::Dark => "Always dark",
        }
    }

    /// Whether to draw light, given whether macOS is in light mode.
    pub fn is_light(self, system_light: bool) -> bool {
        match self {
            Appearance::System => system_light,
            Appearance::Light => true,
            Appearance::Dark => false,
        }
    }
}

/// The window's layout and the sidebar's grouping, remembered across launches (not per profile).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ViewPrefs {
    #[serde(default)]
    pub focus: Focus,
    #[serde(default)]
    pub sidebar: SidebarPlace,
    /// Where the sidebar goes back to when shown again (Left or Right).
    #[serde(default)]
    pub sidebar_side: SidebarPlace,
    /// Where new terminals open.
    #[serde(default)]
    pub terminals: crate::terminals::TerminalBackend,
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub panes: PaneLayout,
    #[serde(default)]
    pub tint: Tint,
    #[serde(default)]
    pub project_order: ProjectOrder,
    /// 1 once Projects became the default focus (prefs saved before then showed Recent; see `migrate`).
    #[serde(default)]
    pub focus_v: u8,
    /// Get started has been shown once.
    #[serde(default)]
    pub welcomed: bool,
    /// The tour was run, or its offer dismissed: it is not offered again.
    #[serde(default)]
    pub toured: bool,
}

impl ViewPrefs {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Once: prefs saved before Projects was the default open on Projects (the user's call).
    pub fn migrate(&mut self) {
        if self.focus_v == 0 {
            self.focus = Focus::Projects;
            self.focus_v = 1;
        }
    }

    /// ⌘B: hide the sidebar, or bring it back on the side it was on.
    pub fn toggle_sidebar(&mut self) {
        self.sidebar = match self.sidebar {
            SidebarPlace::Hidden => match self.sidebar_side {
                SidebarPlace::Right => SidebarPlace::Right,
                _ => SidebarPlace::Left,
            },
            side => {
                self.sidebar_side = side;
                SidebarPlace::Hidden
            }
        };
    }

    /// ⌘\: move the sidebar to the other side (showing it if hidden).
    pub fn swap_side(&mut self) {
        let now = match self.sidebar {
            SidebarPlace::Hidden => self.sidebar_side,
            s => s,
        };
        self.sidebar = if now == SidebarPlace::Right {
            SidebarPlace::Left
        } else {
            SidebarPlace::Right
        };
        self.sidebar_side = self.sidebar;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_saved_view_from_before_pane_layouts_reads_as_one_pane() {
        let v: ViewPrefs =
            serde_json::from_str(r#"{"focus":"projects","sidebar":"right"}"#).unwrap();
        assert_eq!(v.panes, PaneLayout::Single);
        let back: ViewPrefs = serde_json::from_str(
            &serde_json::to_string(&ViewPrefs {
                panes: PaneLayout::Deck,
                ..v
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(back.panes, PaneLayout::Deck);
        assert!(PaneLayout::Split.docks() && !PaneLayout::Single.docks());
    }

    use super::*;
    use serde_json::json;

    fn node(id: &str, label: &str, auto: bool, count: u64) -> Value {
        json!({ "id": id, "label": label, "isAuto": auto, "isNoProject": id == NO_PROJECT,
                "icon": null, "color": null, "path": null, "sessionCount": count,
                "lastActive": count as f64, "repos": [], "previewSessions": [], "sessionIds": [] })
    }

    #[test]
    fn the_overview_shows_projects_then_busy_folders_then_home() {
        let mut kraft = node("p_1", "kraft", false, 0);
        kraft["icon"] = json!("rocket");
        kraft["previewSessions"] = json!([
            { "id": "a", "title": "older", "last_active": 1.0, "archived": false },
            { "id": "b", "title": "newer", "last_active": 5.0 },
            { "id": "c", "title": "gone", "last_active": 9.0, "archived": true }
        ]);
        let tree = json!({ "active_id": "p_1", "projects": [
            node(NO_PROJECT, "Home", false, 6),
            node("/w/quiet", "quiet", true, 0),
            node("/w/busy", "busy", true, 4),
            node("/w/busier", "busier", true, 9),
            node("p_2", "Atlas", false, 2),
            kraft,
        ]});
        let (list, active) = parse_tree(&tree);
        let names: Vec<&str> = list.iter().map(|p| p.name.as_str()).collect();
        // Home (the scratch area) leads, then projects A–Z, then folder groups A–Z.
        assert_eq!(names, ["Home", "Atlas", "kraft", "busier", "busy"]);
        assert_eq!(active.as_deref(), Some("p_1"));
        let mut recent = list.clone();
        sort_overview(&mut recent, ProjectOrder::Recent);
        let names: Vec<&str> = recent.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Home", "busier", "busy", "Atlas", "kraft"]);
        // Hermes leaves Home out while it is empty; Talaria lists it anyway.
        let (bare, _) = parse_tree(&json!({ "projects": [node("p_2", "Atlas", false, 2)] }));
        assert_eq!(
            bare.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            ["Home", "Atlas"]
        );
        let kraft = &list[2];
        assert_eq!(kraft.icon.as_deref(), Some("rocket"));
        let titles: Vec<&str> = kraft.preview.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(
            titles,
            ["newer", "older"],
            "newest first, archived left out"
        );
        assert!(list[0].is_home);
    }

    #[test]
    fn a_projects_lanes_list_their_sessions() {
        // The shape a real gateway returned (paths made up).
        let v = json!({ "project": {
            "color": "#3b82f6", "icon": "beaker", "id": "p_9", "isAuto": false, "isNoProject": false,
            "label": "Demo", "lastActive": 10.0, "path": "/w/demo", "previewSessions": [],
            "repos": [{ "id": "/w/demo", "label": "demo", "path": "/w/demo", "sessionCount": 1,
                "groups": [
                    { "id": "/w/demo::branch::main", "isGit": true, "isKanban": false, "isMain": true,
                      "label": "main", "path": "/w/demo",
                      "sessions": [{ "id": "s1", "title": "hello project", "preview": "hello project",
                                     "last_active": 10.0, "message_count": 2 }] },
                    { "id": "/w/demo-wt::branch::feat", "isGit": true, "isMain": false, "label": "feat",
                      "path": "/w/demo-wt", "sessions": [] }
                ] }],
            "sessionCount": 1, "sessionIds": ["s1"] } });
        let d = parse_detail(&v).expect("a project");
        assert_eq!(d.summary.name, "Demo");
        assert_eq!(d.repos.len(), 1);
        let lanes = &d.repos[0].lanes;
        assert_eq!((lanes[0].label.as_str(), lanes[0].is_main), ("main", true));
        assert_eq!(lanes[0].sessions[0].title, "hello project");
        assert_eq!(d.session_ids().collect::<Vec<_>>(), ["s1"]);
        assert!(parse_detail(&json!({ "project": null })).is_none());
    }

    #[test]
    fn edits_patch_a_project_and_adopt_a_folder_group() {
        let mut p =
            parse_tree(&json!({ "projects": [node("p_1", "Kraft", false, 1)] })).0[1].clone();
        let rename = ProjectEdit {
            name: Some("Kraft 2".into()),
            ..Default::default()
        };
        let (m, v) = edit_call(&p, &rename).unwrap();
        assert_eq!(m, "projects.update");
        assert_eq!(
            v,
            json!({ "id": "p_1", "name": "Kraft 2" }),
            "untouched fields are left out"
        );
        let no_icon = ProjectEdit {
            icon: Some(None),
            ..Default::default()
        };
        assert_eq!(
            edit_call(&p, &no_icon).unwrap().1["icon"],
            json!(""),
            "\"\" clears"
        );

        p.is_auto = true;
        p.id = "/w/kraft".into();
        p.path = Some("/w/kraft".into());
        p.color = Some("#123456".into());
        let icon = ProjectEdit {
            icon: Some(Some("rocket".into())),
            ..Default::default()
        };
        let (m, v) = edit_call(&p, &icon).unwrap();
        assert_eq!(m, "projects.create");
        assert_eq!(v["folders"], json!(["/w/kraft"]));
        assert_eq!(
            (v["icon"].as_str(), v["color"].as_str()),
            (Some("rocket"), Some("#123456"))
        );
        p.is_home = true;
        assert!(edit_call(&p, &icon).is_none(), "Home is not a project");

        assert_eq!(create_call("/w/kraft/")["name"], json!("kraft"));
        assert_eq!(swatches().len(), 12);
        assert!(swatches().iter().all(|s| parse_color(s).is_some()));
    }

    #[test]
    fn hermes_colours_parse() {
        let close = |a: Rgb, b: (f32, f32, f32)| {
            (a.r - b.0).abs() < 0.01 && (a.g - b.1).abs() < 0.01 && (a.b - b.2).abs() < 0.01
        };
        assert!(close(
            parse_color("#3b82f6").unwrap(),
            (0.231, 0.510, 0.965)
        ));
        assert!(close(parse_color("#fff").unwrap(), (1.0, 1.0, 1.0)));
        assert!(close(
            parse_color("hsl(0 100% 50%)").unwrap(),
            (1.0, 0.0, 0.0)
        ));
        assert!(close(
            parse_color("hsl(120, 100%, 25%)").unwrap(),
            (0.0, 0.5, 0.0)
        ));
        assert!(parse_color("teal").is_none());
        assert!(parse_color("#12345").is_none());
    }

    #[test]
    fn the_sidebar_hides_and_comes_back_on_its_side() {
        let mut v = ViewPrefs::default();
        v.swap_side();
        assert_eq!(v.sidebar, SidebarPlace::Right);
        v.toggle_sidebar();
        assert_eq!(v.sidebar, SidebarPlace::Hidden);
        v.toggle_sidebar();
        assert_eq!(v.sidebar, SidebarPlace::Right, "back where it was");
        v.toggle_sidebar();
        v.swap_side();
        assert_eq!(
            v.sidebar,
            SidebarPlace::Left,
            "swapping a hidden sidebar shows it"
        );
        let saved = serde_json::to_string(&ViewPrefs::default()).unwrap();
        assert_eq!(
            serde_json::from_str::<ViewPrefs>("{}").unwrap(),
            ViewPrefs::default()
        );
        assert!(saved.contains("projects"));
        // Prefs saved before Projects was the default open on Projects, once.
        let mut old: ViewPrefs = serde_json::from_str(r#"{"focus":"recent"}"#).unwrap();
        old.migrate();
        assert_eq!(old.focus, Focus::Projects);
        old.focus = Focus::Recent;
        old.migrate();
        assert_eq!(old.focus, Focus::Recent, "a later choice of Recent stays");
    }

    fn ps(id: &str, at: f64) -> ProjectSession {
        ProjectSession {
            id: id.into(),
            title: id.into(),
            preview: None,
            last_active: at,
            model: None,
        }
    }

    fn proj(
        id: &str,
        folders: &[&str],
        home: bool,
        sessions: Vec<ProjectSession>,
    ) -> ProjectSummary {
        ProjectSummary {
            id: id.into(),
            name: id.into(),
            icon: None,
            color: None,
            path: folders.first().map(|f| f.to_string()),
            folders: folders.iter().map(|f| f.to_string()).collect(),
            is_auto: false,
            is_home: home,
            session_count: sessions.len() as u64,
            last_active: 0.0,
            preview: sessions,
        }
    }

    #[test]
    fn a_card_keeps_every_session_until_dismissed_and_activity_brings_one_back() {
        let mut p = proj(
            "p",
            &["/w/p"],
            false,
            vec![ps("a", 50.0), ps("b", 40.0), ps("c", 30.0), ps("d", 20.0)],
        );
        let mut dismissed = Dismissed::new();
        let ids = |p: &ProjectSummary, d: &Dismissed| -> Vec<String> {
            card_sessions(p, d).iter().map(|s| s.id.clone()).collect()
        };
        // More than three: the fourth (yesterday's reminder) stays.
        assert_eq!(ids(&p, &dismissed), ["a", "b", "c", "d"]);
        dismissed.insert("d".into(), 20.0);
        assert_eq!(ids(&p, &dismissed), ["a", "b", "c"]);
        // New activity in the dismissed session puts it back.
        p.preview[3].last_active = 60.0;
        assert_eq!(ids(&p, &dismissed), ["a", "b", "c", "d"]);
    }

    #[test]
    fn seeding_dismisses_only_long_idle_sessions_and_pruning_forgets_unlisted_ones() {
        let now = 1_000_000.0;
        let list = vec![proj(
            "p",
            &["/w/p"],
            false,
            vec![
                ps("new", now - 3600.0),
                ps("old", now - SEED_IDLE_SECS - 1.0),
            ],
        )];
        let mut d = Dismissed::new();
        assert_eq!(seed_dismissed(&list, &mut d, now), 1);
        assert!(d.contains_key("old") && !d.contains_key("new"));
        d.insert("gone".into(), 1.0);
        assert!(prune_dismissed(&list, &mut d));
        assert!(!d.contains_key("gone") && d.contains_key("old"));
        assert!(!prune_dismissed(&list, &mut d));
    }

    #[test]
    fn a_new_session_starts_in_the_project_the_user_is_in() {
        let list = vec![
            proj("p", &["/w/p", "/w/p-extra"], false, vec![]),
            proj(NO_PROJECT, &[], true, vec![]),
        ];
        // Inside a project: its primary folder.
        assert_eq!(
            new_session_folder(&list, Some("p"), None).as_deref(),
            Some("/w/p")
        );
        // Home is not a folder to start in.
        assert_eq!(new_session_folder(&list, Some(NO_PROJECT), None), None);
        assert_eq!(
            new_session_folder(&list, Some(NO_PROJECT), Some("/w/p-extra/src")),
            None,
            "inside Home a new session has no folder, whatever is selected"
        );
        // Otherwise the selected session's folder, when a project owns it.
        assert_eq!(
            new_session_folder(&list, None, Some("/w/p-extra/src")).as_deref(),
            Some("/w/p-extra/src")
        );
        assert_eq!(new_session_folder(&list, None, Some("/tmp/x")), None);
        assert_eq!(new_session_folder(&list, None, None), None);
    }
}
