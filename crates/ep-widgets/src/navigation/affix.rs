//! Element Plus `2.14.10` `Affix` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/affix/src/{affix.ts,affix.vue}` and
//! `.ref/element-plus/packages/theme-chalk/src/affix.scss` on top of Rune's native paint-pass
//! [`El::sticky_top`] / [`El::sticky_bottom`] positioning:
//! - Zero-lag sticky tracking computed inside Rune's paint pass (no view rebuilds while stuck or
//!   scrolling, strictly `0 FPS` idle).
//! - Direct placement of `sticky_top` / `sticky_bottom` on the returned root element so its
//!   enclosing parent container naturally bounds and pushes the affixed element out of view
//!   (matching Element Plus `target` container push-out behavior).
//! - Instance-isolated `fixed` state persisted in [`WidgetStore`] (zero `thread_local!`), with
//!   edge-triggered `on_change` / `on_change_any` and optional `on_scroll` / `on_scroll_any`
//!   callbacks observing Rune's exact `ElementInfo::stuck_xy` and clipped `ElementInfo::visible`.
//! - Rune lifts sticky elements above later siblings automatically in paint and hit order;
//!   [`Affix::z_index`] is preserved for API parity (`DEFAULT_AFFIX_Z_INDEX = 100`).

use std::cell::Cell;
use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::store::WidgetStore;
use rune::{El, ElementInfo, ScrollPos, StateAccess, Tx, col};

/// Default offset distance from the viewport edge in logical points (`affixProps.offset`).
pub const DEFAULT_AFFIX_OFFSET: f32 = 0.0;

/// Default z-index preserved for Element Plus API parity (`affixProps.zIndex`).
pub const DEFAULT_AFFIX_Z_INDEX: i32 = 100;

/// Edge to which [`Affix`] anchors inside its scroll viewport (`affixProps.position`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AffixPosition {
    /// Fix the element `offset` logical points below the top edge of the scroll viewport.
    #[default]
    Top,
    /// Fix the element `offset` logical points above the bottom edge of the scroll viewport.
    Bottom,
}

/// Payload delivered to [`Affix::on_scroll`] / [`Affix::on_scroll_any`] handlers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AffixScrollEvent {
    /// Vertical scroll offset of `target_scroll_key` (or `0.0` when unset).
    pub scroll_top: f32,
    /// Whether the affix element is currently fixed against its viewport edge.
    pub fixed: bool,
}

/// Type-erased `change` event handler matching Element Plus `affixEmits.change`.
pub type AffixChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Type-erased `scroll` event handler matching Element Plus `affixEmits.scroll`.
pub type AffixScrollFn = Rc<dyn Fn(StateAccess<'_>, AffixScrollEvent, &mut Tx)>;

/// Persistent per-instance runtime state stored in [`WidgetStore`] (zero `thread_local!`).
#[derive(Clone)]
struct AffixRuntimeState {
    inner: Rc<AffixRuntimeInner>,
}

struct AffixRuntimeInner {
    fixed: Cell<bool>,
    last_scroll_top: Cell<f32>,
    last_emitted_scroll_top: Cell<f32>,
    scroll_emitted: Cell<bool>,
}

impl Default for AffixRuntimeState {
    fn default() -> Self {
        Self {
            inner: Rc::new(AffixRuntimeInner {
                fixed: Cell::new(false),
                last_scroll_top: Cell::new(0.0),
                last_emitted_scroll_top: Cell::new(0.0),
                scroll_emitted: Cell::new(false),
            }),
        }
    }
}

/// Element Plus `Affix` builder (`<el-affix>`).
pub struct Affix {
    key: String,
    position: AffixPosition,
    offset: f32,
    z_index: i32,
    target_scroll_key: Option<String>,
    teleported: bool,
    children: Vec<El>,
    on_change: Option<AffixChangeFn>,
    on_scroll: Option<AffixScrollFn>,
}

impl Affix {
    /// Creates a new [`Affix`] keyed `key` (defaults: `position = Top`, `offset = 0.0`,
    /// `z_index = 100`, `teleported = false`).
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            position: AffixPosition::Top,
            offset: DEFAULT_AFFIX_OFFSET,
            z_index: DEFAULT_AFFIX_Z_INDEX,
            target_scroll_key: None,
            teleported: false,
            children: Vec::new(),
            on_change: None,
            on_scroll: None,
        }
    }

    /// Returns the element key.
    #[inline]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Sets the viewport edge to fix to ([`AffixPosition::Top`] or [`AffixPosition::Bottom`]).
    pub fn position(mut self, position: AffixPosition) -> Self {
        self.position = position;
        self
    }

    /// Convenience setter for [`AffixPosition::Top`].
    pub fn top(self) -> Self {
        self.position(AffixPosition::Top)
    }

    /// Convenience setter for [`AffixPosition::Bottom`].
    pub fn bottom(self) -> Self {
        self.position(AffixPosition::Bottom)
    }

    /// Sets the offset distance from the viewport edge in logical points.
    ///
    /// Non-finite values are normalized to `0.0`.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() { offset } else { 0.0 };
        self
    }

    /// Stores the `z-index` value for Element Plus API parity (`default = 100`).
    ///
    /// Rune lifts sticky elements above later siblings automatically in paint and hit order.
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }

    /// Associates this affix with a scroll viewport key for [`Self::on_scroll`] reporting.
    ///
    /// Rune's sticky layout binds to the nearest vertical scroll ancestor automatically; passing
    /// the scroll viewport key (for example `ScrollbarHandle::scroll_offset_key()`) enables
    /// accurate `scroll_top` values in [`AffixScrollEvent`].
    pub fn target_scroll_key(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.target_scroll_key = if key.is_empty() { None } else { Some(key) };
        self
    }

    /// Records the `teleported` flag for Element Plus API parity (`default = false`).
    pub fn teleported(mut self, teleported: bool) -> Self {
        self.teleported = teleported;
        self
    }

    /// Appends a child element inside the affixed container.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements inside the affixed container.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Registers a typed callback invoked whenever the fixed state changes.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, fixed, tx| {
            f(s.downcast::<S>(), fixed, tx);
        }));
        self
    }

    /// Registers a state-erased callback invoked whenever the fixed state changes.
    pub fn on_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, fixed, tx| {
            f(fixed, tx);
        }));
        self
    }

    /// Registers a typed callback invoked when scrolling shifts the affix or flips `fixed`.
    pub fn on_scroll<S: 'static>(
        mut self,
        f: impl Fn(&mut S, AffixScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |s, ev, tx| {
            f(s.downcast::<S>(), ev, tx);
        }));
        self
    }

    /// Registers a state-erased callback invoked when scrolling shifts the affix or flips `fixed`.
    pub fn on_scroll_any(
        mut self,
        f: impl Fn(AffixScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |_, ev, tx| {
            f(ev, tx);
        }));
        self
    }

    /// Returns the configured [`AffixPosition`].
    #[inline]
    pub fn configured_position(&self) -> AffixPosition {
        self.position
    }

    /// Returns the normalized offset distance in logical points.
    #[inline]
    pub fn configured_offset(&self) -> f32 {
        self.offset
    }

    /// Returns the configured `z-index` value.
    #[inline]
    pub fn configured_z_index(&self) -> i32 {
        self.z_index
    }

    /// Returns the configured `target_scroll_key`, if set.
    #[inline]
    pub fn configured_target_scroll_key(&self) -> Option<&str> {
        self.target_scroll_key.as_deref()
    }

    /// Returns whether `teleported` is set.
    #[inline]
    pub fn is_teleported(&self) -> bool {
        self.teleported
    }

    /// Returns the last observed `fixed` state recorded in `store` under `(scope, key)`.
    ///
    /// Updated whenever [`Self::on_change`] / [`Self::on_change_any`] or [`Self::on_scroll`] /
    /// [`Self::on_scroll_any`] observers are attached.
    pub fn is_fixed(store: &WidgetStore, scope: &str, key: &str) -> bool {
        let store_key = Self::state_store_key(key);
        store
            .get::<AffixRuntimeState>(scope, &store_key)
            .is_some_and(|st| st.inner.fixed.get())
    }

    #[inline]
    fn state_store_key(key: &str) -> String {
        format!("{key}/state")
    }

    /// Builds the interactive Element Plus `Affix` element tree.
    pub fn build(self, cx: &UiCtx) -> El {
        let position = self.position;
        let offset = self.offset;
        let has_callbacks = self.on_change.is_some() || self.on_scroll.is_some();

        let mut root = col().key(self.key.clone()).children(self.children);
        root = match position {
            AffixPosition::Top => root.sticky_top(offset),
            AffixPosition::Bottom => root.sticky_bottom(offset),
        };

        if has_callbacks {
            let store_key = Self::state_store_key(&self.key);
            let rt_state = cx
                .store()
                .get_or_insert_with::<AffixRuntimeState>(
                    cx.scope(),
                    &store_key,
                    AffixRuntimeState::default,
                )
                .inner;
            let self_key = self.key;
            let target_scroll_key = self.target_scroll_key;
            let on_change = self.on_change;
            let on_scroll = self.on_scroll;

            root = root.on_layout_any(move |layout_rect: [f32; 4], tx: &mut Tx| {
                // Keep outer layout reports commit-free; inner pick callbacks commit only when
                // `fixed` transitions or `on_scroll` emits.
                tx.live_only();

                if on_scroll.is_some()
                    && let Some(scroll_key) = target_scroll_key.as_deref()
                {
                    let st_scroll = Rc::clone(&rt_state);
                    tx.read_scroll_offset_erased(
                        scroll_key,
                        move |_, pos: Option<ScrollPos>, tx: &mut Tx| {
                            st_scroll
                                .last_scroll_top
                                .set(pos.map_or(0.0, |p| p.offset[1]));
                            tx.live_only();
                        },
                    );
                }

                let st_eval = Rc::clone(&rt_state);
                let key_eval = self_key.clone();
                let on_change_eval = on_change.clone();
                let on_scroll_eval = on_scroll.clone();
                tx.read_elements_erased(
                    move |mut s: StateAccess<'_>, elements: &[ElementInfo], tx: &mut Tx| {
                        let Some(info) = find_affix_element(elements, &key_eval, layout_rect) else {
                            tx.live_only();
                            return;
                        };
                        let dy = info.stuck_xy[1];
                        let shifted = match position {
                            AffixPosition::Top => dy > 0.5,
                            AffixPosition::Bottom => dy < -0.5,
                        };
                        let in_view = info.visible[2] > 0.0 && info.visible[3] > 0.0;
                        let next_fixed = shifted && in_view;
                        let prev_fixed = st_eval.fixed.replace(next_fixed);
                        let fixed_changed = next_fixed != prev_fixed;
                        let mut committed = false;

                        if fixed_changed && let Some(cb) = &on_change_eval {
                            cb(s.reborrow(), next_fixed, tx);
                            committed = true;
                        }

                        if let Some(cb) = &on_scroll_eval {
                            let scroll_top = st_eval.last_scroll_top.get();
                            let first = !st_eval.scroll_emitted.replace(true);
                            let moved = !first
                                && (scroll_top - st_eval.last_emitted_scroll_top.get()).abs() > 0.1;
                            if first {
                                st_eval.last_emitted_scroll_top.set(scroll_top);
                            }
                            if fixed_changed || moved {
                                st_eval.last_emitted_scroll_top.set(scroll_top);
                                cb(
                                    s,
                                    AffixScrollEvent {
                                        scroll_top,
                                        fixed: next_fixed,
                                    },
                                    tx,
                                );
                                committed = true;
                            }
                        }

                        if !committed {
                            tx.live_only();
                        }
                    },
                );
            });
        }

        root
    }
}

fn find_affix_element<'a>(
    elements: &'a [ElementInfo],
    key: &str,
    layout_rect: [f32; 4],
) -> Option<&'a ElementInfo> {
    elements
        .iter()
        .filter(|info| !info.exiting && info.key.as_deref() == Some(key))
        .min_by(|a, b| {
            let da = (a.rect[0] - layout_rect[0]).abs() + (a.rect[1] - layout_rect[1]).abs();
            let db = (b.rect[0] - layout_rect[0]).abs() + (b.rect[1] - layout_rect[1]).abs();
            da.total_cmp(&db)
        })
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use rune::{ScrollSpec, el};

    use super::*;

    #[test]
    fn builder_defaults_and_sanitization() {
        let a = Affix::new("af-meta");
        assert_eq!(a.key(), "af-meta");
        assert_eq!(a.configured_position(), AffixPosition::Top);
        assert_eq!(a.configured_offset(), DEFAULT_AFFIX_OFFSET);
        assert_eq!(a.configured_z_index(), DEFAULT_AFFIX_Z_INDEX);
        assert_eq!(a.configured_target_scroll_key(), None);
        assert!(!a.is_teleported());

        let b = a
            .bottom()
            .offset(f32::NAN)
            .z_index(1000)
            .target_scroll_key("sc")
            .teleported(true);
        assert_eq!(b.configured_position(), AffixPosition::Bottom);
        assert_eq!(b.configured_offset(), 0.0);
        assert_eq!(b.configured_z_index(), 1000);
        assert_eq!(b.configured_target_scroll_key(), Some("sc"));
        assert!(b.is_teleported());

        let c = Affix::new("af-empty").target_scroll_key("");
        assert_eq!(c.configured_target_scroll_key(), None);
    }

    #[test]
    fn top_affix_sticks_fires_on_change_and_idles_at_zero_fps() {
        #[derive(Default)]
        struct St {
            changes: Vec<bool>,
            scrolls: Vec<AffixScrollEvent>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col()
                    .key("sc")
                    .size(320.0, 200.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(el().w_full().h(260.0))
                    .child(
                        Affix::new("af-top")
                            .top()
                            .offset(40.0)
                            .target_scroll_key("sc")
                            .on_change(|st: &mut St, fixed, _| st.changes.push(fixed))
                            .on_scroll(|st: &mut St, ev, _| st.scrolls.push(ev))
                            .child(el().key("af-top-child").size(120.0, 32.0))
                            .build(cx),
                    )
                    .child(el().w_full().h(800.0))
            },
            (360.0, 240.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        assert!(h.state().changes.is_empty(), "must not emit on mount when unstuck");
        assert!(!Affix::is_fixed(&h.store(), "", "af-top"));
        assert!(h.next_wake().is_none(), "must rest at 0-FPS idle");

        // Scroll before threshold: still unstuck.
        h.update_state(|_, tx| tx.scroll_to_instant("sc", 0.0, 120.0));
        h.pump_frames(4, 1.0 / 60.0);
        assert!(h.state().changes.is_empty());
        assert!(!Affix::is_fixed(&h.store(), "", "af-top"));
        assert!(!h.state().scrolls.is_empty(), "on_scroll should emit on movement");

        // Scroll past threshold (260 - 300 = -40 < 40 -> stuck at y=40).
        h.update_state(|_, tx| tx.scroll_to_instant("sc", 0.0, 300.0));
        h.pump_frames(4, 1.0 / 60.0);
        let el_stuck = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("af-top"))
            .expect("affix element mounted");
        assert!(
            (el_stuck.rect[1] - 40.0).abs() < 1.0,
            "top affix must stick at offset 40: {:?}",
            el_stuck.rect
        );
        assert!(el_stuck.stuck > 0.5, "stuck shift must be positive");
        assert_eq!(h.state().changes, vec![true]);
        assert!(Affix::is_fixed(&h.store(), "", "af-top"));
        assert!(h.next_wake().is_none(), "stuck affix must settle to 0-FPS idle");

        // Scroll back above threshold -> releases and fires on_change(false).
        h.update_state(|_, tx| tx.scroll_to_instant("sc", 0.0, 50.0));
        h.pump_frames(4, 1.0 / 60.0);
        let el_released = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("af-top"))
            .unwrap();
        assert!(el_released.stuck.abs() < 0.5);
        assert_eq!(h.state().changes, vec![true, false]);
        assert!(!Affix::is_fixed(&h.store(), "", "af-top"));
        assert!(h.next_wake().is_none(), "released affix must settle to 0-FPS idle");
    }

    #[test]
    fn bottom_affix_starts_fixed_and_releases_near_bottom() {
        #[derive(Default)]
        struct St {
            changes: Vec<bool>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col().child(
                    col()
                        .key("sc-bot")
                        .size(320.0, 200.0)
                        .scroll(ScrollSpec { stick_bottom: false })
                        .child(el().w_full().h(480.0))
                        .child(
                            Affix::new("af-bot")
                                .bottom()
                                .offset(20.0)
                                .on_change(|st: &mut St, fixed, _| st.changes.push(fixed))
                                .child(el().key("af-bot-child").size(120.0, 32.0))
                                .build(cx),
                        )
                        .child(el().w_full().h(40.0)),
                )
            },
            (360.0, 240.0),
        );
        h.pump_frames(4, 1.0 / 60.0);

        let el_init = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("af-bot"))
            .unwrap();
        assert!(
            (el_init.rect[1] + el_init.rect[3] - 180.0).abs() < 1.0,
            "bottom affix must stick 20pt above viewport bottom: {:?}",
            el_init.rect
        );
        assert_eq!(h.state().changes, vec![true]);
        assert!(Affix::is_fixed(&h.store(), "", "af-bot"));

        // Scroll to the very bottom so natural layout sits at y=480..512 (drawn 128..160 <= 180).
        h.update_state(|_, tx| tx.scroll_to_instant("sc-bot", 0.0, 400.0));
        h.pump_frames(4, 1.0 / 60.0);
        let el_end = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("af-bot"))
            .unwrap();
        assert!(el_end.stuck.abs() < 0.5, "must unstick at bottom: {}", el_end.stuck);
        assert_eq!(h.state().changes, vec![true, false]);
        assert!(!Affix::is_fixed(&h.store(), "", "af-bot"));
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn target_container_pushes_affix_out_and_clears_fixed() {
        #[derive(Default)]
        struct St {
            changes: Vec<bool>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col()
                    .key("sc-tgt")
                    .size(320.0, 240.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(
                        col()
                            .key("target-box")
                            .w_full()
                            .h(300.0)
                            .child(
                                Affix::new("af-tgt")
                                    .offset(60.0)
                                    .target_scroll_key("sc-tgt")
                                    .on_change(|st: &mut St, fixed, _| st.changes.push(fixed))
                                    .child(el().size(120.0, 32.0))
                                    .build(cx),
                            ),
                    )
                    .child(el().w_full().h(600.0))
            },
            (360.0, 280.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().changes, vec![true]);

        // Scroll past the target container completely (target bottom = 300 - 380 = -80).
        h.update_state(|_, tx| tx.scroll_to_instant("sc-tgt", 0.0, 380.0));
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(h.state().changes, vec![true, false]);
        assert!(!Affix::is_fixed(&h.store(), "", "af-tgt"));
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn standalone_without_scroll_ancestor_is_noop_and_idle() {
        let change_count = Rc::new(Cell::new(0usize));
        let count_cb = Rc::clone(&change_count);

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let count = Rc::clone(&count_cb);
                Affix::new("af-static")
                    .offset(40.0)
                    .on_change_any(move |_, _| count.set(count.get() + 1))
                    .child(el().size(100.0, 32.0))
                    .build(cx)
            },
            (320.0, 200.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        assert_eq!(change_count.get(), 0);
        assert!(!Affix::is_fixed(&h.store(), "", "af-static"));
        assert!(h.next_wake().is_none());
    }
}
