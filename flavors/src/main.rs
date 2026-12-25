use std::io::{Read, Write};
use std::process::ExitCode;

mod json;

const MOST: usize = 20 * 1024 * 1024;
const USAGE: &str = "usage: flavors json [--back] | flavors --version";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let convert: fn(&[u8]) -> Result<String, String> = match words[..] {
        ["json"] => json::shorten,
        ["json", "--back"] => json::back,
        ["--version"] => {
            println!("flavors {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(convert) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("flavors: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(convert: fn(&[u8]) -> Result<String, String>) -> std::io::Result<()> {
    let mut input = Vec::new();
    let mut from = std::io::stdin().lock();
    from.by_ref().take(MOST as u64 + 1).read_to_end(&mut input)?;
    let mut to = std::io::stdout().lock();
    let done = if input.len() > MOST {
        Err("larger than 20 MB".to_string())
    } else {
        std::panic::set_hook(Box::new(|_| {}));
        std::panic::catch_unwind(|| convert(&input)).unwrap_or_else(|_| Err("internal error".to_string()))
    };
    match done {
        Ok(output) => to.write_all(output.as_bytes())?,
        Err(why) => {
            eprintln!("flavors: input unchanged: {why}");
            to.write_all(&input)?;
            std::io::copy(&mut from, &mut to)?;
        }
    }
    to.flush()
}
