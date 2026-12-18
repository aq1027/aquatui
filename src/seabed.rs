use crate::decoration::{Decoration, DecorationKind};
use crate::plant::Plant;

/// Water-local row of the first sand cell in each column. Rebuild only on resize.
pub struct Seabed {
    sand: Vec<u16>,
    pub plants: Vec<Plant>,
    pub decorations: Vec<Decoration>,
}

impl Seabed {
    pub fn new(width: u16, height: u16) -> Self {
        let relief = (height / 8).min(5) as f32;
        let mut sand: Vec<_> = (0..width)
            .map(|x| {
                let u = x as f32 / width as f32;
                // High banks on the sides and a shallow valley through the middle.
                let bank = (2.0 * u - 1.0).powi(2);
                let ripple = (u * 14.0 + 0.4).sin() * 0.19 + (x as f32 * 0.31).cos() * 0.10;
                let rise = (0.27 + bank * 0.58 + ripple).clamp(0.0, 1.0);
                height - 1 - (relief * rise).round() as u16
            })
            .collect();

        let mut decorations = Vec::new();
        for (min_width, x, kind) in [
            (21, width / 5, DecorationKind::Rock),
            (41, width - width / 4, DecorationKind::Castle),
            (61, width / 2, DecorationKind::Chest),
        ] {
            let deco = Decoration { x, kind };
            if width < min_width || height < deco.art().len() as u16 + 5 {
                continue;
            }
            // Level the footprint so wide objects sit flush against the sand.
            let pad = &mut sand[x as usize..(x + deco.width()) as usize];
            let level = pad[pad.len() / 2];
            pad.fill(level);
            decorations.push(deco);
        }
        let plants = Plant::garden(width, height, &decorations);
        Self {
            sand,
            plants,
            decorations,
        }
    }

    pub fn width(&self) -> u16 {
        self.sand.len() as u16
    }

    pub fn floor(&self, x: u16) -> u16 {
        self.sand[x as usize]
    }

    /// The highest point below the entire sprite, including its leading edge.
    pub fn support(&self, x: u16, width: u16) -> u16 {
        *self.sand[x as usize..(x + width) as usize].iter().min().unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_is_stable_and_objects_have_level_footing() {
        for (width, height) in [(15, 6), (38, 9), (72, 17), (144, 40)] {
            let bed = Seabed::new(width, height);
            assert_eq!(bed.sand, Seabed::new(width, height).sand);
            assert!(bed.sand.iter().all(|&y| y >= 5 && y < height));
            if height >= 17 {
                assert!(bed.floor(0) < bed.floor(width / 2));
            }
            for d in &bed.decorations {
                assert!((d.x..d.x + d.width()).all(|x| bed.floor(x) == bed.floor(d.x)));
            }
            for plant in &bed.plants {
                assert!(plant.height < bed.floor(plant.x));
                assert!(plant.x < width / 3 || plant.x >= width - width / 3);
                for tick in [0, 45, 90] {
                    assert_eq!(plant.row(0, tick).0, plant.x);
                }
            }
        }
    }
}
