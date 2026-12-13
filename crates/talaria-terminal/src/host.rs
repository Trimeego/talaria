//! The terminal host: a small process that owns Talaria's PTYs so they outlive the app (ADR 0011).
//!
//! The app starts it (`talaria terminal-host`) in its own session; it serves `terminals.sock` until it
//! has had no terminals and no app connected for a while. Each terminal has one thread that owns its
//! PTY and its libghostty terminal (whose handles must stay on one thread): it answers the program's
//! queries (only here, so a reply is never sent twice), keeps the program's status reports, and on
//! attach sends the screen as VT sequences, then everything after.
//!
//! Never log what passes through a terminal, its title or its status messages: they can hold secrets.

use std::{
    collections::BTreeMap,
    io::{self, BufReader, Read, Write},
    os::unix::net::{UnixListener, UnixStream},
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

use libghostty_vt::{
    effect,
    fmt::{Extras, Format, Formatter},
    mode::Mode,
    report::{ColorScheme, SizeReportSize},
    Terminal,
};
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};

use crate::wire::{self, Envelope, Info, Record, Request, Size, VERSION};

/// How long the host stays with nothing to do before it quits.
pub const IDLE_EXIT: Duration = Duration::from_secs(30);
/// Lines of history each terminal keeps.
const SCROLLBACK: usize = 10_000;
/// The spec's cap on status records per terminal.
const MAX_RECORDS: usize = 256;

enum Cmd {
    Output(Vec<u8>),
    Input(Vec<u8>),
    /// A new size, and the viewer that asked for it.
    Resize(Size, u64),
    Attach {
        size: Size,
        /// The viewer's number, the screen, and what follows.
        reply: Sender<(u64, Vec<u8>, Receiver<Out>)>,
    },
    /// The screen as plain text.
    Peek(Sender<String>),
    Close,
    Exited(Option<u32>),
    /// The app's palette changed: new default colours, and the new answer to a colour scheme query.
    Appearance(bool, Option<(u32, u32)>),
}

/// Whether the app's palette is light: what a colour scheme query is answered with. Dark until the app
/// says otherwise.
static LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The app's text and background colours, when it sent them (a tint other than the original).
static COLORS: std::sync::Mutex<Option<(u32, u32)>> = std::sync::Mutex::new(None);

/// The most panes one terminal holds.
pub const MAX_PANES: usize = 16;

/// What an attached app gets after the snapshot.
pub(crate) enum Out {
    Data(Vec<u8>),
    /// The terminal has this size now; whether this viewer asked for it.
    Size(Size, bool),
    End(Option<u32>),
}

struct Handle {
    tx: Sender<Cmd>,
    info: Arc<Mutex<Info>>,
}

#[derive(Default)]
struct Registry {
    terms: Mutex<BTreeMap<String, Handle>>,
    watchers: Mutex<Vec<Sender<String>>>,
    /// Long-lived connections (watch, attach): while one is open the host stays.
    conns: AtomicUsize,
    last_active: Mutex<Option<Instant>>,
    next: AtomicUsize,
}

impl Registry {
    fn list(&self) -> Vec<Info> {
        let terms = self.terms.lock().unwrap();
        terms
            .values()
            .map(|h| h.info.lock().unwrap().clone())
            .collect()
    }

    fn list_line(&self) -> String {
        serde_json::json!({ "ok": true, "terminals": self.list() }).to_string()
    }

    /// Sends every watcher the whole list. Called with no terminal's info locked.
    fn changed(&self) {
        let line = self.list_line();
        self.watchers
            .lock()
            .unwrap()
            .retain(|w| w.send(line.clone()).is_ok());
        self.touch();
    }

    fn touch(&self) {
        *self.last_active.lock().unwrap() = Some(Instant::now());
    }
}

/// Serves `path` until idle (or forever when `idle` is None, for tests). Returns Ok at once if
/// another host already answers there.
pub fn run(path: &Path, idle: Option<Duration>) -> io::Result<()> {
    let Some(listener) = bind(path)? else {
        return Ok(());
    };
    let me = unsafe { getuid() };
    let reg = Arc::new(Registry::default());
    reg.touch();
    if let Some(idle) = idle {
        let (reg, path) = (reg.clone(), path.to_owned());
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(2));
            let quiet =
                reg.terms.lock().unwrap().is_empty() && reg.conns.load(Ordering::SeqCst) == 0;
            let since = reg
                .last_active
                .lock()
                .unwrap()
                .map_or(Duration::MAX, |t| t.elapsed());
            if quiet && since > idle {
                let _ = std::fs::remove_file(&path);
                std::process::exit(0);
            }
        });
    }
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if peer_uid(&stream) != Some(me) {
            continue;
        }
        let reg = reg.clone();
        std::thread::spawn(move || {
            let _ = connection(&reg, stream);
        });
    }
    Ok(())
}

/// The socket, owner-only in an owner-only folder. None when a live host already serves it.
fn bind(path: &Path) -> io::Result<Option<UnixListener>> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    if let Some(dir) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    if path.exists() {
        if UnixStream::connect(path).is_ok() {
            return Ok(None);
        }
        std::fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(Some(listener))
}

fn reply(w: &mut impl Write, v: serde_json::Value) -> io::Result<()> {
    let mut line = v.to_string();
    line.push('\n');
    w.write_all(line.as_bytes())?;
    w.flush()
}

fn refuse(w: &mut impl Write, e: impl Into<String>) -> io::Result<()> {
    reply(w, serde_json::json!({ "ok": false, "error": e.into() }))
}

fn connection(reg: &Arc<Registry>, stream: UnixStream) -> io::Result<()> {
    let mut w = stream.try_clone()?;
    let mut r = BufReader::new(stream);
    let Some(line) = wire::read_line(&mut r)? else {
        return Ok(());
    };
    let env: Envelope = match serde_json::from_str(&line) {
        Ok(e) => e,
        Err(e) => return refuse(&mut w, format!("bad request: {e}")),
    };
    if env.v != VERSION {
        return refuse(
            &mut w,
            format!("this terminal host speaks version {VERSION}"),
        );
    }
    if let Err(e) = env.request.validate() {
        return refuse(&mut w, e);
    }
    reg.touch();
    match env.request {
        Request::List => reply(&mut w, serde_json::from_str(&reg.list_line()).unwrap()),
        Request::Watch => {
            let (tx, rx) = channel();
            // The first line is taken under the watchers lock, so no change slips between it and the stream.
            {
                let mut watchers = reg.watchers.lock().unwrap();
                tx.send(reg.list_line()).ok();
                watchers.push(tx.clone());
            }
            // The app hanging up ends the watch at once (an empty line stops it): otherwise only the next
            // change would notice, and a host with no terminals has none, so it would never idle out.
            std::thread::spawn(move || {
                use std::io::Read;
                let mut buf = [0u8; 256];
                while matches!(r.get_mut().read(&mut buf), Ok(n) if n > 0) {}
                let _ = tx.send(String::new());
            });
            let _live = Live::new(reg);
            for line in rx {
                if line.is_empty() {
                    break;
                }
                w.write_all(line.as_bytes())?;
                w.write_all(b"\n")?;
                w.flush()?;
            }
            Ok(())
        }
        Request::Open {
            cwd,
            label,
            command,
            size,
        } => match open(reg, &cwd, &label, command, size, None) {
            Ok(id) => reply(&mut w, serde_json::json!({ "ok": true, "id": id })),
            Err(e) => refuse(&mut w, e),
        },
        Request::Appearance { light, colors } => {
            LIGHT.store(light, std::sync::atomic::Ordering::Relaxed);
            *COLORS.lock().unwrap_or_else(|e| e.into_inner()) = colors;
            for h in reg.terms.lock().unwrap().values() {
                let _ = h.tx.send(Cmd::Appearance(light, colors));
            }
            reply(&mut w, serde_json::json!({ "ok": true }))
        }
        Request::Close { id } => {
            // Every pane of the terminal: the one named, and those whose group it names.
            let txs: Vec<Sender<Cmd>> = reg
                .terms
                .lock()
                .unwrap()
                .iter()
                .filter(|(k, h)| **k == id || h.info.lock().unwrap().group_id() == id)
                .map(|(_, h)| h.tx.clone())
                .collect();
            if txs.is_empty() {
                return refuse(&mut w, "no such terminal");
            }
            for tx in txs {
                let _ = tx.send(Cmd::Close);
            }
            reply(&mut w, serde_json::json!({ "ok": true }))
        }
        Request::Split { id, size } => {
            let (cwd, group, panes) = {
                let terms = reg.terms.lock().unwrap();
                let Some(h) = terms.get(&id) else {
                    return refuse(&mut w, "no such terminal");
                };
                let (cwd, group) = {
                    let i = h.info.lock().unwrap();
                    (i.cwd.clone(), i.group_id().to_owned())
                };
                let panes = terms
                    .values()
                    .filter(|h| h.info.lock().unwrap().group_id() == group)
                    .count();
                (cwd, group, panes)
            };
            if panes >= MAX_PANES {
                return refuse(
                    &mut w,
                    format!("a terminal holds at most {MAX_PANES} panes"),
                );
            }
            // Where the pane beside it is now; its home if that folder has gone.
            let cwd = if std::path::Path::new(&cwd).is_dir() {
                cwd
            } else {
                std::env::var("HOME").unwrap_or_else(|_| "/".into())
            };
            match open(reg, &cwd, "Terminal", None, size, Some(group)) {
                Ok(id) => reply(&mut w, serde_json::json!({ "ok": true, "id": id })),
                Err(e) => refuse(&mut w, e),
            }
        }
        Request::Peek { id } => {
            let tx = reg.terms.lock().unwrap().get(&id).map(|h| h.tx.clone());
            let (rtx, rrx) = channel();
            let text = tx
                .filter(|tx| tx.send(Cmd::Peek(rtx)).is_ok())
                .and_then(|_| rrx.recv().ok());
            match text {
                Some(t) => reply(&mut w, serde_json::json!({ "ok": true, "text": t })),
                None => refuse(&mut w, "no such terminal"),
            }
        }
        Request::Attach { id, size } => {
            let tx = reg.terms.lock().unwrap().get(&id).map(|h| h.tx.clone());
            let Some(tx) = tx else {
                return refuse(&mut w, "no such terminal");
            };
            let (rtx, rrx) = channel();
            if tx.send(Cmd::Attach { size, reply: rtx }).is_err() {
                return refuse(&mut w, "the terminal has ended");
            }
            let Ok((viewer, snapshot, out)) = rrx.recv() else {
                return refuse(&mut w, "the terminal has ended");
            };
            let _live = Live::new(reg);
            reply(&mut w, serde_json::json!({ "ok": true }))?;
            wire::write_frame(&mut w, wire::OUT_DATA, &snapshot)?;
            // The app's input and resizes, on their own thread; the output goes out on this one.
            let input = tx.clone();
            std::thread::spawn(move || {
                while let Ok((kind, payload)) = wire::read_frame(&mut r) {
                    let cmd = match kind {
                        wire::IN_DATA => Cmd::Input(payload),
                        wire::IN_RESIZE => match Size::from_bytes(&payload).filter(Size::valid) {
                            Some(s) => Cmd::Resize(s, viewer),
                            None => continue,
                        },
                        _ => continue,
                    };
                    if input.send(cmd).is_err() {
                        break;
                    }
                }
            });
            for o in out {
                match o {
                    Out::Data(b) => wire::write_frame(&mut w, wire::OUT_DATA, &b)?,
                    Out::Size(s, mine) => {
                        let mut b = s.to_bytes().to_vec();
                        b.push(u8::from(mine));
                        wire::write_frame(&mut w, wire::OUT_SIZE, &b)?;
                    }
                    Out::End(code) => {
                        let end = serde_json::json!({ "code": code }).to_string();
                        wire::write_frame(&mut w, wire::OUT_END, end.as_bytes())?;
                        break;
                    }
                }
            }
            let _ = w.shutdown(std::net::Shutdown::Both);
            Ok(())
        }
    }
}

/// Counts a long-lived connection while it is open.
struct Live<'a>(&'a Registry);

impl<'a> Live<'a> {
    fn new(reg: &'a Registry) -> Self {
        reg.conns.fetch_add(1, Ordering::SeqCst);
        Self(reg)
    }
}

impl Drop for Live<'_> {
    fn drop(&mut self) {
        self.0.conns.fetch_sub(1, Ordering::SeqCst);
        self.0.touch();
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A sortable report time: milliseconds since 1970, zero-padded.
fn stamp() -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    format!("{ms:015}")
}

fn pty_size(s: Size) -> PtySize {
    PtySize {
        rows: s.rows,
        cols: s.cols,
        pixel_width: s.cols.saturating_mul(s.cell_w),
        pixel_height: s.rows.saturating_mul(s.cell_h),
    }
}

/// Starts the user's login shell in `cwd` and the thread that owns it.
fn open(
    reg: &Arc<Registry>,
    cwd: &str,
    label: &str,
    command: Option<String>,
    size: Size,
    group: Option<String>,
) -> Result<String, String> {
    let pair = native_pty_system()
        .openpty(pty_size(size))
        .map_err(|e| e.to_string())?;
    let mut cmd = CommandBuilder::new_default_prog();
    cmd.cwd(cwd);
    cmd.env("TERM", "xterm-256color");
    cmd.env("COLORTERM", "truecolor");
    cmd.env("TERM_PROGRAM", "Talaria");
    let n = reg.next.fetch_add(1, Ordering::SeqCst);
    // The process id too: two hosts can run at once (ADR 0011 amendment), each counting from 0.
    let id = format!("{:x}-{:x}-{n}", now_secs(), std::process::id());
    // Lets Claude Code's hooks say which pane they are in (ADR 0017).
    cmd.env("TALARIA_PANE", &id);
    // Not this host's own business, nor Rex's: a shell here is not in a Rex pane.
    for k in [
        "REX_BLOCK",
        "REX_SESSION",
        "REX_SERVER",
        "TERM_PROGRAM_VERSION",
    ] {
        cmd.env_remove(k);
    }
    let mut child = pair.slave.spawn_command(cmd).map_err(|e| e.to_string())?;
    drop(pair.slave);
    let reader = pair.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = pair.master.take_writer().map_err(|e| e.to_string())?;
    let killer = child.clone_killer();

    let info = Arc::new(Mutex::new(Info {
        id: id.clone(),
        label: label.to_owned(),
        cwd: cwd.to_owned(),
        title: None,
        records: Vec::new(),
        created: now_secs(),
        group,
    }));
    let (tx, rx) = channel();
    reg.terms.lock().unwrap().insert(
        id.clone(),
        Handle {
            tx: tx.clone(),
            info: info.clone(),
        },
    );

    // The PTY's output, read on its own thread.
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let mut reader = reader;
            let mut buf = vec![0u8; 64 * 1024];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx.send(Cmd::Output(buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                }
            }
        });
    }
    // The program's end.
    {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let code = child.wait().ok().map(|s| s.exit_code());
            let _ = tx.send(Cmd::Exited(code));
        });
    }
    // The command waits for the shell's first prompt (`owner`, `Pending`).
    let pending = command.map(|c| Pending {
        line: format!("{c}\n").into_bytes(),
        by: Instant::now() + TYPE_FALLBACK,
    });
    let reg2 = reg.clone();
    let id2 = id.clone();
    std::thread::spawn(move || {
        owner(
            &reg2,
            &id2,
            info,
            rx,
            pair.master,
            writer,
            killer,
            size,
            pending,
        );
        reg2.terms.lock().unwrap().remove(&id2);
        reg2.changed();
    });
    reg.changed();
    Ok(id)
}

/// A command to type into a new shell. It is typed once the line editor is waiting at the first
/// prompt, which turns on bracketed paste (zsh, bash 5.1+, fish): typed while the startup files run, it
/// could answer a question they ask (oh-my-zsh's "update? [Y/n]" took its first character, and a line
/// missing its opening quote means something else). A shell that never turns the mode on gets it
/// after `TYPE_FALLBACK`.
struct Pending {
    line: Vec<u8>,
    by: Instant,
}

const TYPE_FALLBACK: Duration = Duration::from_secs(10);

fn type_in(term: &mut Terminal<'_>, pending: Option<Pending>) {
    if let (Some(p), Ok(e)) = (pending, term.effect_handler_mut::<Effects>()) {
        let _ = e.writer.write_all(&p.line);
        let _ = e.writer.flush();
    }
}

/// The effects libghostty calls while it parses the program's output. Never panic in here: a panic
/// in a callback aborts the host, and every terminal with it.
struct Effects {
    writer: Box<dyn Write + Send>,
    size: Size,
    records: BTreeMap<String, Record>,
    /// Title, folder or status changed since the owner last looked.
    dirty: bool,
}

impl effect::OnPtyWrite for Effects {
    fn on_pty_write<'t>(&mut self, _t: &'t Terminal<'_>, data: &'t [u8]) {
        let _ = self.writer.write_all(data);
        let _ = self.writer.flush();
    }
}

impl effect::OnSize for Effects {
    fn on_size(&mut self, _t: &Terminal<'_>) -> Option<SizeReportSize> {
        Some(SizeReportSize {
            rows: self.size.rows,
            columns: self.size.cols,
            cell_width: u32::from(self.size.cell_w),
            cell_height: u32::from(self.size.cell_h),
        })
    }
}

impl effect::OnDeviceAttributes for Effects {
    fn on_device_attributes(&mut self, _t: &Terminal<'_>) -> Option<effect::DeviceAttributes> {
        Some(effect::DeviceAttributes {
            primary: effect::PrimaryDeviceAttributes::new(
                effect::ConformanceLevel::VT220,
                &[
                    effect::DeviceAttributeFeature::COLUMNS_132,
                    effect::DeviceAttributeFeature::SELECTIVE_ERASE,
                    effect::DeviceAttributeFeature::ANSI_COLOR,
                ],
            ),
            secondary: effect::SecondaryDeviceAttributes {
                device_type: effect::DeviceType::VT220,
                firmware_version: 1,
                rom_cartridge: 0,
            },
            tertiary: effect::TertiaryDeviceAttributes::default(),
        })
    }
}

impl effect::OnXtversion for Effects {
    fn on_xtversion<'t>(&mut self, _t: &'t Terminal<'_>) -> Option<&'t [u8]> {
        Some(b"Talaria")
    }
}

impl effect::OnColorScheme for Effects {
    fn on_color_scheme(&mut self, _t: &Terminal<'_>) -> Option<ColorScheme> {
        Some(if LIGHT.load(std::sync::atomic::Ordering::Relaxed) {
            ColorScheme::Light
        } else {
            ColorScheme::Dark
        })
    }
}

impl effect::OnTitleChanged for Effects {
    fn on_title_changed(&mut self, _t: &Terminal<'_>) {
        self.dirty = true;
    }
}

impl effect::OnPwdChanged for Effects {
    fn on_pwd_changed(&mut self, _t: &Terminal<'_>) {
        self.dirty = true;
    }
}

/// Program text bound for the app: no control characters and no invisible direction overrides.
fn clean(b: &[u8]) -> Option<String> {
    let s: String = String::from_utf8_lossy(b)
        .chars()
        .filter(|c| !c.is_control() && !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(512)
        .collect();
    (!s.is_empty()).then_some(s)
}

impl effect::OnProgramStatus for Effects {
    fn on_program_status<'t>(&mut self, _t: &'t Terminal<'_>, report: effect::ProgramStatus<'t>) {
        use effect::{ProgramStatusKind as K, ProgramStatusState as S};
        let Ok(state) = report.state() else { return };
        let id = String::from_utf8_lossy(report.id()).into_owned();
        self.dirty = true;
        if state == S::Clear {
            // This record and every one beneath it; an empty id clears them all.
            self.records.retain(|k, _| {
                let beneath = k
                    .strip_prefix(id.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
                !(id.is_empty() || beneath)
            });
            return;
        }
        let state = match state {
            S::Idle => "idle",
            S::Working => "working",
            S::Done => "done",
            S::Blocked => "blocked",
            _ => "error",
        };
        let kind = match report.kind() {
            Ok(K::Permission) => Some("permission"),
            Ok(K::Question) => Some("question"),
            Ok(K::Auth) => Some("auth"),
            _ => None,
        };
        self.records.insert(
            id.clone(),
            Record {
                id,
                state: state.into(),
                kind: kind.map(str::to_owned),
                msg: clean(report.message()),
                app: clean(report.app()),
                updated_at: stamp(),
            },
        );
        while self.records.len() > MAX_RECORDS {
            let oldest = self
                .records
                .iter()
                .min_by(|a, b| a.1.updated_at.cmp(&b.1.updated_at))
                .map(|(k, _)| k.clone());
            match oldest {
                Some(k) => self.records.remove(&k),
                None => break,
            };
        }
    }
}

impl effect::OnSemanticPrompt for Effects {
    fn on_semantic_prompt<'t>(&mut self, _t: &'t Terminal<'_>, report: effect::SemanticPrompt<'t>) {
        // A new prompt means the program that was working or waiting is gone.
        if matches!(report.kind(), Ok(effect::SemanticPromptKind::PromptStart)) {
            let before = self.records.len();
            self.records
                .retain(|_, r| !matches!(r.state.as_str(), "working" | "blocked"));
            self.dirty |= self.records.len() != before;
        }
    }
}

/// The screen as VT sequences: history, text, styles, modes, cursor, palette and folder. A fresh
/// terminal of the same size fed this shows the same thing.
pub fn snapshot(t: &Terminal<'_>) -> Vec<u8> {
    let Ok(mut f) = Formatter::new(t) else {
        return Vec::new();
    };
    let ok = f
        .set_format(Format::Vt)
        .and_then(|f| f.set_trim(false))
        .and_then(|f| f.set_extras(Extras::ALL))
        .is_ok();
    if !ok {
        return Vec::new();
    }
    f.format_alloc(None).map(|b| b.to_vec()).unwrap_or_default()
}

/// The screen's text, for a small picture of it: no colours, at most its last 40 lines.
fn plain(t: &Terminal<'_>) -> String {
    let text = Formatter::new(t)
        .ok()
        .and_then(|mut f| {
            f.set_format(Format::Plain).ok()?.set_trim(true).ok()?;
            f.format_alloc(None).ok().map(|b| b.to_vec())
        })
        .unwrap_or_default();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.trim_end().lines().collect();
    lines[lines.len().saturating_sub(40)..].join("\n")
}

#[allow(clippy::too_many_arguments)]
fn owner(
    reg: &Registry,
    id: &str,
    info: Arc<Mutex<Info>>,
    rx: Receiver<Cmd>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    mut killer: Box<dyn portable_pty::ChildKiller + Send + Sync>,
    size: Size,
    mut pending: Option<Pending>,
) {
    let Ok(mut term) = Terminal::new(size.cols, size.rows) else {
        let _ = killer.kill();
        return;
    };
    let setup = term
        .set_scrollback_max_lines(Some(SCROLLBACK))
        .and_then(|t| t.set_terminfo_name("xterm-256color"))
        .is_ok()
        && term
            .resize(
                size.cols,
                size.rows,
                u32::from(size.cell_w),
                u32::from(size.cell_h),
            )
            .is_ok();
    crate::colors::apply_with(
        &mut term,
        LIGHT.load(std::sync::atomic::Ordering::Relaxed),
        *COLORS.lock().unwrap_or_else(|e| e.into_inner()),
    );
    let effects = Effects {
        writer,
        size,
        records: BTreeMap::new(),
        dirty: false,
    };
    let registered = setup
        && term
            .register_effects(effects)
            .and_then(|e| e.with_on_pty_write())
            .and_then(|e| e.with_on_size())
            .and_then(|e| e.with_on_device_attributes())
            .and_then(|e| e.with_on_xtversion())
            .and_then(|e| e.with_on_color_scheme())
            .and_then(|e| e.with_on_title_changed())
            .and_then(|e| e.with_on_pwd_changed())
            .and_then(|e| e.with_on_program_status())
            .and_then(|e| e.with_on_semantic_prompt())
            .is_ok();
    if !registered {
        let _ = killer.kill();
        return;
    }
    let mut subs: Vec<(u64, Sender<Out>)> = Vec::new();
    let mut viewers = 0u64;
    let mut size = size;
    let resize = |term: &mut Terminal<'_>, size: &mut Size, s: Size| {
        if *size == s {
            return false;
        }
        *size = s;
        let _ = master.resize(pty_size(s));
        let _ = term.resize(s.cols, s.rows, u32::from(s.cell_w), u32::from(s.cell_h));
        if let Ok(e) = term.effect_handler_mut::<Effects>() {
            e.size = s;
        }
        true
    };
    let tell = |subs: &mut Vec<(u64, Sender<Out>)>, s: Size, by: u64| {
        subs.retain(|(n, tx)| tx.send(Out::Size(s, *n == by)).is_ok());
    };
    let mut ended: Option<Option<u32>> = None;
    loop {
        let cmd = match ended {
            // After the program ends, take what output is still coming for a moment, then finish.
            Some(_) => match rx.recv_timeout(Duration::from_millis(150)) {
                Ok(c) => c,
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
            },
            None => match &pending {
                Some(p) => match rx.recv_timeout(p.by.saturating_duration_since(Instant::now())) {
                    Ok(c) => c,
                    Err(RecvTimeoutError::Timeout) => {
                        type_in(&mut term, pending.take());
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                },
                None => match rx.recv() {
                    Ok(c) => c,
                    Err(_) => break,
                },
            },
        };
        match cmd {
            Cmd::Output(b) => {
                term.vt_write(&b);
                if pending.is_some() && term.mode(Mode::BRACKETED_PASTE).unwrap_or(false) {
                    type_in(&mut term, pending.take());
                }
                subs.retain(|(_, s)| s.send(Out::Data(b.clone())).is_ok());
                let changed = term
                    .effect_handler_mut::<Effects>()
                    .map(|e| std::mem::take(&mut e.dirty))
                    .unwrap_or(false);
                if changed {
                    let records: Vec<Record> = term
                        .effect_handler::<Effects>()
                        .map(|e| e.records.values().cloned().collect())
                        .unwrap_or_default();
                    let title = term.title().ok().and_then(clean);
                    let pwd = term.pwd().ok().and_then(|p| {
                        let p = String::from_utf8_lossy(p).into_owned();
                        if p.starts_with("file://") {
                            talaria_rex::path_from_file_url(&p)
                        } else {
                            p.starts_with('/').then_some(p)
                        }
                    });
                    {
                        let mut i = info.lock().unwrap();
                        i.records = records;
                        i.title = title;
                        if let Some(p) = pwd {
                            i.cwd = p;
                        }
                    }
                    reg.changed();
                }
            }
            Cmd::Input(b) => {
                if let Ok(e) = term.effect_handler_mut::<Effects>() {
                    let _ = e.writer.write_all(&b);
                    let _ = e.writer.flush();
                }
            }
            Cmd::Resize(s, by) => {
                if resize(&mut term, &mut size, s) {
                    tell(&mut subs, s, by);
                }
            }
            Cmd::Peek(reply) => {
                let _ = reply.send(plain(&term));
            }
            Cmd::Appearance(light, colors) => crate::colors::apply_with(&mut term, light, colors),
            Cmd::Attach { size: s, reply } => {
                // Resize first, so the snapshot is drawn at the size the app will show it.
                viewers += 1;
                if resize(&mut term, &mut size, s) {
                    tell(&mut subs, s, viewers);
                }
                let (tx, out) = channel();
                if reply.send((viewers, snapshot(&term), out)).is_ok() {
                    subs.push((viewers, tx));
                }
            }
            Cmd::Close => {
                let _ = killer.kill();
            }
            Cmd::Exited(code) => ended = Some(code),
        }
    }
    let code = ended.flatten();
    for (_, s) in subs {
        let _ = s.send(Out::End(code));
    }
    tracing::debug!(terminal = id, "terminal ended");
}

fn peer_uid(s: &UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd;
    let (mut uid, mut gid) = (0u32, 0u32);
    // SAFETY: a valid socket fd and two out-pointers to u32s that live through the call.
    let rc = unsafe { getpeereid(s.as_raw_fd(), &mut uid, &mut gid) };
    (rc == 0).then_some(uid)
}

unsafe extern "C" {
    fn getuid() -> u32;
    fn getpeereid(fd: i32, uid: *mut u32, gid: *mut u32) -> i32;
}
