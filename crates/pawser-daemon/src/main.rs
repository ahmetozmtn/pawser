mod kwin;
mod overlay;
mod session;

use kwin::{Event, Source};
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
    match session::current() {
        Session::KdeWayland => (),
        Session::GnomeWayland => return Err("daemon-gnome"),
        Session::X11 => return Err("daemon-x11"),
        Session::Unsupported => return Err("daemon-session"),
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pets/mochi");
    let (pet, sprites) = Sprites::load(
        &fs::read(root.join("pet.json")).unwrap_or_default(),
        |name| fs::read(root.join(name)).ok(),
    )
    .map_err(|_| "pet-manifest-invalid")?;
    let mut player = Player::new(&pet, Default::default());
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(sig, stop.clone()).map_err(|_| "status-unavailable")?;
    }
    let (source, stream) = Source::connect().map_err(|_| "daemon-kwin")?;
    let mut overlay = overlay::Overlay::new(stream).map_err(|_| "daemon-overlay")?;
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
        let incoming = source.receive(wait);
        let now = Instant::now();
        let at = Timestamp::from_duration(now.duration_since(start));
        let event = match incoming {
            Ok(Event::Position(position)) => {
                if !ready {
                    eprintln!("{}", locale.message("daemon-connected", None));
                    ready = true;
                }
                last_seen = now;
                CoreEvent::PointerMoved { at, position }
            }
            Ok(Event::Alive) if ready => {
                last_seen = now;
                CoreEvent::Tick { at }
            }
            Ok(_) if now.duration_since(last_seen) < Duration::from_secs(4) => {
                CoreEvent::Tick { at }
            }
            _ => {
                player.handle(CoreEvent::SourceLost { at });
                return Err("daemon-lost");
            }
        };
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
    if let Err(key) = run(&locale) {
        eprintln!("{}", locale.message(key, None));
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
