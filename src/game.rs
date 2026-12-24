//! Rules of the game, advanced in fixed steps so that jumps are the same at any frame rate.
use crate::art::{self, Pose, Scenery};
use crate::enemies;
use crate::levels::{Item, Kind, Level, GROUND, LEVELS, R};
use crate::x11::Input;
use crate::{H, W};

pub const STEP: f32 = 1.0 / 60.0;
const HEARTS: u32 = 3;
const BAG: u32 = 5;
const STAR_TICKS: u32 = 8 * 60;
const SAFE_TICKS: u32 = 2 * 60;

pub fn hit(a: R, b: R) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

#[derive(Clone, Copy)]
pub struct Stone {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Phase {
    Playing,
    /// Reached the flag.
    Cleared,
    /// No hearts left.
    Over,
}

#[derive(Clone)]
pub struct Game {
    pub level: usize,
    pub p: R,
    vy: f32,
    pub ground: bool,
    old_jump: bool,
    old_throw: bool,
    left: bool,
    moving: bool,
    pub score: u32,
    /// The score when this level began, for another try.
    start_score: u32,
    pub got: Vec<bool>,
    pub used: Vec<bool>,
    pub dead: Vec<bool>,
    pub hearts: u32,
    pub stones: u32,
    flying: Vec<Stone>,
    /// Ticks left of passing through enemies.
    pub star: u32,
    /// Ticks left of being safe after getting hurt.
    safe: u32,
    pub ticks: u32,
    /// Where to stand up again after falling into the water.
    home: f32,
    pub phase: Phase,
}

impl Game {
    pub fn new(level: usize, score: u32) -> Self {
        let l = &LEVELS[level];
        Self {
            level,
            p: R { x: 24., y: 150., w: 12., h: 17. },
            vy: 0.,
            ground: false,
            old_jump: false,
            old_throw: false,
            left: false,
            moving: false,
            score,
            start_score: score,
            got: vec![false; l.berries.len()],
            used: vec![false; l.pickups.len()],
            dead: vec![false; l.enemies.len()],
            hearts: HEARTS,
            stones: 0,
            flying: Vec::new(),
            star: 0,
            safe: 0,
            ticks: 0,
            home: 24.,
            phase: Phase::Playing,
        }
    }

    pub fn data(&self) -> &'static Level {
        &LEVELS[self.level]
    }

    fn seconds(&self) -> f32 {
        self.ticks as f32 * STEP
    }

    /// Returns true when another level begins, so that its scenery can be prepared.
    pub fn step(&mut self, input: Input) -> bool {
        match self.phase {
            Phase::Playing => self.play(input),
            Phase::Cleared if input.start => {
                let next = (self.level + 1) % LEVELS.len();
                *self = Self::new(next, if next == 0 { 0 } else { self.score });
                return true;
            }
            Phase::Over if input.start => {
                *self = Self::new(self.level, self.start_score);
                return true;
            }
            _ => {}
        }
        false
    }

    fn play(&mut self, input: Input) {
        let level = self.data();
        self.ticks += 1;
        self.star = self.star.saturating_sub(1);
        self.safe = self.safe.saturating_sub(1);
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
        p.x = (p.x + vx * STEP).clamp(0., level.width - p.w);
        for s in level.surfaces.iter().filter(|_| vx != 0.) {
            if hit(*p, *s) {
                p.x = if vx > 0. { s.x - p.w } else { s.x + s.w };
            }
        }
        self.vy += 780. * STEP;
        let falling = self.vy > 0.;
        p.y += self.vy * STEP;
        self.ground = false;
        for s in level.surfaces {
            if hit(*p, *s) {
                if self.vy > 0. {
                    p.y = s.y - p.h;
                    self.ground = true;
                    if s.y == GROUND {
                        self.home = s.x + 8.;
                    }
                } else if self.vy < 0. {
                    p.y = s.y + s.h;
                }
                self.vy = 0.;
            }
        }
        let p = *p;
        for (got, v) in self.got.iter_mut().zip(level.berries) {
            if !*got && hit(p, R { x: v.x - 5., y: v.y - 6., w: 10., h: 12. }) {
                *got = true;
                self.score += v.value;
            }
        }
        for (used, item) in self.used.iter_mut().zip(level.pickups) {
            if !*used && hit(p, R { x: item.x - 6., y: item.y - 6., w: 12., h: 12. }) {
                *used = true;
                match item.item {
                    Item::Stones => self.stones += BAG,
                    Item::Star => self.star = STAR_TICKS,
                }
            }
        }
        if input.throw && !self.old_throw && self.stones > 0 {
            self.stones -= 1;
            let dir = if self.left { -1. } else { 1. };
            self.flying.push(Stone { x: p.x + 6., y: p.y + 7., vx: dir * 210., vy: -20. });
        }
        self.old_throw = input.throw;
        self.enemies(falling);
        if self.p.y > H as f32 + 35. {
            self.lose_heart();
            self.p.x = self.home;
            self.p.y = 150.;
            self.vy = 0.;
        }
        if self.phase == Phase::Playing && self.p.x >= level.width - 95. {
            self.phase = Phase::Cleared;
        }
    }

    fn enemies(&mut self, falling: bool) {
        let level = self.data();
        let seconds = self.seconds();
        for s in &mut self.flying {
            s.vy += 120. * STEP;
            s.x += s.vx * STEP;
            s.y += s.vy * STEP;
        }
        let near = self.p.x;
        self.flying.retain(|s| {
            let body = R { x: s.x - 2., y: s.y - 2., w: 5., h: 5. };
            (s.x - near).abs() < W as f32 && s.y < H as f32 && !level.surfaces.iter().any(|f| hit(body, *f))
        });
        for (e, dead) in level.enemies.iter().zip(self.dead.iter_mut()) {
            if *dead {
                continue;
            }
            let body = enemies::state(e, seconds).body;
            let stone = self.flying.iter().position(|s| hit(R { x: s.x - 2., y: s.y - 2., w: 5., h: 5. }, body));
            if let Some(i) = stone {
                self.flying.swap_remove(i);
                *dead = true;
                self.score += 25;
            } else if hit(self.p, body) && self.star == 0 {
                if falling && self.p.y + self.p.h - body.y < 9. {
                    // Jumped on from above.
                    *dead = true;
                    self.score += 25;
                    self.vy = -200.;
                } else if self.safe == 0 {
                    self.safe = SAFE_TICKS;
                    self.hearts = self.hearts.saturating_sub(1);
                    if self.hearts == 0 {
                        self.phase = Phase::Over;
                    }
                }
            }
        }
    }

    fn lose_heart(&mut self) {
        self.hearts = self.hearts.saturating_sub(1);
        self.safe = SAFE_TICKS;
        if self.hearts == 0 {
            self.phase = Phase::Over;
        }
    }

    fn pose(&self) -> Pose {
        match (self.ground, self.moving) {
            (false, _) => Pose::Jump,
            (true, true) => Pose::Walk(self.p.x as usize / 9),
            (true, false) => Pose::Stand,
        }
    }

    pub fn draw(&self, buf: &mut [u32], scenery: &Scenery, frame: usize) {
        let level = self.data();
        let cam = (self.p.x - W as f32 * 0.38).clamp(0., level.width - W as f32) as i32;
        scenery.draw(buf, cam);
        art::water(buf, cam, frame);
        for &(x, kind) in &scenery.plants {
            art::plant(buf, x - cam, GROUND as i32, kind);
        }
        for s in level.surfaces {
            let (x, y, w) = (s.x as i32, s.y as i32, s.w as i32);
            if s.y == GROUND {
                scenery.ground(buf, x, w, cam);
            } else {
                art::island(buf, x, y, w, cam);
            }
        }
        let bob = |i: usize| [0, 0, 1, 1, 1, 0, 0, -1][(frame / 4 + i) % 8];
        for (i, v) in level.berries.iter().enumerate().filter(|(i, _)| !self.got[*i]) {
            art::berry(buf, v.x as i32 - cam, v.y as i32 + bob(i), v.value);
        }
        for (i, item) in level.pickups.iter().enumerate().filter(|(i, _)| !self.used[*i]) {
            let (x, y) = (item.x as i32 - cam, item.y as i32 + bob(i + 3));
            match item.item {
                Item::Stones => art::stone_bag(buf, x, y),
                Item::Star => art::star(buf, x, y, frame),
            }
        }
        art::flag(buf, (level.width - 65.) as i32 - cam, GROUND as i32, frame);
        for (e, _) in level.enemies.iter().zip(&self.dead).filter(|(_, dead)| !**dead) {
            let s = enemies::state(e, self.seconds());
            let (x, y, w) = (s.body.x as i32 - cam, s.body.y as i32, s.body.w as i32);
            match e.kind {
                Kind::Caterpillar => art::caterpillar(buf, x, y, w, s.left),
                Kind::Beetle => art::beetle(buf, x, y, s.left, s.flying, frame),
                Kind::Fly => art::fly(buf, x, y, s.left, frame),
            }
        }
        for s in &self.flying {
            art::stone(buf, s.x as i32 - cam, s.y as i32);
        }
        // Blinks while safe after getting hurt; golden while a star lasts.
        if self.safe == 0 || frame % 4 < 2 {
            let golden = self.star > 120 || (self.star > 0 && frame % 6 < 3);
            art::hero(buf, self.p.x as i32 - cam, self.p.y as i32, self.pose(), self.left, golden);
        }
        self.hud(buf);
    }

    fn hud(&self, buf: &mut [u32]) {
        let level = self.data();
        let found = format!("{}/{}", self.got.iter().filter(|g| **g).count(), level.berries.len());
        art::panel(buf, 5, 5, 134, 22);
        art::berry(buf, 16, 16, 10);
        art::text(buf, 27, 9, 2, 0xFFFFFF, &found);
        art::text_right(buf, 133, 9, 2, 0xFFE08A, &self.score.to_string());

        art::panel(buf, 165, 5, 150, 22);
        for i in 0..HEARTS {
            art::heart(buf, 171 + i as i32 * 11, 12, i < self.hearts);
        }
        art::stone(buf, 215, 16);
        art::text(buf, 222, 9, 2, 0xFFFFFF, &self.stones.to_string());
        art::text_right(buf, 310, 9, 2, 0x9CEB6C, &format!("L{}", self.level + 1));
        if self.star > 0 {
            art::rect(buf, 165, 29, (self.star * 150 / STAR_TICKS) as i32, 3, 0xFFD855);
        }

        let last = self.level + 1 == LEVELS.len();
        let lines = match self.phase {
            Phase::Playing => return,
            Phase::Cleared if last => ("WELL DONE!".into(), format!("SCORE {}", self.score), "ENTER: PLAY AGAIN"),
            Phase::Cleared => (format!("LEVEL {} DONE!", self.level + 1), format!("BERRIES {found}"), "ENTER: NEXT LEVEL"),
            Phase::Over => ("GAME OVER".into(), format!("LEVEL {}", self.level + 1), "ENTER: TRY AGAIN"),
        };
        art::panel(buf, 40, 50, 240, 90);
        art::centered(buf, 60, 3, 0xFFD855, &lines.0);
        art::centered(buf, 92, 2, 0xFFFFFF, &lines.1);
        art::centered(buf, 116, 2, 0x9CEB6C, lines.2);
    }
}

#[cfg(test)]
mod tests;
