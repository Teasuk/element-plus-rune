//! Polymorphic icon source (`IconSource`) supporting compile-time static icons,
//! runtime-owned vector icons (`rune::OwnedIcon` / `Arc<rune::Icon>`), and custom renderers.

use std::fmt;
use std::rc::Rc;
use std::sync::Arc;

use rune::{Color, El, Icon, OwnedIcon, SvgDiagnostic};

use crate::context::UiCtx;

type CustomIconFn = Rc<dyn Fn(&UiCtx, f32, Color) -> El>;

/// Polymorphic icon input accepted by `element-plus-rune` components.
///
/// Supports:
/// - [`IconSource::Static`] (`&'static rune::Icon`): zero-allocation fast path compatible with
///   every built-in icon constant (`ep_primitives::icons::PLUS`, etc.).
/// - [`IconSource::Dynamic`] (`rune::OwnedIcon`): runtime-constructed or plugin-loaded SVG icons
///   (including `From<Arc<rune::Icon>>` and sanitized untrusted SVGs via
///   [`Self::from_restricted_svg`]) rasterized cleanly through Rune's vector icon pipeline without
///   `Box::leak`.
/// - [`IconSource::Custom`]: arbitrary element closure receiving `(&UiCtx, size, color)`.
#[derive(Clone)]
pub enum IconSource {
    /// Static compile-time icon catalog reference (zero heap allocation).
    Static(&'static Icon),
    /// Runtime-owned vector icon backed by `Arc<str>` name and SVG body (`rune::OwnedIcon`).
    Dynamic(OwnedIcon),
    /// Arbitrary custom icon element builder `(&UiCtx, size, color) -> El`.
    Custom(CustomIconFn),
}

impl fmt::Debug for IconSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(ic) => f.debug_tuple("IconSource::Static").field(&ic.name).finish(),
            Self::Dynamic(ow) => f.debug_tuple("IconSource::Dynamic").field(&ow.name()).finish(),
            Self::Custom(_) => f.write_str("IconSource::Custom(<fn>)"),
        }
    }
}

impl PartialEq for IconSource {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Static(a), Self::Static(b)) => std::ptr::eq(*a, *b),
            (Self::Dynamic(a), Self::Dynamic(b)) => a == b,
            (Self::Custom(a), Self::Custom(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
            _ => false,
        }
    }
}

impl From<&'static Icon> for IconSource {
    #[inline]
    fn from(icon: &'static Icon) -> Self {
        Self::Static(icon)
    }
}

impl From<&&'static Icon> for IconSource {
    #[inline]
    fn from(icon: &&'static Icon) -> Self {
        Self::Static(icon)
    }
}

impl From<Arc<Icon>> for IconSource {
    #[inline]
    fn from(icon: Arc<Icon>) -> Self {
        Self::Dynamic(OwnedIcon::from_parts(icon.name, icon.view, icon.body))
    }
}

impl From<Icon> for IconSource {
    #[inline]
    fn from(icon: Icon) -> Self {
        Self::Dynamic(OwnedIcon::from_parts(icon.name, icon.view, icon.body))
    }
}

impl From<OwnedIcon> for IconSource {
    #[inline]
    fn from(icon: OwnedIcon) -> Self {
        Self::Dynamic(icon)
    }
}

impl From<&OwnedIcon> for IconSource {
    #[inline]
    fn from(icon: &OwnedIcon) -> Self {
        Self::Dynamic(icon.clone())
    }
}

impl From<rune::IconSource> for IconSource {
    #[inline]
    fn from(src: rune::IconSource) -> Self {
        match src {
            rune::IconSource::Static(ic) => Self::Static(ic),
            rune::IconSource::Dynamic(ow) => Self::Dynamic(ow),
        }
    }
}

impl IconSource {
    /// Constructs an [`IconSource::Dynamic`] from trusted SVG markup on a square `0 0 view view`
    /// viewBox.
    pub fn from_parts(name: impl Into<Arc<str>>, view: f32, body: impl Into<Arc<str>>) -> Self {
        Self::Dynamic(OwnedIcon::from_parts(name, view, body))
    }

    /// Constructs an [`IconSource::Dynamic`] whose `body` is a root `<svg viewBox="...">...</svg>`
    /// document.
    pub fn svg(name: impl Into<Arc<str>>, body: impl Into<Arc<str>>) -> Self {
        Self::Dynamic(OwnedIcon::svg(name, body))
    }

    /// Validates an untrusted runtime SVG string through Rune's restricted SVG sanitizer before
    /// constructing [`IconSource::Dynamic`].
    pub fn from_restricted_svg(
        name: impl Into<Arc<str>>,
        raw_svg: &str,
    ) -> Result<Self, SvgDiagnostic> {
        OwnedIcon::from_restricted_svg(name, raw_svg).map(Self::Dynamic)
    }

    /// Constructs an [`IconSource::Custom`] from a context-aware element closure.
    pub fn custom(render: impl Fn(&UiCtx, f32, Color) -> El + 'static) -> Self {
        Self::Custom(Rc::new(render))
    }

    /// Returns `true` if backed by [`Self::Static`].
    pub const fn is_static(&self) -> bool {
        matches!(self, Self::Static(_))
    }

    /// Returns `true` if backed by [`Self::Dynamic`].
    pub const fn is_dynamic(&self) -> bool {
        matches!(self, Self::Dynamic(_))
    }

    /// Returns `true` if backed by [`Self::Custom`].
    pub const fn is_custom(&self) -> bool {
        matches!(self, Self::Custom(_))
    }

    /// Borrowed static icon if this is [`Self::Static`].
    pub const fn as_static(&self) -> Option<&'static Icon> {
        match self {
            Self::Static(ic) => Some(ic),
            _ => None,
        }
    }

    /// Borrowed dynamic [`OwnedIcon`] if this is [`Self::Dynamic`].
    pub const fn as_dynamic(&self) -> Option<&OwnedIcon> {
        match self {
            Self::Dynamic(ow) => Some(ow),
            _ => None,
        }
    }

    /// Icon catalog/debug name when backed by [`Self::Static`] or [`Self::Dynamic`].
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Static(ic) => Some(ic.name),
            Self::Dynamic(ow) => Some(ow.name()),
            Self::Custom(_) => None,
        }
    }

    /// Underlying SVG markup when backed by [`Self::Static`] or [`Self::Dynamic`].
    pub fn body(&self) -> Option<&str> {
        match self {
            Self::Static(ic) => Some(ic.body),
            Self::Dynamic(ow) => Some(ow.body()),
            Self::Custom(_) => None,
        }
    }

    /// Renders this icon at `size` logical points in `color` using `cx`.
    pub fn render(&self, cx: &UiCtx, size: f32, color: Color) -> El {
        match self {
            Self::Static(ic) => rune::icon(*ic, size).color(color),
            Self::Dynamic(ow) => rune::icon(ow.clone(), size).color(color),
            Self::Custom(f) => f(cx, size, color),
        }
    }

    /// Renders this icon at `size` logical points using `cx.theme().text_color_regular`.
    pub fn render_themed(&self, cx: &UiCtx, size: f32) -> El {
        self.render(cx, size, cx.theme().text_color_regular)
    }

    /// Renders this icon with an optional ancestor hover-group color (`El::group_color`).
    pub fn render_with_group_color(
        &self,
        cx: &UiCtx,
        size: f32,
        color: Color,
        group_color: Option<Color>,
    ) -> El {
        let el = self.render(cx, size, color);
        match (self, group_color) {
            (Self::Static(_) | Self::Dynamic(_), Some(gc)) => el.group_color(gc),
            _ => el,
        }
    }
}

#[cfg(test)]
mod tests {
    use rune::text::OwnedIconCoverage;
    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use crate::icons::PLUS;
    use ep_tokens::theme::ElTheme;

    #[test]
    fn static_arc_owned_and_custom_icons_convert_and_rasterize() {
        let theme = ElTheme::light();
        let cx = UiCtx::standalone(&theme);

        // Static &'static Icon -> Static variant
        let s: IconSource = (&PLUS).into();
        assert!(s.is_static());
        assert_eq!(s.name(), Some(PLUS.name));

        // Arc<rune::Icon> -> Dynamic variant
        let arc_ic = Arc::new(Icon {
            name: "arc-badge",
            view: 16.0,
            body: r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"#,
        });
        let d: IconSource = arc_ic.into();
        assert!(d.is_dynamic());
        assert_eq!(d.name(), Some("arc-badge"));
        let owned = d.as_dynamic().expect("OwnedIcon");
        assert!(owned.coverage(16).iter().any(|&px| px > 0));

        // Restricted untrusted SVG -> Dynamic variant
        let svg_src = IconSource::from_restricted_svg(
            "plugin-star",
            r#"<svg viewBox="0 0 16 16"><path d="M8 1l2 5h5l-4 3 1.5 5L8 11l-4.5 3L5 9 1 6h5z" fill="currentColor"/></svg>"#,
        )
        .expect("valid restricted svg");
        assert!(svg_src.is_dynamic());
        assert!(
            svg_src
                .as_dynamic()
                .unwrap()
                .coverage(16)
                .iter()
                .any(|&px| px > 0)
        );

        // Custom closure variant
        let c = IconSource::custom(|ctx, size, color| {
            rune::el()
                .key("custom-icon-box")
                .size(size, size)
                .fill(color)
                .radius(ctx.theme().border_radius_small)
        });
        assert!(c.is_custom());
        assert_eq!(c.name(), None);

        // Render all three inside a headless Runtime without panic or duplicate keys
        struct IconTestState {
            cx: UiCtx,
            static_ic: IconSource,
            dynamic_ic: IconSource,
            custom_ic: IconSource,
        }
        fn view(st: &IconTestState, _: &mut Cx<IconTestState>) -> El {
            col()
                .key("icon-row")
                .size(120.0, 40.0)
                .child(
                    st.static_ic
                        .render(&st.cx, 16.0, st.cx.theme().text_color_regular)
                        .key("ic-static"),
                )
                .child(
                    st.dynamic_ic
                        .render(&st.cx, 16.0, st.cx.theme().primary.base)
                        .key("ic-dynamic"),
                )
                .child(st.custom_ic.render(&st.cx, 16.0, st.cx.theme().danger.base))
        }
        let state = IconTestState {
            cx,
            static_ic: s,
            dynamic_ic: d,
            custom_ic: c,
        };
        let mut rt = Runtime::new(state, view, (120.0, 60.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(rt.presented("ic-static").is_some());
        assert!(rt.presented("ic-dynamic").is_some());
        assert!(rt.presented("custom-icon-box").is_some());
    }
}
