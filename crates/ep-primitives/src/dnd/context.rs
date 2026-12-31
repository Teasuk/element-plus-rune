//! Core `@dnd-kit/core`-inspired [`DndContext`], [`DndHandle`], [`DraggableHandle`], and
//! [`DroppableHandle`] primitives backed per-instance by [`WidgetStore`](crate::store::WidgetStore).

use std::rc::Rc;

use rune::{Cursor, Drag, DragHandler, El, LayoutHandler, Phase, StateAccess, Tx};

use crate::context::UiCtx;

use super::collision::{CollisionArgs, CollisionDetection};
use super::handles::{DraggableHandle, DroppableHandle};
use super::modifiers::{DragModifier, apply_modifiers};
use super::sortable::SortableContext;
use super::types::{
    ActiveDrag, DndData, DndItemRef, DndStateHandle, DndStoreState, DragCancelEvent,
    DragCancelFn, DragEndEvent, DragEndFn, DragMoveEvent, DragMoveFn, DragOverEvent, DragOverFn,
    DragStartEvent, DragStartFn, DroppableEntry, PointerActivation, SortableFallbackSpec,
};

fn build_snapshot_droppables(
    inner: &DndStoreState,
    dragged_id: &str,
    initial_rect: [f32; 4],
    fallback: Option<&SortableFallbackSpec>,
) -> Vec<DroppableEntry> {
    let mut snapshot: Vec<DroppableEntry> = inner
        .live_droppables
        .iter()
        .filter_map(|meta| {
            inner
                .measured_rects
                .get(&meta.id)
                .map(|(rect, _)| DroppableEntry {
                    id: meta.id.clone(),
                    rect: *rect,
                    data: meta.data.clone(),
                    disabled: meta.disabled,
                })
        })
        .collect();

    if let Some(spec) = fallback
        && let Some(from_idx) = spec.items.iter().position(|k| k == dragged_id)
    {
        for (idx, item_id) in spec.items.iter().enumerate() {
            if snapshot.iter().any(|e| &e.id == item_id) {
                continue;
            }
            let rect = inner
                .measured_rects
                .get(item_id)
                .map(|(r, _)| *r)
                .unwrap_or_else(|| {
                    let delta = (idx as f32 - from_idx as f32) * spec.fallback_step;
                    if spec.vertical {
                        [
                            initial_rect[0],
                            initial_rect[1] + delta,
                            initial_rect[2],
                            initial_rect[3],
                        ]
                    } else {
                        [
                            initial_rect[0] + delta,
                            initial_rect[1],
                            initial_rect[2],
                            initial_rect[3],
                        ]
                    }
                });
            let mut data = DndData::new().with_index(idx);
            if let Some(cid) = &spec.container_id {
                data.container_id = Some(cid.clone());
            }
            snapshot.push(DroppableEntry {
                id: item_id.clone(),
                rect,
                data,
                disabled: false,
            });
        }
    }

    snapshot
}

fn find_droppable_ref(snapshot: &[DroppableEntry], over_id: Option<&str>) -> Option<DndItemRef> {
    let oid = over_id?;
    snapshot.iter().find(|e| e.id == oid).map(|e| DndItemRef {
        id: e.id.clone(),
        rect: e.rect,
        data: e.data.clone(),
    })
}

/// Top-level `@dnd-kit/core`-style drag-and-drop coordinator scoped in `WidgetStore`.
#[derive(Clone)]
pub struct DndContext {
    id: String,
    activation: PointerActivation,
    move_instant: bool,
    collision: CollisionDetection,
    modifiers: Vec<DragModifier>,
    on_start: Option<DragStartFn>,
    on_move: Option<DragMoveFn>,
    on_over: Option<DragOverFn>,
    on_end: Option<DragEndFn>,
    on_cancel: Option<DragCancelFn>,
}

impl DndContext {
    /// Creates a new drag-and-drop context keyed by `id` within the active [`UiCtx`] scope.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            activation: PointerActivation::default(),
            move_instant: false,
            collision: CollisionDetection::default(),
            modifiers: Vec::new(),
            on_start: None,
            on_move: None,
            on_over: None,
            on_end: None,
            on_cancel: None,
        }
    }

    /// Sets the pointer travel threshold (logical points) before drag activation (default `1.0`).
    pub fn activation_distance(mut self, distance_px: f32) -> Self {
        self.activation.distance = if distance_px.is_finite() && distance_px > 0.0 {
            distance_px
        } else {
            0.0
        };
        self
    }

    /// Uses `tx.instant()` instead of `tx.animated()` for pointer moves and commits/cancels,
    /// suited to 1:1 free-floating drags (floating buttons, dialogs) with zero layout spring lag.
    pub fn move_instant(mut self, instant: bool) -> Self {
        self.move_instant = instant;
        self
    }

    /// Sets the [`CollisionDetection`] strategy used to resolve `over` drop targets.
    pub fn collision_detection(mut self, detection: CollisionDetection) -> Self {
        self.collision = detection;
        self
    }

    /// Appends a single [`DragModifier`] delta constraint.
    pub fn modifier(mut self, modifier: DragModifier) -> Self {
        self.modifiers.push(modifier);
        self
    }

    /// Appends multiple [`DragModifier`] transforms evaluated in order.
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = DragModifier>) -> Self {
        self.modifiers.extend(modifiers);
        self
    }

    /// Registers a state-typed [`DragStartEvent`] listener.
    pub fn on_drag_start<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DragStartEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_start = Some(Rc::new(move |s, ev, tx| f(s.downcast::<S>(), ev, tx)));
        self
    }

    /// Registers a type-erased [`DragStartEvent`] listener.
    pub fn on_drag_start_erased(
        mut self,
        f: impl Fn(StateAccess<'_>, &DragStartEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_start = Some(Rc::new(f));
        self
    }

    /// Registers a state-typed [`DragMoveEvent`] listener.
    pub fn on_drag_move<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DragMoveEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(move |s, ev, tx| f(s.downcast::<S>(), ev, tx)));
        self
    }

    /// Registers a type-erased [`DragMoveEvent`] listener.
    pub fn on_drag_move_erased(
        mut self,
        f: impl Fn(StateAccess<'_>, &DragMoveEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_move = Some(Rc::new(f));
        self
    }

    /// Registers a state-typed [`DragOverEvent`] listener (fires when `over` target changes).
    pub fn on_drag_over<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DragOverEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_over = Some(Rc::new(move |s, ev, tx| f(s.downcast::<S>(), ev, tx)));
        self
    }

    /// Registers a type-erased [`DragOverEvent`] listener.
    pub fn on_drag_over_erased(
        mut self,
        f: impl Fn(StateAccess<'_>, &DragOverEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_over = Some(Rc::new(f));
        self
    }

    /// Registers a state-typed [`DragEndEvent`] listener.
    pub fn on_drag_end<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DragEndEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_end = Some(Rc::new(move |s, ev, tx| f(s.downcast::<S>(), ev, tx)));
        self
    }

    /// Registers a type-erased [`DragEndEvent`] listener.
    pub fn on_drag_end_erased(
        mut self,
        f: impl Fn(StateAccess<'_>, &DragEndEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_end = Some(Rc::new(f));
        self
    }

    /// Registers a state-typed [`DragCancelEvent`] listener.
    pub fn on_drag_cancel<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DragCancelEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(move |s, ev, tx| f(s.downcast::<S>(), ev, tx)));
        self
    }

    /// Registers a type-erased [`DragCancelEvent`] listener.
    pub fn on_drag_cancel_erased(
        mut self,
        f: impl Fn(StateAccess<'_>, &DragCancelEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(f));
        self
    }

    /// Returns `true` when the [`DndContext`] keyed `id` in `cx`'s scope is currently actively
    /// dragging (non-mutating lookup safe before `open`).
    pub fn is_active(cx: &UiCtx, id: &str) -> bool {
        let store_key = format!("__ep_dnd__/{id}");
        cx.store()
            .get::<DndStateHandle>(cx.scope(), &store_key)
            .is_some_and(|h| h.is_actively_dragging())
    }

    /// Opens a live [`DndHandle`] inside `cx.store()` for manual composition across custom widgets.
    pub fn open(self, cx: &UiCtx) -> DndHandle {
        let store_key = format!("__ep_dnd__/{}", self.id);
        let state = cx
            .store()
            .get_or_insert_with(cx.scope(), &store_key, DndStateHandle::new);
        state.begin_frame();
        DndHandle {
            id: self.id,
            state,
            activation: self.activation,
            move_instant: self.move_instant,
            collision: self.collision,
            modifiers: Rc::new(self.modifiers),
            on_start: self.on_start,
            on_move: self.on_move,
            on_over: self.on_over,
            on_end: self.on_end,
            on_cancel: self.on_cancel,
        }
    }

    /// Builds a drag-and-drop container element, automatically attaching [`DndHandle::attach_container`].
    pub fn build(self, cx: &UiCtx, render: impl FnOnce(&DndHandle) -> El) -> El {
        let dnd = self.open(cx);
        let root = render(&dnd);
        dnd.attach_container(root)
    }
}

/// Active per-render handle to an opened [`DndContext`].
#[derive(Clone)]
pub struct DndHandle {
    id: String,
    pub(crate) state: DndStateHandle,
    pub(crate) activation: PointerActivation,
    move_instant: bool,
    collision: CollisionDetection,
    modifiers: Rc<Vec<DragModifier>>,
    on_start: Option<DragStartFn>,
    on_move: Option<DragMoveFn>,
    on_over: Option<DragOverFn>,
    on_end: Option<DragEndFn>,
    on_cancel: Option<DragCancelFn>,
}

impl DndHandle {
    /// Returns this context's identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the live [`ActiveDrag`] snapshot, if any pointer drag is in progress or pending.
    pub fn active(&self) -> Option<ActiveDrag> {
        self.state.active_snapshot()
    }

    /// Returns `true` when an active drag crossed the activation threshold.
    pub fn is_dragging(&self) -> bool {
        self.state.is_actively_dragging()
    }

    /// Returns the identifier of the actively dragged node, if activated.
    pub fn active_id(&self) -> Option<String> {
        self.state
            .active_snapshot()
            .filter(|a| a.active)
            .map(|a| a.id)
    }

    /// Returns the currently hovered `over` droppable identifier, if activated.
    pub fn over_id(&self) -> Option<String> {
        self.state
            .active_snapshot()
            .filter(|a| a.active)
            .and_then(|a| a.over_id)
    }

    /// Returns the live window pointer coordinates `[wx, wy]` while actively dragging.
    pub fn pointer(&self) -> Option<[f32; 2]> {
        self.state
            .active_snapshot()
            .filter(|a| a.active)
            .map(|a| a.pointer)
    }

    /// Returns the captured snapshot rect `[x, y, w, h]` of droppable `id` during an active drag.
    pub fn snapshot_rect_of(&self, id: &str) -> Option<[f32; 4]> {
        self.state.snapshot_rect_of(id)
    }

    /// Returns the measured bounding rect `[x, y, w, h]` of the enclosing container, if attached.
    pub fn container_rect(&self) -> Option<[f32; 4]> {
        self.state.0.borrow().container_rect
    }

    /// Returns a layout/cache invalidation hash reflecting active drag changes (constant when idle).
    pub fn state_version_hash(&self) -> u64 {
        self.state.state_version_hash()
    }

    /// Observes container bounds `[x, y, w, h]` for [`DragModifier::RestrictToContainer`] and
    /// inline overlays without triggering extra view commits (`tx.live_only()`).
    pub fn attach_container(&self, el: El) -> El {
        let st = self.state.clone();
        el.chain_on_layout_handler(LayoutHandler::any(move |rect, tx| {
            tx.live_only();
            st.record_container_rect(rect);
        }))
    }

    /// Creates a [`DraggableHandle`] for `id` inside this [`DndContext`].
    pub fn draggable(&self, id: impl Into<String>) -> DraggableHandle {
        DraggableHandle {
            dnd: self.clone(),
            id: id.into(),
            data: DndData::default(),
            disabled: false,
            cursor: Cursor::Grab,
            active_cursor: Cursor::Grabbing,
        }
    }

    /// Creates a [`DroppableHandle`] for `id` inside this [`DndContext`].
    pub fn droppable(&self, id: impl Into<String>) -> DroppableHandle {
        DroppableHandle {
            dnd: self.clone(),
            id: id.into(),
            data: DndData::default(),
            disabled: false,
        }
    }

    /// Creates a [`SortableContext`] managing sortable ordering over `items`.
    pub fn sortable(&self, items: Vec<String>) -> SortableContext {
        SortableContext::new(self, items)
    }

    pub(crate) fn build_drag_handler(
        &self,
        id: String,
        data: DndData,
        fallback: Option<SortableFallbackSpec>,
    ) -> DragHandler {
        let state = self.state.clone();
        let activation = self.activation.distance;
        let move_instant = self.move_instant;
        let collision = self.collision.clone();
        let modifiers = Rc::clone(&self.modifiers);
        let on_start = self.on_start.clone();
        let on_move = self.on_move.clone();
        let on_over = self.on_over.clone();
        let on_end = self.on_end.clone();
        let on_cancel = self.on_cancel.clone();

        DragHandler::from_erased(move |mut s, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                let [wx, wy] = d.window_point();
                let mut start_ev = None;
                {
                    let mut inner = state.0.borrow_mut();
                    let initial_rect = inner
                        .measured_rects
                        .get(&id)
                        .map(|(r, _)| *r)
                        .unwrap_or_else(|| [wx - d.x, wy - d.y, d.w.max(1.0), d.h.max(1.0)]);
                    let snapshot = build_snapshot_droppables(
                        &inner,
                        &id,
                        initial_rect,
                        fallback.as_ref(),
                    );
                    let immediate = activation <= 0.0;
                    let mut active_drag = ActiveDrag {
                        id: id.clone(),
                        active: immediate,
                        over_id: None,
                        initial_rect,
                        raw_delta: [0.0, 0.0],
                        delta: [0.0, 0.0],
                        pointer: [wx, wy],
                        data: data.clone(),
                        over_data: None,
                    };
                    if immediate {
                        let args = CollisionArgs {
                            active_id: &id,
                            active_rect: initial_rect,
                            collision_rect: initial_rect,
                            pointer: [wx, wy],
                            droppables: &snapshot,
                        };
                        let over_id = collision.detect(&args);
                        let over_data = over_id
                            .as_deref()
                            .and_then(|oid| snapshot.iter().find(|e| e.id == oid))
                            .map(|e| e.data.clone());
                        active_drag.over_id = over_id;
                        active_drag.over_data = over_data;
                        start_ev = Some(DragStartEvent {
                            active: DndItemRef {
                                id: id.clone(),
                                rect: initial_rect,
                                data: data.clone(),
                            },
                        });
                    }
                    inner.snapshot_droppables = snapshot;
                    inner.active = Some(active_drag);
                }
                if let (Some(ev), Some(cb)) = (start_ev.as_ref(), &on_start) {
                    cb(s.reborrow(), ev, tx);
                }
                if start_ev.is_some() {
                    if move_instant {
                        tx.instant();
                    } else {
                        tx.animated();
                    }
                } else {
                    tx.live_only();
                }
            }
            Phase::Move => {
                let raw_delta = [d.dx, d.dy];
                let pointer = d.window_point();
                let mut ev_start: Option<DragStartEvent> = None;
                let mut ev_over: Option<DragOverEvent> = None;
                let mut ev_move: Option<DragMoveEvent> = None;
                let visual_changed;

                {
                    let mut inner = state.0.borrow_mut();
                    let container_rect = inner.container_rect;
                    let snapshot = inner.snapshot_droppables.clone();
                    let Some(active) = inner.active.as_mut() else {
                        tx.live_only();
                        return;
                    };
                    let was_active = active.active;
                    let moved = was_active || d.dx.hypot(d.dy) >= activation;
                    if !moved {
                        tx.live_only();
                        return;
                    }
                    active.active = true;
                    let prev_delta = active.delta;
                    let prev_over = active.over_id.clone();

                    let delta = apply_modifiers(
                        raw_delta,
                        active.initial_rect,
                        container_rect,
                        &modifiers,
                    );
                    active.raw_delta = raw_delta;
                    active.delta = delta;
                    active.pointer = pointer;

                    let c_rect = active.collision_rect();
                    let new_over = collision.detect(&CollisionArgs {
                        active_id: &active.id,
                        active_rect: active.initial_rect,
                        collision_rect: c_rect,
                        pointer,
                        droppables: &snapshot,
                    });
                    let over_ref = find_droppable_ref(&snapshot, new_over.as_deref());
                    active.over_data = over_ref.as_ref().map(|o| o.data.clone());
                    active.over_id = new_over;

                    visual_changed = !was_active
                        || active.over_id != prev_over
                        || (delta[0] - prev_delta[0]).hypot(delta[1] - prev_delta[1]) > 0.01;

                    let active_ref = DndItemRef {
                        id: active.id.clone(),
                        rect: c_rect,
                        data: active.data.clone(),
                    };
                    if !was_active {
                        ev_start = Some(DragStartEvent {
                            active: active_ref.clone(),
                        });
                    }
                    if active.over_id != prev_over {
                        ev_over = Some(DragOverEvent {
                            active: active_ref.clone(),
                            over: over_ref.clone(),
                            delta,
                            pointer,
                        });
                    }
                    if visual_changed {
                        ev_move = Some(DragMoveEvent {
                            active: active_ref,
                            over: over_ref,
                            delta,
                            raw_delta,
                            pointer,
                        });
                    }
                }

                if let (Some(ev), Some(cb)) = (ev_start.as_ref(), &on_start) {
                    cb(s.reborrow(), ev, tx);
                }
                if let (Some(ev), Some(cb)) = (ev_over.as_ref(), &on_over) {
                    cb(s.reborrow(), ev, tx);
                }
                if let (Some(ev), Some(cb)) = (ev_move.as_ref(), &on_move) {
                    cb(s, ev, tx);
                }
                if visual_changed {
                    if move_instant {
                        tx.instant();
                    } else {
                        tx.animated();
                    }
                } else {
                    tx.live_only();
                }
            }
            Phase::Up => {
                let raw_delta = [d.dx, d.dy];
                let pointer = d.window_point();
                let (taken_active, snapshot, container_rect) = {
                    let mut inner = state.0.borrow_mut();
                    (
                        inner.active.take(),
                        std::mem::take(&mut inner.snapshot_droppables),
                        inner.container_rect,
                    )
                };
                let Some(active) = taken_active else {
                    tx.live_only();
                    return;
                };
                let activated =
                    active.active || (!d.cancelled() && d.dx.hypot(d.dy) >= activation);
                if !activated {
                    tx.live_only();
                    return;
                }
                if d.cancelled() {
                    let rect = active.collision_rect();
                    let ev = DragCancelEvent {
                        active: DndItemRef {
                            id: active.id,
                            rect,
                            data: active.data,
                        },
                    };
                    if let Some(cb) = &on_cancel {
                        cb(s, &ev, tx);
                    }
                    if move_instant {
                        tx.instant();
                    } else {
                        tx.animated();
                    }
                    return;
                }
                let delta = apply_modifiers(
                    raw_delta,
                    active.initial_rect,
                    container_rect,
                    &modifiers,
                );
                let c_rect = [
                    active.initial_rect[0] + delta[0],
                    active.initial_rect[1] + delta[1],
                    active.initial_rect[2],
                    active.initial_rect[3],
                ];
                let over_id = collision.detect(&CollisionArgs {
                    active_id: &active.id,
                    active_rect: active.initial_rect,
                    collision_rect: c_rect,
                    pointer,
                    droppables: &snapshot,
                });
                let over_ref = find_droppable_ref(&snapshot, over_id.as_deref());
                let ev = DragEndEvent {
                    active: DndItemRef {
                        id: active.id,
                        rect: c_rect,
                        data: active.data,
                    },
                    over: over_ref,
                    delta,
                    raw_delta,
                    pointer,
                };
                if let Some(cb) = &on_end {
                    cb(s, &ev, tx);
                }
                if move_instant {
                    tx.instant();
                } else {
                    tx.animated();
                }
            }
        })
    }
}
