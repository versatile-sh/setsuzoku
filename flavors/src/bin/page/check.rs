//! Looks in the answer for every text and address of the page, found without the tree that wrote the answer.

use crate::read::{Tag, Token};

/// How many letters may be searched again before the check gives up and the page stays as it was.
const MOST_WORK: usize = 4_000_000_000;

/// A search that starts where the last one ended.
struct Finder<'a> {
    text: &'a str,
    at: usize,
    work: usize,
}

impl Finder<'_> {
    fn next(&mut self, what: &str) -> Result<(), String> {
        let found = self.text[self.at..].find(what).ok_or_else(|| lost(what))?;
        self.at += found + what.len();
        Ok(())
    }

    /// The same, but it looks everywhere when nothing follows: a link stands after its text.
    fn any(&mut self, what: &str) -> Result<(), String> {
        let mut from = self.at.saturating_sub(4096);
        while !self.text.is_char_boundary(from) {
            from -= 1;
        }
        let found = match self.text[from..].find(what) {
            Some(found) => from + found,
            None => {
                self.work += self.text.len();
                if self.work > MOST_WORK {
                    return Err("the check takes too long".into());
                }
                self.text.find(what).ok_or_else(|| lost(what))?
            }
        };
        self.at = found + what.len();
        Ok(())
    }
}

fn lost(what: &str) -> String {
    format!("the answer would lose {what:?}")
}

fn words(value: &str) -> impl Iterator<Item = &str> {
    value.split(|c: char| c.is_ascii_whitespace() || c == '\\').filter(|word| !word.is_empty())
}

/// The attributes whose value a reader can need.
fn needed(tag: &Tag, key: &str, value: &str) -> bool {
    let name = tag.name.as_str();
    let address = matches!(name, "a" | "area" | "img" | "iframe" | "video" | "audio" | "source" | "track" | "embed");
    match key {
        "href" => address && !value.trim_start().to_ascii_lowercase().starts_with("javascript:"),
        "src" => address && !value.starts_with("data:"),
        "alt" => matches!(name, "img" | "area" | "input"),
        "title" => !matches!(name, "link" | "script" | "style" | "base" | "meta"),
        "action" => name == "form",
        "value" => matches!(name, "input" | "option"),
        "placeholder" => matches!(name, "input" | "textarea"),
        "type" => name == "input",
        "name" => matches!(name, "input" | "select" | "textarea"),
        _ => false,
    }
}

/// Whether every text stands in the answer in its order, and every needed value anywhere in it.
pub fn holds(tokens: &[Token], short: &str) -> Result<(), String> {
    let short = short.replace('\\', "");
    let mut texts = Finder { text: &short, at: 0, work: 0 };
    let mut values = Finder { text: &short, at: 0, work: 0 };
    for token in tokens {
        match token {
            Token::Text(text) => words(text).try_for_each(|word| texts.next(word))?,
            Token::Start(tag) => {
                for (at, (key, value)) in tag.attributes.iter().enumerate() {
                    let first = !tag.attributes[..at].iter().any(|(have, _)| have == key);
                    if first && needed(tag, key, value) {
                        words(value).try_for_each(|word| values.any(word))?;
                    }
                }
            }
            Token::End(_) => {}
        }
    }
    Ok(())
}
