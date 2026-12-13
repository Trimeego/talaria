# 0011: Talaria's own terminals, in a host process that outlives the app

Status: accepted (2026-12-02)

## Context

The TRD puts terminals behind one backend: Rex when it is installed, an embedded libghostty terminal when it is
not. It asked for a libghostty spike at the start of M4, with `alacritty_terminal` as the fallback if the C API
was not stable, and said "sessions live as long as Talaria is running; persistence across restarts is out of
scope". During M4 the user changed that last point: embedded terminals should survive restarts. Rex is optional:
nothing else in Talaria needs it, and the user later made Talaria's own terminals the default.

## Spike

- libghostty-vt 1.0 shipped in November 2026 with a stable C ABI. The Rust bindings (`libghostty-vt` and
  `libghostty-vt-sys`, uzaaft/libghostty-rs) build it from Ghostty's source with Zig. Their crates.io release
  pins a pre-1.0 Ghostty, so Talaria follows their main branch at a fixed revision, which pins Ghostty
  `vt-1.0.2`. That needs Zig 0.17 (`brew install zig`; CI uses `mlugg/setup-zig`). The first build fetches
  Ghostty and takes about two minutes.
- libghostty's formatter writes a terminal back out as VT sequences, including modes, cursor, palette,
  scrolling region and working folder (`Extras::ALL`). A fresh terminal of the same size fed that output is the
  same terminal. This holds for text, scrollback, the alternate screen and bracketed paste (tested in
  `talaria-terminal/tests/host.rs`).
- Result: libghostty, no fallback.

## Decision

- **A host process owns the terminals.** The app starts `talaria terminal-host` (the same binary) in its own
  session (`setsid`). It serves `~/Library/Application Support/Talaria/terminals-v1.sock`: owner-only, in an
  owner-only folder, peer uid checked. It quits after 30 seconds with no terminals and no app connected.
  Quitting Talaria, a crash or an update leaves the terminals running, and the next launch reattaches. A reboot
  or logout ends them, like any process.
- **Each terminal is one thread in the host.** The thread owns the PTY (`portable-pty`, the user's login shell,
  so a Finder-launched app still gets their PATH) and a libghostty terminal; libghostty's handles must stay on
  one thread. The host's terminal:
  - answers the program's queries (device attributes, size, xtversion, colour scheme). Only the host does, so a
    reply is never sent twice;
  - keeps the program's OSC 7501 status records by the spec's rules: a report replaces its record, a clear
    removes it and everything beneath it, a new prompt drops `working` and `blocked`, and at most 256 are kept;
  - tracks the title and working folder;
  - on attach, resizes to the viewer's size first, then sends the formatted screen, then everything after.
    Snapshot and subscription happen in one step on the owning thread, so nothing is missed or repeated.
- **Protocol** (`talaria_terminal::wire`, version 1, also in the socket's name):
  - every connection opens with one JSON request line and gets one JSON reply line;
  - `list`, `open`, `close` stop there;
  - `watch` continues with one line per change, carrying the whole list each time;
  - `attach` continues with binary frames both ways (`[kind][u32 length][payload]`): output and end from the
    host, input and resize from the app.
  - Requests are checked before the host acts: absolute existing folder, short labels, no control characters in
    a command. An older host can meet a newer app after an update, so this stays small and versioned.
- **The app keeps its own libghostty copy** for drawing (`talaria-ui/src/terminal_view.rs`):
  - rows go to gpui as styled runs on a monospace grid, wide characters on their own columns;
  - keys go through libghostty's key encoder, so terminal modes and the Kitty keyboard protocol are respected;
    ⌘ keys stay the app's, except ⌘C and ⌘V;
  - mouse events go through its mouse encoder when the program asks for the mouse; Shift selects anyway;
  - selection uses libghostty's gestures (double and triple click, Option for a rectangle) and its formatter
    for ⌘C;
  - paste is bracketed when the program asked, with escape characters removed.
- **One model for both kinds.** An embedded terminal is a `talaria_rex::Terminal` with id
  `talaria:<host id>` (`EMBEDDED_PREFIX`). Project assignment, lanes, activity, Needs you, the Dock badge, the
  menu bar, notifications and the status socket therefore treat Rex's terminals and Talaria's alike. The
  redaction rules of ADR 0010 apply unchanged: a program's message and the shell's title never leave the window.
  `RexView::set` and `set_embedded` each replace only their own kind.
- **Where terminals open** is a setting kept with the layout (`ViewPrefs.terminals`): in Talaria (the default,
  the user's choice) or in Rex. When Rex is installed, a project's terminal menu and ⌘K also offer the other
  place for one terminal. If Rex is chosen but missing, terminals open in Talaria and the menu says why. The UI
  decides, and `Action::NewTerminal { embedded }` carries the decision. A new Rex terminal joins the Rex
  session the project's other Rex terminals are in. A Talaria terminal opens in the main pane in place of a session. End (asks twice) closes it, and so
  does exiting the shell.
- **Commands** (Claude Code) are typed into the login shell once it has started, as with Rex, so the user's
  PATH and shell setup apply.

## Consequences

- The TRD's `TerminalBackend` trait is not a Rust trait. Both backends feed one terminal model, and only the
  operations differ:
  - Rex: `talaria_rex::cli`, which brings Rex forward;
  - Talaria: `talaria_terminal::client`, which shows the pane.

  A trait would add indirection without a second caller.
- **Limit: the alternate screen.** The formatter covers the active screen only. Reattaching while a full-screen
  program (vim, less, htop) runs restores what is on screen, but the shell history beneath it is lost for this
  viewer. Claude Code draws inline on the main screen, so it is unaffected.
- **Limit: shell integration.** There is none yet (no OSC 133 or OSC 7 from a stock zsh). So:
  - a terminal's folder is where it was opened until the shell reports another;
  - a `working` record from a program that exits without clearing it stays until a prompt is seen.
  Injecting integration, as Ghostty does, is a later step.
- **Limit: the socket path.** A Unix socket path has room for 103 bytes on macOS. A very long home folder makes
  the host unable to bind, and the app says so plainly.
- Building now needs Zig 0.17. Without it, the libghostty build script fails with a clear message.
- Nothing a terminal shows is logged, and nothing is written to disk. Scrollback lives in memory, in the host
  and the app.

## Drops (2026-12-03)

- Files dragged from Finder onto a pane type their paths into its program, as Terminal.app and Ghostty do:
  each path backslash-escaped (Ghostty's character set), joined by spaces, with a trailing space; Option held
  while dropping single-quotes each path instead. The text goes through the same paste as ⌘V
  (`talaria_terminal::drop::frame_paste`), so a program that asked for bracketed paste (Claude Code) sees a
  paste. The pane becomes the active one and takes the keyboard (not in a demo window).
- A name with a control character is left out and a notice says how many, never which: a newline is legal in
  a macOS file name and would run what follows in an unbracketed shell. Quoting it `$'…'` was rejected: only
  some shells read that, and programs that are not shells (Claude Code) would receive it literally.
- The drop target is an overlay drawn only while something is dragged; a border would change the size the
  terminal fits to. The view ignores mouse moves and releases during any drag, so a file dragged across vim or
  tmux sends them no mouse reports.
- Dropped paths are terminal input: never logged (`DropText`'s Debug redacts them).
- Only real files and folders drop: gpui registers `NSFilenamesPboardType` alone, so promised files
  (screenshot thumbnails, Photos, Mail) do not. Rex terminals take drops in Rex's own window.
- The message box takes drops too (`session::composer_drop`): images are attached (as the paperclip does),
  other files are named at the end of the message (in backticks when the path has spaces); a remote profile
  takes only images, since its agent cannot read this Mac's files.
- Amendment 2026-12-06: the whole session pane is the drop target (header, transcript and message box), with
  one handler, so a drop cannot attach twice; a docked terminal beside it keeps its own. An image goes with a
  message only when `prompt.submit` names it (`attachments: [{path, mime}]`, the path `image.attach_bytes`
  staged), so the dispatcher counts images being staged per session and a send waits for them (at most 60 s).

## Amendment 2026-12-05: a host per copy of the app (privacy grants)

macOS credits a program's privacy grants (Screen Recording…) to the "responsible" process of its launch chain.
A host the app spawns is credited to the app's window, so once that window quits (any quit or update) every
program in a terminal is credited to itself and Talaria's grants stop applying. A host macOS launches itself
(`open -n`) is its own responsible process and keeps them, but only while its app on disk is not replaced.
Tested with a Developer ID build and a probe in the terminal (`CGPreflightScreenCaptureAccess` and the
responsibility API): granted from the copy, still granted after the source bundle was replaced, and also from a quarantined, notarized build (what a download is); the copy
shows neither in the Dock nor the app switcher, nor answers for the bundle id (that stays `/Applications`).

- **A copy per build.** A bundled Talaria keeps `hosts/<key>.noindex/Talaria.app` beside its state (ditto,
  whole and signed, without the download quarantine, which would make macOS run it translocated; renamed into
  place, one start at a time), where `<key>` names the build (FNV-1a of the executable's size and
  time and the Info.plist), and launches `open -n -g -j -a <copy> --args terminal-host --socket <path>`
  serving `terminals-v1-<key>.sock` (`talaria_terminal::hosts`). The socket path is an argument because macOS
  passes no environment; the host accepts only one of ours in our folder. If the copy or launch fails, the host
  is started directly, so a terminal always opens. Not run from a bundle (`cargo run`), the plain
  `terminals-v1.sock` as before.
- **Several hosts at once.** New terminals go to the current build's host; everything that names a terminal
  goes through `hosts::socket_for` (pane and group ids are remembered from the lists). The app follows every
  host as one list (`watch_all`) and lets a host that is not current go once it has no terminals: it stops
  watching and stops connecting to it (a connection counts as activity), the host idles out, and its copy is
  removed. A watch now also ends when the app hangs up (an empty host has no change to write, so it would
  never have noticed). An older host keeps its terminals until the last ends; it cannot split, and an
  older host's terminals keep their limits (live tiles, phone-sized note) until then.
- **Ids carry the host's process id** (`<secs>-<pid>-<n>`), since two hosts each count from 0.
- **Limits.** A host from before this amendment does not end its watch on a hang-up, so once empty it stays
  running (idle, harmless) until killed or the Mac restarts. Replacing the app without relaunching it leaves
  the running app starting hosts directly (on its own socket) for that session. An unnotarized build carrying
  the download quarantine cannot start a host at all (macOS holds it); releases are notarized.

## Amendment 2026-12-07: names the user gives terminals

A terminal (Talaria's own, Rex's or another Mac's) is renamed from its sidebar row's ⋯ menu. The name is
Talaria's alone: saved by block id in the state file (`terminal_names`, `talaria_core::terminals::RexView::names`)
and never sent to the host or to Rex, so it needs no change to the wire protocol and works the same for every
kind of terminal. It wins over the program's own name wherever the terminal is named (sidebar, pane header,
notifications, menu bar, phone); the icon still follows the program. Clearing it, or typing the program's own
name, goes back to following the program. Ending a terminal from Talaria forgets its name; a Rex terminal that
goes away leaves a few bytes behind, which is harmless.

## Amendment 2026-12-12: find in a terminal

⌘F in a pane opens a find box floating over its top-right corner. It floats, rather than taking rows, because a smaller pane would resize the program (a full-screen one redraws) and restart the search. A match found under it is scrolled down into sight, and at the very start of the history, where nothing is above to scroll to, the box moves to the bottom corner. The search runs in the app, with libghostty's own `Search`, over the
view's own copy of the terminal: its screen and the scrollback that view keeps (10,000 lines), the primary
and alternate screens apart. The host is not asked, so nothing changes on the wire, and old hosts work. A pane
opened since the program printed something holds only what the host's snapshot replayed. Matching is
libghostty's: exact bytes, with ASCII letters in either case. Return and ⌘G go to the next match up (older
output), ⇧Return and ⇧⌘G back down. The selected match becomes the terminal's selection, so it is drawn as
one and ⌘C copies it once the bar is closed. The other matches on screen are tinted with the selection colour.
⌘F anywhere else still finds sessions. What is looked for is not saved, and never logged.

## Amendment 2026-12-12: a typed command waits for the first prompt

A command was typed into a new shell 400 ms after it started. Startup files that ask something before the
first prompt take their answer from the terminal: oh-my-zsh's "Would you like to update? [Y/n]" took the
command's first character, the rest ran as something else (`rintf`, `cho`), and a line that loses its opening
quote changes meaning. Every caller (project tools, sign-in helpers, provider setup, dashboard actions) sends
such single-quoted lines.

Now the host holds the command until the shell's line editor is waiting at its first prompt, seen as
bracketed paste (mode 2004) turning on: zsh, bash 5.1+ and fish set it at every prompt, and a startup
question read with `read` does not. The question shows on its own and gets the user's answer; the command
follows at the prompt. A shell that never turns the mode on (bash 3.2, or the user switched it off) gets the
command after 10 seconds, the old behaviour; a startup question left unanswered that long in such a shell
can still take its first character. No wire change.

The host tests no longer read the developer's startup files (a throwaway `ZDOTDIR`; its `.zshrc` asks a
question in a folder holding `.ask-first`, the regression test) and every wait in them has a deadline: the
update question once made them wait forever.

## Amendment 2026-12-13: synchronized output

Programs that redraw a whole screen at a time wrap each frame in synchronized output (mode 2026) so a
terminal draws it only once it is complete. Talaria drew after every batch of output, and output arrives
in chunks that end anywhere: Kimi Code writes a frame in several pieces (about one frame in thirteen was
split while it streamed), so half of a new frame showed over the last one and the screen flickered.
Claude Code writes each frame in one piece, so it never showed.

While the program has a frame open the view keeps painting the last finished frame, and draws again when
the frame closes or after a second (`SYNC_HOLD`, Ghostty's limit), so a program that dies mid-frame cannot
freeze the pane. The phone's terminal does the same (`core_holding`). The host and the wire are unchanged:
the host only forwards bytes, and its own copy is never drawn.
