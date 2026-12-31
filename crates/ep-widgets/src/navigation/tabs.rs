//! Element Plus `2.14.10` `Tabs` and `TabPane` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/tabs/` and
//! `.ref/element-plus/packages/theme-chalk/src/tabs.scss`:
//! - `TabsType`: `Default`, `Card`, `BorderCard`
//! - `TabPosition`: `Top`, `Right`, `Bottom`, `Left`
//! - Fixed-topology non-overshooting `slide_anim` active ink bar measured via `on_layout_any`
//!   (snaps cleanly on initial mount with zero fly-in; glides on subsequent switches; `0 FPS` idle)
//! - Instance-isolated `WidgetStore` uncontrolled state (`cx.store()`, zero `thread_local!`)
//! - Full keyboard navigation (`ArrowLeft`/`ArrowUp`, `ArrowRight`/`ArrowDown`, `Home`, `End`,
//!   `Enter`, `Space`) skipping disabled panes, plus `.keyboard_focus_only()` on all controls
//! - Closable tabs reusing `CloseIconButton`, addable/editable `+` trigger with custom `add_icon`
//!   slot, `stretch` full-width layout, custom `Slot` tab labels, and `lazy` pane mounting.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::PLUS;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{CloseIconButton, MotionPrimitives, Slot};
use ep_tokens::locale::is_zh_cn_tag;
use ep_tokens::theme::ElTheme;
use rune::{
    Anim, Color, Cursor, El, Key, KeyEvent, KeyHandler, StateAccess, Tx, TxHandler, col, el, row,
    text,
};

/// Official Element Plus tabs header height (`$tabs: ('header-height': 40px)`).
pub const TABS_HEADER_HEIGHT: f32 = 40.0;
/// Active indicator bar and track line thickness (`2px` in `tabs.scss`).
pub const TABS_INK_THICKNESS: f32 = 2.0;
/// Horizontal padding inside each tab item (`padding: 0 20px` in `tabs.scss`).
pub const TABS_ITEM_PADDING_X: f32 = 20.0;
/// Default gap between header and content panel for `Top` (`margin: 0 0 15px`).
const DEFAULT_TOP_HEADER_GAP: f32 = 15.0;
/// Default gap between header and content panel for `Bottom`/`Left`/`Right` (`10px`).
const DEFAULT_SIDE_HEADER_GAP: f32 = 10.0;
/// Default content padding for `TabsType::BorderCard` (`padding: 15px`).
const DEFAULT_BORDER_CARD_PADDING: f32 = 15.0;
/// Default `+` new-tab button edge size (`20px × 20px` in `tabs.scss`).
const NEW_TAB_BTN_SIZE: f32 = 20.0;
/// Default `+` new-tab button corner radius (`3px` in `tabs.scss`).
const NEW_TAB_BTN_RADIUS: f32 = 3.0;
/// Default close button size inside a tab item (`14px × 14px` in `tabs.scss`).
const CLOSE_BTN_SIZE: f32 = 14.0;
/// Layout convergence tolerance in logical pixels to guarantee `0 FPS` idle.
const RECT_EPS: f32 = 0.5;
/// Fallback root key when the caller omits `.key(...)`.
const DEFAULT_TABS_KEY: &str = "ep-tabs";

/// Type-erased tab activation/change handler: `(state, name, tx)`.
pub type TabsNameFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Type-erased tab add handler: `(state, tx)`.
pub type TabsAddFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx)>;
/// Type-erased edit handler matching Element Plus `@edit(targetName, action)`.
pub type TabsEditFn = Rc<dyn Fn(StateAccess<'_>, Option<&str>, TabsEditAction, &mut Tx)>;

/// Visual style of [`Tabs`] matching Element Plus `TabsProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsType {
    /// Clean text tabs with a `2px` sliding primary ink bar (`type=""`).
    #[default]
    Default,
    /// Bordered card-style tabs merging into the header baseline (`type="card"`).
    Card,
    /// Full bordered overlay container with a tinted tab strip (`type="border-card"`).
    BorderCard,
}

/// Edge placement of the tab header relative to the active panel (`TabsProps['tabPosition']`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabPosition {
    /// Header placed above the content panel (`tab-position="top"`).
    #[default]
    Top,
    /// Header placed to the right of the content panel (`tab-position="right"`).
    Right,
    /// Header placed below the content panel (`tab-position="bottom"`).
    Bottom,
    /// Header placed to the left of the content panel (`tab-position="left"`).
    Left,
}

impl TabPosition {
    /// Returns `true` for `Top` and `Bottom` orientations.
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

/// Edit action emitted by [`Tabs::on_edit`] / [`Tabs::on_edit_any`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TabsEditAction {
    /// User pressed the `+` new-tab button.
    Add,
    /// User pressed a tab's close button.
    Remove,
}

/// Stored per-instance runtime state in `WidgetStore` (zero `thread_local!`).
#[derive(Clone, Debug, Default, PartialEq)]
struct TabsState {
    active: Option<String>,
    /// Last rendered active pane name used to detect transitions in controlled mode.
    last_active: Option<String>,
    /// Measured tab item layout rects `[x, y, w, h]` in window coordinates.
    tab_rects: Vec<[f32; 4]>,
    /// Measured nav container origin `[x, y]` in window coordinates.
    nav_origin: [f32; 2],
    /// Measured nav container extent (`w` for horizontal, `h` for vertical).
    nav_extent: f32,
    /// Whether the nav container origin has been measured at least once.
    nav_measured: bool,
    /// Whether initial ink bar placement has settled (suppresses mount fly-in).
    bar_ready: bool,
    /// Pane names visited at least once (used by `TabPane::lazy(true)`).
    visited: Vec<String>,
    /// Currently hovered tab name (gates hit-testing of hidden card close buttons).
    hovered_tab: Option<String>,
}

/// Single tab definition matching Element Plus `<el-tab-pane>`.
#[derive(Clone, Debug)]
pub struct TabPane {
    name: Option<String>,
    label: Slot,
    closable: Option<bool>,
    disabled: bool,
    lazy: bool,
    content: Slot,
}

impl TabPane {
    /// Creates a tab pane with a text or custom [`Slot`] header label.
    ///
    /// When `name` is not specified via [`Self::name`], it defaults to the pane's ordinal index
    /// string (`"0"`, `"1"`, …), matching Element Plus `tab-pane.ts`.
    pub fn new(label: impl Into<Slot>) -> Self {
        Self {
            name: None,
            label: label.into(),
            closable: None,
            disabled: false,
            lazy: false,
            content: Slot::default(),
        }
    }

    /// Sets the identifier corresponding to [`Tabs::active`].
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Overrides the header label (`Slot::Text` or custom `Slot::render(...)`).
    pub fn label(mut self, label: impl Into<Slot>) -> Self {
        self.label = label.into();
        self
    }

    /// Overrides whether this specific pane shows a close button (`None` inherits `Tabs`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = Some(closable);
        self
    }

    /// Disables clicking, keyboard focus, and closing for this pane.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Defers rendering this pane's content until it is activated at least once.
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Sets the panel body content (`&str`, `String`, `El`, or `Slot::render(...)`).
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = content.into();
        self
    }

    /// Convenience helper to set a pre-built [`El`] as the panel body content.
    pub fn child(self, content: El) -> Self {
        self.content(Slot::el(content))
    }
}

/// Element Plus `2.14.10` `Tabs` builder (`<el-tabs>`).
pub struct Tabs {
    key: Option<String>,
    tabs_type: TabsType,
    tab_position: TabPosition,
    active: Option<String>,
    default_active: Option<String>,
    closable: bool,
    addable: bool,
    editable: bool,
    stretch: bool,
    add_icon: Option<Slot>,
    height: Option<f32>,
    header_gap: Option<f32>,
    content_padding: Option<f32>,
    focusable: bool,
    panes: Vec<TabPane>,
    on_change: Option<TabsNameFn>,
    on_tab_click: Option<TabsNameFn>,
    on_tab_remove: Option<TabsNameFn>,
    on_tab_add: Option<TabsAddFn>,
    on_edit: Option<TabsEditFn>,
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl Tabs {
    /// Creates an empty default top-positioned [`Tabs`] widget.
    pub fn new() -> Self {
        Self {
            key: None,
            tabs_type: TabsType::Default,
            tab_position: TabPosition::Top,
            active: None,
            default_active: None,
            closable: false,
            addable: false,
            editable: false,
            stretch: false,
            add_icon: None,
            height: None,
            header_gap: None,
            content_padding: None,
            focusable: true,
            panes: Vec::new(),
            on_change: None,
            on_tab_click: None,
            on_tab_remove: None,
            on_tab_add: None,
            on_edit: None,
        }
    }

    /// Sets the stable root key used for both element keying and `WidgetStore` isolation.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the visual style variant (`Default`, `Card`, or `BorderCard`).
    pub fn tabs_type(mut self, tabs_type: TabsType) -> Self {
        self.tabs_type = tabs_type;
        self
    }

    /// Shorthand for [`TabsType::Card`].
    pub fn card(mut self) -> Self {
        self.tabs_type = TabsType::Card;
        self
    }

    /// Shorthand for [`TabsType::BorderCard`].
    pub fn border_card(mut self) -> Self {
        self.tabs_type = TabsType::BorderCard;
        self
    }

    /// Sets the header placement (`Top`, `Right`, `Bottom`, or `Left`).
    pub fn tab_position(mut self, position: TabPosition) -> Self {
        self.tab_position = position;
        self
    }

    /// Sets the controlled active tab name (`modelValue`).
    ///
    /// When provided, caller state is authoritative over internal uncontrolled state.
    pub fn active(mut self, name: impl Into<String>) -> Self {
        self.active = Some(name.into());
        self
    }

    /// Optionally sets the controlled active tab name.
    pub fn active_opt(mut self, name: Option<String>) -> Self {
        self.active = name;
        self
    }

    /// Sets the initial active tab name when [`Self::active`] is unset (`default-value`).
    pub fn default_active(mut self, name: impl Into<String>) -> Self {
        self.default_active = Some(name.into());
        self
    }

    /// Enables close buttons on all non-disabled panes unless overridden per pane.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Shows the trailing `+` add-tab trigger button.
    pub fn addable(mut self, addable: bool) -> Self {
        self.addable = addable;
        self
    }

    /// Enables both adding and closing tabs (matches Element Plus `editable`).
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Stretches horizontal tabs evenly across the available header width.
    pub fn stretch(mut self, stretch: bool) -> Self {
        self.stretch = stretch;
        self
    }

    /// Replaces the default `+` icon inside the add-tab trigger (`#add-icon`).
    pub fn add_icon(mut self, icon: impl Into<Slot>) -> Self {
        self.add_icon = Some(icon.into());
        self
    }

    /// Sets an explicit container height in logical points (useful for `Left`/`Right` tabs).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Overrides spacing between the tab header and the content panel.
    pub fn header_gap(mut self, gap: f32) -> Self {
        self.header_gap = Some(gap.max(0.0));
        self
    }

    /// Overrides padding inside the content panel area.
    pub fn content_padding(mut self, padding: f32) -> Self {
        self.content_padding = Some(padding.max(0.0));
        self
    }

    /// Controls whether tabs and action buttons can receive keyboard focus (default `true`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Appends a single [`TabPane`].
    pub fn pane(mut self, pane: TabPane) -> Self {
        self.panes.push(pane);
        self
    }

    /// Appends multiple [`TabPane`] items.
    pub fn panes(mut self, panes: impl IntoIterator<Item = TabPane>) -> Self {
        self.panes.extend(panes);
        self
    }

    /// Registers a typed callback invoked when the active tab changes (`tab-change`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, name, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, name);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when the active tab changes.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback invoked when an enabled tab is clicked (`tab-click`).
    pub fn on_tab_click<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_tab_click = Some(Rc::new(move |mut s, name, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, name);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when an enabled tab is clicked.
    pub fn on_tab_click_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_tab_click = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback invoked when a tab's close button is pressed (`tab-remove`).
    pub fn on_tab_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_tab_remove = Some(Rc::new(move |mut s, name, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, name);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when a tab's close button is pressed.
    pub fn on_tab_remove_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_tab_remove = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback invoked when the `+` button is pressed (`tab-add`).
    pub fn on_tab_add<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_tab_add = Some(Rc::new(move |mut s, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when the `+` button is pressed.
    pub fn on_tab_add_any(mut self, f: impl Fn(StateAccess<'_>, &mut Tx) + 'static) -> Self {
        self.on_tab_add = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback matching Element Plus `@edit(targetName, action)`.
    pub fn on_edit<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<&str>, TabsEditAction) + 'static,
    ) -> Self {
        self.on_edit = Some(Rc::new(move |mut s, name, action, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, name, action);
            }
        }));
        self
    }

    /// Registers a type-erased callback matching Element Plus `@edit(targetName, action)`.
    pub fn on_edit_any(
        mut self,
        f: impl Fn(StateAccess<'_>, Option<&str>, TabsEditAction, &mut Tx) + 'static,
    ) -> Self {
        self.on_edit = Some(Rc::new(f));
        self
    }

    /// Builds the complete Element Plus `Tabs` widget using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = self
            .key
            .unwrap_or_else(|| DEFAULT_TABS_KEY.to_owned());
        let is_horizontal = self.tab_position.is_horizontal();
        let is_controlled = self.active.is_some();

        // Resolve ordinal names matching Element Plus (`name ?? `${index}``).
        let pane_names: Vec<String> = self
            .panes
            .iter()
            .enumerate()
            .map(|(i, p)| p.name.clone().unwrap_or_else(|| i.to_string()))
            .collect();

        // Read/init instance-isolated TabsState in WidgetStore.
        let default_name = self
            .default_active
            .clone()
            .or_else(|| pane_names.first().cloned());
        let mut state = store.get_or_insert_with(&scope, &root_key, || TabsState {
            active: default_name.clone(),
            last_active: None,
            tab_rects: vec![[0.0; 4]; pane_names.len()],
            nav_origin: [0.0; 2],
            nav_extent: 0.0,
            nav_measured: false,
            bar_ready: false,
            visited: default_name.into_iter().collect(),
            hovered_tab: None,
        });

        let active_name = if let Some(ctrl) = &self.active {
            ctrl.clone()
        } else {
            state
                .active
                .clone()
                .filter(|n| pane_names.contains(n))
                .or_else(|| {
                    self.default_active
                        .clone()
                        .filter(|n| pane_names.contains(n))
                })
                .or_else(|| pane_names.first().cloned())
                .unwrap_or_default()
        };

        let active_idx = pane_names.iter().position(|n| n == &active_name);

        // Resize rect snapshot cleanly when panes are dynamically added or removed.
        let mut state_dirty = false;
        if state.tab_rects.len() != pane_names.len() {
            state.tab_rects.resize(pane_names.len(), [0.0; 4]);
            state_dirty = true;
        }
        if !is_controlled && state.active.as_deref() != Some(active_name.as_str()) {
            state.active = (!active_name.is_empty()).then(|| active_name.clone());
            state_dirty = true;
        }
        if !active_name.is_empty() && !state.visited.iter().any(|v| v == &active_name) {
            state.visited.push(active_name.clone());
            state_dirty = true;
        }

        // Compute ink bar target `(offset, size)` from measured layout rects.
        let (bar_offset, bar_size, has_bar_rect) = if self.tabs_type == TabsType::Default {
            compute_ink_bar(
                &state,
                active_idx,
                pane_names.len(),
                self.tab_position,
                self.stretch,
            )
        } else {
            (0.0, 0.0, false)
        };

        // Only animate after initial measurement has settled so mount never flies in from 0.
        let use_slide = state.bar_ready && has_bar_rect;
        if has_bar_rect && !state.bar_ready {
            state.bar_ready = true;
            state_dirty = true;
        }
        if state.last_active.as_deref() != Some(active_name.as_str()) {
            state.last_active = Some(active_name.clone());
            state_dirty = true;
        }
        if state_dirty {
            store.set_silent(&scope, &root_key, state.clone());
        }

        // Enabled indices for keyboard arrow/Home/End navigation.
        let enabled_indices: Vec<usize> = self
            .panes
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (!p.disabled).then_some(i))
            .collect();

        let hover_anim = MotionPrimitives::hover_anim(theme);
        let tab_count = self.panes.len();
        let pane_font = theme.font_strong();
        let mut active_content: Option<El> = None;

        // Build individual tab items.
        let mut tab_els: Vec<El> = Vec::with_capacity(tab_count);
        for (idx, pane) in self.panes.into_iter().enumerate() {
            let name = pane_names[idx].clone();
            let is_active = Some(idx) == active_idx;
            let disabled = pane.disabled;
            let is_closable = !disabled
                && match pane.closable {
                    Some(c) => c,
                    None => self.closable || self.editable,
                };
            let is_visited = !pane.lazy || is_active || state.visited.iter().any(|v| v == &name);
            if is_active && is_visited {
                active_content = Some(pane.content.render_el(cx));
            }
            let tab_key = format!("{root_key}/tab/{idx}");
            let close_key = format!("{root_key}/close/{idx}");
            let (pad_l, pad_r) = tab_padding_x(
                self.tabs_type,
                self.tab_position,
                self.stretch,
                idx,
                tab_count,
            );

            let fg = if disabled {
                theme.text_color_disabled
            } else if is_active {
                theme.primary.base
            } else if self.tabs_type == TabsType::BorderCard {
                theme.text_color_secondary
            } else {
                theme.text_color_primary
            };

            let label_el = match pane.label {
                Slot::Text(s) => {
                    let mut t = text(s).font(pane_font).color(fg).truncate();
                    if !disabled && !is_active {
                        t = t.group_color(theme.primary.base);
                    }
                    t
                }
                Slot::Custom { render, .. } => {
                    let mut wrap = row()
                        .center_y()
                        .gap(4.0)
                        .color(fg)
                        .child(render(cx));
                    if !disabled && !is_active {
                        wrap = wrap.group_color(theme.primary.base);
                    }
                    wrap
                }
            };

            let mut item = row()
                .key(tab_key.clone())
                .role("tab")
                .a11y_selected(is_active)
                .h(TABS_HEADER_HEIGHT)
                .center_y()
                .gap(5.0)
                .px(0.0)
                .pl(pad_l)
                .pr(pad_r)
                .focusable(self.focusable && !disabled)
                .keyboard_focus_only()
                .focus_ring(2.0, -2.0, theme.primary.base);

            if is_horizontal {
                if self.stretch {
                    item = item.grow(1.0).min_w(0.0).center();
                } else {
                    item = item.shrink_by(0.0).center();
                }
            } else {
                item = item.w_full();
                item = match self.tab_position {
                    TabPosition::Left => item.justify_end(),
                    TabPosition::Right => item.justify_start(),
                    _ => item.center(),
                };
            }

            if let Some(a11y_label) = pane_names.get(idx) {
                item = item.label(a11y_label.clone());
            }

            // Style tab surface according to `TabsType` & `TabPosition`.
            item = apply_tab_surface_style(
                item,
                self.tabs_type,
                self.tab_position,
                idx,
                is_active,
                theme,
            );

            item = item.child(label_el);

            if is_closable {
                let is_card_inactive = self.tabs_type == TabsType::Card && !is_active;
                let is_hovered =
                    !is_card_inactive || state.hovered_tab.as_deref() == Some(name.as_str());

                let close_btn = if is_hovered {
                    let rm_store = store.clone();
                    let rm_scope = scope.clone();
                    let rm_root = root_key.clone();
                    let rm_name = name.clone();
                    let rm_names = pane_names.clone();
                    let rm_active = active_name.clone();
                    let on_rm = self.on_tab_remove.clone();
                    let on_edit = self.on_edit.clone();
                    let on_change = self.on_change.clone();
                    let rm_ctrl = is_controlled;

                    CloseIconButton::new()
                        .key(close_key)
                        .size(CLOSE_BTN_SIZE)
                        .icon_size(10.0)
                        .radius(CLOSE_BTN_SIZE * 0.5)
                        .icon_color(theme.text_color_placeholder)
                        .hover_icon_color(theme.color_white)
                        .hover_fill(theme.text_color_placeholder)
                        .on_press(TxHandler::from_erased(move |mut s, tx| {
                            // In uncontrolled mode, removing the active tab advances to neighbor.
                            if !rm_ctrl && rm_active == rm_name {
                                let next = next_active_after_remove(&rm_names, &rm_name);
                                rm_store.update(
                                    &rm_scope,
                                    &rm_root,
                                    TabsState::default,
                                    |st| {
                                        st.active = next.clone();
                                        st.bar_ready = true;
                                    },
                                );
                                if let Some(ref next_name) = next
                                    && let Some(ref cb) = on_change
                                {
                                    cb(s.reborrow(), next_name, tx);
                                }
                            }
                            if let Some(ref cb) = on_edit {
                                cb(s.reborrow(), Some(&rm_name), TabsEditAction::Remove, tx);
                            }
                            if let Some(ref cb) = on_rm {
                                cb(s, &rm_name, tx);
                            }
                        }))
                        .build(cx)
                } else {
                    el().key(close_key)
                        .size(CLOSE_BTN_SIZE, CLOSE_BTN_SIZE)
                        .radius(CLOSE_BTN_SIZE * 0.5)
                        .center()
                        .inert()
                        .a11y_hidden()
                        .child(
                            ElIcon::new(&ep_primitives::core_icons::CLOSE)
                                .size(10.0)
                                .color(theme.text_color_placeholder)
                                .build(cx),
                        )
                };
                // In `card` mode (`tabs.scss:277-315`), inactive tabs hide `×` until hovered.
                // Pin inside the 20px right padding and fade via GPU `group_opacity` so resting
                // tabs keep balanced padding, fixed topology, and zero layout shift on hover.
                // While unhovered, render a pure inert icon so clicking the tab's right edge
                // selects the tab instead of hitting the invisible close button.
                if is_card_inactive {
                    let close_top = (TABS_HEADER_HEIGHT - CLOSE_BTN_SIZE) * 0.5;
                    let mut close_wrap = el()
                        .pin(None, Some(close_top), Some(3.0), None)
                        .size(CLOSE_BTN_SIZE, CLOSE_BTN_SIZE)
                        .group_opacity(0.0, 1.0)
                        .group_motion(hover_anim, hover_anim)
                        .child(close_btn);
                    if !is_hovered {
                        close_wrap = close_wrap.inert();
                    }
                    item = item.child(close_wrap);
                } else {
                    item = item.child(close_btn);
                }
            }

            if disabled {
                item = item.aria_disabled(true).cursor(Cursor::NotAllowed);
            } else {
                item = item
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .hover_motion(hover_anim, hover_anim);

                if self.tabs_type == TabsType::Card && !is_active && is_closable {
                    let h_store = store.clone();
                    let h_scope = scope.clone();
                    let h_root = root_key.clone();
                    let h_name = name.clone();
                    item = item.on_hover_change_handler(rune::BoolHandler::from_erased(
                        move |_, inside, tx| {
                            let mut changed = false;
                            h_store.update_in_place_silent(
                                &h_scope,
                                &h_root,
                                TabsState::default,
                                |st| {
                                    if inside {
                                        if st.hovered_tab.as_deref() != Some(h_name.as_str()) {
                                            st.hovered_tab = Some(h_name.clone());
                                            changed = true;
                                        }
                                    } else if st.hovered_tab.as_deref() == Some(h_name.as_str()) {
                                        st.hovered_tab = None;
                                        changed = true;
                                    }
                                },
                            );
                            if changed {
                                h_store.update(&h_scope, &h_root, TabsState::default, |_| {});
                            } else {
                                tx.live_only();
                            }
                        },
                    ));
                }

                // Press activation handler.
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_root = root_key.clone();
                let p_name = name.clone();
                let p_active = active_name.clone();
                let p_ctrl = is_controlled;
                let p_motion = theme.motion;
                let p_on_click = self.on_tab_click.clone();
                let p_on_change = self.on_change.clone();
                item = item.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if let Some(ref cb) = p_on_click {
                        cb(s.reborrow(), &p_name, tx);
                    }
                    if p_active != p_name {
                        p_store.update(&p_scope, &p_root, TabsState::default, |st| {
                            if !p_ctrl {
                                st.active = Some(p_name.clone());
                            }
                            st.bar_ready = true;
                            if !st.visited.iter().any(|v| v == &p_name) {
                                st.visited.push(p_name.clone());
                            }
                        });
                        if p_motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = p_on_change {
                            cb(s, &p_name, tx);
                        }
                    }
                }));

                // Keyboard navigation matching Element Plus `tab-nav.tsx`.
                let k_store = store.clone();
                let k_scope = scope.clone();
                let k_root = root_key.clone();
                let k_enabled = enabled_indices.clone();
                let k_names = pane_names.clone();
                let k_active = active_name.clone();
                let k_ctrl = is_controlled;
                let k_motion = theme.motion;
                let k_on_change = self.on_change.clone();
                let k_on_click = self.on_tab_click.clone();
                item = item.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    let target_idx = match resolve_tab_key_target(&ev.key, idx, &k_enabled) {
                        TabKeyTarget::Move(next) => next,
                        TabKeyTarget::Activate => idx,
                        TabKeyTarget::Ignore => return false,
                    };
                    let target_name = &k_names[target_idx];
                    let target_key = format!("{k_root}/tab/{target_idx}");
                    tx.focus(&target_key, false);
                    if let Some(ref cb) = k_on_click {
                        cb(s.reborrow(), target_name, tx);
                    }
                    if k_active != *target_name {
                        k_store.update(&k_scope, &k_root, TabsState::default, |st| {
                            if !k_ctrl {
                                st.active = Some(target_name.clone());
                            }
                            st.bar_ready = true;
                            if !st.visited.iter().any(|v| v == target_name) {
                                st.visited.push(target_name.clone());
                            }
                        });
                        if k_motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = k_on_change {
                            cb(s, target_name, tx);
                        }
                    }
                    true
                }));
            }

            // Record layout rect for exact `Default` ink bar alignment (no-op once settled).
            if self.tabs_type == TabsType::Default {
                let l_store = store.clone();
                let l_scope = scope.clone();
                let l_root = root_key.clone();
                item = item.on_layout_any(move |rect, tx| {
                    let mut changed = false;
                    l_store.update_in_place_silent(
                        &l_scope,
                        &l_root,
                        TabsState::default,
                        |st| {
                            if st.tab_rects.len() <= idx {
                                st.tab_rects.resize(idx + 1, [0.0; 4]);
                            }
                            let prev = st.tab_rects[idx];
                            if rect_changed(prev, rect) {
                                st.tab_rects[idx] = rect;
                                changed = true;
                            }
                        },
                    );
                    if !changed {
                        tx.live_only();
                    }
                });
            }

            tab_els.push(item);
        }

        // Assemble tab nav strip.
        let mut nav = if is_horizontal {
            let mut r = row().key(format!("{root_key}/nav")).children(tab_els);
            if self.stretch {
                r = r.w_full();
            } else {
                r = r.w_fit();
            }
            r
        } else {
            col().key(format!("{root_key}/nav")).w_full().children(tab_els)
        };

        if self.tabs_type == TabsType::Card {
            let r = theme.border_radius_base;
            let (sides, corners) = match self.tab_position {
                TabPosition::Top => ([1.0, 1.0, 0.0, 1.0], [r, r, 0.0, 0.0]),
                TabPosition::Bottom => ([0.0, 1.0, 1.0, 1.0], [0.0, 0.0, r, r]),
                TabPosition::Left => ([1.0, 0.0, 1.0, 1.0], [r, 0.0, 0.0, r]),
                TabPosition::Right => ([1.0, 1.0, 1.0, 0.0], [0.0, r, r, 0.0]),
            };
            nav = nav
                .border_sides(sides, theme.border_color_light)
                .border_layout()
                .corners(corners)
                .clip_soft(0.0);
        }

        if self.tabs_type == TabsType::Default {
            let n_store = store.clone();
            let n_scope = scope.clone();
            let n_root = root_key.clone();
            nav = nav.on_layout_any(move |rect, tx| {
                let extent = if is_horizontal { rect[2] } else { rect[3] };
                let mut extent_changed = false;
                n_store.update_in_place_silent(&n_scope, &n_root, TabsState::default, |st| {
                    let prev_origin = st.nav_origin;
                    let dx = rect[0] - prev_origin[0];
                    let dy = rect[1] - prev_origin[1];
                    let origin_moved = dx.abs() > RECT_EPS || dy.abs() > RECT_EPS;
                    if !st.nav_measured {
                        st.nav_origin = [rect[0], rect[1]];
                        st.nav_extent = extent;
                        st.nav_measured = true;
                        extent_changed = true;
                    } else if origin_moved {
                        // Shift stored tab rects by the same delta so page scrolling stays idle.
                        st.nav_origin = [rect[0], rect[1]];
                        for tr in &mut st.tab_rects {
                            if tr[2] > 0.0 || tr[3] > 0.0 {
                                tr[0] += dx;
                                tr[1] += dy;
                            }
                        }
                    }
                    if (st.nav_extent - extent).abs() > RECT_EPS {
                        st.nav_extent = extent;
                        extent_changed = true;
                    }
                });
                if !extent_changed {
                    tx.live_only();
                }
            });
        }

        // Build `nav_wrap` with baseline track and fixed-topology sliding ink bar.
        let nav_wrap = build_nav_wrap(
            nav,
            &root_key,
            self.tabs_type,
            self.tab_position,
            self.stretch,
            bar_offset,
            bar_size,
            use_slide,
            theme,
        );

        // Optional `+` new-tab button (`addable || editable`).
        let show_add = self.addable || self.editable;
        let add_btn = show_add.then(|| {
            build_add_button(
                &root_key,
                self.tab_position,
                self.add_icon,
                self.focusable,
                self.on_tab_add,
                self.on_edit,
                theme,
                cx,
            )
        });

        // Header container (`tablist`).
        let mut header = if is_horizontal {
            let mut r = row()
                .key(format!("{root_key}/header"))
                .role("tablist")
                .w_full()
                .center_y()
                .child(nav_wrap);
            if let Some(btn) = add_btn {
                r = r.child(btn);
            }
            r
        } else {
            let mut c = col()
                .key(format!("{root_key}/header"))
                .role("tablist")
                .h_full()
                .child(nav_wrap);
            if let Some(btn) = add_btn {
                c = c.child(row().w_full().center().child(btn));
            }
            c
        };

        // Header edge rule for `Card` and `BorderCard` (background layer behind tabs).
        if self.tabs_type == TabsType::BorderCard {
            header = header.fill(theme.fill_color_light);
        }
        if matches!(self.tabs_type, TabsType::Card | TabsType::BorderCard) {
            let rule_color = if self.tabs_type == TabsType::BorderCard
                && matches!(
                    self.tab_position,
                    TabPosition::Bottom | TabPosition::Left | TabPosition::Right
                ) {
                theme.border_color
            } else {
                theme.border_color_light
            };
            let rule_sides = match self.tab_position {
                TabPosition::Top => [0.0, 0.0, 1.0, 0.0],
                TabPosition::Bottom => [1.0, 0.0, 0.0, 0.0],
                TabPosition::Left => [0.0, 1.0, 0.0, 0.0],
                TabPosition::Right => [0.0, 0.0, 0.0, 1.0],
            };
            header = header.border_sides(rule_sides, rule_color).border_layout();
        }

        let header_gap = self.header_gap.unwrap_or(match self.tabs_type {
            TabsType::BorderCard => 0.0,
            TabsType::Default | TabsType::Card => match self.tab_position {
                TabPosition::Top => DEFAULT_TOP_HEADER_GAP,
                TabPosition::Bottom | TabPosition::Left | TabPosition::Right => {
                    DEFAULT_SIDE_HEADER_GAP
                }
            },
        });

        let content_pad = self.content_padding.unwrap_or(match self.tabs_type {
            TabsType::BorderCard => DEFAULT_BORDER_CARD_PADDING,
            TabsType::Default | TabsType::Card => 0.0,
        });

        let mut panel = col()
            .key(format!("{root_key}/panel"))
            .role("tabpanel")
            .min_w(0.0)
            .padding(content_pad);
        if is_horizontal {
            panel = panel.w_full();
        } else {
            panel = panel.grow(1.0).h_full();
        }
        if let Some(body) = active_content {
            panel = panel.child(body);
        }

        // Compose root container in Element Plus orientation order.
        let mut root = match self.tab_position {
            TabPosition::Top => col().gap(header_gap).child(header).child(panel),
            TabPosition::Bottom => col().gap(header_gap).child(panel).child(header),
            TabPosition::Left => row().gap(header_gap).child(header).child(panel),
            TabPosition::Right => row().gap(header_gap).child(panel).child(header),
        }
        .key(root_key)
        .w_full()
        .min_w(0.0);

        if let Some(h) = self.height {
            root = root.h(h);
        }
        if self.tabs_type == TabsType::BorderCard {
            root = root
                .fill(theme.bg_color_overlay)
                .border(1.0, theme.border_color)
                .border_layout();
        }
        root
    }
}

enum TabKeyTarget {
    Move(usize),
    Activate,
    Ignore,
}

fn resolve_tab_key_target(key: &Key, current_idx: usize, enabled: &[usize]) -> TabKeyTarget {
    if enabled.is_empty() {
        return TabKeyTarget::Ignore;
    }
    let pos = enabled.iter().position(|&i| i == current_idx);
    match key {
        Key::Left | Key::Up => {
            let next_pos = match pos {
                Some(0) | None => enabled.len() - 1,
                Some(p) => p - 1,
            };
            TabKeyTarget::Move(enabled[next_pos])
        }
        Key::Right | Key::Down => {
            let next_pos = match pos {
                Some(p) if p + 1 < enabled.len() => p + 1,
                _ => 0,
            };
            TabKeyTarget::Move(enabled[next_pos])
        }
        Key::Home => TabKeyTarget::Move(enabled[0]),
        Key::End => TabKeyTarget::Move(enabled[enabled.len() - 1]),
        Key::Enter => TabKeyTarget::Activate,
        Key::Text(t) if t == " " => TabKeyTarget::Activate,
        _ => TabKeyTarget::Ignore,
    }
}

fn rect_changed(a: [f32; 4], b: [f32; 4]) -> bool {
    (a[0] - b[0]).abs() > RECT_EPS
        || (a[1] - b[1]).abs() > RECT_EPS
        || (a[2] - b[2]).abs() > RECT_EPS
        || (a[3] - b[3]).abs() > RECT_EPS
}

fn tab_padding_x(
    tabs_type: TabsType,
    pos: TabPosition,
    stretch: bool,
    idx: usize,
    total: usize,
) -> (f32, f32) {
    if tabs_type == TabsType::Default && pos.is_horizontal() && !stretch {
        let pl = if idx == 0 { 0.0 } else { TABS_ITEM_PADDING_X };
        let pr = if idx + 1 == total {
            0.0
        } else {
            TABS_ITEM_PADDING_X
        };
        (pl, pr)
    } else {
        (TABS_ITEM_PADDING_X, TABS_ITEM_PADDING_X)
    }
}

fn compute_ink_bar(
    state: &TabsState,
    active_idx: Option<usize>,
    total: usize,
    pos: TabPosition,
    stretch: bool,
) -> (f32, f32, bool) {
    let Some(idx) = active_idx else {
        return (0.0, 0.0, false);
    };
    let Some(&rect) = state.tab_rects.get(idx) else {
        return (0.0, 0.0, false);
    };
    if !state.nav_measured {
        return (0.0, 0.0, false);
    }
    if pos.is_horizontal() {
        if rect[2] <= 0.0 {
            return (0.0, 0.0, false);
        }
        let (pad_l, pad_r) = tab_padding_x(TabsType::Default, pos, stretch, idx, total);
        let rel_left = (rect[0] - state.nav_origin[0]).max(0.0);
        let offset = rel_left + pad_l;
        let size = (rect[2] - pad_l - pad_r).max(0.0);
        (offset, size, true)
    } else {
        if rect[3] <= 0.0 {
            return (0.0, 0.0, false);
        }
        let rel_top = (rect[1] - state.nav_origin[1]).max(0.0);
        (rel_top, rect[3].max(0.0), true)
    }
}

fn next_active_after_remove(names: &[String], removed: &str) -> Option<String> {
    let idx = names.iter().position(|n| n == removed)?;
    if idx + 1 < names.len() {
        Some(names[idx + 1].clone())
    } else if idx > 0 {
        Some(names[idx - 1].clone())
    } else {
        None
    }
}

fn apply_tab_surface_style(
    mut item: El,
    tabs_type: TabsType,
    pos: TabPosition,
    idx: usize,
    is_active: bool,
    theme: &ElTheme,
) -> El {
    match tabs_type {
        TabsType::Default => item,
        TabsType::Card => {
            if idx > 0 {
                let sep = match pos {
                    TabPosition::Top | TabPosition::Bottom => [0.0, 0.0, 0.0, 1.0],
                    TabPosition::Left | TabPosition::Right => [1.0, 0.0, 0.0, 0.0],
                };
                item = item.border_sides(sep, theme.border_color_light).border_layout();
            }
            if is_active {
                item = item.fill(theme.bg_color);
                // Mask the header seam along the content-facing edge without negative margins.
                let seam_mask = match pos {
                    TabPosition::Top => el()
                        .pin(Some(0.0), None, Some(0.0), Some(-1.0))
                        .h(2.0)
                        .fill(theme.bg_color)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Bottom => el()
                        .pin(Some(0.0), Some(-1.0), Some(0.0), None)
                        .h(2.0)
                        .fill(theme.bg_color)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Left => el()
                        .pin(None, Some(0.0), Some(-1.0), Some(0.0))
                        .w(2.0)
                        .fill(theme.bg_color)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Right => el()
                        .pin(Some(-1.0), Some(0.0), None, Some(0.0))
                        .w(2.0)
                        .fill(theme.bg_color)
                        .inert()
                        .a11y_hidden(),
                };
                item = item.child(seam_mask);
            }
            item
        }
        TabsType::BorderCard => {
            if is_active {
                let sides = match pos {
                    TabPosition::Top | TabPosition::Bottom => [0.0, 1.0, 0.0, 1.0],
                    TabPosition::Left | TabPosition::Right => [1.0, 0.0, 1.0, 0.0],
                };
                item = item
                    .fill(theme.bg_color_overlay)
                    .border_sides(sides, theme.border_color)
                    .border_layout();
                let seam_mask = match pos {
                    TabPosition::Top => el()
                        .pin(Some(0.0), None, Some(0.0), Some(-1.0))
                        .h(2.0)
                        .fill(theme.bg_color_overlay)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Bottom => el()
                        .pin(Some(0.0), Some(-1.0), Some(0.0), None)
                        .h(2.0)
                        .fill(theme.bg_color_overlay)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Left => el()
                        .pin(None, Some(0.0), Some(-1.0), Some(0.0))
                        .w(2.0)
                        .fill(theme.bg_color_overlay)
                        .inert()
                        .a11y_hidden(),
                    TabPosition::Right => el()
                        .pin(Some(-1.0), Some(0.0), None, Some(0.0))
                        .w(2.0)
                        .fill(theme.bg_color_overlay)
                        .inert()
                        .a11y_hidden(),
                };
                item = item.child(seam_mask);
            }
            item
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_nav_wrap(
    nav: El,
    root_key: &str,
    tabs_type: TabsType,
    pos: TabPosition,
    stretch: bool,
    bar_offset: f32,
    bar_size: f32,
    use_slide: bool,
    theme: &ElTheme,
) -> El {
    let is_horizontal = pos.is_horizontal();
    let mut wrap = if is_horizontal {
        let r = row().key(format!("{root_key}/nav-wrap")).grow(1.0).min_w(0.0);
        if stretch { r.w_full() } else { r }
    } else {
        col().key(format!("{root_key}/nav-wrap")).grow(1.0)
    };

    if tabs_type == TabsType::Default {
        let track_bg = match pos {
            TabPosition::Top => el()
                .key(format!("{root_key}/track-bg"))
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(TABS_INK_THICKNESS)
                .fill(theme.border_color_light)
                .inert()
                .a11y_hidden(),
            TabPosition::Bottom => el()
                .key(format!("{root_key}/track-bg"))
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .h(TABS_INK_THICKNESS)
                .fill(theme.border_color_light)
                .inert()
                .a11y_hidden(),
            TabPosition::Left => el()
                .key(format!("{root_key}/track-bg"))
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(TABS_INK_THICKNESS)
                .fill(theme.border_color_light)
                .inert()
                .a11y_hidden(),
            TabPosition::Right => el()
                .key(format!("{root_key}/track-bg"))
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w(TABS_INK_THICKNESS)
                .fill(theme.border_color_light)
                .inert()
                .a11y_hidden(),
        };

        let anim = if use_slide {
            MotionPrimitives::slide_anim(theme)
        } else {
            Anim::INSTANT
        };
        let ink_color: Color = theme.primary.base;

        let ink_track = if is_horizontal {
            let spacer = el()
                .key(format!("{root_key}/ink-spacer"))
                .w(bar_offset.max(0.0))
                .h(TABS_INK_THICKNESS)
                .shrink_by(0.0)
                .animated_changes()
                .frame_motion(anim);
            let bar = el()
                .key(format!("{root_key}/ink-bar"))
                .w(bar_size.max(0.0))
                .h(TABS_INK_THICKNESS)
                .shrink_by(0.0)
                .fill(ink_color)
                .animated_changes()
                .frame_motion(anim);
            let tr = row()
                .key(format!("{root_key}/ink-track"))
                .h(TABS_INK_THICKNESS)
                .inert()
                .a11y_hidden()
                .child(spacer)
                .child(bar);
            match pos {
                TabPosition::Top => tr.pin(Some(0.0), None, Some(0.0), Some(0.0)),
                TabPosition::Bottom => tr.pin(Some(0.0), Some(0.0), Some(0.0), None),
                _ => tr,
            }
        } else {
            let spacer = el()
                .key(format!("{root_key}/ink-spacer"))
                .w(TABS_INK_THICKNESS)
                .h(bar_offset.max(0.0))
                .shrink_by(0.0)
                .animated_changes()
                .frame_motion(anim);
            let bar = el()
                .key(format!("{root_key}/ink-bar"))
                .w(TABS_INK_THICKNESS)
                .h(bar_size.max(0.0))
                .shrink_by(0.0)
                .fill(ink_color)
                .animated_changes()
                .frame_motion(anim);
            let tr = col()
                .key(format!("{root_key}/ink-track"))
                .w(TABS_INK_THICKNESS)
                .inert()
                .a11y_hidden()
                .child(spacer)
                .child(bar);
            match pos {
                TabPosition::Left => tr.pin(None, Some(0.0), Some(0.0), Some(0.0)),
                TabPosition::Right => tr.pin(Some(0.0), Some(0.0), None, Some(0.0)),
                _ => tr,
            }
        };

        wrap = wrap.child(track_bg).child(nav).child(ink_track);
    } else {
        wrap = wrap.child(nav);
    }

    wrap
}

#[allow(clippy::too_many_arguments)]
fn build_add_button(
    root_key: &str,
    pos: TabPosition,
    add_icon: Option<Slot>,
    focusable: bool,
    on_tab_add: Option<TabsAddFn>,
    on_edit: Option<TabsEditFn>,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let label = if is_zh_cn_tag(cx.locale().lang_tag()) {
        "添加标签页"
    } else {
        "Add tab"
    };
    let icon_el = match add_icon {
        Some(Slot::Custom { render, .. }) => row()
            .center()
            .color(theme.text_color_primary)
            .group_color(theme.primary.base)
            .child(render(cx)),
        Some(Slot::Text(s)) => text(s)
            .font(theme.font_sm())
            .color(theme.text_color_primary)
            .group_color(theme.primary.base),
        None => ElIcon::new(&PLUS)
            .size(12.0)
            .color(theme.text_color_primary)
            .group_color(theme.primary.base)
            .build(cx),
    };

    let mut btn = el()
        .key(format!("{root_key}/add"))
        .role("button")
        .label(label)
        .size(NEW_TAB_BTN_SIZE, NEW_TAB_BTN_SIZE)
        .center()
        .shrink_by(0.0)
        .radius(NEW_TAB_BTN_RADIUS)
        .border(1.0, theme.border_color)
        .border_layout()
        .hover_border(theme.primary.base)
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .focusable(focusable)
        .keyboard_focus_only()
        .press_on_return()
        .focus_ring(2.0, 1.0, theme.primary.light_5)
        .child(icon_el);

    if pos.is_horizontal() {
        btn = btn.ml(10.0).my(10.0);
    } else {
        btn = btn.my(10.0);
    }

    let p_add = on_tab_add.clone();
    let p_edit = on_edit.clone();
    btn.on_press(TxHandler::from_erased(move |mut s, tx| {
        if let Some(ref cb) = p_edit {
            cb(s.reborrow(), None, TabsEditAction::Add, tx);
        }
        if let Some(ref cb) = p_add {
            cb(s, tx);
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::store::DEFAULT_GRACE_EPOCHS;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    fn panel_text<S: 'static>(h: &RuneTestHarness<S>) -> Vec<String> {
        h.elements().into_iter().filter_map(|e| e.text).collect()
    }

    #[test]
    fn default_tabs_switch_active_glide_ink_bar_and_idle_cleanly() {
        #[derive(Default)]
        struct State {
            clicks: Vec<String>,
            changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Tabs::new()
                        .key("t-basic")
                        .default_active("first")
                        .pane(TabPane::new("User").name("first").content("User Panel"))
                        .pane(TabPane::new("Config").name("second").content("Config Panel"))
                        .pane(TabPane::new("Role").name("third").content("Role Panel"))
                        .on_tab_click(|s: &mut State, n| s.clicks.push(n.to_owned()))
                        .on_change(|s: &mut State, n| s.changes.push(n.to_owned()))
                        .build(cx),
                )
            },
            (640.0, 260.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        // Settle initial `on_layout_any` measurement pass (snaps ink bar with zero fly-in).
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(panel_text(&h).iter().any(|t| t == "User Panel"));

        let bar_start = h.presented("t-basic/ink-bar").expect("ink bar mounted").0;
        assert!(bar_start[2] > 0.0, "expected measured ink bar width > 0");

        h.click_key("t-basic/tab/1");
        h.assert_no_sticky_mouse_focus();
        assert_eq!(h.state().clicks, vec!["second"]);
        assert_eq!(h.state().changes, vec!["second"]);
        assert!(panel_text(&h).iter().any(|t| t == "Config Panel"));

        // Mid-glide check: ink bar animates smoothly without overshooting final X.
        h.runtime_mut().frame(0.032);
        let bar_mid = h.presented("t-basic/ink-bar").expect("mid ink bar").0;
        let mut max_x = bar_mid[0];
        for _ in 0..30 {
            h.runtime_mut().frame(1.0 / 60.0);
            if let Some((r, _)) = h.presented("t-basic/ink-bar") {
                max_x = max_x.max(r[0]);
            }
        }
        let bar_end = h.presented("t-basic/ink-bar").expect("settled ink bar").0;
        assert!(
            bar_end[0] > bar_start[0] + 10.0,
            "expected ink bar to glide right: start={} end={}",
            bar_start[0],
            bar_end[0]
        );
        assert!(
            max_x <= bar_end[0] + 0.5,
            "ink bar must not overshoot: max_x={max_x} end_x={}",
            bar_end[0]
        );
        assert!(!h.animating(), "tabs must settle to 0 FPS idle");
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn reduced_motion_snaps_ink_bar_instantly() {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Tabs::new()
                        .key("t-nomotion")
                        .default_active("a")
                        .pane(TabPane::new("Alpha").name("a").content("A"))
                        .pane(TabPane::new("Beta Long").name("b").content("B"))
                        .build(cx),
                )
            },
            (500.0, 200.0),
            cfg,
            ElLocale::en_us(),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let start = h.presented("t-nomotion/ink-bar").expect("bar start").0;

        h.click_key("t-nomotion/tab/1");
        let _ = h.runtime_mut().frame(1.0 / 60.0);
        let snapped = h.presented("t-nomotion/ink-bar").expect("bar end").0;
        assert!(snapped[0] > start[0] + 10.0);
        let mut settle = 0;
        while h.runtime().animating() && settle < 30 {
            h.runtime_mut().frame(1.0 / 60.0);
            settle += 1;
        }
        assert!(!h.runtime().animating(), "reduced motion must settle cleanly to 0-FPS idle");
    }

    #[test]
    fn controlled_active_is_authoritative_and_emits_change() {
        struct State {
            active: String,
            requested: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State {
                active: String::from("one"),
                requested: Vec::new(),
            },
            |s, cx| {
                Tabs::new()
                    .key("t-ctrl")
                    .active(s.active.clone())
                    .pane(TabPane::new("One").name("one").content("Body One"))
                    .pane(TabPane::new("Two").name("two").content("Body Two"))
                    .on_change(|st: &mut State, name| st.requested.push(name.to_owned()))
                    .build(cx)
            },
            (480.0, 200.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);
        h.click_key("t-ctrl/tab/1");
        assert_eq!(h.state().requested, vec!["two"]);
        assert_eq!(h.state().active, "one");
        assert!(panel_text(&h).iter().any(|t| t == "Body One"));
    }

    #[test]
    fn disabled_tab_ignored_and_skipped_by_keyboard_navigation() {
        #[derive(Default)]
        struct State {
            changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Tabs::new()
                    .key("t-kb")
                    .default_active("0")
                    .pane(TabPane::new("First").content("P0"))
                    .pane(TabPane::new("Disabled").disabled(true).content("P1"))
                    .pane(TabPane::new("Third").content("P2"))
                    .on_change(|s: &mut State, n| s.changes.push(n.to_owned()))
                    .build(cx)
            },
            (520.0, 200.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);

        // Clicking disabled tab must be ignored.
        h.click_key("t-kb/tab/1");
        assert!(h.state().changes.is_empty());
        assert!(panel_text(&h).iter().any(|t| t == "P0"));

        // Tab focuses first tab; ArrowRight skips disabled index 1 -> lands on index 2.
        h.press_key(Key::Tab);
        h.press_key(Key::Right);
        assert_eq!(h.state().changes, vec!["2"]);
        assert!(panel_text(&h).iter().any(|t| t == "P2"));

        // ArrowRight wraps back to index 0; Home/End jump to bounds.
        h.press_key(Key::Right);
        assert_eq!(h.state().changes, vec!["2", "0"]);
        h.press_key(Key::End);
        assert_eq!(h.state().changes, vec!["2", "0", "2"]);
        h.press_key(Key::Home);
        assert_eq!(h.state().changes, vec!["2", "0", "2", "0"]);
    }

    #[test]
    fn editable_tabs_close_without_activating_and_add_fires_callbacks() {
        #[derive(Default)]
        struct State {
            added: usize,
            removed: Vec<String>,
            edits: Vec<(Option<String>, TabsEditAction)>,
            changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Tabs::new()
                    .key("t-edit")
                    .card()
                    .editable(true)
                    .default_active("a")
                    .pane(TabPane::new("Tab A").name("a").content("Content A"))
                    .pane(TabPane::new("Tab B").name("b").content("Content B"))
                    .on_tab_add(|s: &mut State| s.added += 1)
                    .on_tab_remove(|s: &mut State, n| s.removed.push(n.to_owned()))
                    .on_edit(|s: &mut State, n, act| {
                        s.edits.push((n.map(str::to_owned), act));
                    })
                    .on_change(|s: &mut State, n| s.changes.push(n.to_owned()))
                    .build(cx)
            },
            (520.0, 220.0),
        );
        h.assert_no_duplicate_keys();
        h.pump_until_idle(1.0 / 60.0, 8);

        // Close inactive tab "b": must NOT switch active tab from "a".
        h.click_key("t-edit/close/1");
        assert_eq!(h.state().removed, vec!["b"]);
        assert!(h.state().changes.is_empty());
        assert!(panel_text(&h).iter().any(|t| t == "Content A"));

        // Press `+` add button.
        h.click_key("t-edit/add");
        assert_eq!(h.state().added, 1);

        // Close active tab "a" in uncontrolled mode -> advances to neighbor "b".
        h.click_key("t-edit/close/0");
        assert_eq!(h.state().removed, vec!["b", "a"]);
        assert_eq!(h.state().changes, vec!["b"]);
        assert_eq!(
            h.state().edits,
            vec![
                (Some(String::from("b")), TabsEditAction::Remove),
                (None, TabsEditAction::Add),
                (Some(String::from("a")), TabsEditAction::Remove),
            ]
        );
    }

    #[test]
    fn all_variants_positions_and_themes_render_cleanly_at_zero_fps_idle() {
        for dark in [false, true] {
            let cfg = ThemeConfig {
                dark,
                ..ThemeConfig::default()
            };
            let loc = if dark {
                ElLocale::zh_cn()
            } else {
                ElLocale::en_us()
            };
            for ty in [TabsType::Default, TabsType::Card, TabsType::BorderCard] {
                for pos in [
                    TabPosition::Top,
                    TabPosition::Right,
                    TabPosition::Bottom,
                    TabPosition::Left,
                ] {
                    let mut h = RuneTestHarness::with_config(
                        (),
                        move |_, cx| {
                            Tabs::new()
                                .key("t-matrix")
                                .tabs_type(ty)
                                .tab_position(pos)
                                .stretch(pos.is_horizontal())
                                .height(160.0)
                                .default_active("first")
                                .pane(
                                    TabPane::new(Slot::render(|c| {
                                        row()
                                            .center_y()
                                            .gap(4.0)
                                            .child(text("Custom"))
                                            .child(
                                                ElIcon::new(&ep_primitives::core_icons::CALENDAR)
                                                    .size(12.0)
                                                    .build(c),
                                            )
                                    }))
                                    .name("first")
                                    .content("First body"),
                                )
                                .pane(
                                    TabPane::new("Second")
                                        .name("second")
                                        .lazy(true)
                                        .content("Lazy body"),
                                )
                                .build(cx)
                        },
                        (640.0, 240.0),
                        cfg.clone(),
                        loc.clone(),
                    );
                    h.assert_no_duplicate_keys();
                    h.pump_until_idle(1.0 / 60.0, 10);
                    assert!(!h.animating());
                    assert!(h.next_wake().is_none());
                }
            }
        }
    }

    #[test]
    fn store_gc_reclaims_unmounted_tabs_state() {
        let mut h = RuneTestHarness::new(
            true,
            |mounted, cx| {
                if *mounted {
                    Tabs::new()
                        .key("t-gc")
                        .default_active("0")
                        .pane(TabPane::new("One").content("1"))
                        .pane(TabPane::new("Two").content("2"))
                        .build(cx)
                } else {
                    el().key("empty")
                }
            },
            (400.0, 200.0),
        );
        let store = h.store();
        h.pump_until_idle(1.0 / 60.0, 6);
        assert!(store.active_entry_count() > 0);

        h.update_state(|m, _| *m = false);
        h.pump_until_idle(1.0 / 60.0, 2);
        for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
            store.finish_frame();
        }
        assert_eq!(store.active_entry_count(), 0);
    }

    #[test]
    fn unhovered_inactive_card_tab_right_edge_click_selects_not_closes() {
        #[derive(Default)]
        struct St {
            active: String,
            removed: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            St {
                active: "first".to_owned(),
                removed: Vec::new(),
            },
            |st, cx| {
                Tabs::new()
                    .key("t-card-close")
                    .tabs_type(TabsType::Card)
                    .closable(true)
                    .active(st.active.clone())
                    .pane(TabPane::new("First").name("first").content("One"))
                    .pane(TabPane::new("Second").name("second").content("Two"))
                    .on_change(|s: &mut St, name| s.active = name.to_owned())
                    .on_tab_remove(|s: &mut St, name| s.removed.push(name.to_owned()))
                    .build(cx)
            },
            (480.0, 220.0),
        );
        h.pump_until_idle(1.0 / 60.0, 6);

        let second_rect = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("t-card-close/tab/1"))
            .expect("second tab rect")
            .rect;
        // Click inside the right 10px padding where the hidden close button sits without hovering first.
        let right_x = second_rect[0] + second_rect[2] - 8.0;
        let mid_y = second_rect[1] + second_rect[3] * 0.5;
        h.runtime_mut().pointer_down(right_x, mid_y);
        let _ = h.runtime_mut().frame(1.0 / 60.0);
        h.runtime_mut().pointer_up(right_x, mid_y);
        h.pump_until_idle(1.0 / 60.0, 6);

        assert_eq!(h.state().active, "second", "right-edge click on unhovered inactive card tab must select it");
        assert!(h.state().removed.is_empty(), "invisible close button must not fire on unhovered click");

        // Now hover the now-inactive `first` tab so its close button becomes interactive, then click `×`.
        let first_rect = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("t-card-close/tab/0"))
            .expect("first tab rect")
            .rect;
        let first_cx = first_rect[0] + first_rect[2] * 0.5;
        let first_cy = first_rect[1] + first_rect[3] * 0.5;
        h.runtime_mut().pointer_move(first_cx, first_cy);
        h.pump_until_idle(1.0 / 60.0, 6);
        let close_rect = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("t-card-close/close/0"))
            .expect("first tab close rect")
            .rect;
        h.runtime_mut().pointer_down(close_rect[0] + close_rect[2] * 0.5, close_rect[1] + close_rect[3] * 0.5);
        let _ = h.runtime_mut().frame(1.0 / 60.0);
        h.runtime_mut().pointer_up(close_rect[0] + close_rect[2] * 0.5, close_rect[1] + close_rect[3] * 0.5);
        h.pump_until_idle(1.0 / 60.0, 6);
        assert_eq!(h.state().removed, vec!["first"], "hovered inactive card tab close button must still remove it");
    }
}
