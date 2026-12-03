//! Scheduled tasks beyond what the gateway's `cron.manage` offers (ADR 0013). The gateway can list,
//! add, pause, resume and remove a job, but not pin its model, change it, set its folder or run it
//! now; Hermes's own command line can (`hermes cron edit|run`). This module holds the curated
//! presets and builds those command lines as argument lists: they are run without a shell, so a
//! prompt or name never meets shell parsing, and every flag value is passed as `--flag=value` so
//! text starting with `-` is never read as a flag. Prompts are the user's text: never logged.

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

/// A value safe as a command-line token: letters, digits and `extra`, not empty, not starting with
/// `-`, and short.
fn plain(x: &str, extra: &[u8]) -> bool {
    !x.is_empty()
        && x.len() <= 200
        && !x.starts_with('-')
        && x.bytes()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
}

/// A profile name (`default` is Hermes's own and takes no flag).
pub fn plain_profile(p: &str) -> bool {
    plain(p, b"-_.") && p.len() <= 64
}

/// A job id as Hermes makes them (hex), or a plain name.
pub fn plain_job_id(id: &str) -> bool {
    plain(id, b"-_") && id.len() <= 64
}

/// A model or provider id: model ids carry `/`, `:`, `.`, `@` and `+` (`openrouter/anthropic/x`,
/// `qwen3:8b`).
pub fn plain_model(m: &str) -> bool {
    plain(m, b"-_./:@+")
}

/// What to change on a job with `hermes cron edit`. `None` leaves a field as it is.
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

/// Why a command line was not built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgsError {
    Profile,
    JobId,
    Model,
    /// Text with a NUL or another control character other than a newline or tab.
    Text,
    Folder,
    Nothing,
}

impl std::fmt::Display for ArgsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ArgsError::Profile => "This profile's name cannot be passed to Hermes.",
            ArgsError::JobId => "This task's id cannot be passed to Hermes.",
            ArgsError::Model => "That model's name cannot be passed to Hermes.",
            ArgsError::Text => "The name, schedule or prompt holds a character Hermes cannot take.",
            ArgsError::Folder => "The folder must be a full path.",
            ArgsError::Nothing => "Nothing to change.",
        })
    }
}

fn profile_args(profile: &str) -> Result<Vec<String>, ArgsError> {
    if !plain_profile(profile) {
        return Err(ArgsError::Profile);
    }
    Ok(if profile == "default" {
        Vec::new()
    } else {
        vec!["--profile".into(), profile.into()]
    })
}

fn clean_text(t: &str) -> Result<(), ArgsError> {
    if t.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        Err(ArgsError::Text)
    } else {
        Ok(())
    }
}

/// `hermes [--profile p] cron edit <job> --name=… --schedule=… --prompt=… --model=… --provider=…
/// --workdir=…`, as arguments after the program.
pub fn edit_args(profile: &str, job_id: &str, e: &JobEdit) -> Result<Vec<String>, ArgsError> {
    let mut a = profile_args(profile)?;
    if !plain_job_id(job_id) {
        return Err(ArgsError::JobId);
    }
    if e.is_empty() {
        return Err(ArgsError::Nothing);
    }
    a.extend(["cron".into(), "edit".into(), job_id.into()]);
    for (flag, v) in [
        ("name", &e.name),
        ("schedule", &e.schedule),
        ("prompt", &e.prompt),
    ] {
        if let Some(v) = v {
            clean_text(v)?;
            a.push(format!("--{flag}={v}"));
        }
    }
    if let Some((provider, model)) = &e.model {
        // Both empty: the profile's default. Otherwise both must be plain.
        if provider.is_empty() && model.is_empty() {
            a.push("--model=".into());
            a.push("--provider=".into());
        } else if plain_model(provider) && plain_model(model) {
            a.push(format!("--model={model}"));
            a.push(format!("--provider={provider}"));
        } else {
            return Err(ArgsError::Model);
        }
    }
    if let Some(w) = &e.workdir {
        if !(w.is_empty() || w.starts_with('/')) {
            return Err(ArgsError::Folder);
        }
        clean_text(w)?;
        if w.contains('\n') {
            return Err(ArgsError::Text);
        }
        a.push(format!("--workdir={w}"));
    }
    Ok(a)
}

/// `hermes [--profile p] cron run <job>`: runs the job now, to its end, in that process.
pub fn run_args(profile: &str, job_id: &str) -> Result<Vec<String>, ArgsError> {
    let mut a = profile_args(profile)?;
    if !plain_job_id(job_id) {
        return Err(ArgsError::JobId);
    }
    a.extend(["cron".into(), "run".into(), job_id.into()]);
    Ok(a)
}

/// Whether a prompt preview from `cron.manage list` is the whole prompt (Hermes cuts previews at
/// 100 characters and adds `...`). Only a whole prompt may be put back into an editor: saving a cut
/// one would lose the rest.
pub fn preview_is_whole(preview: &str) -> bool {
    !(preview.ends_with("...") && preview.chars().count() >= 103)
}

/// The id of the job a `cron.manage add` result created.
pub fn added_job_id(v: &serde_json::Value) -> Option<String> {
    v.get("job_id")
        .or_else(|| v.get("job").and_then(|j| j.get("job_id")))
        .or_else(|| v.get("job").and_then(|j| j.get("id")))
        .and_then(|x| x.as_str())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn an_edit_is_one_argument_per_flag_and_never_a_flag_from_text() {
        let e = JobEdit {
            name: Some("Nightly; rm -rf /".into()),
            prompt: Some("-v first line\nsecond \"line\" $(id)".into()),
            model: Some(("openrouter".into(), "anthropic/claude-sonnet-5.5".into())),
            workdir: Some("/Users/demo/code/kraft".into()),
            ..Default::default()
        };
        let a = edit_args("work", "856a734bc800", &e).unwrap();
        assert_eq!(
            a,
            vec![
                "--profile",
                "work",
                "cron",
                "edit",
                "856a734bc800",
                "--name=Nightly; rm -rf /",
                "--prompt=-v first line\nsecond \"line\" $(id)",
                "--model=anthropic/claude-sonnet-5.5",
                "--provider=openrouter",
                "--workdir=/Users/demo/code/kraft",
            ]
        );
        // The default profile takes no flag.
        let a = edit_args(
            "default",
            "abc",
            &JobEdit {
                schedule: Some("every 2h".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(a, vec!["cron", "edit", "abc", "--schedule=every 2h"]);
    }

    #[test]
    fn unsafe_names_are_refused() {
        let e = JobEdit {
            schedule: Some("every 2h".into()),
            ..Default::default()
        };
        assert_eq!(edit_args("a b", "abc", &e), Err(ArgsError::Profile));
        assert_eq!(edit_args("-p", "abc", &e), Err(ArgsError::Profile));
        assert_eq!(edit_args("work", "--all", &e), Err(ArgsError::JobId));
        assert_eq!(
            edit_args("work", "abc", &JobEdit::default()),
            Err(ArgsError::Nothing)
        );
        let bad_model = JobEdit {
            model: Some(("x".into(), "m; id".into())),
            ..Default::default()
        };
        assert_eq!(edit_args("work", "abc", &bad_model), Err(ArgsError::Model));
        let half = JobEdit {
            model: Some(("".into(), "gpt".into())),
            ..Default::default()
        };
        assert_eq!(edit_args("work", "abc", &half), Err(ArgsError::Model));
        let nul = JobEdit {
            prompt: Some("a\0b".into()),
            ..Default::default()
        };
        assert_eq!(edit_args("work", "abc", &nul), Err(ArgsError::Text));
        let rel = JobEdit {
            workdir: Some("code/kraft".into()),
            ..Default::default()
        };
        assert_eq!(edit_args("work", "abc", &rel), Err(ArgsError::Folder));
        // Back to the profile's default model.
        let reset = JobEdit {
            model: Some((String::new(), String::new())),
            ..Default::default()
        };
        assert!(edit_args("work", "abc", &reset)
            .unwrap()
            .contains(&"--model=".to_owned()));
    }

    #[test]
    fn run_now_names_one_job() {
        assert_eq!(
            run_args("default", "abc").unwrap(),
            vec!["cron", "run", "abc"]
        );
        assert_eq!(
            run_args("w", "abc").unwrap(),
            vec!["--profile", "w", "cron", "run", "abc"]
        );
        assert_eq!(run_args("w", "a b"), Err(ArgsError::JobId));
    }

    #[test]
    fn only_a_whole_preview_goes_back_into_an_editor() {
        assert!(preview_is_whole("say hi"));
        let cut = format!("{}...", "x".repeat(100));
        assert!(!preview_is_whole(&cut));
        assert!(preview_is_whole("Wait..."));
    }

    #[test]
    fn the_new_job_id_is_found_in_an_add_result() {
        let v = serde_json::json!({ "success": true, "job_id": "856a734bc800", "job": {} });
        assert_eq!(added_job_id(&v).as_deref(), Some("856a734bc800"));
        let v = serde_json::json!({ "job": { "job_id": "abc" } });
        assert_eq!(added_job_id(&v).as_deref(), Some("abc"));
        assert_eq!(added_job_id(&serde_json::json!({ "error": "x" })), None);
    }

    #[test]
    fn debug_never_shows_the_prompt() {
        let e = JobEdit {
            prompt: Some("secret plan".into()),
            ..Default::default()
        };
        assert!(!format!("{e:?}").contains("secret plan"));
    }
}
