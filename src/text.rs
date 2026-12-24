//! Small helpers for files and hashes.

use sha2::{Digest, Sha256};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// The name of this program. It stands in `Cargo.toml` and nowhere else in the code.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// An error is a sentence for the person at the terminal.
pub type Result<T> = std::result::Result<T, String>;

/// Adds what was being done to an error of the system.
pub trait Doing<T> {
    fn doing(self, what: impl std::fmt::Display) -> Result<T>;
}

impl<T, E: std::fmt::Display> Doing<T> for std::result::Result<T, E> {
    fn doing(self, what: impl std::fmt::Display) -> Result<T> {
        self.map_err(|e| format!("{what}: {e}"))
    }
}

/// The SHA-256 of some bytes, in hexadecimal.
pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Whether a text looks like a SHA-256, so that it is safe as a file name.
pub fn is_hash(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Writes a file in one step, so that nobody ever reads half of it.
pub fn write_whole(path: &Path, bytes: &[u8]) -> Result<()> {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let folder = real.parent().unwrap_or(Path::new("/"));
    std::fs::create_dir_all(folder).doing(format!("cannot create {}", folder.display()))?;
    let name = real.file_name().unwrap_or_default().to_string_lossy();
    let draft = folder.join(format!(".{name}.{}", std::process::id()));
    let write = || -> io::Result<()> {
        std::fs::write(&draft, bytes)?;
        let mode = std::fs::metadata(&real).map_or(0o600, |m| m.permissions().mode() & 0o777);
        std::fs::set_permissions(&draft, std::fs::Permissions::from_mode(mode))?;
        std::fs::rename(&draft, &real)
    };
    write().inspect_err(|_| drop(std::fs::remove_file(&draft))).doing(format!("cannot write {}", real.display()))
}

/// Whether a text can be one field of a line.
pub fn is_field(text: &str) -> bool {
    !text.contains(['\t', '\n', '\r', '\0'])
}
