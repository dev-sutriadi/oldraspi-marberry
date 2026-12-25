//! Small X11 window that shows a 0x00RRGGBB framebuffer.
//!
//! The Raspberry Pi image runs X at 16-bit colour, so pixels are converted to
//! the format of the screen. Only rows that changed since the last frame are sent,
//! at 1x: the X server enlarges them (RENDER), which keeps full screen affordable.
use std::error::Error;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::properties::WmSizeHints;
use x11rb::protocol::render::{self, ConnectionExt as _, PictOp, Picture, Transform};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const KEY_LEFT: [u32; 2] = [0xff51, 'a' as u32];
const KEY_RIGHT: [u32; 2] = [0xff53, 'd' as u32];
const KEY_JUMP: [u32; 3] = [0xff52, 'w' as u32, ' ' as u32];
const KEY_ENTER: [u32; 2] = [0xff0d, 0xff8d];
const KEY_DOWN: [u32; 2] = [0xff54, 's' as u32];
const KEY_THROW: [u32; 4] = ['x' as u32, 'j' as u32, 0xffe3, 0xffe4]; // X, J, Ctrl
const KEY_ESCAPE: [u32; 1] = [0xff1b];
const KEY_FULLSCREEN: [u32; 2] = [0xffc8, 'f' as u32]; // F11, F

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub down: bool,
    pub throw: bool,
    pub start: bool,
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
    root: Window,
    win: Window,
    gc: Gcontext,
    /// The frame at 1x, and the same frame and the window as RENDER pictures.
    pixmap: Pixmap,
    frame: Picture,
    target: Picture,
    wm_delete: Atom,
    wm_state: Atom,
    state_fullscreen: Atom,
    hidden_cursor: Cursor,
    depth: u8,
    format: PixelFormat,
    width: usize,
    height: usize,
    window: (u16, u16),
    previous: Vec<u32>,
    /// Set when the window lost its contents.
    redraw: bool,
    resized: bool,
    fullscreen: bool,
    focused: bool,
    left: Vec<u8>,
    right: Vec<u8>,
    jump: Vec<u8>,
    enter: Vec<u8>,
    throw: Vec<u8>,
    down: Vec<u8>,
    escape: Vec<u8>,
    toggle: Vec<u8>,
}

/// The largest whole scale at which the frame fits in the window.
fn scale_for(window: (u16, u16), width: usize, height: usize) -> usize {
    (window.0 as usize / width).min(window.1 as usize / height).max(1)
}

impl Screen {
    pub fn open(title: &str, width: usize, height: usize, fullscreen: bool) -> Result<Self, Box<dyn Error>> {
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
        if conn.extension_information(render::X11_EXTENSION_NAME)?.is_none() {
            return Err("the X server has no RENDER extension".into());
        }
        conn.render_query_version(0, 11)?.reply()?;
        let picture_format = conn
            .render_query_pict_formats()?
            .reply()?
            .screens
            .iter()
            .flat_map(|s| &s.depths)
            .flat_map(|d| &d.visuals)
            .find(|v| v.visual == visual_id)
            .map(|v| v.format)
            .ok_or("the X server cannot scale this screen format")?;

        // 2x when it fits together with a title bar and a task bar.
        let fits = screen.width_in_pixels as usize >= width * 2
            && screen.height_in_pixels as usize >= height * 2 + 60;
        let scale = if fits { 2 } else { 1 };
        let window = ((width * scale) as u16, (height * scale) as u16);

        let (win, gc, pixmap) = (conn.generate_id()?, conn.generate_id()?, conn.generate_id()?);
        conn.create_window(
            depth, win, root, 0, 0, window.0, window.1, 0, WindowClass::INPUT_OUTPUT, visual_id,
            &CreateWindowAux::new().background_pixel(screen.black_pixel).event_mask(
                EventMask::EXPOSURE | EventMask::KEY_PRESS | EventMask::FOCUS_CHANGE | EventMask::STRUCTURE_NOTIFY,
            ),
        )?;
        conn.create_pixmap(depth, pixmap, win, width as u16, height as u16)?;
        conn.create_gc(gc, pixmap, &CreateGCAux::new().graphics_exposures(0))?;
        let (frame, target) = (conn.generate_id()?, conn.generate_id()?);
        conn.render_create_picture(frame, pixmap, picture_format, &Default::default())?;
        conn.render_create_picture(target, win, picture_format, &Default::default())?;
        conn.render_set_picture_filter(frame, b"nearest", &[])?;

        // An empty mask makes the mouse pointer invisible.
        let (blank, hidden_cursor) = (conn.generate_id()?, conn.generate_id()?);
        conn.create_pixmap(1, blank, win, 1, 1)?;
        let blank_gc = conn.generate_id()?;
        conn.create_gc(blank_gc, blank, &CreateGCAux::new().foreground(0))?;
        conn.poly_fill_rectangle(blank, blank_gc, &[Rectangle { x: 0, y: 0, width: 1, height: 1 }])?;
        conn.create_cursor(hidden_cursor, blank, blank, 0, 0, 0, 0, 0, 0, 0, 0)?;

        let atom = |name: &[u8]| -> Result<Atom, Box<dyn Error>> {
            Ok(conn.intern_atom(false, name)?.reply()?.atom)
        };
        let (wm_protocols, wm_delete) = (atom(b"WM_PROTOCOLS")?, atom(b"WM_DELETE_WINDOW")?);
        let (wm_state, state_fullscreen) = (atom(b"_NET_WM_STATE")?, atom(b"_NET_WM_STATE_FULLSCREEN")?);
        conn.change_property32(PropMode::REPLACE, win, wm_protocols, AtomEnum::ATOM, &[wm_delete])?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, title.as_bytes())?;
        conn.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"rmberry\0Rmberry\0")?;
        let net_wm_icon = conn.intern_atom(false, b"_NET_WM_ICON")?.reply()?.atom;
        conn.change_property32(PropMode::REPLACE, win, net_wm_icon, AtomEnum::CARDINAL, &crate::ruztpi::net_wm_icon())?;
        let mut hints = WmSizeHints::new();
        hints.min_size = Some((width as i32, height as i32));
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

        let mut this = Self {
            left: codes(&KEY_LEFT),
            right: codes(&KEY_RIGHT),
            jump: codes(&KEY_JUMP),
            enter: codes(&KEY_ENTER),
            throw: codes(&KEY_THROW),
            down: codes(&KEY_DOWN),
            escape: codes(&KEY_ESCAPE),
            toggle: codes(&KEY_FULLSCREEN),
            root, win, gc, pixmap, frame, target, wm_delete, wm_state, state_fullscreen, hidden_cursor,
            depth, format, width, height, window,
            previous: vec![0; width * height],
            redraw: true,
            resized: true,
            fullscreen: false,
            focused: false,
            conn,
        };
        this.conn.map_window(win)?;
        if fullscreen {
            this.set_fullscreen(true)?;
        }
        this.conn.flush()?;
        Ok(this)
    }

    fn set_fullscreen(&mut self, on: bool) -> Result<(), Box<dyn Error>> {
        let message = ClientMessageEvent::new(32, self.win, self.wm_state, [on as u32, self.state_fullscreen, 0, 1, 0]);
        self.conn.send_event(
            false,
            self.root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            message,
        )?;
        let cursor = if on { self.hidden_cursor } else { x11rb::NONE };
        self.conn.change_window_attributes(self.win, &ChangeWindowAttributesAux::new().cursor(cursor))?;
        self.fullscreen = on;
        Ok(())
    }

    /// Returns the keys held now, or `None` when the player quits. The round trip
    /// also keeps the game from queueing frames faster than the X server draws them.
    pub fn poll(&mut self) -> Result<Option<Input>, Box<dyn Error>> {
        let keys = self.conn.query_keymap()?.reply()?.keys;
        let mut tapped = false;
        let mut thrown = false;
        let mut start = false;
        while let Some(event) = self.conn.poll_for_event()? {
            match event {
                Event::Expose(_) => self.redraw = true,
                Event::ConfigureNotify(e) if (e.width, e.height) != self.window => {
                    self.window = (e.width, e.height);
                    self.resized = true;
                }
                Event::FocusIn(_) => self.focused = true,
                Event::FocusOut(_) => self.focused = false,
                Event::KeyPress(e) => {
                    let alt = e.state.contains(KeyButMask::MOD1);
                    if self.escape.contains(&e.detail) {
                        if !self.fullscreen {
                            return Ok(None);
                        }
                        self.set_fullscreen(false)?;
                    } else if self.toggle.contains(&e.detail) || (alt && self.enter.contains(&e.detail)) {
                        self.set_fullscreen(!self.fullscreen)?;
                    }
                    // A tap can be shorter than one frame.
                    tapped |= self.jump.contains(&e.detail);
                    thrown |= self.throw.contains(&e.detail);
                    start |= !alt && self.enter.contains(&e.detail);
                }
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
            throw: thrown || held(&self.throw),
            down: held(&self.down),
            start,
        }))
    }

    pub fn present(&mut self, buffer: &[u32]) -> Result<(), Box<dyn Error>> {
        let (w, h) = (self.width, self.height);
        let scale = scale_for(self.window, w, h);
        if self.resized {
            let step = 65536 / scale as i32;
            self.conn.render_set_picture_transform(self.frame, Transform {
                matrix11: step, matrix12: 0, matrix13: 0,
                matrix21: 0, matrix22: step, matrix23: 0,
                matrix31: 0, matrix32: 0, matrix33: 65536,
            })?;
            self.conn.clear_area(false, self.win, 0, 0, 0, 0)?;
            self.redraw = true;
            self.resized = false;
        }
        let left = (self.window.0 as i32 - (w * scale) as i32) / 2;
        let top = (self.window.1 as i32 - (h * scale) as i32) / 2;
        let changed = |y: usize| self.redraw || buffer[y * w..][..w] != self.previous[y * w..][..w];
        let bytes = self.format.bytes;
        // Rows are padded to 32 bits, and a request has a size limit.
        let line = (w * bytes).next_multiple_of(4);
        let most = ((self.conn.maximum_request_bytes() - 64) / line).clamp(1, h);
        let mut y = 0;
        while y < h {
            if !changed(y) {
                y += 1;
                continue;
            }
            let start = y;
            while y < h && y - start < most && changed(y) {
                y += 1;
            }
            let mut data = Vec::with_capacity((y - start) * line);
            for row in buffer[start * w..y * w].chunks(w) {
                for &c in row {
                    data.extend_from_slice(&self.format.convert(c).to_le_bytes()[..bytes]);
                }
                data.resize(data.len().next_multiple_of(4), 0);
            }
            self.conn.put_image(
                ImageFormat::Z_PIXMAP, self.pixmap, self.gc,
                w as u16, (y - start) as u16, 0, start as i16, 0, self.depth, &data,
            )?;
            let from = (start * scale) as i32;
            self.conn.render_composite(
                PictOp::SRC, self.frame, x11rb::NONE, self.target,
                0, from as i16, 0, 0, left as i16, (top + from) as i16,
                (w * scale) as u16, ((y - start) * scale) as u16,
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

    #[test]
    fn scales_to_the_window() {
        assert_eq!(scale_for((640, 480), 320, 240), 2);
        assert_eq!(scale_for((1920, 1080), 320, 240), 4);
        assert_eq!(scale_for((300, 200), 320, 240), 1);
    }
}
