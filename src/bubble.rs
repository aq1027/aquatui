use crate::seabed::Seabed;
use rand::Rng;

pub enum BubbleSize {
    Small,
    Medium,
    Large,
    Tiny, // for fish trail bubbles
}

pub struct Bubble {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub wobble_phase: f32,
    pub size: BubbleSize,
}

impl Bubble {
    pub fn new_random(seabed: &Seabed, rng: &mut impl Rng) -> Self {
        let size = match rng.gen_range(0..3u8) {
            0 => BubbleSize::Small,
            1 => BubbleSize::Medium,
            _ => BubbleSize::Large,
        };
        let speed = match size {
            BubbleSize::Small => rng.gen_range(0.1..0.2),
            BubbleSize::Medium => rng.gen_range(0.2..0.35),
            BubbleSize::Large => rng.gen_range(0.3..0.5),
            BubbleSize::Tiny => 0.15,
        };
        let x = rng.gen_range(0..seabed.width());
        Self {
            x: x as f32,
            y: (seabed.floor(x) - 1) as f32,
            speed,
            wobble_phase: rng.gen_range(0.0..std::f32::consts::TAU),
            size,
        }
    }

    /// Tiny bubble from a fish's mouth
    pub fn from_fish(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            speed: 0.15,
            wobble_phase: 0.0,
            size: BubbleSize::Tiny,
        }
    }

    pub fn update(&mut self) {
        self.y -= self.speed;
        self.wobble_phase += 0.15;
        self.x += self.wobble_phase.sin() * 0.1;
    }

    pub fn is_off_screen(&self) -> bool {
        self.y < 0.5
    }

    pub fn ch(&self) -> char {
        match self.size {
            BubbleSize::Tiny => '.',
            BubbleSize::Small => '°',
            BubbleSize::Medium => 'o',
            BubbleSize::Large => 'O',
        }
    }
}
