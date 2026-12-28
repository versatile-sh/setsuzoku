//! Shorter lists of files. Each call makes the original again from its own answer before it prints it.

use std::io::{Read, Write};
use std::process::ExitCode;

mod long;
mod ls;
mod paths;
mod words;

const MOST: usize = 20 * 1024 * 1024;
const USAGE: &str = "usage: lists find|ls [--back] | lists --version";

type Turn = fn(&str) -> Result<String, String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (kind, is_back) = match words[..] {
        ["--version"] => {
            println!("lists {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        [kind] => (kind, false),
        [kind, "--back"] => (kind, true),
        _ => ("", false),
    };
    let (shorten, back): (Turn, Turn) = match kind {
        "find" => (paths::shorten, paths::back),
        "ls" => (ls::shorten, ls::back),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(|text| if is_back { on_lines(back, text) } else { checked(shorten, back, text) }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lists: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The last line break stays out of the work, so a text with or without one comes back as it was.
fn on_lines(turn: Turn, text: &str) -> Result<String, String> {
    match text.strip_suffix('\n') {
        Some(lines) => turn(lines).map(|done| done + "\n"),
        None => turn(text),
    }
}

/// As many letters are allowed, because names beside each other need fewer tokens than names below each other.
fn checked(shorten: Turn, back: Turn, text: &str) -> Result<String, String> {
    let short = on_lines(shorten, text)?;
    if short.len() > text.len() || short == text {
        return Err("it would not get shorter".into());
    }
    if on_lines(back, &short)? != text {
        return Err("the way back gave another text".into());
    }
    Ok(short)
}

fn run(turn: impl Fn(&str) -> Result<String, String> + std::panic::RefUnwindSafe) -> std::io::Result<()> {
    let mut input = Vec::new();
    let mut from = std::io::stdin().lock();
    from.by_ref().take(MOST as u64 + 1).read_to_end(&mut input)?;
    let mut to = std::io::stdout().lock();
    let done = match std::str::from_utf8(&input) {
        _ if input.len() > MOST => Err("larger than 20 MB".into()),
        Err(_) => Err("not UTF-8".into()),
        Ok(text) => {
            std::panic::set_hook(Box::new(|_| {}));
            std::panic::catch_unwind(|| turn(text)).unwrap_or_else(|_| Err("internal error".into()))
        }
    };
    match done {
        Ok(output) => to.write_all(output.as_bytes())?,
        Err(why) => {
            eprintln!("lists: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
