//! A single input-transparent layer. KWin positions it in logical coordinates.
use pawser_animation::Pose;
use pawser_renderer::Sprites;
use smithay_client_toolkit::{
    reexports::{
        client::{
            Connection, Dispatch, EventQueue, Proxy, QueueHandle,
            backend::WaylandError,
            delegate_noop,
            globals::{GlobalListContents, registry_queue_init},
            protocol::{
                wl_compositor::WlCompositor,
                wl_region::WlRegion,
                wl_registry::{self, WlRegistry},
                wl_shm::{Format, WlShm},
                wl_surface::WlSurface,
            },
        },
        protocols_wlr::layer_shell::v1::client::{
            zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
            zwlr_layer_surface_v1::{Anchor, Event, KeyboardInteractivity, ZwlrLayerSurfaceV1},
        },
    },
    shm::{
        Shm,
        slot::{Buffer, SlotPool},
    },
};
use std::{io::ErrorKind, os::unix::net::UnixStream};
use tiny_skia::Pixmap;

const SIZE: u32 = 64;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
struct State {
    configured: bool,
    closed: bool,
}

delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlRegion);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore ZwlrLayerShellV1);

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(
        state: &mut Self,
        role: &ZwlrLayerSurfaceV1,
        event: Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            Event::Configure { serial, .. } => {
                role.ack_configure(serial);
                state.configured = true;
            }
            Event::Closed => state.closed = true,
            _ => {}
        }
    }
}

pub struct Overlay<'a> {
    queue: EventQueue<State>,
    state: State,
    surface: WlSurface,
    role: ZwlrLayerSurfaceV1,
    pool: SlotPool,
    buffers: [Buffer; 2],
    sprite: Pixmap,
    last: Option<(&'a str, i32, i32)>,
}

impl<'a> Overlay<'a> {
    pub fn new(stream: UnixStream) -> Result<Self> {
        let conn = Connection::from_socket(stream)?;
        let (globals, mut queue) = registry_queue_init(&conn)?;
        let qh = queue.handle();
        let compositor: WlCompositor = globals.bind(&qh, 4..=4, ())?;
        let shell: ZwlrLayerShellV1 = globals.bind(&qh, 1..=4, ())?;
        let shm: WlShm = globals.bind(&qh, 1..=1, ())?;
        let mut pool = SlotPool::new((SIZE * SIZE * 8) as usize, &Shm::from(shm))?;
        let side = SIZE as i32;
        let mut buffer = || {
            pool.create_buffer(side, side, side * 4, Format::Argb8888)
                .map(|(buffer, _)| buffer)
        };
        let buffers = [buffer()?, buffer()?];
        let surface = compositor.create_surface(&qh, ());
        let role =
            shell.get_layer_surface(&surface, None, Layer::Overlay, "pawser".into(), &qh, ());
        role.set_size(SIZE, SIZE);
        role.set_anchor(Anchor::Top | Anchor::Left);
        role.set_exclusive_zone(-1);
        role.set_keyboard_interactivity(KeyboardInteractivity::None);
        // None would restore the default infinite input region. An empty region is required.
        let empty = compositor.create_region(&qh, ());
        if !empty.is_alive() {
            return Err("input region unavailable".into());
        }
        surface.set_input_region(Some(&empty));
        empty.destroy();
        surface.commit();
        let mut state = State::default();
        // Configure may arrive after the compositor processes a display sync.
        queue.flush()?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while !state.configured && !state.closed {
            if let Some(read) = queue.prepare_read() {
                use rustix::event::{PollFd, PollFlags, poll};
                let timeout = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .try_into()?;
                if poll(&mut [PollFd::new(&conn, PollFlags::IN)], Some(&timeout))? == 0 {
                    return Err("configure timeout".into());
                }
                read.read()?;
            }
            queue.dispatch_pending(&mut state)?;
        }
        if !state.configured || state.closed {
            return Err("layer unavailable".into());
        }
        Ok(Self {
            queue,
            state,
            surface,
            role,
            pool,
            buffers,
            sprite: Pixmap::new(SIZE, SIZE).unwrap(),
            last: None,
        })
    }

    pub fn present(&mut self, sprites: &Sprites, pose: Option<Pose<'a>>) -> Result<()> {
        if let Some(read) = self.queue.prepare_read() {
            match read.read() {
                Ok(_) => {}
                Err(WaylandError::Io(e)) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) => return Err(e.into()),
            }
        }
        self.queue.dispatch_pending(&mut self.state)?;
        if self.state.closed {
            return Err("layer closed".into());
        }
        let Some(pose) = pose else {
            if self.last.is_some() {
                return Err("tracking lost".into());
            }
            return Ok(());
        };
        let origin = pose.top_left(SIZE);
        let (x, y) = (origin.x.round() as i32, origin.y.round() as i32);
        let current = (pose.file, x, y);
        if self.last == Some(current) {
            return Ok(());
        }
        if self.last.map(|(file, _, _)| file) != Some(pose.file) {
            // Never overwrite a buffer that KWin is still reading.
            let Some(buffer) = self.buffers.iter().find(|b| !b.slot().has_active_buffers()) else {
                return Ok(());
            };
            let canvas = buffer.canvas(&mut self.pool).ok_or("busy buffer")?;
            sprites.draw_sprite(&mut self.sprite, pose.file);
            for (dst, src) in canvas
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(self.sprite.pixels())
            {
                *dst = u32::from_be_bytes([src.alpha(), src.red(), src.green(), src.blue()])
                    .to_ne_bytes();
            }
            buffer.attach_to(&self.surface)?;
            self.surface.damage_buffer(0, 0, SIZE as i32, SIZE as i32);
        }
        self.role.set_margin(y, 0, 0, x);
        self.surface.commit();
        self.queue.flush()?;
        self.last = Some(current);
        Ok(())
    }
}

impl Drop for Overlay<'_> {
    fn drop(&mut self) {
        self.role.destroy();
        self.surface.destroy();
        let _ = self.queue.flush();
    }
}
