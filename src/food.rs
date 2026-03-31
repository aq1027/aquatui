pub struct Food {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
}

impl Food {
    pub fn new(x: f32) -> Self {
        Self { x, y: 1.0, speed: 0.15 }
    }

    pub fn update(&mut self) {
        self.y += self.speed;
    }
}
