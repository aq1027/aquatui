use crate::decoration::Decoration;

#[derive(Clone, Copy, PartialEq)]
pub enum PlantKind {
    Kelp,
    Grass,
    Coral,
}

pub struct Plant {
    pub x: u16,
    pub kind: PlantKind,
    pub height: u16,
}

impl Plant {
    pub fn garden(width: u16, height: u16, decorations: &[Decoration]) -> Vec<Self> {
        let mut plants = Vec::new();
        // Leave the middle third open. Reserve room for each fan and swaying blade.
        for right in [false, true] {
            let mut inset = 2;
            let mut index = usize::from(right);
            while inset < width / 3 {
                let x = if right { width - 1 - inset } else { inset };
                if decorations.iter().any(|d| x + 2 >= d.x && x < d.x + d.width() + 2) {
                    inset += 1;
                    continue;
                }
                let (kind, h) = match index % 5 {
                    2 if height >= 10 => (PlantKind::Coral, (height / 4).clamp(3, 6)),
                    3 => (PlantKind::Grass, 2),
                    _ => {
                        let percent = [40, 27, 22, 26, 32][index % 5] + x as u32 % 9;
                        (PlantKind::Kelp, ((height as u32 * percent / 100) as u16).max(2))
                    }
                };
                plants.push(Self { x, kind, height: h });
                inset += if kind == PlantKind::Coral { 5 } else { 4 + x % 2 };
                index += 1;
            }
        }
        plants
    }

    /// Return the center of this row and its glyphs, starting at the anchored root.
    pub fn row(&self, h: u16, tick: u64) -> (u16, &'static str) {
        match self.kind {
            PlantKind::Coral => {
                // Bottom-up, with uneven forks so that branches join at every size.
                let fan: &[&str] = match self.height {
                    3 => &["│", " ╰┼╯ ", " Y│Y "],
                    4 => &["│", " ╰┼─╯", " Y│ Y", "  Y  "],
                    5 => &["│", "╰─┼╯ ", "│ Y├╯", "Y  │Y", "   Y "],
                    _ => &["│", " ╰┼─╯", " Y│ │", "╰─┤ Y", "Y ╰╯ ", "  Y  "],
                };
                (self.x, fan[h as usize])
            }
            PlantKind::Grass => (self.x, if h == 0 { "╲│╱" } else { "Y" }),
            PlantKind::Kelp => {
                let phase = tick as f32 * 0.055 + self.x as f32 * 0.41 - h as f32 * 0.23;
                let t = h as f32 / (self.height - 1) as f32;
                let sway = (phase.sin() * t * 1.25).round() as i16;
                let leaves = if h == self.height - 1 {
                    if phase.cos() > 0.0 { "╱" } else { "╲" }
                } else {
                    match (h as u32 + self.x as u32) % 4 {
                        0 => "╲│ ",
                        2 => " │╱",
                        _ => "│",
                    }
                };
                (self.x.saturating_add_signed(sway), leaves)
            }
        }
    }
}
