//! Platform-independent core behavior state machine for Pawser.
//!
//! All time and pointer inputs are supplied externally so behavior stays
//! deterministic and testable without a graphical session or system clock.

use core::fmt;
use core::time::Duration;
use std::error::Error;

/// Monotonic timestamp supplied by the host or a fake clock in tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Timestamp(Duration);

impl Timestamp {
    /// The zero point on an arbitrary monotonic timeline.
    pub const ZERO: Self = Self(Duration::ZERO);

    /// Creates a timestamp from whole milliseconds since the monotonic epoch.
    pub const fn from_millis(millis: u64) -> Self {
        Self(Duration::from_millis(millis))
    }

    /// Creates a timestamp from whole seconds since the monotonic epoch.
    pub const fn from_secs(secs: u64) -> Self {
        Self(Duration::from_secs(secs))
    }

    /// Creates a timestamp from a [`Duration`] offset since the monotonic epoch.
    pub const fn from_duration(duration: Duration) -> Self {
        Self(duration)
    }

    /// Returns the elapsed duration since [`Timestamp::ZERO`].
    pub const fn as_duration(self) -> Duration {
        self.0
    }

    /// Returns the whole milliseconds since [`Timestamp::ZERO`].
    pub const fn as_millis(self) -> u128 {
        self.0.as_millis()
    }

    /// Adds `delta`, returning `None` if it would overflow [`Duration`].
    pub fn checked_add(self, delta: Duration) -> Option<Self> {
        self.0.checked_add(delta).map(Self)
    }

    /// Adds `delta`, saturating at [`Duration::MAX`].
    pub fn saturating_add(self, delta: Duration) -> Self {
        Self(self.0.saturating_add(delta))
    }

    /// Returns the elapsed duration since `earlier`, or `None` if `self < earlier`.
    pub fn checked_duration_since(self, earlier: Self) -> Option<Duration> {
        self.0.checked_sub(earlier.0)
    }

    /// Returns the elapsed duration since `earlier`, or [`Duration::ZERO`] if `self < earlier`.
    pub fn saturating_duration_since(self, earlier: Self) -> Duration {
        self.0.saturating_sub(earlier.0)
    }
}

/// Pointer position in logical desktop coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalPoint {
    pub x: f64,
    pub y: f64,
}

impl LogicalPoint {
    /// Creates a logical desktop coordinate.
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns `true` when both coordinates are finite numbers.
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Euclidean distance in logical pixels between two coordinates.
    pub fn distance_to(self, other: Self) -> f64 {
        (other.x - self.x).hypot(other.y - self.y)
    }
}

/// Horizontal facing direction derived from pointer movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Facing {
    Left,
    #[default]
    Right,
}

/// High-level portable behavior state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BehaviorState {
    /// No valid position has arrived yet, or the position source was lost.
    Hidden,
    /// Visible and stationary before transitioning to rest.
    Idle,
    /// Following slow or moderate pointer movement.
    Walking,
    /// Following fast pointer movement.
    Running,
    /// Settled in place after being still for `rest_after`.
    Resting,
    /// Asleep after being still for `sleep_after`.
    Sleeping,
    /// Briefly waking up on the first new movement while asleep.
    Waking,
}

/// Thresholds and timing boundaries for [`BehaviorEngine`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BehaviorConfig {
    /// Minimum displacement in logical pixels counted as movement.
    ///
    /// Exact identical positions (`distance == 0.0`) are never treated as movement,
    /// even when this value is `0.0`.
    pub min_movement_distance: f64,
    /// Speed in logical pixels per second at or above which walking switches to running.
    pub run_enter_speed: f64,
    /// Speed in logical pixels per second at or below which running switches back to walking.
    pub run_exit_speed: f64,
    /// Elapsed stillness duration before moving transitions to [`BehaviorState::Idle`].
    pub idle_after: Duration,
    /// Elapsed stillness duration before transitioning to [`BehaviorState::Resting`].
    pub rest_after: Duration,
    /// Elapsed stillness duration before transitioning to [`BehaviorState::Sleeping`].
    pub sleep_after: Duration,
    /// Duration spent in [`BehaviorState::Waking`] after waking from sleep.
    pub wake_duration: Duration,
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            min_movement_distance: 0.5,
            run_enter_speed: 600.0,
            run_exit_speed: 420.0,
            idle_after: Duration::from_millis(200),
            rest_after: Duration::from_secs(3),
            sleep_after: Duration::from_secs(15),
            wake_duration: Duration::from_millis(250),
        }
    }
}

impl BehaviorConfig {
    /// Validates threshold ordering and numeric bounds.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if !self.min_movement_distance.is_finite() || self.min_movement_distance < 0.0 {
            return Err(ConfigError::InvalidMovementDistance);
        }
        if !self.run_exit_speed.is_finite() || self.run_exit_speed <= 0.0 {
            return Err(ConfigError::InvalidRunSpeed);
        }
        if !self.run_enter_speed.is_finite() || self.run_enter_speed <= self.run_exit_speed {
            return Err(ConfigError::InvalidRunSpeed);
        }
        if self.idle_after.is_zero() {
            return Err(ConfigError::InvalidIdleAfter);
        }
        if self.rest_after <= self.idle_after {
            return Err(ConfigError::InvalidRestAfter);
        }
        if self.sleep_after <= self.rest_after {
            return Err(ConfigError::InvalidSleepAfter);
        }
        if self.wake_duration.is_zero() {
            return Err(ConfigError::InvalidWakeDuration);
        }
        Ok(())
    }
}

/// Validation failure for [`BehaviorConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    InvalidMovementDistance,
    InvalidRunSpeed,
    InvalidIdleAfter,
    InvalidRestAfter,
    InvalidSleepAfter,
    InvalidWakeDuration,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidMovementDistance => {
                "min_movement_distance must be finite and non-negative"
            }
            Self::InvalidRunSpeed => {
                "run speeds must be finite with 0 < run_exit_speed < run_enter_speed"
            }
            Self::InvalidIdleAfter => "idle_after must be greater than zero",
            Self::InvalidRestAfter => "rest_after must be greater than idle_after",
            Self::InvalidSleepAfter => "sleep_after must be greater than rest_after",
            Self::InvalidWakeDuration => "wake_duration must be greater than zero",
        };
        f.write_str(message)
    }
}

impl Error for ConfigError {}

/// External input or time event fed into [`BehaviorEngine`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CoreEvent {
    /// A pointer position sample observed at monotonic timestamp `at`.
    PointerMoved {
        at: Timestamp,
        position: LogicalPoint,
    },
    /// Monotonic time advancement with no new pointer event.
    Tick { at: Timestamp },
    /// The pointer position source disconnected or became unavailable.
    SourceLost { at: Timestamp },
}

/// Deterministic output snapshot produced by [`BehaviorEngine`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BehaviorSnapshot {
    pub state: BehaviorState,
    pub position: Option<LogicalPoint>,
    pub facing: Facing,
    pub speed_px_per_sec: f64,
    pub next_update_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Locomotion {
    Walking,
    Running,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePhase {
    Idle,
    Walking,
    Running,
    Resting,
    Sleeping,
    Waking {
        until: Timestamp,
        next_locomotion: Locomotion,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ActiveState {
    position: LogicalPoint,
    last_activity_at: Timestamp,
    facing: Facing,
    speed_px_per_sec: f64,
    phase: ActivePhase,
}

/// Portable, deterministic core behavior engine.
#[derive(Debug, Clone, PartialEq)]
pub struct BehaviorEngine {
    config: BehaviorConfig,
    last_timestamp: Option<Timestamp>,
    active: Option<ActiveState>,
}

impl Default for BehaviorEngine {
    fn default() -> Self {
        Self::with_defaults()
    }
}

impl BehaviorEngine {
    /// Creates a new engine after validating `config`.
    pub fn new(config: BehaviorConfig) -> Result<Self, ConfigError> {
        config.validate()?;
        Ok(Self {
            config,
            last_timestamp: None,
            active: None,
        })
    }

    /// Creates a new engine with [`BehaviorConfig::default`].
    pub fn with_defaults() -> Self {
        Self {
            config: BehaviorConfig::default(),
            last_timestamp: None,
            active: None,
        }
    }

    /// Returns the active configuration.
    pub fn config(&self) -> &BehaviorConfig {
        &self.config
    }

    /// Returns the current deterministic behavior snapshot.
    pub fn snapshot(&self) -> BehaviorSnapshot {
        let Some(active) = self.active else {
            return BehaviorSnapshot {
                state: BehaviorState::Hidden,
                position: None,
                facing: Facing::default(),
                speed_px_per_sec: 0.0,
                next_update_at: None,
            };
        };

        let (state, next_update_at) = match active.phase {
            ActivePhase::Idle => (
                BehaviorState::Idle,
                active.last_activity_at.checked_add(self.config.rest_after),
            ),
            ActivePhase::Walking => (
                BehaviorState::Walking,
                active.last_activity_at.checked_add(self.config.idle_after),
            ),
            ActivePhase::Running => (
                BehaviorState::Running,
                active.last_activity_at.checked_add(self.config.idle_after),
            ),
            ActivePhase::Resting => (
                BehaviorState::Resting,
                active.last_activity_at.checked_add(self.config.sleep_after),
            ),
            ActivePhase::Sleeping => (BehaviorState::Sleeping, None),
            ActivePhase::Waking { until, .. } => (BehaviorState::Waking, Some(until)),
        };

        BehaviorSnapshot {
            state,
            position: Some(active.position),
            facing: active.facing,
            speed_px_per_sec: active.speed_px_per_sec,
            next_update_at,
        }
    }

    /// Applies one external event and returns the resulting snapshot.
    pub fn handle_event(&mut self, event: CoreEvent) -> BehaviorSnapshot {
        match event {
            CoreEvent::PointerMoved { at, position } => self.on_pointer_move(at, position),
            CoreEvent::Tick { at } => self.tick(at),
            CoreEvent::SourceLost { at } => self.on_source_lost(at),
        }
    }

    /// Processes a synthetic or normalized logical pointer position at monotonic timestamp `at`.
    ///
    /// Non-finite coordinates and non-monotonic timestamps (`at < last_timestamp`) are ignored.
    /// Repeated identical positions or displacements smaller than `min_movement_distance` are not
    /// counted as movement, though time still advances to `at`.
    pub fn on_pointer_move(&mut self, at: Timestamp, position: LogicalPoint) -> BehaviorSnapshot {
        if !position.is_finite() || !self.accept_timestamp(at) {
            return self.snapshot();
        }

        self.advance_time(at);

        let Some(mut active) = self.active else {
            self.active = Some(ActiveState {
                position,
                last_activity_at: at,
                facing: Facing::default(),
                speed_px_per_sec: 0.0,
                phase: ActivePhase::Idle,
            });
            return self.snapshot();
        };

        let distance = active.position.distance_to(position);
        if !is_movement(distance, self.config.min_movement_distance) {
            return self.snapshot();
        }

        let dx = position.x - active.position.x;
        if dx > 0.0 {
            active.facing = Facing::Right;
        } else if dx < 0.0 {
            active.facing = Facing::Left;
        }

        let dt = at.saturating_duration_since(active.last_activity_at);
        let measured_speed = if dt.is_zero() {
            None
        } else {
            let speed = distance / dt.as_secs_f64();
            speed.is_finite().then_some(speed)
        };

        let current = match active.phase {
            ActivePhase::Walking => Some(Locomotion::Walking),
            ActivePhase::Running => Some(Locomotion::Running),
            ActivePhase::Waking {
                next_locomotion, ..
            } => Some(next_locomotion),
            ActivePhase::Idle | ActivePhase::Resting | ActivePhase::Sleeping => None,
        };
        let next_locomotion = self.resolve_locomotion(current, measured_speed);

        if let Some(speed) = measured_speed {
            active.speed_px_per_sec = speed;
        }

        active.position = position;
        active.last_activity_at = at;
        active.phase = match active.phase {
            ActivePhase::Sleeping => ActivePhase::Waking {
                until: at.saturating_add(self.config.wake_duration),
                next_locomotion,
            },
            ActivePhase::Waking { until, .. } => ActivePhase::Waking {
                until,
                next_locomotion,
            },
            ActivePhase::Idle
            | ActivePhase::Walking
            | ActivePhase::Running
            | ActivePhase::Resting => match next_locomotion {
                Locomotion::Walking => ActivePhase::Walking,
                Locomotion::Running => ActivePhase::Running,
            },
        };

        self.active = Some(active);
        self.snapshot()
    }

    /// Advances monotonic time to `at` without new pointer input.
    ///
    /// Non-monotonic timestamps (`at < last_timestamp`) are ignored.
    pub fn tick(&mut self, at: Timestamp) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        self.snapshot()
    }

    /// Clears active tracking state when the position source disconnects.
    ///
    /// Non-monotonic timestamps (`at < last_timestamp`) are ignored.
    pub fn on_source_lost(&mut self, at: Timestamp) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.active = None;
        self.snapshot()
    }

    fn accept_timestamp(&mut self, at: Timestamp) -> bool {
        if let Some(last) = self.last_timestamp
            && at < last
        {
            return false;
        }
        self.last_timestamp = Some(at);
        true
    }

    fn advance_time(&mut self, at: Timestamp) {
        let Some(active) = self.active.as_mut() else {
            return;
        };

        let elapsed = at.saturating_duration_since(active.last_activity_at);
        if let ActivePhase::Waking {
            until,
            next_locomotion,
        } = &mut active.phase
        {
            if at < *until {
                // The wake pose may outlast the idle timeout. Reset speed
                // hysteresis without cutting the wake pose short.
                if elapsed >= self.config.idle_after {
                    *next_locomotion = Locomotion::Walking;
                    active.speed_px_per_sec = 0.0;
                }
                return;
            }
            active.phase = match next_locomotion {
                Locomotion::Walking => ActivePhase::Walking,
                Locomotion::Running => ActivePhase::Running,
            };
        }

        if elapsed >= self.config.sleep_after {
            active.phase = ActivePhase::Sleeping;
            active.speed_px_per_sec = 0.0;
        } else if elapsed >= self.config.rest_after {
            active.phase = ActivePhase::Resting;
            active.speed_px_per_sec = 0.0;
        } else if elapsed >= self.config.idle_after {
            active.phase = ActivePhase::Idle;
            active.speed_px_per_sec = 0.0;
        }
    }

    fn resolve_locomotion(
        &self,
        current: Option<Locomotion>,
        measured_speed: Option<f64>,
    ) -> Locomotion {
        let Some(speed) = measured_speed else {
            return current.unwrap_or(Locomotion::Walking);
        };

        match current {
            Some(Locomotion::Running) => {
                if speed <= self.config.run_exit_speed {
                    Locomotion::Walking
                } else {
                    Locomotion::Running
                }
            }
            Some(Locomotion::Walking) | None => {
                if speed >= self.config.run_enter_speed {
                    Locomotion::Running
                } else {
                    Locomotion::Walking
                }
            }
        }
    }
}

fn is_movement(distance: f64, min_distance: f64) -> bool {
    distance.is_finite() && distance > 0.0 && distance >= min_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_validation_checks_bounds_and_ordering() {
        let default = BehaviorConfig::default();
        assert_eq!(default.validate(), Ok(()));

        let invalid_cases = [
            (
                BehaviorConfig {
                    min_movement_distance: -0.1,
                    ..default
                },
                ConfigError::InvalidMovementDistance,
            ),
            (
                BehaviorConfig {
                    min_movement_distance: f64::NAN,
                    ..default
                },
                ConfigError::InvalidMovementDistance,
            ),
            (
                BehaviorConfig {
                    run_exit_speed: 0.0,
                    ..default
                },
                ConfigError::InvalidRunSpeed,
            ),
            (
                BehaviorConfig {
                    run_enter_speed: default.run_exit_speed,
                    ..default
                },
                ConfigError::InvalidRunSpeed,
            ),
            (
                BehaviorConfig {
                    run_enter_speed: f64::INFINITY,
                    ..default
                },
                ConfigError::InvalidRunSpeed,
            ),
            (
                BehaviorConfig {
                    idle_after: Duration::ZERO,
                    ..default
                },
                ConfigError::InvalidIdleAfter,
            ),
            (
                BehaviorConfig {
                    rest_after: default.idle_after,
                    ..default
                },
                ConfigError::InvalidRestAfter,
            ),
            (
                BehaviorConfig {
                    sleep_after: default.rest_after,
                    ..default
                },
                ConfigError::InvalidSleepAfter,
            ),
            (
                BehaviorConfig {
                    wake_duration: Duration::ZERO,
                    ..default
                },
                ConfigError::InvalidWakeDuration,
            ),
        ];

        for (config, expected_error) in invalid_cases {
            assert_eq!(BehaviorEngine::new(config), Err(expected_error));
        }
    }

    #[test]
    fn starts_hidden_and_enters_idle_on_first_position() {
        let mut engine = BehaviorEngine::with_defaults();
        assert_eq!(
            engine.snapshot(),
            BehaviorSnapshot {
                state: BehaviorState::Hidden,
                position: None,
                facing: Facing::Right,
                speed_px_per_sec: 0.0,
                next_update_at: None,
            }
        );

        let first =
            engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(10.0, 20.0));
        assert_eq!(
            first,
            BehaviorSnapshot {
                state: BehaviorState::Idle,
                position: Some(LogicalPoint::new(10.0, 20.0)),
                facing: Facing::Right,
                speed_px_per_sec: 0.0,
                next_update_at: Some(Timestamp::from_millis(3_100)),
            }
        );
    }

    #[test]
    fn repeated_and_subthreshold_positions_do_not_count_as_movement() {
        let config = BehaviorConfig {
            min_movement_distance: 0.5,
            idle_after: Duration::from_millis(200),
            rest_after: Duration::from_millis(1_000),
            sleep_after: Duration::from_millis(2_000),
            wake_duration: Duration::from_millis(250),
            ..BehaviorConfig::default()
        };
        let mut engine = BehaviorEngine::new(config).expect("valid config");
        let origin = LogicalPoint::new(50.0, 50.0);

        let initial = engine.on_pointer_move(Timestamp::from_millis(0), origin);
        assert_eq!(initial.state, BehaviorState::Idle);

        // Identical position at t=500ms must not trigger movement or reset rest_after.
        let repeat = engine.on_pointer_move(Timestamp::from_millis(500), origin);
        assert_eq!(repeat.state, BehaviorState::Idle);
        assert_eq!(repeat.next_update_at, Some(Timestamp::from_millis(1_000)));

        // Sub-threshold jitter below 0.5 px must not trigger movement or reset timers.
        let jitter = engine.on_pointer_move(
            Timestamp::from_millis(1_000),
            LogicalPoint::new(50.49, 50.0),
        );
        assert_eq!(jitter.state, BehaviorState::Resting);
        assert_eq!(jitter.position, Some(origin));
        assert_eq!(jitter.next_update_at, Some(Timestamp::from_millis(2_000)));

        // Identical position at sleep threshold lets Mochi fall asleep.
        let asleep = engine.on_pointer_move(Timestamp::from_millis(2_000), origin);
        assert_eq!(asleep.state, BehaviorState::Sleeping);
        assert_eq!(asleep.next_update_at, None);

        // Repeated identical position while sleeping must not wake Mochi.
        let still_asleep = engine.on_pointer_move(Timestamp::from_millis(2_500), origin);
        assert_eq!(still_asleep.state, BehaviorState::Sleeping);

        // Exact min_movement_distance (0.5 px) counts as movement and wakes Mochi.
        let awake =
            engine.on_pointer_move(Timestamp::from_millis(2_600), LogicalPoint::new(50.5, 50.0));
        assert_eq!(awake.state, BehaviorState::Waking);
        assert_eq!(awake.position, Some(LogicalPoint::new(50.5, 50.0)));
    }

    #[test]
    fn exact_duplicate_is_still_not_movement_when_min_distance_is_zero() {
        let config = BehaviorConfig {
            min_movement_distance: 0.0,
            ..BehaviorConfig::default()
        };
        let mut engine = BehaviorEngine::new(config).expect("valid config");
        let p = LogicalPoint::new(10.0, 10.0);

        engine.on_pointer_move(Timestamp::from_millis(0), p);
        let duplicate = engine.on_pointer_move(Timestamp::from_millis(100), p);
        assert_eq!(duplicate.state, BehaviorState::Idle);

        let tiny_move =
            engine.on_pointer_move(Timestamp::from_millis(200), LogicalPoint::new(10.01, 10.0));
        assert_eq!(tiny_move.state, BehaviorState::Walking);
    }

    #[test]
    fn ignores_non_finite_coordinates_and_backwards_timestamps_and_zero_dt_overflow() {
        let mut engine = BehaviorEngine::with_defaults();

        let bad_first = engine.on_pointer_move(
            Timestamp::from_millis(100),
            LogicalPoint::new(f64::NAN, 0.0),
        );
        assert_eq!(bad_first.state, BehaviorState::Hidden);

        let first =
            engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(0.0, 0.0));
        assert_eq!(first.state, BehaviorState::Idle);

        // Backwards timestamp is ignored.
        let stale =
            engine.on_pointer_move(Timestamp::from_millis(99), LogicalPoint::new(500.0, 0.0));
        assert_eq!(stale, first);

        // Non-finite coordinate after active state is ignored.
        let inf = engine.on_pointer_move(
            Timestamp::from_millis(150),
            LogicalPoint::new(f64::INFINITY, 10.0),
        );
        assert_eq!(inf, first);

        // Zero-dt move updates position and starts walking without infinite speed.
        let same_ts =
            engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(20.0, 0.0));
        assert_eq!(same_ts.state, BehaviorState::Walking);
        assert_eq!(same_ts.position, Some(LogicalPoint::new(20.0, 0.0)));
        assert_eq!(same_ts.speed_px_per_sec, 0.0);
    }

    #[test]
    fn facing_tracks_horizontal_direction_and_preserves_on_vertical_motion() {
        let mut engine = BehaviorEngine::with_defaults();
        engine.on_pointer_move(Timestamp::from_millis(0), LogicalPoint::new(100.0, 100.0));

        let left =
            engine.on_pointer_move(Timestamp::from_millis(100), LogicalPoint::new(90.0, 100.0));
        assert_eq!(left.facing, Facing::Left);

        let vertical =
            engine.on_pointer_move(Timestamp::from_millis(200), LogicalPoint::new(90.0, 140.0));
        assert_eq!(vertical.facing, Facing::Left);

        let right =
            engine.on_pointer_move(Timestamp::from_millis(300), LogicalPoint::new(95.0, 140.0));
        assert_eq!(right.facing, Facing::Right);
    }
}
