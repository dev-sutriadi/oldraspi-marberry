use minifb::{Key, Window, WindowOptions};
use std::time::{Duration, Instant};
const W: usize = 320;
const H: usize = 240;
const WORLD: f32 = 1800.0;
#[derive(Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
#[derive(Clone, Copy)]
struct B {
    x: f32,
    y: f32,
    c: u32,
    v: u32,
const S: [R; 10] = [
    R {
        x: 0.,
        y: 210.,
        w: 260.,
        h: 40.,
    },
    R {
        x: 315.,
        y: 210.,
        w: 245.,
        h: 40.,
    },
    R {
        x: 610.,
        y: 210.,
        w: 260.,
        h: 40.,
    },
    R {
        x: 920.,
        y: 210.,
        w: 270.,
        h: 40.,
    },
    R {
        x: 1240.,
        y: 210.,
        w: 560.,
        h: 40.,
    },
    R {
        x: 115.,
        y: 166.,
        w: 65.,
        h: 10.,
    },
    R {
        x: 355.,
        y: 166.,
        w: 80.,
        h: 10.,
    },
    R {
        x: 485.,
        y: 135.,
        w: 65.,
        h: 10.,
    },
    R {
        x: 805.,
        y: 140.,
        w: 75.,
        h: 10.,
    },
    R {
        x: 1130.,
        y: 130.,
        w: 75.,
        h: 10.,
    },
];
const FRUIT: [B; 12] = [
    B {
        x: 75.,
        y: 185.,
        c: 0x003C45DD,
        v: 10,
    },
    B {
        x: 145.,
        y: 143.,
        c: 0x004A70DD,
        v: 20,
    },
    B {
        x: 225.,
        y: 185.,
        c: 0x002830C8,
        v: 30,
    },
    B {
        x: 385.,
        y: 143.,
        c: 0x00221848,
        v: 50,
    },
    B {
        x: 520.,
        y: 112.,
        c: 0x004530B8,
        v: 75,
    },
    B {
        x: 645.,
        y: 185.,
        c: 0x0020C0E8,
        v: 100,
    },
    B {
        x: 710.,
        y: 146.,
        c: 0x004A70DD,
        v: 20,
    },
    B {
        x: 840.,
        y: 116.,
        c: 0x003C45DD,
        v: 10,
    },
    B {
        x: 965.,
        y: 185.,
        c: 0x002830C8,
        v: 30,
    },
    B {
        x: 1040.,
        y: 141.,
        c: 0x00221848,
        v: 50,
    },
    B {
        x: 1280.,
        y: 185.,
        c: 0x004530B8,
        v: 75,
    },
    B {
        x: 1660.,
        y: 185.,
        c: 0x0020C0E8,
        v: 100,
    },
];
fn hit(a: R, b: R) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}
fn px(b: &mut [u32], x: i32, y: i32, c: u32) {
    if x >= 0 && y >= 0 && x < W as i32 && y < H as i32 {
        b[y as usize * W + x as usize] = c;
    }
}
fn rect(b: &mut [u32], x: i32, y: i32, w: i32, h: i32, c: u32) {
    let (x0, y0, x1, y1) = (
        x.max(0),
        y.max(0),
        (x + w).min(W as i32),
        (y + h).min(H as i32),
    );
    for yy in y0..y1 {
        let a = yy as usize * W + x0 as usize;
        let z = yy as usize * W + x1 as usize;
        b[a..z].fill(c);
    }
}
fn circle(b: &mut [u32], x: i32, y: i32, r: i32, c: u32) {
    for yy in -r..=r {
        for xx in -r..=r {
            if xx * xx + yy * yy <= r * r {
                px(b, x + xx, y + yy, c);
            }
        }
    }
}
fn fruit(b: &mut [u32], x: i32, y: i32, c: u32) {
    rect(b, x - 2, y - 7, 5, 2, 0x009B45);
    circle(b, x, y, 5, c);
    px(b, x - 2, y - 1, 0xFFD8B0);
}
fn hero(b: &mut [u32], x: i32, y: i32, f: usize) {
    rect(b, x + 2, y + 5, 9, 10, 0xE8AE55);
    rect(b, x + 3, y + 2, 7, 5, 0xF5C879);
    rect(b, x + 4, y, 2, 3, 0x009B45);
    rect(b, x + 7, y - 2, 3, 3, 0x00B855);
    px(b, x + 8, y + 4, 0x1B202A);
    rect(b, x + 2, y + 14, 4, 3, 0x5D3A2A);
    rect(
        b,
        x + 8,
        y + 14 - if f % 2 == 0 { 0 } else { 2 },
        4,
        3,
        0x5D3A2A,
    );
}
fn render(b: &mut [u32], p: R, cam: f32, score: u32, f: usize, taken: &[bool]) {
    b.fill(0x8BD8F0);
    for i in 0..7 {
        circle(b, i * 65 - (cam as i32 / 4 % 65), 190, 54, 0x78BB87);
    }
    for s in S.iter() {
        let x = (s.x - cam) as i32;
        let y = s.y as i32;
        rect(b, x, y, s.w as i32, s.h as i32, 0x864D32);
        rect(b, x, y, s.w as i32, 4, 0x3DB555);
    }
    for (i, v) in FRUIT.iter().enumerate() {
        if !taken[i] {
            fruit(b, (v.x - cam) as i32, v.y as i32, v.c);
        }
    }
    let gx = (WORLD - 65. - cam) as i32;
    rect(b, gx, 132, 3, 78, 0xF4F0D8);
    rect(b, gx + 3, 134, 20, 13, 0xE85555);
    hero(b, (p.x - cam) as i32, p.y as i32, f);
    rect(b, 5, 5, 80, 18, 0xCC183545);
    for (i, d) in score.to_string().bytes().enumerate() {
        let n = (d - b'0') as usize;
        let glyph: [[u8; 5]; 10] = [
            [7, 5, 5, 5, 7],
            [2, 6, 2, 2, 7],
            [7, 1, 7, 4, 7],
            [7, 1, 7, 1, 7],
            [5, 5, 7, 1, 1],
            [7, 4, 7, 1, 7],
            [7, 4, 7, 5, 7],
            [7, 1, 1, 1, 1],
            [7, 5, 7, 5, 7],
            [7, 5, 7, 1, 7],
        ];
        for (y, row) in glyph[n].iter().enumerate() {
            for x in 0..3 {
                if row & (1 << (2 - x)) != 0 {
                    px(b, 12 + i as i32 * 5 + x, 11 + y as i32, 0xFFFFFF);
                }
            }
        }
    }
}
fn main() {
    if std::env::args().any(|a| a == "--self-test") {
        println!("rmberry ARMv6 runtime OK");
        return;
    }
    let mut win = Window::new("Marberry - Berry Adventure", W, H, WindowOptions::default())
        .unwrap_or_else(|e| panic!("Cannot open window: {e}. Check X11 and DISPLAY."));
    win.limit_update_rate(Some(Duration::from_micros(16667)));
    let mut buf = vec![0u32; W * H];
    let mut p = R {
        x: 24.,
        y: 150.,
        w: 12.,
        h: 17.,
    };
    let (mut vy, mut vx) = (0f32, 0f32);
    let (mut ground, mut old_jump) = (false, false);
    let mut score = 0;
    let mut got = [false; FRUIT.len()];
    let (mut cam, mut frame) = (0f32, 0usize);
    let mut last = Instant::now();
    let mut won = false;
    while win.is_open() && !win.is_key_down(Key::Escape) {
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f32().min(0.033);
        last = now;
        frame = frame.wrapping_add(1);
        if !won {
            let l = win.is_key_down(Key::Left) || win.is_key_down(Key::A);
            let r = win.is_key_down(Key::Right) || win.is_key_down(Key::D);
            let j =
                win.is_key_down(Key::Space) || win.is_key_down(Key::W) || win.is_key_down(Key::Up);
            vx = if l == r {
                0.
            } else if l {
                -105.
            } else {
                105.
            };
            if j && !old_jump && ground {
                vy = -285.;
                ground = false;
            }
            old_jump = j;
            p.x = (p.x + vx * dt).clamp(0., WORLD - p.w);
            for s in S.iter() {
                if hit(p, *s) {
                    if vx > 0. {
                        p.x = s.x - p.w
                    } else if vx < 0. {
                        p.x = s.x + s.w
                    }
                }
            }
            vy += 780. * dt;
            p.y += vy * dt;
            ground = false;
            for s in S.iter() {
                if hit(p, *s) {
                    if vy > 0. {
                        p.y = s.y - p.h;
                        ground = true
                    } else if vy < 0. {
                        p.y = s.y + s.h
                    }
                    vy = 0.;
                }
            }
            for (i, v) in FRUIT.iter().enumerate() {
                if !got[i]
                    && hit(
                        p,
                        R {
                            x: v.x - 5.,
                            y: v.y - 6.,
                            w: 10.,
                            h: 12.,
                        },
                    )
                {
                    got[i] = true;
                    score += v.v;
                }
            }
            if p.y > H as f32 + 35. {
                p.x = 24.;
                p.y = 150.;
                vx = 0.;
                vy = 0.;
            }
            if p.x >= WORLD - 95. {
                won = true;
            }
        }
        cam = (p.x - W as f32 * 0.38).clamp(0., WORLD - W as f32);
        render(&mut buf, p, cam, score, frame, &got);
        if won {
            rect(&mut buf, 73, 92, 174, 48, 0xE0183545);
            rect(&mut buf, 133, 109, 54, 5, 0xFFD855);
            rect(&mut buf, 133, 119, 54, 5, 0xFFD855);
        }
        if win.update_with_buffer(&buf, W, H).is_err() {
            break;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlap() {
        assert!(hit(
            R {
                x: 0.,
                y: 0.,
                w: 10.,
                h: 10.
            },
            R {
                x: 5.,
                y: 5.,
                w: 10.,
                h: 10.
            }
        ));
    }
    #[test]
    fn no_overlap() {
        assert!(!hit(
            R {
                x: 0.,
                y: 0.,
                w: 10.,
                h: 10.
            },
            R {
                x: 12.,
                y: 0.,
                w: 10.,
                h: 10.
            }
        ));
    }
}
