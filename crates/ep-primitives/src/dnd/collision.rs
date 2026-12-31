//! Pluggable `@dnd-kit/core`-style collision detection strategies and pure geometry helpers.

use std::fmt;
use std::rc::Rc;

use super::types::{DndId, DroppableEntry};

/// Inputs supplied to built-in and custom [`CollisionDetection`] evaluators.
#[derive(Clone, Copy, Debug)]
pub struct CollisionArgs<'a> {
    pub active_id: &'a str,
    pub active_rect: [f32; 4],
    pub collision_rect: [f32; 4],
    pub pointer: [f32; 2],
    pub droppables: &'a [DroppableEntry],
}

/// Custom collision detector signature matching `DndContext::collision_detection`.
pub type CollisionDetectorFn = Rc<dyn Fn(&CollisionArgs<'_>) -> Option<DndId>>;

/// Collision detection strategy resolving the active hovered droppable target (`over`).
#[derive(Clone, Default)]
pub enum CollisionDetection {
    /// Minimizes 2D center distance between `collision_rect` and each enabled droppable.
    #[default]
    ClosestCenter,
    /// Minimizes 1D vertical center distance (`|cy_a - cy_b|`).
    ClosestCenterY,
    /// Minimizes 1D horizontal center distance (`|cx_a - cx_b|`).
    ClosestCenterX,
    /// Minimizes average corner-to-corner Euclidean distance across all 4 rectangle corners.
    ClosestCorners,
    /// Picks the enabled droppable with the highest IoU overlap ratio (`> 0.0`).
    RectIntersection,
    /// Picks the smallest-area (breaking ties by closest center) enabled droppable containing `pointer`.
    PointerWithin,
    /// Caller-supplied collision detector.
    Custom(CollisionDetectorFn),
}

impl fmt::Debug for CollisionDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClosestCenter => f.write_str("ClosestCenter"),
            Self::ClosestCenterY => f.write_str("ClosestCenterY"),
            Self::ClosestCenterX => f.write_str("ClosestCenterX"),
            Self::ClosestCorners => f.write_str("ClosestCorners"),
            Self::RectIntersection => f.write_str("RectIntersection"),
            Self::PointerWithin => f.write_str("PointerWithin"),
            Self::Custom(_) => f.write_str("Custom(..)"),
        }
    }
}

impl CollisionDetection {
    /// Evaluates this strategy against `args`.
    pub fn detect(&self, args: &CollisionArgs<'_>) -> Option<DndId> {
        match self {
            Self::ClosestCenter => closest_center(args),
            Self::ClosestCenterY => closest_center_y(args),
            Self::ClosestCenterX => closest_center_x(args),
            Self::ClosestCorners => closest_corners(args),
            Self::RectIntersection => rect_intersection(args),
            Self::PointerWithin => pointer_within(args),
            Self::Custom(f) => f(args),
        }
    }
}

#[inline]
fn rect_center(r: [f32; 4]) -> [f32; 2] {
    [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5]
}

#[inline]
fn rect_area(r: [f32; 4]) -> f32 {
    r[2].max(0.0) * r[3].max(0.0)
}

#[inline]
fn corners(r: [f32; 4]) -> [[f32; 2]; 4] {
    let [x, y, w, h] = r;
    [[x, y], [x + w, y], [x, y + h], [x + w, y + h]]
}

/// Picks the enabled droppable with smallest 2D squared center distance to `args.collision_rect`.
pub fn closest_center(args: &CollisionArgs<'_>) -> Option<DndId> {
    let [acx, acy] = rect_center(args.collision_rect);
    let mut best: Option<(f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let [cx, cy] = rect_center(entry.rect);
        let dist2 = (acx - cx).powi(2) + (acy - cy).powi(2);
        if best.is_none_or(|(b, _)| dist2 < b) {
            best = Some((dist2, entry.id.as_str()));
        }
    }
    best.map(|(_, id)| id.to_owned())
}

/// Picks the enabled droppable with smallest vertical center distance `|cy_a - cy_b|`.
pub fn closest_center_y(args: &CollisionArgs<'_>) -> Option<DndId> {
    let acy = args.collision_rect[1] + args.collision_rect[3] * 0.5;
    let mut best: Option<(f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let cy = entry.rect[1] + entry.rect[3] * 0.5;
        let dist = (acy - cy).abs();
        if best.is_none_or(|(b, _)| dist < b) {
            best = Some((dist, entry.id.as_str()));
        }
    }
    best.map(|(_, id)| id.to_owned())
}

/// Picks the enabled droppable with smallest horizontal center distance `|cx_a - cx_b|`.
pub fn closest_center_x(args: &CollisionArgs<'_>) -> Option<DndId> {
    let acx = args.collision_rect[0] + args.collision_rect[2] * 0.5;
    let mut best: Option<(f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let cx = entry.rect[0] + entry.rect[2] * 0.5;
        let dist = (acx - cx).abs();
        if best.is_none_or(|(b, _)| dist < b) {
            best = Some((dist, entry.id.as_str()));
        }
    }
    best.map(|(_, id)| id.to_owned())
}

/// Picks the enabled droppable with smallest average 4-corner Euclidean distance.
pub fn closest_corners(args: &CollisionArgs<'_>) -> Option<DndId> {
    let ac = corners(args.collision_rect);
    let mut best: Option<(f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let ec = corners(entry.rect);
        let sum = (0..4)
            .map(|i| (ac[i][0] - ec[i][0]).hypot(ac[i][1] - ec[i][1]))
            .sum::<f32>();
        let avg = sum * 0.25;
        if best.is_none_or(|(b, _)| avg < b) {
            best = Some((avg, entry.id.as_str()));
        }
    }
    best.map(|(_, id)| id.to_owned())
}

/// Picks the enabled droppable with greatest overlap ratio `inter / (area_a + area_b - inter)`.
pub fn rect_intersection(args: &CollisionArgs<'_>) -> Option<DndId> {
    let a = args.collision_rect;
    let a_area = rect_area(a);
    let mut best: Option<(f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let b = entry.rect;
        let x0 = a[0].max(b[0]);
        let y0 = a[1].max(b[1]);
        let x1 = (a[0] + a[2].max(0.0)).min(b[0] + b[2].max(0.0));
        let y1 = (a[1] + a[3].max(0.0)).min(b[1] + b[3].max(0.0));
        let inter = (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
        if inter <= 0.0 {
            continue;
        }
        let denom = (a_area + rect_area(b) - inter).max(1e-6);
        let ratio = inter / denom;
        if best.is_none_or(|(b_ratio, _)| ratio > b_ratio) {
            best = Some((ratio, entry.id.as_str()));
        }
    }
    best.map(|(_, id)| id.to_owned())
}

/// Picks the enabled droppable containing `args.pointer` (`[wx, wy]`).
///
/// Nested droppables break ties by smallest area first (so leaf items beat enclosing columns),
/// then closest center to `args.pointer`.
pub fn pointer_within(args: &CollisionArgs<'_>) -> Option<DndId> {
    let [px, py] = args.pointer;
    let mut best: Option<(f32, f32, &str)> = None;
    for entry in args.droppables {
        if entry.disabled {
            continue;
        }
        let r = entry.rect;
        let inside = px >= r[0] && px <= r[0] + r[2].max(0.0) && py >= r[1] && py <= r[1] + r[3].max(0.0);
        if !inside {
            continue;
        }
        let area = rect_area(r);
        let [cx, cy] = rect_center(r);
        let dist2 = (px - cx).powi(2) + (py - cy).powi(2);
        let better = match best {
            None => true,
            Some((b_area, b_dist2, _)) => {
                area < b_area - 0.5 || ((area - b_area).abs() <= 0.5 && dist2 < b_dist2)
            }
        };
        if better {
            best = Some((area, dist2, entry.id.as_str()));
        }
    }
    best.map(|(_, _, id)| id.to_owned())
}

/// Three-band vertical drop placement inside a hierarchical/tree row (`Before` / `Inside` / `After`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VerticalDropZone {
    /// Pointer is in the upper edge band (or above `rect`).
    Before,
    /// Pointer is in the middle nesting band.
    Inside,
    /// Pointer is in the lower edge band (or below `rect`).
    After,
}

/// Classifies `pointer_y` against `rect` (`[x, y, w, h]`) using symmetric top/bottom `edge_ratio`
/// bands (clamped to `0.0..=0.5`, typically `0.25` for Element Plus `Tree`).
pub fn resolve_vertical_drop_zone(
    rect: [f32; 4],
    pointer_y: f32,
    edge_ratio: f32,
) -> VerticalDropZone {
    let h = rect[3].max(1.0);
    if pointer_y < rect[1] {
        return VerticalDropZone::Before;
    }
    if pointer_y > rect[1] + h {
        return VerticalDropZone::After;
    }
    let edge = if edge_ratio.is_finite() {
        edge_ratio.clamp(0.0, 0.5)
    } else {
        0.25
    };
    let ratio = ((pointer_y - rect[1]) / h).clamp(0.0, 1.0);
    if ratio < edge {
        VerticalDropZone::Before
    } else if ratio > 1.0 - edge {
        VerticalDropZone::After
    } else {
        VerticalDropZone::Inside
    }
}

#[cfg(test)]
mod tests {
    use super::super::types::DndData;
    use super::*;

    #[test]
    fn vertical_drop_zone_resolves_bands_and_out_of_bounds() {
        let r = [0.0, 100.0, 200.0, 40.0];
        assert_eq!(resolve_vertical_drop_zone(r, 80.0, 0.25), VerticalDropZone::Before);
        assert_eq!(resolve_vertical_drop_zone(r, 105.0, 0.25), VerticalDropZone::Before);
        assert_eq!(resolve_vertical_drop_zone(r, 120.0, 0.25), VerticalDropZone::Inside);
        assert_eq!(resolve_vertical_drop_zone(r, 135.0, 0.25), VerticalDropZone::After);
        assert_eq!(resolve_vertical_drop_zone(r, 160.0, 0.25), VerticalDropZone::After);
    }

    fn entry(id: &str, rect: [f32; 4], disabled: bool) -> DroppableEntry {
        DroppableEntry {
            id: id.into(),
            rect,
            data: DndData::default(),
            disabled,
        }
    }

    #[test]
    fn center_x_y_corners_and_disabled_skip() {
        let items = vec![
            entry("a", [0.0, 0.0, 100.0, 40.0], false),
            entry("b", [0.0, 48.0, 100.0, 40.0], true),
            entry("c", [120.0, 96.0, 100.0, 40.0], false),
        ];
        let args = CollisionArgs {
            active_id: "a",
            active_rect: items[0].rect,
            collision_rect: [0.0, 62.0, 100.0, 40.0],
            pointer: [50.0, 82.0],
            droppables: &items,
        };
        assert_eq!(closest_center_y(&args).as_deref(), Some("c"));
        assert_eq!(closest_center_x(&args).as_deref(), Some("a"));
        assert_eq!(closest_center(&args).as_deref(), Some("a"));
        assert_eq!(closest_corners(&args).as_deref(), Some("a"));
    }

    #[test]
    fn rect_intersection_requires_positive_overlap() {
        let items = vec![
            entry("a", [0.0, 0.0, 80.0, 40.0], false),
            entry("b", [120.0, 0.0, 80.0, 40.0], false),
        ];
        let miss = CollisionArgs {
            active_id: "a",
            active_rect: items[0].rect,
            collision_rect: [85.0, 0.0, 30.0, 40.0],
            pointer: [100.0, 20.0],
            droppables: &items,
        };
        assert_eq!(rect_intersection(&miss), None);

        let hit = CollisionArgs {
            collision_rect: [95.0, 0.0, 60.0, 40.0],
            ..miss
        };
        assert_eq!(rect_intersection(&hit).as_deref(), Some("b"));
    }

    #[test]
    fn pointer_within_prefers_smallest_nested_droppable() {
        let items = vec![
            entry("col-todo", [0.0, 0.0, 260.0, 400.0], false),
            entry("card-2", [16.0, 80.0, 228.0, 60.0], false),
        ];
        let on_card = CollisionArgs {
            active_id: "card-1",
            active_rect: [16.0, 12.0, 228.0, 60.0],
            collision_rect: [16.0, 82.0, 228.0, 60.0],
            pointer: [120.0, 100.0],
            droppables: &items,
        };
        assert_eq!(pointer_within(&on_card).as_deref(), Some("card-2"));

        let on_column_only = CollisionArgs {
            pointer: [120.0, 250.0],
            ..on_card
        };
        assert_eq!(pointer_within(&on_column_only).as_deref(), Some("col-todo"));
    }
}
