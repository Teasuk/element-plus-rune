//! Element Plus `2.14.10` `Dropdown`, `DropdownMenu`, and `DropdownItem` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/dropdown/` and
//! `.ref/element-plus/packages/theme-chalk/src/dropdown.scss`.
//!
//! Built strictly on `ep_primitives::primitives::{PopperFrame, MenuSurfaceCard, MenuRow,
//! MenuRowPalette, MenuFocusState, PopupDismiss, PopupTriggerController}` and
//! `crate::basic::button::{Button, ButtonGroup, ButtonType}`.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, Key, KeyHandler, ScrollSpec, StateAccess, TextStyle, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ElIcon};
use ep_primitives::primitives::{
    IconSource, MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, MenuRow, MenuRowPalette,
    MenuSurfaceCard, OpenChangeFn, PartModifiers, PopperFrame, PopupDismiss,
    PopupTriggerController, PopupTriggerMode, attach_menu_kb_pointer_exit, handle_menu_key,
    menu_divider,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement};

use crate::basic::button::{Button, ButtonGroup, ButtonType};

/// Callback invoked when a [`DropdownItem`] is activated via click or keyboard.
pub type CommandHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Trigger interaction mode matching Element Plus `DropdownProps['trigger']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DropdownTrigger {
    #[default]
    Hover,
    Click,
    ContextMenu,
}

impl DropdownTrigger {
    /// Canonical Element Plus trigger name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hover => "hover",
            Self::Click => "click",
            Self::ContextMenu => "contextmenu",
        }
    }

    /// Maps to the shared [`PopupTriggerMode`].
    pub const fn to_popup_mode(self) -> PopupTriggerMode {
        match self {
            Self::Hover => PopupTriggerMode::Hover,
            Self::Click => PopupTriggerMode::Click,
            Self::ContextMenu => PopupTriggerMode::ContextMenu,
        }
    }
}

/// Semantic sub-parts of [`Dropdown`] customizable via [`PartModifiers<DropdownPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropdownPart {
    Root,
    Trigger,
    CaretButton,
    Popup,
    Menu,
    Item,
    Divider,
}

/// Single actionable entry inside a [`DropdownMenu`] or [`Dropdown`] (`<el-dropdown-item>`).
#[derive(Clone)]
pub struct DropdownItem {
    key: Option<String>,
    label: String,
    command: Option<String>,
    disabled: bool,
    divided: bool,
    icon: Option<IconSource>,
    danger: bool,
    selected: bool,
    text_value: Option<String>,
}

impl DropdownItem {
    /// Creates an enabled dropdown item with display `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            command: None,
            disabled: false,
            divided: false,
            icon: None,
            danger: false,
            selected: false,
            text_value: None,
        }
    }

    /// Creates a dropdown item with an explicit `command` payload and display `label`.
    pub fn with_command(command: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(label).command(command)
    }

    /// Sets a stable element / navigation key for this item.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the command payload dispatched to [`Dropdown::on_command`].
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Disables pointer and keyboard activation for this item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders a `1px` `border_color_lighter` horizontal divider above this item.
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// Sets a leading official or custom [`IconSource`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Applies Element Plus danger menu-item styling (`danger.base` resting, solid hover).
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Marks this item as currently selected (`primary.light_9` fill, `primary.base` ink).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets an accessible text value override for this item.
    pub fn text_value(mut self, value: impl Into<String>) -> Self {
        self.text_value = Some(value.into());
        self
    }

    /// Effective command payload (falls back to `label` when `command` is omitted).
    pub fn resolved_command(&self) -> &str {
        self.command.as_deref().unwrap_or(&self.label)
    }

    /// Builds a standalone dropdown item row using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = cx.field_size().unwrap_or(theme.component_size);
        let metrics = dropdown_size_metrics(theme, size);
        let row_key = self
            .key
            .clone()
            .unwrap_or_else(|| format!("ep-dropdown-item-{}", self.label));
        let pal = MenuRowPalette::dropdown(theme, self.selected, self.danger, self.disabled);
        let content = build_item_children(&self, pal, false, false, metrics, cx);
        let row_el = MenuRow::new(row_key, pal)
            .role("menuitem")
            .label(self.text_value.as_deref().unwrap_or(&self.label))
            .min_height(metrics.item_min_h)
            .px(metrics.item_px)
            .py(metrics.item_py)
            .gap(ITEM_ICON_GAP)
            .radius(0.0)
            .clip_x(true)
            .disabled(self.disabled)
            .focusable(false)
            .focus_ring_width(0.0)
            .children(content)
            .build(theme);

        if self.divided {
            col()
                .w_full()
                .gap(0.0)
                .child(menu_divider(
                    format!("ep-dropdown-div-{}", self.label),
                    theme.dark,
                    metrics.divider_my,
                    theme,
                ))
                .child(row_el)
        } else {
            row_el
        }
    }
}

impl MenuNavItem for DropdownItem {
    fn nav_id(&self) -> &str {
        self.key
            .as_deref()
            .or(self.command.as_deref())
            .unwrap_or(&self.label)
    }

    fn nav_disabled(&self) -> bool {
        self.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

#[derive(Clone)]
struct ResolvedItem {
    nav_id: String,
    item: DropdownItem,
}

impl MenuNavItem for ResolvedItem {
    fn nav_id(&self) -> &str {
        &self.nav_id
    }

    fn nav_disabled(&self) -> bool {
        self.item.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

/// Standalone or attached dropdown menu container (`<el-dropdown-menu>`).
#[derive(Clone, Default)]
pub struct DropdownMenu {
    key: Option<String>,
    size: Option<ComponentSize>,
    max_height: Option<f32>,
    items: Vec<DropdownItem>,
}

impl DropdownMenu {
    /// Creates an empty [`DropdownMenu`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Overrides the menu size (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Caps menu height and enables vertical scrolling beyond `height`.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    /// Appends one [`DropdownItem`].
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`DropdownItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = DropdownItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Builds a standalone elevated dropdown menu card using [`MenuSurfaceCard`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = dropdown_size_metrics(theme, size);
        let menu_key = self
            .key
            .unwrap_or_else(|| "ep-dropdown-menu".to_owned());
        let resolved = resolve_items(&self.items);

        let mut card = MenuSurfaceCard::new(menu_key.clone())
            .py(metrics.menu_py)
            .gap(0.0)
            .swallow_press(true);
        if let Some(mh) = self.max_height {
            card = card.max_height(mh);
        }

        for (idx, r) in resolved.iter().enumerate() {
            if r.item.divided {
                card = card.child(menu_divider(
                    format!("{menu_key}/div-{idx}"),
                    theme.dark,
                    metrics.divider_my,
                    theme,
                ));
            }
            let pal = MenuRowPalette::dropdown(
                theme,
                r.item.selected,
                r.item.danger,
                r.item.disabled,
            );
            let children = build_item_children(&r.item, pal, false, false, metrics, cx);
            let row_el = MenuRow::new(format!("{menu_key}/row-{}", r.nav_id), pal)
                .role("menuitem")
                .label(r.item.text_value.as_deref().unwrap_or(&r.item.label))
                .min_height(metrics.item_min_h)
                .px(metrics.item_px)
                .py(metrics.item_py)
                .gap(ITEM_ICON_GAP)
                .radius(0.0)
                .clip_x(true)
                .disabled(r.item.disabled)
                .focusable(false)
                .focus_ring_width(0.0)
                .children(children)
                .build(theme);
            card = card.child(row_el);
        }

        card.build(theme)
    }
}

/// Element Plus `2.14.10` `Dropdown` builder (`<el-dropdown>`).
pub struct Dropdown {
    key: String,
    trigger_modes: Vec<DropdownTrigger>,
    placement: Placement,
    split_button: bool,
    trigger_label: Option<String>,
    trigger_button: Option<Button>,
    trigger_el: Option<El>,
    size: Option<ComponentSize>,
    button_type: ButtonType,
    hide_on_click: bool,
    show_arrow: bool,
    disabled: bool,
    open: Option<bool>,
    max_height: Option<f32>,
    min_width: Option<f32>,
    show_timeout: f32,
    hide_timeout: f32,
    loop_navigation: bool,
    role: &'static str,
    virtual_trigger: bool,
    items: Vec<DropdownItem>,
    on_command: Option<CommandHandler>,
    on_open_change: Option<OpenChangeFn>,
    on_click: Option<TxHandler>,
    parts: PartModifiers<DropdownPart>,
}

const ITEM_ICON_GAP: f32 = 5.0;
const ARROW_POPUP_GAP: f32 = 10.0;
const PLAIN_POPUP_GAP: f32 = 4.0;
const DEFAULT_HOVER_TIMEOUT_SECS: f32 = 0.15;

#[derive(Clone, Copy)]
struct DropdownSizeMetrics {
    menu_py: f32,
    item_min_h: f32,
    item_px: f32,
    item_py: f32,
    divider_my: f32,
    font_size: f32,
    line_height: f32,
    icon_size: f32,
}

fn dropdown_size_metrics(theme: &ElTheme, size: ComponentSize) -> DropdownSizeMetrics {
    // Matches `.ref/element-plus/packages/theme-chalk/src/dropdown.scss`.
    match size {
        ComponentSize::Large => DropdownSizeMetrics {
            menu_py: 7.0,
            item_min_h: 36.0,
            item_px: 20.0,
            item_py: 7.0,
            divider_my: 8.0,
            font_size: theme.font_size_base,
            line_height: 22.0,
            icon_size: 14.0,
        },
        ComponentSize::Default => DropdownSizeMetrics {
            menu_py: 5.0,
            item_min_h: 32.0,
            item_px: 16.0,
            item_py: 5.0,
            divider_my: 6.0,
            font_size: theme.font_size_base,
            line_height: 22.0,
            icon_size: 14.0,
        },
        ComponentSize::Small => DropdownSizeMetrics {
            menu_py: 3.0,
            item_min_h: 24.0,
            item_px: 12.0,
            item_py: 2.0,
            divider_my: 4.0,
            font_size: theme.font_size_extra_small,
            line_height: 20.0,
            icon_size: 12.0,
        },
    }
}

fn resolve_items(items: &[DropdownItem]) -> Vec<ResolvedItem> {
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let nav_id = item
                .key
                .clone()
                .unwrap_or_else(|| format!("item-{idx}"));
            ResolvedItem {
                nav_id,
                item: item.clone(),
            }
        })
        .collect()
}

fn item_role_for_menu(menu_role: &str) -> &'static str {
    if menu_role == "menu" {
        "menuitem"
    } else if menu_role == "navigation" {
        "link"
    } else {
        "button"
    }
}

fn build_item_children(
    item: &DropdownItem,
    pal: MenuRowPalette,
    active: bool,
    suppress_hover: bool,
    metrics: DropdownSizeMetrics,
    cx: &UiCtx,
) -> Vec<El> {
    let fg = pal.resolved_fg(active);
    let hover_fg = pal.hover_group_fg(active, item.disabled, suppress_hover);
    let font = TextStyle::new(metrics.font_size, 400.0).lh(metrics.line_height);
    let mut children = Vec::with_capacity(if item.icon.is_some() { 2 } else { 1 });
    if let Some(icon) = item.icon.clone() {
        let mut ic = ElIcon::new(icon).size(metrics.icon_size).color(fg);
        if let Some(hc) = hover_fg {
            ic = ic.group_color(hc);
        }
        children.push(ic.build(cx));
    }
    let mut lbl = text(item.label.clone())
        .font(font)
        .color(fg)
        .truncate()
        .shrink_by(0.0)
        .clip_x();
    if let Some(hc) = hover_fg {
        lbl = lbl.group_color(hc);
    }
    children.push(lbl);
    children
}

impl Dropdown {
    /// Creates a new [`Dropdown`] keyed by `key` with Element Plus defaults
    /// (`trigger = Hover`, `placement = Bottom`, `hide_on_click = true`, `show_arrow = true`).
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            trigger_modes: vec![DropdownTrigger::Hover],
            placement: Placement::Bottom,
            split_button: false,
            trigger_label: None,
            trigger_button: None,
            trigger_el: None,
            size: None,
            button_type: ButtonType::Default,
            hide_on_click: true,
            show_arrow: true,
            disabled: false,
            open: None,
            max_height: None,
            min_width: None,
            show_timeout: DEFAULT_HOVER_TIMEOUT_SECS,
            hide_timeout: DEFAULT_HOVER_TIMEOUT_SECS,
            loop_navigation: true,
            role: "menu",
            virtual_trigger: false,
            items: Vec::new(),
            on_command: None,
            on_open_change: None,
            on_click: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets a single trigger interaction mode (default [`DropdownTrigger::Hover`]).
    pub fn trigger(mut self, trigger: DropdownTrigger) -> Self {
        self.trigger_modes = vec![trigger];
        self
    }

    /// Sets multiple trigger interaction modes.
    pub fn trigger_modes(mut self, modes: impl IntoIterator<Item = DropdownTrigger>) -> Self {
        let collected: Vec<DropdownTrigger> = modes.into_iter().collect();
        if !collected.is_empty() {
            self.trigger_modes = collected;
        }
        self
    }

    /// Sets popup placement relative to trigger (default [`Placement::Bottom`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Renders a split [`ButtonGroup`] with main action button and dropdown caret trigger.
    pub fn split_button(mut self, split: bool) -> Self {
        self.split_button = split;
        self
    }

    /// Sets the label text for the default link trigger or split main button.
    pub fn trigger_label(mut self, label: impl Into<String>) -> Self {
        self.trigger_label = Some(label.into());
        self
    }

    /// Supplies a [`Button`] builder as the dropdown trigger so hover, click, contextmenu,
    /// keyboard, and width observation bind directly onto the button root.
    pub fn trigger_button(mut self, button: Button) -> Self {
        self.trigger_button = Some(button);
        self
    }

    /// Supplies a custom trigger element (wrapped in a `.w_fit()` trigger container).
    pub fn trigger_el(mut self, el: El) -> Self {
        self.trigger_el = Some(el);
        self
    }

    /// Overrides component size (`Large` 40px, `Default` 32px, `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the [`ButtonType`] used when [`Self::split_button`] is `true`.
    pub fn button_type(mut self, button_type: ButtonType) -> Self {
        self.button_type = button_type;
        self
    }

    /// Whether clicking a menu item automatically hides the menu (default `true`).
    pub fn hide_on_click(mut self, hide: bool) -> Self {
        self.hide_on_click = hide;
        self
    }

    /// Whether to display the S-curve pointer arrow on the popup (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Disables all trigger interactions and renders muted disabled chrome.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls popup open state explicitly (`Some(true/false)`); `None` uses `WidgetStore`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets an optional controlled open state (`None` for uncontrolled `WidgetStore` state).
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Caps menu height and enables vertical scrolling beyond `height`.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    /// Sets an explicit minimum width for the popup menu card.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width.max(0.0));
        self
    }

    /// Delay in seconds before hover opens the menu (default `0.15s`).
    pub fn show_timeout(mut self, secs: f32) -> Self {
        self.show_timeout = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Delay in seconds before hover closes the menu (default `0.15s`).
    pub fn hide_timeout(mut self, secs: f32) -> Self {
        self.hide_timeout = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Enables or disables wrap-around keyboard traversal (default `true`).
    pub fn loop_navigation(mut self, enabled: bool) -> Self {
        self.loop_navigation = enabled;
        self
    }

    /// Sets the ARIA role for the dropdown menu (`"menu"` default, `"navigation"`, etc.).
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    /// Anchors `ContextMenu` popups to the window-space secondary press point (matching
    /// Element Plus `virtual-triggering` behavior).
    pub fn virtual_trigger(mut self, enabled: bool) -> Self {
        self.virtual_trigger = enabled;
        self
    }

    /// Populates menu items and optional `size` / `max_height` from a [`DropdownMenu`].
    pub fn menu(mut self, menu: DropdownMenu) -> Self {
        self.items = menu.items;
        if self.max_height.is_none() {
            self.max_height = menu.max_height;
        }
        if self.size.is_none() {
            self.size = menu.size;
        }
        self
    }

    /// Appends a single [`DropdownItem`].
    pub fn item(mut self, item: DropdownItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`DropdownItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = DropdownItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Typed command callback invoked with `&mut S` and the item command string.
    pub fn on_command<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_command = Some(Rc::new(move |s: StateAccess<'_>, cmd, _| {
            f(s.downcast::<S>(), cmd);
        }));
        self
    }

    /// Typed command callback with mutable transaction access.
    pub fn on_command_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_command = Some(Rc::new(move |s: StateAccess<'_>, cmd, tx| {
            f(s.downcast::<S>(), cmd, tx);
        }));
        self
    }

    /// State-erased command callback invoked with the item command string and `&mut Tx`.
    pub fn on_command_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_command = Some(Rc::new(move |_, cmd, tx| {
            f(cmd, tx);
        }));
        self
    }

    /// Registers a pre-built type-erased [`CommandHandler`].
    pub fn on_command_handler(mut self, handler: CommandHandler) -> Self {
        self.on_command = Some(handler);
        self
    }

    /// Typed open-state change callback (`visible-change`).
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, _| {
            f(s.downcast::<S>(), open);
        }));
        self
    }

    /// State-erased open-state change callback (`visible-change`).
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| {
            f(open, tx);
        }));
        self
    }

    /// Registers a pre-built erased [`OpenChangeFn`].
    pub fn on_open_change_erased(mut self, handler: OpenChangeFn) -> Self {
        self.on_open_change = Some(handler);
        self
    }

    /// Alias for [`Self::on_open_change`] matching Element Plus `@visible-change`.
    pub fn on_visible_change<S: 'static>(self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change(f)
    }

    /// Typed click callback for the main action button when [`Self::split_button`] is `true`.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_click = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// State-erased click callback for the main action button when [`Self::split_button`] is `true`.
    pub fn on_click_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_click = Some(TxHandler::any(f));
        self
    }

    /// Registers a pre-built [`TxHandler`] for the split main button click.
    pub fn on_click_handler(mut self, handler: TxHandler) -> Self {
        self.on_click = Some(handler);
        self
    }

    /// Attaches a [`PartModifiers<DropdownPart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<DropdownPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`DropdownPart`].
    pub fn map_part(
        mut self,
        part: DropdownPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the dropdown using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let disabled = self.disabled || cx.field_disabled();
        let metrics = dropdown_size_metrics(theme, size);

        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let focus_key = format!("{key}/focus");
        let controlled = self.open.is_some();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let has_hover = self.trigger_modes.contains(&DropdownTrigger::Hover);
        let has_click = self.trigger_modes.contains(&DropdownTrigger::Click);
        let has_ctx_menu = self.trigger_modes.contains(&DropdownTrigger::ContextMenu);

        let user_open_change = self.on_open_change.clone();
        let focus_reset_store = store.clone();
        let focus_reset_scope = scope.clone();
        let focus_reset_key = focus_key.clone();
        let wrapped_open_change: OpenChangeFn = Rc::new(move |s: StateAccess<'_>, next, tx| {
            if !next {
                focus_reset_store.update(
                    &focus_reset_scope,
                    &focus_reset_key,
                    MenuFocusState::default,
                    MenuFocusState::reset,
                );
            }
            if let Some(cb) = &user_open_change {
                cb(s, next, tx);
            }
        });

        let ctrl = PopupTriggerController::new(key.clone())
            .modes(self.trigger_modes.iter().map(|t| t.to_popup_mode()))
            .mouse_enter_delay(self.show_timeout)
            .mouse_leave_delay(self.hide_timeout)
            .disabled(disabled)
            .on_open_change_erased(wrapped_open_change.clone());

        let is_open = ctrl.is_open(cx, self.open);
        let resolved_items = resolve_items(&self.items);

        let reset_focus_on_close = {
            let st = store.clone();
            let sc = scope.clone();
            let fk = focus_key.clone();
            TxHandler::from_erased(move |_, _| {
                st.update(&sc, &fk, MenuFocusState::default, MenuFocusState::reset);
            })
        };
        let close_handler = ctrl.close_handler(cx, controlled, Some(reset_focus_on_close));

        let open_kb_handler = build_trigger_key_handler(
            disabled,
            is_open,
            controlled,
            key.clone(),
            focus_key.clone(),
            resolved_items.clone(),
            store.clone(),
            scope.clone(),
            wrapped_open_change.clone(),
        );

        let trigger_label = self
            .trigger_label
            .unwrap_or_else(|| "Dropdown List".to_owned());
        let caret_aria = locale.dropdown.toggle_dropdown.clone();
        let popup_modes: Vec<PopupTriggerMode> = self
            .trigger_modes
            .iter()
            .map(|t| t.to_popup_mode())
            .collect();

        let root_inner = if self.split_button {
            let mut main_btn = Button::new(trigger_label)
                .key(format!("{key}/main-btn"))
                .button_type(self.button_type)
                .size(size)
                .disabled(disabled);
            if let Some(on_click) = self.on_click {
                main_btn = main_btn.on_press_handler(on_click);
            }

            let mut caret_btn = Button::icon_only(&ARROW_DOWN)
                .key(trigger_key.clone())
                .button_type(self.button_type)
                .size(size)
                .disabled(disabled)
                .tooltip(caret_aria);
            if self.button_type == ButtonType::Default {
                caret_btn = caret_btn.border_sides([1.0, 1.0, 1.0, 0.0]);
            }

            let snap = TriggerAttachSnapshot {
                ctrl_key: key.clone(),
                modes: popup_modes.clone(),
                show_timeout: self.show_timeout,
                hide_timeout: self.hide_timeout,
                disabled,
                is_open,
                controlled,
                store: store.clone(),
                scope: scope.clone(),
                trigger_key: trigger_key.clone(),
                on_open_change: wrapped_open_change.clone(),
            };
            let parts_c = self.parts.clone();
            let bt = self.button_type;
            caret_btn = caret_btn.map_root(move |mut e: El, theme: &ElTheme| {
                if bt != ButtonType::Default {
                    let seam = if theme.dark {
                        Color::BLACK.alpha(0.28)
                    } else {
                        theme.color_white.alpha(0.35)
                    };
                    e = e.child(
                        el().role("none")
                            .a11y_hidden()
                            .pin(Some(0.0), Some(0.0), None, Some(0.0))
                            .w(1.0)
                            .fill(seam),
                    );
                }
                e = apply_trigger_snapshot(e, &snap, open_kb_handler.clone());
                parts_c.apply_part(DropdownPart::CaretButton, e, theme)
            });

            ButtonGroup::new()
                .key(format!("{key}/group"))
                .size(size)
                .button_type(self.button_type)
                .button(main_btn)
                .button(caret_btn)
                .build(cx)
        } else if let Some(btn) = self.trigger_button {
            let snap = TriggerAttachSnapshot {
                ctrl_key: key.clone(),
                modes: popup_modes.clone(),
                show_timeout: self.show_timeout,
                hide_timeout: self.hide_timeout,
                disabled,
                is_open,
                controlled,
                store: store.clone(),
                scope: scope.clone(),
                trigger_key: trigger_key.clone(),
                on_open_change: wrapped_open_change.clone(),
            };
            let parts_c = self.parts.clone();
            btn.key(trigger_key.clone())
                .disabled(disabled)
                .map_root(move |mut e: El, theme: &ElTheme| {
                    e = apply_trigger_snapshot(e, &snap, open_kb_handler.clone());
                    parts_c.apply_part(DropdownPart::Trigger, e, theme)
                })
                .build(cx)
        } else if let Some(custom_el) = self.trigger_el {
            let mut wrap = row()
                .key(trigger_key.clone())
                .w_fit()
                .center_y()
                .cursor(if disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .focusable(!disabled)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5)
                .child(custom_el);
            if !disabled {
                wrap = wrap.chain_on_key_handler(open_kb_handler);
            }
            wrap = ctrl.attach_trigger(cx, wrap, is_open, controlled);
            wrap = PopperFrame::attach_trigger_width_observer(wrap, cx, &trigger_key, is_open);
            self.parts.apply_part(DropdownPart::Trigger, wrap, theme)
        } else {
            let fg = if disabled {
                theme.text_color_placeholder
            } else {
                theme.primary.base
            };
            let font = TextStyle::new(metrics.font_size, 400.0).lh(metrics.line_height);
            let mut link = row()
                .key(trigger_key.clone())
                .role("button")
                .label(trigger_label.clone())
                .w_fit()
                .center_y()
                .gap(4.0)
                .cursor(if disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .focusable(!disabled)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5)
                .child(text(trigger_label).font(font).color(fg))
                .child(
                    ElIcon::new(&ARROW_DOWN)
                        .size(metrics.icon_size)
                        .color(fg)
                        .build(cx),
                );
            if disabled {
                link = link.disabled(true);
            } else {
                link = link.chain_on_key_handler(open_kb_handler);
            }
            link = ctrl.attach_trigger(cx, link, is_open, controlled);
            link = PopperFrame::attach_trigger_width_observer(link, cx, &trigger_key, is_open);
            self.parts.apply_part(DropdownPart::Trigger, link, theme)
        };

        if is_open {
            let virtual_point = (self.virtual_trigger && has_ctx_menu)
                .then(|| ctrl.context_point(cx))
                .flatten();
            let anchor_key = if let Some([wx, wy]) = virtual_point {
                let vk = format!("{key}/virtual-anchor");
                cx.push_popup(
                    el().key(vk.clone())
                        .role("none")
                        .absolute(wx, wy)
                        .w(0.0)
                        .h(0.0)
                        .inert()
                        .a11y_hidden(),
                );
                vk
            } else {
                trigger_key.clone()
            };

            let focus_state = store
                .get::<MenuFocusState>(&scope, &focus_key)
                .unwrap_or_default();
            let is_kb_mode = focus_state.is_keyboard_mode();
            let item_role = item_role_for_menu(self.role);
            let popup_gap = if virtual_point.is_some() {
                0.0
            } else if self.show_arrow {
                ARROW_POPUP_GAP
            } else {
                PLAIN_POPUP_GAP
            };

            let mut menu_col = col()
                .key(format!("{key}/menu"))
                .w_full()
                .py(metrics.menu_py)
                .gap(0.0)
                .hover_motion_within(Anim::INSTANT, Anim::INSTANT);
            if let Some(mh) = self.max_height {
                menu_col = menu_col.max_h(mh).scroll(ScrollSpec::default());
            }

            for (idx, r) in resolved_items.iter().enumerate() {
                if r.item.divided {
                    let div_el = menu_divider(
                        format!("{popup_key}/div-{idx}"),
                        theme.dark,
                        metrics.divider_my,
                        theme,
                    );
                    menu_col =
                        menu_col.child(self.parts.apply_part(DropdownPart::Divider, div_el, theme));
                }

                let pal = MenuRowPalette::dropdown(
                    theme,
                    r.item.selected,
                    r.item.danger,
                    r.item.disabled,
                );
                let active = focus_state.is_row_active(0, &r.nav_id);
                let children =
                    build_item_children(&r.item, pal, active, is_kb_mode, metrics, cx);
                let mut row_el = MenuRow::new(format!("{popup_key}/row-{}", r.nav_id), pal)
                    .role(item_role)
                    .label(r.item.text_value.as_deref().unwrap_or(&r.item.label))
                    .min_height(metrics.item_min_h)
                    .px(metrics.item_px)
                    .py(metrics.item_py)
                    .gap(ITEM_ICON_GAP)
                    .radius(0.0)
                    .clip_x(true)
                    .active(active)
                    .suppress_hover(is_kb_mode)
                    .disabled(r.item.disabled)
                    .focusable(false)
                    .focus_ring_width(0.0)
                    .preserve_focus_on_press(!self.hide_on_click)
                    .children(children)
                    .build(theme);

                if !r.item.disabled {
                    let st_h = store.clone();
                    let sc_h = scope.clone();
                    let fk_h = focus_key.clone();
                    let row_id = r.nav_id.clone();
                    row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(
                        move |_, inside, tx| {
                            if inside {
                                let mut need_commit = false;
                                st_h.update_in_place_silent(
                                    &sc_h,
                                    &fk_h,
                                    MenuFocusState::default,
                                    |f| {
                                        need_commit =
                                            f.on_row_hover_enter(0, &row_id, false, false).0;
                                    },
                                );
                                if need_commit {
                                    st_h.update(&sc_h, &fk_h, MenuFocusState::default, |_| {});
                                    tx.instant();
                                } else {
                                    tx.live_only();
                                }
                            } else {
                                st_h.update_in_place_silent(
                                    &sc_h,
                                    &fk_h,
                                    MenuFocusState::default,
                                    |f| {
                                        f.on_row_hover_leave(&row_id);
                                    },
                                );
                                tx.live_only();
                            }
                        },
                    ));

                    let cmd = r.item.resolved_command().to_owned();
                    let on_cmd = self.on_command.clone();
                    let hide_on_click = self.hide_on_click;
                    let ch = close_handler.clone();
                    row_el = row_el.on_press(TxHandler::from_erased(move |mut s, tx| {
                        if let Some(cb) = &on_cmd {
                            cb(s.reborrow(), &cmd, tx);
                        }
                        if hide_on_click {
                            ch.call(s, tx);
                        }
                    }));
                }

                menu_col = menu_col.child(self.parts.apply_part(DropdownPart::Item, row_el, theme));
            }

            let menu_el = self.parts.apply_part(DropdownPart::Menu, menu_col, theme);

            let use_hover_bridge = has_hover && virtual_point.is_none();
            let mut popper = PopperFrame::new(popup_key.clone(), anchor_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .padding(0.0)
                .child_gap(0.0)
                .role(self.role)
                .arrow(self.show_arrow && virtual_point.is_none())
                .swallow_press(true)
                .focus_return(trigger_key.clone())
                .on_close(close_handler.clone())
                .anchored(!use_hover_bridge)
                .child(menu_el);
            if let Some(mw) = self.min_width {
                popper = popper.min_width(mw);
            }

            let mut card = popper.build(cx);

            let st_k = store.clone();
            let sc_k = scope.clone();
            let fk_k = focus_key.clone();
            let items_k = resolved_items;
            let on_cmd_k = self.on_command.clone();
            let hide_k = self.hide_on_click;
            let ch_k = close_handler.clone();
            let loop_nav = self.loop_navigation;
            card = card.key_layer_handler(KeyHandler::from_erased(move |mut s, ev, tx| {
                let mut outcome = MenuKeyOutcome::Ignored;
                st_k.update_in_place_silent(&sc_k, &fk_k, MenuFocusState::default, |f| {
                    if !loop_nav
                        && matches!(ev.key, Key::Down | Key::Up)
                        && let Some(cur) = f
                            .kb_active_id
                            .as_deref()
                            .or(f.pointer_hovered_id.as_deref())
                    {
                        let enabled: Vec<&str> = items_k
                            .iter()
                            .filter(|it| !it.item.disabled)
                            .map(|it| it.nav_id.as_str())
                            .collect();
                        if let Some(pos) = enabled.iter().position(|id| *id == cur)
                            && ((ev.key == Key::Down && pos + 1 >= enabled.len())
                                || (ev.key == Key::Up && pos == 0))
                        {
                            outcome = MenuKeyOutcome::Handled;
                            return;
                        }
                    }
                    outcome = handle_menu_key(ev, &items_k, f);
                });
                match outcome {
                    MenuKeyOutcome::Handled => {
                        st_k.update(&sc_k, &fk_k, MenuFocusState::default, |_| {});
                        tx.instant();
                        true
                    }
                    MenuKeyOutcome::Close { .. } => {
                        ch_k.call(s, tx);
                        true
                    }
                    MenuKeyOutcome::Activate(id) => {
                        if let Some(found) = items_k
                            .iter()
                            .find(|it| it.nav_id == id && !it.item.disabled)
                        {
                            if let Some(cb) = &on_cmd_k {
                                cb(s.reborrow(), found.item.resolved_command(), tx);
                            }
                            if hide_k {
                                ch_k.call(s, tx);
                            }
                            true
                        } else {
                            false
                        }
                    }
                    MenuKeyOutcome::Ignored => false,
                }
            }));

            card = attach_menu_kb_pointer_exit(
                card,
                is_kb_mode,
                store,
                scope,
                focus_key,
                MenuFocusState::default,
                |f| f,
            );
            card = self.parts.apply_part(DropdownPart::Popup, card, theme);

            if has_click || has_ctx_menu || virtual_point.is_some() {
                let mut dismiss =
                    PopupDismiss::new(format!("{key}/scrim"), close_handler).protect_popup(&popup_key);
                if virtual_point.is_none() {
                    dismiss = dismiss.protect_trigger(&trigger_key);
                }
                dismiss.push(cx);
            }

            if use_hover_bridge {
                let (side, align) = self.placement.to_side_align();
                let bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    format!("{key}/bridge"),
                    anchor_key,
                    side,
                    align,
                    popup_gap,
                    controlled,
                    card,
                );
                cx.push_popup(bridged);
            } else {
                cx.push_popup(card);
            }
        }

        let root = row()
            .key(format!("{key}/root"))
            .w_fit()
            .center_y()
            .child(root_inner);
        let root = self.parts.apply_part(DropdownPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_trigger_key_handler(
    disabled: bool,
    is_open: bool,
    controlled: bool,
    key: String,
    focus_key: String,
    items: Vec<ResolvedItem>,
    store: WidgetStore,
    scope: String,
    on_open_change: OpenChangeFn,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev, tx| {
        if disabled || is_open {
            return false;
        }
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || ev.mods.logo {
            return false;
        }
        let opens = matches!(ev.key, Key::Enter | Key::Down)
            || matches!(&ev.key, Key::Text(t) if t == " ");
        if !opens {
            return false;
        }
        store.update(
            &scope,
            &key,
            ep_primitives::primitives::PopupTriggerState::default,
            |st| {
                if !controlled {
                    st.open = true;
                }
                st.opened_by_hover = false;
            },
        );
        store.update(&scope, &focus_key, MenuFocusState::default, |f| {
            f.open_keyboard(&items);
        });
        on_open_change(s, true, tx);
        true
    })
}

#[derive(Clone)]
struct TriggerAttachSnapshot {
    ctrl_key: String,
    modes: Vec<PopupTriggerMode>,
    show_timeout: f32,
    hide_timeout: f32,
    disabled: bool,
    is_open: bool,
    controlled: bool,
    store: WidgetStore,
    scope: String,
    trigger_key: String,
    on_open_change: OpenChangeFn,
}

fn apply_trigger_snapshot(
    mut e: El,
    snap: &TriggerAttachSnapshot,
    open_kb_handler: KeyHandler,
) -> El {
    let ctrl = PopupTriggerController::new(snap.ctrl_key.clone())
        .modes(snap.modes.iter().copied())
        .mouse_enter_delay(snap.show_timeout)
        .mouse_leave_delay(snap.hide_timeout)
        .disabled(snap.disabled)
        .on_open_change_erased(snap.on_open_change.clone());
    let tmp_cx = UiCtx::new(
        ElTheme::light(),
        ep_tokens::locale::ElLocale::en_us(),
        snap.store.clone(),
        Rc::new(ep_primitives::host::NoopHost),
    )
    .with_scope(&snap.scope);
    if !snap.disabled {
        e = e.chain_on_key_handler(open_kb_handler);
    }
    e = ctrl.attach_trigger(&tmp_cx, e, snap.is_open, snap.controlled);
    PopperFrame::attach_trigger_width_observer(e, &tmp_cx, &snap.trigger_key, snap.is_open)
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
        let steps = ((total_secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(total_secs) / (steps as f64);
        for _ in 0..steps {
            rt.frame(dt);
        }
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn lit_menu_rows<S: 'static>(rt: &Runtime<S>) -> Vec<String> {
        rt.elements()
            .into_iter()
            .filter(|e| {
                !e.exiting
                    && e.role == "menuitem"
                    && e.effective_fill.is_some_and(|c| c.a > 0.001)
            })
            .filter_map(|e| e.key)
            .collect()
    }

    #[test]
    fn dropdown_click_open_command_hide_on_click_and_escape() {
        struct St {
            store: WidgetStore,
            commands: Vec<String>,
            keep_open_commands: Vec<String>,
            outside_clicks: usize,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let dd1 = Dropdown::new("dd-close")
                .trigger(DropdownTrigger::Click)
                .trigger_label("Actions")
                .hide_on_click(true)
                .item(DropdownItem::with_command("a", "Action 1"))
                .item(DropdownItem::with_command("b", "Action 2").disabled(true))
                .item(DropdownItem::with_command("c", "Action 3").divided(true))
                .on_command(|st: &mut St, cmd| st.commands.push(cmd.to_owned()))
                .build(&ui);

            let dd2 = Dropdown::new("dd-stay")
                .trigger(DropdownTrigger::Click)
                .trigger_label("Stay Open")
                .hide_on_click(false)
                .item(DropdownItem::with_command("x", "Stay 1"))
                .item(DropdownItem::with_command("y", "Stay 2"))
                .on_command(|st: &mut St, cmd| st.keep_open_commands.push(cmd.to_owned()))
                .build(&ui);

            let out_btn = Button::new("Outside")
                .key("outside-btn")
                .on_press(|st: &mut St| st.outside_clicks += 1)
                .build(&ui);

            ElApp::new(row().padding(24.0).gap(24.0).child(dd1).child(dd2).child(out_btn))
                .build(&ui)
        }

        let mut rt = Runtime::new(
            St {
                store: WidgetStore::new(),
                commands: Vec::new(),
                keep_open_commands: Vec::new(),
                outside_clicks: 0,
            },
            view,
            (640.0, 360.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(rt.duplicate_keys().is_empty());

        // Open dd-close via click and verify 0-FPS idle once settled.
        let (tx, ty) = rt.find("dd-close/trigger").unwrap();
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-close/popup"));
        assert!(!rt.frame(0.016), "settled dropdown must remain 0-FPS idle");

        // Disabled item must not fire command or close menu.
        let (bx, by) = rt.find("dd-close/popup/row-item-1").unwrap();
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.016);
        assert!(rt.state.commands.is_empty());
        assert!(has_key(&rt, "dd-close/popup"));

        // Enabled item fires command and closes menu.
        let (ax, ay) = rt.find("dd-close/popup/row-item-0").unwrap();
        rt.pointer_down(ax, ay);
        rt.pointer_up(ax, ay);
        rt.frame(0.016);
        assert_eq!(rt.state.commands, vec!["a"]);
        assert!(!has_key(&rt, "dd-close/popup"));

        // Reopen and dismiss via Escape.
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-close/popup"));
        rt.key(rune::KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-close/popup"));

        // Open dd-stay (hide_on_click = false): clicking item keeps menu open.
        let (sx, sy) = rt.find("dd-stay/trigger").unwrap();
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.016);
        let (xx, xy) = rt.find("dd-stay/popup/row-item-0").unwrap();
        rt.pointer_down(xx, xy);
        rt.pointer_up(xx, xy);
        rt.frame(0.016);
        assert_eq!(rt.state.keep_open_commands, vec!["x"]);
        assert!(has_key(&rt, "dd-stay/popup"));

        // Outside click closes menu and fires outside button in 1 click.
        let (ox, oy) = rt.find("outside-btn").unwrap();
        rt.pointer_down(ox, oy);
        rt.pointer_up(ox, oy);
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-stay/popup"));
        assert_eq!(rt.state.outside_clicks, 1);
    }

    #[test]
    fn dropdown_hover_trigger_and_fast_sweep_zero_ghosting() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let dd = Dropdown::new("dd-hov")
                .trigger(DropdownTrigger::Hover)
                .show_timeout(0.10)
                .hide_timeout(0.10)
                .trigger_label("Hover Me")
                .item(DropdownItem::new("Action 1"))
                .item(DropdownItem::new("Action 2"))
                .item(DropdownItem::new("Action 3"))
                .item(DropdownItem::new("Action 4").danger(true))
                .build(&ui);

            ElApp::new(col().padding(24.0).child(dd)).build(&ui)
        }

        let mut rt = Runtime::new(St::default(), view, (420.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let (tx, ty) = rt.find("dd-hov/trigger").unwrap();
        rt.pointer_move(tx, ty);
        step_time(&mut rt, 0.04);
        assert!(!has_key(&rt, "dd-hov/popup"));
        step_time(&mut rt, 0.12);
        assert!(has_key(&rt, "dd-hov/popup"));

        // Let enter transition settle, enter the first row to complete trigger->popup handoff,
        // then sweep across all remaining rows with strictly 0 commits & 0 ghosting.
        step_time(&mut rt, 0.30);
        let first_key = "dd-hov/popup/row-item-0";
        let (rx0, ry0) = rt.find(first_key).unwrap();
        rt.pointer_move(rx0, ry0);
        rt.frame(1.0 / 60.0);
        assert_eq!(lit_menu_rows(&rt), vec![first_key.to_owned()]);
        let base_commits = rt.stats.commits;
        for idx in 1..4 {
            let row_key = format!("dd-hov/popup/row-item-{idx}");
            let (rx, ry) = rt.find(&row_key).unwrap();
            rt.pointer_move(rx, ry);
            rt.frame(1.0 / 60.0);
            assert_eq!(lit_menu_rows(&rt), vec![row_key]);
        }
        assert_eq!(
            rt.stats.commits, base_commits,
            "silent pointer hover sweep must produce 0 commits"
        );

        // Leave both popup and trigger -> closes after hide_timeout.
        rt.pointer_move(380.0, 280.0);
        step_time(&mut rt, 0.20);
        assert!(!has_key(&rt, "dd-hov/popup"));
    }

    #[test]
    fn dropdown_keyboard_navigation_skips_disabled_and_activates() {
        struct St {
            store: WidgetStore,
            commands: Vec<String>,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let dd = Dropdown::new("dd-kb")
                .trigger(DropdownTrigger::Click)
                .trigger_label("Keyboard")
                .item(DropdownItem::with_command("first", "First"))
                .item(DropdownItem::with_command("skip", "Disabled").disabled(true))
                .item(DropdownItem::with_command("third", "Third"))
                .on_command(|st: &mut St, cmd| st.commands.push(cmd.to_owned()))
                .build(&ui);

            ElApp::new(col().padding(24.0).child(dd)).build(&ui)
        }

        let mut rt = Runtime::new(
            St {
                store: WidgetStore::new(),
                commands: Vec::new(),
            },
            view,
            (420.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);

        // Focus trigger via Tab, open with ArrowDown.
        rt.key(rune::KeyEvent::from(Key::Tab));
        rt.frame(0.016);
        rt.key(rune::KeyEvent::from(Key::Down));
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-kb/popup"));
        assert_eq!(lit_menu_rows(&rt), vec!["dd-kb/popup/row-item-0"]);

        // Down skips disabled item-1 and lands on item-2.
        rt.key(rune::KeyEvent::from(Key::Down));
        rt.frame(0.016);
        assert_eq!(lit_menu_rows(&rt), vec!["dd-kb/popup/row-item-2"]);

        // Enter activates item-2 and closes menu.
        rt.key(rune::KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert_eq!(rt.state.commands, vec!["third"]);
        assert!(!has_key(&rt, "dd-kb/popup"));
    }

    #[test]
    fn dropdown_split_button_sizes_and_context_menu_virtual_trigger() {
        struct St {
            store: WidgetStore,
            main_clicks: usize,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let split_lg = Dropdown::new("dd-lg")
                .split_button(true)
                .button_type(ButtonType::Primary)
                .size(ComponentSize::Large)
                .trigger(DropdownTrigger::Click)
                .trigger_label("Large")
                .item(DropdownItem::new("Action 1"))
                .on_click(|st: &mut St| st.main_clicks += 1)
                .build(&ui);

            let split_md = Dropdown::new("dd-md")
                .split_button(true)
                .button_type(ButtonType::Primary)
                .size(ComponentSize::Default)
                .trigger(DropdownTrigger::Click)
                .trigger_label("Default")
                .item(DropdownItem::new("Action 1"))
                .build(&ui);

            let split_sm = Dropdown::new("dd-sm")
                .split_button(true)
                .button_type(ButtonType::Primary)
                .size(ComponentSize::Small)
                .trigger(DropdownTrigger::Click)
                .trigger_label("Small")
                .item(DropdownItem::new("Action 1"))
                .build(&ui);

            let ctx_zone = Dropdown::new("dd-ctx")
                .trigger(DropdownTrigger::ContextMenu)
                .virtual_trigger(true)
                .show_arrow(false)
                .placement(Placement::BottomStart)
                .trigger_el(el().w(160.0).h(80.0).child(text("Right click here")))
                .item(DropdownItem::new("Context 1"))
                .build(&ui);

            ElApp::new(
                col()
                    .padding(20.0)
                    .gap(16.0)
                    .child(row().gap(12.0).child(split_lg).child(split_md).child(split_sm))
                    .child(ctx_zone),
            )
            .build(&ui)
        }

        let mut rt = Runtime::new(
            St {
                store: WidgetStore::new(),
                main_clicks: 0,
            },
            view,
            (640.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let h_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect[3];
        assert_eq!(h_of("dd-lg/main-btn"), 40.0);
        assert_eq!(h_of("dd-md/main-btn"), 32.0);
        assert_eq!(h_of("dd-sm/main-btn"), 24.0);

        // Main button click fires on_click without opening dropdown.
        let (mx, my) = rt.find("dd-lg/main-btn").unwrap();
        rt.pointer_down(mx, my);
        rt.pointer_up(mx, my);
        rt.frame(0.016);
        assert_eq!(rt.state.main_clicks, 1);
        assert!(!has_key(&rt, "dd-lg/popup"));

        // Caret button opens dropdown.
        let (cx_p, cy_p) = rt.find("dd-lg/trigger").unwrap();
        rt.pointer_down(cx_p, cy_p);
        rt.pointer_up(cx_p, cy_p);
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-lg/popup"));

        // Close split-button dropdown before right-clicking virtual-triggered context menu zone.
        rt.key(rune::KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-lg/popup"));

        // Secondary press opens virtual-triggered context menu near click point.
        let (vx, vy) = rt.find("dd-ctx/trigger").unwrap();
        rt.secondary_down(vx, vy);
        rt.secondary_up(vx, vy);
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-ctx/popup"));
    }

    #[test]
    fn dropdown_controlled_open_and_disabled_ignore() {
        struct St {
            store: WidgetStore,
            open: bool,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let controlled = Dropdown::new("dd-ctrl")
                .trigger(DropdownTrigger::Click)
                .open(s.open)
                .trigger_label("Controlled")
                .item(DropdownItem::new("Action 1"))
                .build(&ui);

            let disabled = Dropdown::new("dd-dis")
                .trigger(DropdownTrigger::Click)
                .disabled(true)
                .trigger_label("Disabled")
                .item(DropdownItem::new("Action 1"))
                .build(&ui);

            ElApp::new(row().padding(20.0).gap(16.0).child(controlled).child(disabled))
                .build(&ui)
        }

        let mut rt = Runtime::new(
            St {
                store: WidgetStore::new(),
                open: false,
            },
            view,
            (420.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-ctrl/popup"));

        // Clicking controlled trigger without updating state keeps it closed.
        let (tx, ty) = rt.find("dd-ctrl/trigger").unwrap();
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-ctrl/popup"));

        rt.update(|st, _| st.open = true);
        rt.frame(0.016);
        assert!(has_key(&rt, "dd-ctrl/popup"));

        // Disabled dropdown ignores click completely.
        let (dx, dy) = rt.find("dd-dis/trigger").unwrap();
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.016);
        assert!(!has_key(&rt, "dd-dis/popup"));
    }
}
