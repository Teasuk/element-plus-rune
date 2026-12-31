//! Element Plus `2.14.10` `Loading` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/loading/src/{loading.ts,types.ts}`,
//! `.ref/element-plus/packages/theme-chalk/src/loading.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/common/var.scss` (`$loading`).
//!
//! Invariants:
//! - **Fixed-topology region wrapper**: toggling `loading` (`false <-> true`) never adds or
//!   removes DOM/tree depth; the overlay mask, spinner wrapper, arc/icon slot, and text slot stay
//!   mounted under stable derived keys.
//! - **Anti-aliased WGSL spinner**: reuses [`CircularArc`] (4× RGSS `sd_arc`, `clock = false`)
//!   with Element Plus `loading-rotate` (`2.0s` linear rotation via [`LoopSpec::rotation`]).
//! - **Strict `0 FPS` idle**: when `loading == false` (or `theme.motion == false`), no rotation
//!   loop is attached and the mask settles completely idle (`!rt.animating()`, `next_wake().is_none()`).
//! - **Fullscreen modal emission**: `fullscreen(true)` emits its blocking overlay via
//!   [`UiCtx::push_modal`] with [`MotionPrimitives::modal_transition`].

use rune::{Align, Anim, Color, Curve, El, LoopSpec, Transition, Tx, TxHandler, col, el, text};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, EASE_OUT_QUINT, IconSource, MotionPrimitives, PartModifiers,
};
use ep_tokens::theme::ElTheme;

/// Default region spinner diameter matching Element Plus `--el-loading-spinner-size` (`42px`).
pub const DEFAULT_SPINNER_SIZE: f32 = 42.0;

/// Default fullscreen spinner diameter matching Element Plus
/// `--el-loading-fullscreen-spinner-size` (`50px`).
pub const DEFAULT_FULLSCREEN_SPINNER_SIZE: f32 = 50.0;

/// Default circular arc stroke width matching Element Plus `loading.scss` (`.path { stroke-width: 2 }`).
pub const DEFAULT_SPINNER_STROKE_WIDTH: f32 = 2.0;

/// Default visible arc fraction (~259°) giving a balanced open rounded-cap spinner matching
/// Element Plus's mid-dash circular path.
pub const DEFAULT_SPINNER_ARC_FRAC: f32 = 0.72;

/// Default full-turn rotation period matching Element Plus `loading-rotate 2s linear infinite`.
pub const DEFAULT_ROTATE_PERIOD_SECS: f64 = 2.0;

/// Mask fade transition duration matching Element Plus `--el-transition-duration` (`0.3s`).
pub const LOADING_FADE_DURATION: f32 = 0.30;

/// Semantic sub-parts of [`Loading`] customizable via [`PartModifiers<LoadingPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LoadingPart {
    Root,
    Content,
    Mask,
    Spinner,
    Text,
}

/// Element Plus `2.14.10` `Loading` overlay builder for region and fullscreen loading states.
pub struct Loading {
    key: Option<String>,
    loading: bool,
    text: Option<String>,
    background: Option<Color>,
    fullscreen: bool,
    lock: bool,
    spinner_size: Option<f32>,
    stroke_width: f32,
    spinner_color: Option<Color>,
    spinner_icon: Option<IconSource>,
    dismiss_on_press: bool,
    on_close: Option<TxHandler>,
    child: Option<El>,
    parts: PartModifiers<LoadingPart>,
}

impl Default for Loading {
    fn default() -> Self {
        Self::new()
    }
}

impl Loading {
    /// Creates a [`Loading`] builder with Element Plus `2.14.10` defaults
    /// (`loading = false`, `fullscreen = false`, `spinner_size = 42.0` inline / `50.0` fullscreen,
    /// `stroke_width = 2.0`, `background = theme.mask_color`).
    pub fn new() -> Self {
        Self {
            key: None,
            loading: false,
            text: None,
            background: None,
            fullscreen: false,
            lock: false,
            spinner_size: None,
            stroke_width: DEFAULT_SPINNER_STROKE_WIDTH,
            spinner_color: None,
            spinner_icon: None,
            dismiss_on_press: false,
            on_close: None,
            child: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix; sub-elements derive `"{key}/content"`, `"{key}/mask"`,
    /// `"{key}/fullscreen-mask"`, `"{key}/spinner"`, `"{key}/arc-wrap"`, `"{key}/arc"`, and
    /// `"{key}/text"`.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Controls whether the loading overlay is visible and blocks pointer interactions.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets optional loading text displayed directly below the spinner (`element-loading-text`).
    pub fn text(mut self, text: Option<String>) -> Self {
        self.text = text;
        self
    }

    /// Sets a custom backdrop mask color (`element-loading-background`).
    /// Defaults to `theme.mask_color` (`rgba(255, 255, 255, 0.9)` light / `rgba(0, 0, 0, 0.8)` dark).
    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    /// Emits the loading mask as a full-viewport modal via [`UiCtx::push_modal`]
    /// (`v-loading.fullscreen`).
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Mirrors Element Plus `v-loading.lock` metadata for fullscreen loading overlays.
    pub fn lock(mut self, lock: bool) -> Self {
        self.lock = lock;
        self
    }

    /// Sets the spinner diameter in logical points.
    /// When omitted, defaults to `42.0` for region loading and `50.0` for fullscreen loading.
    pub fn spinner_size(mut self, size: f32) -> Self {
        self.spinner_size = Some(sanitize_positive(size, DEFAULT_SPINNER_SIZE).max(8.0));
        self
    }

    /// Sets the circular arc stroke width in logical points (`2.0` by default).
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = sanitize_positive(width, DEFAULT_SPINNER_STROKE_WIDTH).max(1.0);
        self
    }

    /// Sets a custom spinner and text tint color (defaults to `theme.primary.base`).
    pub fn spinner_color(mut self, color: Color) -> Self {
        self.spinner_color = Some(color);
        self
    }

    /// Replaces the default [`CircularArc`] spinner with a custom [`IconSource`]
    /// (mirrors `element-loading-spinner` / `element-loading-svg`).
    pub fn spinner_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.spinner_icon = Some(icon.into());
        self
    }

    /// When `true` and an `on_close` handler is registered, clicking the fullscreen mask invokes
    /// `on_close`. Defaults to `false` (strictly blocking, matching Element Plus).
    pub fn dismiss_on_press(mut self, dismiss: bool) -> Self {
        self.dismiss_on_press = dismiss;
        self
    }

    /// Registers a typed-erased close handler triggered on Escape (and on mask click when
    /// [`Self::dismiss_on_press`] is `true`) for fullscreen loading overlays.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Convenience wrapper around [`Self::on_close_handler`] taking a state-erased closure.
    pub fn on_close(self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close_handler(TxHandler::from_erased(move |_, tx| f(tx)))
    }

    /// Sets the wrapped content element covered by the region loading mask.
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Applies bulk [`PartModifiers<LoadingPart>`] overrides.
    pub fn parts(mut self, parts: PartModifiers<LoadingPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Customizes a single semantic [`LoadingPart`] sub-element.
    pub fn map_part(
        mut self,
        part: LoadingPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    fn effective_spinner_size(&self) -> f32 {
        self.spinner_size.unwrap_or(if self.fullscreen {
            DEFAULT_FULLSCREEN_SPINNER_SIZE
        } else {
            DEFAULT_SPINNER_SIZE
        })
    }

    fn build_spinner(
        &self,
        cx: &UiCtx,
        key_prefix: Option<&str>,
        visible_text: Option<String>,
        spinner_size: f32,
    ) -> El {
        let theme = cx.theme();
        let accent = self.spinner_color.unwrap_or(theme.primary.base);
        let should_spin = self.loading && theme.motion;

        let graphic = if let Some(ref ic) = self.spinner_icon {
            let mut icon_el = ElIcon::new(ic.clone())
                .size(spinner_size)
                .color(accent)
                // Disable icon-internal auto-spin so `arc_wrap` owns one unified 2s loop
                // synchronized with `loading` and `theme.motion`.
                .spin(false)
                .build(cx);
            if let Some(k) = key_prefix {
                icon_el = icon_el.key(format!("{k}/arc"));
            }
            icon_el
        } else {
            let mut arc = CircularArc::new(spinner_size, DEFAULT_SPINNER_ARC_FRAC)
                .stroke_width(self.stroke_width)
                .cap(CircularArcCap::Round)
                .trail_color(Color::TRANSPARENT)
                .active_color(accent);
            if let Some(k) = key_prefix {
                arc = arc.key(format!("{k}/arc"));
            }
            arc.build_ctx(cx)
        };

        let mut arc_wrap = el()
            .size(spinner_size, spinner_size)
            .center()
            .origin(0.5, 0.5)
            .child(graphic);
        if let Some(k) = key_prefix {
            arc_wrap = arc_wrap.key(format!("{k}/arc-wrap"));
        }
        if should_spin {
            arc_wrap = arc_wrap.looping(LoopSpec::rotation(DEFAULT_ROTATE_PERIOD_SECS));
        }

        // Keep the text wrapper mounted at fixed tree depth whether `text` is `Some` or `None`.
        let mut label_wrap = if let Some(lbl) = visible_text {
            let label_node = text(lbl)
                .font(theme.font_base())
                .color(accent)
                .align(Align::Center);
            el().w_fit().pt(3.0).child(label_node)
        } else {
            el().w(0.0)
                .h(0.0)
                .clip_soft(0.0)
                .opacity(0.0)
                .a11y_hidden()
                .child(text("").font(theme.font_base()))
        };
        if let Some(k) = key_prefix {
            label_wrap = label_wrap.key(format!("{k}/text"));
        }
        let label_wrap = self.parts.apply_part(LoadingPart::Text, label_wrap, theme);

        let mut spinner = col()
            .w_fit()
            .items_center()
            .justify_center()
            .child(arc_wrap)
            .child(label_wrap);
        if let Some(k) = key_prefix {
            spinner = spinner.key(format!("{k}/spinner"));
        }
        self.parts.apply_part(LoadingPart::Spinner, spinner, theme)
    }

    fn build_region_mask(
        &self,
        cx: &UiCtx,
        key_prefix: Option<&str>,
        visible_text: Option<String>,
        aria_label: String,
        spinner_size: f32,
    ) -> El {
        let theme = cx.theme();
        let bg = self.background.unwrap_or(theme.mask_color);
        let spinner = self.build_spinner(cx, key_prefix, visible_text, spinner_size);

        let mut mask = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(bg)
            .center()
            .opacity(if self.loading { 1.0 } else { 0.0 })
            .transition(Transition::none())
            .child(spinner);

        if self.loading {
            mask = mask
                .role("status")
                .label(aria_label)
                .hit()
                .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        } else {
            mask = mask.inert().a11y_hidden();
        }

        if theme.motion {
            mask = mask
                .animated_changes()
                .opacity_motion(Curve::tween_proportional(
                    LOADING_FADE_DURATION,
                    EASE_OUT_QUINT,
                ));
        } else {
            mask = mask.instant_changes().opacity_motion(Anim::INSTANT);
        }

        if let Some(k) = key_prefix {
            mask = mask.key(format!("{k}/mask"));
        }
        self.parts.apply_part(LoadingPart::Mask, mask, theme)
    }

    fn build_fullscreen_mask(
        &self,
        cx: &UiCtx,
        key_prefix: Option<&str>,
        visible_text: Option<String>,
        aria_label: String,
        spinner_size: f32,
    ) -> El {
        let theme = cx.theme();
        let bg = self.background.unwrap_or(theme.mask_color);
        let tr = MotionPrimitives::modal_transition(theme);
        let spinner = self.build_spinner(cx, key_prefix, visible_text, spinner_size);

        let mut mask = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(bg)
            .center()
            .role("status")
            .label(aria_label)
            .hit()
            .child(spinner);

        if let Some(close_h) = self.on_close.clone() {
            mask = mask.on_escape_handler(close_h.clone());
            if self.dismiss_on_press {
                mask = mask.on_press(close_h);
            } else {
                mask = mask.on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
            }
        } else {
            mask = mask.on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        }

        if let Some(k) = key_prefix {
            mask = mask.key(format!("{k}/fullscreen-mask"));
        }
        let mask = self.parts.apply_part(LoadingPart::Mask, mask, theme);
        tr.apply_scrim(mask)
    }

    /// Builds the `Loading` component against the unified [`UiCtx`].
    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let key_prefix = self.key.clone();
        let kp = key_prefix.as_deref();
        let spinner_size = self.effective_spinner_size();
        let visible_text = self.text.clone().filter(|s| !s.is_empty());
        let aria_label = visible_text
            .clone()
            .unwrap_or_else(|| cx.locale().common.loading.clone());

        let mut content = col().min_w(0.0);
        if !self.fullscreen {
            content = content.w_full();
        }
        if let Some(k) = kp {
            content = content.key(format!("{k}/content"));
        }
        if let Some(child) = self.child.take() {
            content = content.child(child);
        }
        let content = self.parts.apply_part(LoadingPart::Content, content, theme);

        let mut root = col().min_w(0.0).clip_soft(0.0);
        if !self.fullscreen {
            root = root.w_full();
        }
        if let Some(k) = kp {
            root = root.key(k);
        }

        if self.fullscreen {
            if self.loading {
                let modal_mask = self.build_fullscreen_mask(
                    cx,
                    kp,
                    visible_text,
                    aria_label,
                    spinner_size,
                );
                cx.push_modal(modal_mask);
            }
            root = root.child(content);
        } else {
            let mask = self.build_region_mask(
                cx,
                kp,
                visible_text,
                aria_label,
                spinner_size,
            );
            root = root.child(content).child(mask);
        }

        let root = self.parts.apply_part(LoadingPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[inline]
fn sanitize_positive(v: f32, fallback: f32) -> f32 {
    if v.is_finite() && v > 0.0 { v } else { fallback }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, el, text};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::testing::assertions::assert_no_duplicate_keys;
    use ep_primitives::testing::drivers::click_key;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn collect_keys<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
        rt.elements()
            .into_iter()
            .filter_map(|e| e.key.clone())
            .collect()
    }

    fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
    }

    #[test]
    fn loading_defaults_match_element_plus_2_14_10() {
        let region = Loading::new();
        assert!(!region.loading);
        assert!(!region.fullscreen);
        assert!(!region.lock);
        assert_eq!(region.text, None);
        assert_eq!(region.background, None);
        assert_eq!(region.effective_spinner_size(), 42.0);
        assert_eq!(region.stroke_width, 2.0);

        let fs = Loading::new().fullscreen(true);
        assert_eq!(fs.effective_spinner_size(), 50.0);

        let custom = Loading::new().fullscreen(true).spinner_size(64.0);
        assert_eq!(custom.effective_spinner_size(), 64.0);
    }

    #[test]
    fn region_loading_preserves_fixed_topology_and_reaches_zero_fps_idle() {
        struct State {
            loading: bool,
            text: Option<String>,
            motion: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(s.motion).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::standalone(&theme);
            let body = Loading::new()
                .key("ld")
                .loading(s.loading)
                .text(s.text.clone())
                .child(el().key("ld-body").w(280.0).h(140.0).child(text("Table rows")))
                .build(&ui_cx);
            ElApp::new(col().w(320.0).padding(16.0).child(body)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                loading: false,
                text: None,
                motion: true,
            },
            view,
            (360.0, 220.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(
            !rt.animating(),
            "loading=false must start at strictly 0 FPS idle"
        );
        assert!(
            rt.next_wake().is_none(),
            "loading=false must schedule no wakeups"
        );

        let keys_idle = collect_keys(&rt);
        for expected in [
            "ld",
            "ld/content",
            "ld/mask",
            "ld/spinner",
            "ld/arc-wrap",
            "ld/arc",
            "ld/text",
        ] {
            assert!(
                keys_idle.iter().any(|k| k == expected),
                "missing fixed-topology key `{expected}` when loading=false"
            );
        }
        let arc_idle = find_el(&rt, "ld/arc").expect("arc mounted when idle");
        assert_eq!((arc_idle.rect[2], arc_idle.rect[3]), (42.0, 42.0));
        assert_eq!(find_el(&rt, "ld/mask").expect("mask").opacity, 0.0);

        // Toggle loading -> true with text: exact same key set & depth.
        rt.update(|s, tx| {
            s.loading = true;
            s.text = Some("Loading...".into());
            tx.animated();
        });
        rt.frame(0.016);
        assert_no_duplicate_keys(&rt);
        assert!(rt.animating(), "loading=true with motion=true must spin");
        assert_eq!(
            collect_keys(&rt),
            keys_idle,
            "toggling loading/text must not alter element topology"
        );

        // Toggle loading -> false: settles back to 0 FPS idle with identical topology.
        rt.update(|s, tx| {
            s.loading = false;
            s.text = None;
            tx.animated();
        });
        let mut settled = false;
        for _ in 0..40 {
            if !rt.frame(0.02) && rt.next_wake().is_none() {
                settled = true;
                break;
            }
        }
        assert!(
            settled,
            "loading=false must settle back to strictly 0 FPS idle"
        );
        assert_eq!(
            collect_keys(&rt),
            keys_idle,
            "returning to loading=false must preserve exact topology"
        );
        assert_eq!(find_el(&rt, "ld/mask").expect("mask settled").opacity, 0.0);

        // Reduced motion (theme.motion = false): loading=true renders at 0 FPS idle.
        let mut rt_reduced = Runtime::new(
            State {
                loading: true,
                text: Some("Still".into()),
                motion: false,
            },
            view,
            (360.0, 220.0),
            Env::new(true, 1.0),
        );
        rt_reduced.frame(0.0);
        assert_no_duplicate_keys(&rt_reduced);
        assert!(
            !rt_reduced.animating(),
            "reduced-motion loading must remain 0 FPS idle"
        );
        assert!(rt_reduced.next_wake().is_none());
        assert_eq!(find_el(&rt_reduced, "ld/mask").expect("mask").opacity, 1.0);
    }

    #[test]
    fn region_loading_blocks_clicks_when_active_and_passes_through_when_idle() {
        struct State {
            loading: bool,
            clicks: usize,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::standalone(&theme);
            let inner = el()
                .key("target-btn")
                .w(200.0)
                .h(80.0)
                .center()
                .on_press(|st: &mut State| st.clicks += 1)
                .child(text("Action"));
            let body = Loading::new()
                .key("ld-hit")
                .loading(s.loading)
                .child(inner)
                .build(&ui_cx);
            ElApp::new(col().w(240.0).h(120.0).padding(12.0).child(body)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                loading: false,
                clicks: 0,
            },
            view,
            (280.0, 160.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        click_key(&mut rt, "target-btn");
        assert_eq!(rt.state.clicks, 1, "idle overlay must allow click-through");

        rt.state.loading = true;
        rt.invalidate();
        rt.frame(0.016);
        click_key(&mut rt, "ld-hit/mask");
        assert_eq!(
            rt.state.clicks, 1,
            "active loading mask must block pointer presses on wrapped content"
        );
    }

    #[test]
    fn fullscreen_loading_emits_modal_with_50px_spinner_and_respects_locale() {
        struct State {
            loading: bool,
            closed: usize,
            zh: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let locale = if s.zh {
                ElLocale::zh_cn()
            } else {
                ElLocale::en_us()
            };
            let ui_cx = UiCtx::standalone_with(&theme, &locale);
            let trigger = Loading::new()
                .key("ld-fs")
                .loading(s.loading)
                .fullscreen(true)
                .lock(true)
                .dismiss_on_press(true)
                .on_close_handler(TxHandler::new(|app: &mut State, _| {
                    app.closed += 1;
                    app.loading = false;
                }))
                .child(el().key("fs-btn").w(120.0).h(36.0).child(text("Open")))
                .build(&ui_cx);
            ElApp::new(col().w(480.0).h(320.0).padding(16.0).child(trigger)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                loading: false,
                closed: 0,
                zh: false,
            },
            view,
            (480.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(find_el(&rt, "ld-fs/fullscreen-mask").is_none());
        assert!(!rt.animating());
        assert!(rt.next_wake().is_none());

        rt.state.loading = true;
        rt.invalidate();
        rt.frame(0.016);
        assert_no_duplicate_keys(&rt);
        let mask = find_el(&rt, "ld-fs/fullscreen-mask").expect("fullscreen modal emitted");
        assert_eq!(mask.rect[2], 480.0);
        assert_eq!(mask.rect[3], 320.0);
        let arc = find_el(&rt, "ld-fs/arc").expect("fullscreen spinner arc");
        assert_eq!((arc.rect[2], arc.rect[3]), (50.0, 50.0));

        click_key(&mut rt, "ld-fs/fullscreen-mask");
        rt.frame(0.016);
        assert_eq!(rt.state.closed, 1);
        assert!(find_el(&rt, "ld-fs/fullscreen-mask").is_none());

        // Check localized default aria label when text is None.
        let zh_cx = UiCtx::standalone_with(&ElTheme::light(), &ElLocale::zh_cn());
        assert_eq!(zh_cx.locale().common.loading, "加载中");
        let en_cx = UiCtx::standalone_with(&ElTheme::light(), &ElLocale::en_us());
        assert_eq!(en_cx.locale().common.loading, "Loading");
    }
}
