//! The talaria-artifacts Hermes plugin against a real gateway (ADR 0016), in a throwaway home.
//!
//! Prepare once: `HERMES_HOME=<tmp> hermes pm repair`, copy `hermes-plugin/talaria-artifacts` into
//! `<tmp>/plugins/`, `HERMES_HOME=<tmp> hermes plugins enable talaria-artifacts`, and point the home's
//! model at the stub (`provider: custom`, `base_url: http://127.0.0.1:18766/v1`). Then:
//! `TALARIA_TEST_HERMES_HOME=<tmp> cargo test -p talaria-gateway --test live_artifacts -- --ignored`

use std::{
    path::PathBuf,
    process::Stdio,
    time::{Duration, Instant},
};

use serde_json::{json, Value};
use talaria_gateway::{
    artifacts,
    attach::LocalAttacher,
    connector::WsConnector,
    prompt::PromptIntent,
    supervisor::{ConnState, Msg, Supervisor, SupervisorConfig},
};
use talaria_protocol::{methods::SessionCreate, types::CanonicalCreateParams};

const PORT: u16 = 18766;

fn home() -> PathBuf {
    let home = std::env::var_os("TALARIA_TEST_HERMES_HOME")
        .map(PathBuf::from)
        .expect("set TALARIA_TEST_HERMES_HOME to a prepared temp HERMES_HOME");
    assert!(
        !home.starts_with(std::env::var("HOME").unwrap() + "/.hermes"),
        "refusing to use the real Hermes home"
    );
    let cfg = std::fs::read_to_string(home.join("config.yaml")).unwrap_or_default();
    assert!(
        cfg.contains(&format!("127.0.0.1:{PORT}")) && cfg.contains("talaria-artifacts"),
        "the home needs the stub model on port {PORT} and the plugin enabled (see the file's header)"
    );
    home
}

fn hermes(home: &PathBuf, args: &[&str]) -> String {
    let out = std::process::Command::new("hermes")
        .args(args)
        .env("HERMES_HOME", home)
        .output()
        .expect("hermes");
    assert!(out.status.success(), "hermes {args:?} failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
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

#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME with the plugin"]
async fn a_session_makes_an_artifact_and_talaria_reads_it_back() {
    let home = home();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let _stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .arg("artifacts")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("stub model");
    tokio::time::sleep(Duration::from_millis(500)).await;

    // A big page made from the command line, as a script or Claude Code would.
    let big = std::env::temp_dir().join(format!("talaria-big-{}.html", std::process::id()));
    let filler = "<p>0123456789abcdef</p>\n".repeat(5 * 1024 * 1024 / 24);
    std::fs::write(&big, format!("<!doctype html><title>big</title>{filler}")).unwrap();
    let line = hermes(
        &home,
        &[
            "artifacts",
            "create",
            "--title",
            "Big page",
            "--file",
            big.to_str().unwrap(),
            "--json",
        ],
    );
    let _ = std::fs::remove_file(&big);
    let big_id = serde_json::from_str::<Value>(line.trim()).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;

    let listed = artifacts::list(&sup, 0).await.expect("list");
    assert!(listed.artifacts.iter().any(|a| a.id == big_id));
    let t = Instant::now();
    let got = artifacts::get(&sup, &big_id, None).await.expect("get big");
    let took = t.elapsed();
    match got.body {
        artifacts::Body::Text(s) => assert!(s.len() > 5_000_000, "{} bytes", s.len()),
        other => panic!("expected text, got {other:?}"),
    }
    eprintln!("a 5 MB page came back in {took:?}");

    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let snap = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("session.create");
    let sid = snap.session_id.clone();
    sup.open_session(&sid).await.expect("open");
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&sid, "make me a board")).await;
    let (mut tool_seen, mut done) = (false, false);
    let mut completes: Vec<Value> = Vec::new();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(90);
    while tokio::time::Instant::now() < deadline && !done {
        let Ok(Some(msg)) = tokio::time::timeout(Duration::from_secs(60), rx.recv()).await else {
            panic!("no event for 60 s");
        };
        if let Msg::Event { frame, .. } = msg {
            tool_seen |= frame.payload.to_string().contains("artifact_create");
            if frame.kind == "tool.complete" {
                completes.push(frame.payload.clone());
            }
            done |= frame.kind == "message.complete";
        }
    }
    assert!(done, "the turn did not finish");
    assert!(tool_seen, "no artifact_create tool row");

    let after = artifacts::list(&sup, listed.revision)
        .await
        .expect("list since");
    let made = after
        .artifacts
        .iter()
        .find(|a| a.title == "Stub board")
        .expect("the session's artifact");
    assert_eq!(made.kind, artifacts::Kind::Html);
    assert_eq!(made.session_id, sid);
    let got = artifacts::get(&sup, &made.id, None).await.expect("get");
    assert_eq!(got.data, Some(json!({ "n": 1 })));

    // The transcript's Open card reads the tool row's output as Talaria does (`result_text`, else
    // `result`): live, and from the stored rows a resume brings back.
    assert!(
        completes.iter().any(|p| {
            let out = p
                .get("result_text")
                .or_else(|| p.get("result"))
                .cloned()
                .unwrap_or(Value::Null);
            names_artifact(&out, &made.id)
        }),
        "no tool.complete carried the artifact's id where Talaria reads it"
    );
    let resumed = sup
        .call::<talaria_protocol::methods::SessionResume>(
            &serde_json::from_value(json!({ "session_id": sid, "display_projection": true }))
                .unwrap(),
        )
        .await
        .expect("resume");
    assert!(
        names_artifact(&serde_json::to_value(&resumed).unwrap(), &made.id),
        "the stored rows lost the tool's result"
    );

    // A PDF made from the command line comes back as bytes.
    let pdf = std::env::temp_dir().join(format!("talaria-doc-{}.pdf", std::process::id()));
    std::fs::write(
        &pdf,
        b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n",
    )
    .unwrap();
    let line = hermes(
        &home,
        &[
            "artifacts",
            "create",
            "--title",
            "Doc",
            "--file",
            pdf.to_str().unwrap(),
            "--json",
        ],
    );
    let _ = std::fs::remove_file(&pdf);
    let pdf_id = serde_json::from_str::<Value>(line.trim()).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let doc = artifacts::get(&sup, &pdf_id, None).await.expect("get pdf");
    assert_eq!(doc.artifact.kind, artifacts::Kind::Pdf);
    assert!(matches!(&doc.body, artifacts::Body::Pdf(b) if b.starts_with(b"%PDF-")));
    artifacts::delete(&sup, &pdf_id).await.expect("delete pdf");

    let pinned = artifacts::set_pinned(&sup, &made.id, true)
        .await
        .expect("pin");
    assert!(pinned.pinned);
    artifacts::delete(&sup, &big_id).await.expect("delete");
    let gone = artifacts::list(&sup, after.revision).await.expect("list");
    assert!(gone.artifacts.iter().any(|a| a.id == big_id && a.deleted));
}

/// A plugin enabled from the command line reaches a gateway that is already running, so Talaria's
/// install flow is Hermes's own command in a terminal, then the next list.
#[tokio::test]
#[ignore = "needs hermes and a prepared temp HERMES_HOME with the plugin"]
async fn enabling_the_plugin_while_the_gateway_runs() {
    let home = home();
    hermes(&home, &["plugins", "disable", "talaria-artifacts"]);
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let off = artifacts::list(&sup, 0).await;
    eprintln!("disabled at start: {off:?}");
    hermes(&home, &["plugins", "enable", "talaria-artifacts"]);
    tokio::time::sleep(Duration::from_secs(2)).await;
    let cli = artifacts::list(&sup, 0).await.map(|c| c.revision);
    eprintln!("after the command line enabled it: {cli:?}");
    assert!(off == Err(artifacts::ArtifactError::NotInstalled));
    assert!(
        cli.is_ok(),
        "a running gateway did not pick up the enabled plugin"
    );
}

/// Phase 3: a scheduled task refreshes an artifact's data. The task is added and run over the
/// dashboard REST API, as Talaria's Keep Updated… does, and the run calls `artifact_set_data`.
#[tokio::test]
#[ignore = "needs hermes, python3 and a prepared temp HERMES_HOME with the plugin"]
async fn a_scheduled_task_refreshes_an_artifacts_data() {
    use std::sync::Arc;
    use talaria_gateway::rest::{Rest, Tickets};
    let home = home();
    let page = std::env::temp_dir().join(format!("talaria-board-{}.html", std::process::id()));
    std::fs::write(&page, "<!doctype html><title>board</title><p id=n></p>").unwrap();
    let data = std::env::temp_dir().join(format!("talaria-board-{}.json", std::process::id()));
    std::fs::write(&data, "{\"n\": 0}").unwrap();
    let line = hermes(
        &home,
        &[
            "artifacts",
            "create",
            "--title",
            "Task board",
            "--file",
            page.to_str().unwrap(),
            "--data",
            data.to_str().unwrap(),
            "--json",
        ],
    );
    let _ = (std::fs::remove_file(&page), std::fs::remove_file(&data));
    let id = serde_json::from_str::<Value>(line.trim()).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let _stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .arg(format!("set-data:{id}"))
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
    // The tickets helper runs `hermes gateway tickets --serve`, which must see the same home.
    // SAFETY: set before the tickets process starts; the test's threads do not read it.
    unsafe { std::env::set_var("HERMES_HOME", &home) };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let before = artifacts::get(&sup, &id, None).await.expect("get");
    assert_eq!(before.data, Some(json!({ "n": 0 })));

    let url = sup.gateway_url().expect("gateway url");
    let rest = Rest::new(&url, "default", Arc::new(Tickets::local(None).unwrap())).unwrap();
    let body = json!({ "name": "Refresh Task board", "schedule": "0 8 * * *", "deliver": "local",
                       "prompt": talaria_core_free_prompt(&id) });
    let made = rest
        .send("POST", "/api/cron/jobs", Some(&body))
        .await
        .expect("add task");
    let job = made["id"]
        .as_str()
        .or_else(|| made["job"]["id"].as_str())
        .expect("job id")
        .to_owned();
    let ran = rest
        .send_within(
            "POST",
            &format!("/api/cron/jobs/{job}/trigger"),
            None,
            Duration::from_secs(180),
        )
        .await;
    let _ = rest
        .send("DELETE", &format!("/api/cron/jobs/{job}"), None)
        .await;
    ran.expect("trigger");

    let after = artifacts::get(&sup, &id, None).await.expect("get after");
    let n = after
        .data
        .as_ref()
        .and_then(|d| d["n"].as_i64())
        .unwrap_or(0);
    assert!(n > 0, "the run did not set the data");
    assert!(after.data_version > before.data_version);
    artifacts::delete(&sup, &id).await.expect("delete");
}

/// What Keep Updated… asks for (kept free of talaria-core, which this crate does not depend on).
fn talaria_core_free_prompt(id: &str) -> String {
    format!("Refresh the data of artifact {id} with artifact_set_data. Do not change the page.")
}

/// Whether a value holds the plugin's answer naming `id` (`{"ok": true, "id": …}`), as JSON text or
/// an object, anywhere inside it.
fn names_artifact(v: &Value, id: &str) -> bool {
    match v {
        Value::String(s) => serde_json::from_str::<Value>(s.trim())
            .is_ok_and(|inner| inner.is_object() && names_artifact(&inner, id)),
        Value::Object(o) => {
            (o.get("ok") == Some(&json!(true)) && o.get("id").and_then(Value::as_str) == Some(id))
                || o.values().any(|x| names_artifact(x, id))
        }
        Value::Array(a) => a.iter().any(|x| names_artifact(x, id)),
        _ => false,
    }
}

/// Talaria installs the plugin and keeps it current through Hermes's dashboard API (ADR 0016
/// amendment): an install from a source, then an update after the source moved on, reach the running
/// gateway with no restart. A local git repository stands in for GitHub.
#[tokio::test]
#[ignore = "needs hermes, git and a prepared temp HERMES_HOME with the plugin"]
async fn talaria_installs_and_updates_the_plugin_through_hermes() {
    use std::sync::Arc;
    use talaria_gateway::rest::{Rest, Tickets};
    let home = home();
    let src =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../hermes-plugin/talaria-artifacts");
    let repo = std::env::temp_dir().join(format!("talaria-plugin-src-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    for name in [
        "__init__.py",
        "cli.py",
        "guide.py",
        "store.py",
        "talaria_manual.py",
        "talaria_manual.json",
        "plugin.yaml",
    ] {
        std::fs::copy(src.join(name), repo.join(name)).unwrap();
    }
    let set_version = |v: &str| {
        let y = std::fs::read_to_string(repo.join("plugin.yaml")).unwrap();
        let y: String = y
            .lines()
            .map(|l| {
                if l.starts_with("version:") {
                    format!("version: {v}")
                } else {
                    l.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(repo.join("plugin.yaml"), y + "\n").unwrap();
    };
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(&repo)
            .output()
            .expect("git")
            .status
            .success();
        assert!(ok, "git {args:?}");
    };
    set_version("0.1.0");
    git(&["init", "-q"]);
    git(&["add", "-A"]);
    git(&["commit", "-qm", "v0.1.0"]);
    // The home's copied-in plugin makes way for an installed one.
    let _ = std::process::Command::new("hermes")
        .args(["plugins", "remove", "talaria-artifacts"])
        .env("HERMES_HOME", &home)
        .output();

    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    // SAFETY: set before the tickets process starts; the test's threads do not read it.
    unsafe { std::env::set_var("HERMES_HOME", &home) };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let url = sup.gateway_url().expect("gateway url");
    let rest = Rest::new(&url, "default", Arc::new(Tickets::local(None).unwrap())).unwrap();
    let version = |c: &artifacts::Changes| c.plugin_version.clone();

    let source = format!("file://{}", repo.display());
    let installed = rest
        .send_within(
            "POST",
            "/api/dashboard/agent-plugins/install",
            Some(&json!({ "identifier": source, "enable": true })),
            Duration::from_secs(180),
        )
        .await
        .expect("install");
    eprintln!(
        "install: ok={} warnings={}",
        installed["ok"],
        installed["warnings"].as_array().map_or(0, Vec::len)
    );
    assert_eq!(
        installed["ok"],
        json!(true),
        "install refused: {}",
        installed["error"]
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let listed = loop {
        match artifacts::list(&sup, 0).await {
            Ok(c) => break c,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(500)).await
            }
            Err(e) => panic!("plugin not reachable after install: {e}"),
        }
    };
    assert_eq!(version(&listed).as_deref(), Some("0.1.0"));

    set_version("0.2.0");
    git(&["commit", "-qam", "v0.2.0"]);
    let updated = rest
        .send_within(
            "POST",
            "/api/dashboard/agent-plugins/talaria-artifacts/update",
            Some(&json!({})),
            Duration::from_secs(180),
        )
        .await
        .expect("update");
    eprintln!(
        "update: ok={} unchanged={} gateway_reloaded={} restart_required={}",
        updated["ok"],
        updated["unchanged"],
        updated["gateway_reloaded"],
        updated["restart_required"]
    );
    assert_eq!(
        updated["ok"],
        json!(true),
        "update refused: {}",
        updated["error"]
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let v = artifacts::list(&sup, 0)
            .await
            .ok()
            .and_then(|c| version(&c));
        if v.as_deref() == Some("0.2.0") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the running gateway still reports {v:?}"
        );
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let _ = std::fs::remove_dir_all(&repo);
}

/// The path real users take: install from the GitHub subfolder URL Talaria uses (no `.git` in the
/// installed copy, so Hermes's update re-clones from the recorded source), then an unattended update.
/// Needs the network. `TALARIA_TEST_EXPECT_VERSION=<v>` also checks the version after the update, and
/// `TALARIA_TEST_FROM_REF=<commit>` installs an older plugin first.
#[tokio::test]
#[ignore = "needs hermes, the network and a prepared temp HERMES_HOME"]
async fn the_github_install_updates_unattended() {
    use std::sync::Arc;
    use talaria_gateway::rest::{Rest, Tickets};
    const SOURCE: &str =
        "https://github.com/Trimeego/talaria/tree/main/hermes-plugin/talaria-artifacts";
    let home = home();
    // `TALARIA_TEST_KEEP_INSTALL=1`: update the copy already installed (one rolled back by hand to an
    // older plugin and revision, as an existing user has) instead of installing first.
    let keep = std::env::var_os("TALARIA_TEST_KEEP_INSTALL").is_some();
    if !keep {
        let _ = std::process::Command::new("hermes")
            .args(["plugins", "remove", "talaria-artifacts"])
            .env("HERMES_HOME", &home)
            .output();
    }
    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    // SAFETY: set before the tickets process starts; the test's threads do not read it.
    unsafe { std::env::set_var("HERMES_HOME", &home) };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;
    let rest = Rest::new(
        &sup.gateway_url().unwrap(),
        "default",
        Arc::new(Tickets::local(None).unwrap()),
    )
    .unwrap();
    let installed = if keep {
        json!({ "ok": true })
    } else {
        rest.send_within(
            "POST",
            "/api/dashboard/agent-plugins/install",
            // `TALARIA_TEST_FROM_REF=<commit>`: start from an older plugin, as an existing user has.
            Some(&match std::env::var("TALARIA_TEST_FROM_REF") {
                Ok(r) => json!({ "identifier": SOURCE, "enable": true, "ref": r }),
                Err(_) => json!({ "identifier": SOURCE, "enable": true }),
            }),
            Duration::from_secs(240),
        )
        .await
        .expect("install")
    };
    assert_eq!(
        installed["ok"],
        json!(true),
        "install refused: {}",
        installed["error"]
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let first = loop {
        match artifacts::list(&sup, 0).await {
            Ok(c) => break c,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(500)).await
            }
            Err(e) => panic!("not reachable after install: {e}"),
        }
    };
    eprintln!("installed from GitHub, reports {:?}", first.plugin_version);
    let updated = rest
        .send_within(
            "POST",
            "/api/dashboard/agent-plugins/talaria-artifacts/update",
            Some(&json!({})),
            Duration::from_secs(240),
        )
        .await
        .expect("update");
    eprintln!(
        "update: ok={} unchanged={} scan_blocked={} consent_required={} gateway_reloaded={}",
        updated["ok"],
        updated["unchanged"],
        updated["scan_blocked"],
        updated["consent_required"],
        updated["gateway_reloaded"]
    );
    assert_eq!(
        updated["ok"],
        json!(true),
        "update refused: {}",
        updated["error"]
    );
    if let Ok(want) = std::env::var("TALARIA_TEST_EXPECT_VERSION") {
        let after = artifacts::list(&sup, 0).await.expect("list");
        assert_eq!(after.plugin_version.as_deref(), Some(want.as_str()));
    }
}

/// Home's + starts a session with no folder (`{}`): Hermes files it under its Home group, which is
/// what Talaria's Home card lists (ADR 0010 amendment).
#[tokio::test]
#[ignore = "needs hermes and a prepared temp HERMES_HOME"]
async fn a_session_with_no_folder_is_homes() {
    let home = home();
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let _stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .arg("artifacts")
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
    let id = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("create")
        .session_id;
    // Hermes lists a session once it has a message.
    sup.open_session(&id).await.expect("open");
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&id, "scratch")).await;
    tokio::time::sleep(Duration::from_secs(8)).await;
    let tree = sup
        .rpc()
        .unwrap()
        .call_raw(
            "projects.tree",
            json!({ "preview_limit": 50 }),
            Duration::from_secs(30),
        )
        .await
        .expect("tree");
    let (list, _) = talaria_core_free_parse(&tree);
    let home_ids = list
        .get(talaria_gateway_home())
        .cloned()
        .unwrap_or_default();
    eprintln!(
        "home group lists the new session: {}",
        home_ids.contains(&id)
    );
    assert!(
        home_ids.contains(&id),
        "the folderless session is not in Home"
    );
}

fn talaria_gateway_home() -> &'static str {
    "__no_project__"
}

/// Project id → session ids in its preview (this crate cannot use talaria-core's parser).
fn talaria_core_free_parse(v: &Value) -> (std::collections::HashMap<String, Vec<String>>, ()) {
    let mut out = std::collections::HashMap::new();
    for p in v["projects"].as_array().into_iter().flatten() {
        let ids = p["previewSessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| s["id"].as_str().map(str::to_owned))
            .chain(
                p["sessionIds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|s| s.as_str().map(str::to_owned)),
            )
            .collect();
        out.insert(p["id"].as_str().unwrap_or_default().to_owned(), ids);
    }
    (out, ())
}

/// Interactive artifacts (ADR 0016 amendment): the page's change saved as the user's over plugin RPC, what
/// an agent then sees and may not undo, the activity log, and the note every new session gets.
#[tokio::test]
#[ignore]
async fn interactive_artifacts_against_a_real_gateway() {
    let home = home();
    let seen = std::env::temp_dir().join(format!("talaria-system-{}.json", std::process::id()));
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/stub_llm.py");
    let _stub = tokio::process::Command::new("python3")
        .arg(script)
        .arg(PORT.to_string())
        .arg("artifacts")
        .env("STUB_SYSTEM_OUT", &seen)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("stub model");
    tokio::time::sleep(Duration::from_millis(500)).await;

    let dir = std::env::temp_dir().join(format!("talaria-todo-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (page, data) = (dir.join("todo.html"), dir.join("todo.json"));
    std::fs::write(&page, "<!doctype html><title>todo</title><p>x</p>").unwrap();
    std::fs::write(
        &data,
        r#"{"items":[{"id":"t1","done":false},{"id":"t2","done":false}]}"#,
    )
    .unwrap();
    let line = hermes(
        &home,
        &[
            "artifacts",
            "create",
            "--title",
            "Todo",
            "--file",
            page.to_str().unwrap(),
            "--data",
            data.to_str().unwrap(),
            "--json",
        ],
    );
    let id = serde_json::from_str::<Value>(line.trim()).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    let attacher = LocalAttacher {
        env: vec![("HERMES_HOME".into(), home.to_string_lossy().into_owned())],
        timeout: Duration::from_secs(90),
        ..LocalAttacher::default()
    };
    let (sup, mut rx) = Supervisor::spawn(WsConnector { attacher }, SupervisorConfig::default());
    wait_connected(&mut rx).await;

    // The page ticks t2: the person's change.
    let changes =
        json!([{ "op": "set", "path": ["items", { "id": "t2" }, "done"], "value": true }]);
    let (a, dv, after) = artifacts::patch_data(&sup, &id, &changes)
        .await
        .expect("patch");
    assert_eq!(dv, 2);
    assert_eq!(a.data_version, 2);
    assert_eq!(after.unwrap()["items"][1]["done"], json!(true));
    let bad = json!([{ "op": "set", "path": ["items", { "id": "nope" }, "done"], "value": true }]);
    assert!(matches!(
        artifacts::patch_data(&sup, &id, &bad).await,
        Err(artifacts::ArtifactError::Refused(_))
    ));

    // An agent sees it, and a whole replacement that ignores it is refused.
    let theirs: Value =
        serde_json::from_str(&hermes(&home, &["artifacts", "user-changes", &id])).unwrap();
    assert_eq!(theirs[0]["data_version"], json!(2));
    std::fs::write(&data, r#"{"items":[]}"#).unwrap();
    let out = std::process::Command::new("hermes")
        .args([
            "artifacts",
            "set-data",
            &id,
            "--file",
            data.to_str().unwrap(),
        ])
        .env("HERMES_HOME", &home)
        .output()
        .unwrap();
    assert!(
        !out.status.success(),
        "a replacement over the user's change must be refused"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("user_changes"));

    // Runs and changes show in the page version's activity.
    let fetched = artifacts::get(&sup, &id, None).await.unwrap();
    artifacts::record_run(&sup, &id, fetched.version, "draft-reply", "s_test")
        .await
        .expect("record_run");
    let act = artifacts::activity(&sup, &id, fetched.version)
        .await
        .expect("activity");
    assert_eq!(act.runs[0].action, "draft-reply");
    assert_eq!(act.changes[0].actor, "user");
    assert_eq!(act.changes.last().unwrap().actor, "cli");

    // A new session's prompt carries the note, and its tools include the new ones.
    let params: CanonicalCreateParams = serde_json::from_value(json!({})).unwrap();
    let snap = sup
        .call::<SessionCreate>(&params)
        .await
        .expect("session.create");
    sup.open_session(&snap.session_id).await.expect("open");
    talaria_gateway::prompt::submit(&sup, &PromptIntent::new(&snap.session_id, "hello")).await;
    let deadline = Instant::now() + Duration::from_secs(90);
    while !seen.exists() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    let got: Value =
        serde_json::from_str(&std::fs::read_to_string(&seen).expect("the stub saw a turn"))
            .unwrap();
    let _ = std::fs::remove_file(&seen);
    let _ = std::fs::remove_dir_all(&dir);
    let system = got["system"].as_str().unwrap();
    assert!(
        system.contains("Talaria artifacts:"),
        "the session note is missing; tools {:?}; system ends {:?}",
        got["tools"],
        &system[system.len().saturating_sub(1500)..]
    );
    let tools: Vec<&str> = got["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    // Hermes may list plugin tools directly or keep them behind its tool search (then only the note
    // tells the model they exist).
    let listed = ["artifact_patch_data", "artifact_guide", "artifact_read"]
        .iter()
        .all(|t| tools.contains(t));
    assert!(
        listed || tools.contains(&"tool_search"),
        "no way to reach the artifact tools: {tools:?}"
    );
    assert!(system.contains("artifact_guide"));
    // And what Talaria is, with its manual one tool away.
    assert!(system.contains("Talaria: the user runs Hermes with Talaria"));
    assert!(system.contains("talaria_guide"));
    assert!(
        tools.contains(&"talaria_guide") || tools.contains(&"tool_search"),
        "no way to reach the manual: {tools:?}"
    );
}
