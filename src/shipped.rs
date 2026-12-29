//! The table and the descriptions of the tools that came with this program, whichever way it was installed.

use crate::begin::Set;
use crate::store::Store;
use crate::text::{Doing, NAME, Result};
use std::path::{Path, PathBuf};

/// Beside the program in the archive, one folder up in the npm package and the plugin, in `share` with Homebrew, and in
/// `start` with the installer.
fn folder(store: &Store) -> Result<PathBuf> {
    let own = std::env::current_exe().ok().and_then(|own| own.canonicalize().ok());
    let beside = own.iter().flat_map(|own| own.ancestors().skip(1).take(2)).map(Path::to_path_buf);
    let share = own.iter().filter_map(|own| Some(own.ancestors().nth(2)?.join("share").join(NAME)));
    let earlier = std::env::var_os("HOME").map(|home| Path::new(&home).join(format!(".local/share/{NAME}-start")));
    beside
        .chain(share)
        .chain([store.root.join("start")])
        .chain(earlier)
        .find(|folder| folder.join("units").is_dir() && folder.join("table.tsv").is_file())
        .ok_or(format!(
            "the table and the descriptions did not come with this program. Name a file, or install {NAME} again"
        ))
}

/// The table that came with this program.
pub fn table(store: &Store) -> Result<String> {
    let place = folder(store)?.join("table.tsv");
    place.to_str().map(String::from).ok_or("the path of the table is not plain text".into())
}

/// The set of ways that one test measured together, as it came with this program.
pub fn start_set(store: &Store) -> Result<Set> {
    let place = folder(store)?.join("start.tsv");
    let text = std::fs::read_to_string(&place).doing(format!("cannot read {}", place.display()))?;
    Set::parse(&text).ok_or(format!("{} is no set of ways that this program can read", place.display()))
}

/// Whether this program runs from the plugin of Claude Code, which brings the hooks.
pub fn is_plugin() -> bool {
    let own = std::env::current_exe().ok().and_then(|own| own.canonicalize().ok());
    own.is_some_and(|own| own.ancestors().nth(2).is_some_and(|root| root.join(".claude-plugin/plugin.json").is_file()))
}

/// The descriptions of all tools that came with this program.
pub fn units(store: &Store) -> Vec<PathBuf> {
    let files = folder(store).and_then(|folder| std::fs::read_dir(folder.join("units")).map_err(|e| e.to_string()));
    let places = files.into_iter().flatten().flatten().map(|file| file.path());
    places.filter(|place| place.extension().is_some_and(|end| end == "toml")).collect()
}

/// The file that a person names, or for a plain name such as `jq` the description that came with this program.
pub fn description(store: &Store, named: &str) -> Result<PathBuf> {
    if named.contains(['/', '.']) || Path::new(named).exists() {
        return Ok(named.into());
    }
    let units = folder(store)?.join("units");
    let place = units.join(format!("{named}.toml"));
    if place.is_file() {
        return Ok(place);
    }
    let files = std::fs::read_dir(units).into_iter().flatten().flatten();
    let mut all: Vec<String> =
        files.filter_map(|f| f.file_name().to_str()?.strip_suffix(".toml").map(String::from)).collect();
    all.sort();
    Err(format!("no description is called {named}. There are: {}", all.join(", ")))
}
