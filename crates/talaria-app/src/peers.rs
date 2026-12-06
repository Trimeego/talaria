//! Talaria on another Mac (ADR 0020): for each SSH remote, this Mac forwards a local socket to that
//! Mac's `peer.sock` over the control connection Hermes already uses, and keeps one list connection
//! open there. Its terminals join the remote profile's project cards; opening, ending and attaching
//! go through the same forward. Nothing that passes here is logged (titles can hold commands, and
//! terminal bytes are the user's).

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};

use serde_json::{json, Value};
use talaria_core::peers::{self, Link, Peer};
use talaria_gateway::ssh::SshAttacher;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
    sync::{mpsc, oneshot},
};

use crate::backend::UiUpdate;

/// A request for one remote's Talaria, and where its answer goes.
type Request = (Value, oneshot::Sender<Value>);

struct Link1 {
    task: tokio::task::AbortHandle,
    requests: mpsc::UnboundedSender<Request>,
}

struct Hub {
    ui: mpsc::UnboundedSender<UiUpdate>,
    links: Mutex<HashMap<String, Link1>>,
}

static HUB: OnceLock<Arc<Hub>> = OnceLock::new();

/// How long to wait before trying a remote's Talaria again, at most.
const RETRY_MAX: Duration = Duration::from_secs(120);
/// How long a request may wait for its answer.
const PATIENCE: Duration = Duration::from_secs(60);

pub fn start(ui: mpsc::UnboundedSender<UiUpdate>) {
    let _ = HUB.set(Arc::new(Hub {
        ui,
        links: Mutex::default(),
    }));
}

/// Starts following the Talaria on `attacher`'s machine, once per alias.
pub fn follow(attacher: &SshAttacher) {
    let Some(hub) = HUB.get() else { return };
    if std::env::var_os("TALARIA_NO_PEER").is_some() {
        return;
    }
    let alias = attacher.alias().to_owned();
    let mut links = hub.links.lock().unwrap();
    if links.contains_key(&alias) {
        return;
    }
    let (tx, rx) = mpsc::unbounded_channel();
    let task = tokio::spawn(run(hub.clone(), attacher.clone(), rx));
    links.insert(
        alias,
        Link1 {
            task: task.abort_handle(),
            requests: tx,
        },
    );
}

/// Stops following a remote (it was removed): its terminals leave the window.
pub fn forget(alias: &str) {
    let Some(hub) = HUB.get() else { return };
    if let Some(l) = hub.links.lock().unwrap().remove(alias) {
        l.task.abort();
    }
    let _ = std::fs::remove_file(peers::local_socket(alias));
    let alias = alias.to_owned();
    hub.show(move |p| {
        p.by_alias.remove(&alias);
    });
}

/// Asks `alias`'s Talaria something ([`talaria_core::phone::Ask`], as JSON) and waits for its answer.
pub async fn ask(alias: &str, ask: Value) -> Value {
    let no = |e: &str| json!({ "ok": false, "error": e });
    let Some(hub) = HUB.get() else {
        return no("Talaria on that Mac cannot be reached.");
    };
    let (tx, rx) = oneshot::channel();
    let sent = hub
        .links
        .lock()
        .unwrap()
        .get(alias)
        .is_some_and(|l| l.requests.send((ask, tx)).is_ok());
    if !sent {
        return no("Talaria on that Mac cannot be reached.");
    }
    match tokio::time::timeout(PATIENCE, rx).await {
        Ok(Ok(v)) => v,
        _ => no("Talaria on that Mac did not answer in time."),
    }
}

impl Hub {
    fn show(&self, f: impl FnOnce(&mut peers::Peers) + Send + 'static) {
        let _ = self.ui.send(UiUpdate::Peers(Box::new(f)));
    }

    fn set_link(&self, alias: &str, link: Link) {
        let alias = alias.to_owned();
        self.show(move |p| p.by_alias.entry(alias).or_default().link = link);
    }
}

/// Keeps one remote's list connection, trying again with backoff while there is no Talaria there.
async fn run(hub: Arc<Hub>, attacher: SshAttacher, mut requests: mpsc::UnboundedReceiver<Request>) {
    let alias = attacher.alias().to_owned();
    let mut wait = Duration::from_secs(5);
    let mut said = String::new();
    loop {
        hub.set_link(&alias, Link::Connecting);
        let reason = match connect(&attacher).await {
            Ok((stream, home)) => {
                wait = Duration::from_secs(5);
                said.clear();
                tracing::info!("peer {alias}: connected");
                let a = alias.clone();
                hub.show(move |p| p.by_alias.entry(a).or_default().home = Some(home));
                hub.set_link(&alias, Link::Ready);
                let why = talk(&hub, &alias, stream, &mut requests).await;
                tracing::info!("peer {alias}: list connection ended");
                why
            }
            Err(e) => e,
        };
        if reason != said {
            tracing::info!("peer {alias}: not reached ({reason}); trying again with backoff");
            said.clone_from(&reason);
        }
        hub.set_link(&alias, Link::Away(reason));
        // Requests made meanwhile are answered at once rather than left waiting.
        let until = tokio::time::Instant::now() + wait;
        loop {
            tokio::select! {
                () = tokio::time::sleep_until(until) => break,
                r = requests.recv() => match r {
                    Some((_, tx)) => {
                        let _ = tx.send(json!({ "ok": false, "error": "Talaria on that Mac cannot be reached." }));
                    }
                    None => return,
                },
            }
        }
        wait = (wait * 2).min(RETRY_MAX);
    }
}

/// Opens the forward and the list connection. Err: why there is no Talaria to talk to, in words.
/// Opens the forward and the list connection, and returns it with the remote user's home folder.
async fn connect(attacher: &SshAttacher) -> Result<(UnixStream, String), String> {
    let name = attacher.name().to_owned();
    let home = attacher.remote_home().await.map_err(|e| e.to_string())?;
    let remote = peers::remote_socket(&home)
        .ok_or_else(|| format!("Talaria cannot reach {name}'s home folder over SSH."))?;
    let local = peers::local_socket(attacher.alias());
    let local_s = local.to_string_lossy().into_owned();
    attacher
        .forward_socket(&local_s, &remote)
        .await
        .map_err(|e| e.to_string())?;
    let away = || format!("Talaria is not running on {name}.");
    let stream = UnixStream::connect(&local).await.map_err(|_| away())?;
    let (r, mut w) = stream.into_split();
    let mut r = BufReader::new(r);
    w.write_all(format!("{}\n", json!({ "v": talaria_core::phone::VERSION })).as_bytes())
        .await
        .map_err(|_| away())?;
    let mut first = String::new();
    // ssh accepts the connection whether or not anything listens there: no answer means no Talaria.
    let read = tokio::time::timeout(Duration::from_secs(15), r.read_line(&mut first)).await;
    if !matches!(read, Ok(Ok(n)) if n > 0) {
        return Err(away());
    }
    let v: Value = serde_json::from_str(&first).unwrap_or_default();
    if v["ok"] != true {
        let e = v["error"]
            .as_str()
            .unwrap_or("Talaria on that Mac refused.");
        return Err(e.chars().take(200).collect());
    }
    let stream = r.into_inner().reunite(w).map_err(|_| away())?;
    Ok((stream, home.trim_end_matches('/').to_owned()))
}

/// Follows the lists and carries requests until the connection ends. Returns why, in words.
async fn talk(
    hub: &Hub,
    alias: &str,
    stream: UnixStream,
    requests: &mut mpsc::UnboundedReceiver<Request>,
) -> String {
    let lost = "The connection to Talaria on that Mac was lost.".to_owned();
    let (r, mut w) = stream.into_split();
    let mut lines = BufReader::new(r).lines();
    let send = |v: &Value| format!("{v}\n");
    if w.write_all(send(&json!({ "op": "watch", "at": null })).as_bytes())
        .await
        .is_err()
    {
        return lost;
    }
    let mut waiting: HashMap<String, oneshot::Sender<Value>> = HashMap::new();
    // The other Talaria does each request id once and keeps its answer, for every Mac alike: ids
    // must not repeat across connections, runs of this app or Macs.
    let nonce = peers::nonce();
    let mut n = 0u64;
    loop {
        tokio::select! {
            l = lines.next_line() => {
                let Ok(Some(l)) = l else { return lost };
                let v: Value = serde_json::from_str(&l).unwrap_or_default();
                if v["push"] == "home" {
                    let ts = peers::parse_home(alias, &v["home"]);
                    let alias = alias.to_owned();
                    hub.show(move |p| {
                        let peer = p.by_alias.entry(alias).or_insert_with(Peer::default);
                        peer.terminals = ts;
                        peer.link = Link::Ready;
                    });
                } else if let Some(re) = v["re"].as_str() {
                    if let Some(tx) = waiting.remove(re) {
                        let _ = tx.send(v);
                    }
                }
            }
            r = requests.recv() => {
                let Some((mut ask, tx)) = r else { return lost };
                n += 1;
                let id = format!("{nonce}-{n}");
                ask["n"] = json!(id);
                if w.write_all(send(&ask).as_bytes()).await.is_err() {
                    let _ = tx.send(json!({ "ok": false, "error": lost }));
                    return lost;
                }
                waiting.insert(id, tx);
            }
            // So a connection that died quietly is noticed (the other end says "here" every 25 s).
            () = tokio::time::sleep(Duration::from_secs(60)) => return lost,
        }
    }
}
