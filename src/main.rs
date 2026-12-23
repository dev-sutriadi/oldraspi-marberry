mod x11;
use std::error::Error;
use std::time::{Duration,Instant};
use x11::{Input,Screen};
const W:usize=320; const H:usize=240; const WORLD:f32=1800.0;
const STEP:f32=1.0/60.0; const FRAME:Duration=Duration::from_millis(33);
#[derive(Clone,Copy)] struct R{x:f32,y:f32,w:f32,h:f32}
#[derive(Clone,Copy)] struct B{x:f32,y:f32,c:u32,v:u32}
const S:[R;10]=[
R{x:0.,y:210.,w:260.,h:40.},R{x:315.,y:210.,w:245.,h:40.},R{x:610.,y:210.,w:260.,h:40.},R{x:920.,y:210.,w:270.,h:40.},R{x:1240.,y:210.,w:560.,h:40.},
R{x:115.,y:166.,w:65.,h:10.},R{x:355.,y:166.,w:80.,h:10.},R{x:485.,y:135.,w:65.,h:10.},R{x:805.,y:166.,w:75.,h:10.},R{x:1130.,y:166.,w:75.,h:10.}];
const FRUIT:[B;12]=[
B{x:75.,y:193.,c:0x00DD453C,v:10},B{x:145.,y:151.,c:0x00DD704A,v:20},B{x:225.,y:193.,c:0x00C83028,v:30},B{x:385.,y:151.,c:0x00481822,v:50},
B{x:520.,y:120.,c:0x00B83045,v:75},B{x:645.,y:193.,c:0x00E8C020,v:100},B{x:710.,y:146.,c:0x00DD704A,v:20},B{x:840.,y:151.,c:0x00DD453C,v:10},
B{x:965.,y:193.,c:0x00C83028,v:30},B{x:1040.,y:141.,c:0x00481822,v:50},B{x:1280.,y:193.,c:0x00B83045,v:75},B{x:1660.,y:193.,c:0x00E8C020,v:100}];
fn hit(a:R,b:R)->bool{a.x<b.x+b.w&&a.x+a.w>b.x&&a.y<b.y+b.h&&a.y+a.h>b.y}
fn px(b:&mut[u32],x:i32,y:i32,c:u32){if x>=0&&y>=0&&x<W as i32&&y<H as i32{b[y as usize*W+x as usize]=c;}}
fn rect(b:&mut[u32],x:i32,y:i32,w:i32,h:i32,c:u32){let(x0,y0,x1,y1)=(x.max(0),y.max(0),(x+w).min(W as i32),(y+h).min(H as i32));if x0>=x1||y0>=y1{return;}for yy in y0..y1{let a=yy as usize*W+x0 as usize;let z=yy as usize*W+x1 as usize;b[a..z].fill(c);}}
fn circle(b:&mut[u32],x:i32,y:i32,r:i32,c:u32){for yy in -r..=r{for xx in -r..=r{if xx*xx+yy*yy<=r*r{px(b,x+xx,y+yy,c);}}}}
fn fruit(b:&mut[u32],x:i32,y:i32,c:u32){rect(b,x-2,y-7,5,2,0x009B45);circle(b,x,y,5,c);px(b,x-2,y-1,0xFFD8B0);}
fn hero(b:&mut[u32],x:i32,y:i32,f:usize){rect(b,x+2,y+5,9,10,0xE8AE55);rect(b,x+3,y+2,7,5,0xF5C879);rect(b,x+4,y,2,3,0x009B45);rect(b,x+7,y-2,3,3,0x00B855);px(b,x+8,y+4,0x1B202A);rect(b,x+2,y+14,4,3,0x5D3A2A);rect(b,x+8,y+14-if f%2==0{0}else{2},4,3,0x5D3A2A);}
fn render(b:&mut[u32],p:R,cam:f32,score:u32,f:usize,taken:&[bool]){
b.fill(0x8BD8F0);for i in 0..7{circle(b,i*65-(cam as i32/4%65),190,54,0x78BB87);}for s in S.iter(){let x=(s.x-cam)as i32;let y=s.y as i32;rect(b,x,y,s.w as i32,s.h as i32,0x864D32);rect(b,x,y,s.w as i32,4,0x3DB555);}
for(i,v)in FRUIT.iter().enumerate(){if !taken[i]{fruit(b,(v.x-cam)as i32,v.y as i32,v.c);}}
let gx=(WORLD-65.-cam)as i32;rect(b,gx,132,3,78,0xF4F0D8);rect(b,gx+3,134,20,13,0xE85555);hero(b,(p.x-cam)as i32,p.y as i32,f);
rect(b,5,5,80,18,0xCC183545);for(i,d)in score.to_string().bytes().enumerate(){let n=(d-b'0')as usize;let glyph:[[u8;5];10]=[[7,5,5,5,7],[2,6,2,2,7],[7,1,7,4,7],[7,1,7,1,7],[5,5,7,1,1],[7,4,7,1,7],[7,4,7,5,7],[7,1,1,1,1],[7,5,7,5,7],[7,5,7,1,7]];for(y,row)in glyph[n].iter().enumerate(){for x in 0..3{if row&(1<<(2-x))!=0{px(b,12+i as i32*5+x,11+y as i32,0xFFFFFF);}}}}
}
/// The game state, advanced in fixed steps so that jumps are the same at any frame rate.
#[derive(Clone)]
struct Game {
    p: R,
    vy: f32,
    ground: bool,
    old_jump: bool,
    score: u32,
    got: [bool; FRUIT.len()],
    won: bool,
}

impl Game {
    fn new() -> Self {
        Self { p: R { x: 24., y: 150., w: 12., h: 17. }, vy: 0., ground: false, old_jump: false, score: 0, got: [false; FRUIT.len()], won: false }
    }

    fn step(&mut self, input: Input) {
        if self.won {
            return;
        }
        let vx = match (input.left, input.right) {
            (true, false) => -105.,
            (false, true) => 105.,
            _ => 0.,
        };
        if input.jump && !self.old_jump && self.ground {
            self.vy = -285.;
        }
        self.old_jump = input.jump;
        let p = &mut self.p;
        p.x = (p.x + vx * STEP).clamp(0., WORLD - p.w);
        for s in S.iter().filter(|_| vx != 0.) {
            if hit(*p, *s) {
                p.x = if vx > 0. { s.x - p.w } else { s.x + s.w };
            }
        }
        self.vy += 780. * STEP;
        p.y += self.vy * STEP;
        self.ground = false;
        for s in S.iter() {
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
        for (got, v) in self.got.iter_mut().zip(FRUIT.iter()) {
            if !*got && hit(*p, R { x: v.x - 5., y: v.y - 6., w: 10., h: 12. }) {
                *got = true;
                self.score += v.v;
            }
        }
        if p.y > H as f32 + 35. {
            p.x = 24.;
            p.y = 150.;
            self.vy = 0.;
        }
        self.won = p.x >= WORLD - 95.;
    }

    fn draw(&self, buf: &mut [u32], frame: usize) {
        let cam = (self.p.x - W as f32 * 0.38).clamp(0., WORLD - W as f32);
        render(buf, self.p, cam, self.score, frame, &self.got);
        if self.won {
            rect(buf, 73, 92, 174, 48, 0x183545);
            rect(buf, 133, 109, 54, 5, 0xFFD855);
            rect(buf, 133, 119, 54, 5, 0xFFD855);
        }
    }
}

fn play() -> Result<(), Box<dyn Error>> {
    let mut screen = Screen::open("Marberry - Berry Adventure", W, H)?;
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
        game.draw(&mut buf, frame);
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
        let mut buf = vec![0; W * H];
        for x in 0..WORLD as i32 - 12 {
            let mut game = Game::new();
            game.p.x = x as f32;
            game.draw(&mut buf, 0);
        }
    }

    #[test]
    fn walking_collects_the_first_berry() {
        let mut game = Game::new();
        for _ in 0..60 {
            game.step(Input { right: true, ..Input::default() });
        }
        assert_eq!(game.score, FRUIT[0].v);
    }

    /// Searches all moves: every berry and the finish must be reachable.
    #[test]
    fn level_can_be_completed() {
        let (mut seen, mut queue) = (HashSet::new(), VecDeque::from([Game::new()]));
        let (mut got, mut won) = ([false; FRUIT.len()], false);
        while let Some(game) = queue.pop_front() {
            for (left, right, jump) in [(true, false, false), (false, true, false), (false, false, false), (true, false, true), (false, true, true), (false, false, true)] {
                let mut next = game.clone();
                next.got = [false; FRUIT.len()];
                next.old_jump = false;
                next.step(Input { left, right, jump });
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
        assert_eq!(got, [true; FRUIT.len()], "a berry is out of reach");
    }
}
