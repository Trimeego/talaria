//! Opens a terminal through the real host, starting it from a Talaria binary if none runs:
//! `cargo run -p talaria-terminal --example open_terminal -- <talaria binary> <folder> [command]`.
//! With `HOME` pointed at a throwaway folder it leaves the user's own terminals alone.
//! `open_terminal <talaria binary> --split <pane id>` opens a pane beside that one instead.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(exe), Some(dir)) = (args.first(), args.get(1)) else {
        eprintln!("usage: open_terminal <talaria binary> <folder> [command]");
        std::process::exit(2);
    };
    let path = talaria_terminal::client::default_socket_path();
    talaria_terminal::client::ensure_host(&path, std::path::Path::new(exe)).expect("a host");
    let size = talaria_terminal::wire::Size {
        cols: 100,
        rows: 30,
        cell_w: 8,
        cell_h: 17,
    };
    if dir == "--split" {
        let pane = args.get(2).expect("a pane id");
        let id = talaria_terminal::client::split(&path, pane, size).expect("a pane");
        println!("{id}");
        return;
    }
    let label = if args.get(2).is_some() {
        "Claude Code"
    } else {
        "Terminal"
    };
    let id =
        talaria_terminal::client::open(&path, dir, label, args.get(2).map(String::as_str), size)
            .expect("a terminal");
    println!("{}{id}", talaria_terminal::PREFIX);
}
