//! What Settings → Models and the Claude subscription setup rest on, against a real gateway in a
//! throwaway HERMES_HOME: installing the plugin from Hermes's catalog and setting the default model.
//!
//! Ignored by default (it downloads the plugin). Run: `TALARIA_TEST_HERMES_HOME=<tmp> cargo test -p
//! talaria-gateway --test live_setup -- --ignored --nocapture`. Run it with `CLAUDE_CONFIG_DIR=<empty
//! folder>` so it cannot see a real Claude login. It never touches `~/.hermes`.

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde_json::{json, Value};
use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    rest::{Rest, RestError, Tickets},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};

const PLUGIN: &str = "claude-subscription-directsdk";
const PROVIDER: &str = "claude-subscription-directsdk-experimental";

async fn provider(sup: &Supervisor) -> Option<Value> {
    let v = sup
        .rpc()
        .unwrap()
        .call_raw(
            "model.options",
            json!({ "include_unconfigured": true }),
            Duration::from_secs(60),
        )
        .await
        .unwrap();
    let rows = v["providers"].as_array().unwrap();
    rows.iter().find(|r| r["slug"] == PROVIDER).cloned()
}

#[tokio::test]
#[ignore = "needs hermes, a prepared temp HERMES_HOME and the network"]
async fn the_claude_subscription_plugin_and_the_default_model() {
    let home = PathBuf::from(std::env::var_os("TALARIA_TEST_HERMES_HOME").expect("a temp home"));
    assert!(
        !home.starts_with(std::env::var("HOME").unwrap() + "/.hermes"),
        "refusing to use the real Hermes home"
    );
    // SAFETY: set before any thread reads the environment; the children inherit it.
    unsafe { std::env::set_var("HERMES_HOME", &home) };
    let (sup, mut msgs) = Supervisor::spawn(
        WsConnector {
            attacher: LocalAttacher::default(),
        },
        SupervisorConfig::default(),
    );
    tokio::time::timeout(Duration::from_secs(120), async {
        while let Some(m) = msgs.recv().await {
            if let Msg::State(ConnState::Connected { .. }) = m {
                break;
            }
        }
    })
    .await
    .expect("connected");
    let url = sup.gateway_url().unwrap();
    let rest = Rest::new(&url, "default", Arc::new(Tickets::local(None).unwrap())).unwrap();

    let body = json!({ "identifier": "", "catalog_name": PLUGIN, "enable": true });
    let r = rest
        .send_within(
            "POST",
            "/api/dashboard/agent-plugins/install",
            Some(&body),
            Duration::from_secs(300),
        )
        .await;
    match r {
        Ok(v) => assert_eq!(v["ok"], true, "{v}"),
        // A home used before already has it.
        Err(e) => assert!(e.to_string().contains("already exists"), "{e}"),
    }
    assert!(
        provider(&sup).await.is_some(),
        "the provider is there without a restart"
    );
    let set = json!({ "scope": "main", "provider": PROVIDER, "model": "sonnet" });
    let v = rest
        .send("POST", "/api/model/set", Some(&set))
        .await
        .unwrap();
    assert_eq!(v["ok"], true, "{v}");
    let v = sup
        .rpc()
        .unwrap()
        .call_raw("model.options", json!({}), Duration::from_secs(60))
        .await
        .unwrap();
    assert_eq!(v["provider"], PROVIDER);

    // Talaria's helper; adding it again is a conflict Talaria takes as done.
    let exe = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/talaria");
    assert!(exe.exists(), "build Talaria first: cargo build");
    let _ = rest.send("DELETE", "/api/mcp/servers/talaria", None).await;
    let helper = json!({ "name": "talaria", "command": exe, "args": ["mcp"] });
    for _ in 0..2 {
        match rest.send("POST", "/api/mcp/servers", Some(&helper)).await {
            Ok(_) | Err(RestError::Status(409, _)) => {}
            Err(e) => panic!("{e}"),
        }
    }
    let v = sup
        .rpc()
        .unwrap()
        .call_raw("mcp.servers.list", json!({}), Duration::from_secs(60))
        .await
        .unwrap();
    assert!(v["servers"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["name"] == "talaria"));
    let v = rest
        .send_within(
            "POST",
            "/api/mcp/servers/talaria/test",
            None,
            Duration::from_secs(60),
        )
        .await
        .unwrap();
    println!("helper: {v}");
    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["tools"].as_array().map(Vec::len), Some(4), "{v}");
    // A gateway that was already running connects it by itself, within its minute's housekeeping.
    let mut status = Value::Null;
    for _ in 0..150 {
        tokio::time::sleep(Duration::from_secs(1)).await;
        let v = sup
            .rpc()
            .unwrap()
            .call_raw("mcp.servers.status", json!({}), Duration::from_secs(60))
            .await
            .unwrap();
        status = v["servers"]
            .as_array()
            .and_then(|l| l.iter().find(|s| s["name"] == "talaria").cloned())
            .unwrap_or_default();
        if status["connected"] == true {
            break;
        }
    }
    assert_eq!(status["connected"], true, "{status}");
}
