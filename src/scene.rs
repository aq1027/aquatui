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

    pub fn draw_surround(&self, buf: &mut Buffer, theme: &Theme) {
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
            draw_room(buf, w, tint, self.hud);
        }

        let steel = Rgb(73, 87, 105);
        let dark = Rgb(16, 22, 33);
        let lip = mix((45, 56, 72), tint, 0.48);
        for x in left..=right {
            let corner = x == left || x == right;
            paint(buf, x, lid, '▄', if corner { steel } else { lip }, dark);
            paint(buf, x, base, '▀', if corner { steel } else { Rgb(47, 57, 73) }, dark);
        }
        // A small illuminated switch inset in the hood.
        paint(buf, right - 3, lid, '▪', Rgb(129, 241, 201), dark);
        for y in w.y..base {
            let depth = (y - w.y) as f32 / w.height as f32;
            let edge = mix(theme.deep_bot, tint, 0.72 - depth * 0.42);
            let seam = mix(theme.deep_bot, tint, 0.28 - depth * 0.18);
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

fn draw_room(buf: &mut Buffer, w: Rect, tint: Rgb8, hud: bool) {
    let width = buf.area.width;
    let desk = w.bottom() + 1;
    let lamp = w.y - 2;
    let start = w.x + w.width / 4;
    let end = w.right() - w.width / 4;

    for y in 0..desk {
        for x in 0..width {
            // Only the narrow strips outside the tank need wall shading.
            if y > lamp && (w.x - 1..=w.right()).contains(&x) {
                continue;
            }
            let glow = if y <= lamp {
                let distance = x.abs_diff(x.clamp(start, end)) as f32 / 9.0;
                0.22 / (1.0 + distance * distance + (lamp - y) as f32)
            } else {
                let distance = x.min(width - x - 1) as f32 / w.x as f32;
                let falloff = 1.0 - (y - lamp) as f32 / w.height as f32;
                distance * falloff.max(0.0) * 0.24
            };
            let wall = if x % 13 == 0 { (29, 23, 35) } else { (34, 27, 39) };
            buf[(x, y)].set_bg(mix(wall, tint, glow));
        }
    }

    for x in start..end {
        let light = if x == start || x == end - 1 {
            Rgb(73, 82, 96)
        } else {
            mix((255, 255, 245), tint, 0.5)
        };
        paint(buf, x, lamp, '▄', light, Rgb(55, 60, 74));
    }

    for x in 0..width {
        let under_tank = (w.x - 1..=w.right()).contains(&x);
        let grain = (x as f32 * 0.43).sin() * 0.08 + (x as f32 * 0.12).cos() * 0.12;
        let wood = mix((85, 48, 42), (182, 109, 64), 0.54 + grain);
        let shadow = if under_tank { Rgb(42, 27, 32) } else { Rgb(165, 103, 68) };
        paint(buf, x, desk, '▀', shadow, wood);
        if desk + 1 < buf.area.height - u16::from(hud) {
            paint(
                buf,
                x,
                desk + 1,
                '▀',
                mix((56, 31, 32), (130, 69, 45), 0.46 - grain),
                Rgb(39, 24, 29),
            );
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
