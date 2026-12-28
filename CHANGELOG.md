# What's new in Talaria

<!--
Talaria shows this file on its What's new screen, and each release's section becomes its notes on GitHub.

For agents and people changing Talaria: when a change is something a user would notice, add it under
"Unreleased" in the same commit. Write for the people who use the app: what they can do now, in plain words,
one or two sentences. No file names, commit ids or internals, and nothing about a particular company or
person. Group small related changes into one entry; leave out refactoring and tests.

Each entry is `- **Title.** What it does. (icon)` under New, Better or Fixed, with the icon (a name from
crates/talaria-ui/assets/icons) in a comment at the end. "Settings → Models" in an entry becomes a link to
that screen. At a release, "Unreleased" is renamed to the version and date, with a headline below it.
-->

## Unreleased

### New

- **Talk with your agents.** Turn voice on in Settings → Voice, hold ⌃⇧Space in any app and speak: Talaria passes your words to the open session once you have heard them back, says when an agent finishes or needs you, and lets you allow safe commands or refuse any by voice. Choose the voice you like. Speech is understood on your Mac and never saved. Needs macOS 26. <!-- mic -->

### Better

- **Straight to a task's result.** After Run now, a scheduled task shows a link that opens the run's result, so you need not look for it in the Inbox. <!-- inbox -->

### Fixed

- **/retry works.** When a reply fails, type /retry to send your last message again, as Hermes suggests. If that message had pictures, it goes back in the message box so you can add them again. <!-- rotate-ccw -->
- **Pictures for models that cannot see.** A message sent with a picture to a model that cannot see images shows the picture again, not Hermes's written description of it. <!-- image -->

## 0.4.0 · 2026-12-13

Choose Beta updates to try new features early.

### New

- **Beta updates.** Choose Beta under Updates on Settings → General to get new features as soon as they can be tried, rough edges included. Stable stays the default, and everyone on Beta moves on to each finished release too. <!-- flask-conical -->

## 0.3.2 · 2026-12-13

Full-screen terminal apps such as Kimi Code no longer flicker.

### Fixed

- **No more flicker in full-screen terminal apps.** Programs that draw a whole screen at a time, such as Kimi Code, no longer flash half-drawn screens while they work: Talaria waits until a screen is complete before showing it, on the Mac and on the phone. <!-- terminal -->

## 0.3.1 · 2026-12-12

Commands Talaria runs in a new terminal wait for your shell's prompt.

### Fixed

- **Commands run in a new terminal wait for your shell.** Project tools, sign-in helpers and provider setups are typed in once your shell shows its prompt, so a question your startup files ask first, such as oh-my-zsh's offer to update, gets your answer instead of the command's first letter. <!-- terminal -->

## 0.3.0 · 2026-12-12

Press ⌘F in a terminal to find text in it and its scrollback.

### New

- **Find in terminals.** Press ⌘F in a terminal to search its text and scrollback. Matches are highlighted, Return and ⇧Return (or ⌘G and ⇧⌘G) step through them, and the one found stays selected when you close the bar, ready to copy. <!-- terminal -->

## 0.2.0 · 2026-12-10

Set up your sign-in helpers in Settings, no file editing needed.

### New

- **Set up sign-in helpers in Settings.** Settings → Sign-in helpers lists your helpers with Run, Edit and Remove, says what is wrong in the file if anything is, and adds a helper from a label, a program you choose and its arguments, no file editing needed. <!-- key-round -->

## 0.1.29 · 2026-12-10

Agents stuck on an expired sign-in can ask you to sign in, and carry on once you have.

### New

- **Sign-in helpers.** List the commands that renew your credentials in signin-helpers.json, and an agent whose command failed on an expired sign-in can ask you to run one instead of being restarted. The request shows at the top of the sidebar with the terminal that asked; Run signs you in in a terminal of its own, and the agent carries on once it worked. Helpers are in the command palette too. <!-- key-round -->

## 0.1.28 · 2026-12-09

Right-click any project, session or terminal in the sidebar for its menu.

### Better

- **Right-click for a row's menu.** Right-click a project, session or terminal in the sidebar to open its ⋯ menu, as in any Mac list. <!-- ellipsis -->

## 0.1.27 · 2026-12-08

Dashboards stay one click away in the sidebar or in their own window, and copying from sessions works as it should.

### New

- **Dashboards stay in the sidebar.** A dashboard you open becomes a row under its project, so one click takes you back to it from any session, and it is still there with its page as you left it. Close it with the × on its row or in its header. <!-- gauge -->
- **Dashboards in their own window.** The window button in a dashboard's header (or on its row) moves it into a window of its own beside the main one, so you can watch it while you work in a session. The same button brings it back, and closing that window closes the dashboard. <!-- external-link -->

### Better

- **Copying a reply is easier to find.** Hover a reply and its Copy reply button shows at its top right; it says Copied once the reply is on your clipboard, ready to paste. Code blocks' Copy confirms the same way. <!-- copy -->

### Fixed

- **Selecting text in a list.** Selecting words in one item of a list no longer selects the same columns in every other item, so what you copy is exactly what you selected. <!-- file-text -->

## 0.1.26 · 2026-12-08

Dashboards hand you to an agent, open your files and show your project's state in the sidebar.

### New

- **Dashboards can hand you to an agent.** A tool's dashboard can start a session in its project with a question already written in the message box, such as what its last error means. Nothing is sent until you read it and press Return. <!-- bot -->
- **Dashboards open your files.** A dashboard can open a file of its project in the editor you chose on Settings → Editor (a PDF in Preview), and only files inside the project. <!-- file-text -->
- **See a project's tool state at a glance.** A tool that reports its state gets a small ring on its project in the sidebar: grey when fine, red when it failed, orange when it needs you. Talaria tells you when it turns bad while you are elsewhere, naming the project only. It asks only tools whose dashboard you allowed. <!-- gauge -->

## 0.1.25 · 2026-12-08

Project tools bring their own dashboard: one place to start, watch and fix them.

### New

- **Project tools bring their own dashboard.** A development tool that ships an MCP App gets one place to run it: its row in the project menu opens the dashboard, with its state, buttons and live logs right in Talaria, updated with each release of the tool. A shell inside the tool opens from the dashboard's header, and the separate commands wait under More commands. Dashboards take Talaria's colours and fonts, light or dark and in every tint. Talaria asks before the dashboard first uses its tool and before anything destructive, keeps it off the network, and lists every call it makes. <!-- gauge -->

## 0.1.24 · 2026-12-07

Schedules in plain words, Tab between form fields, and long prompts that scroll as you type.

### Better

- **Schedules in your own words.** A scheduled task's schedule can be written the way you would say it, such as "Thursdays at 10:00am" or "mondays and fridays at 5:30pm". When Hermes does not understand one, Talaria asks your default model to turn it into a schedule and tells you what it became. <!-- clock -->
- **Tab through forms.** In forms with several fields, such as a new scheduled task, a custom endpoint, adding a machine or an MCP server's settings, Tab moves to the next field and Shift-Tab to the one before, the prompt box included. The form scrolls to show the field you land on. <!-- settings -->

### Fixed

- **Long prompts scroll as you type.** A text box with more lines than it can show, like a scheduled task's prompt, now scrolls to keep what you are typing in sight. <!-- clock -->

## 0.1.23 · 2026-12-07

Project tools offer logs only while running, and a closed Rex is no longer an error.

### Better

- **Logs only when there is something running.** A project tool can tell Talaria how to check that it is running; then following its logs or opening a shell inside is offered only while it is, and its row in the project menu says "running". <!-- terminal -->

### Fixed

- **No more Rex error under every project when Rex is closed.** Rex is optional: when it is not running, Talaria simply lists no Rex terminals. <!-- terminal -->

## 0.1.22 · 2026-12-07

See which session you are in, and when AI really changes an artifact.

### Better

- **Know when AI really changes an artifact.** An artifact's header now says whether a scheduled task keeps it current and when its last run finished, and when you last changed it yourself. The "updated" time in lists no longer counts your own ticks and edits, so a page you use does not look as if AI keeps running. <!-- clock -->
- **See at a glance which session you are in.** The session, terminal or artifact on screen is marked in the sidebar with a blue tint and a bar on its left edge, and pointing at other rows no longer looks the same. With a terminal beside a session, only the one you are typing into gets the bar. <!-- target -->

## 0.1.21 · 2026-12-07

A shorter project menu.

### Better

- **A shorter project menu.** A project's development tool now shows as one row in its ⋯ menu; click it to see its actions. <!-- terminal -->

## 0.1.20 · 2026-12-07

Put a project's sessions and terminals in your own order.

### New

- **Put a project's sessions and terminals in your own order.** Inside a project, drag a session, terminal or Claude Code to another place in its lane, or use Move up and Move down in its ⋯ menu. Talaria remembers the order; new ones appear at the top. <!-- layers -->

## 0.1.19 · 2026-12-07

Rename terminals, Claude Code and sessions from the sidebar.

### New

- **Rename terminals, Claude Code and sessions from the sidebar.** Rename is now the first item in a row's ⋯ menu. A terminal or Claude Code keeps the name you give it (clear the name to go back to what the program calls itself), and a session is renamed as from its header. <!-- terminal -->

## 0.1.18 · 2026-12-07

Pictures go with your messages, Markdown everywhere, and every agent knows Talaria.

### New

- **Every agent knows Talaria.** Sessions and scheduled tasks are told what Talaria is and can read its whole manual: features, settings, shortcuts and the talaria command. Ask one how to do something in Talaria and it answers with the screen and the steps. Claude Code knows it too: Talaria's helper is now added to Hermes and Claude Code on this Mac by itself, once (remove it on Settings → MCP servers and it stays removed). talaria help prints the manual in any terminal. <!-- bot -->

### Fixed

- **Pictures go with your message.** Pictures added from the Mac or the phone were left behind when the message was sent; now the model receives them, and the message shows them in the conversation. A picture added just before pressing Return waits to go with that message. <!-- file -->

### Better

- **Drop pictures anywhere on a session.** Drag images from Finder onto the conversation, not only the message box, and they are added to your next message with a small preview. Other files are named in the message as before. <!-- file -->
- **Markdown everywhere.** Tables, task lists and formatting now show in your own messages and in the model's reasoning as well as in its replies, and the lines you type stay as you typed them. <!-- file-text -->

## 0.1.17 · 2026-12-07

Terminal selection stays under the pointer.

### Fixed

- **Terminal selection follows the pointer.** Selecting text in a terminal, including in programs that handle the mouse themselves, ran ahead of the pointer the further right it went; it now stays under it. <!-- terminal -->

## 0.1.16 · 2026-12-06

Terminals in Home, and ⌘-click to open links and files from a terminal.

### New

- **Terminals in Home.** Home's terminal button opens a shell or Claude Code in your home folder, for quick commands that belong to no project. On a remote profile it opens in your home folder on that Mac. <!-- house -->
- **⌘-click in terminals.** ⌘-click a link to open it in your browser, or a file name to open it: code, Markdown and other text in your editor (Settings → Editor), a PDF in Preview, and anything else is shown in the Finder. File names with a line number, as compilers and search tools print them, work too. <!-- external-link -->

## 0.1.15 · 2026-12-06

Terminals on your other Macs, and a note when something you did did not happen.

### New

- **Terminals on your other Macs.** When Talaria is open on a Mac you added in Settings → Machines, that Mac's terminals show in its projects here. Open them, type in them, start new ones and end them, over the same SSH connection. <!-- terminal -->

### Fixed

- **Talaria says when something you did did not happen.** Renaming, pinning or archiving a session, or starting a new one, now shows a short note when Hermes did not do it or did not answer, and the list catches up with what Hermes holds, instead of silently changing nothing. <!-- inbox -->

## 0.1.14 · 2026-12-05

Programs in Talaria terminals keep Talaria's permissions.

### Fixed

- **Programs in Talaria terminals keep Talaria's permissions.** Screen Recording and other permissions you gave Talaria now still apply to programs in its terminals after Talaria quits or updates. Terminals opened before the update keep running as before until they end. <!-- terminal -->

## 0.1.13 · 2026-12-05

Interactive artifacts, and your ESP Buddy characters as session icons.

### New

- **Interactive artifacts.** Tick a box or change something in an artifact's page and it is saved, for you and for the agents that keep it up to date. Agents now change just what is new instead of rebuilding a page, and keep what you changed. <!-- layout-dashboard -->
- **Artifacts that ask an agent for help.** A page can offer a button that starts a session for you, such as "Draft a reply". Talaria asks you first, limits how often it can run, and lists every run and change under ⋯ → Activity. <!-- bot -->
- **Every session knows about artifacts.** Sessions and scheduled tasks are told what artifacts are and how to make interactive ones, so you can just ask. <!-- library -->
- **See which ESP Buddy character a session has.** A session or terminal you gave a character shows that character's face in place of its usual icon, in the sidebar, its header and on your iPhone. <!-- bot -->

## 0.1.12 · 2026-12-05

Talaria on your phone, and thousands of project icons.

### New

- **Thousands of project icons.** Click a project's icon to search about 2,700 icons and brand logos by name or keyword ("database", "deploy", "github"). Hermes Desktop shows its closest match. <!-- rocket -->
- **Talaria on your phone.** See what needs you, talk to your sessions, use your terminals and start new work from an iPhone, wherever you are. Turn it on in Settings → Phone. The iPhone app is in testing. <!-- smartphone -->

### Better

- **Menus close when you click away.** A project's ⋯ menu and its icon picker close as soon as you click anywhere else. <!-- x -->

### Fixed

- **Artifacts are sealed tighter.** A page an agent made can no longer reach out to a website by clicking its own links. <!-- shield -->

## 0.1.11 · 2026-12-04

Talaria opens where you left it.

### Better

- **The window stays where you put it.** Talaria opens at the size and place you left it, on the same display. <!-- monitor -->

## 0.1.10 · 2026-12-04

See what changed, right inside Talaria.

### New

- **What's new.** See what changed in each version, from the gear menu or the About box. <!-- gift -->

### Better

- **An easier way back to all projects.** Click the Projects heading in the sidebar while you are inside a project. <!-- folder -->

## 0.1.9 · 2026-12-04

Only the models you want, and scheduled runs you can tell apart.

### New

- **Pick your models.** Nothing is offered until you tick it, so a session never lands on a model you did not choose. See Settings → Models. <!-- layers -->

### Better

- **Scheduled runs have names.** A run is titled with its task and start time from the moment it begins. <!-- clock -->

### Fixed

- **One row per scheduled run.** A run no longer also shows up as an "Untitled" session. <!-- inbox -->
- **Long-context models in scheduled tasks.** Models with brackets in their names can be chosen again. <!-- clock -->
- **Blank artifacts.** An artifact opens even when a model picker was left open. <!-- layout-dashboard -->

## 0.1.8 · 2026-12-04

A proper welcome, one place for settings, and a much faster window.

### New

- **Get started.** One screen checks your setup, connects your Claude subscription and fixes what it can. See Settings → Get started. <!-- rocket -->
- **A guided tour.** A short walk around the real window, whenever you want it. <!-- telescope -->
- **Ask a session about Talaria.** Turn on Talaria's helper and your agents know how the app works. <!-- bot -->
- **Install with one command.** A single line in a terminal, or one download. <!-- package -->
- **Your own editor.** Open a project in the program you choose. See Settings → Editor. <!-- external-link -->

### Better

- **Faster with long conversations.** Talaria uses a small fraction of the processor it used to while an agent works. <!-- zap -->
- **Settings in one pane.** Every setting has a section, and the gear menu is short again. <!-- settings -->
- **Terminals stay in sight.** Open terminals and Claude Code sessions always show on their project's card, and cards fold. <!-- terminal -->

## 0.1.7 · 2026-12-04

A small display on your desk that shows how your agents are doing.

### New

- **ESP Buddy.** A desk display whose face shows when agents are working, waiting for you or finished. See Settings → ESP Buddy. <!-- smartphone -->

### Fixed

- **Typing after a click in an artifact.** The keyboard goes back to Talaria. <!-- wrench -->

## 0.1.6 · 2026-12-03

Projects come first, and everything an agent makes stays with its project.

### New

- **Home.** A place for sessions that belong to no project. <!-- house -->

### Better

- **Artifacts live on their project.** They stay on its card until you dismiss them. <!-- layout-dashboard -->
- **Sort your projects.** A to Z, or by recent activity. <!-- library -->

## 0.1.5 · 2026-12-03

Agents know how to make artifacts.

### Better

- **Artifacts without setup.** Talaria installs what sessions and Claude Code need to make them, and keeps it current. <!-- lightbulb -->

## 0.1.4 · 2026-12-03

Agents can make pages, documents and dashboards.

### New

- **Artifacts.** Ask a session for a page, a document or a live dashboard and it opens in Talaria. <!-- layout-dashboard -->
- **Hide a folder.** Keep folders you do not care about out of Projects. <!-- folder -->

### Better

- **Running tools count up.** A long wait no longer looks like a freeze. <!-- clock -->

## 0.1.3 · 2026-12-03

### New

- **A banner when a reply lands.** Talaria tells you when a session finishes while you are in another app. <!-- radio -->

## 0.1.2 · 2026-12-03

Scheduled tasks, usage and costs, and replies you will not miss.

### New

- **Scheduled tasks, redone.** Start from a preset, pick the model and folder, and run one now. <!-- clock -->
- **Usage.** Tokens and cost by day, model and tool. <!-- gauge -->
- **Search inside conversations.** Find a session by what was said in it. <!-- telescope -->
- **Project tools.** Run your own development commands from a project's menu. <!-- wrench -->
- **Add MCP servers from a catalog.** See Settings → MCP servers. <!-- database -->

### Better

- **Replies wait for you.** A finished session you have not looked at stays marked in green. <!-- star -->
- **Select and copy.** Drag across any part of a conversation. <!-- file-text -->

## 0.1.1 · 2026-12-03

### New

- **Drag and drop.** Drop files on a terminal or the message box. <!-- file -->

### Better

- **Project cards keep your sessions.** They stay until you dismiss them. <!-- pin -->

## 0.1.0 · 2026-12-03

The first release: a native Mac app for Hermes Agent.

### New

- **Sessions and projects.** Every conversation with your agents, grouped by project. <!-- folder-git-2 -->
- **Terminals that survive.** Split panes that keep running when you quit Talaria. <!-- terminal -->
- **Your other machines.** Work with Hermes on a remote computer over SSH. <!-- monitor -->
- **Branch lanes.** A separate folder for each branch, with its own session. <!-- git-branch -->
- **Themes and model icons.** Light or dark, in three tints. <!-- heart -->
