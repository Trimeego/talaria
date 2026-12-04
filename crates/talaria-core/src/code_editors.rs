//! The code editor a project can be opened in (its ⋯ menu): one program the user chose in Settings →
//! Editor, called with the folder as its only argument (`code <folder>`, `zed <folder>`).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::project_tools::{expand, is_executable};

/// How long an editor's command may take to say it failed. One still running then has opened (some
/// commands last as long as their window).
const FAILS_WITHIN: Duration = Duration::from_secs(10);

/// How long the login shell may take to find a command.
const FOUND_WITHIN: Duration = Duration::from_secs(15);

/// The chosen editor and what its settings screen shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EditorView {
    /// The program's absolute path.
    pub program: Option<PathBuf>,
    /// Being looked for.
    pub busy: bool,
    /// Why the last choice was not taken.
    pub note: Option<String>,
}

/// What the user typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    /// A command's name, to be found on the login shell's PATH.
    Name(String),
    /// A program's path (it may hold spaces).
    Path(PathBuf),
}

/// Reads what the user typed: a path when it has a slash, else a plain command name.
pub fn parse(text: &str, home: &Path) -> Result<Choice, String> {
    let t = text.trim();
    if t.contains('/') {
        let p = expand(t, home);
        return if p.is_absolute() {
            Ok(Choice::Path(p))
        } else {
            Err("Give the program's full path, or just its name.".into())
        };
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+');
    if t.is_empty() || t.starts_with('-') || !t.chars().all(plain) {
        return Err("Give one program, such as code or zed, without options.".into());
    }
    Ok(Choice::Name(t.to_owned()))
}

/// Finds the program: a path as it is; a name through the login shell (an app opened from the Finder
/// does not have the user's PATH), then in the usual folders. Blocks while the shell starts, for a limited time.
pub fn resolve(text: &str, home: &Path, shell: &str) -> Result<PathBuf, String> {
    match parse(text, home)? {
        Choice::Path(p) if is_executable(&p) => Ok(p),
        Choice::Path(p) => Err(format!("{} is not a program that can be run.", p.display())),
        Choice::Name(name) => on_login_path(&name, shell, FOUND_WITHIN)
            .or_else(|| {
                // The usual folders, should the shell not know it or not answer in time.
                [
                    PathBuf::from("/opt/homebrew/bin"),
                    PathBuf::from("/usr/local/bin"),
                    home.join(".local/bin"),
                    home.join("bin"),
                ]
                .into_iter()
                .map(|d| d.join(&name))
                .find(|p| is_executable(p))
            })
            .ok_or_else(|| {
                format!(
                    "{name} was not found. Install its command line tool, or give its full path."
                )
            }),
    }
}

/// `name` was checked plain by `parse`.
fn on_login_path(name: &str, shell: &str, within: Duration) -> Option<PathBuf> {
    use std::os::unix::process::CommandExt;
    let child = Command::new(shell)
        .args(["-l", "-c", &format!("command -v {name}")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .ok()?;
    let group = format!("-{}", child.id());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait_with_output());
    });
    let Ok(out) = rx.recv_timeout(within) else {
        // A login profile that hangs: end it and whatever it started.
        let _ = Command::new("/bin/kill")
            .args(["-KILL", &group])
            .stderr(Stdio::null())
            .status();
        return None;
    };
    let out = out.ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| l.starts_with('/'))
        .map(PathBuf::from)
        .filter(|p| is_executable(p))
}

/// What the menu calls the editor: its program's name.
pub fn label(program: &Path) -> String {
    program
        .file_name()
        .unwrap_or(program.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// Opens `folder` in the editor, without a shell. Blocks until its command ends or has run for a
/// while; false when it could not start or failed.
pub fn open(program: &Path, folder: &Path) -> bool {
    use std::os::unix::process::CommandExt;
    let child = Command::new(program)
        .arg(folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
    let Ok(mut child) = child else { return false };
    // Waited for on its own thread, so one that lasts as long as its window is still reaped.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait().is_ok_and(|s| s.success()));
    });
    rx.recv_timeout(FAILS_WITHIN).unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("talaria-editor-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_and_paths() {
        let home = Path::new("/Users/demo");
        assert_eq!(parse(" zed ", home), Ok(Choice::Name("zed".into())));
        assert_eq!(
            parse("~/bin/my editor", home),
            Ok(Choice::Path("/Users/demo/bin/my editor".into()))
        );
        for bad in ["", "code -n", "-c", "a;b", "$(x)", "bin/code"] {
            assert!(parse(bad, home).is_err(), "{bad}");
        }
    }

    #[test]
    fn finds_a_program_and_refuses_what_cannot_run() {
        let dir = temp("find");
        let bin = dir.join(".local/bin");
        std::fs::create_dir_all(&bin).unwrap();
        let p = script(&bin, "talaria-test-editor", "exit 0");
        assert_eq!(
            resolve("talaria-test-editor", &dir, "/bin/sh"),
            Ok(p.clone())
        );
        assert_eq!(resolve(p.to_str().unwrap(), &dir, "/bin/sh"), Ok(p));
        assert!(resolve("talaria-no-such-editor", &dir, "/bin/sh").is_err());
        assert!(resolve(bin.to_str().unwrap(), &dir, "/bin/sh").is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_shell_that_hangs_is_given_up_on() {
        let dir = temp("hang");
        let shell = script(&dir, "sh", "sleep 30");
        let t = std::time::Instant::now();
        let found = on_login_path("zed", shell.to_str().unwrap(), Duration::from_millis(200));
        assert_eq!(found, None);
        assert!(t.elapsed() < Duration::from_secs(10));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_folder_arrives_as_one_argument() {
        let dir = temp("open");
        let folder = dir.join("it's a folder");
        std::fs::create_dir_all(&folder).unwrap();
        let ok = script(&dir, "ok", r#"printf '%s|%s' "$#" "$1" > "$1/got""#);
        assert!(open(&ok, &folder));
        assert_eq!(
            std::fs::read_to_string(folder.join("got")).unwrap(),
            format!("1|{}", folder.display())
        );
        assert!(!open(&script(&dir, "bad", "exit 3"), &folder));
        assert!(!open(&dir.join("gone"), &folder));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
