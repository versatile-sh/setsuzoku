//! A shorter `wc -l` for more than one file. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

#[path = "../../shared/frame.rs"]
mod frame;
#[path = "../../shared/parts.rs"]
mod parts;
mod sums;

const NAME: &str = "counts";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &[sums::back]))),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("counts [--back] | counts --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.split('\n').collect();
    parts::write(text, sums::find(&lines, |_| true), &[sums::back])
}
