//! Rules of the game, advanced in fixed steps so that jumps are the same at any frame rate.
use crate::art::{self, Pose, Scenery};
use crate::boss::{self, Boss};
use crate::enemies;
use crate::levels::{Item, Kind, Level, Theme, GROUND, LEVELS, R, STAGES};
use crate::x11::Input;
use crate::{H, W};

pub const STEP: f32 = 1.0 / 60.0;
const HEARTS: u32 = 3;
const BAG: u32 = 5;
const STAR_TICKS: u32 = 8 * 60;
const SAFE_TICKS: u32 = 2 * 60;
const STUCK_TICKS: u32 = 90;
const SHIELD: u32 = 3;
/// Stone bags in the boss arena fill up again after this long.
const REFILL: u32 = 6 * 60;
/// The wind comes in turns: calm, a warning, then a gust.
pub const WIND: u32 = 6 * 60;
const WARN: u32 = 3 * 60;
const GUST: u32 = 4 * 60;
/// How fast a gust carries the hero, standing on an island and elsewhere.
const PUSH_ISLAND: f32 = 40.;
const PUSH_LOOSE: f32 = 85.;

/// What the wind does at a tick: which way it blows, and whether it is
/// only announcing itself.
pub fn wind(ticks: u32) -> Option<(f32, bool)> {
    let way = if ticks / WIND % 2 == 0 { 1. } else { -1. };
    match ticks % WIND {
        t if t < WARN => None,
        t => Some((way, t < GUST)),
    }
}

/// Things kept from one level to the next, for the fight with the boss.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Gear {
    /// Hits the shield can still take.
    pub shield: u32,
    pub heavy: bool,
    pub nectar: bool,
}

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
    home: (f32, f32),
    pub phase: Phase,
    pub gear: Gear,
    /// The gear when this level began, for another try.
    start_gear: Gear,
    /// The leaf or cloud the hero stands on.
    riding: Option<usize>,
    /// Ticks left of being caught in web.
    pub stuck: u32,
    pub boss: Option<Boss>,
    /// Inside a secret area: the stage left behind, and where to come back.
    outside: Option<(Box<Game>, f32)>,
    /// Secret areas already visited.
    visited: Vec<bool>,
}

impl Game {
    pub fn new(level: usize, score: u32, gear: Gear) -> Self {
        let l = &LEVELS[level];
        Self {
            level,
            p: R { x: l.start.0, y: l.start.1, w: 12., h: 17. },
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
            home: l.start,
            phase: Phase::Playing,
            gear,
            start_gear: gear,
            riding: None,
            stuck: 0,
            boss: (l.theme == Theme::Lair).then(|| Boss::new(gear.nectar)),
            outside: None,
            visited: vec![false; l.portals.len()],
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
        let before = self.level;
        match self.phase {
            Phase::Playing => self.play(input),
            Phase::Cleared if input.start => {
                let next = (self.level + 1) % STAGES;
                let (score, gear) = if next == 0 { (0, Gear::default()) } else { (self.score, self.gear) };
                *self = Self::new(next, score, gear);
                return true;
            }
            Phase::Over if input.start => {
                // Losing inside a secret area starts the stage around it again.
                let stage = self.outside.as_ref().map_or(&*self, |o| &*o.0);
                *self = Self::new(stage.level, stage.start_score, stage.start_gear);
                return true;
            }
            _ => {}
        }
        self.level != before
    }

    fn play(&mut self, input: Input) {
        let level = self.data();
        self.ticks += 1;
        self.star = self.star.saturating_sub(1);
        self.safe = self.safe.saturating_sub(1);
        self.stuck = self.stuck.saturating_sub(1);
        // A leaf or cloud takes the hero along.
        if let Some(i) = self.riding {
            let (old, new) = (level.movers[i].at((self.ticks - 1) as f32 * STEP), level.movers[i].at(self.seconds()));
            self.p.x += new.0 - old.0;
            self.p.y += new.1 - old.1;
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
        let vx = if self.stuck > 0 { vx * 0.3 } else { vx };
        // The ground is sheltered; clouds and jumps are not.
        let mut blown = false;
        let mut push = 0.;
        if level.windy && self.p.y + self.p.h < GROUND - 8. {
            if let Some((way, false)) = wind(self.ticks) {
                blown = true;
                push = way * if self.ground && self.riding.is_none() { PUSH_ISLAND } else { PUSH_LOOSE };
            }
        }
        let vx = vx + push;
        if input.jump && !self.old_jump && self.ground && self.stuck == 0 {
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
        // A gust holds a jump up longer, so it carries further.
        self.vy += if blown { 620. } else { 780. } * STEP;
        let falling = self.vy > 0.;
        let feet = p.y + p.h;
        p.y += self.vy * STEP;
        self.ground = false;
        for s in level.surfaces {
            if hit(*p, *s) {
                if self.vy > 0. {
                    p.y = s.y - p.h;
                    self.ground = true;
                    if s.y == GROUND {
                        self.home = (s.x + 8., 150.);
                    }
                } else if self.vy < 0. {
                    p.y = s.y + s.h;
                }
                self.vy = 0.;
            }
        }
        self.riding = None;
        if self.vy >= 0. {
            for (i, m) in level.movers.iter().enumerate() {
                let now = self.ticks as f32 * STEP;
                let (x, y) = m.at(now);
                // Only from above, so that it can be jumped through.
                let above = feet <= m.at(now - STEP).1 + 3.;
                if above && p.x < x + m.w && p.x + p.w > x && p.y + p.h >= y {
                    p.y = y - p.h;
                    self.vy = 0.;
                    self.ground = true;
                    self.riding = Some(i);
                }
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
                    Item::Shield => self.gear.shield = SHIELD,
                    Item::Heavy => self.gear.heavy = true,
                    Item::Nectar => self.gear.nectar = true,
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
        self.fight(falling);
        if self.p.y > H as f32 + 35. {
            self.lose_heart();
            (self.p.x, self.p.y) = self.home;
            self.vy = 0.;
            self.riding = None;
        }
        let arrived = match (&self.boss, level.summit) {
            (Some(b), _) => b.health == 0,
            (None, Some((x, y))) => self.ground && self.p.y + self.p.h <= y + 1. && self.p.x >= x + 40.,
            // In the ant nest only the bottom gallery leads out.
            (None, None) => self.p.x >= level.width - 95. && (level.theme != Theme::Cave || self.p.y > 130.),
        };
        if self.phase == Phase::Playing && arrived {
            if self.outside.is_some() {
                self.come_back();
            } else {
                self.phase = Phase::Cleared;
            }
        } else if self.phase == Phase::Playing {
            self.enter(input);
        }
    }

    fn enter(&mut self, input: Input) {
        let level = self.data();
        let found = level.portals.iter().enumerate().find(|(i, gate)| {
            !self.visited[*i] && hit(self.p, gate.area) && (!gate.press || (input.down && self.ground))
        });
        let Some((i, gate)) = found else { return };
        self.visited[i] = true;
        let mut inside = Self::new(gate.to, self.score, self.gear);
        (inside.hearts, inside.stones) = (self.hearts, self.stones);
        inside.outside = Some((Box::new(self.clone()), gate.back));
        *self = inside;
    }

    fn come_back(&mut self) {
        let Some((stage, back)) = self.outside.take() else { return };
        let inside = std::mem::replace(self, *stage);
        (self.score, self.gear, self.hearts, self.stones) = (inside.score, inside.gear, inside.hearts, inside.stones);
        (self.p.x, self.p.y) = (back, GROUND - 40.);
        self.home = (back, GROUND - 60.);
        self.vy = 0.;
        self.riding = None;
        self.flying.clear();
        self.safe = SAFE_TICKS;
    }

    fn fight(&mut self, falling: bool) {
        let level = self.data();
        let Some(boss) = &mut self.boss else { return };
        if self.ticks % REFILL == 0 {
            self.used.fill(false);
        }
        boss.step(self.p.x + self.p.w / 2., level.width);
        let damage = if self.gear.heavy { 2 } else { 1 };
        let mut i = 0;
        while i < self.flying.len() {
            let s = self.flying[i];
            if hit(R { x: s.x - 2., y: s.y - 2., w: 5., h: 5. }, boss.body()) {
                self.flying.swap_remove(i);
                boss.hit(damage);
                self.score += 10;
            } else {
                i += 1;
            }
        }
        let p = self.p;
        let webs = boss.webs.len();
        boss.webs.retain(|w| !hit(p, R { x: w.x - 4., y: w.y - 4., w: 8., h: 8. }));
        if boss.webs.len() < webs && self.star == 0 {
            self.stuck = STUCK_TICKS;
        }
        let body = boss.body();
        if hit(p, body) && self.star == 0 {
            if falling && p.y + p.h - body.y < 10. {
                boss.hit(damage);
                self.vy = -270.;
                self.safe = self.safe.max(20);
            } else {
                self.hurt();
            }
        }
    }

    /// Something bit the hero.
    fn hurt(&mut self) {
        if self.safe > 0 {
            return;
        }
        if self.gear.shield > 0 {
            self.gear.shield -= 1;
            self.safe = SAFE_TICKS;
        } else {
            self.lose_heart();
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
        let mut bitten = false;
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
                } else {
                    bitten = true;
                }
            }
        }
        if bitten {
            self.hurt();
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
        // The camera only moves up, on a climb or in the ant nest.
        let top = if level.summit.is_some() || level.theme == Theme::Cave { (self.p.y - 130.).min(0.) as i32 } else { 0 };
        scenery.draw(buf, cam, top);
        if matches!(level.theme, Theme::Field | Theme::River) {
            art::water(buf, cam, frame);
        }
        for &(x, kind) in &scenery.plants {
            art::plant(buf, x - cam, GROUND as i32 - top, kind);
        }
        for s in level.surfaces {
            let (x, y, w) = (s.x as i32, s.y as i32, s.w as i32);
            if s.y == GROUND {
                scenery.ground(buf, x, w, cam, top);
            } else if level.theme == Theme::Cave {
                art::soil(buf, x, y - top, w, s.h as i32, cam, y);
            } else if level.theme == Theme::River {
                art::rock(buf, x - cam, y - top, w);
            } else {
                art::island(buf, x, y - top, w, cam);
            }
        }
        for (gate, _) in level.portals.iter().zip(&self.visited).filter(|(g, v)| g.press && !**v) {
            if gate.area.y + gate.area.h >= GROUND && gate.area.w < 20. {
                art::hole(buf, (gate.area.x + gate.area.w / 2.) as i32 - cam, GROUND as i32 - top);
            }
        }
        for m in level.movers {
            let (x, y) = m.at(self.seconds());
            let (x, y, w) = (x as i32 - cam, y as i32 - top, m.w as i32);
            if level.theme == Theme::River || m.y > GROUND {
                art::leaf(buf, x, y, w);
            } else {
                art::cloud_ride(buf, x, y, w);
            }
        }
        let bob = |i: usize| [0, 0, 1, 1, 1, 0, 0, -1][(frame / 4 + i) % 8];
        for (i, v) in level.berries.iter().enumerate().filter(|(i, _)| !self.got[*i]) {
            art::berry(buf, v.x as i32 - cam, v.y as i32 - top + bob(i), v.value);
        }
        for (i, item) in level.pickups.iter().enumerate().filter(|(i, _)| !self.used[*i]) {
            let (x, y) = (item.x as i32 - cam, item.y as i32 - top + bob(i + 3));
            match item.item {
                Item::Stones => art::stone_bag(buf, x, y),
                Item::Star => art::star(buf, x, y, frame),
                Item::Shield => art::shield(buf, x, y),
                Item::Heavy => art::heavy_stone(buf, x, y),
                Item::Nectar => art::nectar(buf, x, y),
            }
        }
        match (level.theme, level.summit) {
            (Theme::Lair, _) => {}
            (_, Some((x, y))) => art::flag(buf, x as i32 + 70 - cam, y as i32 - top, frame),
            _ => art::flag(buf, (level.width - 65.) as i32 - cam, GROUND as i32 - top, frame),
        }
        // Down arrows over a way in that needs the Down key.
        for (gate, _) in level.portals.iter().zip(&self.visited).filter(|(g, v)| g.press && !**v) {
            if hit(self.p, R { x: gate.area.x - 20., y: gate.area.y - 40., w: gate.area.w + 40., h: 60. }) {
                let x = (gate.area.x + gate.area.w / 2.) as i32 - cam;
                art::arrow(buf, x, gate.area.y as i32 - top - 34 + [0, 1, 2, 1][frame / 4 % 4]);
            }
        }
        for (e, _) in level.enemies.iter().zip(&self.dead).filter(|(_, dead)| !**dead) {
            let s = enemies::state(e, self.seconds());
            let (x, y, w) = (s.body.x as i32 - cam, s.body.y as i32 - top, s.body.w as i32);
            match e.kind {
                Kind::Caterpillar => art::caterpillar(buf, x, y, w, s.left),
                Kind::Beetle => art::beetle(buf, x, y, s.left, s.flying, frame),
                Kind::Fly => art::fly(buf, x, y, s.left, frame),
                Kind::Ant => art::ant(buf, x, y, s.left, frame),
                Kind::Dragonfly => art::dragonfly(buf, x, y, s.left, frame),
                Kind::Mosquito => art::mosquito(buf, x, y, s.left, frame),
            }
        }
        if level.windy {
            if let Some((way, warning)) = wind(self.ticks) {
                art::wind(buf, way, warning, self.ticks as i32);
            }
        }
        if let Some(b) = self.boss.as_ref().filter(|b| b.health > 0) {
            let body = b.body();
            art::spider(buf, body.x as i32 - cam, body.y as i32, b.left, b.mode, b.hurt > 0, frame);
            for w in &b.webs {
                art::web(buf, w.x as i32 - cam, w.y as i32);
            }
        }
        for s in &self.flying {
            let (x, y) = (s.x as i32 - cam, s.y as i32 - top);
            if self.gear.heavy {
                art::heavy_stone(buf, x, y);
            } else {
                art::stone(buf, x, y);
            }
        }
        // Blinks while safe after getting hurt; golden while a star lasts.
        if self.safe == 0 || frame % 4 < 2 {
            let golden = self.star > 120 || (self.star > 0 && frame % 6 < 3);
            art::hero(buf, self.p.x as i32 - cam, self.p.y as i32 - top, self.pose(), self.left, golden);
        }
        if self.stuck > 0 {
            art::tangle(buf, self.p.x as i32 - cam, self.p.y as i32 - top);
        }
        self.hud(buf);
    }

    fn hud(&self, buf: &mut [u32]) {
        let level = self.data();
        let found = format!("{}/{}", self.got.iter().filter(|g| **g).count(), level.berries.len());
        art::panel(buf, 5, 5, 134, 22);
        if !level.berries.is_empty() {
            art::berry(buf, 16, 16, 10);
            art::text(buf, 27, 9, 2, 0xFFFFFF, &found);
        }
        art::text_right(buf, 133, 9, 2, 0xFFE08A, &self.score.to_string());

        art::panel(buf, 165, 5, 150, 22);
        for i in 0..HEARTS {
            art::heart(buf, 171 + i as i32 * 11, 12, i < self.hearts);
        }
        art::stone(buf, 215, 16);
        art::text(buf, 222, 9, 2, 0xFFFFFF, &self.stones.to_string());
        let stage = self.outside.as_ref().map_or(self.level, |o| o.0.level);
        art::text_right(buf, 310, 9, 2, 0x9CEB6C, &format!("L{}", stage + 1));
        if self.star > 0 {
            art::rect(buf, 165, 29, (self.star * 150 / STAR_TICKS) as i32, 3, 0xFFD855);
        }
        if self.gear != Gear::default() {
            art::panel(buf, 5, 29, 62, 15);
        }
        let mut at = 14;
        if self.gear.shield > 0 {
            art::shield(buf, at, 37);
            art::text(buf, at + 8, 33, 1, 0xFFFFFF, &self.gear.shield.to_string());
            at += 22;
        }
        if self.gear.heavy {
            art::heavy_stone(buf, at, 36);
            at += 16;
        }
        if self.gear.nectar {
            art::nectar(buf, at, 36);
        }
        if let Some(b) = &self.boss {
            art::rect(buf, 99, 43, 122, 8, 0x0C1220);
            art::rect(buf, 100, 44, (b.health * 120 / boss::HEALTH) as i32, 6, 0xE2363F);
        }
        if self.ticks < 150 && !level.name.is_empty() && self.phase == Phase::Playing {
            art::centered(buf, 70, 3, 0xFFD855, level.name);
        }

        let last = self.level + 1 == STAGES;
        let lines = match self.phase {
            Phase::Playing => return,
            Phase::Cleared if last => ("YOU WIN!".into(), format!("SCORE {}", self.score), "ENTER: PLAY AGAIN"),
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
