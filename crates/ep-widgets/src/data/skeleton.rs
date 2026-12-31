//! Element Plus `2.14.10` `Skeleton` & `SkeletonItem` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/skeleton/src/{skeleton,skeleton-item}.{ts,vue}`,
//! `.ref/element-plus/packages/theme-chalk/src/{skeleton,skeleton-item}.scss`,
//! `.ref/element-plus/packages/theme-chalk/src/common/var.scss` (`$skeleton`),
//! and `.ref/element-plus/packages/hooks/use-throttle-render/index.ts`.
//!
//! Invariants:
//! - **Strict `0 FPS` idle**: when `!animated || !loading || !theme.motion`, no clocked shader or
//!   animation loop is attached; placeholder items render as static solid `theme.fill_color` boxes.
//! - **Official shimmer curve**: when `animated && loading && theme.motion`, a lazy
//!   `OnceLock<ShaderSpec>` WGSL fragment shader draws the exact Element Plus `90deg`
//!   `25% / 37% / 63%` `400%`-wide sweep over `1.4s` with CSS `ease` (`0.25, 0.1, 0.25, 1.0`).
//! - **Pure `ep_primitives` dependency**: depends only on `ep_primitives`, `ep_tokens`, and `rune`
//!   (`data = ["basic"]`), using [`ep_primitives::core_icons::PICTURE_FILLED`] for `Image` items.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use rune::{Color, El, ElementShader, ShaderSpec, ShaderUniforms, col, el, row};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::PICTURE_FILLED;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::PartModifiers;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::linear_to_srgb;

/// Default avatar/circle placeholder diameter matching Element Plus `--el-skeleton-circle-size`
/// (derived from `--el-avatar-size: 40px`).
pub const DEFAULT_CIRCLE_SIZE: f32 = 40.0;

/// Default placeholder bar height matching Element Plus `.el-skeleton__item { height: 16px }`.
pub const DEFAULT_ITEM_HEIGHT: f32 = 16.0;

/// Default vertical spacing between skeleton rows matching Element Plus
/// `.el-skeleton__paragraph { margin-top: 16px }`.
pub const DEFAULT_ROW_GAP: f32 = 16.0;

/// Default button placeholder width matching Element Plus `.el-skeleton__button { width: 64px }`.
pub const DEFAULT_BUTTON_WIDTH: f32 = 64.0;

/// Default button placeholder height matching Element Plus `.el-skeleton__button { height: 40px }`.
pub const DEFAULT_BUTTON_HEIGHT: f32 = 40.0;

/// Default width ratio for `.el-skeleton__p.is-first` (`33%`).
pub const FIRST_LINE_WIDTH_FRAC: f32 = 0.33;

/// Default width ratio for `.el-skeleton__p.is-last` (`61%`).
pub const LAST_LINE_WIDTH_FRAC: f32 = 0.61;

/// Default fallback height for `SkeletonVariant::Image` when callers omit an explicit height.
pub const DEFAULT_IMAGE_HEIGHT: f32 = 120.0;

/// Default fallback icon size for `SkeletonVariant::Image` when container dimensions are fluid.
pub const DEFAULT_IMAGE_ICON_SIZE: f32 = 36.0;

/// Default icon size ratio matching Element Plus `.el-skeleton__image svg { width: 22%; height: 22% }`.
pub const IMAGE_ICON_RATIO: f32 = 0.22;

/// Shimmer sweep period matching Element Plus `el-skeleton-loading 1.4s ease infinite`.
pub const DEFAULT_SHIMMER_PERIOD_SECS: f32 = 1.4;

/// Default number of paragraph rows matching Element Plus `skeletonProps.rows` (`3`).
pub const DEFAULT_ROWS: usize = 3;

/// Default repetition count matching Element Plus `skeletonProps.count` (`1`).
pub const DEFAULT_COUNT: usize = 1;

const SKELETON_SHIMMER_WGSL: &str = r#"
fn css_ease_x(t: f32) -> f32 {
    let u = 1.0 - t;
    return 3.0 * u * u * t * 0.25 + 3.0 * u * t * t * 0.25 + t * t * t;
}

fn css_ease_y(t: f32) -> f32 {
    let u = 1.0 - t;
    return 3.0 * u * u * t * 0.1 + 3.0 * u * t * t * 1.0 + t * t * t;
}

fn css_ease_dx(t: f32) -> f32 {
    let u = 1.0 - t;
    return 3.0 * u * u * 0.25 + 6.0 * u * t * (0.25 - 0.25) + 3.0 * t * t * (1.0 - 0.25);
}

fn css_ease(x_raw: f32) -> f32 {
    let x = clamp(x_raw, 0.0, 1.0);
    if (x <= 0.0) { return 0.0; }
    if (x >= 1.0) { return 1.0; }
    var t = x;
    for (var i = 0u; i < 6u; i = i + 1u) {
        let err = css_ease_x(t) - x;
        let dx = css_ease_dx(t);
        if (abs(dx) < 1e-5) { break; }
        t = clamp(t - err / dx, 0.0, 1.0);
    }
    return clamp(css_ease_y(t), 0.0, 1.0);
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let base_c = u_rune.params[0u];
    let to_c = u_rune.params[1u];
    let period = max(u_rune.params[2u].x, 0.1);

    let phase = fract(u_rune.time / period);
    let eased = css_ease(phase);
    // CSS background-size: 400% 100%, background-position: 100% -> 0%
    let bg_pos = 1.0 - eased;
    let g = (in.uv.x + 3.0 * bg_pos) * 0.25;

    // linear-gradient(90deg, skeleton-color 25%, skeleton-to-color 37%, skeleton-color 63%)
    var w = 0.0;
    if (g >= 0.25 && g < 0.37) {
        w = (g - 0.25) / 0.12;
    } else if (g >= 0.37 && g <= 0.63) {
        w = 1.0 - (g - 0.37) / 0.26;
    }
    let mixed = mix(base_c, to_c, clamp(w, 0.0, 1.0));
    return rune_from_srgb(mixed);
}
"#;

static SKELETON_SHIMMER_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

/// Returns the shared WGSL [`ShaderSpec`] for the animated [`Skeleton`] shimmer wave.
/// Only attached to elements when `animated && loading && theme.motion`.
pub fn skeleton_shimmer_shader_spec() -> ShaderSpec {
    SKELETON_SHIMMER_SHADER
        .get_or_init(|| ShaderSpec::new(SKELETON_SHIMMER_WGSL))
        .clone()
}

/// Official Element Plus `2.14.10` `SkeletonItem` variant (`skeleton-item.ts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SkeletonVariant {
    P,
    #[default]
    Text,
    H1,
    H3,
    Caption,
    Button,
    Image,
    Circle,
    Rect,
}

impl SkeletonVariant {
    /// Returns the official Element Plus variant identifier string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::P => "p",
            Self::Text => "text",
            Self::H1 => "h1",
            Self::H3 => "h3",
            Self::Caption => "caption",
            Self::Button => "button",
            Self::Image => "image",
            Self::Circle => "circle",
            Self::Rect => "rect",
        }
    }
}

/// Mirrors Element Plus `ThrottleType` (`{ leading?: number; trailing?: number; initVal?: boolean } | number`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonThrottle {
    /// Numeric delay in milliseconds applied to entering the loading state (`leading`).
    /// Leaving loading (`loading = false`) switches immediately to `false`.
    Delay(u32),
    /// Detailed leading/trailing delay and initial rendered loading state (`initVal`).
    Options {
        leading: Option<u32>,
        trailing: Option<u32>,
        init_val: bool,
    },
}

impl SkeletonThrottle {
    /// Creates a numeric leading delay matching `:throttle="ms"`.
    pub const fn ms(delay_ms: u32) -> Self {
        Self::Delay(delay_ms)
    }

    /// Creates a leading-only throttle config with explicit `initVal`.
    pub const fn leading(leading_ms: u32, init_val: bool) -> Self {
        Self::Options {
            leading: Some(leading_ms),
            trailing: None,
            init_val,
        }
    }

    /// Creates a full leading/trailing/initVal throttle config.
    pub const fn options(
        leading: Option<u32>,
        trailing: Option<u32>,
        init_val: bool,
    ) -> Self {
        Self::Options {
            leading,
            trailing,
            init_val,
        }
    }

    /// Returns the initial rendered loading state (`initVal`, `false` for numeric `Delay`).
    pub const fn initial_value(self) -> bool {
        match self {
            Self::Delay(_) => false,
            Self::Options { init_val, .. } => init_val,
        }
    }

    /// Returns the leading delay in milliseconds, if configured.
    pub const fn leading_ms(self) -> Option<u32> {
        match self {
            Self::Delay(ms) => Some(ms),
            Self::Options { leading, .. } => leading,
        }
    }

    /// Returns the trailing delay in milliseconds, if configured.
    pub const fn trailing_ms(self) -> Option<u32> {
        match self {
            Self::Delay(_) => None,
            Self::Options { trailing, .. } => trailing,
        }
    }
}

/// Deterministic mirror of Element Plus `useThrottleRender` for evaluating `uiLoading` from
/// `loading`, optional `throttle`, and elapsed milliseconds since the last transition.
pub fn resolve_throttled_loading(
    loading: bool,
    throttle: Option<SkeletonThrottle>,
    elapsed_ms: Option<u64>,
) -> bool {
    let Some(cfg) = throttle else {
        return loading;
    };
    if matches!(cfg, SkeletonThrottle::Delay(0)) {
        return loading;
    }
    let Some(elapsed) = elapsed_ms else {
        return cfg.initial_value();
    };
    if loading {
        match cfg.leading_ms() {
            Some(delay) if delay > 0 && elapsed < u64::from(delay) => cfg.initial_value(),
            _ => true,
        }
    } else {
        match cfg.trailing_ms() {
            Some(delay) if delay > 0 && elapsed < u64::from(delay) => true,
            _ => false,
        }
    }
}

/// Semantic sub-parts of [`Skeleton`] customizable via [`PartModifiers<SkeletonPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonPart {
    Root,
    Group,
}

/// Semantic sub-parts of [`SkeletonItem`] customizable via [`PartModifiers<SkeletonItemPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonItemPart {
    Root,
    Icon,
}

/// Element Plus `2.14.10` `SkeletonItem` placeholder primitive.
pub struct SkeletonItem {
    key: Option<String>,
    variant: SkeletonVariant,
    animated: bool,
    width: Option<f32>,
    width_frac: Option<f32>,
    height: Option<f32>,
    size: Option<f32>,
    radius: Option<f32>,
    is_first: bool,
    is_last: bool,
    margin_left: Option<f32>,
    margin_right: Option<f32>,
    icon_size: Option<f32>,
    bg_color: Option<Color>,
    to_color: Option<Color>,
    icon_color: Option<Color>,
    parts: PartModifiers<SkeletonItemPart>,
}

impl Default for SkeletonItem {
    fn default() -> Self {
        Self::new()
    }
}

impl SkeletonItem {
    /// Creates a [`SkeletonItem`] with default variant [`SkeletonVariant::Text`].
    pub fn new() -> Self {
        Self {
            key: None,
            variant: SkeletonVariant::Text,
            animated: false,
            width: None,
            width_frac: None,
            height: None,
            size: None,
            radius: None,
            is_first: false,
            is_last: false,
            margin_left: None,
            margin_right: None,
            icon_size: None,
            bg_color: None,
            to_color: None,
            icon_color: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a [`SkeletonItem`] with the specified [`SkeletonVariant`].
    pub fn with_variant(variant: SkeletonVariant) -> Self {
        Self::new().variant(variant)
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the placeholder variant (`p`, `text`, `h1`, `h3`, `caption`, `button`, `image`,
    /// `circle`, `rect`).
    pub fn variant(mut self, variant: SkeletonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Enables or disables the shimmer animation shader for this item.
    /// When `false` (or when `theme.motion == false`), renders a static fill at `0 FPS`.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = sanitize_positive(width);
        self.width_frac = None;
        self
    }

    /// Sets a fractional width relative to the parent (`0.0..=1.0`, e.g. `0.5` for `50%`).
    pub fn width_frac(mut self, frac: f32) -> Self {
        if frac.is_finite() && frac >= 0.0 {
            self.width_frac = Some(frac.clamp(0.0, 1.0));
            self.width = None;
        }
        self
    }

    /// Sets an explicit height in logical points.
    pub fn height(mut self, height: f32) -> Self {
        self.height = sanitize_positive(height);
        self
    }

    /// Sets equal width and height in logical points (ideal for `Circle` or square `Image`).
    pub fn size(mut self, size: f32) -> Self {
        self.size = sanitize_positive(size);
        self
    }

    /// Overrides the corner radius in logical points.
    pub fn radius(mut self, radius: f32) -> Self {
        if radius.is_finite() && radius >= 0.0 {
            self.radius = Some(radius);
        }
        self
    }

    /// Applies `.el-skeleton__p.is-first` width (`33%`) when variant is `P`.
    pub fn is_first(mut self, first: bool) -> Self {
        self.is_first = first;
        self
    }

    /// Applies `.el-skeleton__p.is-last` width (`61%`) when variant is `P`.
    pub fn is_last(mut self, last: bool) -> Self {
        self.is_last = last;
        self
    }

    /// Sets left margin in logical points.
    pub fn ml(mut self, margin: f32) -> Self {
        if margin.is_finite() && margin >= 0.0 {
            self.margin_left = Some(margin);
        }
        self
    }

    /// Sets right margin in logical points.
    pub fn mr(mut self, margin: f32) -> Self {
        if margin.is_finite() && margin >= 0.0 {
            self.margin_right = Some(margin);
        }
        self
    }

    /// Overrides the centered icon size for [`SkeletonVariant::Image`].
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = sanitize_positive(size);
        self
    }

    /// Overrides `--el-skeleton-color` (defaults to `theme.fill_color`).
    pub fn bg_color(mut self, color: Color) -> Self {
        self.bg_color = Some(color);
        self
    }

    /// Overrides `--el-skeleton-to-color` (defaults to `theme.fill_color_darker`).
    pub fn to_color(mut self, color: Color) -> Self {
        self.to_color = Some(color);
        self
    }

    /// Overrides the placeholder icon tint for [`SkeletonVariant::Image`]
    /// (defaults to `theme.border_color`, matching `--el-svg-monochrome-grey`).
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Attaches a [`PartModifiers<SkeletonItemPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<SkeletonItemPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`SkeletonItemPart`].
    pub fn part(
        mut self,
        part: SkeletonItemPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Resolves the logical height used by this item for the given [`ElTheme`].
    pub fn resolved_height(&self, theme: &ElTheme) -> f32 {
        if let Some(h) = self.height {
            return h;
        }
        if let Some(s) = self.size {
            return s;
        }
        match self.variant {
            SkeletonVariant::Circle => DEFAULT_CIRCLE_SIZE,
            SkeletonVariant::Button => DEFAULT_BUTTON_HEIGHT,
            SkeletonVariant::Text => theme.font_size_small,
            SkeletonVariant::Caption => theme.font_size_extra_small,
            SkeletonVariant::H1 => theme.font_size_extra_large,
            SkeletonVariant::H3 => theme.font_size_large,
            SkeletonVariant::Image => DEFAULT_IMAGE_HEIGHT,
            SkeletonVariant::P | SkeletonVariant::Rect => DEFAULT_ITEM_HEIGHT,
        }
    }

    /// Resolves the corner radius used by this item for the given [`ElTheme`].
    pub fn resolved_radius(&self, theme: &ElTheme) -> f32 {
        if let Some(r) = self.radius {
            return r;
        }
        match self.variant {
            SkeletonVariant::Circle => self.resolved_height(theme) * 0.5,
            SkeletonVariant::Button => 4.0,
            SkeletonVariant::Image => 0.0,
            SkeletonVariant::P
            | SkeletonVariant::Text
            | SkeletonVariant::H1
            | SkeletonVariant::H3
            | SkeletonVariant::Caption
            | SkeletonVariant::Rect => theme.border_radius_base,
        }
    }

    fn resolve_image_icon_size(&self, theme: &ElTheme) -> f32 {
        if let Some(sz) = self.icon_size {
            return sz;
        }
        let h = self.resolved_height(theme);
        let base_dim = match (self.width.or(self.size), h) {
            (Some(w), h) => w.min(h),
            (None, h) => h,
        };
        if self.width.is_some() || self.size.is_some() || self.height.is_some() {
            (base_dim * IMAGE_ICON_RATIO).clamp(12.0, 96.0)
        } else {
            DEFAULT_IMAGE_ICON_SIZE
        }
    }

    /// Builds the `SkeletonItem` against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let base_color = self.bg_color.unwrap_or(theme.fill_color);
        let highlight_color = self.to_color.unwrap_or(theme.fill_color_darker);
        let icon_color = self.icon_color.unwrap_or(theme.border_color);
        let should_animate = self.animated && theme.motion;

        let h = self.resolved_height(theme);
        let radius = self.resolved_radius(theme);

        let mut node = el().h(h).radius(radius).shrink_by(0.0).a11y_hidden();

        // Width resolution matching `skeleton-item.scss`.
        if let Some(w) = self.width {
            node = node.w(w);
        } else if let Some(f) = self.width_frac {
            node = node.w_frac(f);
        } else if let Some(s) = self.size {
            node = node.w(s);
        } else {
            node = match self.variant {
                SkeletonVariant::Circle => node.w(DEFAULT_CIRCLE_SIZE),
                SkeletonVariant::Button => node.w(DEFAULT_BUTTON_WIDTH),
                SkeletonVariant::P if self.is_first => node.w_frac(FIRST_LINE_WIDTH_FRAC),
                SkeletonVariant::P if self.is_last => node.w_frac(LAST_LINE_WIDTH_FRAC),
                SkeletonVariant::P
                | SkeletonVariant::Text
                | SkeletonVariant::H1
                | SkeletonVariant::H3
                | SkeletonVariant::Caption
                | SkeletonVariant::Image
                | SkeletonVariant::Rect => node.w_full(),
            };
        }

        if let Some(ml) = self.margin_left {
            node = node.ml(ml);
        }
        if let Some(mr) = self.margin_right {
            node = node.mr(mr);
        }
        if let Some(k) = &self.key {
            node = node.key(k.clone());
        }

        if self.variant == SkeletonVariant::Image {
            node = node.center().clip_soft(0.0);
            if should_animate {
                let mut bg = el()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radius)
                    .fill(base_color)
                    .shader(shimmer_shader(base_color, highlight_color));
                if let Some(k) = &self.key {
                    bg = bg.key(format!("{k}/shimmer"));
                }
                node = node.child(bg);
            } else {
                node = node.fill(base_color);
            }

            let icon_px = self.resolve_image_icon_size(theme);
            let mut icon = ElIcon::new(&PICTURE_FILLED)
                .size(icon_px)
                .color(icon_color)
                .build(cx);
            if let Some(k) = &self.key {
                icon = icon.key(format!("{k}/icon"));
            }
            let icon = self.parts.apply_part(SkeletonItemPart::Icon, icon, theme);
            node = node.child(icon);
        } else {
            node = node.fill(base_color);
            if should_animate {
                node = node.shader(shimmer_shader(base_color, highlight_color));
            }
        }

        let node = self.parts.apply_part(SkeletonItemPart::Root, node, theme);
        self.parts.apply_root(node, theme)
    }
}

type TemplateBuilderFn = Box<dyn Fn(&UiCtx, usize, bool) -> El>;

/// Element Plus `2.14.10` `Skeleton` loading placeholder container.
pub struct Skeleton {
    key: Option<String>,
    animated: bool,
    count: usize,
    rows: usize,
    loading: bool,
    throttle: Option<SkeletonThrottle>,
    elapsed_ms: Option<u64>,
    circle_size: Option<f32>,
    row_gap: f32,
    group_gap: f32,
    horizontal: bool,
    width: Option<f32>,
    template: Option<El>,
    template_builder: Option<TemplateBuilderFn>,
    child: Option<El>,
    parts: PartModifiers<SkeletonPart>,
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl Skeleton {
    /// Creates a [`Skeleton`] matching Element Plus `2.14.10` defaults
    /// (`animated = false`, `count = 1`, `rows = 3`, `loading = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            animated: false,
            count: DEFAULT_COUNT,
            rows: DEFAULT_ROWS,
            loading: true,
            throttle: None,
            elapsed_ms: None,
            circle_size: None,
            row_gap: DEFAULT_ROW_GAP,
            group_gap: DEFAULT_ROW_GAP,
            horizontal: false,
            width: None,
            template: None,
            template_builder: None,
            child: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Enables or disables the shimmer animation across placeholder items.
    /// Defaults to `false` so resting pages stay at strict `0 FPS` idle.
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// How many fake placeholder groups to render (defaults to `1`).
    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    /// Number of paragraph rows in the default template (defaults to `3`, yielding
    /// `1` first line + `rows` paragraph lines = `4` items total).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }

    /// Whether to display the skeleton placeholder (`true`) or the real `child` content (`false`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Configures rendering throttle (`Delay(ms)` or `Options { leading, trailing, init_val }`).
    pub fn throttle(mut self, throttle: SkeletonThrottle) -> Self {
        self.throttle = Some(throttle);
        self
    }

    /// Supplies elapsed milliseconds since the last `loading` transition for deterministic
    /// [`resolve_throttled_loading`] evaluation without idle background polling.
    pub fn throttle_elapsed_ms(mut self, elapsed_ms: u64) -> Self {
        self.elapsed_ms = Some(elapsed_ms);
        self
    }

    /// Convenience override matching `--el-skeleton-circle-size` metadata on the container.
    pub fn circle_size(mut self, size: f32) -> Self {
        self.circle_size = sanitize_positive(size);
        self
    }

    /// Vertical gap between default skeleton rows in logical points (`16.0` by default).
    pub fn row_gap(mut self, gap: f32) -> Self {
        if gap.is_finite() && gap >= 0.0 {
            self.row_gap = gap;
        }
        self
    }

    /// Gap between repeated groups when `count > 1` (`16.0` by default).
    pub fn group_gap(mut self, gap: f32) -> Self {
        if gap.is_finite() && gap >= 0.0 {
            self.group_gap = gap;
        }
        self
    }

    /// Lays out repeated groups horizontally (matching Element Plus `rendering-with-data.vue`
    /// `style="display: flex; gap: 8px"`).
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Sets an explicit container width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = sanitize_positive(width);
        self
    }

    /// Supplies a single custom placeholder template slot (`#template`).
    /// For `count > 1` or animation-aware templates, prefer [`Self::template_builder`].
    pub fn template(mut self, template: El) -> Self {
        self.template = Some(template);
        self.template_builder = None;
        self
    }

    /// Supplies a factory rendering the `#template` slot for each repeated item `0..count`,
    /// receiving `(cx, index, animated)`.
    pub fn template_builder(
        mut self,
        builder: impl Fn(&UiCtx, usize, bool) -> El + 'static,
    ) -> Self {
        self.template_builder = Some(Box::new(builder));
        self.template = None;
        self
    }

    /// Supplies the real content rendered when `loading == false` (`#default`).
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Attaches a [`PartModifiers<SkeletonPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<SkeletonPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`SkeletonPart`].
    pub fn part(
        mut self,
        part: SkeletonPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Returns the configured circle diameter override, or [`DEFAULT_CIRCLE_SIZE`] (`40.0`).
    pub fn resolved_circle_size(&self) -> f32 {
        self.circle_size.unwrap_or(DEFAULT_CIRCLE_SIZE)
    }

    /// Evaluates whether the skeleton placeholder should currently render (`uiLoading`).
    pub fn ui_loading(&self) -> bool {
        resolve_throttled_loading(self.loading, self.throttle, self.elapsed_ms)
    }

    /// Builds the `Skeleton` component against the unified [`UiCtx`].
    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let ui_loading = self.ui_loading();
        let key_prefix = self.key.clone();
        let kp = key_prefix.as_deref();

        if !ui_loading {
            if let Some(real) = self.child.take() {
                return real;
            }
            let mut empty = el();
            if let Some(k) = kp {
                empty = empty.key(k.to_owned());
            }
            return empty;
        }

        let effective_animated = self.animated && theme.motion;
        let mut root = if self.horizontal {
            row().gap(self.group_gap).items_start()
        } else {
            col().gap(self.group_gap)
        }
        .min_w(0.0)
        .role("status")
        .label(cx.locale().common.loading.clone());

        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        if let Some(k) = kp {
            root = root.key(k.to_owned());
        }

        if let Some(builder) = self.template_builder.take() {
            for i in 0..self.count {
                let mut item = builder(cx, i, effective_animated);
                if self.horizontal {
                    item = item.grow(1.0).min_w(0.0);
                }
                root = root.child(item);
            }
        } else if let Some(tpl) = self.template.take() {
            if self.count > 0 {
                root = root.child(tpl);
            }
        } else {
            for i in 0..self.count {
                let mut group = col().w_full().min_w(0.0).gap(self.row_gap);
                if let Some(k) = kp {
                    group = group.key(format!("{k}/g{i}"));
                }

                let mut first = SkeletonItem::with_variant(SkeletonVariant::P)
                    .is_first(true)
                    .animated(effective_animated);
                if let Some(k) = kp {
                    first = first.key(format!("{k}/g{i}/first"));
                }
                group = group.child(first.build(cx));

                for r in 0..self.rows {
                    let is_last = r + 1 == self.rows && self.rows > 1;
                    let mut p = SkeletonItem::with_variant(SkeletonVariant::P)
                        .is_last(is_last)
                        .animated(effective_animated);
                    if let Some(k) = kp {
                        p = p.key(format!("{k}/g{i}/r{r}"));
                    }
                    group = group.child(p.build(cx));
                }

                let group = self.parts.apply_part(SkeletonPart::Group, group, theme);
                root = root.child(group);
            }
        }

        let root = self.parts.apply_part(SkeletonPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[inline]
fn shimmer_shader(base_color: Color, to_color: Color) -> ElementShader {
    let uniforms = ShaderUniforms::new()
        .vec4(color_to_srgb_vec4(base_color))
        .vec4(color_to_srgb_vec4(to_color))
        .vec4([DEFAULT_SHIMMER_PERIOD_SECS, 0.0, 0.0, 0.0]);
    ElementShader::new(skeleton_shimmer_shader_spec())
        .uniforms(uniforms)
        .clock(true)
}

#[inline]
fn color_to_srgb_vec4(c: Color) -> [f32; 4] {
    [
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
        c.a.clamp(0.0, 1.0),
    ]
}

#[inline]
fn sanitize_positive(v: f32) -> Option<f32> {
    (v.is_finite() && v > 0.0).then_some(v)
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, text};

    use super::*;
    use ep_primitives::app_root::configure_cx;
    use ep_primitives::testing::assertions::assert_no_duplicate_keys;

    fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
    }

    #[derive(Clone)]
    struct TestState {
        animated: bool,
        loading: bool,
        rows: usize,
        count: usize,
        motion: bool,
        dark: bool,
    }

    impl TestState {
        fn new(animated: bool, loading: bool) -> Self {
            Self {
                animated,
                loading,
                rows: DEFAULT_ROWS,
                count: DEFAULT_COUNT,
                motion: true,
                dark: false,
            }
        }
    }

    fn make_theme(st: &TestState) -> ElTheme {
        let mut theme = if st.dark {
            ElTheme::dark()
        } else {
            ElTheme::light()
        };
        theme.motion = st.motion;
        theme
    }

    fn view_default(st: &TestState, cx: &mut Cx<TestState>) -> El {
        let theme = make_theme(st);
        configure_cx(cx, &theme);
        let ui = UiCtx::standalone(&theme);
        Skeleton::new()
            .key("sk")
            .animated(st.animated)
            .loading(st.loading)
            .rows(st.rows)
            .count(st.count)
            .child(text("Real content").key("real-content"))
            .build(&ui)
    }

    #[test]
    fn default_renders_first_plus_rows_and_unique_keys() {
        let st = TestState::new(false, true);
        let mut rt = Runtime::new(st, view_default, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);

        assert_no_duplicate_keys(&rt);
        assert!(find_el(&rt, "sk/g0/first").is_some());
        assert!(find_el(&rt, "sk/g0/r0").is_some());
        assert!(find_el(&rt, "sk/g0/r1").is_some());
        assert!(find_el(&rt, "sk/g0/r2").is_some());
        assert!(find_el(&rt, "sk/g0/r3").is_none());
        assert!(find_el(&rt, "real-content").is_none());

        // Official widths: first = 33%, middle = 100%, last = 61%.
        let first_w = find_el(&rt, "sk/g0/first").unwrap().rect[2];
        let mid_w = find_el(&rt, "sk/g0/r0").unwrap().rect[2];
        let last_w = find_el(&rt, "sk/g0/r2").unwrap().rect[2];
        assert!((first_w - 640.0 * 0.33).abs() < 2.0, "first_w={first_w}");
        assert!((mid_w - 640.0).abs() < 2.0, "mid_w={mid_w}");
        assert!((last_w - 640.0 * 0.61).abs() < 2.0, "last_w={last_w}");
    }

    #[test]
    fn count_and_rows_match_official_spec() {
        let mut st = TestState::new(false, true);
        st.count = 2;
        st.rows = 4;
        let mut rt = Runtime::new(st, view_default, (600.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);

        assert_no_duplicate_keys(&rt);
        for g in 0..2 {
            assert!(find_el(&rt, &format!("sk/g{g}/first")).is_some());
            for r in 0..4 {
                assert!(find_el(&rt, &format!("sk/g{g}/r{r}")).is_some());
            }
            assert!(find_el(&rt, &format!("sk/g{g}/r4")).is_none());
        }

        // Single paragraph row (`rows == 1`) does NOT shrink to 61% (`item === rows && rows > 1`).
        let mut st_one = TestState::new(false, true);
        st_one.rows = 1;
        let mut rt_one = Runtime::new(st_one, view_default, (500.0, 300.0), Env::new(true, 1.0));
        rt_one.frame(0.0);
        let r0_w = find_el(&rt_one, "sk/g0/r0").unwrap().rect[2];
        assert!((r0_w - 500.0).abs() < 2.0, "rows=1 should be full width, got {r0_w}");
    }

    #[test]
    fn loading_false_renders_child_only() {
        let st = TestState::new(true, false);
        let mut rt = Runtime::new(st, view_default, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);

        assert!(find_el(&rt, "real-content").is_some());
        assert!(find_el(&rt, "sk/g0/first").is_none());
        assert!(!rt.animating(), "loading=false must stay 0 FPS idle even when animated=true");
        assert!(rt.next_wake().is_none(), "loading=false must schedule no wake timer");
    }

    #[test]
    fn strict_zero_fps_idle_when_not_animated_or_reduced_motion() {
        // Case 1: animated=false, loading=true
        let st_static = TestState::new(false, true);
        let mut rt_static = Runtime::new(st_static, view_default, (640.0, 480.0), Env::new(true, 1.0));
        for _ in 0..4 {
            rt_static.frame(0.016);
        }
        assert!(!rt_static.animating(), "animated=false must stay 0 FPS idle");
        assert!(rt_static.next_wake().is_none(), "animated=false must have no next_wake");

        // Case 2: animated=true, loading=true, reduced motion (theme.motion=false)
        let mut st_rm = TestState::new(true, true);
        st_rm.motion = false;
        let mut rt_rm = Runtime::new(st_rm, view_default, (640.0, 480.0), Env::new(true, 1.0));
        for _ in 0..4 {
            rt_rm.frame(0.016);
        }
        assert!(!rt_rm.animating(), "reduced motion must stay 0 FPS idle");
        assert!(rt_rm.next_wake().is_none(), "reduced motion must have no next_wake");
    }

    #[test]
    fn animated_loading_requests_shader_clock_frame() {
        let st = TestState::new(true, true);
        let mut rt = Runtime::new(st, view_default, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);
        assert!(
            rt.animating() || rt.next_wake().is_some(),
            "animated=true with loading=true and motion=true must drive shimmer clock"
        );
    }

    #[test]
    fn all_variants_build_with_official_dimensions() {
        let theme = ElTheme::light();
        let ui = UiCtx::standalone(&theme);

        assert!((Skeleton::new().resolved_circle_size() - DEFAULT_CIRCLE_SIZE).abs() < 1e-4);
        assert!((Skeleton::new().circle_size(100.0).resolved_circle_size() - 100.0).abs() < 1e-4);

        let variants = [
            (SkeletonVariant::P, DEFAULT_ITEM_HEIGHT),
            (SkeletonVariant::Text, theme.font_size_small),
            (SkeletonVariant::H1, theme.font_size_extra_large),
            (SkeletonVariant::H3, theme.font_size_large),
            (SkeletonVariant::Caption, theme.font_size_extra_small),
            (SkeletonVariant::Button, DEFAULT_BUTTON_HEIGHT),
            (SkeletonVariant::Image, DEFAULT_IMAGE_HEIGHT),
            (SkeletonVariant::Circle, DEFAULT_CIRCLE_SIZE),
            (SkeletonVariant::Rect, DEFAULT_ITEM_HEIGHT),
        ];

        for (variant, expected_h) in variants {
            let item = SkeletonItem::with_variant(variant);
            assert!(
                (item.resolved_height(&theme) - expected_h).abs() < 1e-4,
                "variant {variant:?} height mismatch"
            );
            let _built = item.key(format!("v-{}", variant.as_str())).build(&ui);
        }

        // Verify Image variant mounts both icon and container cleanly.
        let mut rt = Runtime::new(
            (),
            |_, cx| {
                let th = ElTheme::light();
                configure_cx(cx, &th);
                let ui_cx = UiCtx::standalone(&th);
                SkeletonItem::with_variant(SkeletonVariant::Image)
                    .key("img")
                    .size(200.0)
                    .animated(false)
                    .build(&ui_cx)
            },
            (320.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(find_el(&rt, "img").is_some());
        assert!(find_el(&rt, "img/icon").is_some());
        assert!(!rt.animating());
    }

    #[test]
    fn template_and_template_builder_work_across_counts() {
        let mut rt = Runtime::new(
            (),
            |_, cx| {
                let th = ElTheme::light();
                configure_cx(cx, &th);
                let ui_cx = UiCtx::standalone(&th);
                col()
                    .gap(8.0)
                    .child(
                        Skeleton::new()
                            .key("single-tpl")
                            .template(text("Custom template").key("single-tpl/node"))
                            .build(&ui_cx),
                    )
                    .child(
                        Skeleton::new()
                            .key("multi-tpl")
                            .count(3)
                            .horizontal(true)
                            .template_builder(|_, idx, _| {
                                text(format!("Slot {idx}")).key(format!("slot-{idx}"))
                            })
                            .build(&ui_cx),
                    )
            },
            (640.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(find_el(&rt, "single-tpl/node").is_some());
        assert!(find_el(&rt, "slot-0").is_some());
        assert!(find_el(&rt, "slot-1").is_some());
        assert!(find_el(&rt, "slot-2").is_some());
    }

    #[test]
    fn throttle_resolution_matches_use_throttle_render() {
        // Numeric delay: initVal=false, holds false until leading elapsed, exits immediately.
        let delay = SkeletonThrottle::ms(500);
        assert!(!resolve_throttled_loading(true, Some(delay), None));
        assert!(!resolve_throttled_loading(true, Some(delay), Some(200)));
        assert!(resolve_throttled_loading(true, Some(delay), Some(500)));
        assert!(!resolve_throttled_loading(false, Some(delay), Some(0)));

        // Object { leading: 500, initVal: true }
        let init_true = SkeletonThrottle::leading(500, true);
        assert!(resolve_throttled_loading(true, Some(init_true), None));
        assert!(resolve_throttled_loading(true, Some(init_true), Some(200)));
        assert!(!resolve_throttled_loading(false, Some(init_true), Some(0)));

        // Object { leading: 500, trailing: 500, initVal: true }
        let both = SkeletonThrottle::options(Some(500), Some(500), true);
        assert!(resolve_throttled_loading(true, Some(both), Some(100)));
        assert!(resolve_throttled_loading(false, Some(both), Some(250)));
        assert!(!resolve_throttled_loading(false, Some(both), Some(500)));
    }

    #[test]
    fn dark_theme_renders_without_panics_and_stays_idle() {
        let mut st = TestState::new(false, true);
        st.dark = true;
        let mut rt = Runtime::new(st, view_default, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(find_el(&rt, "sk").is_some());
        assert!(!rt.animating());
        assert!(rt.next_wake().is_none());
    }
}
