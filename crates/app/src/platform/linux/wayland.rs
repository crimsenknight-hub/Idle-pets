use super::mouse::Mice;
use super::relay::{self, Shared};
use super::tray::Tray;
use crate::desk::{Desk, Screen};
use crate::menu::{Item, Order};
use crate::stage::{Failure, Frame, Stage};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::fs::MemfdFlags;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;
use wayland_client::backend::WaylandError;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_output, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool,
    wl_surface,
};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::ext::image_capture_source::v1::client::{
    ext_image_capture_source_v1::ExtImageCaptureSourceV1,
    ext_output_image_capture_source_manager_v1::ExtOutputImageCaptureSourceManagerV1,
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_cursor_session_v1::{self, ExtImageCopyCaptureCursorSessionV1},
    ext_image_copy_capture_manager_v1::ExtImageCopyCaptureManagerV1,
};
use wayland_protocols::wp::fractional_scale::v1::client::{
    wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
    wp_fractional_scale_v1::{self, WpFractionalScaleV1},
};
use wayland_protocols::wp::viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1,
    zxdg_output_v1::{self, ZxdgOutputV1},
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{self, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

struct Output {
    name: u32,
    wl: wl_output::WlOutput,
    xdg: Option<ZxdgOutputV1>,
    at: (i32, i32),
    size: Option<(i32, i32)>,
    mode: (i32, i32),
    sideways: bool,
    scale: i32,
    density: Option<f64>,
    cursor: Option<(ExtImageCaptureSourceV1, ExtImageCopyCaptureCursorSessionV1)>,
    inside: bool,
}

impl Output {
    fn logical(&self) -> (f64, f64) {
        let (w, h) = self.size.unwrap_or_else(|| {
            let (w, h) = self.pixels();
            (w / self.scale.max(1), h / self.scale.max(1))
        });
        (w.into(), h.into())
    }

    fn pixels(&self) -> (i32, i32) {
        if self.sideways { (self.mode.1, self.mode.0) } else { self.mode }
    }

    fn density(&self) -> f64 {
        self.density.unwrap_or_else(|| {
            let (w, _) = self.logical();
            if w > 0.0 { f64::from(self.pixels().0) / w } else { 1.0 }
        })
    }
}

struct Buffer {
    file: File,
    wl: wl_buffer::WlBuffer,
    size: (i32, i32),
    busy: bool,
}

struct Shown {
    output: u32,
    surface: wl_surface::WlSurface,
    layer: ZwlrLayerSurfaceV1,
    viewport: Option<WpViewport>,
    fractional: Option<WpFractionalScaleV1>,
    ready: bool,
    size: (i32, i32),
}

impl Shown {
    fn close(self) {
        if let Some(v) = self.viewport {
            v.destroy();
        }
        if let Some(f) = self.fractional {
            f.destroy();
        }
        self.layer.destroy();
        self.surface.destroy();
    }
}

struct Globals {
    compositor: wl_compositor::WlCompositor,
    shm: wl_shm::WlShm,
    layers: ZwlrLayerShellV1,
    viewporter: Option<WpViewporter>,
    fractional: Option<WpFractionalScaleManagerV1>,
    xdg_outputs: Option<ZxdgOutputManagerV1>,
    sources: Option<ExtOutputImageCaptureSourceManagerV1>,
    captures: Option<ExtImageCopyCaptureManagerV1>,
}

struct State {
    globals: Globals,
    outputs: Vec<Output>,
    pointer: Option<wl_pointer::WlPointer>,
    seen: Option<(f64, f64)>,
    shown: Option<Shown>,
    buffers: Vec<Buffer>,
}

pub struct Wayland {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    bytes: Vec<u8>,
    hyprland: Option<PathBuf>,
    relay: Option<Shared>,
    mice: Mice,
    tray: Tray,
    orders: Receiver<Order>,
}

impl Wayland {
    pub fn open() -> Result<Wayland, Failure> {
        let conn = Connection::connect_to_env()?;
        let (list, mut queue) = registry_queue_init::<State>(&conn)?;
        let q = queue.handle();
        let globals = Globals {
            compositor: list.bind(&q, 4..=6, ())?,
            shm: list.bind(&q, 1..=1, ())?,
            layers: list.bind(&q, 1..=4, ()).map_err(|_| "this desktop does not offer overlay layers")?,
            viewporter: list.bind(&q, 1..=1, ()).ok(),
            fractional: list.bind(&q, 1..=1, ()).ok(),
            xdg_outputs: list.bind(&q, 1..=3, ()).ok(),
            sources: list.bind(&q, 1..=1, ()).ok(),
            captures: list.bind(&q, 1..=1, ()).ok(),
        };
        let _seat: Option<wl_seat::WlSeat> = list.bind(&q, 1..=5, ()).ok();
        let mut state = State {
            globals,
            outputs: Vec::new(),
            pointer: None,
            seen: None,
            shown: None,
            buffers: Vec::new(),
        };
        for g in list.contents().clone_list() {
            if g.interface == "wl_output" {
                state.add_output(list.registry(), g.name, g.version, &q);
            }
        }
        queue.roundtrip(&mut state)?;
        queue.roundtrip(&mut state)?;
        let hyprland = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").map(|sig| {
            let run = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_default();
            run.join("hypr").join(sig).join(".socket.sock")
        });
        let (send, orders) = channel();
        Ok(Wayland {
            conn,
            queue,
            state,
            bytes: Vec::new(),
            hyprland,
            relay: relay::listen(),
            mice: Mice::open(),
            tray: Tray::new(send),
            orders,
        })
    }

    fn pump(&mut self) -> Result<(), Failure> {
        loop {
            self.queue.dispatch_pending(&mut self.state)?;
            unless_busy(self.conn.flush())?;
            let Some(guard) = self.queue.prepare_read() else {
                continue;
            };
            let fd = guard.connection_fd();
            let mut fds = [PollFd::new(&fd, PollFlags::IN)];
            let none = Timespec { tv_sec: 0, tv_nsec: 0 };
            if poll(&mut fds, Some(&none)).unwrap_or(0) == 0 {
                return Ok(());
            }
            unless_busy(guard.read().map(drop))?;
        }
    }
}

impl State {
    fn add_output(
        &mut self,
        registry: &wl_registry::WlRegistry,
        name: u32,
        version: u32,
        q: &QueueHandle<State>,
    ) {
        let wl: wl_output::WlOutput = registry.bind(name, version.min(4), q, name);
        let xdg = self.globals.xdg_outputs.as_ref().map(|m| m.get_xdg_output(&wl, q, name));
        self.outputs.push(Output {
            name,
            wl,
            xdg,
            at: (0, 0),
            size: None,
            mode: (0, 0),
            sideways: false,
            scale: 1,
            density: None,
            cursor: None,
            inside: false,
        });
        self.watch_cursors(q);
    }

    fn watch_cursors(&mut self, q: &QueueHandle<State>) {
        let (Some(sources), Some(captures), Some(pointer)) =
            (&self.globals.sources, &self.globals.captures, &self.pointer)
        else {
            return;
        };
        for o in &mut self.outputs {
            if o.cursor.is_none() {
                let source = sources.create_source(&o.wl, q, ());
                let session = captures.create_pointer_cursor_session(&source, pointer, q, o.name);
                o.cursor = Some((source, session));
            }
        }
    }

    fn output(&mut self, name: u32) -> Option<&mut Output> {
        self.outputs.iter_mut().find(|o| o.name == name)
    }

    fn drop_output(&mut self, name: u32) {
        if self.shown.as_ref().is_some_and(|s| s.output == name)
            && let Some(s) = self.shown.take()
        {
            s.close();
        }
        self.outputs.retain(|o| {
            if o.name != name {
                return true;
            }
            if let Some((source, session)) = &o.cursor {
                session.destroy();
                source.destroy();
            }
            if let Some(x) = &o.xdg {
                x.destroy();
            }
            if o.wl.version() >= 3 {
                o.wl.release();
            }
            false
        });
    }

    fn buffer(&mut self, size: (i32, i32), q: &QueueHandle<State>) -> Result<Option<usize>, Failure> {
        self.buffers.retain(|b| {
            let keep = b.busy || b.size == size;
            if !keep {
                b.wl.destroy();
            }
            keep
        });
        if let Some(i) = self.buffers.iter().position(|b| !b.busy && b.size == size) {
            return Ok(Some(i));
        }
        if self.buffers.len() >= 4 {
            return Ok(None);
        }
        let bytes = size.0 * size.1 * 4;
        let file = File::from(rustix::fs::memfd_create("pitterpat", MemfdFlags::CLOEXEC)?);
        file.set_len(bytes as u64)?;
        let pool = self.globals.shm.create_pool(file.as_fd(), bytes, q, ());
        let wl = pool.create_buffer(0, size.0, size.1, size.0 * 4, wl_shm::Format::Argb8888, q, ());
        pool.destroy();
        self.buffers.push(Buffer { file, wl, size, busy: false });
        Ok(Some(self.buffers.len() - 1))
    }

    fn present_on(&mut self, name: u32, q: &QueueHandle<State>) {
        if self.shown.as_ref().is_some_and(|s| s.output == name) {
            return;
        }
        if let Some(old) = self.shown.take() {
            old.close();
        }
        let g = &self.globals;
        let Some(output) = self.outputs.iter().find(|o| o.name == name) else {
            return;
        };
        let surface = g.compositor.create_surface(q, ());
        let nothing = g.compositor.create_region(q, ());
        surface.set_input_region(Some(&nothing));
        nothing.destroy();
        let viewport = g.viewporter.as_ref().map(|v| v.get_viewport(&surface, q, ()));
        let fractional = g
            .fractional
            .as_ref()
            .filter(|_| viewport.is_some())
            .map(|f| f.get_fractional_scale(&surface, q, name));
        let layer = g.layers.get_layer_surface(
            &surface,
            Some(&output.wl),
            zwlr_layer_shell_v1::Layer::Overlay,
            "pitterpat".into(),
            q,
            (),
        );
        layer.set_anchor(Anchor::Top | Anchor::Left);
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(1, 1);
        surface.commit();
        self.shown =
            Some(Shown { output: name, surface, layer, viewport, fractional, ready: false, size: (1, 1) });
    }
}

impl Stage for Wayland {
    fn desk(&mut self) -> Desk {
        Desk::new(
            self.state
                .outputs
                .iter()
                .map(|o| {
                    let (w, h) = o.logical();
                    let (x, y) = (o.at.0.into(), o.at.1.into());
                    Screen {
                        x,
                        y,
                        w,
                        h,
                        scale: 1.0,
                        density: if self.state.globals.viewporter.is_some() {
                            o.density()
                        } else {
                            o.scale.max(1).into()
                        },
                    }
                })
                .collect(),
        )
    }

    fn pointer(&mut self) -> Option<(f64, f64)> {
        if let Some(path) = &self.hyprland
            && let Some(p) = ask_hyprland(path)
        {
            return Some(p);
        }
        if let Some(shared) = &self.relay
            && let Some(r) = shared.lock().ok().and_then(|r| r.pointer)
        {
            return Some((r.x, r.y));
        }
        self.state.seen
    }

    fn clicked(&mut self) -> bool {
        self.mice.clicked()
    }

    fn released(&mut self) -> bool {
        self.mice.released()
    }

    fn held(&self) -> bool {
        self.mice.held()
    }

    fn scrolled(&mut self) -> f32 {
        self.mice.scrolled()
    }

    fn show(&mut self, f: &Frame) -> Result<(), Failure> {
        let q = self.queue.handle();
        let Some(name) = self
            .state
            .outputs
            .iter()
            .find(|o| (f64::from(o.at.0), f64::from(o.at.1)) == (f.screen.x, f.screen.y))
            .map(|o| o.name)
        else {
            return Ok(());
        };
        self.state.present_on(name, &q);
        let size = (f.canvas.width as i32, f.canvas.height as i32);
        if !self.state.shown.as_ref().is_some_and(|s| s.ready) {
            return Ok(());
        }
        let Some(i) = self.state.buffer(size, &q)? else {
            return Ok(());
        };
        self.bytes.clear();
        self.bytes.extend(f.canvas.pixels.iter().flat_map(|p| {
            let [r, g, b, a] = p.to_le_bytes();
            [b, g, r, a]
        }));
        self.state.buffers[i].file.write_all_at(&self.bytes, 0)?;
        self.state.buffers[i].busy = true;
        let buffer = self.state.buffers[i].wl.clone();
        let Some(s) = &mut self.state.shown else {
            return Ok(());
        };
        let logical = (
            (f64::from(size.0) / f.screen.density).round().max(1.0) as i32,
            (f64::from(size.1) / f.screen.density).round().max(1.0) as i32,
        );
        if s.size != logical {
            s.layer.set_size(logical.0 as u32, logical.1 as u32);
            match &s.viewport {
                Some(v) => v.set_destination(logical.0, logical.1),
                None => s.surface.set_buffer_scale(f.screen.density as i32),
            }
            s.size = logical;
        }
        s.layer.set_margin(f.top - f.screen.y as i32, 0, 0, f.left - f.screen.x as i32);
        s.surface.attach(Some(&buffer), 0, 0);
        s.surface.damage_buffer(0, 0, size.0, size.1);
        s.surface.commit();
        unless_busy(self.conn.flush())?;
        Ok(())
    }

    fn hide(&mut self) {
        if let Some(s) = self.state.shown.take() {
            s.close();
        }
        for b in self.state.buffers.drain(..) {
            b.wl.destroy();
        }
        let _ = self.conn.flush();
    }

    fn tray(&mut self, items: Vec<Item>, icon: Vec<u32>, side: usize) {
        self.tray.update(items, icon, side);
    }

    fn orders(&mut self) -> Vec<Order> {
        self.orders.try_iter().collect()
    }

    fn wait(&mut self, time: Duration) -> Result<(), Failure> {
        std::thread::sleep(time);
        self.mice.listen();
        self.pump()
    }

    fn sound(&mut self, wav: Vec<u8>) {
        super::play(wav);
    }
}

fn unless_busy(done: Result<(), WaylandError>) -> Result<(), WaylandError> {
    match done {
        Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => Ok(()),
        done => done,
    }
}

fn ask_hyprland(path: &PathBuf) -> Option<(f64, f64)> {
    let mut s = UnixStream::connect(path).ok()?;
    s.set_read_timeout(Some(Duration::from_millis(20))).ok()?;
    s.write_all(b"cursorpos").ok()?;
    let mut text = String::new();
    s.read_to_string(&mut text).ok()?;
    let (x, y) = text.trim().split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        state: &mut State,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        q: &QueueHandle<State>,
    ) {
        match event {
            wl_registry::Event::Global { name, interface, version } if interface == "wl_output" => {
                state.add_output(registry, name, version, q);
            }
            wl_registry::Event::GlobalRemove { name } => state.drop_output(name),
            _ => {}
        }
    }
}

impl Dispatch<wl_output::WlOutput, u32> for State {
    fn event(
        state: &mut State,
        _: &wl_output::WlOutput,
        event: wl_output::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        let bare = state.globals.xdg_outputs.is_none();
        let Some(o) = state.output(*name) else {
            return;
        };
        match event {
            wl_output::Event::Geometry { x, y, transform, .. } => {
                o.sideways = matches!(transform, WEnum::Value(t) if t as u32 % 2 == 1);
                if bare {
                    o.at = (x, y);
                }
            }
            wl_output::Event::Mode { flags: WEnum::Value(flags), width, height, .. }
                if flags.contains(wl_output::Mode::Current) =>
            {
                o.mode = (width, height);
                o.density = None;
            }
            wl_output::Event::Scale { factor } => {
                o.scale = factor;
                o.density = None;
            }
            _ => {}
        }
    }
}

impl Dispatch<ZxdgOutputV1, u32> for State {
    fn event(
        state: &mut State,
        _: &ZxdgOutputV1,
        event: zxdg_output_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        let Some(o) = state.output(*name) else {
            return;
        };
        match event {
            zxdg_output_v1::Event::LogicalPosition { x, y } => o.at = (x, y),
            zxdg_output_v1::Event::LogicalSize { width, height } => o.size = Some((width, height)),
            _ => {}
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(
        state: &mut State,
        seat: &wl_seat::WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        q: &QueueHandle<State>,
    ) {
        if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(c) } = event
            && c.contains(wl_seat::Capability::Pointer)
            && state.pointer.is_none()
        {
            state.pointer = Some(seat.get_pointer(q, ()));
            state.watch_cursors(q);
        }
    }
}

impl Dispatch<ExtImageCopyCaptureCursorSessionV1, u32> for State {
    fn event(
        state: &mut State,
        _: &ExtImageCopyCaptureCursorSessionV1,
        event: ext_image_copy_capture_cursor_session_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        use ext_image_copy_capture_cursor_session_v1::Event;
        let Some(o) = state.output(*name) else {
            return;
        };
        match event {
            Event::Enter => o.inside = true,
            Event::Leave => o.inside = false,
            Event::Position { x, y } => {
                let (pw, ph) = o.pixels();
                let (lw, lh) = o.logical();
                if pw > 0 && ph > 0 && x >= 0 && y >= 0 && x < pw && y < ph {
                    let at = (
                        f64::from(o.at.0) + f64::from(x) * lw / f64::from(pw),
                        f64::from(o.at.1) + f64::from(y) * lh / f64::from(ph),
                    );
                    state.seen = Some(at);
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(
        state: &mut State,
        layer: &ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure { serial, .. } => {
                layer.ack_configure(serial);
                if let Some(s) = state.shown.as_mut().filter(|s| s.layer == *layer) {
                    s.ready = true;
                }
            }
            zwlr_layer_surface_v1::Event::Closed => {
                if let Some(s) = state.shown.take_if(|s| s.layer == *layer) {
                    s.close();
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<WpFractionalScaleV1, u32> for State {
    fn event(
        state: &mut State,
        _: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        name: &u32,
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event
            && let Some(o) = state.output(*name)
        {
            o.density = Some(f64::from(scale) / 120.0);
        }
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for State {
    fn event(
        state: &mut State,
        buffer: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<State>,
    ) {
        if let wl_buffer::Event::Release = event
            && let Some(b) = state.buffers.iter_mut().find(|b| b.wl == *buffer)
        {
            b.busy = false;
        }
    }
}

delegate_noop!(State: ignore wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: ignore wl_shm_pool::WlShmPool);
delegate_noop!(State: ignore wl_region::WlRegion);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: ignore wl_pointer::WlPointer);
delegate_noop!(State: ignore ZwlrLayerShellV1);
delegate_noop!(State: ignore WpViewporter);
delegate_noop!(State: ignore WpViewport);
delegate_noop!(State: ignore WpFractionalScaleManagerV1);
delegate_noop!(State: ignore ZxdgOutputManagerV1);
delegate_noop!(State: ignore ExtOutputImageCaptureSourceManagerV1);
delegate_noop!(State: ignore ExtImageCaptureSourceV1);
delegate_noop!(State: ignore ExtImageCopyCaptureManagerV1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_desktop_that_is_busy_for_a_moment_does_not_end_the_program() {
        let failure = |kind: ErrorKind| unless_busy(Err(WaylandError::Io(kind.into())));
        assert!(failure(ErrorKind::WouldBlock).is_ok());
        assert!(failure(ErrorKind::BrokenPipe).is_err());
    }
}
