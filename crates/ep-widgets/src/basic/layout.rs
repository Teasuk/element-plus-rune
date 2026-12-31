//! Element Plus `2.14.10` 24-column flex layout (`Row`, `Col`, `ColSpec`, `RowJustify`, `RowAlign`).
//!
//! Mirrors `.ref/element-plus/packages/components/{row,col}/` and
//! `.ref/element-plus/packages/theme-chalk/src/{row,col,mixins/_col}.scss`.

use rune::{El, col, row, row_reverse};

use ep_primitives::context::UiCtx;
use ep_tokens::breakpoint::Breakpoint;

/// Total column tracks in the Element Plus grid system.
pub const GRID_COLUMNS: u8 = 24;

/// Horizontal flex alignment matching Element Plus `RowProps['justify']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RowJustify {
    /// Pack columns at the start of the row (`flex-start`, default).
    #[default]
    Start,
    /// Pack columns at the end of the row (`flex-end`).
    End,
    /// Center columns along the row (`center`).
    Center,
    /// Distribute space around columns with half-size outer gaps (`space-around`).
    SpaceAround,
    /// Distribute space evenly between columns with flush outer edges (`space-between`).
    SpaceBetween,
    /// Distribute equal space between columns and outer edges (`space-evenly`).
    SpaceEvenly,
}

/// Vertical cross-axis flex alignment matching Element Plus `RowProps['align']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RowAlign {
    /// Align columns to the top edge (`flex-start`).
    #[default]
    Top,
    /// Center columns vertically (`center`).
    Middle,
    /// Align columns to the bottom edge (`flex-end`).
    Bottom,
}

/// Responsive column overrides matching Element Plus `ColSizeObject` (`xs`, `sm`, `md`, `lg`, `xl`).
///
/// Unspecified (`None`) fields inherit from lower active breakpoints or the base [`Col`] props,
/// matching the CSS cascade in `packages/theme-chalk/src/mixins/_col.scss`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ColSpec {
    /// Column span (`0..=24`). A value of `0` hides the column (`display: none`).
    pub span: Option<u8>,
    /// Left offset in columns (`0..=24`).
    pub offset: Option<u8>,
    /// Columns to push visually right without shifting siblings (`0..=24`).
    pub push: Option<u8>,
    /// Columns to pull visually left without shifting siblings (`0..=24`).
    pub pull: Option<u8>,
}

impl ColSpec {
    /// Creates an empty [`ColSpec`] with all fields unset (`None`).
    pub const fn new() -> Self {
        Self {
            span: None,
            offset: None,
            push: None,
            pull: None,
        }
    }

    /// Creates a [`ColSpec`] overriding only `span`.
    pub const fn span(span: u8) -> Self {
        Self {
            span: Some(span),
            offset: None,
            push: None,
            pull: None,
        }
    }

    /// Sets the `span` override (`0..=24`).
    pub const fn with_span(mut self, span: u8) -> Self {
        self.span = Some(span);
        self
    }

    /// Sets the `offset` override (`0..=24`).
    pub const fn offset(mut self, offset: u8) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets the `push` override (`0..=24`).
    pub const fn push(mut self, push: u8) -> Self {
        self.push = Some(push);
        self
    }

    /// Sets the `pull` override (`0..=24`).
    pub const fn pull(mut self, pull: u8) -> Self {
        self.pull = Some(pull);
        self
    }
}

impl From<u8> for ColSpec {
    #[inline]
    fn from(span: u8) -> Self {
        Self::span(span)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ResolvedCol {
    span: u8,
    offset: u8,
    push: u8,
    pull: u8,
}

impl ResolvedCol {
    #[inline]
    fn merge(&mut self, spec: ColSpec) {
        if let Some(span) = spec.span {
            self.span = span;
        }
        if let Some(offset) = spec.offset {
            self.offset = offset;
        }
        if let Some(push) = spec.push {
            self.push = push;
        }
        if let Some(pull) = spec.pull {
            self.pull = pull;
        }
    }

    #[inline]
    fn clamped(self) -> Self {
        Self {
            span: self.span.min(GRID_COLUMNS),
            offset: self.offset.min(GRID_COLUMNS),
            push: self.push.min(GRID_COLUMNS),
            pull: self.pull.min(GRID_COLUMNS),
        }
    }
}

enum RowItem {
    Col(Col),
    Raw(El),
}

/// Element Plus `Row` builder (`<el-row>`), implementing a 24-column flex layout container.
pub struct Row {
    key: Option<String>,
    gutter: f32,
    justify: RowJustify,
    align: Option<RowAlign>,
    wrap: bool,
    items: Vec<RowItem>,
}

impl Row {
    /// Creates a new [`Row`] with Element Plus `2.14.10` defaults
    /// (`gutter = 0.0`, `justify = Start`, `align = None` (stretch), `wrap = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            gutter: 0.0,
            justify: RowJustify::Start,
            align: None,
            wrap: true,
            items: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the horizontal gutter spacing in logical pixels between columns.
    ///
    /// Negative or non-finite values are clamped to `0.0`.
    pub fn gutter(mut self, gutter: f32) -> Self {
        self.gutter = gutter;
        self
    }

    /// Sets horizontal alignment (`justify-content`).
    pub fn justify(mut self, justify: RowJustify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets vertical cross-axis alignment (`align-items`).
    pub fn align(mut self, align: RowAlign) -> Self {
        self.align = Some(align);
        self
    }

    /// Enables or disables line wrapping when column spans exceed 24 (default `true`).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Appends a [`Col`] to the row (inherits the row's `gutter`).
    pub fn col(mut self, col: Col) -> Self {
        self.items.push(RowItem::Col(col));
        self
    }

    /// Appends multiple [`Col`] items to the row (all inherit the row's `gutter`).
    pub fn cols(mut self, cols: impl IntoIterator<Item = Col>) -> Self {
        self.items.extend(cols.into_iter().map(RowItem::Col));
        self
    }

    /// Appends an arbitrary child element directly to the row.
    pub fn child(mut self, child: El) -> Self {
        self.items.push(RowItem::Raw(child));
        self
    }

    /// Appends multiple arbitrary child elements directly to the row.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.items.extend(children.into_iter().map(RowItem::Raw));
        self
    }

    /// Builds the `Row` container using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let half_gutter = sanitize_gutter(self.gutter) * 0.5;
        let mut container = row();

        if half_gutter > 0.0 {
            // Omit `w_full()` so auto width expands by `+gutter` under the negative margins,
            // keeping outer column content edges flush with the parent container (matching `row.vue`).
            container = container.ml(-half_gutter).mr(-half_gutter);
        } else {
            container = container.w_full();
        }

        if self.wrap {
            container = container.flex_wrap();
        }

        container = apply_justify(container, self.justify);
        if let Some(align) = self.align {
            container = apply_align(container, align);
        }
        let built: Vec<El> = self
            .items
            .into_iter()
            .map(|item| match item {
                RowItem::Col(c) => c.build_with_gutter(cx, half_gutter),
                RowItem::Raw(el) => el,
            })
            .collect();

        if half_gutter > 0.0 {
            let mut outer = col().w_full().min_w(0.0).clip_x();
            if let Some(k) = self.key {
                outer = outer.key(k);
            }
            outer.child(container.children(built))
        } else {
            if let Some(k) = self.key {
                container = container.key(k);
            }
            container.children(built)
        }
    }
}

impl Default for Row {
    fn default() -> Self {
        Self::new()
    }
}

/// Element Plus `Col` builder (`<el-col>`), occupying a fraction of a 24-column [`Row`].
pub struct Col {
    key: Option<String>,
    span: u8,
    offset: u8,
    push: u8,
    pull: u8,
    xs: Option<ColSpec>,
    sm: Option<ColSpec>,
    md: Option<ColSpec>,
    lg: Option<ColSpec>,
    xl: Option<ColSpec>,
    children: Vec<El>,
}

impl Col {
    /// Creates a new [`Col`] spanning `span` of 24 columns (`0..=24`; `0` hides the column).
    pub fn new(span: u8) -> Self {
        Self {
            key: None,
            span,
            offset: 0,
            push: 0,
            pull: 0,
            xs: None,
            sm: None,
            md: None,
            lg: None,
            xl: None,
            children: Vec::new(),
        }
    }

    /// Sets the stable element key on the column content box.
    ///
    /// When layout wrappers are emitted for `offset`, `push`, or `pull`, wrapper keys are derived
    /// as `"{key}-offset"`, `"{key}-shift"`, and `"{key}-track"`.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the base column span (`0..=24`).
    pub fn span(mut self, span: u8) -> Self {
        self.span = span;
        self
    }

    /// Sets the base left offset in columns (`0..=24`).
    pub fn offset(mut self, offset: u8) -> Self {
        self.offset = offset;
        self
    }

    /// Sets the base right visual shift in columns (`0..=24`, does not move siblings).
    pub fn push(mut self, push: u8) -> Self {
        self.push = push;
        self
    }

    /// Sets the base left visual shift in columns (`0..=24`, does not move siblings).
    pub fn pull(mut self, pull: u8) -> Self {
        self.pull = pull;
        self
    }

    /// Sets the `xs` (`< 768px`) responsive span override.
    pub fn xs(mut self, span: u8) -> Self {
        self.xs = Some(ColSpec::span(span));
        self
    }

    /// Sets the `xs` (`< 768px`) responsive [`ColSpec`] override.
    pub fn xs_spec(mut self, spec: ColSpec) -> Self {
        self.xs = Some(spec);
        self
    }

    /// Sets the `sm` (`>= 768px`) responsive span override.
    pub fn sm(mut self, span: u8) -> Self {
        self.sm = Some(ColSpec::span(span));
        self
    }

    /// Sets the `sm` (`>= 768px`) responsive [`ColSpec`] override.
    pub fn sm_spec(mut self, spec: ColSpec) -> Self {
        self.sm = Some(spec);
        self
    }

    /// Sets the `md` (`>= 992px`) responsive span override.
    pub fn md(mut self, span: u8) -> Self {
        self.md = Some(ColSpec::span(span));
        self
    }

    /// Sets the `md` (`>= 992px`) responsive [`ColSpec`] override.
    pub fn md_spec(mut self, spec: ColSpec) -> Self {
        self.md = Some(spec);
        self
    }

    /// Sets the `lg` (`>= 1200px`) responsive span override.
    pub fn lg(mut self, span: u8) -> Self {
        self.lg = Some(ColSpec::span(span));
        self
    }

    /// Sets the `lg` (`>= 1200px`) responsive [`ColSpec`] override.
    pub fn lg_spec(mut self, spec: ColSpec) -> Self {
        self.lg = Some(spec);
        self
    }

    /// Sets the `xl` (`>= 1920px`) responsive span override.
    pub fn xl(mut self, span: u8) -> Self {
        self.xl = Some(ColSpec::span(span));
        self
    }

    /// Sets the `xl` (`>= 1920px`) responsive [`ColSpec`] override.
    pub fn xl_spec(mut self, spec: ColSpec) -> Self {
        self.xl = Some(spec);
        self
    }

    /// Appends a single child element inside the column.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements inside the column.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds a standalone `Col` (`gutter = 0.0`) evaluated against `cx.theme().breakpoint()`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_with_gutter(cx, 0.0)
    }

    /// Resolves effective `(span, offset, push, pull)` for `bp` using Element Plus's exact
    /// `$breakpoints` cascade (`xs` only at `< 768px`; `sm`/`md`/`lg`/`xl` mobile-first upward).
    fn resolve(&self, bp: Breakpoint) -> ResolvedCol {
        let mut out = ResolvedCol {
            span: self.span,
            offset: self.offset,
            push: self.push,
            pull: self.pull,
        };

        if bp == Breakpoint::Xs {
            if let Some(spec) = self.xs {
                out.merge(spec);
            }
        } else {
            if bp >= Breakpoint::Sm
                && let Some(spec) = self.sm
            {
                out.merge(spec);
            }
            if bp >= Breakpoint::Md
                && let Some(spec) = self.md
            {
                out.merge(spec);
            }
            if bp >= Breakpoint::Lg
                && let Some(spec) = self.lg
            {
                out.merge(spec);
            }
            if bp >= Breakpoint::Xl
                && let Some(spec) = self.xl
            {
                out.merge(spec);
            }
        }

        out.clamped()
    }

    fn build_with_gutter(self, cx: &UiCtx, half_gutter: f32) -> El {
        let resolved = self.resolve(cx.theme().breakpoint());
        let key = self.key;

        if resolved.span == 0 {
            let mut hidden = col().w(0.0).hidden(true);
            if let Some(k) = key {
                hidden = hidden.key(k);
            }
            return hidden;
        }

        let span_f = resolved.span as f32;
        let offset_f = resolved.offset as f32;
        let shift_delta = resolved.push as i16 - resolved.pull as i16;
        let total_cols = span_f + offset_f;

        // When wrapped inside `offset_outer` (width = (span + offset)/24), the column's direct
        // width fraction is relative to `offset_outer` (`span / (span + offset)`); otherwise it
        // is relative to the `Row` (`span / 24`).
        let slot_frac = if resolved.offset > 0 {
            span_f / total_cols
        } else {
            span_f / GRID_COLUMNS as f32
        };

        let content_frac = if shift_delta != 0 {
            let abs_delta = shift_delta.unsigned_abs() as f32;
            span_f / (span_f + abs_delta)
        } else {
            slot_frac
        };

        let mut content = col()
            .w_frac(content_frac)
            .flex_basis_frac(content_frac)
            .min_w(0.0)
            .shrink_by(0.0);
        if shift_delta == 0 && resolved.offset == 0 {
            content = content.max_w_frac(content_frac);
        }
        if half_gutter > 0.0 {
            content = content.px(half_gutter);
        }
        if let Some(ref k) = key {
            content = content.key(k.clone());
        }
        content = content.children(self.children);

        // Apply `push` / `pull` as pure percentage-based in-flow shifts so auto-height is preserved,
        // siblings never shift, and nested/resized rows track instantly with zero layout-feedback lag.
        let slot = if shift_delta != 0 {
            let abs_delta = shift_delta.unsigned_abs() as f32;
            let track_frac = (span_f + abs_delta) / span_f;

            let mut track = row()
                .w_frac(track_frac)
                .flex_basis_frac(track_frac)
                .min_w(0.0)
                .shrink_by(0.0);
            track = if shift_delta > 0 {
                track.justify_end()
            } else {
                track.justify_start()
            };
            if let Some(ref k) = key {
                track = track.key(format!("{k}-track"));
            }
            track = track.child(content);

            let mut shift_outer = if shift_delta > 0 {
                row()
            } else {
                // `row-reverse` anchors `justify_start` at the right edge so `track` overflows left.
                row_reverse()
            };
            shift_outer = shift_outer
                .w_frac(slot_frac)
                .flex_basis_frac(slot_frac)
                .max_w_frac(slot_frac)
                .min_w(0.0)
                .shrink_by(0.0)
                .justify_start();
            if let Some(ref k) = key {
                shift_outer = shift_outer.key(format!("{k}-shift"));
            }
            shift_outer.child(track)
        } else {
            content
        };

        // Wrap `offset > 0` into a single flex item so `justify-between`/`around`/`evenly`
        // still treat the offset column as one item instead of inserting a dummy spacer sibling.
        if resolved.offset > 0 {
            let outer_frac = total_cols / GRID_COLUMNS as f32;
            let mut offset_outer = row()
                .w_frac(outer_frac)
                .flex_basis_frac(outer_frac)
                .max_w_frac(outer_frac)
                .min_w(0.0)
                .shrink_by(0.0)
                .justify_end();
            if let Some(ref k) = key {
                offset_outer = offset_outer.key(format!("{k}-offset"));
            }
            offset_outer.child(slot)
        } else {
            slot
        }
    }
}

impl Default for Col {
    fn default() -> Self {
        Self::new(GRID_COLUMNS)
    }
}

#[inline]
fn sanitize_gutter(gutter: f32) -> f32 {
    if gutter.is_finite() && gutter > 0.0 {
        gutter
    } else {
        0.0
    }
}

#[inline]
fn apply_justify(el: El, justify: RowJustify) -> El {
    match justify {
        RowJustify::Start => el.justify_start(),
        RowJustify::End => el.justify_end(),
        RowJustify::Center => el.justify_center(),
        RowJustify::SpaceAround => el.justify_around(),
        RowJustify::SpaceBetween => el.justify_between(),
        RowJustify::SpaceEvenly => el.justify_evenly(),
    }
}

#[inline]
fn apply_align(el: El, align: RowAlign) -> El {
    match align {
        RowAlign::Top => el.items_start(),
        RowAlign::Middle => el.items_center(),
        RowAlign::Bottom => el.items_end(),
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el};

    use super::*;
    use ep_tokens::theme::ElTheme;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.75
    }

    #[test]
    fn defaults_and_gutter_sanitization_match_element_plus() {
        assert_eq!(RowJustify::default(), RowJustify::Start);
        assert_eq!(RowAlign::default(), RowAlign::Top);
        assert_eq!(Col::default().span, 24);
        assert_eq!(Col::default().offset, 0);
        assert_eq!(Col::default().push, 0);
        assert_eq!(Col::default().pull, 0);

        let r = Row::new();
        assert_eq!(r.gutter, 0.0);
        assert!(r.wrap);
        assert!(r.align.is_none());

        assert_eq!(sanitize_gutter(-10.0), 0.0);
        assert_eq!(sanitize_gutter(f32::NAN), 0.0);
        assert_eq!(sanitize_gutter(f32::INFINITY), 0.0);
        assert_eq!(sanitize_gutter(20.0), 20.0);
    }

    #[test]
    fn responsive_breakpoints_cascade_per_field_like_col_scss() {
        let col_spec = Col::new(24)
            .xs_spec(ColSpec::span(24).offset(1))
            .sm_spec(ColSpec::span(12).offset(2).push(1))
            .md(8)
            .lg_spec(ColSpec::span(6).pull(2))
            .xl(0);

        assert_eq!(
            col_spec.resolve(Breakpoint::Xs),
            ResolvedCol {
                span: 24,
                offset: 1,
                push: 0,
                pull: 0,
            }
        );
        assert_eq!(
            col_spec.resolve(Breakpoint::Sm),
            ResolvedCol {
                span: 12,
                offset: 2,
                push: 1,
                pull: 0,
            }
        );
        // `md` overrides only `span`; `offset`/`push` stay inherited from `sm`.
        assert_eq!(
            col_spec.resolve(Breakpoint::Md),
            ResolvedCol {
                span: 8,
                offset: 2,
                push: 1,
                pull: 0,
            }
        );
        // `lg` overrides `span` and `pull`; `offset`/`push` remain inherited from `sm`.
        assert_eq!(
            col_spec.resolve(Breakpoint::Lg),
            ResolvedCol {
                span: 6,
                offset: 2,
                push: 1,
                pull: 2,
            }
        );
        // `xl` sets `span = 0` (hidden).
        assert_eq!(col_spec.resolve(Breakpoint::Xl).span, 0);

        // Values above 24 clamp to 24.
        let clamped = Col::new(40).offset(30).push(28).pull(99);
        assert_eq!(
            clamped.resolve(Breakpoint::Lg),
            ResolvedCol {
                span: 24,
                offset: 24,
                push: 24,
                pull: 24,
            }
        );

        // `ColSpec::from(u8)` convenience conversion.
        assert_eq!(ColSpec::from(6), ColSpec::span(6));
    }

    #[test]
    fn grid_24_col_widths_wrapping_and_hidden_zero_span() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(480.0, 400.0)
                .child(
                    Row::new()
                        .key("r-basic")
                        .cols([
                            Col::new(12).key("c12-a").child(el().h(20.0)),
                            Col::new(12).key("c12-b").child(el().h(20.0)),
                            Col::new(8).key("c8-a").child(el().h(20.0)),
                            Col::new(8).key("c8-b").child(el().h(20.0)),
                            Col::new(8).key("c8-c").child(el().h(20.0)),
                            Col::new(0).key("c0").child(el().h(20.0)),
                            Col::new(6).key("c6").child(el().h(20.0)),
                            Col::new(18).key("c18").child(el().h(20.0)),
                        ])
                        .build(&cx),
                )
                .child(
                    Row::new()
                        .key("r-nowrap")
                        .wrap(false)
                        .cols([
                            Col::new(16).key("nw-a").child(el().h(20.0)),
                            Col::new(16).key("nw-b").child(el().h(20.0)),
                        ])
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (480.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        assert!(approx_eq(rect("c12-a")[2], 240.0));
        assert!(approx_eq(rect("c12-b")[2], 240.0));
        assert!(approx_eq(rect("c12-b")[0], 240.0));

        assert!(approx_eq(rect("c8-a")[2], 160.0));
        assert!(approx_eq(rect("c8-a")[1], 20.0));
        assert!(approx_eq(rect("c8-b")[0], 160.0));
        assert!(approx_eq(rect("c8-c")[0], 320.0));

        // Zero-span column is hidden and takes no flow space.
        assert!(approx_eq(rect("c6")[0], 0.0));
        assert!(approx_eq(rect("c6")[1], 40.0));
        assert!(approx_eq(rect("c6")[2], 120.0));
        assert!(approx_eq(rect("c18")[0], 120.0));
        assert!(approx_eq(rect("c18")[2], 360.0));

        // `wrap(false)` keeps overflowing columns on the same line.
        assert!(approx_eq(rect("nw-a")[1], rect("nw-b")[1]));
        assert!(approx_eq(rect("nw-a")[2], 320.0));
        assert!(approx_eq(rect("nw-b")[0], 320.0));
    }

    #[test]
    fn gutter_spacing_keeps_outer_content_edges_flush() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col().size(400.0, 200.0).child(
                Row::new()
                    .key("r-gutter")
                    .gutter(20.0)
                    .cols([
                        Col::new(6).key("gc0").child(el().key("gi0").h(30.0)),
                        Col::new(6).key("gc1").child(el().key("gi1").h(30.0)),
                        Col::new(6).key("gc2").child(el().key("gi2").h(30.0)),
                        Col::new(6).key("gc3").child(el().key("gi3").h(30.0)),
                    ])
                    .build(&cx),
            )
        }

        let mut rt = Runtime::new(St, view, (400.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        let (i0, i1, i2, i3) = (rect("gi0"), rect("gi1"), rect("gi2"), rect("gi3"));
        assert!(approx_eq(i0[0], 0.0), "left edge={}", i0[0]);
        assert!(approx_eq(i3[0] + i3[2], 400.0), "right edge={}", i3[0] + i3[2]);
        assert!(approx_eq(i1[0] - (i0[0] + i0[2]), 20.0));
        assert!(approx_eq(i2[0] - (i1[0] + i1[2]), 20.0));
        assert!(approx_eq(i3[0] - (i2[0] + i2[2]), 20.0));
        assert!(approx_eq(i0[2], 85.0));
    }

    #[test]
    fn offset_positions_columns_with_and_without_gutter() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(480.0, 240.0)
                .child(
                    Row::new()
                        .key("r-off")
                        .cols([
                            Col::new(6).key("o-a").child(el().h(20.0)),
                            Col::new(6).offset(6).key("o-b").child(el().h(20.0)),
                        ])
                        .build(&cx),
                )
                .child(
                    Row::new()
                        .key("r-off-sb")
                        .justify(RowJustify::SpaceBetween)
                        .cols([
                            Col::new(6).key("sb-a").child(el().h(20.0)),
                            Col::new(6).offset(6).key("sb-b").child(el().h(20.0)),
                        ])
                        .build(&cx),
                )
                .child(
                    Row::new()
                        .key("r-off-gutter")
                        .gutter(20.0)
                        .cols([
                            Col::new(6).key("og-a").child(el().key("ogi-a").h(20.0)),
                            Col::new(6)
                                .offset(6)
                                .key("og-b")
                                .child(el().key("ogi-b").h(20.0)),
                        ])
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (480.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        // `o-a`: [0, 120], `o-b` offset 6: [240, 360].
        assert!(approx_eq(rect("o-a")[0], 0.0));
        assert!(approx_eq(rect("o-a")[2], 120.0));
        assert!(approx_eq(rect("o-b")[0], 240.0));
        assert!(approx_eq(rect("o-b")[2], 120.0));

        // SpaceBetween treats `sb-b` (with its offset wrapper) as a single item flush to 480.
        assert!(approx_eq(rect("sb-a")[0], 0.0));
        assert!(approx_eq(rect("sb-b")[0] + rect("sb-b")[2], 480.0));
        assert!(approx_eq(rect("sb-b")[2], 120.0));

        // Gutter=20 on 480px row -> total row 500px (-10..490), slot=125px, content=105px.
        assert!(approx_eq(rect("ogi-a")[0], 0.0));
        assert!(approx_eq(rect("ogi-a")[2], 105.0));
        assert!(approx_eq(rect("ogi-b")[0], 250.0));
        assert!(approx_eq(rect("ogi-b")[2], 105.0));
    }

    #[test]
    fn push_and_pull_swap_visually_without_shifting_siblings() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col().size(480.0, 120.0).child(
                Row::new()
                    .key("r-pp")
                    .cols([
                        Col::new(6).push(6).key("pp-a").child(el().h(24.0)),
                        Col::new(6).pull(6).key("pp-b").child(el().h(24.0)),
                        Col::new(6).key("pp-c").child(el().h(24.0)),
                    ])
                    .build(&cx),
            )
        }

        let mut rt = Runtime::new(St, view, (480.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        // `pp-a` pushed right by 6 cols -> [120, 240]; `pp-b` pulled left by 6 cols -> [0, 120].
        assert!(approx_eq(rect("pp-a")[0], 120.0));
        assert!(approx_eq(rect("pp-a")[2], 120.0));
        assert!(approx_eq(rect("pp-b")[0], 0.0));
        assert!(approx_eq(rect("pp-b")[2], 120.0));
        // Unshifted sibling `pp-c` stays at [240, 360].
        assert!(approx_eq(rect("pp-c")[0], 240.0));
        assert!(approx_eq(rect("pp-c")[2], 120.0));
        // Auto height flows through push/pull wrappers.
        assert!(approx_eq(rect("r-pp")[3], 24.0));
    }

    #[test]
    fn justify_and_align_variants_match_element_plus() {
        struct St;
        fn make_justify(cx: &UiCtx, key: &str, justify: RowJustify) -> El {
            Row::new()
                .key(key)
                .justify(justify)
                .cols([
                    Col::new(6).key(format!("{key}-0")).child(el().h(20.0)),
                    Col::new(6).key(format!("{key}-1")).child(el().h(20.0)),
                    Col::new(6).key(format!("{key}-2")).child(el().h(20.0)),
                ])
                .build(cx)
        }
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(480.0, 400.0)
                .child(make_justify(&cx, "j-start", RowJustify::Start))
                .child(make_justify(&cx, "j-end", RowJustify::End))
                .child(make_justify(&cx, "j-center", RowJustify::Center))
                .child(make_justify(&cx, "j-around", RowJustify::SpaceAround))
                .child(make_justify(&cx, "j-between", RowJustify::SpaceBetween))
                .child(make_justify(&cx, "j-evenly", RowJustify::SpaceEvenly))
                .child(
                    Row::new()
                        .key("a-mid")
                        .align(RowAlign::Middle)
                        .cols([
                            Col::new(6).key("am-0").child(el().h(10.0)),
                            Col::new(6).key("am-1").child(el().h(50.0)),
                        ])
                        .build(&cx),
                )
                .child(
                    Row::new()
                        .key("a-bot")
                        .align(RowAlign::Bottom)
                        .cols([
                            Col::new(6).key("ab-0").child(el().h(10.0)),
                            Col::new(6).key("ab-1").child(el().h(50.0)),
                        ])
                        .build(&cx),
                )
                .child(
                    Row::new()
                        .key("a-top")
                        .align(RowAlign::Top)
                        .cols([
                            Col::new(6).key("at-0").child(el().h(10.0)),
                            Col::new(6).key("at-1").child(el().h(50.0)),
                        ])
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (480.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        // Free space = 480 - 3 * 120 = 120.
        assert!(approx_eq(rect("j-start-0")[0], 0.0));
        assert!(approx_eq(rect("j-end-0")[0], 120.0));
        assert!(approx_eq(rect("j-center-0")[0], 60.0));
        assert!(approx_eq(rect("j-around-0")[0], 20.0));
        assert!(approx_eq(rect("j-around-1")[0], 180.0));
        assert!(approx_eq(rect("j-between-0")[0], 0.0));
        assert!(approx_eq(rect("j-between-1")[0], 180.0));
        assert!(approx_eq(rect("j-between-2")[0], 360.0));
        assert!(approx_eq(rect("j-evenly-0")[0], 30.0));
        assert!(approx_eq(rect("j-evenly-1")[0], 180.0));
        assert!(approx_eq(rect("j-evenly-2")[0], 330.0));

        assert!(approx_eq(rect("am-0")[1] - rect("am-1")[1], 20.0));
        assert!(approx_eq(rect("ab-0")[1] - rect("ab-1")[1], 40.0));
        assert!(approx_eq(rect("at-0")[1], rect("at-1")[1]));
    }

    #[test]
    fn col_responsive_build_uses_theme_breakpoint() {
        struct St(f32);
        fn view(st: &St, _: &mut Cx<St>) -> El {
            let theme = ElTheme::light().with_viewport(st.0);
            let cx = UiCtx::standalone(&theme);
            col().size(240.0, 60.0).child(
                Row::new()
                    .cols([
                        Col::new(24)
                            .xs(8)
                            .sm(6)
                            .md(4)
                            .lg(3)
                            .xl(1)
                            .key("resp-a")
                            .child(el().h(20.0)),
                        Col::new(24)
                            .xs(4)
                            .sm(6)
                            .md(8)
                            .lg(9)
                            .xl(11)
                            .key("resp-b")
                            .child(el().h(20.0)),
                    ])
                    .build(&cx),
            )
        }

        // Row width is 240.0 -> 10.0 px per column.
        for (vp, span_a, span_b) in [
            (480.0, 8.0, 4.0),
            (768.0, 6.0, 6.0),
            (992.0, 4.0, 8.0),
            (1200.0, 3.0, 9.0),
            (1920.0, 1.0, 11.0),
        ] {
            let mut rt = Runtime::new(St(vp), view, (240.0, 60.0), Env::new(true, 1.0));
            rt.frame(0.0);
            let els = rt.elements();
            let ra = els.iter().find(|e| e.key.as_deref() == Some("resp-a")).unwrap().rect;
            let rb = els.iter().find(|e| e.key.as_deref() == Some("resp-b")).unwrap().rect;
            assert!(approx_eq(ra[2], span_a * 10.0), "vp={vp} got {}", ra[2]);
            assert!(approx_eq(rb[2], span_b * 10.0), "vp={vp} got {}", rb[2]);
        }
    }
}
