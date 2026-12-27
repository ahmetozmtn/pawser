use pawser_animation::{Pet, Player};
use pawser_core::{BehaviorState::*, CoreEvent, LogicalPoint, Timestamp};
use pawser_renderer::Sprites;
use std::{fs, path::Path, sync::LazyLock, time::Duration};
use tiny_skia::Pixmap;

static MOCHI: LazyLock<(Pet, Sprites)> = LazyLock::new(|| {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/pets/mochi");
    Sprites::load(&fs::read(root.join("pet.json")).unwrap(), |name| {
        fs::read(root.join(name)).ok()
    })
    .unwrap()
});

fn moved(ms: u64, x: f64) -> CoreEvent {
    CoreEvent::PointerMoved {
        at: Timestamp::from_millis(ms),
        position: LogicalPoint::new(x, 80.),
    }
}

fn tick(ms: u64) -> CoreEvent {
    CoreEvent::Tick {
        at: Timestamp::from_millis(ms),
    }
}

#[test]
fn repeatable_states_frames_and_pixels_at_all_sizes() {
    let cases = [
        (moved(0, 100.), Idle, "idle-0-right.png"),
        (moved(100, 110.), Walking, "walk-0-right.png"),
        (moved(190, 120.), Walking, "walk-1-right.png"),
        (moved(240, 160.), Running, "run-0-right.png"),
        (tick(295), Running, "run-1-right.png"),
        (tick(440), Idle, "idle-0-right.png"),
        (tick(3240), Resting, "rest-0-right.png"),
        (tick(15240), Sleeping, "sleep-0-right.png"),
        (tick(17840), Sleeping, "sleep-0-right.png"),
        (moved(18000, 150.), Waking, "wake-0-left.png"),
        (tick(18065), Waking, "wake-1-left.png"),
        (moved(18150, 135.), Waking, "wake-2-left.png"),
        (tick(18250), Walking, "walk-0-left.png"),
    ];
    let (pet, sprites) = &*MOCHI;
    for size in [32, 48, 64] {
        let mut a = Player::new(pet, Default::default());
        let mut b = Player::new(pet, Default::default());
        let mut layer = Pixmap::new(200, 100).unwrap();
        for (event, state, file) in cases {
            let pose = a.handle(event).unwrap();
            let other = b.handle(event);
            assert_eq!(Some(pose), other);
            assert_eq!((pose.state, pose.file), (state, file));
            let mut clean = Pixmap::new(200, 100).unwrap();
            sprites.draw(&mut layer, Some(pose), size);
            sprites.draw(&mut clean, other, size);
            assert!(layer.data() == clean.data());
            let origin = pose.top_left(size);
            let mut count = 0;
            for (i, p) in layer.pixels().iter().enumerate() {
                if p.alpha() == 0 {
                    continue;
                }
                count += 1;
                let x = (i % 200) as f64;
                let y = (i / 200) as f64;
                assert!(x >= origin.x.floor() && x < pose.pointer.x - 7.);
                assert!(y >= origin.y.floor() && y < (origin.y + f64::from(size)).ceil());
            }
            assert!(count > size * size / 5);
        }
        let lost = a.handle(CoreEvent::SourceLost {
            at: Timestamp::from_secs(19),
        });
        assert!(lost.is_none());
        sprites.draw(&mut layer, lost, size);
        assert!(layer.data().iter().all(|v| *v == 0));
        assert_eq!(
            a.handle(moved(20000, 120.)).unwrap().file,
            "idle-0-right.png"
        );
    }
}

#[test]
fn direction_and_invalid_events_do_not_restart_the_clip() {
    let mut player = Player::new(&MOCHI.0, Default::default());
    player.handle(moved(0, 100.));
    player.handle(moved(100, 110.));
    let before = player
        .handle(CoreEvent::Tick {
            at: Timestamp::from_duration(Duration::from_micros(189999)),
        })
        .unwrap();
    assert_eq!(before.file, "walk-0-right.png");
    assert_eq!(before.next_update_at, Some(Timestamp::from_millis(190)));
    let left = player.handle(moved(190, 100.)).unwrap();
    assert_eq!(left.file, "walk-1-left.png");
    assert_eq!(player.handle(tick(180)), Some(left));
    assert_eq!(player.handle(moved(90000, f64::NAN)), Some(left));
    let last = player.handle(tick(389)).unwrap();
    assert_eq!(last.next_update_at, Some(Timestamp::from_millis(390)));
}

#[test]
fn late_update_preserves_sleep_phase_and_deadline() {
    let mut player = Player::new(&MOCHI.0, Default::default());
    player.handle(moved(0, 100.));
    player.handle(moved(100, 110.));
    let late = player.handle(tick(16000)).unwrap();
    assert_eq!(late.file, "sleep-1-right.png");
    assert_eq!(late.next_update_at, Some(Timestamp::from_millis(16400)));
}

#[test]
fn layer_pixels_match_the_offscreen_pose_without_double_translation() {
    let (pet, sprites) = &*MOCHI;
    let mut player = Player::new(pet, Default::default());
    let mut layer = Pixmap::new(64, 64).unwrap();
    let mut scene = Pixmap::new(200, 100).unwrap();
    for event in [moved(0, 100.), moved(100, 90.), tick(15100)] {
        let pose = player.handle(event).unwrap();
        let origin = pose.top_left(64);
        sprites.draw(&mut scene, Some(pose), 64);
        sprites.draw_sprite(&mut layer, pose.file);
        for (row, pixels) in layer.pixels().as_chunks::<64>().0.iter().enumerate() {
            let start = (origin.y as usize + row) * 200 + origin.x as usize;
            assert_eq!(pixels, &scene.pixels()[start..start + 64]);
        }
    }
    sprites.draw_sprite(&mut layer, "missing.png");
    assert!(layer.data().iter().all(|v| *v == 0));
}

#[test]
fn m2_reactions_render_repeatably_and_clear_on_source_loss() {
    let cases = [
        (moved(0, 100.), Idle, "idle-0-right.png"),
        (
            CoreEvent::ButtonPressed {
                at: Timestamp::from_millis(20),
                button: 1,
            },
            Idle,
            "idle-0-right.png",
        ),
        (
            CoreEvent::ButtonReleased {
                at: Timestamp::from_millis(40),
                button: 1,
            },
            Swatting,
            "swat-0-right.png",
        ),
        (tick(120), Swatting, "swat-1-right.png"),
        (tick(360), Idle, "idle-0-right.png"),
        (
            CoreEvent::ButtonPressed {
                at: Timestamp::from_millis(400),
                button: 1,
            },
            Idle,
            "idle-0-right.png",
        ),
        (moved(440, 120.), Holding, "hold-0-right.png"),
        (tick(580), Holding, "hold-1-right.png"),
        (
            CoreEvent::ButtonSourceLost {
                at: Timestamp::from_millis(600),
            },
            Idle,
            "idle-0-right.png",
        ),
        (
            CoreEvent::Scrolled {
                at: Timestamp::from_millis(620),
                delta_x: 0.0,
                delta_y: -1.0,
            },
            Rolling,
            "roll-0-right.png",
        ),
        (tick(700), Rolling, "roll-1-right.png"),
        (tick(1_100), Idle, "idle-0-right.png"),
        (moved(1_150, 160.), Walking, "walk-0-right.png"),
        (moved(1_200, 120.), Running, "run-0-left.png"),
        (moved(1_250, 160.), Running, "run-0-right.png"),
        (moved(1_300, 120.), Running, "run-1-left.png"),
        (moved(1_350, 160.), Dizzy, "dizzy-0-right.png"),
        (tick(1_430), Dizzy, "dizzy-1-right.png"),
        (tick(1_990), Idle, "idle-0-right.png"),
    ];
    let (pet, sprites) = &*MOCHI;
    for size in [32, 48, 64] {
        let mut a = Player::new(pet, Default::default());
        let mut b = Player::new(pet, Default::default());
        let mut layer = Pixmap::new(240, 120).unwrap();
        for (event, state, file) in cases {
            let pose = a.handle(event).unwrap();
            let other = b.handle(event);
            assert_eq!(Some(pose), other);
            assert_eq!((pose.state, pose.file), (state, file));
            let mut clean = Pixmap::new(240, 120).unwrap();
            sprites.draw(&mut layer, Some(pose), size);
            sprites.draw(&mut clean, other, size);
            assert!(layer.data() == clean.data());
            assert!(layer.pixels().iter().any(|p| p.alpha() > 0));
        }
        let lost = a.handle(CoreEvent::SourceLost {
            at: Timestamp::from_secs(3),
        });
        assert!(lost.is_none());
        sprites.draw(&mut layer, lost, size);
        assert!(layer.data().iter().all(|v| *v == 0));
    }
}
