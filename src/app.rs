use crate::editor::{Buffer, Cursor};
use crate::input::{AppAction, Direction};
use std::path::Path;

pub struct App {
    pub buffer: Buffer,
    pub cursor: Cursor,
    pub quit: bool,
    pub status_message: Option<String>,
}

impl App {
    pub fn new(file_path: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        let buffer = match file_path {
            Some(path) => Buffer::from_file(Path::new(path))?,
            None => Buffer::new(),
        };
        Ok(Self {
            buffer,
            cursor: Cursor::new(),
            quit: false,
            status_message: None,
        })
    }

    pub fn handle_action(&mut self, action: AppAction) {
        self.status_message = None;
        match action {
            AppAction::InsertChar(ch) => {
                self.buffer.insert_char(self.cursor.row, self.cursor.col, ch);
                self.cursor.col += 1;
            }
            AppAction::DeleteChar => {
                if self.cursor.col > 0 {
                    self.buffer.delete_char(self.cursor.row, self.cursor.col);
                    self.cursor.col -= 1;
                } else if self.cursor.row > 0 {
                    let new_col = self.buffer.delete_line_break(self.cursor.row);
                    self.cursor.row -= 1;
                    self.cursor.col = new_col;
                }
            }
            AppAction::NewLine => {
                self.buffer.insert_newline(self.cursor.row, self.cursor.col);
                self.cursor.row += 1;
                self.cursor.col = 0;
            }
            AppAction::MoveCursor(dir) => {
                let lc = self.buffer.line_count();
                match dir {
                    Direction::Up => self
                        .cursor
                        .move_up(lc, |r| self.buffer.line_len(r)),
                    Direction::Down => self
                        .cursor
                        .move_down(lc, |r| self.buffer.line_len(r)),
                    Direction::Left => self
                        .cursor
                        .move_left(|r| self.buffer.line_len(r)),
                    Direction::Right => self
                        .cursor
                        .move_right(lc, |r| self.buffer.line_len(r)),
                }
            }
            AppAction::Save => match self.buffer.save() {
                Ok(()) => self.status_message = Some("Saved".to_string()),
                Err(e) => self.status_message = Some(format!("Error: {e}")),
            },
            AppAction::Quit => self.quit = true,
            AppAction::None => {}
        }
    }
}
