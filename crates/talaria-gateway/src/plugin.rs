//! Plugins: `plugin.<name>` RPC methods, and the cards a plugin posts into a conversation.
//!
//! A plugin's methods exist only when the gateway lists `plugin-rpc-v1`; then -32601 means that
//! plugin is not loaded. A card (`plugin.card`, and a stored row with `display_kind: plugin_card`)
//! carries the plugin's own text; its `directive` is for a client-side plugin that claims it, which
//! Talaria does not run, so the text is what shows.

use std::time::Duration;

use serde_json::Value;

use crate::{error::GatewayError, supervisor::Supervisor};

pub const CAPABILITY: &str = "plugin-rpc-v1";
const PLUGIN_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginCallError {
    /// The gateway does not offer plugin RPC at all.
    Unsupported,
    /// The plugin that owns this method is not loaded.
    NotLoaded,
    /// Not a `plugin.` method; Talaria sends nothing.
    NotAPluginMethod,
    Gateway(String),
}

impl std::fmt::Display for PluginCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("this Hermes does not offer plugin methods"),
            Self::NotLoaded => f.write_str("the plugin is not loaded"),
            Self::NotAPluginMethod => f.write_str("not a plugin method"),
            Self::Gateway(m) => f.write_str(m),
        }
    }
}

/// Calls a plugin's method. `params` is the plugin's own object; `session_id` in it scopes the call
/// to that session's authorization.
pub async fn call(sup: &Supervisor, method: &str, params: Value) -> Result<Value, PluginCallError> {
    let name = method.strip_prefix("plugin.").filter(|n| {
        !n.is_empty()
            && n.chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
    });
    if name.is_none() {
        return Err(PluginCallError::NotAPluginMethod);
    }
    if !sup.has_capability(CAPABILITY) {
        return Err(PluginCallError::Unsupported);
    }
    let rpc = sup
        .rpc()
        .ok_or(PluginCallError::Gateway("not connected".into()))?;
    match rpc.call_raw(method, params, PLUGIN_TIMEOUT).await {
        Ok(v) => Ok(v),
        Err(GatewayError::Rpc(e)) if e.code == -32601 => Err(PluginCallError::NotLoaded),
        Err(GatewayError::Rpc(e)) => Err(PluginCallError::Gateway(e.message)),
        Err(e) => Err(PluginCallError::Gateway(e.to_string())),
    }
}

/// A plugin's card, from a `plugin.card` event or a stored `plugin_card` row's metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub plugin_id: String,
    pub card_id: String,
    pub text: String,
    /// The directive's name, kept to say which plugin view the card was meant for.
    pub directive: Option<String>,
}

/// From a `plugin.card` event payload (`{plugin_id, card_id, text, directive}`).
pub fn card_from_event(p: &Value) -> Option<Card> {
    let s = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_owned);
    let text = s("text")?.trim().to_owned();
    (!text.is_empty()).then_some(())?;
    Some(Card {
        plugin_id: s("plugin_id")?,
        card_id: s("card_id")?,
        text,
        directive: p
            .get("directive")
            .and_then(|d| d.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

/// From a stored row's `display_metadata` (`{display_text, plugin_card: {plugin_id, card_id, ..}}`),
/// falling back to the row's own text.
pub fn card_from_row(meta: &Value, row_text: &str) -> Option<Card> {
    // Stored metadata is sometimes a JSON string rather than an object.
    let parsed;
    let meta = match meta {
        Value::String(s) => {
            parsed = serde_json::from_str::<Value>(s).ok()?;
            &parsed
        }
        v => v,
    };
    let stored = meta.get("plugin_card")?;
    let text = meta
        .get("display_text")
        .and_then(Value::as_str)
        .filter(|t| !t.trim().is_empty())
        .unwrap_or(row_text);
    let mut ev = stored.clone();
    ev["text"] = Value::String(text.to_owned());
    card_from_event(&ev)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_card_reads_from_the_event_and_from_the_stored_row_alike() {
        let ev = json!({ "plugin_id": "weather", "card_id": "c1", "text": " Rain at 4pm ",
                         "directive": { "name": "weather-card", "attrs": { "city": "Oslo" } } });
        let a = card_from_event(&ev).unwrap();
        assert_eq!(a.text, "Rain at 4pm");
        assert_eq!(a.directive.as_deref(), Some("weather-card"));
        let meta = json!({ "display_kind": "plugin_card", "display_text": "Rain at 4pm",
            "plugin_card": { "plugin_id": "weather", "card_id": "c1",
                             "directive": { "name": "weather-card", "attrs": {} } } });
        assert_eq!(
            card_from_row(&meta, "[plugin weather posted a card]"),
            Some(a.clone())
        );
        let as_string = Value::String(meta.to_string());
        assert_eq!(card_from_row(&as_string, ""), Some(a));
        assert_eq!(
            card_from_event(&json!({ "plugin_id": "w", "card_id": "c", "text": "  " })),
            None
        );
        assert_eq!(card_from_row(&json!({}), "x"), None);
    }
}
