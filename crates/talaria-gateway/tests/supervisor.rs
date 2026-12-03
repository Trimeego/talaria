use std::time::Duration;

use serde_json::json;
use talaria_gateway::{
    attach::{AttachError, AttachMode},
    error::GatewayError,
    supervisor::{ConnState, Msg, SnapshotReason, Supervisor, SupervisorConfig},
    testing::{replay, replay_event, snapshot, FakeGateway, ScriptedConnector},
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

async fn msg(rx: &mut UnboundedReceiver<Msg>) -> Msg {
    tokio::time::timeout(T, rx.recv())
        .await
        .expect("timed out waiting for a message")
        .expect("supervisor stopped")
}

/// Skips messages until `pick` accepts one.
async fn until<R>(rx: &mut UnboundedReceiver<Msg>, mut pick: impl FnMut(&Msg) -> Option<R>) -> R {
    loop {
        let m = msg(rx).await;
        if let Some(r) = pick(&m) {
            return r;
        }
    }
}

async fn connected(rx: &mut UnboundedReceiver<Msg>) {
    until(rx, |m| {
        matches!(m, Msg::State(ConnState::Connected { .. })).then_some(())
    })
    .await;
}

/// Starts a supervisor on a first gateway that has finished its handshake.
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

/// Opens `s1` at seq 5 / epoch e1 and feeds live events 6 and 7.
async fn open_s1(sup: &Supervisor, rx: &mut UnboundedReceiver<Msg>, gw: &mut FakeGateway) {
    let open = {
        let sup_cmd = sup;
        async move { sup_cmd.open_session("s1").await }
    };
    let (res, ()) = tokio::join!(open, async {
        let (id, params) = gw.expect_call("session.resume").await;
        assert_eq!(params["session_id"], "s1");
        assert!(
            params.get("omit_messages").is_none(),
            "false is omitted: {params}"
        );
        gw.reply(&id, snapshot("s1", 5, "e1", true));
    });
    assert_eq!(res.unwrap().last_sequence, 5);
    gw.event("message.delta", Some("s1"), Some(6), json!({}));
    gw.event("message.delta", Some("s1"), Some(7), json!({}));
    for want in [6, 7] {
        let seq = until(rx, |m| match m {
            Msg::Event {
                frame,
                replayed: false,
            } => frame.seq,
            _ => None,
        })
        .await;
        assert_eq!(seq, want);
    }
}

#[tokio::test]
async fn first_connect_uses_start_and_reports_state() {
    let (_sup, _rx, conn, _gw) = started().await;
    assert_eq!(conn.modes(), [AttachMode::Start]);
}

#[tokio::test]
async fn reconnect_recovers_resumes_and_replays_from_the_cursor() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;

    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;

    let (id, params) = gw2.expect_call("session.resume").await;
    assert_eq!(
        params["omit_messages"], true,
        "a reattach needs no messages"
    );
    gw2.reply(&id, snapshot("s1", 9, "e1", false));
    let (id, params) = gw2.expect_call("session.events.since").await;
    assert_eq!(
        (
            params["last_seen"].as_i64(),
            params["last_sequence"].as_i64()
        ),
        (Some(7), Some(7))
    );
    assert_eq!(params["replay_epoch"], "e1");
    gw2.reply(
        &id,
        replay(
            vec![
                replay_event("message.delta", "s1", 7, "e1", json!({})), // already seen live
                replay_event("message.delta", "s1", 8, "e1", json!({})),
                replay_event("message.complete", "s1", 9, "e1", json!({})),
            ],
            9,
            "e1",
            false,
            false,
        ),
    );

    until(&mut rx, |m| {
        matches!(
            m,
            Msg::Snapshot {
                reason: SnapshotReason::Reattached,
                ..
            }
        )
        .then_some(())
    })
    .await;
    let mut seen = vec![];
    while seen.len() < 2 {
        if let Msg::Event { frame, replayed } = msg(&mut rx).await {
            assert!(replayed);
            seen.push(frame.seq.unwrap());
        }
    }
    assert_eq!(seen, [8, 9], "seq 7 was a duplicate and must not repeat");
    assert_eq!(conn.modes(), [AttachMode::Start, AttachMode::Recover]);
}

#[tokio::test]
async fn a_live_frame_racing_the_replay_is_delivered_once() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;
    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;

    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.reply(&id, snapshot("s1", 8, "e1", false));
    let (id, _) = gw2.expect_call("session.events.since").await;
    // The live frame lands before the replay answer does.
    gw2.event("message.delta", Some("s1"), Some(8), json!({}));
    gw2.reply(
        &id,
        replay(
            vec![replay_event("message.delta", "s1", 8, "e1", json!({}))],
            8,
            "e1",
            false,
            false,
        ),
    );
    gw2.event("message.delta", Some("s1"), Some(9), json!({}));

    let mut seqs = vec![];
    while seqs.len() < 2 {
        if let Msg::Event { frame, .. } = msg(&mut rx).await {
            seqs.push(frame.seq.unwrap());
        }
    }
    assert_eq!(seqs, [8, 9]);
}

#[tokio::test]
async fn truncated_replay_falls_back_to_a_full_snapshot() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;
    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;

    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.reply(&id, snapshot("s1", 40, "e1", false));
    let (id, _) = gw2.expect_call("session.events.since").await;
    gw2.reply(&id, replay(vec![], 40, "e1", true, false));
    let (id, params) = gw2.expect_call("session.resume").await;
    assert!(
        params.get("omit_messages").is_none(),
        "a gap needs the whole transcript: {params}"
    );
    gw2.reply(&id, snapshot("s1", 40, "e1", true));

    let snap = until(&mut rx, |m| match m {
        Msg::Snapshot {
            reason: SnapshotReason::Gap,
            snapshot,
            ..
        } => Some(snapshot.clone()),
        _ => None,
    })
    .await;
    assert_eq!(snap.messages.len(), 1);

    // The cursor now sits at 40: an old frame is a duplicate, the next one is new.
    gw2.event("message.delta", Some("s1"), Some(12), json!({}));
    gw2.event("message.delta", Some("s1"), Some(41), json!({}));
    let seq = until(&mut rx, |m| match m {
        Msg::Event { frame, .. } => frame.seq,
        _ => None,
    })
    .await;
    assert_eq!(seq, 41);
}

#[tokio::test]
async fn a_restarted_gateway_epoch_forces_a_resync() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;
    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;
    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.reply(&id, snapshot("s1", 3, "e2", false));
    let (id, _) = gw2.expect_call("session.events.since").await;
    // Numbering restarted under a new epoch: our cursor (7) means nothing.
    gw2.reply(&id, replay(vec![], 3, "e2", false, false));
    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.reply(&id, snapshot("s1", 3, "e2", true));
    until(&mut rx, |m| {
        matches!(
            m,
            Msg::Snapshot {
                reason: SnapshotReason::Gap,
                ..
            }
        )
        .then_some(())
    })
    .await;
}

#[tokio::test]
async fn a_refused_attach_waits_for_retry_and_shows_the_message_verbatim() {
    let conn = ScriptedConnector::new();
    conn.push_error(GatewayError::Attach(AttachError::Refused {
        message: "gateway inaccessible: run hermes pm repair".into(),
        exit_code: Some(3),
    }));
    let (sup, mut rx) = Supervisor::spawn(conn.clone(), cfg());
    let message = until(&mut rx, |m| match m {
        Msg::State(ConnState::Failed { message, .. }) => Some(message.clone()),
        _ => None,
    })
    .await;
    assert_eq!(message, "gateway inaccessible: run hermes pm repair");

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        conn.modes().len(),
        1,
        "a refusal must not be retried automatically"
    );

    let mut gw = conn.push_gateway();
    sup.retry();
    gw.serve_handshake(None).await;
    connected(&mut rx).await;
    assert_eq!(conn.modes(), [AttachMode::Start, AttachMode::Start]);
}

#[tokio::test]
async fn transient_failures_retry_with_backoff() {
    let conn = ScriptedConnector::new();
    conn.push_error(GatewayError::Transport("connection refused".into()));
    conn.push_error(GatewayError::Transport("connection refused".into()));
    let mut gw = conn.push_gateway();
    let (_sup, mut rx) = Supervisor::spawn(conn.clone(), cfg());
    let mut delays = vec![];
    while delays.len() < 2 {
        if let Msg::State(ConnState::Reconnecting { attempt, delay, .. }) = msg(&mut rx).await {
            delays.push((attempt, delay));
        }
    }
    assert_eq!(
        delays,
        [
            (1, Duration::from_millis(5)),
            (2, Duration::from_millis(10))
        ]
    );
    gw.serve_handshake(None).await;
    connected(&mut rx).await;
}

#[tokio::test]
async fn a_session_the_gateway_no_longer_has_is_dropped_and_not_asked_again() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;
    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;
    let (id, _) = gw2.expect_call("session.resume").await;
    gw2.send(json!({"jsonrpc":"2.0","id":id,"error":{"code":4001,"message":"gone","data":{"reason":"not_found"}}}));
    until(&mut rx, |m| {
        matches!(m, Msg::SessionGone { session_id } if session_id == "s1").then_some(())
    })
    .await;

    let mut gw3 = conn.push_gateway();
    drop(gw2);
    gw3.serve_handshake(None).await;
    connected(&mut rx).await;
    // Nothing is tracked, so the next frame the gateway sees is a fresh call, not a resume.
    let rpc = sup.rpc().expect("connected");
    tokio::spawn(async move {
        let _ = rpc.call_raw("ping", json!({}), T).await;
    });
    assert_eq!(gw3.recv().await["method"], "ping");
}

#[tokio::test]
async fn an_open_clarify_survives_a_reconnect_and_is_answered_once() {
    let (sup, mut rx, conn, mut gw1) = started().await;
    open_s1(&sup, &mut rx, &mut gw1).await;
    let mut gw2 = conn.push_gateway();
    drop(gw1);
    gw2.serve_handshake(None).await;
    let (id, _) = gw2.expect_call("session.resume").await;
    let mut snap = snapshot("s1", 7, "e1", false);
    snap["open_requests"] =
        json!([{ "id": "srq-7", "method": "clarify", "params": { "session_id": "s1" } }]);
    gw2.reply(&id, snap);
    let (id, _) = gw2.expect_call("session.events.since").await;
    gw2.reply(&id, replay(vec![], 7, "e1", false, false));

    let req = loop {
        if let Msg::ServerRequest(req) = msg(&mut rx).await {
            break req;
        }
    };
    assert_eq!(
        (req.id.as_str(), req.method.as_str(), req.replayed),
        ("srq-7", "clarify", true)
    );
    req.respond(json!({ "answer": "yes" })).unwrap();
    let frame = gw2.recv().await;
    assert_eq!(frame["id"], "srq-7");
    assert_eq!(frame["result"], json!({ "answer": "yes" }));
}
