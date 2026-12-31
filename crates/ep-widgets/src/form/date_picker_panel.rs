//! Element Plus `2.14.10` `DatePickerPanel` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/date-picker-panel/` and
//! `.ref/element-plus/packages/theme-chalk/src/{date-picker-panel,date-picker/*.scss}`:
//! - Full picker panel modes: `Date`, `Dates`, `Week`, `Month`, `Months`, `Year`, `Years`,
//!   `Quarter`, `Quarters`, `DateTime`, `DateRange`, `MonthRange`, `QuarterRange`, `YearRange`,
//!   and `DateTimeRange`.
//! - Reuses `ep_tokens::calendar::{CalendarDate, TimeValue}` directly (zero parallel date types).
//! - Strictly follows `cx.locale().datepicker` (`first_day_of_week`, `weeks`, `short_months`,
//!   `month_labels`, `month_before_year`, `prev_year`/`next_year`/`prev_month`/`next_month`,
//!   `year`, `now`, `cancel`, `clear`, `confirm`).
//! - Supports `shortcuts` sidebar, `disabled_date`, `border`, `disabled` (inheriting
//!   `cx.field_disabled()`), `show_week_number`, `unlink_panels`, `single_panel`, `default_value`,
//!   and tabular numerals (`theme.font_tabular(12.0)`) on all day/month/quarter/year cells.
//! - Uses `.keyboard_focus_only()` on navigation arrows, header labels, shortcuts, and cells;
//!   renders circular selected/today indicators with filled rounded pills (zero circular
//!   `.border(...)`).
//! - Instance-isolated controlled/uncontrolled state in `cx.store()` (zero `thread_local!`) and
//!   strictly `0 FPS` idle when static.

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, El, StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_LEFT, ARROW_RIGHT, CLOCK, D_ARROW_LEFT, D_ARROW_RIGHT};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::PartModifiers;
use ep_tokens::calendar::{CalendarDate, TimeValue};
use ep_tokens::locale::DatepickerLocale;
use ep_tokens::theme::ElTheme;

use crate::basic::button::{Button, ButtonType};

/// Panel width for a single calendar body (`date-picker.scss`: `width: 322px`).
pub const DATE_PICKER_PANEL_WIDTH: f32 = 322.0;
/// Panel width for a dual range calendar body (`date-range-picker.scss`: `width: 646px`).
pub const DATE_PICKER_RANGE_PANEL_WIDTH: f32 = 646.0;
/// Shortcut sidebar width (`picker-panel.scss`: `width: 110px`).
pub const DATE_PICKER_SIDEBAR_WIDTH: f32 = 110.0;
/// Inner content width for a single calendar grid (`date-picker.scss`: `width: 292px`).
const PANEL_CONTENT_WIDTH: f32 = 292.0;
/// Outer margin around single-panel calendar grid (`picker-panel.scss`: `margin: 15px`).
const PANEL_CONTENT_PAD: f32 = 15.0;
/// Outer padding around each half of a dual range panel (`date-range-picker.scss`: `padding: 16px`).
const RANGE_CONTENT_PAD: f32 = 16.0;
/// Height of each day cell row (`date-table.scss`: `height: 30px`).
const DATE_CELL_HEIGHT: f32 = 30.0;
/// Diameter of the selected/today day circle (`date-table.scss`: `24px × 24px`).
const DATE_PILL_SIZE: f32 = 24.0;
/// Height of each month/quarter/year cell (`month-table.scss`: `height: 48px`).
const PERIOD_CELL_HEIGHT: f32 = 48.0;
/// Pill height for month/quarter/year cells (`36px`).
const PERIOD_PILL_HEIGHT: f32 = 36.0;
/// Pill width for month cells (`month-table.scss`: `54px`).
const MONTH_PILL_WIDTH: f32 = 54.0;
/// Pill width for quarter cells (`quarter-table.scss`: `48px`).
const QUARTER_PILL_WIDTH: f32 = 48.0;
/// Pill width for year cells (`year-table.scss`: `60px`).
const YEAR_PILL_WIDTH: f32 = 60.0;
/// Width of the week-number column (`date-table.scss`: `width: 24px`).
const WEEK_COL_WIDTH: f32 = 24.0;
/// Vertical padding for cell inner wrappers (`date-table.scss`: `3px`).
const DATE_CELL_PAD_Y: f32 = 3.0;
/// Cell font size (`date-table.scss`: `font-size: 12px`).
const CELL_FONT_SIZE: f32 = 12.0;
/// Header label font size (`date-picker.scss`: `font-size: 16px`).
const HEADER_FONT_SIZE: f32 = 16.0;

/// Supported [`DatePickerPanel`] selection modes matching Element Plus `DatePickerType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DatePickerPanelType {
    #[default]
    Date,
    Dates,
    Week,
    Month,
    Months,
    Year,
    Years,
    Quarter,
    Quarters,
    DateTime,
    DateRange,
    MonthRange,
    QuarterRange,
    YearRange,
    DateTimeRange,
}

impl DatePickerPanelType {
    /// Canonical Element Plus `type` prop name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Dates => "dates",
            Self::Week => "week",
            Self::Month => "month",
            Self::Months => "months",
            Self::Year => "year",
            Self::Years => "years",
            Self::Quarter => "quarter",
            Self::Quarters => "quarters",
            Self::DateTime => "datetime",
            Self::DateRange => "daterange",
            Self::MonthRange => "monthrange",
            Self::QuarterRange => "quarterrange",
            Self::YearRange => "yearrange",
            Self::DateTimeRange => "datetimerange",
        }
    }

    /// Parses an Element Plus `type` string.
    pub fn from_str_name(s: &str) -> Option<Self> {
        Some(match s {
            "date" => Self::Date,
            "dates" => Self::Dates,
            "week" => Self::Week,
            "month" => Self::Month,
            "months" => Self::Months,
            "year" => Self::Year,
            "years" => Self::Years,
            "quarter" => Self::Quarter,
            "quarters" => Self::Quarters,
            "datetime" => Self::DateTime,
            "daterange" => Self::DateRange,
            "monthrange" => Self::MonthRange,
            "quarterrange" => Self::QuarterRange,
            "yearrange" => Self::YearRange,
            "datetimerange" => Self::DateTimeRange,
            _ => return None,
        })
    }

    /// All 15 Element Plus `DatePickerPanel` modes in official `all-types.vue` order.
    pub const fn all() -> &'static [Self] {
        &[
            Self::Year,
            Self::Years,
            Self::Month,
            Self::Months,
            Self::Date,
            Self::Dates,
            Self::Week,
            Self::Quarter,
            Self::Quarters,
            Self::QuarterRange,
            Self::DateTime,
            Self::DateTimeRange,
            Self::DateRange,
            Self::MonthRange,
            Self::YearRange,
        ]
    }

    /// Returns `true` for range selection modes.
    pub const fn is_range(self) -> bool {
        matches!(
            self,
            Self::DateRange
                | Self::MonthRange
                | Self::QuarterRange
                | Self::YearRange
                | Self::DateTimeRange
        )
    }

    /// Returns `true` for multi-selection modes (`Dates`, `Months`, `Years`, `Quarters`).
    pub const fn is_multiple(self) -> bool {
        matches!(
            self,
            Self::Dates | Self::Months | Self::Years | Self::Quarters
        )
    }

    /// Returns `true` for modes with time editing (`DateTime`, `DateTimeRange`).
    pub const fn has_time(self) -> bool {
        matches!(self, Self::DateTime | Self::DateTimeRange)
    }
}

/// Value representation for [`DatePickerPanel`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum DatePickerPanelValue {
    #[default]
    Empty,
    Single(CalendarDate),
    DateTime(CalendarDate, TimeValue),
    Multiple(Vec<CalendarDate>),
    Range(CalendarDate, CalendarDate),
    DateTimeRange((CalendarDate, TimeValue), (CalendarDate, TimeValue)),
}

impl DatePickerPanelValue {
    /// Returns `true` when no date/range is selected.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Multiple(items) => items.is_empty(),
            _ => false,
        }
    }

    /// Returns the single selected date (or date part of `DateTime`).
    pub const fn as_single(&self) -> Option<CalendarDate> {
        match self {
            Self::Single(d) | Self::DateTime(d, _) => Some(*d),
            _ => None,
        }
    }

    /// Returns `(date, time)` when the value is [`Self::DateTime`].
    pub const fn as_datetime(&self) -> Option<(CalendarDate, TimeValue)> {
        match self {
            Self::DateTime(d, t) => Some((*d, *t)),
            _ => None,
        }
    }

    /// Returns the selected slice when the value is [`Self::Multiple`].
    pub fn as_multiple(&self) -> Option<&[CalendarDate]> {
        match self {
            Self::Multiple(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    /// Returns `(start, end)` for range values (ignoring time components).
    pub const fn as_range(&self) -> Option<(CalendarDate, CalendarDate)> {
        match self {
            Self::Range(a, b) => Some((*a, *b)),
            Self::DateTimeRange((a, _), (b, _)) => Some((*a, *b)),
            _ => None,
        }
    }

    /// Returns a primary anchor date used to seed the initial calendar viewport.
    pub fn primary_date(&self) -> Option<CalendarDate> {
        match self {
            Self::Empty => None,
            Self::Single(d) | Self::DateTime(d, _) => Some(*d),
            Self::Multiple(items) => items.first().copied(),
            Self::Range(a, _) | Self::DateTimeRange((a, _), _) => Some(*a),
        }
    }

    /// Formats a human-readable summary suitable for readouts and tests.
    pub fn format_summary(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Single(d) => d.format_iso(),
            Self::DateTime(d, t) => format!("{} {}", d.format_iso(), t.format_hms()),
            Self::Multiple(items) => items
                .iter()
                .map(|d| d.format_iso())
                .collect::<Vec<_>>()
                .join(", "),
            Self::Range(a, b) => format!("{} ~ {}", a.format_iso(), b.format_iso()),
            Self::DateTimeRange((a, ta), (b, tb)) => {
                format!(
                    "{} {} ~ {} {}",
                    a.format_iso(),
                    ta.format_hms(),
                    b.format_iso(),
                    tb.format_hms()
                )
            }
        }
    }
}

/// Sidebar shortcut entry matching Element Plus `shortcuts`.
#[derive(Clone)]
pub struct DatePickerPanelShortcut {
    pub text: String,
    pub value: Rc<dyn Fn() -> DatePickerPanelValue>,
}

impl std::fmt::Debug for DatePickerPanelShortcut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DatePickerPanelShortcut")
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

impl DatePickerPanelShortcut {
    /// Creates a shortcut evaluated lazily when clicked.
    pub fn new(
        text: impl Into<String>,
        value: impl Fn() -> DatePickerPanelValue + 'static,
    ) -> Self {
        Self {
            text: text.into(),
            value: Rc::new(value),
        }
    }

    /// Creates a shortcut resolving to a fixed [`DatePickerPanelValue`].
    pub fn value(text: impl Into<String>, value: DatePickerPanelValue) -> Self {
        Self::new(text, move || value.clone())
    }

    /// Creates a shortcut resolving to a single [`CalendarDate`].
    pub fn date(text: impl Into<String>, date: CalendarDate) -> Self {
        Self::value(text, DatePickerPanelValue::Single(date))
    }

    /// Creates a shortcut resolving to a `[start, end]` date range.
    pub fn range(text: impl Into<String>, start: CalendarDate, end: CalendarDate) -> Self {
        Self::value(text, DatePickerPanelValue::Range(start, end))
    }
}

/// Predicate returning `true` when `date` should be disabled.
pub type DatePickerPanelDisabledFn = Rc<dyn Fn(CalendarDate) -> bool>;

/// Type-erased change callback invoked when selection changes.
pub type DatePickerPanelChangeFn = Rc<dyn Fn(StateAccess<'_>, &DatePickerPanelValue, &mut Tx)>;

/// Semantic sub-parts of [`DatePickerPanel`] customizable via [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DatePickerPanelPart {
    Root,
    Sidebar,
    Shortcut,
    Header,
    HeaderLabel,
    NavButton,
    Content,
    Cell,
    Footer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SubView {
    #[default]
    Default,
    Month,
    Year,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GridKind {
    Date,
    Month,
    Quarter,
    Year,
}

#[derive(Clone, Debug)]
struct DatePickerPanelState {
    initialized: bool,
    last_type: DatePickerPanelType,
    value: DatePickerPanelValue,
    left_view: CalendarDate,
    right_view: CalendarDate,
    sub_view: SubView,
    range_anchor: Option<CalendarDate>,
    range_hover: Option<CalendarDate>,
    hover_week: Option<CalendarDate>,
    start_time: TimeValue,
    end_time: TimeValue,
}

impl Default for DatePickerPanelState {
    fn default() -> Self {
        let today = CalendarDate::today().first_of_month();
        Self {
            initialized: false,
            last_type: DatePickerPanelType::Date,
            value: DatePickerPanelValue::Empty,
            left_view: today,
            right_view: today.add_months(1),
            sub_view: SubView::Default,
            range_anchor: None,
            range_hover: None,
            hover_week: None,
            start_time: TimeValue::default(),
            end_time: TimeValue::default(),
        }
    }
}

/// Computes the exact `6 × 7` calendar grid for `(view_year, view_month)` starting on
/// `first_day_of_week` (`0 = Sun .. 6 = Sat`, or `7 = Sun`).
pub fn build_date_grid(
    view_year: i32,
    view_month: u8,
    first_day_of_week: u8,
) -> [[CalendarDate; 7]; 6] {
    let first = CalendarDate::new(view_year, view_month.clamp(1, 12), 1);
    let start = first.start_of_week_with(first_day_of_week);
    std::array::from_fn(|r| std::array::from_fn(|c| start.add_days((r * 7 + c) as i32)))
}

fn normalize_view_date(date: CalendarDate, ty: DatePickerPanelType) -> CalendarDate {
    match ty {
        DatePickerPanelType::Year | DatePickerPanelType::Years | DatePickerPanelType::YearRange => {
            CalendarDate::new(date.decade_start(), 1, 1)
        }
        DatePickerPanelType::Month
        | DatePickerPanelType::Months
        | DatePickerPanelType::MonthRange
        | DatePickerPanelType::Quarter
        | DatePickerPanelType::Quarters
        | DatePickerPanelType::QuarterRange => CalendarDate::new(date.year, 1, 1),
        DatePickerPanelType::Date
        | DatePickerPanelType::Dates
        | DatePickerPanelType::Week
        | DatePickerPanelType::DateTime
        | DatePickerPanelType::DateRange
        | DatePickerPanelType::DateTimeRange => date.first_of_month(),
    }
}

fn advance_panel_date(date: CalendarDate, ty: DatePickerPanelType, delta: i32) -> CalendarDate {
    match ty {
        DatePickerPanelType::Year | DatePickerPanelType::Years | DatePickerPanelType::YearRange => {
            CalendarDate::new(date.decade_start() + delta * 10, 1, 1)
        }
        DatePickerPanelType::Month
        | DatePickerPanelType::Months
        | DatePickerPanelType::MonthRange
        | DatePickerPanelType::Quarter
        | DatePickerPanelType::Quarters
        | DatePickerPanelType::QuarterRange => CalendarDate::new(date.year + delta, 1, 1),
        DatePickerPanelType::Date
        | DatePickerPanelType::Dates
        | DatePickerPanelType::Week
        | DatePickerPanelType::DateTime
        | DatePickerPanelType::DateRange
        | DatePickerPanelType::DateTimeRange => date.add_months(delta).first_of_month(),
    }
}

fn grid_kind_for(ty: DatePickerPanelType, sub_view: SubView) -> GridKind {
    match sub_view {
        SubView::Year => GridKind::Year,
        SubView::Month => GridKind::Month,
        SubView::Default => match ty {
            DatePickerPanelType::Year
            | DatePickerPanelType::Years
            | DatePickerPanelType::YearRange => GridKind::Year,
            DatePickerPanelType::Month
            | DatePickerPanelType::Months
            | DatePickerPanelType::MonthRange => GridKind::Month,
            DatePickerPanelType::Quarter
            | DatePickerPanelType::Quarters
            | DatePickerPanelType::QuarterRange => GridKind::Quarter,
            DatePickerPanelType::Date
            | DatePickerPanelType::Dates
            | DatePickerPanelType::Week
            | DatePickerPanelType::DateTime
            | DatePickerPanelType::DateRange
            | DatePickerPanelType::DateTimeRange => GridKind::Date,
        },
    }
}

fn is_month_disabled(
    year: i32,
    month: u8,
    disabled_date: Option<&DatePickerPanelDisabledFn>,
) -> bool {
    let Some(f) = disabled_date else {
        return false;
    };
    let days = CalendarDate::days_in_month(year, month);
    (1..=days).all(|d| f(CalendarDate::new(year, month, d)))
}

fn is_quarter_disabled(
    year: i32,
    quarter: u8,
    disabled_date: Option<&DatePickerPanelDisabledFn>,
) -> bool {
    let Some(f) = disabled_date else {
        return false;
    };
    let start_m = (quarter.saturating_sub(1).min(3)) * 3 + 1;
    (start_m..start_m + 3).all(|m| is_month_disabled(year, m, Some(f)))
}

fn is_year_disabled(year: i32, disabled_date: Option<&DatePickerPanelDisabledFn>) -> bool {
    let Some(f) = disabled_date else {
        return false;
    };
    (1..=12).all(|m| is_month_disabled(year, m, Some(f)))
}

fn canonical_key_for_unit(date: CalendarDate, kind: GridKind) -> CalendarDate {
    match kind {
        GridKind::Date => date,
        GridKind::Month => CalendarDate::new(date.year, date.month, 1),
        GridKind::Quarter => {
            let start_m = (date.quarter() - 1) * 3 + 1;
            CalendarDate::new(date.year, start_m, 1)
        }
        GridKind::Year => CalendarDate::new(date.year, 1, 1),
    }
}

fn unit_eq(a: CalendarDate, b: CalendarDate, kind: GridKind) -> bool {
    match kind {
        GridKind::Date => a == b,
        GridKind::Month => a.year == b.year && a.month == b.month,
        GridKind::Quarter => a.year == b.year && a.quarter() == b.quarter(),
        GridKind::Year => a.year == b.year,
    }
}

fn unit_in_range(d: CalendarDate, a: CalendarDate, b: CalendarDate, kind: GridKind) -> bool {
    match kind {
        GridKind::Date => d.is_between(a, b),
        GridKind::Month => {
            let idx = d.month_index();
            let lo = a.month_index().min(b.month_index());
            let hi = a.month_index().max(b.month_index());
            idx >= lo && idx <= hi
        }
        GridKind::Quarter => {
            let q_idx = |x: CalendarDate| x.year * 4 + (x.quarter() as i32 - 1);
            let idx = q_idx(d);
            let lo = q_idx(a).min(q_idx(b));
            let hi = q_idx(a).max(q_idx(b));
            idx >= lo && idx <= hi
        }
        GridKind::Year => {
            let lo = a.year.min(b.year);
            let hi = a.year.max(b.year);
            d.year >= lo && d.year <= hi
        }
    }
}

fn ordered_range_endpoints(
    value: &DatePickerPanelValue,
    anchor: Option<CalendarDate>,
    hover: Option<CalendarDate>,
) -> Option<(CalendarDate, CalendarDate)> {
    if let Some(a) = anchor {
        let b = hover.unwrap_or(a);
        return if b < a { Some((b, a)) } else { Some((a, b)) };
    }
    value.as_range().map(|(a, b)| if b < a { (b, a) } else { (a, b) })
}

fn resolve_store_key(key: Option<String>, panel_type: DatePickerPanelType) -> String {
    key.unwrap_or_else(|| format!("el-date-picker-panel-{}", panel_type.as_str()))
}

fn tabular_style(theme: &ElTheme, size: f32, weight: f32, lh: f32) -> TextStyle {
    let mut style = theme.font_tabular(size).lh(lh);
    style.weight = weight;
    style
}

fn emit_change(
    on_change: &Option<DatePickerPanelChangeFn>,
    mut s: StateAccess<'_>,
    val: &DatePickerPanelValue,
    tx: &mut Tx,
) {
    if let Some(cb) = on_change {
        cb(s.reborrow(), val, tx);
    }
}

fn navigate_panel(
    st: &mut DatePickerPanelState,
    ty: DatePickerPanelType,
    is_right_side: bool,
    unlink_panels: bool,
    year_delta: i32,
    month_delta: i32,
) {
    let apply_delta = |d: CalendarDate| -> CalendarDate {
        let mut next = d;
        if year_delta != 0 {
            next = next.add_years(year_delta);
        }
        if month_delta != 0 {
            next = next.add_months(month_delta);
        }
        normalize_view_date(next, ty)
    };

    if !ty.is_range() {
        st.left_view = apply_delta(st.left_view);
        st.right_view = advance_panel_date(st.left_view, ty, 1);
        return;
    }

    if !unlink_panels {
        let shifted = if is_right_side {
            apply_delta(st.right_view)
        } else {
            apply_delta(st.left_view)
        };
        if is_right_side {
            st.right_view = shifted;
            st.left_view = advance_panel_date(shifted, ty, -1);
        } else {
            st.left_view = shifted;
            st.right_view = advance_panel_date(shifted, ty, 1);
        }
    } else if is_right_side {
        let next_right = apply_delta(st.right_view);
        let min_right = advance_panel_date(st.left_view, ty, 1);
        st.right_view = if next_right < min_right {
            min_right
        } else {
            next_right
        };
    } else {
        let next_left = apply_delta(st.left_view);
        let max_left = advance_panel_date(st.right_view, ty, -1);
        st.left_view = if next_left > max_left {
            max_left
        } else {
            next_left
        };
    }
}

/// Element Plus `2.14.10` inline `DatePickerPanel` builder (`<el-date-picker-panel>`).
pub struct DatePickerPanel {
    key: Option<String>,
    panel_type: DatePickerPanelType,
    value: Option<DatePickerPanelValue>,
    default_value: Option<CalendarDate>,
    default_panel_value: Option<DatePickerPanelValue>,
    default_time: Option<TimeValue>,
    border: bool,
    disabled: Option<bool>,
    show_week_number: bool,
    unlink_panels: bool,
    single_panel: bool,
    show_now: bool,
    show_confirm: bool,
    show_footer: bool,
    disabled_date: Option<DatePickerPanelDisabledFn>,
    shortcuts: Vec<DatePickerPanelShortcut>,
    on_change: Option<DatePickerPanelChangeFn>,
    on_confirm: Option<DatePickerPanelChangeFn>,
    parts: PartModifiers<DatePickerPanelPart>,
}

impl Default for DatePickerPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl DatePickerPanel {
    /// Creates an uncontrolled `Date` panel matching Element Plus defaults (`border = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            panel_type: DatePickerPanelType::Date,
            value: None,
            default_value: None,
            default_panel_value: None,
            default_time: None,
            border: true,
            disabled: None,
            show_week_number: false,
            unlink_panels: false,
            single_panel: false,
            show_now: true,
            show_confirm: false,
            show_footer: false,
            disabled_date: None,
            shortcuts: Vec::new(),
            on_change: None,
            on_confirm: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key and `WidgetStore` slot key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the picker mode (`Date`, `Dates`, `Week`, `Month`, `Months`, `Year`, `Years`,
    /// `Quarter`, `Quarters`, `DateTime`, `DateRange`, `MonthRange`, `QuarterRange`,
    /// `YearRange`, `DateTimeRange`).
    pub fn panel_type(mut self, panel_type: DatePickerPanelType) -> Self {
        self.panel_type = panel_type;
        self
    }

    /// Sets the controlled selection value.
    pub fn value(mut self, value: DatePickerPanelValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Alias for [`Self::value`] matching Element Plus `modelValue`.
    pub fn model_value(self, value: DatePickerPanelValue) -> Self {
        self.value(value)
    }

    /// Optional controlled value (`None` leaves the panel uncontrolled via `WidgetStore`).
    pub fn value_opt(mut self, value: Option<DatePickerPanelValue>) -> Self {
        self.value = value;
        self
    }

    /// Sets the default calendar viewport date when no value is selected yet.
    pub fn default_value(mut self, date: CalendarDate) -> Self {
        self.default_value = Some(date);
        self
    }

    /// Seeds the initial selection in uncontrolled mode.
    pub fn default_panel_value(mut self, value: DatePickerPanelValue) -> Self {
        self.default_panel_value = Some(value);
        self
    }

    /// Sets the initial wall-clock time for `DateTime` / `DateTimeRange` modes.
    pub fn default_time(mut self, time: TimeValue) -> Self {
        self.default_time = Some(time);
        self
    }

    /// Controls whether the outer `1px` border is rendered (default `true`).
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Explicitly disables or enables interaction (`None` inherits `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Displays calendar week numbers in a leading column for date grids.
    pub fn show_week_number(mut self, show: bool) -> Self {
        self.show_week_number = show;
        self
    }

    /// Unlinks left and right navigation in dual range panels.
    pub fn unlink_panels(mut self, unlink: bool) -> Self {
        self.unlink_panels = unlink;
        self
    }

    /// Renders a single calendar body even in range modes (`single-panel`).
    pub fn single_panel(mut self, single: bool) -> Self {
        self.single_panel = single;
        self
    }

    /// Shows or hides the `Now` footer action (default `true`).
    pub fn show_now(mut self, show: bool) -> Self {
        self.show_now = show;
        self
    }

    /// Shows or hides the `Confirm` footer button (default `false`; always shown for `DateTime*`).
    pub fn show_confirm(mut self, show: bool) -> Self {
        self.show_confirm = show;
        self
    }

    /// Forces displaying the footer action bar.
    pub fn show_footer(mut self, show: bool) -> Self {
        self.show_footer = show;
        self
    }

    /// Supplies a predicate determining disabled calendar dates.
    pub fn disabled_date(mut self, f: impl Fn(CalendarDate) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(f));
        self
    }

    /// Supplies an optional shared disabled-date predicate.
    pub fn disabled_date_fn(mut self, f: Option<DatePickerPanelDisabledFn>) -> Self {
        self.disabled_date = f;
        self
    }

    /// Appends a single shortcut entry to the left sidebar.
    pub fn shortcut(mut self, shortcut: DatePickerPanelShortcut) -> Self {
        self.shortcuts.push(shortcut);
        self
    }

    /// Appends shortcut entries to the left sidebar.
    pub fn shortcuts(
        mut self,
        shortcuts: impl IntoIterator<Item = DatePickerPanelShortcut>,
    ) -> Self {
        self.shortcuts.extend(shortcuts);
        self
    }

    /// Registers a typed state change callback.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DatePickerPanelValue) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// Registers a typed state + [`Tx`] change callback.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &DatePickerPanelValue, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    /// Registers a state-erased change callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(&DatePickerPanelValue, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Registers a pre-built type-erased change handler.
    pub fn on_change_handler(mut self, handler: DatePickerPanelChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Registers a state-erased confirm callback invoked by the footer `Confirm` button.
    pub fn on_confirm_any(
        mut self,
        f: impl Fn(&DatePickerPanelValue, &mut Tx) + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Attaches a [`PartModifiers<DatePickerPanelPart>`] set.
    pub fn parts(mut self, parts: PartModifiers<DatePickerPanelPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier for a specific [`DatePickerPanelPart`].
    pub fn map_part(
        mut self,
        part: DatePickerPanelPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier for the assembled root panel element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `DatePickerPanel` element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let disabled = self.disabled.unwrap_or_else(|| cx.field_disabled());
        let is_controlled = self.value.is_some();
        let panel_type = self.panel_type;
        let store_key = resolve_store_key(self.key, panel_type);
        let scope = cx.scope().to_owned();
        let store = cx.store().clone();

        let seed_value = self
            .value
            .clone()
            .or_else(|| self.default_panel_value.clone())
            .unwrap_or(DatePickerPanelValue::Empty);
        let seed_date = seed_value
            .primary_date()
            .or(self.default_value)
            .unwrap_or_else(CalendarDate::today);
        let init_left = normalize_view_date(seed_date, panel_type);
        let init_right = advance_panel_date(init_left, panel_type, 1);
        let init_start_time = match &seed_value {
            DatePickerPanelValue::DateTime(_, t) => *t,
            DatePickerPanelValue::DateTimeRange((_, t), _) => *t,
            _ => self.default_time.unwrap_or_default(),
        };
        let init_end_time = match &seed_value {
            DatePickerPanelValue::DateTimeRange(_, (_, t)) => *t,
            _ => self.default_time.unwrap_or_default(),
        };

        let mut state = store.get_or_insert_with(&scope, &store_key, || DatePickerPanelState {
            initialized: true,
            last_type: panel_type,
            value: seed_value.clone(),
            left_view: init_left,
            right_view: init_right,
            sub_view: SubView::Default,
            range_anchor: None,
            range_hover: None,
            hover_week: None,
            start_time: init_start_time,
            end_time: init_end_time,
        });

        if !state.initialized || state.last_type != panel_type {
            let base = if is_controlled {
                self.value
                    .as_ref()
                    .and_then(DatePickerPanelValue::primary_date)
                    .or(self.default_value)
                    .unwrap_or(state.left_view)
            } else {
                self.default_value.unwrap_or(state.left_view)
            };
            let next_left = normalize_view_date(base, panel_type);
            let next_right = advance_panel_date(next_left, panel_type, 1);
            let prev_type = state.last_type;
            state.initialized = true;
            state.last_type = panel_type;
            state.left_view = next_left;
            state.right_view = next_right;
            state.sub_view = SubView::Default;
            state.range_anchor = None;
            state.range_hover = None;
            state.hover_week = None;
            if prev_type != panel_type && !is_controlled {
                state.value = DatePickerPanelValue::Empty;
            }
            store.set_silent(&scope, &store_key, state.clone());
        }

        let active_value = match &self.value {
            Some(v) => v.clone(),
            None => state.value.clone(),
        };

        let today = CalendarDate::today();
        let has_shortcuts = !self.shortcuts.is_empty();
        let show_dual = panel_type.is_range() && !self.single_panel;
        let show_footer = self.show_footer || self.show_confirm || panel_type.has_time();
        let body_width = if show_dual {
            DATE_PICKER_RANGE_PANEL_WIDTH
        } else {
            DATE_PICKER_PANEL_WIDTH
        };
        let total_width = if has_shortcuts {
            body_width + DATE_PICKER_SIDEBAR_WIDTH
        } else {
            body_width
        };

        let ctx = PanelBuildCtx {
            cx,
            theme,
            dp,
            store: &store,
            scope: &scope,
            store_key: &store_key,
            panel_type,
            disabled,
            is_controlled,
            show_week_number: self.show_week_number,
            unlink_panels: self.unlink_panels,
            today,
            state: &state,
            active_value: &active_value,
            disabled_date: &self.disabled_date,
            on_change: &self.on_change,
            parts: &self.parts,
        };

        let mut main_col = col().w(body_width).min_w(0.0).shrink_by(0.0);

        if panel_type.has_time() {
            main_col = main_col.child(build_time_header(&ctx));
        }

        if show_dual {
            let left_half = build_grid_panel(&ctx, state.left_view, false, true);
            let right_half = build_grid_panel(&ctx, state.right_view, true, true);
            main_col = main_col.child(
                row()
                    .w_full()
                    .min_w(0.0)
                    .child(left_half)
                    .child(right_half),
            );
        } else {
            main_col = main_col.child(build_grid_panel(&ctx, state.left_view, false, false));
        }

        let body_row = if has_shortcuts {
            row()
                .w_full()
                .min_w(0.0)
                .child(build_sidebar(&ctx, &self.shortcuts))
                .child(main_col)
        } else {
            row().w_full().min_w(0.0).child(main_col)
        };

        let mut root = col()
            .key(store_key.clone())
            .w(total_width)
            .shrink_by(0.0)
            .fill(theme.bg_color_overlay)
            .radius(theme.border_radius_base)
            .clip_x()
            .role("group")
            .label(match panel_type {
                DatePickerPanelType::Month
                | DatePickerPanelType::Months
                | DatePickerPanelType::MonthRange => dp.month_table_prompt.clone(),
                DatePickerPanelType::Quarter
                | DatePickerPanelType::Quarters
                | DatePickerPanelType::QuarterRange => dp.quarter_table_prompt.clone(),
                DatePickerPanelType::Year
                | DatePickerPanelType::Years
                | DatePickerPanelType::YearRange => dp.year_table_prompt.clone(),
                _ => dp.date_table_prompt.clone(),
            })
            .child(body_row);

        if self.border {
            root = root
                .border(1.0, theme.border_color_lighter)
                .border_layout();
        }
        if disabled {
            root = root.aria_disabled(true);
        }
        if show_footer {
            root = root.child(build_footer(
                &ctx,
                self.show_now,
                self.show_confirm || panel_type.has_time(),
                &self.on_confirm,
            ));
        }

        self.parts.apply_root(root, theme)
    }
}

struct PanelBuildCtx<'a> {
    cx: &'a UiCtx,
    theme: &'a ElTheme,
    dp: &'a DatepickerLocale,
    store: &'a ep_primitives::store::WidgetStore,
    scope: &'a str,
    store_key: &'a str,
    panel_type: DatePickerPanelType,
    disabled: bool,
    is_controlled: bool,
    show_week_number: bool,
    unlink_panels: bool,
    today: CalendarDate,
    state: &'a DatePickerPanelState,
    active_value: &'a DatePickerPanelValue,
    disabled_date: &'a Option<DatePickerPanelDisabledFn>,
    on_change: &'a Option<DatePickerPanelChangeFn>,
    parts: &'a PartModifiers<DatePickerPanelPart>,
}

fn build_sidebar(ctx: &PanelBuildCtx<'_>, shortcuts: &[DatePickerPanelShortcut]) -> El {
    let theme = ctx.theme;
    let mut sidebar = col()
        .key(format!("{}-sidebar", ctx.store_key))
        .w(DATE_PICKER_SIDEBAR_WIDTH)
        .shrink_by(0.0)
        .pt(6.0)
        .pb(6.0)
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter);

    for (idx, shortcut) in shortcuts.iter().enumerate() {
        let fg = if ctx.disabled {
            theme.text_color_disabled
        } else {
            theme.text_color_regular
        };
        let mut btn = row()
            .key(format!("{}-shortcut-{idx}", ctx.store_key))
            .w_full()
            .h(28.0)
            .pl(12.0)
            .pr(8.0)
            .center_y()
            .role("button")
            .label(shortcut.text.clone())
            .focusable(!ctx.disabled)
            .keyboard_focus_only()
            .cursor(if ctx.disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .child(
                text(shortcut.text.clone())
                    .font(TextStyle::new(14.0, 400.0).lh(28.0))
                    .color(fg)
                    .truncate(),
            );

        if ctx.disabled {
            btn = btn.aria_disabled(true);
        } else {
            let st_h = ctx.store.clone();
            let sc_h = ctx.scope.to_owned();
            let sk_h = ctx.store_key.to_owned();
            let val_fn = Rc::clone(&shortcut.value);
            let ty = ctx.panel_type;
            let is_ctrl = ctx.is_controlled;
            let on_change = ctx.on_change.clone();
            btn = btn
                .hover_fill(theme.fill_color_light)
                .press_on_return()
                .on_press(TxHandler::from_erased(move |s, tx: &mut Tx| {
                    let picked = val_fn();
                    st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                        if let Some(d) = picked.primary_date() {
                            st.left_view = normalize_view_date(d, ty);
                            st.right_view = advance_panel_date(st.left_view, ty, 1);
                        }
                        match &picked {
                            DatePickerPanelValue::DateTime(_, t) => st.start_time = *t,
                            DatePickerPanelValue::DateTimeRange((_, ta), (_, tb)) => {
                                st.start_time = *ta;
                                st.end_time = *tb;
                            }
                            _ => {}
                        }
                        st.sub_view = SubView::Default;
                        st.range_anchor = None;
                        st.range_hover = None;
                        if !is_ctrl {
                            st.value = picked.clone();
                        }
                    });
                    emit_change(&on_change, s, &picked, tx);
                }));
        }

        let btn = ctx.parts.apply_part(DatePickerPanelPart::Shortcut, btn, theme);
        sidebar = sidebar.child(btn);
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::Sidebar, sidebar, theme)
}

fn build_time_header(ctx: &PanelBuildCtx<'_>) -> El {
    let theme = ctx.theme;
    let dp = ctx.dp;
    let bar = match ctx.panel_type {
        DatePickerPanelType::DateTime => {
            let date_str = ctx
                .active_value
                .as_single()
                .map_or_else(|| dp.select_date.clone(), CalendarDate::format_iso);
            row()
                .w_full()
                .center_y()
                .gap(8.0)
                .child(
                    row()
                        .grow(1.0)
                        .min_w(0.0)
                        .h(24.0)
                        .px(8.0)
                        .center_y()
                        .radius(theme.border_radius_base)
                        .border(1.0, theme.border_color_light)
                        .fill(if ctx.disabled {
                            theme.disabled_bg_color
                        } else {
                            theme.fill_color_blank
                        })
                        .child(
                            text(date_str)
                                .font(tabular_style(theme, 12.0, 400.0, 20.0))
                                .color(if ctx.active_value.as_single().is_some() && !ctx.disabled {
                                    theme.text_color_regular
                                } else {
                                    theme.text_color_placeholder
                                })
                                .truncate(),
                        ),
                )
                .child(build_time_stepper(ctx, false))
        }
        DatePickerPanelType::DateTimeRange => {
            let (start_s, end_s) = match ctx.active_value.as_range() {
                Some((a, b)) => (a.format_iso(), b.format_iso()),
                None => (dp.start_date.clone(), dp.end_date.clone()),
            };
            row()
                .w_full()
                .flex_wrap()
                .center_y()
                .gap(8.0)
                .child(
                    row()
                        .grow(1.0)
                        .min_w(220.0)
                        .center_y()
                        .gap(6.0)
                        .child(
                            text(start_s)
                                .font(tabular_style(theme, 12.0, 400.0, 20.0))
                                .color(theme.text_color_regular),
                        )
                        .child(build_time_stepper(ctx, false)),
                )
                .child(
                    ElIcon::new(&ARROW_RIGHT)
                        .size(12.0)
                        .color(theme.text_color_secondary)
                        .build(ctx.cx),
                )
                .child(
                    row()
                        .grow(1.0)
                        .min_w(220.0)
                        .center_y()
                        .gap(6.0)
                        .child(
                            text(end_s)
                                .font(tabular_style(theme, 12.0, 400.0, 20.0))
                                .color(theme.text_color_regular),
                        )
                        .child(build_time_stepper(ctx, true)),
                )
        }
        _ => row(),
    };

    col()
        .key(format!("{}-time-header", ctx.store_key))
        .w_full()
        .px(10.0)
        .py(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(bar)
}

fn build_time_stepper(ctx: &PanelBuildCtx<'_>, is_end: bool) -> El {
    let theme = ctx.theme;
    let tv = if is_end {
        ctx.state.end_time
    } else {
        ctx.state.start_time
    };
    let tag = if is_end { "end" } else { "start" };
    let make_step_btn = |unit: &str, delta: i32, sym: &str| {
        let mut b = row()
            .key(format!("{}-time-{tag}-{unit}-{}", ctx.store_key, if delta > 0 { "inc" } else { "dec" }))
            .size(18.0, 22.0)
            .center()
            .radius(theme.border_radius_small)
            .role("button")
            .label(format!("{} {unit}", if delta > 0 { "+" } else { "-" }))
            .focusable(!ctx.disabled)
            .keyboard_focus_only()
            .cursor(if ctx.disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .child(
                text(sym.to_owned())
                    .font(tabular_style(theme, 11.0, 500.0, 14.0))
                    .color(if ctx.disabled {
                        theme.text_color_disabled
                    } else {
                        theme.text_color_regular
                    }),
            );
        if ctx.disabled {
            b = b.aria_disabled(true);
        } else {
            let st_h = ctx.store.clone();
            let sc_h = ctx.scope.to_owned();
            let sk_h = ctx.store_key.to_owned();
            let is_ctrl = ctx.is_controlled;
            let ty = ctx.panel_type;
            let cur_val = ctx.active_value.clone();
            let on_change = ctx.on_change.clone();
            b = b
                .hover_fill(theme.fill_color_light)
                .press_on_return()
                .on_press(TxHandler::from_erased(move |s, tx: &mut Tx| {
                    let mut emitted: Option<DatePickerPanelValue> = None;
                    st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                        let base_t = if is_end { st.end_time } else { st.start_time };
                        let next_t = base_t.add_seconds(delta);
                        if is_end {
                            st.end_time = next_t;
                        } else {
                            st.start_time = next_t;
                        }
                        let source_v = if is_ctrl { &cur_val } else { &st.value };
                        let updated = match (ty, source_v) {
                            (DatePickerPanelType::DateTime, DatePickerPanelValue::DateTime(d, _))
                            | (DatePickerPanelType::DateTime, DatePickerPanelValue::Single(d)) => {
                                Some(DatePickerPanelValue::DateTime(*d, next_t))
                            }
                            (
                                DatePickerPanelType::DateTimeRange,
                                DatePickerPanelValue::DateTimeRange((a, ta), (b, tb)),
                            ) => {
                                let pair = if is_end {
                                    ((*a, *ta), (*b, next_t))
                                } else {
                                    ((*a, next_t), (*b, *tb))
                                };
                                Some(DatePickerPanelValue::DateTimeRange(pair.0, pair.1))
                            }
                            _ => None,
                        };
                        if let Some(u) = updated {
                            if !is_ctrl {
                                st.value = u.clone();
                            }
                            emitted = Some(u);
                        }
                    });
                    if let Some(u) = emitted {
                        emit_change(&on_change, s, &u, tx);
                    }
                }));
        }
        b
    };

    row()
        .key(format!("{}-time-{tag}", ctx.store_key))
        .h(24.0)
        .px(4.0)
        .gap(2.0)
        .center_y()
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_light)
        .fill(if ctx.disabled {
            theme.disabled_bg_color
        } else {
            theme.fill_color_blank
        })
        .child(
            ElIcon::new(&CLOCK)
                .size(12.0)
                .color(theme.text_color_secondary)
                .build(ctx.cx),
        )
        .child(make_step_btn("h", -3600, "−"))
        .child(
            text(tv.format_hms())
                .font(tabular_style(theme, 12.0, 400.0, 20.0))
                .color(if ctx.disabled {
                    theme.text_color_disabled
                } else {
                    theme.text_color_regular
                }),
        )
        .child(make_step_btn("h", 3600, "+"))
        .child(make_step_btn("m", 60, "m"))
}

fn build_grid_panel(
    ctx: &PanelBuildCtx<'_>,
    view_date: CalendarDate,
    is_right_side: bool,
    is_dual: bool,
) -> El {
    let theme = ctx.theme;
    let effective_sub = if is_dual {
        SubView::Default
    } else {
        ctx.state.sub_view
    };
    let kind = grid_kind_for(ctx.panel_type, effective_sub);
    let pad = if is_dual {
        RANGE_CONTENT_PAD
    } else {
        PANEL_CONTENT_PAD
    };
    let side_tag = if is_right_side { "right" } else { "left" };

    let header = build_header(ctx, view_date, kind, is_right_side, is_dual);
    let grid = match kind {
        GridKind::Date => build_date_table(ctx, view_date, side_tag),
        GridKind::Month => build_month_table(ctx, view_date, side_tag),
        GridKind::Quarter => build_quarter_table(ctx, view_date, side_tag),
        GridKind::Year => build_year_table(ctx, view_date, side_tag),
    };

    let content = col()
        .key(format!("{}-{side_tag}-content", ctx.store_key))
        .w(if is_dual {
            DATE_PICKER_PANEL_WIDTH - 1.0 - RANGE_CONTENT_PAD * 2.0
        } else {
            PANEL_CONTENT_WIDTH
        })
        .min_w(0.0)
        .child(grid);
    let content = ctx
        .parts
        .apply_part(DatePickerPanelPart::Content, content, theme);

    let mut half = col()
        .key(format!("{}-{side_tag}-panel", ctx.store_key))
        .w(DATE_PICKER_PANEL_WIDTH)
        .shrink_by(0.0)
        .child(header)
        .child(
            el().px(pad)
                .pt(if matches!(kind, GridKind::Date) {
                    8.0
                } else {
                    12.0
                })
                .pb(pad)
                .child(content),
        );

    if is_dual && !is_right_side {
        half = half.border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter);
    }

    half
}

fn build_header(
    ctx: &PanelBuildCtx<'_>,
    view_date: CalendarDate,
    kind: GridKind,
    is_right_side: bool,
    is_dual: bool,
) -> El {
    let theme = ctx.theme;
    let dp = ctx.dp;
    let side_tag = if is_right_side { "right" } else { "left" };
    let show_prev = !is_dual || !is_right_side || ctx.unlink_panels;
    let show_next = !is_dual || is_right_side || ctx.unlink_panels;
    let show_month_arrows = matches!(kind, GridKind::Date);
    let year_step = if matches!(kind, GridKind::Year) { 10 } else { 1 };
    let header_bordered = !is_dual
        && matches!(
            kind,
            GridKind::Year | GridKind::Month | GridKind::Quarter
        );

    let mut left_btns = row().center_y().gap(2.0).shrink_by(0.0);
    if show_prev {
        left_btns = left_btns.child(build_nav_btn(
            ctx,
            &format!("{}-{side_tag}-prev-year", ctx.store_key),
            &D_ARROW_LEFT,
            &dp.prev_year,
            is_right_side,
            -year_step,
            0,
        ));
        if show_month_arrows {
            left_btns = left_btns.child(build_nav_btn(
                ctx,
                &format!("{}-{side_tag}-prev-month", ctx.store_key),
                &ARROW_LEFT,
                &dp.prev_month,
                is_right_side,
                0,
                -1,
            ));
        }
    }

    let mut right_btns = row().center_y().gap(2.0).shrink_by(0.0);
    if show_next {
        if show_month_arrows {
            right_btns = right_btns.child(build_nav_btn(
                ctx,
                &format!("{}-{side_tag}-next-month", ctx.store_key),
                &ARROW_RIGHT,
                &dp.next_month,
                is_right_side,
                0,
                1,
            ));
        }
        right_btns = right_btns.child(build_nav_btn(
            ctx,
            &format!("{}-{side_tag}-next-year", ctx.store_key),
            &D_ARROW_RIGHT,
            &dp.next_year,
            is_right_side,
            year_step,
            0,
        ));
    }

    let title_row = match kind {
        GridKind::Year => {
            let start = view_date.decade_start();
            let label = format!("{}{} - {}{}", start, dp.year, start + 9, dp.year);
            row()
                .center_y()
                .child(build_header_label(
                    ctx,
                    &format!("{}-{side_tag}-year-range-label", ctx.store_key),
                    label,
                    None,
                ))
        }
        GridKind::Month | GridKind::Quarter => {
            let target = if is_dual { None } else { Some(SubView::Year) };
            row().center_y().child(build_header_label(
                ctx,
                &format!("{}-{side_tag}-year-label", ctx.store_key),
                dp.format_year(view_date.year),
                target,
            ))
        }
        GridKind::Date => {
            let year_target = if is_dual { None } else { Some(SubView::Year) };
            let month_target = if is_dual { None } else { Some(SubView::Month) };
            let year_el = build_header_label(
                ctx,
                &format!("{}-{side_tag}-year-label", ctx.store_key),
                dp.format_year(view_date.year),
                year_target,
            );
            let month_el = build_header_label(
                ctx,
                &format!("{}-{side_tag}-month-label", ctx.store_key),
                dp.month_label(view_date.month).to_owned(),
                month_target,
            );
            // Strictly obey `dp.month_before_year` (`en-US`: Month Year; `zh-CN`: Year Month).
            if dp.month_before_year {
                row().center_y().gap(4.0).child(month_el).child(year_el)
            } else {
                row().center_y().gap(4.0).child(year_el).child(month_el)
            }
        }
    };

    let mut header = row()
        .key(format!("{}-{side_tag}-header", ctx.store_key))
        .w_full()
        .px(12.0)
        .pt(12.0)
        .pb(if header_bordered { 12.0 } else { 4.0 })
        .center_y()
        .justify_between()
        .child(left_btns)
        .child(title_row)
        .child(right_btns);

    if header_bordered {
        header = header.border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter);
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::Header, header, theme)
}

fn build_nav_btn(
    ctx: &PanelBuildCtx<'_>,
    btn_key: &str,
    icon: &'static rune::Icon,
    aria_label: &str,
    is_right_side: bool,
    year_delta: i32,
    month_delta: i32,
) -> El {
    let theme = ctx.theme;
    let icon_color = if ctx.disabled {
        theme.text_color_disabled
    } else {
        theme.text_color_primary
    };
    let mut btn = row()
        .key(btn_key.to_owned())
        .size(24.0, 24.0)
        .center()
        .radius(theme.border_radius_base)
        .role("button")
        .label(aria_label.to_owned())
        .focusable(!ctx.disabled)
        .keyboard_focus_only()
        .cursor(if ctx.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        })
        .child(ElIcon::new(icon).size(12.0).color(icon_color).build(ctx.cx));

    if ctx.disabled {
        btn = btn.aria_disabled(true);
    } else {
        let st_h = ctx.store.clone();
        let sc_h = ctx.scope.to_owned();
        let sk_h = ctx.store_key.to_owned();
        let ty = ctx.panel_type;
        let unlink = ctx.unlink_panels;
        btn = btn
            .hover_fill(theme.fill_color_light)
            .press_on_return()
            .on_press(TxHandler::from_erased(move |_, _tx: &mut Tx| {
                st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                    navigate_panel(st, ty, is_right_side, unlink, year_delta, month_delta);
                });
            }));
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::NavButton, btn, theme)
}

fn build_header_label(
    ctx: &PanelBuildCtx<'_>,
    label_key: &str,
    label_text: String,
    target_sub_view: Option<SubView>,
) -> El {
    let theme = ctx.theme;
    let interactive = !ctx.disabled && target_sub_view.is_some();
    let fg = if ctx.disabled {
        theme.text_color_disabled
    } else {
        theme.text_color_regular
    };

    let mut lbl = row()
        .key(label_key.to_owned())
        .px(5.0)
        .py(2.0)
        .center()
        .radius(theme.border_radius_base)
        .label(label_text.clone())
        .focusable(interactive)
        .keyboard_focus_only()
        .cursor(if interactive {
            Cursor::Pointer
        } else if ctx.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Default
        })
        .child(
            text(label_text)
                .font(tabular_style(theme, HEADER_FONT_SIZE, 500.0, 22.0))
                .color(fg),
        );
    if interactive {
        lbl = lbl.role("button");
    }

    if interactive && let Some(next_view) = target_sub_view {
        let st_h = ctx.store.clone();
        let sc_h = ctx.scope.to_owned();
        let sk_h = ctx.store_key.to_owned();
        lbl = lbl
            .hover_fill(theme.fill_color_light)
            .press_on_return()
            .on_press(TxHandler::from_erased(move |_, _tx: &mut Tx| {
                st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                    st.sub_view = next_view;
                });
            }));
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::HeaderLabel, lbl, theme)
}

fn build_date_table(ctx: &PanelBuildCtx<'_>, view_date: CalendarDate, side_tag: &str) -> El {
    let theme = ctx.theme;
    let dp = ctx.dp;
    let grid = build_date_grid(view_date.year, view_date.month, dp.first_day_of_week);
    let week_labels = dp.ordered_weeks();
    let week_full = dp.ordered_weeks_full();
    let is_week_mode = ctx.panel_type == DatePickerPanelType::Week;
    let is_range = ctx.panel_type.is_range();
    let range_bounds = if is_range {
        ordered_range_endpoints(
            ctx.active_value,
            ctx.state.range_anchor,
            ctx.state.range_hover,
        )
    } else {
        None
    };

    let mut header_row = row()
        .key(format!("{}-{side_tag}-weekdays", ctx.store_key))
        .w_full()
        .pb(4.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter);

    if ctx.show_week_number {
        header_row = header_row.child(
            el().key(format!("{}-{side_tag}-wk-hdr", ctx.store_key))
                .w(WEEK_COL_WIDTH)
                .shrink_by(0.0),
        );
    }

    for (idx, (&short, &full)) in week_labels.iter().zip(week_full.iter()).enumerate() {
        header_row = header_row.child(
            row()
                .key(format!("{}-{side_tag}-wd-{idx}", ctx.store_key))
                .grow(1.0)
                .min_w(0.0)
                .h(26.0)
                .center()
                .label(full.to_owned())
                .child(
                    text(short.to_owned())
                        .font(TextStyle::new(CELL_FONT_SIZE, 400.0).lh(18.0))
                        .color(theme.text_color_regular),
                ),
        );
    }

    let mut table_col = col()
        .key(format!("{}-{side_tag}-date-table", ctx.store_key))
        .w_full()
        .role("grid")
        .label(dp.date_table_prompt.clone())
        .child(header_row);

    let selected_week_start = if is_week_mode {
        ctx.active_value
            .as_single()
            .map(|d| d.start_of_week_with(dp.first_day_of_week))
    } else {
        None
    };

    for (r, week_row) in grid.iter().enumerate() {
        let row_week_start = week_row[0];
        let is_selected_week = selected_week_start == Some(row_week_start);
        let is_hovered_week = is_week_mode && ctx.state.hover_week == Some(row_week_start);

        let mut row_el = row()
            .key(format!("{}-{side_tag}-row-{r}", ctx.store_key))
            .w_full()
            .h(DATE_CELL_HEIGHT + DATE_CELL_PAD_Y * 2.0)
            .center_y();

        if ctx.show_week_number {
            let wk_num = row_week_start.week_of_year_with(dp.first_day_of_week);
            row_el = row_el.child(
                row()
                    .key(format!("{}-{side_tag}-wk-{r}", ctx.store_key))
                    .w(WEEK_COL_WIDTH)
                    .h(DATE_CELL_HEIGHT)
                    .shrink_by(0.0)
                    .center()
                    .child(
                        text(wk_num.to_string())
                            .font(tabular_style(theme, 10.0, 400.0, 14.0))
                            .color(theme.text_color_placeholder),
                    ),
            );
        }

        for (c, &date) in week_row.iter().enumerate() {
            let in_current_month = date.year == view_date.year && date.month == view_date.month;
            let is_today = date == ctx.today;
            let cell_disabled = ctx.disabled
                || ctx
                    .disabled_date
                    .as_ref()
                    .is_some_and(|f| f(date));

            let (is_selected, in_range, is_start, is_end) = if is_range {
                if !in_current_month {
                    (false, false, false, false)
                } else if let Some((lo, hi)) = range_bounds {
                    let s = date == lo;
                    let e = date == hi;
                    (s || e, date.is_between(lo, hi), s, e)
                } else {
                    (false, false, false, false)
                }
            } else if ctx.panel_type == DatePickerPanelType::Dates {
                let sel = ctx
                    .active_value
                    .as_multiple()
                    .is_some_and(|items| items.contains(&date));
                (sel, false, false, false)
            } else if is_week_mode {
                (false, is_selected_week || is_hovered_week, c == 0, c == 6)
            } else {
                let sel = in_current_month && ctx.active_value.as_single() == Some(date);
                (sel, false, false, false)
            };

            let cell_el = build_cell(
                ctx,
                CellVisual {
                    key: format!("{}-{side_tag}-day-{r}-{c}", ctx.store_key),
                    label: date.day.to_string(),
                    aria_label: date.format_iso(),
                    cell_date: date,
                    kind: GridKind::Date,
                    height: DATE_CELL_HEIGHT,
                    pill_w: DATE_PILL_SIZE,
                    pill_h: DATE_PILL_SIZE,
                    in_current_month,
                    is_today,
                    is_selected,
                    in_range,
                    is_start,
                    is_end,
                    disabled: cell_disabled,
                    week_row_start: is_week_mode.then_some(row_week_start),
                },
            );
            row_el = row_el.child(cell_el);
        }

        table_col = table_col.child(row_el);
    }

    table_col
}

fn build_month_table(ctx: &PanelBuildCtx<'_>, view_date: CalendarDate, side_tag: &str) -> El {
    let dp = ctx.dp;
    let is_range = ctx.panel_type.is_range() && ctx.state.sub_view == SubView::Default;
    let range_bounds = if is_range {
        ordered_range_endpoints(
            ctx.active_value,
            ctx.state.range_anchor,
            ctx.state.range_hover,
        )
    } else {
        None
    };

    let mut table_col = col()
        .key(format!("{}-{side_tag}-month-table", ctx.store_key))
        .w_full()
        .role("grid")
        .label(dp.month_table_prompt.clone());

    for r in 0..3 {
        let mut row_el = row()
            .key(format!("{}-{side_tag}-mrow-{r}", ctx.store_key))
            .w_full()
            .py(4.0);
        for c in 0..4 {
            let month = (r * 4 + c + 1) as u8;
            let cell_date = CalendarDate::new(view_date.year, month, 1);
            let is_today = ctx.today.year == view_date.year && ctx.today.month == month;
            let cell_disabled =
                ctx.disabled || is_month_disabled(view_date.year, month, ctx.disabled_date.as_ref());

            let (is_selected, in_range, is_start, is_end) = if is_range {
                if let Some((lo, hi)) = range_bounds {
                    let s = unit_eq(cell_date, lo, GridKind::Month);
                    let e = unit_eq(cell_date, hi, GridKind::Month);
                    (s || e, unit_in_range(cell_date, lo, hi, GridKind::Month), s, e)
                } else {
                    (false, false, false, false)
                }
            } else if ctx.panel_type == DatePickerPanelType::Months
                && ctx.state.sub_view == SubView::Default
            {
                let sel = ctx
                    .active_value
                    .as_multiple()
                    .is_some_and(|items| items.iter().any(|d| unit_eq(*d, cell_date, GridKind::Month)));
                (sel, false, false, false)
            } else {
                let sel = ctx
                    .active_value
                    .as_single()
                    .is_some_and(|d| unit_eq(d, cell_date, GridKind::Month));
                (sel, false, false, false)
            };

            let cell_el = build_cell(
                ctx,
                CellVisual {
                    key: format!("{}-{side_tag}-month-{month}", ctx.store_key),
                    label: dp.short_month(month).to_owned(),
                    aria_label: format!("{} {}", dp.month_label(month), view_date.year),
                    cell_date,
                    kind: GridKind::Month,
                    height: PERIOD_CELL_HEIGHT,
                    pill_w: MONTH_PILL_WIDTH,
                    pill_h: PERIOD_PILL_HEIGHT,
                    in_current_month: true,
                    is_today,
                    is_selected,
                    in_range,
                    is_start,
                    is_end,
                    disabled: cell_disabled,
                    week_row_start: None,
                },
            );
            row_el = row_el.child(cell_el);
        }
        table_col = table_col.child(row_el);
    }

    table_col
}

fn build_quarter_table(ctx: &PanelBuildCtx<'_>, view_date: CalendarDate, side_tag: &str) -> El {
    let dp = ctx.dp;
    let is_range = ctx.panel_type.is_range() && ctx.state.sub_view == SubView::Default;
    let range_bounds = if is_range {
        ordered_range_endpoints(
            ctx.active_value,
            ctx.state.range_anchor,
            ctx.state.range_hover,
        )
    } else {
        None
    };

    let mut row_el = row()
        .key(format!("{}-{side_tag}-qrow-0", ctx.store_key))
        .w_full()
        .py(8.0);

    for q in 1..=4u8 {
        let cell_date = CalendarDate::new(view_date.year, (q - 1) * 3 + 1, 1);
        let is_today = ctx.today.year == view_date.year && ctx.today.quarter() == q;
        let cell_disabled =
            ctx.disabled || is_quarter_disabled(view_date.year, q, ctx.disabled_date.as_ref());

        let (is_selected, in_range, is_start, is_end) = if is_range {
            if let Some((lo, hi)) = range_bounds {
                let s = unit_eq(cell_date, lo, GridKind::Quarter);
                let e = unit_eq(cell_date, hi, GridKind::Quarter);
                (s || e, unit_in_range(cell_date, lo, hi, GridKind::Quarter), s, e)
            } else {
                (false, false, false, false)
            }
        } else if ctx.panel_type == DatePickerPanelType::Quarters
            && ctx.state.sub_view == SubView::Default
        {
            let sel = ctx
                .active_value
                .as_multiple()
                .is_some_and(|items| items.iter().any(|d| unit_eq(*d, cell_date, GridKind::Quarter)));
            (sel, false, false, false)
        } else {
            let sel = ctx
                .active_value
                .as_single()
                .is_some_and(|d| unit_eq(d, cell_date, GridKind::Quarter));
            (sel, false, false, false)
        };

        let cell_el = build_cell(
            ctx,
            CellVisual {
                key: format!("{}-{side_tag}-quarter-{q}", ctx.store_key),
                label: format!("Q{q}"),
                aria_label: format!("{} Q{q}", view_date.year),
                cell_date,
                kind: GridKind::Quarter,
                height: PERIOD_CELL_HEIGHT,
                pill_w: QUARTER_PILL_WIDTH,
                pill_h: PERIOD_PILL_HEIGHT,
                in_current_month: true,
                is_today,
                is_selected,
                in_range,
                is_start,
                is_end,
                disabled: cell_disabled,
                week_row_start: None,
            },
        );
        row_el = row_el.child(cell_el);
    }

    col()
        .key(format!("{}-{side_tag}-quarter-table", ctx.store_key))
        .w_full()
        .role("grid")
        .label(dp.quarter_table_prompt.clone())
        .child(row_el)
}

fn build_year_table(ctx: &PanelBuildCtx<'_>, view_date: CalendarDate, side_tag: &str) -> El {
    let dp = ctx.dp;
    let decade = view_date.decade_start();
    let is_range = ctx.panel_type.is_range() && ctx.state.sub_view == SubView::Default;
    let range_bounds = if is_range {
        ordered_range_endpoints(
            ctx.active_value,
            ctx.state.range_anchor,
            ctx.state.range_hover,
        )
    } else {
        None
    };

    let mut table_col = col()
        .key(format!("{}-{side_tag}-year-table", ctx.store_key))
        .w_full()
        .role("grid")
        .label(dp.year_table_prompt.clone());

    for r in 0..3 {
        let mut row_el = row()
            .key(format!("{}-{side_tag}-yrow-{r}", ctx.store_key))
            .w_full()
            .py(4.0);
        for c in 0..4 {
            let offset = r * 4 + c;
            if offset >= 10 {
                row_el = row_el.child(el().grow(1.0).min_w(0.0).h(PERIOD_CELL_HEIGHT));
                continue;
            }
            let year = decade + offset;
            let cell_date = CalendarDate::new(year, 1, 1);
            let is_today = ctx.today.year == year;
            let cell_disabled =
                ctx.disabled || is_year_disabled(year, ctx.disabled_date.as_ref());

            let (is_selected, in_range, is_start, is_end) = if is_range {
                if let Some((lo, hi)) = range_bounds {
                    let s = unit_eq(cell_date, lo, GridKind::Year);
                    let e = unit_eq(cell_date, hi, GridKind::Year);
                    (s || e, unit_in_range(cell_date, lo, hi, GridKind::Year), s, e)
                } else {
                    (false, false, false, false)
                }
            } else if ctx.panel_type == DatePickerPanelType::Years
                && ctx.state.sub_view == SubView::Default
            {
                let sel = ctx
                    .active_value
                    .as_multiple()
                    .is_some_and(|items| items.iter().any(|d| d.year == year));
                (sel, false, false, false)
            } else {
                let sel = ctx
                    .active_value
                    .as_single()
                    .is_some_and(|d| d.year == year);
                (sel, false, false, false)
            };

            let cell_el = build_cell(
                ctx,
                CellVisual {
                    key: format!("{}-{side_tag}-year-{year}", ctx.store_key),
                    label: year.to_string(),
                    aria_label: year.to_string(),
                    cell_date,
                    kind: GridKind::Year,
                    height: PERIOD_CELL_HEIGHT,
                    pill_w: YEAR_PILL_WIDTH,
                    pill_h: PERIOD_PILL_HEIGHT,
                    in_current_month: true,
                    is_today,
                    is_selected,
                    in_range,
                    is_start,
                    is_end,
                    disabled: cell_disabled,
                    week_row_start: None,
                },
            );
            row_el = row_el.child(cell_el);
        }
        table_col = table_col.child(row_el);
    }

    table_col
}

struct CellVisual {
    key: String,
    label: String,
    aria_label: String,
    cell_date: CalendarDate,
    kind: GridKind,
    height: f32,
    pill_w: f32,
    pill_h: f32,
    in_current_month: bool,
    is_today: bool,
    is_selected: bool,
    in_range: bool,
    is_start: bool,
    is_end: bool,
    disabled: bool,
    week_row_start: Option<CalendarDate>,
}

fn build_cell(ctx: &PanelBuildCtx<'_>, spec: CellVisual) -> El {
    let theme = ctx.theme;
    let in_range_bg = theme.primary.light_9;
    let active_bg = theme.primary.base;

    let fg = if spec.disabled {
        theme.text_color_placeholder
    } else if spec.is_selected {
        theme.color_white
    } else if spec.is_today {
        theme.primary.base
    } else if !spec.in_current_month {
        theme.text_color_placeholder
    } else {
        theme.text_color_regular
    };

    let weight = if spec.is_today && !spec.disabled {
        700.0
    } else {
        400.0
    };

    let mut pill = row()
        .size(spec.pill_w, spec.pill_h)
        .center()
        .radius(spec.pill_h * 0.5)
        .fill(if spec.is_selected && !spec.disabled {
            active_bg
        } else {
            Color::TRANSPARENT
        })
        .child(
            text(spec.label)
                .font(tabular_style(theme, CELL_FONT_SIZE, weight, spec.pill_h))
                .color(fg),
        );

    if !spec.disabled && !spec.is_selected {
        pill = pill.hover_fill(if spec.in_range {
            theme.primary.light_8
        } else {
            theme.fill_color_light
        });
    }

    let strip_r = spec.height * 0.5;
    let mut cell_outer = row()
        .key(spec.key)
        .grow(1.0)
        .min_w(0.0)
        .h(spec.height)
        .center()
        .role("gridcell")
        .label(spec.aria_label)
        .a11y_selected(spec.is_selected)
        .focusable(!spec.disabled)
        .keyboard_focus_only()
        .cursor(if spec.disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Pointer
        });

    if spec.disabled {
        cell_outer = cell_outer
            .fill(theme.fill_color_light)
            .aria_disabled(true);
    } else if spec.in_range {
        let corners = match (spec.is_start, spec.is_end) {
            (true, true) => [strip_r, strip_r, strip_r, strip_r],
            (true, false) => [strip_r, 0.0, 0.0, strip_r],
            (false, true) => [0.0, strip_r, strip_r, 0.0],
            (false, false) => [0.0, 0.0, 0.0, 0.0],
        };
        cell_outer = cell_outer.fill(in_range_bg).corners(corners);
    }

    cell_outer = cell_outer.child(pill);

    if !spec.disabled {
        let st_p = ctx.store.clone();
        let sc_p = ctx.scope.to_owned();
        let sk_p = ctx.store_key.to_owned();
        let ty = ctx.panel_type;
        let kind = spec.kind;
        let picked_date = canonical_key_for_unit(spec.cell_date, kind);
        let is_ctrl = ctx.is_controlled;
        let cur_val = ctx.active_value.clone();
        let sub_view = ctx.state.sub_view;
        let first_dow = ctx.dp.first_day_of_week;
        let on_change = ctx.on_change.clone();

        cell_outer = cell_outer
            .press_on_return()
            .on_press(TxHandler::from_erased(move |s, tx: &mut Tx| {
                let mut emitted: Option<DatePickerPanelValue> = None;
                st_p.update(&sc_p, &sk_p, DatePickerPanelState::default, |st| {
                    // Drill-down when user opened Year or Month sub-view from a Date/Month/Quarter panel.
                    if sub_view == SubView::Year
                        && !matches!(
                            ty,
                            DatePickerPanelType::Year
                                | DatePickerPanelType::Years
                                | DatePickerPanelType::YearRange
                        )
                    {
                        st.left_view = CalendarDate::new(picked_date.year, st.left_view.month, 1);
                        st.right_view = advance_panel_date(st.left_view, ty, 1);
                        st.sub_view = if matches!(
                            ty,
                            DatePickerPanelType::Month
                                | DatePickerPanelType::Months
                                | DatePickerPanelType::Quarter
                                | DatePickerPanelType::Quarters
                        ) {
                            SubView::Default
                        } else {
                            SubView::Month
                        };
                        return;
                    }
                    if sub_view == SubView::Month
                        && matches!(
                            ty,
                            DatePickerPanelType::Date
                                | DatePickerPanelType::Dates
                                | DatePickerPanelType::Week
                                | DatePickerPanelType::DateTime
                        )
                    {
                        st.left_view = CalendarDate::new(st.left_view.year, picked_date.month, 1);
                        st.right_view = advance_panel_date(st.left_view, ty, 1);
                        st.sub_view = SubView::Default;
                        return;
                    }

                    if ty.is_range() {
                        if let Some(anchor) = st.range_anchor {
                            let (lo, hi) = if picked_date < anchor {
                                (picked_date, anchor)
                            } else {
                                (anchor, picked_date)
                            };
                            st.range_anchor = None;
                            st.range_hover = None;
                            let next = if ty == DatePickerPanelType::DateTimeRange {
                                DatePickerPanelValue::DateTimeRange(
                                    (lo, st.start_time),
                                    (hi, st.end_time),
                                )
                            } else {
                                DatePickerPanelValue::Range(lo, hi)
                            };
                            if !is_ctrl {
                                st.value = next.clone();
                            }
                            emitted = Some(next);
                        } else {
                            st.range_anchor = Some(picked_date);
                            st.range_hover = Some(picked_date);
                        }
                        return;
                    }

                    if ty.is_multiple() {
                        let source_v = if is_ctrl { &cur_val } else { &st.value };
                        let mut list = source_v
                            .as_multiple()
                            .map(|items| items.to_vec())
                            .unwrap_or_default();
                        if let Some(pos) = list.iter().position(|d| unit_eq(*d, picked_date, kind)) {
                            list.remove(pos);
                        } else {
                            list.push(picked_date);
                            list.sort();
                        }
                        let next = DatePickerPanelValue::Multiple(list);
                        if !is_ctrl {
                            st.value = next.clone();
                        }
                        emitted = Some(next);
                        return;
                    }

                    let resolved_date = if ty == DatePickerPanelType::Week {
                        picked_date.start_of_week_with(first_dow)
                    } else {
                        picked_date
                    };
                    let next = if ty == DatePickerPanelType::DateTime {
                        DatePickerPanelValue::DateTime(resolved_date, st.start_time)
                    } else {
                        DatePickerPanelValue::Single(resolved_date)
                    };
                    if matches!(ty, DatePickerPanelType::Date | DatePickerPanelType::DateTime)
                        && (resolved_date.year != st.left_view.year
                            || resolved_date.month != st.left_view.month)
                    {
                        st.left_view = resolved_date.first_of_month();
                        st.right_view = advance_panel_date(st.left_view, ty, 1);
                    }
                    if !is_ctrl {
                        st.value = next.clone();
                    }
                    emitted = Some(next);
                });

                if let Some(val) = emitted {
                    emit_change(&on_change, s, &val, tx);
                }
            }));

        if ctx.panel_type.is_range() && ctx.state.range_anchor.is_some() {
            let st_h = ctx.store.clone();
            let sc_h = ctx.scope.to_owned();
            let sk_h = ctx.store_key.to_owned();
            cell_outer = cell_outer.on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside, tx: &mut Tx| {
                    let mut changed = false;
                    st_h.update_in_place_silent(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                        if inside {
                            if st.range_hover != Some(picked_date) {
                                st.range_hover = Some(picked_date);
                                changed = true;
                            }
                        } else if st.range_hover == Some(picked_date) {
                            st.range_hover = None;
                            changed = true;
                        }
                    });
                    if changed {
                        st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |_| {});
                    } else {
                        tx.live_only();
                    }
                },
            ));
        } else if let Some(week_start) = spec.week_row_start {
            let st_h = ctx.store.clone();
            let sc_h = ctx.scope.to_owned();
            let sk_h = ctx.store_key.to_owned();
            cell_outer = cell_outer.on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside, tx: &mut Tx| {
                    let mut changed = false;
                    st_h.update_in_place_silent(&sc_h, &sk_h, DatePickerPanelState::default, |st| {
                        if inside {
                            if st.hover_week != Some(week_start) {
                                st.hover_week = Some(week_start);
                                changed = true;
                            }
                        } else if st.hover_week == Some(week_start) {
                            st.hover_week = None;
                            changed = true;
                        }
                    });
                    if changed {
                        st_h.update(&sc_h, &sk_h, DatePickerPanelState::default, |_| {});
                    } else {
                        tx.live_only();
                    }
                },
            ));
        }
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::Cell, cell_outer, theme)
}

fn build_footer(
    ctx: &PanelBuildCtx<'_>,
    show_now: bool,
    show_confirm: bool,
    on_confirm: &Option<DatePickerPanelChangeFn>,
) -> El {
    let theme = ctx.theme;
    let dp = ctx.dp;
    let mut footer = row()
        .key(format!("{}-footer", ctx.store_key))
        .w_full()
        .px(12.0)
        .py(6.0)
        .gap(8.0)
        .center_y()
        .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
        .child(el().grow(1.0));

    if ctx.panel_type.is_range() {
        let st_c = ctx.store.clone();
        let sc_c = ctx.scope.to_owned();
        let sk_c = ctx.store_key.to_owned();
        let is_ctrl = ctx.is_controlled;
        let on_change = ctx.on_change.clone();
        footer = footer.child(
            Button::new(dp.clear.clone())
                .key(format!("{}-clear", ctx.store_key))
                .text(true)
                .size(ep_tokens::types::ComponentSize::Small)
                .disabled(ctx.disabled)
                .on_press_handler(TxHandler::from_erased(move |s, tx: &mut Tx| {
                    let cleared = DatePickerPanelValue::Empty;
                    st_c.update(&sc_c, &sk_c, DatePickerPanelState::default, |st| {
                        st.range_anchor = None;
                        st.range_hover = None;
                        if !is_ctrl {
                            st.value = cleared.clone();
                        }
                    });
                    emit_change(&on_change, s, &cleared, tx);
                }))
                .build(ctx.cx),
        );
    } else if show_now && !ctx.panel_type.is_multiple() {
        let now_disabled = ctx.disabled
            || ctx
                .disabled_date
                .as_ref()
                .is_some_and(|f| f(ctx.today));
        let st_n = ctx.store.clone();
        let sc_n = ctx.scope.to_owned();
        let sk_n = ctx.store_key.to_owned();
        let is_ctrl = ctx.is_controlled;
        let ty = ctx.panel_type;
        let on_change = ctx.on_change.clone();
        footer = footer.child(
            Button::new(dp.now.clone())
                .key(format!("{}-now", ctx.store_key))
                .text(true)
                .size(ep_tokens::types::ComponentSize::Small)
                .disabled(now_disabled)
                .on_press_handler(TxHandler::from_erased(move |s, tx: &mut Tx| {
                    let (now_d, now_t) = CalendarDate::now_local();
                    let next = match ty {
                        DatePickerPanelType::DateTime => DatePickerPanelValue::DateTime(now_d, now_t),
                        DatePickerPanelType::Week => {
                            DatePickerPanelValue::Single(now_d)
                        }
                        _ => DatePickerPanelValue::Single(now_d),
                    };
                    st_n.update(&sc_n, &sk_n, DatePickerPanelState::default, |st| {
                        st.left_view = normalize_view_date(now_d, ty);
                        st.right_view = advance_panel_date(st.left_view, ty, 1);
                        st.start_time = now_t;
                        st.sub_view = SubView::Default;
                        if !is_ctrl {
                            st.value = next.clone();
                        }
                    });
                    emit_change(&on_change, s, &next, tx);
                }))
                .build(ctx.cx),
        );
    }

    if show_confirm {
        let on_conf = on_confirm.clone().or_else(|| ctx.on_change.clone());
        let st_ok = ctx.store.clone();
        let sc_ok = ctx.scope.to_owned();
        let sk_ok = ctx.store_key.to_owned();
        let cur_val = ctx.active_value.clone();
        let is_ctrl = ctx.is_controlled;
        footer = footer.child(
            Button::new(dp.confirm.clone())
                .key(format!("{}-confirm", ctx.store_key))
                .button_type(ButtonType::Default)
                .plain(true)
                .size(ep_tokens::types::ComponentSize::Small)
                .disabled(ctx.disabled)
                .on_press_handler(TxHandler::from_erased(move |s, tx: &mut Tx| {
                    let val = if is_ctrl {
                        cur_val.clone()
                    } else {
                        st_ok
                            .get::<DatePickerPanelState>(&sc_ok, &sk_ok)
                            .map_or_else(|| cur_val.clone(), |st| st.value)
                    };
                    emit_change(&on_conf, s, &val, tx);
                }))
                .build(ctx.cx),
        );
    }

    ctx.parts
        .apply_part(DatePickerPanelPart::Footer, footer, theme)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use rune::col;

    use super::*;

    #[test]
    fn grid_math_first_day_of_week_sunday_vs_monday() {
        // 2026-12-01 is Tuesday (weekday == 2).
        let sun_grid = build_date_grid(2026, 12, 0);
        assert_eq!(sun_grid[0][0], CalendarDate::new(2026, 11, 29));
        assert_eq!(sun_grid[0][0].weekday(), 0);
        assert_eq!(sun_grid[0][2], CalendarDate::new(2026, 12, 1));
        assert_eq!(sun_grid[5][6], CalendarDate::new(2027, 1, 9));

        let mon_grid = build_date_grid(2026, 12, 1);
        assert_eq!(mon_grid[0][0], CalendarDate::new(2026, 11, 30));
        assert_eq!(mon_grid[0][0].weekday(), 1);
        assert_eq!(mon_grid[0][1], CalendarDate::new(2026, 12, 1));
        assert_eq!(mon_grid[5][6], CalendarDate::new(2027, 1, 10));

        // 2026-11-01 is Sunday (weekday == 0).
        let nov_sun = build_date_grid(2026, 11, 0);
        assert_eq!(nov_sun[0][0], CalendarDate::new(2026, 11, 1));
        let nov_mon = build_date_grid(2026, 11, 1);
        assert_eq!(nov_mon[0][0], CalendarDate::new(2026, 10, 26));
        assert_eq!(nov_mon[0][6], CalendarDate::new(2026, 11, 1));
    }

    #[test]
    fn en_us_vs_zh_cn_weekday_and_header_order_and_idle() {
        let h_en = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-en")
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .show_footer(true)
                        .build(cx),
                )
            },
            (400.0, 420.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h_en.assert_no_duplicate_keys();
        assert!(!h_en.runtime().animating(), "static panel must idle at 0 FPS");
        let (en_m, _) = h_en.presented("dpp-en-left-month-label").expect("en month");
        let (en_y, _) = h_en.presented("dpp-en-left-year-label").expect("en year");
        assert!(en_m[0] < en_y[0], "en-US must place Month before Year");
        assert!(h_en.presented("dpp-en-now").is_some());

        let h_zh = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-zh")
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .show_footer(true)
                        .build(cx),
                )
            },
            (400.0, 420.0),
            ThemeConfig::default(),
            ElLocale::zh_cn(),
        );
        h_zh.assert_no_duplicate_keys();
        assert!(!h_zh.runtime().animating(), "static zh panel must idle at 0 FPS");
        let (zh_m, _) = h_zh.presented("dpp-zh-left-month-label").expect("zh month");
        let (zh_y, _) = h_zh.presented("dpp-zh-left-year-label").expect("zh year");
        assert!(zh_y[0] < zh_m[0], "zh-CN must place Year before Month");
        assert_eq!(ElLocale::zh_cn().datepicker.ordered_weeks()[0], "一");
        assert_eq!(ElLocale::en_us().datepicker.ordered_weeks()[0], "Sun");
    }

    #[test]
    fn month_year_navigation_and_selection_and_disabled_date() {
        let log: Rc<RefCell<Vec<DatePickerPanelValue>>> = Rc::new(RefCell::new(Vec::new()));
        let log_cb = Rc::clone(&log);

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let log_inner = Rc::clone(&log_cb);
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-nav")
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .disabled_date(|d| d == CalendarDate::new(2026, 12, 15))
                        .on_change_any(move |v, _| log_inner.borrow_mut().push(v.clone()))
                        .build(cx),
                )
            },
            (400.0, 420.0),
        );

        // Clicking disabled cell (2026-12-15 -> row 2, col 2 in Sun-first grid) must not emit.
        h.click_key("dpp-nav-left-day-2-2");
        assert!(log.borrow().is_empty(), "disabled date must not emit change");

        // Clicking enabled cell (2026-12-16 -> row 2, col 3) emits Single(2026-12-16).
        h.click_key("dpp-nav-left-day-2-3");
        h.assert_no_sticky_mouse_focus();
        assert_eq!(
            *log.borrow(),
            vec![DatePickerPanelValue::Single(CalendarDate::new(2026, 12, 16))]
        );

        // Drill up to Year view -> switch to 2025 -> pick Month -> pick day.
        h.click_key("dpp-nav-left-year-label");
        assert!(h.presented("dpp-nav-left-year-2025").is_some());
        h.click_key("dpp-nav-left-year-2025");
        assert!(h.presented("dpp-nav-left-month-1").is_some());
        h.click_key("dpp-nav-left-month-1");
        assert!(h.presented("dpp-nav-left-date-table").is_some());

        // Advance month via arrow button.
        h.click_key("dpp-nav-left-next-month");
        h.click_key("dpp-nav-left-day-1-0");
        assert_eq!(log.borrow().len(), 2);
        assert_eq!(
            log.borrow()[1].as_single().map(|d| (d.year, d.month)),
            Some((2025, 2))
        );
    }

    #[test]
    fn range_selection_unlink_and_single_panel() {
        let log: Rc<RefCell<Vec<DatePickerPanelValue>>> = Rc::new(RefCell::new(Vec::new()));
        let log_cb = Rc::clone(&log);

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let log_inner = Rc::clone(&log_cb);
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-rng")
                        .panel_type(DatePickerPanelType::DateRange)
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .unlink_panels(true)
                        .on_change_any(move |v, _| log_inner.borrow_mut().push(v.clone()))
                        .build(cx),
                )
            },
            (700.0, 420.0),
        );
        h.assert_no_duplicate_keys();
        assert!(h.presented("dpp-rng-left-panel").is_some());
        assert!(h.presented("dpp-rng-right-panel").is_some());

        // Pick end date first, then earlier start date -> normalized (lo, hi).
        h.click_key("dpp-rng-left-day-2-3"); // 2026-12-16
        assert!(log.borrow().is_empty(), "first click only sets anchor");
        h.click_key("dpp-rng-left-day-1-3"); // 2026-12-09
        assert_eq!(
            *log.borrow(),
            vec![DatePickerPanelValue::Range(
                CalendarDate::new(2026, 12, 9),
                CalendarDate::new(2026, 12, 16)
            )]
        );

        // Single-panel mode omits the right half.
        let h_single = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-rng-one")
                        .panel_type(DatePickerPanelType::DateRange)
                        .single_panel(true)
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .build(cx),
                )
            },
            (400.0, 420.0),
        );
        assert!(h_single.presented("dpp-rng-one-left-panel").is_some());
        assert!(h_single.presented("dpp-rng-one-right-panel").is_none());
        let (rect, _) = h_single.presented("dpp-rng-one").expect("single panel root");
        assert!((rect[2] - DATE_PICKER_PANEL_WIDTH).abs() < 3.0);
    }

    #[test]
    fn shortcuts_and_multi_period_modes_render_cleanly() {
        let log: Rc<RefCell<Vec<DatePickerPanelValue>>> = Rc::new(RefCell::new(Vec::new()));
        let log_cb = Rc::clone(&log);
        let target = CalendarDate::new(2026, 5, 10);

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let log_inner = Rc::clone(&log_cb);
                col().w_full().child(
                    DatePickerPanel::new()
                        .key("dpp-sc")
                        .default_value(CalendarDate::new(2026, 12, 1))
                        .shortcut(DatePickerPanelShortcut::date("Preset", target))
                        .on_change_any(move |v, _| log_inner.borrow_mut().push(v.clone()))
                        .build(cx),
                )
            },
            (520.0, 420.0),
        );
        h.click_key("dpp-sc-shortcut-0");
        assert_eq!(*log.borrow(), vec![DatePickerPanelValue::Single(target)]);

        let h_q = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .w_full()
                    .gap(8.0)
                    .child(
                        DatePickerPanel::new()
                            .key("dpp-qr")
                            .panel_type(DatePickerPanelType::QuarterRange)
                            .default_value(CalendarDate::new(2026, 1, 1))
                            .build(cx),
                    )
                    .child(
                        DatePickerPanel::new()
                            .key("dpp-yr")
                            .panel_type(DatePickerPanelType::YearRange)
                            .default_value(CalendarDate::new(2026, 1, 1))
                            .build(cx),
                    )
            },
            (720.0, 560.0),
        );
        h_q.assert_no_duplicate_keys();
        assert!(!h_q.runtime().animating());
    }
}
