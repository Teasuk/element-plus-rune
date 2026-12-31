//! Element Plus `2.14.10` `Divider` (`Others`).
//!
//! Mirrors `.ref/element-plus/packages/components/divider/` and
//! `.ref/element-plus/packages/theme-chalk/src/divider.scss`.

use rune::{Color, El, LineCap, Orientation, Shape, StrokeStyle, el, row};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::Slot;

/// Default vertical margin (`margin: 24px 0`) for horizontal dividers (`divider.scss`).
const DEFAULT_HORIZONTAL_MARGIN: f32 = 24.0;
/// Default horizontal margin (`margin: 0 8px`) for vertical dividers (`divider.scss`).
const DEFAULT_VERTICAL_MARGIN: f32 = 8.0;
/// Horizontal padding around embedded divider content (`padding: 0 20px` in `divider.scss`).
const CONTENT_PADDING_X: f32 = 20.0;
/// Outer line offset for `Left` / `Right` embedded divider content (`left: 20px` / `right: 20px`).
const CONTENT_SIDE_OFFSET: f32 = 20.0;
/// Dash/gap pattern matching `Button`'s dashed border (`4px` on, `3px` off).
const DASH_PATTERN: [f32; 2] = [4.0, 3.0];
/// Dot/gap pattern for `DividerBorderStyle::Dotted` (`1px` dot, `2px` gap).
const DOT_PATTERN: [f32; 2] = [1.0, 2.0];
/// Cross-axis thickness for `Solid`, `Dashed`, and `Dotted` divider lines.
const SINGLE_LINE_THICKNESS: f32 = 1.0;
/// Cross-axis thickness for `Double` divider lines (`1px` stroke + `1px` gap + `1px` stroke).
const DOUBLE_LINE_THICKNESS: f32 = 3.0;

/// Orientation of a [`Divider`] matching Element Plus `DividerProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerDirection {
    /// Full-width horizontal separator (`margin: 24px 0`).
    #[default]
    Horizontal,
    /// Inline vertical separator (`width: 1px`, `height: 1em`, `margin: 0 8px`).
    Vertical,
}

/// Line stroke style of a [`Divider`] matching Element Plus `DividerProps['borderStyle']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerBorderStyle {
    /// Continuous `1px` rule.
    #[default]
    Solid,
    /// Dashed `1px` rule (`4px` on, `3px` off).
    Dashed,
    /// Dotted `1px` rule (`1px` dot, `2px` gap).
    Dotted,
    /// Double rule rendered as two parallel `1px` lines separated by a `1px` gap (`3px` total).
    Double,
}

/// Horizontal placement of optional content on a [`Divider`], matching Element Plus
/// `DividerProps['contentPosition']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerContentPosition {
    /// Anchored `20px` from the leading edge.
    Left,
    /// Centered between equal-length line segments (default).
    #[default]
    Center,
    /// Anchored `20px` from the trailing edge.
    Right,
}

/// Element Plus `Divider` builder (`<el-divider>`).
#[derive(Clone, Debug, Default)]
pub struct Divider {
    key: Option<String>,
    direction: DividerDirection,
    border_style: DividerBorderStyle,
    content_position: DividerContentPosition,
    content: Option<Slot>,
    color: Option<Color>,
    margin: Option<f32>,
}

impl Divider {
    /// Creates a default horizontal solid [`Divider`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a horizontal [`Divider`].
    pub fn horizontal() -> Self {
        Self::new().direction(DividerDirection::Horizontal)
    }

    /// Creates a vertical [`Divider`].
    pub fn vertical() -> Self {
        Self::new().direction(DividerDirection::Vertical)
    }

    /// Sets the stable element key on the root separator node.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the divider direction (`Horizontal` default or `Vertical`).
    pub fn direction(mut self, direction: DividerDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the divider line style (`Solid`, `Dashed`, `Dotted`, or `Double`).
    pub fn border_style(mut self, border_style: DividerBorderStyle) -> Self {
        self.border_style = border_style;
        self
    }

    /// Sets embedded content placement (`Left`, `Center` default, or `Right`).
    ///
    /// Has effect only on horizontal dividers with non-empty content.
    pub fn content_position(mut self, content_position: DividerContentPosition) -> Self {
        self.content_position = content_position;
        self
    }

    /// Sets optional embedded content rendered along a horizontal divider line.
    ///
    /// Matches Element Plus `v-if="$slots.default && direction !== 'vertical'"`: ignored on
    /// vertical dividers, and an empty plain-text slot collapses back to a plain line.
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Overrides the divider rule color (defaults to `theme.border_color`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the perpendicular outer margin (`my` for horizontal, `mx` for vertical).
    ///
    /// Non-finite values fall back to the Element Plus default (`24px` horizontal, `8px`
    /// vertical); negative values clamp to `0.0`.
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = Some(margin);
        self
    }

    /// Builds the divider element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let line_color = self.color.unwrap_or(theme.border_color);

        match self.direction {
            DividerDirection::Vertical => {
                let margin_x = resolve_margin(self.margin, DEFAULT_VERTICAL_MARGIN);
                let height = theme.font_size_base;
                let mut node = vertical_line(self.border_style, line_color, height)
                    .shrink_by(0.0)
                    .role("separator")
                    .orientation(Orientation::Vertical);
                if margin_x > 0.0 {
                    node = node.mx(margin_x);
                }
                if let Some(key) = self.key {
                    node = node.key(key);
                }
                node
            }
            DividerDirection::Horizontal => {
                let margin_y = resolve_margin(self.margin, DEFAULT_HORIZONTAL_MARGIN);
                let content = self
                    .content
                    .filter(|slot| slot.as_text().is_none_or(|t| !t.is_empty()));

                let mut node = if let Some(slot) = content {
                    // Use a 3-part flex row so the line never bleeds behind content even over
                    // non-`bg_color` surfaces (cards, page backgrounds, tinted containers).
                    let left_seg = match self.content_position {
                        DividerContentPosition::Left => {
                            horizontal_line_segment(self.border_style, line_color)
                                .w(CONTENT_SIDE_OFFSET)
                                .shrink_by(0.0)
                        }
                        DividerContentPosition::Center | DividerContentPosition::Right => {
                            horizontal_line_segment(self.border_style, line_color)
                                .grow(1.0)
                                .min_w(0.0)
                        }
                    };
                    let right_seg = match self.content_position {
                        DividerContentPosition::Right => {
                            horizontal_line_segment(self.border_style, line_color)
                                .w(CONTENT_SIDE_OFFSET)
                                .shrink_by(0.0)
                        }
                        DividerContentPosition::Center | DividerContentPosition::Left => {
                            horizontal_line_segment(self.border_style, line_color)
                                .grow(1.0)
                                .min_w(0.0)
                        }
                    };

                    let rendered =
                        slot.render_styled(cx, theme.font_strong(), theme.text_color_primary);
                    let content_wrap = row()
                        .px(CONTENT_PADDING_X)
                        .center_y()
                        .shrink_by(0.0)
                        .color(theme.text_color_primary)
                        .child(rendered);

                    row()
                        .w_full()
                        .center_y()
                        .role("separator")
                        .orientation(Orientation::Horizontal)
                        .child(left_seg)
                        .child(content_wrap)
                        .child(right_seg)
                } else {
                    horizontal_line_segment(self.border_style, line_color)
                        .w_full()
                        .role("separator")
                        .orientation(Orientation::Horizontal)
                };

                if margin_y > 0.0 {
                    node = node.my(margin_y);
                }
                if let Some(key) = self.key {
                    node = node.key(key);
                }
                node
            }
        }
    }
}

fn resolve_margin(override_margin: Option<f32>, default_margin: f32) -> f32 {
    match override_margin {
        Some(m) if m.is_finite() => m.max(0.0),
        _ => default_margin,
    }
}

const fn line_thickness(style: DividerBorderStyle) -> f32 {
    match style {
        DividerBorderStyle::Double => DOUBLE_LINE_THICKNESS,
        DividerBorderStyle::Solid | DividerBorderStyle::Dashed | DividerBorderStyle::Dotted => {
            SINGLE_LINE_THICKNESS
        }
    }
}

fn horizontal_line_segment(style: DividerBorderStyle, color: Color) -> El {
    let thickness = line_thickness(style);
    let base = el().h(thickness);
    match style {
        DividerBorderStyle::Solid => base.fill(color),
        DividerBorderStyle::Dashed | DividerBorderStyle::Dotted => {
            let pattern = if style == DividerBorderStyle::Dashed {
                DASH_PATTERN
            } else {
                DOT_PATTERN
            };
            // Render via `shape_with` rather than `border_sides` + `border_dash` because Rune
            // draws dashed borders around all four edges of a 1px box.
            base.shape_with(move |[w, h], _scale| {
                if w <= 0.0 {
                    return Shape::new();
                }
                let y = h * 0.5;
                let stroke = StrokeStyle::new()
                    .with_cap(LineCap::Butt)
                    .with_dash_array(pattern);
                Shape::new().stroke_styled([[0.0, y], [w, y]], false, 1.0, stroke, color)
            })
        }
        DividerBorderStyle::Double => base.shape_with(move |[w, h], _scale| {
            if w <= 0.0 {
                return Shape::new();
            }
            Shape::new()
                .rect([0.0, 0.0, w, 1.0], color)
                .rect([0.0, (h - 1.0).max(2.0), w, 1.0], color)
        }),
    }
}

fn vertical_line(style: DividerBorderStyle, color: Color, height: f32) -> El {
    let thickness = line_thickness(style);
    let base = el().w(thickness).h(height);
    match style {
        DividerBorderStyle::Solid => base.fill(color),
        DividerBorderStyle::Dashed | DividerBorderStyle::Dotted => {
            let pattern = if style == DividerBorderStyle::Dashed {
                DASH_PATTERN
            } else {
                DOT_PATTERN
            };
            base.shape_with(move |[w, h], _scale| {
                if h <= 0.0 {
                    return Shape::new();
                }
                let x = w * 0.5;
                let stroke = StrokeStyle::new()
                    .with_cap(LineCap::Butt)
                    .with_dash_array(pattern);
                Shape::new().stroke_styled([[x, 0.0], [x, h]], false, 1.0, stroke, color)
            })
        }
        DividerBorderStyle::Double => base.shape_with(move |[w, h], _scale| {
            if h <= 0.0 {
                return Shape::new();
            }
            Shape::new()
                .rect([0.0, 0.0, 1.0, h], color)
                .rect([(w - 1.0).max(2.0), 0.0, 1.0, h], color)
        }),
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, row};

    use super::*;
    use ep_tokens::theme::ElTheme;
    use ep_tokens::types::hex;

    #[test]
    fn builder_defaults_and_constructors_match_element_plus() {
        let d = Divider::new();
        assert_eq!(d.direction, DividerDirection::Horizontal);
        assert_eq!(d.border_style, DividerBorderStyle::Solid);
        assert_eq!(d.content_position, DividerContentPosition::Center);
        assert!(d.content.is_none());
        assert!(d.color.is_none());
        assert!(d.margin.is_none());

        assert_eq!(Divider::horizontal().direction, DividerDirection::Horizontal);
        assert_eq!(Divider::vertical().direction, DividerDirection::Vertical);

        assert_eq!(resolve_margin(None, 24.0), 24.0);
        assert_eq!(resolve_margin(Some(12.0), 24.0), 12.0);
        assert_eq!(resolve_margin(Some(-5.0), 24.0), 0.0);
        assert_eq!(resolve_margin(Some(f32::NAN), 24.0), 24.0);
        assert_eq!(resolve_margin(Some(f32::INFINITY), 8.0), 8.0);
    }

    #[test]
    fn horizontal_plain_dividers_match_geometry_tokens_and_styles() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let light = ElTheme::light();
            let cx = UiCtx::standalone(&light);
            col()
                .w(400.0)
                .child(el().key("top").w_full().h(10.0))
                .child(Divider::horizontal().key("d-solid").build(&cx))
                .child(el().key("after-solid").w_full().h(10.0))
                .child(
                    Divider::horizontal()
                        .border_style(DividerBorderStyle::Dashed)
                        .margin(10.0)
                        .key("d-dashed")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .border_style(DividerBorderStyle::Dotted)
                        .margin(0.0)
                        .key("d-dotted")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .border_style(DividerBorderStyle::Double)
                        .color(hex(0x409EFF))
                        .margin(4.0)
                        .key("d-double")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .content("")
                        .margin(0.0)
                        .key("d-empty-text")
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (400.0, 260.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
        let light = ElTheme::light();

        let solid = by_key("d-solid");
        assert_eq!(solid.role, "separator");
        assert_eq!(solid.fill, light.border_color);
        assert_eq!(solid.rect[1], 34.0); // 10px top + 24px default my
        assert_eq!(solid.rect[2], 400.0);
        assert_eq!(solid.rect[3], 1.0);

        let after_solid = by_key("after-solid");
        assert_eq!(after_solid.rect[1], 59.0); // 34 + 1 + 24

        let dashed = by_key("d-dashed");
        assert_eq!(dashed.role, "separator");
        assert_eq!(dashed.rect[2], 400.0);
        assert_eq!(dashed.rect[3], 1.0);

        let dotted = by_key("d-dotted");
        assert_eq!(dotted.role, "separator");
        assert_eq!(dotted.rect[3], 1.0);

        let double = by_key("d-double");
        assert_eq!(double.role, "separator");
        assert_eq!(double.rect[2], 400.0);
        assert_eq!(double.rect[3], 3.0);

        let empty_text = by_key("d-empty-text");
        assert_eq!(empty_text.role, "separator");
        assert_eq!(empty_text.fill, light.border_color);
        assert_eq!(empty_text.rect[3], 1.0);
    }

    #[test]
    fn vertical_divider_matches_1em_height_8px_mx_and_ignores_content() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let light = ElTheme::light();
            let ide = ElTheme::ide_dense();
            let cx_light = UiCtx::standalone(&light);
            let cx_ide = UiCtx::standalone(&ide);
            row()
                .w(400.0)
                .h(40.0)
                .center_y()
                .child(el().key("left").w(20.0).h(14.0))
                .child(
                    Divider::vertical()
                        .content("Ignored")
                        .key("v-solid")
                        .build(&cx_light),
                )
                .child(el().key("mid").w(20.0).h(14.0))
                .child(
                    Divider::vertical()
                        .border_style(DividerBorderStyle::Dashed)
                        .margin(12.0)
                        .key("v-dashed")
                        .build(&cx_light),
                )
                .child(
                    Divider::vertical()
                        .border_style(DividerBorderStyle::Double)
                        .margin(4.0)
                        .key("v-double")
                        .build(&cx_light),
                )
                .child(Divider::vertical().key("v-ide").build(&cx_ide))
        }

        let mut rt = Runtime::new(St, view, (400.0, 40.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
        let light = ElTheme::light();

        let v_solid = by_key("v-solid");
        assert_eq!(v_solid.role, "separator");
        assert_eq!(v_solid.fill, light.border_color);
        assert_eq!(v_solid.rect[0], 28.0); // 20px left + 8px default mx
        assert_eq!(v_solid.rect[2], 1.0);
        assert_eq!(v_solid.rect[3], 14.0); // 1em in Standard (font_size_base = 14)

        let mid = by_key("mid");
        assert_eq!(mid.rect[0], 37.0); // 28 + 1 + 8

        let v_dashed = by_key("v-dashed");
        assert_eq!(v_dashed.role, "separator");
        assert_eq!(v_dashed.rect[2], 1.0);
        assert_eq!(v_dashed.rect[3], 14.0);

        let v_double = by_key("v-double");
        assert_eq!(v_double.rect[2], 3.0);
        assert_eq!(v_double.rect[3], 14.0);

        let v_ide = by_key("v-ide");
        assert_eq!(v_ide.rect[3], 12.0); // 1em in IdeDense (font_size_base = 12)

        assert!(!els.iter().any(|e| e.text.as_deref() == Some("Ignored")));
    }

    #[test]
    fn horizontal_content_positions_and_dark_theme_tokens() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let dark = ElTheme::dark();
            let cx = UiCtx::standalone(&dark);
            col()
                .w(400.0)
                .child(
                    Divider::horizontal()
                        .content("LeftLabel")
                        .content_position(DividerContentPosition::Left)
                        .margin(0.0)
                        .key("c-left")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .content("CenterLabel")
                        .content_position(DividerContentPosition::Center)
                        .margin(0.0)
                        .key("c-center")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .content("RightLabel")
                        .content_position(DividerContentPosition::Right)
                        .margin(0.0)
                        .key("c-right")
                        .build(&cx),
                )
                .child(
                    Divider::horizontal()
                        .content(Slot::render(|_| el().key("custom-badge").size(16.0, 16.0)))
                        .margin(0.0)
                        .key("c-custom")
                        .build(&cx),
                )
                .child(Divider::horizontal().margin(0.0).key("dark-plain").build(&cx))
        }

        let mut rt = Runtime::new(St, view, (400.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let dark = ElTheme::dark();
        let by_text = |t: &str| els.iter().find(|e| e.text.as_deref() == Some(t)).unwrap();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();

        let left = by_text("LeftLabel");
        assert_eq!(left.rect[0], 40.0); // 20px left segment + 20px left padding
        assert_eq!(left.text_color, Some(dark.text_color_primary));

        let center = by_text("CenterLabel");
        let center_mid = center.rect[0] + center.rect[2] * 0.5;
        assert!((center_mid - 200.0).abs() <= 1.0);
        assert_eq!(center.text_color, Some(dark.text_color_primary));

        let right = by_text("RightLabel");
        let right_end = right.rect[0] + right.rect[2];
        assert!((right_end - 360.0).abs() <= 1.0); // 400 - 20px right segment - 20px right padding
        assert_eq!(right.text_color, Some(dark.text_color_primary));

        let badge = by_key("custom-badge");
        let badge_mid = badge.rect[0] + badge.rect[2] * 0.5;
        assert!((badge_mid - 200.0).abs() <= 1.0);

        let dark_plain = by_key("dark-plain");
        assert_eq!(dark_plain.fill, dark.border_color);
        assert_eq!(dark_plain.role, "separator");
    }
}
