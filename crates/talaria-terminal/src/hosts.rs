//! More than one terminal host (ADR 0011 amendment, "Hosts per copy of the app").
//!
//! macOS credits a program's privacy grants (Screen Recording…) to the process responsible for its launch
//! chain. A host the app spawns is credited to the app's window, so once that window quits every program in a
//! terminal loses Talaria's grants. A host macOS launches itself (`open -n`) is its own responsible process and
//! keeps them, but only while its app on disk is not replaced, as an update replaces it. So a bundled Talaria
//! runs its host from a copy of itself kept per build (`hosts/<key>.noindex/Talaria.app` beside the state),
//! never replaced while it runs, serving `terminals-v<VERSION>-<key>.sock`. A new build's terminals go to a
//! new host; an older host keeps its terminals until the last ends, then the app stops watching it, it idles
//! out, and its copy is removed. A Talaria not run from a bundle (`cargo run`) keeps the one plain socket.
//!
//! Everything that names a terminal goes through `socket_for`; new terminals go to `current()`.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

use crate::{
    client,
    wire::{Info, VERSION},
};

static CURRENT: OnceLock<PathBuf> = OnceLock::new();
/// Pane id (and group id) → the socket of the host that has it, from the latest lists.
static ROUTES: Mutex<Option<HashMap<String, PathBuf>>> = Mutex::new(None);

fn folder() -> PathBuf {
    client::default_socket_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// `terminals-v<VERSION>-<key>.sock`.
pub fn keyed_socket(key: &str) -> PathBuf {
    folder().join(format!("terminals-v{VERSION}-{key}.sock"))
}

/// A socket path given on the command line, if it is one a host may serve: one of ours, in our folder.
pub fn valid_socket(p: &str) -> Option<PathBuf> {
    let path = PathBuf::from(p);
    let name = path.file_name()?.to_str()?;
    let ours = name == format!("terminals-v{VERSION}.sock") || key_of(name).is_some();
    (ours && path.parent() == Some(folder().as_path())).then_some(path)
}

/// The key in a keyed socket's file name.
fn key_of(name: &str) -> Option<&str> {
    let key = name
        .strip_prefix(&format!("terminals-v{VERSION}-"))?
        .strip_suffix(".sock")?;
    (key.len() == 16 && key.bytes().all(|b| b.is_ascii_hexdigit())).then_some(key)
}

/// Where new terminals open: set once at start (`init`), else the plain socket.
pub fn current() -> PathBuf {
    CURRENT
        .get()
        .cloned()
        .unwrap_or_else(client::default_socket_path)
}

/// The `.app` folder `exe` runs from, when it runs from one.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && app.extension()? == "app")
        .then(|| app.to_path_buf())
}

/// Names a build of the app: its executable's size and time and its Info.plist. Replacing the app (an update,
/// a rebuild) changes it. FNV-1a, so every Talaria computes the same key.
pub fn key(bundle: &Path) -> Option<String> {
    let exe_meta = std::fs::metadata(bundle.join("Contents/MacOS").join(main_exe(bundle)?)).ok()?;
    let plist = std::fs::read(bundle.join("Contents/Info.plist")).ok()?;
    let mtime = exe_meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for x in b {
            h ^= u64::from(*x);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&exe_meta.len().to_le_bytes());
    eat(&mtime.to_le_bytes());
    eat(&plist);
    Some(format!("{h:016x}"))
}

/// The bundle's executable's file name (`Talaria`).
fn main_exe(bundle: &Path) -> Option<String> {
    let name = bundle.file_stem()?.to_str()?.to_owned();
    bundle
        .join("Contents/MacOS")
        .join(&name)
        .exists()
        .then_some(name)
}

/// Decides the current host's socket for an app running `exe`. Call once, early.
pub fn init(exe: &Path) {
    let path = bundle_of(exe)
        .and_then(|b| key(&b))
        .map(|k| keyed_socket(&k))
        .filter(|p| p.as_os_str().len() <= 103)
        .unwrap_or_else(client::default_socket_path);
    let _ = CURRENT.set(path);
}

/// Every host answering in the folder (the plain socket and keyed ones). Each check is a connection, which a
/// host counts as activity: never poll a host that should idle out.
pub fn running() -> Vec<PathBuf> {
    let mut found = socket_files();
    found.retain(|p| client::running(p));
    found
}

/// The hosts' socket files in the folder, without connecting to them.
fn socket_files() -> Vec<PathBuf> {
    let Ok(dir) = std::fs::read_dir(folder()) else {
        return Vec::new();
    };
    let plain = format!("terminals-v{VERSION}.sock");
    let mut found: Vec<PathBuf> = dir
        .flatten()
        .filter(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            n == plain || key_of(&n).is_some()
        })
        .map(|e| e.path())
        .collect();
    found.sort();
    found
}

/// The socket of the host that has terminal (pane or group) `id`; the current one when none says so.
pub fn socket_for(id: &str) -> PathBuf {
    if let Some(p) = ROUTES.lock().unwrap().as_ref().and_then(|r| r.get(id)) {
        return p.clone();
    }
    for p in running() {
        if let Ok(list) = client::list(&p) {
            remember(&p, &list);
            if list
                .iter()
                .any(|i| i.id == id || i.group.as_deref() == Some(id))
            {
                return p;
            }
        }
    }
    current()
}

fn remember(path: &Path, list: &[Info]) {
    let mut r = ROUTES.lock().unwrap();
    let r = r.get_or_insert_with(HashMap::new);
    for i in list {
        r.insert(i.id.clone(), path.to_owned());
        if let Some(g) = &i.group {
            r.insert(g.clone(), path.to_owned());
        }
    }
}

/// Every terminal of every running host.
pub fn list_all() -> Vec<Info> {
    let mut all = Vec::new();
    for p in running() {
        if let Ok(list) = client::list(&p) {
            remember(&p, &list);
            all.extend(list);
        }
    }
    all
}

/// Tells every running host the app's palette.
pub fn set_appearance_all(light: bool, colors: Option<(u32, u32)>) {
    for p in running() {
        let _ = client::set_appearance(&p, light, colors);
    }
}

/// Every host's terminals as one list: now, after each change, and as hosts come and go. A host that is not
/// the current one is let go once it has no terminals (it idles out, and its copy is removed).
pub fn watch_all() -> UnboundedReceiver<Vec<Info>> {
    let (out, rx) = unbounded_channel();
    std::thread::spawn(move || watch_loop(out));
    rx
}

enum Seen {
    List(PathBuf, Vec<Info>),
    Gone(PathBuf),
}

fn watch_loop(out: UnboundedSender<Vec<Info>>) {
    prune_unused();
    let (tx, seen) = std::sync::mpsc::channel::<Seen>();
    let mut lists: HashMap<PathBuf, Vec<Info>> = HashMap::new();
    let mut closers: HashMap<PathBuf, std::os::unix::net::UnixStream> = HashMap::new();
    // Let go (empty and not current): not watched again while it still answers.
    let mut released: HashSet<PathBuf> = HashSet::new();
    let mut sent: Option<Vec<Info>> = None;
    let mut last_scan = Instant::now() - Duration::from_secs(5);
    loop {
        if last_scan.elapsed() >= Duration::from_secs(1) {
            last_scan = Instant::now();
            // A host let go is not connected to again (that would keep it awake); it has quit once its
            // socket file is gone, and then its copy can go.
            let files = socket_files();
            let before = released.len();
            released.retain(|p| files.contains(p));
            if released.len() < before {
                prune_unused();
            }
            for p in files {
                if closers.contains_key(&p) || released.contains(&p) || !client::running(&p) {
                    continue;
                }
                if let Ok((first, closer, rx)) = client::watch_closable(&p) {
                    let _ = tx.send(Seen::List(p.clone(), first));
                    closers.insert(p.clone(), closer);
                    let (tx, p) = (tx.clone(), p.clone());
                    std::thread::spawn(move || forward(p, rx, tx));
                }
            }
        }
        // Wait for news, or the next scan; then take everything queued, so a list sent is never one host's
        // alone while another's first list waits (a terminal missing for a moment would look ended).
        let mut news = Vec::new();
        match seen.recv_timeout(Duration::from_millis(500)) {
            Ok(s) => news.push(s),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => return,
        }
        news.extend(seen.try_iter());
        for n in news {
            match n {
                Seen::List(p, list) => {
                    remember(&p, &list);
                    if list.is_empty() && p != current() {
                        if let Some(c) = closers.remove(&p) {
                            let _ = c.shutdown(std::net::Shutdown::Both);
                        }
                        released.insert(p.clone());
                        lists.remove(&p);
                    } else {
                        lists.insert(p, list);
                    }
                }
                Seen::Gone(p) => {
                    closers.remove(&p);
                    lists.remove(&p);
                }
            }
        }
        let mut keys: Vec<&PathBuf> = lists.keys().collect();
        keys.sort();
        let merged: Vec<Info> = keys
            .into_iter()
            .flat_map(|k| lists[k].iter().cloned())
            .collect();
        if sent.as_ref() != Some(&merged) {
            if out.send(merged.clone()).is_err() {
                return;
            }
            sent = Some(merged);
        }
    }
}

fn forward(path: PathBuf, mut rx: UnboundedReceiver<Vec<Info>>, tx: std::sync::mpsc::Sender<Seen>) {
    while let Some(list) = rx.blocking_recv() {
        if tx.send(Seen::List(path.clone(), list)).is_err() {
            return;
        }
    }
    let _ = tx.send(Seen::Gone(path));
}

/// Makes sure the current host runs. From a bundle: from its own copy of the app, launched by macOS (made
/// once per build), falling back to starting it directly so a terminal always opens. Removes copies no
/// host uses any more.
pub fn ensure_current(exe: &Path) -> Result<PathBuf, String> {
    // One start at a time in this process (the Mac and the phone may both open a terminal at once).
    static STARTING: Mutex<()> = Mutex::new(());
    let _one = STARTING.lock().unwrap_or_else(|e| e.into_inner());
    let path = current();
    if client::running(&path) {
        return Ok(path);
    }
    let bundle = bundle_of(exe);
    let key = bundle.as_deref().and_then(key);
    if let (Some(bundle), Some(key)) = (bundle, key) {
        if path == keyed_socket(&key) {
            match launch_copy(&bundle, &key, &path) {
                Ok(()) => {
                    prune(&key);
                    return Ok(path);
                }
                Err(e) => tracing::warn!(
                    "terminal host from a copy of the app: {e}; starting it directly"
                ),
            }
            client::ensure_host_at(&path, exe)?;
            return Ok(path);
        }
    }
    // Not from a copy (no bundle, or the app on disk was replaced since this one started): directly, on
    // the socket this app uses.
    if path == client::default_socket_path() {
        client::ensure_host(&path, exe)?;
    } else {
        client::ensure_host_at(&path, exe)?;
    }
    Ok(path)
}

/// `<state>/hosts`: one `<key>.noindex/<App>.app` per build (`.noindex` keeps Spotlight out).
fn copies() -> PathBuf {
    folder().join("hosts")
}

fn launch_copy(bundle: &Path, key: &str, socket: &Path) -> Result<(), String> {
    let name = bundle.file_name().ok_or("no bundle name")?;
    let dir = copies().join(format!("{key}.noindex"));
    let app = dir.join(name);
    if !app.exists() {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .map_err(|e| e.to_string())?;
        // Whole and signed: ditto keeps the signature's sealed resources; a half copy is never used, and one
        // left by a Talaria that stopped mid-copy is cleared first.
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with(".partial-") {
                    let _ = std::fs::remove_dir_all(e.path());
                }
            }
        }
        let tmp = dir.join(format!(".partial-{}", std::process::id()));
        let quiet = |c: &mut std::process::Command| {
            c.stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        };
        let ok = quiet(std::process::Command::new("/usr/bin/ditto").arg(bundle).arg(&tmp))
            // Without the download quarantine (ditto keeps it), which would make macOS run the copy from
            // somewhere else (App Translocation) or ask the user about it on first launch.
            && quiet(
                std::process::Command::new("/usr/bin/xattr")
                    .args(["-dr", "com.apple.quarantine"])
                    .arg(&tmp),
            );
        if !ok {
            let _ = std::fs::remove_dir_all(&tmp);
            return Err("could not copy the app".into());
        }
        std::fs::rename(&tmp, &app).map_err(|e| e.to_string())?;
    }
    // Launched by macOS: its own responsible process. No window, nothing in front.
    let ok = std::process::Command::new("/usr/bin/open")
        .args(["-n", "-g", "-j", "-a"])
        .arg(&app)
        .arg("--args")
        .arg("terminal-host")
        .arg("--socket")
        .arg(socket)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !ok {
        return Err("macOS did not start it".into());
    }
    // A first launch of a fresh copy is checked by macOS, which can take a few seconds.
    let deadline = Instant::now() + Duration::from_secs(15);
    while Instant::now() < deadline {
        if client::running(socket) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err("it did not answer".into())
}

/// `prune` for the current host's build (nothing when it has no copy: not run from a bundle).
pub fn prune_unused() {
    let cur = current();
    if let Some(k) = cur.file_name().and_then(|n| n.to_str()).and_then(key_of) {
        prune(k);
    }
}

/// Removes the copies of builds whose host no longer runs, except the current one.
pub fn prune(current_key: &str) {
    let Ok(dir) = std::fs::read_dir(copies()) else {
        return;
    };
    for e in dir.flatten() {
        let name = e.file_name();
        let Some(key) = name.to_str().and_then(|n| n.strip_suffix(".noindex")) else {
            continue;
        };
        if key == current_key || key.len() != 16 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        if !client::running(&keyed_socket(key)) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_sockets_in_our_folder_are_valid() {
        let k = "0123456789abcdef";
        let ok = keyed_socket(k);
        assert_eq!(valid_socket(ok.to_str().unwrap()), Some(ok.clone()));
        let plain = client::default_socket_path();
        assert_eq!(valid_socket(plain.to_str().unwrap()), Some(plain));
        assert_eq!(
            valid_socket("/tmp/terminals-v1-0123456789abcdef.sock"),
            None
        );
        let other = ok.with_file_name("control.sock");
        assert_eq!(valid_socket(other.to_str().unwrap()), None);
        let short = ok.with_file_name(format!("terminals-v{VERSION}-abc.sock"));
        assert_eq!(valid_socket(short.to_str().unwrap()), None);
    }

    #[test]
    fn a_bundle_is_found_from_its_executable() {
        assert_eq!(
            bundle_of(Path::new(
                "/Applications/Talaria.app/Contents/MacOS/Talaria"
            )),
            Some(PathBuf::from("/Applications/Talaria.app"))
        );
        assert_eq!(bundle_of(Path::new("/x/target/debug/talaria")), None);
    }

    #[test]
    fn the_key_follows_the_build() {
        let d = std::env::temp_dir().join(format!("talaria-key-{}", std::process::id()));
        let app = d.join("Talaria.app");
        std::fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        std::fs::write(app.join("Contents/Info.plist"), "v1").unwrap();
        std::fs::write(app.join("Contents/MacOS/Talaria"), "exe").unwrap();
        let a = key(&app).unwrap();
        assert_eq!(a.len(), 16);
        assert_eq!(key(&app), Some(a.clone()));
        std::fs::write(app.join("Contents/Info.plist"), "v2").unwrap();
        assert_ne!(key(&app), Some(a));
        let _ = std::fs::remove_dir_all(&d);
    }
}
