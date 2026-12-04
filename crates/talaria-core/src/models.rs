//! Which models sessions may pick (Settings → Models). Hermes can hide a provider but not a model, and
//! a hidden one there is hidden everywhere, so the choice is Talaria's own, kept per profile.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::app::ModelOptions;

/// Stands for all of a provider's models, later ones included.
const ALL: &str = "*";

/// The models the user chose to offer, by provider. Nothing is offered until it is chosen: a provider
/// not listed offers none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Selectable(BTreeMap<String, BTreeSet<String>>);

impl Selectable {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn allows(&self, provider: &str, model: &str) -> bool {
        self.0
            .get(provider)
            .is_some_and(|m| m.contains(ALL) || m.contains(model))
    }

    /// Offers or hides one model. `all` is what its provider lists now; when every one is offered,
    /// models the provider adds later are too.
    pub fn set(&mut self, provider: &str, all: &[String], model: &str, on: bool) {
        let mut m = self.0.remove(provider).unwrap_or_default();
        if m.remove(ALL) {
            m.extend(all.iter().cloned());
        }
        if on {
            m.insert(model.to_owned());
        } else {
            m.remove(model);
        }
        if !m.is_empty() && all.iter().all(|x| m.contains(x)) {
            self.set_provider(provider, true);
        } else if !m.is_empty() {
            self.0.insert(provider.to_owned(), m);
        }
    }

    /// Offers all of a provider's models, or none.
    pub fn set_provider(&mut self, provider: &str, on: bool) {
        if on {
            self.0.insert(provider.to_owned(), [ALL.to_owned()].into());
        } else {
            self.0.remove(provider);
        }
    }

    /// After a provider is set up: offers all of its models, unless the user already picked among them
    /// (one may be there as the new default). Needs no list: Hermes may not name a new provider yet.
    pub fn set_up(&mut self, provider: &str) {
        if self.0.get(provider).is_none_or(|m| m.len() <= 1) {
            self.set_provider(provider, true);
        }
    }

    /// Talaria 0.1.8 saved which providers were hidden (an empty set) and offered the rest. Its "Only
    /// these" left one provider out of the list: that one stays offered.
    pub fn adopt(&mut self, options: &ModelOptions) {
        if !self.0.values().any(BTreeSet::is_empty) {
            return;
        }
        let mut rest = options
            .providers
            .iter()
            .filter(|p| !self.0.contains_key(&p.slug));
        let only = match (rest.next(), rest.next()) {
            (Some(p), None) => Some(p.slug.clone()),
            _ => None,
        };
        self.0.retain(|_, m| !m.is_empty());
        if let Some(p) = only {
            self.set_provider(&p, true);
        }
    }

    /// How many of a provider's models are offered.
    pub fn count(&self, provider: &str, all: &[String]) -> usize {
        all.iter().filter(|m| self.allows(provider, m)).count()
    }

    /// What a picker lists: the chosen models, and the one in use whatever the choice (the model of a
    /// running session never disappears from its own picker).
    pub fn filter(&self, options: &ModelOptions, in_use: (&str, &str)) -> ModelOptions {
        let mut out = options.clone();
        // A session that does not name its provider: one provider's model, not every one's of that name.
        let has = |slug: &str| {
            options
                .providers
                .iter()
                .any(|p| p.slug == slug && p.models.iter().any(|m| m == in_use.1))
        };
        let mine = if !in_use.0.is_empty() {
            in_use.0.to_owned()
        } else if has(&options.provider) {
            options.provider.clone()
        } else {
            let first = options.providers.iter().find(|p| has(&p.slug));
            first.map(|p| p.slug.clone()).unwrap_or_default()
        };
        for p in &mut out.providers {
            let slug = p.slug.clone();
            p.models
                .retain(|m| self.allows(&slug, m) || (slug == mine && m == in_use.1));
        }
        out.providers.retain(|p| !p.models.is_empty());
        out
    }
}

/// What `POST /api/model/set` answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetDefault {
    Done,
    /// Hermes wants a yes first (an expensive model): its message.
    Confirm(String),
    Failed(String),
}

/// The request that makes a model the profile's default for new sessions.
pub fn default_body(provider: &str, model: &str, confirmed: bool) -> serde_json::Value {
    let mut b = serde_json::json!({ "scope": "main", "provider": provider, "model": model });
    if confirmed {
        b["confirm_expensive_model"] = true.into();
    }
    b
}

pub fn default_answer(v: &serde_json::Value) -> SetDefault {
    let text = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
    if v["ok"] == true {
        SetDefault::Done
    } else if v["confirm_required"] == true {
        SetDefault::Confirm(
            text("confirm_message").unwrap_or_else(|| "Hermes calls this model expensive.".into()),
        )
    } else {
        SetDefault::Failed(text("error").unwrap_or_else(|| "Hermes did not say why.".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ProviderModels;

    fn options() -> ModelOptions {
        let p = |slug: &str, models: &[&str]| ProviderModels {
            slug: slug.into(),
            name: slug.into(),
            models: models.iter().map(|m| (*m).to_owned()).collect(),
            warning: None,
        };
        ModelOptions {
            model: "opus".into(),
            provider: "sub".into(),
            providers: vec![p("sub", &["opus", "sonnet"]), p("keys", &["opus", "haiku"])],
        }
    }

    fn listed(s: &Selectable, in_use: (&str, &str)) -> Vec<String> {
        s.filter(&options(), in_use)
            .providers
            .iter()
            .flat_map(|p| p.models.iter().map(|m| format!("{}/{m}", p.slug)))
            .collect()
    }

    #[test]
    fn nothing_is_offered_until_chosen() {
        let mut s = Selectable::default();
        assert!(listed(&s, ("", "")).is_empty());
        assert_eq!(listed(&s, ("keys", "haiku")), ["keys/haiku"]);
        assert_eq!(
            listed(&s, ("", "opus")),
            ["sub/opus"],
            "one provider's, not each one's of that name"
        );
        s.set_provider("sub", true);
        assert_eq!(listed(&s, ("", "")), ["sub/opus", "sub/sonnet"]);
        assert!(s.allows("sub", "added-later") && !s.allows("added-later", "x"));
        s.set_provider("sub", false);
        assert!(s.is_empty());
    }

    #[test]
    fn one_model_at_a_time() {
        let all = options().providers[0].models.clone();
        let mut s = Selectable::default();
        s.set("sub", &all, "opus", true);
        assert!(s.allows("sub", "opus") && !s.allows("sub", "sonnet"));
        assert_eq!(s.count("sub", &all), 1);
        let saved: Selectable = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(saved, s);
        s.set("sub", &all, "sonnet", true);
        assert!(s.allows("sub", "added-later"), "all of them");
        s.set("sub", &all, "opus", false);
        assert!(!s.allows("sub", "opus") && s.allows("sub", "sonnet"));
        s.set("sub", &all, "sonnet", false);
        assert!(s.is_empty());
    }

    #[test]
    fn a_provider_just_set_up_is_offered_before_hermes_lists_it() {
        let mut s = Selectable::default();
        s.set_up("new");
        assert!(s.allows("new", "any"));
        let all: Vec<String> = ["a", "b", "c"].map(String::from).into();
        let mut mine = Selectable::default();
        mine.set("new", &all, "a", true);
        mine.set("new", &all, "b", true);
        mine.set_up("new");
        assert!(!mine.allows("new", "c"), "the user's own picks stay");
    }

    #[test]
    fn choices_saved_by_0_1_8_carry_over() {
        let old = |j: &str| {
            let mut s: Selectable = serde_json::from_str(j).unwrap();
            s.adopt(&options());
            listed(&s, ("", ""))
        };
        assert_eq!(old(r#"{"keys":[]}"#), ["sub/opus", "sub/sonnet"]);
        assert_eq!(old(r#"{"sub":["opus"],"keys":[]}"#), ["sub/opus"]);
        assert_eq!(old(r#"{"sub":["opus"]}"#), ["sub/opus"]);
        assert!(old("{}").is_empty());
    }

    #[test]
    fn an_expensive_default_is_asked_about_once() {
        let v = serde_json::json!({ "ok": false, "confirm_required": true, "confirm_message": "Costly" });
        assert_eq!(default_answer(&v), SetDefault::Confirm("Costly".into()));
        assert!(default_body("p", "m", false)["confirm_expensive_model"].is_null());
        assert_eq!(
            default_body("p", "m", true)["confirm_expensive_model"],
            true
        );
    }
}
