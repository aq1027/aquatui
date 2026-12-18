use rand::{Rng, seq::SliceRandom};

use crate::compat::style::Color;
use crate::food::Food;
use crate::seabed::Seabed;
use crate::sprites::{Kind, SPECIES};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    fn sign(self) -> f32 {
        if self == Self::Right { 1.0 } else { -1.0 }
    }

    fn reverse(self) -> Self {
        if self == Self::Right { Self::Left } else { Self::Right }
    }
}

pub struct Fish {
    pub x: f32,
    pub y: f32,
    vx: f32,
    base_speed: f32,
    pub species_idx: usize,
    pub color: Color,
    pub direction: Direction,
    pub depth: u8,
    pub anim_tick: u64,
    turn_cooldown: u8,
}

impl Fish {
    pub fn new_random(seabed: &Seabed, rng: &mut impl Rng) -> Self {
        Self::spawn(rng.gen_range(0..SPECIES.len()), seabed, rng)
    }

    fn spawn(species_idx: usize, seabed: &Seabed, rng: &mut impl Rng) -> Self {
        let species = &SPECIES[species_idx];
        let direction = if rng.gen_bool(0.5) {
            Direction::Right
        } else {
            Direction::Left
        };
        let base_speed = rng.gen_range(species.speed_range.0..species.speed_range.1);
        let x = rng.gen_range(0.0..=(seabed.width() - species.width) as f32);
        let floor = seabed.support(x.round() as u16, species.width) - species.height;
        Self {
            x,
            y: if species.kind == Kind::Crab {
                floor as f32
            } else {
                rng.gen_range(2.0..=floor as f32)
            },
            vx: base_speed * direction.sign(),
            base_speed,
            species_idx,
            color: species.colors[rng.gen_range(0..species.colors.len())],
            direction,
            depth: rng.gen_range(0..=255),
            anim_tick: rng.gen_range(0..100),
            turn_cooldown: 0,
        }
    }

    pub fn populate(count: usize, seabed: &Seabed, rng: &mut impl Rng) -> Vec<Self> {
        let mut fish = Vec::with_capacity(count);
        // Reserve three existing slots for a loose shoal in tanks with swimming room.
        if count >= 7 && seabed.floor(seabed.width() / 2) >= 11 {
            let tiny = SPECIES.iter().position(|s| s.kind == Kind::Tiny).unwrap();
            let direction = if rng.gen_bool(0.5) {
                Direction::Right
            } else {
                Direction::Left
            };
            let center = seabed.width() as f32 * rng.gen_range(0.3..0.7);
            let y = seabed.floor(center as u16) as f32 * rng.gen_range(0.32..0.58);
            for (dx, dy) in [(-5.0, -1.0), (-4.0, 1.0), (0.0, 0.0)] {
                let mut member = Self::spawn(tiny, seabed, rng);
                member.x = center + dx * direction.sign();
                member.y = y + dy;
                member.direction = direction;
                member.vx = member.base_speed * direction.sign();
                member.fit(seabed);
                fish.push(member);
            }
        }
        // Shuffle the remaining species before allowing repeats, so the first
        // view has variety even when there are only a few slots.
        let mut choices: Vec<_> = (0..SPECIES.len())
            .filter(|&i| fish.is_empty() || SPECIES[i].kind != Kind::Tiny)
            .collect();
        choices.shuffle(rng);
        for idx in choices.into_iter().cycle().take(count - fish.len()) {
            let mut next = Self::spawn(idx, seabed, rng);
            for _ in 0..8 {
                if !fish.iter().any(|other| next.overlaps(other)) {
                    break;
                }
                next = Self::spawn(idx, seabed, rng);
            }
            fish.push(next);
        }
        fish
    }

    fn overlaps(&self, other: &Self) -> bool {
        let a = &SPECIES[self.species_idx];
        let b = &SPECIES[other.species_idx];
        let dx = other.x.round() - self.x.round();
        let dy = other.y.round() - self.y.round();
        dx < a.width as f32 && -dx < b.width as f32 && dy < a.height as f32 && -dy < b.height as f32
    }

    fn kind(&self) -> Kind {
        SPECIES[self.species_idx].kind
    }

    pub fn mouth(&self) -> (f32, f32) {
        let species = &SPECIES[self.species_idx];
        let span = (species.width - 1) as f32;
        match species.kind {
            Kind::Crab => (self.x + span / 2.0, self.y),
            Kind::Jellyfish => (self.x + span / 2.0, self.y + 1.0),
            _ => {
                let offset = if self.direction == Direction::Right { span } else { 0.0 };
                (self.x + offset, self.y + (species.height / 2) as f32)
            }
        }
    }

    pub fn touches(&self, pellet: &Food) -> bool {
        let (x, y) = self.mouth();
        (x - pellet.x).abs() <= 1.0 && (y - pellet.y).abs() <= 1.0
    }

    fn nearest_food<'a>(&self, food: &'a [Food]) -> Option<&'a Food> {
        let (x, y) = self.mouth();
        let distance = |f: &Food| (f.x - x).powi(2) + (f.y - y).powi(2);
        food.iter()
            .filter(|f| distance(f) < 225.0)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    fn chase(&mut self, pellet: &Food) -> (f32, f32) {
        let center = self.x + (SPECIES[self.species_idx].width - 1) as f32 * 0.5;
        // Choose the facing from the body center. A pellet between the two possible
        // mouth positions would otherwise reverse the sprite on every tick.
        self.direction = if pellet.x >= center {
            Direction::Right
        } else {
            Direction::Left
        };
        let (x, y) = self.mouth();
        let speed = self.base_speed * 1.8;
        ((pellet.x - x).clamp(-speed, speed), (pellet.y - y).clamp(-0.30, 0.30))
    }

    fn cruise(&self) -> (f32, f32) {
        let phase = self.anim_tick as f32;
        let forward = self.direction.sign() * self.base_speed;
        match self.kind() {
            Kind::Crab => {
                let speed = if self.anim_tick % 72 < 30 { forward * 2.2 } else { 0.0 };
                (speed, 0.0)
            }
            Kind::Jellyfish => {
                // A short contraction followed by a longer, slower descent.
                let dy = if self.anim_tick % 48 < 12 { -0.21 } else { 0.07 };
                (forward, dy)
            }
            _ => (
                forward * (1.0 + 0.20 * (phase * 0.045).sin()),
                (phase * 0.075).sin() * 0.085,
            ),
        }
    }

    fn update(&mut self, seabed: &Seabed, food: &[Food], school: &School, index: usize, rng: &mut impl Rng) {
        self.anim_tick += 1;
        self.turn_cooldown = self.turn_cooldown.saturating_sub(1);
        let max_x = (seabed.width() - SPECIES[self.species_idx].width) as f32;
        let target = if self.kind() != Kind::Crab && self.turn_cooldown == 0 {
            self.nearest_food(food)
        } else {
            None
        };
        let (mut desired, dy) = if let Some(pellet) = target {
            self.chase(pellet)
        } else {
            if self.turn_cooldown == 0 && rng.gen_bool(0.003) {
                self.direction = self.direction.reverse();
            }
            let cruise = self.cruise();
            if self.kind() == Kind::Tiny && self.turn_cooldown == 0 {
                let steering = school.steer(index, self, cruise);
                if steering.0.abs() > 0.08 {
                    self.direction = if steering.0 > 0.0 {
                        Direction::Right
                    } else {
                        Direction::Left
                    };
                }
                steering
            } else {
                cruise
            }
        };

        // Brake over the last few ticks of travel and accelerate out of a turn.
        let gap = if desired < 0.0 { self.x } else { max_x - self.x };
        if target.is_none() && gap < self.base_speed * 4.0 && desired != 0.0 {
            self.direction = if desired < 0.0 {
                Direction::Right
            } else {
                Direction::Left
            };
            self.turn_cooldown = 16;
            desired = self.direction.sign() * self.base_speed;
        }
        self.vx += (desired - self.vx) * 0.25;
        if self.kind() == Kind::Crab && desired == 0.0 && self.vx.abs() < 0.01 {
            self.vx = 0.0;
        }
        self.x += self.vx;
        self.y += dy;
        if self.x < 0.0 || self.x > max_x {
            self.vx = 0.0;
        }
        self.fit(seabed);
    }

    pub fn fit(&mut self, seabed: &Seabed) {
        let species = &SPECIES[self.species_idx];
        self.x = self.x.clamp(0.0, (seabed.width() - species.width) as f32);
        let floor = (seabed.support(self.x.round() as u16, species.width) - species.height) as f32;
        self.y = if species.kind == Kind::Crab {
            floor
        } else {
            self.y.clamp(2.0, floor)
        };
    }

    pub fn sprite_lines(&self) -> std::str::Lines<'static> {
        let species = &SPECIES[self.species_idx];
        let frames = match self.direction {
            Direction::Right => species.frames_right,
            Direction::Left => species.frames_left,
        };
        let step = match species.kind {
            Kind::Crab if self.vx.abs() < 0.01 => 0,
            Kind::Crab => self.anim_tick / 4,
            Kind::Jellyfish => (self.anim_tick % 48 + 12) / 12,
            _ => self.anim_tick / 8,
        };
        frames[step as usize % frames.len()].lines()
    }

    pub fn pigment(&self, ch: char) -> Color {
        let eye = ch == '°'
            || matches!(
                (self.kind(), ch),
                (Kind::Jellyfish | Kind::Crab, 'o') | (Kind::Angelfish, '.')
            );
        if eye {
            return Color::Rgb(255, 248, 213);
        }
        if matches!(ch, '/' | '\\' | '~' | '=' | '«' | '»' | '-')
            && let Color::Rgb(r, g, b) = self.color
        {
            return Color::Rgb(r / 2 + 110, g / 2 + 94, b / 2 + 126);
        }
        self.color
    }
}

struct Neighbor {
    index: usize,
    x: f32,
    y: f32,
    vx: f32,
}

struct School(Vec<Neighbor>);

impl School {
    // A stable snapshot prevents later fish from reacting to already-moved neighbors.
    fn snapshot(fish: &[Fish]) -> Self {
        let mut members: Vec<_> = fish
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind() == Kind::Tiny)
            .map(|(index, f)| Neighbor {
                index,
                x: f.x,
                y: f.y,
                vx: f.vx,
            })
            .collect();
        members.sort_unstable_by(|a, b| a.x.total_cmp(&b.x).then(a.index.cmp(&b.index)));
        Self(members)
    }

    fn steer(&self, index: usize, fish: &Fish, cruise: (f32, f32)) -> (f32, f32) {
        // Inspect at most eight candidates on either side, even in large user-added shoals.
        let mid = self
            .0
            .partition_point(|n| n.x < fish.x || (n.x == fish.x && n.index < index));
        let nearby = &self.0[mid.saturating_sub(8)..(mid + 9).min(self.0.len())];
        let (mut count, mut speed, mut offset_x, mut offset_y) = (0.0, 0.0, 0.0, 0.0);
        let (mut avoid_x, mut avoid_y) = (0.0, 0.0);
        for other in nearby {
            let dx = other.x - fish.x;
            let dy = other.y - fish.y;
            if other.index == index || dx * dx + 4.0 * dy * dy > 18.0 * 18.0 {
                continue;
            }
            count += 1.0;
            speed += other.vx;
            offset_x += dx;
            offset_y += dy;
            if dx.abs() < 4.5 && dy.abs() < 1.6 {
                avoid_x -= dx * 0.045;
                avoid_y += if dy.abs() > 0.05 {
                    -dy.signum()
                } else if index < other.index {
                    -1.0
                } else {
                    1.0
                };
            }
        }
        if count == 0.0 {
            return cruise;
        }
        let vx = 0.32 * cruise.0 + 0.68 * speed / count + offset_x / count * 0.012 + avoid_x;
        let vy = 0.45 * cruise.1 + offset_y / count * 0.028 + avoid_y * 0.11;
        (vx.clamp(-0.8, 0.8), vy.clamp(-0.18, 0.18))
    }
}

pub fn update_all(fish: &mut [Fish], seabed: &Seabed, food: &[Food], rng: &mut impl Rng) {
    let school = School::snapshot(fish);
    for (index, fish) in fish.iter_mut().enumerate() {
        fish.update(seabed, food, &school, index, rng);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn swimmer(kind: Kind, bed: &Seabed) -> Fish {
        let idx = SPECIES.iter().position(|s| s.kind == kind).unwrap();
        let mut fish = Fish::spawn(idx, bed, &mut StdRng::seed_from_u64(80));
        fish.x = 20.0;
        fish.y = 6.0;
        fish.anim_tick = 0;
        fish.direction = Direction::Right;
        fish.vx = fish.base_speed;
        fish.fit(bed);
        fish
    }

    #[test]
    fn starting_shoal_and_all_species_fit_a_standard_tank() {
        let bed = Seabed::new(72, 17);
        let mut rng = StdRng::seed_from_u64(50);
        let fish = Fish::populate(9, &bed, &mut rng);
        assert_eq!(fish.len(), 9);
        assert_eq!(fish.iter().filter(|f| f.kind() == Kind::Tiny).count(), 3);
        assert!(
            SPECIES
                .iter()
                .all(|species| fish.iter().any(|f| f.kind() == species.kind))
        );
        for (i, f) in fish.iter().enumerate() {
            assert!(fish[..i].iter().all(|other| !f.overlaps(other)));
        }
    }

    #[test]
    fn shoal_crosses_the_tank_and_turns_together() {
        let bed = Seabed::new(72, 17);
        let mut rng = StdRng::seed_from_u64(50);
        let mut fish = Fish::populate(9, &bed, &mut rng);
        let mut left = false;
        let mut right = false;
        for _ in 0..600 {
            update_all(&mut fish, &bed, &[], &mut rng);
            left |= fish[..3].iter().all(|f| f.x < 18.0);
            right |= fish[..3].iter().all(|f| f.x > 54.0);
        }
        assert!(left && right);
    }

    #[test]
    fn mouth_tracks_the_head_and_only_eats_near_it() {
        let bed = Seabed::new(70, 20);
        let mut fish = swimmer(Kind::Standard, &bed);
        let left = Food {
            x: 20.0,
            y: 6.0,
            speed: 0.0,
        };
        let right = Food {
            x: 25.0,
            y: 6.0,
            speed: 0.0,
        };
        let food = [left, right];
        assert!(fish.touches(&food[1]) && !fish.touches(&food[0]));
        assert_eq!(fish.nearest_food(&food).unwrap().x, 25.0);
        fish.direction = Direction::Left;
        assert!(fish.touches(&food[0]) && !fish.touches(&food[1]));
        assert_eq!(fish.nearest_food(&food).unwrap().x, 20.0);
        assert_eq!(swimmer(Kind::Angelfish, &bed).mouth(), (22.0, 7.0));
        assert_eq!(swimmer(Kind::Jellyfish, &bed).mouth(), (22.5, 7.0));
    }

    #[test]
    fn braking_precedes_a_wall_turn() {
        let bed = Seabed::new(70, 20);
        let mut fish = swimmer(Kind::Standard, &bed);
        let mut rng = StdRng::seed_from_u64(1);
        fish.x = 64.0 - 3.0 * fish.base_speed;
        let start = fish.x;
        fish.update(&bed, &[], &School(vec![]), 0, &mut rng);
        assert!(fish.vx > 0.0 && fish.vx < fish.base_speed);
        for _ in 0..12 {
            fish.update(&bed, &[], &School(vec![]), 0, &mut rng);
            assert!(fish.x < 64.0);
        }
        assert!(fish.x < start && fish.vx < 0.0);
    }

    #[test]
    fn jellyfish_pulse_and_crabs_rest() {
        let bed = Seabed::new(70, 20);
        let mut rng = StdRng::seed_from_u64(2);
        let mut tank = [swimmer(Kind::Jellyfish, &bed), swimmer(Kind::Crab, &bed)];
        let start = tank[0].y;
        for _ in 0..11 {
            update_all(&mut tank, &bed, &[], &mut rng);
        }
        assert!(tank[0].y < start - 2.0);
        assert!(tank[1].x > 20.0);
        for _ in 11..48 {
            update_all(&mut tank, &bed, &[], &mut rng);
        }
        assert!((tank[0].y - start).abs() < 0.01);
        let resting = tank[1].x;
        for _ in 48..70 {
            update_all(&mut tank, &bed, &[], &mut rng);
        }
        assert_eq!(tank[1].x, resting);
    }

    #[test]
    fn shoal_separates_and_matches_a_nearby_swimmer() {
        let bed = Seabed::new(70, 20);
        let mut pair = [swimmer(Kind::Tiny, &bed), swimmer(Kind::Tiny, &bed)];
        let school = School::snapshot(&pair);
        assert!(school.steer(0, &pair[0], (0.4, 0.0)).1 < 0.0);
        assert!(school.steer(1, &pair[1], (0.4, 0.0)).1 > 0.0);
        pair[1].x += 6.0;
        pair[1].vx = -0.6;
        let school = School::snapshot(&pair);
        pair[1].vx = 0.5;
        assert!(school.steer(0, &pair[0], (0.4, 0.0)).0 < 0.0);
        pair[1].x += 25.0;
        assert_eq!(School::snapshot(&pair).steer(0, &pair[0], (0.4, 0.0)), (0.4, 0.0));
    }

    #[test]
    fn falling_pellet_overrides_schooling() {
        let bed = Seabed::new(70, 20);
        let mut tank = [swimmer(Kind::Tiny, &bed), swimmer(Kind::Tiny, &bed)];
        tank[1].x += 8.0;
        let mut rng = StdRng::seed_from_u64(3);
        let mut pellet = Food::new(14.0);
        for _ in 0..60 {
            update_all(&mut tank, &bed, std::slice::from_ref(&pellet), &mut rng);
            pellet.update();
            if tank[0].touches(&pellet) {
                assert_eq!(tank[0].direction, Direction::Left);
                return;
            }
        }
        panic!("Tiny fish never reached the falling food");
    }
}
