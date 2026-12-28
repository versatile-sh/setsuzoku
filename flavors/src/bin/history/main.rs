//! A shorter `git log`. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

mod commits;
#[path = "../../shared/frame.rs"]
mod frame;
mod heads;
#[path = "../../shared/parts.rs"]
mod parts;

const NAME: &str = "history";
const BACKS: [parts::Back; 2] = [commits::back, heads::back];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &BACKS))),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("history [--back] | history --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut found = commits::find(&lines);
    found.extend(heads::find(&lines));
    found.sort_by_key(|part| part.lines.start);
    parts::write(text, found, &BACKS)
}
