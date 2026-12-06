//! Talaria on another Mac (ADR 0020): when an SSH remote runs Talaria too, this Mac reaches that
//! Talaria's terminals through the remote's `peer.sock`, forwarded over the SSH control connection
//! Hermes already uses. The other Talaria speaks the phone's protocol ([`crate::phone`]), limited to
//! terminals; sessions keep coming from that Mac's Hermes.
//!
//! A remote terminal's ids carry its machine: block `talaria:<group>@<alias>`, pane `<pane>@<alias>`
//! (a host's ids never hold `@`), so nothing of this Mac's own terminal host is asked about one.
//! Nothing here is logged: titles and labels can hold a command line. gpui-free.

use std::collections::BTreeMap;

use serde_json::Value;
use talaria_rex::Terminal;

use crate::{
    projects::ProjectSummary,
    terminals::{TerminalActivity, Wait},
};

/// The socket's name in the other Mac's Talaria folder (`~/Library/Application Support/Talaria`).
pub const SOCKET: &str = "peer.sock";
/// That folder, under the remote user's home.
pub const FOLDER: &str = "Library/Application Support/Talaria";

/// A remote terminal or pane id: a host id and the machine it is on.
pub fn remote_id(id: &str, alias: &str) -> String {
    format!("{id}@{alias}")
}

/// The host id and machine of a remote id; None for one of this Mac's.
pub fn split_remote(id: &str) -> Option<(&str, &str)> {
    id.split_once('@')
        .filter(|(i, a)| !i.is_empty() && !a.is_empty())
}

/// The machine of a remote block or pane id.
pub fn machine_of(id: &str) -> Option<&str> {
    split_remote(id).map(|(_, a)| a)
}

/// Where the other Mac's socket is, from its user's home: None for a home ssh's `-L` cannot carry
/// (relative, or holding a `:` or a control character).
pub fn remote_socket(home: &str) -> Option<String> {
    let home = home.trim_end_matches('/');
    let plain = home.starts_with('/') && !home.contains(':') && !home.chars().any(char::is_control);
    plain.then(|| format!("{home}/{FOLDER}/{SOCKET}"))
}

/// Where SSH control connections (and this Mac's ends of their forwards) live: short, since a Unix
/// socket path must fit in 104 bytes.
pub fn control_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("talaria-ssh")
}

/// This Mac's end of the forward to `alias`'s Talaria: short and stable per alias.
pub fn local_socket(alias: &str) -> std::path::PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    alias.hash(&mut h);
    control_dir().join(format!("pr-{:016x}", h.finish()))
}

/// A fresh prefix for one connection's request ids (the other Talaria does each id once).
pub fn nonce() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("the system's random numbers");
    b.iter().map(|b| format!("{b:02x}")).collect()
}

/// How this Mac is doing at reaching one remote's Talaria.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Link {
    #[default]
    Connecting,
    Ready,
    /// No Talaria answers there (not running, too old), or the forward failed: why, in words.
    Away(String),
}

/// One terminal on the other Mac, as this Mac shows it.
#[derive(Debug, Clone)]
pub struct PeerTerminal {
    /// Ids already made remote ([`remote_id`]).
    pub terminal: Terminal,
    pub activity: TerminalActivity,
    /// The other Mac's project it belongs to, by Hermes's id, and the profile of that project.
    pub project: Option<String>,
    pub profile: String,
}

#[derive(Debug, Clone, Default)]
pub struct Peer {
    pub link: Link,
    pub terminals: Vec<PeerTerminal>,
    /// The remote user's home folder, once reached: where a terminal opened from Home starts.
    pub home: Option<String>,
}

/// Every remote's Talaria, by SSH alias.
#[derive(Debug, Clone, Default)]
pub struct Peers {
    pub by_alias: BTreeMap<String, Peer>,
}

impl Peers {
    /// The terminal with this remote block id.
    pub fn find(&self, block: &str) -> Option<&PeerTerminal> {
        let alias = machine_of(block)?;
        self.by_alias
            .get(alias)?
            .terminals
            .iter()
            .find(|t| t.terminal.block_id == block)
    }

    /// One remote profile's (`<profile>@<alias>`) terminals in one of its projects. `projects` are
    /// that profile's, as this Mac reads them from Hermes: a terminal goes to the one holding its
    /// folder (as on its own Mac, [`crate::terminals::assign`]), in whichever profile; else to the
    /// project the other Mac gave it, in the profile it named (its list may be older than Hermes's).
    pub fn in_project(
        &self,
        profile_key: &str,
        project_id: &str,
        projects: &[ProjectSummary],
    ) -> Vec<&PeerTerminal> {
        let (name, alias) = crate::machines::split(profile_key);
        // A terminal is the Mac's, not a profile's: the other Mac names the profile it showed.
        let mine: Vec<&PeerTerminal> = alias
            .and_then(|a| self.by_alias.get(a))
            .into_iter()
            .flat_map(|p| p.terminals.iter())
            .collect();
        let list = talaria_rex::Terminals {
            list: mine.iter().map(|t| t.terminal.clone()).collect(),
        };
        let owner = crate::terminals::assign(&list, projects, |_| None);
        mine.into_iter()
            .filter(|t| {
                let by_folder = t
                    .terminal
                    .cwd
                    .is_some()
                    .then(|| owner.get(&t.terminal.block_id))
                    .flatten()
                    .filter(|p| projects.iter().any(|x| x.id == **p && !x.is_home));
                match by_folder {
                    Some(p) => p == project_id,
                    None => t.profile == name && t.project.as_deref() == Some(project_id),
                }
            })
            .collect()
    }

    /// Every remote terminal with its panes, for the pane layouts.
    pub fn all(&self) -> impl Iterator<Item = &Terminal> {
        self.by_alias
            .values()
            .flat_map(|p| p.terminals.iter().map(|t| &t.terminal))
    }
}

/// The other Mac's terminals, from the lists its Talaria pushes (`{"push":"home","home":…}`).
pub fn parse_home(alias: &str, home: &Value) -> Vec<PeerTerminal> {
    let plain = |s: &str| {
        !s.is_empty()
            && s.len() <= 200
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c))
    };
    let text = |v: &Value| v.as_str().map(|s| s.chars().take(200).collect::<String>());
    home["terminals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let group = t["id"]
                .as_str()?
                .strip_prefix(talaria_rex::EMBEDDED_PREFIX)?;
            let panes: Vec<String> = t["panes"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .filter(|p| plain(p))
                .map(|p| remote_id(p, alias))
                .collect();
            if !plain(group) || panes.is_empty() {
                return None;
            }
            let block = format!(
                "{}{}",
                talaria_rex::EMBEDDED_PREFIX,
                remote_id(group, alias)
            );
            let mut term = Terminal::new(&block, SESSION);
            term.session_label = "Talaria".into();
            term.title = text(&t["label"])
                .filter(|l| !l.trim().is_empty())
                .or_else(|| text(&t["title"]))
                .unwrap_or_default();
            term.panes = panes;
            term.cwd = t["cwd"]
                .as_str()
                .filter(|c| {
                    c.starts_with('/') && c.len() <= 1024 && !c.chars().any(char::is_control)
                })
                .map(str::to_owned);
            let activity = match t["state"].as_str() {
                Some("needs") => TerminalActivity::NeedsYou(match t["why"].as_str() {
                    Some(w) if w.contains("ermission") => Some(Wait::Permission),
                    Some(w) if w.contains("uestion") => Some(Wait::Question),
                    _ => None,
                }),
                Some("failed") => TerminalActivity::Failed,
                Some("working") => TerminalActivity::Working,
                _ if t["new"] == true => TerminalActivity::Finished,
                _ => TerminalActivity::Idle,
            };
            Some(PeerTerminal {
                terminal: term,
                activity,
                project: t["project"].as_str().map(str::to_owned),
                profile: t["p"].as_str().unwrap_or_default().to_owned(),
            })
        })
        .collect()
}

/// The "session" remote terminals are in, for code that groups by Rex session.
pub const SESSION: &str = "talaria-peer";

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn remote_ids_carry_their_machine() {
        assert_eq!(remote_id("19a-2f-3", "me@lab"), "19a-2f-3@me@lab");
        assert_eq!(
            split_remote("19a-2f-3@me@lab"),
            Some(("19a-2f-3", "me@lab"))
        );
        assert_eq!(machine_of("talaria:19a-2f-3@lab"), Some("lab"));
        assert_eq!(split_remote("19a-2f-3"), None);
        assert_eq!(split_remote("@lab"), None);
    }

    #[test]
    fn only_a_plain_home_makes_a_socket_path() {
        assert_eq!(
            remote_socket("/Users/me/").as_deref(),
            Some("/Users/me/Library/Application Support/Talaria/peer.sock")
        );
        assert_eq!(remote_socket("Users/me"), None);
        assert_eq!(remote_socket("/Users/a:b"), None);
        assert_eq!(remote_socket("/Users/me\n/x"), None);
    }

    #[test]
    fn the_other_macs_terminals_get_remote_ids_and_their_projects() {
        let home = json!({ "terminals": [
            { "id": "talaria:19a-2f-3", "panes": ["19a-2f-3", "19a-2f-4"], "p": "default",
              "title": "zsh", "label": "Claude Code", "state": "needs", "why": "Needs permission",
              "project": "p_atlas" },
            { "id": "talaria:bad id", "panes": ["x"], "p": "default", "state": "idle" },
            { "id": "talaria:19b-2f-1", "panes": [], "p": "default", "state": "idle" },
            { "id": "talaria:19c-2f-1", "panes": ["19c-2f-1"], "p": "work", "title": "zsh",
              "state": "idle", "new": true },
            { "id": "talaria:19d-2f-1", "panes": ["19d-2f-1"], "p": "default", "title": "zsh",
              "state": "idle", "project": "__no_project__", "cwd": "/Users/me/kraft/src" },
        ]});
        let ts = parse_home("lab", &home);
        assert_eq!(ts.len(), 3);
        assert_eq!(ts[0].terminal.block_id, "talaria:19a-2f-3@lab");
        assert_eq!(ts[0].terminal.panes, ["19a-2f-3@lab", "19a-2f-4@lab"]);
        assert_eq!(ts[0].terminal.title, "Claude Code");
        assert_eq!(
            ts[0].activity,
            TerminalActivity::NeedsYou(Some(Wait::Permission))
        );
        assert_eq!(ts[1].activity, TerminalActivity::Finished);

        let peers = Peers {
            by_alias: [(
                "lab".to_owned(),
                Peer {
                    link: Link::Ready,
                    terminals: ts,
                    home: None,
                },
            )]
            .into(),
        };
        // Hermes here knows a project the other Mac's list has not caught up with.
        let kraft = ProjectSummary {
            id: "p_kraft".into(),
            name: "Kraft".into(),
            path: Some("/Users/me/kraft".into()),
            folders: vec!["/Users/me/kraft".into()],
            is_home: false,
            ..crate::projects::empty_home()
        };
        let projects = [kraft];
        let ids = |p: &str, project: &str| {
            peers
                .in_project(p, project, &projects)
                .into_iter()
                .map(|t| t.terminal.block_id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("default@lab", "p_atlas"), ["talaria:19a-2f-3@lab"]);
        assert_eq!(ids("default@lab", "p_kraft"), ["talaria:19d-2f-1@lab"]);
        assert_eq!(
            ids("work@lab", "p_kraft"),
            ["talaria:19d-2f-1@lab"],
            "by folder, whichever profile the other Mac had on screen"
        );
        assert!(ids("default@lab", "__no_project__").is_empty());
        assert!(ids("work@lab", "p_atlas").is_empty());
        assert!(ids("default@gpu", "p_atlas").is_empty());
        assert!(ids("default", "p_atlas").is_empty());
        assert!(peers.find("talaria:19a-2f-3@lab").is_some());
        assert!(peers.find("talaria:19a-2f-3").is_none());
    }
}
