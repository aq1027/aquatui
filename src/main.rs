mod app;
mod bubble;
mod decoration;
mod fish;
mod food;
mod plant;
mod render;
mod sprites;
mod theme;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use app::App;
use render::render;

fn main() -> io::Result<()> {
    // Install panic hook that restores the terminal
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = ratatui::try_restore();
        original_hook(info);
    }));

    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let size = terminal.size()?;
    let mut app = App::new(size.width, size.height);

    let tick_rate = Duration::from_millis(50); // ~20 FPS
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|frame| render(frame, &app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Char('+') | KeyCode::Char('=') => app.add_fish(),
                    KeyCode::Char('-') => app.remove_fish(),
                    KeyCode::Char('f') => app.drop_food(),
                    KeyCode::Char('b') => app.toggle_bubbles(),
                    KeyCode::Char('p') => app.toggle_pause(),
                    KeyCode::Char('t') => app.cycle_theme(),
                    KeyCode::Char('c') => app.toggle_clock(),
                    _ => {}
                },
                Event::Resize(w, h) => app.resize(w, h),
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.update();
            last_tick = Instant::now();
        }
    }
}
