# Backlog

Enhancements to mix in with milestone work and bug fixes. Add an item when one comes up; move it to Done
(with the commit) when it ships. Milestone scope itself lives in the TRD and `docs/status/`.

## Requested

- **Light and dark themes** (requested 2026-12-02). Follow macOS's appearance by default, with a setting to
  lock Light or Dark. Today there is one dark palette (`talaria-ui/src/theme.rs`, a `const`); it becomes two
  palettes chosen at run time, redrawn when the system appearance changes. Everything already draws from
  `THEME`, including the splash and About card. Check syntax colours, status colours and libghostty's
  terminal palette in both.

## Next up

- **Layouts, stage 2:** split, deck and quad session and terminal layouts, and saved layouts (M4, task #5).
- **In-app updates:** link Sparkle 2, publish notarized releases with an appcast to GitHub Releases
  (ADR 0008). Sign Sparkle.framework inside-out in `xtask bundle`.

## Later

- Universal binary (Apple Silicon and Intel) for releases.
- Signing and notarizing in CI (GitHub Actions secrets), and a first green CI run on GitHub.
- Usage and cost views (`session.stats`, `session.account_usage`), file browser, voice input (M4).
- Talaria terminals: shell integration (OSC 133 and OSC 7 injected, as Ghostty does), so the folder follows
  `cd` and a finished program clears its status; keep the main screen's history when reattaching during a
  full-screen program (ADR 0011).
- Transcript: selection across blocks, copy on user and reasoning rows.
- Sidebar: paging past 200 sessions, sections for messaging sessions.
- Project terminal menu "in Rex" choices: check by hand (synthetic clicks cannot reach the window).

## Done

- Splash screen and About box (55c06cc).
- Transcript scrolls back freely; long lines wrap (3429166).
- Developer ID signing and notarization (89a2153).
