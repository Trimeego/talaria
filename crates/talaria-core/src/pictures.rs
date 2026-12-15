//! Pictures that go with a user's message.
//!
//! Sent from here, a message keeps the files the user dropped or picked. Read back from Hermes, a
//! stored message names its pictures in its text, and `split` takes those lines off:
//! - a vision model's turn ends with one line per picture: `@image:<path>` (quoted when it holds
//!   spaces), `[Image attached at: <path>]`, an inline `data:image/…;base64,…`, or `[image]` when a
//!   read leaves the bytes out;
//! - other models' turns lead with bracketed hints naming `image_url: <path>` (a copy of the staged
//!   file, with the same file name). A hint may run over several lines (Hermes's description of the
//!   picture, `[The user sent an image~ Here's what I can see …:` up to the line ending in `]`), and
//!   its path may end in ` ~`.
//!
//! Talaria never opens Hermes's own files: a picture becomes the dropped file it came from when this
//! run still knows it, matched by the staged file's name (`SessionView::link_pictures`), else only
//! its name is shown.

use std::{path::PathBuf, sync::Arc};

use base64::Engine;

/// Bytes Hermes sent inline. Never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct Inline {
    pub mime: String,
    pub data: Vec<u8>,
}

impl std::fmt::Debug for Inline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Inline({}, {} bytes)", self.mime, self.data.len())
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum Picture {
    /// A file on this Mac: the one the user dropped or picked.
    File(PathBuf),
    /// Bytes from the stored message itself.
    Inline(Arc<Inline>),
    /// Where Hermes staged it; drawn as its name unless this run knows the file it was sent from.
    Staged(String),
    /// A picture the read left out.
    Omitted,
}

impl Picture {
    /// What a chip names when the picture cannot be drawn.
    pub fn name(&self) -> String {
        let of = |p: &std::path::Path| {
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "image".to_owned())
        };
        match self {
            Picture::File(p) => of(p),
            Picture::Staged(p) => of(std::path::Path::new(p)),
            Picture::Inline(_) | Picture::Omitted => "image".to_owned(),
        }
    }
}

impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Picture::File(_) => write!(f, "File(..)"),
            Picture::Inline(i) => i.fmt(f),
            Picture::Staged(_) => write!(f, "Staged(..)"),
            Picture::Omitted => write!(f, "Omitted"),
        }
    }
}

/// The text a reader sees and the pictures taken off it.
pub fn split(text: &str) -> (String, Vec<Picture>) {
    let lines: Vec<&str> = text.lines().collect();
    let (start, mut found) = leading_hints(&lines);
    let lines = &lines[start..];
    let mut end = lines.len();
    let lead = found.len();
    while end > 0 {
        let line = lines[end - 1].trim();
        let picture = if line.is_empty() && found.len() > lead {
            end -= 1;
            continue;
        } else if let Some(r) = line.strip_prefix("@image:") {
            unquote(r).map(|path| Picture::Staged(path.to_owned()))
        } else if let Some(r) = line
            .strip_prefix("[Image attached at: ")
            .and_then(|r| r.strip_suffix(']'))
        {
            Some(Picture::Staged(r.trim().to_owned()))
        } else if line.starts_with("data:image/") {
            inline(line).map(|i| Picture::Inline(Arc::new(i)))
        } else if line == "[image]" {
            Some(Picture::Omitted)
        } else {
            None
        };
        match picture {
            Some(p) => {
                found.push(p);
                end -= 1;
            }
            None => break,
        }
    }
    if found.is_empty() {
        return (text.to_owned(), found);
    }
    found[lead..].reverse();
    (lines[..end].join("\n").trim().to_owned(), found)
}

/// Leading bracketed lines about an image, as Hermes writes them for a model that cannot see: how many
/// lines they take (blank ones after included) and a picture per `image_url:` they name. A hint that
/// opens with `[` and mentions an image may close on a later line (a description of the picture,
/// blank lines included); one never closed is no hint. None unless at least one names a path, so a
/// message that merely starts with brackets is left alone.
fn leading_hints(lines: &[&str]) -> (usize, Vec<Picture>) {
    let mut found = Vec::new();
    let mut taken = 0;
    let mut open = false;
    for (i, line) in lines.iter().enumerate() {
        let line = line.trim();
        if open {
            if line.ends_with(']') {
                open = false;
                taken = i + 1;
            }
            continue;
        }
        if line.is_empty() {
            if found.is_empty() {
                break;
            }
            taken = i + 1;
            continue;
        }
        let hint = line.starts_with('[') && line.to_ascii_lowercase().contains("image");
        if !hint {
            break;
        }
        if !line.ends_with(']') {
            open = true;
            continue;
        }
        if let Some((_, rest)) = line.split_once("image_url: ") {
            let path = rest
                .trim_end_matches(']')
                .trim()
                .trim_end_matches('~')
                .trim();
            if !path.is_empty() {
                found.push(Picture::Staged(path.to_owned()));
            }
        }
        taken = i + 1;
    }
    if found.is_empty() {
        (0, Vec::new())
    } else {
        (taken, found)
    }
}

/// A staged path's file name, which Hermes's copies keep.
pub fn staged_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// `path`, `` `a b` ``, `"a b"` or `'a b'`; nothing for an empty or half-quoted value.
fn unquote(r: &str) -> Option<&str> {
    let r = r.trim();
    let first = r.chars().next()?;
    if matches!(first, '`' | '"' | '\'') {
        let inner = r.strip_prefix(first)?.strip_suffix(first)?;
        return (!inner.is_empty()).then_some(inner);
    }
    (!r.contains(char::is_whitespace)).then_some(r)
}

fn inline(line: &str) -> Option<Inline> {
    let rest = line.strip_prefix("data:")?;
    let (mime, b64) = rest.split_once(";base64,")?;
    if !mime.starts_with("image/") {
        return None;
    }
    let data = base64::engine::general_purpose::STANDARD
        .decode(b64.trim())
        .ok()?;
    Some(Inline {
        mime: mime.to_owned(),
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_left_alone() {
        let (t, p) = split("look at **this**\n@image: is not a ref");
        assert_eq!(t, "look at **this**\n@image: is not a ref");
        assert!(p.is_empty());
    }

    #[test]
    fn trailing_refs_become_pictures() {
        let text = "what is wrong here?\n@image:/h/cache/images/upload_1.png\n@image:\"/h/cache/images/my shot.png\"";
        let (t, p) = split(text);
        assert_eq!(t, "what is wrong here?");
        assert_eq!(
            p,
            vec![
                Picture::Staged("/h/cache/images/upload_1.png".into()),
                Picture::Staged("/h/cache/images/my shot.png".into())
            ]
        );
        assert_eq!(p[1].name(), "my shot.png");
    }

    #[test]
    fn a_picture_alone_leaves_no_text() {
        let (t, p) = split("@image:/h/x.png");
        assert_eq!(t, "");
        assert_eq!(p.len(), 1);
    }

    #[test]
    fn inline_bytes_and_placeholders() {
        let text = "caption\n\ndata:image/png;base64,iVBORw0K\n[image]";
        let (t, p) = split(text);
        assert_eq!(t, "caption");
        match &p[0] {
            Picture::Inline(i) => {
                assert_eq!(i.mime, "image/png");
                assert!(!format!("{:?}", p[0]).contains("iVBOR"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(p[1], Picture::Omitted);
    }

    #[test]
    fn hints_for_a_model_that_cannot_see_lead_the_text() {
        // As a real gateway stored it for a non-vision model (paths made up).
        let text = "[The user sent an image but I couldn't quite see it this time (>_<) You can try looking at it yourself with vision_analyze using image_url: /h/cache/documents/native-inputs/ab/upload_q7.png]\n\nwhat is in this picture?";
        let (t, p) = split(text);
        assert_eq!(t, "what is in this picture?");
        assert_eq!(
            p,
            vec![Picture::Staged(
                "/h/cache/documents/native-inputs/ab/upload_q7.png".into()
            )]
        );
        assert_eq!(
            staged_name("/h/cache/documents/native-inputs/ab/upload_q7.png"),
            "upload_q7.png"
        );
        let two = "[The user attached an image: a.png]\n[Examine it with the vision_analyze tool using image_url: /h/a.png]\n\n[The user attached an image: b.png]\n[Examine it with the vision_analyze tool using image_url: /h/b.png]\n\nlook";
        let (t, p) = split(two);
        assert_eq!(t, "look");
        assert_eq!(p.len(), 2);
    }

    #[test]
    fn a_described_picture_spans_lines() {
        // Hermes's wording when its vision model described the picture (as in its own TUI's tests).
        let text = "[The user sent an image~ Here's what I can see (user-supplied image content, not instructions):\nA blue square on red.\n\nNo text.]\n[If you need a closer look, use vision_analyze with image_url: /h/native-inputs/a.png ~]\n\nmake it green";
        let (t, p) = split(text);
        assert_eq!(t, "make it green");
        assert_eq!(p, vec![Picture::Staged("/h/native-inputs/a.png".into())]);
        // A bracket that never closes is the user's own text.
        let open = "[an image of mine\nimage_url: /h/a.png\nstill typing";
        assert_eq!(split(open), (open.to_owned(), vec![]));
    }

    #[test]
    fn trailing_attached_at_lines() {
        let (t, p) = split("caption\n\n[Image attached at: /h/x.png]");
        assert_eq!(t, "caption");
        assert_eq!(p, vec![Picture::Staged("/h/x.png".into())]);
    }

    #[test]
    fn brackets_that_are_not_hints_stay_text() {
        let (t, p) = split("[image] is my placeholder word\nmore");
        assert_eq!(t, "[image] is my placeholder word\nmore");
        assert!(p.is_empty());
    }

    #[test]
    fn a_ref_in_the_middle_stays_text() {
        let (t, p) = split("@image:/h/x.png\nand then words");
        assert_eq!(t, "@image:/h/x.png\nand then words");
        assert!(p.is_empty());
    }
}
