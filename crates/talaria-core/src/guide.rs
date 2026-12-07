//! What Talaria says about itself, once: the tour walks through it, and `talaria mcp` gives the same
//! words to agents helping the user (ADR 0018).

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
        "Each project lists its sessions, terminals, scheduled runs and artifacts until you dismiss them. Click a project to go inside it. Its arrow folds it, and its ⋯ menu starts a session there or opens the folder in your editor."),
    step("sessions", "Talk to an agent", Spot::Main, None,
        "Press ⌘N for a new session, type what you want and press Return. The model's name under the session's title changes the model and how hard it thinks. Type / for commands. Drag pictures onto the session (or press Attach image) to send them with your message."),
    step("attention", "It tells you when it needs you", Spot::Sidebar, None,
        "A session or terminal waiting for your answer moves to Needs you at the top of the sidebar, and counts on the Dock icon. Green means it finished something you have not looked at."),
    step("terminals", "Terminals and Claude Code", Spot::Sidebar, None,
        "Inside a project, the terminal button opens a shell or Claude Code in its folder; inside Home it opens one in your home folder, for quick commands that belong to no project. ⌘-click a link to open it in your browser, or a file to open it: text in your editor (Settings → Editor), a PDF in Preview, anything else in the Finder. Terminals keep running when you quit Talaria, and stay listed until you end them."),
    step("layout", "Side by side", Spot::Layout, None,
        "The layout button puts a terminal beside or under the conversation. ⌘B hides the sidebar."),
    step("scheduled", "Work on a schedule", Spot::Main, Some(Panel::Scheduled),
        "A scheduled task runs a prompt at set times. Press + to make one, from a preset if you like. Its results wait in the Inbox and on the project's card."),
    step("artifacts", "Things agents make for you", Spot::Main, Some(Panel::Artifacts),
        "Ask a session for a page, a document or a dashboard and it opens here. Pin the ones you use often. Pages can be interactive: what you tick or change in one is saved for you and for the agents that update it. A page that asks to start a session asks you first; ⋯ → Activity lists what changed it and every session it started."),
    step("models", "Models", Spot::Main, Some(Panel::Models),
        "Nothing is offered until you tick it. Tick the models your sessions and scheduled tasks can pick from, and choose the one new sessions start with."),
    step("help", "When something is wrong", Spot::Settings, None,
        "⌘K finds any screen or session by name, and ⌘, opens Settings. Settings → Get started checks your setup and repairs what it can. The Help menu reports an issue. What's new, in the gear menu, lists what changed in each version. You can also just ask a session: with Talaria's helper turned on, it knows how the app works."),
    ask("providers", "Connecting a model provider",
        "Open Settings → Providers. Add key… stores an API key in Hermes, Sign in… uses an account, and Set up… runs Hermes's own setup in a terminal. Keys are typed there by the user, never given to an agent. A Claude subscription is set up from Settings → Get started."),
    ask("editor", "Choosing the editor",
        "Open Settings → Editor and give the editor's command, such as code or zed, or its full path. A project's ⋯ menu then opens its folder there."),
    ask("connection", "Talaria is not connected",
        "Talaria is a window onto Hermes Agent. Open Settings → Get started to see whether Hermes is installed and answering. If it stopped, press Retry. Talaria's own log is ~/Library/Logs/Talaria/talaria.log; it holds no prompts or keys."),
    ask("permissions", "macOS keeps asking for a permission",
        "Programs in Talaria's terminals use Talaria's permissions. After an update, terminals that were left running may make macOS ask again. If it keeps asking, end every terminal, wait half a minute, open a new one, and allow Talaria again in System Settings → Privacy & Security."),
    ask("remotes", "Sessions on another machine",
        "Open Settings → Machines and add an SSH host from your own SSH setup. Its profiles join the sidebar. Talaria installs nothing there. When Talaria is open on that machine too, its terminals show in the remote profile's projects, and the terminal button opens new ones there. A terminal has one size, set by the last screen that typed or clicked in it. Splits are made on the Mac a terminal runs on."),
    ask("phone", "Talaria on the phone",
        "Open Settings → Phone, turn on Available on the go and sign in to Tailscale, then scan the code with Talaria on the iPhone. The Mac must be on with Talaria open; it stays awake while plugged in. A terminal opened on the phone takes the phone's size until someone types or clicks in it on the Mac. Terminals opened in Rex can only be used there. Phones are removed on the same screen."),
    ask("command", "The talaria command",
        "Choose Install Command Line Tool… in the Talaria menu. Then talaria status shows what every session is doing, talaria open brings the app forward and talaria send sends a prompt."),
];

pub fn tour() -> Vec<&'static Topic> {
    TOPICS.iter().filter(|t| t.tour).collect()
}

pub fn topic(id: &str) -> Option<&'static Topic> {
    TOPICS.iter().find(|t| t.id == id)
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
    fn an_issue_is_only_an_address() {
        let u = issue_url("It's & broken", "line one\nline two");
        assert!(u.starts_with(ISSUES) && !u.contains(' ') && !u.contains('\n'));
        assert!(u.contains("title=It%27s%20%26%20broken&body=line%20one%0Aline%20two"));
        assert!(issue_url("x", &"é".repeat(9000)).len() < 20_000);
    }
}
