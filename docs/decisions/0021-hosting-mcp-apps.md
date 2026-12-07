# 0021: Hosting MCP Apps from project tools

2026-12-07. Proposed.

## Context

Project tools (ADR 0015) put a command-line runner's actions in the project menu, and its `running` check
gates the ones that need it up. That is a list of commands: following logs opens a terminal, nothing shows the
runner's health, and every new feature of the runner needs its user to edit `project-tools.json`. The user wants a
runner to ship its own interactive dashboard (start and stop, live logs, restart, memory and other stats) and to
update it with each release of the runner, without a Talaria release.

The MCP Apps extension (`io.modelcontextprotocol/ui`, draft, ext-apps repository) is the standard way for an MCP
server to bring a UI: a tool names a `ui://` resource, the resource is HTML (`text/html;profile=mcp-app`), and the
page talks to its host over postMessage JSON-RPC. ADR 0016 already lists "export as an MCP App" for later, and
Talaria already draws untrusted pages safely (the artifact web view and its bridge).

## Decision (proposed)

- **Talaria hosts MCP Apps; it knows nothing about any runner.** A tool in `project-tools.json` may name an
  MCP server command (`"mcp": ["serve-mcp"]`, run by the tool's pinned program, never PATH, like its other
  argv) and the app's resource (`"app": "ui://…"`). The project menu then offers the dashboard first; the actions
  stay as the fallback when there is no app or it fails.
- **Talaria gains a small MCP client** (gpui-free, in `talaria-core` for the protocol and `talaria-app` for the
  process): stdio, one server per tool root, started on first open and stopped when idle; initialize with the UI
  extension, list tools, read the resource, call tools, take notifications. It is a client only of servers the user
  configured.
- **The page lives in the artifact web view, with every layer kept.** CSP from the resource's metadata (fields to
  confirm against the pinned spec in phase 0) but never wider than artifacts allow (no network at all at first), `guard.js` before any page script, the content rule list,
  the one-load navigation guard, a non-persistent store, WebRTC off, and one message handler. The bridge speaks
  the MCP Apps dialect for this page: `tools/call` only for tools of its own server, plus the host requests below.
  Talaria decides which server a message goes to (the one on screen), never the page.
- **Consent.** The user allows an app once per server version (as artifact actions are allowed per page version).
  A tool annotated `destructiveHint` is confirmed by Talaria each time, whatever the page says. Calls are rate
  limited, and every call is recorded (tool name and time, never arguments or results) for an Activity view.
- **Live data is pushed, and throttled.** Progress and notifications reach the page at most a few times a second
  (the drawing-cost rule); a page may poll a tool no faster than once a second.
- **Host requests, each optional and additive:** open a file at a line in the chosen editor (existing files on
  this Mac only, as ⌘-click), start an agent session in the project with text the user selected (only on the
  user's click, shown in the composer, never sent by itself), and a summary state for a sidebar dot (starting,
  ready, degraded, stopped) with notifications naming the project only.
- **Never log** tool arguments, results, log lines or what the page sends.
- **This Mac first.** SSH remotes and the phone come later and stay additive.

## Consequences

- A runner adds features by shipping a new binary; Talaria needs no change.
- The web view's security review now covers a second kind of page; rerun the hostile-page checks with an MCP App.
- The spec is a draft: pin the version in the client, and refuse a server whose UI extension version we do not
  know (the actions still work).
- Developed and tested against a stub MCP App with made-up names (no runner of the user's in the repo, demo data
  included); `TALARIA_DEMO=mcp-app` shows it.

## Phases

0. Spike: minimal client, stub server and stub app drawn in the web view; a button calls a tool.
1. Host: config fields, process lifecycle, consent, destructive confirm, throttled push, fallback, Activity.
2. Host requests: open in editor, ask an agent, summary state and sidebar dot, notifications.
3. Later: remotes and the phone; any MCP server's app, not just project tools (Settings → MCP).
