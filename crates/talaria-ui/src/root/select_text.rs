//! Selecting and copying transcript text (`talaria_core::text_select`). Every piece of transcript
//! text is drawn through [`Root::sel_text`], which registers it (its text, its layout and where it
//! was visible) in drawing order and paints its part of the selection. The transcript's mouse
//! handlers map the pointer to a piece and offset using the pieces painted last frame. Selected
//! text is transcript text: never logged.

use std::{cell::Cell, ops::Range, rc::Rc};

use gpui::{
    div, prelude::*, AnyElement, Bounds, Context, HighlightStyle, MouseDownEvent, MouseMoveEvent,
    Pixels, Point, StyledText, TextLayout, Window,
};
use talaria_core::text_select::{self, Pos};

use super::Root;
use crate::theme::THEME;

/// One piece of selectable text as drawn.
#[derive(Clone)]
pub(super) struct Piece {
    key: String,
    /// Put before the piece's text when Copy takes it from its start (a list marker, say).
    prefix: String,
    text: String,
    layout: TextLayout,
    /// The part of the piece that was visible (inside every clipping parent) when it was painted;
    /// None until then. A layout is queried only once painted (gpui panics otherwise).
    visible: Rc<Cell<Option<Bounds<Pixels>>>>,
}

/// A selection in progress or made: its two ends, as (piece key, byte offset).
#[derive(Debug, Clone)]
pub(super) struct TextSel {
    anchor: (String, usize),
    head: (String, usize),
    dragging: bool,
    /// Whether the pointer moved far enough to be a drag (a plain click clears the selection).
    moved: bool,
    origin: Point<Pixels>,
}

/// How far the pointer moves before a press becomes a selection (clicks on buttons still click).
const DRAG_START: f32 = 4.0;

impl Root {
    /// Starts a frame: the pieces registered last frame become the ones the mouse is mapped to.
    pub(super) fn sel_begin_frame(&mut self, cx: &mut Context<Self>) {
        let drawn = std::mem::take(self.sel_pieces.get_mut());
        self.sel_order = drawn
            .iter()
            .enumerate()
            .map(|(i, p)| (p.key.clone(), i))
            .collect();
        self.sel_shown = drawn;
        // Set again while drawing, when this frame shows a conversation and leaves some of it out.
        let left_out = std::mem::take(&mut self.rows_left_out);
        if self.sel_all_waits {
            if left_out {
                // This frame draws every message; the next can select them.
                let me = cx.entity();
                cx.defer(move |cx| me.update(cx, |_, cx| cx.notify()));
            } else {
                self.sel_all_waits = false;
                self.sel_all(cx);
            }
        }
        // TALARIA_DEMO_SELECT=1 selects from the second piece to the fourth, `=<a>,<b>` from piece a
        // to piece b, for screenshots (synthetic drags do not reach the window).
        let demo = std::env::var("TALARIA_DEMO_SELECT")
            .ok()
            .filter(|_| std::env::var_os("TALARIA_DEMO").is_some())
            .map(|v| {
                v.split_once(',')
                    .and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?)))
                    .unwrap_or((1usize, 3usize))
            });
        if let (None, Some((a, b))) = (&self.text_sel, demo) {
            if a.max(b) >= self.sel_shown.len() {
                return;
            }
            let (a, b) = (&self.sel_shown[a], &self.sel_shown[b]);
            self.text_sel = Some(TextSel {
                anchor: (a.key.clone(), text_select::floor(&a.text, 6)),
                head: (b.key.clone(), text_select::floor(&b.text, 12)),
                dragging: false,
                moved: true,
                origin: Point::default(),
            });
        }
    }

    /// Forgets the selection (another session, a rebuilt transcript).
    pub(super) fn sel_clear(&mut self) {
        self.text_sel = None;
    }

    /// The selection's ends as ordered positions, from last frame's order. None when empty.
    fn sel_bounds(&self) -> Option<(Pos, Pos)> {
        let s = self.text_sel.as_ref()?;
        if !s.moved {
            return None;
        }
        let pos = |(k, o): &(String, usize)| {
            self.sel_order
                .get(k)
                .map(|&piece| Pos { piece, offset: *o })
        };
        Some(text_select::ordered(pos(&s.anchor)?, pos(&s.head)?))
    }

    /// A piece of transcript text: drawn with its `runs`, selectable, and copied with `prefix`
    /// before it when taken from its start. `key` must be unique in the transcript and stable
    /// across frames.
    pub(super) fn sel_text(
        &self,
        key: String,
        prefix: &str,
        text: String,
        runs: Vec<(Range<usize>, HighlightStyle)>,
    ) -> AnyElement {
        let mut runs = runs;
        let order = self.sel_order.get(&key).copied();
        if let (Some(piece), Some((start, end))) = (order, self.sel_bounds()) {
            if let Some(r) = text_select::piece_range(piece, &text, start, end) {
                let bg = THEME.selection;
                runs = text_select::overlay(&runs, r, |h: &mut HighlightStyle| {
                    h.background_color = Some(bg.into())
                });
            }
        }
        // Two pieces with one key share their selection and their place in the order.
        debug_assert!(
            !self.sel_pieces.borrow().iter().any(|p| p.key == key),
            "two transcript pieces share the key {key}"
        );
        let styled = StyledText::new(text.clone()).with_highlights(runs);
        let visible: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::new(Cell::new(None));
        self.sel_pieces.borrow_mut().push(Piece {
            key,
            prefix: prefix.to_owned(),
            text,
            layout: styled.layout().clone(),
            visible: visible.clone(),
        });
        div()
            .relative()
            .cursor_text()
            .child(styled)
            // Records where the text was visible once it is painted (the text is prepainted first,
            // as the earlier child).
            .child(
                gpui::canvas(
                    move |bounds, window, _| {
                        let clip = window.content_mask().bounds;
                        visible.set(Some(bounds.intersect(&clip)));
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }

    /// The piece and offset under `p`, when `p` is over visible text.
    fn sel_hit(&self, p: Point<Pixels>) -> Option<(String, usize)> {
        self.sel_shown.iter().find_map(|piece| {
            let vis = piece.visible.get()?;
            if !vis.contains(&p) {
                return None;
            }
            let i = piece.layout.index_for_position(p).unwrap_or_else(|i| i);
            Some((piece.key.clone(), text_select::floor(&piece.text, i)))
        })
    }

    /// The place nearest `p`, for a drag that leaves the text: the piece under it, else the last
    /// piece starting above it (at its nearest offset), else the first piece's start.
    fn sel_nearest(&self, p: Point<Pixels>) -> Option<(String, usize)> {
        if let Some(hit) = self.sel_hit(p) {
            return Some(hit);
        }
        let painted = self
            .sel_shown
            .iter()
            .filter_map(|piece| piece.visible.get().map(|v| (piece, v)));
        let mut best: Option<(&Piece, Bounds<Pixels>)> = None;
        for (piece, v) in painted {
            if v.origin.y <= p.y {
                best = Some((piece, v));
            } else if best.is_none() {
                return Some((piece.key.clone(), 0));
            } else {
                break;
            }
        }
        let (piece, v) = best?;
        // Below the piece: its end. Beside it: the nearest offset on that line.
        let i = if p.y > v.origin.y + v.size.height {
            piece.text.len()
        } else {
            let q = Point {
                x: p.x.clamp(v.origin.x, v.origin.x + v.size.width),
                y: p.y,
            };
            piece.layout.index_for_position(q).unwrap_or_else(|i| i)
        };
        Some((piece.key.clone(), text_select::floor(&piece.text, i)))
    }

    pub(super) fn sel_mouse_down(
        &mut self,
        ev: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(hit) = self.sel_hit(ev.position) else {
            if self.text_sel.take().is_some() {
                cx.notify();
            }
            return;
        };
        // The keyboard comes to the transcript, so ⌘C copies the selection, not the composer's.
        if std::env::var_os("TALARIA_DEMO").is_none() {
            window.focus(&self.transcript_focus);
            crate::web_view::take_keyboard(window);
        }
        let mut s = TextSel {
            anchor: hit.clone(),
            head: hit.clone(),
            dragging: true,
            moved: false,
            origin: ev.position,
        };
        if ev.click_count >= 2 {
            if let Some(piece) = self.sel_shown.iter().find(|p| p.key == hit.0) {
                let w = text_select::word_range(&piece.text, hit.1);
                s.anchor = (hit.0.clone(), w.start);
                s.head = (hit.0, w.end);
                s.moved = true;
                s.dragging = false;
            }
        }
        self.text_sel = Some(s);
        cx.notify();
    }

    pub(super) fn sel_mouse_move(&mut self, ev: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(s) = self.text_sel.as_ref() else {
            return;
        };
        if !s.dragging || ev.pressed_button != Some(gpui::MouseButton::Left) || cx.has_active_drag()
        {
            return;
        }
        let far = {
            let d = ev.position - s.origin;
            f32::from(d.x).abs() > DRAG_START || f32::from(d.y).abs() > DRAG_START
        };
        if !s.moved && !far {
            return;
        }
        let Some(head) = self.sel_nearest(ev.position) else {
            return;
        };
        let s = self.text_sel.as_mut().expect("checked above");
        if !s.moved || s.head != head {
            s.moved = true;
            s.head = head;
            cx.notify();
        }
    }

    pub(super) fn sel_mouse_up(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.text_sel.as_mut() {
            if !s.dragging {
                return;
            }
            s.dragging = false;
            if !s.moved {
                self.text_sel = None;
            }
            cx.notify();
        }
    }

    /// The selected text, as Copy takes it.
    pub(super) fn sel_copy_text(&self) -> Option<String> {
        let (start, end) = self.sel_bounds()?;
        let text =
            text_select::copy_text(self.sel_shown.iter().enumerate().filter_map(|(i, p)| {
                text_select::piece_range(i, &p.text, start, end)
                    .map(|r| (p.prefix.as_str(), p.text.as_str(), r))
            }));
        (!text.is_empty()).then_some(text)
    }

    /// ⌘A in the transcript: every piece.
    pub(super) fn sel_all(&mut self, cx: &mut Context<Self>) {
        if self.rows_left_out {
            self.sel_all_waits = true;
            return cx.notify();
        }
        let (Some(first), Some(last)) = (self.sel_shown.first(), self.sel_shown.last()) else {
            return;
        };
        self.text_sel = Some(TextSel {
            anchor: (first.key.clone(), 0),
            head: (last.key.clone(), last.text.len()),
            dragging: false,
            moved: true,
            origin: Point::default(),
        });
        cx.notify();
    }
}
