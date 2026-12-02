//! Icons for models, shown on their sessions in the sidebar. A family Talaria recognises shows its
//! maker's logo until the user chooses otherwise; a choice is made for a family (every Claude model)
//! or for one model, and the model's own choice wins. [`NO_ICON`] hides the icon.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The choice that shows no icon (for a family that would otherwise show its logo).
pub const NO_ICON: &str = "none";

/// The user's choices. Values are icon names (`logo-claude`, `rocket`); the UI draws nothing for a
/// name it does not know.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelIcons {
    /// By family key (`claude`, `kimi`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub families: BTreeMap<String, String>,
    /// By model, as Hermes names it (`claude-sonnet-5-5`, `qwen/qwen3.8-27b`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub models: BTreeMap<String, String>,
}

/// A family Talaria recognises: its key, what the screen calls it, the model name prefixes that
/// belong to it, and the logo offered first.
pub struct Family {
    pub key: &'static str,
    pub label: &'static str,
    prefixes: &'static [&'static str],
    pub logo: &'static str,
}

/// Longer prefixes are listed before shorter ones that would also match (`gemma` before `gem…`).
pub const FAMILIES: &[Family] = &[
    Family {
        key: "claude",
        label: "Claude",
        prefixes: &["claude"],
        logo: "logo-claude",
    },
    Family {
        key: "gpt",
        label: "OpenAI",
        prefixes: &["gpt", "chatgpt", "o1", "o3", "o4", "codex"],
        logo: "logo-openai",
    },
    Family {
        key: "gemini",
        label: "Gemini",
        prefixes: &["gemini", "gemma"],
        logo: "logo-gemini",
    },
    Family {
        key: "kimi",
        label: "Kimi",
        prefixes: &["kimi", "moonshot"],
        logo: "logo-kimi",
    },
    Family {
        key: "qwen",
        label: "Qwen",
        prefixes: &["qwen", "qwq"],
        logo: "logo-qwen",
    },
    Family {
        key: "deepseek",
        label: "DeepSeek",
        prefixes: &["deepseek"],
        logo: "logo-deepseek",
    },
    Family {
        key: "grok",
        label: "Grok",
        prefixes: &["grok"],
        logo: "logo-grok",
    },
    Family {
        key: "mistral",
        label: "Mistral",
        prefixes: &[
            "mistral",
            "mixtral",
            "codestral",
            "devstral",
            "magistral",
            "ministral",
        ],
        logo: "logo-mistral",
    },
    Family {
        key: "minimax",
        label: "MiniMax",
        prefixes: &["minimax", "abab"],
        logo: "logo-minimax",
    },
    Family {
        key: "glm",
        label: "GLM",
        prefixes: &["glm", "chatglm"],
        logo: "logo-zhipu",
    },
    Family {
        key: "llama",
        label: "Llama",
        prefixes: &["llama", "meta-llama"],
        logo: "logo-meta",
    },
    Family {
        key: "nemotron",
        label: "Nemotron",
        prefixes: &["nemotron", "nvidia"],
        logo: "logo-nvidia",
    },
    Family {
        key: "hermes",
        label: "Hermes",
        prefixes: &["hermes", "nous"],
        logo: "logo-nousresearch",
    },
    Family {
        key: "command",
        label: "Cohere",
        prefixes: &["command", "cohere"],
        logo: "logo-cohere",
    },
    Family {
        key: "sonar",
        label: "Perplexity",
        prefixes: &["sonar", "perplexity"],
        logo: "logo-perplexity",
    },
];

/// Every logo the picker offers, in its order.
pub const LOGOS: &[&str] = &[
    "logo-claude",
    "logo-openai",
    "logo-gemini",
    "logo-kimi",
    "logo-qwen",
    "logo-deepseek",
    "logo-grok",
    "logo-mistral",
    "logo-minimax",
    "logo-zhipu",
    "logo-zai",
    "logo-meta",
    "logo-nvidia",
    "logo-nousresearch",
    "logo-ollama",
    "logo-lmstudio",
    "logo-openrouter",
    "logo-cohere",
    "logo-perplexity",
];

/// The model's own name: what follows a vendor or router prefix (`qwen/qwen3.8-27b` →
/// `qwen3.8-27b`), lower case.
fn bare(model: &str) -> String {
    model
        .trim()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// The family a model belongs to: a recognised one by its name's start, otherwise the letters it
/// starts with (`phi-5` → `phi`). None for a name with no leading letters.
pub fn family(model: &str) -> Option<String> {
    let name = bare(model);
    if let Some(f) = FAMILIES
        .iter()
        .find(|f| f.prefixes.iter().any(|p| name.starts_with(p)))
    {
        return Some(f.key.to_owned());
    }
    let letters: String = name
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    (letters.len() >= 2).then_some(letters)
}

/// What the screen calls a family.
pub fn family_label(key: &str) -> String {
    FAMILIES.iter().find(|f| f.key == key).map_or_else(
        || {
            let mut c = key.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        },
        |f| f.label.to_owned(),
    )
}

/// The logo offered first for a family, when Talaria recognises it.
pub fn suggested_logo(key: &str) -> Option<&'static str> {
    FAMILIES.iter().find(|f| f.key == key).map(|f| f.logo)
}

impl ModelIcons {
    pub fn is_empty(&self) -> bool {
        self.families.is_empty() && self.models.is_empty()
    }

    /// The icon for a session's model: the model's own choice, else its family's, else none.
    pub fn icon_for(&self, model: Option<&str>) -> Option<&str> {
        let model = model.map(str::trim).filter(|m| !m.is_empty())?;
        let chosen = match self.models.get(model) {
            Some(own) => Some(own.as_str()),
            None => self.family_icon(&family(model)?),
        };
        chosen.filter(|i| *i != NO_ICON)
    }

    /// What a family shows: the user's choice (which may be [`NO_ICON`]), else its maker's logo.
    pub fn family_icon(&self, key: &str) -> Option<&str> {
        self.families
            .get(key)
            .map(String::as_str)
            .or_else(|| suggested_logo(key))
    }

    /// Sets or clears (None) a family's icon.
    pub fn set_family(&mut self, key: &str, icon: Option<&str>) {
        match icon {
            Some(i) => self.families.insert(key.to_owned(), i.to_owned()),
            None => self.families.remove(key),
        };
    }

    /// Sets or clears (None) one model's own icon.
    pub fn set_model(&mut self, model: &str, icon: Option<&str>) {
        match icon {
            Some(i) => self.models.insert(model.to_owned(), i.to_owned()),
            None => self.models.remove(model),
        };
    }
}

/// The models to list on the screen, grouped by family (sorted by label, then model name), from the
/// models the sessions use and any the user already chose an icon for.
pub fn grouped<'a>(
    seen: impl IntoIterator<Item = &'a str>,
    icons: &ModelIcons,
) -> Vec<(String, Vec<String>)> {
    let mut by: BTreeMap<String, std::collections::BTreeSet<String>> = BTreeMap::new();
    let models = seen
        .into_iter()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .map(str::to_owned)
        .chain(icons.models.keys().cloned());
    for m in models {
        if let Some(f) = family(&m) {
            by.entry(f).or_default().insert(m);
        }
    }
    for f in icons.families.keys() {
        by.entry(f.clone()).or_default();
    }
    let mut out: Vec<(String, Vec<String>)> = by
        .into_iter()
        .map(|(f, ms)| (f, ms.into_iter().collect()))
        .collect();
    out.sort_by_key(|(f, _)| family_label(f).to_ascii_lowercase());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_come_from_the_model_name_without_its_vendor() {
        assert_eq!(family("claude-sonnet-5-5").as_deref(), Some("claude"));
        assert_eq!(
            family("anthropic/claude-opus-5-5").as_deref(),
            Some("claude")
        );
        assert_eq!(family("kimi-k3").as_deref(), Some("kimi"));
        assert_eq!(family("moonshotai/Kimi-K3").as_deref(), Some("kimi"));
        assert_eq!(family("qwen/qwen3.8-27b").as_deref(), Some("qwen"));
        assert_eq!(family("openai/gpt-5.5").as_deref(), Some("gpt"));
        assert_eq!(family("o4-mini").as_deref(), Some("gpt"));
        assert_eq!(family("meta-llama/Llama-5-70B").as_deref(), Some("llama"));
        assert_eq!(family("glm-5").as_deref(), Some("glm"));
        assert_eq!(family("phi-5-mini").as_deref(), Some("phi"));
        assert_eq!(family("7b-instruct"), None);
        assert_eq!(family(""), None);
        assert_eq!(family_label("kimi"), "Kimi");
        assert_eq!(family_label("phi"), "Phi");
    }

    #[test]
    fn a_model_choice_beats_its_family_and_known_families_show_their_logo() {
        let mut icons = ModelIcons::default();
        assert_eq!(
            icons.icon_for(Some("claude-sonnet-5-5[1m]")),
            Some("logo-claude")
        );
        assert_eq!(icons.icon_for(Some("kimi-k3")), Some("logo-kimi"));
        assert_eq!(icons.icon_for(Some("phi-5")), None);
        icons.set_family("claude", Some(NO_ICON));
        assert_eq!(icons.icon_for(Some("claude-sonnet-5-5")), None);
        icons.set_family("phi", Some("rocket"));
        assert_eq!(icons.icon_for(Some("phi-5")), Some("rocket"));
        icons.set_family("kimi", Some(NO_ICON));
        icons.set_family("claude", Some("logo-claude"));
        assert_eq!(
            icons.icon_for(Some("claude-sonnet-5-5")),
            Some("logo-claude")
        );
        assert_eq!(
            icons.icon_for(Some("anthropic/claude-haiku-5-5")),
            Some("logo-claude")
        );
        icons.set_model("claude-haiku-5-5", Some("zap"));
        assert_eq!(icons.icon_for(Some("claude-haiku-5-5")), Some("zap"));
        assert_eq!(
            icons.icon_for(Some("claude-sonnet-5-5")),
            Some("logo-claude")
        );
        assert_eq!(icons.icon_for(Some("kimi-k3")), None);
        assert_eq!(icons.icon_for(None), None);
        icons.set_family("claude", None);
        assert_eq!(
            icons.icon_for(Some("claude-sonnet-5-5")),
            Some("logo-claude")
        );
        assert_eq!(icons.icon_for(Some("claude-haiku-5-5")), Some("zap"));
        icons.set_model("claude-haiku-5-5", Some(NO_ICON));
        assert_eq!(icons.icon_for(Some("claude-haiku-5-5")), None);
    }

    #[test]
    fn choices_round_trip_and_an_empty_set_is_not_written() {
        let mut icons = ModelIcons::default();
        assert_eq!(serde_json::to_string(&icons).unwrap(), "{}");
        icons.set_family("kimi", Some("logo-kimi"));
        let back: ModelIcons =
            serde_json::from_str(&serde_json::to_string(&icons).unwrap()).unwrap();
        assert_eq!(back, icons);
    }

    #[test]
    fn the_screen_groups_seen_models_by_family() {
        let mut icons = ModelIcons::default();
        icons.set_family("gemini", Some("logo-gemini"));
        let g = grouped(
            [
                "kimi-k3",
                "claude-sonnet-5-5",
                "claude-opus-5-5",
                "kimi-k3",
                " ",
            ],
            &icons,
        );
        let keys: Vec<&str> = g.iter().map(|(f, _)| f.as_str()).collect();
        assert_eq!(keys, ["claude", "gemini", "kimi"]);
        assert_eq!(g[0].1, ["claude-opus-5-5", "claude-sonnet-5-5"]);
        assert!(g[1].1.is_empty());
        assert_eq!(suggested_logo("kimi"), Some("logo-kimi"));
    }
}
