mod art;
mod boss;
mod enemies;
mod game;
mod levels;
mod ruztpi;
mod x11;

use art::Scenery;
use game::{Game, Gear, STEP};
use std::error::Error;
use std::time::{Duration, Instant};
use x11::Screen;

const W: usize = 320;
const H: usize = 240;
const FRAME: Duration = Duration::from_millis(33);

/// `--level N` starts at level N.
fn first_level() -> usize {
    let mut args = std::env::args().skip_while(|a| a != "--level").skip(1);
    let n = args.next().and_then(|a| a.parse::<usize>().ok()).unwrap_or(1);
    n.clamp(1, levels::LEVELS.len()) - 1
}

fn play() -> Result<(), Box<dyn Error>> {
    let fullscreen = std::env::args().any(|a| a == "--fullscreen");
    let mut screen = Screen::open("Ruztpi Marberry - Berry Adventure", W, H, fullscreen)?;
    let mut buf = vec![0u32; W * H];
    let mut game = Game::new(first_level(), 0, Gear::default());
    let mut scenery = Scenery::of(game.data());
    let (mut last, mut pending) = (Instant::now(), 0f32);
    for frame in 0usize.. {
        let started = Instant::now();
        let Some(input) = screen.poll()? else { break };
        pending = (pending + started.duration_since(last).as_secs_f32()).min(0.25);
        last = started;
        while pending >= STEP {
            if game.step(input) {
                scenery = Scenery::of(game.data());
            }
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
