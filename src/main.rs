mod app;
mod bubble;
mod compat;
mod decoration;
mod fish;
mod food;
mod plant;
mod render;
mod scene;
mod seabed;
mod sprites;
mod theme;

use std::io;

use app::App;
use render::render;

// ── Terminal TUI entry point ──────────────────────────────────────────
#[cfg(feature = "tui")]
fn main() -> io::Result<()> {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = ratatui::try_restore();
        original_hook(info);
    }));

    let mut terminal = ratatui::init();
    let result = run_tui(&mut terminal);
    ratatui::restore();
    result
}

#[cfg(feature = "tui")]
fn run_tui(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    use std::time::{Duration, Instant};
    use crossterm::event::{self, Event, KeyCode, KeyEventKind};

    let size = terminal.size()?;
    let mut app = App::new(size.width, size.height);

    let tick_rate = Duration::from_millis(50); // ~20 FPS
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|frame| render(frame, &mut app))?;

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
                    KeyCode::Char('e') => app.cycle_room(),
                    KeyCode::Char('l') => app.lamp_on = !app.lamp_on,
                    KeyCode::Char('v') => app.cycle_view(),
                    KeyCode::Char('h') => app.hud = !app.hud,
                    _ => {}
                },
                _ => {}
            }
        }

        if last_tick.elapsed() >= tick_rate {
            app.update();
            last_tick = Instant::now();
        }
    }
}

// ── Web/WASM entry point ──────────────────────────────────────────────
#[cfg(feature = "web")]
fn main() -> io::Result<()> {
    use std::cell::RefCell;
    use std::rc::Rc;
    use ratzilla::event::KeyCode;
    use ratzilla::ratatui::Terminal;
    use ratzilla::{CanvasBackend, WebRenderer};

    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    let backend = CanvasBackend::new()?;
    let terminal = Terminal::new(backend)?;

    let app: Rc<RefCell<Option<App>>> = Rc::new(RefCell::new(None));
    let frame_count: Rc<RefCell<u64>> = Rc::new(RefCell::new(0));

    terminal.on_key_event({
        let app = app.clone();
        move |key_event| {
            if let Some(ref mut app) = *app.borrow_mut() {
                match key_event.code {
                    KeyCode::Char('+') | KeyCode::Char('=') => app.add_fish(),
                    KeyCode::Char('-') => app.remove_fish(),
                    KeyCode::Char('f') => app.drop_food(),
                    KeyCode::Char('b') => app.toggle_bubbles(),
                    KeyCode::Char('p') => app.toggle_pause(),
                    KeyCode::Char('t') => app.cycle_theme(),
                    KeyCode::Char('c') => app.toggle_clock(),
                    KeyCode::Char('e') => app.cycle_room(),
                    KeyCode::Char('l') => app.lamp_on = !app.lamp_on,
                    KeyCode::Char('v') => app.cycle_view(),
                    KeyCode::Char('h') => app.hud = !app.hud,
                    _ => {}
                }
            }
        }
    });

    terminal.draw_web(move |frame| {
        let area = frame.area();
        let mut app_ref = app.borrow_mut();
        let app = app_ref.get_or_insert_with(|| App::new(area.width, area.height));

        {
            let mut count = frame_count.borrow_mut();
            *count += 1;
            if *count % 3 == 0 {
                app.update();
            }
        }

        render(frame, app);
    });

    Ok(())
}
