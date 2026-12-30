mod textarea;

use std::io;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyModifiers};
use ratatui::{DefaultTerminal, Frame};
use textarea::TextArea;

struct App {
    textarea: TextArea,
    quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            textarea: TextArea::new(),
            quit: false,
        }
    }
}

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut app = App::new();

    while !app.quit {
        terminal.draw(|frame| draw(frame, &mut app))?;
        handle_event(&mut app, event::read()?);
    }

    Ok(())
}

fn draw(frame: &mut Frame, app: &mut App) {
    app.textarea.draw(frame, frame.area());
}

fn handle_event(app: &mut App, event: Event) {
    let Event::Key(key) = event else { return };
    if !key.is_press() {
        return;
    }
    match key.code {
        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => app.quit = true,
        code => app.textarea.input(code, key.modifiers),
    }
}
