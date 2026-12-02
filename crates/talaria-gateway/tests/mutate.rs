use std::time::Duration;

use serde_json::json;
use talaria_gateway::{
    mutate::{mutate, MutateOutcome, Mutation, MutationIntent},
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
async fn rename_sends_the_expected_revision_and_payload() {
    let (sup, _rx, mut gw) = started().await;
    let intent = MutationIntent::new("s1", Mutation::Rename("New title".into()));
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 4, None), async {
        let (id, p) = gw.expect_call("session.mutate").await;
        assert_eq!(p["operation"], "rename");
        assert_eq!(p["payload"], json!({ "title": "New title" }));
        assert_eq!(p["expected_revision"], 4);
        assert_eq!(p["request_id"], intent.request_id.as_str());
        gw.reply(
            &id,
            json!({ "session_id": "s1", "operation": "rename", "revision": 5 }),
        );
    });
    match out {
        MutateOutcome::Applied(r, _) => assert_eq!(r.revision, Some(5)),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn archive_pin_and_delete_use_the_canonical_operations() {
    let (sup, _rx, mut gw) = started().await;
    for (mutation, op, payload) in [
        (
            Mutation::Archive(true),
            "archive",
            json!({ "archived": true }),
        ),
        (Mutation::Pin(true), "sidebar", json!({ "pinned": true })),
        (Mutation::Delete, "delete", json!({})),
    ] {
        let intent = MutationIntent::new("s1", mutation);
        let (out, ()) = tokio::join!(mutate(&sup, &intent, 1, None), async {
            let (id, p) = gw.expect_call("session.mutate").await;
            assert_eq!(
                (p["operation"].as_str(), &p["payload"]),
                (Some(op), &payload)
            );
            gw.reply(&id, json!({ "session_id": "s1", "operation": op }));
        });
        assert!(matches!(out, MutateOutcome::Applied(..)), "{op}: {out:?}");
    }
}

#[tokio::test]
async fn a_stale_revision_surfaces_the_fresh_one_and_is_not_retried() {
    let (sup, _rx, mut gw) = started().await;
    let intent = MutationIntent::new("s1", Mutation::Archive(true));
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 4, None), async {
        let (id, _) = gw.expect_call("session.mutate").await;
        gw.send(
            json!({"jsonrpc":"2.0","id":id,"error":{"code":4001,"message":"stale",
            "data":{"reason":"revision_conflict","revision":7,"execution_generation":2}}}),
        );
    });
    match out {
        MutateOutcome::Conflict {
            fresh_revision,
            fresh_generation,
        } => {
            assert_eq!((fresh_revision, fresh_generation), (Some(7), Some(2)));
        }
        other => panic!("{other:?}"),
    }
    // Nothing else was sent: the caller decides after it re-snapshots.
    let rpc = sup.rpc().unwrap();
    tokio::spawn(async move {
        let _ = rpc.call_raw("after", json!({}), T).await;
    });
    assert_eq!(gw.recv().await["method"], "after");
}

#[tokio::test]
async fn an_ambiguous_failure_is_uncertain_and_a_retry_reuses_the_request_id() {
    let (sup, _rx, mut gw) = started().await;
    let intent = MutationIntent::new("s1", Mutation::Rename("x".into()));
    // The gateway receives the edit, then the connection dies before any answer.
    let (out, first) = tokio::join!(mutate(&sup, &intent, 1, None), async move {
        let (_id, p) = gw.expect_call("session.mutate").await;
        drop(gw);
        p
    });
    assert!(matches!(out, MutateOutcome::Uncertain(_)), "{out:?}");
    assert_eq!(first["request_id"], intent.request_id.as_str());
    // The intent is unchanged, so a retry after reconnecting carries the same request id.
    assert_eq!(intent.request_id, first["request_id"].as_str().unwrap());
}

#[tokio::test]
async fn other_refusals_are_definite() {
    let (sup, _rx, mut gw) = started().await;
    let intent = MutationIntent::new("s1", Mutation::Delete);
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 1, None), async {
        let (id, _) = gw.expect_call("session.mutate").await;
        gw.send(json!({"jsonrpc":"2.0","id":id,"error":{"code":4001,"message":"busy","data":{"reason":"session_busy"}}}));
    });
    match out {
        MutateOutcome::Refused(e) => assert_eq!(e.reason(), Some("session_busy")),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn model_and_reasoning_picks_carry_the_generation_and_the_right_payload() {
    let (sup, _rx, mut gw) = started().await;
    let model = Mutation::Model {
        model: "claude-opus-5-5".into(),
        provider: Some("anthropic".into()),
        reasoning: Some("high".into()),
        confirm: None,
    };
    let intent = MutationIntent::new("s1", model);
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 4, Some(7)), async {
        let (id, p) = gw.expect_call("session.mutate").await;
        assert_eq!(p["operation"], "model");
        assert_eq!(
            p["payload"],
            json!({ "model": "claude-opus-5-5", "provider": "anthropic", "reasoning": "high" })
        );
        assert_eq!(p["expected_generation"], 7);
        gw.reply(
            &id,
            json!({ "session_id": "s1", "operation": "model", "revision": 5 }),
        );
    });
    assert!(matches!(out, MutateOutcome::Applied(..)), "{out:?}");

    // A guarded target: nothing written, a token to confirm with.
    let intent = MutationIntent::new(
        "s1",
        Mutation::Model {
            model: "big/model".into(),
            provider: None,
            reasoning: None,
            confirm: None,
        },
    );
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 5, Some(7)), async {
        let (id, _) = gw.expect_call("session.mutate").await;
        gw.reply(
            &id,
            json!({ "status": "confirmation_required", "confirm_required": true, "confirm": "tok",
                    "confirm_message": "Costs more", "warnings": [] }),
        );
    });
    match out {
        MutateOutcome::ConfirmRequired(c) => {
            assert_eq!(
                (c.token.as_str(), c.message.as_str()),
                ("tok", "Costs more")
            )
        }
        other => panic!("{other:?}"),
    }

    // `None` returns the session to the profile's level, and is sent as null, not left out.
    let intent = MutationIntent::new("s1", Mutation::Reasoning(None));
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 5, Some(7)), async {
        let (id, p) = gw.expect_call("session.mutate").await;
        assert_eq!(p["operation"], "reasoning");
        assert_eq!(p["payload"], json!({ "effort": null }));
        assert_eq!(p["expected_generation"], 7);
        gw.reply(
            &id,
            json!({ "session_id": "s1", "operation": "reasoning", "revision": 6 }),
        );
    });
    assert!(matches!(out, MutateOutcome::Applied(..)), "{out:?}");

    // Renames are not generation-fenced, even when a generation is known.
    let intent = MutationIntent::new("s1", Mutation::Rename("x".into()));
    let (_, ()) = tokio::join!(mutate(&sup, &intent, 6, Some(7)), async {
        let (id, p) = gw.expect_call("session.mutate").await;
        assert!(
            p.get("expected_generation").is_none_or(|g| g.is_null()),
            "{p}"
        );
        gw.reply(
            &id,
            json!({ "session_id": "s1", "operation": "rename", "revision": 7 }),
        );
    });
}

#[tokio::test]
async fn a_pick_mid_turn_comes_back_deferred_not_applied() {
    let (sup, _rx, mut gw) = started().await;
    let intent = MutationIntent::new("s1", Mutation::Reasoning(Some("low".into())));
    let (out, ()) = tokio::join!(mutate(&sup, &intent, 4, Some(2)), async {
        let (id, _) = gw.expect_call("session.mutate").await;
        gw.reply(
            &id,
            json!({ "session_id": "s1", "operation": "reasoning", "status": "deferred", "revision": 5 }),
        );
    });
    assert!(matches!(out, MutateOutcome::Deferred(_)), "{out:?}");
}
