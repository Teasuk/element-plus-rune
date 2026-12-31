//! Element Plus `2.14.10` `InputTag` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/input-tag/` and
//! `.ref/element-plus/packages/theme-chalk/src/input-tag.scss`.
//!
//! Built strictly on [`ep_primitives::primitives`]:
//! - [`FieldChrome`] for 4-variant (`Outlined`/`Filled`/`Underlined`/`Borderless`) shell chrome,
//!   validation status tinting, disabled states, and focus halo
//! - [`SelectionTag`] and [`SelectionOverflowTag`] for tag chips and `+ N` collapse pills
//! - [`FieldClearButton`] for clearable behavior preserving input focus on press
//! - [`crate::feedback::tooltip::Tooltip`] for `collapse_tags_tooltip` overflow popover
//! - [`ep_primitives::ime`] for `AppCursor` UTF-8 IME commit & live preedit underline
//! - Instance-isolated [`WidgetStore`] (zero `thread_local!`)

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, Drag, DragHandler, EditLens, El, Key, KeyEvent, KeyHandler,
    LayoutHandler, Phase, StateAccess, TextEdit, Tx, TxHandler, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{CIRCLE_CLOSE, CLOSE, ElIcon};
use ep_primitives::ime::{
    ImeCommitFn, active_app_ime_preedit, clear_app_ime_preedit, is_app_ime_focused,
    set_app_ime_focus, sync_app_ime_target,
};
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, SelectionOverflowTag, SelectionTag, Slot,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::locale::is_zh_cn_tag;
use ep_tokens::theme::{ElColorRamp, ElTheme};
use ep_tokens::types::{ComponentSize, Effect, Placement, ValidateStatus, Variant};

use crate::feedback::tooltip::Tooltip;

const DEFAULT_KEY: &str = "ep-input-tag";
const MIN_INPUT_WIDTH_EMPTY: f32 = 48.0;
const MIN_INPUT_WIDTH_WITH_TAGS: f32 = 24.0;
const TAG_CLOSE_BOX_W: f32 = 14.0;
const TAG_CLOSE_ICON_SIZE: f32 = 10.0;

/// Semantic tag color type matching Element Plus `InputTagProps['tagType']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputTagType {
    Primary,
    Success,
    #[default]
    Info,
    Warning,
    Danger,
}

/// Visual tag effect matching Element Plus `InputTagProps['tagEffect']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputTagEffect {
    #[default]
    Light,
    Dark,
    Plain,
}

/// Key trigger that commits pending input into a tag (`InputTagProps['trigger']`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputTagTrigger {
    #[default]
    Enter,
    Space,
}

/// Delimiter matcher used to split pasted or typed text into multiple tags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputTagDelimiter {
    /// Disabled (no delimiter splitting).
    None,
    /// Split on a single character (e.g. `','`).
    Char(char),
    /// Split on a non-empty substring (e.g. `","`, `";"`).
    Str(String),
    /// Split on any character in the provided set.
    Chars(Vec<char>),
}

impl Default for InputTagDelimiter {
    fn default() -> Self {
        Self::None
    }
}

impl From<char> for InputTagDelimiter {
    fn from(c: char) -> Self {
        Self::Char(c)
    }
}

impl From<&str> for InputTagDelimiter {
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self::None
        } else {
            Self::Str(s.to_owned())
        }
    }
}

impl From<String> for InputTagDelimiter {
    fn from(s: String) -> Self {
        if s.is_empty() {
            Self::None
        } else {
            Self::Str(s)
        }
    }
}

impl InputTagDelimiter {
    /// Returns `true` when delimiter splitting is active.
    pub fn is_active(&self) -> bool {
        match self {
            Self::None => false,
            Self::Char(_) => true,
            Self::Str(s) => !s.is_empty(),
            Self::Chars(cs) => !cs.is_empty(),
        }
    }

    /// Splits `input` when at least one delimiter is present, trimming whitespace and dropping
    /// empty segments. Returns `None` if no delimiter was matched.
    pub fn split_tags(&self, input: &str) -> Option<Vec<String>> {
        let matched = match self {
            Self::None => false,
            Self::Char(c) => input.contains(*c),
            Self::Str(s) => !s.is_empty() && input.contains(s.as_str()),
            Self::Chars(cs) => !cs.is_empty() && input.chars().any(|ch| cs.contains(&ch)),
        };
        if !matched {
            return None;
        }
        let tags: Vec<String> = match self {
            Self::None => Vec::new(),
            Self::Char(c) => input
                .split(*c)
                .map(|part| part.trim())
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect(),
            Self::Str(s) => input
                .split(s.as_str())
                .map(|part| part.trim())
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect(),
            Self::Chars(cs) => input
                .split(|ch| cs.contains(&ch))
                .map(|part| part.trim())
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect(),
        };
        Some(tags)
    }
}

type ChangeFn = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;
type AddTagFn = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;
type RemoveTagFn = Rc<dyn Fn(StateAccess<'_>, String, usize, &mut Tx)>;
type DragTagFn = Rc<dyn Fn(StateAccess<'_>, usize, usize, String, &mut Tx)>;
type InputFn = Rc<dyn Fn(StateAccess<'_>, String, &mut Tx)>;
type TagSlotFn = Rc<dyn Fn(&str, usize, &UiCtx, Color) -> El>;

#[derive(Clone, Debug, Default, PartialEq)]
struct InputTagState {
    initialized: bool,
    tags: Vec<String>,
    input: String,
    focused: bool,
    hovered: bool,
}

#[derive(Clone, Debug, Default)]
struct InputTagDragState {
    dragging_index: Option<usize>,
    drop_index: Option<usize>,
    drop_after: bool,
    indicator_pos: Option<[f32; 2]>,
    inner_rect: Option<[f32; 4]>,
    tag_rects: Vec<[f32; 4]>,
}

#[derive(Clone)]
struct InputTagCallbacks {
    on_change: Option<ChangeFn>,
    on_add_tag: Option<AddTagFn>,
    on_remove_tag: Option<RemoveTagFn>,
    on_drag_tag: Option<DragTagFn>,
    on_clear: Option<TxHandler>,
    on_input: Option<InputFn>,
}

#[derive(Clone)]
struct InputTagRuntimeConfig {
    controlled_tags: Option<Vec<String>>,
    default_tags: Vec<String>,
    max: Option<usize>,
    trigger: InputTagTrigger,
    delimiter: InputTagDelimiter,
    save_on_blur: bool,
    closable: bool,
    disabled: bool,
    readonly: bool,
    gap: f32,
    callbacks: InputTagCallbacks,
}

struct ResolvedTagColors {
    bg: Color,
    fg: Color,
    border: Option<Color>,
    close_hover_bg: Color,
}

fn resolve_tag_colors(
    theme: &ElTheme,
    tag_type: InputTagType,
    effect: InputTagEffect,
) -> ResolvedTagColors {
    let ramp: &ElColorRamp = match tag_type {
        InputTagType::Primary => &theme.primary,
        InputTagType::Success => &theme.success,
        InputTagType::Info => &theme.info,
        InputTagType::Warning => &theme.warning,
        InputTagType::Danger => &theme.danger,
    };
    match effect {
        InputTagEffect::Light => ResolvedTagColors {
            bg: ramp.light_9,
            fg: ramp.base,
            border: None,
            close_hover_bg: ramp.base,
        },
        InputTagEffect::Dark => ResolvedTagColors {
            bg: ramp.base,
            fg: Color::WHITE,
            border: None,
            close_hover_bg: ramp.light_3,
        },
        InputTagEffect::Plain => ResolvedTagColors {
            bg: theme.fill_color_blank,
            fg: ramp.base,
            border: Some(ramp.light_5),
            close_hover_bg: ramp.base,
        },
    }
}

struct SizeMetrics {
    min_h: f32,
    pad_y: f32,
    inner_pad_x: f32,
    gap: f32,
    tag_h: f32,
    tag_px: f32,
}

fn resolve_size_metrics(theme: &ElTheme, size: ComponentSize) -> SizeMetrics {
    let min_h = theme.size_height(size);
    // Account for 1px top/bottom border inside `border_layout()` so resting height matches
    // Element Plus `Large 40 / Default 32 / Small 24` exactly.
    let (raw_pad, inner_pad_x, gap, raw_tag_h, tag_px): (f32, f32, f32, f32, f32) = match size {
        ComponentSize::Large => (8.0, 8.0, 6.0, 24.0, 8.0),
        ComponentSize::Default => (4.0, 8.0, 6.0, 24.0, 8.0),
        ComponentSize::Small => (2.0, 6.0, 4.0, 20.0, 6.0),
    };
    let pad_y = (raw_pad - 1.0).max(0.0);
    let max_tag_h = (min_h - 2.0 - pad_y * 2.0).max(16.0);
    let tag_h = raw_tag_h.min(max_tag_h);
    SizeMetrics {
        min_h,
        pad_y,
        inner_pad_x,
        gap,
        tag_h,
        tag_px,
    }
}

fn read_or_init_tags(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    controlled: Option<&[String]>,
    default_tags: &[String],
) -> (Vec<String>, String, bool, bool) {
    if let Some(vals) = controlled {
        let st = store.get::<InputTagState>(scope, key).unwrap_or_default();
        return (vals.to_vec(), st.input, st.focused, st.hovered);
    }
    let st = store.get_or_insert_with(scope, key, || InputTagState {
        initialized: true,
        tags: default_tags.to_vec(),
        input: String::new(),
        focused: false,
        hovered: false,
    });
    if !st.initialized {
        let seeded = store.update(scope, key, InputTagState::default, |entry| {
            entry.initialized = true;
            entry.tags = default_tags.to_vec();
        });
        return (seeded.tags, seeded.input, seeded.focused, seeded.hovered);
    }
    (st.tags, st.input, st.focused, st.hovered)
}

fn current_tags_from_store(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
) -> Vec<String> {
    if let Some(vals) = &cfg.controlled_tags {
        return vals.clone();
    }
    store
        .get::<InputTagState>(scope, key)
        .filter(|st| st.initialized)
        .map_or_else(|| cfg.default_tags.clone(), |st| st.tags)
}

fn append_tags(
    mut s: StateAccess<'_>,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
    incoming: Vec<String>,
    tx: &mut Tx,
) {
    if cfg.disabled || cfg.readonly || incoming.is_empty() {
        return;
    }
    let mut tags = current_tags_from_store(store, scope, key, cfg);
    let mut to_add = incoming;
    if let Some(max) = cfg.max {
        let remaining = max.saturating_sub(tags.len());
        if remaining == 0 {
            store.update(scope, key, InputTagState::default, |st| {
                st.input.clear();
            });
            tx.instant();
            return;
        }
        to_add.truncate(remaining);
    }
    if to_add.is_empty() {
        return;
    }
    tags.extend(to_add.iter().cloned());
    if cfg.controlled_tags.is_none() {
        let next_tags = tags.clone();
        store.update(scope, key, InputTagState::default, |st| {
            st.initialized = true;
            st.tags = next_tags;
            st.input.clear();
        });
    } else {
        store.update(scope, key, InputTagState::default, |st| {
            st.input.clear();
        });
    }
    if let Some(cb) = &cfg.callbacks.on_add_tag {
        cb(s.reborrow(), to_add, tx);
    }
    if let Some(cb) = &cfg.callbacks.on_change {
        cb(s, tags, tx);
    }
    tx.instant();
}

fn commit_pending_input(
    s: StateAccess<'_>,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
    tx: &mut Tx,
) -> bool {
    if cfg.disabled || cfg.readonly {
        return false;
    }
    let raw = store
        .get::<InputTagState>(scope, key)
        .map(|st| st.input)
        .unwrap_or_default();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    append_tags(s, store, scope, key, cfg, vec![trimmed.to_owned()], tx);
    true
}

fn insert_text_fragment(
    mut s: StateAccess<'_>,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
    fragment: &str,
    tx: &mut Tx,
) {
    if cfg.disabled || cfg.readonly || fragment.is_empty() {
        return;
    }
    let tags = current_tags_from_store(store, scope, key, cfg);
    if cfg.max.is_some_and(|m| tags.len() >= m) {
        store.update(scope, key, InputTagState::default, |st| {
            st.input.clear();
        });
        tx.instant();
        return;
    }
    let next_raw = {
        let mut cur = store
            .get::<InputTagState>(scope, key)
            .map(|st| st.input)
            .unwrap_or_default();
        cur.push_str(fragment);
        cur
    };
    if let Some(split) = cfg.delimiter.split_tags(&next_raw) {
        if split.is_empty() {
            store.update(scope, key, InputTagState::default, |st| {
                st.input.clear();
            });
            tx.instant();
        } else {
            append_tags(s, store, scope, key, cfg, split, tx);
        }
        return;
    }
    store.update(scope, key, InputTagState::default, |st| {
        if !st.initialized && cfg.controlled_tags.is_none() {
            st.initialized = true;
            st.tags = cfg.default_tags.clone();
        }
        st.input = next_raw.clone();
    });
    if let Some(cb) = &cfg.callbacks.on_input {
        cb(s.reborrow(), next_raw, tx);
    }
    tx.instant();
}

fn remove_tag_at(
    mut s: StateAccess<'_>,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
    index: usize,
    tx: &mut Tx,
) {
    if !cfg.closable {
        return;
    }
    let mut tags = current_tags_from_store(store, scope, key, cfg);
    if index >= tags.len() {
        return;
    }
    let removed = tags.remove(index);
    if cfg.controlled_tags.is_none() {
        let next_tags = tags.clone();
        store.update(scope, key, InputTagState::default, |st| {
            st.initialized = true;
            st.tags = next_tags;
        });
    }
    if let Some(cb) = &cfg.callbacks.on_remove_tag {
        cb(s.reborrow(), removed, index, tx);
    }
    if let Some(cb) = &cfg.callbacks.on_change {
        cb(s, tags, tx);
    }
    tx.instant();
}

fn clear_all_tags(
    mut s: StateAccess<'_>,
    store: &WidgetStore,
    scope: &str,
    key: &str,
    cfg: &InputTagRuntimeConfig,
    tx: &mut Tx,
) {
    if !cfg.closable {
        return;
    }
    if cfg.controlled_tags.is_none() {
        store.update(scope, key, InputTagState::default, |st| {
            st.initialized = true;
            st.tags.clear();
            st.input.clear();
        });
    } else {
        store.update(scope, key, InputTagState::default, |st| {
            st.input.clear();
        });
    }
    if let Some(cb) = &cfg.callbacks.on_clear {
        cb.call(s.reborrow(), tx);
    }
    if let Some(cb) = &cfg.callbacks.on_change {
        cb(s, Vec::new(), tx);
    }
    tx.instant();
}

fn compute_drop_target(
    dragging_index: usize,
    pointer: [f32; 2],
    inner_rect: [f32; 4],
    tag_rects: &[[f32; 4]],
    gap: f32,
) -> Option<(usize, bool, [f32; 2])> {
    let mut best: Option<(usize, f32, [f32; 4])> = None;
    for (idx, &rect) in tag_rects.iter().enumerate() {
        if rect[2] <= 0.0 || rect[3] <= 0.0 {
            continue;
        }
        let in_y = pointer[1] >= rect[1] - gap && pointer[1] <= rect[1] + rect[3] + gap;
        if !in_y {
            continue;
        }
        let in_x = pointer[0] >= rect[0] - gap * 0.5 && pointer[0] <= rect[0] + rect[2] + gap * 0.5;
        let dist = if in_x {
            0.0
        } else {
            let cx = rect[0] + rect[2] * 0.5;
            (pointer[0] - cx).abs()
        };
        if best.is_none_or(|(_, best_d, _)| dist < best_d) {
            best = Some((idx, dist, rect));
        }
    }
    let (target_idx, dist, drop_rect) = best?;
    if target_idx == dragging_index || dist > drop_rect[2] * 0.75 {
        return None;
    }

    // Exact drop-side logic from `.ref/element-plus/packages/components/input-tag/src/composables/use-drag-tag.ts`.
    let drop_prev = !(dragging_index + 1 == target_idx);
    let drop_next = !(dragging_index == target_idx + 1);
    let dx = pointer[0] - drop_rect[0];
    let prev_percent = if drop_prev {
        if drop_next { 0.5 } else { 1.0 }
    } else {
        -1.0
    };
    let next_percent = if drop_next {
        if drop_prev { 0.5 } else { 0.0 }
    } else {
        1.0
    };

    let drop_after = if dx <= drop_rect[2] * prev_percent {
        false
    } else if dx > drop_rect[2] * next_percent {
        true
    } else {
        return None;
    };

    let half_gap = gap * 0.5;
    let ind_top = drop_rect[1] - inner_rect[1];
    let ind_left = if !drop_after {
        (drop_rect[0] - inner_rect[0] - half_gap).max((-half_gap * 0.5).floor())
    } else {
        let right = drop_rect[0] + drop_rect[2] - inner_rect[0];
        right + half_gap
    };
    Some((target_idx, drop_after, [ind_left, ind_top]))
}

fn reorder_index(dragging_index: usize, drop_index: usize, drop_after: bool, len: usize) -> usize {
    let step: isize = if drop_index > dragging_index && !drop_after {
        -1
    } else if drop_index < dragging_index && drop_after {
        1
    } else {
        0
    };
    (drop_index as isize + step).clamp(0, len.saturating_sub(1) as isize) as usize
}

/// Element Plus `2.14.10` `InputTag` builder (`<el-input-tag>`).
///
/// Supports Enter/Space tag entry, Backspace removal of the last tag, `max` cap, `delimiter`
/// splitting, `clearable` with custom `clear_icon` via [`FieldClearButton`], `tag_type` and
/// `tag_effect` styling, custom `#tag` slot, `draggable` tag reordering with Escape cancel,
/// `collapse_tags` / `collapse_tags_tooltip` / `max_collapse_tags`, `prefix`/`suffix` slots,
/// `save_on_blur`, and controlled/uncontrolled [`WidgetStore`] state.
pub struct InputTag {
    key: Option<String>,
    model_value: Option<Vec<String>>,
    default_value: Vec<String>,
    max: Option<usize>,
    tag_type: InputTagType,
    tag_effect: InputTagEffect,
    effect: Effect,
    trigger: InputTagTrigger,
    draggable: bool,
    delimiter: InputTagDelimiter,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    clearable: bool,
    clear_icon: Option<IconSource>,
    disabled: Option<bool>,
    readonly: bool,
    placeholder: Option<String>,
    aria_label: Option<String>,
    save_on_blur: bool,
    collapse_tags: bool,
    collapse_tags_tooltip: bool,
    max_collapse_tags: usize,
    prefix: Option<Slot>,
    suffix: Option<Slot>,
    tag_slot: Option<TagSlotFn>,
    width: Option<f32>,
    input_edit: Option<(TextEdit, EditLens)>,
    on_change: Option<ChangeFn>,
    on_add_tag: Option<AddTagFn>,
    on_remove_tag: Option<RemoveTagFn>,
    on_drag_tag: Option<DragTagFn>,
    on_clear: Option<TxHandler>,
    on_input: Option<InputFn>,
}

impl Default for InputTag {
    fn default() -> Self {
        Self::new()
    }
}

impl InputTag {
    /// Creates a new `InputTag` builder matching Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            model_value: None,
            default_value: Vec::new(),
            max: None,
            tag_type: InputTagType::Info,
            tag_effect: InputTagEffect::Light,
            effect: Effect::Light,
            trigger: InputTagTrigger::Enter,
            draggable: false,
            delimiter: InputTagDelimiter::None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            clearable: false,
            clear_icon: None,
            disabled: None,
            readonly: false,
            placeholder: None,
            aria_label: None,
            save_on_blur: true,
            collapse_tags: false,
            collapse_tags_tooltip: false,
            max_collapse_tags: 1,
            prefix: None,
            suffix: None,
            tag_slot: None,
            width: None,
            input_edit: None,
            on_change: None,
            on_add_tag: None,
            on_remove_tag: None,
            on_drag_tag: None,
            on_clear: None,
            on_input: None,
        }
    }

    /// Sets the stable element key isolating uncontrolled [`WidgetStore`] state.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets controlled tag values (`v-model` in Element Plus).
    pub fn model_value(mut self, tags: Vec<String>) -> Self {
        self.model_value = Some(tags);
        self
    }

    /// Optionally sets controlled tag values (`None` uses uncontrolled [`WidgetStore`] state).
    pub fn model_value_opt(mut self, tags: Option<Vec<String>>) -> Self {
        self.model_value = tags;
        self
    }

    /// Seeds initial uncontrolled tags (ignored when `model_value` is `Some`).
    pub fn default_value(mut self, tags: Vec<String>) -> Self {
        self.default_value = tags;
        self
    }

    /// Sets the maximum number of tags allowed (`:max`).
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Optionally sets the maximum number of tags allowed.
    pub fn max_opt(mut self, max: Option<usize>) -> Self {
        self.max = max;
        self
    }

    /// Sets tag semantic color type (`tag-type`, default [`InputTagType::Info`]).
    pub fn tag_type(mut self, ty: InputTagType) -> Self {
        self.tag_type = ty;
        self
    }

    /// Sets tag visual effect (`tag-effect`, default [`InputTagEffect::Light`]).
    pub fn tag_effect(mut self, effect: InputTagEffect) -> Self {
        self.tag_effect = effect;
        self
    }

    /// Sets collapse tooltip theme (`effect`, default [`Effect::Light`]).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Sets the key that commits pending input into a tag (default [`InputTagTrigger::Enter`]).
    pub fn trigger(mut self, trigger: InputTagTrigger) -> Self {
        self.trigger = trigger;
        self
    }

    /// Enables or disables drag-to-reorder on tag chips (`draggable`, default `false`).
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Splits typed/pasted input into tags whenever `delimiter` matches (`delimiter`).
    pub fn delimiter(mut self, delimiter: impl Into<InputTagDelimiter>) -> Self {
        self.delimiter = delimiter.into();
        self
    }

    /// Sets component size (`Large 40 / Default 32 / Small 24`, inherits `FormScope`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets outer [`FieldChrome`] surface variant (default [`Variant::Outlined`]).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets validation status tinting (inherits `FormScope`).
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Enables or disables the hover/focus clear button (`clearable`, default `false`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Overrides the clear button icon (defaults to official `CIRCLE_CLOSE`).
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = Some(icon.into());
        self
    }

    /// Disables entry, removal, reordering, and clear actions (inherits `FormScope`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Prevents adding, removing, or clearing tags while keeping focusability.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Sets input placeholder text shown when no tags are present.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets accessible label (`aria-label`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Whether pending input text is converted into a tag on blur (default `true`).
    pub fn save_on_blur(mut self, save: bool) -> Self {
        self.save_on_blur = save;
        self
    }

    /// Collapses tags beyond `max_collapse_tags` into a `+ N` pill (`collapse-tags`).
    pub fn collapse_tags(mut self, collapse: bool) -> Self {
        self.collapse_tags = collapse;
        self
    }

    /// Shows collapsed tags inside an interactive [`Tooltip`] when hovering the `+ N` pill.
    pub fn collapse_tags_tooltip(mut self, show: bool) -> Self {
        self.collapse_tags_tooltip = show;
        self
    }

    /// Maximum number of visible tags when `collapse_tags` is `true` (default `1`).
    pub fn max_collapse_tags(mut self, max_visible: usize) -> Self {
        self.max_collapse_tags = max_visible;
        self
    }

    /// Sets leading `#prefix` slot content wrapped in an inheriting icon-color container.
    pub fn prefix(mut self, prefix: impl Into<Slot>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    /// Sets trailing `#suffix` slot content wrapped in an inheriting icon-color container.
    pub fn suffix(mut self, suffix: impl Into<Slot>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    /// Custom renderer for tag contents (`#tag` slot: `(value, index, cx, fg) -> El`).
    pub fn tag_slot(mut self, render: impl Fn(&str, usize, &UiCtx, Color) -> El + 'static) -> Self {
        self.tag_slot = Some(Rc::new(render));
        self
    }

    /// Fixes outer shell width in logical points (defaults to `w_full()`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Binds a controlled Rune [`TextEdit`] + [`EditLens`] for native text editing / IME.
    pub fn input_edit(mut self, edit: TextEdit, lens: EditLens) -> Self {
        self.input_edit = Some((edit, lens));
        self
    }

    /// Typed callback fired whenever the tag list changes (add, remove, reorder, clear).
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, tags, tx| {
            f(s.downcast::<S>(), tags, tx);
        }));
        self
    }

    /// State-erased callback fired whenever the tag list changes.
    pub fn on_change_any(mut self, f: impl Fn(Vec<String>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, tags, tx| f(tags, tx)));
        self
    }

    /// Typed callback fired when one or more tags are added.
    pub fn on_add_tag<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_add_tag = Some(Rc::new(move |s, added, tx| {
            f(s.downcast::<S>(), added, tx);
        }));
        self
    }

    /// State-erased callback fired when one or more tags are added.
    pub fn on_add_tag_any(mut self, f: impl Fn(Vec<String>, &mut Tx) + 'static) -> Self {
        self.on_add_tag = Some(Rc::new(move |_, added, tx| f(added, tx)));
        self
    }

    /// Typed callback fired when a tag is removed `(value, index)`.
    pub fn on_remove_tag<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_remove_tag = Some(Rc::new(move |s, val, idx, tx| {
            f(s.downcast::<S>(), val, idx, tx);
        }));
        self
    }

    /// State-erased callback fired when a tag is removed.
    pub fn on_remove_tag_any(mut self, f: impl Fn(String, usize, &mut Tx) + 'static) -> Self {
        self.on_remove_tag = Some(Rc::new(move |_, val, idx, tx| f(val, idx, tx)));
        self
    }

    /// Typed callback fired when a tag is reordered via drag `(old_index, new_index, value)`.
    pub fn on_drag_tag<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, usize, String, &mut Tx) + 'static,
    ) -> Self {
        self.on_drag_tag = Some(Rc::new(move |s, old_idx, new_idx, val, tx| {
            f(s.downcast::<S>(), old_idx, new_idx, val, tx);
        }));
        self
    }

    /// State-erased callback fired when a tag is reordered via drag.
    pub fn on_drag_tag_any(
        mut self,
        f: impl Fn(usize, usize, String, &mut Tx) + 'static,
    ) -> Self {
        self.on_drag_tag = Some(Rc::new(move |_, old_idx, new_idx, val, tx| {
            f(old_idx, new_idx, val, tx);
        }));
        self
    }

    /// Typed callback fired when the clear button resets all tags and pending input.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(f));
        self
    }

    /// State-erased callback fired when the clear button resets all tags and pending input.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::any(f));
        self
    }

    /// Typed callback fired as raw text changes inside the input box.
    pub fn on_input<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, &mut Tx) + 'static,
    ) -> Self {
        self.on_input = Some(Rc::new(move |s, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    /// State-erased callback fired as raw text changes inside the input box.
    pub fn on_input_any(mut self, f: impl Fn(String, &mut Tx) + 'static) -> Self {
        self.on_input = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Builds the `InputTag` element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let key = self.key.unwrap_or_else(|| DEFAULT_KEY.to_owned());
        let input_key = format!("{key}/input");
        let inner_key = format!("{key}/inner");
        let box_key = format!("{key}/box");

        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = self.disabled.unwrap_or(false) || cx.field_disabled();
        let readonly = self.readonly;
        let closable = !(disabled || readonly);
        let is_zh = is_zh_cn_tag(cx.locale().lang_tag());

        let metrics = resolve_size_metrics(theme, size);
        let tag_colors = resolve_tag_colors(theme, self.tag_type, self.tag_effect);
        let input_font = theme.size_font(size);
        let tag_font = theme.font_extra_small();
        let affix_color = FieldChrome::affix_color(theme, status, disabled);

        let (tags, input_text, is_focused, is_hovered) = read_or_init_tags(
            store,
            scope,
            &key,
            self.model_value.as_deref(),
            &self.default_value,
        );
        let drag_state = if self.draggable {
            store
                .get::<InputTagDragState>(scope, &key)
                .unwrap_or_default()
        } else {
            InputTagDragState::default()
        };

        let show_clear = self.clearable
            && closable
            && (!tags.is_empty() || !input_text.is_empty())
            && (is_focused || is_hovered);
        let has_suffix = self.suffix.is_some() || show_clear;
        let has_prefix = self.prefix.is_some();

        let runtime_cfg = InputTagRuntimeConfig {
            controlled_tags: self.model_value,
            default_tags: self.default_value,
            max: self.max,
            trigger: self.trigger,
            delimiter: self.delimiter,
            save_on_blur: self.save_on_blur,
            closable,
            disabled,
            readonly,
            gap: metrics.gap,
            callbacks: InputTagCallbacks {
                on_change: self.on_change,
                on_add_tag: self.on_add_tag,
                on_remove_tag: self.on_remove_tag,
                on_drag_tag: self.on_drag_tag,
                on_clear: self.on_clear,
                on_input: self.on_input,
            },
        };

        let visible_count = if self.collapse_tags {
            self.max_collapse_tags.min(tags.len())
        } else {
            tags.len()
        };
        let hidden_count = tags.len().saturating_sub(visible_count);

        let close_label = cx.locale().tag.close.clone();
        let clear_label = cx.locale().common.clear.clone();
        let aria_label = self
            .aria_label
            .clone()
            .or_else(|| self.placeholder.clone())
            .unwrap_or_else(|| {
                if is_zh {
                    String::from("输入标签")
                } else {
                    String::from("Input tag")
                }
            });

        let mut inner = row()
            .key(inner_key)
            .grow(1.0)
            .min_w(0.0)
            .flex_wrap()
            .center_y()
            .gap(metrics.gap);
        if tags.is_empty() && !has_prefix {
            inner = inner.pl(metrics.inner_pad_x);
        }
        if tags.is_empty() && !has_suffix {
            inner = inner.pr(metrics.inner_pad_x);
        }

        if self.draggable && closable {
            let st_l = store.clone();
            let sc_l = scope.to_owned();
            let k_l = key.clone();
            inner = inner.chain_on_layout_handler(LayoutHandler::any(move |rect, tx| {
                tx.live_only();
                st_l.update_in_place_silent(&sc_l, &k_l, InputTagDragState::default, |ds| {
                    ds.inner_rect = Some(rect);
                });
            }));
        }

        // Visible tag chips
        for (idx, val) in tags.iter().enumerate().take(visible_count) {
            let is_dragging = drag_state.dragging_index == Some(idx);
            let mut chip = build_tag_chip(
                &key,
                idx,
                val,
                &metrics,
                tag_font,
                &tag_colors,
                closable,
                disabled,
                self.draggable && closable,
                is_dragging,
                &close_label,
                self.tag_slot.as_ref(),
                store,
                scope,
                &runtime_cfg,
                &input_key,
                cx,
            );
            if is_dragging {
                chip = chip.opacity(0.5);
            }
            inner = inner.child(chip);
        }

        // Collapsed `+ N` overflow pill (with optional interactive Tooltip)
        if self.collapse_tags && hidden_count > 0 {
            let mut pill = SelectionOverflowTag::new(hidden_count)
                .key(format!("{key}/collapse-tag"))
                .content(
                    text(format!("+ {hidden_count}"))
                        .font(tag_font)
                        .color(tag_colors.fg),
                )
                .height(metrics.tag_h)
                .px(metrics.tag_px)
                .radius(theme.border_radius_base)
                .bg(tag_colors.bg)
                .fg(tag_colors.fg)
                .build(cx);
            if let Some(bc) = tag_colors.border {
                pill = pill.border(1.0, bc).border_layout();
            }
            if self.collapse_tags_tooltip {
                let mut tip_list = row()
                    .key(format!("{key}/collapse-list"))
                    .flex_wrap()
                    .center_y()
                    .gap(metrics.gap);
                for (offset, val) in tags.iter().enumerate().skip(visible_count) {
                    let chip = build_tag_chip(
                        &key,
                        offset,
                        val,
                        &metrics,
                        tag_font,
                        &tag_colors,
                        closable,
                        disabled,
                        false,
                        false,
                        &close_label,
                        self.tag_slot.as_ref(),
                        store,
                        scope,
                        &runtime_cfg,
                        &input_key,
                        cx,
                    );
                    tip_list = tip_list.child(chip);
                }
                let tip_el = Tooltip::new(tip_list, pill)
                    .key(format!("{key}/collapse-tip"))
                    .effect(self.effect)
                    .placement(Placement::Bottom)
                    .enterable(true)
                    .disabled(disabled)
                    .build(cx);
                inner = inner.child(tip_el);
            } else {
                inner = inner.child(pill);
            }
        }

        // Input element (controlled `TextEdit` or uncontrolled `AppCursor` + IME textbox)
        let placeholder = if tags.is_empty() {
            self.placeholder.unwrap_or_default()
        } else {
            String::new()
        };
        let min_input_w = if tags.is_empty() {
            MIN_INPUT_WIDTH_EMPTY
        } else {
            MIN_INPUT_WIDTH_WITH_TAGS
        };

        let input_el = if let Some((edit, lens)) = self.input_edit {
            let st_k = store.clone();
            let sc_k = scope.to_owned();
            let k_k = key.clone();
            let cfg_k = runtime_cfg.clone();
            let edit_text_empty = edit.text.is_empty();
            text_input(&edit, input_font)
                .key(input_key.clone())
                .label(aria_label)
                .single_line()
                .grow(1.0)
                .min_w(min_input_w)
                .h(metrics.tag_h)
                .align_y(rune::Align::Center)
                .color(if disabled {
                    theme.disabled_text_color
                } else {
                    theme.components.input_text_color
                })
                .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                .placeholder(placeholder, theme.text_color_placeholder)
                .disabled(disabled)
                .on_edit_handler(lens)
                .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    if cfg_k.disabled || cfg_k.readonly {
                        return false;
                    }
                    if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                        return false;
                    }
                    match &ev.key {
                        Key::Enter if cfg_k.trigger == InputTagTrigger::Enter => {
                            commit_pending_input(s, &st_k, &sc_k, &k_k, &cfg_k, tx)
                        }
                        Key::Backspace if edit_text_empty => {
                            let cur = current_tags_from_store(&st_k, &sc_k, &k_k, &cfg_k);
                            if !cur.is_empty() && cfg_k.closable {
                                remove_tag_at(s, &st_k, &sc_k, &k_k, &cfg_k, cur.len() - 1, tx);
                                true
                            } else {
                                false
                            }
                        }
                        _ => false,
                    }
                }))
        } else {
            build_uncontrolled_input(
                &key,
                &input_key,
                &aria_label,
                &input_text,
                &placeholder,
                min_input_w,
                metrics.tag_h,
                input_font,
                disabled,
                is_focused && !disabled,
                store,
                scope,
                &runtime_cfg,
                cx,
            )
        };
        inner = inner.child(input_el);

        // Fixed-position drop indicator line during tag drag reorder
        if self.draggable
            && let Some([ind_left, ind_top]) = drag_state.indicator_pos
        {
            inner = inner.child(
                el().key(format!("{key}/drop-indicator"))
                    .w(1.0)
                    .h(metrics.tag_h)
                    .fill(theme.primary.base)
                    .pin(Some(ind_left), Some(ind_top), None, None),
            );
        }

        // Outer shell container wrapped via `FieldChrome`
        let mut wrapper = row()
            .key(box_key)
            .role("group")
            .min_h(metrics.min_h)
            .py(metrics.pad_y)
            .px(metrics.gap)
            .center_y();
        wrapper = if let Some(w) = self.width {
            wrapper.w(w)
        } else {
            wrapper.w_full()
        };

        if let Some(prefix_slot) = self.prefix {
            wrapper = wrapper.child(
                row()
                    .key(format!("{key}/prefix"))
                    .shrink_by(0.0)
                    .center_y()
                    .px(metrics.inner_pad_x)
                    .color(affix_color)
                    .child(prefix_slot.render_styled(cx, input_font, affix_color)),
            );
        }

        wrapper = wrapper.child(inner);

        if has_suffix {
            let mut suffix_row = row()
                .key(format!("{key}/suffix"))
                .shrink_by(0.0)
                .center_y()
                .gap(8.0)
                .px(metrics.inner_pad_x)
                .color(affix_color);
            if let Some(suffix_slot) = self.suffix {
                suffix_row = suffix_row.child(suffix_slot.render_styled(cx, input_font, affix_color));
            }
            if show_clear {
                let clear_icon = self
                    .clear_icon
                    .unwrap_or_else(|| IconSource::from(&CIRCLE_CLOSE));
                let st_c = store.clone();
                let sc_c = scope.to_owned();
                let k_c = key.clone();
                let cfg_c = runtime_cfg.clone();
                let inp_k_c = input_key.clone();
                let clr_btn = FieldClearButton::new(format!("{key}/clear"), clear_label)
                    .icon(clear_icon)
                    .icon_size(14.0)
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        clear_all_tags(s, &st_c, &sc_c, &k_c, &cfg_c, tx);
                        tx.focus(&inp_k_c, false);
                    }))
                    .build(cx);
                suffix_row = suffix_row.child(clr_btn);
            }
            wrapper = wrapper.child(suffix_row);
        }

        let mut styled = FieldChrome::new(&key)
            .variant(self.variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .focused(is_focused && !disabled)
            .track_focus_within(false)
            .apply(wrapper, cx);

        if !disabled {
            let focus_k = input_key.clone();
            styled = styled
                .cursor(Cursor::Text)
                .on_press(TxHandler::any(move |tx: &mut Tx| {
                    tx.focus(&focus_k, false);
                }));

            let (st_h, sc_h, k_h) = (store.clone(), scope.to_owned(), key.clone());
            styled = styled.chain_on_hover_change_handler(BoolHandler::from_erased(
                move |_, inside, tx| {
                    let prev = st_h
                        .get::<InputTagState>(&sc_h, &k_h)
                        .is_some_and(|st| st.hovered);
                    if prev == inside {
                        tx.live_only();
                        return;
                    }
                    st_h.update(&sc_h, &k_h, InputTagState::default, |st| {
                        st.hovered = inside;
                    });
                },
            ));

            let (st_f, sc_f, k_f, cfg_f) = (
                store.clone(),
                scope.to_owned(),
                key.clone(),
                runtime_cfg.clone(),
            );
            styled = styled.chain_on_focus_within_change_handler(BoolHandler::from_erased(
                move |s, within, tx| {
                    let prev = st_f
                        .get::<InputTagState>(&sc_f, &k_f)
                        .is_some_and(|st| st.focused);
                    if prev == within {
                        tx.live_only();
                        return;
                    }
                    st_f.update(&sc_f, &k_f, InputTagState::default, |st| {
                        st.focused = within;
                    });
                    if !within {
                        if cfg_f.save_on_blur {
                            let _ = commit_pending_input(s, &st_f, &sc_f, &k_f, &cfg_f, tx);
                        } else {
                            st_f.update(&sc_f, &k_f, InputTagState::default, |st| {
                                st.input.clear();
                            });
                        }
                    }
                },
            ));
        }

        styled
    }
}

#[allow(clippy::too_many_arguments)]
fn build_tag_chip(
    base_key: &str,
    index: usize,
    value: &str,
    metrics: &SizeMetrics,
    font: rune::TextStyle,
    colors: &ResolvedTagColors,
    closable: bool,
    disabled: bool,
    draggable: bool,
    is_dragging: bool,
    close_label: &str,
    tag_slot: Option<&TagSlotFn>,
    store: &WidgetStore,
    scope: &str,
    cfg: &InputTagRuntimeConfig,
    input_key: &str,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let chip_key = format!("{base_key}/tag-{index}");
    let close_key = format!("{base_key}/tag-{index}/close");

    let mut chip = if let Some(render_slot) = tag_slot {
        let mut custom_chip = row()
            .key(chip_key)
            .pl(metrics.tag_px)
            .pr(if closable { 4.0 } else { metrics.tag_px })
            .h(metrics.tag_h)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_base)
            .fill(colors.bg)
            .child(render_slot(value, index, cx, colors.fg));
        if closable {
            let st_x = store.clone();
            let sc_x = scope.to_owned();
            let k_x = base_key.to_owned();
            let cfg_x = cfg.clone();
            let x_btn = el()
                .key(close_key)
                .role("button")
                .label(format!("{close_label}: {value}"))
                .w(TAG_CLOSE_BOX_W)
                .h(TAG_CLOSE_BOX_W)
                .radius(TAG_CLOSE_BOX_W * 0.5)
                .center()
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focusable(false)
                .preserve_focus_on_press(true)
                .keyboard_focus_only()
                .hover_fill(colors.close_hover_bg)
                .on_press(TxHandler::from_erased(move |s, tx| {
                    remove_tag_at(s, &st_x, &sc_x, &k_x, &cfg_x, index, tx);
                }))
                .child(
                    ElIcon::new(&CLOSE)
                        .size(TAG_CLOSE_ICON_SIZE)
                        .color(colors.fg)
                        .group_color(Color::WHITE)
                        .build(cx),
                );
            custom_chip = custom_chip.child(x_btn);
        }
        custom_chip
    } else {
        let st_x = store.clone();
        let sc_x = scope.to_owned();
        let k_x = base_key.to_owned();
        let cfg_x = cfg.clone();
        SelectionTag::new(value)
            .key(chip_key)
            .height(metrics.tag_h)
            .pl(metrics.tag_px)
            .pr(if closable { 4.0 } else { metrics.tag_px })
            .radius(theme.border_radius_base)
            .font(font)
            .bg(colors.bg)
            .fg(colors.fg)
            .bordered(false)
            .disabled(disabled)
            .closable(closable)
            .close_key(close_key)
            .close_label(format!("{close_label}: {value}"))
            .close_box_width(TAG_CLOSE_BOX_W)
            .close_icon_size(TAG_CLOSE_ICON_SIZE)
            .on_close(TxHandler::from_erased(move |s, tx| {
                remove_tag_at(s, &st_x, &sc_x, &k_x, &cfg_x, index, tx);
            }))
            .build(cx)
    };

    if let Some(bc) = colors.border {
        chip = chip.border(1.0, bc).border_layout();
    }

    if draggable {
        chip = chip.cursor(if is_dragging {
            Cursor::Grabbing
        } else {
            Cursor::Grab
        });

        let st_l = store.clone();
        let sc_l = scope.to_owned();
        let k_l = base_key.to_owned();
        chip = chip.chain_on_layout_handler(LayoutHandler::any(move |rect, tx| {
            tx.live_only();
            st_l.update_in_place_silent(&sc_l, &k_l, InputTagDragState::default, |ds| {
                if ds.tag_rects.len() <= index {
                    ds.tag_rects.resize(index + 1, [0.0; 4]);
                }
                ds.tag_rects[index] = rect;
            });
        }));

        let st_d = store.clone();
        let sc_d = scope.to_owned();
        let k_d = base_key.to_owned();
        let cfg_d = cfg.clone();
        let inp_k_d = input_key.to_owned();
        chip = chip.on_drag_handler(DragHandler::from_erased(
            move |mut s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| match d.phase {
                Phase::Down => {
                    d.data = index as f32;
                    st_d.update(&sc_d, &k_d, InputTagDragState::default, |ds| {
                        ds.dragging_index = Some(index);
                        ds.drop_index = None;
                        ds.drop_after = false;
                        ds.indicator_pos = None;
                    });
                }
                Phase::Move => {
                    let pointer = d.window_point();
                    let (prev_drop, prev_after, prev_ind, next_target) = st_d
                        .get::<InputTagDragState>(&sc_d, &k_d)
                        .map(|ds| {
                            let target = ds.inner_rect.and_then(|inner_rect| {
                                compute_drop_target(
                                    index,
                                    pointer,
                                    inner_rect,
                                    &ds.tag_rects,
                                    cfg_d.gap,
                                )
                            });
                            (ds.drop_index, ds.drop_after, ds.indicator_pos, target)
                        })
                        .unwrap_or((None, false, None, None));
                    let (next_drop, next_after, next_ind) = match next_target {
                        Some((drop_idx, drop_after, ind_pos)) => {
                            (Some(drop_idx), drop_after, Some(ind_pos))
                        }
                        None => (None, false, None),
                    };
                    if prev_drop == next_drop
                        && prev_after == next_after
                        && prev_ind == next_ind
                    {
                        tx.live_only();
                        return;
                    }
                    st_d.update(&sc_d, &k_d, InputTagDragState::default, |ds| {
                        ds.drop_index = next_drop;
                        ds.drop_after = next_after;
                        ds.indicator_pos = next_ind;
                    });
                }
                Phase::Up => {
                    let ds = st_d
                        .get::<InputTagDragState>(&sc_d, &k_d)
                        .unwrap_or_default();
                    let cancelled = d.cancelled();
                    st_d.update(&sc_d, &k_d, InputTagDragState::default, |entry| {
                        entry.dragging_index = None;
                        entry.drop_index = None;
                        entry.drop_after = false;
                        entry.indicator_pos = None;
                    });
                    if !cancelled
                        && let Some(drop_idx) = ds.drop_index
                        && drop_idx != index
                    {
                        let mut tags = current_tags_from_store(&st_d, &sc_d, &k_d, &cfg_d);
                        if index < tags.len() {
                            let new_idx =
                                reorder_index(index, drop_idx, ds.drop_after, tags.len());
                            if new_idx != index {
                                let moved = tags.remove(index);
                                tags.insert(new_idx, moved.clone());
                                if cfg_d.controlled_tags.is_none() {
                                    let next_tags = tags.clone();
                                    st_d.update(&sc_d, &k_d, InputTagState::default, |st| {
                                        st.initialized = true;
                                        st.tags = next_tags;
                                    });
                                }
                                if let Some(cb) = &cfg_d.callbacks.on_drag_tag {
                                    cb(s.reborrow(), index, new_idx, moved, tx);
                                }
                                if let Some(cb) = &cfg_d.callbacks.on_change {
                                    cb(s, tags, tx);
                                }
                            }
                        }
                    }
                    tx.focus(&inp_k_d, false);
                    tx.instant();
                }
            },
        ));
    }

    chip
}

#[allow(clippy::too_many_arguments)]
fn build_uncontrolled_input(
    base_key: &str,
    input_key: &str,
    aria_label: &str,
    input_text: &str,
    placeholder: &str,
    min_w: f32,
    h: f32,
    font: rune::TextStyle,
    disabled: bool,
    is_focused: bool,
    store: &WidgetStore,
    scope: &str,
    cfg: &InputTagRuntimeConfig,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let ime_commit: Option<ImeCommitFn> = if !disabled {
        let st_i = store.clone();
        let sc_i = scope.to_owned();
        let k_i = base_key.to_owned();
        let cfg_i = cfg.clone();
        Some(Rc::new(move |committed: &str, tx: &mut Tx| {
            if cfg_i.disabled || cfg_i.readonly || committed.is_empty() {
                return false;
            }
            let tags = current_tags_from_store(&st_i, &sc_i, &k_i, &cfg_i);
            if cfg_i.max.is_some_and(|m| tags.len() >= m) {
                st_i.update(&sc_i, &k_i, InputTagState::default, |st| {
                    st.input.clear();
                });
                tx.instant();
                return true;
            }
            let next_raw = {
                let mut cur = st_i
                    .get::<InputTagState>(&sc_i, &k_i)
                    .map(|st| st.input)
                    .unwrap_or_default();
                cur.push_str(committed);
                cur
            };
            if let Some(split) = cfg_i.delimiter.split_tags(&next_raw) {
                let mut next_tags = tags;
                let mut to_add = split;
                if let Some(max) = cfg_i.max {
                    to_add.truncate(max.saturating_sub(next_tags.len()));
                }
                if cfg_i.controlled_tags.is_none() && !to_add.is_empty() {
                    next_tags.extend(to_add);
                    st_i.update(&sc_i, &k_i, InputTagState::default, |st| {
                        st.initialized = true;
                        st.tags = next_tags;
                        st.input.clear();
                    });
                } else {
                    st_i.update(&sc_i, &k_i, InputTagState::default, |st| {
                        st.input.clear();
                    });
                }
                tx.instant();
                return true;
            }
            st_i.update(&sc_i, &k_i, InputTagState::default, |st| {
                if !st.initialized && cfg_i.controlled_tags.is_none() {
                    st.initialized = true;
                    st.tags = cfg_i.default_tags.clone();
                }
                st.input = next_raw;
            });
            tx.instant();
            true
        }))
    } else {
        None
    };

    let ime_focused = !disabled && is_app_ime_focused(store, scope, input_key);
    let preedit = if ime_focused {
        sync_app_ime_target(store, scope, input_key, ime_commit.clone());
        active_app_ime_preedit(store, scope, input_key)
    } else {
        None
    };
    let show_caret = is_focused || ime_focused;
    let caret_h = (font.line_height.max(font.size + 2.0)).min((h - 4.0).max(12.0));

    let mut content = row()
        .grow(1.0)
        .min_w(min_w)
        .h(h)
        .center_y()
        .clip_x()
        .gap(0.0);

    if input_text.is_empty() && preedit.is_none() {
        if show_caret {
            content = content.child(
                el().key(format!("{base_key}/ime-caret"))
                    .w(1.5)
                    .h(caret_h)
                    .shrink_by(0.0)
                    .fill(theme.primary.base)
                    .ime_cursor(),
            );
        }
        if !placeholder.is_empty() {
            content = content.child(
                text(placeholder.to_owned())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
                    .font(font)
                    .color(theme.text_color_placeholder),
            );
        }
    } else {
        if !input_text.is_empty() {
            content = content.child(
                text(input_text.to_owned())
                    .shrink_by(0.0)
                    .font(font)
                    .color(if disabled {
                        theme.disabled_text_color
                    } else {
                        theme.components.input_text_color
                    }),
            );
        }
        if let Some((pre_txt, _)) = preedit {
            content = content.child(
                el().shrink_by(0.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.primary.base)
                    .child(text(pre_txt).font(font).color(theme.components.input_text_color)),
            );
        }
        if show_caret {
            content = content.child(
                el().key(format!("{base_key}/ime-caret"))
                    .w(1.5)
                    .h(caret_h)
                    .shrink_by(0.0)
                    .fill(theme.primary.base)
                    .ime_cursor(),
            );
        }
    }

    let mut input = content
        .key(input_key.to_owned())
        .role("textbox")
        .label(aria_label.to_owned())
        .cursor(if disabled {
            Cursor::NotAllowed
        } else {
            Cursor::Text
        })
        .focusable(!disabled)
        .focus_on_press();

    if !disabled {
        let st_fc = store.clone();
        let sc_fc = scope.to_owned();
        let ik_fc = input_key.to_owned();
        let commit_fc = ime_commit.clone();
        input = input.on_focus_change_handler(BoolHandler::from_erased(move |_, focused, tx| {
            set_app_ime_focus(&st_fc, &sc_fc, &ik_fc, focused, commit_fc.clone());
            if !focused {
                clear_app_ime_preedit(&st_fc, &sc_fc, &ik_fc);
            }
            tx.live_only();
        }));

        let st_k = store.clone();
        let sc_k = scope.to_owned();
        let k_k = base_key.to_owned();
        let cfg_k = cfg.clone();
        input = input.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            if cfg_k.disabled {
                return false;
            }
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Enter if cfg_k.trigger == InputTagTrigger::Enter => {
                    commit_pending_input(s, &st_k, &sc_k, &k_k, &cfg_k, tx)
                }
                Key::Text(t) if cfg_k.trigger == InputTagTrigger::Space && t == " " => {
                    commit_pending_input(s, &st_k, &sc_k, &k_k, &cfg_k, tx)
                }
                Key::Text(t) => {
                    insert_text_fragment(s, &st_k, &sc_k, &k_k, &cfg_k, t, tx);
                    true
                }
                Key::Backspace => {
                    let cur_input = st_k
                        .get::<InputTagState>(&sc_k, &k_k)
                        .map(|st| st.input)
                        .unwrap_or_default();
                    if !cur_input.is_empty() {
                        st_k.update(&sc_k, &k_k, InputTagState::default, |st| {
                            st.input.pop();
                        });
                        tx.instant();
                        true
                    } else if cfg_k.closable {
                        let cur_tags = current_tags_from_store(&st_k, &sc_k, &k_k, &cfg_k);
                        if !cur_tags.is_empty() {
                            remove_tag_at(s, &st_k, &sc_k, &k_k, &cfg_k, cur_tags.len() - 1, tx);
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                }
                _ => false,
            }
        }));
    }

    input
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, col, el};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::{ConfigProvider, ElTheme};

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .rect
    }

    fn has_text<S: 'static>(rt: &Runtime<S>, needle: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
    }

    fn type_text<S: 'static>(rt: &mut Runtime<S>, s: &str) {
        for ch in s.chars() {
            rt.key(KeyEvent::from(Key::Text(ch.to_string())));
        }
        rt.frame(0.016);
    }

    #[test]
    fn delimiter_splits_trims_and_ignores_non_matching_text() {
        let d = InputTagDelimiter::from(",");
        assert_eq!(d.split_tags("plain"), None);
        assert_eq!(
            d.split_tags("alpha, beta, , gamma,"),
            Some(vec!["alpha".into(), "beta".into(), "gamma".into()])
        );
        assert_eq!(d.split_tags(" , , "), Some(Vec::new()));
    }

    #[test]
    fn basic_enter_add_and_backspace_remove() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            changes: Vec<Vec<String>>,
            removed: Vec<(String, usize)>,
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
            );
            let body = col().padding(16.0).w(320.0).child(
                InputTag::new()
                    .key("it")
                    .placeholder("Add tag")
                    .on_change(|st: &mut State, tags, _| st.changes.push(tags))
                    .on_remove_tag(|st: &mut State, val, idx, _| st.removed.push((val, idx)))
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (400.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(has_text(&rt, "Add tag"));

        click_key(&mut rt, "it/input");
        type_text(&mut rt, "rust");
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);

        assert!(has_text(&rt, "rust"));
        assert_eq!(rt.state.changes.last(), Some(&vec!["rust".to_owned()]));

        // Backspace on empty input removes last tag
        rt.key(KeyEvent::from(Key::Backspace));
        rt.frame(0.016);
        assert!(!has_text(&rt, "rust"));
        assert_eq!(rt.state.removed, vec![("rust".to_owned(), 0)]);
    }

    #[test]
    fn max_and_delimiter_enforce_tag_limit() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            latest: Vec<String>,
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
            );
            let body = col().padding(16.0).w(360.0).child(
                InputTag::new()
                    .key("it-max")
                    .max(2)
                    .delimiter(",")
                    .on_change(|st: &mut State, tags, _| st.latest = tags)
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (420.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        click_key(&mut rt, "it-max/input");

        rt.key(KeyEvent::from(Key::Text("a, b, c,".to_owned())));
        rt.frame(0.016);

        assert_eq!(rt.state.latest, vec!["a".to_owned(), "b".to_owned()]);
        assert!(has_text(&rt, "a"));
        assert!(has_text(&rt, "b"));
        assert!(!has_text(&rt, "c"));

        type_text(&mut rt, "d");
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert_eq!(rt.state.latest, vec!["a".to_owned(), "b".to_owned()]);
    }

    #[test]
    fn space_trigger_clearable_and_disabled() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            clears: usize,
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
            );
            let body = col()
                .padding(16.0)
                .gap(12.0)
                .w(360.0)
                .child(
                    InputTag::new()
                        .key("it-sp")
                        .trigger(InputTagTrigger::Space)
                        .clearable(true)
                        .on_clear(|st: &mut State, _| st.clears += 1)
                        .build(&ui_cx),
                )
                .child(
                    InputTag::new()
                        .key("it-dis")
                        .default_value(vec!["locked".into()])
                        .disabled(true)
                        .clearable(true)
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (420.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);

        click_key(&mut rt, "it-sp/input");
        type_text(&mut rt, "one two ");
        assert!(has_text(&rt, "one"));
        assert!(has_text(&rt, "two"));

        click_key(&mut rt, "it-sp/clear");
        assert_eq!(rt.state.clears, 1);
        assert!(!has_text(&rt, "one"));
        assert!(!has_text(&rt, "two"));

        // Disabled InputTag ignores typing and renders no clear button
        assert!(rt.find("it-dis/clear").is_none());
        assert!(rt.find("it-dis/tag-0/close").is_none());
        assert!(has_text(&rt, "locked"));
    }

    #[test]
    fn collapse_tags_and_tooltip_overflow() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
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
            );
            let body = col().padding(24.0).w(360.0).child(
                InputTag::new()
                    .key("it-col")
                    .default_value(vec![
                        "t1".into(),
                        "t2".into(),
                        "t3".into(),
                        "t4".into(),
                    ])
                    .collapse_tags(true)
                    .collapse_tags_tooltip(true)
                    .max_collapse_tags(2)
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (420.0, 260.0), Env::new(true, 1.0));
        rt.frame(0.0);

        assert!(has_text(&rt, "t1"));
        assert!(has_text(&rt, "t2"));
        assert!(!has_text(&rt, "t3"));
        assert!(has_text(&rt, "+ 2"));

        let r = rect_of(&rt, "it-col/collapse-tag");
        rt.pointer_move(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
        for _ in 0..8 {
            rt.frame(0.02);
        }
        assert!(has_text(&rt, "t3"));
        assert!(has_text(&rt, "t4"));
    }

    #[test]
    fn draggable_reorder_and_escape_cancel() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            reorders: Vec<(usize, usize, String)>,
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
            );
            let body = col().padding(24.0).w(420.0).child(
                InputTag::new()
                    .key("it-drag")
                    .default_value(vec!["alpha".into(), "beta".into(), "gamma".into()])
                    .draggable(true)
                    .on_drag_tag(|st: &mut State, old_i, new_i, val, _| {
                        st.reorders.push((old_i, new_i, val));
                    })
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (480.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);

        let r0 = rect_of(&rt, "it-drag/tag-0");
        let r2 = rect_of(&rt, "it-drag/tag-2");
        let sx = r0[0] + r0[2] * 0.3;
        let sy = r0[1] + r0[3] * 0.5;
        let tx = r2[0] + r2[2] * 0.8;
        let ty = r2[1] + r2[3] * 0.5;

        // Drag and cancel with Escape -> no reorder
        rt.pointer_down(sx, sy);
        rt.pointer_move(tx, ty);
        rt.frame(0.016);
        rt.key(KeyEvent::from(Key::Escape));
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(rt.state.reorders.is_empty());

        // Normal drag -> moves index 0 after index 2 (new index 2)
        rt.pointer_down(sx, sy);
        rt.pointer_move(tx, ty);
        rt.frame(0.016);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert_eq!(rt.state.reorders, vec![(0, 2, "alpha".to_owned())]);
    }

    #[test]
    fn save_on_blur_and_zero_fps_idle() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            saved: Vec<String>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ElTheme::light();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let body = col()
                .padding(16.0)
                .gap(16.0)
                .w(360.0)
                .child(
                    InputTag::new()
                        .key("it-blur")
                        .save_on_blur(true)
                        .on_change(|st: &mut State, tags, _| st.saved = tags)
                        .build(&ui_cx),
                )
                .child(el().key("away").size(80.0, 24.0).focusable(true));
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (420.0, 220.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(!rt.frame(0.016), "idle InputTag must stay 0 FPS");

        click_key(&mut rt, "it-blur/input");
        type_text(&mut rt, "blur-tag");
        click_key(&mut rt, "away");
        assert_eq!(rt.state.saved, vec!["blur-tag".to_owned()]);
        assert!(has_text(&rt, "blur-tag"));
    }

    #[test]
    fn controlled_model_value_stays_authoritative() {
        struct State {
            store: WidgetStore,
            tags: Vec<String>,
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
            );
            let body = col().padding(16.0).w(320.0).child(
                InputTag::new()
                    .key("it-ctrl")
                    .model_value(s.tags.clone())
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                tags: vec!["server".into()],
            },
            view,
            (400.0, 180.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(has_text(&rt, "server"));

        // Without updating `s.tags`, adding via Enter must not overwrite controlled prop
        click_key(&mut rt, "it-ctrl/input");
        type_text(&mut rt, "ignored");
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert!(has_text(&rt, "server"));
        assert!(!has_text(&rt, "ignored"));

        // Updating controlled state reflects immediately
        rt.update(|s, _| s.tags = vec!["synced".into()]);
        rt.frame(0.016);
        assert!(!has_text(&rt, "server"));
        assert!(has_text(&rt, "synced"));
    }
}
