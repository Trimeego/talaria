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
pub mod host;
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

/// A host terminal as the app's terminal model has it.
pub fn to_terminal(i: &wire::Info) -> talaria_rex::Terminal {
    let mut t = talaria_rex::Terminal::new(&format!("{PREFIX}{}", i.id), SESSION);
    t.session_label = "Talaria".into();
    t.title = i.label.clone();
    t.live_title = i.title.clone();
    t.cwd = Some(i.cwd.clone());
    let records: BTreeMap<String, talaria_rex::Record> = i
        .records
        .iter()
        .map(|r| {
            (
                r.id.clone(),
                talaria_rex::Record {
                    state: talaria_rex::State::parse(&r.state),
                    kind: r.kind.clone(),
                    msg: r.msg.clone(),
                    app: r.app.clone(),
                    updated_at: r.updated_at.clone(),
                },
            )
        })
        .collect();
    t.replace_records(records);
    t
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
