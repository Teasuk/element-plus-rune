//! Element Plus `2.14.10` `TimeSelect` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/time-select/src/{time-select.ts,time-select.vue,utils.ts}`
//! and `.ref/element-plus/packages/theme-chalk/src/time-select.scss`.
//!
//! Built strictly on canonical `ep_primitives::primitives`:
//! - [`FieldChrome`] for 4-variant trigger chrome, focus ring, and disabled/status tokens.
//! - [`FieldClearButton`] for clearable selection reset with focus preservation on press.
//! - [`PopperFrame`] (`role="listbox"`) for elevated overlay card, placement, arrow,
//!   instant hover propagation (`Anim::INSTANT`), Escape handling, and focus return.
//! - [`PopupDismiss::attach_outside_press`] for passive non-modal outside-press dismissal
//!   protecting the trigger bounding box.
//! - [`MenuSurfaceCard`] (standalone [`TimeSelect::build_options_card`]) and
//!   [`MenuRow`] / [`MenuRowPalette::option`] for instant-hover option rows (`Spring::NONE` +
//!   `Anim::INSTANT`, silent hover via `update_in_place_silent` + `tx.live_only()`).
//! - [`PopupSearchBox`] when `editable == true` (mirroring `:filterable="editable"`).
//! - [`build_overlay_scrollbar_track`] (`OverlayScrollbar`) for smooth popup scrolling.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Cursor, El, HasPopup, Key, KeyHandler, Live, ScrollPos, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_DOWN, ARROW_UP, CIRCLE_CLOSE, CLOCK};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, MenuFocusState, MenuKeyOutcome, MenuNavItem,
    MenuNavKind, MenuRow, MenuRowPalette, MenuSurfaceCard, OverlayScrollBarInsets,
    OverlayScrollBarStyle, PartModifiers, PopperFrame, PopupDismiss, PopupSearchBox,
    PopupWidthMode, ScrollBarConfig, ScrollBarVisibility, attach_menu_kb_pointer_exit,
    build_overlay_scrollbar_track, first_enabled_id, get_or_init_overlay_scrollbar_handles,
    handle_menu_key,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::calendar::TimeValue;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement, ValidateStatus, Variant};

/// Default start time matching Element Plus `DEFAULT_START`.
pub const DEFAULT_TIME_SELECT_START: &str = "09:00";
/// Default end time matching Element Plus `DEFAULT_END`.
pub const DEFAULT_TIME_SELECT_END: &str = "18:00";
/// Default step interval matching Element Plus `DEFAULT_STEP`.
pub const DEFAULT_TIME_SELECT_STEP: &str = "00:30";
/// Default display format matching Element Plus `timeSelectProps.format`.
pub const DEFAULT_TIME_SELECT_FORMAT: &str = "HH:mm";
/// Default dropdown maximum height matching `.time-select .el-picker-panel__content` (`200px`).
pub const DEFAULT_TIME_SELECT_MAX_HEIGHT: f32 = 200.0;

const TIME_SELECT_POPUP_GAP: f32 = 6.0;
const TIME_SELECT_PLAIN_POPUP_GAP: f32 = 4.0;
const TIME_SELECT_FALLBACK_WIDTH: f32 = 240.0;
const TIME_SELECT_MAX_GENERATED_SLOTS: usize = 2_880;

/// Callback invoked when the selected formatted time string changes (empty string on clear).
pub type TimeSelectChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when the dropdown open state changes.
pub type TimeSelectOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Callback invoked on trigger focus or blur transitions.
pub type TimeSelectFocusFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;

/// Semantic sub-parts of [`TimeSelect`] customizable via [`PartModifiers<TimeSelectPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeSelectPart {
    Root,
    Trigger,
    Prefix,
    Value,
    Suffix,
    ClearButton,
    Popup,
    Search,
    List,
    OptionRow,
}

/// Generated time slot entry inside [`TimeSelect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeSelectOption {
    /// Formatted label and selection value according to `format` (e.g. `"09:30"` or `"09:30 AM"`).
    pub value: String,
    /// Canonical 24-hour `HH:mm` slot value used for range comparisons.
    pub raw_value: String,
    /// Wall-clock [`TimeValue`] (`hour`, `minute`, `second: 0`).
    pub time: TimeValue,
    /// Whether this slot is disabled by `min_time` or `max_time`.
    pub disabled: bool,
}

impl MenuNavItem for TimeSelectOption {
    fn nav_id(&self) -> &str {
        &self.raw_value
    }

    fn nav_disabled(&self) -> bool {
        self.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

/// Uncontrolled runtime state stored per `(cx.scope(), key)` in [`WidgetStore`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TimeSelectState {
    initialized: bool,
    open: bool,
    value: Option<String>,
    filter_query: String,
}

/// Per-instance window-space trigger rect shared with [`PopupDismiss::attach_outside_press`].
#[derive(Clone)]
struct TriggerRectLive(Live<[f32; 4]>);

impl Default for TriggerRectLive {
    fn default() -> Self {
        Self(Live::new([0.0; 4]))
    }
}

#[derive(Clone, Copy)]
struct TimeSelectMetrics {
    min_h: f32,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    font_size: f32,
    line_height: f32,
    icon_size: f32,
    option_h: f32,
    option_px: f32,
    menu_py: f32,
}

fn time_select_metrics(theme: &ElTheme, size: ComponentSize) -> TimeSelectMetrics {
    match size {
        ComponentSize::Large => TimeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Large),
            pad_x: 15.0,
            pad_y: 4.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            icon_size: 14.0,
            option_h: (theme.components.select_option_height + 4.0).max(36.0),
            option_px: 12.0,
            menu_py: 5.0,
        },
        ComponentSize::Default => TimeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Default),
            pad_x: 11.0,
            pad_y: 3.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            icon_size: 14.0,
            option_h: theme.components.select_option_height.max(32.0),
            option_px: 12.0,
            menu_py: 5.0,
        },
        ComponentSize::Small => TimeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Small),
            pad_x: 7.0,
            pad_y: 2.0,
            gap: 4.0,
            font_size: theme.font_size_extra_small,
            line_height: 20.0,
            icon_size: 12.0,
            option_h: 28.0,
            option_px: 10.0,
            menu_py: 4.0,
        },
    }
}

/// Parses a leading signed integer like JavaScript `Number.parseInt(s, 10)`.
fn parse_leading_i32(s: &str) -> Option<i32> {
    let trimmed = s.trim_start();
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut end = usize::from(matches!(bytes[0], b'+' | b'-'));
    let digits_start = end;
    while end < bytes.len() && bytes[end].is_ascii_digit() {
        end += 1;
    }
    if end == digits_start {
        return None;
    }
    trimmed[..end].parse::<i32>().ok()
}

/// Parses a wall-clock time string (`"HH:mm"`, `"HH:mm:ss"`, `"hh:mm A"`, etc.) into raw
/// `(hours, minutes)` matching Element Plus `time-select/src/utils.ts` (`parseTime`).
///
/// Negative values are preserved so callers can reject them and fall back to defaults.
pub fn parse_time_hm(raw: &str) -> Option<(i32, i32)> {
    let mut parts = raw.split(':');
    let h_part = parts.next()?;
    let m_part = parts.next()?;
    let mut hours = parse_leading_i32(h_part)?;
    let minutes = parse_leading_i32(m_part)?;

    let upper = raw.to_ascii_uppercase();
    if upper.contains("AM") && hours == 12 {
        hours = 0;
    } else if upper.contains("PM") && hours >= 1 && hours != 12 {
        hours += 12;
    }
    Some((hours, minutes))
}

fn validate_or_default(raw: &str, default_raw: &str, allow_zero: bool) -> (i32, i32) {
    if let Some((h, m)) = parse_time_hm(raw)
        && h >= 0
        && m >= 0
        && (allow_zero || h != 0 || m != 0)
    {
        let total = h.saturating_mul(60).saturating_add(m);
        return (total / 60, total % 60);
    }
    let (dh, dm) = parse_time_hm(default_raw).unwrap_or((0, 30));
    let total = dh.saturating_mul(60).saturating_add(dm);
    (total / 60, total % 60)
}

fn format_raw_hm(hours: i32, minutes: i32) -> String {
    format!("{hours:02}:{minutes:02}")
}

/// Formats a [`TimeValue`] using dayjs-compatible time pattern tokens (`HH`, `H`, `hh`, `h`,
/// `mm`, `m`, `ss`, `s`, `A`, `a`, and bracketed escapes like `[at]`).
pub fn format_time_select_value(time: TimeValue, format: &str) -> String {
    let mut out = String::with_capacity(format.len() + 4);
    let bytes = format.as_bytes();
    let mut i = 0usize;
    let is_pm = time.hour >= 12;
    let h12 = match time.hour % 12 {
        0 => 12,
        h => h,
    };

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
            out.push_str(&format!("{:02}", time.hour));
            i += 2;
        } else if rest.starts_with('H') {
            out.push_str(&time.hour.to_string());
            i += 1;
        } else if rest.starts_with("hh") {
            out.push_str(&format!("{h12:02}"));
            i += 2;
        } else if rest.starts_with('h') {
            out.push_str(&h12.to_string());
            i += 1;
        } else if rest.starts_with("mm") {
            out.push_str(&format!("{:02}", time.minute));
            i += 2;
        } else if rest.starts_with('m') {
            out.push_str(&time.minute.to_string());
            i += 1;
        } else if rest.starts_with("ss") {
            out.push_str(&format!("{:02}", time.second));
            i += 2;
        } else if rest.starts_with('s') {
            out.push_str(&time.second.to_string());
            i += 1;
        } else if rest.starts_with('A') {
            out.push_str(if is_pm { "PM" } else { "AM" });
            i += 1;
        } else if rest.starts_with('a') {
            out.push_str(if is_pm { "pm" } else { "am" });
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

/// Generates time option slots matching Element Plus `time-select.vue` (`items` computed).
///
/// - Invalid/negative `start`, `end`, or `step` (plus `00:00` step) fall back to defaults.
/// - Any slot `<= min_time` or `>= max_time` is marked `disabled: true`.
/// - When `include_end_time` is `true`, `end` is appended if not already generated.
pub fn generate_time_select_options(
    start: &str,
    end: &str,
    step: &str,
    format: &str,
    min_time: Option<&str>,
    max_time: Option<&str>,
    include_end_time: bool,
) -> Vec<TimeSelectOption> {
    let (sh, sm) = validate_or_default(start, DEFAULT_TIME_SELECT_START, true);
    let (eh, em) = validate_or_default(end, DEFAULT_TIME_SELECT_END, true);
    let (th, tm) = validate_or_default(step, DEFAULT_TIME_SELECT_STEP, false);

    let start_mins = sh * 60 + sm;
    let end_mins = eh * 60 + em;
    let step_mins = (th * 60 + tm).max(1);
    let end_raw = format_raw_hm(eh, em);

    let min_mins = min_time
        .filter(|s| !s.trim().is_empty())
        .and_then(parse_time_hm)
        .filter(|&(h, m)| h >= 0 && m >= 0)
        .map(|(h, m)| h * 60 + m);
    let max_mins = max_time
        .filter(|s| !s.trim().is_empty())
        .and_then(parse_time_hm)
        .filter(|&(h, m)| h >= 0 && m >= 0)
        .map(|(h, m)| h * 60 + m);

    let push_slot = |out: &mut Vec<TimeSelectOption>, mins: i32| {
        let h = mins / 60;
        let m = mins % 60;
        let raw_value = format_raw_hm(h, m);
        let time = TimeValue::new(h.rem_euclid(24) as u8, m.rem_euclid(60) as u8, 0);
        let value = format_time_select_value(time, format);
        let disabled = min_mins.is_some_and(|mn| mins <= mn)
            || max_mins.is_some_and(|mx| mins >= mx);
        out.push(TimeSelectOption {
            value,
            raw_value,
            time,
            disabled,
        });
    };

    let mut out = Vec::new();
    let mut cur = start_mins;
    while cur <= end_mins && out.len() < TIME_SELECT_MAX_GENERATED_SLOTS {
        push_slot(&mut out, cur);
        cur = cur.saturating_add(step_mins);
    }

    if include_end_time && out.last().is_none_or(|last| last.raw_value != end_raw) {
        push_slot(&mut out, end_mins);
    }

    out
}

/// Element Plus `2.14.10` `TimeSelect` builder (`<el-time-select>`).
pub struct TimeSelect {
    key: String,
    value: Option<Option<String>>,
    default_value: Option<String>,
    start: String,
    end: String,
    step: String,
    min_time: Option<String>,
    max_time: Option<String>,
    format: String,
    include_end_time: bool,
    clearable: bool,
    editable: bool,
    disabled: Option<bool>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    effect: Effect,
    name: Option<String>,
    prefix_icon: Option<IconSource>,
    clear_icon: IconSource,
    placeholder: Option<String>,
    no_match_text: Option<String>,
    no_data_text: Option<String>,
    empty_values: Vec<String>,
    width: Option<f32>,
    fit_input_width: bool,
    placement: Placement,
    max_height: Option<f32>,
    open: Option<bool>,
    show_arrow: bool,
    on_change: Option<TimeSelectChangeFn>,
    on_clear: Option<TxHandler>,
    on_open_change: Option<TimeSelectOpenChangeFn>,
    on_focus: Option<TimeSelectFocusFn>,
    on_blur: Option<TimeSelectFocusFn>,
    parts: PartModifiers<TimeSelectPart>,
}

impl TimeSelect {
    /// Creates a new [`TimeSelect`] keyed at `key` with Element Plus `2.14.10` defaults.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: None,
            default_value: None,
            start: DEFAULT_TIME_SELECT_START.into(),
            end: DEFAULT_TIME_SELECT_END.into(),
            step: DEFAULT_TIME_SELECT_STEP.into(),
            min_time: None,
            max_time: None,
            format: DEFAULT_TIME_SELECT_FORMAT.into(),
            include_end_time: false,
            clearable: true,
            editable: true,
            disabled: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            effect: Effect::Light,
            name: None,
            prefix_icon: Some(IconSource::from(&CLOCK)),
            clear_icon: IconSource::from(&CIRCLE_CLOSE),
            placeholder: None,
            no_match_text: None,
            no_data_text: None,
            empty_values: vec![String::new()],
            width: None,
            fit_input_width: false,
            placement: Placement::BottomStart,
            max_height: None,
            open: None,
            show_arrow: true,
            on_change: None,
            on_clear: None,
            on_open_change: None,
            on_focus: None,
            on_blur: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets controlled value (`Some(value)`).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sets optional controlled value (`Some(None)` = explicitly empty controlled).
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = Some(value);
        self
    }

    /// Seeds uncontrolled initial value stored in [`WidgetStore`].
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets range start time (default `"09:00"`).
    pub fn start(mut self, start: impl Into<String>) -> Self {
        self.start = start.into();
        self
    }

    /// Sets range end time (default `"18:00"`).
    pub fn end(mut self, end: impl Into<String>) -> Self {
        self.end = end.into();
        self
    }

    /// Sets step interval between time slots (default `"00:30"`).
    pub fn step(mut self, step: impl Into<String>) -> Self {
        self.step = step.into();
        self
    }

    /// Disables every option at or before `min_time`.
    pub fn min_time(mut self, min_time: impl Into<String>) -> Self {
        self.min_time = Some(min_time.into());
        self
    }

    /// Optional `min_time` bound (`None` removes the lower bound).
    pub fn min_time_opt(mut self, min_time: Option<String>) -> Self {
        self.min_time = min_time;
        self
    }

    /// Disables every option at or after `max_time`.
    pub fn max_time(mut self, max_time: impl Into<String>) -> Self {
        self.max_time = Some(max_time.into());
        self
    }

    /// Optional `max_time` bound (`None` removes the upper bound).
    pub fn max_time_opt(mut self, max_time: Option<String>) -> Self {
        self.max_time = max_time;
        self
    }

    /// Sets dayjs-style time format pattern (default `"HH:mm"`).
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = format.into();
        self
    }

    /// Whether `end` is appended when not aligned with `step` (default `false`).
    pub fn include_end_time(mut self, include: bool) -> Self {
        self.include_end_time = include;
        self
    }

    /// Whether to display the [`FieldClearButton`] when a non-empty value is selected (default `true`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Whether the dropdown includes a live filter input ([`PopupSearchBox`], default `true`).
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Explicitly sets disabled state (takes priority over enclosing `Form` disabled scope).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Overrides component size (`Large` 40px, `Default` 32px, `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets [`FieldChrome`] variant (`Outlined` default).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets explicit validation status (`Error`, `Warning`, `Success`).
    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    /// Sets popper visual effect (`Light` default).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Sets native form field `name` metadata (accessible description / debugging).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets a custom leading prefix icon (default official Element Plus `CLOCK`).
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix_icon = Some(icon.into());
        self
    }

    /// Hides the leading prefix icon.
    pub fn no_prefix_icon(mut self) -> Self {
        self.prefix_icon = None;
        self
    }

    /// Sets a custom clear button icon (default official Element Plus `CIRCLE_CLOSE`).
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = icon.into();
        self
    }

    /// Overrides placeholder text (lazy fallback: `cx.locale().datepicker.select_time`).
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Optional placeholder override (`None` resolves lazily from `cx.locale().datepicker.select_time`).
    pub fn placeholder_opt(mut self, text: Option<String>) -> Self {
        self.placeholder = text;
        self
    }

    /// Overrides no-match text when filtering yields zero results.
    pub fn no_match_text(mut self, text: impl Into<String>) -> Self {
        self.no_match_text = Some(text.into());
        self
    }

    /// Overrides empty-data text when no time options are generated.
    pub fn no_data_text(mut self, text: impl Into<String>) -> Self {
        self.no_data_text = Some(text.into());
        self
    }

    /// Configures sentinel strings treated as empty values (default `[""]`).
    pub fn empty_values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.empty_values = values.into_iter().collect();
        self
    }

    /// Fixes explicit trigger width in logical points (otherwise `.w_fit().min_w(160.0)`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(60.0));
        self
    }

    /// Forces the dropdown width to match the trigger width exactly.
    pub fn fit_input_width(mut self, fit: bool) -> Self {
        self.fit_input_width = fit;
        self
    }

    /// Sets popper placement relative to trigger (default [`Placement::BottomStart`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Overrides maximum dropdown list height (default `200.0`).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(60.0));
        self
    }

    /// Controls popup open state explicitly (`None` uses uncontrolled `WidgetStore`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets optional controlled popup open state.
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Controls whether the S-curve pointer arrow is rendered on the popup (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Typed value change callback.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased value change callback.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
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

    /// Typed open-state change callback.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, _| {
            f(s.downcast::<S>(), open);
        }));
        self
    }

    /// State-erased open-state change callback.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Typed focus callback.
    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_focus = Some(Rc::new(move |s: StateAccess<'_>, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased focus callback.
    pub fn on_focus_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_focus = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    /// Typed blur callback.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_blur = Some(Rc::new(move |s: StateAccess<'_>, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased blur callback.
    pub fn on_blur_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_blur = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    /// Attaches a [`PartModifiers<TimeSelectPart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<TimeSelectPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`TimeSelectPart`].
    pub fn map_part(
        mut self,
        part: TimeSelectPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds a standalone option list card using [`MenuSurfaceCard`] (instant hover, no anchor).
    pub fn build_options_card(&self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = time_select_metrics(theme, size);
        let state = read_or_seed_state(
            cx.store(),
            cx.scope(),
            &self.key,
            self.default_value.as_deref(),
        );
        let selected = self
            .value
            .as_ref()
            .and_then(|v| v.as_deref())
            .or_else(|| (self.value.is_none()).then_some(state.value.as_deref()).flatten());
        let options = generate_time_select_options(
            &self.start,
            &self.end,
            &self.step,
            &self.format,
            self.min_time.as_deref(),
            self.max_time.as_deref(),
            self.include_end_time,
        );
        let max_h = self.max_height.unwrap_or(DEFAULT_TIME_SELECT_MAX_HEIGHT);
        let mut card = MenuSurfaceCard::new(format!("{}/menu-card", self.key))
            .min_width(self.width.unwrap_or(TIME_SELECT_FALLBACK_WIDTH))
            .max_height(max_h)
            .py(metrics.menu_py)
            .gap(0.0)
            .swallow_press(true);
        for opt in options {
            let is_selected = selected.is_some_and(|cur| cur == opt.value);
            let pal = MenuRowPalette::option(theme, is_selected, opt.disabled);
            let fg = pal.resolved_fg(false);
            let font = time_option_font(theme, metrics, is_selected);
            card = card.child(
                MenuRow::new(format!("{}/card-opt-{}", self.key, opt.raw_value), pal)
                    .role("option")
                    .label(opt.value.clone())
                    .height(metrics.option_h)
                    .px(metrics.option_px)
                    .radius(0.0)
                    .clip_x(true)
                    .disabled(opt.disabled)
                    .a11y_selected(is_selected)
                    .focusable(false)
                    .focus_ring_width(0.0)
                    .child(
                        text(opt.value)
                            .font(font)
                            .color(fg)
                            .truncate()
                            .shrink_by(0.0)
                            .clip_x(),
                    )
                    .build(theme),
            );
        }
        card.build(theme)
    }

    /// Builds the interactive `TimeSelect` widget against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = self.disabled.unwrap_or_else(|| cx.field_disabled());
        let metrics = time_select_metrics(theme, size);

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let focus_key = format!("{key}/focus");
        let search_key = format!("{key}/search");
        let rect_key = format!("{key}/trig-rect");
        let open_controlled = self.open.is_some();
        let value_controlled = self.value.is_some();

        let state = read_or_seed_state(&store, &scope, &key, self.default_value.as_deref());
        let is_open = !disabled && self.open.unwrap_or(state.open);

        let current_value: Option<String> = self
            .value
            .clone()
            .unwrap_or_else(|| state.value.clone());
        let has_value = current_value
            .as_deref()
            .is_some_and(|v| !self.empty_values.iter().any(|e| e == v));

        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| locale.datepicker.select_time.clone());
        let no_match_text = self
            .no_match_text
            .clone()
            .unwrap_or_else(|| locale.select.no_match.clone());
        let no_data_text = self
            .no_data_text
            .clone()
            .unwrap_or_else(|| locale.select.no_data.clone());
        let clear_label = locale.common.clear.clone();
        let search_placeholder = locale.common.search.clone();

        let all_options = generate_time_select_options(
            &self.start,
            &self.end,
            &self.step,
            &self.format,
            self.min_time.as_deref(),
            self.max_time.as_deref(),
            self.include_end_time,
        );
        let visible_options = filter_options(&all_options, &state.filter_query, self.editable);

        let cfg = TimeSelectConfig {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            focus_key: focus_key.clone(),
            value_controlled,
            open_controlled,
            on_change: self.on_change.clone(),
            on_open_change: self.on_open_change.clone(),
        };

        let close_handler = make_close_handler(cfg.clone());
        let escape_close = {
            let ch = close_handler.clone();
            let ret_key = trigger_key.clone();
            TxHandler::from_erased(move |s, tx| {
                ch.call(s, tx);
                tx.focus(&ret_key, false);
            })
        };
        let toggle_handler = make_toggle_handler(cfg.clone(), is_open);

        // --- Display value / placeholder (tabular numerals) ---
        let display_font = theme.font_tabular(metrics.font_size).lh(metrics.line_height);
        let display_el = if has_value && let Some(val) = current_value.as_deref() {
            text(val.to_owned())
                .font(display_font)
                .color(if disabled {
                    theme.disabled_text_color
                } else {
                    theme.components.input_text_color
                })
                .truncate()
                .shrink_by(0.0)
                .clip_x()
        } else {
            text(placeholder.clone())
                .font(TextStyle::new(metrics.font_size, 400.0).lh(metrics.line_height))
                .color(theme.text_color_placeholder)
                .truncate()
                .shrink_by(0.0)
                .clip_x()
        };
        let display_el = self.parts.apply_part(TimeSelectPart::Value, display_el, theme);

        // --- Suffix (FieldClearButton + ArrowUp/ArrowDown) ---
        let mut suffix_row = row().gap(4.0).center_y();
        if self.clearable && has_value && !disabled {
            let clear_cfg = cfg.clone();
            let on_clear = self.on_clear.clone();
            let clr = FieldClearButton::new(format!("{key}/clear"), clear_label)
                .icon(self.clear_icon)
                .icon_size(metrics.icon_size)
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    clear_time_value(&clear_cfg, &mut s, tx);
                    if let Some(cb) = &on_clear {
                        cb.call(s, tx);
                    }
                }))
                .build(cx);
            let clr = self.parts.apply_part(TimeSelectPart::ClearButton, clr, theme);
            suffix_row = suffix_row.child(clr);
        }
        let chevron = if is_open { &ARROW_UP } else { &ARROW_DOWN };
        suffix_row = suffix_row.child(
            ElIcon::new(chevron)
                .size(metrics.icon_size)
                .color(if disabled {
                    theme.disabled_text_color
                } else {
                    theme.text_color_placeholder
                })
                .build(cx),
        );
        let suffix_el = self.parts.apply_part(TimeSelectPart::Suffix, suffix_row, theme);

        // --- Trigger shell (FieldChrome) ---
        let mut inner_row = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(match &self.name {
                Some(n) if !n.is_empty() => format!("{n} {placeholder}"),
                _ => placeholder.clone(),
            })
            .has_popup(HasPopup::Listbox)
            .expanded(is_open)
            .min_h(metrics.min_h)
            .px(metrics.pad_x)
            .py(metrics.pad_y)
            .gap(metrics.gap)
            .center_y()
            .focusable(!disabled)
            .keyboard_focus_only();

        inner_row = if let Some(w) = self.width {
            inner_row.w(w)
        } else {
            inner_row.w_fit().min_w(160.0)
        };

        if let Some(prefix_src) = self.prefix_icon {
            let prefix_el = el()
                .shrink_by(0.0)
                .center_y()
                .color(FieldChrome::affix_color(theme, status, disabled))
                .child(
                    prefix_src.render(
                        cx,
                        metrics.icon_size,
                        FieldChrome::affix_color(theme, status, disabled),
                    ),
                );
            inner_row =
                inner_row.child(self.parts.apply_part(TimeSelectPart::Prefix, prefix_el, theme));
        }

        inner_row = inner_row
            .child(display_el.grow(1.0).min_w(0.0))
            .child(suffix_el.shrink_by(0.0));

        let mut trigger_el = FieldChrome::new(key.clone())
            .variant(self.variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .focused_opt(if is_open { Some(true) } else { None })
            .apply(inner_row, cx);

        if disabled {
            trigger_el = trigger_el.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let kb_open = build_trigger_key_handler(
                is_open,
                current_value.clone(),
                visible_options.clone(),
                cfg.clone(),
                escape_close.clone(),
            );
            trigger_el = trigger_el
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.0))
                .chain_on_press(toggle_handler)
                .chain_on_key_handler(kb_open);
            if self.on_focus.is_some() || self.on_blur.is_some() {
                let on_focus = self.on_focus.clone();
                let on_blur = self.on_blur.clone();
                trigger_el =
                    trigger_el.chain_on_focus_change_handler(BoolHandler::from_erased(
                        move |s, focused, tx| {
                            if focused {
                                if let Some(cb) = &on_focus {
                                    cb(s, tx);
                                }
                            } else if let Some(cb) = &on_blur {
                                cb(s, tx);
                            }
                        },
                    ));
            }
        }

        // Compose trigger-rect tracking (`PopupDismiss::attach_outside_press`) and trigger-width
        // measurement (`PopperFrame::MinTrigger` / `MatchTrigger`) into one `on_layout_any`.
        let trigger_rect_live = store
            .get_or_insert_with::<TriggerRectLive>(&scope, &rect_key, TriggerRectLive::default)
            .0;
        let _ = store.trigger_width(&scope, &trigger_key);
        let trig_rect_obs = trigger_rect_live.clone();
        let st_w = store.clone();
        let sc_w = scope.clone();
        let tk_w = trigger_key.clone();
        trigger_el = trigger_el.on_layout_any(move |rect, tx| {
            trig_rect_obs.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && st_w.set_trigger_width(&sc_w, &tk_w, rect[2]);
            if !(is_open && width_changed) {
                tx.live_only();
            }
        });
        trigger_el = self
            .parts
            .apply_part(TimeSelectPart::Trigger, trigger_el, theme);

        // --- Floating Dropdown Popup ---
        if is_open {
            let focus_state = store
                .get::<MenuFocusState>(&scope, &focus_key)
                .unwrap_or_default();
            let is_kb_mode = focus_state.is_keyboard_mode();
            let max_h = self.max_height.unwrap_or(DEFAULT_TIME_SELECT_MAX_HEIGHT);
            let is_dark_effect = self.effect == Effect::Dark;

            let mut popup_children: Vec<El> = Vec::new();

            if self.editable {
                let search_kb = build_search_key_handler(
                    visible_options.clone(),
                    cfg.clone(),
                    escape_close.clone(),
                );
                let on_clear_search = {
                    let st_c = store.clone();
                    let sc_c = scope.clone();
                    let k_c = key.clone();
                    let fk_c = focus_key.clone();
                    TxHandler::from_erased(move |_, _| {
                        st_c.update(&sc_c, &k_c, TimeSelectState::default, |st| {
                            st.filter_query.clear();
                        });
                        st_c.update(&sc_c, &fk_c, MenuFocusState::default, |f| {
                            f.kb_active_id = None;
                        });
                    })
                };
                let st_ime = store.clone();
                let sc_ime = scope.clone();
                let k_ime = key.clone();
                let fk_ime = focus_key.clone();

                let search_box = PopupSearchBox::new(
                    search_key,
                    state.filter_query.clone(),
                    search_placeholder,
                )
                .label(locale.common.search.clone())
                .clear_label(locale.common.clear.clone())
                .clear_focusable(false)
                .clear_preserve_focus(true)
                .preserve_focus_on_press(true)
                .on_key(search_kb)
                .on_escape(escape_close.clone())
                .on_clear(on_clear_search)
                .on_ime_commit(Rc::new(move |committed: &str, _| {
                    st_ime.update(&sc_ime, &k_ime, TimeSelectState::default, |st| {
                        st.filter_query.push_str(committed);
                    });
                    st_ime.update(&sc_ime, &fk_ime, MenuFocusState::default, |f| {
                        f.kb_active_id = None;
                    });
                    true
                }))
                .build(cx);

                let search_wrap = el()
                    .key(format!("{popup_key}/search-wrap"))
                    .w_full()
                    .px(8.0)
                    .pt(8.0)
                    .pb(6.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(search_box);
                popup_children.push(
                    self.parts
                        .apply_part(TimeSelectPart::Search, search_wrap, theme),
                );
            }

            let list_el = build_time_list(
                TimeListParams {
                    key: &key,
                    popup_key: &popup_key,
                    options: &visible_options,
                    has_query: !state.filter_query.trim().is_empty(),
                    has_source_options: !all_options.is_empty(),
                    no_match_text: &no_match_text,
                    no_data_text: &no_data_text,
                    current_value: current_value.as_deref(),
                    focus_state: &focus_state,
                    is_kb_mode,
                    is_dark_effect,
                    max_h,
                    metrics,
                    cfg: &cfg,
                    parts: &self.parts,
                },
                cx,
            );
            popup_children.push(self.parts.apply_part(TimeSelectPart::List, list_el, theme));

            let width_mode = if self.fit_input_width {
                PopupWidthMode::MatchTrigger
            } else {
                PopupWidthMode::MinTrigger
            };
            let popup_gap = if self.show_arrow {
                TIME_SELECT_POPUP_GAP
            } else {
                TIME_SELECT_PLAIN_POPUP_GAP
            };

            let mut popper = PopperFrame::new(popup_key.clone(), trigger_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .width_mode(width_mode)
                .fallback_width(self.width.unwrap_or(TIME_SELECT_FALLBACK_WIDTH))
                .padding(0.0)
                .child_gap(0.0)
                .role("listbox")
                .label(placeholder)
                .arrow(self.show_arrow)
                .swallow_press(true)
                .preserve_focus_on_press(true)
                .focus_return(trigger_key)
                .on_close(escape_close.clone())
                .children(popup_children);
            if is_dark_effect {
                popper = popper
                    .bg(theme.text_color_primary)
                    .border(1.0, theme.text_color_primary);
            }

            let mut card = popper.build(cx);
            let kb_popup = build_popup_key_handler(visible_options, cfg, escape_close);
            card = card.key_layer_handler(kb_popup);
            card = attach_menu_kb_pointer_exit(
                card,
                is_kb_mode,
                store.clone(),
                scope.clone(),
                focus_key,
                MenuFocusState::default,
                |f| f,
            );
            card = self.parts.apply_part(TimeSelectPart::Popup, card, theme);

            let trig_rect_chk = trigger_rect_live;
            let popup = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trig_rect_chk.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                close_handler,
            );
            cx.push_popup(popup);
        }

        let root = row()
            .key(format!("{key}/root"))
            .w_fit()
            .center_y()
            .child(trigger_el);
        let root = self.parts.apply_part(TimeSelectPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[derive(Clone)]
struct TimeSelectConfig {
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    value_controlled: bool,
    open_controlled: bool,
    on_change: Option<TimeSelectChangeFn>,
    on_open_change: Option<TimeSelectOpenChangeFn>,
}

fn read_or_seed_state(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    default_value: Option<&str>,
) -> TimeSelectState {
    if let Some(existing) = store.get::<TimeSelectState>(scope, key)
        && existing.initialized
    {
        return existing;
    }
    let seeded = TimeSelectState {
        initialized: true,
        open: false,
        value: default_value.map(str::to_owned),
        filter_query: String::new(),
    };
    store.set_silent(scope, key, seeded.clone());
    seeded
}

fn filter_options(
    options: &[TimeSelectOption],
    query: &str,
    editable: bool,
) -> Vec<TimeSelectOption> {
    let trimmed = query.trim();
    if !editable || trimmed.is_empty() {
        return options.to_vec();
    }
    let q_lower = trimmed.to_ascii_lowercase();
    options
        .iter()
        .filter(|opt| {
            opt.value.to_ascii_lowercase().contains(&q_lower)
                || opt.raw_value.to_ascii_lowercase().contains(&q_lower)
        })
        .cloned()
        .collect()
}

fn time_option_font(theme: &ElTheme, metrics: TimeSelectMetrics, is_selected: bool) -> TextStyle {
    if is_selected {
        TextStyle::new(metrics.font_size, 700.0)
            .lh(metrics.option_h)
            .features("'tnum' 1")
    } else {
        theme.font_tabular(metrics.font_size).lh(metrics.option_h)
    }
}

struct TimeListParams<'a> {
    key: &'a str,
    popup_key: &'a str,
    options: &'a [TimeSelectOption],
    has_query: bool,
    has_source_options: bool,
    no_match_text: &'a str,
    no_data_text: &'a str,
    current_value: Option<&'a str>,
    focus_state: &'a MenuFocusState,
    is_kb_mode: bool,
    is_dark_effect: bool,
    max_h: f32,
    metrics: TimeSelectMetrics,
    cfg: &'a TimeSelectConfig,
    parts: &'a PartModifiers<TimeSelectPart>,
}

fn build_time_list(p: TimeListParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let vp_key = format!("{}/list", p.popup_key);

    if p.options.is_empty() {
        let empty_msg = if p.has_query || p.has_source_options {
            p.no_match_text
        } else {
            p.no_data_text
        };
        return el()
            .key(format!("{}/empty", p.popup_key))
            .w_full()
            .py(12.0)
            .px(16.0)
            .center()
            .child(
                text(empty_msg.to_owned())
                    .font(theme.font_sm())
                    .color(if p.is_dark_effect {
                        theme.color_white.alpha(0.72)
                    } else {
                        theme.text_color_secondary
                    }),
            );
    }

    let mut list_col = col()
        .key(vp_key.clone())
        .w_full()
        .py(p.metrics.menu_py)
        .gap(0.0)
        .max_h(p.max_h)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

    for opt in p.options {
        let is_selected = p.current_value.is_some_and(|cur| cur == opt.value);
        let active = p.focus_state.is_row_active(0, &opt.raw_value);
        let mut pal = MenuRowPalette::option(theme, is_selected, opt.disabled);
        if p.is_dark_effect && !opt.disabled {
            if is_selected {
                pal.fg = theme.primary.light_3;
                pal.bg = theme.color_white.alpha(0.12);
                pal.active_bg = theme.color_white.alpha(0.18);
                pal.press_bg = theme.color_white.alpha(0.24);
            } else {
                pal.fg = theme.color_white;
                pal.active_bg = theme.color_white.alpha(0.12);
                pal.press_bg = theme.color_white.alpha(0.18);
            }
        }
        let fg = pal.resolved_fg(active);
        let font = time_option_font(theme, p.metrics, is_selected);

        let mut row_el = MenuRow::new(format!("{}/opt-{}", p.popup_key, opt.raw_value), pal)
            .role("option")
            .label(opt.value.clone())
            .height(p.metrics.option_h)
            .px(p.metrics.option_px)
            .radius(0.0)
            .clip_x(true)
            .active(active)
            .suppress_hover(p.is_kb_mode)
            .disabled(opt.disabled)
            .a11y_selected(is_selected)
            .focusable(false)
            .focus_ring_width(0.0)
            .preserve_focus_on_press(true)
            .child(
                text(opt.value.clone())
                    .font(font)
                    .color(fg)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
            )
            .build(theme);

        if !opt.disabled {
            let st_h = p.cfg.store.clone();
            let sc_h = p.cfg.scope.clone();
            let fk_h = p.cfg.focus_key.clone();
            let id_h = opt.raw_value.clone();
            row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside, tx| {
                    if inside {
                        let mut need_commit = false;
                        st_h.update_in_place_silent(
                            &sc_h,
                            &fk_h,
                            MenuFocusState::default,
                            |f| {
                                need_commit = f.on_row_hover_enter(0, &id_h, false, false).0;
                            },
                        );
                        if need_commit {
                            st_h.update(&sc_h, &fk_h, MenuFocusState::default, |_| {});
                            tx.instant();
                        } else {
                            tx.live_only();
                        }
                    } else {
                        st_h.update_in_place_silent(
                            &sc_h,
                            &fk_h,
                            MenuFocusState::default,
                            |f| {
                                f.on_row_hover_leave(&id_h);
                            },
                        );
                        tx.live_only();
                    }
                },
            ));

            let cfg_c = p.cfg.clone();
            let chosen = opt.value.clone();
            row_el = row_el.on_press(TxHandler::from_erased(move |mut s, tx| {
                apply_time_selection(&cfg_c, &chosen, &mut s, tx);
            }));
        }

        list_col = list_col.child(p.parts.apply_part(TimeSelectPart::OptionRow, row_el, theme));
    }

    let sb_key = format!("{}/sb", p.key);
    let sb_prefix = format!("{}/sb", p.popup_key);
    let handles = get_or_init_overlay_scrollbar_handles(&p.cfg.store, &p.cfg.scope, &sb_key);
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
    let h_sync = Rc::clone(&handles);
    let vp = list_col
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .chain_scroll_offset(move |pos: ScrollPos| h_sync.sync(pos));

    let h_hov = Rc::clone(&handles);
    el().key(format!("{}/list-wrap", p.popup_key))
        .w_full()
        .clip_x()
        .clip_y()
        .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
            tx.live_only();
            h_hov.set_area_hovered(hovered);
        })
        .child(vp)
        .child(build_overlay_scrollbar_track(
            handles,
            1,
            &sb_prefix,
            vp_key,
            ScrollBarVisibility::Optional,
            sb_style,
        ))
}

fn clear_time_value(cfg: &TimeSelectConfig, s: &mut StateAccess<'_>, tx: &mut Tx) {
    cfg.store
        .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
            if !cfg.value_controlled {
                st.value = None;
            }
            st.filter_query.clear();
        });
    if let Some(cb) = &cfg.on_change {
        cb(s.reborrow(), "", tx);
    }
}

fn apply_time_selection(
    cfg: &TimeSelectConfig,
    value: &str,
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    cfg.store
        .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
            if !cfg.value_controlled {
                st.value = Some(value.to_owned());
            }
            if !cfg.open_controlled {
                st.open = false;
            }
            st.filter_query.clear();
        });
    cfg.store
        .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
            f.reset();
        });
    if let Some(cb) = &cfg.on_change {
        cb(s.reborrow(), value, tx);
    }
    if let Some(cb) = &cfg.on_open_change {
        cb(s.reborrow(), false, tx);
    }
}

fn make_close_handler(cfg: TimeSelectConfig) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        cfg.store
            .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
                if !cfg.open_controlled {
                    st.open = false;
                }
                st.filter_query.clear();
            });
        cfg.store
            .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                f.reset();
            });
        if let Some(cb) = &cfg.on_open_change {
            cb(s.reborrow(), false, tx);
        }
    })
}

fn make_toggle_handler(cfg: TimeSelectConfig, is_open: bool) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let next = !is_open;
        cfg.store
            .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
                if !cfg.open_controlled {
                    st.open = next;
                }
                if !next {
                    st.filter_query.clear();
                }
            });
        if !next {
            cfg.store
                .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                    f.reset();
                });
        }
        if let Some(cb) = &cfg.on_open_change {
            cb(s.reborrow(), next, tx);
        }
    })
}

fn build_trigger_key_handler(
    is_open: bool,
    current_value: Option<String>,
    options: Vec<TimeSelectOption>,
    cfg: TimeSelectConfig,
    escape_close: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        let open_and_focus = |s: &mut StateAccess<'_>, tx: &mut Tx| {
            if !cfg.open_controlled {
                cfg.store
                    .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
                        st.open = true;
                    });
            }
            let target = current_value
                .as_deref()
                .and_then(|cur| {
                    options
                        .iter()
                        .find(|o| !o.disabled && o.value == cur)
                        .map(|o| o.raw_value.clone())
                })
                .or_else(|| first_enabled_id(&options));
            cfg.store
                .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                    f.reset();
                    f.kb_active_id = target;
                });
            if let Some(cb) = &cfg.on_open_change {
                cb(s.reborrow(), true, tx);
            }
        };
        match &ev.key {
            Key::Escape if is_open => {
                escape_close.call(s, tx);
                true
            }
            Key::Enter | Key::Down | Key::Up if !is_open => {
                open_and_focus(&mut s, tx);
                true
            }
            Key::Text(t) if t == " " && !is_open => {
                open_and_focus(&mut s, tx);
                true
            }
            _ => false,
        }
    })
}

fn build_popup_key_handler(
    options: Vec<TimeSelectOption>,
    cfg: TimeSelectConfig,
    escape_close: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        let mut outcome = MenuKeyOutcome::Ignored;
        cfg.store
            .update_in_place_silent(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                outcome = handle_menu_key(ev, &options, f);
            });
        match outcome {
            MenuKeyOutcome::Handled => {
                cfg.store
                    .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |_| {});
                tx.instant();
                true
            }
            MenuKeyOutcome::Close { .. } => {
                escape_close.call(s, tx);
                true
            }
            MenuKeyOutcome::Activate(raw_id) => {
                if let Some(opt) = options.iter().find(|o| !o.disabled && o.raw_value == raw_id) {
                    apply_time_selection(&cfg, &opt.value, &mut s, tx);
                    true
                } else {
                    false
                }
            }
            MenuKeyOutcome::Ignored => false,
        }
    })
}

fn build_search_key_handler(
    options: Vec<TimeSelectOption>,
    cfg: TimeSelectConfig,
    _escape_close: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape => false,
            Key::Down | Key::Up | Key::Home | Key::End => {
                let mut outcome = MenuKeyOutcome::Ignored;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| {
                        outcome = handle_menu_key(ev, &options, f);
                    },
                );
                if matches!(outcome, MenuKeyOutcome::Handled) {
                    cfg.store.update(
                        &cfg.scope,
                        &cfg.focus_key,
                        MenuFocusState::default,
                        |_| {},
                    );
                    tx.instant();
                    true
                } else {
                    false
                }
            }
            Key::Enter => {
                let mut active_id = None;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| {
                        active_id = f
                            .kb_active_id
                            .clone()
                            .or_else(|| f.pointer_hovered_id.clone());
                    },
                );
                if active_id.is_none() {
                    active_id = first_enabled_id(&options);
                }
                if let Some(id) = active_id
                    && let Some(opt) = options.iter().find(|o| !o.disabled && o.raw_value == id)
                {
                    apply_time_selection(&cfg, &opt.value, &mut s, tx);
                    true
                } else {
                    false
                }
            }
            Key::Backspace => {
                cfg.store
                    .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
                        st.filter_query.pop();
                    });
                cfg.store.update(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| f.kb_active_id = None,
                );
                true
            }
            Key::Text(t) if !t.is_empty() && t.chars().all(|c| !c.is_control()) => {
                cfg.store
                    .update(&cfg.scope, &cfg.key, TimeSelectState::default, |st| {
                        st.filter_query.push_str(t);
                    });
                cfg.store.update(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| f.kb_active_id = None,
                );
                true
            }
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use rune::{Key, col, el, row};

    use super::*;
    use ep_primitives::context::FieldScope;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::{ElLocale, ThemeConfig};

    #[test]
    fn slot_generation_formatting_and_invalid_fallbacks() {
        // Default 09:00..=18:00 step 00:30 => 19 items
        let defaults = generate_time_select_options(
            DEFAULT_TIME_SELECT_START,
            DEFAULT_TIME_SELECT_END,
            DEFAULT_TIME_SELECT_STEP,
            DEFAULT_TIME_SELECT_FORMAT,
            None,
            None,
            false,
        );
        assert_eq!(defaults.len(), 19);
        assert_eq!(defaults.first().unwrap().value, "09:00");
        assert_eq!(defaults.last().unwrap().value, "18:00");

        // include_end_time = false vs true matching official time-select.test.tsx
        let without_end = generate_time_select_options(
            "00:00", "23:59", "00:05", "HH:mm", None, None, false,
        );
        assert_eq!(without_end.len(), 288);
        assert_eq!(without_end.last().unwrap().value, "23:55");

        let with_end = generate_time_select_options(
            "00:00", "23:59", "00:05", "HH:mm", None, None, true,
        );
        assert_eq!(with_end.len(), 289);
        assert_eq!(with_end.last().unwrap().value, "23:59");

        // No duplicate end time when step divides range with 12-hour format
        let fmt_12 = generate_time_select_options(
            "08:30", "09:30", "00:15", "hh:mm A", None, None, true,
        );
        assert_eq!(fmt_12.len(), 5);
        assert_eq!(fmt_12.last().unwrap().value, "09:30 AM");
        assert_ne!(
            fmt_12[fmt_12.len() - 1].value,
            fmt_12[fmt_12.len() - 2].value
        );

        // Midnight/noon 12-hour formatting & bracket literals
        assert_eq!(format_time_select_value(TimeValue::new(0, 0, 0), "hh:mm A"), "12:00 AM");
        assert_eq!(format_time_select_value(TimeValue::new(12, 30, 0), "hh:mm A"), "12:30 PM");
        assert_eq!(format_time_select_value(TimeValue::new(13, 5, 0), "h:mm a [slot]"), "1:05 pm slot");

        // Invalid / negative start, end, and 00:00 step fall back to defaults
        let bad_step = generate_time_select_options("09:00", "10:00", "00:00", "HH:mm", None, None, false);
        assert_eq!(bad_step.len(), 3);
        assert_eq!(bad_step.last().unwrap().value, "10:00");

        let bad_start = generate_time_select_options("abc:00", "18:00", "00:30", "HH:mm", None, None, false);
        assert_eq!(bad_start.len(), 19);
        assert_eq!(bad_start[0].value, "09:00");

        let neg_start = generate_time_select_options("-12:00", "18:00", "00:30", "HH:mm", None, None, false);
        assert_eq!(neg_start.len(), 19);
        assert_eq!(neg_start[0].value, "09:00");

        let neg_end = generate_time_select_options("17:00", "-12:00", "00:30", "HH:mm", None, None, false);
        assert_eq!(neg_end.len(), 3);
        assert_eq!(neg_end.last().unwrap().value, "18:00");
    }

    #[test]
    fn min_max_bounds_disable_options_inclusively() {
        let items = generate_time_select_options(
            "09:00",
            "12:00",
            "00:30",
            "HH:mm",
            Some("10:00"),
            Some("11:30"),
            false,
        );
        let state_of = |raw: &str| items.iter().find(|i| i.raw_value == raw).unwrap().disabled;
        assert!(state_of("09:30"));
        assert!(state_of("10:00"));
        assert!(!state_of("10:30"));
        assert!(!state_of("11:00"));
        assert!(state_of("11:30"));
        assert!(state_of("12:00"));

        // 12-hour min_time parses cleanly
        let items_12 = generate_time_select_options(
            "12:00",
            "14:00",
            "00:30",
            "hh:mm A",
            Some("01:00 PM"),
            None,
            false,
        );
        assert!(items_12.iter().find(|i| i.raw_value == "13:00").unwrap().disabled);
        assert!(!items_12.iter().find(|i| i.raw_value == "13:30").unwrap().disabled);

        // Runtime click on disabled option must not select; enabled option selects & closes.
        #[derive(Default)]
        struct BoundState {
            selected: String,
        }
        let mut h = RuneTestHarness::new(
            BoundState::default(),
            |_, cx| {
                col().w_full().padding(20.0).child(
                    TimeSelect::new("ts-b")
                        .width(240.0)
                        .start("09:00")
                        .end("12:00")
                        .step("00:30")
                        .min_time("10:00")
                        .max_time("11:30")
                        .editable(false)
                        .on_change(|s: &mut BoundState, v| s.selected = v.to_owned())
                        .build(cx),
                )
            },
            (400.0, 380.0),
        );
        h.set_motion(false);
        h.click_key("ts-b/trigger");
        assert!(h.find("ts-b/popup").is_some());

        h.click_key("ts-b/popup/opt-10:00");
        assert_eq!(h.state().selected, "");
        assert!(h.find("ts-b/popup").is_some());

        h.click_key("ts-b/popup/opt-10:30");
        assert_eq!(h.state().selected, "10:30");
        assert!(h.find("ts-b/popup").is_none());
        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn selection_clearable_empty_values_and_outside_press_dismiss() {
        #[derive(Default)]
        struct State {
            value: String,
            clears: usize,
            outside_clicks: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(20.0).gap(16.0).child(
                    row()
                        .gap(16.0)
                        .child(
                            TimeSelect::new("ts")
                                .width(220.0)
                                .start("09:00")
                                .end("12:00")
                                .step("00:30")
                                .clearable(true)
                                .editable(false)
                                .default_value("--:--")
                                .empty_values(["--:--".to_owned(), String::new()])
                                .on_change(|s: &mut State, v| s.value = v.to_owned())
                                .on_clear(|s: &mut State| s.clears += 1)
                                .build(cx),
                        )
                        .child(
                            el().key("outside-btn")
                                .role("button")
                                .size(100.0, 32.0)
                                .on_press(|s: &mut State| s.outside_clicks += 1),
                        ),
                )
            },
            (460.0, 380.0),
        );
        h.set_motion(false);
        assert!(h.find("ts/clear").is_none(), "empty_values sentinel hides clear button");
        assert!(h.next_wake().is_none(), "closed TimeSelect must stay 0-FPS idle");

        // Open, select 10:00, clear button appears
        h.click_key("ts/trigger");
        assert!(h.find("ts/popup").is_some());
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.next_wake().is_none(), "settled open popup must stay 0-FPS idle");

        h.click_key("ts/popup/opt-10:00");
        assert_eq!(h.state().value, "10:00");
        assert!(h.find("ts/popup").is_none());
        assert!(h.find("ts/clear").is_some());

        // Clear without reopening popup
        h.click_key("ts/clear");
        assert_eq!(h.state().clears, 1);
        assert_eq!(h.state().value, "");
        assert!(h.find("ts/popup").is_none());

        // Reopen and dismiss via outside press in 1 click
        h.click_key("ts/trigger");
        assert!(h.find("ts/popup").is_some());
        h.click_key("outside-btn");
        assert!(h.find("ts/popup").is_none());
        assert_eq!(h.state().outside_clicks, 1);
    }

    #[test]
    fn editable_filter_escape_focus_return_and_zh_locale() {
        #[derive(Default)]
        struct State {
            value: String,
        }

        let mut h = RuneTestHarness::with_config(
            State::default(),
            |_, cx| {
                col().w_full().padding(20.0).child(
                    TimeSelect::new("ts-ed")
                        .width(240.0)
                        .start("09:00")
                        .end("16:00")
                        .step("00:30")
                        .editable(true)
                        .on_change(|s: &mut State, v| s.value = v.to_owned())
                        .build(cx),
                )
            },
            (400.0, 420.0),
            ThemeConfig::default(),
            ElLocale::zh_cn(),
        );
        h.set_motion(false);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("ts-ed/trigger") && e.label.as_deref() == Some("选择时间")),
            "placeholder must resolve lazily from zh-CN locale"
        );

        // Open and filter via PopupSearchBox
        h.click_key("ts-ed/trigger");
        assert!(h.find("ts-ed/search").is_some());
        h.click_key("ts-ed/search");
        h.type_text("14:");
        assert!(h.find("ts-ed/popup/opt-14:00").is_some());
        assert!(h.find("ts-ed/popup/opt-14:30").is_some());
        assert!(h.find("ts-ed/popup/opt-09:00").is_none());

        // Keyboard Escape closes popup and returns focus to trigger
        h.press_key(Key::Escape);
        assert!(h.find("ts-ed/popup").is_none());
        h.assert_focus_returned("ts-ed/trigger");

        // Reopen with keyboard Down, navigate, and Enter to select
        h.press_key(Key::Down);
        assert!(h.find("ts-ed/popup").is_some());
        h.press_key(Key::Enter);
        assert_eq!(h.state().value, "09:00");
        assert!(h.find("ts-ed/popup").is_none());

        h.assert_no_duplicate_keys();
    }

    #[test]
    fn disabled_precedence_and_zero_fps_idle() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                let scoped = cx.with_field_context(FieldScope {
                    size: Some(ComponentSize::Small),
                    status: None,
                    disabled: true,
                });
                col()
                    .w_full()
                    .padding(20.0)
                    .gap(12.0)
                    .child(TimeSelect::new("ts-inherited").width(200.0).build(&scoped))
                    .child(
                        TimeSelect::new("ts-override")
                            .width(200.0)
                            .disabled(false)
                            .build(&scoped),
                    )
            },
            (360.0, 320.0),
        );
        h.set_motion(false);
        assert!(h.next_wake().is_none());

        h.click_key("ts-inherited/trigger");
        assert!(h.find("ts-inherited/popup").is_none(), "inherited disabled blocks open");

        h.click_key("ts-override/trigger");
        assert!(
            h.find("ts-override/popup").is_some(),
            "explicit disabled(false) overrides enclosing Form disabled"
        );
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.next_wake().is_none());
    }
}
