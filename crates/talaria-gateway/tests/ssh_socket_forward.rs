//! The Unix socket forward Talaria on another Mac goes through (ADR 0020), with scripts/fake_ssh.py
//! standing in for ssh (the "remote" is this Mac): the remote home, a forward to a path with a space,
//! forwarding again over a stale one, and cancelling it. Needs python3.

use std::{path::PathBuf, time::Duration};

use talaria_gateway::ssh::{SshAttacher, SshHost};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
};

async fn ping(local: &str) -> std::io::Result<String> {
    let s = UnixStream::connect(local).await?;
    let (r, mut w) = s.into_split();
    w.write_all(b"ping\n").await?;
    let mut line = String::new();
    tokio::time::timeout(
        Duration::from_secs(5),
        BufReader::new(r).read_line(&mut line),
    )
    .await
    .map_err(|_| std::io::ErrorKind::TimedOut)??;
    Ok(line)
}

#[tokio::test]
async fn a_socket_forward_reaches_the_remote_socket_and_survives_a_stale_one() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    // Short: a Unix socket path must fit in 104 bytes.
    let dir = PathBuf::from(format!("/tmp/tg-fwd-{}", std::process::id()));
    let remote_dir = dir.join("Application Support");
    std::fs::create_dir_all(&remote_dir).unwrap();
    let remote = remote_dir.join("peer.sock");
    let listener = UnixListener::bind(&remote).unwrap();
    tokio::spawn(async move {
        while let Ok((s, _)) = listener.accept().await {
            tokio::spawn(async move {
                let (r, mut w) = s.into_split();
                let mut line = String::new();
                if BufReader::new(r).read_line(&mut line).await.is_ok() {
                    let _ = w.write_all(format!("pong {line}").as_bytes()).await;
                }
            });
        }
    });

    let mut attacher = SshAttacher::new(
        SshHost {
            name: "Lab box".into(),
            alias: "lab".into(),
            hermes: None,
            hermes_home: None,
            auto_connect: false,
        },
        dir.join("cm"),
    );
    std::fs::create_dir_all(dir.join("cm")).unwrap();
    attacher.ssh = root.join("scripts/fake_ssh.py");

    let home = attacher.remote_home().await.unwrap();
    assert_eq!(home, std::env::var("HOME").unwrap());

    let local = dir.join("pr").to_string_lossy().into_owned();
    let remote = remote.to_string_lossy().into_owned();
    attacher.forward_socket(&local, &remote).await.unwrap();
    assert_eq!(ping(&local).await.unwrap(), "pong ping\n");

    // As after a restart of the app: the forward is asked for again while one is open.
    attacher.forward_socket(&local, &remote).await.unwrap();
    assert_eq!(ping(&local).await.unwrap(), "pong ping\n");

    attacher.cancel_socket(&local, &remote).await;
    assert!(ping(&local).await.is_err(), "cancelled");
    attacher.disconnect().await;
    let _ = std::fs::remove_dir_all(&dir);
}
