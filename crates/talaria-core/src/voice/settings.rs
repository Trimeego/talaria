//! What the user chose for voice, saved in `voice.json`, and what Settings → Voice and the strip show.

use std::fmt;

use serde::{Deserialize, Serialize};

/// When commands, questions and replies may be read aloud. Names and kinds always may.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Details {
    /// Only where the hardware says the sound goes to headphones.
    #[default]
    Headphones,
    Always,
    Never,
}

impl Details {
    pub const ALL: [Details; 3] = [Details::Headphones, Details::Always, Details::Never];

    pub fn label(self) -> &'static str {
        match self {
            Details::Headphones => "In headphones",
            Details::Always => "Always",
            Details::Never => "Never",
        }
    }

    pub fn allowed(self, private: bool) -> bool {
        match self {
            Details::Headphones => private,
            Details::Always => true,
            Details::Never => false,
        }
    }
}

/// A voice, by the engine that speaks it and its id there, so other engines can join the same list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceId {
    pub engine: String,
    pub id: String,
}

pub const APPLE: &str = "apple";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub enabled: bool,
    /// None: the best one installed.
    pub voice: Option<VoiceId>,
    pub details: Details,
}

impl Config {
    /// A file that cannot be read is no reason to turn a microphone on.
    pub fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Basic,
    Enhanced,
    Premium,
    Personal,
}

/// A voice this Mac has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voice {
    pub id: String,
    pub name: String,
    pub language: String,
    pub tier: Tier,
}

impl Voice {
    /// "Ava": the tier is shown beside it.
    pub fn short(&self) -> &str {
        self.name.split(" (").next().unwrap_or(&self.name)
    }
}

/// Whether Apple's speech recognition is ready.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Model {
    #[default]
    Unknown,
    Fetching,
    Ready,
    Failed,
    Unsupported,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    /// No conversation.
    #[default]
    Off,
    /// The microphone and the speaker are being made ready.
    Preparing,
    Listening,
    /// The button is up and the words are being made out.
    Understanding,
    Speaking,
    /// In a conversation, with nobody speaking.
    Quiet,
}

/// What a practice try was taken for.
#[derive(Clone, PartialEq)]
pub struct Practice {
    pub text: String,
    pub said: super::words::Said,
    /// Sure enough to allow something.
    pub sure: bool,
}

impl fmt::Debug for Practice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Practice")
    }
}

/// What the interface shows. Words in it are the conversation's own: memory only, never logged.
#[derive(Clone, Default, PartialEq)]
pub struct View {
    pub config: Config,
    pub voices: Vec<Voice>,
    pub model: Model,
    /// Sound goes to headphones, as far as the hardware says.
    pub private: bool,
    pub phase: Phase,
    /// The line being spoken, or the last one.
    pub line: Option<String>,
    /// Why nothing was understood, or what went wrong.
    pub note: Option<String>,
    /// A message waiting for "send it": where it goes, and the words.
    pub draft: Option<(String, String)>,
    /// The next words are practice: `None` inside once nothing was heard yet.
    pub practice: Option<Option<Practice>>,
    /// Voice cannot work here, and why.
    pub broken: Option<String>,
    /// Another app has the shortcut.
    pub shortcut_taken: bool,
}

impl fmt::Debug for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "View({:?})", self.phase)
    }
}

impl View {
    /// The voice that speaks: the chosen one while it is installed, else the best there is (the
    /// list comes best first).
    pub fn voice(&self) -> Option<&Voice> {
        self.chosen().or_else(|| self.voices.first())
    }

    fn chosen(&self) -> Option<&Voice> {
        let c = self.config.voice.as_ref().filter(|v| v.engine == APPLE)?;
        self.voices.iter().find(|v| v.id == c.id)
    }

    /// The chosen voice was removed from this Mac.
    pub fn voice_missing(&self) -> bool {
        self.config.voice.is_some() && !self.voices.is_empty() && self.chosen().is_none()
    }

    /// Nothing here sounds good: worth saying how to get a better one.
    pub fn only_basic(&self) -> bool {
        !self.voices.is_empty() && self.voices.iter().all(|v| v.tier == Tier::Basic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(id: &str, tier: Tier) -> Voice {
        Voice {
            id: id.into(),
            name: format!("{id} (Premium)"),
            language: "en-US".into(),
            tier,
        }
    }

    #[test]
    fn the_chosen_voice_speaks_while_it_is_installed() {
        let mut v = View {
            voices: vec![voice("ava", Tier::Premium), voice("sam", Tier::Basic)],
            ..View::default()
        };
        assert_eq!(v.voice().unwrap().id, "ava");
        assert!(!v.voice_missing() && !v.only_basic());
        let chosen = |id: &str| {
            Some(VoiceId {
                engine: APPLE.into(),
                id: id.into(),
            })
        };
        v.config.voice = chosen("sam");
        assert_eq!(v.voice().unwrap().id, "sam");
        v.config.voice = chosen("gone");
        assert_eq!(v.voice().unwrap().id, "ava");
        assert!(v.voice_missing());
        assert_eq!(v.voices[0].short(), "ava");
    }

    #[test]
    fn a_broken_file_leaves_voice_off_and_private() {
        for t in ["", "{", "[]", r#"{"details":"shout"}"#] {
            assert_eq!(Config::parse(t), Config::default(), "{t}");
        }
        assert!(!Config::default().details.allowed(false));
        let c = Config {
            enabled: true,
            voice: Some(VoiceId {
                engine: APPLE.into(),
                id: "x".into(),
            }),
            details: Details::Always,
        };
        assert_eq!(Config::parse(&serde_json::to_string(&c).unwrap()), c);
    }
}
