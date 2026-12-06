//! Attaches to a pane of Talaria on another Mac through this Mac's end of the SSH forward (ADR 0020),
//! types a command, and says how many bytes of screen came back and whether a marker appeared. The
//! screen itself is not printed.
//!
//! `peer_attach <local forward socket> <pane id> <marker>`

use std::time::{Duration, Instant};

use talaria_terminal::{client, wire::Size};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, sock, pane, marker] = &args[..] else {
        eprintln!("usage: peer_attach <socket> <pane> <marker>");
        std::process::exit(2);
    };
    let size = Size {
        cols: 100,
        rows: 30,
        cell_w: 8,
        cell_h: 16,
    };
    let mut a = match client::attach_peer(std::path::Path::new(sock), pane, size) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("attach failed: {e}");
            std::process::exit(1);
        }
    };
    a.write(format!("echo {marker}-$((40+2))\r").as_bytes());
    let want = format!("{marker}-42");
    let (mut bytes, mut seen, mut sizes) = (0usize, Vec::new(), 0);
    let until = Instant::now() + Duration::from_secs(10);
    while Instant::now() < until {
        match a.output.try_recv() {
            Ok(client::Output::Data(b)) => {
                bytes += b.len();
                seen.extend_from_slice(&b);
            }
            Ok(client::Output::Size(..)) => sizes += 1,
            Ok(other) => {
                println!("ended: {}", matches!(other, client::Output::Ended(_)));
                break;
            }
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
        if String::from_utf8_lossy(&seen).contains(&want) {
            break;
        }
    }
    println!(
        "bytes: {bytes}, size frames: {sizes}, ran the command: {}",
        String::from_utf8_lossy(&seen).contains(&want)
    );
}
