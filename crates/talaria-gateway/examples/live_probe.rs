//! Read-only probe of a real local Hermes gateway: connect, list sessions, resume the newest one.
//! Prints counts only (never titles, message text or the ticket). Run: `cargo run -p talaria-gateway --example live_probe`.

use std::time::Duration;

use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{methods::SessionList, types::CanonicalListParams};

#[tokio::main]
async fn main() {
    let connector = WsConnector {
        attacher: LocalAttacher::default(),
    };
    let (sup, mut rx) = Supervisor::spawn(connector, SupervisorConfig::default());

    let runtime = loop {
        match tokio::time::timeout(Duration::from_secs(40), rx.recv()).await {
            Ok(Some(Msg::State(ConnState::Connected { runtime }))) => break runtime,
            Ok(Some(Msg::State(ConnState::Failed { message, .. }))) => {
                panic!("attach failed: {message}")
            }
            Ok(Some(_)) => {}
            _ => panic!("timed out waiting for the gateway"),
        }
    };
    println!(
        "connected; authority_epoch={} capabilities={}",
        runtime.authority_epoch,
        runtime.capabilities.len()
    );

    let params: CanonicalListParams =
        serde_json::from_value(serde_json::json!({ "limit": 5 })).unwrap();
    let list = sup
        .call::<SessionList>(&params)
        .await
        .expect("session.list");
    println!(
        "session.list: {} sessions, scope={}",
        list.sessions.len(),
        list.scope
    );

    if let Some(first) = list.sessions.first() {
        let id = serde_json::to_value(first).unwrap()["session_id"]
            .as_str()
            .unwrap()
            .to_owned();
        match sup.open_session(&id).await {
            Ok(snap) => println!(
                "session.resume: {} messages, running={}, last_sequence={}, prompts={}, open_requests={}",
                snap.messages.len(),
                snap.running,
                snap.last_sequence,
                snap.prompts.len(),
                snap.open_requests.as_ref().map_or(0, Vec::len)
            ),
            Err(e) => println!("session.resume failed: {e}"),
        }
    }
    sup.shutdown();
}
