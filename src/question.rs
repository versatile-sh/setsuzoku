//! Recognises a kind of question by its words. It asks no model, reads no file and starts no program.

/// A longer text is no short question. The longest one that was tested has 845 bytes.
const LONGEST: usize = 2000;
/// So many bytes may stand between two parts of a phrase.
const GAP: usize = 90;

/// Whether one of the phrases stands in a question that also names something from code. In a phrase, ` * ` is a gap.
pub fn fits(phrases: &[Vec<u8>], prompt: &str) -> bool {
    if prompt.len() > LONGEST || !names_code(prompt.as_bytes()) {
        return false;
    }
    let words = plain(prompt);
    phrases.iter().any(|phrase| stands_in(phrase, &words))
}

/// A name such as `a_b`, `aB`, `a::b`, `a()` or `a.b`.
fn names_code(text: &[u8]) -> bool {
    let small = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    text.windows(3).any(|three| match three {
        [a, b'_', b] => small(*a) && small(*b),
        [a, b'(', b')'] => a.is_ascii_alphabetic(),
        [a, b'.', b] => (a.is_ascii_alphabetic() || *a == b'_') && b.is_ascii_alphabetic(),
        _ => false,
    }) || text.windows(2).any(|two| two[0].is_ascii_lowercase() && two[1].is_ascii_uppercase())
        || text
            .windows(4)
            .any(|four| four[0].is_ascii_alphanumeric() && &four[1..3] == b"::" && four[3].is_ascii_alphabetic())
}

/// Small letters, and one space for everything that is no part of a word or a name.
fn plain(text: &str) -> Vec<u8> {
    let mut words = Vec::new();
    for byte in text.bytes().map(|b| b.to_ascii_lowercase()) {
        if byte.is_ascii_alphanumeric() || b"_.:()'/-".contains(&byte) {
            words.push(byte);
        } else if words.last().is_some_and(|last| *last != b' ') {
            words.push(b' ');
        }
    }
    words
}

fn stands_in(phrase: &[u8], text: &[u8]) -> bool {
    let mut parts = Vec::new();
    let mut rest = phrase;
    while let Some(at) = rest.windows(3).position(|three| three == b" * ") {
        parts.push(&rest[..at]);
        rest = &rest[at + 3..];
    }
    parts.push(rest);
    let mut start = 0;
    while let Some(first) = find(parts[0], text, start, text.len()) {
        let end = parts[1..]
            .iter()
            .try_fold(first + parts[0].len(), |end, part| find(part, text, end, end + GAP).map(|at| at + part.len()));
        if end.is_some() {
            return true;
        }
        start = first + 1;
    }
    false
}

/// The first place of a whole word or of whole words that begins between `from` and `to`.
fn find(part: &[u8], text: &[u8], from: usize, to: usize) -> Option<usize> {
    let inside = |at: Option<&u8>| at.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
    (from..=to.min(text.len().checked_sub(part.len())?)).find(|at| {
        let whole =
            !inside(text.get(at + part.len())) && !at.checked_sub(1).is_some_and(|before| inside(text.get(before)));
        whole && text[*at..].starts_with(part)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(phrases: &[&str], prompt: &str) -> bool {
        fits(&phrases.iter().map(|p| p.as_bytes().to_vec()).collect::<Vec<_>>(), prompt)
    }

    #[test]
    fn a_question_needs_a_phrase_and_a_name_from_code() {
        let phrases = ["who calls * who calls", "call chain"];
        for yes in [
            "Who calls `parse_url`, and who calls those?",
            "Show the call chain of Reader.next",
            "the CALL   chain\nof readAll",
            "the call chain (from parse() on)",
        ] {
            assert!(says(&phrases, yes), "{yes}");
        }
        for no in [
            "Who calls parse_url?",
            "Who calls the parser, and who calls those?",
            "Show the call chains of read_all",
            "Show the recall chain of read_all",
            "",
        ] {
            assert!(!says(&phrases, no), "{no}");
        }
    }

    #[test]
    fn a_gap_and_a_question_have_an_end() {
        let far = |n: usize| format!("who calls a_b {} who calls", "x".repeat(n));
        assert!(says(&["who calls * who calls"], &far(GAP - 6)));
        assert!(!says(&["who calls * who calls"], &far(GAP)));
        let long = |n: usize| format!("the call chain of a_b {}", "x ".repeat(n));
        assert!(says(&["call chain"], &long(900)));
        assert!(!says(&["call chain"], &long(1100)));
    }
}
