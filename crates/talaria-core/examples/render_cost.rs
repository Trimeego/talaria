//! What re-reading a transcript costs per frame: markdown parse and code highlighting for N replies.
//! `cargo run --release -p talaria-core --example render_cost -- [replies]`
fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(150);
    let code: String = (0..40)
        .map(|i| {
            format!(
                "    let value_{i} = compute(&input, {i}).map(|x| x * 2).unwrap_or_default();\n"
            )
        })
        .collect();
    let reply = format!(
        "Here is the change, with **bold** words, `inline code` and a [link](https://example.com).\n\n\
         - first point about the change\n- second point\n  - nested detail\n\n\
         ```rust\nfn main() {{\n{code}}}\n```\n\nAnd a closing paragraph that wraps over a few lines of text to read.\n"
    );
    let replies: Vec<String> = (0..n).map(|i| format!("{i}. {reply}")).collect();
    let t = std::time::Instant::now();
    let mut blocks = 0;
    for r in &replies {
        blocks += talaria_core::markdown::parse(r).len();
    }
    let parse = t.elapsed();
    let t = std::time::Instant::now();
    for _ in 0..n {
        let _ = talaria_core::highlight::highlight("rust", &format!("fn main() {{\n{code}}}\n"));
    }
    let hl = t.elapsed();
    let block = format!("fn main() {{\n{code}}}\n");
    let _ = talaria_core::highlight::highlight_cached("rust", &block);
    let t = std::time::Instant::now();
    for _ in 0..n {
        let _ = talaria_core::highlight::highlight_cached("rust", &block);
    }
    let cached = t.elapsed();
    println!(
        "{n} replies ({blocks} blocks): parse {parse:?}, highlight {hl:?}, highlight remembered {cached:?} per frame"
    );
}
