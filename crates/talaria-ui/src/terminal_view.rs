//! A Talaria terminal in the main pane (ADR 0011): the host owns the program; this view attaches to it,
//! keeps its own libghostty copy of the screen, draws it, and sends keys, pastes, mouse and resizes.
//! It attaches once it knows its size, so the host's snapshot is drawn at the size it is shown.
//!
//! What a terminal shows is never logged.
//!
//! ⌘F opens a find bar over the pane: libghostty's own search runs over its copy of the screen and
//! scrollback (what this Mac's view holds, up to `SCROLLBACK` lines), the current match is the
//! terminal's selection (so ⌘C copies it) and the others are tinted. What is looked for is never
//! logged either.

use std::{rc::Rc, time::Instant};

use gpui::{
    canvas, div, fill, point, prelude::*, px, size, App, Bounds, ClipboardItem, Context, Entity,
    FocusHandle, Focusable, Font, FontStyle, FontWeight, Hsla, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Rgba, ScrollDelta, ScrollWheelEvent,
    SharedString, StrikethroughStyle, Subscription, TextRun, UnderlineStyle, Window,
};
use libghostty_vt::{
    key,
    mode::Mode,
    mouse,
    point::{Coordinate, Point as GPoint, Space},
    render::{CellIterator, RenderState, RowIterator},
    screen::CellWide,
    search::{MatchBuffer, Search, Status},
    selection::{
        gesture::{DragEvent, Geometry, Gesture, PressEvent, ReleaseEvent},
        Order, Selection,
    },
    terminal::{CursorStyle, ScrollViewport},
    Terminal,
};
use talaria_terminal::{
    client::{self, Attachment, Output},
    wire::Size,
};

use crate::{
    actions as a,
    composer::{Composer, ComposerEvent},
    icons::icon,
    theme::{MONO, THEME},
};

const FONT_SIZE: f32 = 13.;
/// Rows at the top of the pane the find bar floats over: a match found there is scrolled below it.
const FIND_ROWS: u32 = 3;
/// Lines of scrollback this view keeps (and so can find in).
const SCROLLBACK: usize = 10_000;
const PAD: f32 = 8.;

/// Where the view is with its host terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Link {
    /// Waiting to know its size.
    Waiting,
    Attaching,
    Attached,
    /// The program ended, with its code when it has one.
    Ended(Option<u32>),
    /// Could not attach, or the host went away.
    Lost(String),
}

pub struct TerminalView {
    /// The host's id for it.
    id: String,
    pub focus: FocusHandle,
    term: Terminal<'static>,
    /// The palette (light or not) the terminal's default colours were last set for.
    colors_light: Option<(bool, u8)>,
    render: RenderState<'static>,
    rows_it: RowIterator<'static>,
    cells_it: CellIterator<'static>,
    keys: key::Encoder<'static>,
    key_event: key::Event<'static>,
    mice: mouse::Encoder<'static>,
    mouse_event: mouse::Event<'static>,
    gesture: Gesture<'static>,
    press: PressEvent<'static>,
    drag: DragEvent<'static>,
    release: ReleaseEvent<'static>,
    started: Instant,
    selecting: bool,
    /// The size another viewer (a phone) gave the terminal, while it is in use there.
    elsewhere: Option<Size>,
    /// A ⌘-click took the last press: its release is not the program's or a selection's.
    link_press: bool,
    attachment: Option<Attachment>,
    link: Link,
    /// The grid it last fitted (and told the host about).
    grid: Option<Size>,
    /// The canvas, in window coordinates, and one cell, from the last frame.
    bounds: Bounds<Pixels>,
    cell: gpui::Size<Pixels>,
    /// Fractional lines of scrolling not yet applied.
    scroll_rest: f32,
    /// The find bar, while it is open.
    find: Option<Find>,
    /// What was last looked for: the bar opens with it again.
    last_find: String,
    find_buf: MatchBuffer,
    /// `TALARIA_DEMO_FIND`: what a demo window looks for once the terminal has it.
    demo_find: Option<String>,
    /// `TALARIA_DEMO_FIND_KEYS`: keystrokes typed into the pane, through the keymap, once it shows
    /// something.
    demo_keys: Option<Vec<gpui::Keystroke>>,
    /// Since when the program has had a frame open (synchronized output, mode 2026): until it
    /// closes it, or `SYNC_HOLD` passes, the last finished frame is drawn, not a half-written one.
    sync_since: Option<Instant>,
    last_frame: Option<Rc<Frame>>,
    /// A redraw is due when the hold runs out.
    hold_timer: bool,
}

/// The find bar (⌘F) of one terminal view.
struct Find {
    field: Entity<Composer>,
    search: Search<'static>,
    /// The selected match, 0 the newest (lowest on screen).
    index: Option<usize>,
    total: usize,
    /// The bar sits at the bottom: the selected match is in the top rows with no history above.
    low: bool,
    _sub: Subscription,
}

/// What a terminal view tells the window.
pub enum TerminalEvent {
    /// ⌘-click: the clicked line (wrapped rows joined), the click's place in it in characters, a
    /// link the program attached to the cell (OSC 8), and the folder the shell reported. Terminal
    /// text: never logged.
    CommandClick {
        pane: String,
        line: String,
        col: usize,
        hyperlink: Option<String>,
        pwd: Option<String>,
    },
}

impl gpui::EventEmitter<TerminalEvent> for TerminalView {}

impl Focusable for TerminalView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// One frame's worth of what to draw, built from libghostty's render state.
#[derive(Default)]
struct Frame {
    rows: Vec<RowPaint>,
    /// Matches of the find bar other than the selected one: row, first column, column after the
    /// last.
    marks: Vec<(u32, u16, u16)>,
    cursor: Option<(u16, u16, CursorStyle, Hsla)>,
}

#[derive(Default)]
struct RowPaint {
    /// Background spans: first column, column after the last, colour.
    bgs: Vec<(u16, u16, Hsla)>,
    segs: Vec<Seg>,
}

#[derive(Clone, PartialEq)]
struct Look {
    color: Hsla,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

struct Seg {
    col: u16,
    text: String,
    look: Look,
}

fn hsla(c: libghostty_vt::color::Rgb) -> Hsla {
    Rgba {
        r: f32::from(c.r) / 255.,
        g: f32::from(c.g) / 255.,
        b: f32::from(c.b) / 255.,
        a: 1.,
    }
    .into()
}

const DRAW_EVERY: std::time::Duration = std::time::Duration::from_millis(25);

/// How long a frame the program left open holds the screen, as in Ghostty: a program that dies
/// mid-frame must not freeze the pane.
const SYNC_HOLD: std::time::Duration = std::time::Duration::from_secs(1);

/// Whether to keep drawing the last finished frame: a frame is open and has not held too long.
fn holding(since: Option<Instant>, now: Instant) -> bool {
    since.is_some_and(|s| now.duration_since(s) < SYNC_HOLD)
}

impl TerminalView {
    /// A view of host terminal `id`; it attaches on its first frame.
    pub fn new(id: String, cx: &mut App) -> Option<Self> {
        let mut term = Terminal::new(80, 24).ok()?;
        term.set_scrollback_max_lines(Some(SCROLLBACK)).ok()?;
        let mut press = PressEvent::new().ok()?;
        press
            .set_repeat_interval(std::time::Duration::from_millis(500))
            .ok()?;
        Some(Self {
            id,
            focus: cx.focus_handle(),
            term,
            colors_light: None,
            render: RenderState::new().ok()?,
            rows_it: RowIterator::new().ok()?,
            cells_it: CellIterator::new().ok()?,
            keys: key::Encoder::new().ok()?,
            key_event: key::Event::new().ok()?,
            mice: mouse::Encoder::new().ok()?,
            mouse_event: mouse::Event::new().ok()?,
            gesture: Gesture::new().ok()?,
            press,
            drag: DragEvent::new().ok()?,
            release: ReleaseEvent::new().ok()?,
            started: Instant::now(),
            selecting: false,
            attachment: None,
            link: Link::Waiting,
            grid: None,
            bounds: Bounds::default(),
            cell: size(px(8.), px(16.)),
            scroll_rest: 0.,
            elsewhere: None,
            link_press: false,
            find: None,
            last_find: String::new(),
            find_buf: MatchBuffer::new(),
            demo_find: std::env::var("TALARIA_DEMO_FIND")
                .ok()
                .filter(|t| !t.is_empty()),
            demo_keys: std::env::var("TALARIA_DEMO_FIND_KEYS").ok().map(|k| {
                k.split_whitespace()
                    .filter_map(|k| gpui::Keystroke::parse(k).ok())
                    .collect()
            }),
            sync_since: None,
            last_frame: None,
            hold_timer: false,
        })
    }

    /// The grid it last fitted, once it has been drawn.
    pub fn grid(&self) -> Option<Size> {
        self.grid
    }

    /// Fits the grid to the canvas; on the first fit, attaches.
    fn fit(&mut self, bounds: Bounds<Pixels>, cell: gpui::Size<Pixels>, cx: &mut Context<Self>) {
        self.bounds = bounds;
        self.cell = cell;
        let grid = talaria_terminal::grid(
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
            f32::from(cell.width),
            f32::from(cell.height),
        );
        if self.grid == Some(grid) {
            return;
        }
        self.grid = Some(grid);
        if self.elsewhere.is_some() {
            return; // in use on a phone: this pane's size waits until someone types or clicks here
        }
        self.draw_at(grid);
        match &mut self.attachment {
            Some(a) => a.resize(grid),
            None if self.link == Link::Waiting => self.attach(grid, cx),
            None => {}
        }
    }

    fn attach(&mut self, grid: Size, cx: &mut Context<Self>) {
        self.link = Link::Attaching;
        let id = self.id.clone();
        let task = cx.background_executor().spawn(async move {
            // A pane of Talaria on another Mac goes through the forward to it (ADR 0020), never to
            // this Mac's hosts.
            match talaria_core::peers::split_remote(&id) {
                Some((pane, alias)) => {
                    client::attach_peer(&talaria_core::peers::local_socket(alias), pane, grid)
                }
                None => client::attach(&talaria_terminal::hosts::socket_for(&id), &id, grid),
            }
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let Ok(mut rx) = this.update(cx, |v, cx| {
                match result {
                    Ok(mut a) => {
                        let rx = std::mem::replace(
                            &mut a.output,
                            tokio::sync::mpsc::unbounded_channel().1,
                        );
                        // A resize that came while attaching.
                        if let Some(g) = v.grid.filter(|g| *g != grid) {
                            a.resize(g);
                        }
                        v.attachment = Some(a);
                        v.link = Link::Attached;
                        cx.notify();
                        Some(rx)
                    }
                    Err(e) => {
                        v.link = Link::Lost(e);
                        cx.notify();
                        None
                    }
                }
            }) else {
                return;
            };
            let Some(rx) = rx.as_mut() else { return };
            while let Some(first) = rx.recv().await {
                let mut batch = vec![first];
                while let Ok(more) = rx.try_recv() {
                    batch.push(more);
                }
                let gone = this
                    .update(cx, |v, cx| {
                        for o in batch {
                            v.take(o);
                        }
                        cx.notify();
                    })
                    .is_err();
                // Output after a pause (a typed key's echo) shows at once; a stream of it is drawn at
                // most 40 times a second, since each draw is the whole window's.
                cx.background_executor().timer(DRAW_EVERY).await;
                if gone {
                    return;
                }
            }
        })
        .detach();
    }

    fn take(&mut self, o: Output) {
        match o {
            Output::Data(b) => {
                self.term.vt_write(&b);
                // Chunks end anywhere, mid-frame too: a program that sends a frame in pieces
                // (Kimi Code) would show half of one, mixing it with the last.
                let open = self.term.mode(Mode::SYNC_OUTPUT).unwrap_or(false);
                self.sync_since = open.then(|| self.sync_since.unwrap_or_else(Instant::now));
            }
            Output::Size(s, mine) => {
                self.elsewhere = (!mine && self.grid != Some(s)).then_some(s);
                let s = self.elsewhere.or(self.grid).unwrap_or(s);
                self.draw_at(s);
            }
            Output::Ended(code) => {
                self.attachment = None;
                self.link = Link::Ended(code);
            }
            Output::Lost => {
                self.attachment = None;
                if matches!(self.link, Link::Attached) {
                    self.link = Link::Lost(match talaria_core::peers::machine_of(&self.id) {
                        // The other Mac slept, quit Talaria or dropped off the network (ADR 0020).
                        Some(alias) => format!(
                            "Lost the connection to Talaria on {alias}. Click to connect again."
                        ),
                        None => "Lost Talaria's terminal host.".into(),
                    });
                }
            }
        }
    }

    fn draw_at(&mut self, s: Size) {
        let _ = self
            .term
            .resize(s.cols, s.rows, u32::from(s.cell_w), u32::from(s.cell_h));
    }

    /// Typing or clicking brings a terminal back from the phone: it takes this pane's size again.
    fn take_back(&mut self) {
        if self.elsewhere.take().is_some() {
            if let Some(g) = self.grid {
                self.draw_at(g);
                if let Some(a) = &mut self.attachment {
                    a.resize(g);
                }
            }
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        if let Some(a) = &mut self.attachment {
            a.write(bytes);
        }
    }

    /// What to paint: the screen, or while the program has a frame open, the last finished one.
    fn frame(&mut self, cx: &mut Context<Self>) -> Rc<Frame> {
        let now = Instant::now();
        if let (true, Some(last)) = (holding(self.sync_since, now), &self.last_frame) {
            let last = last.clone();
            if !self.hold_timer {
                self.hold_timer = true;
                let wait = self.sync_since.map_or(SYNC_HOLD, |s| {
                    (s + SYNC_HOLD).saturating_duration_since(now)
                });
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(wait).await;
                    let _ = this.update(cx, |v, cx| {
                        v.hold_timer = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            return last;
        }
        let f = Rc::new(self.read_frame());
        self.last_frame = Some(f.clone());
        f
    }

    /// Reads the screen into what to paint.
    fn read_frame(&mut self) -> Frame {
        let light = crate::theme::is_light();
        let key = (light, crate::theme::tint());
        if self.colors_light != Some(key) {
            let colors = (
                crate::theme::rgb_hex(THEME.text),
                crate::theme::rgb_hex(THEME.bg),
            );
            talaria_terminal::colors::apply_with(&mut self.term, light, Some(colors));
            self.colors_light = Some(key);
        }
        let mut out = Frame {
            marks: self.find_marks(),
            ..Frame::default()
        };
        let Ok(snap) = self.render.update(&self.term) else {
            return out;
        };
        let default_fg: Hsla = THEME.text.into();
        let default_bg: Hsla = THEME.bg.into();
        if let Ok(c) = snap.cursor() {
            if let (true, Some(vp)) = (c.visible, c.viewport) {
                let color = snap
                    .colors()
                    .ok()
                    .and_then(|c| c.cursor)
                    .map(hsla)
                    .unwrap_or(default_fg);
                out.cursor = Some((vp.x, vp.y, c.visual_style, color));
            }
        }
        let Ok(mut rows) = self.rows_it.update(&snap) else {
            return out;
        };
        let mut text = String::new();
        while let Some(row) = rows.next() {
            let mut paint = RowPaint::default();
            let Ok(mut cells) = self.cells_it.update(row) else {
                out.rows.push(paint);
                continue;
            };
            let mut col: u16 = 0;
            while let Some(cell) = cells.next() {
                let here = col;
                col += 1;
                let wide = cell
                    .raw_cell()
                    .and_then(|c| c.wide())
                    .unwrap_or(CellWide::Narrow);
                if matches!(wide, CellWide::SpacerTail | CellWide::SpacerHead) {
                    continue;
                }
                let span = if wide == CellWide::Wide { 2 } else { 1 };
                let style = if cell.has_styling().unwrap_or(false) {
                    cell.style().ok()
                } else {
                    None
                };
                let mut fg = cell
                    .fg_color()
                    .ok()
                    .flatten()
                    .map(hsla)
                    .unwrap_or(default_fg);
                let mut bg = cell.bg_color().ok().flatten().map(hsla);
                let inverse =
                    style.is_some_and(|s| s.inverse) ^ cell.is_selected().unwrap_or(false);
                if inverse {
                    let b = bg.unwrap_or(default_bg);
                    bg = Some(fg);
                    fg = b;
                }
                if style.is_some_and(|s| s.faint) {
                    fg.a *= 0.6;
                }
                if let Some(bg) = bg {
                    match paint.bgs.last_mut() {
                        Some((_, end, c)) if *end == here && *c == bg => *end = here + span,
                        _ => paint.bgs.push((here, here + span, bg)),
                    }
                }
                text.clear();
                if cell.graphemes_len().unwrap_or(0) > 0 {
                    let _ = cell.graphemes_utf8(&mut text);
                }
                if style.is_some_and(|s| s.invisible) || text.is_empty() {
                    text.clear();
                    text.push(' ');
                }
                let look = Look {
                    color: fg,
                    bold: style.is_some_and(|s| s.bold),
                    italic: style.is_some_and(|s| s.italic),
                    underline: style.is_some_and(|s| {
                        !matches!(s.underline, libghostty_vt::style::Underline::None)
                    }),
                    strike: style.is_some_and(|s| s.strikethrough),
                };
                // Wide characters stand alone so each lands on its own column; narrow runs share a line.
                match paint.segs.last_mut() {
                    Some(s)
                        if span == 1
                            && s.look == look
                            && s.col + s.text.chars().count() as u16 == here =>
                    {
                        s.text.push_str(&text)
                    }
                    _ => paint.segs.push(Seg {
                        col: here,
                        text: text.clone(),
                        look,
                    }),
                }
                if span == 2 {
                    // Nothing may join a wide character's segment.
                    paint.segs.push(Seg {
                        col: here + 2,
                        text: String::new(),
                        look: Look {
                            color: fg,
                            bold: false,
                            italic: false,
                            underline: false,
                            strike: false,
                        },
                    });
                }
            }
            paint
                .segs
                .retain(|s| !s.text.trim().is_empty() || s.look.underline || s.look.strike);
            out.rows.push(paint);
        }
        let _ = snap.clean();
        out
    }

    /// Whether the keyboard is in this terminal or its find bar.
    pub fn has_keys(&self, window: &Window, cx: &App) -> bool {
        self.focus.is_focused(window)
            || self
                .find
                .as_ref()
                .is_some_and(|f| f.field.read(cx).is_focused(window))
    }

    /// Makes the find bar if it is not open, with what was last looked for.
    fn ensure_find(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<()> {
        if self.find.is_some() {
            return Some(());
        }
        let search = Search::new(&self.term).ok()?;
        let last = self.last_find.clone();
        let field = cx.new(|cx| {
            let mut c = Composer::new(cx, "Find").find();
            c.set_text(&last, cx);
            c
        });
        let sub = cx.subscribe_in(&field, window, |v, _, ev: &ComposerEvent, window, cx| {
            v.find_event(ev, window, cx)
        });
        self.find = Some(Find {
            field,
            search,
            index: None,
            total: 0,
            low: false,
            _sub: sub,
        });
        self.look_for(&last);
        Some(())
    }

    /// ⌘F: opens the find bar (or selects its text when it is open) and gives it the keyboard.
    fn open_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ensure_find(window, cx).is_none() {
            return;
        }
        if let Some(f) = &self.find {
            let field = f.field.clone();
            field.update(cx, |c, cx| c.select_all_text(cx));
            field.read(cx).focus(window);
        }
        cx.notify();
    }

    /// ⌘G / ⇧⌘G: the next (older) or previous (newer) match; opens the bar when it is closed.
    fn find_again(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.find.is_none() {
            return self.open_find(window, cx);
        }
        self.step_find(back);
        cx.notify();
    }

    fn close_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.find.take() {
            self.last_find = f.field.read(cx).text().to_owned();
        }
        window.focus(&self.focus);
        crate::web_view::take_keyboard(window);
        cx.notify();
    }

    fn find_event(&mut self, ev: &ComposerEvent, window: &mut Window, cx: &mut Context<Self>) {
        match ev {
            ComposerEvent::Changed(text) => self.look_for(text),
            ComposerEvent::Submit(_) => self.step_find(false),
            ComposerEvent::SubmitBack => self.step_find(true),
            ComposerEvent::Interrupt => return self.close_find(window, cx),
            _ => return,
        }
        cx.notify();
    }

    /// Looks for `text` (ASCII letters in any case) and selects the newest match. The same text
    /// again (the caret moved) keeps the selected match.
    fn look_for(&mut self, text: &str) {
        let Some(f) = self.find.as_mut() else { return };
        let now = f.search.needle().ok().flatten().unwrap_or_default();
        if now == text.as_bytes() {
            return;
        }
        if f.search
            .set_needle(&mut self.term, text.as_bytes())
            .is_err()
        {
            return;
        }
        let _ = f.search.run(&self.term);
        f.total = f.search.total_matches().unwrap_or(0);
        f.index = None;
        let _ = self.term.set_selection(None);
        if !text.is_empty() {
            self.step_find(false);
        }
    }

    /// Selects the next match toward older output (`back`: toward newer), wrapping around, and
    /// scrolls to it when it is out of sight.
    fn step_find(&mut self, back: bool) {
        let Some(f) = self.find.as_mut() else { return };
        let picked = if back {
            f.search.select_prev(&self.term)
        } else {
            f.search.select_next(&self.term)
        };
        let mut index = None;
        if let Ok(Some(m)) = picked {
            index = m.index().ok();
            if let Ok(sel) = m.selection() {
                let _ = self.term.set_selection(Some(sel));
            }
        }
        f.index = index;
        f.total = f.search.total_matches().unwrap_or(f.total);
        // A match under the bar comes down into sight (when there is history above to show).
        let top = self.term.selection().ok().flatten().and_then(|sel| {
            self.term
                .point_from_grid_ref(sel.start(), Space::Viewport)
                .ok()
                .flatten()
        });
        if let Some(at) = top.filter(|at| at.y < FIND_ROWS) {
            let _ = self
                .term
                .scroll_viewport(ScrollViewport::Delta(-((FIND_ROWS - at.y) as isize)));
        }
        // None above (the start of the history): the bar moves to the bottom instead.
        let still = self.term.selection().ok().flatten().and_then(|sel| {
            self.term
                .point_from_grid_ref(sel.start(), Space::Viewport)
                .ok()
                .flatten()
        });
        if let Some(f) = self.find.as_mut() {
            f.low = still.is_some_and(|at| at.y < FIND_ROWS);
        }
    }

    /// Catches the search up with new output (before the bar's count is drawn).
    fn catch_up_find(&mut self) {
        let Some(f) = self.find.as_mut() else { return };
        if !matches!(f.search.needle(), Ok(Some(_))) {
            return;
        }
        let _ = f.search.feed(&self.term);
        // A bounded share of a long scrollback per frame; the rest comes with the next ones.
        for _ in 0..64 {
            if !matches!(f.search.tick(), Ok(Status::Running)) {
                break;
            }
        }
        // The selected match keeps its number: newer output does not move the selection, only
        // what counts as match 1, until the next step.
        f.total = f.search.total_matches().unwrap_or(f.total);
    }

    /// The matches on screen to tint, the selected one left out (it is drawn as the selection).
    fn find_marks(&mut self) -> Vec<(u32, u16, u16)> {
        match &self.find {
            Some(f) if matches!(f.search.needle(), Ok(Some(_))) => {
                viewport_marks(&self.term, &f.search, &mut self.find_buf)
            }
            _ => Vec::new(),
        }
    }

    /// `TALARIA_DEMO_FIND`: opens the bar on that text once the terminal shows it (without taking
    /// the keyboard: a demo window never does).
    fn demo_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = self.demo_find.clone() else {
            return;
        };
        if !matches!(self.link, Link::Attached) || self.ensure_find(window, cx).is_none() {
            return;
        }
        let Some(f) = self.find.as_mut() else { return };
        if f.field.read(cx).text() != text {
            f.field.update(cx, |c, cx| c.set_text(&text, cx));
        }
        if f.search
            .set_needle(&mut self.term, text.as_bytes())
            .is_err()
        {
            return;
        }
        let _ = f.search.run(&self.term);
        if f.search.total_matches().unwrap_or(0) > 0 {
            self.demo_find = None;
            self.step_find(false);
            if let Some(back) = std::env::var("TALARIA_DEMO_FIND_STEP")
                .ok()
                .and_then(|n| n.parse::<usize>().ok())
            {
                for _ in 0..back {
                    self.step_find(false);
                }
            }
            cx.notify();
        }
    }

    /// `TALARIA_DEMO_FIND_KEYS="cmd-f e r r o r enter escape"`: two seconds in, the pane takes the
    /// keyboard inside the window (a demo window still never takes the Mac's) and each key is
    /// dispatched as if typed, one a frame, through the keymap, the find field and the terminal's
    /// own handlers. Keys bound to nothing in the pane go to its program.
    fn demo_keys(&mut self, window: &mut Window) {
        if !matches!(self.link, Link::Attached) || self.started.elapsed().as_secs() < 2 {
            return;
        }
        let Some(keys) = self.demo_keys.take() else {
            return;
        };
        window.focus(&self.focus);
        window.on_next_frame(move |window, cx| press_keys(keys, window, cx));
    }

    fn find_bar(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let f = self.find.as_ref()?;
        let typed = !f.field.read(cx).text().is_empty();
        let count = match (typed, f.index, f.total) {
            (false, _, _) => String::new(),
            (true, _, 0) => "No matches".into(),
            (true, Some(i), n) => format!("{} of {n}", (i + 1).min(n)),
            (true, None, n) => format!("{n} found"),
        };
        let button = |id: &'static str, name: &'static str, tip: &'static str| {
            div()
                .id(id)
                .p(px(3.))
                .rounded_sm()
                .cursor_pointer()
                .hover(|s| s.bg(THEME.border))
                .tooltip(crate::root::tip(tip))
                .child(icon(name, 14., THEME.muted))
        };
        // Floats over the pane's top-right corner: taking rows from the pane would resize the
        // program (a full-screen one redraws) and restart the search.
        Some(
            div()
                .key_context("TerminalFind")
                .absolute()
                .map(|d| {
                    if f.low {
                        d.bottom(px(6.))
                    } else {
                        d.top(px(6.))
                    }
                })
                .right(px(14.))
                .flex()
                .items_center()
                .gap_2()
                .pl_2()
                .pr_1()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(THEME.border)
                .bg(THEME.panel)
                .shadow_md()
                .child(icon("search", 13., THEME.muted))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w(px(220.))
                        .text_sm()
                        .child(f.field.clone()),
                )
                .child(
                    div()
                        .min_w(px(72.))
                        .text_xs()
                        .text_color(THEME.muted)
                        .child(count),
                )
                .child(
                    button("find-older", "chevron-up", "Next match (Return, ⌘G)").on_click(
                        cx.listener(|v, _, _, cx| {
                            v.step_find(false);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    button(
                        "find-newer",
                        "chevron-down",
                        "Previous match (⇧Return, ⇧⌘G)",
                    )
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.step_find(true);
                        cx.notify();
                    })),
                )
                .child(
                    button("find-close", "x", "Close (Esc)")
                        .on_click(cx.listener(|v, _, w, cx| v.close_find(w, cx))),
                ),
        )
    }

    fn mods(m: &gpui::Modifiers) -> key::Mods {
        let mut out = key::Mods::empty();
        if m.shift {
            out |= key::Mods::SHIFT;
        }
        if m.alt {
            out |= key::Mods::ALT;
        }
        if m.control {
            out |= key::Mods::CTRL;
        }
        if m.platform {
            out |= key::Mods::SUPER;
        }
        out
    }

    fn on_key(&mut self, ev: &KeyDownEvent, cx: &mut Context<Self>) {
        let ks = &ev.keystroke;
        let m = &ks.modifiers;
        if m.platform {
            match ks.key.as_str() {
                "c" => self.copy(cx),
                "v" => self.paste(cx),
                _ => return, // the app's: ⌘N, ⌘K, ⌘W…
            }
            cx.stop_propagation();
            return;
        }
        if !matches!(self.link, Link::Attached) {
            return;
        }
        cx.stop_propagation();
        self.take_back();
        let Some((k, unshifted)) = map_key(&ks.key) else {
            // A key libghostty does not name: send what it types.
            if let Some(t) = ks.key_char.as_deref() {
                self.send(t.as_bytes());
            }
            return;
        };
        let mods = Self::mods(m);
        let text = ks
            .key_char
            .clone()
            .filter(|t| !t.chars().any(char::is_control) && !m.control);
        let mut consumed = key::Mods::empty();
        if text.is_some() && unshifted != '\0' {
            consumed |= mods & (key::Mods::SHIFT | key::Mods::ALT);
        }
        self.key_event
            .set_action(if ev.is_held {
                key::Action::Repeat
            } else {
                key::Action::Press
            })
            .set_key(k)
            .set_mods(mods)
            .set_consumed_mods(consumed)
            .set_unshifted_codepoint(unshifted)
            .set_utf8(text.clone());
        let mut out = Vec::new();
        let _ = self
            .keys
            .set_options_from_terminal(&self.term)
            .encode_to_vec(&self.key_event, &mut out);
        if out.is_empty() {
            if let Some(t) = text {
                out.extend_from_slice(t.as_bytes());
            }
        }
        // Typing brings the view back to the bottom and drops a selection.
        let _ = self.term.scroll_viewport(ScrollViewport::Bottom);
        let _ = self.term.set_selection(None);
        self.send(&out);
        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let Ok(Some(sel)) = self.term.selection() else {
            return;
        };
        if let Some(s) = text_of(&self.term, sel).filter(|s| !s.is_empty()) {
            cx.write_to_clipboard(ClipboardItem::new_string(s));
        }
    }

    /// ⌘-click at `pos`: tells the window what is under it (`TerminalEvent::CommandClick`).
    fn command_click(&mut self, pos: (f32, f32), cx: &mut Context<Self>) {
        let point = self.viewport_point(pos.0, pos.1);
        let Some(c) = click_at(&self.term, point) else {
            return;
        };
        cx.emit(TerminalEvent::CommandClick {
            pane: self.id.clone(),
            line: c.line,
            col: c.col,
            hyperlink: c.hyperlink,
            pwd: c.pwd,
        });
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) else {
            return;
        };
        self.paste_text(&text, cx);
    }

    /// Pastes `text` into the program: bracketed when it asked for that, escape characters removed
    /// (`talaria_terminal::drop::frame_paste`). ⌘V and dropped files both come here.
    pub fn paste_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.take_back();
        let bracketed = self.term.mode(Mode::BRACKETED_PASTE).unwrap_or(false);
        let out = talaria_terminal::drop::frame_paste(text, bracketed);
        let _ = self.term.scroll_viewport(ScrollViewport::Bottom);
        self.send(&out);
        cx.notify();
    }

    /// The cell size libghostty is told: whole pixels, as the host reports it to programs
    /// (`talaria_terminal::grid` rounds the same way).
    fn cell_px(&self) -> (u32, u32) {
        (
            (f32::from(self.cell.width).round() as u32).max(1),
            (f32::from(self.cell.height).round() as u32).max(1),
        )
    }

    /// A window position inside the canvas, in a space where each cell is `cell_px` wide and
    /// tall. The drawn cell is fractional (a 13 pt glyph is about 7.8 px wide), and libghostty's
    /// mouse encoder and selection gestures take whole-pixel cells: raw pixels against a
    /// truncated width put the column further right the further right the pointer goes.
    fn local(&self, p: gpui::Point<Pixels>) -> (f32, f32) {
        let (w, h) = self.cell_px();
        let x = f32::from(p.x - self.bounds.origin.x) / f32::from(self.cell.width).max(1.);
        let y = f32::from(p.y - self.bounds.origin.y) / f32::from(self.cell.height).max(1.);
        (x * w as f32, y * h as f32)
    }

    fn viewport_point(&self, x: f32, y: f32) -> GPoint {
        let cols = self.term.cols().unwrap_or(1);
        let rows = self.term.rows().unwrap_or(1);
        let (w, h) = self.cell_px();
        let cx = (x / w as f32).clamp(0., f32::from(cols.saturating_sub(1))) as u16;
        let cy = (y / h as f32).clamp(0., f32::from(rows.saturating_sub(1))) as u32;
        GPoint::Viewport(Coordinate { x: cx, y: cy })
    }

    /// Whether the program wants the mouse (and Shift is not held to select anyway).
    fn mouse_to_program(&self, m: &gpui::Modifiers) -> bool {
        !m.shift && self.term.is_mouse_tracking().unwrap_or(false)
    }

    fn encode_mouse(
        &mut self,
        action: mouse::Action,
        button: Option<mouse::Button>,
        pos: (f32, f32),
        m: &gpui::Modifiers,
        pressed: bool,
    ) {
        let (cw, ch) = self.cell_px();
        let (w, h) = (
            f32::from(self.bounds.size.width) / f32::from(self.cell.width).max(1.) * cw as f32,
            f32::from(self.bounds.size.height) / f32::from(self.cell.height).max(1.) * ch as f32,
        );
        self.mouse_event
            .set_action(action)
            .set_button(button)
            .set_mods(Self::mods(m))
            .set_position(mouse::Position { x: pos.0, y: pos.1 });
        let sized = self
            .mice
            .set_options_from_terminal(&self.term)
            .set_size(mouse::EncoderSize {
                screen_width: w as u32,
                screen_height: h as u32,
                cell_width: cw,
                cell_height: ch,
                padding_top: 0,
                padding_bottom: 0,
                padding_left: 0,
                padding_right: 0,
            });
        let Ok(enc) = sized else { return };
        enc.set_any_button_pressed(pressed)
            .set_track_last_cell(true);
        let mut out = Vec::new();
        let _ = self.mice.encode_to_vec(&self.mouse_event, &mut out);
        self.send(&out);
    }

    fn on_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        crate::web_view::take_keyboard(window);
        // A remote pane that lost its connection connects again on a click (ADR 0020).
        if matches!(self.link, Link::Lost(_)) && talaria_core::peers::machine_of(&self.id).is_some()
        {
            if let Some(grid) = self.grid {
                self.attach(grid, cx);
                return;
            }
        }
        self.take_back();
        let pos = self.local(ev.position);
        // ⌘-click opens what is under the pointer, even in a program that takes the mouse.
        self.link_press = ev.modifiers.platform && !ev.modifiers.shift && !ev.modifiers.alt;
        if self.link_press {
            self.command_click(pos, cx);
            return;
        }
        if self.mouse_to_program(&ev.modifiers) {
            self.encode_mouse(
                mouse::Action::Press,
                Some(mouse::Button::Left),
                pos,
                &ev.modifiers,
                true,
            );
            return;
        }
        let point = self.viewport_point(pos.0, pos.1);
        let width = f64::from(self.cell_px().0);
        let elapsed = self.started.elapsed();
        if let Ok(grid_ref) = self.term.grid_ref(point) {
            let sel = self
                .press
                .set_repeat_distance(width)
                .and_then(|p| p.set_time(elapsed))
                .and_then(|p| p.set_position(f64::from(pos.0), f64::from(pos.1)))
                .and_then(|p| p.apply(&mut self.gesture, &self.term, grid_ref));
            if let Ok(sel) = sel {
                let _ = self.term.set_selection(sel);
            }
        }
        self.selecting = true;
        cx.notify();
    }

    fn on_move(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        // A file (or divider) dragged across the pane comes as left-button moves: not the program's.
        if cx.has_active_drag() {
            return;
        }
        let pos = self.local(ev.position);
        if self.mouse_to_program(&ev.modifiers) {
            let pressed = ev.pressed_button.is_some();
            let button = ev.pressed_button.map(|_| mouse::Button::Left);
            self.encode_mouse(mouse::Action::Motion, button, pos, &ev.modifiers, pressed);
            return;
        }
        if self.link_press || !self.selecting || ev.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let point = self.viewport_point(pos.0, pos.1);
        let (cw, ch) = self.cell_px();
        let geometry = Geometry {
            columns: u32::from(self.term.cols().unwrap_or(1)),
            cell_width: cw,
            padding_left: 0,
            screen_height: ((f32::from(self.bounds.size.height)
                / f32::from(self.cell.height).max(1.)
                * ch as f32) as u32)
                .max(1),
        };
        if let Ok(grid_ref) = self.term.grid_ref(point) {
            let sel = self
                .drag
                .set_rectangle(ev.modifiers.alt)
                .and_then(|d| d.set_position(f64::from(pos.0), f64::from(pos.1)))
                .and_then(|d| d.apply(&mut self.gesture, &self.term, grid_ref, geometry));
            if let Ok(sel) = sel {
                let _ = self.term.set_selection(sel);
            }
        }
        cx.notify();
    }

    fn on_up(&mut self, ev: &MouseUpEvent, cx: &mut Context<Self>) {
        if cx.has_active_drag() || std::mem::take(&mut self.link_press) {
            return;
        }
        let pos = self.local(ev.position);
        if self.mouse_to_program(&ev.modifiers) {
            self.encode_mouse(
                mouse::Action::Release,
                Some(mouse::Button::Left),
                pos,
                &ev.modifiers,
                false,
            );
            return;
        }
        if self.selecting {
            self.selecting = false;
            let point = self.viewport_point(pos.0, pos.1);
            let grid_ref = self.term.grid_ref(point).ok();
            let _ = self.release.apply(&mut self.gesture, &self.term, grid_ref);
            cx.notify();
        }
    }

    fn on_scroll(&mut self, ev: &ScrollWheelEvent, cx: &mut Context<Self>) {
        let lines = match ev.delta {
            ScrollDelta::Lines(p) => p.y,
            ScrollDelta::Pixels(p) => f32::from(p.y) / f32::from(self.cell.height).max(1.),
        };
        self.scroll_rest += lines;
        let whole = self.scroll_rest.trunc();
        if whole == 0. {
            return;
        }
        self.scroll_rest -= whole;
        if self.mouse_to_program(&ev.modifiers) {
            let pos = self.local(ev.position);
            let button = if whole > 0. {
                mouse::Button::Four
            } else {
                mouse::Button::Five
            };
            for _ in 0..(whole.abs() as usize).min(10) {
                self.encode_mouse(
                    mouse::Action::Press,
                    Some(button),
                    pos,
                    &ev.modifiers,
                    false,
                );
                self.encode_mouse(
                    mouse::Action::Release,
                    Some(button),
                    pos,
                    &ev.modifiers,
                    false,
                );
            }
        } else if self.term.active_screen().ok() == Some(libghostty_vt::screen::Screen::Alternate) {
            // A full-screen program that does not take the mouse: arrow keys, as other terminals do.
            let up = whole > 0.;
            let seq: &[u8] = match (up, self.term.mode(Mode::DECCKM).unwrap_or(false)) {
                (true, true) => b"\x1bOA",
                (true, false) => b"\x1b[A",
                (false, true) => b"\x1bOB",
                (false, false) => b"\x1b[B",
            };
            for _ in 0..(whole.abs() as usize).min(10) {
                self.send(seq);
            }
        } else {
            let _ = self
                .term
                .scroll_viewport(ScrollViewport::Delta(-(whole as isize)));
            cx.notify();
        }
    }

    fn banner(&self) -> Option<String> {
        match &self.link {
            Link::Ended(Some(0)) | Link::Ended(None) => Some("This terminal has ended.".into()),
            Link::Ended(Some(code)) => Some(format!("This terminal has ended (exit code {code}).")),
            Link::Lost(e) => Some(e.clone()),
            _ if self.elsewhere.is_some() => Some(
                "In use on your phone, so it is sized for the phone. Type or click in it to bring it \
                 back here."
                    .into(),
            ),
            _ => None,
        }
    }
}

fn mono(bold: bool, italic: bool) -> Font {
    let mut f = gpui::font(MONO);
    if bold {
        f.weight = FontWeight::BOLD;
    }
    if italic {
        f.style = FontStyle::Italic;
    }
    f
}

impl Render for TerminalView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.demo_find(_window, cx);
        self.demo_keys(_window);
        self.catch_up_find();
        let this = cx.entity().downgrade();
        let focused = self.focus.is_focused(_window);
        let banner = self.banner();
        let find_bar = self.find_bar(cx);
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(THEME.bg)
            .on_action(cx.listener(|v, _: &a::FindInTerminal, w, cx| v.open_find(w, cx)))
            .on_action(cx.listener(|v, _: &a::FindNext, w, cx| v.find_again(false, w, cx)))
            .on_action(cx.listener(|v, _: &a::FindPrevious, w, cx| v.find_again(true, w, cx)))
            .child(
                div()
                    .id(SharedString::from(format!("term-{}", self.id)))
                    .flex_1()
                    .min_h_0()
                    .p(px(PAD))
                    .track_focus(&self.focus)
                    .key_context("Terminal")
                    .cursor_text()
                    .on_key_down(cx.listener(|v, ev: &KeyDownEvent, _, cx| v.on_key(ev, cx)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|v, ev: &MouseDownEvent, w, cx| v.on_down(ev, w, cx)),
                    )
                    .on_mouse_move(cx.listener(|v, ev: &MouseMoveEvent, _, cx| v.on_move(ev, cx)))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|v, ev: &MouseUpEvent, _, cx| v.on_up(ev, cx)),
                    )
                    .on_scroll_wheel(
                        cx.listener(|v, ev: &ScrollWheelEvent, _, cx| v.on_scroll(ev, cx)),
                    )
                    .child(
                        canvas(
                            move |bounds, window, cx| {
                                let font_size = px(FONT_SIZE);
                                let ts = window.text_system();
                                let id = ts.resolve_font(&mono(false, false));
                                let width = ts
                                    .advance(id, font_size, 'M')
                                    .map(|s| s.width)
                                    .unwrap_or(px(8.));
                                let cell = size(width, px((FONT_SIZE * 1.3).round()));
                                this.update(cx, |v, cx| {
                                    v.fit(bounds, cell, cx);
                                    (v.frame(cx), cell)
                                })
                                .unwrap_or_else(|_| (Rc::new(Frame::default()), cell))
                            },
                            move |bounds,
                                  (frame, cell): (Rc<Frame>, gpui::Size<Pixels>),
                                  window,
                                  cx| {
                                let font_size = px(FONT_SIZE);
                                let origin = bounds.origin;
                                let at = |col: u16, row: usize| {
                                    point(
                                        origin.x + cell.width * f32::from(col),
                                        origin.y + cell.height * row as f32,
                                    )
                                };
                                for (y, row) in frame.rows.iter().enumerate() {
                                    for &(a, b, c) in &row.bgs {
                                        window.paint_quad(fill(
                                            Bounds::new(
                                                at(a, y),
                                                size(cell.width * f32::from(b - a), cell.height),
                                            ),
                                            c,
                                        ));
                                    }
                                }
                                for &(y, a, b) in &frame.marks {
                                    window.paint_quad(fill(
                                        Bounds::new(
                                            at(a, y as usize),
                                            size(cell.width * f32::from(b - a), cell.height),
                                        ),
                                        THEME.selection,
                                    ));
                                }
                                if let Some((x, y, style, color)) = frame.cursor {
                                    let o = at(x, usize::from(y));
                                    let b = match (focused, style) {
                                        (true, CursorStyle::Bar) => {
                                            Bounds::new(o, size(px(2.), cell.height))
                                        }
                                        (true, CursorStyle::Underline) => Bounds::new(
                                            point(o.x, o.y + cell.height - px(2.)),
                                            size(cell.width, px(2.)),
                                        ),
                                        _ => Bounds::new(o, cell),
                                    };
                                    if focused && !matches!(style, CursorStyle::BlockHollow) {
                                        let mut c = color;
                                        c.a *= 0.75;
                                        window.paint_quad(fill(b, c));
                                    } else {
                                        window.paint_quad(gpui::outline(
                                            b,
                                            color,
                                            gpui::BorderStyle::Solid,
                                        ));
                                    }
                                }
                                for (y, row) in frame.rows.iter().enumerate() {
                                    for s in &row.segs {
                                        let run = TextRun {
                                            len: s.text.len(),
                                            font: mono(s.look.bold, s.look.italic),
                                            color: s.look.color,
                                            background_color: None,
                                            underline: s.look.underline.then(|| UnderlineStyle {
                                                thickness: px(1.),
                                                color: Some(s.look.color),
                                                wavy: false,
                                            }),
                                            strikethrough: s.look.strike.then(|| {
                                                StrikethroughStyle {
                                                    thickness: px(1.),
                                                    color: Some(s.look.color),
                                                }
                                            }),
                                        };
                                        let line = window.text_system().shape_line(
                                            SharedString::from(s.text.clone()),
                                            font_size,
                                            &[run],
                                            None,
                                        );
                                        let _ = line.paint(at(s.col, y), cell.height, window, cx);
                                    }
                                }
                            },
                        )
                        .size_full(),
                    ),
            )
            .children(find_bar)
            .when_some(banner, |d, b| {
                d.child(
                    div()
                        .px_3()
                        .py_2()
                        .border_t_1()
                        .border_color(THEME.border)
                        .text_sm()
                        .text_color(THEME.muted)
                        .child(b),
                )
            })
    }
}

fn press_keys(mut keys: Vec<gpui::Keystroke>, window: &mut Window, cx: &mut App) {
    if keys.is_empty() {
        return;
    }
    window.dispatch_keystroke(keys.remove(0), cx);
    window.refresh();
    // A frame between keys, so what a key opened is drawn (and can take keys) before the next.
    window.on_next_frame(move |window, _| {
        window.refresh();
        window.on_next_frame(move |window, cx| press_keys(keys, window, cx));
    });
}

/// gpui's key name to libghostty's key and the character it types unshifted ('\0' for none).
fn map_key(k: &str) -> Option<(key::Key, char)> {
    use key::Key as K;
    let named = match k {
        "enter" => K::Enter,
        "tab" => K::Tab,
        "space" => return Some((K::Space, ' ')),
        "backspace" => K::Backspace,
        "escape" => K::Escape,
        "delete" => K::Delete,
        "insert" => K::Insert,
        "up" => K::ArrowUp,
        "down" => K::ArrowDown,
        "left" => K::ArrowLeft,
        "right" => K::ArrowRight,
        "home" => K::Home,
        "end" => K::End,
        "pageup" => K::PageUp,
        "pagedown" => K::PageDown,
        "f1" => K::F1,
        "f2" => K::F2,
        "f3" => K::F3,
        "f4" => K::F4,
        "f5" => K::F5,
        "f6" => K::F6,
        "f7" => K::F7,
        "f8" => K::F8,
        "f9" => K::F9,
        "f10" => K::F10,
        "f11" => K::F11,
        "f12" => K::F12,
        _ => {
            let mut chars = k.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else {
                return None;
            };
            let key = match c {
                'a' => K::A,
                'b' => K::B,
                'c' => K::C,
                'd' => K::D,
                'e' => K::E,
                'f' => K::F,
                'g' => K::G,
                'h' => K::H,
                'i' => K::I,
                'j' => K::J,
                'k' => K::K,
                'l' => K::L,
                'm' => K::M,
                'n' => K::N,
                'o' => K::O,
                'p' => K::P,
                'q' => K::Q,
                'r' => K::R,
                's' => K::S,
                't' => K::T,
                'u' => K::U,
                'v' => K::V,
                'w' => K::W,
                'x' => K::X,
                'y' => K::Y,
                'z' => K::Z,
                '0' => K::Digit0,
                '1' => K::Digit1,
                '2' => K::Digit2,
                '3' => K::Digit3,
                '4' => K::Digit4,
                '5' => K::Digit5,
                '6' => K::Digit6,
                '7' => K::Digit7,
                '8' => K::Digit8,
                '9' => K::Digit9,
                '-' => K::Minus,
                '=' => K::Equal,
                '[' => K::BracketLeft,
                ']' => K::BracketRight,
                '\\' => K::Backslash,
                ';' => K::Semicolon,
                '\'' => K::Quote,
                ',' => K::Comma,
                '.' => K::Period,
                '/' => K::Slash,
                '`' => K::Backquote,
                _ => return None,
            };
            return Some((key, c));
        }
    };
    Some((named, '\0'))
}

/// The find matches on screen as spans to tint (row, first column, column after the last; a match
/// wrapped over rows gives one span a row), leaving out the terminal's selection (the selected
/// match, drawn as the selection).
fn viewport_marks(
    term: &Terminal<'_>,
    search: &Search<'_>,
    buf: &mut MatchBuffer,
) -> Vec<(u32, u16, u16)> {
    let mut out = Vec::new();
    let cols = term.cols().unwrap_or(0);
    let rows = u32::from(term.rows().unwrap_or(0));
    let current = term.selection().ok().flatten();
    let Ok(found) = search.viewport_matches(term, buf) else {
        return out;
    };
    for m in found {
        if current
            .as_ref()
            .is_some_and(|c| m.equals(c).unwrap_or(false))
        {
            continue;
        }
        let (Ok(Some(a)), Ok(Some(b))) = (
            term.point_from_grid_ref(m.start(), Space::Viewport),
            term.point_from_grid_ref(m.end(), Space::Viewport),
        ) else {
            continue;
        };
        for y in a.y..=b.y.min(rows.saturating_sub(1)) {
            let from = if y == a.y { a.x } else { 0 };
            let to = if y == b.y { b.x + 1 } else { cols };
            if to > from {
                out.push((y, from, to));
            }
        }
    }
    out
}

/// The plain text of `sel`, soft-wrapped rows joined.
fn text_of(term: &Terminal<'_>, sel: Selection<'_>) -> Option<String> {
    let mut f = libghostty_vt::fmt::Formatter::new(term).ok()?;
    f.set_format(libghostty_vt::fmt::Format::Plain)
        .and_then(|f| f.set_unwrap(true))
        .and_then(|f| f.set_selection(Some(sel)))
        .ok()?;
    let b = f.format_alloc(None).ok()?;
    Some(String::from_utf8_lossy(&b).into_owned())
}

/// What a ⌘-click at a cell found: its logical line, its place in it, the cell's OSC 8 link and the
/// folder the shell reported.
#[derive(Debug, PartialEq, Eq)]
struct Click {
    line: String,
    col: usize,
    hyperlink: Option<String>,
    pwd: Option<String>,
}

/// The ⌘-click at `point`, or None on a blank cell with no link.
fn click_at(term: &Terminal<'_>, point: GPoint) -> Option<Click> {
    let at = term.grid_ref(point).ok()?;
    let hyperlink = {
        let mut buf = vec![0u8; 2048];
        let n = match at.hyperlink_uri(&mut buf) {
            Err(libghostty_vt::Error::OutOfSpace { required }) if required <= 65536 => {
                buf.resize(required, 0);
                at.hyperlink_uri(&mut buf).unwrap_or(0)
            }
            r => r.unwrap_or(0),
        };
        (n > 0).then(|| String::from_utf8_lossy(&buf[..n]).into_owned())
    };
    // A blank or a space is nothing (the text before it loses its trailing blanks, so its place
    // would land on the character before).
    let on_text = at
        .cell()
        .and_then(|c| Ok(c.has_text()? && !c.codepoint()?.is_whitespace()))
        .unwrap_or(false);
    let (line, col) = if on_text {
        let line = term
            .select_line(at)
            .finish()
            .ok()
            .flatten()?
            .to_ordered(Order::Forward)
            .ok()?;
        let start = line.start();
        let text = text_of(term, line)?;
        let before = text_of(term, Selection::new(term, start, at, false))?;
        (text, before.chars().count().saturating_sub(1))
    } else {
        hyperlink.as_ref()?;
        (String::new(), 0)
    };
    let pwd = term.pwd().ok().and_then(|p| {
        let p = String::from_utf8_lossy(p).into_owned();
        if p.starts_with("file://") {
            talaria_rex::path_from_file_url(&p)
        } else {
            p.starts_with('/').then_some(p)
        }
    });
    Some(Click {
        line,
        col,
        hyperlink,
        pwd,
    })
}

#[cfg(test)]
mod find_tests {
    use super::*;

    #[test]
    fn matches_on_screen_are_tinted_but_the_selected_one() {
        // 10 columns: the second "needle" wraps from row 1 onto row 2.
        let mut term = Terminal::new(10, 5).unwrap();
        term.vt_write(b"needle\r\nabcdeNEEDLE\r\nxx");
        let mut search = Search::new(&term).unwrap();
        search.set_needle(&mut term, b"needle").unwrap();
        search.run(&term).unwrap();
        assert_eq!(search.total_matches().unwrap(), 2);
        let mut buf = MatchBuffer::new();
        let mut all = viewport_marks(&term, &search, &mut buf);
        all.sort();
        assert_eq!(all, [(0, 0, 6), (1, 5, 10), (2, 0, 1)]);
        // The newest match is selected first: it is drawn as the selection, not tinted.
        let m = search.select_next(&term).unwrap().unwrap();
        assert_eq!(m.index().unwrap(), 0);
        let sel = m.selection().unwrap();
        term.set_selection(Some(sel)).unwrap();
        assert_eq!(viewport_marks(&term, &search, &mut buf), [(0, 0, 6)]);
    }
}

#[cfg(test)]
mod click_tests {
    use super::*;

    fn at(term: &Terminal<'_>, x: u16, y: u32) -> Option<Click> {
        click_at(term, GPoint::Viewport(Coordinate { x, y }))
    }

    #[test]
    fn a_click_finds_its_line_and_place() {
        let mut term = Terminal::new(20, 6).unwrap();
        // Row 0, then a 26-character word that wraps onto row 2.
        term.vt_write(b"$ cat notes.md\r\nsee https://example.dev/abc ok\r\n");
        let c = at(&term, 8, 0).unwrap();
        assert_eq!(c.line, "$ cat notes.md");
        assert_eq!(c.col, 8);
        assert_eq!(
            talaria_core::terminal_links::word_at(&c.line, c.col),
            Some("notes.md")
        );
        // On the wrapped part, row 2: the whole link.
        let c = at(&term, 2, 2).unwrap();
        assert_eq!(c.line, "see https://example.dev/abc ok");
        assert_eq!(c.col, 22);
        assert_eq!(
            talaria_core::terminal_links::word_at(&c.line, c.col),
            Some("https://example.dev/abc")
        );
        assert_eq!(at(&term, 1, 0), None, "a space");
        assert_eq!(at(&term, 17, 0), None, "past the end of the text");
        // The last character of a row: its place is still exact.
        assert_eq!(at(&term, 13, 0).unwrap().col, 13);
        assert_eq!(at(&term, 5, 4), None, "an empty row");
    }

    #[test]
    fn a_programs_link_and_folder() {
        let mut term = Terminal::new(40, 4).unwrap();
        term.vt_write(b"\x1b]7;file://lab/Users/me/kraft\x07");
        term.vt_write(b"\x1b]8;;https://example.dev/pr/12\x1b\\PR #12\x1b]8;;\x1b\\ merged");
        let c = at(&term, 1, 0).unwrap();
        assert_eq!(c.hyperlink.as_deref(), Some("https://example.dev/pr/12"));
        assert_eq!(c.pwd.as_deref(), Some("/Users/me/kraft"));
        assert_eq!(at(&term, 10, 0).unwrap().hyperlink, None);
    }
}

#[cfg(test)]
mod sync_tests {
    use super::*;

    /// A frame sent in two pieces: between them the frame is open, so the view keeps the last
    /// finished one; the end marker lets it draw; a frame never closed holds a second at most.
    #[test]
    fn a_half_written_frame_is_held_back() {
        let mut term = Terminal::new(10, 3).unwrap();
        let open = |t: &Terminal| t.mode(Mode::SYNC_OUTPUT).unwrap();
        term.vt_write(b"\x1b[?2026h\x1b[2J\x1b[1;1Hnew top");
        assert!(open(&term));
        let t0 = Instant::now();
        assert!(holding(
            Some(t0),
            t0 + std::time::Duration::from_millis(900)
        ));
        term.vt_write(b"\x1b[3;1Hnew end\x1b[?2026l");
        assert!(!open(&term));
        assert!(!holding(None, t0));
        assert!(!holding(Some(t0), t0 + SYNC_HOLD));
    }
}
