use crate::app::App;
use crate::input::Focus;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

// Powerline / Nerd Font symbols
const PL_RIGHT: &str = "\u{E0B0}";  //
const PL_LEFT: &str = "\u{E0B2}";   //
const ICON_FILE: &str = "\u{F15B} "; //
const ICON_DIR_OPEN: &str = "\u{F07C} "; //
const ICON_DIR_CLOSED: &str = "\u{F07B} "; //
const ICON_BRANCH: &str = "\u{E0A0} "; //
const ICON_PLUS: &str = "+";
const ICON_TILDE: &str = "~";
const ICON_MINUS: &str = "-";

// Color palette
const C_TITLE_BG: Color = Color::Rgb(40, 80, 160);
const C_TITLE_FG: Color = Color::Rgb(220, 230, 255);
const C_EDITOR_BG: Color = Color::Rgb(22, 22, 30);
const C_EXPLORER_BG: Color = Color::Rgb(28, 28, 38);
const C_EXPLORER_SEL_BG: Color = Color::Rgb(50, 80, 140);
const C_EXPLORER_SEL_FG: Color = Color::Rgb(220, 230, 255);
const C_EXPLORER_FG: Color = Color::Rgb(160, 170, 200);
const C_EXPLORER_DIR_FG: Color = Color::Rgb(97, 175, 239);
const C_EXPLORER_BORDER: Color = Color::Rgb(50, 55, 75);
const C_STATUS_BG: Color = Color::Rgb(30, 35, 55);
const C_STATUS_GIT_BG: Color = Color::Rgb(50, 120, 80);
const C_STATUS_GIT_FG: Color = Color::White;
const C_STATUS_POS_BG: Color = Color::Rgb(40, 80, 160);
const C_STATUS_POS_FG: Color = Color::White;
const C_STATUS_FG: Color = Color::Rgb(140, 150, 180);
const C_GUTTER_BG: Color = Color::Rgb(28, 28, 36);
const C_GUTTER_FG: Color = Color::Rgb(70, 75, 100);
const C_GUTTER_CUR_FG: Color = Color::Rgb(200, 210, 240);
const C_TERM_BG: Color = Color::Rgb(18, 18, 24);
const C_MODIFIED: Color = Color::Rgb(229, 192, 123);
const C_PALETTE_BG: Color = Color::Rgb(28, 30, 45);
const C_PALETTE_BORDER: Color = Color::Rgb(60, 80, 160);
const C_PALETTE_SEL_BG: Color = Color::Rgb(45, 70, 150);
const C_PALETTE_INPUT_FG: Color = Color::Rgb(200, 210, 255);

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let [title_area, body_area, status_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);

    // Split body into: (optional explorer | editor) / (optional terminal)
    let terminal_height = if app.show_terminal { 14 } else { 0 };
    let [main_area, term_area] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(terminal_height),
    ])
    .areas(body_area);

    let explorer_width = if app.show_explorer { 26 } else { 0 };
    let [explorer_area, editor_area] = Layout::horizontal([
        Constraint::Length(explorer_width),
        Constraint::Fill(1),
    ])
    .areas(main_area);

    render_title(frame, app, title_area);

    if app.show_explorer {
        render_explorer(frame, app, explorer_area);
    }

    render_editor(frame, app, editor_area);

    if app.show_terminal {
        render_terminal(frame, app, term_area);
    }

    render_status(frame, app, status_area);

    if app.palette.is_some() {
        render_palette(frame, app, area);
    }
}

fn render_title(frame: &mut Frame, app: &App, area: Rect) {
    let modified = if app.buffer.modified {
        Span::styled(" ● ", Style::default().fg(C_MODIFIED).bg(C_TITLE_BG))
    } else {
        Span::styled("   ", Style::default().bg(C_TITLE_BG))
    };

    let filename = Span::styled(
        format!(" {} ", app.buffer.file_name()),
        Style::default()
            .fg(C_TITLE_FG)
            .bg(C_TITLE_BG)
            .add_modifier(Modifier::BOLD),
    );

    let focus_label = match app.focus {
        Focus::Explorer => Span::styled(
            format!("  EXPLORER {} ", PL_LEFT),
            Style::default().fg(C_TITLE_FG).bg(C_TITLE_BG),
        ),
        Focus::Editor => Span::styled(
            format!("  EDITOR {} ", PL_LEFT),
            Style::default().fg(C_TITLE_FG).bg(C_TITLE_BG),
        ),
        Focus::Terminal => Span::styled(
            format!("  TERMINAL {} ", PL_LEFT),
            Style::default().fg(C_TITLE_FG).bg(C_TITLE_BG),
        ),
    };

    let arrow = Span::styled(
        PL_RIGHT,
        Style::default().fg(C_TITLE_BG).bg(C_EDITOR_BG),
    );

    let spacer = Span::styled(
        " ".repeat(area.width.saturating_sub(40) as usize),
        Style::default().bg(C_EDITOR_BG),
    );

    let line = Line::from(vec![modified, filename, arrow, spacer, focus_label]);
    frame.render_widget(Paragraph::new(line), area);
}

fn render_explorer(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focus == Focus::Explorer;
    let border_color = if is_focused { C_PALETTE_BORDER } else { C_EXPLORER_BORDER };

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(" ", Style::default().fg(C_EXPLORER_DIR_FG).bg(C_EXPLORER_BG)),
            Span::styled(
                app.explorer
                    .as_ref()
                    .map(|e| e.root_name())
                    .unwrap_or("."),
                Style::default()
                    .fg(C_EXPLORER_DIR_FG)
                    .bg(C_EXPLORER_BG)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" ", Style::default().bg(C_EXPLORER_BG)),
        ]))
        .borders(Borders::RIGHT)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(C_EXPLORER_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(ref explorer) = app.explorer else {
        return;
    };

    let items: Vec<ListItem> = explorer
        .nodes
        .iter()
        .map(|node| {
            let indent = "  ".repeat(node.depth);
            let icon = if node.is_dir {
                if node.expanded {
                    ICON_DIR_OPEN
                } else {
                    ICON_DIR_CLOSED
                }
            } else {
                ICON_FILE
            };
            let fg = if node.is_dir {
                C_EXPLORER_DIR_FG
            } else {
                C_EXPLORER_FG
            };
            ListItem::new(Line::from(vec![Span::styled(
                format!("{}{}{}", indent, icon, node.name),
                Style::default().fg(fg),
            )]))
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(explorer.selected));

    let list = List::new(items)
        .highlight_style(
            Style::default()
                .bg(C_EXPLORER_SEL_BG)
                .fg(C_EXPLORER_SEL_FG)
                .add_modifier(Modifier::BOLD),
        )
        .style(Style::default().bg(C_EXPLORER_BG));

    frame.render_stateful_widget(list, inner, &mut state);
}

fn render_editor(frame: &mut Frame, app: &App, area: Rect) {
    let line_count = app.buffer.line_count();
    let gutter_width = (line_count.to_string().len() + 2) as u16;

    let [gutter_area, text_area] =
        Layout::horizontal([Constraint::Length(gutter_width), Constraint::Fill(1)])
            .areas(area);

    let editor_height = text_area.height as usize;
    let scroll_row = app
        .cursor
        .row
        .saturating_sub(editor_height.saturating_sub(1));

    // Gutter (line numbers)
    let gutter_lines: Vec<Line> = (0..line_count)
        .map(|i| {
            let is_current = i == app.cursor.row;
            let num = format!("{:>width$} ", i + 1, width = gutter_width as usize - 1);
            let fg = if is_current {
                C_GUTTER_CUR_FG
            } else {
                C_GUTTER_FG
            };
            Line::from(Span::styled(num, Style::default().fg(fg).bg(C_GUTTER_BG)))
        })
        .collect();

    frame.render_widget(
        Paragraph::new(Text::from(gutter_lines))
            .style(Style::default().bg(C_GUTTER_BG))
            .scroll((scroll_row as u16, 0)),
        gutter_area,
    );

    // Editor text
    let text_lines: Vec<Line> = (0..line_count)
        .map(|i| Line::from(Span::raw(app.buffer.line(i).to_string())))
        .collect();

    frame.render_widget(
        Paragraph::new(Text::from(text_lines))
            .style(Style::default().bg(C_EDITOR_BG).fg(Color::Rgb(200, 210, 230)))
            .scroll((scroll_row as u16, 0)),
        text_area,
    );

    // Position cursor
    if app.focus == Focus::Editor {
        let visible_row = app.cursor.row.saturating_sub(scroll_row);
        let cx = text_area.x + app.cursor.col as u16;
        let cy = text_area.y + visible_row as u16;
        if cy < text_area.y + text_area.height && cx < text_area.x + text_area.width {
            frame.set_cursor_position((cx, cy));
        }
    }
}

fn render_terminal(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focus == Focus::Terminal;
    let border_color = if is_focused {
        C_PALETTE_BORDER
    } else {
        C_EXPLORER_BORDER
    };

    let block = Block::default()
        .title(Line::from(vec![
            Span::styled(
                "  TERMINAL ",
                Style::default()
                    .fg(Color::Rgb(152, 195, 121))
                    .bg(C_TERM_BG)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                " Ctrl+J to toggle",
                Style::default().fg(C_GUTTER_FG).bg(C_TERM_BG),
            ),
        ]))
        .borders(Borders::TOP)
        .border_style(Style::default().fg(border_color))
        .style(Style::default().bg(C_TERM_BG));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(ref tp) = app.terminal_pane else {
        return;
    };

    let screen = tp.screen();
    let (s_rows, s_cols) = screen.size();
    let rows = (inner.height as usize).min(s_rows as usize);
    let cols = (inner.width as usize).min(s_cols as usize);

    let mut lines: Vec<Line> = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut spans: Vec<Span> = Vec::new();
        let mut cur_text = String::new();
        let mut cur_style = Style::default();

        for c in 0..cols {
            if let Some(cell) = screen.cell(r as u16, c as u16) {
                let content = {
                    let s = cell.contents();
                    if s.is_empty() { " ".to_string() } else { s.to_string() }
                };
                let style = vt100_cell_style(cell);
                if style == cur_style {
                    cur_text.push_str(&content);
                } else {
                    if !cur_text.is_empty() {
                        spans.push(Span::styled(cur_text.clone(), cur_style));
                        cur_text.clear();
                    }
                    cur_text = content;
                    cur_style = style;
                }
            }
        }
        if !cur_text.is_empty() {
            spans.push(Span::styled(cur_text, cur_style));
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(
        Paragraph::new(Text::from(lines)).style(Style::default().bg(C_TERM_BG)),
        inner,
    );

    // Terminal cursor
    if is_focused {
        let (cr, cc) = screen.cursor_position();
        let cx = inner.x + (cc as u16).min(inner.width.saturating_sub(1));
        let cy = inner.y + (cr as u16).min(inner.height.saturating_sub(1));
        frame.set_cursor_position((cx, cy));
    }
}

fn vt100_cell_style(cell: &vt100::Cell) -> Style {
    let fg = vt100_color(cell.fgcolor());
    let bg = vt100_color(cell.bgcolor());
    let mut style = Style::default().fg(fg).bg(bg);
    if cell.bold() {
        style = style.add_modifier(Modifier::BOLD);
    }
    if cell.italic() {
        style = style.add_modifier(Modifier::ITALIC);
    }
    if cell.underline() {
        style = style.add_modifier(Modifier::UNDERLINED);
    }
    style
}

fn vt100_color(color: vt100::Color) -> Color {
    match color {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(i) => Color::Indexed(i),
        vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

fn render_status(frame: &mut Frame, app: &App, area: Rect) {
    let mut spans: Vec<Span> = Vec::new();

    // Git segment
    if let Some(ref git) = app.git_status {
        let git_text = format!(" {} {} ", ICON_BRANCH, git.branch);
        spans.push(Span::styled(
            git_text,
            Style::default()
                .fg(C_STATUS_GIT_FG)
                .bg(C_STATUS_GIT_BG)
                .add_modifier(Modifier::BOLD),
        ));

        if git.added > 0 || git.modified > 0 || git.deleted > 0 {
            let diff = format!(
                " {}{} {}{} {}{} ",
                ICON_PLUS,
                git.added,
                ICON_TILDE,
                git.modified,
                ICON_MINUS,
                git.deleted
            );
            let diff_bg = Color::Rgb(40, 90, 60);
            spans.push(Span::styled(
                PL_RIGHT,
                Style::default().fg(C_STATUS_GIT_BG).bg(diff_bg),
            ));
            spans.push(Span::styled(
                diff,
                Style::default().fg(Color::Rgb(200, 230, 200)).bg(diff_bg),
            ));
            spans.push(Span::styled(
                PL_RIGHT,
                Style::default().fg(diff_bg).bg(C_STATUS_BG),
            ));
        } else {
            spans.push(Span::styled(
                PL_RIGHT,
                Style::default().fg(C_STATUS_GIT_BG).bg(C_STATUS_BG),
            ));
        }
    } else {
        spans.push(Span::styled(
            " forja ",
            Style::default().fg(C_STATUS_FG).bg(C_STATUS_BG),
        ));
        spans.push(Span::styled(
            PL_RIGHT,
            Style::default().fg(C_STATUS_BG).bg(C_STATUS_BG),
        ));
    }

    // Status message or spacer
    let msg = app.status_message.as_deref().unwrap_or("");
    let msg_style = if msg.starts_with("Error") {
        Style::default().fg(Color::Rgb(224, 108, 117)).bg(C_STATUS_BG)
    } else {
        Style::default().fg(Color::Rgb(152, 195, 121)).bg(C_STATUS_BG)
    };
    spans.push(Span::styled(
        format!(" {} ", msg),
        msg_style,
    ));

    // Right side: position segment
    let pos_text = format!(
        " {}  Ln {}  Col {} ",
        if app.buffer.modified { "●" } else { " " },
        app.cursor.row + 1,
        app.cursor.col + 1
    );
    let pos_width = pos_text.chars().count() as u16;
    let total_left: u16 = spans.iter().map(|s| s.content.chars().count() as u16).sum();
    let padding = area.width.saturating_sub(total_left + pos_width);

    spans.push(Span::styled(
        " ".repeat(padding as usize),
        Style::default().bg(C_STATUS_BG),
    ));
    spans.push(Span::styled(
        PL_LEFT,
        Style::default().fg(C_STATUS_POS_BG).bg(C_STATUS_BG),
    ));
    spans.push(Span::styled(
        pos_text,
        Style::default()
            .fg(C_STATUS_POS_FG)
            .bg(C_STATUS_POS_BG)
            .add_modifier(Modifier::BOLD),
    ));

    frame.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(C_STATUS_BG)),
        area,
    );
}

fn render_palette(frame: &mut Frame, app: &App, area: Rect) {
    use crate::palette::COMMANDS;

    let Some(ref palette) = app.palette else {
        return;
    };

    let width = (area.width / 2).max(50).min(area.width.saturating_sub(4));
    let height = 14u16;
    let x = (area.width.saturating_sub(width)) / 2;
    let y = (area.height.saturating_sub(height)) / 3;
    let popup = Rect::new(area.x + x, area.y + y, width, height);

    frame.render_widget(Clear, popup);

    let block = Block::default()
        .title(Line::from(vec![Span::styled(
            " Command Palette  Ctrl+P ",
            Style::default()
                .fg(Color::Rgb(170, 190, 255))
                .bg(C_PALETTE_BG)
                .add_modifier(Modifier::BOLD),
        )]))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(C_PALETTE_BORDER))
        .style(Style::default().bg(C_PALETTE_BG));

    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let [input_area, list_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);

    // Input line
    let input_line = Line::from(vec![
        Span::styled("> ", Style::default().fg(C_PALETTE_BORDER).bg(C_PALETTE_BG)),
        Span::styled(
            palette.query.clone(),
            Style::default().fg(C_PALETTE_INPUT_FG).bg(C_PALETTE_BG),
        ),
        Span::styled("█", Style::default().fg(C_PALETTE_BORDER).bg(C_PALETTE_BG)),
    ]);
    frame.render_widget(Paragraph::new(input_line), input_area);

    // Results list
    let items: Vec<ListItem> = palette
        .results
        .iter()
        .map(|&i| {
            let cmd = &COMMANDS[i];
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("  {}", cmd.name),
                    Style::default()
                        .fg(Color::Rgb(97, 175, 239))
                        .bg(C_PALETTE_BG)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("  {}", cmd.description),
                    Style::default().fg(C_STATUS_FG).bg(C_PALETTE_BG),
                ),
            ]))
        })
        .collect();

    let mut state = ListState::default();
    state.select(if palette.results.is_empty() {
        None
    } else {
        Some(palette.selected)
    });

    let list = List::new(items)
        .highlight_style(
            Style::default()
                .bg(C_PALETTE_SEL_BG)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .style(Style::default().bg(C_PALETTE_BG));

    frame.render_stateful_widget(list, list_area, &mut state);
}
