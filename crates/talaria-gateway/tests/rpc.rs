use std::time::Duration;

use serde_json::json;
use talaria_gateway::{
    connection::establish,
    error::{code, GatewayError},
    rpc::{AnswerError, Incoming, Rpc},
    testing::connect,
};

const T: Duration = Duration::from_secs(5);

async fn next(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Incoming>) -> Incoming {
    tokio::time::timeout(T, rx.recv())
        .await
        .expect("timed out")
        .expect("closed")
}

#[tokio::test]
async fn out_of_order_replies_reach_the_right_caller() {
    let (client, mut gw) = connect();
    let (rpc, _rx) = Rpc::start(client);
    let a = tokio::spawn({
        let r = rpc.clone();
        async move { r.call_raw("a", json!({}), T).await }
    });
    let (id_a, _) = gw.expect_call("a").await;
    let b = tokio::spawn({
        let r = rpc.clone();
        async move { r.call_raw("b", json!({}), T).await }
    });
    let (id_b, _) = gw.expect_call("b").await;
    gw.reply(&id_b, json!("for-b"));
    gw.reply(&id_a, json!("for-a"));
    assert_eq!(a.await.unwrap().unwrap(), json!("for-a"));
    assert_eq!(b.await.unwrap().unwrap(), json!("for-b"));
}

#[tokio::test]
async fn rpc_errors_carry_code_and_reason() {
    let (client, mut gw) = connect();
    let (rpc, _rx) = Rpc::start(client);
    let call = tokio::spawn({
        let r = rpc.clone();
        async move { r.call_raw("m", json!({}), T).await }
    });
    let (id, _) = gw.expect_call("m").await;
    gw.send(json!({"jsonrpc":"2.0","id":id,"error":{"code":4001,"message":"nope","data":{"reason":"stale_generation"}}}));
    match call.await.unwrap() {
        Err(GatewayError::Rpc(e)) => {
            assert_eq!(e.code, code::INVALID_PARAMS);
            assert_eq!(e.reason(), Some("stale_generation"));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test(start_paused = true)]
async fn timed_out_call_ignores_the_late_reply() {
    let (client, mut gw) = connect();
    let (rpc, mut rx) = Rpc::start(client);
    let r = rpc.clone();
    let call =
        tokio::spawn(async move { r.call_raw("slow", json!({}), Duration::from_secs(1)).await });
    let (id, _) = gw.expect_call("slow").await;
    assert!(matches!(call.await.unwrap(), Err(GatewayError::Timeout(_))));
    gw.reply(&id, json!("late"));
    gw.event("ping", None, None, json!({}));
    // The late reply is dropped silently; the connection stays healthy.
    assert!(matches!(next(&mut rx).await, Incoming::Event(e) if e.kind == "ping"));
}

#[tokio::test]
async fn server_request_is_answered_exactly_once() {
    let (client, mut gw) = connect();
    let (rpc, mut rx) = Rpc::start(client);
    rpc.set_declines_not_shown(false);
    gw.server_request("srq-1", "clarify", json!({"session_id":"s"}));
    let Incoming::ServerRequest(req) = next(&mut rx).await else {
        panic!()
    };
    assert_eq!(
        (req.id.as_str(), req.method.as_str(), req.replayed),
        ("srq-1", "clarify", false)
    );
    req.respond(json!({"answer":"x"})).unwrap();

    let frame = gw.recv().await;
    assert_eq!(frame["id"], "srq-1");
    assert_eq!(frame["result"], json!({"answer":"x"}));

    // The gateway re-sends the same id (a stale redelivery): it is never handed out again.
    gw.server_request("srq-1", "clarify", json!({"session_id":"s"}));
    gw.event("marker", None, None, json!({}));
    assert!(matches!(next(&mut rx).await, Incoming::Event(e) if e.kind == "marker"));
}

#[tokio::test]
async fn request_cancel_withdraws_the_request_and_blocks_a_late_answer() {
    let (client, mut gw) = connect();
    let (_rpc, mut rx) = Rpc::start(client);
    gw.server_request("srq-2", "approval", json!({}));
    let Incoming::ServerRequest(req) = next(&mut rx).await else {
        panic!()
    };
    gw.event(
        "request.cancel",
        None,
        None,
        json!({"id":"srq-2","method":"approval","reason":"timeout"}),
    );
    // The UI sees the cancel as an event so it can drop the card.
    assert!(matches!(next(&mut rx).await, Incoming::Event(e) if e.kind == "request.cancel"));
    assert_eq!(
        req.respond(json!({"choice":"once"})),
        Err(AnswerError::Cancelled)
    );
    gw.event("marker", None, None, json!({}));
    // Nothing was sent for the cancelled request: the next client frame we can observe is a new call.
    let r = _rpc.clone();
    tokio::spawn(async move {
        let _ = r.call_raw("after", json!({}), T).await;
    });
    let f = gw.recv().await;
    assert_eq!(
        f["method"], "after",
        "cancelled request must not produce a frame: {f}"
    );
}

#[tokio::test]
async fn dropping_an_unanswered_request_replies_with_an_error_once() {
    let (client, mut gw) = connect();
    let (_rpc, mut rx) = Rpc::start(client);
    gw.server_request("srq-3", "sudo", json!({}));
    let Incoming::ServerRequest(req) = next(&mut rx).await else {
        panic!()
    };
    drop(req);
    let f = gw.recv().await;
    assert_eq!(f["id"], "srq-3");
    assert_eq!(f["error"]["code"], code::INTERNAL);
}

#[tokio::test]
async fn request_with_no_listener_gets_method_not_found() {
    let (client, mut gw) = connect();
    let (_rpc, rx) = Rpc::start(client);
    drop(rx);
    gw.server_request("srq-4", "tour", json!({}));
    let f = gw.recv().await;
    assert_eq!(f["id"], "srq-4");
    assert_eq!(f["error"]["code"], code::METHOD_NOT_FOUND);
}

#[tokio::test]
async fn open_requests_are_redelivered_before_the_call_result() {
    let (client, mut gw) = connect();
    let (rpc, mut rx) = Rpc::start(client);
    let r = rpc.clone();
    let call = tokio::spawn(async move { r.call_raw("session.resume", json!({}), T).await });
    let (id, _) = gw.expect_call("session.resume").await;
    gw.reply(
        &id,
        json!({"open_requests":[{"id":"srq-9","method":"clarify","params":{"session_id":"s"}}]}),
    );
    let result = call.await.unwrap().unwrap();
    assert!(result["open_requests"].is_array());
    // Already queued by the time the caller has its result.
    let Incoming::ServerRequest(req) = next(&mut rx).await else {
        panic!()
    };
    assert_eq!(req.id, "srq-9");
    assert!(req.replayed);
    req.respond(json!({})).unwrap();
}

#[tokio::test]
async fn closing_fails_pending_calls_and_ends_the_stream() {
    let (client, mut gw) = connect();
    let (rpc, mut rx) = Rpc::start(client);
    let r = rpc.clone();
    let call = tokio::spawn(async move { r.call_raw("m", json!({}), T).await });
    gw.expect_call("m").await;
    drop(gw);
    assert!(matches!(call.await.unwrap(), Err(GatewayError::Closed)));
    assert!(matches!(next(&mut rx).await, Incoming::Closed));
    assert!(matches!(
        rpc.call_raw("again", json!({}), T).await,
        Err(GatewayError::Closed)
    ));
}

#[tokio::test]
async fn handshake_announces_server_requests_and_keeps_early_events_in_order() {
    let (client, mut gw) = connect();
    gw.event("session.info", Some("s1"), Some(1), json!({}));
    let h = tokio::spawn(async move { establish(client, T).await });
    gw.serve_handshake(None).await;
    gw.event("session.info", Some("s1"), Some(2), json!({}));
    let mut conn = h.await.unwrap().unwrap();
    assert!(conn.has_capability("event-replay-v1"));
    assert!(conn.client_capabilities.declines_not_shown);
    let seqs: Vec<_> = [conn.next().await, conn.next().await]
        .into_iter()
        .map(|i| match i {
            Some(Incoming::Event(e)) => e.seq.unwrap(),
            o => panic!("{o:?}"),
        })
        .collect();
    assert_eq!(seqs, [1, 2]);
}

#[tokio::test]
async fn handshake_refuses_a_gateway_missing_required_capabilities() {
    let (client, mut gw) = connect();
    let h = tokio::spawn(async move { establish(client, T).await });
    gw.serve_handshake(Some(&["event-replay-v1"])).await;
    match h.await.unwrap() {
        Err(GatewayError::MissingCapabilities { missing }) => {
            assert_eq!(missing, ["durable-admission-v1"])
        }
        Err(e) => panic!("{e}"),
        Ok(_) => panic!("handshake should have failed"),
    }
}

#[tokio::test]
async fn handshake_fails_cleanly_if_the_socket_dies_before_ready() {
    let (client, gw) = connect();
    drop(gw);
    assert!(matches!(
        establish(client, T).await,
        Err(GatewayError::Handshake(_))
    ));
}

#[tokio::test]
async fn generated_null_defaults_are_not_sent() {
    // The real gateway refuses `max_turns: null` on session.create as an unreadable cap, so a field
    // the caller never set must be absent from the request, not null.
    use talaria_protocol::{methods::SessionCreate, types::CanonicalCreateParams};
    let (client, mut gw) = connect();
    let (rpc, _rx) = Rpc::start(client);
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let call = tokio::spawn({
        let r = rpc.clone();
        async move { r.call::<SessionCreate>(&params).await }
    });
    let (id, sent) = gw.expect_call("session.create").await;
    assert!(
        sent.as_object().unwrap().values().all(|v| !v.is_null()),
        "null in {sent}"
    );
    assert!(sent.get("max_turns").is_none(), "{sent}");
    gw.reply_error(&id, 4001, "stop here");
    let _ = call.await;
}

#[tokio::test]
async fn a_profile_connection_stamps_its_profile_on_calls_that_take_one() {
    use talaria_protocol::{
        methods::{ClientCapabilities, SessionList},
        types::CanonicalListParams,
    };
    let (client, mut gw) = connect();
    let (rpc, _rx) = Rpc::start_for(client, Some("work".into()));
    let list: CanonicalListParams = serde_json::from_value(json!({})).unwrap();
    let call = tokio::spawn({
        let r = rpc.clone();
        async move { r.call::<SessionList>(&list).await }
    });
    let (id, sent) = gw.expect_call("session.list").await;
    assert_eq!(sent["profile"], "work", "{sent}");
    gw.reply_error(&id, 4001, "stop");
    let _ = call.await;

    // Another profile named by the caller is left alone, so the gateway refuses it.
    let other: CanonicalListParams = serde_json::from_value(json!({"profile": "home"})).unwrap();
    let call = tokio::spawn({
        let r = rpc.clone();
        async move { r.call::<SessionList>(&other).await }
    });
    let (id, sent) = gw.expect_call("session.list").await;
    assert_eq!(sent["profile"], "home");
    gw.reply_error(&id, 4001, "profile_mismatch");
    let _ = call.await;

    // A method with no profile field gets none (the gateway rejects unknown fields).
    let caps = serde_json::from_value(json!({})).unwrap();
    let call = tokio::spawn({
        let r = rpc.clone();
        async move { r.call::<ClientCapabilities>(&caps).await }
    });
    let (id, sent) = gw.expect_call("client.capabilities").await;
    assert!(sent.get("profile").is_none(), "{sent}");
    gw.reply_error(&id, 4001, "stop");
    let _ = call.await;
}
