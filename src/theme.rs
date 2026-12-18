/// Color palette for a tank theme.
pub struct Theme {
    pub name: &'static str,

    // Water gradient: 3 stops (surface, mid, deep) — each is (r, g, b) pair for start/end
    pub surface_top: (u8, u8, u8),
    pub surface_bot: (u8, u8, u8),
    pub mid_top: (u8, u8, u8),
    pub mid_bot: (u8, u8, u8),
    pub deep_top: (u8, u8, u8),
    pub deep_bot: (u8, u8, u8),

    // Surface waves
    pub wave_fg: (u8, u8, u8),
    pub wave_bg: (u8, u8, u8),

    pub kelp: (u8, u8, u8),
    pub coral: (u8, u8, u8),

    // Sand
    pub sand_base: f32, // base brightness for sand bg (0-255 range center)

    // Light rays enabled
    pub light_rays: bool,

    // Status bar
    pub status_bg: (u8, u8, u8),
}

pub const THEMES: &[Theme] = &[
    // 0: Sunlit (default) — bright aqua surface, deep navy floor
    Theme {
        name: "Sunlit",
        kelp: (106, 218, 133),
        coral: (255, 143, 108),
        surface_top: (40, 140, 200),
        surface_bot: (15, 80, 160),
        mid_top: (15, 80, 160),
        mid_bot: (6, 30, 90),
        deep_top: (6, 30, 90),
        deep_bot: (2, 8, 30),
        wave_fg: (200, 235, 255),
        wave_bg: (50, 130, 195),
        sand_base: 130.0,
        light_rays: true,
        status_bg: (15, 15, 25),
    },
    // 1: Midnight — very dark blues/purples, bioluminescent vibe
    Theme {
        name: "Midnight",
        kelp: (87, 207, 193),
        coral: (214, 149, 255),
        surface_top: (8, 15, 50),
        surface_bot: (5, 10, 35),
        mid_top: (5, 10, 35),
        mid_bot: (3, 5, 22),
        deep_top: (3, 5, 22),
        deep_bot: (1, 2, 10),
        wave_fg: (80, 100, 160),
        wave_bg: (10, 15, 45),
        sand_base: 70.0,
        light_rays: false,
        status_bg: (8, 8, 18),
    },
    // 2: Tropical — warm turquoise/emerald, bright and saturated
    Theme {
        name: "Tropical",
        kelp: (179, 233, 90),
        coral: (255, 128, 88),
        surface_top: (20, 200, 180),
        surface_bot: (10, 140, 140),
        mid_top: (10, 140, 140),
        mid_bot: (5, 80, 100),
        deep_top: (5, 80, 100),
        deep_bot: (2, 30, 50),
        wave_fg: (180, 255, 240),
        wave_bg: (30, 160, 150),
        sand_base: 145.0,
        light_rays: true,
        status_bg: (10, 20, 20),
    },
    // 3: Kelp Forest — greenish murky water with moody lighting
    Theme {
        name: "Kelp Forest",
        kelp: (162, 206, 73),
        coral: (249, 184, 96),
        surface_top: (20, 80, 40),
        surface_bot: (12, 55, 30),
        mid_top: (12, 55, 30),
        mid_bot: (5, 30, 18),
        deep_top: (5, 30, 18),
        deep_bot: (2, 12, 8),
        wave_fg: (120, 180, 100),
        wave_bg: (20, 65, 35),
        sand_base: 100.0,
        light_rays: true,
        status_bg: (10, 15, 10),
    },
    // 4: Coral Reef — warm blue with pinkish/purple tints
    Theme {
        name: "Coral Reef",
        kelp: (70, 219, 194),
        coral: (255, 112, 164),
        surface_top: (50, 120, 200),
        surface_bot: (30, 80, 160),
        mid_top: (30, 80, 160),
        mid_bot: (20, 40, 100),
        deep_top: (20, 40, 100),
        deep_bot: (15, 15, 55),
        wave_fg: (190, 210, 255),
        wave_bg: (60, 100, 180),
        sand_base: 135.0,
        light_rays: true,
        status_bg: (18, 12, 22),
    },
];
