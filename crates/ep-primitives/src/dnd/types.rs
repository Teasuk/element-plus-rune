//! Shared data types, lifecycle events, callbacks, and store state handle for
//! `ep_primitives::dnd` (`@dnd-kit`-inspired drag-and-drop & sortable system).

use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{StateAccess, Tx};

/// Identifier for any draggable, droppable, or sortable node inside a [`super::DndContext`].
pub type DndId = String;

/// Structured + extensible metadata attached to a draggable or droppable node.
#[derive(Clone, Default)]
pub struct DndData {
    /// Logical container / group identifier (for example Kanban column id).
    pub container_id: Option<String>,
    /// Semantic item type tag (for example `"task"`, `"column"`, `"tab"`).
    pub item_type: Option<String>,
    /// Optional ordinal index within the item's source collection.
    pub index: Option<usize>,
    /// Optional free-form tag string.
    pub tag: Option<String>,
    extra: Option<Rc<dyn Any>>,
}

impl fmt::Debug for DndData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DndData")
            .field("container_id", &self.container_id)
            .field("item_type", &self.item_type)
            .field("index", &self.index)
            .field("tag", &self.tag)
            .field("has_extra", &self.extra.is_some())
            .finish()
    }
}

impl PartialEq for DndData {
    fn eq(&self, other: &Self) -> bool {
        self.container_id == other.container_id
            && self.item_type == other.item_type
            && self.index == other.index
            && self.tag == other.tag
    }
}

impl DndData {
    /// Creates empty metadata.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates metadata tagged with `container_id`.
    pub fn container(container_id: impl Into<String>) -> Self {
        Self {
            container_id: Some(container_id.into()),
            ..Self::default()
        }
    }

    /// Sets `container_id`.
    pub fn with_container(mut self, container_id: impl Into<String>) -> Self {
        self.container_id = Some(container_id.into());
        self
    }

    /// Sets `item_type`.
    pub fn with_type(mut self, item_type: impl Into<String>) -> Self {
        self.item_type = Some(item_type.into());
        self
    }

    /// Sets ordinal `index`.
    pub const fn with_index(mut self, index: usize) -> Self {
        self.index = Some(index);
        self
    }

    /// Sets free-form `tag`.
    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// Attaches a typed payload readable via [`Self::extra`].
    pub fn with_extra<T: 'static>(mut self, value: T) -> Self {
        self.extra = Some(Rc::new(value));
        self
    }

    /// Downcasts the typed payload attached via [`Self::with_extra`], if any.
    pub fn extra<T: 'static>(&self) -> Option<&T> {
        self.extra.as_deref()?.downcast_ref::<T>()
    }
}

/// Geometry + metadata reference to either the active dragged item or hovered drop target.
#[derive(Clone, Debug, PartialEq)]
pub struct DndItemRef {
    pub id: DndId,
    pub rect: [f32; 4],
    pub data: DndData,
}

/// Live snapshot of an active (or threshold-pending) pointer drag gesture.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveDrag {
    /// Identifier of the dragged source node.
    pub id: DndId,
    /// `true` once pointer travel crossed `activation_distance`.
    pub active: bool,
    /// Currently matched droppable target identifier, if any.
    pub over_id: Option<DndId>,
    /// Dragged node's initial `[x, y, w, h]` layout rect at `Phase::Down`.
    pub initial_rect: [f32; 4],
    /// Unmodified pointer displacement `[dx, dy]` since `Phase::Down`.
    pub raw_delta: [f32; 2],
    /// Modifier-adjusted displacement `[dx, dy]`.
    pub delta: [f32; 2],
    /// Current pointer coordinates `[wx, wy]` in window points.
    pub pointer: [f32; 2],
    /// Metadata attached to the dragged node.
    pub data: DndData,
    /// Metadata attached to the current `over_id` droppable, if any.
    pub over_data: Option<DndData>,
}

impl ActiveDrag {
    /// Returns the translated collision rectangle `[x + dx, y + dy, w, h]`.
    pub fn collision_rect(&self) -> [f32; 4] {
        [
            self.initial_rect[0] + self.delta[0],
            self.initial_rect[1] + self.delta[1],
            self.initial_rect[2],
            self.initial_rect[3],
        ]
    }
}

/// Captured droppable rectangle and metadata evaluated by collision detection.
#[derive(Clone, Debug, PartialEq)]
pub struct DroppableEntry {
    pub id: DndId,
    pub rect: [f32; 4],
    pub data: DndData,
    pub disabled: bool,
}

/// Pointer sensor activation configuration (`distance` in logical points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerActivation {
    pub distance: f32,
}

impl Default for PointerActivation {
    fn default() -> Self {
        Self { distance: 1.0 }
    }
}

/// Event emitted once pointer movement crosses [`PointerActivation::distance`].
#[derive(Clone, Debug, PartialEq)]
pub struct DragStartEvent {
    pub active: DndItemRef,
}

/// Event emitted while pointer travel updates during an active drag.
#[derive(Clone, Debug, PartialEq)]
pub struct DragMoveEvent {
    pub active: DndItemRef,
    pub over: Option<DndItemRef>,
    pub delta: [f32; 2],
    pub raw_delta: [f32; 2],
    pub pointer: [f32; 2],
}

/// Event emitted whenever the matched `over` droppable target changes during an active drag.
#[derive(Clone, Debug, PartialEq)]
pub struct DragOverEvent {
    pub active: DndItemRef,
    pub over: Option<DndItemRef>,
    pub delta: [f32; 2],
    pub pointer: [f32; 2],
}

/// Event emitted when an active drag commits normally on pointer release.
#[derive(Clone, Debug, PartialEq)]
pub struct DragEndEvent {
    pub active: DndItemRef,
    pub over: Option<DndItemRef>,
    pub delta: [f32; 2],
    pub raw_delta: [f32; 2],
    pub pointer: [f32; 2],
}

impl DragEndEvent {
    /// Resolves `(from_index, to_index)` within `ids` when `over` is present and distinct.
    pub fn sortable_indices<S: AsRef<str>>(&self, ids: &[S]) -> Option<(usize, usize)> {
        let over = self.over.as_ref()?;
        if self.active.id == over.id {
            return None;
        }
        let from = ids.iter().position(|k| k.as_ref() == self.active.id)?;
        let to = ids.iter().position(|k| k.as_ref() == over.id)?;
        (from != to).then_some((from, to))
    }

    /// Returns a cloned reordered `Vec<String>` when `active` moved onto a distinct `over` in `ids`.
    pub fn reordered_ids(&self, ids: &[String]) -> Option<Vec<String>> {
        let (from, to) = self.sortable_indices(ids)?;
        let mut next = ids.to_vec();
        super::array_move(&mut next, from, to);
        Some(next)
    }
}

/// Event emitted when an active drag is cancelled (`Escape`, focus loss, or pointer cancel).
#[derive(Clone, Debug, PartialEq)]
pub struct DragCancelEvent {
    pub active: DndItemRef,
}

/// Type-erased callback invoked on [`DragStartEvent`].
pub type DragStartFn = Rc<dyn Fn(StateAccess<'_>, &DragStartEvent, &mut Tx)>;
/// Type-erased callback invoked on [`DragMoveEvent`].
pub type DragMoveFn = Rc<dyn Fn(StateAccess<'_>, &DragMoveEvent, &mut Tx)>;
/// Type-erased callback invoked on [`DragOverEvent`].
pub type DragOverFn = Rc<dyn Fn(StateAccess<'_>, &DragOverEvent, &mut Tx)>;
/// Type-erased callback invoked on [`DragEndEvent`].
pub type DragEndFn = Rc<dyn Fn(StateAccess<'_>, &DragEndEvent, &mut Tx)>;
/// Type-erased callback invoked on [`DragCancelEvent`].
pub type DragCancelFn = Rc<dyn Fn(StateAccess<'_>, &DragCancelEvent, &mut Tx)>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LiveDroppableMeta {
    pub(crate) id: DndId,
    pub(crate) data: DndData,
    pub(crate) disabled: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct SortableFallbackSpec {
    pub(crate) items: Vec<String>,
    pub(crate) vertical: bool,
    pub(crate) fallback_step: f32,
    pub(crate) container_id: Option<String>,
}

#[derive(Default)]
pub(crate) struct DndStoreState {
    pub(crate) render_epoch: u64,
    pub(crate) active: Option<ActiveDrag>,
    pub(crate) snapshot_droppables: Vec<DroppableEntry>,
    pub(crate) live_droppables: Vec<LiveDroppableMeta>,
    pub(crate) measured_rects: HashMap<String, ([f32; 4], u64)>,
    pub(crate) container_rect: Option<[f32; 4]>,
}

/// Shared handle persisted in [`WidgetStore`](crate::store::WidgetStore) per `DndContext`.
#[derive(Clone)]
pub(crate) struct DndStateHandle(pub(crate) Rc<RefCell<DndStoreState>>);

impl DndStateHandle {
    pub(crate) fn new() -> Self {
        Self(Rc::new(RefCell::new(DndStoreState::default())))
    }

    pub(crate) fn begin_frame(&self) {
        let mut inner = self.0.borrow_mut();
        inner.render_epoch = inner.render_epoch.wrapping_add(1);
        let dragging = inner.active.as_ref().is_some_and(|a| a.active);
        if !dragging {
            inner.live_droppables.clear();
            let epoch = inner.render_epoch;
            inner
                .measured_rects
                .retain(|_, (_, seen)| epoch <= seen.saturating_add(2));
        }
    }

    pub(crate) fn register_droppable(&self, id: &str, data: DndData, disabled: bool) {
        let mut inner = self.0.borrow_mut();
        let epoch = inner.render_epoch;
        if let Some((_, seen)) = inner.measured_rects.get_mut(id) {
            *seen = epoch;
        }
        if !inner.active.as_ref().is_some_and(|a| a.active) {
            if let Some(existing) = inner.live_droppables.iter_mut().find(|d| d.id == id) {
                existing.data = data;
                existing.disabled = disabled;
            } else {
                inner.live_droppables.push(LiveDroppableMeta {
                    id: id.to_owned(),
                    data,
                    disabled,
                });
            }
        }
    }

    pub(crate) fn touch_rect_epoch(&self, id: &str) {
        let mut inner = self.0.borrow_mut();
        let epoch = inner.render_epoch;
        if let Some((_, seen)) = inner.measured_rects.get_mut(id) {
            *seen = epoch;
        }
    }

    pub(crate) fn record_rect(&self, id: &str, rect: [f32; 4]) {
        let mut inner = self.0.borrow_mut();
        if inner.active.as_ref().is_some_and(|a| a.active) {
            return;
        }
        let epoch = inner.render_epoch;
        inner.measured_rects.insert(id.to_owned(), (rect, epoch));
    }

    pub(crate) fn record_container_rect(&self, rect: [f32; 4]) {
        let mut inner = self.0.borrow_mut();
        if !inner.active.as_ref().is_some_and(|a| a.active) {
            inner.container_rect = Some(rect);
        }
    }

    pub(crate) fn is_actively_dragging(&self) -> bool {
        self.0
            .borrow()
            .active
            .as_ref()
            .is_some_and(|a| a.active)
    }

    pub(crate) fn active_snapshot(&self) -> Option<ActiveDrag> {
        self.0.borrow().active.clone()
    }

    pub(crate) fn snapshot_rect_of(&self, id: &str) -> Option<[f32; 4]> {
        self.0
            .borrow()
            .snapshot_droppables
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.rect)
    }

    /// Hash capturing only live drag state (constant when idle so memo/virtual caches hold).
    pub(crate) fn state_version_hash(&self) -> u64 {
        let inner = self.0.borrow();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        match &inner.active {
            Some(a) if a.active => {
                1u8.hash(&mut hasher);
                a.id.hash(&mut hasher);
                a.over_id.hash(&mut hasher);
                a.delta[0].to_bits().hash(&mut hasher);
                a.delta[1].to_bits().hash(&mut hasher);
            }
            _ => 0u8.hash(&mut hasher),
        }
        hasher.finish()
    }
}
