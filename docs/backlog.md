# Backlog

Enhancements to mix in with milestone work and bug fixes. Add an item when one comes up; move it to Done
(with the commit) when it ships. Milestone scope itself lives in the TRD and `docs/status/`.

## Requested

- **Bug: a transcript paragraph drawn one letter per line** (seen 2026-12-02 in `TALARIA_DEMO=project`
  screenshots, dark palette, about half the launches): a paragraph above the first tool card is laid out at
  a few pixels wide and overlaps the cards until something redraws. Not reported in the real app yet. Find
  which element measures it narrow (not `Root::col_w`, which ignores widths under 200 px).
- **Install Hermes Agent automatically** (requested 2026-12-02): when Talaria finds no Hermes on this Mac,
  offer to install it (the splash's "Hermes is not installed" state becomes an Install button), run Hermes's
  official installer, show its progress, then connect. Only on the user's click, never silently; show what
  will run and where it installs first; check the installer's source (official URL over HTTPS, pinned or
  checksummed if Hermes publishes one); never with sudo. Also: offer an update when Hermes is older than the
  contract Talaria was built against. Find Hermes's supported install path (`hermes-agent-ref` install docs)
  before building. (The rule that Claude never installs or repairs Hermes on the user's Mac stands: this is
  the app doing it at the user's request.)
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
- **Palette choices for the chrome** (requested 2026-12-02; not a priority): a few alternatives in each of
  light and dark. Keep today's vibrant blue, and add charcoal and midnight black. Builds on
  `talaria-ui/src/theme.rs` (`DARK`/`LIGHT` become a set of named palettes; `Appearance` picks light or dark,
  a new setting picks the palette in each); terminal defaults (`talaria_terminal::colors`) follow the
  chosen palette's text and background.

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

- Scheduled job cards in the project sidebar: a job whose working folder is in the project shows its latest run (name and when it ran; no result text), marked for attention until dismissed; a newer run replaces it (requested 2026-12-02).
- Light and dark themes: Settings → Match macOS appearance / Always light / Always dark (requested 2026-12-02).
- New branch lane: a worktree beside the repo, attached to the project, with a session or Claude Code; lane headers start sessions and Claude Code there and remove a worktree (requested 2026-12-02).
- Model icons: makers' logos by default, or a chosen icon per model family or model, beside its sessions in the sidebar (requested 2026-12-02).
- Project ⋯ menu: Open in Cursor / Zed, only for editors installed on this Mac (requested 2026-12-02).
- Last lines of a reply no longer hidden in a wide window; narrow windows fit (56e2c98).
- Splash screen and About box (55c06cc).
- Transcript scrolls back freely; long lines wrap (3429166).
- Developer ID signing and notarization (89a2153).
