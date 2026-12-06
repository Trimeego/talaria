//! The app's side of `terminals.sock`: start the host when there is none, list, open, close, watch,
//! and attach to a terminal's screen.

use std::{
    io::{BufReader, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

use crate::wire::{self, Envelope, Info, Request, Size, VERSION};

/// `~/Library/Application Support/Talaria/terminals-v<VERSION>.sock`.
pub fn default_socket_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(format!(
        "Library/Application Support/Talaria/terminals-v{VERSION}.sock"
    ))
}

fn connect(path: &Path) -> Result<UnixStream, String> {
    let s = UnixStream::connect(path)
        .map_err(|_| "Talaria's terminal host is not running.".to_owned())?;
    // A socket not owned by this user is not ours, whoever made it.
    use std::os::unix::fs::MetadataExt;
    let owner = std::fs::metadata(path).map_err(|e| e.to_string())?.uid();
    if owner != unsafe { getuid() } {
        return Err("the terminal socket belongs to another user".into());
    }
    Ok(s)
}

/// Sends a request and reads the reply line; the stream stays open for what follows.
fn begin(
    path: &Path,
    request: Request,
) -> Result<(serde_json::Value, BufReader<UnixStream>, UnixStream), String> {
    let s = connect(path)?;
    let mut w = s.try_clone().map_err(|e| e.to_string())?;
    let mut line = serde_json::to_string(&Envelope {
        v: VERSION,
        request,
    })
    .map_err(|e| e.to_string())?;
    line.push('\n');
    w.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
    let mut r = BufReader::new(s);
    let reply = wire::read_line(&mut r)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "the terminal host closed the connection".to_owned())?;
    let v: serde_json::Value = serde_json::from_str(&reply)
        .map_err(|_| "the terminal host sent an unreadable answer".to_owned())?;
    if v.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        let e = v
            .get("error")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("the terminal host refused");
        return Err(e.to_owned());
    }
    Ok((v, r, w))
}

fn terminals(v: &serde_json::Value) -> Vec<Info> {
    v.get("terminals")
        .and_then(|t| serde_json::from_value(t.clone()).ok())
        .unwrap_or_default()
}

/// Whether a host answers at `path`.
pub fn running(path: &Path) -> bool {
    connect(path).is_ok()
}

/// Starts the host from `exe` (`<exe> terminal-host`) in a session of its own, so it outlives the app,
/// unless one is already running. Waits up to three seconds for it to answer.
pub fn ensure_host(path: &Path, exe: &Path) -> Result<(), String> {
    start_host(path, exe, false)
}

/// The same, naming the socket (`terminal-host --socket <path>`): a host for one build of the app.
pub fn ensure_host_at(path: &Path, exe: &Path) -> Result<(), String> {
    start_host(path, exe, true)
}

fn start_host(path: &Path, exe: &Path, named: bool) -> Result<(), String> {
    // A Unix socket's path has room for 103 bytes on macOS.
    if path.as_os_str().len() > 103 {
        return Err("The terminal socket's path is too long for macOS (over 103 bytes).".into());
    }
    if running(path) {
        return Ok(());
    }
    use std::os::unix::process::CommandExt;
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("terminal-host");
    if named {
        cmd.arg("--socket").arg(path);
    }
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // SAFETY: setsid is async-signal-safe and only detaches the child from our session.
    unsafe {
        cmd.pre_exec(|| {
            setsid();
            Ok(())
        });
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("could not start the terminal host: {e}"))?;
    // Reaped when it exits, so it never lingers as a zombie while the app runs.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if running(path) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err("the terminal host did not start".into())
}

pub fn list(path: &Path) -> Result<Vec<Info>, String> {
    begin(path, Request::List).map(|(v, _, _)| terminals(&v))
}

/// Opens a login shell in `cwd`, then types `command` into it. Returns the terminal's id.
pub fn open(
    path: &Path,
    cwd: &str,
    label: &str,
    command: Option<&str>,
    size: Size,
) -> Result<String, String> {
    let request = Request::Open {
        cwd: cwd.to_owned(),
        label: label.to_owned(),
        command: command.map(str::to_owned),
        size,
    };
    request.validate()?;
    let (v, _, _) = begin(path, request)?;
    v.get("id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "no id".into())
}

/// Tells the host the app's palette is light (or dark). An older host refuses the request; that only
/// means its terminals keep the dark answer.
pub fn set_appearance(path: &Path, light: bool, colors: Option<(u32, u32)>) -> Result<(), String> {
    begin(path, Request::Appearance { light, colors }).map(|_| ())
}

/// Opens a new pane beside terminal `id`, in its folder and group. Returns the pane's id.
pub fn split(path: &Path, id: &str, size: Size) -> Result<String, String> {
    let request = Request::Split {
        id: id.to_owned(),
        size,
    };
    request.validate()?;
    let (v, _, _) = begin(path, request).map_err(|e| {
        if e.starts_with("bad request") {
            "This terminal runs in an older terminal host that cannot split. New terminals can."
                .to_owned()
        } else {
            e
        }
    })?;
    v.get("id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "no id".into())
}

/// Ends a terminal's program (and with it the terminal): every pane of it, given its group's id.
pub fn close(path: &Path, id: &str) -> Result<(), String> {
    begin(path, Request::Close { id: id.to_owned() }).map(|_| ())
}

/// Every terminal now, then again after each change. The receiver ends when the host goes away.
pub fn watch(path: &Path) -> Result<UnboundedReceiver<Vec<Info>>, String> {
    let (v, mut r, _w) = begin(path, Request::Watch)?;
    let (tx, rx) = unbounded_channel();
    let _ = tx.send(terminals(&v));
    std::thread::spawn(move || {
        let _w = _w;
        while let Ok(Some(line)) = wire::read_line(&mut r) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            if tx.send(terminals(&v)).is_err() {
                break;
            }
        }
    });
    Ok(rx)
}

/// `watch`, with a handle that ends it at once (shut it down): the app lets an old host go this way, so
/// it idles out.
#[allow(clippy::type_complexity)]
pub fn watch_closable(
    path: &Path,
) -> Result<(Vec<Info>, UnixStream, UnboundedReceiver<Vec<Info>>), String> {
    let (v, mut r, w) = begin(path, Request::Watch)?;
    let closer = w.try_clone().map_err(|e| e.to_string())?;
    let (tx, rx) = unbounded_channel();
    std::thread::spawn(move || {
        let _w = w;
        while let Ok(Some(line)) = wire::read_line(&mut r) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
                continue;
            };
            if tx.send(terminals(&v)).is_err() {
                break;
            }
        }
    });
    Ok((terminals(&v), closer, rx))
}

/// What comes from an attached terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    /// Bytes for the screen; the first is the snapshot.
    Data(Vec<u8>),
    /// The terminal was resized: by this viewer, or by another one (then false).
    Size(Size, bool),
    /// The program ended, with its exit code when it has one.
    Ended(Option<u32>),
    /// The connection to the host broke (the host quit, or was killed).
    Lost,
}

/// A terminal's screen and keyboard. Dropping it detaches; the terminal goes on in the host.
pub struct Attachment {
    pub output: UnboundedReceiver<Output>,
    writer: UnixStream,
}

impl Attachment {
    pub fn write(&mut self, bytes: &[u8]) {
        if !bytes.is_empty() {
            let _ = wire::write_frame(&mut self.writer, wire::IN_DATA, bytes);
        }
    }

    pub fn resize(&mut self, size: Size) {
        if size.valid() {
            let _ = wire::write_frame(&mut self.writer, wire::IN_RESIZE, &size.to_bytes());
        }
    }
}

impl Drop for Attachment {
    fn drop(&mut self) {
        let _ = self.writer.shutdown(std::net::Shutdown::Both);
    }
}

/// The screen's text, without attaching or resizing. An older host refuses it.
pub fn peek(path: &Path, id: &str) -> Result<String, String> {
    let (v, ..) = begin(path, Request::Peek { id: id.to_owned() })?;
    Ok(v["text"].as_str().unwrap_or_default().to_owned())
}

/// Attaches at `size`: the host resizes the terminal first, then sends its screen and what follows.
pub fn attach(path: &Path, id: &str, size: Size) -> Result<Attachment, String> {
    let (_, r, writer) = begin(
        path,
        Request::Attach {
            id: id.to_owned(),
            size,
        },
    )?;
    Ok(pump(r, writer))
}

/// Attaches to pane `pane` of Talaria on another Mac (ADR 0020), through `path`: this Mac's end of
/// the SSH forward to that Talaria's `peer.sock`. After its hello and answer the stream carries the
/// host's own frames, as [`attach`]'s does.
pub fn attach_peer(path: &Path, pane: &str, size: Size) -> Result<Attachment, String> {
    let s = connect(path).map_err(|_| "Talaria on that Mac cannot be reached.".to_owned())?;
    let mut w = s.try_clone().map_err(|e| e.to_string())?;
    let hello = serde_json::json!({
        "v": 1, "terminal": pane, "cols": size.cols, "rows": size.rows,
    });
    w.write_all(format!("{hello}\n").as_bytes())
        .map_err(|e| e.to_string())?;
    let mut r = BufReader::new(s);
    let reply = wire::read_line(&mut r)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Talaria on that Mac closed the connection.".to_owned())?;
    let v: serde_json::Value = serde_json::from_str(&reply)
        .map_err(|_| "Talaria on that Mac sent an unreadable answer.".to_owned())?;
    if v.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        return Err(v
            .get("error")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Talaria on that Mac refused.")
            .chars()
            .take(200)
            .collect());
    }
    // The relay attached at the size the hello gave, with a guessed cell: say the real one.
    let mut a = pump(r, w);
    a.resize(size);
    Ok(a)
}

/// Reads frames off an attached stream until it ends.
fn pump(mut r: BufReader<UnixStream>, writer: UnixStream) -> Attachment {
    let (tx, rx) = unbounded_channel();
    std::thread::spawn(move || loop {
        let out = match wire::read_frame(&mut r) {
            Ok((wire::OUT_DATA, b)) => Output::Data(b),
            Ok((wire::OUT_SIZE, b)) => match Size::from_bytes(&b) {
                Some(s) => Output::Size(s, b.get(8) == Some(&1)),
                None => continue,
            },
            Ok((wire::OUT_END, b)) => {
                let code = serde_json::from_slice::<serde_json::Value>(&b)
                    .ok()
                    .and_then(|v| v.get("code").and_then(serde_json::Value::as_u64))
                    .and_then(|c| u32::try_from(c).ok());
                let _ = tx.send(Output::Ended(code));
                break;
            }
            Ok(_) => continue,
            Err(_) => {
                let _ = tx.send(Output::Lost);
                break;
            }
        };
        if tx.send(out).is_err() {
            break;
        }
    });
    Attachment { output: rx, writer }
}

unsafe extern "C" {
    fn getuid() -> u32;
    fn setsid() -> i32;
}
