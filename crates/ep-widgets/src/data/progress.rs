//! Element Plus `2.14.10` `Progress` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/progress/src/{progress.ts,progress.vue}` and
//! `.ref/element-plus/packages/theme-chalk/src/progress.scss`.
//!
//! Invariants:
//! - **Anti-aliased circular/dashboard rings**: reuses [`CircularArc`] (4× RGSS WGSL `sd_arc`,
//!   `clock = false`) with `gap_deg = 90.0` (`rate = 0.75`) for [`ProgressType::Dashboard`].
//! - **Strict `0 FPS` idle**: static `Line`, `Circle`, `Dashboard`, and non-flowing `striped`
//!   progress bars keep `clock = false` and attach no `LoopSpec`. Only `indeterminate` and
//!   `striped_flow` (when `theme.motion == true`) animate continuously.
//! - **Tabular numerals**: all percentage/label text uses [`ElTheme::font_tabular`] so live
//!   value updates never jitter horizontally.
//! - **Clean feature boundary**: depends only on `ep_primitives`, `ep_tokens`, and `rune`
//!   (`data = ["basic"]`).

use std::rc::Rc;
use std::sync::OnceLock;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{CHECK, CIRCLE_CHECK, CIRCLE_CLOSE, CLOSE, WARNING_FILLED};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{CircularArc, CircularArcCap, PartModifiers};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::hex;
use rune::{Anim, Color, Curve, Easing, El, ElementShader, LoopSpec, ShaderPending, ShaderSpec, ShaderUniforms, el, row, text};

/// Default progress bar / ring stroke width (`6px`, matching Element Plus `progress.ts`).
pub const DEFAULT_STROKE_WIDTH: f32 = 6.0;

/// Default circular / dashboard canvas width (`126px`, matching Element Plus `progress.ts`).
pub const DEFAULT_CIRCLE_WIDTH: f32 = 126.0;

/// Default indeterminate / striped-flow animation duration (`3.0s`, matching `progress.ts`).
pub const DEFAULT_DURATION_SECS: f32 = 3.0;

/// Bottom opening angle in degrees for [`ProgressType::Dashboard`] (`90°`, matching `rate = 0.75`).
pub const DASHBOARD_GAP_DEG: f32 = 90.0;

/// CSS `progress.scss` transition duration (`width 0.6s ease`) for linear bar updates.
const BAR_WIDTH_TRANSITION_SECS: f32 = 0.60;

/// CSS `progress.scss` stripe tile size (`1.25em` at `14px` base font = `17.5px`).
const STRIPE_TILE_SIZE_PT: f32 = 17.5;

/// CSS `progress.scss` stripe opacity (`rgba(0, 0, 0, 0.1)`).
const STRIPE_ALPHA: f32 = 0.10;

/// Anti-aliased 45° diagonal stripe overlay shader matching Element Plus `progress.scss`:
/// `linear-gradient(45deg, rgba(0,0,0,0.1) 25%, transparent 25%, transparent 50%, rgba(0,0,0,0.1) 50%, rgba(0,0,0,0.1) 75%, transparent 75%, transparent)`
/// with `background-size: 1.25em 1.25em`.
///
/// `params[0] = [tile_size_pt, duration_secs, flow_enabled (0/1), stripe_alpha]`.
const PROGRESS_STRIPE_WGSL: &str = r#"
@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let tile_pt = max(u_rune.params[0u].x, 4.0);
    let duration = max(u_rune.params[0u].y, 0.1);
    let flowing = u_rune.params[0u].z > 0.5;
    let alpha = clamp(u_rune.params[0u].w, 0.0, 1.0);

    let pt = in.uv * u_rune.size;
    let sc = max(u_rune.scale, 0.5);
    let aa = clamp(1.0 / (tile_pt * sc * 1.41421356), 0.008, 0.12);

    // Move right at a calm tile-periodic cadence matching CSS striped-flow.
    let shift = select(0.0, (u_rune.time / duration) * 6.0, flowing);
    let raw = (pt.x - pt.y) / tile_pt - shift;
    let phase = raw - floor(raw);

    let b1 = smoothstep(-aa, aa, phase) * (1.0 - smoothstep(0.25 - aa, 0.25 + aa, phase));
    let b2 = smoothstep(0.5 - aa, 0.5 + aa, phase) * (1.0 - smoothstep(0.75 - aa, 0.75 + aa, phase));
    let b0_wrap = smoothstep(1.0 - aa, 1.0 + aa, phase);
    let cov = clamp(max(max(b1, b2), b0_wrap), 0.0, 1.0);
    if (cov <= 1e-4) {
        return vec4<f32>(0.0);
    }
    return rune_from_srgb(vec4<f32>(0.0, 0.0, 0.0, cov * alpha));
}
"#;

static STRIPE_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

fn stripe_shader_spec() -> ShaderSpec {
    STRIPE_SHADER
        .get_or_init(|| ShaderSpec::new(PROGRESS_STRIPE_WGSL))
        .clone()
}

/// Visual layout mode matching Element Plus `ProgressProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressType {
    /// Horizontal linear progress bar.
    #[default]
    Line,
    /// Full 360° circular ring built with [`CircularArc`].
    Circle,
    /// 270° gauge arc (`90°` bottom gap) built with [`CircularArc`].
    Dashboard,
}

/// Semantic state matching Element Plus `ProgressProps['status']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressStatus {
    /// Default neutral/primary state showing percentage text.
    #[default]
    None,
    /// Completed success state (green fill and check icon).
    Success,
    /// Error / exception state (danger fill and close icon).
    Exception,
    /// Warning state (warning fill and warning icon).
    Warning,
}

/// Color threshold entry matching Element Plus `ProgressColor`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressColorStop {
    pub color: Color,
    pub percentage: f32,
}

impl ProgressColorStop {
    /// Creates a new color stop applied while `progress < percentage`.
    pub const fn new(color: Color, percentage: f32) -> Self {
        Self { color, percentage }
    }
}

/// Semantic sub-parts of [`Progress`] customizable via [`PartModifiers<ProgressPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProgressPart {
    Root,
    Bar,
    Track,
    Inner,
    Text,
    Circle,
}

#[derive(Clone)]
enum ProgressColor {
    Single(Color),
    Stops(Vec<ProgressColorStop>),
    Fn(Rc<dyn Fn(f32) -> Color>),
}

/// Element Plus `2.14.10` `Progress` builder (`<el-progress>`).
pub struct Progress {
    key: Option<String>,
    progress_type: ProgressType,
    percentage: f32,
    status: ProgressStatus,
    indeterminate: bool,
    duration: f32,
    stroke_width: f32,
    stroke_linecap: CircularArcCap,
    text_inside: bool,
    width: f32,
    show_text: bool,
    color: Option<ProgressColor>,
    striped: bool,
    striped_flow: bool,
    format: Option<Rc<dyn Fn(f32) -> String>>,
    content: Option<El>,
    max_width: Option<f32>,
    label: Option<String>,
    parts: PartModifiers<ProgressPart>,
}

impl Default for Progress {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl Progress {
    /// Creates a [`Progress`] bar with `percentage` in `0.0..=100.0`.
    pub fn new(percentage: f32) -> Self {
        Self {
            key: None,
            progress_type: ProgressType::Line,
            percentage: sanitize_percentage(percentage),
            status: ProgressStatus::None,
            indeterminate: false,
            duration: DEFAULT_DURATION_SECS,
            stroke_width: DEFAULT_STROKE_WIDTH,
            stroke_linecap: CircularArcCap::Round,
            text_inside: false,
            width: DEFAULT_CIRCLE_WIDTH,
            show_text: true,
            color: None,
            striped: false,
            striped_flow: false,
            format: None,
            content: None,
            max_width: None,
            label: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix; child nodes derive `"{key}/bar"`, `"{key}/track"`,
    /// `"{key}/slide"`, `"{key}/inner"`, `"{key}/stripes"`, `"{key}/circle"`, `"{key}/arc"`, and
    /// `"{key}/text"`.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the progress geometry (`Line`, `Circle`, or `Dashboard`).
    pub fn progress_type(mut self, progress_type: ProgressType) -> Self {
        self.progress_type = progress_type;
        self
    }

    /// Sets the progress percentage (`0.0..=100.0`; non-finite values normalize to `0.0`).
    pub fn percentage(mut self, percentage: f32) -> Self {
        self.percentage = sanitize_percentage(percentage);
        self
    }

    /// Sets the semantic status (`None`, `Success`, `Exception`, or `Warning`).
    pub fn status(mut self, status: ProgressStatus) -> Self {
        self.status = status;
        self
    }

    /// Enables indeterminate horizontal sweeping animation (`ProgressType::Line`).
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets animation duration in seconds for `indeterminate` and `striped_flow` (default `3.0`).
    pub fn duration(mut self, seconds: f32) -> Self {
        if seconds.is_finite() {
            self.duration = seconds.max(0.1);
        }
        self
    }

    /// Sets stroke height (for `Line`) or ring thickness (for `Circle`/`Dashboard`) in points.
    pub fn stroke_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.stroke_width = width.max(1.0);
        }
        self
    }

    /// Sets stroke end-cap shape for `Circle` and `Dashboard` arcs (default `Round`).
    pub fn stroke_linecap(mut self, cap: CircularArcCap) -> Self {
        self.stroke_linecap = cap;
        self
    }

    /// Places percentage/content text inside the bar track (`ProgressType::Line` only).
    pub fn text_inside(mut self, inside: bool) -> Self {
        self.text_inside = inside;
        self
    }

    /// Sets canvas diameter in points for `Circle` and `Dashboard` (default `126.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(8.0);
        }
        self
    }

    /// Controls whether percentage text or status icon is displayed (default `true`).
    pub fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Sets a single fill/stroke color, overriding [`Self::status`].
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(ProgressColor::Single(color));
        self
    }

    /// Sets threshold color stops matching Element Plus `color: ProgressColor[]`, overriding
    /// [`Self::status`].
    pub fn color_stops(mut self, stops: impl Into<Vec<ProgressColorStop>>) -> Self {
        let mut vec = stops.into();
        vec.sort_by(|a, b| a.percentage.total_cmp(&b.percentage));
        self.color = Some(ProgressColor::Stops(vec));
        self
    }

    /// Sets a dynamic color callback matching Element Plus `color: (percentage) => string`,
    /// overriding [`Self::status`].
    pub fn color_fn(mut self, f: impl Fn(f32) -> Color + 'static) -> Self {
        self.color = Some(ProgressColor::Fn(Rc::new(f)));
        self
    }

    /// Renders 45° diagonal stripes across the active linear bar.
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Animates the diagonal stripes when `striped(true)` and `theme.motion == true`.
    pub fn striped_flow(mut self, flow: bool) -> Self {
        self.striped_flow = flow;
        self
    }

    /// Sets a custom text formatter matching Element Plus `format`.
    pub fn format(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format = Some(Rc::new(f));
        self
    }

    /// Supplies custom slot content replacing the default percentage label or status icon.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Optionally caps linear bar root width in logical points.
    pub fn max_width(mut self, max_w: f32) -> Self {
        if max_w.is_finite() && max_w > 0.0 {
            self.max_width = Some(max_w);
        }
        self
    }

    /// Sets an accessible label for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Registers a part modifier hook for fine-grained styling of [`ProgressPart`] sub-elements.
    pub fn modify_part(
        mut self,
        part: ProgressPart,
        modifier: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, modifier);
        self
    }

    /// Resolves the active fill/stroke color using Element Plus precedence:
    /// explicit `color` / `color_stops` / `color_fn` -> `status` -> `theme.primary.base`.
    pub fn resolve_color(&self, theme: &ElTheme) -> Color {
        if let Some(ref spec) = self.color {
            match spec {
                ProgressColor::Single(c) => return *c,
                ProgressColor::Fn(f) => return f(self.percentage),
                ProgressColor::Stops(stops) => {
                    if let Some(c) = resolve_color_stop(stops, self.percentage) {
                        return c;
                    }
                }
            }
        }
        match self.progress_type {
            ProgressType::Line => status_semantic_color(self.status, theme),
            ProgressType::Circle | ProgressType::Dashboard => circular_status_color(self.status),
        }
    }

    /// Formats the progress readout string (custom `format` or default `"{pct}%"`).
    pub fn formatted_text(&self) -> String {
        if let Some(ref f) = self.format {
            f(self.percentage)
        } else {
            default_format_percentage(self.percentage)
        }
    }

    /// Builds the `Progress` element using the unified `&UiCtx` protocol.
    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let active_color = self.resolve_color(theme);
        let value_text = self.formatted_text();
        let pct = self.percentage;
        let is_indeterminate = self.indeterminate && self.progress_type == ProgressType::Line;
        let content = self.content.take();
        let label = self.label.take();
        let key = self.key.take();

        let root = match self.progress_type {
            ProgressType::Line => self.build_line(cx, active_color, &value_text, content, key.as_deref()),
            ProgressType::Circle | ProgressType::Dashboard => {
                self.build_circular(cx, active_color, &value_text, content, key.as_deref())
            }
        };

        let mut root = root
            .role("progressbar")
            .range_value(if is_indeterminate { f64::NAN } else { pct as f64 }, 0.0, 100.0)
            .a11y_value(value_text);

        if let Some(lbl) = label {
            root = root.label(lbl);
        }
        if let Some(k) = key {
            root = root.key(k);
        }
        self.parts.apply_part(ProgressPart::Root, root, theme)
    }

    fn build_line(
        &self,
        cx: &UiCtx,
        active_color: Color,
        value_text: &str,
        content: Option<El>,
        key: Option<&str>,
    ) -> El {
        let theme = cx.theme();
        let sw = self.stroke_width;
        let frac = (self.percentage / 100.0).clamp(0.0, 1.0);
        let track_radius = sw * 0.5;
        let track_bg = theme.border_color_lighter;
        let has_content = content.is_some();
        let show_inside = self.text_inside && (self.show_text || has_content);
        let show_outside = !self.text_inside && (self.show_text || has_content);
        let is_indeterminate = self.indeterminate && theme.motion;

        let mut inner = row()
            .w_frac(frac)
            .h_full()
            .min_w(0.0)
            .radius(track_radius)
            .fill(active_color)
            .clip_x()
            .clip_y()
            .center_y()
            .justify_end();

        if self.percentage <= 0.0 && !self.indeterminate {
            inner = inner.opacity(0.0);
        }

        if let Some(k) = key {
            inner = inner.key(format!("{k}/inner"));
        }

        if !is_indeterminate && theme.motion {
            inner = inner.frame_motion(Curve::tween(BAR_WIDTH_TRANSITION_SECS, Easing::EASE_OUT));
        } else {
            inner = inner.frame_motion(Anim::INSTANT);
        }

        if self.striped {
            let flow = self.striped_flow && theme.motion;
            let stripe_uniforms = ShaderUniforms::new().vec4([
                STRIPE_TILE_SIZE_PT,
                self.duration,
                if flow { 1.0 } else { 0.0 },
                STRIPE_ALPHA,
            ]);
            let mut stripe_el = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .inert()
                .a11y_hidden()
                .shader(
                    ElementShader::new(stripe_shader_spec())
                        .uniforms(stripe_uniforms)
                        .clock(flow)
                        .pending(ShaderPending::Hidden),
                );
            if let Some(k) = key {
                stripe_el = stripe_el.key(format!("{k}/stripes"));
            }
            inner = inner.child(stripe_el);
        }

        let mut pending_content = content;
        if show_inside {
            let inner_text = if let Some(slot) = pending_content.take() {
                slot
            } else {
                text(value_text.to_owned())
                    .font(theme.font_tabular(12.0).lh(12.0))
                    .color(Color::WHITE)
            };
            let mut text_box = row()
                .w_fit()
                .px(5.0)
                .center_y()
                .shrink_by(0.0)
                .child(inner_text);
            if let Some(k) = key {
                text_box = text_box.key(format!("{k}/text"));
            }
            inner = inner.child(self.parts.apply_part(ProgressPart::Text, text_box, theme));
        }

        let inner = self.parts.apply_part(ProgressPart::Inner, inner, theme);

        // Full-width container carries `LoopSpec::slide` so `[-1.0, 1.0]` sweeps completely across
        // the outer track regardless of `percentage`, matching CSS `left: -100% -> 100%`.
        let mut slide_layer = row().w_full().h_full().center_y().child(inner);
        if let Some(k) = key {
            slide_layer = slide_layer.key(format!("{k}/slide"));
        }
        if is_indeterminate {
            slide_layer = slide_layer.looping(
                LoopSpec::slide(self.duration as f64, [-1.0, 0.0], [1.0, 0.0])
                    .easing(Easing::EASE_IN_OUT),
            );
        }

        let mut track = el()
            .w_full()
            .h(sw)
            .radius(track_radius)
            .fill(track_bg)
            .clip_x()
            .clip_y()
            .child(slide_layer);
        if let Some(k) = key {
            track = track.key(format!("{k}/track"));
        }
        let track = self.parts.apply_part(ProgressPart::Track, track, theme);

        let mut bar_wrap = el().grow(1.0).min_w(0.0).child(track);
        if let Some(k) = key {
            bar_wrap = bar_wrap.key(format!("{k}/bar"));
        }
        let bar_wrap = self.parts.apply_part(ProgressPart::Bar, bar_wrap, theme);

        let mut root = row().w_full().min_w(0.0).center_y().child(bar_wrap);
        if let Some(max_w) = self.max_width {
            root = root.max_w(max_w);
        }

        if show_outside {
            let font_size = 12.0 + sw * 0.4;
            let text_content =
                self.build_text_or_icon(cx, font_size, value_text, true, pending_content);
            let mut text_node = row()
                .ml(5.0)
                .min_w(50.0)
                .shrink_by(0.0)
                .center_y()
                .child(text_content);
            if let Some(k) = key {
                text_node = text_node.key(format!("{k}/text"));
            }
            root = root.child(self.parts.apply_part(ProgressPart::Text, text_node, theme));
        }

        root
    }

    fn build_circular(
        &self,
        cx: &UiCtx,
        active_color: Color,
        value_text: &str,
        content: Option<El>,
        key: Option<&str>,
    ) -> El {
        let theme = cx.theme();
        let diameter = self.width;
        let frac = (self.percentage / 100.0).clamp(0.0, 1.0);
        let track_color = theme.fill_color_light;
        let show_overlay = self.show_text || content.is_some();

        let mut arc = CircularArc::new(diameter, frac)
            .stroke_width(self.stroke_width)
            .cap(self.stroke_linecap)
            .trail_color(track_color)
            .active_color(active_color);

        if self.progress_type == ProgressType::Dashboard {
            arc = arc.dashboard_gap_deg(DASHBOARD_GAP_DEG);
        }
        if let Some(k) = key {
            arc = arc.key(format!("{k}/arc"));
        }

        let mut circle_box = el()
            .size(diameter, diameter)
            .shrink_by(0.0)
            .child(arc.build_ctx(cx));
        if let Some(k) = key {
            circle_box = circle_box.key(format!("{k}/circle"));
        }

        if show_overlay {
            let font_size = diameter * 0.111_111 + 2.0;
            let overlay_content =
                self.build_text_or_icon(cx, font_size, value_text, false, content);
            let mut overlay = el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .child(overlay_content);
            if let Some(k) = key {
                overlay = overlay.key(format!("{k}/text"));
            }
            circle_box = circle_box.child(self.parts.apply_part(ProgressPart::Text, overlay, theme));
        }

        self.parts.apply_part(ProgressPart::Circle, circle_box, theme)
    }

    fn build_text_or_icon(
        &self,
        cx: &UiCtx,
        font_size: f32,
        value_text: &str,
        is_line: bool,
        content: Option<El>,
    ) -> El {
        if let Some(slot) = content {
            return slot;
        }
        let theme = cx.theme();
        match self.status {
            ProgressStatus::None => text(value_text.to_owned())
                .font(theme.font_tabular(font_size).lh(font_size))
                .color(theme.text_color_regular),
            status => {
                let icon = match (status, is_line) {
                    (ProgressStatus::Warning, _) => &WARNING_FILLED,
                    (ProgressStatus::Success, true) => &CIRCLE_CHECK,
                    (ProgressStatus::Success, false) => &CHECK,
                    (ProgressStatus::Exception, true) => &CIRCLE_CLOSE,
                    (ProgressStatus::Exception, false) => &CLOSE,
                    (ProgressStatus::None, _) => unreachable!(),
                };
                ElIcon::new(icon)
                    .size(font_size)
                    .color(status_semantic_color(status, theme))
                    .build(cx)
            }
        }
    }
}

fn sanitize_percentage(raw: f32) -> f32 {
    if raw.is_finite() {
        raw.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn default_format_percentage(pct: f32) -> String {
    if (pct.fract()).abs() < 1e-3 {
        format!("{}%", pct.round() as i32)
    } else {
        let s = format!("{pct:.1}");
        format!("{}%", s.trim_end_matches('0').trim_end_matches('.'))
    }
}

fn resolve_color_stop(stops: &[ProgressColorStop], percentage: f32) -> Option<Color> {
    if stops.is_empty() {
        return None;
    }
    for stop in stops {
        if stop.percentage > percentage {
            return Some(stop.color);
        }
    }
    stops.last().map(|s| s.color)
}

fn status_semantic_color(status: ProgressStatus, theme: &ElTheme) -> Color {
    match status {
        ProgressStatus::None => theme.primary.base,
        ProgressStatus::Success => theme.success.base,
        ProgressStatus::Warning => theme.warning.base,
        ProgressStatus::Exception => theme.danger.base,
    }
}

/// Official Element Plus `progress.vue` `STATUS_COLOR_MAP` used by `circle` and `dashboard` arcs.
fn circular_status_color(status: ProgressStatus) -> Color {
    match status {
        ProgressStatus::None => hex(0x20A0FF),
        ProgressStatus::Success => hex(0x13CE66),
        ProgressStatus::Warning => hex(0xE6A23C),
        ProgressStatus::Exception => hex(0xFF4949),
    }
}

#[cfg(test)]
mod tests {
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_tokens::theme::ConfigProvider;
    use ep_tokens::types::hex;
    use rune::{Cx, Env, Runtime, col};

    use super::*;

    #[test]
    fn defaults_clamping_and_formatting_match_element_plus() {
        assert_eq!(Progress::new(50.0).formatted_text(), "50%");
        assert_eq!(Progress::new(33.5).formatted_text(), "33.5%");
        assert_eq!(Progress::new(-12.0).percentage, 0.0);
        assert_eq!(Progress::new(140.0).percentage, 100.0);
        assert_eq!(Progress::new(f32::NAN).percentage, 0.0);
        assert_eq!(Progress::new(f32::INFINITY).percentage, 0.0);

        let full = Progress::new(100.0).format(|p| {
            if (p - 100.0).abs() < f32::EPSILON {
                "Full".into()
            } else {
                format!("{p}%")
            }
        });
        assert_eq!(full.formatted_text(), "Full");
    }

    #[test]
    fn color_resolution_matches_element_plus_precedence() {
        let theme = ElTheme::light();
        assert_eq!(Progress::new(50.0).resolve_color(&theme), theme.primary.base);
        assert_eq!(
            Progress::new(100.0)
                .status(ProgressStatus::Success)
                .resolve_color(&theme),
            theme.success.base
        );
        assert_eq!(
            Progress::new(70.0)
                .status(ProgressStatus::Warning)
                .resolve_color(&theme),
            theme.warning.base
        );
        assert_eq!(
            Progress::new(50.0)
                .status(ProgressStatus::Exception)
                .resolve_color(&theme),
            theme.danger.base
        );

        // Circle / Dashboard use Element Plus `progress.vue` STATUS_COLOR_MAP.
        assert_eq!(
            Progress::new(25.0)
                .progress_type(ProgressType::Circle)
                .resolve_color(&theme),
            hex(0x20A0FF)
        );
        assert_eq!(
            Progress::new(100.0)
                .progress_type(ProgressType::Circle)
                .status(ProgressStatus::Success)
                .resolve_color(&theme),
            hex(0x13CE66)
        );
        assert_eq!(
            Progress::new(70.0)
                .progress_type(ProgressType::Dashboard)
                .status(ProgressStatus::Warning)
                .resolve_color(&theme),
            hex(0xE6A23C)
        );
        assert_eq!(
            Progress::new(50.0)
                .progress_type(ProgressType::Circle)
                .status(ProgressStatus::Exception)
                .resolve_color(&theme),
            hex(0xFF4949)
        );

        let override_c = hex(0x626AEF);
        assert_eq!(
            Progress::new(100.0)
                .status(ProgressStatus::Success)
                .color(override_c)
                .resolve_color(&theme),
            override_c
        );

        let stops = vec![
            ProgressColorStop::new(hex(0x6F7AD3), 100.0),
            ProgressColorStop::new(hex(0xF56C6C), 20.0),
            ProgressColorStop::new(hex(0xE6A23C), 40.0),
        ];
        // Unsorted input is sorted ascending; first stop strictly greater than `percentage` wins.
        assert_eq!(
            Progress::new(10.0)
                .color_stops(stops.clone())
                .resolve_color(&theme),
            hex(0xF56C6C)
        );
        assert_eq!(
            Progress::new(20.0)
                .color_stops(stops.clone())
                .resolve_color(&theme),
            hex(0xE6A23C)
        );
        assert_eq!(
            Progress::new(100.0)
                .color_stops(stops)
                .resolve_color(&theme),
            hex(0x6F7AD3)
        );

        assert_eq!(
            Progress::new(25.0)
                .color_fn(|p| if p < 30.0 { hex(0x909399) } else { hex(0x67C23A) })
                .resolve_color(&theme),
            hex(0x909399)
        );
    }

    #[test]
    fn line_static_and_striped_remain_zero_fps_idle() {
        fn view(_: &(), cx: &mut Cx<()>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::standalone(&theme);
            let body = col()
                .w_full()
                .padding(16.0)
                .gap(12.0)
                .child(Progress::new(50.0).key("p-line").build(&ui_cx))
                .child(
                    Progress::new(70.0)
                        .key("p-inside")
                        .text_inside(true)
                        .stroke_width(24.0)
                        .status(ProgressStatus::Success)
                        .build(&ui_cx),
                )
                .child(
                    Progress::new(40.0)
                        .key("p-striped-static")
                        .stroke_width(15.0)
                        .striped(true)
                        .build(&ui_cx),
                )
                .child(
                    Progress::new(30.0)
                        .key("p-no-text")
                        .show_text(false)
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new((), view, (420.0, 260.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let animating = rt.frame(0.016);
        assert!(
            !animating,
            "Static line, text_inside, and non-flowing striped progress bars must stay 0 FPS idle"
        );

        let els = rt.elements();
        let line = els
            .iter()
            .find(|e| e.key.as_deref() == Some("p-line"))
            .expect("p-line mounted");
        assert_eq!(line.role, "progressbar");
        assert!(els.iter().any(|e| e.key.as_deref() == Some("p-inside/text")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("p-striped-static/stripes")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("p-no-text/text")));
    }

    #[test]
    fn circle_and_dashboard_reuse_circular_arc_with_zero_fps_idle() {
        fn view(_: &(), cx: &mut Cx<()>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::standalone(&theme);
            let body = row()
                .padding(16.0)
                .gap(16.0)
                .child(
                    Progress::new(25.0)
                        .key("p-circle")
                        .progress_type(ProgressType::Circle)
                        .build(&ui_cx),
                )
                .child(
                    Progress::new(80.0)
                        .key("p-dash")
                        .progress_type(ProgressType::Dashboard)
                        .width(140.0)
                        .stroke_width(10.0)
                        .stroke_linecap(CircularArcCap::Butt)
                        .content(text("Custom").font(theme.font_tabular(14.0)))
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new((), view, (420.0, 220.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let animating = rt.frame(0.016);
        assert!(
            !animating,
            "Circle and Dashboard Progress reusing CircularArc must stay 0 FPS idle"
        );

        let els = rt.elements();
        let circle = els
            .iter()
            .find(|e| e.key.as_deref() == Some("p-circle/arc"))
            .expect("circle arc mounted");
        let dash = els
            .iter()
            .find(|e| e.key.as_deref() == Some("p-dash/arc"))
            .expect("dashboard arc mounted");
        assert_eq!((circle.rect[2], circle.rect[3]), (126.0, 126.0));
        assert_eq!((dash.rect[2], dash.rect[3]), (140.0, 140.0));
    }

    #[test]
    fn indeterminate_and_striped_flow_respect_motion_flag() {
        fn build_case(motion: bool, indeterminate: bool, striped_flow: bool) -> bool {
            let mut rt = Runtime::new(
                (motion, indeterminate, striped_flow),
                |&(m, ind, sf), cx: &mut Cx<(bool, bool, bool)>| {
                    let theme = ConfigProvider::new().motion(m).resolve();
                    configure_cx(cx, &theme);
                    let ui_cx = UiCtx::standalone(&theme);
                    let bar = Progress::new(50.0)
                        .key("p-anim")
                        .indeterminate(ind)
                        .striped(sf)
                        .striped_flow(sf)
                        .duration(2.0)
                        .build(&ui_cx);
                    ElApp::new(col().w_full().padding(16.0).child(bar)).build(&ui_cx)
                },
                (320.0, 80.0),
                Env::new(true, 1.0),
            );
            rt.frame(0.0);
            rt.frame(0.016)
        }

        // Reduced / disabled theme motion must always settle at 0 FPS idle.
        assert!(!build_case(false, true, false));
        assert!(!build_case(false, false, true));

        // Indeterminate motion animates when `theme.motion == true`.
        assert!(build_case(true, true, false));
    }
}
