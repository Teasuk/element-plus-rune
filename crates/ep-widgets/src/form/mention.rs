//! Element Plus `2.14.10` `Mention` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/mention/`,
//! `.ref/element-plus/packages/theme-chalk/src/mention.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/common/var.scss` (`$mention`).
//!
//! Key parity & Rune invariants:
//! - Single-character trigger prefixes (default `["@"]`), configurable `split` delimiter
//!   (default `" "`), `whole` Backspace deletion (with optional `check_is_whole`), and
//!   `Text` / `Textarea` modes.
//! - Built strictly on canonical primitives: [`FieldChrome`], [`FieldClearButton`],
//!   [`PopperFrame`], [`MenuRow`] (`Spring::NONE` + `Anim::INSTANT`),
//!   [`PopupDismiss::attach_outside_press`], [`CircularArc`], [`Slot`], and
//!   [`PartModifiers<MentionPart>`].
//! - Popup rows and clear button preserve focus on press (`.preserve_focus_on_press(true)`);
//!   keyboard active highlight and silent pointer hover (`update_in_place_silent` +
//!   `tx.live_only()`) stay strictly mutually exclusive.
//! - Lazy i18n copy (`loading_text`) resolves from `cx.locale().mention.loading` in `.build(cx)`.
//! - Instance-isolated [`WidgetStore`] state (zero `thread_local!`), full native IME via caller
//!   [`TextEdit`]+[`EditLens`] or `UiCtx` [`TextEditPool`], plus interactive store fallback when
//!   neither is attached.
//! - Strict `0 FPS` idle when closed or settled (`loading == false` or `!theme.motion`).

use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, Cursor, EditLens, El, HasPopup, Key, KeyEvent, KeyHandler, Live,
    LoopSpec, ScrollSpec, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::ime::{mirror_slot_edit, mirror_slot_text, write_slot_text};
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, FieldChrome, FieldClearButton, MenuRow, MenuRowPalette,
    PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode, Slot,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

const DEFAULT_OPTION_HEIGHT: f32 = 34.0;
const DEFAULT_OPTION_MIN_WIDTH: f32 = 100.0;
const DEFAULT_MAX_HEIGHT: f32 = 174.0;
const DEFAULT_LIST_PAD_Y: f32 = 6.0;
const DEFAULT_OPTION_PAD_X: f32 = 20.0;
const DEFAULT_HEADER_FOOTER_PAD: f32 = 10.0;
const DEFAULT_LOADING_PAD_Y: f32 = 10.0;
const DEFAULT_LOADING_SPINNER_SIZE: f32 = 14.0;
const DEFAULT_TEXTAREA_ROWS: usize = 3;
const DEFAULT_TEXTAREA_MIN_HEIGHT: f32 = 54.0;
const DEFAULT_POPUP_OFFSET: f32 = 4.0;
const SPINNER_ROTATE_PERIOD_SECS: f64 = 2.0;

/// Type-erased value change / input callback `(state, value, tx)`.
pub type MentionChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Type-erased search callback `(state, pattern, prefix, tx)`.
pub type MentionSearchFn = Rc<dyn Fn(StateAccess<'_>, &str, &str, &mut Tx)>;
/// Type-erased select callback `(state, option, prefix, tx)`.
pub type MentionSelectFn = Rc<dyn Fn(StateAccess<'_>, &MentionOption, &str, &mut Tx)>;
/// Type-erased whole-mention deletion callback `(state, pattern, prefix, tx)`.
pub type MentionWholeRemoveFn = Rc<dyn Fn(StateAccess<'_>, &str, &str, &mut Tx)>;
/// Custom filter predicate `(pattern, option) -> bool`.
pub type MentionFilterFn = Rc<dyn Fn(&str, &MentionOption) -> bool>;
/// Custom whole-mention predicate `(pattern, prefix) -> bool`.
pub type MentionCheckWholeFn = Rc<dyn Fn(&str, &str) -> bool>;
/// Custom option label renderer `(option, index, cx) -> El`.
pub type MentionLabelRenderFn = Rc<dyn Fn(&MentionOption, usize, &UiCtx) -> El>;

/// Input element mode matching Element Plus `el-mention`'s `type` prop (`"text"` | `"textarea"`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MentionType {
    #[default]
    Text,
    Textarea,
}

/// Option entry matching Element Plus `MentionOption` (`value`, optional `label`, `disabled`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MentionOption {
    pub value: String,
    pub label: Option<String>,
    pub disabled: bool,
    /// Optional metadata string (e.g., avatar initials, URL, or role) usable in custom renderers.
    pub extra: Option<String>,
}

impl MentionOption {
    /// Creates an enabled option whose display label falls back to `value`.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: None,
            disabled: false,
            extra: None,
        }
    }

    /// Creates an enabled option with explicit `value` and `label`.
    pub fn with_label(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: Some(label.into()),
            disabled: false,
            extra: None,
        }
    }

    /// Sets an explicit display label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Marks the option as disabled (skipped by keyboard navigation and unselectable).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches optional metadata string for custom `label_renderer` closures.
    pub fn extra(mut self, extra: impl Into<String>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    /// Resolves the visible label text (`label` if non-empty, otherwise `value`).
    pub fn display_label(&self) -> &str {
        self.label
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.value)
    }
}

/// Active trigger context mirroring Element Plus `MentionCtx` (`packages/components/mention/src/types.ts`).
/// All string offsets are valid UTF-8 byte indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionCtx {
    pub pattern: String,
    pub start: usize,
    pub end: usize,
    pub prefix: String,
    pub prefix_index: usize,
    pub split_index: Option<usize>,
    pub selection_end: usize,
}

/// Semantic sub-parts of [`Mention`] customizable via [`PartModifiers<MentionPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MentionPart {
    Root,
    Field,
    Popup,
    List,
    Option,
    Header,
    Footer,
    Loading,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct MentionRuntimeState {
    open: bool,
    focused: bool,
    mention_ctx: Option<MentionCtx>,
    kb_active_idx: Option<usize>,
    pointer_hover_idx: Option<usize>,
    value: String,
    caret: usize,
    initialized: bool,
    last_controlled_value: Option<String>,
    last_search: Option<(String, String)>,
}

#[derive(Clone)]
struct MentionTriggerRect(Live<[f32; 4]>);

impl Default for MentionTriggerRect {
    fn default() -> Self {
        Self(Live::new([0.0; 4]))
    }
}

/// Clamps `byte_idx` backward onto a valid UTF-8 char boundary in `s`.
fn clamp_char_boundary(s: &str, byte_idx: usize) -> usize {
    let mut i = byte_idx.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Case-insensitive substring filter mirroring `filterOption` in
/// `.ref/element-plus/packages/components/mention/src/helper.ts`.
pub fn default_filter_option(pattern: &str, option: &MentionOption) -> bool {
    let lower = pattern.to_lowercase();
    option.display_label().to_lowercase().contains(&lower)
}

/// Resolves the active [`MentionCtx`] scanning backward from `caret_byte`, mirroring
/// `getMentionCtx` in `.ref/element-plus/packages/components/mention/src/helper.ts`.
pub fn get_mention_ctx(
    text: &str,
    caret_byte: usize,
    prefixes: &[String],
    split: &str,
) -> Option<MentionCtx> {
    if prefixes.is_empty() {
        return None;
    }
    let selection_end = clamp_char_boundary(text, caret_byte);
    let split_char = split.chars().next();
    let mut split_index: Option<usize> = None;

    for (i, ch) in text[..selection_end].char_indices().rev() {
        if split_index.is_none() && (Some(ch) == split_char || ch == '\n' || ch == '\r') {
            split_index = Some(i);
            continue;
        }
        if prefixes.iter().any(|p| p.chars().next() == Some(ch) && p.chars().count() == 1) {
            let start = i + ch.len_utf8();
            let end = split_index.unwrap_or(selection_end);
            let pattern = text[start..end].to_owned();
            return Some(MentionCtx {
                pattern,
                start,
                end,
                prefix: ch.to_string(),
                prefix_index: i,
                split_index,
                selection_end,
            });
        }
    }
    None
}

/// Replaces the active mention pattern with `option_value` and ensures trailing `split`
/// delimiter without duplicating an existing separator, mirroring `handleSelect` in `mention.vue`.
///
/// Returns `(new_value, new_caret_byte)`.
pub fn apply_mention_selection(
    text: &str,
    ctx: &MentionCtx,
    option_value: &str,
    split: &str,
) -> (String, usize) {
    let start = clamp_char_boundary(text, ctx.start);
    let end = clamp_char_boundary(text, ctx.end).max(start);
    let new_end_part = &text[end..];
    let already_separated = !split.is_empty() && new_end_part.starts_with(split);
    let middle = if already_separated {
        option_value.to_owned()
    } else {
        format!("{option_value}{split}")
    };
    let mut out = String::with_capacity(start + middle.len() + new_end_part.len());
    out.push_str(&text[..start]);
    out.push_str(&middle);
    out.push_str(new_end_part);
    let next_caret = start + middle.len() + if already_separated { split.len() } else { 0 };
    let clamped = clamp_char_boundary(&out, next_caret);
    (out, clamped)
}

/// Attempts Element Plus `whole` Backspace deletion when caret sits immediately after a complete
/// mention token and its split delimiter. Returns `Some((new_value, new_caret_byte))` when deleted.
pub fn try_whole_remove(
    text: &str,
    ctx: &MentionCtx,
    options: &[MentionOption],
    check_is_whole: Option<&MentionCheckWholeFn>,
) -> Option<(String, usize)> {
    let split_index = ctx.split_index?;
    let sep_len = text.get(split_index..)?.chars().next()?.len_utf8();
    if split_index + sep_len != ctx.selection_end {
        return None;
    }
    let is_whole = match check_is_whole {
        Some(pred) => pred(&ctx.pattern, &ctx.prefix),
        None => options.iter().any(|o| o.value == ctx.pattern),
    };
    if !is_whole {
        return None;
    }
    let prefix_idx = clamp_char_boundary(text, ctx.prefix_index);
    let tail_start = clamp_char_boundary(text, split_index + sep_len);
    let mut out = String::with_capacity(prefix_idx + text.len().saturating_sub(tail_start));
    out.push_str(&text[..prefix_idx]);
    out.push_str(&text[tail_start..]);
    Some((out, prefix_idx))
}

fn filter_options(
    options: &[MentionOption],
    ctx: Option<&MentionCtx>,
    filter_enabled: bool,
    filter_fn: Option<&MentionFilterFn>,
) -> Vec<MentionOption> {
    let Some(ctx) = ctx else {
        return options.to_vec();
    };
    if !filter_enabled {
        return options.to_vec();
    }
    options
        .iter()
        .filter(|opt| match filter_fn {
            Some(f) => f(&ctx.pattern, opt),
            None => default_filter_option(&ctx.pattern, opt),
        })
        .cloned()
        .collect()
}

fn first_enabled_option_idx(options: &[MentionOption]) -> Option<usize> {
    options.iter().position(|o| !o.disabled)
}

fn step_enabled_option_idx(
    options: &[MentionOption],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let len = options.len();
    if len == 0 || options.iter().all(|o| o.disabled) {
        return None;
    }
    let start = match current {
        Some(i) if i < len => i as isize,
        _ if delta >= 0 => -1,
        _ => len as isize,
    };
    for step in 1..=len {
        let idx = (start + delta * step as isize).rem_euclid(len as isize) as usize;
        if !options[idx].disabled {
            return Some(idx);
        }
    }
    None
}

/// Element Plus `2.14.10` `Mention` input and floating suggestion dropdown builder.
pub struct Mention {
    key: String,
    value: Option<String>,
    default_value: String,
    edit: Option<(TextEdit, EditLens)>,
    options: Vec<MentionOption>,
    prefixes: Vec<String>,
    split: String,
    mention_type: MentionType,
    rows: usize,
    placeholder: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: Option<bool>,
    readonly: bool,
    clearable: bool,
    placement: Placement,
    show_arrow: bool,
    offset: f32,
    whole: bool,
    check_is_whole: Option<MentionCheckWholeFn>,
    filter_enabled: bool,
    filter_fn: Option<MentionFilterFn>,
    loading: bool,
    loading_text: Option<String>,
    width: Option<f32>,
    max_height: f32,
    min_popup_width: f32,
    label_renderer: Option<MentionLabelRenderFn>,
    header: Option<Slot>,
    footer: Option<Slot>,
    loading_slot: Option<Slot>,
    on_change: Vec<MentionChangeFn>,
    on_input: Vec<MentionChangeFn>,
    on_search: Vec<MentionSearchFn>,
    on_select: Vec<MentionSelectFn>,
    on_whole_remove: Vec<MentionWholeRemoveFn>,
    on_focus: Vec<TxHandler>,
    on_blur: Vec<TxHandler>,
    parts: PartModifiers<MentionPart>,
}

impl Default for Mention {
    fn default() -> Self {
        Self::new()
    }
}

impl Mention {
    /// Creates a new [`Mention`] builder with Element Plus `2.14.10` defaults
    /// (`prefix = ["@"]`, `split = " "`, `placement = BottomStart`, `max_height = 174.0`).
    pub fn new() -> Self {
        Self {
            key: String::from("ep-mention"),
            value: None,
            default_value: String::new(),
            edit: None,
            options: Vec::new(),
            prefixes: vec![String::from("@")],
            split: String::from(" "),
            mention_type: MentionType::Text,
            rows: DEFAULT_TEXTAREA_ROWS,
            placeholder: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: None,
            readonly: false,
            clearable: false,
            placement: Placement::BottomStart,
            show_arrow: false,
            offset: DEFAULT_POPUP_OFFSET,
            whole: false,
            check_is_whole: None,
            filter_enabled: true,
            filter_fn: None,
            loading: false,
            loading_text: None,
            width: None,
            max_height: DEFAULT_MAX_HEIGHT,
            min_popup_width: DEFAULT_OPTION_MIN_WIDTH,
            label_renderer: None,
            header: None,
            footer: None,
            loading_slot: None,
            on_change: Vec::new(),
            on_input: Vec::new(),
            on_search: Vec::new(),
            on_select: Vec::new(),
            on_whole_remove: Vec::new(),
            on_focus: Vec::new(),
            on_blur: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix; sub-elements derive `"{key}/box"`, `"{key}/input"`,
    /// `"{key}/clear"`, `"{key}/popup"`, `"{key}/list"`, and `"{key}/opt-{i}"`.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets a controlled string value (takes precedence over uncontrolled internal state).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets an optional controlled string value.
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = value;
        self
    }

    /// Sets the initial value when uncontrolled.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Binds a controlled Rune [`TextEdit`] and [`EditLens`] for full native IME editing.
    pub fn edit(mut self, edit: TextEdit, lens: EditLens) -> Self {
        self.edit = Some((edit, lens));
        self
    }

    /// Sets mention suggestion options.
    pub fn options(mut self, options: impl IntoIterator<Item = MentionOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// Sets a single trigger prefix character string (default `"@"`).
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        let p = prefix.into();
        if !p.is_empty() {
            self.prefixes = vec![p];
        }
        self
    }

    /// Sets multiple single-character trigger prefixes (e.g. `["@", "#"]`).
    pub fn prefixes<I, S>(mut self, prefixes: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let next: Vec<String> = prefixes
            .into_iter()
            .map(Into::into)
            .filter(|p| p.chars().count() == 1)
            .collect();
        if !next.is_empty() {
            self.prefixes = next;
        }
        self
    }

    /// Sets the mention delimiter appended after selecting an option (default `" "`).
    pub fn split(mut self, split: impl Into<String>) -> Self {
        let s = split.into();
        if s.chars().count() == 1 {
            self.split = s;
        }
        self
    }

    /// Chooses single-line `Text` or multi-line `Textarea` input mode.
    pub fn mention_type(mut self, ty: MentionType) -> Self {
        self.mention_type = ty;
        self
    }

    /// Shorthand for `.mention_type(MentionType::Textarea)`.
    pub fn textarea(mut self, enabled: bool) -> Self {
        self.mention_type = if enabled {
            MentionType::Textarea
        } else {
            MentionType::Text
        };
        self
    }

    /// Number of visible text rows in `Textarea` mode (default `3`).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Sets placeholder text shown when empty.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets explicit control size (`Large`, `Default`, `Small`); defaults to enclosing scope.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the `FieldChrome` surface variant (default `Outlined`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Overrides validation status (inherits `cx.field_status()` when unset).
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Disables input and dropdown interaction (monotonically merged with `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Marks the input read-only (blocks edits and suggestion dropdown opening).
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Shows a `FieldClearButton` when non-empty in single-line mode.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Sets popup placement (`Bottom`, `BottomStart`, `Top`, `TopStart`, etc.).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Whether the dropdown panel renders an aligned pointer arrow.
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Gap distance between input field and floating dropdown panel (default `4.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.0);
        self
    }

    /// Enables deleting an entire completed mention token on Backspace after the split char.
    pub fn whole(mut self, whole: bool) -> Self {
        self.whole = whole;
        self
    }

    /// Overrides whole-mention detection predicate `(pattern, prefix) -> bool`.
    pub fn check_is_whole(mut self, pred: impl Fn(&str, &str) -> bool + 'static) -> Self {
        self.check_is_whole = Some(Rc::new(pred));
        self
    }

    /// Enables or disables default option filtering against the typed pattern.
    pub fn filter_enabled(mut self, enabled: bool) -> Self {
        self.filter_enabled = enabled;
        self
    }

    /// Sets a custom option filter predicate `(pattern, option) -> bool`.
    pub fn filter_option(mut self, pred: impl Fn(&str, &MentionOption) -> bool + 'static) -> Self {
        self.filter_enabled = true;
        self.filter_fn = Some(Rc::new(pred));
        self
    }

    /// Controls whether the dropdown shows the loading indicator state.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Overrides the loading label (defaults lazily to `cx.locale().mention.loading`).
    pub fn loading_text(mut self, text: impl Into<String>) -> Self {
        self.loading_text = Some(text.into());
        self
    }

    /// Fixes the field container width in logical points (defaults to `w_full()`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Maximum scrollable height of the suggestion list (default `174.0`).
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(DEFAULT_OPTION_HEIGHT);
        self
    }

    /// Minimum dropdown panel width (default `100.0`).
    pub fn min_popup_width(mut self, min_width: f32) -> Self {
        self.min_popup_width = min_width.max(0.0);
        self
    }

    /// Supplies a custom option row label renderer `(option, index, cx) -> El`.
    pub fn label_renderer(
        mut self,
        renderer: impl Fn(&MentionOption, usize, &UiCtx) -> El + 'static,
    ) -> Self {
        self.label_renderer = Some(Rc::new(renderer));
        self
    }

    /// Optional header slot rendered above the option list.
    pub fn header(mut self, slot: impl Into<Slot>) -> Self {
        self.header = Some(slot.into());
        self
    }

    /// Optional footer slot rendered below the option list.
    pub fn footer(mut self, slot: impl Into<Slot>) -> Self {
        self.footer = Some(slot.into());
        self
    }

    /// Optional custom loading slot overriding default spinner + localized text.
    pub fn loading_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.loading_slot = Some(slot.into());
        self
    }

    /// Fires when text changes with concrete app state `S`.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change.push(Rc::new(move |s, val, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Fires when text changes (state-erased).
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change.push(Rc::new(f));
        self
    }

    /// Fires on input updates with concrete app state `S`.
    pub fn on_input<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_input.push(Rc::new(move |s, val, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Fires on input updates (state-erased).
    pub fn on_input_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_input.push(Rc::new(f));
        self
    }

    /// Fires when an active mention trigger search runs `(pattern, prefix)`.
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &str, &str) + 'static) -> Self {
        self.on_search.push(Rc::new(move |s, pat, pfx, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, pat, pfx);
            }
        }));
        self
    }

    /// Fires when an active mention trigger search runs (state-erased).
    pub fn on_search_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_search.push(Rc::new(f));
        self
    }

    /// Fires when a user selects an option from the dropdown `(option, prefix)`.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &MentionOption, &str) + 'static,
    ) -> Self {
        self.on_select.push(Rc::new(move |s, opt, pfx, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, opt, pfx);
            }
        }));
        self
    }

    /// Fires when a user selects an option from the dropdown (state-erased).
    pub fn on_select_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &MentionOption, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_select.push(Rc::new(f));
        self
    }

    /// Fires when `whole` Backspace removes a complete mention `(pattern, prefix)`.
    pub fn on_whole_remove<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &str) + 'static,
    ) -> Self {
        self.on_whole_remove.push(Rc::new(move |s, pat, pfx, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, pat, pfx);
            }
        }));
        self
    }

    /// Fires when `whole` Backspace removes a complete mention (state-erased).
    pub fn on_whole_remove_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_whole_remove.push(Rc::new(f));
        self
    }

    /// Fires when the input receives focus.
    pub fn on_focus(mut self, handler: TxHandler) -> Self {
        self.on_focus.push(handler);
        self
    }

    /// Fires when the input loses focus.
    pub fn on_blur(mut self, handler: TxHandler) -> Self {
        self.on_blur.push(handler);
        self
    }

    /// Customizes a semantic sub-part element via [`PartModifiers<MentionPart>`].
    pub fn map_part(
        mut self,
        part: MentionPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the [`Mention`] widget tree and pushes any open suggestion dropdown via
    /// [`UiCtx::push_popup`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let box_key = format!("{key}/box");
        let input_key = format!("{key}/input");
        let popup_key = format!("{key}/popup");

        let size = self.size.or_else(|| cx.field_size()).unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let placeholder = self.placeholder.unwrap_or_default();
        let loading_text = self
            .loading_text
            .unwrap_or_else(|| cx.locale().mention.loading.clone());

        // Resolve runtime state in `WidgetStore` (instance-isolated, zero `thread_local!`).
        let mut rt = store.get_or_insert_with(&scope, &key, || MentionRuntimeState {
            value: self
                .value
                .clone()
                .unwrap_or_else(|| self.default_value.clone()),
            caret: self
                .value
                .as_ref()
                .map_or(self.default_value.len(), String::len),
            initialized: true,
            last_controlled_value: self.value.clone(),
            ..MentionRuntimeState::default()
        });
        if !rt.initialized {
            rt.value = self
                .value
                .clone()
                .unwrap_or_else(|| self.default_value.clone());
            rt.caret = rt.value.len();
            rt.initialized = true;
            rt.last_controlled_value = self.value.clone();
            store.set_silent(&scope, &key, rt.clone());
        }

        // Resolve active TextEdit source (caller EditLens, pooled TextEditPool, or store fallback).
        let is_textarea = self.mention_type == MentionType::Textarea;
        let using_controlled_edit = self.edit.is_some();
        let pooled_seed = if !using_controlled_edit && cx.has_text_edit_pool() {
            let seed_str = self
                .value
                .clone()
                .unwrap_or_else(|| self.default_value.clone());
            let seed_ed = TextEdit::new(seed_str);
            if let Some(ref ctrl_val) = self.value
                && rt.last_controlled_value.as_deref() != Some(ctrl_val.as_str())
            {
                let live_ed = cx.resolve_pooled_text_edit(&input_key, &seed_ed);
                if live_ed.text != *ctrl_val {
                    write_slot_text(&store, &scope, &input_key, ctrl_val.clone());
                }
                rt.last_controlled_value = Some(ctrl_val.clone());
                rt.value = ctrl_val.clone();
                store.set_silent(&scope, &key, rt.clone());
            }
            Some(seed_ed)
        } else {
            None
        };

        let edit_binding: Option<(TextEdit, EditLens)> = if let Some(pair) = self.edit {
            Some(pair)
        } else if let Some(seed) = pooled_seed {
            let ed = cx.resolve_pooled_text_edit(&input_key, &seed);
            cx.pooled_text_edit_lens(&input_key, seed)
                .map(|lens| (ed, lens))
        } else {
            None
        };

        let current_text = match (&edit_binding, &self.value) {
            (Some((ed, _)), _) => ed.text.clone(),
            (None, Some(v)) => v.clone(),
            (None, None) => rt.value.clone(),
        };

        // Compute filtered options and dropdown visibility.
        let filtered_options = filter_options(
            &self.options,
            rt.mention_ctx.as_ref(),
            self.filter_enabled,
            self.filter_fn.as_ref(),
        );
        let dropdown_visible = !disabled
            && !self.readonly
            && rt.open
            && (!filtered_options.is_empty() || self.loading);

        // Shared rect handle for `PopupDismiss::attach_outside_press`.
        let trigger_rect = store
            .get_or_insert_with(&scope, &box_key, MentionTriggerRect::default)
            .0;

        let shared = Rc::new(MentionShared {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            input_key: input_key.clone(),
            prefixes: self.prefixes,
            split: self.split,
            mention_type: self.mention_type,
            readonly: self.readonly,
            whole: self.whole,
            options: self.options,
            filtered_options: filtered_options.clone(),
            check_is_whole: self.check_is_whole,
            filter_enabled: self.filter_enabled,
            filter_fn: self.filter_fn,
            on_change: self.on_change,
            on_input: self.on_input,
            on_search: self.on_search,
            on_select: self.on_select,
            on_whole_remove: self.on_whole_remove,
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            lens: edit_binding.as_ref().map(|(_, l)| l.clone()),
            uncontrolled_text: self.value.is_none(),
        });

        let fg_color = FieldChrome::text_color(theme, self.variant, status, disabled);
        let base_font = theme.font_base();
        let line_h = (base_font.size * theme.font_line_height_primary).ceil();
        let textarea_h = ((self.rows as f32) * line_h + 12.0).max(DEFAULT_TEXTAREA_MIN_HEIGHT);

        let mut field_input = if let Some((edit, lens)) = edit_binding {
            let mut ti = text_input(&edit, base_font)
                .key(input_key.clone())
                .label(if placeholder.is_empty() {
                    String::from("Mention")
                } else {
                    placeholder.clone()
                })
                .color(fg_color)
                .caret(fg_color, theme.primary.base.alpha(0.22))
                .placeholder(placeholder.clone(), theme.text_color_placeholder)
                .disabled(disabled)
                .read_only(self.readonly)
                .expanded(dropdown_visible)
                .has_popup(HasPopup::Listbox);
            if is_textarea {
                ti = ti.w_full().min_h(textarea_h).align_y(Align::Start);
            } else {
                ti = ti.single_line().h_full().align_y(Align::Center);
            }
            if !disabled {
                ti = ti
                    .on_edit_handler(lens)
                    .on_input_key_handler(build_text_input_key_handler(Rc::clone(&shared)))
                    .on_input_change_handler(build_text_input_change_handler(Rc::clone(&shared)))
                    .on_input_selection_handler(build_text_input_selection_handler(Rc::clone(
                        &shared,
                    )))
                    .on_focus_change_handler(build_focus_handler(Rc::clone(&shared)));
            }
            ti
        } else {
            build_fallback_textbox(
                &input_key,
                &current_text,
                &placeholder,
                is_textarea,
                textarea_h,
                fg_color,
                disabled,
                self.readonly,
                dropdown_visible,
                Rc::clone(&shared),
                theme,
            )
        };

        if !disabled && self.clearable && !is_textarea && !self.readonly && !current_text.is_empty()
        {
            let clr = FieldClearButton::new(
                format!("{key}/clear"),
                cx.locale().common.clear.clone(),
            )
                .preserve_focus_on_press(true)
                .on_press(build_clear_handler(Rc::clone(&shared)))
                .build(cx);
            field_input = row()
                .w_full()
                .h_full()
                .gap(4.0)
                .center_y()
                .child(field_input.grow(1.0).min_w(0.0))
                .child(clr);
        }

        let chrome = FieldChrome::new(&key)
            .variant(self.variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .focused_opt((!disabled).then_some(rt.focused || dropdown_visible))
            .track_focus_within(false);
        let chrome = if let Some(w) = self.width {
            chrome.width(w)
        } else {
            chrome
        };

        let mut field_box = if is_textarea {
            let pad_x = FieldChrome::default_pad_x(size);
            let mut ta_box = col()
                .key(box_key.clone())
                .min_h(textarea_h)
                .px(pad_x)
                .py(6.0)
                .child(field_input);
            ta_box = if let Some(w) = self.width {
                ta_box.w(w)
            } else {
                ta_box.w_full()
            };
            chrome.apply(ta_box, cx)
        } else {
            chrome.shell(field_input, cx)
        };

        // Compose trigger-rect tracking (for `PopupDismiss::attach_outside_press`) and
        // trigger-width measurement (for `PopperFrame` `MinTrigger`) into ONE `on_layout_any`
        // slot so neither observer overwrites the other.
        let rect_writer = trigger_rect.clone();
        let obs_store = store.clone();
        let obs_scope = scope.clone();
        let obs_key = box_key.clone();
        // Refresh `last_seen_epoch` while the trigger stays mounted so closed triggers survive GC.
        let _ = obs_store.trigger_width(&obs_scope, &obs_key);
        field_box = field_box.on_layout_any(move |rect, tx| {
            rect_writer.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && obs_store.set_trigger_width(&obs_scope, &obs_key, rect[2]);
            if !(dropdown_visible && width_changed) {
                tx.live_only();
            }
        });
        let field_box = self.parts.apply_part(MentionPart::Field, field_box, theme);

        // Emit floating suggestion dropdown when visible.
        if dropdown_visible {
            let popup_el = build_popup(PopupBuildSpec {
                cx,
                popup_key: &popup_key,
                anchor_key: &box_key,
                input_key: &input_key,
                placement: resolve_placement(self.placement, self.show_arrow),
                show_arrow: self.show_arrow,
                offset: self.offset,
                max_height: self.max_height,
                min_popup_width: self.min_popup_width,
                loading: self.loading,
                loading_text: &loading_text,
                loading_slot: self.loading_slot.as_ref(),
                header: self.header.as_ref(),
                footer: self.footer.as_ref(),
                label_renderer: self.label_renderer.as_ref(),
                options: &filtered_options,
                kb_active_idx: rt.kb_active_idx,
                trigger_rect,
                shared: Rc::clone(&shared),
                parts: &self.parts,
            });
            cx.push_popup(popup_el);
        }

        let mut root = col().key(key).min_w(0.0).child(field_box);
        root = if let Some(w) = self.width {
            root.w(w)
        } else {
            root.w_full()
        };
        self.parts.apply_root(root, theme)
    }
}

struct MentionShared {
    store: WidgetStore,
    scope: String,
    key: String,
    input_key: String,
    prefixes: Vec<String>,
    split: String,
    mention_type: MentionType,
    readonly: bool,
    whole: bool,
    options: Vec<MentionOption>,
    filtered_options: Vec<MentionOption>,
    check_is_whole: Option<MentionCheckWholeFn>,
    filter_enabled: bool,
    filter_fn: Option<MentionFilterFn>,
    on_change: Vec<MentionChangeFn>,
    on_input: Vec<MentionChangeFn>,
    on_search: Vec<MentionSearchFn>,
    on_select: Vec<MentionSelectFn>,
    on_whole_remove: Vec<MentionWholeRemoveFn>,
    on_focus: Vec<TxHandler>,
    on_blur: Vec<TxHandler>,
    lens: Option<EditLens>,
    uncontrolled_text: bool,
}

impl MentionShared {
    fn sync_context(
        &self,
        mut s: StateAccess<'_>,
        text: &str,
        caret: usize,
        emit_search: bool,
        tx: &mut Tx,
    ) {
        if self.readonly {
            return;
        }
        let ctx = get_mention_ctx(text, caret, &self.prefixes, &self.split);
        let mut search_to_emit: Option<(String, String)> = None;
        let mut state_changed = false;

        self.store.update_in_place_silent(
            &self.scope,
            &self.key,
            MentionRuntimeState::default,
            |st| {
                let prev_open = st.open;
                let prev_ctx = st.mention_ctx.clone();
                if let Some(ref c) = ctx
                    && c.split_index.is_none()
                {
                    let filtered = filter_options(
                        &self.options,
                        Some(c),
                        self.filter_enabled,
                        self.filter_fn.as_ref(),
                    );
                    st.open = true;
                    st.mention_ctx = Some(c.clone());
                    let pair = (c.prefix.clone(), c.pattern.clone());
                    if st.last_search.as_ref() != Some(&pair) {
                        st.last_search = Some(pair.clone());
                        if emit_search {
                            search_to_emit = Some((c.pattern.clone(), c.prefix.clone()));
                        }
                        st.kb_active_idx = first_enabled_option_idx(&filtered);
                        st.pointer_hover_idx = None;
                    } else if !prev_open {
                        st.kb_active_idx = first_enabled_option_idx(&filtered);
                        st.pointer_hover_idx = None;
                    }
                    state_changed = !prev_open || prev_ctx.as_ref() != Some(c);
                } else {
                    st.open = false;
                    st.mention_ctx = ctx;
                    st.kb_active_idx = None;
                    st.pointer_hover_idx = None;
                    st.last_search = None;
                    state_changed = prev_open;
                }
            },
        );

        if state_changed || search_to_emit.is_some() {
            self.store
                .update(&self.scope, &self.key, MentionRuntimeState::default, |_| {});
        }
        if let Some((pattern, prefix)) = search_to_emit {
            for cb in &self.on_search {
                cb(s.reborrow(), &pattern, &prefix, tx);
            }
        }
    }

    fn emit_value_changed(&self, mut s: StateAccess<'_>, val: &str, tx: &mut Tx) {
        if !self.uncontrolled_text {
            self.store.update_in_place_silent(
                &self.scope,
                &self.key,
                MentionRuntimeState::default,
                |rt| {
                    rt.last_controlled_value = Some(val.to_owned());
                },
            );
        }
        for cb in &self.on_input {
            cb(s.reborrow(), val, tx);
        }
        for cb in &self.on_change {
            cb(s.reborrow(), val, tx);
        }
    }

    fn close_dropdown(&self, tx: &mut Tx) {
        let mut changed = false;
        self.store.update_in_place_silent(
            &self.scope,
            &self.key,
            MentionRuntimeState::default,
            |st| {
                if st.open || st.kb_active_idx.is_some() {
                    st.open = false;
                    st.kb_active_idx = None;
                    st.pointer_hover_idx = None;
                    changed = true;
                }
            },
        );
        if changed {
            self.store
                .update(&self.scope, &self.key, MentionRuntimeState::default, |_| {});
            tx.instant();
        } else {
            tx.live_only();
        }
    }

    fn select_option(&self, mut s: StateAccess<'_>, opt: &MentionOption, tx: &mut Tx) {
        if opt.disabled {
            return;
        }
        let st = self
            .store
            .get::<MentionRuntimeState>(&self.scope, &self.key)
            .unwrap_or_default();
        let Some(ref ctx) = st.mention_ctx else {
            self.close_dropdown(tx);
            return;
        };

        let (current_val, _) = self.read_live_text_and_caret(s.reborrow(), &st);
        let (next_val, next_caret) = apply_mention_selection(&current_val, ctx, &opt.value, &self.split);

        if let Some(ref lens) = self.lens
            && let Some(ed) = lens.try_call(s.reborrow())
        {
            ed.text = next_val.clone();
            ed.set_caret(next_caret);
            ed.cancel_composition();
            mirror_slot_edit(&self.store, &self.scope, &self.input_key, ed);
        } else {
            mirror_slot_text(&self.store, &self.scope, &self.input_key, &next_val);
        }

        let prefix = ctx.prefix.clone();
        self.store
            .update(&self.scope, &self.key, MentionRuntimeState::default, |rt| {
                if self.uncontrolled_text {
                    rt.value = next_val.clone();
                }
                rt.caret = next_caret;
                rt.open = false;
                rt.mention_ctx = get_mention_ctx(&next_val, next_caret, &self.prefixes, &self.split);
                rt.kb_active_idx = None;
                rt.pointer_hover_idx = None;
                rt.last_search = None;
            });

        self.emit_value_changed(s.reborrow(), &next_val, tx);
        for cb in &self.on_select {
            cb(s.reborrow(), opt, &prefix, tx);
        }
        tx.focus(&self.input_key, false);
        tx.instant();
    }

    fn read_live_text_and_caret(
        &self,
        s: StateAccess<'_>,
        st: &MentionRuntimeState,
    ) -> (String, usize) {
        if let Some(ref lens) = self.lens
            && let Some(ed) = lens.try_call(s)
        {
            return (ed.text.clone(), ed.focus);
        }
        (st.value.clone(), st.caret.min(st.value.len()))
    }
}

fn resolve_placement(placement: Placement, show_arrow: bool) -> Placement {
    match (placement, show_arrow) {
        (Placement::Bottom, false) => Placement::BottomStart,
        (Placement::Top, false) => Placement::TopStart,
        (p, _) => p,
    }
}

fn build_focus_handler(shared: Rc<MentionShared>) -> BoolHandler {
    BoolHandler::from_erased(move |mut s, focused, tx| {
        if focused {
            let st = shared
                .store
                .update(&shared.scope, &shared.key, MentionRuntimeState::default, |rt| {
                    rt.focused = true;
                });
            let (cur, caret) = shared.read_live_text_and_caret(s.reborrow(), &st);
            shared.sync_context(s.reborrow(), &cur, caret, true, tx);
            for h in &shared.on_focus {
                h.call(s.reborrow(), tx);
            }
        } else {
            shared
                .store
                .update(&shared.scope, &shared.key, MentionRuntimeState::default, |rt| {
                    rt.focused = false;
                    rt.open = false;
                    rt.kb_active_idx = None;
                    rt.pointer_hover_idx = None;
                });
            for h in &shared.on_blur {
                h.call(s.reborrow(), tx);
            }
        }
    })
}

fn build_clear_handler(shared: Rc<MentionShared>) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        if let Some(ref lens) = shared.lens
            && let Some(ed) = lens.try_call(s.reborrow())
        {
            ed.text.clear();
            ed.set_caret(0);
            ed.cancel_composition();
            mirror_slot_edit(&shared.store, &shared.scope, &shared.input_key, ed);
        } else {
            mirror_slot_text(&shared.store, &shared.scope, &shared.input_key, "");
        }
        shared
            .store
            .update(&shared.scope, &shared.key, MentionRuntimeState::default, |rt| {
                rt.value.clear();
                rt.caret = 0;
                rt.open = false;
                rt.mention_ctx = None;
                rt.kb_active_idx = None;
                rt.pointer_hover_idx = None;
                rt.last_search = None;
            });
        shared.emit_value_changed(s.reborrow(), "", tx);
        tx.instant();
    })
}

fn build_text_input_change_handler(shared: Rc<MentionShared>) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let Some(ref lens) = shared.lens else {
            return;
        };
        let Some((val, caret)) = lens
            .try_call(s.reborrow())
            .map(|ed| (ed.text.clone(), ed.focus))
        else {
            return;
        };
        mirror_slot_text(&shared.store, &shared.scope, &shared.input_key, &val);
        shared.store.update_in_place_silent(
            &shared.scope,
            &shared.key,
            MentionRuntimeState::default,
            |rt| {
                if shared.uncontrolled_text {
                    rt.value = val.clone();
                }
                rt.caret = caret;
            },
        );
        shared.sync_context(s.reborrow(), &val, caret, true, tx);
        shared.emit_value_changed(s.reborrow(), &val, tx);
    })
}

fn build_text_input_selection_handler(shared: Rc<MentionShared>) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let Some(ref lens) = shared.lens else {
            return;
        };
        let Some((val, caret)) = lens
            .try_call(s.reborrow())
            .map(|ed| (ed.text.clone(), ed.focus))
        else {
            return;
        };
        shared.store.update_in_place_silent(
            &shared.scope,
            &shared.key,
            MentionRuntimeState::default,
            |rt| {
                rt.caret = caret;
            },
        );
        shared.sync_context(s.reborrow(), &val, caret, false, tx);
    })
}

fn build_text_input_key_handler(shared: Rc<MentionShared>) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
            return false;
        }
        let st = shared
            .store
            .get::<MentionRuntimeState>(&shared.scope, &shared.key)
            .unwrap_or_default();

        match &ev.key {
            Key::Down if st.open && !shared.filtered_options.is_empty() => {
                let anchor = st.kb_active_idx.or(st.pointer_hover_idx);
                let next = step_enabled_option_idx(&shared.filtered_options, anchor, 1);
                shared.store.update(
                    &shared.scope,
                    &shared.key,
                    MentionRuntimeState::default,
                    |rt| {
                        rt.kb_active_idx = next;
                        rt.pointer_hover_idx = None;
                    },
                );
                tx.instant();
                true
            }
            Key::Up if st.open && !shared.filtered_options.is_empty() => {
                let anchor = st.kb_active_idx.or(st.pointer_hover_idx);
                let prev = step_enabled_option_idx(&shared.filtered_options, anchor, -1);
                shared.store.update(
                    &shared.scope,
                    &shared.key,
                    MentionRuntimeState::default,
                    |rt| {
                        rt.kb_active_idx = prev;
                        rt.pointer_hover_idx = None;
                    },
                );
                tx.instant();
                true
            }
            Key::Enter if st.open => {
                let idx = st
                    .kb_active_idx
                    .or(st.pointer_hover_idx)
                    .or_else(|| first_enabled_option_idx(&shared.filtered_options));
                if let Some(i) = idx
                    && let Some(opt) = shared.filtered_options.get(i).cloned()
                    && !opt.disabled
                {
                    shared.select_option(s.reborrow(), &opt, tx);
                } else {
                    shared.close_dropdown(tx);
                }
                true
            }
            Key::Escape if st.open => {
                shared.close_dropdown(tx);
                true
            }
            Key::Backspace if shared.whole => {
                let Some(ref lens) = shared.lens else {
                    return false;
                };
                let Some((val, anchor, focus)) = lens
                    .try_call(s.reborrow())
                    .map(|ed| (ed.text.clone(), ed.anchor, ed.focus))
                else {
                    return false;
                };
                if anchor != focus {
                    return false;
                }
                let Some(ctx) = get_mention_ctx(&val, focus, &shared.prefixes, &shared.split)
                else {
                    return false;
                };
                let Some((next_val, next_caret)) =
                    try_whole_remove(&val, &ctx, &shared.options, shared.check_is_whole.as_ref())
                else {
                    return false;
                };
                if let Some(ed) = lens.try_call(s.reborrow()) {
                    ed.text = next_val.clone();
                    ed.set_caret(next_caret);
                    ed.cancel_composition();
                    mirror_slot_edit(&shared.store, &shared.scope, &shared.input_key, ed);
                }
                shared.store.update(
                    &shared.scope,
                    &shared.key,
                    MentionRuntimeState::default,
                    |rt| {
                        if shared.uncontrolled_text {
                            rt.value = next_val.clone();
                        }
                        rt.caret = next_caret;
                    },
                );
                shared.sync_context(s.reborrow(), &next_val, next_caret, false, tx);
                shared.emit_value_changed(s.reborrow(), &next_val, tx);
                for cb in &shared.on_whole_remove {
                    cb(s.reborrow(), &ctx.pattern, &ctx.prefix, tx);
                }
                tx.instant();
                true
            }
            _ => false,
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn build_fallback_textbox(
    input_key: &str,
    current_text: &str,
    placeholder: &str,
    is_textarea: bool,
    textarea_h: f32,
    fg_color: Color,
    disabled: bool,
    readonly: bool,
    dropdown_visible: bool,
    shared: Rc<MentionShared>,
    theme: &ElTheme,
) -> El {
    let display = if current_text.is_empty() {
        let mut t = text(placeholder.to_owned())
            .w_full()
            .min_w(0.0)
            .font(theme.font_base())
            .color(theme.text_color_placeholder);
        if is_textarea {
            t = t.wrap();
        } else {
            t = t.truncate();
        }
        t
    } else {
        let mut t = text(current_text.to_owned())
            .w_full()
            .min_w(0.0)
            .font(theme.font_base())
            .color(fg_color);
        if is_textarea {
            t = t.wrap();
        } else {
            t = t.truncate();
        }
        t
    };

    let focus_target = input_key.to_owned();
    let mut node = row()
        .key(input_key.to_owned())
        .role("textbox")
        .label(if placeholder.is_empty() {
            String::from("Mention")
        } else {
            placeholder.to_owned()
        })
        .w_full()
        .clip_x()
        .expanded(dropdown_visible)
        .has_popup(HasPopup::Listbox)
        .disabled(disabled)
        .read_only(readonly)
        .child(display);

    node = if is_textarea {
        node.min_h(textarea_h).items_start()
    } else {
        node.h_full().center_y()
    };

    if disabled {
        return node;
    }

    let kh_shared = Rc::clone(&shared);
    let focus_shared = Rc::clone(&shared);
    node.cursor(Cursor::Text)
        .focusable(true)
        .focus_on_press()
        .on_press(TxHandler::any(move |tx: &mut Tx| {
            tx.focus(&focus_target, false);
        }))
        .on_focus_change_handler(build_focus_handler(focus_shared))
        .on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            let st = kh_shared
                .store
                .get::<MentionRuntimeState>(&kh_shared.scope, &kh_shared.key)
                .unwrap_or_default();
            let caret = clamp_char_boundary(&st.value, st.caret);

            match &ev.key {
                Key::Down if st.open && !kh_shared.filtered_options.is_empty() => {
                    let anchor = st.kb_active_idx.or(st.pointer_hover_idx);
                    let next = step_enabled_option_idx(&kh_shared.filtered_options, anchor, 1);
                    kh_shared.store.update(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| {
                            rt.kb_active_idx = next;
                            rt.pointer_hover_idx = None;
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Up if st.open && !kh_shared.filtered_options.is_empty() => {
                    let anchor = st.kb_active_idx.or(st.pointer_hover_idx);
                    let prev = step_enabled_option_idx(&kh_shared.filtered_options, anchor, -1);
                    kh_shared.store.update(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| {
                            rt.kb_active_idx = prev;
                            rt.pointer_hover_idx = None;
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Enter if st.open => {
                    let idx = st
                        .kb_active_idx
                        .or(st.pointer_hover_idx)
                        .or_else(|| first_enabled_option_idx(&kh_shared.filtered_options));
                    if let Some(i) = idx
                        && let Some(opt) = kh_shared.filtered_options.get(i).cloned()
                        && !opt.disabled
                    {
                        kh_shared.select_option(s.reborrow(), &opt, tx);
                    } else {
                        kh_shared.close_dropdown(tx);
                    }
                    true
                }
                Key::Escape if st.open => {
                    kh_shared.close_dropdown(tx);
                    true
                }
                Key::Enter if !kh_shared.readonly && kh_shared.mention_type == MentionType::Textarea => {
                    let mut next = st.value.clone();
                    next.insert(caret, '\n');
                    let next_caret = caret + 1;
                    kh_shared.store.update(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| {
                            rt.value = next.clone();
                            rt.caret = next_caret;
                        },
                    );
                    mirror_slot_text(&kh_shared.store, &kh_shared.scope, &kh_shared.input_key, &next);
                    kh_shared.sync_context(s.reborrow(), &next, next_caret, true, tx);
                    kh_shared.emit_value_changed(s.reborrow(), &next, tx);
                    tx.instant();
                    true
                }
                Key::Left if caret > 0 => {
                    let prev_caret = st.value[..caret]
                        .char_indices()
                        .last()
                        .map_or(0, |(i, _)| i);
                    kh_shared.store.update_in_place_silent(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| rt.caret = prev_caret,
                    );
                    kh_shared.sync_context(s.reborrow(), &st.value, prev_caret, false, tx);
                    tx.instant();
                    true
                }
                Key::Right if caret < st.value.len() => {
                    let step = st.value[caret..]
                        .chars()
                        .next()
                        .map_or(0, char::len_utf8);
                    let next_caret = caret + step;
                    kh_shared.store.update_in_place_silent(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| rt.caret = next_caret,
                    );
                    kh_shared.sync_context(s.reborrow(), &st.value, next_caret, false, tx);
                    tx.instant();
                    true
                }
                Key::Text(t) if !kh_shared.readonly => {
                    let mut next = st.value.clone();
                    next.insert_str(caret, t);
                    let next_caret = caret + t.len();
                    kh_shared.store.update(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| {
                            rt.value = next.clone();
                            rt.caret = next_caret;
                        },
                    );
                    mirror_slot_text(&kh_shared.store, &kh_shared.scope, &kh_shared.input_key, &next);
                    kh_shared.sync_context(s.reborrow(), &next, next_caret, true, tx);
                    kh_shared.emit_value_changed(s.reborrow(), &next, tx);
                    tx.instant();
                    true
                }
                Key::Backspace if !kh_shared.readonly && caret > 0 => {
                    if kh_shared.whole
                        && let Some(ctx) =
                            get_mention_ctx(&st.value, caret, &kh_shared.prefixes, &kh_shared.split)
                        && let Some((next, next_caret)) = try_whole_remove(
                            &st.value,
                            &ctx,
                            &kh_shared.options,
                            kh_shared.check_is_whole.as_ref(),
                        )
                    {
                        kh_shared.store.update(
                            &kh_shared.scope,
                            &kh_shared.key,
                            MentionRuntimeState::default,
                            |rt| {
                                rt.value = next.clone();
                                rt.caret = next_caret;
                            },
                        );
                        mirror_slot_text(
                            &kh_shared.store,
                            &kh_shared.scope,
                            &kh_shared.input_key,
                            &next,
                        );
                        kh_shared.sync_context(s.reborrow(), &next, next_caret, false, tx);
                        kh_shared.emit_value_changed(s.reborrow(), &next, tx);
                        for cb in &kh_shared.on_whole_remove {
                            cb(s.reborrow(), &ctx.pattern, &ctx.prefix, tx);
                        }
                        tx.instant();
                        return true;
                    }
                    let prev_caret = st.value[..caret]
                        .char_indices()
                        .last()
                        .map_or(0, |(i, _)| i);
                    let mut next = st.value.clone();
                    next.drain(prev_caret..caret);
                    kh_shared.store.update(
                        &kh_shared.scope,
                        &kh_shared.key,
                        MentionRuntimeState::default,
                        |rt| {
                            rt.value = next.clone();
                            rt.caret = prev_caret;
                        },
                    );
                    mirror_slot_text(&kh_shared.store, &kh_shared.scope, &kh_shared.input_key, &next);
                    kh_shared.sync_context(s.reborrow(), &next, prev_caret, true, tx);
                    kh_shared.emit_value_changed(s.reborrow(), &next, tx);
                    tx.instant();
                    true
                }
                _ => false,
            }
        }))
}

struct PopupBuildSpec<'a> {
    cx: &'a UiCtx,
    popup_key: &'a str,
    anchor_key: &'a str,
    input_key: &'a str,
    placement: Placement,
    show_arrow: bool,
    offset: f32,
    max_height: f32,
    min_popup_width: f32,
    loading: bool,
    loading_text: &'a str,
    loading_slot: Option<&'a Slot>,
    header: Option<&'a Slot>,
    footer: Option<&'a Slot>,
    label_renderer: Option<&'a MentionLabelRenderFn>,
    options: &'a [MentionOption],
    kb_active_idx: Option<usize>,
    trigger_rect: Live<[f32; 4]>,
    shared: Rc<MentionShared>,
    parts: &'a PartModifiers<MentionPart>,
}

fn build_popup(spec: PopupBuildSpec<'_>) -> El {
    let theme = spec.cx.theme();
    let close_esc_shared = Rc::clone(&spec.shared);
    let close_out_shared = Rc::clone(&spec.shared);

    let mut frame = PopperFrame::new(spec.popup_key, spec.anchor_key)
        .role("listbox")
        .placement(spec.placement)
        .gap(spec.offset)
        .width_mode(PopupWidthMode::MinTrigger)
        .min_width(spec.min_popup_width)
        .max_height(spec.max_height + 24.0)
        .padding(0.0)
        .child_gap(0.0)
        .arrow(spec.show_arrow)
        .preserve_focus_on_press(true)
        .swallow_press(true)
        .focus_return(spec.input_key)
        .on_close(TxHandler::from_erased(move |_, tx| {
            close_esc_shared.close_dropdown(tx);
        }));

    if let Some(header_slot) = spec.header {
        let header_el = row()
            .key(format!("{}/header", spec.popup_key))
            .w_full()
            .padding(DEFAULT_HEADER_FOOTER_PAD)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_light)
            .child(header_slot.render_el(spec.cx));
        frame = frame.child(spec.parts.apply_part(MentionPart::Header, header_el, theme));
    }

    if spec.loading {
        let loading_body = match spec.loading_slot {
            Some(slot) => slot.render_el(spec.cx),
            None => {
                let mut arc_wrap = el()
                    .size(DEFAULT_LOADING_SPINNER_SIZE, DEFAULT_LOADING_SPINNER_SIZE)
                    .center()
                    .origin(0.5, 0.5)
                    .child(
                        CircularArc::new(DEFAULT_LOADING_SPINNER_SIZE, 0.72)
                            .key(format!("{}/loading-arc", spec.popup_key))
                            .stroke_width(2.0)
                            .cap(CircularArcCap::Round)
                            .active_color(theme.primary.base)
                            .trail_color(theme.border_color_lighter)
                            .build_ctx(spec.cx),
                    );
                if theme.motion {
                    arc_wrap = arc_wrap.looping(LoopSpec::rotation(SPINNER_ROTATE_PERIOD_SECS));
                }
                row()
                    .gap(6.0)
                    .center()
                    .child(arc_wrap)
                    .child(
                        text(spec.loading_text.to_owned())
                            .font(theme.font_extra_small())
                            .color(theme.text_color_secondary),
                    )
            }
        };
        let loading_el = row()
            .key(format!("{}/loading", spec.popup_key))
            .w_full()
            .min_w(spec.min_popup_width)
            .py(DEFAULT_LOADING_PAD_Y)
            .center()
            .child(loading_body);
        frame = frame.child(spec.parts.apply_part(MentionPart::Loading, loading_el, theme));
    } else {
        let mut list = col()
            .key(format!("{}/list", spec.popup_key))
            .w_full()
            .py(DEFAULT_LIST_PAD_Y)
            .max_h(spec.max_height)
            .scroll(ScrollSpec::default());
        for (idx, opt) in spec.options.iter().enumerate() {
            let is_kb_active = !opt.disabled && spec.kb_active_idx == Some(idx);
            let pal = MenuRowPalette::option(theme, false, opt.disabled);
            let row_key = format!("{}/opt-{idx}", spec.popup_key);
            let label_el = match spec.label_renderer {
                Some(renderer) => renderer(opt, idx, spec.cx),
                None => text(opt.display_label().to_owned())
                    .font(theme.font_base())
                    .color(pal.fg)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
            };
            let mut opt_row = MenuRow::new(row_key, pal)
                .role("option")
                .label(opt.display_label().to_owned())
                .height(DEFAULT_OPTION_HEIGHT)
                .px(DEFAULT_OPTION_PAD_X)
                .radius(0.0)
                .clip_x(true)
                .disabled(opt.disabled)
                .aria_disabled(opt.disabled)
                .active(is_kb_active)
                .a11y_selected(is_kb_active)
                .focusable(false)
                .focus_ring_width(0.0)
                .preserve_focus_on_press(true)
                .child(label_el)
                .build(theme);

            if !opt.disabled {
                let press_shared = Rc::clone(&spec.shared);
                let opt_clone = opt.clone();
                let hover_shared = Rc::clone(&spec.shared);
                opt_row = opt_row
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        press_shared.select_option(s, &opt_clone, tx);
                    }))
                    .on_hover_change_handler(BoolHandler::from_erased(move |_, hovered, tx| {
                        if hovered {
                            let mut cleared_kb = false;
                            hover_shared.store.update_in_place_silent(
                                &hover_shared.scope,
                                &hover_shared.key,
                                MentionRuntimeState::default,
                                |rt| {
                                    rt.pointer_hover_idx = Some(idx);
                                    if rt.kb_active_idx.take().is_some() {
                                        cleared_kb = true;
                                    }
                                },
                            );
                            if cleared_kb {
                                hover_shared.store.update(
                                    &hover_shared.scope,
                                    &hover_shared.key,
                                    MentionRuntimeState::default,
                                    |_| {},
                                );
                                tx.instant();
                            } else {
                                tx.live_only();
                            }
                        } else {
                            hover_shared.store.update_in_place_silent(
                                &hover_shared.scope,
                                &hover_shared.key,
                                MentionRuntimeState::default,
                                |rt| {
                                    if rt.pointer_hover_idx == Some(idx) {
                                        rt.pointer_hover_idx = None;
                                    }
                                },
                            );
                            tx.live_only();
                        }
                    }));
            }
            list = list.child(spec.parts.apply_part(MentionPart::Option, opt_row, theme));
        }
        frame = frame.child(spec.parts.apply_part(MentionPart::List, list, theme));
    }

    if let Some(footer_slot) = spec.footer {
        let footer_el = row()
            .key(format!("{}/footer", spec.popup_key))
            .w_full()
            .padding(DEFAULT_HEADER_FOOTER_PAD)
            .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_light)
            .child(footer_slot.render_el(spec.cx));
        frame = frame.child(spec.parts.apply_part(MentionPart::Footer, footer_el, theme));
    }

    let rect_chk = spec.trigger_rect;
    let card = PopupDismiss::attach_outside_press(
        frame.build(spec.cx),
        move || {
            let r = rect_chk.get();
            (r[2] > 0.0 && r[3] > 0.0).then_some(r)
        },
        TxHandler::from_erased(move |_, tx| {
            close_out_shared.close_dropdown(tx);
        }),
    );
    spec.parts.apply_part(MentionPart::Popup, card, theme)
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::ime::TextEditPool;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn sample_options() -> Vec<MentionOption> {
        vec![
            MentionOption::new("Fuphoenixes").disabled(true),
            MentionOption::new("kooriookami"),
            MentionOption::new("Jeremy"),
            MentionOption::new("btea"),
        ]
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    #[test]
    fn helper_get_mention_ctx_handles_ascii_utf8_multi_prefix_and_split() {
        let at_only = vec![String::from("@")];
        let ctx = get_mention_ctx("hi @jer", 7, &at_only, " ").expect("active mention");
        assert_eq!(ctx.prefix, "@");
        assert_eq!(ctx.pattern, "jer");
        assert_eq!(ctx.start, 4);
        assert_eq!(ctx.end, 7);
        assert_eq!(ctx.split_index, None);

        // Split after completed mention marks split_index.
        let done = get_mention_ctx("hi @Jeremy ", 11, &at_only, " ").expect("completed mention");
        assert_eq!(done.pattern, "Jeremy");
        assert_eq!(done.split_index, Some(10));

        // Multiple prefixes + UTF-8 CJK characters.
        let multi = vec![String::from("@"), String::from("#")];
        let txt = "你好 #版本";
        let tag_ctx = get_mention_ctx(txt, txt.len(), &multi, " ").expect("hash mention");
        assert_eq!(tag_ctx.prefix, "#");
        assert_eq!(tag_ctx.pattern, "版本");
        assert_eq!(&txt[tag_ctx.prefix_index..tag_ctx.start], "#");

        // No prefix returns None.
        assert_eq!(get_mention_ctx("plain text", 10, &multi, " "), None);

        // Newline acts as split boundary.
        let nl = get_mention_ctx("@Jeremy\nfoo", 11, &at_only, " ").expect("newline split");
        assert_eq!(nl.pattern, "Jeremy");
        assert_eq!(nl.split_index, Some(7));
    }

    #[test]
    fn helper_selection_and_whole_remove_match_element_plus() {
        let at_only = vec![String::from("@")];
        let opts = sample_options();

        let src = "ping @je";
        let ctx = get_mention_ctx(src, src.len(), &at_only, " ").unwrap();
        let (next, caret) = apply_mention_selection(src, &ctx, "Jeremy", " ");
        assert_eq!(next, "ping @Jeremy ");
        assert_eq!(caret, next.len());

        // Does not double-insert split when already separated.
        let src_sep = "ping @je world";
        let ctx_sep = get_mention_ctx(src_sep, 8, &at_only, " ").unwrap();
        let (next_sep, caret_sep) = apply_mention_selection(src_sep, &ctx_sep, "Jeremy", " ");
        assert_eq!(next_sep, "ping @Jeremy world");
        assert_eq!(caret_sep, "ping @Jeremy ".len());

        // Whole remove deletes `@Jeremy ` when caret sits right after trailing space.
        let whole_src = "hi @Jeremy ok";
        let whole_ctx = get_mention_ctx(whole_src, 11, &at_only, " ").unwrap();
        let (removed, rm_caret) = try_whole_remove(whole_src, &whole_ctx, &opts, None).unwrap();
        assert_eq!(removed, "hi ok");
        assert_eq!(rm_caret, 3);

        // Non-matching option is not removed unless custom predicate returns true.
        let unknown = "hi @nobody ";
        let unk_ctx = get_mention_ctx(unknown, unknown.len(), &at_only, " ").unwrap();
        assert!(try_whole_remove(unknown, &unk_ctx, &opts, None).is_none());
        let custom_pred: MentionCheckWholeFn = Rc::new(|pat, pfx| pfx == "@" && pat == "nobody");
        let (custom_rm, _) =
            try_whole_remove(unknown, &unk_ctx, &opts, Some(&custom_pred)).unwrap();
        assert_eq!(custom_rm, "hi ");

        // Filter is case-insensitive on label fallback.
        assert!(default_filter_option("KOOR", &opts[1]));
        assert!(!default_filter_option("zzz", &opts[1]));
    }

    #[test]
    fn runtime_trigger_arrow_skip_disabled_select_escape_outside_dismiss_and_idle() {
        struct State {
            text_edits: TextEditPool,
            store: WidgetStore,
            selected: Option<(String, String)>,
            last_change: String,
            whole_removed: Option<(String, String)>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            )
            .with_text_edit_pool(&s.text_edits, |st: &mut State| &mut st.text_edits);

            let mention = Mention::new()
                .key("m")
                .default_value("@")
                .options(sample_options())
                .whole(true)
                .clearable(true)
                .width(240.0)
                .on_change(|st: &mut State, v| st.last_change = v.to_owned())
                .on_select(|st: &mut State, opt, pfx| {
                    st.selected = Some((opt.value.clone(), pfx.to_owned()));
                })
                .on_whole_remove(|st: &mut State, pat, pfx| {
                    st.whole_removed = Some((pat.to_owned(), pfx.to_owned()));
                })
                .build(&ui_cx);
            let outside = el().key("outside-btn").w(80.0).h(28.0);
            ElApp::new(row().padding(20.0).gap(40.0).child(mention).child(outside)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                text_edits: TextEditPool::new(),
                store: WidgetStore::new(),
                selected: None,
                last_change: String::new(),
                whole_removed: None,
            },
            view,
            (480.0, 360.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(!has_key(&rt, "m/popup"), "popup starts closed before focus");
        assert!(!rt.frame(0.016), "closed mention must be 0 FPS idle");

        // Focusing prefilled `@` opens popup and settles idle.
        click_key(&mut rt, "m/input");
        assert!(has_key(&rt, "m/popup"), "focusing `@` must open dropdown");
        assert!(!rt.frame(0.016), "open static mention must be 0 FPS idle");

        // Option 0 is disabled so initial kb_active skips straight to index 1 ("kooriookami").
        // ArrowDown advances to index 2 ("Jeremy").
        rt.key(KeyEvent::from(Key::Down));
        rt.frame(0.016);
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);

        assert!(!has_key(&rt, "m/popup"));
        assert_eq!(rt.state.last_change, "@Jeremy ");
        assert_eq!(
            rt.state.selected,
            Some(("Jeremy".to_owned(), "@".to_owned()))
        );

        // `whole` Backspace removes `@Jeremy ` cleanly.
        rt.key(KeyEvent::from(Key::Backspace));
        rt.frame(0.016);
        assert_eq!(rt.state.last_change, "");
        assert_eq!(
            rt.state.whole_removed,
            Some(("Jeremy".to_owned(), "@".to_owned()))
        );

        // Typing `@` reopens; Escape dismisses and retains focus.
        rt.key(KeyEvent::from(Key::Text("@".into())));
        rt.frame(0.016);
        assert!(has_key(&rt, "m/popup"));
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "m/popup"));
        assert_eq!(rt.presented_focus_key(), Some("m/input"));

        // Click clear button clears text while preserving focus.
        click_key(&mut rt, "m/clear");
        assert_eq!(rt.state.last_change, "");
        assert_eq!(rt.presented_focus_key(), Some("m/input"));

        // Reopen with `@` and dismiss via outside press (`PopupDismiss::attach_outside_press`).
        rt.key(KeyEvent::from(Key::Text("@".into())));
        rt.frame(0.016);
        assert!(has_key(&rt, "m/popup"));
        click_key(&mut rt, "outside-btn");
        assert!(!has_key(&rt, "m/popup"));
    }

    #[test]
    fn runtime_loading_locale_and_widget_store_isolation() {
        struct State {
            store: WidgetStore,
            zh: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let locale = if s.zh {
                ElLocale::zh_cn()
            } else {
                ElLocale::en_us()
            };
            let ui_cx = UiCtx::new(theme, locale, s.store.clone(), Rc::new(HeadlessHost::new()));
            let mention = Mention::new()
                .key("lm")
                .default_value("@")
                .loading(true)
                .width(220.0)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).child(mention)).build(&ui_cx)
        }

        let mut rt_a = Runtime::new(
            State {
                store: WidgetStore::new(),
                zh: false,
            },
            view,
            (320.0, 200.0),
            Env::new(true, 1.0),
        );
        let mut rt_b = Runtime::new(
            State {
                store: WidgetStore::new(),
                zh: true,
            },
            view,
            (320.0, 200.0),
            Env::new(true, 1.0),
        );
        rt_a.frame(0.0);
        rt_b.frame(0.0);

        // Focus ONLY rt_a; rt_b must remain closed (strict WidgetStore isolation).
        click_key(&mut rt_a, "lm/input");
        assert!(has_key(&rt_a, "lm/popup/loading"));
        assert!(!has_key(&rt_b, "lm/popup/loading"));
        assert!(
            rt_a.elements()
                .into_iter()
                .any(|e| e.text.as_deref() == Some("Loading")),
            "en-US locale must render 'Loading'"
        );

        click_key(&mut rt_b, "lm/input");
        assert!(
            rt_b.elements()
                .into_iter()
                .any(|e| e.text.as_deref() == Some("加载中")),
            "zh-CN locale must render '加载中'"
        );
        for _ in 0..40 {
            if !rt_a.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt_a.animating() && rt_a.next_wake().is_none(),
            "reduced-motion loading must be 0 FPS idle"
        );
    }
}
