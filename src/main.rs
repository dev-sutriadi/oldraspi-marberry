mod art;
mod ruztpi;
mod x11;

use art::{Pose, Scenery};
use std::error::Error;
use std::time::{Duration, Instant};
use x11::{Input, Screen};

const W: usize = 320;
const H: usize = 240;
const WORLD: f32 = 1800.0;
const GOAL: f32 = WORLD - 65.0;
const GROUND: f32 = 210.0;
const STEP: f32 = 1.0 / 60.0;
const FRAME: Duration = Duration::from_millis(33);

#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

#[derive(Clone, Copy)]
struct Berry {
    x: f32,
    y: f32,
    value: u32,
}

const fn surface(x: f32, y: f32, w: f32) -> R {
    R { x, y, w, h: if y == GROUND { 40. } else { 10. } }
}

const fn berry(x: f32, y: f32, value: u32) -> Berry {
    Berry { x, y, value }
}

const SURFACES: [R; 10] = [
    surface(0., GROUND, 260.),
    surface(315., GROUND, 245.),
    surface(610., GROUND, 260.),
    surface(920., GROUND, 270.),
    surface(1240., GROUND, 560.),
    surface(115., 166., 65.),
    surface(355., 166., 80.),
    surface(485., 135., 65.),
    surface(805., 166., 75.),
    surface(1130., 166., 75.),
];

const BERRIES: [Berry; 12] = [
    berry(75., 193., 10),
    berry(145., 151., 20),
    berry(225., 193., 30),
    berry(385., 151., 50),
    berry(520., 120., 75),
    berry(645., 193., 100),
    berry(710., 146., 20),
    berry(840., 151., 10),
    berry(965., 193., 30),
    berry(1040., 141., 50),
    berry(1280., 193., 75),
    berry(1660., 193., 100),
];

/// Position and kind: 0 flower, 1 mushroom, 2 bush.
const PLANTS: [(i32, usize); 18] = [
    (4, 2), (52, 0), (188, 1), (330, 0), (400, 2), (455, 0), (540, 1), (620, 0), (670, 2),
    (770, 0), (935, 1), (1000, 2), (1100, 0), (1250, 0), (1330, 2), (1430, 1), (1520, 2), (1610, 0),
];

fn hit(a: R, b: R) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

/// The game state, advanced in fixed steps so that jumps are the same at any frame rate.
#[derive(Clone)]
struct Game {
    p: R,
    vy: f32,
    ground: bool,
    old_jump: bool,
    score: u32,
    got: [bool; BERRIES.len()],
    won: bool,
    left: bool,
    moving: bool,
}

impl Game {
    fn new() -> Self {
        Self { p: R { x: 24., y: 150., w: 12., h: 17. }, vy: 0., ground: false, old_jump: false, score: 0, got: [false; BERRIES.len()], won: false, left: false, moving: false }
    }

    fn step(&mut self, input: Input) {
        if self.won {
            if input.start {
                *self = Self::new();
            }
            return;
        }
        let vx = match (input.left, input.right) {
            (true, false) => -105.,
            (false, true) => 105.,
            _ => 0.,
        };
        self.moving = vx != 0.;
        if self.moving {
            self.left = vx < 0.;
        }
        if input.jump && !self.old_jump && self.ground {
            self.vy = -285.;
        }
        self.old_jump = input.jump;
        let p = &mut self.p;
        p.x = (p.x + vx * STEP).clamp(0., WORLD - p.w);
        for s in SURFACES.iter().filter(|_| vx != 0.) {
            if hit(*p, *s) {
                p.x = if vx > 0. { s.x - p.w } else { s.x + s.w };
            }
        }
        self.vy += 780. * STEP;
        p.y += self.vy * STEP;
        self.ground = false;
        for s in SURFACES.iter() {
            if hit(*p, *s) {
                if self.vy > 0. {
                    p.y = s.y - p.h;
                    self.ground = true;
                } else if self.vy < 0. {
                    p.y = s.y + s.h;
                }
                self.vy = 0.;
            }
        }
        for (got, v) in self.got.iter_mut().zip(BERRIES.iter()) {
            if !*got && hit(*p, R { x: v.x - 5., y: v.y - 6., w: 10., h: 12. }) {
                *got = true;
                self.score += v.value;
            }
        }
        if p.y > H as f32 + 35. {
            p.x = 24.;
            p.y = 150.;
            self.vy = 0.;
        }
        self.won = p.x >= WORLD - 95.;
    }

    fn pose(&self) -> Pose {
        match (self.ground, self.moving) {
            (false, _) => Pose::Jump,
            (true, true) => Pose::Walk(self.p.x as usize / 9),
            (true, false) => Pose::Stand,
        }
    }

    fn draw(&self, buf: &mut [u32], scenery: &Scenery, frame: usize) {
        let cam = (self.p.x - W as f32 * 0.38).clamp(0., WORLD - W as f32) as i32;
        scenery.draw(buf, cam);
        art::water(buf, cam, frame);
        for (x, kind) in PLANTS {
            art::plant(buf, x - cam, GROUND as i32, kind);
        }
        for s in &SURFACES {
            let (x, y, w) = (s.x as i32, s.y as i32, s.w as i32);
            if s.y == GROUND {
                scenery.ground(buf, x, w, cam);
            } else {
                art::island(buf, x, y, w, cam);
            }
        }
        for (i, v) in BERRIES.iter().enumerate().filter(|(i, _)| !self.got[*i]) {
            let bob = [0, 0, 1, 1, 1, 0, 0, -1][(frame / 4 + i) % 8];
            art::berry(buf, v.x as i32 - cam, v.y as i32 + bob, v.value);
        }
        art::flag(buf, GOAL as i32 - cam, GROUND as i32, frame);
        art::hero(buf, self.p.x as i32 - cam, self.p.y as i32, self.pose(), self.left);

        let found = format!("{}/{}", self.got.iter().filter(|g| **g).count(), BERRIES.len());
        art::panel(buf, 5, 5, 134, 22);
        art::berry(buf, 16, 16, 10);
        art::text(buf, 27, 9, 2, 0xFFFFFF, &found);
        art::text_right(buf, 133, 9, 2, 0xFFE08A, &self.score.to_string());
        if self.won {
            art::panel(buf, 48, 50, 224, 90);
            art::centered(buf, 60, 3, 0xFFD855, "WELL DONE!");
            art::centered(buf, 92, 2, 0xFFFFFF, &format!("BERRIES {found}"));
            art::centered(buf, 116, 2, 0x9CEB6C, "ENTER: PLAY AGAIN");
        }
    }
}

fn scenery() -> Scenery {
    Scenery::new(SURFACES.iter().filter(|s| s.y == GROUND).map(|s| (s.x as i32, s.w as i32)))
}

fn play() -> Result<(), Box<dyn Error>> {
    let fullscreen = std::env::args().any(|a| a == "--fullscreen");
    let mut screen = Screen::open("Ruztpi Marberry - Berry Adventure", W, H, fullscreen)?;
    let scenery = scenery();
    let mut buf = vec![0u32; W * H];
    let mut game = Game::new();
    let (mut last, mut pending) = (Instant::now(), 0f32);
    for frame in 0usize.. {
        let started = Instant::now();
        let Some(input) = screen.poll()? else { break };
        pending = (pending + started.duration_since(last).as_secs_f32()).min(0.25);
        last = started;
        while pending >= STEP {
            game.step(input);
            pending -= STEP;
        }
        game.draw(&mut buf, &scenery, frame);
        screen.present(&buf)?;
        std::thread::sleep(FRAME.saturating_sub(started.elapsed()));
    }
    Ok(())
}

fn main() {
    if std::env::var_os("RMBERRY_SELF_TEST").is_some() || std::env::args().any(|a| a == "--self-test") {
        println!("rmberry ARMv6 runtime OK");
        return;
    }
    if let Err(e) = play() {
        eprintln!("rmberry: {e} (is X11 running and DISPLAY set?)");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn overlap() {
        let a = R { x: 0., y: 0., w: 10., h: 10. };
        assert!(hit(a, R { x: 5., y: 5., w: 10., h: 10. }));
        assert!(!hit(a, R { x: 12., y: 0., w: 10., h: 10. }));
    }

    #[test]
    fn draws_every_camera_position() {
        let (mut buf, scenery) = (vec![0; W * H], scenery());
        for x in 0..WORLD as i32 - 12 {
            let mut game = Game::new();
            game.p.x = x as f32;
            game.won = x % 2 == 0;
            game.draw(&mut buf, &scenery, x as usize);
        }
    }

    #[test]
    fn walking_collects_the_first_berry() {
        let mut game = Game::new();
        for _ in 0..60 {
            game.step(Input { right: true, ..Input::default() });
        }
        assert_eq!(game.score, BERRIES[0].value);
    }

    /// Searches all moves: every berry and the finish must be reachable.
    #[test]
    fn level_can_be_completed() {
        let (mut seen, mut queue) = (HashSet::new(), VecDeque::from([Game::new()]));
        let (mut got, mut won) = ([false; BERRIES.len()], false);
        while let Some(game) = queue.pop_front() {
            for (left, right, jump) in [(true, false, false), (false, true, false), (false, false, false), (true, false, true), (false, true, true), (false, false, true)] {
                let mut next = game.clone();
                next.got = [false; BERRIES.len()];
                next.old_jump = false;
                next.step(Input { left, right, jump, start: false });
                for (all, now) in got.iter_mut().zip(next.got) {
                    *all |= now;
                }
                won |= next.won;
                if !next.won && seen.insert((next.p.x.round() as i32, next.p.y.round() as i32, (next.vy / 8.).round() as i32, next.ground)) {
                    queue.push_back(next);
                }
            }
        }
        assert!(won, "finish is out of reach");
        assert_eq!(got, [true; BERRIES.len()], "a berry is out of reach");
    }
}
