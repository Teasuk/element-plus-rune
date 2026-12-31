//! Element Plus `2.14.10` `Slider` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/slider/` and
//! `.ref/element-plus/packages/theme-chalk/src/slider.scss`:
//! - Runway `6px` thickness (`3px` radius), active bar `primary.base` (disabled
//!   `text_color_placeholder`), stop dots `6px` white circles (`show_stops`).
//! - Anti-aliased circular thumb built strictly from even-parity borderless [`ConcentricRing`]
//!   (`20px` outer, `2px` stroke, `16px` white inner disk, hover `group_scale(1.2)`) inside a
//!   `36px × 36px` hit wrapper — never circular `.border(...)`.
//! - 1:1 zero-drift drag math: captures exact pre-drag `(first, second)` snapshot on
//!   `Phase::Down` inside Rune's drag scratch (`d.set_data_rect`), computes targets from absolute
//!   runway coordinates or `start + delta / span`, and rolls back verbatim when `d.cancelled()`
//!   (`Key::Escape`).
//! - Keyboard navigation: `Left`/`Down` (`-step`), `Right`/`Up` (`+step`), `PageDown`/`PageUp`
//!   (`±4 * step`), `Home` (`min`), `End` (`max`), and mark-to-mark stepping when `step = "mark"`.
//! - Optional `range` dual-thumb selection, `vertical` mode with `height`, `marks` with optional
//!   custom colors & click-to-jump, `Tooltip` with `placement` / `show_tooltip` / `format_tooltip`,
//!   `show_input` numeric stepper box (when `!range && step != Mark`), `size`, and `disabled`
//!   inheriting [`UiCtx::field_size`] / [`UiCtx::field_disabled`].

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{MINUS, PLUS};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{ConcentricRing, DragSession, FieldChrome, PopupTriggerMode};
use ep_tokens::types::{ComponentSize, Placement, Variant};
use rune::{
    Anim, BoolHandler, Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase,
    StateAccess, Tx, TxHandler, el, row, text,
};

use crate::feedback::Tooltip;

// Official Element Plus `theme-chalk/src/common/var.scss` & `slider.scss` metrics.
const RUNWAY_THICKNESS: f32 = 6.0;
const RUNWAY_RADIUS: f32 = 3.0;
const THUMB_OUTER_SIZE: f32 = 20.0;
const THUMB_STROKE_PX: f32 = 2.0;
const THUMB_WRAPPER_SIZE: f32 = 36.0;
const THUMB_WRAPPER_HALF: f32 = THUMB_WRAPPER_SIZE * 0.5;
const STOP_SIZE: f32 = 6.0;
const STOP_HALF: f32 = STOP_SIZE * 0.5;
const MARK_TOP_OFFSET: f32 = RUNWAY_THICKNESS + 15.0;
const MARK_RESERVED_BOTTOM: f32 = 24.0;
const VERTICAL_DEFAULT_HEIGHT: f32 = 200.0;
const VERTICAL_TRACK_CONTAINER_W: f32 = 36.0;
const VERTICAL_MARKS_OFFSET_X: f32 = 21.0;
const VERTICAL_MARKS_RESERVE_W: f32 = 68.0;
const DEFAULT_RUNWAY_SPAN: f32 = 280.0;
const INPUT_BOX_WIDTH: f32 = 130.0;
const INPUT_BOX_GAP: f32 = 30.0;
const INPUT_CONTROL_WIDTH: f32 = 32.0;
const MAX_RENDERED_STOPS: usize = 200;
const TOOLTIP_OFFSET_FROM_WRAPPER: f32 = 4.0;
const EPS: f32 = 1e-6;

type SingleValueFn = Rc<dyn Fn(StateAccess<'_>, f32, &mut Tx)>;
type RangeValueFn = Rc<dyn Fn(StateAccess<'_>, (f32, f32), &mut Tx)>;
type FormatFn = Rc<dyn Fn(f32) -> String>;

/// Step configuration matching Element Plus `step: number | 'mark'`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderStep {
    /// Numeric step increment (default `1.0`).
    Number(f32),
    /// Restricts slider values strictly to keys defined in `marks`.
    Mark,
}

impl Default for SliderStep {
    fn default() -> Self {
        Self::Number(1.0)
    }
}

/// Mark descriptor displayed below (horizontal) or beside (vertical) the slider runway.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMark {
    /// Display text for the mark.
    pub label: String,
    /// Optional custom label color (matches `mark.style.color`).
    pub color: Option<Color>,
    /// Renders mark label in semibold weight when `true`.
    pub bold: bool,
}

impl SliderMark {
    /// Creates a mark label with default Element Plus info color.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            color: None,
            bold: false,
        }
    }

    /// Overrides the mark label text color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Renders the mark label in bold weight.
    pub fn bold(mut self, bold: bool) -> Self {
        self.bold = bold;
        self
    }
}

impl From<&str> for SliderMark {
    fn from(s: &str) -> Self {
        Self::new(s)
    }
}

impl From<String> for SliderMark {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

/// Normalized slider value representation for single or range mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderValue {
    /// Single-thumb value.
    Single(f32),
    /// Dual-thumb ordered range `(min_val, max_val)`.
    Range(f32, f32),
}

impl SliderValue {
    /// Returns the single value if [`Self::Single`].
    pub const fn as_single(self) -> Option<f32> {
        match self {
            Self::Single(v) => Some(v),
            Self::Range(_, _) => None,
        }
    }

    /// Returns the ordered `(start, end)` pair if [`Self::Range`].
    pub const fn as_range(self) -> Option<(f32, f32)> {
        match self {
            Self::Single(_) => None,
            Self::Range(a, b) => Some((a, b)),
        }
    }
}

#[derive(Clone, Debug)]
struct ResolvedMark {
    point: f32,
    position_pct: f32,
    mark: SliderMark,
}

#[derive(Clone, Debug, PartialEq)]
struct SliderState {
    first: f32,
    second: f32,
    dragging_thumb: Option<u8>,
    focused_thumb: Option<u8>,
}

impl SliderState {
    fn pair(&self) -> (f32, f32) {
        (self.first, self.second)
    }
}

/// Separate store entry so silent `on_layout_any` measurements never collide with [`SliderState`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct SliderSpan(f32);

/// Store entry tracking inline numeric text editing draft when `show_input` is focused.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SliderInputDraft {
    focused: bool,
    buffer: String,
}

#[derive(Clone)]
struct SliderConfig {
    root_key: String,
    scope: String,
    store: ep_primitives::store::WidgetStore,
    min: f32,
    max: f32,
    step: SliderStep,
    precision: usize,
    range: bool,
    vertical: bool,
    disabled: bool,
    controlled: bool,
    marks: Vec<ResolvedMark>,
    on_input: Option<SingleValueFn>,
    on_change: Option<SingleValueFn>,
    on_range_input: Option<RangeValueFn>,
    on_range_change: Option<RangeValueFn>,
}

impl SliderConfig {
    fn current_pair(&self, fallback: (f32, f32)) -> (f32, f32) {
        self.store
            .get::<SliderState>(&self.scope, &self.root_key)
            .map_or(fallback, |st| st.pair())
    }

    fn current_span(&self, fallback: f32) -> f32 {
        self.store
            .get::<SliderSpan>(&self.scope, &self.root_key)
            .map_or(fallback, |sp| sp.0.max(1.0))
    }

    fn snap_pct(&self, pct: f32) -> f32 {
        snap_percent_to_value(pct, self.min, self.max, self.step, self.precision, &self.marks)
    }

    fn set_pair_in_store(&self, first: f32, second: f32, dragging_thumb: Option<u8>, keep_drag: bool) {
        let fallback = (self.min, self.max);
        let controlled = self.controlled;
        self.store.update(
            &self.scope,
            &self.root_key,
            || SliderState {
                first: fallback.0,
                second: fallback.1,
                dragging_thumb: None,
                focused_thumb: None,
            },
            |st| {
                if !controlled {
                    st.first = first;
                    st.second = second;
                }
                if !keep_drag {
                    st.dragging_thumb = dragging_thumb;
                }
            },
        );
    }

    fn emit_values(&self, mut s: StateAccess<'_>, first: f32, second: f32, commit: bool, tx: &mut Tx) {
        if self.range {
            let pair = ordered_pair(first, second);
            if let Some(ref cb) = self.on_range_input {
                cb(s.reborrow(), pair, tx);
            }
            if commit && let Some(ref cb) = self.on_range_change {
                cb(s, pair, tx);
            }
        } else {
            if let Some(ref cb) = self.on_input {
                cb(s.reborrow(), first, tx);
            }
            if commit && let Some(ref cb) = self.on_change {
                cb(s, first, tx);
            }
        }
    }

    fn jump_to_value(&self, s: StateAccess<'_>, target: f32, fallback_pair: (f32, f32), commit: bool, tx: &mut Tx) {
        let (cur_first, cur_second) = self.current_pair(fallback_pair);
        let clamped = clamp_value(target, self.min, self.max);
        let (next_first, next_second) = if self.range {
            let idx = choose_closest_thumb(cur_first, cur_second, clamped);
            if idx == 0 {
                (clamped, cur_second)
            } else {
                (cur_first, clamped)
            }
        } else {
            (clamped, cur_second)
        };
        self.set_pair_in_store(next_first, next_second, None, false);
        self.emit_values(s, next_first, next_second, commit, tx);
    }
}

/// Element Plus `2.14.10` `Slider` builder (`<el-slider>`).
///
/// Supports single and dual-thumb `range` selection, `vertical` layout, discrete `step` with
/// `show_stops`, `marks` with optional `SliderStep::Mark` restriction, hover/focus/drag `Tooltip`
/// with customizable `placement` and `format_tooltip`, inline `show_input` numeric stepper box,
/// `size`, `disabled`, keyboard Arrow/PageUp/PageDown/Home/End navigation, and 1:1 drag math with
/// `Escape` rollback.
pub struct Slider {
    key: Option<String>,
    value: Option<f32>,
    range_value: Option<(f32, f32)>,
    default_value: f32,
    default_range: (f32, f32),
    min: f32,
    max: f32,
    step: SliderStep,
    range: bool,
    vertical: bool,
    height: f32,
    size: Option<ComponentSize>,
    input_size: Option<ComponentSize>,
    disabled: Option<bool>,
    show_stops: bool,
    show_tooltip: bool,
    placement: Placement,
    format_tooltip: Option<FormatFn>,
    format_value_text: Option<FormatFn>,
    show_input: bool,
    show_input_controls: bool,
    marks: Vec<(f32, SliderMark)>,
    aria_label: Option<String>,
    range_start_label: Option<String>,
    range_end_label: Option<String>,
    on_input: Option<SingleValueFn>,
    on_change: Option<SingleValueFn>,
    on_range_input: Option<RangeValueFn>,
    on_range_change: Option<RangeValueFn>,
}

impl Default for Slider {
    fn default() -> Self {
        Self::new()
    }
}

impl Slider {
    /// Creates a new single-thumb `Slider` (`min = 0`, `max = 100`, `step = 1`, `show_tooltip = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            value: None,
            range_value: None,
            default_value: 0.0,
            default_range: (0.0, 0.0),
            min: 0.0,
            max: 100.0,
            step: SliderStep::Number(1.0),
            range: false,
            vertical: false,
            height: VERTICAL_DEFAULT_HEIGHT,
            size: None,
            input_size: None,
            disabled: None,
            show_stops: false,
            show_tooltip: true,
            placement: Placement::Top,
            format_tooltip: None,
            format_value_text: None,
            show_input: false,
            show_input_controls: true,
            marks: Vec::new(),
            aria_label: None,
            range_start_label: None,
            range_end_label: None,
            on_input: None,
            on_change: None,
            on_range_input: None,
            on_range_change: None,
        }
    }

    /// Sets the stable base key for uncontrolled state and child element keys.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets controlled single-thumb value.
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    /// Optionally sets controlled single-thumb value (`None` uses uncontrolled `WidgetStore`).
    pub fn value_opt(mut self, value: Option<f32>) -> Self {
        self.value = value;
        self
    }

    /// Sets controlled dual-thumb range value and enables `range` mode.
    pub fn range_value(mut self, start: f32, end: f32) -> Self {
        self.range = true;
        self.range_value = Some((start, end));
        self
    }

    /// Optionally sets controlled dual-thumb range value (`Some` enables `range` mode).
    pub fn range_value_opt(mut self, range: Option<(f32, f32)>) -> Self {
        if let Some(pair) = range {
            self.range = true;
            self.range_value = Some(pair);
        } else {
            self.range_value = None;
        }
        self
    }

    /// Sets the initial uncontrolled value in single-thumb mode.
    pub fn default_value(mut self, value: f32) -> Self {
        self.default_value = value;
        self
    }

    /// Sets the initial uncontrolled `(start, end)` values and enables `range` mode.
    pub fn default_range(mut self, start: f32, end: f32) -> Self {
        self.range = true;
        self.default_range = (start, end);
        self
    }

    /// Sets the minimum bound (default `0.0`).
    pub fn min(mut self, min: f32) -> Self {
        if min.is_finite() {
            self.min = min;
        }
        self
    }

    /// Sets the maximum bound (default `100.0`).
    pub fn max(mut self, max: f32) -> Self {
        if max.is_finite() {
            self.max = max;
        }
        self
    }

    /// Sets numeric step increment (default `1.0`).
    pub fn step(mut self, step: f32) -> Self {
        if step.is_finite() && step >= 0.0 {
            self.step = SliderStep::Number(step);
        }
        self
    }

    /// Sets explicit [`SliderStep`] (`Number(f32)` or `Mark`).
    pub fn step_mode(mut self, step: SliderStep) -> Self {
        self.step = step;
        self
    }

    /// Restricts slider values strictly to `marks` keys (matches Element Plus `step="mark"`).
    pub fn step_mark(mut self) -> Self {
        self.step = SliderStep::Mark;
        self
    }

    /// Enables or disables dual-thumb range selection.
    pub fn range(mut self, enabled: bool) -> Self {
        self.range = enabled;
        self
    }

    /// Enables or disables vertical slider orientation (`min` at bottom, `max` at top).
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Sets vertical slider runway height in logical points (default `200.0`).
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.height = height;
        }
        self
    }

    /// Sets wrapper size (`Large` 40px / `Default` 32px / `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets input box size when `show_input` is active (defaults to slider `size`).
    pub fn input_size(mut self, size: ComponentSize) -> Self {
        self.input_size = Some(size);
        self
    }

    /// Explicitly disables or enables interaction (monotonic with enclosing [`UiCtx::field_disabled`]).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Displays discrete step breakpoint dots along the runway.
    pub fn show_stops(mut self, show: bool) -> Self {
        self.show_stops = show;
        self
    }

    /// Shows or hides the value tooltip while hovering, focusing, or dragging thumbs.
    pub fn show_tooltip(mut self, show: bool) -> Self {
        self.show_tooltip = show;
        self
    }

    /// Sets tooltip placement (default [`Placement::Top`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Custom formatter for tooltip display text.
    pub fn format_tooltip(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format_tooltip = Some(Rc::new(f));
        self
    }

    /// Custom formatter for accessible value text.
    pub fn format_value_text(mut self, f: impl Fn(f32) -> String + 'static) -> Self {
        self.format_value_text = Some(Rc::new(f));
        self
    }

    /// Shows the numeric input stepper box (`!range && step != SliderStep::Mark`).
    pub fn show_input(mut self, show: bool) -> Self {
        self.show_input = show;
        self
    }

    /// Shows or hides `-` / `+` buttons inside the `show_input` box (default `true`).
    pub fn show_input_controls(mut self, show: bool) -> Self {
        self.show_input_controls = show;
        self
    }

    /// Replaces the slider marks list.
    pub fn marks(
        mut self,
        marks: impl IntoIterator<Item = (f32, impl Into<SliderMark>)>,
    ) -> Self {
        self.marks = marks.into_iter().map(|(k, m)| (k, m.into())).collect();
        self
    }

    /// Appends a single mark at `value`.
    pub fn mark(mut self, value: f32, mark: impl Into<SliderMark>) -> Self {
        self.marks.push((value, mark.into()));
        self
    }

    /// Sets custom accessible label for the slider (or range group).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Sets custom accessible label for the start thumb in range mode.
    pub fn range_start_label(mut self, label: impl Into<String>) -> Self {
        self.range_start_label = Some(label.into());
        self
    }

    /// Sets custom accessible label for the end thumb in range mode.
    pub fn range_end_label(mut self, label: impl Into<String>) -> Self {
        self.range_end_label = Some(label.into());
        self
    }

    /// Typed callback fired live during dragging, stepping, or Escape rollback.
    pub fn on_input<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_input = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    /// State-erased callback fired live during dragging, stepping, or Escape rollback.
    pub fn on_input_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.on_input = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Typed callback fired when a drag commits, click/mark jumps, key steps, or input commits.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    /// State-erased callback fired when a drag commits, click/mark jumps, key steps, or input commits.
    pub fn on_change_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Typed callback fired live in `range` mode during dragging, stepping, or Escape rollback.
    pub fn on_range_input<S: 'static>(
        mut self,
        f: impl Fn(&mut S, (f32, f32), &mut Tx) + 'static,
    ) -> Self {
        self.on_range_input = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    /// State-erased callback fired live in `range` mode during dragging, stepping, or Escape rollback.
    pub fn on_range_input_any(mut self, f: impl Fn((f32, f32), &mut Tx) + 'static) -> Self {
        self.on_range_input = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Typed callback fired in `range` mode when a value change commits.
    pub fn on_range_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, (f32, f32), &mut Tx) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    /// State-erased callback fired in `range` mode when a value change commits.
    pub fn on_range_change_any(mut self, f: impl Fn((f32, f32), &mut Tx) + 'static) -> Self {
        self.on_range_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Builds the interactive `Slider` element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = &cx.locale().slider;
        let root_key = self
            .key
            .clone()
            .unwrap_or_else(|| String::from("ep-slider"));
        let scope = cx.scope().to_owned();
        let store = cx.store().clone();

        let min = self.min.min(self.max);
        let max = self.max.max(self.min);
        let disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let input_size = self.input_size.unwrap_or(size);
        let precision = compute_precision(min, max, self.step);
        let marks = resolve_sorted_marks(&self.marks, min, max);
        let render_input = self.show_input && !self.range && self.step != SliderStep::Mark;

        let controlled = if self.range {
            self.range_value.is_some()
        } else {
            self.value.is_some()
        };

        let fallback_pair = if self.range {
            (
                clamp_value(self.default_range.0, min, max),
                clamp_value(self.default_range.1, min, max),
            )
        } else {
            (clamp_value(self.default_value, min, max), min)
        };

        let state = if controlled {
            let (cf, cs) = if self.range {
                let (a, b) = self.range_value.unwrap_or(fallback_pair);
                (clamp_value(a, min, max), clamp_value(b, min, max))
            } else {
                (clamp_value(self.value.unwrap_or(min), min, max), min)
            };
            let existing = store.get::<SliderState>(&scope, &root_key);
            let next = SliderState {
                first: cf,
                second: cs,
                dragging_thumb: existing.as_ref().and_then(|s| s.dragging_thumb),
                focused_thumb: existing.as_ref().and_then(|s| s.focused_thumb),
            };
            store.set_silent(&scope, &root_key, next.clone());
            next
        } else {
            let existing = store.get_or_insert_with(&scope, &root_key, || SliderState {
                first: fallback_pair.0,
                second: fallback_pair.1,
                dragging_thumb: None,
                focused_thumb: None,
            });
            let clamped_first = clamp_value(existing.first, min, max);
            let clamped_second = clamp_value(existing.second, min, max);
            if (clamped_first - existing.first).abs() > EPS
                || (clamped_second - existing.second).abs() > EPS
            {
                let next = SliderState {
                    first: clamped_first,
                    second: clamped_second,
                    dragging_thumb: existing.dragging_thumb,
                    focused_thumb: existing.focused_thumb,
                };
                store.set_silent(&scope, &root_key, next.clone());
                next
            } else {
                existing
            }
        };

        let default_span = if self.vertical {
            self.height
        } else {
            DEFAULT_RUNWAY_SPAN
        };
        let span_px = if self.vertical {
            self.height
        } else {
            store
                .get::<SliderSpan>(&scope, &root_key)
                .map_or(default_span, |s| s.0.max(1.0))
        };

        let (min_val, max_val) = if self.range {
            ordered_pair(state.first, state.second)
        } else {
            (min, state.first)
        };
        let min_pct = value_to_pct(min_val, min, max);
        let max_pct = value_to_pct(max_val, min, max);

        let group_label = self.aria_label.clone().unwrap_or_else(|| {
            locale.format_default_label(
                &format_number(min, precision),
                &format_number(max, precision),
            )
        });
        let first_thumb_label = if self.range {
            self.range_start_label
                .clone()
                .unwrap_or_else(|| locale.default_range_start_label.clone())
        } else {
            group_label.clone()
        };
        let second_thumb_label = self
            .range_end_label
            .clone()
            .unwrap_or_else(|| locale.default_range_end_label.clone());

        let cfg = Rc::new(SliderConfig {
            root_key: root_key.clone(),
            scope: scope.clone(),
            store: store.clone(),
            min,
            max,
            step: self.step,
            precision,
            range: self.range,
            vertical: self.vertical,
            disabled,
            controlled,
            marks: marks.clone(),
            on_input: self.on_input,
            on_change: self.on_change,
            on_range_input: self.on_range_input,
            on_range_change: self.on_range_change,
        });

        let bar_color = if disabled {
            theme.text_color_placeholder
        } else {
            theme.primary.base
        };
        let runway_bg = theme.border_color_light;

        let bar_el = build_bar(
            &root_key,
            self.vertical,
            span_px,
            min_pct,
            max_pct,
            bar_color,
        );

        let wrapper_h = size.height();
        let thumb_wrap_h = if self.vertical {
            THUMB_WRAPPER_SIZE
        } else {
            wrapper_h.min(THUMB_WRAPPER_SIZE)
        };
        let thumb_top = if self.vertical {
            0.0
        } else {
            (wrapper_h - thumb_wrap_h) * 0.5
        };
        let runway_top = if self.vertical {
            THUMB_WRAPPER_HALF
        } else {
            (wrapper_h - RUNWAY_THICKNESS) * 0.5
        };
        let stop_cross_offset = if self.vertical {
            (VERTICAL_TRACK_CONTAINER_W - STOP_SIZE) * 0.5
        } else {
            runway_top
        };
        let mark_top = runway_top + MARK_TOP_OFFSET;

        let stops = if self.show_stops {
            compute_stops(min, max, self.step, self.range, state.first, min_val, max_val)
        } else {
            Vec::new()
        };
        let stop_els = build_stop_dots(
            &root_key,
            "stop",
            &stops,
            self.vertical,
            span_px,
            THUMB_WRAPPER_HALF,
            stop_cross_offset,
            Color::WHITE,
        );

        let mark_positions: Vec<f32> = marks.iter().map(|m| m.position_pct).collect();
        let mark_stop_els = build_stop_dots(
            &root_key,
            "mark-stop",
            &mark_positions,
            self.vertical,
            span_px,
            THUMB_WRAPPER_HALF,
            stop_cross_offset,
            Color::WHITE,
        );

        let mark_label_els = build_mark_labels(
            &marks,
            &cfg,
            span_px,
            THUMB_WRAPPER_HALF,
            mark_top,
            state.pair(),
            cx,
        );

        let first_thumb = build_thumb(
            0,
            state.first,
            &first_thumb_label,
            &state,
            &cfg,
            span_px,
            THUMB_WRAPPER_HALF,
            thumb_wrap_h,
            thumb_top,
            self.show_tooltip,
            self.placement,
            self.format_tooltip.as_ref(),
            self.format_value_text.as_ref(),
            cx,
        );

        let mut runway = el()
            .key(format!("{root_key}/runway"))
            .fill(runway_bg)
            .radius(RUNWAY_RADIUS)
            .cursor(if disabled {
                Cursor::Default
            } else {
                Cursor::Pointer
            })
            .child(bar_el);

        if self.vertical {
            let runway_left = (VERTICAL_TRACK_CONTAINER_W - RUNWAY_THICKNESS) * 0.5;
            runway = runway
                .pin(Some(runway_left), Some(THUMB_WRAPPER_HALF), None, None)
                .w(RUNWAY_THICKNESS)
                .h(self.height)
                .shrink_by(0.0);
        } else {
            runway = runway
                .pin(
                    Some(THUMB_WRAPPER_HALF),
                    Some(runway_top),
                    Some(THUMB_WRAPPER_HALF),
                    None,
                )
                .h(RUNWAY_THICKNESS);
            let layout_store = store.clone();
            let layout_scope = scope.clone();
            let layout_key = root_key.clone();
            runway = runway.on_layout_any(move |rect, tx| {
                let w = rect[2];
                if !w.is_finite() || w <= 1.0 {
                    tx.live_only();
                    return;
                }
                let prev = layout_store
                    .get::<SliderSpan>(&layout_scope, &layout_key)
                    .map(|s| s.0);
                layout_store.set_silent(&layout_scope, &layout_key, SliderSpan(w));
                if prev.is_none_or(|p| (p - w).abs() > 0.5) {
                    tx.instant();
                } else {
                    tx.live_only();
                }
            });
        }

        if !disabled {
            runway = runway.on_drag_handler(build_runway_drag_handler(
                Rc::clone(&cfg),
                state.pair(),
                default_span,
            ));
        }

        if self.vertical {
            let extra_w = if marks.is_empty() {
                0.0
            } else {
                VERTICAL_MARKS_RESERVE_W
            };
            let track_h = self.height + THUMB_WRAPPER_SIZE;
            let mut track_box = el()
                .w(VERTICAL_TRACK_CONTAINER_W)
                .h(track_h)
                .shrink_by(0.0)
                .child(runway)
                .children(stop_els)
                .children(mark_stop_els)
                .child(first_thumb);
            if self.range {
                let second_thumb = build_thumb(
                    1,
                    state.second,
                    &second_thumb_label,
                    &state,
                    &cfg,
                    span_px,
                    THUMB_WRAPPER_HALF,
                    thumb_wrap_h,
                    thumb_top,
                    self.show_tooltip,
                    self.placement,
                    self.format_tooltip.as_ref(),
                    self.format_value_text.as_ref(),
                    cx,
                );
                track_box = track_box.child(second_thumb);
            }
            let mut root = row()
                .key(root_key)
                .w(VERTICAL_TRACK_CONTAINER_W + extra_w)
                .h(track_h)
                .shrink_by(0.0)
                .child(track_box)
                .children(mark_label_els);
            if self.range {
                root = root.role("group").label(group_label);
            }
            if disabled {
                root = root.aria_disabled(true);
            }
            root
        } else {
            let extra_bottom = if marks.is_empty() {
                0.0
            } else {
                (mark_top + theme.line_height_base - wrapper_h).max(MARK_RESERVED_BOTTOM)
            };
            let runway_wrap_h = wrapper_h + extra_bottom;
            let mut runway_wrap = el()
                .grow(1.0)
                .min_w(0.0)
                .h(runway_wrap_h)
                .child(runway)
                .children(stop_els)
                .children(mark_stop_els)
                .children(mark_label_els)
                .child(first_thumb);
            if self.range {
                let second_thumb = build_thumb(
                    1,
                    state.second,
                    &second_thumb_label,
                    &state,
                    &cfg,
                    span_px,
                    THUMB_WRAPPER_HALF,
                    thumb_wrap_h,
                    thumb_top,
                    self.show_tooltip,
                    self.placement,
                    self.format_tooltip.as_ref(),
                    self.format_value_text.as_ref(),
                    cx,
                );
                runway_wrap = runway_wrap.child(second_thumb);
            }
            let mut root = row()
                .key(root_key)
                .w_full()
                .min_w(0.0)
                .h(runway_wrap_h)
                .child(runway_wrap);
            if render_input {
                let input_box = build_input_box(
                    &cfg,
                    state.first,
                    input_size,
                    self.show_input_controls,
                    cx,
                );
                let input_wrap = row()
                    .h(wrapper_h)
                    .shrink_by(0.0)
                    .center_y()
                    .child(input_box);
                root = root
                    .gap((INPUT_BOX_GAP - THUMB_WRAPPER_HALF).max(0.0))
                    .child(input_wrap);
            }
            if self.range {
                root = root.role("group").label(group_label);
            }
            if disabled {
                root = root.aria_disabled(true);
            }
            root
        }
    }
}

fn build_bar(
    root_key: &str,
    vertical: bool,
    span_px: f32,
    min_pct: f32,
    max_pct: f32,
    color: Color,
) -> El {
    let start_f = (min_pct / 100.0).clamp(0.0, 1.0);
    let end_f = (max_pct / 100.0).clamp(0.0, 1.0);
    let bar_len = ((end_f - start_f) * span_px).max(0.0);
    let bar = el()
        .key(format!("{root_key}/bar"))
        .fill(color)
        .radius(RUNWAY_RADIUS);
    if vertical {
        let top = (1.0 - end_f) * span_px;
        bar.pin(Some(0.0), Some(top), None, None)
            .w(RUNWAY_THICKNESS)
            .h(bar_len)
    } else {
        let left = start_f * span_px;
        bar.pin(Some(left), Some(0.0), None, None)
            .w(bar_len)
            .h(RUNWAY_THICKNESS)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_stop_dots(
    root_key: &str,
    prefix: &str,
    positions_pct: &[f32],
    vertical: bool,
    span_px: f32,
    start_offset: f32,
    cross_offset: f32,
    color: Color,
) -> Vec<El> {
    positions_pct
        .iter()
        .enumerate()
        .map(|(i, &pct)| {
            let f = (pct / 100.0).clamp(0.0, 1.0);
            let dot = el()
                .key(format!("{root_key}/{prefix}/{i}"))
                .size(STOP_SIZE, STOP_SIZE)
                .radius(STOP_HALF)
                .fill(color);
            if vertical {
                let top = start_offset + (1.0 - f) * span_px - STOP_HALF;
                dot.pin(Some(cross_offset), Some(top), None, None)
            } else {
                let left = start_offset + f * span_px - STOP_HALF;
                dot.pin(Some(left), Some(cross_offset), None, None)
            }
        })
        .collect()
}

fn estimate_mark_label_width(label: &str, font_size: f32) -> f32 {
    label
        .chars()
        .map(|c| {
            if c.is_ascii_digit() || c.is_ascii_alphabetic() {
                font_size * 0.62
            } else if c.is_ascii() {
                font_size * 0.42
            } else if c == '°' {
                font_size * 0.45
            } else {
                font_size
            }
        })
        .sum()
}

#[allow(clippy::too_many_arguments)]
fn build_mark_labels(
    marks: &[ResolvedMark],
    cfg: &Rc<SliderConfig>,
    span_px: f32,
    start_offset: f32,
    mark_top: f32,
    fallback_pair: (f32, f32),
    cx: &UiCtx,
) -> Vec<El> {
    let theme = cx.theme();
    let base_font = theme.font_base();
    let bold_font = theme.font_strong();
    let wrap_w = span_px + 2.0 * start_offset;
    let vertical_mark_left = (VERTICAL_TRACK_CONTAINER_W - RUNWAY_THICKNESS) * 0.5 + VERTICAL_MARKS_OFFSET_X;

    marks
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let f = (m.position_pct / 100.0).clamp(0.0, 1.0);
            let fg = m.mark.color.unwrap_or(theme.info.base);
            let style = if m.mark.bold { bold_font } else { base_font };
            let mut lbl = el()
                .key(format!("{}/mark/{i}", cfg.root_key))
                .w_fit()
                .cursor(if cfg.disabled {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                })
                .child(text(m.mark.label.clone()).font(style).color(fg));

            if !cfg.disabled {
                let cfg_c = Rc::clone(cfg);
                let point = m.point;
                lbl = lbl.hit().on_press(TxHandler::from_erased(
                    move |s, tx| {
                        cfg_c.jump_to_value(s, point, fallback_pair, true, tx);
                        tx.instant();
                    },
                ));
            }

            if cfg.vertical {
                let top = start_offset + (1.0 - f) * span_px - theme.line_height_base * 0.5;
                lbl.pin(Some(vertical_mark_left), Some(top), None, None)
            } else {
                let est_w = estimate_mark_label_width(&m.mark.label, base_font.size);
                let est_half_w = est_w * 0.5;
                let center_x = start_offset + f * span_px;
                if f >= 0.999 && center_x + est_half_w > wrap_w {
                    lbl.pin(None, Some(mark_top), Some(0.0), None)
                } else {
                    let left = (center_x - est_half_w).clamp(0.0, (wrap_w - est_w).max(0.0));
                    lbl.pin(Some(left), Some(mark_top), None, None)
                }
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn build_thumb(
    thumb_idx: u8,
    value: f32,
    aria_label: &str,
    state: &SliderState,
    cfg: &Rc<SliderConfig>,
    span_px: f32,
    start_offset: f32,
    thumb_wrap_h: f32,
    thumb_top: f32,
    show_tooltip: bool,
    placement: Placement,
    format_tooltip: Option<&FormatFn>,
    format_value_text: Option<&FormatFn>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let is_dragging = state.dragging_thumb == Some(thumb_idx);
    let is_focused = state.focused_thumb == Some(thumb_idx);
    let ring_color = if cfg.disabled {
        theme.text_color_placeholder
    } else {
        theme.primary.base
    };
    let ring_size = if is_dragging && !cfg.disabled {
        THUMB_OUTER_SIZE * 1.2
    } else {
        THUMB_OUTER_SIZE
    };
    // Keep even-parity stroke width so outer/inner disk diameters stay crisp integers.
    let ring_stroke = THUMB_STROKE_PX;

    // Anti-aliased even-parity borderless concentric ring — NEVER circular `.border(...)`.
    let mut ring = ConcentricRing::new(ring_size, ring_stroke, ring_color, Color::WHITE)
        .key(format!("{}/thumb-ring/{thumb_idx}", cfg.root_key));
    if !cfg.disabled && !is_dragging {
        ring = ring.group_scale(1.2);
    }

    let thumb_key = format!("{}/thumb/{thumb_idx}", cfg.root_key);
    let value_text = format_value_text
        .map(|f| f(value))
        .unwrap_or_else(|| format_number(value, cfg.precision));
    let mut wrapper = el()
        .key(thumb_key)
        .role("slider")
        .label(format!("{aria_label}: {value_text}"))
        .size(THUMB_WRAPPER_SIZE, thumb_wrap_h)
        .center()
        .hit()
        .focusable(!cfg.disabled)
        .focus_on_press()
        .keyboard_focus_only()
        .child(ring.build());

    if cfg.disabled {
        wrapper = wrapper.aria_disabled(true).cursor(Cursor::NotAllowed);
    } else {
        wrapper = wrapper
            .hover_group_pointer()
            .cursor(if is_dragging {
                Cursor::Grabbing
            } else {
                Cursor::Grab
            })
            .on_drag_handler(build_thumb_drag_handler(
                Rc::clone(cfg),
                thumb_idx,
                state.pair(),
                span_px,
            ))
            .on_key_handler(build_thumb_key_handler(
                Rc::clone(cfg),
                thumb_idx,
                state.pair(),
            ))
            .on_focus_change_handler({
                let store = cfg.store.clone();
                let scope = cfg.scope.clone();
                let root_key = cfg.root_key.clone();
                let fallback = state.pair();
                BoolHandler::from_erased(move |_, focused, tx| {
                    let prev = store
                        .get::<SliderState>(&scope, &root_key)
                        .and_then(|st| st.focused_thumb);
                    let next = if focused {
                        Some(thumb_idx)
                    } else if prev == Some(thumb_idx) {
                        None
                    } else {
                        prev
                    };
                    if next == prev {
                        tx.live_only();
                        return;
                    }
                    store.update(
                        &scope,
                        &root_key,
                        || SliderState {
                            first: fallback.0,
                            second: fallback.1,
                            dragging_thumb: None,
                            focused_thumb: None,
                        },
                        |st| {
                            st.focused_thumb = next;
                        },
                    );
                })
            });
    }

    let tip_offset = TOOLTIP_OFFSET_FROM_WRAPPER + (THUMB_WRAPPER_SIZE - thumb_wrap_h) * 0.5;
    let interactive = if show_tooltip {
        let tip_text = format_tooltip
            .map(|f| f(value))
            .unwrap_or_else(|| format_number(value, cfg.precision));
        let force_open = (is_dragging || is_focused).then_some(true);
        Tooltip::new(tip_text, wrapper)
            .key(format!("{}/tip/{thumb_idx}", cfg.root_key))
            .placement(placement)
            .offset(tip_offset)
            .enterable(false)
            .trigger(PopupTriggerMode::Hover)
            .show_after(0.05)
            .hide_after(0.05)
            .open_opt(force_open)
            .build(cx)
    } else {
        wrapper
    };

    let pct = value_to_pct(value, cfg.min, cfg.max);
    let f = (pct / 100.0).clamp(0.0, 1.0);
    let pos_box = el()
        .key(format!("{}/thumb-pos/{thumb_idx}", cfg.root_key))
        .size(THUMB_WRAPPER_SIZE, thumb_wrap_h)
        .child(interactive);
    if cfg.vertical {
        let top = start_offset + (1.0 - f) * span_px - THUMB_WRAPPER_HALF;
        pos_box.pin(Some(0.0), Some(top), None, None)
    } else {
        let left = start_offset + f * span_px - THUMB_WRAPPER_HALF;
        pos_box.pin(Some(left), Some(thumb_top), None, None)
    }
}

fn build_runway_drag_handler(
    cfg: Rc<SliderConfig>,
    fallback_pair: (f32, f32),
    fallback_span: f32,
) -> DragHandler {
    let session = if cfg.vertical {
        DragSession::vertical()
            .reversed(true)
            .range(cfg.min, cfg.max)
            .fallback_span(fallback_span)
    } else {
        DragSession::horizontal()
            .range(cfg.min, cfg.max)
            .fallback_span(fallback_span)
    };

    DragHandler::from_erased(move |s, d: &mut Drag, tx: &mut Tx| match d.phase {
        Phase::Down => {
            let (start_first, start_second) = cfg.current_pair(fallback_pair);
            let span = if cfg.vertical { d.h } else { d.w }.max(1.0);
            let norm = session.normalized(d);
            let raw_target = cfg.min + norm * (cfg.max - cfg.min);
            let active_idx: u8 = if cfg.range {
                choose_closest_thumb(start_first, start_second, raw_target)
            } else {
                0
            };
            d.data = if active_idx == 0 {
                start_first
            } else {
                start_second
            };
            d.set_data_rect([start_first, start_second, active_idx as f32, span]);

            let snapped = cfg.snap_pct(norm * 100.0);
            let (next_first, next_second) = if active_idx == 0 {
                (snapped, start_second)
            } else {
                (start_first, snapped)
            };
            cfg.set_pair_in_store(next_first, next_second, Some(active_idx), false);
            cfg.emit_values(s, next_first, next_second, false, tx);
            tx.instant();
        }
        Phase::Move => {
            let [start_first, start_second, active_f, _] = d.data_rect();
            let active_idx = if active_f >= 0.5 { 1 } else { 0 };
            let norm = session.normalized(d);
            let snapped = cfg.snap_pct(norm * 100.0);
            let (cur_first, cur_second) = cfg.current_pair((start_first, start_second));
            let (next_first, next_second) = if active_idx == 0 {
                (snapped, cur_second)
            } else {
                (cur_first, snapped)
            };
            cfg.set_pair_in_store(next_first, next_second, Some(active_idx), false);
            cfg.emit_values(s, next_first, next_second, false, tx);
            tx.instant();
        }
        Phase::Up => {
            let [start_first, start_second, active_f, _] = d.data_rect();
            let active_idx = if active_f >= 0.5 { 1 } else { 0 };
            if d.cancelled() {
                // Exact pre-drag rollback on Escape (emit input only, never commit).
                cfg.set_pair_in_store(start_first, start_second, None, false);
                cfg.emit_values(s, start_first, start_second, false, tx);
            } else {
                let norm = session.normalized(d);
                let snapped = cfg.snap_pct(norm * 100.0);
                let (cur_first, cur_second) = cfg.current_pair((start_first, start_second));
                let (next_first, next_second) = if active_idx == 0 {
                    (snapped, cur_second)
                } else {
                    (cur_first, snapped)
                };
                cfg.set_pair_in_store(next_first, next_second, None, false);
                cfg.emit_values(s, next_first, next_second, true, tx);
            }
            tx.instant();
        }
    })
}

fn build_thumb_drag_handler(
    cfg: Rc<SliderConfig>,
    thumb_idx: u8,
    fallback_pair: (f32, f32),
    fallback_span: f32,
) -> DragHandler {
    DragHandler::from_erased(move |s, d: &mut Drag, tx: &mut Tx| match d.phase {
        Phase::Down => {
            let (start_first, start_second) = cfg.current_pair(fallback_pair);
            let span = cfg.current_span(fallback_span).max(1.0);
            let start_val = if thumb_idx == 0 {
                start_first
            } else {
                start_second
            };
            let start_pct = value_to_pct(start_val, cfg.min, cfg.max);
            d.data = start_val;
            d.set_data_rect([start_first, start_second, start_pct, span]);
            cfg.set_pair_in_store(start_first, start_second, Some(thumb_idx), false);
            tx.focus(&format!("{}/thumb/{thumb_idx}", cfg.root_key), false);
            tx.instant();
        }
        Phase::Move => {
            let [start_first, start_second, start_pct, span] = d.data_rect();
            let delta_px = if cfg.vertical { -d.dy } else { d.dx };
            let next_pct = (start_pct + (delta_px / span.max(1.0)) * 100.0).clamp(0.0, 100.0);
            let snapped = cfg.snap_pct(next_pct);
            let (cur_first, cur_second) = cfg.current_pair((start_first, start_second));
            let (next_first, next_second) = if thumb_idx == 0 {
                (snapped, cur_second)
            } else {
                (cur_first, snapped)
            };
            if (next_first - cur_first).abs() > EPS || (next_second - cur_second).abs() > EPS {
                cfg.set_pair_in_store(next_first, next_second, Some(thumb_idx), false);
                cfg.emit_values(s, next_first, next_second, false, tx);
            }
            tx.instant();
        }
        Phase::Up => {
            let [start_first, start_second, start_pct, span] = d.data_rect();
            if d.cancelled() {
                // Exact pre-drag rollback on Escape (emit input only, never commit).
                cfg.set_pair_in_store(start_first, start_second, None, false);
                cfg.emit_values(s, start_first, start_second, false, tx);
            } else {
                let delta_px = if cfg.vertical { -d.dy } else { d.dx };
                let next_pct = (start_pct + (delta_px / span.max(1.0)) * 100.0).clamp(0.0, 100.0);
                let snapped = cfg.snap_pct(next_pct);
                let (cur_first, cur_second) = cfg.current_pair((start_first, start_second));
                let (next_first, next_second) = if thumb_idx == 0 {
                    (snapped, cur_second)
                } else {
                    (cur_first, snapped)
                };
                cfg.set_pair_in_store(next_first, next_second, None, false);
                cfg.emit_values(s, next_first, next_second, true, tx);
            }
            tx.instant();
        }
    })
}

fn build_thumb_key_handler(
    cfg: Rc<SliderConfig>,
    thumb_idx: u8,
    fallback_pair: (f32, f32),
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
        if cfg.disabled {
            return false;
        }
        let (cur_first, cur_second) = cfg.current_pair(fallback_pair);
        let cur_val = if thumb_idx == 0 {
            cur_first
        } else {
            cur_second
        };
        let next_val = match ev.key {
            Key::Left | Key::Down => step_value(cur_val, -1, cfg.min, cfg.max, cfg.step, cfg.precision, &cfg.marks),
            Key::Right | Key::Up => step_value(cur_val, 1, cfg.min, cfg.max, cfg.step, cfg.precision, &cfg.marks),
            Key::PageDown => step_value(cur_val, -4, cfg.min, cfg.max, cfg.step, cfg.precision, &cfg.marks),
            Key::PageUp => step_value(cur_val, 4, cfg.min, cfg.max, cfg.step, cfg.precision, &cfg.marks),
            Key::Home => cfg.min,
            Key::End => cfg.max,
            _ => return false,
        };
        if (next_val - cur_val).abs() > EPS {
            let (next_first, next_second) = if thumb_idx == 0 {
                (next_val, cur_second)
            } else {
                (cur_first, next_val)
            };
            cfg.set_pair_in_store(next_first, next_second, None, true);
            cfg.emit_values(s, next_first, next_second, true, tx);
        }
        true
    })
}

fn build_input_box(
    cfg: &Rc<SliderConfig>,
    value: f32,
    input_size: ComponentSize,
    show_controls: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let h = theme.size_height(input_size);
    let step_amt = match cfg.step {
        SliderStep::Number(st) if st > 0.0 => st,
        _ => 1.0,
    };
    let dec_disabled = cfg.disabled || value <= cfg.min + EPS;
    let inc_disabled = cfg.disabled || value >= cfg.max - EPS;

    let draft_key = format!("{}/input/draft", cfg.root_key);
    let draft = cfg
        .store
        .get::<SliderInputDraft>(&cfg.scope, &draft_key)
        .unwrap_or_default();
    let display_text = if draft.focused {
        draft.buffer.clone()
    } else {
        format_number(value, cfg.precision)
    };

    let field_key = format!("{}/input/field", cfg.root_key);
    let focus_target = field_key.clone();
    let mut center_field = row()
        .key(field_key)
        .role("spinbutton")
        .label("Slider value input")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .center()
        .clip_x()
        .cursor(if cfg.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Text
        })
        .focusable(!cfg.disabled)
        .keyboard_focus_only()
        .child(
            text(display_text)
                .font(theme.font_tabular(theme.font_size_base))
                .color(if cfg.disabled {
                    theme.disabled_text_color
                } else {
                    theme.text_color_regular
                }),
        );

    if !cfg.disabled {
        let cfg_k = Rc::clone(cfg);
        let store_f = cfg.store.clone();
        let scope_f = cfg.scope.clone();
        let dk_f = draft_key.clone();
        let cur_fmt = format_number(value, cfg.precision);
        center_field = center_field
            .on_press(TxHandler::from_erased(move |_, tx| {
                tx.focus(&focus_target, false);
            }))
            .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                if focused {
                    store_f.set(
                        &scope_f,
                        &dk_f,
                        SliderInputDraft {
                            focused: true,
                            buffer: cur_fmt.clone(),
                        },
                    );
                } else if let Some(prev) = store_f.get::<SliderInputDraft>(&scope_f, &dk_f) {
                    if let Ok(parsed) = prev.buffer.trim().parse::<f32>()
                        && parsed.is_finite()
                    {
                        let clamped = round_to_precision(
                            clamp_value(parsed, cfg_k.min, cfg_k.max),
                            cfg_k.precision,
                        );
                        cfg_k.set_pair_in_store(clamped, cfg_k.min, None, true);
                        cfg_k.emit_values(s, clamped, cfg_k.min, true, tx);
                    }
                    store_f.remove::<SliderInputDraft>(&scope_f, &dk_f);
                }
            }))
            .on_key_handler({
                let cfg_k = Rc::clone(cfg);
                let store_k = cfg.store.clone();
                let scope_k = cfg.scope.clone();
                let dk_k = draft_key.clone();
                KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| match &ev.key {
                    Key::Text(ch)
                        if ch.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') =>
                    {
                        store_k.update(&scope_k, &dk_k, SliderInputDraft::default, |d| {
                            d.focused = true;
                            d.buffer.push_str(ch);
                        });
                        true
                    }
                    Key::Backspace => {
                        store_k.update(&scope_k, &dk_k, SliderInputDraft::default, |d| {
                            d.focused = true;
                            d.buffer.pop();
                        });
                        true
                    }
                    Key::Enter => {
                        if let Some(d) = store_k.get::<SliderInputDraft>(&scope_k, &dk_k)
                            && let Ok(parsed) = d.buffer.trim().parse::<f32>()
                            && parsed.is_finite()
                        {
                            let clamped = round_to_precision(
                                clamp_value(parsed, cfg_k.min, cfg_k.max),
                                cfg_k.precision,
                            );
                            cfg_k.set_pair_in_store(clamped, cfg_k.min, None, true);
                            cfg_k.emit_values(s, clamped, cfg_k.min, true, tx);
                            store_k.set(
                                &scope_k,
                                &dk_k,
                                SliderInputDraft {
                                    focused: true,
                                    buffer: format_number(clamped, cfg_k.precision),
                                },
                            );
                        }
                        true
                    }
                    Key::Escape => {
                        let cur = cfg_k.current_pair((cfg_k.min, cfg_k.min)).0;
                        store_k.set(
                            &scope_k,
                            &dk_k,
                            SliderInputDraft {
                                focused: true,
                                buffer: format_number(cur, cfg_k.precision),
                            },
                        );
                        true
                    }
                    Key::Up => {
                        let cur = cfg_k.current_pair((cfg_k.min, cfg_k.min)).0;
                        let next = round_to_precision(
                            clamp_value(cur + step_amt, cfg_k.min, cfg_k.max),
                            cfg_k.precision,
                        );
                        cfg_k.set_pair_in_store(next, cfg_k.min, None, true);
                        store_k.set(
                            &scope_k,
                            &dk_k,
                            SliderInputDraft {
                                focused: true,
                                buffer: format_number(next, cfg_k.precision),
                            },
                        );
                        cfg_k.emit_values(s, next, cfg_k.min, true, tx);
                        true
                    }
                    Key::Down => {
                        let cur = cfg_k.current_pair((cfg_k.min, cfg_k.min)).0;
                        let next = round_to_precision(
                            clamp_value(cur - step_amt, cfg_k.min, cfg_k.max),
                            cfg_k.precision,
                        );
                        cfg_k.set_pair_in_store(next, cfg_k.min, None, true);
                        store_k.set(
                            &scope_k,
                            &dk_k,
                            SliderInputDraft {
                                focused: true,
                                buffer: format_number(next, cfg_k.precision),
                            },
                        );
                        cfg_k.emit_values(s, next, cfg_k.min, true, tx);
                        true
                    }
                    _ => false,
                })
            });
    }

    let mut box_row = row()
        .key(format!("{}/input", cfg.root_key))
        .w(INPUT_BOX_WIDTH)
        .h(h)
        .shrink_by(0.0)
        .clip_x()
        .radius(theme.border_radius_base);

    if show_controls {
        let dec_btn = build_input_stepper_btn(
            &format!("{}/input/dec", cfg.root_key),
            "Decrease value",
            &MINUS,
            true,
            dec_disabled,
            Rc::clone(cfg),
            -step_amt,
            cx,
        );
        let inc_btn = build_input_stepper_btn(
            &format!("{}/input/inc", cfg.root_key),
            "Increase value",
            &PLUS,
            false,
            inc_disabled,
            Rc::clone(cfg),
            step_amt,
            cx,
        );
        box_row = box_row
            .child(dec_btn)
            .child(center_field)
            .child(inc_btn);
    } else {
        box_row = box_row.px(8.0).child(center_field);
    }

    FieldChrome::new(format!("{}/input", cfg.root_key))
        .variant(Variant::Outlined)
        .size(input_size)
        .disabled(cfg.disabled)
        .apply(box_row, cx)
}

#[allow(clippy::too_many_arguments)]
fn build_input_stepper_btn(
    key: &str,
    label: &str,
    icon: &'static rune::Icon,
    is_left: bool,
    disabled: bool,
    cfg: Rc<SliderConfig>,
    delta: f32,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let fg = if disabled {
        theme.text_color_placeholder
    } else {
        theme.text_color_regular
    };
    let sides = if is_left {
        [0.0, 1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 0.0, 1.0]
    };
    let mut btn = el()
        .key(key.to_owned())
        .role("button")
        .label(label.to_owned())
        .w(INPUT_CONTROL_WIDTH)
        .h_full()
        .center()
        .shrink_by(0.0)
        .fill(theme.fill_color_light)
        .border_sides(sides, theme.border_color)
        .focusable(!disabled)
        .keyboard_focus_only()
        .child(ElIcon::new(icon).size(12.0).color(fg).build(cx));

    if disabled {
        btn = btn.aria_disabled(true).cursor(Cursor::NotAllowed);
    } else {
        btn = btn
            .cursor(Cursor::Pointer)
            .hover_fill(theme.fill_color)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .on_press(TxHandler::from_erased(move |s, tx| {
                let cur = cfg.current_pair((cfg.min, cfg.min)).0;
                let next = round_to_precision(
                    clamp_value(cur + delta, cfg.min, cfg.max),
                    cfg.precision,
                );
                if (next - cur).abs() > EPS {
                    cfg.set_pair_in_store(next, cfg.min, None, true);
                    cfg.emit_values(s, next, cfg.min, true, tx);
                }
            }));
    }
    btn
}

// ---------------------------------------------------------------------------
// Pure math helpers (exact Element Plus 2.14.10 parity)
// ---------------------------------------------------------------------------

fn clamp_value(val: f32, min: f32, max: f32) -> f32 {
    if !val.is_finite() {
        min
    } else {
        val.clamp(min, max)
    }
}

fn ordered_pair(a: f32, b: f32) -> (f32, f32) {
    if a <= b { (a, b) } else { (b, a) }
}

fn value_to_pct(val: f32, min: f32, max: f32) -> f32 {
    let span = max - min;
    if !span.is_finite() || span <= EPS {
        return 0.0;
    }
    (((val - min) / span) * 100.0).clamp(0.0, 100.0)
}

fn decimal_places(v: f32) -> usize {
    if !v.is_finite() {
        return 0;
    }
    let s = format!("{v}");
    s.split('.')
        .nth(1)
        .map_or(0, |frac| frac.trim_end_matches('0').len())
}

fn compute_precision(min: f32, max: f32, step: SliderStep) -> usize {
    let step_val = match step {
        SliderStep::Number(s) if s > 0.0 => s,
        _ => 1.0,
    };
    decimal_places(min)
        .max(decimal_places(max))
        .max(decimal_places(step_val))
        .min(6)
}

fn round_to_precision(val: f32, precision: usize) -> f32 {
    if precision == 0 {
        return val.round();
    }
    let factor = 10_f64.powi(precision as i32);
    ((val as f64 * factor).round() / factor) as f32
}

fn format_number(val: f32, precision: usize) -> String {
    if !val.is_finite() {
        return String::from("0");
    }
    let rounded = round_to_precision(val, precision);
    let clean = if rounded == 0.0 { 0.0 } else { rounded };
    if precision == 0 {
        format!("{}", clean.round() as i64)
    } else {
        format!("{clean:.precision$}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn resolve_sorted_marks(marks: &[(f32, SliderMark)], min: f32, max: f32) -> Vec<ResolvedMark> {
    if marks.is_empty() || max <= min {
        return Vec::new();
    }
    let mut out: Vec<ResolvedMark> = marks
        .iter()
        .filter(|(p, _)| p.is_finite() && *p >= min - EPS && *p <= max + EPS)
        .map(|(p, m)| {
            let clamped = clamp_value(*p, min, max);
            ResolvedMark {
                point: clamped,
                position_pct: value_to_pct(clamped, min, max),
                mark: m.clone(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.point.total_cmp(&b.point));
    out
}

fn snap_percent_to_value(
    pct: f32,
    min: f32,
    max: f32,
    step: SliderStep,
    precision: usize,
    marks: &[ResolvedMark],
) -> f32 {
    let clamped_pct = if pct.is_finite() {
        pct.clamp(0.0, 100.0)
    } else {
        0.0
    };
    let span = max - min;
    if span <= EPS {
        return min;
    }

    match step {
        SliderStep::Mark => {
            if marks.is_empty() {
                return if clamped_pct <= 50.0 { min } else { max };
            }
            marks
                .iter()
                .min_by(|a, b| {
                    (a.position_pct - clamped_pct)
                        .abs()
                        .total_cmp(&(b.position_pct - clamped_pct).abs())
                })
                .map_or(min, |m| m.point)
        }
        SliderStep::Number(st) => {
            if st <= EPS {
                return round_to_precision(min + (clamped_pct / 100.0) * span, precision);
            }
            let full_steps = ((span / st) + EPS).floor();
            if full_steps <= 0.0 {
                return if clamped_pct < 50.0 { min } else { max };
            }
            let full_range_pct = ((full_steps * st) / span) * 100.0;
            let threshold = full_range_pct + (100.0 - full_range_pct) * 0.5;
            let raw = if clamped_pct < full_range_pct {
                let value_between = full_range_pct / full_steps;
                let steps = (clamped_pct / value_between).round();
                min + steps * st
            } else if clamped_pct < threshold {
                min + full_steps * st
            } else {
                max
            };
            clamp_value(round_to_precision(raw, precision), min, max)
        }
    }
}

fn step_value(
    current: f32,
    stride: i32,
    min: f32,
    max: f32,
    step: SliderStep,
    precision: usize,
    marks: &[ResolvedMark],
) -> f32 {
    match step {
        SliderStep::Mark => {
            if marks.is_empty() || stride == 0 {
                return current;
            }
            let abs_stride = stride.unsigned_abs() as usize;
            if stride > 0 {
                if let Some(start_idx) = marks.iter().position(|m| m.point > current + EPS) {
                    let target_idx = (start_idx + abs_stride - 1).min(marks.len() - 1);
                    return marks[target_idx].point;
                }
                current
            } else {
                if let Some(start_idx) = marks.iter().rposition(|m| m.point < current - EPS) {
                    let target_idx = start_idx.saturating_sub(abs_stride - 1);
                    return marks[target_idx].point;
                }
                current
            }
        }
        SliderStep::Number(st) => {
            if st <= EPS {
                return current;
            }
            let target = current + (stride as f32) * st;
            let pct = value_to_pct(target, min, max);
            snap_percent_to_value(pct, min, max, step, precision, marks)
        }
    }
}

fn choose_closest_thumb(first: f32, second: f32, target: f32) -> u8 {
    let (lo, hi) = ordered_pair(first, second);
    let pick_min = (lo - target).abs() < (hi - target).abs();
    if pick_min {
        if first <= second { 0 } else { 1 }
    } else if first > second {
        0
    } else {
        1
    }
}

fn compute_stops(
    min: f32,
    max: f32,
    step: SliderStep,
    range: bool,
    first_val: f32,
    min_val: f32,
    max_val: f32,
) -> Vec<f32> {
    let st = match step {
        SliderStep::Number(v) if v > EPS => v,
        _ => return Vec::new(),
    };
    let span = max - min;
    if span <= EPS {
        return Vec::new();
    }
    let stop_count = (span / st).ceil() as usize;
    if stop_count <= 1 || stop_count > MAX_RENDERED_STOPS {
        return Vec::new();
    }
    let step_pct = (100.0 * st) / span;
    let min_pct = value_to_pct(min_val, min, max);
    let max_pct = value_to_pct(max_val, min, max);
    let cur_pct = value_to_pct(first_val, min, max);

    (1..stop_count)
        .map(|i| (i as f32) * step_pct)
        .filter(|&p| {
            if range {
                p < min_pct - EPS || p > max_pct + EPS
            } else {
                p > cur_pct + EPS
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::types::hex;
    use rune::col;

    fn el_info<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> rune::ElementInfo {
        h.runtime()
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
    }

    #[test]
    fn math_helpers_precision_stops_and_mark_snapping() {
        assert_eq!(compute_precision(0.0, 100.0, SliderStep::Number(1.0)), 0);
        assert_eq!(compute_precision(0.0, 1.0, SliderStep::Number(0.05)), 2);
        assert_eq!(format_number(30.0, 0), "30");
        assert_eq!(format_number(0.50, 2), "0.5");

        let stops = compute_stops(0.0, 100.0, SliderStep::Number(25.0), false, 25.0, 0.0, 25.0);
        assert_eq!(stops, vec![50.0, 75.0]);

        let range_stops = compute_stops(0.0, 10.0, SliderStep::Number(2.0), true, 4.0, 4.0, 8.0);
        assert_eq!(range_stops, vec![20.0]);

        let marks = resolve_sorted_marks(
            &[
                (100.0, SliderMark::new("100")),
                (0.0, SliderMark::new("0")),
                (37.0, SliderMark::new("37")),
                (150.0, SliderMark::new("out")),
            ],
            0.0,
            100.0,
        );
        assert_eq!(marks.len(), 3);
        assert_eq!(snap_percent_to_value(31.0, 0.0, 100.0, SliderStep::Mark, 0, &marks), 37.0);
        assert_eq!(step_value(37.0, 1, 0.0, 100.0, SliderStep::Mark, 0, &marks), 100.0);
        assert_eq!(step_value(37.0, -1, 0.0, 100.0, SliderStep::Mark, 0, &marks), 0.0);
    }

    #[test]
    fn uncontrolled_single_slider_click_keyboard_and_borderless_ring() {
        #[derive(Default)]
        struct S {
            last_change: Option<f32>,
        }

        let mut h = RuneTestHarness::new(
            S::default(),
            |_s, cx| {
                col().padding(24.0).w_full().child(
                    Slider::new()
                        .key("sl")
                        .default_value(20.0)
                        .step(10.0)
                        .show_stops(true)
                        .show_tooltip(false)
                        .on_change(|st: &mut S, v, _| st.last_change = Some(v))
                        .build(cx),
                )
            },
            (420.0, 140.0),
        );
        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();

        // ConcentricRing thumb must NEVER use circular `.border(...)`.
        let outer = el_info(&h, "sl/thumb-ring/0");
        let inner = el_info(&h, "sl/thumb-ring/0/inner");
        assert!(outer.border_color.is_none());
        assert!(inner.border_color.is_none());
        assert_eq!(outer.rect[2], THUMB_OUTER_SIZE);
        assert_eq!(inner.rect[2], THUMB_OUTER_SIZE - 2.0 * THUMB_STROKE_PX);

        // Click runway at ~60% -> snaps to 60.0.
        let rw = el_info(&h, "sl/runway").rect;
        h.click_at(rw[0] + rw[2] * 0.60, rw[1] + rw[3] * 0.5);
        assert_eq!(h.state().last_change, Some(60.0));

        // Focus thumb and step via keyboard ArrowRight (+10), PageUp (+40 capped at 100), Home (0).
        h.click_key("sl/thumb/0");
        h.press_key(Key::Right);
        assert_eq!(h.state().last_change, Some(70.0));
        h.press_key(Key::PageUp);
        assert_eq!(h.state().last_change, Some(100.0));
        h.press_key(Key::Home);
        assert_eq!(h.state().last_change, Some(0.0));
        h.press_key(Key::End);
        assert_eq!(h.state().last_change, Some(100.0));
        assert!(
            !h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("sl/thumb/0") && e.focus_visible),
            "mouse click on slider thumb must not show sticky focus ring"
        );
    }

    #[test]
    fn thumb_drag_1to1_and_escape_rollback_single_and_range() {
        struct S {
            val: f32,
            input_val: f32,
            committed: usize,
            range: (f32, f32),
            range_committed: usize,
        }

        let mut h = RuneTestHarness::new(
            S {
                val: 30.0,
                input_val: 30.0,
                committed: 0,
                range: (20.0, 80.0),
                range_committed: 0,
            },
            |s, cx| {
                col()
                    .padding(30.0)
                    .gap(28.0)
                    .w_full()
                    .child(
                        Slider::new()
                            .key("single")
                            .value(s.val)
                            .show_tooltip(false)
                            .on_input(|st: &mut S, v, _| {
                                st.input_val = v;
                                st.val = v;
                            })
                            .on_change(|st: &mut S, v, _| {
                                st.val = v;
                                st.committed += 1;
                            })
                            .build(cx),
                    )
                    .child(
                        Slider::new()
                            .key("rng")
                            .range_value(s.range.0, s.range.1)
                            .show_tooltip(false)
                            .on_range_input(|st: &mut S, r, _| st.range = r)
                            .on_range_change(|st: &mut S, r, _| {
                                st.range = r;
                                st.range_committed += 1;
                            })
                            .build(cx),
                    )
            },
            (460.0, 220.0),
        );

        let rw = el_info(&h, "single/runway").rect;
        // Drag single thumb right by 50% of runway width, then cancel with Escape.
        h.drag_and_cancel_with_escape("single/thumb/0", (rw[2] * 0.5, 0.0), 4);
        assert!(
            (h.state().val - 30.0).abs() < 0.01 && (h.state().input_val - 30.0).abs() < 0.01,
            "Escape must roll back single slider to 30.0, got val={}, input_val={}",
            h.state().val,
            h.state().input_val
        );
        assert_eq!(h.state().committed, 0, "Escape rollback must not fire on_change");

        // Now drag single thumb right by 40% and commit normally -> 70.0.
        h.drag_key("single/thumb/0", (rw[2] * 0.4, 0.0), 4);
        assert!(
            (h.state().val - 70.0).abs() <= 1.0,
            "expected ~70.0, got {}",
            h.state().val
        );
        assert_eq!(h.state().committed, 1);

        // Drag range start thumb right by 30%, then Escape rolls back to (20, 80).
        let rrw = el_info(&h, "rng/runway").rect;
        h.drag_and_cancel_with_escape("rng/thumb/0", (rrw[2] * 0.3, 0.0), 4);
        assert_eq!(h.state().range, (20.0, 80.0));
        assert_eq!(h.state().range_committed, 0);

        // Commit drag of start thumb right by 20% -> (40, 80).
        h.drag_key("rng/thumb/0", (rrw[2] * 0.2, 0.0), 4);
        assert!(
            (h.state().range.0 - 40.0).abs() <= 1.0 && (h.state().range.1 - 80.0).abs() <= 0.1,
            "got {:?}",
            h.state().range
        );
        assert_eq!(h.state().range_committed, 1);
    }

    #[test]
    fn vertical_slider_drag_and_escape_rollback() {
        struct S {
            val: f32,
        }

        let mut h = RuneTestHarness::new(
            S { val: 25.0 },
            |s, cx| {
                col().padding(30.0).child(
                    Slider::new()
                        .key("vsl")
                        .vertical(true)
                        .height(200.0)
                        .value(s.val)
                        .show_tooltip(false)
                        .on_input(|st: &mut S, v, _| st.val = v)
                        .on_change(|st: &mut S, v, _| st.val = v)
                        .build(cx),
                )
            },
            (200.0, 280.0),
        );

        // Moving UP (-100px out of 200px) increases value from 25 -> 75.
        h.drag_and_cancel_with_escape("vsl/thumb/0", (0.0, -100.0), 4);
        assert!((h.state().val - 25.0).abs() < 0.01);

        h.drag_key("vsl/thumb/0", (0.0, -100.0), 4);
        assert!(
            (h.state().val - 75.0).abs() <= 1.0,
            "expected ~75.0 moving up, got {}",
            h.state().val
        );
    }

    #[test]
    fn disabled_blocks_interaction_and_input_controls_step_and_marks_jump() {
        struct S {
            dis_val: f32,
            inp_val: f32,
            mark_val: f32,
        }

        let mut h = RuneTestHarness::new(
            S {
                dis_val: 40.0,
                inp_val: 10.0,
                mark_val: 0.0,
            },
            |s, cx| {
                col()
                    .padding(20.0)
                    .gap(20.0)
                    .w_full()
                    .child(
                        Slider::new()
                            .key("dis")
                            .value(s.dis_val)
                            .disabled(true)
                            .show_tooltip(false)
                            .on_input(|st: &mut S, v, _| st.dis_val = v)
                            .build(cx),
                    )
                    .child(
                        Slider::new()
                            .key("inp")
                            .value(s.inp_val)
                            .step(5.0)
                            .show_input(true)
                            .show_tooltip(false)
                            .on_change(|st: &mut S, v, _| st.inp_val = v)
                            .build(cx),
                    )
                    .child(
                        Slider::new()
                            .key("mk")
                            .value(s.mark_val)
                            .step_mark()
                            .show_tooltip(false)
                            .marks([
                                (0.0, SliderMark::new("0°C")),
                                (37.0, SliderMark::new("37°C").color(hex(0x1989FA))),
                                (100.0, SliderMark::new("100°C")),
                            ])
                            .on_change(|st: &mut S, v, _| st.mark_val = v)
                            .build(cx),
                    )
            },
            (520.0, 260.0),
        );

        let dis_rw = el_info(&h, "dis/runway").rect;
        h.click_at(dis_rw[0] + dis_rw[2] * 0.9, dis_rw[1] + dis_rw[3] * 0.5);
        assert_eq!(h.state().dis_val, 40.0);

        h.click_key("inp/input/inc");
        assert_eq!(h.state().inp_val, 15.0);
        h.click_key("inp/input/dec");
        assert_eq!(h.state().inp_val, 10.0);

        h.click_key("mk/mark/1");
        assert_eq!(h.state().mark_val, 37.0);

        // Static slider page settles to 0 FPS idle.
        h.pump_until_idle(1.0 / 60.0, 20);
        assert!(!h.animating() && h.next_wake().is_none(), "Slider must remain 0 FPS idle when static");
    }
}
