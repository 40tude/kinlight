//! Build helper, run with `cargo run -p xtask -- <task>`.
//! Planned task: `dist` = build kinlight-wasm, inline it with web/ into a single HTML file.

fn main() {
    let task = std::env::args().nth(1);
    match task.as_deref() {
        None => println!("usage: cargo run -p xtask -- <task>   (no task implemented yet)"),
        Some(other) => {
            eprintln!("unknown task: {other}");
            std::process::exit(1);
        }
    }
}
