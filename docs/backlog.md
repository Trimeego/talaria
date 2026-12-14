# Backlog

Enhancements to mix in with milestone work and bug fixes. Add an item when one comes up; move it to Done
(with the commit) when it ships. Milestone scope itself lives in the TRD and `docs/status/`.

## Requested

- When voice goes to `main`: bump `hermes-plugin/talaria-artifacts/plugin.yaml` to 0.4.16. The branch carries the new
  manual at 0.4.15, because Hermes fetches the plugin from `main` and a beta expecting more would ask for an update
  that is not there.
- **Project tools for a profile on another machine.** Today tools appear only where the project lives (the marker is checked on this Mac's disk), so Talaria on a second Mac talking to the first one's Hermes shows none. Idea: ask the other machine's Talaria over the peer connection (ADR 0020) for the project's tools and run them there, showing the run or attaching to its terminal; needs an ADR 0015 amendment first.
- **Dashboards, next steps** (ADR 0021 phase 3): the tool state on the Dock badge and in the menu bar;
  dashboards for SSH remotes and the phone; any MCP server's app (Settings → MCP).
- **Other agents in Talaria terminals know Talaria** (requested 2026-12-06): Codex and the like learn it only by running `talaria help`; consider a note they read.
- **Talaria on another Mac, next steps** (ADR 0020): split panes and their layout for a remote's terminals, Rex
  terminals there, remote terminals in Needs you and on the Dock badge, a demo mode for screenshots.
- **Pictures, next steps** (from 2026-12-06): a rewind puts back the words only (it says to add the pictures
  again): stage the known files again instead; pictures sent in an earlier run of Talaria show only their name,
  since Hermes's own copies are never read (a dashboard route serving a session's images would fix that);
  Markdown in clarify and approval prompts.
- **Talaria on the phone, next steps** (ADR 0019): alerts, Android, making and editing scheduled tasks, live tiles for
  split terminals' other panes, TestFlight. Toolbar care stays a rule: buttons on one centre line, evenly spaced, icons
  in line with the content's edges, 44 pt touch targets, each checked with a screenshot.
- **Offer a Hermes update, only to versions validated against Talaria** (requested 2026-12-03; replaces "offer a
  Hermes update when older than the contract"). A nightly CI job notices each new hermes-agent tag and checks it
  twice: a contract diff against the methods and params Talaria actually calls (generated tables plus the raw
  `call_raw` names), and the live tests run against that tag installed in a throwaway HERMES_HOME (the contract
  alone is not enough: v0.23.5 lists methods the shared gateway refuses). Results go into a `compat.json`
  (version → validated / breaking / untested, minimum Talaria), signed with the Sparkle key and published on a
  fixed GitHub release; a breaking result opens an issue. The app compares the installed Hermes with it and
  offers "Update Hermes to vX" (newest validated, in a Talaria terminal), or says a Talaria update comes first;
  a Talaria that needs a newer Hermes asks for that. To settle first: whether `hermes update` can target a
  version, installing a tag non-interactively on the runner, supporting the current and previous Hermes
  version, and a smoke test calling every raw method once. Write an ADR when it starts.
- **Code review from the project menu** (requested 2026-12-03; research in the session notes): pick a branch,
  commit or PR (`gh`), and run the review as an ordinary Hermes session in the project (title "Review: …", a
  hidden system seed with a review rubric adapted from MIT sources such as PR-Agent's prompts, then one visible
  prompt naming the range), in a throwaway detached worktree when the code is not checked out. Posting to the
  PR is an opt-in follow-up through Hermes's approvals. Runner-up: PR-Agent's plain-diff CLI (`--stdin`, MIT)
  as a tool call. Not via cron: the gateway's `cron.manage` takes no workdir. Open questions: post to the PR?,
  worktree vs project folder, GitLab/Bitbucket, review model, recurring reviews, plain or structured findings.
- **ESP Buddy, next steps** (ADR 0017): find the device by itself, several buddies, captions, hooks for agents
  other than Claude Code, and following a session whose id Hermes changes when it compresses (not its default).
- **Providers: Switch back** after a setup changed the profile's default: remember the provider and model
  in use, then send `config.set model "<model> --provider <slug> --global"` from a live session (Hermes
  refuses a global model change without one).
- **Providers:** live download progress for local models through `/api/local-models/*` (ADR 0014). Bedrock's
  sign-in kind (API key, key pair, AWS profile) shown without values.
- **Move a session into a project** (requested 2026-12-03): blocked on Hermes. The shared gateway refuses
  `session.workspace.move` and `session.cwd.set` in v0.23.5; offer it once a gateway serves one of them.
- **Project tools, next steps** (ADR 0015): "Running from another folder" and "Stop the
  other and start here" once the runner has a machine-readable status (`status --json`); build into a scratch
  folder and rename into place; import a descriptor shipped in the runner's repo; "Follow both logs" as a split;
  a way to change the pinned program (today: edit Talaria's state).
## Next up

- **Performance pass (requested 2026-12-03), continued:** switching views lagged and got worse over time. Fixed
  the two causes measured (below); next, if still slow: give the sidebar and transcript their own cached views,
  so terminal output stops re-rendering the whole window, and virtualize long transcripts.
- **Layouts, stage 3 (on hold, 2026-12-02, at the user's request):** a divider to drag between the conversation and the docked terminal; Quad and saved
  layouts (what Quad's four places hold is the user's call: Hermes Desktop's are sessions and files, chat,
  terminal and review, and Talaria has no files or review panes).

## Later

- Artifacts, check by hand (screen recording was unavailable, so only WebKit's own snapshots were seen): the header, ⋯ menu, Rename, Keep Updated… opening the sheet filled in, the sidebar Pinned section and project-card rows, Settings → Artifacts with the install offer, the Open card on tool rows, the web view's place on resize and with the sidebar on the right, and hiding under overlays. Then a real model making an artifact, Claude Code through `hermes artifacts create`, and plugin RPC over an SSH remote.
- Artifacts, next phases: interactive pages on the phone (its web view has no `talaria` handler yet, so pages are read-only there), and export as an MCP App.
- Universal binary (Apple Silicon and Intel) for releases.
- Signing and notarizing in CI (GitHub Actions secrets). CI today only runs fmt, codegen drift, clippy and tests
  (green since 2026-12-02); releases are still built locally with `cargo xtask release`.
- File browser, voice input (M4).
- Talaria terminals: shell integration (OSC 133 and OSC 7 injected, as Ghostty does), so the folder follows
  `cd` and a finished program clears its status; keep the main screen's history when reattaching during a
  full-screen program (ADR 0011).
- Sidebar: paging past 200 sessions, sections for messaging sessions.
- Project terminal menu "in Rex" choices: check by hand (synthetic clicks cannot reach the window).
- Terminal panes: check dragging a divider and the sidebar mark by hand; a per-pane close key; the header
  could show the active pane's folder.

## Done

- Sign-in helpers (ADR 0022): user-listed helpers in `signin-helpers.json`; agents ask by id (`talaria_request_signin`, `talaria attention signin`), the user runs it in a terminal from Sign-in needed or the palette, the agent learns the exit status.
- Settings → Sign-in helpers: list with Run / Edit / Remove, the file's faults, Add a helper… with a program picker; saves keep faulty helpers and unknown fields.
- Project tool state ring and banners (ADR 0021 amendment 2026-12-08, 59d7793): a tool's `"summary"` read-only tool, asked every minute once its dashboard is allowed; a ring on the project row, a banner naming the project when it turns bad (also ADR 0015's quiet state dot).

- Dashboards stay in the sidebar and open in their own window (ADR 0021 amendment 2026-12-08).
- Dashboards open files in the project (ADR 0021 amendment 2026-12-08, fe633d3): a `file://` `ui/open-link` opens a file inside the tool's root as a terminal ⌘-click does; never at a line.
- Dashboards hand you to an agent (ADR 0021 phase 2, c045b8e): a page's `ui/message` opens a session in the project with its text in the message box, unsent.

- Runners bring their own dashboard (requested 2026-12-07, ADR 0021): a project tool's `"mcp"` and `"app"` show its MCP App (MCP Apps 2026-01-26) from Open dashboard in the project menu, in the artifact web view behind a stand-in `window.parent`; consent per server version, destructive tools confirmed each time, rate limits, Activity; the menu actions stay as the fallback (`talaria_core::mcp_app`, `talaria-app/src/mcp_app.rs`, `root/app_view.rs`).
- Tab and Shift-Tab between a form's fields, and text boxes that keep the caret in sight (requested 2026-12-07): scheduled task, custom endpoint, add a machine and MCP settings forms (`Root::step_form`, `talaria_core::forms`, no wrap; the form scrolls to the field); the scheduled task prompt and every other tall text box scroll as you type. `TALARIA_DEMO_LONG_PROMPT=1`, `TALARIA_DEMO_FOCUS=<n>[,-<m>]`.
- Your own order inside a project (requested 2026-12-07, ADR 0010 amendment): sessions and terminals of a lane move with Move up / Move down in their ⋯ menu or by dragging; saved per profile by lane (`talaria_core::row_order`), new rows first.
- Rename from the sidebar (requested 2026-12-07): Rename is first in every session, terminal and Claude Code row's ⋯ menu, an inline field in the row; a session goes through `session.mutate` as from its header, a terminal's name is Talaria's own (`RexView::names`, saved as `terminal_names`), shown in the sidebar, the pane header, notifications, the menu bar and on the phone.
- Pictures go with the message and Markdown everywhere (requested 2026-12-06): staged images are named in
  `prompt.submit`'s `attachments` (the canonical gateway's `image.attach_bytes` only stages bytes, so every
  picture from the Mac and the phone had been dropped), a send waits for images still being staged, removing a
  chip is local; the whole session pane takes drops; sent messages show their pictures (`talaria_core::pictures`,
  also reading Hermes's stored `@image:` lines and hints); tables and task lists render, and user messages and
  reasoning go through Markdown (`TALARIA_DEMO=markdown`).
- Every agent knows Talaria (requested 2026-12-06, ADR 0018 amendment): the guide became a full manual for agents; Hermes sessions get a short note and the plugin's `talaria_guide` tool, Claude Code gets it through the helper (says it is inside a Talaria terminal only when it is), and `talaria help [<topic> | all]` prints it. The helper is now on by default: a bundled Talaria adds it to each local profile's Hermes and to Claude Code once (`helper.json`), never again after the user removes it.
- Privacy permissions in Talaria terminals (requested 2026-12-04, ADR 0011 amendment): a bundled Talaria runs its terminal host from its own copy, launched by macOS, so programs keep Talaria's grants after a quit or update; several hosts run at once and an old one goes when its last terminal ends.
- ESP Buddy faces as icons (requested 2026-12-05, ADR 0017 amendment): a session or terminal with a character shows its face in place of the usual icon, in the sidebar, headers and the phone's lists; made safely from the saved pictures, the usual icon on any failure.
- Interactive artifacts (requested 2026-12-05, ADR 0016 amendment): a page saves the user's ticks and edits to its data through `window.talaria.update`; agents change data with `artifact_patch_data` and see `user_changes`, and a whole replacement cannot undo unread user changes; pages may declare actions that start a background session after the user allows the artifact (capped, logged); ⋯ → Activity lists every data change and run; every Hermes session and scheduled task gets a short note on artifacts and an `artifact_guide` tool.
- Project icons from about 2,700 (all of Lucide and Font Awesome Free's brand logos), searched in a popover from the project's icon, with Hermes Desktop's closest written to Hermes; the project ⋯ menu and the popover close on a click away (requested 2026-12-05).
- Talaria on the phone, first version (requested 2026-12-04, ADR 0019): an iPhone app (and one iPad screen) paired by QR code over Tailscale built into both ends: needs-you first, projects, sessions, live terminals that reshape to the phone (tap to type), artifacts, new work, scheduled tasks, photos and files, Face ID; "Available on the go" and removing a phone on Settings → Phone. Also fixes a page script in an artifact making WebKit connect to a link's host.
- The window opens at the size and place it was left (requested 2026-12-04).
- A change log people can read, shown as What's new (gear menu, About box) and used as release notes; the Projects heading goes back to all projects (requested 2026-12-04).
- Artifacts no longer stay blank when a model picker was left open or nothing else redraws the window (reported 2026-12-04).
- A scheduled run shows once, named by its task and start time while it runs (requested 2026-12-04).
- Models are opt-in (requested 2026-12-04): nothing is offered until ticked in Settings → Models; scheduled tasks accept names like `model[1m]`.
- Performance review (requested 2026-12-04): long conversations draw only what is near the visible part, working marks no longer redraw the window 60 times a second, terminal output is drawn at most 40 times a second, old idle conversations are released.
- **Getting a team's developers started** (requested 2026-12-04): Settings → Models, the Claude subscription set up
  from Get started, a tour, `talaria mcp`, and an install script (ADR 0018).
- The chevron on a project's row folds its card (open by default, remembered per profile; a dot says when something inside calls); the row itself opens the project (requested 2026-12-04).
- Open terminals and Claude Code sessions always show on their project's card, idle or finished ones too; one of Talaria's own outside every project shows on Home (requested 2026-12-04).
- Project ⋯ menu: the editor is one program the user sets (Settings → Editor…), called with the project's folder; replaces the built-in Cursor / Zed list (requested 2026-12-04).
- Artifacts stay with their project (requested 2026-12-04, ADR 0016 amendment): every artifact shows on its one project's card until dismissed (home-folder items on Home), all are listed inside the project, and the sidebar has an Artifacts focus. Fixes clicks on card artifacts doing nothing.
- Home, sort order and Projects first (requested 2026-12-04, ADR 0010 amendment): Home is always listed as a scratch area for sessions with no folder; the overview sorts A–Z or by recent activity; Projects is the first and default focus.
- Agents are told how to make artifacts: one guide in the plugin (`hermes artifacts guide`, its short form in the tool descriptions), `hermes artifacts cat`, and a Claude Code skill Talaria installs from Settings → Artifacts; Talaria installs the plugin in one click and updates an older copy in each profile itself, through Hermes (requested 2026-12-03).
- Hide a folder group from Projects (requested 2026-12-03, ADR 0010 amendment): a group Hermes makes by itself has no record to remove, so its ⋯ menu offers "Hide from Projects" with Undo; the overview's last line lists hidden folders and shows one again.
- Artifacts (ADR 0016): sessions on any model, Claude Code and scripts make Markdown, PDF and HTML artifacts through the `talaria-artifacts` Hermes plugin; they open in a locked-down web view, pin to the sidebar and project cards, and scheduled tasks refresh a dashboard's data (requested 2026-12-03).
- A running tool shows how long it has been running at the right of its row, counting up each second, so a long wait does not look like a freeze; a tool the gateway gives no duration for keeps the time Talaria measured (requested 2026-12-03).
- A notification banner when a session (or terminal) finishes while Talaria is behind; it names the session, never the reply, and a click opens it (requested 2026-12-03).
- A user message's bubble is as tall as its text: Branch and Rewind are icon buttons beside it on hover instead of a hidden line inside it (requested 2026-12-03).
- A session or terminal that finished while the user looked elsewhere calls for them until looked at: green "Finished · new reply" in the sidebar, counted on the Dock badge and listed in the menu bar (requested 2026-12-03).
- A user message that wraps over several lines takes its full height; the reply no longer draws over it (reported 2026-12-03; `TALARIA_DEMO=code` shows one).
- Returning to a session mid-turn no longer rebuilds it from raw stored rows (tool output as JSON, live thinking frozen, rows doubled at the turn's end); stored tool rows use Hermes's display projection (reported 2026-12-03).
- End a terminal from its sidebar row's ⋯ menu; an ended terminal's pane (or dock) closes (requested 2026-12-03, ADR 0012 amendment).

- Background runs keep their warnings, and offer to rebuild an out-of-date program (requested 2026-12-03, ADR 0015 amendment).

- Usage and cost (2026-12-03, ADR 0014 amendment): a Usage screen (7/30/90 days: cost, tokens, sessions, model calls, a bar per day, models, Hermes's own work, tools) and tokens, cost and context in the session header.
- Terminal flows onto the dashboard API (chosen 2026-12-03, ADR 0014 amendment): device-code provider sign-ins inside Talaria on any profile; a custom endpoint form (check, pick a model, make default, remove); MCP servers added from Hermes's catalog; full-text session search with snippets. Project tools can run an action in the background (`"background": true`), its state under the project.
- Project tools in the project menu (requested 2026-12-03, ADR 0015): dev-environment runners configured in the user's own `project-tools.json`, found by a marker, called by a pinned program, each action in a titled terminal; the project menu regrouped in sections with icons and colours behind Appearance….
- Hermes's dashboard REST API (ADR 0014, requested 2026-12-03): `talaria_gateway::rest` with a ticket process per connection (local or over ssh), profile-scoped requests and a route check against the saved route list and a running Hermes. Scheduled tasks moved onto it entirely: whole prompts, model and folder at creation, edits, Run now and Stop, for remote profiles too; the `hermes cron` command-line path (ADR 0013) is gone. `scripts/fake_ssh.py` now strips ssh's quotes and passes stdin through.
- Session ⋯ menu (requested 2026-12-03): sidebar sessions open a sectioned menu under the row (Dismiss from card / Keep on card; Pin, Archive; Delete…, asking twice) instead of hover buttons; built on a shared `root/row_menu.rs` panel so more actions are one item or section away. `TALARIA_DEMO_MENU=session` shows it.
- Scheduled tasks screen redone (requested 2026-12-03, ADR 0013): a plain list with + at the top right; a panel slides in to add or change a task, with a multi-line prompt, a catalog of presets, the model it runs on and its folder; Run now and Edit on each row. Model, folder, edits and Run now use `hermes cron edit|run` (this Mac's profiles).
- Bug fixed (reported 2026-12-03): the Inbox, Skills, MCP servers and the other management screens did not scroll, so anything below the first view could not be reached (the screen grew to its content instead of scrolling: it lacked `min_h_0`, and its column was measured at the unclamped width). `TALARIA_DEMO_END=1` shows a screen scrolled to its end.
- Transcript text can be selected and copied (requested 2026-12-03; a UI principle): drag across any reply, reasoning, message, notice or tool output, through as many pieces as wanted; double-click takes a word; ⌘C copies (list markers kept), ⌘A selects the whole transcript; a plain click clears. Returning to a session goes back to where it was scrolled, unless it was followed at the end.
- Drag and drop (requested 2026-12-03, ADR 0011 "Drops"): files from Finder onto a terminal pane type their escaped paths into the program, as Terminal.app does (Option single-quotes them), through the bracketed paste, so Claude Code receives them; the pane takes the keyboard; names with control characters are left out with a count. Onto the message box: images attach, other files are named in the message.
- Project cards keep sessions until dismissed (requested 2026-12-03, ADR 0010 amendment): a card lists every session the user has not dismissed (no longer only the three newest); Dismiss with Undo, Keep on card inside the project, Dismiss all from card; new activity brings a session back; Recents is unchanged. New sessions from ⌘N, +, the palette and Quick Entry start in the project you are in, so they no longer land in Home.
- Beta channel (ADR 0008 amendment, requested 2026-12-13): Settings → General → Updates; `-beta.N` versions publish as pre-releases to their own feed.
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
