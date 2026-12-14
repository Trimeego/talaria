//! Which commands may be allowed by voice. A misheard word must not be able to do harm, so this is a
//! short list of what is known to be safe; everything else, anything unrecognised included, takes a hand.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    /// May be allowed by voice, once, after it was read out.
    Low,
    /// Needs a tap or a click. Voice can still refuse it.
    High,
}

/// Programs with the subcommands that only look, build or test inside the project.
const SAFE: &[(&str, &[&str])] = &[
    ("ls", &[]),
    ("pwd", &[]),
    ("git", &["status", "diff", "log", "show"]),
    ("cargo", &["test", "check", "build", "clippy", "fmt"]),
    ("go", &["test", "vet", "build"]),
    ("npm", &["test"]),
    ("pytest", &[]),
    ("make", &["test", "check"]),
];
const SAFE_FLAGS: &[&str] = &[
    "-v",
    "-q",
    "-l",
    "-a",
    "-la",
    "-al",
    "--verbose",
    "--quiet",
    "--all",
    "--workspace",
    "--all-targets",
    "--release",
    "--lib",
    "--check",
    "--stat",
    "--oneline",
    "--cached",
    "--staged",
];

pub fn risk(command: &str) -> Risk {
    match safe(command) {
        true => Risk::Low,
        false => Risk::High,
    }
}

fn safe(command: &str) -> bool {
    let command = command.trim();
    // Short enough to be read out, and nothing a shell would treat as more than words.
    if command.chars().count() > 80
        || !command
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " -_./".contains(c))
    {
        return false;
    }
    let mut words = command.split(' ').filter(|w| !w.is_empty());
    let Some((_, subs)) = words
        .next()
        .and_then(|p| SAFE.iter().find(|(name, _)| *name == p))
    else {
        return false;
    };
    if !subs.is_empty() && !words.next().is_some_and(|s| subs.contains(&s)) {
        return false;
    }
    // More words after make's target are more targets.
    if command.starts_with("make ") {
        return words.next().is_none();
    }
    words.all(|w| match w.starts_with('-') {
        true => SAFE_FLAGS.contains(&w),
        // Inside the project: no absolute path, no way up, and no "..." where something was left out.
        // (Go's `./...` is a word of its own: every package here.)
        false => w == "./..." || (!w.starts_with('/') && !w.contains("..")),
    })
}
