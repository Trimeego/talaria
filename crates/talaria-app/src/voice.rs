//! Talking with agents (ADR 0023): runs `talaria-voice`, the helper with the microphone and the speaker,
//! and holds the conversation beside the model it acts on. Never log what passes here: words, lines,
//! message text. The microphone is open only in the helper, and only from a press of the talk keys
//! until half a minute after the last word.

use std::{
    cell::RefCell,
    path::PathBuf,
    process::Stdio,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
    time::Duration,
};

use gpui::{App, Entity};
use talaria_core::voice::{
    settings::{Config, Phase, Practice, View, VoiceId, APPLE},
    watch::{self, Watch},
    wire::{self, Heard, Missed, Tell},
    words, Act, Conductor, Out, Utterance, SURE,
};
use talaria_ui::{Action, Model, VoiceAction};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    process::Command,
    sync::mpsc::{unbounded_channel, UnboundedSender},
};

use crate::backend::state_dir;

/// A conversation ends after this long with nothing said, and nothing running or asked.
const IDLE: u64 = 10 * 60_000;
/// And after this long whatever runs: nobody is there.
const GONE: u64 = 60 * 60_000;
const SAMPLE: &str =
    "The backup project finished its tests. Two of them failed. Shall I look into it?";

enum Msg {
    Ui(VoiceAction),
    Key(bool),
    /// The window's model changed.
    Changed,
    Tick,
    /// From helper number n; None: it ended.
    Helper(u64, Option<Heard>),
    /// Whether a message went out.
    Sent(bool),
}

static TX: OnceLock<UnboundedSender<Msg>> = OnceLock::new();
/// A conversation is on: only then do changes and the clock matter.
static TALKING: AtomicBool = AtomicBool::new(false);

fn tell(m: Msg) {
    if let Some(tx) = TX.get() {
        let _ = tx.send(m);
    }
}

pub fn ask(a: VoiceAction) {
    tell(Msg::Ui(a));
}

pub fn key(down: bool) {
    tell(Msg::Key(down));
}

pub fn changed() {
    if TALKING.load(Ordering::Relaxed) {
        tell(Msg::Changed);
    }
}

/// Milliseconds on the clock the helper stamps its lines with: consent compares the two.
fn now() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: fills the struct it is given.
    unsafe { libc::clock_gettime(libc::CLOCK_UPTIME_RAW, &mut t) };
    t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000
}

fn config_path() -> PathBuf {
    state_dir().join("voice.json")
}

fn save(c: &Config) {
    let path = config_path();
    let tmp = path.with_extension("tmp");
    let text = serde_json::to_string_pretty(c).unwrap_or_default();
    let wrote = crate::phone::write_private(&tmp, text.as_bytes());
    if let Err(e) = wrote.and_then(|()| std::fs::rename(&tmp, &path)) {
        tracing::warn!("could not save the voice settings: {e}");
    }
}

pub fn start(model: &Entity<Model>, cx: &mut App) {
    let (tx, mut rx) = unbounded_channel();
    if TX.set(tx).is_err() {
        return;
    }
    let config = Config::parse(&std::fs::read_to_string(config_path()).unwrap_or_default());
    let on = config.enabled;
    let voice = Rc::new(RefCell::new(Voice::default()));
    model.update(cx, |m, cx| {
        m.voice.config = config;
        if on {
            voice.borrow_mut().enable(m);
        }
        cx.notify();
    });
    tokio::spawn(async {
        let mut every = tokio::time::interval(Duration::from_millis(200));
        loop {
            every.tick().await;
            if TALKING.load(Ordering::Relaxed) {
                tell(Msg::Tick);
            }
        }
    });
    let model = model.clone();
    cx.spawn(async move |cx| {
        while let Some(msg) = rx.recv().await {
            let done = model.update(cx, |m, cx| {
                let before = m.voice.clone();
                voice.borrow_mut().handle(msg, m);
                if m.voice != before {
                    cx.notify();
                }
            });
            if done.is_err() {
                break; // the app is closing; the helper ends with its stdin
            }
        }
    })
    .detach();
}

struct Helper {
    run: u64,
    input: UnboundedSender<String>,
    /// It said something, so this Mac can run it.
    spoke: bool,
    task: tokio::task::AbortHandle,
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[derive(Default)]
struct Voice {
    helper: Option<Helper>,
    runs: u64,
    /// Helpers in a row that ended by themselves.
    ended: u8,
    talk: Option<Talk>,
}

struct Talk {
    c: Conductor,
    watch: Watch,
    held: bool,
    /// When the user last said something.
    last: u64,
}

impl Voice {
    fn send(&self, t: Tell) {
        if let Some(h) = &self.helper {
            let _ = h.input.send(t.line());
        }
    }

    fn enable(&mut self, m: &mut Model) {
        m.voice.broken = None;
        #[cfg(target_os = "macos")]
        {
            m.voice.shortcut_taken = !crate::macos::talk_key(true);
        }
        self.ended = 0;
        self.run_helper(m);
    }

    fn disable(&mut self, m: &mut Model) {
        self.end(m);
        #[cfg(target_os = "macos")]
        crate::macos::talk_key(false);
        self.helper = None;
        m.voice = View {
            config: m.voice.config.clone(),
            ..View::default()
        };
    }

    fn run_helper(&mut self, m: &mut Model) {
        let program = std::env::var_os("TALARIA_VOICE")
            .map(PathBuf::from)
            .or_else(|| {
                Some(
                    std::env::current_exe()
                        .ok()?
                        .with_file_name("talaria-voice"),
                )
            });
        self.runs += 1;
        let run = self.runs;
        let child = program.and_then(|p| {
            Command::new(p)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .kill_on_drop(true)
                .spawn()
                .ok()
        });
        let Some(mut child) = child else {
            self.helper = None;
            m.voice.broken =
                Some("This copy of Talaria was built without the part that listens.".into());
            return;
        };
        let (input, mut lines) = unbounded_channel::<String>();
        let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
        let task = tokio::spawn(async move {
            let (Some(mut stdin), Some(stdout)) = (stdin, stdout) else {
                return;
            };
            let mut out = BufReader::new(stdout).lines();
            loop {
                tokio::select! {
                    l = lines.recv() => {
                        let Some(l) = l else { break };
                        if stdin.write_all(format!("{l}\n").as_bytes()).await.is_err() {
                            break;
                        }
                    }
                    l = out.next_line() => match l {
                        Ok(Some(l)) => {
                            if let Some(h) = wire::parse(&l) {
                                tell(Msg::Helper(run, Some(h)));
                            }
                        }
                        _ => break,
                    },
                }
            }
            let _ = child.kill().await;
            tell(Msg::Helper(run, None));
        });
        self.helper = Some(Helper {
            run,
            input,
            spoke: false,
            task: task.abort_handle(),
        });
        self.send(Tell::Voices);
        self.send(Tell::Model);
        self.send(Tell::Voice(
            m.voice.config.voice.as_ref().map(|v| v.id.clone()),
        ));
    }

    fn handle(&mut self, msg: Msg, m: &mut Model) {
        match msg {
            Msg::Ui(a) => self.action(a, m),
            Msg::Key(down) => self.hold(down, m),
            Msg::Changed => self.look(m),
            Msg::Tick => self.tick(m),
            Msg::Helper(run, what) => {
                if self.helper.as_ref().is_none_or(|h| h.run != run) {
                    return; // one that was stopped
                }
                match what {
                    Some(h) => {
                        if let Some(x) = self.helper.as_mut() {
                            x.spoke = true;
                        }
                        self.heard(h, m);
                    }
                    None => self.gone(m),
                }
            }
            Msg::Sent(true) => {}
            Msg::Sent(false) => {
                let line = "That message didn't go through.";
                m.voice.note = Some(line.into());
                self.with(m, |t, now| t.c.notice(line, now));
            }
        }
    }

    fn action(&mut self, a: VoiceAction, m: &mut Model) {
        match a {
            VoiceAction::Enable(on) => {
                m.voice.config.enabled = on;
                save(&m.voice.config);
                match on {
                    true => self.enable(m),
                    false => self.disable(m),
                }
            }
            VoiceAction::Use(id) => {
                m.voice.config.voice = id.clone().map(|id| VoiceId {
                    engine: APPLE.into(),
                    id,
                });
                save(&m.voice.config);
                self.send(Tell::Voice(id));
            }
            VoiceAction::Details(d) => {
                m.voice.config.details = d;
                save(&m.voice.config);
                self.details(m);
            }
            VoiceAction::Hear(voice) => {
                self.end(m);
                self.send(Tell::Sample {
                    voice,
                    text: SAMPLE.into(),
                });
            }
            VoiceAction::Hold(down) => self.hold(down, m),
            VoiceAction::Practice(true) => {
                self.end(m);
                m.voice.note = None;
                m.voice.practice = Some(None);
                self.send(Tell::Listen);
            }
            VoiceAction::Practice(false) => self.send(Tell::Release),
            VoiceAction::Send(yes) => {
                self.with(m, |t, now| t.c.answer_draft(yes, now));
            }
            VoiceAction::End => {
                self.end(m);
                m.voice.note = None;
            }
        }
    }

    /// The talk keys, or the strip's button.
    fn hold(&mut self, down: bool, m: &mut Model) {
        if self.helper.is_none() {
            if down && m.voice.config.enabled {
                let why = m.voice.broken.clone();
                self.trouble(why.unwrap_or_else(|| "Voice is not running.".into()), m);
            }
            return;
        }
        if !down {
            if self
                .talk
                .as_mut()
                .is_some_and(|t| std::mem::take(&mut t.held))
            {
                m.voice.phase = Phase::Understanding;
                self.send(Tell::Release);
            }
            return;
        }
        if self.talk.as_ref().is_some_and(|t| t.held) {
            return;
        }
        m.voice.practice = None;
        m.voice.note = None;
        if self.talk.is_none() {
            self.send(Tell::HushSample);
            let details = m.voice.config.details.allowed(m.voice.private);
            self.talk = Some(Talk {
                c: Conductor::new(details),
                watch: Watch::default(),
                held: false,
                last: now(),
            });
            TALKING.store(true, Ordering::Relaxed);
            m.voice.phase = Phase::Preparing;
        }
        // The floor is the user's before anything that happened meanwhile is looked at: else the first
        // press would be answered with what waits already.
        let mut out = Vec::new();
        if let Some(t) = self.talk.as_mut() {
            t.held = true;
            out = t.c.speech_began();
            // With a terminal or a settings screen in front, the last session stays the one meant.
            if let Some(f) = watch::focus(&m.state) {
                t.c.set_focus(Some(f));
            }
        }
        for o in out {
            self.perform(o, m);
        }
        self.look(m);
        self.send(Tell::Listen);
    }

    fn end(&mut self, m: &mut Model) {
        if self.talk.take().is_some() {
            TALKING.store(false, Ordering::Relaxed);
            self.send(Tell::Rest);
        }
        m.voice.phase = Phase::Off;
        m.voice.line = None;
        m.voice.draft = None;
        m.voice.practice = None;
    }

    fn details(&mut self, m: &mut Model) {
        let on = m.voice.config.details.allowed(m.voice.private);
        if let Some(t) = self.talk.as_mut() {
            t.c.set_details(on);
        }
    }

    fn look(&mut self, m: &mut Model) {
        self.with(m, |_, _| Vec::new());
    }

    fn tick(&mut self, m: &mut Model) {
        let Some(t) = &self.talk else { return };
        let quiet = now().saturating_sub(t.last);
        if quiet > GONE || (quiet > IDLE && !t.c.expecting()) {
            return self.end(m);
        }
        self.with(m, |t, now| t.c.tick(now));
    }

    /// Tells the conversation what changed, then does `f`, then everything the conductor answers.
    fn with(&mut self, m: &mut Model, f: impl FnOnce(&mut Talk, u64) -> Vec<Out>) {
        let Some(t) = self.talk.as_mut() else { return };
        let now = now();
        let mut out = Vec::new();
        for e in t.watch.look(m.all_states()) {
            out.extend(t.c.event(e, now));
        }
        out.extend(f(t, now));
        for o in out {
            self.perform(o, m);
        }
        if let Some(t) = &self.talk {
            m.voice.draft = t.c.draft().map(|(to, w)| (to.to_owned(), w.to_owned()));
        }
    }

    fn perform(&self, o: Out, m: &mut Model) {
        match o {
            Out::Say { id, text } => {
                m.voice.line = Some(text.clone());
                // What was composed for headphones is for them alone, should they go meanwhile.
                let c = m.voice.config.details;
                self.send(Tell::Say {
                    id,
                    text,
                    private: c.allowed(m.voice.private) && !c.allowed(false),
                });
            }
            Out::Duck(id) => self.send(Tell::Duck(id)),
            Out::Resume(id) => self.send(Tell::Resume(id)),
            Out::Hush(id) => self.send(Tell::Hush(id)),
            // The question is on its card already, in its session and under Needs you.
            Out::Confirm(_) => {}
            Out::Do(act) => perform(act, m),
        }
    }

    fn heard(&mut self, h: Heard, m: &mut Model) {
        match h {
            Heard::Voices(v) => m.voice.voices = v,
            Heard::Model(x) => m.voice.model = x,
            Heard::Route { private } => {
                m.voice.private = private;
                self.details(m);
            }
            Heard::Preparing => {
                if self.talk.is_some() || m.voice.practice.is_some() {
                    m.voice.phase = Phase::Preparing;
                }
            }
            Heard::Ready => {
                if m.voice.phase == Phase::Preparing {
                    m.voice.phase = self.quiet();
                }
            }
            Heard::Listening => {
                self.ended = 0; // it works
                m.voice.phase = Phase::Listening;
            }
            Heard::Resting => {}
            Heard::Failed(why) => {
                self.end(m);
                self.trouble(
                    match why.as_str() {
                        "microphone" => {
                            "Talaria may not use the microphone. Allow it in System Settings → Privacy & \
                             Security → Microphone."
                        }
                        "speech" => "Speech recognition is not ready on this Mac.",
                        _ => {
                            "The microphone or the sound output could not be used. Check System Settings \
                             → Sound."
                        }
                    }
                    .into(),
                    m,
                );
            }
            Heard::Words(u, at) => self.words(u, at, m),
            Heard::Nothing(why, at) => {
                m.voice.note = Some(why.note().into());
                m.voice.phase = self.quiet();
                let t = self.talk.as_mut();
                if let Some(t) = t {
                    t.held = false;
                }
                // Words for a person who is not looking; a short press says enough by itself.
                let line = Missed::line(why);
                self.with(m, |t, _| t.c.missed(line, at));
            }
            Heard::Speaking(_) => m.voice.phase = Phase::Speaking,
            Heard::Played { id, upto } => {
                if let Some(t) = self.talk.as_mut() {
                    t.c.played(id, upto);
                }
            }
            Heard::Finished { id, at } => {
                if m.voice.phase == Phase::Speaking {
                    m.voice.phase = self.quiet();
                }
                self.with(m, |t, _| t.c.finished(id, at));
            }
            Heard::Cut(id) => {
                m.voice.phase = self.quiet();
                self.with(m, |t, now| t.c.lost(id, now));
            }
        }
    }

    /// The strip keeps it until it is dismissed; the sound is for a user looking at another app.
    fn trouble(&self, why: String, m: &mut Model) {
        m.voice.note = Some(why);
        #[cfg(target_os = "macos")]
        if !cfg!(test) {
            crate::macos::beep();
        }
    }

    fn quiet(&self) -> Phase {
        match self.talk.is_some() {
            true => Phase::Quiet,
            false => Phase::Off,
        }
    }

    fn words(&mut self, u: Utterance, at: u64, m: &mut Model) {
        m.voice.note = None;
        m.voice.phase = self.quiet();
        if m.voice.practice.is_some() {
            m.voice.practice = Some(Some(Practice {
                said: words::understand(&u.text),
                sure: u.confidence >= SURE,
                text: u.text,
            }));
            return;
        }
        self.with(m, |t, _| {
            t.held = false;
            t.last = at;
            t.c.heard(u, at)
        });
    }

    /// The helper ended by itself: again, unless it keeps doing so.
    fn gone(&mut self, m: &mut Model) {
        let spoke = self.helper.take().is_some_and(|h| h.spoke);
        self.end(m);
        self.ended += 1;
        if !spoke {
            m.voice.broken = Some("Voice needs macOS 26 or later.".into());
        } else if self.ended > 3 {
            m.voice.broken =
                Some("The part that listens keeps stopping. Turn voice off and on.".into());
        } else {
            self.trouble("Voice stopped and was started again.".into(), m);
            self.run_helper(m);
        }
    }
}

/// Through the same actions as a click. What was answered meanwhile is refused as a click would be.
fn perform(act: Act, m: &Model) {
    let find = |r: &talaria_gateway::prompt::PromptRef| {
        m.all_states().find_map(|s| {
            let v = s.open.get(&r.session_id)?;
            let p = v.prompts.iter().find(|p| p.prompt == *r)?;
            Some((s.profile.clone(), p.choices.clone()))
        })
    };
    match act {
        Act::Approve(r) | Act::Deny(r) if find(&r).is_none() => {}
        Act::Approve(r) => answer(m, find(&r), r, "once"),
        Act::Deny(r) => answer(m, find(&r), r, "deny"),
        Act::Answer(prompt, answer) => {
            if let Some((profile, _)) = find(&prompt) {
                m.dispatch_to(&profile, Action::Clarify { prompt, answer });
            }
        }
        Act::Stop(t) => {
            let Some((profile, id)) = watch::split(&t.key) else {
                return;
            };
            let generation = m
                .profile_state(profile)
                .and_then(|s| s.open.get(id))
                .map(|v| v.execution_generation);
            if let Some(execution_generation) = generation {
                m.dispatch_to(
                    profile,
                    Action::Interrupt {
                        session_id: id.to_owned(),
                        execution_generation,
                    },
                );
            }
        }
        Act::Send(t, text) => {
            let Some((profile, id)) = watch::split(&t.key) else {
                return;
            };
            let (ticket, rx) = crate::control::ticket();
            m.dispatch_to(
                profile,
                Action::SendExternal {
                    session_id: Some(id.to_owned()),
                    text,
                    ticket,
                },
            );
            tokio::spawn(async move {
                let ok = matches!(rx.await, Ok(v) if v["ok"] == true);
                tell(Msg::Sent(ok));
            });
        }
    }
}

/// Only a choice the gateway offered, word for word.
fn answer(
    m: &Model,
    found: Option<(String, Vec<String>)>,
    prompt: talaria_gateway::prompt::PromptRef,
    choice: &str,
) {
    let Some((profile, choices)) = found else {
        return;
    };
    if choices.iter().any(|c| c == choice) {
        m.dispatch_to(
            &profile,
            Action::Approve {
                prompt,
                choice: choice.to_owned(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use talaria_gateway::{
        rpc::EventFrame,
        supervisor::{ConnState, Msg as Wire},
    };
    use talaria_ui::Dispatch;
    use tokio::sync::mpsc::UnboundedReceiver;

    use super::*;

    /// Talaria with one session open, and a stand-in for the helper.
    struct Desk {
        v: Voice,
        m: Model,
        done: UnboundedReceiver<Dispatch>,
        asked: UnboundedReceiver<String>,
        at: u64,
    }

    impl Desk {
        fn new() -> Self {
            let (tx, done) = unbounded_channel();
            let mut m = Model::new(tx);
            m.state = talaria_core::app::AppState::for_profile("default");
            let frames: Value = serde_json::from_str(include_str!(
                "../../talaria-gateway/tests/fixtures/handshake.v0.23.5.json"
            ))
            .unwrap();
            let runtime = serde_json::from_value(frames[4]["frame"]["result"].clone());
            let _ = m.state.apply(Wire::State(ConnState::Connected {
                runtime: Box::new(runtime.expect("a runtime")),
            }));
            m.state.session_mut("s1").title = Some("Kraft".into());
            m.state.selected = Some("s1".into());
            let (input, asked) = unbounded_channel();
            let v = Voice {
                helper: Some(Helper {
                    run: 1,
                    input,
                    spoke: true,
                    task: tokio::spawn(async {}).abort_handle(),
                }),
                ..Voice::default()
            };
            let mut d = Self {
                v,
                m,
                done,
                asked,
                at: now(),
            };
            d.helper(Heard::Route { private: true });
            d
        }
        fn helper(&mut self, h: Heard) {
            self.v.handle(Msg::Helper(1, Some(h)), &mut self.m);
        }
        /// Holds the keys, says `text`, lets go.
        fn says(&mut self, text: &str, confidence: f32) {
            self.v.handle(Msg::Key(true), &mut self.m);
            self.helper(Heard::Listening);
            assert_eq!(self.m.voice.phase, Phase::Listening);
            self.v.handle(Msg::Key(false), &mut self.m);
            let began = self.at.max(now());
            self.at = began + 900;
            let u = Utterance {
                text: text.into(),
                confidence,
                began,
                ended: self.at,
            };
            self.helper(Heard::Words(u, self.at));
        }
        /// What the helper was asked since the last look.
        fn told(&mut self) -> Vec<Value> {
            std::iter::from_fn(|| self.asked.try_recv().ok())
                .map(|l| serde_json::from_str(&l).expect("a line of JSON"))
                .collect()
        }
        /// The line it was last asked to say, played to its end.
        fn plays(&mut self) -> String {
            let told = self.told();
            let say = told
                .iter()
                .rev()
                .find(|v| v["do"] == "say")
                .expect("a line");
            self.at += 2000;
            let (id, at) = (say["id"].as_u64().unwrap(), self.at);
            self.helper(Heard::Speaking(id));
            self.helper(Heard::Finished { id, at });
            say["text"].as_str().unwrap().to_owned()
        }
        fn approval(&mut self, command: &str) {
            let _ = self.m.state.apply(Wire::Event {
                frame: EventFrame {
                    kind: "approval.request".into(),
                    payload: json!({ "prompt_id": "p1", "command": command, "choices": ["once", "deny"] }),
                    session_id: Some("s1".into()),
                    seq: None,
                    replay_epoch: None,
                    authority_epoch: None,
                    execution_generation: Some(1),
                    admission_id: None,
                },
                replayed: false,
            });
        }
        fn actions(&mut self) -> Vec<Action> {
            std::iter::from_fn(|| self.done.try_recv().ok())
                .map(|d| d.action)
                .collect()
        }
    }

    #[tokio::test]
    async fn a_message_is_read_back_then_sent_to_the_session_on_screen() {
        let mut d = Desk::new();
        d.says("run the tests", 0.4);
        assert_eq!(d.plays(), "To Kraft: run the tests. Say send it, or no.");
        assert!(d.actions().is_empty() && d.m.voice.draft.is_some());
        d.says("send it", 0.4);
        assert!(matches!(
            &d.actions()[..],
            [Action::SendExternal { session_id: Some(s), text, .. }] if s == "s1" && text == "run the tests"
        ));
        assert!(d.m.voice.draft.is_none());
    }

    #[tokio::test]
    async fn a_safe_command_is_allowed_by_voice_after_it_was_heard() {
        let mut d = Desk::new();
        d.approval("cargo test");
        // The request waits already: the first press is the user's to speak in all the same.
        d.says("what's happening", 0.9);
        assert_eq!(d.plays(), "Kraft needs you.");
        d.v.with(&mut d.m, |t, _| t.c.tick(u64::MAX / 2));
        assert_eq!(
            d.plays(),
            "Kraft wants to run: cargo test. Say run it, or no."
        );
        d.says("yes", 0.95);
        assert!(d.actions().is_empty());
        d.plays();
        d.says("run it", 0.95);
        assert!(matches!(
            &d.actions()[..],
            [Action::Approve { choice, prompt }] if choice == "once" && prompt.prompt_id == "p1"
        ));
    }

    #[tokio::test]
    async fn without_headphones_a_command_is_neither_read_out_nor_allowed() {
        let mut d = Desk::new();
        d.helper(Heard::Route { private: false });
        d.approval("cargo test");
        d.says("wait", 0.9);
        d.v.with(&mut d.m, |t, _| t.c.tick(u64::MAX / 2));
        let line = d.plays();
        assert!(
            line.contains("on screen") && !line.contains("cargo"),
            "{line}"
        );
        d.says("run it", 0.99);
        assert!(d.actions().is_empty());
        d.plays();
        d.says("no", 0.2);
        assert!(matches!(&d.actions()[..], [Action::Approve { choice, .. }] if choice == "deny"));
    }

    #[tokio::test]
    async fn practice_does_nothing_and_ending_lets_go_of_the_microphone() {
        let mut d = Desk::new();
        d.approval("cargo test");
        d.v.handle(Msg::Ui(VoiceAction::Practice(true)), &mut d.m);
        let u = Utterance {
            text: "run it".into(),
            confidence: 0.9,
            began: 1,
            ended: 2,
        };
        d.helper(Heard::Words(u, 2));
        assert!(matches!(&d.m.voice.practice, Some(Some(p)) if p.said == words::Said::Allow));
        assert!(d.actions().is_empty());
        d.says("wait", 0.9);
        d.told();
        d.v.handle(Msg::Ui(VoiceAction::End), &mut d.m);
        assert_eq!(d.told(), [json!({ "do": "rest" })]);
        assert_eq!(d.m.voice.phase, Phase::Off);
    }

    #[tokio::test]
    async fn a_failure_ends_the_conversation_and_says_why_until_dismissed() {
        let mut d = Desk::new();
        d.v.handle(Msg::Key(true), &mut d.m);
        d.helper(Heard::Failed("microphone".into()));
        assert_eq!(d.m.voice.phase, Phase::Off);
        assert!(d
            .m
            .voice
            .note
            .as_deref()
            .is_some_and(|n| n.contains("microphone")));
        d.v.handle(Msg::Ui(VoiceAction::End), &mut d.m);
        assert!(d.m.voice.note.is_none());
    }
}
