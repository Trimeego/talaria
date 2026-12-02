//! Lists Rex terminals as Talaria sees them: block, folder, state, kind and program. Never the message.
//! `cargo run -p talaria-rex --example rex_list`
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let Some(rex) = talaria_rex::cli::Rex::find() else {
        eprintln!("rex not found");
        return;
    };
    match rex.list().await {
        Ok(ts) => {
            for t in &ts.list {
                let s = t.status();
                println!(
                    "{} {:?} {:?} {:?} {:?}",
                    &t.block_id[t.block_id.len() - 6..],
                    s.state,
                    s.kind,
                    s.app,
                    t.cwd.as_deref().map(|c| c.rsplit('/').next().unwrap_or(c))
                );
            }
        }
        Err(e) => eprintln!("{e}"),
    }
}
