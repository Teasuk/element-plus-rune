//! Element Plus `2.14.10` `Badge` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/badge/` and
//! `.ref/element-plus/packages/theme-chalk/src/badge.scss`.
//!
//! Official `theme-chalk` `$badge` tokens (`packages/theme-chalk/src/common/var.scss`):
//! - `bg-color`: `--el-color-danger` (`#F56C6C`)
//! - `radius`: `10px`
//! - `font-size`: `12px`
//! - `padding`: `6px`
//! - `size`: `18px`
//! - `border`: `1px solid var(--el-bg-color)`
//! - `is-dot`: `8px × 8px` colored dot (rendered via borderless even-parity [`ConcentricRing`])
//! - `is-fixed`: `top: 0`, `right: calc(1px + size / 2)` (`10px`, or `5px` for `is-dot`),
//!   `transform: translateY(-50%) translateX(100%)`, offset via `margin-right: -offset[0]` and
//!   `margin-top: offset[1]`.

use std::rc::Rc;

use rune::{Color, El, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{ConcentricRing, Slot};
use ep_tokens::theme::ElTheme;

/// Official Element Plus `$badge.size` (`18px`).
pub const BADGE_SIZE: f32 = 18.0;
/// Official Element Plus `$badge.radius` (`10px`).
pub const BADGE_RADIUS: f32 = 10.0;
/// Official Element Plus `$badge.font-size` (`12px`).
pub const BADGE_FONT_SIZE: f32 = 12.0;
/// Logical line height centered inside the `18px` pill after `1px` top/bottom border.
pub const BADGE_LINE_HEIGHT: f32 = 16.0;
/// Official Element Plus `$badge.padding` (`6px` horizontal).
pub const BADGE_PADDING_X: f32 = 6.0;
/// Official Element Plus badge border thickness (`1px`).
pub const BADGE_BORDER_WIDTH: f32 = 1.0;
/// Official Element Plus `is-fixed` right inset (`calc(1px + size / 2) = 10px`).
pub const BADGE_FIXED_RIGHT: f32 = BADGE_BORDER_WIDTH + BADGE_SIZE * 0.5;
/// Official Element Plus `is-dot` inner colored circle diameter (`8px`).
pub const BADGE_DOT_SIZE: f32 = 8.0;
/// Outer diameter for the `is-dot` [`ConcentricRing`] (`8px` core + `1px` ring per side = `10px`).
pub const BADGE_DOT_OUTER_SIZE: f32 = BADGE_DOT_SIZE + BADGE_BORDER_WIDTH * 2.0;
/// Official Element Plus `is-fixed.is-dot` right inset (`5px`, centering the `10px` dot on corner).
pub const BADGE_DOT_FIXED_RIGHT: f32 = 5.0;
/// Paint order keeping the floating badge above the wrapped child.
const BADGE_PAINT_ORDER: i16 = 10;

/// Semantic badge color type matching Element Plus `BadgeProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BadgeType {
    Primary,
    Success,
    Warning,
    #[default]
    Danger,
    Info,
}

impl BadgeType {
    /// Canonical Element Plus type name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }

    /// Resolves the solid badge fill color from `theme`.
    pub fn bg_color(self, theme: &ElTheme) -> Color {
        match self {
            Self::Primary => theme.primary.base,
            Self::Success => theme.success.base,
            Self::Warning => theme.warning.base,
            Self::Danger => theme.danger.base,
            Self::Info => theme.info.base,
        }
    }
}

/// Display value matching Element Plus `BadgeProps['value']` (`string | number`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BadgeValue {
    Number(i64),
    Text(String),
}

impl Default for BadgeValue {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

impl From<i32> for BadgeValue {
    #[inline]
    fn from(v: i32) -> Self {
        Self::Number(i64::from(v))
    }
}

impl From<i64> for BadgeValue {
    #[inline]
    fn from(v: i64) -> Self {
        Self::Number(v)
    }
}

impl From<isize> for BadgeValue {
    #[inline]
    fn from(v: isize) -> Self {
        Self::Number(v as i64)
    }
}

impl From<u32> for BadgeValue {
    #[inline]
    fn from(v: u32) -> Self {
        Self::Number(i64::from(v))
    }
}

impl From<u64> for BadgeValue {
    #[inline]
    fn from(v: u64) -> Self {
        Self::Number(i64::try_from(v).unwrap_or(i64::MAX))
    }
}

impl From<usize> for BadgeValue {
    #[inline]
    fn from(v: usize) -> Self {
        Self::Number(i64::try_from(v).unwrap_or(i64::MAX))
    }
}

impl From<&str> for BadgeValue {
    #[inline]
    fn from(v: &str) -> Self {
        Self::Text(v.to_owned())
    }
}

impl From<String> for BadgeValue {
    #[inline]
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

impl From<&String> for BadgeValue {
    #[inline]
    fn from(v: &String) -> Self {
        Self::Text(v.clone())
    }
}

enum BadgeContentSlot {
    Static(Slot),
    WithValue(Rc<dyn Fn(&str, &UiCtx) -> El>),
}

/// Element Plus `Badge` builder (`<el-badge>`).
///
/// Wrap a target element via [`Self::child`] for `is-fixed` top-right badge positioning, or omit
/// [`Self::child`] to render a standalone inline badge pill/dot.
pub struct Badge {
    key: Option<String>,
    value: BadgeValue,
    max: i64,
    is_dot: bool,
    hidden: bool,
    badge_type: BadgeType,
    show_zero: bool,
    color: Option<Color>,
    ring_color: Option<Color>,
    offset: [f32; 2],
    child: Option<El>,
    content_slot: Option<BadgeContentSlot>,
}

impl Default for Badge {
    fn default() -> Self {
        Self::new()
    }
}

impl Badge {
    /// Creates a new `Badge` with Element Plus defaults (`value = ""`, `max = 99`,
    /// `type = Danger`, `show_zero = true`, `offset = [0, 0]`).
    pub fn new() -> Self {
        Self {
            key: None,
            value: BadgeValue::default(),
            max: 99,
            is_dot: false,
            hidden: false,
            badge_type: BadgeType::Danger,
            show_zero: true,
            color: None,
            ring_color: None,
            offset: [0.0, 0.0],
            child: None,
            content_slot: None,
        }
    }

    /// Sets the stable element key (`"{key}/anchor"`, `"{key}/content"`, `"{key}/ring"` derived).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the display value (`Number` or `Text`).
    pub fn value(mut self, value: impl Into<BadgeValue>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the maximum numeric value; shows `{max}+` when a numeric `value` exceeds `max`.
    pub fn max(mut self, max: i64) -> Self {
        self.max = max;
        self
    }

    /// Renders a compact `8px` status dot instead of text content.
    pub fn is_dot(mut self, is_dot: bool) -> Self {
        self.is_dot = is_dot;
        self
    }

    /// Hides the badge indicator while keeping any wrapped [`Self::child`] mounted.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Sets the semantic [`BadgeType`] (defaults to [`BadgeType::Danger`]).
    pub fn badge_type(mut self, ty: BadgeType) -> Self {
        self.badge_type = ty;
        self
    }

    /// Shorthand for [`BadgeType::Primary`].
    pub fn primary(self) -> Self {
        self.badge_type(BadgeType::Primary)
    }

    /// Shorthand for [`BadgeType::Success`].
    pub fn success(self) -> Self {
        self.badge_type(BadgeType::Success)
    }

    /// Shorthand for [`BadgeType::Warning`].
    pub fn warning(self) -> Self {
        self.badge_type(BadgeType::Warning)
    }

    /// Shorthand for [`BadgeType::Danger`].
    pub fn danger(self) -> Self {
        self.badge_type(BadgeType::Danger)
    }

    /// Shorthand for [`BadgeType::Info`].
    pub fn info(self) -> Self {
        self.badge_type(BadgeType::Info)
    }

    /// Controls whether numeric `0` is displayed (defaults to `true`).
    pub fn show_zero(mut self, show_zero: bool) -> Self {
        self.show_zero = show_zero;
        self
    }

    /// Overrides the badge background color (takes precedence over [`Self::badge_type`]).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the `1px` outer border / dot ring color (defaults to `theme.bg_color`).
    pub fn ring_color(mut self, color: Color) -> Self {
        self.ring_color = Some(color);
        self
    }

    /// Sets `[x, y]` offset in logical pixels relative to the default badge position.
    /// Non-finite components sanitize to `0.0`.
    pub fn offset(mut self, x: f32, y: f32) -> Self {
        self.offset = [sanitize_offset(x), sanitize_offset(y)];
        self
    }

    /// Wraps a target element (`default` slot) and positions the badge fixed at its top-right.
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Sets a static custom `#content` slot rendered inside the badge pill.
    pub fn content(mut self, slot: impl Into<Slot>) -> Self {
        self.content_slot = Some(BadgeContentSlot::Static(slot.into()));
        self
    }

    /// Sets a value-aware custom `#content="{ value }"` renderer mirroring Element Plus `2.9.1+`.
    pub fn content_with(mut self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self {
        self.content_slot = Some(BadgeContentSlot::WithValue(Rc::new(f)));
        self
    }

    /// Returns the formatted badge text matching Element Plus `computed content`.
    pub fn resolved_content(&self) -> String {
        if self.is_dot {
            return String::new();
        }
        match &self.value {
            BadgeValue::Number(n) => {
                if self.max < *n {
                    format!("{}+", self.max)
                } else {
                    n.to_string()
                }
            }
            BadgeValue::Text(s) => s.clone(),
        }
    }

    /// Returns whether the badge indicator should be rendered.
    ///
    /// Mirrors Element Plus `v-if="!hidden && (content || isDot || $slots.content)"` combined with
    /// the `.is-hide-zero` (`!showZero && value === 0`) visibility rule.
    pub fn is_visible(&self) -> bool {
        if self.hidden {
            return false;
        }
        if !self.show_zero && matches!(self.value, BadgeValue::Number(0)) {
            return false;
        }
        !self.resolved_content().is_empty() || self.is_dot || self.content_slot.is_some()
    }

    /// Builds the `Badge` element using the active theme and context.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let content_text = self.resolved_content();
        let visible = self.is_visible();
        let bg = self
            .color
            .unwrap_or_else(|| self.badge_type.bg_color(theme));
        let ring = self.ring_color.unwrap_or(theme.bg_color);
        let [ox, oy] = self.offset;

        let sup = visible.then(|| self.build_indicator(&content_text, bg, ring, cx));

        let mut root = row().w_fit().center_y();
        if let Some(ref k) = self.key {
            root = root.key(k.clone());
        }

        match (self.child, sup) {
            (Some(child), Some(indicator)) => {
                let right_base = if self.is_dot {
                    BADGE_DOT_FIXED_RIGHT
                } else {
                    BADGE_FIXED_RIGHT
                };
                // Zero-sized anchor placed at CSS `top: oy; right: right_base - ox` so a
                // non-shrinking flex child extends rightwards and centers vertically around `oy`
                // — exact equivalent of `transform: translateY(-50%) translateX(100%)` for any
                // dynamic text or custom slot width.
                let mut anchor = row()
                    .pin(None, Some(oy), Some(right_base - ox), None)
                    .size(0.0, 0.0)
                    .justify_start()
                    .center_y()
                    .paint_order(BADGE_PAINT_ORDER)
                    .child(indicator);
                if let Some(ref k) = self.key {
                    anchor = anchor.key(format!("{k}/anchor"));
                }
                root.child(child).child(anchor)
            }
            (Some(child), None) => root.child(child),
            (None, Some(mut indicator)) => {
                if ox != 0.0 || oy != 0.0 {
                    indicator = indicator.offset(ox, oy);
                }
                root.child(indicator)
            }
            (None, None) => root,
        }
    }

    fn build_indicator(&self, content_text: &str, bg: Color, ring: Color, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let content_key = self.key.as_ref().map(|k| format!("{k}/content"));

        if self.is_dot {
            let mut ring_el =
                ConcentricRing::with_inner_size(BADGE_DOT_OUTER_SIZE, BADGE_DOT_SIZE, ring, bg);
            if let Some(ref k) = self.key {
                ring_el = ring_el.key(format!("{k}/ring"));
            }
            let mut dot = row()
                .size(BADGE_DOT_OUTER_SIZE, BADGE_DOT_OUTER_SIZE)
                .shrink_by(0.0)
                .center()
                .role("status")
                .label("badge dot")
                .child(ring_el.build());
            if let Some(k) = content_key {
                dot = dot.key(k);
            }
            return dot;
        }

        let font = theme.font_tabular(BADGE_FONT_SIZE).lh(BADGE_LINE_HEIGHT);
        let inner = match &self.content_slot {
            Some(BadgeContentSlot::Static(slot)) => {
                slot.render_styled(cx, font, theme.color_white)
            }
            Some(BadgeContentSlot::WithValue(f)) => f(content_text, cx),
            None => text(content_text.to_owned())
                .font(font)
                .color(theme.color_white),
        };

        let mut pill = row()
            .h(BADGE_SIZE)
            .min_w(BADGE_SIZE)
            .px(BADGE_PADDING_X)
            .radius(BADGE_RADIUS)
            .fill(bg)
            .border(BADGE_BORDER_WIDTH, ring)
            .border_layout()
            .w_fit()
            .shrink_by(0.0)
            .center()
            .role("status")
            .child(inner);
        if !content_text.is_empty() {
            pill = pill.label(content_text.to_owned());
        }
        if let Some(k) = content_key {
            pill = pill.key(k);
        }
        pill
    }
}

#[inline]
fn sanitize_offset(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, el};

    use super::*;
    use ep_tokens::types::{hex, to_hex};

    fn find_el<'a>(elements: &'a [rune::ElementInfo], key: &str) -> Option<&'a rune::ElementInfo> {
        elements
            .iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn mount_and_frame(view: fn(&(), &mut Cx<()>) -> El, w: f32, h: f32) -> Runtime<()> {
        let mut rt = Runtime::new((), view, (w, h), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        let _ = rt.frame(1.0 / 60.0);
        rt
    }

    #[test]
    fn resolved_content_numbers_max_text_and_dot() {
        assert_eq!(Badge::new().value(80).resolved_content(), "80");
        assert_eq!(Badge::new().value(99).max(99).resolved_content(), "99");
        assert_eq!(Badge::new().value(200).max(99).resolved_content(), "99+");
        assert_eq!(Badge::new().value(100).max(10).resolved_content(), "10+");
        assert_eq!(Badge::new().value(0).max(-1).resolved_content(), "-1+");
        assert_eq!(Badge::new().value("new").resolved_content(), "new");
        assert_eq!(Badge::new().value("99").max(10).resolved_content(), "99");
        assert_eq!(Badge::new().value(12).is_dot(true).resolved_content(), "");
        assert_eq!(Badge::new().resolved_content(), "");
    }

    #[test]
    fn visibility_rules_match_element_plus() {
        assert!(!Badge::new().is_visible());
        assert!(Badge::new().value(10).is_visible());
        assert!(!Badge::new().value(10).hidden(true).is_visible());
        assert!(Badge::new().value(0).show_zero(true).is_visible());
        assert!(!Badge::new().value(0).show_zero(false).is_visible());
        assert!(Badge::new().value(1).show_zero(false).is_visible());
        assert!(!Badge::new().value(0).max(-1).show_zero(false).is_visible());
        assert!(Badge::new().is_dot(true).is_visible());
        assert!(!Badge::new().is_dot(true).hidden(true).is_visible());
        assert!(Badge::new().content("custom").is_visible());
        assert!(!Badge::new().content("custom").hidden(true).is_visible());
    }

    #[test]
    fn badge_type_colors_match_theme_chalk_light_and_dark() {
        for theme in [ElTheme::light(), ElTheme::dark()] {
            assert_eq!(to_hex(BadgeType::Primary.bg_color(&theme)), to_hex(theme.primary.base));
            assert_eq!(to_hex(BadgeType::Success.bg_color(&theme)), to_hex(theme.success.base));
            assert_eq!(to_hex(BadgeType::Warning.bg_color(&theme)), to_hex(theme.warning.base));
            assert_eq!(to_hex(BadgeType::Danger.bg_color(&theme)), to_hex(theme.danger.base));
            assert_eq!(to_hex(BadgeType::Info.bg_color(&theme)), to_hex(theme.info.base));
        }
        assert_eq!(BadgeType::default(), BadgeType::Danger);
        assert_eq!(BadgeType::Primary.as_str(), "primary");
        assert_eq!(BadgeType::Info.as_str(), "info");
    }

    #[test]
    fn color_and_nan_offset_sanitization() {
        let custom = hex(0x008000);
        let ring = hex(0x112233);
        let b = Badge::new()
            .value(1)
            .color(custom)
            .ring_color(ring)
            .offset(f32::NAN, f32::INFINITY);
        assert_eq!(b.color, Some(custom));
        assert_eq!(b.ring_color, Some(ring));
        assert_eq!(b.offset, [0.0, 0.0]);
    }

    #[test]
    fn standalone_and_fixed_runtime_layout() {
        let rt = mount_and_frame(
            |_, _| {
                let theme = ElTheme::light();
                let cx = UiCtx::standalone(&theme);
                col()
                    .padding(40.0)
                    .gap(40.0)
                    .child(Badge::new().key("standalone").value(80).build(&cx))
                    .child(
                        Badge::new()
                            .key("fixed")
                            .value(1)
                            .child(el().key("btn-fixed").size(80.0, 32.0))
                            .build(&cx),
                    )
                    .child(
                        Badge::new()
                            .key("offset")
                            .value(1)
                            .offset(10.0, 5.0)
                            .child(el().key("btn-offset").size(80.0, 32.0))
                            .build(&cx),
                    )
                    .child(
                        Badge::new()
                            .key("dot")
                            .is_dot(true)
                            .success()
                            .child(el().key("btn-dot").size(80.0, 32.0))
                            .build(&cx),
                    )
                    .child(
                        Badge::new()
                            .key("hidden")
                            .value(12)
                            .hidden(true)
                            .child(el().key("btn-hidden").size(80.0, 32.0))
                            .build(&cx),
                    )
                    .child(
                        Badge::new()
                            .key("hide-zero")
                            .value(0)
                            .show_zero(false)
                            .child(el().key("btn-zero").size(80.0, 32.0))
                            .build(&cx),
                    )
            },
            320.0,
            600.0,
        );
        let elems = rt.elements();

        let standalone = find_el(&elems, "standalone/content").expect("standalone badge");
        assert_eq!(standalone.role, "status");
        assert_eq!(standalone.label.as_deref(), Some("80"));
        assert!((standalone.rect[3] - BADGE_SIZE).abs() < 0.5);

        let btn_fixed = find_el(&elems, "btn-fixed").expect("btn-fixed");
        let fixed = find_el(&elems, "fixed/content").expect("fixed badge");
        let expected_left = btn_fixed.rect[0] + btn_fixed.rect[2] - BADGE_FIXED_RIGHT;
        let expected_cy = btn_fixed.rect[1];
        assert!(
            (fixed.rect[0] - expected_left).abs() < 0.6,
            "fixed left={} expected={expected_left}",
            fixed.rect[0]
        );
        assert!(
            ((fixed.rect[1] + fixed.rect[3] * 0.5) - expected_cy).abs() < 0.6,
            "fixed cy={} expected={expected_cy}",
            fixed.rect[1] + fixed.rect[3] * 0.5
        );

        let btn_offset = find_el(&elems, "btn-offset").expect("btn-offset");
        let offset_el = find_el(&elems, "offset/content").expect("offset badge");
        assert!(
            (offset_el.rect[0] - (btn_offset.rect[0] + btn_offset.rect[2] - BADGE_FIXED_RIGHT + 10.0))
                .abs()
                < 0.6
        );
        assert!(
            ((offset_el.rect[1] + offset_el.rect[3] * 0.5) - (btn_offset.rect[1] + 5.0)).abs() < 0.6
        );

        let btn_dot = find_el(&elems, "btn-dot").expect("btn-dot");
        let dot = find_el(&elems, "dot/content").expect("dot badge");
        assert!((dot.rect[2] - BADGE_DOT_OUTER_SIZE).abs() < 0.5);
        assert!((dot.rect[3] - BADGE_DOT_OUTER_SIZE).abs() < 0.5);
        let dot_cx = dot.rect[0] + dot.rect[2] * 0.5;
        let dot_cy = dot.rect[1] + dot.rect[3] * 0.5;
        assert!((dot_cx - (btn_dot.rect[0] + btn_dot.rect[2])).abs() < 0.6);
        assert!((dot_cy - btn_dot.rect[1]).abs() < 0.6);
        assert!(find_el(&elems, "dot/ring").is_some());

        assert!(find_el(&elems, "btn-hidden").is_some());
        assert!(find_el(&elems, "hidden/content").is_none());

        assert!(find_el(&elems, "btn-zero").is_some());
        assert!(find_el(&elems, "hide-zero/content").is_none());
    }

    #[test]
    fn custom_content_with_slot_renders() {
        let rt = mount_and_frame(
            |_, _| {
                let theme = ElTheme::light();
                let cx = UiCtx::standalone(&theme);
                Badge::new()
                    .key("custom")
                    .value(99)
                    .content_with(|val, _| {
                        el().key("custom-inner").size(24.0, 12.0).label(format!("*{val}"))
                    })
                    .build(&cx)
            },
            200.0,
            100.0,
        );
        let elems = rt.elements();
        assert!(find_el(&elems, "custom/content").is_some());
        let inner = find_el(&elems, "custom-inner").expect("custom slot child");
        assert_eq!(inner.label.as_deref(), Some("*99"));
    }
}
