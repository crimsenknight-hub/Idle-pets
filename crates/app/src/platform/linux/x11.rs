use super::relay::{self, Heard, Report, Shared};
use super::tray::Tray;
use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::stage::{Failure, Frame, Stage};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xinput::{self, ConnectionExt as _, XIEventMask};
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

pub struct X11 {
    conn: RustConnection,
    root: Window,
    root_size: (u16, u16),
    window: Window,
    gc: Gcontext,
    size: (u16, u16),
    shown: bool,
    frames: u32,
    bytes: Vec<u8>,
    held: bool,
    pressed: bool,
    released: bool,
    has_wheel: bool,
    scroll: f32,
    scale: f64,
    relay: Option<Shared>,
    tray: Tray,
    orders: Receiver<Order>,
    yard: Window,
    yard_gc: Gcontext,
    yard_size: (u16, u16),
    yard_shown: bool,
    yard_at: (i32, i32),
    yard_pixels: Vec<u32>,
}

impl X11 {
    pub fn open() -> Result<X11, Failure> {
        let (conn, index) = x11rb::connect(None)?;
        let screen = &conn.setup().roots[index];
        let root = screen.root;
        let root_size = (screen.width_in_pixels, screen.height_in_pixels);
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| &d.visuals)
            .find(|v| v.class == VisualClass::TRUE_COLOR && v.red_mask == 0xFF_0000)
            .map(|v| v.visual_id)
            .ok_or("this X server has no transparent windows")?;
        let colormap = conn.generate_id()?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, root, visual)?;
        let window = conn.generate_id()?;
        conn.create_window(
            32,
            window,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .override_redirect(1)
                .colormap(colormap),
        )?;
        conn.change_property8(
            PropMode::REPLACE,
            window,
            AtomEnum::WM_CLASS,
            AtomEnum::STRING,
            b"pitterpat\0pitterpat\0",
        )?;
        conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, window, 0, 0, &[])?;
        let gc = conn.generate_id()?;
        conn.create_gc(gc, window, &CreateGCAux::new())?;
        let yard = conn.generate_id()?;
        conn.create_window(
            32,
            yard,
            root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_OUTPUT,
            visual,
            &CreateWindowAux::new()
                .background_pixel(0)
                .border_pixel(0)
                .override_redirect(1)
                .colormap(colormap),
        )?;
        conn.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, yard, 0, 0, &[])?;
        let yard_gc = conn.generate_id()?;
        conn.create_gc(yard_gc, yard, &CreateGCAux::new())?;
        let dpi: Option<f64> = x11rb::resource_manager::new_from_default(&conn)
            .ok()
            .and_then(|db| db.get_value::<f64>("Xft.dpi", "").ok().flatten());
        let has_wheel = raw_buttons_ignore_grabs(&conn);
        conn.sync()?;
        let (send, orders) = channel();
        Ok(X11 {
            conn,
            root,
            root_size,
            window,
            gc,
            size: (1, 1),
            shown: false,
            frames: 0,
            bytes: Vec::new(),
            held: false,
            pressed: false,
            released: false,
            has_wheel,
            scroll: 0.0,
            scale: dpi.map_or(1.0, |d| d / 96.0),
            relay: relay::listen(),
            tray: Tray::new(send),
            orders,
            yard,
            yard_gc,
            yard_size: (1, 1),
            yard_shown: false,
            yard_at: (0, 0),
            yard_pixels: Vec::new(),
        })
    }

    fn listen_to_wheel(&mut self, on: bool) {
        if self.has_wheel {
            let mask = if on { XIEventMask::RAW_BUTTON_PRESS } else { XIEventMask::default() };
            let events = xinput::EventMask { deviceid: xinput::Device::ALL_MASTER.into(), mask: vec![mask] };
            let _ = self.conn.xinput_xi_select_events(self.root, &[events]);
        }
        self.scroll = 0.0;
    }

    fn screens(&self) -> Result<Vec<Screen>, Failure> {
        let monitors = self.conn.randr_get_monitors(self.root, true)?.reply()?.monitors;
        Ok(monitors
            .iter()
            .map(|m| Screen {
                x: m.x.into(),
                y: m.y.into(),
                w: m.width.into(),
                h: m.height.into(),
                scale: self.scale,
                density: 1.0,
            })
            .collect())
    }

    fn whole(&self) -> Screen {
        Screen {
            x: 0.0,
            y: 0.0,
            w: self.root_size.0.into(),
            h: self.root_size.1.into(),
            scale: self.scale,
            density: 1.0,
        }
    }

    fn stretch(&self, report: Option<Report>) -> (f64, f64) {
        report
            .and_then(|r| r.stage)
            .map_or((1.0, 1.0), |(w, h)| (f64::from(self.root_size.0) / w, f64::from(self.root_size.1) / h))
    }

    fn heard(&self) -> Heard {
        self.relay.as_ref().and_then(|r| r.lock().ok().map(|r| r.clone())).unwrap_or_default()
    }
}

fn raw_buttons_ignore_grabs(conn: &RustConnection) -> bool {
    let version = conn.xinput_xi_query_version(2, 2).ok().and_then(|c| c.reply().ok());
    version.is_some_and(|v| (v.major_version, v.minor_version) >= (2, 1))
}

fn notches(button: u32) -> f32 {
    match button {
        4 => -1.0,
        5 => 1.0,
        _ => 0.0,
    }
}

impl Stage for X11 {
    fn desk(&mut self) -> Desk {
        if let Ok(Ok(g)) = self.conn.get_geometry(self.root).map(|c| c.reply()) {
            self.root_size = (g.width, g.height);
        }
        let mut screens = self.screens().unwrap_or_default();
        if screens.is_empty() {
            screens.push(self.whole());
        }
        Desk::new(screens)
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        let relayed = self.heard().pointer;
        let (at, down) = if let Some(r) = relayed {
            let (w, h) = self.stretch(relayed);
            ((r.x * w, r.y * h), r.pressed)
        } else {
            let p = self.conn.query_pointer(self.root).ok()?.reply().ok()?;
            ((p.root_x.into(), p.root_y.into()), p.mask.contains(KeyButMask::BUTTON1))
        };
        self.pressed |= down && !self.held;
        self.released |= self.held && !down;
        self.held = down;
        Some(at)
    }

    fn clicked(&mut self) -> bool {
        std::mem::take(&mut self.pressed)
    }

    fn released(&mut self) -> bool {
        std::mem::take(&mut self.released)
    }

    fn held(&self) -> bool {
        self.held
    }

    fn scrolled(&mut self) -> f32 {
        std::mem::take(&mut self.scroll)
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        let (w, h) = (f.canvas.width as u16, f.canvas.height as u16);
        self.bytes.clear();
        self.bytes.extend(f.canvas.pixels.iter().flat_map(|p| {
            let [r, g, b, a] = p.to_le_bytes();
            [b, g, r, a]
        }));
        let mut change = ConfigureWindowAux::new().x(f.left).y(f.top);
        if self.size != (w, h) {
            change = change.width(u32::from(w)).height(u32::from(h));
            self.size = (w, h);
        }
        self.frames = self.frames.wrapping_add(1);
        self.conn.configure_window(self.window, &change)?;
        let fresh = !self.shown;
        if fresh {
            self.conn.map_window(self.window)?;
            self.listen_to_wheel(true);
            self.shown = true;
        }
        if fresh {
            self.order_pet_over_yard()?;
        }
        let rows = (self.conn.maximum_request_bytes() - 64) / (usize::from(w) * 4);
        for (i, part) in self.bytes.chunks(rows.max(1) * usize::from(w) * 4).enumerate() {
            let lines = (part.len() / (usize::from(w) * 4)) as u16;
            self.conn.put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                w,
                lines,
                0,
                (i * rows) as i16,
                0,
                32,
                part,
            )?;
        }
        self.conn.flush()?;
        Ok(())
    }

    fn hide(&mut self) {
        let _ = self.conn.unmap_window(self.window);
        self.listen_to_wheel(false);
        let _ = self.conn.flush();
        self.shown = false;
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        self.tray.update(items, icon, side);
    }

    fn orders(&mut self) -> Vec<Order> {
        self.orders.try_iter().collect()
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        std::thread::sleep(time);
        while let Some(event) = self.conn.poll_for_event()? {
            if let Event::XinputRawButtonPress(e) = event {
                self.scroll += notches(e.detail);
            }
        }
        Ok(())
    }

    fn sound(&mut self, wav: Vec<u8>) {
        super::play(wav);
    }

    fn show_yard(
        &mut self,
        pixels: &[u32],
        width: usize,
        height: usize,
        left: i32,
        top: i32,
    ) -> Result<(), Failure> {
        let (w, h) = (width as u16, height as u16);
        if self.yard_shown
            && self.yard_size == (w, h)
            && self.yard_at == (left, top)
            && self.yard_pixels == pixels
        {
            return Ok(());
        }
        let mut change = ConfigureWindowAux::new().x(left).y(top);
        if self.yard_size != (w, h) {
            change = change.width(u32::from(w)).height(u32::from(h));
            self.yard_size = (w, h);
        }
        self.conn.configure_window(self.yard, &change)?;
        if !self.yard_shown {
            self.conn.map_window(self.yard)?;
            self.yard_shown = true;
        }
        self.order_pet_over_yard()?;
        self.bytes.clear();
        self.bytes.extend(pixels.iter().flat_map(|p| {
            let [r, g, b, a] = p.to_le_bytes();
            [b, g, r, a]
        }));
        self.conn.put_image(
            ImageFormat::Z_PIXMAP,
            self.yard,
            self.yard_gc,
            w,
            h,
            0,
            0,
            0,
            32,
            &self.bytes,
        )?;
        self.conn.flush()?;
        self.yard_at = (left, top);
        self.yard_pixels.clear();
        self.yard_pixels.extend_from_slice(pixels);
        Ok(())
    }

    fn catch_yard(&mut self, catch: bool) {
        let rect = x11rb::protocol::xproto::Rectangle {
            x: 0,
            y: 0,
            width: self.yard_size.0,
            height: self.yard_size.1,
        };
        let rects = if catch { vec![rect] } else { Vec::new() };
        let _ = self.conn.shape_rectangles(
            shape::SO::SET,
            shape::SK::INPUT,
            ClipOrdering::UNSORTED,
            self.yard,
            0,
            0,
            &rects,
        );
        let _ = self.conn.flush();
        let _ = self.order_pet_over_yard();
    }

    fn hide_yard(&mut self) {
        self.catch_yard(false);
        if self.yard_shown {
            let _ = self.conn.unmap_window(self.yard);
            let _ = self.conn.flush();
            self.yard_shown = false;
        }
    }
}

impl X11 {
    fn order_pet_over_yard(&mut self) -> Result<(), Failure> {
        if !self.shown {
            return Ok(());
        }
        if self.yard_shown {
            let under = ConfigureWindowAux::new().sibling(self.window).stack_mode(StackMode::BELOW);
            self.conn.configure_window(self.yard, &under)?;
        }
        let change = if self.yard_shown {
            ConfigureWindowAux::new().sibling(self.yard).stack_mode(StackMode::ABOVE)
        } else {
            ConfigureWindowAux::new().stack_mode(StackMode::ABOVE)
        };
        self.conn.configure_window(self.window, &change)?;
        self.conn.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_upright_wheel_scrolls() {
        assert_eq!([1, 2, 3, 4, 5, 6, 7].map(notches), [0.0, 0.0, 0.0, -1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn the_pet_is_stacked_above_the_yard() {
        let src = include_str!("x11.rs");
        let order = src.split("fn order_pet_over_yard").nth(1).unwrap().split("#[cfg(test)]").next().unwrap();
        assert!(order.contains("sibling(self.yard)") && order.contains("StackMode::ABOVE"), "{order}");
        assert!(order.contains("sibling(self.window)") && order.contains("StackMode::BELOW"), "{order}");
        let show = src.split("fn show_yard").nth(1).unwrap().split("fn catch_yard").next().unwrap();
        assert!(show.contains("order_pet_over_yard"), "{show}");
    }
}
