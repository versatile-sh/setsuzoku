//! A shorter `git status --short`. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

#[path = "../paths/folders.rs"]
mod folders;
#[path = "../../shared/frame.rs"]
mod frame;
mod marks;
#[path = "../../shared/parts.rs"]
mod parts;
#[allow(dead_code)]
#[path = "../lists/words.rs"]
mod words;

const NAME: &str = "status";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &[marks::back]))),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("status [--back] | status --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    parts::write(text, marks::find(&lines, |_| true), &[marks::back])
}
