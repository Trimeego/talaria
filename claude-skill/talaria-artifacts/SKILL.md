---
name: talaria-artifacts
description: Save a dashboard, report, chart, tracker, page or document as a Talaria artifact the user opens, pins and keeps in the Talaria app, with the `hermes artifacts` command. Use when the user asks for one to keep in Talaria, or says "make this an artifact" or "put it in Talaria". Not for files that belong in the codebase.
---

# Talaria artifacts

Talaria shows artifacts kept by the talaria-artifacts plugin of the user's Hermes. You make and change them
with `hermes artifacts`.

1. Run `hermes artifacts guide` and follow it. It is the source of truth for the sandbox rules (pages have
   no network; one self-contained file; Chart.js through `<script src="talaria:chart.js"></script>`),
   dashboards as a page plus data, and the limits. Read it each time; do not rely on memory.
   - If `hermes` is not found, or `artifacts` is not a known command, the plugin is not installed: tell the
     user to install it from Talaria (Settings → Artifacts) and stop.
   - If `artifacts` is known but `guide` is not, the plugin is an older copy: tell the user that opening
     Talaria brings it up to date, then try again.
   - If the user names a Hermes profile, put `-p PROFILE` before `artifacts` in every command.
2. Write the page or document to a scratch file (not into the repository unless the user wants it there).
3. From the project's folder, run
   `hermes artifacts create --title "<short title>" --file <file> [--data <data.json>] --json`.
4. Tell the user its title and that it is in Talaria, on its project in the sidebar (Home if made outside
   any project) and in the sidebar's Artifacts list.

To change one: `hermes artifacts list` to find it, `hermes artifacts cat ID > page.html`, edit the file, then
`hermes artifacts update ID --file page.html --base-version N` (N from `hermes artifacts show ID`). To
refresh a dashboard's numbers, only replace its data: `hermes artifacts set-data ID --file data.json`.

Pages can be interactive: the user's ticks and edits are saved in the artifact's data through
`window.talaria.update`, as the guide shows. Before changing the data of such a page, run
`hermes artifacts user-changes ID` and keep what the user changed: make small changes with
`hermes artifacts patch-data ID --file changes.json` rather than replacing it all (a whole replacement is
refused once the user has changed something since). Declare actions (pages that start sessions) only when
the guide's conditions hold: every run spends the user's tokens.

Never put secrets (keys, tokens, passwords) in an artifact: it is stored in Hermes and shown on screen.
