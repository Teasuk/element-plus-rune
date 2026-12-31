//! Element Plus `2.14.10` `Message` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/message/`,
//! `.ref/element-plus/packages/theme-chalk/src/message.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/common/var.scss`.

use rune::{
    Anim, Color, Cursor, Curve, El, TextDecoration, TextStyle, Transition, Tx, TxHandler, col,
    row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CIRCLE_CLOSE_FILLED, INFO_FILLED, SUCCESS_FILLED, WARNING_FILLED,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CloseIconButton, EASE_IN_QUINT, EASE_OUT_QUINT, IconSource, PartModifiers, Slot,
};
use ep_primitives::store::WidgetStore;
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::{ElColorRamp, ElTheme};
use ep_tokens::types::{hex, parse_hex};

/// Default auto-close duration in milliseconds (`3000ms` per Element Plus `messageDefaults`).
pub const DEFAULT_MESSAGE_DURATION_MS: u64 = 3000;

/// Default distance from the viewport top/bottom edge in logical points (`16px`).
pub const DEFAULT_MESSAGE_OFFSET: f32 = 16.0;

/// Vertical spacing between stacked messages in the same placement group (`16px` per `instance.ts`).
pub const MESSAGE_STACK_GAP: f32 = 16.0;

/// Horizontal inset from left/right viewport edges for side-aligned placements (`16px`).
const MESSAGE_EDGE_INSET_X: f32 = 16.0;

const MESSAGE_ICON_SIZE: f32 = 16.0;
const MESSAGE_CLOSE_SIZE: f32 = 16.0;
const MESSAGE_CONTENT_GAP: f32 = 8.0;
const MESSAGE_ENTER_DURATION: f32 = 0.30;
const MESSAGE_EXIT_DURATION: f32 = 0.20;
const MESSAGE_ENTER_OFFSET_Y: f32 = 24.0;
const MESSAGE_BADGE_HEIGHT: f32 = 18.0;
const MESSAGE_BADGE_PADDING_X: f32 = 6.0;
const MESSAGE_BADGE_RADIUS: f32 = 10.0;
const MESSAGE_BADGE_OFFSET: f32 = -8.0;
const MESSAGE_QUEUE_STORE_KEY: &str = "__ep_message_queue";

/// Semantic message type matching Element Plus `messageTypes`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MessageType {
    Primary,
    Success,
    Warning,
    #[default]
    Info,
    Error,
}

impl MessageType {
    /// All 5 official Element Plus `2.14.10` message types in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Primary,
        Self::Success,
        Self::Warning,
        Self::Info,
        Self::Error,
    ];

    /// Canonical Element Plus type name (`"primary"`, `"success"`, `"warning"`, `"info"`, `"error"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Error => "error",
        }
    }

    /// Resolves the semantic color ramp from `theme`.
    pub fn ramp<'a>(self, theme: &'a ElTheme) -> &'a ElColorRamp {
        match self {
            Self::Primary => &theme.primary,
            Self::Success => &theme.success,
            Self::Warning => &theme.warning,
            Self::Info => &theme.info,
            Self::Error => &theme.error,
        }
    }

    /// Official Element Plus `TypeComponentsMap` icon for this message type.
    pub fn default_icon(self) -> &'static rune::Icon {
        match self {
            Self::Primary => &INFO_FILLED,
            Self::Success => &SUCCESS_FILLED,
            Self::Warning => &WARNING_FILLED,
            Self::Info => &INFO_FILLED,
            Self::Error => &CIRCLE_CLOSE_FILLED,
        }
    }
}

/// Viewport placement matching Element Plus `2.14.10` `messagePlacement`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MessagePlacement {
    #[default]
    Top,
    TopLeft,
    TopRight,
    Bottom,
    BottomLeft,
    BottomRight,
}

impl MessagePlacement {
    /// All 6 official Element Plus `2.14.10` message placements.
    pub const ALL: [Self; 6] = [
        Self::Top,
        Self::TopLeft,
        Self::TopRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// Canonical Element Plus placement string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::TopLeft => "top-left",
            Self::TopRight => "top-right",
            Self::Bottom => "bottom",
            Self::BottomLeft => "bottom-left",
            Self::BottomRight => "bottom-right",
        }
    }

    /// Returns `true` for bottom-anchored placements.
    pub const fn is_bottom(self) -> bool {
        matches!(self, Self::Bottom | Self::BottomLeft | Self::BottomRight)
    }

    /// Returns `true` for left-aligned placements.
    pub const fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }

    /// Returns `true` for right-aligned placements.
    pub const fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }
}

/// Semantic sub-parts of [`Message`] customizable via [`PartModifiers<MessagePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MessagePart {
    Root,
    Icon,
    Content,
    CloseButton,
    Badge,
}

/// A single message toast entry managed by [`MessageController`] or rendered via [`Message`].
#[derive(Clone)]
pub struct MessageItem {
    /// Unique identifier assigned by [`MessageController`] (`0` before insertion).
    pub id: u64,
    /// Optional explicit element key override.
    pub key: Option<String>,
    /// Text or custom [`Slot`] body content (mirrors `string | VNode`).
    pub message: Slot,
    /// Semantic type (`Primary`, `Success`, `Warning`, `Info`, `Error`).
    pub message_type: MessageType,
    /// Uses elevated overlay surface + light box shadow (`is-plain`).
    pub plain: bool,
    /// Displays an interactive close icon button (`CloseIconButton`).
    pub show_close: bool,
    /// Centers content horizontally inside the toast (`is-center`).
    pub center: bool,
    /// Auto-close delay in milliseconds (`0` disables auto-close).
    pub duration: u64,
    /// Distance from viewport edge in logical points (`16.0` default).
    pub offset: f32,
    /// Viewport placement corner/edge (`Top` default).
    pub placement: MessagePlacement,
    /// Merges repeated plain-text messages in the same placement into a badge count.
    pub grouping: bool,
    /// Repeat count displayed as a top-right badge when `> 1`.
    pub repeat_num: usize,
    /// Parses plain-text message content using the safe structured HTML-subset renderer
    /// (`<strong>`/`<b>`, `<i>`/`<em>`, `<span style="color:...">`, `<p>`, `<br>`, `<a href>`).
    pub dangerously_use_html_string: bool,
    /// Optional custom icon overriding the default icon for `message_type`.
    pub icon: Option<IconSource>,
    /// Optional callback invoked when the message is dismissed.
    pub on_close: Option<TxHandler>,
    plain_override: Option<bool>,
    show_close_override: Option<bool>,
    duration_override: Option<u64>,
    offset_override: Option<f32>,
    grouping_override: Option<bool>,
}

impl MessageItem {
    /// Creates an `Info` message item with Element Plus `2.14.10` defaults.
    pub fn new(message: impl Into<Slot>) -> Self {
        Self {
            id: 0,
            key: None,
            message: message.into(),
            message_type: MessageType::Info,
            plain: false,
            show_close: false,
            center: false,
            duration: DEFAULT_MESSAGE_DURATION_MS,
            offset: DEFAULT_MESSAGE_OFFSET,
            placement: MessagePlacement::Top,
            grouping: false,
            repeat_num: 1,
            dangerously_use_html_string: false,
            icon: None,
            on_close: None,
            plain_override: None,
            show_close_override: None,
            duration_override: None,
            offset_override: None,
            grouping_override: None,
        }
    }

    /// Shorthand for a [`MessageType::Primary`] item.
    pub fn primary(message: impl Into<Slot>) -> Self {
        Self::new(message).message_type(MessageType::Primary)
    }

    /// Shorthand for a [`MessageType::Success`] item.
    pub fn success(message: impl Into<Slot>) -> Self {
        Self::new(message).message_type(MessageType::Success)
    }

    /// Shorthand for a [`MessageType::Warning`] item.
    pub fn warning(message: impl Into<Slot>) -> Self {
        Self::new(message).message_type(MessageType::Warning)
    }

    /// Shorthand for a [`MessageType::Info`] item.
    pub fn info(message: impl Into<Slot>) -> Self {
        Self::new(message).message_type(MessageType::Info)
    }

    /// Shorthand for a [`MessageType::Error`] item.
    pub fn error(message: impl Into<Slot>) -> Self {
        Self::new(message).message_type(MessageType::Error)
    }

    /// Sets an explicit message ID.
    pub fn id(mut self, id: u64) -> Self {
        self.id = id;
        self
    }

    /// Sets an explicit element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`MessageType`].
    pub fn message_type(mut self, message_type: MessageType) -> Self {
        self.message_type = message_type;
        self
    }

    /// Enables or disables plain elevated styling (`is-plain`).
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self.plain_override = Some(plain);
        self
    }

    /// Shows or hides the trailing close button.
    pub fn show_close(mut self, show_close: bool) -> Self {
        self.show_close = show_close;
        self.show_close_override = Some(show_close);
        self
    }

    /// Enables or disables centered toast content.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Sets the configured display duration in milliseconds (`0` = persistent).
    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration = duration_ms;
        self.duration_override = Some(duration_ms);
        self
    }

    /// Sets the edge offset in logical points (clamped `>= 0.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        let off = sanitize_offset(offset);
        self.offset = off;
        self.offset_override = Some(off);
        self
    }

    /// Sets the viewport [`MessagePlacement`].
    pub fn placement(mut self, placement: MessagePlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Enables or disables grouping of identical plain-text messages in the same placement.
    pub fn grouping(mut self, grouping: bool) -> Self {
        self.grouping = grouping;
        self.grouping_override = Some(grouping);
        self
    }

    /// Sets the initial repeat badge count (clamped `>= 1`).
    pub fn repeat_num(mut self, count: usize) -> Self {
        self.repeat_num = count.max(1);
        self
    }

    /// Enables safe structured HTML-subset parsing for plain-text messages.
    pub fn dangerously_use_html_string(mut self, enabled: bool) -> Self {
        self.dangerously_use_html_string = enabled;
        self
    }

    /// Overrides the leading icon source.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Registers a typed state callback invoked when the message closes.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction callback invoked when the message closes.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked when the message closes.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the message closes.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }
}

/// Element Plus `Message` toast builder (`<el-message>`).
pub struct Message {
    item: MessageItem,
    parts: PartModifiers<MessagePart>,
}

impl Message {
    /// Creates an `Info` message toast builder.
    pub fn new(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::new(message))
    }

    /// Creates a toast builder from an existing [`MessageItem`].
    pub fn from_item(item: MessageItem) -> Self {
        Self {
            item,
            parts: PartModifiers::new(),
        }
    }

    /// Shorthand for a [`MessageType::Primary`] message.
    pub fn primary(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::primary(message))
    }

    /// Shorthand for a [`MessageType::Success`] message.
    pub fn success(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::success(message))
    }

    /// Shorthand for a [`MessageType::Warning`] message.
    pub fn warning(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::warning(message))
    }

    /// Shorthand for a [`MessageType::Info`] message.
    pub fn info(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::info(message))
    }

    /// Shorthand for a [`MessageType::Error`] message.
    pub fn error(message: impl Into<Slot>) -> Self {
        Self::from_item(MessageItem::error(message))
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.item.key = Some(key.into());
        self
    }

    /// Sets the semantic [`MessageType`].
    pub fn message_type(mut self, message_type: MessageType) -> Self {
        self.item.message_type = message_type;
        self
    }

    /// Enables or disables plain elevated styling (`is-plain`).
    pub fn plain(mut self, plain: bool) -> Self {
        self.item = self.item.plain(plain);
        self
    }

    /// Shows or hides the trailing close button.
    pub fn show_close(mut self, show_close: bool) -> Self {
        self.item = self.item.show_close(show_close);
        self
    }

    /// Enables or disables centered content alignment.
    pub fn center(mut self, center: bool) -> Self {
        self.item.center = center;
        self
    }

    /// Sets the configured display duration in milliseconds (`0` = persistent).
    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.item = self.item.duration(duration_ms);
        self
    }

    /// Sets the viewport edge offset in logical points (clamped `>= 0.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.item = self.item.offset(offset);
        self
    }

    /// Sets the viewport [`MessagePlacement`].
    pub fn placement(mut self, placement: MessagePlacement) -> Self {
        self.item.placement = placement;
        self
    }

    /// Enables or disables grouping badge semantics when queued via [`MessageController`].
    pub fn grouping(mut self, grouping: bool) -> Self {
        self.item = self.item.grouping(grouping);
        self
    }

    /// Sets the repeat badge count (rendered when `> 1`).
    pub fn repeat_num(mut self, count: usize) -> Self {
        self.item.repeat_num = count.max(1);
        self
    }

    /// Enables safe structured HTML-subset parsing for plain-text messages.
    pub fn dangerously_use_html_string(mut self, enabled: bool) -> Self {
        self.item.dangerously_use_html_string = enabled;
        self
    }

    /// Overrides the leading icon source.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.item.icon = Some(icon.into());
        self
    }

    /// Registers a typed state callback invoked when the message closes.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.item.on_close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction callback invoked when the message closes.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.item.on_close = Some(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked when the message closes.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.item.on_close = Some(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the message closes.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.item.on_close = Some(handler);
        self
    }

    /// Attaches a [`PartModifiers<MessagePart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<MessagePart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`MessagePart`].
    pub fn map_part(
        mut self,
        part: MessagePart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root toast element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `Message` card element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let msg_cfg = &theme.component_config.message;
        let plain = self
            .item
            .plain_override
            .or(msg_cfg.plain)
            .unwrap_or(self.item.plain);
        let show_close = self
            .item
            .show_close_override
            .or(msg_cfg.show_close)
            .unwrap_or(self.item.show_close);
        let ramp = self.item.message_type.ramp(theme);
        let (bg, border_color) = if plain {
            (theme.bg_color_overlay, theme.bg_color_overlay)
        } else {
            (ramp.light_9, ramp.light_8)
        };
        let fg = ramp.base;
        let parsed_html = if self.item.dangerously_use_html_string {
            self.item.message.as_text().map(parse_html_subset)
        } else {
            None
        };
        let aria_label = if let Some(ref blocks) = parsed_html {
            let plain_label = html_plain_text(blocks);
            if plain_label.is_empty() {
                "Message".to_owned()
            } else {
                plain_label
            }
        } else {
            self.item
                .message
                .search_text()
                .filter(|s| !s.is_empty())
                .unwrap_or("Message")
                .to_owned()
        };

        let mut container = row()
            .role("alert")
            .label(aria_label)
            .w_fit()
            .py(theme.components.message_padding_vertical)
            .px(theme.components.message_padding_horizontal)
            .gap(MESSAGE_CONTENT_GAP)
            .center_y()
            .radius(theme.border_radius_base)
            .fill(bg)
            .border(theme.border_width, border_color)
            .hit();

        let has_badge = self.item.repeat_num > 1;
        let badge_apron = if has_badge {
            -MESSAGE_BADGE_OFFSET
        } else {
            0.0
        };

        if theme.viewport_width > MESSAGE_EDGE_INSET_X * 2.0 + badge_apron {
            container = container
                .max_w(theme.viewport_width - MESSAGE_EDGE_INSET_X * 2.0 - badge_apron);
        }

        if self.item.center {
            container = container.justify_center();
        }

        if plain {
            container = theme.apply_shadow(container, &theme.box_shadow_light);
        }

        if let Some(ref k) = self.item.key {
            container = container.key(k.clone());
        }

        let icon_src = self
            .item
            .icon
            .unwrap_or_else(|| self.item.message_type.default_icon().into());
        let mut icon_el = ElIcon::new(icon_src)
            .size(MESSAGE_ICON_SIZE)
            .color(fg)
            .build(cx)
            .shrink_by(0.0);
        if let Some(ref k) = self.item.key {
            icon_el = icon_el.key(format!("{k}/icon"));
        }
        icon_el = self.parts.apply_part(MessagePart::Icon, icon_el, theme);
        container = container.child(icon_el);

        let content_font = TextStyle::new(theme.font_size_base, 400.0).lh(theme.font_size_base);
        let content_key = self.item.key.as_deref().map(|k| format!("{k}/content"));
        let mut content_el = if let Some(blocks) = parsed_html {
            render_html_blocks(&blocks, content_font, fg, theme, content_key.as_deref())
        } else {
            self.item.message.render_text_with(cx, |s, _| {
                text(s.to_owned())
                    .font(content_font)
                    .color(fg)
                    .min_w(0.0)
                    .wrap()
            })
        };
        if let Some(ck) = content_key {
            content_el = content_el.key(ck);
        }
        content_el = self
            .parts
            .apply_part(MessagePart::Content, content_el, theme);
        container = container.child(content_el);

        if show_close {
            let close_press = self
                .item
                .on_close
                .clone()
                .unwrap_or_else(|| TxHandler::any(|tx| tx.live_only()));
            let mut close_builder = CloseIconButton::new()
                .size(MESSAGE_CLOSE_SIZE)
                .icon_size(MESSAGE_CLOSE_SIZE)
                .icon_color(theme.text_color_placeholder)
                .hover_icon_color(theme.text_color_secondary)
                .no_hover_fill()
                .focusable(true)
                .on_press(close_press);
            if let Some(ref k) = self.item.key {
                close_builder = close_builder.key(format!("{k}/close"));
            }
            let close_btn = self.parts.apply_part(
                MessagePart::CloseButton,
                close_builder.build(cx).shrink_by(0.0),
                theme,
            );
            container = container.child(close_btn);
        }

        if let Some(escape_h) = self.item.on_close {
            container = container.on_escape_handler(escape_h);
        }

        container = self.parts.apply_part(MessagePart::Root, container, theme);

        let out = if has_badge {
            let mut badge = row()
                .pin(None, Some(0.0), Some(0.0), None)
                .h(MESSAGE_BADGE_HEIGHT)
                .min_w(MESSAGE_BADGE_HEIGHT)
                .px(MESSAGE_BADGE_PADDING_X)
                .center()
                .radius(MESSAGE_BADGE_RADIUS)
                .fill(ramp.base)
                .border(1.0, theme.bg_color)
                .inert()
                .child(
                    text(self.item.repeat_num.to_string())
                        .font(
                            theme
                                .font_tabular(theme.font_size_extra_small)
                                .lh(theme.font_size_extra_small),
                        )
                        .color(theme.color_white),
                );
            if let Some(ref k) = self.item.key {
                badge = badge.key(format!("{k}/badge"));
            }
            badge = self.parts.apply_part(MessagePart::Badge, badge, theme);

            let mut wrap = row()
                .w_fit()
                .pt(badge_apron)
                .pr(badge_apron)
                .child(container)
                .child(badge);
            if let Some(ref k) = self.item.key {
                wrap = wrap.key(format!("{k}/badge-wrap"));
            }
            wrap
        } else {
            container
        };

        let out = apply_message_transition(out, self.item.placement, theme);
        self.parts.apply_root(out, theme)
    }

    /// Wraps this message in a non-blocking positioned overlay and emits it via
    /// [`UiCtx::push_message`] (top z-order tier).
    pub fn emit(self, cx: &UiCtx) {
        let placement = self.item.placement;
        let offset = sanitize_offset(
            self.item
                .offset_override
                .or(cx.theme().component_config.message.offset)
                .unwrap_or(self.item.offset),
        );
        let wrapper_key = self.item.key.as_ref().map(|k| format!("{k}/wrap"));
        let card = self.build(cx);
        let mut stack = col().gap(MESSAGE_STACK_GAP).child(card);
        if let Some(wk) = wrapper_key {
            stack = stack.key(wk);
        }
        stack = position_stack(stack, placement, offset);
        cx.push_message(stack);
    }
}

#[derive(Clone)]
struct MessageQueueState {
    next_id: u64,
    items: Vec<MessageItem>,
    /// Explicit controller-level max override:
    /// - `None`: inherit `default_config.max`
    /// - `Some(None)`: explicitly unlimited (beats `default_config.max`)
    /// - `Some(Some(n))`: explicitly capped at `n`
    max: Option<Option<usize>>,
}

impl Default for MessageQueueState {
    fn default() -> Self {
        Self {
            next_id: 1,
            items: Vec::new(),
            max: None,
        }
    }
}

/// Instance-isolated, [`WidgetStore`]-backed queue controller for `Message` overlays
/// (zero `thread_local!` or global mutable state).
#[derive(Clone)]
pub struct MessageController {
    store: WidgetStore,
    scope: String,
    key: String,
    default_config: Option<ep_tokens::theme::MessageConfig>,
}

impl MessageController {
    /// Creates a controller bound to an explicit `(store, scope, key)`.
    pub fn new(store: WidgetStore, scope: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            store,
            scope: scope.into(),
            key: key.into(),
            default_config: None,
        }
    }

    /// Creates a controller sharing `cx.store()` and `cx.scope()` with the default queue key.
    pub fn for_ctx(cx: &UiCtx) -> Self {
        let mut ctrl = Self::new(cx.store().clone(), cx.scope(), MESSAGE_QUEUE_STORE_KEY);
        let cfg = &cx.theme().component_config.message;
        if !cfg.is_empty() {
            ctrl.default_config = Some(cfg.clone());
        }
        ctrl
    }

    /// Creates a controller sharing `cx.store()` and `cx.scope()` with a custom queue key.
    pub fn for_ctx_keyed(cx: &UiCtx, key: impl Into<String>) -> Self {
        let mut ctrl = Self::new(cx.store().clone(), cx.scope(), key);
        let cfg = &cx.theme().component_config.message;
        if !cfg.is_empty() {
            ctrl.default_config = Some(cfg.clone());
        }
        ctrl
    }

    /// Backing [`WidgetStore`] handle.
    pub fn store(&self) -> &WidgetStore {
        &self.store
    }

    /// Scope path in the backing [`WidgetStore`].
    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// Storage key in the backing [`WidgetStore`].
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Configures the maximum concurrent messages per placement (`None` = unlimited).
    pub fn with_max(self, max: Option<usize>) -> Self {
        self.set_max(max);
        self
    }

    /// Updates the maximum concurrent messages per placement (`None` = unlimited).
    pub fn set_max(&self, max: Option<usize>) {
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                st.max = Some(max);
            });
    }

    /// Enqueues `item` (or increments `repeat_num` when `grouping` matches an active plain-text
    /// message in the same placement). Returns the message ID, or `0` if capped by `max`.
    pub fn push(&self, mut item: MessageItem) -> u64 {
        let cfg = self.default_config.as_ref();
        let effective_grouping = item
            .grouping_override
            .or(cfg.and_then(|c| c.grouping))
            .unwrap_or(item.grouping);
        let cfg_max = cfg.and_then(|c| c.max);
        if item.duration_override.is_none()
            && let Some(dur) = cfg.and_then(|c| c.duration_ms)
        {
            item.duration = dur;
        }
        if item.offset_override.is_none()
            && let Some(off) = cfg.and_then(|c| c.offset)
        {
            item.offset = sanitize_offset(off);
        }
        if item.plain_override.is_none()
            && let Some(plain) = cfg.and_then(|c| c.plain)
        {
            item.plain = plain;
        }
        if item.show_close_override.is_none()
            && let Some(show_close) = cfg.and_then(|c| c.show_close)
        {
            item.show_close = show_close;
        }
        if item.grouping_override.is_none()
            && let Some(grouping) = cfg.and_then(|c| c.grouping)
        {
            item.grouping = grouping;
        }

        let mut assigned_id = 0u64;
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                if effective_grouping
                    && let Some(target_text) = item.message.as_text()
                    && let Some(existing) = st.items.iter_mut().find(|cur| {
                        cur.placement == item.placement && cur.message.as_text() == Some(target_text)
                    })
                {
                    existing.repeat_num = existing.repeat_num.saturating_add(1);
                    existing.message_type = item.message_type;
                    existing.plain = item.plain;
                    existing.plain_override = item.plain_override;
                    existing.show_close = item.show_close;
                    existing.show_close_override = item.show_close_override;
                    existing.center = item.center;
                    existing.duration = item.duration;
                    existing.duration_override = item.duration_override;
                    existing.dangerously_use_html_string = item.dangerously_use_html_string;
                    if item.icon.is_some() {
                        existing.icon = item.icon;
                    }
                    if item.on_close.is_some() {
                        existing.on_close = item.on_close;
                    }
                    assigned_id = existing.id;
                    return;
                }

                if let Some(limit) = st.max.unwrap_or(cfg_max) {
                    let count_in_placement = st
                        .items
                        .iter()
                        .filter(|cur| cur.placement == item.placement)
                        .count();
                    if count_in_placement >= limit {
                        assigned_id = 0;
                        return;
                    }
                }

                let id = if item.id != 0 {
                    if item.id >= st.next_id {
                        st.next_id = item.id.saturating_add(1);
                    }
                    item.id
                } else {
                    let id = st.next_id;
                    st.next_id = st.next_id.saturating_add(1);
                    id
                };
                item.id = id;
                item.repeat_num = item.repeat_num.max(1);
                item.offset = sanitize_offset(item.offset);
                st.items.push(item);
                assigned_id = id;
            });
        assigned_id
    }

    /// Removes and returns the queued message with `id`, if present.
    pub fn dismiss(&self, id: u64) -> Option<MessageItem> {
        dismiss_in_store(&self.store, &self.scope, &self.key, id)
    }

    /// Clears all queued messages across every placement.
    pub fn close_all(&self) {
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                st.items.clear();
            });
    }

    /// Closes all queued messages matching `message_type`.
    pub fn close_all_of_type(&self, message_type: MessageType) {
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                st.items.retain(|cur| cur.message_type != message_type);
            });
    }

    /// Closes all queued messages anchored at `placement`.
    pub fn close_all_by_placement(&self, placement: MessagePlacement) {
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                st.items.retain(|cur| cur.placement != placement);
            });
    }

    /// Returns a cloned snapshot of queued messages (also keeps the store entry alive across GC).
    pub fn items(&self) -> Vec<MessageItem> {
        self.store
            .read_with::<MessageQueueState, _>(&self.scope, &self.key, |st| st.items.clone())
            .unwrap_or_default()
    }

    /// Number of currently queued messages across all placements.
    pub fn len(&self) -> usize {
        self.store
            .read_with::<MessageQueueState, _>(&self.scope, &self.key, |st| st.items.len())
            .unwrap_or(0)
    }

    /// Returns `true` when no messages are queued.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a state-erased [`TxHandler`] that enqueues a freshly constructed [`MessageItem`].
    pub fn build_handler(&self, factory: impl Fn() -> MessageItem + 'static) -> TxHandler {
        let ctrl = self.clone();
        TxHandler::any(move |_tx| {
            let _ = ctrl.push(factory());
        })
    }

    /// Returns a state-erased [`TxHandler`] that dismisses all queued messages.
    pub fn build_dismiss_all_handler(&self) -> TxHandler {
        let ctrl = self.clone();
        TxHandler::any(move |_tx| {
            ctrl.close_all();
        })
    }

    /// Builds all queued messages grouped by [`MessagePlacement`] and emits each placement stack
    /// via [`UiCtx::push_message`] (top z-order tier). Returns without emitting when empty so
    /// idle pages stay at 0 FPS.
    pub fn emit_all(&self, cx: &UiCtx) {
        let items = self.items();
        if items.is_empty() {
            return;
        }

        for placement in MessagePlacement::ALL {
            let group: Vec<MessageItem> = items
                .iter()
                .filter(|item| item.placement == placement)
                .cloned()
                .collect();
            if group.is_empty() {
                continue;
            }
            let offset = sanitize_offset(
                group[0]
                    .offset_override
                    .or(cx.theme().component_config.message.offset)
                    .unwrap_or(group[0].offset),
            );

            let ordered: Vec<MessageItem> = if placement.is_bottom() {
                group.into_iter().rev().collect()
            } else {
                group
            };

            let mut stack = col()
                .key(format!("{}/stack-{}", self.key, placement.as_str()))
                .gap(MESSAGE_STACK_GAP);

            for mut item in ordered {
                let item_id = item.id;
                let item_key = item
                    .key
                    .take()
                    .unwrap_or_else(|| format!("{}/item-{item_id}", self.key));
                let user_on_close = item.on_close.take();
                let store_cb = self.store.clone();
                let scope_cb = self.scope.clone();
                let key_cb = self.key.clone();
                let composed_close = TxHandler::from_erased(move |s, tx| {
                    let _ = dismiss_in_store(&store_cb, &scope_cb, &key_cb, item_id);
                    if let Some(h) = &user_on_close {
                        h.call(s, tx);
                    }
                });
                item.key = Some(item_key);
                item.on_close = Some(composed_close);
                stack = stack.child(Message::from_item(item).build(cx));
            }

            stack = position_stack(stack, placement, offset);
            cx.push_message(stack);
        }
    }
}

fn sanitize_offset(offset: f32) -> f32 {
    if offset.is_finite() {
        offset.max(0.0)
    } else {
        DEFAULT_MESSAGE_OFFSET
    }
}

fn dismiss_in_store(store: &WidgetStore, scope: &str, key: &str, id: u64) -> Option<MessageItem> {
    let mut removed = None;
    store.update(scope, key, MessageQueueState::default, |st| {
        if let Some(idx) = st.items.iter().position(|item| item.id == id) {
            removed = Some(st.items.remove(idx));
        }
    });
    removed
}

fn position_stack(stack: El, placement: MessagePlacement, offset: f32) -> El {
    let pinned = if placement.is_bottom() {
        stack.pin(
            Some(MESSAGE_EDGE_INSET_X),
            None,
            Some(MESSAGE_EDGE_INSET_X),
            Some(offset),
        )
    } else {
        stack.pin(
            Some(MESSAGE_EDGE_INSET_X),
            Some(offset),
            Some(MESSAGE_EDGE_INSET_X),
            None,
        )
    };
    if placement.is_left() {
        pinned.items_start()
    } else if placement.is_right() {
        pinned.items_end()
    } else {
        pinned.items_center()
    }
}

fn apply_message_transition(el: El, placement: MessagePlacement, theme: &ElTheme) -> El {
    if !theme.motion {
        return el
            .transition(Transition::none())
            .transition_motion(Anim::INSTANT, Anim::INSTANT);
    }
    let enter_y = if placement.is_bottom() {
        MESSAGE_ENTER_OFFSET_Y
    } else {
        -MESSAGE_ENTER_OFFSET_Y
    };
    let tr = Transition::offset(0.0, enter_y).combined(Transition::opacity());
    el.transition(tr).transition_motion(
        Curve::tween(MESSAGE_ENTER_DURATION, EASE_OUT_QUINT),
        Curve::tween(MESSAGE_EXIT_DURATION, EASE_IN_QUINT),
    )
}

#[derive(Clone, Debug, Default, PartialEq)]
struct HtmlSpanStyle {
    bold: bool,
    italic: bool,
    color: Option<Color>,
    /// `None` = not a link; `Some("")` = link with unsafe/missing href; `Some(url)` = safe href.
    link_href: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct HtmlSpan {
    text: String,
    style: HtmlSpanStyle,
}

/// Parses a safe HTML subset into paragraph/line blocks of styled spans.
/// Supports `<strong>`/`<b>`, `<i>`/`<em>`, `<span style="color:...">`,
/// `<p>`, `<br>`, `<a href="...">`, strips unknown tags safely, decodes
/// common HTML entities, and drops dangerous containers (`<script>`,
/// `<style>`, `<iframe>`, `<object>`, `<embed>`, `<svg>`, `<noscript>`)
/// along with their contents.
fn parse_html_subset(input: &str) -> Vec<Vec<HtmlSpan>> {
    let mut lines: Vec<Vec<HtmlSpan>> = Vec::new();
    let mut current_line: Vec<HtmlSpan> = Vec::new();
    let mut style_stack: Vec<(String, HtmlSpanStyle)> = Vec::new();
    let mut cur_style = HtmlSpanStyle::default();
    let mut rest = input;

    let push_text = |line: &mut Vec<HtmlSpan>, raw: &str, style: &HtmlSpanStyle| {
        if raw.is_empty() {
            return;
        }
        let decoded = decode_html_entities(raw);
        if decoded.is_empty() {
            return;
        }
        if let Some(last) = line.last_mut()
            && last.style == *style
        {
            last.text.push_str(&decoded);
        } else {
            line.push(HtmlSpan {
                text: decoded,
                style: style.clone(),
            });
        }
    };

    while let Some(lt) = rest.find('<') {
        push_text(&mut current_line, &rest[..lt], &cur_style);
        let after_lt = &rest[lt + 1..];

        // HTML comment: <!-- ... -->
        if let Some(comment_body) = after_lt.strip_prefix("!--") {
            if let Some(end) = comment_body.find("-->") {
                rest = &comment_body[end + 3..];
            } else {
                rest = "";
            }
            continue;
        }

        // Only treat `<` as a tag when followed by ASCII letter or `/`.
        let first_char = after_lt.chars().next();
        if !matches!(first_char, Some(c) if c.is_ascii_alphabetic() || c == '/') {
            push_text(&mut current_line, "<", &cur_style);
            rest = after_lt;
            continue;
        }

        let Some(gt) = find_tag_end(after_lt) else {
            push_text(&mut current_line, "<", &cur_style);
            rest = after_lt;
            continue;
        };

        let raw_tag = after_lt[..gt].trim();
        rest = &after_lt[gt + 1..];

        if let Some(close_name_raw) = raw_tag.strip_prefix('/') {
            let close_name = close_name_raw
                .split(|c: char| c.is_ascii_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if close_name == "p" {
                if !current_line.is_empty() {
                    lines.push(std::mem::take(&mut current_line));
                }
            } else if let Some(idx) = style_stack.iter().rposition(|(t, _)| t == &close_name) {
                let (_, prev_style) = style_stack.swap_remove(idx);
                style_stack.truncate(idx);
                cur_style = prev_style;
            }
            continue;
        }

        let trimmed_no_slash = raw_tag.trim_end();
        let (tag_body, self_closing) = match trimmed_no_slash.strip_suffix('/') {
            Some(stripped) => (stripped, true),
            None => (trimmed_no_slash, false),
        };
        let split_at = tag_body
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(tag_body.len());
        let tag_name = tag_body[..split_at].to_ascii_lowercase();
        let raw_attrs = &tag_body[split_at..];

        if is_drop_content_tag(&tag_name) {
            if !self_closing {
                rest = skip_until_closing_tag(rest, &tag_name);
            }
            continue;
        }

        match tag_name.as_str() {
            "br" => {
                lines.push(std::mem::take(&mut current_line));
            }
            "p" => {
                if !current_line.is_empty() {
                    lines.push(std::mem::take(&mut current_line));
                }
            }
            "strong" | "b" if !self_closing => {
                style_stack.push((tag_name, cur_style.clone()));
                cur_style.bold = true;
            }
            "i" | "em" if !self_closing => {
                style_stack.push((tag_name, cur_style.clone()));
                cur_style.italic = true;
            }
            "span" if !self_closing => {
                style_stack.push((tag_name, cur_style.clone()));
                if let Some(style_attr) = extract_attr(raw_attrs, "style")
                    && let Some(c) = parse_css_style_color(&style_attr)
                {
                    cur_style.color = Some(c);
                }
            }
            "a" if !self_closing => {
                style_stack.push((tag_name, cur_style.clone()));
                let safe_href = extract_attr(raw_attrs, "href")
                    .and_then(|h| sanitize_href(&h))
                    .unwrap_or_default();
                cur_style.link_href = Some(safe_href);
            }
            _ => {
                // Unknown tag: strip tag wrapper safely, keep inner text.
            }
        }
    }

    push_text(&mut current_line, rest, &cur_style);
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

fn is_drop_content_tag(tag_lower: &str) -> bool {
    matches!(
        tag_lower,
        "script" | "style" | "iframe" | "object" | "embed" | "svg" | "noscript"
    )
}

fn find_tag_end(s: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (idx, ch) in s.char_indices() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '>' => return Some(idx),
                _ => {}
            },
        }
    }
    None
}

fn skip_until_closing_tag<'a>(mut input: &'a str, tag_lower: &str) -> &'a str {
    while let Some(pos) = input.find("</") {
        let after_slash = &input[pos + 2..];
        if after_slash.len() >= tag_lower.len()
            && after_slash.is_char_boundary(tag_lower.len())
            && after_slash[..tag_lower.len()].eq_ignore_ascii_case(tag_lower)
        {
            let rest = &after_slash[tag_lower.len()..];
            let mut chars = rest.chars();
            if matches!(
                chars.next(),
                Some('>') | Some(' ') | Some('\t') | Some('\n') | Some('\r') | Some('/')
            ) && let Some(gt) = rest.find('>')
            {
                return &rest[gt + 1..];
            }
        }
        input = after_slash;
    }
    ""
}

fn extract_attr(raw_attrs: &str, name: &str) -> Option<String> {
    let mut rest = raw_attrs;
    while !rest.is_empty() {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let name_end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len());
        if name_end == 0 {
            let step = rest.chars().next().map_or(1, char::len_utf8);
            rest = &rest[step..];
            continue;
        }
        let attr_name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        let val = if let Some(after_eq) = rest.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            if let Some(quoted) = after_eq.strip_prefix('"') {
                let end = quoted.find('"').unwrap_or(quoted.len());
                rest = if end < quoted.len() {
                    &quoted[end + 1..]
                } else {
                    ""
                };
                &quoted[..end]
            } else if let Some(quoted) = after_eq.strip_prefix('\'') {
                let end = quoted.find('\'').unwrap_or(quoted.len());
                rest = if end < quoted.len() {
                    &quoted[end + 1..]
                } else {
                    ""
                };
                &quoted[..end]
            } else {
                let end = after_eq
                    .find(|c: char| c.is_ascii_whitespace())
                    .unwrap_or(after_eq.len());
                rest = &after_eq[end..];
                &after_eq[..end]
            }
        } else {
            ""
        };
        if attr_name.eq_ignore_ascii_case(name) {
            return Some(decode_html_entities(val));
        }
    }
    None
}

fn sanitize_href(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Strip ASCII whitespace/control bytes before scheme checks to block obfuscated schemes.
    let compact: String = trimmed
        .bytes()
        .filter(|b| *b > 0x20 && *b != 0x7F)
        .map(|b| (b as char).to_ascii_lowercase())
        .collect();
    if compact.starts_with("http://")
        || compact.starts_with("https://")
        || compact.starts_with("mailto:")
        || compact.starts_with('#')
    {
        return Some(trimmed.to_owned());
    }
    if compact.contains(':') {
        // Reject javascript:, vbscript:, data:, and any other explicit unknown scheme.
        return None;
    }
    Some(trimmed.to_owned())
}

fn parse_css_style_color(style_attr: &str) -> Option<Color> {
    let mut found = None;
    for decl in style_attr.split(';') {
        let Some((prop, value)) = decl.split_once(':') else {
            continue;
        };
        if prop.trim().eq_ignore_ascii_case("color")
            && let Some(c) = parse_css_color(value.trim())
        {
            found = Some(c);
        }
    }
    found
}

fn parse_css_color(raw: &str) -> Option<Color> {
    let s = raw.trim();
    if s.starts_with('#') {
        return parse_hex(s);
    }
    let color = match s.to_ascii_lowercase().as_str() {
        "black" => hex(0x000000),
        "silver" => hex(0xC0C0C0),
        "gray" | "grey" => hex(0x808080),
        "white" => hex(0xFFFFFF),
        "maroon" => hex(0x800000),
        "red" => hex(0xFF0000),
        "purple" => hex(0x800080),
        "fuchsia" | "magenta" => hex(0xFF00FF),
        "green" => hex(0x008000),
        "lime" => hex(0x00FF00),
        "olive" => hex(0x808000),
        "yellow" => hex(0xFFFF00),
        "navy" => hex(0x000080),
        "blue" => hex(0x0000FF),
        "teal" => hex(0x008080),
        "aqua" | "cyan" => hex(0x00FFFF),
        "orange" => hex(0xFFA500),
        "pink" => hex(0xFFC0CB),
        "brown" => hex(0xA52A2A),
        "gold" => hex(0xFFD700),
        "coral" => hex(0xFF7F50),
        "crimson" => hex(0xDC143C),
        "indigo" => hex(0x4B0082),
        "violet" => hex(0xEE82EE),
        "tomato" => hex(0xFF6347),
        "steelblue" => hex(0x4682B4),
        "darkgreen" => hex(0x006400),
        "darkblue" => hex(0x00008B),
        "darkred" => hex(0x8B0000),
        "darkgray" | "darkgrey" => hex(0xA9A9A9),
        "lightgray" | "lightgrey" => hex(0xD3D3D3),
        "lightblue" => hex(0xADD8E6),
        "lightgreen" => hex(0x90EE90),
        "rebeccapurple" => hex(0x663399),
        "slategray" | "slategrey" => hex(0x708090),
        "darkslategray" | "darkslategrey" => hex(0x2F4F4F),
        "transparent" => Color::TRANSPARENT,
        _ => return None,
    };
    Some(color)
}

fn decode_html_entities(input: &str) -> String {
    if !input.contains('&') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';')
            && semi <= 12
        {
            let entity = &after[..semi];
            let decoded = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                _ => {
                    if let Some(hex_num) = entity
                        .strip_prefix("#x")
                        .or_else(|| entity.strip_prefix("#X"))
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
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn html_plain_text(blocks: &[Vec<HtmlSpan>]) -> String {
    let mut out = String::new();
    for (line_idx, line) in blocks.iter().enumerate() {
        if line_idx > 0 && !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        for span in line {
            out.push_str(&span.text);
        }
    }
    out
}

fn render_html_span(
    span: &HtmlSpan,
    content_font: TextStyle,
    fg: Color,
    theme: &ElTheme,
    key: Option<String>,
) -> El {
    let mut font = content_font;
    if span.style.bold {
        font.weight = theme.font_weight_bold;
    }
    if span.style.italic {
        font = font.italic();
    }
    let color = span.style.color.unwrap_or_else(|| {
        if span.style.link_href.is_some() {
            theme.primary.base
        } else {
            fg
        }
    });
    let mut el = text(span.text.clone()).font(font).color(color);
    if let Some(ref href) = span.style.link_href {
        if !span.text.is_empty() {
            el = el
                .role("link")
                .text_decoration(TextDecoration::underline(0..span.text.len()))
                .cursor(Cursor::Pointer);
        }
        if !href.is_empty() {
            el = el.help(href.clone());
        }
    }
    if let Some(k) = key {
        el = el.key(k);
    }
    el
}

fn render_html_blocks(
    blocks: &[Vec<HtmlSpan>],
    content_font: TextStyle,
    fg: Color,
    theme: &ElTheme,
    base_key: Option<&str>,
) -> El {
    if blocks.is_empty() {
        return text("").font(content_font).color(fg).min_w(0.0);
    }
    if blocks.len() == 1 {
        let line = &blocks[0];
        if line.is_empty() {
            return text("").font(content_font).color(fg).min_w(0.0);
        }
        if line.len() == 1 {
            return render_html_span(&line[0], content_font, fg, theme, None)
                .min_w(0.0)
                .wrap();
        }
        let mut r = row().flex_wrap().center_y().min_w(0.0);
        for (idx, span) in line.iter().enumerate() {
            let k = base_key.map(|bk| format!("{bk}/span-{idx}"));
            r = r.child(render_html_span(span, content_font, fg, theme, k));
        }
        return r;
    }

    let mut c = col().gap(4.0).min_w(0.0);
    for (line_idx, line) in blocks.iter().enumerate() {
        let line_el = if line.is_empty() {
            col()
                .h((theme.font_size_base * 0.5).max(4.0))
                .min_w(0.0)
        } else if line.len() == 1 {
            render_html_span(&line[0], content_font, fg, theme, None)
                .min_w(0.0)
                .wrap()
        } else {
            let mut r = row().flex_wrap().center_y().min_w(0.0);
            for (span_idx, span) in line.iter().enumerate() {
                let k = base_key.map(|bk| format!("{bk}/line-{line_idx}/span-{span_idx}"));
                r = r.child(render_html_span(span, content_font, fg, theme, k));
            }
            r
        };
        let line_el = match base_key {
            Some(bk) => line_el.key(format!("{bk}/line-{line_idx}")),
            None => line_el,
        };
        c = c.child(line_el);
    }
    c
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    use super::*;

    #[test]
    fn all_types_light_and_dark_match_theme_chalk_tokens() {
        for dark in [false, true] {
            let cfg = ThemeConfig {
                dark,
                ..ThemeConfig::default()
            };
            let theme = ElTheme::from_config(&cfg);
            let h = RuneTestHarness::with_config(
                (),
                |_, cx| {
                    let mut root = col().gap(8.0).padding(16.0);
                    for ty in MessageType::ALL {
                        root = root
                            .child(
                                Message::new(format!("{} normal", ty.as_str()))
                                    .key(format!("msg-{}", ty.as_str()))
                                    .message_type(ty)
                                    .build(cx),
                            )
                            .child(
                                Message::new(format!("{} plain", ty.as_str()))
                                    .key(format!("msg-plain-{}", ty.as_str()))
                                    .message_type(ty)
                                    .plain(true)
                                    .build(cx),
                            );
                    }
                    root
                },
                (480.0, 600.0),
                cfg,
                ElLocale::en_us(),
            );
            h.assert_no_duplicate_keys();
            let els = h.elements();
            for ty in MessageType::ALL {
                let ramp = ty.ramp(&theme);
                let normal = els
                    .iter()
                    .find(|e| e.key.as_deref() == Some(&format!("msg-{}", ty.as_str())))
                    .expect("normal message present");
                assert_eq!(normal.fill, ramp.light_9);
                let plain = els
                    .iter()
                    .find(|e| e.key.as_deref() == Some(&format!("msg-plain-{}", ty.as_str())))
                    .expect("plain message present");
                assert_eq!(plain.fill, theme.bg_color_overlay);
            }
        }
    }

    #[test]
    fn show_close_uses_locale_label_fires_callback_and_avoids_sticky_focus() {
        let mut h = RuneTestHarness::with_config(
            0usize,
            |_, cx| {
                col().padding(20.0).child(
                    Message::success("Saved")
                        .key("closable-msg")
                        .show_close(true)
                        .on_close(|count: &mut usize| *count += 1)
                        .build(cx),
                )
            },
            (360.0, 120.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let en_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("closable-msg/close"))
            .and_then(|e| e.label);
        assert_eq!(en_label.as_deref(), Some("Close"));

        h.click_key("closable-msg/close");
        assert_eq!(*h.state(), 1);
        h.assert_no_sticky_mouse_focus();

        h.set_locale(ElLocale::zh_cn());
        let zh_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("closable-msg/close"))
            .and_then(|e| e.label);
        assert_eq!(zh_label.as_deref(), Some("关闭"));

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn controller_grouping_dismiss_max_and_store_isolation() {
        let store_a = WidgetStore::new();
        let store_b = WidgetStore::new();
        let ctrl_a = MessageController::new(store_a, "scope-a", "q").with_max(Some(2));
        let ctrl_b = MessageController::new(store_b, "scope-b", "q");

        let id1 = ctrl_a.push(MessageItem::success("Saved").grouping(true));
        let id2 = ctrl_a.push(MessageItem::warning("Saved").grouping(true));
        assert_eq!(id1, id2);
        assert_eq!(ctrl_a.len(), 1);
        assert_eq!(ctrl_a.items()[0].repeat_num, 2);
        assert_eq!(ctrl_a.items()[0].message_type, MessageType::Warning);

        // Custom slot messages are never grouped.
        let id3 = ctrl_a.push(MessageItem::info(Slot::render(|_| text("VNode"))).grouping(true));
        assert_ne!(id3, 0);
        assert_eq!(ctrl_a.len(), 2);

        // Third distinct item at same placement is rejected by max = 2.
        assert_eq!(ctrl_a.push(MessageItem::error("Overflow")), 0);
        // Different placement has its own cap.
        let id_bottom =
            ctrl_a.push(MessageItem::info("Bottom note").placement(MessagePlacement::Bottom));
        assert_ne!(id_bottom, 0);

        // Store isolation: store_b remains completely empty.
        assert!(ctrl_b.is_empty());

        ctrl_a.close_all_by_placement(MessagePlacement::Bottom);
        assert_eq!(ctrl_a.len(), 2);
        ctrl_a.close_all_of_type(MessageType::Warning);
        assert_eq!(ctrl_a.len(), 1);
        ctrl_a.close_all();
        assert!(ctrl_a.is_empty());
    }

    #[test]
    fn controller_emits_top_tier_overlay_and_stays_idle() {
        let mut h = RuneTestHarness::new(
            0usize,
            |clicks, cx| {
                let ctrl = MessageController::for_ctx(cx);
                let push_handler = ctrl.build_handler(|| {
                    MessageItem::success("Queued toast")
                        .show_close(true)
                        .grouping(true)
                        .offset(24.0)
                });
                cx.push_popup(
                    el_box("tier-popup")
                        .pin(Some(40.0), Some(10.0), None, None)
                        .size(120.0, 60.0),
                );
                cx.push_modal(
                    el_box("tier-modal")
                        .pin(Some(40.0), Some(10.0), None, None)
                        .size(120.0, 60.0),
                );
                cx.push_notification(
                    el_box("tier-notif")
                        .pin(Some(40.0), Some(10.0), None, None)
                        .size(120.0, 60.0),
                );
                ctrl.emit_all(cx);

                col()
                    .w_full()
                    .h_full()
                    .padding(16.0)
                    .gap(12.0)
                    .justify_end()
                    .child(
                        row()
                            .key("trigger-btn")
                            .w(120.0)
                            .h(32.0)
                            .center()
                            .on_press(push_handler)
                            .child(text("Trigger")),
                    )
                    .child(
                        row()
                            .key("bg-btn")
                            .w(120.0)
                            .h(32.0)
                            .center()
                            .on_press(|c: &mut usize| *c += 1)
                            .child(text(format!("BG {clicks}"))),
                    )
            },
            (480.0, 320.0),
        );
        h.assert_no_duplicate_keys();
        // Empty queue stays at 0 FPS idle.
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        // Clicking trigger twice groups into repeat_num = 2 badge.
        h.click_key("trigger-btn");
        h.click_key("trigger-btn");
        h.pump_until_idle(1.0 / 60.0, 60);
        h.assert_no_duplicate_keys();

        let els = h.elements();
        let stack_idx = els
            .iter()
            .position(|e| e.key.as_deref() == Some("__ep_message_queue/stack-top"))
            .expect("message stack mounted");
        let notif_idx = els
            .iter()
            .position(|e| e.key.as_deref() == Some("tier-notif"))
            .expect("notification mounted");
        assert!(
            stack_idx > notif_idx,
            "message tier must composite above notifications"
        );
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("__ep_message_queue/item-1/badge"))
        );

        // Background button stays clickable while message overlay is visible.
        h.click_key("bg-btn");
        assert_eq!(*h.state(), 1);

        // Dismiss via close button.
        h.click_key("__ep_message_queue/item-1/close");
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(
            !h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("__ep_message_queue/item-1"))
        );
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn reduced_motion_and_centered_placements_stay_clean() {
        let cfg = ThemeConfig {
            seed: ep_tokens::theme::ElSeedToken {
                motion: false,
                ..ep_tokens::theme::ElSeedToken::default()
            },
            ..ThemeConfig::default()
        };
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                let ctrl = MessageController::for_ctx(cx);
                if ctrl.is_empty() {
                    let _ = ctrl.push(
                        MessageItem::primary("Centered top")
                            .center(true)
                            .placement(MessagePlacement::Top)
                            .offset(20.0),
                    );
                    let _ = ctrl.push(
                        MessageItem::error("Bottom right")
                            .placement(MessagePlacement::BottomRight)
                            .offset(18.0),
                    );
                }
                ctrl.emit_all(cx);
                col().w_full().h_full()
            },
            (500.0, 320.0),
            cfg,
            ElLocale::en_us(),
        );
        h.assert_no_duplicate_keys();
        let top_rect = h.presented("__ep_message_queue/item-1").unwrap().0;
        let br_rect = h.presented("__ep_message_queue/item-2").unwrap().0;
        let top_cx = top_rect[0] + top_rect[2] * 0.5;
        assert!(
            (top_cx - 250.0).abs() < 2.0,
            "top message should be horizontally centered, got center_x={top_cx}"
        );
        assert!(
            (top_rect[1] - 20.0).abs() < 2.0,
            "top message offset should be 20px, got {}",
            top_rect[1]
        );
        assert!(
            br_rect[0] + br_rect[2] > 475.0 && br_rect[1] + br_rect[3] > 295.0,
            "bottom-right message should anchor near bottom-right corner: {br_rect:?}"
        );
        h.pump_until_idle(1.0 / 60.0, 4);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn html_subset_parser_supports_safe_formatting_and_strips_xss() {
        // Basic nested formatting matching official raw-html.vue.
        let blocks = parse_html_subset("<strong>This is <i>HTML</i> string</strong>");
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].len(), 3);
        assert_eq!(blocks[0][0].text, "This is ");
        assert!(blocks[0][0].style.bold && !blocks[0][0].style.italic);
        assert_eq!(blocks[0][1].text, "HTML");
        assert!(blocks[0][1].style.bold && blocks[0][1].style.italic);
        assert_eq!(blocks[0][2].text, " string");
        assert!(blocks[0][2].style.bold && !blocks[0][2].style.italic);
        assert_eq!(html_plain_text(&blocks), "This is HTML string");

        // Named and hex colors on <span style="color:...">; background-color ignored.
        let color_blocks = parse_html_subset(
            r#"<span style="color: teal">Teal</span> <span style="background-color: red; color: #ff5500">Hex</span> <span style='color: #0f0'>Short</span>"#,
        );
        assert_eq!(color_blocks.len(), 1);
        assert_eq!(color_blocks[0][0].style.color, Some(hex(0x008080)));
        assert_eq!(color_blocks[0][2].style.color, Some(hex(0xFF5500)));
        assert_eq!(color_blocks[0][4].style.color, Some(hex(0x00FF00)));

        // Paragraphs, line breaks, and case-insensitive tags + quoted '>' inside attributes.
        let para_blocks = parse_html_subset(
            r#"<P>First</P><p><B title="a > b">Second</B><br/>Third</p>"#,
        );
        assert_eq!(para_blocks.len(), 3);
        assert_eq!(para_blocks[0][0].text, "First");
        assert_eq!(para_blocks[1][0].text, "Second");
        assert!(para_blocks[1][0].style.bold);
        assert_eq!(para_blocks[2][0].text, "Third");

        // Links keep safe hrefs and neutralize unsafe schemes.
        let link_blocks = parse_html_subset(
            r#"<a href="https://element-plus.org">Docs</a> <a href="  JaVaScRiPt:alert(1)">Bad</a>"#,
        );
        assert_eq!(
            link_blocks[0][0].style.link_href.as_deref(),
            Some("https://element-plus.org")
        );
        assert_eq!(link_blocks[0][2].style.link_href.as_deref(), Some(""));

        // Unknown tags stripped keeping inner text; comments and dangerous containers dropped.
        let safe_blocks = parse_html_subset(
            r#"Safe <!-- comment --><div>in <em>div</em></div><script>alert('xss')</script><style>body{display:none}</style><img src=x onerror=alert(1)> &amp; &lt;ok&gt;"#,
        );
        let plain = html_plain_text(&safe_blocks);
        assert!(plain.contains("Safe in div"));
        assert!(plain.contains("& <ok>"));
        assert!(!plain.contains("alert"));
        assert!(!plain.contains("script"));
        assert!(!plain.contains("display:none"));
        assert!(!plain.contains("comment"));
        assert!(!plain.contains("onerror"));

        // Unclosed <script> drops to EOF without leaking payload.
        let unclosed = parse_html_subset("Prefix <script>evil()");
        assert_eq!(html_plain_text(&unclosed), "Prefix ");
    }

    #[test]
    fn dangerously_use_html_string_renders_styled_spans_without_raw_tags() {
        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().padding(16.0).gap(8.0).child(
                    Message::info("<strong>This is <i>HTML</i> string</strong>")
                        .key("raw-html-msg")
                        .dangerously_use_html_string(true)
                        .build(cx),
                )
            },
            (480.0, 160.0),
        );
        h.assert_no_duplicate_keys();
        let els = h.elements();
        let root = els
            .iter()
            .find(|e| e.key.as_deref() == Some("raw-html-msg"))
            .expect("raw-html message mounted");
        assert_eq!(root.label.as_deref(), Some("This is HTML string"));
        assert!(
            els.iter()
                .any(|e| e.key.as_deref() == Some("raw-html-msg/content/span-1")),
            "expected nested italic span key"
        );
    }

    #[test]
    fn set_max_none_overrides_config_provider_cap_to_unlimited() {
        let store = WidgetStore::new();
        let theme = ep_tokens::ConfigProvider::new()
            .message_config(ep_tokens::theme::MessageConfig::new().max(1))
            .resolve();
        let cx = UiCtx::new(
            theme,
            ep_tokens::ElLocale::en_us(),
            store,
            std::rc::Rc::new(ep_primitives::host::NoopHost),
        );

        let ctrl = MessageController::for_ctx_keyed(&cx, "msg-cap-override");
        assert_ne!(ctrl.push(MessageItem::info("first")), 0);
        assert_eq!(
            ctrl.push(MessageItem::info("second")),
            0,
            "inherited ConfigProvider max=1 must cap second message"
        );

        ctrl.set_max(None);
        assert_ne!(
            ctrl.push(MessageItem::info("second-unlimited")),
            0,
            "explicit set_max(None) must override ConfigProvider cap to unlimited"
        );
        assert_ne!(
            ctrl.push(MessageItem::info("third-unlimited")),
            0,
            "queue must remain unlimited after set_max(None)"
        );
    }

    fn el_box(key: &'static str) -> El {
        rune::el().key(key)
    }
}
