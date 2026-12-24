//! All artwork: sprites as text, one character per pixel, and the scenery.
use crate::{GROUND, H, W, WORLD};

pub type Buffer = [u32];

pub fn px(b: &mut Buffer, x: i32, y: i32, c: u32) {
    if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
        b[y as usize * W + x as usize] = c;
    }
}

pub fn rect(b: &mut Buffer, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let (x0, x1) = (x.max(0), (x + w).min(W as i32));
    if x0 >= x1 {
        return;
    }
    for y in y.max(0)..(y + h).min(H as i32) {
        b[y as usize * W..][x0 as usize..x1 as usize].fill(c);
    }
}

fn color(key: u8) -> Option<u32> {
    Some(match key {
        b'k' => 0x2A1424, // outline
        b'w' => 0xFFFFFF,
        b'r' => 0xE2363F, // red
        b'R' => 0xFF7A6E,
        b'd' => 0xA81C3C,
        b'g' => 0x2F9148, // leaf
        b'G' => 0x86DB5A,
        b'y' => 0xFFE08A, // seeds
        b's' => 0x5A3A8C, // boots
        b'S' => 0x8E68C8,
        b'h' => 0xFFD2A0, // hands
        b't' => 0x7A4A26, // wood
        b'T' => 0xB67A40,
        _ => return None,
    })
}

/// Draws a sprite; `tint` replaces the dark, middle and light red.
fn sprite(b: &mut Buffer, rows: &[&str], x: i32, y: i32, flip: bool, tint: Option<[u32; 3]>) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, key) in row.bytes().enumerate() {
            let c = match (key, tint) {
                (b'd', Some(t)) => Some(t[0]),
                (b'r', Some(t)) => Some(t[1]),
                (b'R', Some(t)) => Some(t[2]),
                _ => color(key),
            };
            if let Some(c) = c {
                let dx = if flip { row.len() - 1 - dx } else { dx };
                px(b, x + dx as i32, y + dy as i32, c);
            }
        }
    }
}

const BODY: [&str; 15] = [
    ".......kk.......",
    "..kkk.kGGk.kkk..",
    "..kGGkgGGgkGGk..",
    "...kgGGggGGgk...",
    "..kRrggrrggrdk..",
    ".kRRrrrrrrrrrdk.",
    ".kRyrrrwwrrwwdk.",
    ".kRrrrwwkrwwkdk.",
    ".kRrrrwwkrwwkdk.",
    ".krryrrwwrrwwdk.",
    ".krrrrrrrrrrrdk.",
    "..krryrrkkkrdk..",
    "..krrrrrrwrydk..",
    "...krryrrrrdk...",
    "....kddrrddk....",
];
const STAND: [&str; 4] = [
    ".....kkddkk.....",
    "....kSSkkSSk....",
    "....kssskssSk...",
    "....kkkkkkkkk...",
];
const STRIDE: [&str; 4] = [
    "....kkkddkkk....",
    "...kSSk..kSSk...",
    "..kssk...kssSk..",
    "...kk.....kkkk..",
];
const PASSING: [&str; 4] = [
    ".....kkddkk.....",
    "......kSSSk.....",
    "......ksssSk....",
    "......kkkkkk....",
];
const JUMP: [&str; 4] = [
    "...kkkkddkkkk...",
    "..kSSk...kSSSk..",
    "..kssk....kkkk..",
    "...kk...........",
];

#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    Stand,
    Walk(usize),
    Jump,
}

/// `x`, `y` are the top left of the 12x17 body used for collisions.
pub fn hero(b: &mut Buffer, x: i32, y: i32, pose: Pose, left: bool) {
    let (legs, bob) = match pose {
        Pose::Stand => (&STAND, 0),
        Pose::Walk(n) if n % 2 == 0 => (&STRIDE, 0),
        Pose::Walk(_) => (&PASSING, -1),
        Pose::Jump => (&JUMP, 0),
    };
    let (x, y) = (x - 2, y - 2);
    sprite(b, legs, x, y + 15, left, None);
    sprite(b, &BODY, x, y + bob, left, None);
    // Hands: raised in a jump, swinging in a walk.
    let (back, front) = match pose {
        Pose::Stand => (11, 11),
        Pose::Walk(n) if n % 4 < 2 => (10, 12),
        Pose::Walk(_) => (12, 10),
        Pose::Jump => (5, 5),
    };
    for (dx, dy) in [(-1, back), (14, front)] {
        sprite(b, &[".kk", "khh", "khh", ".kk"].map(|r| if dx < 0 { r } else { flip3(r) }), if left { x + 13 - dx } else { x + dx }, y + dy, left, None);
    }
}

fn flip3(row: &str) -> &'static str {
    if row == ".kk" { "kk." } else { "hhk" }
}

const HEART: [&str; 12] = [
    ".....k.....",
    "..kkkGkkk..",
    ".kGGgGgGGk.",
    ".kkgGgGgkk.",
    "kRRrggrrrdk",
    "kRyrrryrrdk",
    "kRrrrrrrrdk",
    "krrryrrrydk",
    ".krrrrrrdk.",
    "..krryrdk..",
    "...krddk...",
    "....kkk....",
];
const CLUSTER: [&str; 12] = [
    ".....kk....",
    "..kkkGkkk..",
    ".kGGgGgGGk.",
    "..kkgggkk..",
    ".kRrkRrkRk.",
    "kRrdRrdRrdk",
    "krdRrdRrddk",
    "kRrdRrdRrdk",
    ".kdRrdRrdk.",
    "..kRrdRdk..",
    "...kddkk...",
    "....kk.....",
];
const CHERRY: [&str; 12] = [
    ".......kkk.",
    "......kGGGk",
    ".....tkkgk.",
    "....tt.tk..",
    "...tt...t..",
    ".kkkk...tk.",
    "kRRrdk.kkkk",
    "kRwrdkkRRrd",
    "krrrdkkRwrd",
    "kdrddkkrrrd",
    ".kkkk.kdrdd",
    ".......kkkk",
];

/// A berry centred on `x`, `y`. The look follows from its value.
pub fn berry(b: &mut Buffer, x: i32, y: i32, value: u32) {
    let (rows, tint) = match value {
        10 => (&HEART, None),
        20 => (&CLUSTER, Some([0xC8501C, 0xF08A2C, 0xFFC860])),
        30 => (&CHERRY, None),
        50 => (&CLUSTER, Some([0x33205E, 0x5A3A98, 0x9C7AE0])),
        75 => (&CLUSTER, Some([0xA0205C, 0xE0447E, 0xFF94B4])),
        _ => (&HEART, Some([0xC07810, 0xF8B820, 0xFFF09C])),
    };
    sprite(b, rows, x - 5, y - 6, false, tint);
}

/// Repeating noise used to scatter details, always the same for the same input.
fn noise(n: i32) -> u32 {
    let n = (n as u32).wrapping_mul(0x9E37_79B1);
    (n ^ (n >> 15)).wrapping_mul(0x85EB_CA77) >> 16
}

/// Height of a ridge made of round tops, `period` wide.
fn ridge(x: i32, period: i32, rise: i32) -> i32 {
    let top = |x: i32| {
        let d = x.rem_euclid(period) * 2 - period;
        rise - rise * d * d / (period * period)
    };
    top(x).max(top(x + period / 2) * 2 / 3)
}

/// Textures that are too slow to work out for every frame on a Pi 1.
pub struct Scenery {
    far: Vec<u8>,
    near: Vec<u8>,
    /// One period of the near hills, from row `HILLS` down.
    hills: Vec<u32>,
    /// The ground of the whole level, `WORLD` pixels per row.
    soil: Vec<u32>,
}

const HILLS: usize = 160;

const FAR_PERIOD: i32 = 176;
const NEAR_PERIOD: i32 = 128;

impl Scenery {
    /// `grounds` holds the left side and width of each piece of ground.
    pub fn new(grounds: impl Iterator<Item = (i32, i32)>) -> Self {
        let near: Vec<u8> = (0..NEAR_PERIOD).map(|x| (212 - ridge(x, NEAR_PERIOD, 52)) as u8).collect();
        let hills = (HILLS as i32..H as i32)
            .flat_map(|y| (0..NEAR_PERIOD).map(move |x| (x, y)))
            .map(|(x, y)| {
                let depth = y - near[x as usize] as i32;
                let stripe = depth >= 0 && noise(x / 5 * 31 + depth / 7) % 6 == 0;
                if depth < 2 { 0xA4E078 } else if stripe { 0x5CB868 } else { 0x68C46C }
            })
            .collect();
        let mut soil = vec![0; WORLD as usize * (H - GROUND as usize)];
        for (left, w) in grounds {
            for x in left..left + w {
                for (d, row) in soil.chunks_mut(WORLD as usize).enumerate() {
                    row[x as usize] = soil_color(x, d as i32, (x - left).min(left + w - 1 - x));
                }
            }
        }
        Self {
            far: (0..FAR_PERIOD).map(|x| (188 - ridge(x, FAR_PERIOD, 78)) as u8).collect(),
            near,
            hills,
            soil,
        }
    }

    /// Draws a piece of ground; `left` is its world position.
    pub fn ground(&self, b: &mut Buffer, left: i32, w: i32, cam: i32) {
        let (from, to) = (left.max(cam) as usize, (left + w).min(cam + W as i32));
        if to <= from as i32 {
            return;
        }
        let (to, at) = (to as usize, from - cam as usize);
        for (row, soil) in b.chunks_mut(W).skip(GROUND as usize).zip(self.soil.chunks(WORLD as usize)) {
            row[at..at + to - from].copy_from_slice(&soil[from..to]);
        }
    }

    pub fn draw(&self, b: &mut Buffer, cam: i32) {
        const SKY: [u32; 8] = [0x4AA8F0, 0x5CB4F4, 0x70C0F6, 0x86CCF8, 0x9CD8FA, 0xB4E4FA, 0xCCEEF8, 0xE0F4F0];
        for (y, row) in b.chunks_mut(W).enumerate() {
            row.fill(SKY[(y / 22).min(7)]);
            // A dithered line softens the step to the next shade.
            if y % 22 == 21 && y / 22 < 7 {
                row.iter_mut().step_by(2).for_each(|p| *p = SKY[y / 22 + 1]);
            }
        }
        for n in 0..5 {
            let x = (n * 97 - cam / 8).rem_euclid(485) - 60;
            cloud(b, x, 26 + (noise(n) % 46) as i32);
        }
        for x in 0..W {
            let far = (x as i32 + cam / 4).rem_euclid(FAR_PERIOD);
            let near = (x as i32 + cam / 2).rem_euclid(NEAR_PERIOD);
            let (top, low) = (self.far[far as usize] as usize, self.near[near as usize] as usize);
            for y in top..low {
                b[y * W + x] = if y < top + 2 { 0xA8DCD0 } else { 0x7CC4BC };
            }
            for y in low..H {
                b[y * W + x] = self.hills[(y - HILLS) * NEAR_PERIOD as usize + near as usize];
            }
        }
        for n in 0..4 {
            let x = (n * NEAR_PERIOD + 20 - cam / 2).rem_euclid(4 * NEAR_PERIOD) - 40;
            tree(b, x, 192);
        }
    }
}

fn disc(b: &mut Buffer, x: i32, y: i32, r: i32, c: u32) {
    for dy in -r..=r {
        let mut half = r;
        while half * half + dy * dy > r * r + r / 2 {
            half -= 1;
        }
        rect(b, x - half, y + dy, half * 2 + 1, 1, c);
    }
}

fn cloud(b: &mut Buffer, x: i32, y: i32) {
    for (dy, c) in [(2, 0xC4E2F6), (0, 0xFFFFFF)] {
        for (dx, up, r) in [(8, 0, 6), (18, 5, 9), (30, 3, 8), (40, 0, 5)] {
            disc(b, x + dx, y - up + dy, r, c);
        }
        rect(b, x + 8, y + dy, 33, 6, c);
    }
    rect(b, x + 5, y + 6, 38, 3, 0xC4E2F6);
}

fn tree(b: &mut Buffer, x: i32, y: i32) {
    rect(b, x + 11, y - 4, 5, 19, 0x6E5030);
    rect(b, x + 12, y - 4, 1, 19, 0x9A7448);
    disc(b, x + 13, y + 16, 4, 0x4CA45C);
    rect(b, x + 8, y + 18, 11, 3, 0x68C46C);
    for (dx, dy, r, c) in [(13, -14, 14, 0x2C7E50), (13, -16, 12, 0x3E9A58), (9, -20, 6, 0x62B864)] {
        disc(b, x + dx, y + dy, r, c);
    }
}

/// Soil `d` pixels below the surface and `edge` pixels from the nearest side:
/// a turf edge over earth with stones.
fn soil_color(x: i32, d: i32, edge: i32) -> u32 {
    let turf = 5 + (noise(x / 2) % 4) as i32;
    let row = (d - 10).div_euclid(9);
    let cell = x + row * 8;
    let (u, v) = (cell.rem_euclid(16), (d - 10).rem_euclid(9));
    let stone = d > 11 && noise(cell / 16 * 57 + row) % 3 == 0;
    if edge == 0 {
        0x4A2A20
    } else if d == 0 {
        0xC4F07C
    } else if d < turf {
        if d < 3 { 0x74D24C } else { 0x48AC44 }
    } else if d == turf {
        0x2C7038
    } else if edge < 3 {
        0x74442C
    } else if stone && (3..12).contains(&u) && (2..7).contains(&v) {
        if v == 2 || u == 3 { 0xD0A070 } else if v == 6 { 0x704028 } else { 0xB07C50 }
    } else if noise(x * 7 + d * 131) % 23 == 0 {
        0x7C4830
    } else {
        0x96603C
    }
}

/// A floating island: turf on a plank, with roots of soil below.
pub fn island(b: &mut Buffer, left: i32, y: i32, w: i32, cam: i32) {
    for x in 0..w {
        let edge = x.min(w - 1 - x);
        let depth = 8 + (edge / 3).min(5) + (noise(left + x / 3) % 3) as i32;
        let turf = 3 + (noise(left + x / 2) % 3) as i32;
        for d in 0..depth {
            let c = match d {
                _ if edge == 0 && d == 0 => continue,
                _ if edge == 0 || d == depth - 1 => 0x4A2A20,
                0 => 0xC4F07C,
                d if d < turf => 0x5CC048,
                d if d == turf => 0x2C7038,
                d if d > depth - 4 => 0x74442C,
                _ => 0x96603C,
            };
            px(b, left + x - cam, y + d, c);
        }
    }
}

/// Water at the bottom of the gaps.
pub fn water(b: &mut Buffer, cam: i32, frame: usize) {
    for x in 0..W as i32 {
        let wave = [0, 0, 1, 1, 2, 2, 1, 1][((x + cam + frame as i32 / 4) / 2).rem_euclid(8) as usize];
        px(b, x, 226 + wave, 0xE8FCFF);
        for y in 227 + wave..H as i32 {
            px(b, x, y, if y < 231 { 0x48B4E8 } else { 0x2C84D0 });
        }
    }
}

const FLOWER: [&str; 8] = [".www.", "wwyww", ".www.", "..g..", "..g.g", "g.gg.", ".gg..", "..g.."];
const MUSHROOM: [&str; 8] = ["..kkkk..", ".kRwrrk.", "kRrrrwrk", "krwrrrdk", ".kkkkkk.", "..khhk..", "..khhk..", "..kkkk.."];

/// Plants on the ground at world position `x`, standing on `y`.
pub fn plant(b: &mut Buffer, x: i32, y: i32, kind: usize) {
    match kind {
        0 => sprite(b, &FLOWER, x, y - 8, false, None),
        1 => sprite(b, &MUSHROOM, x, y - 8, false, None),
        _ => {
            for (dx, r, c) in [(6, 7, 0x24704A), (16, 9, 0x24704A), (26, 6, 0x24704A), (6, 5, 0x3EA054), (16, 7, 0x3EA054), (26, 4, 0x3EA054), (14, 3, 0x78CC64)] {
                let top = y - r - if r == 3 { 6 } else { 0 };
                disc(b, x + dx, top + 2, r, c);
            }
            rect(b, x, y, 33, 1, 0x24704A);
        }
    }
}

pub fn flag(b: &mut Buffer, x: i32, y: i32, frame: usize) {
    rect(b, x - 5, y - 5, 14, 5, 0x5A4A5E);
    rect(b, x - 4, y - 5, 12, 1, 0xB0A0B4);
    rect(b, x, y - 78, 4, 73, 0x5A4A5E);
    rect(b, x + 1, y - 78, 1, 73, 0xF4F0E0);
    rect(b, x + 2, y - 78, 1, 73, 0xB8B0A8);
    disc(b, x + 1, y - 80, 3, 0xF8B820);
    px(b, x, y - 82, 0xFFF09C);
    for dx in 0..26 {
        let wave = [0, 0, 1, 1, 1, 0, 0, -1, -1, -1][(dx as usize / 2 + frame / 5) % 10];
        let top = y - 73 + wave;
        rect(b, x + 4 + dx, top, 1, 16, 0xA81C3C);
        rect(b, x + 4 + dx, top + 1, 1, 14, if wave > 0 { 0xC82C3C } else { 0xE8444A });
    }
    berry(b, x + 17, y - 65, 100);
}

/// 5x7 letters: one byte per column, the lowest bit is the top row.
fn glyph(c: u8) -> [u8; 5] {
    match c {
        b'0' | b'O' => [0x3E, 0x41, 0x41, 0x41, 0x3E],
        b'1' => [0x00, 0x42, 0x7F, 0x40, 0x00],
        b'2' => [0x62, 0x51, 0x49, 0x49, 0x46],
        b'3' => [0x22, 0x41, 0x49, 0x49, 0x36],
        b'4' => [0x18, 0x14, 0x12, 0x7F, 0x10],
        b'5' => [0x27, 0x45, 0x45, 0x45, 0x39],
        b'6' => [0x3E, 0x49, 0x49, 0x49, 0x32],
        b'7' => [0x01, 0x71, 0x09, 0x05, 0x03],
        b'8' => [0x36, 0x49, 0x49, 0x49, 0x36],
        b'9' => [0x26, 0x49, 0x49, 0x49, 0x3E],
        b'A' => [0x7E, 0x11, 0x11, 0x11, 0x7E],
        b'B' => [0x7F, 0x49, 0x49, 0x49, 0x36],
        b'D' => [0x7F, 0x41, 0x41, 0x41, 0x3E],
        b'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'G' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'I' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        b'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        b'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'W' => [0x3F, 0x40, 0x38, 0x40, 0x3F],
        b'Y' => [0x07, 0x08, 0x70, 0x08, 0x07],
        b'/' => [0x20, 0x10, 0x08, 0x04, 0x02],
        b'!' => [0x00, 0x00, 0x5F, 0x00, 0x00],
        b':' => [0x00, 0x00, 0x36, 0x36, 0x00],
        _ => [0; 5],
    }
}

/// Width of a text in pixels.
fn text_width(s: &str, scale: i32) -> i32 {
    (s.len() as i32 * 6 - 1) * scale
}

/// Draws capitals, digits and a few signs, 7 * `scale` pixels high.
pub fn text(b: &mut Buffer, x: i32, y: i32, scale: i32, c: u32, s: &str) {
    debug_assert!(s.bytes().all(|c| c == b' ' || glyph(c) != [0; 5]), "no letter for some of {s:?}");
    for (n, columns) in s.bytes().map(glyph).enumerate() {
        for (dx, column) in columns.into_iter().enumerate() {
            for dy in (0..7).filter(|dy| column & (1 << dy) != 0) {
                rect(b, x + (n as i32 * 6 + dx as i32) * scale, y + dy * scale, scale, scale, c);
            }
        }
    }
}

/// Draws a text that ends at `right`.
pub fn text_right(b: &mut Buffer, right: i32, y: i32, scale: i32, c: u32, s: &str) {
    text(b, right - text_width(s, scale), y, scale, c, s);
}

/// Draws a text in the middle of the screen with a shadow below it.
pub fn centered(b: &mut Buffer, y: i32, scale: i32, c: u32, s: &str) {
    let x = (W as i32 - text_width(s, scale)) / 2;
    text(b, x, y + scale, scale, 0x0C1220, s);
    text(b, x, y, scale, c, s);
}

pub fn panel(b: &mut Buffer, x: i32, y: i32, w: i32, h: i32) {
    rect(b, x + 1, y, w - 2, h, 0xF8E8B0);
    rect(b, x, y + 1, w, h - 2, 0xF8E8B0);
    rect(b, x + 1, y + 1, w - 2, h - 2, 0x22304C);
}
