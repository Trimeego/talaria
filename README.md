# Talaria

A native macOS client for [Hermes Agent](https://github.com/NousResearch/hermes-agent), written in Rust with
[gpui](https://www.gpui.rs).

Talaria is a fast, keyboard-friendly desktop home for your Hermes sessions: on this Mac and on the machines you
reach over SSH. It talks to the Hermes gateway's own protocol, so everything you do in Talaria is the same session
you would see in any other Hermes client.

> **Status: early.** Talaria is under active development. Expect rough edges.

## Install

In a terminal:

```sh
curl -fsSL https://raw.githubusercontent.com/Trimeego/talaria/main/scripts/install.sh | bash
```

Or [download Talaria](https://github.com/Trimeego/talaria/releases/latest/download/Talaria.zip), open the zip and
drag the app to Applications. It needs macOS 13 or later on Apple silicon, is notarized by Apple, and updates itself.

The first time it opens, **Get started** connects Hermes Agent, your Claude subscription or another provider, and
your editor. **Help → Take the Tour** shows you around. Something wrong? **Help → Report an Issue…**

## The name

In Greek myth, *talaria* are the winged sandals of Hermes, the messenger of the gods: what carried him swiftly
wherever he was needed. Talaria does the same for Hermes Agent: it takes the agent to your desktop and to the
machines where your work lives.

## Objectives

- **Native and fast.** A real Mac app, not a web page in a wrapper: instant start, smooth scrolling through long
  transcripts, standard Mac menus, shortcuts and text editing.
- **Never miss a moment that needs you.** Approvals and questions from the agent are impossible to scroll out of
  sight, and show up in the Dock badge, the menu bar and notifications. Notifications never reveal the command or
  question itself.
- **One place for every machine.** Sessions on this Mac and on remote machines over SSH sit side by side, grouped by
  machine, each with its health shown plainly. Talaria uses your own SSH setup and installs nothing remotely.
- **Projects as the working view.** Group Hermes sessions and terminals (for development work and Claude Code)
  under named projects, with one consistent picture of what is working and what is waiting on you.
- **Full Hermes feature coverage.** Profiles, models and reasoning levels, slash commands, attachments, branching and
  rewinding, scheduled tasks and their Inbox, skills, tools and MCP servers.
- **Scriptable.** A `talaria` command line to see what every session is doing, open a session, or send a message, and
  a read-only status socket for other tools.
- **Safe by design.** Gateway tickets stay in memory and are never logged; the app never reads or writes Hermes's
  own files; signed, notarized releases with automatic updates.

## Building from source

Requirements: macOS 13 or later, a recent stable Rust toolchain, Xcode (for gpui's Metal shaders), and Hermes Agent
installed for anything beyond the demo screens.

```sh
cargo build --release
./target/release/talaria                 # the app; attaches to the local Hermes gateway
TALARIA_DEMO=1 ./target/release/talaria  # demo data, no Hermes needed
cargo xtask bundle                       # target/bundle/Talaria.app (ad-hoc signed)
```

Contributor notes, architecture rules and the test setup are in [CLAUDE.md](CLAUDE.md); design decisions are in
[docs/decisions](docs/decisions).

## License

[MIT](LICENSE)
