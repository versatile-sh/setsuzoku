//! An empty home, and small invented tools made of shell scripts.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

/// The program under test: the one that cargo built, or the file that `PROGRAM_UNDER_TEST` names at build time.
pub const PROGRAM: &str = match option_env!("PROGRAM_UNDER_TEST") {
    Some(file) => file,
    None => env!(concat!("CARGO_BIN_EXE_", env!("CARGO_PKG_NAME"))),
};
pub const NAME: &str = env!("CARGO_PKG_NAME");
pub const NOTHING: &[u8] = b"";

pub struct Home {
    pub root: PathBuf,
}

/// One invented tool with one function.
pub struct Tool<'a> {
    pub name: &'a str,
    pub script: &'a str,
    pub entry: &'a str,
}

static COUNT: AtomicU32 = AtomicU32::new(0);

impl Home {
    pub fn new() -> Home {
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ats-test-{}-{number}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["bin", "work", "home/.claude", "units"] {
            std::fs::create_dir_all(root.join(folder)).unwrap();
        }
        Home { root }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.join(name)
    }

    pub fn write(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// Puts a shell script on the search path.
    pub fn command(&self, name: &str, script: &str) -> PathBuf {
        self.program(name, &format!("#!/bin/sh\n{script}\n"))
    }

    /// Another process writes the file. What another test starts at that moment would inherit an open file of this one,
    /// and Linux refuses to run a file that somebody can still write.
    pub fn program(&self, name: &str, words: &str) -> PathBuf {
        let path = self.path(&format!("bin/{name}"));
        let mut writer = Command::new("/bin/sh");
        writer.args(["-c", "printf %s \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", words, text(&path)]);
        assert!(writer.status().unwrap().success(), "{name} is not written");
        path
    }

    pub fn start(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut command = Command::new(program);
        let path = format!("{}:/usr/bin:/bin", self.path("bin").display());
        command.env_clear().env("PATH", path).env("LC_ALL", "C").env("HOME", self.path("home"));
        command.env(format!("{}_HOME", NAME.to_uppercase()), self.path("store")).current_dir(self.path("work"));
        command.stdin(Stdio::null());
        command
    }

    pub fn ask(&self, words: &[&str]) -> Output {
        self.start(PROGRAM).args(words).output().unwrap()
    }

    /// Runs a command of this program that has to work.
    pub fn say(&self, words: &[&str]) -> String {
        let done = self.ask(words);
        assert!(done.status.success(), "{words:?}: {}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    }

    /// Runs a command of this program that has to be refused.
    pub fn refused(&self, words: &[&str]) -> String {
        let done = self.ask(words);
        assert_eq!(done.status.code(), Some(1), "{words:?}: {}", String::from_utf8_lossy(&done.stdout));
        assert!(done.stdout.is_empty());
        String::from_utf8(done.stderr).unwrap()
    }

    pub fn run(&self, words: &[&str]) -> Output {
        self.start(PROGRAM).args(["run", "--"]).args(words).output().unwrap()
    }

    pub fn direct(&self, words: &[&str]) -> Output {
        self.start("/bin/sh").args(["-c", "exec \"$@\"", "sh"]).args(words).output().unwrap()
    }

    pub fn manifest(&self, tool: &Tool, version: &str) -> (PathBuf, PathBuf) {
        let script = self.write(&format!("units/{}-{version}", tool.name), format!("#!/bin/sh\n{}\n", tool.script));
        let text = format!(
            "unit = \"{name}\"\nversion = \"{version}\"\nlicence = \"MIT\"\nhome = \"https://example.invalid\"\n\
             files = [\"tool\"]\n[source]\nkind = \"file\"\nurl = \"https://example.invalid/tool\"\nhash = \"{hash}\"\n\
             [[function]]\nname = \"f\"\nwhat = \"an invented function\"\ncategory = \"Code\"\n{entry}\n",
            name = tool.name,
            hash = sum(&std::fs::read(&script).unwrap()),
            entry = tool.entry,
        );
        (self.write(&format!("units/{}-{version}.toml", tool.name), text), script)
    }

    pub fn install(&self, tool: &Tool, version: &str) -> String {
        let (manifest, script) = self.manifest(tool, version);
        self.say(&["unit", "add", text(&manifest), "--from", text(&script)])
    }

    /// Installs an invented tool and switches its function on.
    pub fn with(tool: &Tool) -> Home {
        let home = Home::new();
        home.install(tool, "1.0");
        home.say(&["switch", &format!("{}.f", tool.name), "on"]);
        home
    }

    /// An invented table with one line for each function.
    pub fn table(&self, name: &str, switches: &[(&Tool, &str, bool, &str)]) -> PathBuf {
        let mut lines =
            format!("choice-table\t1\nversion\t{name}\nkind\tinvented\nfrom\ta test\nrecorded\t-\nwhole\t-\n");
        for (tool, version, on, why) in switches {
            let (_, script) = self.manifest(tool, version);
            let hash = sum(&std::fs::read(script).unwrap());
            let state = if *on { "on" } else { "off" };
            lines +=
                &format!("switch\t{}.f\tCode\t{version}\t{hash}\t{state}\tinvented\t0\tunsaid\t{why}\n", tool.name);
        }
        self.write(&format!("{name}.tsv"), format!("{lines}end\t{}\n", switches.len()))
    }

    pub fn hook(&self, which: &str, input: &str) -> String {
        let mut child =
            self.start(PROGRAM).args(["hook", which]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let done = child.wait_with_output().unwrap();
        assert_eq!(done.status.code(), Some(0));
        String::from_utf8(done.stdout).unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

pub fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

pub fn sum(bytes: &[u8]) -> String {
    let mut child = Command::new("sha256sum").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let done = child.wait_with_output().unwrap();
    String::from_utf8(done.stdout).unwrap()[..64].to_string()
}

/// Checks that two runs gave the same bytes, the same errors and the same end.
pub fn same(a: &Output, b: &Output, about: &str) {
    assert_eq!(a.status, b.status, "{about}");
    assert!(a.stdout == b.stdout, "{about}: {} and {} bytes", a.stdout.len(), b.stdout.len());
    assert_eq!(String::from_utf8_lossy(&a.stderr), String::from_utf8_lossy(&b.stderr), "{about}");
}
