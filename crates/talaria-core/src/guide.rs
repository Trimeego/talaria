//! What Talaria says about itself, once: the tour walks through the `tour` topics, and every agent gets
//! the whole manual: `talaria mcp` and `talaria help` serve it, and the artifacts plugin carries a copy
//! (`MANUAL_FILE`, kept equal by a test) for Hermes sessions (ADR 0018, amended 2026-12-06).

use crate::manage::Panel;

/// The part of the window a topic is about (outlined during the tour).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Window,
    Sidebar,
    Main,
    Settings,
    Layout,
}

#[derive(Debug, Clone, Copy)]
pub struct Topic {
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub spot: Spot,
    /// The screen the tour opens for it.
    pub screen: Option<Panel>,
    /// In the tour, or only for someone who asks.
    pub tour: bool,
}

const fn step(
    id: &'static str,
    title: &'static str,
    spot: Spot,
    screen: Option<Panel>,
    body: &'static str,
) -> Topic {
    Topic {
        id,
        title,
        body,
        spot,
        screen,
        tour: true,
    }
}

const fn ask(id: &'static str, title: &'static str, body: &'static str) -> Topic {
    Topic {
        id,
        title,
        body,
        spot: Spot::Window,
        screen: None,
        tour: false,
    }
}

pub const TOPICS: &[Topic] = &[
    step("projects", "Your work, by project", Spot::Sidebar, None,
        "Each project lists its sessions, terminals, scheduled runs and artifacts until you dismiss them. Click a project to go inside it. Its arrow folds it, and its ⋯ menu (or a right click on the project) starts a session there or opens the folder in your editor. A right click on a session or terminal row opens its ⋯ menu too."),
    step("sessions", "Talk to an agent", Spot::Main, None,
        "Press ⌘N for a new session, type what you want and press Return. The model's name under the session's title changes the model and how hard it thinks. Type / for commands. Drag pictures onto the session (or press Attach image) to send them with your message."),
    step("attention", "It tells you when it needs you", Spot::Sidebar, None,
        "A session or terminal waiting for your answer moves to Needs you at the top of the sidebar, and counts on the Dock icon. Green means it finished something you have not looked at."),
    step("terminals", "Terminals and Claude Code", Spot::Sidebar, None,
        "Inside a project, the terminal button opens a shell or Claude Code in its folder; inside Home it opens one in your home folder, for quick commands that belong to no project. ⌘-click a link to open it in your browser, or a file to open it: text in your editor (Settings → Editor), a PDF in Preview, anything else in the Finder. Terminals keep running when you quit Talaria, and stay listed until you end them."),
    step("layout", "Side by side", Spot::Layout, None,
        "The layout button puts a terminal beside or under the conversation. ⌘B hides the sidebar."),
    step("scheduled", "Work on a schedule", Spot::Main, Some(Panel::Scheduled),
        "A scheduled task runs a prompt at set times. Press + to make one, from a preset if you like. Its results wait in the Inbox (gear menu) and on the project's card."),
    step("artifacts", "Things agents make for you", Spot::Main, Some(Panel::Artifacts),
        "Ask a session for a page, a document or a dashboard and it opens here. Pin the ones you use often. Pages can be interactive: what you tick or change in one is saved for you and for the agents that update it. A page that asks to start a session asks you first; ⋯ → Activity lists what changed it and every session it started."),
    step("models", "Models", Spot::Main, Some(Panel::Models),
        "Nothing is offered until you tick it. Tick the models your sessions and scheduled tasks can pick from, and choose the one new sessions start with."),
    step("help", "When something is wrong", Spot::Settings, None,
        "⌘K finds any screen or session by name, and ⌘, opens Settings. Settings → Get started checks your setup and repairs what it can. The Help menu reports an issue. What's new, in the gear menu, lists what changed in each version. You can also just ask a session how Talaria works: sessions are told about the app, and Claude Code learns it from Talaria's helper."),
    ask("providers", "Connecting a model provider",
        "Open Settings → Providers; the filter at the top finds one by name. Add key… stores an API key in Hermes (the user types it into a masked field; Talaria never keeps it), Sign in… uses an account, and Set up… runs Hermes's own setup in a terminal. Connected providers show first, the one in use marked, with Disconnect. Local models have their own section: setting one up runs hermes model in a terminal (choose Local models), and once a model is downloaded it is listed as Local. Custom endpoints (a model server you name yourself) have their own section too, with Add a custom endpoint… and Change…. Hermes's own setup saves what it picks as the profile's default model, and Talaria says so when that changed. A Claude subscription is set up from Settings → Get started. Keys are typed there by the user, never given to an agent."),
    ask("editor", "Choosing the editor",
        "Open Settings → Editor and give the editor's command, such as code or zed, or its full path. A project's ⋯ menu then opens its folder there, and ⌘-clicking a text file in a terminal opens it there. Only for profiles on this Mac."),
    ask("connection", "Talaria is not connected",
        "Talaria is a window onto Hermes Agent. Open Settings → Get started to see whether Hermes is installed and answering. If it stopped, press Retry. When Hermes is not installed, Talaria offers to install it, showing each step. Talaria's own log is ~/Library/Logs/Talaria/talaria.log; it holds no prompts or keys."),
    ask("permissions", "macOS keeps asking for a permission",
        "Programs in Talaria's terminals use Talaria's permissions. After an update, terminals that were left running may make macOS ask again. If it keeps asking, end every terminal, wait half a minute, open a new one, and allow Talaria again in System Settings → Privacy & Security."),
    ask("remotes", "Sessions on another machine",
        "Open Settings → Machines and add an SSH host from your own SSH setup (it must connect without a password prompt, with a key or agent). Its profiles join the sidebar. Talaria installs nothing there. When Talaria is open on that machine too, its terminals show in the remote profile's projects, and the terminal button opens new ones there. A terminal has one size, set by the last screen that typed or clicked in it. Splits are made on the Mac a terminal runs on."),
    ask("phone", "Talaria on the phone",
        "Open Settings → Phone, turn on Available on the go and sign in to Tailscale, then scan the code with Talaria on the iPhone. The Mac must be on with Talaria open; it stays awake while plugged in. On the phone: what needs you first, projects, sessions, live terminals, artifacts, new work and scheduled tasks, behind Face ID. A terminal opened on the phone takes the phone's size until someone types or clicks in it on the Mac. Terminals opened in Rex can only be used there. Phones are removed on the same screen."),
    ask("voice", "Talking with agents",
        "Open Settings → Voice and turn it on (macOS 26 or later). Then hold ⌃⇧Space in any app, wait for the two notes, speak, and let go. macOS asks once to allow the microphone. Talk to the session open in Talaria: what you say is read back (\"To Kraft backups: run the tests. Say send it, or no.\") and goes out only when you say \"send it\". Talaria says when a session finishes, fails, asks a question or needs permission. You can also say \"what's happening\", \"repeat\", \"go on\", \"stop\" (ends the agent's turn) or \"be quiet\"; pressing the keys while Talaria speaks interrupts it. To allow a command, say \"run it\" after hearing the whole of it: \"yes\" or \"okay\" never allows anything, and only commands known to be safe, such as running the tests, can be allowed by voice. Any other takes a click; \"no\" always refuses. Replies, questions and commands are read aloud only in headphones unless Read details aloud says otherwise; Talaria cannot tell that headphones in a dock or USB adapter are headphones, so choose Always for those. Pick the voice on the same screen (Hear it plays a sample). When voices sound like a machine, download a Premium one from Apple: System Settings → Accessibility → Read & Speak, ⓘ beside System voice. Practice on that screen shows what a phrase is taken for without doing it. A strip along the bottom of the window shows the conversation, with End. Speech is turned into text on this Mac; the sound and the words are never saved. Voice works with Hermes sessions for now, not with programs in terminals, and not yet from the phone."),
    ask("command", "The talaria command",
        "Install it from Settings → General (The talaria command) or Install Command Line Tool… in the Talaria menu. Then: talaria status [--json] [--watch] shows what every session is doing; talaria open [<session>] brings the app forward, on a session; talaria send <text> [--session <id> | --new] sends a prompt (text - reads standard input); talaria sessions [--json] lists recent sessions; talaria help [<topic>] prints this manual; talaria mcp is Talaria's helper for agents."),
    ask("about", "What Talaria is",
        "Talaria is a native Mac app for Hermes Agent. Hermes runs the agents: their models, tools, skills, memory, profiles and scheduled tasks. Talaria is the window onto it: every session grouped by project, terminals and Claude Code beside them, artifacts, and alerts when something needs the user. Settings made in Talaria are saved in Hermes when they are Hermes's (models, providers, tools, skills, MCP servers, scheduled tasks) and in Talaria when they are about the window. Talaria works with Hermes on this Mac and on other machines over SSH, and from an iPhone."),
    ask("conversation", "Working in a session",
        "Return sends, Shift-Return starts a new line and Esc stops the agent. Each session keeps its own unsent draft. Drop files on the message box to attach them. Type / for Hermes's commands, with completion. The model's name under the title picks the model and reasoning effort; picked mid-turn, it applies from the next turn. When the agent asks for approval or a choice, the question stays in sight with its ⌘ shortcuts, and nothing is chosen for the user. Tool calls show their arguments, output, how long they took and whether they failed; click one to expand it. Drag across any part of the conversation to select and copy it. Hover a message you sent for Branch (a new session from that point) and Rewind (go back to it and put its text back in the message box). The header shows the folder, model, tokens and cost. File → Export saves a session as Markdown, JSON or HTML."),
    ask("session-list", "Finding, renaming and tidying sessions",
        "⌘K finds any session or screen by name; ⌘F searches sessions, by title and by what was said in them. Sessions can be renamed (Rename, first in a session's ⋯ menu in the sidebar, or in its header), pinned and archived; Archived in the sidebar lists archived ones, with Restore. Sessions with no messages leave the lists. ⌘⇧P switches between Hermes profiles, each with its own sessions, settings and projects. If Hermes does not do something you asked (a rename, a new session), Talaria shows a short note and catches up with what Hermes holds."),
    ask("projects-more", "Projects in depth",
        "Projects are Hermes's: a name, an icon, a colour and one or more folders. Home holds sessions and terminals that belong to no project. Click a project to go inside it and click the Projects heading to come back; sort the overview A to Z or by recent activity. A project's card keeps its sessions, terminals, scheduled runs and artifacts until you dismiss them. New sessions start in the project you are in (⌘⇧N asks for a folder). Click a project's icon to search about 2,700 icons and logos and pick a colour. A folder Hermes lists that you do not care about can be hidden from its ⋯ menu. Inside a project, drag a session, terminal or Claude Code row to another place in its lane, or use Move up and Move down in its ⋯ menu; Talaria keeps the order, and new ones appear at the top. Sessions cannot be moved between projects."),
    ask("branch-lanes", "Branch lanes",
        "New branch lane… in a project's ⋯ menu makes a git worktree for a new branch beside the repository (<repo>-<branch>) and a session in it, so work on several branches runs side by side without touching the main checkout. Hermes lists a lane once a session there has a message; removing the lane detaches its folder from the project."),
    ask("terminal-panes", "Terminal panes and shortcuts",
        "In a terminal: ⌘D splits right, ⌘⇧D splits down, ⌘⇧Return zooms the pane, ⌘⌥ and an arrow moves to the pane that way, ⌘] and ⌘[ go to the next or previous pane, and ⌘⌃ and an arrow resizes. ⌘F finds text in the terminal and its scrollback: Return or ⌘G goes to the next match up, ⇧Return or ⇧⌘G back down, Esc closes the bar and leaves the match found selected, so ⌘C then copies it. Drop files on a pane to paste their paths (hold Option to quote them). ⌘-click opens links and files. A terminal or Claude Code row's ⋯ menu renames it (Talaria keeps the name; clear it to go back to the program's own) and ends one of Talaria's own terminals (click twice to confirm). Settings → General picks whether new terminals open in Talaria or in Rex. The layout button docks a terminal beside or under the conversation."),
    ask("shortcuts", "Keyboard shortcuts",
        "⌘N new session; ⌘⇧N new session in a folder; ⌘K command palette; ⌘F search sessions; ⌘, Settings; ⌘⇧P switch profile; ⌘B show or hide the sidebar; ⌘\\ move the sidebar to the other side; ⌘W close the window; ⌘Q quit; ⌘⇧Space from any app opens quick entry, to send a prompt without switching; with voice on, holding ⌃⇧Space from any app talks to the open session. In the message box: Return sends, Shift-Return new line, Esc stops the agent, Tab completes, and the usual Mac text keys (⌥ word moves, ⌘ line moves, undo and redo) work."),
    ask("attention-more", "Alerts, the Dock and the menu bar",
        "Needs you (an approval or question) and Failed show at the top of the sidebar, apart from Running. A finished reply you have not looked at stays green until you open it. The Dock icon counts what needs you; Talaria's menu-bar item lists it; a banner appears when a session finishes or asks something while Talaria is behind. Banners and the menu name the session and the kind of prompt only, never its text, since they can show on the lock screen."),
    ask("scheduled-more", "Scheduled tasks in depth",
        "The Scheduled tasks screen (gear menu) makes, edits, pauses, resumes, deletes and runs tasks, for any profile. Each task has a prompt, a schedule, and optionally a model and a folder; presets are starting points. Write the schedule as you would say it (\"Thursdays at 10:00am\", \"weekdays at 8:15am\", \"every 2h\", \"in 30m\") or as cron; when Hermes does not understand it, Talaria asks the default model to rewrite it and says what it became. Run now runs one at once, then links to its result, and Stop ends a run. Results land in the Inbox (gear menu); a task with a folder also shows its latest run on that project's card until dismissed. In a scheduled task, agents update existing artifacts rather than making new ones each run."),
    ask("artifacts-more", "Artifacts in depth",
        "An artifact is a page, Markdown document or PDF an agent saved in the Hermes profile. It opens beside the sessions, belongs to the project of the folder it was made in (else Home) and stays on its card until dismissed; pin the ones you use often. Pages run sealed off from the network. Interactive pages save what you tick or edit, and agents keep those changes when they update the page. A page may offer actions that start a session; Talaria asks before the first run, limits how often they run, and lists every run and data change under ⋯ → Activity. Its header says whether a scheduled task keeps it current and when that task's last run finished, when you last changed it, and, with no schedule, when AI last updated it; the \"updated\" time in lists counts only changes made by AI, never your own clicks. Agents make artifacts with Talaria's artifacts plugin for Hermes, which Talaria installs and updates itself; the Artifacts screen also installs a Claude Code skill so Claude Code can make them (hermes artifacts guide prints the rules)."),
    ask("agent-settings", "Skills, tools and MCP servers",
        "Settings → Skills lists and manages Hermes's skills; Settings → Tools turns toolsets on or off for the profile (new sessions get the change); Settings → MCP servers lists the configured servers and their state, and adds new ones from Hermes's catalog, showing what each will run first. Settings → Machines adds SSH hosts. These are Hermes's settings, saved per profile."),
    ask("usage", "Usage and cost",
        "The Usage screen (gear menu) shows tokens and cost by day, model and tool over 7, 30 or 90 days. A session's header shows its own tokens, context use and cost."),
    ask("project-tools", "Project tools",
        "A project's ⋯ menu can run your own development commands (start, stop, logs, checks) for projects that use a tool: the tool shows as one row named after it, and clicking it shows its actions. Tools are defined in project-tools.json in ~/Library/Application Support/Talaria/: {\"tools\": [{\"id\", \"name\", \"marker\" (a file whose presence in a project folder says the project uses the tool), \"program\": {\"name\", \"candidates\", \"version\", \"build\"}, \"actions\": [{\"id\", \"label\", \"role\" (start, stop, restart, logs, attach, check or other), \"argv\", \"background\", \"when_running\"}], \"running\" (arguments that exit with status 0 while it runs in the project)}]}. Actions with \"when_running\": true, such as following logs, are offered only while that check passes. The first time, you choose which copy of the program Talaria always calls; it never looks the program up on PATH. An action runs in a titled terminal at the project's root, or quietly in the background with \"background\": true, its state shown under the project. A tool can also bring its own dashboard (an MCP App): give it \"mcp\" (the arguments that start its MCP server, run by the same program in the project's root) and \"app\" (the dashboard's ui:// address); its row in the project menu then opens the dashboard in the main pane, the one place to run the tool. An open dashboard is also a row under its project in the sidebar (on its card and inside the project) until you close it (the × on the row or in the dashboard's header): click the row to go back to it from any session, its page as you left it, and its tool's server keeps running meanwhile. The window button in the dashboard's header, or on its row, moves it into a window of its own beside the main window, and the same button brings it back; closing that window closes the dashboard, and quitting or closing the main window closes it too. Open dashboards are not kept when Talaria quits. In the dashboard, commands that need a terminal (role attach, such as a shell inside) are buttons in the dashboard's header, and the separate commands are under More commands. The first time a dashboard calls its tool, Talaria asks you to allow it (once per version of the tool), it asks again before every call the tool marks as destructive, and the clock button in its header lists every call (tool and time only). A dashboard may also start a session in the project with text it wrote in the message box (only once you allowed it): nothing is sent until you send it. It may also open a file inside the project, in the editor chosen on Settings → Editor (no other file, and not at a line). A tool with a dashboard can also report the project's state: give it \"summary\" (the name of a read-only tool of its server that returns structuredContent {\"state\": \"ok\", \"working\", \"attention\" or \"failed\"}). Once you have allowed its dashboard (in any profile on this Mac), Talaria asks it every minute while it runs, which keeps the tool's server running, and shows a ring on the project in the sidebar (grey fine, blue working, orange needs attention, red failed); a turn for the worse brings a notification naming the project while Talaria is not in front. A dashboard cannot reach the network and can use only its own tool; if its server stops, Retry starts it again and the menu's actions still work. Tools work only where the project lives: Talaria looks for the marker on the disk of the Mac it runs on, calls the copy of the program pinned there and runs every action there. A profile on another machine (an SSH remote, a name ending in @ and the machine) shows no tools, and a profile on this Mac shows a tool only if this Mac's copy of the folder has the marker. So when a tool is missing from a project's menu, first check which Mac Talaria is running on and whether that Mac's copy of the project has the marker file (an older branch may not); to use the tool, open Talaria on the Mac where the project and the tool live."),
    ask("signin", "Sign-in helpers",
        "Agents in terminals (Claude Code, for example) run their commands without a terminal of their own, so a credential that needs you (a password, a Touch ID approval, a trip to the browser) makes the command fail. Sign-in helpers fix that without restarting the agent: commands that renew a credential, set up on Settings → Sign-in helpers (Add a helper…: a label, the program, chosen with Choose…, and its arguments; each helper there has Run, Edit and Remove, and the screen names any fault in the file, with Remove for a helper that will not load). They are saved in signin-helpers.json in ~/Library/Application Support/Talaria/, which can also be edited by hand: {\"helpers\": [{\"id\", \"label\", \"program\" (an absolute path, or one starting with ~/), \"argv\" (its arguments)}]}, that renew a credential where running programs already read it, such as a file cache or an app's own approval. Each helper shows in the command palette (⌘K) by its label. An agent can ask for one by its id (the talaria_request_signin tool of Talaria's helper, or talaria attention signin <id> [reason] from a script, such as a credential helper's failure path): the request shows at the top of the sidebar under Sign-in needed with the terminal that asked and the agent's one-line reason, the Dock and menu bar count it, and a notification names the helper while Talaria is behind. Only you start it: Run opens a terminal in your home folder that runs the helper, so a password or approval works there; it closes itself when the helper succeeds and stays open with the output when it fails. The agent is told only whether it worked, and retries its command; Dismiss tells it you declined. Talaria never sees or keeps what the helper does, and never logs the file, the output or the reason. Helpers run only on this Mac."),
    ask("appearance", "Appearance",
        "Settings → General: light, dark or follow the Mac, and a colour (Blue, Charcoal or Midnight black). Terminals follow it. Settings → Model icons gives each model family or model an icon; known makers show their logo until you pick another. The window opens where you left it."),
    ask("buddy", "ESP Buddy",
        "ESP Buddy is a small desk display whose face shows whether agents are working, waiting for you or finished. Set it up on Settings → ESP Buddy, where its looks can be changed and characters given to sessions and terminals (their faces then replace the row's icon). It never shows any text from a session. Claude Code in Talaria's terminals can report to it once its switch is on."),
    ask("updates", "Updates and what's new",
        "On its second launch Talaria asks whether to check for updates automatically; Check for Updates… in the Talaria menu checks now. Settings → General → Updates chooses Stable (finished releases, the default) or Beta (new features sooner, with rough edges, and each finished release too); going back to Stable keeps the installed beta until a newer stable version is out. What's new, in the gear menu or the About box, lists what changed in each version. Hermes is updated with Hermes's own tools."),
    ask("privacy", "What stays private",
        "Talaria never stores keys or passwords (they go to Hermes), never logs prompts, replies or terminal output, and names only the session in notifications. Artifacts run sealed off from the network. Its helper for agents can explain the app, open a screen, list session titles and draft an issue for the user to submit; it cannot change a setting, send a prompt or read a key. Talaria adds the helper to Hermes on this Mac and to Claude Code the first time it connects; to turn it off, remove the talaria server on Settings → MCP servers and run claude mcp remove --scope user talaria. Talaria does not add it again; Settings → Get started turns it back on."),
    ask("for-agents", "For agents working in Talaria",
        "You may be a Hermes session shown in Talaria, or a program such as Claude Code in a Talaria terminal (TALARIA_PANE is set there). Answer questions about the app from this manual, naming the screen and the exact steps; if it does not cover something, say so rather than guess. The user types keys and passwords into Talaria themselves: never ask for one. To save a page, report, tracker or dashboard for the user, make an artifact (Hermes: artifact_create; Claude Code: the talaria-artifacts skill). Settings are changed by the user on Talaria's screens; with Talaria's helper you can open the right screen for them (talaria_open_screen). Report a Talaria bug by preparing an issue for the user to submit (talaria_report_issue), with nothing private in it. Talaria's helper (the talaria_* tools) is on by default for Hermes and Claude Code on this Mac (Settings → Get started turns it back on if it was removed); talaria help prints this manual in any terminal. When a command fails because a credential expired or needs the user (a password, an approval, a browser sign-in), do not ask the user to restart you: list their sign-in helpers with talaria_signin_helpers and ask for one with talaria_request_signin, then retry once it says the sign-in worked."),
];

pub fn tour() -> Vec<&'static Topic> {
    TOPICS.iter().filter(|t| t.tour).collect()
}

pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id)
}

/// The artifacts plugin's copy of the manual, from the repository root: Hermes sessions read it
/// through the plugin's `talaria_guide` tool, with no Talaria needed on that machine.
pub const MANUAL_FILE: &str = "hermes-plugin/talaria-artifacts/talaria_manual.json";

fn section(t: &Topic) -> String {
    format!("## {} ({})\n{}", t.title, t.id, t.body)
}

/// What an agent asks for: no topic gives what Talaria is and the list of topics, `all` the whole
/// manual. The plugin's `talaria_guide` answers the same way.
pub fn help(topic: Option<&str>) -> Result<String, String> {
    match topic.map(str::trim).filter(|t| !t.is_empty()) {
        None => {
            let about = self::topic("about").map_or("", |t| t.body);
            let list: Vec<String> = TOPICS
                .iter()
                .map(|t| format!("- {}: {}", t.id, t.title))
                .collect();
            Ok(format!(
                "# Talaria\n{about}\n\nTopics (ask for one by id, or all):\n{}",
                list.join("\n")
            ))
        }
        Some("all") => Ok(format!(
            "# Talaria manual\n\n{}",
            TOPICS.iter().map(section).collect::<Vec<_>>().join("\n\n")
        )),
        Some(id) => self::topic(id)
            .map(section)
            .ok_or_else(|| format!("No topic {id}. Ask without a topic for the list.")),
    }
}

/// The text of `MANUAL_FILE`.
pub fn manual_json() -> String {
    // Structs, not `json!`: a map's key order depends on serde_json features other crates turn on.
    #[derive(serde::Serialize)]
    struct Entry {
        id: &'static str,
        title: &'static str,
        body: &'static str,
    }
    #[derive(serde::Serialize)]
    struct Manual {
        about: &'static str,
        topics: Vec<Entry>,
    }
    let topics = TOPICS
        .iter()
        .map(|t| Entry {
            id: t.id,
            title: t.title,
            body: t.body,
        })
        .collect();
    let mut s = serde_json::to_string_pretty(&Manual {
        about: "Talaria's manual, written by talaria_core::guide; do not edit by hand.",
        topics,
    })
    .expect("json");
    s.push('\n');
    s
}

const ISSUES: &str = "https://github.com/Trimeego/talaria/issues/new";

/// A new issue with its text filled in, for the user to read and submit. Nothing is sent by opening it.
pub fn issue_url(title: &str, body: &str) -> String {
    let encode = |s: &str, max: usize| {
        let mut out = String::new();
        for b in s.chars().take(max).collect::<String>().bytes() {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                out.push(b as char);
            } else {
                out.push_str(&format!("%{b:02X}"));
            }
        }
        out
    };
    let body = format!(
        "{}\n\nTalaria {}",
        body.chars().take(2500).collect::<String>().trim(),
        env!("CARGO_PKG_VERSION")
    );
    format!(
        "{ISSUES}?title={}&body={}",
        encode(title.trim(), 150),
        encode(&body, 2600)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_have_their_own_ids_and_the_tour_ends_with_help() {
        for (i, t) in TOPICS.iter().enumerate() {
            assert!(TOPICS[..i].iter().all(|o| o.id != t.id), "{}", t.id);
        }
        assert_eq!(tour().last().unwrap().id, "help");
    }

    #[test]
    fn agents_get_an_index_a_topic_or_everything() {
        let index = help(None).unwrap();
        assert!(
            index.contains("Hermes Agent") && index.contains("- shortcuts: Keyboard shortcuts")
        );
        assert!(help(Some("editor")).unwrap().contains("Settings → Editor"));
        assert!(help(Some("all"))
            .unwrap()
            .contains("## Keyboard shortcuts (shortcuts)"));
        assert!(help(Some("nope")).is_err());
    }

    /// The plugin's copy is this text. `TALARIA_WRITE_MANUAL=1 cargo test -p talaria-core guide`
    /// writes it after a change.
    #[test]
    fn the_plugin_carries_this_manual() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(MANUAL_FILE);
        if std::env::var_os("TALARIA_WRITE_MANUAL").is_some() {
            std::fs::write(&path, manual_json()).unwrap();
        }
        let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            on_disk == manual_json(),
            "{MANUAL_FILE} is out of date: run TALARIA_WRITE_MANUAL=1 cargo test -p talaria-core guide"
        );
    }

    #[test]
    fn an_issue_is_only_an_address() {
        let u = issue_url("It's & broken", "line one\nline two");
        assert!(u.starts_with(ISSUES) && !u.contains(' ') && !u.contains('\n'));
        assert!(u.contains("title=It%27s%20%26%20broken&body=line%20one%0Aline%20two"));
        assert!(issue_url("x", &"é".repeat(9000)).len() < 20_000);
    }
}
