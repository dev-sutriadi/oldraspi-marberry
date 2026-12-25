//! Where each enemy is at a given moment. Motion depends only on the time, so a
//! level behaves the same every time and can be checked by a test.
use crate::levels::{Enemy, Kind, R};

/// What an enemy looks like right now.
pub struct State {
    /// The area that hurts.
    pub body: R,
    pub left: bool,
    /// Off the ground.
    pub flying: bool,
}

/// Walks back and forth over `span` after having covered `distance`.
fn fold(distance: f32, span: f32) -> (f32, bool) {
    let d = distance.rem_euclid(2. * span);
    if d < span {
        (d, false)
    } else {
        (2. * span - d, true)
    }
}

fn smooth(u: f32) -> f32 {
    u * u * (3. - 2. * u)
}

/// A number from 0 to 1 that looks random but is always the same for `n`.
fn random(n: u32) -> f32 {
    let n = n.wrapping_mul(0x9E37_79B1);
    ((n ^ (n >> 15)).wrapping_mul(0x85EB_CA77) >> 16) as f32 / 65535.
}

pub fn state(e: &Enemy, seconds: f32) -> State {
    let span = (e.to - e.from).max(1.);
    match e.kind {
        Kind::Caterpillar => {
            // The head reaches out first, then the tail catches up.
            const REACH: f32 = 12.;
            let cycles = seconds / 1.1;
            let (n, u) = (cycles.floor(), cycles.fract());
            let head = (n + smooth((u * 2.).min(1.))) * REACH;
            let tail = (n + smooth((u * 2. - 1.).max(0.))) * REACH;
            let ((a, left), (b, _)) = (fold(head, span), fold(tail, span));
            let body = R { x: e.from + a.min(b), y: e.y - 11., w: 18. + (a - b).abs(), h: 11. };
            State { body, left, flying: false }
        }
        Kind::Beetle => {
            let (at, left) = fold(seconds * 28., span);
            let cycle = seconds.rem_euclid(3.4);
            let height = if cycle > 2.0 { 34. * ((cycle - 2.0) / 1.4 * std::f32::consts::PI).sin() } else { 0. };
            State { body: R { x: e.from + at, y: e.y - 13. - height, w: 17., h: 13. }, left, flying: cycle > 2.0 }
        }
        Kind::Fly => {
            let (at, left) = fold(seconds * 52., span);
            let y = e.y - 10. + 5. * (seconds * 6.).sin();
            State { body: R { x: e.from + at, y, w: 16., h: 10. }, left, flying: true }
        }
        Kind::Ant => {
            // Dashes, stops short and doubles back.
            let t = seconds + e.from * 0.01;
            let distance = 70. * t + 20. * (3.1 * t).sin() + 8. * (7.7 * t).sin();
            let speed = 70. + 62. * (3.1 * t).cos() + 61.6 * (7.7 * t).cos();
            let (at, back) = fold(distance, span);
            State { body: R { x: e.from + at, y: e.y - 10., w: 22., h: 10. }, left: back != (speed < 0.), flying: false }
        }
        Kind::Mosquito => {
            // Waits, trembles as a warning, strikes, lingers and goes back.
            let t = (seconds + e.from * 0.013).rem_euclid(2.8);
            let (u, shake) = match t {
                t if t < 1.2 => (0., 0.),
                t if t < 1.7 => (0., if (t * 16.) as u32 % 2 == 0 { -2. } else { 2. }),
                t if t < 2.0 => ((t - 1.7) / 0.3, 0.),
                t if t < 2.3 => (1., 0.),
                t => (1. - smooth((t - 2.3) / 0.5), 0.),
            };
            let y = e.to + (e.y - e.to) * u;
            // `left` is not used: the picture points where the strike goes.
            State { body: R { x: e.from + shake, y: y - 9., w: 11., h: 18. }, left: e.y < e.to, flying: true }
        }
        Kind::Dragonfly => {
            // Flies sideways and up or down in turn, to places that look random.
            let steps = seconds / 0.8;
            let (n, u) = (steps.floor() as u32, smooth((steps.fract() * 1.6).min(1.)));
            let place = |n: u32| {
                let x = e.from + random(n.div_ceil(2) + e.from as u32) * span;
                let y = e.y - random(n / 2 + 977 + e.to as u32) * 60.;
                (x, y)
            };
            let ((ax, ay), (bx, by)) = (place(n), place(n + 1));
            let body = R { x: ax + (bx - ax) * u, y: ay + (by - ay) * u - 10., w: 26., h: 10. };
            State { body, left: bx < ax, flying: true }
        }
    }
}
