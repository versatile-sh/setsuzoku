//! Starts programs. When nothing is chosen it becomes the original command, so nothing can differ.

use crate::ledger::{self, End};
use crate::plan::{self, Function, Plan, Stamp, Way};
use std::ffi::{CString, OsStr};
use std::os::fd::RawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::time::{Duration, Instant};

const MOST_HELD: usize = 64 << 20;
const LONGEST_HOLD: Duration = Duration::from_millis(2000);
/// The tool and its way back together, after a command of a session. Then the original stays.
const LONGEST_AFTER: Duration = Duration::from_secs(5);
const ITS_OWN: Duration = Duration::MAX;
const FORWARDED: [i32; 7] =
    [libc::SIGHUP, libc::SIGINT, libc::SIGQUIT, libc::SIGTERM, libc::SIGUSR1, libc::SIGUSR2, libc::SIGALRM];

/// Runs a command: the chosen function if there is one, else the command itself.
pub fn command(plan: Option<&Plan>, words: &[&[u8]]) -> ! {
    if let Some(plan) = plan
        && let Some(place) = plan::decide(plan, words)
        && unchanged(&plan.functions[place])
        && !is_terminal(1)
    {
        let function = &plan.functions[place];
        match function.way {
            Way::Instead => instead(function, words),
            Way::Filter => filter(function, words),
            Way::Line | Way::Session | Way::Question | Way::Start | Way::Paste => {}
        }
    }
    become_command(words)
}

/// Whether every file of a function is still the one that was checked when the plan was made.
pub fn unchanged(function: &Function) -> bool {
    function.stamps.iter().all(|old| stamp(&old.path).as_ref() == Some(old))
}

/// Describes a file, so that a later look can tell whether it changed.
pub fn stamp(path: &[u8]) -> Option<Stamp> {
    let about = std::fs::metadata(OsStr::from_bytes(path)).ok().filter(std::fs::Metadata::is_file)?;
    let nanos = |seconds: i64, rest: i64| u64::try_from(seconds * 1_000_000_000 + rest).ok();
    Some(Stamp {
        path: path.to_vec(),
        size: about.size(),
        modified: nanos(about.mtime(), about.mtime_nsec())?,
        changed: nanos(about.ctime(), about.ctime_nsec())?,
        inode: about.ino(),
    })
}

/// The words of the start function of a session: its text, or what its tool printed. Nothing when that failed.
pub fn at_start(function: &Function, input: &[u8]) -> Option<Vec<u8>> {
    if let Some(place) = &function.text {
        return std::fs::read(OsStr::from_bytes(place)).ok();
    }
    let done = capture(function, &plan::fill(function, &[]), Some(input), false, ITS_OWN)?;
    (done.exit == Exit::Code(0) && done.error.is_empty()).then_some(done.output)
}

/// The shorter text for a command that already ran and printed `output`, or nothing when the original has to stay.
pub fn afterwards(function: &Function, words: &[&[u8]], output: &[u8]) -> Option<Vec<u8>> {
    let since = Instant::now();
    let end = since + LONGEST_AFTER;
    let left = || end.saturating_duration_since(Instant::now());
    let call = plan::fill(function, words);
    let done = match function.way {
        Way::Session | Way::Question | Way::Start | Way::Paste => return None,
        Way::Instead => capture(function, &call, None, false, left()),
        Way::Filter | Way::Line if !plan::fits(function, output) => return None,
        Way::Filter | Way::Line => {
            let file = plan::file(function, words);
            if let Some(file) = file {
                let bytes = std::fs::read(OsStr::from_bytes(file)).ok()?;
                (bytes.trim_ascii() == output.trim_ascii()).then_some(())?;
            }
            capture(function, &call, file.is_none().then_some(output), false, left())
        }
    };
    let made = done.as_ref().map(|done| done.output.trim_ascii_end().len());
    let judged = done.ok_or(End::Failed).and_then(|done| {
        let Exit::Code(code) = done.exit else { return Err(End::Failed) };
        let worked = code == 0 || function.way == Way::Instead && function.exits.contains(&code);
        let text = done.output.trim_ascii_end();
        if !worked || !done.error.is_empty() || text.is_empty() || std::str::from_utf8(text).is_err() {
            Err(End::Failed)
        } else if !is_smaller(function, text, output) {
            Err(End::Same)
        } else if !comes_back(function, text, output, left()) {
            Err(End::Failed)
        } else {
            Ok(text.to_vec())
        }
    });
    counted(function, since, output.len(), made, judged)
}

/// Puts one call into the ledger, where the size of the original and of what is given are both known.
fn counted(
    function: &Function,
    since: Instant,
    before: usize,
    made: Option<usize>,
    judged: Result<Vec<u8>, End>,
) -> Option<Vec<u8>> {
    let (end, after) = match &judged {
        Ok(short) => (End::Shorter, short.len()),
        Err(end) => (*end, before),
    };
    let longer = made.filter(|made| end == End::Same && *made > before);
    ledger::note(&function.id, end, [Some(before), Some(after), longer], Some(since));
    judged.ok()
}

/// Fewer bytes, or as many when a way back proves that nothing is lost: names beside each other have as many bytes as
/// names below each other, and fewer tokens.
fn is_smaller(function: &Function, short: &[u8], original: &[u8]) -> bool {
    let most = original.len() + usize::from(function.back.is_some());
    short.len() < most && short != original
}

/// Whether the way back makes the original from the short text alone. A function without one never promised that.
fn comes_back(function: &Function, short: &[u8], original: &[u8], most: Duration) -> bool {
    let Some((same, call)) = &function.back else { return true };
    capture(function, call, Some(short), false, most)
        .is_some_and(|done| done.exit == Exit::Code(0) && done.error.is_empty() && same.holds(original, &done.output))
}

/// The same for a text that is handed over: where bytes are compared, the white space at the end counts too.
fn comes_back_whole(function: &Function, short: &[u8], original: &[u8]) -> bool {
    let Some((plan::Same::Bytes, call)) = &function.back else {
        return comes_back(function, short, original, ITS_OWN);
    };
    capture(function, call, Some(short), false, ITS_OWN)
        .is_some_and(|done| done.exit == Exit::Code(0) && done.error.is_empty() && done.output == original)
}

/// What the tool made of a text that a person hands over, or nothing when the text has to stay as it is.
pub fn handed_over(function: &Function, text: &[u8]) -> Option<Vec<u8>> {
    let since = Instant::now();
    let done = capture(function, &plan::fill(function, &[]), Some(text), false, ITS_OWN);
    let made = done.as_ref().map(|done| done.output.len());
    let judged = done.ok_or(End::Failed).and_then(|done| {
        let worked = done.exit == Exit::Code(0) && done.error.is_empty() && !done.output.trim_ascii().is_empty();
        if !worked {
            Err(End::Failed)
        } else if done.output.len() >= text.len() {
            Err(End::Same)
        } else if !comes_back_whole(function, &done.output, text) {
            Err(End::Failed)
        } else {
            Ok(done.output)
        }
    });
    counted(function, since, text.len(), made, judged)
}

fn instead(function: &Function, words: &[&[u8]]) {
    if !reads_nothing(0) {
        return;
    }
    let since = Instant::now();
    let done = capture(function, &plan::fill(function, words), None, same_place(1, 2), ITS_OWN);
    if let Some(done) = done
        && let Exit::Code(code) = done.exit
        && function.exits.contains(&code)
    {
        write_all(1, &done.output);
        write_all(2, &done.error);
        ledger::note(&function.id, End::Given, [None, Some(done.output.len()), None], Some(since));
        leave(code)
    }
    ledger::note(&function.id, End::Failed, [None; 3], Some(since));
}

fn filter(function: &Function, words: &[&[u8]]) {
    let together = same_place(1, 2);
    if together && !matches!(function.output, Some((plan::Kind::Json, ..))) {
        return;
    }
    let most = function.output.map_or(0, |(_, _, most)| most as usize);
    let (reader, writer) = pipe();
    let mut watch = Watch::start();
    watch.child = spawn(words, &watch, &[], None, writer, if together { writer } else { 2 });
    close(writer);

    let end = Instant::now() + LONGEST_HOLD;
    let mut held = Vec::new();
    let mut open = true;
    while open && held.len() <= most && Instant::now() < end {
        if watch.wait([reader, -1], Some(end))[0] {
            open = read_some(reader, &mut held);
        }
    }
    if open {
        while open {
            write_all(1, &held);
            held.clear();
            if watch.wait([reader, -1], None)[0] {
                open = read_some(reader, &mut held);
            }
        }
        write_all(1, &held);
        watch.finish().pass_on()
    }
    let exit = watch.finish();
    drop(watch);
    if exit == Exit::Code(0) && plan::fits(function, &held) {
        let since = Instant::now();
        let by_path = plan::file(function, words).is_some();
        let done = capture(function, &plan::fill(function, words), (!by_path).then_some(&held), false, ITS_OWN);
        let made = done.as_ref().map(|done| done.output.len());
        let judged = done.ok_or(End::Failed).and_then(|done| {
            if done.exit != Exit::Code(0) || !done.error.is_empty() || done.output.is_empty() {
                Err(End::Failed)
            } else if !is_smaller(function, &done.output, &held) {
                Err(End::Same)
            } else if !comes_back(function, &done.output, &held, ITS_OWN) {
                Err(End::Failed)
            } else {
                Ok(done.output)
            }
        });
        write_all(1, judged.as_ref().unwrap_or(&held));
        if counted(function, since, held.len(), made, judged).is_some() {
            leave(0)
        }
        exit.pass_on()
    }
    write_all(1, &held);
    exit.pass_on()
}

struct Done {
    exit: Exit,
    output: Vec<u8>,
    error: Vec<u8>,
}

/// Runs the tool and holds everything back. Gives nothing when it was slower than its own limit or `most`, or printed
/// too much.
fn capture(
    function: &Function,
    call: &[Vec<u8>],
    input: Option<&[u8]>,
    together: bool,
    most: Duration,
) -> Option<Done> {
    held(call, &function.env, Duration::from_millis(function.wait_ms).min(most), input, together)
}

/// What a program printed, or the reason why there is nothing. `most` is the longest time that it gets.
pub fn result(words: &[Vec<u8>], input: Option<&[u8]>, most: Duration) -> Result<Vec<u8>, String> {
    let done = held(words, &[], most, input, false).ok_or("it took too long")?;
    if done.exit == Exit::Code(0) {
        return Ok(done.output);
    }
    let error = String::from_utf8_lossy(&done.error);
    Err(error.lines().rfind(|line| !line.trim().is_empty()).unwrap_or("it failed and said nothing").trim().into())
}

fn held(
    call: &[Vec<u8>],
    env: &[(Vec<u8>, Vec<u8>)],
    most: Duration,
    input: Option<&[u8]>,
    together: bool,
) -> Option<Done> {
    let words: Vec<&[u8]> = call.iter().map(Vec::as_slice).collect();
    let stdin = match input {
        Some(bytes) => memory_file(bytes)?,
        None => open_null(),
    };
    let (out_reader, out_writer) = pipe();
    let (error_reader, error_writer) = pipe();
    let mut watch = Watch::start();
    let error_place = if together { out_writer } else { error_writer };
    watch.child = spawn(&words, &watch, env, Some(stdin), out_writer, error_place);
    for fd in [stdin, out_writer, error_writer] {
        close(fd);
    }

    let end = Instant::now() + most;
    let (mut output, mut error) = (Vec::new(), Vec::new());
    let mut open = [out_reader, error_reader];
    let in_time = loop {
        if open == [-1, -1] {
            break watch.ended_before(end);
        }
        if Instant::now() >= end || output.len() + error.len() > MOST_HELD {
            break false;
        }
        let ready = watch.wait(open, Some(end));
        if ready[0] && !read_some(out_reader, &mut output) {
            open[0] = -1;
        }
        if ready[1] && !read_some(error_reader, &mut error) {
            open[1] = -1;
        }
    };
    close(out_reader);
    close(error_reader);
    if !in_time {
        unsafe { libc::kill(watch.child, libc::SIGKILL) };
    }
    let exit = watch.finish();
    if let Some(signal) = watch.sent {
        Exit::Signal(signal).pass_on()
    }
    in_time.then_some(Done { exit, output, error })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Exit {
    Code(u8),
    Signal(i32),
}

impl Exit {
    fn pass_on(self) -> ! {
        match self {
            Exit::Code(code) => leave(code),
            Exit::Signal(signal) => {
                unsafe {
                    let none = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
                    libc::setrlimit(libc::RLIMIT_CORE, &none);
                    libc::signal(signal, libc::SIG_DFL);
                    let mut only: libc::sigset_t = std::mem::zeroed();
                    libc::sigemptyset(&mut only);
                    libc::sigaddset(&mut only, signal);
                    libc::sigprocmask(libc::SIG_UNBLOCK, &only, std::ptr::null_mut());
                    libc::kill(libc::getpid(), signal);
                }
                leave(128u8.wrapping_add(signal as u8))
            }
        }
    }
}

/// Hands signals that somebody sends to the wrapper on to the program that it started.
struct Watch {
    signals: RawFd,
    before: libc::sigset_t,
    sent: Option<i32>,
    child: libc::pid_t,
}

impl Watch {
    fn start() -> Watch {
        unsafe {
            let mut wanted: libc::sigset_t = std::mem::zeroed();
            let mut before: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut wanted);
            for signal in FORWARDED {
                libc::sigaddset(&mut wanted, signal);
            }
            libc::sigprocmask(libc::SIG_BLOCK, &wanted, &mut before);
            let signals = libc::signalfd(-1, &wanted, libc::SFD_CLOEXEC | libc::SFD_NONBLOCK);
            Watch { signals, before, sent: None, child: 0 }
        }
    }

    /// Waits for one of two files, a signal or the end of the time, and says which file can be read.
    fn wait(&mut self, files: [RawFd; 2], end: Option<Instant>) -> [bool; 2] {
        let wanted = |fd| libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        let mut all = [wanted(files[0]), wanted(files[1]), wanted(self.signals)];
        let most = end.map_or(-1, |end| {
            let left = end.saturating_duration_since(Instant::now());
            i32::try_from(left.as_micros().div_ceil(1000)).unwrap_or(i32::MAX)
        });
        if unsafe { libc::poll(all.as_mut_ptr(), 3, most) } <= 0 {
            return [false; 2];
        }
        if all[2].revents != 0 {
            self.hand_on();
        }
        [all[0].revents != 0, all[1].revents != 0]
    }

    /// A signal from the terminal already reached the program, because both are in one group.
    fn hand_on(&mut self) {
        unsafe {
            let mut news: libc::signalfd_siginfo = std::mem::zeroed();
            let size = size_of::<libc::signalfd_siginfo>();
            while libc::read(self.signals, (&raw mut news).cast(), size) == size as isize {
                let signal = news.ssi_signo as i32;
                self.sent = Some(signal);
                if news.ssi_code != libc::SI_KERNEL {
                    libc::kill(self.child, signal);
                }
            }
        }
    }

    fn ended_before(&mut self, end: Instant) -> bool {
        let about = unsafe { libc::syscall(libc::SYS_pidfd_open, self.child, 0) } as RawFd;
        let mut ended = false;
        while !ended && about >= 0 && Instant::now() < end {
            ended = self.wait([about, -1], Some(end))[0];
        }
        close(about);
        ended
    }

    fn finish(&mut self) -> Exit {
        self.ended_before(Instant::now() + Duration::from_secs(60 * 60 * 24 * 365));
        let mut status = 0;
        unsafe { libc::waitpid(self.child, &mut status, 0) };
        if libc::WIFSIGNALED(status) {
            Exit::Signal(libc::WTERMSIG(status))
        } else {
            Exit::Code(libc::WEXITSTATUS(status) as u8)
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        unsafe { libc::sigprocmask(libc::SIG_SETMASK, &self.before, std::ptr::null_mut()) };
        close(self.signals);
    }
}

fn spawn(
    words: &[&[u8]],
    watch: &Watch,
    env: &[(Vec<u8>, Vec<u8>)],
    stdin: Option<RawFd>,
    stdout: RawFd,
    stderr: RawFd,
) -> libc::pid_t {
    let start = Start::new(words, env);
    unsafe {
        let parent = libc::getpid();
        let child = libc::fork();
        if child != 0 {
            return child;
        }
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
        if libc::getppid() != parent {
            libc::_exit(127);
        }
        libc::sigprocmask(libc::SIG_SETMASK, &watch.before, std::ptr::null_mut());
        if stderr != 2 {
            libc::dup2(stderr, 2);
        }
        libc::dup2(stdout, 1);
        if let Some(stdin) = stdin {
            libc::dup2(stdin, 0);
        }
    }
    start.go()
}

/// Becomes the command. The process number, the open files, the signals and the order of output stay as they are.
pub fn become_command(words: &[&[u8]]) -> ! {
    Start::new(words, &[]).go()
}

struct Start {
    name: Vec<u8>,
    path: Option<CString>,
    words: Vec<CString>,
    env: Vec<CString>,
}

impl Start {
    fn new(words: &[&[u8]], more: &[(Vec<u8>, Vec<u8>)]) -> Start {
        let text = |bytes: &[u8]| CString::new(bytes).unwrap_or_default();
        let name = words.first().map_or_else(Vec::new, |w| w.to_vec());
        let path = find(&name);
        let mut env: Vec<CString> = Vec::new();
        for (key, value) in std::env::vars_os() {
            if more.iter().any(|(k, _)| k == key.as_bytes()) {
                continue;
            }
            let value = match &path {
                Some(path) if key == "_" => path.clone(),
                _ => value.as_bytes().to_vec(),
            };
            env.push(text(&[key.as_bytes(), b"=", &value].concat()));
        }
        env.extend(more.iter().map(|(k, v)| text(&[k, b"=".as_slice(), v].concat())));
        Start { path: path.as_deref().map(text), words: words.iter().map(|w| text(w)).collect(), env, name }
    }

    fn go(self) -> ! {
        let list = |all: &[CString]| {
            all.iter().map(|w| w.as_ptr()).chain([std::ptr::null()]).collect::<Vec<*const libc::c_char>>()
        };
        let mut why = libc::ENOENT;
        if let Some(path) = &self.path {
            let (words, env) = (list(&self.words), list(&self.env));
            unsafe { libc::execve(path.as_ptr(), words.as_ptr(), env.as_ptr()) };
            why = std::io::Error::last_os_error().raw_os_error().unwrap_or(why);
            if why == libc::ENOEXEC {
                let shell = [c"/bin/sh".as_ptr(), path.as_ptr()];
                let words: Vec<_> = shell.into_iter().chain(words.into_iter().skip(1)).collect();
                unsafe { libc::execve(c"/bin/sh".as_ptr(), words.as_ptr(), env.as_ptr()) };
            }
        }
        let (text, code): (&[u8], u8) = match why {
            libc::ENOENT => (b": command not found\n", 127),
            libc::E2BIG => (b": Argument list too long\n", 126),
            _ => (b": Permission denied\n", 126),
        };
        write_all(2, &[&self.name, text].concat());
        leave(code)
    }
}

/// Finds a program the way a shell does.
pub fn find(name: &[u8]) -> Option<Vec<u8>> {
    if name.is_empty() {
        return None;
    }
    if name.contains(&b'/') {
        return Some(name.to_vec());
    }
    let folders = std::env::var_os("PATH")?;
    let mut blocked = None;
    for folder in folders.as_bytes().split(|b| *b == b':') {
        let folder: &[u8] = if folder.is_empty() { b"." } else { folder };
        let path = [folder, b"/", name].concat();
        let Ok(about) = std::fs::metadata(OsStr::from_bytes(&path)) else { continue };
        if !about.is_file() {
            continue;
        }
        let name = CString::new(path.clone()).ok()?;
        if unsafe { libc::access(name.as_ptr(), libc::X_OK) } == 0 {
            return Some(path);
        }
        blocked.get_or_insert(path);
    }
    blocked
}

fn pipe() -> (RawFd, RawFd) {
    let mut ends = [0; 2];
    if unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
        leave(126);
    }
    (ends[0], ends[1])
}

fn memory_file(bytes: &[u8]) -> Option<RawFd> {
    let fd = unsafe { libc::memfd_create(c"input".as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    write_all(fd, bytes);
    unsafe { libc::lseek(fd, 0, libc::SEEK_SET) };
    Some(fd)
}

fn open_null() -> RawFd {
    unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) }
}

fn close(fd: RawFd) {
    unsafe { libc::close(fd) };
}

fn read_some(fd: RawFd, into: &mut Vec<u8>) -> bool {
    into.reserve(64 << 10);
    let got = unsafe { libc::read(fd, into.as_mut_ptr().add(into.len()).cast(), 64 << 10) };
    if got > 0 {
        unsafe { into.set_len(into.len() + got as usize) };
    }
    got > 0 || (got < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted)
}

/// Writes everything. When nobody reads any more, the process ends as the original would.
pub fn write_all(fd: RawFd, mut bytes: &[u8]) {
    while !bytes.is_empty() {
        let wrote = unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) };
        if wrote > 0 {
            bytes = &bytes[wrote as usize..];
            continue;
        }
        match std::io::Error::last_os_error().raw_os_error() {
            Some(libc::EINTR) => {}
            Some(libc::EAGAIN) => {
                let mut one = libc::pollfd { fd, events: libc::POLLOUT, revents: 0 };
                unsafe { libc::poll(&mut one, 1, -1) };
            }
            _ => return,
        }
    }
}

fn about(fd: RawFd) -> Option<libc::stat> {
    unsafe {
        let mut about: libc::stat = std::mem::zeroed();
        (libc::fstat(fd, &mut about) == 0).then_some(about)
    }
}

fn same_place(a: RawFd, b: RawFd) -> bool {
    match (about(a), about(b)) {
        (Some(a), Some(b)) => a.st_dev == b.st_dev && a.st_ino == b.st_ino,
        _ => false,
    }
}

fn reads_nothing(fd: RawFd) -> bool {
    about(fd).is_none_or(|a| a.st_mode & libc::S_IFMT == libc::S_IFCHR && a.st_rdev == libc::makedev(1, 3))
}

/// The user and the group of this process, as a container wants them.
pub fn user() -> String {
    unsafe { format!("{}:{}", libc::getuid(), libc::getgid()) }
}

pub fn is_terminal(fd: RawFd) -> bool {
    unsafe { libc::isatty(fd) == 1 }
}

/// Ends the process without running anything else.
pub fn leave(code: u8) -> ! {
    unsafe { libc::_exit(i32::from(code)) }
}
