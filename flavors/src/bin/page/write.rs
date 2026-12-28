//! Writes the tree as short text in the manner of Markdown. Every text and address of it is written.

use std::collections::HashSet;

use crate::read::{Node, Tag};

/// Tables inside this many tables are written one cell after the other.
const MOST_TABLES: usize = 6;

/// The most that is written: a page whose answer grows beyond it stays as it is.
const MOST: usize = 24 * 1024 * 1024;

/// The text that is made, with what waits to be written in front of the next word.
#[derive(Default)]
struct Out {
    text: String,
    space: bool,
    line: bool,
    indent: String,
    mark: String,
    glued: bool,
}

impl Out {
    fn word(&mut self, word: &str) {
        if std::mem::take(&mut self.glued) {
            self.line = false;
        }
        if (self.line || !self.mark.is_empty()) && !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
        if self.text.is_empty() || self.text.ends_with('\n') {
            self.text.push_str(&self.indent);
        } else if self.space && !self.text.ends_with(' ') {
            self.text.push(' ');
        }
        (self.space, self.line) = (false, false);
        self.text.push_str(&self.mark);
        self.mark.clear();
        self.text.push_str(word);
    }

    fn words(&mut self, text: &str, pipes: bool) {
        let blank = |c: char| c.is_ascii_whitespace();
        self.space |= text.starts_with(blank);
        for (at, word) in text.split(blank).filter(|w| !w.is_empty()).enumerate() {
            self.space |= at > 0;
            if pipes && word.contains('|') {
                self.word(&word.replace('|', "\\|"));
            } else {
                self.word(word);
            }
        }
        self.space |= text.ends_with(blank);
    }
}

struct Writer<'a> {
    nodes: &'a [Node<'a>],
    targets: HashSet<&'a str>,
    out: Out,
    tables: usize,
    code: bool,
    spent: usize,
    hint: Option<String>,
}

/// The page as short text.
pub fn page(nodes: &[Node]) -> Result<String, String> {
    let mut targets = HashSet::new();
    let mut shown = HashSet::new();
    for node in nodes {
        let Node::Element(tag, children) = node else { continue };
        if let Some(name) = tag.get("href").and_then(|to| to.strip_prefix('#')) {
            targets.insert(name);
        }
        if heading(&tag.name).is_some() {
            for &child in children {
                if let Node::Element(link, _) = &nodes[child]
                    && let Some(name) = link.get("href").and_then(|to| to.strip_prefix('#'))
                {
                    shown.insert(name);
                }
            }
        }
    }
    targets.retain(|name| !shown.contains(name));
    let mut writer = Writer { nodes, targets, out: Out::default(), tables: 0, code: false, spent: 0, hint: None };
    writer.children(0);
    let mut text = writer.out.text;
    if writer.spent + text.len() > MOST {
        return Err("the answer grows too large".into());
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

/// Whether the title of the element is written inside its link or image.
fn is_linked(tag: &Tag) -> bool {
    let to = tag.get("href").or_else(|| tag.get("xlink:href"));
    tag.name == "img" || matches!(tag.name.as_str(), "a" | "area") && to.is_some_and(|to| !is_script(&address(to)))
}

fn is_script(to: &str) -> bool {
    to.get(..11).is_some_and(|start| start.eq_ignore_ascii_case("javascript:"))
}

fn heading(name: &str) -> Option<usize> {
    match name.as_bytes() {
        [b'h', n @ b'1'..=b'6'] => Some(usize::from(n - b'0')),
        _ => None,
    }
}

fn is_block(name: &str) -> bool {
    matches!(
        name,
        "address"
            | "article"
            | "aside"
            | "blockquote"
            | "body"
            | "caption"
            | "center"
            | "dd"
            | "details"
            | "dialog"
            | "div"
            | "dl"
            | "dt"
            | "fieldset"
            | "figcaption"
            | "figure"
            | "footer"
            | "form"
            | "head"
            | "header"
            | "html"
            | "legend"
            | "li"
            | "main"
            | "menu"
            | "nav"
            | "noscript"
            | "ol"
            | "p"
            | "section"
            | "summary"
            | "table"
            | "tbody"
            | "tfoot"
            | "thead"
            | "tr"
            | "ul"
    )
}

/// An address or a name on one line.
fn flat(value: &str) -> String {
    value.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

fn address(value: &str) -> String {
    let value = flat(value);
    match value.get(..5) {
        Some(start) if start.eq_ignore_ascii_case("data:") => "data:".into(),
        _ => value,
    }
}

impl<'a> Writer<'a> {
    fn children(&mut self, at: usize) {
        if let Node::Element(_, children) | Node::Page(children) = &self.nodes[at] {
            for &child in children {
                self.node(child);
            }
        }
    }

    fn node(&mut self, at: usize) {
        if self.spent + self.out.text.len() > MOST {
            return;
        }
        let nodes = self.nodes;
        match &nodes[at] {
            Node::Text(text) => self.out.words(text, self.tables > 0),
            Node::Page(_) => self.children(at),
            Node::Element(tag, _) => self.element(at, tag),
        }
    }

    fn around(&mut self, at: usize, before: &str, after: &str) {
        self.out.word(before);
        self.children(at);
        self.close(after);
    }

    fn element(&mut self, at: usize, tag: &'a Tag) {
        let name = tag.name.as_str();
        let block = is_block(name) || heading(name).is_some();
        self.out.line |= block;
        let start = self.out.text.len();
        let outer = self.hint.clone();
        if let Some(language) = hint_of(tag) {
            self.hint = Some(language);
        }
        match name {
            "a" | "area" => self.link(at, tag),
            "img" => self.image(tag),
            "br" => self.out.line = true,
            "hr" => {
                self.out.line = true;
                self.out.word("---");
                self.out.line = true;
            }
            "pre" | "listing" => self.block_of_code(at),
            "code" | "kbd" | "samp" | "tt" if !self.code => {
                self.code = true;
                self.around(at, "`", "`");
                self.code = false;
            }
            "sup" => {
                self.out.word("^");
                self.children(at);
            }
            "sub" => {
                self.out.word("_");
                self.children(at);
            }
            "del" | "s" | "strike" => self.around(at, "~~", "~~"),
            "ul" | "ol" | "menu" => self.list(at, tag),
            "blockquote" => self.indented(at, "> "),
            "dd" => self.indented(at, ": "),
            "table" => self.table(at),
            "title" => {
                self.out.line = true;
                self.out.word("Title: ");
                self.children(at);
                self.out.line = true;
            }
            "meta" => self.meta(tag),
            "input" => self.field("input", tag, None),
            "textarea" => self.field("textarea", tag, Some(at)),
            "select" => self.select(at, tag),
            "button" => self.around(at, "[button: ", "]"),
            "label" => {
                self.children(at);
                if let Some(of) = tag.get("for") {
                    self.out.space = true;
                    self.out.word(&format!("(for #{})", flat(of)));
                }
            }
            "form" => {
                let mut head = String::from("[form");
                for key in ["method", "action"] {
                    if let Some(value) = tag.get(key) {
                        head.push_str(&format!(" {key}={}", flat(value)));
                    }
                }
                self.out.word(&(head + "]"));
                self.out.line = true;
                self.children(at);
                self.out.line = true;
                self.out.word("[/form]");
            }
            "iframe" | "video" | "audio" | "source" | "track" | "embed" | "object" => {
                if let Some(to) = tag.get("src").or_else(|| tag.get("data")) {
                    self.out.word(&format!("[{name}: {}]", address(to)));
                }
                if let Some(to) = tag.get("poster") {
                    self.out.word(&format!("[poster: {}]", address(to)));
                }
                self.children(at);
            }
            _ => {
                if let Some(level) = heading(name) {
                    self.out.mark = format!("{} ", "#".repeat(level));
                }
                self.children(at);
                if heading(name).is_some() {
                    self.out.mark.clear();
                }
            }
        }
        self.hint = outer;
        if !matches!(name, "li" | "link" | "style" | "script" | "base") {
            self.more(tag, start);
        }
        self.out.line |= block;
    }

    /// What an element says beside its text: the name that links jump to, a title, a date for programs.
    fn more(&mut self, tag: &Tag, start: usize) {
        if let Some(id) = tag.get("id").filter(|id| self.targets.contains(id)) {
            self.out.space = true;
            self.out.word(&format!("{{#{}}}", flat(id)));
        }
        for key in ["title", "aria-label", "datetime", "cite"] {
            let Some(value) = tag.get(key).map(flat).filter(|v| !v.is_empty()) else { continue };
            let written = key == "title" && is_linked(tag);
            if !written && self.out.text.get(start..).is_none_or(|said| !said.contains(&value)) {
                self.out.space = true;
                self.out.word(&format!("({value})"));
            }
        }
    }

    fn link(&mut self, at: usize, tag: &Tag) {
        let to = tag.get("href").or_else(|| tag.get("xlink:href"));
        let Some(to) = to.map(address) else { return self.children(at) };
        if is_script(&to) {
            return self.children(at);
        }
        let label = tag.get("alt").filter(|_| tag.name == "area").map(flat);
        let start = self.out.text.len();
        self.out.word("[");
        if let Some(label) = label {
            self.out.word(&label);
        }
        self.children(at);
        let title = tag.get("title").map(flat).filter(|title| {
            !title.is_empty() && self.out.text.get(start..).is_none_or(|said| !said.contains(title.as_str()))
        });
        match title {
            Some(title) => self.close(&format!("]({to} \"{title}\")")),
            None => self.close(&format!("]({to})")),
        }
    }

    /// Writes the end of a mark right after what it holds, before what waits for the next word.
    fn close(&mut self, after: &str) {
        let space = std::mem::take(&mut self.out.space);
        let line = std::mem::take(&mut self.out.line);
        let mark = std::mem::take(&mut self.out.mark);
        self.out.word(after);
        (self.out.space, self.out.line, self.out.mark) = (space, line, mark);
    }

    fn image(&mut self, tag: &Tag) {
        let real = tag.get("src").filter(|s| !s.is_empty() && !s.starts_with("data:"));
        let src = real.or_else(|| tag.get("data-src")).or_else(|| tag.get("src")).map(address).unwrap_or_default();
        let alt = tag.get("alt").map(flat).unwrap_or_default();
        let title = tag.get("title").map(flat).filter(|t| !t.is_empty());
        let title = title.map(|t| format!(" \"{t}\"")).unwrap_or_default();
        if !(src.is_empty() && alt.is_empty() && title.is_empty()) {
            self.out.word(&format!("![{alt}]({src}{title})"));
        }
    }

    fn meta(&mut self, tag: &Tag) {
        let Some(name) = tag.get("name").or_else(|| tag.get("property")) else { return };
        if matches!(name, "description" | "author")
            && let Some(content) = tag.get("content")
        {
            self.out.line = true;
            self.out.word(&format!("{name}: {}", flat(content)));
            self.out.line = true;
        }
    }

    fn indented(&mut self, at: usize, by: &str) {
        let before = self.out.indent.len();
        if before < 32 {
            self.out.indent.push_str(by);
        }
        self.out.line = true;
        self.children(at);
        self.out.indent.truncate(before);
        self.out.line = true;
    }

    fn list(&mut self, at: usize, tag: &Tag) {
        let nodes = self.nodes;
        let Node::Element(_, children) = &nodes[at] else { return };
        let ordered = tag.name == "ol";
        let back = tag.get("reversed").is_some();
        let items = children.iter().filter(|&&c| matches!(&nodes[c], Node::Element(t, _) if t.name == "li")).count();
        let first = if back { items as i64 } else { 1 };
        let mut number: i64 = tag.get("start").and_then(|n| n.parse().ok()).unwrap_or(first);
        let before = self.out.indent.len();
        for &child in children {
            match &nodes[child] {
                Node::Element(item, _) if item.name == "li" => {
                    number = item.get("value").and_then(|n| n.parse().ok()).unwrap_or(number);
                    self.out.line = true;
                    let mark = if ordered { format!("{number}.") } else { "-".into() };
                    self.out.word(&mark);
                    (self.out.space, self.out.glued) = (true, true);
                    number = number.saturating_add(if back { -1 } else { 1 });
                    if before < 32 {
                        self.out.indent.push_str("  ");
                    }
                    let start = self.out.text.len();
                    self.children(child);
                    self.out.glued = false;
                    self.more(item, start);
                    self.out.indent.truncate(before);
                    self.out.line = true;
                }
                _ => self.node(child),
            }
        }
    }

    /// The text of a block of code, letter by letter, and the links inside it.
    fn raw(&self, at: usize, code: &mut String, links: &mut Vec<String>) {
        match &self.nodes[at] {
            Node::Text(text) => code.push_str(text),
            Node::Page(_) => {}
            Node::Element(tag, children) => {
                if tag.name == "br" {
                    code.push('\n');
                }
                if tag.name == "img" {
                    links.extend([tag.get("alt"), tag.get("src")].into_iter().flatten().map(address));
                }
                if matches!(tag.name.as_str(), "input" | "select" | "textarea") {
                    links.push(field_of(tag));
                }
                let start = code.len();
                for &child in children {
                    self.raw(child, code, links);
                }
                if let Some(to) = tag.get("href") {
                    let label = flat(&code[start..]);
                    links.push(format!("[{label}]({})", address(to)));
                }
                for key in ["title", "aria-label"] {
                    if let Some(value) = tag.get(key) {
                        links.push(format!("({})", flat(value)));
                    }
                }
            }
        }
    }

    fn language(&self, at: usize) -> String {
        let Node::Element(tag, children) = &self.nodes[at] else { return String::new() };
        let inner = children.iter().filter_map(|&c| match &self.nodes[c] {
            Node::Element(tag, _) if tag.name == "code" => Some(*tag),
            _ => None,
        });
        let found = std::iter::once(*tag).chain(inner).find_map(language_of);
        found.or_else(|| self.hint.clone()).unwrap_or_default()
    }

    fn block_of_code(&mut self, at: usize) {
        let mut code = String::new();
        let mut links = Vec::new();
        if let Node::Element(_, children) = &self.nodes[at] {
            for &child in children {
                self.raw(child, &mut code, &mut links);
            }
        }
        let code = code.strip_prefix('\n').unwrap_or(&code);
        let code = code.strip_suffix('\n').unwrap_or(code);
        let mut most = 2;
        let mut run = 0;
        for c in code.chars() {
            run = if c == '`' { run + 1 } else { 0 };
            most = most.max(run);
        }
        let fence = "`".repeat(most + 1);
        let language = self.language(at);
        self.out.line = true;
        self.out.word(&format!("{fence}{language}"));
        self.out.text.push('\n');
        self.out.text.push_str(code);
        self.out.text.push('\n');
        self.out.text.push_str(&fence);
        if !links.is_empty() {
            self.out.line = true;
            self.out.word(&format!("in the code: {}", links.join(" ")));
        }
        self.out.line = true;
    }

    fn rows(&self, at: usize, rows: &mut Vec<usize>, others: &mut Vec<usize>) {
        let Node::Element(_, children) = &self.nodes[at] else { return };
        for &child in children {
            match &self.nodes[child] {
                Node::Element(tag, _) if tag.name == "tr" => rows.push(child),
                Node::Element(tag, _) if matches!(tag.name.as_str(), "thead" | "tbody" | "tfoot") => {
                    self.rows(child, rows, others)
                }
                Node::Text(text) if text.trim_ascii().is_empty() => {}
                _ => others.push(child),
            }
        }
    }

    fn cell(&mut self, at: usize, tag: &Tag) -> String {
        let outer = std::mem::take(&mut self.out);
        self.spent += outer.text.len();
        self.children(at);
        self.more(tag, 0);
        self.spent -= outer.text.len();
        let mut text = std::mem::replace(&mut self.out, outer).text;
        for key in ["colspan", "rowspan"] {
            if let Some(n) = tag.get(key).filter(|n| *n != "1") {
                text.push_str(&format!(" {{{key}={}}}", flat(n)));
            }
        }
        text
    }

    fn table(&mut self, at: usize) {
        let mut rows = Vec::new();
        let mut others = Vec::new();
        self.rows(at, &mut rows, &mut others);
        for other in others {
            self.node(other);
            self.out.line = true;
        }
        let nodes = self.nodes;
        self.tables += 1;
        for row in rows {
            let Node::Element(row_tag, children) = &nodes[row] else { continue };
            self.out.line = true;
            let start = self.out.text.len();
            if self.tables > MOST_TABLES {
                self.children(row);
            } else {
                self.row(children);
            }
            self.more(row_tag, start);
        }
        self.tables -= 1;
    }

    fn row(&mut self, children: &[usize]) {
        let nodes = self.nodes;
        let mut cells = Vec::new();
        let mut heads = 0;
        for &child in children {
            match &nodes[child] {
                Node::Element(tag, _) if matches!(tag.name.as_str(), "td" | "th") => {
                    heads += usize::from(tag.name == "th");
                    cells.push(self.cell(child, tag));
                }
                _ => self.node(child),
            }
        }
        if cells.is_empty() {
            return;
        }
        self.out.line = true;
        if cells.iter().all(|c| !c.contains('\n')) {
            self.out.word(&format!("| {} |", cells.join(" | ")));
        } else {
            for cell in &cells {
                self.out.line = true;
                self.out.word("| ");
                for (at, line) in cell.split('\n').enumerate() {
                    if at > 0 {
                        self.out.text.push('\n');
                    }
                    self.out.text.push_str(line);
                }
            }
            self.out.line = true;
            self.out.word("|");
        }
        if heads > 1 && heads == cells.len() {
            self.out.line = true;
            self.out.word("|-|");
        }
    }

    fn field(&mut self, kind: &str, tag: &Tag, inside: Option<usize>) {
        debug_assert_eq!(kind, tag.name);
        self.out.word(&field_of(tag));
        if let Some(at) = inside {
            let mut text = String::new();
            self.raw(at, &mut text, &mut Vec::new());
            if !text.is_empty() {
                self.out.text.push_str(&text);
                self.out.word("[/textarea]");
            }
        }
    }

    fn select(&mut self, at: usize, tag: &Tag) {
        let mut said = String::from("[select");
        for key in ["name", "id"] {
            if let Some(value) = tag.get(key) {
                said.push_str(&format!(" {key}={}", quoted(value)));
            }
        }
        for key in ["required", "disabled", "multiple"] {
            if tag.get(key).is_some() {
                said.push(' ');
                said.push_str(key);
            }
        }
        self.out.word(&(said + ":"));
        self.options(at);
        self.out.word("]");
    }

    fn options(&mut self, at: usize) {
        let nodes = self.nodes;
        let Node::Element(_, children) = &nodes[at] else { return };
        for &child in children {
            match &nodes[child] {
                Node::Element(tag, _) if tag.name == "option" => {
                    self.out.space = true;
                    self.out.word(if tag.get("selected").is_some() { "| *" } else { "| " });
                    if let Some(label) = tag.get("label") {
                        self.out.word(&format!("{} ", flat(label)));
                    }
                    let start = self.out.text.len();
                    self.out.space = false;
                    self.children(child);
                    self.more(tag, start);
                    let said = self.out.text.get(start..).map(flat).unwrap_or_default();
                    if let Some(value) = tag.get("value").filter(|v| flat(v) != said) {
                        self.out.word(&format!("={}", quoted(value)));
                    }
                }
                Node::Element(tag, _) if tag.name == "optgroup" => {
                    self.out.space = true;
                    if let Some(label) = tag.get("label") {
                        self.out.word(&format!("({}:)", flat(label)));
                    }
                    self.options(child);
                }
                _ => self.node(child),
            }
        }
    }
}

/// A field with its name, value and state.
fn field_of(tag: &Tag) -> String {
    let mut said = format!("[{}", tag.name);
    for key in ["type", "name", "id", "value", "placeholder", "alt", "src", "formaction"] {
        let Some(value) = tag.get(key) else { continue };
        match key {
            "id" if tag.get("name").is_some() => said.push_str(&format!(" #{}", flat(value))),
            "src" | "formaction" => said.push_str(&format!(" {key}={}", address(value))),
            _ => said.push_str(&format!(" {key}={}", quoted(value))),
        }
    }
    for key in ["checked", "required", "disabled", "readonly", "multiple"] {
        if tag.get(key).is_some() {
            said.push(' ');
            said.push_str(key);
        }
    }
    said + "]"
}

/// A value of a field, in quotes where it could be read wrongly.
fn quoted(value: &str) -> String {
    let value = flat(value);
    if value.is_empty() || value.contains([' ', ']', '"']) { format!("\"{value}\"") } else { value }
}

/// The language that the classes or the data of an element name.
fn hint_of(tag: &Tag) -> Option<String> {
    let classes = tag.get("class").unwrap_or("").split_ascii_whitespace();
    let by_class = classes.clone().find_map(|c| {
        ["language-", "lang-", "highlight-source-", "highlight-", "brush:"].iter().find_map(|p| c.strip_prefix(p))
    });
    let found = tag.get("data-lang").or_else(|| tag.get("data-language")).or(by_class)?;
    Some(flat(found)).filter(|f| !f.is_empty() && f.len() <= 40 && f != "default")
}

fn language_of(tag: &Tag) -> Option<String> {
    let known = || {
        let mut classes = tag.get("class").unwrap_or("").split_ascii_whitespace();
        let name = classes.find(|c| matches!(*c, "rust" | "python" | "go" | "java" | "ruby" | "bash" | "sh"))?;
        Some(name.to_string())
    };
    hint_of(tag).or_else(known)
}
