//! A tool as data: where it comes from, its licence, and one entry for each function that can be switched.

use crate::plan::{Function, Kind, Way};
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
    /// Left out when the unit only calls programs of the computer.
    #[serde(default = "nowhere")]
    pub source: Source,
    /// The files that a call uses. Each is checked by its hash when the unit is added.
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub needs: Vec<Need>,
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
    pub what: String,
    pub way: String,
    #[serde(default)]
    pub command: Vec<String>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub endings: Vec<String>,
    #[serde(default)]
    pub output: Option<Output>,
    #[serde(default)]
    pub only_reads: bool,
    #[serde(default)]
    pub exits: Vec<u8>,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
    pub call: Vec<String>,
    #[serde(default = "ten_seconds")]
    pub wait_ms: u64,
    #[serde(default)]
    pub measured: Option<Measured>,
}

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

/// Where the benchmark measured this call.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    pub test: String,
    pub side: String,
    /// The words that name a way without a tool in the benchmark.
    #[serde(default)]
    pub plain: String,
}

fn is_name(text: &str) -> bool {
    let known = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
    !text.is_empty() && text.bytes().all(known) && !text.starts_with('.')
}

impl Unit {
    /// Reads a manifest and refuses what could not be used safely.
    pub fn read(path: &Path) -> Result<Unit> {
        let bytes = std::fs::read_to_string(path).doing(format!("cannot read {}", path.display()))?;
        let unit: Unit = toml::from_str(&bytes).doing(path.display())?;
        unit.check().doing(path.display())?;
        Ok(unit)
    }

    fn check(&self) -> Result<()> {
        if !is_name(&self.unit) || self.unit.contains('.') || !is_name(&self.version) {
            return Err("a unit needs a plain name without a dot, and a plain version".into());
        }
        if self.source.kind == "none" {
            let words = |entry: &Entry| entry.call.iter().chain(entry.env.values()).any(|w| w.contains("{unit}"));
            if self.source.hash != "-"
                || !self.files.is_empty()
                || self.needs.is_empty()
                || self.functions.iter().any(words)
            {
                return Err("a unit without a download names the programs that it needs, and no file of its own".into());
            }
            return self.check_functions();
        }
        let pinned = match self.source.kind.as_str() {
            "archive" | "file" => is_hash(&self.source.hash),
            "git" => self.source.hash.len() == 40 && self.source.hash.bytes().all(|b| b.is_ascii_hexdigit()),
            _ => false,
        };
        if !pinned || !self.source.url.starts_with("https://") {
            return Err(
                "a source is an https archive or file with its SHA-256, or a git repository with its commit".into()
            );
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
        for entry in &self.functions {
            entry.check().doing(&entry.name)?;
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
            other => other.rsplit('/').next().unwrap_or(other).into(),
        });
        words.filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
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
        let download = into.join(".download");
        match from {
            Some(path) => drop(std::fs::copy(path, &download).doing(format!("cannot copy {}", path.display()))?),
            None => drop(quiet(
                Command::new("curl")
                    .args(["-fsSL", "--proto", "=https", "--max-time", "600", "-o"])
                    .arg(&download)
                    .arg(&self.source.url),
            )?),
        }
        let have = hash(&std::fs::read(&download).doing("cannot read the download")?);
        if have != self.source.hash {
            return Err(format!(
                "the download has another hash, so it is not used\n  expected {}\n  got      {have}",
                self.source.hash
            ));
        }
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

    /// The hash of each file that a call uses, one line each.
    pub fn lock(&self, folder: &Path) -> Result<String> {
        let mut lines = String::new();
        for file in &self.files {
            let bytes = std::fs::read(folder.join(file)).doing(format!("the unit lacks {file}"))?;
            lines += &format!("{}\t{file}\n", hash(&bytes));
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

    /// Turns an entry into what a plan holds. Files get their stamp later.
    pub fn function(&self, entry: &Entry, folder: &Path, needed: &[PathBuf]) -> Result<Function> {
        let place = folder.to_str().filter(|f| is_field(f)).ok_or("the folder of the units needs a plain name")?;
        let fill = |word: &String| -> Result<Vec<u8>> {
            let mut word = word.replace("{unit}", place);
            for (need, path) in self.needs.iter().zip(needed) {
                word = word.replace(&format!("{{{}}}", need.program), &path.to_string_lossy());
            }
            if is_field(&word) {
                Ok(word.into_bytes())
            } else {
                Err(format!("{word}: a word cannot hold a tab or a new line"))
            }
        };
        let plain = |words: &[String]| words.iter().map(|w| w.clone().into_bytes()).collect::<Vec<_>>();
        let mut stamps = Vec::new();
        for file in self.files.iter().map(|f| folder.join(f)).chain(needed.iter().cloned()) {
            stamps.push(run::stamp(file.as_os_str().as_bytes()).ok_or(format!("{} is missing", file.display()))?);
        }
        Ok(Function {
            id: self.id(entry).into_bytes(),
            way: entry.way()?,
            wait_ms: entry.wait_ms,
            command: plain(&entry.command),
            flags: plain(&entry.flags),
            endings: plain(&entry.endings),
            output: entry.kind()?,
            exits: entry.exits.clone(),
            stamps,
            env: entry.env.iter().map(|(k, v)| Ok((k.clone().into_bytes(), fill(v)?))).collect::<Result<_>>()?,
            call: entry.call.iter().map(fill).collect::<Result<_>>()?,
        })
    }
}

impl Entry {
    /// The command that a function takes over, for people.
    pub fn taken(&self) -> String {
        if self.is_for_paste() {
            return self.output.as_ref().map_or(String::new(), |o| format!("pasted {}", o.kind));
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
            "session" => Ok(Way::Session),
            "paste" => Ok(Way::Paste),
            other => Err(format!("{other}: a function works instead, filter, session or paste")),
        }
    }

    fn kind(&self) -> Result<Option<(Kind, u64, u64)>> {
        let Some(output) = &self.output else { return Ok(None) };
        let kind = match output.kind.as_str() {
            "json" => Kind::Json,
            "html" => Kind::Html,
            "text" => Kind::Text,
            "javascript" => Kind::JavaScript,
            other => return Err(format!("{other}: an output is json, html, text or javascript")),
        };
        Ok(Some((kind, output.least, output.most)))
    }

    fn check(&self) -> Result<()> {
        let way = self.way()?;
        let kind = self.kind()?;
        let words =
            self.command.iter().chain(&self.flags).chain(&self.endings).chain(&self.call).chain(self.env.values());
        if words.into_iter().any(|w| w.is_empty() || !is_field(w)) || self.call.is_empty() {
            return Err("a word cannot be empty or hold a tab or a new line".into());
        }
        if self.env.keys().any(|k| k.is_empty() || k.contains(['=', '\t', '\n'])) {
            return Err("a variable needs a plain name".into());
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
            Way::Session if !self.command.is_empty() || kind.is_some() => Err("a session function has no command".into()),
            Way::Paste if !self.command.is_empty() || self.call.iter().any(|w| ["{command}", "{rest}", "{file}"].contains(&w.as_str())) => {
                Err("a function for text that is handed over has no command, and its tool reads the standard input".into())
            }
            Way::Paste if matches!(kind, None | Some((Kind::Text, ..))) => {
                Err("a function for text that is handed over needs the kind and the size of the text: json, html or javascript".into())
            }
            Way::Instead | Way::Filter if matches!(kind, Some((Kind::JavaScript, ..))) => {
                Err("nobody can see that an output is JavaScript, so only a function for text that is handed over can ask for it".into())
            }
            _ => Ok(()),
        }
    }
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
    if unit.lock(&folder.join("files"))? != kept {
        return Err(format!("the files of {} changed since it was added", unit.folder()));
    }
    Ok(unit)
}

/// Writes the manifest and the hashes beside the files.
pub fn seal(manifest: &Path, unit: &Unit, folder: &Path) -> Result<()> {
    let lock = unit.lock(&folder.join("files"))?;
    text::write_whole(&folder.join("lock"), lock.as_bytes())?;
    let bytes = std::fs::read(manifest).doing("cannot read the manifest")?;
    text::write_whole(&folder.join("unit.toml"), &bytes)
}
