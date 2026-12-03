# 0012: Panes in Talaria's own terminals

Status: accepted (2026-12-03)

## Context

The user asked for parity with Rex's front end in Talaria's own terminals (ADR 0011):
- split a terminal right or down;
- drag the dividers to resize;
- zoom one pane and come back out;
- a compact, subtle sign in the sidebar that a terminal has several panes;
- End closes every pane.

The TRD says nothing about panes.

## Decision

- **Each pane is an ordinary host terminal** (one thread, one PTY, attached on its own).
  - The host learns one thing: which terminal a pane belongs to. `Info.group` is the id of the pane the
    terminal began with. It stays after that pane ends, so the terminal keeps its identity.
  - `Request::Split { id, size }` opens a login shell in pane `id`'s current folder (its home if that
    folder is gone), in the same group, at most `MAX_PANES` (16) per terminal.
  - `Close { id }` ends every pane whose id or group is `id`.
- **No version bump.**
  - `group` is optional and left out for a one-pane terminal, so old and new `Info` read each other.
  - `Split` is a new op rather than a field on `Open`: an older host refuses an unknown op, and the app
    tells the user to quit their terminals first. A field would be ignored silently, leaving an
    ungrouped terminal.
- **The app folds panes into one terminal** (`talaria_terminal::fold`): one `talaria_rex::Terminal` per
  group, block id `talaria:<group>`, listing its panes in `Terminal.panes`.
  - Name and folder come from the first pane while it lives, then from the oldest.
  - Every pane's status reports count (keyed `<pane>/<id>`), so a pane waiting for the user makes the
    whole terminal wait.
  - Projects, attention, the Dock badge, the menu bar and the status socket see one terminal, as before.
- **The app owns the geometry** (`talaria_core::panes::PaneTree`): a binary tree of splits (side by side
  or one over the other, each with its share), the active pane, and the zoomed one.
  - Saved in `Persisted.terminal_panes`, by block id.
  - Fitted to the host's list by `reconcile`: an ended pane leaves, and its sibling takes its space and
    the keyboard; a new pane goes beside the pane the user split (`Model::pending_split`, since the
    host may list it before the reply arrives), else right of the active pane.
  - Layouts of terminals no longer listed are dropped once the host's list is known.
- **Drawing** (`root/panes_view.rs`):
  - each leaf is a `TerminalView`, keyed by pane id;
  - dividers are 5 px handles over a 1 px line: drag `on_drag`, resize from the split container's
    `on_drag_move` bounds, save on drop;
  - a zoomed pane is drawn alone and the others stay attached;
  - when there are several panes, those without the keyboard are dimmed slightly, as Ghostty does.
- **Keys** follow Ghostty and work only while a terminal has the keyboard (key context `Terminal`). A
  Terminal menu lists the commands.

  | Keys | Action |
  |---|---|
  | ⌘D | split right |
  | ⌘⇧D | split down |
  | ⌘⇧↩ | zoom |
  | ⌘⌥ arrows | move between panes |
  | ⌘] / ⌘[ | next / previous pane |
  | ⌘⌃ arrows | move the nearest divider |

  The header has split and zoom buttons. End names the pane count when there is more than one.
- **The sidebar** shows a small muted split icon and the count on the name's line, only for more than one
  pane. It takes no extra height and uses no accent colour.

## Consequences

- A pane ends like a terminal does: its shell exits. There is no per-pane close key yet.
- The header shows the terminal's folder (its first pane's), not the active pane's.
- The divider between the conversation and a docked terminal (Layouts, stage 3) is a separate item and
  stays on hold.
- Synthetic mouse events do not reach the window, so dragging a divider is checked by hand.

## Amendment: ending a terminal from the sidebar (2026-12-03)

End moved from the terminal's header to its sidebar row's ⋯ menu ("End terminal", or "End terminal (N
panes)"; a second click within four seconds confirms). Ending it, or its program exiting, closes its place
in the window: in the main pane the session open before the terminal comes back; in a split or stacked
layout the dock closes and the conversation takes the window (switching layouts, or showing a terminal,
brings the dock back, empty until a terminal is picked), rather than showing an empty or dead
terminal until the user picks something else. A terminal just opened is not closed for being missing from
the host's list; only one that was listed and then disappears. Rex's terminals have no End: they belong to
Rex.
