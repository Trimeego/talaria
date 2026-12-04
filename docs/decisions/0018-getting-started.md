# 0018: Getting developers started: models, Claude subscription, tour, helper

Status: accepted (2026-12-04).

## Context

A developer should go from nothing to a working setup without reading a manual, use their subscription rather
than API keys, see only the models their team uses, and know where to get help.

## Decision

- **Selectable models are Talaria's,** kept per profile. Hermes can only exclude whole providers, and does so
  everywhere. A provider the user has not touched offers everything, so a new one shows up; a session's own model
  never leaves its picker. Hermes's own `/model` list is unchanged. The default for new sessions is Hermes's
  (`POST /api/model/set`); when Hermes asks for a confirmation the user gives it, never Talaria.
- **The Claude subscription uses Hermes's official plugin,** from its catalog at the pinned commit, after the
  billing note is on screen and the user clicks. Talaria installs Claude Code and opens its sign-in in a visible
  terminal, waits for `claude auth status`, then adds the plugin and makes it the default. If the user has
  made no model choices, the other providers' models are hidden, so nobody lands on one billed by use by accident;
  Settings → Models shows them again. An API key login does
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
