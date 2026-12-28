//! A shorter `git diff` and `git show`. Each call reads its own answer again before it prints it.

use std::io::{Read, Write};
use std::process::ExitCode;

mod git;
mod short;

const MOST: usize = 20 * 1024 * 1024;
const USAGE: &str = "usage: changes diff | changes show | changes --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let start = match words[..] {
        ["diff"] => git::FILE,
        ["show"] => git::COMMIT,
        ["--version"] => {
            println!("changes {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(start) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("changes: {error}");
            ExitCode::FAILURE
        }
    }
}

fn checked(start: &str, text: &str) -> Result<String, String> {
    if !text.starts_with(start) {
        return Err(format!("it does not begin with {start:?}"));
    }
    let parts = git::read(text)?;
    let short = short::ended(short::write(&parts));
    if short.len() >= text.len() {
        return Err("it would not get shorter".into());
    }
    if short::read(&short).as_ref() != Some(&parts) {
        return Err("a line of the text looks like a mark of the short form".into());
    }
    Ok(short)
}

fn run(start: &str) -> std::io::Result<()> {
    let mut input = Vec::new();
    let mut from = std::io::stdin().lock();
    from.by_ref().take(MOST as u64 + 1).read_to_end(&mut input)?;
    let mut to = std::io::stdout().lock();
    let done = match std::str::from_utf8(&input) {
        _ if input.len() > MOST => Err("larger than 20 MB".into()),
        Err(_) => Err("not UTF-8".into()),
        Ok(text) => {
            std::panic::set_hook(Box::new(|_| {}));
            std::panic::catch_unwind(|| checked(start, text)).unwrap_or_else(|_| Err("internal error".into()))
        }
    };
    match done {
        Ok(output) => to.write_all(output.as_bytes())?,
        Err(why) => {
            eprintln!("changes: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
