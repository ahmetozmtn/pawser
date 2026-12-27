//! Common native X11 adapter for KDE Plasma X11 and GNOME X11.
//!
//! Refuses XWayland and fails closed whenever 32-bit ARGB transparency,
//! an active compositing manager (`_NET_WM_CM_S<n>`), or an empty XShape 1.1
//! input region cannot be verified.

use crate::{
    control::{self, Command, Lifecycle},
    lock::ScreenLock,
};
use dbus::{
    MessageType,
    blocking::{Connection as DbusConnection, stdintf::org_freedesktop_dbus::RequestNameReply},
    channel::Sender,
};
use pawser_animation::{OutputBounds, Player, Pose};
use pawser_core::{CoreEvent, LogicalPoint, Timestamp};
use pawser_i18n::Localizer;
use pawser_renderer::Sprites;
use rustix::event::{PollFd, PollFlags, poll};
use std::{
    os::fd::{AsFd, BorrowedFd},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tiny_skia::Pixmap;
use x11rb::{
    NONE,
    connection::Connection as X11Connection,
    protocol::{
        Event as X11Event, randr, shape, xfixes, xinput,
        xproto::{
            self, Atom, AtomEnum, ChangeWindowAttributesAux, Colormap, ColormapAlloc,
            ConfigureWindowAux, ConnectionExt as _, CreateGCAux, CreateWindowAux, EventMask,
            Gcontext, ImageFormat, PropMode, Screen, StackMode, VisualClass, Visualid, Window,
            WindowClass,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

const LOGICAL_SIZE: u32 = 64;
const FALLBACK_POLL_INTERVAL: Duration = Duration::from_millis(16);
const IDLE_POLL_CAP: Duration = Duration::from_millis(500);

type BoxError = Box<dyn std::error::Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum X11Error {
    XWayland,
    UnsafeOverlay,
    Connect,
    Lost,
}

impl X11Error {
    fn locale_key(self) -> &'static str {
        match self {
            Self::XWayland => "daemon-x11-xwayland",
            Self::UnsafeOverlay => "daemon-x11-unsafe",
            Self::Connect => "daemon-x11",
            Self::Lost => "daemon-x11-lost",
        }
    }
}

struct Atoms {
    cm_selection: Atom,
    net_wm_window_type: Atom,
    net_wm_window_type_notification: Atom,
    net_wm_state: Atom,
    net_wm_state_above: Atom,
    net_wm_state_sticky: Atom,
    net_wm_state_skip_taskbar: Atom,
    net_wm_state_skip_pager: Atom,
    net_wm_bypass_compositor: Atom,
    wm_hints: Atom,
}

impl Atoms {
    fn intern(conn: &RustConnection, screen_num: usize) -> Result<Self, BoxError> {
        let cm_name = format!("_NET_WM_CM_S{screen_num}");
        let cm_selection = conn.intern_atom(false, cm_name.as_bytes())?;
        let net_wm_window_type = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE")?;
        let net_wm_window_type_notification =
            conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_NOTIFICATION")?;
        let net_wm_state = conn.intern_atom(false, b"_NET_WM_STATE")?;
        let net_wm_state_above = conn.intern_atom(false, b"_NET_WM_STATE_ABOVE")?;
        let net_wm_state_sticky = conn.intern_atom(false, b"_NET_WM_STATE_STICKY")?;
        let net_wm_state_skip_taskbar = conn.intern_atom(false, b"_NET_WM_STATE_SKIP_TASKBAR")?;
        let net_wm_state_skip_pager = conn.intern_atom(false, b"_NET_WM_STATE_SKIP_PAGER")?;
        let net_wm_bypass_compositor = conn.intern_atom(false, b"_NET_WM_BYPASS_COMPOSITOR")?;
        let wm_hints = conn.intern_atom(false, b"WM_HINTS")?;

        Ok(Self {
            cm_selection: cm_selection.reply()?.atom,
            net_wm_window_type: net_wm_window_type.reply()?.atom,
            net_wm_window_type_notification: net_wm_window_type_notification.reply()?.atom,
            net_wm_state: net_wm_state.reply()?.atom,
            net_wm_state_above: net_wm_state_above.reply()?.atom,
            net_wm_state_sticky: net_wm_state_sticky.reply()?.atom,
            net_wm_state_skip_taskbar: net_wm_state_skip_taskbar.reply()?.atom,
            net_wm_state_skip_pager: net_wm_state_skip_pager.reply()?.atom,
            net_wm_bypass_compositor: net_wm_bypass_compositor.reply()?.atom,
            wm_hints: wm_hints.reply()?.atom,
        })
    }
}

struct OverlayWindow<'a> {
    window: Window,
    colormap: Colormap,
    gc: Gcontext,
    side: u32,
    mapped: bool,
    sprite: Pixmap,
    pixel_bytes: Vec<u8>,
    last: Option<(&'a str, i32, i32)>,
}

impl<'a> OverlayWindow<'a> {
    fn create(
        conn: &RustConnection,
        root: Window,
        visual: Visualid,
        atoms: &Atoms,
        side: u32,
    ) -> Result<Self, X11Error> {
        let side_u16 = u16::try_from(side).map_err(|_| X11Error::UnsafeOverlay)?;
        let colormap = conn.generate_id().map_err(|_| X11Error::Lost)?;
        let window = conn.generate_id().map_err(|_| X11Error::Lost)?;
        let gc = conn.generate_id().map_err(|_| X11Error::Lost)?;

        conn.create_colormap(ColormapAlloc::NONE, colormap, root, visual)
            .map_err(|_| X11Error::Lost)?;

        let win_aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .event_mask(EventMask::EXPOSURE | EventMask::STRUCTURE_NOTIFY)
            .colormap(colormap);

        if conn
            .create_window(
                32,
                window,
                root,
                0,
                0,
                side_u16,
                side_u16,
                0,
                WindowClass::INPUT_OUTPUT,
                visual,
                &win_aux,
            )
            .is_err()
        {
            let _ = conn.free_colormap(colormap);
            return Err(X11Error::Lost);
        }

        let setup_res: Result<(), X11Error> = (|| {
            // Set empty XShape input region BEFORE ever mapping the window.
            shape::rectangles(
                conn,
                shape::SO::SET,
                shape::SK::INPUT,
                xproto::ClipOrdering::UNSORTED,
                window,
                0,
                0,
                &[],
            )
            .map_err(|_| X11Error::Lost)?;

            // Round-trip verify that the input region is genuinely empty.
            let verified = shape::get_rectangles(conn, window, shape::SK::INPUT)
                .map_err(|_| X11Error::Lost)?
                .reply()
                .map_err(|_| X11Error::UnsafeOverlay)?;
            if !verified.rectangles.is_empty() {
                return Err(X11Error::UnsafeOverlay);
            }

            // Hint to compositors/WMs: never focus, never decorate, always above, never bypass compositor.
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms.net_wm_window_type,
                AtomEnum::ATOM,
                &[atoms.net_wm_window_type_notification],
            )
            .map_err(|_| X11Error::Lost)?;
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms.net_wm_state,
                AtomEnum::ATOM,
                &[
                    atoms.net_wm_state_above,
                    atoms.net_wm_state_sticky,
                    atoms.net_wm_state_skip_taskbar,
                    atoms.net_wm_state_skip_pager,
                ],
            )
            .map_err(|_| X11Error::Lost)?;
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms.net_wm_bypass_compositor,
                AtomEnum::CARDINAL,
                &[0],
            )
            .map_err(|_| X11Error::Lost)?;
            // Standard ICCCM WM_HINTS (9 u32 words): flags = InputHint (1), input = 0.
            conn.change_property32(
                PropMode::REPLACE,
                window,
                atoms.wm_hints,
                atoms.wm_hints,
                &[1, 0, 0, 0, 0, 0, 0, 0, 0],
            )
            .map_err(|_| X11Error::Lost)?;
            conn.change_property8(
                PropMode::REPLACE,
                window,
                AtomEnum::WM_CLASS,
                AtomEnum::STRING,
                b"pawser\0Pawser\0",
            )
            .map_err(|_| X11Error::Lost)?;

            conn.create_gc(gc, window, &CreateGCAux::new())
                .map_err(|_| X11Error::Lost)?;
            Ok(())
        })();

        if let Err(err) = setup_res {
            let _ = conn.destroy_window(window);
            let _ = conn.free_colormap(colormap);
            let _ = conn.flush();
            return Err(err);
        }

        let sprite = Pixmap::new(side, side).ok_or(X11Error::UnsafeOverlay)?;
        Ok(Self {
            window,
            colormap,
            gc,
            side,
            mapped: false,
            sprite,
            pixel_bytes: vec![0; (side * side * 4) as usize],
            last: None,
        })
    }

    fn draw(
        &mut self,
        conn: &RustConnection,
        sprites: &Sprites,
        file: &'a str,
        x: i32,
        y: i32,
        force_redraw: bool,
    ) -> Result<(), X11Error> {
        let current = (file, x, y);
        if !force_redraw && self.mapped && self.last == Some(current) {
            return Ok(());
        }

        let frame_changed = force_redraw || self.last.map(|l| l.0) != Some(file);
        let pos_changed = !self.mapped || self.last.map(|l| (l.1, l.2)) != Some((x, y));

        if pos_changed {
            conn.configure_window(
                self.window,
                &ConfigureWindowAux::new()
                    .x(x)
                    .y(y)
                    .stack_mode(StackMode::ABOVE),
            )
            .map_err(|_| X11Error::Lost)?;
        }

        if !self.mapped {
            conn.map_window(self.window).map_err(|_| X11Error::Lost)?;
            self.mapped = true;
        }

        if frame_changed {
            sprites.draw_sprite(&mut self.sprite, file);
            pack_premultiplied_argb32(&self.sprite, &mut self.pixel_bytes);
            let side = self.side as u16;
            conn.put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                side,
                side,
                0,
                0,
                0,
                32,
                &self.pixel_bytes,
            )
            .map_err(|_| X11Error::Lost)?;
        }

        conn.flush().map_err(|_| X11Error::Lost)?;
        self.last = Some(current);
        Ok(())
    }

    fn destroy(self, conn: &RustConnection) {
        let _ = conn.unmap_window(self.window);
        let _ = conn.free_gc(self.gc);
        let _ = conn.destroy_window(self.window);
        let _ = conn.free_colormap(self.colormap);
        let _ = conn.flush();
    }
}

struct X11Backend<'a> {
    conn: RustConnection,
    root: Window,
    fallback_bounds: OutputBounds,
    argb_visual: Visualid,
    atoms: Atoms,
    has_xinput2: bool,
    has_randr: bool,
    compositor_active: bool,
    outputs: Vec<OutputBounds>,
    scale: f64,
    overlay: Option<OverlayWindow<'a>>,
    needs_redraw: bool,
}

impl<'a> X11Backend<'a> {
    fn connect() -> Result<Self, X11Error> {
        let (conn, screen_num) = RustConnection::connect(None).map_err(|_| X11Error::Connect)?;

        // Defense in depth: never treat XWayland as native X11.
        let xwayland = conn
            .query_extension(b"XWAYLAND")
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?;
        if xwayland.present {
            return Err(X11Error::XWayland);
        }

        let screen = &conn.setup().roots[screen_num];
        let root = screen.root;
        let fallback_bounds = OutputBounds {
            origin: (0, 0),
            size: (
                i32::from(screen.width_in_pixels),
                i32::from(screen.height_in_pixels),
            ),
        };

        // Mandatory safety #1: 32-bit ARGB TrueColor visual.
        let argb_visual = find_argb32_visual(screen).ok_or(X11Error::UnsafeOverlay)?;

        // Mandatory safety #2: XShape >= 1.1 for click-through input region.
        let shape_ext = conn
            .query_extension(b"SHAPE")
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?;
        if !shape_ext.present {
            return Err(X11Error::UnsafeOverlay);
        }
        let shape_ver = shape::query_version(&conn)
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?;
        if !supports_input_shape(shape_ver.major_version, shape_ver.minor_version) {
            return Err(X11Error::UnsafeOverlay);
        }

        // Mandatory safety #3: XFixes + active compositing manager (_NET_WM_CM_S<screen>).
        let xfixes_ext = conn
            .query_extension(b"XFIXES")
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?;
        if !xfixes_ext.present {
            return Err(X11Error::UnsafeOverlay);
        }
        xfixes::query_version(&conn, 5, 0)
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?;

        let atoms = Atoms::intern(&conn, screen_num).map_err(|_| X11Error::Connect)?;

        xfixes::select_selection_input(
            &conn,
            root,
            atoms.cm_selection,
            xfixes::SelectionEventMask::SET_SELECTION_OWNER
                | xfixes::SelectionEventMask::SELECTION_WINDOW_DESTROY
                | xfixes::SelectionEventMask::SELECTION_CLIENT_CLOSE,
        )
        .map_err(|_| X11Error::Connect)?;

        let cm_owner = conn
            .get_selection_owner(atoms.cm_selection)
            .map_err(|_| X11Error::Connect)?
            .reply()
            .map_err(|_| X11Error::Connect)?
            .owner;
        if cm_owner == NONE {
            return Err(X11Error::UnsafeOverlay);
        }

        // Watch root property changes (for Xft.dpi updates).
        let _ = conn.change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        );

        // Optional RandR for multi-monitor geometry and hotplug events.
        let has_randr = conn
            .query_extension(b"RANDR")
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|ext| ext.present)
            && randr::query_version(&conn, 1, 5)
                .ok()
                .and_then(|c| c.reply().ok())
                .is_some();
        if has_randr {
            let _ = randr::select_input(
                &conn,
                root,
                randr::NotifyMask::SCREEN_CHANGE
                    | randr::NotifyMask::CRTC_CHANGE
                    | randr::NotifyMask::OUTPUT_CHANGE,
            );
        }

        // Optional XInput2 RawMotion for zero-polling motion wakeups (never grabs!).
        let has_xinput2 = conn
            .query_extension(b"XInputExtension")
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|ext| ext.present)
            && xinput::xi_query_version(&conn, 2, 0)
                .ok()
                .and_then(|c| c.reply().ok())
                .is_some_and(|v| v.major_version >= 2);
        if has_xinput2 {
            let mask = xinput::EventMask {
                deviceid: u16::from(xinput::Device::ALL_MASTER),
                mask: vec![xinput::XIEventMask::RAW_MOTION],
            };
            let _ = xinput::xi_select_events(&conn, root, &[mask]);
        }

        conn.flush().map_err(|_| X11Error::Connect)?;

        let mut backend = Self {
            conn,
            root,
            fallback_bounds,
            argb_visual,
            atoms,
            has_xinput2,
            has_randr,
            compositor_active: true,
            outputs: vec![fallback_bounds],
            scale: 1.0,
            overlay: None,
            needs_redraw: false,
        };
        backend.refresh_outputs();
        backend.refresh_scale();
        Ok(backend)
    }

    fn refresh_outputs(&mut self) {
        if !self.has_randr {
            self.outputs = vec![self.fallback_bounds];
            return;
        }
        let Some(res) = randr::get_screen_resources_current(&self.conn, self.root)
            .ok()
            .and_then(|c| c.reply().ok())
        else {
            self.outputs = vec![self.fallback_bounds];
            return;
        };

        let mut active = Vec::new();
        for &crtc in &res.crtcs {
            if let Ok(cookie) = randr::get_crtc_info(&self.conn, crtc, res.config_timestamp)
                && let Ok(info) = cookie.reply()
                && info.width > 0
                && info.height > 0
                && !info.outputs.is_empty()
            {
                active.push(OutputBounds {
                    origin: (i32::from(info.x), i32::from(info.y)),
                    size: (i32::from(info.width), i32::from(info.height)),
                });
            }
        }
        self.outputs = if active.is_empty() {
            vec![self.fallback_bounds]
        } else {
            active
        };
    }

    fn refresh_scale(&mut self) {
        let dpi = self
            .conn
            .get_property(
                false,
                self.root,
                AtomEnum::RESOURCE_MANAGER,
                AtomEnum::STRING,
                0,
                16 * 1024,
            )
            .ok()
            .and_then(|c| c.reply().ok())
            .and_then(|reply| String::from_utf8(reply.value).ok())
            .and_then(|text| parse_xft_dpi(&text));
        self.scale = dpi_to_scale(dpi);
    }

    fn query_pointer(&self) -> Result<LogicalPoint, X11Error> {
        let reply = self
            .conn
            .query_pointer(self.root)
            .map_err(|_| X11Error::Lost)?
            .reply()
            .map_err(|_| X11Error::Lost)?;
        Ok(LogicalPoint::new(
            f64::from(reply.root_x) / self.scale,
            f64::from(reply.root_y) / self.scale,
        ))
    }

    fn drain_events(&mut self) -> Result<bool, X11Error> {
        let mut saw_motion = false;
        let mut refresh_outputs = false;
        let mut refresh_scale = false;

        while let Some(event) = self.conn.poll_for_event().map_err(|_| X11Error::Lost)? {
            match event {
                X11Event::XinputRawMotion(_) => saw_motion = true,
                X11Event::XfixesSelectionNotify(ev) if ev.selection == self.atoms.cm_selection => {
                    self.compositor_active = ev.owner != NONE;
                    if !self.compositor_active {
                        self.hide();
                    }
                }
                X11Event::RandrScreenChangeNotify(_) | X11Event::RandrNotify(_) => {
                    refresh_outputs = true;
                }
                X11Event::PropertyNotify(ev)
                    if ev.window == self.root
                        && ev.atom == u32::from(AtomEnum::RESOURCE_MANAGER) =>
                {
                    refresh_scale = true;
                }
                X11Event::Expose(ev)
                    if self.overlay.as_ref().is_some_and(|o| o.window == ev.window) =>
                {
                    self.needs_redraw = true;
                }
                X11Event::DestroyNotify(ev)
                    if self.overlay.as_ref().is_some_and(|o| o.window == ev.window) =>
                {
                    self.overlay = None;
                }
                _ => {}
            }
        }

        if refresh_outputs {
            self.refresh_outputs();
        }
        if refresh_scale {
            self.refresh_scale();
        }
        Ok(saw_motion)
    }

    fn hide(&mut self) {
        if let Some(overlay) = self.overlay.take() {
            overlay.destroy(&self.conn);
        }
        self.needs_redraw = false;
    }

    fn present(&mut self, sprites: &Sprites, pose: Option<Pose<'a>>) -> Result<(), X11Error> {
        if !self.compositor_active {
            self.hide();
            return Ok(());
        }

        let Some(pose) = pose else {
            self.hide();
            return Ok(());
        };

        let Some((x, y, side)) = place_on_outputs(&self.outputs, self.scale, pose, LOGICAL_SIZE)
        else {
            self.hide();
            return Ok(());
        };

        if self.overlay.as_ref().is_none_or(|o| o.side != side) {
            self.hide();
            self.overlay = Some(OverlayWindow::create(
                &self.conn,
                self.root,
                self.argb_visual,
                &self.atoms,
                side,
            )?);
            self.needs_redraw = true;
        }

        let force = self.needs_redraw;
        self.needs_redraw = false;
        if let Some(overlay) = self.overlay.as_mut() {
            overlay.draw(&self.conn, sprites, pose.file, x, y, force)?;
        }
        Ok(())
    }

    fn as_fd(&self) -> BorrowedFd<'_> {
        self.conn.stream().as_fd()
    }
}

impl Drop for X11Backend<'_> {
    fn drop(&mut self) {
        self.hide();
    }
}

pub fn run(
    locale: &Localizer,
    pet: &pawser_animation::Pet,
    sprites: &Sprites,
    stop: &Arc<AtomicBool>,
) -> Result<(), &'static str> {
    let mut x11 = X11Backend::connect().map_err(|e| e.locale_key())?;

    let bus = DbusConnection::new_session().map_err(|_| "control-error")?;
    if bus
        .request_name(control::NAME, false, false, true)
        .map_err(|_| "control-error")?
        != RequestNameReply::PrimaryOwner
    {
        return Err("daemon-x11");
    }

    let lock = ScreenLock::watch(&bus).map_err(|_| "lock-unavailable")?;
    let mut life = Lifecycle {
        locked: lock.active(&bus).map_err(|_| "lock-unavailable")?,
        paused: false,
    };

    let mut player = Player::new(pet, Default::default());
    let start = Instant::now();
    let mut ready = false;
    let mut next: Option<Timestamp> = None;

    if life.tracking() {
        let at = Timestamp::from_duration(start.elapsed());
        let initial = x11.query_pointer().map_err(|e| e.locale_key())?;
        eprintln!("{}", locale.message("daemon-x11-connected", None));
        ready = true;
        let pose = player.handle(CoreEvent::PointerMoved {
            at,
            position: initial,
        });
        x11.present(sprites, pose).map_err(|e| e.locale_key())?;
        next = pose.and_then(|p| p.next_update_at);
    }

    while !stop.load(Ordering::Relaxed) {
        let mut wait = next
            .map_or(IDLE_POLL_CAP, |t| {
                t.as_duration().saturating_sub(start.elapsed())
            })
            .min(IDLE_POLL_CAP);
        if life.tracking() && !x11.has_xinput2 {
            wait = wait.min(FALLBACK_POLL_INTERVAL);
        }

        let x11_fd = x11.as_fd();
        let dbus_watch = bus.channel().watch();
        // SAFETY: `dbus_watch.fd` is owned by `bus` for the duration of this loop iteration.
        let dbus_fd = unsafe { BorrowedFd::borrow_raw(dbus_watch.fd) };
        let mut fds = [
            PollFd::new(&x11_fd, PollFlags::IN),
            PollFd::new(&dbus_fd, PollFlags::IN),
        ];
        if let Ok(timeout) = wait.try_into() {
            let _ = poll(&mut fds, Some(&timeout));
        }

        let was_tracking = life.tracking();
        let saw_motion = x11.drain_events().map_err(|e| e.locale_key())?;

        // Drain all queued D-Bus lock and control messages.
        let _ = bus.channel().read_write(Some(Duration::ZERO));
        let mut step_tracking = was_tracking;
        while let Some(msg) = bus.channel().pop_message() {
            match lock.change(&msg) {
                Ok(Some(locked)) => life.locked = locked,
                Err(_) => {
                    x11.hide();
                    return Err("lock-unavailable");
                }
                Ok(None) => {}
            }
            if msg.msg_type() == MessageType::MethodCall
                && let Some(command) = Command::from_call(&msg)
            {
                match command {
                    Command::Quit => {
                        x11.hide();
                        reply_control(&bus, msg, "quitting")?;
                        return Ok(());
                    }
                    Command::Pause => life.paused = true,
                    Command::Resume => life.paused = false,
                    Command::Status => {}
                }
                if step_tracking && !life.tracking() {
                    let at = Timestamp::from_duration(start.elapsed());
                    player.handle(CoreEvent::SourceLost { at });
                    x11.hide();
                    ready = false;
                    next = None;
                } else if !step_tracking && life.tracking() {
                    life.locked = lock.active(&bus).map_err(|_| "lock-unavailable")?;
                }
                step_tracking = life.tracking();
                reply_control(&bus, msg, life.status(ready && x11.compositor_active))?;
            }
        }

        let at = Timestamp::from_duration(start.elapsed());
        if step_tracking && !life.tracking() {
            player.handle(CoreEvent::SourceLost { at });
            x11.hide();
            ready = false;
            next = None;
            continue;
        }
        if !step_tracking && life.tracking() {
            life.locked = lock.active(&bus).map_err(|_| "lock-unavailable")?;
        }
        if !life.tracking() {
            continue;
        }

        if !x11.compositor_active {
            if ready {
                player.handle(CoreEvent::SourceLost { at });
                ready = false;
                next = None;
            }
            x11.hide();
            continue;
        }

        let event = if !ready || saw_motion || !x11.has_xinput2 {
            let position = x11.query_pointer().map_err(|e| e.locale_key())?;
            if !ready {
                eprintln!("{}", locale.message("daemon-x11-connected", None));
                ready = true;
            }
            CoreEvent::PointerMoved { at, position }
        } else {
            CoreEvent::Tick { at }
        };

        let pose = player.handle(event);
        x11.present(sprites, pose).map_err(|e| e.locale_key())?;
        next = pose.and_then(|p| p.next_update_at);
    }

    x11.hide();
    Ok(())
}

fn reply_control(
    bus: &DbusConnection,
    msg: dbus::Message,
    status: &str,
) -> Result<(), &'static str> {
    bus.send(msg.method_return().append1(status))
        .map_err(|_| "control-error")?;
    bus.channel().flush();
    Ok(())
}

fn find_argb32_visual(screen: &Screen) -> Option<Visualid> {
    screen
        .allowed_depths
        .iter()
        .find(|d| d.depth == 32)
        .and_then(|d| {
            d.visuals.iter().find(|v| {
                v.class == VisualClass::TRUE_COLOR
                    && v.red_mask == 0x00ff_0000
                    && v.green_mask == 0x0000_ff00
                    && v.blue_mask == 0x0000_00ff
            })
        })
        .map(|v| v.visual_id)
}

fn supports_input_shape(major: u16, minor: u16) -> bool {
    major > 1 || (major == 1 && minor >= 1)
}

fn parse_xft_dpi(resource_manager: &str) -> Option<f64> {
    for line in resource_manager.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Xft.dpi:")
            && let Ok(dpi) = rest.trim().parse::<f64>()
            && dpi.is_finite()
            && (48.0..=480.0).contains(&dpi)
        {
            return Some(dpi);
        }
    }
    None
}

fn dpi_to_scale(dpi: Option<f64>) -> f64 {
    dpi.map_or(1.0, |v| (v / 96.0).clamp(1.0, 4.0))
}

/// Convert premultiplied RGBA pixels from tiny-skia into little-endian X11 ARGB32 (BGRA bytes).
fn pack_premultiplied_argb32(sprite: &Pixmap, out: &mut [u8]) {
    for (dst, src) in out.as_chunks_mut::<4>().0.iter_mut().zip(sprite.pixels()) {
        *dst = u32::from_be_bytes([src.alpha(), src.red(), src.green(), src.blue()]).to_ne_bytes();
    }
}

/// Place Mochi in X11 physical pixels using the shared logical `OutputBounds` rules.
fn place_on_outputs(
    outputs: &[OutputBounds],
    scale: f64,
    pose: Pose<'_>,
    logical_size: u32,
) -> Option<(i32, i32, u32)> {
    let side = ((f64::from(logical_size) * scale).round() as u32).max(1);
    let side_i32 = i32::try_from(side).ok()?;
    let ptr_x = (pose.pointer.x * scale).round() as i32;
    let ptr_y = (pose.pointer.y * scale).round() as i32;

    outputs.iter().find_map(|output| {
        if output.size.0 < side_i32 || output.size.1 < side_i32 {
            return None;
        }
        // Select the active CRTC in exact X11 physical half-open bounds to avoid
        // fractional-scale rounding gaps on non-divisible widths (e.g. 1366 px at 150%).
        let end_x = output.origin.0.checked_add(output.size.0)?;
        let end_y = output.origin.1.checked_add(output.size.1)?;
        if !(output.origin.0..end_x).contains(&ptr_x) || !(output.origin.1..end_y).contains(&ptr_y)
        {
            return None;
        }

        let logical_w = (f64::from(output.size.0) / scale).floor() as i32;
        let logical_h = (f64::from(output.size.1) / scale).floor() as i32;
        if logical_w < i32::try_from(logical_size).ok()?
            || logical_h < i32::try_from(logical_size).ok()?
        {
            return None;
        }
        let local_logical_x =
            (f64::from(ptr_x - output.origin.0) / scale).clamp(0.0, f64::from(logical_w) - 0.001);
        let local_logical_y =
            (f64::from(ptr_y - output.origin.1) / scale).clamp(0.0, f64::from(logical_h) - 0.001);
        let local_pose = Pose {
            pointer: LogicalPoint::new(local_logical_x, local_logical_y),
            ..pose
        };
        let (lx, ly) = OutputBounds {
            origin: (0, 0),
            size: (logical_w, logical_h),
        }
        .place(local_pose, logical_size)?;

        let max_x = end_x - side_i32;
        let max_y = end_y - side_i32;
        let px = (output.origin.0 + (f64::from(lx) * scale).round() as i32)
            .clamp(output.origin.0, max_x);
        let py = (output.origin.1 + (f64::from(ly) * scale).round() as i32)
            .clamp(output.origin.1, max_y);

        // Keep the actual pointer pixel outside the overlay window rectangle.
        if (px..px + side_i32).contains(&ptr_x) && (py..py + side_i32).contains(&ptr_y) {
            return None;
        }
        Some((px, py, side))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pawser_core::BehaviorState;

    fn sample_pose(x: f64, y: f64) -> Pose<'static> {
        Pose {
            pointer: LogicalPoint::new(x, y),
            anchor: [64, 118],
            file: "idle-0-right.png",
            state: BehaviorState::Idle,
            next_update_at: None,
        }
    }

    #[test]
    fn shape_version_requires_at_least_1_1_for_input_region() {
        assert!(!supports_input_shape(1, 0));
        assert!(supports_input_shape(1, 1));
        assert!(supports_input_shape(2, 0));
    }

    #[test]
    fn parses_xft_dpi_and_clamps_scale() {
        assert_eq!(
            parse_xft_dpi("Xft.antialias:\t1\nXft.dpi:\t144\n"),
            Some(144.0)
        );
        assert_eq!(dpi_to_scale(Some(144.0)), 1.5);
        assert_eq!(dpi_to_scale(None), 1.0);
        assert_eq!(parse_xft_dpi("Xft.dpi: 0\n"), None);
        assert_eq!(dpi_to_scale(Some(960.0)), 4.0);
    }

    #[test]
    fn places_sprite_across_multi_monitor_x11_outputs_and_scales_consistently() {
        let outputs = [
            OutputBounds {
                origin: (0, 0),
                size: (1920, 1080),
            },
            OutputBounds {
                origin: (1920, 120),
                size: (1920, 1080),
            },
        ];

        // 150% DPI scaling: 64 logical px -> 96 X11 px, logical (100, 200) -> X11 (150, 300).
        let (x, y, side) = place_on_outputs(&outputs, 1.5, sample_pose(100.0, 200.0), 64).unwrap();
        assert_eq!(side, 96);
        assert!(x >= 0 && x + side as i32 <= 1920);
        assert!(y >= 0 && y + side as i32 <= 1080);
        assert!(x + side as i32 <= 150 || x >= 150);

        // Near left edge of second monitor at 100% scale: flips to right side of pointer.
        let (x2, y2, side2) =
            place_on_outputs(&outputs, 1.0, sample_pose(1925.0, 300.0), 64).unwrap();
        assert_eq!(side2, 64);
        assert!(x2 >= 1925 + 8);
        assert!(x2 + 64 <= 3840);
        assert!(y2 >= 120 && y2 + 64 <= 1200);

        // Dead space above second monitor returns None (surface hides).
        assert_eq!(
            place_on_outputs(&outputs, 1.0, sample_pose(2000.0, 50.0), 64),
            None
        );
    }

    #[test]
    fn fractional_scale_handles_odd_width_and_negative_origins_without_seam_gaps() {
        let outputs = [
            OutputBounds {
                origin: (-1366, -120),
                size: (1366, 768),
            },
            OutputBounds {
                origin: (0, 0),
                size: (1366, 768),
            },
        ];
        // Rightmost pixel of negative-origin monitor (-1) and leftmost of second monitor (0).
        for px in [-1366, -1, 0, 1365] {
            let py = if px < 0 { 100 } else { 200 };
            let pose = sample_pose(f64::from(px) / 1.5, f64::from(py) / 1.5);
            let (x, y, side) = place_on_outputs(&outputs, 1.5, pose, 64).expect("valid placement");
            assert_eq!(side, 96);
            assert!(!(x..x + 96).contains(&px) || !(y..y + 96).contains(&py));
        }
        // Out of bounds past second monitor hides the surface.
        assert_eq!(
            place_on_outputs(&outputs, 1.5, sample_pose(1366.0 / 1.5, 200.0 / 1.5), 64),
            None
        );
    }

    #[test]
    fn argb32_visual_selection_rejects_24_bit_only_screens() {
        let visual24 = xproto::Visualtype {
            visual_id: 0x21,
            class: VisualClass::TRUE_COLOR,
            bits_per_rgb_value: 8,
            colormap_entries: 256,
            red_mask: 0x00ff_0000,
            green_mask: 0x0000_ff00,
            blue_mask: 0x0000_00ff,
        };
        let visual32 = xproto::Visualtype {
            visual_id: 0x42,
            ..visual24
        };
        let mut screen = Screen {
            root: 1,
            default_colormap: 1,
            white_pixel: 0xffffff,
            black_pixel: 0,
            current_input_masks: EventMask::NO_EVENT,
            width_in_pixels: 800,
            height_in_pixels: 600,
            width_in_millimeters: 200,
            height_in_millimeters: 150,
            min_installed_maps: 1,
            max_installed_maps: 1,
            root_visual: 0x21,
            backing_stores: xproto::BackingStore::NOT_USEFUL,
            save_unders: false,
            root_depth: 24,
            allowed_depths: vec![xproto::Depth {
                depth: 24,
                visuals: vec![visual24],
            }],
        };
        assert_eq!(find_argb32_visual(&screen), None);

        screen.allowed_depths.push(xproto::Depth {
            depth: 32,
            visuals: vec![visual32],
        });
        assert_eq!(find_argb32_visual(&screen), Some(0x42));
    }

    #[test]
    fn packs_premultiplied_rgba_to_native_argb32_preserving_transparency() {
        let mut pixmap = Pixmap::new(2, 1).unwrap();
        pixmap.pixels_mut()[0] = tiny_skia::ColorU8::from_rgba(0, 0, 0, 0).premultiply();
        pixmap.pixels_mut()[1] =
            tiny_skia::ColorU8::from_rgba(0x11, 0x22, 0x33, 0xff).premultiply();
        let mut out = [0u8; 8];
        pack_premultiplied_argb32(&pixmap, &mut out);
        assert_eq!(&out[0..4], &[0, 0, 0, 0]);
        assert_eq!(
            u32::from_ne_bytes(out[4..8].try_into().unwrap()),
            0xff11_2233
        );
    }
}
