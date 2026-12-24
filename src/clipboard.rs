//! Reads and writes the clipboard with the program that the computer has for it.

use crate::run;
use crate::text::{NAME, Result};
use std::io::Write;
use std::process::{Command, Stdio};

/// The programs that read and write one kind of clipboard. The variable, if any, says that this clipboard is there.
struct Board {
    needs: Option<&'static str>,
    read: &'static [&'static str],
    write: &'static [&'static str],
}

const FROM_WINDOWS: &str =
    "[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); [Console]::Out.Write((Get-Clipboard -Raw))";
const TO_WINDOWS: &str =
    "[Console]::InputEncoding = [Text.UTF8Encoding]::new($false); Set-Clipboard -Value ([Console]::In.ReadToEnd())";

const ALL: [Board; 4] = [
    Board {
        needs: Some("WAYLAND_DISPLAY"),
        read: &["wl-paste", "--no-newline", "--type", "text"],
        write: &["wl-copy", "--type", "text/plain"],
    },
    Board {
        needs: Some("DISPLAY"),
        read: &["xclip", "-selection", "clipboard", "-o"],
        write: &["xclip", "-selection", "clipboard", "-i"],
    },
    Board { needs: None, read: &["pbpaste"], write: &["pbcopy"] },
    Board {
        needs: None,
        read: &["powershell.exe", "-NoProfile", "-Command", FROM_WINDOWS],
        write: &["powershell.exe", "-NoProfile", "-Command", TO_WINDOWS],
    },
];

pub struct Clipboard(&'static Board);

impl Clipboard {
    /// The first clipboard whose programs are all here.
    pub fn find() -> Result<Clipboard> {
        let there = |board: &&Board| {
            let has = |words: &[&str]| words.first().is_some_and(|name| run::find(name.as_bytes()).is_some());
            board.needs.is_none_or(|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()))
                && has(board.read)
                && has(board.write)
        };
        ALL.iter().find(there).map(Clipboard).ok_or_else(|| {
            format!(
                "no program for the clipboard is here. It looks for wl-copy and wl-paste, xclip, pbcopy and pbpaste, \
             and powershell.exe. `{NAME} paste FILE` works without one"
            )
        })
    }

    /// The text in the clipboard.
    pub fn read(&self) -> Result<Vec<u8>> {
        let nothing = || format!("{} found no text in the clipboard, so nothing was changed", self.0.read[0]);
        let mut command = Command::new(self.0.read[0]);
        let done = command.args(&self.0.read[1..]).stdin(Stdio::null()).stderr(Stdio::null()).output();
        let done = done.map_err(|_| nothing())?;
        if done.status.success() && !done.stdout.is_empty() { Ok(done.stdout) } else { Err(nothing()) }
    }

    /// Puts another text in and looks whether it arrived whole. If not, the first one goes back.
    pub fn replace(&self, before: &[u8], text: &[u8]) -> Result<()> {
        if self.write(text) && self.read().is_ok_and(|now| now == text) {
            return Ok(());
        }
        let back = self.write(before) && self.read().is_ok_and(|now| now == before);
        let end = if back { "the clipboard is as it was" } else { "please copy your text again" };
        Err(format!("{} did not take the shorter text, so {end}", self.0.write[0]))
    }

    fn write(&self, text: &[u8]) -> bool {
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
        let mut command = Command::new(self.0.write[0]);
        command.args(&self.0.write[1..]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        let Ok(mut child) = command.spawn() else { return false };
        let handed = child.stdin.take().is_some_and(|mut stdin| stdin.write_all(text).is_ok());
        child.wait().is_ok_and(|end| end.success()) && handed
    }
}
