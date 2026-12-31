//! Element Plus `2.14.10` `TimePicker` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/time-picker/` and
//! `.ref/element-plus/packages/theme-chalk/src/{time-picker,date-picker/picker,date-picker/picker-panel,date-picker/time-spinner,date-picker/time-picker,date-picker/time-range-picker}.scss`.
//!
//! Built strictly on `ep_primitives::primitives::{FieldChrome, FieldClearButton, PopperFrame,
//! PopupDismiss, MenuRow, MenuRowPalette, OverlayScrollbar, IconSource, PartModifiers}` and
//! `ep_tokens::calendar::TimeValue` with zero `thread_local!` caches and 0-FPS idle settle.

use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, HasPopup, Key, KeyHandler, Live, ScrollPos, ScrollSpec,
    Spring, StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_UP, CLOCK, ElIcon};
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, MenuRow, MenuRowPalette, OverlayScrollBarInsets,
    OverlayScrollBarStyle, PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode,
    ScrollBarConfig, ScrollBarVisibility, build_overlay_scrollbar_track,
    get_or_init_overlay_scrollbar_handles,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::calendar::TimeValue;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// Default single `TimePicker` trigger width (`--el-date-editor-width`).
pub const TIME_PICKER_WIDTH: f32 = 220.0;
/// Default range `TimePicker` trigger width (`--el-date-editor-daterange-width`).
pub const TIME_PICKER_RANGE_WIDTH: f32 = 350.0;
/// Default single time panel width (`.el-time-panel`).
pub const TIME_PANEL_WIDTH: f32 = 180.0;
/// Default range time panel width (`.el-time-range-picker`).
pub const TIME_RANGE_PANEL_WIDTH: f32 = 354.0;
/// Maximum spinner column height (`.el-time-spinner__wrapper`).
pub const TIME_SPINNER_MAX_HEIGHT: f32 = 192.0;
/// Individual spinner item row height (`.el-time-spinner__item`).
pub const TIME_SPINNER_ITEM_HEIGHT: f32 = 32.0;
/// Top and bottom spacer height centering items `0` and `23`/`59` (`.el-time-spinner__list::before/::after`).
pub const TIME_SPINNER_PAD_Y: f32 = 80.0;
/// Footer bar height (`.el-time-panel__footer`).
pub const TIME_PANEL_FOOTER_HEIGHT: f32 = 36.0;
/// Default Element Plus time display format.
pub const DEFAULT_TIME_FORMAT: &str = "HH:mm:ss";
/// Default separator between start and end times in range mode (`props.ts`).
pub const DEFAULT_RANGE_SEPARATOR: &str = "-";
/// Default vertical gap between trigger and popper card in logical points.
const TIME_POPUP_GAP: f32 = 6.0;
/// Spinner font size matching `.el-time-spinner__item`.
const TIME_SPINNER_FONT_SIZE: f32 = 12.0;
/// Arrow control button height matching `.el-time-spinner__arrow`.
const TIME_ARROW_BTN_HEIGHT: f32 = 30.0;
/// Arrow control button inset from column top/bottom matching `time-spinner.scss`.
const TIME_ARROW_BTN_INSET: f32 = 10.0;

/// Callback invoked when a single `TimePicker` value commits or clears.
pub type TimeChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<TimeValue>, &mut Tx)>;
/// Callback invoked when a range `TimePicker` value commits or clears.
pub type TimeRangeChangeFn =
    Rc<dyn Fn(StateAccess<'_>, Option<(TimeValue, TimeValue)>, &mut Tx)>;
/// Callback invoked when the time picker dropdown opens or closes.
pub type TimeOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Callback returning disabled hours (`0..=23`) for `role`.
pub type DisabledHoursFn = Rc<dyn Fn(TimePickerRole) -> Vec<u8>>;
/// Callback returning disabled minutes (`0..=59`) for `(hour, role)`.
pub type DisabledMinutesFn = Rc<dyn Fn(u8, TimePickerRole) -> Vec<u8>>;
/// Callback returning disabled seconds (`0..=59`) for `(hour, minute, role)`.
pub type DisabledSecondsFn = Rc<dyn Fn(u8, u8, TimePickerRole) -> Vec<u8>>;

/// Which endpoint of a `TimePicker` is being queried for disabled slots or edited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimePickerRole {
    #[default]
    Start,
    End,
}

impl TimePickerRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Semantic sub-parts of [`TimePicker`] customizable via [`PartModifiers<TimePickerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimePickerPart {
    Root,
    Trigger,
    Prefix,
    Display,
    Separator,
    ClearButton,
    Popup,
    Header,
    Spinner,
    SpinnerItem,
    Footer,
    CancelButton,
    ConfirmButton,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum TimeUnit {
    #[default]
    Hours,
    Minutes,
    Seconds,
}

impl TimeUnit {
    fn as_str(self) -> &'static str {
        match self {
            Self::Hours => "hours",
            Self::Minutes => "minutes",
            Self::Seconds => "seconds",
        }
    }

    fn count(self) -> u8 {
        match self {
            Self::Hours => 24,
            Self::Minutes | Self::Seconds => 60,
        }
    }

    fn value_of(self, tv: TimeValue) -> u8 {
        match self {
            Self::Hours => tv.hour,
            Self::Minutes => tv.minute,
            Self::Seconds => tv.second,
        }
    }

    fn with_value(self, tv: TimeValue, val: u8) -> TimeValue {
        match self {
            Self::Hours => TimeValue::new(val % 24, tv.minute, tv.second),
            Self::Minutes => TimeValue::new(tv.hour, val % 60, tv.second),
            Self::Seconds => TimeValue::new(tv.hour, tv.minute, val % 60),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FormatMeta {
    show_seconds: bool,
    am_pm_mode: Option<char>,
}

impl FormatMeta {
    fn parse(format: &str) -> Self {
        let mut show_seconds = false;
        let mut am_pm_mode = None;
        let bytes = format.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'['
                && let Some(end_rel) = format[i + 1..].find(']')
            {
                i += end_rel + 2;
                continue;
            }
            match bytes[i] {
                b's' => show_seconds = true,
                b'A' if am_pm_mode.is_none() => am_pm_mode = Some('A'),
                b'a' if am_pm_mode.is_none() => am_pm_mode = Some('a'),
                _ => {}
            }
            i += 1;
        }
        Self {
            show_seconds,
            am_pm_mode,
        }
    }
}

/// Formats a [`TimeValue`] using dayjs-compatible time tokens (`HH`, `H`, `hh`, `h`, `mm`, `m`,
/// `ss`, `s`, `A`, `a`, and bracketed escapes like `[at]`).
pub fn format_time_value(tv: TimeValue, format: &str) -> String {
    let mut out = String::with_capacity(format.len() + 4);
    let bytes = format.as_bytes();
    let pm = tv.hour >= 12;
    let h12 = match tv.hour % 12 {
        0 => 12,
        h => h,
    };
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'['
            && let Some(end_rel) = format[i + 1..].find(']')
        {
            out.push_str(&format[i + 1..i + 1 + end_rel]);
            i += end_rel + 2;
            continue;
        }
        let rest = &format[i..];
        if rest.starts_with("HH") {
            out.push_str(&format!("{:02}", tv.hour));
            i += 2;
        } else if rest.starts_with('H') {
            out.push_str(&tv.hour.to_string());
            i += 1;
        } else if rest.starts_with("hh") {
            out.push_str(&format!("{h12:02}"));
            i += 2;
        } else if rest.starts_with('h') {
            out.push_str(&h12.to_string());
            i += 1;
        } else if rest.starts_with("mm") {
            out.push_str(&format!("{:02}", tv.minute));
            i += 2;
        } else if rest.starts_with('m') {
            out.push_str(&tv.minute.to_string());
            i += 1;
        } else if rest.starts_with("ss") {
            out.push_str(&format!("{:02}", tv.second));
            i += 2;
        } else if rest.starts_with('s') {
            out.push_str(&tv.second.to_string());
            i += 1;
        } else if rest.starts_with('A') {
            out.push_str(if pm { "PM" } else { "AM" });
            i += 1;
        } else if rest.starts_with('a') {
            out.push_str(if pm { "pm" } else { "am" });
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

/// Parses a formatted wall-clock time string matching `format` (`HH`, `H`, `hh`, `h`, `mm`, `m`,
/// `ss`, `s`, `A`, `a`, and bracketed literal escapes).
pub fn parse_time_value(input: &str, format: &str) -> Option<TimeValue> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut hour_24: Option<u8> = None;
    let mut hour_12: Option<u8> = None;
    let mut minute: u8 = 0;
    let mut second: u8 = 0;
    let mut is_pm: Option<bool> = None;
    let mut pi = 0;
    let mut si = 0;
    let pbytes = format.as_bytes();
    while pi < pbytes.len() {
        if pbytes[pi] == b'['
            && let Some(end_rel) = format[pi + 1..].find(']')
        {
            let lit = &format[pi + 1..pi + 1 + end_rel];
            if !trimmed[si..].starts_with(lit) {
                return None;
            }
            pi += end_rel + 2;
            si += lit.len();
            continue;
        }
        let prest = &format[pi..];
        let srest = &trimmed[si..];
        if prest.starts_with("HH") {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 23 {
                return None;
            }
            hour_24 = Some(v);
            pi += 2;
            si += n;
        } else if prest.starts_with('H') {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 23 {
                return None;
            }
            hour_24 = Some(v);
            pi += 1;
            si += n;
        } else if prest.starts_with("hh") {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            hour_12 = Some(v);
            pi += 2;
            si += n;
        } else if prest.starts_with('h') {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if !(1..=12).contains(&v) {
                return None;
            }
            hour_12 = Some(v);
            pi += 1;
            si += n;
        } else if prest.starts_with("mm") {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 59 {
                return None;
            }
            minute = v;
            pi += 2;
            si += n;
        } else if prest.starts_with('m') {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 59 {
                return None;
            }
            minute = v;
            pi += 1;
            si += n;
        } else if prest.starts_with("ss") {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 59 {
                return None;
            }
            second = v;
            pi += 2;
            si += n;
        } else if prest.starts_with('s') {
            let (v, n) = take_u8_digits(srest, 1, 2)?;
            if v > 59 {
                return None;
            }
            second = v;
            pi += 1;
            si += n;
        } else if prest.starts_with('A') || prest.starts_with('a') {
            if srest.len() < 2 {
                return None;
            }
            let tok = &srest[..2];
            if tok.eq_ignore_ascii_case("AM") {
                is_pm = Some(false);
            } else if tok.eq_ignore_ascii_case("PM") {
                is_pm = Some(true);
            } else {
                return None;
            }
            pi += 1;
            si += 2;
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
    let hour = match (hour_24, hour_12) {
        (Some(h), _) => h,
        (None, Some(h12)) => {
            let pm = is_pm.unwrap_or(false);
            match (h12, pm) {
                (12, false) => 0,
                (12, true) => 12,
                (h, true) => h + 12,
                (h, false) => h,
            }
        }
        (None, None) => return None,
    };
    Some(TimeValue::new(hour, minute, second))
}

fn take_u8_digits(s: &str, min_n: usize, max_n: usize) -> Option<(u8, usize)> {
    let mut len = 0;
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
    let val = s[..len].parse::<u8>().ok()?;
    Some((val, len))
}

#[derive(Clone)]
struct TimeConstraints {
    disabled_hours: Option<DisabledHoursFn>,
    disabled_minutes: Option<DisabledMinutesFn>,
    disabled_seconds: Option<DisabledSecondsFn>,
}

impl TimeConstraints {
    fn hour_disabled_mask(&self, role: TimePickerRole, compare: Option<TimeValue>) -> [bool; 24] {
        let mut mask = [false; 24];
        if let Some(cb) = &self.disabled_hours {
            for h in cb(role) {
                if let Some(slot) = mask.get_mut(h as usize) {
                    *slot = true;
                }
            }
        }
        if let Some(cmp) = compare {
            match role {
                TimePickerRole::Start => {
                    for slot in &mut mask[(cmp.hour as usize + 1).min(24)..] {
                        *slot = true;
                    }
                }
                TimePickerRole::End => {
                    for slot in &mut mask[..(cmp.hour as usize).min(24)] {
                        *slot = true;
                    }
                }
            }
        }
        mask
    }

    fn minute_disabled_mask(
        &self,
        hour: u8,
        role: TimePickerRole,
        compare: Option<TimeValue>,
    ) -> [bool; 60] {
        let mut mask = [false; 60];
        if let Some(cb) = &self.disabled_minutes {
            for m in cb(hour, role) {
                if let Some(slot) = mask.get_mut(m as usize) {
                    *slot = true;
                }
            }
        }
        if let Some(cmp) = compare
            && hour == cmp.hour
        {
            match role {
                TimePickerRole::Start => {
                    for slot in &mut mask[(cmp.minute as usize + 1).min(60)..] {
                        *slot = true;
                    }
                }
                TimePickerRole::End => {
                    for slot in &mut mask[..(cmp.minute as usize).min(60)] {
                        *slot = true;
                    }
                }
            }
        }
        mask
    }

    fn second_disabled_mask(
        &self,
        hour: u8,
        minute: u8,
        role: TimePickerRole,
        compare: Option<TimeValue>,
    ) -> [bool; 60] {
        let mut mask = [false; 60];
        if let Some(cb) = &self.disabled_seconds {
            for s in cb(hour, minute, role) {
                if let Some(slot) = mask.get_mut(s as usize) {
                    *slot = true;
                }
            }
        }
        if let Some(cmp) = compare
            && hour == cmp.hour
            && minute == cmp.minute
        {
            match role {
                TimePickerRole::Start => {
                    for slot in &mut mask[(cmp.second as usize + 1).min(60)..] {
                        *slot = true;
                    }
                }
                TimePickerRole::End => {
                    for slot in &mut mask[..(cmp.second as usize).min(60)] {
                        *slot = true;
                    }
                }
            }
        }
        mask
    }

    fn unit_disabled_slice(
        &self,
        unit: TimeUnit,
        tv: TimeValue,
        role: TimePickerRole,
        compare: Option<TimeValue>,
    ) -> Vec<bool> {
        match unit {
            TimeUnit::Hours => self.hour_disabled_mask(role, compare).to_vec(),
            TimeUnit::Minutes => self.minute_disabled_mask(tv.hour, role, compare).to_vec(),
            TimeUnit::Seconds => self
                .second_disabled_mask(tv.hour, tv.minute, role, compare)
                .to_vec(),
        }
    }

    fn clamp_available(
        &self,
        mut tv: TimeValue,
        role: TimePickerRole,
        pick_first: bool,
        compare: Option<TimeValue>,
    ) -> TimeValue {
        let h_mask = self.hour_disabled_mask(role, compare);
        if h_mask[tv.hour as usize]
            && let Some(h) = pick_available(&h_mask, pick_first)
        {
            tv.hour = h;
        }
        let m_mask = self.minute_disabled_mask(tv.hour, role, compare);
        if m_mask[tv.minute as usize]
            && let Some(m) = pick_available(&m_mask, pick_first)
        {
            tv.minute = m;
        }
        let s_mask = self.second_disabled_mask(tv.hour, tv.minute, role, compare);
        if s_mask[tv.second as usize]
            && let Some(s) = pick_available(&s_mask, pick_first)
        {
            tv.second = s;
        }
        tv
    }
}

fn pick_available(mask: &[bool], pick_first: bool) -> Option<u8> {
    if pick_first {
        mask.iter().position(|&d| !d).map(|i| i as u8)
    } else {
        mask.iter().rposition(|&d| !d).map(|i| i as u8)
    }
}

fn find_next_enabled(mask: &[bool], now: u8, step: i32) -> u8 {
    let total = mask.len() as i32;
    if total == 0 {
        return now;
    }
    let start = (now as i32).rem_euclid(total);
    let mut next = (start + step).rem_euclid(total);
    while mask[next as usize] && next != start {
        next = (next + step).rem_euclid(total);
    }
    next as u8
}

fn build_arrow_list(value: u8, max_val: u8) -> [Option<u8>; 3] {
    [
        value.checked_sub(1),
        Some(value),
        (value < max_val).then(|| value + 1),
    ]
}

fn format_spinner_item(unit: TimeUnit, val: u8, am_pm_mode: Option<char>) -> String {
    if unit == TimeUnit::Hours
        && let Some(mode) = am_pm_mode
    {
        let h12 = match val % 12 {
            0 => 12,
            h => h,
        };
        let suffix = match (val < 12, mode) {
            (true, 'A') => " AM",
            (false, 'A') => " PM",
            (true, _) => " am",
            (false, _) => " pm",
        };
        format!("{h12:02}{suffix}")
    } else {
        format!("{val:02}")
    }
}

#[derive(Clone, Debug, Default)]
struct TimePickerState {
    open: bool,
    single_initialized: bool,
    committed_single: Option<TimeValue>,
    range_initialized: bool,
    committed_range: Option<(TimeValue, TimeValue)>,
    old_single: Option<TimeValue>,
    old_range: Option<(TimeValue, TimeValue)>,
    draft_single: Option<TimeValue>,
    draft_range: Option<(TimeValue, TimeValue)>,
    active_unit: (TimePickerRole, TimeUnit),
    hovered_slot: Option<(TimePickerRole, TimeUnit, u8)>,
}

#[derive(Clone, Copy, Debug, Default)]
struct TimePickerHoverState(bool);

#[derive(Clone)]
struct TriggerRectLive(Live<[f32; 4]>);

impl Default for TriggerRectLive {
    fn default() -> Self {
        Self(Live::new([0.0; 4]))
    }
}

#[derive(Clone, Default)]
struct PendingScrollSync(Rc<Cell<Option<f32>>>);

/// Element Plus `2.14.10` `TimePicker` widget supporting single and range time selection,
/// scrollable columns or `arrow_control` step buttons, disabled time callbacks, lazy locale
/// copy, `FieldChrome`, `FieldClearButton`, `PopperFrame`, `OverlayScrollbar`, and tabular numerals.
pub struct TimePicker {
    key: String,
    is_range: bool,
    arrow_control: bool,
    format: String,
    value: Option<Option<TimeValue>>,
    default_value: Option<TimeValue>,
    range_value: Option<Option<(TimeValue, TimeValue)>>,
    default_range_value: Option<(TimeValue, TimeValue)>,
    open: Option<bool>,
    placeholder: Option<String>,
    start_placeholder: Option<String>,
    end_placeholder: Option<String>,
    range_separator: Option<String>,
    clearable: bool,
    disabled: bool,
    readonly: bool,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    width: Option<f32>,
    placement: Placement,
    show_arrow: bool,
    prefix_icon: Option<IconSource>,
    disabled_hours: Option<DisabledHoursFn>,
    disabled_minutes: Option<DisabledMinutesFn>,
    disabled_seconds: Option<DisabledSecondsFn>,
    on_change: Option<TimeChangeFn>,
    on_range_change: Option<TimeRangeChangeFn>,
    on_open_change: Option<TimeOpenChangeFn>,
    on_clear: Option<TxHandler>,
    parts: PartModifiers<TimePickerPart>,
}

impl TimePicker {
    /// Creates a new `TimePicker` keyed at `key` (scoped via [`UiCtx::scope`] in [`WidgetStore`]).
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            is_range: false,
            arrow_control: false,
            format: DEFAULT_TIME_FORMAT.to_owned(),
            value: None,
            default_value: None,
            range_value: None,
            default_range_value: None,
            open: None,
            placeholder: None,
            start_placeholder: None,
            end_placeholder: None,
            range_separator: None,
            clearable: true,
            disabled: false,
            readonly: false,
            size: None,
            variant: Variant::Outlined,
            status: None,
            width: None,
            placement: Placement::BottomStart,
            show_arrow: false,
            prefix_icon: None,
            disabled_hours: None,
            disabled_minutes: None,
            disabled_seconds: None,
            on_change: None,
            on_range_change: None,
            on_open_change: None,
            on_clear: None,
            parts: PartModifiers::new(),
        }
    }

    /// Enables dual start/end range selection mode (`is-range`).
    pub fn is_range(mut self, is_range: bool) -> Self {
        self.is_range = is_range;
        self
    }

    /// Switches spinner columns from scrollable lists to up/down step arrow controls.
    pub fn arrow_control(mut self, arrow_control: bool) -> Self {
        self.arrow_control = arrow_control;
        self
    }

    /// Sets the dayjs-compatible display format (default `"HH:mm:ss"`).
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = format.into();
        self
    }

    /// Sets the controlled single time value (`Some(None)` explicitly represents empty).
    pub fn value(mut self, value: Option<TimeValue>) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets the initial uncontrolled single time value (or default panel value when empty).
    pub fn default_value(mut self, value: TimeValue) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Sets the controlled range time value (`Some(None)` explicitly represents empty).
    pub fn range_value(mut self, value: Option<(TimeValue, TimeValue)>) -> Self {
        self.range_value = Some(value);
        self
    }

    /// Sets the initial uncontrolled range time value (or default panel value when empty).
    pub fn default_range_value(mut self, value: (TimeValue, TimeValue)) -> Self {
        self.default_range_value = Some(value);
        self
    }

    /// Controls popup open state externally.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Custom placeholder in single mode (defaults lazily to `cx.locale().datepicker.select_time`).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Custom start placeholder in range mode (defaults lazily to `cx.locale().datepicker.start_time`).
    pub fn start_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.start_placeholder = Some(placeholder.into());
        self
    }

    /// Custom end placeholder in range mode (defaults lazily to `cx.locale().datepicker.end_time`).
    pub fn end_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.end_placeholder = Some(placeholder.into());
        self
    }

    /// Custom separator between start and end values in range mode (default `"-"`).
    pub fn range_separator(mut self, sep: impl Into<String>) -> Self {
        self.range_separator = Some(sep.into());
        self
    }

    /// Shows or hides [`FieldClearButton`] when a value is set (default `true`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables trigger and popup interactions with disabled surface tokens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Prevents opening the picker popup or clearing the value while keeping enabled styling.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Sets control size (`Large` 40px / `Default` 32px / `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the [`FieldChrome`] surface variant (default `Variant::Outlined`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets optional validation status tinting on the trigger shell.
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Overrides trigger width in logical points (defaults to `220.0` single / `350.0` range).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Sets popper placement relative to the trigger (default `Placement::BottomStart`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Enables or disables the S-curve popper pointer arrow (default `false`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Overrides the leading clock icon inside the trigger.
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix_icon = Some(icon.into());
        self
    }

    /// Sets disabled hours callback receiving [`TimePickerRole`].
    pub fn disabled_hours(mut self, f: impl Fn(TimePickerRole) -> Vec<u8> + 'static) -> Self {
        self.disabled_hours = Some(Rc::new(f));
        self
    }

    /// Sets disabled minutes callback receiving `(hour, role)`.
    pub fn disabled_minutes(
        mut self,
        f: impl Fn(u8, TimePickerRole) -> Vec<u8> + 'static,
    ) -> Self {
        self.disabled_minutes = Some(Rc::new(f));
        self
    }

    /// Sets disabled seconds callback receiving `(hour, minute, role)`.
    pub fn disabled_seconds(
        mut self,
        f: impl Fn(u8, u8, TimePickerRole) -> Vec<u8> + 'static,
    ) -> Self {
        self.disabled_seconds = Some(Rc::new(f));
        self
    }

    /// Registers a state-erased single-value commit/clear callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(Option<TimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Registers a state-aware single-value commit/clear callback.
    pub fn on_change_handler(
        mut self,
        f: impl Fn(StateAccess<'_>, Option<TimeValue>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers a state-erased range-value commit/clear callback.
    pub fn on_range_change_any(
        mut self,
        f: impl Fn(Option<(TimeValue, TimeValue)>, &mut Tx) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Registers a state-aware range-value commit/clear callback.
    pub fn on_range_change_handler(
        mut self,
        f: impl Fn(StateAccess<'_>, Option<(TimeValue, TimeValue)>, &mut Tx) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(f));
        self
    }

    /// Registers a state-erased popup open/close callback.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Registers a clear button callback invoked alongside clearing the value.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |_, tx| f(tx)));
        self
    }

    /// Registers a semantic sub-part modifier hook.
    pub fn part(
        mut self,
        part: TimePickerPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Merges a [`PartModifiers<TimePickerPart>`] bundle into this builder.
    pub fn parts(mut self, mods: PartModifiers<TimePickerPart>) -> Self {
        self.parts.extend_from(mods);
        self
    }

    /// Builds the `TimePicker` trigger and emits its floating popup panel into `cx.push_popup`
    /// when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let effective_size = self.size.unwrap_or(theme.component_size);
        let fmt_meta = FormatMeta::parse(&self.format);
        let constraints = TimeConstraints {
            disabled_hours: self.disabled_hours.clone(),
            disabled_minutes: self.disabled_minutes.clone(),
            disabled_seconds: self.disabled_seconds.clone(),
        };

        let trigger_key = format!("{}/trigger", self.key);
        let popup_key = format!("{}/popup", self.key);
        let rect_key = format!("{}/rect", self.key);

        let st = store.get_or_insert_with::<TimePickerState>(&scope, &self.key, || {
            TimePickerState {
                single_initialized: self.default_value.is_some(),
                committed_single: self.default_value,
                range_initialized: self.default_range_value.is_some(),
                committed_range: self.default_range_value,
                ..TimePickerState::default()
            }
        });
        let trigger_rect = store
            .get_or_insert_with::<TriggerRectLive>(&scope, &rect_key, TriggerRectLive::default)
            .0;

        let open_controlled = self.open.is_some();
        let is_open = if self.disabled || self.readonly {
            false
        } else {
            self.open.unwrap_or(st.open)
        };

        let committed_single = match self.value {
            Some(v) => v,
            None if st.single_initialized => st.committed_single,
            None => self.default_value,
        };
        let committed_range = match self.range_value {
            Some(v) => v,
            None if st.range_initialized => st.committed_range,
            None => self.default_range_value,
        };

        let display_single = if is_open {
            st.draft_single.or(committed_single)
        } else {
            committed_single
        };
        let display_range = if is_open {
            st.draft_range.or(committed_range)
        } else {
            committed_range
        };

        let has_value = if self.is_range {
            committed_range.is_some()
        } else {
            committed_single.is_some()
        };

        let default_width = if self.is_range {
            TIME_PICKER_RANGE_WIDTH
        } else {
            TIME_PICKER_WIDTH
        };
        let trigger_w = self.width.unwrap_or(default_width);
        let field_h = theme.size_height(effective_size);
        let font_sz = theme.size_font(effective_size).size;
        let tabular_font = theme.font_tabular(font_sz);
        let pad_x = FieldChrome::default_pad_x(effective_size);
        let pal = FieldChrome::palette(theme, self.variant, self.status, self.disabled);
        let interactive = !self.disabled && !self.readonly;
        let is_hovered = if self.clearable && interactive {
            store
                .get::<TimePickerHoverState>(&scope, &self.key)
                .is_some_and(|h| h.0)
        } else {
            false
        };

        let single_placeholder = self
            .placeholder
            .as_deref()
            .unwrap_or(locale.datepicker.select_time.as_str());
        let start_ph = self
            .start_placeholder
            .as_deref()
            .unwrap_or(locale.datepicker.start_time.as_str());
        let end_ph = self
            .end_placeholder
            .as_deref()
            .unwrap_or(locale.datepicker.end_time.as_str());
        let sep_text = self
            .range_separator
            .as_deref()
            .unwrap_or(DEFAULT_RANGE_SEPARATOR);

        // Shared open/close helpers.
        let open_cb_toggle = self.on_open_change.clone();
        let store_toggle = store.clone();
        let scope_toggle = scope.clone();
        let key_toggle = self.key.clone();
        let constraints_toggle = constraints.clone();
        let is_range = self.is_range;
        let default_single_seed = self.default_value;
        let default_range_seed = self.default_range_value;

        let make_cancel_handler = |open_cb: Option<TimeOpenChangeFn>| {
            let st_c = store.clone();
            let sc_c = scope.clone();
            let k_c = self.key.clone();
            TxHandler::from_erased(move |mut s, tx| {
                st_c.update(&sc_c, &k_c, TimePickerState::default, |cur| {
                    if !open_controlled {
                        cur.open = false;
                    }
                    cur.draft_single = None;
                    cur.draft_range = None;
                    cur.hovered_slot = None;
                });
                if let Some(cb) = &open_cb {
                    cb(s.reborrow(), false, tx);
                }
            })
        };

        let make_open_fn = {
            let st_o = store.clone();
            let sc_o = scope.clone();
            let k_o = self.key.clone();
            let cs_o = constraints.clone();
            let ocb = self.on_open_change.clone();
            move |mut s: StateAccess<'_>, tx: &mut Tx| {
                let mut pending_sync: Option<Result<(TimeValue, TimeValue), TimeValue>> = None;
                st_o.update(&sc_o, &k_o, TimePickerState::default, |cur| {
                    if !open_controlled {
                        cur.open = true;
                    }
                    cur.hovered_slot = None;
                    cur.active_unit = (TimePickerRole::Start, TimeUnit::Hours);
                    if is_range {
                        let base = committed_range.or_else(|| {
                            default_range_seed.or_else(|| {
                                let now = default_single_seed.unwrap_or_else(TimeValue::now);
                                Some((now, now.add_seconds(3600)))
                            })
                        });
                        if let Some((rs, re)) = base {
                            let ds = cs_o.clamp_available(rs, TimePickerRole::Start, true, Some(re));
                            let de = cs_o.clamp_available(re, TimePickerRole::End, false, Some(ds));
                            cur.old_range = committed_range;
                            cur.draft_range = Some((ds, de));
                            pending_sync = Some(Ok((ds, de)));
                        }
                    } else {
                        let seed = committed_single
                            .or(default_single_seed)
                            .unwrap_or_else(TimeValue::now);
                        let ds = cs_o.clamp_available(seed, TimePickerRole::Start, true, None);
                        cur.old_single = committed_single;
                        cur.draft_single = Some(ds);
                        pending_sync = Some(Err(ds));
                    }
                });
                match pending_sync {
                    Some(Ok((ds, de))) => queue_range_scroll_sync(&st_o, &sc_o, &k_o, ds, de),
                    Some(Err(ds)) => queue_single_scroll_sync(&st_o, &sc_o, &k_o, ds),
                    None => {}
                }
                if let Some(cb) = &ocb {
                    cb(s.reborrow(), true, tx);
                }
            }
        };

        // Prefix icon.
        let prefix_icon_src = self
            .prefix_icon
            .unwrap_or_else(|| IconSource::from(&CLOCK));
        let prefix_el = self.parts.apply_part(
            TimePickerPart::Prefix,
            el().center()
                .shrink_by(0.0)
                .child(
                    ElIcon::new(prefix_icon_src)
                        .size(14.0)
                        .color(pal.affix_color)
                        .build(cx),
                ),
            theme,
        );

        // Display area.
        let display_el = if self.is_range {
            let (s_txt, s_col) = match display_range {
                Some((s_tv, _)) => (format_time_value(s_tv, &self.format), pal.text_color),
                None => (
                    start_ph.to_owned(),
                    if self.disabled {
                        theme.disabled_text_color
                    } else {
                        theme.text_color_placeholder
                    },
                ),
            };
            let (e_txt, e_col) = match display_range {
                Some((_, e_tv)) => (format_time_value(e_tv, &self.format), pal.text_color),
                None => (
                    end_ph.to_owned(),
                    if self.disabled {
                        theme.disabled_text_color
                    } else {
                        theme.text_color_placeholder
                    },
                ),
            };
            let sep_el = self.parts.apply_part(
                TimePickerPart::Separator,
                el().px(4.0)
                    .shrink_by(0.0)
                    .center()
                    .child(
                        text(sep_text.to_owned())
                            .font(theme.size_font(effective_size))
                            .color(if self.disabled {
                                theme.disabled_text_color
                            } else {
                                theme.text_color_primary
                            }),
                    ),
                theme,
            );
            row()
                .grow(1.0)
                .min_w(0.0)
                .center_y()
                .child(
                    el().grow(1.0)
                        .min_w(0.0)
                        .clip_x()
                        .center()
                        .child(
                            text(s_txt)
                                .key(format!("{}/display-start", self.key))
                                .font(tabular_font)
                                .color(s_col)
                                .truncate(),
                        ),
                )
                .child(sep_el)
                .child(
                    el().grow(1.0)
                        .min_w(0.0)
                        .clip_x()
                        .center()
                        .child(
                            text(e_txt)
                                .key(format!("{}/display-end", self.key))
                                .font(tabular_font)
                                .color(e_col)
                                .truncate(),
                        ),
                )
        } else {
            let (lbl, colr) = match display_single {
                Some(tv) => (format_time_value(tv, &self.format), pal.text_color),
                None => (
                    single_placeholder.to_owned(),
                    if self.disabled {
                        theme.disabled_text_color
                    } else {
                        theme.text_color_placeholder
                    },
                ),
            };
            row()
                .grow(1.0)
                .min_w(0.0)
                .clip_x()
                .center_y()
                .child(
                    text(lbl)
                        .key(format!("{}/display", self.key))
                        .font(tabular_font)
                        .color(colr)
                        .truncate(),
                )
        };
        let display_el = self
            .parts
            .apply_part(TimePickerPart::Display, display_el, theme);

        // Trigger row chrome.
        let mut inner = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(single_placeholder.to_owned())
            .w(trigger_w)
            .h(field_h)
            .px(pad_x)
            .gap(theme.padding_xs)
            .center_y()
            .has_popup(HasPopup::Dialog)
            .expanded(is_open)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(prefix_el)
            .child(display_el);

        if self.clearable && interactive && has_value && is_hovered {
            let st_clr = store.clone();
            let sc_clr = scope.clone();
            let k_clr = self.key.clone();
            let ch_s = self.on_change.clone();
            let ch_r = self.on_range_change.clone();
            let clr_cb = self.on_clear.clone();
            let clear_btn = FieldClearButton::new(
                format!("{}/clear", self.key),
                locale.datepicker.clear.clone(),
            )
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                st_clr.update(&sc_clr, &k_clr, TimePickerState::default, |cur| {
                    if is_range {
                        cur.range_initialized = true;
                        cur.committed_range = None;
                        cur.old_range = None;
                        cur.draft_range = None;
                    } else {
                        cur.single_initialized = true;
                        cur.committed_single = None;
                        cur.old_single = None;
                        cur.draft_single = None;
                    }
                    cur.open = false;
                });
                if is_range {
                    if let Some(cb) = &ch_r {
                        cb(s.reborrow(), None, tx);
                    }
                } else if let Some(cb) = &ch_s {
                    cb(s.reborrow(), None, tx);
                }
                if let Some(cb) = &clr_cb {
                    cb.call(s, tx);
                }
            }))
            .build(cx);
            inner = inner.child(
                self.parts
                    .apply_part(TimePickerPart::ClearButton, clear_btn, theme),
            );
        }

        if interactive {
            let cancel_h = make_cancel_handler(open_cb_toggle.clone());
            let open_h = make_open_fn;
            inner = inner
                .cursor(Cursor::Pointer)
                .press_on_return()
                .on_press(TxHandler::from_erased(move |s, tx| {
                    if is_open {
                        cancel_h.call(s, tx);
                    } else {
                        open_h(s, tx);
                    }
                }));

            // Keyboard handling on trigger: Enter/Up/Down opens when closed;
            // arrows navigate columns/values when open; Escape reverts & closes.
            let kb_cancel = make_cancel_handler(self.on_open_change.clone());
            let kb_constraints = constraints_toggle;
            let kb_open_cb = self.on_open_change.clone();
            let kb_store = store_toggle;
            let kb_scope = scope_toggle;
            let kb_key = key_toggle;
            let kb_show_seconds = fmt_meta.show_seconds;
            let kb_is_range = self.is_range;
            let kb_default_single = self.default_value;
            let kb_default_range = self.default_range_value;

            let kb_handler = KeyHandler::from_erased(move |mut s, ev, tx| {
                if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
                    return false;
                }
                match &ev.key {
                    Key::Escape if is_open => {
                        kb_cancel.call(s, tx);
                        true
                    }
                    Key::Down | Key::Up if !is_open => {
                        let mut pending_sync: Option<Result<(TimeValue, TimeValue), TimeValue>> =
                            None;
                        kb_store.update(&kb_scope, &kb_key, TimePickerState::default, |cur| {
                            if !open_controlled {
                                cur.open = true;
                            }
                            cur.active_unit = (TimePickerRole::Start, TimeUnit::Hours);
                            if kb_is_range {
                                let base = committed_range.or_else(|| {
                                    kb_default_range.or_else(|| {
                                        let now = kb_default_single.unwrap_or_else(TimeValue::now);
                                        Some((now, now.add_seconds(3600)))
                                    })
                                });
                                if let Some((rs, re)) = base {
                                    let ds = kb_constraints.clamp_available(
                                        rs,
                                        TimePickerRole::Start,
                                        true,
                                        Some(re),
                                    );
                                    let de = kb_constraints.clamp_available(
                                        re,
                                        TimePickerRole::End,
                                        false,
                                        Some(ds),
                                    );
                                    cur.old_range = committed_range;
                                    cur.draft_range = Some((ds, de));
                                    pending_sync = Some(Ok((ds, de)));
                                }
                            } else {
                                let seed = committed_single
                                    .or(kb_default_single)
                                    .unwrap_or_else(TimeValue::now);
                                let ds = kb_constraints.clamp_available(
                                    seed,
                                    TimePickerRole::Start,
                                    true,
                                    None,
                                );
                                cur.old_single = committed_single;
                                cur.draft_single = Some(ds);
                                pending_sync = Some(Err(ds));
                            }
                        });
                        match pending_sync {
                            Some(Ok((ds, de))) => {
                                queue_range_scroll_sync(&kb_store, &kb_scope, &kb_key, ds, de)
                            }
                            Some(Err(ds)) => {
                                queue_single_scroll_sync(&kb_store, &kb_scope, &kb_key, ds)
                            }
                            None => {}
                        }
                        if let Some(cb) = &kb_open_cb {
                            cb(s.reborrow(), true, tx);
                        }
                        true
                    }
                    Key::Left | Key::Right if is_open => {
                        let step: i32 = if matches!(ev.key, Key::Left) { -1 } else { 1 };
                        kb_store.update(&kb_scope, &kb_key, TimePickerState::default, |cur| {
                            let slots = navigable_units(kb_is_range, kb_show_seconds);
                            let idx = slots
                                .iter()
                                .position(|&slot| slot == cur.active_unit)
                                .unwrap_or(0) as i32;
                            let next = (idx + step).rem_euclid(slots.len() as i32) as usize;
                            cur.active_unit = slots[next];
                        });
                        true
                    }
                    Key::Up | Key::Down if is_open => {
                        let step: i32 = if matches!(ev.key, Key::Up) { -1 } else { 1 };
                        let mut scroll_target = None;
                        kb_store.update(&kb_scope, &kb_key, TimePickerState::default, |cur| {
                            let (role, unit) = cur.active_unit;
                            if kb_is_range {
                                let (mut ds, mut de) = cur.draft_range.unwrap_or_else(|| {
                                    let now = kb_default_single.unwrap_or_else(TimeValue::now);
                                    (now, now.add_seconds(3600))
                                });
                                let (cur_tv, cmp_tv, pick_first) = if role == TimePickerRole::Start {
                                    (ds, Some(de), true)
                                } else {
                                    (de, Some(ds), false)
                                };
                                let mask = kb_constraints
                                    .unit_disabled_slice(unit, cur_tv, role, cmp_tv);
                                let next_val =
                                    find_next_enabled(&mask, unit.value_of(cur_tv), step);
                                let updated = kb_constraints.clamp_available(
                                    unit.with_value(cur_tv, next_val),
                                    role,
                                    pick_first,
                                    cmp_tv,
                                );
                                if role == TimePickerRole::Start {
                                    ds = updated;
                                } else {
                                    de = updated;
                                }
                                cur.draft_range = Some((ds, de));
                                scroll_target =
                                    Some((role, unit, unit.value_of(updated)));
                            } else {
                                let cur_tv = cur.draft_single.unwrap_or_else(|| {
                                    kb_default_single.unwrap_or_else(TimeValue::now)
                                });
                                let mask = kb_constraints.unit_disabled_slice(
                                    unit,
                                    cur_tv,
                                    TimePickerRole::Start,
                                    None,
                                );
                                let next_val =
                                    find_next_enabled(&mask, unit.value_of(cur_tv), step);
                                let updated = kb_constraints.clamp_available(
                                    unit.with_value(cur_tv, next_val),
                                    TimePickerRole::Start,
                                    true,
                                    None,
                                );
                                cur.draft_single = Some(updated);
                                scroll_target =
                                    Some((TimePickerRole::Start, unit, unit.value_of(updated)));
                            }
                        });
                        if let Some((role, unit, val)) = scroll_target {
                            let vp_key = spinner_vp_key(&kb_key, role, unit);
                            tx.scroll_to_instant(
                                &vp_key,
                                0.0,
                                val as f32 * TIME_SPINNER_ITEM_HEIGHT,
                            );
                        }
                        true
                    }
                    _ => false,
                }
            });
            inner = inner.chain_on_key_handler(kb_handler);
        }

        let trigger_el = FieldChrome::new(&self.key)
            .variant(self.variant)
            .size(effective_size)
            .status(self.status)
            .disabled(self.disabled)
            .focused(is_open)
            .track_focus_within(false)
            .apply(inner, cx);

        let trigger_el = if self.clearable && interactive {
            let st_h = store.clone();
            let sc_h = scope.clone();
            let k_h = self.key.clone();
            trigger_el.on_hover_change_any(move |inside, tx| {
                let prev = st_h
                    .get::<TimePickerHoverState>(&sc_h, &k_h)
                    .is_some_and(|h| h.0);
                if prev == inside {
                    tx.live_only();
                    return;
                }
                if !has_value {
                    st_h.set_silent(&sc_h, &k_h, TimePickerHoverState(inside));
                    tx.live_only();
                    return;
                }
                st_h.set(&sc_h, &k_h, TimePickerHoverState(inside));
            })
        } else {
            trigger_el
        };

        // Single layout observer updating both `trigger_rect` (outside-press dismiss)
        // and `PopperFrame` trigger width.
        let rect_writer = trigger_rect.clone();
        let obs_store = store.clone();
        let obs_scope = scope.clone();
        let obs_key = trigger_key.clone();
        let _ = obs_store.trigger_width(&obs_scope, &obs_key);
        let trigger_el = trigger_el.on_layout_any(move |rect, tx| {
            rect_writer.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && obs_store.set_trigger_width(&obs_scope, &obs_key, rect[2]);
            if !(is_open && width_changed) {
                tx.live_only();
            }
        });
        let trigger_el = self
            .parts
            .apply_part(TimePickerPart::Trigger, trigger_el, theme);

        // Build floating popup panel when open.
        if is_open {
            let cancel_handler = make_cancel_handler(self.on_open_change.clone());
            let panel_w = if self.is_range {
                TIME_RANGE_PANEL_WIDTH
            } else {
                TIME_PANEL_WIDTH
            };

            let confirm_disabled = if self.is_range {
                display_range.is_some_and(|(s_tv, e_tv)| s_tv > e_tv)
            } else {
                false
            };

            let confirm_handler = {
                let st_ok = store.clone();
                let sc_ok = scope.clone();
                let k_ok = self.key.clone();
                let ch_s = self.on_change.clone();
                let ch_r = self.on_range_change.clone();
                let ocb = self.on_open_change.clone();
                let ok_is_range = self.is_range;
                let ok_default_single = self.default_value;
                let ok_default_range = self.default_range_value;
                TxHandler::from_erased(move |mut s, tx| {
                    if confirm_disabled {
                        tx.live_only();
                        return;
                    }
                    let mut out_single = None;
                    let mut out_range = None;
                    st_ok.update(&sc_ok, &k_ok, TimePickerState::default, |cur| {
                        if !open_controlled {
                            cur.open = false;
                        }
                        cur.hovered_slot = None;
                        if ok_is_range {
                            let val = cur.draft_range.or(committed_range).or(ok_default_range);
                            cur.range_initialized = true;
                            cur.committed_range = val;
                            cur.old_range = val;
                            cur.draft_range = None;
                            out_range = val;
                        } else {
                            let val = cur
                                .draft_single
                                .or(committed_single)
                                .or(ok_default_single);
                            cur.single_initialized = true;
                            cur.committed_single = val;
                            cur.old_single = val;
                            cur.draft_single = None;
                            out_single = val;
                        }
                    });
                    if ok_is_range {
                        if let Some(cb) = &ch_r {
                            cb(s.reborrow(), out_range, tx);
                        }
                    } else if let Some(cb) = &ch_s {
                        cb(s.reborrow(), out_single, tx);
                    }
                    if let Some(cb) = &ocb {
                        cb(s.reborrow(), false, tx);
                    }
                })
            };

            let panel_body = if self.is_range {
                let (s_tv, e_tv) = display_range.unwrap_or_else(|| {
                    let now = self.default_value.unwrap_or_else(TimeValue::now);
                    (now, now.add_seconds(3600))
                });
                let start_cell = build_range_cell(
                    cx,
                    &self.key,
                    &locale.datepicker.start_time,
                    TimePickerRole::Start,
                    s_tv,
                    Some(e_tv),
                    fmt_meta,
                    self.arrow_control,
                    &constraints,
                    &self.parts,
                );
                let end_cell = build_range_cell(
                    cx,
                    &self.key,
                    &locale.datepicker.end_time,
                    TimePickerRole::End,
                    e_tv,
                    Some(s_tv),
                    fmt_meta,
                    self.arrow_control,
                    &constraints,
                    &self.parts,
                );
                row()
                    .key(format!("{popup_key}/content"))
                    .w_full()
                    .padding(10.0)
                    .gap(0.0)
                    .child(start_cell)
                    .child(end_cell)
            } else {
                let tv = display_single
                    .or(self.default_value)
                    .unwrap_or_else(TimeValue::now);
                build_spinner_group(
                    cx,
                    &self.key,
                    TimePickerRole::Start,
                    tv,
                    None,
                    false,
                    fmt_meta,
                    self.arrow_control,
                    &constraints,
                    &self.parts,
                )
            };

            // Footer Cancel / OK buttons resolved lazily from `cx.locale().datepicker`.
            let cancel_btn = el()
                .key(format!("{popup_key}/cancel"))
                .role("button")
                .label(locale.datepicker.cancel.clone())
                .h(28.0)
                .px(8.0)
                .center()
                .radius(theme.border_radius_small)
                .cursor(Cursor::Pointer)
                .hover_fill(theme.fill_color_light)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .on_press(cancel_handler.clone())
                .child(
                    text(locale.datepicker.cancel.clone())
                        .font(TextStyle::new(TIME_SPINNER_FONT_SIZE, 400.0).lh(28.0))
                        .color(theme.text_color_primary),
                );
            let cancel_btn = self
                .parts
                .apply_part(TimePickerPart::CancelButton, cancel_btn, theme);

            let mut ok_btn = el()
                .key(format!("{popup_key}/confirm"))
                .role("button")
                .label(locale.datepicker.confirm.clone())
                .h(28.0)
                .px(8.0)
                .center()
                .radius(theme.border_radius_small)
                .keyboard_focus_only()
                .child(
                    text(locale.datepicker.confirm.clone())
                        .font(TextStyle::new(TIME_SPINNER_FONT_SIZE, 700.0).lh(28.0))
                        .color(if confirm_disabled {
                            theme.text_color_disabled
                        } else {
                            theme.primary.base
                        }),
                );
            if confirm_disabled {
                ok_btn = ok_btn.cursor(Cursor::NotAllowed).disabled(true);
            } else {
                ok_btn = ok_btn
                    .cursor(Cursor::Pointer)
                    .hover_fill(theme.fill_color_light)
                    .focusable(true)
                    .press_on_return()
                    .on_press(confirm_handler);
            }
            let ok_btn = self
                .parts
                .apply_part(TimePickerPart::ConfirmButton, ok_btn, theme);

            let footer = row()
                .key(format!("{popup_key}/footer"))
                .w_full()
                .h(TIME_PANEL_FOOTER_HEIGHT)
                .px(8.0)
                .gap(4.0)
                .justify_end()
                .center_y()
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_light)
                .child(cancel_btn)
                .child(ok_btn);
            let footer = self
                .parts
                .apply_part(TimePickerPart::Footer, footer, theme);

            let card = PopperFrame::new(&popup_key, &trigger_key)
                .role("dialog")
                .label(if self.is_range {
                    format!(
                        "{} / {}",
                        locale.datepicker.start_time, locale.datepicker.end_time
                    )
                } else {
                    locale.datepicker.select_time.clone()
                })
                .placement(self.placement)
                .gap(TIME_POPUP_GAP)
                .width_mode(PopupWidthMode::Fixed(panel_w))
                .padding(0.0)
                .child_gap(0.0)
                .arrow(self.show_arrow)
                .swallow_press(true)
                .focus_return(&trigger_key)
                .on_close(cancel_handler.clone())
                .child(panel_body)
                .child(footer)
                .build(cx);

            let card = self.parts.apply_part(TimePickerPart::Popup, card, theme);
            let popup = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trigger_rect.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                cancel_handler,
            );
            cx.push_popup(popup);
        }

        let root = el().key(self.key).w_fit().child(trigger_el);
        self.parts.apply_part(TimePickerPart::Root, root, theme)
    }
}

fn navigable_units(is_range: bool, show_seconds: bool) -> Vec<(TimePickerRole, TimeUnit)> {
    let mut out = Vec::with_capacity(if is_range { 6 } else { 3 });
    let roles: &[TimePickerRole] = if is_range {
        &[TimePickerRole::Start, TimePickerRole::End]
    } else {
        &[TimePickerRole::Start]
    };
    for &role in roles {
        out.push((role, TimeUnit::Hours));
        out.push((role, TimeUnit::Minutes));
        if show_seconds {
            out.push((role, TimeUnit::Seconds));
        }
    }
    out
}

fn spinner_vp_key(widget_key: &str, role: TimePickerRole, unit: TimeUnit) -> String {
    format!("{widget_key}/popup/{}-{}/vp", role.as_str(), unit.as_str())
}

fn spinner_sync_key(widget_key: &str, role: TimePickerRole, unit: TimeUnit) -> String {
    format!(
        "{widget_key}/popup/{}-{}/sync",
        role.as_str(),
        unit.as_str()
    )
}

fn queue_single_scroll_sync(store: &WidgetStore, scope: &str, key: &str, tv: TimeValue) {
    for unit in [TimeUnit::Hours, TimeUnit::Minutes, TimeUnit::Seconds] {
        let sync = store.get_or_insert_with::<PendingScrollSync>(
            scope,
            &spinner_sync_key(key, TimePickerRole::Start, unit),
            PendingScrollSync::default,
        );
        sync.0
            .set(Some(unit.value_of(tv) as f32 * TIME_SPINNER_ITEM_HEIGHT));
    }
}

fn queue_range_scroll_sync(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    start: TimeValue,
    end: TimeValue,
) {
    for (role, tv) in [(TimePickerRole::Start, start), (TimePickerRole::End, end)] {
        for unit in [TimeUnit::Hours, TimeUnit::Minutes, TimeUnit::Seconds] {
            let sync = store.get_or_insert_with::<PendingScrollSync>(
                scope,
                &spinner_sync_key(key, role, unit),
                PendingScrollSync::default,
            );
            sync.0
                .set(Some(unit.value_of(tv) as f32 * TIME_SPINNER_ITEM_HEIGHT));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_range_cell(
    cx: &UiCtx,
    widget_key: &str,
    title: &str,
    role: TimePickerRole,
    current: TimeValue,
    compare: Option<TimeValue>,
    fmt_meta: FormatMeta,
    arrow_control: bool,
    constraints: &TimeConstraints,
    parts: &PartModifiers<TimePickerPart>,
) -> El {
    let theme = cx.theme();
    let header = el()
        .key(format!("{widget_key}/popup/{}-header", role.as_str()))
        .w_full()
        .center()
        .mb(5.0)
        .child(
            text(title.to_owned())
                .font(TextStyle::new(14.0, 400.0).lh(20.0))
                .color(theme.text_color_regular),
        );
    let header = parts.apply_part(TimePickerPart::Header, header, theme);

    let body = build_spinner_group(
        cx,
        widget_key,
        role,
        current,
        compare,
        true,
        fmt_meta,
        arrow_control,
        constraints,
        parts,
    )
    .radius(theme.border_radius_small)
    .border(1.0, theme.disabled_border_color);

    col()
        .grow(1.0)
        .min_w(0.0)
        .px(7.0)
        .pt(4.0)
        .pb(7.0)
        .child(header)
        .child(body)
}

#[allow(clippy::too_many_arguments)]
fn build_spinner_group(
    cx: &UiCtx,
    widget_key: &str,
    role: TimePickerRole,
    current: TimeValue,
    compare: Option<TimeValue>,
    is_range: bool,
    fmt_meta: FormatMeta,
    arrow_control: bool,
    constraints: &TimeConstraints,
    parts: &PartModifiers<TimePickerPart>,
) -> El {
    let theme = cx.theme();
    let units: &[TimeUnit] = if fmt_meta.show_seconds {
        &[TimeUnit::Hours, TimeUnit::Minutes, TimeUnit::Seconds]
    } else {
        &[TimeUnit::Hours, TimeUnit::Minutes]
    };

    let mut cols_row = row().w_full().h(TIME_SPINNER_MAX_HEIGHT).gap(0.0);
    for &unit in units {
        let col_el = if arrow_control {
            build_arrow_column(
                cx,
                widget_key,
                role,
                unit,
                current,
                compare,
                is_range,
                fmt_meta.am_pm_mode,
                constraints,
                parts,
            )
        } else {
            build_scroll_column(
                cx,
                widget_key,
                role,
                unit,
                current,
                compare,
                is_range,
                fmt_meta.am_pm_mode,
                constraints,
                parts,
            )
        };
        cols_row = cols_row.child(parts.apply_part(TimePickerPart::Spinner, col_el, theme));
    }

    // Fixed center selection highlight band (`top = 80px`, `height = 32px`, `border-top/bottom`).
    let band = el()
        .role("none")
        .a11y_hidden()
        .inert()
        .pin(
            Some(12.0),
            Some(TIME_SPINNER_PAD_Y),
            Some(12.0),
            Some(TIME_SPINNER_PAD_Y),
        )
        .border_sides([1.0, 0.0, 1.0, 0.0], theme.border_color_light);

    el().key(format!("{widget_key}/popup/{}-spinner", role.as_str()))
        .w_full()
        .h(TIME_SPINNER_MAX_HEIGHT)
        .clip_x()
        .clip_y()
        .child(band)
        .child(cols_row)
}

fn spinner_item_palette(theme: &ElTheme, selected: bool, disabled: bool) -> MenuRowPalette {
    if disabled {
        MenuRowPalette {
            fg: theme.text_color_placeholder,
            bg: Color::TRANSPARENT,
            active_bg: Color::TRANSPARENT,
            active_fg: None,
            press_bg: Color::TRANSPARENT,
        }
    } else if selected {
        MenuRowPalette {
            fg: theme.text_color_primary,
            bg: Color::TRANSPARENT,
            active_bg: Color::TRANSPARENT,
            active_fg: None,
            press_bg: Color::TRANSPARENT,
        }
    } else {
        MenuRowPalette {
            fg: theme.text_color_regular,
            bg: Color::TRANSPARENT,
            active_bg: theme.fill_color_light,
            active_fg: None,
            press_bg: theme.fill_color,
        }
    }
}

fn spinner_text_style(selected: bool) -> TextStyle {
    TextStyle::new(TIME_SPINNER_FONT_SIZE, if selected { 700.0 } else { 400.0 })
        .lh(TIME_SPINNER_ITEM_HEIGHT)
        .features("'tnum' 1")
}

#[allow(clippy::too_many_arguments)]
fn apply_unit_selection(
    store: &WidgetStore,
    scope: &str,
    widget_key: &str,
    role: TimePickerRole,
    unit: TimeUnit,
    new_val: u8,
    is_range: bool,
    fallback_tv: TimeValue,
    compare: Option<TimeValue>,
    constraints: &TimeConstraints,
) -> Option<TimeValue> {
    let mut updated_out = None;
    store.update(scope, widget_key, TimePickerState::default, |cur| {
        cur.active_unit = (role, unit);
        if is_range {
            let (mut ds, mut de) = cur.draft_range.unwrap_or(match role {
                TimePickerRole::Start => (fallback_tv, compare.unwrap_or(fallback_tv)),
                TimePickerRole::End => (compare.unwrap_or(fallback_tv), fallback_tv),
            });
            let (base, cmp, pick_first) = if role == TimePickerRole::Start {
                (ds, Some(de), true)
            } else {
                (de, Some(ds), false)
            };
            let mask = constraints.unit_disabled_slice(unit, base, role, cmp);
            if mask.get(new_val as usize).copied().unwrap_or(true) {
                return;
            }
            let updated =
                constraints.clamp_available(unit.with_value(base, new_val), role, pick_first, cmp);
            if role == TimePickerRole::Start {
                ds = updated;
            } else {
                de = updated;
            }
            cur.draft_range = Some((ds, de));
            updated_out = Some(updated);
        } else {
            let base = cur.draft_single.unwrap_or(fallback_tv);
            let mask = constraints.unit_disabled_slice(unit, base, TimePickerRole::Start, None);
            if mask.get(new_val as usize).copied().unwrap_or(true) {
                return;
            }
            let updated = constraints.clamp_available(
                unit.with_value(base, new_val),
                TimePickerRole::Start,
                true,
                None,
            );
            cur.draft_single = Some(updated);
            updated_out = Some(updated);
        }
    });
    updated_out
}

#[allow(clippy::too_many_arguments)]
fn build_scroll_column(
    cx: &UiCtx,
    widget_key: &str,
    role: TimePickerRole,
    unit: TimeUnit,
    current: TimeValue,
    compare: Option<TimeValue>,
    is_range: bool,
    am_pm_mode: Option<char>,
    constraints: &TimeConstraints,
    parts: &PartModifiers<TimePickerPart>,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let sb_prefix = format!("{widget_key}/popup/{}-{}", role.as_str(), unit.as_str());
    let vp_key = spinner_vp_key(widget_key, role, unit);
    let sync_key = spinner_sync_key(widget_key, role, unit);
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

    let pending_sync = store
        .get_or_insert_with::<PendingScrollSync>(&scope, &sync_key, PendingScrollSync::default)
        .0;

    let mask = constraints.unit_disabled_slice(unit, current, role, compare);
    let selected_val = unit.value_of(current);

    let mut list_col = col()
        .w_full()
        .gap(0.0)
        .child(el().w_full().h(TIME_SPINNER_PAD_Y).shrink_by(0.0));

    for val in 0..unit.count() {
        let is_disabled = mask.get(val as usize).copied().unwrap_or(false);
        let is_selected = val == selected_val;
        let pal = spinner_item_palette(theme, is_selected, is_disabled);
        let label = format_spinner_item(unit, val, am_pm_mode);
        let item_key = format!("{sb_prefix}/item-{val:02}");

        let mut item_el = MenuRow::new(item_key, pal)
            .role("option")
            .label(label.clone())
            .height(TIME_SPINNER_ITEM_HEIGHT)
            .a11y_selected(is_selected)
            .disabled(is_disabled)
            .focusable(false)
            .focus_ring_width(0.0)
            .preserve_focus_on_press(true)
            .child(
                el().grow(1.0)
                    .center()
                    .child(
                        text(label)
                            .font(spinner_text_style(is_selected && !is_disabled))
                            .color(pal.fg),
                    ),
            )
            .build(theme);

        if !is_disabled {
            let st_h = store.clone();
            let sc_h = scope.clone();
            let k_h = widget_key.to_owned();
            item_el = item_el.on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside, tx| {
                    st_h.update_in_place_silent(&sc_h, &k_h, TimePickerState::default, |cur| {
                        if inside {
                            cur.hovered_slot = Some((role, unit, val));
                        } else if cur.hovered_slot == Some((role, unit, val)) {
                            cur.hovered_slot = None;
                        }
                    });
                    tx.live_only();
                },
            ));

            let st_p = store.clone();
            let sc_p = scope.clone();
            let k_p = widget_key.to_owned();
            let cs_p = constraints.clone();
            let vp_p = vp_key.clone();
            item_el = item_el.on_press(TxHandler::from_erased(move |_, tx| {
                if let Some(updated) = apply_unit_selection(
                    &st_p, &sc_p, &k_p, role, unit, val, is_range, current, compare, &cs_p,
                ) {
                    tx.scroll_to_instant(
                        &vp_p,
                        0.0,
                        unit.value_of(updated) as f32 * TIME_SPINNER_ITEM_HEIGHT,
                    );
                } else {
                    tx.live_only();
                }
            }));
        }

        list_col = list_col.child(
            parts
                .apply_part(TimePickerPart::SpinnerItem, item_el, theme)
                .shrink_by(0.0),
        );
    }

    list_col = list_col.child(el().w_full().h(TIME_SPINNER_PAD_Y).shrink_by(0.0));

    let h_sync = Rc::clone(&handles);
    let vp_sync = vp_key.clone();
    let viewport = col()
        .key(vp_key.clone())
        .role("listbox")
        .label(unit.as_str())
        .w_full()
        .h(TIME_SPINNER_MAX_HEIGHT)
        .min_w(0.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .chain_scroll_offset(move |pos: ScrollPos| h_sync.sync(pos))
        .child(list_col);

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
            if let Some(target_y) = pending_sync.take() {
                tx.scroll_to_instant(&vp_sync, 0.0, target_y);
            } else {
                tx.live_only();
            }
        });

    let h_hov = Rc::clone(&handles);
    el().key(format!("{sb_prefix}/wrap"))
        .grow(1.0)
        .min_w(0.0)
        .h(TIME_SPINNER_MAX_HEIGHT)
        .clip_x()
        .clip_y()
        .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
            tx.live_only();
            h_hov.set_area_hovered(hovered);
        })
        .child(viewport)
        .child(build_overlay_scrollbar_track(
            handles,
            1,
            &sb_prefix,
            vp_key,
            ScrollBarVisibility::Optional,
            sb_style,
        ))
        .child(sync_target)
}

#[allow(clippy::too_many_arguments)]
fn build_arrow_column(
    cx: &UiCtx,
    widget_key: &str,
    role: TimePickerRole,
    unit: TimeUnit,
    current: TimeValue,
    compare: Option<TimeValue>,
    is_range: bool,
    am_pm_mode: Option<char>,
    constraints: &TimeConstraints,
    parts: &PartModifiers<TimePickerPart>,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let col_key = format!("{widget_key}/popup/{}-{}", role.as_str(), unit.as_str());
    let mask = constraints.unit_disabled_slice(unit, current, role, compare);
    let cur_val = unit.value_of(current);
    let max_val = unit.count().saturating_sub(1);
    let triplets = build_arrow_list(cur_val, max_val);

    let make_step_btn = |is_up: bool| {
        let step = if is_up { -1 } else { 1 };
        let st_b = store.clone();
        let sc_b = scope.clone();
        let k_b = widget_key.to_owned();
        let cs_b = constraints.clone();
        let icon_src = if is_up { &ARROW_UP } else { &ARROW_DOWN };
        let btn_lbl = if is_up {
            format!("Decrease {}", unit.as_str())
        } else {
            format!("Increase {}", unit.as_str())
        };
        let btn_key = if is_up {
            format!("{col_key}/arrow-up")
        } else {
            format!("{col_key}/arrow-down")
        };
        let mask_b = mask.clone();

        el().key(btn_key)
            .role("button")
            .label(btn_lbl)
            .w_full()
            .h(TIME_ARROW_BTN_HEIGHT)
            .center()
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(false)
            .preserve_focus_on_press(true)
            .keyboard_focus_only()
            .on_press(TxHandler::from_erased(move |_, tx| {
                let next_val = find_next_enabled(&mask_b, cur_val, step);
                if next_val == cur_val {
                    tx.live_only();
                    return;
                }
                let _ = apply_unit_selection(
                    &st_b, &sc_b, &k_b, role, unit, next_val, is_range, current, compare, &cs_b,
                );
            }))
            .child(
                ElIcon::new(icon_src)
                    .size(12.0)
                    .color(theme.text_color_secondary)
                    .group_color(theme.primary.base)
                    .build(cx),
            )
    };

    let mut rows_col = col()
        .w_full()
        .h(TIME_SPINNER_ITEM_HEIGHT * 3.0)
        .gap(0.0)
        .pin(Some(0.0), Some(48.0), Some(0.0), None);

    for (idx, maybe_val) in triplets.into_iter().enumerate() {
        let row_el = match maybe_val {
            Some(val) => {
                let is_disabled = mask.get(val as usize).copied().unwrap_or(false);
                let is_selected = val == cur_val;
                let pal = spinner_item_palette(theme, is_selected, is_disabled);
                let label = format_spinner_item(unit, val, am_pm_mode);
                let mut item = el()
                    .key(format!("{col_key}/slot-{idx}"))
                    .role("option")
                    .label(label.clone())
                    .w_full()
                    .h(TIME_SPINNER_ITEM_HEIGHT)
                    .center()
                    .motion(Spring::NONE)
                    .hover_motion(Anim::INSTANT, Anim::INSTANT)
                    .a11y_selected(is_selected)
                    .child(
                        text(label)
                            .font(spinner_text_style(is_selected && !is_disabled))
                            .color(pal.fg),
                    );
                if is_disabled {
                    item = item.cursor(Cursor::NotAllowed).disabled(true);
                } else if !is_selected {
                    let st_r = store.clone();
                    let sc_r = scope.clone();
                    let k_r = widget_key.to_owned();
                    let cs_r = constraints.clone();
                    item = item
                        .cursor(Cursor::Pointer)
                        .hover_fill(theme.fill_color_light)
                        .preserve_focus_on_press(true)
                        .on_press(TxHandler::from_erased(move |_, tx| {
                            if apply_unit_selection(
                                &st_r, &sc_r, &k_r, role, unit, val, is_range, current, compare,
                                &cs_r,
                            )
                            .is_none()
                            {
                                tx.live_only();
                            }
                        }));
                }
                parts.apply_part(TimePickerPart::SpinnerItem, item, theme)
            }
            None => el()
                .key(format!("{col_key}/slot-{idx}"))
                .w_full()
                .h(TIME_SPINNER_ITEM_HEIGHT),
        };
        rows_col = rows_col.child(row_el);
    }

    el().key(col_key.clone())
        .grow(1.0)
        .min_w(0.0)
        .h(TIME_SPINNER_MAX_HEIGHT)
        .clip_x()
        .clip_y()
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .child(rows_col)
        .child(make_step_btn(true).pin(Some(0.0), Some(TIME_ARROW_BTN_INSET), Some(0.0), None))
        .child(make_step_btn(false).pin(Some(0.0), None, Some(0.0), Some(TIME_ARROW_BTN_INSET)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    fn text_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> String {
        h.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .text
            .unwrap_or_default()
    }

    fn label_or_text_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> String {
        let els = h.elements();
        let node = els
            .iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"));
        if let Some(t) = node.text.as_deref().filter(|s| !s.is_empty()) {
            return t.to_owned();
        }
        if let Some(l) = node.label.as_deref().filter(|s| !s.is_empty()) {
            return l.to_owned();
        }
        String::new()
    }

    fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn click_key<S: 'static>(h: &mut RuneTestHarness<S>, key: &str) {
        let (x, y) = h
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
        h.runtime_mut().pointer_down(x, y);
        h.runtime_mut().pointer_up(x, y);
        h.pump_frames(2, 1.0 / 60.0);
    }

    #[test]
    fn format_and_parse_time_value_tokens() {
        let tv = TimeValue::new(15, 5, 9);
        assert_eq!(format_time_value(tv, "HH:mm:ss"), "15:05:09");
        assert_eq!(format_time_value(tv, "HH:mm"), "15:05");
        assert_eq!(format_time_value(tv, "hh:mm:ss A"), "03:05:09 PM");
        assert_eq!(format_time_value(TimeValue::new(0, 8, 1), "hh:mm a"), "12:08 am");
        assert_eq!(format_time_value(tv, "[at] HH:mm"), "at 15:05");

        assert_eq!(parse_time_value("15:05:09", "HH:mm:ss"), Some(tv));
        assert_eq!(parse_time_value("03:05:09 PM", "hh:mm:ss A"), Some(tv));
        assert_eq!(
            parse_time_value("12:08 am", "hh:mm a"),
            Some(TimeValue::new(0, 8, 0))
        );
        assert_eq!(parse_time_value("at 15:05", "[at] HH:mm"), Some(TimeValue::new(15, 5, 0)));
        assert_eq!(parse_time_value("25:00:00", "HH:mm:ss"), None);
        assert_eq!(parse_time_value("", "HH:mm:ss"), None);

        assert!(!FormatMeta::parse("HH:mm [s]").show_seconds);
        assert!(FormatMeta::parse("HH:mm:ss").show_seconds);
        assert_eq!(FormatMeta::parse("hh:mm A").am_pm_mode, Some('A'));
    }

    #[test]
    fn spinner_click_selects_time_and_commits_on_ok() {
        #[derive(Default)]
        struct State {
            committed: Option<TimeValue>,
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-basic")
                        .default_value(TimeValue::new(2, 3, 4))
                        .on_change_handler(|s, val, _| {
                            let st = s.downcast::<State>();
                            st.committed = val;
                            st.changes += 1;
                        })
                        .build(cx),
                )
            },
            (480.0, 420.0),
        );
        h.set_motion(false);
        h.assert_no_duplicate_keys();
        assert_eq!(text_of(&h, "tp-basic/display"), "02:03:04");

        click_key(&mut h, "tp-basic/trigger");
        assert!(has_live_key(&h, "tp-basic/popup"));
        let sec_scroll = h
            .runtime()
            .scroll_offset_f64("tp-basic/popup/start-seconds/vp");
        assert!(
            sec_scroll.is_some_and(|(_, y)| (y - 128.0).abs() < 1.0),
            "expected start-seconds scrolled to 128.0 on open, got {sec_scroll:?}"
        );

        click_key(&mut h, "tp-basic/popup/start-hours/item-01");
        click_key(&mut h, "tp-basic/popup/start-minutes/item-02");
        click_key(&mut h, "tp-basic/popup/start-seconds/item-03");
        // Still draft before OK.
        assert_eq!(h.state().changes, 0);

        click_key(&mut h, "tp-basic/popup/confirm");
        assert!(!has_live_key(&h, "tp-basic/popup"));
        assert_eq!(h.state().changes, 1);
        assert_eq!(h.state().committed, Some(TimeValue::new(1, 2, 3)));
        assert_eq!(text_of(&h, "tp-basic/display"), "01:02:03");
        h.assert_no_sticky_mouse_focus();
        assert!(h.next_wake().is_none(), "must settle to 0-FPS idle");
    }

    #[test]
    fn arrow_control_steps_and_wraps_skipping_disabled_slots() {
        #[derive(Default)]
        struct State {
            committed: Option<TimeValue>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-arrow")
                        .arrow_control(true)
                        .default_value(TimeValue::new(23, 0, 0))
                        .disabled_hours(|_| vec![0, 1])
                        .on_change_handler(|s, val, _| {
                            s.downcast::<State>().committed = val;
                        })
                        .build(cx),
                )
            },
            (480.0, 420.0),
        );
        h.set_motion(false);
        click_key(&mut h, "tp-arrow/trigger");
        // From 23, arrow-down wraps past disabled 0 and 1 to 2.
        click_key(&mut h, "tp-arrow/popup/start-hours/arrow-down");
        // Minute arrow-up wraps from 0 to 59.
        click_key(&mut h, "tp-arrow/popup/start-minutes/arrow-up");
        click_key(&mut h, "tp-arrow/popup/confirm");

        assert_eq!(h.state().committed, Some(TimeValue::new(2, 59, 0)));
        assert_eq!(text_of(&h, "tp-arrow/display"), "02:59:00");
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn disabled_hours_minutes_seconds_block_clicks_and_clamp() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-limit")
                        .arrow_control(true)
                        .default_value(TimeValue::new(18, 30, 0))
                        .disabled_hours(|_| (0..=16).chain(19..=23).collect())
                        .disabled_minutes(|hour, _| match hour {
                            17 => (0..=29).collect(),
                            18 => (31..=59).collect(),
                            _ => Vec::new(),
                        })
                        .disabled_seconds(|hour, minute, _| {
                            if hour == 18 && minute == 30 {
                                (1..=59).collect()
                            } else {
                                Vec::new()
                            }
                        })
                        .build(cx),
                )
            },
            (480.0, 420.0),
        );
        h.set_motion(false);
        click_key(&mut h, "tp-limit/trigger");

        // Second 1 at 18:30 is disabled, so stepping wraps back to 0.
        click_key(&mut h, "tp-limit/popup/start-seconds/arrow-down");
        assert_eq!(text_of(&h, "tp-limit/display"), "18:30:00");

        // Stepping hour up from 18 goes to 17 (minute 30 is allowed at 17).
        click_key(&mut h, "tp-limit/popup/start-hours/arrow-up");
        assert_eq!(text_of(&h, "tp-limit/display"), "17:30:00");

        // Stepping hour up again wraps past disabled 0..=16 to 18.
        click_key(&mut h, "tp-limit/popup/start-hours/arrow-up");
        assert_eq!(text_of(&h, "tp-limit/display"), "18:30:00");

        // Clicking confirm commits valid 18:30:00.
        click_key(&mut h, "tp-limit/popup/confirm");
        assert!(!has_live_key(&h, "tp-limit/popup"));
    }

    #[test]
    fn range_selection_confirm_and_cancel_revert() {
        #[derive(Default)]
        struct State {
            committed: Option<(TimeValue, TimeValue)>,
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-range")
                        .is_range(true)
                        .arrow_control(true)
                        .range_separator("To")
                        .default_range_value((
                            TimeValue::new(8, 40, 0),
                            TimeValue::new(9, 40, 0),
                        ))
                        .on_range_change_handler(|s, val, _| {
                            let st = s.downcast::<State>();
                            st.committed = val;
                            st.changes += 1;
                        })
                        .build(cx),
                )
            },
            (560.0, 440.0),
        );
        h.set_motion(false);
        assert_eq!(text_of(&h, "tp-range/display-start"), "08:40:00");
        assert_eq!(text_of(&h, "tp-range/display-end"), "09:40:00");

        // Open, change start hour to 07, then Cancel -> reverts!
        click_key(&mut h, "tp-range/trigger");
        click_key(&mut h, "tp-range/popup/start-hours/arrow-up");
        assert_eq!(text_of(&h, "tp-range/display-start"), "07:40:00");
        click_key(&mut h, "tp-range/popup/cancel");
        assert!(!has_live_key(&h, "tp-range/popup"));
        assert_eq!(h.state().changes, 0);
        assert_eq!(text_of(&h, "tp-range/display-start"), "08:40:00");

        // Open again, decrement start hour to 07, increment end hour to 10, then OK -> commits!
        click_key(&mut h, "tp-range/trigger");
        click_key(&mut h, "tp-range/popup/start-hours/arrow-up");
        click_key(&mut h, "tp-range/popup/end-hours/arrow-down");
        click_key(&mut h, "tp-range/popup/confirm");

        assert_eq!(h.state().changes, 1);
        assert_eq!(
            h.state().committed,
            Some((TimeValue::new(7, 40, 0), TimeValue::new(10, 40, 0)))
        );
        assert_eq!(text_of(&h, "tp-range/display-start"), "07:40:00");
        assert_eq!(text_of(&h, "tp-range/display-end"), "10:40:00");
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn clearable_resets_value_without_reopening_popup() {
        #[derive(Default)]
        struct State {
            last: Option<TimeValue>,
        }

        let clear_count = Rc::new(Cell::new(0usize));
        let cc = Rc::clone(&clear_count);
        let mut h = RuneTestHarness::new(
            State::default(),
            move |_, cx| {
                let cc_cb = Rc::clone(&cc);
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-clr")
                        .clearable(true)
                        .default_value(TimeValue::new(12, 30, 0))
                        .on_change_handler(|s, val, _| {
                            s.downcast::<State>().last = val;
                        })
                        .on_clear_any(move |_| {
                            cc_cb.set(cc_cb.get() + 1);
                        })
                        .build(cx),
                )
            },
            (400.0, 200.0),
        );
        h.set_motion(false);
        assert!(!has_live_key(&h, "tp-clr/clear"), "clear button must be hidden at rest");
        let (trig_rect, _) = h.presented("tp-clr/trigger").expect("trigger rect");
        h.move_to(
            trig_rect[0] + trig_rect[2] * 0.5,
            trig_rect[1] + trig_rect[3] * 0.5,
        );
        assert!(has_live_key(&h, "tp-clr/clear"), "clear button must appear on hover");
        click_key(&mut h, "tp-clr/clear");
        assert!(!has_live_key(&h, "tp-clr/popup"));
        assert!(!has_live_key(&h, "tp-clr/clear"));
        assert_eq!(clear_count.get(), 1);
        assert_eq!(h.state().last, None);
        assert_eq!(text_of(&h, "tp-clr/display"), "Select time");
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn keyboard_escape_closes_reverts_and_returns_focus_to_trigger() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    TimePicker::new("tp-kb")
                        .arrow_control(true)
                        .default_value(TimeValue::new(10, 0, 0))
                        .build(cx),
                )
            },
            (480.0, 420.0),
        );
        h.set_motion(false);

        h.press_key(Key::Tab);
        assert_eq!(h.runtime().presented_focus_key(), Some("tp-kb/trigger"));
        h.press_key(Key::Enter);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_live_key(&h, "tp-kb/popup"));

        // Edit draft via arrow key on trigger.
        h.press_key(Key::Down);
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(text_of(&h, "tp-kb/display"), "11:00:00");

        // Escape reverts draft and returns focus to trigger.
        h.press_key(Key::Escape);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(!has_live_key(&h, "tp-kb/popup"));
        assert_eq!(text_of(&h, "tp-kb/display"), "10:00:00");
        h.assert_focus_returned("tp-kb/trigger");
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn locale_lazy_placeholders_and_footer_switch_zh_cn() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(TimePicker::new("tp-loc").build(cx))
            },
            (480.0, 420.0),
        );
        h.set_motion(false);
        assert_eq!(text_of(&h, "tp-loc/display"), "Select time");

        h.set_locale(ElLocale::zh_cn());
        assert_eq!(text_of(&h, "tp-loc/display"), "选择时间");
        click_key(&mut h, "tp-loc/trigger");
        assert_eq!(label_or_text_of(&h, "tp-loc/popup/cancel"), "取消");
        assert_eq!(label_or_text_of(&h, "tp-loc/popup/confirm"), "确定");
    }

    #[test]
    fn store_gc_reclaims_unmounted_picker_and_idle_stays_zero_fps() {
        let mut h = RuneTestHarness::new(
            true,
            |mounted, cx| {
                let mut root = col().w_full().padding(16.0);
                if *mounted {
                    root = root.child(
                        TimePicker::new("tp-gc")
                            .default_value(TimeValue::new(9, 15, 0))
                            .build(cx),
                    );
                }
                root
            },
            (400.0, 320.0),
        );
        h.set_motion(false);
        assert!(h.store().active_entry_count() > 0);
        assert!(h.next_wake().is_none());
        h.assert_no_duplicate_keys();

        *h.state_mut() = false;
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(0);
    }
}
