//! Element Plus `2.14.10` `InputOtp` multi-cell one-time password input widget.
//!
//! Mirrors `.ref/element-plus/packages/components/input-otp/` and
//! `.ref/element-plus/packages/theme-chalk/src/input-otp.scss`.
//!
//! Key guarantees:
//! - Reuses [`FieldChrome`] for `Outlined`, `Filled`, and `Underlined` variants.
//! - Highlights **only** the single genuinely focused cell (`focused_index == Some(index)`),
//!   with zero sticky mouse focus and 0 FPS idle (static caret bar, no blink loop).
//! - Full keyboard navigation (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `Home`, `End`,
//!   `Backspace`, `Delete`) and paste distribution via `Ctrl/Cmd+V`, `Shift+Insert`, multi-char
//!   `Key::Text`, and root `cx.register_paste_handler`.
//! - Controlled (`value`) and `WidgetStore`-backed uncontrolled (`default_value`) modes with
//!   zero `thread_local!`.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::host::{ClipboardData, DesktopHost, HostState};
use ep_primitives::primitives::field_chrome::FieldChrome;
use ep_primitives::primitives::parts::PartModifiers;
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, ValidateStatus, Variant};
use rune::{BoolHandler, Cursor, El, Key, KeyEvent, KeyHandler, Tx, TxHandler, el, row, text};

/// Visual surface style for [`InputOtp`], matching Element Plus `2.14.10` `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputOtpType {
    /// Default 1px bordered cells (`--el-border-color`, primary border + subtle halo on focus).
    #[default]
    Outlined,
    /// Soft filled cells (`--el-fill-color-light`, switching to blank + primary border on focus).
    Filled,
    /// Zero-radius bottom-border-only cells.
    Underlined,
}

impl InputOtpType {
    /// Maps this OTP type to the canonical [`FieldChrome`] [`Variant`].
    pub const fn to_variant(self) -> Variant {
        match self {
            Self::Outlined => Variant::Outlined,
            Self::Filled => Variant::Filled,
            Self::Underlined => Variant::Underlined,
        }
    }

    /// Canonical Element Plus type keyword (`"outlined"`, `"filled"`, `"underlined"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Filled => "filled",
            Self::Underlined => "underlined",
        }
    }
}

/// Semantic sub-parts of [`InputOtp`] exposed for [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputOtpPart {
    /// Each individual OTP input cell (after [`FieldChrome`] styling).
    Cell,
    /// Separator element placed between adjacent cells.
    Separator,
    /// Centered dot rendered inside a filled cell when `mask(true)` is enabled.
    MaskDot,
    /// Static vertical caret bar shown inside an empty genuinely focused cell.
    Caret,
}

type OtpValidatorFn = Rc<dyn Fn(char, usize) -> bool>;
type OtpSeparatorFn = Rc<dyn Fn(usize) -> Option<String>>;
type OtpValueFn = Rc<dyn Fn(HostState<'_>, &str, &mut Tx)>;
type OtpFocusFn = Rc<dyn Fn(HostState<'_>, &mut Tx)>;

#[derive(Clone)]
enum SeparatorSpec {
    Fixed(String),
    Fn(OtpSeparatorFn),
}

impl SeparatorSpec {
    fn resolve(&self, index: usize) -> Option<String> {
        let s = match self {
            Self::Fixed(s) => s.clone(),
            Self::Fn(f) => f(index)?,
        };
        if s.is_empty() { None } else { Some(s) }
    }
}

/// Private state stored in [`WidgetStore`] keyed by `(scope, widget_key)`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct InputOtpState {
    initialized: bool,
    chars: Vec<Option<char>>,
    focused_index: Option<usize>,
    value_on_focus: String,
}

#[derive(Clone)]
struct OtpMutationCtx {
    store: WidgetStore,
    scope: String,
    state_key: String,
    root_key: String,
    length: usize,
    numeric_only: bool,
    validator: Option<OtpValidatorFn>,
    readonly: bool,
    motion_enabled: bool,
    on_update: Option<OtpValueFn>,
    on_finish: Option<OtpValueFn>,
}

impl OtpMutationCtx {
    fn cell_focus_key(&self, index: usize) -> String {
        format!("{}/cell-{index}", self.root_key)
    }

    fn move_focus(&self, target: usize, tx: &mut Tx) {
        let clamped = target.min(self.length.saturating_sub(1));
        self.store
            .update_in_place(&self.scope, &self.state_key, InputOtpState::default, |st| {
                st.focused_index = Some(clamped);
            });
        tx.focus(&self.cell_focus_key(clamped), false);
        if !self.motion_enabled {
            tx.instant();
            tx.color_motion(rune::Spring::NONE);
        }
    }

    fn emit_value_change(&self, mut state: HostState<'_>, new_val: &str, tx: &mut Tx) {
        if let Some(cb) = &self.on_update {
            cb(state.reborrow(), new_val, tx);
        }
        if new_val.chars().count() == self.length
            && let Some(cb) = &self.on_finish
        {
            cb(state, new_val, tx);
        }
    }

    fn apply_text_at(
        &self,
        state: HostState<'_>,
        index: usize,
        raw: &str,
        tx: &mut Tx,
    ) -> bool {
        if self.readonly {
            return true;
        }
        let char_count = raw.chars().count();
        if char_count == 0 {
            return false;
        }

        let cur = self
            .store
            .get::<InputOtpState>(&self.scope, &self.state_key)
            .unwrap_or_default();
        let mut chars = normalize_chars(&cur.chars, self.length);
        let prev_val = format_value(&chars, self.length);
        let target_index = get_first_index(&chars, index);

        if char_count > 1 {
            let accepted = filter_paste_chars(
                raw,
                target_index,
                self.length,
                self.numeric_only,
                self.validator.as_ref(),
            );
            if accepted.is_empty() {
                tx.live_only();
                return true;
            }
            for (offset, ch) in accepted.iter().enumerate() {
                chars[target_index + offset] = Some(*ch);
            }
            let next_focus = (target_index + accepted.len()).min(self.length.saturating_sub(1));
            let new_val = format_value(&chars, self.length);
            self.store
                .update_in_place(&self.scope, &self.state_key, InputOtpState::default, |st| {
                    st.initialized = true;
                    st.chars = chars;
                    st.focused_index = Some(next_focus);
                });
            tx.focus(&self.cell_focus_key(next_focus), false);
            if !self.motion_enabled {
                tx.instant();
                tx.color_motion(rune::Spring::NONE);
            }
            if new_val != prev_val {
                self.emit_value_change(state, &new_val, tx);
            }
            return true;
        }

        let ch = match raw.chars().next() {
            Some(c) => c,
            None => return false,
        };
        if !is_char_allowed(ch, target_index, self.numeric_only, self.validator.as_ref()) {
            if cur.focused_index != Some(target_index) {
                self.move_focus(target_index, tx);
            } else {
                tx.live_only();
            }
            return true;
        }

        chars[target_index] = Some(ch);
        let next_focus = (target_index + 1).min(self.length.saturating_sub(1));
        let new_val = format_value(&chars, self.length);
        self.store
            .update_in_place(&self.scope, &self.state_key, InputOtpState::default, |st| {
                st.initialized = true;
                st.chars = chars;
                st.focused_index = Some(next_focus);
            });
        tx.focus(&self.cell_focus_key(next_focus), false);
        if !self.motion_enabled {
            tx.instant();
            tx.color_motion(rune::Spring::NONE);
        }
        if new_val != prev_val {
            self.emit_value_change(state, &new_val, tx);
        }
        true
    }

    fn clear_cell(&self, state: HostState<'_>, index: usize, move_prev: bool, tx: &mut Tx) {
        if self.readonly {
            tx.live_only();
            return;
        }
        let cur = self
            .store
            .get::<InputOtpState>(&self.scope, &self.state_key)
            .unwrap_or_default();
        let mut chars = normalize_chars(&cur.chars, self.length);
        let prev_val = format_value(&chars, self.length);
        if index < chars.len() {
            chars[index] = None;
        }
        let next_focus = if move_prev {
            index.saturating_sub(1)
        } else {
            index.min(self.length.saturating_sub(1))
        };
        let new_val = format_value(&chars, self.length);
        if new_val == prev_val && cur.focused_index == Some(next_focus) {
            tx.live_only();
            return;
        }
        self.store
            .update_in_place(&self.scope, &self.state_key, InputOtpState::default, |st| {
                st.initialized = true;
                st.chars = chars;
                st.focused_index = Some(next_focus);
            });
        if next_focus != index {
            tx.focus(&self.cell_focus_key(next_focus), false);
        }
        if !self.motion_enabled {
            tx.instant();
            tx.color_motion(rune::Spring::NONE);
        }
        if new_val != prev_val {
            self.emit_value_change(state, &new_val, tx);
        }
    }
}

/// Element Plus `2.14.10` `InputOtp` builder.
pub struct InputOtp {
    key: String,
    value: Option<String>,
    default_value: Option<String>,
    length: usize,
    input_type: InputOtpType,
    size: Option<ComponentSize>,
    status: Option<ValidateStatus>,
    mask: bool,
    numeric_only: bool,
    validator: Option<OtpValidatorFn>,
    separator: Option<SeparatorSpec>,
    disabled: Option<bool>,
    readonly: bool,
    aria_label: Option<String>,
    parts: PartModifiers<InputOtpPart>,
    on_update: Option<OtpValueFn>,
    on_change: Option<OtpValueFn>,
    on_finish: Option<OtpValueFn>,
    on_focus: Option<OtpFocusFn>,
    on_blur: Option<OtpFocusFn>,
}

impl Default for InputOtp {
    fn default() -> Self {
        Self::new()
    }
}

impl InputOtp {
    /// Creates a default 6-cell outlined [`InputOtp`] builder.
    pub fn new() -> Self {
        Self {
            key: String::from("input-otp"),
            value: None,
            default_value: None,
            length: 6,
            input_type: InputOtpType::Outlined,
            size: None,
            status: None,
            mask: false,
            numeric_only: false,
            validator: None,
            separator: None,
            disabled: None,
            readonly: false,
            aria_label: None,
            parts: PartModifiers::new(),
            on_update: None,
            on_change: None,
            on_finish: None,
            on_focus: None,
            on_blur: None,
        }
    }

    /// Official Element Plus gap between cells (`large: 12px`, `default: 8px`, `small: 6px`).
    pub const fn default_gap(size: ComponentSize) -> f32 {
        match size {
            ComponentSize::Large => 12.0,
            ComponentSize::Default => 8.0,
            ComponentSize::Small => 6.0,
        }
    }

    /// Official Element Plus cell width: `calc(var(--el-input-otp-size) - 4px)`.
    pub fn default_field_width(theme: &ElTheme, size: ComponentSize) -> f32 {
        (theme.size_height(size) - 4.0).max(16.0)
    }

    /// Reads the current value stored for an uncontrolled [`InputOtp`] in `cx.store()`.
    pub fn read_value(cx: &UiCtx, key: &str) -> String {
        cx.store()
            .get::<InputOtpState>(cx.scope(), key)
            .map(|st| format_value(&st.chars, st.chars.len()))
            .unwrap_or_default()
    }

    /// Reads the currently focused cell index for an [`InputOtp`] in `cx.store()`, if any.
    pub fn focused_index(cx: &UiCtx, key: &str) -> Option<usize> {
        cx.store()
            .get::<InputOtpState>(cx.scope(), key)
            .and_then(|st| st.focused_index)
    }

    /// Sets the stable element / [`WidgetStore`] key for this OTP input.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets the controlled value (authoritative over internal [`WidgetStore`] state).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets an optional controlled value (`None` falls back to uncontrolled [`WidgetStore`] state).
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = value;
        self
    }

    /// Sets the initial value used once when mounting in uncontrolled mode.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets the number of OTP cells (default `6`, clamped to at least `1`).
    pub fn length(mut self, length: usize) -> Self {
        self.length = length.max(1);
        self
    }

    /// Sets the visual cell style (`Outlined`, `Filled`, `Underlined`).
    pub fn input_type(mut self, input_type: InputOtpType) -> Self {
        self.input_type = input_type;
        self
    }

    /// Overrides the component size (defaults to `cx.field_size()` then `theme.component_size`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Overrides validation status (defaults to `cx.field_status()`).
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Enables or disables password masking (`•` dot inside filled cells).
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    /// Restricts input and pasted characters to ASCII digits (`'0'..='9'`).
    pub fn numeric_only(mut self, numeric_only: bool) -> Self {
        self.numeric_only = numeric_only;
        self
    }

    /// Attaches a custom per-character validator `(ch, target_index) -> bool`.
    pub fn validator(mut self, f: impl Fn(char, usize) -> bool + 'static) -> Self {
        self.validator = Some(Rc::new(f));
        self
    }

    /// Displays a uniform separator string between adjacent cells.
    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = Some(SeparatorSpec::Fixed(sep.into()));
        self
    }

    /// Displays a dynamic separator returned for each gap `index` in `0..length - 1`.
    pub fn separator_fn(mut self, f: impl Fn(usize) -> Option<String> + 'static) -> Self {
        self.separator = Some(SeparatorSpec::Fn(Rc::new(f)));
        self
    }

    /// Disables all cells (inherits `cx.field_disabled()` monotonically).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Keeps cells focusable and arrow-navigable while rejecting all edits and pastes.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Overrides the group accessible label (defaults lazily to `cx.locale().input_otp.group_label`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Registers a modifier for a semantic [`InputOtpPart`].
    pub fn part(mut self, part: InputOtpPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Registers a modifier for the root group element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Fires immediately on every character update (`update:modelValue`).
    pub fn on_update<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_update = Some(Rc::new(move |s, v, _| {
            f(s.downcast::<S>(), v);
        }));
        self
    }

    /// Fires immediately on every character update with mutable [`Tx`].
    pub fn on_update_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(move |s, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    /// State-erased update callback (`update:modelValue`).
    pub fn on_update_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_update = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Fires when the OTP group blurs and the value differs from when focus entered (`change`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, v, _| {
            f(s.downcast::<S>(), v);
        }));
        self
    }

    /// Fires on blur with mutable [`Tx`] when the value changed since focus.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    /// State-erased blur change callback.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Fires when a value update fills all `length` cells (`finish`).
    pub fn on_finish<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_finish = Some(Rc::new(move |s, v, _| {
            f(s.downcast::<S>(), v);
        }));
        self
    }

    /// Fires with mutable [`Tx`] when a value update fills all `length` cells.
    pub fn on_finish_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_finish = Some(Rc::new(move |s, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    /// State-erased finish callback.
    pub fn on_finish_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_finish = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Fires when focus enters the OTP group from outside.
    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_focus = Some(Rc::new(move |s, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased focus callback.
    pub fn on_focus_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_focus = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    /// Fires when focus leaves the OTP group completely.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_blur = Some(Rc::new(move |s, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased blur callback.
    pub fn on_blur_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_blur = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    /// Builds the [`InputOtp`] element tree using unified `&UiCtx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = cx.scoped_key(&self.key);
        let host: Rc<dyn DesktopHost> = Rc::clone(cx.host());

        let effective_disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let effective_size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let effective_status = self.status.or_else(|| cx.field_status());
        let height = theme.size_height(effective_size);
        let field_w = Self::default_field_width(theme, effective_size);
        let gap = Self::default_gap(effective_size);
        let font = theme.font_tabular(theme.size_font(effective_size).size);
        let caret_h = (font.size + 4.0).min((height - 8.0).max(8.0));
        let dot_size = (font.size * 0.45).round().max(5.0);
        let group_label = self
            .aria_label
            .unwrap_or_else(|| locale.input_otp.group_label.clone());

        let length = self.length;
        let default_seed = self.default_value;
        let controlled = self.value;

        let state = store.get_or_insert_with(&scope, &self.key, || InputOtpState {
            initialized: controlled.is_some(),
            chars: parse_value(
                controlled
                    .as_deref()
                    .or(default_seed.as_deref())
                    .unwrap_or(""),
                length,
            ),
            focused_index: None,
            value_on_focus: String::new(),
        });

        let resolved_chars = if let Some(ref val) = controlled {
            let parsed = parse_value(val, length);
            if state.chars != parsed || !state.initialized {
                store.update_in_place_silent(&scope, &self.key, InputOtpState::default, |st| {
                    st.initialized = true;
                    st.chars = parsed.clone();
                });
            }
            parsed
        } else if state.chars.len() != length {
            let resized = normalize_chars(&state.chars, length);
            store.update_in_place_silent(&scope, &self.key, InputOtpState::default, |st| {
                st.initialized = true;
                st.chars = resized.clone();
                if st.focused_index.is_some_and(|idx| idx >= length) {
                    st.focused_index = Some(length - 1);
                }
            });
            resized
        } else {
            state.chars.clone()
        };

        let active_focused = if effective_disabled {
            if state.focused_index.is_some() {
                store.update_in_place_silent(&scope, &self.key, InputOtpState::default, |st| {
                    st.focused_index = None;
                });
            }
            None
        } else {
            state.focused_index.filter(|&idx| idx < length)
        };

        let motion_enabled = theme.motion;
        let mut_ctx = Rc::new(OtpMutationCtx {
            store: store.clone(),
            scope: scope.clone(),
            state_key: self.key.clone(),
            root_key: root_key.clone(),
            length,
            numeric_only: self.numeric_only,
            validator: self.validator,
            readonly: self.readonly,
            motion_enabled,
            on_update: self.on_update,
            on_finish: self.on_finish,
        });

        // Register a root paste observer that acts ONLY when this OTP instance holds focus.
        if !effective_disabled && !self.readonly {
            let paste_ctx = Rc::clone(&mut_ctx);
            cx.register_paste_handler(move |hs: HostState<'_>, data: &ClipboardData, tx: &mut Tx| {
                let Some(text) = data.text.as_deref() else {
                    return;
                };
                let focused_idx = paste_ctx
                    .store
                    .get::<InputOtpState>(&paste_ctx.scope, &paste_ctx.state_key)
                    .and_then(|st| st.focused_index);
                if let Some(idx) = focused_idx {
                    let _ = paste_ctx.apply_text_at(hs, idx, text, tx);
                }
            });
        }

        let text_color = if effective_disabled {
            theme.disabled_text_color
        } else {
            theme.components.input_text_color
        };
        let sep_color = if effective_disabled {
            theme.disabled_text_color
        } else {
            theme.text_color_regular
        };

        let mut container = row()
            .key(root_key.clone())
            .role("group")
            .label(group_label)
            .w_fit()
            .h(height)
            .gap(gap)
            .center_y();

        for index in 0..length {
            let cell_key = format!("{root_key}/cell-{index}");
            let ch = resolved_chars.get(index).copied().flatten();
            let cell_focused = active_focused == Some(index);
            let cell_label = locale.input_otp.format_default_label(index + 1);

            let content = match (ch, self.mask) {
                (Some(_), true) => self.parts.apply_part(
                    InputOtpPart::MaskDot,
                    el().key(format!("{cell_key}/mask-dot"))
                        .size(dot_size, dot_size)
                        .radius(dot_size * 0.5)
                        .shrink_by(0.0)
                        .fill(text_color),
                    theme,
                ),
                (Some(c), false) => text(c.to_string())
                    .key(format!("{cell_key}/char"))
                    .font(font)
                    .color(text_color),
                (None, _) if cell_focused && !self.readonly => self.parts.apply_part(
                    InputOtpPart::Caret,
                    el().key(format!("{cell_key}/caret"))
                        .w(1.5)
                        .h(caret_h)
                        .shrink_by(0.0)
                        .fill(theme.primary.base),
                    theme,
                ),
                (None, _) => el().key(format!("{cell_key}/empty")).size(0.0, 0.0),
            };

            let mut cell = el()
                .key(cell_key.clone())
                .role("textbox")
                .label(cell_label)
                .w(field_w)
                .h(height)
                .shrink_by(0.0)
                .center()
                .focusable(!effective_disabled)
                .keyboard_focus_only()
                .child(content);

            if !effective_disabled {
                let press_ctx = Rc::clone(&mut_ctx);
                let focus_ctx = Rc::clone(&mut_ctx);
                let key_ctx = Rc::clone(&mut_ctx);
                let host_k = Rc::clone(&host);
                let on_focus_cb = self.on_focus.clone();
                let on_blur_cb = self.on_blur.clone();
                let on_change_cb = self.on_change.clone();

                cell = cell
                    .focus_on_press()
                    .cursor(Cursor::Text)
                    .on_press(TxHandler::any(move |tx: &mut Tx| {
                        press_ctx.move_focus(index, tx);
                        if !motion_enabled {
                            tx.instant();
                            tx.color_motion(rune::Spring::NONE);
                        }
                    }))
                    .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                        let mut emit_focus = false;
                        let mut blur_change: Option<String> = None;
                        let mut emit_blur = false;

                        focus_ctx.store.update_in_place(
                            &focus_ctx.scope,
                            &focus_ctx.state_key,
                            InputOtpState::default,
                            |st| {
                                if focused {
                                    if st.focused_index.is_none() {
                                        st.value_on_focus =
                                            format_value(&st.chars, focus_ctx.length);
                                        emit_focus = true;
                                    }
                                    st.focused_index = Some(index);
                                } else if st.focused_index == Some(index) {
                                    st.focused_index = None;
                                    emit_blur = true;
                                    let now = format_value(&st.chars, focus_ctx.length);
                                    if now != st.value_on_focus {
                                        blur_change = Some(now);
                                    }
                                }
                            },
                        );

                        if !emit_focus && !emit_blur {
                            // Intra-group focus move already updated `focused_index`.
                            return;
                        }
                        if !motion_enabled {
                            tx.instant();
                            tx.color_motion(rune::Spring::NONE);
                        }
                        let mut hs = HostState::Access(s);
                        if emit_focus
                            && let Some(cb) = &on_focus_cb
                        {
                            cb(hs.reborrow(), tx);
                        }
                        if emit_blur {
                            if let Some(val) = blur_change.as_deref()
                                && let Some(cb) = &on_change_cb
                            {
                                cb(hs.reborrow(), val, tx);
                            }
                            if let Some(cb) = &on_blur_cb {
                                cb(hs, tx);
                            }
                        }
                    }))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        let is_paste_shortcut =
                            ev.is_command('v') || (ev.key == Key::Insert && ev.mods.shift);
                        if is_paste_shortcut {
                            if key_ctx.readonly {
                                return true;
                            }
                            let paste_ctx = Rc::clone(&key_ctx);
                            host_k.request_clipboard(
                                HostState::Access(s),
                                tx,
                                Box::new(move |hs, data, tx| {
                                    if let Some(text) = data.text.as_deref() {
                                        let _ = paste_ctx.apply_text_at(hs, index, text, tx);
                                    }
                                }),
                            );
                            return true;
                        }

                        match &ev.key {
                            Key::Left | Key::Up => {
                                let target = index.saturating_sub(1);
                                if target == index {
                                    tx.live_only();
                                } else {
                                    key_ctx.move_focus(target, tx);
                                }
                                true
                            }
                            Key::Right | Key::Down => {
                                let target = (index + 1).min(key_ctx.length.saturating_sub(1));
                                if target == index {
                                    tx.live_only();
                                } else {
                                    key_ctx.move_focus(target, tx);
                                }
                                true
                            }
                            Key::Home => {
                                if index == 0 {
                                    tx.live_only();
                                } else {
                                    key_ctx.move_focus(0, tx);
                                }
                                true
                            }
                            Key::End => {
                                let last = key_ctx.length.saturating_sub(1);
                                if index == last {
                                    tx.live_only();
                                } else {
                                    key_ctx.move_focus(last, tx);
                                }
                                true
                            }
                            Key::Backspace => {
                                key_ctx.clear_cell(HostState::Access(s), index, true, tx);
                                true
                            }
                            Key::Delete => {
                                key_ctx.clear_cell(HostState::Access(s), index, false, tx);
                                true
                            }
                            Key::Text(t) => {
                                if ev.is_command_chord() {
                                    return false;
                                }
                                key_ctx.apply_text_at(HostState::Access(s), index, t, tx)
                            }
                            _ => false,
                        }
                    }));
            }

            let styled_cell = FieldChrome::new(cell_key)
                .variant(self.input_type.to_variant())
                .size(effective_size)
                .status(effective_status)
                .disabled(effective_disabled)
                .focused(cell_focused)
                .track_focus_within(false)
                .apply(cell, cx);

            container = container.child(
                self.parts
                    .apply_part(InputOtpPart::Cell, styled_cell, theme),
            );

            if index + 1 < length
                && let Some(sep_str) = self.separator.as_ref().and_then(|s| s.resolve(index))
            {
                let sep_el = self.parts.apply_part(
                    InputOtpPart::Separator,
                    el().key(format!("{root_key}/sep-{index}"))
                        .shrink_by(0.0)
                        .center()
                        .child(text(sep_str).font(font).color(sep_color)),
                    theme,
                );
                container = container.child(sep_el);
            }
        }

        self.parts.apply_root(container, theme)
    }
}

fn parse_value(raw: &str, length: usize) -> Vec<Option<char>> {
    let mut out = vec![None; length];
    for (slot, ch) in out.iter_mut().zip(raw.chars()) {
        *slot = Some(ch);
    }
    out
}

fn normalize_chars(chars: &[Option<char>], length: usize) -> Vec<Option<char>> {
    let mut out = vec![None; length];
    for (dst, src) in out.iter_mut().zip(chars.iter().copied()) {
        *dst = src;
    }
    out
}

fn format_value(chars: &[Option<char>], length: usize) -> String {
    chars.iter().take(length).filter_map(|c| *c).collect()
}

fn get_first_index(chars: &[Option<char>], max_index: usize) -> usize {
    if chars.is_empty() {
        return 0;
    }
    let limit = max_index.min(chars.len() - 1);
    for (i, ch) in chars.iter().enumerate().take(limit + 1) {
        if ch.is_none() {
            return i;
        }
    }
    limit
}

fn is_char_allowed(
    ch: char,
    idx: usize,
    numeric_only: bool,
    validator: Option<&OtpValidatorFn>,
) -> bool {
    if numeric_only && !ch.is_ascii_digit() {
        return false;
    }
    validator.is_none_or(|f| f(ch, idx))
}

fn filter_paste_chars(
    raw: &str,
    start_index: usize,
    length: usize,
    numeric_only: bool,
    validator: Option<&OtpValidatorFn>,
) -> Vec<char> {
    let mut out = Vec::new();
    for ch in raw.chars() {
        if start_index + out.len() >= length {
            break;
        }
        if is_char_allowed(ch, start_index + out.len(), numeric_only, validator) {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::context::FieldScope;
    use ep_primitives::host::HeadlessHost;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col, el};

    use super::*;

    fn el_by_key<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
        rt.key(KeyEvent::from(key));
        rt.frame(0.016);
    }

    fn highlighted_cells<S: 'static>(
        rt: &Runtime<S>,
        root_key: &str,
        length: usize,
        accent: rune::Color,
    ) -> Vec<usize> {
        (0..length)
            .filter(|&i| el_by_key(rt, &format!("{root_key}/cell-{i}")).border_color == Some(accent))
            .collect()
    }

    #[test]
    fn highlights_only_genuinely_focused_cell_and_clears_on_blur() {
        struct State {
            store: WidgetStore,
            host: Rc<HeadlessHost>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), s.host.clone());
            let body = col()
                .padding(16.0)
                .gap(16.0)
                .child(InputOtp::new().key("otp").build(&ui_cx))
                .child(el().key("blur-target").size(80.0, 24.0).focusable(true));
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let store = WidgetStore::new();
        let host = Rc::new(HeadlessHost::new());
        let mut rt = Runtime::new(
            State {
                store: store.clone(),
                host,
            },
            view,
            (400.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        // Initially no cell is highlighted.
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), Vec::<usize>::new());

        // Clicking cell 2 highlights ONLY cell 2.
        click_key(&mut rt, "otp/cell-2");
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![2]);
        assert_eq!(
            el_by_key(&rt, "otp/cell-0").border_color,
            Some(theme.components.input_border_color)
        );
        assert_eq!(
            el_by_key(&rt, "otp/cell-5").border_color,
            Some(theme.components.input_border_color)
        );

        // Moving left highlights ONLY cell 1.
        press_key(&mut rt, Key::Left);
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![1]);

        // Moving right highlights ONLY cell 2.
        press_key(&mut rt, Key::Right);
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![2]);

        // Home / End jump to edges.
        press_key(&mut rt, Key::End);
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![5]);
        press_key(&mut rt, Key::Home);
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![0]);

        // Blurring clears highlight across all cells.
        click_key(&mut rt, "blur-target");
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), Vec::<usize>::new());
    }

    #[test]
    fn typing_backspace_delete_finish_and_blur_change_events() {
        struct State {
            store: WidgetStore,
            host: Rc<HeadlessHost>,
            updates: Vec<String>,
            changes: Vec<String>,
            finishes: Vec<String>,
            focus_count: usize,
            blur_count: usize,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), s.host.clone());
            let body = col()
                .padding(16.0)
                .gap(16.0)
                .child(
                    InputOtp::new()
                        .key("otp")
                        .length(4)
                        .numeric_only(true)
                        .on_update(|st: &mut State, v| st.updates.push(v.to_owned()))
                        .on_change(|st: &mut State, v| st.changes.push(v.to_owned()))
                        .on_finish(|st: &mut State, v| st.finishes.push(v.to_owned()))
                        .on_focus(|st: &mut State| st.focus_count += 1)
                        .on_blur(|st: &mut State| st.blur_count += 1)
                        .build(&ui_cx),
                )
                .child(el().key("outside").size(60.0, 24.0).focusable(true));
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let store = WidgetStore::new();
        let host = Rc::new(HeadlessHost::new());
        let mut rt = Runtime::new(
            State {
                store: store.clone(),
                host,
                updates: Vec::new(),
                changes: Vec::new(),
                finishes: Vec::new(),
                focus_count: 0,
                blur_count: 0,
            },
            view,
            (400.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        click_key(&mut rt, "otp/cell-0");
        assert_eq!(rt.state.focus_count, 1);

        // Non-digit rejected by numeric_only.
        press_key(&mut rt, Key::Text("a".into()));
        assert!(rt.state.updates.is_empty());
        assert_eq!(highlighted_cells(&rt, "otp", 4, theme.primary.base), vec![0]);

        // Enter digits 1, 2, 3, 4.
        for ch in ["1", "2", "3", "4"] {
            press_key(&mut rt, Key::Text(ch.into()));
        }
        assert_eq!(rt.state.updates, vec!["1", "12", "123", "1234"]);
        assert_eq!(rt.state.finishes, vec!["1234"]);
        assert_eq!(rt.state.focus_count, 1);
        assert_eq!(rt.state.blur_count, 0);
        assert_eq!(highlighted_cells(&rt, "otp", 4, theme.primary.base), vec![3]);

        // Backspace clears cell 3 and moves focus to cell 2.
        press_key(&mut rt, Key::Backspace);
        assert_eq!(rt.state.updates.last().map(String::as_str), Some("123"));
        assert_eq!(highlighted_cells(&rt, "otp", 4, theme.primary.base), vec![2]);

        // Delete clears cell 2 and keeps focus on cell 2.
        press_key(&mut rt, Key::Delete);
        assert_eq!(rt.state.updates.last().map(String::as_str), Some("12"));
        assert_eq!(highlighted_cells(&rt, "otp", 4, theme.primary.base), vec![2]);

        // Blur emits on_blur and on_change once.
        click_key(&mut rt, "outside");
        assert_eq!(rt.state.blur_count, 1);
        assert_eq!(rt.state.changes, vec!["12"]);
        assert_eq!(highlighted_cells(&rt, "otp", 4, theme.primary.base), Vec::<usize>::new());
    }

    #[test]
    fn paste_distributes_via_clipboard_and_multichar_input_with_first_empty_slot() {
        struct State {
            store: WidgetStore,
            host: Rc<HeadlessHost>,
            finishes: Vec<String>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), s.host.clone());
            let body = InputOtp::new()
                .key("otp")
                .length(6)
                .default_value("9")
                .numeric_only(true)
                .on_finish(|st: &mut State, v| st.finishes.push(v.to_owned()))
                .build(&ui_cx);
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let store = WidgetStore::new();
        let host = Rc::new(HeadlessHost::new());
        let mut rt = Runtime::new(
            State {
                store: store.clone(),
                host: host.clone(),
                finishes: Vec::new(),
            },
            view,
            (400.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        // Clicking cell 3 while cell 1 is empty pastes starting from first empty cell (1).
        click_key(&mut rt, "otp/cell-3");
        host.set_clipboard_text("1a2b34567");
        rt.key(KeyEvent {
            key: Key::Command('v'),
            mods: Mods {
                cmd: true,
                ctrl: true,
                ..Mods::default()
            },
        });
        rt.frame(0.016);

        let ui_cx = UiCtx::new(theme.clone(), ElLocale::en_us(), store.clone(), host.clone());
        assert_eq!(InputOtp::read_value(&ui_cx, "otp"), "912345");
        assert_eq!(rt.state.finishes, vec!["912345"]);
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![5]);

        // Multi-char Key::Text overwrites from cell 0 after Home.
        press_key(&mut rt, Key::Home);
        press_key(&mut rt, Key::Text("88x".into()));
        assert_eq!(InputOtp::read_value(&ui_cx, "otp"), "882345");
        assert_eq!(highlighted_cells(&rt, "otp", 6, theme.primary.base), vec![2]);
    }

    #[test]
    fn mask_hides_characters_and_renders_dots() {
        struct State {
            store: WidgetStore,
            host: Rc<HeadlessHost>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), s.host.clone());
            ElApp::new(
                InputOtp::new()
                    .key("otp-mask")
                    .default_value("123")
                    .mask(true)
                    .build(&ui_cx),
            )
            .build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                host: Rc::new(HeadlessHost::new()),
            },
            view,
            (400.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        let els = rt.elements();
        for idx in 0..3 {
            assert!(
                els.iter()
                    .any(|e| e.key.as_deref() == Some(&format!("otp-mask/cell-{idx}/mask-dot"))),
                "expected mask dot in cell {idx}"
            );
            assert!(
                !els.iter()
                    .any(|e| e.key.as_deref() == Some(&format!("otp-mask/cell-{idx}/char"))),
                "masked cell {idx} must not render plain text char"
            );
        }
        assert!(
            !els.iter()
                .any(|e| matches!(e.text.as_deref(), Some("1") | Some("2") | Some("3")))
        );
    }

    #[test]
    fn disabled_readonly_separator_sizes_and_controlled_value() {
        struct State {
            store: WidgetStore,
            host: Rc<HeadlessHost>,
            controlled_updates: Vec<String>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), s.host.clone());
            let scoped_dis = ui_cx.with_field_context(FieldScope {
                disabled: true,
                ..FieldScope::default()
            });
            let body = col()
                .padding(16.0)
                .gap(12.0)
                .child(
                    InputOtp::new()
                        .key("otp-lg")
                        .size(ComponentSize::Large)
                        .separator("-")
                        .build(&ui_cx),
                )
                .child(
                    InputOtp::new()
                        .key("otp-sm")
                        .size(ComponentSize::Small)
                        .input_type(InputOtpType::Filled)
                        .separator_fn(|i| if i == 2 { Some("•".into()) } else { None })
                        .build(&ui_cx),
                )
                .child(
                    InputOtp::new()
                        .key("otp-ro")
                        .default_value("456")
                        .input_type(InputOtpType::Underlined)
                        .readonly(true)
                        .build(&ui_cx),
                )
                .child(
                    InputOtp::new()
                        .key("otp-dis")
                        .default_value("123")
                        .build(&scoped_dis),
                )
                .child(
                    InputOtp::new()
                        .key("otp-ctrl")
                        .value("99")
                        .on_update(|st: &mut State, v| st.controlled_updates.push(v.to_owned()))
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let store = WidgetStore::new();
        let host = Rc::new(HeadlessHost::new());
        let mut rt = Runtime::new(
            State {
                store: store.clone(),
                host: host.clone(),
                controlled_updates: Vec::new(),
            },
            view,
            (500.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        // Sizes match official var.scss (height, width = height - 4).
        let lg_cell = el_by_key(&rt, "otp-lg/cell-0");
        assert!((lg_cell.rect[3] - 40.0).abs() < 0.5);
        assert!((lg_cell.rect[2] - 36.0).abs() < 0.5);
        let sm_cell = el_by_key(&rt, "otp-sm/cell-0");
        assert!((sm_cell.rect[3] - 24.0).abs() < 0.5);
        assert!((sm_cell.rect[2] - 20.0).abs() < 0.5);

        // Uniform and dynamic separators mount only where requested.
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("otp-lg/sep-0")));
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("otp-sm/sep-2")));
        assert!(!rt.elements().iter().any(|e| e.key.as_deref() == Some("otp-sm/sep-0")));

        // Readonly allows focus + arrow navigation but ignores edits.
        click_key(&mut rt, "otp-ro/cell-0");
        assert_eq!(highlighted_cells(&rt, "otp-ro", 6, theme.primary.base), vec![0]);
        press_key(&mut rt, Key::Right);
        assert_eq!(highlighted_cells(&rt, "otp-ro", 6, theme.primary.base), vec![1]);
        press_key(&mut rt, Key::Text("9".into()));
        press_key(&mut rt, Key::Backspace);
        let ui_cx = UiCtx::new(theme.clone(), ElLocale::en_us(), store.clone(), host.clone());
        assert_eq!(InputOtp::read_value(&ui_cx, "otp-ro"), "456");

        // Disabled via FieldScope ignores click focus.
        click_key(&mut rt, "otp-dis/cell-0");
        assert_eq!(highlighted_cells(&rt, "otp-dis", 6, theme.primary.base), Vec::<usize>::new());

        // Controlled value remains authoritative while emitting on_update.
        click_key(&mut rt, "otp-ctrl/cell-2");
        press_key(&mut rt, Key::Text("7".into()));
        assert_eq!(rt.state.controlled_updates, vec!["997"]);
        assert_eq!(InputOtp::read_value(&ui_cx, "otp-ctrl"), "99");
    }
}
