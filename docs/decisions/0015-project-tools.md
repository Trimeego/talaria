# 0015: Project tools: command-line runners in the project menu

Status: accepted (2026-12-03).

## Context

Some projects are run with a command-line tool of their own: a dev-environment runner that starts the
project's containers, runs named processes in them, follows their logs and opens a shell inside. The user wants
those commands in the project's ⋯ menu. The TRD says nothing about it, and the runner is specific to one
organisation, so nothing about it may be built into Talaria (the repository is public).

## Decision

- **Generic, configured by the user.** Talaria knows "project tools", not any one runner. Everything specific
  lives in `project-tools.json` beside the state file (`~/Library/Application Support/Talaria/`, user-local,
  never in the repository): per tool an id, a name, a marker path, the program (file name, places a copy may
  be, install folder, version arguments, how to build it) and its actions (id, label, role, argv). Roles
  (start, restart, stop, logs, attach, other, check) only order the menu; Talaria never names a process.
  `talaria_core::project_tools` parses and checks it (ids and program names plain; markers relative with no
  `..`; no control characters in any argument, since a newline would submit a typed line early); a broken file
  gives a plain message, and its text is never shown or logged.
- **Detection by existence only.** A project uses a tool when the marker exists in one of its folders or a
  folder above, stopping below the home folder. The marker is never opened: such files sit beside secrets.
  The backend looks when a project's menu opens, for this Mac's profiles only.
- **One pinned program.** The program is always called by an absolute path the user chose, never found on
  PATH (two copies on PATH would make it a matter of luck which runs). Until one is chosen the menu lists the
  copies found, each with the first line of its version answer (asked without a shell: fixed PATH, cleared
  environment but HOME, own process group, five seconds, never logged), and offers to build one into the
  install folder (`~/.local/bin` by default) in a titled terminal. The pin is kept in Talaria's state
  (`Persisted.tool_pins`), not in the config, so a config can be shared between people.
- **Every action runs in a titled Talaria terminal** at the folder the marker was found in, typed into the
  login shell so the user's environment hooks (direnv and the like) apply. Its label is "<action> · <project>";
  if a terminal with that label and folder is open it is shown instead of opening another. This includes
  Stop: the design notes had it run in the background, but the runner needs the shell's environment, which a
  background run with a cleared environment would not have.
- **The project menu** is rebuilt on the shared sectioned menu (`row_menu::panel`): Start (New session here,
  New branch lane), the tool, Open in <editor>, Card, Project (Rename, Appearance…, Remove). The icon and colour
  pickers, rarely used, open under Appearance….

## Deferred

A state dot in the sidebar, "Running from another folder" and "Stop the other and start here" need a
machine-readable status from the runner (`status --json`); Talaria shows no state until one exists rather than
guessing from prose. Also later: building into a scratch folder and renaming into place, importing a
descriptor shipped in the runner's own repository, "Follow both logs" as a split.

## Consequences

Talaria types commands it did not write into a shell, so the config is the user's own file (0600) and every
argument is single-quoted. Runner commands and their output are never logged. `TALARIA_DEMO_TOOL=1|unpinned`
with `TALARIA_DEMO=projects TALARIA_DEMO_MENU=project` shows the menu with a made-up tool;
`TALARIA_DEMO_APPEARANCE=1` opens the pickers.

## Amendment (2026-12-03): background actions

The user wants starting a dev environment to leave no terminal behind. An action with `"background": true`
runs in the user's login shell (`$SHELL -lc`, for their PATH) at the tool's root, through `direnv exec
<root>` when the root has an `.envrc` and direnv is installed (the environment a terminal there would
have). Its state shows under the project (working, done, failed with its last line); it cannot answer
questions, so a failure offers "Run in a terminal". Output stays in memory and is never logged. This
replaces "every action runs in a titled terminal" for those actions; the others are unchanged.

## Amendment: warnings and rebuilds (2026-12-03)

A background run that succeeds now keeps up to three lines that read as warnings (first word "warning",
"warn" or "deprecated", or a warning sign; `project_tools::is_warning`), shown under "done, with a
warning", so a runner's notices are not lost without a terminal. Nothing else it prints is kept, and nothing
is logged. When such a line, or a failure's last line, says the program is out of date ("older than",
"stale", "out of date", "rebuild"; `says_out_of_date`) and the tool has a `build`, the line offers
"Rebuild <program>": the build runs in a titled terminal (its output matters) and installs where the
pinned copy is when that copy has the program's name, so the copy Talaria calls is the one replaced;
otherwise into the install folder. Matching words, not a runner's exact message, keeps runner specifics out
of the repo.

## Amendment: actions that need it running (2026-12-07)

Following logs before the runner was up opened a terminal that only printed an error. A tool may now name
a `running` check (arguments after the program; exit status 0 means it is running in the project), and an
action marked `"when_running": true` is offered only while the check passes (`ToolsView::offers`; a tool
without a check offers everything). Talaria runs the check like a background action (login shell, in the
root, through direnv), reads nothing from it, waits at most ten seconds, when the project menu opens and
after every background run (`ToolsView.up`). The tool's row says "running" while it passes, and a note says
why actions are missing when it fails. `TALARIA_DEMO_TOOL_UP=1|0` shows either.

## Amendment: actions behind the tool's row (2026-12-07)

A tool with many actions took over the project's ⋯ menu. The menu now shows the tool as one row (its
name, "· working" while a background run is going) with a chevron; a click shows its actions, indented
under it, and a second click hides them. The menu stays open meanwhile. Choosing an action closes the menu
and the next opening starts folded (`Root::project_tool`). `TALARIA_DEMO_TOOL_OPEN=1` shows them unfolded.

## Amendment: the editor is the user's program (2026-12-04)

"Open in <editor>" no longer comes from a built-in list of editors. The user names one program on Settings →
Editor… (`code`, `zed`, or a full path); until then the menu item says "Set editor" and opens that screen. A
name is looked up once, when saved, through the login shell (an app opened from the Finder lacks the user's
PATH), and the absolute path is kept in `Persisted.editor`. It is called with the folder as its only argument,
without a shell. No options: a wrapper script covers those.
