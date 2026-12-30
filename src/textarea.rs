use arboard::Clipboard;
use ratatui::Frame;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

fn byte_at(line: &str, col: usize) -> usize {
    line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
}

pub struct TextArea {
    lines: Vec<String>,
    row: usize,
    col: usize,
    top: usize,
    anchor: Option<(usize, usize)>,
    clipboard: Clipboard,
}

impl TextArea {
    pub fn new() -> Self {
        Self {
            lines: vec![String::new()],
            row: 0,
            col: 0,
            top: 0,
            anchor: None,
            clipboard: Clipboard::new().expect("Couldn't initialize clipboard"),
        }
    }

    fn line_len(&self) -> usize {
        self.lines[self.row].chars().count()
    }

    fn byte_index(&self) -> usize {
        let line = &self.lines[self.row];
        byte_at(line, self.col)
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

    fn selection(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.anchor?;
        let cursor = (self.row, self.col);
        (anchor != cursor).then(|| (anchor.min(cursor), anchor.max(cursor)))
    }

    fn delete_selection(&mut self) -> bool {
        let selection = self.selection();
        self.anchor = None;
        let Some(((sr, sc), (er, ec))) = selection else {
            return false;
        };

        let start = byte_at(&self.lines[sr], sc);
        let end = byte_at(&self.lines[er], ec);
        let tail = self.lines[er][end..].to_string();
        self.lines[sr].truncate(start);
        self.lines[sr].push_str(&tail);
        self.lines.drain(sr + 1..=er);

        self.row = sr;
        self.col = sc;
        true
    }

    fn select_all(&mut self) {
        self.anchor = Some((0, 0));
        self.row = self.lines.len() - 1;
        self.col = self.line_len();
    }

    fn selection_text(&mut self) -> Option<String> {
        let ((sr, sc), (er, ec)) = self.selection()?;

        let rows: Vec<&str> = (sr..=er)
            .map(|row| {
                let line = &self.lines[row];
                let start = if row == sr { byte_at(line, sc) } else { 0 };
                let end = if row == er {
                    byte_at(line, ec)
                } else {
                    line.len()
                };
                &line[start..end]
            })
            .collect();

        Some(rows.join("\n"))
    }

    fn copy(&mut self) {
        if let Some(text) = self.selection_text() {
            let _ = self.clipboard.set_text(text);
        }
    }

    fn cut(&mut self) {
        if let Some(text) = self.selection_text() {
            if self.clipboard.set_text(text).is_ok() {
                self.delete_selection();
            }
        }
    }

    fn paste(&mut self) {
        if let Ok(text) = self.clipboard.get_text() {
            self.insert_text(&text);
        }
    }

    pub fn insert_text(&mut self, text: &str) {
        self.delete_selection();
        let text = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .replace('\t', "    ");

        let i = self.byte_index();
        let tail = self.lines[self.row].split_off(i);

        let mut parts = text.split('\n');
        self.lines[self.row].push_str(parts.next().unwrap_or(""));

        let rest: Vec<String> = parts.map(String::from).collect();
        let added = rest.len();
        let at = self.row + 1;
        self.lines.splice(at..at, rest);

        self.row += added;
        self.col = self.line_len();
        self.lines[self.row].push_str(&tail);
    }

    fn render_line<'a>(&self, row: usize, text: &'a str) -> Line<'a> {
        let Some(((sr, sc), (er, ec))) = self.selection() else {
            return Line::raw(text);
        };
        if row < sr || row > er {
            return Line::raw(text);
        }

        let start = if row == sr { byte_at(text, sc) } else { 0 };
        let end = if row == er {
            byte_at(text, ec)
        } else {
            text.len()
        };

        let mut spans = vec![
            Span::raw(&text[..start]),
            Span::raw(&text[start..end]).reversed(),
            Span::raw(&text[end..]),
        ];
        if row < er {
            spans.push(Span::raw(" ").reversed());
        }
        Line::from(spans)
    }

    pub fn input(&mut self, key: KeyCode, modifiers: KeyModifiers) {
        if matches!(
            key,
            KeyCode::Left | KeyCode::Right | KeyCode::Down | KeyCode::Up
        ) {
            if !modifiers.contains(KeyModifiers::SHIFT) {
                let selection = self.selection();
                self.anchor = None;

                if let Some((start, end)) = selection {
                    match key {
                        KeyCode::Left => {
                            (self.row, self.col) = start;
                            return;
                        }
                        KeyCode::Right => {
                            (self.row, self.col) = end;
                            return;
                        }
                        _ => {}
                    }
                }
            } else if self.anchor.is_none() {
                self.anchor = Some((self.row, self.col));
            }
        }

        match key {
            KeyCode::Char('a') if modifiers.contains(KeyModifiers::CONTROL) => self.select_all(),
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => self.copy(),
            KeyCode::Char('x') if modifiers.contains(KeyModifiers::CONTROL) => self.cut(),
            KeyCode::Char(_) if modifiers.contains(KeyModifiers::CONTROL) => {}

            KeyCode::Char(c) => {
                self.delete_selection();
                self.insert(c);
            }
            KeyCode::Enter => {
                self.delete_selection();
                self.newline()
            }
            KeyCode::Backspace => {
                if !self.delete_selection() {
                    self.backspace()
                }
            }
            KeyCode::Left => {
                if self.col > 0 {
                    self.col -= 1;
                } else if self.row > 0 {
                    self.row -= 1;
                    self.col = self.line_len();
                }
            }
            KeyCode::Right => {
                if self.col < self.line_len() {
                    self.col += 1;
                } else if self.row + 1 < self.lines.len() {
                    self.row += 1;
                    self.col = 0;
                }
            }
            KeyCode::Up => {
                self.row = self.row.saturating_sub(1);
                self.col = self.col.min(self.line_len());
            }
            KeyCode::Down => {
                self.row = (self.row + 1).min(self.lines.len() - 1);
                self.col = self.col.min(self.line_len());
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

        let visible: Vec<Line> = self
            .lines
            .iter()
            .enumerate()
            .skip(self.top)
            .take(height)
            .map(|(row, text)| self.render_line(row, text))
            .collect();

        frame.render_widget(Paragraph::new(visible), area);
        frame.set_cursor_position((
            area.x + self.col as u16,
            area.y + (self.row - self.top) as u16,
        ));
    }
}
