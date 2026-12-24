//! Where each enemy is at a given moment. Motion depends only on the time, so a
//! level behaves the same every time and can be checked by a test.
use crate::levels::{Enemy, Kind, R};

/// What an enemy looks like right now.
pub struct State {
    /// The area that hurts.
    pub body: R,
    pub left: bool,
    /// Beetle in the air.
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
    }
}
