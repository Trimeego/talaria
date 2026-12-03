//! How one of Talaria's own terminals lays out its panes (ADR 0012): a binary tree of splits, each
//! side by side or one over the other with a share of the space, plus the active pane and the zoomed
//! one. The host knows which panes a terminal has; this is only their geometry, kept by the app and
//! saved with its state, and fitted to the host's panes by [`PaneTree::reconcile`].

use serde::{Deserialize, Serialize};

/// The smallest share either side of a divider keeps.
pub const MIN_RATIO: f32 = 0.1;

/// How a split divides its space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dir {
    /// Side by side: the first on the left, the new one on the right.
    Right,
    /// One over the other: the first on top, the new one below.
    Down,
}

/// A direction to move the focus or a divider in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum Node {
    Pane {
        id: String,
    },
    Split {
        dir: Dir,
        /// The first side's share of the space.
        ratio: f32,
        a: Box<Node>,
        b: Box<Node>,
    },
}

/// A pane's place in the unit square: x, y, width, height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Which way to go at each split, from the root: false the first side, true the second.
pub type Path = Vec<bool>;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PaneTree {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<Node>,
    /// The pane that takes the keyboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
    /// The pane shown alone, when one is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoomed: Option<String>,
}

impl Node {
    fn leaves<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Node::Pane { id } => out.push(id),
            Node::Split { a, b, .. } => {
                a.leaves(out);
                b.leaves(out);
            }
        }
    }

    fn first(&self) -> &str {
        match self {
            Node::Pane { id } => id,
            Node::Split { a, .. } => a.first(),
        }
    }

    /// Without the panes `keep` refuses; None when none is left. `gone_active` gets the pane to
    /// activate if the active one is removed: the first of what took its place.
    fn prune(
        self,
        keep: &dyn Fn(&str) -> bool,
        active: Option<&str>,
        next: &mut Option<String>,
    ) -> Option<Node> {
        match self {
            Node::Pane { id } => keep(&id).then_some(Node::Pane { id }),
            Node::Split { dir, ratio, a, b } => {
                let had_a = active.is_some_and(|x| a.contains(x));
                let had_b = active.is_some_and(|x| b.contains(x));
                match (a.prune(keep, active, next), b.prune(keep, active, next)) {
                    (Some(a), Some(b)) => Some(Node::Split {
                        dir,
                        ratio,
                        a: Box::new(a),
                        b: Box::new(b),
                    }),
                    (Some(n), None) => {
                        if had_b && next.is_none() {
                            *next = Some(n.first().to_owned());
                        }
                        Some(n)
                    }
                    (None, Some(n)) => {
                        if had_a && next.is_none() {
                            *next = Some(n.first().to_owned());
                        }
                        Some(n)
                    }
                    (None, None) => None,
                }
            }
        }
    }

    fn contains(&self, pane: &str) -> bool {
        match self {
            Node::Pane { id } => id == pane,
            Node::Split { a, b, .. } => a.contains(pane) || b.contains(pane),
        }
    }

    /// Replaces pane `target` with a split of it and `new`. Whether it found the target.
    fn split(&mut self, target: &str, new: &str, dir: Dir) -> bool {
        match self {
            Node::Pane { id } if id == target => {
                let old = std::mem::replace(self, Node::Pane { id: String::new() });
                *self = Node::Split {
                    dir,
                    ratio: 0.5,
                    a: Box::new(old),
                    b: Box::new(Node::Pane { id: new.to_owned() }),
                };
                true
            }
            Node::Pane { .. } => false,
            Node::Split { a, b, .. } => a.split(target, new, dir) || b.split(target, new, dir),
        }
    }

    fn rects(&self, r: Rect, out: &mut Vec<(String, Rect)>) {
        match self {
            Node::Pane { id } => out.push((id.clone(), r)),
            Node::Split { dir, ratio, a, b } => {
                let (ra, rb) = divide(r, *dir, *ratio);
                a.rects(ra, out);
                b.rects(rb, out);
            }
        }
    }

    fn at_mut(&mut self, path: &[bool]) -> Option<&mut Node> {
        match (path.split_first(), self) {
            (None, n) => Some(n),
            (Some((side, rest)), Node::Split { a, b, .. }) => {
                if *side { b } else { a }.at_mut(rest)
            }
            _ => None,
        }
    }

    /// The splits from the root down to `pane`, as paths, nearest last.
    fn ancestors(&self, pane: &str, here: &mut Path, out: &mut Vec<(Path, Dir, bool)>) -> bool {
        match self {
            Node::Pane { id } => id == pane,
            Node::Split { dir, a, b, .. } => {
                for (side, child) in [(false, a), (true, b)] {
                    if child.contains(pane) {
                        out.push((here.clone(), *dir, side));
                        here.push(side);
                        return child.ancestors(pane, here, out);
                    }
                }
                false
            }
        }
    }
}

fn divide(r: Rect, dir: Dir, ratio: f32) -> (Rect, Rect) {
    match dir {
        Dir::Right => {
            let w = r.w * ratio;
            (
                Rect { w, ..r },
                Rect {
                    x: r.x + w,
                    w: r.w - w,
                    ..r
                },
            )
        }
        Dir::Down => {
            let h = r.h * ratio;
            (
                Rect { h, ..r },
                Rect {
                    y: r.y + h,
                    h: r.h - h,
                    ..r
                },
            )
        }
    }
}

impl PaneTree {
    pub fn single(id: &str) -> Self {
        Self {
            root: Some(Node::Pane { id: id.to_owned() }),
            active: Some(id.to_owned()),
            zoomed: None,
        }
    }

    /// The panes, in reading order.
    pub fn panes(&self) -> Vec<&str> {
        let mut out = Vec::new();
        if let Some(r) = &self.root {
            r.leaves(&mut out);
        }
        out
    }

    /// The pane that takes the keyboard: the active one, else the first.
    pub fn active(&self) -> Option<&str> {
        self.active
            .as_deref()
            .filter(|a| self.root.as_ref().is_some_and(|r| r.contains(a)))
            .or_else(|| self.root.as_ref().map(Node::first))
    }

    /// Fits the tree to the host's panes (oldest first). A pane that ended leaves, and what was beside
    /// it takes its space (and the keyboard, if it had it); a new one goes beside `pending`'s target
    /// in its direction when it names one here, else to the right of the active pane.
    pub fn reconcile(&mut self, live: &[String], pending: Option<(&str, Dir)>) {
        let mut next = None;
        let active = self.active.clone();
        self.root = self.root.take().and_then(|r| {
            r.prune(
                &|id| live.iter().any(|l| l == id),
                active.as_deref(),
                &mut next,
            )
        });
        if let Some(n) = next {
            self.active = Some(n);
        }
        let mut pending = pending;
        for id in live {
            let known = self.root.as_ref().is_some_and(|r| r.contains(id));
            if known {
                continue;
            }
            match &mut self.root {
                None => self.root = Some(Node::Pane { id: id.clone() }),
                Some(root) => {
                    let placed = pending
                        .take()
                        .is_some_and(|(target, dir)| root.split(target, id, dir));
                    if placed {
                        self.active = Some(id.clone());
                        self.zoomed = None;
                    } else {
                        let beside = self
                            .active
                            .clone()
                            .filter(|a| root.contains(a))
                            .unwrap_or_else(|| root.first().to_owned());
                        root.split(&beside, id, Dir::Right);
                    }
                }
            }
        }
        if self.active.as_ref().is_some_and(|a| !live.contains(a)) || self.active.is_none() {
            self.active = self.root.as_ref().map(|r| r.first().to_owned());
        }
        if self.zoomed.as_ref().is_some_and(|z| !live.contains(z)) {
            self.zoomed = None;
        }
    }

    /// Splits pane `target` with `new` beside it; the new one takes the keyboard, and a zoom ends.
    pub fn split(&mut self, target: &str, new: &str, dir: Dir) -> bool {
        let done = self
            .root
            .as_mut()
            .is_some_and(|r| r.split(target, new, dir));
        if done {
            self.active = Some(new.to_owned());
            self.zoomed = None;
        }
        done
    }

    /// Each pane's place in the unit square.
    pub fn rects(&self) -> Vec<(String, Rect)> {
        let mut out = Vec::new();
        if let Some(r) = &self.root {
            r.rects(
                Rect {
                    x: 0.,
                    y: 0.,
                    w: 1.,
                    h: 1.,
                },
                &mut out,
            );
        }
        out
    }

    /// Sets the share of the split at `path`, kept between [`MIN_RATIO`] and its complement.
    pub fn set_ratio(&mut self, path: &[bool], ratio: f32) {
        if let Some(Node::Split { ratio: r, .. }) = self.root.as_mut().and_then(|n| n.at_mut(path))
        {
            *r = ratio.clamp(MIN_RATIO, 1. - MIN_RATIO);
        }
    }

    /// Moves the nearest divider beside the active pane that runs across `nav`, by `step` of its
    /// split's space. Whether one moved.
    pub fn resize(&mut self, nav: Nav, step: f32) -> bool {
        let Some(active) = self.active().map(str::to_owned) else {
            return false;
        };
        let want = match nav {
            Nav::Left | Nav::Right => Dir::Right,
            Nav::Up | Nav::Down => Dir::Down,
        };
        let mut chain = Vec::new();
        if let Some(r) = &self.root {
            r.ancestors(&active, &mut Vec::new(), &mut chain);
        }
        let Some((path, _, _)) = chain.into_iter().rev().find(|(_, d, _)| *d == want) else {
            return false;
        };
        let delta = if matches!(nav, Nav::Right | Nav::Down) {
            step
        } else {
            -step
        };
        if let Some(Node::Split { ratio, .. }) = self.root.as_mut().and_then(|n| n.at_mut(&path)) {
            *ratio = (*ratio + delta).clamp(MIN_RATIO, 1. - MIN_RATIO);
            return true;
        }
        false
    }

    /// The pane next to the active one in direction `nav`: of those touching its edge, the one
    /// sharing the most of it. None at the edge.
    pub fn neighbor(&self, nav: Nav) -> Option<String> {
        let rects = self.rects();
        let active = self.active()?;
        let (_, a) = rects.iter().find(|(id, _)| id == active)?;
        const EPS: f32 = 1e-4;
        let overlap = |s0: f32, s1: f32, t0: f32, t1: f32| (s1.min(t1) - s0.max(t0)).max(0.);
        rects
            .iter()
            .filter(|(id, _)| id != active)
            .filter_map(|(id, r)| {
                let (touch, shared) = match nav {
                    Nav::Right => (
                        (r.x - (a.x + a.w)).abs() < EPS,
                        overlap(a.y, a.y + a.h, r.y, r.y + r.h),
                    ),
                    Nav::Left => (
                        ((r.x + r.w) - a.x).abs() < EPS,
                        overlap(a.y, a.y + a.h, r.y, r.y + r.h),
                    ),
                    Nav::Down => (
                        (r.y - (a.y + a.h)).abs() < EPS,
                        overlap(a.x, a.x + a.w, r.x, r.x + r.w),
                    ),
                    Nav::Up => (
                        ((r.y + r.h) - a.y).abs() < EPS,
                        overlap(a.x, a.x + a.w, r.x, r.x + r.w),
                    ),
                };
                (touch && shared > EPS).then_some((id, shared))
            })
            // The most shared edge; on a tie, the first in reading order (top, then left).
            .fold(None::<(&String, f32)>, |best, c| match best {
                Some(b) if b.1 >= c.1 - EPS => Some(b),
                _ => Some(c),
            })
            .map(|(id, _)| id.clone())
    }

    /// The pane after (or before) the active one in reading order, wrapping around.
    pub fn cycle(&self, forward: bool) -> Option<String> {
        let panes = self.panes();
        let i = panes.iter().position(|p| Some(*p) == self.active())?;
        let n = panes.len();
        let j = if forward {
            (i + 1) % n
        } else {
            (i + n - 1) % n
        };
        Some(panes[j].to_owned())
    }

    /// Zooms the active pane, or ends the zoom. Only a tree of several panes zooms.
    pub fn toggle_zoom(&mut self) {
        self.zoomed = match self.zoomed {
            Some(_) => None,
            None if self.panes().len() > 1 => self.active().map(str::to_owned),
            None => None,
        };
    }

    /// Makes `pane` the active one, if it is here. A zoom moves with it.
    pub fn activate(&mut self, pane: &str) {
        if self.root.as_ref().is_some_and(|r| r.contains(pane)) {
            self.active = Some(pane.to_owned());
            if self.zoomed.is_some() {
                self.zoomed = Some(pane.to_owned());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn splits_place_panes_and_reconcile_follows_the_host() {
        let mut t = PaneTree::default();
        t.reconcile(&ids(&["a"]), None);
        assert_eq!(t.panes(), vec!["a"]);
        assert_eq!(t.active(), Some("a"));
        // A pane split below "a", reported by the host before the app heard back.
        t.reconcile(&ids(&["a", "b"]), Some(("a", Dir::Down)));
        assert_eq!(t.active(), Some("b"));
        let r = t.rects();
        assert_eq!(
            r[0].1,
            Rect {
                x: 0.,
                y: 0.,
                w: 1.,
                h: 0.5
            }
        );
        assert_eq!(
            r[1].1,
            Rect {
                x: 0.,
                y: 0.5,
                w: 1.,
                h: 0.5
            }
        );
        // The app's own split of "b" to the right, then the host lists it: no second placement.
        assert!(t.split("b", "c", Dir::Right));
        t.reconcile(&ids(&["a", "b", "c"]), None);
        assert_eq!(t.panes(), vec!["a", "b", "c"]);
        assert_eq!(t.active(), Some("c"));
        // An unknown pane (another app's split) goes right of the active one.
        t.reconcile(&ids(&["a", "b", "c", "d"]), None);
        assert_eq!(t.panes(), vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn an_ended_pane_hands_its_space_and_keyboard_to_its_sibling_and_ends_a_zoom() {
        let mut t = PaneTree::single("a");
        t.split("a", "b", Dir::Right);
        t.split("b", "c", Dir::Down);
        t.activate("c");
        t.toggle_zoom();
        assert_eq!(t.zoomed.as_deref(), Some("c"));
        t.reconcile(&ids(&["a", "b"]), None);
        assert_eq!(t.panes(), vec!["a", "b"]);
        assert_eq!(t.active(), Some("b"), "the sibling takes the keyboard");
        assert_eq!(t.zoomed, None);
        assert_eq!(
            t.rects()[1].1,
            Rect {
                x: 0.5,
                y: 0.,
                w: 0.5,
                h: 1.
            }
        );
        t.reconcile(&ids(&[]), None);
        assert_eq!(t.root, None);
        assert_eq!(t.active(), None);
    }

    #[test]
    fn focus_moves_by_geometry_and_dividers_move_and_stay_in_bounds() {
        // a | (b over c)
        let mut t = PaneTree::single("a");
        t.split("a", "b", Dir::Right);
        t.split("b", "c", Dir::Down);
        t.activate("a");
        assert_eq!(t.neighbor(Nav::Right).as_deref(), Some("b"));
        assert_eq!(t.neighbor(Nav::Left), None);
        t.activate("c");
        assert_eq!(t.neighbor(Nav::Up).as_deref(), Some("b"));
        assert_eq!(t.neighbor(Nav::Left).as_deref(), Some("a"));
        assert_eq!(t.cycle(true).as_deref(), Some("a"));
        assert_eq!(t.cycle(false).as_deref(), Some("b"));

        // From "c", Left moves the outer divider; Up the inner one.
        assert!(t.resize(Nav::Left, 0.1));
        assert!((t.rects()[0].1.w - 0.4).abs() < 1e-5);
        assert!(t.resize(Nav::Up, 0.2));
        assert!((t.rects()[1].1.h - 0.3).abs() < 1e-5);
        for _ in 0..20 {
            t.resize(Nav::Up, 0.2);
        }
        assert!((t.rects()[1].1.h - MIN_RATIO).abs() < 1e-5);
        t.set_ratio(&[], 5.);
        assert!((t.rects()[0].1.w - (1. - MIN_RATIO)).abs() < 1e-5);
        // Nothing runs across an unsplit pane.
        assert!(!PaneTree::single("x").resize(Nav::Left, 0.1));
    }

    #[test]
    fn zoom_needs_several_panes_and_follows_the_keyboard() {
        let mut t = PaneTree::single("a");
        t.toggle_zoom();
        assert_eq!(t.zoomed, None);
        t.split("a", "b", Dir::Right);
        t.toggle_zoom();
        assert_eq!(t.zoomed.as_deref(), Some("b"));
        t.activate("a");
        assert_eq!(t.zoomed.as_deref(), Some("a"));
        t.toggle_zoom();
        assert_eq!(t.zoomed, None);
    }

    #[test]
    fn it_round_trips_through_the_state_file() {
        let mut t = PaneTree::single("a");
        t.split("a", "b", Dir::Down);
        let s = serde_json::to_string(&t).unwrap();
        assert_eq!(serde_json::from_str::<PaneTree>(&s).unwrap(), t);
    }
}
