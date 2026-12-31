//! Element Plus `2.14.10` `Input` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/input/` and
//! `.ref/element-plus/packages/theme-chalk/src/input.scss`.
//!
//! Built strictly on [`ep_primitives::primitives`]:
//! - [`FieldChrome`] for 4-variant field chrome, validation tinting, and `WidgetStore` focus tracking
//! - [`FieldClearButton`] for official `CIRCLE_CLOSE_FILLED` (or custom) clear controls with
//!   `preserve_focus_on_press(true)` and `EditLens` direct clearing
//! - [`PartModifiers<InputPart>`] for zero-overhead root and semantic sub-part customization
//! - [`TextEditPool`] + [`WidgetStore`] for uncontrolled state and native IME support

use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, Cursor, EditLens, El, InputBudget, Key, KeyEvent, KeyHandler,
    StateAccess, TextEdit, Tx, TxHandler, auto_grow, col, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{HIDE, VIEW};
use ep_primitives::icons::ElIcon;
use ep_primitives::ime::{mirror_slot_edit, mirror_slot_text, write_slot_text};
use ep_primitives::primitives::{
    FieldChrome, FieldClearButton, IconSource, PartModifiers, Slot,
};
use ep_tokens::locale::is_zh_cn_tag;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, ValidateStatus, Variant};

/// Input control type matching Element Plus `InputProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputType {
    #[default]
    Text,
    Password,
    Textarea,
    Number,
    Email,
    Search,
    Tel,
    Url,
}

/// Adaptive textarea sizing mode matching Element Plus `InputProps['autosize']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputAutoSize {
    /// Grows automatically from 1 row up to a scrollable ceiling.
    Auto,
    /// Grows automatically between `min_rows` and optional `max_rows`.
    Rows {
        min_rows: usize,
        max_rows: Option<usize>,
    },
}

/// Word-limit counter placement matching Element Plus `word-limit-position`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WordLimitPosition {
    #[default]
    Inside,
    Outside,
}

/// Semantic sub-parts of [`Input`] customizable via [`PartModifiers<InputPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputPart {
    Root,
    Wrapper,
    Inner,
    Prefix,
    Suffix,
    Clear,
    Password,
    Count,
    Prepend,
    Append,
}

/// State-erased value callback invoked for `on_input` and `on_change`.
pub type InputValueFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Pure formatter or parser function (`value -> formatted` / `formatted -> raw`).
pub type InputFormatFn = Rc<dyn Fn(&str) -> String>;
/// Custom grapheme counter function (`value -> count`).
pub type InputCountFn = Rc<dyn Fn(&str) -> usize>;
/// Custom password visibility icon renderer (`(visible, cx) -> El`).
pub type PasswordIconFn = Rc<dyn Fn(bool, &UiCtx) -> El>;

/// Private `WidgetStore` wrapper for pointer hover state used by `clearable`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InputHoverState(bool);

/// Private `WidgetStore` wrapper for password visibility toggle state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct InputPasswordVisibleState(bool);

/// Private `WidgetStore` fallback text buffer when no `TextEditPool` is attached.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct InputStoreTextState {
    initialized: bool,
    value: String,
}

#[derive(Clone, Copy)]
enum ResolvedMode {
    ControlledEdit,
    ControlledValue,
    PooledUncontrolled,
    StoreUncontrolled,
}

/// Element Plus `2.14.10` `Input` builder (`<el-input>`).
pub struct Input {
    key: String,
    input_type: InputType,
    size: Option<ComponentSize>,
    variant: Variant,
    width: Option<f32>,
    max_width: Option<f32>,
    placeholder: Option<String>,
    aria_label: Option<String>,
    disabled: Option<bool>,
    readonly: bool,
    clearable: bool,
    clear_icon: Option<IconSource>,
    show_password: bool,
    password_icon_fn: Option<PasswordIconFn>,
    show_word_limit: bool,
    word_limit_position: WordLimitPosition,
    maxlength: Option<usize>,
    count_graphemes: Option<InputCountFn>,
    rows: usize,
    autosize: Option<InputAutoSize>,
    prefix_icon: Option<IconSource>,
    suffix_icon: Option<IconSource>,
    prefix: Option<Slot>,
    suffix: Option<Slot>,
    prepend: Option<Slot>,
    append: Option<Slot>,
    prepend_bg: Option<Color>,
    append_bg: Option<Color>,
    prepend_px: Option<f32>,
    append_px: Option<f32>,
    validate_status: Option<ValidateStatus>,
    default_value: Option<String>,
    controlled_value: Option<String>,
    controlled_edit: Option<(TextEdit, EditLens)>,
    formatter: Option<InputFormatFn>,
    parser: Option<InputFormatFn>,
    on_input: Option<InputValueFn>,
    on_change: Option<InputValueFn>,
    on_clear: Option<TxHandler>,
    on_submit: Option<TxHandler>,
    on_focus: Option<TxHandler>,
    on_blur: Option<TxHandler>,
    parts: PartModifiers<InputPart>,
}

impl Input {
    /// Creates an Element Plus `Input` keyed at `key` (used for `WidgetStore` and `TextEditPool`).
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            input_type: InputType::Text,
            size: None,
            variant: Variant::Outlined,
            width: None,
            max_width: None,
            placeholder: None,
            aria_label: None,
            disabled: None,
            readonly: false,
            clearable: false,
            clear_icon: None,
            show_password: false,
            password_icon_fn: None,
            show_word_limit: false,
            word_limit_position: WordLimitPosition::Inside,
            maxlength: None,
            count_graphemes: None,
            rows: 2,
            autosize: None,
            prefix_icon: None,
            suffix_icon: None,
            prefix: None,
            suffix: None,
            prepend: None,
            append: None,
            prepend_bg: None,
            append_bg: None,
            prepend_px: None,
            append_px: None,
            validate_status: None,
            default_value: None,
            controlled_value: None,
            controlled_edit: None,
            formatter: None,
            parser: None,
            on_input: None,
            on_change: None,
            on_clear: None,
            on_submit: None,
            on_focus: None,
            on_blur: None,
            parts: PartModifiers::new(),
        }
    }

    /// Replaces the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets the input type (`Text`, `Password`, `Textarea`, etc.).
    pub fn input_type(mut self, ty: InputType) -> Self {
        self.input_type = ty;
        self
    }

    /// Shorthand for [`InputType::Password`].
    pub fn password(mut self) -> Self {
        self.input_type = InputType::Password;
        self
    }

    /// Shorthand for [`InputType::Textarea`].
    pub fn textarea(mut self) -> Self {
        self.input_type = InputType::Textarea;
        self
    }

    /// Overrides the control size (inherits enclosing `FieldScope` when omitted).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the `FieldChrome` surface variant (default [`Variant::Outlined`]).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets a fixed width in logical points (defaults to `w_full()`).
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w.max(0.0));
        self
    }

    /// Sets a maximum width in logical points.
    pub fn max_width(mut self, w: f32) -> Self {
        self.max_width = Some(w.max(0.0));
        self
    }

    /// Sets the placeholder copy (resolved lazily from `cx.locale()` when omitted).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Optionally overrides the placeholder copy (`None` falls back lazily to `cx.locale()`).
    pub fn placeholder_opt(mut self, placeholder: Option<String>) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Sets an explicit accessible label (`aria-label`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Disables or enables the input (inherits enclosing `FieldScope::disabled` monotonically).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Marks the input read-only (hides clear button and word counter per Element Plus).
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Shows a clear button via [`FieldClearButton`] when non-empty and hovered or focused.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Overrides the clear button glyph (defaults to official `CIRCLE_CLOSE_FILLED`).
    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = Some(icon.into());
        self
    }

    /// Shows a toggleable password visibility icon (without `preserve_focus_on_press`).
    pub fn show_password(mut self, show: bool) -> Self {
        self.show_password = show;
        self
    }

    /// Customizes the password visibility icon slot (`(visible, cx) -> El`).
    pub fn password_icon_renderer(mut self, f: impl Fn(bool, &UiCtx) -> El + 'static) -> Self {
        self.password_icon_fn = Some(Rc::new(f));
        self
    }

    /// Shows the `count / max` word-limit counter when `maxlength` is set.
    pub fn show_word_limit(mut self, show: bool) -> Self {
        self.show_word_limit = show;
        self
    }

    /// Sets word-limit counter placement (`Inside` or `Outside`).
    pub fn word_limit_position(mut self, pos: WordLimitPosition) -> Self {
        self.word_limit_position = pos;
        self
    }

    /// Sets the maximum length for word limiting and input budget enforcement.
    pub fn maxlength(mut self, max: usize) -> Self {
        self.maxlength = Some(max);
        self
    }

    /// Supplies a custom grapheme length counter (disables native `max_len` budget just like
    /// Element Plus `countGraphemes`).
    pub fn count_graphemes(mut self, f: impl Fn(&str) -> usize + 'static) -> Self {
        self.count_graphemes = Some(Rc::new(f));
        self
    }

    /// Sets visible row count for [`InputType::Textarea`] (default `2`).
    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows.max(1);
        self
    }

    /// Enables or disables automatic textarea height growth (`autosize`).
    pub fn autosize(mut self, enabled: bool) -> Self {
        self.autosize = enabled.then_some(InputAutoSize::Auto);
        self
    }

    /// Enables bounded automatic textarea height growth (`{ minRows, maxRows }`).
    pub fn autosize_range(mut self, min_rows: usize, max_rows: usize) -> Self {
        let min = min_rows.max(1);
        self.autosize = Some(InputAutoSize::Rows {
            min_rows: min,
            max_rows: Some(max_rows.max(min)),
        });
        self
    }

    /// Sets an explicit [`InputAutoSize`] specification.
    pub fn autosize_spec(mut self, spec: InputAutoSize) -> Self {
        self.autosize = Some(spec);
        self
    }

    /// Sets a leading icon inside the input wrapper.
    pub fn prefix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prefix_icon = Some(icon.into());
        self
    }

    /// Sets a trailing icon inside the input wrapper.
    pub fn suffix_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.suffix_icon = Some(icon.into());
        self
    }

    /// Sets custom leading slot content wrapped in an inheriting `.color(...)` container.
    pub fn prefix(mut self, slot: impl Into<Slot>) -> Self {
        self.prefix = Some(slot.into());
        self
    }

    /// Sets custom trailing slot content wrapped in an inheriting `.color(...)` container.
    pub fn suffix(mut self, slot: impl Into<Slot>) -> Self {
        self.suffix = Some(slot.into());
        self
    }

    /// Sets a compound leading prepend slot (`el-input-group__prepend`).
    pub fn prepend(mut self, slot: impl Into<Slot>) -> Self {
        self.prepend = Some(slot.into());
        self
    }

    /// Sets a compound trailing append slot (`el-input-group__append`).
    pub fn append(mut self, slot: impl Into<Slot>) -> Self {
        self.append = Some(slot.into());
        self
    }

    /// Overrides the background fill of the `prepend` slot container.
    pub fn prepend_bg(mut self, color: Color) -> Self {
        self.prepend_bg = Some(color);
        self
    }

    /// Overrides the background fill of the `append` slot container.
    pub fn append_bg(mut self, color: Color) -> Self {
        self.append_bg = Some(color);
        self
    }

    /// Overrides horizontal padding inside the `prepend` slot container (default `20.0`).
    pub fn prepend_padding_x(mut self, px: f32) -> Self {
        self.prepend_px = Some(px.max(0.0));
        self
    }

    /// Overrides horizontal padding inside the `append` slot container (default `20.0`).
    pub fn append_padding_x(mut self, px: f32) -> Self {
        self.append_px = Some(px.max(0.0));
        self
    }

    /// Sets an explicit validation status (overrides `cx.field_status()`).
    pub fn validate_status(mut self, status: ValidateStatus) -> Self {
        self.validate_status = Some(status);
        self
    }

    /// Sets an optional validation status (`None` inherits `cx.field_status()`).
    pub fn validate_status_opt(mut self, status: Option<ValidateStatus>) -> Self {
        self.validate_status = status;
        self
    }

    /// Seeds the initial text for uncontrolled mode (`TextEditPool` / `WidgetStore`).
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Binds a controlled string value (pair with `on_input` / `on_change`).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.controlled_value = Some(value.into());
        self
    }

    /// Binds a controlled [`TextEdit`] snapshot paired with a state-erased [`EditLens`].
    pub fn edit(mut self, edit: &TextEdit, lens: EditLens) -> Self {
        self.controlled_edit = Some((edit.clone(), lens));
        self
    }

    /// Typed convenience wrapper around [`Self::edit`].
    pub fn model<S: 'static>(
        self,
        edit: &TextEdit,
        lens: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.edit(edit, EditLens::new(lens))
    }

    /// Formats the displayed value (pair with [`Self::parser`]).
    pub fn formatter(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    /// Parses formatted input back into the raw value (pair with [`Self::formatter`]).
    pub fn parser(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.parser = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback invoked on every text edit.
    pub fn on_input<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_input = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// Registers a state-erased callback invoked on every text edit.
    pub fn on_input_handler(mut self, f: InputValueFn) -> Self {
        self.on_input = Some(f);
        self
    }

    /// Registers a typed callback invoked when value commits (blur, clear, or submit).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// Registers a state-erased callback invoked when value commits.
    pub fn on_change_handler(mut self, f: InputValueFn) -> Self {
        self.on_change = Some(f);
        self
    }

    /// Registers a typed callback invoked when the clear button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a state-erased clear callback.
    pub fn on_clear_handler(mut self, handler: TxHandler) -> Self {
        self.on_clear = Some(handler);
        self
    }

    /// Registers a typed submit handler (`Return` in single-line, `Ctrl/Cmd+Return` in textarea).
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_submit = Some(TxHandler::new(f));
        self
    }

    /// Registers a state-erased submit handler.
    pub fn on_submit_handler(mut self, handler: TxHandler) -> Self {
        self.on_submit = Some(handler);
        self
    }

    /// Registers a typed handler invoked when focus enters the input.
    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_focus = Some(TxHandler::new(f));
        self
    }

    /// Registers a state-erased focus handler.
    pub fn on_focus_handler(mut self, handler: TxHandler) -> Self {
        self.on_focus = Some(handler);
        self
    }

    /// Registers a typed handler invoked when focus leaves the input.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_blur = Some(TxHandler::new(f));
        self
    }

    /// Registers a state-erased blur handler.
    pub fn on_blur_handler(mut self, handler: TxHandler) -> Self {
        self.on_blur = Some(handler);
        self
    }

    /// Registers a semantic sub-part element modifier.
    pub fn part(mut self, part: InputPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Registers a root element modifier.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Merges an existing [`PartModifiers<InputPart>`] bundle.
    pub fn parts(mut self, parts: PartModifiers<InputPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Builds the `Input` element using the unified `&UiCtx` build protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let is_zh = is_zh_cn_tag(cx.locale().lang_tag());
        let key = self.key.clone();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let eff_size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let eff_disabled = self.disabled.unwrap_or(false) || cx.field_disabled();
        let base_status = self.validate_status.or_else(|| cx.field_status());
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| if is_zh { "请输入" } else { "Please input" }.to_owned());
        let aria_label = self
            .aria_label
            .clone()
            .unwrap_or_else(|| placeholder.clone());

        let seed_str = self.default_value.clone().unwrap_or_default();
        let (mode, active_edit, active_lens, current_text) =
            if let Some((edit, lens)) = self.controlled_edit.clone() {
                let txt = edit.text.clone();
                (ResolvedMode::ControlledEdit, Some(edit), Some(lens), txt)
            } else if let Some(val) = self.controlled_value.clone() {
                (ResolvedMode::ControlledValue, None, None, val)
            } else if cx.has_text_edit_pool() {
                let seed_edit = TextEdit::new(seed_str.clone());
                let pooled_edit = cx.resolve_pooled_text_edit(&key, &seed_edit);
                let pooled_lens = cx.pooled_text_edit_lens(&key, seed_edit);
                let txt = pooled_edit.text.clone();
                (
                    ResolvedMode::PooledUncontrolled,
                    Some(pooled_edit),
                    pooled_lens,
                    txt,
                )
            } else {
                let st = store.get_or_insert_with(&scope, &key, || InputStoreTextState {
                    initialized: true,
                    value: seed_str.clone(),
                });
                let txt = if st.initialized { st.value } else { seed_str };
                (ResolvedMode::StoreUncontrolled, None, None, txt)
            };

        let is_focused = if eff_disabled {
            false
        } else {
            FieldChrome::is_focused(cx, &key)
        };
        let is_hovering = if self.clearable && !eff_disabled && !self.readonly {
            store
                .get::<InputHoverState>(&scope, &key)
                .is_some_and(|st| st.0)
        } else {
            false
        };
        let pwd_visible = if self.input_type == InputType::Password && self.show_password {
            store
                .get::<InputPasswordVisibleState>(&scope, &key)
                .is_some_and(|st| st.0)
        } else {
            false
        };

        let render_clear = self.clearable && !eff_disabled && !self.readonly;
        let show_clear = render_clear && !current_text.is_empty() && (is_focused || is_hovering);

        let render_password =
            self.input_type == InputType::Password && self.show_password && !eff_disabled;
        let show_pwd_visible = render_password && !current_text.is_empty();

        let show_word_limit = self.show_word_limit
            && self.maxlength.is_some()
            && matches!(self.input_type, InputType::Text | InputType::Textarea)
            && !eff_disabled
            && !self.readonly
            && !self.show_password;

        let text_len = match &self.count_graphemes {
            Some(counter) => counter(&current_text),
            None => current_text.chars().count(),
        };
        let is_exceed =
            show_word_limit && self.maxlength.is_some_and(|max| text_len > max);
        let eff_status = if is_exceed {
            Some(ValidateStatus::Error)
        } else {
            base_status
        };

        let field_ctx = FieldBuildCtx {
            key: &key,
            mode,
            active_edit: active_edit.as_ref(),
            active_lens: active_lens.as_ref(),
            current_text: &current_text,
            placeholder: &placeholder,
            aria_label: &aria_label,
            eff_size,
            eff_disabled,
            eff_status,
            pwd_visible,
            render_clear,
            show_clear,
            render_password,
            show_pwd_visible,
            show_word_limit,
            text_len,
            is_exceed,
            is_zh,
            store: &store,
            scope: &scope,
        };

        let core_el = if self.input_type == InputType::Textarea {
            self.build_textarea(&field_ctx, cx)
        } else {
            self.build_single_line(&field_ctx, cx)
        };

        let with_outside_count = if show_word_limit
            && self.word_limit_position == WordLimitPosition::Outside
        {
            let count_el = self.build_word_count(&field_ctx, cx, true);
            col()
                .key(format!("{key}/root"))
                .w_full()
                .min_w(0.0)
                .child(core_el)
                .child(row().w_full().justify_end().pt(2.0).child(count_el))
        } else {
            core_el
        };

        let mut root = with_outside_count;
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        if let Some(mw) = self.max_width {
            root = root.max_w(mw);
        }

        let root = if self.clearable && !eff_disabled && !self.readonly {
            attach_hover_tracking(root, &store, &scope, &key, !current_text.is_empty())
        } else {
            root
        };

        self.parts.apply_root(root, theme)
    }

    fn build_single_line(&self, fc: &FieldBuildCtx<'_>, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let h = theme.size_height(fc.eff_size);
        let radius = FieldChrome::default_radius(theme, self.variant, fc.eff_size);
        let pad_x = FieldChrome::default_pad_x(fc.eff_size);
        let affix_color = FieldChrome::affix_color(theme, fc.eff_status, fc.eff_disabled);
        let text_color = FieldChrome::text_color(theme, self.variant, fc.eff_status, fc.eff_disabled);
        let font = match fc.eff_size {
            ComponentSize::Large => theme.font_base(),
            ComponentSize::Default => theme.font_base(),
            ComponentSize::Small => theme.font_extra_small(),
        };

        let inner = self.build_inner_text_input(fc, font, h, text_color, true, cx);
        let inner = self.parts.apply_part(InputPart::Inner, inner, theme);

        let has_prefix = self.prefix.is_some() || self.prefix_icon.is_some();
        let has_suffix = self.suffix.is_some()
            || self.suffix_icon.is_some()
            || fc.show_clear
            || fc.render_password
            || (fc.show_word_limit && self.word_limit_position == WordLimitPosition::Inside);

        let mut content_row = row()
            .key(format!("{}/box", fc.key))
            .h(h)
            .px(pad_x)
            .gap(8.0)
            .center_y()
            .min_w(0.0);

        if has_prefix {
            let mut pre = row()
                .key(format!("{}/prefix", fc.key))
                .center_y()
                .gap(6.0)
                .shrink_by(0.0)
                .color(affix_color);
            if let Some(slot) = &self.prefix {
                pre = pre.child(slot.render_styled(cx, font, affix_color));
            }
            if let Some(icon) = &self.prefix_icon {
                pre = pre.child(ElIcon::new(icon.clone()).size(14.0).color(affix_color).build(cx));
            }
            let pre = self.parts.apply_part(InputPart::Prefix, pre, theme);
            content_row = content_row.child(pre);
        }

        content_row = content_row.child(inner.grow(1.0).min_w(0.0));

        if has_suffix {
            let mut suf = row()
                .key(format!("{}/suffix", fc.key))
                .center_y()
                .gap(6.0)
                .shrink_by(0.0)
                .color(affix_color);
            if fc.show_clear {
                let clear_btn = self.build_clear_button(fc, cx);
                suf = suf.child(self.parts.apply_part(InputPart::Clear, clear_btn, theme));
            }
            if let Some(slot) = &self.suffix {
                suf = suf.child(slot.render_styled(cx, font, affix_color));
            }
            if let Some(icon) = &self.suffix_icon {
                suf = suf.child(ElIcon::new(icon.clone()).size(14.0).color(affix_color).build(cx));
            }
            if fc.render_password {
                let pwd_btn = self.build_password_toggle(fc, affix_color, cx);
                suf = suf.child(self.parts.apply_part(InputPart::Password, pwd_btn, theme));
            }
            if fc.show_word_limit && self.word_limit_position == WordLimitPosition::Inside {
                let count_el = self.build_word_count(fc, cx, false);
                suf = suf.child(count_el);
            }
            let suf = self.parts.apply_part(InputPart::Suffix, suf, theme);
            content_row = content_row.child(suf);
        }

        let has_prepend = self.prepend.is_some();
        let has_append = self.append.is_some();
        let inner_corners = match (has_prepend, has_append) {
            (false, false) => [radius; 4],
            (true, false) => [0.0, radius, radius, 0.0],
            (false, true) => [radius, 0.0, 0.0, radius],
            (true, true) => [0.0, 0.0, 0.0, 0.0],
        };

        let mut wrapper = FieldChrome::new(fc.key)
            .variant(self.variant)
            .size(fc.eff_size)
            .status(fc.eff_status)
            .disabled(fc.eff_disabled)
            .corners(inner_corners)
            .apply(content_row, cx);

        wrapper = self.attach_focus_callbacks(wrapper, fc);
        let wrapper = self.parts.apply_part(InputPart::Wrapper, wrapper, theme);

        if !has_prepend && !has_append {
            return wrapper.w_full();
        }

        let border_c = if fc.eff_disabled {
            theme.disabled_border_color
        } else {
            theme.components.input_border_color
        };
        let mut group = row().key(format!("{}/group", fc.key)).w_full().min_w(0.0).h(h);

        if let Some(prepend) = &self.prepend {
            let bg = self.prepend_bg.unwrap_or(theme.fill_color_light);
            let px = self.prepend_px.unwrap_or(20.0);
            let pre_el = build_compound_slot(
                &format!("{}/prepend", fc.key),
                prepend,
                h,
                px,
                bg,
                border_c,
                [radius, 0.0, 0.0, radius],
                [1.0, 0.0, 1.0, 1.0],
                font,
                cx,
            );
            group = group.child(self.parts.apply_part(InputPart::Prepend, pre_el, theme));
        }

        group = group.child(wrapper.grow(1.0).min_w(0.0));

        if let Some(append) = &self.append {
            let bg = self.append_bg.unwrap_or(theme.fill_color_light);
            let px = self.append_px.unwrap_or(20.0);
            let app_el = build_compound_slot(
                &format!("{}/append", fc.key),
                append,
                h,
                px,
                bg,
                border_c,
                [0.0, radius, radius, 0.0],
                [1.0, 1.0, 1.0, 0.0],
                font,
                cx,
            );
            group = group.child(self.parts.apply_part(InputPart::Append, app_el, theme));
        }

        group
    }

    fn build_textarea(&self, fc: &FieldBuildCtx<'_>, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let radius = FieldChrome::default_radius(theme, self.variant, fc.eff_size);
        let pad_x = FieldChrome::default_pad_x(fc.eff_size);
        let text_color = FieldChrome::text_color(theme, self.variant, fc.eff_status, fc.eff_disabled);
        let lh = (theme.font_size_base * 1.5).round();
        let font = theme.font_base().lh(lh);
        let inner_count = fc.show_word_limit && self.word_limit_position == WordLimitPosition::Inside;
        let pad_r = if fc.render_clear { pad_x + 18.0 } else { pad_x };
        let pad_b = if inner_count { 4.0 } else { 5.0 };

        let inner = self.build_inner_text_input(fc, font, lh, text_color, false, cx);
        let inner = self.parts.apply_part(InputPart::Inner, inner, theme);

        let body_el = match self.autosize {
            Some(InputAutoSize::Auto) => auto_grow(inner.w_full().min_w(0.0), 1, 16),
            Some(InputAutoSize::Rows { min_rows, max_rows }) => {
                let min = min_rows.max(1);
                let max = max_rows.unwrap_or(16).max(min);
                auto_grow(inner.w_full().min_w(0.0), min, max)
            }
            None => inner
                .w_full()
                .min_w(0.0)
                .min_h(self.rows as f32 * lh),
        };

        let mut box_el = col()
            .key(format!("{}/box", fc.key))
            .w_full()
            .min_w(0.0)
            .pt(5.0)
            .pb(pad_b)
            .pl(pad_x)
            .pr(pad_r)
            .radius(radius)
            .child(body_el);

        if fc.show_clear {
            let clear_btn = self.build_clear_button(fc, cx);
            let clear_btn = self.parts.apply_part(InputPart::Clear, clear_btn, theme);
            box_el = box_el.child(clear_btn.pin(None, Some(6.0), Some(10.0), None));
        }

        if inner_count {
            let count_el = self.build_word_count(fc, cx, false);
            box_el = box_el.child(row().w_full().justify_end().pt(2.0).child(count_el));
        }

        let box_el = FieldChrome::new(fc.key)
            .variant(self.variant)
            .size(fc.eff_size)
            .status(fc.eff_status)
            .disabled(fc.eff_disabled)
            .radius(radius)
            .apply(box_el, cx);

        let box_el = self.attach_focus_callbacks(box_el, fc);
        self.parts.apply_part(InputPart::Wrapper, box_el, theme)
    }

    fn build_inner_text_input(
        &self,
        fc: &FieldBuildCtx<'_>,
        font: rune::TextStyle,
        line_h: f32,
        text_color: Color,
        single_line: bool,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let is_secure = self.input_type == InputType::Password;
        let caret_color = theme.text_color_primary;
        let sel_color = theme.primary.base.alpha(0.22);

        if matches!(fc.mode, ResolvedMode::StoreUncontrolled) {
            return self.build_store_only_input(fc, font, line_h, text_color, single_line, cx);
        }

        let display_edit = match fc.active_edit {
            Some(ed) => ed.clone(),
            None => TextEdit::new(fc.current_text.to_owned()),
        };

        let mut field = text_input(&display_edit, font)
            .key(fc.key.to_owned())
            .label(fc.aria_label.to_owned())
            .color(text_color)
            .caret(caret_color, sel_color)
            .placeholder(fc.placeholder.to_owned(), theme.text_color_placeholder)
            .disabled(fc.eff_disabled)
            .read_only(self.readonly);

        if fc.eff_disabled {
            field = field.cursor(Cursor::NotAllowed);
        }

        if single_line {
            field = field.single_line().h_full().align_y(Align::Center);
        } else {
            field = field.return_inserts_newline(true);
        }

        if is_secure {
            field = field.secure().revealed(fc.pwd_visible);
        }

        if self.count_graphemes.is_none()
            && let Some(max) = self.maxlength
        {
            field = field.input_budget(InputBudget::chars(max));
        }

        if let Some(lens) = fc.active_lens {
            field = field.on_edit_handler(lens.clone());
            let lens_c = lens.clone();
            let store = fc.store.clone();
            let scope = fc.scope.to_owned();
            let slot_key = fc.key.to_owned();
            let mirror_store = matches!(fc.mode, ResolvedMode::PooledUncontrolled);
            let formatter = self.formatter.clone();
            let parser = self.parser.clone();
            let on_input = self.on_input.clone();

            if mirror_store || formatter.is_some() || parser.is_some() || on_input.is_some() {
                field = field.on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                    let Some(ed) = lens_c.try_call(s.reborrow()) else {
                        return;
                    };
                    if let (Some(fmt), Some(prs)) = (&formatter, &parser) {
                        let parsed = prs(&ed.text);
                        let formatted = fmt(&parsed);
                        if formatted != ed.text {
                            ed.amend_text(formatted);
                        }
                    }
                    let reported = if let Some(prs) = &parser {
                        prs(&ed.text)
                    } else {
                        ed.text.clone()
                    };
                    if mirror_store {
                        mirror_slot_edit(&store, &scope, &slot_key, ed);
                    }
                    if let Some(cb) = &on_input {
                        cb(s.reborrow(), &reported, tx);
                    }
                }));
            }
        }

        if let Some(submit_cb) = &self.on_submit {
            let change_cb = self.on_change.clone();
            let submit_c = submit_cb.clone();
            let lens_c = fc.active_lens.cloned();
            let val_fallback = fc.current_text.to_owned();
            let parser = self.parser.clone();
            field = field.on_submit_handler(TxHandler::from_erased(move |mut s, tx| {
                if let Some(cb) = &change_cb {
                    let raw = lens_c
                        .as_ref()
                        .and_then(|l| l.try_call(s.reborrow()).map(|e| e.text.clone()))
                        .unwrap_or_else(|| val_fallback.clone());
                    let reported = parser.as_ref().map_or(raw.clone(), |p| p(&raw));
                    cb(s.reborrow(), &reported, tx);
                }
                submit_c.call(s, tx);
            }));
        } else if let Some(change_cb) = &self.on_change {
            let change_c = change_cb.clone();
            let lens_c = fc.active_lens.cloned();
            let val_fallback = fc.current_text.to_owned();
            let parser = self.parser.clone();
            field = field.on_submit_handler(TxHandler::from_erased(move |mut s, tx| {
                let raw = lens_c
                    .as_ref()
                    .and_then(|l| l.try_call(s.reborrow()).map(|e| e.text.clone()))
                    .unwrap_or_else(|| val_fallback.clone());
                let reported = parser.as_ref().map_or(raw.clone(), |p| p(&raw));
                change_c(s, &reported, tx);
            }));
        }

        field
    }

    fn build_store_only_input(
        &self,
        fc: &FieldBuildCtx<'_>,
        font: rune::TextStyle,
        line_h: f32,
        text_color: Color,
        single_line: bool,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let is_secure = self.input_type == InputType::Password;
        let shown = if fc.current_text.is_empty() {
            fc.placeholder.to_owned()
        } else if is_secure && !fc.pwd_visible {
            "•".repeat(fc.current_text.chars().count())
        } else {
            fc.current_text.to_owned()
        };
        let fg = if fc.current_text.is_empty() {
            theme.text_color_placeholder
        } else {
            text_color
        };

        let mut display = text(shown).w_full().min_w(0.0).font(font).color(fg);
        display = if single_line {
            display.truncate()
        } else {
            display.wrap()
        };

        let store = fc.store.clone();
        let scope = fc.scope.to_owned();
        let key_owned = fc.key.to_owned();
        let focus_target = fc.key.to_owned();
        let max_len = if self.count_graphemes.is_none() {
            self.maxlength
        } else {
            None
        };
        let on_input = self.on_input.clone();
        let on_change = self.on_change.clone();
        let on_submit = self.on_submit.clone();
        let formatter = self.formatter.clone();
        let parser = self.parser.clone();
        let disabled = fc.eff_disabled;
        let readonly = self.readonly;

        let mut node = row()
            .key(fc.key.to_owned())
            .role("textbox")
            .label(fc.aria_label.to_owned())
            .w_full()
            .min_w(0.0)
            .clip_x()
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Text
            })
            .focusable(!disabled)
            .focus_on_press()
            .disabled(disabled)
            .read_only(readonly)
            .child(display);

        node = if single_line {
            node.h_full().center_y()
        } else {
            node.min_h(self.rows as f32 * line_h)
        };

        if !disabled {
            node = node.on_press(TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_target, false);
            }));
        }

        if !disabled && !readonly {
            node = node.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                    return false;
                }
                match &ev.key {
                    Key::Text(t) => {
                        let next = store.update(
                            &scope,
                            &key_owned,
                            InputStoreTextState::default,
                            |st| {
                                st.initialized = true;
                                if let Some(limit) = max_len {
                                    let room = limit.saturating_sub(st.value.chars().count());
                                    let chunk: String = t.chars().take(room).collect();
                                    st.value.push_str(&chunk);
                                } else {
                                    st.value.push_str(t);
                                }
                                if let (Some(fmt), Some(prs)) = (&formatter, &parser) {
                                    st.value = fmt(&prs(&st.value));
                                }
                            },
                        );
                        mirror_slot_text(&store, &scope, &key_owned, &next.value);
                        let reported = parser
                            .as_ref()
                            .map_or(next.value.clone(), |p| p(&next.value));
                        if let Some(cb) = &on_input {
                            cb(s.reborrow(), &reported, tx);
                        }
                        tx.instant();
                        true
                    }
                    Key::Backspace => {
                        let next = store.update(
                            &scope,
                            &key_owned,
                            InputStoreTextState::default,
                            |st| {
                                st.initialized = true;
                                st.value.pop();
                                if let (Some(fmt), Some(prs)) = (&formatter, &parser) {
                                    let parsed = prs(&st.value);
                                    st.value = if parsed.is_empty() {
                                        String::new()
                                    } else {
                                        fmt(&parsed)
                                    };
                                }
                            },
                        );
                        mirror_slot_text(&store, &scope, &key_owned, &next.value);
                        let reported = parser
                            .as_ref()
                            .map_or(next.value.clone(), |p| p(&next.value));
                        if let Some(cb) = &on_input {
                            cb(s.reborrow(), &reported, tx);
                        }
                        tx.instant();
                        true
                    }
                    Key::Enter => {
                        if !single_line {
                            let next = store.update(
                                &scope,
                                &key_owned,
                                InputStoreTextState::default,
                                |st| {
                                    st.initialized = true;
                                    if max_len.is_none_or(|l| st.value.chars().count() < l) {
                                        st.value.push('\n');
                                    }
                                },
                            );
                            mirror_slot_text(&store, &scope, &key_owned, &next.value);
                            if let Some(cb) = &on_input {
                                cb(s.reborrow(), &next.value, tx);
                            }
                            tx.instant();
                            return true;
                        }
                        let cur = store
                            .get::<InputStoreTextState>(&scope, &key_owned)
                            .map(|st| st.value)
                            .unwrap_or_default();
                        let reported = parser.as_ref().map_or(cur.clone(), |p| p(&cur));
                        if let Some(cb) = &on_change {
                            cb(s.reborrow(), &reported, tx);
                        }
                        if let Some(cb) = &on_submit {
                            cb.call(s, tx);
                        }
                        true
                    }
                    _ => false,
                }
            }));
        }

        node
    }

    fn build_clear_button(&self, fc: &FieldBuildCtx<'_>, cx: &UiCtx) -> El {
        let store = fc.store.clone();
        let scope = fc.scope.to_owned();
        let slot_key = fc.key.to_owned();
        let lens = fc.active_lens.cloned();
        let mode = fc.mode;
        let on_clear = self.on_clear.clone();
        let on_input = self.on_input.clone();
        let on_change = self.on_change.clone();

        let mut btn = FieldClearButton::new(format!("{}/clear", fc.key), cx.locale().common.clear.clone())
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some(l) = &lens
                    && let Some(ed) = l.try_call(s.reborrow())
                {
                    ed.replace_text("");
                }
                match mode {
                    ResolvedMode::PooledUncontrolled => {
                        write_slot_text(&store, &scope, &slot_key, "");
                    }
                    ResolvedMode::StoreUncontrolled => {
                        store.set(
                            &scope,
                            &slot_key,
                            InputStoreTextState {
                                initialized: true,
                                value: String::new(),
                            },
                        );
                        write_slot_text(&store, &scope, &slot_key, "");
                    }
                    ResolvedMode::ControlledEdit | ResolvedMode::ControlledValue => {}
                }
                if let Some(cb) = &on_clear {
                    cb.call(s.reborrow(), tx);
                }
                if let Some(cb) = &on_input {
                    cb(s.reborrow(), "", tx);
                }
                if let Some(cb) = &on_change {
                    cb(s, "", tx);
                }
                tx.instant();
            }));

        if let Some(icon) = &self.clear_icon {
            btn = btn.icon(icon.clone());
        }
        btn.build(cx)
    }

    fn build_password_toggle(&self, fc: &FieldBuildCtx<'_>, affix_color: Color, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = fc.store.clone();
        let scope = fc.scope.to_owned();
        let key_owned = fc.key.to_owned();
        let visible = fc.pwd_visible;
        let icon_el = match &self.password_icon_fn {
            Some(render) => render(visible, cx),
            None => {
                let ic = if visible { &VIEW } else { &HIDE };
                ElIcon::new(ic)
                    .size(14.0)
                    .color(affix_color)
                    .group_color(theme.text_color_secondary)
                    .build(cx)
            }
        };
        let label = match (fc.is_zh, visible) {
            (true, true) => "隐藏密码",
            (true, false) => "显示密码",
            (false, true) => "Hide password",
            (false, false) => "Show password",
        };

        // Reserve fixed slot width matching `input.vue:80-83` (`visibility: hidden` when empty).
        if !fc.show_pwd_visible {
            return el()
                .key(format!("{}/password", fc.key))
                .size(16.0, 16.0)
                .center()
                .opacity(0.0)
                .inert()
                .a11y_hidden()
                .child(icon_el);
        }

        // Standalone password toggle intentionally omits `preserve_focus_on_press(true)`.
        el().key(format!("{}/password", fc.key))
            .role("button")
            .label(label)
            .size(16.0, 16.0)
            .center()
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                store.update(
                    &scope,
                    &key_owned,
                    InputPasswordVisibleState::default,
                    |st| st.0 = !st.0,
                );
                tx.instant();
            }))
            .child(icon_el)
    }

    fn build_word_count(&self, fc: &FieldBuildCtx<'_>, cx: &UiCtx, outside: bool) -> El {
        let theme = cx.theme();
        let max = self.maxlength.unwrap_or(0);
        let color = if fc.is_exceed {
            theme.danger.base
        } else {
            theme.info.base
        };
        let bg = if outside {
            Color::TRANSPARENT
        } else {
            theme.fill_color_blank
        };
        let label = cx.locale().input.format_characters(fc.text_len, max);
        let count_el = row()
            .key(format!("{}/count", fc.key))
            .role("status")
            .label(label)
            .px(if outside { 0.0 } else { 4.0 })
            .fill(bg)
            .shrink_by(0.0)
            .child(
                text(format!("{} / {max}", fc.text_len))
                    .font(theme.font_tabular(theme.font_size_extra_small))
                    .color(color),
            );
        self.parts.apply_part(InputPart::Count, count_el, theme)
    }

    fn attach_focus_callbacks(&self, mut box_el: El, fc: &FieldBuildCtx<'_>) -> El {
        if fc.eff_disabled || (self.on_focus.is_none() && self.on_blur.is_none()) {
            return box_el;
        }
        let on_focus = self.on_focus.clone();
        let on_blur = self.on_blur.clone();
        let on_change = self.on_change.clone();
        let lens_c = fc.active_lens.cloned();
        let store = fc.store.clone();
        let scope = fc.scope.to_owned();
        let key_owned = fc.key.to_owned();
        let mode = fc.mode;
        let val_fallback = fc.current_text.to_owned();
        let parser = self.parser.clone();

        box_el = box_el.chain_on_focus_within_change_handler(BoolHandler::from_erased(
            move |mut s, within, tx| {
                if within {
                    if let Some(cb) = &on_focus {
                        cb.call(s, tx);
                    }
                } else {
                    if let Some(cb) = &on_change {
                        let raw = match mode {
                            ResolvedMode::StoreUncontrolled => store
                                .get::<InputStoreTextState>(&scope, &key_owned)
                                .map(|st| st.value)
                                .unwrap_or_default(),
                            _ => lens_c
                                .as_ref()
                                .and_then(|l| l.try_call(s.reborrow()).map(|e| e.text.clone()))
                                .unwrap_or_else(|| val_fallback.clone()),
                        };
                        let reported = parser.as_ref().map_or(raw.clone(), |p| p(&raw));
                        cb(s.reborrow(), &reported, tx);
                    }
                    if let Some(cb) = &on_blur {
                        cb.call(s, tx);
                    }
                }
            },
        ));
        box_el
    }
}

struct FieldBuildCtx<'a> {
    key: &'a str,
    mode: ResolvedMode,
    active_edit: Option<&'a TextEdit>,
    active_lens: Option<&'a EditLens>,
    current_text: &'a str,
    placeholder: &'a str,
    aria_label: &'a str,
    eff_size: ComponentSize,
    eff_disabled: bool,
    eff_status: Option<ValidateStatus>,
    pwd_visible: bool,
    render_clear: bool,
    show_clear: bool,
    render_password: bool,
    show_pwd_visible: bool,
    show_word_limit: bool,
    text_len: usize,
    is_exceed: bool,
    is_zh: bool,
    store: &'a ep_primitives::store::WidgetStore,
    scope: &'a str,
}

#[allow(clippy::too_many_arguments)]
fn build_compound_slot(
    key: &str,
    slot: &Slot,
    height: f32,
    pad_x: f32,
    bg: Color,
    border_c: Color,
    corners: [f32; 4],
    sides: [f32; 4],
    font: rune::TextStyle,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    row()
        .key(key.to_owned())
        .h(height)
        .px(pad_x)
        .center()
        .shrink_by(0.0)
        .fill(bg)
        .color(theme.info.base)
        .corners(corners)
        .border_sides(sides, border_c)
        .border_layout()
        .child(slot.render_styled(cx, font, theme.info.base))
}

fn attach_hover_tracking(
    root: El,
    store: &ep_primitives::store::WidgetStore,
    scope: &str,
    key: &str,
    has_text: bool,
) -> El {
    let st_h = store.clone();
    let sc_h = scope.to_owned();
    let k_h = key.to_owned();
    root.on_hover_change_any(move |inside, tx| {
        let prev = st_h
            .get::<InputHoverState>(&sc_h, &k_h)
            .is_some_and(|st| st.0);
        if prev == inside {
            tx.live_only();
            return;
        }
        if !has_text {
            st_h.set_silent(&sc_h, &k_h, InputHoverState(inside));
            tx.live_only();
            return;
        }
        st_h.set(&sc_h, &k_h, InputHoverState(inside));
    })
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::context::FieldScope;
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::ime::TextEditPool;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use ep_tokens::types::hex;

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn type_chars<S: 'static>(rt: &mut Runtime<S>, s: &str) {
        for ch in s.chars() {
            let ev = KeyEvent {
                key: Key::Text(ch.to_string()),
                mods: Mods::default(),
            };
            rt.key(ev.clone());
            let _ = rt.key_up(ev);
            rt.frame(0.016);
        }
    }

    #[test]
    fn controlled_clearable_works_without_on_clear_and_keeps_focus() {
        struct State {
            ed: TextEdit,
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
            let inp = Input::new("ctrl-clr")
                .model(&s.ed, |st: &mut State| &mut st.ed)
                .clearable(true)
                .width(240.0)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).child(inp)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                ed: TextEdit::new("hello"),
                store: WidgetStore::new(),
            },
            view,
            (320.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        click_key(&mut rt, "ctrl-clr");
        assert_eq!(rt.presented_focus_key(), Some("ctrl-clr"));
        click_key(&mut rt, "ctrl-clr/clear");
        assert_eq!(rt.state.ed.text, "");
        assert_eq!(rt.presented_focus_key(), Some("ctrl-clr"));
    }

    #[test]
    fn show_password_toggles_visibility_without_preserving_focus() {
        struct State {
            ed: TextEdit,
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
            let inp = Input::new("pwd-field")
                .password()
                .show_password(true)
                .model(&s.ed, |st: &mut State| &mut st.ed)
                .width(240.0)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).child(inp)).build(&ui_cx)
        }

        let store = WidgetStore::new();
        let mut rt = Runtime::new(
            State {
                ed: TextEdit::new("secret"),
                store: store.clone(),
            },
            view,
            (320.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        click_key(&mut rt, "pwd-field");
        assert_eq!(rt.presented_focus_key(), Some("pwd-field"));

        click_key(&mut rt, "pwd-field/password");
        assert_eq!(
            store
                .get::<InputPasswordVisibleState>("", "pwd-field")
                .map(|s| s.0),
            Some(true)
        );
        assert_ne!(rt.presented_focus_key(), Some("pwd-field"));
    }

    #[test]
    fn uncontrolled_text_edit_pool_word_limit_and_field_scope() {
        struct State {
            store: WidgetStore,
            edits: TextEditPool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::zh_cn(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            )
            .with_text_edit_pool(&s.edits, |st: &mut State| &mut st.edits);

            let scoped = ui_cx.with_field_context(FieldScope {
                status: Some(ValidateStatus::Error),
                disabled: false,
                size: Some(ComponentSize::Large),
            });

            let inp = Input::new("pool-in")
                .maxlength(5)
                .show_word_limit(true)
                .width(240.0)
                .build(&scoped);
            let body = col()
                .padding(16.0)
                .gap(12.0)
                .child(inp)
                .child(el().key("away").size(40.0, 20.0).focusable(true));
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                edits: TextEditPool::new(),
            },
            view,
            (320.0, 160.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let box_el = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("pool-in/box"))
            .expect("box");
        assert_eq!(box_el.border_color, Some(ElTheme::light().danger.base));
        assert!((box_el.rect[3] - 40.0).abs() < 1.0);

        click_key(&mut rt, "pool-in");
        type_chars(&mut rt, "abcdef");
        assert_eq!(
            rt.state.edits.get("", "pool-in").map(|e| e.text.as_str()),
            Some("abcde")
        );
    }

    #[test]
    fn prefix_and_suffix_slots_preserve_explicit_child_colors() {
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
            let custom_c = hex(0x67C23A);
            let inp = Input::new("affix-in")
                .prefix(Slot::el(
                    text("OK").key("pre-child").color(custom_c),
                ))
                .suffix(Slot::el(
                    text("END").key("suf-child").color(custom_c),
                ))
                .width(240.0)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).child(inp)).build(&ui_cx)
        }

        let custom_c = hex(0x67C23A);
        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (320.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let pre = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("pre-child"))
            .expect("pre-child");
        let suf = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("suf-child"))
            .expect("suf-child");
        assert_eq!(pre.text.as_deref(), Some("OK"));
        assert_eq!(pre.text_color, Some(custom_c));
        assert_eq!(suf.text.as_deref(), Some("END"));
        assert_eq!(suf.text_color, Some(custom_c));
    }
}
