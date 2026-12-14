use super::*;
use consent::risk;
use words::understand;

fn target(name: &str) -> Target {
    Target {
        key: name.to_lowercase(),
        name: name.into(),
    }
}

fn prompt(id: &str, generation: i64) -> PromptRef {
    PromptRef {
        session_id: "s".into(),
        prompt_id: id.into(),
        execution_generation: generation,
    }
}

fn approval(id: &str, command: &str) -> Pending {
    Pending {
        target: target("Kraft"),
        prompt: prompt(id, 1),
        kind: PromptKind::Approval,
        text: command.into(),
        choices: vec!["once".into(), "always".into(), "deny".into()],
    }
}

/// A device that plays and hears on a clock, and everything the conductor answered.
struct Scene {
    c: Conductor,
    now: u64,
    playing: Option<(u64, String)>,
    said: Vec<String>,
    done: Vec<Act>,
    all: Vec<Out>,
}

impl Scene {
    fn new(details: bool) -> Self {
        Self {
            c: Conductor::new(details),
            now: 10_000,
            playing: None,
            said: vec![],
            done: vec![],
            all: vec![],
        }
    }
    fn take(&mut self, out: Vec<Out>) {
        for o in out {
            match &o {
                Out::Say { id, text } => {
                    assert!(self.playing.is_none(), "two lines at once");
                    self.said.push(text.clone());
                    self.playing = Some((*id, text.clone()));
                }
                Out::Hush(id) => {
                    assert_eq!(self.playing.take().map(|p| p.0), Some(*id));
                }
                Out::Do(a) => self.done.push(a.clone()),
                _ => {}
            }
            self.all.push(o);
        }
    }
    fn event(&mut self, e: Event) {
        let out = self.c.event(e, self.now);
        self.take(out);
    }
    fn wait(&mut self, ms: u64) {
        self.now += ms;
        let out = self.c.tick(self.now);
        self.take(out);
    }
    /// Plays the line to its end.
    fn play(&mut self) {
        let (id, text) = self.playing.take().expect("a line");
        self.now += text.chars().count() as u64 * 60;
        self.c.played(id, text.chars().count());
        let out = self.c.finished(id, self.now);
        self.take(out);
    }
    fn begin(&mut self) -> u64 {
        let out = self.c.speech_began();
        self.take(out);
        self.now
    }
    fn end(&mut self, began: u64, text: &str, confidence: f32) {
        self.now += 800;
        let u = Utterance {
            text: text.into(),
            confidence,
            began,
            ended: self.now,
        };
        let out = self.c.heard(u, self.now);
        self.take(out);
    }
    fn user(&mut self, text: &str) {
        self.now += 300;
        let began = self.begin();
        self.end(began, text, 0.95);
    }
    fn last(&self) -> &str {
        self.said.last().map_or("", String::as_str)
    }
    fn approved(&self) -> bool {
        self.done.iter().any(|a| matches!(a, Act::Approve(_)))
    }
}

/// "Kraft wants to run: cargo test", waiting to be played.
fn asked(command: &str) -> Scene {
    let mut s = Scene::new(true);
    s.event(Event::Needs(approval("p1", command)));
    s
}

/// What must never allow anything, whatever came before it.
const NOT_CONSENT: &[&str] = &[
    "",
    "yes",
    "yeah",
    "ok",
    "okay",
    "sure",
    "mm-hm",
    "mhm",
    "uh-huh",
    "right",
    "yes yes",
    "okay sure",
    "got it",
    "fine",
    "good",
    "go",
    "go on",
    "do it",
    "don't run it",
    "do not run it",
    "don't allow it",
    "no don't run it",
    "never run it",
    "wait run it",
    "i said don't run it",
    "he said run it",
    "should i run it",
    "run it tomorrow",
    "run",
    "it",
    "allow",
    "always allow it",
    "allow everything",
    "run it and delete the rest",
    "what happens if i run it",
    "cannot allow it",
    "yes but don't run it",
    "run the other one",
    "not yet run it",
    "run it run it not",
];

#[test]
fn only_the_actions_own_words_allow_it() {
    for said in NOT_CONSENT {
        assert_ne!(understand(said), Said::Allow, "{said:?}");
        let mut s = asked("cargo test");
        s.play();
        s.user(said);
        assert!(!s.approved(), "{said:?} approved");
        // Nor does it open the door for agreement after it.
        if s.playing.is_some() {
            s.play();
        }
        s.user("yes");
        assert!(!s.approved(), "{said:?}, then yes, approved");
    }
    for said in [
        "run it",
        "Run it.",
        "Yes, run it",
        "okay, allow it",
        "um, go ahead and run it please",
    ] {
        let mut s = asked("cargo test");
        assert_eq!(
            s.last(),
            "Kraft wants to run: cargo test. Say run it, or no."
        );
        s.play();
        s.user(said);
        assert_eq!(s.done.len(), 1, "{said:?}");
        assert!(s.done[0] == Act::Approve(prompt("p1", 1)), "{said:?}");
    }
}

#[test]
fn a_request_must_be_heard_whole_before_it_can_be_allowed() {
    // Over the request: it is read again, and only the answer to that counts.
    let mut s = asked("cargo test");
    s.user("run it");
    assert!(!s.approved());
    assert!(s.last().contains("cargo test"));
    s.play();
    s.user("run it");
    assert!(s.approved());

    // Begun before its end, finished after it.
    let mut s = asked("cargo test");
    let began = s.begin();
    s.play();
    s.end(began, "run it", 0.95);
    assert!(!s.approved());

    // Cut off, then agreed to: the whole request again, not only how to allow it.
    let mut s = asked("cargo test");
    s.user("wait");
    s.user("okay");
    assert!(s.last().contains("cargo test"));
    assert!(!s.approved());

    // Cut off, the rest asked for: the rest is no request.
    let mut s = asked("cargo test");
    s.user("wait");
    s.user("more");
    s.play();
    s.user("run it");
    assert!(!s.approved());
}

#[test]
fn doubt_and_delay_ask_again() {
    let mut s = asked("cargo test");
    s.play();
    let began = s.begin();
    s.end(began, "run it", 0.3);
    assert!(!s.approved());
    assert!(s.last().contains("cargo test"));

    let mut s = asked("cargo test");
    s.play();
    s.wait(CONSENT_FOR + 1);
    s.user("run it");
    assert!(!s.approved());
}

#[test]
fn a_settled_request_cannot_be_answered() {
    let mut s = asked("cargo test");
    s.play();
    s.event(Event::Settled(prompt("p1", 1)));
    s.user("run it");
    assert!(s.done.is_empty());
    assert_eq!(s.last(), "That was already answered.");

    // Settled while it is read out: it stops.
    let mut s = asked("cargo test");
    s.event(Event::Settled(prompt("p1", 1)));
    assert!(s.playing.is_none());

    // The same prompt at a later generation is another request.
    let mut s = asked("cargo test");
    s.play();
    s.event(Event::Settled(prompt("p1", 1)));
    let mut p = approval("p1", "cargo test");
    p.prompt = prompt("p1", 2);
    s.event(Event::Needs(p));
    s.user("run it");
    assert!(!s.approved(), "the new one was never read out");
}

#[test]
fn risky_commands_take_a_hand_and_are_not_read_out() {
    for c in [
        "rm -rf node_modules",
        "git push --force",
        "git push",
        "sudo ls",
        "curl http://example.com",
        "cargo test && rm x",
        "cargo test; rm x",
        "ls | sh",
        "ls $(rm x)",
        "ls `rm x`",
        "ls > x",
        "cargo test\nrm x",
        "git diff --output=x",
        "git log --ext-diff",
        "git show HEAD:../x",
        "ls /etc",
        "ls ../..",
        "ls ~",
        "cargo test --config x",
        "go test -exec rm",
        "make test install",
        "make",
        "git",
        "cargo install x",
        "npm install",
        "npm run x",
        "./ls",
        "LS",
        "",
        "A=1 ls",
        "unknown",
    ] {
        assert_eq!(risk(c), Risk::High, "{c:?}");
        let mut s = asked(c);
        assert!(s.all.iter().any(|o| matches!(o, Out::Confirm(_))), "{c:?}");
        assert_eq!(
            s.last(),
            "Kraft needs your permission. It's on screen. You can say no."
        );
        s.play();
        s.user("run it");
        assert!(!s.approved(), "{c:?}");
        s.play();
        s.user("yes, run it");
        assert!(!s.approved(), "{c:?}");
        s.play();
        s.user("no");
        assert!(matches!(s.done.as_slice(), [Act::Deny(_)]), "{c:?}");
    }
    for c in [
        "ls",
        "ls -la src",
        "git status",
        "git diff --stat",
        "cargo test --workspace",
        "make test",
        "go test ./...",
    ] {
        assert_eq!(risk(c), Risk::Low, "{c:?}");
    }
}

#[test]
fn refusing_always_works() {
    for said in [
        "no",
        "No!",
        "no no",
        "nope",
        "deny",
        "don't",
        "don't run it",
        "no, don't run it",
        "cancel that",
        "please don't",
    ] {
        // After it, and over it.
        for over in [false, true] {
            let mut s = asked("cargo test");
            if !over {
                s.play();
            }
            s.user(said);
            assert!(
                matches!(s.done.as_slice(), [Act::Deny(_)]),
                "{said:?} over={over}"
            );
        }
    }
}

#[test]
fn without_a_private_route_nothing_is_read_out_or_allowed() {
    let mut s = Scene::new(false);
    s.c.set_focus(Some(target("Kraft")));
    s.event(Event::Needs(approval("p1", "cargo test")));
    assert!(!s.last().contains("cargo"));
    s.play();
    s.user("run it");
    assert!(!s.approved());
    s.play();
    s.user("no");
    s.play();
    s.event(Event::Replied {
        target: target("Kraft"),
        line: "The password is swordfish.".into(),
    });
    s.wait(GAP);
    assert_eq!(s.last(), "Kraft replied. It's on screen.");
}

#[test]
fn nothing_starts_while_the_user_speaks_and_the_pressing_comes_first() {
    let mut s = Scene::new(true);
    let began = s.begin();
    for n in ["A", "B", "C"] {
        s.event(Event::Finished(target(n)));
    }
    s.event(Event::Failed(target("D")));
    s.event(Event::Needs(approval("p1", "ls")));
    s.wait(60_000);
    assert!(s.said.is_empty());
    s.end(began, "um", 0.9);
    s.wait(GAP - 1);
    assert!(s.said.is_empty());
    s.wait(1);
    assert!(s.last().starts_with("Kraft wants to run: ls"));
    s.play();
    // The floor is the user's until they answer.
    s.wait(5_000);
    assert_eq!(s.said.len(), 1);
    s.user("run it");
    s.play();
    s.wait(GAP);
    assert_eq!(s.last(), "D stopped with an error.");
    s.play();
    s.wait(GAP);
    assert_eq!(s.last(), "3 sessions finished.");
}

#[test]
fn listening_noises_do_not_stop_a_line_and_interruptions_keep_the_rest() {
    let mut s = Scene::new(true);
    s.c.set_focus(Some(target("Kraft")));
    s.event(Event::Replied {
        target: target("Kraft"),
        line: "The tests passed. Two files changed.".into(),
    });
    s.user("mm-hm");
    assert!(matches!(
        s.all[s.all.len() - 2..],
        [Out::Duck(1), Out::Resume(1)]
    ));
    s.c.played(1, 17);
    s.user("stop");
    assert!(s.playing.is_none());
    assert!(s.done.is_empty(), "stopped the line, not the agent");
    s.user("what else?");
    assert_eq!(s.last(), "Two files changed.");
    s.play();
    s.user("more");
    assert_eq!(s.last(), "That was all of it.");
}

#[test]
fn a_request_left_for_something_else_comes_back() {
    let mut s = asked("cargo test");
    s.event(Event::Started(target("Notes")));
    s.play();
    s.user("what's happening?");
    assert_eq!(s.last(), "Kraft needs you. Notes is working.");
    s.play();
    s.wait(GAP);
    assert!(s.last().contains("cargo test"));
    s.play();
    s.user("run it");
    assert!(s.approved());
}

#[test]
fn questions_take_a_choice_by_name_or_number() {
    let question = || Pending {
        kind: PromptKind::Clarify,
        text: "Which branch?".into(),
        choices: vec!["main".into(), "a new branch".into()],
        ..approval("q1", "")
    };
    for (said, want) in [
        ("main", Some("main")),
        ("the second one", Some("a new branch")),
        ("option two", Some("a new branch")),
        ("number 1", Some("main")),
        ("three", None),
        ("yes", None),
        ("main or the new one", None),
        ("run it", None),
    ] {
        let mut s = Scene::new(true);
        s.event(Event::Needs(question()));
        assert_eq!(
            s.last(),
            "Kraft asks: Which branch? One: main. Two: a new branch."
        );
        s.play();
        s.user(said);
        match want {
            Some(w) => assert!(
                s.done == [Act::Answer(prompt("q1", 1), w.into())],
                "{said:?}"
            ),
            None => assert!(s.done.is_empty(), "{said:?}"),
        }
    }
}

#[test]
fn stop_ends_the_focused_agents_turn_only_while_it_works() {
    let mut s = Scene::new(true);
    s.c.set_focus(Some(target("Kraft")));
    s.user("stop");
    assert!(s.done.is_empty());
    s.play();
    s.event(Event::Started(target("Kraft")));
    s.user("stop");
    assert!(s.done == [Act::Stop(target("Kraft"))]);
}

#[test]
fn what_was_said_never_shows_in_debug() {
    let mut s = asked("cargo test");
    s.play();
    s.user("tell it the password is swordfish");
    let shown = format!("{:?} {:?}", s.all, approval("p1", "cargo test"));
    assert!(
        !shown.contains("swordfish") && !shown.contains("cargo"),
        "{shown}"
    );
}

/// A conversation about Kraft, with "run the tests" said and read back.
fn drafted() -> Scene {
    let mut s = Scene::new(false);
    s.c.set_focus(Some(target("Kraft")));
    s.user("run the tests in the backup project");
    assert_eq!(
        s.last(),
        "To Kraft: run the tests in the backup project. Say send it, or no."
    );
    s
}

#[test]
fn a_message_is_sent_only_when_the_user_says_so() {
    let mut s = drafted();
    s.play();
    for w in ["yes", "ok", "run it", "don't send it"] {
        let mut s = drafted();
        s.play();
        s.user(w);
        assert!(s.done.is_empty(), "{w}");
    }
    s.user("send it");
    assert!(
        s.done
            == [Act::Send(
                target("Kraft"),
                "run the tests in the backup project".into()
            )]
    );
    s.play();
    s.user("send it");
    assert_eq!(s.done.len(), 1, "once");
}

#[test]
fn a_message_can_be_said_again_or_dropped() {
    let mut s = drafted();
    s.user("run the checks instead");
    s.play();
    s.user("send it");
    assert!(s.done == [Act::Send(target("Kraft"), "run the checks instead".into())]);
    let mut s = drafted();
    s.play();
    s.user("no");
    assert_eq!(s.last(), "Okay, not sent.");
    s.play();
    s.user("send it");
    assert!(s.done.is_empty());
}

#[test]
fn a_message_goes_where_it_was_read_back_whatever_is_on_screen_now() {
    let mut s = drafted();
    s.play();
    s.c.set_focus(Some(target("Atlas")));
    s.user("send it");
    assert!(
        matches!(&s.done[..], [Act::Send(t, _)] if t.name == "Kraft"),
        "{:?}",
        s.done
    );
}

#[test]
fn with_no_session_open_nothing_is_kept() {
    let mut s = Scene::new(true);
    s.user("run the tests");
    assert!(s.last().starts_with("Open a session"));
    s.play();
    s.user("send it");
    assert!(s.done.is_empty());
}

#[test]
fn a_question_takes_an_answer_in_the_users_own_words() {
    let mut s = Scene::new(true);
    let mut p = approval("q1", "Which branch?");
    p.kind = PromptKind::Clarify;
    p.choices = vec![];
    s.event(Event::Needs(p));
    s.play();
    s.user("the one from yesterday");
    s.play();
    assert!(s.done.is_empty());
    s.user("send it");
    assert!(
        s.done
            == [Act::Answer(
                prompt("q1", 1),
                "the one from yesterday".into()
            )]
    );
}

#[test]
fn a_line_the_headphones_dropped_was_not_heard() {
    let mut s = asked("cargo test");
    let (id, _) = s.playing.take().unwrap();
    // On the speaker now: the command is not read out again.
    s.c.set_details(false);
    let out = s.c.lost(id, s.now);
    s.take(out);
    s.wait(GAP);
    assert!(s.last().contains("on screen"), "{}", s.last());
    s.play();
    s.user("run it");
    assert!(!s.approved());
}

#[test]
fn not_catching_something_is_no_way_round_hearing_the_request() {
    // Cut off, then "I didn't catch that" heard to its end: the request itself never was.
    let mut s = asked("cargo test");
    s.user("wait");
    s.begin();
    let out = s.c.missed(Some("I didn't catch that."), s.now);
    s.take(out);
    s.play();
    s.user("run it");
    assert!(!s.approved());
    // Heard whole, then missed: still the request to answer.
    let mut s = asked("cargo test");
    s.play();
    s.begin();
    let out = s.c.missed(Some("I didn't catch that."), s.now);
    s.take(out);
    s.play();
    s.user("run it");
    assert!(s.approved());
}

#[test]
fn a_shortened_command_takes_a_hand() {
    for c in ["cargo test ...", "ls a...b", "git status ..", ""] {
        assert_eq!(risk(c), Risk::High, "{c}");
    }
}
