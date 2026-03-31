use rand::Rng;
use ratatui::style::Color;

use crate::sprites::SPECIES;

#[derive(Clone, Copy, PartialEq)]
pub enum Direction {
    Left,
    Right,
}

pub struct Fish {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub species_idx: usize,
    pub color: Color,
    pub direction: Direction,
    pub bobbing_phase: f32,
    pub depth: u8,
    pub anim_tick: u64,
}

impl Fish {
    pub fn new_random(tank_width: u16, tank_height: u16, rng: &mut impl Rng) -> Self {
        let species_idx = rng.gen_range(0..SPECIES.len());
        let species = &SPECIES[species_idx];
        let direction = if rng.gen_bool(0.5) {
            Direction::Right
        } else {
            Direction::Left
        };
        let speed = rng.gen_range(species.speed_range.0..species.speed_range.1);
        let vx = match direction {
            Direction::Right => speed,
            Direction::Left => -speed,
        };
        let color = species.colors[rng.gen_range(0..species.colors.len())];
        let max_x = (tank_width.saturating_sub(species.width) as f32).max(1.0);
        let min_y = 2.0f32; // leave room below surface
        let max_y = (tank_height.saturating_sub(2).saturating_sub(species.height) as f32).max(min_y + 1.0);

        // Crabs hug the bottom
        let y = if species._name == "Crab" {
            max_y
        } else {
            rng.gen_range(min_y..max_y)
        };

        Self {
            x: rng.gen_range(0.0..max_x),
            y,
            vx,
            species_idx,
            color,
            direction,
            bobbing_phase: rng.gen_range(0.0..std::f32::consts::TAU),
            depth: rng.gen_range(0..=255),
            anim_tick: rng.gen_range(0..100),
        }
    }

    pub fn update(&mut self, tank_width: u16, tank_height: u16, rng: &mut impl Rng) {
        let species = &SPECIES[self.species_idx];

        self.anim_tick += 1;
        self.x += self.vx;
        self.bobbing_phase += 0.08;

        // Crabs stay at the bottom, other fish bob
        if species._name != "Crab" {
            self.y += self.bobbing_phase.sin() * 0.12;
        }

        let max_x = tank_width.saturating_sub(species.width) as f32;
        let min_y = 2.0f32;
        let max_y = (tank_height.saturating_sub(2).saturating_sub(species.height) as f32).max(min_y);

        if self.x <= 0.0 {
            self.x = 0.0;
            self.vx = self.vx.abs();
            self.direction = Direction::Right;
        } else if self.x >= max_x {
            self.x = max_x;
            self.vx = -self.vx.abs();
            self.direction = Direction::Left;
        }

        // Crabs stick to the bottom
        if species._name == "Crab" {
            self.y = max_y;
        } else {
            self.y = self.y.clamp(min_y, max_y);
        }

        if rng.gen_bool(0.003) {
            self.vx = -self.vx;
            self.direction = if self.vx > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
        }
    }

    pub fn sprite_lines(&self) -> Vec<&'static str> {
        let species = &SPECIES[self.species_idx];
        let frames = match self.direction {
            Direction::Right => species.frames_right,
            Direction::Left => species.frames_left,
        };
        let frame_idx = (self.anim_tick / 8) as usize % frames.len();
        frames[frame_idx].split('\n').collect()
    }

    /// Color adjusted for depth: farther fish (low depth) are dimmer
    pub fn depth_color(&self) -> Color {
        if let Color::Rgb(r, g, b) = self.color {
            // depth 0=far (dim), 255=near (bright)
            let factor = 0.4 + 0.6 * (self.depth as f32 / 255.0);
            Color::Rgb(
                (r as f32 * factor) as u8,
                (g as f32 * factor) as u8,
                (b as f32 * factor) as u8,
            )
        } else {
            self.color
        }
    }
}
