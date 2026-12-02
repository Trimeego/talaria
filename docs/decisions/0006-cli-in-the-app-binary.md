# 0006: The `talaria` command line is the app binary, not a separate crate

Status: accepted (M2). The TRD's crate table lists `talaria-cli` as its own binary.

## Decision

`talaria status [--json] [--watch]` (and the later `open`, `send`, `sessions`) run from the app's own executable:
`main` checks its arguments before starting gpui, and a recognized subcommand runs and exits without opening a
window. The client code lives in `talaria-status::cli`, gpui-free and tested on its own.

## Why

- One file to sign, notarize and update. The installer menu item (Talaria → Install Command Line Tool…) links `~/.local/bin/talaria`, as the TRD
  says, to the executable inside `Talaria.app`, and that link always matches the running app's version, so the socket protocol on both
  ends is the same build.
- A separate binary would need its own signing and notarization, a second artifact in each release, and a
  version check between the two.
- The CLI stays small: it only talks to the running app over its sockets and never to Hermes.

## Cost

The executable links gpui even when it only prints a status line. Starting it for a subcommand does not
initialize gpui, so it costs disk, not time (`talaria status` answers in milliseconds).
