//! The order the user gave the rows of a project's lane (ADR 0010 amendment 2026-12-07): sessions and
//! terminals mixed, moved with Move up / Move down or by dragging. Talaria's own, saved per profile;
//! Hermes and Rex never see it.
//!
//! A lane's order is a list of row keys ([`session`], [`terminal`]). Rows it does not name (new since
//! the last move) come first, in the order they were listed; rows it names that are gone are skipped,
//! and forgotten at the next move in that lane, which saves the lane's whole current order.

use std::collections::BTreeMap;

/// Saved orders, by [`lane_key`].
pub type RowOrders = BTreeMap<String, Vec<String>>;

/// One lane of one project. `lane` is Hermes's lane id, or a name Talaria gives a group of its own.
pub fn lane_key(project: &str, lane: &str) -> String {
    format!("{project}\n{lane}")
}

/// A session's row key.
pub fn session(id: &str) -> String {
    format!("s:{id}")
}

/// A terminal's row key.
pub fn terminal(block: &str) -> String {
    format!("t:{block}")
}

/// The keys of `listed` (in the order they were listed) put in the saved order.
pub fn arrange(listed: Vec<String>, saved: Option<&Vec<String>>) -> Vec<String> {
    let Some(saved) = saved else {
        return listed;
    };
    let (mut new, mut known): (Vec<String>, Vec<String>) =
        listed.into_iter().partition(|k| !saved.contains(k));
    known.sort_by_key(|k| saved.iter().position(|s| s == k));
    new.append(&mut known);
    new
}

/// `arranged` with `key` one place up (or down); None when it cannot move that way.
pub fn moved(arranged: &[String], key: &str, up: bool) -> Option<Vec<String>> {
    let i = arranged.iter().position(|k| k == key)?;
    let j = if up { i.checked_sub(1)? } else { i + 1 };
    if j >= arranged.len() {
        return None;
    }
    let mut out = arranged.to_vec();
    out.swap(i, j);
    Some(out)
}

/// `arranged` with `key` put just before `before` (at the end for None); None when nothing changes.
pub fn placed(arranged: &[String], key: &str, before: Option<&str>) -> Option<Vec<String>> {
    if before == Some(key) || !arranged.iter().any(|k| k == key) {
        return None;
    }
    let mut out: Vec<String> = arranged.iter().filter(|k| *k != key).cloned().collect();
    let at = match before {
        Some(b) => out.iter().position(|k| k == b)?,
        None => out.len(),
    };
    out.insert(at, key.to_owned());
    (out != arranged).then_some(out)
}

/// Where a row stands in its lane, for its menu's Move up / Move down and for dragging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub lane: String,
    pub key: String,
    /// The lane's rows as shown.
    pub arranged: Vec<String>,
}

impl Place {
    pub fn can_move(&self, up: bool) -> bool {
        moved(&self.arranged, &self.key, up).is_some()
    }

    /// Where a row dragged from `from` lands on this row: Some(true) before it (dragged up),
    /// Some(false) after it (dragged down), None when it cannot (another lane, or itself).
    pub fn drop_edge(&self, from: &Place) -> Option<bool> {
        if from.lane != self.lane || from.key == self.key {
            return None;
        }
        let at = |k: &str| self.arranged.iter().position(|a| a == k);
        Some(at(&from.key)? > at(&self.key)?)
    }

    /// The lane's order once the row dragged from `from` is dropped on this row; None when
    /// nothing changes.
    pub fn dropped(&self, from: &Place) -> Option<Vec<String>> {
        let a = &self.arranged;
        let before = if self.drop_edge(from)? {
            Some(self.key.as_str())
        } else {
            let i = a.iter().position(|k| *k == self.key)?;
            a.get(i + 1).map(String::as_str)
        };
        placed(a, &from.key, before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn new_rows_come_first_and_gone_ones_are_skipped() {
        let listed = keys(&["s:new", "s:a", "t:b", "s:c"]);
        assert_eq!(arrange(listed.clone(), None), listed);
        let saved = keys(&["t:b", "s:gone", "s:c", "s:a"]);
        assert_eq!(
            arrange(listed, Some(&saved)),
            keys(&["s:new", "t:b", "s:c", "s:a"])
        );
    }

    #[test]
    fn rows_move_one_place_and_not_past_the_ends() {
        let a = keys(&["s:a", "t:b", "s:c"]);
        assert_eq!(moved(&a, "t:b", true), Some(keys(&["t:b", "s:a", "s:c"])));
        assert_eq!(moved(&a, "t:b", false), Some(keys(&["s:a", "s:c", "t:b"])));
        assert_eq!(moved(&a, "s:a", true), None);
        assert_eq!(moved(&a, "s:c", false), None);
        assert_eq!(moved(&a, "s:x", true), None);
        let p = Place {
            lane: lane_key("p", "main"),
            key: "s:a".into(),
            arranged: a,
        };
        assert!(!p.can_move(true) && p.can_move(false));
    }

    #[test]
    fn a_row_dragged_down_lands_after_its_target_and_up_before_it() {
        let a = keys(&["s:a", "t:b", "s:c"]);
        let at = |k: &str, lane: &str| Place {
            lane: lane.into(),
            key: k.into(),
            arranged: a.clone(),
        };
        assert_eq!(at("s:c", "l").drop_edge(&at("s:a", "l")), Some(false));
        assert_eq!(
            at("s:c", "l").dropped(&at("s:a", "l")),
            Some(keys(&["t:b", "s:c", "s:a"]))
        );
        assert_eq!(
            at("s:a", "l").dropped(&at("s:c", "l")),
            Some(keys(&["s:c", "s:a", "t:b"]))
        );
        assert_eq!(
            at("t:b", "l").dropped(&at("s:a", "l")),
            Some(keys(&["t:b", "s:a", "s:c"]))
        );
        assert_eq!(at("s:a", "l").dropped(&at("s:a", "l")), None);
        assert_eq!(at("s:a", "l").dropped(&at("s:c", "other")), None);
    }

    #[test]
    fn a_dropped_row_lands_before_its_target() {
        let a = keys(&["s:a", "t:b", "s:c"]);
        assert_eq!(
            placed(&a, "s:c", Some("s:a")),
            Some(keys(&["s:c", "s:a", "t:b"]))
        );
        assert_eq!(placed(&a, "s:a", None), Some(keys(&["t:b", "s:c", "s:a"])));
        assert_eq!(placed(&a, "s:a", Some("t:b")), None);
        assert_eq!(placed(&a, "s:a", Some("s:a")), None);
        assert_eq!(placed(&a, "s:x", None), None);
    }
}
