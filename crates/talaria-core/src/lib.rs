//! App state for Talaria, with no gpui dependency. Reducers turn gateway messages and user actions into
//! state changes and effects; the UI only reads state and dispatches actions.

pub mod app;
pub mod editor;
pub mod highlight;
pub mod markdown;
pub mod session;
pub mod store;
pub mod transcript;
