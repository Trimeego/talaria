# 0019: Talaria on the phone

2026-12-04. Accepted.

## Context

The user wants to see and steer their sessions and terminals from an iPhone (later Android), anywhere, without
putting the Mac on the internet or running a server of ours.

## Decision

- **The phone is another view of the running Talaria,** never a second client of Hermes. The Mac keeps the one
  gateway connection, so answers are given once and fenced by generation as before. A phone asks for what
  `talaria_core::phone::Ask` lists and nothing else: no keys, settings, installs or removals. Looking at a session on
  the phone (`Action::Follow`) never moves the Mac's window.
- **Tailscale is inside both apps,** through its Go library. On the Mac it is a helper, `talaria-link`
  (`phone/link/helper`), that joins the user's tailnet as a device of its own and carries bytes to `phone.sock`
  (owner-only, peer checked). It runs, and `phone.sock` exists, only while "Available on the go" is on, takes only connections from the same
  Tailscale user, and sends Tailscale no logs. On the phone it is a static library (`phone/link/lib`): a thin wrapper of
  our own, because the stock C library cannot turn the logs off. A separate process keeps Go's runtime out of the Mac
  app.
- **Pairing** is a QR code drawn in Settings → Phone: one use, five minutes, never on disk. The phone gets a token,
  which it keeps in its keychain (this device only); the Mac keeps only a hash. Removing a phone cuts its connections.
- **The protocol is JSON lines,** versioned (`phone::VERSION`) and additive, because the two apps update apart. Each
  request carries the phone's own id and is done once however often it is sent: after a lost connection the phone
  sends what was not answered again.
- **Lists never carry a command or question.** They say why a session needs the user; the answer is given inside it.
- **A terminal has one size.** The phone attaches at its own; the host tells every viewer (`OUT_SIZE`), and the Mac
  shows it phone-sized with a note until someone types or clicks there. The phone's keyboard appearing changes nothing.
  Its screen is the same engine as the Mac's (libghostty-vt, `phone/core`). Rex's own terminals can only be opened in Rex.
- **Artifacts** show in a web view with the layers of ADR 0016 (`guard.js` is one file for both). WebKit's public lockdown switch
  turns WebRTC off in the engine as well (measured in the simulator with the script's own removal taken out: the classes
  do not exist and nothing reached a listener; PDFs still show).
- **Awake:** `caffeinate -s` while the switch is on, so the Mac stays up only while plugged in.
- **The lock** covers everything, sheets included: on opening, after three minutes away, and in the app switcher.

## Found while building it

A script's click on a link made WebKit connect to its host before the navigation guard was asked, on the Mac too. No
data was sent, but a host's name can carry some. No link in an artifact takes a click now (`guard.js`). A proxy that
leads nowhere does not stop these connections.

The connection test reached the Mac on the same Wi-Fi without the Tailscale app's VPN, but not from elsewhere. Tailscale's
library expects an iOS app to say which network it is on (`link_network`, from `NWPathMonitor`); the test app did not.
By itself the library takes only a default route through a router, and without one does not reopen its connections when
the network changes. With it, the app
reached the Mac over cellular on a real iPhone.

## Not yet proven on a real iPhone

Sign-in with no Tailscale app installed; a large PDF over cellular; coming back after the phone was locked; the
lock on opening and after three minutes; the keyboard leaving a terminal's size alone; removing the phone on the Mac;
the zoom with Reduce Motion on; dictation and the camera.

## Consequences

- A release build needs Go; `cargo xtask bundle` signs the helper with the app. Without Go an unsigned build works and
  says what is missing. The helper adds 20 MB.
- The Mac must be awake with Talaria open. There are no alerts in the first version.
- Nothing about signing is in the Xcode project: the team is given on the command line.
- Both apps depend on Tailscale accounts. Two people's devices do not see each other's Talaria, even on one tailnet.
