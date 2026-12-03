//! Installing Hermes Agent when this Mac has none, at the user's click: what Hermes's official
//! installer (`install.sh`) says through its stage protocol, and how far a run has got.
//!
//! The protocol is the one Hermes's own setup app drives: `install.sh --manifest` prints the stages as
//! JSON (`protocol_version` 1), and `install.sh --stage NAME --non-interactive --json` runs one stage,
//! printing its progress and, last, a result frame `{"ok":…,"stage":…,"skipped":…,"reason":…}`.

use serde::Deserialize;
use serde_json::Value;

/// The installer's official address (Hermes's install docs). Hermes publishes no checksum for it, so
/// Talaria says "over HTTPS from the official address", never "verified".
pub const INSTALLER_URL: &str = "https://hermes-agent.nousresearch.com/install.sh";

/// The same install, by hand, for when Talaria's run cannot go on.
pub const ONE_LINER: &str = "curl -fsSL https://hermes-agent.nousresearch.com/install.sh | bash";

/// One stage of the installer, as its manifest lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Stage {
    pub name: String,
    pub title: String,
    /// It asks questions (API keys, the gateway service); a non-interactive run skips it.
    #[serde(default)]
    pub needs_user_input: bool,
}

/// The stages `--manifest` printed, or why they cannot be used.
pub fn manifest_from(stdout: &str) -> Result<Vec<Stage>, String> {
    let v: Value = stdout
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l.trim()).ok())
        .ok_or("The installer did not list its steps.")?;
    if v.get("protocol_version").and_then(Value::as_u64) != Some(1) {
        return Err(
            "This version of Hermes's installer speaks a protocol Talaria does not know.".into(),
        );
    }
    let stages: Vec<Stage> =
        serde_json::from_value(v.get("stages").cloned().unwrap_or_default())
            .map_err(|_| "The installer listed its steps in a form Talaria does not know.")?;
    let plain = |s: &Stage| {
        !s.name.is_empty()
            && s.name.len() <= 40
            && s.name
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    };
    if stages.is_empty() || !stages.iter().all(plain) {
        return Err("The installer listed no usable steps.".into());
    }
    Ok(stages)
}

/// How one stage ended, from its result frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageResult {
    pub ok: bool,
    pub skipped: bool,
    pub reason: Option<String>,
}

/// A line that is the stage's result frame.
pub fn result_frame(line: &str) -> Option<StageResult> {
    let v: Value = serde_json::from_str(line.trim()).ok()?;
    let ok = v.get("ok")?.as_bool()?;
    v.get("stage")?.as_str()?;
    Some(StageResult {
        ok,
        skipped: v.get("skipped").and_then(Value::as_bool).unwrap_or(false),
        reason: v
            .get("reason")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .filter(|r| !r.is_empty()),
    })
}

/// The last result frame in a stage's output.
pub fn stage_result(stdout: &str) -> Option<StageResult> {
    stdout.lines().rev().find_map(result_frame)
}

/// What came down is Hermes's installer and not, say, an error page.
pub fn looks_like_installer(text: &str) -> bool {
    text.len() < 1_000_000
        && text.starts_with("#!/usr/bin/env bash")
        && text.contains("Hermes Agent bootstrap")
        && text.contains("--manifest")
}

/// A progress line as the user sees it: no terminal styling, no control characters, not too long.
pub fn tidy_line(line: &str) -> String {
    let mut out = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // CSI (ESC [ … final byte) or OSC (ESC ] … BEL or ESC \); anything else: drop ESC and one.
            match chars.next() {
                Some('[') => {
                    for d in chars.by_ref() {
                        if ('@'..='~').contains(&d) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    while let Some(d) = chars.next() {
                        if d == '\u{7}' || (d == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                _ => {}
            }
        } else if c == '\r' {
            out.clear();
        } else if !c.is_control() {
            out.push(c);
        }
    }
    let out = out.trim();
    match out.char_indices().nth(160) {
        Some((i, _)) => format!("{}…", &out[..i]),
        None => out.to_owned(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepState {
    Waiting,
    Running,
    Done,
    /// The installer skipped it (it asks questions; Hermes's own setup covers it later).
    Skipped,
    Failed,
}

/// How far an install has got, shown in place of "Hermes is not installed".
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Install {
    #[default]
    Idle,
    /// Downloading the installer, before its steps are known.
    Starting,
    Running {
        steps: Vec<(Stage, StepState)>,
        /// The installer's latest progress line.
        line: Option<String>,
    },
    Failed {
        steps: Vec<(Stage, StepState)>,
        message: String,
    },
    /// Every step finished; Talaria is connecting.
    Done,
}

impl Install {
    pub fn is_running(&self) -> bool {
        matches!(self, Install::Starting | Install::Running { .. })
    }

    /// The steps from a manifest, none started.
    pub fn begin(stages: Vec<Stage>) -> Install {
        Install::Running {
            steps: stages
                .into_iter()
                .map(|s| (s, StepState::Waiting))
                .collect(),
            line: None,
        }
    }

    pub fn set_step(&mut self, name: &str, state: StepState) {
        if let Install::Running { steps, line } = self {
            if let Some(s) = steps.iter_mut().find(|(s, _)| s.name == name) {
                s.1 = state;
            }
            if state == StepState::Running {
                *line = None;
            }
        }
    }

    pub fn set_line(&mut self, text: String) {
        if let Install::Running { line, .. } = self {
            if !text.is_empty() {
                *line = Some(text);
            }
        }
    }

    /// Stops the run with a message; a step still running is marked failed.
    pub fn fail(&mut self, message: String) {
        let steps = match std::mem::take(self) {
            Install::Running { mut steps, .. } => {
                for s in &mut steps {
                    if s.1 == StepState::Running {
                        s.1 = StepState::Failed;
                    }
                }
                steps
            }
            _ => Vec::new(),
        };
        *self = Install::Failed { steps, message };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"{"protocol_version":1,"stages":[{"name":"prerequisites","title":"System prerequisites","category":"runtime","needs_user_input":false},{"name":"setup","title":"Configure API keys and settings","category":"configuration","needs_user_input":true}]}"#;

    #[test]
    fn the_manifest_gives_the_steps_and_an_unknown_protocol_is_refused() {
        let st = manifest_from(&format!("noise\n{MANIFEST}\n")).unwrap();
        assert_eq!(st.len(), 2);
        assert_eq!(st[0].title, "System prerequisites");
        assert!(st[1].needs_user_input);
        assert!(manifest_from(&MANIFEST.replace(":1,", ":2,")).is_err());
        assert!(manifest_from("not json").is_err());
        assert!(manifest_from(&MANIFEST.replace("prerequisites", "x; rm -rf ~")).is_err());
    }

    #[test]
    fn a_stage_ends_with_its_frame_and_progress_lines_are_tidied() {
        let out = "Cloning…\n{\"ok\":false,\"stage\":\"repository\",\"skipped\":false,\"reason\":\"git failed\"}\n";
        let r = stage_result(out).unwrap();
        assert!(!r.ok && !r.skipped);
        assert_eq!(r.reason.as_deref(), Some("git failed"));
        assert_eq!(
            stage_result("{\"ok\":true,\"stage\":\"setup\",\"skipped\":true}").map(|r| r.skipped),
            Some(true)
        );
        assert_eq!(stage_result("just text"), None);
        assert_eq!(
            tidy_line("\u{1b}[1;32m✓\u{1b}[0m done\u{1b}]8;;http://x\u{7}"),
            "✓ done"
        );
        assert_eq!(tidy_line("10%\r50%\r100% fetched"), "100% fetched");
        assert!(tidy_line(&"x".repeat(400)).chars().count() <= 161);
    }

    #[test]
    fn an_install_moves_through_its_steps_and_a_failure_marks_the_running_one() {
        let mut i = Install::begin(manifest_from(MANIFEST).unwrap());
        assert!(i.is_running());
        i.set_step("prerequisites", StepState::Running);
        i.set_line("Checking git".into());
        i.fail("git is missing".into());
        match &i {
            Install::Failed { steps, message } => {
                assert_eq!(steps[0].1, StepState::Failed);
                assert_eq!(steps[1].1, StepState::Waiting);
                assert_eq!(message, "git is missing");
            }
            other => panic!("{other:?}"),
        }
        assert!(!i.is_running());
        assert!(looks_like_installer(
            "#!/usr/bin/env bash\n# Hermes Agent bootstrap\n--manifest"
        ));
        assert!(!looks_like_installer("<html>Not found</html>"));
    }
}
