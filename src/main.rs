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

const STEP_MS: u64 = 50;

#[cfg(any(feature = "web", test))]
#[derive(Default)]
struct WebClock {
    last_ms: Option<i64>,
    remainder_ms: u64,
}

#[cfg(any(feature = "web", test))]
impl WebClock {
    fn steps(&mut self, now_ms: i64, paused: bool) -> u64 {
        let last = self.last_ms.replace(now_ms).unwrap_or(now_ms);
        if paused {
            self.remainder_ms = 0;
            self.last_ms = None;
            return 0;
        }
        // Discard excess time after tab suspension, and ignore backwards clock jumps.
        let elapsed = now_ms.saturating_sub(last).clamp(0, (4 * STEP_MS) as i64);
        self.remainder_ms += elapsed as u64;
        let steps = self.remainder_ms / STEP_MS;
        self.remainder_ms %= STEP_MS;
        steps
    }
}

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
    use crossterm::event::{self, Event, KeyCode, KeyEventKind};
    use std::time::{Duration, Instant};

    let size = terminal.size()?;
    let mut app = App::new(size.width, size.height);

    let tick_rate = Duration::from_millis(STEP_MS); // ~20 FPS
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
                    KeyCode::Char('x') => app.cycle_christmas_lights(),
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
    use ratzilla::event::KeyCode;
    use ratzilla::ratatui::Terminal;
    use ratzilla::{CanvasBackend, WebRenderer};
    use std::cell::RefCell;
    use std::rc::Rc;

    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    let backend = CanvasBackend::new()?;
    let terminal = Terminal::new(backend)?;

    let app: Rc<RefCell<Option<App>>> = Rc::new(RefCell::new(None));
    let mut clock = WebClock::default();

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
                    KeyCode::Char('x') => app.cycle_christmas_lights(),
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

        for _ in 0..clock.steps(chrono::Utc::now().timestamp_millis(), app.paused) {
            app.update();
        }

        render(frame, app);
    });

    Ok(())
}

#[cfg(test)]
mod timing_tests {
    use super::WebClock;

    #[test]
    fn web_simulation_runs_at_twenty_steps_per_second() {
        for hz in [30, 60, 120, 144] {
            let mut clock = WebClock::default();
            let steps: u64 = (0..=hz * 10).map(|n| clock.steps(n * 1000 / hz, false)).sum();
            assert_eq!(steps, 200);
        }
    }

    #[test]
    fn web_clock_discards_paused_time_and_caps_catch_up() {
        let mut clock = WebClock::default();
        assert_eq!(clock.steps(0, false), 0);
        assert_eq!(clock.steps(49, false), 0);
        assert_eq!(clock.steps(100, true), 0);
        assert_eq!(clock.steps(10_000, false), 0);
        assert_eq!(clock.steps(10_050, false), 1);
        assert_eq!(clock.steps(90_000, false), 4);
        assert_eq!(clock.steps(90_001, false), 0);
    }
}
