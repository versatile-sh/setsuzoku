//! What a line of the shell can print. A command that nobody knows here makes the whole line uncertain.

use crate::shell::{self, Stage, Word};
use std::path::{Path, PathBuf};

/// Which kinds of output the line asks for.
#[derive(Debug, Default, PartialEq)]
pub struct Asked {
    pub search: bool,
    pub paths: bool,
    /// How many commands print commits or changes of git.
    pub history: usize,
    /// Whether one of them can begin inside a message.
    begins_inside: bool,
    pub blame: bool,
    pub long: bool,
    pub status: bool,
    /// Numbers of lines.
    pub counts: bool,
    /// Whether the end of a line can be missing.
    pub cut: bool,
    /// Whether something in the line can print a text that nobody can check.
    pub unknown: bool,
    /// Whether names without a folder can come from another one than that of the line.
    elsewhere: bool,
    /// Whether something ran in silence, so a file can have other lines now than when it was printed.
    moves: bool,
    /// Files whose lines are printed as they are, and words that `echo` prints.
    pub files: Vec<String>,
    pub said: Vec<String>,
    /// The folders where the commands of the line can have run.
    pub folders: Vec<PathBuf>,
}

/// These print nothing that has the form of another output, or nothing at all.
const HARMLESS: [&str; 13] =
    ["true", ":", "unset", "umask", "test", "[", "sleep", "mkdir", "date", "nproc", "whoami", "du", "exit"];
/// These print no file, whatever their words hold.
const OTHERS: [&str; 4] = ["cd", "git", "ls", "echo"];
/// These can print a file whose name does not stand in the line.
const OPEN: [&str; 4] = ["xargs", "find", "source", "."];
/// Commands of git whose lines no short form is made for.
const PLAIN: [&str; 7] = ["branch", "rev-parse", "remote", "describe", "merge-base", "rev-list", "tag"];
/// Flags of `grep` and `rg` that take the next word.
const TAKES: [&str; 12] =
    ["-A", "-B", "-C", "-m", "-e", "-f", "-g", "-t", "-T", "--include", "--exclude", "--exclude-dir"];
const SEARCHES: [&str; 5] = ["grep", "egrep", "fgrep", "rg", "zgrep"];

pub fn read(line: &str) -> Asked {
    let mut asked = Asked { folders: vec![PathBuf::from(".")], ..Asked::default() };
    let Some(pipes) = shell::read(line) else {
        let has = |name: &&str| line.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word == *name);
        asked.search = SEARCHES.iter().any(has);
        asked.doubt(line);
        asked.cut = has(&"cut");
        return asked;
    };
    for pipe in &pipes {
        asked.unknown |= asked.pipe(pipe).is_none();
    }
    if asked.unknown || asked.moves && !asked.files.is_empty() {
        asked.doubt(line);
    }
    asked
}

impl Asked {
    /// Any program can print any file that the line names. Where it can reach one without a name, nothing is a hit.
    fn doubt(&mut self, line: &str) {
        self.unknown = true;
        let ends = |c: char| c.is_whitespace() || "'\"`;&|()<>{}=,:".contains(c);
        self.files.extend(line.split(ends).filter(|word| !word.is_empty()).map(String::from));
        let is_open = |part: &str| {
            let part = part.trim_start().trim_start_matches("do ").trim_start_matches("then ").trim_start();
            let name = part.split_whitespace().find(|word| !word.contains('=')).unwrap_or("");
            let is_harmless = SEARCHES.contains(&name) || HARMLESS.contains(&name) || OTHERS.contains(&name);
            !is_harmless && (part.contains(['*', '?', '$', '[']) || OPEN.contains(&name))
        };
        self.search &= !line.split([';', '&', '|', '\n', '(', ')', '`']).any(is_open);
    }

    /// Nothing when the pipe can print what nobody can check.
    fn pipe(&mut self, pipe: &[Stage]) -> Option<()> {
        let is_silent = pipe.last()?.is_silent;
        let (searched, files) = (std::mem::take(&mut self.search), self.files.len());
        let history = self.history;
        let known = self.first(&pipe[0], is_silent);
        let keeps_start = |stage: &Stage| ["head", "cat", "wc"].contains(&stage.words.first().map_or("", |w| &w.text));
        self.begins_inside |= self.history > history && !pipe[1..].iter().all(keeps_start);
        let has_hits = self.search && self.files.len() == files;
        self.search |= searched;
        for stage in &pipe[1..] {
            self.later(stage, has_hits)?;
        }
        known
    }

    fn first(&mut self, stage: &Stage, is_silent: bool) -> Option<()> {
        let from = stage.words.iter().take_while(|word| is_assignment(word)).count();
        let (name, rest) = stage.words[from..].split_first().map_or((None, &[][..]), |(name, rest)| (Some(name), rest));
        let Some(name) = name else { return Some(()) };
        if !name.is_plain || stage.takes_file {
            return None;
        }
        let flags: Vec<&str> = rest.iter().map(|w| w.text.as_str()).filter(|w| w.starts_with('-')).collect();
        let others: Vec<&Word> = rest.iter().filter(|word| !word.text.starts_with('-')).collect();
        match name.text.as_str() {
            "cd" => {
                rest.iter().all(|word| word.is_plain).then_some(())?;
                let more: Vec<PathBuf> =
                    self.folders.iter().map(|f| f.join(others.first().map_or("", |w| &w.text))).collect();
                self.folders.extend(more);
            }
            "echo" | "printf" => {
                rest.iter().all(|word| word.is_plain && !word.text.contains('%')).then_some(())?;
                let said = rest.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
                self.said.extend(said.replace("\\n", "\n").lines().map(|line| line.trim().to_string()));
            }
            "pwd" => {
                let here = std::env::current_dir().ok()?;
                self.said.extend(self.folders.iter().map(|folder| here.join(folder)).filter_map(|path| shown(&path)));
            }
            "wc" => self.counts = true,
            "set" | "export" => (!rest.is_empty()).then_some(())?,
            name if HARMLESS.contains(&name) => {}
            "git" => return self.git(rest),
            name if SEARCHES.contains(&name) => return self.search(name, rest),
            "ls" => {
                self.long |= flags.iter().any(|flag| !flag.starts_with("--") && flag.contains('l'));
                self.paths = true;
                self.elsewhere |= !others.is_empty();
            }
            "find" => {
                let runs = ["-exec", "-execdir", "-ok", "-okdir", "-printf", "-fprintf", "-ls", "-delete", "-print0"];
                (!flags.iter().any(|flag| runs.contains(flag))).then_some(())?;
                self.paths = true;
            }
            "cat" | "head" | "tail" | "sort" | "uniq" => {
                let numbers = |word: &&&Word| word.text.bytes().all(|b| b.is_ascii_digit());
                (!flags.iter().any(|flag| flag.starts_with("-c"))).then_some(())?;
                self.prints(others.iter().filter(|word| !numbers(word)).copied())?;
            }
            "sed" if flags == ["-n"] && others.first().is_some_and(|script| only_picks(&script.text)) => {
                self.prints(others[1..].iter().copied())?;
            }
            _ if matches!(flags[..], ["--version" | "-v" | "-V"]) && others.is_empty() => {}
            _ if rest.len() == 1 && rest[0].text == "version" => {}
            _ => {
                self.moves |= is_silent;
                return is_silent.then_some(());
            }
        }
        Some(())
    }

    /// A program that reads what the one before it printed, and that only leaves lines out or puts them in order.
    fn later(&mut self, stage: &Stage, has_hits: bool) -> Option<()> {
        let (name, rest) = stage.words.split_first()?;
        let words: Vec<&str> = rest.iter().map(|word| word.text.as_str()).collect();
        let is_file = |word: &&str| !word.starts_with('-') && !word.bytes().all(|b| b.is_ascii_digit());
        match name.text.as_str() {
            "head" | "tail" | "sort" | "cat" | "uniq" => {
                (!words.iter().any(is_file) && !words.contains(&"-c") && !words.contains(&"-n") || is_first(&words))
                    .then_some(())
            }
            "wc" => Some(()),
            "xargs" => {
                let words = words.strip_prefix(&["-0"]).or(words.strip_prefix(&["-d", "\\n"])).unwrap_or(&words);
                self.counts = true;
                (words == ["wc", "-l"]).then_some(())
            }
            "sed" => matches!(words[..], ["-n", script] if only_picks(script)).then_some(()),
            "cut" => {
                has_hits.then_some(())?;
                self.cut = true;
                words.iter().all(|word| word.starts_with("-c1-") || word.starts_with("-c-")).then_some(())
            }
            name if SEARCHES.contains(&name) => {
                let (flags, others) = taken(rest);
                (others.len() <= 1 && !flags.contains(['o', 'c', 'n', 'H', 'b', 'z'])).then_some(())
            }
            _ => None,
        }
    }

    fn git(&mut self, words: &[Word]) -> Option<()> {
        let mut at = 0;
        loop {
            match words.get(at)?.text.as_str() {
                "--no-pager" => at += 1,
                "-c" => at += 2,
                "-C" => {
                    let folder = words.get(at + 1).filter(|word| word.is_plain)?;
                    let more: Vec<PathBuf> = self.folders.iter().map(|have| have.join(&folder.text)).collect();
                    self.folders.extend(more);
                    at += 2;
                }
                _ => break,
            }
        }
        let rest = &words[at + 1..];
        let has = |start: &str| rest.iter().any(|word| word.text.starts_with(start));
        match words[at].text.as_str() {
            "ls-files" => {
                (!has("-s") && !has("--stage") && !has("-t") && !has("--format") && !has("-z")).then_some(())?;
                self.paths = true;
            }
            "grep" => return self.search("git grep", rest),
            "diff" | "log" | "show" => {
                let is_blob = |word: &Word| !word.text.starts_with('-') && word.text.contains(':');
                let is_log = words[at].text != "diff";
                let writes =
                    |word: &Word| ["%b", "%B", "%N", "%w", "=%s", "n%s"].iter().any(|sign| word.text.contains(sign));
                let names = |word: &Word| words[at].text == "show" && !is_commit(&word.text);
                let is_text = |word: &Word| is_blob(word) || !word.is_plain || writes(word) || names(word);
                (!is_log || !rest.iter().any(is_text)).then_some(())?;
                (!has("--output") && !has("-z") && !has("--word-diff") && !has("--ext-diff")).then_some(())?;
                self.history += 1;
                self.paths |= has("--name-only");
            }
            "blame" => self.blame = true,
            "status" => self.status = has("-s") || has("--short") || has("--porcelain"),
            "stash" if rest.first().is_some_and(|word| word.text == "list") => {}
            name if PLAIN.contains(&name) => {}
            _ => return None,
        }
        Some(())
    }

    fn search(&mut self, name: &str, words: &[Word]) -> Option<()> {
        let (flags, others) = taken(words);
        let has = |long: &str| words.iter().any(|word| word.text == long);
        self.search = true;
        let lists = ["--files", "--files-with-matches", "--files-without-match", "--name-only"];
        if flags.contains(['l', 'L']) || lists.iter().any(|flag| has(flag)) {
            self.paths = true;
            return Some(());
        }
        if flags.contains('c') || has("--count") {
            return Some(());
        }
        let bare = ["--only-matching", "--no-filename", "--replace"];
        let is_bare = bare.iter().any(|flag| has(flag)) || name == "rg" && has("-r");
        if flags.contains(['o', 'h', 'z']) || is_bare {
            return None;
        }
        let has_pattern = words.iter().any(|w| w.text == "-e" || w.text == "-f" || w.text.starts_with("--regexp"));
        let files = &others[usize::from(!has_pattern).min(others.len())..];
        let is_numbered = flags.contains('n') || has("--line-number");
        if name == "git grep" || is_numbered {
            return Some(());
        }
        self.prints(files.iter().copied())
    }

    /// Lines of these files are printed. Nobody can say which files a star or a variable means.
    fn prints<'a>(&mut self, files: impl Iterator<Item = &'a Word>) -> Option<()> {
        for word in files {
            if !word.is_plain {
                return None;
            }
            self.files.push(word.text.clone());
        }
        Some(())
    }

    /// Whether nothing that follows a commit can look like one more line of its message.
    pub fn is_end_clear(&self) -> bool {
        self.history == 1 || !self.begins_inside
    }

    /// Whether a line is a path that is there. A name alone counts only when all commands ran in one folder.
    pub fn is_path(&self, path: &str) -> bool {
        let one = std::fs::canonicalize(&self.folders[0]).ok();
        let is_one = || !self.elsewhere && self.folders.iter().all(|folder| std::fs::canonicalize(folder).ok() == one);
        (path.contains('/') || is_one()) && self.folders.iter().any(|f| f.join(path).symlink_metadata().is_ok())
    }

    /// Whether every file whose lines were printed can be read, so that its lines are known.
    pub fn is_known(&self, files: &mut crate::files::Files) -> bool {
        let is_file =
            |name: &str| self.folders.iter().any(|f| f.join(name).metadata().is_ok_and(|about| !about.is_dir()));
        !self.unknown && self.files.iter().all(|name| !is_file(name) || files.read(name).is_some())
    }

    /// The lines that are only the text of a file, or that `echo` printed.
    pub fn is_text(&self, line: &str, files: &mut crate::files::Files) -> bool {
        self.said.iter().any(|said| said == line.trim())
            || self.files.iter().any(|name| files.read(name).is_some_and(|text| text.has(line)))
    }
}

fn is_assignment(word: &Word) -> bool {
    let name = word.text.split_once('=').map_or("", |(name, _)| name);
    !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// A path as `pwd` prints it, without the points that a folder can have here.
fn shown(path: &Path) -> Option<String> {
    Some(std::fs::canonicalize(path).ok()?.to_str()?.to_string())
}

/// Whether `git show` gets a flag, a path or an id. A name can be a tag, and a tag has a text of its own.
fn is_commit(word: &str) -> bool {
    let id = word.trim_end_matches(|c: char| matches!(c, '~' | '^') || c.is_ascii_digit());
    word.starts_with("-") || id.starts_with("HEAD") || word.len() >= 7 && word.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `head -n 5` and `tail -n +5`, where the number is a word of its own.
fn is_first(words: &[&str]) -> bool {
    matches!(words, ["-n", number] if number.trim_start_matches(['+', '-']).bytes().all(|b| b.is_ascii_digit()))
}

/// The letters of all short flags of a search, and the words that are no flags and belong to none.
fn taken(words: &[Word]) -> (String, Vec<&Word>) {
    let mut flags = String::new();
    let mut others = Vec::new();
    let mut all = words.iter();
    let mut is_over = false;
    while let Some(word) = all.next() {
        let text = word.text.as_str();
        if is_over || !text.starts_with('-') || text == "-" {
            others.push(word);
        } else if text == "--" {
            is_over = true;
        } else {
            if TAKES.contains(&text) || !text.starts_with("--") && text.ends_with(['e', 'A', 'B', 'C', 'm']) {
                all.next();
            }
            if !text.starts_with("--") {
                flags.extend(text[1..].chars().take_while(char::is_ascii_alphabetic));
            }
        }
    }
    (flags, others)
}

/// Whether a script of `sed -n` only chooses lines, such as `10,20p;30p` or `/a/,/b/p`.
fn only_picks(script: &str) -> bool {
    script.split(';').map(str::trim).filter(|one| !one.is_empty()).all(|one| {
        let Some(mut rest) = one.strip_suffix('p') else { return false };
        loop {
            rest = match rest.strip_prefix('/') {
                Some(text) => match text.split_once('/') {
                    Some((_, after)) => after,
                    None => return false,
                },
                None => rest.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '$' | '+' | ' ')),
            };
            match rest.strip_prefix(',') {
                Some(after) => rest = after,
                None => return rest.is_empty(),
            }
        }
    })
}
