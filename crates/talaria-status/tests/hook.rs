//! `talaria-hook` is never noticed by Claude Code (ADR 0017): no output, exit 0, quickly.
use std::{
    io::{BufRead, BufReader, Write},
    os::unix::net::UnixListener,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const INPUT: &str = r#"{"session_id":"s1","hook_event_name":"PreToolUse","tool_name":"Bash",
    "tool_input":{"command":"SECRET"},"cwd":"/SECRET"}"#;

fn hook(home: &Path, pane: &str, input: &str) -> Duration {
    let began = Instant::now();
    let mut c = Command::new(env!("CARGO_BIN_EXE_talaria-hook"))
        .env("HOME", home)
        .env("TALARIA_PANE", pane)
        .env_remove("REX_BLOCK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = c.stdin.take().unwrap().write_all(input.as_bytes());
    let out = c.wait_with_output().unwrap();
    assert!(out.status.success() && out.stdout.is_empty() && out.stderr.is_empty());
    began.elapsed()
}

#[test]
fn says_names_only_and_is_never_noticed() {
    let home = std::path::PathBuf::from(format!("/tmp/th{}", std::process::id()));
    let dir = home.join("Library/Application Support/Talaria");
    std::fs::create_dir_all(&dir).unwrap();
    let quick = Duration::from_secs(2);
    // Closed, outside a terminal, and nonsense.
    assert!(hook(&home, "p1", INPUT) < quick);
    assert!(hook(&home, "", INPUT) < quick);
    assert!(hook(&home, "p1", "nonsense") < quick);
    // Hung: it accepts and never answers.
    let l = UnixListener::bind(dir.join("control.sock")).unwrap();
    assert!(hook(&home, "p1", INPUT) < quick);
    let mut line = String::new();
    BufReader::new(l.accept().unwrap().0)
        .read_line(&mut line)
        .unwrap();
    assert!(line.contains(r#""tool":"Bash""#) && line.contains(r#""terminal":"p1""#));
    assert!(!line.contains("SECRET"), "{line}");
    let _ = std::fs::remove_dir_all(&home);
}
