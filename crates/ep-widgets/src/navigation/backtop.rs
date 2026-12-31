//! Element Plus `2.14.10` `Backtop` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/backtop/src/{backtop.ts,backtop.vue,use-backtop.ts}`
//! and `.ref/element-plus/packages/theme-chalk/src/backtop.scss` (`40x40` elevated circular button
//! using `bg_color_overlay`, `primary.base`, `border_color_extra_light` hover fill,
//! `box_shadow_lighter` with `blur > 0.0`, official synced `CaretTop` icon, smooth gliding scroll
//! via `Tx::scroll_to_glide`, and strictly `0 FPS` idle).

use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Cursor, Curve, Easing, El, Live, ScrollGlide, ScrollPos, StateAccess, Tx, TxHandler, el,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::CARET_TOP;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{PartModifiers, Slot};
use ep_primitives::theme_ext::ElThemeExt;

/// Default scroll height threshold before `Backtop` appears (`BacktopProps['visibilityHeight']`).
pub const DEFAULT_BACKTOP_VISIBILITY_HEIGHT: f32 = 200.0;

/// Default distance from the right edge in logical points (`BacktopProps['right']`).
pub const DEFAULT_BACKTOP_RIGHT: f32 = 40.0;

/// Default distance from the bottom edge in logical points (`BacktopProps['bottom']`).
pub const DEFAULT_BACKTOP_BOTTOM: f32 = 40.0;

/// Official circular button width and height in logical points (`backtop.scss`).
pub const BACKTOP_SIZE: f32 = 40.0;

/// Default `CaretTop` icon size in logical points (`backtop.scss` `font-size: 20px`).
pub const BACKTOP_ICON_SIZE: f32 = 20.0;

/// Fade transition duration in seconds approximating Element Plus `el-fade-in`.
const FADE_DURATION_SECS: f32 = 0.2;

/// Semantic sub-parts of [`Backtop`] customizable via [`PartModifiers<BacktopPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BacktopPart {
    Root,
    Icon,
}

/// Persistent per-instance state stored in [`ep_primitives::store::WidgetStore`] (zero `thread_local!`).
#[derive(Clone)]
struct BacktopRuntimeState {
    inner: Rc<BacktopRuntimeInner>,
}

struct BacktopRuntimeInner {
    initialized: Cell<bool>,
    visible: Cell<bool>,
    scroll_top: Cell<f32>,
    visibility_height: Cell<f32>,
    visible_live: Live<f32>,
}

impl Default for BacktopRuntimeState {
    fn default() -> Self {
        Self {
            inner: Rc::new(BacktopRuntimeInner {
                initialized: Cell::new(false),
                visible: Cell::new(false),
                scroll_top: Cell::new(0.0),
                visibility_height: Cell::new(DEFAULT_BACKTOP_VISIBILITY_HEIGHT),
                visible_live: Live::new(0.0),
            }),
        }
    }
}

impl BacktopRuntimeInner {
    fn set_visibility_height(&self, height: f32) {
        self.visibility_height.set(sanitize_non_negative(height, DEFAULT_BACKTOP_VISIBILITY_HEIGHT));
    }

    fn sync_initial_visible(&self, visible: bool) {
        if !self.initialized.get() {
            self.initialized.set(true);
            self.visible.set(visible);
            self.visible_live.set(if visible { 1.0 } else { 0.0 });
        }
    }

    fn force_visible(&self, visible: bool) {
        if !self.initialized.get() {
            self.sync_initial_visible(visible);
        } else if self.visible.get() != visible {
            self.visible.set(visible);
            self.visible_live.set(if visible { 1.0 } else { 0.0 });
        }
    }

    /// Updates observed `scroll_top` and returns `true` when visibility crossed its threshold.
    fn sync_scroll_top(&self, scroll_top: f32, visibility_height: f32) -> bool {
        let eff_top = if scroll_top.is_finite() {
            scroll_top.max(0.0)
        } else {
            0.0
        };
        let eff_vh = sanitize_non_negative(visibility_height, self.visibility_height.get());
        self.scroll_top.set(eff_top);
        let next_visible = eff_top >= eff_vh;
        if !self.initialized.get() || next_visible != self.visible.get() {
            self.initialized.set(true);
            self.visible.set(next_visible);
            self.visible_live.set(if next_visible { 1.0 } else { 0.0 });
            true
        } else {
            false
        }
    }
}

fn sanitize_non_negative(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        fallback.max(0.0)
    }
}

fn default_aria_label(cx: &UiCtx) -> &'static str {
    if ep_tokens::locale::is_zh_cn_tag(cx.locale().lang_tag()) {
        "回到顶部"
    } else {
        "Back to top"
    }
}

fn scroll_target_to_top(target_key: String, tx: &mut Tx) {
    let target_for_read = target_key.clone();
    tx.read_scroll_offset_erased(target_for_read, move |_, pos, inner_tx| {
        let cur_x = pos.map_or(0.0, |p| p.offset[0]);
        inner_tx.scroll_to_glide(
            target_key,
            cur_x,
            0.0,
            ScrollGlide::new().pre_jump(false),
        );
    });
}

/// Lightweight handle connecting a scroll viewport to a keyed [`Backtop`] instance.
#[derive(Clone, Debug, PartialEq)]
pub struct BacktopHandle {
    key: String,
    visibility_height_override: Option<f32>,
}

impl BacktopHandle {
    /// Creates a handle targeting the [`Backtop`] whose key is `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            visibility_height_override: None,
        }
    }

    /// Overrides the visibility threshold used when observing scroll offsets before the
    /// associated [`Backtop`] has built.
    pub fn visibility_height(mut self, height: f32) -> Self {
        self.visibility_height_override = Some(sanitize_non_negative(
            height,
            DEFAULT_BACKTOP_VISIBILITY_HEIGHT,
        ));
        self
    }

    /// Returns the associated [`Backtop`] key.
    #[inline]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Chains a scroll-offset observer onto `scroller` so the matching [`Backtop`] fades in/out
    /// automatically when `scroller` crosses `visibility_height`, with zero commits while staying
    /// on the same side of the threshold.
    pub fn attach_observer(&self, scroller: El, cx: &UiCtx) -> El {
        let rt_state = cx
            .store()
            .get_or_insert_with(cx.scope(), &self.key, BacktopRuntimeState::default);
        if let Some(vh) = self.visibility_height_override {
            rt_state.inner.set_visibility_height(vh);
        }
        let inner = Rc::clone(&rt_state.inner);
        let vh_override = self.visibility_height_override;
        scroller.chain_scroll_offset_handler(move |_: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
            let threshold = vh_override.unwrap_or_else(|| inner.visibility_height.get());
            if !inner.sync_scroll_top(pos.offset[1], threshold) {
                tx.live_only();
            }
        })
    }

    /// Imperatively updates the associated [`Backtop`] visibility from a raw `scroll_top` value.
    ///
    /// Returns `true` when visibility crossed `visibility_height` and a view commit is needed.
    pub fn sync_scroll_top(&self, scroll_top: f32, cx: &UiCtx) -> bool {
        let rt_state = cx
            .store()
            .get_or_insert_with(cx.scope(), &self.key, BacktopRuntimeState::default);
        let threshold = self
            .visibility_height_override
            .unwrap_or_else(|| rt_state.inner.visibility_height.get());
        rt_state.inner.sync_scroll_top(scroll_top, threshold)
    }

    /// Smoothly glides `target_scroll_key` back to `y = 0.0` (preserving horizontal offset).
    pub fn scroll_to_top(&self, target_scroll_key: impl Into<String>, tx: &mut Tx) {
        scroll_target_to_top(target_scroll_key.into(), tx);
    }
}

/// Element Plus `2.14.10` `Backtop` builder (`<el-backtop>`).
pub struct Backtop {
    key: Option<String>,
    target_scroll_key: Option<String>,
    visibility_height: f32,
    right: f32,
    bottom: f32,
    visible: Option<bool>,
    child: Option<Slot>,
    aria_label: Option<String>,
    press_handlers: Vec<TxHandler>,
    parts: PartModifiers<BacktopPart>,
}

impl Default for Backtop {
    fn default() -> Self {
        Self::new()
    }
}

impl Backtop {
    /// Creates a `Backtop` button with official Element Plus `2.14.10` defaults
    /// (`visibility_height = 200.0`, `right = 40.0`, `bottom = 40.0`).
    pub fn new() -> Self {
        Self {
            key: None,
            target_scroll_key: None,
            visibility_height: DEFAULT_BACKTOP_VISIBILITY_HEIGHT,
            right: DEFAULT_BACKTOP_RIGHT,
            bottom: DEFAULT_BACKTOP_BOTTOM,
            visible: None,
            child: None,
            aria_label: None,
            press_handlers: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key (and `WidgetStore` key shared with [`BacktopHandle`]).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the Rune scroll viewport key to glide back to `y = 0.0` when pressed.
    pub fn target_scroll_key(mut self, key: impl Into<String>) -> Self {
        self.target_scroll_key = Some(key.into());
        self
    }

    /// Sets the scroll offset threshold at which the button becomes visible (default `200.0`).
    pub fn visibility_height(mut self, height: f32) -> Self {
        self.visibility_height = sanitize_non_negative(height, DEFAULT_BACKTOP_VISIBILITY_HEIGHT);
        self
    }

    /// Sets the pinned offset from the right edge in logical points (default `40.0`).
    pub fn right(mut self, right: f32) -> Self {
        self.right = if right.is_finite() {
            right
        } else {
            DEFAULT_BACKTOP_RIGHT
        };
        self
    }

    /// Sets the pinned offset from the bottom edge in logical points (default `40.0`).
    pub fn bottom(mut self, bottom: f32) -> Self {
        self.bottom = if bottom.is_finite() {
            bottom
        } else {
            DEFAULT_BACKTOP_BOTTOM
        };
        self
    }

    /// Controls visibility explicitly, overriding scroll-threshold tracking when `Some`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    /// Sets an optional custom slot replacing the default `CaretTop` icon (`40x40` display area).
    pub fn child(mut self, child: Option<Slot>) -> Self {
        self.child = child;
        self
    }

    /// Overrides the accessible button label (defaults lazily from `cx.locale()`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Registers a typed state mutation handler invoked after triggering smooth scroll-to-top.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler invoked on press.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler invoked on press.
    pub fn on_press_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked on press.
    pub fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.press_handlers.push(handler);
        self
    }

    /// Customizes a semantic sub-part ([`BacktopPart`]) via [`PartModifiers`].
    pub fn part(mut self, part: BacktopPart, f: impl Fn(El, &ep_tokens::theme::ElTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Returns a [`BacktopHandle`] bound to this builder's key and `visibility_height`.
    pub fn handle(&self) -> BacktopHandle {
        BacktopHandle::new(self.resolved_key()).visibility_height(self.visibility_height)
    }

    fn resolved_key(&self) -> String {
        self.key.clone().unwrap_or_else(|| match &self.target_scroll_key {
            Some(target) => format!("ep-backtop:{target}"),
            None => String::from("ep-backtop"),
        })
    }

    /// Builds the `Backtop` button element using the unified `&UiCtx` build protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let btn_key = self.resolved_key();
        let eff_vh = sanitize_non_negative(self.visibility_height, DEFAULT_BACKTOP_VISIBILITY_HEIGHT);
        let rt_state = cx
            .store()
            .get_or_insert_with(cx.scope(), &btn_key, BacktopRuntimeState::default);
        rt_state.inner.set_visibility_height(eff_vh);

        let is_visible = match self.visible {
            Some(controlled) => {
                rt_state.inner.force_visible(controlled);
                controlled
            }
            None => {
                if !rt_state.inner.initialized.get() {
                    rt_state.inner.sync_initial_visible(eff_vh <= 0.0);
                } else {
                    let should_show = rt_state.inner.scroll_top.get() >= eff_vh;
                    if rt_state.inner.visible.get() != should_show {
                        rt_state.inner.force_visible(should_show);
                    }
                }
                rt_state.inner.visible.get()
            }
        };

        let content = match self.child {
            Some(slot) => slot.render_styled(cx, theme.font_base(), theme.primary.base),
            None => {
                let icon_el = ElIcon::new(&CARET_TOP)
                    .size(BACKTOP_ICON_SIZE)
                    .color(theme.primary.base)
                    .build(cx);
                self.parts.apply_part(BacktopPart::Icon, icon_el, theme)
            }
        };

        let fade_curve = if theme.motion {
            Curve::tween(FADE_DURATION_SECS, Easing::EASE_IN_OUT)
        } else {
            Curve::tween(0.0, Easing::EASE_IN_OUT)
        };

        let label = self
            .aria_label
            .unwrap_or_else(|| default_aria_label(cx).to_owned());

        let mut btn = el()
            .key(btn_key)
            .pin(None, None, Some(self.right), Some(self.bottom))
            .size(BACKTOP_SIZE, BACKTOP_SIZE)
            .radius(BACKTOP_SIZE * 0.5)
            .fill(theme.bg_color_overlay)
            .center()
            .role("button")
            .label(label)
            .live_opacity(rt_state.inner.visible_live.smooth_with(fade_curve))
            .child(content);

        btn = theme
            .apply_shadow(btn, &theme.box_shadow_lighter)
            .shadow_outside();

        if is_visible {
            btn = btn
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .cursor(Cursor::Pointer)
                .hover_group_pointer()
                .hover_fill(theme.border_color_extra_light)
                .press_fill(theme.fill_color_light)
                .focus_ring(2.0, 1.0, theme.primary.light_5);

            if theme.motion {
                let ease = Curve::tween(0.15, Easing::EASE_IN_OUT);
                let down = Curve::tween(0.08, Easing::EASE_OUT);
                btn = btn.hover_motion(ease, ease).press_motion(down, ease);
            }

            let target_opt = self.target_scroll_key.clone();
            let handlers = self.press_handlers;
            if target_opt.is_some() || !handlers.is_empty() {
                let has_handlers = !handlers.is_empty();
                btn = btn.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(target_key) = target_opt.clone() {
                        scroll_target_to_top(target_key, tx);
                    }
                    if has_handlers {
                        for h in &handlers {
                            h.call(s.reborrow(), tx);
                        }
                    } else {
                        tx.live_only();
                    }
                }));
            } else {
                btn = btn.on_press(TxHandler::any(|tx| tx.live_only()));
            }
        } else {
            btn = btn.focusable(false).inert().a11y_hidden();
        }

        // Sync initial visibility when mounting over an already-scrolled container (EP #13066).
        if self.visible.is_none() {
            if let Some(target_key) = self.target_scroll_key {
                let inner_mount = Rc::clone(&rt_state.inner);
                btn = btn.on_mount_any(move |tx: &mut Tx| {
                    let inner_cb = Rc::clone(&inner_mount);
                    tx.read_scroll_offset_erased(target_key.clone(), move |_, pos, inner_tx| {
                        let y = pos.map_or(0.0, |p| p.offset[1]);
                        let vh = inner_cb.visibility_height.get();
                        if !inner_cb.sync_scroll_top(y, vh) {
                            inner_tx.live_only();
                        }
                    });
                });
            }
        }

        self.parts.apply_part(BacktopPart::Root, btn, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{ScrollSpec, col, el, text};

    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::theme::ElTheme;

    use super::*;

    #[test]
    fn defaults_match_element_plus_spec_and_shadow_blurs() {
        let bt = Backtop::new();
        assert_eq!(bt.visibility_height, 200.0);
        assert_eq!(bt.right, 40.0);
        assert_eq!(bt.bottom, 40.0);
        assert_eq!(BACKTOP_SIZE, 40.0);

        let light = ElTheme::light();
        assert!(
            light.box_shadow_lighter.iter().all(|s| s.blur > 0.0),
            "box_shadow_lighter must use blur > 0.0 in light mode"
        );
        let dark = ElTheme::dark();
        assert!(
            dark.box_shadow_lighter.iter().all(|s| s.blur > 0.0),
            "box_shadow_lighter must use blur > 0.0 in dark mode"
        );
    }

    #[test]
    fn visibility_tracks_scroll_threshold_and_glides_back_to_top() {
        #[derive(Default)]
        struct State {
            presses: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                let handle = BacktopHandle::new("bt-test");
                let scroller = col()
                    .key("bt-scroller")
                    .size(300.0, 200.0)
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(el().w_full().h(1200.0));
                let scroller = handle.attach_observer(scroller, cx);
                let bt = Backtop::new()
                    .key("bt-test")
                    .target_scroll_key("bt-scroller")
                    .visibility_height(200.0)
                    .right(20.0)
                    .bottom(20.0)
                    .on_press(|st: &mut State| st.presses += 1)
                    .build(cx);

                el().key("bt-host")
                    .size(300.0, 200.0)
                    .child(scroller)
                    .child(bt)
            },
            (320.0, 240.0),
        );

        h.assert_no_duplicate_keys();
        let _ = h.pump_until_idle(1.0 / 60.0, 20);
        assert!(!h.runtime().animating(), "hidden initial state must sit at 0 FPS idle");

        // Scroll below threshold (150 < 200): stays hidden.
        h.update_state(|_, tx| tx.scroll_to_instant("bt-scroller", 0.0, 150.0));
        h.pump_frames(2, 1.0 / 60.0);
        let _ = h.pump_until_idle(1.0 / 60.0, 30);
        let store = h.store();
        let rt_st = store
            .get::<BacktopRuntimeState>("", "bt-test")
            .expect("backtop state stored in WidgetStore");
        assert!(!rt_st.inner.visible.get());

        // Scroll past threshold (350 >= 200): becomes visible.
        h.update_state(|_, tx| tx.scroll_to_instant("bt-scroller", 0.0, 350.0));
        h.pump_frames(2, 1.0 / 60.0);
        let _ = h.pump_until_idle(1.0 / 60.0, 60);
        assert!(rt_st.inner.visible.get());
        assert!(!h.runtime().animating(), "visible settled state must return to 0 FPS idle");

        // Press Backtop: invokes on_press and smoothly glides scroll viewport back to y = 0.0.
        h.click_key("bt-test");
        assert_eq!(h.state().presses, 1);
        let _ = h.pump_until_idle(1.0 / 60.0, 180);
        let (_, scroll_y) = h
            .runtime()
            .scroll_offset_f64("bt-scroller")
            .expect("scroller offset readable");
        assert!(scroll_y.abs() < 1.0, "expected scroll_y near 0.0, got {scroll_y}");
        assert!(!rt_st.inner.visible.get(), "button hides again after gliding to top");
        assert!(!h.runtime().animating(), "must settle back to 0 FPS idle");
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn custom_slot_and_controlled_visibility_render_cleanly() {
        let mut h = RuneTestHarness::new(
            0usize,
            |_, cx| {
                let bt = Backtop::new()
                    .key("bt-custom")
                    .target_scroll_key("bt-custom-scroller")
                    .visible(true)
                    .right(16.0)
                    .bottom(24.0)
                    .child(Some(Slot::render(|cx| {
                        el().key("bt-custom-up")
                            .size(BACKTOP_SIZE, BACKTOP_SIZE)
                            .radius(cx.theme().border_radius_base)
                            .fill(cx.theme().bg_color_overlay)
                            .center()
                            .child(text("UP").color(cx.theme().primary.base))
                    })))
                    .on_press(|n: &mut usize| *n += 1)
                    .build(cx);
                el().key("bt-custom-host")
                    .size(200.0, 200.0)
                    .child(bt)
            },
            (220.0, 220.0),
        );

        h.assert_no_duplicate_keys();
        assert!(
            h.runtime()
                .elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("bt-custom-up"))
        );
        h.click_key("bt-custom");
        assert_eq!(*h.state(), 1);
        let _ = h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!h.runtime().animating());
    }

    #[test]
    fn zero_visibility_height_is_immediately_visible_and_idle() {
        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                let bt = Backtop::new()
                    .key("bt-zero")
                    .visibility_height(0.0)
                    .build(cx);
                el().key("bt-zero-host").size(200.0, 200.0).child(bt)
            },
            (200.0, 200.0),
        );

        h.assert_no_duplicate_keys();
        let rt_st = h
            .store()
            .get::<BacktopRuntimeState>("", "bt-zero")
            .expect("backtop state stored in WidgetStore");
        assert!(rt_st.inner.visible.get());
        assert!(!h.runtime().animating());
    }
}
