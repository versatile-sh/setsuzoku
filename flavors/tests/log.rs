use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_log"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut to = child.stdin.take().expect("a pipe");
    let input = input.to_string();
    let writer = std::thread::spawn(move || to.write_all(input.as_bytes()));
    let done = child.wait_with_output().expect("the program ends");
    writer.join().expect("no panic").ok();
    done
}

fn text(done: Output) -> String {
    assert!(done.status.success());
    String::from_utf8(done.stdout).expect("text")
}

fn body(short: &str) -> Vec<&str> {
    short.lines().skip_while(|line| *line != "--").skip(1).collect()
}

/// Asks for a shorter text, and for the same bytes after the way back.
fn shorter(input: &str) -> String {
    let done = run(&[], input);
    assert!(done.stderr.is_empty(), "{}\n{input}", String::from_utf8_lossy(&done.stderr));
    let short = text(done);
    assert!(short.len() < input.len());
    assert_eq!(text(run(&["--back"], &short)), input);
    short
}

fn repeated(line: impl Fn(usize) -> String) -> String {
    (0..30).map(|at| line(at) + "\n").collect()
}

#[test]
fn a_time_is_written_once_and_then_only_what_is_new_of_it() {
    let input = "2026-01-02T03:04:05.123Z checking out the project\n".repeat(6)
        + "2026-01-02T03:04:05.456Z compiling\n2026-01-02T03:04:06.456Z linking\n2026-01-02T03:04:06.456Z done\n";
    let short = shorter(&input);
    let lines = body(&short);
    assert_eq!(lines[0], "=2026-01-02T03:04:05.123Z checking out the project");
    assert_eq!(lines[6..], [".456 compiling", "03:04:06.456 linking", "done"]);
}

#[test]
fn a_new_day_and_a_new_start_are_written_in_full() {
    let mut input = repeated(|at| format!("2026-01-02 03:04:05,1{:02} INFO step {at}", at / 10));
    input += "2026-01-03 03:04:05,100 INFO next day\nworker-2 | 2026-01-03 03:04:05,100 INFO other start\n";
    let short = shorter(&input);
    assert!(short.contains("\n=2026-01-03 03:04:05,100 INFO next day\n=worker-2 | 2026-01-03 03:04:05,100 INFO other"));
}

#[test]
fn a_common_start_gets_a_name_that_is_explained() {
    let input =
        repeated(|at| format!("[10:20:30] [Server thread/INFO] [net.example.Registry/]: loaded item {}", at * 7));
    let short = shorter(&input);
    assert!(short.contains("\n~1 = [Server thread/INFO] [net.example.Registry/]: loaded item \n"), "{short}");
    assert!(short.ends_with("\n~1 203\n"), "{short}");
}

#[test]
fn a_line_without_a_time_is_marked() {
    let input = repeated(|_| "2026-01-02 03:04:05 ERROR it broke\n    at com.example.Main.run(Main.java:12)".into());
    assert!(shorter(&input).contains("| "));
}

#[test]
fn lines_that_look_like_the_short_form_come_back() {
    let odd = [
        "=",
        "|",
        "~1 x",
        "~",
        "--",
        ".5 x",
        ".5",
        "12:34:56 x",
        "12:34:56",
        "=x",
        "|x",
        "~1",
        " x",
        "",
        "\tx",
        "~99 y",
        "- x",
        "| x",
        "2026-01-02 03:04:05 x",
        "é",
        "\r",
        "x\r",
        "Z",
        "] x",
        ": x",
    ];
    for time in ["2026-01-02T03:04:05Z", "[03:04:05]", "2026-01-02 03:04:05.123456", "03:04:05,1 |"] {
        for gap in [" ", "", "  "] {
            for other in odd {
                let input = repeated(|at| match at % 4 {
                    0 => format!("{time}{gap}{other}"),
                    1 => other.to_string(),
                    _ => format!("{time} the same words in each of these lines"),
                });
                shorter(&input);
                shorter(input.trim_end());
            }
        }
    }
}

#[test]
fn dates_of_many_programs_are_known() {
    let times = [
        "2026/01/02 03:04:05",
        "Jan  2 03:04:05",
        "[Sun Dec 04 04:47:44 2005]",
        "[02/Jan/2026:03:04:05 +0000]",
        "17/06/09 20:10:40",
        "01-02 03:04:05.123",
        "bot  | [2025-12-26 06:21:32 (+00)]",
        "job\tstep\t2026-01-02T03:04:05.1234567Z",
        "2026-01-02T03:04:05+02:00",
        "3:04:05 PM",
    ];
    for time in times {
        let short = shorter(&repeated(|at| format!("{time} {at} words")));
        assert_eq!(body(&short)[1], "1 words", "{time}");
    }
}

#[test]
fn four_numbers_with_colons_hold_no_time() {
    for time in ["20171223-22:15:35:11", "20171223-22:15:35:606", "00:11:22:33:44:55"] {
        let input = repeated(|at| format!("{time}|step {at}"));
        let done = run(&[], &input);
        assert!(String::from_utf8_lossy(&done.stderr).contains("too few of its lines have a time"), "{time}");
        assert_eq!(text(done), input);
    }
    let input = repeated(|at| format!("app.log:03:04:05 step {at}"));
    assert_eq!(body(&shorter(&input))[1], "step 1");
}

#[test]
fn milliseconds_are_enough_when_asked_for() {
    let input = repeated(|at| format!("2026-01-02T03:04:05.12345{:02}Z step {at}", at));
    let short = text(run(&["--milliseconds"], &input));
    assert_eq!(body(&short)[..2], ["=2026-01-02T03:04:05.123Z step 0", "step 1"]);
    let back = text(run(&["--back"], &short));
    assert_eq!(back, repeated(|at| format!("2026-01-02T03:04:05.123Z step {at}")));
}

#[test]
fn what_is_no_log_stays_as_it_was() {
    for input in ["", "\n", "a\nb\nc\n", "03:04:05 one\n03:04:06 two\n", "{\"a\": 1}\n", "é\u{1F600}\n"] {
        let done = run(&[], input);
        assert!(!done.stderr.is_empty());
        assert_eq!(text(done), input);
    }
}

#[test]
fn random_lines_come_back() {
    let pieces = [
        "2026-01-02",
        "T",
        " ",
        "03:04:05",
        "03:04:06",
        ".123",
        ",9",
        "Z",
        "+0200",
        "] ",
        "[",
        "=",
        "|",
        "~1",
        "~2 = ",
        "--",
        ": ",
        "INFO ",
        "[main/INFO] net.example: ",
        "é",
        "\t",
        "\n",
        "\n",
        "\n03:04:05 ",
        "\n03:04:05.123 ",
        "\n2026-01-02 03:04:05 ",
        "4",
        "Jan 2 ",
        "\r\n",
    ];
    let mut seed = 7_u64;
    let mut next = |most: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % most as u64) as usize
    };
    let mut shorter = 0;
    for _ in 0..1500 {
        let start = ["\n2026-01-02T03:04:05.123Z ", "\n[03:04:05] ", "\n2026-01-02 03:04:05,1 - "][next(3)];
        let input: String =
            (0..20 + next(400)).map(|_| if next(3) > 0 { start } else { pieces[next(pieces.len())] }).collect();
        let done = run(&[], &input);
        let said = String::from_utf8_lossy(&done.stderr).into_owned();
        assert!(
            !said.contains("internal") && !said.contains("difference") && !said.contains("explained"),
            "{said}\n{input:?}"
        );
        let short = text(done);
        if said.is_empty() {
            shorter += 1;
            assert_eq!(text(run(&["--back"], &short)), input);
        }
    }
    assert!(shorter > 300, "{shorter}");
}
