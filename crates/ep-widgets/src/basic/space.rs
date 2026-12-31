//! Element Plus `2.14.10` `Space` component (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/space/src/{space.ts,use-space.ts,item.ts}` and
//! `.ref/element-plus/packages/theme-chalk/src/space.scss`.

use rune::{El, col, row};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::Slot;

const SPACE_SIZE_SMALL: f32 = 8.0;
const SPACE_SIZE_DEFAULT: f32 = 12.0;
const SPACE_SIZE_LARGE: f32 = 16.0;

/// Main-axis placement direction matching Element Plus `SpaceProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpaceDirection {
    /// Lay items out left-to-right (default).
    #[default]
    Horizontal,
    /// Lay items out top-to-bottom.
    Vertical,
}

/// Spacing size matching Element Plus `SpaceProps['size']` and `SIZE_MAP` (`use-space.ts`).
///
/// The default variant is [`SpaceSize::Small`] (`8px`), matching Element Plus `useSpace` where an
/// omitted `size` prop falls back to `'small'`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SpaceSize {
    /// Element Plus `'default'` preset (`12px`).
    Default,
    /// Element Plus `'small'` preset (`8px`, component default).
    #[default]
    Small,
    /// Element Plus `'large'` preset (`16px`).
    Large,
    /// Uniform custom pixel gap.
    Px(f32),
    /// Separate `(horizontal, vertical)` pixel gaps matching Element Plus `[horizontal, vertical]`.
    XY(f32, f32),
}

/// Cross-axis alignment matching Element Plus `SpaceProps['alignment']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpaceAlign {
    /// Align items to the start of the cross axis (`flex-start`).
    Start,
    /// Center items on the cross axis (`center`, default).
    #[default]
    Center,
    /// Align items to the end of the cross axis (`flex-end`).
    End,
    /// Stretch items across the cross axis (`stretch`).
    Stretch,
    /// Align items along their first baseline (`baseline`).
    Baseline,
}

/// Element Plus `Space` builder (`<el-space>`).
pub struct Space {
    key: Option<String>,
    direction: SpaceDirection,
    size: SpaceSize,
    alignment: SpaceAlign,
    wrap: bool,
    fill: bool,
    fill_ratio: f32,
    spacer: Option<Slot>,
    children: Vec<El>,
}

impl Space {
    /// Creates a new [`Space`] with Element Plus `2.14.10` defaults
    /// (`Horizontal`, `Small` = `8px`, `Center`, `wrap = false`, `fill = false`, `fill_ratio = 100.0`).
    pub fn new() -> Self {
        Self {
            key: None,
            direction: SpaceDirection::Horizontal,
            size: SpaceSize::Small,
            alignment: SpaceAlign::Center,
            wrap: false,
            fill: false,
            fill_ratio: 100.0,
            spacer: None,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key.
    ///
    /// When set, internal item and spacer wrappers also derive unique keys (`"{key}-item-{i}"`
    /// and `"{key}-spacer-{i}"`).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the main-axis placement direction.
    pub fn direction(mut self, direction: SpaceDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the gap size between items.
    pub fn size(mut self, size: SpaceSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the cross-axis alignment of items.
    pub fn alignment(mut self, alignment: SpaceAlign) -> Self {
        self.alignment = alignment;
        self
    }

    /// Enables or disables automatic line wrapping (applies to horizontal layout).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Enables or disables filling the container width.
    ///
    /// When enabled, wrapping is forced on and each item wrapper gets `min-width: {fill_ratio}%`
    /// (plus `flex-grow: 1` along the main axis in horizontal mode).
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Sets the fill percentage ratio used when [`Space::fill`] is `true` (default `100.0`).
    ///
    /// Finite values are clamped to `0.0..=100.0`; non-finite values fall back to `100.0`.
    pub fn fill_ratio(mut self, fill_ratio: f32) -> Self {
        self.fill_ratio = fill_ratio;
        self
    }

    /// Inserts a spacer between adjacent items (`N - 1` spacers for `N >= 2` items).
    ///
    /// For multi-item spaces, prefer [`Slot::Text`] or [`Slot::render`] without a fixed key inside
    /// the returned element to avoid duplicate keys.
    pub fn spacer(mut self, spacer: impl Into<Slot>) -> Self {
        self.spacer = Some(spacer.into());
        self
    }

    /// Appends a single child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the `Space` container using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let (h_gap, v_gap) = resolve_gaps(self.size, self.direction, self.wrap, self.fill);
        let ratio_frac = sanitize_fill_ratio(self.fill_ratio);

        let mut container = match self.direction {
            SpaceDirection::Horizontal => row(),
            SpaceDirection::Vertical => col(),
        };
        // Rune's `.gaps(row, column)` maps to CSS `(row-gap, column-gap)`.
        container = container.gaps(v_gap, h_gap);
        container = apply_align(container, self.alignment);

        if self.wrap || self.fill {
            container = container.flex_wrap();
        }
        if self.fill || self.wrap || self.direction == SpaceDirection::Vertical {
            container = container.w_full().min_w(0.0);
        }
        if let Some(ref k) = self.key {
            container = container.key(k.clone());
        }

        let count = self.children.len();
        if count == 0 {
            return container;
        }

        let extra = if self.spacer.is_some() {
            count.saturating_sub(1)
        } else {
            0
        };
        let mut items = Vec::with_capacity(count + extra);

        for (idx, child) in self.children.into_iter().enumerate() {
            let mut item = row().flex_wrap();
            if self.direction == SpaceDirection::Vertical {
                item = apply_vertical_justify(item.w_full().min_w(0.0), self.alignment);
            }
            if self.fill {
                // Only apply `grow(1.0)` on horizontal wrappers: in an auto-height vertical `col()`
                // `flex: 1 1 0` would collapse each item's height to 0.
                if self.direction == SpaceDirection::Horizontal {
                    item = item.grow(1.0);
                }
                item = item.min_w_frac(ratio_frac).child(child.grow(1.0));
            } else {
                item = item.child(child);
            }
            if let Some(ref k) = self.key {
                item = item.key(format!("{k}-item-{idx}"));
            }
            items.push(item);

            if idx + 1 < count
                && let Some(ref spacer) = self.spacer
            {
                let spacer_el = spacer.render_el(cx);
                let mut spacer_wrap = match self.direction {
                    SpaceDirection::Horizontal => row().items_center().child(spacer_el),
                    SpaceDirection::Vertical => {
                        let w = apply_vertical_justify(row().w_full().items_center(), self.alignment);
                        w.child(spacer_el)
                    }
                };
                if let Some(ref k) = self.key {
                    spacer_wrap = spacer_wrap.key(format!("{k}-spacer-{idx}"));
                }
                items.push(spacer_wrap);
            }
        }

        container.children(items)
    }
}

impl Default for Space {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn sanitize_gap(v: f32) -> f32 {
    if v.is_finite() && v > 0.0 { v } else { 0.0 }
}

#[inline]
fn sanitize_fill_ratio(ratio: f32) -> f32 {
    if ratio.is_finite() {
        ratio.clamp(0.0, 100.0) / 100.0
    } else {
        1.0
    }
}

/// Resolves `(horizontal_gap, vertical_gap)` matching Element Plus `useSpace` (`use-space.ts`).
#[inline]
fn resolve_gaps(size: SpaceSize, direction: SpaceDirection, wrap: bool, fill: bool) -> (f32, f32) {
    match size {
        SpaceSize::XY(h, v) => (sanitize_gap(h), sanitize_gap(v)),
        single => {
            let val = match single {
                SpaceSize::Small => SPACE_SIZE_SMALL,
                SpaceSize::Default => SPACE_SIZE_DEFAULT,
                SpaceSize::Large => SPACE_SIZE_LARGE,
                SpaceSize::Px(px) => sanitize_gap(px),
                SpaceSize::XY(_, _) => unreachable!(),
            };
            if (wrap || fill) && direction == SpaceDirection::Horizontal {
                (val, val)
            } else if direction == SpaceDirection::Horizontal {
                (val, 0.0)
            } else {
                (0.0, val)
            }
        }
    }
}

#[inline]
fn apply_vertical_justify(el: El, align: SpaceAlign) -> El {
    match align {
        SpaceAlign::Start | SpaceAlign::Stretch | SpaceAlign::Baseline => el.justify_start(),
        SpaceAlign::Center => el.justify_center(),
        SpaceAlign::End => el.justify_end(),
    }
}

#[inline]
fn apply_align(el: El, align: SpaceAlign) -> El {
    match align {
        SpaceAlign::Start => el.items_start(),
        SpaceAlign::Center => el.items_center(),
        SpaceAlign::End => el.items_end(),
        SpaceAlign::Stretch => el.items_stretch(),
        SpaceAlign::Baseline => el.items_baseline(),
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el, text};

    use super::*;
    use ep_tokens::theme::ElTheme;

    #[test]
    fn gap_sizes_and_defaults_match_element_plus_2_14_10() {
        assert_eq!(SpaceSize::default(), SpaceSize::Small);
        assert_eq!(SpaceDirection::default(), SpaceDirection::Horizontal);
        assert_eq!(SpaceAlign::default(), SpaceAlign::Center);

        assert_eq!(
            resolve_gaps(SpaceSize::Small, SpaceDirection::Horizontal, false, false),
            (8.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Default, SpaceDirection::Horizontal, false, false),
            (12.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Large, SpaceDirection::Horizontal, false, false),
            (16.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Px(24.0), SpaceDirection::Horizontal, false, false),
            (24.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Small, SpaceDirection::Horizontal, true, false),
            (8.0, 8.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Large, SpaceDirection::Horizontal, false, true),
            (16.0, 16.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Default, SpaceDirection::Vertical, false, false),
            (0.0, 12.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Large, SpaceDirection::Vertical, true, true),
            (0.0, 16.0)
        );
        assert_eq!(
            resolve_gaps(
                SpaceSize::XY(10.0, 20.0),
                SpaceDirection::Horizontal,
                false,
                false
            ),
            (10.0, 20.0)
        );
        assert_eq!(
            resolve_gaps(
                SpaceSize::XY(10.0, 20.0),
                SpaceDirection::Vertical,
                false,
                false
            ),
            (10.0, 20.0)
        );
        assert_eq!(
            resolve_gaps(SpaceSize::Px(-5.0), SpaceDirection::Horizontal, false, false),
            (0.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(
                SpaceSize::Px(f32::NAN),
                SpaceDirection::Horizontal,
                false,
                false
            ),
            (0.0, 0.0)
        );
        assert_eq!(
            resolve_gaps(
                SpaceSize::XY(f32::INFINITY, -3.0),
                SpaceDirection::Horizontal,
                false,
                false
            ),
            (0.0, 0.0)
        );

        assert_eq!(sanitize_fill_ratio(100.0), 1.0);
        assert_eq!(sanitize_fill_ratio(50.0), 0.5);
        assert_eq!(sanitize_fill_ratio(30.0), 0.3);
        assert_eq!(sanitize_fill_ratio(0.0), 0.0);
        assert_eq!(sanitize_fill_ratio(-10.0), 0.0);
        assert_eq!(sanitize_fill_ratio(150.0), 1.0);
        assert_eq!(sanitize_fill_ratio(f32::NAN), 1.0);
    }

    #[test]
    fn horizontal_vertical_direction_and_xy_wrapping_render_exact_gaps() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(400.0, 400.0)
                .child(
                    Space::new()
                        .key("h-def")
                        .children([el().key("h0").size(40.0, 20.0), el().key("h1").size(40.0, 20.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("h-lg")
                        .size(SpaceSize::Large)
                        .children([
                            el().key("hl0").size(40.0, 20.0),
                            el().key("hl1").size(40.0, 20.0),
                        ])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("v-md")
                        .direction(SpaceDirection::Vertical)
                        .size(SpaceSize::Default)
                        .children([el().key("v0").size(40.0, 20.0), el().key("v1").size(40.0, 20.0)])
                        .build(&cx),
                )
                .child(
                    col().w(100.0).child(
                        Space::new()
                            .key("h-xy")
                            .size(SpaceSize::XY(10.0, 20.0))
                            .wrap(true)
                            .children([
                                el().key("xy0").size(40.0, 15.0),
                                el().key("xy1").size(40.0, 15.0),
                                el().key("xy2").size(40.0, 15.0),
                            ])
                            .build(&cx),
                    ),
                )
        }

        let mut rt = Runtime::new(St, view, (400.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        let (h0, h1) = (rect("h0"), rect("h1"));
        assert_eq!(h1[0] - (h0[0] + h0[2]), 8.0);
        assert_eq!(h0[1], h1[1]);

        let (hl0, hl1) = (rect("hl0"), rect("hl1"));
        assert_eq!(hl1[0] - (hl0[0] + hl0[2]), 16.0);

        let (v0, v1) = (rect("v0"), rect("v1"));
        assert_eq!(v1[1] - (v0[1] + v0[3]), 12.0);
        assert_eq!(v0[0], v1[0]);

        let (xy0, xy1, xy2) = (rect("xy0"), rect("xy1"), rect("xy2"));
        assert_eq!(xy1[0] - (xy0[0] + xy0[2]), 10.0);
        assert_eq!(xy2[1] - (xy0[1] + xy0[3]), 20.0);
    }

    #[test]
    fn spacer_inserts_only_between_adjacent_items() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(400.0, 300.0)
                .child(
                    Space::new()
                        .key("sp-h")
                        .size(SpaceSize::Large)
                        .spacer("|")
                        .children([
                            el().key("s0").size(30.0, 20.0),
                            el().key("s1").size(30.0, 20.0),
                            el().key("s2").size(30.0, 20.0),
                        ])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("sp-v")
                        .direction(SpaceDirection::Vertical)
                        .spacer(Slot::render(|_| el().size(30.0, 2.0)))
                        .children([
                            el().key("vs0").size(40.0, 20.0),
                            el().key("vs1").size(40.0, 20.0),
                        ])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("sp-one")
                        .spacer("|")
                        .child(el().key("only").size(30.0, 20.0))
                        .build(&cx),
                )
                .child(Space::new().key("sp-empty").spacer("|").build(&cx))
        }

        let mut rt = Runtime::new(St, view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let find = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k));
        let rect = |k: &str| find(k).unwrap().rect;

        assert!(find("sp-h-spacer-0").is_some());
        assert!(find("sp-h-spacer-1").is_some());
        assert!(find("sp-h-spacer-2").is_none());

        let pipe_count = els.iter().filter(|e| e.text.as_deref() == Some("|")).count();
        assert_eq!(pipe_count, 2);

        let (s0, sp0, s1, sp1, s2) = (
            rect("s0"),
            rect("sp-h-spacer-0"),
            rect("s1"),
            rect("sp-h-spacer-1"),
            rect("s2"),
        );
        assert!(s0[0] < sp0[0] && sp0[0] < s1[0] && s1[0] < sp1[0] && sp1[0] < s2[0]);

        assert!(find("sp-v-spacer-0").is_some());
        assert!(find("sp-v-spacer-1").is_none());
        let (spv, vs0, vsp0, vs1) = (
            rect("sp-v"),
            rect("vs0"),
            rect("sp-v-spacer-0"),
            rect("vs1"),
        );
        assert!(vs0[1] < vsp0[1] && vsp0[1] < vs1[1]);
        assert_eq!(vsp0[2], spv[2]);

        assert!(find("sp-one-spacer-0").is_none());
        assert!(find("sp-empty-spacer-0").is_none());
    }

    #[test]
    fn fill_and_fill_ratio_wrap_and_size_items_without_collapsing_vertical() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(300.0, 500.0)
                .child(
                    Space::new()
                        .key("f-100")
                        .fill(true)
                        .children([el().key("f100-0").h(20.0), el().key("f100-1").h(20.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("f-30")
                        .fill(true)
                        .fill_ratio(30.0)
                        .size(SpaceSize::Px(10.0))
                        .children([
                            el().key("f30-0").h(20.0),
                            el().key("f30-1").h(20.0),
                            el().key("f30-2").h(20.0),
                            el().key("f30-3").h(20.0),
                        ])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("f-vert")
                        .direction(SpaceDirection::Vertical)
                        .fill(true)
                        .fill_ratio(50.0)
                        .children([el().key("fv-0").h(24.0), el().key("fv-1").h(24.0)])
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (300.0, 500.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        let (f100_0, f100_1) = (rect("f100-0"), rect("f100-1"));
        assert_eq!(f100_0[2], 300.0);
        assert_eq!(f100_1[2], 300.0);
        assert_eq!(f100_1[1] - (f100_0[1] + f100_0[3]), 8.0);

        let (f30_0, f30_1, f30_2, f30_3) = (
            rect("f30-0"),
            rect("f30-1"),
            rect("f30-2"),
            rect("f30-3"),
        );
        let expected = (300.0 - 20.0) / 3.0;
        assert!((f30_0[2] - expected).abs() < 1.0, "got {}", f30_0[2]);
        assert!((f30_1[2] - expected).abs() < 1.0, "got {}", f30_1[2]);
        assert!((f30_2[2] - expected).abs() < 1.0, "got {}", f30_2[2]);
        assert_eq!(f30_3[2], 300.0);
        assert_eq!(f30_3[1] - (f30_0[1] + f30_0[3]), 10.0);

        let (fv0, fv1) = (rect("fv-0"), rect("fv-1"));
        assert_eq!(fv0[3], 24.0);
        assert_eq!(fv1[3], 24.0);
        assert!(fv0[2] >= 150.0, "got {}", fv0[2]);
        assert!(fv1[2] >= 150.0, "got {}", fv1[2]);
    }

    #[test]
    fn alignment_variants_position_items_on_cross_axis() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(300.0, 300.0)
                .child(
                    Space::new()
                        .key("al-start")
                        .alignment(SpaceAlign::Start)
                        .children([el().key("a0").size(30.0, 10.0), el().key("a1").size(30.0, 50.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("al-center")
                        .alignment(SpaceAlign::Center)
                        .children([el().key("c0").size(30.0, 10.0), el().key("c1").size(30.0, 50.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("al-end")
                        .alignment(SpaceAlign::End)
                        .children([el().key("e0").size(30.0, 10.0), el().key("e1").size(30.0, 50.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("al-stretch")
                        .alignment(SpaceAlign::Stretch)
                        .children([el().key("st0").w(30.0), el().key("st1").size(30.0, 50.0)])
                        .build(&cx),
                )
                .child(
                    Space::new()
                        .key("al-base")
                        .alignment(SpaceAlign::Baseline)
                        .children([text("Hi"), el().key("b1").size(30.0, 40.0)])
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (300.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        assert_eq!(rect("a0")[1], rect("a1")[1]);
        assert!((rect("c0")[1] - rect("c1")[1] - 20.0).abs() < 0.5);
        assert!((rect("e0")[1] - rect("e1")[1] - 40.0).abs() < 0.5);
        assert_eq!(rect("al-stretch-item-0")[3], 50.0);
    }
}
