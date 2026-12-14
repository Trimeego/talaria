//! Icons: Lucide SVGs (ISC, `assets/icons/LICENSE-lucide`) compiled into the binary and drawn tinted
//! by gpui. Hermes Desktop names project icons with VS Code codicon names; [`project_icon`] maps
//! those to the Lucide icon that looks the same, so a project shows the same picture in both apps.
//! A project can also wear anything in [`CATALOG`]: all of Lucide and Font Awesome Free's brand
//! logos (CC BY 4.0, `assets/icons/LICENSE-fontawesome`), searched by name and keyword.

use std::borrow::Cow;
use std::sync::LazyLock;

use talaria_core::icon_catalog::Catalog;

/// Every icon a project can wear (`scripts/icon-catalog.py` makes the file).
pub static CATALOG: LazyLock<Catalog<'static>> =
    LazyLock::new(|| Catalog::parse(include_str!("../assets/icons/catalog.tsv")));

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
    "mic",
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
    ICONS.iter().any(|(k, _)| *k == name) || CATALOG.get(name).is_some()
}

/// The app's assets: `icons/<name>.svg`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let name = path
            .strip_prefix("icons/")
            .and_then(|p| p.strip_suffix(".svg"));
        Ok(name.and_then(|n| {
            ICONS
                .iter()
                .find(|(k, _)| *k == n)
                .map(|(_, bytes)| Cow::Borrowed(*bytes))
                .or_else(|| CATALOG.get(n).map(|e| Cow::Borrowed(e.svg.as_bytes())))
        }))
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
    ("organization", "building-complex"),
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

/// What a project shows: the icon chosen in Talaria while Hermes still holds what was written
/// with it, else Hermes's own codicon drawn as Lucide.
pub fn project_picture(
    state: &talaria_core::app::AppState,
    p: &talaria_core::projects::ProjectSummary,
) -> String {
    state
        .own_icon(p)
        .filter(|n| is_icon(n))
        .map_or_else(|| project_icon(p.icon.as_deref()).to_owned(), str::to_owned)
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
        // The catalog: all of Lucide (the hand-listed ones too) and the brand logos.
        assert!(CATALOG.len() > 2500, "{}", CATALOG.len());
        assert!(is_icon("fa-github") && is_icon("rocket"));
        for (_, lucide) in PROJECT_ICONS {
            assert!(
                CATALOG.get(lucide).is_some(),
                "{lucide} is not in the catalog"
            );
        }
        let svg = Assets.load("icons/fa-docker.svg").unwrap().unwrap();
        assert!(svg.starts_with(b"<svg") && svg.windows(12).any(|w| w == b"Font Awesome"));
    }
}
