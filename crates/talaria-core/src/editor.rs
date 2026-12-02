//! The editing model behind text fields: text, selection, undo and word/line motion, with no UI.
//! Offsets are UTF-8 byte offsets on grapheme boundaries. The UI maps them to pixels and to the
//! UTF-16 offsets the platform's input method uses.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
    text: String,
    anchor: usize,
    head: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Typing,
    Other,
}

#[derive(Debug, Clone, Default)]
pub struct Editor {
    text: String,
    /// Where the selection started; `head` is the caret and moves.
    anchor: usize,
    head: usize,
    /// Text an input method is composing (underlined, not yet committed).
    marked: Option<Range<usize>>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last_kind: Option<Kind>,
}

const UNDO_LIMIT: usize = 200;

impl Editor {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn head(&self) -> usize {
        self.head
    }

    pub fn anchor(&self) -> usize {
        self.anchor
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn selected_text(&self) -> &str {
        &self.text[self.selection()]
    }

    pub fn has_selection(&self) -> bool {
        self.anchor != self.head
    }

    pub fn marked(&self) -> Option<Range<usize>> {
        self.marked.clone()
    }

    /// Replaces everything and forgets history (a different draft, a cleared box).
    pub fn reset(&mut self, text: &str) {
        self.text = text.to_owned();
        self.anchor = self.text.len();
        self.head = self.anchor;
        self.marked = None;
        self.undo.clear();
        self.redo.clear();
        self.last_kind = None;
    }

    // ----- boundaries -------------------------------------------------------------------------------

    fn prev_boundary(&self, i: usize) -> usize {
        self.text[..i]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(b, _)| b)
    }

    fn next_boundary(&self, i: usize) -> usize {
        self.text[i..]
            .graphemes(true)
            .next()
            .map_or(i, |g| i + g.len())
    }

    fn word_left_of(&self, i: usize) -> usize {
        let mut pos = i;
        for (b, w) in self.text[..i].split_word_bound_indices().rev() {
            pos = b;
            if w.chars().any(char::is_alphanumeric) {
                break;
            }
        }
        if i == 0 {
            0
        } else {
            pos
        }
    }

    fn word_right_of(&self, i: usize) -> usize {
        let mut pos = i;
        for (b, w) in self.text[i..].split_word_bound_indices() {
            pos = i + b + w.len();
            if w.chars().any(char::is_alphanumeric) {
                break;
            }
        }
        pos
    }

    /// Start of the logical line (after the previous `\n`) holding `i`.
    pub fn line_start_of(&self, i: usize) -> usize {
        self.text[..i].rfind('\n').map_or(0, |n| n + 1)
    }

    pub fn line_end_of(&self, i: usize) -> usize {
        self.text[i..].find('\n').map_or(self.text.len(), |n| i + n)
    }

    // ----- motion -----------------------------------------------------------------------------------

    /// Moves the caret to `to`; `extend` keeps the anchor (selecting), otherwise the selection collapses.
    pub fn move_to(&mut self, to: usize, extend: bool) {
        let to = self.clamp(to);
        self.head = to;
        if !extend {
            self.anchor = to;
        }
        self.last_kind = None;
    }

    fn clamp(&self, i: usize) -> usize {
        let mut i = i.min(self.text.len());
        while !self.text.is_char_boundary(i) {
            i -= 1;
        }
        i
    }

    pub fn left(&mut self, extend: bool) {
        // With a selection and no shift, the caret goes to its left edge, as every Mac text field does.
        let to = if self.has_selection() && !extend {
            self.selection().start
        } else {
            self.prev_boundary(self.head)
        };
        self.move_to(to, extend);
    }

    pub fn right(&mut self, extend: bool) {
        let to = if self.has_selection() && !extend {
            self.selection().end
        } else {
            self.next_boundary(self.head)
        };
        self.move_to(to, extend);
    }

    pub fn word_left(&mut self, extend: bool) {
        self.move_to(self.word_left_of(self.head), extend);
    }

    pub fn word_right(&mut self, extend: bool) {
        self.move_to(self.word_right_of(self.head), extend);
    }

    pub fn line_start(&mut self, extend: bool) {
        self.move_to(self.line_start_of(self.head), extend);
    }

    pub fn line_end(&mut self, extend: bool) {
        self.move_to(self.line_end_of(self.head), extend);
    }

    pub fn doc_start(&mut self, extend: bool) {
        self.move_to(0, extend);
    }

    pub fn doc_end(&mut self, extend: bool) {
        self.move_to(self.text.len(), extend);
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.head = self.text.len();
        self.last_kind = None;
    }

    /// Double click: the word under `i`.
    pub fn select_word_at(&mut self, i: usize) {
        let i = self.clamp(i);
        let mut range = i..i;
        for (b, w) in self.text.split_word_bound_indices() {
            if b <= i && i <= b + w.len() {
                range = b..b + w.len();
                if i < b + w.len() {
                    break;
                }
            }
        }
        self.anchor = range.start;
        self.head = range.end;
        self.last_kind = None;
    }

    /// Triple click: the whole logical line.
    pub fn select_line_at(&mut self, i: usize) {
        let i = self.clamp(i);
        self.anchor = self.line_start_of(i);
        self.head = self.line_end_of(i);
        self.last_kind = None;
    }

    // ----- editing ----------------------------------------------------------------------------------

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text.clone(),
            anchor: self.anchor,
            head: self.head,
        }
    }

    fn checkpoint(&mut self, kind: Kind) {
        // Consecutive typing is one undo step; any other edit, or a pause in motion, starts a new one.
        if !(kind == Kind::Typing && self.last_kind == Some(Kind::Typing)) {
            self.undo.push(self.snapshot());
            if self.undo.len() > UNDO_LIMIT {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last_kind = Some(kind);
    }

    /// Replaces `range` with `s`, caret after it.
    fn splice(&mut self, range: Range<usize>, s: &str, kind: Kind) {
        let range = self.clamp(range.start)..self.clamp(range.end);
        self.checkpoint(kind);
        self.text.replace_range(range.clone(), s);
        let caret = range.start + s.len();
        self.anchor = caret;
        self.head = caret;
        self.marked = None;
    }

    /// Types or pastes `s` over the selection.
    pub fn insert(&mut self, s: &str) {
        if s.is_empty() && !self.has_selection() {
            return;
        }
        let r = self.selection();
        let kind = if s.chars().count() == 1 && !self.has_selection() {
            Kind::Typing
        } else {
            Kind::Other
        };
        self.splice(r, s, kind);
    }

    /// The selection, or the grapheme before the caret.
    pub fn delete_back(&mut self) {
        let r = if self.has_selection() {
            self.selection()
        } else {
            self.prev_boundary(self.head)..self.head
        };
        if !r.is_empty() {
            self.splice(r, "", Kind::Other);
        }
    }

    pub fn delete_forward(&mut self) {
        let r = if self.has_selection() {
            self.selection()
        } else {
            self.head..self.next_boundary(self.head)
        };
        if !r.is_empty() {
            self.splice(r, "", Kind::Other);
        }
    }

    pub fn delete_word_back(&mut self) {
        let r = if self.has_selection() {
            self.selection()
        } else {
            self.word_left_of(self.head)..self.head
        };
        if !r.is_empty() {
            self.splice(r, "", Kind::Other);
        }
    }

    /// Deletes to the start of the line (⌘⌫).
    pub fn delete_to_line_start(&mut self) {
        let r = if self.has_selection() {
            self.selection()
        } else {
            self.line_start_of(self.head)..self.head
        };
        if !r.is_empty() {
            self.splice(r, "", Kind::Other);
        }
    }

    /// Removes the selection and returns it (cut).
    pub fn cut(&mut self) -> Option<String> {
        if !self.has_selection() {
            return None;
        }
        let s = self.selected_text().to_owned();
        self.delete_back();
        Some(s)
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo.pop() else {
            return false;
        };
        self.redo.push(self.snapshot());
        self.restore(prev);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        self.undo.push(self.snapshot());
        self.restore(next);
        true
    }

    fn restore(&mut self, s: Snapshot) {
        self.text = s.text;
        self.anchor = s.anchor;
        self.head = s.head;
        self.marked = None;
        self.last_kind = None;
    }

    // ----- input method -----------------------------------------------------------------------------

    /// Commits `s` over `range` (the marked text when None and something is marked, else the selection).
    pub fn ime_replace(&mut self, range: Option<Range<usize>>, s: &str) {
        let r = range
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        self.splice(r, s, Kind::Other);
    }

    /// Replaces a range with composing text, kept marked, with the caret/selection inside it.
    pub fn ime_mark(
        &mut self,
        range: Option<Range<usize>>,
        s: &str,
        selected_within: Option<Range<usize>>,
    ) {
        let r = range
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        let r = self.clamp(r.start)..self.clamp(r.end);
        self.checkpoint(Kind::Other);
        self.text.replace_range(r.clone(), s);
        let marked = r.start..r.start + s.len();
        let (a, h) = match selected_within {
            Some(w) => (
                marked.start + w.start.min(s.len()),
                marked.start + w.end.min(s.len()),
            ),
            None => (marked.end, marked.end),
        };
        self.anchor = self.clamp(a);
        self.head = self.clamp(h);
        self.marked = (!marked.is_empty()).then_some(marked);
    }

    pub fn unmark(&mut self) {
        self.marked = None;
    }

    pub fn utf16_of(&self, byte: usize) -> usize {
        self.text[..self.clamp(byte)].encode_utf16().count()
    }

    pub fn byte_of_utf16(&self, units: usize) -> usize {
        let mut u = 0;
        for (b, c) in self.text.char_indices() {
            if u >= units {
                return b;
            }
            u += c.len_utf16();
        }
        self.text.len()
    }

    pub fn range_to_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.utf16_of(r.start)..self.utf16_of(r.end)
    }

    pub fn range_from_utf16(&self, r: &Range<usize>) -> Range<usize> {
        self.byte_of_utf16(r.start)..self.byte_of_utf16(r.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ed(s: &str) -> Editor {
        let mut e = Editor::new();
        e.reset(s);
        e
    }

    #[test]
    fn typing_replaces_the_selection_and_backspace_removes_a_whole_grapheme() {
        let mut e = ed("hello");
        e.select_all();
        e.insert("x");
        assert_eq!(e.text(), "x");
        let mut e = ed("a👨‍👩‍👧b");
        e.left(false);
        e.delete_back();
        assert_eq!(e.text(), "ab", "the family emoji goes in one press");
    }

    #[test]
    fn arrows_collapse_a_selection_to_its_edge() {
        let mut e = ed("hello");
        e.move_to(1, false);
        e.move_to(4, true);
        e.left(false);
        assert_eq!((e.head(), e.has_selection()), (1, false));
        e.move_to(1, false);
        e.move_to(4, true);
        e.right(false);
        assert_eq!(e.head(), 4);
    }

    #[test]
    fn word_motion_and_word_delete() {
        let mut e = ed("alpha beta  gamma");
        e.word_left(false);
        assert_eq!(e.head(), 12);
        e.word_left(false);
        assert_eq!(e.head(), 6);
        e.word_right(false);
        assert_eq!(e.head(), 10);
        e.doc_end(false);
        e.delete_word_back();
        assert_eq!(e.text(), "alpha beta  ");
    }

    #[test]
    fn line_motion_uses_logical_lines() {
        let mut e = ed("one\ntwo three\nfour");
        e.move_to(8, false);
        e.line_start(false);
        assert_eq!(e.head(), 4);
        e.line_end(false);
        assert_eq!(e.head(), 13);
        e.line_start(true);
        assert_eq!(e.selected_text(), "two three");
    }

    #[test]
    fn double_and_triple_click_select_word_and_line() {
        let mut e = ed("one two\nthree");
        e.select_word_at(5);
        assert_eq!(e.selected_text(), "two");
        e.select_line_at(9);
        assert_eq!(e.selected_text(), "three");
    }

    #[test]
    fn typing_is_one_undo_step_and_redo_restores() {
        let mut e = ed("");
        for c in ["a", "b", "c"] {
            e.insert(c);
        }
        e.delete_back();
        assert_eq!(e.text(), "ab");
        assert!(e.undo());
        assert_eq!(e.text(), "abc", "the delete is its own step");
        assert!(e.undo());
        assert_eq!(e.text(), "", "all the typing undoes together");
        assert!(!e.undo());
        assert!(e.redo());
        assert_eq!(e.text(), "abc");
    }

    #[test]
    fn a_new_edit_after_undo_drops_redo() {
        let mut e = ed("");
        e.insert("a");
        e.undo();
        e.insert("b");
        assert!(!e.redo());
    }

    #[test]
    fn cut_returns_the_selection() {
        let mut e = ed("hello world");
        e.move_to(0, false);
        e.move_to(5, true);
        assert_eq!(e.cut().as_deref(), Some("hello"));
        assert_eq!(e.text(), " world");
        assert_eq!(e.cut(), None);
    }

    #[test]
    fn composing_text_is_marked_then_committed_in_place() {
        let mut e = ed("ab");
        e.move_to(1, false);
        e.ime_mark(None, "ni", None);
        assert_eq!((e.text(), e.marked()), ("anib", Some(1..3)));
        e.ime_mark(None, "你", None);
        assert_eq!(e.text(), "a你b");
        e.ime_replace(None, "你好");
        assert_eq!((e.text(), e.marked()), ("a你好b", None));
        assert_eq!(e.head(), "a你好".len());
    }

    #[test]
    fn utf16_offsets_round_trip_across_astral_characters() {
        let e = ed("a😀b");
        assert_eq!(e.utf16_of(5), 3);
        assert_eq!(e.byte_of_utf16(3), 5);
        assert_eq!(e.range_from_utf16(&(1..3)), 1..5);
    }

    #[test]
    fn out_of_range_offsets_are_clamped_not_panics() {
        let mut e = ed("é");
        e.move_to(1, false); // inside the two-byte é
        assert_eq!(e.head(), 0);
        e.move_to(99, false);
        assert_eq!(e.head(), 2);
    }
}
