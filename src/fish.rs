use crate::compat::style::Color;
use crate::seabed::Seabed;
use rand::Rng;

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
    pub base_speed: f32,
    pub species_idx: usize,
    pub color: Color,
    pub direction: Direction,
    pub bobbing_phase: f32,
    pub depth: u8,
    pub anim_tick: u64,
    pub bounce_cooldown: u8,
}

impl Fish {
    pub fn new_random(seabed: &Seabed, rng: &mut impl Rng) -> Self {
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
        let max_x = (seabed.width().saturating_sub(species.width) as f32).max(1.0);
        let x = rng.gen_range(0.0..max_x);
        let floor = seabed.support(x.round() as u16, species.width) - species.height;
        let y = if species._name == "Crab" {
            floor as f32
        } else {
            rng.gen_range(2.0..=floor as f32)
        };

        Self {
            x,
            y,
            vx,
            base_speed: speed,
            species_idx,
            color,
            direction,
            bobbing_phase: rng.gen_range(0.0..std::f32::consts::TAU),
            depth: rng.gen_range(0..=255),
            anim_tick: rng.gen_range(0..100),
            bounce_cooldown: 0,
        }
    }

    pub fn update(&mut self, seabed: &Seabed, food: &[crate::food::Food], rng: &mut impl Rng) {
        let species = &SPECIES[self.species_idx];

        self.anim_tick += 1;
        self.bounce_cooldown = self.bounce_cooldown.saturating_sub(1);

        // If there's food and we're not in bounce cooldown, steer toward it
        let max_x = seabed.width().saturating_sub(species.width) as f32;

        if !food.is_empty() && species._name != "Crab" && self.bounce_cooldown == 0 {
            let (nearest_food, dist_sq) = food
                .iter()
                .map(|f| {
                    let dx = f.x - self.x;
                    let dy = f.y - self.y;
                    (f, dx * dx + dy * dy)
                })
                .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
                .unwrap();

            let sense_range = 15.0 * 15.0;
            if dist_sq < sense_range {
                let dx = nearest_food.x - self.x;
                let dy = nearest_food.y - self.y;
                let dist = dist_sq.sqrt().max(0.1);

                let chase_speed = self.base_speed * 1.8;
                self.vx = chase_speed * dx.signum();
                self.direction = if self.vx > 0.0 {
                    Direction::Right
                } else {
                    Direction::Left
                };

                self.y += (dy / dist) * 0.3;
            } else {
                // No food in range — restore normal speed
                self.vx = self.base_speed * if self.vx > 0.0 { 1.0 } else { -1.0 };
            }
        } else if self.bounce_cooldown == 0 && food.is_empty() {
            // No food at all — restore normal speed
            self.vx = self.base_speed * if self.vx > 0.0 { 1.0 } else { -1.0 };
        }

        self.x += self.vx;
        self.bobbing_phase += 0.08;

        if species._name != "Crab" {
            self.y += self.bobbing_phase.sin() * 0.12;
        }

        if self.x <= 0.0 {
            self.x = 0.0;
            self.vx = self.vx.abs();
            self.direction = Direction::Right;
            self.bounce_cooldown = 15;
        } else if self.x >= max_x {
            self.x = max_x;
            self.vx = -self.vx.abs();
            self.direction = Direction::Left;
            self.bounce_cooldown = 15;
        }

        self.fit(seabed);

        if rng.gen_bool(0.003) {
            self.vx = -self.vx;
            self.direction = if self.vx > 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
        }
    }

    pub fn fit(&mut self, seabed: &Seabed) {
        let species = &SPECIES[self.species_idx];
        self.x = self.x.clamp(0.0, (seabed.width() - species.width) as f32);
        let floor = (seabed.support(self.x.round() as u16, species.width) - species.height) as f32;
        self.y = if species._name == "Crab" {
            floor
        } else {
            self.y.clamp(2.0, floor)
        };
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
}
