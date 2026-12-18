use crate::compat::style::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Tiny,
    Standard,
    Fancy,
    Puffer,
    Angelfish,
    Jellyfish,
    Crab,
}

pub struct FishSpecies {
    pub kind: Kind,
    pub frames_right: &'static [&'static str],
    pub frames_left: &'static [&'static str],
    pub width: u16,
    pub height: u16,
    pub speed_range: (f32, f32),
    pub colors: &'static [Color],
}

const JELLY: &[&str] = &[
    ",----.\n(o  o)\n /||\\ ",
    " .--. \n(o  o)\n \\||/ ",
    ",----.\n(o  o)\n /||\\ ",
    ",-==-.\n(o  o)\n |/\\| ",
];
const CRAB: &[&str] = &[" o.o \n/|_|\\", " o.o \n\\|_|/"];

pub const SPECIES: &[FishSpecies] = &[
    // Tiny — zippy little fish
    FishSpecies {
        kind: Kind::Tiny,
        frames_right: &["><>", ">.>"],
        frames_left: &["<><", "<.<"],
        width: 3,
        height: 1,
        speed_range: (0.3, 0.7),
        colors: &[
            Color::Rgb(255, 200, 50),
            Color::Rgb(255, 150, 50),
            Color::Rgb(200, 255, 100),
            Color::Rgb(255, 100, 100),
        ],
    },
    // Standard — workhorse aquarium fish
    FishSpecies {
        kind: Kind::Standard,
        frames_right: &["><))°>", ">\\))°>"],
        frames_left: &["<°((<>", "<°((/>"],
        width: 6,
        height: 1,
        speed_range: (0.15, 0.4),
        colors: &[
            Color::Rgb(255, 100, 50),
            Color::Rgb(100, 200, 255),
            Color::Rgb(255, 80, 80),
            Color::Rgb(255, 200, 100),
        ],
    },
    // Fancy — long graceful fish
    FishSpecies {
        kind: Kind::Fancy,
        frames_right: &[">~<)))°>", "»=<)))°>", ">-<)))°>", "»~<)))°>"],
        frames_left: &["<°(((>~<", "<°(((>=«", "<°(((>-<", "<°(((>~«"],
        width: 8,
        height: 1,
        speed_range: (0.1, 0.3),
        colors: &[
            Color::Rgb(200, 100, 255),
            Color::Rgb(255, 50, 150),
            Color::Rgb(50, 220, 220),
            Color::Rgb(255, 180, 60),
        ],
    },
    // Puffer — round and slow
    FishSpecies {
        kind: Kind::Puffer,
        frames_right: &["><(O°)>", "><(o°)>"],
        frames_left: &["<(°O)><", "<(°o)><"],
        width: 7,
        height: 1,
        speed_range: (0.06, 0.15),
        colors: &[
            Color::Rgb(255, 255, 150),
            Color::Rgb(200, 255, 200),
            Color::Rgb(255, 220, 180),
        ],
    },
    // Angelfish — tall multi-line, slow and majestic
    FishSpecies {
        kind: Kind::Angelfish,
        frames_right: &[" /\\\n|°>\n \\/", " /\\\n|.>\n \\/"],
        frames_left: &["/\\ \n<°|\n\\/ ", "/\\ \n<.|\n\\/ "],
        width: 3,
        height: 3,
        speed_range: (0.06, 0.15),
        colors: &[
            Color::Rgb(255, 215, 0),
            Color::Rgb(255, 255, 255),
            Color::Rgb(200, 180, 255),
        ],
    },
    // Jellyfish — drifts slowly, translucent feel
    FishSpecies {
        kind: Kind::Jellyfish,
        frames_right: JELLY,
        frames_left: JELLY,
        width: 6,
        height: 3,
        speed_range: (0.02, 0.08),
        colors: &[
            Color::Rgb(200, 150, 255),
            Color::Rgb(150, 200, 255),
            Color::Rgb(255, 180, 220),
        ],
    },
    // Crab — sits near the bottom, moves sideways
    FishSpecies {
        kind: Kind::Crab,
        frames_right: CRAB,
        frames_left: CRAB,
        width: 5,
        height: 2,
        speed_range: (0.05, 0.12),
        colors: &[Color::Rgb(255, 80, 60), Color::Rgb(220, 100, 80)],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_poses_fit_their_declared_bounds() {
        for species in SPECIES {
            for frames in [species.frames_left, species.frames_right] {
                assert!(frames.len() >= 2 && frames[0] != frames[1], "{:?}", species.kind);
                for frame in frames {
                    assert_eq!(frame.lines().count(), species.height as usize, "{frame}");
                    for line in frame.lines() {
                        assert_eq!(line.chars().count(), species.width as usize, "{frame}");
                        assert_eq!(
                            crate::compat::text::Line::from(line).width(),
                            species.width as usize,
                            "{frame}"
                        );
                    }
                }
            }
        }
    }
}
