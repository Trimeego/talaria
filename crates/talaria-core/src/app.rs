//! Whole-app state: connection, session list and the open sessions. The UI reads it and dispatches
//! gateway messages and user actions into it; nothing here touches the network.

use std::collections::HashMap;

use talaria_gateway::supervisor::{ConnState, Msg};
use talaria_protocol::types::CanonicalSessionListRow;

use crate::transcript::Row;

use crate::session::{Activity, SessionView};

/// One row of the sidebar.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRow {
    /// Durable id: what resume, mutate and delete address.
    pub session_id: String,
    pub title: String,
    pub preview: Option<String>,
    /// The agent's last reply (for a scheduled run: its result).
    pub last_reply: Option<String>,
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

/// The connection, as far as the splash screen cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    Connecting,
    Connected,
    Trouble,
}

fn loading_step(
    link: Link,
    listed: bool,
    needs_projects: bool,
    projects: bool,
) -> Option<&'static str> {
    match link {
        Link::Trouble => None,
        Link::Connecting => Some("Connecting to Hermes…"),
        Link::Connected if !listed => Some("Loading your sessions…"),
        Link::Connected if needs_projects && !projects => Some("Loading your projects…"),
        Link::Connected => None,
    }
}

impl From<&CanonicalSessionListRow> for SessionRow {
    fn from(r: &CanonicalSessionListRow) -> Self {
        Self {
            session_id: r.session_id.clone(),
            title: r.title.clone(),
            preview: r.preview.clone(),
            last_reply: r.last_reply.clone(),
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
    /// What a search found.
    Results,
}

/// The profile every connection and state belongs to unless another is named.
pub const DEFAULT_PROFILE: &str = "default";

/// One Hermes profile, as `profiles.list` reports it.
/// A session search: titles match, as `session.list` does for stored history.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub query: String,
    /// The gateway's answer, and the query it answered. Until it arrives (or when a newer query is
    /// typed) the sidebar filters the sessions it already has.
    pub results: Option<(String, Vec<SessionRow>)>,
    /// Matches inside conversations (Hermes's full-text search, `GET /api/sessions/search`), and
    /// the query they answer.
    pub hits: Option<(String, Vec<Hit>)>,
    /// Why the search inside conversations failed, for the query it was asked for.
    pub hits_error: Option<(String, String)>,
}

/// A conversation whose messages match a search: its newest matching snippet. Transcript text:
/// shown, never logged.
#[derive(Clone, PartialEq)]
pub struct Hit {
    pub session_id: String,
    pub title: String,
    /// The snippet as pieces, each marked whether it is part of the match.
    pub snippet: Vec<(String, bool)>,
}

impl std::fmt::Debug for Hit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hit")
            .field("session_id", &self.session_id)
            .finish_non_exhaustive()
    }
}

/// Splits Hermes's snippet (`>>>match<<<` around each match) into marked pieces, on one line.
pub fn snippet_parts(s: &str) -> Vec<(String, bool)> {
    let flat: String = s
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    let mut out = Vec::new();
    let mut rest = flat.as_str();
    while let Some(start) = rest.find(">>>") {
        if start > 0 {
            out.push((rest[..start].to_owned(), false));
        }
        let after = &rest[start + 3..];
        match after.find("<<<") {
            Some(end) => {
                out.push((after[..end].to_owned(), true));
                rest = &after[end + 3..];
            }
            None => {
                out.push((after.to_owned(), true));
                rest = "";
            }
        }
    }
    if !rest.is_empty() {
        out.push((rest.to_owned(), false));
    }
    out
}

/// `GET /api/sessions/search`'s results as hits, one per conversation.
pub fn hits_from(v: &serde_json::Value) -> Vec<Hit> {
    let mut seen = std::collections::HashSet::new();
    v.get("results")
        .and_then(serde_json::Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    let s = |k: &str| {
                        r.get(k)
                            .and_then(serde_json::Value::as_str)
                            .unwrap_or_default()
                    };
                    let id = s("session_id");
                    if id.is_empty() || !seen.insert(id.to_owned()) {
                        return None;
                    }
                    Some(Hit {
                        session_id: id.to_owned(),
                        title: s("title").to_owned(),
                        snippet: snippet_parts(s("snippet")),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Completions for the `/` text a session's composer held when they were asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashMenu {
    pub session_id: String,
    /// The text the completions answer. They stay useful while the user types on from it.
    pub text: String,
    /// Request order; an older answer never replaces a newer one.
    pub seq: u64,
    pub completions: talaria_gateway::slash::Completions,
}

impl AppState {
    /// Keeps `menu` unless a newer request has already answered.
    pub fn set_slash_menu(&mut self, menu: SlashMenu) {
        if self.slash.as_ref().is_none_or(|m| m.seq <= menu.seq) {
            self.slash = Some(menu);
        }
    }
}

/// One provider's models in the picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderModels {
    pub slug: String,
    pub name: String,
    pub models: Vec<String>,
    pub warning: Option<String>,
}

/// What the model picker offers, with the session's live provider and model marked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelOptions {
    pub model: String,
    pub provider: String,
    pub providers: Vec<ProviderModels>,
}

impl ModelOptions {
    pub fn from_result(r: &talaria_protocol::types::ModelOptionsResult) -> Self {
        Self {
            model: r.model.clone(),
            provider: r.provider.clone(),
            providers: r
                .providers
                .iter()
                .filter(|p| !p.models.is_empty())
                .map(|p| ProviderModels {
                    slug: p.slug.clone(),
                    name: if p.name.is_empty() {
                        p.slug.clone()
                    } else {
                        p.name.clone()
                    },
                    models: p.models.clone(),
                    warning: p.warning.clone().filter(|w| !w.is_empty()),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileInfo {
    pub name: String,
    pub is_default: bool,
    pub model: Option<String>,
    pub provider: Option<String>,
    /// The SSH remote it lives on (its alias); None is this Mac.
    pub machine: Option<String>,
}

impl ProfileInfo {
    /// The connection key (`work`, `default@lab`): what states, drafts and actions are filed under.
    pub fn key(&self) -> String {
        crate::machines::key(&self.name, self.machine.as_deref())
    }
}

/// Reads a `profiles.list` result. Rows without a usable name are skipped; the default profile is
/// first, the rest in name order, so the switcher is stable.
pub fn parse_profiles(result: &serde_json::Value) -> Vec<ProfileInfo> {
    let mut out: Vec<ProfileInfo> = result
        .get("profiles")
        .and_then(|p| p.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let name = r.get("name")?.as_str()?.to_owned();
            crate::is_plain_profile_name(&name).then(|| ProfileInfo {
                is_default: r
                    .get("is_default")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(name == DEFAULT_PROFILE),
                model: r
                    .get("model")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                provider: r
                    .get("provider")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                machine: None,
                name,
            })
        })
        .collect();
    out.sort_by(|a, b| b.is_default.cmp(&a.is_default).then(a.name.cmp(&b.name)));
    out
}

#[derive(Debug)]
pub struct AppState {
    /// The profile this state belongs to. Its gateway connection is the only one it talks to.
    pub profile: String,
    pub conn: Option<ConnState>,
    /// Whether a session list has arrived yet (an empty list counts): until then the sidebar is not
    /// known to be empty, only not loaded.
    pub listed: bool,
    /// Sidebar order: pinned first, then most recently active.
    pub sessions: Vec<SessionRow>,
    /// Scheduled-task sessions the last refresh returned. Not shown in Recents; for a Scheduled view.
    pub scheduled: Vec<SessionRow>,
    /// Titles of runs Hermes has not titled yet (it does when a run ends), by session.
    pub run_titles: HashMap<String, String>,
    /// Sessions only the hidden listing returns: archived (or otherwise hidden) by the user.
    pub archived: Vec<SessionRow>,
    /// This profile's projects (overview order), once `projects.tree` answered; and its active one.
    pub projects: Option<Vec<crate::projects::ProjectSummary>>,
    pub active_project: Option<String>,
    /// The project the sidebar is navigated into, and its listing once loaded.
    pub entered_project: Option<String>,
    pub project_detail: Option<crate::projects::ProjectDetail>,
    /// What the gateway said when a project change failed (shown in the Projects view until the next
    /// change works).
    pub project_error: Option<String>,
    /// The provider/model inventory for the picker, once asked for.
    pub model_options: Option<ModelOptions>,
    /// Slash-command completions for what is being typed, newest request wins.
    pub slash: Option<SlashMenu>,
    /// The sidebar search, when something is typed in it.
    pub search: Option<Search>,
    /// Each opened session's token, cost and context counters (`session.usage`), refreshed when a
    /// reply completes.
    pub session_usage: std::collections::HashMap<String, crate::usage::SessionUsage>,
    /// Text a command asked to put in a session's composer (`/undo`). The window takes it once.
    pub prefill: Option<(String, String)>,
    /// A short note for the window to show once (a toast), whatever session is on screen: for an action
    /// the user took that did not happen. Never transcript text, prompts or keys.
    pub note: Option<String>,
    pub open: HashMap<String, SessionView>,
    /// Sessions looked at, the latest first (`release_idle`).
    recent: Vec<String>,
    pub selected: Option<String>,
    /// Composer drafts by session, kept while the user looks at another one.
    pub drafts: HashMap<String, String>,
    /// Sessions Talaria created this run and nobody has written in yet: deleted when the user leaves
    /// them empty (sessions with no messages are of no use; the user asked that they not be kept).
    /// Only Talaria's own: an empty session from another client may be in use there.
    pub created_here: std::collections::HashSet<String>,
    /// When the Inbox was last looked at (a session `last_active_at`); runs after it are new.
    pub inbox_seen: Option<f64>,
    /// Per scheduled job, the run whose card the user dismissed (`job_cards`).
    pub dismissed_runs: std::collections::BTreeMap<String, String>,
    /// Sessions the user took off their project's card (`projects::card_sessions`).
    pub dismissed_sessions: crate::projects::Dismissed,
    /// Artifacts the user took off their project's card (`artifacts::on_card`).
    pub dismissed_artifacts: crate::artifacts::Dismissed,
    /// Whether long-unchanged artifacts were dismissed once, when artifacts first went on cards.
    pub artifacts_seeded: bool,
    /// Whether long-idle sessions were dismissed once, when dismissals first applied to this profile.
    pub cards_seeded: bool,
    /// Folder groups the user hid from the Projects view (saved per profile).
    pub hidden_groups: crate::projects::Hidden,
    /// The models sessions may pick (saved per profile).
    pub models: crate::models::Selectable,
    /// Projects whose card the user folded in the overview (saved per profile; open by default).
    pub folded_projects: std::collections::BTreeSet<String>,
    /// The order the user gave rows inside projects, by lane (saved per profile; `row_order`).
    pub row_orders: crate::row_order::RowOrders,
    /// Icons chosen in Talaria that Hermes Desktop cannot draw, by project id (saved per profile;
    /// `icon_catalog::ProjectIcon`).
    pub project_icons: std::collections::BTreeMap<String, crate::icon_catalog::ProjectIcon>,
    /// The hidden folder groups Hermes listed in the last tree, for the "hidden folders" line that
    /// shows them again. Never in `projects`.
    pub hidden_projects: Vec<crate::projects::ProjectSummary>,
    /// Sessions whose finished turn the user has not looked at yet (saved per profile). Shown as
    /// "New reply" and counted on the badge until the session is looked at.
    pub unseen: std::collections::BTreeSet<String>,
    /// Each listed session's message count when last checked (saved): one that grew while nobody
    /// looked (a turn that ended while Talaria was closed, or in a session it does not follow)
    /// becomes unseen once it stops running.
    pub reply_counts: std::collections::BTreeMap<String, i64>,
    /// The window is in front showing this profile (set by the window). With no management screen
    /// covering it, the selected conversation counts as looked at.
    pub watching: bool,
    /// Sessions looked at since the last list: their next counts are already seen.
    looked_since_list: std::collections::HashSet<String>,
    /// The management screens (scheduled tasks, Inbox, skills, tools, MCP) for this profile.
    pub manage: crate::manage::Manage,
    /// Installing Hermes on this Mac, when the user asked for it after "not installed".
    pub install: crate::hermes_install::Install,
    /// The artifacts plugin's list for this profile and the artifact open in the main pane (ADR 0016).
    pub artifacts: crate::artifacts::Artifacts,
    /// MCP Apps the user allowed (ADR 0021), by their server's `name@version`.
    pub app_approvals: crate::mcp_app::Approvals,
    list_generation: u64,
}

/// How many conversations stay open behind the one on screen (`AppState::release_idle`).
const KEPT_OPEN: usize = 12;

impl Default for AppState {
    fn default() -> Self {
        Self::for_profile(DEFAULT_PROFILE)
    }
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    /// What the first launch still waits for, in words for the splash screen; None once the window
    /// has something true to show. `needs_projects`: the sidebar shows projects. A connection in
    /// trouble ends the wait too, since the window explains it and offers Retry.
    pub fn loading_step(&self, needs_projects: bool) -> Option<&'static str> {
        let link = match &self.conn {
            None | Some(ConnState::Connecting { .. }) => Link::Connecting,
            // Hermes starting its gateway looks like a retry with no reason yet.
            Some(ConnState::Reconnecting { reason: None, .. }) => Link::Connecting,
            Some(ConnState::Connected { .. }) => Link::Connected,
            Some(ConnState::Reconnecting { .. } | ConnState::Failed { .. }) => Link::Trouble,
        };
        loading_step(link, self.listed, needs_projects, self.projects.is_some())
    }

    pub fn for_profile(profile: &str) -> Self {
        Self {
            profile: profile.to_owned(),
            conn: None,
            listed: false,
            sessions: Vec::new(),
            scheduled: Vec::new(),
            run_titles: HashMap::new(),
            archived: Vec::new(),
            projects: None,
            active_project: None,
            entered_project: None,
            project_detail: None,
            project_error: None,
            model_options: None,
            slash: None,
            search: None,
            session_usage: Default::default(),
            prefill: None,
            note: None,
            open: HashMap::new(),
            recent: Vec::new(),
            selected: None,
            drafts: HashMap::new(),
            created_here: Default::default(),
            inbox_seen: None,
            dismissed_runs: Default::default(),
            dismissed_sessions: Default::default(),
            dismissed_artifacts: Default::default(),
            artifacts_seeded: false,
            cards_seeded: false,
            hidden_groups: Default::default(),
            folded_projects: Default::default(),
            row_orders: Default::default(),
            project_icons: Default::default(),
            models: Default::default(),
            hidden_projects: Vec::new(),
            unseen: Default::default(),
            reply_counts: Default::default(),
            watching: false,
            looked_since_list: Default::default(),
            manage: Default::default(),
            install: Default::default(),
            artifacts: Default::default(),
            app_approvals: Default::default(),
            list_generation: 0,
        }
    }

    /// A `projects.tree` result arrived. Returns whether the dismissed sessions changed (to save).
    pub fn set_projects(&mut self, tree: &serde_json::Value) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64());
        self.set_projects_at(tree, now)
    }

    /// [`Self::set_projects`] at time `now` (seconds since the epoch). The first tree of a profile
    /// dismisses long-idle sessions once; every tree forgets dismissals of sessions it no longer lists.
    pub fn set_projects_at(&mut self, tree: &serde_json::Value, now: f64) -> bool {
        let (list, active) = crate::projects::parse_tree(tree);
        let mut changed = false;
        if !self.cards_seeded {
            crate::projects::seed_dismissed(&list, &mut self.dismissed_sessions, now);
            self.cards_seeded = true;
            changed = true;
        }
        changed |= crate::projects::prune_dismissed(&list, &mut self.dismissed_sessions);
        let (hidden, shown) = list
            .into_iter()
            .partition(|p| crate::projects::is_hidden(p, &self.hidden_groups));
        self.hidden_projects = hidden;
        self.projects = Some(shown);
        self.active_project = active;
        changed
    }

    /// Hides a folder group from the Projects view, leaving it if the sidebar is inside. Nothing
    /// changes in Hermes: the folder and its sessions stay. Returns false for anything that is not
    /// a listed folder group (a real project is removed, not hidden).
    pub fn hide_group(&mut self, id: &str) -> bool {
        let Some(list) = self.projects.as_mut() else {
            return false;
        };
        let Some(i) = list
            .iter()
            .position(|p| p.id == id && p.is_auto && !p.is_home)
        else {
            return false;
        };
        let p = list.remove(i);
        self.hidden_groups.insert(p.id.clone());
        self.hidden_projects.push(p);
        if self.entered_project.as_deref() == Some(id) {
            self.enter_project(None);
        }
        true
    }

    /// The icon chosen in Talaria for `p`, while Hermes still holds the codicon written with it.
    pub fn own_icon(&self, p: &crate::projects::ProjectSummary) -> Option<&str> {
        self.project_icons
            .get(&p.id)
            .filter(|i| i.hermes == p.icon)
            .map(|i| i.icon.as_str())
    }

    /// What was keyed by a folder group's id follows it when an edit adopts it as a project.
    pub fn rekey_project(&mut self, old: &str, new: &str) {
        if let Some(i) = self.project_icons.remove(old) {
            self.project_icons.insert(new.to_owned(), i);
        }
        if self.folded_projects.remove(old) {
            self.folded_projects.insert(new.to_owned());
        }
    }

    /// Folds a project's card in the overview, or opens it again.
    pub fn toggle_fold(&mut self, id: &str) {
        if !self.folded_projects.remove(id) {
            self.folded_projects.insert(id.to_owned());
        }
    }

    /// Shows a hidden folder group again (also Undo for hiding it).
    pub fn show_group(&mut self, id: &str) {
        self.hidden_groups.remove(id);
        if let Some(i) = self.hidden_projects.iter().position(|p| p.id == id) {
            let p = self.hidden_projects.remove(i);
            let list = self.projects.get_or_insert_with(Vec::new);
            list.push(p);
            crate::projects::sort_overview(list, crate::projects::ProjectOrder::Name);
        }
    }

    /// Takes an artifact off its project's card until its page gets a new version. It stays in the
    /// project and in the Artifacts list.
    pub fn dismiss_artifact(&mut self, id: &str) {
        if let Some(v) = self.artifacts.get(id).map(|a| a.version) {
            self.dismissed_artifacts.insert(id.to_owned(), v);
        }
    }

    /// Once per profile, when artifacts first go on project cards: those unchanged for over seven days
    /// start dismissed (still listed inside their project and under Artifacts), so a long list does not
    /// flood the cards. True when it ran.
    pub fn seed_artifact_cards(&mut self, now: f64) -> bool {
        if self.artifacts_seeded {
            return false;
        }
        for a in &self.artifacts.list {
            if now - a.changed() > 7.0 * 86_400.0 {
                self.dismissed_artifacts.insert(a.id.clone(), a.version);
            }
        }
        self.artifacts_seeded = true;
        true
    }

    /// Takes every artifact off one project's card. Returns the ids (for Undo).
    pub fn dismiss_artifacts_on_card(&mut self, project_id: &str) -> Vec<String> {
        let shown: Vec<(String, i64)> = self
            .artifacts
            .on_card(project_id, &self.all_projects(), &self.dismissed_artifacts)
            .into_iter()
            .map(|a| (a.id.clone(), a.version))
            .collect();
        let ids = shown.iter().map(|(id, _)| id.clone()).collect();
        self.dismissed_artifacts.extend(shown);
        ids
    }

    /// The projects artifacts are matched against: the overview's and the hidden folder groups.
    pub fn all_projects(&self) -> Vec<&crate::projects::ProjectSummary> {
        self.projects
            .iter()
            .flatten()
            .chain(self.hidden_projects.iter())
            .collect()
    }

    /// Takes a session off its project's card until it has new activity.
    pub fn dismiss_from_card(&mut self, session_id: &str) {
        let at = self.project_session(session_id).map(|s| s.last_active);
        if let Some(at) = at {
            self.dismissed_sessions.insert(session_id.to_owned(), at);
        }
    }

    /// Puts a dismissed session back on its project's card.
    pub fn keep_on_card(&mut self, session_id: &str) {
        self.dismissed_sessions.remove(session_id);
    }

    /// Takes every session off one project's card. Returns the ids dismissed (for Undo).
    pub fn dismiss_all_from_card(&mut self, project_id: &str) -> Vec<String> {
        let Some(p) = self.projects.iter().flatten().find(|p| p.id == project_id) else {
            return Vec::new();
        };
        let shown: Vec<(String, f64)> = crate::projects::card_sessions(p, &self.dismissed_sessions)
            .into_iter()
            .map(|s| (s.id.clone(), s.last_active))
            .collect();
        let ids = shown.iter().map(|(id, _)| id.clone()).collect();
        self.dismissed_sessions.extend(shown);
        ids
    }

    /// A session as the projects (overview or the entered project) list it.
    fn project_session(&self, id: &str) -> Option<&crate::projects::ProjectSession> {
        self.projects
            .iter()
            .flatten()
            .flat_map(|p| &p.preview)
            .chain(
                self.project_detail
                    .iter()
                    .flat_map(|d| &d.repos)
                    .flat_map(|r| &r.lanes)
                    .flat_map(|l| &l.sessions),
            )
            .find(|s| s.id == id)
    }

    /// The folder for a new session the user did not pick one for (`projects::new_session_folder`).
    /// `in_projects`: the sidebar shows Projects, so the entered project counts.
    pub fn new_session_folder(&self, in_projects: bool) -> Option<String> {
        let selected = self.selected.as_deref();
        let cwd = selected.and_then(|id| {
            self.open.get(id).and_then(|v| v.cwd.clone()).or_else(|| {
                self.sessions
                    .iter()
                    .find(|r| r.session_id == id)
                    .and_then(|r| r.cwd.clone())
            })
        });
        crate::projects::new_session_folder(
            self.projects.as_deref().unwrap_or_default(),
            self.entered_project.as_deref().filter(|_| in_projects),
            cwd.as_deref(),
        )
    }

    /// Navigates the sidebar into a project (None: back to all projects). Its listing comes later.
    pub fn enter_project(&mut self, id: Option<String>) {
        if self.entered_project != id {
            self.project_detail = None;
        }
        self.entered_project = id;
    }

    /// A `projects.project_sessions` result for `id` arrived; ignored if the user has moved on.
    pub fn set_project_detail(&mut self, id: &str, v: &serde_json::Value) {
        if self.entered_project.as_deref() == Some(id) {
            self.project_detail = crate::projects::parse_detail(v).or_else(|| {
                // Hermes has no Home while it is empty; Talaria's stands in (an empty scratch area).
                (id == crate::projects::NO_PROJECT).then(|| crate::projects::ProjectDetail {
                    summary: crate::projects::empty_home(),
                    repos: Vec::new(),
                })
            });
        }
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
        self.listed = true;
        let mut seen = std::collections::HashSet::new();
        let mut all: Vec<SessionRow> = Vec::new();
        for r in live.iter().chain(stored) {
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
        // A run in neither list for a moment (it moves from live to stored) is still not a conversation.
        let was_run: Vec<String> = self.scheduled.drain(..).map(|r| r.session_id).collect();
        self.scheduled = all.iter().filter(|r| r.is_scheduled()).cloned().collect();
        self.title_runs();
        // The first time runs are listed, they count as seen: only later runs are new.
        if self.inbox_seen.is_none() {
            self.inbox_seen = crate::manage::newest(&self.scheduled);
        }
        // Runs and other background sessions have their own places, open or not.
        let background: std::collections::HashSet<String> = all
            .iter()
            .filter(|r| !r.is_recent())
            .map(|r| r.session_id.clone())
            .chain(was_run)
            .collect();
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
            if !background.contains(id) && !next.iter().any(|r| &r.session_id == id) {
                if let Some(old) = self.sessions.iter().find(|r| &r.session_id == id) {
                    next.push(old.clone());
                } else {
                    next.push(SessionRow {
                        session_id: id.clone(),
                        title: v.title.clone().unwrap_or_default(),
                        preview: None,
                        last_reply: None,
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
        self.note_replies(&next);
        self.sessions = next;
        true
    }

    /// Names the runs Hermes has not titled yet, in the Inbox and where they are open.
    pub fn title_runs(&mut self) {
        let rows = &self.scheduled;
        self.run_titles
            .retain(|id, _| rows.iter().any(|r| &r.session_id == id));
        for r in &mut self.scheduled {
            if r.title.is_empty() {
                if let Some(t) = self.run_titles.get(&r.session_id) {
                    r.title = t.clone();
                }
            }
            if let Some(v) = self.open.get_mut(&r.session_id) {
                if !r.title.is_empty() {
                    v.title = Some(r.title.clone());
                }
            }
        }
    }

    /// The runs with no title yet.
    pub fn untitled_runs(&self) -> Vec<String> {
        let untitled = self.scheduled.iter().filter(|r| r.title.is_empty());
        untitled.map(|r| r.session_id.clone()).collect()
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
            unsent: self
                .unsent_intents()
                .iter()
                .map(|i| {
                    let mut r = crate::store::IntentRecord::from(i);
                    r.profile = self.profile.clone();
                    r
                })
                .collect(),
            drafts: Default::default(),
            rex_sessions: Default::default(),
            model_icons: Default::default(),
            terminal_panes: Default::default(),
            terminal_names: Default::default(),
            tool_pins: Default::default(),
            editor: None,
            profiles: [(
                self.profile.clone(),
                crate::store::ProfileSaved {
                    drafts: self
                        .drafts
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                    inbox_seen: self.inbox_seen,
                    dismissed_runs: self.dismissed_runs.clone(),
                    dismissed_sessions: self.dismissed_sessions.clone(),
                    dismissed_artifacts: self.dismissed_artifacts.clone(),
                    artifacts_seeded: self.artifacts_seeded,
                    cards_seeded: self.cards_seeded,
                    hidden_groups: self.hidden_groups.clone(),
                    folded_projects: self.folded_projects.clone(),
                    row_orders: self.row_orders.clone(),
                    project_icons: self.project_icons.clone(),
                    models: self.models.clone(),
                    unseen: self.unseen.clone(),
                    reply_counts: self.reply_counts.clone(),
                    pinned_artifacts: self.artifacts.pinned().cloned().collect(),
                    artifact_approvals: self.artifacts.approvals.clone(),
                    app_approvals: self.app_approvals.clone(),
                },
            )]
            .into(),
            active_profile: None,
            view: Default::default(),
        }
    }

    /// What a session is doing. Only sessions opened in this window can be known to be waiting for
    /// input or to have failed; the list says only whether one is running.
    /// What a session is doing, by id: the same answer the session's own sidebar row gives.
    pub fn activity_by_id(&self, id: &str) -> Activity {
        match (
            self.open.get(id),
            self.sessions.iter().find(|r| r.session_id == id),
        ) {
            (Some(v), _) => v.activity(),
            (None, Some(r)) if r.running => Activity::Working,
            _ => Activity::Idle,
        }
    }

    pub fn activity_of(&self, row: &SessionRow) -> Activity {
        match self.open.get(&row.session_id) {
            Some(v) => v.activity(),
            None if row.running => Activity::Working,
            None => Activity::Idle,
        }
    }

    /// Every session this profile knows (listed or open) with what it is doing, for the status socket.
    /// Titles only: no transcript text.
    pub fn status_items(&self) -> Vec<(String, String, Activity)> {
        let mut out: Vec<(String, String, Activity)> = self
            .sessions
            .iter()
            .chain(self.scheduled.iter())
            .map(|r| (r.session_id.clone(), r.title.clone(), self.activity_of(r)))
            .collect();
        for (id, v) in &self.open {
            if !out.iter().any(|(i, _, _)| i == id) {
                out.push((
                    id.clone(),
                    v.title.clone().unwrap_or_default(),
                    v.activity(),
                ));
            }
        }
        out
    }

    /// Whether any session here is waiting on an approval or a question.
    pub fn needs_you(&self) -> bool {
        self.sessions
            .iter()
            .any(|r| self.activity_of(r) == Activity::NeedsInput)
    }

    /// The sidebar, grouped: sessions that need the user first, then pinned, then the rest.
    /// Sets what is typed in the search box; blank clears the search. Returns whether it changed.
    pub fn set_search(&mut self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return self.search.take().is_some();
        }
        match &mut self.search {
            Some(s) if s.query == q => false,
            Some(s) => {
                s.query = q.to_owned();
                true
            }
            None => {
                self.search = Some(Search {
                    query: q.to_owned(),
                    results: None,
                    hits: None,
                    hits_error: None,
                });
                true
            }
        }
    }

    /// Keeps the gateway's answer if it is for the query still typed.
    pub fn set_search_results(&mut self, query: &str, rows: &[CanonicalSessionListRow]) {
        if let Some(s) = self.search.as_mut().filter(|s| s.query == query) {
            s.results = Some((
                query.to_owned(),
                rows.iter().map(SessionRow::from).collect(),
            ));
        }
    }

    /// Keeps the full-text matches if they are for the query still typed.
    pub fn set_search_hits(&mut self, query: &str, hits: Vec<Hit>) {
        if let Some(s) = self.search.as_mut().filter(|s| s.query == query) {
            s.hits = Some((query.to_owned(), hits));
        }
    }

    /// Records that the search inside conversations failed for this query.
    pub fn set_search_hits_failed(&mut self, query: &str, error: String) {
        if let Some(s) = self.search.as_mut().filter(|s| s.query == query) {
            s.hits_error = Some((query.to_owned(), error));
        }
    }

    /// Why the search inside conversations failed, for the query typed now.
    pub fn search_hits_error(&self) -> Option<String> {
        let s = self.search.as_ref()?;
        s.hits_error
            .as_ref()
            .filter(|(q, _)| *q == s.query)
            .map(|(_, e)| format!("Searching inside conversations failed: {e}"))
    }

    /// The conversations matching the search in their messages but not already listed by title.
    pub fn search_hits(&self) -> Vec<Hit> {
        let Some(s) = &self.search else {
            return Vec::new();
        };
        let Some((q, hits)) = &s.hits else {
            return Vec::new();
        };
        if *q != s.query {
            return Vec::new();
        }
        let titled: std::collections::HashSet<String> = self
            .search_rows(s)
            .into_iter()
            .map(|r| r.session_id)
            .collect();
        hits.iter()
            .filter(|h| !titled.contains(&h.session_id))
            .cloned()
            .collect()
    }

    /// The rows a search shows: the gateway's, when it answered this query, else the ones already
    /// known whose title contains it. Background sessions (scheduled runs and the like) stay out.
    fn search_rows(&self, s: &Search) -> Vec<SessionRow> {
        if let Some((q, rows)) = &s.results {
            if *q == s.query {
                return rows
                    .iter()
                    .filter(|r| r.is_recent() && (r.message_count > 0 || self.shows(r)))
                    .cloned()
                    .collect();
            }
        }
        let needle = s.query.to_lowercase();
        self.sessions
            .iter()
            .filter(|r| self.shows(r) && r.title.to_lowercase().contains(&needle))
            .cloned()
            .collect()
    }

    pub fn sidebar_sections(&self) -> Vec<(Section, Vec<(SessionRow, Activity)>)> {
        if let Some(s) = &self.search {
            let rows: Vec<_> = self
                .search_rows(s)
                .into_iter()
                .map(|r| {
                    let a = self.activity_of(&r);
                    (r, a)
                })
                .collect();
            return vec![(Section::Results, rows)];
        }
        let mut needs = Vec::new();
        let mut pinned = Vec::new();
        let mut recents = Vec::new();
        for r in self.sessions.iter().filter(|r| self.shows(r)) {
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

    /// Whether a session holds anything: a message (listed or in its open transcript), a run, a pin,
    /// a draft, an attachment, or a message waiting to go out. One without is dropped from Recents.
    pub fn has_content(&self, session_id: &str) -> bool {
        let row = self
            .sessions
            .iter()
            .find(|r| r.session_id == session_id)
            .is_some_and(|r| r.message_count > 0 || r.running || r.pinned);
        let view = self.open.get(session_id).is_some_and(|v| {
            v.running
                || !v.inputs.is_empty()
                || !v.attachments.is_empty()
                || v.transcript.rows.iter().any(|r| {
                    matches!(
                        r,
                        Row::User { .. }
                            | Row::Assistant { .. }
                            | Row::Tool { .. }
                            | Row::Reasoning { .. }
                    )
                })
        });
        let draft = self
            .drafts
            .get(session_id)
            .is_some_and(|d| !d.trim().is_empty());
        row || view || draft
    }

    /// Whether a listed session shows in Recents (and search): one with content, or the one open.
    fn shows(&self, r: &SessionRow) -> bool {
        self.selected.as_deref() == Some(r.session_id.as_str()) || self.has_content(&r.session_id)
    }

    /// The sessions Talaria made this run that the user has left without writing in: forgotten here,
    /// for the caller to delete. One that has content is never taken, now or later.
    pub fn take_abandoned(&mut self) -> Vec<String> {
        let keep: Vec<String> = self
            .created_here
            .iter()
            .filter(|id| self.has_content(id))
            .cloned()
            .collect();
        for id in keep {
            self.created_here.remove(&id);
        }
        let gone: Vec<String> = self
            .created_here
            .iter()
            .filter(|id| self.selected.as_deref() != Some(id.as_str()))
            .cloned()
            .collect();
        for id in &gone {
            self.created_here.remove(id);
            self.sessions.retain(|r| &r.session_id != id);
            self.open.remove(id);
            self.drafts.remove(id);
        }
        gone
    }

    pub fn session_mut(&mut self, session_id: &str) -> &mut SessionView {
        self.open
            .entry(session_id.to_owned())
            .or_insert_with(|| SessionView::new(session_id))
    }

    pub fn select(&mut self, session_id: &str) {
        self.session_mut(session_id);
        self.selected = Some(session_id.to_owned());
        self.recent.retain(|id| id != session_id);
        self.recent.insert(0, session_id.to_owned());
        self.show_panel(None); // picking a conversation leaves any management screen
        self.mark_looked();
    }

    /// Opens a session without showing it (a phone is looking at it): it is kept like one looked at
    /// here, and a reply read on the phone is read.
    pub fn follow(&mut self, session_id: &str) {
        self.session_mut(session_id);
        self.recent.retain(|id| id != session_id);
        self.recent.insert(0, session_id.to_owned());
        self.unseen.remove(session_id);
    }

    /// Lets go of conversations looked at before the latest [`KEPT_OPEN`], when nothing is going on in
    /// them, and returns their ids (the gateway need not restore them after a reconnect). Selecting
    /// one opens it again. Without this every conversation read since launch stays in memory.
    pub fn release_idle(&mut self) -> Vec<String> {
        let older = self.recent.split_off(self.recent.len().min(KEPT_OPEN));
        let mut gone = Vec::new();
        for id in older {
            let busy = self.created_here.contains(&id)
                || self.open.get(&id).is_some_and(|v| {
                    v.activity() != Activity::Idle
                        || !v.inputs.is_empty()
                        || !v.attachments.is_empty()
                        || v.model_confirm.is_some()
                });
            if busy {
                self.recent.push(id);
            } else {
                self.open.remove(&id);
                self.session_usage.remove(&id);
                gone.push(id);
            }
        }
        gone
    }

    /// Whether the user is looking at this session now: the window is in front, the session is
    /// selected and no management screen covers it.
    pub fn looking_at(&self, session_id: &str) -> bool {
        self.watching && self.selected.as_deref() == Some(session_id) && self.manage.panel.is_none()
    }

    /// Whether a session finished a turn the user has not looked at yet. A session working, waiting
    /// or failed says so instead.
    pub fn unseen_reply(&self, session_id: &str) -> bool {
        self.unseen.contains(session_id) && self.activity_by_id(session_id) == Activity::Idle
    }

    /// The window came to the front (or went behind). Returns whether a session became seen.
    pub fn set_watching(&mut self, on: bool) -> bool {
        self.watching = on;
        self.mark_looked()
    }

    /// The selected session counts as seen when the user is looking at it. Returns whether it was
    /// unseen.
    pub fn mark_looked(&mut self) -> bool {
        let Some(id) = self.selected.clone().filter(|id| self.looking_at(id)) else {
            return false;
        };
        if let Some(n) = self
            .sessions
            .iter()
            .find(|r| r.session_id == id)
            .map(|r| r.message_count)
        {
            self.reply_counts.insert(id.clone(), n);
        }
        self.looked_since_list.insert(id.clone());
        self.unseen.remove(&id)
    }

    /// Notes each listed session's message count: one that grew while the user was not looking at
    /// it, and has stopped running, has a reply they have not seen. A session seen for the first
    /// time counts as seen (no flood of "New reply" when this first applies). Forgets sessions no
    /// longer listed.
    fn note_replies(&mut self, rows: &[SessionRow]) {
        let looked = std::mem::take(&mut self.looked_since_list);
        for r in rows.iter().filter(|r| !r.session_id.is_empty()) {
            let id = &r.session_id;
            if self.looking_at(id) || looked.contains(id) {
                self.reply_counts.insert(id.clone(), r.message_count);
                self.unseen.remove(id);
                continue;
            }
            if r.running {
                continue; // what it adds is judged when it stops
            }
            if let Some(old) = self.reply_counts.insert(id.clone(), r.message_count) {
                if r.message_count > old {
                    self.unseen.insert(id.clone());
                }
            }
        }
        let listed: std::collections::HashSet<&str> =
            rows.iter().map(|r| r.session_id.as_str()).collect();
        self.reply_counts
            .retain(|id, _| listed.contains(id.as_str()));
        let open = &self.open;
        self.unseen
            .retain(|id| listed.contains(id.as_str()) || open.contains_key(id));
    }

    /// Shows a management screen, or the conversation for `None`. Opening the Inbox marks every run
    /// as seen, but runs that were new keep their marker until the Inbox is left.
    pub fn show_panel(&mut self, panel: Option<crate::manage::Panel>) {
        use crate::manage::Panel;
        let was = self.manage.panel;
        if was == Some(Panel::Inbox) && panel != Some(Panel::Inbox) {
            self.manage.inbox_prev = None;
        }
        if panel == Some(Panel::Inbox) && was != Some(Panel::Inbox) {
            self.manage.inbox_prev = self.inbox_seen;
        }
        if panel == Some(Panel::Inbox) {
            if let Some(n) = crate::manage::newest(&self.scheduled) {
                self.inbox_seen = Some(self.inbox_seen.map_or(n, |s| s.max(n)));
            }
        }
        self.manage.panel = panel;
        self.mark_looked(); // back at the conversation
    }

    /// Scheduled-task runs not yet looked at.
    pub fn inbox_new(&self) -> usize {
        crate::manage::inbox(&self.scheduled, self.inbox_seen)
            .iter()
            .filter(|(_, n)| *n)
            .count()
    }

    pub fn selected_view(&self) -> Option<&SessionView> {
        self.selected.as_ref().and_then(|id| self.open.get(id))
    }

    /// Applies one supervisor message. A server request is not handled here: it carries a one-shot
    /// responder that the gateway layer must answer.
    pub fn apply(&mut self, msg: Msg) -> Option<talaria_gateway::rpc::ServerRequest> {
        match msg {
            Msg::State(s) => {
                // A lost connection unsubscribes every session; each counts as resumed again only
                // when its re-attach snapshot arrives, so one whose restore failed reopens when
                // it is selected rather than sitting frozen.
                if !matches!(s, ConnState::Connected { .. }) {
                    for v in self.open.values_mut() {
                        v.resumed = false;
                    }
                }
                self.conn = Some(s);
            }
            Msg::Event { frame, .. } => {
                if let Some(id) = frame.session_id.clone() {
                    // A turn that ends while the user is not looking leaves a reply to see.
                    if frame.kind == "message.complete" {
                        if self.looking_at(&id) {
                            self.mark_looked();
                        } else {
                            self.unseen.insert(id.clone());
                        }
                    }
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
mod search_hit_tests {
    use super::*;

    #[test]
    fn a_lost_connection_leaves_sessions_to_be_reopened_until_reattached() {
        let mut s = AppState::default();
        s.session_mut("s1").resumed = true;
        s.apply(Msg::State(ConnState::Reconnecting {
            attempt: 1,
            delay: std::time::Duration::from_secs(1),
            reason: None,
        }));
        assert!(!s.open["s1"].resumed, "selecting it now resumes it again");
    }

    #[test]
    fn snippets_mark_their_matches_on_one_line() {
        assert_eq!(
            snippet_parts("say >>>hello<<< to\nthe >>>world"),
            vec![
                ("say ".into(), false),
                ("hello".into(), true),
                (" to the ".into(), false),
                ("world".into(), true)
            ]
        );
        let hits = hits_from(&serde_json::json!({ "results": [
            { "session_id": "a", "title": "One", "snippet": ">>>x<<<" },
            { "session_id": "a", "title": "One", "snippet": "again" },
            { "session_id": "b", "title": "", "snippet": "y" } ] }));
        assert_eq!(hits.len(), 2);
        assert!(!format!("{:?}", hits[0]).contains('x'));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_filters_what_is_known_until_the_gateway_answers_then_shows_its_answer() {
        let mut st = super::AppState::new();
        let g = st.begin_list_refresh();
        st.apply_list(
            g,
            &[
                row("a", "Plan the kitchen", 1.0, false),
                row("b", "Fix flaky CI", 1.0, false),
            ],
        );
        assert!(st.set_search("  kitchen "));
        assert!(!st.set_search("kitchen"), "the same query is not a change");
        let titles = |st: &super::AppState| -> Vec<String> {
            st.sidebar_sections()
                .into_iter()
                .flat_map(|(_, r)| r.into_iter().map(|(r, _)| r.title))
                .collect()
        };
        assert_eq!(titles(&st), ["Plan the kitchen"]);
        // The gateway finds an older one the 200-row list never held.
        st.set_search_results(
            "kitchen",
            &[
                row("a", "Plan the kitchen", 1.0, false),
                row("z", "Kitchen budget 2023", 1.0, false),
            ],
        );
        assert_eq!(titles(&st), ["Plan the kitchen", "Kitchen budget 2023"]);
        // An answer for a query no longer typed is ignored; typing on falls back to local matches.
        st.set_search("fix");
        st.set_search_results("kitchen", &[row("z", "Kitchen budget 2023", 1.0, false)]);
        assert_eq!(titles(&st), ["Fix flaky CI"]);
        // Clearing the box returns the normal sections.
        assert!(st.set_search(""));
        assert!(st.search.is_none());
        assert_eq!(titles(&st).len(), 2);
    }

    #[test]
    fn a_slower_older_completion_answer_never_replaces_a_newer_one() {
        let menu = |seq: u64, text: &str| super::SlashMenu {
            session_id: "s".into(),
            text: text.into(),
            seq,
            completions: Default::default(),
        };
        let mut st = super::AppState::new();
        st.set_slash_menu(menu(2, "/mo"));
        st.set_slash_menu(menu(1, "/m")); // answered late
        assert_eq!(st.slash.as_ref().unwrap().text, "/mo");
        st.set_slash_menu(menu(3, "/mod"));
        assert_eq!(st.slash.as_ref().unwrap().text, "/mod");
    }

    #[test]
    fn a_real_model_options_frame_parses_and_names_the_live_model() {
        let raw = include_str!("../../talaria-gateway/tests/fixtures/live/model_options.json");
        let r: talaria_protocol::types::ModelOptionsResult = serde_json::from_str(raw).unwrap();
        let o = super::ModelOptions::from_result(&r);
        assert_eq!(
            (o.model.as_str(), o.provider.as_str()),
            ("stub-model", "custom")
        );
        assert!(!o.providers.is_empty() && o.providers.iter().all(|p| !p.models.is_empty()));
    }

    #[test]
    fn model_options_drop_empty_providers_and_blank_warnings() {
        let r: talaria_protocol::types::ModelOptionsResult =
            serde_json::from_value(serde_json::json!({
                "model": "m1", "provider": "p1",
                "providers": [
                    {"slug": "p1", "name": "", "models": ["m1", "m2"], "warning": ""},
                    {"slug": "p2", "name": "Empty", "models": []},
                    {"slug": "p3", "name": "Three", "models": ["x"], "warning": "no key"}
                ]
            }))
            .unwrap();
        let o = super::ModelOptions::from_result(&r);
        assert_eq!((o.model.as_str(), o.provider.as_str()), ("m1", "p1"));
        let slugs: Vec<_> = o.providers.iter().map(|p| p.slug.as_str()).collect();
        assert_eq!(slugs, ["p1", "p3"]);
        assert_eq!(
            o.providers[0].name, "p1",
            "a blank name falls back to the slug"
        );
        assert_eq!(o.providers[0].warning, None);
        assert_eq!(o.providers[1].warning.as_deref(), Some("no key"));
    }

    #[test]
    fn profiles_list_default_first_and_skips_unsafe_names() {
        let v = serde_json::json!({"profiles": [
            {"name": "work", "is_default": false, "model": "m1", "provider": ""},
            {"name": "default", "is_default": true, "model": "m0", "provider": "p"},
            {"name": "x; rm -rf /", "is_default": false},
            {"nope": 1},
            {"name": "a", "is_default": false}
        ]});
        let p = parse_profiles(&v);
        let names: Vec<_> = p.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["default", "a", "work"]);
        assert_eq!(p[0].model.as_deref(), Some("m0"));
        assert_eq!(p[2].provider, None, "an empty provider is none");
        assert!(parse_profiles(&serde_json::json!({})).is_empty());
    }

    #[test]
    fn persisted_intents_carry_their_profile() {
        let mut a = AppState::for_profile("work");
        a.session_mut("s1").submit("hi", false);
        let p = a.persisted();
        assert_eq!(p.unsent.len(), 1);
        assert_eq!(p.unsent[0].profile, "work");
    }

    use serde_json::json;

    use super::*;

    #[test]
    fn old_idle_conversations_are_let_go_and_busy_ones_kept() {
        let mut a = AppState::new();
        for i in 0..20 {
            a.select(&format!("s{i}"));
        }
        a.session_mut("s1").running = true;
        a.session_mut("s2").attached(crate::session::Attachment {
            name: "a.png".into(),
            path: "/g/a.png".into(),
            mime: "image/png".into(),
            source: None,
        });
        let gone = a.release_idle();
        assert_eq!(gone, ["s7", "s6", "s5", "s4", "s3", "s0"]);
        assert!(a.open.contains_key("s1") && a.open.contains_key("s2"));
        assert!(a.open.contains_key("s19") && !a.open.contains_key("s0"));
        a.session_mut("s1").running = false;
        assert_eq!(a.release_idle(), ["s1"], "once it is done");
        a.select("s0");
        assert!(!a.open["s0"].resumed, "opened again when picked");
    }

    fn row(id: &str, title: &str, active: f64, pinned: bool) -> CanonicalSessionListRow {
        serde_json::from_value(json!({
            "session_id": id, "id": id, "title": title, "source": "tui", "started_at": 1.0,
            "message_count": 2, "running": false, "last_active_at": active, "pinned": pinned
        }))
        .unwrap()
    }

    fn empty(id: &str, active: f64) -> CanonicalSessionListRow {
        let mut r = row(id, "New session", active, false);
        r.message_count = 0;
        r
    }

    fn recents(a: &AppState) -> Vec<String> {
        a.sidebar_sections()
            .into_iter()
            .flat_map(|(_, v)| v.into_iter().map(|(r, _)| r.session_id))
            .collect()
    }

    fn listed(a: &mut AppState, rows: &[CanonicalSessionListRow]) {
        let g = a.begin_list_refresh();
        a.apply_list(g, rows);
    }

    fn counted(id: &str, n: i64, running: bool) -> CanonicalSessionListRow {
        let mut r = row(id, id, 1.0, false);
        r.message_count = n;
        r.running = running;
        r
    }

    fn complete(a: &mut AppState, id: &str) {
        let _ = a.apply(Msg::Event {
            frame: talaria_gateway::rpc::EventFrame {
                kind: "message.complete".into(),
                payload: json!({ "text": "done" }),
                session_id: Some(id.into()),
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
    fn a_turn_that_ends_out_of_sight_is_unseen_until_looked_at() {
        let mut a = AppState::new();
        a.set_watching(true);
        listed(&mut a, &[counted("s1", 2, false), counted("s2", 2, false)]);
        assert!(a.unseen.is_empty(), "first sight counts as seen");
        a.select("s1");
        complete(&mut a, "s1");
        assert!(!a.unseen_reply("s1"), "watched as it finished");
        complete(&mut a, "s2");
        assert!(a.unseen_reply("s2"), "finished while another was on screen");
        // The list catching up with the watched turn does not make it unseen.
        listed(&mut a, &[counted("s1", 4, false), counted("s2", 4, false)]);
        assert!(!a.unseen_reply("s1") && a.unseen_reply("s2"));
        a.select("s2");
        assert!(!a.unseen_reply("s2"));
        // Its later counts are already seen too.
        a.select("s1");
        listed(&mut a, &[counted("s1", 4, false), counted("s2", 4, false)]);
        assert!(!a.unseen_reply("s2"));
    }

    #[test]
    fn a_turn_that_ends_while_the_window_is_behind_waits_for_the_user() {
        let mut a = AppState::new();
        a.set_watching(true);
        listed(&mut a, &[counted("s1", 2, false)]);
        a.select("s1");
        a.set_watching(false);
        complete(&mut a, "s1");
        assert!(a.unseen_reply("s1"), "the window was behind");
        assert!(a.set_watching(true), "coming back to it is seeing it");
        assert!(!a.unseen_reply("s1"));
        // A management screen covers the conversation.
        a.show_panel(Some(crate::manage::Panel::Usage));
        complete(&mut a, "s1");
        assert!(a.unseen_reply("s1"));
        a.show_panel(None);
        assert!(!a.unseen_reply("s1"));
    }

    #[test]
    fn growth_in_a_session_nobody_watched_is_unseen_once_it_stops() {
        let mut a = AppState::new();
        a.set_watching(true);
        listed(&mut a, &[counted("cli", 2, false)]);
        listed(&mut a, &[counted("cli", 3, true)]);
        assert!(!a.unseen_reply("cli"), "judged when it stops");
        listed(&mut a, &[counted("cli", 5, false)]);
        assert!(a.unseen_reply("cli"));
        // Saved and restored, it is still unseen; a session no longer listed is forgotten.
        let saved = a.persisted().profiles["default"].clone();
        assert!(saved.unseen.contains("cli") && saved.reply_counts["cli"] == 5);
        listed(&mut a, &[]);
        assert!(a.unseen.is_empty() && a.reply_counts.is_empty());
    }

    #[test]
    fn a_waiting_or_failed_session_says_so_rather_than_new_reply() {
        let mut a = AppState::new();
        complete(&mut a, "s1");
        assert!(a.unseen_reply("s1"));
        a.session_mut("s1").running = true;
        assert!(!a.unseen_reply("s1"), "working again");
    }

    #[test]
    fn sessions_without_messages_leave_recents_unless_open_or_holding_something() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        a.apply_list(
            g,
            &[
                row("talk", "Talk", 3.0, false),
                empty("blank", 2.0),
                empty("drafted", 1.0),
            ],
        );
        assert_eq!(recents(&a), vec!["talk"]);
        a.select("blank");
        assert_eq!(recents(&a), vec!["talk", "blank"], "the open one shows");
        a.drafts.insert("drafted".into(), "half a thought".into());
        a.select("talk");
        assert_eq!(recents(&a), vec!["talk", "drafted"], "a draft counts");
        // A message sent, before the list catches up, counts too.
        let _ = a.session_mut("blank").submit_shown("hello", None, false);
        assert_eq!(recents(&a), vec!["talk", "blank", "drafted"]);
    }

    #[test]
    fn only_sessions_made_here_and_left_empty_are_taken_for_deleting() {
        let mut a = AppState::new();
        let g = a.begin_list_refresh();
        a.apply_list(
            g,
            &[empty("mine", 2.0), empty("theirs", 1.0), empty("used", 0.5)],
        );
        a.created_here.insert("mine".into());
        a.created_here.insert("used".into());
        let _ = a.session_mut("used").submit_shown("hi", None, false);
        a.select("mine");
        assert!(a.take_abandoned().is_empty(), "still open");
        a.select("theirs");
        assert_eq!(a.take_abandoned(), vec!["mine".to_owned()]);
        assert!(a.sessions.iter().all(|r| r.session_id != "mine"));
        assert!(
            a.created_here.is_empty(),
            "the used one is never taken, even later"
        );
        assert!(
            a.take_abandoned().is_empty(),
            "another client's empty session is only hidden"
        );
    }

    #[test]
    fn the_splash_waits_for_the_connection_the_session_list_and_projects_but_not_for_trouble() {
        let mut a = AppState::new();
        assert_eq!(a.loading_step(true), Some("Connecting to Hermes…"));
        a.conn = Some(ConnState::Reconnecting {
            attempt: 1,
            delay: std::time::Duration::from_secs(1),
            reason: None,
        });
        assert_eq!(
            a.loading_step(true),
            Some("Connecting to Hermes…"),
            "Hermes starting up"
        );
        a.conn = Some(ConnState::Failed {
            message: "no hermes".into(),
            hermes_missing: true,
        });
        assert_eq!(a.loading_step(true), None, "the window shows the failure");
        a.conn = Some(ConnState::Reconnecting {
            attempt: 2,
            delay: std::time::Duration::from_secs(2),
            reason: Some("host unreachable".into()),
        });
        assert_eq!(a.loading_step(true), None);

        use super::{loading_step, Link};
        assert_eq!(
            loading_step(Link::Connected, false, true, false),
            Some("Loading your sessions…")
        );
        assert_eq!(
            loading_step(Link::Connected, true, true, false),
            Some("Loading your projects…")
        );
        assert_eq!(
            loading_step(Link::Connected, true, false, false),
            None,
            "Recents needs no projects"
        );
        assert_eq!(loading_step(Link::Connected, true, true, true), None);

        // An empty list is still a list.
        let g = a.begin_list_refresh();
        assert!(!a.listed);
        a.apply_lists(g, &[], &[], &[]);
        assert!(a.listed);
    }

    #[test]
    fn unsent_messages_across_sessions_are_collected_and_drafts_drop_when_empty() {
        let mut a = AppState::new();
        let i1 = a.session_mut("a").submit("one", false);
        let i2 = a.session_mut("b").submit("two", false);
        let ids: Vec<String> = a.unsent_intents().into_iter().map(|i| i.input_id).collect();
        assert!(ids.contains(&i1.input_id) && ids.contains(&i2.input_id));
        a.set_draft("a", "typing");
        let p = a.profile.clone();
        assert_eq!(a.persisted().profiles[&p].drafts["a"], "typing");
        a.set_draft("a", "");
        assert!(a.persisted().profiles[&p].drafts.is_empty());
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
    fn an_open_run_shows_once_and_has_a_name_while_it_runs() {
        let mut a = AppState::new();
        let mut run = row("run", "", 1.0, true);
        run.source = Some("cron".into());
        a.session_mut("run"); // the user opened it, or it said something
        let g = a.begin_list_refresh();
        a.apply_list(g, &[run.clone()]);
        assert!(a.sessions.is_empty(), "not in Recents as well");
        assert_eq!(a.untitled_runs(), ["run"]);
        a.run_titles
            .insert("run".into(), "Morning Report · Dec 04 15:18".into());
        a.title_runs();
        assert_eq!(a.scheduled[0].title, "Morning Report · Dec 04 15:18");
        assert_eq!(a.open["run"].title, Some(a.scheduled[0].title.clone()));
        // Between the live and the stored list it is in neither.
        let g = a.begin_list_refresh();
        a.apply_list(g, &[]);
        assert!(a.sessions.is_empty());
        // Hermes's own title wins once there is one.
        run.title = "Morning Report · Dec 04 15:19".into();
        let g = a.begin_list_refresh();
        a.apply_list(g, &[run]);
        assert_eq!(a.scheduled[0].title, "Morning Report · Dec 04 15:19");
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

    #[test]
    fn opening_the_inbox_marks_runs_seen_but_keeps_markers_for_the_visit() {
        use crate::manage::Panel;
        let mut a = AppState::new();
        let cron = |id: &str, at: f64| -> CanonicalSessionListRow {
            serde_json::from_value(json!({
                "session_id": id, "id": id, "title": id, "source": "cron", "started_at": 1.0,
                "message_count": 2, "running": false, "last_active_at": at
            }))
            .unwrap()
        };
        let g = a.begin_list_refresh();
        a.apply_list(g, &[cron("r1", 10.0)]);
        assert_eq!(a.inbox_new(), 0, "the first listing counts as seen");
        let g = a.begin_list_refresh();
        a.apply_list(g, &[cron("r1", 10.0), cron("r2", 20.0)]);
        assert_eq!(a.inbox_new(), 1);
        a.show_panel(Some(Panel::Inbox));
        assert_eq!(a.inbox_new(), 0);
        assert_eq!(
            a.manage.inbox_prev,
            Some(10.0),
            "r2 still shows as new while the Inbox is open"
        );
        a.select("r2");
        assert_eq!(a.manage.panel, None);
        assert_eq!(a.manage.inbox_prev, None);
        assert_eq!(a.persisted().profiles[&a.profile].inbox_seen, Some(20.0));
    }

    #[test]
    fn dismissals_seed_once_survive_a_save_and_undo() {
        let now = 1_000_000.0;
        let tree = serde_json::json!({ "projects": [{
            "id": "p", "label": "P", "path": "/w/p", "sessionCount": 2,
            "previewSessions": [
                { "id": "fresh", "title": "fresh", "last_active": now - 60.0 },
                { "id": "stale", "title": "stale", "last_active": now - 30.0 * 86400.0 }
            ]
        }]});
        let mut a = AppState::new();
        assert!(a.set_projects_at(&tree, now));
        assert!(a.cards_seeded && a.dismissed_sessions.contains_key("stale"));
        // Undo the seed for one; a later tree does not seed again.
        a.keep_on_card("stale");
        assert!(!a.set_projects_at(&tree, now));
        assert!(a.dismissed_sessions.is_empty());
        a.dismiss_from_card("fresh");
        assert_eq!(a.dismissed_sessions.get("fresh"), Some(&(now - 60.0)));
        let saved = &a.persisted().profiles[&a.profile];
        assert!(saved.cards_seeded && saved.dismissed_sessions.contains_key("fresh"));
        a.keep_on_card("fresh");
        assert_eq!(a.dismiss_all_from_card("p"), ["fresh", "stale"]);
    }

    #[test]
    fn a_hidden_folder_group_stays_hidden_until_shown() {
        let node = |id: &str, auto: bool, active: f64| {
            serde_json::json!({ "id": id, "label": id, "isAuto": auto, "path": id,
                "sessionCount": 1, "lastActive": active, "previewSessions": [] })
        };
        let tree = serde_json::json!({ "projects": [
            node("p_1", false, 1.0), node("/w/old", true, 2.0), node("/w/busy", true, 3.0)
        ]});
        let names = |a: &AppState| -> Vec<String> {
            let list = a.projects.iter().flatten();
            list.map(|p| p.id.clone()).collect()
        };
        let mut a = AppState::new();
        a.cards_seeded = true;
        a.set_projects_at(&tree, 10.0);
        assert_eq!(
            names(&a),
            [crate::projects::NO_PROJECT, "p_1", "/w/busy", "/w/old"]
        );

        assert!(
            !a.hide_group("p_1"),
            "a real project is removed, not hidden"
        );
        a.enter_project(Some("/w/old".into()));
        assert!(a.hide_group("/w/old"));
        assert_eq!(names(&a), [crate::projects::NO_PROJECT, "p_1", "/w/busy"]);
        assert_eq!(a.entered_project, None, "the sidebar leaves a hidden group");
        assert_eq!(a.hidden_projects.len(), 1);

        // Saved with the profile, and a later tree (new sessions in the folder) keeps it hidden.
        let saved = a.persisted().profiles[&a.profile].clone();
        assert!(saved.hidden_groups.contains("/w/old"));
        let mut b = AppState::new();
        b.cards_seeded = true;
        b.hidden_groups = saved.hidden_groups;
        b.set_projects_at(&tree, 10.0);
        assert_eq!(names(&b), [crate::projects::NO_PROJECT, "p_1", "/w/busy"]);
        assert_eq!(b.hidden_projects[0].id, "/w/old");

        // The same folder made a project is shown: only folder groups are hidden.
        let adopted = serde_json::json!({ "projects": [node("/w/old", false, 2.0)] });
        b.set_projects_at(&adopted, 10.0);
        assert_eq!(names(&b), [crate::projects::NO_PROJECT, "/w/old"]);

        a.toggle_fold("p_1");
        let saved = &a.persisted().profiles[&a.profile];
        assert!(saved.folded_projects.contains("p_1"), "saved until opened");
        a.toggle_fold("p_1");
        assert!(a.folded_projects.is_empty());

        a.show_group("/w/old");
        assert_eq!(
            names(&a),
            [crate::projects::NO_PROJECT, "p_1", "/w/busy", "/w/old"],
            "back in its place"
        );
        assert!(a.hidden_groups.is_empty() && a.hidden_projects.is_empty());
    }

    #[test]
    fn old_artifacts_start_off_the_cards_once() {
        use crate::artifacts::Changes;
        let mut a = AppState::new();
        let art = |id: &str, at: f64| crate::artifacts::Artifact {
            id: id.into(),
            title: String::new(),
            kind: crate::artifacts::Kind::Html,
            version: 1,
            data_version: 0,
            created: at,
            updated: at,
            data_updated: None,
            cwd: String::new(),
            session_id: String::new(),
            source: "cli".into(),
            pinned: false,
            deleted: false,
            revision: 1,
            last_changes: Default::default(),
        };
        let now = 100.0 * 86_400.0;
        a.artifacts.apply(
            0,
            Changes {
                plugin_version: None,
                revision: 1,
                artifacts: vec![art("old", now - 30.0 * 86_400.0), art("new", now - 60.0)],
            },
        );
        assert!(a.seed_artifact_cards(now));
        assert!(a.dismissed_artifacts.contains_key("old"));
        assert!(!a.dismissed_artifacts.contains_key("new"));
        a.dismissed_artifacts.clear();
        assert!(!a.seed_artifact_cards(now), "only once");
        assert!(a.dismissed_artifacts.is_empty());
        let saved = a.persisted().profiles[&a.profile].clone();
        assert!(saved.artifacts_seeded);
    }
}
