# 0017: ESP Buddy: faces for what agents are doing

Status: accepted (2026-12-04).

## Context

An ESP Buddy is a small display on the local network that shows a character's face (`POST /api/express`). The
user wants one to show how a Hermes session or an agent's terminal is doing, with Claude Code reporting its own
activity through hooks. It is an add-on: a missing buddy must never be noticed.

## Decision

- **Talaria is the only sender.** The display shows one face and the latest message wins, so hooks report to
  Talaria and `buddy::Director` picks the face: needs you, then failed, then just finished, then working.
  Between equals the one on screen wins, else the current one keeps the display for 20 s.
- **Nothing waits for the device.** The app drops the newest scene into a `watch` slot; one task reads it (5 s
  limit, one request at a time, waiting 5 s to 5 min after a failure). Only its settings screen says it is not
  reachable. Lasting faces expire on the device after 5 minutes and are renewed every 2. Another named
  program's face is interrupted only when the user is needed or a turn failed.
- **The table is data.** Every mood's expression, intensity, steps and time can be changed, tried and reset.
  Only changes are saved, so better defaults reach untouched rows; a damaged row falls back to its default.
- **Its own file,** `buddy.json`: damaged, it is as if no buddy were registered. `http://` only, no redirects.
- **Hooks are a plugin folder** (`~/.claude/skills/talaria-buddy`), written and removed only by the switch;
  Claude Code's settings are not touched. They are `async`, guarded so that a closed, moved or deleted Talaria
  still gives exit 0 and no output, and run `talaria-hook`, a program of its own: an older Talaria would open
  its window on a command it does not know. They add detail; the terminal's own status decides working, waiting
  or done, because Claude Code sends nothing when interrupted.
- **Privacy.** The device gets character, expression, intensity, gesture, mouth movement and timing. Hooks pass
  event and tool names and ids. Nothing is logged.

## Limits

Claude Code has no hook for "the user approved", so a terminal that does not report its own status keeps the
approval face until the approved command ends (Claude Code does report it). A character does not follow a session whose id Hermes changes on compression (`compression.in_place: false`).

## Amendment 2026-12-05: faces as icons

A session or terminal assigned a character shows that character's face in place of its usual icon (sidebar
rows, the session and terminal headers, the phone's lists), so the user can tell which session has which
character. It must never break anything:

- **Made from the pictures already fetched,** nothing new asked of the device. Talaria makes a 64 px PNG
  (`buddy::FACE_SIZE`) beside each saved picture (`<id>-<etag>.face.png`, so a changed character gets a new
  one), off the async threads. The device's bytes are checked first (at most 1 MiB, a PNG header, sides 1 to
  2048), decoded as PNG only with width, height and memory limits, and a decoder panic is caught. Any
  failure means no face. gpui and the phone only ever draw Talaria's own re-encoded icon.
- **Only when everything holds:** a registered buddy, an assignment, a character the device still lists, and
  a made icon (`View::face`). Otherwise, and whenever the picture cannot be drawn (gpui `with_fallback`), the
  usual icon. The status colour stays visible as a dot at the face's corner, and in the row's words.
- **The phone (additive):** list items carry `face`, a name (the face's file name); the phone asks for it once
  with `Ask::Face {name}`, which Talaria answers only for a face it made, read off the UI thread. An older Mac
  refuses the ask and an older phone ignores the field; either way the usual icon.
