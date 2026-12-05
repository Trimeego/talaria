//! Follows every host as a bundled Talaria of this build would (`hosts::watch_all`), printing how many
//! terminals each update holds: `hosts_watch <Talaria.app/Contents/MacOS/Talaria> <seconds>`.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    talaria_terminal::hosts::init(std::path::Path::new(&a[1]));
    let secs: u64 = a[2].parse().unwrap();
    let mut rx = talaria_terminal::hosts::watch_all();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let t0 = std::time::Instant::now();
    while std::time::Instant::now() < end {
        match rx.try_recv() {
            Ok(list) => println!(
                "{:>5.1}s  {} terminals",
                t0.elapsed().as_secs_f32(),
                list.len()
            ),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
        }
    }
}
