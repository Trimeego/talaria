use super::*;

const S: Duration = Duration::from_secs(1);

fn sig(key: &str, doing: Doing) -> Signal {
    Signal {
        key: key.into(),
        character: format!("{key}_face"),
        doing,
        failures: 0,
        seen: false,
        on_screen: false,
    }
}

struct Stage {
    d: Director,
    looks: Looks,
    t0: Instant,
}

impl Stage {
    fn new() -> Self {
        Stage {
            d: Director::default(),
            looks: Looks::default(),
            t0: Instant::now() + Duration::from_secs(3600),
        }
    }
    fn at(&mut self, secs: f64, signals: &[Signal]) -> Option<Frame> {
        let now = self.t0 + Duration::from_secs_f64(secs);
        self.d.frame(signals, &self.looks, now)
    }
    fn mood(&mut self, secs: f64, signals: &[Signal]) -> Mood {
        self.at(secs, signals).expect("a face").mood
    }
}

use Doing::*;

#[test]
fn every_default_look_is_one_the_device_takes() {
    for m in Mood::ALL {
        assert!(m.default_look().valid_for(m), "{m:?}");
        assert!(!m.label().is_empty());
    }
}

#[test]
fn nothing_happening_leaves_the_display_alone() {
    let mut s = Stage::new();
    assert_eq!(s.at(0., &[]), None);
    assert_eq!(s.at(1., &[sig("a", Rest(End::Complete))]), None);
    // What ended before Talaria was watching is not news.
    assert_eq!(s.at(2., &[sig("a", Rest(End::Failed))]), None);
    // A character just assigned shows up.
    s.d.introduce("a", s.t0);
    let f = s.at(3., &[sig("a", Rest(End::Quiet))]).unwrap();
    assert_eq!((f.mood, f.lasting), (Mood::Idle, false));
    assert_eq!(f.body["character"], "a_face");
    assert_eq!(f.body.get("duration_ms"), None);
}

#[test]
fn quick_tools_do_not_flicker() {
    let mut s = Stage::new();
    assert_eq!(
        s.mood(0., &[sig("a", Work(Mood::Thinking))]),
        Mood::Thinking
    );
    assert_eq!(
        s.mood(0.5, &[sig("a", Work(Mood::Reading))]),
        Mood::Thinking
    );
    assert_eq!(s.mood(1., &[sig("a", Work(Mood::Writing))]), Mood::Thinking);
    assert_eq!(s.mood(2.6, &[sig("a", Work(Mood::Writing))]), Mood::Writing);
    // Needing the user shows at once.
    assert_eq!(
        s.mood(2.7, &[sig("a", NeedsYou(Mood::Approval))]),
        Mood::Approval
    );
}

#[test]
fn a_finish_matches_the_work_then_waits_to_be_seen() {
    for (took, want) in [
        (10., Mood::DoneQuick),
        (100., Mood::Done),
        (400., Mood::DoneLong),
    ] {
        let mut s = Stage::new();
        s.at(0., &[sig("a", Work(Mood::Running))]);
        let done = [sig("a", Rest(End::Complete))];
        assert_eq!(s.mood(took, &done), want);
        assert_eq!(s.mood(took + 7., &done), want);
        assert_eq!(s.mood(took + 9., &done), Mood::Unread);
        assert_eq!(s.mood(took + 129., &done), Mood::Idle);
    }
    // Seen already: no waiting face.
    let mut s = Stage::new();
    s.at(0., &[sig("a", Work(Mood::Running))]);
    let mut done = sig("a", Rest(End::Complete));
    done.seen = true;
    assert_eq!(s.mood(5., &[done.clone()]), Mood::DoneQuick);
    assert_eq!(s.mood(14., &[done]), Mood::Idle);
}

#[test]
fn a_failure_stays_until_seen_and_an_interrupt_passes() {
    let mut s = Stage::new();
    s.at(0., &[sig("a", Work(Mood::Running))]);
    let mut f = sig("a", Rest(End::Failed));
    assert_eq!(s.mood(5., &[f.clone()]), Mood::Failed);
    assert_eq!(s.mood(300., &[f.clone()]), Mood::Failed);
    f.seen = true;
    assert_eq!(s.mood(301., &[f]), Mood::Idle);

    s.at(400., &[sig("a", Work(Mood::Running))]);
    let i = [sig("a", Rest(End::Interrupted))];
    assert_eq!(s.mood(401., &i), Mood::Interrupted);
    assert_eq!(s.mood(405., &i), Mood::Idle);
}

#[test]
fn failures_in_a_row_show_and_recovery_is_smug() {
    let mut s = Stage::new();
    let f = |n| Signal {
        failures: n,
        ..sig("a", Work(Mood::Thinking))
    };
    s.at(0., &[f(0)]);
    let one = s.at(1., &[f(1)]).unwrap();
    assert_eq!(
        (one.mood, &one.body["gesture"]),
        (Mood::Thinking, &json!("shake"))
    );
    assert_eq!(s.at(6., &[f(1)]).unwrap().body.get("gesture"), None);
    assert_eq!(s.mood(7., &[f(2)]), Mood::Doubt);
    assert_eq!(s.mood(12., &[f(2)]), Mood::Thinking);
    assert_eq!(s.at(13., &[f(3)]).unwrap().body["intensity"], 0.4);
    assert_eq!(s.at(14., &[f(5)]).unwrap().body["intensity"], 0.6);
    assert_eq!(s.at(15., &[f(20)]).unwrap().body["intensity"], 0.7);
    s.at(30., &[f(0)]);
    assert_eq!(
        s.mood(31., &[sig("a", Rest(End::Complete))]),
        Mood::Recovered
    );
}

#[test]
fn the_most_urgent_agent_has_the_display() {
    let mut s = Stage::new();
    let a = sig("a", Work(Mood::Running));
    let b = sig("b", Work(Mood::Writing));
    assert_eq!(s.at(0., std::slice::from_ref(&a)).unwrap().id.0, "a");
    // As urgent: the first keeps it for a while.
    assert_eq!(s.at(5., &[a.clone(), b.clone()]).unwrap().id.0, "a");
    assert_eq!(s.at(21., &[a.clone(), b.clone()]).unwrap().id.0, "b");
    let need = sig("a", NeedsYou(Mood::Question));
    assert_eq!(s.at(22., &[need, b.clone()]).unwrap().id.0, "a");
    // The one on screen wins a tie.
    let seen = Signal {
        on_screen: true,
        ..b
    };
    assert_eq!(s.at(23., &[a, seen]).unwrap().id.0, "b");
}

#[test]
fn an_agent_back_on_the_display_goes_on_escalating() {
    let mut s = Stage::new();
    let a = [sig("a", NeedsYou(Mood::Approval))];
    let f = s.at(0., &a).unwrap();
    assert_eq!(f.body["state"], "surprised");
    assert_eq!(f.body["escalate"].as_array().unwrap().len(), 3);
    assert_eq!(f.body["stay_awake"], true);
    let f = s.at(50., &a).unwrap();
    assert_eq!(
        (&f.body["state"], &f.body["intensity"]),
        (&json!("angry"), &json!(0.35))
    );
    assert_eq!(f.body["escalate"][0]["after_ms"], 130_000);
    assert_eq!(s.at(200., &a).unwrap().body.get("escalate"), None);
}

#[test]
fn the_user_can_change_a_row_and_reset_it() {
    let mut s = Stage::new();
    let mut look = Mood::Approval.default_look();
    look.steps[2].intensity = 80;
    assert!(s.looks.set(Mood::Approval, look.clone()));
    let a = [sig("a", NeedsYou(Mood::Approval))];
    s.at(0., &a);
    assert_eq!(s.at(181., &a).unwrap().body["intensity"], 0.8);

    let c = Config {
        url: Some("http://buddy.local".into()),
        looks: s.looks.clone(),
        ..Config::default()
    };
    assert_eq!(Config::parse(&c.to_json()), c);

    // Refused: unknown expression, steps out of order, a passing mood that never passes.
    for bad in [
        Look {
            state: "furious".into(),
            ..look.clone()
        },
        Look {
            intensity: 101,
            ..look.clone()
        },
        Look {
            steps: vec![look.steps[1].clone(), look.steps[0].clone()],
            ..look.clone()
        },
    ] {
        assert!(!s.looks.set(Mood::Approval, bad));
    }
    let mut done = Mood::Done.default_look();
    done.hold_s = 0;
    assert!(!s.looks.set(Mood::Done, done));
    assert_eq!(s.looks.get(Mood::Approval), look);
    // Setting the default again is the same as resetting.
    s.looks.set(Mood::Approval, Mood::Approval.default_look());
    assert!(!s.looks.changed(Mood::Approval));
}

#[test]
fn a_damaged_file_costs_only_its_damaged_parts() {
    assert_eq!(Config::parse("not json"), Config::default());
    let c = Config::parse(
        r#"{"url":"http://buddy.local","paused":"maybe","assigned":{"t:x":"cat"},
            "characters":7,"looks":{"idle":{"state":"happy","intensity":20},
            "done":{"state":"nope","intensity":1},"gone":{}}}"#,
    );
    assert_eq!(c.url.as_deref(), Some("http://buddy.local"));
    assert_eq!(c.assigned["t:x"], "cat");
    assert!(!c.paused && c.characters.is_empty());
    assert!(c.looks.changed(Mood::Idle) && !c.looks.changed(Mood::Done));
}

#[test]
fn addresses() {
    for (t, want) in [
        ("espbuddy.local", Some("http://espbuddy.local")),
        (" http://Buddy.local/ ", Some("http://buddy.local")),
        ("192.0.2.7:8080", Some("http://192.0.2.7:8080")),
        ("https://buddy.local", None),
        ("http://a/b", None),
        ("http://u:p@a", None),
        ("a b", None),
        ("", None),
    ] {
        assert_eq!(valid_url(t).as_deref(), want, "{t}");
    }
}

fn hook(event: &str, tool: &str, session: &str, at_ms: u64) -> AgentEvent {
    AgentEvent {
        terminal: "p1".into(),
        session: session.into(),
        event: event.into(),
        tool: (!tool.is_empty()).then(|| tool.into()),
        subagent: false,
        at_ms,
    }
}

#[test]
fn hooks_add_detail_and_the_terminal_decides() {
    let now = Instant::now();
    let rex = crate::terminals::RexView::default();
    let mut agents = Agents::default();
    let mut t = talaria_rex::Terminal::new("p1", "s");
    let doing = |t: &talaria_rex::Terminal, a: &Agents, at: Instant| {
        terminal_signal(&rex, a, t, "c", false, at).doing
    };
    let status = |t: &mut talaria_rex::Terminal, state: &str| {
        t.set_records(&json!({ "records": [{ "id": "", "state": state }] }))
    };

    // No status of its own: hooks alone, until they go quiet.
    agents.hear(&hook("PreToolUse", "Edit", "one", 10), now);
    assert_eq!(doing(&t, &agents, now), Work(Mood::Writing));
    assert_eq!(doing(&t, &agents, now + 700 * S), Rest(End::Quiet));

    status(&mut t, "working");
    assert_eq!(doing(&t, &agents, now), Work(Mood::Writing));
    // An older hook arriving late, and another Claude run inside this one, change nothing.
    agents.hear(&hook("PreToolUse", "Read", "one", 9), now);
    agents.hear(&hook("PreToolUse", "Read", "two", 20), now);
    assert_eq!(doing(&t, &agents, now), Work(Mood::Writing));
    // Interrupted: no Stop comes, but the terminal is idle.
    status(&mut t, "idle");
    assert_eq!(doing(&t, &agents, now), Rest(End::Quiet));
    status(&mut t, "blocked");
    assert_eq!(doing(&t, &agents, now), NeedsYou(Mood::Approval));
    agents.hear(&hook("PostToolUseFailure", "Bash", "one", 30), now);
    agents.hear(&hook("PostToolUseFailure", "Bash", "one", 31), now);
    status(&mut t, "working");
    let s = terminal_signal(&rex, &agents, &t, "c", false, now);
    assert_eq!((s.doing, s.failures), (Work(Mood::Thinking), 2));
    agents.hear(&hook("Stop", "", "one", 40), now);
    status(&mut t, "idle");
    assert_eq!(doing(&t, &agents, now), Rest(End::Complete));
}

#[test]
fn a_turn_that_ends_quietly_is_not_news_unless_a_hook_says_so_at_once() {
    let mut s = Stage::new();
    s.mood(0., &[sig("a", Work(Mood::Writing))]);
    assert_eq!(s.mood(40., &[sig("a", Rest(End::Quiet))]), Mood::Idle);
    // The hook's word arrives a moment later.
    assert_eq!(s.mood(41., &[sig("a", Rest(End::Complete))]), Mood::Done);
    // Much later it is about a turn long over.
    let mut s = Stage::new();
    s.mood(0., &[sig("a", Work(Mood::Writing))]);
    assert_eq!(s.mood(40., &[sig("a", Rest(End::Quiet))]), Mood::Idle);
    assert_eq!(s.mood(60., &[sig("a", Rest(End::Complete))]), Mood::Idle);
    // And the next turn is timed from its own start.
    s.mood(100., &[sig("a", Work(Mood::Writing))]);
    assert_eq!(
        s.mood(110., &[sig("a", Rest(End::Complete))]),
        Mood::DoneQuick
    );
}

#[test]
fn a_face_shows_only_with_a_buddy_an_assignment_and_a_made_icon() {
    let mut v = View::default();
    let agent = session_key("default", "s1");
    let mut c = Config {
        url: Some("http://buddy.local".into()),
        ..Config::default()
    };
    c.characters.extend(Character::new("cat", "Cat", None));
    c.assigned.insert(agent.clone(), "cat".into());
    v.config = std::sync::Arc::new(c.clone());
    assert_eq!(v.face(&agent), None, "no icon made yet");
    v.faces.insert("cat".into(), "/tmp/cat.face.png".into());
    assert_eq!(
        v.face(&agent),
        Some(std::path::Path::new("/tmp/cat.face.png"))
    );
    assert_eq!(v.character_name(&agent), Some("Cat"));
    assert_eq!(v.face(&session_key("default", "other")), None);
    c.characters.clear(); // another device, without that character
    v.config = std::sync::Arc::new(c.clone());
    assert_eq!(v.face(&agent), None);
    c.characters.extend(Character::new("cat", "Cat", None));
    c.url = None; // no buddy registered
    v.config = std::sync::Arc::new(c);
    assert_eq!(v.face(&agent), None);
}
