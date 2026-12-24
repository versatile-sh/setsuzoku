//! Reads one simple shell command. Everything that a shell would do more with is left alone.

/// The words of a command, or nothing when the shell would do more than start one program with them.
pub fn simple(command: &str) -> Option<Vec<Vec<u8>>> {
    const PLAIN: &str = "_-./:=@%+,~";
    let mut words = Vec::new();
    let mut word: Option<Vec<u8>> = None;
    let mut letters = command.trim_matches([' ', '\n']).chars();
    while let Some(letter) = letters.next() {
        match letter {
            ' ' => words.extend(word.take()),
            '\'' | '"' => {
                let word = word.get_or_insert_default();
                loop {
                    match letters.next()? {
                        end if end == letter => break,
                        '\n' | '\0' => return None,
                        '$' | '`' | '\\' | '!' if letter == '"' => return None,
                        other => word.extend(other.to_string().bytes()),
                    }
                }
            }
            '~' if word.is_none() => return None,
            other if other.is_ascii_alphanumeric() || PLAIN.contains(other) => {
                word.get_or_insert_default().push(other as u8);
            }
            _ => return None,
        }
    }
    words.extend(word);
    let first = words.first()?;
    (!first.is_empty() && !first.contains(&b'=')).then_some(words)
}

/// Puts a text into quotes, so that a shell reads it as one word.
pub fn quoted(text: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"_-./".contains(&b);
    if !text.is_empty() && text.bytes().all(plain) {
        return text.into();
    }
    format!("'{}'", text.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_and_quotes() {
        let words = simple(r#"git log -n 5 -- 'a b' "c d"e"#).unwrap();
        assert_eq!(words, ["git", "log", "-n", "5", "--", "a b", "c de"].map(|w| w.as_bytes().to_vec()));
        assert_eq!(simple("cat ''").unwrap(), [b"cat".to_vec(), Vec::new()]);
    }

    #[test]
    fn leaves_everything_else_to_the_shell() {
        let all = [
            "a | b",
            "a && b",
            "a; b",
            "a > b",
            "a < b",
            "a $B",
            "a `b`",
            "a $(b)",
            "a *",
            "a ?",
            "a [b]",
            "a {b,c}",
            "A=1 b",
            "a &",
            r"a \b",
            r#"a "$B""#,
            "a 'b",
            "a \"b",
            "a\nb",
            "a #b",
            "~/a",
            "a ~/b",
            "",
            " ",
            "!a",
            "a\tb",
            "a (b)",
            "a é",
        ];
        for text in all {
            assert_eq!(simple(text), None, "{text:?}");
        }
    }

    #[test]
    fn quotes_what_needs_it() {
        assert_eq!(quoted("/usr/bin/x"), "/usr/bin/x");
        assert_eq!(quoted("/a b/it's"), r"'/a b/it'\''s'");
    }
}
