use crate::editor::{Buffer, Cursor};
use crate::explorer::FileTree;
use crate::git::GitStatus;
use crate::input::{AppAction, Direction, Focus};
use crate::palette::PaletteState;
use crate::terminal_pane::TerminalPane;
use std::path::Path;

pub struct App {
    pub buffer: Buffer,
    pub cursor: Cursor,
    pub explorer: Option<FileTree>,
    pub show_explorer: bool,
    pub terminal_pane: Option<TerminalPane>,
    pub show_terminal: bool,
    pub focus: Focus,
    pub palette: Option<PaletteState>,
    pub quit: bool,
    pub status_message: Option<String>,
    pub git_status: Option<GitStatus>,
}

impl App {
    pub fn new(file_path: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        let buffer = match file_path {
            Some(path) => Buffer::from_file(Path::new(path))?,
            None => Buffer::new(),
        };

        let workspace = file_path
            .map(|p| {
                Path::new(p)
                    .parent()
                    .unwrap_or(Path::new("."))
                    .to_path_buf()
            })
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

        Ok(Self {
            buffer,
            cursor: Cursor::new(),
            explorer: Some(FileTree::new(workspace)),
            show_explorer: true,
            terminal_pane: None,
            show_terminal: false,
            focus: Focus::Editor,
            palette: None,
            quit: false,
            status_message: None,
            git_status: GitStatus::read(),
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
                    Direction::Up => self.cursor.move_up(lc, |r| self.buffer.line_len(r)),
                    Direction::Down => self.cursor.move_down(lc, |r| self.buffer.line_len(r)),
                    Direction::Left => self.cursor.move_left(|r| self.buffer.line_len(r)),
                    Direction::Right => self.cursor.move_right(lc, |r| self.buffer.line_len(r)),
                }
            }
            AppAction::Save => match self.buffer.save() {
                Ok(()) => self.status_message = Some("Saved".to_string()),
                Err(e) => self.status_message = Some(format!("Error: {e}")),
            },

            AppAction::ExplorerUp => {
                if let Some(ref mut ex) = self.explorer {
                    ex.move_up();
                }
            }
            AppAction::ExplorerDown => {
                if let Some(ref mut ex) = self.explorer {
                    ex.move_down();
                }
            }
            AppAction::ExplorerToggle => {
                if let Some(ref mut ex) = self.explorer {
                    ex.toggle_selected();
                }
            }
            AppAction::ExplorerOpenSelected => {
                let is_file = self
                    .explorer
                    .as_ref()
                    .and_then(|ex| ex.selected_file().map(|p| p.to_path_buf()));
                if let Some(path) = is_file {
                    match Buffer::from_file(&path) {
                        Ok(buf) => {
                            self.buffer = buf;
                            self.cursor = Cursor::new();
                            self.focus = Focus::Editor;
                        }
                        Err(e) => self.status_message = Some(format!("Error: {e}")),
                    }
                } else if let Some(ref mut ex) = self.explorer {
                    ex.toggle_selected();
                }
            }

            AppAction::PaletteOpen => self.palette = Some(PaletteState::new()),
            AppAction::PaletteClose => self.palette = None,
            AppAction::PaletteInsert(ch) => {
                if let Some(ref mut p) = self.palette {
                    p.insert_char(ch);
                }
            }
            AppAction::PaletteDelete => {
                if let Some(ref mut p) = self.palette {
                    p.delete_char();
                }
            }
            AppAction::PaletteUp => {
                if let Some(ref mut p) = self.palette {
                    p.move_up();
                }
            }
            AppAction::PaletteDown => {
                if let Some(ref mut p) = self.palette {
                    p.move_down();
                }
            }
            AppAction::PaletteConfirm => {
                let cmd = self.palette.as_ref().and_then(|p| p.selected_command());
                self.palette = None;
                if let Some(cmd) = cmd {
                    self.run_named_command(cmd);
                }
            }

            AppAction::TerminalInput(bytes) => {
                if let Some(ref mut tp) = self.terminal_pane {
                    tp.write_input(&bytes);
                }
            }

            AppAction::ToggleExplorer => {
                self.show_explorer = !self.show_explorer;
                if !self.show_explorer && self.focus == Focus::Explorer {
                    self.focus = Focus::Editor;
                }
            }
            AppAction::ToggleTerminal => {
                if self.show_terminal {
                    self.show_terminal = false;
                    if self.focus == Focus::Terminal {
                        self.focus = Focus::Editor;
                    }
                } else {
                    if self.terminal_pane.is_none() {
                        match TerminalPane::new(80, 24) {
                            Ok(tp) => self.terminal_pane = Some(tp),
                            Err(e) => {
                                self.status_message = Some(format!("Terminal error: {e}"));
                                return;
                            }
                        }
                    }
                    self.show_terminal = true;
                    self.focus = Focus::Terminal;
                }
            }
            AppAction::FocusEditor => self.focus = Focus::Editor,
            AppAction::FocusExplorer => {
                if self.show_explorer {
                    self.focus = Focus::Explorer;
                }
            }
            AppAction::FocusTerminal => {
                if self.show_terminal {
                    self.focus = Focus::Terminal;
                }
            }
            AppAction::Quit => self.quit = true,
            AppAction::None => {}
        }
    }

    fn run_named_command(&mut self, cmd: &str) {
        match cmd {
            "save" => self.handle_action(AppAction::Save),
            "new-file" => {
                self.buffer = Buffer::new();
                self.cursor = Cursor::new();
            }
            "toggle-explorer" => self.handle_action(AppAction::ToggleExplorer),
            "toggle-terminal" => self.handle_action(AppAction::ToggleTerminal),
            "focus-editor" => self.focus = Focus::Editor,
            "focus-explorer" => self.handle_action(AppAction::FocusExplorer),
            "focus-terminal" => self.handle_action(AppAction::FocusTerminal),
            "quit" => self.quit = true,
            _ => {}
        }
    }
}
