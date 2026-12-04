"""How to make a Talaria artifact: one text for every agent.

``HTML_RULES`` goes into the model tools' descriptions (every turn pays for it, so it stays short);
``GUIDE`` is the whole of it, printed by ``hermes artifacts guide`` for Claude Code and other tools
outside a Hermes session. Change the two together.
"""

from .store import KEEP_VERSIONS, MAX_CONTENT, MAX_DATA

MIB = 1024 * 1024

HTML_RULES = (
    "HTML artifacts open in Talaria in a sandbox with NO network: write one self-contained file (inline CSS "
    "and JS; no CDN links, fetch or external images or fonts; images as data: URIs or inline SVG). Links, "
    "forms and popups do nothing, and nothing the page stores survives closing it. For charts add "
    "<script src=\"talaria:chart.js\"></script> (Chart.js 4, bundled by Talaria). For a dashboard that will be "
    "refreshed, keep the numbers out of the page: pass them as `data` and draw from `window.artifactData`, "
    "redrawing on `window.addEventListener('artifactdata', e => draw(e.detail))`, so a refresh only calls "
    "artifact_set_data. Honour prefers-color-scheme for light and dark. "
    f"Limits: {MAX_CONTENT // MIB} MB per page or document, {MAX_DATA // MIB} MB of data."
)

GUIDE = f"""\
# Talaria artifacts

An artifact is a page, document or dashboard saved in this Hermes profile for the user to open in
Talaria beside their sessions, pin to the sidebar and come back to. Make one when the user asks for a
dashboard, report, chart, tracker, page or document to keep, or says "make this an artifact". Do not make
one for a short answer, or for a file that belongs in their codebase.

## Kinds

- html: an interactive page (most dashboards and reports).
- markdown: a document Talaria draws natively.
- pdf: from a file only.

## The sandbox (HTML)

Talaria shows a page in a locked-down web view. It has no network at all:
- Write one self-contained file: inline <style> and <script>. No CDN links, fetch, XHR, WebSocket,
  external images or web fonts; they are blocked, not slow. Use data: URIs or inline SVG for images, and
  system fonts (font-family: -apple-system, system-ui, sans-serif).
- Links, forms, popups and navigation do nothing. Put everything on the one page (tabs or sections drawn
  by your own script are fine).
- Nothing the page stores (localStorage, cookies, IndexedDB) survives closing it.
- No camera, microphone, location or WebRTC.
- Charts: add <script src="talaria:chart.js"></script> for Chart.js 4, bundled by Talaria. No other
  library is available; write plain JavaScript otherwise.
- Honour light and dark: @media (prefers-color-scheme: dark) {{ ... }}, and give Chart.js colours from
  your CSS variables.
- Limits: {MAX_CONTENT // MIB} MB per page or document, {MAX_DATA // MIB} MB of data.

## Dashboards: a page plus data

Keep the numbers out of the page so a refresh never rewrites it. Pass them as the artifact's data (a JSON
object or array) and draw from window.artifactData:

    <script>
    function draw(d) {{ if (!d) return; /* fill tiles, (re)build charts */ }}
    draw(window.artifactData);
    addEventListener('artifactdata', e => draw(e.detail));   // new data, no reload
    </script>

Keep the data's shape stable: a later refresh must send the same shape. A scheduled task keeps a dashboard
current by replacing only the data (the user sets one up from the artifact's ⋯ menu, "Keep Updated…").

## Changing an artifact

- Every change to the page or document makes a new version (the last {KEEP_VERSIONS} are kept). Name the
  version you last read or made as the base version, so a change made meanwhile is not overwritten.
- Prefer small edits to resending the whole page; to refresh numbers, set the data instead.

## Titles

Give a short title the user will recognise in Talaria's sidebar. Tell the user the title, not the id: they
find it on its project in Talaria's sidebar (Home for one made in the home folder or outside any
project) and in the sidebar's Artifacts list.

## Inside a Hermes session

Use the tools artifact_create, artifact_update (prefer `edits`), artifact_set_data, artifact_list and
artifact_read.

## From the command line (Claude Code, scripts)

    hermes artifacts create --title "Morning ops board" --file board.html [--data data.json] --json
    hermes artifacts cat ID [--data]        print the current page (or its data) to edit it
    hermes artifacts update ID --file board.html --base-version N
    hermes artifacts set-data ID --file data.json     (--file - reads standard input)
    hermes artifacts list | show ID | pin ID | unpin ID | rm ID

- Run it from the project's folder: the artifact records the current folder, and Talaria shows it on
  that project's card until the user dismisses it.
- A named Hermes profile: hermes -p PROFILE artifacts ...
- Write the page to a scratch file first (not into the user's repository unless they want it there).
- Talaria picks up a new artifact within half a minute.
- Never put secrets (keys, tokens, passwords) in an artifact: it is stored in Hermes and shown on screen.
"""
