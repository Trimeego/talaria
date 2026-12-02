//! Machines: this Mac and SSH remotes (M3, ADR 0009). gpui-free.
//!
//! Every gateway connection is named by a key. A local profile's key is its name (`default`, `work`),
//! as before; a remote one's is `<profile>@<ssh alias>` (`default@lab`). Profile names never contain
//! `@`, so the first `@` splits them.

use std::path::Path;

use serde::{Deserialize, Serialize};
pub use talaria_gateway::ssh::SshHost;
use talaria_gateway::{ssh::is_plain_alias, supervisor::ConnState};

use crate::is_plain_profile_name;

/// What the sidebar calls this Mac.
pub const LOCAL_NAME: &str = "This Mac";

/// The key for `profile` on `machine` (an ssh alias; None is this Mac).
pub fn key(profile: &str, machine: Option<&str>) -> String {
    match machine {
        Some(m) => format!("{profile}@{m}"),
        None => profile.to_owned(),
    }
}

/// (profile, machine alias) for a key.
pub fn split(key: &str) -> (&str, Option<&str>) {
    match key.split_once('@') {
        Some((p, m)) => (p, Some(m)),
        None => (key, None),
    }
}

/// A key whose parts are a plain profile name and, for a remote, a plain ssh alias.
pub fn is_valid_key(key: &str) -> bool {
    let (p, m) = split(key);
    is_plain_profile_name(p) && m.is_none_or(is_plain_alias)
}

/// The remotes the user added, as Talaria saves them (its own file, never Hermes's).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Remotes {
    #[serde(default)]
    pub hosts: Vec<SshHost>,
}

impl Remotes {
    /// The saved list; a missing or unreadable file is an empty one, and unusable entries are dropped.
    pub fn load(path: &Path) -> Self {
        let mut r: Remotes = std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        r.hosts.retain(|h| h.problem().is_none());
        r
    }

    /// Written whole to a temporary file, then renamed over the old one; owner-only.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(tmp, path)
    }

    pub fn find(&self, alias: &str) -> Option<&SshHost> {
        self.hosts.iter().find(|h| h.alias == alias)
    }

    /// Adds `host`, or replaces the one with the same alias. Refuses an unusable one.
    pub fn upsert(&mut self, host: SshHost) -> Result<(), &'static str> {
        if let Some(p) = host.problem() {
            return Err(p);
        }
        if host.name.trim().is_empty() {
            return Err("Give the machine a name.");
        }
        match self.hosts.iter_mut().find(|h| h.alias == host.alias) {
            Some(h) => *h = host,
            None => self.hosts.push(host),
        }
        Ok(())
    }
}

/// The concrete `Host` names in an ssh config (wildcard patterns and negations left out), in order,
/// for suggesting what to add. `Include`d files are not followed.
pub fn ssh_config_hosts(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let mut words = line.split_whitespace();
        if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("host")) {
            continue;
        }
        for w in words {
            if w.starts_with('#') {
                break;
            }
            let concrete = !w.contains(['*', '?', '!']) && is_plain_alias(w);
            if concrete && !out.iter().any(|o| o == w) {
                out.push(w.to_owned());
            }
        }
    }
    out
}

/// A machine's connection, in words for the sidebar and the Machines screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Health {
    /// Not connected yet, and not trying (a remote without auto-connect).
    Idle,
    Connecting,
    Connected,
    /// Trying again; the reason when one is known.
    Retrying(Option<String>),
    /// Stopped until the user acts; Hermes's or ssh's message.
    Failed(String),
}

impl Health {
    pub fn from_conn(c: Option<&ConnState>) -> Self {
        match c {
            None => Health::Idle,
            Some(ConnState::Connecting { .. }) => Health::Connecting,
            Some(ConnState::Connected { .. }) => Health::Connected,
            Some(ConnState::Reconnecting { reason, .. }) => Health::Retrying(reason.clone()),
            Some(ConnState::Failed { message }) => Health::Failed(message.clone()),
        }
    }

    /// The best of several connections on one machine: any connected one means it is reachable.
    pub fn best(all: impl IntoIterator<Item = Health>) -> Health {
        all.into_iter()
            .min_by_key(|h| match h {
                Health::Connected => 0,
                Health::Connecting => 1,
                Health::Retrying(_) => 2,
                Health::Failed(_) => 3,
                Health::Idle => 4,
            })
            .unwrap_or(Health::Idle)
    }

    pub fn label(&self) -> String {
        match self {
            Health::Idle => "Not connected".into(),
            Health::Connecting => "Connecting…".into(),
            Health::Connected => "Connected".into(),
            Health::Retrying(Some(r)) => format!("{r} Retrying…"),
            Health::Retrying(None) => "Reconnecting…".into(),
            Health::Failed(m) => m.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_name_a_profile_on_a_machine() {
        assert_eq!(key("work", None), "work");
        assert_eq!(key("default", Some("me@lab")), "default@me@lab");
        assert_eq!(split("default@me@lab"), ("default", Some("me@lab")));
        assert_eq!(split("work"), ("work", None));
        assert!(is_valid_key("default@lab") && is_valid_key("work"));
        assert!(!is_valid_key("default@-oProxyCommand=x") && !is_valid_key("a b@lab"));
    }

    #[test]
    fn ssh_config_suggests_concrete_hosts_only() {
        let cfg = "Host *\n  ServerAliveInterval 30\nHost polar lab # boxes\nhost common-non-prod\nHost *.corp !bad gpu?\nMatch host x\nHost lab\n";
        assert_eq!(ssh_config_hosts(cfg), ["polar", "lab", "common-non-prod"]);
    }

    #[test]
    fn remotes_round_trip_and_refuse_unsafe_entries() {
        let dir = std::env::temp_dir().join(format!("talaria-remotes-{}", std::process::id()));
        let path = dir.join("remotes.json");
        let mut r = Remotes::default();
        let host = SshHost {
            name: "Lab box".into(),
            alias: "lab".into(),
            hermes: Some("~/.local/bin/hermes".into()),
            hermes_home: None,
            auto_connect: true,
        };
        r.upsert(host.clone()).unwrap();
        r.upsert(SshHost {
            name: "Lab".into(),
            ..host.clone()
        })
        .unwrap();
        assert_eq!(r.hosts.len(), 1, "same alias replaces");
        assert!(r
            .upsert(SshHost {
                alias: "-x".into(),
                ..host.clone()
            })
            .is_err());
        assert!(r
            .upsert(SshHost {
                name: " ".into(),
                alias: "other".into(),
                ..host
            })
            .is_err());
        r.save(&path).unwrap();
        assert_eq!(Remotes::load(&path), r);
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        std::fs::write(&path, r#"{"hosts":[{"name":"x","alias":"a;b"}]}"#).unwrap();
        assert!(
            Remotes::load(&path).hosts.is_empty(),
            "a hand-edited unsafe alias is dropped"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn health_prefers_any_live_connection() {
        let h = Health::best([Health::Failed("x".into()), Health::Connected, Health::Idle]);
        assert_eq!(h, Health::Connected);
        assert_eq!(Health::best([]), Health::Idle);
        assert_eq!(
            Health::Retrying(Some("Lab cannot be reached over SSH right now.".into())).label(),
            "Lab cannot be reached over SSH right now. Retrying…"
        );
    }
}
