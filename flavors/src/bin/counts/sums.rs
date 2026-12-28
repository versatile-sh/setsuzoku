//! What `wc -l` prints for more than one file: only the first line keeps the space that makes a column.

use crate::parts::Part;

/// The last line. Its number is the sum of the ones above it, so nothing else is taken for a count.
const TOTAL: &str = "total";
/// Two files and their sum.
const FEW: usize = 3;
const MOST: usize = 2000;

struct Row<'a> {
    space: usize,
    number: &'a str,
    /// The name with the space before it.
    name: &'a str,
}

pub fn find(lines: &[&str], is_path: impl Fn(&str) -> bool) -> Vec<Part> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let Some(rows) = rows(&lines[at..], |row, first| row.space + row.number.len() == width(first)) else {
            at += 1;
            continue;
        };
        let end = at + rows.len();
        let short = std::iter::once(lines[at].to_string()).chain(rows[1..].iter().map(thin)).collect::<Vec<_>>();
        let is_ours = rows[..rows.len() - 1].iter().all(|row| is_path(&row.name[1..]));
        if is_ours && rows[1..].iter().any(|row| row.space > 0) {
            parts.push(Part { lines: at..end, short });
        }
        at = end;
    }
    parts
}

fn width(row: &Row) -> usize {
    row.space + row.number.len()
}

fn thin(row: &Row) -> String {
    format!("{}{}", row.number, row.name)
}

fn row(line: &str) -> Option<Row<'_>> {
    let rest = line.trim_start_matches(' ');
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let (number, name) = rest.split_at(digits);
    let is_row = (1..=15).contains(&digits) && name.len() > 1 && name.starts_with(' ');
    is_row.then_some(Row { space: line.len() - rest.len(), number, name })
}

/// The rows at the start of the lines, up to the one that says their sum.
fn rows<'a>(lines: &[&'a str], suits: impl Fn(&Row, &Row) -> bool) -> Option<Vec<Row<'a>>> {
    let mut rows: Vec<Row> = Vec::new();
    let mut sum = 0_u64;
    for line in lines.iter().take(MOST) {
        let row = row(line)?;
        let number: u64 = row.number.parse().ok()?;
        if rows.first().is_some_and(|first| !suits(&row, first)) {
            return None;
        }
        let is_total = &row.name[1..] == TOTAL && number == sum && rows.len() + 1 >= FEW;
        rows.push(row);
        if is_total {
            return Some(rows);
        }
        sum += number;
    }
    None
}

/// Reads one list that `find` wrote: the first line says how wide the column was.
pub fn back(lines: &[&str]) -> Option<(usize, Vec<String>)> {
    let rows = rows(lines, |row, first| row.space == 0 && row.number.len() <= width(first))?;
    let wide = width(&rows[0]);
    Some((rows.len(), rows.iter().map(|row| format!("{:>wide$}{}", row.number, row.name)).collect()))
}
