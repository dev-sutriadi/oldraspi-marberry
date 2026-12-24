//! The six levels as plain data. Positions are in pixels of the 320x240 picture.

pub const GROUND: f32 = 210.0;

#[derive(Clone, Copy)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy)]
pub struct Berry {
    pub x: f32,
    pub y: f32,
    pub value: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// Inches along a surface, short and long in turn.
    Caterpillar,
    /// Walks, and every few seconds flies up a little.
    Beetle,
    /// Flies left and right.
    Fly,
}

#[derive(Clone, Copy)]
pub struct Enemy {
    pub kind: Kind,
    /// The patrol runs from `from` to `to`.
    pub from: f32,
    pub to: f32,
    /// Where its underside is (on the ground, or in the air for a fly).
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Item {
    /// A bag of stones to throw.
    Stones,
    /// Lets the hero pass through enemies for a while.
    Star,
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub item: Item,
    pub x: f32,
    pub y: f32,
}

pub struct Level {
    pub width: f32,
    /// Which sky, see `art::SKIES`.
    pub sky: usize,
    pub surfaces: &'static [R],
    pub berries: &'static [Berry],
    pub enemies: &'static [Enemy],
    pub pickups: &'static [Pickup],
}

const fn ground(x: f32, w: f32) -> R {
    R { x, y: GROUND, w, h: 40. }
}

const fn island(x: f32, y: f32, w: f32) -> R {
    R { x, y, w, h: 10. }
}

const fn berry(x: f32, y: f32, value: u32) -> Berry {
    Berry { x, y, value }
}

const fn caterpillar(from: f32, to: f32) -> Enemy {
    Enemy { kind: Kind::Caterpillar, from, to, y: GROUND }
}

const fn beetle(from: f32, to: f32) -> Enemy {
    Enemy { kind: Kind::Beetle, from, to, y: GROUND }
}

const fn fly(from: f32, to: f32, y: f32) -> Enemy {
    Enemy { kind: Kind::Fly, from, to, y }
}

const fn stones(x: f32, y: f32) -> Pickup {
    Pickup { item: Item::Stones, x, y }
}

const fn star(x: f32, y: f32) -> Pickup {
    Pickup { item: Item::Star, x, y }
}

pub const LEVELS: [Level; 6] = [
    // 1: berry fields, no enemies.
    Level {
        width: 1800.,
        sky: 0,
        surfaces: &[
            ground(0., 260.), ground(315., 245.), ground(610., 260.), ground(920., 270.), ground(1240., 560.),
            island(115., 166., 65.), island(355., 166., 80.), island(485., 135., 65.), island(805., 166., 75.), island(1130., 166., 75.),
        ],
        berries: &[
            berry(75., 193., 10), berry(145., 151., 20), berry(225., 193., 30), berry(385., 151., 50),
            berry(520., 120., 75), berry(645., 193., 100), berry(710., 146., 20), berry(840., 151., 10),
            berry(965., 193., 30), berry(1040., 141., 50), berry(1280., 193., 75), berry(1660., 193., 100),
        ],
        enemies: &[],
        pickups: &[],
    },
    // 2: the first enemies, and stones to throw at them.
    Level {
        width: 2000.,
        sky: 0,
        surfaces: &[
            ground(0., 420.), ground(475., 400.), ground(930., 330.), ground(1315., 685.),
            island(200., 166., 70.), island(640., 166., 80.), island(1090., 166., 70.), island(1500., 166., 90.), island(1615., 135., 70.),
        ],
        berries: &[
            berry(110., 193., 10), berry(235., 151., 20), berry(447., 160., 30), berry(560., 193., 10),
            berry(680., 151., 50), berry(1000., 193., 20), berry(1125., 151., 30), berry(1545., 151., 50),
            berry(1650., 120., 100), berry(1850., 193., 30),
        ],
        enemies: &[caterpillar(530., 700.), caterpillar(970., 1140.), caterpillar(1380., 1560.), caterpillar(1680., 1830.)],
        pickups: &[stones(330., 193.), stones(1340., 193.)],
    },
    // 3: beetles that take off.
    Level {
        width: 2200.,
        sky: 1,
        surfaces: &[
            ground(0., 300.), ground(360., 300.), ground(720., 220.), ground(1000., 420.), ground(1480., 250.), ground(1790., 410.),
            island(150., 166., 60.), island(490., 166., 70.), island(800., 166., 70.), island(900., 135., 60.),
            island(1150., 166., 90.), island(1560., 166., 80.), island(1960., 166., 70.),
        ],
        berries: &[
            berry(90., 193., 10), berry(180., 151., 20), berry(525., 151., 30), berry(690., 160., 50),
            berry(835., 151., 20), berry(930., 120., 100), berry(1195., 151., 50), berry(1450., 160., 30),
            berry(1600., 151., 20), berry(1995., 151., 75), berry(2080., 193., 30),
        ],
        enemies: &[
            beetle(420., 600.), caterpillar(760., 900.), beetle(1060., 1220.), caterpillar(1250., 1390.),
            beetle(1520., 1690.), caterpillar(1850., 2000.),
        ],
        pickups: &[stones(245., 193.), stones(1035., 193.), stones(1815., 193.)],
    },
    // 4: flies, and the first star.
    Level {
        width: 2300.,
        sky: 2,
        surfaces: &[
            ground(0., 280.), ground(340., 180.), ground(580., 340.), ground(980., 200.), ground(1240., 460.), ground(1760., 540.),
            island(120., 166., 70.), island(400., 166., 60.), island(700., 166., 90.), island(820., 135., 60.),
            island(1070., 166., 60.), island(1400., 166., 100.), island(1520., 135., 70.), island(1900., 166., 80.),
        ],
        berries: &[
            berry(155., 151., 20), berry(310., 160., 30), berry(430., 151., 20), berry(640., 193., 10),
            berry(850., 120., 100), berry(1100., 151., 30), berry(1210., 160., 50), berry(1450., 151., 20),
            berry(1555., 120., 100), berry(1940., 151., 30), berry(2150., 193., 50),
        ],
        enemies: &[
            fly(230., 500., 172.), caterpillar(620., 780.), fly(700., 900., 122.), beetle(1010., 1130.),
            beetle(1290., 1460.), fly(1500., 1680., 200.), caterpillar(1800., 1960.), beetle(2010., 2140.),
        ],
        pickups: &[stones(60., 193.), star(735., 151.), stones(1265., 193.), stones(1785., 193.)],
    },
    // 5: narrow footholds.
    Level {
        width: 2400.,
        sky: 1,
        surfaces: &[
            ground(0., 240.), ground(300., 150.), ground(515., 130.), ground(710., 300.), ground(1075., 120.),
            ground(1260., 340.), ground(1665., 160.), ground(1890., 510.),
            island(110., 166., 60.), island(330., 166., 60.), island(540., 166., 60.), island(830., 166., 80.),
            island(1360., 166., 70.), island(1460., 135., 60.), island(1700., 166., 60.), island(2050., 166., 90.),
        ],
        berries: &[
            berry(140., 151., 20), berry(270., 160., 30), berry(360., 151., 20), berry(480., 160., 30),
            berry(570., 151., 75), berry(870., 151., 30), berry(1135., 193., 50), berry(1390., 151., 20),
            berry(1490., 120., 100), berry(1730., 151., 50), berry(2095., 151., 30), berry(2250., 193., 75),
        ],
        enemies: &[
            caterpillar(340., 420.), fly(430., 700., 158.), beetle(750., 900.), caterpillar(910., 990.),
            fly(1180., 1300., 186.), beetle(1330., 1450.), caterpillar(1480., 1570.), fly(1620., 1880., 148.),
            beetle(1940., 2060.), caterpillar(2080., 2220.),
        ],
        pickups: &[stones(190., 193.), stones(735., 193.), star(1105., 193.), stones(1915., 193.)],
    },
    // 6: everything at once.
    Level {
        width: 2700.,
        sky: 2,
        surfaces: &[
            ground(0., 260.), ground(320., 340.), ground(725., 180.), ground(970., 420.), ground(1455., 140.),
            ground(1660., 380.), ground(2105., 595.),
            island(130., 166., 60.), island(430., 166., 90.), island(550., 135., 60.), island(760., 166., 70.),
            island(1080., 166., 80.), island(1180., 135., 70.), island(1500., 166., 60.), island(1780., 166., 90.),
            island(1890., 135., 60.), island(2250., 166., 80.), island(2360., 135., 70.),
        ],
        berries: &[
            berry(160., 151., 20), berry(290., 160., 30), berry(470., 151., 30), berry(580., 120., 100),
            berry(795., 151., 20), berry(935., 160., 50), berry(1120., 151., 30), berry(1215., 120., 100),
            berry(1530., 151., 50), berry(1820., 151., 30), berry(1920., 120., 100), berry(2290., 151., 50),
            berry(2395., 120., 100), berry(2540., 193., 75),
        ],
        enemies: &[
            caterpillar(360., 480.), beetle(500., 620.), fly(640., 780., 160.), caterpillar(770., 880.),
            beetle(1020., 1150.), fly(1060., 1300., 120.), caterpillar(1220., 1360.), beetle(1470., 1560.),
            caterpillar(1710., 1830.), fly(1790., 2000., 190.), beetle(1900., 2010.), caterpillar(2160., 2300.),
            fly(2250., 2480., 100.), beetle(2350., 2500.),
        ],
        pickups: &[stones(70., 193.), stones(995., 193.), star(1545., 193.), stones(1690., 193.), star(2135., 193.)],
    },
];
