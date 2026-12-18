use crate::compat::Frame;
use crate::compat::buffer::Buffer;
use crate::compat::layout::{Position, Rect};
use crate::compat::style::{Color, Style};

use crate::app::App;
use crate::plant::PlantKind;
use crate::theme::{THEMES, Theme};

pub fn render(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    let scene = app.fit_scene(area.width, area.height);
    let buf = frame.buffer_mut();
    let water = scene.water;
    let width = water.width;
    let tank_height = water.height;

    if width < 15 || tank_height < 6 {
        if area.width > 0 && area.height > 0 {
            buf.set_string(0, 0, "Too small!", Style::default().fg(Color::Red));
        }
        return;
    }

    let theme = &THEMES[app.theme_idx];
    scene.draw_surround(buf, theme, app.room, app.lamp_on, app.tick);
    let reflection = 0.82 + 0.18 * (app.tick as f32 * 0.035).sin();
    let pos = |x, y| Position::new(water.x + x, water.y + y);

    // Background gradient using theme stops
    for y in 0..tank_height {
        let t = if tank_height > 1 {
            y as f32 / (tank_height - 1) as f32
        } else {
            0.0
        };

        let (r, g, b) = if t < 0.3 {
            let lt = t / 0.3;
            (
                lerp(theme.surface_top.0, theme.surface_bot.0, lt),
                lerp(theme.surface_top.1, theme.surface_bot.1, lt),
                lerp(theme.surface_top.2, theme.surface_bot.2, lt),
            )
        } else if t < 0.7 {
            let lt = (t - 0.3) / 0.4;
            (
                lerp(theme.mid_top.0, theme.mid_bot.0, lt),
                lerp(theme.mid_top.1, theme.mid_bot.1, lt),
                lerp(theme.mid_top.2, theme.mid_bot.2, lt),
            )
        } else {
            let lt = (t - 0.7) / 0.3;
            (
                lerp(theme.deep_top.0, theme.deep_bot.0, lt),
                lerp(theme.deep_top.1, theme.deep_bot.1, lt),
                lerp(theme.deep_top.2, theme.deep_bot.2, lt),
            )
        };

        let (r, g, b) = if app.lamp_on {
            (r, g, b)
        } else {
            (lerp(0, r, 0.38), lerp(0, g, 0.44), lerp(0, b, 0.58))
        };

        for x in 0..width {
            let mut fr = r;
            let mut fg = g;
            let mut fb = b;

            if app.lamp_on && theme.light_rays && t < 0.68 {
                let ray = light_ray_intensity(x, y, app.tick);
                let strength = (1.0 - t / 0.68) * ray * 25.0;
                fr = (fr as f32 + strength).min(255.0) as u8;
                fg = (fg as f32 + strength * 1.4).min(255.0) as u8;
                fb = (fb as f32 + strength * 0.8).min(255.0) as u8;
            }

            // Short diagonal glints on the glass, shaded behind every glyph.
            if app.lamp_on && scene.view != crate::scene::View::Immersive && t < 0.38 {
                let diagonal = x as u32 + 2 * y as u32;
                let d = diagonal as i32 - (width / 6) as i32;
                let boost = match d {
                    0..=2 => 23,
                    5 => 12,
                    _ => 0,
                };
                let glint = (boost as f32 * reflection * (1.0 - t / 0.38)) as u8;
                fr = fr.saturating_add(glint);
                fg = fg.saturating_add(glint);
                fb = fb.saturating_add(glint);
            }

            if let Some(cell) = buf.cell_mut(pos(x, y)) {
                cell.set_char(' ');
                cell.set_bg(Color::Rgb(fr, fg, fb));
            }
        }
    }

    draw_seabed(buf, water, app, theme);

    // Ambient plankton particles
    for p in &app.plankton {
        let px = p.x.round() as u16;
        let py = p.y.round() as u16;
        if py > 0
            && px < width
            && py < app.seabed.floor(px)
            && let Some(cell) = buf.cell_mut(pos(px, py))
        {
            cell.set_char(p.ch);
            cell.set_fg(blend(cell.bg, Color::Rgb(185, 218, 229), 0.38));
        }
    }

    draw_garden(buf, water, app, theme);

    // Bubbles with size-based opacity
    for bubble in &app.bubbles {
        let bx = bubble.x.round() as u16;
        let by = bubble.y.round() as u16;
        if by > 0
            && bx < width
            && by < app.seabed.floor(bx)
            && let Some(cell) = buf.cell_mut(pos(bx, by))
        {
            let brightness = match bubble.size {
                crate::bubble::BubbleSize::Tiny => Color::Rgb(140, 170, 200),
                crate::bubble::BubbleSize::Small => Color::Rgb(170, 210, 240),
                crate::bubble::BubbleSize::Medium => Color::Rgb(200, 230, 255),
                crate::bubble::BubbleSize::Large => Color::Rgb(230, 245, 255),
            };
            cell.set_char(bubble.ch());
            cell.set_fg(brightness);
        }
    }

    // Food particles
    for food in &app.food {
        let fx = food.x.round() as u16;
        let fy = food.y.round() as u16;
        if fy > 0
            && fx < width
            && fy < app.seabed.floor(fx)
            && let Some(cell) = buf.cell_mut(pos(fx, fy))
        {
            cell.set_char('·');
            cell.set_fg(Color::Rgb(220, 170, 60));
        }
    }

    // Draw fish last so floating particles never replace their eyes.
    {
        let mut sorted_fish: Vec<&crate::fish::Fish> = app.fish.iter().collect();
        sorted_fish.sort_by_key(|f| f.depth);

        for fish in sorted_fish {
            let lines = fish.sprite_lines();
            let fx = fish.x.round() as u16;
            let fy = fish.y.round() as u16;
            let opacity = 0.55 + 0.45 * fish.depth as f32 / 255.0;

            for (dy, line) in lines.enumerate() {
                let draw_y = fy + dy as u16;
                if draw_y > 0 && draw_y < tank_height.saturating_sub(1) && fx < width {
                    draw_sprite_line(buf, water, fx, draw_y, line, |ch| fish.pigment(ch), opacity);
                }
            }
        }
    }

    // Surface waves (top row) — two-tone wave with slow drift
    {
        let wave_light = if app.lamp_on { 1.0 } else { 0.48 };
        let wave_color = |(r, g, b)| blend(Color::Rgb(0, 0, 0), Color::Rgb(r, g, b), wave_light);
        let wave_a: Vec<char> = "~≈~≈~≈~≈".chars().collect();
        let wave_b: Vec<char> = "≈~≈~≈~≈~".chars().collect();
        let use_b = (app.tick / 6).is_multiple_of(2);
        let wave = if use_b { &wave_b } else { &wave_a };
        for x in 0..width {
            let idx = (x as usize + app.wave_offset) % wave.len();
            let ch = wave[idx];
            if let Some(cell) = buf.cell_mut(pos(x, 0)) {
                cell.set_char(ch);
                cell.set_fg(wave_color(theme.wave_fg));
                cell.set_bg(wave_color(theme.wave_bg));
            }
        }
    }

    // Bubble pop splashes on the wave row
    for pop in &app.pops {
        let ch = if pop.ttl >= 2 { '*' } else { '·' };
        if pop.x < width
            && let Some(cell) = buf.cell_mut(pos(pop.x, 0))
        {
            cell.set_char(ch);
            cell.set_fg(Color::Rgb(255, 255, 255));
        }
    }

    if scene.hud {
        draw_status(buf, area, app, scene.view);
    }
}

fn draw_seabed(buf: &mut Buffer, water: Rect, app: &App, theme: &Theme) {
    let distant = Color::Rgb(theme.kelp.0, theme.kelp.1, theme.kelp.2);
    let grains = ['·', '.', ' ', '˙', ' ', ':', '·', ' '];
    for x in 0..water.width {
        let floor = app.seabed.floor(x);
        let sx = water.x + x;

        // A hazy ridge behind the garden, with sparse silhouettes along the banks.
        let side = (2.0 * x as f32 / water.width as f32 - 1.0).abs();
        let ridge = 0.08 + side * 0.16 + (x as f32 * 0.24).sin() * 0.05;
        let rock = (ridge * water.height as f32) as u16;
        let frond = if water.height >= 12 && side > 0.36 && matches!(x % 11, 1 | 3 | 7) {
            water.height / 7 + x % 3
        } else {
            0
        };
        for h in 0..(rock + frond).min(floor - 1) {
            let cell = &mut buf[(sx, water.y + floor - 1 - h)];
            if h < rock {
                cell.set_bg(blend(cell.bg, distant, 0.09));
            } else {
                cell.set_char(if (x ^ h).is_multiple_of(2) { '}' } else { '{' });
                cell.set_fg(blend(cell.bg, distant, 0.19));
            }
        }

        for y in floor..water.height {
            let layer = (y - floor) as u8;
            let brightness = if app.lamp_on {
                theme.sand_base + caustic_brightness(x, app.tick, layer) * 36.0
            } else {
                theme.sand_base * 0.48
            };
            let value = brightness * 0.76_f32.powi(layer as i32);
            let sand = Color::Rgb((value * 1.08) as u8, (value * 0.85) as u8, (value * 0.59) as u8);
            // Stable coordinate noise keeps grains still while the caustics move.
            let position = ((x as u32) << 16) | y as u32;
            let hash = position.wrapping_mul(0x9e37_79b1);
            let grain = ((hash ^ (hash >> 16)).wrapping_mul(0x85eb_ca6b) >> 29) as usize;
            let highlight = blend(sand, Color::Rgb(255, 229, 171), if app.lamp_on { 0.48 } else { 0.19 });
            buf[(sx, water.y + y)]
                .set_char(grains[grain])
                .set_bg(sand)
                .set_fg(highlight);
        }
    }
}

fn draw_garden(buf: &mut Buffer, water: Rect, app: &App, theme: &Theme) {
    use crate::decoration::DecorationKind;
    for deco in &app.seabed.decorations {
        let art = deco.art();
        let top = app.seabed.floor(deco.x) - art.len() as u16;
        let color = match deco.kind {
            DecorationKind::Castle => Color::Rgb(140, 140, 160),
            DecorationKind::Rock => Color::Rgb(130, 125, 110),
            DecorationKind::Chest => Color::Rgb(201, 155, 75),
        };
        for (i, line) in art.iter().enumerate() {
            draw_sprite_line(buf, water, deco.x, top + i as u16, line, |_| color, 1.0);
        }
    }

    for plant in &app.seabed.plants {
        let (r, g, b) = if plant.kind == PlantKind::Coral {
            theme.coral
        } else {
            theme.kelp
        };
        for h in 0..plant.height {
            let y = app.seabed.floor(plant.x) - 1 - h;
            let (center, row) = plant.row(h, app.tick);
            let start = center - row.chars().count() as u16 / 2;
            let strength = 0.48 + 0.52 * h as f32 / (plant.height - 1) as f32;
            for (x, ch) in (start..water.width).zip(row.chars()) {
                if ch != ' ' && y < app.seabed.floor(x) {
                    let cell = &mut buf[(water.x + x, water.y + y)];
                    cell.set_fg(blend(cell.bg, Color::Rgb(r, g, b), strength)).set_char(ch);
                }
            }
        }
    }
}

// All current sprite glyphs occupy one cell. Padding must leave earlier layers intact.
fn draw_sprite_line(
    buf: &mut Buffer,
    water: Rect,
    x: u16,
    y: u16,
    line: &str,
    color: impl Fn(char) -> Color,
    opacity: f32,
) {
    for (x, ch) in (x..water.width).zip(line.chars()) {
        if ch != ' ' {
            let cell = &mut buf[(water.x + x, water.y + y)];
            cell.set_fg(blend(cell.bg, color(ch), opacity)).set_char(ch);
        }
    }
}

fn blend(bg: Color, fg: Color, t: f32) -> Color {
    match (bg, fg) {
        (Color::Rgb(r, g, b), Color::Rgb(x, y, z)) => Color::Rgb(lerp(r, x, t), lerp(g, y, t), lerp(b, z, t)),
        _ => fg,
    }
}

fn draw_status(buf: &mut Buffer, area: Rect, app: &App, view: crate::scene::View) {
    let theme = &THEMES[app.theme_idx];
    let y = area.bottom() - 1;
    let bg = Color::Rgb(theme.status_bg.0, theme.status_bg.1, theme.status_bg.2);
    for x in 0..area.width {
        buf[(x, y)].set_bg(bg);
    }

    let now = chrono::Local::now();
    let clock = now.format(if app.clock_24h { "%H:%M" } else { "%I:%M %p" }).to_string();
    let pause = if app.paused { "PAUSED " } else { "" };
    let bubbles = if app.bubble_generator { "on" } else { "off" };
    let mut left = format!(" {pause}{} fish", app.fish.len());
    let mut right = format!("{clock} ");
    let width = area.width as usize;
    // Use ASCII so byte counts also give the rendered width on both backends.
    if left.len() + right.len() + 1 > width {
        right.clear();
    }
    let room = if view == crate::scene::View::Diorama {
        format!("  {}", app.room.name())
    } else {
        String::new()
    };
    let light = if app.lamp_on { "" } else { "  lamp off" };
    for label in [
        format!("  {}", theme.name),
        room,
        light.to_owned(),
        format!("  bubbles:{bubbles}"),
    ] {
        if left.len() + label.len() + right.len() < width {
            left.push_str(&label);
        }
    }
    #[cfg(feature = "tui")]
    let full = "+/-:fish f:feed b:bub p:pause t:theme c:clock e:room l:lamp v:view h:hide q:quit  ";
    #[cfg(feature = "web")]
    let full = "+/-:fish f:feed b:bub p:pause t:theme c:clock e:room l:lamp v:view h:hide  ";
    for hints in [
        full,
        "f:feed t:theme e:room l:lamp v:view h:hide  ",
        "e:room l:lamp v:view h:hide  ",
        "e:room l:lamp  ",
        "v:view h:hide  ",
    ] {
        if left.len() + hints.len() + right.len() < width {
            right.insert_str(0, hints);
            break;
        }
    }
    buf.set_string(0, y, left, Style::default().fg(Color::Rgb(159, 183, 201)));
    if !right.is_empty() {
        buf.set_string(
            area.width - right.len() as u16,
            y,
            right,
            Style::default().fg(Color::Rgb(124, 145, 165)),
        );
    }
}

/// Diagonal light rays from the surface — gives a sunlit underwater feel
fn light_ray_intensity(x: u16, y: u16, tick: u64) -> f32 {
    let t = tick as f32 * 0.02;
    let xf = x as f32;
    let yf = y as f32;
    let broad = ((xf - yf * 1.35) * 0.12 + t).sin() * 0.5 + 0.5;
    let narrow = ((xf - yf * 1.12) * 0.37 - t * 0.6).cos() * 0.5 + 0.5;
    broad.powi(3) * 0.72 + narrow.powi(5) * 0.28
}

/// Compute a caustic-like brightness value (0.0–1.0) for a given x position
fn caustic_brightness(x: u16, tick: u64, layer: u8) -> f32 {
    let t = tick as f32 * 0.05 + layer as f32 * 1.5;
    let xf = x as f32;
    let v = (xf * 0.3 + t).sin() * 0.5 + (xf * 0.17 - t * 0.7).sin() * 0.3 + (xf * 0.53 + t * 0.4).cos() * 0.2;
    (v + 1.0) * 0.5 // normalize to 0..1
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t).round() as u8
}

#[cfg(all(test, feature = "tui"))]
mod tests {
    use super::*;
    use crate::compat::{Terminal, backend::TestBackend};
    use crate::scene::View;
    use crate::sprites::SPECIES;

    fn draw(app: &mut App, width: u16, height: u16) -> Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| render(frame, app)).unwrap();
        terminal.backend().buffer().clone()
    }

    #[test]
    fn sprites_cannot_overwrite_glass() {
        let mut app = App::new(80, 24);
        let w = app.fit_scene(80, 24).water;
        app.fish[0].species_idx = 1;
        app.fish[0].x = (w.width - 1) as f32;
        app.fish[0].y = 3.0;
        let buf = draw(&mut app, 80, 24);
        for y in w.y..w.bottom() {
            assert_eq!(buf[(w.x - 1, y)].symbol(), "▐");
            assert_eq!(buf[(w.right(), y)].symbol(), "▌");
        }
    }

    #[test]
    fn switching_views_and_resizing_preserves_a_paused_tank() {
        let mut app = App::new(80, 24);
        app.toggle_pause();
        app.toggle_clock();
        app.cycle_theme();
        app.drop_food();
        let counts = (app.fish.len(), app.food.len());
        for view in [View::Diorama, View::Glass, View::Immersive] {
            assert_eq!(app.fit_scene(80, 24).view, view);
            draw(&mut app, 80, 24);
            app.cycle_view();
        }
        for (width, height) in [(40, 12), (15, 7), (1, 1), (0, 0), (160, 48)] {
            for hud in [false, true] {
                app.hud = hud;
                draw(&mut app, width, height);
                for fish in &app.fish {
                    let species = &SPECIES[fish.species_idx];
                    assert!(fish.x.round() as u16 + species.width <= app.width);
                    assert!(fish.y.round() as u16 + species.height < app.height);
                }
            }
        }
        assert_eq!(app.fit_scene(160, 48).view, View::Diorama);
        assert_eq!(counts, (app.fish.len(), app.food.len()));
        assert!(app.paused && !app.clock_24h);
        assert_eq!(app.theme_idx, 1);
    }

    #[test]
    fn compact_view_skips_unavailable_room_and_keeps_pause_visible() {
        let mut app = App::new(40, 12);
        app.toggle_pause();
        let buf = draw(&mut app, 40, 12);
        let row: String = (0..40).map(|x| buf[(x, 11)].symbol()).collect();
        assert!(row.starts_with(&format!(" PAUSED {} fish", app.fish.len())));
        assert_eq!(row.chars().nth(36), Some(':'));
        app.cycle_view();
        assert_eq!(app.fit_scene(40, 12).view, View::Immersive);
    }

    #[test]
    fn fixed_reef_preserves_fish_eyes_and_transparent_padding() {
        use crate::app::Plankton;
        use crate::bubble::Bubble;
        use crate::fish::Direction;

        for (width, height) in [(80, 24), (160, 48)] {
            let mut app = App::new(width, height);
            app.hud = false;
            let w = app.fit_scene(width, height).water;
            app.tick = 81;
            app.paused = true;
            app.fish.truncate(1);
            let fish = &mut app.fish[0];
            fish.x = 10.0;
            fish.y = 3.0;
            fish.species_idx = 4; // Right-facing angelfish with padding above its tail.
            fish.anim_tick = 0;
            fish.direction = Direction::Right;
            fish.color = Color::Rgb(255, 215, 0);
            fish.depth = 0;
            app.plankton = vec![Plankton {
                x: 11.0,
                y: 4.0,
                vx: 0.0,
                vy: 0.0,
                ch: '·',
            }];
            app.bubbles = vec![Bubble::from_fish(11.0, 4.0), Bubble::from_fish(10.0, 3.0)];
            for theme in [4, 1, 3] {
                app.theme_idx = theme;
                let frame = draw(&mut app, width, height);
                let eye = &frame[(w.x + 11, w.y + 4)];
                assert_eq!(eye.symbol(), "°");
                assert_eq!(eye.fg, blend(eye.bg, Color::Rgb(255, 248, 213), 0.55));
                let fin = &frame[(w.x + 11, w.y + 3)];
                assert_ne!(fin.fg, eye.fg);
                assert_ne!(fin.fg, blend(fin.bg, app.fish[0].color, 0.55));
                assert_eq!(frame[(w.x + 10, w.y + 3)].symbol(), ".");
                for plant in &app.seabed.plants {
                    let root = (w.x + plant.x, w.y + app.seabed.floor(plant.x) - 1);
                    assert_eq!(frame[root].symbol(), "│");
                }
                app.update();
                assert_eq!(frame, draw(&mut app, width, height));
            }
        }
    }

    #[test]
    fn room_changes_preserve_the_paused_simulation() {
        use crate::scene::Room;

        let mut app = App::new(80, 24);
        app.toggle_pause();
        app.drop_food();
        app.theme_idx = 3;
        app.cycle_view();
        assert_eq!(app.fit_scene(80, 24).view, View::Glass);
        let counts = (app.fish.len(), app.food.len());
        app.cycle_room();
        assert_eq!(app.fit_scene(80, 24).view, View::Diorama);
        assert_eq!(app.room, Room::Rain);
        let positions = |app: &App| app.fish.iter().map(|f| (f.x, f.y)).collect::<Vec<_>>();
        let pellets = |app: &App| app.food.iter().map(|f| (f.x, f.y)).collect::<Vec<_>>();
        let before = (positions(&app), pellets(&app));
        for room in [Room::Study, Room::Sunny, Room::Desk, Room::Rain] {
            app.cycle_room();
            app.update();
            draw(&mut app, 80, 24);
            assert_eq!(app.room, room);
            assert_eq!(app.theme_idx, 3);
            assert_eq!(counts, (app.fish.len(), app.food.len()));
            assert_eq!(before, (positions(&app), pellets(&app)));
        }
        assert_eq!(app.fit_scene(40, 12).view, View::Glass);
        app.cycle_room();
        assert_eq!(app.fit_scene(40, 12).view, View::Glass);
        assert_eq!(app.fit_scene(80, 24).view, View::Diorama);
        assert_eq!(app.room, Room::Study);
    }

    #[test]
    fn room_props_and_rain_stay_outside_the_aquarium() {
        use crate::scene::Room;

        for (width, height) in [(60, 18), (80, 24), (160, 48)] {
            let mut app = App::new(width, height);
            app.hud = false;
            let w = app.fit_scene(width, height).water;
            for theme in [1, 2] {
                app.theme_idx = theme;
                for lamp in [false, true] {
                    app.lamp_on = lamp;
                    app.room = Room::Desk;
                    let desk = draw(&mut app, width, height);
                    for room in [Room::Rain, Room::Study, Room::Sunny] {
                        app.room = room;
                        let other = draw(&mut app, width, height);
                        assert_ne!(desk[(0, 0)].bg, other[(0, 0)].bg);
                        for y in w.y - 1..=w.bottom() {
                            for x in w.x - 1..=w.right() {
                                assert_eq!(desk[(x, y)], other[(x, y)]);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn sunny_window_clouds_pause_and_daylight_survives_lamp_toggle() {
        for (width, height) in [(60, 18), (80, 24), (160, 48)] {
            let mut app = App::new(width, height);
            app.room = crate::scene::Room::Sunny;
            app.hud = false;
            let w = app.fit_scene(width, height).water;
            app.toggle_pause();
            let lit = draw(&mut app, width, height);
            app.lamp_on = false;
            let dim = draw(&mut app, width, height);
            let sun = (width / 7, (w.y - 2) / 2);
            assert_eq!(lit[sun].bg, Color::Rgb(255, 247, 172));
            assert_eq!(lit[sun], dim[sun]);
            for _ in 0..32 {
                app.update();
            }
            assert_eq!(dim, draw(&mut app, width, height));
            app.toggle_pause();
            for _ in 0..32 {
                app.update();
            }
            let later = draw(&mut app, width, height);
            assert_eq!(dim[sun], later[sun]);
            assert!((0..width / 4).any(|x| dim[(x, sun.1)] != later[(x, sun.1)]));
        }
    }

    #[test]
    fn rain_and_glass_reflections_follow_simulation_time() {
        let mut app = App::new(80, 24);
        app.hud = false;
        app.cycle_room();
        app.toggle_pause();
        app.theme_idx = 1; // Midnight has no sunlight shafts.
        let w = app.fit_scene(80, 24).water;
        let before = draw(&mut app, 80, 24);
        app.update();
        assert_eq!(before, draw(&mut app, 80, 24));
        app.toggle_pause();
        for _ in 0..40 {
            app.update();
        }
        let after = draw(&mut app, 80, 24);
        assert!((0..80).any(|x| before[(x, 0)].symbol() != after[(x, 0)].symbol()));
        let glint = (w.x + w.width / 6 - 2, w.y + 1);
        assert_ne!(before[glint].bg, after[glint].bg);
    }

    #[test]
    fn lamp_dims_all_views_and_keeps_the_fish_visible() {
        let mut app = App::new(80, 24);
        app.hud = false;
        app.fish.truncate(1);
        let fish = &mut app.fish[0];
        fish.x = 3.0;
        fish.y = 2.0;
        fish.species_idx = 0;
        fish.depth = 255;
        for view in [View::Diorama, View::Glass, View::Immersive] {
            let scene = app.fit_scene(80, 24);
            assert_eq!(scene.view, view);
            let w = scene.water;
            let fish = &app.fish[0];
            let head = (w.x + fish.x.round() as u16, w.y + fish.y.round() as u16);
            let color = fish.color;
            app.lamp_on = true;
            let lit = draw(&mut app, 80, 24);
            app.lamp_on = false;
            let dim = draw(&mut app, 80, 24);
            assert_eq!(dim[head].fg, color);
            assert_ne!(lit[head].bg, dim[head].bg);
            assert_ne!(lit[(w.x, w.bottom() - 1)].bg, dim[(w.x, w.bottom() - 1)].bg);
            if view == View::Diorama {
                assert_ne!(lit[(40, w.y - 2)].fg, dim[(40, w.y - 2)].fg);
                assert_ne!(lit[(40, 0)].bg, dim[(40, 0)].bg);
            }
            app.cycle_view();
        }
    }
}
