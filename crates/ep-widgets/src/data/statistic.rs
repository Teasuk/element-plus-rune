//! Element Plus `2.14.10` `Statistic` and `Countdown` components.
//!
//! Mirrors `.ref/element-plus/packages/components/{statistic,countdown}/` and
//! `packages/theme-chalk/src/statistic.scss`:
//! - Head (`title`): `font_size_extra_small` (`12px`), weight `400`, line-height `20px`,
//!   `text_color_regular`, `4px` bottom gap.
//! - Content (`prefix`, numeric value, `suffix`): `font_size_extra_large` (`20px`), weight `400`,
//!   `text_color_primary`, `4px` spacing between prefix/value and value/suffix.
//! - Tabular numerals: uses [`ElTheme::font_tabular`] (`'tnum' 1`) by default so changing digits
//!   never jitter horizontally.
//! - Zero-FPS idle guarantee: `Statistic` and stopped/paused or finished `Countdown` instances
//!   attach zero animations, loops, or wake timers (`!animating()` and `next_wake().is_none()`).
//!   When `Countdown::running(true)` and `remaining_ms > 0`, a single replaceable keyed wake
//!   ([`Tx::wake_after_key`]) is armed on mount and cancelled on unmount via [`Tx::cancel_wake`].

use std::rc::Rc;
use std::time::{Duration, UNIX_EPOCH};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::Slot;
use ep_tokens::theme::ElTheme;
use rune::{Align, Color, El, TextStyle, Tx, WakeKey, col, el, row, text};

/// Official Element Plus default thousandth group separator (`","`).
pub const DEFAULT_GROUP_SEPARATOR: &str = ",";
/// Official Element Plus default decimal separator (`"."`).
pub const DEFAULT_DECIMAL_SEPARATOR: &str = ".";
/// Official Element Plus default countdown format (`"HH:mm:ss"`).
pub const DEFAULT_COUNTDOWN_FORMAT: &str = "HH:mm:ss";

const STATISTIC_HEAD_LINE_HEIGHT: f32 = 20.0;
const STATISTIC_HEAD_GAP: f32 = 4.0;
const STATISTIC_AFFIX_GAP: f32 = 4.0;
const DEFAULT_STATISTIC_WEIGHT: f32 = 400.0;

const COUNTDOWN_UNITS: [(char, i64); 7] = [
    ('Y', 1000 * 60 * 60 * 24 * 365),
    ('M', 1000 * 60 * 60 * 24 * 30),
    ('D', 1000 * 60 * 60 * 24),
    ('H', 1000 * 60 * 60),
    ('m', 1000 * 60),
    ('s', 1000),
    ('S', 1),
];

type FormatterFn = Rc<dyn Fn(f64) -> String>;
type ChangeFn = Rc<dyn Fn(i64, &mut Tx)>;
type FinishFn = Rc<dyn Fn(&mut Tx)>;
type MapRootFn = Rc<dyn Fn(El, &ElTheme) -> El>;

/// Formats a numeric value using Element Plus `ElStatistic` rules:
/// - Non-finite numbers (`NaN`, `±inf`) are returned as-is (matching EP issue #17784).
/// - `-0.0` normalizes to `"0"`.
/// - Decimals are truncated (not rounded) and right-padded with `'0'` to `precision`.
/// - Unsigned integer digits receive `group_separator` every 3 digits from the right.
pub fn format_statistic_value(
    value: f64,
    precision: usize,
    group_separator: &str,
    decimal_separator: &str,
) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let normalized = if value == 0.0 { 0.0 } else { value };
    let raw = format!("{normalized}");
    let (integer_signed, decimal_raw) = raw.split_once('.').unwrap_or((raw.as_str(), ""));
    let (sign, digits) = if let Some(rest) = integer_signed.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", integer_signed)
    };

    let grouped = insert_group_separator(digits, group_separator);
    if precision == 0 {
        return format!("{sign}{grouped}");
    }

    let mut decimal = String::with_capacity(precision);
    for ch in decimal_raw.chars().take(precision) {
        decimal.push(ch);
    }
    while decimal.len() < precision {
        decimal.push('0');
    }
    format!("{sign}{grouped}{decimal_separator}{decimal}")
}

fn insert_group_separator(digits: &str, sep: &str) -> String {
    if sep.is_empty() || digits.len() <= 3 {
        return digits.to_owned();
    }
    let len = digits.len();
    let sep_count = (len - 1) / 3;
    let mut out = String::with_capacity(len + sep_count * sep.len());
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push_str(sep);
        }
        out.push(ch);
    }
    out
}

enum FormatSegment<'a> {
    Active(String),
    Literal(&'a str),
}

fn parse_format_segments(format: &str) -> Vec<FormatSegment<'_>> {
    let mut segments = Vec::new();
    let mut rest = format;
    while !rest.is_empty() {
        if let Some(open) = rest.find('[') {
            if open > 0 {
                segments.push(FormatSegment::Active(rest[..open].to_owned()));
            }
            let after_open = &rest[open + 1..];
            if let Some(close) = after_open.find(']') {
                segments.push(FormatSegment::Literal(&after_open[..close]));
                rest = &after_open[close + 1..];
            } else {
                segments.push(FormatSegment::Active(rest[open..].to_owned()));
                break;
            }
        } else {
            segments.push(FormatSegment::Active(rest.to_owned()));
            break;
        }
    }
    segments
}

fn replace_token_runs(input: &str, token: char, value: i64) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == token {
            let mut count = 1usize;
            while chars.peek() == Some(&token) {
                chars.next();
                count += 1;
            }
            let val_str = value.to_string();
            for _ in val_str.len()..count {
                out.push('0');
            }
            out.push_str(&val_str);
        } else {
            out.push(ch);
        }
    }
    out
}

/// Formats a remaining duration in milliseconds using Element Plus `ElCountdown` format tokens
/// (`Y`, `M`, `D`, `H`, `m`, `s`, `S`) with `[literal]` bracket escaping.
///
/// Negative durations are clamped to `0`.
pub fn format_countdown(remaining_ms: i64, format: &str) -> String {
    let mut time_left = remaining_ms.max(0);
    let mut segments = parse_format_segments(format);

    for (token, unit_ms) in COUNTDOWN_UNITS {
        let used = segments.iter().any(|seg| match seg {
            FormatSegment::Active(s) => s.contains(token),
            FormatSegment::Literal(_) => false,
        });
        if used {
            let val = time_left / unit_ms;
            time_left -= val * unit_ms;
            for seg in &mut segments {
                if let FormatSegment::Active(s) = seg
                    && s.contains(token)
                {
                    *s = replace_token_runs(s, token, val);
                }
            }
        }
    }

    let mut out = String::with_capacity(format.len() + 8);
    for seg in segments {
        match seg {
            FormatSegment::Active(s) => out.push_str(&s),
            FormatSegment::Literal(lit) => out.push_str(lit),
        }
    }
    out
}

/// Recommended wake cadence in milliseconds for a countdown format string.
///
/// Formats containing an unescaped `'S'` token wake every `50ms`; all others wake once per
/// second (`1000ms`).
pub fn countdown_step_ms(format: &str) -> u64 {
    let has_millis = parse_format_segments(format).iter().any(|seg| match seg {
        FormatSegment::Active(s) => s.contains('S'),
        FormatSegment::Literal(_) => false,
    });
    if has_millis { 50 } else { 1000 }
}

/// Returns the current wall-clock time as milliseconds since `UNIX_EPOCH` (`0` if pre-epoch).
pub fn current_unix_ms() -> i64 {
    rune::time::system_now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Deterministic FNV-1a 64-bit hash used to derive stable [`WakeKey`]s across builds.
fn fnv1a_64(parts: &[&str]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for &byte in part.as_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn slot_a11y_text(slot: &Slot) -> Option<&str> {
    slot.as_text().or_else(|| slot.search_text())
}

fn compose_a11y_label(
    title: Option<&Slot>,
    prefix: Option<&Slot>,
    display_value: &str,
    suffix: Option<&Slot>,
) -> String {
    let mut value_part = String::new();
    if let Some(t) = prefix.and_then(slot_a11y_text)
        && !t.is_empty()
    {
        value_part.push_str(t);
    }
    value_part.push_str(display_value);
    if let Some(t) = suffix.and_then(slot_a11y_text)
        && !t.is_empty()
    {
        value_part.push_str(t);
    }

    if let Some(t) = title.and_then(slot_a11y_text)
        && !t.is_empty()
    {
        format!("{t}: {value_part}")
    } else {
        value_part
    }
}

fn build_value_font(
    theme: &ElTheme,
    explicit_style: Option<TextStyle>,
    font_size_override: Option<f32>,
    font_weight_override: Option<f32>,
) -> TextStyle {
    if let Some(style) = explicit_style {
        return style;
    }
    let sz = font_size_override
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(theme.font_size_extra_large);
    match font_weight_override.filter(|v| v.is_finite() && *v > 0.0) {
        Some(weight) => {
            let lh_pad = (theme.line_height_base - theme.font_size_base).max(4.0);
            TextStyle::new(sz, weight)
                .lh((sz + lh_pad).round())
                .features("'tnum' 1")
        }
        None => theme.font_tabular(sz),
    }
}

/// Official Element Plus `2.14.10` `Statistic` display component.
#[derive(Clone)]
pub struct Statistic {
    key: Option<String>,
    value: f64,
    title: Option<Slot>,
    prefix: Option<Slot>,
    suffix: Option<Slot>,
    precision: usize,
    group_separator: String,
    decimal_separator: String,
    formatter: Option<FormatterFn>,
    value_color: Option<Color>,
    value_style: Option<TextStyle>,
    content_font_size: Option<f32>,
    content_font_weight: Option<f32>,
    title_color: Option<Color>,
    title_font_size: Option<f32>,
    title_font_weight: Option<f32>,
    align: Align,
    map_root: Option<MapRootFn>,
}

impl Default for Statistic {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl Statistic {
    /// Creates a new `Statistic` displaying `value` with default `,` grouping and `0` precision.
    pub fn new(value: f64) -> Self {
        Self {
            key: None,
            value,
            title: None,
            prefix: None,
            suffix: None,
            precision: 0,
            group_separator: DEFAULT_GROUP_SEPARATOR.to_owned(),
            decimal_separator: DEFAULT_DECIMAL_SEPARATOR.to_owned(),
            formatter: None,
            value_color: None,
            value_style: None,
            content_font_size: None,
            content_font_weight: None,
            title_color: None,
            title_font_size: None,
            title_font_weight: None,
            align: Align::Start,
            map_root: None,
        }
    }

    /// Sets a stable element key for this statistic subtree.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Updates the numerical content (`value`).
    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    /// Sets the statistic title text or custom slot (`#title`).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the prefix text or custom slot (`#prefix`).
    pub fn prefix(mut self, prefix: impl Into<Slot>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Sets the suffix text or custom slot (`#suffix`).
    pub fn suffix(mut self, suffix: impl Into<Slot>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Sets the number of decimal digits displayed (truncated, zero-padded; default `0`).
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision;
        self
    }

    /// Sets the thousandth group separator (default `","`).
    pub fn group_separator(mut self, sep: impl Into<String>) -> Self {
        self.group_separator = sep.into();
        self
    }

    /// Sets the decimal point separator (default `"."`).
    pub fn decimal_separator(mut self, sep: impl Into<String>) -> Self {
        self.decimal_separator = sep.into();
        self
    }

    /// Installs a custom numerical formatter matching Element Plus `formatter`.
    pub fn formatter(mut self, f: impl Fn(f64) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    /// Overrides the numeric value text color.
    pub fn value_color(mut self, color: Color) -> Self {
        self.value_color = Some(color);
        self
    }

    /// Overrides the numeric value [`TextStyle`] completely.
    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
        self
    }

    /// Overrides the content font size (e.g. `28.0` for KPI cards).
    pub fn content_font_size(mut self, size: f32) -> Self {
        self.content_font_size = Some(size);
        self
    }

    /// Overrides the content font weight (default `400.0`).
    pub fn content_font_weight(mut self, weight: f32) -> Self {
        self.content_font_weight = Some(weight);
        self
    }

    /// Overrides the title color (default `theme.text_color_regular`).
    pub fn title_color(mut self, color: Color) -> Self {
        self.title_color = Some(color);
        self
    }

    /// Overrides the title font size (default `theme.font_size_extra_small`).
    pub fn title_font_size(mut self, size: f32) -> Self {
        self.title_font_size = Some(size);
        self
    }

    /// Overrides the title font weight (default `400.0`).
    pub fn title_font_weight(mut self, weight: f32) -> Self {
        self.title_font_weight = Some(weight);
        self
    }

    /// Sets horizontal alignment of the title and value rows (default `Align::Start`).
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Centers both title and content horizontally (matching EP `.text-center` examples).
    pub fn center(mut self) -> Self {
        self.align = Align::Center;
        self
    }

    /// Applies a caller transformation to the root [`El`] after construction.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.map_root = Some(Rc::new(f));
        self
    }

    /// Computes the formatted display string (mirrors Element Plus `expose.displayValue`).
    pub fn display_value(&self) -> String {
        if let Some(ref fmt_fn) = self.formatter {
            fmt_fn(self.value)
        } else {
            format_statistic_value(
                self.value,
                self.precision,
                &self.group_separator,
                &self.decimal_separator,
            )
        }
    }

    /// Builds the `Statistic` element tree for `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let display = self.display_value();
        let a11y = compose_a11y_label(
            self.title.as_ref(),
            self.prefix.as_ref(),
            &display,
            self.suffix.as_ref(),
        );

        let title_size = self
            .title_font_size
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(theme.font_size_extra_small);
        let title_weight = self
            .title_font_weight
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(DEFAULT_STATISTIC_WEIGHT);
        let title_color = self.title_color.unwrap_or(theme.text_color_regular);
        let title_font = TextStyle::new(title_size, title_weight).lh(STATISTIC_HEAD_LINE_HEIGHT);

        let content_color = theme.text_color_primary;
        let value_color = self.value_color.unwrap_or(content_color);
        let value_font = build_value_font(
            theme,
            self.value_style,
            self.content_font_size,
            self.content_font_weight,
        );
        let affix_font = build_value_font(
            theme,
            self.value_style,
            self.content_font_size,
            self.content_font_weight,
        );

        let root_key = self.key.clone();
        let mut root = col().align(self.align).gap(STATISTIC_HEAD_GAP);
        if let Some(ref k) = root_key {
            root = root.key(k.clone());
        }
        if !a11y.is_empty() {
            root = root.label(a11y);
        }

        if let Some(title_slot) = self.title {
            let mut head = row()
                .center_y()
                .font(title_font)
                .color(title_color)
                .child(title_slot.render_styled(cx, title_font, title_color));
            if let Some(ref k) = root_key {
                head = head.key(format!("{k}/head"));
            }
            root = root.child(head);
        }

        let mut content = row().center_y().font(affix_font).color(content_color);
        if let Some(ref k) = root_key {
            content = content.key(format!("{k}/content"));
        }

        if let Some(prefix_slot) = self.prefix {
            let mut prefix_wrap = row()
                .center_y()
                .pr(STATISTIC_AFFIX_GAP)
                .color(content_color)
                .child(prefix_slot.render_styled(cx, affix_font, content_color));
            if let Some(ref k) = root_key {
                prefix_wrap = prefix_wrap.key(format!("{k}/prefix"));
            }
            content = content.child(prefix_wrap);
        }

        let mut value_el = text(display).font(value_font).color(value_color);
        if let Some(ref k) = root_key {
            value_el = value_el.key(format!("{k}/value"));
        }
        content = content.child(value_el);

        if let Some(suffix_slot) = self.suffix {
            let mut suffix_wrap = row()
                .center_y()
                .pl(STATISTIC_AFFIX_GAP)
                .color(content_color)
                .child(suffix_slot.render_styled(cx, affix_font, content_color));
            if let Some(ref k) = root_key {
                suffix_wrap = suffix_wrap.key(format!("{k}/suffix"));
            }
            content = content.child(suffix_wrap);
        }

        root = root.child(content);
        if let Some(map_fn) = self.map_root {
            root = map_fn(root, theme);
        }
        root
    }
}

/// Target representation for [`Countdown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountdownValue {
    /// Explicit remaining duration in milliseconds.
    DurationMs(i64),
    /// Target wall-clock deadline in milliseconds since `UNIX_EPOCH`.
    TargetUnixMs(i64),
}

/// Official Element Plus `2.14.10` `Countdown` component wrapping [`Statistic`].
///
/// Defaults to `running = false` so static renders and snapshots stay at **0 FPS idle**.
/// When `running == true` and `remaining_ms > 0`, mounts an invisible lifecycle node that
/// arms a single replaceable [`WakeKey`] via [`Tx::wake_after_key`] and cancels it on unmount.
#[derive(Clone)]
pub struct Countdown {
    key: Option<String>,
    value: CountdownValue,
    now_ms: Option<i64>,
    format: String,
    title: Option<Slot>,
    prefix: Option<Slot>,
    suffix: Option<Slot>,
    value_color: Option<Color>,
    value_style: Option<TextStyle>,
    content_font_size: Option<f32>,
    content_font_weight: Option<f32>,
    title_color: Option<Color>,
    title_font_size: Option<f32>,
    title_font_weight: Option<f32>,
    align: Align,
    running: bool,
    on_change: Option<ChangeFn>,
    on_finish: Option<FinishFn>,
    map_root: Option<MapRootFn>,
}

impl Default for Countdown {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Countdown {
    /// Creates a paused `Countdown` with an explicit remaining duration in milliseconds.
    pub fn new(remaining_ms: i64) -> Self {
        Self {
            key: None,
            value: CountdownValue::DurationMs(remaining_ms),
            now_ms: None,
            format: DEFAULT_COUNTDOWN_FORMAT.to_owned(),
            title: None,
            prefix: None,
            suffix: None,
            value_color: None,
            value_style: None,
            content_font_size: None,
            content_font_weight: None,
            title_color: None,
            title_font_size: None,
            title_font_weight: None,
            align: Align::Start,
            running: false,
            on_change: None,
            on_finish: None,
            map_root: None,
        }
    }

    /// Creates a paused `Countdown` targeting a wall-clock Unix epoch timestamp in milliseconds.
    pub fn until_unix_ms(target_epoch_ms: i64) -> Self {
        Self {
            value: CountdownValue::TargetUnixMs(target_epoch_ms),
            ..Self::new(0)
        }
    }

    /// Sets a stable element key (recommended when mounting multiple concurrent active timers).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the remaining duration directly in milliseconds.
    pub fn value_ms(mut self, remaining_ms: i64) -> Self {
        self.value = CountdownValue::DurationMs(remaining_ms);
        self
    }

    /// Sets a target wall-clock deadline in milliseconds since `UNIX_EPOCH`.
    pub fn target_unix_ms(mut self, target_epoch_ms: i64) -> Self {
        self.value = CountdownValue::TargetUnixMs(target_epoch_ms);
        self
    }

    /// Overrides the reference wall-clock timestamp (ms since `UNIX_EPOCH`) for deterministic tests.
    pub fn now_ms(mut self, now_epoch_ms: i64) -> Self {
        self.now_ms = Some(now_epoch_ms);
        self
    }

    /// Sets the display format (default `"HH:mm:ss"`). Supports `Y`, `M`, `D`, `H`, `m`, `s`, `S`
    /// and `[literal]` bracket escaping.
    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = format.into();
        self
    }

    /// Sets the countdown title text or custom slot (`#title`).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the prefix text or custom slot (`#prefix`).
    pub fn prefix(mut self, prefix: impl Into<Slot>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Sets the suffix text or custom slot (`#suffix`).
    pub fn suffix(mut self, suffix: impl Into<Slot>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Overrides the countdown value text color.
    pub fn value_color(mut self, color: Color) -> Self {
        self.value_color = Some(color);
        self
    }

    /// Overrides the countdown value [`TextStyle`] completely.
    pub fn value_style(mut self, style: TextStyle) -> Self {
        self.value_style = Some(style);
        self
    }

    /// Overrides the content font size.
    pub fn content_font_size(mut self, size: f32) -> Self {
        self.content_font_size = Some(size);
        self
    }

    /// Overrides the content font weight (default `400.0`).
    pub fn content_font_weight(mut self, weight: f32) -> Self {
        self.content_font_weight = Some(weight);
        self
    }

    /// Overrides the title color.
    pub fn title_color(mut self, color: Color) -> Self {
        self.title_color = Some(color);
        self
    }

    /// Overrides the title font size.
    pub fn title_font_size(mut self, size: f32) -> Self {
        self.title_font_size = Some(size);
        self
    }

    /// Overrides the title font weight.
    pub fn title_font_weight(mut self, weight: f32) -> Self {
        self.title_font_weight = Some(weight);
        self
    }

    /// Sets horizontal alignment of the title and value rows.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Centers both title and value horizontally.
    pub fn center(mut self) -> Self {
        self.align = Align::Center;
        self
    }

    /// Enables or pauses wake scheduling (default `false` for `0 FPS` idle).
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// Registers a state-erased `change` callback receiving the remaining milliseconds.
    pub fn on_change_any(mut self, f: impl Fn(i64, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers a state-erased `finish` callback fired once when reaching `0` while running.
    pub fn on_finish_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_finish = Some(Rc::new(f));
        self
    }

    /// Applies a caller transformation to the root [`El`] after construction.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.map_root = Some(Rc::new(f));
        self
    }

    /// Returns the clamped remaining milliseconds (`>= 0`).
    pub fn remaining_ms(&self) -> i64 {
        match self.value {
            CountdownValue::DurationMs(ms) => ms.max(0),
            CountdownValue::TargetUnixMs(target) => {
                let now = self.now_ms.unwrap_or_else(current_unix_ms);
                target.saturating_sub(now).max(0)
            }
        }
    }

    /// Returns the formatted countdown string (mirrors Element Plus `expose.displayValue`).
    pub fn display_value(&self) -> String {
        format_countdown(self.remaining_ms(), &self.format)
    }

    /// Returns the wake interval in milliseconds derived from `format`.
    pub fn step_ms(&self) -> u64 {
        countdown_step_ms(&self.format)
    }

    /// Returns `true` only when `running == true` and `remaining_ms > 0`.
    pub fn is_active(&self) -> bool {
        self.running && self.remaining_ms() > 0
    }

    /// Derives the deterministic [`WakeKey`] for a `(scope, key)` pair.
    pub fn wake_key_for(scope: &str, key: &str) -> WakeKey {
        WakeKey::new(fnv1a_64(&["ep-countdown", scope, key]))
    }

    /// Builds the `Countdown` element tree for `cx`, wrapping [`Statistic`].
    pub fn build(self, cx: &UiCtx) -> El {
        let remaining = self.remaining_ms();
        let format_str = self.format.clone();
        let is_active = self.running && remaining > 0;
        let step_ms = countdown_step_ms(&format_str);
        let root_key = self.key.clone();
        let wake_id = root_key.as_deref().unwrap_or("ep-countdown");
        let wake_key = Self::wake_key_for(cx.scope(), wake_id);
        let finish_store_key = format!("{wake_id}/finish-fired");

        let mut stat = Statistic::new(remaining as f64)
            .formatter(move |ms| format_countdown(ms as i64, &format_str))
            .align(self.align);

        if let Some(ref k) = root_key {
            stat = stat.key(k.clone());
        }
        if let Some(title) = self.title {
            stat = stat.title(title);
        }
        if let Some(prefix) = self.prefix {
            stat = stat.prefix(prefix);
        }
        if let Some(suffix) = self.suffix {
            stat = stat.suffix(suffix);
        }
        if let Some(c) = self.value_color {
            stat = stat.value_color(c);
        }
        if let Some(st) = self.value_style {
            stat = stat.value_style(st);
        }
        if let Some(sz) = self.content_font_size {
            stat = stat.content_font_size(sz);
        }
        if let Some(w) = self.content_font_weight {
            stat = stat.content_font_weight(w);
        }
        if let Some(c) = self.title_color {
            stat = stat.title_color(c);
        }
        if let Some(sz) = self.title_font_size {
            stat = stat.title_font_size(sz);
        }
        if let Some(w) = self.title_font_weight {
            stat = stat.title_font_weight(w);
        }

        let mut root = stat.build(cx);

        if is_active {
            let store_mount = cx.store().clone();
            let scope_mount = cx.scope().to_owned();
            let finish_key_mount = finish_store_key.clone();
            let on_change = self.on_change;
            let timer_node = el()
                .key(format!("{wake_id}/timer"))
                .w(0.0)
                .h(0.0)
                .a11y_hidden()
                .on_mount_any(move |tx| {
                    store_mount.set_silent(&scope_mount, &finish_key_mount, false);
                    tx.wake_after_key(wake_key, Duration::from_millis(step_ms));
                    if let Some(ref cb) = on_change {
                        cb(remaining, tx);
                    }
                })
                .on_unmount_any(move |tx| {
                    tx.cancel_wake(wake_key);
                    tx.live_only();
                });
            root = root.child(timer_node);
        } else if self.running && remaining == 0
            && let Some(on_finish) = self.on_finish
        {
            let store_fin = cx.store().clone();
            let scope_fin = cx.scope().to_owned();
            let finish_node = el()
                .key(format!("{wake_id}/finish"))
                .w(0.0)
                .h(0.0)
                .a11y_hidden()
                .on_mount_any(move |tx| {
                    let already = store_fin
                        .get::<bool>(&scope_fin, &finish_store_key)
                        .unwrap_or(false);
                    if !already {
                        store_fin.set_silent(&scope_fin, &finish_store_key, true);
                        on_finish(tx);
                    }
                });
            root = root.child(finish_node);
        }

        if let Some(map_fn) = self.map_root {
            root = map_fn(root, cx.theme());
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use std::cell::Cell;

    #[test]
    fn statistic_formatting_matches_official_tests() {
        assert_eq!(format_statistic_value(57_454_157.0, 0, ",", "."), "57,454,157");
        assert_eq!(format_statistic_value(268_500.123456, 0, ",", "."), "268,500");
        // Element Plus truncates rather than rounds.
        assert_eq!(format_statistic_value(268_500.123456, 6, ",", "."), "268,500.123456");
        assert_eq!(format_statistic_value(268_500.123456, 4, ",", "."), "268,500.1234");
        assert_eq!(format_statistic_value(5.0, 2, ",", "."), "5.00");
        assert_eq!(format_statistic_value(-1_234_567.89, 2, " ", ","), "-1 234 567,89");
        assert_eq!(format_statistic_value(-123.0, 0, ",", "."), "-123");
        assert_eq!(format_statistic_value(-0.0, 0, ",", "."), "0");
        assert_eq!(format_statistic_value(f64::NAN, 2, ",", "."), "NaN");
        assert_eq!(format_statistic_value(f64::INFINITY, 2, ",", "."), "inf");
        assert_eq!(format_statistic_value(12_345.0, 0, "", "."), "12345");
    }

    #[test]
    fn statistic_display_value_and_tabular_font() {
        let stat = Statistic::new(138.0)
            .title("Ratio of men to women")
            .suffix("/100");
        assert_eq!(stat.display_value(), "138");

        let custom = Statistic::new(42.0).formatter(|v| format!("{v:.1}%"));
        assert_eq!(custom.display_value(), "42.0%");

        let theme = ElTheme::light();
        let tab = build_value_font(&theme, None, None, None);
        assert_eq!(tab.features, "'tnum' 1");
        assert_eq!(tab.size, theme.font_size_extra_large);

        let weighted = build_value_font(&theme, None, Some(28.0), Some(600.0));
        assert_eq!(weighted.features, "'tnum' 1");
        assert_eq!(weighted.size, 28.0);
        assert_eq!(weighted.weight, 600.0);
    }

    #[test]
    fn countdown_format_matches_official_tests() {
        let two_days_etc =
            2 * 24 * 60 * 60 * 1000 + 2 * 60 * 60 * 1000 + 2 * 60 * 1000 + 2 * 1000 + 2;
        assert_eq!(format_countdown(60_000, "HH:mm:ss"), "00:01:00");
        assert_eq!(format_countdown(two_days_etc, "DD HH:mm:ss"), "02 02:02:02");
        assert_eq!(
            format_countdown(two_days_etc, "DD [days] HH [hours] mm:ss"),
            "02 days 02 hours 02:02"
        );
        assert_eq!(format_countdown(two_days_etc, "HH:mm:ss"), "50:02:02");
        assert_eq!(format_countdown(two_days_etc, "HH:mm:ss:SSS"), "50:02:02:002");
        assert_eq!(format_countdown(-5_000, "HH:mm:ss"), "00:00:00");
        assert_eq!(countdown_step_ms("HH:mm:ss"), 1000);
        assert_eq!(countdown_step_ms("DD [S] HH:mm:ss"), 1000);
        assert_eq!(countdown_step_ms("HH:mm:ss:SSS"), 50);
    }

    #[test]
    fn countdown_until_unix_ms_is_deterministic_with_now_ms() {
        let cd = Countdown::until_unix_ms(1_000_000 + 90_000).now_ms(1_000_000);
        assert_eq!(cd.remaining_ms(), 90_000);
        assert_eq!(cd.display_value(), "00:01:30");

        let expired = Countdown::until_unix_ms(900_000).now_ms(1_000_000);
        assert_eq!(expired.remaining_ms(), 0);
        assert_eq!(expired.display_value(), "00:00:00");
        assert!(!expired.is_active());
    }

    #[test]
    fn statistic_and_stopped_countdown_are_zero_fps_idle() {
        struct State {
            running: bool,
            remaining_ms: i64,
        }

        let mut h = RuneTestHarness::new(
            State {
                running: false,
                remaining_ms: 60_000,
            },
            |s, cx| {
                col()
                    .child(
                        Statistic::new(268_500.0)
                            .key("stat-dau")
                            .title("Daily active users")
                            .prefix("$")
                            .suffix("USD")
                            .build(cx),
                    )
                    .child(
                        Countdown::new(s.remaining_ms)
                            .key("cd-main")
                            .title("Remaining")
                            .running(s.running)
                            .build(cx),
                    )
            },
            (800.0, 600.0),
        );

        let _ = h.step(0.016);
        h.assert_no_duplicate_keys();
        assert!(!h.animating(), "stopped statistic/countdown must not animate");
        assert!(
            h.next_wake().is_none(),
            "stopped statistic/countdown must schedule no wakeups"
        );

        // Starting wakes on a keyed interval (not continuous animation).
        h.state_mut().running = true;
        let _ = h.step(0.016);
        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(
            h.next_wake().is_some(),
            "running countdown with remaining_ms > 0 should arm wake"
        );

        // Pausing cancels the wake and returns to 0 FPS idle.
        h.state_mut().running = false;
        let _ = h.step(0.016);
        assert!(!h.animating());
        assert!(
            h.next_wake().is_none(),
            "paused countdown must cancel wake and stay 0 FPS idle"
        );

        // Reaching 0 while running cancels wake and stays 0 FPS idle.
        h.state_mut().running = true;
        h.state_mut().remaining_ms = 0;
        let _ = h.step(0.016);
        assert!(!h.animating());
        assert!(
            h.next_wake().is_none(),
            "finished countdown must stay 0 FPS idle"
        );
    }

    #[test]
    fn countdown_fires_on_finish_once_and_on_change_on_start() {
        struct State {
            running: bool,
            remaining_ms: i64,
        }

        let finish_count = Rc::new(Cell::new(0usize));
        let change_count = Rc::new(Cell::new(0usize));
        let fin_clone = Rc::clone(&finish_count);
        let chg_clone = Rc::clone(&change_count);

        let mut h = RuneTestHarness::new(
            State {
                running: false,
                remaining_ms: 5_000,
            },
            move |s, cx| {
                let fin_cb = Rc::clone(&fin_clone);
                let chg_cb = Rc::clone(&chg_clone);
                Countdown::new(s.remaining_ms)
                    .key("cd-cb")
                    .running(s.running)
                    .on_change_any(move |_, _| {
                        chg_cb.set(chg_cb.get() + 1);
                    })
                    .on_finish_any(move |_| {
                        fin_cb.set(fin_cb.get() + 1);
                    })
                    .build(cx)
            },
            (600.0, 400.0),
        );

        let _ = h.step(0.016);
        assert_eq!(change_count.get(), 0);
        assert_eq!(finish_count.get(), 0);

        // Start running.
        h.state_mut().running = true;
        let _ = h.step(0.016);
        assert_eq!(change_count.get(), 1);
        assert_eq!(finish_count.get(), 0);

        // Reach zero: on_finish fires once even across repeated frames.
        h.state_mut().remaining_ms = 0;
        let _ = h.step(0.016);
        assert_eq!(finish_count.get(), 1);
        h.invalidate();
        let _ = h.step(0.016);
        assert_eq!(finish_count.get(), 1);
        assert!(h.next_wake().is_none());

        // Reset back above zero and finish again -> fires a second time.
        h.state_mut().remaining_ms = 3_000;
        let _ = h.step(0.016);
        h.state_mut().remaining_ms = 0;
        let _ = h.step(0.016);
        assert_eq!(finish_count.get(), 2);
    }
}
