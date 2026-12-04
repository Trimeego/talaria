# 0016: Artifacts: pages, documents and dashboards sessions make

Status: accepted (2026-12-03).

## Context

The user wants sessions on any model, and Claude Code, to make Markdown, PDF and interactive HTML artifacts
(pages, documents, dashboards); to pin one in Talaria so it is always there; and to have scheduled tasks keep
a dashboard's data current. The TRD says nothing about artifacts. Hermes v0.23.5 has no artifact store, but its
plugins can add model tools, gateway RPC methods and CLI commands, and keep a per-profile SQLite store.

## Decision

- **A Hermes plugin keeps the artifacts, in this repository.** `hermes-plugin/talaria-artifacts` (Python, MIT
  like the rest) adds:
  - model tools `artifact_create`, `artifact_update` (whole content, or edits each matching exactly once,
    with an optional `base_version`), `artifact_set_data`, `artifact_list` and `artifact_read` (toolset
    `talaria_artifacts`), so any model Hermes drives can use them;
  - plugin RPC methods `list {since}`, `get`, `pin`, `rename` and `delete` for Talaria;
  - `hermes artifacts …` (create, update, set-data, list, show, pin, unpin, rm), for Claude Code and scripts.

  It is installed with Hermes's own command, `hermes [--profile p] plugins install
  https://github.com/Trimeego/talaria/tree/main/hermes-plugin/talaria-artifacts` and then `plugins enable
  talaria-artifacts`. Talaria types these into a Talaria terminal for a profile on this Mac. A remote shows
  the command to run there. Talaria never installs anything itself. A running gateway picks up a newly
  enabled plugin, and Talaria's next poll finds it. The URL works once this branch is on `main`.
- **Per profile.** Artifacts live in the profile's plugin store (`plugin_db`), like everything else Hermes
  keeps per profile. Each artifact records:
  - an id `a_<12 hex>`, a title and a kind (`html`, `markdown`, `pdf`);
  - its content versions (the last 50 are kept), and a data document with its own version;
  - the folder and session that made it, and its source: `session`, `task:<job>` (from
    `current_cron_execution`) or `cli`;
  - whether it is pinned, and a store revision. Deleting leaves a tombstone, so `list {since}` reports it.

  Limits: content up to 8 MiB, data up to 2 MiB. A `path` argument is confined to the session's folder and
  passes Hermes's read-safety check.
- **Talaria talks to the plugin over plugin RPC on the existing WebSocket** (`plugin.talaria-artifacts.<m>`,
  `talaria_gateway::artifacts`), not REST: a remote needs nothing more than its existing forward, and a 5 MB
  page came back in about 140 ms. "Method not found" means the plugin is not installed (`Plugin::Missing`),
  and Talaria shows its install offer on Settings → Artifacts. Talaria polls every 30 s with the plugin and
  every 2 minutes without it. It also refreshes on connect, after a finished turn and on `cron.changed`.
- **Dashboards are a page plus data.** A page reads `window.artifactData`, and a refresh arrives as a
  `window` `artifactdata` event without a reload. So a scheduled task updates a dashboard by calling
  `artifact_set_data`. Keep Updated… opens the New scheduled task sheet with a prompt saying so, the
  artifact's folder and a daily schedule, all editable. Talaria adds no scheduler of its own.
- **Viewing.** The artifact takes the main pane, below a header Talaria draws. The header names the title,
  version, when it changed and what made it, so a page cannot pass itself off as Talaria. It has a version
  stepper, Pin, and a ⋯ menu (Open in Browser, Keep Updated…, Rename…, Delete with a second click).
  - **Markdown** is drawn natively, with the transcript's renderer.
  - **HTML and PDF** use a WKWebView laid over the pane. It is hidden while a gpui overlay is open, because
    the native view would cover it.
- **The page is untrusted.** Even the user's own agent may have been steered by what it read. The defences
  are layered:
  - a Content-Security-Policy meta tag inserted after the doctype, with no network, frames, forms, workers or
    base changes;
  - a WKContentRuleList blocking every URL with a scheme;
  - a navigation delegate allowing only the one load Talaria starts;
  - a non-persistent data store, no UI delegate (so `window.open` does nothing) and no script message
    handlers.
  - **WebRTC switched off.** CSP and the rule list do not cover it: a first hostile page's STUN and TURN
    packets reached a local UDP listener, and a TURN username can carry data. WebKit's own
    `_setPeerConnectionEnabled:` preference turns it off, used only when this WebKit answers to it. A
    document-start script in every frame also removes the RTC constructors, `navigator.mediaDevices` and
    `geolocation`. Each layer is enough alone; both are on.

  Libraries come bundled: `<script src="talaria:chart.js">` is replaced with vendored Chart.js 4.6.2 (MIT).
  Checked with a hostile page against local TCP and UDP listeners (`TALARIA_DEMO_ARTIFACT=hostile:<port>`),
  with the listeners answering before and after the run. Nothing reached either: fetch, XHR, WebSocket,
  beacon, images, CSS, iframes, forms, links, `location`, meta refresh, and WebRTC from the page or from an
  iframe it made. The page stayed at `about:blank`. Navigations to other schemes (`mailto:`, custom
  schemes) meet the same guard, which cancels every navigation after Talaria's own load.
- **Open in Browser leaves the sandbox, with a warning** (the user's call). The menu item says the page can
  reach the network. Talaria writes a standalone copy (data and libraries inlined, no policy) to a 0600 file
  under `$TMPDIR/talaria-artifacts` and opens it with the default app.
- **Pins show in two places** (the user's call): a global Pinned section in the sidebar, and the card of the
  project whose folders hold the artifact's folder. Talaria saves the pinned list per profile
  (`ProfileSaved.pinned_artifacts`). It also keeps a 0600 copy of each pinned artifact under
  `Application Support/Talaria/artifacts/<profile>/`, so a pin opens while its Hermes is away; the pane
  then says it is showing the saved copy.
- **Transcript cards come from the tool rows.** A successful `artifact_create`, `artifact_update` or
  `artifact_set_data` row carries an Open card. The plugin posts no cards of its own, so no
  `conversation.cards` consent is needed.
- **Privacy.** Titles, content and data are never logged, and never sent to notifications, the menu bar or the
  status socket.

## Later

- A bridge giving a page controlled, consented access to Talaria and Hermes data, in the MCP Apps dialect.
- Exporting an artifact as an MCP App.

## Consequences

- A profile's artifacts need the plugin installed in that profile's Hermes. Without it, Settings →
  Artifacts offers the install, and nothing else changes.
- The plugin's RPC methods and tools are a contract between two parts of this repository. Change them
  together, and keep `live_artifacts` passing: it covers a session, the CLI, enabling while the gateway runs,
  and a scheduled run refreshing data.
