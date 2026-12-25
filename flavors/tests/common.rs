#![allow(dead_code)]

use std::io::Write;
use std::process::{Command, Output, Stdio};

pub fn run(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_flavors"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let mut to = child.stdin.take().expect("a pipe");
    let input = input.to_vec();
    let writer = std::thread::spawn(move || to.write_all(&input));
    let done = child.wait_with_output().expect("the program ends");
    writer.join().expect("no panic").ok();
    done
}

pub fn shortened(args: &[&str], input: &str) -> String {
    let done = run(args, input.as_bytes());
    assert!(done.stderr.is_empty(), "{}\n{input}", String::from_utf8_lossy(&done.stderr));
    assert!(done.status.success());
    String::from_utf8(done.stdout).expect("text")
}

pub fn unchanged(args: &[&str], input: &[u8]) -> String {
    let done = run(args, input);
    assert!(done.status.success(), "{:?}", String::from_utf8_lossy(input));
    assert!(done.stdout == input, "not unchanged: {:?}", String::from_utf8_lossy(input));
    let said = String::from_utf8_lossy(&done.stderr).into_owned();
    assert!(said.starts_with("flavors: input unchanged: "), "{said}");
    said
}
