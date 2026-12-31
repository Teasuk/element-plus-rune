//! Element Plus `2.14.10` `DateTimePicker` (`Form`).
//!
//! Self-contained date-and-time and date-time-range picker combining a locale-aware Gregorian
//! calendar grid with an embedded scrollable time spinner (`HH:mm:ss` / `time_format` +
//! `date_format`), optional shortcuts sidebar, `single_panel` / `unlink_panels` range modes,
//! `default_time`, dayjs-compatible `format` / `value_format` (including Unix timestamps `x`/`X`),
//! custom prefix/clear/navigation icons, lazy `ElLocale::datepicker` copy, and instance-isolated
//! `WidgetStore` state (zero `thread_local!`).
//!
//! Mirrors `.ref/element-plus/docs/examples/datetime-picker/*.vue` and
//! `.ref/element-plus/packages/theme-chalk/src/date-picker/{date-picker,date-range-picker,date-table,picker-panel,picker,time-spinner}.scss`.

use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, El, HasPopup, Key, KeyEvent, KeyHandler, Live, ScrollPos, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    ARROW_LEFT, ARROW_RIGHT, CALENDAR, CIRCLE_CLOSE_FILLED, CLOCK, D_ARROW_LEFT, D_ARROW_RIGHT,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, OverlayScrollBarInsets, OverlayScrollBarStyle,
    PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode, ScrollBarConfig, ScrollBarVisibility,
    build_overlay_scrollbar_track, get_or_init_overlay_scrollbar_handles,
};
use ep_tokens::calendar::{CalendarDate, TimeValue};
use ep_tokens::locale::DatepickerLocale;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

use crate::basic::Button;

/// Default combined display pattern matching Element Plus `datetime`.
pub const DEFAULT_DATETIME_FORMAT: &str = "YYYY-MM-DD HH:mm:ss";
/// Default header date input pattern matching Element Plus `date-format`.
pub const DEFAULT_DATE_FORMAT: &str = "YYYY-MM-DD";
/// Default header/spinner time pattern matching Element Plus `time-format`.
pub const DEFAULT_TIME_FORMAT: &str = "HH:mm:ss";
/// Default single `datetime` trigger width in logical points.
pub const DEFAULT_DATETIME_WIDTH: f32 = 220.0;
/// Default `datetimerange` trigger width in logical points.
pub const DEFAULT_DATETIMERANGE_WIDTH: f32 = 400.0;

const SINGLE_PANEL_WIDTH: f32 = 322.0;
const RANGE_PANEL_WIDTH: f32 = 646.0;
const SIDEBAR_WIDTH: f32 = 110.0;
const DAY_CELL_H: f32 = 30.0;
const DAY_DISC_SIZE: f32 = 24.0;
const SPINNER_VIEW_H: f32 = 192.0;
const SPINNER_ITEM_H: f32 = 32.0;
const SPINNER_PAD_Y: f32 = 80.0;
const POPUP_GAP: f32 = 6.0;

/// Combined wall-clock date and time value (`YYYY-MM-DD HH:mm:ss`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTimeValue {
    pub date: CalendarDate,
    pub time: TimeValue,
}

impl DateTimeValue {
    /// Constructs a [`DateTimeValue`] from a [`CalendarDate`] and [`TimeValue`].
    pub const fn new(date: CalendarDate, time: TimeValue) -> Self {
        Self { date, time }
    }

    /// Constructs a [`DateTimeValue`] from raw calendar and clock components.
    pub const fn from_parts(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Self {
        Self {
            date: CalendarDate::new(year, month, day),
            time: TimeValue::new(hour, minute, second),
        }
    }

    /// Reads the current local wall-clock date and time atomically (never splits across midnight).
    pub fn now() -> Self {
        let (date, time) = CalendarDate::now_local();
        Self { date, time }
    }

    /// Replaces only the date portion while preserving the time.
    pub const fn with_date(self, date: CalendarDate) -> Self {
        Self {
            date,
            time: self.time,
        }
    }

    /// Replaces only the time portion while preserving the date.
    pub const fn with_time(self, time: TimeValue) -> Self {
        Self {
            date: self.date,
            time,
        }
    }

    /// Converts to signed Unix epoch seconds (treating stored wall-clock components as UTC civil time).
    pub fn to_timestamp_secs(self) -> i64 {
        self.date.to_days() * 86_400 + i64::from(self.time.to_seconds())
    }

    /// Converts to signed Unix epoch milliseconds (`to_timestamp_secs() * 1000`).
    pub fn to_timestamp_ms(self) -> i64 {
        self.to_timestamp_secs().saturating_mul(1_000)
    }

    /// Constructs a [`DateTimeValue`] from signed Unix epoch seconds.
    pub fn from_timestamp_secs(secs: i64) -> Self {
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400) as u32;
        Self {
            date: CalendarDate::from_days(days),
            time: TimeValue::from_seconds(rem),
        }
    }

    /// Constructs a [`DateTimeValue`] from signed Unix epoch milliseconds.
    pub fn from_timestamp_ms(ms: i64) -> Self {
        Self::from_timestamp_secs(ms.div_euclid(1_000))
    }

    /// Formats using a dayjs-compatible pattern and [`DatepickerLocale`].
    pub fn format(self, pattern: &str, locale: &DatepickerLocale) -> String {
        format_datetime(self, pattern, locale)
    }

    /// Formats using default ISO-like `"YYYY-MM-DD HH:mm:ss"`.
    pub fn format_iso(self) -> String {
        format!("{} {}", self.date.format_iso(), self.time.format_hms())
    }

    /// Parses `input` against `pattern` using `locale` month/weekday tables.
    pub fn parse(input: &str, pattern: &str, locale: &DatepickerLocale) -> Option<Self> {
        parse_datetime(input, pattern, locale)
    }
}

/// Ordered start/end tuple matching Element Plus `datetimerange` (`[Date, Date]`).
pub type DateTimeRange = (DateTimeValue, DateTimeValue);

/// Selection mode for [`DateTimePicker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DateTimePickerMode {
    #[default]
    DateTime,
    DateTimeRange,
}

/// Semantic sub-parts of [`DateTimePicker`] customizable via [`PartModifiers<DateTimePickerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DateTimePickerPart {
    Root,
    Trigger,
    Prefix,
    ClearButton,
    Separator,
    Popup,
    Sidebar,
    ShortcutItem,
    Panel,
    Header,
    CalendarGrid,
    DayCell,
    TimeHeader,
    TimeSpinner,
    Footer,
    NowButton,
    ConfirmButton,
}

/// Resolved value generator for a [`DateTimeShortcut`] entry.
#[derive(Clone)]
pub enum DateTimeShortcutValue {
    Single(Rc<dyn Fn() -> DateTimeValue>),
    Range(Rc<dyn Fn() -> DateTimeRange>),
}

/// Sidebar quick-select shortcut matching Element Plus `shortcuts`.
#[derive(Clone)]
pub struct DateTimeShortcut {
    pub text: String,
    pub value: DateTimeShortcutValue,
}

impl DateTimeShortcut {
    /// Creates a single-value shortcut computed dynamically when clicked.
    pub fn single(text: impl Into<String>, f: impl Fn() -> DateTimeValue + 'static) -> Self {
        Self {
            text: text.into(),
            value: DateTimeShortcutValue::Single(Rc::new(f)),
        }
    }

    /// Creates a single-value shortcut returning a fixed [`DateTimeValue`].
    pub fn single_value(text: impl Into<String>, value: DateTimeValue) -> Self {
        Self::single(text, move || value)
    }

    /// Creates a range shortcut computed dynamically when clicked.
    pub fn range(text: impl Into<String>, f: impl Fn() -> DateTimeRange + 'static) -> Self {
        Self {
            text: text.into(),
            value: DateTimeShortcutValue::Range(Rc::new(f)),
        }
    }

    /// Creates a range shortcut returning a fixed [`DateTimeRange`].
    pub fn range_value(
        text: impl Into<String>,
        start: DateTimeValue,
        end: DateTimeValue,
    ) -> Self {
        Self::range(text, move || (start, end))
    }
}

/// Callback invoked when a single [`DateTimeValue`] is committed or cleared.
pub type DateTimeChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<DateTimeValue>, &mut Tx)>;
/// Callback invoked when a [`DateTimeRange`] is committed or cleared.
pub type DateTimeRangeChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<DateTimeRange>, &mut Tx)>;
/// Callback invoked with the `value_format`-encoded single value string (empty on clear).
pub type DateTimeFormattedChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked with the `value_format`-encoded range strings (`None` on clear).
pub type DateTimeRangeFormattedChangeFn =
    Rc<dyn Fn(StateAccess<'_>, Option<(&str, &str)>, &mut Tx)>;
/// Callback invoked when the popup opens or closes.
pub type DateTimeOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Predicate returning `true` for dates that cannot be selected.
pub type DateTimeDisabledDateFn = Rc<dyn Fn(CalendarDate) -> bool>;

// ---------------------------------------------------------------------------
// dayjs-compatible formatting & parsing (respects `DatepickerLocale`)
// ---------------------------------------------------------------------------

/// Formats a [`DateTimeValue`] with dayjs tokens (`YYYY`, `YY`, `MMMM`, `MMM`, `MM`, `M`,
/// `DD`, `D`, `dddd`, `ddd`, `HH`, `H`, `hh`, `h`, `mm`, `m`, `ss`, `s`, `A`, `a`, `x`, `X`,
/// and `[literal]` escapes) respecting [`DatepickerLocale`].
pub fn format_datetime(dt: DateTimeValue, pattern: &str, locale: &DatepickerLocale) -> String {
    let mut out = String::with_capacity(pattern.len() + 12);
    let bytes = pattern.as_bytes();
    let mut i = 0usize;
    let d = dt.date;
    let t = dt.time;
    let h12 = match t.hour % 12 {
        0 => 12,
        v => v,
    };
    let is_pm = t.hour >= 12;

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
            out.push_str(&format!("{:04}", d.year));
            i += 4;
        } else if rest.starts_with("YY") {
            out.push_str(&format!("{:02}", d.year.rem_euclid(100)));
            i += 2;
        } else if rest.starts_with("MMMM") {
            out.push_str(locale.month_label(d.month));
            i += 4;
        } else if rest.starts_with("MMM") {
            out.push_str(locale.short_month(d.month));
            i += 3;
        } else if rest.starts_with("MM") {
            out.push_str(&format!("{:02}", d.month));
            i += 2;
        } else if rest.starts_with('M') {
            out.push_str(&d.month.to_string());
            i += 1;
        } else if rest.starts_with("DD") {
            out.push_str(&format!("{:02}", d.day));
            i += 2;
        } else if rest.starts_with('D') {
            out.push_str(&d.day.to_string());
            i += 1;
        } else if rest.starts_with("dddd") {
            out.push_str(locale.week_full(d.weekday()));
            i += 4;
        } else if rest.starts_with("ddd") {
            out.push_str(locale.week(d.weekday()));
            i += 3;
        } else if rest.starts_with("HH") {
            out.push_str(&format!("{:02}", t.hour));
            i += 2;
        } else if rest.starts_with('H') {
            out.push_str(&t.hour.to_string());
            i += 1;
        } else if rest.starts_with("hh") {
            out.push_str(&format!("{h12:02}"));
            i += 2;
        } else if rest.starts_with('h') {
            out.push_str(&h12.to_string());
            i += 1;
        } else if rest.starts_with("mm") {
            out.push_str(&format!("{:02}", t.minute));
            i += 2;
        } else if rest.starts_with('m') {
            out.push_str(&t.minute.to_string());
            i += 1;
        } else if rest.starts_with("ss") {
            out.push_str(&format!("{:02}", t.second));
            i += 2;
        } else if rest.starts_with('s') {
            out.push_str(&t.second.to_string());
            i += 1;
        } else if rest.starts_with('A') {
            out.push_str(if is_pm { "PM" } else { "AM" });
            i += 1;
        } else if rest.starts_with('a') {
            out.push_str(if is_pm { "pm" } else { "am" });
            i += 1;
        } else if rest.starts_with('x') {
            out.push_str(&dt.to_timestamp_ms().to_string());
            i += 1;
        } else if rest.starts_with('X') {
            out.push_str(&dt.to_timestamp_secs().to_string());
            i += 1;
        } else if let Some(ch) = rest.chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn take_digits(s: &str, min_n: usize, max_n: usize) -> Option<(i32, usize)> {
    let mut len = 0usize;
    for (idx, b) in s.as_bytes().iter().enumerate() {
        if b.is_ascii_digit() && idx < max_n {
            len = idx + 1;
        } else {
            break;
        }
    }
    if len < min_n {
        return None;
    }
    Some((s[..len].parse::<i32>().ok()?, len))
}

fn take_signed_i64(s: &str) -> Option<(i64, usize)> {
    let mut len = 0usize;
    for (idx, b) in s.as_bytes().iter().enumerate() {
        if (idx == 0 && *b == b'-') || b.is_ascii_digit() {
            len = idx + 1;
        } else {
            break;
        }
    }
    if len == 0 || (len == 1 && s.starts_with('-')) {
        return None;
    }
    Some((s[..len].parse::<i64>().ok()?, len))
}

fn match_month_name(s: &str, names: &[String; 12]) -> Option<(u8, usize)> {
    let s_lower = s.to_lowercase();
    let mut best: Option<(u8, usize)> = None;
    for (idx, name) in names.iter().enumerate() {
        let nl = name.to_lowercase();
        if s_lower.starts_with(&nl)
            && best.is_none_or(|(_, bl)| name.len() > bl)
        {
            best = Some(((idx + 1) as u8, name.len()));
        }
    }
    best
}

fn match_en_short_month(s: &str) -> Option<(u8, usize)> {
    const EN_SHORT: [&str; 12] = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let s_lower = s.to_lowercase();
    for (idx, name) in EN_SHORT.iter().enumerate() {
        if s_lower.starts_with(name) {
            return Some(((idx + 1) as u8, name.len()));
        }
    }
    None
}

fn match_weekday_token(s: &str, names: &[String; 7]) -> Option<usize> {
    let s_lower = s.to_lowercase();
    let mut best: Option<usize> = None;
    for name in names {
        let nl = name.to_lowercase();
        if s_lower.starts_with(&nl)
            && best.is_none_or(|bl| name.len() > bl)
        {
            best = Some(name.len());
        }
    }
    best
}

/// Parses a formatted datetime string matching `pattern` (including `x`/`X` timestamps,
/// 12-hour `h`/`hh` + `a`/`A`, and localized `MMM`/`MMMM`/`ddd`/`dddd`).
pub fn parse_datetime(
    input: &str,
    pattern: &str,
    locale: &DatepickerLocale,
) -> Option<DateTimeValue> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if pattern == "x" {
        return trimmed.parse::<i64>().ok().map(DateTimeValue::from_timestamp_ms);
    }
    if pattern == "X" {
        return trimmed.parse::<i64>().ok().map(DateTimeValue::from_timestamp_secs);
    }

    let (mut yr, mut mo, mut dy) = (None::<i32>, None::<u8>, None::<u8>);
    let (mut hr24, mut hr12, mut min, mut sec) = (None::<u8>, None::<u8>, 0u8, 0u8);
    let mut pm: Option<bool> = None;

    let mut pi = 0usize;
    let mut si = 0usize;
    let pbytes = pattern.as_bytes();
    while pi < pbytes.len() {
        if pbytes[pi] == b'['
            && let Some(end_rel) = pattern[pi + 1..].find(']')
        {
            let lit = &pattern[pi + 1..pi + 1 + end_rel];
            if !trimmed[si..].starts_with(lit) {
                return None;
            }
            pi += end_rel + 2;
            si += lit.len();
            continue;
        }
        let prest = &pattern[pi..];
        let srest = &trimmed[si..];
        if prest.starts_with("YYYY") {
            let (v, n) = take_digits(srest, 4, 4)?;
            yr = Some(v);
            pi += 4;
            si += n;
        } else if prest.starts_with("YY") {
            let (v, n) = take_digits(srest, 2, 2)?;
            yr = Some(2000 + v);
            pi += 2;
            si += n;
        } else if prest.starts_with("MMMM") {
            let (v, n) = match_month_name(srest, &locale.month_labels)?;
            mo = Some(v);
            pi += 4;
            si += n;
        } else if prest.starts_with("MMM") {
            let (v, n) = match_month_name(srest, &locale.short_months)
                .or_else(|| match_en_short_month(srest))?;
            mo = Some(v);
            pi += 3;
            si += n;
        } else if prest.starts_with("MM") {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            mo = Some(v as u8);
            pi += 2;
            si += n;
        } else if prest.starts_with('M') {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            mo = Some(v as u8);
            pi += 1;
            si += n;
        } else if prest.starts_with("DD") {
            let (v, n) = take_digits(srest, 1, 2)?;
            dy = Some(v as u8);
            pi += 2;
            si += n;
        } else if prest.starts_with('D') {
            let (v, n) = take_digits(srest, 1, 2)?;
            dy = Some(v as u8);
            pi += 1;
            si += n;
        } else if prest.starts_with("dddd") {
            let n = match_weekday_token(srest, &locale.weeks_full)?;
            pi += 4;
            si += n;
        } else if prest.starts_with("ddd") {
            let n = match_weekday_token(srest, &locale.weeks)?;
            pi += 3;
            si += n;
        } else if prest.starts_with("HH") || prest.starts_with('H') {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=23).contains(&v) {
                return None;
            }
            hr24 = Some(v as u8);
            pi += if prest.starts_with("HH") { 2 } else { 1 };
            si += n;
        } else if prest.starts_with("hh") || prest.starts_with('h') {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            hr12 = Some(v as u8);
            pi += if prest.starts_with("hh") { 2 } else { 1 };
            si += n;
        } else if prest.starts_with("mm") || prest.starts_with('m') {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            min = v as u8;
            pi += if prest.starts_with("mm") { 2 } else { 1 };
            si += n;
        } else if prest.starts_with("ss") || prest.starts_with('s') {
            let (v, n) = take_digits(srest, 1, 2)?;
            if !(0..=59).contains(&v) {
                return None;
            }
            sec = v as u8;
            pi += if prest.starts_with("ss") { 2 } else { 1 };
            si += n;
        } else if prest.starts_with('A') || prest.starts_with('a') {
            let sl = srest.to_ascii_lowercase();
            if sl.starts_with("am") {
                pm = Some(false);
            } else if sl.starts_with("pm") {
                pm = Some(true);
            } else {
                return None;
            }
            pi += 1;
            si += 2;
        } else if prest.starts_with('x') {
            let (ms, n) = take_signed_i64(srest)?;
            let dt = DateTimeValue::from_timestamp_ms(ms);
            yr = Some(dt.date.year);
            mo = Some(dt.date.month);
            dy = Some(dt.date.day);
            hr24 = Some(dt.time.hour);
            min = dt.time.minute;
            sec = dt.time.second;
            pi += 1;
            si += n;
        } else if prest.starts_with('X') {
            let (sc, n) = take_signed_i64(srest)?;
            let dt = DateTimeValue::from_timestamp_secs(sc);
            yr = Some(dt.date.year);
            mo = Some(dt.date.month);
            dy = Some(dt.date.day);
            hr24 = Some(dt.time.hour);
            min = dt.time.minute;
            sec = dt.time.second;
            pi += 1;
            si += n;
        } else {
            let pch = prest.chars().next()?;
            let sch = srest.chars().next()?;
            if pch != sch {
                return None;
            }
            pi += pch.len_utf8();
            si += sch.len_utf8();
        }
    }

    if si != trimmed.len() {
        return None;
    }

    let year = yr?;
    let month = mo.unwrap_or(1);
    let day = dy.unwrap_or(1);
    let max_d = CalendarDate::days_in_month(year, month);
    if day < 1 || day > max_d {
        return None;
    }
    let hour = if let Some(h) = hr24 {
        h
    } else if let Some(h12) = hr12 {
        match (pm.unwrap_or(false), h12) {
            (false, 12) => 0,
            (false, v) => v,
            (true, 12) => 12,
            (true, v) => v + 12,
        }
    } else {
        0
    };
    Some(DateTimeValue::new(
        CalendarDate::new(year, month, day),
        TimeValue::new(hour, min, sec),
    ))
}

fn time_format_has_seconds(time_format: &str) -> bool {
    let mut in_bracket = false;
    for ch in time_format.chars() {
        match ch {
            '[' => in_bracket = true,
            ']' => in_bracket = false,
            's' if !in_bracket => return true,
            _ => {}
        }
    }
    false
}

fn time_format_is_12h(time_format: &str) -> bool {
    let mut in_bracket = false;
    for ch in time_format.chars() {
        match ch {
            '[' => in_bracket = true,
            ']' => in_bracket = false,
            'h' | 'a' | 'A' if !in_bracket => return true,
            _ => {}
        }
    }
    false
}

fn time_format_ampm_upper(time_format: &str) -> bool {
    let mut in_bracket = false;
    for ch in time_format.chars() {
        match ch {
            '[' => in_bracket = true,
            ']' => in_bracket = false,
            'A' if !in_bracket => return true,
            _ => {}
        }
    }
    false
}

// ---------------------------------------------------------------------------
// Scoped WidgetStore state (zero `thread_local!`)
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
struct PendingSpinnerScroll(Rc<Cell<Option<f32>>>);

fn spinner_vp_key(key: &str, side: usize, col_id: &str) -> String {
    format!("{key}/spinner-{side}-{col_id}/vp")
}

fn spinner_sync_key(key: &str, side: usize, col_id: &str) -> String {
    format!("{key}/spinner-{side}-{col_id}/sync")
}

fn queue_spinner_scroll_sync(
    store: &ep_primitives::store::WidgetStore,
    scope: &str,
    key: &str,
    side: usize,
    tv: TimeValue,
    is_12h: bool,
    has_secs: bool,
) {
    let h_idx = if is_12h { tv.hour % 12 } else { tv.hour };
    let h_sync = store.get_or_insert_with::<PendingSpinnerScroll>(
        scope,
        &spinner_sync_key(key, side, "h"),
        PendingSpinnerScroll::default,
    );
    h_sync.0.set(Some(h_idx as f32 * SPINNER_ITEM_H));

    let m_sync = store.get_or_insert_with::<PendingSpinnerScroll>(
        scope,
        &spinner_sync_key(key, side, "m"),
        PendingSpinnerScroll::default,
    );
    m_sync.0.set(Some(tv.minute as f32 * SPINNER_ITEM_H));

    if has_secs {
        let s_sync = store.get_or_insert_with::<PendingSpinnerScroll>(
            scope,
            &spinner_sync_key(key, side, "s"),
            PendingSpinnerScroll::default,
        );
        s_sync.0.set(Some(tv.second as f32 * SPINNER_ITEM_H));
    }
}

#[derive(Clone)]
struct DateTimeStoreState {
    open: bool,
    single_value: Option<DateTimeValue>,
    range_value: Option<DateTimeRange>,
    /// Uncommitted single value edited inside the open popup.
    draft_single: Option<DateTimeValue>,
    /// Uncommitted range start/end edited inside the open popup.
    draft_start: Option<DateTimeValue>,
    draft_end: Option<DateTimeValue>,
    /// `true` while waiting for the second date click in range mode.
    selecting_range_end: bool,
    /// Optional hovered calendar date for live range preview.
    hover_date: Option<CalendarDate>,
    /// Displayed first-of-month date for panel 0 (left / single).
    left_month: CalendarDate,
    /// Displayed first-of-month date for panel 1 (right, used when `unlink_panels` is true).
    right_month: CalendarDate,
    /// `Some(0)` = single / range-start spinner open, `Some(1)` = range-end spinner open.
    active_time_spinner: Option<usize>,
    /// Last measured window-space trigger rectangle for `PopupDismiss::attach_outside_press`.
    trigger_rect: Live<[f32; 4]>,
}

impl Default for DateTimeStoreState {
    fn default() -> Self {
        let today = CalendarDate::today().first_of_month();
        Self {
            open: false,
            single_value: None,
            range_value: None,
            draft_single: None,
            draft_start: None,
            draft_end: None,
            selecting_range_end: false,
            hover_date: None,
            left_month: today,
            right_month: today.add_months(1),
            active_time_spinner: None,
            trigger_rect: Live::new([0.0; 4]),
        }
    }
}

fn month_first(d: CalendarDate) -> CalendarDate {
    CalendarDate::new(d.year, d.month, 1)
}

fn normalize_range(a: DateTimeValue, b: DateTimeValue) -> DateTimeRange {
    if a.date <= b.date {
        if a.date == b.date && a.time > b.time {
            (b, a)
        } else {
            (a, b)
        }
    } else {
        (b, a)
    }
}

fn month_grid_cells(month: CalendarDate, first_day_of_week: u8) -> [CalendarDate; 42] {
    let first = month_first(month);
    let start_wd = (first_day_of_week % 7) as i32;
    let first_wd = first.weekday() as i32;
    let offset = (first_wd - start_wd).rem_euclid(7);
    let grid_start = first.add_days(-offset);
    std::array::from_fn(|i| grid_start.add_days(i as i32))
}

fn emit_single_change(
    value: Option<DateTimeValue>,
    value_format: &str,
    locale: &DatepickerLocale,
    on_change: &Option<DateTimeChangeFn>,
    on_formatted: &Option<DateTimeFormattedChangeFn>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if let Some(cb) = on_change {
        cb(s.reborrow(), value, tx);
    }
    if let Some(cb) = on_formatted {
        let encoded = value
            .map(|dt| format_datetime(dt, value_format, locale))
            .unwrap_or_default();
        cb(s.reborrow(), &encoded, tx);
    }
}

fn emit_range_change(
    range: Option<DateTimeRange>,
    value_format: &str,
    locale: &DatepickerLocale,
    on_range_change: &Option<DateTimeRangeChangeFn>,
    on_formatted: &Option<DateTimeRangeFormattedChangeFn>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if let Some(cb) = on_range_change {
        cb(s.reborrow(), range, tx);
    }
    if let Some(cb) = on_formatted {
        if let Some((st, en)) = range {
            let s_str = format_datetime(st, value_format, locale);
            let e_str = format_datetime(en, value_format, locale);
            cb(s.reborrow(), Some((&s_str, &e_str)), tx);
        } else {
            cb(s.reborrow(), None, tx);
        }
    }
}

// ---------------------------------------------------------------------------
// Public DateTimePicker builder
// ---------------------------------------------------------------------------

/// Element Plus `2.14.10` `DateTimePicker` builder (`<el-date-picker type="datetime|datetimerange">`).
pub struct DateTimePicker {
    key: String,
    mode: DateTimePickerMode,
    value: Option<DateTimeValue>,
    has_controlled_value: bool,
    default_value: Option<DateTimeValue>,
    range_value: Option<DateTimeRange>,
    has_controlled_range: bool,
    default_range_value: Option<DateTimeRange>,
    default_time: Option<TimeValue>,
    default_range_time: Option<(TimeValue, TimeValue)>,
    open: Option<bool>,
    shortcuts: Vec<DateTimeShortcut>,
    single_panel: bool,
    unlink_panels: bool,
    format: String,
    value_format: Option<String>,
    date_format: String,
    time_format: String,
    placeholder: Option<String>,
    start_placeholder: Option<String>,
    end_placeholder: Option<String>,
    range_separator: Option<String>,
    clearable: bool,
    disabled: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    width: Option<f32>,
    placement: Placement,
    prefix_icon: Option<IconSource>,
    clear_icon: Option<IconSource>,
    prev_month_icon: Option<IconSource>,
    next_month_icon: Option<IconSource>,
    prev_year_icon: Option<IconSource>,
    next_year_icon: Option<IconSource>,
    disabled_date: Option<DateTimeDisabledDateFn>,
    on_change: Option<DateTimeChangeFn>,
    on_range_change: Option<DateTimeRangeChangeFn>,
    on_formatted_change: Option<DateTimeFormattedChangeFn>,
    on_range_formatted_change: Option<DateTimeRangeFormattedChangeFn>,
    on_clear: Option<TxHandler>,
    on_open_change: Option<DateTimeOpenChangeFn>,
    parts: PartModifiers<DateTimePickerPart>,
}

impl DateTimePicker {
    /// Creates a single `datetime` picker keyed at `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            mode: DateTimePickerMode::DateTime,
            value: None,
            has_controlled_value: false,
            default_value: None,
            range_value: None,
            has_controlled_range: false,
            default_range_value: None,
            default_time: None,
            default_range_time: None,
            open: None,
            shortcuts: Vec::new(),
            single_panel: false,
            unlink_panels: false,
            format: DEFAULT_DATETIME_FORMAT.into(),
            value_format: None,
            date_format: DEFAULT_DATE_FORMAT.into(),
            time_format: DEFAULT_TIME_FORMAT.into(),
            placeholder: None,
            start_placeholder: None,
            end_placeholder: None,
            range_separator: None,
            clearable: true,
            disabled: false,
            size: None,
            variant: Variant::Outlined,
            status: None,
            width: None,
            placement: Placement::BottomStart,
            prefix_icon: None,
            clear_icon: None,
            prev_month_icon: None,
            next_month_icon: None,
            prev_year_icon: None,
            next_year_icon: None,
            disabled_date: None,
            on_change: None,
            on_range_change: None,
            on_formatted_change: None,
            on_range_formatted_change: None,
            on_clear: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a `datetimerange` picker keyed at `key`.
    pub fn range(key: impl Into<String>) -> Self {
        Self::new(key).mode(DateTimePickerMode::DateTimeRange)
    }

    /// Sets picker mode (`DateTime` or `DateTimeRange`).
    pub fn mode(mut self, mode: DateTimePickerMode) -> Self {
        self.mode = mode;
        self
    }

    /// Controlled single value (`Some(Some(dt))` or `Some(None)`).
    pub fn value(mut self, value: Option<DateTimeValue>) -> Self {
        self.value = value;
        self.has_controlled_value = true;
        self
    }

    /// Initial uncontrolled single value stored in [`ep_primitives::store::WidgetStore`].
    pub fn default_value(mut self, value: DateTimeValue) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Controlled range value (`None` represents empty range).
    pub fn range_value(mut self, value: Option<DateTimeRange>) -> Self {
        self.range_value = value;
        self.has_controlled_range = true;
        self
    }

    /// Initial uncontrolled range value stored in [`ep_primitives::store::WidgetStore`].
    pub fn default_range_value(mut self, start: DateTimeValue, end: DateTimeValue) -> Self {
        self.default_range_value = Some(normalize_range(start, end));
        self
    }

    /// Default wall-clock time assigned when picking a date (`default-time` single `Date`).
    pub fn default_time(mut self, time: TimeValue) -> Self {
        self.default_time = Some(time);
        self
    }

    /// Default `(start_time, end_time)` pair for `datetimerange` (`default-time="[Date, Date]"`).
    pub fn default_range_time(mut self, start: TimeValue, end: TimeValue) -> Self {
        self.default_range_time = Some((start, end));
        self
    }

    /// Controlled popup open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Adds sidebar quick-select shortcuts.
    pub fn shortcuts(mut self, shortcuts: impl IntoIterator<Item = DateTimeShortcut>) -> Self {
        self.shortcuts = shortcuts.into_iter().collect();
        self
    }

    /// Appends one sidebar shortcut.
    pub fn shortcut(mut self, shortcut: DateTimeShortcut) -> Self {
        self.shortcuts.push(shortcut);
        self
    }

    /// Shows a single calendar panel even in `DateTimeRange` mode (`single-panel`).
    pub fn single_panel(mut self, single: bool) -> Self {
        self.single_panel = single;
        self
    }

    /// Decouples left/right month navigation in dual-panel `DateTimeRange` mode (`unlink-panels`).
    pub fn unlink_panels(mut self, unlink: bool) -> Self {
        self.unlink_panels = unlink;
        self
    }

    /// Display format pattern in the trigger input (default `"YYYY-MM-DD HH:mm:ss"`).
    pub fn format(mut self, pattern: impl Into<String>) -> Self {
        self.format = pattern.into();
        self
    }

    /// Encoded output format pattern (e.g. `"YYYY-MM-DD h:m:s a"`, `"x"`, `"X"`).
    pub fn value_format(mut self, pattern: impl Into<String>) -> Self {
        self.value_format = Some(pattern.into());
        self
    }

    /// Panel header date input format pattern (default `"YYYY-MM-DD"`).
    pub fn date_format(mut self, pattern: impl Into<String>) -> Self {
        self.date_format = pattern.into();
        self
    }

    /// Panel header & spinner time format pattern (default `"HH:mm:ss"`).
    pub fn time_format(mut self, pattern: impl Into<String>) -> Self {
        self.time_format = pattern.into();
        self
    }

    /// Custom single-mode placeholder (lazy fallback: `cx.locale().datepicker.select_date`).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Custom range start placeholder (lazy fallback: `cx.locale().datepicker.start_date`).
    pub fn start_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.start_placeholder = Some(placeholder.into());
        self
    }

    /// Custom range end placeholder (lazy fallback: `cx.locale().datepicker.end_date`).
    pub fn end_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.end_placeholder = Some(placeholder.into());
        self
    }

    /// Custom range separator text (default `"-"`).
    pub fn range_separator(mut self, separator: impl Into<String>) -> Self {
        self.range_separator = Some(separator.into());
        self
    }

    /// Enables or disables the clear button (default `true`, matching Element Plus).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables trigger and popup interactions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets control size (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets field chrome variant (`Outlined`, `Filled`, `Underlined`, `Borderless`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets optional validation status tinting.
    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    /// Overrides trigger width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Sets popup placement relative to the trigger (default `BottomStart`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Overrides leading prefix icon (defaults to official Element Plus `CALENDAR`).
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix_icon = Some(icon.into());
        self
    }

    /// Overrides clear button icon (defaults to official Element Plus `CIRCLE_CLOSE_FILLED`).
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = Some(icon.into());
        self
    }

    /// Overrides previous-month header arrow icon (`#prev-month` slot).
    pub fn prev_month_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prev_month_icon = Some(icon.into());
        self
    }

    /// Overrides next-month header arrow icon (`#next-month` slot).
    pub fn next_month_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.next_month_icon = Some(icon.into());
        self
    }

    /// Overrides previous-year header arrow icon (`#prev-year` slot).
    pub fn prev_year_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prev_year_icon = Some(icon.into());
        self
    }

    /// Overrides next-year header arrow icon (`#next-year` slot).
    pub fn next_year_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.next_year_icon = Some(icon.into());
        self
    }

    /// Supplies a predicate returning `true` for dates that must be disabled.
    pub fn disabled_date(mut self, f: impl Fn(CalendarDate) -> bool + 'static) -> Self {
        self.disabled_date = Some(Rc::new(f));
        self
    }

    /// Typed single-value change callback.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateTimeValue>) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased single-value change callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(Option<DateTimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed range-value change callback.
    pub fn on_range_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<DateTimeRange>) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased range-value change callback.
    pub fn on_range_change_any(
        mut self,
        f: impl Fn(Option<DateTimeRange>, &mut Tx) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed callback receiving the `value_format`-encoded single string.
    pub fn on_formatted_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str) + 'static,
    ) -> Self {
        self.on_formatted_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased callback receiving the `value_format`-encoded single string.
    pub fn on_formatted_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_formatted_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed callback receiving `value_format`-encoded range strings.
    pub fn on_range_formatted_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<(&str, &str)>) + 'static,
    ) -> Self {
        self.on_range_formatted_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased callback receiving `value_format`-encoded range strings.
    pub fn on_range_formatted_change_any(
        mut self,
        f: impl Fn(Option<(&str, &str)>, &mut Tx) + 'static,
    ) -> Self {
        self.on_range_formatted_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed clear callback.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |s: StateAccess<'_>, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased clear callback.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |_, tx| f(tx)));
        self
    }

    /// Typed popup open-state change callback.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, _| {
            f(s.downcast::<S>(), open);
        }));
        self
    }

    /// State-erased popup open-state change callback.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Registers a modifier closure targeting a semantic [`DateTimePickerPart`].
    pub fn part_modifier(
        mut self,
        part: DateTimePickerPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Builds the `DateTimePicker` element using unified `&UiCtx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let size = self.size.unwrap_or(theme.component_size);
        let eff_value_format = self
            .value_format
            .clone()
            .unwrap_or_else(|| self.format.clone());

        let default_start_time = self
            .default_range_time
            .map(|(a, _)| a)
            .or(self.default_time)
            .unwrap_or_default();
        let default_end_time = self
            .default_range_time
            .map(|(_, b)| b)
            .or(self.default_time)
            .unwrap_or_default();

        // Initialize or load instance-isolated state from WidgetStore.
        let init_single = self.default_value;
        let init_range = self.default_range_value;
        let mut st = store.get_or_insert_with::<DateTimeStoreState>(&scope, &key, || {
            let anchor = match self.mode {
                DateTimePickerMode::DateTime => {
                    init_single.map(|dt| month_first(dt.date))
                }
                DateTimePickerMode::DateTimeRange => {
                    init_range.map(|(s, _)| month_first(s.date))
                }
            }
            .unwrap_or_else(|| CalendarDate::today().first_of_month());
            DateTimeStoreState {
                open: false,
                single_value: init_single,
                range_value: init_range,
                draft_single: init_single,
                draft_start: init_range.map(|(s, _)| s),
                draft_end: init_range.map(|(_, e)| e),
                selecting_range_end: false,
                hover_date: None,
                left_month: anchor,
                right_month: init_range
                    .map(|(_, e)| month_first(e.date))
                    .filter(|&m| m > anchor)
                    .unwrap_or_else(|| anchor.add_months(1)),
                active_time_spinner: None,
                trigger_rect: Live::new([0.0; 4]),
            }
        });

        // Keep controlled props authoritative over stale uncontrolled state.
        if self.has_controlled_value {
            st.single_value = self.value;
        }
        if self.has_controlled_range {
            st.range_value = self.range_value;
        }
        let is_open = if self.disabled {
            false
        } else {
            self.open.unwrap_or(st.open)
        };
        let committed_single = st.single_value;
        let committed_range = st.range_value;
        let has_value = match self.mode {
            DateTimePickerMode::DateTime => committed_single.is_some(),
            DateTimePickerMode::DateTimeRange => committed_range.is_some(),
        };

        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| dp.select_date.clone());
        let start_placeholder = self
            .start_placeholder
            .clone()
            .unwrap_or_else(|| dp.start_date.clone());
        let end_placeholder = self
            .end_placeholder
            .clone()
            .unwrap_or_else(|| dp.end_date.clone());
        let range_separator = self
            .range_separator
            .clone()
            .unwrap_or_else(|| "-".into());

        let width = self.width.unwrap_or(match self.mode {
            DateTimePickerMode::DateTime => DEFAULT_DATETIME_WIDTH,
            DateTimePickerMode::DateTimeRange => DEFAULT_DATETIMERANGE_WIDTH,
        });
        let h = theme.size_height(size);
        let pad_x = FieldChrome::default_pad_x(size);
        let affix_color = FieldChrome::affix_color(theme, self.status, self.disabled);
        let font_size = match size {
            ComponentSize::Large => theme.font_size_base,
            ComponentSize::Default => theme.font_size_base,
            ComponentSize::Small => theme.font_size_extra_small,
        };
        let value_font = theme.font_tabular(font_size);

        let prefix_icon = self
            .prefix_icon
            .clone()
            .unwrap_or_else(|| IconSource::from(&CALENDAR));
        let prefix_el = self.parts.apply_part(
            DateTimePickerPart::Prefix,
            el().shrink_by(0.0)
                .center_y()
                .color(affix_color)
                .child(ElIcon::new(prefix_icon).size(14.0).color(affix_color).build(cx)),
            theme,
        );

        // --- Trigger content ---
        let content_el = match self.mode {
            DateTimePickerMode::DateTime => {
                let (label_str, color) = match committed_single {
                    Some(dt) => (
                        format_datetime(dt, &self.format, dp),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.components.input_text_color
                        },
                    ),
                    None => (
                        placeholder.clone(),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.text_color_placeholder
                        },
                    ),
                };
                text(label_str)
                    .key(format!("{key}/display"))
                    .font(value_font)
                    .color(color)
                    .truncate()
                    .grow(1.0)
                    .min_w(0.0)
            }
            DateTimePickerMode::DateTimeRange => {
                let (s_txt, s_col, e_txt, e_col) = match committed_range {
                    Some((sv, ev)) => (
                        format_datetime(sv, &self.format, dp),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.components.input_text_color
                        },
                        format_datetime(ev, &self.format, dp),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.components.input_text_color
                        },
                    ),
                    None => (
                        start_placeholder.clone(),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.text_color_placeholder
                        },
                        end_placeholder.clone(),
                        if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.text_color_placeholder
                        },
                    ),
                };
                let sep_el = self.parts.apply_part(
                    DateTimePickerPart::Separator,
                    text(range_separator)
                        .font(TextStyle::new(font_size, 400.0).lh(theme.line_height_base))
                        .color(if self.disabled {
                            theme.disabled_text_color
                        } else {
                            theme.text_color_primary
                        })
                        .shrink_by(0.0),
                    theme,
                );
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(6.0)
                    .center_y()
                    .child(
                        el().grow(1.0).min_w(0.0).center().child(
                            text(s_txt)
                                .key(format!("{key}/display-start"))
                                .font(value_font)
                                .color(s_col)
                                .truncate(),
                        ),
                    )
                    .child(sep_el)
                    .child(
                        el().grow(1.0).min_w(0.0).center().child(
                            text(e_txt)
                                .key(format!("{key}/display-end"))
                                .font(value_font)
                                .color(e_col)
                                .truncate(),
                        ),
                    )
            }
        };

        // --- Clear button ---
        let clear_btn = if self.clearable && has_value && !self.disabled {
            let st_clr = store.clone();
            let sc_clr = scope.clone();
            let k_clr = key.clone();
            let mode = self.mode;
            let vf = eff_value_format.clone();
            let dp_clr = dp.clone();
            let on_c = self.on_change.clone();
            let on_rc = self.on_range_change.clone();
            let on_fc = self.on_formatted_change.clone();
            let on_rfc = self.on_range_formatted_change.clone();
            let on_clr = self.on_clear.clone();
            let clr_icon = self
                .clear_icon
                .clone()
                .unwrap_or_else(|| IconSource::from(&CIRCLE_CLOSE_FILLED));
            let btn = FieldClearButton::new(format!("{key}/clear"), dp.clear.clone())
                .icon(clr_icon)
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    st_clr.update::<DateTimeStoreState>(
                        &sc_clr,
                        &k_clr,
                        DateTimeStoreState::default,
                        |ds| {
                            ds.single_value = None;
                            ds.range_value = None;
                            ds.draft_single = None;
                            ds.draft_start = None;
                            ds.draft_end = None;
                            ds.selecting_range_end = false;
                            ds.hover_date = None;
                            ds.active_time_spinner = None;
                        },
                    );
                    match mode {
                        DateTimePickerMode::DateTime => {
                            emit_single_change(None, &vf, &dp_clr, &on_c, &on_fc, s.reborrow(), tx);
                        }
                        DateTimePickerMode::DateTimeRange => {
                            emit_range_change(None, &vf, &dp_clr, &on_rc, &on_rfc, s.reborrow(), tx);
                        }
                    }
                    if let Some(cb) = &on_clr {
                        cb.call(s.reborrow(), tx);
                    }
                }))
                .build(cx);
            Some(self.parts.apply_part(DateTimePickerPart::ClearButton, btn, theme))
        } else {
            None
        };

        // --- Trigger shell ---
        let mut inner = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(match self.mode {
                DateTimePickerMode::DateTime => placeholder.clone(),
                DateTimePickerMode::DateTimeRange => {
                    format!("{start_placeholder} {end_placeholder}")
                }
            })
            .has_popup(HasPopup::Dialog)
            .expanded(is_open)
            .w(width)
            .h(h)
            .px(pad_x)
            .gap(6.0)
            .center_y()
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(prefix_el)
            .child(content_el);
        if let Some(cb) = clear_btn {
            inner = inner.child(cb.shrink_by(0.0));
        }

        let mut trigger = FieldChrome::new(key.clone())
            .variant(self.variant)
            .size(size)
            .status(self.status)
            .disabled(self.disabled)
            .focused_opt(if is_open { Some(true) } else { None })
            .apply(inner, cx);

        let live_trig_rect = st.trigger_rect.clone();
        trigger = trigger.on_layout_any(move |rect, tx| {
            live_trig_rect.set(rect);
            tx.live_only();
        });

        if !self.disabled {
            let st_t = store.clone();
            let sc_t = scope.clone();
            let k_t = key.clone();
            let controlled_open = self.open;
            let on_open = self.on_open_change.clone();
            let mode = self.mode;
            let has_ctrl_single = self.has_controlled_value;
            let has_ctrl_range = self.has_controlled_range;
            let toggle_open = move |s: StateAccess<'_>, tx: &mut Tx| {
                let mut next_open = false;
                st_t.update::<DateTimeStoreState>(
                    &sc_t,
                    &k_t,
                    DateTimeStoreState::default,
                    |ds| {
                        let cur = controlled_open.unwrap_or(ds.open);
                        next_open = !cur;
                        if next_open {
                            match mode {
                                DateTimePickerMode::DateTime => {
                                    let active_val = if has_ctrl_single {
                                        committed_single
                                    } else {
                                        ds.single_value
                                    };
                                    let base = active_val.unwrap_or_else(|| {
                                        DateTimeValue::new(
                                            CalendarDate::today(),
                                            default_start_time,
                                        )
                                    });
                                    ds.single_value = active_val;
                                    ds.draft_single = active_val;
                                    ds.left_month = month_first(base.date);
                                }
                                DateTimePickerMode::DateTimeRange => {
                                    let active_rng = if has_ctrl_range {
                                        committed_range
                                    } else {
                                        ds.range_value
                                    };
                                    ds.range_value = active_rng;
                                    ds.draft_start = active_rng.map(|(sv, _)| sv);
                                    ds.draft_end = active_rng.map(|(_, ev)| ev);
                                    ds.selecting_range_end = false;
                                    ds.hover_date = None;
                                    let base = active_rng
                                        .map(|(sv, _)| month_first(sv.date))
                                        .unwrap_or_else(|| CalendarDate::today().first_of_month());
                                    ds.left_month = base;
                                    ds.right_month = active_rng
                                        .map(|(_, ev)| month_first(ev.date))
                                        .filter(|&m| m > base)
                                        .unwrap_or_else(|| base.add_months(1));
                                }
                            }
                            ds.active_time_spinner = None;
                        } else {
                            ds.active_time_spinner = None;
                            ds.selecting_range_end = false;
                            ds.hover_date = None;
                        }
                        if controlled_open.is_none() {
                            ds.open = next_open;
                        }
                    },
                );
                if let Some(cb) = &on_open {
                    cb(s, next_open, tx);
                }
            };
            let toggle_key = toggle_open.clone();
            trigger = trigger
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(toggle_open))
                .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    if matches!(ev.key, Key::Enter) || matches!(&ev.key, Key::Text(t) if t == " ") {
                        toggle_key(s, tx);
                        true
                    } else {
                        false
                    }
                }));
        }
        trigger = self.parts.apply_part(DateTimePickerPart::Trigger, trigger, theme);

        // --- Push popup overlay when open ---
        if is_open {
            let popup = self.build_popup(
                &st,
                &trigger_key,
                &popup_key,
                &eff_value_format,
                default_start_time,
                default_end_time,
                cx,
            );
            cx.push_popup(popup);
        }

        let root = row().key(key).w_fit().child(trigger);
        self.parts.apply_part(DateTimePickerPart::Root, root, theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_popup(
        &self,
        st: &DateTimeStoreState,
        trigger_key: &str,
        popup_key: &str,
        eff_value_format: &str,
        default_start_time: TimeValue,
        default_end_time: TimeValue,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let has_sidebar = !self.shortcuts.is_empty();
        let dual_panel =
            self.mode == DateTimePickerMode::DateTimeRange && !self.single_panel;
        let body_w = if dual_panel {
            RANGE_PANEL_WIDTH
        } else {
            SINGLE_PANEL_WIDTH
        };
        let total_w = body_w + if has_sidebar { SIDEBAR_WIDTH } else { 0.0 };

        // Shared close (discard uncommitted draft).
        let make_close = |return_focus: bool| {
            let st_c = store.clone();
            let sc_c = scope.clone();
            let k_c = key.clone();
            let ret_k = trigger_key.to_owned();
            let controlled_open = self.open;
            let on_open = self.on_open_change.clone();
            TxHandler::from_erased(move |s, tx| {
                st_c.update::<DateTimeStoreState>(
                    &sc_c,
                    &k_c,
                    DateTimeStoreState::default,
                    |ds| {
                        if controlled_open.is_none() {
                            ds.open = false;
                        }
                        ds.draft_single = ds.single_value;
                        ds.draft_start = ds.range_value.map(|(sv, _)| sv);
                        ds.draft_end = ds.range_value.map(|(_, ev)| ev);
                        ds.selecting_range_end = false;
                        ds.hover_date = None;
                        ds.active_time_spinner = None;
                    },
                );
                if let Some(cb) = &on_open {
                    cb(s, false, tx);
                }
                if return_focus {
                    tx.focus(&ret_k, false);
                }
            })
        };

        let sidebar_el = if has_sidebar {
            Some(self.build_sidebar(eff_value_format, cx))
        } else {
            None
        };

        let time_header_el = self.build_time_header(st, default_start_time, default_end_time, cx);
        let time_spinner_el = st.active_time_spinner.map(|side| {
            self.build_time_spinner(st, side, default_start_time, default_end_time, cx)
        });

        let calendars_el = if dual_panel {
            let left_m = st.left_month;
            let right_m = if self.unlink_panels {
                st.right_month
            } else {
                left_m.add_months(1)
            };
            row()
                .w_full()
                .child(self.build_calendar_panel(
                    st,
                    0,
                    left_m,
                    true,
                    self.unlink_panels,
                    default_start_time,
                    default_end_time,
                    cx,
                ))
                .child(el().w(1.0).h_full().fill(theme.border_color_lighter))
                .child(self.build_calendar_panel(
                    st,
                    1,
                    right_m,
                    self.unlink_panels,
                    true,
                    default_start_time,
                    default_end_time,
                    cx,
                ))
        } else {
            self.build_calendar_panel(
                st,
                0,
                st.left_month,
                true,
                true,
                default_start_time,
                default_end_time,
                cx,
            )
        };

        let footer_el =
            self.build_footer(st, eff_value_format, default_start_time, default_end_time, cx);

        let mut panel_col = col()
            .key(format!("{key}/panel"))
            .w(body_w)
            .min_w(0.0)
            .child(time_header_el);
        if let Some(spinner) = time_spinner_el {
            panel_col = panel_col.child(spinner);
        }
        panel_col = panel_col.child(calendars_el).child(footer_el);
        let panel_col = self.parts.apply_part(DateTimePickerPart::Panel, panel_col, theme);

        let mut body_row = row().w_full().min_w(0.0);
        if let Some(sb) = sidebar_el {
            body_row = body_row.child(sb);
        }
        body_row = body_row.child(panel_col);

        let card = PopperFrame::new(popup_key, trigger_key)
            .role("dialog")
            .label(match self.mode {
                DateTimePickerMode::DateTime => dp.select_date.clone(),
                DateTimePickerMode::DateTimeRange => {
                    format!("{} - {}", dp.start_date, dp.end_date)
                }
            })
            .placement(self.placement)
            .gap(POPUP_GAP)
            .width_mode(PopupWidthMode::Fixed(total_w))
            .padding(0.0)
            .child_gap(0.0)
            .focus_return(trigger_key)
            .preserve_focus_on_press(true)
            .swallow_press(true)
            .on_close(make_close(true))
            .child(body_row)
            .build(cx);

        let trig_rect_live = st.trigger_rect.clone();
        let dismissed = PopupDismiss::attach_outside_press(
            card,
            move || {
                let r = trig_rect_live.get();
                (r[2] > 0.0 && r[3] > 0.0).then_some(r)
            },
            make_close(false),
        );
        self.parts.apply_part(DateTimePickerPart::Popup, dismissed, theme)
    }

    fn build_sidebar(&self, eff_value_format: &str, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();

        let mut list = col()
            .key(format!("{key}/sidebar"))
            .w(SIDEBAR_WIDTH)
            .shrink_by(0.0)
            .pt(6.0)
            .pb(6.0)
            .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter);

        for (idx, sc) in self.shortcuts.iter().enumerate() {
            let sc_val = sc.value.clone();
            let st_s = store.clone();
            let sc_s = scope.clone();
            let k_s = key.clone();
            let controlled_open = self.open;
            let on_open = self.on_open_change.clone();
            let on_c = self.on_change.clone();
            let on_rc = self.on_range_change.clone();
            let on_fc = self.on_formatted_change.clone();
            let on_rfc = self.on_range_formatted_change.clone();
            let vf = eff_value_format.to_owned();
            let dp_s = dp.clone();

            let item = el()
                .key(format!("{key}/shortcut-{idx}"))
                .role("button")
                .label(sc.text.clone())
                .w_full()
                .h(28.0)
                .px(12.0)
                .center_y()
                .cursor(Cursor::Pointer)
                .focusable(false)
                .preserve_focus_on_press(true)
                .hover_fill(theme.primary.light_9)
                .press_fill(theme.primary.light_8)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    match &sc_val {
                        DateTimeShortcutValue::Single(gen_fn) => {
                            let dt = gen_fn();
                            st_s.update::<DateTimeStoreState>(
                                &sc_s,
                                &k_s,
                                DateTimeStoreState::default,
                                |ds| {
                                    ds.single_value = Some(dt);
                                    ds.draft_single = Some(dt);
                                    ds.left_month = month_first(dt.date);
                                    ds.active_time_spinner = None;
                                    if controlled_open.is_none() {
                                        ds.open = false;
                                    }
                                },
                            );
                            emit_single_change(
                                Some(dt),
                                &vf,
                                &dp_s,
                                &on_c,
                                &on_fc,
                                s.reborrow(),
                                tx,
                            );
                        }
                        DateTimeShortcutValue::Range(gen_fn) => {
                            let (a, b) = gen_fn();
                            let pair = normalize_range(a, b);
                            st_s.update::<DateTimeStoreState>(
                                &sc_s,
                                &k_s,
                                DateTimeStoreState::default,
                                |ds| {
                                    ds.range_value = Some(pair);
                                    ds.draft_start = Some(pair.0);
                                    ds.draft_end = Some(pair.1);
                                    ds.selecting_range_end = false;
                                    ds.hover_date = None;
                                    ds.left_month = month_first(pair.0.date);
                                    ds.right_month = month_first(pair.1.date)
                                        .max(month_first(pair.0.date).add_months(1));
                                    ds.active_time_spinner = None;
                                    if controlled_open.is_none() {
                                        ds.open = false;
                                    }
                                },
                            );
                            emit_range_change(
                                Some(pair),
                                &vf,
                                &dp_s,
                                &on_rc,
                                &on_rfc,
                                s.reborrow(),
                                tx,
                            );
                        }
                    }
                    if let Some(cb) = &on_open {
                        cb(s.reborrow(), false, tx);
                    }
                }))
                .child(
                    text(sc.text.clone())
                        .font(TextStyle::new(theme.font_size_base, 400.0).lh(20.0))
                        .color(theme.text_color_regular)
                        .truncate(),
                );
            let item = self
                .parts
                .apply_part(DateTimePickerPart::ShortcutItem, item, theme);
            list = list.child(item);
        }

        self.parts.apply_part(DateTimePickerPart::Sidebar, list, theme)
    }

    fn build_time_header(
        &self,
        st: &DateTimeStoreState,
        default_start_time: TimeValue,
        default_end_time: TimeValue,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let key = self.key.clone();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let make_chip = |chip_key: String, label: String, placeholder: &str, active: bool| {
            let has_text = !label.is_empty();
            let disp = if has_text {
                label
            } else {
                placeholder.to_owned()
            };
            row()
                .key(chip_key)
                .h(28.0)
                .px(8.0)
                .gap(4.0)
                .grow(1.0)
                .min_w(0.0)
                .center_y()
                .justify_between()
                .radius(theme.border_radius_base)
                .fill(theme.components.input_bg_color)
                .border(
                    1.0,
                    if active {
                        theme.primary.base
                    } else {
                        theme.components.input_border_color
                    },
                )
                .child(
                    text(disp)
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(if has_text {
                            theme.text_color_regular
                        } else {
                            theme.text_color_placeholder
                        })
                        .truncate()
                        .grow(1.0)
                        .min_w(0.0),
                )
        };

        let make_time_btn =
            |side: usize, time_txt: String, placeholder: &str, active: bool| {
                let st_b = store.clone();
                let sc_b = scope.clone();
                let k_b = key.clone();
                let mode = self.mode;
                let has_secs = time_format_has_seconds(&self.time_format);
                let is_12h = time_format_is_12h(&self.time_format);
                let chip = make_chip(
                    format!("{key}/time-hdr-{side}"),
                    time_txt,
                    placeholder,
                    active,
                );
                chip.role("button")
                    .label(dp.select_time.clone())
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .preserve_focus_on_press(true)
                    .press_on_return()
                    .hover_border(theme.primary.base)
                    .child(
                        el().shrink_by(0.0).child(
                            ElIcon::new(&CLOCK)
                                .size(12.0)
                                .color(if active {
                                    theme.primary.base
                                } else {
                                    theme.text_color_placeholder
                                })
                                .build(cx),
                        ),
                    )
                    .on_press(TxHandler::from_erased(move |_, _| {
                        let mut opened_time: Option<TimeValue> = None;
                        st_b.update::<DateTimeStoreState>(
                            &sc_b,
                            &k_b,
                            DateTimeStoreState::default,
                            |ds| {
                                if ds.active_time_spinner == Some(side) {
                                    ds.active_time_spinner = None;
                                } else {
                                    ds.active_time_spinner = Some(side);
                                    opened_time = Some(match (mode, side) {
                                        (DateTimePickerMode::DateTime, _) => ds
                                            .draft_single
                                            .map(|dt| dt.time)
                                            .unwrap_or(default_start_time),
                                        (DateTimePickerMode::DateTimeRange, 0) => ds
                                            .draft_start
                                            .map(|dt| dt.time)
                                            .unwrap_or(default_start_time),
                                        (DateTimePickerMode::DateTimeRange, _) => ds
                                            .draft_end
                                            .map(|dt| dt.time)
                                            .unwrap_or(default_end_time),
                                    });
                                }
                            },
                        );
                        if let Some(tv) = opened_time {
                            queue_spinner_scroll_sync(
                                &st_b, &sc_b, &k_b, side, tv, is_12h, has_secs,
                            );
                        }
                    }))
            };

        let bar = match self.mode {
            DateTimePickerMode::DateTime => {
                let draft = st.draft_single;
                let d_txt = draft
                    .map(|dt| format_datetime(dt, &self.date_format, dp))
                    .unwrap_or_default();
                let t_txt = draft
                    .map(|dt| format_datetime(dt, &self.time_format, dp))
                    .unwrap_or_else(|| {
                        let preview =
                            DateTimeValue::new(CalendarDate::today(), default_start_time);
                        format_datetime(preview, &self.time_format, dp)
                    });
                let date_chip = make_chip(
                    format!("{key}/date-hdr-0"),
                    d_txt,
                    &dp.select_date,
                    false,
                );
                let time_btn = make_time_btn(
                    0,
                    t_txt,
                    &dp.select_time,
                    st.active_time_spinner == Some(0),
                );
                row()
                    .key(format!("{key}/time-header"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(8.0)
                    .center_y()
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(date_chip)
                    .child(time_btn)
            }
            DateTimePickerMode::DateTimeRange => {
                let sd_txt = st
                    .draft_start
                    .map(|dt| format_datetime(dt, &self.date_format, dp))
                    .unwrap_or_default();
                let st_txt = st
                    .draft_start
                    .map(|dt| format_datetime(dt, &self.time_format, dp))
                    .unwrap_or_else(|| {
                        let preview =
                            DateTimeValue::new(CalendarDate::today(), default_start_time);
                        format_datetime(preview, &self.time_format, dp)
                    });
                let ed_txt = st
                    .draft_end
                    .map(|dt| format_datetime(dt, &self.date_format, dp))
                    .unwrap_or_default();
                let et_txt = st
                    .draft_end
                    .map(|dt| format_datetime(dt, &self.time_format, dp))
                    .unwrap_or_else(|| {
                        let preview = DateTimeValue::new(CalendarDate::today(), default_end_time);
                        format_datetime(preview, &self.time_format, dp)
                    });
                let start_group = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(4.0)
                    .child(make_chip(
                        format!("{key}/date-hdr-0"),
                        sd_txt,
                        &dp.start_date,
                        false,
                    ))
                    .child(make_time_btn(
                        0,
                        st_txt,
                        &dp.start_time,
                        st.active_time_spinner == Some(0),
                    ));
                let end_group = row()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(4.0)
                    .child(make_chip(
                        format!("{key}/date-hdr-1"),
                        ed_txt,
                        &dp.end_date,
                        false,
                    ))
                    .child(make_time_btn(
                        1,
                        et_txt,
                        &dp.end_time,
                        st.active_time_spinner == Some(1),
                    ));
                let mut r = row()
                    .key(format!("{key}/time-header"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(8.0)
                    .center_y()
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter);
                if self.single_panel {
                    r = r.child(col().w_full().gap(6.0).child(start_group).child(end_group));
                } else {
                    r = r
                        .child(start_group)
                        .child(
                            ElIcon::new(&ARROW_RIGHT)
                                .size(14.0)
                                .color(theme.text_color_secondary)
                                .build(cx),
                        )
                        .child(end_group);
                }
                r
            }
        };

        self.parts.apply_part(DateTimePickerPart::TimeHeader, bar, theme)
    }

    fn build_time_spinner(
        &self,
        st: &DateTimeStoreState,
        side: usize,
        default_start_time: TimeValue,
        default_end_time: TimeValue,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let key = self.key.clone();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let has_secs = time_format_has_seconds(&self.time_format);
        let is_12h = time_format_is_12h(&self.time_format);
        let upper_ampm = time_format_ampm_upper(&self.time_format);

        let cur_time = match (self.mode, side) {
            (DateTimePickerMode::DateTime, _) => st
                .draft_single
                .map(|dt| dt.time)
                .unwrap_or(default_start_time),
            (DateTimePickerMode::DateTimeRange, 0) => st
                .draft_start
                .map(|dt| dt.time)
                .unwrap_or(default_start_time),
            (DateTimePickerMode::DateTimeRange, _) => st
                .draft_end
                .map(|dt| dt.time)
                .unwrap_or(default_end_time),
        };
        let is_pm = cur_time.hour >= 12;

        let build_col = |col_id: &'static str, count: usize, selected: usize| -> El {
            let vp_key = spinner_vp_key(&key, side, col_id);
            let sync_key = spinner_sync_key(&key, side, col_id);
            let sb_prefix = format!("{key}/spinner-{side}-{col_id}/sb");
            let pending_sync = store.get_or_insert_with::<PendingSpinnerScroll>(
                &scope,
                &sync_key,
                PendingSpinnerScroll::default,
            );
            let handles = get_or_init_overlay_scrollbar_handles(&store, &scope, &sb_prefix);
            let sb_style = OverlayScrollBarStyle::listy(theme);
            handles.configure(ScrollBarConfig {
                visibility: ScrollBarVisibility::Optional,
                allow_v: true,
                allow_h: false,
                split_axes: false,
                gutter_h: false,
                insets: OverlayScrollBarInsets::ZERO,
                style: sb_style,
            });

            let mut list = col()
                .w_full()
                .child(el().w_full().h(SPINNER_PAD_Y).shrink_by(0.0));
            for idx in 0..count {
                let is_sel = idx == selected;
                let label_txt = if col_id == "h" && is_12h {
                    let h12 = if idx == 0 { 12 } else { idx };
                    format!("{h12:02}")
                } else {
                    format!("{idx:02}")
                };
                let st_u = store.clone();
                let sc_u = scope.clone();
                let k_u = key.clone();
                let vp_u = vp_key.clone();
                let mode = self.mode;
                let item = el()
                    .key(format!("{key}/sp-{side}-{col_id}-{idx}"))
                    .role("option")
                    .label(label_txt.clone())
                    .w_full()
                    .h(SPINNER_ITEM_H)
                    .shrink_by(0.0)
                    .center()
                    .cursor(Cursor::Pointer)
                    .focusable(false)
                    .preserve_focus_on_press(true)
                    .fill(if is_sel {
                        theme.primary.light_9
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover_fill(theme.fill_color_light)
                    .on_press(TxHandler::from_erased(move |_, tx| {
                        st_u.update::<DateTimeStoreState>(
                            &sc_u,
                            &k_u,
                            DateTimeStoreState::default,
                            |ds| {
                                let apply = |tv: TimeValue| -> TimeValue {
                                    match col_id {
                                        "h" => {
                                            let next_h = if is_12h {
                                                let base = if idx == 12 { 0 } else { idx as u8 };
                                                if tv.hour >= 12 { base + 12 } else { base }
                                            } else {
                                                idx as u8
                                            };
                                            TimeValue::new(next_h, tv.minute, tv.second)
                                        }
                                        "m" => TimeValue::new(tv.hour, idx as u8, tv.second),
                                        _ => TimeValue::new(tv.hour, tv.minute, idx as u8),
                                    }
                                };
                                match (mode, side) {
                                    (DateTimePickerMode::DateTime, _) => {
                                        let base = ds.draft_single.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_start_time,
                                            )
                                        });
                                        ds.draft_single = Some(base.with_time(apply(base.time)));
                                    }
                                    (DateTimePickerMode::DateTimeRange, 0) => {
                                        let base = ds.draft_start.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_start_time,
                                            )
                                        });
                                        ds.draft_start = Some(base.with_time(apply(base.time)));
                                    }
                                    (DateTimePickerMode::DateTimeRange, _) => {
                                        let base = ds.draft_end.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_end_time,
                                            )
                                        });
                                        ds.draft_end = Some(base.with_time(apply(base.time)));
                                    }
                                }
                            },
                        );
                        tx.scroll_to_instant(&vp_u, 0.0, idx as f32 * SPINNER_ITEM_H);
                    }))
                    .child(
                        text(label_txt)
                            .font(if is_sel {
                                TextStyle::new(theme.font_size_extra_small, 700.0)
                                    .lh(20.0)
                                    .features("'tnum' 1")
                            } else {
                                theme.font_tabular(theme.font_size_extra_small)
                            })
                            .color(if is_sel {
                                theme.primary.base
                            } else {
                                theme.text_color_regular
                            }),
                    );
                list = list.child(item);
            }
            list = list.child(el().w_full().h(SPINNER_PAD_Y).shrink_by(0.0));

            let h_sync = Rc::clone(&handles);
            let vp_sync = vp_key.clone();
            let ps_layout = pending_sync.0;
            let vp = col()
                .key(vp_key.clone())
                .w_full()
                .h(SPINNER_VIEW_H)
                .min_w(0.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
                .chain_scroll_offset(move |pos: ScrollPos| {
                    h_sync.sync(pos);
                })
                .child(list);

            // Fire one-shot initial scroll sync from an inert sibling after the viewport
            // (mirrors `basic/scrollbar.rs`), leaving `tx.live_only()` off when scrolling.
            let sync_target = el()
                .key(format!("{sb_prefix}/sync-target"))
                .pin(Some(0.0), Some(0.0), None, None)
                .size(1.0, 1.0)
                .opacity(0.0)
                .inert()
                .a11y_hidden()
                .on_layout_any(move |_, tx| {
                    if let Some(target_y) = ps_layout.take() {
                        tx.scroll_to_instant(&vp_sync, 0.0, target_y);
                    } else {
                        tx.live_only();
                    }
                });

            let h_hov = Rc::clone(&handles);
            el().grow(1.0)
                .min_w(0.0)
                .h(SPINNER_VIEW_H)
                .clip_x()
                .clip_y()
                .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
                    tx.live_only();
                    h_hov.set_area_hovered(hovered);
                })
                .child(vp)
                .child(sync_target)
                .child(build_overlay_scrollbar_track(
                    handles,
                    1,
                    &sb_prefix,
                    vp_key,
                    ScrollBarVisibility::Optional,
                    sb_style,
                ))
        };

        let hour_count = if is_12h { 12 } else { 24 };
        let hour_sel = if is_12h {
            (cur_time.hour % 12) as usize
        } else {
            cur_time.hour as usize
        };

        let mut cols = row()
            .w_full()
            .h(SPINNER_VIEW_H)
            .child(build_col("h", hour_count, hour_sel))
            .child(el().w(1.0).h_full().fill(theme.border_color_lighter))
            .child(build_col("m", 60, cur_time.minute as usize));
        if has_secs {
            cols = cols
                .child(el().w(1.0).h_full().fill(theme.border_color_lighter))
                .child(build_col("s", 60, cur_time.second as usize));
        }
        if is_12h {
            let st_ap = store.clone();
            let sc_ap = scope.clone();
            let k_ap = key.clone();
            let mode = self.mode;
            let am_lbl = if upper_ampm { "AM" } else { "am" };
            let pm_lbl = if upper_ampm { "PM" } else { "pm" };
            let make_ap_btn = |lbl: &'static str, target_pm: bool, active: bool| {
                let st_a = st_ap.clone();
                let sc_a = sc_ap.clone();
                let k_a = k_ap.clone();
                el().key(format!("{key}/sp-{side}-{lbl}"))
                    .role("button")
                    .label(lbl)
                    .w(44.0)
                    .h(28.0)
                    .center()
                    .radius(theme.border_radius_base)
                    .cursor(Cursor::Pointer)
                    .preserve_focus_on_press(true)
                    .fill(if active {
                        theme.primary.light_9
                    } else {
                        Color::TRANSPARENT
                    })
                    .hover_fill(theme.fill_color_light)
                    .on_press(TxHandler::from_erased(move |_, _| {
                        st_a.update::<DateTimeStoreState>(
                            &sc_a,
                            &k_a,
                            DateTimeStoreState::default,
                            |ds| {
                                let shift = |tv: TimeValue| -> TimeValue {
                                    let h = (tv.hour % 12) + if target_pm { 12 } else { 0 };
                                    TimeValue::new(h, tv.minute, tv.second)
                                };
                                match (mode, side) {
                                    (DateTimePickerMode::DateTime, _) => {
                                        let base = ds.draft_single.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_start_time,
                                            )
                                        });
                                        ds.draft_single = Some(base.with_time(shift(base.time)));
                                    }
                                    (DateTimePickerMode::DateTimeRange, 0) => {
                                        let base = ds.draft_start.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_start_time,
                                            )
                                        });
                                        ds.draft_start = Some(base.with_time(shift(base.time)));
                                    }
                                    (DateTimePickerMode::DateTimeRange, _) => {
                                        let base = ds.draft_end.unwrap_or_else(|| {
                                            DateTimeValue::new(
                                                CalendarDate::today(),
                                                default_end_time,
                                            )
                                        });
                                        ds.draft_end = Some(base.with_time(shift(base.time)));
                                    }
                                }
                            },
                        );
                    }))
                    .child(
                        text(lbl)
                            .font(theme.font_tabular(theme.font_size_extra_small))
                            .color(if active {
                                theme.primary.base
                            } else {
                                theme.text_color_regular
                            }),
                    )
            };
            cols = cols
                .child(el().w(1.0).h_full().fill(theme.border_color_lighter))
                .child(
                    col()
                        .w(56.0)
                        .h_full()
                        .center()
                        .gap(6.0)
                        .child(make_ap_btn(am_lbl, false, !is_pm))
                        .child(make_ap_btn(pm_lbl, true, is_pm)),
                );
        }

        let st_done = store.clone();
        let sc_done = scope.clone();
        let k_done = key.clone();
        let header = row()
            .w_full()
            .px(12.0)
            .py(6.0)
            .justify_between()
            .center_y()
            .fill(theme.fill_color_lighter)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                text(format!(
                    "{}: {}",
                    dp.select_time,
                    format_datetime(
                        DateTimeValue::new(CalendarDate::today(), cur_time),
                        &self.time_format,
                        dp
                    )
                ))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_regular),
            )
            .child(
                Button::new(dp.confirm.clone())
                    .key(format!("{key}/spinner-done"))
                    .size(ComponentSize::Small)
                    .text(true)
                    .on_press_any(move |_| {
                        st_done.update::<DateTimeStoreState>(
                            &sc_done,
                            &k_done,
                            DateTimeStoreState::default,
                            |ds| {
                                ds.active_time_spinner = None;
                            },
                        );
                    })
                    .build(cx),
            );

        let container = col()
            .key(format!("{key}/time-spinner"))
            .w_full()
            .fill(theme.bg_color_overlay)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(header)
            .child(cols);
        self.parts
            .apply_part(DateTimePickerPart::TimeSpinner, container, theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_calendar_panel(
        &self,
        st: &DateTimeStoreState,
        panel_idx: usize,
        month: CalendarDate,
        show_prev: bool,
        show_next: bool,
        default_start_time: TimeValue,
        default_end_time: TimeValue,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let key = self.key.clone();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let today = CalendarDate::today();

        let make_nav_btn = |id: &'static str, icon: IconSource, label: String, delta_months: i32| {
            let st_n = store.clone();
            let sc_n = scope.clone();
            let k_n = key.clone();
            let unlink = self.unlink_panels;
            let dual = self.mode == DateTimePickerMode::DateTimeRange && !self.single_panel;
            el().key(format!("{key}/p{panel_idx}/{id}"))
                .role("button")
                .label(label)
                .w(24.0)
                .h(24.0)
                .center()
                .radius(theme.border_radius_base)
                .cursor(Cursor::Pointer)
                .focusable(false)
                .preserve_focus_on_press(true)
                .hover_group_pointer()
                .hover_fill(theme.fill_color_light)
                .on_press(TxHandler::from_erased(move |_, _| {
                    st_n.update::<DateTimeStoreState>(
                        &sc_n,
                        &k_n,
                        DateTimeStoreState::default,
                        |ds| {
                            if dual && unlink {
                                if panel_idx == 0 {
                                    ds.left_month = ds.left_month.add_months(delta_months);
                                } else {
                                    ds.right_month = ds.right_month.add_months(delta_months);
                                }
                            } else {
                                ds.left_month = ds.left_month.add_months(delta_months);
                                ds.right_month = ds.left_month.add_months(1);
                            }
                        },
                    );
                }))
                .child(
                    ElIcon::new(icon)
                        .size(12.0)
                        .color(theme.text_color_regular)
                        .group_color(theme.primary.base)
                        .build(cx),
                )
        };

        let prev_year_icon = self
            .prev_year_icon
            .clone()
            .unwrap_or_else(|| IconSource::from(&D_ARROW_LEFT));
        let prev_month_icon = self
            .prev_month_icon
            .clone()
            .unwrap_or_else(|| IconSource::from(&ARROW_LEFT));
        let next_month_icon = self
            .next_month_icon
            .clone()
            .unwrap_or_else(|| IconSource::from(&ARROW_RIGHT));
        let next_year_icon = self
            .next_year_icon
            .clone()
            .unwrap_or_else(|| IconSource::from(&D_ARROW_RIGHT));

        let mut left_nav = row().gap(2.0).center_y().w(52.0);
        if show_prev {
            left_nav = left_nav
                .child(make_nav_btn("prev-year", prev_year_icon, dp.prev_year.clone(), -12))
                .child(make_nav_btn("prev-month", prev_month_icon, dp.prev_month.clone(), -1));
        }

        let mut right_nav = row().gap(2.0).center_y().w(52.0);
        if show_next {
            right_nav = right_nav
                .child(make_nav_btn("next-month", next_month_icon, dp.next_month.clone(), 1))
                .child(make_nav_btn("next-year", next_year_icon, dp.next_year.clone(), 12));
        }

        let header_title = dp.format_year_month(month.year, month.month);
        let header = row()
            .key(format!("{key}/p{panel_idx}/header"))
            .w_full()
            .h(32.0)
            .justify_between()
            .center_y()
            .child(left_nav)
            .child(
                text(header_title)
                    .key(format!("{key}/p{panel_idx}/header-title"))
                    .font(TextStyle::new(15.0, 500.0).lh(22.0))
                    .color(theme.text_color_regular),
            )
            .child(right_nav);
        let header = self.parts.apply_part(DateTimePickerPart::Header, header, theme);

        // Weekday header rotated to `dp.first_day_of_week`.
        let mut wk_row = row()
            .w_full()
            .h(28.0)
            .center_y()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter);
        for (wi, wk_label) in dp.ordered_weeks().iter().enumerate() {
            wk_row = wk_row.child(
                el().key(format!("{key}/p{panel_idx}/wk-{wi}"))
                    .grow(1.0)
                    .min_w(0.0)
                    .center()
                    .child(
                        text((*wk_label).to_owned())
                            .font(TextStyle::new(12.0, 400.0).lh(18.0))
                            .color(theme.text_color_regular),
                    ),
            );
        }

        // Compute active selection / range highlight bounds.
        let sel_single = st.draft_single.map(|dt| dt.date);
        let (range_lo, range_hi) = match (st.draft_start, st.draft_end, st.hover_date) {
            (Some(a), Some(b), _) => {
                let (lo, hi) = if a.date <= b.date {
                    (a.date, b.date)
                } else {
                    (b.date, a.date)
                };
                (Some(lo), Some(hi))
            }
            (Some(a), None, Some(h)) if st.selecting_range_end => {
                if a.date <= h {
                    (Some(a.date), Some(h))
                } else {
                    (Some(h), Some(a.date))
                }
            }
            (Some(a), None, _) => (Some(a.date), None),
            _ => (None, None),
        };

        let cells = month_grid_cells(month, dp.first_day_of_week);
        let mut grid = col()
            .key(format!("{key}/p{panel_idx}/grid"))
            .w_full()
            .pt(4.0)
            .gap(2.0)
            .child(wk_row);

        for week_idx in 0..6 {
            let mut row_el = row().w_full().h(DAY_CELL_H).center_y();
            for day_idx in 0..7 {
                let cell_date = cells[week_idx * 7 + day_idx];
                let in_cur_month = cell_date.year == month.year && cell_date.month == month.month;
                let is_today = cell_date == today;
                let is_disabled = self
                    .disabled_date
                    .as_ref()
                    .is_some_and(|pred| pred(cell_date));

                let (is_selected, is_start, is_end, in_range) = match self.mode {
                    DateTimePickerMode::DateTime => {
                        (sel_single == Some(cell_date), false, false, false)
                    }
                    DateTimePickerMode::DateTimeRange => {
                        let s_eq = range_lo == Some(cell_date);
                        let e_eq = range_hi == Some(cell_date);
                        let inside = match (range_lo, range_hi) {
                            (Some(lo), Some(hi)) => cell_date > lo && cell_date < hi,
                            _ => false,
                        };
                        (false, s_eq, e_eq, inside && in_cur_month)
                    }
                };
                let is_endpoint = is_selected || (in_cur_month && (is_start || is_end));

                let band_fill = if is_disabled {
                    theme.fill_color_light
                } else if in_range || (in_cur_month && (is_start || is_end) && range_hi.is_some() && range_lo != range_hi) {
                    theme.primary.light_9
                } else {
                    Color::TRANSPARENT
                };
                let band_corners = if is_start && is_end {
                    [15.0; 4]
                } else if is_start && in_cur_month {
                    [15.0, 0.0, 0.0, 15.0]
                } else if is_end && in_cur_month {
                    [0.0, 15.0, 15.0, 0.0]
                } else {
                    [0.0; 4]
                };

                let text_color = if is_disabled {
                    theme.text_color_placeholder
                } else if is_endpoint {
                    Color::WHITE
                } else if is_today && in_cur_month {
                    theme.primary.base
                } else if in_cur_month {
                    theme.text_color_regular
                } else {
                    theme.text_color_placeholder
                };

                let disc = el()
                    .w(DAY_DISC_SIZE)
                    .h(DAY_DISC_SIZE)
                    .center()
                    .radius(DAY_DISC_SIZE * 0.5)
                    .fill(if is_endpoint && !is_disabled {
                        theme.primary.base
                    } else {
                        Color::TRANSPARENT
                    })
                    .child(
                        text(cell_date.day.to_string())
                            .font(if (is_today || is_endpoint) && !is_disabled {
                                TextStyle::new(12.0, 700.0).lh(24.0).features("'tnum' 1")
                            } else {
                                theme.font_tabular(12.0)
                            })
                            .color(text_color),
                    );

                let mut cell = el()
                    .key(format!("{key}/p{panel_idx}/day-{}", cell_date.format_iso()))
                    .role("gridcell")
                    .label(cell_date.format_iso())
                    .grow(1.0)
                    .min_w(0.0)
                    .h(DAY_CELL_H)
                    .center()
                    .corners(band_corners)
                    .fill(band_fill);

                if is_disabled {
                    cell = cell.cursor(Cursor::NotAllowed).aria_disabled(true);
                } else {
                    let st_d = store.clone();
                    let sc_d = scope.clone();
                    let k_d = key.clone();
                    let mode = self.mode;
                    let dual = mode == DateTimePickerMode::DateTimeRange && !self.single_panel;
                    let unlink = self.unlink_panels;
                    cell = cell
                        .cursor(Cursor::Pointer)
                        .focusable(false)
                        .preserve_focus_on_press(true)
                        .hover_fill(if is_endpoint {
                            theme.primary.base
                        } else {
                            theme.fill_color_light
                        })
                        .on_press(TxHandler::from_erased(move |_, _| {
                            st_d.update::<DateTimeStoreState>(
                                &sc_d,
                                &k_d,
                                DateTimeStoreState::default,
                                |ds| match mode {
                                    DateTimePickerMode::DateTime => {
                                        let time = ds
                                            .draft_single
                                            .map(|dt| dt.time)
                                            .unwrap_or(default_start_time);
                                        ds.draft_single = Some(DateTimeValue::new(cell_date, time));
                                        if !in_cur_month {
                                            ds.left_month = month_first(cell_date);
                                        }
                                    }
                                    DateTimePickerMode::DateTimeRange => {
                                        if !ds.selecting_range_end {
                                            let t0 = ds
                                                .draft_start
                                                .or(ds.range_value.map(|(sv, _)| sv))
                                                .map(|dt| dt.time)
                                                .unwrap_or(default_start_time);
                                            ds.draft_start = Some(DateTimeValue::new(cell_date, t0));
                                            ds.draft_end = None;
                                            ds.selecting_range_end = true;
                                            ds.hover_date = Some(cell_date);
                                        } else {
                                            let start_dt = ds.draft_start.unwrap_or_else(|| {
                                                DateTimeValue::new(cell_date, default_start_time)
                                            });
                                            let t1 = ds
                                                .draft_end
                                                .or(ds.range_value.map(|(_, ev)| ev))
                                                .map(|dt| dt.time)
                                                .unwrap_or(default_end_time);
                                            let pair = normalize_range(
                                                start_dt,
                                                DateTimeValue::new(cell_date, t1),
                                            );
                                            ds.draft_start = Some(pair.0);
                                            ds.draft_end = Some(pair.1);
                                            ds.selecting_range_end = false;
                                            ds.hover_date = None;
                                        }
                                        if !in_cur_month && (!dual || !unlink) {
                                            ds.left_month = month_first(cell_date);
                                            ds.right_month = ds.left_month.add_months(1);
                                        }
                                    }
                                },
                            );
                        }));

                    if self.mode == DateTimePickerMode::DateTimeRange && st.selecting_range_end {
                        let st_h = store.clone();
                        let sc_h = scope.clone();
                        let k_h = key.clone();
                        cell = cell.on_hover_change_any(move |hovered, tx| {
                            if hovered {
                                let changed = st_h
                                    .get::<DateTimeStoreState>(&sc_h, &k_h)
                                    .is_some_and(|ds| {
                                        ds.selecting_range_end && ds.hover_date != Some(cell_date)
                                    });
                                if changed {
                                    st_h.update::<DateTimeStoreState>(
                                        &sc_h,
                                        &k_h,
                                        DateTimeStoreState::default,
                                        |ds| ds.hover_date = Some(cell_date),
                                    );
                                } else {
                                    tx.live_only();
                                }
                            } else {
                                tx.live_only();
                            }
                        });
                    }
                }
                cell = cell.child(disc);
                cell = self.parts.apply_part(DateTimePickerPart::DayCell, cell, theme);
                row_el = row_el.child(cell);
            }
            grid = grid.child(row_el);
        }

        let grid = self
            .parts
            .apply_part(DateTimePickerPart::CalendarGrid, grid, theme);

        col()
            .key(format!("{key}/panel-{panel_idx}"))
            .grow(1.0)
            .min_w(0.0)
            .padding(14.0)
            .gap(8.0)
            .child(header)
            .child(grid)
    }

    fn build_footer(
        &self,
        st: &DateTimeStoreState,
        eff_value_format: &str,
        default_start_time: TimeValue,
        default_end_time: TimeValue,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();

        let left_btn = match self.mode {
            DateTimePickerMode::DateTime => {
                let st_n = store.clone();
                let sc_n = scope.clone();
                let k_n = key.clone();
                let controlled_open = self.open;
                let on_open = self.on_open_change.clone();
                let on_c = self.on_change.clone();
                let on_fc = self.on_formatted_change.clone();
                let vf = eff_value_format.to_owned();
                let dp_n = dp.clone();
                let now_btn = el()
                    .key(format!("{key}/now-btn"))
                    .role("button")
                    .label(dp.now.clone())
                    .h(24.0)
                    .px(10.0)
                    .center()
                    .radius(theme.border_radius_small)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .preserve_focus_on_press(true)
                    .press_on_return()
                    .hover_fill(theme.fill_color_light)
                    .on_press(TxHandler::from_erased(move |mut s, tx| {
                        let now = DateTimeValue::now();
                        st_n.update::<DateTimeStoreState>(
                            &sc_n,
                            &k_n,
                            DateTimeStoreState::default,
                            |ds| {
                                ds.single_value = Some(now);
                                ds.draft_single = Some(now);
                                ds.left_month = month_first(now.date);
                                ds.active_time_spinner = None;
                                if controlled_open.is_none() {
                                    ds.open = false;
                                }
                            },
                        );
                        emit_single_change(
                            Some(now),
                            &vf,
                            &dp_n,
                            &on_c,
                            &on_fc,
                            s.reborrow(),
                            tx,
                        );
                        if let Some(cb) = &on_open {
                            cb(s.reborrow(), false, tx);
                        }
                    }))
                    .child(
                        text(dp.now.clone())
                            .font(TextStyle::new(12.0, 400.0).lh(20.0))
                            .color(theme.primary.base),
                    );
                self.parts
                    .apply_part(DateTimePickerPart::NowButton, now_btn, theme)
            }
            DateTimePickerMode::DateTimeRange => {
                let st_x = store.clone();
                let sc_x = scope.clone();
                let k_x = key.clone();
                let controlled_open = self.open;
                let on_open = self.on_open_change.clone();
                el().key(format!("{key}/cancel-btn"))
                    .role("button")
                    .label(dp.cancel.clone())
                    .h(24.0)
                    .px(10.0)
                    .center()
                    .radius(theme.border_radius_small)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .preserve_focus_on_press(true)
                    .press_on_return()
                    .hover_fill(theme.fill_color_light)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        st_x.update::<DateTimeStoreState>(
                            &sc_x,
                            &k_x,
                            DateTimeStoreState::default,
                            |ds| {
                                if controlled_open.is_none() {
                                    ds.open = false;
                                }
                                ds.draft_start = ds.range_value.map(|(sv, _)| sv);
                                ds.draft_end = ds.range_value.map(|(_, ev)| ev);
                                ds.selecting_range_end = false;
                                ds.hover_date = None;
                                ds.active_time_spinner = None;
                            },
                        );
                        if let Some(cb) = &on_open {
                            cb(s, false, tx);
                        }
                    }))
                    .child(
                        text(dp.cancel.clone())
                            .font(TextStyle::new(12.0, 400.0).lh(20.0))
                            .color(theme.text_color_regular),
                    )
            }
        };

        let confirm_disabled = match self.mode {
            DateTimePickerMode::DateTime => st
                .draft_single
                .is_some_and(|dt| self.disabled_date.as_ref().is_some_and(|p| p(dt.date))),
            DateTimePickerMode::DateTimeRange => st.draft_start.is_none() || st.draft_end.is_none(),
        };

        let mut ok_btn = el()
            .key(format!("{key}/confirm-btn"))
            .role("button")
            .label(dp.confirm.clone())
            .h(24.0)
            .px(16.0)
            .center()
            .radius(theme.border_radius_small)
            .border(
                1.0,
                if confirm_disabled {
                    theme.border_color_lighter
                } else {
                    theme.border_color
                },
            )
            .fill(theme.bg_color_overlay);

        if confirm_disabled {
            ok_btn = ok_btn
                .cursor(Cursor::NotAllowed)
                .aria_disabled(true)
                .child(
                    text(dp.confirm.clone())
                        .font(TextStyle::new(12.0, 400.0).lh(20.0))
                        .color(theme.text_color_placeholder),
                );
        } else {
            let st_ok = store.clone();
            let sc_ok = scope.clone();
            let k_ok = key.clone();
            let mode = self.mode;
            let controlled_open = self.open;
            let on_open = self.on_open_change.clone();
            let on_c = self.on_change.clone();
            let on_rc = self.on_range_change.clone();
            let on_fc = self.on_formatted_change.clone();
            let on_rfc = self.on_range_formatted_change.clone();
            let vf = eff_value_format.to_owned();
            let dp_ok = dp.clone();

            ok_btn = ok_btn
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .preserve_focus_on_press(true)
                .press_on_return()
                .hover_fill(theme.primary.light_9)
                .hover_border(theme.primary.light_5)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    match mode {
                        DateTimePickerMode::DateTime => {
                            let mut committed = None;
                            st_ok.update::<DateTimeStoreState>(
                                &sc_ok,
                                &k_ok,
                                DateTimeStoreState::default,
                                |ds| {
                                    let val = ds.draft_single.unwrap_or_else(|| {
                                        DateTimeValue::new(
                                            CalendarDate::today(),
                                            default_start_time,
                                        )
                                    });
                                    ds.single_value = Some(val);
                                    ds.draft_single = Some(val);
                                    ds.active_time_spinner = None;
                                    if controlled_open.is_none() {
                                        ds.open = false;
                                    }
                                    committed = Some(val);
                                },
                            );
                            emit_single_change(
                                committed,
                                &vf,
                                &dp_ok,
                                &on_c,
                                &on_fc,
                                s.reborrow(),
                                tx,
                            );
                        }
                        DateTimePickerMode::DateTimeRange => {
                            let mut committed = None;
                            st_ok.update::<DateTimeStoreState>(
                                &sc_ok,
                                &k_ok,
                                DateTimeStoreState::default,
                                |ds| {
                                    if let (Some(a), Some(b)) = (ds.draft_start, ds.draft_end) {
                                        let pair = normalize_range(
                                            a,
                                            b.with_time(
                                                if b.time == TimeValue::default()
                                                    && ds.range_value.is_none()
                                                {
                                                    default_end_time
                                                } else {
                                                    b.time
                                                },
                                            ),
                                        );
                                        ds.range_value = Some(pair);
                                        ds.draft_start = Some(pair.0);
                                        ds.draft_end = Some(pair.1);
                                        ds.selecting_range_end = false;
                                        ds.hover_date = None;
                                        ds.active_time_spinner = None;
                                        if controlled_open.is_none() {
                                            ds.open = false;
                                        }
                                        committed = Some(pair);
                                    }
                                },
                            );
                            if committed.is_some() {
                                emit_range_change(
                                    committed,
                                    &vf,
                                    &dp_ok,
                                    &on_rc,
                                    &on_rfc,
                                    s.reborrow(),
                                    tx,
                                );
                            }
                        }
                    }
                    if let Some(cb) = &on_open {
                        cb(s.reborrow(), false, tx);
                    }
                }))
                .child(
                    text(dp.confirm.clone())
                        .font(TextStyle::new(12.0, 400.0).lh(20.0))
                        .color(theme.text_color_primary),
                );
        }
        let ok_btn = self
            .parts
            .apply_part(DateTimePickerPart::ConfirmButton, ok_btn, theme);

        let footer = row()
            .key(format!("{key}/footer"))
            .w_full()
            .px(12.0)
            .py(6.0)
            .gap(8.0)
            .center_y()
            .justify_between()
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
            .child(left_btn)
            .child(ok_btn);
        self.parts
            .apply_part(DateTimePickerPart::Footer, footer, theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn has_text<S: 'static>(h: &RuneTestHarness<S>, target: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(target))
    }

    #[test]
    fn format_and_parse_dayjs_patterns_and_timestamps() {
        let en = ElLocale::en_us().datepicker;
        let zh = ElLocale::zh_cn().datepicker;
        let dt = DateTimeValue::from_parts(2026, 12, 12, 15, 5, 9);

        assert_eq!(format_datetime(dt, "YYYY/MM/DD HH:mm:ss", &en), "2026/12/12 15:05:09");
        assert_eq!(format_datetime(dt, "YYYY/MM/DD hh:mm:ss", &en), "2026/12/12 03:05:09");
        assert_eq!(format_datetime(dt, "YYYY-MM-DD h:m:s a", &en), "2026-12-12 3:5:9 pm");
        assert_eq!(format_datetime(dt, "MMM DD, YYYY", &en), "Dec 12, 2026");
        assert_eq!(format_datetime(dt, "YYYY/MM/DD ddd", &en), "2026/12/12 Sat");
        assert_eq!(format_datetime(dt, "A hh:mm:ss", &en), "PM 03:05:09");
        assert_eq!(format_datetime(dt, "YYYY/MM/DD ddd", &zh), "2026/12/12 六");

        let ms = format_datetime(dt, "x", &en);
        assert_eq!(parse_datetime(&ms, "x", &en), Some(dt));
        let secs = format_datetime(dt, "X", &en);
        assert_eq!(parse_datetime(&secs, "X", &en), Some(dt));

        assert_eq!(parse_datetime("2026-12-12 3:5:9 pm", "YYYY-MM-DD h:m:s a", &en), Some(dt));
        assert_eq!(parse_datetime("Dec 12, 2026", "MMM DD, YYYY", &en), Some(DateTimeValue::from_parts(2026, 12, 12, 0, 0, 0)));
        assert_eq!(parse_datetime("2026/12/12 Sat", "YYYY/MM/DD ddd", &en), Some(DateTimeValue::from_parts(2026, 12, 12, 0, 0, 0)));
        assert_eq!(parse_datetime("PM 03:05:09", "A hh:mm:ss", &en), None);
        assert!(!time_format_has_seconds("HH:mm"));
        assert!(time_format_has_seconds("A hh:mm:ss"));
        assert!(time_format_is_12h("A hh:mm:ss"));
    }

    #[test]
    fn date_time_edit_now_and_confirm() {
        #[derive(Default)]
        struct State {
            last: Option<DateTimeValue>,
            formatted: String,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_s, cx| {
                col().w_full().padding(20.0).child(
                    DateTimePicker::new("dt-single")
                        .default_value(DateTimeValue::from_parts(2026, 12, 10, 9, 30, 0))
                        .value_format("YYYY-MM-DD h:m:s a")
                        .on_change(|st: &mut State, v| st.last = v)
                        .on_formatted_change(|st: &mut State, v| st.formatted = v.to_owned())
                        .build(cx),
                )
            },
            (960.0, 640.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);

        // Open popup, pick day 15, open time spinner (auto-scrolls to 09:30:00), adjust to 10:31, confirm.
        h.click_key("dt-single/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "dt-single/popup"));

        h.click_key("dt-single/p0/day-2026-12-15");
        h.click_key("dt-single/time-hdr-0");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "dt-single/time-spinner"));
        h.click_key("dt-single/sp-0-h-10");
        h.click_key("dt-single/sp-0-m-31");
        h.click_key("dt-single/spinner-done");
        assert!(!has_live_key(&h, "dt-single/time-spinner"));

        h.click_key("dt-single/confirm-btn");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(!has_live_key(&h, "dt-single/popup"));
        assert_eq!(
            h.state().last,
            Some(DateTimeValue::from_parts(2026, 12, 15, 10, 31, 0))
        );
        assert_eq!(h.state().formatted, "2026-12-15 10:31:0 am");

        // Reopen and click Now button to set current local time and close.
        h.click_key("dt-single/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        h.click_key("dt-single/now-btn");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(!has_live_key(&h, "dt-single/popup"));
        assert!(h.state().last.is_some());
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn range_selection_single_panel_and_unlink_panels() {
        #[derive(Default)]
        struct State {
            range: Option<DateTimeRange>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_s, cx| {
                col().w_full().padding(20.0).gap(16.0)
                    .child(
                        DateTimePicker::range("dt-rng")
                            .default_range_value(
                                DateTimeValue::from_parts(2026, 11, 10, 10, 0, 0),
                                DateTimeValue::from_parts(2026, 12, 11, 18, 0, 0),
                            )
                            .unlink_panels(true)
                            .on_range_change(|st: &mut State, r| st.range = r)
                            .build(cx),
                    )
                    .child(
                        DateTimePicker::range("dt-rng-single")
                            .single_panel(true)
                            .default_range_value(
                                DateTimeValue::from_parts(2026, 12, 5, 12, 0, 0),
                                DateTimeValue::from_parts(2026, 12, 8, 8, 0, 0),
                            )
                            .build(cx),
                    )
            },
            (1024.0, 720.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);

        // Dual-panel unlink test
        h.click_key("dt-rng/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "dt-rng/panel-0"));
        assert!(has_live_key(&h, "dt-rng/panel-1"));
        h.click_key("dt-rng/p1/next-month");
        assert!(has_text(&h, "November 2026"));
        assert!(has_text(&h, "January 2027"));

        // Pick new range (2026-11-12 -> 2026-11-20) and confirm.
        h.click_key("dt-rng/p0/day-2026-11-12");
        h.click_key("dt-rng/p0/day-2026-11-20");
        h.click_key("dt-rng/confirm-btn");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(
            h.state().range,
            Some((
                DateTimeValue::from_parts(2026, 11, 12, 10, 0, 0),
                DateTimeValue::from_parts(2026, 11, 20, 18, 0, 0),
            ))
        );

        // Single-panel range only renders panel-0.
        h.click_key("dt-rng-single/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "dt-rng-single/panel-0"));
        assert!(!has_live_key(&h, "dt-rng-single/panel-1"));
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn clearable_resets_value_and_fires_callback() {
        #[derive(Default)]
        struct State {
            clears: usize,
            last: Option<DateTimeValue>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_s, cx| {
                col().w_full().padding(20.0).child(
                    DateTimePicker::new("dt-clr")
                        .clearable(true)
                        .default_value(DateTimeValue::from_parts(2026, 12, 1, 8, 0, 0))
                        .on_change(|st: &mut State, v| st.last = v)
                        .on_clear(|st: &mut State| st.clears += 1)
                        .build(cx),
                )
            },
            (640.0, 480.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);

        assert!(has_live_key(&h, "dt-clr/clear"));
        h.click_key("dt-clr/clear");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().clears, 1);
        assert_eq!(h.state().last, None);
        assert!(!has_live_key(&h, "dt-clr/clear"));
        assert!(!has_live_key(&h, "dt-clr/popup"));
    }

    #[test]
    fn escape_closes_popup_and_returns_focus_to_trigger() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(20.0).child(
                    DateTimePicker::new("dt-esc")
                        .default_value(DateTimeValue::from_parts(2026, 12, 1, 12, 0, 0))
                        .build(cx),
                )
            },
            (640.0, 480.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);

        h.click_key("dt-esc/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "dt-esc/popup"));

        h.press_key(Key::Escape);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(!has_live_key(&h, "dt-esc/popup"));
        h.assert_focus_returned("dt-esc/trigger");
    }

    #[test]
    fn locale_header_weekday_order_and_footer_buttons() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(20.0).child(
                    DateTimePicker::new("dt-loc")
                        .default_value(DateTimeValue::from_parts(2026, 9, 1, 12, 0, 0))
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        h.set_motion(false);
        h.pump_frames(2, 1.0 / 60.0);

        // en-US: month before year, Sun first, Now / OK
        h.click_key("dt-loc/trigger");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_text(&h, "September 2026"));
        assert!(has_text(&h, "Sun"));
        assert!(has_text(&h, "Now"));
        assert!(has_text(&h, "OK"));

        // zh-CN: year before month, 一 first, 此刻 / 确定
        h.set_locale(ElLocale::zh_cn());
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_text(&h, "2026年 9 月"));
        assert!(has_text(&h, "一"));
        assert!(has_text(&h, "此刻"));
        assert!(has_text(&h, "确定"));
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn zero_fps_idle_closed_and_open() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(20.0).child(
                    DateTimePicker::new("dt-idle")
                        .default_value(DateTimeValue::from_parts(2026, 12, 1, 12, 0, 0))
                        .build(cx),
                )
            },
            (800.0, 600.0),
        );
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(h.next_wake().is_none(), "closed picker must be 0-FPS idle");

        h.click_key("dt-idle/trigger");
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(has_live_key(&h, "dt-idle/popup"));
        assert!(h.next_wake().is_none(), "settled open picker must be 0-FPS idle");
        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }
}
