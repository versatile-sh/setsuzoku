//! Draws the screen. Black, white and the pink of the mark; green, yellow and red are for results only.

use super::app::{App, Mode, Order, Zone};
use crate::board::{Form, Group, Row};
use crate::text::NAME;
use ratatui::Frame;
use ratatui::crossterm::event::KeyCode;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

/// The two leaves of the mark: `a` is the colour of the text, `b` is pink.
const MARK: [&str; 8] =
    [".aaaa.....", "aaaaaa....", "aaaaaa.bb.", "aaaa..bbbb", "aaaa..bbbb", ".aa.bbbbbb", "....bbbbbb", ".....bbbb."];
const WIDEST: u16 = 150;

#[derive(Clone, Copy)]
pub struct Theme {
    pink: Color,
    good: Color,
    warn: Color,
    bad: Color,
    colour: bool,
    /// The one ground of the chosen row, and the colours of a result on it.
    chosen: Style,
    chosen_good: Color,
    chosen_warn: Color,
}

impl Theme {
    pub fn new(colour: bool, many: u32) -> Theme {
        if !colour {
            let plain = Color::Reset;
            let chosen = Style::new().add_modifier(Modifier::REVERSED);
            return Theme {
                pink: plain,
                good: plain,
                warn: plain,
                bad: plain,
                colour,
                chosen,
                chosen_good: plain,
                chosen_warn: plain,
            };
        }
        let [pink, ink, ground, chosen_good, chosen_warn] = match many {
            16_777_216 => [(255, 109, 155), (24, 24, 28), (222, 222, 228), (17, 99, 41), (125, 78, 0)]
                .map(|(r, g, b)| Color::Rgb(r, g, b)),
            256 => [204, 234, 253, 22, 94].map(Color::Indexed),
            _ => [Color::Magenta, Color::Black, Color::Gray, Color::Green, Color::Yellow],
        };
        let chosen = Style::new().fg(ink).bg(ground);
        Theme {
            pink,
            good: Color::Green,
            warn: Color::Yellow,
            bad: Color::Red,
            colour,
            chosen,
            chosen_good,
            chosen_warn,
        }
    }

    pub fn of_terminal() -> Theme {
        let set = |name: &str| std::env::var(name).unwrap_or_default();
        let many = if ["truecolor", "24bit"].contains(&set("COLORTERM").as_str()) {
            16_777_216
        } else if set("TERM").contains("256color") {
            256
        } else {
            16
        };
        Theme::new(set("NO_COLOR").is_empty(), many)
    }

    fn pink(self) -> Style {
        Style::new().fg(self.pink)
    }
}

fn dim() -> Style {
    Style::new().add_modifier(Modifier::DIM)
}

fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

pub fn draw(frame: &mut Frame, app: &mut App, theme: Theme) {
    app.zones.clear();
    let mut area = frame.area();
    area.width = area.width.min(WIDEST);
    if area.width < 40 || area.height < 10 {
        let text = "Make the window larger, or press q.";
        frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), area);
        return;
    }
    let two = area.width >= 80 && area.height >= 20;
    let hints = hints(app, area.width);
    let foot = hints.last().map_or(1, |(at, ..)| at.1 + 1);
    let [head, body, note, foot] = Layout::vertical([
        Constraint::Length(if two { 5 } else { 2 }),
        Constraint::Min(4),
        Constraint::Length(if two { 2 } else { 1 }),
        Constraint::Length(foot),
    ])
    .areas(area);
    header(frame, app, theme, head);
    if two {
        let wide = (body.width * 11 / 20 + 4).min(74);
        let [left, _, right] =
            Layout::horizontal([Constraint::Length(wide), Constraint::Length(1), Constraint::Min(20)]).areas(body);
        list(frame, app, theme, left);
        detail(frame, app, theme, right);
    } else {
        list(frame, app, theme, body);
    }
    note_line(frame, app, theme, note);
    keys(frame, app, theme, foot, &hints);
    overlay(frame, app, theme, body.union(note));
}

fn mark(theme: Theme) -> Vec<Line<'static>> {
    let cells = |top: u8, bottom: u8| -> Span<'static> {
        let first = Style::new();
        let second = theme.pink();
        match (top, bottom) {
            (b'.', b'.') => Span::raw(" "),
            (b'a', b'a') => Span::styled("█", first),
            (b'b', b'b') => Span::styled(if theme.colour { "█" } else { "▒" }, second),
            (b'a', b'.') => Span::styled("▀", first),
            (b'.', b'a') => Span::styled("▄", first),
            (b'b', b'.') => Span::styled("▀", second),
            (b'.', b'b') => Span::styled("▄", second),
            (b'a', _) if theme.colour => Span::styled("▀", first.bg(theme.pink)),
            (_, b'a') if theme.colour => Span::styled("▄", first.bg(theme.pink)),
            _ => Span::raw("█"),
        }
    };
    MARK.chunks(2)
        .map(|pair| Line::from(pair[0].bytes().zip(pair[1].bytes()).map(|(t, b)| cells(t, b)).collect::<Vec<_>>()))
        .collect()
}

fn header(frame: &mut Frame, app: &mut App, theme: Theme, area: Rect) {
    let board = &app.board;
    let mut title = NAME.to_string();
    title[..1].make_ascii_uppercase();
    let compact = area.height < 4;
    let narrow = area.width < 56;
    let age = match (&board.table, &board.tested, &board.taken) {
        _ if !board.checked && narrow => "checking …".to_string(),
        _ if !board.checked => "checking the programs …".into(),
        (None, ..) => "no table".into(),
        (Some((_, true)), ..) => "an INVENTED table".into(),
        (_, Some(day), _) | (_, None, Some(day)) if narrow => day.clone(),
        (_, Some(day), _) => format!("tested {day}"),
        (_, None, Some(day)) => format!("table taken {day}"),
        _ => "a table".into(),
    };
    let warned = bold().patch(theme.pink());
    let state = if board.off {
        Line::from(Span::styled("Everything is switched off. o switches it on.", warned))
    } else {
        let mut spans = vec![
            Span::styled(format!("{} on", board.count(Group::On)), bold()),
            Span::styled(format!(" · {} ask you", board.count(Group::Asks)), dim()),
        ];
        if !compact && !narrow {
            spans.push(Span::styled(format!(" · {} ours", board.ours()), dim()));
        }
        if compact && board.stale {
            spans.push(Span::styled(" · r: a program changed", warned));
        } else {
            spans.push(Span::styled(format!(" · {age}"), dim()));
        }
        Line::from(spans)
    };
    let stale = board.stale;
    let choice = |chosen: bool, words: &'static str| {
        let (mark, style) = if chosen { ("● ", theme.pink().patch(bold())) } else { ("○ ", dim()) };
        [Span::styled(mark, style), Span::styled(words, if chosen { bold() } else { dim() })]
    };
    let pair = |first: bool, [one, other]: [&'static str; 2], key: &'static str| {
        let mut spans = choice(first, one).to_vec();
        spans.push(Span::raw("   "));
        spans.extend(choice(!first, other));
        spans.push(Span::styled(format!("   {key}"), bold().patch(theme.pink())));
        Line::from(spans)
    };
    let words =
        if narrow { ["proven only", "also shorter"] } else { ["only what is proven", "also what is only shorter"] };
    let policy = pair(!board.commands, words, "p");
    let order = pair(app.order == Order::State, ["by state", "by what you do"], "c");
    if compact {
        let mut first = vec![Span::styled(format!("{title} · "), bold())];
        first.extend(state.spans);
        frame.render_widget(Paragraph::new(vec![Line::from(first), policy]), area);
        if stale {
            app.zones.push((Rect { height: 1, ..area }, Zone::Key(KeyCode::Char('r'))));
        }
        return;
    }
    let [left, right] = Layout::horizontal([Constraint::Length(13), Constraint::Min(0)]).areas(area);
    frame.render_widget(Paragraph::new(mark(theme)), Rect { x: left.x + 1, ..left });
    let mut name = vec![Span::styled(title, bold())];
    if stale {
        name.push(Span::styled("   A program changed. r takes it in now.", warned));
    }
    let words = vec![Line::from(name), state, order, policy];
    frame.render_widget(Paragraph::new(words), right);
    let line = |y: u16| Rect { y: right.y + y, height: 1, ..right };
    if stale {
        app.zones.push((line(0), Zone::Key(KeyCode::Char('r'))));
    }
    app.zones.push((line(2), Zone::Key(KeyCode::Char('c'))));
    app.zones.push((line(3), Zone::Key(KeyCode::Char('p'))));
}

fn gain_style(theme: Theme, group: Group) -> Style {
    match group {
        Group::On => Style::new().fg(theme.good),
        Group::Asks => Style::new().fg(theme.warn),
        _ => dim(),
    }
}

fn cut(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count <= width {
        return format!("{text}{}", " ".repeat(width - count));
    }
    let mut short: String = text.chars().take(width.saturating_sub(1)).collect();
    short.push('…');
    short
}

fn list(frame: &mut Frame, app: &mut App, theme: Theme, area: Rect) {
    let rows = app.visible();
    let width = usize::from(area.width);
    let gain = 9;
    let ours = if width >= 38 && app.board.rows.iter().any(|row| row.ours) { 5 } else { 0 };
    let room = width.saturating_sub(gain + 4 + ours);
    // Measured over all rows, so that the columns stand still while somebody searches.
    let longest = app.board.rows.iter().map(|row| row.command.chars().count()).max().unwrap_or(0);
    let command = if width >= 38 { (longest + 1).min(room.saturating_sub(9)) } else { room };
    let tool = room - command;
    let mut lines: Vec<(Line, Option<usize>)> = Vec::new();
    let under = |row: &Row| match app.order {
        Order::State => row.group.title().to_string(),
        Order::Category => row.category.map_or_else(|| "Other".into(), |category| category.to_string()),
    };
    let mut before = None;
    let mut chosen = 0;
    let spaced = area.height >= 10;
    for (place, row) in rows.iter().enumerate() {
        let title = under(row);
        if before.as_ref() != Some(&title) {
            if spaced && before.is_some() {
                lines.push((Line::default(), None));
            }
            let all: Vec<_> = rows.iter().filter(|r| under(r) == title).collect();
            let on = all.iter().filter(|r| r.group == Group::On).count();
            let mut count = format!("  {}", all.len());
            if app.order == Order::Category && on > 0 {
                count = format!("  {on} of {} on", all.len());
            }
            lines.push((
                Line::from(vec![Span::styled(title.clone(), bold().patch(theme.pink())), Span::styled(count, dim())]),
                None,
            ));
            before = Some(title);
        }
        let here = place == app.selected;
        if here {
            chosen = lines.len();
        }
        let [mark, text, way, number] = if here {
            let on = match row.group {
                Group::On => theme.chosen.fg(theme.chosen_good),
                Group::Asks => theme.chosen.fg(theme.chosen_warn),
                _ => theme.chosen,
            };
            let number = if theme.colour { on.add_modifier(Modifier::BOLD) } else { theme.chosen };
            [theme.chosen, theme.chosen, theme.chosen, number]
        } else {
            let mark = if row.group == Group::On { theme.pink() } else { Style::new() };
            [mark, Style::new(), dim(), gain_style(theme, row.group)]
        };
        let mut spans =
            vec![Span::styled(format!(" {} ", row.group.mark()), mark), Span::styled(cut(&row.command, command), text)];
        let brief = row.brief.filter(|_| width >= 38);
        let end = brief.map_or(gain, |word| (word.chars().count() + 1).max(gain));
        if tool > 0 {
            spans.push(Span::styled(format!(" {}", cut(&row.way, (tool + gain).saturating_sub(end + 1))), way));
        }
        let less = row.gain.as_ref().map_or_else(|| brief.unwrap_or_default().to_string(), |g| g.total.clone());
        spans.push(Span::styled(format!("{less:>end$}"), number));
        let own = if row.ours && ours > 0 { "ours" } else { "" };
        spans.push(Span::styled(format!("{own:>ours$} "), way));
        lines.push((Line::from(spans), Some(place)));
    }
    let height = usize::from(area.height);
    let top = if chosen + 2 > height { (chosen + 2 - height).min(lines.len().saturating_sub(height)) } else { 0 };
    if rows.is_empty() {
        let why = if app.filter.is_empty() {
            format!(
                "One command sets up everything that we recommend:\n\n  {NAME} start\n\nNo tool is installed yet. Press q, and run it."
            )
        } else {
            "Nothing matches. Esc shows all.".into()
        };
        frame.render_widget(Paragraph::new(why).wrap(Wrap { trim: true }), area);
        return;
    }
    let below = lines.len().saturating_sub(top + height);
    let hidden = rows.len().saturating_sub(app.selected + 1);
    let mut zones = Vec::new();
    for (y, (line, place)) in lines.into_iter().skip(top).take(height - usize::from(below > 0)).enumerate() {
        let at = Rect { x: area.x, y: area.y + y as u16, width: area.width, height: 1 };
        frame.render_widget(Paragraph::new(line), at);
        if let Some(place) = place {
            zones.push((at, Zone::Row(place)));
            zones.push((Rect { width: 3, ..at }, Zone::Mark(place)));
        }
    }
    app.zones.extend(zones);
    if below > 0 {
        let more = Span::styled(format!("   ↓ more, {hidden} after this one"), dim());
        frame.render_widget(Paragraph::new(more), Rect { y: area.bottom() - 1, height: 1, ..area });
    }
}

fn bar(left: f64, width: usize) -> String {
    let full = ((width as f64) * left.min(100.0) / 100.0).round() as usize;
    format!("{}{}", "█".repeat(full), "░".repeat(width.saturating_sub(full)))
}

fn field(name: &str, value: impl Into<String>, style: Style) -> Line<'static> {
    Line::from(vec![Span::styled(format!("{name:<10}"), dim()), Span::styled(value.into(), style)])
}

fn switched(row: &Row) -> Option<String> {
    row.hand.map(|on| {
        let mine = if on { "on" } else { "off" };
        format!("Switched {mine} by you, not by the table. Space goes on.")
    })
}

fn about(row: &Row, theme: Theme, width: usize) -> Vec<Line<'static>> {
    let verb = match row.form {
        Form::Command => "you run",
        Form::Paste => "you paste",
        Form::Question => "you ask",
        Form::Session => "it starts",
        Form::Start => "you run",
    };
    let asked = row.command.trim_start_matches("paste ").trim_start_matches("ask ");
    let mut lines = vec![
        Line::from(Span::styled(row.title.clone().unwrap_or_else(|| row.command.clone()), bold())),
        Line::from(vec![
            Span::styled(format!("{} {} ", row.group.mark(), row.group.title()), theme.pink()),
            Span::styled(format!("· {} {}{}", row.tool, row.version, if row.ours { " · ours" } else { "" }), dim()),
        ]),
        Line::default(),
        field(verb, asked, Style::new()),
        field("it runs", row.runs.clone(), bold()),
    ];
    if let Some(gain) = &row.gain {
        let size = width.saturating_sub(17).clamp(8, 30);
        let what = if gain.jobs { "a whole job costs" } else { "your agent reads" };
        lines.push(Line::default());
        lines.push(Line::from(Span::styled(what, dim())));
        lines.push(field("before", format!("{} 100%", bar(100.0, size)), dim()));
        let style = gain_style(theme, row.group);
        lines.push(field("after", format!("{} {:.0}%", bar(gain.left, size), gain.left), style));
        lines.push(Line::from(Span::styled(format!("{}, a typical one {}", gain.total, gain.typical), style)));
    }
    lines.push(Line::default());
    let lost = match row.lost.as_str() {
        "nothing" => theme.good,
        "not known" => Color::Reset,
        _ if row.loss.is_some() => theme.warn,
        _ => theme.bad,
    };
    lines.push(field("lost", row.lost.clone(), Style::new().fg(lost)));
    if let Some((with, without, of)) = row.right {
        let style = Style::new().fg(if with < without { theme.warn } else { theme.good });
        lines.push(field("answers", format!("{with} of {of} right with it, {without} of {of} without"), style));
    } else if let Some(answers) = row.answers {
        lines.push(field("answers", answers, Style::new()));
    }
    if let Some(problem) = &row.problem {
        lines.push(field("why", format!("cannot run: {problem}"), Style::new().fg(theme.bad)));
    } else if row.hand.is_none() && row.short != "proven" {
        lines.push(field("why", row.short, Style::new()));
    }
    if let Some((command, group)) = &row.twin {
        lines.push(field("also", format!("{command} ({})", group.title().to_lowercase()), dim()));
    }
    if let Some(text) = switched(row) {
        lines.push(Line::from(Span::styled(text, bold())));
    }
    lines
}

fn detail(frame: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let block = Block::new().borders(Borders::LEFT).border_style(dim()).padding(ratatui::widgets::Padding::left(1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(row) = app.current() else { return };
    let mut lines = about(row, theme, usize::from(inner.width));
    lines.push(Line::default());
    lines.push(Line::from(Span::styled("enter: why, and the proof", dim())));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}

fn note_line(frame: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let line = match (&app.mode, &app.note) {
        (Mode::Search, _) => Line::from(vec![Span::styled("/", theme.pink()), Span::raw(app.filter.clone() + "▏")]),
        (_, Some((refused, text))) => {
            let mark = if *refused { "! " } else { "» " };
            Line::from(vec![Span::styled(mark, theme.pink()), Span::raw(text.clone())])
        }
        _ => Line::default(),
    };
    frame.render_widget(Paragraph::new(line).wrap(Wrap { trim: true }), area);
}

/// A key, what it does, and what a click on it presses.
type Hint = (&'static str, &'static str, KeyCode);

/// The keys that count now, each with its place: the column and the line.
fn hints(app: &App, width: u16) -> Vec<((u16, u16), Hint)> {
    let stale = app.board.stale.then_some(("r", "renew", KeyCode::Char('r')));
    let mut shown: Vec<Hint> = match app.mode {
        Mode::Confirm { .. } => vec![("y", "yes", KeyCode::Char('y')), ("n", "no", KeyCode::Char('n'))],
        Mode::Look { .. } => vec![("y", "use it", KeyCode::Char('y')), ("n", "keep mine", KeyCode::Char('n'))],
        Mode::Proof | Mode::Help => vec![("esc", "close", KeyCode::Esc), ("↑↓", "scroll", KeyCode::Down)],
        Mode::Search => vec![("enter", "keep", KeyCode::Enter), ("esc", "show all", KeyCode::Esc)],
        Mode::Place(_) => vec![("enter", "look", KeyCode::Enter), ("esc", "cancel", KeyCode::Esc)],
        Mode::Browse if width < 44 => vec![
            ("space", "set", KeyCode::Char(' ')),
            ("↵", "open", KeyCode::Enter),
            ("a", "yes", KeyCode::Char('a')),
            ("?", "help", KeyCode::Char('?')),
            ("q", "quit", KeyCode::Char('q')),
        ],
        Mode::Browse => vec![
            ("↑↓", "move", KeyCode::Down),
            ("space", "switch", KeyCode::Char(' ')),
            ("enter", "proof", KeyCode::Enter),
            ("a", "accept", KeyCode::Char('a')),
            ("/", "search", KeyCode::Char('/')),
            ("c", "sort", KeyCode::Char('c')),
            ("p", "policy", KeyCode::Char('p')),
            ("u", "update", KeyCode::Char('u')),
            ("o", "all", KeyCode::Char('o')),
            ("?", "help", KeyCode::Char('?')),
            ("q", "quit", KeyCode::Char('q')),
        ],
    };
    if app.mode == Mode::Browse {
        shown.splice(shown.len() - 2..shown.len() - 2, stale);
    }
    let size = |(key, what, _): &Hint| (key.chars().count() + what.chars().count() + 1) as u16;
    let line: u16 = shown.iter().map(size).sum::<u16>() + 3 * (shown.len() as u16 - 1);
    if app.mode == Mode::Browse && width >= 80 && line > width && line - size(&shown[0]) - 3 <= width {
        shown.remove(0);
    }
    let (mut x, mut y) = (0, 0);
    let mut placed = Vec::new();
    for hint in shown {
        if x + size(&hint) > width {
            (x, y) = (0, y + 1);
        }
        placed.push(((x, y), hint));
        x += size(&hint) + 3;
    }
    placed
}

fn keys(frame: &mut Frame, app: &mut App, theme: Theme, area: Rect, hints: &[((u16, u16), Hint)]) {
    for (place, ((x, y), (key, what, code))) in hints.iter().enumerate() {
        if *y >= area.height {
            break;
        }
        let width = (key.chars().count() + what.chars().count() + 1) as u16;
        let at = Rect { x: area.x + x, y: area.y + y, width, height: 1 };
        let line = Line::from(vec![
            Span::styled((*key).to_string(), bold().patch(theme.pink())),
            Span::styled(format!(" {what}"), dim()),
        ]);
        frame.render_widget(Paragraph::new(line), at);
        app.zones.push((at, Zone::Key(*code)));
        if hints.get(place + 1).is_some_and(|((_, next), _)| next == y) {
            frame.render_widget(Paragraph::new(Span::styled("·", dim())), Rect { x: at.right() + 1, width: 1, ..at });
        }
    }
}

fn overlay(frame: &mut Frame, app: &App, theme: Theme, area: Rect) {
    let (title, lines): (&str, Vec<Line>) = match &app.mode {
        Mode::Browse | Mode::Search => return,
        Mode::Proof => {
            let Some(row) = app.current() else { return };
            let mut lines = about(row, theme, usize::from(area.width));
            lines.push(Line::default());
            lines.push(field("switch", row.id.clone(), bold()));
            lines.push(Line::from(row.why.clone()));
            lines.push(Line::default());
            lines.push(Line::from(Span::styled("The test and every number of it:", dim())));
            lines.push(Line::from(row.proof.clone().unwrap_or_else(|| "No test has measured it.".into())));
            ("The proof", lines)
        }
        Mode::Help => ("Help", help(app)),
        Mode::Confirm { question, .. } => {
            ("Your yes", vec![Line::from(question.clone()), Line::default(), Line::from("y yes    n no")])
        }
        Mode::Place(place) => (
            "New results",
            vec![
                Line::from("Where are the new results of ai-tool-bench? Type its results folder or best.json."),
                Line::default(),
                Line::from(vec![Span::styled("> ", theme.pink()), Span::raw(place.clone() + "▏")]),
                Line::default(),
                Line::from(Span::styled("No results folder? Save the newest table and type its path here:", dim())),
                Line::from(newest()),
            ],
        ),
        Mode::Look { text, .. } => ("What would change", text.lines().map(|l| Line::from(l.to_string())).collect()),
    };
    frame.render_widget(Clear, area);
    let block = Block::new()
        .borders(Borders::TOP | Borders::BOTTOM)
        .border_style(theme.pink())
        .title(Span::styled(format!(" {title} "), bold()));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((app.scroll, 0)), inner);
}

/// Where the newest table stands. The screen does not fetch it: a table decides which programs run.
fn newest() -> String {
    let repository = env!("CARGO_PKG_REPOSITORY");
    let files = repository.replace("https://github.com/", "https://raw.githubusercontent.com/");
    format!("{files}/main/tables/today.tsv")
}

fn help(app: &App) -> Vec<Line<'static>> {
    let mut lines: Vec<Line> = [
        "● on            it runs in place of what you typed, or shortens what you paste",
        "◐ asks you      cheaper, but it leaves something out: a reads the loss, then yes or no",
        "○ last proof    wins its test, not yet proven the way it would run",
        "· left alone    your command runs as it is",
        "",
        "ours            a way of our own, not a tool of somebody else",
        "",
        "space   on, off, and back to what the table says",
        "c       sorted by state, or by what you do: a web page, data, code and so on",
        "p       only what is proven, or also what is only shorter",
        "o       everything off at once, or on again",
        "l       the page of the ledger: what got shorter on this computer",
        "u       new results of ai-tool-bench: first what would change, then yes or no",
        "r       a program changed: look again now, not only at the next session",
        "",
        "A click selects, a click on the mark switches, the wheel moves.",
        "The screen does only what the commands do, by the same rules.",
    ]
    .iter()
    .map(|line| Line::from(*line))
    .collect();
    if let Some((version, _)) = &app.board.table {
        lines.push(Line::default());
        lines.push(Line::from(Span::styled(format!("table {version}"), dim())));
    }
    lines
}
