//! Keeps maps of projects for the kinds of question where a map was proven, and tells Claude Code how to ask them.
//! Every problem ends in the original way: Claude then searches the code itself.

use crate::ledger::{self, End};
use crate::plan::{Function, Plan, Way};
use crate::store::{Store, is_older_than_a_month};
use crate::text::{Doing, NAME, Result, hash, write_whole};
use crate::unit::{Map, Unit};
use crate::{run, shell, unit};
use serde_json::Value;
use std::ffi::OsStr;
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A mark of the last question. A map that nobody asked for a month goes away.
const USED: &str = "used";

/// The longest time that a question to the map waits for a map that is being made.
const PATIENCE: Duration = Duration::from_secs(3);
/// A tool gets so much time to end by itself after its own limit.
const GRACE: Duration = Duration::from_secs(10);

fn session_word() -> String {
    format!("{}_SESSION", NAME.to_uppercase())
}

/// One tool and one project.
struct Place {
    map: Map,
    /// The run words of the tool, with the programs of the computer filled in.
    run: Vec<String>,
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
        Ok(Place { map, run, version: unit.folder(), project: project.into(), folder, manifest: manifest.into() })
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
    /// `git status` reads a file whose time or number alone changed, so a copied project keeps its map.
    fn state(&self) -> Option<String> {
        let mut all = format!("{}\t{}\n", self.version, self.project.display()).into_bytes();
        all.extend(git(&self.project, &["ls-files", "-s", "-z"])?);
        let status = ["status", "--porcelain", "--untracked-files=all", "--no-renames", "-z"];
        let changed = git(&self.project, &status)?;
        let changed = changed.split(|b| *b == 0).filter_map(|line| line.split_at_checked(3));
        for (_, name) in changed.filter(|(mark, _)| mark[1] != b' ') {
            all.extend(name);
            let about = std::fs::symlink_metadata(self.project.join(OsStr::from_bytes(name))).ok();
            let about = about.map(|a| [a.size() as i64, a.mtime(), a.mtime_nsec()]);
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
            if let Err(why) = run::result(&words, None, left + GRACE) {
                let slow = Instant::now() >= end;
                return Err(if slow { format!("it took longer than {} seconds", self.map.make_seconds) } else { why });
            }
        }
        if draft.join(&self.map.proof).is_file() { Ok(()) } else { Err(format!("it made no {}", self.map.proof)) }
    }

    /// Whether the code is in a language that the map was tested with.
    fn can_read(&self) -> bool {
        let files = git(&self.project, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"]);
        let reads = |name: &[u8]| self.map.endings.iter().any(|ending| name.ends_with(ending.as_bytes()));
        files.is_some_and(|all| all.split(|b| *b == 0).any(reads))
    }

    /// Waits a short time for the map. If it is not ready then, it is made in the background for the next question.
    fn is_ready(&self) -> std::result::Result<(), &'static str> {
        if self.is_fresh() {
            return Ok(());
        }
        let state = self.state();
        if state.is_none() || self.kept("failed") == state || !in_background(&self.manifest, &self.project) {
            return Err("There is no map of this code");
        }
        let end = Instant::now() + PATIENCE;
        while Instant::now() < end {
            std::thread::sleep(Duration::from_millis(100));
            if self.kept("state") == state && self.is_fresh() {
                return Ok(());
            }
            if self.kept("failed") == state {
                return Err("There is no map of this code");
            }
        }
        Err("The map is not ready yet")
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
    Some(PathBuf::from(OsStr::from_bytes(&place))).filter(|p| p.is_absolute())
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

/// The first tool with a map that a plan holds: its functions, its description and the place of that.
fn mapped(plan: &Plan) -> Option<(Vec<&Function>, Unit, PathBuf)> {
    let about = |f: &Function| Some(Path::new(OsStr::from_bytes(&f.stamps.first()?.path)).to_path_buf());
    let all = || plan.functions.iter().filter(|f| f.way == Way::Question);
    let manifest = about(all().next()?)?;
    let same: Vec<_> = all().filter(|f| about(f).as_ref() == Some(&manifest)).collect();
    let unit = same.iter().all(|f| run::unchanged(f)).then(|| Unit::read(&manifest))?.ok()?;
    Some((same, unit, manifest))
}

/// What Claude hears of the map at the start of a session, and the name of the tool in its shell. No map is made here.
pub fn start(store: &Store, news: &Value, plan: &Plan) -> Option<String> {
    let session = news["session_id"].as_str()?;
    let (functions, unit, manifest) = mapped(plan)?;
    let place = Place::new(store, &manifest, &project_of(Path::new(news["cwd"].as_str()?))?).ok()?;
    if !place.can_read() || place.kept("failed").is_some_and(|failed| place.state() == Some(failed)) {
        return None;
    }
    let own = std::env::current_exe().ok()?;
    let command = store.commands().join(&place.map.command);
    let script = format!("#!/bin/sh\nexec {} map ask {} \"$@\"\n", shell::quoted(own.to_str()?), place.map.command);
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
    std::io::Write::write_all(&mut file, lines.as_bytes()).ok()?;
    let is_on = |id: String| functions.iter().any(|f| f.id == id.as_bytes());
    let says: Vec<_> = unit.functions.iter().filter(|e| is_on(unit.id(e))).map(|e| e.says.as_str()).collect();
    Some(place.map.words.replace("{questions}", &says.join(", and ")))
}

/// Answers for the tool in the shell of Claude. What is no question to the map goes to the person's own copy of the tool.
pub fn command(store: &Store, name: &[u8], words: &[&[u8]]) -> ! {
    let session = std::env::var(session_word()).unwrap_or_default();
    let plan = store.pinned(&session).and_then(|name| store.plan(&name));
    let here = std::env::current_dir().unwrap_or_default();
    let place = plan.as_ref().and_then(mapped).and_then(|(_, unit, manifest)| {
        unit.map.filter(|map| map.command.as_bytes() == name)?;
        Place::new(store, &manifest, &project_of(&here)?).ok()
    });
    let Some(place) = place else { stand_aside(store, name, words, 127, "command not found") };
    let asks = &place.map.asks;
    if !words.first().is_some_and(|first| asks.iter().any(|ask| ask.as_bytes() == *first)) {
        stand_aside(store, name, words, 2, &format!("here it answers only {}", asks.join(", ")))
    }
    if let Err(why) = place.is_ready() {
        run::write_all(2, format!("{why}, so search the code itself.\n").as_bytes());
        run::leave(1);
    }
    let _ = write_whole(&place.folder.join(USED), b"");
    ledger::note(place.map.command.as_bytes(), End::Given, [None; 3], None);
    let words: Vec<String> = words.iter().map(|w| String::from_utf8_lossy(w).into_owned()).collect();
    let call = place.call(&words, &here, &place.made(), place.map.ask_seconds);
    run::become_command(&call.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

/// Runs the person's own copy of the tool, or says why there is no answer.
fn stand_aside(store: &Store, name: &[u8], words: &[&[u8]], code: u8, why: &str) -> ! {
    let own = store.commands();
    let folders: Vec<PathBuf> =
        std::env::var_os("PATH").iter().flat_map(std::env::split_paths).filter(|p| *p != own).collect();
    let place = |folder: &PathBuf| folder.join(OsStr::from_bytes(name));
    let Some(program) = folders.iter().map(place).find(|path| path.is_file()) else {
        run::write_all(2, &[name, b": ", why.as_bytes(), b"\n"].concat());
        run::leave(code)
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
