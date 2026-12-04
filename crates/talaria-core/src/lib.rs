//! App state for Talaria, with no gpui dependency. Reducers turn gateway messages and user actions into
//! state changes and effects; the UI only reads state and dispatches actions.

pub mod app;
pub mod artifact_page;
pub mod artifacts;
pub mod attention;
pub mod buddy;
pub mod claude_skill;
pub mod code_editors;
pub mod cron_tasks;
pub mod custom_endpoints;
pub use talaria_gateway::attach::is_plain_profile_name;
pub mod changelog;
pub mod editor;
pub mod guide;
pub mod hermes_install;
pub mod highlight;
pub mod job_cards;
pub mod machines;
pub mod manage;
pub mod markdown;
pub mod mcp_catalog;
pub mod model_icons;
pub mod models;
pub mod onboarding;
pub mod palette;
pub mod panes;
pub mod project_tools;
pub mod projects;
pub mod session;
pub mod store;
pub mod terminals;
pub mod text_select;
pub mod transcript;
pub mod usage;
pub mod window_place;
pub mod worktree;
