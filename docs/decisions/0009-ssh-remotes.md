# 0009: SSH remotes

Status: accepted (M3). Follows the TRD's "SSH remotes" design; records the choices it leaves open.

- **System ssh, a control connection Talaria owns.** `ControlMaster=auto`, `ControlPersist=600`, and a short
  `ControlPath` per destination in an owner-only folder (a Unix socket path must stay under 104 bytes, so the
  name is a hash of the alias rather than ssh's `%C`). `~/.ssh/config`, the agent and `known_hosts` apply as
  in Terminal. The folder is `$TMPDIR/talaria-ssh`: per user and private on macOS, and a fixed short length,
  where `~/Library/Application Support` has a space (ssh splits an unquoted `-o` value there; found with a real
  ssh, which the stand-in had hidden) and grows with the user name. The path is also quoted, and one too long
  for a socket (ssh binds it with a 17-character suffix first) is refused with a plain message, as is ssh
  rejecting its own options, rather than retried as "unreachable".
- **`BatchMode=yes`.** A Mac app has no terminal for ssh to ask in, and macOS ships no askpass helper, so a
  password, passphrase or new host key would leave ssh waiting forever. Instead those fail at once with a plain
  remedy: accept the host key once with `ssh <alias>` in Terminal; load the key into the agent (`ssh-add`, or
  `UseKeychain`/`AddKeysToAgent` in `~/.ssh/config`). An askpass prompt inside Talaria can come later.
- **The remote command** is `exec "${SHELL:-/bin/sh}" -lc '[HERMES_HOME=…] <hermes> [-p <profile>] gateway attach
  --json --start|--recover --timeout N'`, so a per-user install is on PATH. Alias, hermes path, HERMES_HOME
  and profile are checked against plain character sets before they reach ssh or a shell; nothing is escaped,
  because nothing that would need escaping is let through.
- **Tunnel:** `ssh -O forward -L 127.0.0.1:<free local port>:<host>:<port>` over the control connection, to the
  address attach names. Each reconnect cancels the old forward, recovers with a new ticket and opens a new one.
- **Host header:** verified that the gateway accepts a WebSocket dialed through a forward on a different local
  port (live test with a stand-in ssh), so the dial uses the local address as is.
- **Failures:** ssh's exit 255 is read from its own stderr. Host key not trusted, sign-in failed and unknown host
  are shown and wait for Retry; anything else (timeouts, refused, sleep, a dropped tunnel) is "cannot be reached
  right now" and retries with backoff. Exit 127 with no output is "Hermes was not found", with the install guide.
  ssh's stderr is classified, never shown raw.
- **Testing without a remote:** `scripts/fake_ssh.py` stands in for ssh, running the command locally and doing
  the forward itself, against a real gateway in a throwaway home.
