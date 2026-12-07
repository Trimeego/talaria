# 0010: Projects, with Hermes sessions and Rex terminals

Status: accepted (2026-12-02)

## Context

The user's primary working view is a project (for example "Kraft") holding both Hermes sessions and terminals
for development work and Claude Code. Working through Hermes or through Claude Code in a terminal should feel
like one experience: the same states, shown the same way. The layout follows Hermes Desktop: small icons switch
the sidebar's middle block, the profile control sits bottom left, settings and layout controls top right, and a
project can be navigated into.

## Decision

- **Projects are Hermes's own** (`projects.list`, `projects.tree`, `projects.project_sessions`,
  `projects.create`, `projects.update`, `projects.set_active`, `session.workspace.move`), the list Hermes Desktop
  shows. Each has a name, icon, colour and folders, and groups its sessions as project, then repo, then lane (a
  branch or worktree). They belong to one profile on one machine; Talaria shows the projects of the profile on
  screen. Talaria adds terminals to them; it stores nothing about projects except which terminals it opened.
- **Terminals are Rex blocks.** Talaria keeps one Rex session per project (labelled with the project's name,
  remembered by id under the profile and primary folder, since labels can repeat and adopting a folder group
  changes its id) and also adopts any Rex terminal whose working folder is inside one of the project's
  folders: the closest folder wins, and Home, the filesystem root and home folders never claim terminals.
  A new terminal opens in the project's primary folder, in the remembered session, else a session already
  holding the project's terminals, else a new one; "Claude Code" types `claude` into the new shell, so the
  shell stays when Claude Code exits. Terminals show for profiles on this Mac only.
- **Clicking a terminal brings Rex forward.** With Rex's Remote Control on (Rex Settings, General), Rex goes
  to the terminal's session and tab (`session.select`). Without it, Talaria focuses the pane in its tab and
  brings Rex to the front showing whatever session it was on (checked against real Rex: the window stayed on
  the session it was showing). Notifications about a terminal are skipped while Rex is in front. Talaria does not draw terminals yet. Embedding a
  terminal view inside Talaria (a terminal emulator such as libghostty) is a later milestone.
- **One status language.** Rex's `program_status` (reported by programs with OSC 7501; Claude Code already
  does) maps onto Talaria's session activity:

  | Rex terminal | Hermes session | Talaria shows |
  | --- | --- | --- |
  | `working` | turn running | Working |
  | `blocked` (`permission`, `question`, `auth`) | approval or clarify waiting | Needs you |
  | `error` | last turn failed | Failed |
  | `done`, not yet opened | finished, unread | Finished (subtle, until opened) |
  | `idle`, no record | idle | nothing |

  Status is read once with `program_status` and followed through `program_status_changed` and
  `program_status_removed` events. A terminal's `msg` is shown as plain text in the project list but never in
  notifications or the menu bar, which name the terminal and the kind of wait only (as for prompts, ADR 0005).
- **Attention counts terminals.** A blocked terminal counts toward the Dock badge, joins the sidebar's Needs you,
  is listed in the menu bar (Approve, Answer or Sign in, then "Claude Code · Kraft") and notifies once per wait
  while Talaria is not in front; clicking any of these brings Rex forward at it. Working and failed terminals
  are listed in the menu bar too. `talaria status` and the status socket carry every terminal as a record
  with `kind: "terminal"`, `profile: "rex:terminals"` (a colon never appears in a profile name), the block id as `session_id` and the label as `title` (a
  session's record is unchanged). None of these ever carries the program's message.
- **Talking to Rex** goes through the `rex` command line with `--json` in the gpui-free `talaria-rex` crate,
  found through `TALARIA_REX`, the PATH, or Rex's server bundle (an app opened from the Finder has no shell
  PATH). Reading never starts a Rex server (`--autostart=false`); only opening a terminal may. Rex scopes block
  targets to a session, so block calls name it with `-s`. One `rex events --all --json` follower (restarted
  with backoff; a closed pipe ends it when Talaria quits) keeps status, folders (`pwd_changed`) and titles
  current; structure events (top-level `session_created`/`session_destroyed`; `block_created`/`block_closed`,
  `window_created`/`window_closed` inside a session) trigger a debounced re-list that reads only new
  terminals. If Rex is missing, projects still show their sessions and the terminal menu says Rex is needed.

## Layout (minimal by request)

Every control earns its place; everything is also in the ⌘K palette.

- **Title bar** (Talaria draws it; the window buttons sit over its left end): the sidebar toggle (⌘B) and New
  session (⌘N) on the left; two menus on the right. **Layout**: sidebar left, right (⌘\) or none.
  **Settings**: the management screens (Inbox, Scheduled tasks, Skills, Tools, MCP servers, Machines), the
  palette and the command-line installer. New Inbox runs put a neutral dot on the Settings icon (orange stays
  reserved for "needs you"). This replaces the sidebar's Manage group.
- **Sidebar**: search; Needs you and Pinned when they have anything; then one **focus block** whose header
  names it and carries three small icons switching it between Recent, Projects and Archived.
- **Projects focus**: every project (Hermes Desktop's rule: real projects, then folder groups that have
  sessions, then Home) with its tinted icon and the sessions on its card, and "Show all N sessions". Clicking
  a project navigates in ("All projects" goes back): repos (named only when there are several), their branch
  and worktree lanes, and each lane's sessions (and, with slice 3, terminals) with their state on the line.
- **Profile rail** at the foot: a square per profile, grouped by machine; the one on screen carries the
  connection's state as a dot, another profile with something waiting carries an orange one. It replaces the
  profile chips and the connection footer.
- **Icons** are Lucide SVGs (ISC) bundled in the binary. Hermes Desktop stores project icons as codicon names;
  Talaria keeps those names and draws the matching Lucide icon, so both apps show the same picture.
- **Layouts**: the title bar's Layout menu and the saved `view` (focus and sidebar place, remembered across
  launches). Hermes Desktop's pane layouts (session and terminal split, terminal deck, quad, saved layouts)
  need embedded terminals and come with them.

"Done, not yet looked at" for a terminal: Talaria cannot see the user looking at a pane in Rex, so it keeps a
seen marker in memory, set when the user opens the terminal from Talaria. Anything already `done` when
Talaria first lists counts as seen, so launching does not show a wall of "Finished".

## Consequences

- Projects made in Talaria appear in Hermes Desktop and the other way round.
- A project spanning several machines is not possible with Hermes's projects; that would need a Talaria-only
  grouping later.
- Rex is optional. Everything except terminals works without it.

## Amendment (2026-12-03): cards keep sessions until dismissed

The overview first showed each project's three newest sessions. A session the user keeps as a reminder for
the next day dropped off its card as soon as three newer ones arrived. Now:

- The overview asks `projects.tree` for up to `projects::CARD_LIMIT` (100) sessions per project. A card lists
  every one the user has not dismissed, newest first; "Show all N sessions" leads to the rest.
- A hover action **Dismiss** takes a session off its card, with Undo. Inside the project every session is
  still listed, and a dismissed one offers **Keep on card**. The project's ⋯ menu has **Dismiss all from
  card**. A dismissal records the session's `last_active` at the time: new activity brings it back.
- Dismissals are Talaria's own. They do not archive anything in Hermes, and Recents is unchanged. They are
  saved per profile (`ProfileSaved.dismissed_sessions`), and those of sessions no card lists any more are
  forgotten. The first time a profile's tree loads, sessions idle for more than seven days start dismissed,
  once (`cards_seeded`).
- ⌘N, the title-bar +, the palette, `/new`, the menu-bar item and Quick Entry start the new session in the
  project the sidebar is in (Projects view), or else in the selected session's folder when a project owns
  it (`projects::new_session_folder`). Hermes files sessions into projects by folder, so a session started
  with no folder landed in Home.
- Moving a session that already landed in Home into a project is not possible yet. The shared gateway
  refuses `session.workspace.move` and `session.cwd.set` (-32601) in v0.23.5, though the contract lists
  both (Hermes's developer guide, "Refused").

## Amendment (2026-12-03): folder groups can be hidden

A folder group (`isAuto`) is not a project: Hermes builds it from the sessions whose folder it is and keeps
no record of it, so `projects.delete` has nothing to remove and the ⋯ menu offered no way to get rid of one.
The only way was to archive every session in the folder, and the next session there brought it back.

- A folder group's ⋯ menu has **Hide from Projects** (real projects keep **Remove project…**). It is undoable
  from the toast, so it asks for no confirmation.
- Hiding is Talaria's own, as in Hermes Desktop (its dismissed auto projects): nothing changes in Hermes, and
  the sessions stay in Recents and search. The ids (folder paths) are saved per profile
  (`ProfileSaved.hidden_groups`) and are not forgotten when the folder has no sessions: a hidden folder
  stays hidden when new sessions start in it.
- `AppState::set_projects_at` keeps hidden groups out of `projects`, so the overview, the palette and every
  other reader agree. Those Hermes still lists are kept in `hidden_projects` for the overview's last line,
  "N hidden folders": a click lists them, and a click on one shows it again.
- Only folder groups are hidden. Making a project of a hidden folder shows it, as a project.

## Amendment (2026-12-04): Home, the order, and Projects first

The user's calls:
- **Home is always there.** Every profile has a scratch area for sessions with no backing folder (early,
  exploratory work). Hermes leaves its Home group out while it has no sessions, so Talaria adds an empty
  one (`projects::empty_home`, and an empty listing when entered). Home's + starts a session with no
  folder, as does ⌘N while inside Home (Hermes files it under Home once it has a message, so a new one
  shows on the card after its first reply); Home offers no terminals.
- **The overview's order is the user's choice** (`ViewPrefs.project_order`, the sort button in the
  Projects header): A–Z (case ignored; projects, then folder groups) or most recently active (projects
  and folder groups together). Home leads in both. Before this the order was fixed: projects A–Z, then
  folder groups by activity, then Home last.
- **Projects is the first focus and the default**, followed by Recent, Artifacts and Archived. Prefs saved
  before then open on Projects once (`ViewPrefs::migrate`, `focus_v`); a later choice stays.

## Amendment (2026-12-04): open terminals stay on the cards

A terminal or Claude Code session showed on its project's card only while it had something to say, so one
that had finished was easy to lose. Now every open terminal is on its project's card until it ends. One of
Talaria's own that no project claims (its shell is in the home folder, say) shows on Home; Rex terminals no
project claims stay in Rex, as before. Home still offers no new terminals.

## Amendment (2026-12-04): cards fold

The chevron on a project's row folds its card and opens it again; clicking the row still enters the project.
Cards are open by default and the choice is saved per profile (`AppState.folded_projects`). A folded row shows
a dot in the colour of whatever inside calls for the user.

## Amendment (2026-12-05): any icon, searched

A project's icon was one of the 28 codicons Hermes Desktop offers. Now it can be any of Lucide's icons or Font
Awesome Free's brand logos (`talaria_core::icon_catalog`, one catalog file made by `scripts/icon-catalog.py`;
the logos are CC BY 4.0 and keep their attribution comment), searched by name and keyword in a popover opened
from the project's icon or "Appearance…" in its menu. Hermes's record stays readable by Desktop: a pick
Desktop cannot draw is kept by Talaria (`AppState.project_icons`, per profile, by project id, re-keyed when an
edit adopts a folder group) and Hermes gets Desktop's closest codicon (most shared search words, else none).
Talaria shows its pick only while Hermes still holds the codicon written with it, so a change made in Desktop
wins. The phone still draws a tinted folder.

## Amendment 2026-12-07: the user's order inside a project

Inside a project, a lane's rows (its sessions and terminals, mixed) can be put in the user's order: Move up /
Move down in a row's ⋯ menu, or dragging the row onto another of the same lane (dragged down it lands after
it, dragged up before it). Rows move only within their lane: a lane is a folder, and Hermes does not move
sessions between folders. New lanes Talaria made and terminals working outside the project's folders are lanes
of their own here. The order is Talaria's (`talaria_core::row_order`), saved per profile by project and lane
as a list of row keys (`s:<session>`, `t:<block>`): rows it does not name come first, in the order Hermes and
the terminal lists give, so new ones show at the top; rows that went are skipped and dropped at the next move
in that lane. The overview's cards keep their own order (recent first, capped), as do Recents and Needs you.
A Rex terminal that restarts gets a new block id and so a new place.

