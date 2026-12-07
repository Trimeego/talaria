//! Long conversations: only the messages near the visible part are drawn. The others leave a blank of
//! the height they had when last drawn, so the scroll area is the same as with every row in it.
//! (Every redraw used to lay out the whole conversation: 70 ms at 800 messages.)

use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

use talaria_core::transcript::{Row, RowKey};

/// The space between rows (`gap_3`).
pub(super) const GAP: f32 = 12.;

/// What each row measured, and what it looked like then.
#[derive(Default, Clone)]
pub(super) struct Heights(Rc<RefCell<HashMap<RowKey, (u64, f32)>>>);

impl Heights {
    pub(super) fn set(&self, key: RowKey, sig: u64, height: f32) {
        self.0.borrow_mut().insert(key, (sig, height));
    }

    pub(super) fn get(&self, key: RowKey, sig: u64) -> Option<f32> {
        self.0
            .borrow()
            .get(&key)
            .filter(|(s, _)| *s == sig)
            .map(|(_, h)| *h)
    }

    pub(super) fn clear(&self) {
        self.0.borrow_mut().clear();
    }
}

/// Changes when a row's height could: its text, state or being opened. A miss is corrected as soon as
/// the row is near the visible part again.
pub(super) fn signature(row: &Row, expanded: bool) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    std::mem::discriminant(row).hash(&mut h);
    expanded.hash(&mut h);
    let len = |s: &Option<String>| s.as_ref().map(String::len);
    match row {
        Row::User {
            text,
            delivery,
            pictures,
            ..
        } => {
            (text.len(), std::mem::discriminant(delivery)).hash(&mut h);
            for p in pictures {
                std::mem::discriminant(p).hash(&mut h);
            }
        }
        Row::Reasoning { text, open, .. } | Row::Assistant { text, open, .. } => {
            (text.len(), open).hash(&mut h)
        }
        Row::Tool {
            state,
            summary,
            diff,
            args,
            output,
            failed,
            duration_s,
            ..
        } => (
            std::mem::discriminant(state),
            len(summary),
            len(diff),
            len(args),
            len(output),
            failed,
            duration_s.is_some(),
        )
            .hash(&mut h),
        Row::Notice { text, .. } | Row::Card { text, .. } => text.len().hash(&mut h),
        Row::Error { message, .. } => message.len().hash(&mut h),
    }
    h.finish()
}

/// The rows to draw, as flags: those not measured yet, and those within a screen of the visible part
/// (`top..top + view`), or of the end when the transcript follows it.
pub(super) fn drawn(heights: &[Option<f32>], top: f32, view: f32, follow: bool) -> Vec<bool> {
    let total: f32 = heights.iter().map(|h| h.unwrap_or(0.) + GAP).sum();
    let near = |r: &Range<f32>, top: f32| r.end >= top - view && r.start <= top + 2. * view;
    let mut y = 0.;
    heights
        .iter()
        .map(|h| {
            let Some(h) = h else { return true };
            let r = y..y + h;
            y += h + GAP;
            near(&r, top) || (follow && near(&r, total - view))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_what_is_near_and_what_is_new() {
        let mut h = vec![Some(88.); 100]; // 100 px each with the gap
        let on = |f: Vec<bool>| (0..f.len()).filter(|i| f[*i]).collect::<Vec<_>>();
        let top = on(drawn(&h, 0., 500., false));
        assert_eq!((top[0], *top.last().unwrap()), (0, 10));
        let middle = on(drawn(&h, 5000., 500., false));
        assert_eq!((middle[0], *middle.last().unwrap()), (45, 60));
        // Following the end: drawn even before the scroll offset has caught up.
        assert!(on(drawn(&h, 0., 500., true)).contains(&99));
        h[70] = None;
        assert!(
            on(drawn(&h, 0., 500., false)).contains(&70),
            "never measured"
        );
    }

    #[test]
    fn a_row_that_grew_or_was_opened_is_measured_again() {
        let row = |text: &str| Row::Assistant {
            key: RowKey(1),
            text: text.into(),
            open: true,
        };
        let seen = Heights::default();
        seen.set(RowKey(1), signature(&row("a"), false), 20.);
        assert_eq!(seen.get(RowKey(1), signature(&row("a"), false)), Some(20.));
        assert_eq!(seen.get(RowKey(1), signature(&row("ab"), false)), None);
        assert_eq!(seen.get(RowKey(1), signature(&row("a"), true)), None);
    }
}
