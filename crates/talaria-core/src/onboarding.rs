//! Settings → Get started (ADR 0018): what a developer needs before their first session, read from what
//! is true now, and Hermes's plugin that runs sessions on a Claude subscription.

use serde_json::Value;

/// The plugin's name in Hermes's catalog, which pins it to a reviewed commit.
const CATALOG_NAME: &str = "claude-subscription-directsdk";
/// The provider it adds.
pub const CLAUDE_PROVIDER: &str = "claude-subscription-directsdk-experimental";
/// What its setup makes the default model (Hermes resolves the name to the newest).
pub const CLAUDE_MODEL: &str = "sonnet";
/// Anthropic's installer for Claude Code, typed into a terminal the user sees.
pub const CLAUDE_INSTALLER: &str = "curl -fsSL https://claude.ai/install.sh | bash";
/// Shown before the setup starts.
pub const CLAUDE_BILLING: &str = "Sessions then use the Claude plan you are signed in to, not an API key. Hermes's plugin is experimental, and what it uses counts against that plan's allowance for the Agent SDK.";

/// Claude Code on this Mac.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cli {
    Missing,
    SignedOut,
    SignedIn,
    /// It is set to use Bedrock, Vertex or the like, whatever login it also has.
    Elsewhere,
}

/// The Claude subscription's setup, as Get started shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Claude {
    pub cli: Option<Cli>,
    /// Hermes lists the provider.
    pub plugin: Option<bool>,
    /// What the setup is doing now.
    pub running: Option<String>,
    pub note: Option<String>,
}

impl Claude {
    pub fn ready(&self) -> bool {
        self.cli == Some(Cli::SignedIn) && self.plugin == Some(true)
    }
}

/// What would make Claude Code use something other than the subscription.
pub const OTHER_LOGINS: [&str; 7] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "ANTHROPIC_FOUNDRY_API_KEY",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "CLAUDE_CODE_USE_FOUNDRY",
];

/// Reads `claude auth status`. An API key or a cloud provider also counts as logged in there, but is
/// not a subscription.
pub fn cli_from(answer: &str) -> Cli {
    let v: Value = answer
        .find('{')
        .and_then(|i| serde_json::from_str(answer[i..].trim()).ok())
        .unwrap_or_default();
    let provider = v["apiProvider"].as_str().unwrap_or("firstParty");
    let method = v["authMethod"].as_str().unwrap_or_default();
    if provider != "firstParty" {
        Cli::Elsewhere
    } else if v["loggedIn"] == true && matches!(method, "claude.ai" | "oauth_token") {
        Cli::SignedIn
    } else {
        Cli::SignedOut
    }
}

/// The install request: from the catalog, at its pinned commit. Never `force`.
pub fn install_body() -> Value {
    serde_json::json!({ "identifier": "", "catalog_name": CATALOG_NAME, "enable": true })
}

/// Whether `model.options` (with unconfigured providers) lists the plugin's provider.
pub fn has_provider(options: &Value) -> bool {
    options["providers"]
        .as_array()
        .is_some_and(|ps| ps.iter().any(|p| p["slug"] == CLAUDE_PROVIDER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_api_key_is_not_a_subscription() {
        let s = |m: &str, on: bool| {
            cli_from(&format!(
                "welcome\n{{\"loggedIn\": {on}, \"authMethod\": \"{m}\"}}\n"
            ))
        };
        assert_eq!(s("claude.ai", true), Cli::SignedIn);
        assert_eq!(s("api_key", true), Cli::SignedOut);
        assert_eq!(s("none", false), Cli::SignedOut);
        assert_eq!(cli_from("no json"), Cli::SignedOut);
        assert_eq!(
            cli_from(
                r#"{"loggedIn": true, "authMethod": "third_party", "apiProvider": "bedrock"}"#
            ),
            Cli::Elsewhere
        );
    }

    #[test]
    fn the_plugin_comes_from_the_catalog_without_force() {
        let b = install_body();
        assert_eq!(b["catalog_name"], CATALOG_NAME);
        assert!(b.get("force").is_none());
        let v = serde_json::json!({ "providers": [{ "slug": CLAUDE_PROVIDER }] });
        assert!(has_provider(&v) && !has_provider(&serde_json::json!({})));
    }
}
