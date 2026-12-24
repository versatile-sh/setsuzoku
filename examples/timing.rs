//! Starts commands in turn, many times, and prints how long each takes and how much memory it needs.
//! Usage: `timing ROUNDS NAME PROGRAM WORD... --- NAME PROGRAM WORD...`. The first command is the one to compare with.

use std::ffi::CString;
use std::time::Instant;

struct Job {
    name: String,
    words: Vec<CString>,
    wall: Vec<f64>,
    more: Vec<f64>,
    cpu: Vec<f64>,
    memory: i64,
    output: i64,
    exit: i32,
}

fn memory_file() -> i32 {
    unsafe { libc::memfd_create(c"out".as_ptr(), 0) }
}

fn once(job: &mut Job, nothing: i32, out: i32, error: i32) -> f64 {
    let mut list: Vec<_> = job.words.iter().map(|w| w.as_ptr()).collect();
    list.push(std::ptr::null());
    unsafe {
        for fd in [out, error] {
            libc::ftruncate(fd, 0);
            libc::lseek(fd, 0, libc::SEEK_SET);
        }
        let begun = Instant::now();
        let child = libc::fork();
        if child == 0 {
            libc::dup2(nothing, 0);
            libc::dup2(out, 1);
            libc::dup2(error, 2);
            libc::execvp(list[0], list.as_ptr());
            libc::_exit(127);
        }
        let mut status = 0;
        let mut used: libc::rusage = std::mem::zeroed();
        libc::wait4(child, &mut status, 0, &mut used);
        let wall = begun.elapsed().as_secs_f64() * 1000.0;
        let milli = |t: libc::timeval| t.tv_sec as f64 * 1000.0 + t.tv_usec as f64 / 1000.0;
        job.cpu.push(milli(used.ru_utime) + milli(used.ru_stime));
        job.memory = job.memory.max(used.ru_maxrss);
        job.output = libc::lseek(out, 0, libc::SEEK_END);
        job.exit = if libc::WIFEXITED(status) { libc::WEXITSTATUS(status) } else { -libc::WTERMSIG(status) };
        job.wall.push(wall);
        wall
    }
}

fn part(all: &[f64], share: f64) -> f64 {
    let mut all = all.to_vec();
    all.sort_by(f64::total_cmp);
    all[((all.len() - 1) as f64 * share).round() as usize]
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let rounds: usize = words[0].parse().expect("the number of rounds comes first");
    let mut jobs: Vec<Job> = words[1..]
        .split(|w| w == "---")
        .map(|w| Job {
            name: w[0].clone(),
            words: w[1..].iter().map(|w| CString::new(w.as_str()).unwrap()).collect(),
            wall: Vec::new(),
            more: Vec::new(),
            cpu: Vec::new(),
            memory: 0,
            output: 0,
            exit: 0,
        })
        .collect();
    let nothing = unsafe { libc::open(c"/dev/null".as_ptr(), libc::O_RDONLY) };
    let (out, error) = (memory_file(), memory_file());
    let load =
        || std::fs::read_to_string("/proc/loadavg").unwrap_or_default().split(' ').next().unwrap_or("?").to_string();
    let before = load();
    let count = jobs.len();
    for round in 0..rounds {
        let mut walls = vec![0.0; count];
        for step in 0..count {
            let place =
                if round % 2 == 0 { (step + round / 2) % count } else { (2 * count - 1 - step + round / 2) % count };
            walls[place] = once(&mut jobs[place], nothing, out, error);
        }
        for (job, wall) in jobs.iter_mut().zip(&walls) {
            job.more.push(wall - walls[0]);
        }
    }
    println!("rounds {rounds}, load {before} before and {} after", load());
    println!(
        "name\tms median\tms p95\tms least\tadded median\tadded p95\tcpu ms median\tmemory MB\toutput bytes\texit"
    );
    for j in &jobs {
        println!(
            "{}\t{:.2}\t{:.2}\t{:.2}\t{:+.2}\t{:+.2}\t{:.2}\t{:.1}\t{}\t{}",
            j.name,
            part(&j.wall, 0.5),
            part(&j.wall, 0.95),
            part(&j.wall, 0.0),
            part(&j.more, 0.5),
            part(&j.more, 0.95),
            part(&j.cpu, 0.5),
            j.memory as f64 / 1024.0,
            j.output,
            j.exit
        );
    }
}
