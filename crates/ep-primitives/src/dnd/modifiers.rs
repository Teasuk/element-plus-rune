//! `@dnd-kit/modifiers`-inspired pure coordinate transform constraints applied to drag deltas.

use std::fmt;
use std::rc::Rc;

/// Inputs handed to custom [`DragModifier`] transforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModifierArgs {
    pub delta: [f32; 2],
    pub initial_rect: [f32; 4],
    pub container_rect: Option<[f32; 4]>,
}

/// Custom transform modifier transforming `[dx, dy]` before collision checks and offsets.
pub type DragModifierFn = Rc<dyn Fn(&ModifierArgs) -> [f32; 2]>;

/// Composable pointer-delta constraint applied in registration order during active drag.
#[derive(Clone)]
pub enum DragModifier {
    /// Zeroes horizontal movement (`dx = 0.0`), leaving `dy` unchanged.
    RestrictToVerticalAxis,
    /// Zeroes vertical movement (`dy = 0.0`), leaving `dx` unchanged.
    RestrictToHorizontalAxis,
    /// Clamps the translated item rect `[x + dx, y + dy, w, h]` inside the enclosing
    /// [`DndContext`](super::DndContext) container rect (if measured).
    RestrictToContainer,
    /// Clamps the translated item rect inside an explicit `[x, y, w, h]` bounding box.
    RestrictToRect([f32; 4]),
    /// Snaps delta increments onto grid steps `(step_x, step_y)` (steps `<= 0` stay un-snapped).
    SnapToGrid(f32, f32),
    /// Caller-provided pure transform constraint.
    Custom(DragModifierFn),
}

impl fmt::Debug for DragModifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RestrictToVerticalAxis => f.write_str("RestrictToVerticalAxis"),
            Self::RestrictToHorizontalAxis => f.write_str("RestrictToHorizontalAxis"),
            Self::RestrictToContainer => f.write_str("RestrictToContainer"),
            Self::RestrictToRect(r) => f.debug_tuple("RestrictToRect").field(r).finish(),
            Self::SnapToGrid(gx, gy) => f.debug_tuple("SnapToGrid").field(gx).field(gy).finish(),
            Self::Custom(_) => f.write_str("Custom(..)"),
        }
    }
}

#[inline]
fn clamp_to_bounds(delta: [f32; 2], initial: [f32; 4], bounds: [f32; 4]) -> [f32; 2] {
    let min_dx = bounds[0] - initial[0];
    let max_dx = (bounds[0] + bounds[2] - initial[2]) - initial[0];
    let min_dy = bounds[1] - initial[1];
    let max_dy = (bounds[1] + bounds[3] - initial[3]) - initial[1];
    let dx = if max_dx >= min_dx {
        delta[0].clamp(min_dx, max_dx)
    } else {
        min_dx
    };
    let dy = if max_dy >= min_dy {
        delta[1].clamp(min_dy, max_dy)
    } else {
        min_dy
    };
    [dx, dy]
}

/// Applies a slice of [`DragModifier`] transforms sequentially onto `raw_delta`.
pub fn apply_modifiers(
    raw_delta: [f32; 2],
    initial_rect: [f32; 4],
    container_rect: Option<[f32; 4]>,
    modifiers: &[DragModifier],
) -> [f32; 2] {
    let mut delta = raw_delta;
    for modifier in modifiers {
        delta = match modifier {
            DragModifier::RestrictToVerticalAxis => [0.0, delta[1]],
            DragModifier::RestrictToHorizontalAxis => [delta[0], 0.0],
            DragModifier::RestrictToContainer => match container_rect {
                Some(bounds) => clamp_to_bounds(delta, initial_rect, bounds),
                None => delta,
            },
            DragModifier::RestrictToRect(bounds) => clamp_to_bounds(delta, initial_rect, *bounds),
            DragModifier::SnapToGrid(gx, gy) => [
                if *gx > 0.0 && gx.is_finite() {
                    (delta[0] / *gx).round() * *gx
                } else {
                    delta[0]
                },
                if *gy > 0.0 && gy.is_finite() {
                    (delta[1] / *gy).round() * *gy
                } else {
                    delta[1]
                },
            ],
            DragModifier::Custom(f) => f(&ModifierArgs {
                delta,
                initial_rect,
                container_rect,
            }),
        };
    }
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_grid_rect_and_container_modifiers_chain() {
        let initial = [100.0, 100.0, 80.0, 40.0];
        let bounds = [80.0, 80.0, 200.0, 200.0];
        assert_eq!(
            apply_modifiers([33.0, -27.0], initial, Some(bounds), &[DragModifier::RestrictToVerticalAxis]),
            [0.0, -27.0]
        );
        assert_eq!(
            apply_modifiers([33.0, -27.0], initial, Some(bounds), &[DragModifier::RestrictToHorizontalAxis]),
            [33.0, 0.0]
        );
        assert_eq!(
            apply_modifiers(
                [300.0, -200.0],
                initial,
                Some(bounds),
                &[DragModifier::RestrictToContainer],
            ),
            [100.0, -20.0]
        );
        assert_eq!(
            apply_modifiers(
                [26.0, 39.0],
                initial,
                None,
                &[
                    DragModifier::SnapToGrid(10.0, 20.0),
                    DragModifier::RestrictToRect([0.0, 0.0, 190.0, 170.0]),
                ],
            ),
            [10.0, 30.0]
        );
    }
}
