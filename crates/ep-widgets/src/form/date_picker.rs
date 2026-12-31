//! Element Plus `2.14.10` `DatePicker` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/date-picker/`,
//! `.ref/element-plus/packages/theme-chalk/src/date-picker.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/date-picker/{picker,picker-panel,date-range-picker,date-table,month-table,quarter-table,year-table}.scss`.
//!
//! Self-contained form widget built on `ep_tokens::calendar::{CalendarDate, TimeValue}`,
//! `ep_primitives::primitives::{FieldChrome, FieldClearButton, IconSource, MotionPrimitives,
//! PartModifiers, PopperFrame, PopupDismiss}`, and `WidgetStore` (zero `thread_local!`,
//! zero `crate::data::*`, zero `crate::form::date_picker_panel`).

use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, EditLens, El, HasPopup, Key, KeyEvent, KeyHandler, Live, StateAccess,
    TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{
    ARROW_LEFT, ARROW_RIGHT, CALENDAR, D_ARROW_LEFT, D_ARROW_RIGHT, ElIcon,
};
use ep_primitives::ime::{TextEditSlotState, read_slot_state};
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, MotionPrimitives, PartModifiers, PopperFrame,
    PopupDismiss, PopupWidthMode,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::calendar::{CalendarDate, TimeValue};
use ep_tokens::locale::DatepickerLocale;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

const SINGLE_PANEL_WIDTH: f32 = 322.0;
const SINGLE_CONTENT_WIDTH: f32 = 292.0;
const SIDEBAR_WIDTH: f32 = 110.0;
const DUAL_PANEL_WIDTH: f32 = 646.0;
const DEFAULT_SINGLE_TRIGGER_WIDTH: f32 = 220.0;
const DEFAULT_DATERANGE_TRIGGER_WIDTH: f32 = 350.0;
const DEFAULT_MONTHRANGE_TRIGGER_WIDTH: f32 = 300.0;
const DEFAULT_QUARTERRANGE_TRIGGER_WIDTH: f32 = 300.0;
const DEFAULT_YEARRANGE_TRIGGER_WIDTH: f32 = 300.0;
const DEFAULT_SINGLE_PANEL_RANGE_WIDTH: f32 = 300.0;
const POPUP_GAP_ARROW: f32 = 6.0;
const POPUP_GAP_PLAIN: f32 = 4.0;
const DAY_CELL_HEIGHT: f32 = 34.0;
const DAY_PILL_SIZE: f32 = 24.0;
const PERIOD_CELL_HEIGHT: f32 = 48.0;
const PERIOD_PILL_HEIGHT: f32 = 36.0;

/// Callback invoked when the selected [`DatePickerValue`] changes.
pub type DatePickerChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&DatePickerValue>, &mut Tx)>;
/// Callback invoked when the popup open state changes.
pub type DatePickerOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Callback invoked when a clear button resets the value.
pub type DatePickerClearFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
/// Predicate marking dates that cannot be selected.
pub type DatePickerDisabledDateFn = Rc<dyn Fn(CalendarDate) -> bool>;
/// Custom cell renderer `(cx, cell_info) -> El` matching Element Plus `#default="cell"`.
pub type DatePickerCellRendererFn = Rc<dyn Fn(&UiCtx, &DatePickerCellInfo) -> El>;

/// Selection mode of [`DatePicker`] matching Element Plus `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DatePickerType {
    #[default]
    Date,
    Dates,
    Week,
    Month,
    Months,
    Quarter,
    Quarters,
    Year,
    Years,
    DateRange,
    MonthRange,
    QuarterRange,
    YearRange,
}

impl DatePickerType {
    #[inline]
    pub const fn is_range(self) -> bool {
        matches!(
            self,
            Self::DateRange | Self::MonthRange | Self::QuarterRange | Self::YearRange
        )
    }

    #[inline]
    pub const fn is_multiple(self) -> bool {
        matches!(self, Self::Dates | Self::Months | Self::Quarters | Self::Years)
    }

    #[inline]
    pub const fn is_week(self) -> bool {
        matches!(self, Self::Week)
    }

    #[inline]
    pub const fn is_day_grid(self) -> bool {
        matches!(self, Self::Date | Self::Dates | Self::Week | Self::DateRange)
    }

    #[inline]
    pub const fn is_month_grid(self) -> bool {
        matches!(self, Self::Month | Self::Months | Self::MonthRange)
    }

    #[inline]
    pub const fn is_quarter_grid(self) -> bool {
        matches!(self, Self::Quarter | Self::Quarters | Self::QuarterRange)
    }

    #[inline]
    pub const fn is_year_grid(self) -> bool {
        matches!(self, Self::Year | Self::Years | Self::YearRange)
    }

    /// Default dayjs display format pattern for this picker type.
    pub const fn default_format(self) -> &'static str {
        match self {
            Self::Date | Self::Dates | Self::DateRange => "YYYY-MM-DD",
            Self::Week => "YYYY-[W]ww",
            Self::Month | Self::Months | Self::MonthRange => "YYYY-MM",
            Self::Quarter | Self::Quarters | Self::QuarterRange => "YYYY-[Q]Q",
            Self::Year | Self::Years | Self::YearRange => "YYYY",
        }
    }

    fn default_trigger_width(self, single_panel: bool) -> f32 {
        if self.is_range() && single_panel {
            return DEFAULT_SINGLE_PANEL_RANGE_WIDTH;
        }
        match self {
            Self::DateRange => DEFAULT_DATERANGE_TRIGGER_WIDTH,
            Self::MonthRange => DEFAULT_MONTHRANGE_TRIGGER_WIDTH,
            Self::QuarterRange => DEFAULT_QUARTERRANGE_TRIGGER_WIDTH,
            Self::YearRange => DEFAULT_YEARRANGE_TRIGGER_WIDTH,
            _ => DEFAULT_SINGLE_TRIGGER_WIDTH,
        }
    }
}

/// Selected value emitted and stored by [`DatePicker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DatePickerValue {
    /// Single date, week start, month anchor, quarter anchor, or year anchor.
    Single(CalendarDate),
    /// Multiple selected dates/months/quarters/years.
    Multiple(Vec<CalendarDate>),
    /// Inclusive `[start, end]` range value.
    Range(CalendarDate, CalendarDate),
}

impl DatePickerValue {
    /// Formats this value using a dayjs-compatible pattern (or `"x"` / `"X"` Unix timestamps).
    pub fn format_with(
        &self,
        pattern: &str,
        default_time: Option<(TimeValue, Option<TimeValue>)>,
    ) -> String {
        let start_time = default_time.map(|(t, _)| t);
        let end_time = default_time.and_then(|(s, e)| e.or(Some(s)));
        match self {
            Self::Single(d) => format_date_with_value_format(*d, pattern, start_time),
            Self::Multiple(list) => list
                .iter()
                .map(|d| format_date_with_value_format(*d, pattern, start_time))
                .collect::<Vec<_>>()
                .join(", "),
            Self::Range(a, b) => format!(
                "{} ~ {}",
                format_date_with_value_format(*a, pattern, start_time),
                format_date_with_value_format(*b, pattern, end_time)
            ),
        }
    }

    /// Returns the primary anchor date used to position the calendar view.
    pub fn anchor_date(&self) -> Option<CalendarDate> {
        match self {
            Self::Single(d) => Some(*d),
            Self::Multiple(list) => list.first().copied(),
            Self::Range(start, _) => Some(*start),
        }
    }

    /// Returns `true` when this value represents no selected entries.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Multiple(list) => list.is_empty(),
            Self::Single(_) | Self::Range(_, _) => false,
        }
    }
}

/// Formats a [`CalendarDate`] using a dayjs pattern or Unix timestamp token (`"x"` ms / `"X"` s).
pub fn format_date_with_value_format(
    date: CalendarDate,
    pattern: &str,
    time: Option<TimeValue>,
) -> String {
    let t = time.unwrap_or_default();
    let secs = date.to_days() * 86_400 + i64::from(t.to_seconds());
    match pattern {
        "x" => (secs * 1_000).to_string(),
        "X" => secs.to_string(),
        _ => date.format_pattern(pattern, time),
    }
}

/// Formats a date for display in the trigger input, honoring locale week ordinals (`wo`/`ww`)
/// in a single pass so bracketed literals never get re-expanded.
fn format_display_date(
    date: CalendarDate,
    pattern: &str,
    time: Option<TimeValue>,
    dp: &DatepickerLocale,
) -> String {
    if pattern == "x" || pattern == "X" {
        return format_date_with_value_format(date, pattern, time);
    }
    let tv = time.unwrap_or_default();
    let week = date.week_of_year_with(dp.first_day_of_week);
    let ord = match week % 100 {
        11..=13 => "th",
        _ => match week % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    let mut out = String::with_capacity(pattern.len() + 8);
    let bytes = pattern.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'['
            && let Some(end_rel) = pattern[i + 1..].find(']')
        {
            out.push_str(&pattern[i + 1..i + 1 + end_rel]);
            i += end_rel + 2;
            continue;
        }
        let rest = &pattern[i..];
        if rest.starts_with("YYYY") {
            out.push_str(&format!("{:04}", date.year));
            i += 4;
        } else if rest.starts_with("YY") {
            out.push_str(&format!("{:02}", date.year.rem_euclid(100)));
            i += 2;
        } else if rest.starts_with("MMM") {
            out.push_str(CalendarDate::month_name(date.month));
            i += 3;
        } else if rest.starts_with("MM") {
            out.push_str(&format!("{:02}", date.month));
            i += 2;
        } else if rest.starts_with('M') {
            out.push_str(&date.month.to_string());
            i += 1;
        } else if rest.starts_with("DD") {
            out.push_str(&format!("{:02}", date.day));
            i += 2;
        } else if rest.starts_with('D') {
            out.push_str(&date.day.to_string());
            i += 1;
        } else if rest.starts_with("ww") {
            out.push_str(&format!("{week:02}"));
            i += 2;
        } else if rest.starts_with("wo") {
            out.push_str(&format!("{week}{ord}"));
            i += 2;
        } else if rest.starts_with('Q') {
            out.push_str(&date.quarter().to_string());
            i += 1;
        } else if rest.starts_with("HH") {
            out.push_str(&format!("{:02}", tv.hour));
            i += 2;
        } else if rest.starts_with("mm") {
            out.push_str(&format!("{:02}", tv.minute));
            i += 2;
        } else if rest.starts_with("ss") {
            out.push_str(&format!("{:02}", tv.second));
            i += 2;
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Quick-selection shortcut displayed in the left sidebar of [`DatePicker`].
#[derive(Clone)]
pub struct DatePickerShortcut {
    pub text: String,
    value: Rc<dyn Fn() -> DatePickerValue>,
}

impl DatePickerShortcut {
    /// Creates a shortcut selecting a fixed single date.
    pub fn single(text: impl Into<String>, date: CalendarDate) -> Self {
        Self {
            text: text.into(),
            value: Rc::new(move || DatePickerValue::Single(date)),
        }
    }

    /// Creates a shortcut computing a single date lazily on click.
    pub fn single_fn(
        text: impl Into<String>,
        f: impl Fn() -> CalendarDate + 'static,
    ) -> Self {
        Self {
            text: text.into(),
            value: Rc::new(move || DatePickerValue::Single(f())),
        }
    }

    /// Creates a shortcut selecting a fixed date range.
    pub fn range(text: impl Into<String>, start: CalendarDate, end: CalendarDate) -> Self {
        Self {
            text: text.into(),
            value: Rc::new(move || DatePickerValue::Range(start, end)),
        }
    }

    /// Creates a shortcut computing a date range lazily on click.
    pub fn range_fn(
        text: impl Into<String>,
        f: impl Fn() -> (CalendarDate, CalendarDate) + 'static,
    ) -> Self {
        Self {
            text: text.into(),
            value: Rc::new(move || {
                let (s, e) = f();
                DatePickerValue::Range(s, e)
            }),
        }
    }

    /// Evaluates this shortcut's target value.
    pub fn resolve(&self) -> DatePickerValue {
        (self.value)()
    }
}

/// Metadata passed to a custom [`DatePicker::cell_renderer`].
#[derive(Clone, Debug)]
pub struct DatePickerCellInfo {
    pub date: CalendarDate,
    pub text: String,
    /// Zero-based index for month (`0..11`), quarter (`0..3`), or year (`year - 1` style display).
    /// For day/week cells, this is the 1-based day of month (`1..=31`).
    pub index: u32,
    pub is_current: bool,
    pub is_today: bool,
    pub is_in_range: bool,
    pub is_start: bool,
    pub is_end: bool,
    pub is_prev_month: bool,
    pub is_next_month: bool,
    pub is_disabled: bool,
    pub picker_type: DatePickerType,
}

/// Semantic sub-parts of [`DatePicker`] customizable via [`PartModifiers<DatePickerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DatePickerPart {
    Root,
    Trigger,
    Prefix,
    Input,
    Separator,
    ClearButton,
    Popup,
    Sidebar,
    Shortcut,
    Header,
    Grid,
    Cell,
    Footer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PanelView {
    #[default]
    Primary,
    Months,
    Years,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DatePickerState {
    initialized: bool,
    open: bool,
    value: Option<DatePickerValue>,
    panel_view: PanelView,
    left_cursor: Option<CalendarDate>,
    right_cursor: Option<CalendarDate>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    last_synced_display: String,
    editing: bool,
}

/// Wrapper storing a `Live<[f32; 4]>` trigger rect inside `WidgetStore` for zero-rebuild
/// `PopupDismiss::attach_outside_press` protection.
#[derive(Clone)]
struct TriggerRectLive(Live<[f32; 4]>);

impl Default for TriggerRectLive {
    fn default() -> Self {
        Self(Live::new([0.0; 4]))
    }
}

/// Shared runtime callbacks and flags threaded through popup builders.
#[derive(Clone)]
struct PickerRuntime {
    store: WidgetStore,
    scope: String,
    key: String,
    trigger_key: String,
    picker_type: DatePickerType,
    value_controlled: bool,
    open_controlled: bool,
    unlink_panels: bool,
    single_panel: bool,
    disabled_date: Option<DatePickerDisabledDateFn>,
    cell_renderer: Option<DatePickerCellRendererFn>,
    prev_year_icon: IconSource,
    next_year_icon: IconSource,
    prev_month_icon: IconSource,
    next_month_icon: IconSource,
    on_change: Option<DatePickerChangeFn>,
    on_open_change: Option<DatePickerOpenChangeFn>,
    first_day_of_week: u8,
    today: CalendarDate,
    motion: bool,
}

/// Element Plus `2.14.10` `DatePicker` supporting single dates, weeks, months, quarters,
/// years, multiple selection, and linked/unlinked/single-panel ranges.
pub struct DatePicker {
    key: String,
    picker_type: DatePickerType,
    value: Option<DatePickerValue>,
    value_controlled: bool,
    default_model_value: Option<DatePickerValue>,
    default_view_value: Option<(CalendarDate, Option<CalendarDate>)>,
    default_time: Option<(TimeValue, Option<TimeValue>)>,
    placeholder: Option<String>,
    start_placeholder: Option<String>,
    end_placeholder: Option<String>,
    range_separator: Option<String>,
    format: Option<String>,
    value_format: Option<String>,
    shortcuts: Vec<DatePickerShortcut>,
    disabled_date: Option<DatePickerDisabledDateFn>,
    clearable: bool,
    disabled: bool,
    readonly: bool,
    editable: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    width: Option<f32>,
    placement: Placement,
    show_arrow: bool,
    unlink_panels: bool,
    single_panel: bool,
    show_week_number: bool,
    prefix_icon: Option<IconSource>,
    prefix_el: Option<El>,
    clear_icon: Option<IconSource>,
    prev_year_icon: Option<IconSource>,
    next_year_icon: Option<IconSource>,
    prev_month_icon: Option<IconSource>,
    next_month_icon: Option<IconSource>,
    cell_renderer: Option<DatePickerCellRendererFn>,
    default_open: bool,
    open: Option<bool>,
    on_change: Option<DatePickerChangeFn>,
    on_open_change: Option<DatePickerOpenChangeFn>,
    on_clear: Option<DatePickerClearFn>,
    parts: PartModifiers<DatePickerPart>,
}

impl DatePicker {
    /// Creates a new [`DatePicker`] keyed at `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            picker_type: DatePickerType::Date,
            value: None,
            value_controlled: false,
            default_model_value: None,
            default_view_value: None,
            default_time: None,
            placeholder: None,
            start_placeholder: None,
            end_placeholder: None,
            range_separator: None,
            format: None,
            value_format: None,
            shortcuts: Vec::new(),
            disabled_date: None,
            clearable: true,
            disabled: false,
            readonly: false,
            editable: true,
            size: None,
            variant: Variant::Outlined,
            status: None,
            width: None,
            placement: Placement::BottomStart,
            show_arrow: true,
            unlink_panels: false,
            single_panel: false,
            show_week_number: false,
            prefix_icon: None,
            prefix_el: None,
            clear_icon: None,
            prev_year_icon: None,
            next_year_icon: None,
            prev_month_icon: None,
            next_month_icon: None,
            cell_renderer: None,
            default_open: false,
            open: None,
            on_change: None,
            on_open_change: None,
            on_clear: None,
            parts: PartModifiers::default(),
        }
    }

    pub fn picker_type(mut self, ty: DatePickerType) -> Self {
        self.picker_type = ty;
        self
    }

    /// Sets a controlled [`DatePickerValue`] (`v-model`).
    pub fn value(mut self, value: DatePickerValue) -> Self {
        self.value = Some(value);
        self.value_controlled = true;
        self
    }

    /// Sets a controlled optional [`DatePickerValue`] (`None` keeps the picker empty).
    pub fn value_opt(mut self, value: Option<DatePickerValue>) -> Self {
        self.value = value;
        self.value_controlled = true;
        self
    }

    /// Sets a controlled single date value.
    pub fn date(self, date: CalendarDate) -> Self {
        self.value(DatePickerValue::Single(date))
    }

    /// Sets a controlled range value.
    pub fn range(self, start: CalendarDate, end: CalendarDate) -> Self {
        self.value(DatePickerValue::Range(start, end))
    }

    /// Sets the initial uncontrolled selected value.
    pub fn default_model_value(mut self, value: DatePickerValue) -> Self {
        self.default_model_value = Some(value);
        self
    }

    /// Sets the initial uncontrolled single date value.
    pub fn default_date(self, date: CalendarDate) -> Self {
        self.default_model_value(DatePickerValue::Single(date))
    }

    /// Sets the initial uncontrolled range value.
    pub fn default_range(self, start: CalendarDate, end: CalendarDate) -> Self {
        self.default_model_value(DatePickerValue::Range(start, end))
    }

    /// Sets the default calendar view anchor date when no value is selected (`:default-value`).
    pub fn default_value(mut self, anchor: CalendarDate) -> Self {
        self.default_view_value = Some((anchor, None));
        self
    }

    /// Sets default calendar view anchor dates for both panels in range mode.
    pub fn default_value_pair(mut self, start: CalendarDate, end: CalendarDate) -> Self {
        self.default_view_value = Some((start, Some(end)));
        self
    }

    /// Sets default time applied when formatting with time tokens (`HH:mm:ss`, `x`, `X`).
    pub fn default_time(mut self, time: TimeValue) -> Self {
        self.default_time = Some((time, None));
        self
    }

    /// Sets default start/end times for range pickers (`:default-time="[t1, t2]"`).
    pub fn default_time_pair(mut self, start: TimeValue, end: TimeValue) -> Self {
        self.default_time = Some((start, Some(end)));
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn start_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.start_placeholder = Some(placeholder.into());
        self
    }

    pub fn end_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.end_placeholder = Some(placeholder.into());
        self
    }

    pub fn range_separator(mut self, sep: impl Into<String>) -> Self {
        self.range_separator = Some(sep.into());
        self
    }

    pub fn format(mut self, fmt: impl Into<String>) -> Self {
        self.format = Some(fmt.into());
        self
    }

    pub fn value_format(mut self, fmt: impl Into<String>) -> Self {
        self.value_format = Some(fmt.into());
        self
    }

    pub fn shortcut(mut self, shortcut: DatePickerShortcut) -> Self {
        self.shortcuts.push(shortcut);
        self
    }

    pub fn shortcuts(mut self, shortcuts: impl IntoIterator<Item = DatePickerShortcut>) -> Self {
        self.shortcuts.extend(shortcuts);
        self
    }

    pub fn disabled_date(mut self, f: impl Fn(CalendarDate) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(f));
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    pub fn unlink_panels(mut self, unlink: bool) -> Self {
        self.unlink_panels = unlink;
        self
    }

    pub fn single_panel(mut self, single: bool) -> Self {
        self.single_panel = single;
        self
    }

    pub fn show_week_number(mut self, show: bool) -> Self {
        self.show_week_number = show;
        self
    }

    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix_icon = Some(icon.into());
        self
    }

    pub fn prefix(mut self, el: El) -> Self {
        self.prefix_el = Some(el);
        self
    }

    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = Some(icon.into());
        self
    }

    pub fn prev_year_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prev_year_icon = Some(icon.into());
        self
    }

    pub fn next_year_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.next_year_icon = Some(icon.into());
        self
    }

    pub fn prev_month_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prev_month_icon = Some(icon.into());
        self
    }

    pub fn next_month_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.next_month_icon = Some(icon.into());
        self
    }

    pub fn cell_renderer(
        mut self,
        f: impl Fn(&UiCtx, &DatePickerCellInfo) -> El + 'static,
    ) -> Self {
        self.cell_renderer = Some(Rc::new(f));
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn on_change_any(
        mut self,
        f: impl Fn(Option<&DatePickerValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    pub fn on_change_handler(mut self, handler: DatePickerChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    pub fn on_open_change_handler(mut self, handler: DatePickerOpenChangeFn) -> Self {
        self.on_open_change = Some(handler);
        self
    }

    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    pub fn part(
        mut self,
        part: DatePickerPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Formats the active value using `value_format` if set, otherwise `format` or the type default.
    pub fn format_effective(
        value: &DatePickerValue,
        picker_type: DatePickerType,
        format: Option<&str>,
        value_format: Option<&str>,
        default_time: Option<(TimeValue, Option<TimeValue>)>,
    ) -> String {
        let pat = value_format
            .or(format)
            .unwrap_or_else(|| picker_type.default_format());
        value.format_with(pat, default_time)
    }

    /// Builds the Element Plus `DatePicker` element and pushes its floating popup when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let dp = &locale.datepicker;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let input_key = format!("{key}/input");
        let rect_cache_key = format!("{key}/__trigger_rect");

        let size = self.size.unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = self.disabled || cx.field_disabled();
        let readonly = self.readonly;
        let is_range = self.picker_type.is_range();
        let is_multiple = self.picker_type.is_multiple();
        let open_controlled = self.open.is_some();
        let today = CalendarDate::today();

        // Initialize or load state from WidgetStore.
        let mut state = store
            .get::<DatePickerState>(&scope, &key)
            .unwrap_or_default();
        if !state.initialized {
            state.initialized = true;
            state.open = self.default_open;
            if !self.value_controlled {
                state.value = self.default_model_value.clone();
            }
            let (l, r) = initial_cursors(
                self.picker_type,
                self.value.as_ref().or(state.value.as_ref()),
                self.default_view_value,
                today,
            );
            state.left_cursor = Some(l);
            state.right_cursor = Some(r);
            store.set_silent(&scope, &key, state.clone());
        }

        let current_val = if self.value_controlled {
            self.value.clone()
        } else {
            state.value.clone()
        };
        let is_open = if disabled || readonly {
            false
        } else {
            self.open.unwrap_or(state.open)
        };
        let has_value = current_val.as_ref().is_some_and(|v| !v.is_empty());

        let (default_left, default_right) = initial_cursors(
            self.picker_type,
            current_val.as_ref(),
            self.default_view_value,
            today,
        );
        let left_cursor = normalize_cursor(
            self.picker_type,
            state.left_cursor.unwrap_or(default_left),
        );
        let right_cursor = if self.unlink_panels && !self.single_panel {
            normalize_cursor(
                self.picker_type,
                state.right_cursor.unwrap_or(default_right),
            )
        } else {
            next_panel_cursor(self.picker_type, left_cursor)
        };

        // Sync picker unfold motion.
        let enter_tween = MotionPrimitives::sync_picker_open_motion(cx, &key, is_open);

        // Resolve lazy localized strings.
        let fmt = self
            .format
            .as_deref()
            .unwrap_or_else(|| self.picker_type.default_format());
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| dp.select_date.clone());
        let start_ph = self
            .start_placeholder
            .clone()
            .unwrap_or_else(|| dp.start_date.clone());
        let end_ph = self
            .end_placeholder
            .clone()
            .unwrap_or_else(|| dp.end_date.clone());
        let separator = self
            .range_separator
            .clone()
            .unwrap_or_else(|| "-".to_owned());
        let clear_label = dp.clear.clone();

        let start_time = self.default_time.map(|(t, _)| t);
        let end_time = self.default_time.and_then(|(s, e)| e.or(Some(s)));
        let single_display = match &current_val {
            Some(DatePickerValue::Single(d)) => format_display_date(*d, fmt, start_time, dp),
            Some(DatePickerValue::Multiple(list)) if !list.is_empty() => list
                .iter()
                .map(|d| format_display_date(*d, fmt, start_time, dp))
                .collect::<Vec<_>>()
                .join(", "),
            _ => String::new(),
        };
        let (range_start_disp, range_end_disp) = match &current_val {
            Some(DatePickerValue::Range(a, b)) => (
                format_display_date(*a, fmt, start_time, dp),
                format_display_date(*b, fmt, end_time, dp),
            ),
            _ => (String::new(), String::new()),
        };

        // Cached Live rect for zero-rebuild PopupDismiss::attach_outside_press.
        let rect_live = store
            .get_or_insert_with::<TriggerRectLive>(&scope, &rect_cache_key, TriggerRectLive::default)
            .0;

        let rt_cfg = PickerRuntime {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            trigger_key: trigger_key.clone(),
            picker_type: self.picker_type,
            value_controlled: self.value_controlled,
            open_controlled,
            unlink_panels: self.unlink_panels,
            single_panel: self.single_panel,
            disabled_date: self.disabled_date.clone(),
            cell_renderer: self.cell_renderer.clone(),
            prev_year_icon: self
                .prev_year_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&D_ARROW_LEFT)),
            next_year_icon: self
                .next_year_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&D_ARROW_RIGHT)),
            prev_month_icon: self
                .prev_month_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&ARROW_LEFT)),
            next_month_icon: self
                .next_month_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&ARROW_RIGHT)),
            on_change: self.on_change.clone(),
            on_open_change: self.on_open_change.clone(),
            first_day_of_week: dp.first_day_of_week,
            today,
            motion: theme.motion,
        };

        let close_handler = make_close_handler(&rt_cfg, false);
        let escape_close = make_close_handler(&rt_cfg, true);
        let toggle_handler = make_toggle_handler(
            &rt_cfg,
            is_open,
            current_val.as_ref(),
            self.default_view_value,
        );

        // --- Trigger chrome (FieldChrome) ---
        let h = theme.size_height(size);
        let pad_x = FieldChrome::default_pad_x(size);
        let trigger_w = self
            .width
            .unwrap_or_else(|| self.picker_type.default_trigger_width(self.single_panel));
        let font_sz = match size {
            ComponentSize::Small => theme.font_size_extra_small,
            ComponentSize::Default | ComponentSize::Large => theme.font_size_base,
        };
        let tabular_font = theme.font_tabular(font_sz);
        let affix_color = FieldChrome::affix_color(theme, status, disabled);

        let prefix_node = if let Some(custom_pre) = self.prefix_el {
            el().shrink_by(0.0)
                .center_y()
                .color(affix_color)
                .child(custom_pre)
        } else {
            let ic = self
                .prefix_icon
                .unwrap_or_else(|| IconSource::from(&CALENDAR));
            el().shrink_by(0.0)
                .center_y()
                .color(affix_color)
                .child(ElIcon::new(ic).size(14.0).color(affix_color).build(cx))
        };
        let prefix_node = self
            .parts
            .apply_part(DatePickerPart::Prefix, prefix_node, theme);

        let use_pooled =
            self.editable && !disabled && !readonly && !is_range && !is_multiple && cx.has_text_edit_pool();
        let center_content = if is_range {
            let start_text = if range_start_disp.is_empty() {
                start_ph.clone()
            } else {
                range_start_disp
            };
            let end_text = if range_end_disp.is_empty() {
                end_ph.clone()
            } else {
                range_end_disp
            };
            let start_col = if current_val.is_some() && !disabled {
                theme.components.input_text_color
            } else if disabled {
                theme.disabled_text_color
            } else {
                theme.text_color_placeholder
            };
            let end_col = start_col;
            let sep_col = if disabled {
                theme.disabled_text_color
            } else {
                theme.text_color_primary
            };
            let sep_el = el()
                .shrink_by(0.0)
                .px(4.0)
                .center_y()
                .child(text(separator).font(tabular_font).color(sep_col));
            let sep_el = self
                .parts
                .apply_part(DatePickerPart::Separator, sep_el, theme);

            row()
                .grow(1.0)
                .min_w(0.0)
                .center_y()
                .child(
                    el().grow(1.0)
                        .min_w(0.0)
                        .center()
                        .child(
                            text(start_text)
                                .font(tabular_font)
                                .color(start_col)
                                .truncate()
                                .clip_x(),
                        ),
                )
                .child(sep_el)
                .child(
                    el().grow(1.0)
                        .min_w(0.0)
                        .center()
                        .child(
                            text(end_text)
                                .font(tabular_font)
                                .color(end_col)
                                .truncate()
                                .clip_x(),
                        ),
                )
        } else if use_pooled {
            let mut ed =
                cx.resolve_pooled_text_edit(&input_key, &TextEdit::new(single_display.clone()));
            if !state.editing
                && (state.last_synced_display != single_display || ed.text != single_display)
            {
                let prev_wgen = read_slot_state(&store, &scope, &input_key).map_or(0, |s| s.write_gen);
                let fresh = TextEdit::new(single_display.clone());
                store.set_silent(
                    &scope,
                    &input_key,
                    TextEditSlotState {
                        edit: fresh.clone(),
                        write_gen: prev_wgen.wrapping_add(1),
                    },
                );
                state.last_synced_display = single_display.clone();
                store.set_silent(&scope, &key, state.clone());
                ed = fresh;
            }
            let lens_opt =
                cx.pooled_text_edit_lens(&input_key, TextEdit::new(single_display.clone()));
            let mut inp = text_input(&ed, tabular_font)
                .key(input_key.clone())
                .role("textbox")
                .label(placeholder.clone())
                .single_line()
                .h_full()
                .grow(1.0)
                .min_w(0.0)
                .color(theme.components.input_text_color)
                .caret(theme.primary.base, theme.primary.base.alpha(0.22))
                .placeholder(placeholder.clone(), theme.text_color_placeholder);
            if let Some(lens) = lens_opt {
                inp = inp
                    .on_edit_handler(lens.clone())
                    .on_input_change_handler(make_input_change_handler(&rt_cfg))
                    .on_key_handler(make_input_key_handler(
                        &rt_cfg,
                        lens,
                        fmt.to_owned(),
                        escape_close.clone(),
                    ));
            }
            self.parts.apply_part(DatePickerPart::Input, inp, theme)
        } else {
            let show_text = if single_display.is_empty() {
                placeholder.clone()
            } else {
                single_display
            };
            let fg = if !has_value {
                theme.text_color_placeholder
            } else if disabled {
                theme.disabled_text_color
            } else {
                theme.components.input_text_color
            };
            let lbl_el = text(show_text)
                .font(tabular_font)
                .color(fg)
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .shrink_by(0.0)
                .clip_x();
            self.parts.apply_part(DatePickerPart::Input, lbl_el, theme)
        };

        let clear_node = if self.clearable && has_value && !disabled && !readonly {
            let clear_ic = self
                .clear_icon
                .unwrap_or_else(|| IconSource::from(&ep_primitives::icons::CIRCLE_CLOSE_FILLED));
            let on_clear_h = make_clear_handler(&rt_cfg, self.on_clear.clone());
            let btn = FieldClearButton::new(format!("{key}/clear"), clear_label)
                .icon(clear_ic)
                .size(16.0)
                .icon_size(14.0)
                .preserve_focus_on_press(true)
                .on_press(on_clear_h)
                .build(cx);
            Some(
                self.parts
                    .apply_part(DatePickerPart::ClearButton, btn, theme),
            )
        } else {
            None
        };

        let mut inner_row = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(placeholder.clone())
            .has_popup(HasPopup::Dialog)
            .expanded(is_open)
            .w(trigger_w)
            .h(h)
            .px(pad_x)
            .gap(theme.padding_xs)
            .center_y()
            .focusable(!disabled)
            .keyboard_focus_only()
            .child(prefix_node)
            .child(center_content);
        if let Some(clr) = clear_node {
            inner_row = inner_row.child(clr.shrink_by(0.0));
        }

        let mut trigger_el = FieldChrome::new(key.clone())
            .variant(self.variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .focused_opt(if is_open { Some(true) } else { None })
            .apply(inner_row, cx);

        if disabled {
            trigger_el = trigger_el.disabled(true).cursor(Cursor::NotAllowed);
        } else if readonly {
            trigger_el = trigger_el.cursor(Cursor::Default);
        } else {
            let kb_open = make_trigger_key_handler(
                &rt_cfg,
                is_open,
                current_val.as_ref(),
                self.default_view_value,
                escape_close.clone(),
            );
            trigger_el = trigger_el
                .cursor(if use_pooled {
                    Cursor::Text
                } else {
                    Cursor::Pointer
                })
                .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.0))
                .chain_on_press(toggle_handler)
                .chain_on_key_handler(kb_open);
        }

        // Compose width sync and trigger rect tracking into a single on_layout_any handler.
        let obs_store = store.clone();
        let obs_scope = scope.clone();
        let obs_tkey = trigger_key.clone();
        let obs_rect_live = rect_live.clone();
        let _ = obs_store.trigger_width(&obs_scope, &obs_tkey);
        trigger_el = trigger_el.on_layout_any(move |rect, tx| {
            obs_rect_live.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && obs_store.set_trigger_width(&obs_scope, &obs_tkey, rect[2]);
            if !(is_open && width_changed) {
                tx.live_only();
            }
        });
        trigger_el = self
            .parts
            .apply_part(DatePickerPart::Trigger, trigger_el, theme);

        // --- Floating Calendar Popup ---
        if is_open {
            let has_sidebar = !self.shortcuts.is_empty();
            let dual_panels = is_range && !self.single_panel;
            let base_w = if dual_panels {
                DUAL_PANEL_WIDTH
            } else {
                SINGLE_PANEL_WIDTH
            };
            let popup_w = base_w + if has_sidebar { SIDEBAR_WIDTH } else { 0.0 };

            let mut body_row = row().w_full().min_w(0.0);

            if has_sidebar {
                let mut sidebar = col()
                    .key(format!("{key}/sidebar"))
                    .w(SIDEBAR_WIDTH)
                    .shrink_by(0.0)
                    .pt(6.0)
                    .pb(6.0)
                    .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_light);
                for (idx, sc) in self.shortcuts.iter().enumerate() {
                    let sc_btn = build_shortcut_button(idx, sc, &rt_cfg, cx);
                    let sc_btn = self
                        .parts
                        .apply_part(DatePickerPart::Shortcut, sc_btn, theme);
                    sidebar = sidebar.child(sc_btn);
                }
                let sidebar = self
                    .parts
                    .apply_part(DatePickerPart::Sidebar, sidebar, theme);
                body_row = body_row.child(sidebar);
            }

            let panels_area = if dual_panels {
                let left_el = build_panel(
                    "left",
                    left_cursor,
                    state.panel_view,
                    current_val.as_ref(),
                    state.pending_start,
                    state.hover_date,
                    true,
                    false,
                    &rt_cfg,
                    &self.parts,
                    cx,
                );
                let right_el = build_panel(
                    "right",
                    right_cursor,
                    state.panel_view,
                    current_val.as_ref(),
                    state.pending_start,
                    state.hover_date,
                    false,
                    true,
                    &rt_cfg,
                    &self.parts,
                    cx,
                );
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(
                        el().grow(1.0)
                            .min_w(0.0)
                            .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_light)
                            .child(left_el),
                    )
                    .child(el().grow(1.0).min_w(0.0).child(right_el))
            } else {
                let panel_name = if is_range { "single" } else { "single" };
                let panel = build_panel(
                    panel_name,
                    left_cursor,
                    state.panel_view,
                    current_val.as_ref(),
                    state.pending_start,
                    state.hover_date,
                    true,
                    true,
                    &rt_cfg,
                    &self.parts,
                    cx,
                );
                el().grow(1.0).min_w(0.0).child(panel)
            };

            let mut panel_col = col().grow(1.0).min_w(0.0).child(panels_area);
            if is_multiple {
                let footer = build_multiple_footer(&rt_cfg, cx);
                let footer = self
                    .parts
                    .apply_part(DatePickerPart::Footer, footer, theme);
                panel_col = panel_col.child(footer);
            }
            body_row = body_row.child(panel_col);

            let popup_gap = if self.show_arrow {
                POPUP_GAP_ARROW
            } else {
                POPUP_GAP_PLAIN
            };
            let card = PopperFrame::new(popup_key.clone(), trigger_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .width_mode(PopupWidthMode::Fixed(popup_w))
                .padding(0.0)
                .child_gap(0.0)
                .role("dialog")
                .label(placeholder.clone())
                .arrow(self.show_arrow)
                .swallow_press(true)
                .preserve_focus_on_press(true)
                .focus_return(trigger_key.clone())
                .picker_slide_motion(enter_tween)
                .on_close(escape_close)
                .child(body_row)
                .build(cx);

            let card = self.parts.apply_part(DatePickerPart::Popup, card, theme);
            let card = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = rect_live.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                close_handler,
            );
            cx.push_popup(card);
        }

        let root = row()
            .key(format!("{key}/root"))
            .w_fit()
            .center_y()
            .child(trigger_el);
        let root = self.parts.apply_part(DatePickerPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

fn normalize_cursor(ty: DatePickerType, d: CalendarDate) -> CalendarDate {
    if ty.is_year_grid() {
        CalendarDate::new(d.decade_start(), 1, 1)
    } else if ty.is_month_grid() || ty.is_quarter_grid() {
        CalendarDate::new(d.year, 1, 1)
    } else {
        d.first_of_month()
    }
}

fn next_panel_cursor(ty: DatePickerType, left: CalendarDate) -> CalendarDate {
    if ty.is_year_grid() {
        CalendarDate::new(left.decade_start() + 10, 1, 1)
    } else if ty.is_month_grid() || ty.is_quarter_grid() {
        CalendarDate::new(left.year + 1, 1, 1)
    } else {
        left.first_of_month().add_months(1)
    }
}

fn initial_cursors(
    ty: DatePickerType,
    val: Option<&DatePickerValue>,
    default_view: Option<(CalendarDate, Option<CalendarDate>)>,
    today: CalendarDate,
) -> (CalendarDate, CalendarDate) {
    if let Some(DatePickerValue::Range(s, e)) = val {
        let l = normalize_cursor(ty, *s);
        let r_cand = normalize_cursor(ty, *e);
        let r = if r_cand > l {
            r_cand
        } else {
            next_panel_cursor(ty, l)
        };
        return (l, r);
    }
    if let Some(anchor) = val.and_then(DatePickerValue::anchor_date) {
        let l = normalize_cursor(ty, anchor);
        return (l, next_panel_cursor(ty, l));
    }
    if let Some((dv_l, dv_r)) = default_view {
        let l = normalize_cursor(ty, dv_l);
        let r = dv_r
            .map(|x| normalize_cursor(ty, x))
            .filter(|&x| x > l)
            .unwrap_or_else(|| next_panel_cursor(ty, l));
        return (l, r);
    }
    let l = normalize_cursor(ty, today);
    (l, next_panel_cursor(ty, l))
}

fn normalize_unit_date(ty: DatePickerType, d: CalendarDate, first_day_of_week: u8) -> CalendarDate {
    if ty.is_week() {
        d.start_of_week_with(first_day_of_week)
    } else if ty.is_month_grid() {
        CalendarDate::new(d.year, d.month, 1)
    } else if ty.is_quarter_grid() {
        let qm = (d.quarter().saturating_sub(1)) * 3 + 1;
        CalendarDate::new(d.year, qm, 1)
    } else if ty.is_year_grid() {
        CalendarDate::new(d.year, 1, 1)
    } else {
        d
    }
}

fn same_unit(ty: DatePickerType, a: CalendarDate, b: CalendarDate, first_day_of_week: u8) -> bool {
    if ty.is_week() {
        a.start_of_week_with(first_day_of_week) == b.start_of_week_with(first_day_of_week)
    } else if ty.is_month_grid() {
        a.year == b.year && a.month == b.month
    } else if ty.is_quarter_grid() {
        a.year == b.year && a.quarter() == b.quarter()
    } else if ty.is_year_grid() {
        a.year == b.year
    } else {
        a == b
    }
}

fn is_date_disabled(rt: &PickerRuntime, d: CalendarDate) -> bool {
    rt.disabled_date.as_ref().is_some_and(|f| f(d))
}

fn emit_open_change(rt: &PickerRuntime, mut s: StateAccess<'_>, open: bool, tx: &mut Tx) {
    if let Some(cb) = &rt.on_open_change {
        cb(s.reborrow(), open, tx);
    }
}

fn make_close_handler(rt: &PickerRuntime, focus_return: bool) -> TxHandler {
    let rt = rt.clone();
    TxHandler::from_erased(move |s, tx| {
        let mut changed = false;
        rt.store
            .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                if st.open || st.pending_start.is_some() || st.hover_date.is_some() {
                    if !rt.open_controlled {
                        st.open = false;
                    }
                    st.pending_start = None;
                    st.hover_date = None;
                    st.panel_view = PanelView::Primary;
                    changed = true;
                }
            });
        if changed {
            if rt.motion {
                tx.animated();
            }
            emit_open_change(&rt, s, false, tx);
        }
        if focus_return {
            tx.focus(&rt.trigger_key, false);
        }
    })
}

fn make_toggle_handler(
    rt: &PickerRuntime,
    is_open: bool,
    current_val: Option<&DatePickerValue>,
    default_view: Option<(CalendarDate, Option<CalendarDate>)>,
) -> TxHandler {
    let rt = rt.clone();
    let val_snap = current_val.cloned();
    TxHandler::from_erased(move |s, tx| {
        let next_open = !is_open;
        if !rt.open_controlled {
            rt.store
                .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                    st.initialized = true;
                    st.open = next_open;
                    st.panel_view = PanelView::Primary;
                    st.pending_start = None;
                    st.hover_date = None;
                    if next_open {
                        let (l, r) = initial_cursors(
                            rt.picker_type,
                            val_snap.as_ref().or(st.value.as_ref()),
                            default_view,
                            rt.today,
                        );
                        st.left_cursor = Some(l);
                        st.right_cursor = Some(r);
                    }
                });
        }
        if rt.motion {
            tx.animated();
        }
        emit_open_change(&rt, s, next_open, tx);
    })
}

fn make_clear_handler(rt: &PickerRuntime, on_clear: Option<DatePickerClearFn>) -> TxHandler {
    let rt = rt.clone();
    TxHandler::from_erased(move |mut s, tx| {
        if !rt.value_controlled {
            rt.store
                .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                    st.initialized = true;
                    st.value = None;
                    st.pending_start = None;
                    st.hover_date = None;
                    st.last_synced_display.clear();
                    st.editing = false;
                });
        }
        if let Some(cb) = &on_clear {
            cb(s.reborrow(), tx);
        }
        if let Some(cb) = &rt.on_change {
            cb(s, None, tx);
        }
    })
}

fn make_trigger_key_handler(
    rt: &PickerRuntime,
    is_open: bool,
    current_val: Option<&DatePickerValue>,
    default_view: Option<(CalendarDate, Option<CalendarDate>)>,
    escape_close: TxHandler,
) -> KeyHandler {
    let toggle = make_toggle_handler(rt, is_open, current_val, default_view);
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
        let opens = matches!(ev.key, Key::Enter | Key::Down)
            || matches!(&ev.key, Key::Text(t) if t == " ");
        if ev.key == Key::Escape && is_open {
            escape_close.call(s, tx);
            true
        } else if opens && !is_open {
            toggle.call(s, tx);
            true
        } else {
            false
        }
    })
}

fn make_input_change_handler(rt: &PickerRuntime) -> TxHandler {
    let rt = rt.clone();
    TxHandler::from_erased(move |_, tx| {
        rt.store
            .update_in_place_silent::<DatePickerState>(&rt.scope, &rt.key, DatePickerState::default, |st| {
                st.editing = true;
            });
        tx.live_only();
    })
}

fn make_input_key_handler(
    rt: &PickerRuntime,
    lens: EditLens,
    fmt: String,
    escape_close: TxHandler,
) -> KeyHandler {
    let rt = rt.clone();
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        if ev.key == Key::Escape {
            escape_close.call(s, tx);
            return true;
        }
        if ev.key == Key::Enter {
            let text_val = lens
                .try_call(s.reborrow())
                .map(|ed| ed.text.clone())
                .unwrap_or_default();
            let trimmed = text_val.trim();
            if trimmed.is_empty() {
                if !rt.value_controlled {
                    rt.store
                        .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                            st.value = None;
                            st.editing = false;
                            st.last_synced_display.clear();
                        });
                }
                if let Some(cb) = &rt.on_change {
                    cb(s, None, tx);
                }
                return true;
            }
            let patterns = [fmt.as_str(), "YYYY-MM-DD", "YYYY/MM/DD", "DD/MM/YYYY", "YYYY-MM", "YYYY"];
            if let Some((parsed, _)) = CalendarDate::parse_patterns(trimmed, &patterns)
                && !is_date_disabled(&rt, parsed)
            {
                let norm = normalize_unit_date(rt.picker_type, parsed, rt.first_day_of_week);
                let next_val = DatePickerValue::Single(norm);
                rt.store
                    .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                        st.editing = false;
                    if !rt.value_controlled {
                        st.value = Some(next_val.clone());
                    }
                    if !rt.open_controlled {
                        st.open = false;
                    }
                    st.left_cursor = Some(normalize_cursor(rt.picker_type, norm));
                    });
                if let Some(cb) = &rt.on_change {
                    cb(s.reborrow(), Some(&next_val), tx);
                }
                emit_open_change(&rt, s, false, tx);
                return true;
            }
        }
        false
    })
}

fn build_shortcut_button(
    idx: usize,
    sc: &DatePickerShortcut,
    rt: &PickerRuntime,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let rt_c = rt.clone();
    let sc_val = sc.value.clone();
    let label = sc.text.clone();
    let hover_anim = if theme.motion {
        MotionPrimitives::hover_anim(theme)
    } else {
        Anim::INSTANT
    };

    row()
        .key(format!("{}/shortcut-{idx}", rt.key))
        .role("button")
        .label(label.clone())
        .w_full()
        .h(28.0)
        .px(12.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .hover_fill(theme.fill_color_light)
        .hover_motion(hover_anim, hover_anim)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .preserve_focus_on_press(true)
        .on_press(TxHandler::from_erased(move |mut s, tx| {
            let next_val = sc_val();
            let (l, r) = initial_cursors(
                rt_c.picker_type,
                Some(&next_val),
                None,
                rt_c.today,
            );
            rt_c.store
                .update(&rt_c.scope, &rt_c.key, DatePickerState::default, |st| {
                    st.initialized = true;
                    if !rt_c.value_controlled {
                        st.value = Some(next_val.clone());
                    }
                    if !rt_c.open_controlled {
                        st.open = false;
                    }
                    st.pending_start = None;
                    st.hover_date = None;
                    st.panel_view = PanelView::Primary;
                    st.left_cursor = Some(l);
                    st.right_cursor = Some(r);
                });
            if rt_c.motion {
                tx.animated();
            }
            if let Some(cb) = &rt_c.on_change {
                cb(s.reborrow(), Some(&next_val), tx);
            }
            emit_open_change(&rt_c, s, false, tx);
            tx.focus(&rt_c.trigger_key, false);
        }))
        .child(
            text(label)
                .font(theme.font_base())
                .color(theme.text_color_regular)
                .group_color(theme.primary.base)
                .truncate()
                .clip_x(),
        )
}

fn build_multiple_footer(rt: &PickerRuntime, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let dp = &cx.locale().datepicker;
    let rt_clr = rt.clone();
    let rt_ok = rt.clone();

    row()
        .key(format!("{}/footer", rt.key))
        .w_full()
        .px(12.0)
        .py(6.0)
        .gap(8.0)
        .justify_end()
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_light)
        .child(
            el().key(format!("{}/footer/clear", rt.key))
                .role("button")
                .label(dp.clear.clone())
                .h(24.0)
                .px(8.0)
                .center()
                .radius(theme.border_radius_small)
                .cursor(Cursor::Pointer)
                .hover_group_pointer()
                .hover_fill(theme.fill_color_light)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |s, tx| {
                    if !rt_clr.value_controlled {
                        rt_clr.store.update(
                            &rt_clr.scope,
                            &rt_clr.key,
                            DatePickerState::default,
                            |st| {
                                st.value = None;
                            },
                        );
                    }
                    if let Some(cb) = &rt_clr.on_change {
                        cb(s, None, tx);
                    }
                }))
                .child(
                    text(dp.clear.clone())
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular)
                        .group_color(theme.primary.base),
                ),
        )
        .child(
            el().key(format!("{}/footer/confirm", rt.key))
                .role("button")
                .label(dp.confirm.clone())
                .h(24.0)
                .px(12.0)
                .center()
                .radius(theme.border_radius_small)
                .border(1.0, theme.fill_color_darker)
                .cursor(Cursor::Pointer)
                .hover_group_pointer()
                .hover_border(theme.primary.base)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |s, tx| {
                    if !rt_ok.open_controlled {
                        rt_ok.store.update(
                            &rt_ok.scope,
                            &rt_ok.key,
                            DatePickerState::default,
                            |st| {
                                st.open = false;
                                st.panel_view = PanelView::Primary;
                            },
                        );
                    }
                    if rt_ok.motion {
                        tx.animated();
                    }
                    emit_open_change(&rt_ok, s, false, tx);
                    tx.focus(&rt_ok.trigger_key, false);
                }))
                .child(
                    text(dp.confirm.clone())
                        .font(theme.font_extra_small())
                        .color(theme.text_color_primary)
                        .group_color(theme.primary.base),
                ),
        )
}

#[allow(clippy::too_many_arguments)]
fn build_panel(
    panel_id: &'static str,
    cursor: CalendarDate,
    panel_view: PanelView,
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    is_left: bool,
    is_right: bool,
    rt: &PickerRuntime,
    parts: &PartModifiers<DatePickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let ty = rt.picker_type;
    let effective_grid = if !ty.is_range() {
        match panel_view {
            PanelView::Years => GridKind::Years,
            PanelView::Months => GridKind::Months,
            PanelView::Primary => {
                if ty.is_year_grid() {
                    GridKind::Years
                } else if ty.is_quarter_grid() {
                    GridKind::Quarters
                } else if ty.is_month_grid() {
                    GridKind::Months
                } else {
                    GridKind::Days
                }
            }
        }
    } else if ty.is_year_grid() {
        GridKind::Years
    } else if ty.is_quarter_grid() {
        GridKind::Quarters
    } else if ty.is_month_grid() {
        GridKind::Months
    } else {
        GridKind::Days
    };

    let show_prev = is_left || rt.unlink_panels || rt.single_panel;
    let show_next = is_right || rt.unlink_panels || rt.single_panel;
    let show_month_arrows = effective_grid == GridKind::Days;

    let header = build_panel_header(
        panel_id,
        cursor,
        effective_grid,
        show_prev,
        show_next,
        show_month_arrows,
        is_right && !is_left,
        rt,
        cx,
    );
    let header = parts.apply_part(DatePickerPart::Header, header, theme);

    let grid = match effective_grid {
        GridKind::Days => build_day_grid(
            panel_id,
            cursor,
            current_val,
            pending_start,
            hover_date,
            rt,
            parts,
            cx,
        ),
        GridKind::Months => build_month_grid(
            panel_id,
            cursor,
            panel_view == PanelView::Months,
            current_val,
            pending_start,
            hover_date,
            rt,
            parts,
            cx,
        ),
        GridKind::Quarters => build_quarter_grid(
            panel_id,
            cursor,
            current_val,
            pending_start,
            hover_date,
            rt,
            parts,
            cx,
        ),
        GridKind::Years => build_year_grid(
            panel_id,
            cursor,
            panel_view == PanelView::Years,
            current_val,
            pending_start,
            hover_date,
            rt,
            parts,
            cx,
        ),
    };
    let grid = parts.apply_part(DatePickerPart::Grid, grid, theme);

    col()
        .w_full()
        .px(15.0)
        .pt(12.0)
        .pb(12.0)
        .gap(8.0)
        .child(header)
        .child(grid)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GridKind {
    Days,
    Months,
    Quarters,
    Years,
}

#[allow(clippy::too_many_arguments)]
fn build_panel_header(
    panel_id: &'static str,
    cursor: CalendarDate,
    grid: GridKind,
    show_prev: bool,
    show_next: bool,
    show_month_arrows: bool,
    is_right_only: bool,
    rt: &PickerRuntime,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let dp = &cx.locale().datepicker;
    let year_step = if grid == GridKind::Years { 10 } else { 1 };
    let header_font = TextStyle::new(16.0, 500.0).lh(22.0).features("'tnum' 1");

    let mk_nav = |btn_id: &str, label: &str, icon: IconSource, delta_months: i32| -> El {
        let rt_c = rt.clone();
        el().key(format!("{}/{panel_id}/{btn_id}", rt.key))
            .role("button")
            .label(label.to_owned())
            .size(22.0, 22.0)
            .center()
            .radius(theme.border_radius_small)
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .preserve_focus_on_press(true)
            .on_press(TxHandler::from_erased(move |_, _| {
                shift_cursor(&rt_c, is_right_only, delta_months);
            }))
            .child(
                ElIcon::new(icon)
                    .size(12.0)
                    .color(theme.text_color_primary)
                    .group_color(theme.primary.base)
                    .build(cx),
            )
    };

    let mut left_btns = row().gap(2.0).center_y().min_w(46.0);
    if show_prev {
        left_btns = left_btns.child(mk_nav(
            "prev-year",
            &dp.prev_year,
            rt.prev_year_icon.clone(),
            -12 * year_step,
        ));
        if show_month_arrows {
            left_btns = left_btns.child(mk_nav(
                "prev-month",
                &dp.prev_month,
                rt.prev_month_icon.clone(),
                -1,
            ));
        }
    }

    let mut right_btns = row().gap(2.0).center_y().justify_end().min_w(46.0);
    if show_next {
        if show_month_arrows {
            right_btns = right_btns.child(mk_nav(
                "next-month",
                &dp.next_month,
                rt.next_month_icon.clone(),
                1,
            ));
        }
        right_btns = right_btns.child(mk_nav(
            "next-year",
            &dp.next_year,
            rt.next_year_icon.clone(),
            12 * year_step,
        ));
    }

    let center_label = if grid == GridKind::Years {
        let start = cursor.decade_start();
        let end = start + 9;
        let lbl = if dp.year.is_empty() {
            format!("{start} - {end}")
        } else {
            format!("{start}{} - {end}{}", dp.year, dp.year)
        };
        row()
            .center()
            .child(
                text(lbl)
                    .key(format!("{}/{panel_id}/year-label", rt.key))
                    .font(header_font)
                    .color(theme.text_color_regular),
            )
    } else if grid == GridKind::Months || grid == GridKind::Quarters {
        let rt_y = rt.clone();
        let can_drill = !rt.picker_type.is_range();
        let mut lbl_el = el()
            .key(format!("{}/{panel_id}/year-label", rt.key))
            .px(4.0)
            .child(
                text(dp.format_year(cursor.year))
                    .font(header_font)
                    .color(theme.text_color_regular)
                    .group_color(theme.primary.base),
            );
        if can_drill {
            lbl_el = lbl_el
                .role("button")
                .cursor(Cursor::Pointer)
                .hover_group_pointer()
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |_, _| {
                    rt_y.store.update(
                        &rt_y.scope,
                        &rt_y.key,
                        DatePickerState::default,
                        |st| {
                            st.panel_view = PanelView::Years;
                        },
                    );
                }));
        }
        row().center().child(lbl_el)
    } else {
        let can_drill = !rt.picker_type.is_range();
        let mk_part_lbl = |id: &'static str, txt: String, target: PanelView| -> El {
            let mut n = el()
                .key(format!("{}/{panel_id}/{id}", rt.key))
                .px(4.0)
                .child(
                    text(txt)
                        .font(header_font)
                        .color(theme.text_color_regular)
                        .group_color(theme.primary.base),
                );
            if can_drill {
                let rt_d = rt.clone();
                n = n
                    .role("button")
                    .cursor(Cursor::Pointer)
                    .hover_group_pointer()
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::from_erased(move |_, _| {
                        rt_d.store.update(
                            &rt_d.scope,
                            &rt_d.key,
                            DatePickerState::default,
                            |st| {
                                st.panel_view = target;
                            },
                        );
                    }));
            }
            n
        };
        let y_lbl = mk_part_lbl("year-label", dp.format_year(cursor.year), PanelView::Years);
        let m_lbl = mk_part_lbl(
            "month-label",
            dp.month_label(cursor.month).to_owned(),
            PanelView::Months,
        );
        if dp.month_before_year {
            row().gap(2.0).center().child(m_lbl).child(y_lbl)
        } else {
            row().gap(2.0).center().child(y_lbl).child(m_lbl)
        }
    };

    row()
        .w_full()
        .h(28.0)
        .justify_between()
        .center_y()
        .child(left_btns)
        .child(center_label.grow(1.0).min_w(0.0).center())
        .child(right_btns)
}

fn shift_cursor(rt: &PickerRuntime, is_right_panel: bool, delta_months: i32) {
    rt.store
        .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
            let cur_l = normalize_cursor(
                rt.picker_type,
                st.left_cursor.unwrap_or_else(|| normalize_cursor(rt.picker_type, rt.today)),
            );
            let cur_r = normalize_cursor(
                rt.picker_type,
                st.right_cursor
                    .unwrap_or_else(|| next_panel_cursor(rt.picker_type, cur_l)),
            );
            if !rt.unlink_panels || rt.single_panel || !rt.picker_type.is_range() {
                let next_l = normalize_cursor(rt.picker_type, cur_l.add_months(delta_months));
                st.left_cursor = Some(next_l);
                st.right_cursor = Some(next_panel_cursor(rt.picker_type, next_l));
            } else if is_right_panel {
                let next_r = normalize_cursor(rt.picker_type, cur_r.add_months(delta_months));
                if next_r > cur_l {
                    st.right_cursor = Some(next_r);
                }
            } else {
                let next_l = normalize_cursor(rt.picker_type, cur_l.add_months(delta_months));
                if next_l < cur_r {
                    st.left_cursor = Some(next_l);
                }
            }
        });
}

fn compute_range_bounds(
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
) -> Option<(CalendarDate, CalendarDate)> {
    if let Some(p) = pending_start {
        let h = hover_date.unwrap_or(p);
        return if p <= h { Some((p, h)) } else { Some((h, p)) };
    }
    if let Some(DatePickerValue::Range(a, b)) = current_val {
        return if a <= b { Some((*a, *b)) } else { Some((*b, *a)) };
    }
    None
}

fn handle_cell_select(
    rt: &PickerRuntime,
    clicked: CalendarDate,
    current_val: Option<&DatePickerValue>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    let ty = rt.picker_type;
    let norm = normalize_unit_date(ty, clicked, rt.first_day_of_week);
    if is_date_disabled(rt, norm) {
        tx.live_only();
        return;
    }

    if ty.is_range() {
        let mut emit_val: Option<DatePickerValue> = None;
        let mut close_now = false;
        rt.store
            .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                st.initialized = true;
                if let Some(start) = st.pending_start {
                    let (a, b) = if start <= norm {
                        (start, norm)
                    } else {
                        (norm, start)
                    };
                    let rv = DatePickerValue::Range(a, b);
                    if !rt.value_controlled {
                        st.value = Some(rv.clone());
                    }
                    st.pending_start = None;
                    st.hover_date = None;
                    if !rt.open_controlled {
                        st.open = false;
                    }
                    emit_val = Some(rv);
                    close_now = true;
                } else {
                    st.pending_start = Some(norm);
                    st.hover_date = Some(norm);
                }
            });
        if close_now {
            if rt.motion {
                tx.animated();
            }
            if let Some(v) = &emit_val
                && let Some(cb) = &rt.on_change
            {
                cb(s.reborrow(), Some(v), tx);
            }
            emit_open_change(rt, s, false, tx);
            tx.focus(&rt.trigger_key, false);
        }
        return;
    }

    if ty.is_multiple() {
        let base_list = match current_val {
            Some(DatePickerValue::Multiple(v)) => v.clone(),
            _ => Vec::new(),
        };
        let mut next_val: Option<DatePickerValue> = None;
        rt.store
            .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
                st.initialized = true;
                let mut list = if rt.value_controlled {
                    base_list.clone()
                } else {
                    match &st.value {
                        Some(DatePickerValue::Multiple(v)) => v.clone(),
                        _ => Vec::new(),
                    }
                };
                if let Some(pos) = list
                    .iter()
                    .position(|d| same_unit(ty, *d, norm, rt.first_day_of_week))
                {
                    list.remove(pos);
                } else {
                    list.push(norm);
                    list.sort();
                }
                let mv = if list.is_empty() {
                    None
                } else {
                    Some(DatePickerValue::Multiple(list))
                };
                if !rt.value_controlled {
                    st.value = mv.clone();
                }
                next_val = mv;
            });
        if let Some(cb) = &rt.on_change {
            cb(s, next_val.as_ref(), tx);
        }
        return;
    }

    let sv = DatePickerValue::Single(norm);
    rt.store
        .update(&rt.scope, &rt.key, DatePickerState::default, |st| {
            st.initialized = true;
            if !rt.value_controlled {
                st.value = Some(sv.clone());
            }
            if !rt.open_controlled {
                st.open = false;
            }
            st.panel_view = PanelView::Primary;
            st.left_cursor = Some(normalize_cursor(ty, norm));
        });
    if rt.motion {
        tx.animated();
    }
    if let Some(cb) = &rt.on_change {
        cb(s.reborrow(), Some(&sv), tx);
    }
    emit_open_change(rt, s, false, tx);
    tx.focus(&rt.trigger_key, false);
}

#[allow(clippy::too_many_arguments)]
fn build_day_grid(
    panel_id: &'static str,
    cursor: CalendarDate,
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    rt: &PickerRuntime,
    parts: &PartModifiers<DatePickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let dp = &cx.locale().datepicker;
    let first = cursor.first_of_month();
    let offset = dp.leading_weekday_offset(first.weekday()) as i32;
    let grid_start = first.add_days(-offset);
    let range_bounds = if rt.picker_type.is_range() {
        compute_range_bounds(current_val, pending_start, hover_date)
    } else {
        None
    };
    let in_range_bg = theme.border_color_extra_light;
    let hover_range_bg = theme.fill_color_light;
    let is_picking_range = rt.picker_type.is_range() && pending_start.is_some();

    let mut wk_row = row()
        .w_full()
        .pb(4.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter);
    if rt.picker_type.is_week() {
        wk_row = wk_row.child(el().w(26.0).shrink_by(0.0));
    }
    for (col_idx, label) in dp.ordered_weeks().iter().enumerate() {
        wk_row = wk_row.child(
            el().key(format!("{}/{panel_id}/wk-{col_idx}", rt.key))
                .grow(1.0)
                .min_w(0.0)
                .h(26.0)
                .center()
                .child(
                    text((*label).to_owned())
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular),
                ),
        );
    }

    let mut table = col().w_full().min_w(SINGLE_CONTENT_WIDTH - 4.0).gap(0.0).child(wk_row);
    let day_font = theme.font_tabular(theme.font_size_extra_small);
    let day_bold_font = TextStyle::new(theme.font_size_extra_small, 700.0)
        .lh(theme.line_height_sm)
        .features("'tnum' 1");

    for r in 0..6 {
        let week_start = grid_start.add_days(r * 7);
        let week_selected = rt.picker_type.is_week()
            && matches!(current_val, Some(DatePickerValue::Single(d)) if same_unit(rt.picker_type, *d, week_start, dp.first_day_of_week));

        let mut drow = row().w_full().h(DAY_CELL_HEIGHT).center_y();
        if week_selected {
            drow = drow.fill(in_range_bg).radius(15.0);
        } else if rt.picker_type.is_week() {
            drow = drow.hover_fill(in_range_bg).radius(15.0);
        }

        if rt.picker_type.is_week() {
            let wn = week_start.week_of_year_with(dp.first_day_of_week);
            drow = drow.child(
                el().w(26.0)
                    .shrink_by(0.0)
                    .center()
                    .child(
                        text(format!("{wn}"))
                            .font(day_font)
                            .color(theme.text_color_placeholder),
                    ),
            );
        }

        for c in 0..7 {
            let d = week_start.add_days(c);
            let is_prev_month = (d.year, d.month) < (cursor.year, cursor.month);
            let is_next_month = (d.year, d.month) > (cursor.year, cursor.month);
            let is_today = d == rt.today;
            let disabled = is_date_disabled(rt, d);
            let (is_start, is_end, is_in_range) = if let Some((a, b)) = range_bounds {
                (d == a, d == b, d >= a && d <= b)
            } else {
                (false, false, false)
            };
            let is_current = match current_val {
                Some(DatePickerValue::Single(sel)) if !rt.picker_type.is_week() => *sel == d,
                Some(DatePickerValue::Multiple(list)) => list.contains(&d),
                Some(DatePickerValue::Range(a, b)) => d == *a || d == *b,
                _ => pending_start == Some(d),
            };
            let is_week_cap = rt.picker_type.is_week() && week_selected && (c == 0 || c == 6);

            let info = DatePickerCellInfo {
                date: d,
                text: d.day.to_string(),
                index: d.day as u32,
                is_current: is_current || is_week_cap,
                is_today,
                is_in_range,
                is_start,
                is_end,
                is_prev_month,
                is_next_month,
                is_disabled: disabled,
                picker_type: rt.picker_type,
            };

            let cell_key = format!(
                "{}/{panel_id}/day-{:04}-{:02}-{:02}",
                rt.key, d.year, d.month, d.day
            );
            let pill_bg = if (is_current || is_start || is_end || is_week_cap) && !disabled {
                theme.primary.base
            } else {
                Color::TRANSPARENT
            };
            let txt_color = if disabled {
                theme.text_color_placeholder
            } else if is_current || is_start || is_end || is_week_cap {
                Color::WHITE
            } else if is_today {
                theme.primary.base
            } else if is_prev_month || is_next_month {
                theme.text_color_placeholder
            } else {
                theme.text_color_regular
            };

            let inner = if let Some(renderer) = &rt.cell_renderer {
                renderer(cx, &info)
            } else {
                el().size(DAY_PILL_SIZE, DAY_PILL_SIZE)
                    .radius(DAY_PILL_SIZE * 0.5)
                    .fill(pill_bg)
                    .center()
                    .child(
                        text(info.text.clone())
                            .font(if is_today { day_bold_font } else { day_font })
                            .color(txt_color)
                            .group_color(if is_current || is_start || is_end || disabled {
                                txt_color
                            } else {
                                theme.primary.base
                            }),
                    )
            };

            let mut band = el()
                .grow(1.0)
                .min_w(0.0)
                .h(30.0)
                .center();
            if disabled {
                band = band.fill(theme.fill_color_light);
            } else if is_in_range && !(is_start && is_end) {
                let corners = match (is_start, is_end) {
                    (true, false) => [15.0, 0.0, 0.0, 15.0],
                    (false, true) => [0.0, 15.0, 15.0, 0.0],
                    _ => [0.0; 4],
                };
                band = band
                    .fill(in_range_bg)
                    .corners(corners)
                    .hover_fill(hover_range_bg);
            }

            let mut cell = el()
                .key(cell_key)
                .role("button")
                .label(d.format_iso())
                .grow(1.0)
                .min_w(0.0)
                .h(DAY_CELL_HEIGHT)
                .center()
                .child(band.w_full().child(inner));

            if disabled {
                cell = cell.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                let rt_c = rt.clone();
                let cv_snap = current_val.cloned();
                cell = cell
                    .cursor(Cursor::Pointer)
                    .hover_group_pointer()
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        handle_cell_select(&rt_c, d, cv_snap.as_ref(), s, tx);
                    }));
                if is_picking_range {
                    let rt_h = rt.clone();
                    cell = cell.on_hover_change_any(move |inside, tx| {
                        if inside {
                            rt_h.store.update(
                                &rt_h.scope,
                                &rt_h.key,
                                DatePickerState::default,
                                |st| {
                                    if st.pending_start.is_some() && st.hover_date != Some(d) {
                                        st.hover_date = Some(d);
                                    }
                                },
                            );
                        } else {
                            tx.live_only();
                        }
                    });
                }
            }
            let cell = parts.apply_part(DatePickerPart::Cell, cell, theme);
            drow = drow.child(cell);
        }
        table = table.child(drow);
    }
    table
}

#[allow(clippy::too_many_arguments)]
fn build_month_grid(
    panel_id: &'static str,
    cursor: CalendarDate,
    is_drill_down: bool,
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    rt: &PickerRuntime,
    parts: &PartModifiers<DatePickerPart>,
    cx: &UiCtx,
) -> El {
    let dp = &cx.locale().datepicker;
    let range_bounds = if rt.picker_type.is_range() && !is_drill_down {
        compute_range_bounds(current_val, pending_start, hover_date)
    } else {
        None
    };

    let mut table = col().w_full().min_w(SINGLE_CONTENT_WIDTH - 4.0).gap(4.0);
    for r in 0..3 {
        let mut g_row = row().w_full().h(PERIOD_CELL_HEIGHT).center_y();
        for c in 0..4 {
            let month = (r * 4 + c + 1) as u8;
            let d = CalendarDate::new(cursor.year, month, 1);
            let is_today = rt.today.year == cursor.year && rt.today.month == month;
            let disabled = !is_drill_down && is_date_disabled(rt, d);
            let (is_start, is_end, is_in_range) = if let Some((a, b)) = range_bounds {
                let dm = d.month_index();
                (dm == a.month_index(), dm == b.month_index(), dm >= a.month_index() && dm <= b.month_index())
            } else {
                (false, false, false)
            };
            let is_current = if is_drill_down {
                cursor.month == month
            } else {
                match current_val {
                    Some(DatePickerValue::Single(sel)) => sel.year == cursor.year && sel.month == month,
                    Some(DatePickerValue::Multiple(list)) => {
                        list.iter().any(|x| x.year == cursor.year && x.month == month)
                    }
                    Some(DatePickerValue::Range(a, b)) => {
                        (a.year == cursor.year && a.month == month)
                            || (b.year == cursor.year && b.month == month)
                    }
                    None => pending_start.is_some_and(|p| p.year == cursor.year && p.month == month),
                }
            };
            let cell = build_period_cell(
                format!("{}/{panel_id}/month-{:04}-{month:02}", rt.key, cursor.year),
                dp.short_month(month).to_owned(),
                (month - 1) as u32,
                54.0,
                d,
                is_current,
                is_today,
                is_in_range,
                is_start,
                is_end,
                disabled,
                is_drill_down,
                current_val,
                rt,
                cx,
            );
            let cell = parts.apply_part(DatePickerPart::Cell, cell, cx.theme());
            g_row = g_row.child(cell);
        }
        table = table.child(g_row);
    }
    table
}

#[allow(clippy::too_many_arguments)]
fn build_quarter_grid(
    panel_id: &'static str,
    cursor: CalendarDate,
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    rt: &PickerRuntime,
    parts: &PartModifiers<DatePickerPart>,
    cx: &UiCtx,
) -> El {
    let range_bounds = if rt.picker_type.is_range() {
        compute_range_bounds(current_val, pending_start, hover_date)
    } else {
        None
    };

    let mut g_row = row().w_full().min_w(SINGLE_CONTENT_WIDTH - 4.0).h(PERIOD_CELL_HEIGHT).center_y();
    for q in 1u8..=4 {
        let month = (q - 1) * 3 + 1;
        let d = CalendarDate::new(cursor.year, month, 1);
        let q_idx = cursor.year * 4 + (q as i32 - 1);
        let is_today = rt.today.year == cursor.year && rt.today.quarter() == q;
        let disabled = is_date_disabled(rt, d);
        let (is_start, is_end, is_in_range) = if let Some((a, b)) = range_bounds {
            let qa = a.year * 4 + (a.quarter() as i32 - 1);
            let qb = b.year * 4 + (b.quarter() as i32 - 1);
            (q_idx == qa, q_idx == qb, q_idx >= qa && q_idx <= qb)
        } else {
            (false, false, false)
        };
        let is_current = match current_val {
            Some(DatePickerValue::Single(sel)) => sel.year == cursor.year && sel.quarter() == q,
            Some(DatePickerValue::Multiple(list)) => {
                list.iter().any(|x| x.year == cursor.year && x.quarter() == q)
            }
            Some(DatePickerValue::Range(a, b)) => {
                (a.year == cursor.year && a.quarter() == q)
                    || (b.year == cursor.year && b.quarter() == q)
            }
            None => pending_start.is_some_and(|p| p.year == cursor.year && p.quarter() == q),
        };
        let cell = build_period_cell(
            format!("{}/{panel_id}/quarter-{:04}-Q{q}", rt.key, cursor.year),
            format!("Q{q}"),
            (q - 1) as u32,
            48.0,
            d,
            is_current,
            is_today,
            is_in_range,
            is_start,
            is_end,
            disabled,
            false,
            current_val,
            rt,
            cx,
        );
        let cell = parts.apply_part(DatePickerPart::Cell, cell, cx.theme());
        g_row = g_row.child(cell);
    }
    col().w_full().py(8.0).child(g_row)
}

#[allow(clippy::too_many_arguments)]
fn build_year_grid(
    panel_id: &'static str,
    cursor: CalendarDate,
    is_drill_down: bool,
    current_val: Option<&DatePickerValue>,
    pending_start: Option<CalendarDate>,
    hover_date: Option<CalendarDate>,
    rt: &PickerRuntime,
    parts: &PartModifiers<DatePickerPart>,
    cx: &UiCtx,
) -> El {
    let start_year = cursor.decade_start();
    let range_bounds = if rt.picker_type.is_range() && !is_drill_down {
        compute_range_bounds(current_val, pending_start, hover_date)
    } else {
        None
    };

    let mut table = col().w_full().min_w(SINGLE_CONTENT_WIDTH - 4.0).gap(4.0);
    for r in 0..3 {
        let mut g_row = row().w_full().h(PERIOD_CELL_HEIGHT).center_y();
        for c in 0..4 {
            let offset = r * 4 + c;
            if offset >= 10 {
                g_row = g_row.child(el().grow(1.0).min_w(0.0).h(PERIOD_CELL_HEIGHT));
                continue;
            }
            let year = start_year + offset;
            let d = CalendarDate::new(year, 1, 1);
            let is_today = rt.today.year == year;
            let disabled = !is_drill_down && is_date_disabled(rt, d);
            let (is_start, is_end, is_in_range) = if let Some((a, b)) = range_bounds {
                (year == a.year, year == b.year, year >= a.year && year <= b.year)
            } else {
                (false, false, false)
            };
            let is_current = if is_drill_down {
                cursor.year == year
            } else {
                match current_val {
                    Some(DatePickerValue::Single(sel)) => sel.year == year,
                    Some(DatePickerValue::Multiple(list)) => list.iter().any(|x| x.year == year),
                    Some(DatePickerValue::Range(a, b)) => a.year == year || b.year == year,
                    None => pending_start.is_some_and(|p| p.year == year),
                }
            };
            let cell = build_period_cell(
                format!("{}/{panel_id}/year-{year:04}", rt.key),
                year.to_string(),
                year.max(0) as u32,
                60.0,
                d,
                is_current,
                is_today,
                is_in_range,
                is_start,
                is_end,
                disabled,
                is_drill_down,
                current_val,
                rt,
                cx,
            );
            let cell = parts.apply_part(DatePickerPart::Cell, cell, cx.theme());
            g_row = g_row.child(cell);
        }
        table = table.child(g_row);
    }
    table
}

#[allow(clippy::too_many_arguments)]
fn build_period_cell(
    cell_key: String,
    label: String,
    index: u32,
    pill_w: f32,
    date: CalendarDate,
    is_current: bool,
    is_today: bool,
    is_in_range: bool,
    is_start: bool,
    is_end: bool,
    disabled: bool,
    is_drill_down: bool,
    current_val: Option<&DatePickerValue>,
    rt: &PickerRuntime,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let in_range_bg = theme.border_color_extra_light;
    let pill_bg = if (is_current || is_start || is_end) && !disabled {
        theme.primary.base
    } else {
        Color::TRANSPARENT
    };
    let fg = if disabled {
        theme.text_color_placeholder
    } else if is_current || is_start || is_end {
        Color::WHITE
    } else if is_today {
        theme.primary.base
    } else {
        theme.text_color_regular
    };
    let font = if is_today {
        TextStyle::new(theme.font_size_extra_small, 700.0)
            .lh(theme.line_height_sm)
            .features("'tnum' 1")
    } else {
        theme.font_tabular(theme.font_size_extra_small)
    };

    let info = DatePickerCellInfo {
        date,
        text: label.clone(),
        index,
        is_current,
        is_today,
        is_in_range,
        is_start,
        is_end,
        is_prev_month: false,
        is_next_month: false,
        is_disabled: disabled,
        picker_type: rt.picker_type,
    };

    let inner = if let Some(renderer) = &rt.cell_renderer {
        if is_drill_down {
            el().size(pill_w, PERIOD_PILL_HEIGHT)
                .radius(PERIOD_PILL_HEIGHT * 0.5)
                .fill(pill_bg)
                .center()
                .child(text(label.clone()).font(font).color(fg))
        } else {
            renderer(cx, &info)
        }
    } else {
        el().size(pill_w, PERIOD_PILL_HEIGHT)
            .radius(PERIOD_PILL_HEIGHT * 0.5)
            .fill(pill_bg)
            .center()
            .child(
                text(label.clone())
                    .font(font)
                    .color(fg)
                    .group_color(if is_current || is_start || is_end || disabled {
                        fg
                    } else {
                        theme.primary.base
                    }),
            )
    };

    let mut band = el().w_full().h(PERIOD_PILL_HEIGHT + 6.0).center();
    if is_in_range && !(is_start && is_end) && !disabled {
        let corners = match (is_start, is_end) {
            (true, false) => [21.0, 0.0, 0.0, 21.0],
            (false, true) => [0.0, 21.0, 21.0, 0.0],
            _ => [0.0; 4],
        };
        band = band.fill(in_range_bg).corners(corners);
    }

    let mut cell = el()
        .key(cell_key)
        .role("button")
        .label(label)
        .grow(1.0)
        .min_w(0.0)
        .h(PERIOD_CELL_HEIGHT)
        .center()
        .child(band.child(inner));

    if disabled {
        cell = cell.disabled(true).cursor(Cursor::NotAllowed);
    } else if is_drill_down {
        let rt_d = rt.clone();
        cell = cell
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .preserve_focus_on_press(true)
            .on_press(TxHandler::from_erased(move |_, _| {
                rt_d.store
                    .update(&rt_d.scope, &rt_d.key, DatePickerState::default, |st| {
                        let cur = st.left_cursor.unwrap_or(date);
                        if st.panel_view == PanelView::Years {
                            st.left_cursor = Some(CalendarDate::new(date.year, cur.month, 1));
                            st.panel_view = if rt_d.picker_type.is_day_grid() {
                                PanelView::Months
                            } else {
                                PanelView::Primary
                            };
                        } else {
                            st.left_cursor = Some(CalendarDate::new(cur.year, date.month, 1));
                            st.panel_view = PanelView::Primary;
                        }
                    });
            }));
    } else {
        let rt_c = rt.clone();
        let cv_snap = current_val.cloned();
        cell = cell
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .preserve_focus_on_press(true)
            .on_press(TxHandler::from_erased(move |s, tx| {
                handle_cell_select(&rt_c, date, cv_snap.as_ref(), s, tx);
            }));
    }
    cell
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::{ElLocale, ThemeConfig};
    use rune::col;

    use super::*;

    fn has_el<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    #[test]
    fn date_picker_open_pick_date_and_clear() {
        let emitted = Rc::new(RefCell::new(Vec::<Option<DatePickerValue>>::new()));
        let clears = Rc::new(RefCell::new(0usize));
        let e1 = emitted.clone();
        let c1 = clears.clone();

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let e_cb = e1.clone();
                let c_cb = c1.clone();
                col().w_full().padding(16.0).child(
                    DatePicker::new("dp")
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .clearable(true)
                        .on_change_any(move |v, _| {
                            e_cb.borrow_mut().push(v.cloned());
                        })
                        .on_clear_any(move |_| {
                            *c_cb.borrow_mut() += 1;
                        })
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );

        assert!(!has_el(&h, "dp/popup"));
        h.click_key("dp/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(has_el(&h, "dp/popup"));
        h.assert_no_duplicate_keys();

        h.click_key("dp/single/day-2026-06-15");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!has_el(&h, "dp/popup"));
        assert_eq!(
            emitted.borrow().last().cloned(),
            Some(Some(DatePickerValue::Single(CalendarDate::new(2026, 6, 15))))
        );

        assert!(has_el(&h, "dp/clear"));
        h.click_key("dp/clear");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert_eq!(*clears.borrow(), 1);
        assert_eq!(emitted.borrow().last().cloned(), Some(None));
    }

    #[test]
    fn date_picker_range_pick_unlink_and_single_panel() {
        let picked = Rc::new(RefCell::new(None::<DatePickerValue>));
        let p1 = picked.clone();

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let pcb = p1.clone();
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpr")
                        .picker_type(DatePickerType::DateRange)
                        .unlink_panels(true)
                        .default_value_pair(
                            CalendarDate::new(2026, 3, 1),
                            CalendarDate::new(2026, 5, 1),
                        )
                        .on_change_any(move |v, _| {
                            *pcb.borrow_mut() = v.cloned();
                        })
                        .build(cx),
                )
            },
            (900.0, 640.0),
        );

        h.click_key("dpr/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(has_el(&h, "dpr/left/day-2026-03-10"));
        assert!(has_el(&h, "dpr/right/day-2026-05-20"));

        // Unlinked panel: shift right panel forward independently.
        h.click_key("dpr/right/next-month");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_el(&h, "dpr/left/day-2026-03-10"));
        assert!(has_el(&h, "dpr/right/day-2026-06-12"));

        // Click in reverse order (end first, then start): normalized ascending.
        h.click_key("dpr/right/day-2026-06-12");
        assert!(has_el(&h, "dpr/popup"), "stays open after first range click");
        h.click_key("dpr/left/day-2026-03-10");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!has_el(&h, "dpr/popup"));
        assert_eq!(
            *picked.borrow(),
            Some(DatePickerValue::Range(
                CalendarDate::new(2026, 3, 10),
                CalendarDate::new(2026, 6, 12)
            ))
        );

        // Single-panel mode renders only the single panel.
        let picked_sp = Rc::new(RefCell::new(None::<DatePickerValue>));
        let p2 = picked_sp.clone();
        let mut hs = RuneTestHarness::new(
            (),
            move |_, cx| {
                let pcb = p2.clone();
                col().w_full().padding(16.0).child(
                    DatePicker::new("dps")
                        .picker_type(DatePickerType::DateRange)
                        .single_panel(true)
                        .default_value(CalendarDate::new(2026, 4, 1))
                        .on_change_any(move |v, _| {
                            *pcb.borrow_mut() = v.cloned();
                        })
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        hs.click_key("dps/trigger");
        hs.pump_until_idle(1.0 / 60.0, 30);
        assert!(has_el(&hs, "dps/single/day-2026-04-05"));
        assert!(!has_el(&hs, "dps/right/prev-month"));
        hs.click_key("dps/single/day-2026-04-05");
        hs.click_key("dps/single/day-2026-04-18");
        hs.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(
            *picked_sp.borrow(),
            Some(DatePickerValue::Range(
                CalendarDate::new(2026, 4, 5),
                CalendarDate::new(2026, 4, 18)
            ))
        );
    }

    #[test]
    fn date_picker_locale_en_us_vs_zh_cn_first_day_of_week() {
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpl")
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .default_open(true)
                        .build(cx),
                )
            },
            (800.0, 600.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.pump_until_idle(1.0 / 60.0, 30);
        let wk_r = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dpl/single/wk-0"))
            .expect("wk-0")
            .rect;
        assert!(
            h.elements().iter().any(|e| {
                !e.exiting
                    && e.text.as_deref() == Some("Sun")
                    && e.rect[0] >= wk_r[0] - 1.0
                    && e.rect[0] <= wk_r[0] + wk_r[2]
            }),
            "en-US Sun-first week starts on Sun"
        );
        assert!(
            h.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("dpl/single/day-2026-05-31")),
            "en-US Sun-first June 2026 starts on May 31"
        );

        h.set_locale(ElLocale::zh_cn());
        h.pump_until_idle(1.0 / 60.0, 30);
        let wk_r = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dpl/single/wk-0"))
            .expect("wk-0")
            .rect;
        assert!(
            h.elements().iter().any(|e| {
                !e.exiting
                    && e.text.as_deref() == Some("一")
                    && e.rect[0] >= wk_r[0] - 1.0
                    && e.rect[0] <= wk_r[0] + wk_r[2]
            }),
            "zh-CN Mon-first week starts on 一"
        );
        assert!(
            !h.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("dpl/single/day-2026-05-31")),
            "zh-CN Mon-first June 2026 starts directly on June 1 (Monday)"
        );
    }

    #[test]
    fn date_picker_disabled_date_blocks_selection() {
        let picked = Rc::new(RefCell::new(None::<DatePickerValue>));
        let p1 = picked.clone();

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let pcb = p1.clone();
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpd")
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .default_open(true)
                        .disabled_date(|d| d > CalendarDate::new(2026, 6, 15))
                        .on_change_any(move |v, _| {
                            *pcb.borrow_mut() = v.cloned();
                        })
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        h.pump_until_idle(1.0 / 60.0, 30);

        h.click_key("dpd/single/day-2026-06-20");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_el(&h, "dpd/popup"));
        assert_eq!(*picked.borrow(), None);

        h.click_key("dpd/single/day-2026-06-15");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!has_el(&h, "dpd/popup"));
        assert_eq!(
            *picked.borrow(),
            Some(DatePickerValue::Single(CalendarDate::new(2026, 6, 15)))
        );
    }

    #[test]
    fn date_picker_escape_closes_and_returns_focus() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpe")
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );

        h.click_key("dpe/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(has_el(&h, "dpe/popup"));

        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!has_el(&h, "dpe/popup"));
        h.assert_focus_returned("dpe/trigger");
    }

    #[test]
    fn date_picker_zero_fps_idle_and_no_duplicate_keys() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpz")
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .shortcut(DatePickerShortcut::single(
                            "Fixed",
                            CalendarDate::new(2026, 6, 10),
                        ))
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(!h.animating() && h.next_wake().is_none(), "closed picker must be 0-FPS idle");

        h.click_key("dpz/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        h.assert_no_duplicate_keys();
        assert!(!h.animating() && h.next_wake().is_none(), "open settled picker must be 0-FPS idle");
    }

    #[test]
    fn date_picker_value_formats_and_multiple_types() {
        let d = CalendarDate::new(2026, 10, 1);
        let t = TimeValue::new(0, 0, 0);
        let expected_ms = (d.to_days() * 86_400 * 1_000).to_string();
        assert_eq!(format_date_with_value_format(d, "x", Some(t)), expected_ms);
        assert_eq!(
            format_date_with_value_format(d, "YYYY-MM-DD HH:mm:ss", Some(TimeValue::new(23, 59, 59))),
            "2026-10-01 23:59:59"
        );

        let picked = Rc::new(RefCell::new(None::<DatePickerValue>));
        let p1 = picked.clone();
        let mut hm = RuneTestHarness::new(
            (),
            move |_, cx| {
                let pcb = p1.clone();
                col().w_full().padding(16.0).child(
                    DatePicker::new("dpm")
                        .picker_type(DatePickerType::Dates)
                        .default_value(CalendarDate::new(2026, 6, 1))
                        .default_open(true)
                        .on_change_any(move |v, _| {
                            *pcb.borrow_mut() = v.cloned();
                        })
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        hm.pump_until_idle(1.0 / 60.0, 30);
        hm.click_key("dpm/single/day-2026-06-03");
        hm.click_key("dpm/single/day-2026-06-07");
        assert!(has_el(&hm, "dpm/popup"));
        assert_eq!(
            *picked.borrow(),
            Some(DatePickerValue::Multiple(vec![
                CalendarDate::new(2026, 6, 3),
                CalendarDate::new(2026, 6, 7),
            ]))
        );
        hm.click_key("dpm/footer/confirm");
        hm.pump_until_idle(1.0 / 60.0, 30);
        assert!(!has_el(&hm, "dpm/popup"));
    }
}
