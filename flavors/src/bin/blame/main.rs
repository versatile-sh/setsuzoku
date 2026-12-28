//! A shorter `git blame`. Each call makes the original again from its own answer before it prints it.

use std::io::{Read, Write};
use std::process::ExitCode;

mod lines;

const MOST: usize = 20 * 1024 * 1024;
const USAGE: &str = "usage: blame [--back] | blame --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let turn = match words[..] {
        [] => checked,
        ["--back"] => back,
        ["--version"] => {
            println!("blame {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(turn) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("blame: {error}");
            ExitCode::FAILURE
        }
    }
}

/// The last line break stays out of the work, so a text with or without one comes back as it was.
fn on_lines(turn: fn(&str) -> Result<String, String>, text: &str) -> Result<String, String> {
    match text.strip_suffix('\n') {
        Some(lines) => turn(lines).map(|done| done + "\n"),
        None => turn(text),
    }
}

/// Claude Code cuts the space at the very end, after the number of an empty last line. Without a line break it stays out.
fn back(short: &str) -> Result<String, String> {
    let text = on_lines(lines::back, short)?;
    Ok(text.strip_suffix(' ').filter(|_| short.ends_with(':')).map_or_else(|| text.clone(), Into::into))
}

fn checked(text: &str) -> Result<String, String> {
    let is_cut = text.ends_with(')') && text.lines().last().is_some_and(lines::is_empty);
    let short = on_lines(lines::shorten, &if is_cut { format!("{text} ") } else { text.into() })?;
    if short.len() >= text.len() {
        return Err("it would not get shorter".into());
    }
    if back(&short)? != text {
        return Err("the way back gave another text".into());
    }
    Ok(short)
}

fn run(turn: fn(&str) -> Result<String, String>) -> std::io::Result<()> {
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
            eprintln!("blame: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
