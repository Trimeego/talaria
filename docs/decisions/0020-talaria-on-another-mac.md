# 0020: Talaria on another Mac

2026-12-06. Accepted.

## Context

An SSH remote (ADR 0009) brings that machine's Hermes sessions into the sidebar, but not its terminals: Talaria's
terminals live in a host process on the Mac that opened them (ADR 0011), and a remote profile's project cards showed
none. The user wants to start and use the terminals of a Mac they reach over SSH, from Talaria on another Mac, when
Talaria runs on both.

## Decision

- **Reuse the phone's model (ADR 0019): the other Mac's running Talaria is asked, never its terminal host.** Hosts
  are per build with several sockets and a break-only `wire::VERSION`; the app's relay hides that, and the phone
  protocol is additive, so two Macs on different Talaria versions still meet.
- **Carry it over the SSH connection the remote already has.** Every running Talaria serves `peer.sock` beside its
  other sockets (owner-only, peer uid checked). The controlling Mac asks the remote login shell for `$HOME` once, then
  forwards a local socket (`$TMPDIR/talaria-ssh/pr-<hash of alias>`) to
  `$HOME/Library/Application Support/Talaria/peer.sock` on the existing control connection (`-O forward -L`). Checked
  with real OpenSSH 10.3: the space in the path is fine, and the forwarded connection arrives with the user's own uid. A
  home holding `:` is refused (the `-L` spec cannot carry it). A stale forward from an earlier run of the app (the
  control connection outlives it) is cancelled before forwarding again.
- **No pairing and no switch.** Logging in over SSH as the user already allows anything Talaria could do; the socket
  admits only that uid, and only through a forward. Settings → Phone does not list these connections.
- **Terminals only.** On `peer.sock` a request must pass `Ask::for_peer`: the lists, open a terminal, peek, attach, and
  `End` (new, never accepted from a phone). Sessions keep coming from that Mac's Hermes over the existing remote, so
  answers stay single and generation-fenced as before. Request ids carry a random prefix per connection, since the
  other Talaria does each id once for every Mac alike. Turning phones off there does not cut another Mac.
- **Remote ids carry their machine.** A remote terminal is block `talaria:<group>@<alias>` with panes `<pane>@<alias>`
  (a host id never holds `@`). `TerminalView` sends such a pane to the forward (`client::attach_peer`) and never to this
  Mac's hosts; closing and opening go to the remote's Talaria; splits are refused with a note (made on the Mac a
  terminal runs on).
- **Placement:** the other Mac sends each terminal's folder (an additive `cwd`; phones get it too: a folder, never a
  command), and this Mac assigns it to a project of any of that machine's profiles with the projects it reads from
  Hermes itself (`terminals::assign`), falling back to the project the other Mac named, in the profile it named. A
  terminal belongs to the Mac, not a profile, and the other Mac's own project list can lag Hermes's.
- **Out of reach:** while the forward or the other Talaria is gone, the last list stays and the link retries with
  backoff (5 s doubling to 2 min), and the remote profile's sidebar says its terminals may be out of date; a request
  meanwhile is answered at once with a plain message. An attached pane that loses its connection says so and
  connects again on a click. A remote without Talaria shows no note: it simply has no terminals. Removing the remote
  forgets it.

## Consequences

- A remote's terminals appear only when Talaria is open on that Mac; nothing is started there.
- Only macOS remotes running Talaria take part; a Linux remote keeps sessions only.
- Each attached pane is one more channel on the SSH control connection.
- Files dropped on a remote pane paste this Mac's paths, which mean nothing there.
- `scripts/fake_ssh.py` forwards Unix sockets too, so tests can stand in for the remote.

## Not yet

Split panes and their layout from the other Mac, Rex terminals there, attention (Needs you, the Dock badge) for remote
terminals, and Talaria terminals on a remote reached without Hermes. In `docs/backlog.md`.
