//! The screen on a backend without a terminal, with real tools of this computer and the table of today.

use super::app::{App, Job, Mode, Order, work};
use super::model::{Board, Form, Group};
use super::view::{Theme, draw};
use crate::category::Category;
use crate::store::Store;
use crate::text::NAME;
use crate::unit::Unit;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::style::{Color, Modifier};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> (Scratch, Store) {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("{NAME}-screen-{}-{number}", std::process::id()));
    (Scratch(root.clone()), Store { root })
}

fn here(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn use_the_table(store: &Store) {
    crate::said(store, &["table", "use", here("tables/today.tsv").to_str().unwrap()]).unwrap();
}

/// Units that call only programs of this computer, so that nothing is downloaded.
fn ready() -> (Scratch, App) {
    let (scratch, store) = scratch();
    for unit in ["find-short", "git-short", "html-text", "wc-short"] {
        store.add(&here(&format!("units/{unit}.toml")), None).unwrap();
    }
    use_the_table(&store);
    let mut app = App::new(store).unwrap();
    settle(&mut app);
    (scratch, app)
}

/// Does at once what the thread of the screen would do.
fn settle(app: &mut App) {
    while let Some(job) = app.jobs.pop_front() {
        let done = work(&app.store, job);
        app.done(done);
    }
}

fn press(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::from(code));
    settle(app);
}

fn type_in(app: &mut App, text: &str) {
    text.chars().for_each(|c| press(app, KeyCode::Char(c)));
}

fn choose(app: &mut App, id: &str) {
    app.selected = app.visible().iter().position(|row| row.id == id).unwrap();
}

fn group(app: &App, id: &str) -> Group {
    app.board.rows.iter().find(|row| row.id == id).unwrap().group
}

fn shown(app: &mut App, width: u16, height: u16, colour: bool) -> (String, Vec<Color>) {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app, Theme::new(colour, 256))).unwrap();
    let cells = terminal.backend().buffer().content();
    let lines = cells.chunks(usize::from(width)).map(|row| row.iter().map(|c| c.symbol()).collect::<String>());
    let colours = cells.iter().flat_map(|c| [c.fg, c.bg]).filter(|c| *c != Color::Reset).collect();
    (lines.collect::<Vec<_>>().join("\n"), colours)
}

#[test]
fn every_function_stands_in_its_group() {
    let (_scratch, mut app) = ready();
    assert_eq!(group(&app, "html-text.page"), Group::Asks);
    assert_eq!(group(&app, "wc-short.lines"), Group::Waits);
    assert_eq!(group(&app, "git-short.diff"), Group::Off);
    assert_eq!(app.board.count(Group::On), 0);
    let order: Vec<Group> = app.board.rows.iter().map(|row| row.group).collect();
    assert!(order.is_sorted());
    let text = shown(&mut app, 80, 24, true).0;
    for wanted in ["Asks you first  2", "Waits for a last proof  5", "only what is proven", "by what you do", "tested "]
    {
        assert!(text.contains(wanted), "{wanted}\n{text}");
    }
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('y'));
    assert!(app.board.commands);
    assert_eq!(group(&app, "wc-short.lines"), Group::On);
    assert!(shown(&mut app, 80, 24, true).0.contains("On  5"));
}

#[test]
fn space_goes_on_off_and_back_to_the_table() {
    let (_scratch, mut app) = ready();
    choose(&mut app, "wc-short.lines");
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(group(&app, "wc-short.lines"), Group::On);
    assert_eq!(app.current().unwrap().id, "wc-short.lines");
    assert!(shown(&mut app, 100, 40, true).0.contains("Switched on by you, not by the table."));
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(group(&app, "wc-short.lines"), Group::Off);
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(group(&app, "wc-short.lines"), Group::Waits);
    assert_eq!(app.current().unwrap().hand, None);
    assert_eq!(app.store.log().last().unwrap().1, "switch wc-short.lines auto");
}

#[test]
fn a_named_loss_needs_a_yes_and_can_be_taken_back() {
    let (_scratch, mut app) = ready();
    choose(&mut app, "html-text.page");
    press(&mut app, KeyCode::Char(' '));
    assert!(app.note.as_ref().is_some_and(|(refused, text)| *refused && text.contains("press a")));
    press(&mut app, KeyCode::Char('a'));
    assert!(matches!(&app.mode, Mode::Confirm { question, .. } if question.contains("link addresses")));
    press(&mut app, KeyCode::Char('n'));
    assert_eq!(group(&app, "html-text.page"), Group::Asks);
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(group(&app, "html-text.page"), Group::On);
    assert!(app.current().unwrap().accepted);
    press(&mut app, KeyCode::Char('a'));
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(group(&app, "html-text.page"), Group::Asks);
}

#[test]
fn search_keeps_the_rows_that_match() {
    let (_scratch, mut app) = ready();
    let all = app.visible().len();
    press(&mut app, KeyCode::Char('/'));
    type_in(&mut app, "git");
    assert!(app.visible().iter().all(|row| row.id.starts_with("git-short.")));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.mode, Mode::Browse);
    assert!(app.visible().len() < all);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.visible().len(), all);
}

#[test]
fn everything_goes_off_and_on_again() {
    let (_scratch, mut app) = ready();
    press(&mut app, KeyCode::Char('o'));
    assert!(app.board.off && app.store.is_off());
    assert!(shown(&mut app, 80, 24, true).0.contains("Everything is switched off."));
    press(&mut app, KeyCode::Char('o'));
    assert!(!app.board.off && !app.store.is_off());
}

#[test]
fn new_results_are_looked_at_before_they_count() {
    let (_scratch, mut app) = ready();
    let before = app.store.log().len();
    press(&mut app, KeyCode::Char('u'));
    type_in(&mut app, "/nowhere");
    press(&mut app, KeyCode::Enter);
    assert!(app.note.as_ref().is_some_and(|(refused, text)| *refused && text.contains("cannot read")));
    assert_eq!(app.store.log().len(), before);
}

#[test]
fn the_proof_and_the_help_open_and_close() {
    let (_scratch, mut app) = ready();
    choose(&mut app, "wc-short.lines");
    press(&mut app, KeyCode::Enter);
    let text = shown(&mut app, 100, 40, true).0;
    assert!(text.contains("results/rtk-wc.md"), "{text}");
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('?'));
    assert!(shown(&mut app, 100, 40, true).0.contains("back to what the table says"));
    press(&mut app, KeyCode::Char('?'));
    assert_eq!(app.mode, Mode::Browse);
    press(&mut app, KeyCode::Char('q'));
    assert!(app.quit);
}

#[test]
fn control_and_c_leave_from_anywhere() {
    let (_scratch, mut app) = ready();
    press(&mut app, KeyCode::Char('/'));
    app.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(app.quit);
}

#[test]
fn a_click_selects_and_a_click_on_the_mark_switches() {
    let (_scratch, mut app) = ready();
    let text = shown(&mut app, 80, 24, true).0;
    let line = text.lines().position(|l| l.contains("git status")).unwrap() as u16;
    let click = |column| MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column,
        row: line,
        modifiers: KeyModifiers::NONE,
    };
    app.mouse(click(10));
    assert_eq!(app.current().unwrap().id, "git-short.status");
    app.mouse(click(1));
    settle(&mut app);
    assert_eq!(group(&app, "git-short.status"), Group::On);
}

#[test]
fn two_ways_for_one_command_are_told_apart() {
    let (_scratch, app) = ready();
    let way = |id: &str| app.board.rows.iter().find(|row| row.id == id).unwrap().way.clone();
    assert_eq!(way("html-text.page"), "html-text");
    assert_eq!(way("wc-short.lines"), "wc-short");
    let twin = app.board.rows.iter().find(|row| row.id == "html-text.page").unwrap().twin.clone();
    assert_eq!(twin, Some(("paste web page".into(), Group::Asks)));
}

#[test]
fn it_draws_at_every_size_and_without_colour() {
    let (_scratch, mut app) = ready();
    for (width, height) in [(80, 24), (200, 60), (79, 24), (80, 19), (44, 14), (40, 10)] {
        let text = shown(&mut app, width, height, true).0;
        assert!(text.contains("q quit") || text.contains("q  quit"), "{width}x{height}\n{text}");
        assert!(text.contains("cat *.html"), "{width}x{height}\n{text}");
        assert!(text.contains(app.board.tested.as_deref().unwrap()), "{width}x{height}\n{text}");
    }
    assert!(shown(&mut app, 39, 9, true).0.contains("Make the window larger"));
    assert!(shown(&mut app, 80, 24, false).1.is_empty());
    assert!(!shown(&mut app, 80, 24, true).1.is_empty());
}

#[test]
fn the_screen_reads_what_the_commands_wrote() {
    let (_scratch, app) = ready();
    crate::said(&app.store, &["switch", "git-short.log", "on"]).unwrap();
    let board = Board::checked(&app.store).unwrap();
    let row = board.rows.iter().find(|row| row.id == "git-short.log").unwrap();
    assert_eq!((row.group, row.hand), (Group::On, Some(true)));
}

/// Every tool of the repository with its manifest and not one file of it.
fn manifests_only() -> (Scratch, Store) {
    let (scratch, store) = scratch();
    for manifest in std::fs::read_dir(here("units")).unwrap() {
        let manifest = manifest.unwrap().path();
        let folder = store.root.join("units").join(Unit::read(&manifest).unwrap().folder());
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::copy(&manifest, folder.join("unit.toml")).unwrap();
    }
    use_the_table(&store);
    (scratch, store)
}

/// Whatever needed a file of a tool could not fill the list.
#[test]
fn the_first_picture_opens_no_file_of_a_tool() {
    let (_scratch, store) = manifests_only();
    assert!(store.manifests().len() >= 14);
    let mut app = App::new(store).unwrap();
    assert_eq!(app.jobs, [Job::Check]);
    assert!(!app.board.checked);
    assert!(app.board.rows.iter().all(|row| row.problem.is_none() && row.tool != row.id));
    let starts: Vec<&str> = app.board.rows.iter().filter(|r| r.form == Form::Start).map(|r| r.way.as_str()).collect();
    assert!(
        starts.len() > 1 && starts.iter().all(|way| way.ends_with("tools") || way.ends_with("fewer")),
        "{starts:?}"
    );
    assert!(app.board.count(Group::On) > 0 && app.board.count(Group::Asks) > 0);
    assert!(shown(&mut app, 80, 24, true).0.contains("checking the programs"));
    settle(&mut app);
    assert_eq!(app.board.count(Group::On), 0);
    assert!(!shown(&mut app, 80, 24, true).0.contains("checking the programs"));
}

#[test]
fn no_key_does_slow_work_itself() {
    let (_scratch, mut app) = ready();
    choose(&mut app, "wc-short.lines");
    let states = app.store.log().len();
    app.key(KeyEvent::from(KeyCode::Char(' ')));
    assert_eq!(app.store.log().len(), states);
    assert!(app.note.as_ref().is_some_and(|(_, text)| text == "switch wc-short.lines on …"));
    app.key(KeyEvent::from(KeyCode::Char(' ')));
    assert_eq!(app.jobs.len(), 1);
    assert!(app.note.as_ref().is_some_and(|(_, text)| text.starts_with("One moment")));
    settle(&mut app);
    assert_eq!(app.store.log().len(), states + 1);
    app.key(KeyEvent::from(KeyCode::Char('u')));
    type_in(&mut app, "/nowhere");
    app.key(KeyEvent::from(KeyCode::Enter));
    assert_eq!(app.jobs, [Job::Look("/nowhere".into())]);
}

#[test]
fn a_changed_program_stands_beside_the_counts_and_r_takes_it_in() {
    let (_scratch, mut app) = ready();
    std::fs::write(app.store.root.join("plan"), "0".repeat(64)).unwrap();
    app.jobs.push_back(Job::Check);
    settle(&mut app);
    let text = shown(&mut app, 110, 30, true).0;
    for wanted in ["A program changed. r takes it in now.", "0 on · 2 ask you", "r renew"] {
        assert!(text.contains(wanted), "{wanted}\n{text}");
    }
    press(&mut app, KeyCode::Char('r'));
    assert!(!app.board.stale);
    assert!(!shown(&mut app, 110, 30, true).0.contains("r renew"));
}

#[test]
fn the_keys_fit_one_line_from_106_columns() {
    let (_scratch, mut app) = ready();
    for width in [110, 130] {
        let text = shown(&mut app, width, 30, true).0;
        let line = text.lines().find(|l| l.contains("q quit")).unwrap();
        assert!(line.contains("space switch · enter proof") && line.contains("c sort"), "{width}\n{text}");
    }
}

#[test]
fn the_chosen_row_has_one_ground_and_groups_stand_apart() {
    let (_scratch, mut app) = ready();
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut app, Theme::new(true, 256))).unwrap();
    let buffer = terminal.backend().buffer();
    let line = (0..24).find(|y| buffer[(3, *y)].bg != Color::Reset && *y > 4).unwrap();
    let grounds: Vec<Color> = (0..44).map(|x| buffer[(x, line)].bg).collect();
    assert!(grounds.iter().all(|c| *c == Color::Indexed(253)), "{grounds:?}");
    let text = shown(&mut app, 80, 24, true).0;
    let lines: Vec<&str> = text.lines().collect();
    let waits = lines.iter().position(|l| l.starts_with("Waits for a last proof")).unwrap();
    assert!(lines[waits - 1].split('│').next().unwrap().trim().is_empty(), "{text}");
    assert!(!text.contains("why      proven"));
}

#[test]
fn a_saved_table_is_shown_before_it_counts() {
    let (_scratch, mut app) = ready();
    let states = app.store.log().len();
    press(&mut app, KeyCode::Char('u'));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.mode, Mode::Place(String::new()));
    let asked = shown(&mut app, 100, 30, true).0;
    assert!(asked.contains("https://raw.githubusercontent.com/versatile-sh/setsuzoku/main/tables/today.tsv"));
    let saved = app.store.root.join("newer.tsv");
    let mut table = crate::table::Table::load(&here("tables/today.tsv")).unwrap();
    table.version = "f".repeat(12);
    std::fs::write(&saved, table.print().unwrap()).unwrap();
    type_in(&mut app, saved.to_str().unwrap());
    press(&mut app, KeyCode::Enter);
    assert!(matches!(&app.mode, Mode::Look { text, .. } if text.contains("not in use")), "{:?}", app.note);
    assert_eq!(app.store.log().len(), states);
    press(&mut app, KeyCode::Char('y'));
    assert_eq!(app.store.log().len(), states + 1);
    assert_eq!(app.board.table.as_ref().map(|(version, _)| version.as_str()), Some("ffffffffffff"));
}

#[test]
fn names_stand_whole_where_there_is_room_and_a_word_stands_where_no_number_does() {
    let (_scratch, store) = manifests_only();
    let mut app = App::new(store).unwrap();
    let text = shown(&mut app, 128, 90, true).0;
    for wanted in ["no e-mail, hour and unchanged lines", "setsuzoku claude", "loses something", "not tested"] {
        assert!(text.contains(wanted), "{wanted}\n{text}");
    }
    choose(&mut app, "git-short.log");
    let text = shown(&mut app, 128, 40, true).0;
    let name = app.current().unwrap().title.clone().unwrap();
    assert!(text.contains(&name) && !name.contains('`'), "{text}");
    assert!(app.board.rows.iter().all(|row| !row.runs.contains('{')));
    choose(&mut app, "toon.pasted-json");
    assert!(shown(&mut app, 128, 40, true).0.contains("you paste JSON"));
}

#[test]
fn c_sorts_by_what_the_person_does_and_stays_on_the_row() {
    let (_scratch, store) = manifests_only();
    let mut app = App::new(store).unwrap();
    choose(&mut app, "git-short.log");
    app.key(KeyEvent::from(KeyCode::Char('c')));
    assert_eq!((app.order, app.current().unwrap().id.as_str()), (Order::Category, "git-short.log"));
    let order: Vec<_> = app.visible().iter().map(|row| (row.category.unwrap(), row.group)).collect();
    assert_eq!(order.len(), app.board.rows.len());
    assert!(order.is_sorted(), "{order:?}");
    let text = shown(&mut app, 128, 120, true).0;
    let at: Vec<usize> = Category::ALL
        .iter()
        .filter(|category| order.iter().any(|(found, _)| found == *category))
        .map(|category| text.find(&format!("{category}  ")).unwrap_or_else(|| panic!("{category}\n{text}")))
        .collect();
    assert!(at.is_sorted(), "{text}");
    assert!(!text.contains("Waits for a last proof  "), "{text}");
    app.key(KeyEvent::from(KeyCode::Char('c')));
    assert_eq!((app.order, app.current().unwrap().id.as_str()), (Order::State, "git-short.log"));
}

#[test]
fn search_finds_a_category_by_its_name() {
    let (_scratch, mut app) = ready();
    press(&mut app, KeyCode::Char('/'));
    type_in(&mut app, "web page");
    let found = app.visible();
    assert!(!found.is_empty() && found.iter().any(|row| row.category == Some(Category::ALL[0])));
}

#[test]
fn a_way_of_our_own_is_marked_and_counted() {
    let (_scratch, store) = manifests_only();
    let mut app = App::new(store).unwrap();
    let ours = |tool: &str| app.board.rows.iter().filter(|row| row.tool == tool).all(|row| row.ours);
    assert!(ours("git-short") && ours("claude-short"));
    assert!(!ours("rtk") && !ours("jq") && !ours("toon") && !ours("graphify"));
    let count = app.board.ours();
    let text = shown(&mut app, 128, 120, true).0;
    assert!(text.contains(&format!("{count} ours")), "{text}");
    let marked =
        text.lines().filter(|line| line.split('│').next().is_some_and(|left| left.trim_end().ends_with(" ours")));
    assert_eq!(marked.count(), count, "{text}");
}

#[test]
fn right_answers_stand_with_both_numbers() {
    let (_scratch, store) = manifests_only();
    let mut app = App::new(store).unwrap();
    let Some(row) = app.board.rows.iter().find(|row| row.right.is_some()) else { return };
    let (id, (with, without, of)) = (row.id.clone(), row.right.unwrap());
    choose(&mut app, &id);
    let text = shown(&mut app, 128, 60, true).0;
    assert!(text.contains(&format!("{with} of {of} right with it")), "{text}");
    assert!(text.contains(&format!("{without} of {of}")), "{text}");
}

/// The screen as a terminal keeps it: every line with the colour codes of its cells.
fn printed(app: &mut App, width: u16, height: u16) -> String {
    let code = |ground: u8, colour: Color| match colour {
        Color::Rgb(r, g, b) => format!(";{ground};2;{r};{g};{b}"),
        Color::Red => format!(";{ground};5;1"),
        Color::Green => format!(";{ground};5;2"),
        Color::Yellow => format!(";{ground};5;3"),
        _ => String::new(),
    };
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| draw(frame, app, Theme::new(true, 16_777_216))).unwrap();
    let mut text = String::new();
    for row in terminal.backend().buffer().content().chunks(usize::from(width)) {
        let mut last = String::new();
        for cell in row {
            let weights = [(Modifier::BOLD, ";1"), (Modifier::DIM, ";2"), (Modifier::REVERSED, ";7")];
            let weight: String =
                weights.iter().filter(|(on, _)| cell.modifier.contains(*on)).map(|(_, c)| *c).collect();
            let style = format!("0{weight}{}{}", code(38, cell.fg), code(48, cell.bg));
            if style != last {
                text += &format!("\x1b[{style}m");
                last = style;
            }
            text += cell.symbol();
        }
        text += "\x1b[0m\n";
    }
    text
}

/// docs/assets/src/screen.mjs draws the pictures of the README from these two files.
#[test]
fn the_pictures_of_the_screen_are_of_this_screen() {
    let (_scratch, store) = manifests_only();
    let mut app = App::new(store).unwrap();
    app.board.checked = true;
    for (name, width, height) in [("screen-wide.ans", 104, 34), ("screen-phone.ans", 46, 34)] {
        let place = here("docs/assets/src").join(name);
        let now = printed(&mut app, width, height);
        if std::env::var_os("SCREEN_PICTURES").is_some() {
            std::fs::write(&place, &now).unwrap();
        }
        let kept = std::fs::read_to_string(&place).unwrap_or_default();
        assert!(kept == now, "the screen changed, so its pictures are old: run `mise run images`");
    }
}
