//! Six stages, and three secret areas inside them, as plain data. Positions are in pixels of the 320x240 picture.

pub const GROUND: f32 = 210.0;
/// Where leaves float: their top, just above the water drawn by `art::water`.
pub const WATERLINE: f32 = 223.0;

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
    /// Runs in quick dashes.
    Ant,
    /// Darts up and down or sideways.
    Dragonfly,
    /// Hangs in the air, then strikes straight down or straight up.
    Mosquito,
}

#[derive(Clone, Copy)]
pub struct Enemy {
    pub kind: Kind,
    /// The patrol runs from `from` to `to`.
    pub from: f32,
    pub to: f32,
    /// Where its underside is (on the ground, or in the air for a fly).
    /// For a mosquito, `from` is its place, `to` where it waits and `y` where
    /// it strikes.
    pub y: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Item {
    /// A bag of stones to throw.
    Stones,
    /// Lets the hero pass through enemies for a while.
    Star,
    /// Gear kept for later levels: takes three hits.
    Shield,
    /// Gear kept for later levels: stones hit the boss twice as hard.
    Heavy,
    /// Gear kept for later levels: makes the boss slow and weak.
    Nectar,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Theme {
    Field,
    /// Underground, in the ant burrow.
    Cave,
    /// Leaves floating on water.
    River,
    /// A tall climb with clouds to ride.
    Tower,
    /// Where the spider boss lives.
    Lair,
}

/// A leaf or cloud that swings to and fro every `PERIOD` seconds. It can be
/// jumped through from below.
#[derive(Clone, Copy)]
pub struct Mover {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub dx: f32,
    pub dy: f32,
    /// Where in its swing it starts, 0 to 1.
    pub phase: f32,
}

pub const PERIOD: f32 = 4.0;

impl Mover {
    pub fn at(&self, seconds: f32) -> (f32, f32) {
        let s = ((seconds / PERIOD + self.phase) * std::f32::consts::TAU).sin();
        (self.x + self.dx * s, self.y + self.dy * s)
    }
}

#[derive(Clone, Copy)]
pub struct Pickup {
    pub item: Item,
    pub x: f32,
    pub y: f32,
}

/// A way into a secret area. Leaving that area brings the hero back to `back`.
#[derive(Clone, Copy)]
pub struct Portal {
    pub area: R,
    /// Index into `LEVELS`.
    pub to: usize,
    /// Where the hero stands again in this stage.
    pub back: f32,
    /// Whether Down has to be pressed, or touching is enough.
    pub press: bool,
}

const fn hole(x: f32, to: usize, back: f32) -> Portal {
    Portal { area: R { x: x - 6., y: GROUND - 6., w: 12., h: 6. }, to, back, press: true }
}

const fn sky_gate(x: f32, to: usize, back: f32) -> Portal {
    Portal { area: R { x, y: -40., w: 56., h: 40. }, to, back, press: false }
}

const fn dive(x: f32, to: usize, back: f32) -> Portal {
    Portal { area: R { x, y: WATERLINE - 8., w: 48., h: 10. }, to, back, press: true }
}

pub struct Level {
    /// Whether gusts blow across the sky.
    pub windy: bool,
    pub portals: &'static [Portal],
    pub theme: Theme,
    /// Shown when the level begins.
    pub name: &'static str,
    pub width: f32,
    /// Where the hero appears.
    pub start: (f32, f32),
    /// The flag of a climb: its left edge and the height it stands at. Other
    /// levels have the flag near the right end of the ground.
    pub summit: Option<(f32, f32)>,
    pub movers: &'static [Mover],
    /// Which sky, see `art::SKIES`.
    pub sky: usize,
    pub surfaces: &'static [R],
    pub berries: &'static [Berry],
    pub enemies: &'static [Enemy],
    pub pickups: &'static [Pickup],
}

const PLAIN: Level = Level {
    windy: false,
    portals: &[],
    theme: Theme::Field,
    name: "",
    width: 320.,
    start: (24., 150.),
    summit: None,
    movers: &[],
    sky: 0,
    surfaces: &[],
    berries: &[],
    enemies: &[],
    pickups: &[],
};

const fn ant(from: f32, to: f32) -> Enemy {
    Enemy { kind: Kind::Ant, from, to, y: GROUND }
}

/// Darts around between `from` and `to`, up to 60 pixels above `y`.
const fn dragonfly(from: f32, to: f32, y: f32) -> Enemy {
    Enemy { kind: Kind::Dragonfly, from, to, y }
}

/// Waits at the height `rest` and strikes to the height `strike`.
const fn mosquito(x: f32, rest: f32, strike: f32) -> Enemy {
    Enemy { kind: Kind::Mosquito, from: x, to: rest, y: strike }
}

const fn leaf(x: f32, y: f32, dx: f32, phase: f32) -> Mover {
    Mover { x, y, w: 48., dx, dy: 0., phase }
}

const fn cloud(x: f32, y: f32, dx: f32, dy: f32) -> Mover {
    Mover { x, y, w: 56., dx, dy, phase: 0. }
}

const fn gear(item: Item, x: f32, y: f32) -> Pickup {
    Pickup { item, x, y }
}

const fn ground(x: f32, w: f32) -> R {
    R { x, y: GROUND, w, h: 40. }
}

/// A block of earth inside the ant nest.
const fn soil(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}

const fn island(x: f32, y: f32, w: f32) -> R {
    R { x, y, w, h: 10. }
}

const fn berry(x: f32, y: f32, value: u32) -> Berry {
    Berry { x, y, value }
}

const fn ant_at(from: f32, to: f32, y: f32) -> Enemy {
    Enemy { kind: Kind::Ant, from, to, y }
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

/// The stages played in order; the levels after them are secret areas.
pub const STAGES: usize = 6;

pub const LEVELS: [Level; 9] = [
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
        ..PLAIN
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
        ..PLAIN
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
        // A hole down to the ants.
        portals: &[hole(1025., 6, 1230.)],
        ..PLAIN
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
        // A lift cloud that rises to the sky island.
        movers: &[cloud(892., 65., 0., 60.)],
        portals: &[sky_gate(892., 7, 1020.)],
        ..PLAIN
    },
    // 5: everything at once.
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
        // A still leaf in one of the gaps leads out onto the water.
        movers: &[leaf(2048., WATERLINE, 0., 0.)],
        portals: &[dive(2048., 8, 2130.)],
        ..PLAIN
    },
    // 6: the spider.
    Level {
        theme: Theme::Lair,
        name: "SPIDER LAIR",
        width: 640.,
        surfaces: &[ground(0., 640.), island(90., 166., 70.), island(480., 166., 70.)],
        pickups: &[stones(125., 151.), stones(515., 151.), stones(300., 193.)],
        ..PLAIN
    },
    // Secret of stage 3: an ant nest. Three galleries under one another, joined
    // by shafts, with low tunnels between wide chambers. The way leads right
    // along the top, left along the middle and right along the bottom.
    Level {
        theme: Theme::Cave,
        name: "ANT BURROW",
        width: 960.,
        start: (30., -90.),
        surfaces: &[
            // The roof, with the hole the hero came down.
            soil(0., -340., 20., 220.), soil(64., -340., 896., 220.),
            // Low tunnels of the top gallery.
            soil(170., -120., 180., 62.), soil(520., -120., 200., 62.),
            // Its floor, open where the first shaft drops.
            soil(0., -10., 820., 30.), soil(874., -10., 86., 30.),
            // Low tunnels of the middle gallery, and its floor with the second shaft.
            soil(590., 20., 180., 32.), soil(130., 20., 110., 32.),
            soil(0., 100., 56., 30.), soil(120., 100., 840., 30.),
            // Low tunnels of the bottom gallery, and the ground.
            soil(220., 130., 160., 32.), soil(600., 130., 150., 32.),
            ground(0., 960.),
            // Ledges in the chambers.
            island(400., -50., 70.), island(370., 58., 90.), island(815., 168., 60.),
        ],
        berries: &[
            berry(110., -27., 10), berry(435., -65., 30), berry(925., -27., 50), berry(680., 83., 20),
            berry(200., 83., 20), berry(300., 193., 30), berry(680., 193., 30), berry(845., 151., 75),
        ],
        enemies: &[
            ant_at(215., 340., -10.), ant_at(540., 700., -10.), ant_at(600., 750., 100.), ant_at(260., 540., 100.),
            ant(230., 370.), ant(440., 580.), ant(610., 760.),
        ],
        pickups: &[stones(70., -27.), stones(520., 83.), stones(150., 193.), gear(Item::Shield, 415., 42.)],
        ..PLAIN
    },
    // Secret of stage 4: up and up, riding clouds.
    Level {
        theme: Theme::Tower,
        name: "SKY CLIMB",
        windy: true,
        width: 640.,
        summit: Some((350., -374.)),
        surfaces: &[
            ground(0., 640.),
            island(120., 166., 80.), island(240., 122., 70.), island(450., 0., 80.), island(560., -44., 70.),
            island(340., -44., 70.), island(220., -88., 70.), island(20., -176., 70.), island(140., -220., 70.),
            island(350., -374., 100.),
        ],
        movers: &[cloud(350., 80., 0., 40.), cloud(130., -132., 60., 0.), cloud(250., -290., 0., 45.)],
        berries: &[
            berry(160., 151., 20), berry(275., 107., 30), berry(378., 45., 50), berry(490., -15., 30),
            berry(255., -103., 30), berry(55., -191., 75), berry(175., -235., 50), berry(278., -320., 100),
        ],
        enemies: &[
            beetle(300., 480.), fly(90., 320., 140.), dragonfly(60., 240., -40.),
            mosquito(322., 0., 130.), mosquito(428., 70., -50.), mosquito(115., -250., -130.),
            mosquito(318., -250., -370.),
        ],
        pickups: &[stones(60., 193.), stones(480., -15.), gear(Item::Nectar, 595., -59.), stones(175., -235.)],
        ..PLAIN
    },
    // Secret of stage 5: floating leaves over the water, with dragonflies.
    Level {
        theme: Theme::River,
        name: "LEAF RIVER",
        width: 1900.,
        surfaces: &[
            ground(0., 200.), ground(700., 110.), ground(1290., 110.), ground(1760., 140.),
            island(735., 166., 50.),
        ],
        movers: &[
            leaf(225., WATERLINE, 20., 0.), leaf(315., WATERLINE, 25., 0.3), leaf(405., WATERLINE, 20., 0.6), leaf(500., WATERLINE, 30., 0.1),
            leaf(600., WATERLINE, 20., 0.5), leaf(835., WATERLINE, 25., 0.2), leaf(925., WATERLINE, 20., 0.7), leaf(1015., WATERLINE, 25., 0.4),
            leaf(1105., WATERLINE, 30., 0.9), leaf(1200., WATERLINE, 20., 0.5), leaf(1425., WATERLINE, 25., 0.), leaf(1515., WATERLINE, 30., 0.5),
            leaf(1610., WATERLINE, 20., 0.25), leaf(1690., WATERLINE, 20., 0.75),
        ],
        berries: &[
            berry(100., 193., 10), berry(330., 160., 30), berry(510., 160., 30), berry(760., 151., 50),
            berry(1030., 160., 75), berry(1340., 193., 30), berry(1520., 160., 50), berry(1800., 193., 30),
        ],
        enemies: &[
            dragonfly(260., 420., 214.), dragonfly(520., 660., 214.), dragonfly(860., 1000., 214.),
            dragonfly(1120., 1260., 214.), dragonfly(1450., 1660., 214.),
        ],
        pickups: &[stones(150., 193.), stones(720., 193.), gear(Item::Heavy, 1045., 162.), stones(1315., 193.)],
        ..PLAIN
    },
];
