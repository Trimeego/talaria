//! Drives a real Hermes gateway, in a throwaway HERMES_HOME, through a clarify question, a dangerous
//! command that needs approval, and a final answer, with a scripted stub model (scripts/stub_llm.py).
//!
//! Ignored by default: it needs `hermes` installed, python3, and a dependency environment inside the
//! temp home. Run: `cargo test -p talaria-gateway --test live_stub -- --ignored --nocapture`.
//! Set `TALARIA_TEST_HERMES_HOME` to reuse a prepared home (otherwise a fresh temp dir is used, which
//! needs `hermes pm repair` once). It never touches `~/.hermes` itself.

use std::{path::PathBuf, process::Stdio, time::Duration};

use serde_json::{json, Value};
use talaria_gateway::{
    attach::LocalAttacher,
    connector::WsConnector,
    prompt::{respond_approval, respond_clarify, PendingPrompt, PromptIntent, PromptKind},
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{methods::SessionCreate, types::CanonicalCreateParams};

const PORT: u16 = 18766;

fn home() -> PathBuf {
    std::env::var_os("TALARIA_TEST_HERMES_HOME")
        .map(PathBuf::from)
        .expect("set TALARIA_TEST_HERMES_HOME to a temp dir prepared with `hermes pm repair`")
}

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn clarify_approval_and_answer_against_a_real_gateway() {
    let home = home();
    assert!(
        !home.starts_with(std::env::var("HOME").unwrap() + "/.hermes"),
        "refusing to use the real Hermes home"
    );
    std::fs::write(
        home.join("config.yaml"),
        format!(
            "model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\nagent:\n  max_turns: 30\napprovals:\n  mode: manual\n"
        ),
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

    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;

    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let snap = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("session.create");
    let sid = snap.session_id.clone();
    sup.open_session(&sid).await.expect("open");
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&sid, "please clean up")).await;

    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    std::fs::create_dir_all(&fixtures).unwrap();
    let (mut saw_clarify, mut saw_approval, mut answer) = (false, false, String::new());
    let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
    while tokio::time::Instant::now() < deadline && answer.is_empty() {
        let Ok(Some(msg)) = tokio::time::timeout(Duration::from_secs(60), rx.recv()).await else {
            panic!("no event for 60 s (clarify={saw_clarify}, approval={saw_approval})");
        };
        let Msg::Event {
            frame,
            replayed: false,
        } = msg
        else {
            continue;
        };
        match frame.kind.as_str() {
            "clarify.request" | "approval.request" => {
                let name = frame.kind.replace('.', "_");
                let raw = json!({ "kind": frame.kind, "payload": frame.payload,
                    "execution_generation": frame.execution_generation });
                std::fs::write(
                    fixtures.join(format!("{name}.json")),
                    serde_json::to_string_pretty(&raw).unwrap(),
                )
                .unwrap();
                let p = PendingPrompt::from_event(&frame).unwrap_or_else(|| {
                    panic!("our parser rejects the real {} frame: {raw}", frame.kind)
                });
                if p.kind == PromptKind::Clarify {
                    saw_clarify = true;
                    respond_clarify(&sup, &p.prompt, "dev")
                        .await
                        .expect("clarify.respond");
                } else {
                    saw_approval = true;
                    let choice = p.choices.first().cloned().unwrap_or_else(|| "once".into());
                    respond_approval(&sup, &p.prompt, &choice)
                        .await
                        .expect("approval.respond");
                }
            }
            "message.complete" => {
                answer = frame.payload.to_string();
            }
            _ => {}
        }
    }
    assert!(saw_clarify, "never saw clarify.request");
    assert!(saw_approval, "never saw approval.request");
    assert!(
        answer.contains("Stub turn complete") || !answer.is_empty(),
        "{answer}"
    );

    sup.shutdown();
    let _ = stub.kill().await;
    // Stop the throwaway gateway so nothing outlives the test.
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
}

async fn wait_connected(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>) {
    loop {
        match tokio::time::timeout(Duration::from_secs(120), rx.recv()).await {
            Ok(Some(Msg::State(ConnState::Connected { .. }))) => return,
            Ok(Some(Msg::State(ConnState::Failed { message, .. }))) => {
                panic!("connect failed: {message}")
            }
            Ok(Some(_)) => {}
            _ => panic!("timed out connecting"),
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Value) {}

/// Two profiles in one Hermes home: each has its own gateway, lists only its own sessions, and refuses a
/// call that names the other profile. This is the M2 criterion "switching profiles never shows another
/// profile's sessions or sends to the wrong gateway", run against the real thing.
///
/// Needs a second profile in the prepared home: `HERMES_HOME=<tmp> hermes profile create work --no-alias`.
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME with a `work` profile"]
async fn profiles_are_isolated_on_real_gateways() {
    use talaria_protocol::{methods::SessionList, types::CanonicalListParams};

    let home = home();
    let connect = |profile: Option<&str>| {
        let attacher = LocalAttacher {
            env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
            timeout: Duration::from_secs(90),
            profile: profile.map(str::to_owned),
            ..LocalAttacher::default()
        };
        let cfg = SupervisorConfig {
            profile: profile.map(str::to_owned),
            ..SupervisorConfig::default()
        };
        Supervisor::spawn(WsConnector { attacher }, cfg)
    };
    let (default_sup, mut default_rx) = connect(None);
    wait_connected(&mut default_rx).await;
    let (work_sup, mut work_rx) = connect(Some("work"));
    wait_connected(&mut work_rx).await;

    let create: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let d = default_sup
        .call::<SessionCreate>(&create)
        .await
        .expect("create in default");
    let w = work_sup
        .call::<SessionCreate>(&create)
        .await
        .expect("create in work");

    let default_ids = list_ids(&default_sup).await;
    let work_ids = list_ids(&work_sup).await;
    assert!(
        default_ids.contains(&d.session_id),
        "default lists its own session"
    );
    assert!(
        work_ids.contains(&w.session_id),
        "work lists its own session"
    );
    assert!(
        !default_ids.contains(&w.session_id),
        "default shows work's session"
    );
    assert!(
        !work_ids.contains(&d.session_id),
        "work shows default's session"
    );

    // A call that names the other profile is refused, not served.
    let other: CanonicalListParams =
        serde_json::from_value(json!({"limit": 5, "profile": "default"})).unwrap();
    let err = work_sup
        .call::<SessionList>(&other)
        .await
        .expect_err("must be refused");
    assert!(err.to_string().contains("profile_mismatch"), "{err}");

    default_sup.shutdown();
    work_sup.shutdown();
    for profile in [None, Some("work")] {
        let mut cmd = tokio::process::Command::new("hermes");
        if let Some(p) = profile {
            cmd.args(["-p", p]);
        }
        let _ = cmd
            .args(["gateway", "stop"])
            .env("HERMES_HOME", &home)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;
    }
}

async fn list_ids(sup: &Supervisor) -> Vec<String> {
    use talaria_protocol::{methods::SessionList, types::CanonicalListParams};
    let mut all = Vec::new();
    for scope in ["live", "stored"] {
        let p: CanonicalListParams =
            serde_json::from_value(json!({"limit": 200, "scope": scope})).unwrap();
        let l = sup.call::<SessionList>(&p).await.expect("list");
        all.extend(l.sessions.into_iter().map(|r| r.session_id));
    }
    all
}

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn model_options_and_reasoning_and_model_picks_work_on_a_real_gateway() {
    use talaria_gateway::mutate::{mutate, MutateOutcome, Mutation, MutationIntent};
    use talaria_protocol::{methods::ModelOptions, types::ModelOptionsParams};

    let home = home();
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\n"),
    )
    .unwrap();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;

    let opts = sup
        .call::<ModelOptions>(&ModelOptionsParams {
            session_id: Some(sid.clone()),
            ..Default::default()
        })
        .await
        .expect("model.options");
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    std::fs::create_dir_all(&fixtures).unwrap();
    // Leave out a provider signed in from this Mac's own credentials (Bedrock reads the AWS profile).
    let mut public = serde_json::to_value(&opts).unwrap();
    if let Some(ps) = public["providers"].as_array_mut() {
        ps.retain(|p| p["slug"] != "bedrock");
    }
    std::fs::write(
        fixtures.join("model_options.json"),
        serde_json::to_string_pretty(&public).unwrap(),
    )
    .unwrap();
    eprintln!(
        "model.options: model={} provider={} providers={}",
        opts.model,
        opts.provider,
        opts.providers.len()
    );
    assert!(!opts.model.is_empty(), "the session's live model is named");

    // Reasoning: pin, read back from a fresh snapshot, then return to the profile's.
    let effort = |s: &talaria_protocol::types::CanonicalSnapshot| {
        serde_json::to_value(&s.info).unwrap()["reasoning_effort"].clone()
    };
    // An unpinned session reports "" (the profile's level), as observed on a real gateway.
    for (pick, expect) in [(Some("high"), json!("high")), (None, json!(""))] {
        let snap = sup.open_session(&sid).await.expect("open");
        let intent = MutationIntent::new(&sid, Mutation::Reasoning(pick.map(Into::into)));
        let out = mutate(
            &sup,
            &intent,
            snap.revision,
            Some(snap.execution_generation),
        )
        .await;
        assert!(
            matches!(out, MutateOutcome::Applied(..)),
            "{pick:?}: {out:?}"
        );
        let after = sup.open_session(&sid).await.expect("reopen");
        assert_eq!(effort(&after), expect, "after {pick:?}");
    }

    // A model pick, to the model already in use (a real, valid choice that needs no credentials).
    let snap = sup.open_session(&sid).await.expect("open");
    let intent = MutationIntent::new(
        &sid,
        Mutation::Model {
            model: opts.model.clone(),
            provider: Some(opts.provider.clone()).filter(|p| !p.is_empty()),
            reasoning: None,
            confirm: None,
        },
    );
    let out = mutate(
        &sup,
        &intent,
        snap.revision,
        Some(snap.execution_generation),
    )
    .await;
    eprintln!("model pick: {out:?}");
    assert!(
        matches!(out, MutateOutcome::Applied(..) | MutateOutcome::Deferred(_)),
        "{out:?}"
    );
    sup.shutdown();
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
}

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn slash_completion_and_exec_work_on_a_real_gateway() {
    use talaria_gateway::slash::{complete, parse, run};

    let home = home();
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\n"),
    )
    .unwrap();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    sup.open_session(&sid).await.expect("open");

    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    let mut record = serde_json::Map::new();
    for text in ["/", "/mo", "/model ", "/reasoning h"] {
        let c = complete(&sup, Some(&sid), text).await;
        eprintln!("complete {text:?}: {c:?}");
        let c = c.expect("complete.slash");
        record.insert(
            text.into(),
            json!({ "replace_from": c.replace_from,
                "items": c.items.iter().map(|i| json!({"text": i.text, "display": i.display, "meta": i.meta, "kind": i.kind})).collect::<Vec<_>>() }),
        );
    }
    std::fs::write(
        fixtures.join("complete_slash.json"),
        serde_json::to_string_pretty(&record).unwrap(),
    )
    .unwrap();
    assert!(
        record["/"]["items"]
            .as_array()
            .is_some_and(|a| !a.is_empty()),
        "a bare slash lists commands"
    );

    for cmd in ["/help", "/usage", "/no-such-command"] {
        let out = run(&sup, &sid, &parse(cmd).unwrap()).await;
        eprintln!("run {cmd}: {out:?}");
    }
    sup.shutdown();
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
}

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn export_branch_and_rewind_work_on_a_real_gateway() {
    use talaria_gateway::mutate::{mutate, MutateOutcome, Mutation, MutationIntent};
    use talaria_protocol::{methods::SessionExport, types::SessionExportParams};

    let home = home();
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
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    sup.open_session(&sid).await.expect("open");
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&sid, "please clean up")).await;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
    let mut done = false;
    while !done && tokio::time::Instant::now() < deadline {
        let Ok(Some(msg)) = tokio::time::timeout(Duration::from_secs(60), rx.recv()).await else {
            panic!("no event for 60 s");
        };
        let Msg::Event {
            frame,
            replayed: false,
        } = msg
        else {
            continue;
        };
        match frame.kind.as_str() {
            "clarify.request" | "approval.request" => {
                let p = PendingPrompt::from_event(&frame).expect("prompt");
                if p.kind == PromptKind::Clarify {
                    respond_clarify(&sup, &p.prompt, "dev").await.unwrap();
                } else {
                    let c = p.choices.first().cloned().unwrap_or_else(|| "once".into());
                    respond_approval(&sup, &p.prompt, &c).await.unwrap();
                }
            }
            "message.complete" => done = true,
            _ => {}
        }
    }
    assert!(done, "the turn never finished");

    let snap = sup.open_session(&sid).await.expect("snapshot");
    let rows: Vec<(String, Option<i64>)> = snap
        .messages
        .iter()
        .map(|m| (m.role.clone(), m.row_id))
        .collect();
    eprintln!("messages: {rows:?}");
    let first_user = snap
        .messages
        .iter()
        .find(|m| m.role == "user")
        .and_then(|m| m.row_id)
        .expect("a user message with a row id");
    // Talaria draws Hermes's display rows; rewind and branch name a user row by the id they carry.
    let shown = snap.display_messages.as_ref().expect("display rows");
    assert_eq!(
        shown
            .iter()
            .find(|m| m.role == "user")
            .and_then(|m| m.row_id),
        Some(first_user),
        "a display row keeps its row id"
    );

    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    for format in ["md", "json", "html"] {
        let r = sup
            .call::<SessionExport>(&SessionExportParams {
                session_id: sid.clone(),
                format: format.into(),
                redact: false,
                profile: None,
            })
            .await
            .expect("session.export");
        eprintln!("export {format}: {} {} bytes", r.filename, r.content.len());
        assert!(
            r.content.contains("clean up"),
            "{format}: the transcript is in it"
        );
    }

    // Branch through the first user message.
    let intent = MutationIntent::new(
        &sid,
        Mutation::Branch {
            title: Some("A branch".into()),
            through_message_id: Some(first_user),
        },
    );
    let out = mutate(
        &sup,
        &intent,
        snap.revision,
        Some(snap.execution_generation),
    )
    .await;
    eprintln!("branch: {out:?}");
    let MutateOutcome::Applied(_, raw) = out else {
        panic!("branch was not applied");
    };
    std::fs::write(
        fixtures.join("mutate_branch_receipt.json"),
        serde_json::to_string_pretty(&raw).unwrap(),
    )
    .unwrap();
    let branched = raw["branched_session_id"]
        .as_str()
        .expect("branched_session_id")
        .to_owned();
    assert_ne!(branched, sid);
    let b = sup.open_session(&branched).await.expect("open the branch");
    assert_eq!(b.messages.iter().filter(|m| m.role == "user").count(), 1);

    // Rewind the original to before its first user message.
    let snap = sup.open_session(&sid).await.expect("snapshot");
    let intent = MutationIntent::new(
        &sid,
        Mutation::Rewind {
            target_message_id: first_user,
        },
    );
    let out = mutate(
        &sup,
        &intent,
        snap.revision,
        Some(snap.execution_generation),
    )
    .await;
    eprintln!("rewind: {out:?}");
    let MutateOutcome::Applied(_, raw) = out else {
        panic!("rewind was not applied");
    };
    std::fs::write(
        fixtures.join("mutate_rewind_receipt.json"),
        serde_json::to_string_pretty(&raw).unwrap(),
    )
    .unwrap();
    let after = sup.open_session(&sid).await.expect("reopen");
    assert!(
        after.messages.iter().all(|m| m.role != "user"),
        "the rewound transcript has no user messages left"
    );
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

#[tokio::test]
#[ignore = "needs hermes and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME)"]
async fn manage_screens_methods_on_a_real_gateway() {
    let home = home();
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\n"),
    )
    .unwrap();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("connected");
    let t = Duration::from_secs(60);
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    let save = |name: &str, v: &Value| {
        std::fs::write(
            fixtures.join(name),
            serde_json::to_string_pretty(v).unwrap(),
        )
        .unwrap();
    };
    let call = |m: &'static str, p: Value| {
        let rpc = rpc.clone();
        async move {
            let r = rpc.call_raw(m, p, t).await;
            match r {
                Ok(v) => v,
                Err(e) => json!({ "rpc_error": e.to_string() }),
            }
        }
    };

    let v = call("skills.manage", json!({ "action": "list" })).await;
    eprintln!(
        "skills.list keys: {:?}",
        v.as_object().map(|o| o.keys().collect::<Vec<_>>())
    );
    save("skills_list.json", &v);
    let first = v["skills"].as_object().and_then(|o| {
        o.values()
            .find_map(|a| a.as_array()?.first()?.as_str().map(str::to_owned))
    });
    if let Some(name) = first {
        let v = call(
            "skills.manage",
            json!({ "action": "inspect", "query": name }),
        )
        .await;
        save("skills_inspect.json", &v);
    }
    save(
        "toolsets_list.json",
        &call("toolsets.list", json!({})).await,
    );
    let tl = call("tools.list", json!({})).await;
    save("tools_list.json", &tl);
    save(
        "mcp_servers_list.json",
        &call("mcp.servers.list", json!({})).await,
    );
    save(
        "mcp_servers_status.json",
        &call("mcp.servers.status", json!({})).await,
    );
    save("mcp_catalog.json", &call("mcp.catalog", json!({})).await);

    // A toolset off and back on (config-scoped, no session).
    let ts = tl["toolsets"]
        .as_array()
        .and_then(|a| a.iter().find(|t| t["enabled"] == true))
        .and_then(|t| t["name"].as_str())
        .unwrap_or("web")
        .to_owned();
    save(
        "tools_configure_disable.json",
        &call(
            "tools.configure",
            json!({ "action": "disable", "names": [ts] }),
        )
        .await,
    );
    save(
        "tools_configure_enable.json",
        &call(
            "tools.configure",
            json!({ "action": "enable", "names": [ts] }),
        )
        .await,
    );

    // Cron: add, list, pause, resume, remove.
    let add = call(
        "cron.manage",
        json!({ "action": "add", "name": "talaria probe", "schedule": "every 2h", "prompt": "say hi", "deliver": "local" }),
    )
    .await;
    save("cron_add.json", &add);
    let id = add["job_id"]
        .as_str()
        .or_else(|| add["job"]["job_id"].as_str())
        .unwrap_or_default()
        .to_owned();
    save(
        "cron_list.json",
        &call(
            "cron.manage",
            json!({ "action": "list", "include_disabled": true }),
        )
        .await,
    );
    save(
        "cron_pause.json",
        &call("cron.manage", json!({ "action": "pause", "name": id })).await,
    );
    save(
        "cron_resume.json",
        &call("cron.manage", json!({ "action": "resume", "name": id })).await,
    );
    save(
        "cron_remove.json",
        &call("cron.manage", json!({ "action": "remove", "name": id })).await,
    );
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    save(
        "skills_reload.json",
        &json!({
            "with_session": call("skills.reload", json!({ "session_id": sid })).await,
            "with_null_profile": call("skills.reload", json!({ "session_id": null, "profile": null })).await,
        }),
    );
    save(
        "mcp_test_missing.json",
        &call("mcp.servers.test", json!({ "name": "no-such-server" })).await,
    );
    save(
        "cron_add_bad_schedule.json",
        &call(
            "cron.manage",
            json!({ "action": "add", "name": "bad", "schedule": "whenever you like", "prompt": "x" }),
        )
        .await,
    );
    save(
        "sessions_hidden.json",
        &call(
            "session.list",
            json!({ "limit": 20, "include_hidden": true }),
        )
        .await,
    );
    sup.shutdown();
}

/// A one-shot scheduled task fires, and its run is looked for in the session list (the Inbox's source).
#[tokio::test]
#[ignore = "needs hermes and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME); takes about 2 minutes"]
async fn a_cron_run_appears_in_the_session_list() {
    let home = home();
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\n"),
    )
    .unwrap();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let _stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("stub model");
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("connected");
    let t = Duration::from_secs(60);
    let add = rpc
        .call_raw(
            "cron.manage",
            json!({ "action": "add", "name": "inbox probe", "schedule": "in 1m", "prompt": "say hi", "deliver": "local" }),
            t,
        )
        .await
        .expect("add");
    let job = add["job"]["job_id"].as_str().unwrap_or_default().to_owned();
    eprintln!("added {job}, next {}", add["job"]["next_run_at"]);
    let mut kinds: Vec<String> = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(180);
    let mut found = Value::Null;
    while tokio::time::Instant::now() < deadline {
        if let Ok(Some(Msg::Event { frame, .. })) =
            tokio::time::timeout(Duration::from_secs(5), rx.recv()).await
        {
            if !frame.kind.ends_with(".delta") {
                kinds.push(frame.kind.clone());
            }
        }
        let plain = rpc
            .call_raw("session.list", json!({ "limit": 50 }), t)
            .await
            .unwrap_or_default();
        let hidden = rpc
            .call_raw(
                "session.list",
                json!({ "limit": 50, "include_hidden": true }),
                t,
            )
            .await
            .unwrap_or_default();
        let cron_in = |v: &Value| {
            v["sessions"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter(|r| r["source"] == "cron")
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        let stored = rpc
            .call_raw("session.list", json!({ "limit": 50, "scope": "stored" }), t)
            .await
            .unwrap_or_default();
        let (p, h, s) = (cron_in(&plain), cron_in(&hidden), cron_in(&stored));
        if !p.is_empty() || !h.is_empty() || !s.is_empty() {
            let first = found.is_null();
            let done = p.iter().chain(s.iter()).all(|r| r["running"] == false);
            found = json!({ "plain": p, "include_hidden": h, "stored": s, "plain_scope": plain["scope"], "done": done });
            if first {
                eprintln!(
                    "first seen: plain {} hidden {} stored {}",
                    p.len(),
                    h.len(),
                    s.len()
                );
            }
            // Keep watching until the run has finished and been stored.
            if done && !s.is_empty() {
                break;
            }
        }
    }
    let jobs = rpc
        .call_raw(
            "cron.manage",
            json!({ "action": "list", "include_disabled": true }),
            t,
        )
        .await
        .unwrap_or_default();
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    std::fs::write(
        fixtures.join("cron_run_sessions.json"),
        serde_json::to_string_pretty(
            &json!({ "found": found, "event_kinds": kinds, "jobs_after": jobs }),
        )
        .unwrap(),
    )
    .unwrap();
    let _ = rpc
        .call_raw("cron.manage", json!({ "action": "remove", "name": job }), t)
        .await;
    sup.shutdown();
    assert!(
        !found.is_null(),
        "no cron session appeared in any list within 3 minutes"
    );
}

#[tokio::test]
#[ignore = "needs hermes and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME)"]
async fn catalog_and_path_completion_on_a_real_gateway() {
    let home = home();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("connected");
    let t = Duration::from_secs(60);
    let cwd = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let params: CanonicalCreateParams =
        serde_json::from_value(json!({ "cwd": cwd, "cwd_explicit": true })).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    sup.open_session(&sid).await.expect("open");
    let call = |m: &'static str, p: Value| {
        let rpc = rpc.clone();
        async move {
            rpc.call_raw(m, p, t)
                .await
                .unwrap_or_else(|e| json!({ "rpc_error": e.to_string() }))
        }
    };
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    let save = |name: &str, v: &Value| {
        std::fs::write(
            fixtures.join(name),
            serde_json::to_string_pretty(v).unwrap(),
        )
        .unwrap();
    };
    save(
        "commands_catalog.json",
        &call("commands.catalog", json!({ "session_id": sid })).await,
    );
    let mut paths = serde_json::Map::new();
    for word in ["@", "@sr", "@file:", "@file:sr", "src/", "Cargo"] {
        paths.insert(
            word.into(),
            call("complete.path", json!({ "session_id": sid, "word": word })).await,
        );
    }
    save("complete_path.json", &Value::Object(paths));
    save(
        "slash_help.json",
        &call(
            "slash.exec",
            json!({ "session_id": sid, "command": "help" }),
        )
        .await,
    );
    // Through the typed helpers Talaria uses.
    let c = talaria_gateway::slash::complete_any(&sup, Some(&sid), "explain @file:sr")
        .await
        .expect("complete.path");
    assert_eq!(c.replace_from, "explain ".len());
    assert!(
        c.items.iter().any(|i| i.text.starts_with("@file:src/")),
        "{c:?}"
    );
    let next = talaria_gateway::slash::accept("explain @file:sr", &c, &c.items[0]);
    assert!(next.starts_with("explain @"));
    let bare = call("commands.catalog", json!({})).await;
    assert!(
        bare.get("categories").is_some(),
        "catalog without a session: {bare}"
    );
    sup.shutdown();
}

/// An SSH remote end to end, with scripts/fake_ssh.py standing in for ssh (the "remote" is this
/// Mac): attach runs through it, the WebSocket goes through its tunnel on another local port (so
/// a Host check would show), and killing the tunnel leads to a recover with a new ticket and forward.
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME)"]
async fn an_ssh_remote_attaches_through_a_tunnel_and_recovers() {
    use talaria_gateway::ssh::{SshAttacher, SshHost};
    let home = home();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let control = std::env::temp_dir().join(format!("talaria-ssh-{}", std::process::id()));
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
    let probe = attacher.clone();
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let fwd = |c: &PathBuf| -> Vec<PathBuf> {
        std::fs::read_dir(c)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.to_string_lossy().contains(".fwd."))
            .collect()
    };
    let first = fwd(&control);
    assert_eq!(first.len(), 1, "one tunnel open: {first:?}");
    let t = Duration::from_secs(30);
    let rpc = sup.rpc().unwrap();
    let list = rpc.call_raw("session.list", json!({ "limit": 5 }), t).await;
    assert!(list.is_ok(), "an RPC through the tunnel: {list:?}");

    // Drop the tunnel: the connection ends, the supervisor recovers through a fresh forward.
    let pid: i32 = std::fs::read_to_string(&first[0])
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    std::process::Command::new("kill")
        .arg(pid.to_string())
        .status()
        .unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);
    let mut dropped = false;
    loop {
        let m = tokio::time::timeout_at(deadline, rx.recv())
            .await
            .expect("recovered within 90 s")
            .unwrap();
        match m {
            Msg::State(ConnState::Connected { .. }) if dropped => break,
            Msg::State(ConnState::Connected { .. }) => {}
            Msg::State(_) => dropped = true,
            _ => {}
        }
    }
    let second = fwd(&control);
    assert!(
        second.len() == 1 && second != first,
        "a new tunnel: {first:?} → {second:?}"
    );
    let rpc = sup.rpc().unwrap();
    assert!(rpc
        .call_raw("session.list", json!({ "limit": 5 }), t)
        .await
        .is_ok());
    sup.shutdown();
    probe.disconnect().await;
    assert!(fwd(&control).is_empty(), "disconnect closes the tunnel");
}

/// What a real gateway sends while one turn uses tools and a second message waits behind it: how
/// often `message.start` / `message.complete` come per turn, and whether a queued input's start can
/// be told from the event stream (Talaria marks the oldest queued input started on a fresh turn).
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn turn_events_and_a_queued_input_on_a_real_gateway() {
    let home = home();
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
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    sup.open_session(&sid).await.expect("open");
    let first =
        talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&sid, "please clean up")).await;
    eprintln!("first: {first:?}");
    let mut kinds: Vec<String> = Vec::new();
    let mut second = None;
    let mut completes = 0;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(240);
    while completes < 2 && tokio::time::Instant::now() < deadline {
        let Ok(Some(msg)) = tokio::time::timeout(Duration::from_secs(60), rx.recv()).await else {
            break;
        };
        let Msg::Event {
            frame,
            replayed: false,
        } = msg
        else {
            continue;
        };
        if frame.kind.ends_with(".delta") || frame.kind.starts_with("tool.progress") {
            continue;
        }
        kinds.push(frame.kind.clone());
        match frame.kind.as_str() {
            "clarify.request" | "approval.request" => {
                // Queue a second message while the first turn is waiting on us.
                if second.is_none() {
                    let s = talaria_gateway::prompt::submit(
                        &sup,
                        &PromptIntent::new(&sid, "second message"),
                    )
                    .await;
                    eprintln!("second: {s:?}");
                    kinds.push("<second submitted>".into());
                    second = Some(s);
                }
                let p = PendingPrompt::from_event(&frame).expect("prompt");
                if p.kind == PromptKind::Clarify {
                    respond_clarify(&sup, &p.prompt, "dev").await.unwrap();
                } else {
                    respond_approval(&sup, &p.prompt, "deny").await.unwrap();
                }
            }
            "message.complete" => completes += 1,
            _ => {}
        }
    }
    eprintln!("events: {kinds:?}");
    let starts = kinds.iter().filter(|k| *k == "message.start").count();
    let snap = sup.open_session(&sid).await.expect("snapshot");
    eprintln!("pending after: {}", snap.pending.len());
    sup.shutdown();
    let _ = stub.kill().await;
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
    assert_eq!(completes, 2, "both turns finished: {kinds:?}");
    assert_eq!(starts, 2, "one message.start per turn: {kinds:?}");
    assert!(snap.pending.is_empty());
}

#[tokio::test]
#[ignore = "needs hermes and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME)"]
async fn projects_on_a_real_gateway() {
    let home = home();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("connected");
    let t = Duration::from_secs(60);
    let call = |m: &'static str, p: Value| {
        let rpc = rpc.clone();
        async move {
            match rpc.call_raw(m, p, t).await {
                Ok(v) => v,
                Err(e) => json!({ "rpc_error": e.to_string() }),
            }
        }
    };
    let dir = std::env::temp_dir().join("talaria-live-project");
    std::fs::create_dir_all(&dir).unwrap();
    let folder = dir.to_string_lossy().into_owned();
    eprintln!("list: {}", call("projects.list", json!({})).await);
    let created = call(
        "projects.create",
        json!({ "name": "Demo project", "folders": [folder], "icon": "rocket", "color": "#3b82f6", "use": false }),
    )
    .await;
    eprintln!("create: {created}");
    let id = created["project"]["id"]
        .as_str()
        .or(created["id"].as_str())
        .unwrap_or_default()
        .to_owned();
    eprintln!(
        "update: {}",
        call(
            "projects.update",
            json!({ "id": id, "name": "Demo renamed", "icon": "flask" })
        )
        .await
    );
    let _ = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&dir)
        .status();
    let made = call(
        "session.create",
        json!({ "cwd": folder, "cwd_explicit": true }),
    )
    .await;
    let sid = made["session_id"]
        .as_str()
        .or(made["ref"]["session_id"].as_str())
        .unwrap_or_default()
        .to_owned();
    eprintln!(
        "created session keys: {:?}",
        made.as_object().map(|o| o.keys().collect::<Vec<_>>())
    );
    let _ = call(
        "prompt.submit",
        json!({ "session_id": sid, "input_id": "probe-1", "text": "hello project" }),
    )
    .await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    let tree = call("projects.tree", json!({})).await;
    for p in tree["projects"].as_array().into_iter().flatten() {
        eprintln!(
            "tree node: id={} label={} icon={} color={} count={} repos={}",
            p["id"], p["label"], p["icon"], p["color"], p["sessionCount"], p["repos"]
        );
    }
    eprintln!("scoped: {}", tree["scoped_session_ids"]);
    eprintln!(
        "project_sessions: {}",
        call("projects.project_sessions", json!({ "project_id": id })).await
    );
    eprintln!(
        "for_cwd: {}",
        call("projects.for_cwd", json!({ "cwd": folder })).await
    );
    // The shapes talaria_core::projects sends: "" clears a look; a second project on the same
    // primary folder is refused (Talaria shows the reason).
    let cleared = call(
        "projects.update",
        json!({ "id": id, "icon": "", "color": "" }),
    )
    .await;
    eprintln!(
        "cleared: icon={} color={}",
        cleared["project"]["icon"], cleared["project"]["color"]
    );
    assert!(cleared["project"]["icon"].is_null() && cleared["project"]["color"].is_null());
    let dup = call(
        "projects.create",
        json!({ "name": "dup", "folders": [folder], "primary_path": folder, "use": false }),
    )
    .await;
    eprintln!("duplicate: {dup}");
    eprintln!(
        "delete: {}",
        call("projects.delete", json!({ "id": id })).await
    );
    sup.shutdown();
}

/// How Hermes groups sessions in a git worktree (ADR 0010's lanes): a repo with a linked worktree beside
/// it, in a project whose folder is the repo itself, and in one whose folder holds both. Prints each
/// project's repos and lanes. Throwaway repos with made-up names only.
#[tokio::test]
#[ignore = "needs hermes, git and a prepared HERMES_HOME (TALARIA_TEST_HERMES_HOME)"]
async fn worktree_lanes_on_a_real_gateway() {
    let home = home();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("connected");
    let t = Duration::from_secs(60);
    let call = |m: &'static str, p: Value| {
        let rpc = rpc.clone();
        async move {
            match rpc.call_raw(m, p, t).await {
                Ok(v) => v,
                Err(e) => json!({ "rpc_error": e.to_string() }),
            }
        }
    };
    let git = |dir: &std::path::Path, args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        assert!(ok, "git {args:?} failed");
    };
    let base = std::env::temp_dir().join("talaria-live-worktrees");
    let _ = std::fs::remove_dir_all(&base);
    // Shape A: the project folder is the repo; the worktree sits beside it, outside the project.
    // Shape B: the project folder holds the repo and its worktree.
    let a_parent = base.join("a");
    let b_parent = base.join("b");
    let mut ids = Vec::new();
    let mut cwds = Vec::new();
    for (parent, folder_is_repo, name) in
        [(&a_parent, true, "Kraft A"), (&b_parent, false, "Kraft B")]
    {
        let repo = parent.join("kraft");
        let wt = parent.join("kraft-feature");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        git(
            &repo,
            &[
                "-c",
                "user.name=demo",
                "-c",
                "user.email=demo@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "init",
            ],
        );
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "feature",
                wt.to_str().unwrap(),
            ],
        );
        // A second worktree, whose session is left empty: is a session with nothing sent listed?
        let quiet = parent.join("kraft-quiet");
        git(
            &repo,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "quiet",
                quiet.to_str().unwrap(),
            ],
        );
        let folder = if folder_is_repo {
            repo.as_path()
        } else {
            parent.as_path()
        };
        let made = call(
            "projects.create",
            json!({ "name": name, "folders": [folder.to_string_lossy()], "use": false }),
        )
        .await;
        let id = made["project"]["id"]
            .as_str()
            .or(made["id"].as_str())
            .unwrap_or_default()
            .to_owned();
        eprintln!(
            "{name}: project {}",
            if id.is_empty() {
                made.to_string()
            } else {
                "created".into()
            }
        );
        if folder_is_repo {
            // Shape A: does attaching the worktree as a project folder bring it in?
            let added = call(
                "projects.add_folder",
                json!({ "id": id, "path": wt.to_string_lossy() }),
            )
            .await;
            eprintln!(
                "{name}: add_folder(worktree) {}",
                if added.get("rpc_error").is_some() {
                    added.to_string()
                } else {
                    "ok".into()
                }
            );
        }
        let made = call(
            "session.create",
            json!({ "cwd": quiet.to_string_lossy(), "cwd_explicit": true }),
        )
        .await;
        eprintln!(
            "{name} quiet: session {}",
            if made.is_null() {
                "missing"
            } else {
                "created (left empty)"
            }
        );
        ids.push((name, id));
        cwds.push((
            name,
            repo.to_string_lossy().into_owned(),
            wt.to_string_lossy().into_owned(),
        ));
    }
    for (name, repo, wt) in &cwds {
        for (which, cwd) in [("main", repo), ("worktree", wt)] {
            let made = call(
                "session.create",
                json!({ "cwd": cwd, "cwd_explicit": true }),
            )
            .await;
            let sid = made["session_id"]
                .as_str()
                .or(made["ref"]["session_id"].as_str())
                .unwrap_or_default()
                .to_owned();
            eprintln!(
                "{name} {which}: session {}",
                if sid.is_empty() { "missing" } else { "created" }
            );
            let _ = call(
                "prompt.submit",
                json!({ "session_id": sid, "input_id": format!("wt-{name}-{which}"), "text": "hello lane" }),
            )
            .await;
        }
        eprintln!(
            "{name} for_cwd(worktree): {}",
            call("projects.for_cwd", json!({ "cwd": wt })).await
        );
    }
    tokio::time::sleep(Duration::from_secs(5)).await;
    let short = |p: &Value| {
        let s = p.as_str().unwrap_or("null");
        s.rsplit_once("talaria-live-worktrees")
            .map_or(s.to_owned(), |(_, t)| format!("…{t}"))
    };
    for (name, id) in &ids {
        let ps = call("projects.project_sessions", json!({ "project_id": id })).await;
        let proj = &ps["project"];
        eprintln!("{name}: sessionCount={}", proj["sessionCount"]);
        for r in proj["repos"].as_array().into_iter().flatten() {
            eprintln!("  repo label={} path={}", r["label"], short(&r["path"]));
            for l in r["groups"].as_array().into_iter().flatten() {
                eprintln!(
                    "    lane label={} path={} main={} git={} sessions={}",
                    l["label"],
                    short(&l["path"]),
                    l["isMain"],
                    l["isGit"],
                    l["sessions"].as_array().map_or(0, Vec::len)
                );
            }
        }
        if proj.is_null() {
            eprintln!("  answer: {ps}");
        }
    }
    for (_, id) in &ids {
        let _ = call("projects.delete", json!({ "id": id })).await;
    }
    sup.shutdown();
}

/// The Providers screen's calls: the full inventory, saving a made-up key for an API-key provider,
/// and disconnecting it again. Writes `providers_*.json` (models trimmed). The key lands only in the
/// throwaway home's `.env`.
#[tokio::test]
#[ignore = "needs hermes and a prepared temp HERMES_HOME"]
async fn providers_on_a_real_gateway() {
    let home = home();
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rpc = sup.rpc().expect("rpc");
    let t = Duration::from_secs(60);
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/live");
    let trim = |mut v: Value| {
        // A provider signed in from this Mac's own credentials (Bedrock reads the AWS profile, not
        // HERMES_HOME) would put the user's real access in a public fixture.
        if let Some(ps) = v["providers"].as_array_mut() {
            ps.retain(|p| p["slug"] != "bedrock");
        }
        if let Some(ps) = v["providers"].as_array_mut() {
            for p in ps {
                if let Some(ms) = p["models"].as_array_mut() {
                    ms.truncate(3);
                }
            }
        }
        if let Some(ms) = v
            .get_mut("provider")
            .and_then(|p| p.get_mut("models"))
            .and_then(Value::as_array_mut)
        {
            ms.truncate(3);
        }
        v
    };
    let all = rpc
        .call_raw("model.options", json!({ "include_unconfigured": true }), t)
        .await
        .expect("model.options");
    let all = trim(all);
    std::fs::write(
        fixtures.join("providers_all.json"),
        serde_json::to_string_pretty(&all).unwrap(),
    )
    .unwrap();
    for p in all["providers"].as_array().unwrap() {
        eprintln!(
            "{:<22} auth={:<10} authed={:<5} user={:<5} current={:<5} key_env={} models={}",
            p["slug"].as_str().unwrap_or(""),
            p["auth_type"].as_str().unwrap_or("-"),
            p["authenticated"],
            p["is_user_defined"],
            p["is_current"],
            p["key_env"].as_str().unwrap_or("-"),
            p["total_models"]
        );
    }
    let slug = all["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["auth_type"] == "api_key" && p["authenticated"] != true)
        .and_then(|p| p["slug"].as_str())
        .expect("an API-key provider not connected")
        .to_owned();
    let saved = rpc
        .call_raw(
            "model.save_key",
            json!({ "slug": slug, "api_key": "made-up-test-key" }),
            t,
        )
        .await
        .expect("model.save_key");
    let saved = trim(saved);
    eprintln!(
        "saved {slug}: authenticated={}",
        saved["provider"]["authenticated"]
    );
    std::fs::write(
        fixtures.join("providers_save_key.json"),
        serde_json::to_string_pretty(&saved).unwrap(),
    )
    .unwrap();
    let gone = rpc
        .call_raw("model.disconnect", json!({ "slug": slug }), t)
        .await
        .expect("model.disconnect");
    eprintln!("disconnect: {gone}");
    std::fs::write(
        fixtures.join("providers_disconnect.json"),
        serde_json::to_string_pretty(&gone).unwrap(),
    )
    .unwrap();
    let again = rpc
        .call_raw("model.disconnect", json!({ "slug": slug }), t)
        .await;
    eprintln!("disconnect again: {:?}", again.err().map(|e| e.to_string()));
    let bad = rpc
        .call_raw(
            "model.save_key",
            json!({ "slug": "anthropic", "api_key": "x" }),
            t,
        )
        .await;
    eprintln!(
        "save_key on anthropic: {:?}",
        bad.map(|_| "ok").map_err(|e| e.to_string())
    );
}

/// A picture goes with the message only when `prompt.submit` names what `image.attach_bytes` staged;
/// the stored row then ends with its `@image:` line, which Talaria draws as the picture.
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME"]
async fn a_staged_image_goes_with_the_message() {
    use talaria_gateway::prompt::PromptImage;
    use talaria_protocol::{methods::ImageAttachBytes, types::ImageAttachBytesParams};
    let home = home();
    std::fs::write(
        home.join("config.yaml"),
        format!("model:\n  provider: custom\n  default: stub-model\n  base_url: http://127.0.0.1:{PORT}/v1\n  api_key: stub\n"),
    )
    .unwrap();
    let out = home.join("stub-request.json");
    let _ = std::fs::remove_file(&out);
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let mut stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .arg("plain")
        .env("STUB_REQUEST_OUT", &out)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("stub model");
    tokio::time::sleep(Duration::from_millis(500)).await;
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let sid = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    sup.open_session(&sid).await.expect("open");
    // A 1x1 PNG.
    let png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Wl2nL8AAAAASUVORK5CYII=";
    let staged = sup
        .call::<ImageAttachBytes>(&ImageAttachBytesParams {
            content_base64: Some(png.into()),
            data: None,
            ext: Some("png".into()),
            filename: Some("shot.png".into()),
            profile: None,
            session_id: sid.clone(),
        })
        .await
        .expect("attach_bytes");
    assert!(staged.attached);
    let path = staged.path.expect("staged path");
    let mut intent = PromptIntent::new(&sid, "what is in this picture?");
    intent.images.push(PromptImage {
        path: path.clone(),
        mime: staged.mime.clone(),
    });
    let first = talaria_gateway::prompt::submit(&sup, &intent).await;
    eprintln!("submit: {first:?}");
    let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
    while tokio::time::Instant::now() < deadline {
        match tokio::time::timeout(Duration::from_secs(60), rx.recv()).await {
            Ok(Some(Msg::Event { frame, .. })) if frame.kind == "message.complete" => break,
            Ok(Some(_)) => {}
            _ => break,
        }
    }
    let sent = std::fs::read_to_string(&out).expect("the stub got the turn");
    let snap = sup.open_session(&sid).await.expect("snapshot");
    let user_text: Vec<String> = snap
        .display_messages
        .iter()
        .flatten()
        .filter(|m| m.role == "user")
        .filter_map(|m| m.text.clone())
        .collect();
    eprintln!("model saw an image: {}", sent.contains("image"));
    eprintln!("stored user rows: {}", user_text.len());
    sup.shutdown();
    let _ = stub.kill().await;
    let _ = tokio::process::Command::new("hermes")
        .args(["gateway", "stop"])
        .env("HERMES_HOME", &home)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await;
    let name = std::path::Path::new(&path)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(
        sent.contains(&name),
        "the model's request names the staged image"
    );
    // A vision model gets the picture itself and the row ends with `@image:<path>`; this stub is not
    // one, so Hermes leads with a hint naming a copy. Either way the staged file's name is there.
    let last = user_text.last().expect("a stored user row");
    assert!(last.contains("what is in this picture?"));
    assert!(
        last.contains(&name),
        "the stored row names the staged image"
    );
}
