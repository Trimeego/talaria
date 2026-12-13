//! The host against a real login shell, on a throwaway socket. The host runs on a thread here; the app
//! runs it as its own process (`talaria terminal-host`). zsh reads a throwaway `ZDOTDIR`, not the
//! developer's startup files (oh-my-zsh's update question once hung these tests), and every wait has a
//! deadline, so a failure is reported, not waited on.
use std::{
    path::PathBuf,
    sync::Once,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedReceiver;

use talaria_terminal::{
    client::{self, Output},
    wire::Size,
};

const SIZE: Size = Size {
    cols: 80,
    rows: 24,
    cell_w: 8,
    cell_h: 16,
};

/// Startup files for the tests' zsh. In a folder holding `.ask-first` they ask a one-key question
/// before the first prompt, as oh-my-zsh's update check does.
const ZSHRC: &str = "if [[ -e .ask-first ]]; then print -n 'Update? [Y/n] '; read -r -k 1 a; echo; echo \"answered-[$a]\"; fi\n";

/// A host on a throwaway socket in a fresh folder, its shells reading `ZSHRC`.
fn start_host(tag: &str) -> (PathBuf, PathBuf) {
    static ZDOTDIR: Once = Once::new();
    ZDOTDIR.call_once(|| {
        let z = std::env::temp_dir().join(format!("tz-{}", std::process::id()));
        std::fs::create_dir_all(&z).unwrap();
        std::fs::write(z.join(".zshrc"), ZSHRC).unwrap();
        // Before any host starts: shells inherit these, and every test sets the same values. zsh by
        // name, since the host starts `$SHELL` and CI's Macs log in with bash 3.2, which reads no
        // `.zshrc` and never turns on bracketed paste.
        std::env::set_var("ZDOTDIR", &z);
        std::env::set_var("SHELL", "/bin/zsh");
    });
    let dir = std::env::temp_dir().join(format!("{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sock = dir.join("t.sock");
    {
        let sock = sock.clone();
        std::thread::spawn(move || talaria_terminal::host::run(&sock, None));
    }
    let deadline = Instant::now() + Duration::from_secs(3);
    while !client::running(&sock) {
        assert!(Instant::now() < deadline, "host never answered");
        std::thread::sleep(Duration::from_millis(20));
    }
    (dir, sock)
}

/// The next message, failing after ten seconds; None once the sender is gone.
fn next<T>(rx: &mut UnboundedReceiver<T>, what: &str) -> Option<T> {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match rx.try_recv() {
            Ok(v) => return Some(v),
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => return None,
            Err(_) => {
                assert!(Instant::now() < deadline, "waited too long for {what}");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Reads output until `want` shows up in what has arrived, or fails after ten seconds.
fn until(att: &mut client::Attachment, seen: &mut Vec<u8>, want: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !String::from_utf8_lossy(seen).contains(want) {
        assert!(Instant::now() < deadline, "never saw {want:?}");
        match att.output.try_recv() {
            Ok(Output::Data(b)) => seen.extend(b),
            Ok(Output::Size(..)) => {}
            Ok(other) => panic!("ended early: {other:?}"),
            Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

#[test]
fn a_shell_outlives_its_viewer_and_comes_back_whole() {
    let (dir, sock) = start_host("tt");
    let mut watch = client::watch(&sock).unwrap();
    assert_eq!(next(&mut watch, "the list").unwrap().len(), 0);

    // A program that reports it waits for permission, typed in once the shell starts.
    let cwd = dir.to_string_lossy().into_owned();
    let osc = r"printf '\033]7501;state=blocked:kind=permission:app=probe\033\\'; echo READY";
    let id = client::open(&sock, &cwd, "Terminal", Some(osc), SIZE).unwrap();
    let blocked = loop {
        let list = next(&mut watch, "the blocked record").expect("updates");
        if let Some(t) = list.iter().find(|t| t.id == id && !t.records.is_empty()) {
            break talaria_terminal::to_terminal(t);
        }
    };
    let status = blocked.status();
    assert_eq!(status.state, talaria_rex::State::Blocked);
    assert_eq!(status.kind.as_deref(), Some("permission"));
    assert_eq!(blocked.display_name(), "probe");
    assert!(talaria_terminal::is_embedded(&blocked.block_id));

    let mut att = client::attach(&sock, &id, SIZE).unwrap();
    let mut seen = Vec::new();
    until(&mut att, &mut seen, "READY");
    att.write(b"export TT_MARK=still-here; echo first-$((40+2))\n");
    until(&mut att, &mut seen, "first-42");
    drop(att);

    // Nobody is looking; the shell goes on. Reattach at another size: the snapshot has the past.
    std::thread::sleep(Duration::from_millis(200));
    let wide = Size { cols: 100, ..SIZE };
    let mut att = client::attach(&sock, &id, wide).unwrap();
    let mut seen = Vec::new();
    until(&mut att, &mut seen, "first-42");
    att.write(b"echo again-$TT_MARK\n");
    until(&mut att, &mut seen, "again-still-here");
    att.write(b"tput cols\n");
    until(&mut att, &mut seen, "100");

    // A phone opens it too: the terminal takes the phone's size, and the first viewer is told.
    let small = Size {
        cols: 49,
        rows: 36,
        ..SIZE
    };
    let sized = |att: &mut client::Attachment| loop {
        match next(&mut att.output, "a size") {
            Some(Output::Size(s, mine)) => break (s, mine),
            Some(Output::Data(_)) => {}
            other => panic!("ended early: {other:?}"),
        }
    };
    let mut phone = client::attach(&sock, &id, small).unwrap();
    assert_eq!(sized(&mut att), (small, false));
    assert!(client::peek(&sock, &id)
        .unwrap()
        .contains("again-still-here"));
    // The Mac takes it back: the phone is told, and the Mac knows it asked.
    att.resize(wide);
    assert_eq!(sized(&mut att), (wide, true));
    assert_eq!(sized(&mut phone), (wide, false));
    drop(phone);

    client::close(&sock, &id).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert!(Instant::now() < deadline, "never ended");
        match att.output.try_recv() {
            Ok(Output::Ended(_)) => break,
            Ok(Output::Lost) => panic!("lost the host"),
            Ok(_) | Err(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while !client::list(&sock).unwrap().is_empty() {
        assert!(Instant::now() < deadline, "still listed after it ended");
        std::thread::sleep(Duration::from_millis(50));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_snapshot_rebuilds_the_screen_modes_and_alternate_screen() {
    use libghostty_vt::{mode::Mode, Terminal};
    let mut a = Terminal::new(40, 6).unwrap();
    a.set_scrollback_max_lines(Some(1000)).unwrap();
    for i in 0..20 {
        a.vt_write(format!("line {i} \x1b[1;31mred\x1b[0m\r\n").as_bytes());
    }
    a.vt_write(b"\x1b[?2004h\x1b[?1049h\x1b[2J\x1b[Hfull screen\x1b[3;5Hhere");
    let mut b = Terminal::new(40, 6).unwrap();
    b.set_scrollback_max_lines(Some(1000)).unwrap();
    b.vt_write(&talaria_terminal::host::snapshot(&a));
    assert_eq!(b.active_screen().unwrap(), a.active_screen().unwrap());
    assert!(b.mode(Mode::BRACKETED_PASTE).unwrap());
    assert_eq!(
        (b.cursor_x().unwrap(), b.cursor_y().unwrap()),
        (a.cursor_x().unwrap(), a.cursor_y().unwrap())
    );
    let text = |t: &Terminal| {
        let mut f = libghostty_vt::fmt::Formatter::new(t).unwrap();
        f.set_format(libghostty_vt::fmt::Format::Plain).unwrap();
        f.format_alloc(None).unwrap().to_vec()
    };
    assert_eq!(text(&b), text(&a));
}

/// A program asking for the colour scheme (CSI ?996n) and the background (OSC 11) hears the app's
/// palette: light once the app says so, dark after it switches back.
#[test]
fn programs_asking_hear_the_apps_light_or_dark_palette() {
    let (dir, sock) = start_host("tc");
    client::set_appearance(&sock, true, None).unwrap();
    let cwd = dir.to_string_lossy().into_owned();
    let id = client::open(&sock, &cwd, "Terminal", Some("echo READY"), SIZE).unwrap();
    let mut att = client::attach(&sock, &id, SIZE).unwrap();
    let mut seen = Vec::new();
    until(&mut att, &mut seen, "READY");
    // Raw mode, ask both, print what came back with ESC spelled out.
    std::fs::write(
        dir.join("probe.py"),
        "import os, select, termios, tty\n\
         o = termios.tcgetattr(0)\n\
         tty.setraw(0)\n\
         os.write(1, b'\\x1b[?996n\\x1b]11;?\\x1b\\\\')\n\
         r = b''\n\
         while select.select([0], [], [], 0.5)[0]:\n    r += os.read(0, 256)\n\
         termios.tcsetattr(0, termios.TCSADRAIN, o)\n\
         print('GOT', r.decode().replace(chr(27), '<E>'), 'END')\n",
    )
    .unwrap();
    let probe = "python3 probe.py\n";
    att.write(probe.as_bytes());
    until(&mut att, &mut seen, " END");
    let got = String::from_utf8_lossy(&seen).into_owned();
    assert!(got.contains("<E>[?997;2n"), "light scheme: {got}");
    assert!(
        got.contains("rgb:fafa/fbfb/fdfd"),
        "light background: {got}"
    );
    client::set_appearance(&sock, false, None).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let mut seen = Vec::new();
    att.write(probe.as_bytes());
    until(&mut att, &mut seen, " END");
    let got = String::from_utf8_lossy(&seen).into_owned();
    assert!(got.contains("<E>[?997;1n"), "dark scheme: {got}");
    assert!(got.contains("rgb:0b0b/1b1b/3a3a"), "dark background: {got}");
    // A tint's own colours, as the app sends them, are what programs are told.
    client::set_appearance(&sock, false, Some((0xececf1, 0x0a0a0c))).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let mut seen = Vec::new();
    att.write(probe.as_bytes());
    until(&mut att, &mut seen, " END");
    let got = String::from_utf8_lossy(&seen).into_owned();
    assert!(got.contains("<E>[?997;1n"), "dark scheme: {got}");
    assert!(got.contains("rgb:0a0a/0a0a/0c0c"), "tint background: {got}");
    client::close(&sock, &id).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pane split from a terminal joins its group and opens in its folder; the group outlives the pane it
/// began with, and closing the group's id ends every pane left.
#[test]
fn panes_share_a_terminal_that_outlives_its_first_pane_and_close_together() {
    let (dir, sock) = start_host("tp");
    let cwd = dir.to_string_lossy().into_owned();
    let first = client::open(&sock, &cwd, "Terminal", None, SIZE).unwrap();
    let second = client::split(&sock, &first, SIZE).unwrap();
    let third = client::split(&sock, &second, SIZE).unwrap();
    let list = client::list(&sock).unwrap();
    let ts = talaria_terminal::fold(&list);
    assert_eq!(ts.len(), 1, "one terminal");
    assert_eq!(ts[0].block_id, format!("talaria:{first}"));
    assert_eq!(
        ts[0].panes,
        vec![first.clone(), second.clone(), third.clone()]
    );
    let pane = list.iter().find(|i| i.id == third).unwrap();
    assert_eq!(pane.group.as_deref(), Some(first.as_str()));
    assert_eq!(pane.cwd, cwd);

    // The first pane's shell exits; the other two stay one terminal under the first's id.
    let mut att = client::attach(&sock, &first, SIZE).unwrap();
    att.write(b"exit\n");
    let deadline = Instant::now() + Duration::from_secs(10);
    while client::list(&sock).unwrap().iter().any(|i| i.id == first) {
        assert!(Instant::now() < deadline, "the first pane never ended");
        std::thread::sleep(Duration::from_millis(50));
    }
    let ts = talaria_terminal::fold(&client::list(&sock).unwrap());
    assert_eq!(ts.len(), 1);
    assert_eq!(ts[0].block_id, format!("talaria:{first}"));
    assert_eq!(ts[0].panes, vec![second.clone(), third.clone()]);

    // End: the group's id closes every pane, though no pane has that id any more.
    client::close(&sock, &first).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !client::list(&sock).unwrap().is_empty() {
        assert!(Instant::now() < deadline, "panes still running after End");
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        client::split(&sock, &second, SIZE).is_err(),
        "nothing to split"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A command Talaria types into a new terminal waits for the shell's first prompt: a question the
/// startup files ask first gets the user's answer, not the command's first character.
#[test]
fn a_typed_command_waits_for_the_prompt_not_a_startup_question() {
    let (dir, sock) = start_host("tq");
    std::fs::write(dir.join(".ask-first"), "").unwrap();
    let cwd = dir.to_string_lossy().into_owned();
    let id = client::open(
        &sock,
        &cwd,
        "Terminal",
        Some("echo 'typed' $((40+2))"),
        SIZE,
    )
    .unwrap();
    let mut att = client::attach(&sock, &id, SIZE).unwrap();
    let mut seen = Vec::new();
    until(&mut att, &mut seen, "Update? [Y/n]");
    std::thread::sleep(Duration::from_millis(600));
    att.write(b"n");
    until(&mut att, &mut seen, "typed 42");
    let got = String::from_utf8_lossy(&seen).into_owned();
    assert!(got.contains("answered-[n]"), "the question got: {got}");
    client::close(&sock, &id).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}
