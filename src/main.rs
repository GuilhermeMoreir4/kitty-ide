use forja::app;
use forja::input;
use forja::ui;

use crossterm::event::{self, Event};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file_path = std::env::args().nth(1);
    let mut app = app::App::new(file_path.as_deref())?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut app::App,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        // Drain pending terminal output before rendering
        if let Some(ref mut tp) = app.terminal_pane {
            tp.process_pending();
        }

        terminal.draw(|f| ui::render(f, app))?;

        // Short poll so terminal output is responsive
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                let palette_open = app.palette.is_some();
                let action = input::handle_key(key, &app.focus, palette_open);
                app.handle_action(action);
            }
        }

        if app.quit {
            break;
        }
    }
    Ok(())
}
