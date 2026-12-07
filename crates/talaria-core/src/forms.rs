//! Form keyboard rules, gpui-free: which field Tab and Shift-Tab move to, and how far a text field
//! scrolls to keep its caret in sight.

/// The field Tab (`back == false`) or Shift-Tab (`back == true`) moves to from field `at` of a form
/// with `len` fields, in order. Nothing past either end: the order does not wrap.
pub fn step(len: usize, at: usize, back: bool) -> Option<usize> {
    if at >= len {
        return None;
    }
    if back {
        at.checked_sub(1)
    } else {
        (at + 1 < len).then_some(at + 1)
    }
}

/// The scroll offset (0 or negative, as gpui counts it) that shows the caret: `caret` is its top and
/// bottom measured from the top of the unscrolled text, `view` the height the text can be seen in,
/// `offset` the current offset and `max` the furthest it can scroll. An offset that already shows
/// the caret is kept, so the user's own scrolling stands until the caret moves out of sight.
pub fn reveal(caret: (f32, f32), view: f32, offset: f32, max: f32) -> f32 {
    let (top, bottom) = caret;
    let mut y = offset;
    if bottom + y > view {
        y = view - bottom;
    }
    if top + y < 0.0 {
        y = -top;
    }
    y.clamp(-max.max(0.0), 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_moves_forward_and_stops_at_the_last_field() {
        assert_eq!(step(4, 0, false), Some(1));
        assert_eq!(step(4, 2, false), Some(3));
        assert_eq!(step(4, 3, false), None);
    }

    #[test]
    fn shift_tab_moves_back_and_stops_at_the_first_field() {
        assert_eq!(step(4, 3, true), Some(2));
        assert_eq!(step(4, 1, true), Some(0));
        assert_eq!(step(4, 0, true), None);
    }

    #[test]
    fn a_single_field_or_an_unknown_one_goes_nowhere() {
        assert_eq!(step(1, 0, false), None);
        assert_eq!(step(1, 0, true), None);
        assert_eq!(step(0, 0, false), None);
        assert_eq!(step(3, 7, true), None);
    }

    #[test]
    fn a_caret_below_the_view_scrolls_it_into_sight() {
        // 160 px visible, caret on the line from 300 to 320.
        assert_eq!(reveal((300.0, 320.0), 160.0, 0.0, 400.0), -160.0);
    }

    #[test]
    fn a_caret_above_the_view_scrolls_back_up() {
        assert_eq!(reveal((40.0, 60.0), 160.0, -200.0, 400.0), -40.0);
    }

    #[test]
    fn a_visible_caret_keeps_the_users_scrolling() {
        assert_eq!(reveal((100.0, 120.0), 160.0, -50.0, 400.0), -50.0);
    }

    #[test]
    fn the_offset_stays_within_what_can_scroll() {
        assert_eq!(reveal((300.0, 320.0), 160.0, 0.0, 100.0), -100.0);
        assert_eq!(reveal((0.0, 20.0), 160.0, 0.0, 0.0), 0.0);
        assert_eq!(reveal((0.0, 20.0), 160.0, -30.0, -5.0), 0.0);
    }
}
