//! Against the real Rex on this Mac, in a throwaway session it kills afterwards (never any other).
//! `cargo test -p talaria-rex --test live_rex -- --ignored --nocapture`
use std::time::Duration;

use talaria_rex::{cli::Rex, Event, State};

#[tokio::test]
#[ignore = "needs Rex running on this Mac"]
async fn a_new_terminal_is_listed_followed_and_gone() {
    let rex = Rex::find().expect("rex on this Mac");
    let dir = std::env::temp_dir().join(format!("talaria-live-rex-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dir = dir.to_string_lossy().into_owned();
    let label = format!("talaria-probe-{}", std::process::id());
    let mut events = rex.follow();
    assert_eq!(
        events.recv().await,
        Some(Event::Resync),
        "the stream opens with a resync"
    );

    // A terminal that reports it is waiting for permission once it starts.
    let osc = r"printf '\033]7501;state=blocked:kind=permission:app=probe\033\\'";
    let (sid, bid) = rex
        .new_terminal(None, &label, "Terminal", &dir, Some(osc))
        .await
        .expect("a terminal");
    let result = async {
        let mut blocked = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while !blocked {
            let ev = tokio::time::timeout_at(deadline, events.recv())
                .await
                .expect("a status event in time")
                .unwrap();
            blocked = matches!(&ev, Event::Status { block, record, .. }
                if *block == bid && record.state == State::Blocked);
        }
        let ts = rex.list().await.expect("a list");
        let t = ts
            .list
            .iter()
            .find(|t| t.block_id == bid)
            .expect("the new terminal");
        eprintln!(
            "listed: state={:?} app={:?}",
            t.status().state,
            t.status().app
        );
        assert_eq!(t.session_id, sid);
        assert_eq!(t.status().state, State::Blocked);
        assert_eq!(t.status().kind.as_deref(), Some("permission"));
        assert!(
            talaria_rex::is_under(t.cwd.as_deref().unwrap(), &dir),
            "opened in the folder"
        );
        // Bringing Rex forward at it: what Rex shows depends on its Remote Control setting, so this
        // only checks that the calls succeed; TALARIA_LIVE_FOCUS_WAIT keeps it on screen to look.
        rex.focus(t).await.expect("focus");
        if let Some(ms) = std::env::var("TALARIA_LIVE_FOCUS_WAIT")
            .ok()
            .and_then(|v| v.parse().ok())
        {
            tokio::time::sleep(Duration::from_millis(ms)).await;
        }
        // A second terminal goes into the same session.
        let (sid2, _) = rex
            .new_terminal(Some(&sid), &label, "Claude Code", &dir, None)
            .await
            .expect("a second terminal");
        assert_eq!(sid2, sid);
        assert!(rex.has_session(&sid).await);
    }
    .await;
    // Only the session this test made.
    let out = std::process::Command::new("rex")
        .args(["kill", &sid])
        .output();
    assert!(
        out.is_ok_and(|o| o.status.success()),
        "killed the probe session"
    );
    assert!(!rex.has_session(&sid).await);
    let _ = std::fs::remove_dir_all(&dir);
    result
}
