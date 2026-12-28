//! Scheduled tasks over Hermes's dashboard REST API (ADR 0014, superseding ADR 0013's command
//! line): the jobs with their whole prompts, and the bodies that create or change one. Talaria's
//! curated presets live here too. Hermes's answers are parsed leniently (the API is unversioned).
//! Prompts are the user's text: never logged, never in a `Debug`.

use serde_json::{json, Map, Value};

/// A ready-made task: what it is called, when it runs, and a prompt that stands on its own (a
/// scheduled run starts a fresh session with no chat history and cannot ask questions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    pub id: &'static str,
    pub title: &'static str,
    /// One line on what it does, shown in the catalog.
    pub blurb: &'static str,
    pub schedule: &'static str,
    pub prompt: &'static str,
}

/// The catalog. Every prompt reports and changes nothing, so a preset is safe to try as is.
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "standup",
        title: "Standup notes",
        blurb: "Yesterday's commits in the working folder's repositories, by repository.",
        schedule: "weekdays at 9am",
        prompt: "Write my standup notes from the git history of the repositories in the working folder.\n\n\
- Cover commits from the last 24 hours (the last 72 on a Monday), grouped by repository, then by author.\n\
- Summarize each group in a sentence or two of plain language, not commit hashes.\n\
- List branches with commits that are not merged yet.\n\
- Do not change, commit or push anything.",
    },
    Preset {
        id: "dependencies",
        title: "Dependency check",
        blurb: "Outdated or vulnerable dependencies in the working folder's projects.",
        schedule: "every monday 9am",
        prompt: "Check the projects in the working folder for outdated or vulnerable dependencies.\n\n\
- Use the ecosystem's own tools where they exist (for example go list -m -u, npm outdated, npm audit, cargo outdated, pip list --outdated).\n\
- Report known vulnerabilities first, with their severity and the version that fixes them, then major-version updates, then the rest in one line each.\n\
- Do not upgrade, install or change anything.",
    },
    Preset {
        id: "tests",
        title: "Test run",
        blurb: "Runs the test suites and reports only what fails.",
        schedule: "weekdays at 7am",
        prompt: "Run the test suites of the projects in the working folder.\n\n\
- Find how each project runs its tests (its README, Makefile, package scripts or language defaults).\n\
- Report only failures: the test, the error, and the file and line when known. If everything passes, say so in one line.\n\
- Do not change any files to make tests pass.",
    },
    Preset {
        id: "todos",
        title: "New TODOs",
        blurb: "TODO and FIXME comments added in the last week.",
        schedule: "every friday 3pm",
        prompt: "List the TODO, FIXME and HACK comments added in the last 7 days in the git repositories of the working folder.\n\n\
- Use git log -p or git blame to find when each was added and by whom.\n\
- Group them by repository and file, with the line and the comment text.\n\
- Do not change anything.",
    },
    Preset {
        id: "changelog",
        title: "Changelog draft",
        blurb: "A draft of this week's changes, for release notes.",
        schedule: "every friday 4pm",
        prompt: "Draft a changelog of this week's changes in the git repositories of the working folder, for release notes.\n\n\
- Read the commits of the last 7 days on each repository's default branch.\n\
- Group entries under Added, Changed, Fixed and Removed, written for the people who use the software, not for its developers.\n\
- Leave out merges, formatting and dependency-only commits.\n\
- Do not change, commit or push anything.",
    },
    Preset {
        id: "reviews",
        title: "Pull requests waiting",
        blurb: "Open pull requests that wait for a review, with the GitHub CLI.",
        schedule: "weekdays at 9am",
        prompt: "List the open pull requests that are waiting for my review, using the GitHub CLI (gh).\n\n\
- Use gh search prs --review-requested=@me --state=open, and also the open pull requests of the repositories in the working folder.\n\
- For each, give the repository, the title, the author, how long it has been open and its checks' state.\n\
- Oldest first. Do not comment, approve or change anything.",
    },
    Preset {
        id: "disk",
        title: "Disk space report",
        blurb: "Large build caches and files in the working folder.",
        schedule: "every sunday 10am",
        prompt: "Report what takes the most disk space in the working folder.\n\n\
- List the 15 largest folders and files, with their sizes.\n\
- Point out build output and caches that can be rebuilt (for example target, node_modules, dist, .venv), with the command that would clean each.\n\
- Do not delete or move anything.",
    },
];

/// The preset called `id`.
pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// A model or provider id. It goes to Hermes inside JSON, so any printable name will do
/// (`openrouter/anthropic/x`, `qwen3:8b`, `claude-opus-5-5[1m]`).
pub fn plain_model(m: &str) -> bool {
    !m.is_empty() && m.len() <= 200 && !m.starts_with('-') && !m.chars().any(char::is_control)
}

/// A job id as Hermes makes them (hex), or a plain name: it goes into a URL path.
pub fn plain_job_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

/// One scheduled task, as `GET /api/cron/jobs` lists it.
#[derive(Clone, PartialEq, Default)]
pub struct Task {
    pub id: String,
    pub name: String,
    /// The whole prompt.
    pub prompt: String,
    /// When it runs, in Hermes's words (`every 2h`, `0 9 * * *`), which Hermes takes back as is.
    pub schedule: String,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub workdir: Option<String>,
    pub enabled: bool,
    pub next_run_at: Option<String>,
    pub last_run_at: Option<String>,
    pub last_status: Option<String>,
    pub last_error: Option<String>,
    pub last_delivery_error: Option<String>,
    /// A run is going on now.
    pub running: bool,
}

impl std::fmt::Debug for Task {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Task")
            .field("id", &self.id)
            .field("schedule", &self.schedule)
            .field("enabled", &self.enabled)
            .field("running", &self.running)
            .finish_non_exhaustive()
    }
}

/// Seconds since the epoch of an ISO 8601 time with an offset (`2026-12-07T13:05:22.5-05:00`, `…Z`),
/// as Hermes writes run times. A time without an offset is not placed: `None`.
pub fn iso_epoch(iso: &str) -> Option<f64> {
    let b = iso.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        iso.get(r.clone())
            .filter(|s| s.bytes().all(|c| c.is_ascii_digit()))?
            .parse()
            .ok()
    };
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || !matches!(b[10], b'T' | b' ') {
        return None;
    }
    let (y, mo, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let (h, mi, s) = (num(11..13)?, num(14..16)?, num(17..19)?);
    let mut i = 19;
    let mut frac = 0.0;
    if b.get(i) == Some(&b'.') {
        let start = i + 1;
        i = start;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        frac = format!("0.{}", iso.get(start..i)?).parse().ok()?;
    }
    let offset = match b.get(i) {
        Some(b'Z') | Some(b'z') => 0,
        Some(sign @ (b'+' | b'-')) => {
            let (oh, om) = (num(i + 1..i + 3)?, num(i + 4..i + 6)?);
            let o = oh * 3600 + om * 60;
            if *sign == b'-' {
                -o
            } else {
                o
            }
        }
        _ => return None,
    };
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || s > 60 {
        return None;
    }
    // Days from 1970-01-01 (Howard Hinnant's days_from_civil).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some((days * 86_400 + h * 3600 + mi * 60 + s - offset) as f64 + frac)
}

fn text(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

impl Task {
    /// One job object; `None` without an id.
    pub fn from_json(v: &Value) -> Option<Task> {
        let id = text(v, "id").or_else(|| text(v, "job_id"))?;
        let schedule = text(v, "schedule_display")
            .or_else(|| v.get("schedule").and_then(|s| text(s, "display")))
            .or_else(|| text(v, "schedule"))
            .or_else(|| v.get("schedule").and_then(|s| text(s, "expr")))
            .unwrap_or_default();
        let running = v.get("live_execution").is_some_and(|l| !l.is_null())
            || v.get("state").and_then(Value::as_str) == Some("running");
        Some(Task {
            name: text(v, "name").unwrap_or_else(|| id.clone()),
            id,
            prompt: text(v, "prompt").unwrap_or_default(),
            schedule,
            model: text(v, "model"),
            provider: text(v, "provider"),
            workdir: text(v, "workdir"),
            enabled: v.get("enabled").and_then(Value::as_bool).unwrap_or(true),
            next_run_at: text(v, "next_run_at"),
            last_run_at: text(v, "last_run_at"),
            last_status: text(v, "last_status"),
            last_error: text(v, "last_error"),
            last_delivery_error: text(v, "last_delivery_error"),
            running,
        })
    }

    /// The task's state in plain words.
    pub fn state(&self) -> &'static str {
        if self.running {
            "Running"
        } else if !self.enabled {
            "Paused"
        } else if self.last_error.is_some()
            || self
                .last_status
                .as_deref()
                .is_some_and(|s| s != "ok" && s != "success")
        {
            "Last run failed"
        } else {
            "Scheduled"
        }
    }
}

/// `GET /api/cron/jobs`: the tasks, enabled first, then by name.
pub fn tasks_from(v: &Value) -> Result<Vec<Task>, String> {
    let list = v
        .as_array()
        .or_else(|| v.get("jobs").and_then(Value::as_array))
        .ok_or_else(|| "Hermes's task list was not understood.".to_owned())?;
    let mut tasks: Vec<Task> = list.iter().filter_map(Task::from_json).collect();
    tasks.sort_by(|a, b| {
        (!a.enabled, a.name.to_lowercase()).cmp(&(!b.enabled, b.name.to_lowercase()))
    });
    Ok(tasks)
}

/// What to change on a task. `None` leaves a field as it is.
#[derive(Clone, Default, PartialEq)]
pub struct JobEdit {
    pub name: Option<String>,
    pub schedule: Option<String>,
    pub prompt: Option<String>,
    /// (provider, model). An empty pair goes back to the profile's default model.
    pub model: Option<(String, String)>,
    /// The folder a run starts in; an empty string clears it.
    pub workdir: Option<String>,
}

impl std::fmt::Debug for JobEdit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JobEdit")
            .field("name", &self.name.as_ref().map(|_| "…"))
            .field("schedule", &self.schedule)
            .field("prompt", &self.prompt.as_ref().map(|_| "<redacted>"))
            .field("model", &self.model)
            .field("workdir", &self.workdir.as_ref().map(|_| "…"))
            .finish()
    }
}

impl JobEdit {
    pub fn is_empty(&self) -> bool {
        *self == JobEdit::default()
    }
}

/// Why a request was not built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    JobId,
    Model,
    /// Text with a NUL or another control character other than a newline or tab.
    Text,
    Folder,
    /// A new task needs a name, a schedule and a prompt.
    Missing,
    Nothing,
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EditError::JobId => "This task's id cannot be passed to Hermes.",
            EditError::Model => "That model's name cannot be passed to Hermes.",
            EditError::Text => "The name, schedule or prompt holds a character Hermes cannot take.",
            EditError::Folder => "The folder must be a full path.",
            EditError::Missing => "A task needs a name, when it runs, and a prompt.",
            EditError::Nothing => "Nothing to change.",
        })
    }
}

fn clean_text(t: &str) -> Result<(), EditError> {
    if t.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        Err(EditError::Text)
    } else {
        Ok(())
    }
}

/// The checked fields of an edit, as Hermes names them.
fn fields(e: &JobEdit) -> Result<Map<String, Value>, EditError> {
    let mut m = Map::new();
    for (key, v) in [
        ("name", &e.name),
        ("schedule", &e.schedule),
        ("prompt", &e.prompt),
    ] {
        if let Some(v) = v {
            clean_text(v)?;
            m.insert(key.into(), json!(v));
        }
    }
    if let Some((provider, model)) = &e.model {
        if provider.is_empty() && model.is_empty() {
            // Back to the profile's default model (Hermes stores empty as none).
            m.insert("model".into(), json!(""));
            m.insert("provider".into(), json!(""));
        } else if plain_model(provider) && plain_model(model) {
            m.insert("model".into(), json!(model));
            m.insert("provider".into(), json!(provider));
        } else {
            return Err(EditError::Model);
        }
    }
    if let Some(w) = &e.workdir {
        if !(w.is_empty() || w.starts_with('/')) || w.contains('\n') {
            return Err(EditError::Folder);
        }
        clean_text(w)?;
        m.insert("workdir".into(), json!(w));
    }
    Ok(m)
}

/// The body of `POST /api/cron/jobs`: a new task with everything in one request. Delivery stays
/// local (ADR 0007: results land in the Inbox).
pub fn create_body(e: &JobEdit) -> Result<Value, EditError> {
    let filled = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    if !(filled(&e.name) && filled(&e.schedule) && filled(&e.prompt)) {
        return Err(EditError::Missing);
    }
    let mut m = fields(e)?;
    // A new task with no model or folder simply leaves them out.
    m.retain(|_, v| v.as_str() != Some(""));
    m.insert("deliver".into(), json!("local"));
    Ok(Value::Object(m))
}

/// The body of `PUT /api/cron/jobs/{id}`: only what changed.
pub fn update_body(e: &JobEdit) -> Result<Value, EditError> {
    if e.is_empty() {
        return Err(EditError::Nothing);
    }
    Ok(json!({ "updates": Value::Object(fields(e)?) }))
}

/// `/api/cron/jobs/{id}` plus `suffix` (`""`, `/pause`, `/trigger`, …), for a plain id only.
pub fn job_path(id: &str, suffix: &str) -> Result<String, EditError> {
    if !plain_job_id(id) {
        return Err(EditError::JobId);
    }
    Ok(format!("/api/cron/jobs/{id}{suffix}"))
}

/// The ids in a `GET /api/cron/jobs/{id}/runs` answer, newest first.
pub fn run_ids(answer: &Value) -> Vec<String> {
    let runs = answer["runs"].as_array().into_iter().flatten();
    runs.filter_map(|r| r["id"].as_str().map(str::to_owned))
        .collect()
}

/// The conversation of the run that appeared between two looks at a task's runs. None when that run
/// left no conversation: a script-only task's rows have ids of Hermes's own (`cron_output:…`).
pub fn new_run(before: &[String], after: &[String]) -> Option<String> {
    let new = after.iter().find(|id| !before.contains(id))?;
    (!new.is_empty() && !new.contains(':')).then(|| new.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_run_is_the_one_that_was_not_there_before() {
        let ids = |v: Value| run_ids(&json!({ "runs": v, "limit": 20 }));
        let before = ids(json!([{ "id": "local-1" }]));
        let after = ids(json!([{ "id": "local-2" }, { "id": "local-1" }]));
        assert_eq!(new_run(&before, &after).as_deref(), Some("local-2"));
        assert_eq!(new_run(&[], &before).as_deref(), Some("local-1"));
        // Nothing new: never an older run.
        assert_eq!(new_run(&before, &before), None);
        // A script's run has no conversation, and an older one is not offered in its place.
        let script = ids(json!([{ "id": "cron_output:j:2026" }, { "id": "local-1" }]));
        assert_eq!(new_run(&before, &script), None);
        assert!(run_ids(&json!({})).is_empty());
    }

    #[test]
    fn run_times_with_an_offset_become_epoch_seconds() {
        assert_eq!(iso_epoch("1970-01-01T00:00:00Z"), Some(0.0));
        assert_eq!(
            iso_epoch("2026-12-07T18:00:00+00:00"),
            Some(1_796_666_400.0)
        );
        assert_eq!(
            iso_epoch("2026-12-07T13:00:00-05:00"),
            Some(1_796_666_400.0)
        );
        assert_eq!(
            iso_epoch("2026-12-07T13:00:00.5-05:00"),
            Some(1_796_666_400.5)
        );
        assert_eq!(iso_epoch("2024-02-29T00:00:00Z"), Some(1_709_164_800.0));
        // Without an offset the time cannot be placed; nonsense is refused.
        assert_eq!(iso_epoch("2026-12-07T13:00:00"), None);
        assert_eq!(iso_epoch("2026-13-07T13:00:00Z"), None);
        assert_eq!(iso_epoch("soon"), None);
    }

    #[test]
    fn presets_are_complete_and_distinct() {
        let mut ids = std::collections::HashSet::new();
        for p in PRESETS {
            assert!(ids.insert(p.id), "duplicate {}", p.id);
            assert!(!p.title.is_empty() && !p.blurb.is_empty() && !p.schedule.is_empty());
            assert!(p.prompt.len() > 80, "{} is too short to stand alone", p.id);
            // Every preset reports and changes nothing.
            assert!(
                p.prompt.contains("Do not"),
                "{} must say what not to do",
                p.id
            );
            assert!(clean_text(p.prompt).is_ok());
        }
        assert_eq!(preset("tests").map(|p| p.title), Some("Test run"));
        assert!(preset("nope").is_none());
    }

    #[test]
    fn a_real_rest_job_parses_with_its_whole_prompt() {
        let v = json!([{
            "id": "21a2066f411d", "name": "probe", "prompt": "-v first\nsecond line",
            "model": "claude-sonnet-5-5", "provider": "anthropic",
            "schedule": {"kind": "interval", "minutes": 120, "display": "every 120m"},
            "schedule_display": "every 120m", "enabled": true, "state": "scheduled",
            "next_run_at": "2026-12-03T12:46:43-05:00", "last_status": "ok", "last_error": null,
            "workdir": "/private/tmp", "live_execution": null
        }, {"id": "b", "name": "Another", "enabled": false, "prompt": "x", "schedule": "0 9 * * *"},
           {"name": "no id"}]);
        let t = tasks_from(&v).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].prompt, "-v first\nsecond line");
        assert_eq!(t[0].schedule, "every 120m");
        assert_eq!(t[0].workdir.as_deref(), Some("/private/tmp"));
        assert_eq!(t[0].state(), "Scheduled");
        assert_eq!(t[1].schedule, "0 9 * * *");
        assert_eq!(t[1].state(), "Paused");
        let running = Task::from_json(&json!({"id": "c", "live_execution": {"status": "running"}}));
        assert_eq!(running.unwrap().state(), "Running");
        assert!(tasks_from(&json!({"detail": "x"})).is_err());
    }

    #[test]
    fn a_new_task_is_one_body_with_model_and_folder() {
        let e = JobEdit {
            name: Some("Nightly".into()),
            schedule: Some("every 2h".into()),
            prompt: Some("-v first line\nsecond \"line\" $(id)".into()),
            model: Some(("openrouter".into(), "anthropic/claude-sonnet-5.5".into())),
            workdir: Some("/Users/demo/code/kraft".into()),
        };
        let b = create_body(&e).unwrap();
        assert_eq!(b["prompt"], "-v first line\nsecond \"line\" $(id)");
        assert_eq!(b["model"], "anthropic/claude-sonnet-5.5");
        assert_eq!(b["provider"], "openrouter");
        assert_eq!(b["workdir"], "/Users/demo/code/kraft");
        assert_eq!(b["deliver"], "local");
        let bare = JobEdit {
            model: None,
            workdir: Some(String::new()),
            ..e.clone()
        };
        let b = create_body(&bare).unwrap();
        assert!(b.get("model").is_none() && b.get("workdir").is_none());
        assert_eq!(
            create_body(&JobEdit { prompt: None, ..e }),
            Err(EditError::Missing)
        );
    }

    #[test]
    fn an_update_sends_only_what_changed() {
        let b = update_body(&JobEdit {
            schedule: Some("every 3h".into()),
            model: Some((String::new(), String::new())),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            b,
            json!({"updates": {"schedule": "every 3h", "model": "", "provider": ""}})
        );
        assert_eq!(update_body(&JobEdit::default()), Err(EditError::Nothing));
    }

    #[test]
    fn a_long_context_model_can_be_picked() {
        let b = update_body(&JobEdit {
            model: Some(("sub".into(), "claude-opus-5-5[1m]".into())),
            ..Default::default()
        });
        assert!(b.unwrap().to_string().contains("claude-opus-5-5[1m]"));
    }

    #[test]
    fn unsafe_values_are_refused() {
        let with = |e: JobEdit| update_body(&e);
        assert_eq!(
            with(JobEdit {
                model: Some(("x".into(), "m\nid".into())),
                ..Default::default()
            }),
            Err(EditError::Model)
        );
        assert_eq!(
            with(JobEdit {
                model: Some(("".into(), "gpt".into())),
                ..Default::default()
            }),
            Err(EditError::Model)
        );
        assert_eq!(
            with(JobEdit {
                prompt: Some("a\0b".into()),
                ..Default::default()
            }),
            Err(EditError::Text)
        );
        assert_eq!(
            with(JobEdit {
                workdir: Some("code/kraft".into()),
                ..Default::default()
            }),
            Err(EditError::Folder)
        );
        assert_eq!(job_path("../x", ""), Err(EditError::JobId));
        assert_eq!(job_path("a b", "/run"), Err(EditError::JobId));
        assert_eq!(
            job_path("856a734bc800", "/trigger").unwrap(),
            "/api/cron/jobs/856a734bc800/trigger"
        );
    }

    #[test]
    fn debug_never_shows_the_prompt() {
        let e = JobEdit {
            prompt: Some("secret plan".into()),
            ..Default::default()
        };
        assert!(!format!("{e:?}").contains("secret plan"));
        let t = Task {
            prompt: "secret plan".into(),
            name: "secret name".into(),
            ..Default::default()
        };
        assert!(!format!("{t:?}").contains("secret"));
    }
}
