//! Output-local placement in logical pixels, independent of the compositor.
use crate::Pose;
use pawser_core::LogicalPoint;

#[derive(Clone, Copy, Debug)]
pub struct OutputBounds {
    pub origin: (i32, i32),
    pub size: (i32, i32),
}

impl OutputBounds {
    /// Half-open bounds give a shared edge to exactly one neighboring output.
    pub fn place(self, pose: Pose<'_>, size: u32) -> Option<(i32, i32)> {
        let (w, h) = self.size;
        let side = i32::try_from(size).ok()?;
        if side == 0 || w < side || h < side {
            return None;
        }
        let local = LogicalPoint::new(
            pose.pointer.x - f64::from(self.origin.0),
            pose.pointer.y - f64::from(self.origin.1),
        );
        if !(0.0..f64::from(w)).contains(&local.x) || !(0.0..f64::from(h)).contains(&local.y) {
            return None;
        }
        let preferred = Pose {
            pointer: local,
            ..pose
        }
        .top_left(size);
        // Leave the full hit point clear even for an off-center sprite anchor.
        let left = preferred.x.min(local.x - f64::from(side) - 8.);
        let x = if left >= 0.0 {
            left.floor()
        } else {
            (local.x + 8.).ceil()
        };
        if x > f64::from(w - side) {
            return None;
        }
        let y = (preferred.y.round() as i32).clamp(0, h - side);
        Some((x as i32, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pawser_core::BehaviorState;

    fn pose(x: i32, y: i32) -> Pose<'static> {
        Pose {
            pointer: LogicalPoint::new(x.into(), y.into()),
            anchor: [64, 118],
            file: "idle-0-right.png",
            state: BehaviorState::Idle,
            next_update_at: None,
        }
    }

    #[test]
    fn shared_edge_offset_and_gap() {
        let left = OutputBounds {
            origin: (-800, -120),
            size: (800, 600),
        };
        let right = OutputBounds {
            origin: (0, 0),
            size: (533, 400),
        };
        for (x, y, expected) in [
            (-1, 100, Some((727, 169))),
            (0, 100, Some((8, 49))),
            (0, -1, None),
            (-800, -120, Some((8, 0))),
            (532, 399, Some((460, 336))),
            (533, 399, None),
        ] {
            let positions: Vec<_> = [left, right]
                .into_iter()
                .filter_map(|o| o.place(pose(x, y), 64))
                .collect();
            assert_eq!(positions, expected.into_iter().collect::<Vec<_>>());
        }
    }

    #[test]
    fn edges_leave_room_for_the_click_and_entire_sprite() {
        let bounds = OutputBounds {
            origin: (0, 0),
            size: (533, 400),
        };
        for size in [32, 48, 64] {
            for px in 0..533 {
                for py in [0, 1, 350, 399] {
                    let (x, y) = bounds.place(pose(px, py), size).unwrap();
                    let side = size as i32;
                    assert!(x >= 0 && x + side <= 533 && y >= 0 && y + side <= 400);
                    assert!(x + side <= px - 8 || x >= px + 8);
                }
            }
        }
        assert_eq!(
            OutputBounds {
                origin: (0, 0),
                size: (64, 64)
            }
            .place(pose(32, 32), 64),
            None
        );
    }
}
