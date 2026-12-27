//! A single externally clocked timeline for behavior and sprite frames.
use crate::{Pet, SIZE};
use pawser_core::{
    BehaviorEngine, BehaviorSnapshot, BehaviorState, CoreEvent, Facing, LogicalPoint, Timestamp,
};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose<'a> {
    pub state: BehaviorState,
    pub file: &'a str,
    pub anchor: [u16; 2],
    pub pointer: LogicalPoint,
    pub next_update_at: Option<Timestamp>,
}

impl Pose<'_> {
    /// Place the feet below and to the left of the pointer, leaving a clear gap.
    pub fn top_left(&self, size: u32) -> LogicalPoint {
        let scale = f64::from(size) / SIZE as f64;
        let [ax, ay] = self.anchor.map(|v| f64::from(v) * scale);
        LogicalPoint::new(
            self.pointer.x - 8.0 - f64::from(size) / 2.0 - ax,
            self.pointer.y + 8.0 - ay,
        )
    }
}

pub struct Player<'a> {
    pet: &'a Pet,
    behavior: BehaviorEngine,
    now: Timestamp,
    started: Timestamp,
}

impl<'a> Player<'a> {
    pub fn new(pet: &'a Pet, behavior: BehaviorEngine) -> Self {
        Self {
            pet,
            behavior,
            now: Timestamp::ZERO,
            started: Timestamp::ZERO,
        }
    }

    pub fn handle(&mut self, event: CoreEvent) -> Option<Pose<'a>> {
        let at = match event {
            CoreEvent::PointerMoved { position, .. } if !position.is_finite() => {
                return self.pose();
            }
            CoreEvent::Scrolled {
                delta_x, delta_y, ..
            } if !delta_x.is_finite() || !delta_y.is_finite() => {
                return self.pose();
            }
            CoreEvent::PointerMoved { at, .. }
            | CoreEvent::Tick { at }
            | CoreEvent::SourceLost { at }
            | CoreEvent::ButtonPressed { at, .. }
            | CoreEvent::ButtonReleased { at, .. }
            | CoreEvent::ButtonSourceLost { at }
            | CoreEvent::Scrolled { at, .. }
            | CoreEvent::CapabilitiesChanged { at, .. }
            | CoreEvent::ReducedMotionChanged { at, .. } => at,
        };
        if at < self.now {
            return self.pose();
        }
        // Cross only behavior boundaries, even if the host skipped many animation cycles.
        while let Some(deadline) = self.behavior.snapshot().next_update_at
            && deadline <= at
        {
            self.apply(CoreEvent::Tick { at: deadline }, deadline);
        }
        self.apply(event, at);
        self.pose()
    }

    fn apply(&mut self, event: CoreEvent, at: Timestamp) {
        let previous = self.behavior.snapshot();
        let current = self.behavior.handle_event(event);
        let restarted_one_shot = matches!(
            current.state,
            BehaviorState::Waking
                | BehaviorState::Swatting
                | BehaviorState::Rolling
                | BehaviorState::Dizzy
        ) && current.next_update_at != previous.next_update_at;
        if current.state != previous.state || restarted_one_shot {
            self.started = at;
        }
        self.now = at;
    }

    fn pose(&self) -> Option<Pose<'a>> {
        let BehaviorSnapshot {
            state,
            position,
            facing,
            next_update_at,
            ..
        } = self.behavior.snapshot();
        let name = match state {
            BehaviorState::Hidden => return None,
            BehaviorState::Idle => "idle",
            BehaviorState::Walking => "walk",
            BehaviorState::Running => "run",
            BehaviorState::Resting => "rest",
            BehaviorState::Sleeping => "sleep",
            BehaviorState::Waking => "wake",
            BehaviorState::Swatting => "swat",
            BehaviorState::Holding => "hold",
            BehaviorState::Rolling => "roll",
            BehaviorState::Dizzy => "dizzy",
        };
        let clip = self.pet.clips.get(name)?;
        let elapsed = self.now.saturating_duration_since(self.started);
        let mut offset = elapsed.as_millis();
        if clip.looping {
            let period: u128 = clip
                .frames
                .iter()
                .map(|f| u128::from(f.duration_ms.get()))
                .sum();
            offset = offset.checked_rem(period)?;
        }
        let mut frames = clip.frames.iter().peekable();
        while let Some(frame) = frames.next() {
            let duration = u128::from(frame.duration_ms.get());
            let last = !clip.looping && frames.peek().is_none();
            if offset < duration || last {
                let mut next = next_update_at;
                if !last {
                    // Keep fractional milliseconds from shifting every subsequent boundary.
                    let remaining = Duration::from_millis((duration - offset) as u64)
                        - Duration::from_nanos(u64::from(elapsed.subsec_nanos() % 1_000_000));
                    if let Some(end) = self.now.checked_add(remaining) {
                        next = Some(next.map_or(end, |t| t.min(end)));
                    }
                }
                return Some(Pose {
                    state,
                    pointer: position?,
                    anchor: clip.anchor,
                    file: match facing {
                        Facing::Left => &frame.left,
                        Facing::Right => &frame.right,
                    },
                    next_update_at: next,
                });
            }
            offset -= duration;
        }
        None
    }
}
