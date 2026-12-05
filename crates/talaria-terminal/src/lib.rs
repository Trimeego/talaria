//! Talaria's own terminals (ADR 0011). A host process owns the PTYs, so a terminal outlives the app:
//! quitting, a crash or an update leaves its program running, and the app reattaches on its next
//! launch. libghostty-vt emulates each terminal twice: in the host (which answers the program's
//! queries, keeps its status reports, and snapshots the screen for an attach) and in the app (which
//! draws it). A reboot or logout ends them, like any process.
//!
//! In the app they are [`talaria_rex::Terminal`]s too, ids prefixed [`PREFIX`], so projects,
//! attention, the menu bar and the status socket treat both kinds alike.

pub mod client;
pub mod colors;
pub mod drop;
pub mod host;
pub mod hosts;
pub mod wire;

use std::collections::BTreeMap;

/// Marks an embedded terminal's id among Rex's block ids.
pub const PREFIX: &str = talaria_rex::EMBEDDED_PREFIX;
/// The "session" every embedded terminal is in, for code that groups by Rex session.
pub const SESSION: &str = "talaria";

pub use talaria_rex::is_embedded;

/// The host's id for an embedded terminal's block id.
pub fn host_id(block_id: &str) -> Option<&str> {
    block_id.strip_prefix(PREFIX)
}

/// A host terminal (one pane) as the app's terminal model has it.
pub fn to_terminal(i: &wire::Info) -> talaria_rex::Terminal {
    let mut t = talaria_rex::Terminal::new(&format!("{PREFIX}{}", i.id), SESSION);
    t.session_label = "Talaria".into();
    t.title = i.label.clone();
    t.live_title = i.title.clone();
    t.cwd = Some(i.cwd.clone());
    t.panes = vec![i.id.clone()];
    t.replace_records(records(i, ""));
    t
}

fn records(i: &wire::Info, prefix: &str) -> BTreeMap<String, talaria_rex::Record> {
    i.records
        .iter()
        .map(|r| {
            (
                format!("{prefix}{}", r.id),
                talaria_rex::Record {
                    state: talaria_rex::State::parse(&r.state),
                    kind: r.kind.clone(),
                    msg: r.msg.clone(),
                    app: r.app.clone(),
                    updated_at: r.updated_at.clone(),
                },
            )
        })
        .collect()
}

/// The host's panes as the app's terminals: one per group (ADR 0012), its block id the group's.
/// Name, title and folder come from the pane it began with while that lives, else the oldest; every
/// pane's status reports count, so a pane waiting for the user makes the whole terminal wait.
pub fn fold(list: &[wire::Info]) -> Vec<talaria_rex::Terminal> {
    let mut groups: Vec<(&str, Vec<&wire::Info>)> = Vec::new();
    for i in list {
        match groups.iter_mut().find(|(g, _)| *g == i.group_id()) {
            Some((_, v)) => v.push(i),
            None => groups.push((i.group_id(), vec![i])),
        }
    }
    groups
        .into_iter()
        .map(|(g, mut panes)| {
            panes.sort_by(|a, b| a.created.cmp(&b.created).then(a.id.cmp(&b.id)));
            let lead = panes
                .iter()
                .find(|p| p.id == g)
                .copied()
                .unwrap_or(panes[0]);
            let mut t = to_terminal(lead);
            t.block_id = format!("{PREFIX}{g}");
            t.panes = panes.iter().map(|p| p.id.clone()).collect();
            if panes.len() > 1 {
                t.replace_records(
                    panes
                        .iter()
                        .flat_map(|p| records(p, &format!("{}/", p.id)))
                        .collect(),
                );
            }
            t
        })
        .collect()
}

/// The size to open or attach at, from a pane's pixels and its font's cell.
pub fn grid(width: f32, height: f32, cell_w: f32, cell_h: f32) -> wire::Size {
    let cols = (width / cell_w.max(1.0)).floor().clamp(2.0, 1000.0) as u16;
    let rows = (height / cell_h.max(1.0)).floor().clamp(1.0, 500.0) as u16;
    wire::Size {
        cols,
        rows,
        cell_w: cell_w.round() as u16,
        cell_h: cell_h.round() as u16,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(id: &str, group: Option<&str>, created: u64, state: Option<&str>) -> wire::Info {
        wire::Info {
            id: id.into(),
            label: "Terminal".into(),
            cwd: format!("/tmp/{id}"),
            title: None,
            records: state
                .map(|s| wire::Record {
                    id: "r".into(),
                    state: s.into(),
                    kind: Some("permission".into()),
                    msg: None,
                    app: None,
                    updated_at: "1".into(),
                })
                .into_iter()
                .collect(),
            created,
            group: group.map(str::to_owned),
        }
    }

    #[test]
    fn panes_fold_into_one_terminal_that_outlives_its_first_pane() {
        let list = vec![
            info("a", None, 1, None),
            info("b", None, 2, None),
            info("c", Some("a"), 3, Some("blocked")),
        ];
        let ts = fold(&list);
        assert_eq!(ts.len(), 2);
        assert_eq!(ts[0].block_id, "talaria:a");
        assert_eq!(ts[0].panes, vec!["a", "c"]);
        assert_eq!(ts[0].cwd.as_deref(), Some("/tmp/a"));
        assert_eq!(ts[0].status().state, talaria_rex::State::Blocked);
        assert_eq!(ts[1].panes, vec!["b"]);

        // The first pane exits: the terminal keeps its id, led by the oldest pane left.
        let ts = fold(&[info("c", Some("a"), 3, None), info("d", Some("a"), 4, None)]);
        assert_eq!(ts.len(), 1);
        assert_eq!(ts[0].block_id, "talaria:a");
        assert_eq!(ts[0].cwd.as_deref(), Some("/tmp/c"));
        assert_eq!(ts[0].panes, vec!["c", "d"]);
    }
}
