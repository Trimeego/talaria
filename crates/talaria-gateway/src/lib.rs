//! The only crate that talks to Hermes: attach, WebSocket transport, JSON-RPC client, reconnect and replay.

pub mod artifacts;
pub mod attach;
pub mod connection;
pub mod connector;
pub mod cursor;
pub mod error;
pub mod hermes_cli;
pub mod mutate;
pub mod plugin;
pub mod prompt;
pub mod rest;
pub mod rpc;
pub mod slash;
pub mod ssh;
pub mod supervisor;
pub mod transport;

#[cfg(any(test, feature = "testing"))]
pub mod testing;
