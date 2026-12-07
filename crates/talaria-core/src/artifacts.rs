//! Artifacts (ADR 0016): what the talaria-artifacts Hermes plugin keeps for a profile, as Talaria
//! shows it. The plugin's store is the source of truth; Talaria keeps the list it last read, the
//! pinned ones across restarts (saved per profile) and the artifact open in the main pane.
//! Titles, content and data are the user's: never log them.

pub use talaria_gateway::artifacts::{Artifact, Body, Changes, Fetched, Kind, LastChanges};

use crate::cron_tasks::Task;

/// Whether this profile's Hermes has the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Plugin {
    /// Not asked yet (or not connected).
    #[default]
    Unknown,
    /// Not installed or not enabled for this profile.
    Missing,
    Ready,
    /// It answered with an error (shown in the Artifacts screen).
    Failed(String),
}

/// The artifact in the main pane.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Open {
    pub id: String,
    /// A version the user stepped back to; `None` follows the newest.
    pub version: Option<i64>,
    pub fetched: Option<Fetched>,
    /// `fetched` is Talaria's saved copy (the profile could not be reached).
    pub offline: bool,
    pub loading: bool,
    pub error: Option<String>,
    /// What happened while the shown page version was live (its Activity screen), once read.
    pub activity: Option<crate::artifact_bridge::Activity>,
    /// The scheduled tasks that keep it current, once read (`None`: not known, say nothing).
    pub schedules: Option<Vec<Task>>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Artifacts {
    pub plugin: Plugin,
    /// The store revision the list is current to; the next refresh asks for changes after it.
    pub revision: i64,
    /// Live artifacts, most recently changed first.
    pub list: Vec<Artifact>,
    pub open: Option<Open>,
    /// The Claude Code skill on this Mac, once looked at (Settings → Artifacts).
    pub claude_skill: Option<crate::claude_skill::SkillState>,
    /// A note about the last install attempt (no content, no paths).
    pub plugin_note: Option<String>,
    /// The version the profile's plugin reported (None before 0.2.0, which did not say).
    pub plugin_version: Option<String>,
    /// Talaria is installing or updating the plugin through Hermes.
    pub plugin_busy: bool,
    /// What went wrong installing the Claude Code skill.
    pub skill_note: Option<String>,
    /// Artifacts whose actions the user allowed, by id, with the page version allowed (saved per
    /// profile). A new version of the page asks again.
    pub approvals: std::collections::BTreeMap<String, i64>,
    /// Answers waiting for a page: (content key, request id, answer). The pane hands them over.
    pub replies: Vec<(String, u64, serde_json::Value)>,
}

/// The plugin version this Talaria bundles (its `plugin.yaml`); an older copy is updated on its own.
pub fn bundled_version() -> &'static str {
    include_str!("../../../hermes-plugin/talaria-artifacts/plugin.yaml")
        .lines()
        .find_map(|l| l.strip_prefix("version:"))
        .map_or("0", str::trim)
}

fn version_parts(v: &str) -> Vec<u64> {
    v.split('.')
        .map(|p| p.trim().parse().unwrap_or(0))
        .collect()
}

/// Whether the reported plugin is older than the bundled one (no report: the first plugin, 0.1.0).
pub fn outdated(reported: Option<&str>) -> bool {
    version_parts(reported.unwrap_or("0.1.0")) < version_parts(bundled_version())
}

/// What Hermes's dashboard API needs to install the plugin from this repository.
pub fn install_body() -> serde_json::Value {
    serde_json::json!({ "identifier": INSTALL_SOURCE, "enable": true })
}

/// A plugin install or update answer as one plain line: Ok when done, else what stopped it. Hermes's
/// security scan and capability consent are never overridden here (no `force`, no
/// `accept_capabilities`): those come back as a message for the user.
pub fn plugin_answer(v: &serde_json::Value) -> Result<(), String> {
    use serde_json::Value;
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    if v.get("scan_blocked").and_then(Value::as_bool) == Some(true) {
        return Err("Hermes's security scan held the plugin's new code back".into());
    }
    if v.get("consent_required").and_then(Value::as_bool) == Some(true) {
        return Err("Hermes wants the plugin's new permissions confirmed".into());
    }
    Err(v
        .get("error")
        .and_then(Value::as_str)
        .map(|e| e.chars().take(200).collect())
        .unwrap_or_else(|| "Hermes did not say why".into()))
}

/// What a refresh means for the open artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenChange {
    None,
    /// Its page or its data changed: fetch it again.
    Refetch,
    /// It was deleted.
    Gone,
}

impl Artifacts {
    /// Merges a `list` answer: a full list when `since` was 0, else changes and tombstones.
    pub fn apply(&mut self, since: i64, changes: Changes) -> OpenChange {
        if since == 0 {
            self.list.clear();
        }
        self.plugin_version = changes.plugin_version.clone();
        let mut out = OpenChange::None;
        for a in changes.artifacts {
            let is_open = self.open.as_ref().is_some_and(|o| o.id == a.id);
            let old = self
                .list
                .iter()
                .position(|x| x.id == a.id)
                .map(|i| self.list.remove(i));
            if a.deleted {
                if is_open {
                    out = OpenChange::Gone;
                }
                continue;
            }
            if is_open {
                let shown = self.open.as_ref().and_then(|o| o.fetched.as_ref());
                let stale = match shown {
                    Some(f) => {
                        let follows = self.open.as_ref().is_some_and(|o| o.version.is_none());
                        (follows && f.version != a.version) || f.data_version != a.data_version
                    }
                    None => old.as_ref().is_none_or(|o| o != &a),
                };
                if stale {
                    out = OpenChange::Refetch;
                }
            }
            self.list.push(a);
        }
        self.list
            .sort_by(|a, b| b.changed().total_cmp(&a.changed()));
        self.revision = changes.revision;
        self.plugin = Plugin::Ready;
        out
    }

    pub fn get(&self, id: &str) -> Option<&Artifact> {
        self.list.iter().find(|a| a.id == id)
    }

    /// Pinned artifacts, most recently changed first.
    pub fn pinned(&self) -> impl Iterator<Item = &Artifact> {
        self.list.iter().filter(|a| a.pinned)
    }

    /// The artifacts that belong to one project (see `owner`), most recently changed first.
    pub fn of_project<'a>(
        &'a self,
        project_id: &str,
        projects: &[&crate::projects::ProjectSummary],
    ) -> Vec<&'a Artifact> {
        let mut out: Vec<&Artifact> = self
            .list
            .iter()
            .filter(|a| owner(a, projects) == project_id)
            .collect();
        out.sort_by(|a, b| b.changed().total_cmp(&a.changed()));
        out
    }

    /// What a project's card shows: its artifacts the user has not dismissed (ADR 0016 amendment).
    pub fn on_card<'a>(
        &'a self,
        project_id: &str,
        projects: &[&crate::projects::ProjectSummary],
        dismissed: &Dismissed,
    ) -> Vec<&'a Artifact> {
        let mut out = self.of_project(project_id, projects);
        out.retain(|a| !is_dismissed(a, dismissed));
        out
    }

    /// Updates one artifact from a pin, rename or other answer.
    pub fn replace(&mut self, a: Artifact) {
        if let Some(x) = self.list.iter_mut().find(|x| x.id == a.id) {
            *x = a;
        }
    }

    pub fn remove(&mut self, id: &str) {
        self.list.retain(|a| a.id != id);
        if self.open.as_ref().is_some_and(|o| o.id == id) {
            self.open = None;
        }
    }

    /// Starts showing an artifact (loading until `fetched` arrives).
    pub fn open(&mut self, id: &str, version: Option<i64>) {
        let keep = self
            .open
            .as_ref()
            .filter(|o| o.id == id)
            .and_then(|o| o.fetched.clone());
        let schedules = self
            .open
            .as_ref()
            .filter(|o| o.id == id)
            .and_then(|o| o.schedules.clone());
        self.open = Some(Open {
            id: id.to_owned(),
            version,
            fetched: keep,
            offline: false,
            loading: true,
            error: None,
            activity: None,
            schedules,
        });
    }

    /// The scheduled tasks read for the open artifact.
    pub fn set_schedules(&mut self, id: &str, tasks: &[Task]) {
        if let Some(open) = self.open.as_mut().filter(|o| o.id == id) {
            open.schedules = Some(schedules_for(tasks, id));
        }
    }

    /// A fetch finished; ignored unless it is for the artifact (and version) still open.
    pub fn fetched(
        &mut self,
        id: &str,
        version: Option<i64>,
        got: Result<Fetched, String>,
        offline: Option<Fetched>,
    ) {
        let Some(open) = self
            .open
            .as_mut()
            .filter(|o| o.id == id && o.version == version)
        else {
            return;
        };
        open.loading = false;
        match got {
            Ok(f) => {
                if let Some(a) = self.list.iter_mut().find(|a| a.id == id) {
                    *a = f.artifact.clone();
                }
                open.fetched = Some(f);
                open.offline = false;
                open.error = None;
            }
            Err(e) => match offline {
                Some(f) if open.fetched.is_none() => {
                    open.fetched = Some(f);
                    open.offline = true;
                    open.error = Some(e);
                }
                _ => open.error = Some(e),
            },
        }
    }
}

impl Artifacts {
    /// Whether the user allowed this version of the artifact's actions.
    pub fn allowed(&self, id: &str, version: i64) -> bool {
        self.approvals.get(id) == Some(&version)
    }

    /// Queues an answer for the page `key` shows.
    pub fn reply(&mut self, key: String, req: u64, answer: serde_json::Value) {
        self.replies.push((key, req, answer));
    }

    /// New data the page itself saved: the open artifact and the list take it.
    pub fn data_saved(&mut self, a: Artifact, data_version: i64, data: Option<serde_json::Value>) {
        if let Some(f) = self
            .open
            .as_mut()
            .and_then(|o| o.fetched.as_mut())
            .filter(|f| f.artifact.id == a.id && f.data_version < data_version)
        {
            f.data_version = data_version;
            f.data = data;
            f.artifact.data_version = data_version;
            f.artifact.data_updated = a.data_updated;
        }
        self.replace(a);
    }
}

/// Changes when the page must load again: the artifact or its version.
pub fn content_key(f: &Fetched) -> String {
    format!("{}:{}", f.artifact.id, f.version)
}

/// Changes when the page should get new data.
pub fn data_key(f: &Fetched) -> String {
    format!("{}:{}", f.artifact.id, f.data_version)
}

/// Who made it, in words, when that means something to the person (a page made with the
/// `hermes artifacts` command says nothing: how it got there is not their concern).
pub fn source_label(a: &Artifact) -> Option<String> {
    match a.source.as_str() {
        "cli" => None,
        s if s.starts_with("task:") => Some(format!("From the scheduled task {}", &s[5..])),
        _ if !a.session_id.is_empty() => Some("Made in a session".into()),
        _ => Some("Made by Hermes".into()),
    }
}

/// When the page or its data last changed by anyone but the person (a session, a scheduled task,
/// a script): the person's own clicks on the page are not "updates". A plugin older than 0.4.4
/// does not say who changed what: then any change counts.
pub fn updated_by_others(a: &Artifact) -> f64 {
    let l = &a.last_changes;
    if l == &LastChanges::default() {
        return a.changed();
    }
    [l.agent, l.task, l.cli]
        .into_iter()
        .flatten()
        .fold(a.updated, f64::max)
}

/// How long before `now` a time was: "just now", "12m ago", "3h ago", "2d ago".
pub fn ago(at: f64, now: f64) -> String {
    let s = (now - at).max(0.0) as u64;
    match s {
        0..60 => "just now".into(),
        60..3600 => format!("{}m ago", s / 60),
        3600..86400 => format!("{}h ago", s / 3600),
        _ => format!("{}d ago", s / 86400),
    }
}

/// The scheduled tasks that keep an artifact current: their prompt names its id (as Keep Updated…
/// writes it, and as any prompt naming it would).
pub fn schedules_for(tasks: &[Task], id: &str) -> Vec<Task> {
    if id.is_empty() {
        return Vec::new();
    }
    tasks
        .iter()
        .filter(|t| t.prompt.contains(id))
        .cloned()
        .collect()
}

/// What the artifact's header says about who changes it and when, so a page the person clicks
/// on does not look like AI running all the time: whether a schedule refreshes it and when its
/// last run finished, when the person last changed it, and, with no schedule, when AI last did.
/// `schedules` is `None` while not known (then the schedule is not mentioned).
pub fn header_facts(a: &Artifact, schedules: Option<&[Task]>, now: f64) -> Vec<String> {
    let mut out = Vec::new();
    let scheduled = schedules.is_some_and(|s| !s.is_empty());
    match schedules {
        Some([]) => out.push("not on a schedule".to_owned()),
        Some(list) => {
            // The one that runs (an enabled task), else the first.
            let t = list.iter().find(|t| t.enabled).unwrap_or(&list[0]);
            let what = if t.enabled {
                format!("on a schedule ({})", t.schedule)
            } else {
                "schedule paused".to_owned()
            };
            let last = if t.running {
                "running now".to_owned()
            } else {
                match t.last_run_at.as_deref() {
                    Some(iso) => match crate::cron_tasks::iso_epoch(iso) {
                        Some(at) => format!("last run finished {}", ago(at, now)),
                        None => format!("last run finished {}", crate::manage::short_time(iso)),
                    },
                    None => "not run yet".to_owned(),
                }
            };
            out.push(format!("{what} · {last}"));
        }
        None => {}
    }
    if let Some(at) = a.last_changes.user {
        out.push(format!("you changed it {}", ago(at, now)));
    }
    if !scheduled {
        let at = updated_by_others(a);
        if at > 0.0 {
            out.push(format!("AI updated it {}", ago(at, now)));
        }
    }
    out
}

/// The prompt of a scheduled task that keeps a dashboard current (ADR 0016, "Scheduled refresh").
pub fn refresh_prompt(a: &Artifact) -> String {
    format!(
        "Refresh the Talaria artifact \"{}\" (id {}). Read it with artifact_read to see the data its page \
         draws and user_changes (what the user changed on the page: ticks, notes, status). Gather the latest \
         values. Keep the user's changes: change only what is new with artifact_patch_data, or, to replace \
         everything, merge their changes in and call artifact_set_data with base_data_version set to the \
         data_version you read. Keep the same shape and do not change the page itself. Reply with one line \
         saying what changed.",
        a.title.replace('"', "'"),
        a.id
    )
}

/// The command that installs and enables the plugin for a profile, run in a terminal for the user.
pub fn install_command(profile: &str) -> String {
    let p = if profile.is_empty() || profile == "default" {
        String::new()
    } else {
        format!("--profile {profile} ")
    };
    format!(
        "hermes {p}plugins install {INSTALL_SOURCE} && hermes {p}plugins enable talaria-artifacts"
    )
}

/// Where `hermes plugins install` finds the plugin: its folder in Talaria's repository.
pub const INSTALL_SOURCE: &str =
    "https://github.com/Trimeego/talaria/tree/main/hermes-plugin/talaria-artifacts";

/// Whether a tool row is one of the plugin's, worth a card in the transcript.
pub fn is_artifact_tool(name: &str) -> bool {
    matches!(
        name,
        "artifact_create" | "artifact_update" | "artifact_set_data" | "artifact_patch_data"
    )
}

/// The id and title an artifact tool's result names, when it succeeded.
pub fn tool_result_artifact(output: &str) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_str(output.trim()).ok()?;
    if v.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        return None;
    }
    let id = v.get("id")?.as_str()?.to_owned();
    let title = v
        .get("title")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Artifact")
        .to_owned();
    Some((id, title))
}

/// Artifacts taken off their project's card, with their page version then. A new version of the
/// page (not new data: a dashboard refreshed on a schedule stays dismissed) puts it back.
pub type Dismissed = std::collections::BTreeMap<String, i64>;

pub fn is_dismissed(a: &Artifact, dismissed: &Dismissed) -> bool {
    dismissed.get(&a.id).is_some_and(|v| a.version <= *v)
}

/// The one project an artifact belongs to: the project or folder group with the deepest folder
/// holding the folder it was made in, else Home. A folder at or above a home folder never claims one
/// (as for terminals), so what is made in the home folder is Home's: the user keeps generic items
/// there. Exactly one owner, so it is drawn on one card only.
pub fn owner<'a>(a: &Artifact, projects: &[&'a crate::projects::ProjectSummary]) -> &'a str {
    crate::projects::folder_owner(&a.cwd, projects)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(prompt: &str, enabled: bool, last: Option<&str>) -> Task {
        Task {
            id: "j1".into(),
            prompt: prompt.into(),
            schedule: "every 2h".into(),
            enabled,
            last_run_at: last.map(str::to_owned),
            ..Task::default()
        }
    }

    #[test]
    fn the_header_tells_the_schedule_from_the_persons_own_changes() {
        let now = 1_796_666_400.0; // 2026-12-07 18:00 UTC
        let mut art = a("a_1", 1, 3, now - 86_400.0 * 3.0);
        art.last_changes = LastChanges {
            user: Some(now - 120.0),
            agent: Some(now - 86_400.0 * 3.0),
            task: Some(now - 900.0),
            cli: None,
        };
        let tasks = vec![
            task(
                "Refresh the Talaria artifact \"Ops\" (id a_1).",
                true,
                Some("2026-12-07T12:45:00-05:00"),
            ),
            task("Something else", true, None),
        ];
        let mine = schedules_for(&tasks, "a_1");
        assert_eq!(mine.len(), 1);
        assert_eq!(
            header_facts(&art, Some(&mine), now),
            vec![
                "on a schedule (every 2h) · last run finished 15m ago".to_owned(),
                "you changed it 2m ago".to_owned(),
            ]
        );
        // No schedule: say so, and when AI (not the person) last changed it.
        assert_eq!(
            header_facts(&art, Some(&[]), now),
            vec![
                "not on a schedule".to_owned(),
                "you changed it 2m ago".to_owned(),
                "AI updated it 15m ago".to_owned(),
            ]
        );
        // Not known yet: nothing about a schedule. Paused and running say so.
        assert_eq!(header_facts(&art, None, now)[0], "you changed it 2m ago");
        let paused = [task("(id a_1)", false, None)];
        assert_eq!(
            header_facts(&art, Some(&paused), now)[0],
            "schedule paused · not run yet"
        );
        let mut running = task("(id a_1)", true, None);
        running.running = true;
        assert_eq!(
            header_facts(&art, Some(&[running]), now)[0],
            "on a schedule (every 2h) · running now"
        );
    }

    #[test]
    fn the_persons_clicks_are_not_updates_and_the_command_line_is_not_mentioned() {
        let mut art = a("a_1", 1, 3, 100.0);
        art.updated = 50.0;
        art.data_updated = Some(900.0);
        // An older plugin does not say who: any change counts.
        assert_eq!(updated_by_others(&art), 900.0);
        art.last_changes.user = Some(900.0);
        art.last_changes.task = Some(400.0);
        assert_eq!(updated_by_others(&art), 400.0);
        art.source = "cli".into();
        assert_eq!(source_label(&art), None);
        art.source = "task:Morning".into();
        assert_eq!(
            source_label(&art).as_deref(),
            Some("From the scheduled task Morning")
        );
    }

    #[test]
    fn an_older_or_silent_plugin_is_outdated() {
        assert!(bundled_version().split('.').count() == 3);
        assert!(outdated(None) || bundled_version() == "0.1.0");
        assert!(outdated(Some("0.0.9")));
        assert!(!outdated(Some(bundled_version())));
        assert!(!outdated(Some("99.0.0")));
        assert_eq!(plugin_answer(&serde_json::json!({ "ok": true })), Ok(()));
        assert!(
            plugin_answer(&serde_json::json!({ "ok": false, "scan_blocked": true }))
                .unwrap_err()
                .contains("security scan")
        );
        assert_eq!(
            plugin_answer(&serde_json::json!({ "ok": false, "error": "no git" })),
            Err("no git".into())
        );
    }

    fn a(id: &str, version: i64, data: i64, at: f64) -> Artifact {
        Artifact {
            id: id.into(),
            title: id.into(),
            version,
            data_version: data,
            updated: at,
            ..Default::default()
        }
    }

    fn fetched(x: &Artifact) -> Fetched {
        Fetched {
            artifact: x.clone(),
            version: x.version,
            versions: vec![x.version],
            body: Body::Text("<p>".into()),
            data_version: x.data_version,
            data: None,
            actions: Vec::new(),
        }
    }

    #[test]
    fn changes_merge_newest_first_and_tombstones_drop_out() {
        let mut s = Artifacts::default();
        s.apply(
            0,
            Changes {
                plugin_version: None,
                revision: 2,
                artifacts: vec![a("a", 1, 0, 1.0), a("b", 1, 0, 2.0)],
            },
        );
        assert_eq!(
            s.list.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["b", "a"]
        );
        assert_eq!(s.plugin, Plugin::Ready);
        let mut gone = a("b", 1, 0, 2.0);
        gone.deleted = true;
        s.apply(
            2,
            Changes {
                plugin_version: None,
                revision: 4,
                artifacts: vec![a("a", 2, 0, 3.0), gone],
            },
        );
        assert_eq!(
            s.list.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(),
            ["a"]
        );
        assert_eq!(s.revision, 4);
    }

    #[test]
    fn the_open_artifact_refetches_on_new_data_or_a_new_version_it_follows() {
        let mut s = Artifacts::default();
        let x = a("a", 1, 1, 1.0);
        s.apply(
            0,
            Changes {
                plugin_version: None,
                revision: 1,
                artifacts: vec![x.clone()],
            },
        );
        s.open("a", None);
        s.fetched("a", None, Ok(fetched(&x)), None);
        assert_eq!(
            s.apply(
                1,
                Changes {
                    plugin_version: None,
                    revision: 2,
                    artifacts: vec![a("a", 1, 2, 2.0)]
                }
            ),
            OpenChange::Refetch
        );
        // Stepped back to version 1: a new version does not move it, new data still does.
        s.open("a", Some(1));
        s.fetched("a", Some(1), Ok(fetched(&a("a", 1, 2, 2.0))), None);
        assert_eq!(
            s.apply(
                2,
                Changes {
                    plugin_version: None,
                    revision: 3,
                    artifacts: vec![a("a", 2, 2, 3.0)]
                }
            ),
            OpenChange::None
        );
        let mut gone = a("a", 2, 2, 3.0);
        gone.deleted = true;
        assert_eq!(
            s.apply(
                3,
                Changes {
                    plugin_version: None,
                    revision: 4,
                    artifacts: vec![gone]
                }
            ),
            OpenChange::Gone
        );
    }

    #[test]
    fn a_late_fetch_for_another_artifact_is_ignored_and_the_saved_copy_stands_in_offline() {
        let mut s = Artifacts::default();
        s.open("a", None);
        s.open("b", None);
        s.fetched("a", None, Ok(fetched(&a("a", 1, 0, 1.0))), None);
        assert!(s.open.as_ref().unwrap().fetched.is_none());
        s.fetched(
            "b",
            None,
            Err("not connected".into()),
            Some(fetched(&a("b", 3, 0, 1.0))),
        );
        let o = s.open.as_ref().unwrap();
        assert!(o.offline && o.fetched.as_ref().unwrap().version == 3 && !o.loading);
    }

    #[test]
    fn each_artifact_belongs_to_one_project_and_stays_until_dismissed() {
        use crate::projects::{empty_home, ProjectSummary, NO_PROJECT};
        let proj = |id: &str, folder: &str| ProjectSummary {
            id: id.into(),
            name: id.into(),
            folders: vec![folder.into()],
            is_home: false,
            ..empty_home()
        };
        // A group for the home folder, a group for a folder in it, and a client project inside that.
        let (home_dir, work, client, home) = (
            proj("g", "/Users/me"),
            proj("w", "/Users/me/clients"),
            proj("c", "/Users/me/clients/acme/"),
            empty_home(),
        );
        let all = [&home_dir, &work, &client, &home];
        let at = |id: &str, cwd: &str, t: f64| {
            let mut x = a(id, 1, 0, t);
            x.cwd = cwd.into();
            x
        };
        let mut s = Artifacts::default();
        s.apply(
            0,
            Changes {
                plugin_version: None,
                revision: 1,
                artifacts: vec![
                    at("deep", "/Users/me/clients/acme/src", 1.0),
                    at("generic", "/Users/me", 2.0),
                    at("work", "/Users/me/clients/notes", 2.5),
                    at("nowhere", "", 3.0),
                    at("tmp", "/tmp/x", 4.0),
                ],
            },
        );
        let ids = |v: Vec<&Artifact>| v.iter().map(|x| x.id.clone()).collect::<Vec<_>>();
        // Pinned or not, on exactly one card: the deepest folder wins, Home takes the rest.
        assert_eq!(ids(s.of_project("c", &all)), ["deep"]);
        assert_eq!(ids(s.of_project("w", &all)), ["work"]);
        // The home folder is too broad to own anything: generic items are Home's.
        assert!(s.of_project("g", &all).is_empty());
        assert_eq!(
            ids(s.of_project(NO_PROJECT, &all)),
            ["tmp", "nowhere", "generic"]
        );
        // Dismissed: gone from the card until a new page version, not on new data.
        let mut d = Dismissed::new();
        d.insert("deep".into(), 1);
        assert!(s.on_card("c", &all, &d).is_empty());
        let mut x = s.get("deep").unwrap().clone();
        x.data_version = 5;
        s.replace(x.clone());
        assert!(s.on_card("c", &all, &d).is_empty());
        x.version = 2;
        s.replace(x);
        assert_eq!(ids(s.on_card("c", &all, &d)), ["deep"]);
    }

    #[test]
    fn tool_rows_name_their_artifact_and_commands_name_the_profile() {
        assert_eq!(
            tool_result_artifact(r#"{"ok": true, "id": "a_1", "title": "Ops", "version": 2}"#),
            Some(("a_1".into(), "Ops".into()))
        );
        assert_eq!(tool_result_artifact(r#"{"ok": false, "error": "x"}"#), None);
        assert!(is_artifact_tool("artifact_set_data") && !is_artifact_tool("artifact_list"));
        assert!(install_command("default").starts_with("hermes plugins install "));
        assert!(install_command("work")
            .contains("hermes --profile work plugins enable talaria-artifacts"));
        assert!(refresh_prompt(&a("a_9", 1, 0, 0.0)).contains("artifact_set_data"));
    }
}
