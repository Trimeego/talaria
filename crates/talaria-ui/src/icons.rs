//! Icons: Lucide SVGs (ISC, `assets/icons/LICENSE-lucide`) compiled into the binary and drawn tinted
//! by gpui. Hermes Desktop names project icons with VS Code codicon names; [`project_icon`] maps
//! those to the Lucide icon that looks the same, so a project shows the same picture in both apps.

use std::borrow::Cow;

use gpui::{px, svg, AssetSource, Hsla, SharedString, Styled, Svg};

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../assets/icons/", $name, ".svg")))),*
        ];
    };
}

icons!(
    "folder",
    "folder-git-2",
    "git-branch",
    "undo-2",
    "pin",
    "file-text",
    "file",
    "external-link",
    "history",
    "x",
    "house",
    "terminal",
    "columns-2",
    "rows-2",
    "maximize-2",
    "minimize-2",
    "settings",
    "panel-left",
    "panel-right",
    "panel-left-close",
    "chevron-left",
    "chevron-down",
    "chevron-right",
    "plus",
    "clock",
    "archive",
    "inbox",
    "layers",
    "library",
    "rocket",
    "flask-conical",
    "flame",
    "star",
    "heart",
    "zap",
    "target",
    "lightbulb",
    "wrench",
    "monitor",
    "smartphone",
    "gauge",
    "globe",
    "radio",
    "cloud",
    "database",
    "package",
    "book",
    "building-2",
    "bug",
    "shield",
    "key-round",
    "gift",
    "telescope",
    "layout-dashboard",
    "ellipsis",
    "bot",
    // Model makers' logos (Lobe Icons, MIT, `assets/icons/LICENSE-lobe-icons`).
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
);

/// Whether an icon name is bundled (a saved choice this build does not know draws nothing).
pub fn is_icon(name: &str) -> bool {
    ICONS.iter().any(|(k, _)| *k == name)
}

/// The app's assets: `icons/<name>.svg`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let name = path
            .strip_prefix("icons/")
            .and_then(|p| p.strip_suffix(".svg"));
        Ok(name
            .and_then(|n| ICONS.iter().find(|(k, _)| *k == n))
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(n, _)| SharedString::from(format!("icons/{n}.svg")))
            .filter(|p| p.starts_with(path))
            .collect())
    }
}

/// A Lucide icon by file name, `size` pixels square, drawn in `color`.
pub fn icon(name: &str, size: f32, color: impl Into<Hsla>) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size))
        .flex_none()
        .text_color(color.into())
}

/// The codicon names Hermes Desktop offers for a project, in its picker's order, with the Lucide
/// icon drawn for each.
pub const PROJECT_ICONS: &[(&str, &str)] = &[
    ("folder-library", "library"),
    ("repo", "folder-git-2"),
    ("rocket", "rocket"),
    ("beaker", "flask-conical"),
    ("flame", "flame"),
    ("star-full", "star"),
    ("heart", "heart"),
    ("zap", "zap"),
    ("target", "target"),
    ("lightbulb", "lightbulb"),
    ("tools", "wrench"),
    ("device-desktop", "monitor"),
    ("device-mobile", "smartphone"),
    ("terminal", "terminal"),
    ("dashboard", "gauge"),
    ("globe", "globe"),
    ("broadcast", "radio"),
    ("cloud", "cloud"),
    ("database", "database"),
    ("package", "package"),
    ("book", "book"),
    ("organization", "building-2"),
    ("bug", "bug"),
    ("shield", "shield"),
    ("key", "key-round"),
    ("gift", "gift"),
    ("telescope", "telescope"),
    ("home", "house"),
];

/// The Lucide icon for a project's stored codicon name; a plain folder when it has none (or one
/// this build does not know).
pub fn project_icon(codicon: Option<&str>) -> &'static str {
    codicon
        .and_then(|c| PROJECT_ICONS.iter().find(|(k, _)| *k == c))
        .map_or("folder", |(_, v)| v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_project_icon_and_ui_icon_is_bundled() {
        for (_, lucide) in PROJECT_ICONS {
            assert!(
                Assets
                    .load(&format!("icons/{lucide}.svg"))
                    .unwrap()
                    .is_some(),
                "{lucide} is not bundled"
            );
        }
        for logo in talaria_core::model_icons::LOGOS {
            assert!(is_icon(logo), "{logo} is not bundled");
        }
        for f in talaria_core::model_icons::FAMILIES {
            assert!(is_icon(f.logo), "{} is not bundled", f.logo);
        }
        assert!(!is_icon("logo-nope"));
        assert_eq!(project_icon(Some("beaker")), "flask-conical");
        assert_eq!(project_icon(Some("no-such-codicon")), "folder");
        assert_eq!(project_icon(None), "folder");
        assert!(Assets.load("icons/../secret.svg").unwrap().is_none());
    }
}
