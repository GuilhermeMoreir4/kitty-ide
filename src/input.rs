use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub enum AppAction {
    InsertChar(char),
    DeleteChar,
    NewLine,
    MoveCursor(Direction),
    Save,
    Quit,
    None,
}

pub fn handle_key(key: KeyEvent) -> AppAction {
    match key.code {
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => AppAction::Save,
        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => AppAction::Quit,
        KeyCode::Char(c) => AppAction::InsertChar(c),
        KeyCode::Enter => AppAction::NewLine,
        KeyCode::Backspace => AppAction::DeleteChar,
        KeyCode::Up => AppAction::MoveCursor(Direction::Up),
        KeyCode::Down => AppAction::MoveCursor(Direction::Down),
        KeyCode::Left => AppAction::MoveCursor(Direction::Left),
        KeyCode::Right => AppAction::MoveCursor(Direction::Right),
        _ => AppAction::None,
    }
}
