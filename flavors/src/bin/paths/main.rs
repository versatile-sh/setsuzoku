//! Shorter lists of paths. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

mod folders;
#[path = "../../shared/frame.rs"]
mod frame;
#[path = "../../shared/parts.rs"]
mod parts;
#[allow(dead_code)]
#[path = "../lists/words.rs"]
mod words;

const NAME: &str = "paths";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &[folders::back]))),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("paths [--back] | paths --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    parts::write(text, folders::find(&lines, |_| true), &[folders::back])
}
