//! The screen: a second face of the commands. Without its folder or its feature the program builds as before.\n//! No hook loads it.

mod app;
mod model;
#[cfg(test)]
mod tests;
mod view;

use crate::store::Store;
use crate::text::{Doing, NAME, Result};
use app::{App, Done, Job};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use ratatui::crossterm::execute;
use std::sync::mpsc;

/// What wakes the screen.
enum Wake {
    Input(Event),
    Lost(String),
    Done(Box<Done>),
}

/// Opens the screen until the person leaves it. Gives the exit code.
pub fn open() -> i32 {
    match show() {
        Ok(()) => 0,
        Err(why) => {
            crate::run::write_all(2, format!("{NAME}: {why}\n").as_bytes());
            1
        }
    }
}

/// The terminal is taken over before anything is read, so that no typed letter is printed or lost.
fn show() -> Result<()> {
    if !crate::run::is_terminal(0) || !crate::run::is_terminal(1) {
        return Err(format!("the screen needs a terminal. The commands are in `{NAME} help`"));
    }
    let terminal = ratatui::try_init().doing("cannot use this terminal")?;
    let mouse = execute!(std::io::stdout(), EnableMouseCapture);
    let done = Store::open().and_then(App::new).and_then(|app| turn(terminal, app));
    if mouse.is_ok() {
        let _ = execute!(std::io::stdout(), DisableMouseCapture);
    }
    ratatui::restore();
    done
}

fn turn(mut terminal: DefaultTerminal, mut app: App) -> Result<()> {
    crate::unit::checked::remember();
    let theme = view::Theme::of_terminal();
    terminal.draw(|frame| view::draw(frame, &mut app, theme)).doing("cannot draw")?;
    let (wake, woken) = mpsc::channel();
    let jobs = worker(Store { root: app.store.root.clone() }, wake.clone());
    std::thread::spawn(move || keys(&wake));
    loop {
        for job in app.jobs.drain(..) {
            jobs.send(job).map_err(|_| "the thread that does the work ended")?;
        }
        terminal.draw(|frame| view::draw(frame, &mut app, theme)).doing("cannot draw")?;
        if app.quit && !app.changing {
            return Ok(());
        }
        match woken.recv().doing("cannot wait for the keys")? {
            Wake::Input(Event::Key(key)) if !app.quit && key.kind != KeyEventKind::Release => app.key(key),
            Wake::Input(Event::Mouse(mouse)) if !app.quit => app.mouse(mouse),
            Wake::Input(_) => {}
            Wake::Lost(why) => return Err(why),
            Wake::Done(done) => app.done(*done),
        }
    }
}

/// Does the jobs one after the other.
fn worker(store: Store, wake: mpsc::Sender<Wake>) -> mpsc::Sender<Job> {
    let (jobs, todo) = mpsc::channel();
    std::thread::spawn(move || {
        for job in todo {
            if wake.send(Wake::Done(Box::new(app::work(&store, job)))).is_err() {
                break;
            }
        }
    });
    jobs
}

fn keys(wake: &mpsc::Sender<Wake>) {
    loop {
        let woke = match event::read().doing("cannot read the keys") {
            Ok(event) => Wake::Input(event),
            Err(why) => Wake::Lost(why),
        };
        let lost = matches!(woke, Wake::Lost(_));
        if wake.send(woke).is_err() || lost {
            return;
        }
    }
}
