use std::borrow::Cow;

const DEEPEST: usize = 256;
const MOST_COLUMNS: usize = 256;
const DEEPEST_TABLE: usize = 8;
const ABSENT_NOTE: &str = "(empty place = key absent)\n";

#[derive(PartialEq, Debug)]
enum Value<'a> {
    Scalar(Cow<'a, str>),
    Array(Vec<Value<'a>>),
    Object(Pairs<'a>),
}

/// The members of an object in their order, each key and value in its exact spelling.
type Pairs<'a> = Vec<(Cow<'a, str>, Value<'a>)>;

/// The members of several objects, one beside the other.
type Rows<'v, 'a> = Vec<&'v [(Cow<'a, str>, Value<'a>)]>;

fn quoted<'a>(bare: &str) -> Cow<'a, str> {
    Cow::Owned(format!("\"{bare}\""))
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    tables: bool,
}

impl<'a> Reader<'a> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn eat(&mut self, byte: u8) -> bool {
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn need(&mut self, byte: u8) -> Result<(), String> {
        if self.eat(byte) { Ok(()) } else { Err(self.broken()) }
    }

    fn broken(&self) -> String {
        format!("not valid JSON at byte {}", self.at)
    }

    fn string(&mut self) -> Result<&'a str, String> {
        let start = self.at;
        self.need(b'"')?;
        loop {
            match self.peek() {
                Some(b'"') => break,
                Some(b'\\') => {
                    self.at += 1;
                    match self.peek() {
                        Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => self.at += 1,
                        Some(b'u') => {
                            let hex = self.text.as_bytes().get(self.at + 1..self.at + 5);
                            if !hex.is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) {
                                return Err(self.broken());
                            }
                            self.at += 5;
                        }
                        _ => return Err(self.broken()),
                    }
                }
                Some(byte) if byte >= 0x20 => self.at += 1,
                _ => return Err(self.broken()),
            }
        }
        self.at += 1;
        Ok(&self.text[start..self.at])
    }

    fn scalar(&mut self) -> Result<&'a str, String> {
        if self.peek() == Some(b'"') {
            return self.string();
        }
        let start = self.at;
        for word in ["true", "false", "null"] {
            if self.text[self.at..].starts_with(word) {
                self.at += word.len();
                return Ok(word);
            }
        }
        let length = number_length(&self.text.as_bytes()[self.at..]).ok_or_else(|| self.broken())?;
        self.at += length;
        Ok(&self.text[start..self.at])
    }

    fn value(&mut self, depth: usize) -> Result<Value<'a>, String> {
        if depth > DEEPEST {
            return Err("nested too deeply".to_string());
        }
        self.space();
        if self.eat(b'{') {
            let mut pairs = Vec::new();
            self.space();
            while !self.eat(b'}') {
                if !pairs.is_empty() {
                    self.need(b',')?;
                    self.space();
                }
                let key = self.string()?;
                self.space();
                self.need(b':')?;
                pairs.push((Cow::Borrowed(key), self.value(depth + 1)?));
                self.space();
            }
            Ok(Value::Object(pairs))
        } else if self.peek() == Some(b'[') {
            if self.tables
                && let Some(count) = self.table_start()
            {
                return self.table(count, depth);
            }
            self.at += 1;
            let mut items = Vec::new();
            self.space();
            while !self.eat(b']') {
                if !items.is_empty() {
                    self.need(b',')?;
                }
                items.push(self.value(depth + 1)?);
                self.space();
            }
            Ok(Value::Array(items))
        } else {
            self.scalar().map(|raw| Value::Scalar(Cow::Borrowed(raw)))
        }
    }

    fn table_start(&mut self) -> Option<(usize, bool)> {
        let rest = &self.text[self.at + 1..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        let count = rest.get(..digits)?.parse().ok()?;
        let after = rest.get(digits..)?;
        let keyed = after.starts_with(":]{");
        if !keyed && !after.starts_with("]{") {
            return None;
        }
        self.at += 1 + digits + 1 + usize::from(keyed);
        Some((count, keyed))
    }

    fn columns(&mut self, depth: usize) -> Result<Vec<Column<'a>>, String> {
        if depth > DEEPEST {
            return Err("nested too deeply".to_string());
        }
        self.need(b'{')?;
        let mut columns = Vec::new();
        loop {
            let key = if self.peek() == Some(b'"') {
                Cow::Borrowed(self.string()?)
            } else {
                let start = self.at;
                while !matches!(self.peek(), None | Some(b',' | b'{' | b'}' | b'\n')) {
                    self.at += 1;
                }
                quoted(&self.text[start..self.at])
            };
            let inner = if self.peek() == Some(b'{') { self.columns(depth + 1)? } else { Vec::new() };
            columns.push(Column { key, inner });
            if columns.len() > MOST_COLUMNS {
                return Err(self.broken());
            }
            if self.eat(b'}') {
                return Ok(columns);
            }
            self.need(b',')?;
        }
    }

    fn table(&mut self, (count, keyed): (usize, bool), depth: usize) -> Result<Value<'a>, String> {
        let columns = self.columns(depth)?;
        self.need(b':')?;
        let mut rows = Vec::new();
        let mut names = Vec::new();
        for _ in 0..count {
            self.need(b'\n')?;
            if keyed {
                names.push(self.cell(depth)?.ok_or_else(|| self.broken())?);
                self.need(b',')?;
            }
            let mut first = true;
            rows.push(self.row(&columns, depth, &mut first)?);
        }
        if !self.eat(b'\n') && self.at < self.text.len() {
            return Err(self.broken());
        }
        if !keyed {
            return Ok(Value::Array(rows));
        }
        let mut pairs = Vec::new();
        for (name, row) in names.into_iter().zip(rows) {
            let Value::Scalar(name) = name else { return Err(self.broken()) };
            pairs.push((name, row));
        }
        Ok(Value::Object(pairs))
    }

    fn row(&mut self, columns: &[Column<'a>], depth: usize, first: &mut bool) -> Result<Value<'a>, String> {
        let mut pairs = Vec::new();
        for column in columns {
            let value = if column.inner.is_empty() {
                if !*first {
                    self.need(b',')?;
                }
                *first = false;
                self.cell(depth)?
            } else {
                Some(self.row(&column.inner, depth + 1, first)?)
            };
            if let Some(value) = value {
                pairs.push((column.key.clone(), value));
            }
        }
        Ok(Value::Object(pairs))
    }

    fn cell(&mut self, depth: usize) -> Result<Option<Value<'a>>, String> {
        match self.peek() {
            None | Some(b',' | b'\n') => Ok(None),
            Some(b'{' | b'[' | b'"') => {
                let tables = std::mem::replace(&mut self.tables, false);
                let value = self.value(depth + 1);
                self.tables = tables;
                value.map(Some)
            }
            _ => {
                let start = self.at;
                while !matches!(self.peek(), None | Some(b',' | b'\n')) {
                    self.at += 1;
                }
                let cell = &self.text[start..self.at];
                let plain =
                    matches!(cell, "true" | "false" | "null") || number_length(cell.as_bytes()) == Some(cell.len());
                Ok(Some(Value::Scalar(if plain { Cow::Borrowed(cell) } else { quoted(cell) })))
            }
        }
    }

    fn whole(&mut self) -> Result<Value<'a>, String> {
        let value = self.value(0)?;
        self.space();
        if self.at < self.text.len() {
            return Err(self.broken());
        }
        Ok(value)
    }
}

struct Column<'a> {
    key: Cow<'a, str>,
    inner: Vec<Column<'a>>,
}

fn number_length(bytes: &[u8]) -> Option<usize> {
    let digits = |from: usize| bytes[from.min(bytes.len())..].iter().take_while(|b| b.is_ascii_digit()).count();
    let mut at = usize::from(bytes.first() == Some(&b'-'));
    match bytes.get(at) {
        Some(b'0') => at += 1,
        Some(b'1'..=b'9') => at += digits(at),
        _ => return None,
    }
    if bytes.get(at) == Some(&b'.') && digits(at + 1) > 0 {
        at += 1 + digits(at + 1);
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(at + 1), Some(b'+' | b'-')));
        if digits(at + 1 + sign) > 0 {
            at += 1 + sign + digits(at + 1 + sign);
        }
    }
    Some(at)
}

/// A string that can stand without its quotes and still be told apart from every other value.
fn bare(raw: &str) -> Option<&str> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let first = inner.chars().next()?;
    let plain = !inner.contains([',', '"', '\\'])
        && !matches!(first, '{' | '[' | ' ')
        && !inner.ends_with(' ')
        && !matches!(inner, "true" | "false" | "null")
        && number_length(inner.as_bytes()) != Some(inner.len());
    plain.then_some(inner)
}

fn bare_key(raw: &str) -> Option<&str> {
    let inner = raw.strip_prefix('"')?.strip_suffix('"')?;
    let plain = !inner.is_empty()
        && !inner.contains([',', '"', '\\', '{', '}'])
        && !inner.starts_with(' ')
        && !inner.ends_with(' ');
    plain.then_some(inner)
}

fn compact(value: &Value, out: &mut String) {
    match value {
        Value::Scalar(raw) => out.push_str(raw),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                compact(item, out);
            }
            out.push(']');
        }
        Value::Object(pairs) => {
            out.push('{');
            for (index, (key, item)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(key);
                out.push(':');
                compact(item, out);
            }
            out.push('}');
        }
    }
}

/// The keys of several objects in one order that each of them follows, or nothing.
fn union<'v>(rows: &[&'v [(Cow<'_, str>, Value<'_>)]]) -> Option<Vec<&'v str>> {
    let mut all: Vec<&str> = Vec::new();
    for row in rows {
        let mut after = 0;
        for (key, _) in row.iter() {
            match all.iter().position(|known| known == key) {
                Some(at) if at >= after => after = at + 1,
                Some(_) => return None,
                None => {
                    all.insert(after, key.as_ref());
                    after += 1;
                }
            }
            if all.len() > MOST_COLUMNS {
                return None;
            }
        }
    }
    (!all.is_empty()).then_some(all)
}

struct Plan<'v> {
    key: &'v str,
    inner: Vec<Plan<'v>>,
}

fn find<'v, 'a>(row: &'v [(Cow<'a, str>, Value<'a>)], key: &str) -> Option<&'v Value<'a>> {
    row.iter().find(|(known, _)| known == key).map(|(_, value)| value)
}

fn plan<'v>(rows: &[&'v [(Cow<'_, str>, Value<'_>)]], depth: usize) -> Option<Vec<Plan<'v>>> {
    let keys = union(rows)?;
    let mut plans = Vec::new();
    for key in keys {
        let found: Vec<&Value> = rows.iter().filter_map(|row| find(row, key)).collect();
        let objects: Vec<&[(Cow<str>, Value)]> = found
            .iter()
            .filter_map(|value| match value {
                Value::Object(pairs) if !pairs.is_empty() => Some(pairs.as_slice()),
                _ => None,
            })
            .collect();
        let inner = if depth < 4 && objects.len() == rows.len() { plan(&objects, depth + 1) } else { None };
        plans.push(Plan { key, inner: inner.unwrap_or_default() });
    }
    Some(plans)
}

fn header(plans: &[Plan], out: &mut String) {
    out.push('{');
    for (index, column) in plans.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(bare_key(column.key).unwrap_or(column.key));
        if !column.inner.is_empty() {
            header(&column.inner, out);
        }
    }
    out.push('}');
}

fn cells(plans: &[Plan], row: &[(Cow<str>, Value)], out: &mut String, first: &mut bool, absent: &mut bool) {
    for column in plans {
        let value = find(row, column.key);
        match value {
            Some(Value::Object(pairs)) if !column.inner.is_empty() => cells(&column.inner, pairs, out, first, absent),
            _ => {
                if !*first {
                    out.push(',');
                }
                *first = false;
                match value {
                    None => *absent = true,
                    Some(Value::Scalar(raw)) => out.push_str(bare(raw).unwrap_or(raw)),
                    Some(value) => compact(value, out),
                }
            }
        }
    }
}

fn table(names: Option<&[&str]>, rows: &[&[(Cow<str>, Value)]], absent: &mut bool) -> Option<String> {
    if rows.len() < 2 {
        return None;
    }
    let plans = plan(rows, 0)?;
    let mut out = format!("[{}{}]", rows.len(), if names.is_some() { ":" } else { "" });
    header(&plans, &mut out);
    out.push(':');
    for (index, row) in rows.iter().enumerate() {
        out.push('\n');
        if let Some(names) = names {
            out.push_str(bare(names[index]).unwrap_or(names[index]));
            out.push(',');
        }
        let mut first = true;
        cells(&plans, row, &mut out, &mut first, absent);
    }
    out.push('\n');
    Some(out)
}

fn objects<'v, 'a>(values: impl Iterator<Item = &'v Value<'a>>) -> Option<Rows<'v, 'a>>
where
    'a: 'v,
{
    values
        .map(|value| match value {
            Value::Object(pairs) => Some(pairs.as_slice()),
            _ => None,
        })
        .collect()
}

/// Writes a value with tables wherever a table is shorter than JSON without spaces.
fn write(value: &Value, out: &mut String, absent: &mut bool, depth: usize, gaps: bool) {
    let start = out.len();
    let mut missing = false;
    let made = match value {
        _ if depth > DEEPEST_TABLE => None,
        Value::Array(items) => objects(items.iter()).and_then(|rows| table(None, &rows, &mut missing)),
        Value::Object(pairs) => objects(pairs.iter().map(|(_, value)| value)).and_then(|rows| {
            let names: Vec<&str> = pairs.iter().map(|(name, _)| name.as_ref()).collect();
            table(Some(&names), &rows, &mut missing)
        }),
        Value::Scalar(_) => None,
    };
    match value {
        Value::Scalar(raw) => out.push_str(raw),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write(item, out, absent, depth + 1, gaps);
            }
            out.push(']');
        }
        Value::Object(pairs) => {
            out.push('{');
            for (index, (key, item)) in pairs.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(key);
                out.push(':');
                write(item, out, absent, depth + 1, gaps);
            }
            out.push('}');
        }
    }
    if let Some(made) = made
        && (gaps || !missing)
        && made.len() < out.len() - start
    {
        out.truncate(start);
        out.push_str(&made);
        *absent |= missing;
    }
}

fn parse(text: &str, tables: bool) -> Result<Value<'_>, String> {
    Reader { text, at: 0, tables }.whole()
}

fn read_short(text: &str) -> Result<Value<'_>, String> {
    parse(text.strip_prefix(ABSENT_NOTE).unwrap_or(text), true)
}

fn text(input: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(input).map_err(|_| "not UTF-8 text".to_string())
}

/// JSON as a shorter text that `back` turns into the same values again.
pub fn shorten(input: &[u8]) -> Result<String, String> {
    let original = parse(text(input)?, false)?;
    let mut body = String::new();
    let mut absent = false;
    write(&original, &mut body, &mut absent, 0, true);
    let mut out = if absent { format!("{ABSENT_NOTE}{body}") } else { body };
    if absent {
        let mut whole = String::new();
        write(&original, &mut whole, &mut absent, 0, false);
        if whole.len() <= out.len() {
            out = whole;
        }
    }
    if read_short(&out)? != original {
        return Err(format!("the check found a difference in {out:?}"));
    }
    if out.len() > input.len() {
        return Err("it would not be shorter".to_string());
    }
    Ok(out)
}

/// The JSON, without spaces, that `shorten` made its text from.
pub fn back(input: &[u8]) -> Result<String, String> {
    let value = read_short(text(input)?)?;
    let mut out = String::new();
    compact(&value, &mut out);
    if parse(&out, false)? != value {
        return Err("the check found a difference".to_string());
    }
    Ok(out)
}
