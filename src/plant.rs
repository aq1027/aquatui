use rand::Rng;

#[derive(Clone, Copy)]
pub enum PlantKind {
    TallSeaweed,
    ShortGrass,
    Coral,
}

pub struct Plant {
    pub x: u16,
    pub kind: PlantKind,
    pub frame: usize,
    pub height: u16,
}

impl Plant {
    pub fn new_random(tank_width: u16, rng: &mut impl Rng) -> Self {
        let kind = match rng.gen_range(0..3u8) {
            0 => PlantKind::TallSeaweed,
            1 => PlantKind::ShortGrass,
            _ => PlantKind::Coral,
        };
        let height = match kind {
            PlantKind::TallSeaweed => rng.gen_range(3..6),
            PlantKind::ShortGrass => rng.gen_range(1..3),
            PlantKind::Coral => rng.gen_range(2..4),
        };
        Self {
            x: rng.gen_range(1..tank_width.saturating_sub(1).max(2)),
            kind,
            frame: 0,
            height,
        }
    }

    pub fn update(&mut self, tick: u64) {
        let frame_count = match self.kind {
            PlantKind::TallSeaweed => 3,
            PlantKind::ShortGrass => 2,
            PlantKind::Coral => 2,
        };
        self.frame = ((tick / 20) % frame_count) as usize;
    }

    pub fn char_at_height(&self, _h: u16) -> char {
        match self.kind {
            PlantKind::TallSeaweed => match self.frame {
                0 => '}',
                1 => '|',
                _ => '{',
            },
            PlantKind::ShortGrass => match self.frame {
                0 => ',',
                _ => '`',
            },
            PlantKind::Coral => match self.frame {
                0 => 'Y',
                _ => 'T',
            },
        }
    }
}
