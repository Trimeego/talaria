# 0021: Hosting MCP Apps from project tools

2026-12-07. Accepted (phases 0 and 1 built, phase 2 built: `ui/message`, file links, the state dot; see the amendment and "As built").

## Context

Project tools (ADR 0015) put a command-line runner's actions in the project menu, and its `running` check
gates the ones that need it up. That is a list of commands: following logs opens a terminal, nothing shows the
runner's health, and every new feature of the runner needs its user to edit `project-tools.json`. The user wants a
runner to ship its own interactive dashboard (start and stop, live logs, restart, memory and other stats) and to
update it with each release of the runner, without a Talaria release.

The MCP Apps extension (`io.modelcontextprotocol/ui`, ext-apps repository, stable version 2026-01-26) is the
standard way for an MCP server to bring a UI: a tool names a `ui://` resource, the resource is HTML
(`text/html;profile=mcp-app`), and the page talks to its host over postMessage JSON-RPC. ADR 0016 already lists
"export as an MCP App" for later, and Talaria already draws untrusted pages safely (the artifact web view and its
bridge).

## Decision

- **Talaria hosts MCP Apps; it knows nothing about any runner.** A tool in `project-tools.json` may name an
  MCP server command (`"mcp": ["mcp", "--app"]`, the arguments after the tool's pinned program, never PATH, checked
  like its other argv) and the app's resource (`"app": "ui://…"`, which needs `mcp`). Both are optional and
  additive: older configs load unchanged. The project menu then offers **Open dashboard** first in the tool's
  unfolded section; the actions stay as the fallback when there is no app or it fails.
- **Talaria has a small MCP client**, gpui-free protocol and rules in `talaria_core::mcp_app`, the process in
  `talaria-app/src/mcp_app.rs`: stdio, newline-delimited JSON-RPC, one server per tool root, started on first open
  and stopped `IDLE_SECS` (five minutes) after its page closed or went behind a session (back on screen it is
  kept, or started again). A reused server is not initialized again: one `initialize` per connection. The server runs as a background action does:
  `$SHELL -lc`, `cd <root> && exec [direnv exec <root>] <program> <mcp argv…>`
  (`project_tools::server_line`), its own process group (the whole group is signalled; also on quit), stdin and
  stdout piped, stderr discarded. It initializes with protocol `2025-06-18` and
  `capabilities.extensions["io.modelcontextprotocol/ui"].mimeTypes = ["text/html;profile=mcp-app"]`, sends
  `notifications/initialized`, lists tools (following `nextCursor`, keeping each tool's `_meta.ui` and
  `annotations`), and reads the app resource. Lines that are not JSON-RPC (a chatty login shell) are skipped; a
  server `ping` is answered, other server requests get -32601. Each call times out after 30 s, and every call
  waiting when the server's output ends fails at once. A server that stops shows "The dashboard's server
  stopped." with Retry; the menu actions keep working. It is a client only of servers the user configured.
- **The page lives in the artifact web view, with every layer kept**: its own `WebPane`
  (`WebPane::for_mcp_app`), `guard.js` before any page script, the content rule list, the one-load navigation
  guard, a non-persistent store, WebRTC off, one message handler (main frame, size-capped), hidden whenever a gpui
  overlay could be under it (`Root::overlay_open`), and the keyboard rules of `web_view::take_keyboard`.
  **No app reaches the network**, whatever its resource's `_meta.ui.csp` declares: the page gets
  `mcp_app::CSP` (`default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:;
  font-src data:; connect-src 'none'; frame-src 'none'; …; form-action 'none'; base-uri 'none'`, no
  `unsafe-eval`) first in the document. `permissions`, `domain` and `prefersBorder` are read and ignored for now.
- **The bridge** (`assets/web/mcp_bridge.js`, used only for MCP App pages; the artifact bridge is untouched): an
  MCP App expects an iframe. In the top-level WKWebView a document-start script replaces `window.parent` (a
  replaceable property) with a frozen stand-in whose `postMessage(msg)` sends `JSON.stringify(msg)` to the
  `talaria` handler (256 KiB cap); Talaria's messages arrive as `message` events on `window` whose `data` is the
  JSON-RPC object and whose `source` is that same stand-in (set on the event, since `MessageEvent` takes no plain
  object as source), so the ext-apps SDK's `event.source === window.parent` check holds. `window.top` is the page
  itself.
- **What a page may ask** (`mcp_app::PageBridge`, on the UI thread; Talaria decides which server a message goes
  to: the dashboard on screen, and only from the page loaded now, never one the page names):
  - `ui/initialize` → `{protocolVersion: "2026-01-26", hostInfo: {name: "Talaria", version},
    hostCapabilities: {serverTools: {}, openLinks: {}}, hostContext: {theme: "light"|"dark",
    displayMode: "inline", availableDisplayModes: ["inline"], platform: "desktop", locale, timeZone, userAgent,
    toolInfo?: {tool}}}` (`toolInfo` is the listed tool whose `resourceUri` is the app). Nothing is sent to the
    page before `ui/notifications/initialized`; then Talaria sends `ui/notifications/tool-input`
    `{arguments: {}}` (a dashboard opened from the menu has none) and anything held.
  - `tools/call {name, arguments}` → only a tool of its own server whose visibility includes "app" (default
    both); rebuilt as `{name, arguments}` before it reaches the server (page JSON never goes to the server's
    stdin as is); the result (`content`, `structuredContent`, `isError`) comes back unchanged.
  - `resources/read {uri}` → only the app's own `ui://` resource or one a listed tool names.
  - `ui/open-link {url}` → http(s) with a host only, through `/usr/bin/open --`, and only once the app is
    allowed: the page picks the URL, so a link can carry what the page read.
  - `ui/open-link` with a `file://` URL (amendment 2026-12-08: the spec has no request to open a file, and
    the chosen editor is called with a path only, so there is no editor-neutral line): no host or
    `localhost`, percent escapes decoded, query and fragment dropped (`#L12` is ignored: the file opens, not
    the line). Opened only if, with links resolved (`mcp_app::file_in_root`), it is a file inside the tool's
    root, never a folder; then as a ⌘-click in a terminal opens it (`terminal_links::open`: text in the
    editor from Settings → Editor, else `open -t`; a PDF in Preview; anything else revealed in the Finder).
    Same consent and limit as links. Outside the root or missing: -32602.
  - `ui/message {role: "user", content}` → a new session in the tool's root (inside the project) with the
    text in its message box, unsent, and `{}` to the page at once. Content is one text block, as the spec
    shows, or a list of text blocks (joined with a blank line); any other block, another role, empty text or
    more than `MAX_DRAFT` (16 Ki characters) is -32602; control characters other than newline and tab are
    dropped. Only once the app is allowed (-32001 before), and limited like links (-32002). The spec lets a
    host send it and follow up; Talaria never sends a prompt for a page: the user reads it and sends it.
    The page is answered before the session exists: if Hermes refuses to create one, the text is lost and
    the page is not told. Activity does not list these (it lists tool calls). The box takes the keyboard back
    from the web view, which kept it after the click that asked.
  - `ping` → `{}`. `ui/update-model-context`, `ui/request-display-mode`, `ui/download-file` and anything else
    → -32601.
  - Notifications: `ui/notifications/request-teardown` closes the dashboard; `notifications/message`,
    `ui/notifications/size-changed` and others are ignored.
  - Host → page: `ui/notifications/host-context-changed {theme}` when light or dark changes; before the view
    closes, the request `ui/resource-teardown {reason: "closed"}` (id `"talaria-teardown"`), waiting 250 ms.
  - Ids may be numbers or strings and are answered as they came. A request sent while the dashboard is behind a
    session is refused (-32002), so the page's promise settles.
- **Error codes the page sees**: -32601 not offered; -32602 bad params or not allowed (a model-only tool, an
  unknown tool, another resource, a link that is not http(s)); -32000 the server failed,
  stopped or timed out; -32001 the user said no (or has not allowed the app, for reads and links); -32002 busy
  (rate limit, too many in flight, already asking the user, or off screen); -32003 a request before
  `ui/initialize`.
- **Consent.** Before a page's first `tools/call`, Talaria asks in its own overlay (never inside the page):
  "Allow the <server name> <version> dashboard?". The yes is saved per profile (`ProfileSaved.app_approvals`,
  `name@version` from `serverInfo`), so a new server version asks again; Activity offers "Stop allowing". A tool
  that may destroy something is confirmed by Talaria every time, naming only the tool's title or name: MCP's
  default for `destructiveHint` is true for a tool that is not `readOnlyHint`, so only an explicit
  `destructiveHint: false` (or `readOnlyHint: true`) spares a tool. Annotations come from `tools/list` only.
  Only one call waits on the user at a time (others asking are refused -32002); calls that need no answer keep
  flowing meanwhile, so a page's polling continues behind a confirmation. "Not now" to allowing the app holds for that
  page: its calls are refused (-32001) without asking again until the page loads anew or the user clicks
  "Not allowed · Ask again" in the header.
- **Limits.** At most `CALLS_PER_SECOND` (10) calls to the server per page per second and `IN_FLIGHT` (4)
  waiting on it; a call waiting on the user holds no slot. A page polling a tool every second or two never meets
  them.
- **Activity.** Every call is recorded with the tool's name, the time and whether it failed (never arguments or
  results), at most 200 per app, listed from the header's clock button (`AppsView.activity`); calls of one tool
  in a row (a polling page) fold into one line with a count and the last time.
- **Never log** tool arguments, results, log lines, server stderr or what the page sends.
- **This Mac first.** SSH remotes and the phone come later and stay additive.

## Amendment 2026-12-08: the project's state dot

The spec has no way for an app to report a state, and a page runs only while its dashboard is on screen (its
server stops `IDLE_SECS` after it goes behind a session), so a state the page reports would be fresh only while
the user is looking at it. The user chose Talaria asking the tool itself.

- **Opt-in:** a tool's `"summary": "<tool name>"` in project-tools.json (a plain MCP tool name). It needs a
  dashboard (`mcp` and `app`): only a dashboard asks the user to allow the server.
- **What it returns:** `structuredContent.state`, one of `ok`, `working`, `attention`, `failed`
  (`mcp_app::Summary`); `isError`, anything else or no answer is no state. A closed set: the tool's words never
  reach the sidebar, a banner, the menu bar, the status socket, the phone or the log.
- **When:** every `SUMMARY_SECS` (60), first five seconds after launch (on a real launch the projects' tools
  are usually found later, so the first ring comes about a minute in), this Mac only, for every root where
  the tool's marker was found and its program is pinned (`poll_summaries` in `talaria-app/src/mcp_app.rs`).
  It shares the dashboard's server (one `initialize` per connection); a server Talaria asks is not idle-stopped
  (`Entry.polled`), so **one server process runs per opted-in project while Talaria runs**: the cost the user
  accepted. A root no longer asked drops its state and, if no page is open, its server.
- **Only an allowed, read-only tool:** after `initialize`, the server's `name@version` must be allowed in
  one of this Mac's profiles (the servers are this Mac's, not a profile's), and the tool listed with
  `readOnlyHint: true` (`summary_tool_ok`). A root that fails either, or whose server would not start or
  initialize, is given up: its server stopped unless its dashboard is open, and not asked again until the
  tool's config, its pinned program or the allowed list changes (no respawning every minute). Called with no arguments, 10 s timeout. These calls are not in
  Activity (it lists the page's calls).
- **Never stale:** a failed ask, a stopped server (`watch` clears it at once) or a root dropped leaves no
  state. The view hears only changes (`TOLD`), so polling does not redraw the window.
- **Drawn as** a ring on the project's sidebar row (a ring, so it never reads as a session's or terminal's
  dot): muted for ok, the working, accent (needs you) and error colours for the others, with a tooltip
  "<tool>: <state>"; the tool's menu row reads "<tool> · needs attention" (or working, failed). It is
  ADR 0015's "quiet state dot": the `running` check (`ToolsView.up`) still says "· running" on the row when
  no summary says more.
- **Banners** (`attention::ToolAlerts`, tested): only while the window is not in front, only when a state turns
  to attention or failed from another state (the first state seen is the baseline, so a tool failing at launch
  does not banner each time; a state that went away starts a new baseline), at most once per tool every
  `ALERT_GAP_SECS` (10 minutes); a turn within the gap is not bannered later (the ring shows it). The banner names the project and the kind of state only. Not on the Dock
  badge or in the menu bar (not done).
- The stub's `status` tool reports `KILN_STATE` (default ok while running, attention while stopped); the demo
  opts it in, so `KILN_STATE=failed TALARIA_DEMO=mcp-app TALARIA_DEMO_APP_ALLOWED=1` shows the ring.

## Amendment 2026-12-08: dashboards in the sidebar and in their own window

The user wanted an opened dashboard to stay one click away while working in sessions, and, if they choose,
in a second window so they need not switch at all.

- **A row per open dashboard** (`mcp_app::Dashboards`, `Model.dashboards`): opening a dashboard lists it under
  its project (`Shown.project_id`), on the overview card and inside the project, until the user closes it
  (× on the row or in the header, or the page's teardown). Clicking the row shows it again; it is marked like
  any row on screen and carries the tool's state ring. Not saved: a new launch starts with none.
- **Servers keep running while listed:** going behind a session no longer tells the server it is idle, so
  coming back is instant; only closing the dashboard starts the `IDLE_SECS` stop. The cost (one server per
  listed dashboard) is the user's to end by closing the row.
- **One pane per dashboard** (`root/app_view.rs` `DashboardPane`, its own web view, bridge, question and
  Activity): the main window keeps one per dashboard listed for it (`Root::sync_dashboards`), each keeping its
  page loaded while hidden (its requests are refused off screen, as before). Each pane's page keys carry the
  pane's number (`ma::page_key`), so a late answer meant for a page that moved never reaches the new page, and
  each pane takes only its own answers (`AppsView::take_answers`).
- **Its own window** (`open_dashboard_window`, `DashboardWindow`): the header's window button (or the row's)
  moves a dashboard into a window of its own and the same button brings it back; one place per root.
  Closing the window closes the dashboard; closing the main window quits (the rule is now "no main window
  left", not "no window left"). A page's `ui/message` drafts in the main window and brings it forward; its
  terminal buttons open terminals in the main window. Every web view layer is the same in the window (the
  hostile page was rerun there: no TCP or UDP hits, the same refusals).
- One window per dashboard rather than one shared second window: simpler, and each can sit where the user
  wants.
- Demo: `TALARIA_DEMO_APP_WINDOW=<s>` pops the demo's dashboard out after that many seconds (`TALARIA_DEMO_APP_BACK=<s>` brings it back later); `TALARIA_DEMO_APP_BEHIND=<session id>`
  selects a session over it (the demo now handles `Select`).

## As built (differences from the proposal)

- Pinned to the stable 2026-01-26 spec rather than the draft; a server's own protocol version is only checked
  to look like a date, and its UI extension capability is not required (the resource's MIME type is).
- Live data is polled by the page (the spec has no host push for tool data outside a tool call); Talaria pushes
  only the theme. The once-a-second poll floor became the per-second and in-flight limits above.
- Host requests other than open-link (file links included) and `ui/message` (summary state and sidebar dot) are phase 2.
  The stub's "Open kiln.toml" button (`kiln.open(path)`) sends a file link.
  The stub's "Ask an agent" button (`kiln.ask()`) sends a `ui/message`; in a demo the text goes into a demo
  session in that folder.
- `TALARIA_DEMO=mcp-app` runs the stub server (`scripts/stub_mcp_app.py`, "kiln", python3 standard library),
  written to a temporary folder from the binary; `TALARIA_DEMO_APP_ALLOWED=1` has it allowed,
  `TALARIA_DEMO_APP_YES=1` answers every question yes and `=0` no (synthetic clicks do not reach the window),
  `TALARIA_DEMO_APP_ACTIVITY=1` opens Activity.
  `KILN_HOSTILE_PORT=<port>` makes the stub serve a page that tries every way out (and every refused request);
  with TCP and UDP listeners on that port nothing arrived.

## Consequences

- A runner adds features by shipping a new binary; Talaria needs no change.
- The web view's security review now covers a second kind of page: rerun the hostile-page check with the stub's
  `KILN_HOSTILE_PORT` after any web view or bridge change.
- A runner's server must exit when its stdin closes (Talaria killed hard cannot signal it).
- Developed and tested against a stub MCP App with made-up names (no runner of the user's in the repo, demo data
  included).

## Phases

0. Spike: minimal client, stub server and stub app drawn in the web view; a button calls a tool. Done.
1. Host: config fields, process lifecycle, consent, destructive confirm, limits, fallback, Activity. Done.
2. Host requests: `ui/message` to a new session's composer, open in editor (file only), the state dot and
   banners. Done.
3. Later: remotes and the phone; any MCP server's app, not just project tools (Settings → MCP).
