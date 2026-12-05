//! The icons a project can wear: Lucide's whole set and Font Awesome Free's brand logos, in one
//! catalog (`talaria-ui/assets/icons/catalog.tsv`, made by `scripts/icon-catalog.py`). Parsing,
//! search, and, for a pick Hermes Desktop cannot draw, the closest of Desktop's own icons, which is
//! what Talaria writes to Hermes's project record (Desktop shows that; Talaria shows the pick).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// A Font Awesome brand logo's name starts with this.
pub const BRAND: &str = "fa-";

/// One icon: its name (a file name, `fa-` for a logo), the words it is found by, its SVG.
pub struct Entry<'a> {
    pub name: &'a str,
    pub words: Vec<&'a str>,
    pub svg: &'a str,
}

pub struct Catalog<'a> {
    pub entries: Vec<Entry<'a>>,
    index: HashMap<&'a str, usize>,
}

impl<'a> Catalog<'a> {
    /// Lines of `name<TAB>words<TAB>svg`; `#` lines and anything malformed are skipped.
    pub fn parse(text: &'a str) -> Self {
        let mut entries = Vec::new();
        for line in text.lines() {
            if line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            let (Some(name), Some(words), Some(svg)) = (parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            if name.is_empty() || !svg.starts_with("<svg") {
                continue;
            }
            entries.push(Entry {
                name,
                words: words.split(' ').filter(|w| !w.is_empty()).collect(),
                svg,
            });
        }
        let index = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (e.name, i))
            .collect();
        Self { entries, index }
    }

    pub fn get(&self, name: &str) -> Option<&Entry<'a>> {
        self.index.get(name).map(|&i| &self.entries[i])
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Icons matching every word of `query`, best first (name before keywords, whole words before
    /// beginnings), at most `limit`, with how many matched in all.
    pub fn search(&self, query: &str, limit: usize) -> (Vec<&'a str>, usize) {
        let terms: Vec<String> = query
            .split_whitespace()
            .map(str::to_lowercase)
            .filter(|t| !t.is_empty())
            .collect();
        if terms.is_empty() {
            return (Vec::new(), 0);
        }
        let mut hits: Vec<(u32, bool, usize, &'a str)> = self
            .entries
            .iter()
            .filter_map(|e| {
                let mut total = 0;
                for t in &terms {
                    total += score(e, t)?;
                }
                let brand = e.name.starts_with(BRAND);
                Some((total, brand, e.name.len(), e.name))
            })
            .collect();
        hits.sort();
        let count = hits.len();
        (
            hits.into_iter().take(limit).map(|(.., n)| n).collect(),
            count,
        )
    }

    /// The codicon of the one of `choices` (codicon, Lucide name) most like `name`: itself when it
    /// is one of them, else the one sharing the most search words. None when nothing is alike.
    pub fn closest(
        &self,
        name: &str,
        choices: &[(&'static str, &'static str)],
    ) -> Option<&'static str> {
        if let Some((codicon, _)) = choices.iter().find(|(_, l)| *l == name) {
            return Some(codicon);
        }
        let mine = self.get(name)?;
        let generic = ["brand", "logo"];
        let best = choices
            .iter()
            .filter_map(|(codicon, lucide)| {
                let theirs = self.get(lucide)?;
                let shared = mine
                    .words
                    .iter()
                    .filter(|w| !generic.contains(w) && theirs.words.contains(w))
                    .count();
                (shared > 0).then_some((shared, *codicon))
            })
            // The first of equals wins: `choices` is in Desktop's own order.
            .fold(None::<(usize, &'static str)>, |acc, c| match acc {
                Some(a) if a.0 >= c.0 => Some(a),
                _ => Some(c),
            });
        best.map(|(_, c)| c)
    }
}

fn score(e: &Entry, t: &str) -> Option<u32> {
    let name = e.name.strip_prefix(BRAND).unwrap_or(e.name);
    if name == t {
        Some(0)
    } else if name.starts_with(t) {
        Some(1)
    } else if name.split('-').any(|p| p.starts_with(t)) {
        Some(2)
    } else if e.words.contains(&t) {
        Some(3)
    } else if e.words.iter().any(|w| w.starts_with(t)) {
        Some(4)
    } else if t.len() >= 3 && name.contains(t) {
        Some(5)
    } else {
        None
    }
}

/// How an icon is named to people: `folder-git-2` → "folder git 2", a logo → "github logo".
pub fn label(name: &str) -> String {
    match name.strip_prefix(BRAND) {
        Some(n) => format!("{} logo", n.replace('-', " ")),
        None => name.replace('-', " "),
    }
}

/// A project's icon chosen in Talaria, kept beside the state file (per profile, by project id).
/// `hermes` is the codicon written to Hermes with it; once Hermes holds another (Desktop changed
/// it), Hermes's wins and this is forgotten.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectIcon {
    pub icon: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hermes: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# header\n\
rocket\trocket release launch space deploy\t<svg a/>\n\
flask-conical\tflask conical science lab experiment\t<svg b/>\n\
folder-git-2\tfolder git 2 repository code version control\t<svg c/>\n\
house\thouse home living\t<svg d/>\n\
fa-github\tgithub code git repository version control brand logo\t<svg e/>\n\
fa-docker\tdocker container brand logo\t<svg f/>\n\
broken line\n\
nosvg\twords\tnot svg\n";

    const CHOICES: &[(&str, &str)] = &[
        ("rocket", "rocket"),
        ("beaker", "flask-conical"),
        ("repo", "folder-git-2"),
        ("home", "house"),
    ];

    #[test]
    fn parses_and_skips_bad_lines() {
        let c = Catalog::parse(TEXT);
        assert_eq!(c.len(), 6);
        assert_eq!(c.get("fa-github").unwrap().svg, "<svg e/>");
        assert!(c.get("nosvg").is_none());
    }

    #[test]
    fn search_ranks_names_before_keywords_and_needs_every_word() {
        let c = Catalog::parse(TEXT);
        assert_eq!(c.search("git", 10).0, vec!["fa-github", "folder-git-2"]);
        assert_eq!(c.search("github", 10).0, vec!["fa-github"]);
        // "repository" is a keyword of both; Lucide's comes before the logo.
        assert_eq!(
            c.search("repository", 10).0,
            vec!["folder-git-2", "fa-github"]
        );
        assert_eq!(c.search("version control", 10).0.len(), 2);
        assert_eq!(c.search("rocket docker", 10).0.len(), 0);
        assert_eq!(c.search("LAUNCH", 10).0, vec!["rocket"]);
        assert_eq!(c.search("   ", 10), (vec![], 0));
        let (first, all) = c.search("f", 1);
        assert_eq!((first.len(), all > 1), (1, true));
    }

    #[test]
    fn closest_desktop_icon() {
        let c = Catalog::parse(TEXT);
        assert_eq!(c.closest("flask-conical", CHOICES), Some("beaker"));
        assert_eq!(c.closest("fa-github", CHOICES), Some("repo"));
        // Only "brand logo" in common with anything: nothing alike.
        assert_eq!(c.closest("fa-docker", CHOICES), None);
        assert_eq!(c.closest("no-such", CHOICES), None);
    }

    #[test]
    fn labels() {
        assert_eq!(label("folder-git-2"), "folder git 2");
        assert_eq!(label("fa-github"), "github logo");
    }
}
