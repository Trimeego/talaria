//! Rule 1 (ADR 0017): a missing or broken buddy is never noticed.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use serde_json::Value;
use talaria_buddy::{run, Client, Error, Scene};
use talaria_core::buddy::{Config, Doing, Link, Mood, Signal};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::watch,
};

#[derive(Clone, Copy, PartialEq)]
enum Manner {
    Well,
    Hangs,
    Drops,
    Errors,
    Garbage,
    TakenByAnother,
}

/// A stand-in device. Returns its URL and the messages it was sent.
async fn device(manner: Manner) -> (String, Arc<Mutex<Vec<Value>>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let got: Arc<Mutex<Vec<Value>>> = Default::default();
    let seen = got.clone();
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            let seen = seen.clone();
            tokio::spawn(async move {
                let mut text = String::new();
                let mut buf = [0; 4096];
                loop {
                    let n = s.read(&mut buf).await.unwrap_or(0);
                    if n == 0 {
                        return;
                    }
                    text.push_str(&String::from_utf8_lossy(&buf[..n]));
                    let Some((head, body)) = text.split_once("\r\n\r\n") else {
                        continue;
                    };
                    let len = head
                        .lines()
                        .find_map(|l| {
                            l.to_lowercase()
                                .strip_prefix("content-length: ")?
                                .parse()
                                .ok()
                        })
                        .unwrap_or(0);
                    if body.len() >= len {
                        break;
                    }
                }
                let (head, body) = text.split_once("\r\n\r\n").unwrap();
                if head.starts_with("POST") {
                    seen.lock()
                        .unwrap()
                        .push(serde_json::from_str(body).unwrap());
                }
                let reply = match manner {
                    Manner::Hangs => return tokio::time::sleep(Duration::from_secs(60)).await,
                    Manner::Drops => return,
                    Manner::Errors => ("500 Oops", "{}"),
                    Manner::Garbage => ("200 OK", "<html>"),
                    Manner::TakenByAnother => (
                        "200 OK",
                        r#"{"caller":"Kitchen timer","state":"happy","asleep":false}"#,
                    ),
                    Manner::Well => ("200 OK", r#"{"caller":"","state":"neutral"}"#),
                };
                let out = format!(
                    "HTTP/1.1 {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    reply.0,
                    reply.1.len(),
                    reply.1
                );
                let _ = s.write_all(out.as_bytes()).await;
            });
        }
    });
    (url, got)
}

fn scene(url: &str, doing: Doing) -> Scene {
    Scene {
        config: Arc::new(Config {
            url: Some(url.to_owned()),
            ..Config::default()
        }),
        signals: vec![Signal {
            key: "t:a".into(),
            character: "cat".into(),
            doing,
            failures: 0,
            seen: false,
            on_screen: false,
        }],
        introduce: None,
        trial: None,
    }
}

/// Runs the task against a device, changing the scene all the while as streamed text does.
async fn drive(url: &str, doing: Doing, time: Duration) -> Vec<Link> {
    let (tx, rx) = watch::channel(Scene::default());
    let links: Arc<Mutex<Vec<Link>>> = Default::default();
    let l = links.clone();
    let task = tokio::spawn(run(rx, move |s| l.lock().unwrap().push(s)));
    let end = tokio::time::Instant::now() + time;
    let mut slowest = Duration::ZERO;
    while tokio::time::Instant::now() < end {
        let began = std::time::Instant::now();
        tx.send_replace(scene(url, doing)); // what the UI thread does
        slowest = slowest.max(began.elapsed());
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(
        slowest < Duration::from_millis(50),
        "the UI waited {slowest:?}"
    );
    assert!(!task.is_finished(), "the task lives on");
    drop(tx);
    let got = links.lock().unwrap().clone();
    got
}

const WORK: Doing = Doing::Work(Mood::Writing);
const SHORT: Duration = Duration::from_millis(700);

#[tokio::test]
async fn a_face_is_sent_once_however_often_the_scene_changes() {
    let (url, got) = device(Manner::Well).await;
    assert_eq!(drive(&url, WORK, SHORT).await, [Link::Connected]);
    let got = got.lock().unwrap();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0]["character"], "cat");
    assert_eq!(got[0]["state"], "focused");
}

#[tokio::test]
async fn nothing_registered_means_nothing_happens() {
    let (tx, rx) = watch::channel(Scene::default());
    let task = tokio::spawn(run(rx, |_| panic!("nothing to tell")));
    tokio::time::sleep(Duration::from_millis(50)).await;
    tx.send_replace(Scene::default());
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!task.is_finished());
}

#[tokio::test]
async fn an_absent_or_broken_device_is_tried_once_and_left_for_a_while() {
    assert_eq!(
        drive("http://127.0.0.1:9", WORK, SHORT).await,
        [Link::Unreachable]
    );
    for m in [Manner::Drops, Manner::Errors, Manner::Garbage] {
        let (url, got) = device(m).await;
        assert_eq!(
            drive(&url, Doing::NeedsYou(Mood::Approval), SHORT).await,
            [Link::Unreachable]
        );
        assert_eq!(got.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_hanging_device_holds_up_nobody() {
    let (url, got) = device(Manner::Hangs).await;
    let links = drive(
        &url,
        Doing::NeedsYou(Mood::Approval),
        Duration::from_secs(6),
    )
    .await;
    assert_eq!(links, [Link::Unreachable]);
    assert_eq!(got.lock().unwrap().len(), 1, "nothing piles up");
}

#[tokio::test]
async fn another_program_keeps_the_display_unless_the_user_is_needed() {
    let (url, got) = device(Manner::TakenByAnother).await;
    drive(&url, WORK, SHORT).await;
    assert!(got.lock().unwrap().is_empty());
    drive(&url, Doing::NeedsYou(Mood::Approval), SHORT).await;
    assert_eq!(got.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn connecting_to_something_else_says_so() {
    let (url, _) = device(Manner::Well).await;
    assert_eq!(Client::new(&url).characters().await, Err(Error::NotABuddy));
    let c = Client::new("http://127.0.0.1:9");
    assert_eq!(c.characters().await, Err(Error::Unreachable));
}
