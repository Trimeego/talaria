//! Talking with agents (ADR 0023): the conductor that holds the conversation. It is told what agents
//! did, what the user said and how much of each line was played, and answers with lines to speak and
//! things to do. No audio, no I/O and no clock here: times are milliseconds the caller passes in.
//!
//! What was said is private: nothing here is logged, and `Debug` on these types never prints words.

pub mod consent;
pub mod settings;
pub mod speakable;
pub mod watch;
pub mod wire;
pub mod words;

use std::{collections::VecDeque, fmt};

use talaria_gateway::prompt::{PromptKind, PromptRef};

use consent::Risk;
use words::Said;

/// Silence after the user's turn before Talaria says something nobody asked for.
const GAP: u64 = 500;
/// How long after hearing a request in full the user may still allow it by voice.
const CONSENT_FOR: u64 = 30_000;
/// Below this the recognizer is guessing: never enough to allow anything.
pub const SURE: f32 = 0.6;

/// A session or terminal, by its key, with the name Talaria shows for it.
#[derive(Clone, PartialEq, Eq)]
pub struct Target {
    pub key: String,
    pub name: String,
}

/// An approval or a question an agent is waiting on.
#[derive(Clone, PartialEq)]
pub struct Pending {
    pub target: Target,
    pub prompt: PromptRef,
    pub kind: PromptKind,
    /// The command to allow, or the question.
    pub text: String,
    pub choices: Vec<String>,
}

/// What an agent did.
#[derive(Clone, PartialEq)]
pub enum Event {
    Started(Target),
    Needs(Pending),
    /// Answered somewhere else, or timed out.
    Settled(PromptRef),
    /// A reply, already made fit for the ear.
    Replied {
        target: Target,
        line: String,
    },
    Finished(Target),
    Failed(Target),
    /// Ended because the user stopped it: nothing to tell them.
    Stopped(Target),
}

/// A finished utterance. Partial text only ever makes Talaria quieter (`Conductor::speech_began`).
#[derive(Clone, PartialEq)]
pub struct Utterance {
    pub text: String,
    pub confidence: f32,
    pub began: u64,
    pub ended: u64,
}

/// Something to do, through the same paths as a click.
#[derive(Clone, PartialEq)]
pub enum Act {
    Approve(PromptRef),
    Deny(PromptRef),
    Answer(PromptRef, String),
    Stop(Target),
    /// Send this message, read back and confirmed, to the session.
    Send(Target, String),
}

#[derive(Clone, PartialEq)]
pub enum Out {
    Say {
        id: u64,
        text: String,
    },
    /// Quieter, while it is unclear whether the user is interrupting.
    Duck(u64),
    /// It was no interruption.
    Resume(u64),
    Hush(u64),
    Do(Act),
    /// Show what is asked, to be allowed by hand.
    Confirm(PromptRef),
}

macro_rules! wordless {
    ($($t:ty: $name:literal),*) => {$(
        impl fmt::Debug for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str($name)
            }
        }
    )*};
}
wordless!(Target: "Target", Pending: "Pending", Event: "Event", Utterance: "Utterance", Act: "Act", Out: "Out", Line: "Line");

#[derive(Clone, PartialEq)]
enum About {
    /// A request read out in full, which the user may then allow or answer.
    Request(PromptRef),
    /// The user's own message, read back.
    Draft,
    Other,
}

/// Where a message goes once the user says "send it".
#[derive(Clone, PartialEq)]
enum To {
    Session(Target),
    Question(PromptRef, Target),
}

/// What the user said that is a message, not a command. A misheard word must not reach an agent
/// unseen, so it is read back first and waits for "send it".
#[derive(Clone)]
struct Draft {
    to: To,
    text: String,
}

#[derive(Clone)]
struct Line {
    id: u64,
    text: String,
    about: About,
    /// How far into `text` the user has heard, in characters, as the device reports it.
    heard: usize,
    /// When it was heard to its end; None while it plays, or if it was cut off.
    done: Option<u64>,
}

/// Something to bring up once there is silence, most pressing first.
#[derive(Clone, PartialEq)]
enum Waiting {
    Notice(String),
    Needs(PromptRef),
    Failed(Target),
    Result { target: Target, line: String },
    Finished(Target),
}

impl Waiting {
    fn rank(&self) -> u8 {
        match self {
            Waiting::Notice(_) | Waiting::Needs(_) => 0,
            Waiting::Failed(_) => 1,
            Waiting::Result { .. } => 2,
            Waiting::Finished(_) => 3,
        }
    }
}

#[derive(Default)]
pub struct Conductor {
    next: u64,
    /// Whether commands, questions and replies may be spoken: a private route, or the user's choice.
    details: bool,
    quiet: bool,
    focus: Option<Target>,
    draft: Option<Draft>,
    working: Vec<Target>,
    pending: Vec<Pending>,
    queue: VecDeque<Waiting>,
    /// The line being played, and the last one that was.
    playing: Option<Line>,
    last: Option<Line>,
    speaking: bool,
    silent_since: u64,
}

impl Conductor {
    pub fn new(details: bool) -> Self {
        Self {
            details,
            ..Self::default()
        }
    }

    /// The audio route changed (headphones out), or the user's choice did.
    pub fn set_details(&mut self, on: bool) {
        self.details = on;
    }

    pub fn set_focus(&mut self, target: Option<Target>) {
        self.focus = target;
    }

    /// The message waiting for "send it", with the name of where it goes: for the screen.
    pub fn draft(&self) -> Option<(&str, &str)> {
        self.draft.as_ref().map(|d| {
            let (To::Session(t) | To::Question(_, t)) = &d.to;
            (t.name.as_str(), d.text.as_str())
        })
    }

    /// The message read back is sent, or dropped, by hand.
    pub fn answer_draft(&mut self, send: bool, now: u64) -> Vec<Out> {
        if self.draft.is_none() || self.speaking {
            return Vec::new();
        }
        let mut out = self.cut();
        out.extend(match send {
            true => self.send_draft(),
            false => {
                self.draft = None;
                vec![self.say("Okay, not sent.".into(), About::Other)]
            }
        });
        out.extend(self.tick(now));
        out
    }

    fn send_draft(&mut self) -> Vec<Out> {
        let Some(d) = self.draft.take() else {
            return vec![self.say("There's nothing to send.".into(), About::Other)];
        };
        let (act, line) = match d.to {
            To::Session(t) => {
                let line = match self.working.iter().any(|w| w.key == t.key) {
                    true => format!("Sent. {} reads it after this turn.", t.name),
                    false => "Sent.".to_owned(),
                };
                (Act::Send(t, d.text), line)
            }
            To::Question(r, _) => {
                self.forget(&r);
                (Act::Answer(r, d.text), "Sent.".to_owned())
            }
        };
        vec![Out::Do(act), self.say(line, About::Other)]
    }

    /// Something to tell the user about what they just did: next, once nobody speaks.
    pub fn notice(&mut self, line: &str, now: u64) -> Vec<Out> {
        self.enqueue(Waiting::Notice(line.to_owned()));
        self.tick(now)
    }

    /// Whether anything runs or waits that the user would want to hear about.
    pub fn expecting(&self) -> bool {
        self.draft.is_some() || !self.working.is_empty() || !self.pending.is_empty()
    }

    // ---- what agents do

    pub fn event(&mut self, e: Event, now: u64) -> Vec<Out> {
        match e {
            Event::Started(t) => {
                if !self.working.iter().any(|w| w.key == t.key) {
                    self.working.push(t);
                }
            }
            Event::Needs(p) => {
                if !self.pending.iter().any(|q| q.prompt == p.prompt) {
                    self.enqueue(Waiting::Needs(p.prompt.clone()));
                    self.pending.push(p);
                }
            }
            Event::Settled(r) => {
                self.forget(&r);
                if self
                    .draft
                    .as_ref()
                    .is_some_and(|d| matches!(&d.to, To::Question(q, _) if *q == r))
                {
                    self.draft = None;
                }
                if self
                    .playing
                    .as_ref()
                    .is_some_and(|l| l.about == About::Request(r.clone()))
                {
                    let mut out = self.cut();
                    out.extend(self.tick(now));
                    return out;
                }
            }
            Event::Replied { target, line } => {
                self.ended(&target);
                if self.focused(&target) {
                    self.enqueue(Waiting::Result { target, line });
                } else {
                    self.enqueue(Waiting::Finished(target));
                }
            }
            Event::Finished(t) => {
                self.ended(&t);
                self.enqueue(Waiting::Finished(t));
            }
            Event::Stopped(t) => self.ended(&t),
            Event::Failed(t) => {
                self.ended(&t);
                self.enqueue(Waiting::Failed(t));
            }
        }
        self.tick(now)
    }

    fn ended(&mut self, t: &Target) {
        self.working.retain(|w| w.key != t.key);
    }

    fn focused(&self, t: &Target) -> bool {
        self.focus.as_ref().is_some_and(|f| f.key == t.key)
    }

    fn enqueue(&mut self, w: Waiting) {
        if self.queue.contains(&w) {
            return;
        }
        let at = self
            .queue
            .iter()
            .position(|q| q.rank() > w.rank())
            .unwrap_or(self.queue.len());
        self.queue.insert(at, w);
    }

    // ---- what the device reports

    /// The user started to speak (or pressed the button). Talaria never starts a line from here until
    /// the utterance is over, and the one playing goes quiet until it is clear what this is.
    pub fn speech_began(&mut self) -> Vec<Out> {
        self.speaking = true;
        self.playing
            .iter()
            .map(|l| Out::Duck(l.id))
            .collect::<Vec<_>>()
    }

    /// The speech came to nothing: a cough, or a button let go.
    pub fn speech_lost(&mut self, now: u64) -> Vec<Out> {
        self.speaking = false;
        self.silent_since = now;
        let mut out: Vec<Out> = self.playing.iter().map(|l| Out::Resume(l.id)).collect();
        out.extend(self.tick(now));
        out
    }

    /// Nothing was understood. `line` says so, unless a line was playing: then that goes on.
    pub fn missed(&mut self, line: Option<&str>, now: u64) -> Vec<Out> {
        match line.filter(|_| self.playing.is_none()) {
            Some(text) => {
                self.speaking = false;
                self.silent_since = now;
                // What was asked stays asked, but only if it was heard to its end: this line's own end
                // must not pass for the request's.
                let about = match self.last.take() {
                    Some(l) if l.done.is_some() => l.about,
                    Some(Line {
                        about: About::Request(r),
                        ..
                    }) => {
                        self.enqueue(Waiting::Needs(r));
                        About::Other
                    }
                    _ => About::Other,
                };
                let out = self.say(text.into(), about);
                vec![out]
            }
            None => self.speech_lost(now),
        }
    }

    /// The device dropped the line (headphones out): it was not heard, and a request is made again.
    pub fn lost(&mut self, id: u64, now: u64) -> Vec<Out> {
        if self.playing.as_ref().is_some_and(|l| l.id == id) {
            let _ = self.cut();
            if let Some(About::Request(r)) = self.last.as_ref().map(|l| l.about.clone()) {
                self.last = None;
                self.enqueue(Waiting::Needs(r));
            }
        }
        self.tick(now)
    }

    /// `upto` characters of line `id` have been played. Reports for any other line are late: ignored.
    pub fn played(&mut self, id: u64, upto: usize) {
        if let Some(l) = self.playing.as_mut().filter(|l| l.id == id) {
            l.heard = l.heard.max(upto.min(l.text.chars().count()));
        }
    }

    /// Line `id` was played to its end.
    pub fn finished(&mut self, id: u64, now: u64) -> Vec<Out> {
        if self.playing.as_ref().is_some_and(|l| l.id == id) {
            let mut l = self.playing.take().expect("checked");
            l.heard = l.text.chars().count();
            l.done = Some(now);
            self.last = Some(l);
            self.silent_since = self.silent_since.max(now);
        }
        self.tick(now)
    }

    /// The user finished an utterance.
    pub fn heard(&mut self, u: Utterance, now: u64) -> Vec<Out> {
        self.speaking = false;
        self.silent_since = now;
        let said = words::understand(&u.text);
        let mut out = Vec::new();
        let before = match self
            .playing
            .as_ref()
            .or(self.last.as_ref())
            .map(|l| &l.about)
        {
            Some(About::Request(r)) => Some(r.clone()),
            _ => None,
        };
        if let Some(l) = &self.playing {
            // Only "mm-hm" and speech for someone else leave the line going: never an answer to it.
            if matches!(said, Said::Backchannel | Said::Nothing | Said::NotYou) {
                return vec![Out::Resume(l.id)];
            }
            out.extend(self.cut());
        }
        match said {
            Said::Nothing | Said::NotYou => {}
            Said::Deny => match self.asked().cloned() {
                Some(p) => {
                    let (r, kind) = (p.prompt.clone(), p.kind);
                    match kind {
                        PromptKind::Approval => {
                            self.forget(&r);
                            out.push(Out::Do(Act::Deny(r)));
                            out.push(self.say("Denied.".into(), About::Other));
                        }
                        // "No" may be one of the choices, or an answer in the user's words.
                        PromptKind::Clarify => out.extend(self.message(&u)),
                    }
                }
                None if self.draft.take().is_some() => {
                    out.push(self.say("Okay, not sent.".into(), About::Other));
                }
                None => {
                    out.push(self.say("Nothing is waiting for an answer.".into(), About::Other))
                }
            },
            Said::Send => out.extend(self.send_draft()),
            Said::Allow => out.extend(self.allow(&u)),
            // Agreement is not permission. Said of a request, it gets the words that are.
            Said::Backchannel => {
                if let Some(p) = self.asked().filter(|p| p.kind == PromptKind::Approval) {
                    let by_voice = self.by_voice(p);
                    let line = match by_voice {
                        // Cut off before its end: it has to be heard whole first.
                        true if self.last.as_ref().is_some_and(|l| l.done.is_none()) => {
                            request_line(p, true)
                        }
                        true => "Say run it to allow it, or no.".into(),
                        false => "That one needs a tap. You can say no.".into(),
                    };
                    let r = p.prompt.clone();
                    out.push(self.say(line, About::Request(r)));
                } else if self.draft.is_some() {
                    out.push(self.say("Say send it, or no.".into(), About::Draft));
                }
            }
            // Over a line, "stop" was for the line.
            Said::Stop if !out.is_empty() => {}
            Said::Stop => match self.focus.clone() {
                Some(t) if self.working.iter().any(|w| w.key == t.key) => {
                    let line = format!("Stopping {}.", t.name);
                    out.push(Out::Do(Act::Stop(t)));
                    out.push(self.say(line, About::Other));
                }
                _ => out.push(self.say("Nothing is running here.".into(), About::Other)),
            },
            Said::Wait => {}
            Said::Quiet => {
                self.quiet = true;
                out.push(self.say("Okay. I'll wait until you ask.".into(), About::Other));
            }
            Said::Status => {
                self.quiet = false;
                let line = self.status();
                self.queue.retain(|w| w.rank() < 3);
                out.push(self.say(line, About::Other));
            }
            Said::Repeat => {
                let (text, about) = match &self.last {
                    Some(l) => (l.text.clone(), l.about.clone()),
                    None => ("I haven't said anything yet.".into(), About::Other),
                };
                out.push(self.say(text, about));
            }
            Said::More => {
                let rest = self
                    .last
                    .as_ref()
                    .map(|l| l.text.chars().skip(l.heard).collect::<String>())
                    .map(|r| r.trim().to_owned())
                    .filter(|r| !r.is_empty());
                // The end of a request is not the request: hearing it is no basis for allowing it.
                out.push(self.say(
                    rest.unwrap_or_else(|| "That was all of it.".into()),
                    About::Other,
                ));
            }
            Said::Other => match self.choice(&u) {
                Some((r, c)) => {
                    self.forget(&r);
                    out.push(Out::Do(Act::Answer(r, c)));
                    out.push(self.say("Okay.".into(), About::Other));
                }
                None => out.extend(self.message(&u)),
            },
        }
        // The user turned to something else before answering: the request comes back after it.
        if let Some(r) = before {
            let moved_on = self
                .playing
                .as_ref()
                .is_some_and(|l| l.about != About::Request(r.clone()));
            if moved_on && self.pending.iter().any(|p| p.prompt == r) {
                self.enqueue(Waiting::Needs(r));
            }
        }
        out
    }

    // ---- consent

    /// The request the conversation is about: the last line read it out, and it is still open.
    fn asked(&self) -> Option<&Pending> {
        match &self.last.as_ref()?.about {
            About::Request(r) => self.pending.iter().find(|p| p.prompt == *r),
            About::Draft | About::Other => None,
        }
    }

    /// Whether the request was heard to its end before this utterance began, and not long ago.
    fn after_hearing(&self, u: &Utterance) -> bool {
        self.last
            .as_ref()
            .and_then(|l| l.done)
            .is_some_and(|done| u.began >= done && u.began - done <= CONSENT_FOR)
    }

    fn by_voice(&self, p: &Pending) -> bool {
        self.details && consent::risk(&p.text) == Risk::Low && p.choices.iter().any(|c| c == "once")
    }

    fn allow(&mut self, u: &Utterance) -> Vec<Out> {
        let was_request = matches!(
            self.last.as_ref().map(|l| &l.about),
            Some(About::Request(_))
        );
        let Some(p) = self.asked().cloned() else {
            if was_request {
                return vec![self.say("That was already answered.".into(), About::Other)];
            }
            return vec![self.say("Nothing is waiting for permission.".into(), About::Other)];
        };
        if p.kind != PromptKind::Approval {
            return self.message(u);
        }
        if !self.by_voice(&p) {
            return vec![
                Out::Confirm(p.prompt.clone()),
                self.say(
                    "That one needs a tap. You can say no.".into(),
                    About::Request(p.prompt),
                ),
            ];
        }
        if u.confidence < SURE || !self.after_hearing(u) {
            return vec![self.say(request_line(&p, true), About::Request(p.prompt))];
        }
        self.forget(&p.prompt);
        vec![
            Out::Do(Act::Approve(p.prompt)),
            self.say("Running it.".into(), About::Other),
        ]
    }

    /// The choice of the open question this utterance names.
    fn choice(&self, u: &Utterance) -> Option<(PromptRef, String)> {
        let p = self.asked().filter(|p| p.kind == PromptKind::Clarify)?;
        if !self.details || u.confidence < SURE || !self.after_hearing(u) {
            return None;
        }
        let i = words::choice(&u.text, &p.choices)?;
        Some((p.prompt.clone(), p.choices[i].clone()))
    }

    /// Not a command: a message for the question just asked, else for the session in focus.
    fn message(&mut self, u: &Utterance) -> Vec<Out> {
        // A permission is given or refused, never discussed: what was said next is for the session.
        let question = self
            .asked()
            .filter(|p| p.kind == PromptKind::Clarify)
            .map(|p| To::Question(p.prompt.clone(), p.target.clone()));
        let Some(to) = question.or_else(|| self.focus.clone().map(To::Session)) else {
            return vec![self.say(
                "Open a session in Talaria first, then tell me again.".into(),
                About::Other,
            )];
        };
        let text = u.text.trim().to_owned();
        let (To::Session(t) | To::Question(_, t)) = &to;
        let line = format!("To {}: {} Say send it, or no.", t.name, sentence(&text));
        self.draft = Some(Draft { to, text });
        vec![self.say(line, About::Draft)]
    }

    /// Answered from here: it is not open any more, whatever the gateway says next.
    fn forget(&mut self, r: &PromptRef) {
        self.pending.retain(|p| p.prompt != *r);
        self.queue.retain(|w| *w != Waiting::Needs(r.clone()));
    }

    // ---- speaking

    fn say(&mut self, text: String, about: About) -> Out {
        self.next += 1;
        let l = Line {
            id: self.next,
            text,
            about,
            heard: 0,
            done: None,
        };
        let out = Out::Say {
            id: l.id,
            text: l.text.clone(),
        };
        self.playing = Some(l);
        out
    }

    /// Stops the line being played. What was not heard stays available ("what else?").
    fn cut(&mut self) -> Vec<Out> {
        match self.playing.take() {
            Some(l) => {
                let id = l.id;
                self.last = Some(l);
                vec![Out::Hush(id)]
            }
            None => Vec::new(),
        }
    }

    /// Says the most pressing thing, once nobody is speaking.
    pub fn tick(&mut self, now: u64) -> Vec<Out> {
        if self.speaking || self.playing.is_some() || now < self.silent_since + GAP {
            return Vec::new();
        }
        // After a request, or a message read back, the floor is the user's: nothing else may slip in
        // before the answer.
        let open = self.asked().is_some()
            || (self.draft.is_some()
                && self.last.as_ref().is_some_and(|l| l.about == About::Draft));
        if open && now < self.silent_since + CONSENT_FOR {
            return Vec::new();
        }
        if self.quiet {
            return Vec::new();
        }
        let Some(w) = self.queue.pop_front() else {
            return Vec::new();
        };
        match w {
            Waiting::Notice(line) => vec![self.say(line, About::Other)],
            Waiting::Needs(r) => {
                let Some(p) = self.pending.iter().find(|p| p.prompt == r).cloned() else {
                    return self.tick(now);
                };
                let by_voice = self.by_voice(&p);
                let mut out = Vec::new();
                if p.kind == PromptKind::Approval && !by_voice {
                    out.push(Out::Confirm(r.clone()));
                }
                let line = match (p.kind, self.details) {
                    (PromptKind::Approval, _) => request_line(&p, by_voice),
                    (PromptKind::Clarify, true) => question_line(&p),
                    (PromptKind::Clarify, false) => {
                        format!("{} has a question. It's on screen.", p.target.name)
                    }
                };
                out.push(self.say(line, About::Request(r)));
                out
            }
            Waiting::Failed(t) => {
                let line = format!("{} stopped with an error.", t.name);
                vec![self.say(line, About::Other)]
            }
            Waiting::Result { target, line } => {
                let line = match self.details {
                    true => line,
                    false => format!("{} replied. It's on screen.", target.name),
                };
                vec![self.say(line, About::Other)]
            }
            Waiting::Finished(t) => {
                let mut names = vec![t.name];
                while let Some(Waiting::Finished(t)) = self.queue.front().cloned() {
                    self.queue.pop_front();
                    names.push(t.name);
                }
                let line = match names.as_slice() {
                    [one] => format!("{one} finished."),
                    [a, b] => format!("{a} and {b} finished."),
                    many => format!("{} sessions finished.", many.len()),
                };
                vec![self.say(line, About::Other)]
            }
        }
    }

    fn status(&self) -> String {
        let mut parts = Vec::new();
        let name = |t: &Target| t.name.clone();
        match self
            .pending
            .iter()
            .map(|p| name(&p.target))
            .collect::<Vec<_>>()
            .as_slice()
        {
            [] => {}
            [one] => parts.push(format!("{one} needs you.")),
            many => parts.push(format!("{} need you.", many.join(", "))),
        }
        // One that waits for the user is in the middle of a turn too: saying both would confuse.
        let waits = |t: &&Target| !self.pending.iter().any(|p| p.target.key == t.key);
        let working: Vec<_> = self.working.iter().filter(waits).map(name).collect();
        match working.as_slice() {
            [] => {}
            [one] => parts.push(format!("{one} is working.")),
            many => parts.push(format!("{} are working.", many.join(", "))),
        }
        match parts.is_empty() {
            true => "Nothing is running.".into(),
            false => parts.join(" "),
        }
    }
}

/// Ends as a sentence, so the voice pauses before what follows.
fn sentence(text: &str) -> String {
    match text.ends_with(['.', '?', '!']) {
        true => text.to_owned(),
        false => format!("{text}."),
    }
}

/// A command is read out only when it may be allowed by voice; any other is on the screen.
fn request_line(p: &Pending, by_voice: bool) -> String {
    match by_voice {
        true => format!(
            "{} wants to run: {}. Say run it, or no.",
            p.target.name,
            p.text.trim()
        ),
        false => format!(
            "{} needs your permission. It's on screen. You can say no.",
            p.target.name
        ),
    }
}

fn question_line(p: &Pending) -> String {
    let mut line = format!("{} asks: {}", p.target.name, p.text.trim());
    for (i, c) in p.choices.iter().enumerate() {
        line.push_str(&format!(" {}: {}.", words::number(i), c.trim()));
    }
    line
}

#[cfg(test)]
mod tests;
