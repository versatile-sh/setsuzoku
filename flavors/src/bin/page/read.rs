//! Reads HTML as data: tokens first, then a tree with a bounded depth. Nothing is run and nothing is fetched.

use crate::entity::decode;

/// The deepest nesting that is read; a deeper page stays as it is.
const DEEPEST: usize = 512;

/// A start tag with its attributes, values decoded.
pub struct Tag {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub closed: bool,
}

impl Tag {
    /// The value of the first attribute with this name.
    pub fn get(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(have, _)| have == name).map(|(_, value)| value.as_str())
    }
}

/// One piece of a page.
pub enum Token {
    Start(Tag),
    End(String),
    Text(String),
}

/// An element or a text in the tree; the first node is the page itself.
pub enum Node<'a> {
    Element(&'a Tag, Vec<usize>),
    Text(&'a str),
    Page(Vec<usize>),
}

/// The pieces of a page, or why it cannot be read for sure.
pub fn tokens(page: &str) -> Result<Vec<Token>, String> {
    let page = page.replace("\r\n", "\n").replace('\r', "\n");
    let bytes = page.as_bytes();
    let mut all = Vec::new();
    let mut text = String::new();
    let mut at = 0;
    let mut drawings = 0usize;
    while at < bytes.len() {
        if bytes[at] != b'<' {
            let end = page[at..].find('<').map_or(bytes.len(), |n| at + n);
            text.push_str(&decode(&page[at..end], false));
            at = end;
            continue;
        }
        let rest = &page[at..];
        let next = bytes.get(at + 1).copied().unwrap_or(0);
        if rest.starts_with("<!--") {
            let end = rest[2..].find("-->").ok_or("a comment does not end")?;
            at += 2 + end + 3;
        } else if let Some(data) = rest.strip_prefix("<![CDATA[") {
            let end = data.find("]]>").ok_or("a CDATA part does not end")?;
            text.push_str(&data[..end]);
            at += 9 + end + 3;
        } else if next == b'!' || rest.starts_with("<?xml") {
            at += rest.find('>').ok_or("a declaration does not end")? + 1;
        } else if next == b'/' && bytes.get(at + 2).is_some_and(u8::is_ascii_alphabetic) {
            flush(&mut all, &mut text);
            let end = rest.find('>').ok_or("a tag does not end")?;
            let name = rest[2..end].split(|c: char| c.is_ascii_whitespace() || c == '/').next().unwrap_or("");
            let name = name.to_ascii_lowercase();
            drawings = drawings.saturating_sub(usize::from(matches!(name.as_str(), "svg" | "math")));
            all.push(Token::End(name));
            at += end + 1;
        } else if next.is_ascii_alphabetic() {
            flush(&mut all, &mut text);
            let (tag, length) = start(rest)?;
            at += length;
            let name = tag.name.clone();
            let strange = matches!(name.as_str(), "svg" | "math");
            let empty = tag.closed && (strange || drawings > 0);
            drawings += usize::from(strange && !empty);
            all.push(Token::Start(tag));
            if empty {
                continue;
            }
            match name.as_str() {
                "script" | "style" | "title" | "textarea" | "xmp" | "iframe" | "noembed" | "noframes" => {
                    let (end, after) = closing(&page[at..], &name).ok_or_else(|| format!("<{name}> does not end"))?;
                    let inside = &page[at..at + end];
                    match name.as_str() {
                        "script" | "style" => {}
                        "title" | "textarea" => all.push(Token::Text(decode(inside, false))),
                        _ => all.push(Token::Text(inside.to_string())),
                    }
                    all.push(Token::End(name));
                    at += after;
                }
                "plaintext" => {
                    all.push(Token::Text(page[at..].to_string()));
                    at = bytes.len();
                }
                _ => {}
            }
        } else {
            text.push('<');
            at += 1;
        }
    }
    flush(&mut all, &mut text);
    Ok(all)
}

fn flush(all: &mut Vec<Token>, text: &mut String) {
    if !text.is_empty() {
        all.push(Token::Text(std::mem::take(text)));
    }
}

/// Where the text of a raw element ends, and where its end tag ends.
fn closing(rest: &str, name: &str) -> Option<(usize, usize)> {
    let bytes = rest.as_bytes();
    let mut from = 0;
    while let Some(found) = rest[from..].find("</") {
        let at = from + found;
        let after = at + 2 + name.len();
        let same = bytes.get(at + 2..after).is_some_and(|n| n.eq_ignore_ascii_case(name.as_bytes()));
        if same && bytes.get(after).is_some_and(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')) {
            return Some((at, after + rest[after..].find('>')? + 1));
        }
        from = at + 2;
    }
    None
}

fn start(rest: &str) -> Result<(Tag, usize), String> {
    let bytes = rest.as_bytes();
    let ends = |b: u8| b.is_ascii_whitespace() || matches!(b, b'/' | b'>');
    let run = |mut at: usize, stop: &dyn Fn(u8) -> bool| {
        while at < bytes.len() && !stop(bytes[at]) {
            at += 1;
        }
        at
    };
    let blank = |at: usize| run(at, &|b| !b.is_ascii_whitespace());
    let mut at = run(1, &ends);
    let mut tag = Tag { name: rest[1..at].to_ascii_lowercase(), attributes: Vec::new(), closed: false };
    loop {
        at = blank(at);
        match bytes.get(at) {
            None => return Err("a tag does not end".into()),
            Some(b'>') => return Ok((tag, at + 1)),
            Some(b'/') => {
                tag.closed = bytes.get(at + 1) == Some(&b'>');
                at += 1;
                continue;
            }
            Some(_) => {}
        }
        let end = run(at + 1, &|b| ends(b) || b == b'=');
        let name = rest[at..end].to_ascii_lowercase();
        at = blank(end);
        let mut value = String::new();
        if bytes.get(at) == Some(&b'=') {
            at = blank(at + 1);
            match bytes.get(at) {
                Some(&quote @ (b'"' | b'\'')) => {
                    let end = run(at + 1, &|b| b == quote);
                    if end == bytes.len() {
                        return Err("a quoted value does not end".into());
                    }
                    value = decode(&rest[at + 1..end], true);
                    at = end + 1;
                }
                _ => {
                    let end = run(at, &|b| b.is_ascii_whitespace() || b == b'>');
                    value = decode(&rest[at..end], true);
                    at = end;
                }
            }
        }
        if tag.attributes.len() == 256 {
            return Err("a tag has more than 256 attributes".into());
        }
        tag.attributes.push((name, value));
    }
}

/// An element that never has content.
pub fn is_void(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "keygen"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn ends_paragraph(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "article"
            | "aside"
            | "blockquote"
            | "details"
            | "div"
            | "dl"
            | "fieldset"
            | "figure"
            | "footer"
            | "form"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "hr"
            | "main"
            | "nav"
            | "ol"
            | "p"
            | "pre"
            | "section"
            | "table"
            | "ul"
    )
}

/// The open elements that a start tag closes, and the elements above which it does not look.
fn closes(name: &str) -> (&'static [&'static str], &'static [&'static str]) {
    match name {
        "a" => (&["a"], &["table", "td", "th", "caption"]),
        "li" => (&["li"], &["ul", "ol", "menu", "table"]),
        "dt" | "dd" => (&["dt", "dd"], &["dl", "table"]),
        "option" => (&["option"], &["select", "datalist", "optgroup"]),
        "optgroup" => (&["option", "optgroup"], &["select"]),
        "tr" => (&["tr", "td", "th", "caption"], &["table", "thead", "tbody", "tfoot"]),
        "td" | "th" => (&["td", "th"], &["tr", "table"]),
        "thead" | "tbody" | "tfoot" => (&["thead", "tbody", "tfoot", "tr", "td", "th", "caption"], &["table"]),
        _ => (&[], &[]),
    }
}

/// The tree of the pieces, or why the page is nested too deeply.
pub fn tree(tokens: &[Token]) -> Result<Vec<Node<'_>>, String> {
    let mut nodes = vec![Node::Page(Vec::new())];
    let mut open: Vec<(usize, &str)> = Vec::new();
    let mut foreign = 0usize;
    for token in tokens {
        match token {
            Token::Text(text) => add(&mut nodes, &open, Node::Text(text)),
            Token::End(name) => {
                if name == "br" {
                    continue;
                }
                if let Some(at) = open.iter().rposition(|(_, have)| have == name) {
                    close(&mut open, at, &mut foreign);
                }
            }
            Token::Start(tag) => {
                let name = tag.name.as_str();
                let (these, stop) = closes(name);
                let mut at = open.len();
                let mut cut = None;
                while at > 0 && !stop.contains(&open[at - 1].1) {
                    at -= 1;
                    if these.contains(&open[at].1) {
                        cut = Some(at);
                    }
                }
                if let Some(cut) = cut {
                    close(&mut open, cut, &mut foreign);
                }
                if ends_paragraph(name) && open.last().is_some_and(|(_, have)| *have == "p") {
                    open.pop();
                }
                let strange = matches!(name, "svg" | "math");
                add(&mut nodes, &open, Node::Element(tag, Vec::new()));
                if !(is_void(name) || tag.closed && (strange || foreign > 0)) {
                    if open.len() == DEEPEST {
                        return Err("it is nested too deeply".into());
                    }
                    foreign += usize::from(strange);
                    open.push((nodes.len() - 1, name));
                }
            }
        }
    }
    Ok(nodes)
}

fn close(open: &mut Vec<(usize, &str)>, from: usize, foreign: &mut usize) {
    *foreign -= open[from..].iter().filter(|(_, name)| matches!(*name, "svg" | "math")).count();
    open.truncate(from);
}

fn add<'a>(nodes: &mut Vec<Node<'a>>, open: &[(usize, &str)], node: Node<'a>) {
    let at = nodes.len();
    let parent = open.last().map_or(0, |(at, _)| *at);
    nodes.push(node);
    if let Node::Element(_, children) | Node::Page(children) = &mut nodes[parent] {
        children.push(at);
    }
}
