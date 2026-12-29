//! A small ledger on this computer: one line for each call that was handled, with sizes and the name of the way, and never a
//! text, a path or a command line. Nothing here may change or break a call, so every problem ends in silence.

use crate::report;
use crate::store::Store;
use crate::text::{Doing, Result, write_whole};
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const LIMIT: u64 = 1 << 20;
const NEWEST_KEPT: usize = 200;
const LONGEST_WAIT: Duration = Duration::from_millis(50);
const BETWEEN_PAGES: Duration = Duration::from_secs(2);
const EARLIER: &str = "earlier";
/// An estimate, and every place that uses it says so.
pub const BYTES_TO_A_TOKEN: u64 = 4;

/// How a handled call ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Shorter,
    /// Not shorter, so the original was given.
    Same,
    /// The tool failed, so the original was given.
    Failed,
    /// The tool gave its own text, and the size of the original is not known.
    Given,
}

const ENDS: [(End, &str); 4] =
    [(End::Shorter, "shorter"), (End::Same, "same"), (End::Failed, "failed"), (End::Given, "given")];

impl End {
    pub fn word(self) -> &'static str {
        ENDS.iter().find(|(end, _)| *end == self).map_or("", |(_, word)| word)
    }
}

/// One call. The sizes are nothing where nobody could count them.
pub struct Call {
    pub time: u64,
    pub way: String,
    pub before: Option<u64>,
    pub after: Option<u64>,
    pub end: End,
    pub ms: Option<u64>,
    /// The length of what the tool made, kept only when it was longer and the original was given.
    pub made: Option<u64>,
}

impl Call {
    /// How many bytes longer than the original the output of the tool was.
    pub fn avoided(&self) -> u64 {
        self.made.zip(self.before).map_or(0, |(made, before)| made.saturating_sub(before))
    }
}

/// The calls of one way, added up. The bytes count only the calls where both sizes are known.
#[derive(Clone, Copy, Default)]
pub struct Sum {
    pub ends: [u64; 4],
    pub before: u64,
    pub after: u64,
    pub ms: u64,
    /// Bytes that longer outputs would have added.
    pub avoided: u64,
}

impl Sum {
    pub fn calls(&self) -> u64 {
        self.ends.iter().sum()
    }

    pub fn of(&self, end: End) -> u64 {
        self.ends[end as usize]
    }

    pub fn add(&mut self, call: &Call) {
        self.ends[call.end as usize] += 1;
        if let (Some(before), Some(after)) = (call.before, call.after) {
            self.before += before;
            self.after += after;
        }
        self.ms += call.ms.unwrap_or(0);
        self.avoided += call.avoided();
    }

    pub fn join(&mut self, more: &Sum) {
        for (mine, theirs) in self.ends.iter_mut().zip(more.ends) {
            *mine += theirs;
        }
        self.before += more.before;
        self.after += more.after;
        self.ms += more.ms;
        self.avoided += more.avoided;
    }
}

/// What the file holds: older calls added up by day and way, and the newer ones one by one.
#[derive(Default)]
pub struct Ledger {
    pub days: BTreeMap<(String, String), Sum>,
    pub calls: Vec<Call>,
}

impl Ledger {
    /// Everything of each way, added up.
    pub fn ways(&self) -> BTreeMap<&str, Sum> {
        let mut ways: BTreeMap<&str, Sum> = BTreeMap::new();
        for ((_, way), sum) in &self.days {
            ways.entry(way).or_default().join(sum);
        }
        for call in &self.calls {
            ways.entry(&call.way).or_default().add(call);
        }
        ways
    }

    /// Everything of one local day, added up.
    pub fn of_day(&self, day: &str) -> Sum {
        let mut all = Sum::default();
        self.days.iter().filter(|((of, _), _)| of == day).for_each(|(_, sum)| all.join(sum));
        self.calls.iter().filter(|call| day_and_clock(call.time).0 == day).for_each(|call| all.add(call));
        all
    }
}

/// Keeps one line about a call, and brings the page up to date in the background.
pub fn note(way: &[u8], end: End, sizes: [Option<usize>; 3], since: Option<Instant>) {
    let [before, after, made] = sizes;
    let Ok(store) = Store::open() else { return };
    if is_off(&store) {
        return;
    }
    let plain = |b: &u8| b.is_ascii_alphanumeric() || b"._-".contains(b);
    let way = match std::str::from_utf8(way) {
        Ok(name) if !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| plain(&b)) => name,
        _ => "other",
    };
    let size = |n: Option<usize>| n.map_or("-".to_string(), |n| n.to_string());
    let ms = since.map_or("-".to_string(), |since| since.elapsed().as_millis().to_string());
    let made = made.map_or(String::new(), |made| format!("\t{made}"));
    let line = format!("{}\t{way}\t{}\t{}\t{}\t{ms}{made}\n", now(), size(before), size(after), end.word());
    if append(&store.root, line.as_bytes()).is_some() {
        render_behind(&store);
    }
}

pub fn is_off(store: &Store) -> bool {
    store.root.join("ledger-off").exists()
}

/// Turns the ledger on or off.
pub fn switch(store: &Store, on: bool) -> Result<()> {
    let mark = store.root.join("ledger-off");
    match on {
        false => write_whole(&mark, b""),
        true if mark.exists() => std::fs::remove_file(&mark).doing("cannot remove the mark"),
        true => Ok(()),
    }
}

/// Forgets every call, and writes the page again without them.
pub fn clear(store: &Store) -> Result<()> {
    let held = lock(&store.root.join("ledger.lock"), libc::LOCK_EX, Duration::from_secs(2));
    let held = held.ok_or("the ledger is in use; try again")?;
    match std::fs::remove_file(file(&store.root)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("cannot remove the ledger: {e}")),
        _ => drop(held),
    }
    if store.root.join("page.html").exists() {
        report::write(store)?;
    }
    Ok(())
}

pub fn read(root: &Path) -> Ledger {
    parse(&bytes(root))
}

fn bytes(root: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Some(mut file) = open(&file(root), std::fs::OpenOptions::new().read(true)) {
        let _ = file.read_to_end(&mut bytes);
    }
    bytes
}

fn parse(bytes: &[u8]) -> Ledger {
    let mut ledger = Ledger::default();
    for line in String::from_utf8_lossy(bytes).lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        if let ["day", day, way, numbers @ ..] = fields.as_slice() {
            let numbers: Option<Vec<u64>> = numbers.iter().map(|n| n.parse().ok()).collect();
            if let Some([shorter, same, failed, given, before, after, ms, more @ ..]) = numbers.as_deref() {
                let ends = [*shorter, *same, *failed, *given];
                let avoided = more.first().copied().unwrap_or(0);
                let sum = Sum { ends, before: *before, after: *after, ms: *ms, avoided };
                ledger.days.entry((day.to_string(), way.to_string())).or_default().join(&sum);
            }
        } else if let Some(call) = call(&fields) {
            ledger.calls.push(call);
        }
    }
    ledger
}

fn call(fields: &[&str]) -> Option<Call> {
    let [time, way, before, after, end, ms, made @ ..] = fields else { return None };
    let made = match made {
        [] => None,
        [made] => Some(made.parse().ok()?),
        _ => return None,
    };
    let size = |text: &str| if text == "-" { Some(None) } else { text.parse().ok().map(Some) };
    Some(Call {
        time: time.parse().ok()?,
        way: (*way).to_string(),
        before: size(before)?,
        after: size(after)?,
        end: ENDS.iter().find(|(_, word)| word == end)?.0,
        ms: size(ms)?,
        made,
    })
}

/// The local day of a time, as YYYY-MM-DD, and its time of the day.
pub fn day_and_clock(time: u64) -> (String, String) {
    let seconds = time.try_into().unwrap_or(0);
    let mut parts: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&seconds, &mut parts) };
    (
        format!("{:04}-{:02}-{:02}", parts.tm_year + 1900, parts.tm_mon + 1, parts.tm_mday),
        format!("{:02}:{:02}:{:02}", parts.tm_hour, parts.tm_min, parts.tm_sec),
    )
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

fn file(root: &Path) -> std::path::PathBuf {
    root.join("ledger.tsv")
}

/// Opens only a plain file, and never waits for one, so that a pipe in its place cannot hold a call.
fn open(path: &Path, how: &mut std::fs::OpenOptions) -> Option<std::fs::File> {
    let file = how.mode(0o600).custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC).open(path).ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}

/// Writers share the lock and the one who rewrites the file holds it alone. It gives up after a short time.
fn lock(path: &Path, kind: i32, most: Duration) -> Option<std::fs::File> {
    let file = open(path, std::fs::OpenOptions::new().append(true).create(true))?;
    let end = Instant::now() + most;
    while unsafe { libc::flock(file.as_raw_fd(), kind | libc::LOCK_NB) } != 0 {
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Some(file)
}

/// One line in one write at the end of the file, so that lines of several sessions never mix. It waits a short time for
/// a rewrite of the file to end, and writes also when that did not end.
fn append(root: &Path, line: &[u8]) -> Option<()> {
    let _held = lock(&root.join("ledger.lock"), libc::LOCK_SH, LONGEST_WAIT);
    let mut file = open(&file(root), std::fs::OpenOptions::new().append(true).create(true))?;
    file.write_all(line).ok()
}

/// Adds older calls up into one line for each day and way, when the file passed its limit. Writers wait only while the
/// lines that came meanwhile are put behind the new text.
fn compact(root: &Path) {
    if std::fs::metadata(file(root)).map_or(0, |about| about.len()) <= LIMIT {
        return;
    }
    let Some(mut old) = open(&file(root), std::fs::OpenOptions::new().read(true)) else { return };
    let mut was = Vec::new();
    if old.read_to_end(&mut was).is_err() {
        return;
    }
    was.truncate(whole_lines(&was));
    let mut all = parse(&was);
    let older = all.calls.len().saturating_sub(NEWEST_KEPT);
    for call in all.calls.drain(..older) {
        all.days.entry((day_and_clock(call.time).0, call.way.clone())).or_default().add(&call);
    }
    let mut text = print(&all);
    while text.len() as u64 > LIMIT / 2 {
        let Some(oldest) = all.days.keys().map(|(day, _)| day.clone()).find(|day| day != EARLIER) else { break };
        let of_that_day: Vec<_> = all.days.keys().filter(|(day, _)| *day == oldest).cloned().collect();
        for key in of_that_day {
            if let Some(sum) = all.days.remove(&key) {
                all.days.entry((EARLIER.to_string(), key.1)).or_default().join(&sum);
            }
        }
        text = print(&all);
    }
    let Some(_held) = lock(&root.join("ledger.lock"), libc::LOCK_EX, Duration::from_secs(1)) else { return };
    let now = bytes(root);
    let Some(since) = now.strip_prefix(was.as_slice()) else { return };
    if write_whole(&file(root), &[text.as_bytes(), since].concat()).is_err() {
        return;
    }
    let mut late = Vec::new();
    if old.seek(SeekFrom::Start(now.len() as u64)).and_then(|_| old.read_to_end(&mut late)).is_ok()
        && !late.is_empty()
        && let Some(mut new) = open(&file(root), std::fs::OpenOptions::new().append(true))
    {
        let _ = new.write_all(&late);
    }
}

/// How far the whole lines reach. A line without its end is still being written, and stays as it is.
fn whole_lines(bytes: &[u8]) -> usize {
    bytes.iter().rposition(|b| *b == b'\n').map_or(0, |last| last + 1)
}

fn print(ledger: &Ledger) -> String {
    let mut text = String::new();
    for ((day, way), sum) in &ledger.days {
        let [shorter, same, failed, given] = sum.ends;
        let avoided = if sum.avoided == 0 { String::new() } else { format!("\t{}", sum.avoided) };
        text += &format!(
            "day\t{day}\t{way}\t{shorter}\t{same}\t{failed}\t{given}\t{}\t{}\t{}{avoided}\n",
            sum.before, sum.after, sum.ms
        );
    }
    let size = |n: Option<u64>| n.map_or("-".to_string(), |n| n.to_string());
    for c in &ledger.calls {
        let (before, after, ms) = (size(c.before), size(c.after), size(c.ms));
        let made = c.made.map_or(String::new(), |made| format!("\t{made}"));
        text += &format!("{}\t{}\t{before}\t{after}\t{}\t{ms}{made}\n", c.time, c.way, c.end.word());
    }
    text
}

/// Starts a process of its own that writes the page, unless one waits already. The call does not wait for it.
fn render_behind(store: &Store) {
    let Some(held) = lock(&store.root.join("page.lock"), libc::LOCK_EX, Duration::ZERO) else { return };
    if held.as_raw_fd() < 3 {
        return;
    }
    unsafe {
        let first = libc::fork();
        if first == 0 {
            if libc::fork() == 0 {
                detach(held.as_raw_fd());
                keep_page(store, &held);
            }
            libc::_exit(0);
        }
        if first > 0 {
            libc::waitpid(first, std::ptr::null_mut(), 0);
        }
    }
}

/// Lets go of every file of the call, so that whoever reads its output does not wait for the page.
fn detach(keep: i32) {
    unsafe {
        libc::setsid();
        libc::chdir(c"/".as_ptr());
        let nothing = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
        for fd in 0..3 {
            libc::dup2(nothing, fd);
        }
        let keep = keep as libc::c_uint;
        libc::syscall(libc::SYS_close_range, 3 as libc::c_uint, keep - 1, 0);
        libc::syscall(libc::SYS_close_range, keep + 1, libc::c_uint::MAX, 0);
    }
}

/// Writes the page at most once in two seconds, until it holds the last line.
fn keep_page(store: &Store, held: &std::fs::File) {
    loop {
        let age = std::fs::metadata(store.root.join("page.html")).and_then(|about| about.modified());
        if let Some(left) = age.ok().and_then(|at| at.elapsed().ok()).and_then(|age| BETWEEN_PAGES.checked_sub(age)) {
            std::thread::sleep(left);
        }
        if !store.root.is_dir() {
            return;
        }
        compact(&store.root);
        let stamp = || std::fs::metadata(file(&store.root)).and_then(|a| Ok((a.len(), a.modified()?))).ok();
        let seen = stamp();
        if report::write(store).is_err() {
            return;
        }
        unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_UN) };
        if stamp() == seen || unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
            return;
        }
    }
}
