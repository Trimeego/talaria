//! Selecting transcript text across many pieces (a paragraph, a list item, a code block, a tool's
//! output…), as a document is selected: from where the drag started to where it is, through every
//! piece between. The UI draws the pieces and maps the pointer to a (piece, byte offset); this
//! module decides what is selected, where the highlight goes, and what Copy puts on the clipboard.
//! Selected text is transcript text: never logged.

use std::ops::Range;

/// A place in the transcript: a piece by its order on screen, and a byte offset in its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    pub piece: usize,
    pub offset: usize,
}

/// The two ends of a selection, first one first.
pub fn ordered(a: Pos, b: Pos) -> (Pos, Pos) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// The selected bytes of piece `piece` (whose text is `text`), between `start` and `end`
/// (ordered). None when the piece is outside the selection or nothing of it is selected.
pub fn piece_range(piece: usize, text: &str, start: Pos, end: Pos) -> Option<Range<usize>> {
    if piece < start.piece || piece > end.piece {
        return None;
    }
    let from = if piece == start.piece {
        floor(text, start.offset)
    } else {
        0
    };
    let to = if piece == end.piece {
        floor(text, end.offset)
    } else {
        text.len()
    };
    (from < to).then_some(from..to)
}

/// `i` moved back to a character boundary of `text` (and no further than its end).
pub fn floor(text: &str, i: usize) -> usize {
    let mut i = i.min(text.len());
    while !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// The word around byte `i` (letters, digits and `_`; else the single character there), for a
/// double click.
pub fn word_range(text: &str, i: usize) -> Range<usize> {
    let i = floor(text, i);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let at = text[i..].chars().next();
    match at {
        Some(c) if is_word(c) => {
            let start = text[..i]
                .char_indices()
                .rev()
                .take_while(|(_, c)| is_word(*c))
                .last()
                .map_or(i, |(j, _)| j);
            let end = text[i..]
                .char_indices()
                .find(|(_, c)| !is_word(*c))
                .map_or(text.len(), |(j, _)| i + j);
            start..end
        }
        Some(c) => i..i + c.len_utf8(),
        None => i..i,
    }
}

/// Lays a selection over a piece's styled runs, which must stay sorted and apart (gpui draws them
/// so): runs are split where the selection starts and ends, `select` marks each part inside it,
/// and gaps inside it become runs of `T::default()` marked the same way.
pub fn overlay<T: Clone + Default>(
    runs: &[(Range<usize>, T)],
    sel: Range<usize>,
    select: impl Fn(&mut T),
) -> Vec<(Range<usize>, T)> {
    let mut out = Vec::new();
    let mut push = |r: Range<usize>, mut t: T, inside: bool| {
        if r.start < r.end {
            if inside {
                select(&mut t);
            }
            out.push((r, t));
        }
    };
    let mut at = 0;
    let cut = |r: Range<usize>, t: T, push: &mut dyn FnMut(Range<usize>, T, bool)| {
        // Before, inside and after the selection.
        let a = r.start.max(sel.start).min(r.end);
        let b = r.end.min(sel.end).max(a);
        push(r.start..a, t.clone(), false);
        push(a..b, t.clone(), true);
        push(b..r.end, t, false);
    };
    for (r, t) in runs {
        if at < r.start {
            // A gap: only the part inside the selection needs a run.
            let g = at.max(sel.start)..r.start.min(sel.end);
            push(g, T::default(), true);
        }
        cut(r.clone(), t.clone(), &mut push);
        at = r.end;
    }
    if at < sel.end {
        push(at.max(sel.start)..sel.end, T::default(), true);
    }
    out
}

/// What Copy puts on the clipboard: each selected part on its own line, after its piece's prefix
/// (a list marker, say) when the part starts at the piece's start.
pub fn copy_text<'a>(parts: impl IntoIterator<Item = (&'a str, &'a str, Range<usize>)>) -> String {
    parts
        .into_iter()
        .map(|(prefix, text, r)| {
            let body = &text[r.clone()];
            if r.start == 0 && !prefix.is_empty() {
                format!("{prefix}{body}")
            } else {
                body.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(piece: usize, offset: usize) -> Pos {
        Pos { piece, offset }
    }

    #[test]
    fn a_selection_runs_through_every_piece_between_its_ends() {
        let (s, e) = ordered(p(2, 3), p(0, 4));
        assert_eq!((s, e), (p(0, 4), p(2, 3)));
        assert_eq!(piece_range(0, "hello world", s, e), Some(4..11));
        assert_eq!(piece_range(1, "middle", s, e), Some(0..6));
        assert_eq!(piece_range(2, "the end", s, e), Some(0..3));
        assert_eq!(piece_range(3, "after", s, e), None);
        // Within one piece; an empty selection selects nothing.
        assert_eq!(piece_range(1, "abcdef", p(1, 1), p(1, 4)), Some(1..4));
        assert_eq!(piece_range(1, "abcdef", p(1, 2), p(1, 2)), None);
    }

    #[test]
    fn offsets_land_on_character_boundaries() {
        assert_eq!(floor("héllo", 2), 1);
        assert_eq!(floor("abc", 99), 3);
        assert_eq!(piece_range(0, "héllo", p(0, 2), p(0, 9)), Some(1..6));
    }

    #[test]
    fn a_double_click_takes_the_word() {
        let t = "let total_count = 42;";
        assert_eq!(&t[word_range(t, 6)], "total_count");
        assert_eq!(&t[word_range(t, 4)], "total_count");
        assert_eq!(&t[word_range(t, 16)], "=");
        assert_eq!(&t[word_range(t, 18)], "42");
        assert_eq!(word_range(t, 99), t.len()..t.len());
        assert_eq!(&"café au"[word_range("café au", 3)], "café");
    }

    #[test]
    fn the_highlight_splits_styled_runs_and_fills_gaps() {
        // "aaBBBccDDD": runs at 2..5 (B) and 7..10 (D); select 3..8.
        let runs = vec![(2..5, "B".to_owned()), (7..10, "D".to_owned())];
        let out = overlay(&runs, 3..8, |t| t.push('*'));
        assert_eq!(
            out,
            vec![
                (2..3, "B".to_owned()),
                (3..5, "B*".to_owned()),
                (5..7, "*".to_owned()),
                (7..8, "D*".to_owned()),
                (8..10, "D".to_owned()),
            ]
        );
        // Plain text: one marked run.
        assert_eq!(
            overlay::<String>(&[], 1..4, |t| t.push('*')),
            vec![(1..4, "*".to_owned())]
        );
        // Runs stay sorted and apart.
        for w in out.windows(2) {
            assert!(w[0].0.end <= w[1].0.start);
        }
    }

    #[test]
    fn copy_keeps_list_markers_and_puts_pieces_on_lines() {
        let got = copy_text([
            ("", "Steps:", 0..6),
            ("1. ", "build it", 0..8),
            ("2. ", "ship it", 0..4),
            ("• ", "partial start", 8..13),
        ]);
        assert_eq!(got, "Steps:\n1. build it\n2. ship\nstart");
    }
}
