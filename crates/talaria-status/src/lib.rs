//! The status socket and its client: a small, stable, read-only view of agent state for other tools
//! (shell prompts, Rex panes, scripts). No prompts, transcript text or secrets ever go over it.
//!
//! Unix socket, newline-delimited JSON. A client sends `{"op":"snapshot"}` (every record, then the
//! aggregate, then the server closes) or `{"op":"subscribe"}` (the same, then live updates).

pub mod cli;
pub mod control;
mod hub;
pub mod install;
pub mod mcp;
mod server;
mod time;

use serde::{Deserialize, Serialize};
use talaria_core::session::Activity;

pub use hub::{Hub, Item};
pub use server::{bind_owner_only, serve};

/// What a session is doing, in the words other tools see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Idle,
    Working,
    Error,
    NeedsInput,
}

impl From<Activity> for State {
    fn from(a: Activity) -> Self {
        match a {
            Activity::Idle => State::Idle,
            Activity::Working => State::Working,
            Activity::NeedsInput => State::NeedsInput,
            Activity::Error => State::Error,
        }
    }
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Working => "working",
            State::Error => "error",
            State::NeedsInput => "needs_input",
        }
    }
}

/// What a record is: a Hermes session (the default, left out of the JSON) or a Rex terminal on this Mac.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Session,
    Terminal,
}

impl Kind {
    fn is_session(&self) -> bool {
        *self == Kind::Session
    }
}

/// One session's state. `since` is when Talaria first saw it in this state. For a terminal
/// (`kind: "terminal"`), `profile` is [`TERMINALS`], `session_id` is the Rex block id and `title` names
/// the program and project, never what the program said.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub v: u8,
    pub connection: String,
    pub profile: String,
    pub session_id: String,
    pub title: String,
    pub state: State,
    pub since: String,
    #[serde(default, skip_serializing_if = "Kind::is_session")]
    pub kind: Kind,
}

/// The key Rex terminals are published under ([`Hub::publish`]). A colon never appears in a Hermes
/// profile name, so no profile's sessions can collide with it.
pub const TERMINALS: &str = "rex:terminals";

/// The most urgent state across all sessions: needs_input > error > working > idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aggregate {
    pub v: u8,
    pub aggregate: State,
}

pub const VERSION: u8 = 1;
pub const LOCAL: &str = "local";

/// `~/Library/Application Support/Talaria/status.sock`.
pub fn default_socket_path() -> std::path::PathBuf {
    let home = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    home.join("Library/Application Support/Talaria/status.sock")
}
