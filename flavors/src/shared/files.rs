//! The files that an output names. They are read to be sure about a line, and nothing of them is ever printed.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

const MOST: u64 = 8 * 1024 * 1024;

pub struct Text {
    lines: Vec<String>,
    all: HashSet<String>,
}

impl Text {
    /// Whether line `number` is this text. The space at its end does not count, because an output may lack it.
    pub fn has_at(&self, number: usize, is_it: impl Fn(&str) -> bool) -> bool {
        number.checked_sub(1).and_then(|at| self.lines.get(at)).is_some_and(|line| is_it(line))
    }

    pub fn has(&self, line: &str) -> bool {
        self.all.contains(line.trim_end())
    }
}

/// Files by the name that an output gives them, below one of the folders where a command ran.
pub struct Files {
    folders: Vec<PathBuf>,
    known: HashMap<String, Option<Rc<Text>>>,
}

impl Files {
    pub fn new(folders: Vec<PathBuf>) -> Self {
        Self { folders, known: HashMap::new() }
    }

    pub fn read(&mut self, name: &str) -> Option<Rc<Text>> {
        if let Some(known) = self.known.get(name) {
            return known.clone();
        }
        let text = self.folders.iter().find_map(|folder| {
            let path = folder.join(name);
            let about = std::fs::metadata(&path).ok()?;
            (about.is_file() && about.len() <= MOST).then(|| std::fs::read(&path).ok())?
        });
        let text = text.map(|bytes| {
            let lines: Vec<String> =
                String::from_utf8_lossy(&bytes).split('\n').map(|line| line.trim_end().into()).collect();
            let all = lines.iter().cloned().collect();
            Rc::new(Text { lines, all })
        });
        self.known.insert(name.into(), text.clone());
        text
    }
}
