# Backlog

Enhancements to mix in with milestone work and bug fixes. Add an item when one comes up; move it to Done
(with the commit) when it ships. Milestone scope itself lives in the TRD and `docs/status/`.

## Requested

- **Offer a Hermes update** when Hermes is older than the contract Talaria was built against (the second half
  of the install request): `hermes update`, in a Talaria terminal or through the same stage protocol.
- **Providers: Switch back** after a setup changed the profile's default: remember the provider and model
  in use, then send `config.set model "<model> --provider <slug> --global"` from a live session (Hermes
  refuses a global model change without one).
- **Providers:** a form for custom endpoints in Talaria itself would need Hermes's web dashboard API
  (`/api/providers/custom-endpoints`), and live download progress for local models its `/api/local-models/*`;
  the gateway offers neither, so Talaria runs Hermes's own setup in a terminal. Bedrock's sign-in kind (API
  key, key pair, AWS profile) shown without values.
- **Move a session into a project** (requested 2026-12-03): blocked on Hermes. The shared gateway refuses
  `session.workspace.move` and `session.cwd.set` in v0.23.5; offer it once a gateway serves one of them.
## Next up

- **Performance pass (requested 2026-12-03), continued:** switching views lagged and got worse over time. Fixed
  the two causes measured (below); next, if still slow: give the sidebar and transcript their own cached views,
  so terminal output stops re-rendering the whole window, and virtualize long transcripts.
- **Layouts, stage 3 (on hold, 2026-12-02, at the user's request):** a divider to drag between the conversation and the docked terminal; Quad and saved
  layouts (what Quad's four places hold is the user's call: Hermes Desktop's are sessions and files, chat,
  terminal and review, and Talaria has no files or review panes).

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
- Terminal panes: check dragging a divider and the sidebar mark by hand; a per-pane close key; the header
  could show the active pane's folder.

## Done

- Project cards keep sessions until dismissed (requested 2026-12-03, ADR 0010 amendment): a card lists every session the user has not dismissed (no longer only the three newest); Dismiss with Undo, Keep on card inside the project, Dismiss all from card; new activity brings a session back; Recents is unchanged. New sessions from ⌘N, +, the palette and Quick Entry start in the project you are in, so they no longer land in Home.
- In-app updates (ADR 0008): Sparkle 2 is embedded and signed inside out by `xtask bundle` and loaded at run time; "Check for Updates…" in the app menu; `cargo xtask release [--publish]` signs the notarized zip for Sparkle, writes the appcast and creates the GitHub release. Tried end to end with a local feed.
- Empty sessions (requested 2026-12-03): sessions with no messages leave Recents and search (the open one, and one with a draft, attachment or unsent message, stay); a session Talaria made and the user left without writing in is deleted, once Hermes confirms it is still empty. Empty sessions from other clients are only hidden.
- Performance, part 1 (requested 2026-12-03): code blocks were re-highlighted on every frame (about 100 ms a frame for a long session; now remembered, 0.13 ms), and every terminal ever shown stayed attached, reading output and redrawing the window (now only the terminal on screen is attached). `cargo run --release -p talaria-core --example render_cost` measures the transcript's cost.
- Terminal panes (requested 2026-12-03, ADR 0012): split right or down (⌘D, ⌘⇧D, header buttons, Terminal menu), drag dividers or ⌘⌃-arrows to resize, zoom a pane (⌘⇧↩), move between panes (⌘⌥-arrows, ⌘] ⌘[); the layout survives restarts; a muted pane count in the sidebar; End closes every pane.
- Palette choices (requested 2026-12-02): Blue (the original), Charcoal and Midnight black, each in light and dark, from the settings menu (`ViewPrefs.tint`); Talaria's terminals take the palette's text and background (`Request::Appearance.colors`, additive).
- Providers, part 3: a Local models section (Set up a local model… runs `hermes model`, then Local: Hermes's llama.cpp engine, a model sized for this Mac, downloaded and started), listing Hermes's local provider when it is set up.
- Install Hermes Agent when it is missing (requested 2026-12-02): this Mac's "not installed" (a local-only `AttachError::NotInstalled`) shows an offer, then the plan to confirm, then Hermes's official installer run step by step through its stage protocol with progress, Cancel, and a terminal fallback; connects when done.
- Bug fixed: a nested list item drawn one letter per line (a flex row inside a flex row measured its text at the narrowest width; list items are now a padded block with the marker in the padding).
- Providers, part 2: a Custom endpoints section listing the profile's endpoints (in use marked), with Add a custom endpoint… and Change… running Hermes's own setup in a Talaria terminal (requested 2026-12-02).
- Layouts, stage 2: the Layout menu's One pane, Conversation and terminal side by side, and Conversation over terminal; a docked Talaria terminal keeps the conversation on screen, and a session picked takes the keyboard back (requested with the projects work).
- Providers screen, part 1: Settings → Providers (and ⌘K): connected providers (in use, Disconnect), the rest with Add key… (a masked field; the key goes to Hermes's `model.save_key` only), Sign in… or Set up… (Hermes's own `hermes auth add` / `hermes model` in a Talaria terminal), and a filter (requested 2026-12-02).
- Scheduled job cards in the project sidebar: a job whose working folder is in the project shows its latest run (name and when it ran; no result text), marked for attention until dismissed; a newer run replaces it (requested 2026-12-02).
- Light and dark themes: Settings → Match macOS appearance / Always light / Always dark (requested 2026-12-02).
- New branch lane: a worktree beside the repo, attached to the project, with a session or Claude Code; lane headers start sessions and Claude Code there and remove a worktree (requested 2026-12-02).
- Model icons: makers' logos by default, or a chosen icon per model family or model, beside its sessions in the sidebar (requested 2026-12-02).
- Project ⋯ menu: Open in Cursor / Zed, only for editors installed on this Mac (requested 2026-12-02).
- Last lines of a reply no longer hidden in a wide window; narrow windows fit (56e2c98).
- Splash screen and About box (55c06cc).
- Transcript scrolls back freely; long lines wrap (3429166).
- Developer ID signing and notarization (89a2153).
