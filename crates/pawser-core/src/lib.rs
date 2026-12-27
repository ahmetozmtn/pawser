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

/// Optional input capabilities reported by the active platform adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Capabilities {
    /// Whether pointer button press/release events are available.
    pub buttons: bool,
    /// Whether scroll/axis events are available.
    pub scroll: bool,
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            buttons: true,
            scroll: true,
        }
    }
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
    /// One-shot paw swat triggered by a short button click.
    Swatting,
    /// Sustained cling while a button is held past the drag threshold.
    Holding,
    /// One-shot playful roll triggered by scrolling.
    Rolling,
    /// One-shot dizzy reaction triggered by rapid direction reversals.
    Dizzy,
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
    /// Available conditional input capabilities (`buttons`, `scroll`).
    pub capabilities: Capabilities,
    /// When enabled, suppresses [`BehaviorState::Rolling`] and [`BehaviorState::Dizzy`].
    pub reduced_motion: bool,
    /// Logical pointer displacement while a button is held that switches from click to [`BehaviorState::Holding`].
    pub drag_distance: f64,
    /// Duration of the one-shot [`BehaviorState::Swatting`] reaction.
    pub swat_duration: Duration,
    /// Duration of the one-shot [`BehaviorState::Rolling`] reaction.
    pub roll_duration: Duration,
    /// Duration of the one-shot [`BehaviorState::Dizzy`] reaction.
    pub dizzy_duration: Duration,
    /// Sliding time window in which rapid horizontal reversals trigger [`BehaviorState::Dizzy`].
    pub shake_window: Duration,
    /// Minimum horizontal travel in logical pixels for a movement leg to count toward a shake reversal.
    pub shake_min_leg: f64,
    /// Number of horizontal direction reversals within `shake_window` required to trigger [`BehaviorState::Dizzy`].
    pub shake_reversals: u8,
    /// Cooldown duration after triggering [`BehaviorState::Dizzy`] before another shake can trigger it.
    pub shake_cooldown: Duration,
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
            capabilities: Capabilities::default(),
            reduced_motion: false,
            drag_distance: 8.0,
            swat_duration: Duration::from_millis(320),
            roll_duration: Duration::from_millis(480),
            dizzy_duration: Duration::from_millis(640),
            shake_window: Duration::from_millis(500),
            shake_min_leg: 24.0,
            shake_reversals: 4,
            shake_cooldown: Duration::from_millis(1_500),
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
        if !self.drag_distance.is_finite() || self.drag_distance <= 0.0 {
            return Err(ConfigError::InvalidDragDistance);
        }
        if self.swat_duration.is_zero()
            || self.roll_duration.is_zero()
            || self.dizzy_duration.is_zero()
        {
            return Err(ConfigError::InvalidReactionDuration);
        }
        if self.shake_window.is_zero()
            || !self.shake_min_leg.is_finite()
            || self.shake_min_leg <= 0.0
            || self.shake_reversals < 2
            || self.shake_cooldown.is_zero()
        {
            return Err(ConfigError::InvalidShakeConfig);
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
    InvalidDragDistance,
    InvalidReactionDuration,
    InvalidShakeConfig,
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
            Self::InvalidDragDistance => "drag_distance must be finite and greater than zero",
            Self::InvalidReactionDuration => {
                "swat_duration, roll_duration, and dizzy_duration must be greater than zero"
            }
            Self::InvalidShakeConfig => {
                "shake thresholds must be finite, non-zero, and require at least 2 reversals"
            }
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
    /// A pointer button was pressed at monotonic timestamp `at`.
    ButtonPressed { at: Timestamp, button: u32 },
    /// A pointer button was released at monotonic timestamp `at`.
    ButtonReleased { at: Timestamp, button: u32 },
    /// The optional button event source disconnected without losing pointer position.
    ButtonSourceLost { at: Timestamp },
    /// A scroll/axis step observed at monotonic timestamp `at`.
    Scrolled {
        at: Timestamp,
        delta_x: f64,
        delta_y: f64,
    },
    /// Optional capabilities changed at runtime (e.g. button or scroll source toggled).
    CapabilitiesChanged {
        at: Timestamp,
        capabilities: Capabilities,
    },
    /// User reduced-motion preference changed at runtime.
    ReducedMotionChanged { at: Timestamp, enabled: bool },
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
enum TimedKind {
    Waking,
    Swatting,
    Rolling,
    Dizzy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePhase {
    Idle,
    Walking,
    Running,
    Resting,
    Sleeping,
    Holding,
    Timed {
        kind: TimedKind,
        until: Timestamp,
        next_locomotion: Option<Locomotion>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PressState {
    button: u32,
    origin: LogicalPoint,
    holding: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct ShakeTracker {
    leg_dir: Option<Facing>,
    leg_distance: f64,
    reversals: Vec<Timestamp>,
    cooldown_until: Option<Timestamp>,
}

impl ShakeTracker {
    fn reset_motion(&mut self) {
        self.leg_dir = None;
        self.leg_distance = 0.0;
        self.reversals.clear();
    }

    fn record_dx(&mut self, at: Timestamp, dx: f64, config: &BehaviorConfig) -> bool {
        if dx == 0.0 {
            return false;
        }
        let dir = if dx > 0.0 {
            Facing::Right
        } else {
            Facing::Left
        };
        let step = dx.abs();
        self.reversals
            .retain(|&t| at.saturating_duration_since(t) <= config.shake_window);

        match self.leg_dir {
            Some(prev) if prev != dir => {
                if self.leg_distance >= config.shake_min_leg {
                    self.reversals.push(at);
                }
                self.leg_dir = Some(dir);
                self.leg_distance = step;
            }
            Some(_) => {
                self.leg_distance += step;
            }
            None => {
                self.leg_dir = Some(dir);
                self.leg_distance = step;
            }
        }

        let cooled_down = self.cooldown_until.is_none_or(|until| at >= until);
        if cooled_down && self.reversals.len() >= usize::from(config.shake_reversals) {
            self.reset_motion();
            self.cooldown_until = Some(at.saturating_add(config.shake_cooldown));
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct ActiveState {
    position: LogicalPoint,
    last_activity_at: Timestamp,
    facing: Facing,
    speed_px_per_sec: f64,
    phase: ActivePhase,
    press: Option<PressState>,
    shake: ShakeTracker,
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
        let Some(active) = self.active.as_ref() else {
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
            ActivePhase::Holding => (BehaviorState::Holding, None),
            ActivePhase::Timed { kind, until, .. } => {
                let state = match kind {
                    TimedKind::Waking => BehaviorState::Waking,
                    TimedKind::Swatting => BehaviorState::Swatting,
                    TimedKind::Rolling => BehaviorState::Rolling,
                    TimedKind::Dizzy => BehaviorState::Dizzy,
                };
                (state, Some(until))
            }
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
            CoreEvent::ButtonPressed { at, button } => self.on_button_pressed(at, button),
            CoreEvent::ButtonReleased { at, button } => self.on_button_released(at, button),
            CoreEvent::ButtonSourceLost { at } => self.on_button_source_lost(at),
            CoreEvent::Scrolled {
                at,
                delta_x,
                delta_y,
            } => self.on_scroll(at, delta_x, delta_y),
            CoreEvent::CapabilitiesChanged { at, capabilities } => {
                self.on_capabilities_changed(at, capabilities)
            }
            CoreEvent::ReducedMotionChanged { at, enabled } => {
                self.on_reduced_motion_changed(at, enabled)
            }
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

        let Some(mut active) = self.active.take() else {
            self.active = Some(ActiveState {
                position,
                last_activity_at: at,
                facing: Facing::default(),
                speed_px_per_sec: 0.0,
                phase: ActivePhase::Idle,
                press: None,
                shake: ShakeTracker::default(),
            });
            return self.snapshot();
        };

        let distance = active.position.distance_to(position);
        if !is_movement(distance, self.config.min_movement_distance) {
            self.active = Some(active);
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

        let current = current_locomotion(active.phase);
        let next_locomotion = self.resolve_locomotion(current, measured_speed);

        if let Some(speed) = measured_speed {
            active.speed_px_per_sec = speed;
        }

        active.position = position;
        active.last_activity_at = at;

        // Holding takes precedence over one-shot reactions and locomotion.
        if let Some(press) = active.press.as_mut() {
            if !press.holding && press.origin.distance_to(position) >= self.config.drag_distance {
                press.holding = true;
                active.shake.reset_motion();
                active.phase = ActivePhase::Holding;
            }
            if press.holding {
                active.phase = ActivePhase::Holding;
                self.active = Some(active);
                return self.snapshot();
            }
        }

        let shook = !self.config.reduced_motion
            && !matches!(
                active.phase,
                ActivePhase::Timed {
                    kind: TimedKind::Dizzy,
                    ..
                }
            )
            && active.shake.record_dx(at, dx, &self.config);

        active.phase = if shook {
            ActivePhase::Timed {
                kind: TimedKind::Dizzy,
                until: at.saturating_add(self.config.dizzy_duration),
                next_locomotion: Some(next_locomotion),
            }
        } else {
            match active.phase {
                ActivePhase::Sleeping => ActivePhase::Timed {
                    kind: TimedKind::Waking,
                    until: at.saturating_add(self.config.wake_duration),
                    next_locomotion: Some(next_locomotion),
                },
                ActivePhase::Timed { kind, until, .. } => ActivePhase::Timed {
                    kind,
                    until,
                    next_locomotion: Some(next_locomotion),
                },
                ActivePhase::Holding => ActivePhase::Holding,
                ActivePhase::Idle
                | ActivePhase::Walking
                | ActivePhase::Running
                | ActivePhase::Resting => match next_locomotion {
                    Locomotion::Walking => ActivePhase::Walking,
                    Locomotion::Running => ActivePhase::Running,
                },
            }
        };

        self.active = Some(active);
        self.snapshot()
    }

    /// Records a pointer button press when the `buttons` capability is active.
    pub fn on_button_pressed(&mut self, at: Timestamp, button: u32) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        if !self.config.capabilities.buttons {
            return self.snapshot();
        }
        if let Some(active) = self.active.as_mut()
            && active.press.is_none()
        {
            active.press = Some(PressState {
                button,
                origin: active.position,
                holding: false,
            });
            active.last_activity_at = at;
        }
        self.snapshot()
    }

    /// Resolves a pointer button release into either ending [`BehaviorState::Holding`]
    /// or triggering a one-shot [`BehaviorState::Swatting`] reaction.
    pub fn on_button_released(&mut self, at: Timestamp, button: u32) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        let Some(active) = self.active.as_mut() else {
            return self.snapshot();
        };
        let Some(press) = active.press else {
            return self.snapshot();
        };
        if press.button != button {
            return self.snapshot();
        }
        active.press = None;

        if press.holding {
            let elapsed = at.saturating_duration_since(active.last_activity_at);
            if elapsed >= self.config.idle_after || active.speed_px_per_sec == 0.0 {
                active.phase = ActivePhase::Idle;
                active.speed_px_per_sec = 0.0;
            } else if active.speed_px_per_sec >= self.config.run_enter_speed {
                active.phase = ActivePhase::Running;
            } else {
                active.phase = ActivePhase::Walking;
            }
        } else if self.config.capabilities.buttons {
            let next_locomotion = current_locomotion(active.phase);
            active.last_activity_at = at;
            active.phase = ActivePhase::Timed {
                kind: TimedKind::Swatting,
                until: at.saturating_add(self.config.swat_duration),
                next_locomotion,
            };
        }
        self.snapshot()
    }

    /// Cancels pressed/holding state when the button source disconnects while keeping tracking active.
    pub fn on_button_source_lost(&mut self, at: Timestamp) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        self.cancel_button_interaction(at);
        self.snapshot()
    }

    /// Triggers a single [`BehaviorState::Rolling`] reaction on non-zero scroll input.
    pub fn on_scroll(&mut self, at: Timestamp, delta_x: f64, delta_y: f64) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        if !self.config.capabilities.scroll
            || self.config.reduced_motion
            || !delta_x.is_finite()
            || !delta_y.is_finite()
            || (delta_x == 0.0 && delta_y == 0.0)
        {
            return self.snapshot();
        }
        if let Some(active) = self.active.as_mut() {
            if matches!(
                active.phase,
                ActivePhase::Holding
                    | ActivePhase::Timed {
                        kind: TimedKind::Rolling,
                        ..
                    }
            ) {
                return self.snapshot();
            }
            let next_locomotion = current_locomotion(active.phase);
            active.last_activity_at = at;
            active.phase = ActivePhase::Timed {
                kind: TimedKind::Rolling,
                until: at.saturating_add(self.config.roll_duration),
                next_locomotion,
            };
        }
        self.snapshot()
    }

    /// Updates active conditional capabilities; disabling `buttons` cancels any active hold.
    pub fn on_capabilities_changed(
        &mut self,
        at: Timestamp,
        capabilities: Capabilities,
    ) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        self.config.capabilities = capabilities;
        if !capabilities.buttons {
            self.cancel_button_interaction(at);
        }
        self.snapshot()
    }

    /// Updates the reduced-motion preference; enabling it immediately stops rolling or dizzy clips.
    pub fn on_reduced_motion_changed(&mut self, at: Timestamp, enabled: bool) -> BehaviorSnapshot {
        if !self.accept_timestamp(at) {
            return self.snapshot();
        }
        self.advance_time(at);
        self.config.reduced_motion = enabled;
        if enabled && let Some(active) = self.active.as_mut() {
            active.shake.reset_motion();
            if let ActivePhase::Timed {
                kind: TimedKind::Rolling | TimedKind::Dizzy,
                next_locomotion,
                ..
            } = active.phase
            {
                let elapsed = at.saturating_duration_since(active.last_activity_at);
                if elapsed >= self.config.idle_after {
                    active.phase = ActivePhase::Idle;
                    active.speed_px_per_sec = 0.0;
                } else {
                    active.phase = match next_locomotion {
                        Some(Locomotion::Walking) => ActivePhase::Walking,
                        Some(Locomotion::Running) => ActivePhase::Running,
                        None => ActivePhase::Idle,
                    };
                }
            }
        }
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

    fn cancel_button_interaction(&mut self, at: Timestamp) {
        if let Some(active) = self.active.as_mut() {
            active.press = None;
            if active.phase == ActivePhase::Holding {
                active.phase = ActivePhase::Idle;
                active.speed_px_per_sec = 0.0;
                active.last_activity_at = at;
            }
        }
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

        if active.phase == ActivePhase::Holding {
            return;
        }

        let elapsed = at.saturating_duration_since(active.last_activity_at);
        if let ActivePhase::Timed {
            until,
            next_locomotion,
            ..
        } = &mut active.phase
        {
            if at < *until {
                // A timed pose may outlast idle_after. Reset speed hysteresis
                // without cutting the active clip short.
                if elapsed >= self.config.idle_after {
                    *next_locomotion = None;
                    active.speed_px_per_sec = 0.0;
                }
                return;
            }
            active.phase = match *next_locomotion {
                Some(Locomotion::Walking) => ActivePhase::Walking,
                Some(Locomotion::Running) => ActivePhase::Running,
                None => ActivePhase::Idle,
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

fn current_locomotion(phase: ActivePhase) -> Option<Locomotion> {
    match phase {
        ActivePhase::Walking => Some(Locomotion::Walking),
        ActivePhase::Running => Some(Locomotion::Running),
        ActivePhase::Timed {
            next_locomotion, ..
        } => next_locomotion,
        ActivePhase::Idle | ActivePhase::Resting | ActivePhase::Sleeping | ActivePhase::Holding => {
            None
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
            (
                BehaviorConfig {
                    drag_distance: 0.0,
                    ..default
                },
                ConfigError::InvalidDragDistance,
            ),
            (
                BehaviorConfig {
                    swat_duration: Duration::ZERO,
                    ..default
                },
                ConfigError::InvalidReactionDuration,
            ),
            (
                BehaviorConfig {
                    roll_duration: Duration::ZERO,
                    ..default
                },
                ConfigError::InvalidReactionDuration,
            ),
            (
                BehaviorConfig {
                    dizzy_duration: Duration::ZERO,
                    ..default
                },
                ConfigError::InvalidReactionDuration,
            ),
            (
                BehaviorConfig {
                    shake_reversals: 1,
                    ..default
                },
                ConfigError::InvalidShakeConfig,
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
