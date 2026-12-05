//! What the app and the terminal host say to each other over `terminals.sock` (owner-only, peer uid
//! checked). Every connection opens with one JSON request line and gets one JSON reply line. `list`,
//! `open` and `close` end there; `watch` goes on with one line per change (every terminal, each time);
//! `attach` goes on with binary frames both ways: `[kind: u8][len: u32 BE][payload]`.
//!
//! The host outlives the app, so an older host meets a newer app after an update: keep this small and
//! change [`VERSION`] (and the socket name with it) only for a break.

use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};

/// The protocol, also in the socket's name, so hosts of different versions never meet.
pub const VERSION: u32 = 1;

/// Host to app: terminal output (the first frame is the snapshot of the screen).
pub const OUT_DATA: u8 = 0;
/// Host to app: the program ended; payload is JSON `{"code": <u32 or null>}`. Last frame.
pub const OUT_END: u8 = 1;
/// Host to app: the terminal's size changed. A [`Size`] as `IN_RESIZE` sends it, then one byte: 1 when
/// this viewer asked for it, 0 when another did (a phone, or the Mac taking a terminal back). Added
/// without a version bump: an older app skips it, an older host never sends it.
pub const OUT_SIZE: u8 = 2;
/// App to host: bytes for the terminal's input.
pub const IN_DATA: u8 = 0;
/// App to host: a new size, as four big-endian u16s: columns, rows, cell width, cell height (pixels).
pub const IN_RESIZE: u8 = 1;

/// The largest frame either side accepts.
pub const MAX_FRAME: usize = 16 * 1024 * 1024;
/// The largest request or reply line.
pub const MAX_LINE: usize = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
    /// One cell in pixels, for programs that ask (images, XTWINOPS).
    pub cell_w: u16,
    pub cell_h: u16,
}

impl Size {
    pub fn valid(&self) -> bool {
        (2..=1000).contains(&self.cols) && (1..=500).contains(&self.rows)
    }

    pub fn to_bytes(self) -> [u8; 8] {
        let mut b = [0; 8];
        b[0..2].copy_from_slice(&self.cols.to_be_bytes());
        b[2..4].copy_from_slice(&self.rows.to_be_bytes());
        b[4..6].copy_from_slice(&self.cell_w.to_be_bytes());
        b[6..8].copy_from_slice(&self.cell_h.to_be_bytes());
        b
    }

    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        let u = |i: usize| Some(u16::from_be_bytes(b.get(i..i + 2)?.try_into().ok()?));
        Some(Self {
            cols: u(0)?,
            rows: u(2)?,
            cell_w: u(4)?,
            cell_h: u(6)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Request {
    List,
    Watch,
    Open {
        /// An existing folder, as an absolute path.
        cwd: String,
        /// What the app calls it: "Terminal", "Claude Code".
        label: String,
        /// Typed into the login shell once it starts, so the user's PATH applies.
        command: Option<String>,
        size: Size,
    },
    /// Ends a terminal: every pane of it (its own id or its group's).
    Close {
        id: String,
    },
    /// A new pane beside terminal `id`: a login shell in its folder, in the same group. Added without
    /// a version bump: an older host refuses the op, and the app says splitting needs a newer host.
    Split {
        id: String,
        size: Size,
    },
    Attach {
        id: String,
        size: Size,
    },
    /// The screen as plain text, its size unchanged: the live tiles on a phone. Added without a version
    /// bump: an older host refuses it.
    Peek {
        id: String,
    },
    /// The app's palette is light (or dark): what terminals tell programs that ask, and their default
    /// colours. Added without a version bump: an older host refuses it, and the app ignores that.
    Appearance {
        light: bool,
        /// The app's text and background colours (0xRRGGBB), when its palette is not the original.
        /// Added later, also without a version bump: an older host ignores it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        colors: Option<(u32, u32)>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub v: u32,
    #[serde(flatten)]
    pub request: Request,
}

impl Request {
    /// Checks what a request may carry before the host acts on it.
    pub fn validate(&self) -> Result<(), String> {
        let id_ok = |id: &str| {
            !id.is_empty()
                && id.len() <= 64
                && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        };
        match self {
            Request::List | Request::Watch | Request::Appearance { .. } => Ok(()),
            Request::Close { id }
            | Request::Attach { id, .. }
            | Request::Split { id, .. }
            | Request::Peek { id }
                if !id_ok(id) =>
            {
                Err("bad terminal id".into())
            }
            Request::Attach { size, .. } | Request::Split { size, .. } if !size.valid() => {
                Err("bad size".into())
            }
            Request::Close { .. }
            | Request::Attach { .. }
            | Request::Split { .. }
            | Request::Peek { .. } => Ok(()),
            Request::Open {
                cwd,
                label,
                command,
                size,
            } => {
                if !size.valid() {
                    return Err("bad size".into());
                }
                if !cwd.starts_with('/') || !std::path::Path::new(cwd).is_dir() {
                    return Err("the folder does not exist".into());
                }
                if label.is_empty()
                    || label.chars().count() > 64
                    || label.chars().any(char::is_control)
                {
                    return Err("bad label".into());
                }
                if let Some(c) = command {
                    if c.is_empty() || c.len() > 1024 || c.chars().any(char::is_control) {
                        return Err("bad command".into());
                    }
                }
                Ok(())
            }
        }
    }
}

/// One status report a program made with OSC 7501, as the host keeps it.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    /// idle, working, done, blocked or error.
    pub state: String,
    pub kind: Option<String>,
    /// The program's own words: shown in the project list only, never logged.
    pub msg: Option<String>,
    pub app: Option<String>,
    pub updated_at: String,
}

/// One terminal the host is running.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Info {
    pub id: String,
    pub label: String,
    /// Where it was opened, or the folder its shell last reported (OSC 7).
    pub cwd: String,
    /// The title the shell sets as it runs. It can hold a command line: never logged, never outside
    /// the window.
    pub title: Option<String>,
    pub records: Vec<Record>,
    /// Seconds since 1970, when it was opened.
    pub created: u64,
    /// The terminal this pane belongs to: the id of the pane it all began with, which outlives that
    /// pane. None for a terminal of one pane (and from a host older than splits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

impl Info {
    /// The terminal this pane is part of: its group, or itself.
    pub fn group_id(&self) -> &str {
        self.group.as_deref().unwrap_or(&self.id)
    }
}

// Title and messages are the program's words: Debug (which can end up in a log) leaves them out.
impl std::fmt::Debug for Info {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Info")
            .field("id", &self.id)
            .field("label", &self.label)
            .field("records", &self.records.len())
            .field("created", &self.created)
            .field("group", &self.group)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for Record {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Record")
            .field("id", &self.id)
            .field("state", &self.state)
            .field("kind", &self.kind)
            .finish_non_exhaustive()
    }
}

pub fn write_frame(w: &mut impl Write, kind: u8, payload: &[u8]) -> io::Result<()> {
    let mut head = [0u8; 5];
    head[0] = kind;
    head[1..].copy_from_slice(&(payload.len() as u32).to_be_bytes());
    w.write_all(&head)?;
    w.write_all(payload)?;
    w.flush()
}

pub fn read_frame(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut head = [0u8; 5];
    r.read_exact(&mut head)?;
    let len = u32::from_be_bytes(head[1..].try_into().unwrap()) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "frame too large",
        ));
    }
    let mut buf = vec![0; len];
    r.read_exact(&mut buf)?;
    Ok((head[0], buf))
}

/// Reads one line of at most [`MAX_LINE`] bytes, without the newline. None at the end of the stream.
pub fn read_line<R: io::BufRead>(r: &mut R) -> io::Result<Option<String>> {
    let mut buf = Vec::new();
    let n = io::BufRead::read_until(&mut r.by_ref().take(MAX_LINE as u64 + 1), b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.last() != Some(&b'\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "line too long"));
    }
    buf.pop();
    String::from_utf8(buf)
        .map(Some)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "not text"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_and_frames_round_trip_and_bad_input_is_refused() {
        let size = Size {
            cols: 80,
            rows: 24,
            cell_w: 8,
            cell_h: 16,
        };
        let env = Envelope {
            v: VERSION,
            request: Request::Attach {
                id: "a-1".into(),
                size,
            },
        };
        let line = serde_json::to_string(&env).unwrap();
        assert!(line.contains(r#""op":"attach""#), "{line}");
        assert_eq!(serde_json::from_str::<Envelope>(&line).unwrap(), env);
        assert_eq!(Size::from_bytes(&size.to_bytes()), Some(size));

        let mut buf = Vec::new();
        write_frame(&mut buf, OUT_DATA, b"hello").unwrap();
        assert_eq!(
            read_frame(&mut buf.as_slice()).unwrap(),
            (OUT_DATA, b"hello".to_vec())
        );

        let open = |cwd: &str, label: &str, command: Option<&str>| Request::Open {
            cwd: cwd.into(),
            label: label.into(),
            command: command.map(str::to_owned),
            size,
        };
        assert!(open("/tmp", "Terminal", Some("claude")).validate().is_ok());
        assert!(
            open("tmp", "Terminal", None).validate().is_err(),
            "relative folder"
        );
        assert!(open("/no/such/folder", "Terminal", None)
            .validate()
            .is_err());
        assert!(open("/tmp", "Ter\nminal", None).validate().is_err());
        assert!(
            open("/tmp", "Terminal", Some("ls\u{1b}[2J"))
                .validate()
                .is_err(),
            "control characters"
        );
        assert!(Request::Close { id: "../x".into() }.validate().is_err());
        assert!(Request::Attach {
            id: "a".into(),
            size: Size { cols: 0, ..size }
        }
        .validate()
        .is_err());
        assert!(Request::Split {
            id: "a/b".into(),
            size
        }
        .validate()
        .is_err());
    }

    #[test]
    fn info_from_a_host_older_than_splits_still_reads() {
        let old =
            r#"{"id":"a-1","label":"Terminal","cwd":"/tmp","title":null,"records":[],"created":1}"#;
        let i: Info = serde_json::from_str(old).unwrap();
        assert_eq!(i.group, None);
        assert_eq!(i.group_id(), "a-1");
        // And a one-pane terminal is written as before.
        assert!(!serde_json::to_string(&i).unwrap().contains("group"));
    }
}
