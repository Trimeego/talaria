//! The Claude Code skill for artifacts (ADR 0016 amendment): `claude-skill/talaria-artifacts/SKILL.md`,
//! bundled in Talaria and copied to `~/.claude/skills/talaria-artifacts/` when the user asks. It sends
//! Claude Code to `hermes artifacts guide`, so the rules live in one place (the plugin). Each copy
//! Talaria writes leaves a fingerprint beside it, so a later Talaria replaces an untouched older copy on
//! its own (`keep_current`, at startup) and only offers to replace one the user edited.

use std::path::{Path, PathBuf};

pub const SKILL: &str = include_str!("../../../claude-skill/talaria-artifacts/SKILL.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillState {
    Missing,
    /// The same text Talaria bundles.
    Current,
    /// An older Talaria's copy, untouched: replaced at startup without asking.
    Stale,
    /// A copy the user changed (or one Talaria did not write): Update replaces it, on a click.
    Edited,
}

/// FNV-1a, 64 bits: a fingerprint that stays the same across Rust versions (unlike `DefaultHasher`).
fn fingerprint(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn marker(home: &Path) -> PathBuf {
    home.join(".claude/skills/talaria-artifacts/.talaria-installed")
}

pub fn path(home: &Path) -> PathBuf {
    home.join(".claude/skills/talaria-artifacts/SKILL.md")
}

pub fn state(home: &Path) -> SkillState {
    match std::fs::read_to_string(path(home)) {
        Ok(text) if text == SKILL => SkillState::Current,
        Ok(text) => match std::fs::read_to_string(marker(home)) {
            Ok(m) if m.trim() == fingerprint(&text) => SkillState::Stale,
            _ => SkillState::Edited,
        },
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
    std::fs::rename(tmp, p)?;
    std::fs::write(marker(home), fingerprint(SKILL))
}

/// At startup: replaces an untouched copy an older Talaria wrote. Installs nothing new and leaves an
/// edited copy alone. True when it replaced one.
pub fn keep_current(home: &Path) -> bool {
    state(home) == SkillState::Stale && install(home).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_then_an_edit_reads_as_different() {
        let home = std::env::temp_dir().join(format!("talaria-skill-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(state(&home), SkillState::Missing);
        assert!(!keep_current(&home), "nothing is installed without a click");
        assert_eq!(state(&home), SkillState::Missing);
        install(&home).unwrap();
        assert_eq!(state(&home), SkillState::Current);
        // An older Talaria's copy, untouched: replaced on its own.
        let old = "---\nname: talaria-artifacts\nold\n";
        std::fs::write(path(&home), old).unwrap();
        std::fs::write(marker(&home), fingerprint(old)).unwrap();
        assert_eq!(state(&home), SkillState::Stale);
        assert!(keep_current(&home));
        assert_eq!(state(&home), SkillState::Current);
        // The user's edit: left alone until they choose Update.
        std::fs::write(path(&home), "mine").unwrap();
        assert_eq!(state(&home), SkillState::Edited);
        assert!(!keep_current(&home));
        assert_eq!(std::fs::read_to_string(path(&home)).unwrap(), "mine");
        install(&home).unwrap();
        assert_eq!(state(&home), SkillState::Current);
        assert!(SKILL.starts_with("---\nname: talaria-artifacts\n"));
        let _ = std::fs::remove_dir_all(&home);
    }
}
