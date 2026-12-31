//! Element Plus `2.14.10` `MessageBox` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/message-box/` and
//! `.ref/element-plus/packages/theme-chalk/src/message-box.scss`.
//!
//! Key parity & Rune invariants:
//! - Modes: [`MessageBoxMode::Alert`] (`close_on_press_escape: false`, `close_on_click_modal: false`,
//!   `show_cancel_button: false`), [`MessageBoxMode::Confirm`] (`show_cancel_button: true`), and
//!   [`MessageBoxMode::Prompt`] (`show_cancel_button: true`, inline validated input).
//! - Types: `None`, `Success`, `Info`, `Warning`, `Error` using official synced filled icons.
//! - Lazy i18n copy (`title`, `confirm_button_text`, `cancel_button_text`, `input_error_message`,
//!   close aria label) resolved in `.build(cx)` from `cx.locale().messagebox`.
//! - Controlled or uncontrolled `open` / prompt input / drag offset backed exclusively by
//!   `cx.store()` (`WidgetStore`), with zero `thread_local!`.
//! - Zero-drift dragging: snapshots `[start_x, start_y, max_x, max_y]` on `Phase::Down` in
//!   `Drag::set_data_rect` and rolls back verbatim when `d.cancelled()` (`Escape`).
//! - Emits via `cx.push_modal(...)` with [`MotionPrimitives::modal_transition`], focus trap
//!   (`modal_handler` / `modal_trap`), Escape dismissal, `.focus_return(...)`, and 0-FPS idle.

use std::rc::Rc;

use rune::{
    Cursor, Drag, DragHandler, EditLens, El, Key, KeyEvent, KeyHandler, Phase, StateAccess,
    TextEdit, Tx, TxHandler, col, el, row, text, text_input,
};

use crate::basic::button::{Button, ButtonType};
use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CIRCLE_CLOSE_FILLED, INFO_FILLED, SUCCESS_FILLED, WARNING_FILLED,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::ime::mirror_slot_text;
use ep_primitives::primitives::{
    CloseIconButton, FieldChrome, IconSource, MotionPrimitives, PartModifiers, Slot,
};
use ep_primitives::store::WidgetStore;
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, ValidateStatus, Variant};

const DEFAULT_WIDTH: f32 = 420.0;
const OVERLAY_PADDING: f32 = 16.0;
const HEADER_CLOSE_SIZE: f32 = 40.0;
const CLOSE_ICON_SIZE: f32 = 16.0;
const STATUS_ICON_SIZE: f32 = 24.0;
const CENTER_STATUS_ICON_SIZE: f32 = 18.0;
const PADDING_PRIMARY: f32 = 12.0;
const ESTIMATED_DIALOG_HEIGHT: f32 = 180.0;

type ActionHandlerFn = Rc<dyn Fn(StateAccess<'_>, MessageBoxAction, &mut Tx)>;
type ValueHandlerFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
type BoolHandlerFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
type InputValidatorFn = Rc<dyn Fn(&str) -> Result<(), String>>;

/// Interaction variant matching Element Plus `boxType` (`alert`, `confirm`, `prompt`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MessageBoxMode {
    #[default]
    Alert,
    Confirm,
    Prompt,
}

/// Semantic status icon type matching Element Plus `MessageBoxState['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MessageBoxType {
    #[default]
    None,
    Success,
    Info,
    Warning,
    Error,
}

/// Action reported when a [`MessageBox`] is dismissed or confirmed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessageBoxAction {
    Confirm,
    Cancel,
    Close,
}

/// Semantic sub-parts of [`MessageBox`] customizable via [`PartModifiers<MessageBoxPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessageBoxPart {
    Root,
    Overlay,
    Header,
    Title,
    CloseButton,
    Content,
    Input,
    ErrorMessage,
    Footer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MessageBoxOpenState(bool);

#[derive(Clone, Debug, Default, PartialEq)]
struct MessageBoxDragState {
    offset: [f32; 2],
    dragging: bool,
    start_offset: [f32; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct MessageBoxPromptState {
    value: String,
    initialized: bool,
    error: Option<String>,
}

/// Element Plus `2.14.10` `MessageBox` modal dialog builder.
pub struct MessageBox {
    key: String,
    mode: MessageBoxMode,
    box_type: MessageBoxType,
    open: Option<bool>,
    title: Option<String>,
    hide_title: bool,
    message: Option<Slot>,
    confirm_button_text: Option<String>,
    cancel_button_text: Option<String>,
    confirm_button_type: ButtonType,
    cancel_button_type: ButtonType,
    confirm_button_loading: bool,
    confirm_button_disabled: bool,
    show_cancel_button: Option<bool>,
    show_confirm_button: bool,
    show_close: bool,
    distinguish_cancel_and_close: bool,
    center: bool,
    round_button: bool,
    button_size: Option<ComponentSize>,
    draggable: bool,
    overflow: bool,
    modal: bool,
    close_on_click_modal: Option<bool>,
    close_on_press_escape: Option<bool>,
    width: f32,
    icon: Option<IconSource>,
    close_icon: Option<IconSource>,
    input_placeholder: Option<String>,
    input_value: Option<String>,
    input_edit: Option<(TextEdit, EditLens)>,
    input_error_message: Option<String>,
    input_validator: Option<InputValidatorFn>,
    focus_return: Option<String>,
    on_confirm: Vec<TxHandler>,
    on_confirm_value: Vec<ValueHandlerFn>,
    on_cancel: Vec<TxHandler>,
    on_close: Vec<TxHandler>,
    on_action: Vec<ActionHandlerFn>,
    on_open_change: Vec<BoolHandlerFn>,
    parts: PartModifiers<MessageBoxPart>,
}

impl Default for MessageBox {
    fn default() -> Self {
        Self::new()
    }
}

impl MessageBox {
    /// Creates an alert-mode [`MessageBox`] with default key `"ep-message-box"`.
    pub fn new() -> Self {
        Self {
            key: String::from("ep-message-box"),
            mode: MessageBoxMode::Alert,
            box_type: MessageBoxType::None,
            open: None,
            title: None,
            hide_title: false,
            message: None,
            confirm_button_text: None,
            cancel_button_text: None,
            confirm_button_type: ButtonType::Primary,
            cancel_button_type: ButtonType::Default,
            confirm_button_loading: false,
            confirm_button_disabled: false,
            show_cancel_button: None,
            show_confirm_button: true,
            show_close: true,
            distinguish_cancel_and_close: false,
            center: false,
            round_button: false,
            button_size: None,
            draggable: false,
            overflow: false,
            modal: true,
            close_on_click_modal: None,
            close_on_press_escape: None,
            width: DEFAULT_WIDTH,
            icon: None,
            close_icon: None,
            input_placeholder: None,
            input_value: None,
            input_edit: None,
            input_error_message: None,
            input_validator: None,
            focus_return: None,
            on_confirm: Vec::new(),
            on_confirm_value: Vec::new(),
            on_cancel: Vec::new(),
            on_close: Vec::new(),
            on_action: Vec::new(),
            on_open_change: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Creates an [`MessageBoxMode::Alert`] message box with `message`.
    pub fn alert(message: impl Into<Slot>) -> Self {
        Self::new()
            .mode(MessageBoxMode::Alert)
            .message(message)
    }

    /// Creates a [`MessageBoxMode::Confirm`] message box with `message`.
    pub fn confirm(message: impl Into<Slot>) -> Self {
        Self::new()
            .mode(MessageBoxMode::Confirm)
            .message(message)
    }

    /// Creates a [`MessageBoxMode::Prompt`] message box with `message`.
    pub fn prompt(message: impl Into<Slot>) -> Self {
        Self::new()
            .mode(MessageBoxMode::Prompt)
            .message(message)
    }

    /// Sets the stable element key used for modal DOM/test lookup and `WidgetStore` isolation.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets the interaction mode (`Alert`, `Confirm`, or `Prompt`).
    pub fn mode(mut self, mode: MessageBoxMode) -> Self {
        self.mode = mode;
        self
    }

    /// Sets the semantic status icon type (`None`, `Success`, `Info`, `Warning`, `Error`).
    pub fn message_type(mut self, ty: MessageBoxType) -> Self {
        self.box_type = ty;
        self
    }

    /// Shorthand for [`MessageBoxType::Success`].
    pub fn success(mut self) -> Self {
        self.box_type = MessageBoxType::Success;
        self
    }

    /// Shorthand for [`MessageBoxType::Info`].
    pub fn info(mut self) -> Self {
        self.box_type = MessageBoxType::Info;
        self
    }

    /// Shorthand for [`MessageBoxType::Warning`].
    pub fn warning(mut self) -> Self {
        self.box_type = MessageBoxType::Warning;
        self
    }

    /// Shorthand for [`MessageBoxType::Error`].
    pub fn error(mut self) -> Self {
        self.box_type = MessageBoxType::Error;
        self
    }

    /// Controls dialog visibility explicitly (overrides uncontrolled `WidgetStore` state).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Optional controlled visibility (`None` falls back to uncontrolled `WidgetStore` state).
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Sets the header title (defaults lazily to `cx.locale().messagebox.title`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self.hide_title = false;
        self
    }

    /// Optionally overrides the header title.
    pub fn title_opt(mut self, title: Option<String>) -> Self {
        self.title = title;
        self
    }

    /// Hides the header row completely (matching `title: null`/`undefined` in Element Plus).
    pub fn hide_title(mut self) -> Self {
        self.hide_title = true;
        self
    }

    /// Sets the body message content (supports `&str`, `String`, `El`, or `Slot::render`).
    pub fn message(mut self, message: impl Into<Slot>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Overrides the confirm button label (defaults lazily to `cx.locale().messagebox.confirm`).
    pub fn confirm_button_text(mut self, text: impl Into<String>) -> Self {
        self.confirm_button_text = Some(text.into());
        self
    }

    /// Overrides the cancel button label (defaults lazily to `cx.locale().messagebox.cancel`).
    pub fn cancel_button_text(mut self, text: impl Into<String>) -> Self {
        self.cancel_button_text = Some(text.into());
        self
    }

    /// Sets the confirm button semantic type (default [`ButtonType::Primary`]).
    pub fn confirm_button_type(mut self, ty: ButtonType) -> Self {
        self.confirm_button_type = ty;
        self
    }

    /// Sets the cancel button semantic type (default [`ButtonType::Default`]).
    pub fn cancel_button_type(mut self, ty: ButtonType) -> Self {
        self.cancel_button_type = ty;
        self
    }

    /// Displays a loading spinner on the confirm button and disables presses while loading.
    pub fn confirm_button_loading(mut self, loading: bool) -> Self {
        self.confirm_button_loading = loading;
        self
    }

    /// Disables the confirm button.
    pub fn confirm_button_disabled(mut self, disabled: bool) -> Self {
        self.confirm_button_disabled = disabled;
        self
    }

    /// Shows or hides the cancel button (defaults to `false` for `Alert`, `true` otherwise).
    pub fn show_cancel_button(mut self, show: bool) -> Self {
        self.show_cancel_button = Some(show);
        self
    }

    /// Shows or hides the confirm button (default `true`).
    pub fn show_confirm_button(mut self, show: bool) -> Self {
        self.show_confirm_button = show;
        self
    }

    /// Shows or hides the top-right close button (default `true`).
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Distinguishes close-button / Escape / backdrop dismissal (`Close`) from `Cancel`.
    pub fn distinguish_cancel_and_close(mut self, distinguish: bool) -> Self {
        self.distinguish_cancel_and_close = distinguish;
        self
    }

    /// Centers title (with inline status icon), message body, and footer buttons (`el-message-box--center`).
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Applies pill rounding to confirm and cancel buttons (`roundButton`).
    pub fn round_button(mut self, round: bool) -> Self {
        self.round_button = round;
        self
    }

    /// Overrides action button size (`Large`, `Default`, `Small`).
    pub fn button_size(mut self, size: ComponentSize) -> Self {
        self.button_size = Some(size);
        self
    }

    /// Enables dragging the dialog card via its header with `Phase::Down` snapshot and Escape rollback.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Allows a draggable dialog to move beyond viewport bounds (`overflow: true`).
    pub fn overflow(mut self, overflow: bool) -> Self {
        self.overflow = overflow;
        self
    }

    /// Shows or hides the modal backdrop scrim (default `true`).
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Controls whether clicking the modal backdrop dismisses the dialog.
    /// Defaults to `false` for `Alert` and `true` for `Confirm` / `Prompt`.
    pub fn close_on_click_modal(mut self, close: bool) -> Self {
        self.close_on_click_modal = Some(close);
        self
    }

    /// Controls whether pressing `Escape` dismisses the dialog.
    /// Defaults to `false` for `Alert` and `true` for `Confirm` / `Prompt`.
    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = Some(close);
        self
    }

    /// Overrides dialog card max width in logical points (default `420.0`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(200.0);
        self
    }

    /// Overrides the status icon with a custom [`IconSource`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Overrides the top-right close button icon.
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    /// Sets the prompt input placeholder text.
    pub fn input_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.input_placeholder = Some(placeholder.into());
        self
    }

    /// Sets the initial (or controlled) prompt input string value.
    pub fn input_value(mut self, value: impl Into<String>) -> Self {
        self.input_value = Some(value.into());
        self
    }

    /// Binds a controlled Rune [`TextEdit`] + [`EditLens`] for native IME prompt editing.
    pub fn input_edit(mut self, edit: TextEdit, lens: EditLens) -> Self {
        self.input_edit = Some((edit, lens));
        self
    }

    /// Sets fallback error copy when prompt validation fails without returning a custom message
    /// (defaults lazily to `cx.locale().messagebox.error`).
    pub fn input_error_message(mut self, msg: impl Into<String>) -> Self {
        self.input_error_message = Some(msg.into());
        self
    }

    /// Attaches a prompt validator returning `Ok(())` when valid or `Err(message)` when invalid.
    pub fn input_validator(
        mut self,
        validator: impl Fn(&str) -> Result<(), String> + 'static,
    ) -> Self {
        self.input_validator = Some(Rc::new(validator));
        self
    }

    /// Restores keyboard focus to `trigger_key` when the dialog closes.
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return = Some(trigger_key.into());
        self
    }

    /// Registers a typed callback invoked when the user confirms.
    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_confirm.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed callback with [`Tx`] invoked when the user confirms.
    pub fn on_confirm_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked when the user confirms.
    pub fn on_confirm_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_confirm.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased confirm handler.
    pub fn on_confirm_handler(mut self, handler: TxHandler) -> Self {
        self.on_confirm.push(handler);
        self
    }

    /// Registers a typed callback receiving the confirmed prompt input value.
    pub fn on_confirm_value<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str) + 'static,
    ) -> Self {
        self.on_confirm_value.push(Rc::new(move |s, val, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Registers a state-erased callback receiving the confirmed prompt input value.
    pub fn on_confirm_value_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_confirm_value
            .push(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Registers a typed callback invoked when the user cancels.
    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_cancel.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed callback with [`Tx`] invoked when the user cancels.
    pub fn on_cancel_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked when the user cancels.
    pub fn on_cancel_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_cancel.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased cancel handler.
    pub fn on_cancel_handler(mut self, handler: TxHandler) -> Self {
        self.on_cancel.push(handler);
        self
    }

    /// Registers a typed callback invoked on close (`Close` button, Escape, or backdrop) when
    /// [`Self::distinguish_cancel_and_close`] is enabled.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed callback with [`Tx`] invoked on distinguished close.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked on distinguished close.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased close handler.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close.push(handler);
        self
    }

    /// Registers a typed callback invoked for any [`MessageBoxAction`].
    pub fn on_action<S: 'static>(
        mut self,
        f: impl Fn(&mut S, MessageBoxAction) + 'static,
    ) -> Self {
        self.on_action.push(Rc::new(move |s, act, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, act);
            }
        }));
        self
    }

    /// Registers a state-erased callback invoked for any [`MessageBoxAction`].
    pub fn on_action_any(
        mut self,
        f: impl Fn(MessageBoxAction, &mut Tx) + 'static,
    ) -> Self {
        self.on_action
            .push(Rc::new(move |_, act, tx| f(act, tx)));
        self
    }

    /// Registers a typed open-state change listener.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change.push(Rc::new(move |s, open, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, open);
            }
        }));
        self
    }

    /// Registers a state-erased open-state change listener.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change
            .push(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Attaches semantic part modifiers.
    pub fn parts(mut self, parts: PartModifiers<MessageBoxPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`MessageBoxPart`].
    pub fn map_part(
        mut self,
        part: MessageBoxPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled dialog root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Reads whether an uncontrolled [`MessageBox`] keyed at `key` is currently open.
    pub fn is_open(cx: &UiCtx, key: &str) -> bool {
        cx.store()
            .get::<MessageBoxOpenState>(cx.scope(), key)
            .is_some_and(|st| st.0)
    }

    /// Programmatically opens or closes an uncontrolled [`MessageBox`] keyed at `key`.
    pub fn set_open(cx: &UiCtx, key: &str, open: bool) {
        if open {
            cx.store()
                .set(cx.scope(), key, MessageBoxOpenState(true));
        } else {
            cx.store().remove::<MessageBoxOpenState>(cx.scope(), key);
            cx.store().remove::<MessageBoxDragState>(cx.scope(), key);
            cx.store().remove::<MessageBoxPromptState>(cx.scope(), key);
        }
    }

    /// Reads the current uncontrolled prompt input value for `key`.
    pub fn prompt_value(cx: &UiCtx, key: &str) -> String {
        cx.store()
            .get::<MessageBoxPromptState>(cx.scope(), key)
            .map(|st| st.value.clone())
            .unwrap_or_default()
    }

    /// Reads the current drag offset `[dx, dy]` for `key`.
    pub fn drag_offset(cx: &UiCtx, key: &str) -> [f32; 2] {
        cx.store()
            .get::<MessageBoxDragState>(cx.scope(), key)
            .map_or([0.0, 0.0], |st| st.offset)
    }

    /// Reads the current prompt validation error message for `key`, if any.
    pub fn error_message(cx: &UiCtx, key: &str) -> Option<String> {
        cx.store()
            .get::<MessageBoxPromptState>(cx.scope(), key)
            .and_then(|st| st.error.clone())
    }

    /// Builds the [`MessageBox`], emitting its modal overlay via `cx.push_modal(...)` when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let uncontrolled = self.open.is_none();

        let is_open = store
            .resolve_state(
                &scope,
                &key,
                self.open.as_ref().map(|&b| MessageBoxOpenState(b)).as_ref(),
                || MessageBoxOpenState(false),
            )
            .0;

        let anchor = el()
            .key(format!("{key}/anchor"))
            .role("none")
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden();

        if !is_open {
            store.remove_silent::<MessageBoxDragState>(&scope, &key);
            store.remove_silent::<MessageBoxPromptState>(&scope, &key);
            return anchor;
        }

        let is_alert = self.mode == MessageBoxMode::Alert;
        let is_prompt = self.mode == MessageBoxMode::Prompt;
        let show_cancel = self.show_cancel_button.unwrap_or(!is_alert);
        let close_on_click_modal = self.close_on_click_modal.unwrap_or(!is_alert);
        let close_on_press_escape = self.close_on_press_escape.unwrap_or(!is_alert);

        let resolved_title = self
            .title
            .clone()
            .unwrap_or_else(|| locale.messagebox.title.clone());
        let confirm_label = self
            .confirm_button_text
            .clone()
            .unwrap_or_else(|| locale.messagebox.confirm.clone());
        let cancel_label = self
            .cancel_button_text
            .clone()
            .unwrap_or_else(|| locale.messagebox.cancel.clone());
        let close_aria_label = locale.messagebox.close.clone();
        let default_error_msg = self
            .input_error_message
            .clone()
            .unwrap_or_else(|| locale.messagebox.error.clone());

        let input_key = format!("{key}/input");

        // Resolve prompt input state & mode (controlled edit, pooled edit, or built-in store edit).
        let seed_value = self.input_value.clone().unwrap_or_default();
        let prompt_state = if is_prompt {
            let mut st = store.get_or_insert_with(&scope, &key, || MessageBoxPromptState {
                value: seed_value.clone(),
                initialized: true,
                error: None,
            });
            if !st.initialized {
                st.value = seed_value.clone();
                st.initialized = true;
                store.set_silent(&scope, &key, st.clone());
            }
            st
        } else {
            MessageBoxPromptState::default()
        };

        let controlled_input_snap = self.input_edit.as_ref().map(|(ed, _)| ed.text.clone());
        let pooled_input_snap = if is_prompt && self.input_edit.is_none() && cx.has_text_edit_pool()
        {
            Some(cx.resolve_pooled_text_edit(&input_key, &TextEdit::new(seed_value.clone())))
        } else {
            None
        };
        let live_input_snap = controlled_input_snap
            .or_else(|| pooled_input_snap.as_ref().map(|ed| ed.text.clone()));

        // Build composed handlers for Confirm / Cancel / Close.
        let confirm_handler = build_confirm_handler(ConfirmHandlerSpec {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            is_prompt,
            uncontrolled,
            live_input_snap,
            validator: self.input_validator.clone(),
            default_error_msg,
            on_confirm: self.on_confirm.clone(),
            on_confirm_value: self.on_confirm_value.clone(),
            on_action: self.on_action.clone(),
            on_open_change: self.on_open_change.clone(),
        });

        let cancel_handler = build_dismiss_handler(DismissHandlerSpec {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            uncontrolled,
            action: MessageBoxAction::Cancel,
            primary_handlers: self.on_cancel.clone(),
            on_action: self.on_action.clone(),
            on_open_change: self.on_open_change.clone(),
        });

        let close_action = if self.distinguish_cancel_and_close {
            MessageBoxAction::Close
        } else {
            MessageBoxAction::Cancel
        };
        let close_primary_handlers = if self.distinguish_cancel_and_close {
            self.on_close.clone()
        } else {
            self.on_cancel.clone()
        };
        let close_handler = build_dismiss_handler(DismissHandlerSpec {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            uncontrolled,
            action: close_action,
            primary_handlers: close_primary_handlers,
            on_action: self.on_action.clone(),
            on_open_change: self.on_open_change.clone(),
        });

        let drag_state = store
            .get::<MessageBoxDragState>(&scope, &key)
            .unwrap_or_default();

        // Resolve status icon.
        let status_icon = resolve_status_icon(self.icon.clone(), self.box_type, theme);
        let has_message = self.message.is_some();

        // Build header.
        let header_el = if !self.hide_title {
            let mut title_row = row()
                .key(format!("{key}/title"))
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(6.0);
            if self.center {
                title_row = title_row.justify_center();
                if let Some((ref ic, ic_color)) = status_icon {
                    title_row = title_row.child(
                        ElIcon::new(ic.clone())
                            .size(CENTER_STATUS_ICON_SIZE)
                            .color(ic_color)
                            .build(cx),
                    );
                }
            }
            title_row = title_row.child(
                text(resolved_title.clone())
                    .font(theme.font_lg())
                    .color(theme.text_color_primary)
                    .wrap()
                    .selectable(true)
                    .selection_color(theme.primary.base.alpha(0.22)),
            );
            title_row = self
                .parts
                .apply_part(MessageBoxPart::Title, title_row, theme);

            let mut header = row()
                .key(format!("{key}/header"))
                .w_full()
                .min_w(0.0)
                .pb(PADDING_PRIMARY)
                .center_y()
                .child(title_row);
            if self.show_close && !self.center {
                header = header.pr(PADDING_PRIMARY + CLOSE_ICON_SIZE);
            } else if self.show_close && self.center {
                header = header.px(PADDING_PRIMARY + CLOSE_ICON_SIZE);
            }
            if self.draggable {
                header = header
                    .hit()
                    .cursor(Cursor::Move)
                    .on_drag_handler(build_drag_handler(
                        store.clone(),
                        scope.clone(),
                        key.clone(),
                        self.width,
                        self.overflow,
                        theme.viewport_width,
                        theme.viewport_height,
                    ));
            }
            Some(
                self.parts
                    .apply_part(MessageBoxPart::Header, header, theme),
            )
        } else {
            None
        };

        // Build content (status icon + message slot + optional prompt input).
        let mut content = col()
            .key(format!("{key}/content"))
            .w_full()
            .min_w(0.0);

        if has_message || (!self.center && status_icon.is_some()) {
            let mut msg_container = row()
                .key(format!("{key}/container"))
                .w_full()
                .min_w(0.0)
                .gap(12.0)
                .center_y();
            if self.center {
                msg_container = msg_container.justify_center();
            } else if let Some((ref ic, ic_color)) = status_icon
                && has_message
            {
                msg_container = msg_container.child(
                    ElIcon::new(ic.clone())
                        .size(STATUS_ICON_SIZE)
                        .color(ic_color)
                        .build(cx),
                );
            }
            if let Some(msg_slot) = self.message {
                let msg_el = msg_slot.render_text_with(cx, |s, c| {
                    let t = c.theme();
                    let mut txt = text(s.to_owned())
                        .w_full()
                        .min_w(0.0)
                        .font(t.font_base())
                        .color(t.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(t.primary.base.alpha(0.22));
                    if self.center {
                        txt = txt.align(rune::Align::Center);
                    }
                    txt
                });
                let msg_wrap = col()
                    .key(format!("{key}/message"))
                    .grow(1.0)
                    .min_w(0.0)
                    .child(msg_el);
                msg_container = msg_container.child(msg_wrap);
            }
            content = content.child(msg_container);
        }

        if is_prompt {
            let has_error = prompt_state.error.is_some();
            let err_text = prompt_state.error.clone().unwrap_or_default();
            let placeholder = self.input_placeholder.clone().unwrap_or_default();
            let validate_status = has_error.then_some(ValidateStatus::Error);

            let input_field = if let Some((edit, lens)) = self.input_edit {
                let inner = text_input(&edit, theme.font_base())
                    .key(input_key.clone())
                    .label(placeholder.clone())
                    .single_line()
                    .h_full()
                    .align_y(rune::Align::Center)
                    .color(theme.text_color_primary)
                    .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                    .placeholder(placeholder, theme.text_color_placeholder)
                    .on_edit_handler(lens)
                    .on_submit_handler(confirm_handler.clone());
                FieldChrome::new(&input_key)
                    .variant(Variant::Outlined)
                    .status(validate_status)
                    .shell(inner, cx)
            } else if let Some(pooled_edit) = pooled_input_snap
                && let Some(lens) =
                    cx.pooled_text_edit_lens(&input_key, TextEdit::new(seed_value))
            {
                let inner = text_input(&pooled_edit, theme.font_base())
                    .key(input_key.clone())
                    .label(placeholder.clone())
                    .single_line()
                    .h_full()
                    .align_y(rune::Align::Center)
                    .color(theme.text_color_primary)
                    .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                    .placeholder(placeholder, theme.text_color_placeholder)
                    .on_edit_handler(lens)
                    .on_submit_handler(confirm_handler.clone());
                FieldChrome::new(&input_key)
                    .variant(Variant::Outlined)
                    .status(validate_status)
                    .shell(inner, cx)
            } else {
                build_store_prompt_input(
                    &input_key,
                    &key,
                    &prompt_state.value,
                    &placeholder,
                    validate_status,
                    confirm_handler.clone(),
                    cx,
                )
            };

            let input_field = self
                .parts
                .apply_part(MessageBoxPart::Input, input_field, theme);

            let err_el = text(err_text)
                .key(format!("{key}/errormsg"))
                .w_full()
                .min_w(0.0)
                .min_h(18.0)
                .pt(2.0)
                .font(theme.font_extra_small())
                .color(theme.error.base)
                .opacity(if has_error { 1.0 } else { 0.0 })
                .wrap();
            let err_el = self
                .parts
                .apply_part(MessageBoxPart::ErrorMessage, err_el, theme);

            content = content.child(
                col()
                    .key(format!("{key}/input-wrap"))
                    .w_full()
                    .min_w(0.0)
                    .pt(PADDING_PRIMARY)
                    .child(input_field)
                    .child(err_el),
            );
        }

        content = self
            .parts
            .apply_part(MessageBoxPart::Content, content, theme);

        // Build action buttons footer.
        let footer_el = if show_cancel || self.show_confirm_button {
            let mut btns = row()
                .key(format!("{key}/btns"))
                .w_full()
                .min_w(0.0)
                .pt(PADDING_PRIMARY)
                .gap(PADDING_PRIMARY)
                .flex_wrap()
                .center_y();
            btns = if self.center {
                btns.justify_center()
            } else {
                btns.justify_end()
            };
            if show_cancel {
                let mut cancel_btn = Button::new(cancel_label)
                    .key(format!("{key}/cancel"))
                    .button_type(self.cancel_button_type)
                    .round(self.round_button)
                    .on_press_handler(cancel_handler);
                if let Some(sz) = self.button_size {
                    cancel_btn = cancel_btn.size(sz);
                }
                btns = btns.child(cancel_btn.build(cx));
            }
            if self.show_confirm_button {
                let mut ok_btn = Button::new(confirm_label)
                    .key(format!("{key}/confirm"))
                    .button_type(self.confirm_button_type)
                    .round(self.round_button)
                    .loading(self.confirm_button_loading)
                    .disabled(self.confirm_button_disabled)
                    .default_button(!is_prompt)
                    .on_press_handler(confirm_handler);
                if let Some(sz) = self.button_size {
                    ok_btn = ok_btn.size(sz);
                }
                btns = btns.child(ok_btn.build(cx));
            }
            Some(
                self.parts
                    .apply_part(MessageBoxPart::Footer, btns, theme),
            )
        } else {
            None
        };

        // Assemble dialog card.
        let mut card = col()
            .key(key.clone())
            .role(if is_prompt { "dialog" } else { "alertdialog" })
            .label(resolved_title)
            .w_full()
            .max_w(self.width)
            .min_w(0.0)
            .padding(PADDING_PRIMARY)
            .radius(theme.border_radius_base)
            .fill(theme.bg_color)
            .clip_soft(0.0)
            .hit()
            .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        card = theme.apply_shadow(card, &theme.box_shadow);

        if let Some(h) = header_el {
            card = card.child(h);
        }
        card = card.child(content);
        if let Some(f) = footer_el {
            card = card.child(f);
        }
        if self.show_close && !self.hide_title {
            let mut close_btn = CloseIconButton::new()
                .key(format!("{key}/close"))
                .label(close_aria_label)
                .size(HEADER_CLOSE_SIZE)
                .icon_size(CLOSE_ICON_SIZE)
                .icon_color(theme.info.base)
                .hover_icon_color(theme.primary.base)
                .no_hover_fill()
                .on_press(close_handler.clone());
            if let Some(ci) = self.close_icon {
                close_btn = close_btn.icon(ci);
            }
            let close_el = close_btn
                .build(cx)
                .pin(None, Some(0.0), Some(0.0), None);
            let close_el = self
                .parts
                .apply_part(MessageBoxPart::CloseButton, close_el, theme);
            card = card.child(close_el);
        }

        if drag_state.offset[0] != 0.0 || drag_state.offset[1] != 0.0 {
            card = card.offset(drag_state.offset[0], drag_state.offset[1]);
        }

        if let Some(ret) = self.focus_return {
            card = card.focus_return(ret);
        }

        if self.modal {
            if close_on_press_escape {
                card = card.modal_handler(false, close_handler.clone());
            } else {
                card = card.modal_trap();
            }
        } else if close_on_press_escape {
            card = card.on_escape_handler(close_handler.clone());
        }

        let card = self.parts.apply_part(MessageBoxPart::Root, card, theme);
        let card = self.parts.apply_root(card, theme);

        let motion = MotionPrimitives::modal_transition(theme);
        let card = motion.apply_dialog(card);

        let mut overlay = col()
            .key(format!("{key}/overlay"))
            .role("none")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .padding(OVERLAY_PADDING)
            .center();
        if self.modal {
            overlay = overlay.fill(theme.overlay_color_light);
            if close_on_click_modal {
                overlay = overlay.hit().on_press(close_handler);
            } else {
                overlay = overlay
                    .hit()
                    .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
            }
        }
        let overlay = self
            .parts
            .apply_part(MessageBoxPart::Overlay, overlay, theme);
        let overlay = motion.apply_scrim(overlay).child(card);

        cx.push_modal(overlay);
        anchor
    }
}

struct ConfirmHandlerSpec {
    store: WidgetStore,
    scope: String,
    key: String,
    is_prompt: bool,
    uncontrolled: bool,
    live_input_snap: Option<String>,
    validator: Option<InputValidatorFn>,
    default_error_msg: String,
    on_confirm: Vec<TxHandler>,
    on_confirm_value: Vec<ValueHandlerFn>,
    on_action: Vec<ActionHandlerFn>,
    on_open_change: Vec<BoolHandlerFn>,
}

fn build_confirm_handler(spec: ConfirmHandlerSpec) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let current_value = if spec.is_prompt {
            if let Some(ref snap) = spec.live_input_snap {
                snap.clone()
            } else {
                spec.store
                    .get::<MessageBoxPromptState>(&spec.scope, &spec.key)
                    .map(|st| st.value)
                    .unwrap_or_default()
            }
        } else {
            String::new()
        };

        if spec.is_prompt
            && let Some(ref validator) = spec.validator
            && let Err(msg) = validator(&current_value)
        {
            let err_text = if msg.is_empty() {
                spec.default_error_msg.clone()
            } else {
                msg
            };
            spec.store.update(
                &spec.scope,
                &spec.key,
                MessageBoxPromptState::default,
                |st| {
                    st.initialized = true;
                    st.error = Some(err_text);
                },
            );
            tx.instant();
            return;
        }

        spec.store
            .remove_silent::<MessageBoxDragState>(&spec.scope, &spec.key);
        spec.store
            .remove_silent::<MessageBoxPromptState>(&spec.scope, &spec.key);
        if spec.uncontrolled {
            spec.store
                .remove::<MessageBoxOpenState>(&spec.scope, &spec.key);
        }
        for cb in &spec.on_confirm_value {
            cb(s.reborrow(), &current_value, tx);
        }
        for h in &spec.on_confirm {
            h.call(s.reborrow(), tx);
        }
        for cb in &spec.on_action {
            cb(s.reborrow(), MessageBoxAction::Confirm, tx);
        }
        for cb in &spec.on_open_change {
            cb(s.reborrow(), false, tx);
        }
        tx.animated();
    })
}

struct DismissHandlerSpec {
    store: WidgetStore,
    scope: String,
    key: String,
    uncontrolled: bool,
    action: MessageBoxAction,
    primary_handlers: Vec<TxHandler>,
    on_action: Vec<ActionHandlerFn>,
    on_open_change: Vec<BoolHandlerFn>,
}

fn build_dismiss_handler(spec: DismissHandlerSpec) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        spec.store
            .remove_silent::<MessageBoxDragState>(&spec.scope, &spec.key);
        spec.store
            .remove_silent::<MessageBoxPromptState>(&spec.scope, &spec.key);
        if spec.uncontrolled {
            spec.store
                .remove::<MessageBoxOpenState>(&spec.scope, &spec.key);
        }
        for h in &spec.primary_handlers {
            h.call(s.reborrow(), tx);
        }
        for cb in &spec.on_action {
            cb(s.reborrow(), spec.action, tx);
        }
        for cb in &spec.on_open_change {
            cb(s.reborrow(), false, tx);
        }
        tx.animated();
    })
}

fn build_drag_handler(
    store: WidgetStore,
    scope: String,
    key: String,
    dialog_width: f32,
    overflow: bool,
    viewport_w: f32,
    viewport_h: f32,
) -> DragHandler {
    DragHandler::from_erased(move |_, d: &mut Drag, tx: &mut Tx| match d.phase {
        Phase::Down => {
            let cur = store
                .get::<MessageBoxDragState>(&scope, &key)
                .map_or([0.0, 0.0], |st| st.offset);
            let max_x = ((viewport_w - dialog_width - OVERLAY_PADDING * 2.0) * 0.5).max(0.0);
            let max_y = ((viewport_h - ESTIMATED_DIALOG_HEIGHT - OVERLAY_PADDING * 2.0) * 0.5)
                .max(0.0);
            d.set_data_rect([cur[0], cur[1], max_x, max_y]);
            store.set(
                &scope,
                &key,
                MessageBoxDragState {
                    offset: cur,
                    dragging: true,
                    start_offset: cur,
                },
            );
            tx.instant();
        }
        Phase::Move => {
            let [sx, sy, max_x, max_y] = d.data_rect();
            let raw_x = sx + d.dx;
            let raw_y = sy + d.dy;
            let next = if overflow {
                [raw_x, raw_y]
            } else {
                [raw_x.clamp(-max_x, max_x), raw_y.clamp(-max_y, max_y)]
            };
            store.set(
                &scope,
                &key,
                MessageBoxDragState {
                    offset: next,
                    dragging: true,
                    start_offset: [sx, sy],
                },
            );
            tx.instant();
        }
        Phase::Up => {
            let [sx, sy, max_x, max_y] = d.data_rect();
            let final_offset = if d.cancelled() {
                [sx, sy]
            } else {
                let raw_x = sx + d.dx;
                let raw_y = sy + d.dy;
                if overflow {
                    [raw_x, raw_y]
                } else {
                    [raw_x.clamp(-max_x, max_x), raw_y.clamp(-max_y, max_y)]
                }
            };
            store.set(
                &scope,
                &key,
                MessageBoxDragState {
                    offset: final_offset,
                    dragging: false,
                    start_offset: [sx, sy],
                },
            );
            tx.instant();
        }
    })
}

fn build_store_prompt_input(
    input_key: &str,
    box_key: &str,
    value: &str,
    placeholder: &str,
    status: Option<ValidateStatus>,
    on_submit: TxHandler,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let focus_target = input_key.to_owned();
    let box_key_owned = box_key.to_owned();
    let input_key_owned = input_key.to_owned();

    let display = if value.is_empty() {
        text(placeholder.to_owned())
            .w_full()
            .min_w(0.0)
            .truncate()
            .font(theme.font_base())
            .color(theme.text_color_placeholder)
    } else {
        text(value.to_owned())
            .w_full()
            .min_w(0.0)
            .truncate()
            .font(theme.font_base())
            .color(theme.text_color_primary)
    };

    let (st_k, sc_k, bk_k, ik_k) = (
        store.clone(),
        scope.clone(),
        box_key_owned,
        input_key_owned,
    );
    let inner = row()
        .key(input_key.to_owned())
        .role("textbox")
        .label(if placeholder.is_empty() {
            String::from("MessageBox input")
        } else {
            placeholder.to_owned()
        })
        .w_full()
        .h_full()
        .center_y()
        .clip_x()
        .cursor(Cursor::Text)
        .focusable(true)
        .focus_on_press()
        .on_press(TxHandler::any(move |tx: &mut Tx| {
            tx.focus(&focus_target, false);
        }))
        .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Text(t) => {
                    let next = st_k.update(
                        &sc_k,
                        &bk_k,
                        MessageBoxPromptState::default,
                        |st| {
                            st.initialized = true;
                            st.value.push_str(t);
                            st.error = None;
                        },
                    );
                    mirror_slot_text(&st_k, &sc_k, &ik_k, &next.value);
                    tx.instant();
                    true
                }
                Key::Backspace => {
                    let next = st_k.update(
                        &sc_k,
                        &bk_k,
                        MessageBoxPromptState::default,
                        |st| {
                            st.initialized = true;
                            st.value.pop();
                            st.error = None;
                        },
                    );
                    mirror_slot_text(&st_k, &sc_k, &ik_k, &next.value);
                    tx.instant();
                    true
                }
                Key::Enter => {
                    on_submit.call(s, tx);
                    true
                }
                _ => false,
            }
        }))
        .child(display);

    FieldChrome::new(input_key)
        .variant(Variant::Outlined)
        .status(status)
        .shell(inner, cx)
}

fn resolve_status_icon(
    custom: Option<IconSource>,
    box_type: MessageBoxType,
    theme: &ElTheme,
) -> Option<(IconSource, rune::Color)> {
    let color = match box_type {
        MessageBoxType::Success => theme.success.base,
        MessageBoxType::Info => theme.info.base,
        MessageBoxType::Warning => theme.warning.base,
        MessageBoxType::Error => theme.error.base,
        MessageBoxType::None => theme.info.base,
    };
    if let Some(ic) = custom {
        return Some((ic, color));
    }
    match box_type {
        MessageBoxType::Success => Some((IconSource::from(&SUCCESS_FILLED), color)),
        MessageBoxType::Info => Some((IconSource::from(&INFO_FILLED), color)),
        MessageBoxType::Warning => Some((IconSource::from(&WARNING_FILLED), color)),
        MessageBoxType::Error => Some((IconSource::from(&CIRCLE_CLOSE_FILLED), color)),
        MessageBoxType::None => None,
    }
}

#[cfg(test)]
mod tests {
    use rune::{Key, col};

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    #[test]
    fn alert_defaults_hide_cancel_and_ignore_escape_and_backdrop() {
        #[derive(Default)]
        struct St {
            open: bool,
            confirmed: usize,
            cancelled: usize,
        }
        let mut h = RuneTestHarness::new(
            St {
                open: true,
                confirmed: 0,
                cancelled: 0,
            },
            |s, cx| {
                let trigger = Button::new("Open")
                    .key("open-alert")
                    .on_press(|st: &mut St| st.open = true)
                    .build(cx);
                let mb = MessageBox::alert("This is a message")
                    .key("mb-alert")
                    .title("Notice")
                    .open(s.open)
                    .focus_return("open-alert")
                    .on_confirm(|st: &mut St| {
                        st.confirmed += 1;
                        st.open = false;
                    })
                    .on_cancel(|st: &mut St| {
                        st.cancelled += 1;
                        st.open = false;
                    })
                    .build(cx);
                col().padding(24.0).child(trigger).child(mb)
            },
            (800.0, 600.0),
        );
        h.assert_no_duplicate_keys();
        assert!(h.find("mb-alert").is_some());
        assert!(h.find("mb-alert/cancel").is_none());
        assert!(h.find("mb-alert/confirm").is_some());

        // Official Alert ignores Escape and backdrop clicks by default.
        h.press_key(Key::Escape);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().open);
        h.click_at(10.0, 10.0);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().open);
        assert_eq!(h.state().cancelled, 0);

        // Confirm closes dialog and fires on_confirm.
        h.click_key("mb-alert/confirm");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.state().open);
        assert_eq!(h.state().confirmed, 1);
        assert!(!h.animating());
    }

    #[test]
    fn confirm_distinguishes_cancel_and_close_and_supports_lazy_locale() {
        #[derive(Default)]
        struct St {
            open: bool,
            actions: Vec<MessageBoxAction>,
        }
        let mut h = RuneTestHarness::with_config(
            St {
                open: true,
                actions: Vec::new(),
            },
            |s, cx| {
                let trigger = Button::new("Open")
                    .key("open-confirm")
                    .on_press(|st: &mut St| st.open = true)
                    .build(cx);
                let mb = MessageBox::confirm("Unsaved changes")
                    .key("mb-confirm")
                    .warning()
                    .center(true)
                    .round_button(true)
                    .open(s.open)
                    .distinguish_cancel_and_close(true)
                    .focus_return("open-confirm")
                    .on_action(|st: &mut St, act| {
                        st.actions.push(act);
                        st.open = false;
                    })
                    .build(cx);
                col().padding(24.0).child(trigger).child(mb)
            },
            (800.0, 600.0),
            ThemeConfig::default(),
            ElLocale::zh_cn(),
        );
        h.assert_no_duplicate_keys();
        let texts: Vec<String> = h
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(texts.iter().any(|t| t == "提示"));
        assert!(texts.iter().any(|t| t == "确定"));
        assert!(texts.iter().any(|t| t == "取消"));

        // Close button emits MessageBoxAction::Close (distinct from Cancel).
        h.click_key("mb-confirm/close");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert_eq!(h.state().actions, vec![MessageBoxAction::Close]);

        // Reopen and press Cancel button -> MessageBoxAction::Cancel.
        h.click_key("open-confirm");
        h.pump_frames(3, 1.0 / 60.0);
        h.click_key("mb-confirm/cancel");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert_eq!(
            h.state().actions,
            vec![MessageBoxAction::Close, MessageBoxAction::Cancel]
        );
    }

    #[test]
    fn prompt_validates_input_and_emits_confirmed_value() {
        #[derive(Default)]
        struct St {
            open: bool,
            submitted: Option<String>,
        }
        let mut h = RuneTestHarness::new(
            St {
                open: true,
                submitted: None,
            },
            |s, cx| {
                let mb = MessageBox::prompt("Please enter your email")
                    .key("mb-prompt")
                    .title("Email")
                    .open(s.open)
                    .input_placeholder("name@example.com")
                    .input_validator(|v| {
                        if v.contains('@') {
                            Ok(())
                        } else {
                            Err(String::from("Invalid email"))
                        }
                    })
                    .on_confirm_value(|st: &mut St, val| {
                        st.submitted = Some(val.to_owned());
                        st.open = false;
                    })
                    .build(cx);
                col().padding(24.0).child(mb)
            },
            (800.0, 600.0),
        );

        // Focus prompt input, type invalid value, confirm -> stays open with error.
        h.click_key("mb-prompt/input");
        h.type_text("invalid");
        h.click_key("mb-prompt/confirm");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().open);
        assert!(h.state().submitted.is_none());
        let has_err = h
            .elements()
            .into_iter()
            .any(|e| e.key.as_deref() == Some("mb-prompt/errormsg") && e.text.as_deref() == Some("Invalid email"));
        assert!(has_err);

        // Append valid domain, confirm -> closes and emits value.
        h.click_key("mb-prompt/input");
        h.type_text("@ep.dev");
        h.click_key("mb-prompt/confirm");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.state().open);
        assert_eq!(h.state().submitted.as_deref(), Some("invalid@ep.dev"));
    }

    #[test]
    fn draggable_header_moves_dialog_and_escape_rolls_back_snapshot() {
        let mut h = RuneTestHarness::new(
            true,
            |open, cx| {
                let mb = MessageBox::confirm("Drag me around")
                    .key("mb-drag")
                    .title("Draggable")
                    .open(*open)
                    .draggable(true)
                    .on_cancel(|o: &mut bool| *o = false)
                    .build(cx);
                col().padding(24.0).child(mb)
            },
            (900.0, 700.0),
        );
        let start = h.presented("mb-drag").expect("dialog rect").0;

        // Drag then cancel with Escape -> exact rollback, dialog stays open.
        h.drag_and_cancel_with_escape("mb-drag/header", (90.0, 40.0), 4);
        h.pump_frames(2, 1.0 / 60.0);
        let after_esc = h.presented("mb-drag").expect("dialog rect after esc").0;
        assert!(*h.state(), "cancelling drag must not close modal");
        assert!((after_esc[0] - start[0]).abs() < 1.5);
        assert!((after_esc[1] - start[1]).abs() < 1.5);

        // Committed drag moves dialog 1:1.
        h.drag_key("mb-drag/header", (80.0, 30.0), 4);
        h.pump_frames(2, 1.0 / 60.0);
        let after_drag = h.presented("mb-drag").expect("dialog rect after drag").0;
        assert!((after_drag[0] - (start[0] + 80.0)).abs() < 2.0);
        assert!((after_drag[1] - (start[1] + 30.0)).abs() < 2.0);
    }

    #[test]
    fn uncontrolled_message_box_toggles_and_cleans_store_on_close() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                let open_btn = Button::new("Launch")
                    .key("launch-uncontrolled")
                    .on_press_any(|_| {})
                    .build(cx);
                let store = cx.store().clone();
                let open_btn_2 = Button::new("Open Uncontrolled")
                    .key("open-unc")
                    .on_press_any(move |tx| {
                        store.set("", "mb-unc", MessageBoxOpenState(true));
                        tx.instant();
                    })
                    .build(cx);
                let mb = MessageBox::confirm("Uncontrolled body")
                    .key("mb-unc")
                    .build(cx);
                col().padding(16.0).child(open_btn).child(open_btn_2).child(mb)
            },
            (800.0, 600.0),
        );
        assert!(h.find("mb-unc").is_none());

        h.click_key("open-unc");
        h.pump_frames(3, 1.0 / 60.0);
        assert!(h.find("mb-unc").is_some());

        h.click_key("mb-unc/confirm");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("mb-unc").is_none());
        assert!(!h.animating());
    }
}
