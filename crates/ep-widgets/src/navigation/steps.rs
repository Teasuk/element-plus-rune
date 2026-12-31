//! Element Plus `2.14.10` `Steps` and `Step` navigation components (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/steps/src/{steps.ts,steps.vue,item.ts,item.vue}`
//! and `.ref/element-plus/packages/theme-chalk/src/{steps.scss,step.scss}`.
//!
//! Circular step badges are rendered via [`ConcentricRing`] (even-parity borderless disks matching
//! the enclosing surface token) rather than circular `.border(...)`, avoiding thin-ring aliasing.

use rune::{Align, Color, El, LineCap, Shape, StrokeStyle, TextStyle, col, el, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons;
use ep_primitives::primitives::{ConcentricRing, IconSource, Slot};
use ep_tokens::theme::ElTheme;

/// Diameter of standard (non-simple) circular step badges (`step.scss`: `24px`).
const BADGE_SIZE: f32 = 24.0;
/// Ring stroke width of standard text/status circular step badges (`step.scss`: `2px`).
const BADGE_RING_WIDTH: f32 = 2.0;
/// Width of horizontal custom-icon badge slot (`step.scss`: `40px`).
const HORIZONTAL_ICON_WIDTH: f32 = 40.0;
/// Custom icon glyph size inside a standard step badge (`step.scss`: `25px`).
const STANDARD_ICON_SIZE: f32 = 25.0;
/// Built-in `Check` / `Close` status glyph size inside a `24px` concentric ring.
const STATUS_ICON_SIZE: f32 = 13.0;
/// Step number font size inside a `24px` concentric ring (`step.scss`: `14px`).
const BADGE_NUMBER_FONT_SIZE: f32 = 14.0;
/// Connector line stroke thickness (`step.scss`: `2px`).
const LINE_THICKNESS: f32 = 2.0;
/// Minimum vertical connector line length when container height is auto-sized.
const VERTICAL_LINE_MIN_HEIGHT: f32 = 16.0;
/// Minimum height of non-last vertical steps when height is auto-sized.
const VERTICAL_STEP_MIN_HEIGHT: f32 = 56.0;
/// Right padding after vertical badge (`step.scss`: `padding-left: 10px` on `__main`).
const VERTICAL_MAIN_PL: f32 = 10.0;
/// Bottom spacing between non-last vertical steps (`step.scss`: `padding-bottom: 8px`).
const VERTICAL_STEP_PB: f32 = 8.0;
/// Title line-height for horizontal steps (`step.scss`: `38px`).
const HORIZONTAL_TITLE_LH: f32 = 38.0;
/// Title line-height for vertical steps (`step.scss`: `24px`).
const VERTICAL_TITLE_LH: f32 = 24.0;
/// Description font size (`step.scss`: `12px`).
const DESCRIPTION_FONT_SIZE: f32 = 12.0;
/// Description top margin (`step.scss`: `margin-top: -5px`).
const DESCRIPTION_MT: f32 = -5.0;
/// Description line-height (`step.scss`: `20px`).
const DESCRIPTION_LH: f32 = 20.0;
/// Simple mode icon slot size (`step.scss`: `16px`).
const SIMPLE_ICON_SIZE: f32 = 16.0;
/// Simple mode custom icon glyph size (`step.scss`: `18px`).
const SIMPLE_CUSTOM_ICON_SIZE: f32 = 18.0;
/// Simple mode built-in status glyph size inside the `16px` ring (`12px * scale(0.8) = 9.6px`).
const SIMPLE_STATUS_ICON_SIZE: f32 = 10.0;
/// Simple mode gap between icon and title (`step.scss`: `padding-right: 10px`).
const SIMPLE_ICON_GAP: f32 = 10.0;
/// Simple mode vertical padding (`steps.scss`: `padding: 13px 8%`).
const SIMPLE_PADDING_Y: f32 = 13.0;
/// Simple mode horizontal padding fraction (`steps.scss`: `padding: 13px 8%`).
const SIMPLE_PADDING_X_FRAC: f32 = 0.08;
/// Simple mode title line-height (`step.scss`: `20px`).
const SIMPLE_TITLE_LH: f32 = 20.0;

/// Display orientation of [`Steps`], matching Element Plus `StepsProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepsDirection {
    /// Steps flow left to right (default).
    #[default]
    Horizontal,
    /// Steps flow top to bottom.
    Vertical,
}

/// Visual status of an individual [`Step`], matching Element Plus `StepsStatus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepStatus {
    /// Upcoming step not yet reached (`text_color_placeholder`).
    #[default]
    Wait,
    /// Currently active step (`text_color_primary`, bold title).
    Process,
    /// Completed step (`primary.base`).
    Finish,
    /// Error step (`danger.base`, `Close` icon when no custom icon is set).
    Error,
    /// Success step (`success.base`, `Check` icon when no custom icon is set).
    Success,
}

impl StepStatus {
    /// Returns the Element Plus `step.scss` semantic color token for this status.
    pub fn color(self, theme: &ElTheme) -> Color {
        match self {
            Self::Wait => theme.text_color_placeholder,
            Self::Process => theme.text_color_primary,
            Self::Finish => theme.primary.base,
            Self::Error => theme.danger.base,
            Self::Success => theme.success.base,
        }
    }

    /// Returns the CSS/ARIA status name (`"wait"`, `"process"`, `"finish"`, `"error"`, `"success"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Wait => "wait",
            Self::Process => "process",
            Self::Finish => "finish",
            Self::Error => "error",
            Self::Success => "success",
        }
    }
}

/// Step spacing specification matching Element Plus `StepsProps['space']`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum StepSpace {
    /// Responsive distribution across available space (default).
    #[default]
    Auto,
    /// Fixed spacing per step in logical pixels (`:space="200"`).
    Px(f32),
    /// Percentage spacing per step (`:space="'50%'"`, clamped to `0.0..=100.0`).
    Percent(f32),
}

/// Element Plus `Step` item descriptor (`<el-step>`).
#[derive(Clone, Debug)]
pub struct Step {
    key: Option<String>,
    title: Slot,
    description: Option<Slot>,
    icon: Option<IconSource>,
    status: Option<StepStatus>,
}

impl Step {
    /// Creates a new [`Step`] with the given `title`.
    pub fn new(title: impl Into<Slot>) -> Self {
        Self {
            key: None,
            title: title.into(),
            description: None,
            icon: None,
            status: None,
        }
    }

    /// Sets an explicit stable key for this step element.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Replaces the step title slot.
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = title.into();
        self
    }

    /// Sets the optional secondary description slot (hidden in `simple` mode).
    pub fn description(mut self, description: impl Into<Slot>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets a custom icon rendered instead of the step numeral / status glyph.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Explicitly overrides this step's status instead of deriving it from `Steps::active`.
    pub fn status(mut self, status: StepStatus) -> Self {
        self.status = Some(status);
        self
    }

    fn has_description(&self) -> bool {
        self.description
            .as_ref()
            .is_some_and(|slot| slot.as_text().is_none_or(|t| !t.is_empty()))
    }
}

/// Element Plus `Steps` navigation guide bar builder (`<el-steps>`).
#[derive(Clone, Debug)]
pub struct Steps {
    key: Option<String>,
    space: StepSpace,
    active: usize,
    direction: StepsDirection,
    align_center: bool,
    simple: bool,
    finish_status: StepStatus,
    process_status: StepStatus,
    surface: Option<Color>,
    items: Vec<Step>,
}

impl Default for Steps {
    fn default() -> Self {
        Self::new()
    }
}

impl Steps {
    /// Creates a new default horizontal [`Steps`] with `active = 0`,
    /// `finish_status = Finish`, and `process_status = Process`.
    pub fn new() -> Self {
        Self {
            key: None,
            space: StepSpace::Auto,
            active: 0,
            direction: StepsDirection::Horizontal,
            align_center: false,
            simple: false,
            finish_status: StepStatus::Finish,
            process_status: StepStatus::Process,
            surface: None,
            items: Vec::new(),
        }
    }

    /// Sets the stable element key on the root steps container (sub-keys derive from this prefix).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets fixed pixel spacing per step (ignored in `simple` mode).
    ///
    /// Non-finite or non-positive values fall back to [`StepSpace::Auto`].
    pub fn space(mut self, px: f32) -> Self {
        self.space = if px.is_finite() && px > 0.0 {
            StepSpace::Px(px)
        } else {
            StepSpace::Auto
        };
        self
    }

    /// Sets percentage spacing per step in `0.0..=100.0` (ignored in `simple` mode).
    ///
    /// Non-finite or non-positive values fall back to [`StepSpace::Auto`].
    pub fn space_pct(mut self, pct: f32) -> Self {
        self.space = if pct.is_finite() && pct > 0.0 {
            StepSpace::Percent(pct.min(100.0))
        } else {
            StepSpace::Auto
        };
        self
    }

    /// Sets the [`StepSpace`] specification directly.
    pub fn space_mode(mut self, space: StepSpace) -> Self {
        self.space = match space {
            StepSpace::Auto => StepSpace::Auto,
            StepSpace::Px(px) if px.is_finite() && px > 0.0 => StepSpace::Px(px),
            StepSpace::Percent(pct) if pct.is_finite() && pct > 0.0 => {
                StepSpace::Percent(pct.min(100.0))
            }
            _ => StepSpace::Auto,
        };
        self
    }

    /// Sets the zero-based currently active step index (default `0`).
    ///
    /// Passing `active >= steps.len()` marks every step with `finish_status`.
    pub fn active(mut self, active: usize) -> Self {
        self.active = active;
        self
    }

    /// Sets layout direction (`Horizontal` default or `Vertical`; ignored when `simple` is `true`).
    pub fn direction(mut self, direction: StepsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Centers step badges, titles, and descriptions in horizontal non-simple mode.
    pub fn align_center(mut self, align_center: bool) -> Self {
        self.align_center = align_center;
        self
    }

    /// Enables Element Plus `simple` theme (compact bar with chevron separators, no descriptions).
    pub fn simple(mut self, simple: bool) -> Self {
        self.simple = simple;
        self
    }

    /// Sets the status assigned to completed steps (`index < active`; default `Finish`).
    pub fn finish_status(mut self, status: StepStatus) -> Self {
        self.finish_status = status;
        self
    }

    /// Sets the status assigned to the active step (`index == active`; default `Process`).
    pub fn process_status(mut self, status: StepStatus) -> Self {
        self.process_status = status;
        self
    }

    /// Overrides the enclosing surface color used for [`ConcentricRing`] inner disks and custom
    /// icon backdrops (defaults to `cx.theme().bg_color`).
    ///
    /// Set this to match the exact enclosing container fill when placing `Steps` over a tinted
    /// card or `bg_color_overlay` surface.
    pub fn surface(mut self, surface: Color) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Appends a single [`Step`] to the steps bar.
    pub fn step(mut self, step: Step) -> Self {
        self.items.push(step);
        self
    }

    /// Appends multiple [`Step`] items to the steps bar.
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Self {
        self.items.extend(steps);
        self
    }

    /// Builds the `Steps` element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let surface = self.surface.unwrap_or(theme.bg_color);
        let root_key = self.key.as_deref();
        let is_simple = self.simple;
        let is_vertical = !is_simple && self.direction == StepsDirection::Vertical;
        let is_center = !is_simple && !is_vertical && self.align_center;
        let effective_space = if is_simple {
            StepSpace::Auto
        } else {
            self.space
        };

        let count = self.items.len();
        let (internal_statuses, effective_statuses, line_filled) = resolve_statuses(
            &self.items,
            self.active,
            self.finish_status,
            self.process_status,
        );
        let _ = internal_statuses;

        if is_simple {
            let mut root = row()
                .w_full()
                .min_w(0.0)
                .center_y()
                .py(SIMPLE_PADDING_Y)
                .radius(theme.border_radius_base)
                .fill(theme.fill_color_light)
                .role("list");
            if let Some(k) = root_key {
                root = root.key(k.to_owned());
            }

            if count == 0 {
                return root;
            }

            root = root.child(el().w_frac(SIMPLE_PADDING_X_FRAC).shrink_by(0.0));
            for (idx, item) in self.items.into_iter().enumerate() {
                let is_last = idx + 1 == count;
                let status = effective_statuses[idx];
                let step_key = resolve_step_key(item.key.as_deref(), root_key, idx);
                let step_el = build_simple_step(item, idx, status, step_key.as_deref(), cx);
                root = root.child(step_el);
                if !is_last {
                    let arrow_key = step_key.as_deref().map(|k| format!("{k}/arrow"));
                    root = root.child(build_simple_arrow(theme.text_color_placeholder, arrow_key));
                }
            }
            root = root.child(el().w_frac(SIMPLE_PADDING_X_FRAC).shrink_by(0.0));
            return root;
        }

        if is_vertical {
            let mut root = col().w_full().h_full().min_w(0.0).role("list");
            if let Some(k) = root_key {
                root = root.key(k.to_owned());
            }
            for (idx, item) in self.items.into_iter().enumerate() {
                let is_last = idx + 1 == count;
                let status = effective_statuses[idx];
                let filled = line_filled[idx];
                let step_key = resolve_step_key(item.key.as_deref(), root_key, idx);
                let step_el = build_vertical_step(
                    item,
                    idx,
                    status,
                    filled,
                    is_last,
                    effective_space,
                    surface,
                    step_key,
                    cx,
                );
                root = root.child(step_el);
            }
            return root;
        }

        let mut root = row().w_full().min_w(0.0).role("list");
        if let Some(k) = root_key {
            root = root.key(k.to_owned());
        }
        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == count;
            let status = effective_statuses[idx];
            let prev_status = (idx > 0).then(|| effective_statuses[idx - 1]);
            let prev_filled = idx > 0 && line_filled[idx - 1];
            let filled = line_filled[idx];
            let step_key = resolve_step_key(item.key.as_deref(), root_key, idx);
            let step_el = build_horizontal_step(
                item,
                idx,
                count,
                status,
                prev_status,
                prev_filled,
                filled,
                is_last,
                is_center,
                effective_space,
                surface,
                step_key,
                cx,
            );
            root = root.child(step_el);
        }
        root
    }
}

/// Resolves `(internal_statuses, effective_statuses, line_filled)` matching `item.vue` exactly:
///
/// - `internal[i] = finish_status` if `active > i`
/// - `internal[i] = process_status` if `active == i && (i == 0 || internal[i - 1] != Error)`
/// - `internal[i] = Wait` otherwise
/// - `effective[i] = item.status.unwrap_or(internal[i])`
/// - `line_filled[i] = i + 1 < n && internal[i + 1] != Wait && internal[i + 1] != process_status`
fn resolve_statuses(
    items: &[Step],
    active: usize,
    finish_status: StepStatus,
    process_status: StepStatus,
) -> (Vec<StepStatus>, Vec<StepStatus>, Vec<bool>) {
    let n = items.len();
    let mut internal = Vec::with_capacity(n);
    let mut effective = Vec::with_capacity(n);

    for (i, item) in items.iter().enumerate() {
        let prev_is_error = i > 0 && internal[i - 1] == StepStatus::Error;
        let auto_status = if active > i {
            finish_status
        } else if active == i && !prev_is_error {
            process_status
        } else {
            StepStatus::Wait
        };
        internal.push(auto_status);
        effective.push(item.status.unwrap_or(auto_status));
    }

    let mut line_filled = Vec::with_capacity(n);
    for i in 0..n {
        let filled = if i + 1 < n {
            let next_internal = internal[i + 1];
            next_internal != StepStatus::Wait && next_internal != process_status
        } else {
            false
        };
        line_filled.push(filled);
    }

    (internal, effective, line_filled)
}

fn resolve_step_key(item_key: Option<&str>, root_key: Option<&str>, idx: usize) -> Option<String> {
    if let Some(k) = item_key {
        Some(k.to_owned())
    } else {
        root_key.map(|rk| format!("{rk}/step-{idx}"))
    }
}

fn step_accessible_label(idx: usize, title: &Slot) -> String {
    match title.search_text().filter(|s| !s.is_empty()) {
        Some(t) => format!("Step {}: {t}", idx + 1),
        None => format!("Step {}", idx + 1),
    }
}

fn build_standard_badge(
    idx: usize,
    status: StepStatus,
    icon: Option<&IconSource>,
    is_vertical: bool,
    surface: Color,
    badge_key: Option<String>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let status_color = status.color(theme);

    if let Some(ic) = icon {
        let width = if is_vertical {
            BADGE_SIZE
        } else {
            HORIZONTAL_ICON_WIDTH
        };
        let mut wrap = row()
            .w(width)
            .h(BADGE_SIZE)
            .shrink_by(0.0)
            .center()
            .fill(surface)
            .child(ic.render(cx, STANDARD_ICON_SIZE, status_color));
        if let Some(k) = badge_key {
            wrap = wrap.key(k);
        }
        return wrap;
    }

    let inner_content = match status {
        StepStatus::Success => rune::icon(&core_icons::CHECK, STATUS_ICON_SIZE)
            .color(status_color)
            .mt(1.0),
        StepStatus::Error => rune::icon(&core_icons::CLOSE, STATUS_ICON_SIZE)
            .color(status_color)
            .mt(1.0),
        StepStatus::Wait | StepStatus::Process | StepStatus::Finish => {
            text(format!("{}", idx + 1))
                .font(TextStyle::new(BADGE_NUMBER_FONT_SIZE, theme.font_weight_bold).lh(BADGE_NUMBER_FONT_SIZE))
                .color(status_color)
        }
    };

    let mut ring = ConcentricRing::new(BADGE_SIZE, BADGE_RING_WIDTH, status_color, surface)
        .child(inner_content);
    if let Some(k) = badge_key {
        ring = ring.key(k);
    }
    ring.build().shrink_by(0.0)
}

fn build_title_style(status: StepStatus, line_height: f32, theme: &ElTheme) -> TextStyle {
    let weight = if status == StepStatus::Process {
        theme.font_weight_bold
    } else {
        400.0
    };
    TextStyle::new(theme.font_size_medium, weight).lh(line_height)
}

fn build_description_style(theme: &ElTheme) -> TextStyle {
    TextStyle::new(DESCRIPTION_FONT_SIZE.min(theme.font_size_extra_small), 400.0).lh(DESCRIPTION_LH)
}

fn build_horizontal_line_segment(
    track_color: Color,
    fill_color: Color,
    filled: bool,
    seg_key: Option<String>,
) -> El {
    let mut inner = el().h_full().fill(fill_color);
    inner = if filled {
        inner.w_full()
    } else {
        inner.w(0.0)
    };
    if let Some(ref k) = seg_key {
        inner = inner.key(format!("{k}-inner"));
    }

    let mut track = row()
        .grow(1.0)
        .min_w(0.0)
        .h(LINE_THICKNESS)
        .fill(track_color)
        .child(inner);
    if let Some(k) = seg_key {
        track = track.key(k);
    }
    track
}

#[allow(clippy::too_many_arguments)]
fn build_horizontal_step(
    item: Step,
    idx: usize,
    count: usize,
    status: StepStatus,
    prev_status: Option<StepStatus>,
    prev_filled: bool,
    filled: bool,
    is_last: bool,
    is_center: bool,
    space: StepSpace,
    surface: Color,
    step_key: Option<String>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let status_color = status.color(theme);
    let track_color = theme.text_color_placeholder;
    let count_f = count.max(1) as f32;
    let accessible_label = step_accessible_label(idx, &item.title);
    let has_desc = item.has_description();

    let badge_key = step_key.as_deref().map(|k| format!("{k}/badge"));
    let badge = build_standard_badge(
        idx,
        status,
        item.icon.as_ref(),
        false,
        surface,
        badge_key,
        cx,
    );

    let head = if is_center {
        let left_seg = if let Some(ps) = prev_status {
            build_horizontal_line_segment(
                track_color,
                ps.color(theme),
                prev_filled,
                step_key.as_deref().map(|k| format!("{k}/line-left")),
            )
        } else {
            el().grow(1.0).min_w(0.0).h(LINE_THICKNESS)
        };
        let right_seg = if !is_last {
            build_horizontal_line_segment(
                track_color,
                status_color,
                filled,
                step_key.as_deref().map(|k| format!("{k}/line-right")),
            )
        } else {
            el().grow(1.0).min_w(0.0).h(LINE_THICKNESS)
        };
        row()
            .w_full()
            .h(BADGE_SIZE)
            .center_y()
            .child(left_seg)
            .child(badge)
            .child(right_seg)
    } else {
        let mut h_row = row().h(BADGE_SIZE).center_y().child(badge);
        h_row = if is_last {
            h_row.w_fit()
        } else {
            h_row.w_full().child(build_horizontal_line_segment(
                track_color,
                status_color,
                filled,
                step_key.as_deref().map(|k| format!("{k}/line")),
            ))
        };
        h_row
    };

    let title_style = build_title_style(status, HORIZONTAL_TITLE_LH, theme);
    let mut title_el = item.title.render_styled(cx, title_style, status_color);
    if is_center {
        title_el = title_el.align(Align::Center);
    }

    let mut main = col().w_full().min_w(0.0);
    if is_center {
        main = main.items_center().px(4.0);
    } else if !is_last {
        main = main.pr(12.0);
    }
    main = main.child(if is_center {
        row().w_full().justify_center().child(title_el)
    } else {
        title_el
    });

    if has_desc && let Some(desc_slot) = item.description {
        let desc_style = build_description_style(theme);
        let mut desc_el = desc_slot
            .render_styled(cx, desc_style, status_color)
            .w_full()
            .min_w(0.0)
            .wrap();
        if is_center {
            desc_el = desc_el.align(Align::Center);
            main = main.child(
                row()
                    .w_full()
                    .min_w(0.0)
                    .mt(DESCRIPTION_MT)
                    .child(el().w_frac(0.20).shrink_by(0.0))
                    .child(col().grow(1.0).min_w(0.0).items_center().child(desc_el))
                    .child(el().w_frac(0.20).shrink_by(0.0)),
            );
        } else {
            main = main.child(desc_el.mt(DESCRIPTION_MT));
        }
    }

    let mut node = col()
        .role("listitem")
        .label(accessible_label)
        .min_w(0.0)
        .child(head)
        .child(main);

    if is_center {
        node = match space {
            StepSpace::Auto => {
                let frac = 1.0 / count_f;
                node.w_frac(frac)
                    .flex_basis_frac(frac)
                    .max_w_frac(frac)
                    .shrink_by(0.0)
            }
            StepSpace::Px(px) => node.w(px).shrink_by(1.0),
            StepSpace::Percent(pct) => {
                let frac = (pct / 100.0).clamp(0.0, 1.0);
                node.w_frac(frac).flex_basis_frac(frac).shrink_by(1.0)
            }
        };
    } else if is_last {
        node = match space {
            StepSpace::Auto | StepSpace::Px(_) | StepSpace::Percent(_) => {
                node.w_fit().max_w_frac(1.0 / count_f).shrink_by(0.0)
            }
        };
    } else {
        node = match space {
            StepSpace::Auto => node.grow(1.0),
            StepSpace::Px(px) => node.w(px).shrink_by(1.0),
            StepSpace::Percent(pct) => {
                let frac = (pct / 100.0).clamp(0.0, 1.0);
                node.w_frac(frac).flex_basis_frac(frac).shrink_by(1.0)
            }
        };
    }

    if let Some(k) = step_key {
        node = node.key(k);
    }
    node
}

#[allow(clippy::too_many_arguments)]
fn build_vertical_step(
    item: Step,
    idx: usize,
    status: StepStatus,
    filled: bool,
    is_last: bool,
    space: StepSpace,
    surface: Color,
    step_key: Option<String>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let status_color = status.color(theme);
    let track_color = theme.text_color_placeholder;
    let accessible_label = step_accessible_label(idx, &item.title);
    let has_desc = item.has_description();

    let badge_key = step_key.as_deref().map(|k| format!("{k}/badge"));
    let badge = build_standard_badge(
        idx,
        status,
        item.icon.as_ref(),
        true,
        surface,
        badge_key,
        cx,
    );

    let mut head = col()
        .w(BADGE_SIZE)
        .h_full()
        .shrink_by(0.0)
        .items_center()
        .child(badge);

    if !is_last {
        let mut inner = el().w_full().fill(status_color);
        inner = if filled {
            inner.h_full()
        } else {
            inner.h(0.0)
        };
        if let Some(ref k) = step_key {
            inner = inner.key(format!("{k}/line-inner"));
        }
        let mut track = col()
            .w(LINE_THICKNESS)
            .grow(1.0)
            .min_h(VERTICAL_LINE_MIN_HEIGHT)
            .fill(track_color)
            .child(inner);
        if let Some(ref k) = step_key {
            track = track.key(format!("{k}/line"));
        }
        head = head.child(track);
    }

    let title_style = build_title_style(status, VERTICAL_TITLE_LH, theme);
    let title_el = item.title.render_styled(cx, title_style, status_color);

    let mut main = col()
        .grow(1.0)
        .min_w(0.0)
        .pl(VERTICAL_MAIN_PL)
        .pb(VERTICAL_STEP_PB)
        .child(title_el);

    if has_desc && let Some(desc_slot) = item.description {
        let desc_style = build_description_style(theme);
        main = main.child(
            desc_slot
                .render_styled(cx, desc_style, status_color)
                .w_full()
                .min_w(0.0)
                .mt(DESCRIPTION_MT)
                .wrap(),
        );
    }

    let mut node = row()
        .w_full()
        .min_w(0.0)
        .role("listitem")
        .label(accessible_label)
        .child(head)
        .child(main);

    if is_last {
        node = node.min_h(BADGE_SIZE).shrink_by(0.0);
    } else {
        node = match space {
            StepSpace::Px(px) => node.h(px).shrink_by(0.0),
            StepSpace::Auto | StepSpace::Percent(_) => {
                node.grow(1.0).min_h(VERTICAL_STEP_MIN_HEIGHT)
            }
        };
    }

    if let Some(k) = step_key {
        node = node.key(k);
    }
    node
}

fn build_simple_step(
    item: Step,
    idx: usize,
    status: StepStatus,
    step_key: Option<&str>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let status_color = status.color(theme);
    let accessible_label = step_accessible_label(idx, &item.title);

    // Always reserve the 16×16 icon box so transitioning to/from Check/Close never shifts titles.
    // Non-custom steps render a transparent 16×16 `ConcentricRing` (`2px` stroke in `currentColor`,
    // inner disk matching `theme.fill_color_light`), empty for Wait/Process/Finish (`item.vue:9-31`).
    let icon_slot = if let Some(ref ic) = item.icon {
        let mut slot = row()
            .w(SIMPLE_ICON_SIZE)
            .h(SIMPLE_ICON_SIZE)
            .shrink_by(0.0)
            .center()
            .child(ic.render(cx, SIMPLE_CUSTOM_ICON_SIZE, status_color));
        if let Some(k) = step_key {
            slot = slot.key(format!("{k}/badge"));
        }
        slot
    } else {
        let mut ring = ConcentricRing::new(
            SIMPLE_ICON_SIZE,
            BADGE_RING_WIDTH,
            status_color,
            theme.fill_color_light,
        );
        match status {
            StepStatus::Success => {
                ring = ring.child(
                    rune::icon(&core_icons::CHECK, SIMPLE_STATUS_ICON_SIZE)
                        .color(status_color)
                        .mt(1.0),
                );
            }
            StepStatus::Error => {
                ring = ring.child(
                    rune::icon(&core_icons::CLOSE, SIMPLE_STATUS_ICON_SIZE)
                        .color(status_color)
                        .mt(1.0),
                );
            }
            StepStatus::Wait | StepStatus::Process | StepStatus::Finish => {}
        }
        if let Some(k) = step_key {
            ring = ring.key(format!("{k}/badge"));
        }
        ring.build().shrink_by(0.0)
    };

    let title_style = build_title_style(status, SIMPLE_TITLE_LH, theme);
    let title_el = item.title.render_styled(cx, title_style, status_color);

    let mut node = row()
        .center_y()
        .gap(SIMPLE_ICON_GAP)
        .shrink_by(0.0)
        .role("listitem")
        .label(accessible_label)
        .child(icon_slot)
        .child(title_el);
    if let Some(k) = step_key {
        node = node.key(k.to_owned());
    }
    node
}

fn build_simple_arrow(color: Color, key: Option<String>) -> El {
    let chevron = el()
        .w(12.0)
        .h(20.0)
        .shrink_by(0.0)
        .shape_with(move |[w, h], _scale| {
            let cx = w * 0.5;
            let cy = h * 0.5;
            let half_w = 4.0;
            let half_h = 6.5;
            Shape::new()
                .stroke_styled(
                    [[cx - half_w, cy - half_h], [cx + half_w, cy]],
                    false,
                    1.2,
                    StrokeStyle::new().with_cap(LineCap::Round),
                    color,
                )
                .stroke_styled(
                    [[cx + half_w, cy], [cx - half_w, cy + half_h]],
                    false,
                    1.2,
                    StrokeStyle::new().with_cap(LineCap::Round),
                    color,
                )
        });

    let mut wrap = row()
        .grow(1.0)
        .min_w(20.0)
        .h(SIMPLE_TITLE_LH)
        .center()
        .child(chevron);
    if let Some(k) = key {
        wrap = wrap.key(k);
    }
    wrap
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use ep_tokens::theme::ElTheme;
    use ep_tokens::types::hex;

    #[test]
    fn builder_defaults_and_space_sanitization_match_element_plus() {
        let s = Steps::new();
        assert_eq!(s.active, 0);
        assert_eq!(s.direction, StepsDirection::Horizontal);
        assert_eq!(s.finish_status, StepStatus::Finish);
        assert_eq!(s.process_status, StepStatus::Process);
        assert_eq!(s.space, StepSpace::Auto);
        assert!(!s.align_center);
        assert!(!s.simple);

        assert_eq!(Steps::new().space(200.0).space, StepSpace::Px(200.0));
        assert_eq!(Steps::new().space(-10.0).space, StepSpace::Auto);
        assert_eq!(Steps::new().space(f32::NAN).space, StepSpace::Auto);
        assert_eq!(Steps::new().space_pct(50.0).space, StepSpace::Percent(50.0));
        assert_eq!(
            Steps::new().space_pct(150.0).space,
            StepSpace::Percent(100.0)
        );
        assert_eq!(Steps::new().space_pct(f32::INFINITY).space, StepSpace::Auto);
    }

    #[test]
    fn status_resolution_and_line_progress_match_item_vue() {
        let items = vec![
            Step::new("Step 1"),
            Step::new("Step 2"),
            Step::new("Step 3"),
        ];

        // active = 0
        let (_, eff, lines) =
            resolve_statuses(&items, 0, StepStatus::Success, StepStatus::Process);
        assert_eq!(
            eff,
            vec![StepStatus::Process, StepStatus::Wait, StepStatus::Wait]
        );
        assert_eq!(lines, vec![false, false, false]);

        // active = 1: step 0 is Success, step 1 is Process; line 0->1 waits until active >= 2
        let (_, eff, lines) =
            resolve_statuses(&items, 1, StepStatus::Success, StepStatus::Process);
        assert_eq!(
            eff,
            vec![StepStatus::Success, StepStatus::Process, StepStatus::Wait]
        );
        assert_eq!(lines, vec![false, false, false]);

        // active = 2: line 0->1 is filled, line 1->2 waits
        let (_, eff, lines) =
            resolve_statuses(&items, 2, StepStatus::Success, StepStatus::Process);
        assert_eq!(
            eff,
            vec![
                StepStatus::Success,
                StepStatus::Success,
                StepStatus::Process
            ]
        );
        assert_eq!(lines, vec![true, false, false]);

        // active = 3 (past last): all Success, both lines filled
        let (_, eff, lines) =
            resolve_statuses(&items, 3, StepStatus::Success, StepStatus::Process);
        assert_eq!(
            eff,
            vec![
                StepStatus::Success,
                StepStatus::Success,
                StepStatus::Success
            ]
        );
        assert_eq!(lines, vec![true, true, false]);

        // finish_status = Error blocks next step from becoming Process (matches item.vue)
        let (_, eff, _) = resolve_statuses(&items, 1, StepStatus::Error, StepStatus::Process);
        assert_eq!(
            eff,
            vec![StepStatus::Error, StepStatus::Wait, StepStatus::Wait]
        );

        // Per-step explicit status overrides visual status without breaking auto cascade
        let override_items = vec![
            Step::new("Done").status(StepStatus::Success),
            Step::new("Boom").status(StepStatus::Error),
            Step::new("Next"),
        ];
        let (internal, eff, _) =
            resolve_statuses(&override_items, 2, StepStatus::Finish, StepStatus::Process);
        assert_eq!(
            internal,
            vec![StepStatus::Finish, StepStatus::Finish, StepStatus::Process]
        );
        assert_eq!(
            eff,
            vec![StepStatus::Success, StepStatus::Error, StepStatus::Process]
        );
    }

    #[test]
    fn circular_badges_use_concentric_ring_without_border_and_no_dup_keys() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let theme = ElTheme::light();
            let cx = UiCtx::standalone(&theme);
            col()
                .w(600.0)
                .gap(20.0)
                .child(
                    Steps::new()
                        .key("steps-h")
                        .active(1)
                        .finish_status(StepStatus::Success)
                        .surface(theme.bg_color)
                        .step(Step::new("Step 1").description("First"))
                        .step(Step::new("Step 2").description("Second"))
                        .step(Step::new("Step 3").status(StepStatus::Error))
                        .build(&cx),
                )
                .child(
                    Steps::new()
                        .key("steps-c")
                        .active(2)
                        .align_center(true)
                        .step(Step::new("One").description("Desc"))
                        .step(Step::new("Two").description("Desc"))
                        .step(Step::new("Three").description("Desc"))
                        .build(&cx),
                )
                .child(
                    el().w(600.0).h(300.0).child(
                        Steps::new()
                            .key("steps-v")
                            .direction(StepsDirection::Vertical)
                            .active(1)
                            .step(Step::new("V1"))
                            .step(Step::new("V2"))
                            .step(Step::new("V3"))
                            .build(&cx),
                    ),
                )
                .child(
                    Steps::new()
                        .key("steps-s")
                        .active(1)
                        .finish_status(StepStatus::Success)
                        .simple(true)
                        .step(Step::new("S1"))
                        .step(Step::new("S2"))
                        .step(Step::new("S3"))
                        .build(&cx),
                )
                .child(
                    Steps::new()
                        .key("steps-icon")
                        .active(1)
                        .step(Step::new("Edit").icon(&core_icons::EDIT))
                        .step(Step::new("Upload").icon(&core_icons::UPLOAD))
                        .step(Step::new("Pic").icon(&core_icons::PICTURE))
                        .build(&cx),
                )
                .child(
                    Steps::new()
                        .key("steps-empty")
                        .active(0)
                        .build(&cx),
                )
                .child(
                    Steps::new()
                        .key("steps-single")
                        .active(0)
                        .surface(hex(0xF5F7FA))
                        .step(Step::new("Only"))
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (640.0, 720.0), Env::new(false, 1.0));
        rt.frame(0.0);
        assert!(
            rt.duplicate_keys().is_empty(),
            "duplicate keys: {:?}",
            rt.duplicate_keys()
        );

        let els = rt.elements();
        for badge_key in [
            "steps-h/step-0/badge",
            "steps-h/step-1/badge",
            "steps-h/step-2/badge",
            "steps-c/step-0/badge",
            "steps-v/step-0/badge",
            "steps-single/step-0/badge",
        ] {
            let outer = els
                .iter()
                .find(|e| e.key.as_deref() == Some(badge_key))
                .unwrap_or_else(|| panic!("missing badge {badge_key}"));
            let inner_key = format!("{badge_key}/inner");
            let inner = els
                .iter()
                .find(|e| e.key.as_deref() == Some(inner_key.as_str()))
                .unwrap_or_else(|| panic!("missing concentric inner disk {inner_key}"));
            assert!(
                outer.border_color.is_none(),
                "badge {badge_key} must use ConcentricRing, never .border()"
            );
            assert!(
                inner.border_color.is_none(),
                "badge inner disk {inner_key} must never use .border()"
            );
            assert_eq!(outer.rect[2], BADGE_SIZE);
            assert_eq!(outer.rect[3], BADGE_SIZE);
            assert_eq!(inner.rect[2], BADGE_SIZE - BADGE_RING_WIDTH * 2.0);
        }

        // Verify simple mode emits 16×16 borderless ConcentricRings matching fill_color_light.
        let light = ElTheme::light();
        for simple_badge_key in [
            "steps-s/step-0/badge",
            "steps-s/step-1/badge",
            "steps-s/step-2/badge",
        ] {
            let outer = els
                .iter()
                .find(|e| e.key.as_deref() == Some(simple_badge_key))
                .unwrap_or_else(|| panic!("missing simple badge {simple_badge_key}"));
            let inner_key = format!("{simple_badge_key}/inner");
            let inner = els
                .iter()
                .find(|e| e.key.as_deref() == Some(inner_key.as_str()))
                .unwrap_or_else(|| panic!("missing simple inner disk {inner_key}"));
            assert!(outer.border_color.is_none());
            assert!(inner.border_color.is_none());
            assert_eq!(outer.rect[2], SIMPLE_ICON_SIZE);
            assert_eq!(outer.rect[3], SIMPLE_ICON_SIZE);
            assert_eq!(inner.rect[2], SIMPLE_ICON_SIZE - BADGE_RING_WIDTH * 2.0);
            assert_eq!(inner.fill, light.fill_color_light);
        }

        // Verify simple mode emits arrows between steps (2 arrows for 3 steps).
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("steps-s/step-0/arrow"))
        );
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("steps-s/step-1/arrow"))
        );
        assert!(
            !els.iter()
                .any(|e| e.key.as_deref() == Some("steps-s/step-2/arrow"))
        );

        // Verify custom surface token flows onto the inner disk.
        let single_inner = els
            .iter()
            .find(|e| e.key.as_deref() == Some("steps-single/step-0/badge/inner"))
            .expect("single inner disk");
        assert_eq!(single_inner.fill, hex(0xF5F7FA));

        // Verify vertical step container keeps zero lines after last step.
        assert!(
            !els.iter()
                .any(|e| e.key.as_deref() == Some("steps-v/step-2/line"))
        );
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("steps-v/step-0/line"))
        );
    }

    #[test]
    fn dark_theme_and_status_colors_resolve_accurately() {
        let light = ElTheme::light();
        assert_eq!(StepStatus::Wait.color(&light), light.text_color_placeholder);
        assert_eq!(StepStatus::Process.color(&light), light.text_color_primary);
        assert_eq!(StepStatus::Finish.color(&light), light.primary.base);
        assert_eq!(StepStatus::Success.color(&light), light.success.base);
        assert_eq!(StepStatus::Error.color(&light), light.danger.base);

        let dark = ElTheme::dark();
        assert_eq!(StepStatus::Wait.color(&dark), dark.text_color_placeholder);
        assert_eq!(StepStatus::Process.color(&dark), dark.text_color_primary);
        assert_eq!(StepStatus::Finish.color(&dark), dark.primary.base);
        assert_eq!(StepStatus::Success.color(&dark), dark.success.base);
        assert_eq!(StepStatus::Error.color(&dark), dark.danger.base);
    }
}
