# Backlog

Enhancements to mix in with milestone work and bug fixes. Add an item when one comes up; move it to Done
(with the commit) when it ships. Milestone scope itself lives in the TRD and `docs/status/`.

## Requested

- **Light and dark themes** (requested 2026-12-02). Follow macOS's appearance by default, with a setting to
  lock Light or Dark. Today there is one dark palette (`talaria-ui/src/theme.rs`, a `const`); it becomes two
  palettes chosen at run time, redrawn when the system appearance changes. Everything already draws from
  `THEME`, including the splash and About card. Check syntax colours, status colours and libghostty's
  terminal palette in both.
- **New branch lane** (requested 2026-12-02). A "New branch lane…" action on a project's repo: name a branch
  (new, or an existing one not checked out yet), create a git worktree for it beside the repo's folder, and
  start a Hermes session or a Claude Code terminal there, so several branches are worked on at once without
  sharing one checkout. Hermes already lists each worktree as its own lane. Needs: a check that the branch
  is not checked out elsewhere, a folder name that cannot collide, and removing a lane's worktree later
  (refused while it has uncommitted changes or running sessions). Check whether Hermes offers a gateway
  method for worktrees before running git ourselves.
- **Providers screen** (requested 2026-12-02), like Hermes Desktop's Settings, Providers, as a management
  screen beside Tools and MCP servers (Settings menu and ⌘K), per profile:
  - *Accounts:* connected sign-ins with their state (Connected), Disconnect; sign-in itself happens in a
    terminal for most (Desktop says so), so offer "Sign in…" that opens a Talaria terminal running the
    provider's login command.
  - *API keys:* the provider list with a masked field each; `model.save_key` saves, `model.disconnect`
    removes every credential for a provider; `model.options` gives the inventory and what is configured.
  - *Custom endpoints:* name, provider id, URL, API mode (auto, Chat Completions, Responses, Anthropic
    Messages), default model, context, key (blank keeps the current one), use for new chats, discover
    models, Test. Probably `config.get`/`config.set` or `profiles.configure`; confirm against the contract
    and Desktop's calls before building. `setup.runtime_check` can back Test.
  - *Local models:* Desktop's one-click local engine and model download; find which calls it uses (it may not
    be the gateway) before promising it.
  - Secrets: a key typed here goes to the gateway and nowhere else; never logged, never in Talaria's state
    file or drafts, never echoed back (the field shows only that a key is set). Screenshots for the status
    page use a throwaway HERMES_HOME.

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

- Model icons: makers' logos by default, or a chosen icon per model family or model, beside its sessions in the sidebar (requested 2026-12-02).
- Project ⋯ menu: Open in Cursor / Zed, only for editors installed on this Mac (requested 2026-12-02).
- Last lines of a reply no longer hidden in a wide window; narrow windows fit (56e2c98).
- Splash screen and About box (55c06cc).
- Transcript scrolls back freely; long lines wrap (3429166).
- Developer ID signing and notarization (89a2153).
