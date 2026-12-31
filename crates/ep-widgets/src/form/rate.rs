//! Element Plus `2.14.10` `Rate` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/rate/src/{rate.ts,rate.vue}`
//! and `.ref/element-plus/packages/theme-chalk/src/rate.scss`:
//! - Star rating control (`role="slider"`, `range_value(value, 0, max)`, `range_step(step)`).
//! - Controlled (`model_value` / `value`) and instance-isolated uncontrolled `WidgetStore` state
//!   with zero `thread_local!` caches.
//! - Half-star precision (`allow_half`) with zero-flicker pointer hover tracking across the `6px`
//!   icon spacing (`ev.x * 2.0 <= icon_size`, matching `offsetX * 2 <= iconClientWidth`).
//! - Fractional decimal overlay for disabled/read-only ratings (e.g. `3.7` renders 70% of star 4).
//! - Exact `getValueFromMap` threshold resolution for `colors` and `icons` (3-element arrays or
//!   arbitrary `(threshold, excluded, value)` maps), defaulting fill to `#F7BA2A`.
//! - `show_text` / `texts` (lazy locale defaults) and `show_score` / `score_template` (`{value}`).
//! - `clearable` resets clicking the currently selected value to `0.0`.
//! - Keyboard arrows (`ArrowUp`/`ArrowRight` increment, `ArrowLeft`/`ArrowDown` decrement by
//!   `0.5` when `allow_half` else `1.0`), `.keyboard_focus_only()`, and `0 FPS` idle when static.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, PointerEvent,
    PointerHandler, StateAccess, Tx, TxHandler, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{STAR, STAR_FILLED};
use ep_primitives::primitives::{IconSource, PartModifiers};
use ep_tokens::locale::is_zh_cn_tag;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, hex};

/// Default maximum rating score (`RateProps['max']`).
pub const DEFAULT_RATE_MAX: u32 = 5;

/// Default threshold between low and medium levels (`RateProps['lowThreshold']`).
pub const DEFAULT_RATE_LOW_THRESHOLD: f32 = 2.0;

/// Default threshold between medium and high levels (`RateProps['highThreshold']`).
pub const DEFAULT_RATE_HIGH_THRESHOLD: f32 = 4.0;

/// Default active icon color from theme-chalk `common/var.scss` (`--el-rate-fill-color`).
pub const DEFAULT_RATE_FILL_COLOR_HEX: &str = "#F7BA2A";

/// Default icon size in logical points (`rate.scss` `--el-rate-icon-size: 18px`).
pub const DEFAULT_RATE_ICON_SIZE: f32 = 18.0;

/// Small icon size in logical points (`rate.scss` `$rate-size['small']: 14px`).
pub const SMALL_RATE_ICON_SIZE: f32 = 14.0;

/// Horizontal margin after each icon (`rate.scss` `--el-rate-icon-margin: 6px`).
pub const DEFAULT_RATE_ICON_MARGIN: f32 = 6.0;

/// Default score format template (`RateProps['scoreTemplate']`).
pub const DEFAULT_RATE_SCORE_TEMPLATE: &str = "{value}";

/// Hover scale factor matching `rate.scss` `.el-rate__icon.hover { transform: scale(1.15); }`.
const RATE_HOVER_SCALE: f32 = 1.15;

/// Hover scale transition duration approximating Element Plus `--el-transition-duration`.
const HOVER_SCALE_DURATION_SECS: f32 = 0.2;

const DEFAULT_TEXTS_EN: [&str; 5] = [
    "Extremely bad",
    "Disappointed",
    "Fair",
    "Satisfied",
    "Surprise",
];

const DEFAULT_TEXTS_ZH: [&str; 5] = ["极差", "失望", "一般", "满意", "惊喜"];

/// Semantic sub-parts of [`Rate`] customizable via [`PartModifiers<RatePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RatePart {
    Root,
    Item,
    Icon,
    Decimal,
    Text,
}

/// Threshold-keyed level mapping mirroring Element Plus `colors` / `icons` props.
///
/// Accepts either a 3-element array (`[low, medium, high]`, mapped to `low_threshold` inclusive,
/// `high_threshold` exclusive, and `max` inclusive) or an explicit threshold map
/// `Vec<(threshold, excluded, value)>` matching `rate.vue`'s `getValueFromMap`.
#[derive(Clone, Debug)]
pub enum RateLevels<T> {
    Array([T; 3]),
    Map(Vec<(f32, bool, T)>),
}

impl<T: Clone> RateLevels<T> {
    /// Resolves the level value matching `value` using Element Plus `getValueFromMap` rules.
    pub fn resolve(&self, value: f32, low_threshold: f32, high_threshold: f32, max: u32) -> Option<&T> {
        match self {
            Self::Array(arr) => {
                let mut entries: [(f32, bool, usize); 3] = [
                    (low_threshold, false, 0),
                    (high_threshold, true, 1),
                    (max as f32, false, 2),
                ];
                entries.sort_by(|a, b| a.0.total_cmp(&b.0));
                entries
                    .iter()
                    .find(|&&(k, excluded, _)| if excluded { value < k } else { value <= k })
                    .map(|&(_, _, idx)| &arr[idx])
            }
            Self::Map(entries) => {
                let mut matched: Option<(f32, &T)> = None;
                for (k, excluded, v) in entries {
                    let ok = if *excluded { value < *k } else { value <= *k };
                    if ok && matched.is_none_or(|(best_k, _)| *k < best_k) {
                        matched = Some((*k, v));
                    }
                }
                matched.map(|(_, v)| v)
            }
        }
    }
}

impl<T> From<[T; 3]> for RateLevels<T> {
    fn from(arr: [T; 3]) -> Self {
        Self::Array(arr)
    }
}

/// Type-erased, cheaply cloneable single-`Rc` callback handle for [`Rate`].
#[derive(Clone)]
pub struct RateChangeHandler(Rc<dyn Fn(StateAccess<'_>, f32, &mut Tx)>);

impl std::fmt::Debug for RateChangeHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RateChangeHandler(<fn>)")
    }
}

impl RateChangeHandler {
    /// Creates a handler mutating typed app state `S`.
    pub fn new<S: 'static>(f: impl Fn(&mut S, f32) + 'static) -> Self {
        Self(Rc::new(move |s, value, _tx| {
            f(s.downcast::<S>(), value);
        }))
    }

    /// Creates a handler mutating typed app state `S` with transaction access.
    pub fn new_tx<S: 'static>(f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        Self(Rc::new(move |s, value, tx| {
            f(s.downcast::<S>(), value, tx);
        }))
    }

    /// Creates a stateless handler operating only on [`Tx`].
    pub fn any(f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        Self(Rc::new(move |_, value, tx| {
            f(value, tx);
        }))
    }

    /// Creates a handler from a pre-erased [`StateAccess`] closure.
    pub fn from_erased(f: impl Fn(StateAccess<'_>, f32, &mut Tx) + 'static) -> Self {
        Self(Rc::new(f))
    }

    fn call(&self, s: StateAccess<'_>, value: f32, tx: &mut Tx) {
        (self.0)(s, value, tx);
    }
}

/// Per-instance persistent state stored in [`ep_primitives::store::WidgetStore`].
#[derive(Clone, Copy, Debug)]
struct RateRuntimeState {
    initialized: bool,
    value: f32,
    hover_value: Option<f32>,
    hover_index: Option<u32>,
    pointer_at_left_half: bool,
}

impl Default for RateRuntimeState {
    fn default() -> Self {
        Self {
            initialized: false,
            value: 0.0,
            hover_value: None,
            hover_index: None,
            pointer_at_left_half: false,
        }
    }
}

impl RateRuntimeState {
    fn new_initial(default_value: f32, max: u32) -> Self {
        let clamped = clamp_rating(default_value, max);
        Self {
            initialized: true,
            value: clamped,
            hover_value: None,
            hover_index: None,
            pointer_at_left_half: is_fractional(clamped),
        }
    }
}

#[inline]
fn clamp_rating(value: f32, max: u32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    value.clamp(0.0, max as f32)
}

#[inline]
fn is_fractional(value: f32) -> bool {
    value > 0.0 && (value - value.floor()).abs() > 1e-4
}

#[inline]
fn same_rating(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-4
}

fn format_score(value: f32) -> String {
    let clamped = if value.is_finite() { value } else { 0.0 };
    if (clamped - clamped.round()).abs() <= 1e-4 {
        format!("{}", clamped.round() as i64)
    } else {
        let raw = format!("{clamped:.2}");
        raw.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

fn apply_score_template(template: &str, value: f32) -> String {
    let formatted = format_score(value);
    if let Some(start) = template.find('{')
        && let Some(rel_end) = template[start..].find('}')
    {
        let inner = template[start + 1..start + rel_end].trim();
        if inner == "value" {
            let mut out = String::with_capacity(template.len() + formatted.len());
            out.push_str(&template[..start]);
            out.push_str(&formatted);
            out.push_str(&template[start + rel_end + 1..]);
            return out;
        }
    }
    template.replace("{value}", &formatted)
}

fn resolve_rate_text(
    display_value: f32,
    committed_value: f32,
    disabled: bool,
    show_score: bool,
    show_text: bool,
    texts: Option<&[String]>,
    score_template: &str,
    lang_tag: &str,
) -> Option<String> {
    if show_score {
        let target = if disabled { committed_value } else { display_value };
        return Some(apply_score_template(score_template, target));
    }
    if show_text {
        let idx = (display_value.ceil() as i64) - 1;
        if idx < 0 {
            return None;
        }
        let idx = idx as usize;
        if let Some(custom) = texts {
            return custom.get(idx).cloned();
        }
        let defaults = if is_zh_cn_tag(lang_tag) {
            &DEFAULT_TEXTS_ZH
        } else {
            &DEFAULT_TEXTS_EN
        };
        return defaults.get(idx).map(|s| (*s).to_owned());
    }
    None
}

fn resolve_icon_size(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Small => SMALL_RATE_ICON_SIZE,
        ComponentSize::Default | ComponentSize::Large => DEFAULT_RATE_ICON_SIZE,
    }
}

fn resolve_height(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 40.0,
        ComponentSize::Default => 32.0,
        ComponentSize::Small => 24.0,
    }
}

fn default_aria_label(lang_tag: &str) -> &'static str {
    if is_zh_cn_tag(lang_tag) {
        "评分"
    } else {
        "rating"
    }
}

/// Interactive Element Plus `2.14.10` star rating builder.
///
/// Supports controlled (`value` / `model_value`) and instance-isolated uncontrolled `WidgetStore`
/// modes, half-star precision (`allow_half`), read-only fractional display (`disabled`),
/// threshold-based `colors` / `icons`, `show_text` / `show_score`, `clearable`, keyboard stepping,
/// and `PartModifiers<RatePart>`.
#[derive(Clone)]
pub struct Rate {
    key: Option<String>,
    model_value: Option<f32>,
    default_value: f32,
    max: u32,
    low_threshold: f32,
    high_threshold: f32,
    colors: Option<RateLevels<Color>>,
    void_color: Option<Color>,
    disabled_void_color: Option<Color>,
    icons: Option<RateLevels<IconSource>>,
    void_icon: Option<IconSource>,
    disabled_void_icon: Option<IconSource>,
    disabled: Option<bool>,
    allow_half: bool,
    show_text: bool,
    show_score: bool,
    text_color: Option<Color>,
    texts: Option<Vec<String>>,
    score_template: Option<String>,
    size: Option<ComponentSize>,
    clearable: bool,
    aria_label: Option<String>,
    on_change: Option<RateChangeHandler>,
    on_update: Option<RateChangeHandler>,
    parts: PartModifiers<RatePart>,
}

impl Default for Rate {
    fn default() -> Self {
        Self::new()
    }
}

impl Rate {
    /// Creates a new `Rate` widget with official Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            model_value: None,
            default_value: 0.0,
            max: DEFAULT_RATE_MAX,
            low_threshold: DEFAULT_RATE_LOW_THRESHOLD,
            high_threshold: DEFAULT_RATE_HIGH_THRESHOLD,
            colors: None,
            void_color: None,
            disabled_void_color: None,
            icons: None,
            void_icon: None,
            disabled_void_icon: None,
            disabled: None,
            allow_half: false,
            show_text: false,
            show_score: false,
            text_color: None,
            texts: None,
            score_template: None,
            size: None,
            clearable: false,
            aria_label: None,
            on_change: None,
            on_update: None,
            parts: PartModifiers::default(),
        }
    }

    /// Assigns a stable element and `WidgetStore` key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the controlled rating value (clamped to `[0, max]`).
    pub fn value(mut self, value: f32) -> Self {
        self.model_value = Some(value);
        self
    }

    /// Alias for [`Self::value`] matching Element Plus `model-value`.
    pub fn model_value(self, value: f32) -> Self {
        self.value(value)
    }

    /// Sets the initial value when running uncontrolled in `WidgetStore`.
    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = value;
        self
    }

    /// Sets the maximum rating score (default `5`).
    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    /// Sets the inclusive upper threshold for the low level (default `2.0`).
    pub fn low_threshold(mut self, threshold: f32) -> Self {
        self.low_threshold = threshold;
        self
    }

    /// Sets the exclusive upper threshold for the medium level (default `4.0`).
    pub fn high_threshold(mut self, threshold: f32) -> Self {
        self.high_threshold = threshold;
        self
    }

    /// Sets a 3-color array `[low, medium, high]` mapped via `low_threshold` / `high_threshold`.
    pub fn colors(mut self, colors: [Color; 3]) -> Self {
        self.colors = Some(RateLevels::Array(colors));
        self
    }

    /// Sets a custom [`RateLevels<Color>`] threshold configuration.
    pub fn color_levels(mut self, levels: RateLevels<Color>) -> Self {
        self.colors = Some(levels);
        self
    }

    /// Sets an explicit color threshold map `[(threshold, excluded, color)]`.
    pub fn color_map(mut self, entries: impl IntoIterator<Item = (f32, bool, Color)>) -> Self {
        self.colors = Some(RateLevels::Map(entries.into_iter().collect()));
        self
    }

    /// Overrides the color of unselected icons (default `theme.border_color_darker`).
    pub fn void_color(mut self, color: Color) -> Self {
        self.void_color = Some(color);
        self
    }

    /// Overrides the color of unselected read-only icons (default `theme.fill_color`).
    pub fn disabled_void_color(mut self, color: Color) -> Self {
        self.disabled_void_color = Some(color);
        self
    }

    /// Sets a 3-icon array `[low, medium, high]` mapped via `low_threshold` / `high_threshold`.
    pub fn icons(mut self, icons: [impl Into<IconSource>; 3]) -> Self {
        let [low, mid, high] = icons;
        self.icons = Some(RateLevels::Array([low.into(), mid.into(), high.into()]));
        self
    }

    /// Sets a custom [`RateLevels<IconSource>`] threshold configuration.
    pub fn icon_levels(mut self, levels: RateLevels<IconSource>) -> Self {
        self.icons = Some(levels);
        self
    }

    /// Overrides the unselected icon (default official `STAR`).
    pub fn void_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.void_icon = Some(icon.into());
        self
    }

    /// Overrides the unselected read-only icon (default official `STAR_FILLED`).
    pub fn disabled_void_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.disabled_void_icon = Some(icon.into());
        self
    }

    /// Sets whether the rating is read-only / disabled. When unset, inherits `cx.field_disabled()`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Allows picking half-star values (`0.5` steps).
    pub fn allow_half(mut self, allow: bool) -> Self {
        self.allow_half = allow;
        self
    }

    /// Displays descriptive text next to the stars (ignored when `show_score` is `true`).
    pub fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Displays the numeric score formatted by `score_template`. Takes precedence over `show_text`.
    pub fn show_score(mut self, show: bool) -> Self {
        self.show_score = show;
        self
    }

    /// Overrides the text / score color (default `theme.text_color_primary`).
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Sets custom descriptive labels indexed by `ceil(value) - 1`.
    pub fn texts(mut self, texts: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.texts = Some(texts.into_iter().map(Into::into).collect());
        self
    }

    /// Sets the score display template containing `{value}` (default `"{value}"`).
    pub fn score_template(mut self, template: impl Into<String>) -> Self {
        self.score_template = Some(template.into());
        self
    }

    /// Sets the component size (`Large`, `Default`, `Small`). Inherits `cx.field_size()` when unset.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Resets the rating to `0.0` when clicking the currently selected value.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Sets the accessible label (default `"rating"` / `"评分"`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Fired when the committed rating value changes (click or keyboard step).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_change = Some(RateChangeHandler::new(f));
        self
    }

    /// Fired when the committed rating value changes, with [`Tx`] access.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, f32, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(RateChangeHandler::new_tx(f));
        self
    }

    /// Fired when the committed rating value changes without reading typed app state.
    pub fn on_change_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(RateChangeHandler::any(f));
        self
    }

    /// Sets a pre-built stateless [`RateChangeHandler`] for `change`.
    pub fn on_change_handler(mut self, handler: RateChangeHandler) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Fired whenever a star click or keyboard step emits an updated model value
    /// (mirrors Element Plus `update:modelValue`, firing even if the clicked value is unchanged).
    pub fn on_update_value<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_update = Some(RateChangeHandler::new(f));
        self
    }

    /// Sets a pre-built stateless [`RateChangeHandler`] for `update:modelValue`.
    pub fn on_update_value_handler(mut self, handler: RateChangeHandler) -> Self {
        self.on_update = Some(handler);
        self
    }

    /// Appends a modifier targeting a specific [`RatePart`].
    pub fn map_part(
        mut self,
        part: RatePart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `Rate` element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let lang_tag = cx.locale().lang_tag();
        let size = self.size.or_else(|| cx.field_size()).unwrap_or(theme.component_size);
        let disabled = self.disabled.unwrap_or_else(|| cx.field_disabled());
        let max = self.max;
        let icon_size = resolve_icon_size(size);
        let height = resolve_height(size);
        let icon_margin = DEFAULT_RATE_ICON_MARGIN;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let store_key = self.key.unwrap_or_else(|| "ep-rate".to_owned());

        let is_controlled = self.model_value.is_some();
        let controlled_state = self
            .model_value
            .map(|v| RateRuntimeState::new_initial(v, max));

        let runtime_state = if let Some(ctrl) = controlled_state {
            // Preserve live hover preview while keeping committed value strictly authoritative.
            let existing = store.get::<RateRuntimeState>(&scope, &store_key);
            let mut merged = RateRuntimeState {
                initialized: true,
                value: ctrl.value,
                hover_value: if disabled {
                    None
                } else {
                    existing.and_then(|st| st.hover_value).map(|hv| clamp_rating(hv, max))
                },
                hover_index: if disabled {
                    None
                } else {
                    existing.and_then(|st| st.hover_index).filter(|&i| i >= 1 && i <= max)
                },
                pointer_at_left_half: existing
                    .filter(|_| !disabled && self.allow_half && existing.is_some_and(|st| st.hover_index.is_some()))
                    .map_or(is_fractional(ctrl.value), |st| st.pointer_at_left_half),
            };
            if disabled && (merged.hover_index.is_some() || merged.hover_value.is_some()) {
                merged.hover_index = None;
                merged.hover_value = None;
            }
            store.set_silent(&scope, &store_key, merged);
            merged
        } else {
            let mut st = store.get_or_insert_with(&scope, &store_key, || {
                RateRuntimeState::new_initial(self.default_value, max)
            });
            let clamped = clamp_rating(st.value, max);
            if !st.initialized || !same_rating(st.value, clamped) || (disabled && st.hover_index.is_some()) {
                st.initialized = true;
                st.value = clamped;
                if disabled {
                    st.hover_index = None;
                    st.hover_value = None;
                    st.pointer_at_left_half = is_fractional(clamped);
                }
                store.set_silent(&scope, &store_key, st);
            }
            st
        };

        let committed_value = runtime_state.value;
        let display_value = if disabled {
            committed_value
        } else {
            runtime_state.hover_value.unwrap_or(committed_value)
        };
        let value_decimal = (committed_value - committed_value.floor()).clamp(0.0, 1.0);
        let default_fill = hex(0xF7BA2A);
        let active_color = self
            .colors
            .as_ref()
            .and_then(|c| c.resolve(display_value, self.low_threshold, self.high_threshold, max))
            .copied()
            .unwrap_or(default_fill);
        let void_color = self.void_color.unwrap_or(theme.border_color_darker);
        let disabled_void_color = self.disabled_void_color.unwrap_or(theme.fill_color);
        let text_color = self.text_color.unwrap_or(theme.text_color_primary);
        let outline_color = theme.primary.light_5;

        let default_active_icon = IconSource::Static(&STAR_FILLED);
        let active_icon = self
            .icons
            .as_ref()
            .and_then(|ic| ic.resolve(display_value, self.low_threshold, self.high_threshold, max))
            .unwrap_or(&default_active_icon);
        let decimal_icon = self
            .icons
            .as_ref()
            .and_then(|ic| {
                ic.resolve(
                    if disabled { committed_value } else { display_value },
                    self.low_threshold,
                    self.high_threshold,
                    max,
                )
            })
            .unwrap_or(&default_active_icon);
        let default_void_icon = if disabled {
            IconSource::Static(&STAR_FILLED)
        } else {
            IconSource::Static(&STAR)
        };
        let void_icon = if disabled {
            self.disabled_void_icon.as_ref().unwrap_or(&default_void_icon)
        } else {
            self.void_icon.as_ref().unwrap_or(&default_void_icon)
        };
        let eff_void_color = if disabled {
            disabled_void_color
        } else {
            void_color
        };

        let score_template = self
            .score_template
            .as_deref()
            .unwrap_or(DEFAULT_RATE_SCORE_TEMPLATE);
        let caption = resolve_rate_text(
            display_value,
            committed_value,
            disabled,
            self.show_score,
            self.show_text,
            self.texts.as_deref(),
            score_template,
            lang_tag,
        );

        let hover_curve = if theme.motion {
            Anim::from(Curve::tween(HOVER_SCALE_DURATION_SECS, Easing::EASE_IN_OUT))
        } else {
            Anim::INSTANT
        };

        let mut items = Vec::with_capacity(max as usize);
        for item in 1..=max {
            let item_f = item as f32;
            let show_when_disabled = disabled
                && value_decimal > 1e-4
                && (item_f - 1.0) < committed_value
                && item_f > committed_value;
            let show_when_allow_half = !disabled
                && self.allow_half
                && runtime_state.pointer_at_left_half
                && (item_f - 0.5) <= display_value
                && item_f > display_value;
            let decimal_fraction = if show_when_disabled {
                Some(value_decimal)
            } else if show_when_allow_half {
                Some(0.5)
            } else {
                None
            };
            let is_active = decimal_fraction.is_none() && item_f <= display_value + 1e-4;

            let base_icon_el = if decimal_fraction.is_some() {
                void_icon.render(cx, icon_size, eff_void_color)
            } else if is_active {
                active_icon.render(cx, icon_size, active_color)
            } else {
                void_icon.render(cx, icon_size, eff_void_color)
            };

            let mut icon_box = el()
                .key(format!("{store_key}-icon-{item}"))
                .size(icon_size, icon_size)
                .shrink_by(0.0)
                .child(base_icon_el);

            if let Some(frac) = decimal_fraction {
                let fill_w = (icon_size * frac.clamp(0.0, 1.0)).max(0.0);
                let dec_overlay = el()
                    .key(format!("{store_key}-dec-{item}"))
                    .pin(Some(0.0), Some(0.0), None, None)
                    .size(fill_w, icon_size)
                    .clip_x()
                    .child(
                        decimal_icon
                            .render(cx, icon_size, active_color)
                            .shrink_by(0.0),
                    );
                let dec_overlay = self.parts.apply_part(RatePart::Decimal, dec_overlay, theme);
                icon_box = icon_box.child(dec_overlay);
            }

            if !disabled {
                icon_box = icon_box
                    .hover_scale(RATE_HOVER_SCALE)
                    .hover_motion(hover_curve, hover_curve);
            }
            icon_box = self.parts.apply_part(RatePart::Icon, icon_box, theme);

            let mut item_el = row()
                .key(format!("{store_key}-item-{item}"))
                .w(icon_size + icon_margin)
                .h(icon_size)
                .center_y()
                .shrink_by(0.0)
                .cursor(if disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .child(icon_box);

            if !disabled {
                let allow_half = self.allow_half;
                let clearable = self.clearable;
                let st_m = store.clone();
                let sc_m = scope.clone();
                let sk_m = store_key.clone();
                item_el = item_el.on_pointer_move_local_handler(PointerHandler::from_erased(
                    move |_, ev: PointerEvent, tx: &mut Tx| {
                        let left_half = allow_half && ev.x * 2.0 <= icon_size;
                        let target_val = if left_half { item_f - 0.5 } else { item_f };
                        let mut changed = false;
                        st_m.update_in_place_silent(
                            &sc_m,
                            &sk_m,
                            RateRuntimeState::default,
                            |st| {
                                if st.hover_index != Some(item)
                                    || st.pointer_at_left_half != left_half
                                    || st.hover_value.is_none_or(|hv| !same_rating(hv, target_val))
                                {
                                    st.hover_index = Some(item);
                                    st.pointer_at_left_half = left_half;
                                    st.hover_value = Some(target_val);
                                    changed = true;
                                }
                            },
                        );
                        if changed {
                            st_m.update(&sc_m, &sk_m, RateRuntimeState::default, |_| {});
                        } else {
                            tx.live_only();
                        }
                    },
                ));

                let st_p = store.clone();
                let sc_p = scope.clone();
                let sk_p = store_key.clone();
                let on_change_p = self.on_change.clone();
                let on_update_p = self.on_update.clone();
                item_el = item_el.on_press(TxHandler::from_erased(move |mut s, tx: &mut Tx| {
                    let prev = st_p
                        .get::<RateRuntimeState>(&sc_p, &sk_p)
                        .map_or(committed_value, |st| st.value);
                    let picked = if allow_half {
                        if let Some(pt) = tx.press_point() {
                            if pt.x * 2.0 <= icon_size {
                                item_f - 0.5
                            } else {
                                item_f
                            }
                        } else {
                            st_p.get::<RateRuntimeState>(&sc_p, &sk_p)
                                .filter(|st| st.hover_index == Some(item) && st.pointer_at_left_half)
                                .map_or(item_f, |_| item_f - 0.5)
                        }
                    } else {
                        item_f
                    };
                    let next = if clearable && same_rating(picked, prev) {
                        0.0
                    } else {
                        clamp_rating(picked, max)
                    };
                    if !is_controlled {
                        st_p.update(&sc_p, &sk_p, RateRuntimeState::default, |st| {
                            st.initialized = true;
                            st.value = next;
                            st.pointer_at_left_half = is_fractional(next);
                        });
                    }
                    if let Some(cb) = &on_update_p {
                        cb.call(s.reborrow(), next, tx);
                    }
                    if !same_rating(next, prev)
                        && let Some(cb) = &on_change_p
                    {
                        cb.call(s, next, tx);
                    }
                }));
            }

            item_el = self.parts.apply_part(RatePart::Item, item_el, theme);
            items.push(item_el);
        }

        let aria_label = self
            .aria_label
            .unwrap_or_else(|| default_aria_label(lang_tag).to_owned());
        let step_f64 = if self.allow_half { 0.5 } else { 1.0 };

        let mut root = row()
            .key(store_key.clone())
            .h(height)
            .w_fit()
            .center_y()
            .role("slider")
            .label(aria_label)
            .range_value(display_value as f64, 0.0, max as f64)
            .range_step(step_f64)
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Default
            })
            .focusable(!disabled)
            .children(items);

        if let Some(label_text) = &caption {
            root = root.a11y_value(label_text.clone());
            let font = if self.show_score {
                theme.font_tabular(theme.font_size_base)
            } else {
                theme.font_base()
            };
            let caption_el = text(label_text.clone())
                .key(format!("{store_key}-text"))
                .font(font)
                .color(text_color)
                .shrink_by(0.0);
            let caption_el = self.parts.apply_part(RatePart::Text, caption_el, theme);
            root = root.child(caption_el);
        }

        if disabled {
            root = root.aria_disabled(true);
        } else {
            root = root
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, outline_color);

            let st_h = store.clone();
            let sc_h = scope.clone();
            let sk_h = store_key.clone();
            root = root.on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside: bool, tx: &mut Tx| {
                    if !inside {
                        let mut changed = false;
                        st_h.update_in_place_silent(
                            &sc_h,
                            &sk_h,
                            RateRuntimeState::default,
                            |st| {
                                if st.hover_index.is_some() || st.hover_value.is_some() {
                                    st.hover_index = None;
                                    st.hover_value = None;
                                    st.pointer_at_left_half = is_fractional(st.value);
                                    changed = true;
                                }
                            },
                        );
                        if changed {
                            st_h.update(&sc_h, &sk_h, RateRuntimeState::default, |_| {});
                        } else {
                            tx.live_only();
                        }
                    } else {
                        tx.live_only();
                    }
                },
            ));

            let step_f = if self.allow_half { 0.5 } else { 1.0 };
            let st_k = store;
            let sc_k = scope;
            let sk_k = store_key;
            let on_change_k = self.on_change;
            let on_update_k = self.on_update;
            root = root.on_key_handler(KeyHandler::from_erased(
                move |mut s, ev: &KeyEvent, tx: &mut Tx| {
                    let delta = match ev.key {
                        Key::Up | Key::Right => step_f,
                        Key::Left | Key::Down => -step_f,
                        _ => return false,
                    };
                    let prev = st_k
                        .get::<RateRuntimeState>(&sc_k, &sk_k)
                        .map_or(committed_value, |st| st.value);
                    let next = clamp_rating(prev + delta, max);
                    if same_rating(next, prev) {
                        return false;
                    }
                    if !is_controlled {
                        st_k.update(&sc_k, &sk_k, RateRuntimeState::default, |st| {
                            st.initialized = true;
                            st.value = next;
                            st.hover_value = None;
                            st.hover_index = None;
                            st.pointer_at_left_half = is_fractional(next);
                        });
                    }
                    if let Some(cb) = &on_update_k {
                        cb.call(s.reborrow(), next, tx);
                    }
                    if let Some(cb) = &on_change_k {
                        cb.call(s, next, tx);
                    }
                    tx.instant();
                    true
                },
            ));
        }

        let root = self.parts.apply_part(RatePart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::col;

    use ep_primitives::testing::RuneTestHarness;

    use super::*;

    #[test]
    fn creates_max_stars_and_sizes_match_theme_chalk() {
        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .key("rate-size-host")
                    .gap(8.0)
                    .child(Rate::new().key("r-lg").size(ComponentSize::Large).max(5).build(cx))
                    .child(Rate::new().key("r-md").size(ComponentSize::Default).max(10).build(cx))
                    .child(Rate::new().key("r-sm").size(ComponentSize::Small).max(5).build(cx))
            },
            (320.0, 160.0),
        );

        h.assert_no_duplicate_keys();
        let (lg, _) = h.presented("r-lg").expect("large rate");
        let (md, _) = h.presented("r-md").expect("default rate");
        let (sm, _) = h.presented("r-sm").expect("small rate");
        assert!((lg[3] - 40.0).abs() < 0.5, "large height: {lg:?}");
        assert!((md[3] - 32.0).abs() < 0.5, "default height: {md:?}");
        assert!((sm[3] - 24.0).abs() < 0.5, "small height: {sm:?}");
        assert!(h.presented("r-md-item-10").is_some());
        assert!(h.presented("r-md-icon-10").is_some());
        let (sm_icon, _) = h.presented("r-sm-icon-1").expect("small icon");
        assert!((sm_icon[2] - 14.0).abs() < 0.5, "small icon width: {sm_icon:?}");
        assert!(!h.runtime().animating(), "static rate must idle at 0 FPS");
    }

    #[test]
    fn click_clearable_and_change_semantics() {
        #[derive(Default)]
        struct St {
            changes: Vec<f32>,
            updates: Vec<f32>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                Rate::new()
                    .key("r-clear")
                    .default_value(4.0)
                    .clearable(true)
                    .on_change(|st: &mut St, v| st.changes.push(v))
                    .on_update_value(|st: &mut St, v| st.updates.push(v))
                    .build(cx)
            },
            (220.0, 60.0),
        );

        h.assert_no_duplicate_keys();
        // Clicking the 4th star clears 4.0 -> 0.0.
        h.click_key("r-clear-item-4");
        assert_eq!(h.state().changes, vec![0.0]);
        assert_eq!(h.state().updates, vec![0.0]);
        // Clicking the 5th star sets 5.0.
        h.click_key("r-clear-item-5");
        assert_eq!(h.state().changes, vec![0.0, 5.0]);
        // Clicking the 5th star again clears to 0.0.
        h.click_key("r-clear-item-5");
        assert_eq!(h.state().changes, vec![0.0, 5.0, 0.0]);
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn allow_half_hover_click_and_reset_on_leave() {
        #[derive(Default)]
        struct St {
            value: f32,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |st, cx| {
                col().padding(8.0).w_full().h_full().child(
                    Rate::new()
                        .key("r-half")
                        .value(st.value)
                        .allow_half(true)
                        .show_score(true)
                        .on_change(|st: &mut St, v| st.value = v)
                        .build(cx),
                )
            },
            (320.0, 120.0),
        );

        let (item2, _) = h.presented("r-half-item-2").expect("star 2");
        // Move to left half of star 2 -> preview 1.5 with decimal overlay.
        h.runtime_mut().pointer_move(item2[0] + 4.0, item2[1] + item2[3] * 0.5);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(
            h.presented("r-half-dec-2").is_some(),
            "half-star overlay must render when hovering left half"
        );
        // Move away -> clears preview back to 0.0.
        h.runtime_mut().pointer_move(300.0, 100.0);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.presented("r-half-dec-2").is_none());

        // Click left half of star 2 -> commits 1.5.
        h.runtime_mut().pointer_move(item2[0] + 4.0, item2[1] + item2[3] * 0.5);
        h.pump_frames(1, 1.0 / 60.0);
        h.runtime_mut().pointer_down(item2[0] + 4.0, item2[1] + item2[3] * 0.5);
        h.runtime_mut().pointer_up(item2[0] + 4.0, item2[1] + item2[3] * 0.5);
        h.pump_frames(2, 1.0 / 60.0);
        assert!((h.state().value - 1.5).abs() < 1e-4, "got {}", h.state().value);
        assert!(h.presented("r-half-dec-2").is_some());
    }

    #[test]
    fn disabled_readonly_renders_exact_fractional_decimal_and_ignores_input() {
        #[derive(Default)]
        struct St {
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                Rate::new()
                    .key("r-ro")
                    .value(3.7)
                    .disabled(true)
                    .show_score(true)
                    .score_template("{value} points")
                    .on_change(|st: &mut St, _| st.changes += 1)
                    .build(cx)
            },
            (260.0, 60.0),
        );

        let (dec, _) = h.presented("r-ro-dec-4").expect("fractional overlay on star 4");
        let expected_w = DEFAULT_RATE_ICON_SIZE * 0.7;
        assert!(
            (dec[2] - expected_w).abs() < 0.75,
            "expected decimal width ~{expected_w}, got {}",
            dec[2]
        );
        h.click_key("r-ro-item-1");
        assert_eq!(h.state().changes, 0);
        assert!(h.presented("r-ro-text").is_some());
        assert!(!h.runtime().animating());
    }

    #[test]
    fn keyboard_arrows_step_and_clamp() {
        #[derive(Default)]
        struct St {
            value: f32,
        }

        let mut h = RuneTestHarness::new(
            St { value: 1.0 },
            |st, cx| {
                Rate::new()
                    .key("r-kb")
                    .value(st.value)
                    .allow_half(true)
                    .max(2)
                    .on_change(|st: &mut St, v| st.value = v)
                    .build(cx)
            },
            (220.0, 60.0),
        );

        h.press_key(Key::Tab);
        h.pump_frames(1, 1.0 / 60.0);
        h.press_key(Key::Right);
        h.pump_frames(1, 1.0 / 60.0);
        assert!((h.state().value - 1.5).abs() < 1e-4);
        h.press_key(Key::Up);
        h.pump_frames(1, 1.0 / 60.0);
        assert!((h.state().value - 2.0).abs() < 1e-4);
        // Clamped at max (2.0).
        h.press_key(Key::Right);
        h.pump_frames(1, 1.0 / 60.0);
        assert!((h.state().value - 2.0).abs() < 1e-4);
        h.press_key(Key::Left);
        h.pump_frames(1, 1.0 / 60.0);
        assert!((h.state().value - 1.5).abs() < 1e-4);
    }

    #[test]
    fn threshold_resolution_and_text_score_helpers() {
        let levels = RateLevels::Array([
            hex(0x99A9BF),
            hex(0xF7BA2A),
            hex(0xFF9900),
        ]);
        assert_eq!(levels.resolve(0.0, 2.0, 4.0, 5), Some(&hex(0x99A9BF)));
        assert_eq!(levels.resolve(2.0, 2.0, 4.0, 5), Some(&hex(0x99A9BF)));
        assert_eq!(levels.resolve(2.5, 2.0, 4.0, 5), Some(&hex(0xF7BA2A)));
        assert_eq!(levels.resolve(3.5, 2.0, 4.0, 5), Some(&hex(0xF7BA2A)));
        assert_eq!(levels.resolve(4.0, 2.0, 4.0, 5), Some(&hex(0xFF9900)));
        assert_eq!(levels.resolve(5.0, 2.0, 4.0, 5), Some(&hex(0xFF9900)));

        assert_eq!(apply_score_template("{value} points", 3.7), "3.7 points");
        assert_eq!(apply_score_template("{ value } pts", 4.0), "4 pts");
        assert_eq!(
            resolve_rate_text(4.0, 4.0, false, false, true, None, "{value}", "en-US"),
            Some("Satisfied".to_owned())
        );
        assert_eq!(
            resolve_rate_text(5.0, 5.0, false, false, true, None, "{value}", "zh-CN"),
            Some("惊喜".to_owned())
        );
    }
}
