use std::{
    io,
    os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt},
    path::Path,
    sync::Arc,
};

use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    sync::broadcast::error::RecvError,
};

use crate::Hub;

/// Longest request line accepted. Requests are tiny; anything longer is not a client of ours.
const MAX_LINE: usize = 4096;

/// Binds the status socket (directory 0700, socket 0600, a stale socket replaced) and serves it until
/// the task is dropped. Only the owning user may connect, checked again per connection.
pub async fn serve(hub: Arc<Hub>, path: &Path) -> io::Result<()> {
    let (listener, me) = bind_owner_only(path, "status").await?;
    loop {
        let (stream, _) = listener.accept().await?;
        match stream.peer_cred() {
            Ok(c) if c.uid() == me => {}
            _ => continue, // someone else's process: drop the connection
        }
        let hub = hub.clone();
        tokio::spawn(async move {
            let _ = client(hub, stream).await;
        });
    }
}

/// Binds a socket only its owner can use: folder 0700, socket 0600, a leftover socket from a crash
/// replaced, a live one left alone (`AddrInUse`). Returns the listener and the owner's uid, which
/// every connection's peer must match.
pub(crate) async fn bind_owner_only(path: &Path, what: &str) -> io::Result<(UnixListener, u32)> {
    if let Some(dir) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        // Owner-only even when the folder already existed with wider permissions.
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    if path.exists() {
        // A live server answers; a leftover file from a crash does not.
        if UnixStream::connect(path).await.is_ok() {
            return Err(io::Error::new(
                io::ErrorKind::AddrInUse,
                format!("another Talaria is already serving the {what} socket"),
            ));
        }
        std::fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    // The socket was just created by this process, so its owner is this user.
    let me = std::fs::metadata(path)?.uid();
    Ok((listener, me))
}

async fn client(hub: Arc<Hub>, stream: UnixStream) -> io::Result<()> {
    let (r, mut w) = stream.into_split();
    let mut lines = BufReader::new(r.take(MAX_LINE as u64)).lines();
    let Some(line) = lines.next_line().await? else {
        return Ok(());
    };
    let op = serde_json::from_str::<serde_json::Value>(&line)
        .ok()
        .and_then(|v| v.get("op").and_then(|o| o.as_str().map(str::to_owned)));
    match op.as_deref() {
        Some("snapshot") => {
            for l in hub.snapshot() {
                w.write_all(l.as_bytes()).await?;
                w.write_all(b"\n").await?;
            }
        }
        Some("subscribe") => {
            let (snap, mut rx) = hub.subscribe();
            for l in snap {
                w.write_all(l.as_bytes()).await?;
                w.write_all(b"\n").await?;
            }
            loop {
                match rx.recv().await {
                    Ok(l) => {
                        w.write_all(l.as_bytes()).await?;
                        w.write_all(b"\n").await?;
                    }
                    // Too slow to keep up: start over from a fresh snapshot rather than skip silently.
                    Err(RecvError::Lagged(_)) => {
                        for l in hub.snapshot() {
                            w.write_all(l.as_bytes()).await?;
                            w.write_all(b"\n").await?;
                        }
                    }
                    Err(RecvError::Closed) => return Ok(()),
                }
            }
        }
        _ => {
            w.write_all(b"{\"v\":1,\"error\":\"unknown op; send snapshot or subscribe\"}\n")
                .await?;
        }
    }
    w.shutdown().await
}
