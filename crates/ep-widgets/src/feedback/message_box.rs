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
    Color, Cursor, Drag, DragHandler, EditLens, El, Key, KeyEvent, KeyHandler, Phase, StateAccess,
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
use ep_tokens::types::{ComponentSize, ValidateStatus, Variant, hex, rgba};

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
type MessageWithActionsFn = Rc<dyn Fn(&UiCtx, MessageBoxActionHandlers) -> El>;

/// Action callbacks passed to [`MessageBox::message_with_actions`], mirroring
/// Element Plus `2.14.10` `({ confirm, cancel, close }) => VNode`.
#[derive(Clone)]
pub struct MessageBoxActionHandlers {
    /// Triggers validation (in Prompt mode) and confirms the dialog.
    pub confirm: TxHandler,
    /// Cancels and closes the dialog (`MessageBoxAction::Cancel`).
    pub cancel: TxHandler,
    /// Closes the dialog (`MessageBoxAction::Close` when `distinguish_cancel_and_close` is
    /// enabled, otherwise `MessageBoxAction::Cancel`).
    pub close: TxHandler,
}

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
    message_with_actions: Option<MessageWithActionsFn>,
    dangerously_use_html_string: bool,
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
            message_with_actions: None,
            dangerously_use_html_string: false,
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
        self.message_with_actions = None;
        self
    }

    /// Sets the body content to a pre-built custom [`El`] (`use-vnode`).
    pub fn message_el(mut self, el: El) -> Self {
        self.message = Some(Slot::el(el));
        self.message_with_actions = None;
        self
    }

    /// Sets a context-aware body builder closure (`(&UiCtx) -> El`) for dynamic custom VNodes.
    pub fn body_builder(mut self, f: impl Fn(&UiCtx) -> El + 'static) -> Self {
        self.message = Some(Slot::render(f));
        self.message_with_actions = None;
        self
    }

    /// Sets a custom body renderer receiving [`MessageBoxActionHandlers`] (`confirm`, `cancel`,
    /// `close`), mirroring Element Plus `2.14.10` `use-vnode-with-action-handlers`.
    pub fn message_with_actions(
        mut self,
        f: impl Fn(&UiCtx, MessageBoxActionHandlers) -> El + 'static,
    ) -> Self {
        self.message_with_actions = Some(Rc::new(f));
        self
    }

    /// Parses a safe HTML subset (`<strong>`/`<b>`, `<i>`/`<em>`, `<span style="color:...">`,
    /// `<p>`, `<br>`) when rendering text messages (`dangerouslyUseHTMLString`).
    ///
    /// Unknown tags are stripped and dangerous containers (`<script>`, `<style>`, `<iframe>`,
    /// `<object>`, `<embed>`, `<svg>`, `<noscript>`) including their body are dropped safely.
    pub fn dangerously_use_html_string(mut self, enabled: bool) -> Self {
        self.dangerously_use_html_string = enabled;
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
        let has_message = self.message.is_some() || self.message_with_actions.is_some();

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
            let msg_el_opt = if let Some(render_with_actions) = self.message_with_actions {
                Some(render_with_actions(
                    cx,
                    MessageBoxActionHandlers {
                        confirm: confirm_handler.clone(),
                        cancel: cancel_handler.clone(),
                        close: close_handler.clone(),
                    },
                ))
            } else if let Some(msg_slot) = self.message {
                let use_html = self.dangerously_use_html_string;
                let is_center = self.center;
                let msg_key = key.clone();
                Some(msg_slot.render_text_with(cx, |s, c| {
                    if use_html {
                        render_safe_html(&msg_key, s, is_center, c)
                    } else {
                        let t = c.theme();
                        let mut txt = text(s.to_owned())
                            .w_full()
                            .min_w(0.0)
                            .font(t.font_base())
                            .color(t.text_color_regular)
                            .wrap()
                            .selectable(true)
                            .selection_color(t.primary.base.alpha(0.22));
                        if is_center {
                            txt = txt.align(rune::Align::Center);
                        }
                        txt
                    }
                }))
            } else {
                None
            };
            if let Some(msg_el) = msg_el_opt {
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

#[derive(Clone, Debug, PartialEq)]
struct HtmlRun {
    text: String,
    bold: bool,
    italic: bool,
    color: Option<Color>,
}

fn render_safe_html(key: &str, html: &str, center: bool, cx: &UiCtx) -> El {
    let t = cx.theme();
    let mut lines = parse_safe_html(html);
    if lines.is_empty() {
        return text(String::new())
            .key(format!("{key}/html-empty"))
            .w_full()
            .min_w(0.0)
            .font(t.font_base())
            .color(t.text_color_regular);
    }

    let sel_color = t.primary.base.alpha(0.22);
    let build_run_text = |run: HtmlRun, node_key: String, wrap_full: bool| {
        let mut style = t.font_base();
        if run.bold {
            style.weight = t.font_weight_bold;
        }
        if run.italic {
            style = style.italic();
        }
        let fg = run.color.unwrap_or(t.text_color_regular);
        let mut txt = text(run.text)
            .key(node_key)
            .font(style)
            .color(fg)
            .selectable(true)
            .selection_color(sel_color);
        if wrap_full {
            txt = txt.w_full().min_w(0.0).wrap();
            if center {
                txt = txt.align(rune::Align::Center);
            }
        }
        txt
    };

    if lines.len() == 1 && lines[0].len() == 1 {
        let run = lines.remove(0).remove(0);
        return build_run_text(run, format!("{key}/html-0-0"), true);
    }

    let mut container = col().w_full().min_w(0.0).gap(4.0);
    for (li, mut line) in lines.into_iter().enumerate() {
        if line.is_empty() {
            container = container.child(
                el().key(format!("{key}/html-br-{li}"))
                    .h(t.font_size_base * t.line_height_sm),
            );
        } else if line.len() == 1 {
            let run = line.remove(0);
            container =
                container.child(build_run_text(run, format!("{key}/html-{li}-0"), true));
        } else {
            let mut line_row = row().w_full().min_w(0.0).flex_wrap().center_y();
            if center {
                line_row = line_row.justify_center();
            }
            for (ri, run) in line.into_iter().enumerate() {
                line_row = line_row.child(build_run_text(
                    run,
                    format!("{key}/html-{li}-{ri}"),
                    false,
                ));
            }
            container = container.child(line_row);
        }
    }
    container
}

fn parse_safe_html(input: &str) -> Vec<Vec<HtmlRun>> {
    let mut lines: Vec<Vec<HtmlRun>> = Vec::new();
    let mut current_line: Vec<HtmlRun> = Vec::new();
    let mut bold_depth: usize = 0;
    let mut italic_depth: usize = 0;
    let mut span_color_stack: Vec<Option<Color>> = Vec::new();
    let mut buf = String::new();

    let flush_buf = |buf: &mut String,
                     line: &mut Vec<HtmlRun>,
                     bold: usize,
                     italic: usize,
                     colors: &[Option<Color>]| {
        if !buf.is_empty() {
            let text = std::mem::take(buf);
            let is_bold = bold > 0;
            let is_italic = italic > 0;
            let color = colors.iter().rev().find_map(|c| *c);
            if let Some(last) = line.last_mut()
                && last.bold == is_bold
                && last.italic == is_italic
                && last.color == color
            {
                last.text.push_str(&text);
            } else {
                line.push(HtmlRun {
                    text,
                    bold: is_bold,
                    italic: is_italic,
                    color,
                });
            }
        }
    };

    let mut rest = input;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            decode_html_entities_into(rest, &mut buf);
            break;
        };
        if lt > 0 {
            decode_html_entities_into(&rest[..lt], &mut buf);
        }
        let after_lt = &rest[lt..];
        if after_lt.starts_with("<!--") {
            if let Some(end) = after_lt[4..].find("-->") {
                rest = &after_lt[4 + end + 3..];
                continue;
            }
            break;
        }
        let Some(gt_rel) = find_tag_end(&after_lt[1..]) else {
            buf.push('<');
            rest = &after_lt[1..];
            continue;
        };
        let tag_inner = &after_lt[1..1 + gt_rel];
        let next_rest = &after_lt[1 + gt_rel + 1..];
        let Some((is_closing, tag_name, attrs, is_self_closing)) = parse_tag_parts(tag_inner)
        else {
            if tag_inner.starts_with(|c: char| c.is_ascii_whitespace()) {
                buf.push('<');
                rest = &after_lt[1..];
            } else {
                rest = next_rest;
            }
            continue;
        };

        match tag_name.as_str() {
            "br" => {
                flush_buf(
                    &mut buf,
                    &mut current_line,
                    bold_depth,
                    italic_depth,
                    &span_color_stack,
                );
                lines.push(std::mem::take(&mut current_line));
            }
            "p" => {
                flush_buf(
                    &mut buf,
                    &mut current_line,
                    bold_depth,
                    italic_depth,
                    &span_color_stack,
                );
                if !current_line.is_empty() {
                    lines.push(std::mem::take(&mut current_line));
                }
            }
            "strong" | "b" => {
                flush_buf(
                    &mut buf,
                    &mut current_line,
                    bold_depth,
                    italic_depth,
                    &span_color_stack,
                );
                if is_closing {
                    bold_depth = bold_depth.saturating_sub(1);
                } else if !is_self_closing {
                    bold_depth += 1;
                }
            }
            "em" | "i" => {
                flush_buf(
                    &mut buf,
                    &mut current_line,
                    bold_depth,
                    italic_depth,
                    &span_color_stack,
                );
                if is_closing {
                    italic_depth = italic_depth.saturating_sub(1);
                } else if !is_self_closing {
                    italic_depth += 1;
                }
            }
            "span" => {
                flush_buf(
                    &mut buf,
                    &mut current_line,
                    bold_depth,
                    italic_depth,
                    &span_color_stack,
                );
                if is_closing {
                    let _ = span_color_stack.pop();
                } else if !is_self_closing {
                    span_color_stack.push(extract_style_color(attrs));
                }
            }
            _ => {
                if !is_closing
                    && !is_self_closing
                    && matches!(
                        tag_name.as_str(),
                        "script" | "style" | "iframe" | "object" | "embed" | "svg" | "noscript"
                    )
                {
                    if let Some(skip) = find_closing_raw_tag(next_rest, &tag_name) {
                        rest = &next_rest[skip..];
                    } else {
                        rest = "";
                    }
                    continue;
                }
            }
        }
        rest = next_rest;
    }

    flush_buf(
        &mut buf,
        &mut current_line,
        bold_depth,
        italic_depth,
        &span_color_stack,
    );
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    lines
}

fn find_tag_end(s: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (i, b) in s.bytes().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'>' => return Some(i),
            None => {}
        }
    }
    None
}

fn parse_tag_parts(inner: &str) -> Option<(bool, String, &str, bool)> {
    if inner.is_empty() || inner.starts_with(|c: char| c.is_ascii_whitespace()) {
        return None;
    }
    let (is_closing, body) = match inner.strip_prefix('/') {
        Some(rest) => (true, rest.trim_start()),
        None => (false, inner),
    };
    if body.is_empty() || body.starts_with('!') || body.starts_with('?') {
        return None;
    }
    let name_end = body
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_' && c != ':')
        .unwrap_or(body.len());
    if name_end == 0 {
        return None;
    }
    let tag_name = body[..name_end].to_ascii_lowercase();
    let rem = body[name_end..].trim();
    let (attrs, is_self_closing) = if !is_closing
        && let Some(trimmed) = rem.strip_suffix('/')
    {
        (trimmed.trim(), true)
    } else {
        (rem, false)
    };
    Some((is_closing, tag_name, attrs, is_self_closing))
}

fn find_closing_raw_tag(haystack: &str, tag_name: &str) -> Option<usize> {
    let lower = haystack.to_ascii_lowercase();
    let needle = format!("</{tag_name}");
    let mut offset = 0;
    while let Some(rel) = lower[offset..].find(&needle) {
        let start = offset + rel;
        let after = &lower[start + needle.len()..];
        if let Some(ch) = after.chars().next()
            && (ch == '>' || ch.is_ascii_whitespace())
        {
            if let Some(gt_rel) = after.find('>') {
                return Some(start + needle.len() + gt_rel + 1);
            }
            return Some(haystack.len());
        }
        offset = start + needle.len();
    }
    None
}

fn decode_html_entities_into(src: &str, out: &mut String) {
    let mut rest = src;
    while let Some(amp) = rest.find('&') {
        if amp > 0 {
            out.push_str(&rest[..amp]);
        }
        let after_amp = &rest[amp + 1..];
        let semi_pos = after_amp
            .bytes()
            .take(12)
            .position(|b| b == b';' || b.is_ascii_whitespace())
            .filter(|&i| after_amp.as_bytes()[i] == b';');
        if let Some(semi) = semi_pos {
            let entity = &after_amp[..semi];
            let decoded = match entity {
                "lt" => Some('<'),
                "gt" => Some('>'),
                "amp" => Some('&'),
                "quot" => Some('"'),
                "apos" | "#39" => Some('\''),
                "nbsp" => Some('\u{00A0}'),
                _ => {
                    if let Some(hex_num) =
                        entity.strip_prefix("#x").or_else(|| entity.strip_prefix("#X"))
                    {
                        u32::from_str_radix(hex_num, 16)
                            .ok()
                            .and_then(char::from_u32)
                    } else if let Some(dec_num) = entity.strip_prefix('#') {
                        dec_num.parse::<u32>().ok().and_then(char::from_u32)
                    } else {
                        None
                    }
                }
            };
            if let Some(ch) = decoded {
                out.push(ch);
                rest = &after_amp[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after_amp;
    }
    out.push_str(rest);
}

fn extract_style_color(attrs: &str) -> Option<Color> {
    let mut s = attrs.trim_start();
    let mut found = None;
    while !s.is_empty() {
        let name_end = s
            .find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '/')
            .unwrap_or(s.len());
        if name_end == 0 {
            let ch_len = s.chars().next().map_or(1, char::len_utf8);
            s = s[ch_len..].trim_start();
            continue;
        }
        let name = &s[..name_end];
        s = s[name_end..].trim_start();
        let value = if let Some(after_eq) = s.strip_prefix('=') {
            let v = after_eq.trim_start();
            if let Some(rest) = v.strip_prefix('"') {
                let end = rest.find('"').unwrap_or(rest.len());
                let val = &rest[..end];
                s = rest.get(end + 1..).unwrap_or("").trim_start();
                Some(val)
            } else if let Some(rest) = v.strip_prefix('\'') {
                let end = rest.find('\'').unwrap_or(rest.len());
                let val = &rest[..end];
                s = rest.get(end + 1..).unwrap_or("").trim_start();
                Some(val)
            } else {
                let end = v
                    .find(|c: char| c.is_ascii_whitespace())
                    .unwrap_or(v.len());
                let val = &v[..end];
                s = v[end..].trim_start();
                Some(val)
            }
        } else {
            None
        };
        if name.eq_ignore_ascii_case("style")
            && let Some(style_str) = value
        {
            for decl in style_str.split(';') {
                if let Some((prop, raw_val)) = decl.split_once(':')
                    && prop.trim().eq_ignore_ascii_case("color")
                {
                    let trimmed = raw_val.trim();
                    let cleaned = if let Some(idx) = trimmed.len().checked_sub(10)
                        && trimmed.is_char_boundary(idx)
                        && trimmed[idx..].eq_ignore_ascii_case("!important")
                    {
                        trimmed[..idx].trim()
                    } else {
                        trimmed
                    };
                    if let Some(c) = parse_css_color(cleaned) {
                        found = Some(c);
                    }
                }
            }
        }
    }
    found
}

fn parse_rgb_channel(raw: &str) -> Option<u8> {
    let v = raw.parse::<f32>().ok()?;
    if !v.is_finite() {
        return None;
    }
    Some(v.clamp(0.0, 255.0).round() as u8)
}

fn parse_css_color(raw: &str) -> Option<Color> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(hex_str) = s.strip_prefix('#') {
        return match hex_str.len() {
            3 => {
                let mut it = hex_str.chars();
                let r = it.next()?.to_digit(16)? as u8;
                let g = it.next()?.to_digit(16)? as u8;
                let b = it.next()?.to_digit(16)? as u8;
                Some(rgba(r * 17, g * 17, b * 17, 1.0))
            }
            6 => {
                if !hex_str.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                u32::from_str_radix(hex_str, 16).ok().map(hex)
            }
            8 => {
                if !hex_str.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return None;
                }
                let v = u32::from_str_radix(hex_str, 16).ok()?;
                let r = ((v >> 24) & 0xFF) as u8;
                let g = ((v >> 16) & 0xFF) as u8;
                let b = ((v >> 8) & 0xFF) as u8;
                let a = (v & 0xFF) as f32 / 255.0;
                Some(rgba(r, g, b, a))
            }
            _ => None,
        };
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let mut parts = inner.split(',').map(str::trim);
        let r = parse_rgb_channel(parts.next()?)?;
        let g = parse_rgb_channel(parts.next()?)?;
        let b = parse_rgb_channel(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }
        return Some(rgba(r, g, b, 1.0));
    }
    if let Some(inner) = s.strip_prefix("rgba(").and_then(|v| v.strip_suffix(')')) {
        let mut parts = inner.split(',').map(str::trim);
        let r = parse_rgb_channel(parts.next()?)?;
        let g = parse_rgb_channel(parts.next()?)?;
        let b = parse_rgb_channel(parts.next()?)?;
        let a = parts.next()?.parse::<f32>().ok()?;
        if !a.is_finite() || parts.next().is_some() {
            return None;
        }
        return Some(rgba(r, g, b, a.clamp(0.0, 1.0)));
    }
    Some(match s.as_str() {
        "black" => hex(0x000000),
        "white" => hex(0xFFFFFF),
        "red" => hex(0xFF0000),
        "green" => hex(0x008000),
        "blue" => hex(0x0000FF),
        "yellow" => hex(0xFFFF00),
        "cyan" | "aqua" => hex(0x00FFFF),
        "magenta" | "fuchsia" => hex(0xFF00FF),
        "teal" => hex(0x008080),
        "navy" => hex(0x000080),
        "maroon" => hex(0x800000),
        "olive" => hex(0x808000),
        "lime" => hex(0x00FF00),
        "purple" => hex(0x800080),
        "silver" => hex(0xC0C0C0),
        "gray" | "grey" => hex(0x808080),
        "darkgray" | "darkgrey" => hex(0xA9A9A9),
        "lightgray" | "lightgrey" => hex(0xD3D3D3),
        "orange" => hex(0xFFA500),
        "orangered" => hex(0xFF4500),
        "coral" => hex(0xFF7F50),
        "crimson" => hex(0xDC143C),
        "tomato" => hex(0xFF6347),
        "salmon" => hex(0xFA8072),
        "pink" => hex(0xFFC0CB),
        "gold" => hex(0xFFD700),
        "brown" => hex(0xA52A2A),
        "indigo" => hex(0x4B0082),
        "violet" => hex(0xEE82EE),
        "rebeccapurple" => hex(0x663399),
        "steelblue" => hex(0x4682B4),
        "dodgerblue" => hex(0x1E90FF),
        "transparent" => rgba(0, 0, 0, 0.0),
        _ => return None,
    })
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

    #[test]
    fn custom_icon_renders_in_message_box() {
        let mut h = RuneTestHarness::new(
            true,
            |open, cx| {
                let mb = MessageBox::confirm("It will permanently delete the file. Continue?")
                    .key("mb-custom-ic")
                    .title("Warning")
                    .warning()
                    .icon(&ep_primitives::core_icons::DELETE)
                    .open(*open)
                    .build(cx);
                col().padding(24.0).child(mb)
            },
            (800.0, 600.0),
        );
        h.assert_no_duplicate_keys();
        assert!(h.find("mb-custom-ic").is_some());
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.animating());
    }

    #[test]
    fn safe_html_parser_supports_subset_and_strips_unsafe_tags() {
        let lines = parse_safe_html("<strong>proxy is <i>HTML</i> string</strong>");
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].len(), 3);
        assert_eq!(lines[0][0].text, "proxy is ");
        assert!(lines[0][0].bold && !lines[0][0].italic);
        assert_eq!(lines[0][1].text, "HTML");
        assert!(lines[0][1].bold && lines[0][1].italic);
        assert_eq!(lines[0][2].text, " string");
        assert!(lines[0][2].bold && !lines[0][2].italic);

        let styled = parse_safe_html(
            "<p>A <span style=\"font-size:12px; color: teal\">B</span></p><p>C<br/>D</p>",
        );
        assert_eq!(styled.len(), 3);
        assert_eq!(styled[0][1].text, "B");
        assert_eq!(styled[0][1].color, Some(hex(0x008080)));
        assert_eq!(styled[1][0].text, "C");
        assert_eq!(styled[2][0].text, "D");

        let nested_color =
            parse_safe_html("<span style='color: #f00'>R<span style='color: rgb(0, 0, 255)'>B</span>R2</span>");
        assert_eq!(nested_color[0][0].color, Some(rgba(255, 0, 0, 1.0)));
        assert_eq!(nested_color[0][1].color, Some(rgba(0, 0, 255, 1.0)));
        assert_eq!(nested_color[0][2].color, Some(rgba(255, 0, 0, 1.0)));

        let sanitized = parse_safe_html(
            "<script>alert('xss')</script><style>.a{color:red}</style><iframe src=x>ifrm</iframe><object>obj</object><embed>emb</embed><svg><text>svgtxt</text></svg><noscript>nosc</noscript><img src=x onerror=alert(1)><a href=\"javascript:bad()\">safe</a>&amp;&lt;ok&gt;",
        );
        assert_eq!(sanitized.len(), 1);
        assert_eq!(sanitized[0].len(), 1);
        assert_eq!(sanitized[0][0].text, "safe&<ok>");

        let unclosed_script = parse_safe_html("before<script>alert(1)");
        assert_eq!(unclosed_script.len(), 1);
        assert_eq!(unclosed_script[0][0].text, "before");

        let mut h = RuneTestHarness::new(
            true,
            |open, cx| {
                let mb = MessageBox::alert("<strong>proxy is <i>HTML</i> string</strong>")
                    .key("mb-html")
                    .title("HTML String")
                    .dangerously_use_html_string(true)
                    .open(*open)
                    .build(cx);
                col().padding(24.0).child(mb)
            },
            (800.0, 600.0),
        );
        h.assert_no_duplicate_keys();
        let texts: Vec<String> = h.elements().into_iter().filter_map(|e| e.text).collect();
        assert!(texts.iter().any(|t| t == "proxy is "));
        assert!(texts.iter().any(|t| t == "HTML"));
        assert!(texts.iter().any(|t| t == " string"));
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.animating());
    }

    #[test]
    fn custom_el_and_body_builder_render_inside_modal() {
        let mut h = RuneTestHarness::new(
            (true, false),
            |(open_static, open_dyn), cx| {
                let static_mb = MessageBox::alert("")
                    .key("mb-vnode-static")
                    .title("Message")
                    .open(*open_static)
                    .message_el(
                        row()
                            .gap(4.0)
                            .child(text("Message can be "))
                            .child(text("VNode").color(hex(0x008080))),
                    )
                    .build(cx);
                let dyn_mb = MessageBox::alert("")
                    .key("mb-vnode-dyn")
                    .title("Dynamic")
                    .open(*open_dyn)
                    .body_builder(|c| {
                        text("Built via body_builder")
                            .key("mb-vnode-dyn-text")
                            .color(c.theme().primary.base)
                    })
                    .build(cx);
                col().padding(24.0).child(static_mb).child(dyn_mb)
            },
            (800.0, 600.0),
        );
        h.assert_no_duplicate_keys();
        let texts: Vec<String> = h.elements().into_iter().filter_map(|e| e.text).collect();
        assert!(texts.iter().any(|t| t == "VNode"));
        h.state_mut().0 = false;
        h.state_mut().1 = true;
        h.step(0.0);
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("mb-vnode-dyn-text").is_some());
        assert!(!h.animating());
    }

    #[test]
    fn message_with_actions_supports_interactive_body_and_escape_close() {
        #[derive(Default)]
        struct St {
            open: bool,
            force: bool,
            resolved: Option<(MessageBoxAction, bool)>,
        }
        let mut h = RuneTestHarness::new(
            St {
                open: true,
                force: false,
                resolved: None,
            },
            |s, cx| {
                let force = s.force;
                let mb = MessageBox::confirm("")
                    .key("mb-actions")
                    .title("Message")
                    .open(s.open)
                    .show_confirm_button(false)
                    .show_cancel_button(false)
                    .distinguish_cancel_and_close(true)
                    .message_with_actions(move |c, actions| {
                        col()
                            .gap(8.0)
                            .child(
                                Button::new(if force { "Force: ON" } else { "Force: OFF" })
                                    .key("mb-actions-toggle")
                                    .on_press(|st: &mut St| st.force = !st.force)
                                    .build(c),
                            )
                            .child(
                                row()
                                    .gap(8.0)
                                    .child(
                                        Button::new("Resolve")
                                            .key("mb-actions-resolve")
                                            .primary()
                                            .on_press_handler(actions.confirm)
                                            .build(c),
                                    )
                                    .child(
                                        Button::new("Reject")
                                            .key("mb-actions-reject")
                                            .danger()
                                            .on_press_handler(actions.cancel)
                                            .build(c),
                                    )
                                    .child(
                                        Button::new("Close")
                                            .key("mb-actions-close")
                                            .on_press_handler(actions.close)
                                            .build(c),
                                    ),
                            )
                    })
                    .on_action(|st: &mut St, act| {
                        st.resolved = Some((act, st.force));
                        st.open = false;
                    })
                    .build(cx);
                col().padding(24.0).child(mb)
            },
            (800.0, 600.0),
        );
        h.assert_no_duplicate_keys();
        assert!(h.find("mb-actions/confirm").is_none());
        assert!(h.find("mb-actions/cancel").is_none());

        // Toggle interactive control inside body, then click Resolve.
        h.click_key("mb-actions-toggle");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().force);
        h.click_key("mb-actions-resolve");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.state().open);
        assert_eq!(h.state().resolved, Some((MessageBoxAction::Confirm, true)));
        assert!(!h.animating());

        // Reopen and click Reject -> Cancel.
        h.state_mut().open = true;
        h.state_mut().resolved = None;
        h.pump_frames(2, 1.0 / 60.0);
        h.click_key("mb-actions-reject");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert_eq!(h.state().resolved, Some((MessageBoxAction::Cancel, true)));

        // Reopen and press Escape -> Close (distinguished).
        h.state_mut().open = true;
        h.state_mut().resolved = None;
        h.pump_frames(2, 1.0 / 60.0);
        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.state().open);
        assert_eq!(h.state().resolved, Some((MessageBoxAction::Close, true)));
        assert!(!h.animating());
    }
}
