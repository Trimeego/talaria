use std::{
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use talaria_status::{cli, serve, Hub, Item, State};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

fn temp_socket(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("talaria-status-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir.join("status.sock")
}

fn item(id: &str, state: State) -> Item {
    Item {
        session_id: id.into(),
        title: format!("title {id}"),
        state,
    }
}

async fn start(name: &str) -> (Arc<Hub>, PathBuf) {
    let hub = Arc::new(Hub::new());
    let path = temp_socket(name);
    let (h, p) = (hub.clone(), path.clone());
    tokio::spawn(async move { serve(h, &p).await });
    for _ in 0..100 {
        if UnixStream::connect(&path).await.is_ok() {
            return (hub, path);
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("server did not start");
}

async fn next(lines: &mut tokio::io::Lines<BufReader<UnixStream>>) -> String {
    tokio::time::timeout(Duration::from_secs(2), lines.next_line())
        .await
        .expect("no line within 2 s")
        .unwrap()
        .expect("socket closed")
}

async fn ask(path: &PathBuf, req: &str) -> Vec<String> {
    let mut s = UnixStream::connect(path).await.unwrap();
    s.write_all(req.as_bytes()).await.unwrap();
    let mut lines = BufReader::new(s).lines();
    let mut out = Vec::new();
    while let Some(l) = lines.next_line().await.unwrap() {
        out.push(l);
    }
    out
}

#[tokio::test]
async fn the_socket_and_its_folder_are_owner_only() {
    let (_hub, path) = start("perms").await;
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(path.parent().unwrap()), 0o700);
}

#[tokio::test]
async fn snapshot_lists_records_then_the_aggregate_and_closes() {
    let (hub, path) = start("snap").await;
    hub.publish(
        "default",
        &[item("a", State::Working), item("b", State::NeedsInput)],
    );
    let lines = ask(&path, "{\"op\":\"snapshot\"}\n").await;
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(lines[2], r#"{"v":1,"aggregate":"needs_input"}"#);
    let (agg, recs) = cli::snapshot(&path).await.unwrap();
    assert_eq!(agg, State::NeedsInput);
    assert_eq!(recs.len(), 2);
}

#[tokio::test]
async fn subscribe_sends_the_snapshot_then_each_change_once() {
    let (hub, path) = start("sub").await;
    hub.publish("default", &[item("a", State::Idle)]);
    let mut s = UnixStream::connect(&path).await.unwrap();
    s.write_all(b"{\"op\":\"subscribe\"}\n").await.unwrap();
    let mut lines = BufReader::new(s).lines();
    assert!(next(&mut lines).await.contains(r#""session_id":"a""#));
    assert_eq!(next(&mut lines).await, r#"{"v":1,"aggregate":"idle"}"#);
    hub.publish("default", &[item("a", State::Working)]);
    assert!(next(&mut lines).await.contains(r#""state":"working""#));
    assert_eq!(next(&mut lines).await, r#"{"v":1,"aggregate":"working"}"#);
    // An unchanged republish says nothing; the next real change is the next line.
    hub.publish("default", &[item("a", State::Working)]);
    hub.publish("default", &[item("a", State::Idle)]);
    assert!(next(&mut lines).await.contains(r#""state":"idle""#));
}

#[tokio::test]
async fn a_bad_request_gets_an_error_line_not_data() {
    let (hub, path) = start("bad").await;
    hub.publish("default", &[item("a", State::Idle)]);
    for req in ["hello\n", "{\"op\":\"transcript\"}\n", "{}\n"] {
        let lines = ask(&path, req).await;
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].contains("error") && !lines[0].contains("title"),
            "{lines:?}"
        );
    }
}

#[tokio::test]
async fn a_stale_socket_is_replaced_and_a_live_one_is_not() {
    let path = temp_socket("stale");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    // A socket file nobody listens on, as a crash leaves behind.
    drop(std::os::unix::net::UnixListener::bind(&path).unwrap());
    assert!(path.exists());
    let hub = Arc::new(Hub::new());
    let (h, p) = (hub.clone(), path.clone());
    tokio::spawn(async move { serve(h, &p).await });
    for _ in 0..100 {
        if UnixStream::connect(&path).await.is_ok() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        UnixStream::connect(&path).await.is_ok(),
        "stale socket was not replaced"
    );
    // A second server on the same path refuses rather than taking it over.
    let err = serve(Arc::new(Hub::new()), &path).await.unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::AddrInUse);
}

#[tokio::test]
async fn a_change_reaches_a_subscriber_well_inside_250_ms() {
    let (hub, path) = start("fast").await;
    let mut s = UnixStream::connect(&path).await.unwrap();
    s.write_all(b"{\"op\":\"subscribe\"}\n").await.unwrap();
    let mut lines = BufReader::new(s).lines();
    lines.next_line().await.unwrap(); // the empty snapshot's aggregate
    for state in [State::Working, State::NeedsInput, State::Idle] {
        let t = Instant::now();
        hub.publish("default", &[item("a", state)]);
        let rec = lines.next_line().await.unwrap().unwrap();
        assert!(rec.contains(state.as_str()), "{rec}");
        assert!(
            t.elapsed() < Duration::from_millis(250),
            "{:?}",
            t.elapsed()
        );
        lines.next_line().await.unwrap(); // the aggregate that goes with it
    }
}
