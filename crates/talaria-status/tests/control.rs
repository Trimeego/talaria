use std::{os::unix::fs::PermissionsExt, path::PathBuf, time::Duration};

use serde_json::json;
use talaria_status::control::{request, serve_control, Call, Request};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::mpsc,
};

async fn start(name: &str) -> (mpsc::UnboundedReceiver<Call>, PathBuf) {
    start_with(name, Duration::from_secs(5)).await
}

async fn start_with(name: &str, patience: Duration) -> (mpsc::UnboundedReceiver<Call>, PathBuf) {
    let dir = std::env::temp_dir().join(format!("talaria-control-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("control.sock");
    let (tx, rx) = mpsc::unbounded_channel();
    let p = path.clone();
    tokio::spawn(async move { serve_control(&p, tx, patience).await });
    for _ in 0..100 {
        if UnixStream::connect(&path).await.is_ok() {
            return (rx, path);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("control socket did not start");
}

#[tokio::test]
async fn a_request_reaches_the_app_and_its_answer_comes_back() {
    let (mut app, path) = start("roundtrip").await;
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    tokio::spawn(async move {
        while let Some(call) = app.recv().await {
            let answer = match call.request {
                Request::Send { text, .. } => {
                    json!({ "ok": true, "message": format!("got {text}") })
                }
                _ => json!({ "ok": true }),
            };
            let _ = call.reply.send(answer);
        }
    });
    let r = request(
        &path,
        &Request::Send {
            text: "hello".into(),
            session_id: None,
            new: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(r["message"], "got hello");
}

#[tokio::test]
async fn bad_requests_are_refused_before_the_app_sees_them() {
    let (mut app, path) = start("refuse").await;
    for line in [
        "not json\n",
        "{\"op\":\"shell\",\"cmd\":\"rm -rf /\"}\n",
        "{\"op\":\"send\",\"text\":\"   \"}\n",
        "{\"op\":\"open\",\"session_id\":\"../x\"}\n",
    ] {
        let mut s = UnixStream::connect(&path).await.unwrap();
        s.write_all(line.as_bytes()).await.unwrap();
        let mut out = String::new();
        BufReader::new(s).read_line(&mut out).await.unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["ok"], false, "{line}");
    }
    assert!(app.try_recv().is_err(), "nothing reached the app");
}

#[tokio::test]
async fn an_app_that_does_not_answer_times_out_plainly() {
    let (_app, path) = start_with("silent", Duration::from_millis(300)).await;
    let r = tokio::time::timeout(Duration::from_secs(15), request(&path, &Request::Sessions))
        .await
        .expect("answered within the patience window")
        .unwrap();
    assert_eq!(r["ok"], false);
}
