//! Starts this build's terminal host the way a bundled Talaria does (ADR 0011 amendment) and opens a
//! terminal in it: `host_copy <Talaria.app/Contents/MacOS/Talaria> <cwd> "<command>"`. Prints the socket's
//! file name, how long the start took, and the terminal's id.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let exe = std::path::Path::new(&a[1]);
    talaria_terminal::hosts::init(exe);
    let t = std::time::Instant::now();
    // HOST_SOCKET=<file name>: a terminal in that running host instead.
    let path = match std::env::var("HOST_SOCKET") {
        Ok(n) => talaria_terminal::client::default_socket_path().with_file_name(n),
        Err(_) => talaria_terminal::hosts::ensure_current(exe).expect("a host"),
    };
    println!("socket {}", path.file_name().unwrap().to_string_lossy());
    println!("started in {:?}", t.elapsed());
    let size = talaria_terminal::wire::Size {
        cols: 100,
        rows: 30,
        cell_w: 8,
        cell_h: 17,
    };
    let id =
        talaria_terminal::client::open(&path, &a[2], "probe", Some(&a[3]), size).expect("open");
    println!("terminal {id}");
}
