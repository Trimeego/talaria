//! `talaria status [--json] [--watch]`: reads the running app's status socket. No gpui, no gateway.

use std::{io::Write, path::Path, process::ExitCode};

use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::UnixStream,
};

use crate::{default_socket_path, Aggregate, Record, State};

const USAGE: &str = "usage: talaria status [--json] [--watch]";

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
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            Some(0)
        }
        _ => None,
    }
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
