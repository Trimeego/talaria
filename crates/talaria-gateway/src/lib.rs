//! The only crate that talks to Hermes: attach, WebSocket transport, JSON-RPC client, reconnect and replay.

pub mod attach;
pub mod connection;
pub mod error;
pub mod rpc;
pub mod transport;

#[cfg(any(test, feature = "testing"))]
pub mod testing;
