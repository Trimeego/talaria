//! M2 criterion: `talaria status` reflects a turn going working -> needs_input -> idle within 250 ms.
//! Runs a real gateway (throwaway HERMES_HOME, scripted stub model) through the real reducers into the
//! status socket, and times each change from the gateway message to the socket line.
//!
//! Ignored by default; see talaria-gateway's live_stub test for the setup. Run with
//! `TALARIA_TEST_HERMES_HOME=<tmp> cargo test -p talaria-status --test live -- --ignored --nocapture`.
//! This measures the path without the window's thread hop, which adds at most one frame (16 ms).

use std::{
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use serde_json::json;
use talaria_core::app::AppState;
use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    prompt::{respond_approval, respond_clarify, PendingPrompt, PromptIntent, PromptKind},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{methods::SessionCreate, types::CanonicalCreateParams};
use talaria_status::{serve, Hub, Item, State};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

const PORT: u16 = 18767;

fn publish(hub: &Hub, st: &AppState) {
    let items: Vec<Item> = st
        .status_items()
        .into_iter()
        .map(|(session_id, title, a)| Item {
            session_id,
            title,
            state: a.into(),
        })
        .collect();
    hub.publish(&st.profile, &items);
}

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn a_real_turn_reaches_the_status_socket_within_250_ms_per_change() {
    let home = PathBuf::from(
        std::env::var_os("TALARIA_TEST_HERMES_HOME").expect("set TALARIA_TEST_HERMES_HOME"),
    );
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\nagent:\n  max_turns: 30\napprovals:\n  mode: manual\n"),
    )
    .unwrap();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let mut stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("stub model");
    tokio::time::sleep(Duration::from_millis(500)).await;

    // The status socket, and a client that stamps when each line arrives.
    let hub = Arc::new(Hub::new());
    let sock =
        std::env::temp_dir().join(format!("talaria-live-{}/status.sock", std::process::id()));
    let (h, p) = (hub.clone(), sock.clone());
    tokio::spawn(async move { serve(h, &p).await });
    let mut s = loop {
        match UnixStream::connect(&sock).await {
            Ok(s) => break s,
            Err(_) => tokio::time::sleep(Duration::from_millis(20)).await,
        }
    };
    s.write_all(b"{\"op\":\"subscribe\"}\n").await.unwrap();
    let seen: Arc<Mutex<Vec<(Instant, State)>>> = Arc::default();
    {
        let seen = seen.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(s).lines();
            while let Ok(Some(l)) = lines.next_line().await {
                if let Ok(r) = serde_json::from_str::<talaria_status::Record>(&l) {
                    seen.lock().unwrap().push((Instant::now(), r.state));
                }
            }
        });
    }

    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    loop {
        match tokio::time::timeout(Duration::from_secs(120), rx.recv()).await {
            Ok(Some(Msg::State(ConnState::Connected { .. }))) => break,
            Ok(Some(Msg::State(ConnState::Failed { message, .. }))) => panic!("{message}"),
            Ok(Some(_)) => {}
            _ => panic!("timed out connecting"),
        }
    }
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let snap = sup.call::<SessionCreate>(&params).await.expect("create");
    let sid = snap.session_id.clone();
    sup.open_session(&sid).await.expect("open");

    let mut st = AppState::new();
    st.session_mut(&sid);
    publish(&hub, &st);
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&sid, "go")).await;

    // For each message: apply it, publish, and note when it happened and what the state became.
    let mut changes: Vec<(Instant, State)> = Vec::new();
    let mut last = State::Idle;
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut done = false;
    while !done && Instant::now() < deadline {
        let Ok(Some(msg)) = tokio::time::timeout(Duration::from_secs(60), rx.recv()).await else {
            panic!("no gateway message for 60 s");
        };
        let at = Instant::now();
        if let Msg::Event {
            frame,
            replayed: false,
        } = &msg
        {
            done = frame.kind == "message.complete";
        }
        let answer = match &msg {
            Msg::Event {
                frame,
                replayed: false,
            } if matches!(frame.kind.as_str(), "clarify.request" | "approval.request") => {
                PendingPrompt::from_event(frame)
            }
            _ => None,
        };
        let _ = st.apply(msg);
        publish(&hub, &st);
        let now: State = st
            .status_items()
            .iter()
            .find(|(i, _, _)| i == &sid)
            .map(|(_, _, a)| (*a).into())
            .unwrap_or(State::Idle);
        if now != last {
            changes.push((at, now));
            last = now;
        }
        if let Some(p) = answer {
            // Give the socket a moment to be observed before answering moves the state on.
            tokio::time::sleep(Duration::from_millis(100)).await;
            if p.kind == PromptKind::Clarify {
                respond_clarify(&sup, &p.prompt, "dev")
                    .await
                    .expect("clarify");
            } else {
                let c = p.choices.first().cloned().unwrap_or_else(|| "once".into());
                respond_approval(&sup, &p.prompt, &c)
                    .await
                    .expect("approval");
            }
        }
    }
    tokio::time::sleep(Duration::from_millis(200)).await;

    let states: Vec<State> = changes.iter().map(|c| c.1).collect();
    eprintln!("state changes seen from the gateway: {states:?}");
    assert!(states.contains(&State::Working), "{states:?}");
    assert!(states.contains(&State::NeedsInput), "{states:?}");
    assert_eq!(states.last(), Some(&State::Idle), "{states:?}");

    // Each change must appear on the socket within 250 ms of the gateway message that caused it.
    let seen = seen.lock().unwrap().clone();
    for (at, want) in &changes {
        let hit = seen
            .iter()
            .find(|(t, s)| s == want && t >= at)
            .unwrap_or_else(|| panic!("{want:?} never reached the socket"));
        let lat = hit.0.duration_since(*at);
        eprintln!("{} -> socket in {lat:?}", want.as_str());
        assert!(lat < Duration::from_millis(250), "{want:?} took {lat:?}");
    }

    sup.shutdown();
    let _ = stub.kill().await;
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
}
