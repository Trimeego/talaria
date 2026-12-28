//! The management screens beside the conversation: scheduled tasks and their Inbox, skills, toolsets
//! and MCP servers. What the gateway returned, per profile, plus what is in flight. gpui-free.

use std::collections::{BTreeMap, BTreeSet};

pub use crate::cron_tasks::Task;
use serde_json::Value;
use talaria_protocol::types::{
    McpRuntimeStatus, McpServerRuntimeRow, McpServerSummary, ToolsetRow,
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
    /// Model providers: API keys, sign-ins and endpoints (a profile's).
    Providers,
    /// Tokens and cost over a period, by day, model, background task and tool (a profile's).
    Usage,
    /// Pages, documents and dashboards sessions made (ADR 0016; a profile's, from its plugin).
    Artifacts,
    /// The desk display that shows how agents are doing (ADR 0017; the app's, not a profile's).
    Buddy,
    /// Paired phones, and whether they can connect (ADR 0019; the app's, not a profile's).
    Phone,
    /// Talking with agents (ADR 0023).
    Voice,
    /// The code editor projects open in (the app's, not a profile's).
    Editor,
    /// Commands that renew the user's credentials, which agents can ask for (ADR 0022; the app's).
    Signin,
    /// Which models sessions may pick, and the default (a profile's).
    Models,
    /// Get started: the setup checklist (ADR 0018).
    Setup,
    /// Appearance, terminals and the command (the app's, not a profile's).
    General,
    /// The change log (`CHANGELOG.md`).
    WhatsNew,
}

impl Panel {
    /// Every screen, as the palette lists them.
    pub const ALL: [Panel; 20] = [
        Panel::Inbox,
        Panel::Artifacts,
        Panel::Usage,
        Panel::Scheduled,
        Panel::Skills,
        Panel::Tools,
        Panel::Mcp,
        Panel::Providers,
        Panel::Models,
        Panel::Machines,
        Panel::ModelIcons,
        Panel::Phone,
        Panel::Voice,
        Panel::Buddy,
        Panel::Editor,
        Panel::Signin,
        Panel::Setup,
        Panel::General,
        Panel::WhatsNew,
        Panel::Commands,
    ];

    /// The screens the title bar's menu lists: work to look at, not settings.
    pub const MENU: [Panel; 5] = [
        Panel::Inbox,
        Panel::Scheduled,
        Panel::Artifacts,
        Panel::Usage,
        Panel::WhatsNew,
    ];

    /// The sections of Settings, under their headings.
    pub const SETTINGS: [(&'static str, &'static [Panel]); 2] = [
        (
            "Talaria",
            &[
                Panel::Setup,
                Panel::General,
                Panel::Phone,
                Panel::Voice,
                Panel::Editor,
                Panel::Signin,
                Panel::ModelIcons,
                Panel::Buddy,
            ],
        ),
        (
            "Agents",
            &[
                Panel::Models,
                Panel::Providers,
                Panel::Skills,
                Panel::Tools,
                Panel::Mcp,
                Panel::Machines,
            ],
        ),
    ];

    pub fn is_setting(self) -> bool {
        Panel::SETTINGS.iter().any(|(_, ps)| ps.contains(&self))
    }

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
            Panel::Providers => "Providers",
            Panel::Usage => "Usage",
            Panel::Artifacts => "Artifacts",
            Panel::Buddy => "ESP Buddy",
            Panel::Phone => "Phone",
            Panel::Voice => "Voice",
            Panel::Editor => "Editor",
            Panel::Signin => "Sign-in helpers",
            Panel::Models => "Models",
            Panel::Setup => "Get started",
            Panel::General => "General",
            Panel::WhatsNew => "What's new",
        }
    }

    /// The screen's name as `talaria mcp` gives it ("get-started").
    pub fn slug(self) -> String {
        self.label()
            .to_lowercase()
            .replace(' ', "-")
            .replace('\'', "")
    }

    pub fn from_slug(slug: &str) -> Option<Panel> {
        Panel::ALL.into_iter().find(|p| p.slug() == slug)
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
    pub cron: Load<Vec<Task>>,
    pub skills: Load<Vec<(String, Vec<String>)>>,
    pub toolsets: Load<Vec<ToolsetRow>>,
    pub mcp: Load<Vec<McpServer>>,
    pub commands: Load<Commands>,
    pub providers: Load<Vec<Provider>>,
    /// The provider in use (its name; empty for none) when Hermes's setup was last opened from the
    /// Providers screen: `hermes model` saves what it sets up as the profile's default, so the screen
    /// says when that changed.
    pub default_before_setup: Option<String>,
    /// Rows with a request in flight, by key ("cron:<id>", "toolset:<name>", "mcp:<name>").
    pub busy: BTreeSet<String>,
    /// A line of outcome under a row (an MCP test result, a refused change), by the same key.
    pub notes: BTreeMap<String, String>,
    /// A line of good news under a row (a task started or finished running), by the same key.
    pub info: BTreeMap<String, String>,
    /// The conversation of a task's run just finished by hand, by the same key ("cron:<id>"): its
    /// row links to it.
    pub ran: BTreeMap<String, String>,
    /// The models a scheduled task can pin, from `model.options`.
    pub cron_models: Option<crate::app::ModelOptions>,
    /// The Claude subscription's setup (Get started).
    pub claude: crate::onboarding::Claude,
    /// The `talaria` command is linked (None until looked at).
    pub cli_installed: Option<bool>,
    /// A default model Hermes wants confirmed first: provider, model and why.
    pub confirm_default: Option<(String, String, String)>,
    /// The Inbox's previous "seen" time while the Inbox is open, so runs that were new on arrival keep
    /// their marker for the visit.
    pub inbox_prev: Option<f64>,
    /// Each provider's sign-in flow from Hermes's account catalog (`GET /api/providers/oauth`):
    /// "device_code" signs in inside Talaria; "external" needs Hermes's own command.
    pub sign_in_flows: BTreeMap<String, String>,
    /// A sign-in in progress inside Talaria (ADR 0014): the code to enter and the page to enter it on.
    pub sign_in: Option<SignIn>,
    /// The profile's custom endpoints (`GET /api/providers/custom-endpoints`).
    pub endpoints: Load<Vec<crate::custom_endpoints::Endpoint>>,
    /// What the endpoint form's last Check found.
    pub endpoint_check: Option<crate::custom_endpoints::Check>,
    /// Set when the endpoint form's save went through, so the form closes.
    pub endpoint_saved: bool,
    /// Hermes's MCP catalog (`GET /api/mcp/catalog`).
    pub mcp_catalog: Load<Vec<crate::mcp_catalog::Entry>>,
    /// Usage over the chosen period (`usage_days`; 30 when unset).
    pub usage: Load<crate::usage::Usage>,
    pub usage_days: Option<u32>,
}

/// A device-code sign-in in progress. The code is short-lived but still never logged.
#[derive(Clone, PartialEq)]
pub struct SignIn {
    pub slug: String,
    pub name: String,
    pub session_id: String,
    pub user_code: String,
    /// Always `https://`.
    pub url: String,
    /// Set when it ended without signing in.
    pub error: Option<String>,
}

impl std::fmt::Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignIn")
            .field("slug", &self.slug)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// Provider id → flow, from `GET /api/providers/oauth`.
pub fn sign_in_flows(v: &Value) -> BTreeMap<String, String> {
    v.get("providers")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    Some((
                        r.get("id")?.as_str()?.to_owned(),
                        r.get("flow")?.as_str()?.to_owned(),
                    ))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What `POST /api/providers/oauth/{id}/start` answered, as a sign-in to show.
pub fn sign_in_from(v: &Value, slug: &str, name: &str) -> Result<SignIn, String> {
    let s = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    let (session_id, user_code, url) = (s("session_id"), s("user_code"), s("verification_url"));
    if session_id.is_empty() || user_code.is_empty() || !url.starts_with("https://") {
        return Err(format!("{name} did not give a code to sign in with."));
    }
    Ok(SignIn {
        slug: slug.to_owned(),
        name: name.to_owned(),
        session_id,
        user_code,
        url,
        error: None,
    })
}

/// Where a sign-in stands, from `GET …/poll/{session}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignInPoll {
    Pending,
    Approved,
    Ended(String),
}

pub fn sign_in_poll(v: &Value, name: &str) -> SignInPoll {
    let status = v.get("status").and_then(Value::as_str).unwrap_or_default();
    let message = v
        .get("error_message")
        .and_then(Value::as_str)
        .filter(|m| !m.trim().is_empty())
        .map(|m| m.chars().take(300).collect::<String>());
    match status {
        "pending" => SignInPoll::Pending,
        "approved" => SignInPoll::Approved,
        "expired" => SignInPoll::Ended("The code expired before it was entered. Try again.".into()),
        "cancelled" => SignInPoll::Ended("Sign-in cancelled.".into()),
        _ => SignInPoll::Ended(message.unwrap_or_else(|| format!("{name} did not sign in."))),
    }
}

/// One model provider from `model.options` (with the unconfigured ones).
#[derive(Debug, Clone, PartialEq)]
pub struct Provider {
    pub slug: String,
    pub name: String,
    /// Hermes's `auth_type`: "api_key", "oauth_device_code", "oauth_external", "aws_sdk", …; empty
    /// for an endpoint the user defined.
    pub auth: String,
    pub connected: bool,
    /// The profile's model comes from it.
    pub current: bool,
    pub user_defined: bool,
    pub api_url: Option<String>,
    pub models: usize,
}

/// How a provider gets connected from Talaria.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// An API key typed into Talaria (`model.save_key`).
    Key,
    /// A browser sign-in, run in a terminal (`hermes auth add <slug>`).
    SignIn,
    /// Hermes's own guided setup in a terminal (`hermes model`): AWS, Vertex, anything else.
    Guided,
}

/// Hermes's id for models it runs on this Mac (`providers.LLAMACPP_PROVIDER_ID`).
pub const LOCAL_SLUG: &str = "llamacpp";

impl Provider {
    /// Stands for an endpoint not yet defined: its setup is Hermes's own (`hermes model`, then
    /// Custom endpoint), since the gateway has no call that writes one.
    pub fn new_custom() -> Provider {
        Provider {
            slug: "custom".into(),
            name: "a custom endpoint".into(),
            auth: String::new(),
            connected: false,
            current: false,
            user_defined: true,
            api_url: None,
            models: 0,
        }
    }

    /// Stands for a model run on this Mac by Hermes's own engine (llama.cpp): `hermes model`, then
    /// Local, picks a model that fits, installs the engine, downloads it and starts it.
    pub fn new_local() -> Provider {
        Provider {
            slug: LOCAL_SLUG.into(),
            name: "a local model".into(),
            user_defined: false,
            ..Provider::new_custom()
        }
    }

    /// Hermes's own local engine.
    pub fn is_local(&self) -> bool {
        self.slug == LOCAL_SLUG
    }

    pub fn setup(&self) -> Setup {
        match self.auth.as_str() {
            "api_key" => Setup::Key,
            a if a.starts_with("oauth") => Setup::SignIn,
            _ => Setup::Guided,
        }
    }

    /// The plain-word kind of sign-in, for the row.
    pub fn kind(&self) -> &'static str {
        if self.user_defined {
            return "Custom endpoint";
        }
        if self.is_local() {
            return "On this Mac";
        }
        match self.setup() {
            Setup::Key => "API key",
            Setup::SignIn => "Account sign-in",
            Setup::Guided => match self.auth.as_str() {
                // Hermes lists Bedrock without an auth type.
                _ if self.slug == "bedrock" => "AWS credentials",
                "aws_sdk" => "AWS credentials",
                "vertex" => "Google Cloud",
                _ => "Guided setup",
            },
        }
    }
}

/// `model.options` with `include_unconfigured`: providers, connected ones first, then by name. Bedrock-style
/// rows Hermes reports without an `auth_type` keep an empty one.
pub fn providers_from(v: &Value) -> Result<Vec<Provider>, String> {
    let rows = v
        .get("providers")
        .and_then(Value::as_array)
        .ok_or("Hermes did not list providers.")?;
    let s = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(str::to_owned);
    let b = |r: &Value, k: &str| r.get(k).and_then(Value::as_bool).unwrap_or(false);
    let mut out: Vec<Provider> = rows
        .iter()
        .filter_map(|r| {
            let slug = s(r, "slug").filter(|x| !x.is_empty())?;
            Some(Provider {
                name: s(r, "name")
                    .filter(|x| !x.is_empty())
                    .unwrap_or(slug.clone()),
                auth: s(r, "auth_type").unwrap_or_default(),
                connected: b(r, "authenticated"),
                current: b(r, "is_current"),
                user_defined: b(r, "is_user_defined"),
                api_url: s(r, "api_url").filter(|x| !x.is_empty()),
                models: r
                    .get("total_models")
                    .and_then(Value::as_u64)
                    .unwrap_or_else(|| {
                        r.get("models")
                            .and_then(Value::as_array)
                            .map_or(0, |m| m.len() as u64)
                    }) as usize,
                slug,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.connected
            .cmp(&a.connected)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(out)
}

/// When Hermes's setup changed the profile's default provider: a sentence saying from what to what.
pub fn default_change_note(before: &str, providers: &[Provider]) -> Option<String> {
    let now = providers
        .iter()
        .find(|p| p.current)
        .map(|p| p.name.as_str())
        .unwrap_or("");
    if now == before {
        return None;
    }
    let now = if now.is_empty() { "no provider" } else { now };
    Some(if before.is_empty() {
        format!("Hermes's setup made {now} this profile's default.")
    } else {
        format!("Hermes's setup changed this profile's default from {before} to {now}. New chats, and scheduled jobs that use the default, now use {now}. To go back, run the setup again and pick {before}.")
    })
}

/// The command a terminal runs to connect `p` for `profile`, or None when a name is not plain enough to
/// type into a shell. `default` is Hermes's own profile and needs no flag.
pub fn setup_command(profile: &str, p: &Provider) -> Option<String> {
    let plain = |x: &str| {
        !x.is_empty()
            && x.len() <= 64
            && x.bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
            && !x.starts_with('-')
    };
    // The slug is typed only for a sign-in; `hermes model` asks for the provider itself.
    if !plain(profile) || (p.setup() == Setup::SignIn && !plain(&p.slug)) {
        return None;
    }
    let flag = if profile == "default" {
        String::new()
    } else {
        format!(" --profile {profile}")
    };
    Some(match p.setup() {
        Setup::SignIn => format!("hermes{flag} auth add {}", p.slug),
        Setup::Key | Setup::Guided => format!("hermes{flag} model"),
    })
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
mod sign_in_tests {
    use super::*;

    #[test]
    fn every_screen_has_one_place() {
        for p in Panel::ALL {
            let places = usize::from(Panel::MENU.contains(&p)) + usize::from(p.is_setting());
            // Commands is `/help` and the palette's.
            assert_eq!(places, usize::from(p != Panel::Commands), "{p:?}");
            assert_eq!(Panel::from_slug(&p.slug()), Some(p));
        }
    }

    use serde_json::json;

    #[test]
    fn a_device_sign_in_is_read_and_followed() {
        let flows = sign_in_flows(&json!({ "providers": [
            { "id": "nous", "flow": "device_code" }, { "id": "anthropic", "flow": "external" } ] }));
        assert_eq!(flows.get("nous").map(String::as_str), Some("device_code"));
        assert_eq!(flows.get("anthropic").map(String::as_str), Some("external"));
        let s = sign_in_from(
            &json!({ "session_id": "s1", "user_code": "ABCD-1234", "verification_url": "https://example.com/device" }),
            "nous",
            "Nous",
        )
        .unwrap();
        assert_eq!(s.user_code, "ABCD-1234");
        assert!(
            !format!("{s:?}").contains("ABCD"),
            "the code is never in Debug"
        );
        let bad = json!({ "session_id": "s1", "user_code": "X", "verification_url": "javascript:alert(1)" });
        assert!(sign_in_from(&bad, "nous", "Nous").is_err());
        assert_eq!(
            sign_in_poll(&json!({ "status": "pending" }), "Nous"),
            SignInPoll::Pending
        );
        assert_eq!(
            sign_in_poll(&json!({ "status": "approved" }), "Nous"),
            SignInPoll::Approved
        );
        assert_eq!(
            sign_in_poll(
                &json!({ "status": "error", "error_message": "Access denied" }),
                "Nous"
            ),
            SignInPoll::Ended("Access denied".into())
        );
    }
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
    fn a_local_model_is_set_up_with_hermes_model_and_never_an_auth_command() {
        let local = Provider::new_local();
        assert!(local.is_local() && !local.user_defined);
        assert_eq!(local.setup(), Setup::Guided);
        assert_eq!(
            setup_command("default", &local).as_deref(),
            Some("hermes model")
        );
        assert_eq!(
            setup_command("work", &local).as_deref(),
            Some("hermes --profile work model")
        );
        // As Hermes lists it once a model is downloaded.
        let listed = Provider {
            name: "Local".into(),
            auth: "local".into(),
            connected: true,
            models: 1,
            ..Provider::new_local()
        };
        assert_eq!(listed.kind(), "On this Mac");
        assert_eq!(
            setup_command("default", &listed).as_deref(),
            Some("hermes model")
        );
    }

    #[test]
    fn providers_come_from_a_real_inventory_connected_first_with_how_to_connect() {
        let v: Value = serde_json::from_str(include_str!(
            "../../talaria-gateway/tests/fixtures/live/providers_all.json"
        ))
        .unwrap();
        let ps = providers_from(&v).unwrap();
        assert!(ps.len() > 20);
        assert!(ps[0].connected, "connected ones lead");
        let by = |slug: &str| ps.iter().find(|p| p.slug == slug).unwrap();
        assert_eq!(by("custom").kind(), "Custom endpoint");
        assert!(by("custom").current);
        assert_eq!(by("anthropic").setup(), Setup::Key);
        assert_eq!(by("nous").setup(), Setup::SignIn);
        assert_eq!(by("vertex").setup(), Setup::Guided);
        assert_eq!(
            setup_command("default", by("nous")).as_deref(),
            Some("hermes auth add nous")
        );
        assert_eq!(
            setup_command("work", by("vertex")).as_deref(),
            Some("hermes --profile work model")
        );
        let odd = Provider {
            slug: "x; rm -rf ~".into(),
            ..by("nous").clone()
        };
        assert_eq!(setup_command("default", &odd), None);
        assert_eq!(setup_command("-p", by("nous")), None);
        let named = Provider {
            slug: "custom:lab box".into(),
            ..Provider::new_custom()
        };
        assert_eq!(
            setup_command("default", &named).as_deref(),
            Some("hermes model")
        );
        // The default moved: said; it did not: nothing.
        assert_eq!(default_change_note("Custom endpoint", &ps), None);
        let note = default_change_note("Anthropic", &ps).unwrap();
        assert!(note.contains("from Anthropic to Custom endpoint"), "{note}");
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
