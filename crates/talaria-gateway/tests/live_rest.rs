//! The dashboard REST API (ADR 0014) against a real gateway in a throwaway HERMES_HOME: tickets from
//! `hermes gateway tickets --serve`, then status and the scheduled tasks.
//!
//! Ignored by default. Run: `TALARIA_TEST_HERMES_HOME=<tmp> cargo test -p talaria-gateway --test
//! live_rest -- --ignored --nocapture` (the home prepared with `hermes pm repair` once). It never
//! touches `~/.hermes`.

use std::{path::PathBuf, sync::Arc, time::Duration};

use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    rest::{Rest, RestError, Tickets},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};

fn home() -> PathBuf {
    std::env::var_os("TALARIA_TEST_HERMES_HOME")
        .map(PathBuf::from)
        .expect("set TALARIA_TEST_HERMES_HOME to a temp dir prepared with `hermes pm repair`")
}

#[tokio::test]
#[ignore = "needs hermes and a prepared temp HERMES_HOME"]
async fn status_and_tasks_over_rest() {
    let home = home();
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
    tokio::time::timeout(Duration::from_secs(90), async {
        while let Some(m) = msgs.recv().await {
            if let Msg::State(ConnState::Connected { .. }) = m {
                break;
            }
        }
    })
    .await
    .expect("connected");
    let url = sup.gateway_url().expect("a gateway URL while connected");
    let rest = Rest::new(&url, "default", Arc::new(Tickets::local(None).unwrap())).unwrap();

    let status = rest.get("/api/status").await.unwrap();
    assert!(status["version"].as_str().is_some_and(|v| !v.is_empty()));
    let jobs = rest.get("/api/cron/jobs").await.unwrap();
    assert!(jobs.is_array(), "{jobs}");
    // A model's name may carry brackets (the long-context ones do), as the Edit panel sends it.
    let made = rest
        .send(
            "POST",
            "/api/cron/jobs",
            Some(
                &serde_json::json!({ "name": "brackets", "prompt": "x", "schedule": "0 9 1 1 *" }),
            ),
        )
        .await
        .unwrap();
    let path = format!("/api/cron/jobs/{}", made["id"].as_str().expect("a job id"));
    let pick = serde_json::json!({ "updates": { "model": "claude-opus-5-5[1m]", "provider": "anthropic" } });
    let changed = rest.send("PUT", &path, Some(&pick)).await;
    let listed = rest.get("/api/cron/jobs").await.unwrap();
    rest.send("DELETE", &path, None).await.unwrap();
    assert!(changed.is_ok(), "{changed:?}");
    assert!(listed.to_string().contains("claude-opus-5-5[1m]"));
    // A path outside the API is refused before anything is sent.
    assert!(matches!(
        rest.get("/openapi.json").await,
        Err(RestError::Transport(_))
    ));
    // Every route Talaria uses is offered by this Hermes.
    let openapi = rest.route_list().await.unwrap();
    let missing = talaria_gateway::rest::missing_routes(&openapi);
    assert!(missing.is_empty(), "this Hermes lacks {missing:?}");

    // Sign-ins: the account catalog names each provider's flow.
    let oauth = rest.get("/api/providers/oauth").await.unwrap();
    assert!(
        oauth["providers"]
            .as_array()
            .is_some_and(|p| p.iter().any(|x| x["flow"] == "device_code")),
        "{oauth}"
    );
    let gone = rest
        .get("/api/providers/oauth/nous/poll/no-such-session")
        .await;
    assert!(matches!(gone, Err(RestError::Status(404, _))), "{gone:?}");

    // Custom endpoints: check an address nothing answers on, add one (its key never comes back), remove it.
    let check = rest
        .send("POST", "/api/providers/custom-endpoints/validate",
              Some(&serde_json::json!({ "name": "check", "base_url": "http://127.0.0.1:9/v1", "model": "" })))
        .await
        .unwrap();
    assert_eq!(check["ok"], false, "{check}");
    let before = rest.get("/api/providers/custom-endpoints").await.unwrap();
    let was_current = before["current"].clone();
    let saved = rest
        .send(
            "POST",
            "/api/providers/custom-endpoints",
            Some(
                &serde_json::json!({ "name": "Talaria test", "base_url": "http://127.0.0.1:9/v1",
                                        "model": "test-model", "api_key": "sk-test-not-real" }),
            ),
        )
        .await
        .unwrap();
    let id = saved["id"].as_str().unwrap().to_owned();
    let listed = rest.get("/api/providers/custom-endpoints").await.unwrap();
    let mine = listed["endpoints"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == id.as_str())
        .cloned()
        .unwrap();
    assert_eq!(mine["has_api_key"], true);
    assert!(
        !mine.to_string().contains("sk-test-not-real"),
        "the key never comes back"
    );
    rest.send(
        "DELETE",
        &format!("/api/providers/custom-endpoints/{id}"),
        None,
    )
    .await
    .unwrap();
    let after = rest.get("/api/providers/custom-endpoints").await.unwrap();
    assert!(!after["endpoints"]
        .as_array()
        .unwrap()
        .iter()
        .any(|e| e["id"] == id.as_str()));
    assert_eq!(
        after["current"], was_current,
        "removing an unused endpoint leaves the default alone"
    );

    // The MCP catalog and full-text search answer.
    let catalog = rest.get("/api/mcp/catalog").await.unwrap();
    assert!(
        catalog["entries"].as_array().is_some_and(|e| !e.is_empty()),
        "{catalog}"
    );
    let found = rest
        .get(&format!(
            "/api/sessions/search?q={}&limit=5&exclude_sources=cron",
            talaria_gateway::rest::query_value("a b&c")
        ))
        .await
        .unwrap();
    assert!(found["results"].is_array(), "{found}");

    // Usage over a period, and one session's counters over the gateway.
    let usage = rest.get("/api/analytics/usage?days=7").await.unwrap();
    assert!(
        usage["totals"].is_object() && usage["daily"].is_array(),
        "{usage}"
    );
    let models = rest.get("/api/analytics/models?days=7").await.unwrap();
    assert!(models["models"].is_array(), "{models}");
    // A session's stored counters and cost.
    let found = rest
        .get("/api/sessions/search?q=hello&limit=1")
        .await
        .unwrap();
    if let Some(id) = found["results"][0]["session_id"].as_str() {
        let d = rest.get(&format!("/api/sessions/{id}")).await.unwrap();
        assert!(
            d.get("input_tokens").is_some() && d.get("estimated_cost_usd").is_some(),
            "keys"
        );
    }

    println!(
        "REST ok: Hermes {}, {} tasks",
        status["version"],
        jobs.as_array().unwrap().len()
    );
    sup.shutdown();
}

/// The same over an SSH remote, with scripts/fake_ssh.py standing in for ssh: tickets come from
/// the remote's `hermes gateway tickets --serve` over ssh, requests go through the forwarded port.
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn rest_through_an_ssh_remote() {
    use talaria_gateway::ssh::{SshAttacher, SshHost};
    let home = home();
    assert!(
        !home.starts_with(std::env::var("HOME").unwrap() + "/.hermes"),
        "refusing to use the real Hermes home"
    );
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let control = std::env::temp_dir().join(format!("trs-{}", std::process::id()));
    let mut attacher = SshAttacher::new(
        SshHost {
            name: "Lab box".into(),
            alias: "lab".into(),
            hermes: None,
            hermes_home: Some(home.to_string_lossy().into_owned()),
            auto_connect: false,
        },
        control.clone(),
    );
    attacher.ssh = root.join("scripts/fake_ssh.py");
    attacher.timeout = Duration::from_secs(60);
    let (program, args) = attacher.tickets_command();
    let disconnect = attacher.clone();
    let (sup, mut msgs) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    tokio::time::timeout(Duration::from_secs(90), async {
        while let Some(m) = msgs.recv().await {
            match m {
                Msg::State(ConnState::Connected { .. }) => break,
                Msg::State(ConnState::Failed { message, .. }) => {
                    panic!("connect failed: {message}")
                }
                Msg::State(s) => println!("state: {s:?}"),
                _ => {}
            }
        }
    })
    .await
    .expect("connected");
    let url = sup.gateway_url().unwrap();
    let rest = Rest::new(&url, "default", Arc::new(Tickets::command(program, args))).unwrap();
    let status = rest.get("/api/status").await.unwrap();
    assert!(status["version"].as_str().is_some());
    assert!(rest.get("/api/cron/jobs").await.unwrap().is_array());
    println!("REST over ssh ok");
    sup.shutdown();
    disconnect.disconnect().await;
    let _ = std::fs::remove_dir_all(&control);
}
