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
    // A path outside the API is refused before anything is sent.
    assert!(matches!(
        rest.get("/openapi.json").await,
        Err(RestError::Transport(_))
    ));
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
