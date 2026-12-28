//! A shorter `grep`, `git grep` and `rg`. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

#[path = "../../shared/files.rs"]
mod files;
#[path = "../../shared/frame.rs"]
mod frame;
mod hits;
#[path = "../../shared/parts.rs"]
mod parts;

const NAME: &str = "search";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &[hits::back]))),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("search [--back] | search --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut files = files::Files::new(vec![".".into()]);
    let found = hits::find(&lines, &mut files, hits::Trust { bare: true, cut: false }, &vec![false; lines.len()]);
    parts::write(text, found, &[hits::back])
}
