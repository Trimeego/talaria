//! "Install Command Line Tool…": a `talaria` link in `~/.local/bin` to the app's own executable.
//! Only from the menu, never silently, and never over a file that is not already Talaria's link.

use std::path::{Path, PathBuf};

pub fn default_bin_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".local/bin")
}

/// Whether `<dir>/talaria` runs something.
pub fn installed(dir: &Path) -> bool {
    dir.join("talaria").exists()
}

/// Links `<dir>/talaria` to `exe`. Returns what happened in plain words, or why it did not.
pub fn install_link(exe: &Path, dir: &Path) -> Result<String, String> {
    let link = dir.join("talaria");
    let shown = link.display();
    match std::fs::symlink_metadata(&link) {
        Ok(meta) if meta.file_type().is_symlink() => {
            let target = std::fs::read_link(&link).map_err(|e| e.to_string())?;
            if target == exe {
                return Ok(format!("{shown} is already installed."));
            }
            // An older Talaria link (another build or location) is ours to update; anything else is not.
            let ours = target.file_name().is_some_and(|n| n == "talaria")
                && target.to_string_lossy().contains("Talaria");
            if !ours {
                return Err(format!(
                    "{shown} already links to {}; it was left alone.",
                    target.display()
                ));
            }
            std::fs::remove_file(&link).map_err(|e| e.to_string())?;
        }
        Ok(_) => {
            return Err(format!(
                "{shown} already exists and is not a link; it was left alone."
            ));
        }
        Err(_) => {}
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    std::os::unix::fs::symlink(exe, &link).map_err(|e| format!("could not link {shown}: {e}"))?;
    Ok(format!(
        "Installed {shown}. If `talaria` is not found, add {} to your PATH.",
        dir.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "talaria-install-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn links_once_updates_its_own_link_and_never_replaces_others() {
        let root = temp();
        let exe = root.join("Talaria.app/Contents/MacOS/talaria");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, b"").unwrap();
        let bin = root.join("bin");
        assert!(install_link(&exe, &bin).unwrap().starts_with("Installed"));
        assert_eq!(std::fs::read_link(bin.join("talaria")).unwrap(), exe);
        assert!(install_link(&exe, &bin)
            .unwrap()
            .contains("already installed"));

        // A newer build elsewhere replaces the older Talaria link.
        let exe2 = root.join("Other/Talaria.app/Contents/MacOS/talaria");
        std::fs::create_dir_all(exe2.parent().unwrap()).unwrap();
        std::fs::write(&exe2, b"").unwrap();
        assert!(install_link(&exe2, &bin).is_ok());
        assert_eq!(std::fs::read_link(bin.join("talaria")).unwrap(), exe2);

        // Someone else's file or link is left alone.
        std::fs::remove_file(bin.join("talaria")).unwrap();
        std::fs::write(bin.join("talaria"), b"#!/bin/sh\n").unwrap();
        assert!(install_link(&exe, &bin).is_err());
        std::fs::remove_file(bin.join("talaria")).unwrap();
        std::os::unix::fs::symlink("/usr/bin/true", bin.join("talaria")).unwrap();
        assert!(install_link(&exe, &bin).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
