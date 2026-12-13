//! The phone's copy of a terminal's screen, behind a small C interface.

use std::ffi::{c_char, CString};
use std::fmt::Write;

use libghostty_vt::{
    color::Rgb,
    mode::Mode,
    render::{CellIterator, RenderState, RowIterator},
    screen::{CellWide, Screen},
    terminal::ScrollViewport,
    Terminal,
};

pub struct Core {
    term: Terminal<'static>,
    render: RenderState<'static>,
    rows: RowIterator<'static>,
    cells: CellIterator<'static>,
}

const TEXT: u32 = 0xe8edf5;
const BACK: u32 = 0x071126;

fn num(c: Rgb) -> u32 {
    (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
}

fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

impl Core {
    fn new(cols: u16, rows: u16) -> Option<Self> {
        Some(Self {
            term: Terminal::new(cols, rows).ok()?,
            render: RenderState::new().ok()?,
            rows: RowIterator::new().ok()?,
            cells: CellIterator::new().ok()?,
        })
    }

    fn frame(&mut self) -> Option<String> {
        let snap = self.render.update(&self.term).ok()?;
        let mut out = String::from("{\"cursor\":");
        match snap.cursor().ok().filter(|c| c.visible).and_then(|c| c.viewport) {
            Some(v) => {
                let _ = write!(out, "[{},{}]", v.x, v.y);
            }
            None => out.push_str("null"),
        }
        out.push_str(",\"rows\":[");
        let mut rows = self.rows.update(&snap).ok()?;
        let (mut first_row, mut text) = (true, String::new());
        while let Some(row) = rows.next() {
            out.push_str(if std::mem::take(&mut first_row) { "[" } else { ",[" });
            // column, width, text, fg, bg, bold; neighbours that look alike are joined.
            let mut runs: Vec<(u16, u16, String, u32, i64, bool)> = Vec::new();
            if let Ok(mut cells) = self.cells.update(row) {
                let mut col = 0u16;
                while let Some(cell) = cells.next() {
                    let here = col;
                    col += 1;
                    let wide = cell.raw_cell().and_then(|c| c.wide()).unwrap_or(CellWide::Narrow);
                    if matches!(wide, CellWide::SpacerTail | CellWide::SpacerHead) {
                        continue;
                    }
                    let span = if wide == CellWide::Wide { 2 } else { 1 };
                    let style = cell.style().ok();
                    let mut fg = cell.fg_color().ok().flatten().map_or(TEXT, num);
                    let mut bg = cell.bg_color().ok().flatten().map(num);
                    if style.is_some_and(|s| s.inverse) {
                        let b = bg.unwrap_or(BACK);
                        bg = Some(fg);
                        fg = b;
                    }
                    text.clear();
                    if cell.graphemes_len().unwrap_or(0) > 0 {
                        let _ = cell.graphemes_utf8(&mut text);
                    }
                    if text.is_empty() || style.is_some_and(|s| s.invisible) {
                        text.clear();
                        text.push(' ');
                    }
                    let (bg, bold) = (bg.map_or(-1, i64::from), style.is_some_and(|s| s.bold));
                    match runs.last_mut() {
                        Some(r) if span == 1 && text.is_ascii() && r.2.is_ascii() && r.0 + r.1 == here && (r.3, r.4, r.5) == (fg, bg, bold) => {
                            r.1 += 1;
                            r.2.push_str(&text);
                        }
                        _ if text == " " && bg < 0 => {}
                        _ => runs.push((here, span, text.clone(), fg, bg, bold)),
                    }
                }
            }
            for (i, (c, w, t, fg, bg, bold)) in runs.iter().enumerate() {
                let _ = write!(out, "{}[{c},{w},", if i == 0 { "" } else { "," });
                quote(&mut out, t);
                let _ = write!(out, ",{fg},{bg},{bold}]");
            }
            out.push(']');
        }
        out.push_str("]}");
        Some(out)
    }
}

#[no_mangle]
pub extern "C" fn core_new(cols: u16, rows: u16) -> *mut Core {
    Core::new(cols, rows).map_or(std::ptr::null_mut(), |c| Box::into_raw(Box::new(c)))
}

/// # Safety
/// `t` comes from `core_new` and is not used again.
#[no_mangle]
pub unsafe extern "C" fn core_free(t: *mut Core) {
    if !t.is_null() {
        drop(unsafe { Box::from_raw(t) });
    }
}

/// # Safety
/// `t` comes from `core_new`; `bytes` holds `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn core_feed(t: *mut Core, bytes: *const u8, len: usize) {
    if let (Some(t), false) = (unsafe { t.as_mut() }, bytes.is_null()) {
        t.term.vt_write(unsafe { std::slice::from_raw_parts(bytes, len) });
    }
}

/// # Safety
/// `t` comes from `core_new`.
#[no_mangle]
pub unsafe extern "C" fn core_resize(t: *mut Core, cols: u16, rows: u16, cw: u16, ch: u16) {
    if let Some(t) = unsafe { t.as_mut() } {
        let _ = t.term.resize(cols, rows, u32::from(cw), u32::from(ch));
    }
}

/// # Safety
/// `t` comes from `core_new`.
#[no_mangle]
pub unsafe extern "C" fn core_scroll(t: *mut Core, lines: i32) -> i32 {
    let Some(t) = (unsafe { t.as_mut() }) else {
        return 0;
    };
    if t.term.is_mouse_tracking().unwrap_or(false) {
        return 2;
    }
    if t.term.active_screen().ok() == Some(Screen::Alternate) {
        return 1;
    }
    let _ = t.term.scroll_viewport(ScrollViewport::Delta(lines as isize));
    0
}

/// # Safety
/// `t` comes from `core_new`.
#[no_mangle]
pub unsafe extern "C" fn core_bracketed(t: *mut Core) -> i32 {
    unsafe { t.as_mut() }
        .and_then(|t| t.term.mode(Mode::BRACKETED_PASTE).ok())
        .unwrap_or(false)
        .into()
}

/// # Safety
/// `t` comes from `core_new`.
#[no_mangle]
pub unsafe extern "C" fn core_holding(t: *mut Core) -> i32 {
    unsafe { t.as_mut() }
        .and_then(|t| t.term.mode(Mode::SYNC_OUTPUT).ok())
        .unwrap_or(false)
        .into()
}

/// # Safety
/// `t` comes from `core_new`.
#[no_mangle]
pub unsafe extern "C" fn core_frame(t: *mut Core) -> *mut c_char {
    unsafe { t.as_mut() }
        .and_then(Core::frame)
        .and_then(|s| CString::new(s).ok())
        .map_or(std::ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `s` comes from `core_frame` and is not used again.
#[no_mangle]
pub unsafe extern "C" fn core_text_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_what_it_is_fed_and_wraps_to_its_width() {
        let mut c = super::Core::new(10, 3).unwrap();
        c.term.vt_write(b"\x1b[1;31mhello\x1b[0m wide world");
        let f = c.frame().unwrap();
        assert!(f.contains("\"hello\"") && f.contains("true"), "{f}");
        assert!(f.contains("[[0,5,\"hello\""), "{f}");
        assert_eq!(f.matches("[[").count(), 2, "two rows of text: {f}");
    }
}
