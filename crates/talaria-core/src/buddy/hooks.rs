//! Claude Code's hooks for faces (ADR 0017): a small plugin folder that Claude Code loads by itself
//! from its next session. The user's settings are never touched; removing the folder removes it all.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde_json::json;

use super::HookState;

const EVENTS: [&str; 13] = [
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "PermissionRequest",
    "PreCompact",
    "PostCompact",
    "SubagentStart",
    "SubagentStop",
    "Stop",
    "StopFailure",
    "SessionEnd",
];
const FILES: [&str; 3] = [
    "hooks/hooks.json",
    ".claude-plugin/plugin.json",
    ".talaria-installed",
];

fn dir(home: &Path) -> PathBuf {
    home.join(".claude/skills/talaria-buddy")
}

/// What each hook runs. It exits 0 and says nothing whatever happens: outside a Talaria or Rex
/// terminal, with Talaria deleted or moved, or with it closed.
pub fn command(program: &Path) -> String {
    let p = program.to_string_lossy().replace('\'', r"'\''");
    format!(
        "if [ -n \"$TALARIA_PANE$REX_BLOCK\" ] && [ -x '{p}' ]; then '{p}' >/dev/null 2>&1; \
         else cat >/dev/null 2>&1; fi; exit 0"
    )
}

fn hooks_json(program: &Path) -> String {
    let run =
        json!([{ "hooks": [{ "type": "command", "command": command(program), "async": true }] }]);
    let events: serde_json::Map<_, _> = EVENTS
        .iter()
        .map(|e| ((*e).to_owned(), run.clone()))
        .collect();
    serde_json::to_string_pretty(&json!({ "hooks": events })).unwrap_or_default()
}

pub fn state(home: &Path) -> HookState {
    let d = dir(home);
    if d.join(FILES[2]).exists() {
        HookState::Installed
    } else if d.exists() {
        HookState::NotOurs
    } else {
        HookState::Missing
    }
}

/// The user turned it on.
pub fn install(home: &Path, program: &Path) -> io::Result<()> {
    if state(home) == HookState::NotOurs {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    let d = dir(home);
    let manifest = json!({
        "name": "talaria-buddy",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Tells Talaria which kind of work Claude Code is doing, for ESP Buddy's faces.",
    });
    let texts = [
        hooks_json(program),
        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
        String::new(),
    ];
    // The marker first: a half-written folder can still be removed.
    for (name, text) in FILES.iter().zip(texts).rev() {
        let path = d.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text)?;
        fs::rename(tmp, path)?;
    }
    Ok(())
}

/// Removes only what Talaria wrote.
pub fn remove(home: &Path) -> io::Result<()> {
    if state(home) != HookState::Installed {
        return Ok(());
    }
    let d = dir(home);
    for name in FILES {
        match fs::remove_file(d.join(name)) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    for sub in ["hooks", ".claude-plugin", ""] {
        let _ = fs::remove_dir(d.join(sub)); // only when empty
    }
    Ok(())
}

/// At startup: an installed copy follows Talaria when it moves or changes. Installs nothing new.
pub fn keep_current(home: &Path, program: &Path) {
    let now = fs::read_to_string(dir(home).join(FILES[0])).unwrap_or_default();
    if state(home) == HookState::Installed && program.exists() && now != hooks_json(program) {
        let _ = install(home, program);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installs_follows_and_removes_only_its_own_files() {
        let home = std::env::temp_dir().join(format!("talaria-hooks-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        let (a, b) = (Path::new("/bin/sh"), Path::new("/bin/ls"));
        keep_current(&home, a);
        assert_eq!(state(&home), HookState::Missing, "nothing without a click");
        install(&home, a).unwrap();
        assert_eq!(state(&home), HookState::Installed);
        keep_current(&home, b);
        let text = fs::read_to_string(dir(&home).join(FILES[0])).unwrap();
        assert!(text.contains("/bin/ls") && !text.contains("/bin/sh"));
        fs::write(dir(&home).join("notes.txt"), "mine").unwrap();
        remove(&home).unwrap();
        assert!(dir(&home).join("notes.txt").exists());
        assert_eq!(state(&home), HookState::NotOurs);
        assert!(install(&home, a).is_err());
        let _ = fs::remove_dir_all(&home);
    }

    /// Whatever state Talaria is in, the installed command is silent and succeeds.
    #[test]
    fn the_command_never_fails() {
        for (program, pane) in [
            ("/nowhere/it's gone", "p1"),
            ("/usr/bin/false", "p1"),
            ("/usr/bin/false", ""),
            ("/bin/ls", "p1"),
        ] {
            let mut c = std::process::Command::new("/bin/sh")
                .args(["-c", &command(Path::new(program))])
                .env("TALARIA_PANE", pane)
                .env_remove("REX_BLOCK")
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            drop(c.stdin.take());
            let out = c.wait_with_output().unwrap();
            assert!(out.status.success(), "{program}");
            assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{program}");
        }
    }
}
