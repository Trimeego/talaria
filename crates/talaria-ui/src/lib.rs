//! gpui views for Talaria. Views read [`Model`] and dispatch [`Action`]s; they never call the gateway.

mod actions;
mod composer;
mod root;
mod theme;

use gpui::{Context, EventEmitter};
use talaria_core::app::AppState;
use talaria_gateway::prompt::PromptRef;
use tokio::sync::mpsc::UnboundedSender;

pub use actions::init;
pub use root::{open_main_window, Root};

/// What the user asked for. The app layer performs it against the gateway and reports back through
/// [`Model::state`].
#[derive(Debug, Clone)]
pub enum Action {
    RefreshList,
    Select(String),
    /// A new session; `cwd` is a folder the user chose, else the gateway picks its default.
    NewSession {
        cwd: Option<String>,
    },
    Submit {
        session_id: String,
        text: String,
        queued: bool,
    },
    RetryInput {
        session_id: String,
        input_id: String,
    },
    /// Turn a message queued behind the running turn into a steer: the agent reads it mid-turn.
    Steer {
        session_id: String,
        admission_id: String,
    },
    DiscardInput {
        session_id: String,
        input_id: String,
    },
    /// Queue an image file for the next message in this session.
    AttachImage {
        session_id: String,
        path: String,
    },
    DetachImage {
        session_id: String,
        path: String,
    },
    Interrupt {
        session_id: String,
        execution_generation: i64,
    },
    Approve {
        prompt: PromptRef,
        choice: String,
    },
    Clarify {
        prompt: PromptRef,
        answer: String,
    },
    RetryConnection,
    /// The composer text for a session changed hands (switched away, or sent). Empty clears it.
    Draft {
        session_id: String,
        text: String,
    },
    Rename {
        session_id: String,
        title: String,
    },
    Unarchive {
        session_id: String,
    },
    Archive {
        session_id: String,
    },
    Delete {
        session_id: String,
    },
    Pin {
        session_id: String,
        pinned: bool,
    },
}

pub struct Model {
    pub state: AppState,
    actions: UnboundedSender<Action>,
}

pub struct Changed;
impl EventEmitter<Changed> for Model {}

impl Model {
    pub fn new(actions: UnboundedSender<Action>) -> Self {
        Self {
            state: AppState::new(),
            actions,
        }
    }

    pub fn dispatch(&self, a: Action) {
        // The receiver lives as long as the app; a closed channel means we are shutting down.
        let _ = self.actions.send(a);
    }

    /// Mutates state and redraws.
    pub fn update_state(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut AppState)) {
        f(&mut self.state);
        cx.emit(Changed);
        cx.notify();
    }
}
