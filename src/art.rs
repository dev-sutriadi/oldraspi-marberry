//! All artwork: sprites as text, one character per pixel, and the scenery.
use crate::boss::Mode;
use crate::levels::{Level, Theme, GROUND};
use crate::{H, W};

const FLOOR: usize = GROUND as usize;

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
pub fn hero(b: &mut Buffer, x: i32, y: i32, pose: Pose, left: bool, golden: bool) {
    let tint = golden.then_some([0xC07810, 0xF8B820, 0xFFF09C]);
    let (legs, bob) = match pose {
        Pose::Stand => (&STAND, 0),
        Pose::Walk(n) if n % 2 == 0 => (&STRIDE, 0),
        Pose::Walk(_) => (&PASSING, -1),
        Pose::Jump => (&JUMP, 0),
    };
    let (x, y) = (x - 2, y - 2);
    sprite(b, legs, x, y + 15, left, None);
    sprite(b, &BODY, x, y + bob, left, tint);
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

/// Sky from top to horizon: day, sunset and dusk.
pub const SKIES: [[u32; 8]; 3] = [
    [0x4AA8F0, 0x5CB4F4, 0x70C0F6, 0x86CCF8, 0x9CD8FA, 0xB4E4FA, 0xCCEEF8, 0xE0F4F0],
    [0x6A4A98, 0x8C54A0, 0xB45C9C, 0xD86C90, 0xF08478, 0xF8A468, 0xFCC470, 0xFCE090],
    [0x101840, 0x18245C, 0x223478, 0x2E4894, 0x3C60AC, 0x507CC0, 0x6C98D0, 0x8CB4DC],
];

/// Textures that are too slow to work out for every frame on a Pi 1.
pub struct Scenery {
    far: Vec<u8>,
    near: Vec<u8>,
    /// One period of the near hills, from row `HILLS` down.
    hills: Vec<u32>,
    /// The ground of the whole level, `width` pixels per row.
    soil: Vec<u32>,
    width: usize,
    sky: usize,
    theme: Theme,
    /// Position and kind of the plants on the ground.
    pub plants: Vec<(i32, usize)>,
}

const HILLS: usize = 160;

const FAR_PERIOD: i32 = 176;
const NEAR_PERIOD: i32 = 128;

impl Scenery {
    pub fn of(level: &Level) -> Self {
        let width = level.width as usize;
        let grounds = level.surfaces.iter().filter(|s| s.y == GROUND).map(|s| (s.x as i32, s.w as i32));
        let mut plants = Vec::new();
        let near: Vec<u8> = (0..NEAR_PERIOD).map(|x| (212 - ridge(x, NEAR_PERIOD, 52)) as u8).collect();
        let hills = (HILLS as i32..H as i32)
            .flat_map(|y| (0..NEAR_PERIOD).map(move |x| (x, y)))
            .map(|(x, y)| {
                let depth = y - near[x as usize] as i32;
                let stripe = depth >= 0 && noise(x / 5 * 31 + depth / 7) % 6 == 0;
                if depth < 2 { 0xA4E078 } else if stripe { 0x5CB868 } else { 0x68C46C }
            })
            .collect();
        let mut soil = vec![0; width * (H - FLOOR)];
        for (left, w) in grounds {
            let planted = matches!(level.theme, Theme::Field | Theme::Tower);
            for x in (left + 4..left + w - 36).step_by(62).filter(|_| planted) {
                plants.push((x + (noise(x) % 22) as i32, (noise(x + 7) % 3) as usize));
            }
            for x in left..left + w {
                for (d, row) in soil.chunks_mut(width).enumerate() {
                    let c = soil_color(x, d as i32, (x - left).min(left + w - 1 - x));
                    row[x as usize] = match level.theme {
                        Theme::Cave | Theme::Lair => bare(c),
                        _ => c,
                    };
                }
            }
        }
        Self {
            far: (0..FAR_PERIOD).map(|x| (188 - ridge(x, FAR_PERIOD, 78)) as u8).collect(),
            near,
            hills,
            soil,
            width,
            sky: level.sky,
            theme: level.theme,
            plants,
        }
    }

    /// Draws a piece of ground; `left` is its world position.
    pub fn ground(&self, b: &mut Buffer, left: i32, w: i32, cam: i32, top: i32) {
        let (from, to) = (left.max(cam) as usize, (left + w).min(cam + W as i32));
        if to <= from as i32 {
            return;
        }
        let (to, at) = (to as usize, from - cam as usize);
        for (row, soil) in b.chunks_mut(W).skip(FLOOR + (-top) as usize).zip(self.soil.chunks(self.width)) {
            row[at..at + to - from].copy_from_slice(&soil[from..to]);
        }
    }

    pub fn draw(&self, b: &mut Buffer, cam: i32, top: i32) {
        if matches!(self.theme, Theme::Cave | Theme::Lair) {
            burrow(b, cam, self.theme == Theme::Lair);
            return;
        }
        let sky = &SKIES[self.sky];
        for (y, row) in b.chunks_mut(W).enumerate() {
            row.fill(sky[(y / 22).min(7)]);
            // A dithered line softens the step to the next shade.
            if y % 22 == 21 && y / 22 < 7 {
                row.iter_mut().step_by(2).for_each(|p| *p = sky[y / 22 + 1]);
            }
        }
        for n in 0..5 {
            let x = (n * 97 - cam / 8).rem_euclid(485) - 60;
            cloud(b, x, (26 + (noise(n) % 46) as i32 - top / 2).rem_euclid(H as i32));
        }
        // The hills sink out of sight while climbing.
        let sink = (-top / 2) as usize;
        for x in 0..W {
            let far = (x as i32 + cam / 4).rem_euclid(FAR_PERIOD);
            let near = (x as i32 + cam / 2).rem_euclid(NEAR_PERIOD);
            let (top, low) = (self.far[far as usize] as usize, self.near[near as usize] as usize);
            for y in (top + sink).min(H)..(low + sink).min(H) {
                b[y * W + x] = if y < top + sink + 2 { 0xA8DCD0 } else { 0x7CC4BC };
            }
            for y in (low + sink).min(H)..H {
                b[y * W + x] = self.hills[(y - sink - HILLS) * NEAR_PERIOD as usize + near as usize];
            }
        }
        for n in 0..4 {
            let x = (n * NEAR_PERIOD + 20 - cam / 2).rem_euclid(4 * NEAR_PERIOD) - 40;
            tree(b, x, 192 + sink as i32);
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
        b'C' => [0x3E, 0x41, 0x41, 0x41, 0x22],
        b'D' => [0x7F, 0x41, 0x41, 0x41, 0x3E],
        b'E' => [0x7F, 0x49, 0x49, 0x49, 0x41],
        b'F' => [0x7F, 0x09, 0x09, 0x09, 0x01],
        b'G' => [0x3E, 0x41, 0x49, 0x49, 0x7A],
        b'H' => [0x7F, 0x08, 0x08, 0x08, 0x7F],
        b'I' => [0x00, 0x41, 0x7F, 0x41, 0x00],
        b'K' => [0x7F, 0x08, 0x14, 0x22, 0x41],
        b'M' => [0x7F, 0x02, 0x0C, 0x02, 0x7F],
        b'X' => [0x63, 0x14, 0x08, 0x14, 0x63],
        b'L' => [0x7F, 0x40, 0x40, 0x40, 0x40],
        b'N' => [0x7F, 0x04, 0x08, 0x10, 0x7F],
        b'P' => [0x7F, 0x09, 0x09, 0x09, 0x06],
        b'R' => [0x7F, 0x09, 0x19, 0x29, 0x46],
        b'S' => [0x46, 0x49, 0x49, 0x49, 0x31],
        b'T' => [0x01, 0x01, 0x7F, 0x01, 0x01],
        b'U' => [0x3F, 0x40, 0x40, 0x40, 0x3F],
        b'V' => [0x1F, 0x20, 0x40, 0x20, 0x1F],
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

const HEAD: [&str; 13] = [
    ".kk......kk.",
    ".kyk....kyk.",
    "...k....k...",
    "...kkkkkk...",
    "..kGGGGGGk..",
    ".kGwwGGwwGk.",
    ".kGwkGGwkGk.",
    "kGGwkGGwkGGk",
    "kGGGGGGGGGGk",
    "kGRGGGGGGRGk",
    ".kGGkkkkGGk.",
    "..kGGGGGGk..",
    "...kkkkkk...",
];

/// `x`, `y` is the top left of the body, `w` its length right now.
pub fn caterpillar(b: &mut Buffer, x: i32, y: i32, w: i32, left: bool) {
    // The back arches when the ends come together.
    let arch = (30 - w).max(0) / 2;
    let flip = |dx: i32, size: i32| if left { x + dx } else { x + w - dx - size };
    for n in (1..4).rev() {
        let dx = 4 + n * (w - 9) / 4;
        let lift = if n == 2 { arch } else { arch / 2 };
        let cx = flip(dx - 1, 1) + 1;
        disc(b, cx, y + 6 - lift, 5, 0x1E5A34);
        disc(b, cx, y + 6 - lift, 4, if n % 2 == 0 { 0x8CD848 } else { 0x58B034 });
        rect(b, cx - 1, y + 3 - lift, 2, 2, 0xFFE08A);
        rect(b, cx - 3, y + 11 - lift, 3, 1, 0x2A1424);
        rect(b, cx + 1, y + 11 - lift, 3, 1, 0x2A1424);
    }
    sprite(b, &HEAD, flip(0, 12), y - 1, !left, None);
}

const BEETLE: [&str; 13] = [
    "..................",
    "......kkkkkk......",
    "....kkRRrrkrkk....",
    "...kRRRrrrkrrrk...",
    "..kRwRrrrrkrrrrk..",
    "kkkRRrkkrrkrkkrk..",
    "kwwkrrkkrrkrkkrdk.",
    "kwkkrrrrrrkrrrrdk.",
    "kkkkrrrrrrkrrrrdk.",
    ".kkkrrkkrrkrkkddk.",
    "...kkkkkkkkkkkkk..",
    "..................",
    "..................",
];

pub fn beetle(b: &mut Buffer, x: i32, y: i32, left: bool, flying: bool, frame: usize) {
    if flying {
        let lift = if frame % 2 == 0 { 0 } else { 4 };
        for dx in [1, 10] {
            rect(b, x + dx, y - 4 + lift, 8, 4, 0xD8F0FF);
            rect(b, x + dx + 1, y - 5 + lift, 6, 1, 0x5880B0);
        }
    }
    sprite(b, &BEETLE, x, y, !left, Some([0x3C1860, 0x7830B0, 0xB878E8]));
    let step = if flying { 1 } else { (frame / 3 % 2) as i32 * 2 };
    for dx in [4, 9, 14] {
        rect(b, x + dx - step, y + 11, 2, 3, 0x2A1424);
    }
}

const FLY: [&str; 11] = [
    "................",
    "................",
    "..kkkk..........",
    ".krrrrkkkkkk....",
    "krrwrkssssssk...",
    "krrrrkssSsssskk.",
    "krrrkkssssSssssk",
    ".kkkkssssssSsssk",
    "....kkssssssssk.",
    "......kkkkkkkk..",
    ".....k..k..k....",
];

pub fn fly(b: &mut Buffer, x: i32, y: i32, left: bool, frame: usize) {
    sprite(b, &FLY, x, y - 1, !left, Some([0xA81C3C, 0xE2363F, 0xFF7A6E]));
    let up = if frame % 2 == 0 { -5 } else { -1 };
    let wing = if left { x + 7 } else { x + 2 };
    rect(b, wing + 1, y + up, 5, 1, 0x5880B0);
    rect(b, wing, y + up + 1, 8, 3, 0xE8F8FF);
}

pub fn stone(b: &mut Buffer, x: i32, y: i32) {
    disc(b, x, y, 3, 0x3A3444);
    disc(b, x, y, 2, 0x9C98A8);
    px(b, x - 1, y - 1, 0xE8E4F0);
}

const BAG: [&str; 11] = [
    "....kkkk....",
    "....kTTk....",
    "....kkkk....",
    "...ktTTtk...",
    "..ktTTTTtk..",
    ".ktTTTTTTtk.",
    ".ktTwwwTTtk.",
    ".ktTwwwwTtk.",
    ".kttTTTTttk.",
    "..kttttttk..",
    "...kkkkkk...",
];

pub fn stone_bag(b: &mut Buffer, x: i32, y: i32) {
    sprite(b, &BAG, x - 6, y - 6, false, None);
}

const STAR: [&str; 12] = [
    ".....kk.....",
    "....kyyk....",
    "....kyyk....",
    "kkkkkyykkkkk",
    "kyyyyyyyyyyk",
    ".kyykyykyyk.",
    "..kykyykyk..",
    "..kyyyyyyk..",
    ".kyyyyyyyyk.",
    ".kyyykkyyyk.",
    "kyykk..kkyyk",
    "kkk......kkk",
];

pub fn star(b: &mut Buffer, x: i32, y: i32, frame: usize) {
    sprite(b, &STAR, x - 6, y - 6, false, None);
    let (dx, dy) = [(-9, -5), (8, -7), (9, 4), (-8, 6)][frame / 5 % 4];
    rect(b, x + dx - 1, y + dy, 3, 1, 0xFFFFFF);
    rect(b, x + dx, y + dy - 1, 1, 3, 0xFFFFFF);
}

const LIFE: [&str; 8] = [
    ".kk..kk..",
    "kRrkkrrk.",
    "kRrrrrrk.",
    "krrrrrrk.",
    ".krrrrk..",
    "..krrk...",
    "...kk....",
    ".........",
];

pub fn heart(b: &mut Buffer, x: i32, y: i32, full: bool) {
    let empty = Some([0x3A4666, 0x4A5678, 0x5A6688]);
    sprite(b, &LIFE, x, y, false, if full { None } else { empty });
}

/// Turf turned into bare earth, for underground.
fn bare(c: u32) -> u32 {
    match c {
        0xC4F07C => 0xC89868,
        0x74D24C => 0xA87848,
        0x48AC44 => 0x8C5C38,
        0x2C7038 => 0x5C3420,
        c => c,
    }
}

/// The inside of a burrow: earth with roots and pebbles; the lair has cobwebs.
fn burrow(b: &mut Buffer, cam: i32, lair: bool) {
    let shades: [u32; 4] = if lair { [0x241830, 0x2C1E3A, 0x342444, 0x3C2A4E] } else { [0x2C1C18, 0x36231C, 0x402A20, 0x4A3226] };
    for (y, row) in b.chunks_mut(W).enumerate() {
        row.fill(shades[(y / 60).min(3)]);
    }
    for n in 0..30 {
        let x = (noise(n) as i32 % 640 - cam / 3).rem_euclid(640) - 40;
        let y = 40 + (noise(n + 99) % 150) as i32;
        disc(b, x, y, 2 + (noise(n + 7) % 4) as i32, shades[3] + 0x100C0C);
    }
    for x in 0..W as i32 {
        let wx = x + cam / 2;
        let depth = 14 + ridge(wx, 46, 16) + (noise(wx / 3) % 4) as i32;
        rect(b, x, 0, 1, depth, 0x180E10);
        px(b, x, depth, 0x6A4630);
    }
    for n in 0..9 {
        let x = (n * 77 - cam / 2).rem_euclid(693) - 30;
        let long = 20 + (noise(n + 3) % 45) as i32;
        for y in 0..long {
            let sway = [0, 0, 1, 1, 0, 0, -1, -1][(y / 4) as usize % 8];
            rect(b, x + sway, 20 + y, 2, 1, 0x70503A);
        }
    }
    if lair {
        for (cx, cy) in [(30 - cam / 4, 40), (250 - cam / 4, 30), (420 - cam / 4, 70)] {
            for (dx, dy) in [(40, 0), (34, 22), (20, 36), (0, 42), (-20, 36), (-34, 22), (-40, 0)] {
                line(b, cx, cy, cx + dx, cy + dy, 0x8C84A0);
            }
            for r in [13, 26, 38] {
                let ring = [(r, 0), (r * 6 / 7, r * 4 / 7), (r / 2, r * 6 / 7), (0, r), (-r / 2, r * 6 / 7), (-r * 6 / 7, r * 4 / 7), (-r, 0)];
                for pair in ring.windows(2) {
                    line(b, cx + pair[0].0, cy + pair[0].1, cx + pair[1].0, cy + pair[1].1, 0x8C84A0);
                }
            }
        }
    }
}

fn line(b: &mut Buffer, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=n {
        px(b, x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n, c);
    }
}

/// A flat stone in the river.
pub fn rock(b: &mut Buffer, x: i32, y: i32, w: i32) {
    rect(b, x + 2, y, w - 4, 10, 0x4A5060);
    rect(b, x, y + 2, w, 6, 0x4A5060);
    rect(b, x + 2, y + 1, w - 4, 7, 0x8C94A4);
    rect(b, x + 3, y + 1, w - 10, 2, 0xB8C0CC);
}

pub fn leaf(b: &mut Buffer, x: i32, y: i32, w: i32) {
    for d in 0..7 {
        let cut = [3, 1, 0, 0, 2, 5, 10][d as usize];
        let c = [0x9CE05C, 0x74C844, 0x58B038, 0x58B038, 0x3E9030, 0x2C7028, 0x1E5420][d as usize];
        rect(b, x + cut, y + d, w - 2 * cut, 1, c);
    }
    rect(b, x + 4, y + 2, w - 8, 1, 0xC8F088);
    for n in 1..4 {
        line(b, x + n * w / 4, y + 2, x + n * w / 4 + 5, y + 4, 0xC8F088);
    }
    rect(b, x + w, y + 2, 4, 1, 0x3E9030);
}

/// A cloud to stand on; its flat top is the surface.
pub fn cloud_ride(b: &mut Buffer, x: i32, y: i32, w: i32) {
    for (dy, c) in [(2, 0x9CC4E8), (0, 0xFFFFFF)] {
        for n in 0..4 {
            disc(b, x + 7 + n * (w - 14) / 3, y + 6 + dy, 6, c);
        }
        rect(b, x + 2, y + dy, w - 4, 7, c);
    }
}

const ANT: [&str; 11] = [
    ".k...k................",
    "..k...k...............",
    "...k..k...............",
    "..kkkkk.......kkkkk...",
    ".kRrrrrk.kkk.kRRrrrk..",
    "kRwwkrrrkRRrkRRrrrrrk.",
    "kRwkkrrkkrrrkRrrrrrrrk",
    "krrrrrrk.krkkrrrrrrrdk",
    ".kkrrkk..kkk.krrrrrdk.",
    "...kk.........kkkkkk..",
    "......................",
];

pub fn ant(b: &mut Buffer, x: i32, y: i32, left: bool, frame: usize) {
    sprite(b, &ANT, x, y - 1, !left, Some([0x982010, 0xE04820, 0xFF9048]));
    let step = (frame % 2) as i32 * 4 - 2;
    for (n, dx) in [7, 11, 14].into_iter().enumerate() {
        let lean = if n % 2 == 0 { step } else { -step };
        for thick in 0..2 {
            line(b, x + dx + thick, y + 7, x + dx + thick + lean, y + 10, 0x2A1424);
        }
    }
}

pub fn dragonfly(b: &mut Buffer, x: i32, y: i32, left: bool, frame: usize) {
    let flip = |dx: i32, w: i32| if left { x + dx } else { x + 26 - dx - w };
    let up = if frame % 2 == 0 { -9 } else { -4 };
    for dx in [6, 14] {
        rect(b, flip(dx, 9), y + up, 9, 1, 0x2A4A78);
        rect(b, flip(dx, 9), y + up + 1, 9, 3, 0xE8F8FF);
        rect(b, flip(dx + 2, 6), y + up + 4, 6, 1, 0x90C8E8);
    }
    rect(b, flip(8, 18), y + 3, 18, 5, 0x0C3848);
    rect(b, flip(9, 16), y + 4, 16, 3, 0x20B8C8);
    for dx in [12, 16, 20, 24] {
        rect(b, flip(dx, 1), y + 4, 1, 3, 0xB0FFF0);
    }
    disc(b, flip(6, 1), y + 5, 5, 0x0C3848);
    disc(b, flip(6, 1), y + 5, 4, 0x38D0D8);
    disc(b, flip(2, 1), y + 4, 3, 0xE2363F);
    px(b, flip(1, 1), y + 3, 0xFFFFFF);
}

/// `x`, `y` is the top left of the 68x40 body; `left` tells where the head is.
pub fn spider(b: &mut Buffer, x: i32, y: i32, left: bool, mode: Mode, hurt: bool, frame: usize) {
    let at = |dx: i32| if left { x + dx } else { x + 67 - dx };
    let rear_up = if mode == Mode::Warn { -8 } else { 0 };
    let (dark, body) = if hurt && frame % 2 == 0 { (0xC02848, 0xFF7090) } else { (0x0C0410, 0x6C3488) };
    let step = match mode {
        Mode::Walk | Mode::Lunge => (frame / 3 % 2) as i32 * 3,
        _ => 0,
    };
    for (n, (from, knee, foot)) in [(18, -3, -8), (25, 10, 5), (34, 52, 57), (42, 68, 75)].into_iter().enumerate() {
        let lift = if step == 0 { 0 } else if n % 2 == 0 { step } else { 3 - step };
        for thick in 0..3 {
            line(b, at(from), y + 25 + thick, at(knee), y + 7 - lift + thick, dark);
            line(b, at(knee), y + 7 - lift + thick, at(foot), y + 38 - lift + thick, dark);
        }
    }
    // Rear with the spinneret.
    disc(b, at(48), y + 20, 19, dark);
    disc(b, at(48), y + 20, 17, body);
    disc(b, at(43), y + 12, 3, 0x9C60B8);
    for (dy, w) in [(10, 5), (16, 11), (22, 5)] {
        rect(b, at(48) - w / 2, y + dy, w, 4, 0xF83840);
    }
    disc(b, at(66), y + 24, 3, 0xF0ECF8);
    // Head, eyes and pincers.
    disc(b, at(17), y + 24 + rear_up, 13, dark);
    disc(b, at(17), y + 24 + rear_up, 11, body);
    for (dx, dy, r) in [(11, 20, 3), (19, 18, 3), (14, 26, 2)] {
        disc(b, at(dx), y + dy + rear_up, r, 0xFF3030);
        px(b, at(dx), y + dy - 1 + rear_up, 0xFFE8E8);
    }
    let gape = if matches!(mode, Mode::Warn | Mode::Lunge) { 8 } else { 3 };
    for side in [-1, 1] {
        for thick in 0..4 {
            line(b, at(7), y + 28 + rear_up + side * 2 + thick, at(-1), y + 29 + rear_up + side * gape + thick / 2, 0xF4E8C8);
        }
        line(b, at(-1), y + 29 + rear_up + side * gape, at(-8), y + 30 + rear_up + side, 0xF4E8C8);
    }
}

pub fn web(b: &mut Buffer, x: i32, y: i32) {
    disc(b, x, y, 4, 0xE8ECF8);
    for (dx, dy) in [(7, 0), (5, 5), (0, 7), (-5, 5)] {
        line(b, x - dx, y - dy, x + dx, y + dy, 0xFFFFFF);
    }
}

/// Threads around a caught hero.
pub fn tangle(b: &mut Buffer, x: i32, y: i32) {
    for dy in [3, 9, 14] {
        line(b, x - 4, y + dy, x + 16, y + dy - 3, 0xFFFFFF);
        line(b, x - 4, y + dy - 3, x + 16, y + dy, 0xD0D4E8);
    }
}

const SHIELD_ART: [&str; 12] = [
    "kkkkkkkkkkk",
    "kwwwwkyyyyk",
    "kwwwwkyyyyk",
    "kwwwwkyyyyk",
    "kkkkkkkkkkk",
    "kyyyykwwwwk",
    "kyyyykwwwwk",
    ".kyyykwwwk.",
    "..kyykwwk..",
    "...kykwk...",
    "....kkk....",
    "...........",
];

pub fn shield(b: &mut Buffer, x: i32, y: i32) {
    sprite(b, &SHIELD_ART, x - 5, y - 6, false, None);
}

pub fn heavy_stone(b: &mut Buffer, x: i32, y: i32) {
    disc(b, x, y, 5, 0x2A1424);
    disc(b, x, y, 4, 0x6878B8);
    rect(b, x - 2, y - 2, 2, 2, 0xD8E4FF);
}

const BOTTLE: [&str; 12] = [
    "...kkk...",
    "...kTk...",
    "...kkk...",
    "...k.k...",
    "..kkwkk..",
    ".kGGGGGk.",
    "kGwGGGGGk",
    "kGwGGGGGk",
    "kgGGGGGgk",
    "kggGGGggk",
    ".kgggggk.",
    "..kkkkk..",
];

pub fn nectar(b: &mut Buffer, x: i32, y: i32) {
    sprite(b, &BOTTLE, x - 4, y - 6, false, None);
}

/// The mouth of a burrow in the ground.
pub fn hole(b: &mut Buffer, x: i32, y: i32) {
    for (dy, half) in [(-4, 7), (-3, 11), (-2, 13), (-1, 14)] {
        rect(b, x - half, y + dy, 2 * half, 1, if dy < -2 { 0xC89868 } else { 0x8C5C38 });
    }
    for (dy, half) in [(-3, 6), (-2, 8), (-1, 9), (0, 9), (1, 8), (2, 6)] {
        rect(b, x - half, y + dy, 2 * half, 1, 0x1C100C);
    }
}

pub fn arrow(b: &mut Buffer, x: i32, y: i32) {
    rect(b, x - 2, y - 1, 5, 7, 0x2A1424);
    rect(b, x - 1, y, 3, 5, 0xFFE08A);
    for d in 0..5 {
        rect(b, x - 5 + d, y + 5 + d, 11 - 2 * d, 1, if d == 4 { 0x2A1424 } else { 0xFFE08A });
    }
}

/// A thin body hanging upright, with a needle pointing up or down.
pub fn mosquito(b: &mut Buffer, x: i32, y: i32, up: bool, frame: usize) {
    let at = |dy: i32, h: i32| if up { y + 18 - dy - h } else { y + dy };
    let lift = (frame % 2) as i32 * 3;
    for side in [-1, 1] {
        let x = x + 5 + if side < 0 { -9 } else { 2 };
        rect(b, x, at(2 + lift, 4), 8, 4, 0x2A3050);
        rect(b, x + 1, at(3 + lift, 2), 6, 2, 0xF0F8FF);
    }
    for dy in [6, 9] {
        line(b, x + 3, at(dy, 1), x - 3, at(dy - 3, 1), 0x1A1020);
        line(b, x + 7, at(dy, 1), x + 13, at(dy - 3, 1), 0x1A1020);
    }
    rect(b, x + 3, at(0, 9), 5, 9, 0x1A1020);
    for dy in [1, 4, 7] {
        rect(b, x + 4, at(dy, 1), 3, 1, 0xE8E0F0);
    }
    rect(b, x + 2, at(9, 5), 7, 5, 0x1A1020);
    rect(b, x + 3, at(11, 2), 2, 2, 0xFF3838);
    rect(b, x + 6, at(11, 2), 2, 2, 0xFF3838);
    rect(b, x + 5, at(14, 6), 1, 6, 0x1A1020);
}

/// Streaks across the picture: a few faint ones as a warning, many in a gust.
pub fn wind(b: &mut Buffer, way: f32, warning: bool, ticks: i32) {
    let (count, speed, length, color) = if warning { (5, 3, 10, 0xD0E8FF) } else { (16, 9, 24, 0xFFFFFF) };
    for n in 0..count {
        let along = (n * 137 + ticks * speed).rem_euclid(360) - 20;
        let x = if way > 0. { along } else { 320 - along - length };
        let y = 40 + (n * 61) % 180;
        rect(b, x, y, length, 1, color);
        rect(b, x + length / 3, y + 3, length / 2, 1, color);
    }
    if warning && ticks / 8 % 2 == 0 {
        let (tip, step) = if way > 0. { (176, -1) } else { (144, 1) };
        for d in 0..8 {
            rect(b, tip + step * d, 34 - d, 1, 2 * d + 1, 0xFFE08A);
        }
    }
}

/// A block of packed earth, `left` and `deep` being its place in the level so
/// that its grain stays put while the camera moves.
pub fn soil(b: &mut Buffer, left: i32, y: i32, w: i32, h: i32, cam: i32, deep: i32) {
    let x = left - cam;
    let (from, to) = (x.max(0), (x + w).min(W as i32));
    if from >= to {
        return;
    }
    let (first, last) = (y.max(0), (y + h).min(H as i32));
    rect(b, from, first, to - from, last - first, 0x80502F);
    for row in first..last {
        let line = deep + row - y;
        for col in from..to {
            let n = noise((col + cam) / 3 + (line / 3) * 977);
            if n % 11 == 0 {
                px(b, col, row, 0x6A4026);
            } else if n % 29 == 0 {
                px(b, col, row, 0xA87248);
            }
        }
    }
    // Trodden floor on top, shadow underneath and at the sides.
    rect(b, from, y, to - from, 2, 0xD09A66);
    rect(b, from, y + 2, to - from, 1, 0x9C663E);
    rect(b, from, y + h - 3, to - from, 3, 0x3A2014);
    rect(b, x, y, 2, h, 0x5A3420);
    rect(b, x + w - 2, y, 2, h, 0x5A3420);
    // Rounded corners.
    for (cx, cy) in [(x, y), (x + w - 2, y), (x, y + h - 2), (x + w - 2, y + h - 2)] {
        rect(b, cx, cy, 2, 2, 0x34221C);
    }
}
