use crate::compat::Frame;
use crate::compat::layout::Position;
use crate::compat::style::{Color, Style};

use crate::app::App;
use crate::theme::THEMES;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let buf = frame.buffer_mut();
    let width = area.width;
    let height = area.height;

    if height < 5 || width < 15 {
        buf.set_string(0, 0, "Too small!", Style::default().fg(Color::Red));
        return;
    }

    let theme = &THEMES[app.theme_idx];

    // Reserve last row for status bar
    let tank_height = height - 1;

    // 1. Background gradient using theme stops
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

        for x in 0..width {
            let mut fr = r;
            let mut fg = g;
            let mut fb = b;

            if theme.light_rays && t < 0.45 {
                let ray = light_ray_intensity(x, y, app.tick);
                let strength = (1.0 - t / 0.45) * ray * 25.0;
                fr = (fr as f32 + strength).min(255.0) as u8;
                fg = (fg as f32 + strength * 1.4).min(255.0) as u8;
                fb = (fb as f32 + strength * 0.8).min(255.0) as u8;
            }

            if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
                cell.set_char(' ');
                cell.set_bg(Color::Rgb(fr, fg, fb));
            }
        }
    }

    // 2. Sand / gravel with light caustic shimmer
    {
        let y = tank_height - 1;
        let sand_pattern: Vec<char> = ".:·.·:·..·:.·.".chars().collect();
        let sand_colors = [
            Color::Rgb(194, 178, 128),
            Color::Rgb(180, 160, 110),
            Color::Rgb(200, 185, 140),
            Color::Rgb(170, 155, 105),
        ];
        for x in 0..width {
            let caustic = caustic_brightness(x, app.tick, 0);
            let base_bg = (theme.sand_base + caustic * 30.0) as u8;
            let sand_bg = Color::Rgb(
                base_bg.saturating_add(10),
                (base_bg as f32 * 0.85) as u8,
                (base_bg as f32 * 0.55) as u8,
            );

            let ch = sand_pattern[x as usize % sand_pattern.len()];
            let fg = sand_colors[x as usize % sand_colors.len()];
            if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
                cell.set_char(ch);
                cell.set_fg(fg);
                cell.set_bg(sand_bg);
            }
        }

        // Also add subtle caustic light patches on the row above sand
        if tank_height > 3 {
            let y2 = tank_height - 2;
            for x in 0..width {
                let c = caustic_brightness(x, app.tick, 1);
                if c > 0.6
                    && let Some(cell) = buf.cell_mut(Position::new(x, y2))
                {
                    let boost = ((c - 0.6) * 40.0) as u8;
                    let bg = Color::Rgb(
                        theme.deep_bot.0.saturating_add(boost),
                        theme.deep_bot.1.saturating_add(boost),
                        theme.deep_bot.2.saturating_add(boost / 2),
                    );
                    cell.set_bg(bg);
                }
            }
        }
    }

    // 3. Decorations (back layer) with subtle color per type
    {
        let sand_y = tank_height - 1;
        for deco in &app.decorations {
            let art = deco.art();
            let deco_h = art.len() as u16;
            let color = match deco.kind {
                crate::decoration::DecorationKind::Castle => Color::Rgb(140, 140, 160),
                crate::decoration::DecorationKind::Rock => Color::Rgb(130, 125, 110),
                crate::decoration::DecorationKind::Chest => Color::Rgb(170, 140, 60),
            };
            let style = Style::default().fg(color);
            for (i, line) in art.iter().enumerate() {
                let y = sand_y.saturating_sub(deco_h).saturating_add(i as u16);
                if y > 0 && y < sand_y {
                    buf.set_string(deco.x, y, *line, style);
                }
            }
        }
    }

    // 4. Plants with per-level color variation (lighter tips)
    {
        let sand_y = tank_height - 1;
        for plant in app.plants.iter() {
            for h in 0..plant.height {
                let y = sand_y.saturating_sub(1 + h);
                if y > 0 && y < sand_y {
                    let ch = plant.char_at_height(h);
                    // Lighter green at the tips (higher h)
                    let tip_t = h as f32 / plant.height.max(1) as f32;
                    let fg = Color::Rgb(lerp(25, 70, tip_t), lerp(120, 200, tip_t), lerp(25, 50, tip_t));
                    if let Some(cell) = buf.cell_mut(Position::new(plant.x, y)) {
                        cell.set_char(ch);
                        cell.set_fg(fg);
                    }
                }
            }
        }
    }

    // 5. Fish sorted by depth (far→near) with depth-based dimming
    {
        let mut sorted_fish: Vec<&crate::fish::Fish> = app.fish.iter().collect();
        sorted_fish.sort_by_key(|f| f.depth);

        for fish in sorted_fish {
            let lines = fish.sprite_lines();
            let fx = fish.x.round() as u16;
            let fy = fish.y.round() as u16;
            let style = Style::default().fg(fish.depth_color());

            for (dy, line) in lines.iter().enumerate() {
                let draw_y = fy + dy as u16;
                if draw_y > 0 && draw_y < tank_height.saturating_sub(1) && fx < width {
                    buf.set_string(fx, draw_y, *line, style);
                }
            }
        }
    }

    // 6. Bubbles with size-based opacity
    for bubble in &app.bubbles {
        let bx = bubble.x.round() as u16;
        let by = bubble.y.round() as u16;
        if by > 0
            && by < tank_height.saturating_sub(1)
            && bx < width
            && let Some(cell) = buf.cell_mut(Position::new(bx, by))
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

    // 7. Food particles
    for food in &app.food {
        let fx = food.x.round() as u16;
        let fy = food.y.round() as u16;
        if fy > 0
            && fy < tank_height.saturating_sub(1)
            && fx < width
            && let Some(cell) = buf.cell_mut(Position::new(fx, fy))
        {
            cell.set_char('·');
            cell.set_fg(Color::Rgb(220, 170, 60));
        }
    }

    // 7b. Ambient plankton particles
    for p in &app.plankton {
        let px = p.x.round() as u16;
        let py = p.y.round() as u16;
        if py > 0
            && py < tank_height.saturating_sub(1)
            && px < width
            && let Some(cell) = buf.cell_mut(Position::new(px, py))
        {
            cell.set_char(p.ch);
            cell.set_fg(Color::Rgb(80, 110, 140));
        }
    }

    // 8. Surface waves (top row) — two-tone wave with slow drift
    {
        let wave_a: Vec<char> = "~≈~≈~≈~≈".chars().collect();
        let wave_b: Vec<char> = "≈~≈~≈~≈~".chars().collect();
        let use_b = (app.tick / 6).is_multiple_of(2);
        let wave = if use_b { &wave_b } else { &wave_a };
        for x in 0..width {
            let idx = (x as usize + app.wave_offset) % wave.len();
            let ch = wave[idx];
            if let Some(cell) = buf.cell_mut(Position::new(x, 0)) {
                cell.set_char(ch);
                cell.set_fg(Color::Rgb(theme.wave_fg.0, theme.wave_fg.1, theme.wave_fg.2));
                cell.set_bg(Color::Rgb(theme.wave_bg.0, theme.wave_bg.1, theme.wave_bg.2));
            }
        }
    }

    // 8b. Bubble pop splashes on the wave row
    for pop in &app.pops {
        let ch = if pop.ttl >= 2 { '*' } else { '·' };
        if pop.x < width
            && let Some(cell) = buf.cell_mut(Position::new(pop.x, 0))
        {
            cell.set_char(ch);
            cell.set_fg(Color::Rgb(255, 255, 255));
        }
    }

    // 9. Status bar (bottom row)
    {
        let y = height - 1;
        let status_bg = Color::Rgb(theme.status_bg.0, theme.status_bg.1, theme.status_bg.2);
        // Clear the row
        for x in 0..width {
            if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
                cell.set_char(' ');
                cell.set_bg(status_bg);
            }
        }

        let fish_count = app.fish.len();
        let bubble_state = if app.bubble_generator { "on" } else { "off" };
        let pause_state = if app.paused { " [PAUSED]" } else { "" };

        let now = chrono::Local::now();
        let clock = if app.clock_24h {
            now.format("%H:%M").to_string()
        } else {
            now.format("%I:%M %p").to_string()
        };

        let left = format!(
            " \u{1F41F} {fish_count}  \u{25CB} bubbles:{bubble_state}  {}{pause_state}",
            theme.name
        );

        #[cfg(feature = "tui")]
        let right = format!("{clock}  q:quit +/-:fish f:feed b:bub p:pause t:theme c:clock ");
        #[cfg(feature = "web")]
        let right = format!("{clock}  +/-:fish f:feed b:bub p:pause t:theme c:clock ");

        let left_style = Style::default().fg(Color::Rgb(140, 160, 180)).bg(status_bg);
        let right_style = Style::default().fg(Color::Rgb(90, 100, 115)).bg(status_bg);

        buf.set_string(0, y, &left, left_style);
        let rx = width.saturating_sub(right.len() as u16);
        buf.set_string(rx, y, &right, right_style);
    }
}

/// Diagonal light rays from the surface — gives a sunlit underwater feel
fn light_ray_intensity(x: u16, y: u16, tick: u64) -> f32 {
    let t = tick as f32 * 0.02;
    let xf = x as f32;
    let yf = y as f32;
    // Diagonal bands that slowly drift
    let v = ((xf - yf * 1.5) * 0.12 + t).sin();
    // Only show the bright peaks
    (v * 0.5 + 0.5).powf(3.0)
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
