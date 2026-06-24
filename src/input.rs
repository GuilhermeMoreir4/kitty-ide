use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, PartialEq)]
pub enum Focus {
    Explorer,
    Editor,
    Terminal,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub enum AppAction {
    // Editor
    InsertChar(char),
    DeleteChar,
    NewLine,
    MoveCursor(Direction),
    Save,
    // Explorer
    ExplorerUp,
    ExplorerDown,
    ExplorerToggle,
    ExplorerOpenSelected,
    // Palette
    PaletteOpen,
    PaletteClose,
    PaletteInsert(char),
    PaletteDelete,
    PaletteUp,
    PaletteDown,
    PaletteConfirm,
    // Terminal
    TerminalInput(Vec<u8>),
    // Global
    ToggleExplorer,
    ToggleTerminal,
    FocusEditor,
    FocusExplorer,
    FocusTerminal,
    Quit,
    None,
}

pub fn handle_key(key: KeyEvent, focus: &Focus, palette_open: bool) -> AppAction {
    // Global shortcuts
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        match key.code {
            KeyCode::Char('p') => return AppAction::PaletteOpen,
            KeyCode::Char('q') => return AppAction::Quit,
            KeyCode::Char('s') => return AppAction::Save,
            KeyCode::Char('b') => return AppAction::ToggleExplorer,
            KeyCode::Char('j') => return AppAction::ToggleTerminal,
            _ => {}
        }
    }

    if key.code == KeyCode::Tab && !palette_open {
        return match focus {
            Focus::Explorer => AppAction::FocusEditor,
            Focus::Editor => AppAction::FocusExplorer,
            Focus::Terminal => AppAction::FocusEditor,
        };
    }

    if palette_open {
        return match key.code {
            KeyCode::Esc => AppAction::PaletteClose,
            KeyCode::Enter => AppAction::PaletteConfirm,
            KeyCode::Up => AppAction::PaletteUp,
            KeyCode::Down => AppAction::PaletteDown,
            KeyCode::Backspace => AppAction::PaletteDelete,
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                AppAction::PaletteInsert(c)
            }
            _ => AppAction::None,
        };
    }

    match focus {
        Focus::Editor => match key.code {
            KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                AppAction::InsertChar(c)
            }
            KeyCode::Enter => AppAction::NewLine,
            KeyCode::Backspace => AppAction::DeleteChar,
            KeyCode::Up => AppAction::MoveCursor(Direction::Up),
            KeyCode::Down => AppAction::MoveCursor(Direction::Down),
            KeyCode::Left => AppAction::MoveCursor(Direction::Left),
            KeyCode::Right => AppAction::MoveCursor(Direction::Right),
            KeyCode::Esc => AppAction::FocusExplorer,
            _ => AppAction::None,
        },
        Focus::Explorer => match key.code {
            KeyCode::Up | KeyCode::Char('k') => AppAction::ExplorerUp,
            KeyCode::Down | KeyCode::Char('j') => AppAction::ExplorerDown,
            KeyCode::Enter | KeyCode::Char('l') => AppAction::ExplorerOpenSelected,
            KeyCode::Char(' ') => AppAction::ExplorerToggle,
            KeyCode::Esc => AppAction::FocusEditor,
            _ => AppAction::None,
        },
        Focus::Terminal => {
            let bytes = key_to_terminal_bytes(key);
            if bytes.is_empty() {
                AppAction::None
            } else {
                AppAction::TerminalInput(bytes)
            }
        }
    }
}

fn key_to_terminal_bytes(key: KeyEvent) -> Vec<u8> {
    match key.code {
        KeyCode::Char(c) => {
            if key.modifiers.contains(KeyModifiers::CONTROL) && c.is_ascii_alphabetic() {
                vec![(c.to_ascii_lowercase() as u8) - b'a' + 1]
            } else {
                let mut buf = [0u8; 4];
                c.encode_utf8(&mut buf).as_bytes().to_vec()
            }
        }
        KeyCode::Enter => vec![b'\r'],
        KeyCode::Backspace => vec![0x7f],
        KeyCode::Tab => vec![b'\t'],
        KeyCode::Up => b"\x1b[A".to_vec(),
        KeyCode::Down => b"\x1b[B".to_vec(),
        KeyCode::Right => b"\x1b[C".to_vec(),
        KeyCode::Left => b"\x1b[D".to_vec(),
        KeyCode::Esc => vec![0x1b],
        _ => vec![],
    }
}
