//! What the programs for text in parts share: they read the standard input, and in doubt they print it unchanged.

use std::io::{Read, Write};
use std::panic::RefUnwindSafe;
use std::process::ExitCode;

const MOST: usize = 20 * 1024 * 1024;

/// Turns the standard input into the standard output. What `turn` refuses comes out as it was, with the reason.
pub fn run(name: &str, turn: impl Fn(&str) -> Result<String, String> + RefUnwindSafe) -> ExitCode {
    match pass(name, turn) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{name}: {error}");
            ExitCode::FAILURE
        }
    }
}

pub fn version(name: &str) -> ExitCode {
    println!("{name} {}", env!("CARGO_PKG_VERSION"));
    ExitCode::SUCCESS
}

pub fn usage(text: &str) -> ExitCode {
    eprintln!("usage: {text}");
    ExitCode::from(2)
}

/// The last line break stays out of the work, so a text with or without one comes back as it was.
pub fn on_lines(text: &str, turn: impl Fn(&str) -> Result<String, String>) -> Result<String, String> {
    match text.strip_suffix('\n') {
        Some(lines) => turn(lines).map(|done| done + "\n"),
        None => turn(text),
    }
}

fn pass(name: &str, turn: impl Fn(&str) -> Result<String, String> + RefUnwindSafe) -> std::io::Result<()> {
    let mut input = Vec::new();
    let mut from = std::io::stdin().lock();
    from.by_ref().take(MOST as u64 + 1).read_to_end(&mut input)?;
    let mut to = std::io::stdout().lock();
    let done = match std::str::from_utf8(&input) {
        _ if input.len() > MOST => Err("larger than 20 MB".into()),
        Err(_) => Err("not UTF-8".into()),
        Ok(text) => {
            std::panic::set_hook(Box::new(|_| {}));
            std::panic::catch_unwind(|| on_lines(text, &turn)).unwrap_or_else(|_| Err("internal error".into()))
        }
    };
    match done {
        Ok(output) => to.write_all(output.as_bytes())?,
        Err(why) => {
            eprintln!("{name}: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
