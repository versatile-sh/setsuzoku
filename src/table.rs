//! The table of choices. It says on or off for functions that exist, and it can never hold a command.
//! It may hold sentences for the instructions of a person. This program shows them and never hands them to an agent.

use crate::text::{Doing, Result, is_field};
use std::path::Path;

const FIRST_LINE: &str = "ai-tool-select-table\t1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub version: String,
    /// An invented table exists for tests and demonstrations only.
    pub invented: bool,
    /// What the table was made from.
    pub from: String,
    pub switches: Vec<Switch>,
    pub sentences: Vec<Sentence>,
}

/// A text that a person can put into the instructions of an agent, word for word as it was measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    pub id: String,
    pub on: bool,
    pub test: String,
    pub examples: String,
    pub why: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Switch {
    pub id: String,
    pub unit_version: String,
    /// The hash or the commit of the tool that was measured.
    pub source: String,
    pub on: bool,
    pub test: String,
    pub examples: String,
    pub why: String,
}

impl Table {
    pub fn load(path: &Path) -> Result<Table> {
        let text = std::fs::read_to_string(path).doing(format!("cannot read {}", path.display()))?;
        Table::parse(&text).doing(path.display())
    }

    /// Reads a table. A broken one is refused as a whole.
    pub fn parse(text: &str) -> Result<Table> {
        let broken = |what: &str| format!("this table is broken: {what}");
        let body = text.strip_suffix('\n').ok_or(broken("it does not end with a new line"))?;
        let mut lines = body.split('\n').map(|l| l.split('\t').collect::<Vec<_>>());
        if lines.next().is_none_or(|l| l.join("\t") != FIRST_LINE) {
            return Err(broken("it does not start as a table of this program"));
        }
        let mut one = |name: &str| match lines.next().as_deref() {
            Some([key, value]) if *key == name && !value.is_empty() => Ok((*value).to_string()),
            _ => Err(broken(&format!("the line {name} is missing"))),
        };
        let version = one("version")?;
        let invented = match one("kind")?.as_str() {
            "measured" => false,
            "invented" => true,
            other => return Err(broken(&format!("its kind is {other}"))),
        };
        let from = one("from")?;
        let mut switches: Vec<Switch> = Vec::new();
        let mut sentences: Vec<Sentence> = Vec::new();
        while let Some(line) = lines.next() {
            match line.as_slice() {
                ["switch", id, unit_version, source, state @ ("on" | "off"), test, examples, why] => {
                    if switches.iter().any(|s| s.id == *id) {
                        return Err(broken(&format!("{id} stands there twice")));
                    }
                    switches.push(Switch {
                        id: (*id).into(),
                        unit_version: (*unit_version).into(),
                        source: (*source).into(),
                        on: *state == "on",
                        test: (*test).into(),
                        examples: (*examples).into(),
                        why: (*why).into(),
                    });
                }
                ["sentence", id, state @ ("on" | "off"), test, examples, why, text] if !text.is_empty() => {
                    if sentences.iter().any(|s| s.id == *id) {
                        return Err(broken(&format!("{id} stands there twice")));
                    }
                    sentences.push(Sentence {
                        id: (*id).into(),
                        on: *state == "on",
                        test: (*test).into(),
                        examples: (*examples).into(),
                        why: (*why).into(),
                        text: (*text).into(),
                    });
                }
                ["end", count]
                    if *count == (switches.len() + sentences.len()).to_string() && lines.next().is_none() =>
                {
                    return Ok(Table { version, invented, from, switches, sentences });
                }
                _ => return Err(broken("a line is not known")),
            }
        }
        Err(broken("its end is missing"))
    }

    pub fn print(&self) -> Result<String> {
        let kind = if self.invented { "invented" } else { "measured" };
        let mut text = format!("{FIRST_LINE}\nversion\t{}\nkind\t{kind}\nfrom\t{}\n", self.version, self.from);
        for s in &self.switches {
            let state = if s.on { "on" } else { "off" };
            let fields = [&s.id, &s.unit_version, &s.source, state, &s.test, &s.examples, &s.why];
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", s.id));
            }
            text += &format!("switch\t{}\n", fields.join("\t"));
        }
        for s in &self.sentences {
            let state = if s.on { "on" } else { "off" };
            let fields = [&s.id, state, &s.test, &s.examples, &s.why, &s.text];
            if fields.iter().any(|f| !is_field(f)) {
                return Err(format!("{}: a field holds a tab or a new line", s.id));
            }
            text += &format!("sentence\t{}\n", fields.join("\t"));
        }
        Ok(text + &format!("end\t{}\n", self.switches.len() + self.sentences.len()))
    }

    pub fn switch(&self, id: &str) -> Option<&Switch> {
        self.switches.iter().find(|s| s.id == id)
    }
}
