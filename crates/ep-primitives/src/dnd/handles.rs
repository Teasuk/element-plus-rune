//! [`DraggableHandle`] and [`DroppableHandle`] decorators for attaching `@dnd-kit`-style
//! sensors, droppable targets, and transforms onto arbitrary `El` subtrees.

use rune::{Anim, Cursor, DragHandler, El, LayoutHandler};

use ep_tokens::theme::ElTheme;

use super::context::DndHandle;
use super::sortable::sortable_curve;
use super::types::{DndData, SortableFallbackSpec};

/// Handle decorating any arbitrary `El` as a draggable source (mirroring `@dnd-kit` `useDraggable`).
#[derive(Clone)]
pub struct DraggableHandle {
    pub(crate) dnd: DndHandle,
    pub(crate) id: String,
    pub(crate) data: DndData,
    pub(crate) disabled: bool,
    pub(crate) cursor: Cursor,
    pub(crate) active_cursor: Cursor,
}

impl DraggableHandle {
    /// Attaches metadata readable inside `on_drag_*` callbacks.
    pub fn data(mut self, data: DndData) -> Self {
        self.data = data;
        self
    }

    /// Disables drag initiation on this item when `disabled` is true.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets resting and active cursors (defaults to `Cursor::Grab` / `Cursor::Grabbing`).
    pub fn cursor(mut self, resting: Cursor, grabbing: Cursor) -> Self {
        self.cursor = resting;
        self.active_cursor = grabbing;
        self
    }

    /// Returns `true` when this node is currently being dragged past activation distance.
    pub fn is_dragging(&self) -> bool {
        self.dnd
            .state
            .active_snapshot()
            .is_some_and(|a| a.active && a.id == self.id)
    }

    /// Returns this node's current modified `[dx, dy]` displacement while dragged, else `[0.0, 0.0]`.
    pub fn transform(&self) -> [f32; 2] {
        self.dnd
            .state
            .active_snapshot()
            .filter(|a| a.active && a.id == self.id)
            .map_or([0.0, 0.0], |a| a.delta)
    }

    /// Builds the underlying [`DragHandler`] for manual element composition.
    pub fn drag_handler(&self) -> DragHandler {
        self.drag_handler_with_fallback(None)
    }

    pub(crate) fn drag_handler_with_fallback(
        &self,
        fallback: Option<SortableFallbackSpec>,
    ) -> DragHandler {
        self.dnd
            .build_drag_handler(self.id.clone(), self.data.clone(), fallback)
    }

    /// Attaches pointer drag listeners and cursor state onto `el` (no-op if disabled).
    pub fn attach_listeners(&self, el: El) -> El {
        self.attach_listeners_with_fallback(el, None)
    }

    pub(crate) fn attach_listeners_with_fallback(
        &self,
        el: El,
        fallback: Option<SortableFallbackSpec>,
    ) -> El {
        if self.disabled {
            return el;
        }
        let cursor = if self.is_dragging() {
            self.active_cursor
        } else {
            self.cursor
        };
        let mut out = el
            .cursor(cursor)
            .drag_threshold(1.0)
            .on_drag_handler(self.drag_handler_with_fallback(fallback));
        if self.dnd.activation.distance > 1.0 {
            out = out.click_slop(self.dnd.activation.distance);
        }
        out
    }

    /// Attaches layout rect observation onto `el` without modifying pointer listeners or transform.
    pub fn attach_node(&self, el: El) -> El {
        self.dnd.state.touch_rect_epoch(&self.id);
        let st = self.dnd.state.clone();
        let id = self.id.clone();
        el.chain_on_layout_handler(LayoutHandler::any(move |rect, tx| {
            tx.live_only();
            if !st.is_actively_dragging() {
                st.record_rect(&id, rect);
            }
        }))
    }

    /// Combines node rect observation, drag listeners, `.selectable(false)`, 1:1 offset while
    /// dragged, and smooth return curve on release/cancel.
    pub fn attach_with_transform(&self, el: El, theme: &ElTheme) -> El {
        let mut out = self.attach_node(el);
        out = self.attach_listeners(out);
        if !self.disabled {
            out = out.selectable(false);
        }
        let [dx, dy] = self.transform();
        let is_dragging = self.is_dragging();
        if theme.motion {
            let curve = sortable_curve();
            out = out.animated_changes().frame_motion(curve).offset(dx, dy);
            if is_dragging {
                out = out.offset_motion(Anim::INSTANT).raise();
            } else {
                out = out.offset_motion(curve);
            }
        } else {
            out = out
                .instant_changes()
                .frame_motion(Anim::INSTANT)
                .offset(dx, dy)
                .offset_motion(Anim::INSTANT);
            if is_dragging {
                out = out.raise();
            }
        }
        out
    }
}

/// Persistent accumulated `[x, y]` offset for free-dragging widgets (floating buttons, dialogs)
/// stored per-instance inside [`WidgetStore`](crate::store::WidgetStore).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PersistentDragOffset {
    pub x: f32,
    pub y: f32,
}

impl PersistentDragOffset {
    /// Reads the current accumulated offset for `key` from `cx.store()`.
    pub fn read(cx: &crate::context::UiCtx, key: &str) -> Self {
        cx.store()
            .get::<Self>(cx.scope(), key)
            .unwrap_or_default()
    }

    /// Adds `[dx, dy]` to the persisted offset for `key` inside `store`.
    pub fn commit(store: &crate::store::WidgetStore, scope: &str, key: &str, delta: [f32; 2]) {
        store.update(scope, key, Self::default, |pos| {
            pos.x += delta[0];
            pos.y += delta[1];
        });
    }

    /// Clears any persisted offset entry for `key`.
    pub fn reset(store: &crate::store::WidgetStore, scope: &str, key: &str) {
        store.remove::<Self>(scope, key);
    }

    /// Returns the live `[x, y]` display offset combining persisted base + active drag delta.
    pub fn combined_with(self, live_delta: [f32; 2]) -> [f32; 2] {
        [self.x + live_delta[0], self.y + live_delta[1]]
    }
}

/// Handle decorating any arbitrary `El` as a droppable target (mirroring `@dnd-kit` `useDroppable`).
#[derive(Clone)]
pub struct DroppableHandle {
    pub(crate) dnd: DndHandle,
    pub(crate) id: String,
    pub(crate) data: DndData,
    pub(crate) disabled: bool,
}

impl DroppableHandle {
    /// Attaches metadata exposed via `DragOverEvent::over` and `DragEndEvent::over`.
    pub fn data(mut self, data: DndData) -> Self {
        self.data = data;
        self
    }

    /// Excludes this droppable from collision detection when `disabled` is true.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns `true` when this droppable is the active collision target.
    pub fn is_over(&self) -> bool {
        !self.disabled
            && self
                .dnd
                .state
                .active_snapshot()
                .is_some_and(|a| a.active && a.over_id.as_deref() == Some(self.id.as_str()))
    }

    /// Registers this droppable for collision detection and observes its resting window rect.
    pub fn attach(&self, el: El) -> El {
        self.dnd
            .state
            .register_droppable(&self.id, self.data.clone(), self.disabled);
        let st = self.dnd.state.clone();
        let id = self.id.clone();
        el.chain_on_layout_handler(LayoutHandler::any(move |rect, tx| {
            tx.live_only();
            if !st.is_actively_dragging() {
                st.record_rect(&id, rect);
            }
        }))
    }
}
