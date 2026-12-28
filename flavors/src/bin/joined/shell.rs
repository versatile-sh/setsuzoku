//! Reads a line of the shell as far as it is plain: commands one after another, each with its words.

/// A word of a command. It is plain when the shell takes it letter by letter.
#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub text: String,
    pub is_plain: bool,
}

/// One program of a pipe. What goes into a file is not read by anybody.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stage {
    pub words: Vec<Word>,
    pub is_silent: bool,
    pub takes_file: bool,
}

const MORE: [&str; 19] = [
    "for", "while", "until", "if", "then", "else", "elif", "fi", "do", "done", "case", "esac", "select", "function",
    "{", "}", "!", "[[", "((",
];

/// The pipes of a line, or nothing when the shell would do more than start one after another.
pub fn read(line: &str) -> Option<Vec<Vec<Stage>>> {
    let mut reader = Reader { letters: line.chars().collect(), at: 0, pipes: vec![vec![Stage::default()]] };
    reader.all()?;
    let mut pipes = reader.pipes;
    pipes.retain(|pipe| pipe.len() > 1 || !pipe[0].words.is_empty());
    let is_more = |stage: &Stage| stage.words.first().is_none_or(|word| MORE.contains(&word.text.as_str()));
    (!pipes.iter().flatten().any(is_more)).then_some(pipes)
}

struct Reader {
    letters: Vec<char>,
    at: usize,
    pipes: Vec<Vec<Stage>>,
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.letters.get(self.at).copied()
    }

    fn takes(&mut self, wanted: &str) -> bool {
        let is_next = wanted.chars().enumerate().all(|(more, c)| self.letters.get(self.at + more) == Some(&c));
        self.at += if is_next { wanted.len() } else { 0 };
        is_next
    }

    fn stage(&mut self) -> Option<&mut Stage> {
        self.pipes.last_mut()?.last_mut()
    }

    fn all(&mut self) -> Option<()> {
        while let Some(letter) = self.peek() {
            match letter {
                ' ' | '\t' => self.at += 1,
                '#' => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.at += 1;
                    }
                }
                '\\' if self.letters.get(self.at + 1) == Some(&'\n') => self.at += 2,
                ';' | '\n' | '&' | '|' => self.next_command()?,
                '(' | ')' | '<' | '>' => self.redirect("")?,
                _ => {
                    let word = self.word()?;
                    let is_number = matches!(word.text.as_str(), "1" | "2") && matches!(self.peek(), Some('>' | '<'));
                    if is_number && word.is_plain {
                        self.redirect(&word.text)?;
                    } else {
                        self.stage()?.words.push(word);
                    }
                }
            }
        }
        Some(())
    }

    /// A lone `&` starts a command that goes on beside the others, and nobody knows when it prints.
    fn next_command(&mut self) -> Option<()> {
        if self.takes("&>") {
            self.at -= 1;
            return self.redirect("");
        }
        if !self.takes("&&") && !self.takes("||") {
            if self.takes("|") {
                self.pipes.last_mut()?.push(Stage::default());
                return (self.peek() != Some('&')).then_some(());
            }
            if self.takes("&") || self.takes(";;") {
                return None;
            }
            self.at += 1;
        }
        self.pipes.push(vec![Stage::default()]);
        Some(())
    }

    fn redirect(&mut self, from: &str) -> Option<()> {
        let is_input = self.takes("<");
        if !is_input && !self.takes(">") {
            return None;
        }
        if self.takes("&1") || self.takes("&2") {
            return (!is_input).then_some(());
        }
        if self.takes("<") || self.peek() == Some('(') || self.peek() == Some('&') {
            return None;
        }
        self.takes(">");
        while self.peek() == Some(' ') {
            self.at += 1;
        }
        self.word()?;
        let stage = self.stage()?;
        stage.takes_file |= is_input;
        stage.is_silent |= !is_input && from != "2";
        Some(())
    }

    fn word(&mut self) -> Option<Word> {
        let mut word = Word { text: String::new(), is_plain: true };
        let from = self.at;
        while let Some(letter) = self.peek() {
            self.at += 1;
            match letter {
                ' ' | '\t' | '\n' | ';' | '&' | '|' | '<' | '>' | '(' | ')' => {
                    self.at -= 1;
                    break;
                }
                '\'' => loop {
                    let next = self.peek()?;
                    self.at += 1;
                    if next == '\'' {
                        break;
                    }
                    word.text.push(next);
                },
                '"' => loop {
                    let next = self.peek()?;
                    self.at += 1;
                    match next {
                        '"' => break,
                        '`' => return None,
                        '\\' => {
                            let after = self.peek()?;
                            self.at += 1;
                            if !matches!(after, '$' | '`' | '"' | '\\' | '\n') {
                                word.text.push('\\');
                            }
                            word.text.push(after);
                        }
                        '$' => self.dollar(&mut word)?,
                        other => word.text.push(other),
                    }
                },
                '`' => return None,
                '$' => self.dollar(&mut word)?,
                '\\' => {
                    word.text.push(self.peek()?);
                    self.at += 1;
                }
                other => {
                    let is_home = other == '~' && self.at == from + 1;
                    word.is_plain &= !matches!(other, '*' | '?' | '[' | '{') && !is_home;
                    word.text.push(other);
                }
            }
        }
        (self.at > from).then_some(word)
    }

    /// `$?` prints a number. Any other value can be a whole text, and `$(` starts more commands.
    fn dollar(&mut self, word: &mut Word) -> Option<()> {
        word.text.push('$');
        match self.peek() {
            Some('(') => return None,
            Some('?') => {
                self.at += 1;
                word.text.push('?');
            }
            Some(c) if c.is_ascii_alphanumeric() || matches!(c, '_' | '{' | '\'' | '@' | '*' | '#' | '!') => {
                word.is_plain = false;
            }
            _ => {}
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(line: &str) -> Option<String> {
        let stage = |s: &Stage| {
            let words = s.words.iter().map(|w| format!("{}{}", w.text, if w.is_plain { "" } else { "~" }));
            words
                .chain([">".repeat(s.is_silent.into()) + &"<".repeat(s.takes_file.into())])
                .collect::<Vec<_>>()
                .join(",")
        };
        let pipes = read(line)?;
        Some(pipes.iter().map(|p| p.iter().map(stage).collect::<Vec<_>>().join("|")).collect::<Vec<_>>().join(";"))
    }

    #[test]
    fn commands_one_after_another() {
        for (line, wanted) in [
            ("a b; c", "a,b,;c,"),
            ("a && b || c\nd\n", "a,;b,;c,;d,"),
            ("a 'x y' \"z $B\" | head -3;", "a,x y,z $B~,|head,-3,"),
            ("a 2>/dev/null >x 2>&1; b &>/dev/null; c >> y; d < e", "a,>;b,>;c,>;d,<"),
            ("a *.rs x\\ y \\\n z # b; c\nd", "a,*.rs~,x y,z,;d,"),
            ("echo \"exit $?\" a\\|b", "echo,exit $?,a|b,"),
            ("grep 'a;b' f 2 > g", "grep,a;b,f,2,>"),
        ] {
            assert_eq!(shown(line).as_deref(), Some(wanted), "{line}");
        }
    }

    #[test]
    fn what_does_more_is_nothing() {
        for line in [
            "a $(b)",
            "a \"$(b)\"",
            "a `b`",
            "a & b",
            "a &",
            "(a; b)",
            "for x in y; do a; done",
            "if a; then b; fi",
            "a <<E\nE",
            "a <(b)",
            "a 'b",
            "a \"b",
            "a |& b",
            "a;; b",
            "{ a; }",
            "a | ",
            "! a",
            "a \"`b`\"",
        ] {
            assert_eq!(shown(line), None, "{line}");
        }
    }
}
