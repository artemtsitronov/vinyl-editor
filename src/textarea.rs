use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::widgets::{Block, Paragraph};

pub struct TextArea {
    lines: Vec<String>,
    row: usize,
    col: usize,
    top: usize,
}

impl TextArea {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            row: 0,
            col: 0,
            top: 0,
        }
    }

    fn line_len(&self) -> usize {
        self.lines[self.row].chars().count()
    }

    fn byte_index(&self) -> usize {
        let line = &self.lines[self.row];
        line.char_indices()
            .nth(self.col)
            .map_or(line.len(), |(i, _)| i)
    }

    fn insert(&mut self, c: char) {
        let i = self.byte_index();
        self.lines[self.row].insert(i, c);
        self.col += 1;
    }

    fn newline(&mut self) {
        let i = self.byte_index();
        let rest = self.lines[self.row].split_off(i);
        self.row += 1;
        self.col = 0;
        self.lines.insert(self.row, rest);
    }

    fn backspace(&mut self) {
        if self.col > 0 {
            self.col -= 1;
            let i = self.byte_index();
            self.lines[self.row].remove(i);
        } else if self.row > 0 {
            let current = self.lines.remove(self.row);
            self.row -= 1;
            self.col = self.line_len();
            self.lines[self.row].push_str(&current);
        }
    }

    pub fn input(&mut self, key: KeyCode, modifiers: KeyModifiers) {
        match key {
            KeyCode::Char(c) if modifiers.is_empty() => self.insert(c),
            KeyCode::Enter => self.newline(),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Left => self.col = self.col.saturating_sub(1),
            KeyCode::Right => self.col = (self.col + 1).min(self.line_len()),
            KeyCode::Up => {
                self.row = self.row.saturating_sub(1);
                self.col = self.col.min(self.line_len());
            }
            KeyCode::Down => {
                self.row = (self.row + 1).min(self.lines.len() - 1);
                self.col = self.col.min(self.line_len());
            }
            /* */
            KeyCode::Char('a') if modifiers.contains(KeyModifiers::CONTROL) => {
                self.col = 0;
                self.row = 0;
            }
            _ => {}
        }
    }

    pub fn draw(&mut self, frame: &mut Frame, area: Rect) {
        let height = area.height as usize;

        if self.row < self.top {
            self.top = self.row;
        } else if self.row >= self.top + height {
            self.top = self.row + 1 - height;
        }

        let visible: Vec<&str> = self
            .lines
            .iter()
            .skip(self.top)
            .take(height)
            .map(String::as_str)
            .collect();

        frame.render_widget(Paragraph::new(visible.join("\n")), area);
        frame.set_cursor_position((
            area.x + self.col as u16,
            area.y + (self.row - self.top) as u16,
        ));
    }
}
