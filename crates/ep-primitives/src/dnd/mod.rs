//! `@dnd-kit`-inspired, universally composable drag-and-drop and sortable primitives for Rune.
//!
//! Works directly with arbitrary `El`s or any `element-plus-rune` component (`Table`, `Tag`,
//! `Tabs`, Kanban boards, grids, etc.) via scoped [`WidgetStore`](crate::store::WidgetStore)
//! state — zero `thread_local!`, zero global statics, and smooth `0.20s EASE_OUT` sibling slides
//! with `Escape` cancellation flyback.
//!
//! ```rust
//! use ep_primitives::dnd::{
//!     CollisionDetection, DndContext, DragModifier, SortingStrategy, array_move,
//! };
//! use ep_primitives::prelude::*;
//! use rune::{El, col, row, text};
//!
//! #[derive(Default)]
//! struct Board {
//!     items: Vec<String>,
//! }
//!
//! fn view_list(s: &Board, cx: &UiCtx) -> El {
//!     let theme = cx.theme();
//!     let ids = s.items.clone();
//!     DndContext::new("my-list")
//!         .collision_detection(CollisionDetection::ClosestCenterY)
//!         .modifier(DragModifier::RestrictToVerticalAxis)
//!         .on_drag_end(move |st: &mut Board, ev, _| {
//!             if let Some((from, to)) = ev.sortable_indices(&st.items) {
//!                 array_move(&mut st.items, from, to);
//!             }
//!         })
//!         .build(cx, |dnd| {
//!             let sortable = dnd
//!                 .sortable(ids)
//!                 .strategy(SortingStrategy::VerticalList);
//!             col()
//!                 .w(280.0)
//!                 .gap(8.0)
//!                 .children(s.items.iter().map(|id| {
//!                     let item = sortable.item(id);
//!                     let card = row()
//!                         .key(format!("card-{id}"))
//!                         .w_full()
//!                         .h(40.0)
//!                         .px(12.0)
//!                         .center_y()
//!                         .child(item.wrap_content(text(id.clone())));
//!                     item.attach_draggable_node(card, theme)
//!                 }))
//!         })
//! }
//! ```

pub mod collision;
pub mod context;
pub mod handles;
pub mod modifiers;
pub mod overlay;
pub mod sortable;
pub mod types;

pub use collision::{
    CollisionArgs, CollisionDetection, CollisionDetectorFn, VerticalDropZone, closest_center,
    closest_center_x, closest_center_y, closest_corners, pointer_within, rect_intersection,
    resolve_vertical_drop_zone,
};
pub use context::{DndContext, DndHandle};
pub use handles::{DraggableHandle, DroppableHandle, PersistentDragOffset};
pub use modifiers::{DragModifier, DragModifierFn, ModifierArgs, apply_modifiers};
pub use overlay::{DragOverlay, DragOverlayStyle};
pub use sortable::{
    SORTABLE_DURATION, SortableContext, SortableDragStyle, SortableItem, SortingStrategy,
    sortable_curve,
};
pub use types::{
    ActiveDrag, DndData, DndId, DndItemRef, DragCancelEvent, DragCancelFn, DragEndEvent,
    DragEndFn, DragMoveEvent, DragMoveFn, DragOverEvent, DragOverFn, DragStartEvent, DragStartFn,
    DroppableEntry, PointerActivation,
};

/// Moves element `from` to `to` in-place (official `@dnd-kit/sortable` `arrayMove` equivalent).
pub fn array_move<T>(items: &mut [T], from: usize, to: usize) {
    if from >= items.len() || to >= items.len() || from == to {
        return;
    }
    if from < to {
        items[from..=to].rotate_left(1);
    } else {
        items[to..=from].rotate_right(1);
    }
}

/// Returns a cloned `Vec<T>` with element `from` moved to `to`.
pub fn array_move_vec<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut out = items.to_vec();
    array_move(&mut out, from, to);
    out
}

/// Moves `item_key` inside `order` to `target_idx` in-place when present.
pub fn reorder_keys_at(order: &mut [String], item_key: &str, target_idx: usize) {
    let Some(cur_idx) = order.iter().position(|k| k == item_key) else {
        return;
    };
    if cur_idx == target_idx || target_idx >= order.len() {
        return;
    }
    array_move(order, cur_idx, target_idx);
}
