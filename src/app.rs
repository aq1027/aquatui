use rand::Rng;

use crate::bubble::Bubble;
use crate::fish::Fish;
use crate::food::Food;
use crate::scene::{Room, Scene, View};
use crate::seabed::Seabed;
use crate::theme::THEMES;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChristmasLights {
    Off,
    Steady,
    Flashing { since: u64 },
}

pub struct App {
    preferred_view: View,
    visible_view: View,
    pub hud: bool,
    pub room: Room,
    pub lamp_on: bool,
    pub christmas_lights: ChristmasLights,
    // Simulation dimensions exclude the room, glass and HUD.
    pub width: u16,
    pub height: u16,
    pub fish: Vec<Fish>,
    pub bubbles: Vec<Bubble>,
    pub seabed: Seabed,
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

        let seabed = Seabed::new(width, height);
        let fish_count = (width as usize / 8).clamp(3, 15);
        let fish = Fish::populate(fish_count, &seabed, &mut rng);

        let plankton_count = (width as usize / 6).clamp(5, 30);
        let plankton: Vec<Plankton> = (0..plankton_count)
            .map(|_| Plankton::new_random(width, height, &mut rng))
            .collect();

        Self {
            preferred_view,
            visible_view: scene.view,
            hud,
            room: Room::default(),
            lamp_on: true,
            christmas_lights: ChristmasLights::Off,
            width,
            height,
            fish,
            bubbles: Vec::new(),
            seabed,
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

        crate::fish::update_all(&mut self.fish, &self.seabed, &self.food, &mut rng);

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
            self.bubbles.push(Bubble::new_random(&self.seabed, &mut rng));
        }

        // Occasionally spawn tiny trail bubbles from fish mouths
        for fish in &self.fish {
            if rng.gen_bool(0.02) && self.bubbles.len() < 80 {
                let (x, y) = fish.mouth();
                self.bubbles.push(Bubble::from_fish(x, y));
            }
        }

        // Update food
        for food in &mut self.food {
            food.update();
        }

        // Fish eat food on contact + despawn food that reached sand
        let fish = &self.fish;
        self.food.retain(|f| {
            if f.y.round() as u16 >= self.seabed.floor(f.x.round() as u16) {
                return false;
            }
            !fish.iter().any(|fish| fish.touches(f))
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
        self.fish.push(Fish::new_random(&self.seabed, &mut rng));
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

    pub fn cycle_christmas_lights(&mut self) {
        self.christmas_lights = match self.christmas_lights {
            ChristmasLights::Off => ChristmasLights::Steady,
            ChristmasLights::Steady => ChristmasLights::Flashing { since: self.tick },
            ChristmasLights::Flashing { .. } => ChristmasLights::Off,
        };
    }

    pub fn cycle_room(&mut self) {
        self.room = self.room.next();
        self.preferred_view = View::Diorama;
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

        self.seabed = Seabed::new(width, height);
        for fish in &mut self.fish {
            fish.x *= new_w / old_w;
            fish.y *= new_h / old_h;
            fish.fit(&self.seabed);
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
                let bottom = self.seabed.floor(food.x.round() as u16) - 1;
                food.y = (food.y / old_h * new_h).clamp(1.0, bottom as f32);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::SPECIES;

    #[test]
    fn food_lands_on_the_local_sand() {
        let mut app = App::new(80, 24);
        app.fish.clear();
        let center = app.width / 2;
        let y = (app.seabed.floor(1) - 1) as f32;
        for x in [1, center] {
            let mut food = Food::new(x as f32);
            food.y = y;
            app.food.push(food);
        }
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(app.food.len(), 1);
        assert_eq!(app.food[0].x, center as f32);
        for _ in 0..20 {
            app.update();
        }
        assert!(app.food.is_empty());
    }

    #[test]
    fn every_species_clears_the_full_width_of_a_slope() {
        let mut app = App::new(160, 48);
        let fish = &mut app.fish[0];
        for (idx, species) in SPECIES.iter().enumerate() {
            fish.species_idx = idx;
            for x in 0..=app.width - species.width {
                fish.x = x as f32;
                fish.y = if species.kind == crate::sprites::Kind::Crab {
                    2.0
                } else {
                    app.height as f32
                };
                fish.fit(&app.seabed);
                let bottom = fish.y as u16 + species.height;
                let span = x..x + species.width;
                assert!(span.clone().all(|col| bottom <= app.seabed.floor(col)));
                assert!(span.map(|col| app.seabed.floor(col)).any(|row| bottom == row));
            }
        }
    }
}
