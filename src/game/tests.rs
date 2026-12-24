use super::*;
use crate::levels::{Pickup, LEVELS};
use std::collections::{BinaryHeap, HashSet, VecDeque};

const MOVES: [(bool, bool, bool); 6] = [
    (true, false, false),
    (false, true, false),
    (false, false, false),
    (true, false, true),
    (false, true, true),
    (false, false, true),
];

fn input(left: bool, right: bool, jump: bool) -> Input {
    Input { left, right, jump, ..Input::default() }
}

#[test]
fn overlap() {
    let a = R { x: 0., y: 0., w: 10., h: 10. };
    assert!(hit(a, R { x: 5., y: 5., w: 10., h: 10. }));
    assert!(!hit(a, R { x: 12., y: 0., w: 10., h: 10. }));
}

#[test]
fn draws_every_camera_position_of_every_level() {
    let mut buf = vec![0; W * H];
    for (n, level) in LEVELS.iter().enumerate() {
        let scenery = Scenery::of(level);
        for x in (0..level.width as i32 - 12).step_by(3) {
            let mut game = Game::new(n, 0);
            game.p.x = x as f32;
            game.ticks = x as u32;
            game.star = x as u32 % 200;
            game.phase = [Phase::Playing, Phase::Cleared, Phase::Over][x as usize % 3];
            game.draw(&mut buf, &scenery, x as usize);
        }
    }
}

/// Searches all moves without enemies: every berry, pickup and the flag must be reachable.
#[test]
fn every_level_can_be_explored() {
    for (n, level) in LEVELS.iter().enumerate() {
        let mut start = Game::new(n, 0);
        start.dead.fill(true);
        let (mut seen, mut queue) = (HashSet::new(), VecDeque::from([start]));
        let mut got = vec![false; level.berries.len()];
        let mut used = vec![false; level.pickups.len()];
        let mut won = false;
        while let Some(game) = queue.pop_front() {
            for (left, right, jump) in MOVES {
                let mut next = game.clone();
                next.got.fill(false);
                next.used.fill(false);
                next.old_jump = false;
                let fallen = next.hearts;
                next.step(input(left, right, jump));
                if next.hearts < fallen {
                    continue;
                }
                got.iter_mut().zip(&next.got).for_each(|(all, now)| *all |= *now);
                used.iter_mut().zip(&next.used).for_each(|(all, now)| *all |= *now);
                won |= next.phase == Phase::Cleared;
                let key = (next.p.x.round() as i32, next.p.y.round() as i32, (next.vy / 8.).round() as i32, next.ground);
                if next.phase == Phase::Playing && seen.insert(key) {
                    queue.push_back(next);
                }
            }
        }
        assert!(won, "level {}: the flag is out of reach", n + 1);
        let missed: Vec<_> = level.berries.iter().zip(&got).filter(|(_, g)| !**g).map(|(b, _)| b.x).collect();
        assert!(missed.is_empty(), "level {}: berries at {missed:?} are out of reach", n + 1);
        let missed: Vec<_> = level.pickups.iter().zip(&used).filter(|(_, u)| !**u).map(|(p, _): (&Pickup, _)| p.x).collect();
        assert!(missed.is_empty(), "level {}: pickups at {missed:?} are out of reach", n + 1);
    }
}

struct Path(Game);

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Path {}
impl PartialOrd for Path {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Path {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Furthest first, and among equals the earliest.
        (self.0.p.x as i32 / 4, u32::MAX - self.0.ticks).cmp(&(other.0.p.x as i32 / 4, u32::MAX - other.0.ticks))
    }
}

/// With all enemies moving, there must be a way to the flag that never costs a heart.
#[test]
fn every_level_can_be_finished_unhurt() {
    for n in 0..LEVELS.len() {
        let (mut seen, mut queue) = (HashSet::new(), BinaryHeap::from([Path(Game::new(n, 0))]));
        let (mut won, mut furthest, mut tries) = (false, 0., 0);
        while let Some(Path(game)) = queue.pop() {
            tries += 1;
            if won || tries > 400_000 {
                break;
            }
            for (left, right, jump) in MOVES {
                let mut next = game.clone();
                next.old_jump = false;
                for _ in 0..6 {
                    next.step(input(left, right, jump));
                }
                if next.hearts < HEARTS || next.ticks > 90 * 60 {
                    continue;
                }
                won |= next.phase == Phase::Cleared;
                furthest = f32::max(furthest, next.p.x);
                let key = (next.p.x as i32 / 4, next.p.y as i32 / 4, (next.vy / 32.) as i32, next.ground, next.ticks / 18);
                if seen.insert(key) {
                    queue.push(Path(next));
                }
            }
        }
        assert!(won, "level {}: no safe way past x = {furthest}", n + 1);
    }
}

#[test]
fn stones_stomps_and_stars_beat_enemies() {
    let level = &LEVELS[1];
    let e = enemies::state(&level.enemies[0], 0.).body;
    let mut game = Game::new(1, 0);
    game.p = R { x: e.x - 60., y: GROUND - 17., w: 12., h: 17. };
    game.stones = 1;
    game.step(Input { throw: true, ..Input::default() });
    for _ in 0..40 {
        game.step(Input::default());
    }
    assert!(game.dead[0] && game.stones == 0, "the stone misses");

    let mut game = Game::new(1, 0);
    game.p = R { x: e.x, y: e.y - 24., w: 12., h: 17. };
    game.vy = 100.;
    for _ in 0..6 {
        game.step(Input::default());
    }
    assert!(game.dead[0] && game.hearts == HEARTS, "jumping on it does not work");

    let mut game = Game::new(1, 0);
    game.p = R { x: e.x, y: GROUND - 17., w: 12., h: 17. };
    game.step(Input::default());
    assert_eq!(game.hearts, HEARTS - 1, "touching it must hurt");
    game.safe = 0;
    game.star = 60;
    game.step(Input::default());
    assert!(game.hearts == HEARTS - 1 && !game.dead[0], "a star passes through");
}

#[test]
fn losing_and_winning_lead_on() {
    let mut game = Game::new(1, 70);
    game.hearts = 1;
    game.p.y = H as f32 + 40.;
    game.step(Input::default());
    assert!(game.phase == Phase::Over);
    assert!(game.step(Input { start: true, ..Input::default() }));
    assert!(game.level == 1 && game.score == 70 && game.hearts == HEARTS);
    game.phase = Phase::Cleared;
    assert!(game.step(Input { start: true, ..Input::default() }));
    assert!(game.level == 2 && game.score == 70);
    let mut game = Game::new(LEVELS.len() - 1, 500);
    game.phase = Phase::Cleared;
    game.step(Input { start: true, ..Input::default() });
    assert!(game.level == 0 && game.score == 0);
}
