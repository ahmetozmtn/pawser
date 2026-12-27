//! Deterministic replay and boundary tests for `pawser-core` (PW-001 / T01).

use core::time::Duration;
use pawser_core::{
    BehaviorConfig, BehaviorEngine, BehaviorSnapshot, BehaviorState, CoreEvent, Facing,
    LogicalPoint, Timestamp,
};

fn replay(config: BehaviorConfig, events: &[CoreEvent]) -> Vec<BehaviorSnapshot> {
    let mut engine = BehaviorEngine::new(config).expect("valid config");
    events
        .iter()
        .map(|&event| engine.handle_event(event))
        .collect()
}

#[test]
fn deterministic_replay_matches_expected_sequence_across_runs() {
    let config = BehaviorConfig {
        min_movement_distance: 0.5,
        run_enter_speed: 600.0,
        run_exit_speed: 420.0,
        idle_after: Duration::from_millis(200),
        rest_after: Duration::from_millis(3_000),
        sleep_after: Duration::from_millis(10_000),
        wake_duration: Duration::from_millis(250),
    };

    let events = [
        // 0: Initial valid position -> Idle
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(0),
            position: LogicalPoint::new(100.0, 100.0),
        },
        // 1: Identical position -> still Idle (not movement)
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(100),
            position: LogicalPoint::new(100.0, 100.0),
        },
        // 2: Slow move (20 px in 0.2s = 100 px/s) -> Walking right
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(200),
            position: LogicalPoint::new(120.0, 100.0),
        },
        // 3: Fast move (80 px in 0.1s = 800 px/s >= 600) -> Running right
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(300),
            position: LogicalPoint::new(200.0, 100.0),
        },
        // 4: Hysteresis band (50 px in 0.1s = 500 px/s > 420) -> stays Running left
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(400),
            position: LogicalPoint::new(150.0, 100.0),
        },
        // 5: Decelerate (40 px in 0.1s = 400 px/s <= 420) -> Walking left
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(500),
            position: LogicalPoint::new(110.0, 100.0),
        },
        // 6: Stillness reaches idle_after (500 + 200 = 700ms) -> Idle
        CoreEvent::Tick {
            at: Timestamp::from_millis(700),
        },
        // 7: Stillness reaches rest_after (500 + 3000 = 3500ms) -> Resting
        CoreEvent::Tick {
            at: Timestamp::from_millis(3_500),
        },
        // 8: Stillness reaches sleep_after (500 + 10000 = 10500ms) -> Sleeping
        CoreEvent::Tick {
            at: Timestamp::from_millis(10_500),
        },
        // 9: Identical position while sleeping -> stays Sleeping
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(11_000),
            position: LogicalPoint::new(110.0, 100.0),
        },
        // 10: First new movement while sleeping -> Waking
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(12_000),
            position: LogicalPoint::new(130.0, 100.0),
        },
        // 11: Continued movement during wake window (70 px in 0.1s = 700 px/s) -> still Waking
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(12_100),
            position: LogicalPoint::new(200.0, 100.0),
        },
        // 12: Wake window ends at 12_250ms (150ms since 12_100ms < 200ms) -> Running
        CoreEvent::Tick {
            at: Timestamp::from_millis(12_250),
        },
        // 13: Source lost -> Hidden
        CoreEvent::SourceLost {
            at: Timestamp::from_millis(12_300),
        },
        // 14: New first position after reconnect -> Idle (not Running, facing reset)
        CoreEvent::PointerMoved {
            at: Timestamp::from_millis(12_350),
            position: LogicalPoint::new(-50.0, 40.0),
        },
    ];

    let first_run = replay(config, &events);
    let second_run = replay(config, &events);
    assert_eq!(first_run, second_run);

    let expected_states = [
        BehaviorState::Idle,
        BehaviorState::Idle,
        BehaviorState::Walking,
        BehaviorState::Running,
        BehaviorState::Running,
        BehaviorState::Walking,
        BehaviorState::Idle,
        BehaviorState::Resting,
        BehaviorState::Sleeping,
        BehaviorState::Sleeping,
        BehaviorState::Waking,
        BehaviorState::Waking,
        BehaviorState::Running,
        BehaviorState::Hidden,
        BehaviorState::Idle,
    ];

    let actual_states: Vec<BehaviorState> = first_run.iter().map(|s| s.state).collect();
    assert_eq!(actual_states, expected_states);

    assert_eq!(first_run[3].facing, Facing::Right);
    assert_eq!(first_run[4].facing, Facing::Left);
    assert_eq!(first_run[8].next_update_at, None);
    assert_eq!(
        first_run[10].next_update_at,
        Some(Timestamp::from_millis(12_250))
    );
    assert_eq!(
        first_run[12].next_update_at,
        Some(Timestamp::from_millis(12_300))
    );
    assert_eq!(first_run[13].position, None);
    assert_eq!(first_run[13].next_update_at, None);
    assert_eq!(first_run[14].position, Some(LogicalPoint::new(-50.0, 40.0)));
    assert_eq!(first_run[14].facing, Facing::Right);
    assert_eq!(first_run[14].speed_px_per_sec, 0.0);
}

#[test]
fn time_thresholds_transition_strictly_at_boundaries() {
    let config = BehaviorConfig {
        idle_after: Duration::from_millis(200),
        rest_after: Duration::from_millis(3_000),
        sleep_after: Duration::from_millis(10_000),
        wake_duration: Duration::from_millis(250),
        ..BehaviorConfig::default()
    };
    let mut engine = BehaviorEngine::new(config).expect("valid config");

    engine.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(0.0, 0.0));
    let moving = engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(20.0, 0.0));
    assert_eq!(moving.state, BehaviorState::Walking);

    // Around idle_after (100 + 200 = 300ms)
    assert_eq!(
        engine.tick(Timestamp::from_millis(299)).state,
        BehaviorState::Walking
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(300)).state,
        BehaviorState::Idle
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(301)).state,
        BehaviorState::Idle
    );

    // Around rest_after (100 + 3000 = 3100ms)
    assert_eq!(
        engine.tick(Timestamp::from_millis(3_099)).state,
        BehaviorState::Idle
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(3_100)).state,
        BehaviorState::Resting
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(3_101)).state,
        BehaviorState::Resting
    );

    // Around sleep_after (100 + 10000 = 10100ms)
    assert_eq!(
        engine.tick(Timestamp::from_millis(10_099)).state,
        BehaviorState::Resting
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(10_100)).state,
        BehaviorState::Sleeping
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(10_101)).state,
        BehaviorState::Sleeping
    );

    // Single wake movement at 11_000ms -> wake_until = 11_250ms (exceeds idle_after = 200ms)
    let woke = engine.on_pointer_move(Timestamp::from_millis(11_000), LogicalPoint::new(30.0, 0.0));
    assert_eq!(woke.state, BehaviorState::Waking);

    // Around wake_duration (11_000 + 250 = 11_250ms)
    assert_eq!(
        engine.tick(Timestamp::from_millis(11_249)).state,
        BehaviorState::Waking
    );
    let after_wake = engine.tick(Timestamp::from_millis(11_250));
    assert_eq!(after_wake.state, BehaviorState::Idle);
    assert_eq!(
        after_wake.next_update_at,
        Some(Timestamp::from_millis(14_000))
    );
    assert_eq!(
        engine.tick(Timestamp::from_millis(11_251)).state,
        BehaviorState::Idle
    );
}

#[test]
fn run_speed_hysteresis_respects_enter_and_exit_boundaries() {
    let config = BehaviorConfig {
        run_enter_speed: 600.0,
        run_exit_speed: 420.0,
        idle_after: Duration::from_millis(500),
        rest_after: Duration::from_secs(3),
        sleep_after: Duration::from_secs(10),
        wake_duration: Duration::from_millis(250),
        ..BehaviorConfig::default()
    };
    let mut engine = BehaviorEngine::new(config).expect("valid config");

    // Helper: move horizontally by `dx` in 100ms -> speed = dx * 10 px/s.
    let mut x = 0.0;
    let mut t = 0u64;
    engine.on_pointer_move(Timestamp::from_millis(t), LogicalPoint::new(x, 0.0));

    let mut step = |dx: f64| {
        t += 100;
        x += dx;
        engine.on_pointer_move(Timestamp::from_millis(t), LogicalPoint::new(x, 0.0))
    };

    // Below run_enter_speed (599 px/s) -> Walking
    assert_eq!(step(59.9).state, BehaviorState::Walking);
    // Mid-band while Walking (500 px/s) -> stays Walking
    assert_eq!(step(50.0).state, BehaviorState::Walking);
    // Exactly run_enter_speed (600 px/s) -> Running
    assert_eq!(step(60.0).state, BehaviorState::Running);
    // Above run_enter_speed (601 px/s) -> Running
    assert_eq!(step(60.1).state, BehaviorState::Running);
    // Mid-band while Running (500 px/s) -> stays Running
    assert_eq!(step(50.0).state, BehaviorState::Running);
    // Just above run_exit_speed (421 px/s) -> stays Running
    assert_eq!(step(42.1).state, BehaviorState::Running);
    // Exactly run_exit_speed (420 px/s) -> exits to Walking
    assert_eq!(step(42.0).state, BehaviorState::Walking);
    // Below run_exit_speed (419 px/s) -> stays Walking
    assert_eq!(step(41.9).state, BehaviorState::Walking);
    // Mid-band again while Walking (500 px/s) -> stays Walking
    assert_eq!(step(50.0).state, BehaviorState::Walking);
}

#[test]
fn jumping_time_without_intermediate_ticks_preserves_state_transitions() {
    let config = BehaviorConfig {
        run_enter_speed: 600.0,
        run_exit_speed: 420.0,
        idle_after: Duration::from_millis(200),
        rest_after: Duration::from_millis(3_000),
        sleep_after: Duration::from_millis(10_000),
        wake_duration: Duration::from_millis(250),
        ..BehaviorConfig::default()
    };

    // Jump straight from Running past sleep_after, then move -> must wake up.
    let mut engine = BehaviorEngine::new(config).expect("valid config");
    engine.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(0.0, 0.0));
    let running = engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(80.0, 0.0));
    assert_eq!(running.state, BehaviorState::Running);

    let after_long_gap =
        engine.on_pointer_move(Timestamp::from_millis(15_000), LogicalPoint::new(90.0, 0.0));
    assert_eq!(after_long_gap.state, BehaviorState::Waking);

    // Jump straight from Running past idle_after (200ms) with mid-band speed (500 px/s)
    // must NOT keep Running hysteresis across the idle gap.
    let mut engine2 = BehaviorEngine::new(config).expect("valid config");
    engine2.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(0.0, 0.0));
    assert_eq!(
        engine2
            .on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(80.0, 0.0))
            .state,
        BehaviorState::Running
    );
    // 100 px over 200ms = 500 px/s (inside 420..600 hysteresis band), but elapsed == idle_after.
    let resumed =
        engine2.on_pointer_move(Timestamp::from_millis(300), LogicalPoint::new(180.0, 0.0));
    assert_eq!(resumed.state, BehaviorState::Walking);
}

#[test]
fn idle_gap_during_wake_clears_previous_running_speed() {
    let mut engine = BehaviorEngine::default();
    let mut sample =
        |ms, x| engine.on_pointer_move(Timestamp::from_millis(ms), LogicalPoint::new(x, 0.0));
    sample(0, 0.0);
    assert_eq!(sample(16_000, 1.0).state, BehaviorState::Waking);
    // Sprint, stop for idle_after, then resume at 500 px/s before wake ends.
    sample(16_010, 11.0);
    assert_eq!(sample(16_210, 111.0).state, BehaviorState::Waking);
    let resumed = engine.tick(Timestamp::from_millis(16_250));
    assert_eq!(resumed.state, BehaviorState::Walking);
}

#[test]
fn source_loss_clears_state_and_does_not_leak_velocity_or_sleep() {
    let mut engine = BehaviorEngine::with_defaults();
    engine.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(0.0, 0.0));
    let running =
        engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(-200.0, 0.0));
    assert_eq!(running.state, BehaviorState::Running);
    assert_eq!(running.facing, Facing::Left);

    let lost = engine.on_source_lost(Timestamp::from_millis(110));
    assert_eq!(
        lost,
        BehaviorSnapshot {
            state: BehaviorState::Hidden,
            position: None,
            facing: Facing::Right,
            speed_px_per_sec: 0.0,
            next_update_at: None,
        }
    );

    // Distant coordinate shortly after source loss must be treated as a fresh initial position.
    let reconnected = engine.on_pointer_move(
        Timestamp::from_millis(120),
        LogicalPoint::new(1_000.0, 500.0),
    );
    assert_eq!(reconnected.state, BehaviorState::Idle);
    assert_eq!(
        reconnected.position,
        Some(LogicalPoint::new(1_000.0, 500.0))
    );
    assert_eq!(reconnected.facing, Facing::Right);
    assert_eq!(reconnected.speed_px_per_sec, 0.0);
}

#[test]
fn next_update_at_schedule_drives_idle_rest_and_sleep_to_completion() {
    let mut engine = BehaviorEngine::with_defaults();
    engine.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(0.0, 0.0));
    let mut snapshot =
        engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(15.0, 0.0));

    let mut observed = vec![snapshot.state];
    while let Some(next_at) = snapshot.next_update_at {
        snapshot = engine.tick(next_at);
        observed.push(snapshot.state);
    }

    assert_eq!(
        observed,
        vec![
            BehaviorState::Walking,
            BehaviorState::Idle,
            BehaviorState::Resting,
            BehaviorState::Sleeping,
        ]
    );
    assert_eq!(snapshot.next_update_at, None);
}
