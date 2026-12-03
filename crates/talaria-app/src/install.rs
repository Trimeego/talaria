//! Runs Hermes's official installer at the user's click, step by step through its stage protocol
//! (`talaria_core::hermes_install`), reporting progress to the window.
//!
//! The installer is downloaded over HTTPS from its official address into a private folder made for
//! this run, checked to be the installer, run as the user (never with administrator rights), and the
//! folder removed afterwards. Each step runs in its own process group so Cancel, or Talaria quitting
//! (`stop_running`, from the app's quit hook), stops everything it started. The installer's output goes to the window only, never to the log.

use std::path::{Path, PathBuf};
use std::process::Stdio;

use talaria_core::hermes_install::{self as hi, Stage, StepState};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::watch;

/// Where the installer comes from: its official address, or (tests only) a file.
pub enum Source {
    Official,
    #[cfg(test)]
    File(PathBuf),
}

/// What the run tells the window.
pub trait Progress: Send + Sync {
    fn update(&self, f: Box<dyn FnOnce(&mut hi::Install) + Send>);
}

/// A folder only this user can read, made for one run and removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self, String> {
        use std::os::unix::fs::DirBuilderExt;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!(
            "talaria-hermes-install-{}-{nanos}",
            std::process::id()
        ));
        // `create`, not `create_all`: it fails if the folder already exists, so nothing planted there
        // beforehand is used.
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .map_err(|e| format!("Could not make a folder for the installer: {e}"))?;
        Ok(Self(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The process group of the step running now, for `stop_running` when the app quits (quitting
/// exits the process without dropping the install's task, so `Group`'s Drop would not run).
static RUNNING: std::sync::Mutex<Option<u32>> = std::sync::Mutex::new(None);

fn kill_group(pid: u32) {
    let _ = std::process::Command::new("/bin/kill")
        .args(["-TERM", "--", &format!("-{pid}")])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// Stops the step running now, if any: called from the app's quit hook.
pub fn stop_running() {
    if let Some(pid) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take() {
        kill_group(pid);
    }
}

/// Stops a step's whole process group if the step is abandoned (Cancel, or its task dropped).
struct Group(Option<u32>);

impl Group {
    fn new(pid: Option<u32>) -> Self {
        *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = pid;
        Group(pid)
    }

    /// The step ended by itself: nothing to stop (and its id may be reused).
    fn finished(&mut self) {
        self.0 = None;
        RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take();
    }

    fn stop(&mut self) {
        if let Some(pid) = self.0.take() {
            RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take();
            kill_group(pid);
        }
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Runs the whole install. `Err` carries what to tell the user; "Cancelled." when they stopped it.
pub async fn run(
    source: Source,
    progress: &dyn Progress,
    mut cancel: watch::Receiver<bool>,
) -> Result<(), String> {
    progress.update(Box::new(|i| *i = hi::Install::Starting));
    let scratch = Scratch::new()?;
    let script = scratch.0.join("install.sh");
    match source {
        Source::Official => download(hi::INSTALLER_URL, &script, &mut cancel).await?,
        #[cfg(test)]
        Source::File(p) => {
            std::fs::copy(&p, &script).map_err(|e| e.to_string())?;
        }
    }
    let text = std::fs::read_to_string(&script).unwrap_or_default();
    if !hi::looks_like_installer(&text) {
        return Err("What came from Hermes's address is not its installer.".into());
    }
    let (_, manifest) = step(&script, &["--manifest"], None, progress, &mut cancel).await?;
    let stages = hi::manifest_from(&manifest)?;
    let list = stages.clone();
    progress.update(Box::new(move |i| *i = hi::Install::begin(list)));
    for stage in stages {
        run_stage(&script, &stage, progress, &mut cancel).await?;
    }
    progress.update(Box::new(|i| *i = hi::Install::Done));
    Ok(())
}

async fn run_stage(
    script: &Path,
    stage: &Stage,
    progress: &dyn Progress,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(), String> {
    let name = stage.name.clone();
    let mark = |state: StepState| {
        let name = name.clone();
        progress.update(Box::new(move |i| i.set_step(&name, state)));
    };
    // It asks questions; Hermes's own setup (and Talaria's Providers screen) covers it later.
    if stage.needs_user_input {
        mark(StepState::Skipped);
        return Ok(());
    }
    mark(StepState::Running);
    let args = [
        "--stage",
        stage.name.as_str(),
        "--non-interactive",
        "--json",
    ];
    let (code, stdout) = step(script, &args, Some(&stage.name), progress, cancel).await?;
    match hi::stage_result(&stdout) {
        Some(r) if r.ok && r.skipped => {
            mark(StepState::Skipped);
            Ok(())
        }
        Some(r) if r.ok => {
            mark(StepState::Done);
            Ok(())
        }
        Some(r) => Err(r
            .reason
            .unwrap_or_else(|| format!("“{}” did not finish.", stage.title))),
        None => Err(format!(
            "The installer stopped during “{}” without saying why (exit {}).",
            stage.title,
            code.map_or("unknown".into(), |c| c.to_string())
        )),
    }
}

/// Runs the installer once with `args` in its own process group, showing its lines as progress (when
/// `showing` a step), and returns its exit code and standard output.
async fn step(
    script: &Path,
    args: &[&str],
    showing: Option<&str>,
    progress: &dyn Progress,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(Option<i32>, String), String> {
    let home = std::env::var("HOME").map_err(|_| "HOME is not set.".to_owned())?;
    // A Mac app starts with a bare PATH; the installer looks for git, curl and Homebrew.
    let path = format!(
        "{}:/opt/homebrew/bin:/usr/local/bin:{home}/.local/bin",
        std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into())
    );
    let mut child = Command::new("/bin/bash")
        .arg(script)
        .args(args)
        .current_dir(&home)
        .env("PATH", path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| format!("Could not start the installer: {e}"))?;
    let mut group = Group::new(child.id());
    let mut out = BufReader::new(child.stdout.take().expect("piped")).lines();
    let mut err = BufReader::new(child.stderr.take().expect("piped")).lines();
    let mut stdout = String::new();
    let (mut out_done, mut err_done) = (false, false);
    let show = |line: &str| {
        if showing.is_some() && hi::result_frame(line).is_none() {
            let line = hi::tidy_line(line);
            progress.update(Box::new(move |i| i.set_line(line)));
        }
    };
    while !(out_done && err_done) {
        tokio::select! {
            l = out.next_line(), if !out_done => match l {
                Ok(Some(l)) => { show(&l); stdout.push_str(&l); stdout.push('\n'); }
                _ => out_done = true,
            },
            l = err.next_line(), if !err_done => match l {
                Ok(Some(l)) => show(&l),
                _ => err_done = true,
            },
            _ = cancel.changed() => {
                group.stop();
                return Err("Cancelled.".into());
            }
        }
    }
    let status = tokio::select! {
        s = child.wait() => s.map_err(|e| e.to_string())?,
        _ = cancel.changed() => {
            group.stop();
            return Err("Cancelled.".into());
        }
    };
    group.finished();
    Ok((status.code(), stdout))
}

/// Fetches the installer with the system's curl: HTTPS only, redirects included.
async fn download(url: &str, to: &Path, cancel: &mut watch::Receiver<bool>) -> Result<(), String> {
    let run = Command::new("/usr/bin/curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--tlsv1.2",
            "--max-time",
            "120",
            "--output",
        ])
        .arg(to)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .output();
    let out = tokio::select! {
        o = run => o.map_err(|e| format!("Could not run curl: {e}"))?,
        _ = cancel.changed() => return Err("Cancelled.".into()),
    };
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "Could not download Hermes's installer: {}",
            hi::tidy_line(&String::from_utf8_lossy(&out.stderr))
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Records the install state as the window would hold it.
    struct Seen(Mutex<hi::Install>);

    impl Progress for Seen {
        fn update(&self, f: Box<dyn FnOnce(&mut hi::Install) + Send>) {
            f(&mut self.0.lock().unwrap());
        }
    }

    /// A stand-in installer speaking the stage protocol. `STUB_FAIL=<stage>` fails that stage,
    /// `STUB_SLOW=<stage>` makes it hang (writing its pid to `$STUB_PID`), `STUB_PROTO` sets the
    /// manifest's protocol version.
    const STUB: &str = r#"#!/usr/bin/env bash
# Hermes Agent bootstrap (test stand-in) --manifest
case "$1" in
  --manifest)
    echo "{\"protocol_version\":${STUB_PROTO:-1},\"stages\":[{\"name\":\"prerequisites\",\"title\":\"System prerequisites\",\"needs_user_input\":false},{\"name\":\"repository\",\"title\":\"Download Hermes Agent\",\"needs_user_input\":false},{\"name\":\"setup\",\"title\":\"Configure API keys\",\"needs_user_input\":true}]}"
    ;;
  --stage)
    printf '\033[1;32m==>\033[0m working on %s\n' "$2"
    echo "to stderr $2" >&2
    if [ "$2" = "${STUB_SLOW:-}" ]; then
      sleep 30 &
      echo $! > "$STUB_PID"
      wait
    fi
    if [ "$2" = "${STUB_FAIL:-}" ]; then
      echo "{\"ok\":false,\"stage\":\"$2\",\"skipped\":false,\"reason\":\"git is missing\"}"
      exit 1
    fi
    echo "{\"ok\":true,\"stage\":\"$2\",\"skipped\":false}"
    ;;
esac
"#;

    /// Writes the stub and runs an install with these environment variables set for it.
    async fn install(env: &[(&str, &str)]) -> (Result<(), String>, hi::Install) {
        let dir =
            std::env::temp_dir().join(format!("talaria-stub-{}-{}", std::process::id(), env.len()));
        let _ = std::fs::create_dir_all(&dir);
        let stub = dir.join("install.sh");
        std::fs::write(&stub, STUB).unwrap();
        for (k, v) in env {
            std::env::set_var(k, v);
        }
        let seen = Seen(Mutex::new(hi::Install::Idle));
        let (_tx, rx) = watch::channel(false);
        let r = run(Source::File(stub), &seen, rx).await;
        for (k, _) in env {
            std::env::remove_var(k);
        }
        let state = seen.0.into_inner().unwrap();
        (r, state)
    }

    // One test: the stub is configured through process-wide environment variables.
    #[tokio::test]
    async fn the_installer_runs_its_steps_stops_at_a_failure_refuses_an_unknown_protocol_and_cancels(
    ) {
        // A full run: steps done, the question step skipped.
        let (r, state) = install(&[]).await;
        assert_eq!(r, Ok(()));
        assert_eq!(state, hi::Install::Done);

        // A failing step stops the run with the installer's reason; later steps never start.
        let (r, state) = install(&[("STUB_FAIL", "prerequisites")]).await;
        assert_eq!(r, Err("git is missing".into()));
        let mut state = state;
        state.fail(r.unwrap_err());
        match state {
            hi::Install::Failed { steps, .. } => {
                assert_eq!(steps[0].1, StepState::Failed);
                assert_eq!(steps[1].1, StepState::Waiting);
            }
            other => panic!("{other:?}"),
        }

        // A protocol Talaria does not know is refused before any step runs.
        let (r, _) = install(&[("STUB_PROTO", "2")]).await;
        assert!(r.unwrap_err().contains("protocol"));

        // Cancel stops the step's whole process group, its children included.
        let dir = std::env::temp_dir().join(format!("talaria-stub-cancel-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let stub = dir.join("install.sh");
        std::fs::write(&stub, STUB).unwrap();
        let pidfile = dir.join("pid");
        std::env::set_var("STUB_SLOW", "repository");
        std::env::set_var("STUB_PID", &pidfile);
        let seen = Seen(Mutex::new(hi::Install::Idle));
        let (tx, rx) = watch::channel(false);
        let canceller = async {
            for _ in 0..100 {
                if pidfile.exists() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            let _ = tx.send(true);
        };
        let (r, ()) = tokio::join!(run(Source::File(stub), &seen, rx), canceller);
        std::env::remove_var("STUB_SLOW");
        std::env::remove_var("STUB_PID");
        assert_eq!(r, Err("Cancelled.".into()));
        let pid = std::fs::read_to_string(&pidfile).unwrap();
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let alive = std::process::Command::new("/bin/kill")
            .args(["-0", pid.trim()])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success();
        assert!(!alive, "the step's child was left running");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
