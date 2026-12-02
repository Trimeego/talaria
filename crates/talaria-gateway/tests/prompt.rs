use std::time::Duration;

use serde_json::json;
use talaria_gateway::{
    prompt::{
        respond_approval, respond_clarify, settled_prompt_id, submit, submit_until_settled,
        PendingPrompt, PromptIntent, PromptKind, PromptRef, SubmitOutcome,
    },
    rpc::EventFrame,
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
    testing::{admission, replay, snapshot, FakeGateway, ScriptedConnector},
};
use tokio::sync::mpsc::UnboundedReceiver;

const T: Duration = Duration::from_secs(5);

fn cfg() -> SupervisorConfig {
    SupervisorConfig {
        backoff_initial: Duration::from_millis(5),
        backoff_max: Duration::from_millis(20),
        step_timeout: Duration::from_secs(2),
        profile: None,
    }
}

async fn connected(rx: &mut UnboundedReceiver<Msg>) {
    loop {
        let m = tokio::time::timeout(T, rx.recv()).await.unwrap().unwrap();
        if matches!(m, Msg::State(ConnState::Connected { .. })) {
            return;
        }
    }
}

async fn started() -> (
    Supervisor,
    UnboundedReceiver<Msg>,
    ScriptedConnector,
    FakeGateway,
) {
    let conn = ScriptedConnector::new();
    let mut gw = conn.push_gateway();
    let (sup, mut rx) = Supervisor::spawn(conn.clone(), cfg());
    gw.serve_handshake(None).await;
    connected(&mut rx).await;
    (sup, rx, conn, gw)
}

#[tokio::test]
async fn submit_sends_one_stable_input_id() {
    let (sup, _rx, _conn, mut gw) = started().await;
    let intent = PromptIntent::new("s1", "hello");
    let (outcome, ()) = tokio::join!(submit(&sup, &intent), async {
        let (id, params) = gw.expect_call("prompt.submit").await;
        assert_eq!(params["session_id"], "s1");
        assert_eq!(params["text"], "hello");
        assert_eq!(params["input_id"], intent.input_id.as_str());
        assert!(
            params.get("queued").is_none(),
            "unset flags are omitted: {params}"
        );
        gw.reply(&id, admission("s1", "adm-1", "started"));
    });
    match outcome {
        SubmitOutcome::Admitted(s) => assert_eq!(s.admission_id, "adm-1"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_lost_ack_is_retried_with_the_same_input_id_and_one_turn_results() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    // Track s1 so the supervisor re-attaches it after the drop.
    let (opened, ()) = tokio::join!(sup.open_session("s1"), async {
        let (id, _) = gw1.expect_call("session.resume").await;
        gw1.reply(&id, snapshot("s1", 5, "e1", true));
    });
    opened.unwrap();

    let intent = PromptIntent::new("s1", "do the thing");
    let mut gw2 = conn.push_gateway();

    // The gateway admits the turn but the connection dies before the ACK arrives.
    let first = tokio::spawn({
        let intent = intent.clone();
        async move { (submit(&sup, &intent).await, sup) }
    });
    let (_id, p1) = gw1.expect_call("prompt.submit").await;
    drop(gw1);
    let (outcome, sup) = first.await.unwrap();
    assert!(
        matches!(outcome, SubmitOutcome::Uncertain(_)),
        "{outcome:?}"
    );

    // Reconnect: handshake, re-attach, replay; then the same intent is resent.
    let retry = tokio::spawn({
        let intent = intent.clone();
        async move { submit_until_settled(&sup, &intent, T).await }
    });
    gw2.serve_handshake(None).await;
    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.reply(&id, snapshot("s1", 6, "e1", false));
    let (id, _) = gw2.expect_call("session.events.since").await;
    gw2.reply(&id, replay(vec![], 6, "e1", false, false));
    let (id, p2) = gw2.expect_call("prompt.submit").await;
    assert_eq!(
        p1["input_id"], p2["input_id"],
        "a retry must reuse the input id"
    );
    assert_eq!(p1["text"], p2["text"]);
    // The gateway already holds this admission and answers with it rather than creating another.
    gw2.reply(&id, admission("s1", "adm-1", "started"));
    match retry.await.unwrap() {
        SubmitOutcome::Admitted(s) => assert_eq!(s.admission_id, "adm-1"),
        other => panic!("{other:?}"),
    }
    drop(rx.try_recv());
}

#[tokio::test]
async fn a_gateway_refusal_is_definite_and_not_retried() {
    let (sup, _rx, _conn, mut gw) = started().await;
    let intent = PromptIntent::new("s1", "x");
    let (outcome, ()) = tokio::join!(submit_until_settled(&sup, &intent, T), async {
        let (id, _) = gw.expect_call("prompt.submit").await;
        gw.send(json!({"jsonrpc":"2.0","id":id,"error":{"code":4001,"message":"busy","data":{"reason":"runtime_draining"}}}));
    });
    match outcome {
        SubmitOutcome::Refused(e) => assert_eq!(e.reason(), Some("runtime_draining")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_voice_stop_is_not_a_turn() {
    let (sup, _rx, _conn, mut gw) = started().await;
    let intent = PromptIntent::new("s1", "stop");
    let (outcome, ()) = tokio::join!(submit(&sup, &intent), async {
        let (id, _) = gw.expect_call("prompt.submit").await;
        gw.reply(&id, json!({ "voice_stopped": true }));
    });
    assert!(
        matches!(outcome, SubmitOutcome::VoiceStopped),
        "{outcome:?}"
    );
}

#[tokio::test]
async fn submitting_while_disconnected_is_uncertain_and_sends_nothing() {
    let conn = ScriptedConnector::new();
    let (sup, _rx) = Supervisor::spawn(conn, cfg());
    let outcome = submit(&sup, &PromptIntent::new("s1", "x")).await;
    assert!(matches!(outcome, SubmitOutcome::Uncertain(_)));
}

fn prompt_event(kind: &str, payload: serde_json::Value, generation: Option<i64>) -> EventFrame {
    EventFrame {
        kind: kind.into(),
        payload,
        session_id: Some("s1".into()),
        seq: Some(3),
        replay_epoch: None,
        authority_epoch: None,
        execution_generation: generation,
        admission_id: None,
    }
}

#[test]
fn approval_event_becomes_a_pending_prompt_with_its_generation() {
    let e = prompt_event(
        "approval.request",
        json!({ "prompt_id": "p-9", "command": "rm -rf build", "description": "delete", "choices": ["once", "deny"] }),
        Some(4),
    );
    let p = PendingPrompt::from_event(&e).unwrap();
    assert_eq!(p.kind, PromptKind::Approval);
    assert_eq!(
        p.prompt,
        PromptRef {
            session_id: "s1".into(),
            prompt_id: "p-9".into(),
            execution_generation: 4
        }
    );
    assert_eq!(p.command.as_deref(), Some("rm -rf build"));
    assert_eq!(p.choices, ["once", "deny"]);
}

#[test]
fn a_payload_generation_outranks_the_envelope_one() {
    let e = prompt_event(
        "clarify.request",
        json!({ "prompt_id": "p", "execution_generation": 7, "question": "which?" }),
        Some(4),
    );
    let p = PendingPrompt::from_event(&e).unwrap();
    assert_eq!(p.prompt.execution_generation, 7);
    assert_eq!(p.kind, PromptKind::Clarify);
    assert_eq!(p.question.as_deref(), Some("which?"));
}

#[test]
fn a_prompt_without_a_generation_is_not_answerable() {
    let e = prompt_event("approval.request", json!({ "prompt_id": "p" }), None);
    assert!(
        PendingPrompt::from_event(&e).is_none(),
        "never guess a generation"
    );
}

#[test]
fn settled_events_name_the_prompt_to_drop() {
    let e = prompt_event("approval.settled", json!({ "prompt_id": "p-9" }), Some(4));
    assert_eq!(settled_prompt_id(&e), Some("p-9"));
    assert_eq!(
        settled_prompt_id(&prompt_event("message.delta", json!({}), None)),
        None
    );
}

#[tokio::test]
async fn answers_name_the_exact_prompt_and_generation() {
    let (sup, _rx, _conn, mut gw) = started().await;
    let prompt = PromptRef {
        session_id: "s1".into(),
        prompt_id: "p-9".into(),
        execution_generation: 4,
    };
    let (res, ()) = tokio::join!(respond_approval(&sup, &prompt, "once"), async {
        let (id, params) = gw.expect_call("approval.respond").await;
        assert_eq!(
            (
                params["session_id"].as_str(),
                params["prompt_id"].as_str(),
                params["execution_generation"].as_i64(),
                params["choice"].as_str()
            ),
            (Some("s1"), Some("p-9"), Some(4), Some("once"))
        );
        gw.reply(&id, json!({ "status": "resolved", "prompt_id": "p-9" }));
    });
    assert_eq!(res.unwrap().prompt_id, "p-9");

    let (res, ()) = tokio::join!(respond_clarify(&sup, &prompt, "blue"), async {
        let (id, params) = gw.expect_call("clarify.respond").await;
        assert_eq!(
            (
                params["prompt_id"].as_str(),
                params["execution_generation"].as_i64(),
                params["answer"].as_str()
            ),
            (Some("p-9"), Some(4), Some("blue"))
        );
        gw.reply(
            &id,
            json!({ "status": "already_resolved", "prompt_id": "p-9" }),
        );
    });
    assert!(res.is_ok());
}
