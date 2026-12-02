# 0007: Inbox from scheduled runs, management defaults, and the control protocol

Status: accepted (M2). Choices the TRD leaves open for the M2 management screens and `talaria send`.

## Inbox

The TRD names `inbox.*` methods; Hermes v0.23.5 has none. Probed in a throwaway home: a scheduled task's
agent run is an ordinary session with `source: "cron"`, titled `<job name> · <date>`. It is in the `live`
list while it runs and only in the `stored` scope afterwards; `cron.changed` and `sessions.changed` arrive as it
starts and ends. Talaria already lists both scopes, so the Inbox is those rows, newest first, with a per-profile
"last looked" time (the first listing counts as seen, so a first launch is not a wall of "new"). Script-only
(`no_agent`) jobs never create a session, so they cannot appear. If a later Hermes adds `inbox.*`, the screen
switches to it.

The session list now refreshes (debounced 300 ms) on `sessions.changed`, not only on connect and after the
user's own actions, so sessions started elsewhere and scheduled runs appear by themselves.

## Management defaults

- New scheduled tasks are created with `deliver: "local"`: results stay in Talaria. Delivery to chat apps needs a
  platform origin that a desktop client does not have; it stays a Hermes setting.
- Toolset switches call `tools.configure` without a session: the change is saved to the profile and applies to
  conversations started after it. Rebuilding every open session's agent was not chosen, since it would change
  tools under a running turn.
- Removing a scheduled task or an MCP server takes a second click within four seconds (the standing rule for
  destructive actions). Servers that a plugin provides cannot be removed here.

## Control protocol (`talaria open | send | sessions`)

- A second socket, `control.sock`, separate from the read-only status socket because it can submit prompts.
  Owner-only (0600, folder 0700, peer uid checked), one JSON request line and one JSON reply line per connection.
  Requests are parsed into a closed set and validated (non-empty prompt of at most 64 KiB, plain session ids,
  not both `--session` and `--new`) before the app sees them.
- `send` without a flag goes to the session on screen, or a new session when none is open. `--session` must name
  a session some profile lists; an unknown id is refused rather than guessed at.
- The reply waits until the app has acted: the session is open (or created) and the message is in Talaria's
  keeping (saved and resent until Hermes confirms, ADR 0003). It does not wait for the turn. If the session cannot
  be opened, nothing is sent, the text is kept as that session's draft, and the command exits 1.
- `send --new` moves the window to the new session, as Quick Entry does, so the reply is visible there. A send to an
  existing session does not change what the window shows.
