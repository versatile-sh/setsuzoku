//! How wide the tables get when JSON is written as tables, told from the JSON itself.

use serde::de::IgnoredAny;

const MOST_COLUMNS: usize = 256;
const DEEPEST_TABLE: usize = 8;
const DEEPEST_COLUMN: usize = 4;
/// The bytes of the note that stands over tables with empty places.
const NOTE: usize = 27;

type Pairs<'a> = Vec<(&'a str, Value<'a>)>;

/// JSON with every key, text and number in its exact spelling.
enum Value<'a> {
    Scalar(&'a str),
    Array(Vec<Value<'a>>),
    Object(Pairs<'a>),
}

/// The columns of the widest table that valid JSON gets when each list becomes a table where that is shorter than JSON
/// without spaces. It is 0 when nothing becomes a table.
pub fn widest(json: &str) -> usize {
    let value = Reader { text: json, at: 0 }.value();
    let mut gaps = false;
    let short = written(&value, 0, true, &mut gaps);
    if gaps {
        let whole = written(&value, 0, false, &mut gaps);
        if whole.bytes <= short.bytes + NOTE {
            return whole.widest;
        }
    }
    short.widest
}

/// Reads JSON that is known to be valid.
struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    /// The next byte after spaces, commas and colons, which valid JSON has only where they belong.
    fn next(&mut self) -> u8 {
        let rest = &self.text.as_bytes()[self.at..];
        self.at += rest.iter().take_while(|byte| b" \t\r\n,:".contains(byte)).count();
        self.text.as_bytes().get(self.at).copied().unwrap_or(b']')
    }

    fn value(&mut self) -> Value<'a> {
        match self.next() {
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                while self.next() != b']' {
                    items.push(self.value());
                }
                self.at += 1;
                Value::Array(items)
            }
            b'{' => {
                self.at += 1;
                let mut pairs = Vec::new();
                while !matches!(self.next(), b'}' | b']') {
                    pairs.push((self.scalar(), self.value()));
                }
                self.at += 1;
                Value::Object(pairs)
            }
            _ => Value::Scalar(self.scalar()),
        }
    }

    fn scalar(&mut self) -> &'a str {
        let start = self.at;
        let rest = &self.text.as_bytes()[start..];
        let mut escaped = false;
        let length = if rest.first() == Some(&b'"') {
            let inside = rest[1..].iter().take_while(|byte| {
                let ends = **byte == b'"' && !escaped;
                escaped = **byte == b'\\' && !escaped;
                !ends
            });
            (inside.count() + 2).min(rest.len())
        } else {
            rest.iter().take_while(|byte| !b" \t\r\n,:]}".contains(byte)).count()
        };
        self.at += length;
        &self.text[start..self.at]
    }
}

/// A column with its key, and the columns inside of it when every row has an object there.
struct Column<'a> {
    key: &'a str,
    inner: Vec<Column<'a>>,
}

struct Size {
    bytes: usize,
    widest: usize,
}

fn commas(values: usize) -> usize {
    values.saturating_sub(1)
}

/// The bytes of a value without spaces.
fn dense(value: &Value) -> usize {
    match value {
        Value::Scalar(raw) => raw.len(),
        Value::Array(items) => 2 + commas(items.len()) + items.iter().map(dense).sum::<usize>(),
        Value::Object(pairs) => {
            2 + commas(pairs.len()) + pairs.iter().map(|(key, value)| key.len() + 1 + dense(value)).sum::<usize>()
        }
    }
}

/// The size of a value with tables wherever they are shorter. `gaps` allows tables with empty places, and `found`
/// says whether there was one.
fn written(value: &Value, depth: usize, gaps: bool, found: &mut bool) -> Size {
    let mut plain = Size { bytes: 2, widest: 0 };
    let mut add = |bytes: usize, value: &Value, found: &mut bool| {
        let part = written(value, depth + 1, gaps, found);
        plain.bytes += bytes + part.bytes;
        plain.widest = plain.widest.max(part.widest);
    };
    let (names, rows): (Option<Vec<&str>>, Vec<&Value>) = match value {
        Value::Scalar(raw) => return Size { bytes: raw.len(), widest: 0 },
        Value::Array(items) => {
            items.iter().for_each(|item| add(0, item, found));
            (None, items.iter().collect())
        }
        Value::Object(pairs) => {
            pairs.iter().for_each(|(key, item)| add(key.len() + 1, item, found));
            (Some(pairs.iter().map(|(key, _)| *key).collect()), pairs.iter().map(|(_, item)| item).collect())
        }
    };
    plain.bytes += commas(rows.len());
    let mut missing = false;
    let made = if depth > DEEPEST_TABLE { None } else { table(names.as_deref(), &rows, &mut missing) };
    match made {
        Some(table) if (gaps || !missing) && table.bytes < plain.bytes => {
            *found |= missing;
            table
        }
        _ => plain,
    }
}

fn table(names: Option<&[&str]>, rows: &[&Value], missing: &mut bool) -> Option<Size> {
    let rows: Vec<&Pairs> = rows.iter().map(|row| members(row)).collect::<Option<_>>()?;
    let columns = if rows.len() < 2 { return None } else { columns(&rows, 0)? };
    let cells: usize = rows.iter().map(|row| cells(&columns, row, missing)).sum();
    let named = names.map_or(0, |names| 1 + names.iter().map(|name| cell(name) + 1).sum::<usize>());
    let widest = leaves(&columns);
    let breaks = rows.len() + 1;
    let between = rows.len() * (widest - 1);
    let bytes = 3 + rows.len().to_string().len() + header(&columns) + named + cells + between + breaks;
    Some(Size { bytes, widest })
}

fn members<'v, 'a>(value: &'v Value<'a>) -> Option<&'v Pairs<'a>> {
    if let Value::Object(pairs) = value { Some(pairs) } else { None }
}

fn find<'v, 'a>(row: &'v Pairs<'a>, key: &str) -> Option<&'v Value<'a>> {
    row.iter().find(|(known, _)| *known == key).map(|(_, value)| value)
}

/// The columns of several rows in one order that each of them follows, or nothing.
fn columns<'a>(rows: &[&Pairs<'a>], depth: usize) -> Option<Vec<Column<'a>>> {
    let mut keys: Vec<&str> = Vec::new();
    for row in rows {
        let mut after = 0;
        for (key, _) in row.iter() {
            match keys.iter().position(|known| known == key) {
                Some(at) if at < after => return None,
                Some(at) => after = at + 1,
                None => {
                    keys.insert(after, key);
                    after += 1;
                }
            }
            if keys.len() > MOST_COLUMNS {
                return None;
            }
        }
    }
    let column = |key| {
        let inside = |row: &&Pairs<'a>| find(row, key).and_then(members).is_some_and(|pairs| !pairs.is_empty());
        let nested = depth < DEEPEST_COLUMN && rows.iter().all(inside);
        let objects: Vec<&Pairs> = rows.iter().filter(|_| nested).filter_map(|row| members(find(row, key)?)).collect();
        Column { key, inner: columns(&objects, depth + 1).unwrap_or_default() }
    };
    (!keys.is_empty()).then(|| keys.into_iter().map(column).collect())
}

/// The columns that hold a value and not other columns.
fn leaves(columns: &[Column]) -> usize {
    columns.iter().map(|column| if column.inner.is_empty() { 1 } else { leaves(&column.inner) }).sum()
}

fn header(columns: &[Column]) -> usize {
    let one = |column: &Column| key(column.key) + if column.inner.is_empty() { 0 } else { header(&column.inner) };
    2 + commas(columns.len()) + columns.iter().map(one).sum::<usize>()
}

fn cells(columns: &[Column], row: &Pairs, missing: &mut bool) -> usize {
    let mut bytes = 0;
    for column in columns {
        bytes += match find(row, column.key) {
            Some(Value::Object(pairs)) if !column.inner.is_empty() => cells(&column.inner, pairs, missing),
            Some(Value::Scalar(raw)) => cell(raw),
            Some(value) => dense(value),
            None => {
                *missing = true;
                0
            }
        };
    }
    bytes
}

/// The bytes of a value in a row. A text loses its quotes when it still cannot be taken for anything else.
fn cell(raw: &str) -> usize {
    bare(raw, |text| !text.starts_with(['{', '[']) && serde_json::from_str::<IgnoredAny>(text).is_err())
}

/// The bytes of a key over a column.
fn key(raw: &str) -> usize {
    bare(raw, |text| !text.contains(['{', '}']))
}

fn bare(raw: &str, clear: impl Fn(&str) -> bool) -> usize {
    let inner = raw.strip_prefix('"').and_then(|text| text.strip_suffix('"'));
    let plain = |text: &&str| {
        !(text.is_empty() || text.contains([',', '"', '\\']) || text.starts_with(' ') || text.ends_with(' '))
    };
    inner.filter(plain).filter(|text| clear(text)).map_or(raw.len(), str::len)
}

#[cfg(test)]
mod tests {
    use super::widest;

    fn list(columns: usize) -> String {
        let row = |n: usize| (0..columns).map(|c| format!("\"key{c}\": {n}")).collect::<Vec<_>>().join(", ");
        format!("[ {{ {} }}, {{ {} }}, {{ {} }} ]", row(1), row(2), row(3))
    }

    #[test]
    fn a_table_is_as_wide_as_its_values_in_one_row() {
        for columns in [1, 9, 10, 200, 256] {
            assert_eq!(widest(&list(columns)), columns);
            assert_eq!(widest(&format!("{{\"in\": {{\"side\": {}}}}}", list(columns))), columns);
        }
        assert_eq!(widest(&list(257)), 0, "too many for a table");
    }

    #[test]
    fn values_inside_of_a_column_count_and_the_column_around_them_does_not() {
        let row = r#"{"name":"x","at":{"line":1,"place":{"from":2,"to":3}},"more":4}"#;
        assert_eq!(widest(&format!("[{row},{row},{row}]")), 5);
        assert_eq!(widest(&format!("{{\"a\":{row},\"b\":{row},\"c\":{row}}}")), 5);
    }

    #[test]
    fn a_place_that_only_some_rows_fill_counts_where_that_table_is_shorter() {
        let row = r#"{"the first value":1,"the second value":2}"#;
        let more = r#"{"the first value":1,"the third value":3}"#;
        assert_eq!(widest(&format!("[{row},{row},{more},{row}]")), 3);
        assert_eq!(widest(r#"[{"a":1,"b":2},{"a":1,"c":3}]"#), 0);
    }

    #[test]
    fn the_widest_of_several_tables_counts() {
        assert_eq!(widest(&format!("{{\"a\": {}, \"b\": {}, \"c\": {}}}", list(2), list(12), list(3))), 12);
    }

    #[test]
    fn a_text_without_a_table_has_no_columns() {
        for text in ["{}", "[]", "[1, 2, 3]", "[{}, {}]", r#"["[2]{a,b}:", "\"", "\\"]"#, r#"[{"a":1}]"#] {
            assert_eq!(widest(text), 0, "{text}");
        }
        assert_eq!(widest(r#"[{"one":1,"two":2},{"two":1,"one":2},{"one":1,"two":2}]"#), 0, "two orders");
    }
}
