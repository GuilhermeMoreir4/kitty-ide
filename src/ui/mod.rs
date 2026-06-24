use crate::app::App;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let [title_area, editor_area, status_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    // Title bar
    let title_style = Style::default()
        .bg(Color::Blue)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD);
    let modified_marker = if app.buffer.modified { " [+]" } else { "" };
    let title_text = format!(" {}{}", app.buffer.file_name(), modified_marker);
    frame.render_widget(
        Paragraph::new(title_text).style(title_style),
        title_area,
    );

    // Editor area
    let editor_height = editor_area.height as usize;
    let scroll_row = app.cursor.row.saturating_sub(editor_height.saturating_sub(1));

    let lines: Vec<Line> = (0..app.buffer.line_count())
        .map(|i| Line::from(Span::raw(app.buffer.line(i).to_string())))
        .collect();

    let editor = Paragraph::new(Text::from(lines))
        .block(Block::default().borders(Borders::NONE))
        .scroll((scroll_row as u16, 0));
    frame.render_widget(editor, editor_area);

    // Position cursor on screen
    let visible_row = app.cursor.row.saturating_sub(scroll_row);
    let cursor_x = editor_area.x + app.cursor.col as u16;
    let cursor_y = editor_area.y + visible_row as u16;
    if cursor_y < editor_area.y + editor_area.height {
        frame.set_cursor_position((cursor_x, cursor_y));
    }

    // Status bar
    let status_style = Style::default().bg(Color::DarkGray).fg(Color::White);
    let msg = app
        .status_message
        .as_deref()
        .unwrap_or("");
    let status_text = if msg.is_empty() {
        format!(
            " Ln {}, Col {} ",
            app.cursor.row + 1,
            app.cursor.col + 1
        )
    } else {
        format!(" {} ", msg)
    };
    frame.render_widget(
        Paragraph::new(status_text).style(status_style),
        status_area,
    );
}
