//! The message box: a wrapping multi-line text field with selection, undo, word and line motion,
//! mouse selection and input-method (IME) composition. The editing rules live in
//! `talaria_core::editor`; this file maps them to pixels and platform events.

use std::ops::Range;

use gpui::{
    div, fill, point, prelude::*, px, relative, size, App, AvailableSpace, Bounds, ClipboardItem,
    Context, Element, ElementId, ElementInputHandler, Entity, EntityInputHandler, EventEmitter,
    FocusHandle, Focusable, GlobalElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollHandle, ShapedLine, SharedString, Style, TextRun,
    UTF16Selection, UnderlineStyle, Window, WrappedLine,
};
use talaria_core::editor::Editor;

use crate::{actions as a, theme::THEME};

pub struct Composer {
    ed: Editor,
    focus: FocusHandle,
    placeholder: SharedString,
    layout: Option<Layout>,
    selecting: bool,
    /// The x the caret keeps while moving up and down through lines of different lengths.
    goal_x: Option<Pixels>,
    /// A completion menu is open: some keys belong to it.
    menu: bool,
    /// A secret (an API key): drawn as one `*` per byte (so positions line up), never copied or cut.
    secret: bool,
    /// Return adds a line instead of submitting (a scheduled task's prompt).
    multiline: bool,
    /// A find field: Shift-Return goes back (`SubmitBack`) instead of adding a line.
    find: bool,
    /// The box's own scrolling, once the text is taller than it.
    scroll: ScrollHandle,
    /// The caret moved or the text changed: the next layout scrolls the caret into sight. Left
    /// alone otherwise, so the trackpad can scroll away from the caret.
    reveal: bool,
}

pub enum ComposerEvent {
    Submit(String),
    /// Shift-Return in a find field: the previous match.
    SubmitBack,
    Interrupt,
    /// The text changed by typing or editing (not by `set_text`).
    Changed(String),
    /// A menu is open over the composer: arrow keys move in it, Tab/Enter accept, Esc dismisses.
    MenuMove(i32),
    MenuAccept,
    MenuDismiss,
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Focusable for Composer {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

/// The last laid-out text, kept for mouse hit-testing and vertical motion.
struct Layout {
    lines: Vec<WrappedLine>,
    /// Byte offset where each line starts.
    starts: Vec<usize>,
    origin: Point<Pixels>,
    line_height: Pixels,
}

impl Layout {
    fn line_top(&self, i: usize) -> Pixels {
        self.lines[..i]
            .iter()
            .fold(px(0.), |a, l| a + l.size(self.line_height).height)
    }

    fn index_for_point(&self, p: Point<Pixels>, text_len: usize) -> usize {
        let rel = p - self.origin;
        let mut top = px(0.);
        for (i, l) in self.lines.iter().enumerate() {
            let h = l.size(self.line_height).height;
            if rel.y < top + h {
                let local = point(rel.x, rel.y - top);
                let idx = l
                    .closest_index_for_position(local, self.line_height)
                    .unwrap_or_else(|e| e);
                return (self.starts[i] + idx).min(text_len);
            }
            top += h;
        }
        text_len
    }

    /// Position of a byte offset relative to the text origin.
    fn point_for_index(&self, idx: usize) -> Point<Pixels> {
        let mut i = self.starts.partition_point(|&s| s <= idx).saturating_sub(1);
        i = i.min(self.lines.len().saturating_sub(1));
        let local = idx.saturating_sub(self.starts[i]);
        let p = self.lines[i]
            .position_for_index(local, self.line_height)
            .unwrap_or_default();
        point(p.x, self.line_top(i) + p.y)
    }
}

impl Composer {
    pub fn new(cx: &mut Context<Self>, placeholder: &str) -> Self {
        Self {
            ed: Editor::new(),
            focus: cx.focus_handle(),
            placeholder: placeholder.to_owned().into(),
            layout: None,
            selecting: false,
            goal_x: None,
            menu: false,
            secret: false,
            multiline: false,
            find: false,
            scroll: ScrollHandle::new(),
            reveal: false,
        }
    }

    /// A field where Return adds a line.
    pub fn multiline(mut self) -> Self {
        self.multiline = true;
        self
    }

    /// A find field: Return and Shift-Return step through matches; it never holds a line break.
    pub fn find(mut self) -> Self {
        self.find = true;
        self
    }

    /// Selects all its text (⌘F again in a find field).
    pub fn select_all_text(&mut self, cx: &mut Context<Self>) {
        self.ed.select_all();
        cx.notify();
    }

    /// A field for a secret: masked on screen and kept off the clipboard.
    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    /// The text as drawn: the real text, or its mask.
    fn shown(&self) -> SharedString {
        if self.secret {
            "*".repeat(self.ed.text().len()).into()
        } else {
            self.ed.text().to_owned().into()
        }
    }

    pub fn set_menu(&mut self, open: bool) {
        self.menu = open;
    }

    pub fn menu_open(&self) -> bool {
        self.menu
    }

    /// Whether this box has the keyboard.
    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Where the box was drawn last frame, in window coordinates.
    pub fn drawn_bounds(&self) -> Bounds<Pixels> {
        self.scroll.bounds()
    }

    /// An input method is composing text in this box (its keys are the input method's).
    pub fn composing(&self) -> bool {
        self.ed.marked().is_some()
    }

    pub fn focus(&self, window: &mut Window) {
        window.focus(&self.focus);
        crate::web_view::take_keyboard(window);
    }

    pub fn text(&self) -> &str {
        self.ed.text()
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.ed.reset(text);
        self.goal_x = None;
        self.reveal = true;
        cx.notify();
    }

    /// Adds `text` at the end (a space between, when needed) as the user's own edit: the draft is
    /// saved, and the cursor goes to the end.
    pub fn append(&mut self, text: &str, cx: &mut Context<Self>) {
        let now = self.ed.text();
        let sep = if now.is_empty() || now.ends_with(char::is_whitespace) {
            ""
        } else {
            " "
        };
        let joined = format!("{now}{sep}{text}");
        self.ed.reset(&joined);
        self.touched(cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_text("", cx);
    }

    fn touched(&mut self, cx: &mut Context<Self>) {
        self.goal_x = None;
        self.reveal = true;
        cx.emit(ComposerEvent::Changed(self.ed.text().to_owned()));
        cx.notify();
    }

    fn vertical(&mut self, dir: i32, extend: bool, cx: &mut Context<Self>) {
        let Some(layout) = &self.layout else { return };
        let here = layout.point_for_index(self.ed.head());
        let goal = *self.goal_x.get_or_insert(here.x);
        let target_y = here.y + layout.line_height * dir as f32 + layout.line_height * 0.5;
        let total: Pixels = layout.line_top(layout.lines.len());
        let to = if target_y < px(0.) {
            0
        } else if target_y >= total {
            self.ed.text().len()
        } else {
            layout.index_for_point(layout.origin + point(goal, target_y), self.ed.text().len())
        };
        self.ed.move_to(to, extend);
        self.reveal = true;
        cx.notify();
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if self.ed.has_selection() && !self.secret {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.ed.selected_text().to_owned(),
            ));
        }
    }

    fn on_mouse_down(&mut self, ev: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus);
        crate::web_view::take_keyboard(window);
        let Some(layout) = &self.layout else { return };
        let idx = layout.index_for_point(ev.position, self.ed.text().len());
        match ev.click_count {
            1 => self.ed.move_to(idx, ev.modifiers.shift),
            2 => self.ed.select_word_at(idx),
            _ => self.ed.select_line_at(idx),
        }
        self.selecting = true;
        self.touched(cx);
    }

    fn on_mouse_move(&mut self, ev: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.selecting {
            return;
        }
        let Some(layout) = &self.layout else { return };
        let idx = layout.index_for_point(ev.position, self.ed.text().len());
        self.ed.move_to(idx, true);
        self.touched(cx);
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.selecting = false;
    }
}

macro_rules! handlers {
    ($($name:ident : $act:ident => |$s:ident, $cx:ident| $body:expr;)*) => {
        impl Composer {$(
            fn $name(&mut self, _: &a::$act, _: &mut Window, $cx: &mut Context<Self>) {
                let $s = self;
                $body;
                $s.touched($cx);
            }
        )*}
    };
}

handlers! {
    backspace: Backspace => |s, cx| s.ed.delete_back();
    delete: Delete => |s, cx| s.ed.delete_forward();
    delete_word_back: DeleteWordBack => |s, cx| s.ed.delete_word_back();
    delete_to_line_start: DeleteToLineStart => |s, cx| s.ed.delete_to_line_start();
    left: Left => |s, cx| s.ed.left(false);
    right: Right => |s, cx| s.ed.right(false);
    select_left: SelectLeft => |s, cx| s.ed.left(true);
    select_right: SelectRight => |s, cx| s.ed.right(true);
    word_left: WordLeft => |s, cx| s.ed.word_left(false);
    word_right: WordRight => |s, cx| s.ed.word_right(false);
    select_word_left: SelectWordLeft => |s, cx| s.ed.word_left(true);
    select_word_right: SelectWordRight => |s, cx| s.ed.word_right(true);
    line_start: LineStart => |s, cx| s.ed.line_start(false);
    line_end: LineEnd => |s, cx| s.ed.line_end(false);
    select_line_start: SelectLineStart => |s, cx| s.ed.line_start(true);
    select_line_end: SelectLineEnd => |s, cx| s.ed.line_end(true);
    doc_start: DocStart => |s, cx| s.ed.doc_start(false);
    doc_end: DocEnd => |s, cx| s.ed.doc_end(false);
    select_doc_start: SelectDocStart => |s, cx| s.ed.doc_start(true);
    select_doc_end: SelectDocEnd => |s, cx| s.ed.doc_end(true);
    select_all: SelectAll => |s, cx| s.ed.select_all();
}

impl Composer {
    fn up(&mut self, _: &a::Up, _: &mut Window, cx: &mut Context<Self>) {
        if self.menu {
            return cx.emit(ComposerEvent::MenuMove(-1));
        }
        self.vertical(-1, false, cx);
    }
    fn down(&mut self, _: &a::Down, _: &mut Window, cx: &mut Context<Self>) {
        if self.menu {
            return cx.emit(ComposerEvent::MenuMove(1));
        }
        self.vertical(1, false, cx);
    }
    /// Tab accepts an open menu. In a form, the form moves to the next field before this runs
    /// (`Root::step_form`); otherwise Tab does nothing (it never types a tab).
    fn tab(&mut self, _: &a::Tab, _: &mut Window, cx: &mut Context<Self>) {
        if self.menu && self.ed.marked().is_none() {
            cx.emit(ComposerEvent::MenuAccept);
        }
    }
    /// Shift-Tab: only a form uses it (to go back a field); here it is kept from typing anything.
    fn tab_prev(&mut self, _: &a::TabPrev, _: &mut Window, _: &mut Context<Self>) {}
    fn select_up(&mut self, _: &a::SelectUp, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(-1, true, cx);
    }
    fn select_down(&mut self, _: &a::SelectDown, _: &mut Window, cx: &mut Context<Self>) {
        self.vertical(1, true, cx);
    }
    fn cut(&mut self, _: &a::Cut, _: &mut Window, cx: &mut Context<Self>) {
        if self.secret {
            return;
        }
        if let Some(s) = self.ed.cut() {
            cx.write_to_clipboard(ClipboardItem::new_string(s));
        }
        self.touched(cx);
    }
    fn copy_action(&mut self, _: &a::Copy, _: &mut Window, cx: &mut Context<Self>) {
        self.copy(cx);
    }
    fn paste(&mut self, _: &a::Paste, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) {
            if self.find {
                // A find field takes one line: the first with something on it.
                let line = t.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
                self.ed.insert(line.trim_end_matches('\r'));
            } else {
                // Pasted line breaks stay; stray carriage returns do not.
                self.ed.insert(&t.replace("\r\n", "\n").replace('\r', "\n"));
            }
        }
        self.touched(cx);
    }
    fn undo(&mut self, _: &a::Undo, _: &mut Window, cx: &mut Context<Self>) {
        self.ed.undo();
        self.touched(cx);
    }
    fn redo(&mut self, _: &a::Redo, _: &mut Window, cx: &mut Context<Self>) {
        self.ed.redo();
        self.touched(cx);
    }
    fn newline(&mut self, _: &a::Newline, _: &mut Window, cx: &mut Context<Self>) {
        if self.find {
            return cx.emit(ComposerEvent::SubmitBack);
        }
        self.ed.insert("\n");
        self.touched(cx);
    }
    fn submit(&mut self, _: &a::Submit, _: &mut Window, cx: &mut Context<Self>) {
        // Enter while an input method is composing commits the composition, not the message.
        if self.ed.marked().is_some() {
            return;
        }
        if self.menu {
            return cx.emit(ComposerEvent::MenuAccept);
        }
        if self.multiline {
            self.ed.insert("\n");
            return self.touched(cx);
        }
        let t = self.ed.text().trim().to_owned();
        if !t.is_empty() {
            cx.emit(ComposerEvent::Submit(t));
        }
    }
    fn interrupt(&mut self, _: &a::Interrupt, _: &mut Window, cx: &mut Context<Self>) {
        // Esc closes an open menu first; it only stops the turn when nothing is open.
        if self.menu {
            return cx.emit(ComposerEvent::MenuDismiss);
        }
        cx.emit(ComposerEvent::Interrupt);
    }
}

impl EntityInputHandler for Composer {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = self.ed.range_from_utf16(&range);
        *adjusted = Some(self.ed.range_to_utf16(&r));
        // The system (input methods, accessibility) sees a secret's mask, never the secret.
        if self.secret {
            return Some("*".repeat(r.len()));
        }
        Some(self.ed.text()[r].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.ed.range_to_utf16(&self.ed.selection()),
            reversed: self.ed.head() < self.ed.anchor(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.ed.marked().map(|r| self.ed.range_to_utf16(&r))
    }

    fn unmark_text(&mut self, _: &mut Window, _: &mut Context<Self>) {
        self.ed.unmark();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = range.map(|r| self.ed.range_from_utf16(&r));
        self.ed.ime_replace(r, text);
        self.touched(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = range.map(|r| self.ed.range_from_utf16(&r));
        // The selection inside the new text is in UTF-16 units of that text.
        let sel = new_selected.map(|w| {
            let units: Vec<u16> = new_text.encode_utf16().collect();
            let to_byte = |u: usize| String::from_utf16_lossy(&units[..u.min(units.len())]).len();
            to_byte(w.start)..to_byte(w.end)
        });
        self.ed.ime_mark(r, new_text, sel);
        self.touched(cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        // The candidate window sits at the composing text.
        let layout = self.layout.as_ref()?;
        let r = self.ed.range_from_utf16(&range_utf16);
        let a = layout.point_for_index(r.start);
        let b = layout.point_for_index(r.end);
        let _ = element_bounds;
        Some(Bounds::new(
            layout.origin + a,
            size((b.x - a.x).max(px(2.)), layout.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let layout = self.layout.as_ref()?;
        let byte = layout.index_for_point(p, self.ed.text().len());
        Some(self.ed.utf16_of(byte))
    }
}

impl gpui::Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        div()
            .id("composer")
            .key_context("Composer")
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::delete_word_back))
            .on_action(cx.listener(Self::delete_to_line_start))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::line_start))
            .on_action(cx.listener(Self::line_end))
            .on_action(cx.listener(Self::select_line_start))
            .on_action(cx.listener(Self::select_line_end))
            .on_action(cx.listener(Self::doc_start))
            .on_action(cx.listener(Self::doc_end))
            .on_action(cx.listener(Self::select_doc_start))
            .on_action(cx.listener(Self::select_doc_end))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy_action))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::tab))
            .on_action(cx.listener(Self::tab_prev))
            .on_action(cx.listener(Self::submit))
            .on_action(cx.listener(Self::interrupt))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .w_full()
            .max_h_40()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(if focused { THEME.focus } else { THEME.border })
            .bg(THEME.panel)
            .text_color(THEME.text)
            .cursor_text()
            .child(TextArea {
                composer: cx.entity(),
            })
    }
}

struct TextArea {
    composer: Entity<Composer>,
}

struct Prepaint {
    lines: Vec<WrappedLine>,
    selection: Vec<Bounds<Pixels>>,
    caret: Option<Bounds<Pixels>>,
    placeholder: bool,
    /// How far this frame drew the text from where its parent laid it out: the scroll that brought
    /// the caret into sight, which the parent only applies from the next frame.
    shift: Pixels,
}

fn runs_for(
    text: &str,
    style: &gpui::TextStyle,
    color: gpui::Hsla,
    marked: Option<Range<usize>>,
) -> Vec<TextRun> {
    let base = TextRun {
        len: text.len(),
        font: style.font(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let Some(m) = marked.filter(|m| m.end <= text.len() && !m.is_empty()) else {
        return vec![base];
    };
    let mut v = vec![
        TextRun {
            len: m.start,
            ..base.clone()
        },
        TextRun {
            len: m.end - m.start,
            underline: Some(UnderlineStyle {
                color: Some(color),
                thickness: px(1.),
                wavy: false,
            }),
            ..base.clone()
        },
        TextRun {
            len: text.len() - m.end,
            ..base
        },
    ];
    v.retain(|r| r.len > 0);
    v
}

impl gpui::IntoElement for TextArea {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

impl Element for TextArea {
    type RequestLayoutState = ();
    type PrepaintState = Prepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let c = self.composer.read(cx);
        let text: SharedString = if c.ed.is_empty() {
            c.placeholder.clone()
        } else {
            c.shown()
        };
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let mut layout = Style::default();
        layout.size.width = relative(1.).into();
        let id = window.request_measured_layout(layout, move |known, avail, window, _| {
            let width = known.width.or(match avail.width {
                AvailableSpace::Definite(w) => Some(w),
                _ => None,
            });
            let runs = runs_for(&text, &style, style.color, None);
            let lines = window
                .text_system()
                .shape_text(text.clone(), font_size, &runs, width, None)
                .unwrap_or_default();
            let height: Pixels = lines
                .iter()
                .fold(px(0.), |a, l| a + l.size(line_height).height);
            // Asked for its natural size (no width yet), report the unwrapped text's width: answering
            // zero collapses a container sized to its content, and the text then wraps per character.
            let natural = || {
                lines
                    .iter()
                    .map(|l| l.size(line_height).width)
                    .fold(px(0.), |a, w| if w > a { w } else { a })
            };
            size(width.unwrap_or_else(natural), height.max(line_height))
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        laid_out: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Prepaint {
        let mut bounds = laid_out;
        let c = self.composer.read(cx);
        let placeholder = c.ed.is_empty();
        let text: SharedString = if placeholder {
            c.placeholder.clone()
        } else {
            c.shown()
        };
        let style = window.text_style();
        let color = if placeholder {
            THEME.muted.into()
        } else {
            style.color
        };
        let runs = runs_for(&text, &style, color, c.ed.marked());
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let lines: Vec<WrappedLine> = window
            .text_system()
            .shape_text(
                text.clone(),
                font_size,
                &runs,
                Some(bounds.size.width),
                None,
            )
            .map(|v| v.into_iter().collect())
            .unwrap_or_default();

        let mut starts = Vec::with_capacity(lines.len());
        let mut at = 0;
        for l in &lines {
            starts.push(at);
            at += l.len() + 1;
        }
        let mut layout = Layout {
            lines,
            starts,
            origin: bounds.origin,
            line_height,
        };

        // Keep the caret in sight once the text is taller than the box, only after the caret moved
        // or the text changed, so the trackpad can still scroll elsewhere. The parent laid this
        // frame out at the old offset, so this frame draws shifted by the difference itself.
        let mut shift = px(0.);
        if c.reveal {
            let view = c.scroll.bounds();
            let offset = c.scroll.offset().y;
            if !placeholder && view.size.height > px(0.) {
                let head = layout.point_for_index(c.ed.head()).y;
                // The padding above the text, kept below it too.
                let pad = (bounds.origin.y - offset - view.origin.y).max(px(0.));
                let to = talaria_core::forms::reveal(
                    (f32::from(head), f32::from(head + line_height)),
                    f32::from(view.size.height - pad * 2.),
                    f32::from(offset),
                    f32::from(c.scroll.max_offset().height),
                );
                shift = px(to) - offset;
                if shift != px(0.) {
                    c.scroll.set_offset(point(c.scroll.offset().x, px(to)));
                    bounds.origin.y += shift;
                    layout.origin.y += shift;
                }
            }
        }

        let sel = c.ed.selection();
        let mut selection = Vec::new();
        let mut caret = None;
        if !placeholder {
            if sel.is_empty() {
                let p = layout.point_for_index(c.ed.head());
                caret = Some(Bounds::new(bounds.origin + p, size(px(1.5), line_height)));
            } else {
                let t = c.ed.text();
                let mut run: Option<Bounds<Pixels>> = None;
                for (off, ch) in t[sel.clone()].char_indices() {
                    let i = sel.start + off;
                    let a = layout.point_for_index(i);
                    let (b, newline) = if ch == '\n' {
                        (point(a.x + px(6.), a.y), true)
                    } else {
                        (layout.point_for_index(i + ch.len_utf8()), false)
                    };
                    let rect = Bounds::new(
                        bounds.origin + a,
                        size(
                            if b.y == a.y {
                                (b.x - a.x).max(px(0.))
                            } else {
                                bounds.size.width - a.x
                            },
                            line_height,
                        ),
                    );
                    run = match run.take() {
                        Some(mut r)
                            if r.origin.y == rect.origin.y
                                && (r.right() - rect.left()).abs() < px(1.) =>
                        {
                            r.size.width = rect.right() - r.left();
                            Some(r)
                        }
                        Some(r) => {
                            selection.push(r);
                            Some(rect)
                        }
                        None => Some(rect),
                    };
                    if newline {
                        if let Some(r) = run.take() {
                            selection.push(r);
                        }
                    }
                }
                selection.extend(run);
            }
        }
        let lines_out: Vec<WrappedLine> = layout.lines.clone();
        self.composer.update(cx, |c, _| {
            c.layout = Some(layout);
            c.reveal = false;
        });
        Prepaint {
            lines: lines_out,
            selection,
            caret,
            placeholder,
            shift,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        laid_out: Bounds<Pixels>,
        _: &mut (),
        pre: &mut Prepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut bounds = laid_out;
        bounds.origin.y += pre.shift;
        let focus = self.composer.read(cx).focus.clone();
        window.handle_input(
            &focus,
            ElementInputHandler::new(bounds, self.composer.clone()),
            cx,
        );
        for r in pre.selection.drain(..) {
            window.paint_quad(fill(r, THEME.selection));
        }
        let lh = window.line_height();
        let mut y = bounds.origin.y;
        for l in &pre.lines {
            let _ = l.paint(
                point(bounds.origin.x, y),
                lh,
                gpui::TextAlign::Left,
                Some(bounds),
                window,
                cx,
            );
            y += l.size(lh).height;
        }
        if focus.is_focused(window) && !pre.placeholder {
            if let Some(c) = pre.caret.take() {
                window.paint_quad(fill(c, THEME.focus));
            }
        } else if focus.is_focused(window) {
            // An empty box still shows where typing will land.
            window.paint_quad(fill(
                Bounds::new(bounds.origin, size(px(1.5), lh)),
                THEME.focus,
            ));
        }
        let _: Option<ShapedLine> = None;
    }
}
