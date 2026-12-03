//! Custom endpoints (ADR 0014): OpenAI-compatible servers a profile can use, kept in its
//! `config.yaml` by Hermes. Listed, added, changed, checked, made the default and removed through
//! Hermes's dashboard API (`/api/providers/custom-endpoints`). Keys go to Hermes only (it writes
//! them to the profile's `.env`); Hermes never sends one back, only whether one is saved.

use serde_json::{json, Map, Value};

/// One endpoint, as `GET /api/providers/custom-endpoints` lists it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub models: Vec<String>,
    pub has_key: bool,
    /// The profile's default model comes from it.
    pub current: bool,
}

pub fn endpoints_from(v: &Value) -> Vec<Endpoint> {
    let s = |r: &Value, k: &str| {
        r.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    v.get("endpoints")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|r| {
                    let id = s(r, "id");
                    if id.is_empty() {
                        return None;
                    }
                    Some(Endpoint {
                        name: Some(s(r, "name"))
                            .filter(|n| !n.is_empty())
                            .unwrap_or(id.clone()),
                        id,
                        base_url: s(r, "base_url"),
                        model: s(r, "model"),
                        models: r
                            .get("models")
                            .and_then(Value::as_array)
                            .map(|m| {
                                m.iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        has_key: r
                            .get("has_api_key")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        current: r
                            .get("is_current")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What the form sends. `api_key` None keeps the saved key (or none, for a new endpoint).
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Draft {
    /// The endpoint being changed; None for a new one.
    pub id: Option<String>,
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub make_default: bool,
}

impl std::fmt::Debug for Draft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Draft")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("api_key", &self.api_key.as_ref().map(|_| "<redacted>"))
            .finish_non_exhaustive()
    }
}

fn clean(t: &str, max: usize) -> bool {
    t.len() <= max && !t.chars().any(char::is_control)
}

/// An `http://` or `https://` address with a host.
pub fn valid_url(u: &str) -> bool {
    let rest = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"));
    clean(u, 500) && rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/') && !r.contains(' '))
}

/// The body for `POST /api/providers/custom-endpoints`, or a plain reason it cannot be sent. The
/// reason never repeats the key.
pub fn save_body(d: &Draft) -> Result<Value, String> {
    let (name, url, model) = (d.name.trim(), d.base_url.trim(), d.model.trim());
    if name.is_empty() || url.is_empty() || model.is_empty() {
        return Err("Fill in a name, the address and a model.".into());
    }
    if !clean(name, 100) || !clean(model, 200) {
        return Err("The name or model has a character Hermes cannot keep.".into());
    }
    if !valid_url(url) {
        return Err("The address must start with http:// or https://.".into());
    }
    let mut body = Map::new();
    body.insert("name".into(), json!(name));
    body.insert("base_url".into(), json!(url));
    body.insert("model".into(), json!(model));
    body.insert("make_default".into(), json!(d.make_default));
    if let Some(id) = &d.id {
        body.insert("id".into(), json!(id));
    }
    if let Some(key) = d
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty())
    {
        if !clean(key, 1000) {
            return Err("The key has a character Hermes cannot keep.".into());
        }
        body.insert("api_key".into(), json!(key));
    }
    Ok(Value::Object(body))
}

/// The body for `POST …/validate`: the address (and key) to probe.
pub fn check_body(base_url: &str, api_key: Option<&str>) -> Result<Value, String> {
    let url = base_url.trim();
    if !valid_url(url) {
        return Err("Enter an address starting with http:// or https:// first.".into());
    }
    let mut body = json!({ "name": "check", "base_url": url, "model": "" });
    if let Some(k) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        body["api_key"] = json!(k);
    }
    Ok(body)
}

/// What a check found: whether it worked, Hermes's sentence, and the models the endpoint offers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Check {
    pub ok: bool,
    pub message: String,
    pub models: Vec<String>,
}

pub fn check_from(v: &Value) -> Check {
    let models: Vec<String> = v
        .get("models")
        .and_then(Value::as_array)
        .map(|m| {
            m.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let ok = v.get("ok").and_then(Value::as_bool).unwrap_or(false);
    let message = v
        .get("message")
        .and_then(Value::as_str)
        .filter(|m| !m.trim().is_empty())
        .map(|m| m.chars().take(300).collect())
        .unwrap_or_else(|| match (ok, models.len()) {
            (true, 1) => "It answered with 1 model.".to_owned(),
            (true, n) => format!("It answered with {n} models."),
            (false, _) => "It did not answer as expected.".to_owned(),
        });
    Check {
        ok,
        message,
        models,
    }
}

/// `/api/providers/custom-endpoints/<id><suffix>`, for an id Hermes made (a plain slug).
pub fn endpoint_path(id: &str, suffix: &str) -> Result<String, String> {
    let plain = !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c));
    if plain {
        Ok(format!("/api/providers/custom-endpoints/{id}{suffix}"))
    } else {
        Err("Talaria cannot address that endpoint.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoints_are_listed_without_keys() {
        let v = json!({ "endpoints": [{ "id": "custom", "name": "Custom", "base_url": "http://127.0.0.1:18766/v1",
            "model": "stub-model", "models": ["stub-model"], "has_api_key": true,
            "api_key_preview": "«redacted:***»", "is_current": true }] });
        let e = &endpoints_from(&v)[0];
        assert_eq!(
            (e.id.as_str(), e.model.as_str(), e.has_key, e.current),
            ("custom", "stub-model", true, true)
        );
    }

    #[test]
    fn a_save_sends_the_key_only_when_typed_and_never_echoes_it() {
        let mut d = Draft {
            name: "Lab".into(),
            base_url: "http://lab.example:8000/v1".into(),
            model: "qwen".into(),
            ..Default::default()
        };
        let b = save_body(&d).unwrap();
        assert!(b.get("api_key").is_none() && b.get("id").is_none());
        d.api_key = Some("sk-secret".into());
        d.id = Some("lab".into());
        let b = save_body(&d).unwrap();
        assert_eq!(
            (b["api_key"].as_str(), b["id"].as_str()),
            (Some("sk-secret"), Some("lab"))
        );
        assert!(!format!("{d:?}").contains("sk-secret"));
        d.base_url = "ftp://x".into();
        assert!(!save_body(&d).unwrap_err().contains("sk-secret"));
        d.api_key = Some("sk\nx".into());
        d.base_url = "https://x".into();
        assert!(!save_body(&d).unwrap_err().contains("sk"));
    }

    #[test]
    fn checks_and_paths() {
        assert!(check_body("localhost:8000", None).is_err());
        let c = check_from(&json!({ "ok": true, "models": ["a", "b"] }));
        assert_eq!(
            (c.ok, c.message.as_str()),
            (true, "It answered with 2 models.")
        );
        let c = check_from(
            &json!({ "ok": false, "message": "The endpoint rejected the API key.", "models": [] }),
        );
        assert_eq!(c.message, "The endpoint rejected the API key.");
        assert!(endpoint_path("../x", "").is_err());
        assert_eq!(
            endpoint_path("lab", "/activate").unwrap(),
            "/api/providers/custom-endpoints/lab/activate"
        );
    }
}
