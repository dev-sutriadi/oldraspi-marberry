//! The spider: it walks after the hero, sprays web from its rear and lunges
//! with its pincers. Each attack is announced by a short pause.
use crate::levels::{GROUND, R};

pub const HEALTH: u32 = 24;
pub const WIDTH: f32 = 68.;
const HEIGHT: f32 = 40.;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Walk,
    /// Rears up before a lunge.
    Warn,
    Lunge,
    /// Turns its back before spraying.
    Turn,
    Spray,
    Rest,
}

#[derive(Clone, Copy)]
pub struct Web {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
}

#[derive(Clone)]
pub struct Boss {
    pub x: f32,
    /// The head points left.
    pub left: bool,
    pub health: u32,
    pub mode: Mode,
    /// Ticks spent in the current mode.
    pub ticks: u32,
    pub webs: Vec<Web>,
    /// Ticks left of flashing after being hit.
    pub hurt: u32,
    /// Slowed down by the nectar.
    weak: bool,
}

impl Boss {
    pub fn new(weak: bool) -> Self {
        Self { x: 420., left: true, health: HEALTH, mode: Mode::Walk, ticks: 0, webs: Vec::new(), hurt: 0, weak }
    }

    pub fn body(&self) -> R {
        R { x: self.x, y: GROUND - HEIGHT, w: WIDTH, h: HEIGHT }
    }

    pub fn hit(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage + self.weak as u32);
        self.hurt = 10;
    }

    fn enter(&mut self, mode: Mode) {
        self.mode = mode;
        self.ticks = 0;
    }

    /// One step of 1/60 s. `hero` is the middle of the hero, `width` the arena.
    pub fn step(&mut self, hero: f32, width: f32) {
        const STEP: f32 = 1. / 60.;
        self.ticks += 1;
        self.hurt = self.hurt.saturating_sub(1);
        let pace = if self.weak { 0.65 } else { 1. };
        let seconds = self.ticks as f32 * STEP;
        let middle = self.x + WIDTH / 2.;
        let ahead = if self.left { -1. } else { 1. };
        match self.mode {
            Mode::Walk => {
                self.left = hero < middle;
                if (hero - middle).abs() > 30. {
                    self.x += if hero < middle { -1. } else { 1. } * 34. * pace * STEP;
                }
                if seconds > 1.6 {
                    let near = (hero - middle).abs() < 120.;
                    self.enter(if near { Mode::Warn } else { Mode::Turn });
                }
            }
            Mode::Warn => {
                if seconds > 0.55 / pace {
                    self.enter(Mode::Lunge);
                }
            }
            Mode::Lunge => {
                self.x += ahead * 210. * pace * STEP;
                if seconds > 0.45 {
                    self.enter(Mode::Rest);
                }
            }
            Mode::Turn => {
                // The head turns away, the rear faces the hero.
                self.left = hero >= middle;
                if seconds > 0.6 / pace {
                    self.enter(Mode::Spray);
                }
            }
            Mode::Spray => {
                if self.ticks % 16 == 1 && self.ticks < 40 {
                    let back = if hero < middle { -1. } else { 1. };
                    let x = middle + back * (WIDTH / 2. - 6.);
                    // Aimed to come down about where the hero stands now.
                    let spread = (self.ticks / 16) as f32 * 14. - 14.;
                    self.webs.push(Web { x, y: GROUND - 26., vx: (hero + spread - x) / 0.95, vy: -130. });
                }
                if seconds > 1.0 {
                    self.enter(Mode::Rest);
                }
            }
            Mode::Rest => {
                if seconds > 0.8 / pace {
                    self.enter(Mode::Walk);
                }
            }
        }
        self.x = self.x.clamp(0., width - WIDTH);
        for w in &mut self.webs {
            w.vy += 300. * STEP;
            w.x += w.vx * STEP;
            w.y += w.vy * STEP;
        }
        self.webs.retain(|w| w.y < GROUND);
    }
}
