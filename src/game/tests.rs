use super::*;
use crate::boss::{self, Boss};
use crate::levels::{Theme, LEVELS, STAGES};
use std::collections::{BinaryHeap, HashSet};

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
            let mut game = Game::new(n, 0, Gear::default());
            game.p.x = x as f32;
            game.ticks = x as u32;
            game.star = x as u32 % 200;
            game.phase = [Phase::Playing, Phase::Cleared, Phase::Over][x as usize % 3];
            game.draw(&mut buf, &scenery, x as usize);
        }
    }
}

/// Which moment of the swing of leaves and clouds it is.
fn swing(game: &Game) -> u32 {
    if game.data().windy {
        // The wind's turn covers the swing of the clouds too.
        game.ticks % (2 * WIND) / 12
    } else if game.data().movers.is_empty() {
        0
    } else {
        game.ticks % 240 / 12
    }
}

/// Searches the moves, best first, for a state that meets `done`. Returns that
/// state, or the best score seen.
fn search(start: Game, throws: bool, score: impl Fn(&Game) -> i64, done: impl Fn(&Game) -> bool, keep: impl Fn(&Game) -> bool) -> Result<Game, i64> {
    let mut seen = HashSet::new();
    let mut queue = BinaryHeap::new();
    let mut all = vec![start];
    queue.push((score(&all[0]), std::cmp::Reverse(all[0].ticks), 0));
    let mut best = i64::MIN;
    while let Some((value, _, index)) = queue.pop() {
        best = best.max(value);
        if all.len() > 600_000 {
            break;
        }
        let game = all[index].clone();
        for (left, right, jump) in MOVES {
            for throw in [false, true] {
                if throw && !(throws && game.stones > 0) {
                    continue;
                }
                let mut next = game.clone();
                next.old_jump = false;
                next.old_throw = false;
                for _ in 0..6 {
                    next.step(Input { throw, ..input(left, right, jump) });
                }
                if done(&next) {
                    return Ok(next);
                }
                if next.level != game.level || next.phase != Phase::Playing || !keep(&next) || next.ticks > 150 * 60 {
                    continue;
                }
                let boss = next.boss.as_ref().map(|b| (b.x as i32 / 8, b.health, b.mode as u8, next.stones, next.hearts, next.ticks / 30));
                let ride = (next.p.x as i32 / 4, next.p.y as i32 / 4, (next.vy / 32.) as i32, next.ground, swing(&next));
                let time = if next.dead.iter().all(|d| *d) { 0 } else { next.ticks / 18 };
                if seen.insert((ride, time, boss)) {
                    queue.push((score(&next), std::cmp::Reverse(next.ticks), all.len()));
                    all.push(next);
                }
            }
        }
    }
    Err(best)
}

/// Closer to a place is better.
fn toward(x: f32, y: f32) -> impl Fn(&Game) -> i64 {
    move |g| -(((g.p.x - x).abs() + (g.p.y - y).abs() * 2.) as i64 / 4)
}

/// Enemies are set aside here: every berry and pickup must be reachable.
#[test]
fn every_berry_and_pickup_can_be_reached() {
    for (n, level) in LEVELS.iter().enumerate() {
        let mut start = Game::new(n, 0, Gear::default());
        start.dead.fill(true);
        start.boss = None;
        // Without the boss the arena would count as won right away.
        if level.theme == Theme::Lair {
            continue;
        }
        for (i, b) in level.berries.iter().enumerate() {
            let found = search(start.clone(), false, toward(b.x, b.y), |g| g.got[i], |g| g.hearts == HEARTS);
            assert!(found.is_ok(), "level {}: the berry at {} is out of reach", n + 1, b.x);
        }
        for (i, p) in level.pickups.iter().enumerate() {
            let found = search(start.clone(), false, toward(p.x, p.y), |g| g.used[i], |g| g.hearts == HEARTS);
            assert!(found.is_ok(), "level {}: the pickup at {} is out of reach", n + 1, p.x);
        }
    }
}

/// With all enemies moving, there must be a way to the flag that never costs a heart.
#[test]
fn every_level_can_be_finished_unhurt() {
    for (n, level) in LEVELS.iter().enumerate().filter(|(_, l)| l.theme != Theme::Lair) {
        let goal = level.summit.map_or((level.width, 193.), |(x, y)| (x + 60., y - 17.));
        let mut game = Game::new(n, 0, Gear::default());
        // The ant nest winds back and forth: follow it from shaft to shaft.
        let way: &[(f32, f32)] = if level.theme == Theme::Cave { &[(845., -27.), (845., 83.), (80., 83.), (80., 193.)] } else { &[] };
        for &(x, y) in way {
            let near = |g: &Game| (g.p.x - x).abs() < 25. && (g.p.y - y).abs() < 4.;
            game = search(game, false, toward(x, y), near, |g| g.hearts == HEARTS)
                .unwrap_or_else(|_| panic!("level {}: no safe way to {x},{y}", n + 1));
        }
        let found = search(game, false, toward(goal.0, goal.1), |g| g.phase == Phase::Cleared, |g| g.hearts == HEARTS);
        assert!(found.is_ok(), "level {}: no safe way to the flag, best {:?}", n + 1, found.err());
    }
}

/// The spider must be beatable even by a player who brought no gear.
#[test]
fn the_boss_can_be_beaten() {
    let boss = STAGES - 1;
    for gear in [Gear::default(), Gear { shield: SHIELD, heavy: true, nectar: true }] {
        let start = Game::new(boss, 0, gear);
        let score = |g: &Game| {
            let health = g.boss.as_ref().map_or(0, |b| b.health) as i64;
            (g.hearts as i64 - health) * 1000 + g.stones.min(5) as i64 * 100 - if g.stones == 0 { (g.p.x as i64 - 300).abs() } else { 0 }
        };
        let found = search(start, true, score, |g| g.phase == Phase::Cleared, |_| true);
        assert!(found.is_ok(), "the boss cannot be beaten, best {:?}", found.err());
    }
}

#[test]
fn gear_is_carried_and_protects() {
    let mut game = Game::new(2, 0, Gear { shield: 2, ..Gear::default() });
    game.phase = Phase::Cleared;
    game.step(Input { start: true, ..Input::default() });
    assert!(game.level == 3 && game.gear.shield == 2);
    game.hurt();
    assert!(game.hearts == HEARTS && game.gear.shield == 1);
    let mut strong = Boss::new(true);
    strong.hit(2);
    assert_eq!(strong.health, boss::HEALTH - 3);
}

#[test]
fn web_holds_the_hero_fast() {
    let mut game = Game::new(STAGES - 1, 0, Gear::default());
    for _ in 0..60 {
        game.step(Input::default());
    }
    game.stuck = 60;
    let x = game.p.x;
    game.step(Input { right: true, jump: true, ..Input::default() });
    assert!(game.p.x - x < 1. && game.ground);
}

#[test]
fn stones_stomps_and_stars_beat_enemies() {
    let level = &LEVELS[1];
    let e = enemies::state(&level.enemies[0], 0.).body;
    let mut game = Game::new(1, 0, Gear::default());
    game.p = R { x: e.x - 60., y: GROUND - 17., w: 12., h: 17. };
    game.stones = 1;
    game.step(Input { throw: true, ..Input::default() });
    for _ in 0..40 {
        game.step(Input::default());
    }
    assert!(game.dead[0] && game.stones == 0, "the stone misses");

    let mut game = Game::new(1, 0, Gear::default());
    game.p = R { x: e.x, y: e.y - 24., w: 12., h: 17. };
    game.vy = 100.;
    for _ in 0..6 {
        game.step(Input::default());
    }
    assert!(game.dead[0] && game.hearts == HEARTS, "jumping on it does not work");

    let mut game = Game::new(1, 0, Gear::default());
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
    let mut game = Game::new(1, 70, Gear::default());
    game.hearts = 1;
    game.p.y = H as f32 + 40.;
    game.step(Input::default());
    assert!(game.phase == Phase::Over);
    assert!(game.step(Input { start: true, ..Input::default() }));
    assert!(game.level == 1 && game.score == 70 && game.hearts == HEARTS);
    game.phase = Phase::Cleared;
    assert!(game.step(Input { start: true, ..Input::default() }));
    assert!(game.level == 2 && game.score == 70);
    let mut game = Game::new(STAGES - 1, 500, Gear::default());
    game.phase = Phase::Cleared;
    game.step(Input { start: true, ..Input::default() });
    assert!(game.level == 0 && game.score == 0);
}

/// Every secret area can be found, and leaving it leads on to the flag.
#[test]
fn every_secret_leads_in_and_back() {
    let mut areas = 0;
    for (n, level) in LEVELS.iter().enumerate().take(STAGES) {
        for gate in level.portals {
            areas += 1;
            let start = Game::new(n, 70, Gear::default());
            let (x, y) = (gate.area.x + gate.area.w / 2., gate.area.y.max(-10.));
            let mut inside = search_down(start, x, y, gate.to).unwrap_or_else(|| panic!("stage {}: no way in", n + 1));
            assert!(inside.level == gate.to && inside.score >= 70);
            inside.gear.shield = 2;
            inside.stones = 4;
            inside.come_back();
            assert!(inside.level == n && inside.gear.shield == 2 && inside.stones == 4 && inside.p.x == gate.back);
            for _ in 0..90 {
                inside.step(Input::default());
            }
            assert!(inside.level == n && inside.ground, "stage {}: nothing to stand on after coming back", n + 1);
            let found = search(inside, false, toward(level.width, 193.), |g| g.phase == Phase::Cleared, |g| g.hearts > 0);
            assert!(found.is_ok(), "stage {}: the flag is out of reach after coming back", n + 1);
        }
    }
    assert_eq!(areas, LEVELS.len() - STAGES);
}

/// Reaches a way in and, where it needs it, presses Down.
fn search_down(start: Game, x: f32, y: f32, to: usize) -> Option<Game> {
    let here = start.level;
    let gate = start.data().portals.iter().find(|g| g.to == to)?;
    let try_down = |g: &Game| {
        let mut next = g.clone();
        next.step(Input { down: true, ..Input::default() });
        next.level == to
    };
    let found = search(start, false, toward(x, y - 17.), |g| g.level == to || (g.level == here && gate.press && try_down(g)), |g| g.hearts == HEARTS).ok()?;
    let mut inside = found;
    if inside.level == here {
        inside.step(Input { down: true, ..Input::default() });
    }
    Some(inside)
}

#[test]
fn gusts_blow_the_hero_off_a_cloud_but_not_along_the_ground() {
    let sky = LEVELS.iter().position(|l| l.windy).unwrap();
    let calm = 0;
    let gust = WIND - 30;
    assert!(wind(calm).is_none() && matches!(wind(gust), Some((_, false))));
    let drift = |ticks: u32, y: f32| {
        let mut game = Game::new(sky, 0, Gear::default());
        game.dead.fill(true);
        (game.p.x, game.p.y, game.ticks) = (500., y, ticks);
        for _ in 0..20 {
            game.step(Input::default());
        }
        game.p.x - 500.
    };
    assert_eq!(drift(gust, GROUND - 17.), 0.);
    assert_eq!(drift(calm, -17.), 0.);
    assert!(drift(gust, -17.) > 12.);
}

#[test]
fn mosquitoes_strike_both_ways() {
    let strikes: Vec<bool> = LEVELS.iter().flat_map(|l| l.enemies).filter(|e| e.kind == Kind::Mosquito).map(|e| {
        let places: Vec<f32> = (0..280).map(|n| enemies::state(e, n as f32 / 100.).body.y + 9.).collect();
        assert!(places.iter().any(|y| (y - e.y).abs() < 1.) && places.iter().any(|y| (y - e.to).abs() < 1.));
        e.y > e.to
    }).collect();
    assert!(strikes.contains(&true) && strikes.contains(&false));
}

/// The top gallery of the nest reaches as far right as the flag, without being it.
#[test]
fn only_the_bottom_of_the_nest_leads_out() {
    let nest = LEVELS.iter().position(|l| l.theme == Theme::Cave).unwrap();
    let mut game = Game::new(nest, 0, Gear::default());
    (game.p.x, game.p.y) = (900., -27.);
    game.step(Input::default());
    assert!(game.phase == Phase::Playing);
}
