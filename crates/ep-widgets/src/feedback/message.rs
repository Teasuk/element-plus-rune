//! Element Plus `2.14.10` `Message` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/message/`,
//! `.ref/element-plus/packages/theme-chalk/src/message.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/common/var.scss`.

use rune::{Anim, Curve, El, TextStyle, Transition, Tx, TxHandler, col, row, text};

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
    /// Optional custom icon overriding the default icon for `message_type`.
    pub icon: Option<IconSource>,
    /// Optional callback invoked when the message is dismissed.
    pub on_close: Option<TxHandler>,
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
            icon: None,
            on_close: None,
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
        self
    }

    /// Shows or hides the trailing close button.
    pub fn show_close(mut self, show_close: bool) -> Self {
        self.show_close = show_close;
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
        self
    }

    /// Sets the edge offset in logical points (clamped `>= 0.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = sanitize_offset(offset);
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
        self
    }

    /// Sets the initial repeat badge count (clamped `>= 1`).
    pub fn repeat_num(mut self, count: usize) -> Self {
        self.repeat_num = count.max(1);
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
        self.item.plain = plain;
        self
    }

    /// Shows or hides the trailing close button.
    pub fn show_close(mut self, show_close: bool) -> Self {
        self.item.show_close = show_close;
        self
    }

    /// Enables or disables centered content alignment.
    pub fn center(mut self, center: bool) -> Self {
        self.item.center = center;
        self
    }

    /// Sets the configured display duration in milliseconds (`0` = persistent).
    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.item.duration = duration_ms;
        self
    }

    /// Sets the viewport edge offset in logical points (clamped `>= 0.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.item.offset = sanitize_offset(offset);
        self
    }

    /// Sets the viewport [`MessagePlacement`].
    pub fn placement(mut self, placement: MessagePlacement) -> Self {
        self.item.placement = placement;
        self
    }

    /// Enables or disables grouping badge semantics when queued via [`MessageController`].
    pub fn grouping(mut self, grouping: bool) -> Self {
        self.item.grouping = grouping;
        self
    }

    /// Sets the repeat badge count (rendered when `> 1`).
    pub fn repeat_num(mut self, count: usize) -> Self {
        self.item.repeat_num = count.max(1);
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
        let ramp = self.item.message_type.ramp(theme);
        let (bg, border_color) = if self.item.plain {
            (theme.bg_color_overlay, theme.bg_color_overlay)
        } else {
            (ramp.light_9, ramp.light_8)
        };
        let fg = ramp.base;
        let aria_label = self
            .item
            .message
            .search_text()
            .filter(|s| !s.is_empty())
            .unwrap_or("Message")
            .to_owned();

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

        if theme.viewport_width > MESSAGE_EDGE_INSET_X * 2.0 {
            container = container.max_w(theme.viewport_width - MESSAGE_EDGE_INSET_X * 2.0);
        }

        if self.item.center {
            container = container.justify_center();
        }

        if self.item.plain {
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
        let mut content_el = self.item.message.render_text_with(cx, |s, _| {
            text(s.to_owned())
                .font(content_font)
                .color(fg)
                .min_w(0.0)
                .wrap()
        });
        if let Some(ref k) = self.item.key {
            content_el = content_el.key(format!("{k}/content"));
        }
        content_el = self
            .parts
            .apply_part(MessagePart::Content, content_el, theme);
        container = container.child(content_el);

        if self.item.show_close {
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

        if self.item.repeat_num > 1 {
            let mut badge = row()
                .pin(
                    None,
                    Some(MESSAGE_BADGE_OFFSET),
                    Some(MESSAGE_BADGE_OFFSET),
                    None,
                )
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
            container = container.child(badge);
        }

        container = apply_message_transition(container, self.item.placement, theme);
        container = self.parts.apply_part(MessagePart::Root, container, theme);
        self.parts.apply_root(container, theme)
    }

    /// Wraps this message in a non-blocking positioned overlay and emits it via
    /// [`UiCtx::push_message`] (top z-order tier).
    pub fn emit(self, cx: &UiCtx) {
        let placement = self.item.placement;
        let offset = sanitize_offset(self.item.offset);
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
    max: Option<usize>,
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
}

impl MessageController {
    /// Creates a controller bound to an explicit `(store, scope, key)`.
    pub fn new(store: WidgetStore, scope: impl Into<String>, key: impl Into<String>) -> Self {
        Self {
            store,
            scope: scope.into(),
            key: key.into(),
        }
    }

    /// Creates a controller sharing `cx.store()` and `cx.scope()` with the default queue key.
    pub fn for_ctx(cx: &UiCtx) -> Self {
        Self::new(cx.store().clone(), cx.scope(), MESSAGE_QUEUE_STORE_KEY)
    }

    /// Creates a controller sharing `cx.store()` and `cx.scope()` with a custom queue key.
    pub fn for_ctx_keyed(cx: &UiCtx, key: impl Into<String>) -> Self {
        Self::new(cx.store().clone(), cx.scope(), key)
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
                st.max = max;
            });
    }

    /// Enqueues `item` (or increments `repeat_num` when `grouping` matches an active plain-text
    /// message in the same placement). Returns the message ID, or `0` if capped by `max`.
    pub fn push(&self, mut item: MessageItem) -> u64 {
        let mut assigned_id = 0u64;
        self.store
            .update(&self.scope, &self.key, MessageQueueState::default, |st| {
                if item.grouping
                    && let Some(target_text) = item.message.as_text()
                    && let Some(existing) = st.items.iter_mut().find(|cur| {
                        cur.placement == item.placement && cur.message.as_text() == Some(target_text)
                    })
                {
                    existing.repeat_num = existing.repeat_num.saturating_add(1);
                    existing.message_type = item.message_type;
                    existing.plain = item.plain;
                    existing.show_close = item.show_close;
                    existing.center = item.center;
                    existing.duration = item.duration;
                    if item.icon.is_some() {
                        existing.icon = item.icon;
                    }
                    if item.on_close.is_some() {
                        existing.on_close = item.on_close;
                    }
                    assigned_id = existing.id;
                    return;
                }

                if let Some(limit) = st.max {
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
            let offset = sanitize_offset(group[0].offset);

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

    fn el_box(key: &'static str) -> El {
        rune::el().key(key)
    }
}
