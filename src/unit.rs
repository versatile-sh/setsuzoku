//! A tool as data: where it comes from, its licence, and one entry for each function that can be switched.

use crate::category::Category;
use crate::plan::{Function, Kind, Same, Way, WideTables};
use crate::table::START;
use crate::text::{Doing, Result, hash, is_field, is_hash};
use crate::{run, text};
use serde::Deserialize;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::process::Command;

const MOST_FILES: usize = 16;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unit {
    pub unit: String,
    pub version: String,
    pub licence: String,
    pub home: String,
    /// The processor that the download was made for, as `uname -m` prints it. Empty when any will do.
    #[serde(default)]
    pub processor: String,
    /// The size of everything that is downloaded. Nothing when nobody wrote it down.
    #[serde(default)]
    pub bytes: Option<u64>,
    /// Left out when the unit only calls programs of the computer.
    #[serde(default = "nowhere")]
    pub source: Source,
    /// The files that a call uses. Each is checked by its hash when the unit is added.
    #[serde(default)]
    pub files: Vec<String>,
    /// More downloads, for a tool that comes in parts. `unpack` puts them into their places.
    #[serde(default, rename = "part")]
    pub parts: Vec<Part>,
    /// Runs once in the folder of the unit, after all parts passed the check of their hash.
    #[serde(default)]
    pub unpack: Vec<String>,
    #[serde(default)]
    pub needs: Vec<Need>,
    /// How the tool makes and reads a map of a project.
    #[serde(default)]
    pub map: Option<Map>,
    #[serde(rename = "function")]
    pub functions: Vec<Entry>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub kind: String,
    pub url: String,
    /// The SHA-256 of the download, or the commit of a repository.
    pub hash: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub url: String,
    pub hash: String,
}

/// A tool that makes a map of a project and answers questions about it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    /// The folder that the tool itself makes in a project. Where it exists, the person uses the tool alone.
    pub own_folder: String,
    /// A file of the map that proves that it was made.
    pub proof: String,
    /// What the agent hears at the start of a session. `{questions}` stands for what the functions say that are on.
    pub words: String,
    /// The ends of the names of files with code that the map was tested with. Without one, the agent hears nothing.
    pub endings: Vec<String>,
    /// The name of the tool in the shell of the agent, and the words after it that ask the map.
    pub command: String,
    pub asks: Vec<String>,
    /// How the tool starts. `{project}`, `{here}`, `{map}` and `{seconds}` are filled at each start.
    pub run: Vec<String>,
    pub make: Vec<Vec<String>>,
    pub make_seconds: u64,
    pub ask_seconds: u64,
}

/// A program of the computer that the tool cannot run without.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub program: String,
    pub starts: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub name: String,
    /// What people read in place of the id, such as: rtk for `find`.
    #[serde(default)]
    pub title: String,
    pub what: String,
    /// What the person is doing when the function counts.
    pub category: Category,
    pub way: String,
    #[serde(default)]
    pub command: Vec<String>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub endings: Vec<String>,
    /// For a map: when to ask it, and with which command. The words of the map hold it.
    #[serde(default)]
    pub says: String,
    #[serde(default)]
    pub output: Option<Output>,
    #[serde(default)]
    pub only_reads: bool,
    #[serde(default)]
    pub exits: Vec<u8>,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub call: Vec<String>,
    /// Makes the original again. It gets the short text on its standard input, and nothing else.
    #[serde(default)]
    pub back: Vec<String>,
    /// How the original and the text that came back are compared: `bytes`, which is the normal state, or `json`.
    #[serde(default)]
    pub same: Option<String>,
    /// A file of the unit with the words for the start of a session, in place of a call.
    #[serde(default)]
    pub text: String,
    /// The built-in tools of Claude Code that a start leaves out.
    #[serde(default)]
    pub without: Vec<String>,
    /// When it is not empty, a start has only these built-in tools.
    #[serde(default)]
    pub keeps: Vec<String>,
    /// Built-in skills that a start lists by name only. Each can still be called.
    #[serde(default)]
    pub skills_by_name: Vec<String>,
    /// What a person gives up. With it a way asks first, also after a win. `{KIND}` stands for the count of a kind of loss.
    #[serde(default)]
    pub loss: String,
    #[serde(default = "ten_seconds")]
    pub wait_ms: u64,
    #[serde(default)]
    pub measured: Option<Measured>,
    /// The test in which Claude answered questions about this short form and about the plain output.
    #[serde(default)]
    pub read: Option<ReadBy>,
    /// Why it stays off although its test was won, such as a way of calling it that nobody tested yet.
    #[serde(default)]
    pub waits: String,
    /// Its answer to a pasted web page keeps what the form fields hold. A page with fields goes to such a way only.
    #[serde(default)]
    pub form_fields: bool,
    /// Its program writes the addresses of a pasted web page anew. They are put back as the page wrote them.
    #[serde(default)]
    pub rewrites_addresses: bool,
    /// Pasted JSON that would become a table of more columns goes to another way, where that one is on.
    #[serde(default)]
    pub wide_tables: Option<WideTables>,
}

/// Claude Code hands on at most so many letters of what a hook says.
const LONGEST_TEXT: usize = 10_000;

/// Where the programs and the source files of this version stand. A unit file of ours says the short form, so a new
/// version changes no unit file.
const OURS: [(&str, &str); 2] = [
    ("{release}/", concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/download/v", env!("CARGO_PKG_VERSION"), "/")),
    ("{source}/", concat!(env!("CARGO_PKG_REPOSITORY"), "/raw/v", env!("CARGO_PKG_VERSION"), "/")),
];

fn nowhere() -> Source {
    Source { kind: "none".into(), url: String::new(), hash: "-".into() }
}

fn ten_seconds() -> u64 {
    10_000
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    pub kind: String,
    pub least: u64,
    pub most: u64,
}

/// A test of reading. It says nothing about the price of a job, so it never switches a way on.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadBy {
    pub test: String,
    /// What the wrong answers were, in words for a person.
    #[serde(default)]
    pub weakness: String,
}

/// Where the benchmark measured this call.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    pub test: String,
    pub side: String,
    /// The words that name a way without a tool in the benchmark.
    #[serde(default)]
    pub plain: String,
    /// The kind of question inside the test, when only one kind was made for this function.
    #[serde(default)]
    pub kind: String,
    /// What that test found against the call, in words for a person. It is told where the call is on.
    #[serde(default)]
    pub weakness: String,
}

fn is_name(text: &str) -> bool {
    let known = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
    !text.is_empty() && text.bytes().all(known) && !text.starts_with('.')
}

impl Unit {
    /// Reads a manifest and refuses what could not be used safely.
    pub fn read(path: &Path) -> Result<Unit> {
        let bytes = std::fs::read_to_string(path).doing(format!("cannot read {}", path.display()))?;
        let mut unit: Unit = toml::from_str(&bytes).doing(path.display())?;
        for (short, long) in OURS {
            if let Some(file) = unit.source.url.strip_prefix(short) {
                unit.source.url = format!("{long}{file}");
            }
        }
        unit.check().doing(path.display())?;
        Ok(unit)
    }

    fn check(&self) -> Result<()> {
        if !is_name(&self.unit) || self.unit.contains('.') || !is_name(&self.version) {
            return Err("a unit needs a plain name without a dot, and a plain version".into());
        }
        if !["", "x86_64", "aarch64"].contains(&self.processor.as_str()) {
            return Err("a processor is x86_64 or aarch64".into());
        }
        if self.source.kind == "none" {
            let words = |entry: &Entry| entry.call.iter().chain(entry.env.values()).any(|w| w.contains("{unit}"));
            if self.source.hash != "-"
                || !self.files.is_empty()
                || self.needs.is_empty() && self.functions.iter().any(|entry| entry.way != "start")
                || self.functions.iter().any(words)
            {
                return Err("a unit without a download names the programs that it needs, and no file of its own".into());
            }
            return self.check_functions();
        }
        let pinned = match self.source.kind.as_str() {
            "archive" | "file" => is_hash(&self.source.hash),
            "parts" => is_hash(&self.source.hash) && !self.unpack.is_empty(),
            "git" => self.source.hash.len() == 40 && self.source.hash.bytes().all(|b| b.is_ascii_hexdigit()),
            _ => false,
        };
        if !pinned || !self.source.url.starts_with("https://") {
            return Err(
                "a source is an https archive or file with its SHA-256, or a git repository with its commit".into()
            );
        }
        let part = |p: &Part| is_hash(&p.hash) && p.url.starts_with("https://") && is_name(last(&p.url));
        if !self.parts.iter().all(part)
            || self.source.kind != "parts" && !(self.parts.is_empty() && self.unpack.is_empty())
        {
            return Err("a part is an https file with its SHA-256, and only a source of parts has some".into());
        }
        if self.files.is_empty() || self.files.len() > MOST_FILES {
            return Err(format!("a unit names 1 to {MOST_FILES} files that its calls use"));
        }
        for file in &self.files {
            if !is_field(file) || Path::new(file).components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
                return Err(format!("{file}: a file is a path inside the unit"));
            }
        }
        self.check_functions()
    }

    fn check_functions(&self) -> Result<()> {
        if let Some(map) = &self.map {
            map.check()?;
        }
        for entry in &self.functions {
            entry.check().doing(&entry.name)?;
            if !entry.text.is_empty() && !self.files.contains(&entry.text) {
                return Err(format!("{}: the text is one of the files of the unit", entry.name));
            }
            if entry.way()? == Way::Question && self.map.is_none() {
                return Err(format!("{}: a function for questions needs a map", entry.name));
            }
            if !is_name(&entry.name) || self.functions.iter().filter(|e| e.name == entry.name).count() > 1 {
                return Err(format!("{}: a function needs a plain name of its own", entry.name));
            }
        }
        Ok(())
    }

    /// The name under which a function is switched, such as `rtk.git-log`.
    pub fn id(&self, entry: &Entry) -> String {
        format!("{}.{}", self.unit, entry.name)
    }

    /// Whether it is a way of our own: it calls only programs of the computer, or its download is from our repository.
    pub fn is_ours(&self) -> bool {
        let repository = concat!(env!("CARGO_PKG_REPOSITORY"), "/");
        self.source.kind == "none" || self.source.url.starts_with(repository)
    }

    /// The call of a function as a person would type it, with the words of a way without a tool taken from the benchmark.
    pub fn shown(&self, entry: &Entry) -> String {
        if let Some(plain) = entry.measured.as_ref().map(|m| &m.plain).filter(|p| !p.is_empty()) {
            return plain.clone();
        }
        let command = entry.command.join(" ");
        let words = entry.call.iter().map(|word| match word.as_str() {
            "{command}" => command.clone(),
            "{rest}" => String::new(),
            "{file}" => "FILE".into(),
            "{line}" => "LINE".into(),
            other => other.rsplit('/').next().unwrap_or(other).into(),
        });
        words.filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
    }

    /// Whether the download was made for the processor of this computer.
    pub fn fits(&self) -> Result<()> {
        match self.processor.as_str() {
            "" | std::env::consts::ARCH => Ok(()),
            other => Err(self.refusal(other)),
        }
    }

    fn refusal(&self, other: &str) -> String {
        format!(
            "{} {} is a program for {other} processors, and this computer has {}. It is not tested for yours, so \
             nothing was installed",
            self.unit,
            self.version,
            std::env::consts::ARCH
        )
    }

    /// Where the downloads come from, for people: each project of GitHub or each server once.
    pub fn origins(&self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for url in [&self.source.url].into_iter().chain(self.parts.iter().map(|part| &part.url)) {
            let words: Vec<&str> = url.trim_start_matches("https://").split('/').collect();
            let origin = if words[0] == "github.com" { words[..words.len().min(3)].join("/") } else { words[0].into() };
            if !origin.is_empty() && !all.contains(&origin) {
                all.push(origin);
            }
        }
        all
    }

    /// The Docker image that unpacks the download and runs the tool, without its hash.
    pub fn image(&self) -> Option<&str> {
        self.unpack.iter().find_map(|word| word.split_once("@sha256:")).map(|(image, _)| image)
    }

    pub fn folder(&self) -> String {
        format!("{}@{}", self.unit, self.version)
    }

    /// Fetches the tool, or takes a copy of the download, and puts it into `into` when its hash is right.
    pub fn fetch(&self, from: Option<&Path>, into: &Path) -> Result<()> {
        std::fs::create_dir_all(into).doing("cannot create the folder of the unit")?;
        if self.source.kind == "none" {
            return Ok(());
        }
        if self.source.kind == "git" {
            let url = from.map_or_else(|| self.source.url.clone().into(), |p| p.as_os_str().to_owned());
            let git = |args: &[&std::ffi::OsStr]| {
                quiet(
                    Command::new("git")
                        .arg("-C")
                        .arg(into)
                        .args(["-c", "core.hooksPath=/dev/null", "-c", "protocol.file.allow=always"])
                        .args(args),
                )
            };
            git(&["init".as_ref(), "-q".as_ref()])?;
            git(&[
                "fetch".as_ref(),
                "-q".as_ref(),
                "--depth".as_ref(),
                "1".as_ref(),
                "--".as_ref(),
                &url,
                self.source.hash.as_ref(),
            ])?;
            git(&[
                "-c".as_ref(),
                "core.autocrlf=false".as_ref(),
                "checkout".as_ref(),
                "-q".as_ref(),
                "FETCH_HEAD".as_ref(),
            ])?;
            let have = quiet(Command::new("git").arg("-C").arg(into).args(["rev-parse", "HEAD"]))?;
            if have.trim() != self.source.hash {
                return Err(format!("the repository gave another commit: {}", have.trim()));
            }
            return std::fs::remove_dir_all(into.join(".git")).doing("cannot tidy the folder of the unit");
        }
        if self.source.kind == "parts" {
            return self.fetch_parts(from, into);
        }
        let download = into.join(".download");
        match from {
            Some(path) => drop(std::fs::copy(path, &download).doing(format!("cannot copy {}", path.display()))?),
            None => load(&self.source.url, &download)?,
        }
        is_right(&download, &self.source.hash)?;
        if self.source.kind == "archive" {
            quiet(Command::new("tar").args(["-x", "--no-same-owner", "-f"]).arg(&download).arg("-C").arg(into))?;
            std::fs::remove_file(&download).doing("cannot tidy the folder of the unit")
        } else {
            let place = into.join(&self.files[0]);
            std::fs::create_dir_all(place.parent().unwrap_or(into)).doing("cannot create the folder of the unit")?;
            std::fs::rename(&download, &place).doing("cannot place the download")?;
            quiet(Command::new("chmod").arg("755").arg(&place)).map(drop)
        }
    }

    /// Fetches every part, or takes it from the folder `from`, and lets the unit put them into their places.
    fn fetch_parts(&self, from: Option<&Path>, into: &Path) -> Result<()> {
        let parts = into.join("parts");
        std::fs::create_dir_all(&parts).doing("cannot create the folder of the unit")?;
        let main = (self.source.url.as_str(), self.source.hash.as_str());
        for (url, hash) in [main].into_iter().chain(self.parts.iter().map(|p| (p.url.as_str(), p.hash.as_str()))) {
            let place = parts.join(last(url));
            match from {
                Some(folder) => {
                    std::fs::copy(folder.join(last(url)), &place).doing(format!("cannot copy {}", last(url)))?;
                }
                None => load(url, &place)?,
            }
            is_right(&place, hash).doing(last(url))?;
        }
        let needed = self.needed()?;
        let words = self.unpack.iter().map(|w| self.filled(w, into, &needed)).collect::<Result<Vec<_>>>()?;
        quiet(Command::new(&words[0]).args(&words[1..]).current_dir(into))?;
        std::fs::remove_dir_all(&parts).doing("cannot tidy the folder of the unit")
    }

    /// The hash of each file that a call uses, one line each. A name that ends with `/` stands for a whole folder.
    pub fn lock(&self, folder: &Path) -> Result<String> {
        let mut lines = String::new();
        for file in &self.files {
            let have = if file.ends_with('/') {
                let mut all = Vec::new();
                hash_all(&folder.join(file), &folder.join(file), &mut all).doing(format!("the unit lacks {file}"))?;
                all.sort();
                hash(all.concat().as_bytes())
            } else {
                hash(&std::fs::read(folder.join(file)).doing(format!("the unit lacks {file}"))?)
            };
            lines += &format!("{have}\t{file}\n");
        }
        Ok(lines)
    }

    /// Finds the programs of the computer that the tool needs, in the version that it was measured with.
    pub fn needed(&self) -> Result<Vec<PathBuf>> {
        let mut all = Vec::new();
        for need in &self.needs {
            let found = run::find(need.program.as_bytes()).ok_or(format!("{} is not installed", need.program))?;
            let path = std::fs::canonicalize(std::ffi::OsString::from_vec(found)).doing(&need.program)?;
            let says = quiet(Command::new(&path).arg("--version"))?;
            if !says.starts_with(&need.starts) {
                return Err(format!(
                    "{} is {}, but the tool was measured with {}",
                    need.program,
                    says.trim(),
                    need.starts
                ));
            }
            all.push(path);
        }
        Ok(all)
    }

    /// Puts the folder of the unit and the programs that it needs into a word.
    pub fn filled(&self, word: &str, folder: &Path, needed: &[PathBuf]) -> Result<String> {
        let place = folder.to_str().filter(|f| is_field(f)).ok_or("the folder of the units needs a plain name")?;
        let mut word = word.replace("{unit}", place).replace("{user}", &run::user());
        for (need, path) in self.needs.iter().zip(needed) {
            word = word.replace(&format!("{{{}}}", need.program), &path.to_string_lossy());
        }
        if is_field(&word) { Ok(word) } else { Err(format!("{word}: a word cannot hold a tab or a new line")) }
    }

    /// Turns an entry into what a plan holds. A function without a file of its own names its manifest first.
    pub fn function(&self, entry: &Entry, folder: &Path, needed: &[PathBuf]) -> Result<Function> {
        let fill = |word: &String| self.filled(word, folder, needed).map(String::into_bytes);
        let mut stamps = Vec::new();
        let manifest = matches!(entry.way()?, Way::Question | Way::Start).then(|| folder.with_file_name("unit.toml"));
        let files = self.files.iter().filter(|f| !f.ends_with('/')).map(|f| folder.join(f));
        for file in manifest.into_iter().chain(files).chain(needed.iter().cloned()) {
            stamps.push(run::stamp(file.as_os_str().as_bytes()).ok_or(format!("{} is missing", file.display()))?);
        }
        Ok(Function {
            stamps,
            env: entry.env.iter().map(|(k, v)| Ok((k.clone().into_bytes(), fill(v)?))).collect::<Result<_>>()?,
            call: entry.call.iter().map(fill).collect::<Result<_>>()?,
            back: match entry.back.iter().map(fill).collect::<Result<Vec<_>>>()? {
                call if call.is_empty() => None,
                call => Some((entry.same()?, call)),
            },
            text: (!entry.text.is_empty()).then(|| spoken(&folder.join(&entry.text))).transpose()?,
            ..self.shape(entry)?
        })
    }

    /// The words of a function without a look at any file. It tells which functions compete, and cannot run.
    pub fn shape(&self, entry: &Entry) -> Result<Function> {
        let plain = |words: &[String]| words.iter().map(|w| w.clone().into_bytes()).collect::<Vec<_>>();
        Ok(Function {
            id: self.id(entry).into_bytes(),
            way: entry.way()?,
            wait_ms: entry.wait_ms,
            command: plain(&entry.command),
            flags: plain(&entry.flags),
            endings: plain(&entry.endings),
            without: plain(&entry.without),
            keeps: plain(&entry.keeps),
            skills_by_name: plain(&entry.skills_by_name),
            output: entry.kind()?,
            exits: entry.exits.clone(),
            stamps: Vec::new(),
            env: Vec::new(),
            call: Vec::new(),
            back: None,
            text: None,
            form_fields: entry.form_fields,
            rewrites_addresses: entry.rewrites_addresses,
            wide_tables: entry.wide_tables.clone(),
        })
    }
}

impl Entry {
    /// The command that a function takes over, for people.
    pub fn taken(&self) -> String {
        if self.is_for_paste() {
            return self.output.as_ref().map_or(String::new(), |o| format!("pasted {}", o.kind));
        }
        if self.way == "start" {
            return START.into();
        }
        if self.way == "line" {
            return "several commands".into();
        }
        let ending = self.endings.first().map(|e| format!(" FILE{e}"));
        self.command.join(" ") + &ending.unwrap_or_default()
    }

    /// Whether it shortens text that a person hands over. Then only a test of that decides about it.
    pub fn is_for_paste(&self) -> bool {
        self.way == "paste"
    }

    fn way(&self) -> Result<Way> {
        match self.way.as_str() {
            "instead" => Ok(Way::Instead),
            "filter" => Ok(Way::Filter),
            "line" => Ok(Way::Line),
            "session" => Ok(Way::Session),
            "question" => Ok(Way::Question),
            "start" => Ok(Way::Start),
            "paste" => Ok(Way::Paste),
            other => Err(format!("{other}: a function works instead, filter, line, session, question, start or paste")),
        }
    }

    fn same(&self) -> Result<Same> {
        match self.same.as_deref() {
            None | Some("bytes") => Ok(Same::Bytes),
            Some("json") => Ok(Same::Json),
            Some(other) => Err(format!("{other}: a text that comes back is compared as bytes or as json")),
        }
    }

    fn kind(&self) -> Result<Option<(Kind, u64, u64)>> {
        let Some(output) = &self.output else { return Ok(None) };
        let kind = match output.kind.as_str() {
            "json" => Kind::Json,
            "html" => Kind::Html,
            "text" => Kind::Text,
            "javascript" => Kind::JavaScript,
            "log" => Kind::Log,
            other => return Err(format!("{other}: an output is json, html, text, log or javascript")),
        };
        Ok(Some((kind, output.least, output.most)))
    }

    fn check(&self) -> Result<()> {
        let way = self.way()?;
        let kind = self.kind()?;
        let mut words = self
            .command
            .iter()
            .chain(&self.flags)
            .chain(&self.endings)
            .chain(&self.call)
            .chain(&self.back)
            .chain(self.env.values());
        let asks = way == Way::Question;
        let starts = way == Way::Start;
        let speaks = way == Way::Session && !self.text.is_empty();
        if words.any(|w| w.is_empty() || !is_field(w)) || self.call.is_empty() != (asks || speaks || starts) {
            return Err("a word cannot be empty or hold a tab or a new line".into());
        }
        if [&self.title, &self.loss, &self.says].iter().any(|text| !is_field(text) || text.contains('|')) {
            return Err("a title, a loss and what a map is for are one line without a tab or a bar".into());
        }
        if self.env.keys().any(|k| k.is_empty() || k.contains(['=', '\t', '\n'])) {
            return Err("a variable needs a plain name".into());
        }
        if !self.text.is_empty() && (!speaks || !self.env.is_empty()) {
            return Err("only a session function speaks a text, and then it calls nothing".into());
        }
        let taken = ["{command}", "{rest}", "{file}", "{line}"];
        let has_line = self.call.iter().any(|word| word == "{line}");
        if has_line != (way == Way::Line) || has_line && self.call.iter().any(|w| taken[..3].contains(&w.as_str())) {
            return Err("a function for a line gets the whole line as {line}, and no other function does".into());
        }
        if !self.back.is_empty() && !matches!(way, Way::Filter | Way::Line | Way::Paste) {
            return Err("only a function that reads a text can give it back".into());
        }
        if self.back.is_empty() && self.same.is_some() || !self.same()?.suits(kind) {
            return Err("only JSON that comes back can be compared as json".into());
        }
        if self.back.iter().any(|word| taken.iter().any(|t| word.contains(t))) {
            return Err("the way back gets the short text alone, and not the command or the file".into());
        }
        let is_start = self.command.is_empty() && kind.is_none() && self.env.is_empty() && self.exits.is_empty();
        if self.without.is_empty() == starts
            || !self.without.iter().chain(&self.keeps).chain(&self.skills_by_name).all(|t| is_name(t))
            || !starts && !(self.keeps.is_empty() && self.skills_by_name.is_empty())
            || starts && !is_start
        {
            return Err("a function for the start names the built-in tools that it leaves out, and nothing else".into());
        }
        match way {
            Way::Instead if !self.only_reads => {
                Err("a tool may replace only a command that reads and changes nothing, because the command runs again when the tool fails".into())
            }
            Way::Instead if self.command.is_empty() || self.exits.is_empty() || kind.is_some() => {
                Err("a tool that replaces a command needs the command and the exit codes that count as success".into())
            }
            Way::Filter if self.command.is_empty() || kind.is_none() => {
                Err("a filter needs a command and the kind and size of its output".into())
            }
            Way::Line if !self.command.is_empty() || kind.is_none() || self.back.is_empty() => {
                Err("a function for a line has no command, and needs the kind and size of the output and a way back".into())
            }
            Way::Question if self.says.is_empty() || !self.command.is_empty() || kind.is_some() || !self.env.is_empty() => {
                Err("a function for questions says when to ask the map, and has no command".into())
            }
            _ if !asks && !self.says.is_empty() => Err("only a function for questions says when to ask".into()),
            Way::Session if !self.command.is_empty() || kind.is_some() => Err("a session function has no command".into()),
            Way::Paste if !self.command.is_empty() || self.call.iter().any(|w| taken.contains(&w.as_str())) => {
                Err("a function for text that is handed over has no command, and its tool reads the standard input".into())
            }
            Way::Paste if kind.is_none() => {
                Err("a function for text that is handed over needs the kind and the size of the text".into())
            }
            Way::Paste if matches!(kind, Some((Kind::Text | Kind::Log, ..))) && self.back.is_empty() => {
                Err("nobody can check a plain text or a log that is handed over, so such a function needs a way back".into())
            }
            Way::Instead | Way::Filter | Way::Line if matches!(kind, Some((Kind::JavaScript, ..))) => {
                Err("nobody can see that an output is JavaScript, so only a function for text that is handed over can ask for it".into())
            }
            Way::Instead | Way::Filter | Way::Line if matches!(kind, Some((Kind::Log, ..))) => {
                Err("only a function for text that is handed over can ask for a log".into())
            }
            _ if self.form_fields && !(way == Way::Paste && matches!(kind, Some((Kind::Html, ..)))) => {
                Err("only a function for a pasted web page can say that it keeps form fields".into())
            }
            _ if self.rewrites_addresses && !(way == Way::Paste && matches!(kind, Some((Kind::Html, ..)))) => {
                Err("only a function for a pasted web page can say that it writes addresses anew".into())
            }
            _ if self.wide_tables.is_some() && !(way == Way::Paste && matches!(kind, Some((Kind::Json, ..)))) => {
                Err("only a function for pasted JSON can hand wide tables to another way".into())
            }
            _ => Ok(()),
        }
    }
}

impl Map {
    fn check(&self) -> Result<()> {
        let words = self.make.iter().flatten().chain(&self.run).chain(&self.asks).chain(&self.endings);
        let words = words.chain([&self.proof, &self.own_folder, &self.words]);
        let lists = [&self.run, &self.asks, &self.endings].iter().all(|l| !l.is_empty()) && !self.make.is_empty();
        if !lists || !is_name(&self.command) || words.into_iter().any(|w| w.is_empty() || !is_field(w)) {
            return Err("a map needs a way to run, to make and to ask, and no word may be empty".into());
        }
        if self.words.matches("{questions}").count() == 1 {
            Ok(())
        } else {
            Err("the words of a map hold {questions} once".into())
        }
    }
}

/// The place of a text for the start of a session, when it is one that Claude Code hands on whole.
fn spoken(place: &Path) -> Result<Vec<u8>> {
    let text = std::fs::read_to_string(place).doing(format!("cannot read {}", place.display()))?;
    if text.trim().is_empty() || text.chars().count() > LONGEST_TEXT {
        return Err(format!("{}: a text for a session has 1 to {LONGEST_TEXT} letters", place.display()));
    }
    Ok(place.as_os_str().as_encoded_bytes().to_vec())
}

/// The last word of an address, which names the file.
fn last(url: &str) -> &str {
    url.rsplit('/').next().unwrap_or_default()
}

fn load(url: &str, place: &Path) -> Result<()> {
    let options = ["-fsSL", "--proto", "=https", "--max-time", "600", "-o"];
    quiet(Command::new("curl").args(options).arg(place).arg(url)).map(drop)
}

fn is_right(download: &Path, wanted: &str) -> Result<()> {
    let have = hash(&std::fs::read(download).doing("cannot read the download")?);
    if have == wanted {
        return Ok(());
    }
    Err(format!("the download has another hash, so it is not used\n  expected {wanted}\n  got      {have}"))
}

/// One line for each file below a folder: its hash and its place.
fn hash_all(folder: &Path, root: &Path, into: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            hash_all(&path, root, into)?;
        } else {
            into.push(format!(
                "{}\t{}\n",
                hash(&std::fs::read(&path)?),
                path.strip_prefix(root).unwrap_or(&path).display()
            ));
        }
    }
    Ok(())
}

/// Runs a helper and gives back what it printed.
pub fn quiet(command: &mut Command) -> Result<String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let done = command.stdin(std::process::Stdio::null()).output().doing(format!("cannot start {name}"))?;
    if !done.status.success() {
        return Err(format!("{name} failed: {}", String::from_utf8_lossy(&done.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&done.stdout).into_owned())
}

/// Reads the unit of an installed folder and checks its files against the hashes that were kept.
pub fn installed(folder: &Path) -> Result<Unit> {
    let unit = Unit::read(&folder.join("unit.toml"))?;
    let kept = std::fs::read_to_string(folder.join("lock")).doing("the unit has no list of hashes")?;
    if locked(&unit, folder)? != kept {
        return Err(format!("the files of {} changed since it was added", unit.folder()));
    }
    Ok(unit)
}

/// The hash of the description, and that of each file that a call uses.
fn locked(unit: &Unit, folder: &Path) -> Result<String> {
    let about = std::fs::read(folder.join("unit.toml")).doing("the unit has no description")?;
    Ok(format!("{}\tunit.toml\n{}", hash(&about), unit.lock(&folder.join("files"))?))
}

/// As `installed`. The screen alone keeps what it found while no stamp changed, because it reads the store after each key.
pub fn listed(folder: &Path) -> Result<Unit> {
    #[cfg(screen)]
    return checked::listed(folder);
    #[cfg(not(screen))]
    installed(folder)
}

#[cfg(screen)]
pub mod checked {
    use super::{Result, Unit, installed};
    use std::collections::BTreeSet;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, Ordering};

    static ON: AtomicBool = AtomicBool::new(false);
    static KEPT: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

    /// No command turns this on.
    pub fn remember() {
        ON.store(true, Ordering::Relaxed);
    }

    pub(super) fn listed(folder: &Path) -> Result<Unit> {
        let Some(mark) = ON.load(Ordering::Relaxed).then(|| mark(folder)).flatten() else { return installed(folder) };
        if KEPT.lock().is_ok_and(|kept| kept.contains(&mark)) {
            return Unit::read(&folder.join("unit.toml"));
        }
        let unit = installed(folder)?;
        if let Ok(mut kept) = KEPT.lock() {
            kept.insert(mark);
        }
        Ok(unit)
    }

    /// The manifest, the list of hashes and the stamps of every file of the unit, taken before any file is read.
    fn mark(folder: &Path) -> Option<String> {
        let unit = Unit::read(&folder.join("unit.toml")).ok()?;
        let mut mark = folder.display().to_string();
        mark += &std::fs::read_to_string(folder.join("lock")).ok()?;
        stamp(&folder.join("unit.toml"), &mut mark)?;
        for file in &unit.files {
            stamp(&folder.join("files").join(file), &mut mark)?;
        }
        Some(mark)
    }

    fn stamp(path: &Path, mark: &mut String) -> Option<()> {
        let own = std::fs::symlink_metadata(path).ok()?;
        let behind = if own.is_symlink() { std::fs::metadata(path).ok()? } else { own.clone() };
        for m in [&own, &behind] {
            let numbers = [m.len() as i64, m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec(), m.ino() as i64];
            *mark += &format!("\n{} {numbers:?}", path.display());
        }
        if own.is_dir() {
            let mut all: Vec<_> =
                std::fs::read_dir(path).ok()?.map(|e| e.map(|e| e.path())).collect::<std::io::Result<_>>().ok()?;
            all.sort();
            for path in all {
                stamp(&path, mark)?;
            }
        }
        Some(())
    }
}

/// The processor that a program of Linux was made for, when it is not the one of this computer.
fn made_for_another(program: &Path) -> Option<&'static str> {
    const MACHINES: [(u8, &str); 2] = [(62, "x86_64"), (183, "aarch64")];
    let mut head = [0; 20];
    std::io::Read::read_exact(&mut std::fs::File::open(program).ok()?, &mut head).ok()?;
    let (_, name) = MACHINES.into_iter().find(|(number, _)| head.starts_with(b"\x7fELF") && head[18] == *number)?;
    (name != std::env::consts::ARCH).then_some(name)
}

/// Writes the manifest and the hashes beside the files.
pub fn seal(manifest: &Path, unit: &Unit, folder: &Path) -> Result<()> {
    for file in unit.files.iter().filter(|file| !file.ends_with('/')) {
        if let Some(other) = made_for_another(&folder.join("files").join(file)) {
            return Err(unit.refusal(other));
        }
    }
    let bytes = std::fs::read(manifest).doing("cannot read the manifest")?;
    text::write_whole(&folder.join("unit.toml"), &bytes)?;
    text::write_whole(&folder.join("lock"), locked(unit, folder)?.as_bytes())
}
