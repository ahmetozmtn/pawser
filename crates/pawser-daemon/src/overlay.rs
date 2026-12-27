//! A single input-transparent layer. KWin positions it in logical coordinates.
use pawser_animation::{OutputBounds, Pose};
use pawser_renderer::Sprites;
use smithay_client_toolkit::{
    delegate_output, delegate_registry,
    output::{OutputData, OutputHandler, OutputState},
    reexports::{
        client::{
            Connection, Dispatch, EventQueue, Proxy, QueueHandle,
            backend::WaylandError,
            delegate_noop,
            globals::registry_queue_init,
            protocol::{
                wl_compositor::WlCompositor,
                wl_output::WlOutput,
                wl_region::WlRegion,
                wl_shm::{Format, WlShm},
                wl_surface::WlSurface,
            },
        },
        protocols::wp::{
            fractional_scale::v1::client::{
                wp_fractional_scale_manager_v1::WpFractionalScaleManagerV1,
                wp_fractional_scale_v1::{self, WpFractionalScaleV1},
            },
            viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
        },
        protocols_wlr::layer_shell::v1::client::{
            zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
            zwlr_layer_surface_v1::{Anchor, Event, KeyboardInteractivity, ZwlrLayerSurfaceV1},
        },
    },
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shm::{
        Shm,
        slot::{Buffer, SlotPool},
    },
};
use std::{io::ErrorKind, os::unix::net::UnixStream};
use tiny_skia::Pixmap;

const SIZE: u32 = 64;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct State {
    registry: RegistryState,
    outputs: OutputState,
    active: Option<Surface>,
}

delegate_output!(State);
delegate_registry!(State);
impl ProvidesRegistryState for State {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry
    }
    registry_handlers![OutputState];
}

impl OutputHandler for State {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.outputs
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, output: WlOutput) {
        if self.active.as_ref().is_some_and(|s| s.output == output) {
            self.active = None;
        }
    }
}

delegate_noop!(State: ignore WpViewporter);
delegate_noop!(State: ignore WpViewport);
delegate_noop!(State: ignore WpFractionalScaleManagerV1);
delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlRegion);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore ZwlrLayerShellV1);

impl Dispatch<WpFractionalScaleV1, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &WpFractionalScaleV1,
        event: wp_fractional_scale_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wp_fractional_scale_v1::Event::PreferredScale { scale } = event
            && let Some(active) = state.active.as_mut()
            && active.fractional.as_ref() == Some(proxy)
        {
            active.preferred = Some(scale);
        }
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
        let Some(active) = state.active.as_mut().filter(|s| s.role == *role) else {
            return;
        };
        match event {
            Event::Configure { serial, .. } => {
                role.ack_configure(serial);
                active.configured = true;
            }
            Event::Closed => state.active = None,
            _ => {}
        }
    }
}

struct Surface {
    output: WlOutput,
    surface: WlSurface,
    role: ZwlrLayerSurfaceV1,
    viewport: Option<WpViewport>,
    fractional: Option<WpFractionalScaleV1>,
    preferred: Option<u32>,
    configured: bool,
}

impl Surface {
    fn buffer_size(&self, integer: i32) -> u32 {
        let integer = integer.clamp(1, 8);
        if self.viewport.is_none() {
            return SIZE * integer as u32;
        }
        // PreferredScale uses 120ths. Bound the allocation before rounding to pixels.
        let units = self
            .preferred
            .unwrap_or(integer as u32 * 120)
            .clamp(1, 8 * 120);
        (SIZE * units + 60) / 120
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        if let Some(proxy) = &self.fractional {
            proxy.destroy();
        }
        if let Some(viewport) = &self.viewport {
            viewport.destroy();
        }
        self.role.destroy();
        self.surface.destroy();
    }
}

struct Frames<'a> {
    pool: SlotPool,
    buffers: [Buffer; 2],
    sprite: Pixmap,
    last: Option<(&'a str, i32, i32)>,
}

impl<'a> Frames<'a> {
    fn new(shm: &Shm, pixels: u32) -> Result<Self> {
        let mut pool = SlotPool::new((pixels * pixels * 8) as usize, shm)?;
        let side = pixels as i32;
        let mut buffer = || {
            pool.create_buffer(side, side, side * 4, Format::Argb8888)
                .map(|(b, _)| b)
        };
        let buffers = [buffer()?, buffer()?];
        Ok(Self {
            pool,
            buffers,
            sprite: Pixmap::new(pixels, pixels).unwrap(),
            last: None,
        })
    }

    fn draw(
        &mut self,
        target: &Surface,
        sprites: &Sprites,
        current: (&'a str, i32, i32),
    ) -> Result<()> {
        let (file, x, y) = current;
        if self.last == Some(current) {
            return Ok(());
        }
        if self.last.map(|last| last.0) != Some(file) {
            // Never overwrite a buffer that KWin is still reading.
            let Some(buffer) = self.buffers.iter().find(|b| !b.slot().has_active_buffers()) else {
                return Ok(());
            };
            let canvas = buffer.canvas(&mut self.pool).ok_or("busy buffer")?;
            sprites.draw_sprite(&mut self.sprite, file);
            for (dst, src) in canvas
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(self.sprite.pixels())
            {
                *dst = u32::from_be_bytes([src.alpha(), src.red(), src.green(), src.blue()])
                    .to_ne_bytes();
            }
            buffer.attach_to(&target.surface)?;
            target.surface.damage_buffer(
                0,
                0,
                self.sprite.width() as i32,
                self.sprite.height() as i32,
            );
        }
        target.role.set_margin(y, 0, 0, x);
        target.surface.commit();
        self.last = Some(current);
        Ok(())
    }
}

pub struct Overlay<'a> {
    conn: Connection,
    queue: EventQueue<State>,
    state: State,
    compositor: WlCompositor,
    shell: ZwlrLayerShellV1,
    shm: Shm,
    scaling: Option<(WpViewporter, WpFractionalScaleManagerV1)>,
    frames: Option<Frames<'a>>,
}

impl<'a> Overlay<'a> {
    pub fn new(stream: UnixStream) -> Result<Self> {
        let conn = Connection::from_socket(stream)?;
        let (globals, mut queue) = registry_queue_init(&conn)?;
        let qh = queue.handle();
        let compositor = globals.bind(&qh, 4..=4, ())?;
        let shell = globals.bind(&qh, 1..=4, ())?;
        let shm: WlShm = globals.bind(&qh, 1..=1, ())?;
        let scaling = globals
            .bind(&qh, 1..=1, ())
            .ok()
            .zip(globals.bind(&qh, 1..=1, ()).ok());
        let mut state = State {
            registry: RegistryState::new(&globals),
            outputs: OutputState::new(&globals, &qh),
            active: None,
        };
        queue.roundtrip(&mut state)?;
        if !state.outputs.outputs().any(|o| {
            state
                .outputs
                .info(&o)
                .is_some_and(|info| info.logical_position.is_some() && info.logical_size.is_some())
        }) {
            return Err("no logical output geometry".into());
        }
        Ok(Self {
            conn,
            queue,
            state,
            compositor,
            shell,
            shm: shm.into(),
            scaling,
            frames: None,
        })
    }

    fn select(&mut self, output: WlOutput) -> Result<()> {
        // Destroy the previous role before committing to another output.
        self.state.active = None;
        self.frames = None;
        let qh = self.queue.handle();
        let surface = self.compositor.create_surface(&qh, ());
        let role = self.shell.get_layer_surface(
            &surface,
            Some(&output),
            Layer::Overlay,
            "pawser".into(),
            &qh,
            (),
        );
        let (viewport, fractional) = if let Some((viewporter, manager)) = &self.scaling {
            let viewport = viewporter.get_viewport(&surface, &qh, ());
            viewport.set_destination(SIZE as i32, SIZE as i32);
            (
                Some(viewport),
                Some(manager.get_fractional_scale(&surface, &qh, ())),
            )
        } else {
            (None, None)
        };
        role.set_size(SIZE, SIZE);
        role.set_anchor(Anchor::Top | Anchor::Left);
        role.set_exclusive_zone(-1);
        role.set_keyboard_interactivity(KeyboardInteractivity::None);
        // None would restore the default infinite input region. An empty region is required.
        let empty = self.compositor.create_region(&qh, ());
        if !empty.is_alive() {
            return Err("input region unavailable".into());
        }
        surface.set_input_region(Some(&empty));
        empty.destroy();
        surface.commit();
        self.state.active = Some(Surface {
            output,
            role,
            surface,
            viewport,
            fractional,
            configured: false,
            preferred: None,
        });
        self.queue.flush()?;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while self.state.active.as_ref().is_some_and(|s| !s.configured) {
            if let Some(read) = self.queue.prepare_read() {
                use rustix::event::{PollFd, PollFlags, poll};
                let timeout = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .try_into()?;
                if poll(
                    &mut [PollFd::new(&self.conn, PollFlags::IN)],
                    Some(&timeout),
                )? == 0
                {
                    return Err("configure timeout".into());
                }
                read.read()?;
            }
            self.queue.dispatch_pending(&mut self.state)?;
        }
        Ok(())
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
        let target = pose.and_then(|pose| {
            self.state.outputs.outputs().find_map(|output| {
                let (scale, x, y) = output.data::<OutputData>()?.with_output_info(|info| {
                    let bounds = OutputBounds {
                        origin: info.logical_position?,
                        size: info.logical_size?,
                    };
                    let (x, y) = bounds.place(pose, SIZE)?;
                    Some((info.scale_factor, x, y))
                })?;
                Some((output, scale, (pose.file, x, y)))
            })
        });
        let Some((output, scale, current)) = target else {
            self.state.active = None;
            self.frames = None;
            self.queue.flush()?;
            return Ok(());
        };
        if self
            .state
            .active
            .as_ref()
            .is_none_or(|s| s.output != output)
        {
            self.select(output)?;
        }
        // The output may have disappeared while awaiting configure.
        if let Some(active) = &self.state.active {
            let pixels = active.buffer_size(scale);
            if self
                .frames
                .as_ref()
                .is_none_or(|f| f.sprite.width() != pixels)
            {
                if active.viewport.is_none() {
                    active.surface.set_buffer_scale((pixels / SIZE) as i32);
                }
                self.frames = Some(Frames::new(&self.shm, pixels)?);
            }
            if let Some(frames) = &mut self.frames {
                frames.draw(active, sprites, current)?;
            }
        }
        self.queue.flush()?;
        Ok(())
    }
}

impl Drop for Overlay<'_> {
    fn drop(&mut self) {
        self.state.active = None;
        let _ = self.queue.flush();
    }
}
