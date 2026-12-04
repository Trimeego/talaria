//! The Claude Code skill for artifacts (ADR 0016 amendment): `claude-skill/talaria-artifacts/SKILL.md`,
//! bundled in Talaria and copied to `~/.claude/skills/talaria-artifacts/` when the user asks. It sends
//! Claude Code to `hermes artifacts guide`, so the rules live in one place (the plugin).

use std::path::{Path, PathBuf};

pub const SKILL: &str = include_str!("../../../claude-skill/talaria-artifacts/SKILL.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillState {
    Missing,
    /// The same text Talaria bundles.
    Current,
    /// Another text: an older Talaria's, or the user's own edit. Updating replaces it.
    Different,
}

pub fn path(home: &Path) -> PathBuf {
    home.join(".claude/skills/talaria-artifacts/SKILL.md")
}

pub fn state(home: &Path) -> SkillState {
    match std::fs::read_to_string(path(home)) {
        Ok(text) if text == SKILL => SkillState::Current,
        Ok(_) => SkillState::Different,
        Err(_) => SkillState::Missing,
    }
}

/// Writes the bundled skill (the user clicked Install or Update).
pub fn install(home: &Path) -> std::io::Result<()> {
    let p = path(home);
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = p.with_extension("md.tmp");
    std::fs::write(&tmp, SKILL)?;
    std::fs::rename(tmp, p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_then_an_edit_reads_as_different() {
        let home = std::env::temp_dir().join(format!("talaria-skill-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(state(&home), SkillState::Missing);
        install(&home).unwrap();
        assert_eq!(state(&home), SkillState::Current);
        std::fs::write(path(&home), "mine").unwrap();
        assert_eq!(state(&home), SkillState::Different);
        install(&home).unwrap();
        assert_eq!(state(&home), SkillState::Current);
        assert!(SKILL.starts_with("---\nname: talaria-artifacts\n"));
        let _ = std::fs::remove_dir_all(&home);
    }
}
