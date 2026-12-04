//! The talaria-artifacts Hermes plugin's methods (ADR 0016), over plugin RPC
//! (`plugin.talaria-artifacts.<name>`). Artifacts are per profile; the plugin keeps the store.
//! Titles, content and data are the user's: never log them.

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    plugin::{self, PluginCallError},
    supervisor::Supervisor,
};

pub const PLUGIN: &str = "talaria-artifacts";

/// The plugin's model tools, as they show in a transcript's tool rows.
pub const TOOLS: &[&str] = &[
    "artifact_create",
    "artifact_update",
    "artifact_set_data",
    "artifact_list",
    "artifact_read",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Html,
    Markdown,
    Pdf,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Artifact {
    pub id: String,
    pub title: String,
    pub kind: Kind,
    pub version: i64,
    pub data_version: i64,
    pub created: f64,
    pub updated: f64,
    pub data_updated: Option<f64>,
    /// The working folder of the session (or command line) that made it, for matching projects.
    pub cwd: String,
    pub session_id: String,
    /// `session`, `task:<job name>` or `cli`.
    pub source: String,
    pub pinned: bool,
    pub deleted: bool,
    pub revision: i64,
}

impl Artifact {
    /// When the page or its data last changed (seconds since the epoch).
    pub fn changed(&self) -> f64 {
        self.updated.max(self.data_updated.unwrap_or(0.0))
    }
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Changes {
    pub revision: i64,
    pub artifacts: Vec<Artifact>,
    /// The plugin's own version (from 0.2.0; an older plugin leaves it out).
    pub plugin_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    Text(String),
    Pdf(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fetched {
    pub artifact: Artifact,
    pub version: i64,
    pub versions: Vec<i64>,
    pub body: Body,
    pub data_version: i64,
    pub data: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArtifactError {
    /// The plugin is not installed or not enabled for this profile.
    NotInstalled,
    Call(PluginCallError),
    /// The plugin refused (its message names no content).
    Refused(String),
    Malformed,
}

impl std::fmt::Display for ArtifactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInstalled => {
                f.write_str("the talaria-artifacts plugin is not enabled for this profile")
            }
            Self::Call(e) => write!(f, "{e}"),
            Self::Refused(m) => f.write_str(m),
            Self::Malformed => {
                f.write_str("the artifacts plugin sent an answer Talaria cannot read")
            }
        }
    }
}

async fn call(sup: &Supervisor, name: &str, params: Value) -> Result<Value, ArtifactError> {
    let v = plugin::call(sup, &format!("plugin.{PLUGIN}.{name}"), params)
        .await
        .map_err(|e| match e {
            PluginCallError::NotLoaded => ArtifactError::NotInstalled,
            e => ArtifactError::Call(e),
        })?;
    check(v)
}

fn check(v: Value) -> Result<Value, ArtifactError> {
    if v.get("ok").and_then(Value::as_bool) == Some(true) {
        return Ok(v);
    }
    match v.get("error").and_then(Value::as_str) {
        Some(m) => Err(ArtifactError::Refused(m.chars().take(300).collect())),
        None => Err(ArtifactError::Malformed),
    }
}

pub fn parse_changes(v: Value) -> Result<Changes, ArtifactError> {
    serde_json::from_value(v).map_err(|_| ArtifactError::Malformed)
}

pub fn parse_fetched(mut v: Value) -> Result<Fetched, ArtifactError> {
    let artifact: Artifact =
        serde_json::from_value(v["artifact"].take()).map_err(|_| ArtifactError::Malformed)?;
    let body = if let Some(b64) = v.get("content_b64").and_then(Value::as_str) {
        Body::Pdf(
            base64::engine::general_purpose::STANDARD
                .decode(b64)
                .map_err(|_| ArtifactError::Malformed)?,
        )
    } else {
        Body::Text(
            v.get_mut("content")
                .and_then(|c| match c.take() {
                    Value::String(s) => Some(s),
                    _ => None,
                })
                .ok_or(ArtifactError::Malformed)?,
        )
    };
    let data = match v["data"].take() {
        Value::Null => None,
        d => Some(d),
    };
    Ok(Fetched {
        version: v["version"].as_i64().unwrap_or(artifact.version),
        versions: v["versions"]
            .as_array()
            .map(|a| a.iter().filter_map(Value::as_i64).collect())
            .unwrap_or_default(),
        data_version: v["data_version"].as_i64().unwrap_or(0),
        data,
        body,
        artifact,
    })
}

/// Every artifact changed after `since` (0: all live ones), and the store's revision.
pub async fn list(sup: &Supervisor, since: i64) -> Result<Changes, ArtifactError> {
    parse_changes(call(sup, "list", json!({ "since": since })).await?)
}

/// One artifact with a content version (`None`: current) and its current data.
pub async fn get(
    sup: &Supervisor,
    id: &str,
    version: Option<i64>,
) -> Result<Fetched, ArtifactError> {
    let mut p = json!({ "id": id });
    if let Some(v) = version {
        p["version"] = json!(v);
    }
    parse_fetched(call(sup, "get", p).await?)
}

pub async fn set_pinned(
    sup: &Supervisor,
    id: &str,
    pinned: bool,
) -> Result<Artifact, ArtifactError> {
    let mut v = call(sup, "pin", json!({ "id": id, "pinned": pinned })).await?;
    serde_json::from_value(v["artifact"].take()).map_err(|_| ArtifactError::Malformed)
}

pub async fn rename(sup: &Supervisor, id: &str, title: &str) -> Result<Artifact, ArtifactError> {
    let mut v = call(sup, "rename", json!({ "id": id, "title": title })).await?;
    serde_json::from_value(v["artifact"].take()).map_err(|_| ArtifactError::Malformed)
}

pub async fn delete(sup: &Supervisor, id: &str) -> Result<(), ArtifactError> {
    call(sup, "delete", json!({ "id": id })).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_parse_leniently_and_refusals_keep_their_message() {
        let c = parse_changes(json!({ "ok": true, "revision": 7, "artifacts": [
            { "id": "a_1", "title": "Ops", "kind": "html", "version": 2, "pinned": true, "extra": 1 },
            { "id": "a_2", "title": "Odd", "kind": "svg" } ] }))
        .unwrap();
        assert_eq!(c.revision, 7);
        assert_eq!(c.artifacts[0].kind, Kind::Html);
        assert!(c.artifacts[0].pinned);
        assert_eq!(c.artifacts[1].kind, Kind::Other);
        let f = parse_fetched(json!({ "ok": true, "artifact": { "id": "a_3", "kind": "pdf", "version": 1 },
            "version": 1, "versions": [1], "content_b64": "JVBERi0=", "data_version": 0, "data": null }))
        .unwrap();
        assert_eq!(f.body, Body::Pdf(b"%PDF-".to_vec()));
        assert_eq!(f.data, None);
        assert_eq!(
            check(json!({ "ok": false, "error": "no such artifact" })),
            Err(ArtifactError::Refused("no such artifact".into()))
        );
        assert_eq!(check(json!(42)), Err(ArtifactError::Malformed));
    }
}
