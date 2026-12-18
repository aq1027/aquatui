use rand::Rng;

use crate::bubble::Bubble;
use crate::decoration::{Decoration, DecorationKind};
use crate::fish::Fish;
use crate::food::Food;
use crate::plant::Plant;
use crate::scene::{Scene, View};
use crate::theme::THEMES;

pub struct App {
    preferred_view: View,
    visible_view: View,
    pub hud: bool,
    // Simulation dimensions exclude the room, glass and HUD.
    pub width: u16,
    pub height: u16,
    pub fish: Vec<Fish>,
    pub bubbles: Vec<Bubble>,
    pub plants: Vec<Plant>,
    pub decorations: Vec<Decoration>,
    pub food: Vec<Food>,
    pub plankton: Vec<Plankton>,
    pub pops: Vec<Pop>,
    pub paused: bool,
    pub tick: u64,
    pub bubble_generator: bool,
    pub wave_offset: usize,
    pub theme_idx: usize,
    pub clock_24h: bool,
}

/// Tiny ambient particle drifting through the water
pub struct Plankton {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ch: char,
}

/// Brief splash when a bubble pops at the surface
pub struct Pop {
    pub x: u16,
    pub ttl: u8, // frames remaining
}

impl App {
    pub fn new(screen_width: u16, screen_height: u16) -> Self {
        let preferred_view = View::default();
        let hud = true;
        let scene = Scene::new(screen_width, screen_height, preferred_view, hud);
        let water = scene.water;
        let width = water.width.max(15);
        let height = water.height.max(6);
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

        let plankton_count = (width as usize / 6).clamp(5, 30);
        let plankton: Vec<Plankton> = (0..plankton_count)
            .map(|_| Plankton::new_random(width, height, &mut rng))
            .collect();

        Self {
            preferred_view,
            visible_view: scene.view,
            hud,
            width,
            height,
            fish,
            bubbles: Vec::new(),
            plants,
            decorations,
            food: Vec::new(),
            plankton,
            pops: Vec::new(),
            paused: false,
            tick: 0,
            bubble_generator: true,
            wave_offset: 0,
            theme_idx: 0,
            clock_24h: true,
        }
    }

    pub fn update(&mut self) {
        if self.paused {
            return;
        }

        self.tick += 1;
        let mut rng = rand::thread_rng();

        // Update fish (pass food so they can steer toward it)
        for fish in &mut self.fish {
            fish.update(self.width, self.height, &self.food, &mut rng);
        }

        // Update bubbles — collect pops for ones about to hit the surface
        for bubble in &mut self.bubbles {
            bubble.update();
        }
        self.bubbles.retain(|b| {
            if b.is_off_screen() {
                // Spawn a pop splash (only for non-tiny bubbles)
                if !matches!(b.size, crate::bubble::BubbleSize::Tiny) {
                    self.pops.push(Pop {
                        x: b.x.round() as u16,
                        ttl: 3,
                    });
                }
                false
            } else {
                true
            }
        });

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

        // Fish eat food on contact + despawn food that reached sand
        let sand_y = self.height.saturating_sub(1) as f32;
        let fish = &self.fish;
        self.food.retain(|f| {
            if f.y >= sand_y {
                return false;
            }
            !fish.iter().any(|fsh| {
                let dx = (fsh.x - f.x).abs();
                let dy = (fsh.y - f.y).abs();
                dx < 2.0 && dy < 1.2
            })
        });

        // Animate wave
        self.wave_offset = (self.tick as usize / 3) % 8;

        // Update plankton
        for p in &mut self.plankton {
            p.update(self.width, self.height);
        }

        // Tick down pop animations
        for pop in &mut self.pops {
            pop.ttl = pop.ttl.saturating_sub(1);
        }
        self.pops.retain(|p| p.ttl > 0);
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

    pub fn toggle_clock(&mut self) {
        self.clock_24h = !self.clock_24h;
    }

    pub fn cycle_view(&mut self) {
        self.preferred_view = match self.visible_view {
            View::Diorama => View::Glass,
            View::Glass => View::Immersive,
            View::Immersive => View::Diorama,
        };
    }

    pub fn cycle_theme(&mut self) {
        self.theme_idx = (self.theme_idx + 1) % THEMES.len();
    }

    pub fn fit_scene(&mut self, width: u16, height: u16) -> Scene {
        let scene = Scene::new(width, height, self.preferred_view, self.hud);
        self.visible_view = scene.view;
        let water = scene.water;
        if water.width >= 15 && water.height >= 6 && (self.width, self.height) != (water.width, water.height) {
            self.resize(water.width, water.height);
        }
        scene
    }

    fn resize(&mut self, width: u16, height: u16) {
        let old_w = self.width as f32;
        let old_h = self.height as f32;
        let new_w = width as f32;
        let new_h = height as f32;

        self.width = width;
        self.height = height;

        // Scale fish positions proportionally
        for fish in &mut self.fish {
            let species = &crate::sprites::SPECIES[fish.species_idx];
            let max_x = width.saturating_sub(species.width) as f32;
            let floor = (height - 1 - species.height) as f32;
            fish.x = (fish.x / old_w * new_w).clamp(0.0, max_x);
            fish.y = if species._name == "Crab" {
                floor
            } else {
                (fish.y / old_h * new_h).clamp(2.0, floor)
            };
        }

        // Scale bubble positions
        for bubble in &mut self.bubbles {
            if old_w > 0.0 {
                bubble.x = (bubble.x / old_w * new_w).clamp(0.0, new_w - 1.0);
            }
            if old_h > 0.0 {
                bubble.y = (bubble.y / old_h * new_h).max(0.0);
            }
        }

        // Scale food positions
        for food in &mut self.food {
            if old_w > 0.0 {
                food.x = (food.x / old_w * new_w).clamp(1.0, (new_w - 1.0).max(1.0));
            }
            if old_h > 0.0 {
                food.y = (food.y / old_h * new_h).clamp(1.0, (new_h - 2.0).max(1.0));
            }
        }

        // Scale plankton positions
        for p in &mut self.plankton {
            if old_w > 0.0 {
                p.x = (p.x / old_w * new_w).clamp(0.0, new_w - 1.0);
            }
            if old_h > 0.0 {
                p.y = (p.y / old_h * new_h).clamp(1.0, (new_h - 2.0).max(1.0));
            }
        }

        // Rebuild decorations for new width
        let mut decorations = Vec::new();
        if width > 20 {
            decorations.push(Decoration { x: width / 5, kind: DecorationKind::Rock });
        }
        if width > 40 {
            decorations.push(Decoration { x: width * 3 / 4, kind: DecorationKind::Castle });
        }
        if width > 60 {
            decorations.push(Decoration { x: width / 2, kind: DecorationKind::Chest });
        }
        self.decorations = decorations;

        // Scale plant x positions proportionally
        for plant in &mut self.plants {
            if old_w > 0.0 {
                plant.x = ((plant.x as f32 / old_w * new_w).round() as u16).clamp(1, width.saturating_sub(2).max(1));
            }
        }

        // Clamp pop positions
        for pop in &mut self.pops {
            pop.x = pop.x.min(width.saturating_sub(1));
        }
    }
}

impl Plankton {
    fn new_random(width: u16, height: u16, rng: &mut impl Rng) -> Self {
        let chars = ['·', '∙', '.', '˙'];
        Self {
            x: rng.gen_range(0.0..width as f32),
            y: rng.gen_range(1.0..height.saturating_sub(1) as f32),
            vx: rng.gen_range(-0.03..0.03),
            vy: rng.gen_range(-0.02..0.02),
            ch: chars[rng.gen_range(0..chars.len())],
        }
    }

    fn update(&mut self, width: u16, height: u16) {
        self.x += self.vx;
        self.y += self.vy;

        // Wrap around
        if self.x < 0.0 {
            self.x = width as f32 - 1.0;
        } else if self.x >= width as f32 {
            self.x = 0.0;
        }
        if self.y < 1.0 {
            self.y = height.saturating_sub(2) as f32;
        } else if self.y >= height.saturating_sub(1) as f32 {
            self.y = 1.0;
        }
    }
}
