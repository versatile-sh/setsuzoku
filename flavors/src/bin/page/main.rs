//! A web page as short text that keeps what a reader needs. Each call looks for every text and address in its own answer.

use std::io::{Read, Write};
use std::process::ExitCode;

mod check;
mod entity;
mod read;
mod write;

const MOST: usize = 20 * 1024 * 1024;
const USAGE: &str = "usage: page | page --version";

fn main() -> ExitCode {
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => {}
        [word] if word == "--version" => {
            println!("page {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("page: {error}");
            ExitCode::FAILURE
        }
    }
}

fn shorten(text: &str) -> Result<String, String> {
    if text.contains('\0') {
        return Err("it holds a zero byte".into());
    }
    let tokens = read::tokens(text)?;
    if !tokens.iter().any(|token| matches!(token, read::Token::Start(_))) {
        return Err("it holds no tag".into());
    }
    let page = read::tree(&tokens)?;
    let short = write::page(&page)?;
    if short.len() >= text.len() {
        return Err("it would not get shorter".into());
    }
    check::holds(&tokens, &short)?;
    Ok(short)
}

fn run() -> std::io::Result<()> {
    let mut input = Vec::new();
    let mut from = std::io::stdin().lock();
    from.by_ref().take(MOST as u64 + 1).read_to_end(&mut input)?;
    let mut to = std::io::stdout().lock();
    let done = match std::str::from_utf8(&input) {
        _ if input.len() > MOST => Err("larger than 20 MB".into()),
        Err(_) => Err("not UTF-8".into()),
        Ok(text) => {
            std::panic::set_hook(Box::new(|_| {}));
            std::panic::catch_unwind(|| shorten(text)).unwrap_or_else(|_| Err("internal error".into()))
        }
    };
    match done {
        Ok(output) => to.write_all(output.as_bytes())?,
        Err(why) => {
            eprintln!("page: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
