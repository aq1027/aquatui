pub enum DecorationKind {
    Castle,
    Rock,
    Chest,
}

pub struct Decoration {
    pub x: u16,
    pub kind: DecorationKind,
}

impl Decoration {
    pub fn art(&self) -> &[&str] {
        match self.kind {
            DecorationKind::Castle => &[" [#] ", " | | ", "/---\\", "|   |", "+---+"],
            DecorationKind::Rock => &[" /\\ ", "/  \\", "----"],
            DecorationKind::Chest => &[".___|", "|$$$|", "|___|"],
        }
    }

    pub fn _width(&self) -> u16 {
        self.art().iter().map(|l| l.chars().count() as u16).max().unwrap_or(0)
    }

    pub fn _height(&self) -> u16 {
        self.art().len() as u16
    }
}
