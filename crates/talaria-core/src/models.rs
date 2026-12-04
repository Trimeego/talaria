//! Which models sessions may pick (Settings → Models). Hermes can hide a provider but not a model, and
//! a hidden one there is hidden everywhere, so the choice is Talaria's own, kept per profile.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::app::ModelOptions;

/// The models the user left selectable, by provider. A provider not listed offers all of its models
/// (so one connected later shows up), and one listed with none is hidden.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Selectable(BTreeMap<String, BTreeSet<String>>);

impl Selectable {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn allows(&self, provider: &str, model: &str) -> bool {
        self.0.get(provider).is_none_or(|m| m.contains(model))
    }

    /// Offers or hides one model. `all` is what its provider lists now; when every one is offered
    /// again, models the provider adds later are too.
    pub fn set(&mut self, provider: &str, all: &[String], model: &str, on: bool) {
        let m = self
            .0
            .entry(provider.to_owned())
            .or_insert_with(|| all.iter().cloned().collect());
        if on {
            m.insert(model.to_owned());
        } else {
            m.remove(model);
        }
        if all.iter().all(|x| m.contains(x)) {
            self.0.remove(provider);
        }
    }

    /// Offers all of a provider's models, or none.
    pub fn set_provider(&mut self, provider: &str, on: bool) {
        if on {
            self.0.remove(provider);
        } else {
            self.0.insert(provider.to_owned(), BTreeSet::new());
        }
    }

    /// Hides every provider in `options` but this one.
    pub fn only(&mut self, provider: &str, options: &ModelOptions) {
        for p in &options.providers {
            self.set_provider(&p.slug, p.slug == provider);
        }
    }

    /// After a subscription is set up: offers only its models, unless the user has made choices of
    /// their own. Returns whether it changed anything.
    pub fn prefer(&mut self, provider: &str, options: &ModelOptions) -> bool {
        let listed = options.providers.iter().any(|p| p.slug == provider);
        if !self.is_empty() || !listed || options.providers.len() < 2 {
            return false;
        }
        self.only(provider, options);
        true
    }

    /// How many of a provider's models are offered.
    pub fn count(&self, provider: &str, all: &[String]) -> usize {
        all.iter().filter(|m| self.allows(provider, m)).count()
    }

    /// What a picker lists: the selectable models, and the one in use whatever the choice (the model
    /// of a running session never disappears from its own picker).
    pub fn filter(&self, options: &ModelOptions, in_use: (&str, &str)) -> ModelOptions {
        let mut out = options.clone();
        for p in &mut out.providers {
            let slug = p.slug.clone();
            let mine = in_use.0.is_empty() || in_use.0 == slug;
            p.models
                .retain(|m| self.allows(&slug, m) || (mine && m == in_use.1));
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
    fn unset_offers_everything_and_a_hidden_provider_leaves_the_picker() {
        let mut s = Selectable::default();
        assert_eq!(listed(&s, ("", "")).len(), 4);
        s.only("sub", &options());
        assert_eq!(listed(&s, ("", "")), ["sub/opus", "sub/sonnet"]);
        assert!(s.allows("added-later", "x"), "a new provider shows up");
        assert_eq!(
            listed(&s, ("keys", "haiku")),
            ["sub/opus", "sub/sonnet", "keys/haiku"],
            "a session's own model stays in its picker"
        );
    }

    #[test]
    fn a_subscription_hides_the_rest_only_before_any_choice() {
        let mut s = Selectable::default();
        assert!(!s.prefer("missing", &options()) && s.is_empty());
        assert!(s.prefer("sub", &options()));
        assert_eq!(listed(&s, ("", "")), ["sub/opus", "sub/sonnet"]);
        let mut mine = Selectable::default();
        mine.set_provider("sub", false);
        let before = mine.clone();
        assert!(!mine.prefer("sub", &options()) && mine == before);
    }

    #[test]
    fn one_model_at_a_time_and_all_on_is_unset() {
        let all = options().providers[0].models.clone();
        let mut s = Selectable::default();
        s.set("sub", &all, "opus", false);
        assert!(!s.allows("sub", "opus") && s.allows("sub", "sonnet"));
        assert_eq!(s.count("sub", &all), 1);
        let saved: Selectable = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(saved, s);
        s.set("sub", &all, "opus", true);
        assert!(s.is_empty());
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
