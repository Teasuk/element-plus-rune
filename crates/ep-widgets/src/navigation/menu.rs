//! Element Plus `2.14.10` `Menu`, `SubMenu`, `MenuItem`, and `MenuItemGroup` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/menu/` and
//! `.ref/element-plus/packages/theme-chalk/src/menu.scss`.
//!
//! Floating popups (horizontal submenus, ellipsis overflow menus, and collapsed vertical submenus)
//! are built strictly on `ep_primitives::primitives`:
//! - [`MenuSurfaceCard`], [`MenuRow`], [`MenuRowPalette`], and [`MenuFocusState`]
//! - [`PopupTriggerController`], [`PopupDismiss`], and [`PopperFrame`]
//!
//! All pointer hover tracking uses silent updates (`update_in_place_silent` + `tx.live_only()`)
//! with `Anim::INSTANT` and `Spring::NONE` to eliminate fast-sweep ghosting and keep idle frames
//! at 0 FPS. Vertical inline disclosure uses fixed-topology `MotionPrimitives::animated_disclosure_box`.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, HasPopup, KeyHandler, Spring, StateAccess, Transition,
    Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    IconSource, MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, MenuRow, MenuRowPalette,
    MenuSurfaceCard, MotionPrimitives, PopperFrame, PopupDismiss, PopupTriggerController,
    PopupTriggerMode, PopupTriggerState, Slot, attach_menu_kb_pointer_exit, handle_menu_key,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{Placement, mix, relative_luminance};

// Official Element Plus `theme-chalk/src/common/var.scss` `$menu` metrics.
const MENU_ITEM_HEIGHT: f32 = 56.0;
const MENU_SUB_ITEM_HEIGHT: f32 = 50.0;
const MENU_HORIZONTAL_HEIGHT: f32 = 60.0;
const MENU_HORIZONTAL_SUB_ITEM_HEIGHT: f32 = 36.0;
const MENU_BASE_LEVEL_PADDING: f32 = 20.0;
const MENU_LEVEL_PADDING: f32 = 20.0;
const MENU_ICON_WIDTH: f32 = 24.0;
const MENU_COLLAPSED_WIDTH: f32 = MENU_ICON_WIDTH + MENU_BASE_LEVEL_PADDING * 2.0; // 64px
const MENU_POPUP_MIN_WIDTH: f32 = 200.0;
const MENU_POPUP_PY: f32 = 5.0;
const MENU_POPUP_ROW_PX: f32 = 10.0;
const MENU_POPUP_SUB_PR: f32 = 32.0;
const MENU_DEFAULT_POPPER_OFFSET: f32 = 6.0;
const MENU_DEFAULT_SHOW_TIMEOUT: f32 = 0.15;
const MENU_DEFAULT_HIDE_TIMEOUT: f32 = 0.15;
const MENU_ELLIPSIS_INDEX: &str = "__el_menu_ellipsis__";
const MENU_ELLIPSIS_TRIGGER_WIDTH: f32 = 48.0;
const MENU_DEFAULT_KEY: &str = "ep-menu";

type MenuPathFn = Rc<dyn Fn(StateAccess<'_>, &str, &[String], &mut Tx)>;

/// Display orientation matching Element Plus `MenuProps['mode']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuMode {
    /// Horizontal top navigation bar with floating submenus.
    Horizontal,
    /// Vertical sidebar navigation with inline disclosure or collapsed popup rail.
    #[default]
    Vertical,
}

/// How horizontal and collapsed-vertical submenus open (`MenuProps['menuTrigger']`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuTrigger {
    /// Open submenus on pointer hover with delay and gap-bridging (`"hover"`, default).
    #[default]
    Hover,
    /// Open submenus on click (`"click"`).
    Click,
}

/// Entry node inside a [`Menu`], [`SubMenu`], or [`MenuItemGroup`].
#[derive(Clone)]
pub enum MenuNode {
    /// Actionable leaf item (`<el-menu-item>`).
    Item(MenuItem),
    /// Non-interactive titled group (`<el-menu-item-group>`).
    Group(MenuItemGroup),
    /// Expandable nested submenu (`<el-sub-menu>`).
    SubMenu(SubMenu),
}

impl From<MenuItem> for MenuNode {
    fn from(value: MenuItem) -> Self {
        Self::Item(value)
    }
}

impl From<MenuItemGroup> for MenuNode {
    fn from(value: MenuItemGroup) -> Self {
        Self::Group(value)
    }
}

impl From<SubMenu> for MenuNode {
    fn from(value: SubMenu) -> Self {
        Self::SubMenu(value)
    }
}

/// Actionable leaf item matching Element Plus `<el-menu-item>`.
#[derive(Clone)]
pub struct MenuItem {
    index: String,
    label: String,
    icon: Option<IconSource>,
    content: Option<Slot>,
    disabled: bool,
    danger: bool,
    push_end: bool,
}

impl MenuItem {
    /// Creates a menu item identified by `index` with display `label`.
    pub fn new(index: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            index: index.into(),
            label: label.into(),
            icon: None,
            content: None,
            disabled: false,
            danger: false,
            push_end: false,
        }
    }

    /// Creates a menu item with custom [`Slot`] content (e.g., a logo in horizontal mode).
    pub fn with_slot(index: impl Into<String>, slot: impl Into<Slot>) -> Self {
        Self {
            index: index.into(),
            label: String::new(),
            icon: None,
            content: Some(slot.into()),
            disabled: false,
            danger: false,
            push_end: false,
        }
    }

    /// Sets a leading icon (`el-icon`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets custom body content replacing the plain text label.
    pub fn content(mut self, slot: impl Into<Slot>) -> Self {
        self.content = Some(slot.into());
        self
    }

    /// Disables selection and hover feedback (`opacity: 0.25`, `not-allowed`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the item with semantic danger coloring.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// In horizontal mode, pushes subsequent items to the trailing edge (`margin-right: auto`).
    pub fn push_end(mut self, push_end: bool) -> Self {
        self.push_end = push_end;
        self
    }

    /// Returns this item's unique index string.
    pub fn index(&self) -> &str {
        &self.index
    }

    /// Returns this item's display label.
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Non-interactive titled section matching Element Plus `<el-menu-item-group>`.
#[derive(Clone)]
pub struct MenuItemGroup {
    title: String,
    children: Vec<MenuNode>,
}

impl MenuItemGroup {
    /// Creates a group header with `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            children: Vec::new(),
        }
    }

    /// Appends a [`MenuItem`] to this group.
    pub fn item(self, item: MenuItem) -> Self {
        self.child(item)
    }

    /// Appends a nested [`SubMenu`] to this group.
    pub fn sub_menu(self, sub: SubMenu) -> Self {
        self.child(sub)
    }

    /// Appends any [`MenuNode`] to this group.
    pub fn child(mut self, node: impl Into<MenuNode>) -> Self {
        self.children.push(node.into());
        self
    }

    /// Appends multiple [`MenuNode`] entries to this group.
    pub fn children(mut self, nodes: impl IntoIterator<Item = impl Into<MenuNode>>) -> Self {
        self.children.extend(nodes.into_iter().map(Into::into));
        self
    }
}

/// Expandable submenu matching Element Plus `<el-sub-menu>`.
#[derive(Clone)]
pub struct SubMenu {
    index: String,
    title: String,
    icon: Option<IconSource>,
    title_slot: Option<Slot>,
    disabled: bool,
    popper_offset: Option<f32>,
    show_timeout: Option<f32>,
    hide_timeout: Option<f32>,
    expand_close_icon: Option<IconSource>,
    expand_open_icon: Option<IconSource>,
    collapse_close_icon: Option<IconSource>,
    collapse_open_icon: Option<IconSource>,
    hide_arrow: bool,
    children: Vec<MenuNode>,
}

impl SubMenu {
    /// Creates a submenu identified by `index` with display `title`.
    pub fn new(index: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            index: index.into(),
            title: title.into(),
            icon: None,
            title_slot: None,
            disabled: false,
            popper_offset: None,
            show_timeout: None,
            hide_timeout: None,
            expand_close_icon: None,
            expand_open_icon: None,
            collapse_close_icon: None,
            collapse_open_icon: None,
            hide_arrow: false,
            children: Vec::new(),
        }
    }

    /// Sets a leading icon on the submenu title row.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Replaces the submenu title text with a custom [`Slot`].
    pub fn title_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.title_slot = Some(slot.into());
        self
    }

    /// Disables expanding and selecting this submenu.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the menu's `popper_offset` for this submenu's floating popup.
    pub fn popper_offset(mut self, offset: f32) -> Self {
        self.popper_offset = Some(offset.max(0.0));
        self
    }

    /// Overrides hover enter delay in seconds before opening this popup submenu.
    pub fn show_timeout(mut self, secs: f32) -> Self {
        self.show_timeout = Some(secs.max(0.0));
        self
    }

    /// Overrides hover leave delay in seconds before closing this popup submenu.
    pub fn hide_timeout(mut self, secs: f32) -> Self {
        self.hide_timeout = Some(secs.max(0.0));
        self
    }

    /// Custom icon when menu is expanded and submenu is closed.
    pub fn expand_close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_close_icon = Some(icon.into());
        self
    }

    /// Custom icon when menu is expanded and submenu is open.
    pub fn expand_open_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_open_icon = Some(icon.into());
        self
    }

    /// Custom icon when menu is collapsed/popup and submenu is closed.
    pub fn collapse_close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.collapse_close_icon = Some(icon.into());
        self
    }

    /// Custom icon when menu is collapsed/popup and submenu is open.
    pub fn collapse_open_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.collapse_open_icon = Some(icon.into());
        self
    }

    /// Hides the trailing expand chevron (used by the ellipsis overflow menu).
    pub fn hide_arrow(mut self, hide: bool) -> Self {
        self.hide_arrow = hide;
        self
    }

    /// Appends a [`MenuItem`] child.
    pub fn item(self, item: MenuItem) -> Self {
        self.child(item)
    }

    /// Appends a [`MenuItemGroup`] child.
    pub fn group(self, group: MenuItemGroup) -> Self {
        self.child(group)
    }

    /// Appends a nested [`SubMenu`] child.
    pub fn sub_menu(self, sub: SubMenu) -> Self {
        self.child(sub)
    }

    /// Appends any [`MenuNode`] child.
    pub fn child(mut self, node: impl Into<MenuNode>) -> Self {
        self.children.push(node.into());
        self
    }

    /// Appends multiple [`MenuNode`] children.
    pub fn children(mut self, nodes: impl IntoIterator<Item = impl Into<MenuNode>>) -> Self {
        self.children.extend(nodes.into_iter().map(Into::into));
        self
    }

    /// Returns this submenu's unique index string.
    pub fn index(&self) -> &str {
        &self.index
    }
}

/// Element Plus `2.14.10` `Menu` builder (`<el-menu>`).
pub struct Menu {
    key: String,
    mode: MenuMode,
    default_active: Option<String>,
    active: Option<String>,
    default_openeds: Vec<String>,
    openeds: Option<Vec<String>>,
    unique_opened: bool,
    menu_trigger: MenuTrigger,
    collapse: bool,
    collapse_transition: bool,
    ellipsis: bool,
    ellipsis_icon: Option<IconSource>,
    ellipsis_limit: Option<usize>,
    popper_offset: f32,
    close_on_click_outside: bool,
    background_color: Option<Color>,
    text_color: Option<Color>,
    active_text_color: Option<Color>,
    width: Option<f32>,
    max_width: Option<f32>,
    height: Option<f32>,
    show_border: bool,
    nodes: Vec<MenuNode>,
    on_select: Option<MenuPathFn>,
    on_open: Option<MenuPathFn>,
    on_close: Option<MenuPathFn>,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    /// Creates a vertical Element Plus menu with default theme colors and uncontrolled state.
    pub fn new() -> Self {
        Self {
            key: MENU_DEFAULT_KEY.to_owned(),
            mode: MenuMode::Vertical,
            default_active: None,
            active: None,
            default_openeds: Vec::new(),
            openeds: None,
            unique_opened: false,
            menu_trigger: MenuTrigger::Hover,
            collapse: false,
            collapse_transition: true,
            ellipsis: true,
            ellipsis_icon: None,
            ellipsis_limit: None,
            popper_offset: MENU_DEFAULT_POPPER_OFFSET,
            close_on_click_outside: false,
            background_color: None,
            text_color: None,
            active_text_color: None,
            width: None,
            max_width: None,
            height: None,
            show_border: true,
            nodes: Vec::new(),
            on_select: None,
            on_open: None,
            on_close: None,
        }
    }

    /// Sets the stable element and `WidgetStore` key for this menu instance.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets display mode (`Horizontal` or `Vertical`).
    pub fn mode(mut self, mode: MenuMode) -> Self {
        self.mode = mode;
        self
    }

    /// Initial active menu item index for uncontrolled mode.
    pub fn default_active(mut self, index: impl Into<String>) -> Self {
        self.default_active = Some(index.into());
        self
    }

    /// Controlled active menu item index (overrides uncontrolled internal state).
    pub fn active(mut self, index: impl Into<String>) -> Self {
        self.active = Some(index.into());
        self
    }

    /// Initial open submenu indices for vertical uncontrolled mode.
    pub fn default_openeds(mut self, openeds: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.default_openeds = openeds.into_iter().map(Into::into).collect();
        self
    }

    /// Controlled open submenu indices for vertical mode.
    pub fn openeds(mut self, openeds: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.openeds = Some(openeds.into_iter().map(Into::into).collect());
        self
    }

    /// Keeps only one submenu branch open at a time in vertical mode (`unique-opened`).
    pub fn unique_opened(mut self, unique: bool) -> Self {
        self.unique_opened = unique;
        self
    }

    /// How submenus open in horizontal and collapsed-vertical modes (`Hover` or `Click`).
    pub fn menu_trigger(mut self, trigger: MenuTrigger) -> Self {
        self.menu_trigger = trigger;
        self
    }

    /// Collapses a vertical menu into a `64px` icon rail with floating popups and tooltips.
    pub fn collapse(mut self, collapse: bool) -> Self {
        self.collapse = collapse;
        self
    }

    /// Enables or disables the width animation when toggling `collapse` (default `true`).
    pub fn collapse_transition(mut self, enabled: bool) -> Self {
        self.collapse_transition = enabled;
        self
    }

    /// Enables automatic overflow collapsing into a `More` submenu in horizontal mode (default `true`).
    pub fn ellipsis(mut self, ellipsis: bool) -> Self {
        self.ellipsis = ellipsis;
        self
    }

    /// Custom icon for the horizontal overflow trigger (defaults to official `MORE`).
    pub fn ellipsis_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.ellipsis_icon = Some(icon.into());
        self
    }

    /// Optional explicit cap on visible top-level horizontal items when `ellipsis` is `true`.
    pub fn ellipsis_limit(mut self, max_visible: usize) -> Self {
        self.ellipsis_limit = Some(max_visible);
        self
    }

    /// Default offset in logical pixels between a submenu trigger and its floating popup (`6.0`).
    pub fn popper_offset(mut self, offset: f32) -> Self {
        self.popper_offset = offset.max(0.0);
        self
    }

    /// Closes open vertical submenus when pressing outside the menu (default `false`).
    pub fn close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    /// Overrides menu background color (`background-color`). Hover fill auto-darkens by 20%
    /// matching Element Plus `TinyColor(bg).shade(20)`.
    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    /// Overrides resting item text/icon color (`text-color`).
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Overrides active item text and horizontal active underline color (`active-text-color`).
    pub fn active_text_color(mut self, color: Color) -> Self {
        self.active_text_color = Some(color);
        self
    }

    /// Explicit width for vertical expanded mode.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Maximum width constraint (useful for horizontal ellipsis demos such as `max-width: 600px`).
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width.max(0.0));
        self
    }

    /// Explicit minimum height constraint.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Controls whether the structural `1px` edge border (bottom in horizontal, right in vertical) renders.
    pub fn border(mut self, show: bool) -> Self {
        self.show_border = show;
        self
    }

    /// Typed callback invoked when a leaf item is selected: `(state, index, index_path)`.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &[String]) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(move |s, idx, path, _| {
            f(s.downcast::<S>(), idx, path);
        }));
        self
    }

    /// Typed callback variant receiving `&mut Tx`.
    pub fn on_select_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(move |s, idx, path, tx| {
            f(s.downcast::<S>(), idx, path, tx);
        }));
        self
    }

    /// State-erased selection callback.
    pub fn on_select_any(mut self, f: impl Fn(&str, &[String], &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |_, idx, path, tx| {
            f(idx, path, tx);
        }));
        self
    }

    /// Typed callback invoked when a submenu opens: `(state, index, index_path)`.
    pub fn on_open<S: 'static>(mut self, f: impl Fn(&mut S, &str, &[String]) + 'static) -> Self {
        self.on_open = Some(Rc::new(move |s, idx, path, _| {
            f(s.downcast::<S>(), idx, path);
        }));
        self
    }

    /// State-erased submenu open callback.
    pub fn on_open_any(mut self, f: impl Fn(&str, &[String], &mut Tx) + 'static) -> Self {
        self.on_open = Some(Rc::new(move |_, idx, path, tx| {
            f(idx, path, tx);
        }));
        self
    }

    /// Typed callback invoked when a submenu closes: `(state, index, index_path)`.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &str, &[String]) + 'static) -> Self {
        self.on_close = Some(Rc::new(move |s, idx, path, _| {
            f(s.downcast::<S>(), idx, path);
        }));
        self
    }

    /// State-erased submenu close callback.
    pub fn on_close_any(mut self, f: impl Fn(&str, &[String], &mut Tx) + 'static) -> Self {
        self.on_close = Some(Rc::new(move |_, idx, path, tx| {
            f(idx, path, tx);
        }));
        self
    }

    /// Appends a top-level [`MenuItem`].
    pub fn item(self, item: MenuItem) -> Self {
        self.child(item)
    }

    /// Appends a top-level [`MenuItemGroup`].
    pub fn group(self, group: MenuItemGroup) -> Self {
        self.child(group)
    }

    /// Appends a top-level [`SubMenu`].
    pub fn sub_menu(self, sub: SubMenu) -> Self {
        self.child(sub)
    }

    /// Appends any top-level [`MenuNode`].
    pub fn child(mut self, node: impl Into<MenuNode>) -> Self {
        self.nodes.push(node.into());
        self
    }

    /// Appends multiple top-level [`MenuNode`] entries.
    pub fn children(mut self, nodes: impl IntoIterator<Item = impl Into<MenuNode>>) -> Self {
        self.nodes.extend(nodes.into_iter().map(Into::into));
        self
    }

    /// Builds the interactive Element Plus `Menu` element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let palette = resolve_menu_palette(
            theme,
            self.background_color,
            self.text_color,
            self.active_text_color,
        );
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let menu_key = self.key.clone();

        // Seed uncontrolled defaults once per mounted instance.
        let mut rt = store
            .get::<MenuRuntimeState>(&scope, &menu_key)
            .unwrap_or_default();
        if !rt.initialized {
            rt.initialized = true;
            rt.active_index = self.default_active.clone();
            rt.openeds = self.default_openeds.clone();
            store.set_silent(&scope, &menu_key, rt.clone());
        }

        let active_index = self.active.as_deref().or(rt.active_index.as_deref());
        let active_index_owned = active_index.map(str::to_owned);
        let active_path: Vec<String> = active_index
            .and_then(|idx| find_node_path(&self.nodes, idx))
            .unwrap_or_default();
        let effective_openeds: Vec<String> = self
            .openeds
            .clone()
            .unwrap_or_else(|| rt.openeds.clone());

        let shared = MenuShared {
            key: menu_key.clone(),
            scope: scope.clone(),
            store: store.clone(),
            palette,
            mode: self.mode,
            trigger: self.menu_trigger,
            collapse: self.mode == MenuMode::Vertical && self.collapse,
            unique_opened: self.unique_opened,
            active_controlled: self.active.is_some(),
            openeds_controlled: self.openeds.is_some(),
            popper_offset: self.popper_offset,
            on_select: self.on_select.clone(),
            on_open: self.on_open.clone(),
            on_close: self.on_close.clone(),
            active_index: active_index_owned,
            active_path,
            openeds: effective_openeds,
            focus: rt.focus.clone(),
        };

        let mut root_el = match self.mode {
            MenuMode::Horizontal => {
                let effective_nodes = if self.ellipsis {
                    let container_w = self.max_width.or(rt.container_width);
                    let visible = compute_visible_horizontal_count(
                        &self.nodes,
                        container_w,
                        self.ellipsis_limit,
                    );
                    split_ellipsis_nodes(
                        &self.nodes,
                        visible,
                        self.ellipsis_icon.clone(),
                        self.popper_offset,
                    )
                } else {
                    self.nodes.clone()
                };
                build_horizontal_menu(&shared, &effective_nodes, self.show_border, self.max_width, cx)
            }
            MenuMode::Vertical => build_vertical_menu(
                &shared,
                &self.nodes,
                self.show_border,
                self.width,
                self.height,
                self.collapse_transition,
                cx,
            ),
        };

        if self.mode == MenuMode::Horizontal && self.ellipsis && self.max_width.is_none() {
            let st_l = store.clone();
            let sc_l = scope.clone();
            let mk_l = menu_key.clone();
            let nodes_l = self.nodes.clone();
            let limit_l = self.ellipsis_limit;
            root_el = root_el.on_layout_any(move |rect, tx| {
                let w = rect[2];
                if !w.is_finite() || w <= 1.0 {
                    tx.live_only();
                    return;
                }
                let mut changed = false;
                st_l.update_in_place_silent(&sc_l, &mk_l, MenuRuntimeState::default, |state| {
                    let prev_vis =
                        compute_visible_horizontal_count(&nodes_l, state.container_width, limit_l);
                    let next_vis = compute_visible_horizontal_count(&nodes_l, Some(w), limit_l);
                    state.container_width = Some(w);
                    if prev_vis != next_vis {
                        changed = true;
                    }
                });
                if changed {
                    st_l.update(&sc_l, &mk_l, MenuRuntimeState::default, |_| {});
                } else {
                    tx.live_only();
                }
            });
        }

        if self.close_on_click_outside
            && self.mode == MenuMode::Vertical
            && !shared.collapse
            && !shared.openeds.is_empty()
        {
            let st_c = store.clone();
            let sc_c = scope.clone();
            let mk_c = menu_key.clone();
            let close_cb = shared.on_close.clone();
            let openeds_ctrl = shared.openeds_controlled;
            let openeds_snap = shared.openeds.clone();
            let all_nodes = self.nodes.clone();
            PopupDismiss::new(
                format!("{menu_key}/outside-scrim"),
                TxHandler::from_erased(move |mut s, tx| {
                    let closed = if openeds_ctrl {
                        openeds_snap.clone()
                    } else {
                        let mut removed = Vec::new();
                        st_c.update(&sc_c, &mk_c, MenuRuntimeState::default, |state| {
                            removed = std::mem::take(&mut state.openeds);
                        });
                        removed
                    };
                    if let Some(cb) = &close_cb {
                        for id in &closed {
                            let path = find_node_path(&all_nodes, id)
                                .unwrap_or_else(|| vec![id.clone()]);
                            cb(s.reborrow(), id, &path, tx);
                        }
                    }
                }),
            )
            .protect_popup(menu_key.clone())
            .push(cx);
        }

        root_el
    }
}

/// Resolved Element Plus `menu.scss` color palette (supports light, dark, and custom hex bars).
#[derive(Clone, Copy, Debug, PartialEq)]
struct MenuPalette {
    bg: Color,
    popup_bg: Color,
    text: Color,
    hover_text: Color,
    active_text: Color,
    hover_bg: Color,
    press_bg: Color,
    border: Color,
    group_title: Color,
    is_custom_bg: bool,
    is_dark_surface: bool,
}

fn resolve_menu_palette(
    theme: &ElTheme,
    bg_override: Option<Color>,
    text_override: Option<Color>,
    active_override: Option<Color>,
) -> MenuPalette {
    let is_custom_bg = bg_override.is_some();
    let bg = bg_override.unwrap_or(theme.fill_color_blank);
    let popup_bg = bg_override.unwrap_or(theme.bg_color_overlay);
    let is_dark_surface = relative_luminance(bg) < 0.35;
    let text = text_override.unwrap_or(theme.text_color_primary);
    let active_text = active_override.unwrap_or(theme.primary.base);
    let hover_text = text_override.unwrap_or(theme.primary.base);
    // Official `use-menu-color.ts`: `new TinyColor(bg).shade(20)` mixes 20% toward black in sRGB.
    let (hover_bg, press_bg) = if let Some(custom_bg) = bg_override {
        (
            mix(custom_bg, Color::BLACK, 0.20),
            mix(custom_bg, Color::BLACK, 0.30),
        )
    } else {
        (theme.primary.light_9, theme.primary.light_8)
    };
    let border = if is_custom_bg && is_dark_surface {
        mix(bg, Color::BLACK, 0.15)
    } else {
        theme.border_color
    };
    let group_title = if is_custom_bg && is_dark_surface {
        text.alpha(0.65)
    } else {
        theme.text_color_secondary
    };
    MenuPalette {
        bg,
        popup_bg,
        text,
        hover_text,
        active_text,
        hover_bg,
        press_bg,
        border,
        group_title,
        is_custom_bg,
        is_dark_surface,
    }
}

impl MenuPalette {
    fn row_palette(
        &self,
        theme: &ElTheme,
        selected: bool,
        has_active_child: bool,
        danger: bool,
        disabled: bool,
    ) -> MenuRowPalette {
        if disabled {
            return MenuRowPalette {
                fg: self.text,
                bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                active_fg: None,
                press_bg: Color::TRANSPARENT,
            };
        }
        if danger {
            return MenuRowPalette {
                fg: theme.danger.base,
                bg: Color::TRANSPARENT,
                active_bg: if self.is_custom_bg {
                    self.hover_bg
                } else {
                    theme.danger.light_9
                },
                active_fg: Some(theme.danger.base),
                press_bg: if self.is_custom_bg {
                    self.press_bg
                } else {
                    theme.danger.light_8
                },
            };
        }
        let fg = if selected || has_active_child {
            self.active_text
        } else {
            self.text
        };
        let active_fg = if selected {
            Some(self.active_text)
        } else if self.is_custom_bg {
            Some(if has_active_child {
                self.active_text
            } else {
                self.text
            })
        } else {
            Some(self.hover_text)
        };
        MenuRowPalette {
            fg,
            bg: Color::TRANSPARENT,
            active_bg: self.hover_bg,
            active_fg,
            press_bg: self.press_bg,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct MenuRuntimeState {
    initialized: bool,
    active_index: Option<String>,
    openeds: Vec<String>,
    focus: MenuFocusState,
    container_width: Option<f32>,
}

struct MenuShared {
    key: String,
    scope: String,
    store: WidgetStore,
    palette: MenuPalette,
    mode: MenuMode,
    trigger: MenuTrigger,
    collapse: bool,
    unique_opened: bool,
    active_controlled: bool,
    openeds_controlled: bool,
    popper_offset: f32,
    on_select: Option<MenuPathFn>,
    on_open: Option<MenuPathFn>,
    on_close: Option<MenuPathFn>,
    active_index: Option<String>,
    active_path: Vec<String>,
    openeds: Vec<String>,
    focus: MenuFocusState,
}

impl MenuShared {
    fn is_item_active(&self, index: &str) -> bool {
        self.active_index.as_deref() == Some(index)
    }

    fn is_submenu_active(&self, index: &str) -> bool {
        self.active_path
            .iter()
            .take(self.active_path.len().saturating_sub(1))
            .any(|seg| seg == index)
    }

    fn is_vertical_open(&self, index: &str) -> bool {
        self.openeds.iter().any(|id| id == index)
    }

    fn is_popup_open(&self, index: &str) -> bool {
        self.focus.active_path.iter().any(|id| id == index)
    }

    fn sub_trigger_key(&self, index: &str) -> String {
        format!("{}/sub/{index}", self.key)
    }

    fn sub_card_key(&self, index: &str) -> String {
        format!("{}/pop/{index}", self.key)
    }

    fn sub_shell_key(&self, index: &str) -> String {
        format!("{}/shell/{index}", self.key)
    }

    fn ctrl_key(&self, index: &str) -> String {
        format!("{}/ctrl/{index}", self.key)
    }
}

/// Owned navigation tree mirroring [`MenuNode`] so `handle_menu_key` runs cleanly inside closures.
#[derive(Clone)]
struct NavEntry {
    id: String,
    disabled: bool,
    kind: NavEntryKind,
}

#[derive(Clone)]
enum NavEntryKind {
    Group(Vec<NavEntry>),
    Leaf,
    Submenu(Vec<NavEntry>),
}

impl MenuNavItem for NavEntry {
    fn nav_id(&self) -> &str {
        &self.id
    }

    fn nav_disabled(&self) -> bool {
        self.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        match &self.kind {
            NavEntryKind::Group(children) => MenuNavKind::Group(children),
            NavEntryKind::Leaf => MenuNavKind::Leaf,
            NavEntryKind::Submenu(children) => MenuNavKind::Submenu(children),
        }
    }
}

fn to_nav_entries(nodes: &[MenuNode]) -> Vec<NavEntry> {
    nodes
        .iter()
        .map(|node| match node {
            MenuNode::Item(it) => NavEntry {
                id: it.index.clone(),
                disabled: it.disabled,
                kind: NavEntryKind::Leaf,
            },
            MenuNode::Group(gr) => NavEntry {
                id: String::new(),
                disabled: false,
                kind: NavEntryKind::Group(to_nav_entries(&gr.children)),
            },
            MenuNode::SubMenu(sub) => NavEntry {
                id: sub.index.clone(),
                disabled: sub.disabled,
                kind: NavEntryKind::Submenu(to_nav_entries(&sub.children)),
            },
        })
        .collect()
}

fn find_node_path(nodes: &[MenuNode], target: &str) -> Option<Vec<String>> {
    for node in nodes {
        match node {
            MenuNode::Item(it) if it.index == target => return Some(vec![it.index.clone()]),
            MenuNode::Group(gr) => {
                if let Some(p) = find_node_path(&gr.children, target) {
                    return Some(p);
                }
            }
            MenuNode::SubMenu(sub) => {
                if sub.index == target {
                    return Some(vec![sub.index.clone()]);
                }
                if let Some(mut child_path) = find_node_path(&sub.children, target) {
                    let mut full = Vec::with_capacity(child_path.len() + 1);
                    full.push(sub.index.clone());
                    full.append(&mut child_path);
                    return Some(full);
                }
            }
            _ => {}
        }
    }
    None
}

fn estimate_node_width(node: &MenuNode) -> f32 {
    match node {
        MenuNode::Item(it) => {
            if it.content.is_some() && it.label.is_empty() {
                120.0
            } else {
                let text_w = estimate_text_width(&it.label);
                let icon_w = if it.icon.is_some() { 24.0 } else { 0.0 };
                MENU_BASE_LEVEL_PADDING * 2.0 + icon_w + text_w
            }
        }
        MenuNode::SubMenu(sub) => {
            let text_w = estimate_text_width(&sub.title);
            let icon_w = if sub.icon.is_some() { 24.0 } else { 0.0 };
            let arrow_w = if sub.hide_arrow { 0.0 } else { 20.0 };
            MENU_BASE_LEVEL_PADDING * 2.0 + icon_w + text_w + arrow_w
        }
        MenuNode::Group(_) => 0.0,
    }
}

fn estimate_text_width(s: &str) -> f32 {
    let mut w = 0.0f32;
    for ch in s.chars() {
        if ch.is_ascii() {
            w += if ch.is_ascii_uppercase() { 8.5 } else { 7.2 };
        } else {
            w += 14.0;
        }
    }
    w
}

fn compute_visible_horizontal_count(
    nodes: &[MenuNode],
    container_w: Option<f32>,
    explicit_limit: Option<usize>,
) -> usize {
    if let Some(lim) = explicit_limit {
        return lim.min(nodes.len());
    }
    let Some(max_w) = container_w else {
        return nodes.len();
    };
    let widths: Vec<f32> = nodes.iter().map(estimate_node_width).collect();
    let total: f32 = widths.iter().sum();
    if total <= max_w + 0.5 {
        return nodes.len();
    }
    let budget = (max_w - MENU_ELLIPSIS_TRIGGER_WIDTH).max(0.0);
    let mut used = 0.0;
    let mut count = 0usize;
    for w in widths {
        if used + w <= budget {
            used += w;
            count += 1;
        } else {
            break;
        }
    }
    count
}

fn split_ellipsis_nodes(
    nodes: &[MenuNode],
    visible: usize,
    ellipsis_icon: Option<IconSource>,
    popper_offset: f32,
) -> Vec<MenuNode> {
    if visible >= nodes.len() {
        return nodes.to_vec();
    }
    let mut out = nodes[..visible].to_vec();
    let overflow = nodes[visible..].to_vec();
    let more = SubMenu::new(MENU_ELLIPSIS_INDEX, "")
        .icon(ellipsis_icon.unwrap_or_else(|| IconSource::from(&core_icons::MORE)))
        .hide_arrow(true)
        .popper_offset(popper_offset)
        .children(overflow);
    out.push(MenuNode::SubMenu(more));
    out
}

fn build_popup_controller(
    shared: &MenuShared,
    sub_index: &str,
    path: Vec<String>,
    depth: usize,
    show_timeout: Option<f32>,
    hide_timeout: Option<f32>,
    disabled: bool,
) -> PopupTriggerController {
    let modes = match shared.trigger {
        MenuTrigger::Hover => vec![PopupTriggerMode::Hover, PopupTriggerMode::Click],
        MenuTrigger::Click => vec![PopupTriggerMode::Click],
    };
    let store = shared.store.clone();
    let scope = shared.scope.clone();
    let menu_key = shared.key.clone();
    let on_open = shared.on_open.clone();
    let on_close = shared.on_close.clone();
    let sub_id = sub_index.to_owned();
    let path_cb = path.clone();

    PopupTriggerController::new(shared.ctrl_key(sub_index))
        .modes(modes)
        .mouse_enter_delay(show_timeout.unwrap_or(MENU_DEFAULT_SHOW_TIMEOUT))
        .mouse_leave_delay(hide_timeout.unwrap_or(MENU_DEFAULT_HIDE_TIMEOUT))
        .disabled(disabled)
        .on_open_change_erased(Rc::new(move |s, want_open, tx| {
            if want_open {
                let mut opened = false;
                store.update(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                    if rt.focus.active_path != path_cb {
                        rt.focus.active_path = path_cb.clone();
                        opened = true;
                    }
                    rt.focus.kb_active_id = None;
                });
                if opened {
                    if let Some(cb) = &on_open {
                        cb(s, &sub_id, &path_cb, tx);
                    }
                } else {
                    tx.live_only();
                }
            } else {
                // Snapshot active_path first so checking sibling/descendant hover states never
                // re-enters `WidgetStore`'s `RefCell` while mutably borrowed.
                let active_snap = store
                    .get::<MenuRuntimeState>(&scope, &menu_key)
                    .map(|rt| rt.focus.active_path)
                    .unwrap_or_default();
                if active_snap.get(depth).map(String::as_str) != Some(sub_id.as_str()) {
                    tx.live_only();
                    return;
                }
                let has_hovered_descendant = active_snap.iter().skip(depth + 1).any(|desc_id| {
                    let ck = format!("{menu_key}/ctrl/{desc_id}");
                    store
                        .get::<PopupTriggerState>(&scope, &ck)
                        .is_some_and(|st| st.trigger_hovered || st.popup_hovered)
                });
                if has_hovered_descendant {
                    tx.live_only();
                    return;
                }
                // Walk upward to close any unhovered ancestor popups when leaving a nested card.
                let mut keep_len = depth;
                while keep_len > 0 {
                    let anc_id = &active_snap[keep_len - 1];
                    let ck = format!("{menu_key}/ctrl/{anc_id}");
                    let anc_hovered = store
                        .get::<PopupTriggerState>(&scope, &ck)
                        .is_some_and(|st| st.trigger_hovered || st.popup_hovered);
                    if anc_hovered {
                        break;
                    }
                    keep_len -= 1;
                }
                let mut closed_ids: Vec<String> = Vec::new();
                store.update(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                    if rt.focus.active_path.get(depth).map(String::as_str) == Some(sub_id.as_str())
                        && keep_len <= rt.focus.active_path.len()
                    {
                        closed_ids = rt.focus.active_path.drain(keep_len..).collect();
                        if rt.focus.active_path.is_empty() {
                            rt.focus.kb_active_id = None;
                        }
                    }
                });
                if !closed_ids.is_empty() {
                    if let Some(cb) = &on_close {
                        let mut s_mut = s;
                        for cid in closed_ids.iter().rev() {
                            let cpath = if cid == &sub_id {
                                path_cb.clone()
                            } else {
                                vec![cid.clone()]
                            };
                            cb(s_mut.reborrow(), cid, &cpath, tx);
                        }
                    }
                } else {
                    tx.live_only();
                }
            }
        }))
}

fn clear_all_popups(store: &WidgetStore, scope: &str, menu_key: &str) {
    let mut active_ids = Vec::new();
    store.update(scope, menu_key, MenuRuntimeState::default, |rt| {
        active_ids = std::mem::take(&mut rt.focus.active_path);
        rt.focus.reset();
    });
    for id in active_ids {
        let ck = format!("{menu_key}/ctrl/{id}");
        store.update_silent(scope, &ck, PopupTriggerState::default, |st| {
            st.open = false;
            st.opened_by_hover = false;
            st.trigger_hovered = false;
            st.popup_hovered = false;
        });
    }
}

fn make_select_handler(
    shared: &MenuShared,
    index: &str,
    path: &[String],
    close_popups: bool,
) -> TxHandler {
    let store = shared.store.clone();
    let scope = shared.scope.clone();
    let menu_key = shared.key.clone();
    let active_controlled = shared.active_controlled;
    let on_select = shared.on_select.clone();
    let idx = index.to_owned();
    let path_owned = path.to_vec();

    TxHandler::from_erased(move |s, tx| {
        if !active_controlled {
            store.update(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                rt.active_index = Some(idx.clone());
            });
        }
        if close_popups {
            clear_all_popups(&store, &scope, &menu_key);
        }
        if let Some(cb) = &on_select {
            cb(s, &idx, &path_owned, tx);
        }
    })
}

fn make_vertical_toggle_handler(
    shared: &MenuShared,
    all_nodes: &[MenuNode],
    sub_index: &str,
    path: &[String],
) -> TxHandler {
    let store = shared.store.clone();
    let scope = shared.scope.clone();
    let menu_key = shared.key.clone();
    let unique_opened = shared.unique_opened;
    let openeds_controlled = shared.openeds_controlled;
    let on_open = shared.on_open.clone();
    let on_close = shared.on_close.clone();
    let idx = sub_index.to_owned();
    let path_owned = path.to_vec();
    let nodes_owned = all_nodes.to_vec();

    TxHandler::from_erased(move |mut s, tx| {
        let mut did_open = false;
        let mut closed_siblings: Vec<String> = Vec::new();
        if openeds_controlled {
            let currently_open = store
                .get::<MenuRuntimeState>(&scope, &menu_key)
                .is_some_and(|rt| rt.openeds.iter().any(|x| x == &idx));
            did_open = !currently_open;
        } else {
            store.update(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                if let Some(pos) = rt.openeds.iter().position(|x| x == &idx) {
                    rt.openeds.remove(pos);
                    did_open = false;
                } else {
                    if unique_opened {
                        let ancestors = &path_owned;
                        rt.openeds.retain(|existing| {
                            let keep = ancestors.iter().any(|a| a == existing);
                            if !keep {
                                closed_siblings.push(existing.clone());
                            }
                            keep
                        });
                    }
                    rt.openeds.push(idx.clone());
                    did_open = true;
                }
            });
        }
        if did_open {
            if let Some(cb) = &on_close {
                for sib in &closed_siblings {
                    let sib_path = find_node_path(&nodes_owned, sib)
                        .unwrap_or_else(|| vec![sib.clone()]);
                    cb(s.reborrow(), sib, &sib_path, tx);
                }
            }
            if let Some(cb) = &on_open {
                cb(s, &idx, &path_owned, tx);
            }
        } else if let Some(cb) = &on_close {
            cb(s, &idx, &path_owned, tx);
        }
    })
}

fn build_horizontal_menu(
    shared: &MenuShared,
    nodes: &[MenuNode],
    show_border: bool,
    max_width: Option<f32>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let pal = shared.palette;

    let mut bar = row()
        .key(shared.key.clone())
        .role("menubar")
        .w_full()
        .h(MENU_HORIZONTAL_HEIGHT)
        .min_w(0.0)
        .fill(pal.bg)
        .center_y()
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

    if let Some(mw) = max_width {
        bar = bar.max_w(mw);
    }
    if show_border {
        bar = bar
            .border_sides([0.0, 0.0, 1.0, 0.0], pal.border)
            .border_layout();
    }

    let nav_root = to_nav_entries(nodes);
    let mut open_popup_keys: Vec<String> = Vec::new();
    let mut open_root_trigger: Option<String> = None;

    for node in nodes {
        match node {
            MenuNode::Item(it) => {
                let active = shared.is_item_active(&it.index);
                let path = vec![it.index.clone()];
                let item_el = build_horizontal_item(shared, it, active, &path, theme, cx);
                bar = bar.child(item_el);
                if it.push_end {
                    bar = bar.child(el().grow(1.0).min_w(0.0));
                }
            }
            MenuNode::SubMenu(sub) => {
                let path = vec![sub.index.clone()];
                let active = shared.is_submenu_active(&sub.index);
                let is_open = shared.is_popup_open(&sub.index);
                if is_open {
                    open_root_trigger = Some(shared.sub_trigger_key(&sub.index));
                }
                let trig_el = build_horizontal_submenu_trigger(
                    shared,
                    sub,
                    active,
                    is_open,
                    path.clone(),
                    theme,
                    cx,
                );
                bar = bar.child(trig_el);

                if is_open && !sub.disabled {
                    emit_popup_cascade(
                        shared,
                        &nav_root,
                        sub,
                        path,
                        0,
                        Placement::BottomStart,
                        &mut open_popup_keys,
                        cx,
                    );
                }
            }
            MenuNode::Group(gr) => {
                for child in &gr.children {
                    if let MenuNode::Item(it) = child {
                        let active = shared.is_item_active(&it.index);
                        let path = vec![it.index.clone()];
                        bar = bar.child(build_horizontal_item(shared, it, active, &path, theme, cx));
                    }
                }
            }
        }
    }

    if !open_popup_keys.is_empty() {
        let st_d = shared.store.clone();
        let sc_d = shared.scope.clone();
        let mk_d = shared.key.clone();
        let close_cb = shared.on_close.clone();
        let closed_ids = shared.focus.active_path.clone();
        let nodes_snap = nodes.to_vec();
        let mut dismiss = PopupDismiss::new(
            format!("{}/scrim", shared.key),
            TxHandler::from_erased(move |mut s, tx| {
                clear_all_popups(&st_d, &sc_d, &mk_d);
                if let Some(cb) = &close_cb {
                    for cid in closed_ids.iter().rev() {
                        let cpath = find_node_path(&nodes_snap, cid)
                            .unwrap_or_else(|| vec![cid.clone()]);
                        cb(s.reborrow(), cid, &cpath, tx);
                    }
                }
            }),
        )
        .protect_popups(open_popup_keys);
        if let Some(trig) = open_root_trigger {
            dismiss = dismiss.protect_trigger(trig);
        }
        dismiss.push(cx);
    }

    bar
}

fn build_horizontal_item(
    shared: &MenuShared,
    item: &MenuItem,
    active: bool,
    path: &[String],
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let pal = shared.palette;
    let fg = if item.disabled {
        pal.text
    } else if active {
        pal.active_text
    } else if item.danger {
        theme.danger.base
    } else {
        pal.text
    };
    let hover_fg = if item.disabled {
        None
    } else if active {
        Some(pal.active_text)
    } else if item.danger {
        Some(theme.danger.base)
    } else {
        Some(pal.hover_text)
    };
    let border_c = if active && !item.disabled {
        pal.active_text
    } else {
        Color::TRANSPARENT
    };

    let mut item_el = row()
        .key(format!("{}/item/{}", shared.key, item.index))
        .role("menuitem")
        .w_fit()
        .h_full()
        .px(MENU_BASE_LEVEL_PADDING)
        .gap(5.0)
        .center_y()
        .border_sides([0.0, 0.0, 2.0, 0.0], border_c)
        .fill(Color::TRANSPARENT)
        .motion(Spring::NONE)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .press_motion(Anim::INSTANT, Anim::INSTANT)
        .keyboard_focus_only()
        .a11y_selected(active);

    if item.disabled {
        item_el = item_el.opacity(0.25).cursor(Cursor::NotAllowed).disabled(true);
    } else {
        let hover_bg = if pal.is_custom_bg {
            pal.hover_bg
        } else {
            theme.primary.light_9
        };
        item_el = item_el
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .hover_fill(hover_bg)
            .press_fill(pal.press_bg)
            .focusable(true)
            .press_on_return()
            .focus_ring(2.0, -2.0, theme.primary.light_5)
            .on_press(make_select_handler(shared, &item.index, path, true));
    }

    if let Some(ref ic) = item.icon {
        let mut icon = ElIcon::new(ic.clone()).size(18.0).color(fg);
        if let Some(hf) = hover_fg {
            icon = icon.group_color(hf);
        }
        item_el = item_el.child(el().w(MENU_ICON_WIDTH).center().child(icon.build(cx)));
    }
    if let Some(ref slot) = item.content {
        item_el = item_el.child(slot.render_styled(cx, theme.font_base(), fg));
    } else if !item.label.is_empty() {
        let mut lbl = text(item.label.clone()).font(theme.font_base()).color(fg);
        if let Some(hf) = hover_fg {
            lbl = lbl.group_color(hf);
        }
        item_el = item_el.child(lbl);
    }
    item_el
}

fn build_horizontal_submenu_trigger(
    shared: &MenuShared,
    sub: &SubMenu,
    active: bool,
    is_open: bool,
    path: Vec<String>,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let pal = shared.palette;
    let fg = if sub.disabled {
        pal.text
    } else if active || is_open {
        pal.active_text
    } else {
        pal.text
    };
    let hover_fg = if sub.disabled {
        None
    } else if active || is_open {
        Some(pal.active_text)
    } else {
        Some(pal.hover_text)
    };
    let border_c = if active && !sub.disabled {
        pal.active_text
    } else {
        Color::TRANSPARENT
    };

    let trig_key = shared.sub_trigger_key(&sub.index);
    let mut trig = row()
        .key(trig_key)
        .role("menuitem")
        .w_fit()
        .h_full()
        .pl(MENU_BASE_LEVEL_PADDING)
        .pr(MENU_BASE_LEVEL_PADDING)
        .gap(5.0)
        .center_y()
        .border_sides([0.0, 0.0, 2.0, 0.0], border_c)
        .fill(Color::TRANSPARENT)
        .motion(Spring::NONE)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .press_motion(Anim::INSTANT, Anim::INSTANT)
        .keyboard_focus_only()
        .has_popup(HasPopup::Menu)
        .expanded(is_open);
    if !sub.title.is_empty() {
        trig = trig.label(sub.title.clone());
    }

    if let Some(ref ic) = sub.icon {
        let mut icon = ElIcon::new(ic.clone()).size(18.0).color(fg);
        if let Some(hf) = hover_fg {
            icon = icon.group_color(hf);
        }
        trig = trig.child(el().w(MENU_ICON_WIDTH).center().child(icon.build(cx)));
    }
    if let Some(ref slot) = sub.title_slot {
        trig = trig.child(slot.render_styled(cx, theme.font_base(), fg));
    } else if !sub.title.is_empty() {
        let mut lbl = text(sub.title.clone()).font(theme.font_base()).color(fg);
        if let Some(hf) = hover_fg {
            lbl = lbl.group_color(hf);
        }
        trig = trig.child(lbl);
    }
    if !sub.hide_arrow {
        let arrow_src = resolve_submenu_arrow(sub, false, is_open);
        let mut arrow = ElIcon::new(arrow_src)
            .size(12.0)
            .color(fg)
            .rotate(if is_open && sub.expand_open_icon.is_none() {
                180.0
            } else {
                0.0
            });
        if let Some(hf) = hover_fg {
            arrow = arrow.group_color(hf);
        }
        // Match `menu.scss`: `padding-right: 20px + 24px = 44px` (`gap 5 + ml 7 + arrow 12 + pr 20`).
        trig = trig.child(el().ml(7.0).center().child(arrow.build(cx)));
    }

    if sub.disabled {
        trig.opacity(0.25).cursor(Cursor::NotAllowed).disabled(true)
    } else {
        // Horizontal submenu title keeps menu bg on hover per `menu.scss`.
        let trig = trig
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .hover_fill(pal.bg)
            .focusable(true)
            .press_on_return()
            .focus_ring(2.0, -2.0, theme.primary.light_5);
        let ctrl = build_popup_controller(
            shared,
            &sub.index,
            path,
            0,
            sub.show_timeout,
            sub.hide_timeout,
            false,
        );
        ctrl.attach_trigger(cx, trig, is_open, true)
    }
}

fn build_vertical_menu(
    shared: &MenuShared,
    nodes: &[MenuNode],
    show_border: bool,
    explicit_width: Option<f32>,
    explicit_height: Option<f32>,
    collapse_transition: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let pal = shared.palette;
    let target_w = if shared.collapse {
        MENU_COLLAPSED_WIDTH
    } else {
        explicit_width.unwrap_or(200.0)
    };

    let mut container = col()
        .key(shared.key.clone())
        .role("menu")
        .w(target_w)
        .min_w(0.0)
        .fill(pal.bg)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

    if let Some(h) = explicit_height {
        container = container.min_h(h);
    }
    if show_border {
        container = container
            .border_sides([0.0, 1.0, 0.0, 0.0], pal.border)
            .border_layout();
    }
    if shared.collapse {
        container = container.clip_x();
    }
    if collapse_transition && theme.motion {
        container = container.frame_motion(MotionPrimitives::slide_anim(theme));
    } else {
        container = container.frame_motion(Anim::INSTANT);
    }

    let nav_root = to_nav_entries(nodes);
    let mut open_popup_keys: Vec<String> = Vec::new();
    let mut open_root_trigger: Option<String> = None;

    if shared.collapse {
        for node in nodes {
            match node {
                MenuNode::Item(it) => {
                    let active = shared.is_item_active(&it.index);
                    let path = vec![it.index.clone()];
                    let item_el = build_collapsed_item(shared, it, active, &path, theme, cx);
                    container = container.child(item_el);
                }
                MenuNode::SubMenu(sub) => {
                    let path = vec![sub.index.clone()];
                    let active = shared.is_submenu_active(&sub.index);
                    let is_open = shared.is_popup_open(&sub.index);
                    if is_open {
                        open_root_trigger = Some(shared.sub_trigger_key(&sub.index));
                    }
                    let trig_el = build_collapsed_submenu_trigger(
                        shared,
                        sub,
                        active,
                        is_open,
                        path.clone(),
                        theme,
                        cx,
                    );
                    container = container.child(trig_el);
                    if is_open && !sub.disabled {
                        emit_popup_cascade(
                            shared,
                            &nav_root,
                            sub,
                            path,
                            0,
                            Placement::RightStart,
                            &mut open_popup_keys,
                            cx,
                        );
                    }
                }
                MenuNode::Group(gr) => {
                    for child in &gr.children {
                        if let MenuNode::Item(it) = child {
                            let active = shared.is_item_active(&it.index);
                            let path = vec![it.index.clone()];
                            container = container
                                .child(build_collapsed_item(shared, it, active, &path, theme, cx));
                        }
                    }
                }
            }
        }

        if !open_popup_keys.is_empty() {
            let st_d = shared.store.clone();
            let sc_d = shared.scope.clone();
            let mk_d = shared.key.clone();
            let close_cb = shared.on_close.clone();
            let closed_ids = shared.focus.active_path.clone();
            let nodes_snap = nodes.to_vec();
            let mut dismiss = PopupDismiss::new(
                format!("{}/scrim", shared.key),
                TxHandler::from_erased(move |mut s, tx| {
                    clear_all_popups(&st_d, &sc_d, &mk_d);
                    if let Some(cb) = &close_cb {
                        for cid in closed_ids.iter().rev() {
                            let cpath = find_node_path(&nodes_snap, cid)
                                .unwrap_or_else(|| vec![cid.clone()]);
                            cb(s.reborrow(), cid, &cpath, tx);
                        }
                    }
                }),
            )
            .protect_popups(open_popup_keys);
            if let Some(trig) = open_root_trigger {
                dismiss = dismiss.protect_trigger(trig);
            }
            dismiss.push(cx);
        }
    } else {
        container = container.children(render_vertical_nodes(
            shared,
            nodes,
            nodes,
            &[],
            0,
            theme,
            cx,
        ));
    }

    container
}

fn build_collapsed_item(
    shared: &MenuShared,
    item: &MenuItem,
    active: bool,
    path: &[String],
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let pal = shared.palette.row_palette(theme, active, false, item.danger, item.disabled);
    let hover_fg = pal.hover_group_fg(active, item.disabled, false);
    let row_key = format!("{}/item/{}", shared.key, item.index);
    let mut row_builder = MenuRow::new(row_key.clone(), pal)
        .height(MENU_ITEM_HEIGHT)
        .px(MENU_BASE_LEVEL_PADDING)
        .radius(0.0)
        .active(false)
        .a11y_selected(active)
        .disabled(item.disabled)
        .press_on_return(true)
        .focus_ring_width(2.0);
    if !item.label.is_empty() {
        row_builder = row_builder.label(item.label.clone());
    }
    if let Some(ref ic) = item.icon {
        let mut icon = ElIcon::new(ic.clone()).size(18.0).color(pal.fg);
        if let Some(hf) = hover_fg {
            icon = icon.group_color(hf);
        }
        row_builder = row_builder.child(el().w(MENU_ICON_WIDTH).center().child(icon.build(cx)));
    } else if !item.label.is_empty() {
        let ch = item.label.chars().next().unwrap_or('?');
        row_builder = row_builder.child(
            el().w(MENU_ICON_WIDTH)
                .center()
                .child(text(ch.to_string()).font(theme.font_base()).color(pal.fg)),
        );
    }
    let mut row_el = row_builder.build(theme);
    if item.disabled {
        return row_el.opacity(0.25);
    }
    row_el = row_el.on_press(make_select_handler(shared, &item.index, path, false));

    // Official `collapse.vue`: hovering a collapsed leaf displays a floating tooltip to the right.
    if !item.label.is_empty() {
        let tip_ctrl_key = format!("{}/tip-ctrl/{}", shared.key, item.index);
        let tip_ctrl = PopupTriggerController::new(tip_ctrl_key)
            .mode(PopupTriggerMode::Hover)
            .mouse_enter_delay(0.08)
            .mouse_leave_delay(0.05);
        let tip_open = tip_ctrl.is_open(cx, None);
        row_el = tip_ctrl.attach_trigger(cx, row_el, tip_open, false);
        if tip_open {
            let tip_bg = if theme.dark {
                theme.bg_color_overlay
            } else {
                theme.text_color_primary
            };
            let tip_fg = if theme.dark {
                theme.text_color_primary
            } else {
                theme.color_white
            };
            let tip = PopperFrame::new(format!("{}/tip/{}", shared.key, item.index), row_key)
                .placement(Placement::Right)
                .gap(8.0)
                .role("tooltip")
                .padding(0.0)
                .bg(tip_bg)
                .border(
                    if theme.dark { 1.0 } else { 0.0 },
                    theme.border_color_light,
                )
                .radius(theme.border_radius_base)
                .arrow(true)
                .no_focus_return()
                .child(
                    el().px(11.0)
                        .py(5.0)
                        .child(text(item.label.clone()).font(theme.font_extra_small()).color(tip_fg)),
                )
                .build(cx);
            cx.push_popup(tip);
        }
    }

    row_el
}

fn build_collapsed_submenu_trigger(
    shared: &MenuShared,
    sub: &SubMenu,
    active: bool,
    is_open: bool,
    path: Vec<String>,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let pal = shared.palette.row_palette(theme, false, active, false, sub.disabled);
    let hover_fg = pal.hover_group_fg(false, sub.disabled, false);
    let trig_key = shared.sub_trigger_key(&sub.index);
    let mut row_builder = MenuRow::new(trig_key, pal)
        .height(MENU_ITEM_HEIGHT)
        .px(MENU_BASE_LEVEL_PADDING)
        .radius(0.0)
        .has_popup_menu(true)
        .expanded(is_open)
        .disabled(sub.disabled)
        .press_on_return(true);
    if !sub.title.is_empty() {
        row_builder = row_builder.label(sub.title.clone());
    }
    if let Some(ref ic) = sub.icon {
        let mut icon = ElIcon::new(ic.clone()).size(18.0).color(pal.fg);
        if let Some(hf) = hover_fg {
            icon = icon.group_color(hf);
        }
        row_builder = row_builder.child(el().w(MENU_ICON_WIDTH).center().child(icon.build(cx)));
    } else if !sub.title.is_empty() {
        let ch = sub.title.chars().next().unwrap_or('?');
        row_builder = row_builder.child(
            el().w(MENU_ICON_WIDTH)
                .center()
                .child(text(ch.to_string()).font(theme.font_base()).color(pal.fg)),
        );
    }
    let row_el = row_builder.build(theme);
    if sub.disabled {
        return row_el.opacity(0.25);
    }
    let ctrl = build_popup_controller(
        shared,
        &sub.index,
        path,
        0,
        sub.show_timeout,
        sub.hide_timeout,
        false,
    );
    ctrl.attach_trigger(cx, row_el, is_open, true)
}

fn render_vertical_nodes(
    shared: &MenuShared,
    all_nodes: &[MenuNode],
    nodes: &[MenuNode],
    parent_path: &[String],
    level: usize,
    theme: &ElTheme,
    cx: &UiCtx,
) -> Vec<El> {
    let mut out = Vec::with_capacity(nodes.len());
    let pl = MENU_BASE_LEVEL_PADDING + (level as f32) * MENU_LEVEL_PADDING;
    let item_h = if level == 0 {
        MENU_ITEM_HEIGHT
    } else {
        MENU_SUB_ITEM_HEIGHT
    };

    for node in nodes {
        match node {
            MenuNode::Item(it) => {
                let active = shared.is_item_active(&it.index);
                let mut path = parent_path.to_vec();
                path.push(it.index.clone());
                let pal = shared
                    .palette
                    .row_palette(theme, active, false, it.danger, it.disabled);
                let hover_fg = pal.hover_group_fg(active, it.disabled, false);

                let mut rb = MenuRow::new(format!("{}/item/{}", shared.key, it.index), pal)
                    .height(item_h)
                    .pl(pl)
                    .pr(MENU_BASE_LEVEL_PADDING)
                    .gap(5.0)
                    .radius(0.0)
                    .clip_x(true)
                    .active(false)
                    .a11y_selected(active)
                    .disabled(it.disabled)
                    .press_on_return(true);
                if let Some(ref ic) = it.icon {
                    let mut icon = ElIcon::new(ic.clone()).size(18.0).color(pal.fg);
                    if let Some(hf) = hover_fg {
                        icon = icon.group_color(hf);
                    }
                    rb = rb.child(el().w(MENU_ICON_WIDTH).shrink_by(0.0).center().child(icon.build(cx)));
                }
                if let Some(ref slot) = it.content {
                    rb = rb.child(slot.render_styled(cx, theme.font_base(), pal.fg));
                } else {
                    let mut lbl = text(it.label.clone())
                        .font(theme.font_base())
                        .color(pal.fg)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x();
                    if let Some(hf) = hover_fg {
                        lbl = lbl.group_color(hf);
                    }
                    rb = rb.child(lbl);
                }
                let mut row_el = rb.build(theme);
                if it.disabled {
                    row_el = row_el.opacity(0.25);
                } else {
                    row_el = row_el.on_press(make_select_handler(shared, &it.index, &path, false));
                }
                out.push(row_el);
            }
            MenuNode::Group(gr) => {
                let title_el = row()
                    .w_full()
                    .pl(pl)
                    .pr(MENU_BASE_LEVEL_PADDING)
                    .py(7.0)
                    .child(
                        text(gr.title.clone())
                            .font(theme.font_extra_small())
                            .color(shared.palette.group_title)
                            .truncate(),
                    );
                let children = render_vertical_nodes(
                    shared,
                    all_nodes,
                    &gr.children,
                    parent_path,
                    level,
                    theme,
                    cx,
                );
                out.push(
                    col()
                        .w_full()
                        .role("group")
                        .child(title_el)
                        .children(children),
                );
            }
            MenuNode::SubMenu(sub) => {
                let mut path = parent_path.to_vec();
                path.push(sub.index.clone());
                let is_open = !sub.disabled && shared.is_vertical_open(&sub.index);
                let active = shared.is_submenu_active(&sub.index);
                let pal = shared
                    .palette
                    .row_palette(theme, false, active, false, sub.disabled);
                let hover_fg = pal.hover_group_fg(false, sub.disabled, false);

                let mut rb = MenuRow::new(shared.sub_trigger_key(&sub.index), pal)
                    .height(item_h)
                    .pl(pl)
                    .pr(MENU_BASE_LEVEL_PADDING)
                    .gap(5.0)
                    .radius(0.0)
                    .justify_between(true)
                    .clip_x(true)
                    .expanded(is_open)
                    .disabled(sub.disabled)
                    .press_on_return(true);

                let mut lead = row().gap(5.0).center_y().grow(1.0).min_w(0.0);
                if let Some(ref ic) = sub.icon {
                    let mut icon = ElIcon::new(ic.clone()).size(18.0).color(pal.fg);
                    if let Some(hf) = hover_fg {
                        icon = icon.group_color(hf);
                    }
                    lead = lead.child(
                        el().w(MENU_ICON_WIDTH)
                            .shrink_by(0.0)
                            .center()
                            .child(icon.build(cx)),
                    );
                }
                if let Some(ref slot) = sub.title_slot {
                    lead = lead.child(slot.render_styled(cx, theme.font_base(), pal.fg));
                } else {
                    let mut lbl = text(sub.title.clone())
                        .font(theme.font_base())
                        .color(pal.fg)
                        .truncate()
                        .min_w(0.0)
                        .grow(1.0);
                    if let Some(hf) = hover_fg {
                        lbl = lbl.group_color(hf);
                    }
                    lead = lead.child(lbl);
                }
                rb = rb.child(lead);

                if !sub.hide_arrow {
                    let arrow_src = resolve_submenu_arrow(sub, false, is_open);
                    let mut arrow = ElIcon::new(arrow_src)
                        .size(12.0)
                        .color(if active { pal.fg } else { shared.palette.text })
                        .rotate(if is_open && sub.expand_open_icon.is_none() {
                            180.0
                        } else {
                            0.0
                        });
                    if let Some(hf) = hover_fg {
                        arrow = arrow.group_color(hf);
                    }
                    rb = rb.child(el().shrink_by(0.0).center().child(arrow.build(cx)));
                }

                let mut title_el = rb.build(theme);
                if sub.disabled {
                    title_el = title_el.opacity(0.25);
                } else {
                    title_el = title_el.on_press(make_vertical_toggle_handler(
                        shared,
                        all_nodes,
                        &sub.index,
                        &path,
                    ));
                }

                let inner_children = render_vertical_nodes(
                    shared,
                    all_nodes,
                    &sub.children,
                    &path,
                    level + 1,
                    theme,
                    cx,
                );
                let body = MotionPrimitives::animated_disclosure_box(
                    col().w_full().children(inner_children),
                    is_open,
                    theme,
                );

                out.push(
                    col()
                        .key(format!("{}/sub-wrap/{}", shared.key, sub.index))
                        .w_full()
                        .child(title_el)
                        .child(body),
                );
            }
        }
    }

    out
}

#[allow(clippy::too_many_arguments)]
fn emit_popup_cascade(
    shared: &MenuShared,
    nav_root: &[NavEntry],
    sub: &SubMenu,
    path: Vec<String>,
    depth: usize,
    placement: Placement,
    open_popup_keys: &mut Vec<String>,
    cx: &UiCtx,
) {
    let theme = cx.theme();
    let pal = shared.palette;
    let kb_mode = shared.focus.is_keyboard_mode();
    let card_key = shared.sub_card_key(&sub.index);
    let anchor_key = shared.sub_trigger_key(&sub.index);
    let shell_key = shared.sub_shell_key(&sub.index);
    let offset = sub.popper_offset.unwrap_or(shared.popper_offset);
    let row_h = match shared.mode {
        MenuMode::Horizontal => MENU_HORIZONTAL_SUB_ITEM_HEIGHT,
        MenuMode::Vertical => MENU_SUB_ITEM_HEIGHT,
    };
    open_popup_keys.push(card_key.clone());

    let mut card = MenuSurfaceCard::new(card_key.clone())
        .min_width(MENU_POPUP_MIN_WIDTH)
        .py(MENU_POPUP_PY)
        .gap(0.0)
        .radius(theme.border_radius_small)
        .bg(pal.popup_bg)
        .border(0.0, Color::TRANSPARENT)
        .swallow_press(true);

    let mut child_cascades: Vec<(&SubMenu, Vec<String>)> = Vec::new();
    append_popup_nodes(
        shared,
        &sub.children,
        &path,
        depth + 1,
        row_h,
        kb_mode,
        &mut card,
        &mut child_cascades,
        theme,
        cx,
    );

    let close_cb = shared.on_close.clone();
    let closed_ids = shared.focus.active_path.clone();
    let st_esc = shared.store.clone();
    let sc_esc = shared.scope.clone();
    let mk_esc = shared.key.clone();
    let st_key = shared.store.clone();
    let sc_key = shared.scope.clone();
    let mk_key = shared.key.clone();
    let nav_for_key = nav_root.to_vec();
    let active_ctrl = shared.active_controlled;
    let select_cb = shared.on_select.clone();
    let close_for_key = shared.on_close.clone();

    let mut card_el = card
        .build(theme)
        .focus_return(anchor_key.clone())
        .on_escape_handler(TxHandler::from_erased(move |mut s, tx| {
            clear_all_popups(&st_esc, &sc_esc, &mk_esc);
            if let Some(cb) = &close_cb {
                for cid in closed_ids.iter().rev() {
                    cb(s.reborrow(), cid, std::slice::from_ref(cid), tx);
                }
            }
        }))
        .key_layer_handler(KeyHandler::from_erased(move |s, ev, tx| {
            let mut outcome = MenuKeyOutcome::Ignored;
            st_key.update_in_place_silent(&sc_key, &mk_key, MenuRuntimeState::default, |rt| {
                outcome = handle_menu_key(ev, &nav_for_key, &mut rt.focus);
            });
            match outcome {
                MenuKeyOutcome::Handled => {
                    st_key.update(&sc_key, &mk_key, MenuRuntimeState::default, |_| {});
                    tx.instant();
                    true
                }
                MenuKeyOutcome::Activate(item_id) => {
                    let mut path_sel = Vec::new();
                    st_key.update(&sc_key, &mk_key, MenuRuntimeState::default, |rt| {
                        path_sel = rt.focus.active_path.clone();
                        path_sel.push(item_id.clone());
                        if !active_ctrl {
                            rt.active_index = Some(item_id.clone());
                        }
                    });
                    clear_all_popups(&st_key, &sc_key, &mk_key);
                    if let Some(cb) = &select_cb {
                        cb(s, &item_id, &path_sel, tx);
                    }
                    true
                }
                MenuKeyOutcome::Close { .. } => {
                    let mut closed = Vec::new();
                    st_key.update(&sc_key, &mk_key, MenuRuntimeState::default, |rt| {
                        closed = rt.focus.active_path.clone();
                    });
                    clear_all_popups(&st_key, &sc_key, &mk_key);
                    if let Some(cb) = &close_for_key {
                        let mut s_mut = s;
                        for cid in closed.iter().rev() {
                            cb(s_mut.reborrow(), cid, std::slice::from_ref(cid), tx);
                        }
                    }
                    true
                }
                MenuKeyOutcome::Ignored => false,
            }
        }));

    card_el = attach_menu_kb_pointer_exit(
        card_el,
        kb_mode,
        shared.store.clone(),
        shared.scope.clone(),
        shared.key.clone(),
        MenuRuntimeState::default,
        |rt| &mut rt.focus,
    );

    if theme.motion {
        card_el = MotionPrimitives::popup_transition(card_el, placement, theme);
    } else {
        card_el = card_el
            .transition(Transition::none())
            .transition_motion(Anim::INSTANT, Anim::INSTANT)
            .instant_changes();
    }

    let (side, align) = placement.to_side_align();
    let ctrl = build_popup_controller(
        shared,
        &sub.index,
        path,
        depth,
        sub.show_timeout,
        sub.hide_timeout,
        sub.disabled,
    );
    let mut bridged = ctrl.wrap_popup_hover_bridge(
        cx,
        shell_key,
        anchor_key,
        side,
        align,
        offset,
        true,
        card_el,
    );
    if let Some(bnd) = cx.popup_boundary() {
        bridged = bridged.anchored_in(bnd);
    }
    cx.push_popup(bridged);

    for (child_sub, child_path) in child_cascades {
        emit_popup_cascade(
            shared,
            nav_root,
            child_sub,
            child_path,
            depth + 1,
            Placement::RightStart,
            open_popup_keys,
            cx,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn append_popup_nodes<'a>(
    shared: &MenuShared,
    nodes: &'a [MenuNode],
    parent_path: &[String],
    depth: usize,
    row_h: f32,
    kb_mode: bool,
    card: &mut MenuSurfaceCard,
    child_cascades: &mut Vec<(&'a SubMenu, Vec<String>)>,
    theme: &ElTheme,
    cx: &UiCtx,
) {
    let mut next_card = std::mem::replace(card, MenuSurfaceCard::new("_"));
    for node in nodes {
        match node {
            MenuNode::Item(it) => {
                let selected = shared.is_item_active(&it.index);
                let kb_active = shared.focus.is_row_active(depth, &it.index);
                let mut path = parent_path.to_vec();
                path.push(it.index.clone());
                let pal = shared
                    .palette
                    .row_palette(theme, selected, false, it.danger, it.disabled);
                let hover_fg = pal.hover_group_fg(kb_active, it.disabled, kb_mode);

                let mut rb = MenuRow::new(format!("{}/item/{}", shared.key, it.index), pal)
                    .height(row_h)
                    .px(MENU_POPUP_ROW_PX)
                    .gap(5.0)
                    .radius(0.0)
                    .clip_x(true)
                    .active(kb_active)
                    .suppress_hover(kb_mode)
                    .a11y_selected(selected)
                    .disabled(it.disabled)
                    .preserve_focus_on_press(true)
                    .press_on_return(true);
                if let Some(ref ic) = it.icon {
                    let mut icon = ElIcon::new(ic.clone()).size(16.0).color(pal.resolved_fg(kb_active));
                    if let Some(hf) = hover_fg {
                        icon = icon.group_color(hf);
                    }
                    rb = rb.child(el().w(MENU_ICON_WIDTH).shrink_by(0.0).center().child(icon.build(cx)));
                }
                if let Some(ref slot) = it.content {
                    rb = rb.child(slot.render_styled(cx, theme.font_base(), pal.resolved_fg(kb_active)));
                } else {
                    let mut lbl = text(it.label.clone())
                        .font(theme.font_base())
                        .color(pal.resolved_fg(kb_active))
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x();
                    if let Some(hf) = hover_fg {
                        lbl = lbl.group_color(hf);
                    }
                    rb = rb.child(lbl);
                }

                let mut row_el = rb.build(theme);
                if it.disabled {
                    row_el = row_el.opacity(0.25);
                } else {
                    row_el = row_el
                        .on_press(make_select_handler(shared, &it.index, &path, true))
                        .on_hover_change_handler(make_silent_hover_handler(
                            shared, &it.index, depth, false,
                        ));
                }
                next_card = next_card.child(row_el);
            }
            MenuNode::Group(gr) => {
                let title_el = row()
                    .w_full()
                    .px(MENU_POPUP_ROW_PX)
                    .py(7.0)
                    .child(
                        text(gr.title.clone())
                            .font(theme.font_extra_small())
                            .color(shared.palette.group_title)
                            .truncate(),
                    );
                next_card = next_card.child(title_el);
                let mut tmp = next_card;
                append_popup_nodes(
                    shared,
                    &gr.children,
                    parent_path,
                    depth,
                    row_h,
                    kb_mode,
                    &mut tmp,
                    child_cascades,
                    theme,
                    cx,
                );
                next_card = tmp;
            }
            MenuNode::SubMenu(sub) => {
                let mut path = parent_path.to_vec();
                path.push(sub.index.clone());
                let is_open = !sub.disabled && shared.is_popup_open(&sub.index);
                let active_child = shared.is_submenu_active(&sub.index);
                let row_active = shared.focus.is_row_active(depth, &sub.index) || is_open;
                let pal = shared
                    .palette
                    .row_palette(theme, false, active_child, false, sub.disabled);
                let hover_fg = pal.hover_group_fg(row_active, sub.disabled, kb_mode);

                let mut rb = MenuRow::new(shared.sub_trigger_key(&sub.index), pal)
                    .height(row_h)
                    .pl(MENU_POPUP_ROW_PX)
                    .pr(MENU_POPUP_SUB_PR * 0.5)
                    .gap(5.0)
                    .radius(0.0)
                    .justify_between(true)
                    .clip_x(true)
                    .active(row_active)
                    .suppress_hover(kb_mode)
                    .has_popup_menu(true)
                    .expanded(is_open)
                    .disabled(sub.disabled)
                    .preserve_focus_on_press(true);

                let mut lead = row().gap(5.0).center_y().grow(1.0).min_w(0.0);
                if let Some(ref ic) = sub.icon {
                    let mut icon =
                        ElIcon::new(ic.clone()).size(16.0).color(pal.resolved_fg(row_active));
                    if let Some(hf) = hover_fg {
                        icon = icon.group_color(hf);
                    }
                    lead = lead.child(
                        el().w(MENU_ICON_WIDTH)
                            .shrink_by(0.0)
                            .center()
                            .child(icon.build(cx)),
                    );
                }
                if let Some(ref slot) = sub.title_slot {
                    lead = lead.child(slot.render_styled(cx, theme.font_base(), pal.resolved_fg(row_active)));
                } else {
                    let mut lbl = text(sub.title.clone())
                        .font(theme.font_base())
                        .color(pal.resolved_fg(row_active))
                        .truncate()
                        .min_w(0.0)
                        .grow(1.0);
                    if let Some(hf) = hover_fg {
                        lbl = lbl.group_color(hf);
                    }
                    lead = lead.child(lbl);
                }
                rb = rb.child(lead);

                if !sub.hide_arrow {
                    let arrow_src = resolve_submenu_arrow(sub, true, is_open);
                    let mut arrow = ElIcon::new(arrow_src)
                        .size(12.0)
                        .color(pal.resolved_fg(row_active));
                    if let Some(hf) = hover_fg {
                        arrow = arrow.group_color(hf);
                    }
                    rb = rb.child(el().shrink_by(0.0).center().child(arrow.build(cx)));
                }

                let mut row_el = rb.build(theme);
                if sub.disabled {
                    row_el = row_el.opacity(0.25);
                } else {
                    let ctrl = build_popup_controller(
                        shared,
                        &sub.index,
                        path.clone(),
                        depth,
                        sub.show_timeout,
                        sub.hide_timeout,
                        false,
                    );
                    row_el = ctrl
                        .attach_trigger(cx, row_el, is_open, true)
                        .chain_on_hover_change_handler(make_silent_hover_handler(
                            shared, &sub.index, depth, true,
                        ));
                    if is_open {
                        child_cascades.push((sub, path));
                    }
                }
                next_card = next_card.child(row_el);
            }
        }
    }
    *card = next_card;
}

fn make_silent_hover_handler(
    shared: &MenuShared,
    item_id: &str,
    depth: usize,
    is_submenu: bool,
) -> BoolHandler {
    let store = shared.store.clone();
    let scope = shared.scope.clone();
    let menu_key = shared.key.clone();
    let id = item_id.to_owned();
    BoolHandler::from_erased(move |_, inside, tx| {
        if inside {
            let mut need_commit = false;
            store.update_in_place_silent(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                need_commit = rt.focus.on_row_hover_enter(depth, &id, is_submenu, false).0;
            });
            if need_commit {
                store.update(&scope, &menu_key, MenuRuntimeState::default, |_| {});
                tx.instant();
            } else {
                tx.live_only();
            }
        } else {
            store.update_in_place_silent(&scope, &menu_key, MenuRuntimeState::default, |rt| {
                rt.focus.on_row_hover_leave(&id);
            });
            tx.live_only();
        }
    })
}

fn resolve_submenu_arrow(sub: &SubMenu, is_popup_level: bool, is_open: bool) -> IconSource {
    if is_popup_level {
        if is_open {
            if let Some(ref ic) = sub.collapse_open_icon {
                return ic.clone();
            }
        } else if let Some(ref ic) = sub.collapse_close_icon {
            return ic.clone();
        }
        IconSource::from(&core_icons::ARROW_RIGHT)
    } else {
        if is_open {
            if let Some(ref ic) = sub.expand_open_icon {
                return ic.clone();
            }
        } else if let Some(ref ic) = sub.expand_close_icon {
            return ic.clone();
        }
        IconSource::from(&core_icons::ARROW_DOWN)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, col};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use ep_tokens::types::{hex, to_hex};

    fn make_cx(store: &WidgetStore, theme: ElTheme) -> UiCtx {
        UiCtx::new(
            theme,
            ElLocale::en_us(),
            store.clone(),
            Rc::new(HeadlessHost::new()),
        )
    }

    fn step_time<S: 'static>(rt: &mut Runtime<S>, secs: f32) {
        let steps = ((secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(secs) / (steps as f64);
        for _ in 0..steps {
            rt.frame(dt);
        }
    }

    fn find_rect<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<[f32; 4]> {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .map(|e| e.rect)
    }

    #[test]
    fn custom_dark_palette_matches_element_plus_shade_20() {
        let light = ElTheme::light();
        let pal = resolve_menu_palette(
            &light,
            Some(hex(0x545c64)),
            Some(hex(0xffffff)),
            Some(hex(0xffd04b)),
        );
        assert_eq!(to_hex(pal.bg), "#545C64");
        assert_eq!(to_hex(pal.text), "#FFFFFF");
        assert_eq!(to_hex(pal.active_text), "#FFD04B");
        assert_eq!(to_hex(pal.hover_bg), "#434A50");
        assert!(pal.is_custom_bg);
        assert!(pal.is_dark_surface);
    }

    #[test]
    fn vertical_menu_supports_disclosure_unique_opened_select_and_disabled() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
            selected: Vec<(String, Vec<String>)>,
            opened: Vec<String>,
            closed: Vec<String>,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = make_cx(&s.store, theme);
            let menu = Menu::new()
                .key("vmenu")
                .mode(MenuMode::Vertical)
                .default_active("2")
                .unique_opened(true)
                .sub_menu(
                    SubMenu::new("1", "Nav One")
                        .icon(&core_icons::FOLDER)
                        .group(
                            MenuItemGroup::new("Group One")
                                .item(MenuItem::new("1-1", "item one"))
                                .item(MenuItem::new("1-2", "item two")),
                        ),
                )
                .sub_menu(
                    SubMenu::new("sub-b", "Nav B")
                        .item(MenuItem::new("b-1", "b one")),
                )
                .item(MenuItem::new("2", "Nav Two").icon(&core_icons::MENU))
                .item(MenuItem::new("3", "Nav Three").disabled(true))
                .on_select(|st: &mut St, idx, path| st.selected.push((idx.to_owned(), path.to_vec())))
                .on_open(|st: &mut St, idx, _| st.opened.push(idx.to_owned()))
                .on_close(|st: &mut St, idx, _| st.closed.push(idx.to_owned()))
                .build(&ui);
            ElApp::new(col().padding(16.0).child(menu)).build(&ui)
        }

        let mut rt = Runtime::new(St::default(), view, (400.0, 500.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);

        // Open "1" and select "1-1" -> path ["1", "1-1"].
        let (x1, y1) = rt.find("vmenu/sub/1").expect("sub 1");
        rt.pointer_down(x1, y1);
        rt.pointer_up(x1, y1);
        rt.frame(0.016);
        assert_eq!(rt.state.opened, vec!["1"]);

        let (x11, y11) = rt.find("vmenu/item/1-1").expect("item 1-1");
        rt.pointer_down(x11, y11);
        rt.pointer_up(x11, y11);
        rt.frame(0.016);
        assert_eq!(
            rt.state.selected,
            vec![("1-1".to_owned(), vec!["1".to_owned(), "1-1".to_owned()])]
        );

        // Opening "sub-b" closes "1" under unique_opened.
        let (xb, yb) = rt.find("vmenu/sub/sub-b").expect("sub b");
        rt.pointer_down(xb, yb);
        rt.pointer_up(xb, yb);
        rt.frame(0.016);
        assert_eq!(rt.state.opened, vec!["1", "sub-b"]);
        assert_eq!(rt.state.closed, vec!["1"]);

        // Disabled item ignores presses.
        let (x3, y3) = rt.find("vmenu/item/3").expect("disabled item 3");
        rt.pointer_down(x3, y3);
        rt.pointer_up(x3, y3);
        rt.frame(0.016);
        assert_eq!(rt.state.selected.len(), 1);
    }

    #[test]
    fn controlled_active_overrides_uncontrolled_store_state() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
            active: String,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = make_cx(&s.store, theme);
            let menu = Menu::new()
                .key("ctrl-menu")
                .mode(MenuMode::Horizontal)
                .active(s.active.clone())
                .item(MenuItem::new("a", "Alpha"))
                .item(MenuItem::new("b", "Beta"))
                .build(&ui);
            ElApp::new(col().padding(8.0).child(menu)).build(&ui)
        }

        let mut rt = Runtime::new(
            St {
                store: WidgetStore::new(),
                active: "a".to_owned(),
            },
            view,
            (480.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(0.016);
        let (bx, by) = rt.find("ctrl-menu/item/b").unwrap();
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.016);
        // Active remains "a" because controlled prop was not changed.
        let alpha = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ctrl-menu/item/a"))
            .unwrap();
        assert_eq!(alpha.border_color, Some(ElTheme::light().primary.base));
        rt.update(|st, _| st.active = "b".to_owned());
        rt.frame(0.016);
        let beta = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ctrl-menu/item/b"))
            .unwrap();
        assert_eq!(beta.border_color, Some(ElTheme::light().primary.base));
    }

    #[test]
    fn horizontal_popup_hover_sweep_nested_cascade_and_escape_have_zero_ghosts() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
            selected: Vec<(String, Vec<String>)>,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui = make_cx(&s.store, theme);
            let menu = Menu::new()
                .key("hmenu")
                .mode(MenuMode::Horizontal)
                .default_active("1")
                .ellipsis(false)
                .item(MenuItem::new("1", "Processing Center"))
                .sub_menu(
                    SubMenu::new("2", "Workspace")
                        .show_timeout(0.05)
                        .hide_timeout(0.10)
                        .item(MenuItem::new("2-1", "item one"))
                        .item(MenuItem::new("2-2", "item two"))
                        .sub_menu(
                            SubMenu::new("2-4", "item four")
                                .show_timeout(0.05)
                                .hide_timeout(0.10)
                                .item(MenuItem::new("2-4-1", "deep one")),
                        ),
                )
                .on_select(|st: &mut St, idx, path| st.selected.push((idx.to_owned(), path.to_vec())))
                .build(&ui);
            ElApp::new(col().padding(20.0).child(menu)).build(&ui)
        }

        let mut rt = Runtime::new(St::default(), view, (800.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);

        // Hover submenu "2" -> popup opens after enter delay.
        let (x2, y2) = rt.find("hmenu/sub/2").unwrap();
        rt.pointer_move(x2, y2);
        step_time(&mut rt, 0.08);
        assert!(find_rect(&rt, "hmenu/pop/2").is_some());

        // Fast sweep across popup items produces zero commits and exactly 1 lit row.
        let base_commits = rt.stats.commits;
        for id in ["2-1", "2-2", "2-1"] {
            let (ix, iy) = rt.find(&format!("hmenu/item/{id}")).unwrap();
            rt.pointer_move(ix, iy);
            rt.frame(1.0 / 60.0);
            let lit: Vec<_> = rt
                .elements()
                .into_iter()
                .filter(|e| {
                    !e.exiting
                        && e.key.as_deref().is_some_and(|k| k.starts_with("hmenu/item/2-"))
                        && e.effective_fill.is_some_and(|c| c.a > 0.001)
                })
                .filter_map(|e| e.key)
                .collect();
            assert_eq!(lit, vec![format!("hmenu/item/{id}")]);
        }
        assert_eq!(rt.stats.commits, base_commits, "pointer sweep must produce 0 commits");

        // Hover nested submenu "2-4" -> nested popup opens while parent remains open.
        let (x24, y24) = rt.find("hmenu/sub/2-4").unwrap();
        rt.pointer_move(x24, y24);
        step_time(&mut rt, 0.08);
        assert!(find_rect(&rt, "hmenu/pop/2").is_some());
        assert!(find_rect(&rt, "hmenu/pop/2-4").is_some());

        // Click leaf "2-4-1" -> closes all popups and records full path.
        let (xd, yd) = rt.find("hmenu/item/2-4-1").unwrap();
        rt.pointer_move(xd, yd);
        rt.pointer_down(xd, yd);
        rt.pointer_up(xd, yd);
        step_time(&mut rt, 0.25);
        assert!(find_rect(&rt, "hmenu/pop/2").is_none());
        assert_eq!(
            rt.state.selected,
            vec![(
                "2-4-1".to_owned(),
                vec!["2".to_owned(), "2-4".to_owned(), "2-4-1".to_owned()]
            )]
        );

        // Reopen with hover and dismiss with Escape.
        rt.pointer_move(x2, y2);
        step_time(&mut rt, 0.08);
        assert!(find_rect(&rt, "hmenu/pop/2").is_some());
        rt.key(KeyEvent::from(Key::Escape));
        step_time(&mut rt, 0.25);
        assert!(find_rect(&rt, "hmenu/pop/2").is_none());
    }

    #[test]
    fn collapsed_vertical_menu_width_and_ellipsis_overflow() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = make_cx(&s.store, theme);
            let col_menu = Menu::new()
                .key("cmenu")
                .mode(MenuMode::Vertical)
                .collapse(true)
                .item(MenuItem::new("1", "One").icon(&core_icons::MENU))
                .sub_menu(
                    SubMenu::new("2", "Two")
                        .icon(&core_icons::SETTING)
                        .show_timeout(0.02)
                        .item(MenuItem::new("2-1", "Sub One")),
                )
                .build(&ui);
            let ell_menu = Menu::new()
                .key("emenu")
                .mode(MenuMode::Horizontal)
                .ellipsis(true)
                .max_width(240.0)
                .item(MenuItem::new("a", "Processing Center"))
                .item(MenuItem::new("b", "Workspace Items"))
                .item(MenuItem::new("c", "Analytics Dashboard"))
                .item(MenuItem::new("d", "Orders"))
                .build(&ui);
            ElApp::new(col().padding(12.0).gap(16.0).child(col_menu).child(ell_menu)).build(&ui)
        }

        let mut rt = Runtime::new(St::default(), view, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);

        let cr = find_rect(&rt, "cmenu").expect("collapsed menu");
        assert!((cr[2] - MENU_COLLAPSED_WIDTH).abs() <= 1.0);

        // Ellipsis trigger is rendered because 4 wide items exceed 240px.
        assert!(find_rect(&rt, &format!("emenu/sub/{MENU_ELLIPSIS_INDEX}")).is_some());

        // Hovering collapsed submenu opens floating popup to the right.
        let (sx, sy) = rt.find("cmenu/sub/2").unwrap();
        rt.pointer_move(sx, sy);
        step_time(&mut rt, 0.05);
        assert!(find_rect(&rt, "cmenu/pop/2").is_some());
    }

    #[test]
    fn independent_menu_instances_have_isolated_widget_stores() {
        #[derive(Default)]
        struct St {
            store: WidgetStore,
        }

        fn view(s: &St, cx: &mut Cx<St>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui = make_cx(&s.store, theme);
            let m = Menu::new()
                .key("shared")
                .mode(MenuMode::Vertical)
                .default_active("1")
                .sub_menu(SubMenu::new("s1", "S1").item(MenuItem::new("1", "One")))
                .build(&ui);
            ElApp::new(col().padding(8.0).child(m)).build(&ui)
        }

        let mut rt_a = Runtime::new(St::default(), view, (320.0, 320.0), Env::new(true, 1.0));
        let mut rt_b = Runtime::new(St::default(), view, (320.0, 320.0), Env::new(true, 1.0));
        rt_a.frame(0.0);
        rt_b.frame(0.0);

        let (x, y) = rt_a.find("shared/sub/s1").unwrap();
        rt_a.pointer_down(x, y);
        rt_a.pointer_up(x, y);
        rt_a.frame(0.016);
        rt_b.frame(0.016);

        let a_open = rt_a
            .state
            .store
            .get::<MenuRuntimeState>("", "shared")
            .unwrap()
            .openeds;
        let b_open = rt_b
            .state
            .store
            .get::<MenuRuntimeState>("", "shared")
            .unwrap()
            .openeds;
        assert_eq!(a_open, vec!["s1"]);
        assert!(b_open.is_empty());
    }
}
