//! Element Plus `2.14.10` `InfiniteScroll` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/infinite-scroll/src/index.ts` and
//! `.ref/element-plus/docs/examples/infinite-scroll/*.vue` while building directly on
//! [`crate::basic::scrollbar::Scrollbar`] (zero-rebuild `OverlayScrollbar` primitive, `0 FPS` idle).
//!
//! Upstream note: Element Plus `2.14.10` marks `v-infinite-scroll` deprecated in favor of
//! `<el-scrollbar>` infinite scroll; this widget preserves full `distance`, `delay_ms`,
//! `disabled`, `immediate`, `height`, and `on_load` semantics over [`Scrollbar`].

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use rune::time::Instant;
use rune::{Color, El, ScrollPos, StateAccess, Tx, col, el};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::PartModifiers;
use ep_tokens::theme::ElTheme;

use crate::basic::scrollbar::{
    DEFAULT_MASK_SIZE, Scrollbar, ScrollbarHandle, ScrollbarMask, ScrollbarPart,
};

/// Default scroll throttle delay in milliseconds (`DEFAULT_DELAY = 200`).
pub const DEFAULT_DELAY_MS: u64 = 200;

/// Default bottom trigger distance in logical points (`DEFAULT_DISTANCE = 0`).
pub const DEFAULT_DISTANCE: f32 = 0.0;

/// Default immediate fill-check setting (`immediate: true`).
pub const DEFAULT_IMMEDIATE: bool = true;

/// Type-erased load callback invoked when the container needs more items.
pub type InfiniteScrollLoadFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;

/// Semantic sub-parts of [`InfiniteScroll`] customizable via [`PartModifiers<InfiniteScrollPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InfiniteScrollPart {
    Root,
    Content,
    Status,
}

#[inline]
fn sanitize_distance(distance: f32) -> f32 {
    if distance.is_finite() {
        distance.max(0.0)
    } else {
        DEFAULT_DISTANCE
    }
}

#[inline]
fn quantize_pt(v: f32) -> i32 {
    (v.max(0.0) * 2.0).round() as i32
}

/// Persistent per-instance runtime state stored in [`ep_primitives::store::WidgetStore`]
/// (zero `thread_local!`).
#[derive(Clone)]
struct InfiniteScrollRuntimeState {
    inner: Rc<InfiniteScrollRuntimeInner>,
}

struct InfiniteScrollRuntimeInner {
    initialized: Cell<bool>,
    last_scroll_top: Cell<f32>,
    last_max_y: Cell<f32>,
    immediate_enabled: Cell<bool>,
    immediate_done: Cell<bool>,
    /// Last `(content_h_q, viewport_h_q)` pair for which `immediate` fired `on_load`,
    /// avoiding duplicate fires on the same layout pass while re-checking on content/viewport growth.
    last_immediate_sig: Cell<Option<(i32, i32)>>,
    last_view_h: Cell<f32>,
    last_view_h_seen: Cell<bool>,
    last_load_at: Cell<Option<Instant>>,
    disabled: Cell<bool>,
    prev_disabled: Cell<bool>,
    distance: Cell<f32>,
    delay_ms: Cell<u64>,
    recheck_gen: Cell<u64>,
    /// Latch cleared once `max_y` grows after a load or the user scrolls back outside `distance`.
    awaiting_growth_or_exit: Cell<bool>,
}

impl Default for InfiniteScrollRuntimeState {
    fn default() -> Self {
        Self {
            inner: Rc::new(InfiniteScrollRuntimeInner {
                initialized: Cell::new(false),
                last_scroll_top: Cell::new(0.0),
                last_max_y: Cell::new(0.0),
                immediate_enabled: Cell::new(DEFAULT_IMMEDIATE),
                immediate_done: Cell::new(false),
                last_immediate_sig: Cell::new(None),
                last_view_h: Cell::new(0.0),
                last_view_h_seen: Cell::new(false),
                last_load_at: Cell::new(None),
                disabled: Cell::new(false),
                prev_disabled: Cell::new(false),
                distance: Cell::new(DEFAULT_DISTANCE),
                delay_ms: Cell::new(DEFAULT_DELAY_MS),
                recheck_gen: Cell::new(0),
                awaiting_growth_or_exit: Cell::new(false),
            }),
        }
    }
}

impl InfiniteScrollRuntimeInner {
    fn sync_props(&self, distance: f32, delay_ms: u64, disabled: bool, immediate: bool) {
        self.distance.set(distance);
        self.delay_ms.set(delay_ms);
        self.immediate_enabled.set(immediate);
        let was_disabled = self.prev_disabled.replace(disabled);
        self.disabled.set(disabled);
        if was_disabled && !disabled && immediate && !self.immediate_done.get() {
            self.last_immediate_sig.set(None);
            self.recheck_gen.set(self.recheck_gen.get().wrapping_add(1));
        }
    }

    #[inline]
    fn immediate_active(&self) -> bool {
        self.immediate_enabled.get() && !self.immediate_done.get()
    }

    /// Evaluates Element Plus `checkFull`: fires `on_load` while content does not yet overflow
    /// the viewport (`max_y <= 0.5`), and latches `immediate_done = true` once overflowing.
    fn should_trigger_immediate(&self, pos: ScrollPos) -> bool {
        if !self.immediate_active() {
            return false;
        }
        let viewport_h = pos.viewport[1];
        if viewport_h <= 0.0 {
            return false;
        }
        let view_h = if self.last_view_h_seen.get() {
            self.last_view_h.get()
        } else {
            viewport_h + pos.max[1]
        };
        let effective_max = pos.max[1].max((view_h - viewport_h).max(0.0));
        if effective_max > 0.5 {
            self.immediate_done.set(true);
            return false;
        }
        if self.disabled.get() {
            return false;
        }
        let sig = (quantize_pt(view_h), quantize_pt(viewport_h));
        if self.last_immediate_sig.get() == Some(sig) {
            return false;
        }
        self.last_immediate_sig.set(Some(sig));
        true
    }

    /// Evaluates Element Plus `handleScroll` with downward-only gating, `distance` re-arming
    /// on content growth (fixing the sticky latch in `Scrollbar::on_end_reached`), and `delay_ms`.
    fn should_trigger_scroll(&self, pos: ScrollPos) -> bool {
        let scroll_top = pos.offset[1];
        let max_y = pos.max[1];
        let viewport_h = pos.viewport[1];

        let prev_init = self.initialized.replace(true);
        let prev_top = self.last_scroll_top.replace(scroll_top);
        let prev_max = self.last_max_y.replace(max_y);
        let delta = if prev_init { scroll_top - prev_top } else { 0.0 };

        if max_y > prev_max + 0.5 {
            self.awaiting_growth_or_exit.set(false);
        }

        if self.immediate_active() {
            return false;
        }
        if self.disabled.get() || viewport_h <= 0.0 || max_y <= 0.5 {
            return false;
        }

        let d = self.distance.get().max(0.0);
        let within_distance = (max_y - scroll_top) <= d + 0.5;
        if !within_distance {
            self.awaiting_growth_or_exit.set(false);
            return false;
        }

        // Element Plus: only trigger while scrolling downward (`if (delta < 0) return`).
        if delta < -0.1 {
            return false;
        }
        // Do not spuriously fire on initial mount tick when resting at scrollTop == 0.
        if !prev_init && scroll_top <= 0.5 {
            return false;
        }
        if self.awaiting_growth_or_exit.get() {
            return false;
        }

        let delay_ms = self.delay_ms.get();
        if delay_ms > 0 {
            let now = rune::time::now();
            if let Some(last) = self.last_load_at.get() {
                if last.elapsed() < Duration::from_millis(delay_ms) {
                    return false;
                }
            }
            self.last_load_at.set(Some(now));
        }

        self.awaiting_growth_or_exit.set(true);
        true
    }
}

/// Element Plus `2.14.10` `InfiniteScroll` builder (`v-infinite-scroll` container).
pub struct InfiniteScroll {
    key: String,
    viewport_key: String,
    distance: f32,
    delay_ms: u64,
    disabled: bool,
    immediate: bool,
    height: Option<f32>,
    max_height: Option<f32>,
    always: bool,
    native: bool,
    mask: ScrollbarMask,
    mask_size: f32,
    mask_color: Option<Color>,
    scroll_to_y: Option<f32>,
    role: Option<&'static str>,
    aria_label: Option<String>,
    on_load: Option<InfiniteScrollLoadFn>,
    children: Vec<El>,
    footer: Option<El>,
    parts: PartModifiers<InfiniteScrollPart>,
}

impl InfiniteScroll {
    /// Creates an [`InfiniteScroll`] container keyed `key` with Element Plus `2.14.10` defaults
    /// (`distance = 0.0`, `delay_ms = 200`, `disabled = false`, `immediate = true`).
    pub fn new(key: impl Into<String>) -> Self {
        let key = key.into();
        let viewport_key = Scrollbar::default_viewport_key(&key);
        Self {
            key,
            viewport_key,
            distance: DEFAULT_DISTANCE,
            delay_ms: DEFAULT_DELAY_MS,
            disabled: false,
            immediate: DEFAULT_IMMEDIATE,
            height: None,
            max_height: None,
            always: false,
            native: false,
            mask: ScrollbarMask::None,
            mask_size: DEFAULT_MASK_SIZE,
            mask_color: None,
            scroll_to_y: None,
            role: None,
            aria_label: None,
            on_load: None,
            children: Vec::new(),
            footer: None,
            parts: PartModifiers::new(),
        }
    }

    /// Returns a [`ScrollbarHandle`] bound to the underlying [`Scrollbar`] viewport.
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

    /// Sets the bottom trigger distance in logical points (`infinite-scroll-distance`, default `0.0`).
    pub fn distance(mut self, distance: f32) -> Self {
        self.distance = sanitize_distance(distance);
        self
    }

    /// Returns the configured bottom trigger distance.
    #[inline]
    pub fn configured_distance(&self) -> f32 {
        self.distance
    }

    /// Sets the scroll-trigger throttle delay in milliseconds (`infinite-scroll-delay`, default `200`).
    /// Pass `0` to disable throttling.
    pub fn delay_ms(mut self, delay_ms: u64) -> Self {
        self.delay_ms = delay_ms;
        self
    }

    /// Returns the configured throttle delay in milliseconds.
    #[inline]
    pub fn configured_delay_ms(&self) -> u64 {
        self.delay_ms
    }

    /// Disables both immediate fill checks and scroll-bottom loading (`infinite-scroll-disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Returns whether loading is disabled.
    #[inline]
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Controls whether `on_load` executes immediately when initial content does not fill the
    /// container (`infinite-scroll-immediate`, default `true`).
    pub fn immediate(mut self, immediate: bool) -> Self {
        self.immediate = immediate;
        self
    }

    /// Returns whether immediate fill checking is enabled.
    #[inline]
    pub fn is_immediate(&self) -> bool {
        self.immediate
    }

    /// Sets a fixed container height in logical points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(if height.is_finite() {
            height.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Sets a maximum container height in logical points.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(if max_height.is_finite() {
            max_height.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Keeps overlay scrollbars visible whenever content overflows.
    pub fn always(mut self, always: bool) -> Self {
        self.always = always;
        self
    }

    /// Suppresses custom overlay scrollbar tracks (`ScrollBarVisibility::Never`).
    pub fn native(mut self, native: bool) -> Self {
        self.native = native;
        self
    }

    /// Configures edge fade gradient masks forwarded to [`Scrollbar`].
    pub fn mask(mut self, mask: impl Into<ScrollbarMask>) -> Self {
        self.mask = mask.into();
        self
    }

    /// Overrides edge fade mask thickness in logical points (`default = 40.0`).
    pub fn mask_size(mut self, size: f32) -> Self {
        self.mask_size = if size.is_finite() {
            size.max(0.0)
        } else {
            DEFAULT_MASK_SIZE
        };
        self
    }

    /// Overrides the edge fade mask opaque color.
    pub fn mask_color(mut self, color: Color) -> Self {
        self.mask_color = Some(color);
        self
    }

    /// Declaratively scrolls the vertical axis when this value changes (one-shot per value).
    pub fn scroll_to_y(mut self, y: f32) -> Self {
        self.scroll_to_y = Some(y);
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

    /// Registers a typed load callback receiving `&mut S` and `&mut Tx`.
    pub fn on_load<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &mut Tx) + 'static,
    ) -> Self {
        self.on_load = Some(Rc::new(move |s, tx| {
            f(s.downcast::<S>(), tx);
        }));
        self
    }

    /// Registers a state-erased load callback receiving `&mut Tx`.
    pub fn on_load_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_load = Some(Rc::new(move |_, tx| {
            f(tx);
        }));
        self
    }

    /// Appends a child element inside the scrollable list.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements inside the scrollable list.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Sets an optional footer/status element rendered below list content (e.g. `Loading...` / `No more`).
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Registers a semantic part modifier targeting `part`.
    pub fn map_part(
        mut self,
        part: InfiniteScrollPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the interactive Element Plus `InfiniteScroll` element tree over [`Scrollbar`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let state_store_key = format!("{}/inf-state", self.key);
        let rt_state = cx
            .store()
            .get_or_insert_with::<InfiniteScrollRuntimeState>(
                cx.scope(),
                &state_store_key,
                InfiniteScrollRuntimeState::default,
            )
            .inner;
        rt_state.sync_props(self.distance, self.delay_ms, self.disabled, self.immediate);

        let content_el = self.parts.apply_part(
            InfiniteScrollPart::Content,
            col()
                .key(format!("{}/content", self.key))
                .w_full()
                .min_w(0.0)
                .children(self.children),
            theme,
        );

        let status_el = self
            .footer
            .map(|f| self.parts.apply_part(InfiniteScrollPart::Status, f, theme));

        let mut sb = Scrollbar::new(self.key.clone())
            .with_scroll_offset_key(self.viewport_key.clone())
            .always(self.always)
            .native(self.native)
            .mask(self.mask)
            .mask_size(self.mask_size);
        if let Some(h) = self.height {
            sb = sb.height(h);
        }
        if let Some(mh) = self.max_height {
            sb = sb.max_height(mh);
        }
        if let Some(mc) = self.mask_color {
            sb = sb.mask_color(mc);
        }
        if let Some(sy) = self.scroll_to_y {
            sb = sb.scroll_to_y(sy);
        }
        if let Some(role) = self.role {
            sb = sb.role(role);
        }
        if let Some(label) = self.aria_label {
            sb = sb.aria_label(label);
        }

        sb = sb.child(content_el);
        if let Some(st_el) = status_el {
            sb = sb.child(st_el);
        }

        if let Some(on_load) = self.on_load {
            let vp_for_wrap = self.viewport_key.clone();
            let st_scroll = Rc::clone(&rt_state);
            let cb_scroll = Rc::clone(&on_load);
            let st_wrap_layout = Rc::clone(&rt_state);
            let cb_wrap_layout = Rc::clone(&on_load);

            sb = sb.map_part(ScrollbarPart::Wrap, move |wrap_el, _| {
                let st_s = Rc::clone(&st_scroll);
                let cb_s = Rc::clone(&cb_scroll);
                let st_l = Rc::clone(&st_wrap_layout);
                let cb_l = Rc::clone(&cb_wrap_layout);
                let vp = vp_for_wrap.clone();
                wrap_el
                    .chain_scroll_offset_handler(move |s: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
                        let fire_imm = st_s.should_trigger_immediate(pos);
                        let fire_scr = !fire_imm && st_s.should_trigger_scroll(pos);
                        if fire_imm || fire_scr {
                            cb_s(s, tx);
                        } else {
                            tx.live_only();
                        }
                    })
                    .on_layout_any(move |_rect: [f32; 4], tx: &mut Tx| {
                        tx.live_only();
                        if !st_l.immediate_active() {
                            return;
                        }
                        let st_r = Rc::clone(&st_l);
                        let cb_r = Rc::clone(&cb_l);
                        tx.read_scroll_offset_erased(
                            vp.clone(),
                            move |s: StateAccess<'_>, pos: Option<ScrollPos>, inner_tx: &mut Tx| {
                                if let Some(p) = pos {
                                    if st_r.should_trigger_immediate(p) {
                                        cb_r(s, inner_tx);
                                        return;
                                    }
                                }
                                inner_tx.live_only();
                            },
                        );
                    })
            });

            let vp_for_view = self.viewport_key.clone();
            let st_view = Rc::clone(&rt_state);
            let cb_view = Rc::clone(&on_load);
            sb = sb.map_part(ScrollbarPart::View, move |view_el, _| {
                let st_v = Rc::clone(&st_view);
                let cb_v = Rc::clone(&cb_view);
                let vp = vp_for_view.clone();
                view_el.on_layout_any(move |rect: [f32; 4], tx: &mut Tx| {
                    tx.live_only();
                    st_v.last_view_h.set(rect[3].max(0.0));
                    st_v.last_view_h_seen.set(true);
                    if !st_v.immediate_active() {
                        return;
                    }
                    let st_r = Rc::clone(&st_v);
                    let cb_r = Rc::clone(&cb_v);
                    tx.read_scroll_offset_erased(
                        vp.clone(),
                        move |s: StateAccess<'_>, pos: Option<ScrollPos>, inner_tx: &mut Tx| {
                            if let Some(p) = pos {
                                if st_r.should_trigger_immediate(p) {
                                    cb_r(s, inner_tx);
                                    return;
                                }
                            }
                            inner_tx.live_only();
                        },
                    );
                })
            });

            // Re-run immediate fill check whenever `disabled` transitions `true -> false`
            // without requiring a layout resize on the viewport.
            if self.immediate {
                let recheck_gen = rt_state.recheck_gen.get();
                let key_root = self.key.clone();
                let vp_recheck = self.viewport_key.clone();
                let st_recheck = Rc::clone(&rt_state);
                let cb_recheck = Rc::clone(&on_load);
                sb = sb.map_part(ScrollbarPart::Root, move |root_el, _| {
                    let st_l = Rc::clone(&st_recheck);
                    let cb_l = Rc::clone(&cb_recheck);
                    let vp = vp_recheck.clone();
                    root_el.child(
                        el().key(format!("{key_root}/recheck-{recheck_gen}"))
                            .pin(Some(0.0), Some(0.0), None, None)
                            .size(1.0, 1.0)
                            .opacity(0.0)
                            .inert()
                            .a11y_hidden()
                            .on_layout_any(move |_, tx: &mut Tx| {
                                tx.live_only();
                                if !st_l.immediate_active() {
                                    return;
                                }
                                let st_r = Rc::clone(&st_l);
                                let cb_r = Rc::clone(&cb_l);
                                tx.read_scroll_offset_erased(
                                    vp.clone(),
                                    move |s: StateAccess<'_>,
                                          pos: Option<ScrollPos>,
                                          inner_tx: &mut Tx| {
                                        if let Some(p) = pos {
                                            if st_r.should_trigger_immediate(p) {
                                                cb_r(s, inner_tx);
                                                return;
                                            }
                                        }
                                        inner_tx.live_only();
                                    },
                                );
                            }),
                    )
                });
            }
        }

        let root = sb.build(cx);
        self.parts.apply_part(InfiniteScrollPart::Root, root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::el;

    use ep_primitives::testing::RuneTestHarness;

    use super::*;

    const ITEM_H: f32 = 100.0;
    const CONTAINER_H: f32 = 200.0;

    fn build_items(count: usize) -> Vec<El> {
        (1..=count)
            .map(|i| el().key(format!("item-{i}")).w_full().h(ITEM_H).shrink_by(0.0))
            .collect()
    }

    #[test]
    fn immediate_fill_loads_until_overflow_then_settles_idle() {
        #[derive(Default)]
        struct St {
            count: usize,
            loads: usize,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |s, cx| {
                InfiniteScroll::new("inf-imm")
                    .height(CONTAINER_H)
                    .always(true)
                    .delay_ms(0)
                    .on_load(|st: &mut St, _| {
                        st.count += 1;
                        st.loads += 1;
                    })
                    .children(build_items(s.count))
                    .build(cx)
            },
            (320.0, 260.0),
        );
        h.pump_frames(10, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        // 200px container with 100px items fills past overflow at count == 3 (300px > 200px).
        assert_eq!(h.state().count, 3);
        assert_eq!(h.state().loads, 3);
        assert!(
            h.next_wake().is_none(),
            "infinite scroll must settle to 0-FPS idle once filled"
        );
    }

    #[test]
    fn immediate_false_waits_for_scroll_down_and_ignores_scroll_up() {
        struct St {
            count: usize,
            target_y: f32,
        }

        let mut h = RuneTestHarness::new(
            St {
                count: 3,
                target_y: 0.0,
            },
            |s, cx| {
                col().w_full().child(
                    InfiniteScroll::new("inf-manual")
                        .height(CONTAINER_H)
                        .always(true)
                        .immediate(false)
                        .delay_ms(0)
                        .scroll_to_y(s.target_y)
                        .on_load(|st: &mut St, _| {
                            st.count += 1;
                        })
                        .children(build_items(s.count))
                        .build(cx),
                )
            },
            (320.0, 260.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 3);

        // Scroll short of bottom (max_y == 100): must not trigger.
        h.state_mut().target_y = 95.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 3);

        // Scroll to bottom (max_y == 100): triggers load (+1 -> 4 items, new max_y == 200).
        h.state_mut().target_y = 100.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 4);

        // Scroll back up: must not trigger.
        h.state_mut().target_y = 0.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 4);
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn custom_distance_triggers_early_and_rearms_after_growth() {
        struct St {
            count: usize,
            target_y: f32,
        }

        let mut h = RuneTestHarness::new(
            St {
                count: 3,
                target_y: 0.0,
            },
            |s, cx| {
                InfiniteScroll::new("inf-dist")
                    .height(CONTAINER_H)
                    .always(true)
                    .immediate(false)
                    .distance(20.0)
                    .delay_ms(0)
                    .scroll_to_y(s.target_y)
                    .on_load(|st: &mut St, _| {
                        st.count += 1;
                    })
                    .children(build_items(s.count))
                    .build(cx)
            },
            (320.0, 260.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 3);

        // First trigger within 20px of max_y == 100.
        h.state_mut().target_y = 85.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 4);

        // Content grew to 400px (max_y == 200). Scroll within 20px again (no scroll-to-top needed).
        h.state_mut().target_y = 185.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(
            h.state().count,
            5,
            "distance latch must re-arm after content grows"
        );
    }

    #[test]
    fn disabled_blocks_immediate_and_scroll_then_resumes() {
        struct St {
            count: usize,
            disabled: bool,
            target_y: f32,
        }

        let mut h = RuneTestHarness::new(
            St {
                count: 0,
                disabled: true,
                target_y: 0.0,
            },
            |s, cx| {
                InfiniteScroll::new("inf-dis")
                    .height(CONTAINER_H)
                    .always(true)
                    .disabled(s.disabled)
                    .delay_ms(0)
                    .scroll_to_y(s.target_y)
                    .on_load(|st: &mut St, _| {
                        st.count += 1;
                    })
                    .children(build_items(s.count))
                    .build(cx)
            },
            (320.0, 260.0),
        );
        h.pump_frames(5, 1.0 / 60.0);
        assert_eq!(h.state().count, 0, "disabled must block immediate load");

        // Enabling resumes immediate fill up to overflow (count == 3).
        h.state_mut().disabled = false;
        h.pump_frames(10, 1.0 / 60.0);
        assert_eq!(h.state().count, 3);

        // Disabling again blocks scroll-bottom loading.
        h.state_mut().disabled = true;
        h.state_mut().target_y = 100.0;
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().count, 3);
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn immediate_false_with_short_content_stays_empty() {
        #[derive(Default)]
        struct St {
            count: usize,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |s, cx| {
                InfiniteScroll::new("inf-no-imm")
                    .height(CONTAINER_H)
                    .always(true)
                    .immediate(false)
                    .delay_ms(0)
                    .on_load(|st: &mut St, _| {
                        st.count += 1;
                    })
                    .children(build_items(s.count))
                    .build(cx)
            },
            (320.0, 260.0),
        );
        h.pump_frames(6, 1.0 / 60.0);
        assert_eq!(h.state().count, 0);
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn reuses_overlay_scrollbar_and_sanitizes_builder_metadata() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    InfiniteScroll::new("inf-sb")
                        .height(180.0)
                        .always(true)
                        .distance(-12.0)
                        .delay_ms(150)
                        .footer(el().key("inf-footer").h(32.0))
                        .children(build_items(6))
                        .build(cx),
                )
            },
            (320.0, 260.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        let els = h.elements();
        let root = els
            .iter()
            .find(|e| e.key.as_deref() == Some("inf-sb"))
            .expect("root mounted");
        assert!((root.rect[3] - 180.0).abs() < 0.5);
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("inf-sb/v-scrollbar")),
            "must reuse Scrollbar / OverlayScrollbar vertical track"
        );
        assert!(els.iter().any(|e| e.key.as_deref() == Some("inf-footer")));
        assert!(h.next_wake().is_none());

        let meta = InfiniteScroll::new("meta")
            .distance(f32::NAN)
            .delay_ms(0)
            .disabled(true)
            .immediate(false);
        assert_eq!(meta.configured_distance(), 0.0);
        assert_eq!(meta.configured_delay_ms(), 0);
        assert!(meta.is_disabled());
        assert!(!meta.is_immediate());
        assert_eq!(meta.scroll_offset_key(), "meta/wrap");
        assert_eq!(meta.handle().scroll_offset_key(), "meta/wrap");
    }
}
