//! Code editors a project can be opened in (its ⋯ menu): only the ones installed on this Mac are
//! offered.

use std::path::{Path, PathBuf};

/// An editor Talaria knows how to open a folder in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeEditor {
    /// What the menu says: "Open in <label>".
    pub label: &'static str,
    /// The app's bundle name, without `.app`.
    pub app: &'static str,
}

/// In menu order. A Preview build is offered only when the release is not installed.
pub const KNOWN: &[CodeEditor] = &[
    CodeEditor {
        label: "Cursor",
        app: "Cursor",
    },
    CodeEditor {
        label: "Zed",
        app: "Zed",
    },
    CodeEditor {
        label: "Zed Preview",
        app: "Zed Preview",
    },
];

/// Where apps are installed: the system and user Applications folders, and Setapp's.
fn app_dirs(home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/Applications/Setapp"),
    ];
    if let Some(home) = home {
        dirs.push(home.join("Applications"));
    }
    dirs
}

/// The known editors installed here, each with its app's path, in menu order. `exists` is the
/// file system check (a test passes its own).
pub fn installed(
    home: Option<&Path>,
    exists: impl Fn(&Path) -> bool,
) -> Vec<(CodeEditor, PathBuf)> {
    let dirs = app_dirs(home);
    let mut found: Vec<(CodeEditor, PathBuf)> = Vec::new();
    for e in KNOWN {
        if e.app == "Zed Preview" && found.iter().any(|(f, _)| f.app == "Zed") {
            continue;
        }
        if let Some(p) = dirs
            .iter()
            .map(|d| d.join(format!("{}.app", e.app)))
            .find(|p| exists(p))
        {
            found.push((*e, p));
        }
    }
    found
}

/// The editors installed on this Mac.
pub fn installed_here() -> Vec<(CodeEditor, PathBuf)> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    installed(home.as_deref(), |p| p.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(apps: &[&str]) -> Vec<&'static str> {
        let apps: Vec<PathBuf> = apps.iter().map(PathBuf::from).collect();
        installed(Some(Path::new("/Users/demo")), |p| {
            apps.iter().any(|a| a == p)
        })
        .into_iter()
        .map(|(e, _)| e.label)
        .collect()
    }

    #[test]
    fn only_installed_editors_are_offered() {
        assert!(with(&[]).is_empty());
        assert_eq!(with(&["/Applications/Zed.app"]), ["Zed"]);
        assert_eq!(
            with(&[
                "/Users/demo/Applications/Cursor.app",
                "/Applications/Zed.app"
            ]),
            ["Cursor", "Zed"]
        );
        assert_eq!(with(&["/Applications/Setapp/Cursor.app"]), ["Cursor"]);
    }

    #[test]
    fn zed_preview_only_without_zed() {
        assert_eq!(with(&["/Applications/Zed Preview.app"]), ["Zed Preview"]);
        assert_eq!(
            with(&["/Applications/Zed.app", "/Applications/Zed Preview.app"]),
            ["Zed"]
        );
    }
}
