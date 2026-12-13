//! What's new: `CHANGELOG.md`, compiled in. Its own comment says how entries are written.

use crate::manage::Panel;

const TEXT: &str = include_str!("../../../CHANGELOG.md");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    New,
    Better,
    Fixed,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::New => "New",
            Kind::Better => "Better",
            Kind::Fixed => "Fixed",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    pub title: String,
    pub text: String,
    /// An icon's name, or empty.
    pub icon: String,
}

impl Entry {
    /// The settings screen the entry points to ("Settings → Models").
    pub fn screen(&self) -> Option<Panel> {
        let (_, after) = self.text.split_once("Settings → ")?;
        Panel::ALL
            .into_iter()
            .find(|p| p.is_setting() && after.starts_with(p.label()))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Release {
    /// None is work not released yet.
    pub version: Option<String>,
    /// `2026-12-04`.
    pub date: String,
    pub headline: String,
    pub entries: Vec<(Kind, Vec<Entry>)>,
}

/// Every release with something in it, newest first.
pub fn releases() -> Vec<Release> {
    parse(TEXT)
}

fn parse(text: &str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            let (version, date) = h.split_once(" · ").unwrap_or((h, ""));
            out.push(Release {
                version: (version != "Unreleased").then(|| version.trim().to_owned()),
                date: date.trim().to_owned(),
                ..Default::default()
            });
            continue;
        }
        let Some(r) = out.last_mut() else { continue };
        if let Some(k) = line.strip_prefix("### ") {
            let kind = match k.trim() {
                "New" => Kind::New,
                "Fixed" => Kind::Fixed,
                _ => Kind::Better,
            };
            r.entries.push((kind, Vec::new()));
        } else if let Some((title, rest)) =
            line.strip_prefix("- **").and_then(|l| l.split_once("**"))
        {
            let (text, icon) = rest.split_once("<!--").unwrap_or((rest, ""));
            let icon = icon.trim_end().trim_end_matches("-->").trim();
            if let Some((_, list)) = r.entries.last_mut() {
                list.push(Entry {
                    title: title.trim_end_matches('.').to_owned(),
                    text: text.trim().to_owned(),
                    icon: icon.to_owned(),
                });
            }
        } else if r.entries.is_empty() && !line.trim().is_empty() {
            r.headline = line.trim().to_owned();
        }
    }
    for r in &mut out {
        r.entries.retain(|(_, list)| !list.is_empty());
    }
    out.retain(|r| !r.entries.is_empty());
    out
}

/// `2026-12-04` as "December 4, 2026".
pub fn long_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut p = iso.split('-').map(|n| n.parse::<usize>().ok());
    match (p.next().flatten(), p.next().flatten(), p.next().flatten()) {
        (Some(y), Some(m @ 1..=12), Some(d)) => format!("{} {d}, {y}", MONTHS[m - 1]),
        _ => iso.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fails when the version is bumped and "Unreleased" was not renamed to it. A beta keeps its news
    /// under "Unreleased", so there must be some.
    #[test]
    fn this_version_is_in_the_change_log() {
        let version = env!("CARGO_PKG_VERSION");
        assert!(
            releases()
                .iter()
                .any(|r| match version.contains("-beta.") {
                    true => r.version.is_none(),
                    false => r.version.as_deref() == Some(version),
                }),
            "CHANGELOG.md has no section for {version}: rename \"Unreleased\" to \"{version} · <date>\""
        );
    }

    #[test]
    fn every_entry_is_complete_and_links_lead_somewhere() {
        for line in TEXT.lines().filter(|l| l.starts_with("- ")) {
            assert!(
                line.starts_with("- **") && line.ends_with("-->"),
                "an entry is one line, `- **Title.** Text. <!-- icon -->`: {line}"
            );
        }
        for r in releases() {
            assert!(r.version.is_none() || long_date(&r.date) != r.date, "{r:?}");
            for e in r.entries.iter().flat_map(|(_, l)| l) {
                assert!(!e.title.is_empty() && !e.text.is_empty(), "{e:?}");
                assert!(
                    !e.text.contains("Settings → ") || e.screen().is_some(),
                    "{e:?}"
                );
            }
        }
    }

    #[test]
    fn reads_sections_headlines_and_icons() {
        let r = parse("# T\n\n## Unreleased\n\n## 1.2 · 2026-01-09\n\nHello.\n\n### Fixed\n\n- **It works.** Now. <!-- zap -->\n");
        assert_eq!(r.len(), 1, "an empty Unreleased is not shown");
        assert_eq!(
            (r[0].version.as_deref(), r[0].headline.as_str()),
            (Some("1.2"), "Hello.")
        );
        assert_eq!(long_date(&r[0].date), "January 9, 2026");
        let (kind, list) = &r[0].entries[0];
        assert_eq!(
            (*kind, list[0].title.as_str(), list[0].icon.as_str()),
            (Kind::Fixed, "It works", "zap")
        );
    }
}
