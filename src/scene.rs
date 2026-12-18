use crate::compat::buffer::Buffer;
use crate::compat::layout::Rect;
use crate::compat::style::Color::{self, Rgb};
use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum View {
    #[default]
    Diorama,
    Glass,
    Immersive,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Room {
    #[default]
    Desk,
    Rain,
    Study,
    Sunny,
}

impl Room {
    pub fn next(self) -> Self {
        match self {
            Self::Desk => Self::Rain,
            Self::Rain => Self::Study,
            Self::Study => Self::Sunny,
            Self::Sunny => Self::Desk,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Desk => "Night Desk",
            Self::Rain => "Rainy Window",
            Self::Study => "Warm Study",
            Self::Sunny => "Sunny Window",
        }
    }
}

pub struct Scene {
    pub view: View,
    pub water: Rect,
    pub hud: bool,
}

impl Scene {
    pub fn new(width: u16, height: u16, preferred: View, hud: bool) -> Self {
        let rows = height.saturating_sub(u16::from(hud));
        let view = match preferred {
            View::Diorama if width >= 60 && height >= 18 => View::Diorama,
            View::Diorama | View::Glass if width >= 32 && height >= 12 => View::Glass,
            _ => View::Immersive,
        };
        // Leave a strip of wall above the lamp and one or two rows of desk below the base.
        let (side, top, bottom) = match view {
            View::Diorama => (
                (width / 20).clamp(3, 9),
                (height / 10).clamp(3, 5),
                if height >= 24 { 3 } else { 2 },
            ),
            View::Glass => (1, 1, 1),
            View::Immersive => (0, 0, 0),
        };
        let water = Rect::new(side, top, width - 2 * side, rows - top - bottom);
        Self { view, water, hud }
    }

    pub fn draw_surround(&self, buf: &mut Buffer, theme: &Theme, room: Room, lamp_on: bool, tick: u64) {
        if self.view == View::Immersive {
            return;
        }
        let w = self.water;
        let left = w.x - 1;
        let right = w.right();
        let lid = w.y - 1;
        let base = w.bottom();
        let tint = theme.wave_fg;
        if self.view == View::Diorama {
            draw_room(buf, w, tint, self.hud, room, lamp_on, tick);
        }

        let steel = Rgb(73, 87, 105);
        let dark = Rgb(16, 22, 33);
        let light = if lamp_on { 1.0 } else { 0.45 };
        let lip = mix((45, 56, 72), tint, 0.48 * light);
        for x in left..=right {
            let corner = x == left || x == right;
            paint(buf, x, lid, '▄', if corner { steel } else { lip }, dark);
            paint(buf, x, base, '▀', if corner { steel } else { Rgb(47, 57, 73) }, dark);
        }
        // A small illuminated switch inset in the hood.
        let indicator = if lamp_on { Rgb(129, 241, 201) } else { Rgb(98, 66, 53) };
        paint(buf, right - 3, lid, '▪', indicator, dark);
        for y in w.y..base {
            let depth = (y - w.y) as f32 / w.height as f32;
            let edge = mix(theme.deep_bot, tint, (0.72 - depth * 0.42) * light);
            let seam = mix(theme.deep_bot, tint, (0.28 - depth * 0.18) * light);
            paint(buf, left, y, '▐', edge, seam);
            paint(buf, right, y, '▌', edge, seam);
        }
    }
}

type Rgb8 = (u8, u8, u8);

fn mix(a: Rgb8, b: Rgb8, t: f32) -> Color {
    let lerp = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t) as u8;
    Rgb(lerp(a.0, b.0), lerp(a.1, b.1), lerp(a.2, b.2))
}

fn paint(buf: &mut Buffer, x: u16, y: u16, ch: char, fg: Color, bg: Color) {
    buf[(x, y)].set_char(ch).set_fg(fg).set_bg(bg);
}

fn draw_room(buf: &mut Buffer, w: Rect, tint: Rgb8, hud: bool, room: Room, lamp_on: bool, tick: u64) {
    let width = buf.area.width;
    let desk = w.bottom() + 1;
    let lamp = w.y - 2;
    let start = w.x + w.width / 4;
    let end = w.right() - w.width / 4;

    // Paint the top strip and two margins only. The desk starts below the base.
    for x in 0..width {
        let side = x.min(width - 1 - x);
        let rows = if side < w.x - 1 { desk } else { lamp + 1 };
        for y in 0..rows {
            let glow = if !lamp_on {
                0.0
            } else if y <= lamp {
                let distance = x.abs_diff(x.clamp(start, end)) as f32 / 9.0;
                0.22 / (1.0 + distance * distance + (lamp - y) as f32)
            } else {
                let falloff = 1.0 - (y - lamp) as f32 / w.height as f32;
                side as f32 / w.x as f32 * falloff.max(0.0) * 0.24
            };
            let wall = match room {
                Room::Desk if x % 13 == 0 => (29, 23, 35),
                Room::Desk => (34, 27, 39),
                Room::Study if x % 8 == 0 => (80, 45, 37),
                Room::Study => (98, 57, 40),
                Room::Rain => (21, 35, 62),
                Room::Sunny => {
                    let py = 2 * u32::from(y);
                    let top = daylight(width, lamp, desk, x, py, tick);
                    let bottom = daylight(width, lamp, desk, x, py + 1, tick);
                    paint(buf, x, y, '▀', top, bottom);
                    continue;
                }
            };
            buf[(x, y)].set_bg(mix(wall, tint, glow));
        }
        if room == Room::Rain {
            draw_window_column(buf, x, rows, desk, tick);
        }
    }

    if room == Room::Study {
        draw_study(buf, w.x - 1, desk);
    }
    for x in start..end {
        let light = if x == start || x == end - 1 {
            Rgb(73, 82, 96)
        } else if lamp_on {
            mix((255, 255, 245), tint, 0.5)
        } else {
            Rgb(30, 34, 45)
        };
        paint(buf, x, lamp, '▄', light, Rgb(55, 60, 74));
    }

    let (dark, light) = match room {
        Room::Desk => ((85, 48, 42), (182, 109, 64)),
        Room::Study => ((98, 49, 27), (221, 148, 76)),
        Room::Rain => ((28, 33, 53), (89, 106, 141)),
        Room::Sunny => ((144, 85, 46), (255, 209, 132)),
    };
    for x in 0..width {
        let under_tank = (w.x - 1..=w.right()).contains(&x);
        let grain = (x as f32 * 0.43).sin() * 0.08 + (x as f32 * 0.12).cos() * 0.12;
        let wood = mix(dark, light, 0.54 + grain);
        let shadow = if under_tank {
            mix(dark, (0, 0, 0), 0.48)
        } else {
            mix(dark, light, 0.82)
        };
        paint(buf, x, desk, '▀', shadow, wood);
        if desk + 1 < buf.area.height - u16::from(hud) {
            paint(
                buf,
                x,
                desk + 1,
                '▀',
                mix(dark, light, 0.21 - grain),
                mix(dark, (0, 0, 0), 0.54),
            );
        }
    }
}

// Sample the two halves of each terminal cell separately. Even the smallest
// Diorama has four vertical pixels above the lid for the sun and clouds.
fn daylight(width: u16, lamp: u16, desk: u16, x: u16, py: u32, tick: u64) -> Color {
    let desk = u32::from(desk);
    let lamp = u32::from(lamp);
    let frame = Rgb(255, 239, 198);
    let shadow = Rgb(187, 151, 106);
    if x == width / 4 || x == width - 1 - width / 4 || py == desk {
        return frame;
    }
    if py == desk + 1 || py == desk * 2 - 1 {
        return shadow;
    }

    // Layer two uneven rows of treetops along the lower panes.
    let depth = py as f32 / (2.0 * desk as f32);
    let canopy = (x as f32 * 0.47).sin() * 0.06 + (x as f32 * 0.92).cos() * 0.03;
    if depth > 0.66 + canopy {
        let leaf = (x as u32 * 17 + py * 31) % 13;
        return if depth > 0.80 - canopy {
            mix((50, 108, 78), (107, 150, 77), leaf as f32 / 12.0)
        } else {
            mix((116, 161, 88), (186, 205, 108), leaf as f32 / 12.0)
        };
    }

    let radius = lamp as f32 + 0.65;
    let dx = x.abs_diff(width / 7) as f32 * 0.78;
    let dy = py as f32 - lamp as f32 - 0.5;
    let distance = dx.hypot(dy) / radius;
    if distance <= 1.0 {
        return Rgb(255, 247, 172);
    }

    // A slow bank of clouds moves one column at a time behind the window frame.
    let phase = (x as u64 + 53 - (tick / 32) % 53) % 53;
    let cloud = match phase {
        0..=2 | 8..=11 | 34..=35 | 38..=39 => 1,
        3..=7 | 36..=37 => 2,
        _ => 0,
    };
    if py <= lamp + 1 && py + cloud > lamp + 1 {
        return Rgb(250, 248, 229);
    }
    let sky = (99, 179, 229);
    let glow = (1.0 - distance / 3.5).max(0.0);
    mix(sky, (255, 238, 186), glow.max(depth * 1.3))
}

fn draw_window_column(buf: &mut Buffer, x: u16, rows: u16, desk: u16, tick: u64) {
    // A distant skyline behind the glass, with a few lit apartment windows.
    let block = x as u32 / 4;
    let roof = (desk as u32 * (48 + block * 13 % 27) / 100) as u16;
    let frame = Rgb(38, 45, 64);
    for y in 0..rows {
        if y == desk / 3 || x % 29 == 9 {
            paint(buf, x, y, ' ', frame, frame);
        } else if y >= roof {
            let lit = (x as u32 * 7 + y as u32 * 11) % 13 < 3;
            let color = if (x ^ y).is_multiple_of(2) {
                Rgb(236, 181, 107)
            } else {
                Rgb(119, 171, 208)
            };
            paint(buf, x, y, if lit { '▪' } else { ' ' }, color, Rgb(14, 21, 40));
        }
    }
    // One streak per column with staggered starts and a dry interval between passes.
    let seed = x as u64 * 97 + 37;
    let period = desk as u64 + 11 + seed % 17;
    let drop = (tick / (3 + seed % 3) + seed * 7) % period;
    if drop < rows as u64 && x % 29 != 9 && drop != (desk / 3) as u64 {
        buf[(x, drop as u16)].set_char('╵').set_fg(Rgb(104, 145, 187));
    }
}

fn draw_study(buf: &mut Buffer, margin: u16, desk: u16) {
    if margin < 3 {
        return;
    }
    // Stagger three clothbound books at the left edge.
    let covers = [Rgb(74, 127, 125), Rgb(180, 89, 62), Rgb(160, 121, 56)];
    for (i, cover) in covers.into_iter().enumerate() {
        let end = margin - (i as u16 % 2);
        for x in 0..end {
            let spine = x == end - 1;
            let fg = if spine { Rgb(231, 186, 102) } else { Rgb(213, 184, 142) };
            paint(buf, x, desk - 1 - i as u16, if spine { '▏' } else { '━' }, fg, cover);
        }
    }

    // A terracotta pot and leaves, anchored to the opposite end of the desk.
    let center = buf.area.width - 1 - margin / 2;
    for dx in -1..=1 {
        let x = center.saturating_add_signed(dx);
        paint(buf, x, desk - 1, '▀', Rgb(223, 131, 83), Rgb(151, 67, 45));
    }
    let leaves = if margin >= 5 {
        &["  │  ", " ▀┤  ", "  ├▀ ", " ▀┤  ", "  ╱  "][..]
    } else {
        &[" │ ", "▀┤ ", " ├▀", " ╱ "][..]
    };
    for (h, row) in leaves.iter().enumerate() {
        let left = center - row.chars().count() as u16 / 2;
        for (i, ch) in row.chars().enumerate() {
            if ch != ' ' {
                let color = mix((61, 114, 69), (157, 196, 97), h as f32 / 4.0);
                buf[(left + i as u16, desk - 2 - h as u16)].set_char(ch).set_fg(color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_space_selects_the_surround() {
        for (width, height, expected) in [
            (80, 24, View::Diorama),
            (60, 18, View::Diorama),
            (59, 18, View::Glass),
            (60, 17, View::Glass),
            (32, 12, View::Glass),
            (31, 12, View::Immersive),
            (32, 11, View::Immersive),
        ] {
            let shown = Scene::new(width, height, View::Diorama, true);
            let hidden = Scene::new(width, height, View::Diorama, false);
            assert_eq!(shown.view, expected);
            assert_eq!(hidden.view, expected);
            assert_eq!(hidden.water.height, shown.water.height + 1);
        }
    }
}
