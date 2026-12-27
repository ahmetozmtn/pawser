mod control;
mod kwin;
mod lock;
mod overlay;
mod session;
mod x11;

use control::{Command, Lifecycle};
use kwin::{Event, Source};
use lock::ScreenLock;
use pawser_animation::Player;
use pawser_core::{CoreEvent, Timestamp};
use pawser_i18n::Localizer;
use pawser_renderer::Sprites;
use session::Session;
use std::{
    fs,
    path::Path,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

fn run(locale: &Localizer) -> Result<(), &'static str> {
    let session = session::current();
    match session {
        Session::KdeWayland | Session::X11 => (),
        Session::GnomeWayland => return Err("daemon-gnome"),
        Session::Unsupported => return Err("daemon-session"),
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pets/mochi");
    let (pet, sprites) = Sprites::load(
        &fs::read(root.join("pet.json")).unwrap_or_default(),
        |name| fs::read(root.join(name)).ok(),
    )
    .map_err(|_| "pet-manifest-invalid")?;
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(sig, stop.clone()).map_err(|_| "status-unavailable")?;
    }
    if session == Session::X11 {
        return x11::run(locale, &pet, &sprites, &stop);
    }
    let mut player = Player::new(&pet, Default::default());
    let (mut source, stream) = Source::connect().map_err(|_| "daemon-kwin")?;
    let mut overlay = overlay::Overlay::new(stream).map_err(|_| "daemon-overlay")?;
    let lock = ScreenLock::watch(source.bus()).map_err(|_| "lock-unavailable")?;
    let mut life = Lifecycle {
        locked: lock.active(source.bus()).map_err(|_| "lock-unavailable")?,
        paused: false,
    };
    if life.tracking() {
        source.enable().map_err(|_| "daemon-kwin")?;
    }
    let start = Instant::now();
    let mut last_seen = start;
    let mut ready = false;
    let mut next: Option<Timestamp> = None;
    while !stop.load(Ordering::Relaxed) {
        let wait = next
            .map_or(Duration::MAX, |t| {
                t.as_duration().saturating_sub(start.elapsed())
            })
            .min(Duration::from_millis(500));
        let incoming = source.receive(&lock, wait).map_err(|_| "daemon-lost")?;
        let now = Instant::now();
        let at = Timestamp::from_duration(now.duration_since(start));
        let was_tracking = life.tracking();
        let mut reply = None;
        let mut event = CoreEvent::Tick { at };
        match incoming {
            Event::Control(command, msg) => {
                match command {
                    Command::Quit => {
                        overlay
                            .present(&sprites, None)
                            .map_err(|_| "daemon-overlay")?;
                        source.disable().map_err(|_| "daemon-kwin")?;
                        source.reply(msg, "quitting").map_err(|_| "control-error")?;
                        return Ok(());
                    }
                    Command::Pause => life.paused = true,
                    Command::Resume => life.paused = false,
                    Command::Status => (),
                }
                reply = Some(msg);
            }
            Event::Lock(value) => life.locked = value,
            Event::LockUnavailable => return Err("lock-unavailable"),
            Event::Position(position) if was_tracking => {
                if !ready {
                    eprintln!("{}", locale.message("daemon-connected", None));
                    ready = true;
                }
                last_seen = now;
                event = CoreEvent::PointerMoved { at, position };
            }
            Event::Alive if ready => last_seen = now,
            _ => (),
        }
        if was_tracking && !life.tracking() {
            player.handle(CoreEvent::SourceLost { at });
            overlay
                .present(&sprites, None)
                .map_err(|_| "daemon-overlay")?;
            source.disable().map_err(|_| "daemon-kwin")?;
            ready = false;
            next = None;
        } else if !was_tracking && life.tracking() {
            // A queued unlock or resume must never override a newer screen lock.
            life.locked = lock.active(source.bus()).map_err(|_| "lock-unavailable")?;
            if life.tracking() {
                source.enable().map_err(|_| "daemon-kwin")?;
                last_seen = now;
            }
        }
        if let Some(msg) = reply {
            source
                .reply(msg, life.status(ready))
                .map_err(|_| "control-error")?;
        }
        if !life.tracking() {
            continue;
        }
        if now.duration_since(last_seen) >= Duration::from_secs(4) {
            player.handle(CoreEvent::SourceLost { at });
            return Err("daemon-lost");
        }
        let pose = player.handle(event);
        overlay
            .present(&sprites, pose)
            .map_err(|_| "daemon-overlay")?;
        next = pose.and_then(|p| p.next_update_at);
    }
    Ok(())
}

fn main() -> ExitCode {
    let locale = Localizer::new("system");
    let mut args = std::env::args_os().skip(1);
    let result = match args.next() {
        None => run(&locale).map(|_| None),
        Some(arg) => match (arg.to_str(), args.next()) {
            (Some("--help" | "-h"), None) => Ok(Some("control-help")),
            (Some(value), None) => Command::parse(value)
                .ok_or("control-help")
                .and_then(Command::send)
                .map(Some),
            _ => Err("control-help"),
        },
    };
    match result {
        Ok(Some(key)) => println!("{}", locale.message(key, None)),
        Ok(None) => (),
        Err(key) => {
            eprintln!("{}", locale.message(key, None));
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
