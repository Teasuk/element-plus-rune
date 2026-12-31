//! Element Plus `2.14.10` `Scrollbar` (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/scrollbar/` and
//! `.ref/element-plus/packages/theme-chalk/src/scrollbar.scss` while reusing the canonical
//! zero-rebuild `Live`-driven [`ep_primitives::primitives::overlay_scrollbar`] primitive.

use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::{
    Color, Curve, Direction, Easing, El, Live, ScrollPos, ScrollSpec, StateAccess, Tx, col,
    el, row,
};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{
    OverlayScrollBarHandles, OverlayScrollBarInsets, OverlayScrollBarStyle, PartModifiers,
    ScrollBarConfig, ScrollBarVisibility, build_overlay_scrollbar_track,
    get_or_init_overlay_scrollbar_handles,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;

/// Default minimum scrollbar thumb length in logical points (`ScrollbarProps['minSize']`).
pub const DEFAULT_MIN_SIZE: f32 = 20.0;

/// Default gradient mask thickness in logical points (`$scrollbar-*-mask-{height,width}`).
pub const DEFAULT_MASK_SIZE: f32 = 40.0;

/// Scroll direction matching Element Plus `ScrollbarDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScrollbarDirection {
    Top,
    Bottom,
    Left,
    Right,
}

impl ScrollbarDirection {
    const fn index(self) -> usize {
        match self {
            Self::Top => 0,
            Self::Bottom => 1,
            Self::Left => 2,
            Self::Right => 3,
        }
    }

    const fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

/// Edge fade mask configuration matching Element Plus `ScrollbarProps['mask']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollbarMask {
    #[default]
    None,
    All,
    Edge(ScrollbarDirection),
}

impl ScrollbarMask {
    /// Returns `true` when the mask should be mounted for `dir`.
    #[inline]
    pub const fn shows(self, dir: ScrollbarDirection) -> bool {
        match self {
            Self::None => false,
            Self::All => true,
            Self::Edge(edge) => match (edge, dir) {
                (ScrollbarDirection::Top, ScrollbarDirection::Top)
                | (ScrollbarDirection::Bottom, ScrollbarDirection::Bottom)
                | (ScrollbarDirection::Left, ScrollbarDirection::Left)
                | (ScrollbarDirection::Right, ScrollbarDirection::Right) => true,
                _ => false,
            },
        }
    }

    /// Returns `true` when any edge mask is enabled.
    #[inline]
    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::None)
    }
}

impl From<bool> for ScrollbarMask {
    #[inline]
    fn from(enabled: bool) -> Self {
        if enabled { Self::All } else { Self::None }
    }
}

impl From<ScrollbarDirection> for ScrollbarMask {
    #[inline]
    fn from(dir: ScrollbarDirection) -> Self {
        Self::Edge(dir)
    }
}

/// Semantic sub-parts of [`Scrollbar`] customizable via [`PartModifiers<ScrollbarPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScrollbarPart {
    Root,
    Wrap,
    View,
    Mask,
}

/// Payload delivered to [`Scrollbar::on_scroll`] / [`Scrollbar::on_scroll_any`] handlers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarScrollEvent {
    pub scroll_top: f32,
    pub scroll_left: f32,
    pub pos: ScrollPos,
}

/// Type-erased scroll event handler.
pub type ScrollbarScrollFn = Rc<dyn Fn(StateAccess<'_>, ScrollbarScrollEvent, &mut Tx)>;

/// Type-erased end-reached event handler.
pub type ScrollbarEndReachedFn = Rc<dyn Fn(StateAccess<'_>, ScrollbarDirection, &mut Tx)>;

/// Lightweight handle addressing a [`Scrollbar`] viewport for imperative scrolling and inspection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScrollbarHandle {
    bar_key: String,
    viewport_key: String,
}

impl ScrollbarHandle {
    /// Creates a handle targeting the [`Scrollbar`] keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        let bar_key = key.into();
        let viewport_key = Scrollbar::default_viewport_key(&bar_key);
        Self {
            bar_key,
            viewport_key,
        }
    }

    /// Creates a handle with an explicit inner scroll viewport key.
    pub fn with_viewport_key(bar_key: impl Into<String>, viewport_key: impl Into<String>) -> Self {
        Self {
            bar_key: bar_key.into(),
            viewport_key: viewport_key.into(),
        }
    }

    /// Returns the scrollbar root/bar key.
    #[inline]
    pub fn key(&self) -> &str {
        &self.bar_key
    }

    /// Returns the inner Rune scroll viewport key (alias of [`Self::scroll_offset_key`]).
    #[inline]
    pub fn viewport_key(&self) -> &str {
        &self.viewport_key
    }

    /// Returns the key used with `Tx::scroll_to*` and `Runtime::scroll_offset_f64`.
    #[inline]
    pub fn scroll_offset_key(&self) -> &str {
        &self.viewport_key
    }

    /// Instantly scrolls to `(x, y)` points.
    #[inline]
    pub fn scroll_to(&self, tx: &mut Tx, x: f32, y: f32) {
        tx.scroll_to_instant(&self.viewport_key, x, y);
    }

    /// Smoothly glides to `(x, y)` points.
    #[inline]
    pub fn scroll_to_glide(&self, tx: &mut Tx, x: f32, y: f32) {
        tx.scroll_to(&self.viewport_key, x, y);
    }

    /// Instantly scrolls the horizontal axis to `x` points (`setScrollLeft`).
    #[inline]
    pub fn set_scroll_left(&self, tx: &mut Tx, x: f32) {
        tx.scroll_to_x(&self.viewport_key, x);
    }

    /// Instantly scrolls the vertical axis to `y` points (`setScrollTop`).
    #[inline]
    pub fn set_scroll_top(&self, tx: &mut Tx, y: f32) {
        tx.scroll_to_y(&self.viewport_key, y);
    }

    /// Returns the underlying [`OverlayScrollBarHandles`] stored in `store` under `scope`.
    pub fn overlay_handles(
        &self,
        store: &WidgetStore,
        scope: &str,
    ) -> Rc<OverlayScrollBarHandles> {
        let sb_key = format!("{}/sb", self.bar_key);
        get_or_init_overlay_scrollbar_handles(store, scope, &sb_key)
    }

    /// Returns the last observed [`ScrollPos`] on `axis` (`0` = horizontal, `1` = vertical).
    pub fn scroll_pos(&self, store: &WidgetStore, scope: &str, axis: usize) -> ScrollPos {
        self.overlay_handles(store, scope).scroll_pos(axis)
    }
}

/// Persistent per-instance runtime bookkeeping stored in [`WidgetStore`] (zero `thread_local!`).
#[derive(Clone)]
struct ScrollbarRuntimeState {
    inner: Rc<ScrollbarRuntimeInner>,
}

struct ScrollbarRuntimeInner {
    initialized: Cell<bool>,
    prev_top: Cell<f32>,
    prev_left: Cell<f32>,
    last_emitted_top: Cell<f32>,
    last_emitted_left: Cell<f32>,
    emitted_once: Cell<bool>,
    last_direction: Cell<Option<ScrollbarDirection>>,
    distance_triggered: Cell<[bool; 4]>,
    last_target_x: Cell<Option<f32>>,
    last_target_y: Cell<Option<f32>>,
    pending_x: Cell<Option<f32>>,
    pending_y: Cell<Option<f32>>,
    target_gen: Cell<u64>,
}

impl Default for ScrollbarRuntimeState {
    fn default() -> Self {
        Self {
            inner: Rc::new(ScrollbarRuntimeInner {
                initialized: Cell::new(false),
                prev_top: Cell::new(0.0),
                prev_left: Cell::new(0.0),
                last_emitted_top: Cell::new(0.0),
                last_emitted_left: Cell::new(0.0),
                emitted_once: Cell::new(false),
                last_direction: Cell::new(None),
                distance_triggered: Cell::new([false; 4]),
                last_target_x: Cell::new(None),
                last_target_y: Cell::new(None),
                pending_x: Cell::new(None),
                pending_y: Cell::new(None),
                target_gen: Cell::new(0),
            }),
        }
    }
}

impl ScrollbarRuntimeInner {
    fn sync_targets(&self, target_x: Option<f32>, target_y: Option<f32>) {
        let next_x = target_x.filter(|v| v.is_finite()).map(|v| v.max(0.0));
        let next_y = target_y.filter(|v| v.is_finite()).map(|v| v.max(0.0));
        let mut changed = false;
        if self.last_target_x.get() != next_x {
            self.last_target_x.set(next_x);
            self.pending_x.set(next_x);
            changed = true;
        }
        if self.last_target_y.get() != next_y {
            self.last_target_y.set(next_y);
            self.pending_y.set(next_y);
            changed = true;
        }
        if changed {
            self.target_gen.set(self.target_gen.get().wrapping_add(1));
        }
    }

    fn take_pending_targets(&self) -> (Option<f32>, Option<f32>) {
        (self.pending_x.take(), self.pending_y.take())
    }

    fn check_scroll_moved(&self, scroll_top: f32, scroll_left: f32) -> bool {
        if !self.emitted_once.replace(true) {
            self.last_emitted_top.set(scroll_top);
            self.last_emitted_left.set(scroll_left);
            return false;
        }
        let prev_top = self.last_emitted_top.get();
        let prev_left = self.last_emitted_left.get();
        if (scroll_top - prev_top).abs() > 0.1 || (scroll_left - prev_left).abs() > 0.1 {
            self.last_emitted_top.set(scroll_top);
            self.last_emitted_left.set(scroll_left);
            true
        } else {
            false
        }
    }

    /// Mirrors Element Plus `scrollbar.vue` `handleScroll` / `updateTriggerStatus`.
    fn update_end_reached(
        &self,
        pos: ScrollPos,
        distance: f32,
        allow_v: bool,
        allow_h: bool,
    ) -> Option<ScrollbarDirection> {
        let scroll_top = pos.offset[1];
        let scroll_left = pos.offset[0];
        if !self.initialized.replace(true) {
            self.prev_top.set(scroll_top);
            self.prev_left.set(scroll_left);
            return None;
        }

        let prev_top = self.prev_top.replace(scroll_top);
        let prev_left = self.prev_left.replace(scroll_left);
        let d = distance.max(0.0);
        let eps = 0.5;

        let moved_v = (scroll_top - prev_top).abs() > eps;
        let moved_h = (scroll_left - prev_left).abs() > eps;
        if !moved_v && !moved_h {
            return None;
        }

        let mut dir = self.last_direction.get();
        if allow_v && moved_v {
            dir = Some(if scroll_top > prev_top {
                ScrollbarDirection::Bottom
            } else {
                ScrollbarDirection::Top
            });
        }
        if allow_h && moved_h {
            dir = Some(if scroll_left > prev_left {
                ScrollbarDirection::Right
            } else {
                ScrollbarDirection::Left
            });
        }
        self.last_direction.set(dir);
        let active_dir = dir?;

        let arrived = [
            allow_v && pos.max[1] > 0.0 && scroll_top <= d + eps && prev_top > eps,
            allow_v && pos.max[1] > 0.0 && (pos.max[1] - scroll_top) <= d + eps,
            allow_h && pos.max[0] > 0.0 && scroll_left <= d + eps && prev_left > eps,
            allow_h
                && pos.max[0] > 0.0
                && (pos.max[0] - scroll_left) <= d + eps
                && moved_h,
        ];

        let idx = active_dir.index();
        if d > 0.0 {
            let mut flags = self.distance_triggered.get();
            if flags[idx] {
                return None;
            }
            let opp = active_dir.opposite().index();
            if arrived[idx] && !flags[idx] {
                flags[idx] = true;
            }
            if !arrived[opp] && flags[opp] {
                flags[opp] = false;
            }
            self.distance_triggered.set(flags);
        }

        arrived[idx].then_some(active_dir)
    }
}

/// Persistent `Live<f32>` opacity handles for scroll edge fade masks (`0` view rebuilds).
#[derive(Clone)]
struct ScrollbarMaskState {
    inner: Rc<ScrollbarMaskHandles>,
}

struct ScrollbarMaskHandles {
    top_op: Live<f32>,
    bottom_op: Live<f32>,
    left_op: Live<f32>,
    right_op: Live<f32>,
    last: Cell<[f32; 4]>,
}

impl Default for ScrollbarMaskState {
    fn default() -> Self {
        Self {
            inner: Rc::new(ScrollbarMaskHandles {
                top_op: Live::new(0.0),
                bottom_op: Live::new(0.0),
                left_op: Live::new(0.0),
                right_op: Live::new(0.0),
                last: Cell::new([0.0; 4]),
            }),
        }
    }
}

impl ScrollbarMaskHandles {
    fn sync(&self, pos: ScrollPos, allow_v: bool, allow_h: bool) {
        let max_top = pos.max[1];
        let max_left = pos.max[0];
        let has_v = allow_v && pos.viewport[1] > 0.0 && max_top > 1.0;
        let has_h = allow_h && pos.viewport[0] > 0.0 && max_left > 1.0;
        let phys_left = if pos.direction == Direction::Rtl {
            (max_left - pos.offset[0]).max(0.0)
        } else {
            pos.offset[0]
        };

        let next = [
            if has_v && pos.offset[1] > 1.0 { 1.0 } else { 0.0 },
            if has_v && (max_top - pos.offset[1]) > 1.0 {
                1.0
            } else {
                0.0
            },
            if has_h && phys_left > 1.0 { 1.0 } else { 0.0 },
            if has_h && (max_left - phys_left) > 1.0 {
                1.0
            } else {
                0.0
            },
        ];

        let prev = self.last.get();
        if prev != next {
            self.last.set(next);
            if prev[0] != next[0] {
                self.top_op.set(next[0]);
            }
            if prev[1] != next[1] {
                self.bottom_op.set(next[1]);
            }
            if prev[2] != next[2] {
                self.left_op.set(next[2]);
            }
            if prev[3] != next[3] {
                self.right_op.set(next[3]);
            }
        }
    }
}

/// Element Plus `Scrollbar` builder (`<el-scrollbar>`).
pub struct Scrollbar {
    key: String,
    viewport_key: String,
    height: Option<f32>,
    max_height: Option<f32>,
    always: bool,
    native: bool,
    min_size: f32,
    noresize: bool,
    horizontal: bool,
    vertical: bool,
    distance: f32,
    mask: ScrollbarMask,
    mask_size: f32,
    mask_color: Option<Color>,
    scroll_to_x: Option<f32>,
    scroll_to_y: Option<f32>,
    insets: OverlayScrollBarInsets,
    style_override: Option<OverlayScrollBarStyle>,
    role: Option<&'static str>,
    aria_label: Option<String>,
    on_scroll: Option<ScrollbarScrollFn>,
    on_end_reached: Option<ScrollbarEndReachedFn>,
    children: Vec<El>,
    parts: PartModifiers<ScrollbarPart>,
}

impl Scrollbar {
    /// Creates a vertical scrollbar keyed `key` (default `vertical = true`, `horizontal = false`,
    /// `min_size = 20.0`, `always = false`, `native = false`).
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        let viewport_key = Self::default_viewport_key(&key);
        Self {
            key,
            viewport_key,
            height: None,
            max_height: None,
            always: false,
            native: false,
            min_size: DEFAULT_MIN_SIZE,
            noresize: false,
            horizontal: false,
            vertical: true,
            distance: 0.0,
            mask: ScrollbarMask::None,
            mask_size: DEFAULT_MASK_SIZE,
            mask_color: None,
            scroll_to_x: None,
            scroll_to_y: None,
            insets: OverlayScrollBarInsets::ZERO,
            style_override: None,
            role: None,
            aria_label: None,
            on_scroll: None,
            on_end_reached: None,
            children: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Returns the default inner scroll viewport key for a scrollbar keyed `key`.
    #[inline]
    pub fn default_viewport_key(key: &str) -> String {
        format!("{key}/wrap")
    }

    /// Returns a [`ScrollbarHandle`] bound to this scrollbar instance.
    #[inline]
    pub fn handle(&self) -> ScrollbarHandle {
        ScrollbarHandle::with_viewport_key(self.key.clone(), self.viewport_key.clone())
    }

    /// Returns the inner Rune scroll viewport key (`"{key}/wrap"` unless overridden).
    #[inline]
    pub fn scroll_offset_key(&self) -> &str {
        &self.viewport_key
    }

    /// Overrides the inner Rune scroll viewport key.
    pub fn with_scroll_offset_key(mut self, viewport_key: impl Into<String>) -> Self {
        self.viewport_key = viewport_key.into();
        self
    }

    /// Sets a fixed height on the scrollbar container in logical points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Sets a maximum height on the scrollbar container in logical points.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height.max(0.0));
        self
    }

    /// Keeps overlay scrollbars visible whenever the corresponding axis overflows.
    pub fn always(mut self, always: bool) -> Self {
        self.always = always;
        self
    }

    /// Suppresses custom overlay scrollbars (`ScrollBarVisibility::Never`).
    pub fn native(mut self, native: bool) -> Self {
        self.native = native;
        self
    }

    /// Sets the configured minimum thumb length in logical points (`default = 20.0`).
    ///
    /// Note: the shared [`ep_primitives::primitives::overlay_scrollbar`] primitive enforces the
    /// canonical `20.0` pt minimum thumb length with 4-pt DPI quantization.
    pub fn min_size(mut self, min_size: f32) -> Self {
        self.min_size = if min_size.is_finite() {
            min_size.max(1.0)
        } else {
            DEFAULT_MIN_SIZE
        };
        self
    }

    /// Returns the configured minimum thumb length.
    #[inline]
    pub fn configured_min_size(&self) -> f32 {
        self.min_size
    }

    /// Marks the container as fixed-size (`noresize` API parity with Element Plus).
    pub fn noresize(mut self, noresize: bool) -> Self {
        self.noresize = noresize;
        self
    }

    /// Returns whether `noresize` is set.
    #[inline]
    pub fn is_noresize(&self) -> bool {
        self.noresize
    }

    /// Enables or disables horizontal scrolling (`false` by default so vertical prose wraps).
    pub fn horizontal(mut self, enabled: bool) -> Self {
        self.horizontal = enabled;
        self
    }

    /// Enables or disables vertical scrolling (`true` by default).
    pub fn vertical(mut self, enabled: bool) -> Self {
        self.vertical = enabled;
        self
    }

    /// Sets the trigger distance in logical points for [`Self::on_end_reached`].
    pub fn distance(mut self, distance: f32) -> Self {
        self.distance = if distance.is_finite() {
            distance.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Configures edge fade gradient masks (`bool` or [`ScrollbarDirection`] or [`ScrollbarMask`]).
    pub fn mask(mut self, mask: impl Into<ScrollbarMask>) -> Self {
        self.mask = mask.into();
        self
    }

    /// Overrides the edge fade mask width/height in logical points (`default = 40.0`).
    pub fn mask_size(mut self, size: f32) -> Self {
        self.mask_size = if size.is_finite() {
            size.max(0.0)
        } else {
            DEFAULT_MASK_SIZE
        };
        self
    }

    /// Overrides the edge fade mask opaque edge color (`default = theme.bg_color`).
    pub fn mask_color(mut self, color: Color) -> Self {
        self.mask_color = Some(color);
        self
    }

    /// Declaratively scrolls the horizontal axis when this value changes (one-shot per value).
    pub fn scroll_to_x(mut self, x: f32) -> Self {
        self.scroll_to_x = Some(x);
        self
    }

    /// Declaratively scrolls the vertical axis when this value changes (one-shot per value).
    pub fn scroll_to_y(mut self, y: f32) -> Self {
        self.scroll_to_y = Some(y);
        self
    }

    /// Applies four-side track insets forwarded directly to [`OverlayScrollBarHandles`].
    pub fn insets(mut self, insets: OverlayScrollBarInsets) -> Self {
        self.insets = insets;
        self
    }

    /// Overrides the token-driven [`OverlayScrollBarStyle`].
    pub fn scrollbar_style(mut self, style: OverlayScrollBarStyle) -> Self {
        self.style_override = Some(style);
        self
    }

    /// Sets the accessibility role on the inner view element.
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = Some(role);
        self
    }

    /// Sets the accessibility label on the inner view element.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Registers a typed scroll callback receiving [`ScrollbarScrollEvent`] and `&mut Tx`.
    pub fn on_scroll<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ScrollbarScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |s, ev, tx| {
            f(s.downcast::<S>(), ev, tx);
        }));
        self
    }

    /// Registers a state-erased scroll callback receiving [`ScrollbarScrollEvent`] and `&mut Tx`.
    pub fn on_scroll_any(
        mut self,
        f: impl Fn(ScrollbarScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |_, ev, tx| {
            f(ev, tx);
        }));
        self
    }

    /// Registers a typed end-reached callback receiving [`ScrollbarDirection`] and `&mut Tx`.
    pub fn on_end_reached<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ScrollbarDirection, &mut Tx) + 'static,
    ) -> Self {
        self.on_end_reached = Some(Rc::new(move |s, dir, tx| {
            f(s.downcast::<S>(), dir, tx);
        }));
        self
    }

    /// Registers a state-erased end-reached callback receiving [`ScrollbarDirection`] and `&mut Tx`.
    pub fn on_end_reached_any(
        mut self,
        f: impl Fn(ScrollbarDirection, &mut Tx) + 'static,
    ) -> Self {
        self.on_end_reached = Some(Rc::new(move |_, dir, tx| {
            f(dir, tx);
        }));
        self
    }

    /// Appends a child element inside the scroll view.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements inside the scroll view.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Registers a semantic part modifier targeting `part`.
    pub fn map_part(
        mut self,
        part: ScrollbarPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Returns the default Element Plus `theme-chalk` overlay scrollbar palette.
    fn default_style(theme: &ElTheme) -> OverlayScrollBarStyle {
        OverlayScrollBarStyle {
            thumb_fill: theme.text_color_secondary.alpha(0.3),
            thumb_hover: theme.text_color_secondary.alpha(0.5),
            thumb_active: theme.text_color_secondary.alpha(0.7),
            track_hover: theme.fill_color_lighter,
        }
    }

    /// Builds the interactive Element Plus `Scrollbar` element tree.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let visibility = if self.native {
            ScrollBarVisibility::Never
        } else if self.always {
            ScrollBarVisibility::Always
        } else {
            ScrollBarVisibility::Optional
        };
        let style = self
            .style_override
            .unwrap_or_else(|| Self::default_style(theme));
        let allow_v = self.vertical;
        let allow_h = self.horizontal;

        let sb_store_key = format!("{}/sb", self.key);
        let handles = get_or_init_overlay_scrollbar_handles(cx.store(), cx.scope(), &sb_store_key);
        handles.configure(ScrollBarConfig {
            visibility,
            allow_v,
            allow_h,
            split_axes: false,
            gutter_h: false,
            insets: self.insets,
            style,
        });

        let state_store_key = format!("{}/state", self.key);
        let rt_state = cx
            .store()
            .get_or_insert_with::<ScrollbarRuntimeState>(
                cx.scope(),
                &state_store_key,
                ScrollbarRuntimeState::default,
            )
            .inner;
        rt_state.sync_targets(self.scroll_to_x, self.scroll_to_y);

        let mask_handles = if self.mask.is_enabled() {
            let mask_store_key = format!("{}/mask", self.key);
            Some(
                cx.store()
                    .get_or_insert_with::<ScrollbarMaskState>(
                        cx.scope(),
                        &mask_store_key,
                        ScrollbarMaskState::default,
                    )
                    .inner,
            )
        } else {
            None
        };

        let mut view = match (allow_v, allow_h) {
            (false, true) => row(),
            (true, true) => col(),
            _ => col().w_full(),
        }
        .key(format!("{}/view", self.key));
        if let Some(role) = self.role {
            view = view.role(role);
        }
        if let Some(label) = self.aria_label {
            view = view.label(label);
        }
        for child in self.children {
            view = view.child(child);
        }
        let view = self.parts.apply_part(ScrollbarPart::View, view, theme);

        let mut wrap = col()
            .key(self.viewport_key.clone())
            .w_full()
            .min_w(0.0);

        if self.height.is_some() {
            wrap = wrap.grow(1.0).min_h(0.0);
        } else if let Some(mh) = self.max_height {
            wrap = wrap.max_h(mh).min_h(0.0);
        } else if allow_v {
            wrap = wrap.grow(1.0).min_h(0.0);
        }

        wrap = match (allow_v, allow_h) {
            (true, true) => wrap.scroll(ScrollSpec { stick_bottom: false }).scroll_xy(),
            (true, false) => wrap.scroll(ScrollSpec { stick_bottom: false }),
            (false, true) => wrap.scroll_x(),
            (false, false) => wrap.clip_x().clip_y(),
        };

        let h_sync = Rc::clone(&handles);
        let mask_sync = mask_handles.clone();
        wrap = wrap.chain_scroll_offset(move |pos: ScrollPos| {
            h_sync.sync(pos);
            if let Some(m) = &mask_sync {
                m.sync(pos, allow_v, allow_h);
            }
        });

        let has_targets = self.scroll_to_x.is_some() || self.scroll_to_y.is_some();
        let has_callbacks = self.on_scroll.is_some() || self.on_end_reached.is_some();
        if has_targets || has_callbacks {
            let vp_key = self.viewport_key.clone();
            let on_scroll = self.on_scroll;
            let on_end_reached = self.on_end_reached;
            let distance = self.distance;
            let st = Rc::clone(&rt_state);
            wrap = wrap.chain_scroll_offset_handler(move |mut s: StateAccess<'_>, pos, tx| {
                let mut needs_commit = false;
                let (px, py) = st.take_pending_targets();
                if let Some(x) = px {
                    tx.scroll_to_x(&vp_key, x);
                }
                if let Some(y) = py {
                    tx.scroll_to_y(&vp_key, y);
                }
                if let Some(cb) = &on_scroll {
                    if st.check_scroll_moved(pos.offset[1], pos.offset[0]) {
                        needs_commit = true;
                        let ev = ScrollbarScrollEvent {
                            scroll_top: pos.offset[1],
                            scroll_left: pos.offset[0],
                            pos,
                        };
                        cb(s.reborrow(), ev, tx);
                    }
                }
                if let Some(cb) = &on_end_reached {
                    if let Some(dir) = st.update_end_reached(pos, distance, allow_v, allow_h) {
                        needs_commit = true;
                        cb(s, dir, tx);
                    }
                }
                if !needs_commit {
                    tx.live_only();
                }
            });
        }

        let wrap = self
            .parts
            .apply_part(ScrollbarPart::Wrap, wrap.child(view), theme);

        let mut root = col()
            .key(self.key.clone())
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .clip_x()
            .clip_y();
        if let Some(h) = self.height {
            root = root.h(h);
        } else if let Some(mh) = self.max_height {
            root = root.max_h(mh);
        }
        if visibility == ScrollBarVisibility::Optional && !self.native {
            let h_hov = Rc::clone(&handles);
            root = root.on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
                tx.live_only();
                h_hov.set_area_hovered(hovered);
            });
        }
        root = root.child(wrap);

        // Fire one-shot declarative scroll targets whenever `scroll_to_x`/`scroll_to_y` changes,
        // even when the viewport is not currently receiving user scroll events.
        if has_targets {
            let target_gen = rt_state.target_gen.get();
            let st_t = Rc::clone(&rt_state);
            let vp_t = self.viewport_key.clone();
            root = root.child(
                el().key(format!("{}/target-{target_gen}", self.key))
                    .pin(Some(0.0), Some(0.0), None, None)
                    .size(1.0, 1.0)
                    .opacity(0.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_any(move |_, tx| {
                        let (px, py) = st_t.take_pending_targets();
                        if let Some(x) = px {
                            tx.scroll_to_x(&vp_t, x);
                        }
                        if let Some(y) = py {
                            tx.scroll_to_y(&vp_t, y);
                        }
                    }),
            );
        }

        if let Some(mh) = mask_handles {
            let mask_color = self.mask_color.unwrap_or(theme.bg_color);
            let transparent = mask_color.alpha(0.0);
            let fade_curve = if theme.motion {
                Curve::tween(0.2, Easing::EASE_OUT)
            } else {
                Curve::tween(0.0, Easing::EASE_OUT)
            };
            let mut layer = el()
                .key(format!("{}/mask", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .inert()
                .a11y_hidden();

            if self.mask.shows(ScrollbarDirection::Top) {
                layer = layer.child(
                    el().key(format!("{}/mask-top", self.key))
                        .pin(Some(0.0), Some(0.0), Some(0.0), None)
                        .h(self.mask_size)
                        .linear_gradient(0.0, [(0.0, transparent), (1.0, mask_color)])
                        .live_opacity(mh.top_op.smooth_with(fade_curve))
                        .inert()
                        .a11y_hidden(),
                );
            }
            if self.mask.shows(ScrollbarDirection::Bottom) {
                layer = layer.child(
                    el().key(format!("{}/mask-bottom", self.key))
                        .pin(Some(0.0), None, Some(0.0), Some(0.0))
                        .h(self.mask_size)
                        .linear_gradient(PI, [(0.0, transparent), (1.0, mask_color)])
                        .live_opacity(mh.bottom_op.smooth_with(fade_curve))
                        .inert()
                        .a11y_hidden(),
                );
            }
            if self.mask.shows(ScrollbarDirection::Left) {
                layer = layer.child(
                    el().key(format!("{}/mask-left", self.key))
                        .pin(Some(0.0), Some(0.0), None, Some(0.0))
                        .w(self.mask_size)
                        .linear_gradient(3.0 * FRAC_PI_2, [(0.0, transparent), (1.0, mask_color)])
                        .live_opacity(mh.left_op.smooth_with(fade_curve))
                        .inert()
                        .a11y_hidden(),
                );
            }
            if self.mask.shows(ScrollbarDirection::Right) {
                layer = layer.child(
                    el().key(format!("{}/mask-right", self.key))
                        .pin(None, Some(0.0), Some(0.0), Some(0.0))
                        .w(self.mask_size)
                        .linear_gradient(FRAC_PI_2, [(0.0, transparent), (1.0, mask_color)])
                        .live_opacity(mh.right_op.smooth_with(fade_curve))
                        .inert()
                        .a11y_hidden(),
                );
            }
            root = root.child(self.parts.apply_part(ScrollbarPart::Mask, layer, theme));
        }

        if !self.native {
            if allow_v {
                root = root.child(build_overlay_scrollbar_track(
                    Rc::clone(&handles),
                    1,
                    &self.key,
                    self.viewport_key.clone(),
                    visibility,
                    style,
                ));
            }
            if allow_h {
                root = root.child(build_overlay_scrollbar_track(
                    handles,
                    0,
                    &self.key,
                    self.viewport_key.clone(),
                    visibility,
                    style,
                ));
            }
        }

        self.parts.apply_part(ScrollbarPart::Root, root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Key, el};

    use ep_primitives::primitives::OVERLAY_SCROLLBAR_SIZE;
    use ep_primitives::testing::RuneTestHarness;

    use super::*;

    #[test]
    fn overlay_scrollbar_reuse_zero_rebuild_drag_and_escape_rollback() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Scrollbar::new("sb-demo")
                    .height(240.0)
                    .horizontal(true)
                    .always(true)
                    .child(el().key("sb-content").size(1200.0, 2400.0))
                    .build(cx)
            },
            (440.0, 280.0),
        );
        h.pump_frames(3, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        let els = h.elements();
        let v_track = els
            .iter()
            .find(|e| e.key.as_deref() == Some("sb-demo/v-scrollbar"))
            .expect("must reuse OverlayScrollbar vertical track key");
        let h_track = els
            .iter()
            .find(|e| e.key.as_deref() == Some("sb-demo/h-scrollbar"))
            .expect("must reuse OverlayScrollbar horizontal track key");
        let v_thumb = els
            .iter()
            .find(|e| e.key.as_deref() == Some("sb-demo/v-scrollbar-thumb"))
            .expect("must reuse OverlayScrollbar vertical thumb key");

        assert!((v_track.rect[2] - OVERLAY_SCROLLBAR_SIZE).abs() < 0.5);
        assert!((h_track.rect[3] - OVERLAY_SCROLLBAR_SIZE).abs() < 0.5);

        let rebuilds0 = h.runtime().stats.rebuilds;
        let tx = v_thumb.rect[0] + v_thumb.rect[2] * 0.5;
        let ty = v_thumb.rect[1] + v_thumb.rect[3] * 0.5;
        h.runtime_mut().pointer_move(tx, ty);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_down(tx, ty);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_move(tx, ty + 80.0);
        h.pump_frames(2, 1.0 / 60.0);

        let handle = ScrollbarHandle::new("sb-demo");
        assert!(
            handle.scroll_pos(&h.store(), "", 1).offset[1] > 400.0,
            "thumb drag must scrub viewport"
        );
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "scrollbar drag must cause 0 view rebuilds"
        );

        h.press_key(Key::Escape);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_up(tx, ty + 80.0);
        h.pump_frames(3, 1.0 / 60.0);

        assert!(
            handle.scroll_pos(&h.store(), "", 1).offset[1].abs() < 1.0,
            "Escape must restore original scroll offset"
        );
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "Escape rollback must cause 0 view rebuilds"
        );
        assert!(
            h.next_wake().is_none(),
            "scrollbar must settle to 0-FPS idle"
        );
    }

    #[test]
    fn max_height_bounds_viewport_and_horizontal_only_scrolls() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .w(320.0)
                    .child(
                        Scrollbar::new("sb-max")
                            .max_height(150.0)
                            .always(true)
                            .child(el().size(200.0, 600.0))
                            .build(cx),
                    )
                    .child(
                        Scrollbar::new("sb-horiz")
                            .horizontal(true)
                            .vertical(false)
                            .always(true)
                            .scroll_to_x(160.0)
                            .children((0..10).map(|i| el().key(format!("card-{i}")).size(100.0, 48.0)))
                            .build(cx),
                    )
            },
            (400.0, 500.0),
        );
        h.pump_frames(4, 1.0 / 60.0);

        let max_root = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("sb-max"))
            .unwrap();
        assert!(
            max_root.rect[3] <= 150.5,
            "max_height must cap root height: {:?}",
            max_root.rect
        );

        let horiz = ScrollbarHandle::new("sb-horiz");
        let h_pos = horiz.scroll_pos(&h.store(), "", 0);
        assert!(
            (h_pos.offset[0] - 160.0).abs() < 1.0,
            "scroll_to_x must land at 160: {h_pos:?}"
        );
        assert!(
            h.elements()
                .iter()
                .all(|e| e.key.as_deref() != Some("sb-horiz/v-scrollbar")),
            "horizontal-only scrollbar must not mount vertical track"
        );
    }

    #[test]
    fn native_suppresses_overlay_tracks_and_optional_hides_at_rest() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .child(
                        Scrollbar::new("sb-native")
                            .height(120.0)
                            .native(true)
                            .always(true)
                            .child(el().size(200.0, 600.0))
                            .build(cx),
                    )
                    .child(
                        Scrollbar::new("sb-opt")
                            .height(120.0)
                            .always(false)
                            .child(el().size(200.0, 600.0))
                            .build(cx),
                    )
            },
            (320.0, 320.0),
        );
        h.pump_frames(3, 1.0 / 60.0);

        let els = h.elements();
        assert!(
            els.iter()
                .all(|e| e.key.as_deref() != Some("sb-native/v-scrollbar")),
            "native=true must suppress custom overlay scrollbar tracks"
        );
        let opt_track = h
            .presented("sb-opt/v-scrollbar")
            .expect("optional scrollbar track must still be mounted");
        assert!(
            opt_track.1 < 0.05,
            "optional scrollbar must rest hidden without hover/scroll: opacity={}",
            opt_track.1
        );
        assert!(h.next_wake().is_none(), "idle state must be 0 FPS");
    }

    #[test]
    fn declarative_scroll_to_y_and_mask_and_end_reached_work() {
        #[derive(Default)]
        struct St {
            target_y: f32,
            reached: Vec<ScrollbarDirection>,
        }

        let mut h = RuneTestHarness::new(
            St {
                target_y: 0.0,
                reached: Vec::new(),
            },
            |s, cx| {
                Scrollbar::new("sb-inf")
                    .height(200.0)
                    .always(true)
                    .mask(true)
                    .distance(24.0)
                    .scroll_to_y(s.target_y)
                    .on_end_reached(|st: &mut St, dir, _| st.reached.push(dir))
                    .child(el().size(200.0, 800.0))
                    .build(cx)
            },
            (320.0, 260.0),
        );
        h.pump_secs(0.3, 1.0 / 60.0);

        let (_, top_op0) = h.presented("sb-inf/mask-top").expect("mask-top mounted");
        let (_, bot_op0) = h.presented("sb-inf/mask-bottom").expect("mask-bottom mounted");
        assert!(top_op0 < 0.05, "top mask hidden at scrollTop=0: {top_op0}");
        assert!(bot_op0 > 0.95, "bottom mask visible when overflowing: {bot_op0}");

        h.state_mut().target_y = 590.0;
        h.pump_secs(0.35, 1.0 / 60.0);

        let handle = ScrollbarHandle::new("sb-inf");
        let pos = handle.scroll_pos(&h.store(), "", 1);
        assert!(
            pos.max[1] > 0.0 && (pos.offset[1] - pos.max[1]).abs() < 1.0,
            "declarative scroll_to_y must move viewport to bottom: pos={pos:?}"
        );
        assert_eq!(h.state().reached, vec![ScrollbarDirection::Bottom]);
        let (_, top_op1) = h.presented("sb-inf/mask-top").unwrap();
        assert!(top_op1 > 0.95, "top mask visible after scrolling down: {top_op1}");
    }

    #[test]
    fn builder_metadata_and_mask_helpers() {
        let sb = Scrollbar::new("meta")
            .min_size(32.0)
            .noresize(true)
            .mask(ScrollbarDirection::Bottom);
        assert_eq!(sb.configured_min_size(), 32.0);
        assert!(sb.is_noresize());
        assert_eq!(sb.scroll_offset_key(), "meta/wrap");
        assert_eq!(sb.handle().scroll_offset_key(), "meta/wrap");
        assert!(ScrollbarMask::from(true).shows(ScrollbarDirection::Left));
        assert!(!ScrollbarMask::from(false).is_enabled());
        assert!(ScrollbarMask::from(ScrollbarDirection::Top).shows(ScrollbarDirection::Top));
        assert!(!ScrollbarMask::from(ScrollbarDirection::Top).shows(ScrollbarDirection::Bottom));
    }
}
