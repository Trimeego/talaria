//! The management screens beside the conversation: scheduled tasks and their Inbox, skills, toolsets
//! and MCP servers. What the gateway returned, per profile, plus what is in flight. gpui-free.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use talaria_protocol::types::{
    CronJobRow, McpRuntimeStatus, McpServerRuntimeRow, McpServerSummary, ToolsetRow,
};

use crate::app::SessionRow;

/// Which screen replaces the conversation. `None` in [`Manage::panel`] is the conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Panel {
    /// Every slash command, by category (what `/help` opens).
    Commands,
    /// This Mac and the SSH remotes (M3).
    Machines,
    Scheduled,
    Inbox,
    Skills,
    Tools,
    Mcp,
    /// Icons for models and model families (the app's, not a profile's).
    ModelIcons,
}

impl Panel {
    /// Every screen, as the palette lists them.
    pub const ALL: [Panel; 8] = [
        Panel::Inbox,
        Panel::Scheduled,
        Panel::Skills,
        Panel::Tools,
        Panel::Mcp,
        Panel::Machines,
        Panel::ModelIcons,
        Panel::Commands,
    ];

    /// The screens listed under the sidebar (Commands is reached by `/help` and the palette).
    pub const NAV: [Panel; 6] = [
        Panel::Inbox,
        Panel::Scheduled,
        Panel::Skills,
        Panel::Tools,
        Panel::Mcp,
        Panel::Machines,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Panel::Scheduled => "Scheduled tasks",
            Panel::Inbox => "Inbox",
            Panel::Skills => "Skills",
            Panel::Tools => "Tools",
            Panel::Mcp => "MCP servers",
            Panel::Commands => "Commands",
            Panel::Machines => "Machines",
            Panel::ModelIcons => "Model icons",
        }
    }
}

/// Something fetched from the gateway.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Load<T> {
    #[default]
    Idle,
    Loading,
    Ready(T),
    Failed(String),
}

impl<T> Load<T> {
    pub fn ready(&self) -> Option<&T> {
        match self {
            Load::Ready(t) => Some(t),
            _ => None,
        }
    }

    /// Loading again keeps what is on screen; only an empty screen shows "Loading".
    pub fn reloading(&mut self) {
        if !matches!(self, Load::Ready(_)) {
            *self = Load::Loading;
        }
    }
}

/// A configured MCP server and, when the gateway has seen it run, its runtime state.
#[derive(Debug, Clone)]
pub struct McpServer {
    pub summary: McpServerSummary,
    pub runtime: Option<McpServerRuntimeRow>,
}

impl McpServer {
    /// The plain-word state: "Connected · 12 tools", "Failed", "Not started".
    pub fn state(&self) -> String {
        let Some(r) = &self.runtime else {
            return if self.summary.enabled {
                "Not started".into()
            } else {
                "Off".into()
            };
        };
        let word = match r.status {
            McpRuntimeStatus::Connected => "Connected",
            McpRuntimeStatus::Connecting => "Connecting",
            McpRuntimeStatus::Failed => "Failed",
            McpRuntimeStatus::Disabled => "Off",
            McpRuntimeStatus::Lazy => "Starts when used",
            McpRuntimeStatus::Configured => "Configured",
        };
        let mut s = word.to_owned();
        if r.needs_auth {
            s.push_str(" · needs sign-in");
        }
        if r.connected && r.tools > 0 {
            s.push_str(&format!(" · {} tools", r.tools));
        }
        s
    }
}

#[derive(Debug, Clone, Default)]
pub struct Manage {
    pub panel: Option<Panel>,
    pub cron: Load<Vec<CronJobRow>>,
    pub skills: Load<Vec<(String, Vec<String>)>>,
    pub toolsets: Load<Vec<ToolsetRow>>,
    pub mcp: Load<Vec<McpServer>>,
    pub commands: Load<Commands>,
    /// Rows with a request in flight, by key ("cron:<id>", "toolset:<name>", "mcp:<name>").
    pub busy: BTreeSet<String>,
    /// A line of outcome under a row (an MCP test result, a refused change), by the same key.
    pub notes: BTreeMap<String, String>,
    /// The Inbox's previous "seen" time while the Inbox is open, so runs that were new on arrival keep
    /// their marker for the visit.
    pub inbox_prev: Option<f64>,
}

/// `commands.catalog`, as Talaria can use it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Commands {
    /// Category name, then (command with its usage, description) pairs.
    pub categories: Vec<(String, Vec<(String, String)>)>,
    pub skill_count: usize,
}

/// Categories that are about the terminal itself, not the conversation.
const TERMINAL_CATEGORIES: &[&str] = &["Exit", "TUI"];

/// `commands.catalog`: categories in the gateway's order, without terminal-only commands.
pub fn commands_from(v: &Value) -> Commands {
    let categories = v
        .get("categories")
        .and_then(Value::as_array)
        .map(|cats| {
            cats.iter()
                .filter_map(|c| {
                    let name = c.get("name")?.as_str()?.to_owned();
                    if TERMINAL_CATEGORIES.contains(&name.as_str()) {
                        return None;
                    }
                    let pairs: Vec<(String, String)> = c
                        .get("pairs")?
                        .as_array()?
                        .iter()
                        .filter_map(|p| {
                            let cmd = p.get(0)?.as_str()?.to_owned();
                            let desc = p.get(1).and_then(Value::as_str).unwrap_or("").to_owned();
                            let bare = cmd.trim_start_matches('/');
                            let name = bare.split_whitespace().next().unwrap_or(bare);
                            talaria_gateway::slash::not_in_talaria(name)
                                .is_none()
                                .then_some((cmd, desc))
                        })
                        .collect();
                    (!pairs.is_empty()).then_some((name, pairs))
                })
                .collect()
        })
        .unwrap_or_default();
    Commands {
        categories,
        skill_count: v.get("skill_count").and_then(Value::as_u64).unwrap_or(0) as usize,
    }
}

/// `skills.manage list`: categories in name order, skills sorted within each.
pub fn skills_from(v: &Value) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = v
        .get("skills")
        .and_then(Value::as_object)
        .map(|o| {
            o.iter()
                .map(|(cat, names)| {
                    let mut n: Vec<String> = names
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(str::to_owned))
                                .collect()
                        })
                        .unwrap_or_default();
                    n.sort();
                    (cat.clone(), n)
                })
                .filter(|(_, n)| !n.is_empty())
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// `cron.manage list`: jobs, or the tool's error.
pub fn cron_from(v: &Value) -> Result<Vec<CronJobRow>, String> {
    if let Some(e) = v.get("error").and_then(Value::as_str) {
        return Err(e.to_owned());
    }
    let mut jobs: Vec<CronJobRow> = v
        .get("jobs")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|e| format!("unexpected job list: {e}"))?
        .unwrap_or_default();
    jobs.sort_by(|a, b| {
        (!a.enabled, a.name.to_lowercase()).cmp(&(!b.enabled, b.name.to_lowercase()))
    });
    Ok(jobs)
}

/// `tools.list` (or `toolsets.list`): toolsets, enabled first, then by name.
pub fn toolsets_from(v: &Value) -> Result<Vec<ToolsetRow>, String> {
    let mut rows: Vec<ToolsetRow> =
        serde_json::from_value(v.get("toolsets").cloned().unwrap_or(Value::Array(vec![])))
            .map_err(|e| format!("unexpected toolset list: {e}"))?;
    rows.sort_by(|a, b| (!a.enabled, &a.name).cmp(&(!b.enabled, &b.name)));
    Ok(rows)
}

/// `mcp.servers.list` joined with `mcp.servers.status` by name.
pub fn mcp_from(list: &Value, status: Option<&Value>) -> Result<Vec<McpServer>, String> {
    let summaries: Vec<McpServerSummary> =
        serde_json::from_value(list.get("servers").cloned().unwrap_or(Value::Array(vec![])))
            .map_err(|e| format!("unexpected server list: {e}"))?;
    let runtime: Vec<McpServerRuntimeRow> = status
        .and_then(|s| s.get("servers").cloned())
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    let mut out: Vec<McpServer> = summaries
        .into_iter()
        .map(|summary| {
            let runtime = runtime.iter().find(|r| r.name == summary.name).cloned();
            McpServer { summary, runtime }
        })
        .collect();
    out.sort_by(|a, b| a.summary.name.cmp(&b.summary.name));
    Ok(out)
}

/// A job's state in plain words.
pub fn job_state(j: &CronJobRow) -> String {
    if !j.enabled {
        return "Paused".into();
    }
    let failed = j.last_error.is_some()
        || j.last_fire_error.is_some()
        || j.last_status
            .as_deref()
            .is_some_and(|s| s != "ok" && s != "success");
    if failed {
        return "Last run failed".into();
    }
    match j.state.as_deref() {
        Some("running") => "Running".into(),
        _ => "Scheduled".into(),
    }
}

/// "2026-12-02 09:26" from an RFC 3339 time, or the input when it is not one.
pub fn short_time(iso: &str) -> String {
    match (iso.get(..10), iso.get(11..16)) {
        (Some(d), Some(t)) if iso.as_bytes().get(10) == Some(&b'T') => format!("{d} {t}"),
        _ => iso.to_owned(),
    }
}

/// Scheduled-task runs, newest first, each with whether it arrived after `seen`.
pub fn inbox(rows: &[SessionRow], seen: Option<f64>) -> Vec<(SessionRow, bool)> {
    let mut out: Vec<(SessionRow, bool)> = rows
        .iter()
        .map(|r| {
            let new = matches!((r.last_active_at, seen), (Some(a), Some(s)) if a > s);
            (r.clone(), new)
        })
        .collect();
    out.sort_by(|a, b| {
        b.0.last_active_at
            .unwrap_or(0.0)
            .total_cmp(&a.0.last_active_at.unwrap_or(0.0))
    });
    out
}

/// The newest run's time: what "seen" becomes when the Inbox is looked at.
pub fn newest(rows: &[SessionRow]) -> Option<f64> {
    rows.iter()
        .filter_map(|r| r.last_active_at)
        .max_by(f64::total_cmp)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Value {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../talaria-gateway/tests/fixtures/live")
            .join(name);
        serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
    }

    #[test]
    fn real_gateway_answers_parse() {
        let skills = skills_from(&fixture("skills_list.json"));
        assert!(skills.len() >= 5);
        assert!(skills.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(skills
            .iter()
            .any(|(_, n)| n.contains(&"apple-notes".to_owned())));

        let jobs = cron_from(&fixture("cron_list.json")).unwrap();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].name, "talaria probe");
        assert_eq!(job_state(&jobs[0]), "Scheduled");
        let paused: CronJobRow =
            serde_json::from_value(fixture("cron_pause.json")["job"].clone()).unwrap();
        assert_eq!(job_state(&paused), "Paused");
        assert!(jobs[0].next_run_at.is_some());
        assert_eq!(
            short_time("2026-12-02T09:26:43.552046-05:00"),
            "2026-12-02 09:26"
        );
        assert_eq!(short_time("tomorrow"), "tomorrow");

        let ts = toolsets_from(&fixture("tools_list.json")).unwrap();
        assert!(ts.len() > 20);
        let first_off = ts.iter().position(|t| !t.enabled).unwrap();
        assert!(ts[..first_off].iter().all(|t| t.enabled), "enabled first");

        let mcp = mcp_from(
            &fixture("mcp_servers_list.json"),
            Some(&fixture("mcp_servers_status.json")),
        )
        .unwrap();
        assert!(mcp.is_empty());
        assert_eq!(
            cron_from(&serde_json::json!({ "error": "no store" })).unwrap_err(),
            "no store"
        );
    }

    #[test]
    fn the_command_catalog_drops_terminal_only_commands() {
        let c = commands_from(&fixture("commands_catalog.json"));
        let names: Vec<&str> = c.categories.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"Session") && !names.contains(&"Exit") && !names.contains(&"TUI"));
        let all: Vec<&str> = c
            .categories
            .iter()
            .flat_map(|(_, p)| p.iter().map(|(cmd, _)| cmd.as_str()))
            .collect();
        assert!(all.contains(&"/new"));
        assert!(!all.contains(&"/clear"), "terminal-only");
        assert!(c.skill_count > 10);
    }

    #[test]
    fn mcp_state_reads_in_plain_words() {
        let list = serde_json::json!({ "servers": [
            { "name": "gh", "transport": "http", "args": [], "env": [], "enabled": true, "source": "config" },
            { "name": "fs", "transport": "stdio", "args": [], "env": [], "enabled": true, "source": "config" }
        ]});
        let status = serde_json::json!({ "checked_at": 1, "servers": [
            { "name": "gh", "transport": "http", "tools": 12, "connected": true, "disabled": false,
              "status": "connected", "source": "config", "needs_auth": false }
        ]});
        let m = mcp_from(&list, Some(&status)).unwrap();
        assert_eq!(m[0].summary.name, "fs");
        assert_eq!(m[0].state(), "Not started");
        assert_eq!(m[1].state(), "Connected · 12 tools");
    }

    #[test]
    fn inbox_marks_runs_after_the_last_look_and_sorts_newest_first() {
        let row = |id: &str, at: f64| SessionRow {
            session_id: id.into(),
            title: id.into(),
            preview: None,
            last_reply: None,
            model: None,
            cwd: None,
            running: false,
            pinned: false,
            last_active_at: Some(at),
            message_count: 2,
            source: Some("cron".into()),
        };
        let rows = [row("old", 10.0), row("new", 30.0), row("mid", 20.0)];
        let i = inbox(&rows, Some(15.0));
        let ids: Vec<_> = i.iter().map(|(r, n)| (r.session_id.as_str(), *n)).collect();
        assert_eq!(ids, [("new", true), ("mid", true), ("old", false)]);
        assert_eq!(newest(&rows), Some(30.0));
        assert!(inbox(&rows, None).iter().all(|(_, n)| !n));
    }
}
