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
    "artifact_patch_data",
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
    /// When each kind of author last changed the data (plugin 0.4.4; older plugins leave it out).
    pub last_changes: LastChanges,
}

/// Seconds since the epoch of the last data change by each kind of author.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct LastChanges {
    /// The person, from the page.
    pub user: Option<f64>,
    /// A model in a session.
    pub agent: Option<f64>,
    /// A scheduled task's run.
    pub task: Option<f64>,
    /// The `hermes artifacts` command (a script or another agent such as Claude Code).
    pub cli: Option<f64>,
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

/// A value an action's page may pass (plugin 0.3.0, ADR 0016 amendment: interactive artifacts).
#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Param {
    /// `string`, `number`, `integer` or `boolean`.
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "enum", skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    pub required: bool,
}

/// A fixed prompt the artifact's page may ask Talaria to run in a background session.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ArtifactAction {
    pub name: String,
    pub title: String,
    pub prompt: String,
    pub params: std::collections::BTreeMap<String, Param>,
}

/// One data change in an artifact's activity: who made it and what it touched (no values).
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct DataChange {
    pub data_version: i64,
    /// `user` (from the page), `agent`, `task` or `cli`.
    pub actor: String,
    pub at: f64,
    /// The whole data was replaced.
    pub replaced: bool,
    pub ops: Vec<OpSummary>,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct OpSummary {
    pub op: String,
    pub path: Vec<Value>,
}

/// A background session started for one of the page's actions.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Run {
    pub action: String,
    pub session_id: String,
    pub at: f64,
}

/// What happened while one version of the page was live, newest first.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
pub struct Activity {
    pub page_version: i64,
    pub changes: Vec<DataChange>,
    pub runs: Vec<Run>,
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
    /// The page's declared actions (empty before plugin 0.3.0).
    pub actions: Vec<ArtifactAction>,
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
        actions: serde_json::from_value(v["actions"].take()).unwrap_or_default(),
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

/// Small changes to an artifact's data from its page: the person's own (`actor: user`). Returns the
/// artifact, the new data version and the new data.
pub async fn patch_data(
    sup: &Supervisor,
    id: &str,
    changes: &Value,
) -> Result<(Artifact, i64, Option<Value>), ArtifactError> {
    let mut v = call(sup, "patch_data", json!({ "id": id, "changes": changes })).await?;
    let a: Artifact =
        serde_json::from_value(v["artifact"].take()).map_err(|_| ArtifactError::Malformed)?;
    let dv = v["data_version"].as_i64().unwrap_or(a.data_version);
    let data = match v["data"].take() {
        Value::Null => None,
        d => Some(d),
    };
    Ok((a, dv, data))
}

/// Notes a session started for one of the page's actions, for the artifact's activity.
pub async fn record_run(
    sup: &Supervisor,
    id: &str,
    version: i64,
    action: &str,
    session_id: &str,
) -> Result<(), ArtifactError> {
    // Not `session_id`: Hermes routes a call carrying one to that session.
    let p = json!({ "id": id, "version": version, "action": action, "run_session": session_id });
    call(sup, "record_run", p).await.map(|_| ())
}

/// What happened while one version of the page was live.
pub async fn activity(sup: &Supervisor, id: &str, version: i64) -> Result<Activity, ArtifactError> {
    let v = call(sup, "activity", json!({ "id": id, "version": version })).await?;
    serde_json::from_value(v).map_err(|_| ArtifactError::Malformed)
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
        assert!(f.actions.is_empty());
        let g = parse_fetched(json!({ "ok": true, "artifact": { "id": "a_4", "version": 2 },
            "content": "<p>x</p>", "actions": [{ "name": "draft", "title": "Draft", "prompt": "Do it.",
            "params": { "item": { "type": "string", "max_length": 40, "required": true } } }] }))
        .unwrap();
        assert_eq!(g.actions[0].params["item"].max_length, Some(40));
        assert_eq!(
            check(json!({ "ok": false, "error": "no such artifact" })),
            Err(ArtifactError::Refused("no such artifact".into()))
        );
        assert_eq!(check(json!(42)), Err(ArtifactError::Malformed));
    }
}
