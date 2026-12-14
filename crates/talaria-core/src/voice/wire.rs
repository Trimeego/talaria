//! What Talaria and `talaria-voice` (the helper with the microphone and the speaker, `voice/`) say to each
//! other: one JSON object a line, on the helper's stdin and stdout. Never log a line of it.

use serde_json::{json, Value};

use super::{
    settings::{Model, Tier, Voice},
    Utterance,
};

/// Why a press of the button gave no words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missed {
    /// Let go before it was listening.
    Short,
    /// The microphone gave silence.
    Silent,
    /// Sound, but no words in it.
    Unclear,
    /// The microphone or the headphones changed meanwhile.
    Device,
    Failed,
}

impl Missed {
    /// What to say about it; None when the screen's note is enough.
    pub fn line(self) -> Option<&'static str> {
        match self {
            Missed::Short | Missed::Failed => None,
            Missed::Silent => Some("I can't hear anything from the microphone."),
            Missed::Unclear => Some("I didn't catch that."),
            Missed::Device => Some("The microphone changed. Say that again."),
        }
    }

    pub fn note(self) -> &'static str {
        match self {
            Missed::Short => "Keep holding while you talk: wait for the two notes, then speak.",
            Missed::Silent => {
                "The microphone gave only silence. Check System Settings → Sound → Input."
            }
            Missed::Unclear => "Nothing was understood. Try again.",
            Missed::Device => "The microphone changed while you talked. Try again.",
            Missed::Failed => "The microphone could not be used.",
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Heard {
    Voices(Vec<Voice>),
    Model(Model),
    /// Where sound goes now: headphones, as far as the hardware says.
    Route {
        private: bool,
    },
    Preparing,
    Ready,
    Listening,
    Resting,
    /// "microphone" (not allowed), "speech" or "sound".
    Failed(String),
    Words(Utterance, u64),
    Nothing(Missed, u64),
    Speaking(u64),
    Played {
        id: u64,
        upto: usize,
    },
    Finished {
        id: u64,
        at: u64,
    },
    /// Dropped before its end: it would have come out of a speaker.
    Cut(u64),
}

pub fn parse(line: &str) -> Option<Heard> {
    let v: Value = serde_json::from_str(line).ok()?;
    let num = |k: &str| v[k].as_u64();
    let at = num("at").unwrap_or(0);
    if let Some(list) = v["voices"].as_array() {
        let voice = |v: &Value| {
            Some(Voice {
                id: v["id"].as_str()?.to_owned(),
                name: v["name"].as_str()?.to_owned(),
                language: v["language"].as_str()?.to_owned(),
                tier: match v["tier"].as_str()? {
                    "personal" => Tier::Personal,
                    "premium" => Tier::Premium,
                    "enhanced" => Tier::Enhanced,
                    _ => Tier::Basic,
                },
            })
        };
        return Some(Heard::Voices(list.iter().filter_map(voice).collect()));
    }
    if let Some(m) = v["model"].as_str() {
        return Some(Heard::Model(match m {
            "ready" => Model::Ready,
            "fetching" => Model::Fetching,
            "unsupported" => Model::Unsupported,
            _ => Model::Failed,
        }));
    }
    if let Some(private) = v["private"].as_bool() {
        return Some(Heard::Route { private });
    }
    if let Some(s) = v["state"].as_str() {
        return match s {
            "preparing" => Some(Heard::Preparing),
            "ready" => Some(Heard::Ready),
            "listening" => Some(Heard::Listening),
            "resting" => Some(Heard::Resting),
            "failed" => Some(Heard::Failed(
                v["why"].as_str().unwrap_or("sound").to_owned(),
            )),
            _ => None,
        };
    }
    if let Some(text) = v["heard"].as_str() {
        return Some(Heard::Words(
            Utterance {
                text: text.to_owned(),
                // No figure is no certainty: never enough to allow anything.
                confidence: v["confidence"].as_f64().unwrap_or(0.) as f32,
                began: num("began").unwrap_or(0),
                ended: num("ended").unwrap_or(at),
            },
            at,
        ));
    }
    if let Some(why) = v["nothing"].as_str() {
        let why = match why {
            "short" => Missed::Short,
            "silent" => Missed::Silent,
            "unclear" => Missed::Unclear,
            "device" => Missed::Device,
            _ => Missed::Failed,
        };
        return Some(Heard::Nothing(why, at));
    }
    if let Some(id) = num("played") {
        let upto = num("upto")? as usize;
        return Some(Heard::Played { id, upto });
    }
    if let Some(id) = num("finished") {
        return Some(Heard::Finished { id, at: num("at")? });
    }
    num("speaking")
        .map(Heard::Speaking)
        .or_else(|| num("cut").map(Heard::Cut))
}

/// What the helper is asked to do.
#[derive(Clone, PartialEq)]
pub enum Tell {
    Voices,
    Model,
    Voice(Option<String>),
    /// Stop a sample.
    HushSample,
    Listen,
    Release,
    Rest,
    /// `private`: only into headphones; dropped (`Heard::Cut`) if they went meanwhile.
    Say {
        id: u64,
        text: String,
        private: bool,
    },
    Sample {
        voice: String,
        text: String,
    },
    Duck(u64),
    Resume(u64),
    Hush(u64),
}

impl Tell {
    pub fn line(&self) -> String {
        match self {
            Tell::Voices => json!({"do": "voices"}),
            Tell::Model => json!({"do": "model"}),
            Tell::Voice(v) => json!({"do": "voice", "voice": v}),
            Tell::HushSample => json!({"do": "hush", "id": -1}),
            Tell::Listen => json!({"do": "listen"}),
            Tell::Release => json!({"do": "release"}),
            Tell::Rest => json!({"do": "rest"}),
            Tell::Say { id, text, private } => {
                json!({"do": "say", "id": id, "text": text, "private": private})
            }
            Tell::Sample { voice, text } => json!({"do": "sample", "voice": voice, "text": text}),
            Tell::Duck(id) => json!({"do": "duck", "id": id}),
            Tell::Resume(id) => json!({"do": "resume", "id": id}),
            Tell::Hush(id) => json!({"do": "hush", "id": id}),
        }
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_helpers_lines_are_read() {
        assert!(
            parse(r#"{"at":9,"began":1,"confidence":0.5,"ended":8,"heard":"run it"}"#)
                == Some(Heard::Words(
                    Utterance {
                        text: "run it".into(),
                        confidence: 0.5,
                        began: 1,
                        ended: 8
                    },
                    9
                ))
        );
        assert!(parse(r#"{"at":105,"finished":1}"#) == Some(Heard::Finished { id: 1, at: 105 }));
        assert!(parse(r#"{"played":1,"upto":5}"#) == Some(Heard::Played { id: 1, upto: 5 }));
        assert!(parse(r#"{"cut":4}"#) == Some(Heard::Cut(4)));
        assert!(parse(r#"{"private":true}"#) == Some(Heard::Route { private: true }));
        assert!(parse(r#"{"nothing":"silent","at":3}"#) == Some(Heard::Nothing(Missed::Silent, 3)));
        // Without its time, the end of a line proves nothing.
        assert!(parse(r#"{"finished":1}"#).is_none());
        assert!(parse("not json").is_none() && parse(r#"{"new":1}"#).is_none());
    }

    #[test]
    fn words_without_a_confidence_are_a_guess() {
        let Some(Heard::Words(u, _)) = parse(r#"{"heard":"run it","at":1}"#) else {
            panic!()
        };
        assert_eq!(u.confidence, 0.);
    }
}
