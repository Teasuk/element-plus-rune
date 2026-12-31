//! Element Plus `2.14.10` `Carousel` and `CarouselItem` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/carousel/` and
//! `.ref/element-plus/packages/theme-chalk/src/{carousel,carousel-item}.scss`:
//! - `CarouselDirection`: `Horizontal`, `Vertical`
//! - `CarouselArrow`: `Always`, `Hover`, `Never` (hidden in `Vertical` mode per `carousel.vue`)
//! - `CarouselType`: `Default`, `Card` (secondary cards scaled by `card_scale`, default `0.83`,
//!   with exact Element Plus `calcCardTranslate` and `processIndex` wraparound math)
//! - `CarouselTrigger`: `Hover` (default), `Click`
//! - `CarouselIndicatorPosition`: `Default` (inside overlay), `Outside`, `None`
//! - `CarouselHeight`: `Fixed(f32)` (default `300.0`) and `Auto`
//! - Fixed-topology slide motion (`0.4s ease-in-out`, non-animating repositioning slides jump
//!   cleanly behind the scenes so loop wraparound never streaks across the viewport)
//! - GPU paint-only hover effects via `hover_group_pointer()` + `group_opacity(...)` (zero view
//!   commits on carousel/arrow/card hover; `0 FPS` idle when `!autoplay`)
//! - Instance-isolated `WidgetStore` uncontrolled state (`cx.store()`, zero `thread_local!`)
//! - Full keyboard navigation (`ArrowLeft`/`ArrowRight` horizontal, `ArrowUp`/`ArrowDown`
//!   vertical, `Home`, `End`) plus `.keyboard_focus_only()` on all controls.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_LEFT, ARROW_RIGHT};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::Slot;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::rgba;
use rune::{
    Anim, BoolHandler, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, StateAccess,
    Tx, TxHandler, col, el, row, text,
};

/// Official Element Plus default carousel container height (`height: 300px` in `carousel.scss`).
pub const DEFAULT_CAROUSEL_HEIGHT: f32 = 300.0;
/// Official Element Plus default autoplay interval in milliseconds (`interval: 3000`).
pub const DEFAULT_CAROUSEL_INTERVAL_MS: u64 = 3000;
/// Official Element Plus default secondary card scale (`cardScale: 0.83`).
pub const DEFAULT_CAROUSEL_CARD_SCALE: f32 = 0.83;
/// Official Element Plus circular arrow button diameter (`arrow-size: 36px`).
pub const CAROUSEL_ARROW_SIZE: f32 = 36.0;
/// Official Element Plus arrow icon font size (`arrow-font-size: 12px`).
pub const CAROUSEL_ARROW_FONT_SIZE: f32 = 12.0;
/// Horizontal inset from the container edge to arrow buttons (`16px`).
pub const CAROUSEL_ARROW_INSET: f32 = 16.0;
/// Indicator bar width (`indicator-width: 30px` in horizontal mode).
pub const CAROUSEL_INDICATOR_WIDTH: f32 = 30.0;
/// Indicator bar thickness (`indicator-height: 2px` in horizontal mode).
pub const CAROUSEL_INDICATOR_HEIGHT: f32 = 2.0;
/// Horizontal padding on each indicator hit area (`indicator-padding-horizontal: 4px`).
pub const CAROUSEL_INDICATOR_PAD_X: f32 = 4.0;
/// Vertical padding on each indicator hit area (`indicator-padding-vertical: 12px`).
pub const CAROUSEL_INDICATOR_PAD_Y: f32 = 12.0;
/// Slide and card transition duration (`0.4s ease-in-out` in `carousel-item.scss`).
pub const CAROUSEL_SLIDE_DURATION: f32 = 0.4;
/// Official arrow/indicator hover transition duration (`0.3s` CSS transition-duration).
const CAROUSEL_CHROME_DURATION: f32 = 0.3;
/// Official fast card-mask hover transition duration (`0.2s` CSS transition-duration-fast).
const CAROUSEL_MASK_DURATION: f32 = 0.2;
/// Layout measurement epsilon so settled containers call `tx.live_only()` (`0 FPS` idle).
const SIZE_EPS: f32 = 0.5;
/// Fallback root key when the caller omits `.key(...)`.
const DEFAULT_CAROUSEL_KEY: &str = "ep-carousel";

/// Official Element Plus arrow resting background (`rgba(31, 45, 61, 0.11)`).
const ARROW_BG: Color = rgba(31, 45, 61, 0.11);
/// Official Element Plus arrow hover background (`rgba(31, 45, 61, 0.23)`).
const ARROW_HOVER_BG: Color = rgba(31, 45, 61, 0.23);

/// Type-erased slide change callback matching Element Plus `@change(current, prev)`.
pub type CarouselChangeFn = Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)>;

/// Display orientation matching Element Plus `CarouselProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselDirection {
    /// Slides move left/right along the horizontal axis.
    #[default]
    Horizontal,
    /// Slides move up/down along the vertical axis (arrows hidden per Element Plus).
    Vertical,
}

impl CarouselDirection {
    /// Returns `true` when slides move vertically.
    #[inline]
    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Vertical)
    }
}

/// Arrow visibility mode matching Element Plus `CarouselProps['arrow']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselArrow {
    /// Arrows are always visible (when non-vertical and navigation is available).
    Always,
    /// Arrows fade in when the pointer hovers the carousel container (default).
    #[default]
    Hover,
    /// Arrows are never displayed.
    Never,
}

/// Visual layout mode matching Element Plus `CarouselProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselType {
    /// Full-width (or full-height) single active slide track (`type=""`).
    #[default]
    Default,
    /// Center-focused card stack showing scaled neighbor cards (`type="card"`).
    Card,
}

/// Indicator activation mode matching Element Plus `CarouselProps['trigger']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselTrigger {
    /// Switch slides when hovering (or clicking) an indicator (`trigger="hover"`).
    #[default]
    Hover,
    /// Switch slides only when clicking an indicator (`trigger="click"`).
    Click,
}

/// Indicator placement matching Element Plus `CarouselProps['indicatorPosition']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselIndicatorPosition {
    /// Overlaid inside the carousel container (`indicator-position=""`).
    #[default]
    Default,
    /// Placed outside the carousel container (`indicator-position="outside"`).
    Outside,
    /// Indicators are hidden (`indicator-position="none"`).
    None,
}

/// Container height mode matching Element Plus `CarouselProps['height']`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CarouselHeight {
    /// Fixed logical-pixel container height (`height="300px"`).
    Fixed(f32),
    /// Automatically matches the active slide's height (`height="auto"`).
    Auto,
}

impl Default for CarouselHeight {
    fn default() -> Self {
        Self::Fixed(DEFAULT_CAROUSEL_HEIGHT)
    }
}

impl From<f32> for CarouselHeight {
    fn from(value: f32) -> Self {
        Self::Fixed(value.max(0.0))
    }
}

/// Per-instance runtime state stored in `WidgetStore` (zero `thread_local!`).
#[derive(Clone, Debug, Default, PartialEq)]
struct CarouselState {
    /// Active slide index when uncontrolled.
    active: Option<usize>,
    /// Previous active slide index (used to animate only entering/leaving slides).
    prev_active: Option<usize>,
    /// Last rendered active index (used to detect controlled prop changes).
    last_active: Option<usize>,
    /// Measured container `[width, height]` in logical pixels.
    container_size: [f32; 2],
    /// Whether initial container dimensions have been measured.
    layout_ready: bool,
    /// Measured heights of individual slides (for `CarouselHeight::Auto`).
    item_heights: Vec<f32>,
    /// Whether at least one user or controlled switch has occurred after mount.
    has_switched: bool,
}

/// Single slide definition matching Element Plus `<el-carousel-item>`.
#[derive(Clone, Debug)]
pub struct CarouselItem {
    name: Option<String>,
    label: String,
    height: Option<f32>,
    content: Slot,
}

impl Default for CarouselItem {
    fn default() -> Self {
        Self::empty()
    }
}

impl CarouselItem {
    /// Creates a slide containing a text or custom [`Slot`] body.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            name: None,
            label: String::new(),
            height: None,
            content: content.into(),
        }
    }

    /// Creates an empty slide item (populate with [`Self::child`]).
    pub fn empty() -> Self {
        Self {
            name: None,
            label: String::new(),
            height: None,
            content: Slot::default(),
        }
    }

    /// Sets the slide identifier (`name` prop in Element Plus).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the indicator text label (`label` prop in Element Plus).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets an explicit height for this slide (useful with [`CarouselHeight::Auto`]).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Replaces the slide content [`Slot`].
    pub fn child(mut self, content: impl Into<Slot>) -> Self {
        self.content = content.into();
        self
    }
}

/// Element Plus `2.14.10` `Carousel` component (`<el-carousel>`).
///
/// Emits `0 FPS` idle frames when `autoplay` is `false` (and never spawns continuous internal
/// poll loops). Gallery static snapshots should pass `.autoplay(false)`.
#[derive(Clone)]
pub struct Carousel {
    key: Option<String>,
    items: Vec<CarouselItem>,
    initial_index: usize,
    active_index: Option<usize>,
    height: CarouselHeight,
    trigger: CarouselTrigger,
    autoplay: bool,
    interval: u64,
    indicator_position: CarouselIndicatorPosition,
    arrow: CarouselArrow,
    carousel_type: CarouselType,
    card_scale: f32,
    loop_carousel: bool,
    direction: CarouselDirection,
    pause_on_hover: bool,
    motion_blur: bool,
    on_change: Option<CarouselChangeFn>,
}

impl Default for Carousel {
    fn default() -> Self {
        Self::new()
    }
}

impl Carousel {
    /// Creates a new `Carousel` with official Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            items: Vec::new(),
            initial_index: 0,
            active_index: None,
            height: CarouselHeight::default(),
            trigger: CarouselTrigger::default(),
            autoplay: true,
            interval: DEFAULT_CAROUSEL_INTERVAL_MS,
            indicator_position: CarouselIndicatorPosition::default(),
            arrow: CarouselArrow::default(),
            carousel_type: CarouselType::default(),
            card_scale: DEFAULT_CAROUSEL_CARD_SCALE,
            loop_carousel: true,
            direction: CarouselDirection::default(),
            pause_on_hover: true,
            motion_blur: false,
            on_change: None,
        }
    }

    /// Sets the stable element key and `WidgetStore` identity key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Appends a [`CarouselItem`] slide.
    pub fn item(mut self, item: CarouselItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`CarouselItem`] slides.
    pub fn items(mut self, items: impl IntoIterator<Item = CarouselItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Appends a slide from any [`Slot`]-convertible value (convenience wrapper over [`Self::item`]).
    pub fn child(mut self, content: impl Into<Slot>) -> Self {
        self.items.push(CarouselItem::new(content));
        self
    }

    /// Sets the initially active slide index (`initial-index`, default `0`).
    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    /// Sets a controlled active slide index (overrides internal `WidgetStore` state).
    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = Some(index);
        self
    }

    /// Sets the container height (`f32` or [`CarouselHeight`], default `300.0`).
    pub fn height(mut self, height: impl Into<CarouselHeight>) -> Self {
        self.height = height.into();
        self
    }

    /// Sets `height="auto"` so the container tracks the active slide's height.
    pub fn height_auto(mut self) -> Self {
        self.height = CarouselHeight::Auto;
        self
    }

    /// Sets how indicators switch slides (`trigger`, default [`CarouselTrigger::Hover`]).
    pub fn trigger(mut self, trigger: CarouselTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Stores whether autoplay is enabled (`autoplay`, default `true` per Element Plus).
    ///
    /// Pass `false` in static views/snapshots to ensure zero timer wakes and `0 FPS` idle.
    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }

    /// Sets the autoplay interval in milliseconds (`interval`, default `3000`).
    pub fn interval(mut self, interval_ms: u64) -> Self {
        self.interval = interval_ms;
        self
    }

    /// Sets the indicator placement (`indicator-position`, default [`CarouselIndicatorPosition::Default`]).
    pub fn indicator_position(mut self, position: CarouselIndicatorPosition) -> Self {
        self.indicator_position = position;
        self
    }

    /// Sets arrow button visibility (`arrow`, default [`CarouselArrow::Hover`]).
    pub fn arrow(mut self, arrow: CarouselArrow) -> Self {
        self.arrow = arrow;
        self
    }

    /// Sets the carousel layout type (`type`, default [`CarouselType::Default`]).
    pub fn carousel_type(mut self, carousel_type: CarouselType) -> Self {
        self.carousel_type = carousel_type;
        self
    }

    /// Sets the scaled size of secondary cards in [`CarouselType::Card`] mode (`default: 0.83`).
    pub fn card_scale(mut self, scale: f32) -> Self {
        self.card_scale = if scale.is_finite() {
            scale.clamp(0.1, 1.0)
        } else {
            DEFAULT_CAROUSEL_CARD_SCALE
        };
        self
    }

    /// Sets whether navigation wraps around the ends (`loop`, default `true`).
    pub fn loop_carousel(mut self, loop_carousel: bool) -> Self {
        self.loop_carousel = loop_carousel;
        self
    }

    /// Sets the slide orientation (`direction`, default [`CarouselDirection::Horizontal`]).
    pub fn direction(mut self, direction: CarouselDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets whether hovering pauses autoplay (`pause-on-hover`, default `true`).
    pub fn pause_on_hover(mut self, pause_on_hover: bool) -> Self {
        self.pause_on_hover = pause_on_hover;
        self
    }

    /// Enables motion-blur styling hint during transitions (`motion-blur`, default `false`).
    pub fn motion_blur(mut self, motion_blur: bool) -> Self {
        self.motion_blur = motion_blur;
        self
    }

    /// Registers a typed callback invoked when the active slide changes: `(state, current, prev)`.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, usize) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, current, prev, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, current, prev);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when the active slide changes.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, usize, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Returns whether autoplay is configured on this carousel.
    #[inline]
    pub const fn is_autoplay(&self) -> bool {
        self.autoplay
    }

    /// Returns the configured autoplay interval in milliseconds.
    #[inline]
    pub const fn interval_ms(&self) -> u64 {
        self.interval
    }

    /// Returns whether `pause_on_hover` is enabled.
    #[inline]
    pub const fn is_pause_on_hover(&self) -> bool {
        self.pause_on_hover
    }

    /// Returns whether `motion_blur` is enabled.
    #[inline]
    pub const fn is_motion_blur(&self) -> bool {
        self.motion_blur
    }

    /// Builds the interactive `Carousel` element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = self
            .key
            .unwrap_or_else(|| DEFAULT_CAROUSEL_KEY.to_owned());

        let item_count = self.items.len();
        let is_vertical = self.direction.is_vertical();
        let is_card = self.carousel_type == CarouselType::Card;
        let is_controlled = self.active_index.is_some();

        if item_count == 0 {
            let empty_h = match self.height {
                CarouselHeight::Fixed(h) => h.max(0.0),
                CarouselHeight::Auto => DEFAULT_CAROUSEL_HEIGHT,
            };
            return el()
                .key(root_key)
                .w_full()
                .h(empty_h)
                .clip_soft(0.0);
        }

        let initial_clamped = self.initial_index.min(item_count - 1);
        let mut state: CarouselState = store
            .get(&scope, &root_key)
            .unwrap_or_else(|| CarouselState {
                active: Some(initial_clamped),
                last_active: Some(initial_clamped),
                ..CarouselState::default()
            });

        let active_idx = match self.active_index {
            Some(ctrl) => ctrl.min(item_count - 1),
            None => state.active.unwrap_or(initial_clamped).min(item_count - 1),
        };

        // Keep `prev_active` in sync when a controlled parent switches `active_index`.
        if state.last_active != Some(active_idx) {
            let prev = state.last_active;
            state.prev_active = prev;
            state.last_active = Some(active_idx);
            if prev.is_some() && state.layout_ready {
                state.has_switched = true;
            }
            store.set_silent(&scope, &root_key, state.clone());
        } else if !store.contains::<CarouselState>(&scope, &root_key) {
            store.set_silent(&scope, &root_key, state.clone());
        }

        let prev_idx = state.prev_active;
        let container_w = state.container_size[0];
        let container_h = state.container_size[1];
        let parent_extent = if is_vertical { container_h } else { container_w };
        let has_extent = parent_extent > SIZE_EPS;
        let has_label = self.items.iter().any(|item| !item.label.is_empty());
        let labels: Vec<String> = if has_label
            && self.indicator_position != CarouselIndicatorPosition::None
            && item_count > 1
        {
            self.items.iter().map(|item| item.label.clone()).collect()
        } else {
            Vec::new()
        };

        let resolved_height = match self.height {
            CarouselHeight::Fixed(h) => h.max(0.0),
            CarouselHeight::Auto => self.items[active_idx]
                .height
                .or_else(|| state.item_heights.get(active_idx).copied().filter(|h| *h > 0.0))
                .unwrap_or(DEFAULT_CAROUSEL_HEIGHT),
        };

        let slide_anim = if theme.motion && state.layout_ready && state.has_switched {
            Anim::from(Curve::tween(CAROUSEL_SLIDE_DURATION, Easing::EASE_IN_OUT))
        } else {
            Anim::INSTANT
        };
        let hover_anim = if theme.motion {
            Anim::from(Curve::tween(CAROUSEL_CHROME_DURATION, Easing::EASE_OUT))
        } else {
            Anim::INSTANT
        };
        let mask_anim = if theme.motion {
            Anim::from(Curve::tween(CAROUSEL_MASK_DURATION, Easing::EASE_OUT))
        } else {
            Anim::INSTANT
        };

        // Build fixed-topology slide layers.
        let mut slide_els = Vec::with_capacity(item_count);
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_active = idx == active_idx;
            let is_prev = prev_idx == Some(idx);
            let processed = if !is_active && item_count > 2 && self.loop_carousel {
                process_carousel_index(idx as isize, active_idx as isize, item_count)
            } else {
                idx as isize
            };

            let in_stage = if is_card {
                (processed - active_idx as isize).abs() <= 1
            } else {
                is_active || is_prev
            };

            let (dx, dy) = if has_extent {
                let translate = if is_card {
                    calc_card_translate(
                        processed,
                        active_idx,
                        parent_extent,
                        self.card_scale,
                        in_stage,
                    )
                } else {
                    parent_extent * (processed - active_idx as isize) as f32
                };
                if is_vertical {
                    (0.0, translate)
                } else {
                    (translate, 0.0)
                }
            } else {
                (0.0, 0.0)
            };

            // Only animate slides participating in the transition so wraparound jumps stay hidden.
            let item_anim = if is_card {
                slide_anim
            } else if is_active || is_prev {
                slide_anim
            } else {
                Anim::INSTANT
            };

            let scale_val = if is_card && !is_active {
                self.card_scale
            } else {
                1.0
            };

            let paint_z: i16 = if is_card {
                if is_active {
                    3
                } else if in_stage {
                    2
                } else {
                    1
                }
            } else if is_active {
                2
            } else if is_prev {
                1
            } else {
                0
            };

            let content_el = item.content.render_el(cx);
            let mut inner = col()
                .key(format!("{root_key}/item-content/{idx}"))
                .w_full()
                .min_w(0.0)
                .child(content_el);
            if matches!(self.height, CarouselHeight::Auto) {
                if let Some(h) = item.height {
                    inner = inner.h(h);
                } else {
                    inner = inner.h_fit();
                }
                let h_store = store.clone();
                let h_scope = scope.clone();
                let h_root = root_key.clone();
                inner = inner.on_layout_any(move |rect, tx| {
                    let measured = rect[3].max(0.0);
                    let mut changed = false;
                    h_store.update_in_place_silent(
                        &h_scope,
                        &h_root,
                        CarouselState::default,
                        |st| {
                            if st.item_heights.len() <= idx {
                                st.item_heights.resize(idx + 1, 0.0);
                            }
                            if (st.item_heights[idx] - measured).abs() > SIZE_EPS {
                                st.item_heights[idx] = measured;
                                changed = true;
                            }
                        },
                    );
                    if !changed {
                        tx.live_only();
                    }
                });
            } else {
                inner = inner.h_full();
            }

            let mut slide = el()
                .key(format!("{root_key}/item/{idx}"))
                .role("group")
                .a11y_selected(is_active)
                .clip_soft(0.0)
                .paint_order(paint_z)
                .origin(0.5, 0.5)
                .offset(dx, dy)
                .scale(scale_val)
                .child(inner);

            if is_card {
                slide = if is_vertical {
                    slide
                        .pin(Some(0.0), Some(0.0), Some(0.0), None)
                        .h(if has_extent { container_h * 0.5 } else { resolved_height * 0.5 })
                } else {
                    slide
                        .pin(Some(0.0), Some(0.0), None, Some(0.0))
                        .w(if has_extent { container_w * 0.5 } else { 0.0 })
                };
            } else if matches!(self.height, CarouselHeight::Auto) {
                slide = slide.pin(Some(0.0), Some(0.0), Some(0.0), None);
            } else {
                slide = slide.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            }

            // Before initial measurement, hide non-active slides so frame 0 never overlaps.
            if !has_extent && !is_active {
                slide = slide.opacity(0.0);
            } else if self.motion_blur && theme.motion && state.has_switched && is_prev && !is_active {
                slide = slide.opacity(0.82);
            } else {
                slide = slide.opacity(1.0);
            }

            if theme.motion && state.layout_ready && state.has_switched {
                slide = slide
                    .animated_changes()
                    .offset_motion(item_anim)
                    .scale_motion(item_anim)
                    .opacity_motion(item_anim);
            } else {
                slide = slide
                    .instant_changes()
                    .offset_motion(Anim::INSTANT)
                    .scale_motion(Anim::INSTANT)
                    .opacity_motion(Anim::INSTANT);
            }

            // Card mode mask overlay & click-to-activate.
            if is_card {
                if !is_active {
                    slide = slide
                        .hover_group_pointer()
                        .cursor(Cursor::Pointer)
                        .child(
                            el().key(format!("{root_key}/mask/{idx}"))
                                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                                .fill(theme.color_white)
                                .group_opacity(0.24, 0.12)
                                .group_motion(mask_anim, mask_anim)
                                .inert()
                                .a11y_hidden(),
                        );
                    let p_store = store.clone();
                    let p_scope = scope.clone();
                    let p_root = root_key.clone();
                    let p_cb = self.on_change.clone();
                    let p_motion = theme.motion;
                    slide = slide.on_press(TxHandler::from_erased(move |s, tx| {
                        commit_switch(
                            &p_store,
                            &p_scope,
                            &p_root,
                            idx,
                            active_idx,
                            is_controlled,
                            p_motion,
                            p_cb.as_ref(),
                            s,
                            tx,
                        );
                    }));
                }
            }

            slide_els.push(slide);
        }

        // Container tracks slides and measures its own `[w, h]` once.
        let mut container = el()
            .key(format!("{root_key}/container"))
            .w_full()
            .min_w(0.0)
            .clip_soft(0.0)
            .children(slide_els);

        if matches!(self.height, CarouselHeight::Auto) {
            container = container.animated_height(
                resolved_height,
                if theme.motion && state.layout_ready && state.has_switched {
                    slide_anim
                } else {
                    Anim::INSTANT
                },
            );
        } else {
            container = container.h(resolved_height);
        }

        {
            let l_store = store.clone();
            let l_scope = scope.clone();
            let l_root = root_key.clone();
            container = container.on_layout_any(move |rect, tx| {
                let w = rect[2].max(0.0);
                let h = rect[3].max(0.0);
                let mut changed = false;
                l_store.update_in_place_silent(&l_scope, &l_root, CarouselState::default, |st| {
                    let dw = (st.container_size[0] - w).abs();
                    let dh = (st.container_size[1] - h).abs();
                    if !st.layout_ready || dw > SIZE_EPS || dh > SIZE_EPS {
                        st.container_size = [w, h];
                        st.layout_ready = w > SIZE_EPS || h > SIZE_EPS;
                        changed = true;
                    }
                });
                if !changed {
                    tx.live_only();
                }
            });
        }

        // Overlay arrows (hidden in vertical mode or `CarouselArrow::Never` per `carousel.vue`).
        let show_arrows = self.arrow != CarouselArrow::Never && !is_vertical && item_count > 1;
        if show_arrows {
            let can_prev = self.loop_carousel || active_idx > 0;
            let can_next = self.loop_carousel || active_idx + 1 < item_count;

            if can_prev {
                let target = resolve_target_index(active_idx as isize - 1, item_count, self.loop_carousel);
                if let Some(next_idx) = target {
                    let arrow_el = build_arrow_button(
                        format!("{root_key}/arrow-left"),
                        true,
                        self.arrow,
                        &locale.carousel.left_arrow,
                        hover_anim,
                        theme,
                        cx,
                        store.clone(),
                        scope.clone(),
                        root_key.clone(),
                        next_idx,
                        active_idx,
                        is_controlled,
                        self.on_change.clone(),
                    );
                    container = container.child(arrow_el);
                }
            }

            if can_next {
                let target = resolve_target_index(active_idx as isize + 1, item_count, self.loop_carousel);
                if let Some(next_idx) = target {
                    let arrow_el = build_arrow_button(
                        format!("{root_key}/arrow-right"),
                        false,
                        self.arrow,
                        &locale.carousel.right_arrow,
                        hover_anim,
                        theme,
                        cx,
                        store.clone(),
                        scope.clone(),
                        root_key.clone(),
                        next_idx,
                        active_idx,
                        is_controlled,
                        self.on_change.clone(),
                    );
                    container = container.child(arrow_el);
                }
            }
        }

        // Build indicators (`Default` overlaid inside container, `Outside` sibling, `None` omitted).
        let indicators = if self.indicator_position != CarouselIndicatorPosition::None && item_count > 1 {
            Some(build_indicators(
                &root_key,
                &labels,
                item_count,
                active_idx,
                has_label,
                is_vertical,
                self.indicator_position == CarouselIndicatorPosition::Outside,
                self.trigger,
                self.loop_carousel,
                hover_anim,
                theme,
                cx,
                store,
                scope,
                is_controlled,
                self.on_change,
            ))
        } else {
            None
        };

        let vertical_outside = is_vertical && self.indicator_position == CarouselIndicatorPosition::Outside;
        let mut root = if vertical_outside {
            row().w_full().min_w(0.0).center_y()
        } else {
            col().w_full().min_w(0.0)
        }
        .key(root_key)
        .role("region")
        .hover_group_pointer();

        match (self.indicator_position, indicators) {
            (CarouselIndicatorPosition::Default, Some(ind)) => {
                container = container.child(ind);
                root = root.child(container);
            }
            (CarouselIndicatorPosition::Outside, Some(ind)) => {
                if vertical_outside {
                    container = container.grow(1.0);
                }
                root = root.child(container).child(ind);
            }
            _ => {
                root = root.child(container);
            }
        }

        root
    }
}

/// Resolves a signed target index into a valid slide index, respecting `loop_carousel`.
pub fn resolve_target_index(target: isize, len: usize, loop_carousel: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = (len - 1) as isize;
    if target < 0 {
        Some(if loop_carousel { len - 1 } else { 0 })
    } else if target > last {
        Some(if loop_carousel { 0 } else { len - 1 })
    } else {
        Some(target as usize)
    }
}

/// Exact Element Plus `processIndex` wraparound mapping for looping carousels with `> 2` slides.
pub fn process_carousel_index(index: isize, active_index: isize, length: usize) -> isize {
    let len = length as isize;
    if len <= 2 {
        return index;
    }
    let last = len - 1;
    let prev = active_index - 1;
    let next = active_index + 1;
    let half = length as f32 / 2.0;

    if active_index == 0 && index == last {
        -1
    } else if active_index == last && index == 0 {
        len
    } else if index < prev && (active_index - index) as f32 >= half {
        len + 1
    } else if index > next && (index - active_index) as f32 >= half {
        -2
    } else {
        index
    }
}

/// Exact Element Plus `calcCardTranslate` formula for `CarouselType::Card`.
pub fn calc_card_translate(
    index: isize,
    active_index: usize,
    parent_extent: f32,
    card_scale: f32,
    in_stage: bool,
) -> f32 {
    let diff = (index - active_index as isize) as f32;
    if in_stage {
        parent_extent * ((2.0 - card_scale) * diff + 1.0) / 4.0
    } else if index < active_index as isize {
        (-(1.0 + card_scale) * parent_extent) / 4.0
    } else {
        ((3.0 + card_scale) * parent_extent) / 4.0
    }
}

#[allow(clippy::too_many_arguments)]
fn commit_switch(
    store: &ep_primitives::store::WidgetStore,
    scope: &str,
    root_key: &str,
    target: usize,
    current: usize,
    is_controlled: bool,
    motion: bool,
    on_change: Option<&CarouselChangeFn>,
    state: StateAccess<'_>,
    tx: &mut Tx,
) {
    if target == current {
        tx.live_only();
        return;
    }
    store.update(scope, root_key, CarouselState::default, |st| {
        if !is_controlled {
            st.active = Some(target);
        }
        st.prev_active = Some(current);
        st.last_active = Some(if is_controlled { current } else { target });
        st.has_switched = true;
    });
    if motion {
        tx.animated();
    } else {
        tx.instant();
    }
    if let Some(cb) = on_change {
        cb(state, target, current, tx);
    }
}

#[allow(clippy::too_many_arguments)]
fn build_arrow_button(
    key: String,
    is_left: bool,
    arrow_mode: CarouselArrow,
    a11y_label: &str,
    hover_anim: Anim,
    theme: &ElTheme,
    cx: &UiCtx,
    store: ep_primitives::store::WidgetStore,
    scope: String,
    root_key: String,
    target_idx: usize,
    active_idx: usize,
    is_controlled: bool,
    on_change: Option<CarouselChangeFn>,
) -> El {
    let icon = if is_left { &ARROW_LEFT } else { &ARROW_RIGHT };
    let motion = theme.motion;
    let arrow_pos_wrapper = if is_left {
        el().pin(Some(CAROUSEL_ARROW_INSET), Some(0.0), None, Some(0.0))
    } else {
        el().pin(None, Some(0.0), Some(CAROUSEL_ARROW_INSET), Some(0.0))
    }
    .center()
    .paint_order(10);

    let mut btn = el()
        .key(key)
        .role("button")
        .label(a11y_label.to_owned())
        .size(CAROUSEL_ARROW_SIZE, CAROUSEL_ARROW_SIZE)
        .radius(CAROUSEL_ARROW_SIZE * 0.5)
        .fill(ARROW_BG)
        .hover_fill(ARROW_HOVER_BG)
        .hover_motion(hover_anim, hover_anim)
        .center()
        .cursor(Cursor::Pointer)
        .keyboard_focus_only()
        .child(
            ElIcon::new(icon)
                .size(CAROUSEL_ARROW_FONT_SIZE)
                .color(theme.color_white)
                .build(cx),
        )
        .on_press(TxHandler::from_erased(move |s, tx| {
            commit_switch(
                &store,
                &scope,
                &root_key,
                target_idx,
                active_idx,
                is_controlled,
                motion,
                on_change.as_ref(),
                s,
                tx,
            );
        }));

    if arrow_mode == CarouselArrow::Hover {
        btn = btn
            .group_opacity(0.0, 1.0)
            .group_motion(hover_anim, hover_anim);
    }

    arrow_pos_wrapper.child(btn)
}

#[allow(clippy::too_many_arguments)]
fn build_indicators(
    root_key: &str,
    labels: &[String],
    item_count: usize,
    active_idx: usize,
    has_label: bool,
    is_vertical: bool,
    outside: bool,
    trigger: CarouselTrigger,
    loop_carousel: bool,
    hover_anim: Anim,
    theme: &ElTheme,
    cx: &UiCtx,
    store: ep_primitives::store::WidgetStore,
    scope: String,
    is_controlled: bool,
    on_change: Option<CarouselChangeFn>,
) -> El {
    let locale = cx.locale();
    let rest_op = if outside { 0.24 } else { 0.48 };
    let hover_op = if outside { 0.64 } else { 0.72 };
    let bar_bg = if outside {
        theme.border_color_hover
    } else {
        theme.color_white
    };

    let mut nodes = Vec::with_capacity(item_count);
    for idx in 0..item_count {
        let is_active = idx == active_idx;
        let label_text = labels.get(idx).map(String::as_str).unwrap_or("");
        let ind_key = format!("{root_key}/indicator/{idx}");

        let mut bar = el()
            .key(format!("{root_key}/indicator-bar/{idx}"))
            .fill(bar_bg);
        if has_label {
            let fg = if outside {
                theme.text_color_primary
            } else {
                theme.color_black
            };
            bar = bar
                .px(18.0)
                .py(2.0)
                .center()
                .child(text(label_text.to_owned()).font(theme.font_extra_small()).color(fg));
        } else if is_vertical {
            bar = bar.size(CAROUSEL_INDICATOR_HEIGHT, CAROUSEL_INDICATOR_WIDTH * 0.5);
        } else {
            bar = bar.size(CAROUSEL_INDICATOR_WIDTH, CAROUSEL_INDICATOR_HEIGHT);
        }

        if is_active {
            bar = bar.opacity(1.0);
        } else {
            bar = bar
                .group_opacity(rest_op, hover_op)
                .group_motion(hover_anim, hover_anim);
        }

        let mut item = el()
            .key(ind_key)
            .role("button")
            .label(locale.carousel.format_indicator(idx + 1))
            .a11y_selected(is_active)
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .keyboard_focus_only()
            .center()
            .child(bar);

        if has_label {
            item = item.px(4.0).py(6.0);
        } else if is_vertical {
            item = item.px(CAROUSEL_INDICATOR_PAD_Y).py(CAROUSEL_INDICATOR_PAD_X);
        } else {
            item = item.px(CAROUSEL_INDICATOR_PAD_X).py(CAROUSEL_INDICATOR_PAD_Y);
        }

        // Click always switches.
        {
            let p_store = store.clone();
            let p_scope = scope.clone();
            let p_root = root_key.to_owned();
            let p_cb = on_change.clone();
            let p_motion = theme.motion;
            item = item.on_press(TxHandler::from_erased(move |s, tx| {
                commit_switch(
                    &p_store,
                    &p_scope,
                    &p_root,
                    idx,
                    active_idx,
                    is_controlled,
                    p_motion,
                    p_cb.as_ref(),
                    s,
                    tx,
                );
            }));
        }

        // Hover trigger switches on pointer enter.
        if trigger == CarouselTrigger::Hover {
            let h_store = store.clone();
            let h_scope = scope.clone();
            let h_root = root_key.to_owned();
            let h_cb = on_change.clone();
            let h_motion = theme.motion;
            item = item.on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                if inside && idx != active_idx {
                    commit_switch(
                        &h_store,
                        &h_scope,
                        &h_root,
                        idx,
                        active_idx,
                        is_controlled,
                        h_motion,
                        h_cb.as_ref(),
                        s,
                        tx,
                    );
                } else {
                    tx.live_only();
                }
            }));
        }

        // Keyboard navigation on focused indicators.
        {
            let k_store = store.clone();
            let k_scope = scope.clone();
            let k_root = root_key.to_owned();
            let k_cb = on_change.clone();
            let k_motion = theme.motion;
            item = item.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                let target_opt = match (&ev.key, is_vertical) {
                    (Key::Left, false) | (Key::Up, true) => {
                        resolve_target_index(active_idx as isize - 1, item_count, loop_carousel)
                    }
                    (Key::Right, false) | (Key::Down, true) => {
                        resolve_target_index(active_idx as isize + 1, item_count, loop_carousel)
                    }
                    (Key::Home, _) => Some(0),
                    (Key::End, _) => Some(item_count - 1),
                    _ => return false,
                };
                if let Some(target_idx) = target_opt {
                    tx.focus(&format!("{k_root}/indicator/{target_idx}"), false);
                    commit_switch(
                        &k_store,
                        &k_scope,
                        &k_root,
                        target_idx,
                        active_idx,
                        is_controlled,
                        k_motion,
                        k_cb.as_ref(),
                        s,
                        tx,
                    );
                }
                true
            }));
        }

        nodes.push(item);
    }

    let list = if is_vertical {
        col().center().children(nodes)
    } else {
        row().center().children(nodes)
    };

    if outside {
        if is_vertical {
            list.key(format!("{root_key}/indicators")).paint_order(11)
        } else {
            row()
                .key(format!("{root_key}/indicators"))
                .w_full()
                .center()
                .paint_order(11)
                .child(list)
        }
    } else if is_vertical {
        el().key(format!("{root_key}/indicators"))
            .pin(None, Some(0.0), Some(0.0), Some(0.0))
            .center()
            .paint_order(11)
            .child(list)
    } else {
        el().key(format!("{root_key}/indicators"))
            .pin(Some(0.0), None, Some(0.0), Some(0.0))
            .center()
            .paint_order(11)
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use rune::el;

    use super::*;

    fn sample_slides(count: usize) -> Vec<CarouselItem> {
        (0..count)
            .map(|i| CarouselItem::new(format!("Slide {}", i + 1)))
            .collect()
    }

    #[test]
    fn target_process_and_card_translate_match_element_plus() {
        assert_eq!(resolve_target_index(-1, 4, true), Some(3));
        assert_eq!(resolve_target_index(4, 4, true), Some(0));
        assert_eq!(resolve_target_index(-1, 4, false), Some(0));
        assert_eq!(resolve_target_index(4, 4, false), Some(3));
        assert_eq!(resolve_target_index(2, 0, true), None);

        // process_carousel_index wraparound for length = 4
        assert_eq!(process_carousel_index(3, 0, 4), -1);
        assert_eq!(process_carousel_index(0, 3, 4), 4);
        assert_eq!(process_carousel_index(0, 2, 4), 5);
        assert_eq!(process_carousel_index(3, 1, 4), -2);
        assert_eq!(process_carousel_index(1, 0, 4), 1);

        // calc_card_translate exact Element Plus formula (width = 800, scale = 0.83)
        let active_x = calc_card_translate(1, 1, 800.0, 0.83, true);
        let left_x = calc_card_translate(0, 1, 800.0, 0.83, true);
        let right_x = calc_card_translate(2, 1, 800.0, 0.83, true);
        let far_left_x = calc_card_translate(-1, 1, 800.0, 0.83, false);
        let far_right_x = calc_card_translate(3, 1, 800.0, 0.83, false);
        assert!((active_x - 200.0).abs() < 1e-3);
        assert!((left_x - (-34.0)).abs() < 1e-3);
        assert!((right_x - 434.0).abs() < 1e-3);
        assert!((far_left_x - (-366.0)).abs() < 1e-3);
        assert!((far_right_x - 766.0).abs() < 1e-3);
    }

    #[test]
    fn uncontrolled_arrows_and_indicators_switch_and_settle_idle() {
        #[derive(Default)]
        struct State {
            changes: Vec<(usize, usize)>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Carousel::new()
                    .key("c-basic")
                    .height(150.0)
                    .arrow(CarouselArrow::Always)
                    .trigger(CarouselTrigger::Click)
                    .autoplay(false)
                    .items(sample_slides(4))
                    .on_change(|s: &mut State, cur, prev| s.changes.push((cur, prev)))
                    .build(cx)
            },
            (600.0, 220.0),
        );
        h.enable_key_warnings();
        h.pump_until_idle(1.0 / 60.0, 10);
        h.assert_no_duplicate_keys();
        assert!(!h.animating(), "carousel with autoplay=false must idle at 0 FPS");

        h.click_key("c-basic/arrow-right");
        h.assert_no_sticky_mouse_focus();
        assert_eq!(h.state().changes, vec![(1, 0)]);

        h.click_key("c-basic/indicator/3");
        assert_eq!(h.state().changes, vec![(1, 0), (3, 1)]);

        // Looping right from index 3 wraps to 0.
        h.click_key("c-basic/arrow-right");
        assert_eq!(h.state().changes, vec![(1, 0), (3, 1), (0, 3)]);

        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.animating(), "carousel must settle back to 0 FPS idle");
    }

    #[test]
    fn non_loop_and_vertical_hide_expected_arrows() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        Carousel::new()
                            .key("c-noloop")
                            .height(120.0)
                            .arrow(CarouselArrow::Always)
                            .loop_carousel(false)
                            .autoplay(false)
                            .items(sample_slides(3))
                            .build(cx),
                    )
                    .child(
                        Carousel::new()
                            .key("c-vert")
                            .height(120.0)
                            .direction(CarouselDirection::Vertical)
                            .arrow(CarouselArrow::Always)
                            .indicator_position(CarouselIndicatorPosition::Outside)
                            .autoplay(false)
                            .items(sample_slides(3))
                            .build(cx),
                    )
            },
            (600.0, 320.0),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let els = h.elements();
        assert!(els.iter().all(|e| e.key.as_deref() != Some("c-noloop/arrow-left")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("c-noloop/arrow-right")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("c-vert/arrow-left")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("c-vert/arrow-right")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("c-vert/indicators")));
    }

    #[test]
    fn card_mode_click_activates_neighbor_and_reduced_motion_snaps() {
        #[derive(Default)]
        struct State {
            changes: Vec<(usize, usize)>,
        }
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        let mut h = RuneTestHarness::with_config(
            State::default(),
            |_, cx| {
                Carousel::new()
                    .key("c-card")
                    .height(200.0)
                    .carousel_type(CarouselType::Card)
                    .autoplay(false)
                    .items(sample_slides(5))
                    .on_change(|s: &mut State, cur, prev| s.changes.push((cur, prev)))
                    .build(cx)
            },
            (800.0, 260.0),
            cfg,
            ElLocale::en_us(),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        h.assert_no_duplicate_keys();

        h.click_key("c-card/item/1");
        assert_eq!(h.state().changes, vec![(1, 0)]);
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating(), "reduced motion must snap instantly");
    }

    #[test]
    fn auto_height_and_controlled_index_track_active_slide() {
        struct State {
            active: usize,
        }
        let mut h = RuneTestHarness::new(
            State { active: 0 },
            |s, cx| {
                Carousel::new()
                    .key("c-auto")
                    .height_auto()
                    .active_index(s.active)
                    .indicator_position(CarouselIndicatorPosition::None)
                    .arrow(CarouselArrow::Never)
                    .autoplay(false)
                    .item(CarouselItem::new(el().h(100.0)).height(100.0))
                    .item(CarouselItem::new(el().h(200.0)).height(200.0))
                    .build(cx)
            },
            (500.0, 320.0),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let h0 = h.presented("c-auto/container").expect("container").0[3];
        assert!((h0 - 100.0).abs() < 1.5, "expected height 100, got {h0}");

        h.update_state(|s, tx| {
            s.active = 1;
            tx.instant();
        });
        // `tx.instant()` leaves `animating() == false`, so step once to rebuild the view.
        h.step(1.0 / 60.0);
        h.pump_until_idle(1.0 / 60.0, 60);
        let h1 = h.presented("c-auto/container").expect("container").0[3];
        assert!((h1 - 200.0).abs() < 1.5, "expected height 200, got {h1}");
    }
}
