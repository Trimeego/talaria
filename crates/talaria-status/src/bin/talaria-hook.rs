//! What Claude Code's hooks run (ADR 0017): passes on which event and tool it was, never what the tool
//! was given, to the running Talaria. It prints nothing, always exits 0 and gives up quickly: a hook must
//! never be noticed. A program of its own, because an older Talaria would open its window on a command
//! it does not know.

use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    sync::mpsc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::Deserialize;
use talaria_core::buddy::AgentEvent;
use talaria_status::control::{default_control_path, Request};

/// Everything else in a hook's input is skipped unread.
#[derive(Deserialize)]
struct Input {
    session_id: String,
    hook_event_name: String,
    tool_name: Option<String>,
    agent_id: Option<String>,
    is_interrupt: Option<bool>,
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tell(&done);
        let _ = done.send(false);
    });
    // Claude Code's input first (it should not find its pipe closed), then 300 ms for Talaria.
    if wait.recv_timeout(Duration::from_secs(5)) == Ok(true) {
        let _ = wait.recv_timeout(Duration::from_millis(300));
    }
    std::process::exit(0);
}

fn tell(done: &mpsc::Sender<bool>) -> Option<()> {
    let at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    let mut text = Vec::new();
    std::io::stdin().read_to_end(&mut text).ok()?;
    done.send(true).ok()?;
    // A Rex pane can be inside a Talaria terminal's environment, never the other way round.
    let terminal = std::env::var("REX_BLOCK")
        .or_else(|_| std::env::var("TALARIA_PANE"))
        .ok()
        .filter(|t| !t.is_empty())?;
    let i: Input = serde_json::from_slice(&text).ok()?;
    if i.is_interrupt == Some(true) {
        return None; // the user's doing, not a failure
    }
    let request = Request::AgentEvent(AgentEvent {
        terminal,
        session: i.session_id,
        event: i.hook_event_name,
        tool: i.tool_name,
        subagent: i.agent_id.is_some(),
        at_ms,
    });
    let line = serde_json::to_string(&request).ok()?;
    let mut s = UnixStream::connect(default_control_path()).ok()?;
    s.write_all(line.as_bytes()).ok()?;
    s.write_all(b"\n").ok()?;
    // Talaria answers once it has the request.
    let _ = s.read(&mut [0; 64]);
    Some(())
}
