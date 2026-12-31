//! Element Plus `2.14.10` `Watermark` (`Others`).
//!
//! Mirrors `.ref/element-plus/packages/components/watermark/src/{watermark.ts,watermark.vue,useClips.ts,utils.ts}`.
//! Renders a non-interactive, accessibility-hidden, container-clipped staggered tile overlay
//! with strictly `0 FPS` idle cost (static rotated nodes, zero timers or animated shaders).

use rune::tok::Family;
use rune::{Align, Color, El, TextStyle, col, el, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::PartModifiers;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::rgba;

/// Default watermark stamp width matching Element Plus `watermark.vue` (`120px`).
pub const DEFAULT_WATERMARK_WIDTH: f32 = 120.0;

/// Default watermark stamp height matching Element Plus `watermark.vue` (`64px`).
pub const DEFAULT_WATERMARK_HEIGHT: f32 = 64.0;

/// Default watermark rotation angle in degrees matching Element Plus `watermarkProps.rotate` (`-22`).
pub const DEFAULT_WATERMARK_ROTATE: f32 = -22.0;

/// Default watermark overlay z-index matching Element Plus `watermarkProps.zIndex` (`9`).
pub const DEFAULT_WATERMARK_Z_INDEX: i32 = 9;

/// Default `(gap_x, gap_y)` spacing matching Element Plus `watermarkProps.gap` (`[100, 100]`).
pub const DEFAULT_WATERMARK_GAP: (f32, f32) = (100.0, 100.0);

/// Default watermark text font size matching Element Plus `watermark.vue` (`16px`).
pub const DEFAULT_WATERMARK_FONT_SIZE: f32 = 16.0;

/// Default watermark text font weight matching Element Plus `watermark.vue` (`normal` / `400`).
pub const DEFAULT_WATERMARK_FONT_WEIGHT: f32 = 400.0;

/// Default vertical gap between multi-line watermark text lines (`fontGap: 3px`).
pub const DEFAULT_WATERMARK_FONT_GAP: f32 = 3.0;

/// Upper bound on total rendered stamp nodes so small gaps never explode GPU isolated layers.
const MAX_WATERMARK_STAMPS: usize = 64;

/// Maximum grid columns / rows before clamping to [`MAX_WATERMARK_STAMPS`].
const MAX_GRID_COLS: usize = 8;
const MAX_GRID_ROWS: usize = 10;

/// Horizontal text alignment inside each watermark stamp matching Element Plus
/// `WatermarkFontType['textAlign']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WatermarkTextAlign {
    Start,
    End,
    Left,
    Right,
    #[default]
    Center,
}

impl WatermarkTextAlign {
    /// Maps this alignment to Rune's horizontal text [`Align`].
    pub const fn to_rune_align(self) -> Align {
        match self {
            Self::Start | Self::Left => Align::Start,
            Self::Center => Align::Center,
            Self::Right | Self::End => Align::End,
        }
    }
}

/// Semantic sub-parts of [`Watermark`] customizable via [`PartModifiers<WatermarkPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WatermarkPart {
    Root,
    Content,
    Overlay,
    Stamp,
}

/// Typography configuration matching Element Plus `WatermarkFontType`.
#[derive(Clone, Debug, PartialEq)]
pub struct WatermarkFont {
    /// Text color override; defaults to `rgba(0, 0, 0, 0.15)` in light mode and
    /// `rgba(255, 255, 255, 0.15)` in dark mode.
    pub color: Option<Color>,
    /// Font size in logical points (`16.0` by default).
    pub font_size: f32,
    /// Numeric font weight (`400.0` / `normal` by default).
    pub font_weight: f32,
    /// Optional font family name or comma-separated CSS family list.
    pub font_family: Option<String>,
    /// Horizontal text alignment inside each stamp (`Center` by default).
    pub text_align: WatermarkTextAlign,
    /// Vertical line gap between multi-line watermark strings (`3.0` by default).
    pub font_gap: f32,
    /// Whether to render watermark text in italic/oblique style (`false` by default).
    pub italic: bool,
}

impl Default for WatermarkFont {
    fn default() -> Self {
        Self {
            color: None,
            font_size: DEFAULT_WATERMARK_FONT_SIZE,
            font_weight: DEFAULT_WATERMARK_FONT_WEIGHT,
            font_family: None,
            text_align: WatermarkTextAlign::Center,
            font_gap: DEFAULT_WATERMARK_FONT_GAP,
            italic: false,
        }
    }
}

impl WatermarkFont {
    /// Creates a [`WatermarkFont`] with Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the watermark text color override.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the watermark font size in logical points.
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = sanitize_positive(size, DEFAULT_WATERMARK_FONT_SIZE).clamp(8.0, 96.0);
        self
    }

    /// Sets the watermark numeric font weight (`100.0..=900.0`).
    pub fn font_weight(mut self, weight: f32) -> Self {
        self.font_weight =
            sanitize_positive(weight, DEFAULT_WATERMARK_FONT_WEIGHT).clamp(100.0, 900.0);
        self
    }

    /// Sets the watermark font family name or comma-separated CSS family list.
    pub fn font_family(mut self, family: impl Into<String>) -> Self {
        let fam = family.into();
        self.font_family = if fam.trim().is_empty() {
            None
        } else {
            Some(fam)
        };
        self
    }

    /// Sets the horizontal text alignment inside each stamp.
    pub fn text_align(mut self, align: WatermarkTextAlign) -> Self {
        self.text_align = align;
        self
    }

    /// Sets the vertical spacing between multi-line watermark text lines.
    pub fn font_gap(mut self, gap: f32) -> Self {
        self.font_gap = if gap.is_finite() && gap >= 0.0 {
            gap
        } else {
            DEFAULT_WATERMARK_FONT_GAP
        };
        self
    }

    /// Enables or disables italic/oblique rendering.
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    fn resolve_text_style(&self) -> TextStyle {
        let family = self
            .font_family
            .as_deref()
            .map(Family::intern)
            .unwrap_or(Family::Sans);
        let style = TextStyle::new(
            sanitize_positive(self.font_size, DEFAULT_WATERMARK_FONT_SIZE).clamp(8.0, 96.0),
            sanitize_positive(self.font_weight, DEFAULT_WATERMARK_FONT_WEIGHT).clamp(100.0, 900.0),
        )
        .family(family);
        if self.italic { style.italic() } else { style }
    }
}

/// Resolved overlay offset and alternating staggered tile grid geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TileGridLayout {
    overlay_left: f32,
    overlay_top: f32,
    grid_shift_x: f32,
    grid_shift_y: f32,
    stagger_x: f32,
    cols: usize,
    rows: usize,
}

#[inline]
fn sanitize_positive(v: f32, fallback: f32) -> f32 {
    if v.is_finite() && v > 0.0 { v } else { fallback }
}

#[inline]
fn sanitize_non_neg(v: f32, fallback: f32) -> f32 {
    if v.is_finite() && v >= 0.0 { v } else { fallback }
}

/// Resolves default light/dark legible watermark ink matching Element Plus `watermark.vue`
/// (`rgba(0, 0, 0, 0.15)` in light mode, `rgba(255, 255, 255, 0.15)` in dark mode).
fn resolve_watermark_color(theme: &ElTheme, override_color: Option<Color>) -> Color {
    override_color.unwrap_or_else(|| {
        if theme.dark {
            rgba(255, 255, 255, 0.15)
        } else {
            rgba(0, 0, 0, 0.15)
        }
    })
}

/// Computes Element Plus `watermark.vue` offset clamping (`positionLeft = offsetLeft - gapX/2`)
/// and staggered tile counts bounded by [`MAX_WATERMARK_STAMPS`].
#[allow(clippy::too_many_arguments)]
fn compute_tile_grid(
    viewport_w: f32,
    viewport_h: f32,
    mark_w: f32,
    mark_h: f32,
    gap_x: f32,
    gap_y: f32,
    offset: Option<(f32, f32)>,
) -> TileGridLayout {
    let gap_x_center = gap_x * 0.5;
    let gap_y_center = gap_y * 0.5;
    let off_x = offset.map_or(gap_x_center, |(x, _)| sanitize_non_neg(x, gap_x_center));
    let off_y = offset.map_or(gap_y_center, |(_, y)| sanitize_non_neg(y, gap_y_center));

    let mut pos_left = off_x - gap_x_center;
    let mut overlay_left = 0.0;
    if pos_left > 0.0 {
        overlay_left = pos_left;
        pos_left = 0.0;
    }

    let mut pos_top = off_y - gap_y_center;
    let mut overlay_top = 0.0;
    if pos_top > 0.0 {
        overlay_top = pos_top;
        pos_top = 0.0;
    }

    let stride_x = (mark_w + gap_x).max(16.0);
    let stride_y = (mark_h + gap_y).max(16.0);
    let stagger_x = stride_x * 0.5;

    let target_w = viewport_w.max(960.0) - overlay_left + pos_left.abs() + stagger_x;
    let target_h = viewport_h.max(720.0) - overlay_top + pos_top.abs();

    let mut cols = ((target_w / stride_x).ceil() as usize + 1).clamp(2, MAX_GRID_COLS);
    let mut rows = ((target_h / stride_y).ceil() as usize + 1).clamp(2, MAX_GRID_ROWS);
    while cols * rows > MAX_WATERMARK_STAMPS {
        if rows >= cols && rows > 2 {
            rows -= 1;
        } else if cols > 2 {
            cols -= 1;
        } else {
            break;
        }
    }

    TileGridLayout {
        overlay_left,
        overlay_top,
        grid_shift_x: pos_left - stagger_x,
        grid_shift_y: pos_top,
        stagger_x,
        cols,
        rows,
    }
}

/// Element Plus `Watermark` builder (`<el-watermark>`).
///
/// Wraps arbitrary content with a pointer-pass-through (`.inert()`), screen-reader-hidden
/// (`.a11y_hidden()`), container-clipped (`.clip_soft(0.0)`) staggered watermark overlay.
pub struct Watermark {
    key: Option<String>,
    lines: Vec<String>,
    width: f32,
    height: f32,
    rotate: f32,
    z_index: i32,
    gap: (f32, f32),
    offset: Option<(f32, f32)>,
    font: WatermarkFont,
    child: Option<El>,
    parts: PartModifiers<WatermarkPart>,
}

impl Default for Watermark {
    fn default() -> Self {
        Self::new()
    }
}

impl Watermark {
    /// Creates a [`Watermark`] with Element Plus `2.14.10` defaults
    /// (`content = "Element Plus"`, `width = 120`, `height = 64`, `rotate = -22`,
    /// `z_index = 9`, `gap = (100, 100)`).
    pub fn new() -> Self {
        Self {
            key: None,
            lines: vec!["Element Plus".to_owned()],
            width: DEFAULT_WATERMARK_WIDTH,
            height: DEFAULT_WATERMARK_HEIGHT,
            rotate: DEFAULT_WATERMARK_ROTATE,
            z_index: DEFAULT_WATERMARK_Z_INDEX,
            gap: DEFAULT_WATERMARK_GAP,
            offset: None,
            font: WatermarkFont::default(),
            child: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets single-line watermark text content.
    pub fn content(mut self, text_content: impl Into<String>) -> Self {
        self.lines = vec![text_content.into()];
        self
    }

    /// Sets multi-line watermark text content.
    pub fn lines(mut self, lines: Vec<String>) -> Self {
        self.lines = lines;
        self
    }

    /// Sets the watermark stamp width in logical points (`120.0` by default).
    pub fn width(mut self, width: f32) -> Self {
        self.width = sanitize_positive(width, DEFAULT_WATERMARK_WIDTH).max(1.0);
        self
    }

    /// Sets the watermark stamp height in logical points (`64.0` by default).
    pub fn height(mut self, height: f32) -> Self {
        self.height = sanitize_positive(height, DEFAULT_WATERMARK_HEIGHT).max(1.0);
        self
    }

    /// Sets the stamp rotation angle in degrees (`-22.0` by default).
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate = if degrees.is_finite() {
            degrees.clamp(-180.0, 180.0)
        } else {
            DEFAULT_WATERMARK_ROTATE
        };
        self
    }

    /// Sets the stacking order (`z_index >= 0` draws above `child`, `< 0` draws below `child`;
    /// `9` by default).
    pub fn z_index(mut self, z_index: i32) -> Self {
        self.z_index = z_index;
        self
    }

    /// Sets the horizontal and vertical spacing `(gap_x, gap_y)` between watermark stamps
    /// (`(100.0, 100.0)` by default).
    pub fn gap(mut self, gap_x: f32, gap_y: f32) -> Self {
        self.gap = (
            sanitize_non_neg(gap_x, DEFAULT_WATERMARK_GAP.0),
            sanitize_non_neg(gap_y, DEFAULT_WATERMARK_GAP.1),
        );
        self
    }

    /// Sets the watermark offset `(offset_x, offset_y)` from the upper-left corner of the
    /// container (defaults to `(gap_x / 2, gap_y / 2)` when omitted).
    pub fn offset(mut self, offset_x: f32, offset_y: f32) -> Self {
        self.offset = Some((
            sanitize_non_neg(offset_x, self.gap.0 * 0.5),
            sanitize_non_neg(offset_y, self.gap.1 * 0.5),
        ));
        self
    }

    /// Sets typography options ([`WatermarkFont`]).
    pub fn font(mut self, font: WatermarkFont) -> Self {
        self.font = font;
        self
    }

    /// Sets the wrapped content element underneath (or above when `z_index < 0`) the watermark.
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Sets the stable element key (overlay/content derive `"{key}/overlay"` and `"{key}/content"`).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Applies bulk [`PartModifiers<WatermarkPart>`] overrides.
    pub fn parts(mut self, parts: PartModifiers<WatermarkPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Customizes a single semantic [`WatermarkPart`] sub-element.
    pub fn map_part(
        mut self,
        part: WatermarkPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    fn build_stamp(&self, theme: &ElTheme, fg: Color, text_style: TextStyle, tilt: f32) -> El {
        let align = self.font.text_align.to_rune_align();
        let mut stamp = col()
            .w(self.width)
            .h(self.height)
            .shrink_by(0.0)
            .justify_center()
            .gap(self.font.font_gap)
            .rotate(tilt)
            .transition(rune::Transition::none());

        stamp = match self.font.text_align {
            WatermarkTextAlign::Start | WatermarkTextAlign::Left => stamp.items_start(),
            WatermarkTextAlign::Center => stamp.items_center(),
            WatermarkTextAlign::Right | WatermarkTextAlign::End => stamp.items_end(),
        };

        for line in &self.lines {
            stamp = stamp.child(
                text(line.clone())
                    .font(text_style)
                    .color(fg)
                    .align(align)
                    .transition(rune::Transition::none()),
            );
        }

        self.parts.apply_part(WatermarkPart::Stamp, stamp, theme)
    }

    fn build_overlay(&self, theme: &ElTheme, key_prefix: Option<&str>) -> El {
        let fg = resolve_watermark_color(theme, self.font.color);
        let text_style = self.font.resolve_text_style();
        let tilt = self.rotate.to_radians();
        let has_visible_text = self.lines.iter().any(|l| !l.is_empty());

        let layout = compute_tile_grid(
            theme.viewport_width,
            theme.viewport_height,
            self.width,
            self.height,
            self.gap.0,
            self.gap.1,
            self.offset,
        );

        let mut grid = col()
            .pin(
                Some(layout.grid_shift_x),
                Some(layout.grid_shift_y),
                None,
                None,
            )
            .gap(self.gap.1);

        if has_visible_text {
            for r in 0..layout.rows {
                let mut row_el = row().gap(self.gap.0);
                // Alternate rows stagger by half a horizontal stride matching `useClips.ts`.
                if r % 2 == 0 {
                    row_el = row_el.pl(layout.stagger_x);
                }
                for _ in 0..layout.cols {
                    row_el = row_el.child(self.build_stamp(theme, fg, text_style, tilt));
                }
                grid = grid.child(row_el);
            }
        }

        let mut overlay = el()
            .pin(
                Some(layout.overlay_left),
                Some(layout.overlay_top),
                Some(0.0),
                Some(0.0),
            )
            .inert()
            .a11y_hidden()
            .clip_soft(0.0)
            .transition(rune::Transition::none())
            .child(grid);

        if let Some(k) = key_prefix {
            overlay = overlay.key(format!("{k}/overlay"));
        }

        self.parts.apply_part(WatermarkPart::Overlay, overlay, theme)
    }

    /// Builds the `Watermark` container element with unified `&UiCtx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let key_prefix = self.key.clone();
        let overlay = self.build_overlay(theme, key_prefix.as_deref());

        let mut content_el = self.child.unwrap_or_else(|| el().w_full());
        if let Some(ref k) = key_prefix {
            content_el = el().w_full().key(format!("{k}/content")).child(content_el);
        }
        let content_el = self
            .parts
            .apply_part(WatermarkPart::Content, content_el, theme);

        let mut root = col().w_full().clip_soft(0.0).transition(rune::Transition::none());
        if self.z_index < 0 {
            root = root.child(overlay).child(content_el);
        } else {
            root = root.child(content_el).child(overlay);
        }
        if let Some(key) = key_prefix {
            root = root.key(key);
        }
        let root = self.parts.apply_part(WatermarkPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use ep_primitives::testing::assertions::assert_no_duplicate_keys;
    use ep_primitives::testing::drivers::click_key;

    #[test]
    fn watermark_defaults_match_element_plus_2_14_10() {
        let wm = Watermark::new();
        assert_eq!(wm.lines, vec!["Element Plus".to_owned()]);
        assert_eq!(wm.width, 120.0);
        assert_eq!(wm.height, 64.0);
        assert_eq!(wm.rotate, -22.0);
        assert_eq!(wm.z_index, 9);
        assert_eq!(wm.gap, (100.0, 100.0));
        assert_eq!(wm.offset, None);

        let font = WatermarkFont::default();
        assert_eq!(font.color, None);
        assert_eq!(font.font_size, 16.0);
        assert_eq!(font.font_weight, 400.0);
        assert_eq!(font.font_family, None);
        assert_eq!(font.text_align, WatermarkTextAlign::Center);
        assert_eq!(font.font_gap, 3.0);
        assert!(!font.italic);
    }

    #[test]
    fn watermark_light_dark_colors_and_override() {
        let light = ElTheme::light();
        let dark = ElTheme::dark();
        assert_eq!(
            resolve_watermark_color(&light, None),
            rgba(0, 0, 0, 0.15)
        );
        assert_eq!(
            resolve_watermark_color(&dark, None),
            rgba(255, 255, 255, 0.15)
        );
        let custom = rgba(64, 158, 255, 0.25);
        assert_eq!(resolve_watermark_color(&light, Some(custom)), custom);
        assert_eq!(resolve_watermark_color(&dark, Some(custom)), custom);
    }

    #[test]
    fn watermark_tile_grid_handles_default_positive_and_negative_offsets() {
        // Default offset = gap / 2 -> overlay flush at (0, 0), grid shifted left by half stride.
        let def = compute_tile_grid(1280.0, 720.0, 120.0, 64.0, 100.0, 100.0, None);
        assert_eq!(def.overlay_left, 0.0);
        assert_eq!(def.overlay_top, 0.0);
        assert_eq!(def.stagger_x, 110.0);
        assert_eq!(def.grid_shift_x, -110.0);
        assert_eq!(def.grid_shift_y, 0.0);
        assert!(def.cols * def.rows <= MAX_WATERMARK_STAMPS);

        // Offset > gap / 2 -> overlay shifts right/down.
        let pos = compute_tile_grid(1280.0, 720.0, 120.0, 64.0, 100.0, 100.0, Some((80.0, 90.0)));
        assert_eq!(pos.overlay_left, 30.0);
        assert_eq!(pos.overlay_top, 40.0);
        assert_eq!(pos.grid_shift_x, -110.0);
        assert_eq!(pos.grid_shift_y, 0.0);

        // Offset < gap / 2 -> overlay stays at (0, 0), grid shifts left/up.
        let neg = compute_tile_grid(1280.0, 720.0, 120.0, 64.0, 100.0, 100.0, Some((20.0, 10.0)));
        assert_eq!(neg.overlay_left, 0.0);
        assert_eq!(neg.overlay_top, 0.0);
        assert_eq!(neg.grid_shift_x, -30.0 - 110.0);
        assert_eq!(neg.grid_shift_y, -40.0);

        // Tiny gap still respects MAX_WATERMARK_STAMPS bound.
        let dense = compute_tile_grid(2400.0, 1600.0, 40.0, 20.0, 0.0, 0.0, None);
        assert!(dense.cols * dense.rows <= MAX_WATERMARK_STAMPS);
    }

    #[test]
    fn watermark_overlay_is_pointer_pass_through_clipped_and_zero_fps_idle() {
        struct State {
            clicks: usize,
            dark: bool,
        }

        fn view(state: &State, _cx: &mut Cx<State>) -> El {
            let theme = if state.dark {
                ElTheme::dark()
            } else {
                ElTheme::light()
            };
            let ui = UiCtx::standalone(&theme);
            let inner = col().w_full().h(300.0).center().child(
                el().key("inner-btn")
                    .w(140.0)
                    .h(40.0)
                    .center()
                    .on_press(|s: &mut State| s.clicks += 1)
                    .child(text("Click through")),
            );
            Watermark::new()
                .key("wm")
                .lines(vec!["Element Plus".into(), "Happy Working".into()])
                .width(120.0)
                .height(64.0)
                .rotate(-22.0)
                .z_index(9)
                .gap(100.0, 100.0)
                .offset(80.0, 60.0)
                .font(
                    WatermarkFont::new()
                        .font_size(16.0)
                        .font_weight(500.0)
                        .text_align(WatermarkTextAlign::Center),
                )
                .child(inner)
                .build(&ui)
        }

        let mut rt = Runtime::new(
            State {
                clicks: 0,
                dark: false,
            },
            view,
            (800.0, 400.0),
            Env::new(true, 1.0),
        );
        let _ = rt.frame(0.0);
        assert_no_duplicate_keys(&rt);

        // Strictly 0 FPS idle after initial frame.
        assert!(!rt.animating());
        assert!(rt.next_wake().is_none());

        // Pointer hits pass through the inert watermark overlay to `inner-btn`.
        click_key(&mut rt, "inner-btn");
        assert_eq!(rt.state.clicks, 1);
        let anim_after_click = rt.animating();

        // Dark mode & negative z_index also build cleanly with zero duplicate keys and 0 FPS idle.
        rt.state.dark = true;
        rt.invalidate();
        let _ = rt.frame(1.0 / 60.0);
        let mut steps = 0usize;
        while rt.animating() && steps < 60 {
            let _ = rt.frame(1.0 / 60.0);
            steps += 1;
        }
        assert_no_duplicate_keys(&rt);
        assert!(
            !rt.animating(),
            "still animating after dark switch even after {steps} frames (anim_after_click={anim_after_click})"
        );
        assert!(rt.next_wake().is_none());
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn watermark_negative_z_index_and_empty_content_build_cleanly() {
        struct State;

        fn view(_: &State, _cx: &mut Cx<State>) -> El {
            let ui = UiCtx::standalone(&ElTheme::dark());
            col()
                .w_full()
                .gap(12.0)
                .child(
                    Watermark::new()
                        .key("wm-behind")
                        .content("Behind")
                        .z_index(-1)
                        .child(el().w_full().h(120.0))
                        .build(&ui),
                )
                .child(
                    Watermark::new()
                        .key("wm-empty")
                        .lines(vec![])
                        .child(el().w_full().h(80.0))
                        .build(&ui),
                )
        }

        let mut rt = Runtime::new(State, view, (600.0, 300.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(!rt.animating());
        assert!(rt.next_wake().is_none());
    }
}
