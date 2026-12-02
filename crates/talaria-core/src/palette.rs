//! Matching for the command palette (⌘K): which entries a typed query keeps, best first. gpui-free.

/// How well `query` matches `label`, or `None` when it does not. Every query character must appear
/// in order (case ignored). Higher is better: a match at the start of the label or of a word, and
/// characters that run together, score more; a shorter label wins a tie.
pub fn score(query: &str, label: &str) -> Option<i64> {
    let q: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect();
    if q.is_empty() {
        return Some(0);
    }
    let l: Vec<char> = label.chars().flat_map(char::to_lowercase).collect();
    // A contiguous match is the strongest signal; prefer it over a scattered one.
    let joined: String = q.iter().collect();
    let hay: String = l.iter().collect();
    if let Some(at) = hay.find(&joined) {
        let char_at = hay[..at].chars().count();
        let word_start = char_at == 0 || !l[char_at - 1].is_alphanumeric();
        return Some(
            1000 + if char_at == 0 { 300 } else { 0 } + if word_start { 200 } else { 0 }
                - l.len() as i64,
        );
    }
    let mut s = 0i64;
    let mut qi = 0;
    let mut prev: Option<usize> = None;
    for (i, c) in l.iter().enumerate() {
        if qi < q.len() && *c == q[qi] {
            let word_start = i == 0 || !l[i - 1].is_alphanumeric();
            s += if word_start { 30 } else { 5 };
            if prev.is_some_and(|p| p + 1 == i) {
                s += 15;
            }
            prev = Some(i);
            qi += 1;
        }
    }
    (qi == q.len()).then(|| s - l.len() as i64)
}

/// Indices of the labels `query` keeps, best first; ties keep their original order.
pub fn rank<'a>(query: &str, labels: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let mut hits: Vec<(i64, usize)> = labels
        .into_iter()
        .enumerate()
        .filter_map(|(i, l)| score(query, l).map(|s| (s, i)))
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    hits.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_query_keeps_everything_in_order() {
        assert_eq!(rank("", ["b", "a", "c"]), [0, 1, 2]);
    }

    #[test]
    fn letters_must_appear_in_order() {
        assert!(score("nws", "New session").is_some());
        assert!(score("swn", "New session").is_none());
        assert!(score("NEW", "new session").is_some(), "case is ignored");
    }

    #[test]
    fn contiguous_and_word_start_matches_rank_first() {
        let labels = [
            "Export as Markdown…",
            "Open Inbox",
            "Switch to profile: work",
            "Fix the inbox poller",
        ];
        let r = rank("inbox", labels);
        assert_eq!(r[0], 1, "word-start contiguous match, shorter label");
        assert_eq!(r[1], 3);
        assert_eq!(r.len(), 2);
        assert_eq!(rank("wrk", labels), [2]);
        assert_eq!(
            rank("ex md", labels)[0],
            0,
            "spaces in the query are ignored"
        );
    }
}
