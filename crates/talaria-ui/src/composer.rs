//! A multi-line text box. Plain key handling for now: typed text, backspace, arrows, home/end, paste.
//! No IME composition yet (marked text); that is tracked as an M1 gap.

use gpui::{
    div, prelude::*, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    Window,
};

use crate::theme::THEME;

pub struct Composer {
    pub text: String,
    /// Byte offset of the caret.
    cursor: usize,
    focus: FocusHandle,
}

pub enum ComposerEvent {
    /// Enter: send. `queue` when the session is already running a turn.
    Submit(String),
    Interrupt,
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Focusable for Composer {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Composer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: String::new(),
            cursor: 0,
            focus: cx.focus_handle(),
        }
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.text = text.to_owned();
        self.cursor = self.text.len();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.text.clear();
        self.cursor = 0;
        cx.notify();
    }

    fn prev(&self) -> usize {
        self.text[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn next(&self) -> usize {
        self.text[self.cursor..]
            .chars()
            .next()
            .map_or(self.cursor, |c| self.cursor + c.len_utf8())
    }

    fn insert(&mut self, s: &str) {
        self.text.insert_str(self.cursor, s);
        self.cursor += s.len();
    }

    fn on_key(&mut self, ev: &KeyDownEvent, _w: &mut Window, cx: &mut Context<Self>) {
        let k = &ev.keystroke;
        let m = &k.modifiers;
        match k.key.as_str() {
            "enter" if m.shift => self.insert("\n"),
            "enter" => {
                let t = self.text.trim().to_owned();
                if !t.is_empty() {
                    cx.emit(ComposerEvent::Submit(t));
                }
            }
            "escape" => cx.emit(ComposerEvent::Interrupt),
            "backspace" => {
                let p = self.prev();
                self.text.replace_range(p..self.cursor, "");
                self.cursor = p;
            }
            "delete" => {
                let n = self.next();
                self.text.replace_range(self.cursor..n, "");
            }
            "left" => self.cursor = self.prev(),
            "right" => self.cursor = self.next(),
            "home" => self.cursor = 0,
            "end" => self.cursor = self.text.len(),
            "v" if m.platform => {
                if let Some(t) = cx.read_from_clipboard().and_then(|c| c.text()) {
                    self.insert(&t);
                }
            }
            "a" if m.platform => self.cursor = self.text.len(),
            "c" if m.platform => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.text.clone()))
            }
            _ => {
                // Only plain typing: a platform or control chord is not text.
                if !m.platform && !m.control {
                    if let Some(c) = &k.key_char {
                        self.insert(c);
                    }
                }
            }
        }
        cx.notify();
    }
}

impl gpui::Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let (before, after) = self.text.split_at(self.cursor);
        let empty = self.text.is_empty();
        div()
            .id("composer")
            .key_context("Composer")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .min_h_8()
            .max_h_40()
            .overflow_y_scroll()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(if focused { THEME.accent } else { THEME.border })
            .bg(THEME.panel)
            .text_color(THEME.text)
            .child(if empty {
                div()
                    .text_color(THEME.muted)
                    .child("Message Hermes  (Enter sends, Shift+Enter for a new line)")
            } else {
                div().child(format!("{before}{}{after}", if focused { "▏" } else { "" }))
            })
    }
}
