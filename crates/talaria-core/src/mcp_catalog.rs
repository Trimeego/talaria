//! Hermes's MCP catalog (ADR 0014): the MCP servers Nous approved, browsed and added through the
//! dashboard API (`GET /api/mcp/catalog`, `POST /api/mcp/catalog/install`). What each one runs (its
//! command and arguments, or its address, and any repository it clones) is shown before it is
//! added, as Hermes's trust model asks. Values typed for its settings go to Hermes only; Hermes
//! writes secret ones to the profile's `.env`.

use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvSpec {
    pub name: String,
    pub prompt: String,
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Entry {
    pub name: String,
    pub description: String,
    /// "stdio" or "http".
    pub transport: String,
    /// "none", "env", "oauth", …
    pub auth_type: String,
    pub env: Vec<EnvSpec>,
    pub command: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    /// A repository Hermes clones and builds first.
    pub install_url: Option<String>,
    pub post_install: String,
    pub installed: bool,
}

impl Entry {
    /// What it runs, in one line: the command and its arguments, or its address.
    pub fn runs(&self) -> String {
        match (&self.url, &self.command) {
            (Some(u), _) if !u.is_empty() => u.clone(),
            (_, Some(c)) => std::iter::once(c.as_str())
                .chain(self.args.iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        }
    }
}

pub fn catalog_from(v: &Value) -> Vec<Entry> {
    let s = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(str::to_owned);
    let mut out: Vec<Entry> = v
        .get("entries")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    Some(Entry {
                        name: s(r, "name").filter(|n| !n.is_empty())?,
                        description: s(r, "description").unwrap_or_default(),
                        transport: s(r, "transport").unwrap_or_default(),
                        auth_type: s(r, "auth_type").unwrap_or_else(|| "none".into()),
                        env: r
                            .get("required_env")
                            .and_then(Value::as_array)
                            .map(|e| {
                                e.iter()
                                    .filter_map(|x| {
                                        Some(EnvSpec {
                                            name: s(x, "name").filter(|n| !n.is_empty())?,
                                            prompt: s(x, "prompt").unwrap_or_default(),
                                            required: x
                                                .get("required")
                                                .and_then(Value::as_bool)
                                                .unwrap_or(true),
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                        command: s(r, "command"),
                        args: r
                            .get("args")
                            .and_then(Value::as_array)
                            .map(|a| {
                                a.iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        url: s(r, "url"),
                        install_url: s(r, "install_url"),
                        post_install: s(r, "post_install").unwrap_or_default(),
                        installed: r.get("installed").and_then(Value::as_bool).unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The body for `POST /api/mcp/catalog/install`: the entry and the values typed for its settings
/// (empty ones left out). A required setting left empty is refused; a refusal never repeats a value.
pub fn install_body(entry: &Entry, values: &[(String, String)]) -> Result<Value, String> {
    let mut env = Map::new();
    for spec in &entry.env {
        let v = values
            .iter()
            .find(|(n, _)| n == &spec.name)
            .map(|(_, v)| v.trim())
            .unwrap_or_default();
        if v.is_empty() {
            if spec.required {
                return Err(format!("{} needs a value for {}.", entry.name, spec.name));
            }
            continue;
        }
        if v.len() > 4000 || v.chars().any(char::is_control) {
            return Err(format!(
                "The value for {} has a character Hermes cannot keep.",
                spec.name
            ));
        }
        env.insert(spec.name.clone(), json!(v));
    }
    Ok(json!({ "name": entry.name, "env": env, "enable": true }))
}

/// A line saying what happened after an install.
pub fn install_outcome(v: &Value, entry: &Entry) -> String {
    if v.get("background")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return format!(
            "Hermes is fetching and building {} in the background. Reload in a minute.",
            entry.name
        );
    }
    match entry.auth_type.as_str() {
        "oauth" => format!(
            "Added. The first time {} connects, Hermes opens a browser to sign in.",
            entry.name
        ),
        _ => "Added.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> Entry {
        catalog_from(&json!({ "entries": [{
            "name": "notes", "description": "Notes", "transport": "stdio", "auth_type": "env",
            "required_env": [{ "name": "NOTES_TOKEN", "prompt": "Token", "required": true },
                             { "name": "NOTES_REGION", "prompt": "Region", "required": false }],
            "command": "npx", "args": ["-y", "notes-mcp"], "url": null, "installed": false
        }]}))
        .remove(0)
    }

    #[test]
    fn an_entry_shows_what_it_runs() {
        assert_eq!(entry().runs(), "npx -y notes-mcp");
        assert_eq!(entry().env.len(), 2);
    }

    #[test]
    fn installs_need_required_values_and_never_echo_them() {
        let e = entry();
        assert!(install_body(&e, &[]).unwrap_err().contains("NOTES_TOKEN"));
        let b = install_body(&e, &[("NOTES_TOKEN".into(), "s3cret".into())]).unwrap();
        assert_eq!(b["env"]["NOTES_TOKEN"], "s3cret");
        assert!(b["env"].get("NOTES_REGION").is_none());
        let err = install_body(&e, &[("NOTES_TOKEN".into(), "s3\ncret".into())]).unwrap_err();
        assert!(!err.contains("s3"));
    }
}
