//! Keeps maps of projects for the kinds of question where a map was proven, and hands them to Claude Code.
//! Every problem ends in the original way: Claude then hears nothing of a map.

use crate::plan::{self, Function, Way};
use crate::store::{Store, is_older_than_a_month};
use crate::text::{Doing, NAME, Result, hash, write_whole};
use crate::unit::{Map, Unit};
use crate::{run, shell, unit};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A mark of the last question. A map that nobody asked for a month goes away.
const USED: &str = "used";

/// The longest time that a question waits for a map that is being made.
const PATIENCE: Duration = Duration::from_secs(3);
const NOTE_WAIT: Duration = Duration::from_secs(10);
const ONLY_NOW: &str = "\nThese rules hold for this question only.";
const STILL: &str = "The rules above for the map hold for this question too, and the map is as new as the code.";

fn session_word() -> String {
    format!("{}_SESSION", NAME.to_uppercase())
}

/// What a session has heard about a map so far.
#[derive(Default, Serialize, Deserialize)]
struct Turn {
    /// Whether the question of this moment is one for the map.
    now: bool,
    told: bool,
    notes: u32,
    manifest: PathBuf,
    project: PathBuf,
}

/// One tool and one project.
struct Place {
    map: Map,
    /// The run words of the tool, with the programs of the computer filled in.
    run: Vec<String>,
    rules: PathBuf,
    version: String,
    project: PathBuf,
    folder: PathBuf,
    manifest: PathBuf,
}

impl Place {
    /// Nothing when the project has no git, or when the person uses the tool there alone.
    fn new(store: &Store, manifest: &Path, project: &Path) -> Result<Place> {
        let unit = Unit::read(manifest)?;
        let map = unit.map.clone().ok_or("this unit has no map")?;
        let files = manifest.with_file_name("files");
        let needed = unit.needed()?;
        let run = map.run.iter().map(|word| unit.filled(word, &files, &needed)).collect::<Result<_>>()?;
        let folder = store.maps(&unit.unit).join(&hash(project.as_os_str().as_bytes())[..8]);
        let plain = |path: &Path| {
            path.to_str().is_some_and(|p| !p.contains([':', ',', '"', '\\']) && !p.contains(char::is_control))
        };
        if !plain(project) || !plain(&folder) {
            return Err("the path of the project holds a letter that a container cannot take".into());
        }
        if project.join(&map.own_folder).exists() {
            return Err(format!("the project has its own {}", map.own_folder));
        }
        Ok(Place {
            rules: files.join(&map.rules),
            map,
            run,
            version: unit.folder(),
            project: project.into(),
            folder,
            manifest: manifest.into(),
        })
    }

    fn made(&self) -> PathBuf {
        self.folder.join("map")
    }

    /// The state of the code for which there is a map, or for which making one failed.
    fn kept(&self, name: &str) -> Option<String> {
        let text = std::fs::read_to_string(self.folder.join(name)).ok()?;
        text.lines().next().map(String::from)
    }

    /// What a map belongs to: the version of the tool, the project, and the state of all files that git knows, and of new ones.
    fn state(&self) -> Option<String> {
        let mut all = format!("{}\t{}\n", self.version, self.project.display()).into_bytes();
        all.extend(git(&self.project, &["ls-files", "-s", "-z"])?);
        let mut changed = git(&self.project, &["diff-files", "--name-only", "-z"])?;
        changed.extend(git(&self.project, &["ls-files", "--others", "--exclude-standard", "-z"])?);
        for name in changed.split(|b| *b == 0).filter(|name| !name.is_empty()) {
            all.extend(name);
            let about = std::fs::symlink_metadata(self.project.join(std::ffi::OsStr::from_bytes(name))).ok();
            let about = about.map(|a| [a.size() as i64, a.mtime(), a.mtime_nsec(), a.ino() as i64]);
            all.extend(format!("\t{about:?}\n").bytes());
        }
        Some(hash(&all))
    }

    fn is_fresh(&self) -> bool {
        self.made().join(&self.map.proof).is_file() && self.kept("state").is_some_and(|kept| self.state() == Some(kept))
    }

    /// The start of the tool with these words.
    fn call(&self, words: &[String], here: &Path, map: &Path, seconds: u64) -> Vec<Vec<u8>> {
        let here = if here.starts_with(&self.project) { here } else { &self.project };
        let fill = |word: &String| {
            word.replace("{project}", &self.project.to_string_lossy())
                .replace("{here}", &here.to_string_lossy())
                .replace("{map}", &map.to_string_lossy())
                .replace("{seconds}", &seconds.to_string())
                .into_bytes()
        };
        self.run.iter().map(fill).chain(words.iter().map(|w| w.clone().into_bytes())).collect()
    }

    fn forget_old_maps(&self) {
        for old in std::fs::read_dir(self.folder.join("..")).into_iter().flatten().flatten() {
            if is_older_than_a_month(&old.path().join(USED)) {
                let _ = std::fs::remove_dir_all(old.path());
            }
        }
    }

    /// Makes the map from nothing. It counts only when the code did not change meanwhile.
    fn make(&self) -> Result<()> {
        std::fs::create_dir_all(&self.folder).doing("cannot create the folder of the map")?;
        let lock = std::fs::File::create(self.folder.join("lock")).doing("cannot create the lock of the map")?;
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 || self.is_fresh() {
            return Ok(());
        }
        self.forget_old_maps();
        unit::installed(self.manifest.parent().unwrap_or(Path::new("/")))?;
        let before = self.state().ok_or("git does not answer")?;
        let draft = self.folder.join("draft");
        let _ = std::fs::remove_dir_all(&draft);
        std::fs::create_dir_all(&draft).doing("cannot create the folder of the map")?;
        write_whole(&self.folder.join("project"), format!("{}\n", self.project.display()).as_bytes())?;
        let made = self.fill_draft(&draft);
        if self.state().as_ref() != Some(&before) {
            return std::fs::remove_dir_all(&draft).doing("cannot tidy the folder of the map");
        }
        if let Err(why) = &made {
            write_whole(&self.folder.join("failed"), format!("{before}\n{why}\n").as_bytes())?;
            return std::fs::remove_dir_all(&draft).doing("cannot tidy the folder of the map");
        }
        for name in ["state", "failed"] {
            let _ = std::fs::remove_file(self.folder.join(name));
        }
        let _ = std::fs::remove_dir_all(self.made());
        std::fs::rename(&draft, self.made()).doing("cannot place the map")?;
        write_whole(&self.folder.join("state"), format!("{before}\n").as_bytes())
    }

    fn fill_draft(&self, draft: &Path) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(self.map.make_seconds);
        for step in &self.map.make {
            let left = end.saturating_duration_since(Instant::now());
            let words = self.call(step, &self.project, draft, left.as_secs().max(1));
            if let Err(why) = run::result(&words, None, left + NOTE_WAIT) {
                let slow = Instant::now() >= end;
                return Err(if slow { format!("it took longer than {} seconds", self.map.make_seconds) } else { why });
            }
        }
        if draft.join(&self.map.proof).is_file() { Ok(()) } else { Err(format!("it made no {}", self.map.proof)) }
    }

    /// Whether the map is ready now or within a short wait. If not, it is made in the background for the next question.
    fn is_ready(&self, manifest: &Path) -> bool {
        if self.is_fresh() {
            return true;
        }
        let state = self.state();
        if state.is_none() || self.kept("failed") == state || !in_background(manifest, &self.project) {
            return false;
        }
        let end = Instant::now() + PATIENCE;
        while Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
            if self.kept("state") == state {
                return self.is_fresh();
            }
        }
        false
    }
}

fn git(project: &Path, words: &[&str]) -> Option<Vec<u8>> {
    let done = Command::new("git")
        .args(["--no-optional-locks", "-c", "core.fsmonitor=false", "-C"])
        .arg(project)
        .args(words)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    done.status.success().then_some(done.stdout)
}

fn project_of(folder: &Path) -> Option<PathBuf> {
    let mut place = git(folder, &["rev-parse", "--show-toplevel"])?;
    place.pop_if(|last| *last == b'\n');
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(&place))).filter(|p| p.is_absolute())
}

/// Starts the making as a process of its own, which goes on when the hook and the session end.
fn in_background(manifest: &Path, project: &Path) -> bool {
    let Ok(own) = std::env::current_exe() else { return false };
    let mut command = Command::new(own);
    command.args(["map", "make"]).arg(manifest).arg(project);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).current_dir("/");
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    command.spawn().is_ok()
}

/// Makes the map of a project, for the process in the background.
pub fn make(store: &Store, manifest: &str, project: &str) -> Result<()> {
    Place::new(store, Path::new(manifest), Path::new(project))?.make()
}

fn turn(store: &Store, session: &str) -> Option<Turn> {
    serde_json::from_slice(&std::fs::read(store.turn(session)?).ok()?).ok()
}

fn keep(store: &Store, session: &str, turn: &Turn) -> Option<()> {
    write_whole(&store.turn(session)?, &serde_json::to_vec(turn).ok()?).ok()
}

/// Looks at a question before Claude reads it, and puts the words of the tool beside it when there is a map for it.
pub fn asked(store: &Store, news: &Value) -> Option<Value> {
    let session = news["session_id"].as_str()?;
    let plan = store.plan(&store.pinned(session)?)?;
    let mut turn = turn(store, session).unwrap_or_default();
    let words =
        plan::asked(&plan, news["prompt"].as_str()?).and_then(|function| begin(store, news, function, &mut turn));
    if words.is_none() && !turn.now {
        return None;
    }
    turn.now = words.is_some();
    keep(store, session, &turn)?;
    Some(says("UserPromptSubmit", &words?))
}

fn begin(store: &Store, news: &Value, function: &Function, turn: &mut Turn) -> Option<String> {
    if !run::unchanged(function) {
        return None;
    }
    let manifest = Path::new(std::ffi::OsStr::from_bytes(&function.stamps.first()?.path)).to_path_buf();
    let project = project_of(Path::new(news["cwd"].as_str()?))?;
    let place = Place::new(store, &manifest, &project).ok()?;
    if !place.is_ready(&manifest) {
        return None;
    }
    write_whole(&place.folder.join(USED), b"").ok()?;
    if (&turn.manifest, &turn.project) != (&manifest, &project) {
        *turn = Turn { manifest, project, ..Turn::default() };
    }
    if std::mem::replace(&mut turn.told, true) {
        return Some(STILL.into());
    }
    let rules = std::fs::read_to_string(&place.rules).ok()?;
    let there = format!("{}/", place.made().display());
    Some(rules.replace(&format!("{}/", place.map.own_folder), &there) + ONLY_NOW)
}

fn says(event: &str, words: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": words}})
}

/// Lets the tool say its own note before a search or a read, while Claude answers such a question.
pub fn before(store: &Store, news: &Value, input: &[u8]) -> Option<Value> {
    let session = news["session_id"].as_str()?;
    let mut turn = turn(store, session).filter(|turn| turn.now)?;
    store.plan(&store.pinned(session)?)?;
    let place = Place::new(store, &turn.manifest, &turn.project).ok()?;
    let tool = news["tool_name"].as_str()?;
    let note = place.map.notes.iter().find(|n| n.before.iter().any(|name| name == tool))?;
    if turn.notes >= place.map.most_notes || !place.is_fresh() {
        return None;
    }
    let here = Path::new(news["cwd"].as_str()?);
    let words = place.call(&note.call, here, &place.made(), NOTE_WAIT.as_secs());
    let answer: Value = serde_json::from_slice(&run::result(&words, Some(input), NOTE_WAIT).ok()?).ok()?;
    let words = answer["hookSpecificOutput"]["additionalContext"].as_str()?;
    turn.notes += 1;
    keep(store, session, &turn)?;
    Some(says("PreToolUse", words))
}

/// Prepares a session: the name of the tool in the shell of Claude, and the rules again after a compaction.
pub fn start(store: &Store, news: &Value) -> Option<()> {
    let session = news["session_id"].as_str()?;
    if let Some(turn) = turn(store, session).filter(|_| news["source"] == "compact") {
        keep(store, session, &Turn { told: false, notes: 0, ..turn });
    }
    let plan = store.plan(&store.pinned(session)?)?;
    let function = plan.functions.iter().find(|f| f.way == Way::Question)?;
    let unit = Unit::read(Path::new(std::ffi::OsStr::from_bytes(&function.stamps.first()?.path))).ok()?;
    let map = unit.map?;
    if project_of(Path::new(news["cwd"].as_str()?))?.join(&map.own_folder).exists() {
        return None;
    }
    let own = std::env::current_exe().ok()?;
    let command = store.commands().join(&map.command);
    let script = format!("#!/bin/sh\nexec {} map ask {} \"$@\"\n", shell::quoted(own.to_str()?), map.command);
    if std::fs::read_to_string(&command).ok().as_ref() != Some(&script) {
        write_whole(&command, script.as_bytes()).ok()?;
        std::fs::set_permissions(&command, std::fs::Permissions::from_mode(0o755)).ok()?;
    }
    let lines = format!(
        "export PATH={}:\"$PATH\"\nexport {}={}\n",
        shell::quoted(store.commands().to_str()?),
        session_word(),
        shell::quoted(session)
    );
    let mut file =
        std::fs::OpenOptions::new().append(true).create(true).open(std::env::var_os("CLAUDE_ENV_FILE")?).ok()?;
    std::io::Write::write_all(&mut file, lines.as_bytes()).ok()
}

/// Answers for the tool in the shell of Claude. Without a question for the map, the own tool of the person runs.
pub fn command(store: &Store, name: &[u8], words: &[&[u8]]) -> ! {
    let session = std::env::var(session_word()).unwrap_or_default();
    let counts = store.pinned(&session).and_then(|name| store.plan(&name)).is_some();
    let Some(turn) = turn(store, &session).filter(|_| counts) else { stand_aside(store, name, words) };
    let end = |code: u8, text: &str| -> ! {
        run::write_all(if code == 0 { 1 } else { 2 }, format!("{text}\n").as_bytes());
        run::leave(code)
    };
    let Ok(place) = Place::new(store, &turn.manifest, &turn.project) else { stand_aside(store, name, words) };
    let words: Vec<String> = words.iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect();
    let first = words.first().map_or("", String::as_str);
    if place.map.renews.iter().any(|w| w == first) {
        end(0, &format!("{NAME} keeps this map, so there is nothing to do."));
    }
    if !place.map.asks.iter().any(|w| w == first) {
        end(2, &format!("Here {} answers only: {}.", place.map.command, place.map.asks.join(", ")));
    }
    if !turn.now {
        end(1, "This question is none for the map, so search the code itself.");
    }
    if !place.is_fresh() {
        end(1, "The map is older than the code, so search the code itself.");
    }
    let here = std::env::current_dir().unwrap_or_default();
    let call = place.call(&words, &here, &place.made(), place.map.ask_seconds);
    run::become_command(&call.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

fn stand_aside(store: &Store, name: &[u8], words: &[&[u8]]) -> ! {
    let own = store.commands();
    let folders: Vec<PathBuf> =
        std::env::var_os("PATH").iter().flat_map(std::env::split_paths).filter(|p| *p != own).collect();
    let place = |folder: &PathBuf| folder.join(std::ffi::OsStr::from_bytes(name));
    let Some(program) = folders.iter().map(place).find(|path| path.is_file()) else {
        run::write_all(2, &[name, b": command not found\n"].concat());
        run::leave(127)
    };
    run::become_command(&[&[program.as_os_str().as_bytes()], words].concat())
}

/// The maps that could not be made, for a person.
pub fn problems(store: &Store) -> Vec<String> {
    let below = |folder: PathBuf| std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path());
    let mut all: Vec<String> = below(store.root.join("maps"))
        .flat_map(below)
        .filter_map(|folder| {
            let failed = std::fs::read_to_string(folder.join("failed")).ok()?;
            let project = std::fs::read_to_string(folder.join("project")).ok()?;
            Some(format!("There is no map of {}: {}", project.trim_end(), failed.split_once('\n')?.1.trim_end()))
        })
        .collect();
    all.sort();
    all
}
