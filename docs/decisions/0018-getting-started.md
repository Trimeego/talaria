# 0018: Getting developers started: models, Claude subscription, tour, helper

Status: accepted (2026-12-04).

## Context

A developer should go from nothing to a working setup without reading a manual, use their subscription rather
than API keys, see only the models their team uses, and know where to get help.

## Decision

- **Selectable models are Talaria's,** kept per profile. Hermes can only exclude whole providers, and does so
  everywhere. Nothing is offered until the user ticks it (amended 2026-12-04: at first everything was); a session's own
  model never leaves its picker. Hermes's own `/model` list is unchanged. The default for new sessions is Hermes's
  (`POST /api/model/set`); when Hermes asks for a confirmation the user gives it, never Talaria.
- **The Claude subscription uses Hermes's official plugin,** from its catalog at the pinned commit, after the
  billing note is on screen and the user clicks. Talaria installs Claude Code and opens its sign-in in a visible
  terminal, waits for `claude auth status`, then adds the plugin and makes it the default. Its models
  are then offered in the pickers. An API key login does
  not count as a subscription. Talaria reads no credential.
- **Get started is a checklist of what is true,** not a wizard: it shows once when Hermes first answers, can be
  left at any point, and stays in Settings and the Help menu.
- **The tour runs over the real window** with the user's own projects, and can end at any step. It is
  offered each time Talaria opens until the user runs it or declines (`ViewPrefs.toured`).
- **`talaria mcp` helps, it does not act.** It explains (the tour's text), opens screens, lists session titles and
  prepares an issue the user submits. No tool sends a prompt, changes a setting or takes a key. It is added to
  Hermes and Claude Code only when the user turns it on.
- **Installing** is one script that checks the signature and notarization of the latest release, or a download
  link with a fixed name.

## Consequences

The catalog name, provider id and REST routes are Hermes's: `live_setup` checks them against a real gateway.
Hermes on an SSH remote is not set up from here.

## Amendment (2026-12-06): every agent knows Talaria

The user wants any agent working in Talaria to know what it is and how to set up and use every feature.

- **One manual, still `talaria_core::guide`.** The tour keeps its short `tour` topics; the other topics make a
  user manual (what Talaria is, sessions, projects, terminals and panes, shortcuts, providers, scheduled tasks,
  artifacts, remotes, phone, project tools, privacy, and a topic on how an agent should behave inside Talaria).
  Developer flags (`TALARIA_DEMO*` and the like) stay out. No topic gives what Talaria is and the list of topics;
  `all` gives everything. A change to a feature changes its topic.
- **Hermes sessions learn it from the artifacts plugin,** which Talaria already installs and updates in every
  profile: a second system prompt section (`talaria-manual`, apart from the artifacts note so a refusal of one
  cannot drop the other) says what Talaria is and points to the plugin's new `talaria_guide` tool. The plugin
  carries a copy of the manual (`talaria_manual.json`), written and checked by a test in `talaria-core`, so it
  works for scheduled runs and SSH remotes with no Talaria on that machine. A copy from GitHub `main` may be newer
  than the app; it only describes more features.
- **Claude Code learns it from the helper.** `talaria mcp`'s instructions (which Claude Code puts in the system
  prompt) say what Talaria is and send it to `talaria_help`; they say "you are inside a Talaria terminal" only
  when `TALARIA_PANE` or `REX_BLOCK` is in its environment, since a user-scope server also runs in Claude Code
  started elsewhere.
- **`talaria help [<topic> | all]`** prints the same text, for any agent with a shell.

- **The helper is on by default** (decided by the user the same day, replacing "only when the user turns it
  on" above). The first time a bundled Talaria connects to a profile on this Mac, it adds `talaria mcp` to that
  profile's Hermes (`POST /api/mcp/servers`) and, once, to Claude Code (`claude mcp add --scope user`). Each is
  done once and recorded in `helper.json` beside the state file (`onboarding::HelperAdded`; an unreadable file
  counts as done), so a helper the user removes stays removed; Get started still offers Turn on. A development
  build (not run from an app bundle) never adds itself, so it cannot write a `target/` path into the user's
  config. Remotes are left alone. The helper's path is the bundle's executable, which Sparkle updates in place.

Not covered: Hermes profiles without the plugin, and agents other than Claude Code in terminals unless they
run `talaria help` themselves.

