# 0022: Sign-in helpers

2026-12-10. Accepted (built).

## Context

Agents in Talaria terminals (Claude Code, for example) run their shell commands without a controlling terminal,
with the environment they started with. A credential helper that needs a person (a password typed at `/dev/tty`,
a biometric approval, a browser sign-in) fails there, and the usual way out is to quit the agent, sign in from a
terminal and resume. Environment variables cannot be pushed into a running process, so the fix has to be a sign-in
that runs in a real terminal and leaves its result where running processes already read it (a file cache, an
app's own approval, a token cache). Talaria owns the terminals and knows which pane an agent runs in
(`TALARIA_PANE`), so it can offer that terminal in one click and say who asked.

## Decision

- **User-configured, nothing built in.** Helpers live in the user's `signin-helpers.json` beside the state file:
  `{"helpers": [{"id", "label", "program", "argv"}]}` (`talaria_core::signin_helpers`). Ids are plain; the program
  is an absolute or `~/` path that must be executable; no label or argument may hold a control character (a
  newline would end a typed line early, as in ADR 0015). A faulty helper is left out and named with its kind of
  fault; the file's text is never logged or echoed (a parse error gives line and column only). The repository holds
  no vendor's helper, in code, demo data or tests.
- **An agent can ask; only the user acts.** `talaria mcp` gains `talaria_signin_helpers` (ids and labels, plus the
  file's faults) and `talaria_request_signin` (an id and a one-line reason; never a program or arguments). Scripts
  ask with `talaria attention signin <id> [reason]`, e.g. from a credential helper's failure path. Both are the
  control socket's `request_signin`, validated (plain id, reason one line of at most 200 characters, a plain pane
  id); an unknown id is refused. Requests for the same helper join one open request (parallel commands fail
  together). Nothing runs until the user clicks Run on the request (sidebar, under Sign-in needed) or picks the
  helper in the command palette.
- **The run is Talaria's runner in a titled terminal.** Run types `'<talaria>' signin-run '<id>' && exit` into a
  Talaria terminal in the home folder (an open one with the same label is shown instead). The runner reads the
  helper from the file (never from the line or the request), runs it on the terminal with inherited input and
  output, reports only its exit status (`signin_done`) and exits with it, so the shell closes the terminal on
  success and keeps it open with the output on failure. No shell syntax beyond `&&`, so it works in any common
  shell, and the terminal wire is unchanged (old hosts work).
- **The agent learns the outcome, nothing else.** A waiting request (`wait: true`) is answered when a run ends
  (`{ok, exit}`), when the user dismisses it, or after `SIGNIN_WAIT` (three minutes, inside MCP clients' tool
  timeouts) with "ask again to keep waiting"; asking again joins the open request. The MCP server answers one call
  at a time, so the wait is bounded.
- **Where it shows.** The sidebar leads with Sign-in needed: the helper's label, the asking terminal's name, the
  agent's reason (in Talaria only), a failed run's exit status, Run / Dismiss. The Dock badge and menu bar count
  open requests ("Sign in: <label>"), and a notification names the helper and the asking terminal while the window
  is behind. The agent's reason never goes to a notification, the menu bar, the status socket or the log.
- **Not built: injecting secrets.** Talaria will not start panes with secrets in their environment (as secret-injecting
  launchers do): every child inherits them, any agent can print them, they go stale, and Talaria would be handling secrets,
  which its privacy rules forbid. Nor will it act as a credential tool's long-lived parent: authorizations keyed to
  a terminal do not reach an agent's terminal-less commands.

## Amendment 2026-12-10: Settings → Sign-in helpers

The file stays the source of truth, and Settings → Sign-in helpers edits it: the helpers with Run, Edit and
Remove, the file's faults, and a form (label, program with a file picker, arguments split at spaces with
quoting). A save is checked exactly as the file is read, keeps every other helper (faulty ones too) and any field
the screen does not show, gives a new helper an id from its label (an edited one keeps its id, which agents use),
writes `~/…` for a program under home, and replaces the file whole, owner-only. A file that is not valid JSON is
not overwritten: the screen says to fix or remove it.

## Consequences

- An agent stuck on an expired credential can wait for the user instead of being restarted, and the user sees
  which session needs what.
- Requests are not saved: they belong to the running app.
- A local process of the same user can report a helper run as finished; the worst outcome is an agent retrying
  early.
