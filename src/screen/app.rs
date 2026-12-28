//! What a key or a click does. Every change goes through the same words as the command line, in a thread of its own.

use super::model::{Board, Form, Group, Row};
use crate::store::Store;
use crate::table::Table;
use crate::text::Result;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::collections::VecDeque;
use std::path::Path;

/// Work that reads many files, starts programs or uses the network. No key waits for it.
#[derive(Debug, PartialEq)]
pub enum Job {
    /// Looks at every program.
    Check,
    /// One command, and what to say in place of the refusal of the command.
    Run { words: Vec<String>, refused: Option<&'static str> },
    /// What new results at this place would change.
    Look(String),
}

/// A saved table, and not the results that one is made from.
fn is_table(place: &str) -> bool {
    place.ends_with(".tsv")
}

/// A typed path with `~/` at its start means the home folder, as in a shell.
fn typed(place: &str) -> String {
    let place = place.trim();
    let home = std::env::var("HOME").ok();
    match place.strip_prefix("~/").zip(home) {
        Some((rest, home)) => format!("{home}/{rest}"),
        None => place.to_string(),
    }
}

/// What a job gave.
pub enum Done {
    Checked(Result<Board>),
    Ran { answer: Result<String>, refused: Option<&'static str>, board: Result<Board> },
    Looked { place: String, answer: Result<String> },
}

pub fn work(store: &Store, job: Job) -> Done {
    match job {
        Job::Check => Done::Checked(Board::checked(store)),
        Job::Run { words, refused } => {
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let answer = crate::said(store, &words);
            Done::Ran { answer, refused, board: Board::checked(store) }
        }
        Job::Look(place) => {
            let answer = if is_table(&place) {
                Table::load(Path::new(&place)).and_then(|table| crate::preview(store, &table))
            } else {
                crate::said(store, &["update", &place, "--look"])
            };
            Done::Looked { place, answer }
        }
    }
}

/// How the list is sorted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// What is on, what asks, what waits and what is left alone.
    #[default]
    State,
    /// What the person is doing: a web page, data, code and so on.
    Category,
}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Browse,
    Search,
    Proof,
    Help,
    /// A question with yes or no, and the command that yes runs.
    Confirm {
        question: String,
        words: Vec<String>,
    },
    /// The place of new results is being typed.
    Place(String),
    /// What new results would change, before they count.
    Look {
        place: String,
        text: String,
    },
}

/// A part of the screen that a click reaches.
#[derive(Clone, Copy, Debug)]
pub enum Zone {
    Row(usize),
    Mark(usize),
    Key(KeyCode),
}

pub struct App {
    pub store: Store,
    pub board: Board,
    pub filter: String,
    pub order: Order,
    /// The place in the list of the rows that the filter leaves.
    pub selected: usize,
    pub mode: Mode,
    /// The answer to the last change, and whether it was a refusal.
    pub note: Option<(bool, String)>,
    pub scroll: u16,
    pub quit: bool,
    pub zones: Vec<(Rect, Zone)>,
    /// What the thread has to do next.
    pub jobs: VecDeque<Job>,
    /// A command is on its way. The next one waits until it is done.
    pub changing: bool,
}

impl App {
    /// The first board comes from the manifests alone, and the look at the programs is the first job.
    pub fn new(store: Store) -> Result<App> {
        let board = Board::promised(&store)?;
        let note = board.broken.as_ref().map(|why| (true, why.replace('\n', " ")));
        Ok(App {
            store,
            board,
            filter: String::new(),
            order: Order::default(),
            selected: 0,
            mode: Mode::Browse,
            note,
            scroll: 0,
            quit: false,
            zones: Vec::new(),
            jobs: VecDeque::from([Job::Check]),
            changing: false,
        })
    }

    /// The rows that the filter leaves, in the order of the list. Inside a category they keep the order of the states.
    pub fn visible(&self) -> Vec<&Row> {
        let wanted = self.filter.to_lowercase();
        let holds = |row: &&Row| {
            let category = row.category.map(|category| category.to_string());
            let texts = [Some(&row.command), Some(&row.id), Some(&row.tool), row.title.as_ref(), category.as_ref()];
            texts.into_iter().flatten().any(|text| text.to_lowercase().contains(&wanted))
        };
        let mut rows: Vec<&Row> = self.board.rows.iter().filter(holds).collect();
        if self.order == Order::Category {
            rows.sort_by_key(|row| (row.category.is_none(), row.category));
        }
        rows
    }

    pub fn current(&self) -> Option<&Row> {
        self.visible().get(self.selected).copied()
    }

    fn go(&mut self, to: usize) {
        self.selected = to.min(self.visible().len().saturating_sub(1));
    }

    /// Goes to the row with this id, or stays where it is when the list no longer holds it.
    fn stay(&mut self, id: Option<String>) {
        let place = id.and_then(|id| self.visible().iter().position(|row| row.id == id));
        self.go(place.unwrap_or(self.selected));
    }

    fn sort(&mut self) {
        let id = self.current().map(|row| row.id.clone());
        self.order = match self.order {
            Order::State => Order::Category,
            Order::Category => Order::State,
        };
        self.stay(id);
    }

    pub fn key(&mut self, key: KeyEvent) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        match std::mem::replace(&mut self.mode, Mode::Browse) {
            Mode::Browse => self.browse(key.code),
            Mode::Search => self.search(key.code),
            Mode::Proof => self.read(key.code, Mode::Proof),
            Mode::Help => self.read(key.code, Mode::Help),
            Mode::Confirm { question, words } => match key.code {
                KeyCode::Char('y') => self.run(&words.iter().map(String::as_str).collect::<Vec<_>>(), None),
                KeyCode::Char('n' | 'q') | KeyCode::Esc => self.note = Some((false, "Nothing changed.".into())),
                _ => self.mode = Mode::Confirm { question, words },
            },
            Mode::Place(mut place) => match key.code {
                KeyCode::Enter if !place.trim().is_empty() => self.look(typed(&place)),
                KeyCode::Esc => {}
                code => {
                    match code {
                        KeyCode::Char(c) => place.push(c),
                        KeyCode::Backspace => drop(place.pop()),
                        _ => {}
                    }
                    self.mode = Mode::Place(place);
                }
            },
            Mode::Look { place, text } => match key.code {
                KeyCode::Char('y') if is_table(&place) => self.run(&["table", "use", &place], None),
                KeyCode::Char('y') => self.run(&["update", &place], None),
                KeyCode::Char('n' | 'q') | KeyCode::Esc => self.note = Some((false, "Nothing was written.".into())),
                code => {
                    self.scrolled(code);
                    self.mode = Mode::Look { place, text };
                }
            },
        }
    }

    fn browse(&mut self, code: KeyCode) {
        self.scroll = 0;
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.go(self.selected.saturating_sub(1)),
            KeyCode::Down | KeyCode::Char('j') => self.go(self.selected + 1),
            KeyCode::PageUp => self.go(self.selected.saturating_sub(10)),
            KeyCode::PageDown => self.go(self.selected + 10),
            KeyCode::Home => self.go(0),
            KeyCode::End => self.go(usize::MAX),
            KeyCode::Char(' ') => self.switch(),
            KeyCode::Enter if self.current().is_some() => self.mode = Mode::Proof,
            KeyCode::Char('a') => self.accept(),
            KeyCode::Char('/') => self.mode = Mode::Search,
            KeyCode::Char('u') => self.mode = Mode::Place(String::new()),
            KeyCode::Char('l') => self.run(&["page"], None),
            KeyCode::Char('o') => {
                let word = if self.board.off { "on" } else { "off" };
                self.run(&[word], None);
            }
            KeyCode::Char('r') if self.board.stale => self.run(&["renew"], None),
            KeyCode::Char('c') => self.sort(),
            KeyCode::Char('p') => self.policy(),
            KeyCode::Char('?') => self.mode = Mode::Help,
            KeyCode::Char('q') => self.quit = true,
            KeyCode::Esc => {
                self.filter.clear();
                self.note = None;
                self.go(0);
            }
            _ => {}
        }
    }

    fn search(&mut self, code: KeyCode) {
        self.mode = Mode::Search;
        match code {
            KeyCode::Char(c) => self.filter.push(c),
            KeyCode::Backspace => drop(self.filter.pop()),
            KeyCode::Up => return self.go(self.selected.saturating_sub(1)),
            KeyCode::Down => return self.go(self.selected + 1),
            KeyCode::Enter => return self.mode = Mode::Browse,
            KeyCode::Esc => {
                self.filter.clear();
                self.mode = Mode::Browse;
            }
            _ => return,
        }
        self.selected = 0;
    }

    /// A page that is only read: any way out closes it.
    fn read(&mut self, code: KeyCode, page: Mode) {
        match code {
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q' | '?') => self.scroll = 0,
            code => {
                self.scrolled(code);
                self.mode = page;
            }
        }
    }

    fn scrolled(&mut self, code: KeyCode) {
        match code {
            KeyCode::Up | KeyCode::Char('k') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_add(1),
            _ => {}
        }
    }

    /// Steps through on, off and as the table says. The first press always changes what counts now.
    fn switch(&mut self) {
        let Some(row) = self.current() else { return };
        let (id, hand, group, named, table) = (row.id.clone(), row.hand, row.group, row.loss.is_some(), row.table_on);
        let wish = match hand {
            Some(_) if named => "auto",
            None if group == Group::On => "off",
            None => "on",
            Some(mine) if mine != table && table => "on",
            Some(mine) if mine != table => "off",
            Some(_) => "auto",
        };
        let refused = (group == Group::Asks).then_some("It leaves something out, so it needs your yes: press a.");
        self.run(&["switch", &id, wish], refused);
    }

    fn accept(&mut self) {
        let Some(row) = self.current() else { return };
        let Some(loss) = &row.loss else {
            self.note = Some((false, "Nothing to accept here: no loss is named.".into()));
            return;
        };
        let (question, words) = if row.accepted {
            let name = row.title.as_ref().unwrap_or(&row.id);
            (format!("You said yes to {name}. Take that back?"), vec!["accept", "--not", &row.id])
        } else {
            let question = match row.form {
                Form::Start => format!("With a yes, Claude Code loses this: {}. Say yes?", row.lost),
                _ => format!("With a yes, what your agent reads for `{}` loses {}. Say yes?", row.command, row.lost),
            };
            (question, vec!["accept"])
        };
        let mut words: Vec<String> = words.into_iter().map(str::to_string).collect();
        if !row.accepted {
            words.push(format!("{}: {loss}", row.id));
        }
        self.mode = Mode::Confirm { question, words };
    }

    fn policy(&mut self) {
        let (question, name) = if self.board.commands {
            ("Go back to only what is proven? Ways that are only shorter are switched off again.", "proven")
        } else {
            ("Also switch on ways that are shorter on their command and not yet proven on whole jobs?", "commands")
        };
        self.mode = Mode::Confirm { question: question.into(), words: vec!["policy".into(), name.into()] };
    }

    fn look(&mut self, place: String) {
        self.note = Some((false, "Looking for new results …".into()));
        self.jobs.push_back(Job::Look(place));
    }

    fn run(&mut self, words: &[&str], refused: Option<&'static str>) {
        if self.changing {
            self.note = Some((false, "One moment: the last change still runs.".into()));
            return;
        }
        self.changing = true;
        let about = words.join(" ");
        self.note = Some((false, format!("{} …", about.split(':').next().unwrap_or_default())));
        let words = words.iter().map(|word| (*word).to_string()).collect();
        self.jobs.push_back(Job::Run { words, refused });
    }

    /// Takes what a job gave.
    pub fn done(&mut self, done: Done) {
        match done {
            Done::Checked(board) => self.show(board),
            Done::Ran { answer, refused, board } => {
                self.changing = false;
                self.note = Some(match answer {
                    Ok(text) => (false, text.trim_end().replace('\n', " ")),
                    Err(why) => (true, refused.map_or_else(|| why.replace('\n', " "), str::to_string)),
                });
                self.show(board);
            }
            Done::Looked { place, answer } => match answer {
                Ok(text) if self.mode == Mode::Browse => {
                    self.note = None;
                    self.mode = Mode::Look { place, text };
                }
                Ok(_) => {}
                Err(why) => self.note = Some((true, why.replace('\n', " "))),
            },
        }
    }

    /// Puts a new board on the screen and stays on the chosen row.
    fn show(&mut self, board: Result<Board>) {
        let id = self.current().map(|row| row.id.clone());
        match board {
            Ok(board) => self.board = board,
            Err(why) => {
                self.board.checked = true;
                self.note = Some((true, why));
            }
        }
        self.stay(id);
    }

    pub fn mouse(&mut self, event: MouseEvent) {
        match event.kind {
            MouseEventKind::ScrollDown => self.wheel(KeyCode::Down),
            MouseEventKind::ScrollUp => self.wheel(KeyCode::Up),
            MouseEventKind::Down(MouseButton::Left) => {
                let at = Position::new(event.column, event.row);
                let hit = self.zones.iter().rev().find(|(area, _)| area.contains(at)).map(|(_, zone)| *zone);
                match hit {
                    Some(Zone::Row(place)) if self.mode == Mode::Browse || self.mode == Mode::Search => {
                        self.mode = Mode::Browse;
                        self.go(place);
                    }
                    Some(Zone::Mark(place)) if self.mode == Mode::Browse => {
                        self.go(place);
                        self.switch();
                    }
                    Some(Zone::Key(code)) => self.key(KeyEvent::from(code)),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn wheel(&mut self, code: KeyCode) {
        self.key(KeyEvent::from(code));
    }
}
