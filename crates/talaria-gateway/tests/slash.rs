use std::time::Duration;

use serde_json::json;
use talaria_gateway::{
    slash::{complete, parse, run, Directive},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
    testing::{FakeGateway, ScriptedConnector},
};
use tokio::sync::mpsc::UnboundedReceiver;

const T: Duration = Duration::from_secs(5);

async fn started() -> (Supervisor, UnboundedReceiver<Msg>, FakeGateway) {
    let conn = ScriptedConnector::new();
    let mut gw = conn.push_gateway();
    let (sup, mut rx) = Supervisor::spawn(conn, SupervisorConfig::default());
    gw.serve_handshake(None).await;
    loop {
        let m = tokio::time::timeout(T, rx.recv()).await.unwrap().unwrap();
        if matches!(m, Msg::State(ConnState::Connected { .. })) {
            break;
        }
    }
    (sup, rx, gw)
}

#[tokio::test]
async fn a_command_goes_to_slash_exec_without_its_slash_and_output_comes_back() {
    let (sup, _rx, mut gw) = started().await;
    let p = parse("/Usage --verbose").unwrap();
    let (out, ()) = tokio::join!(run(&sup, "s1", &p), async {
        let (id, params) = gw.expect_call("slash.exec").await;
        assert_eq!(params["session_id"], "s1");
        assert_eq!(params["command"], "usage --verbose");
        gw.reply(&id, json!({ "output": "12 tokens", "warning": "estimate" }));
    });
    let out = out.unwrap();
    assert_eq!(out.directive, Directive::Output("12 tokens".into()));
    assert_eq!(out.warning.as_deref(), Some("estimate"));
}

#[tokio::test]
async fn when_the_worker_fails_dispatch_is_tried_and_its_directive_used() {
    let (sup, _rx, mut gw) = started().await;
    let p = parse("/work fix the leak").unwrap();
    let (out, ()) = tokio::join!(run(&sup, "s1", &p), async {
        let (id, _) = gw.expect_call("slash.exec").await;
        gw.reply_error(&id, 4002, "worker not available");
        let (id, params) = gw.expect_call("command.dispatch").await;
        assert_eq!(params["name"], "work");
        assert_eq!(params["arg"], "fix the leak");
        gw.reply(
            &id,
            json!({ "type": "skill", "name": "work", "message": "SCAFFOLD", "display": "/work fix the leak" }),
        );
    });
    assert_eq!(
        out.unwrap().directive,
        Directive::Send {
            message: "SCAFFOLD".into(),
            display: Some("/work fix the leak".into()),
            notice: None
        }
    );
}

#[tokio::test]
async fn the_workers_error_is_kept_when_dispatch_says_it_is_not_a_command() {
    let (sup, _rx, mut gw) = started().await;
    let p = parse("/nope").unwrap();
    let (out, ()) = tokio::join!(run(&sup, "s1", &p), async {
        let (id, _) = gw.expect_call("slash.exec").await;
        gw.reply_error(&id, 4002, "worker timed out");
        let (id, _) = gw.expect_call("command.dispatch").await;
        gw.reply_error(&id, 4003, "not a quick/plugin/skill command: nope");
    });
    let e = out.unwrap_err().to_string();
    assert!(e.contains("worker timed out"), "{e}");
}

#[tokio::test]
async fn completion_returns_rows_and_the_replace_column() {
    let (sup, _rx, mut gw) = started().await;
    let (out, ()) = tokio::join!(complete(&sup, Some("s1"), "/mo"), async {
        let (id, params) = gw.expect_call("complete.slash").await;
        assert_eq!(params["text"], "/mo");
        assert_eq!(params["session_id"], "s1");
        gw.reply(
            &id,
            json!({ "items": [
                { "text": "/model", "display": "", "meta": "Switch model", "kind": "command" },
                { "text": "/monitor", "display": "/monitor", "meta": "" }
            ], "replace_from": 0 }),
        );
    });
    let c = out.unwrap();
    assert_eq!(c.replace_from, 0);
    assert_eq!(c.items.len(), 2);
    assert_eq!(
        c.items[0].display, "/model",
        "a blank display falls back to the text"
    );
    assert_eq!(c.items[0].meta, "Switch model");
}
