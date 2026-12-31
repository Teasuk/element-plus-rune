//! Element Plus `2.14.10` `Notification` and `NotificationController` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/notification/` and
//! `.ref/element-plus/packages/theme-chalk/src/notification.scss`.

use rune::{
    Anim, Color, Cursor, Curve, El, TextStyle, Transition, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CIRCLE_CLOSE_FILLED, INFO_FILLED, SUCCESS_FILLED, WARNING_FILLED,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CloseIconButton, EASE_IN_QUINT, EASE_OUT_QUINT, IconSource, POPUP_EXIT_DURATION,
    POPUP_SLIDE_DURATION, PartModifiers, Slot,
};
use ep_primitives::store::WidgetStore;
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::ElTheme;

/// Official Element Plus notification card width (`--el-notification-width: 330px`).
pub const DEFAULT_NOTIFICATION_WIDTH: f32 = 330.0;

/// Official Element Plus edge offset (`left: 16px` / `right: 16px`, base top/bottom `16px`).
pub const DEFAULT_NOTIFICATION_EDGE_OFFSET: f32 = 16.0;

/// Official Element Plus vertical gap between stacked notifications (`GAP_SIZE = 16`).
pub const DEFAULT_NOTIFICATION_GAP: f32 = 16.0;

/// Official Element Plus default auto-close duration (`4500ms`; `0` disables auto-close).
pub const DEFAULT_NOTIFICATION_DURATION_MS: u64 = 4500;

/// Corner placement matching Element Plus `NotificationProps['position']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NotificationPosition {
    #[default]
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

impl NotificationPosition {
    /// All four official corner placements in canonical order.
    pub const ALL: [Self; 4] = [
        Self::TopRight,
        Self::BottomRight,
        Self::BottomLeft,
        Self::TopLeft,
    ];

    /// Returns `true` when anchored to the right viewport edge.
    #[inline]
    pub const fn is_right(self) -> bool {
        matches!(self, Self::TopRight | Self::BottomRight)
    }

    /// Returns `true` when anchored to the top viewport edge.
    #[inline]
    pub const fn is_top(self) -> bool {
        matches!(self, Self::TopRight | Self::TopLeft)
    }

    /// Official Element Plus string token for this position.
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TopRight => "top-right",
            Self::TopLeft => "top-left",
            Self::BottomRight => "bottom-right",
            Self::BottomLeft => "bottom-left",
        }
    }
}

/// Semantic notification type matching Element Plus `NotificationProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NotificationType {
    #[default]
    None,
    Primary,
    Success,
    Warning,
    Info,
    Error,
}

impl NotificationType {
    /// Official typed semantic variants matching Element Plus `notificationTypes`.
    pub const ALL: [Self; 5] = [
        Self::Primary,
        Self::Success,
        Self::Warning,
        Self::Info,
        Self::Error,
    ];

    /// Official Element Plus string token for this type (`""` for [`Self::None`]).
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Error => "error",
        }
    }
}

/// Semantic sub-parts of [`Notification`] customizable via [`PartModifiers<NotificationPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotificationPart {
    Root,
    Icon,
    Group,
    Title,
    Content,
    Close,
}

/// Configuration for a notification item managed by [`NotificationController`].
#[derive(Clone)]
pub struct NotificationOptions {
    pub key: Option<String>,
    pub title: String,
    pub message: Slot,
    pub notification_type: NotificationType,
    pub position: NotificationPosition,
    pub offset: f32,
    pub duration_ms: u64,
    pub show_close: bool,
    pub icon: Option<IconSource>,
    pub close_icon: Option<IconSource>,
    pub on_close: Option<TxHandler>,
    pub on_click: Option<TxHandler>,
    pub parts: PartModifiers<NotificationPart>,
}

impl Default for NotificationOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl NotificationOptions {
    /// Creates default notification options (`show_close = true`, `duration_ms = 4500`, `TopRight`).
    pub fn new() -> Self {
        Self {
            key: None,
            title: String::new(),
            message: Slot::default(),
            notification_type: NotificationType::None,
            position: NotificationPosition::TopRight,
            offset: 0.0,
            duration_ms: DEFAULT_NOTIFICATION_DURATION_MS,
            show_close: true,
            icon: None,
            close_icon: None,
            on_close: None,
            on_click: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn message(mut self, message: impl Into<Slot>) -> Self {
        self.message = message.into();
        self
    }

    pub fn notification_type(mut self, ty: NotificationType) -> Self {
        self.notification_type = ty;
        self
    }

    pub fn primary(mut self) -> Self {
        self.notification_type = NotificationType::Primary;
        self
    }

    pub fn success(mut self) -> Self {
        self.notification_type = NotificationType::Success;
        self
    }

    pub fn warning(mut self) -> Self {
        self.notification_type = NotificationType::Warning;
        self
    }

    pub fn info(mut self) -> Self {
        self.notification_type = NotificationType::Info;
        self
    }

    pub fn error(mut self) -> Self {
        self.notification_type = NotificationType::Error;
        self
    }

    pub fn position(mut self, position: NotificationPosition) -> Self {
        self.position = position;
        self
    }

    /// Extra vertical offset (px) from the anchored top or bottom edge.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() { offset } else { 0.0 };
        self
    }

    /// Auto-close duration metadata in milliseconds (`0` indicates persistent notification).
    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Whether to render the top-right close button (defaults to `true`).
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Custom leading icon. Overridden by semantic `notification_type` when non-[`NotificationType::None`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Custom close button icon (defaults to official `Close`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(f));
        self
    }

    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close = Some(TxHandler::any(f));
        self
    }

    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_click = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_click_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_click = Some(TxHandler::any(f));
        self
    }

    pub fn on_click_handler(mut self, handler: TxHandler) -> Self {
        self.on_click = Some(handler);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<NotificationPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }
}

/// Element Plus `Notification` builder (`<el-notification>`).
///
/// Emits the positioned notification overlay into `OverlayTier::Notification` via
/// [`UiCtx::push_notification`] and returns a zero-size inert layout anchor.
pub struct Notification {
    options: NotificationOptions,
    visible: Option<bool>,
}

impl Default for Notification {
    fn default() -> Self {
        Self::new()
    }
}

impl Notification {
    /// Creates a new notification builder (`show_close = true`, `TopRight`, `duration_ms = 4500`).
    pub fn new() -> Self {
        Self {
            options: NotificationOptions::new(),
            visible: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.options = self.options.key(key);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.options = self.options.title(title);
        self
    }

    pub fn message(mut self, message: impl Into<Slot>) -> Self {
        self.options = self.options.message(message);
        self
    }

    pub fn notification_type(mut self, ty: NotificationType) -> Self {
        self.options = self.options.notification_type(ty);
        self
    }

    pub fn primary(mut self) -> Self {
        self.options = self.options.primary();
        self
    }

    pub fn success(mut self) -> Self {
        self.options = self.options.success();
        self
    }

    pub fn warning(mut self) -> Self {
        self.options = self.options.warning();
        self
    }

    pub fn info(mut self) -> Self {
        self.options = self.options.info();
        self
    }

    pub fn error(mut self) -> Self {
        self.options = self.options.error();
        self
    }

    pub fn position(mut self, position: NotificationPosition) -> Self {
        self.options = self.options.position(position);
        self
    }

    /// Extra vertical offset (px) from the anchored top or bottom edge.
    pub fn offset(mut self, offset: f32) -> Self {
        self.options = self.options.offset(offset);
        self
    }

    /// Auto-close duration metadata in milliseconds (`0` disables auto-close).
    pub fn duration(mut self, duration_ms: u64) -> Self {
        self.options = self.options.duration(duration_ms);
        self
    }

    /// Whether to display the close button (defaults to `true`).
    pub fn show_close(mut self, show: bool) -> Self {
        self.options = self.options.show_close(show);
        self
    }

    /// Custom leading icon. Overridden by semantic `notification_type` when non-[`NotificationType::None`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.options = self.options.icon(icon);
        self
    }

    /// Custom close icon (defaults to official `Close`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.options = self.options.close_icon(icon);
        self
    }

    /// Controlled visibility override. When omitted on a keyed notification, dismissal falls
    /// back to `cx.store()`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.options = self.options.on_close(f);
        self
    }

    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.options = self.options.on_close_tx(f);
        self
    }

    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.options = self.options.on_close_any(f);
        self
    }

    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.options = self.options.on_close_handler(handler);
        self
    }

    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.options = self.options.on_click(f);
        self
    }

    pub fn on_click_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.options = self.options.on_click_any(f);
        self
    }

    pub fn on_click_handler(mut self, handler: TxHandler) -> Self {
        self.options = self.options.on_click_handler(handler);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<NotificationPart>) -> Self {
        self.options = self.options.parts(parts);
        self
    }

    /// Emits this notification overlay via [`UiCtx::push_notification`] and returns a zero-size
    /// inert anchor element.
    pub fn build(self, cx: &UiCtx) -> El {
        let store_key = self.options.key.clone();
        let is_open = match (self.visible, store_key.as_deref()) {
            (Some(v), _) => v,
            (None, Some(k)) => cx.store().resolve_state(cx.scope(), k, None, || true),
            (None, None) => true,
        };

        if !is_open {
            return zero_anchor();
        }

        let position = self.options.position;
        let offset = self.options.offset;
        let user_on_close = self.options.on_close.clone();

        let close_handler = match (store_key.clone(), self.visible) {
            (Some(k), None) => {
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                Some(TxHandler::from_erased(move |mut s, tx| {
                    store.set(&scope, &k, false);
                    if let Some(ref h) = user_on_close {
                        h.call(s.reborrow(), tx);
                    }
                }))
            }
            _ => user_on_close,
        };

        let card_key = store_key.unwrap_or_else(|| "ep-notification".to_owned());
        let card = build_notification_card(self.options, &card_key, close_handler, cx);
        let stack = build_corner_stack(
            format!("{card_key}/stack"),
            position,
            offset,
            vec![card],
            cx.theme(),
        );
        cx.push_notification(stack);
        zero_anchor()
    }
}

#[derive(Clone)]
struct NotificationEntry {
    id: u64,
    options: NotificationOptions,
}

#[derive(Clone)]
struct NotificationQueueState {
    next_id: u64,
    items: Vec<NotificationEntry>,
}

impl Default for NotificationQueueState {
    fn default() -> Self {
        Self {
            next_id: 1,
            items: Vec::new(),
        }
    }
}

/// Instance-isolated, [`WidgetStore`]-backed notification queue controller (zero `thread_local!`).
///
/// Clone freely into button `on_press` or `TxHandler` closures; call [`Self::build`] once per
/// frame inside `view()` to emit all active corner stacks via [`UiCtx::push_notification`].
#[derive(Clone)]
pub struct NotificationController {
    store: WidgetStore,
    scope: String,
    key: String,
}

impl NotificationController {
    /// Creates a controller backed by `store` under root scope `""` and `key`.
    pub fn new(store: WidgetStore, key: impl Into<String>) -> Self {
        Self {
            store,
            scope: String::new(),
            key: key.into(),
        }
    }

    /// Creates a controller bound to `cx.store()`, `cx.scope()`, and `key`.
    pub fn from_ctx(cx: &UiCtx, key: impl Into<String>) -> Self {
        Self {
            store: cx.store().clone(),
            scope: cx.scope().to_owned(),
            key: key.into(),
        }
    }

    /// Overrides the `WidgetStore` scope used by this controller.
    pub fn with_scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = scope.into();
        self
    }

    /// Enqueues a notification and returns its assigned id.
    pub fn open(&self, options: NotificationOptions) -> u64 {
        let mut assigned_id = 0;
        let _ = self.store.update(
            &self.scope,
            &self.key,
            NotificationQueueState::default,
            |state| {
                assigned_id = state.next_id;
                state.next_id = state.next_id.saturating_add(1);
                state.items.push(NotificationEntry {
                    id: assigned_id,
                    options,
                });
            },
        );
        assigned_id
    }

    /// Shorthand for opening a neutral notification.
    pub fn notify(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(NotificationOptions::new().title(title).message(message))
    }

    /// Shorthand for opening a `primary` notification.
    pub fn primary(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(
            NotificationOptions::new()
                .title(title)
                .message(message)
                .primary(),
        )
    }

    /// Shorthand for opening a `success` notification.
    pub fn success(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(
            NotificationOptions::new()
                .title(title)
                .message(message)
                .success(),
        )
    }

    /// Shorthand for opening a `warning` notification.
    pub fn warning(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(
            NotificationOptions::new()
                .title(title)
                .message(message)
                .warning(),
        )
    }

    /// Shorthand for opening an `info` notification.
    pub fn info(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(
            NotificationOptions::new()
                .title(title)
                .message(message)
                .info(),
        )
    }

    /// Shorthand for opening an `error` notification.
    pub fn error(&self, title: impl Into<String>, message: impl Into<Slot>) -> u64 {
        self.open(
            NotificationOptions::new()
                .title(title)
                .message(message)
                .error(),
        )
    }

    /// Dismisses a notification by id, returning `true` if it was present.
    pub fn close(&self, id: u64) -> bool {
        remove_entry_from_store(&self.store, &self.scope, &self.key, id)
    }

    /// Dismisses all active notifications across all four corners.
    pub fn close_all(&self) {
        let _ = self.store.update(
            &self.scope,
            &self.key,
            NotificationQueueState::default,
            |state| {
                state.items.clear();
            },
        );
    }

    /// Number of active notifications currently queued.
    pub fn len(&self) -> usize {
        self.store
            .read_with::<NotificationQueueState, usize>(&self.scope, &self.key, |s| s.items.len())
            .unwrap_or(0)
    }

    /// Returns `true` when no notifications are currently active.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Snapshot of active notification ids in insertion order.
    pub fn active_ids(&self) -> Vec<u64> {
        self.store
            .read_with::<NotificationQueueState, Vec<u64>>(&self.scope, &self.key, |s| {
                s.items.iter().map(|entry| entry.id).collect()
            })
            .unwrap_or_default()
    }

    /// Emits active corner notification stacks via [`UiCtx::push_notification`] and returns a
    /// zero-size inert anchor element.
    pub fn build(&self, cx: &UiCtx) -> El {
        let state = self
            .store
            .get_or_insert_with(&self.scope, &self.key, NotificationQueueState::default);
        if state.items.is_empty() {
            return zero_anchor();
        }

        for pos in NotificationPosition::ALL {
            let mut entries: Vec<NotificationEntry> = state
                .items
                .iter()
                .filter(|entry| entry.options.position == pos)
                .cloned()
                .collect();
            if entries.is_empty() {
                continue;
            }
            // Bottom stacks grow upward so the oldest item anchors nearest the bottom edge.
            if !pos.is_top() {
                entries.reverse();
            }

            let cards = entries
                .into_iter()
                .map(|entry| {
                    let id = entry.id;
                    let card_key = entry
                        .options
                        .key
                        .clone()
                        .unwrap_or_else(|| format!("{}/item-{id}", self.key));
                    let extra_offset = entry.options.offset.max(0.0);
                    let store_close = self.store.clone();
                    let scope_close = self.scope.clone();
                    let key_close = self.key.clone();
                    let user_on_close = entry.options.on_close.clone();

                    let close_handler = TxHandler::from_erased(move |mut s, tx| {
                        let _ = remove_entry_from_store(&store_close, &scope_close, &key_close, id);
                        if let Some(ref h) = user_on_close {
                            h.call(s.reborrow(), tx);
                        }
                    });

                    let mut card =
                        build_notification_card(entry.options, &card_key, Some(close_handler), cx);
                    if extra_offset > 0.0 {
                        card = if pos.is_top() {
                            card.mt(extra_offset)
                        } else {
                            card.mb(extra_offset)
                        };
                    }
                    card
                })
                .collect();

            let stack = build_corner_stack(
                format!("{}/stack-{}", self.key, pos.as_str()),
                pos,
                0.0,
                cards,
                cx.theme(),
            );
            cx.push_notification(stack);
        }

        zero_anchor()
    }
}

fn remove_entry_from_store(store: &WidgetStore, scope: &str, key: &str, id: u64) -> bool {
    let mut removed = false;
    let _ = store.update(scope, key, NotificationQueueState::default, |state| {
        if let Some(idx) = state.items.iter().position(|entry| entry.id == id) {
            state.items.remove(idx);
            removed = true;
        }
    });
    removed
}

fn zero_anchor() -> El {
    el().w(0.0).h(0.0).inert().a11y_hidden()
}

fn resolve_card_width(theme: &ElTheme) -> f32 {
    if theme.viewport_width > 0.0 {
        (theme.viewport_width - 2.0 * DEFAULT_NOTIFICATION_EDGE_OFFSET)
            .clamp(200.0, DEFAULT_NOTIFICATION_WIDTH)
    } else {
        DEFAULT_NOTIFICATION_WIDTH
    }
}

fn build_corner_stack(
    key: String,
    position: NotificationPosition,
    base_offset: f32,
    cards: Vec<El>,
    theme: &ElTheme,
) -> El {
    let edge = DEFAULT_NOTIFICATION_EDGE_OFFSET;
    let vert = edge + base_offset.max(0.0);
    let (left, top, right, bottom) = match position {
        NotificationPosition::TopRight => (None, Some(vert), Some(edge), None),
        NotificationPosition::TopLeft => (Some(edge), Some(vert), None, None),
        NotificationPosition::BottomRight => (None, None, Some(edge), Some(vert)),
        NotificationPosition::BottomLeft => (Some(edge), None, None, Some(vert)),
    };

    col()
        .key(key)
        .pin(left, top, right, bottom)
        .w(resolve_card_width(theme))
        .gap(DEFAULT_NOTIFICATION_GAP)
        .children(cards)
}

fn resolve_type_icon(
    ty: NotificationType,
    custom_icon: Option<IconSource>,
    theme: &ElTheme,
) -> Option<(IconSource, Color)> {
    match ty {
        NotificationType::Primary => Some(((&INFO_FILLED).into(), theme.primary.base)),
        NotificationType::Success => Some(((&SUCCESS_FILLED).into(), theme.success.base)),
        NotificationType::Warning => Some(((&WARNING_FILLED).into(), theme.warning.base)),
        NotificationType::Info => Some(((&INFO_FILLED).into(), theme.info.base)),
        NotificationType::Error => Some(((&CIRCLE_CLOSE_FILLED).into(), theme.danger.base)),
        NotificationType::None => custom_icon.map(|ic| (ic, theme.text_color_regular)),
    }
}

fn has_visible_message(message: &Slot) -> bool {
    match message {
        Slot::Text(s) => !s.is_empty(),
        Slot::Custom { .. } => true,
    }
}

fn build_notification_card(
    options: NotificationOptions,
    card_key: &str,
    close_handler: Option<TxHandler>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let has_title = !options.title.is_empty();
    let has_message = has_visible_message(&options.message);

    let aria_label = if has_title {
        Some(options.title.clone())
    } else {
        options
            .message
            .search_text()
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };

    let mut content_row = row().w_full().min_w(0.0).gap(0.0);

    if let Some((icon_src, icon_color)) =
        resolve_type_icon(options.notification_type, options.icon, theme)
    {
        let icon_el = el()
            .size(24.0, 24.0)
            .shrink_by(0.0)
            .center()
            .child(ElIcon::new(icon_src).size(24.0).color(icon_color).build(cx));
        let icon_el = options
            .parts
            .apply_part(NotificationPart::Icon, icon_el, theme);
        content_row = content_row.child(icon_el);
    }

    let mut group = col().grow(1.0).min_w(0.0).ml(13.0).mr(8.0);
    if has_title {
        let title_el = text(options.title)
            .w_full()
            .min_w(0.0)
            .wrap()
            .font(TextStyle::new(16.0, 700.0).lh(24.0))
            .color(theme.text_color_primary);
        let title_el = options
            .parts
            .apply_part(NotificationPart::Title, title_el, theme);
        group = group.child(title_el);
    }

    if has_message {
        let content_font = TextStyle::new(theme.font_size_base, 400.0).lh(24.0);
        let message_el = options
            .message
            .render_text_with(cx, |s, _| {
                text(s.to_owned())
                    .w_full()
                    .min_w(0.0)
                    .wrap()
                    .font(content_font)
                    .color(theme.text_color_regular)
            })
            .w_full()
            .min_w(0.0);
        let message_el = if has_title {
            message_el.mt(6.0)
        } else {
            message_el
        };
        let message_el = options
            .parts
            .apply_part(NotificationPart::Content, message_el, theme);
        group = group.child(message_el);
    }

    let group = options
        .parts
        .apply_part(NotificationPart::Group, group, theme);
    content_row = content_row.child(group);

    let mut card = el()
        .key(card_key.to_owned())
        .role("alert")
        .w_full()
        .pt(14.0)
        .pr(26.0)
        .pb(14.0)
        .pl(13.0)
        .radius(8.0)
        .fill(theme.bg_color_overlay)
        .border(1.0, theme.border_color_lighter)
        .border_layout()
        .clip_soft(0.0)
        .hit()
        .child(content_row);

    card = theme.apply_shadow(card, &theme.box_shadow_light);

    if let Some(lbl) = aria_label {
        card = card.label(lbl);
    }

    if let Some(click_handler) = options.on_click {
        card = card.cursor(Cursor::Pointer).on_press(click_handler);
    } else {
        card = card.on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
    }

    if options.show_close {
        let mut close_btn = CloseIconButton::new()
            .key(format!("{card_key}/close"))
            .size(20.0)
            .icon_size(16.0)
            .icon_color(theme.text_color_secondary)
            .hover_icon_color(theme.text_color_regular)
            .no_hover_fill()
            .on_press_opt(close_handler.clone());
        if let Some(ci) = options.close_icon {
            close_btn = close_btn.icon(ci);
        }
        // Center the 16px glyph inside a 20x20 hit target at CSS `top: 18px; right: 15px`.
        let close_el = close_btn.build(cx).pin(None, Some(16.0), Some(13.0), None);
        let close_el = options
            .parts
            .apply_part(NotificationPart::Close, close_el, theme);
        card = card.child(close_el);
    }

    if let Some(esc_handler) = close_handler {
        card = card.on_escape_handler(esc_handler);
    }

    card = if theme.motion {
        let slide_x = if options.position.is_right() {
            24.0
        } else {
            -24.0
        };
        let tr = Transition::offset(slide_x, 0.0).combined(Transition::opacity());
        card.transition(tr).transition_motion(
            Curve::tween(POPUP_SLIDE_DURATION, EASE_OUT_QUINT),
            Curve::tween(POPUP_EXIT_DURATION, EASE_IN_QUINT),
        )
    } else {
        card.transition(Transition::none())
            .transition_motion(Anim::INSTANT, Anim::INSTANT)
            .instant_changes()
    };

    card = options.parts.apply_part(NotificationPart::Root, card, theme);
    options.parts.apply_root(card, theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use rune::Key;

    #[test]
    fn standalone_notification_emits_overlay_closes_and_stays_idle() {
        let mut h = RuneTestHarness::with_config(
            0usize,
            |_, cx| {
                Notification::new()
                    .key("notif-standalone")
                    .title("Success")
                    .message("Changes saved")
                    .success()
                    .on_close(|s: &mut usize| *s += 1)
                    .build(cx)
            },
            (800.0, 600.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.assert_no_duplicate_keys();

        let rect = h.presented("notif-standalone").expect("card mounted").0;
        assert!((rect[2] - DEFAULT_NOTIFICATION_WIDTH).abs() < 1.0);
        // Anchored top-right with 16px inset inside 800x600 viewport.
        assert!((rect[0] + rect[2] - (800.0 - DEFAULT_NOTIFICATION_EDGE_OFFSET)).abs() < 1.5);
        assert!((rect[1] - DEFAULT_NOTIFICATION_EDGE_OFFSET).abs() < 1.5);

        h.click_key("notif-standalone/close");
        assert_eq!(*h.state(), 1);
        h.assert_no_sticky_mouse_focus();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(h.presented("notif-standalone").is_none());
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn controller_manages_positions_offsets_hide_close_and_escape() {
        let mut h = RuneTestHarness::new(
            0usize,
            |_, cx| {
                let ctrl = NotificationController::from_ctx(cx, "notif-ctrl");
                col()
                    .w_full()
                    .h_full()
                    .child(
                        el().key("open-tr")
                            .role("button")
                            .size(80.0, 32.0)
                            .on_press({
                                let ctrl = ctrl.clone();
                                move |_: &mut usize| {
                                    let _ = ctrl.open(
                                        NotificationOptions::new()
                                            .key("n-tr")
                                            .title("Top Right")
                                            .message("Offset notice")
                                            .warning()
                                            .position(NotificationPosition::TopRight)
                                            .offset(100.0)
                                            .on_close(|s: &mut usize| *s += 1),
                                    );
                                }
                            }),
                    )
                    .child(
                        el().key("open-bl")
                            .role("button")
                            .size(80.0, 32.0)
                            .on_press({
                                let ctrl = ctrl.clone();
                                move |_: &mut usize| {
                                    let _ = ctrl.open(
                                        NotificationOptions::new()
                                            .key("n-bl")
                                            .title("Bottom Left")
                                            .message("No close button")
                                            .error()
                                            .position(NotificationPosition::BottomLeft)
                                            .show_close(false),
                                    );
                                }
                            }),
                    )
                    .child(ctrl.build(cx))
            },
            (900.0, 600.0),
        );
        h.assert_no_duplicate_keys();

        h.click_key("open-tr");
        h.pump_until_idle(1.0 / 60.0, 60);
        let tr_rect = h.presented("n-tr").expect("top-right card mounted").0;
        assert!((tr_rect[1] - (DEFAULT_NOTIFICATION_EDGE_OFFSET + 100.0)).abs() < 1.5);
        assert!(h.presented("n-tr/close").is_some());

        h.click_key("open-bl");
        h.pump_until_idle(1.0 / 60.0, 60);
        let bl_rect = h.presented("n-bl").expect("bottom-left card mounted").0;
        assert!((bl_rect[0] - DEFAULT_NOTIFICATION_EDGE_OFFSET).abs() < 1.5);
        assert!((bl_rect[1] + bl_rect[3] - (600.0 - DEFAULT_NOTIFICATION_EDGE_OFFSET)).abs() < 1.5);
        assert!(h.presented("n-bl/close").is_none());

        h.click_key("n-tr/close");
        assert_eq!(*h.state(), 1);
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(h.presented("n-tr").is_none());
        assert!(h.presented("n-bl").is_some());

        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(h.presented("n-bl").is_none());
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn custom_slot_message_and_locale_close_label_render_cleanly() {
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                Notification::new()
                    .key("notif-slot")
                    .title("Title")
                    .message(Slot::render(|_| {
                        text("Custom slot message").key("notif-slot-body")
                    }))
                    .info()
                    .build(cx)
            },
            (800.0, 480.0),
            ThemeConfig::default(),
            ElLocale::zh_cn(),
        );
        h.assert_no_duplicate_keys();
        assert!(h.presented("notif-slot-body").is_some());
        let close_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("notif-slot/close"))
            .and_then(|e| e.label);
        assert_eq!(close_label.as_deref(), Some("关闭"));

        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }
}
