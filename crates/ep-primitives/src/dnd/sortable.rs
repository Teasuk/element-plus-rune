//! `@dnd-kit/sortable`-inspired [`SortableContext`], [`SortableItem`], [`SortingStrategy`],
//! [`SortableDragStyle`], smooth `0.20s EASE_OUT` sibling slide motion, and `Escape` flyback.

use rune::{Anim, Color, Cursor, Curve, Easing, El, Shadow};

use ep_tokens::theme::ElTheme;

use super::context::DndHandle;
use super::types::{DndData, SortableFallbackSpec};

/// Duration of sibling slide and release/cancel flyback transitions (seconds).
pub const SORTABLE_DURATION: f32 = 0.20;

/// Non-overshooting Element Plus sortable transition curve matching CSS `200ms ease`.
pub fn sortable_curve() -> Curve {
    Curve::tween(SORTABLE_DURATION, Easing::EASE_OUT)
}

/// Displacement calculation strategy used by [`SortableContext`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortingStrategy {
    /// Shifts displaced siblings vertically (`-pitch_y` / `+pitch_y`), supporting variable heights.
    #[default]
    VerticalList,
    /// Shifts displaced siblings horizontally along a row, falling back to 2D on wrapped lines.
    HorizontalList,
    /// Translates each displaced item directly toward its adjacent grid slot (`[dx, dy]`).
    RectSorting,
    /// Computes drop target (`over`) without displacing sibling layout positions mid-drag.
    Disabled,
}

/// Visual chrome applied to the active item in [`SortableItem::attach_node`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SortableDragStyle {
    /// Lifts the active item 1:1 with cursor, raises z-order, fills `bg_color_overlay`, and adds shadow.
    #[default]
    Lift,
    /// Translates the active item 1:1 with cursor and raises z-order without altering background/shadow.
    TranslateOnly,
    /// Keeps the active slot dimmed as an animated placeholder (paired with `DragOverlay`).
    OverlaySource { dim_opacity: f32 },
    /// Leaves all active-item opacity/fill/shadow styling to the caller.
    Custom,
}

/// Container coordinating ordered sortable items inside a [`DndHandle`].
#[derive(Clone)]
pub struct SortableContext {
    dnd: DndHandle,
    items: Vec<String>,
    strategy: SortingStrategy,
    container_id: Option<String>,
    fallback_item_size: f32,
}

impl SortableContext {
    /// Creates a [`SortableContext`] ordered by `items`.
    pub fn new(dnd: &DndHandle, items: Vec<String>) -> Self {
        Self {
            dnd: dnd.clone(),
            items,
            strategy: SortingStrategy::VerticalList,
            container_id: None,
            fallback_item_size: 44.0,
        }
    }

    /// Configures sibling displacement geometry ([`SortingStrategy`]).
    pub fn strategy(mut self, strategy: SortingStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    /// Tags registered sortable items with `container_id` metadata for cross-container drags.
    pub fn container_id(mut self, container_id: impl Into<String>) -> Self {
        self.container_id = Some(container_id.into());
        self
    }

    /// Fallback row/item pitch in logical points for virtualized/unmounted items (default `44.0`).
    pub fn fallback_item_size(mut self, size_px: f32) -> Self {
        if size_px.is_finite() && size_px > 0.0 {
            self.fallback_item_size = size_px.max(16.0);
        }
        self
    }

    /// Returns `true` while an item belonging to `items` is actively dragging.
    pub fn is_sorting(&self) -> bool {
        self.active_index().is_some()
    }

    /// Returns the index in `items` of the actively dragged node, if active.
    pub fn active_index(&self) -> Option<usize> {
        let active = self.dnd.active().filter(|a| a.active)?;
        self.items.iter().position(|id| id == &active.id)
    }

    /// Returns the index in `items` of the current `over` target node, if present in `items`.
    pub fn over_index(&self) -> Option<usize> {
        let active = self.dnd.active().filter(|a| a.active)?;
        let oid = active.over_id.as_deref()?;
        self.items.iter().position(|id| id == oid)
    }

    /// Returns a [`SortableItem`] handle for `id` (even before layout measurement).
    pub fn item(&self, id: &str) -> SortableItem {
        let index = self
            .items
            .iter()
            .position(|k| k == id)
            .unwrap_or(usize::MAX);
        let mut data = DndData::new();
        if let Some(cid) = &self.container_id {
            data.container_id = Some(cid.clone());
        }
        if index != usize::MAX {
            data.index = Some(index);
        }
        SortableItem {
            ctx: self.clone(),
            id: id.to_owned(),
            index,
            data,
            disabled: false,
            drag_style: SortableDragStyle::Lift,
            cursor: Cursor::Grab,
            active_cursor: Cursor::Grabbing,
        }
    }

    fn fallback_spec(&self) -> SortableFallbackSpec {
        SortableFallbackSpec {
            items: self.items.clone(),
            vertical: self.strategy == SortingStrategy::VerticalList,
            fallback_step: self.fallback_item_size,
            container_id: self.container_id.clone(),
        }
    }
}

#[inline]
fn adjacent_gap_along_axis(
    slots: &[Option<[f32; 4]>],
    from: usize,
    axis: usize,
) -> f32 {
    let size_idx = axis + 2;
    if let (Some(Some(cur)), Some(Some(next))) = (slots.get(from), slots.get(from + 1)) {
        let gap = next[axis] - (cur[axis] + cur[size_idx]);
        if gap.is_finite() && gap >= 0.0 {
            return gap;
        }
    }
    if from > 0
        && let (Some(Some(prev)), Some(Some(cur))) = (slots.get(from - 1), slots.get(from))
    {
        let gap = cur[axis] - (prev[axis] + prev[size_idx]);
        if gap.is_finite() && gap >= 0.0 {
            return gap;
        }
    }
    0.0
}

pub(crate) fn compute_sibling_shift(
    strategy: SortingStrategy,
    slots: &[Option<[f32; 4]>],
    from: usize,
    target: usize,
    idx: usize,
    fallback_size: f32,
) -> [f32; 2] {
    if strategy == SortingStrategy::Disabled || from == target || idx == from {
        return [0.0, 0.0];
    }
    let dir = if from < target && idx > from && idx <= target {
        -1.0
    } else if from > target && idx >= target && idx < from {
        1.0
    } else {
        return [0.0, 0.0];
    };

    match strategy {
        SortingStrategy::Disabled => [0.0, 0.0],
        SortingStrategy::VerticalList => {
            let drag_h = slots
                .get(from)
                .and_then(|r| *r)
                .map_or(fallback_size, |r| r[3])
                .max(1.0);
            let gap = adjacent_gap_along_axis(slots, from, 1);
            [0.0, dir * (drag_h + gap)]
        }
        SortingStrategy::HorizontalList => {
            let same_row = match (
                slots.get(from).and_then(|r| *r),
                slots.get(target).and_then(|r| *r),
            ) {
                (Some(rf), Some(rt)) => (rf[1] - rt[1]).abs() < rf[3].max(16.0) * 0.5,
                _ => true,
            };
            if !same_row {
                return rect_sorting_shift(slots, from, target, idx);
            }
            let drag_w = slots
                .get(from)
                .and_then(|r| *r)
                .map_or(fallback_size, |r| r[2])
                .max(1.0);
            let gap = adjacent_gap_along_axis(slots, from, 0);
            [dir * (drag_w + gap), 0.0]
        }
        SortingStrategy::RectSorting => rect_sorting_shift(slots, from, target, idx),
    }
}

fn rect_sorting_shift(
    slots: &[Option<[f32; 4]>],
    from: usize,
    target: usize,
    idx: usize,
) -> [f32; 2] {
    let dst_idx = if from < target && idx > from && idx <= target {
        idx - 1
    } else if from > target && idx >= target && idx < from {
        idx + 1
    } else {
        return [0.0, 0.0];
    };
    let (Some(Some(src)), Some(Some(dst))) = (slots.get(idx), slots.get(dst_idx)) else {
        return [0.0, 0.0];
    };
    [dst[0] - src[0], dst[1] - src[1]]
}

fn compute_placeholder_shift(
    strategy: SortingStrategy,
    slots: &[Option<[f32; 4]>],
    from: usize,
    target: usize,
) -> [f32; 2] {
    if strategy == SortingStrategy::Disabled || from == target {
        return [0.0, 0.0];
    }
    let (Some(Some(src)), Some(Some(dst))) = (slots.get(from), slots.get(target)) else {
        return [0.0, 0.0];
    };
    match strategy {
        SortingStrategy::Disabled => [0.0, 0.0],
        SortingStrategy::VerticalList => [0.0, dst[1] - src[1]],
        SortingStrategy::HorizontalList => {
            if (src[1] - dst[1]).abs() < src[3].max(16.0) * 0.5 {
                [dst[0] - src[0], 0.0]
            } else {
                [dst[0] - src[0], dst[1] - src[1]]
            }
        }
        SortingStrategy::RectSorting => [dst[0] - src[0], dst[1] - src[1]],
    }
}

/// Per-item handle inside [`SortableContext`] (mirroring `@dnd-kit/sortable` `useSortable`).
#[derive(Clone)]
pub struct SortableItem {
    ctx: SortableContext,
    id: String,
    index: usize,
    data: DndData,
    disabled: bool,
    drag_style: SortableDragStyle,
    cursor: Cursor,
    active_cursor: Cursor,
}

impl SortableItem {
    /// Returns this item's sortable identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns this item's index in `SortableContext::items` (`usize::MAX` if absent).
    pub const fn index(&self) -> usize {
        self.index
    }

    /// Returns `true` when this specific item is actively being dragged.
    pub fn is_dragging(&self) -> bool {
        self.ctx
            .dnd
            .active()
            .is_some_and(|a| a.active && a.id == self.id)
    }

    /// Returns `true` while any item in this [`SortableContext`] is actively sorting.
    pub fn is_sorting(&self) -> bool {
        self.ctx.is_sorting()
    }

    /// Returns `true` when this item is currently the hovered drop slot.
    pub fn is_over(&self) -> bool {
        !self.disabled && self.ctx.dnd.over_id().as_deref() == Some(self.id.as_str())
    }

    /// Returns the index of the actively dragged item within `SortableContext::items`, if sorting.
    pub fn active_index(&self) -> Option<usize> {
        self.ctx.active_index()
    }

    /// Returns the index of the current target slot within `SortableContext::items`, if sorting.
    pub fn over_index(&self) -> Option<usize> {
        self.ctx.over_index()
    }

    /// Overrides the drag displacement visual style ([`SortableDragStyle`]).
    pub fn drag_style(mut self, drag_style: SortableDragStyle) -> Self {
        self.drag_style = drag_style;
        self
    }

    /// Disables dragging and collision matching for this item when `disabled` is true.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches custom metadata to this sortable item.
    pub fn data(mut self, data: DndData) -> Self {
        self.data = data;
        self
    }

    /// Customizes resting and active cursors for handle/draggable attachment.
    pub fn cursor(mut self, resting: Cursor, grabbing: Cursor) -> Self {
        self.cursor = resting;
        self.active_cursor = grabbing;
        self
    }

    /// Computes this item's target `[dx, dy]` transform offset for the current frame.
    pub fn transform(&self) -> [f32; 2] {
        if self.ctx.strategy == SortingStrategy::Disabled || self.index == usize::MAX {
            return [0.0, 0.0];
        }
        let Some(active) = self.ctx.dnd.active().filter(|a| a.active) else {
            return [0.0, 0.0];
        };
        let Some(from) = self.ctx.items.iter().position(|k| k == &active.id) else {
            return [0.0, 0.0];
        };
        let target = active
            .over_id
            .as_deref()
            .and_then(|oid| self.ctx.items.iter().position(|k| k == oid))
            .unwrap_or(from);

        let slots: Vec<Option<[f32; 4]>> = self
            .ctx
            .items
            .iter()
            .map(|k| self.ctx.dnd.state.snapshot_rect_of(k))
            .collect();

        if active.id == self.id {
            match self.drag_style {
                SortableDragStyle::Lift | SortableDragStyle::TranslateOnly => active.delta,
                SortableDragStyle::OverlaySource { .. } => {
                    compute_placeholder_shift(self.ctx.strategy, &slots, from, target)
                }
                SortableDragStyle::Custom => [0.0, 0.0],
            }
        } else {
            compute_sibling_shift(
                self.ctx.strategy,
                &slots,
                from,
                target,
                self.index,
                self.ctx.fallback_item_size,
            )
        }
    }

    /// Returns the sortable transition curve (`None` for the directly pointer-tracked item).
    pub fn transition_curve(&self) -> Option<Curve> {
        let direct_track = self.is_dragging()
            && matches!(
                self.drag_style,
                SortableDragStyle::Lift | SortableDragStyle::TranslateOnly
            );
        (!direct_track).then(sortable_curve)
    }

    /// Attaches drag listeners + cursor styling to a dedicated drag-handle element.
    pub fn attach_handle(&self, el: El) -> El {
        if self.disabled {
            return el;
        }
        self.ctx
            .dnd
            .draggable(self.id.clone())
            .data(self.data.clone())
            .disabled(self.disabled)
            .cursor(self.cursor, self.active_cursor)
            .attach_listeners_with_fallback(el, Some(self.ctx.fallback_spec()))
    }

    /// Attaches drag listeners to `el` without modifying transform/motion.
    pub fn attach_listeners(&self, el: El) -> El {
        self.attach_handle(el)
    }

    /// Registers droppable metadata and observes layout rect without applying transforms/motion.
    pub fn attach_droppable(&self, el: El) -> El {
        self.ctx
            .dnd
            .droppable(self.id.clone())
            .data(self.data.clone())
            .disabled(self.disabled)
            .attach(el)
    }

    /// Attaches droppable registration, rect measurement, sortable transform, `0.20s` slide curve,
    /// and configured [`SortableDragStyle`] onto `el`.
    pub fn attach_node(&self, el: El, theme: &ElTheme) -> El {
        let mut node = self.attach_droppable(el);
        let [dx, dy] = self.transform();
        let is_dragging = self.is_dragging();
        let curve = sortable_curve();
        let direct_track = is_dragging
            && matches!(
                self.drag_style,
                SortableDragStyle::Lift | SortableDragStyle::TranslateOnly
            );

        node = if theme.motion {
            let mut n = node.animated_changes().frame_motion(curve).offset(dx, dy);
            n = if direct_track {
                n.offset_motion(Anim::INSTANT)
            } else {
                n.offset_motion(curve)
            };
            n
        } else {
            node.instant_changes()
                .frame_motion(Anim::INSTANT)
                .offset(dx, dy)
                .offset_motion(Anim::INSTANT)
        };

        match self.drag_style {
            SortableDragStyle::Lift => {
                if is_dragging {
                    let shadow = Color::BLACK.alpha(if theme.dark { 0.36 } else { 0.12 });
                    node = node
                        .raise()
                        .fill(theme.bg_color_overlay)
                        .box_shadow(Shadow {
                            y: 6.0,
                            blur: 16.0,
                            color: shadow,
                            ..Shadow::default()
                        });
                }
            }
            SortableDragStyle::TranslateOnly => {
                if is_dragging {
                    node = node.raise();
                }
            }
            SortableDragStyle::OverlaySource { dim_opacity } => {
                node = node.opacity_motion(Anim::INSTANT);
                if is_dragging {
                    node = node.opacity(dim_opacity.clamp(0.0, 1.0));
                }
            }
            SortableDragStyle::Custom => {
                node = node.opacity_motion(Anim::INSTANT);
            }
        }
        node
    }

    /// Combines [`Self::attach_node`], [`Self::attach_handle`], and `.selectable(false)` for
    /// whole-item drag-sorting.
    pub fn attach_draggable_node(&self, el: El, theme: &ElTheme) -> El {
        let mut node = self.attach_node(el, theme);
        if !self.disabled {
            node = self.attach_handle(node.selectable(false));
        }
        node
    }

    /// Wraps inner item content with `.instant_changes()` so animated `.animated_changes()` on the
    /// outer sortable row does not unexpectedly animate child enter/exit transitions.
    pub fn wrap_content(&self, el: El) -> El {
        el.instant_changes()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{array_move, array_move_vec, reorder_keys_at};
    use super::*;

    #[test]
    fn array_move_and_reorder_helpers() {
        let mut v = vec!["a".to_owned(), "b".to_owned(), "c".to_owned(), "d".to_owned()];
        array_move(&mut v, 0, 2);
        assert_eq!(v, vec!["b", "c", "a", "d"]);
        array_move(&mut v, 3, 1);
        assert_eq!(v, vec!["b", "d", "c", "a"]);
        assert_eq!(array_move_vec(&v, 2, 0), vec!["c", "b", "d", "a"]);

        reorder_keys_at(&mut v, "a", 1);
        assert_eq!(v, vec!["b", "a", "d", "c"]);
    }

    #[test]
    fn vertical_variable_height_with_gap_shifts_accurately() {
        // Row 0: h=40 (gap 8), Row 1: h=80 (gap 8), Row 2: h=44
        let slots = vec![
            Some([0.0, 0.0, 300.0, 40.0]),
            Some([0.0, 48.0, 300.0, 80.0]),
            Some([0.0, 136.0, 300.0, 44.0]),
        ];
        // Dragging row 1 (80 + 8 = 88) up to slot 0 -> row 0 shifts down +88
        assert_eq!(
            compute_sibling_shift(SortingStrategy::VerticalList, &slots, 1, 0, 0, 44.0),
            [0.0, 88.0]
        );
        // Dragging row 0 (40 + 8 = 48) down to slot 1 -> row 1 shifts up -48
        assert_eq!(
            compute_sibling_shift(SortingStrategy::VerticalList, &slots, 0, 1, 1, 44.0),
            [0.0, -48.0]
        );
    }

    #[test]
    fn horizontal_and_2d_rect_sorting_displacement() {
        let row_slots = vec![
            Some([0.0, 0.0, 60.0, 24.0]),
            Some([68.0, 0.0, 80.0, 24.0]),
            Some([156.0, 0.0, 50.0, 24.0]),
        ];
        assert_eq!(
            compute_sibling_shift(SortingStrategy::HorizontalList, &row_slots, 0, 2, 1, 40.0),
            [-68.0, 0.0]
        );

        let grid_slots = vec![
            Some([0.0, 0.0, 100.0, 60.0]),
            Some([116.0, 0.0, 100.0, 60.0]),
            Some([0.0, 76.0, 100.0, 60.0]),
            Some([116.0, 76.0, 100.0, 60.0]),
        ];
        // Drag item 0 to slot 2: item 1 -> slot 0, item 2 -> slot 1
        assert_eq!(
            compute_sibling_shift(SortingStrategy::RectSorting, &grid_slots, 0, 2, 1, 60.0),
            [-116.0, 0.0]
        );
        assert_eq!(
            compute_sibling_shift(SortingStrategy::RectSorting, &grid_slots, 0, 2, 2, 60.0),
            [116.0, -76.0]
        );
    }
}
