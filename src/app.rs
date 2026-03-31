use rand::Rng;

use crate::bubble::Bubble;
use crate::decoration::{Decoration, DecorationKind};
use crate::fish::Fish;
use crate::food::Food;
use crate::plant::Plant;
use crate::theme::THEMES;

pub struct App {
    pub width: u16,
    pub height: u16,
    pub fish: Vec<Fish>,
    pub bubbles: Vec<Bubble>,
    pub plants: Vec<Plant>,
    pub decorations: Vec<Decoration>,
    pub food: Vec<Food>,
    pub paused: bool,
    pub tick: u64,
    pub bubble_generator: bool,
    pub wave_offset: usize,
    pub theme_idx: usize,
}

impl App {
    pub fn new(width: u16, height: u16) -> Self {
        let mut rng = rand::thread_rng();

        let fish_count = (width as usize / 8).clamp(3, 15);
        let fish: Vec<Fish> = (0..fish_count)
            .map(|_| Fish::new_random(width, height, &mut rng))
            .collect();

        let plant_count = (width as usize / 10).clamp(2, 10);
        let plants: Vec<Plant> = (0..plant_count).map(|_| Plant::new_random(width, &mut rng)).collect();

        let mut decorations = Vec::new();
        if width > 20 {
            decorations.push(Decoration {
                x: width / 5,
                kind: DecorationKind::Rock,
            });
        }
        if width > 40 {
            decorations.push(Decoration {
                x: width * 3 / 4,
                kind: DecorationKind::Castle,
            });
        }
        if width > 60 {
            decorations.push(Decoration {
                x: width / 2,
                kind: DecorationKind::Chest,
            });
        }

        Self {
            width,
            height,
            fish,
            bubbles: Vec::new(),
            plants,
            decorations,
            food: Vec::new(),
            paused: false,
            tick: 0,
            bubble_generator: true,
            wave_offset: 0,
            theme_idx: 0,
        }
    }

    pub fn update(&mut self) {
        if self.paused {
            return;
        }

        self.tick += 1;
        let mut rng = rand::thread_rng();

        // Update fish
        for fish in &mut self.fish {
            fish.update(self.width, self.height, &mut rng);
        }

        // Update bubbles
        for bubble in &mut self.bubbles {
            bubble.update();
        }
        self.bubbles.retain(|b| !b.is_off_screen());

        // Spawn new bubbles from bottom
        if self.bubble_generator && rng.gen_bool(0.15) && self.bubbles.len() < 60 {
            self.bubbles.push(Bubble::new_random(self.width, self.height, &mut rng));
        }

        // Occasionally spawn tiny trail bubbles from fish mouths
        for fish in &self.fish {
            if rng.gen_bool(0.02) && self.bubbles.len() < 80 {
                let bx = if fish.direction == crate::fish::Direction::Right {
                    fish.x + crate::sprites::SPECIES[fish.species_idx].width as f32
                } else {
                    fish.x - 1.0
                };
                self.bubbles.push(Bubble::from_fish(bx, fish.y));
            }
        }

        // Update plants
        for plant in &mut self.plants {
            plant.update(self.tick);
        }

        // Update food
        for food in &mut self.food {
            food.update();
        }

        // Fish eat nearby food + despawn food that reached sand
        let sand_y = self.height.saturating_sub(1) as f32;
        let fish = &self.fish;
        self.food.retain(|f| {
            if f.y >= sand_y {
                return false;
            }
            !fish.iter().any(|fsh| {
                let dx = (fsh.x - f.x).abs();
                let dy = (fsh.y - f.y).abs();
                dx < 3.0 && dy < 1.5
            })
        });

        // Animate wave
        self.wave_offset = (self.tick as usize / 3) % 8;
    }

    pub fn add_fish(&mut self) {
        let mut rng = rand::thread_rng();
        self.fish.push(Fish::new_random(self.width, self.height, &mut rng));
    }

    pub fn remove_fish(&mut self) {
        self.fish.pop();
    }

    pub fn drop_food(&mut self) {
        let mut rng = rand::thread_rng();
        let count = rng.gen_range(3..8);
        for _ in 0..count {
            let x = rng.gen_range(1.0..(self.width as f32 - 1.0).max(2.0));
            self.food.push(Food::new(x));
        }
    }

    pub fn toggle_bubbles(&mut self) {
        self.bubble_generator = !self.bubble_generator;
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    pub fn cycle_theme(&mut self) {
        self.theme_idx = (self.theme_idx + 1) % THEMES.len();
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        for fish in &mut self.fish {
            fish.x = fish.x.min(width.saturating_sub(3) as f32).max(0.0);
            fish.y = fish.y.clamp(1.0, height.saturating_sub(3) as f32);
        }
    }
}
