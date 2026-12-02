use std::time::Duration;

use serde_json::{json, Value};
use talaria_gateway::{
    plugin::{call, PluginCallError},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
    testing::{FakeGateway, ScriptedConnector},
};
use tokio::sync::mpsc::UnboundedReceiver;

const T: Duration = Duration::from_secs(5);

/// The real v0.23.5 capability list, without the ones named.
fn caps_without(drop: &[&str]) -> Vec<String> {
    let frames: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/handshake.v0.23.5.json")).unwrap();
    let all = frames
        .iter()
        .find_map(|f| f["frame"]["result"]["capabilities"].as_array().cloned())
        .expect("runtime.describe capabilities");
    all.iter()
        .filter_map(Value::as_str)
        .filter(|c| !drop.contains(c))
        .map(str::to_owned)
        .collect()
}

async fn started(caps: Option<Vec<String>>) -> (Supervisor, UnboundedReceiver<Msg>, FakeGateway) {
    let conn = ScriptedConnector::new();
    let mut gw = conn.push_gateway();
    let (sup, mut rx) = Supervisor::spawn(conn, SupervisorConfig::default());
    let refs: Option<Vec<&str>> = caps
        .as_ref()
        .map(|c| c.iter().map(String::as_str).collect());
    gw.serve_handshake(refs.as_deref()).await;
    loop {
        let m = tokio::time::timeout(T, rx.recv()).await.unwrap().unwrap();
        if matches!(m, Msg::State(ConnState::Connected { .. })) {
            break;
        }
    }
    (sup, rx, gw)
}

#[tokio::test]
async fn plugin_methods_are_called_only_when_the_gateway_offers_them() {
    let (sup, _rx, mut gw) = started(None).await;
    assert!(sup.has_capability("plugin-rpc-v1"));
    let (out, ()) = tokio::join!(
        call(&sup, "plugin.weather.today", json!({ "city": "Oslo" })),
        async {
            let (id, p) = gw.expect_call("plugin.weather.today").await;
            assert_eq!(p["city"], "Oslo");
            gw.reply(&id, json!({ "forecast": "rain" }));
        }
    );
    assert_eq!(out.unwrap()["forecast"], "rain");
    let (out, ()) = tokio::join!(call(&sup, "plugin.gone.x", json!({})), async {
        let (id, _) = gw.expect_call("plugin.gone.x").await;
        gw.reply_error(&id, -32601, "Method not found");
    });
    assert_eq!(out, Err(PluginCallError::NotLoaded));
    assert_eq!(
        call(&sup, "session.delete", json!({})).await,
        Err(PluginCallError::NotAPluginMethod),
        "only plugin. methods go through here"
    );

    let (sup, _rx, _gw) = started(Some(caps_without(&["plugin-rpc-v1"]))).await;
    assert_eq!(
        call(&sup, "plugin.weather.today", json!({})).await,
        Err(PluginCallError::Unsupported)
    );
}
