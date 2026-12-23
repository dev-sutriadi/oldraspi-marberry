//! Small X11 window that shows a 0x00RRGGBB framebuffer.
//!
//! The Raspberry Pi image runs X at 16-bit colour, so pixels are converted to
//! the format of the screen. Only rows that changed since the last frame are sent.
use std::error::Error;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::properties::WmSizeHints;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const KEY_LEFT: [u32; 2] = [0xff51, 'a' as u32];
const KEY_RIGHT: [u32; 2] = [0xff53, 'd' as u32];
const KEY_JUMP: [u32; 3] = [0xff52, 'w' as u32, ' ' as u32];
const KEY_ESCAPE: [u32; 1] = [0xff1b];

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
}

/// Converts 0x00RRGGBB to the pixel layout given by the masks of the visual.
#[derive(Clone, Copy)]
pub struct PixelFormat {
    red: u32,
    green: u32,
    blue: u32,
    bytes: usize,
}

impl PixelFormat {
    pub fn new(red: u32, green: u32, blue: u32, bytes: usize) -> Self {
        Self { red, green, blue, bytes }
    }

    pub fn convert(&self, c: u32) -> u32 {
        let channel = |v: u32, mask: u32| {
            let bits = mask.count_ones().min(8);
            ((v & 0xff) >> (8 - bits)) << (mask.trailing_zeros() & 31)
        };
        channel(c >> 16, self.red) | channel(c >> 8, self.green) | channel(c, self.blue)
    }
}

pub struct Screen {
    conn: RustConnection,
    win: Window,
    gc: Gcontext,
    wm_delete: Atom,
    depth: u8,
    format: PixelFormat,
    scale: usize,
    width: usize,
    height: usize,
    previous: Vec<u32>,
    redraw: bool,
    focused: bool,
    left: Vec<u8>,
    right: Vec<u8>,
    jump: Vec<u8>,
    escape: Vec<u8>,
}

impl Screen {
    pub fn open(title: &str, width: usize, height: usize) -> Result<Self, Box<dyn Error>> {
        let (conn, number) = x11rb::connect(None)?;
        let setup = conn.setup();
        let screen = &setup.roots[number];
        let (depth, root, visual_id) = (screen.root_depth, screen.root, screen.root_visual);
        let bpp = setup
            .pixmap_formats
            .iter()
            .find(|f| f.depth == depth)
            .map_or(0, |f| f.bits_per_pixel);
        let visual = screen
            .allowed_depths
            .iter()
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual_id == visual_id)
            .filter(|v| v.class == VisualClass::TRUE_COLOR);
        let format = match visual {
            Some(v) if (bpp == 16 || bpp == 32) && setup.image_byte_order == ImageOrder::LSB_FIRST => {
                PixelFormat::new(v.red_mask, v.green_mask, v.blue_mask, bpp as usize / 8)
            }
            _ => return Err(format!("unsupported screen format: depth {depth}, {bpp} bpp").into()),
        };
        // 2x when it fits together with a title bar and a task bar.
        let fits = screen.width_in_pixels as usize >= width * 2
            && screen.height_in_pixels as usize >= height * 2 + 60;
        let scale = if fits { 2 } else { 1 };
        let (w, h) = ((width * scale) as u16, (height * scale) as u16);

        let (win, gc) = (conn.generate_id()?, conn.generate_id()?);
        conn.create_window(
            depth, win, root, 0, 0, w, h, 0, WindowClass::INPUT_OUTPUT, visual_id,
            &CreateWindowAux::new()
                .event_mask(EventMask::EXPOSURE | EventMask::KEY_PRESS | EventMask::FOCUS_CHANGE),
        )?;
        conn.create_gc(gc, win, &CreateGCAux::new().graphics_exposures(0))?;
        let atom = |name: &[u8]| -> Result<Atom, Box<dyn Error>> {
            Ok(conn.intern_atom(false, name)?.reply()?.atom)
        };
        let (wm_protocols, wm_delete) = (atom(b"WM_PROTOCOLS")?, atom(b"WM_DELETE_WINDOW")?);
        conn.change_property32(PropMode::REPLACE, win, wm_protocols, AtomEnum::ATOM, &[wm_delete])?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, title.as_bytes())?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"rmberry\0Rmberry\0")?;
        let mut hints = WmSizeHints::new();
        hints.min_size = Some((w as i32, h as i32));
        hints.max_size = hints.min_size;
        hints.set_normal_hints(&conn, win)?;

        let (first, last) = (setup.min_keycode, setup.max_keycode);
        let map = conn.get_keyboard_mapping(first, last - first + 1)?.reply()?;
        let per = (map.keysyms_per_keycode as usize).max(1);
        let codes = |wanted: &[u32]| -> Vec<u8> {
            (first..=last)
                .zip(map.keysyms.chunks(per))
                .filter(|(_, syms)| wanted.contains(&syms[0]))
                .map(|(code, _)| code)
                .collect()
        };
        let (left, right, jump, escape) =
            (codes(&KEY_LEFT), codes(&KEY_RIGHT), codes(&KEY_JUMP), codes(&KEY_ESCAPE));

        conn.map_window(win)?;
        conn.flush()?;
        Ok(Self {
            win, gc, wm_delete, depth, format, scale, width, height,
            previous: vec![0; width * height],
            redraw: true,
            focused: false,
            left, right, jump, escape,
            conn,
        })
    }

    /// Returns the keys held now, or `None` when the player quits. The round trip
    /// also keeps the game from queueing frames faster than the X server draws them.
    pub fn poll(&mut self) -> Result<Option<Input>, Box<dyn Error>> {
        let keys = self.conn.query_keymap()?.reply()?.keys;
        let mut tapped = false;
        while let Some(event) = self.conn.poll_for_event()? {
            match event {
                Event::Expose(_) => self.redraw = true,
                Event::FocusIn(_) => self.focused = true,
                Event::FocusOut(_) => self.focused = false,
                Event::KeyPress(e) if self.escape.contains(&e.detail) => return Ok(None),
                // A tap can be shorter than one frame.
                Event::KeyPress(e) => tapped |= self.jump.contains(&e.detail),
                Event::ClientMessage(e) if e.data.as_data32()[0] == self.wm_delete => return Ok(None),
                _ => {}
            }
        }
        let held = |codes: &[u8]| {
            self.focused && codes.iter().any(|&c| keys[c as usize / 8] & (1 << (c % 8)) != 0)
        };
        Ok(Some(Input {
            left: held(&self.left),
            right: held(&self.right),
            jump: tapped || held(&self.jump),
        }))
    }

    pub fn present(&mut self, buffer: &[u32]) -> Result<(), Box<dyn Error>> {
        let w = self.width;
        let changed = |y: usize| self.redraw || buffer[y * w..][..w] != self.previous[y * w..][..w];
        let line = w * self.scale * self.format.bytes;
        // Stay below the request limit of the X server.
        let most = ((self.conn.maximum_request_bytes() - 64) / (line * self.scale)).clamp(1, self.height);
        let mut y = 0;
        while y < self.height {
            if !changed(y) {
                y += 1;
                continue;
            }
            let start = y;
            while y < self.height && y - start < most && changed(y) {
                y += 1;
            }
            let mut data = Vec::with_capacity((y - start) * line * self.scale);
            for row in buffer[start * w..y * w].chunks(w) {
                let from = data.len();
                for &c in row {
                    let pixel = self.format.convert(c).to_le_bytes();
                    for _ in 0..self.scale {
                        data.extend_from_slice(&pixel[..self.format.bytes]);
                    }
                }
                for _ in 1..self.scale {
                    data.extend_from_within(from..from + line);
                }
            }
            self.conn.put_image(
                ImageFormat::Z_PIXMAP, self.win, self.gc,
                (w * self.scale) as u16, ((y - start) * self.scale) as u16,
                0, (start * self.scale) as i16, 0, self.depth, &data,
            )?;
        }
        self.conn.flush()?;
        self.previous.copy_from_slice(buffer);
        self.redraw = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_rgb565() {
        let f = PixelFormat::new(0xf800, 0x07e0, 0x001f, 2);
        assert_eq!(f.convert(0xff0000), 0xf800);
        assert_eq!(f.convert(0x00ff00), 0x07e0);
        assert_eq!(f.convert(0x0000ff), 0x001f);
    }

    #[test]
    fn keeps_rgb888_and_drops_the_top_byte() {
        let f = PixelFormat::new(0xff0000, 0xff00, 0xff, 4);
        assert_eq!(f.convert(0xcc183545), 0x183545);
    }
}
