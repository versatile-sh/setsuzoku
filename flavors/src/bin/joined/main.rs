//! The short forms in what a whole line of commands printed. A run of lines changes only when it is known for sure.

use std::process::ExitCode;

mod asked;
#[allow(dead_code)]
#[path = "../blame/lines.rs"]
mod blamed;
#[path = "../history/commits.rs"]
mod commits;
#[path = "../../shared/files.rs"]
mod files;
#[path = "../paths/folders.rs"]
mod folders;
#[path = "../../shared/frame.rs"]
mod frame;
#[path = "../history/heads.rs"]
mod heads;
#[path = "../search/hits.rs"]
mod hits;
#[path = "../lists/long.rs"]
mod long;
#[path = "../status/marks.rs"]
mod marks;
#[path = "../../shared/parts.rs"]
mod parts;
mod runs;
mod shell;
#[path = "../counts/sums.rs"]
mod sums;
#[allow(dead_code)]
#[path = "../lists/words.rs"]
mod words;

const NAME: &str = "joined";
const BACKS: [parts::Back; 8] =
    [runs::long_back, runs::blame_back, hits::back, commits::back, heads::back, folders::back, marks::back, sums::back];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["--back"] => frame::run(NAME, |short| Ok(parts::read(short, &BACKS))),
        ["--version"] => frame::version(NAME),
        ["--line", line] => frame::run(NAME, |text| shorten(line, text)),
        _ => frame::usage("joined --line LINE | joined --back | joined --version"),
    }
}

/// A number in a column, as `wc` prints it. Right below a commit it would look like a line of its message.
fn is_column(line: &str) -> bool {
    let rest = line.trim_start_matches(' ');
    let number = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    line.starts_with("    ") && number.len() < rest.len() && number.starts_with(' ')
}

fn shorten(line: &str, text: &str) -> Result<String, String> {
    let asked = asked::read(line);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut files = files::Files::new(asked.folders.clone());
    let is_text: Vec<bool> = lines.iter().map(|line| asked.is_text(line, &mut files)).collect();
    let mut found = Vec::new();
    let mut taken = is_text.clone();
    let mut add = |more: Vec<parts::Part>, taken: &mut Vec<bool>| {
        for part in more {
            if !taken[part.lines.clone()].contains(&true) {
                taken[part.lines.clone()].fill(true);
                found.push(part);
            }
        }
    };
    let is_known = asked.is_known(&mut files);
    if is_known {
        if asked.long {
            add(runs::long(&lines, &taken), &mut taken);
        }
        if asked.blame {
            add(runs::blame(&lines, &taken), &mut taken);
        }
        if asked.history > 0 {
            if asked.is_end_clear() {
                let is_clear = |part: &parts::Part| !lines[part.lines.clone()].iter().any(|line| is_column(line));
                add(commits::find(&lines).into_iter().filter(is_clear).collect(), &mut taken);
            }
            add(heads::find(&lines), &mut taken);
        }
    }
    if asked.search {
        let trust = hits::Trust { bare: is_known, cut: asked.cut };
        add(hits::find(&lines, &mut files, trust, &taken), &mut taken);
    }
    if asked.paths && is_known {
        add(folders::find(&lines, |path| asked.is_path(path)), &mut taken);
    }
    if asked.status && is_known {
        add(marks::find(&lines, |path| asked.is_path(path)), &mut taken);
    }
    if asked.counts && is_known {
        add(sums::find(&lines, |path| asked.is_path(path)), &mut taken);
    }
    found.sort_by_key(|part| part.lines.start);
    parts::write(text, found, &BACKS)
}
