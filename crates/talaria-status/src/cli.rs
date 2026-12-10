//! The `talaria` command line: `status` reads the status socket; `open`, `send` and `sessions` ask the
//! running app through its control socket. No gpui, no gateway.

use std::{io::Write, path::Path, process::ExitCode};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

use crate::{default_socket_path, Aggregate, Record, State};

const USAGE: &str = "usage:
  talaria status [--json] [--watch]       what every session is doing
  talaria open [<session>]                bring Talaria forward, on a session
  talaria send <text> [--session <id> | --new]
                                          send a prompt (text '-' reads standard input)
  talaria sessions [--json]               recent sessions
  talaria attention signin <helper> [<reason>]
                                          ask the user to run a sign-in helper
  talaria help [<topic> | all]            Talaria's manual (talaria help lists the topics)
  talaria mcp                             an MCP server that helps agents help you with Talaria";

/// Runs a CLI subcommand if `args` (after the program name) is one. `None` means start the app.
pub fn run(args: &[String]) -> Option<u8> {
    match args.first().map(String::as_str) {
        Some("status") => {
            let json = args.iter().any(|a| a == "--json");
            let watch = args.iter().any(|a| a == "--watch");
            if args[1..].iter().any(|a| a != "--json" && a != "--watch") {
                eprintln!("{USAGE}");
                return Some(2);
            }
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime");
            Some(exit_code(rt.block_on(status(
                &default_socket_path(),
                json,
                watch,
            ))))
        }
        Some("mcp") => Some(crate::mcp::serve()),
        // Typed into a sign-in helper's terminal by Talaria (ADR 0022); not for people.
        Some("signin-run") => match &args[1..] {
            [id] => Some(signin_run(id)),
            _ => {
                eprintln!("usage: talaria signin-run <helper>");
                Some(2)
            }
        },
        Some("attention") => {
            let req = match &args[1..] {
                [verb, helper, reason @ ..] if verb == "signin" => {
                    crate::control::Request::RequestSignin {
                        helper: helper.clone(),
                        // A failure path may pass a whole message: only its first line is shown.
                        reason: talaria_core::signin_helpers::one_line_reason(&reason.join(" ")),
                        terminal: std::env::var("TALARIA_PANE").ok().filter(|p| !p.is_empty()),
                        wait: false,
                    }
                }
                _ => {
                    eprintln!("{USAGE}");
                    return Some(2);
                }
            };
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime");
            Some(control(
                rt.block_on(crate::control::request(
                    &crate::control::default_control_path(),
                    &req,
                )),
                false,
            ))
        }
        Some(cmd @ ("open" | "send" | "sessions")) => {
            // `--help` before any `--` is a question, never text to send (`send -- --help` sends it).
            if args[1..]
                .iter()
                .take_while(|a| *a != "--")
                .any(|a| a == "--help" || a == "-h")
            {
                println!("{USAGE}");
                return Some(0);
            }
            let req = match parse_control(cmd, &args[1..]) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("{e}\n{USAGE}");
                    return Some(2);
                }
            };
            let json = cmd == "sessions" && args.iter().any(|a| a == "--json");
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("runtime");
            Some(control(
                rt.block_on(crate::control::request(
                    &crate::control::default_control_path(),
                    &req,
                )),
                json,
            ))
        }
        // `talaria help` alone keeps printing the usage; with a topic it is the manual.
        Some("help") if args.len() > 1 => {
            match talaria_core::guide::help(Some(&args[1..].join(" "))) {
                Ok(text) => {
                    println!("{text}");
                    Some(0)
                }
                Err(e) => {
                    eprintln!(
                        "{e}\n\n{}",
                        talaria_core::guide::help(None).unwrap_or_default()
                    );
                    Some(2)
                }
            }
        }
        Some("--help" | "-h" | "help") => {
            println!(
                "{USAGE}\n\n{}",
                talaria_core::guide::help(None).unwrap_or_default()
            );
            Some(0)
        }
        _ => None,
    }
}

/// Runs one sign-in helper on this terminal (Talaria typed this line, ADR 0022): the helper comes
/// from the user's file, never from the command line; its output stays on the terminal; only its
/// exit status goes to Talaria.
fn signin_run(id: &str) -> u8 {
    use talaria_core::signin_helpers;
    let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) else {
        eprintln!("HOME is not set.");
        return 2;
    };
    let dir = default_socket_path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let config = signin_helpers::load(&dir, &home);
    let Some(h) = config.helper(id) else {
        eprintln!(
            "No usable sign-in helper “{id}” in {}.",
            dir.join(signin_helpers::FILE_NAME).display()
        );
        for p in &config.problems {
            eprintln!("  {p}");
        }
        return 2;
    };
    println!("{}…", h.label);
    let code = match std::process::Command::new(&h.program)
        .args(&h.argv)
        .status()
    {
        Ok(s) => s.code().unwrap_or_else(|| {
            use std::os::unix::process::ExitStatusExt;
            128 + s.signal().unwrap_or(0)
        }),
        Err(e) => {
            eprintln!("Could not start {}: {e}", h.program.display());
            127
        }
    };
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let told = rt.block_on(crate::control::request(
        &crate::control::default_control_path(),
        &crate::control::Request::SigninDone {
            helper: id.to_owned(),
            exit: code,
        },
    ));
    if told.is_err() {
        eprintln!("(Talaria is not running, so no agent was told.)");
    }
    if code != 0 {
        eprintln!(
            "\n{} failed (exit status {code}). Run it again here (↑, Return), or close this terminal.",
            h.label
        );
    }
    u8::try_from(code).unwrap_or(1)
}

/// The control request a command line asks for.
pub fn parse_control(cmd: &str, rest: &[String]) -> Result<crate::control::Request, String> {
    use crate::control::Request;
    match cmd {
        "open" => match rest {
            [] => Ok(Request::Open { session_id: None }),
            [id] if !id.starts_with('-') => Ok(Request::Open {
                session_id: Some(id.clone()),
            }),
            _ => Err("open takes at most one session id".into()),
        },
        "sessions" => {
            if rest.iter().all(|a| a == "--json") {
                Ok(Request::Sessions)
            } else {
                Err("sessions takes only --json".into())
            }
        }
        "send" => {
            let (mut words, mut session_id, mut new) = (Vec::new(), None, false);
            let mut it = rest.iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--new" => new = true,
                    "--session" => {
                        session_id = Some(it.next().ok_or("--session needs an id")?.clone())
                    }
                    "--" => {
                        words.extend(it.by_ref().cloned());
                    }
                    _ => words.push(a.clone()),
                }
            }
            let mut text = words.join(" ");
            if text == "-" {
                text.clear();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                    .map_err(|e| format!("could not read standard input: {e}"))?;
            }
            let req = Request::Send {
                text,
                session_id,
                new,
            };
            req.validate()?;
            Ok(req)
        }
        _ => Err(format!("unknown command {cmd}")),
    }
}

/// Prints a control reply; the exit code is 0 only when the app said ok.
fn control(reply: Result<serde_json::Value, String>, json: bool) -> u8 {
    let v = match reply {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    if v.get("ok").and_then(serde_json::Value::as_bool) != Some(true) {
        eprintln!(
            "{}",
            v.get("error")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("Talaria refused the request")
        );
        return 1;
    }
    if json {
        println!("{}", v.get("sessions").cloned().unwrap_or_default());
        return 0;
    }
    if let Some(rows) = v.get("sessions").and_then(serde_json::Value::as_array) {
        if rows.is_empty() {
            println!("no sessions");
        }
        for r in rows {
            let s = |k: &str| r.get(k).and_then(serde_json::Value::as_str).unwrap_or("");
            println!(
                "{:<11} {}/{}  {}",
                s("state"),
                s("profile"),
                s("session_id"),
                s("title")
            );
        }
    } else if let Some(m) = v.get("message").and_then(serde_json::Value::as_str) {
        println!("{m}");
    }
    0
}

fn exit_code(c: ExitCode) -> u8 {
    u8::from(c != ExitCode::SUCCESS)
}

async fn open(path: &Path, op: &str) -> Result<BufReader<UnixStream>, String> {
    let mut s = UnixStream::connect(path).await.map_err(|e| {
        format!("Talaria is not running, or its status socket is unreachable ({e})")
    })?;
    s.write_all(format!("{{\"op\":\"{op}\"}}\n").as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    Ok(BufReader::new(s))
}

/// One line of the socket, parsed.
pub enum Line {
    Record(Record),
    Aggregate(State),
    Other,
}

pub fn parse_line(l: &str) -> Line {
    if let Ok(r) = serde_json::from_str::<Record>(l) {
        Line::Record(r)
    } else if let Ok(a) = serde_json::from_str::<Aggregate>(l) {
        Line::Aggregate(a.aggregate)
    } else {
        Line::Other
    }
}

/// The aggregate and every session, from one snapshot.
pub async fn snapshot(path: &Path) -> Result<(State, Vec<Record>), String> {
    let mut r = open(path, "snapshot").await?;
    let (mut agg, mut recs) = (State::Idle, Vec::new());
    let mut line = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line).await.map_err(|e| e.to_string())? == 0 {
            break;
        }
        match parse_line(line.trim()) {
            Line::Record(x) => recs.push(x),
            Line::Aggregate(a) => agg = a,
            Line::Other => {}
        }
    }
    Ok((agg, recs))
}

async fn status(path: &Path, json: bool, watch: bool) -> ExitCode {
    let out = std::io::stdout();
    if watch {
        let mut r = match open(path, "subscribe").await {
            Ok(r) => r,
            Err(e) => return fail(&e),
        };
        let mut line = String::new();
        loop {
            line.clear();
            match r.read_line(&mut line).await {
                Ok(0) => return ExitCode::SUCCESS,
                Ok(_) => {
                    let l = line.trim();
                    let mut o = out.lock();
                    let ok = if json {
                        writeln!(o, "{l}")
                    } else {
                        match parse_line(l) {
                            Line::Record(x) => writeln!(o, "{}", record_text(&x)),
                            Line::Aggregate(a) => writeln!(o, "aggregate: {}", a.as_str()),
                            Line::Other => Ok(()),
                        }
                    };
                    // A closed pipe (`| head`) ends the watch quietly.
                    if ok.and_then(|_| o.flush()).is_err() {
                        return ExitCode::SUCCESS;
                    }
                }
                Err(e) => return fail(&e.to_string()),
            }
        }
    }
    match snapshot(path).await {
        Ok((agg, recs)) => {
            let mut o = out.lock();
            if json {
                let v = serde_json::json!({ "v": 1, "aggregate": agg, "sessions": recs });
                let _ = writeln!(o, "{v}");
            } else {
                let _ = writeln!(o, "aggregate: {}", agg.as_str());
                for r in &recs {
                    let _ = writeln!(o, "{}", record_text(r));
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}

fn record_text(r: &Record) -> String {
    if r.kind == crate::Kind::Terminal {
        return format!(
            "{:<11} terminal  {}  (since {})",
            r.state.as_str(),
            r.title,
            r.since
        );
    }
    format!(
        "{:<11} {}/{}  {}  (since {})",
        r.state.as_str(),
        r.profile,
        short(&r.session_id),
        r.title,
        r.since
    )
}

fn short(id: &str) -> &str {
    let end = id.char_indices().nth(12).map_or(id.len(), |(i, _)| i);
    &id[..end]
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("talaria: {msg}");
    ExitCode::FAILURE
}
