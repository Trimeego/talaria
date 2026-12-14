//! What an utterance means when no model is needed. Every rule matches the whole utterance, so "run it"
//! counts and "don't run it", or a story with "run it" in it, does not.

/// What the user said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// Silence, or only fillers.
    Nothing,
    /// "Mm-hm", "ok", "yes": I am listening. Never a permission.
    Backchannel,
    /// Meant for someone else in the room.
    NotYou,
    /// The action's own words: "run it", "allow it".
    Allow,
    /// "Send it": the message read back goes out.
    Send,
    Deny,
    Stop,
    Wait,
    Status,
    More,
    Repeat,
    Quiet,
    Other,
}

const FILLERS: &[&str] = &[
    "um", "uh", "er", "erm", "hmm", "hm", "well", "so", "like", "please", "talaria", "hey",
];
const AGREE: &[&str] = &[
    "yes", "yeah", "yep", "yup", "ok", "okay", "sure", "right", "alright", "mhm", "mm", "mmhmm",
    "mmhm", "uhhuh", "huh", "cool", "good", "great", "fine", "nice", "got", "it", "i", "see",
];
const ALLOW: &[&str] = &[
    "run it",
    "run that",
    "allow it",
    "allow that",
    "allow once",
    "allow it once",
    "approve it",
    "approve that",
    "go ahead and run it",
    "go ahead and run that",
    "go ahead and allow it",
    "you can run it",
];
const SEND: &[&str] = &[
    "send",
    "send it",
    "send that",
    "send it now",
    "go ahead and send it",
];
const DENY: &[&str] = &[
    "no",
    "nope",
    "nah",
    "deny",
    "deny it",
    "deny that",
    "denied",
    "reject it",
    "reject",
    "refuse",
    "don't",
    "dont",
    "do not",
    "never",
    "no way",
    "absolutely not",
    "cancel",
    "cancel it",
    "cancel that",
];
const STOP: &[&str] = &[
    "stop",
    "stop it",
    "stop that",
    "stop now",
    "abort",
    "halt",
    "shut up",
];
const WAIT: &[&str] = &[
    "wait",
    "hold on",
    "hang on",
    "not now",
    "later",
    "one moment",
    "one second",
    "give me a second",
    "wait a moment",
    "wait a second",
];
const STATUS: &[&str] = &[
    "status",
    "what's happening",
    "whats happening",
    "what is happening",
    "what's going on",
    "whats going on",
    "what is going on",
    "what's running",
    "whats running",
    "what is running",
    "what needs me",
];
const MORE: &[&str] = &[
    "more",
    "go on",
    "what else",
    "continue",
    "keep going",
    "and then",
    "tell me more",
];
const REPEAT: &[&str] = &[
    "repeat",
    "repeat that",
    "say that again",
    "say it again",
    "again",
    "what",
    "pardon",
    "sorry",
    "what was that",
    "come again",
];
const QUIET: &[&str] = &["quiet", "be quiet", "silence", "go quiet", "stay quiet"];
const NOT_YOU: &[&str] = &[
    "not you",
    "i wasn't talking to you",
    "i was not talking to you",
    "wasn't talking to you",
];

/// Lower case, apostrophes kept, everything else between words a space.
fn plain(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace('\u{2019}', "'")
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.trim_matches('\'').to_owned())
        .filter(|w| !w.is_empty())
        .collect()
}

/// A word that refuses, anywhere in the utterance, means it is no permission.
fn refuses(words: &[String]) -> bool {
    words.iter().any(|w| {
        matches!(
            w.as_str(),
            "no" | "not" | "nope" | "never" | "stop" | "wait" | "deny" | "cancel" | "dont" | "nah"
        ) || w.ends_with("n't")
    })
}

pub fn understand(text: &str) -> Said {
    let all = plain(text);
    let mut words: Vec<&str> = all.iter().map(String::as_str).collect();
    words.retain(|w| !FILLERS.contains(w));
    if words.is_empty() {
        return Said::Nothing;
    }
    let is = |set: &[&str], words: &[&str]| set.contains(&words.join(" ").as_str());
    // A refusal said more than once, or with a politeness around it, is still one.
    let mut core = words.clone();
    core.dedup();
    for (set, said) in [
        (DENY, Said::Deny),
        (STOP, Said::Stop),
        (WAIT, Said::Wait),
        (NOT_YOU, Said::NotYou),
        (STATUS, Said::Status),
        (MORE, Said::More),
        (REPEAT, Said::Repeat),
        (QUIET, Said::Quiet),
    ] {
        if is(set, &core) {
            return said;
        }
    }
    // "No, don't run it", "don't allow that": a refusal followed by the words it refuses.
    if refuses(&all) {
        let rest: Vec<&str> = core
            .iter()
            .copied()
            .filter(|w| !DENY.contains(w) && !matches!(*w, "do" | "not"))
            .collect();
        if rest.is_empty() || is(ALLOW, &rest) || is(SEND, &rest) {
            return Said::Deny;
        }
        return Said::Other;
    }
    let lead = core
        .iter()
        .take_while(|w| {
            matches!(
                **w,
                "yes" | "yeah" | "yep" | "ok" | "okay" | "sure" | "alright"
            )
        })
        .count();
    if is(ALLOW, &core[lead..]) {
        return Said::Allow;
    }
    if is(SEND, &core[lead..]) {
        return Said::Send;
    }
    if core.len() <= 4 && core.iter().all(|w| AGREE.contains(w)) {
        return Said::Backchannel;
    }
    Said::Other
}

const NUMBERS: [&str; 9] = [
    "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine",
];
const ORDINALS: [&str; 9] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];

pub fn number(i: usize) -> String {
    NUMBERS
        .get(i)
        .map_or_else(|| (i + 1).to_string(), |n| (*n).to_owned())
}

/// The one choice an utterance names: its own words, or its number. Anything else is no answer.
pub fn choice(text: &str, choices: &[String]) -> Option<usize> {
    let mut said = plain(text);
    said.retain(|w| !FILLERS.contains(&w.as_str()));
    let exact: Vec<usize> = (0..choices.len())
        .filter(|&i| plain(&choices[i]) == said)
        .collect();
    if let [one] = exact.as_slice() {
        return Some(*one);
    }
    let core: Vec<&str> = said
        .iter()
        .map(String::as_str)
        .filter(|w| !matches!(*w, "the" | "number" | "option" | "choice"))
        .collect();
    let core = match core.as_slice() {
        [w] => *w,
        [w, "one"] if ORDINALS.contains(w) => *w,
        _ => return None,
    };
    let i = NUMBERS
        .iter()
        .position(|n| n.eq_ignore_ascii_case(core))
        .or_else(|| ORDINALS.iter().position(|o| *o == core))
        .or_else(|| core.parse::<usize>().ok()?.checked_sub(1))?;
    (i < choices.len()).then_some(i)
}
