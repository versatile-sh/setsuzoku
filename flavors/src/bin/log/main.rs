//! A shorter log. Each call makes the original again from its own answer before it prints it.

use std::process::ExitCode;

#[path = "../../shared/frame.rs"]
mod frame;
mod starts;
mod times;

const NAME: &str = "log";
const MOST: usize = 2 * 1024 * 1024;
const ABOUT: &str = "(Shorter log. No time: the time of the line above. .123 or 12:34:56: only this part of it is new. =: a full line. |: a line that had no time. ~1: the text after \"~1 = \".)";
const END: &str = "--";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        [] => frame::run(NAME, shorten),
        ["--milliseconds"] => frame::run(NAME, |text| shorten(&times::cut(text))),
        ["--back"] => frame::run(NAME, back),
        ["--version"] => frame::version(NAME),
        _ => frame::usage("log [--milliseconds | --back] | log --version"),
    }
}

fn shorten(text: &str) -> Result<String, String> {
    if text.len() > MOST {
        return Err("larger than 2 MB".into());
    }
    let lines = times::write(text).ok_or("too few of its lines have a time")?;
    let (names, lines) = starts::write(lines);
    let mut out = vec![ABOUT.to_string()];
    out.extend(names);
    out.push(END.into());
    out.extend(lines);
    let short = out.join("\n");
    if short.len() >= text.len() {
        return Err("it would not get shorter".into());
    }
    if back(&short)? != text {
        return Err("the check found a difference".into());
    }
    Ok(short)
}

fn back(short: &str) -> Result<String, String> {
    let mut lines = short.split('\n');
    if lines.next() != Some(ABOUT) {
        return Err("this is no shorter log".into());
    }
    let names: Vec<&str> = lines.by_ref().take_while(|line| *line != END).collect();
    let whole = starts::read(&names, lines).ok_or("a name in it is not explained")?;
    times::read(&whole).ok_or_else(|| "a line in it has no time to go on from".into())
}
