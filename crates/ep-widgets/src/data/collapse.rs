//! Element Plus `2.14.10` `Collapse`, `CollapseItem`, and `CollapseTransition` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/collapse/`,
//! `.ref/element-plus/packages/components/collapse-transition/`,
//! `.ref/element-plus/packages/theme-chalk/src/collapse.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/collapse-item.scss`:
//! - `CollapseIconPosition`: `Left`, `Right` (default `Right`)
//! - `accordion` single-panel mode and default multi-panel mode
//! - Controlled `active` / `active_name` and uncontrolled `default_active` / `default_active_name`
//!   backed by instance-isolated `WidgetStore` (`cx.store()`, zero `thread_local!`)
//! - Synchronous `before_collapse` guard veto and `on_change` callbacks (typed and state-erased)
//! - Fixed-topology disclosure motion via `MotionPrimitives::animated_disclosure_box`
//!   (`CollapseTransition`), respecting `theme.motion` and settling to `0 FPS` idle
//! - Custom `title_slot` and `icon_slot` closures receiving `is_active: bool`, plus `IconSource`
//! - Accessible `role("button")`, `.expanded(is_active)`, `role("region")`, `.aria_disabled(true)`,
//!   `Enter`/`Space` keyboard toggling, and `.keyboard_focus_only()` (zero sticky mouse focus).

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::ARROW_RIGHT;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{IconSource, MotionPrimitives, Slot};
use ep_primitives::store::WidgetStore;
use rune::{
    Cursor, El, Key, KeyEvent, KeyHandler, StateAccess, TextStyle, Tx, TxHandler, col, el, row,
    text,
};

/// Official Element Plus collapse header minimum height (`$collapse.header-height: 48px`).
pub const COLLAPSE_HEADER_HEIGHT: f32 = 48.0;
/// Official Element Plus collapse header font size (`$collapse.header-font-size: 13px`).
pub const COLLAPSE_HEADER_FONT_SIZE: f32 = 13.0;
/// Official Element Plus collapse header line height for wrapped multi-line titles.
const COLLAPSE_HEADER_LINE_HEIGHT: f32 = 20.0;
/// Vertical header padding keeping single-line headers at `48px` while breathing when wrapped.
const COLLAPSE_HEADER_PADDING_Y: f32 = 12.0;
/// Official Element Plus collapse content font size (`$collapse.content-font-size: 13px`).
pub const COLLAPSE_CONTENT_FONT_SIZE: f32 = 13.0;
/// Official Element Plus collapse content line height (`13 * 1.769230769230769 ≈ 23px`).
pub const COLLAPSE_CONTENT_LINE_HEIGHT: f32 = 23.0;
/// Official Element Plus collapse content bottom padding (`padding-bottom: 25px`).
pub const COLLAPSE_CONTENT_PADDING_BOTTOM: f32 = 25.0;
/// Official Element Plus expand icon gap / right padding (`8px` in `collapse.scss`).
const COLLAPSE_ICON_GAP: f32 = 8.0;
/// Default chevron glyph size aligned with the `13px` header text.
const COLLAPSE_ARROW_SIZE: f32 = 13.0;
/// Fallback root key when the caller omits `.key(...)`.
const DEFAULT_COLLAPSE_KEY: &str = "ep-collapse";

/// Type-erased change callback: `(state, active_names, tx)`.
pub type CollapseChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;
/// Type-erased pre-toggle guard: `(state, item_name, tx) -> allow`.
pub type CollapseBeforeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx) -> bool>;
/// Context-aware custom slot closure parameterized by whether the panel is currently expanded.
pub type CollapseActiveSlotFn = Rc<dyn Fn(bool, &UiCtx) -> El>;

/// Expand icon placement matching Element Plus `CollapseProps['expandIconPosition']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CollapseIconPosition {
    /// Arrow rendered to the left of the panel title (`gap: 8px`).
    Left,
    /// Arrow rendered to the right of the panel title (`padding-right: 8px`).
    #[default]
    Right,
}

impl CollapseIconPosition {
    /// Canonical Element Plus string keyword (`"left"` or `"right"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Private wrapper preventing `TypeId` collisions inside [`WidgetStore`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CollapseState(Vec<String>);

/// Reusable Element Plus `CollapseTransition` (`<el-collapse-transition>`).
///
/// Wraps content in a fixed-topology vertical disclosure box via
/// [`MotionPrimitives::animated_disclosure_box`], clipping both axes during animation,
/// marking collapsed content inert/a11y-hidden, respecting `theme.motion`, and settling
/// to `0 FPS` idle.
pub struct CollapseTransition {
    key: Option<String>,
    open: bool,
    child: Option<El>,
}

impl CollapseTransition {
    /// Creates a [`CollapseTransition`] wrapping `child` with initial visibility `open`.
    pub fn new(open: bool, child: El) -> Self {
        Self {
            key: None,
            open,
            child: Some(child),
        }
    }

    /// Sets the stable element key for the disclosure container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets whether the wrapped content is expanded (`true`) or collapsed (`false`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Replaces the wrapped content element.
    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    /// Builds the fixed-topology disclosure element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let content = self.child.unwrap_or_else(|| col().w_full());
        let mut outer = MotionPrimitives::animated_disclosure_box(content, self.open, cx.theme());
        if let Some(k) = self.key {
            outer = outer.key(k);
        }
        outer
    }
}

/// Single collapsible panel matching Element Plus `<el-collapse-item>`.
pub struct CollapseItem {
    name: Option<String>,
    title: Option<Slot>,
    title_slot: Option<CollapseActiveSlotFn>,
    icon: Option<IconSource>,
    icon_slot: Option<CollapseActiveSlotFn>,
    disabled: bool,
    content: Option<Slot>,
    children: Vec<El>,
}

impl Default for CollapseItem {
    fn default() -> Self {
        Self::empty()
    }
}

impl CollapseItem {
    /// Creates a [`CollapseItem`] with the given header title.
    pub fn new(title: impl Into<Slot>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::empty()
        }
    }

    /// Creates an empty [`CollapseItem`] (useful when supplying [`Self::title_slot`]).
    pub fn empty() -> Self {
        Self {
            name: None,
            title: None,
            title_slot: None,
            icon: None,
            icon_slot: None,
            disabled: false,
            content: None,
            children: Vec::new(),
        }
    }

    /// Sets the unique identification name of this panel (defaults to its 0-based index string).
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the header title content.
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets a dynamic title slot closure receiving `(is_active, cx)`.
    ///
    /// Mirrors Element Plus `<template #title="{ isActive }">`.
    pub fn title_slot(mut self, f: impl Fn(bool, &UiCtx) -> El + 'static) -> Self {
        self.title_slot = Some(Rc::new(f));
        self
    }

    /// Overrides the expand indicator icon (rotates `90°` clockwise when active).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets a dynamic icon slot closure receiving `(is_active, cx)` without auto-rotation.
    ///
    /// Mirrors Element Plus `<template #icon="{ isActive }">`.
    pub fn icon_slot(mut self, f: impl Fn(bool, &UiCtx) -> El + 'static) -> Self {
        self.icon_slot = Some(Rc::new(f));
        self
    }

    /// Disables user interaction on this panel header.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets rich body content rendered inside the collapsible panel.
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Appends a child element to the collapsible panel body.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to the collapsible panel body.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }
}

/// Element Plus `2.14.10` `Collapse` accordion / disclosure group (`<el-collapse>`).
pub struct Collapse {
    key: Option<String>,
    accordion: bool,
    active: Option<Vec<String>>,
    default_active: Vec<String>,
    expand_icon_position: CollapseIconPosition,
    items: Vec<CollapseItem>,
    before_collapse: Option<CollapseBeforeFn>,
    on_change: Option<CollapseChangeFn>,
}

impl Default for Collapse {
    fn default() -> Self {
        Self::new()
    }
}

impl Collapse {
    /// Creates an empty [`Collapse`] with Element Plus defaults
    /// (`accordion = false`, `expand_icon_position = Right`).
    pub fn new() -> Self {
        Self {
            key: None,
            accordion: false,
            active: None,
            default_active: Vec::new(),
            expand_icon_position: CollapseIconPosition::Right,
            items: Vec::new(),
            before_collapse: None,
            on_change: None,
        }
    }

    /// Sets the stable root key used for element keying and `WidgetStore` isolation.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Enables or disables single-panel accordion mode.
    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Sets controlled active panel names (overrides internal `WidgetStore` state).
    pub fn active<I, T>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.active = Some(names.into_iter().map(Into::into).collect());
        self
    }

    /// Sets a single controlled active panel name (empty string collapses all panels).
    pub fn active_name(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.active = Some(if name.is_empty() {
            Vec::new()
        } else {
            vec![name]
        });
        self
    }

    /// Sets the initial active panel names used when [`Self::active`] is omitted.
    pub fn default_active<I, T>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<String>,
    {
        self.default_active = names.into_iter().map(Into::into).collect();
        self
    }

    /// Sets a single initial active panel name used when [`Self::active`] is omitted.
    pub fn default_active_name(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.default_active = if name.is_empty() {
            Vec::new()
        } else {
            vec![name]
        };
        self
    }

    /// Sets expand icon placement (`Left` or `Right`).
    pub fn expand_icon_position(mut self, position: CollapseIconPosition) -> Self {
        self.expand_icon_position = position;
        self
    }

    /// Appends a [`CollapseItem`] panel.
    pub fn item(mut self, item: CollapseItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`CollapseItem`] panels.
    pub fn items(mut self, items: impl IntoIterator<Item = CollapseItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Registers a typed synchronous guard invoked before a panel toggles; returning `false`
    /// prevents state change and suppresses `on_change`.
    pub fn before_collapse<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str) -> bool + 'static,
    ) -> Self {
        self.before_collapse = Some(Rc::new(move |mut s, name, _| {
            s.reborrow().cast::<S>().is_none_or(|st| f(st, name))
        }));
        self
    }

    /// Registers a typed synchronous guard receiving `&mut S`, the target panel name, and `&mut Tx`.
    pub fn before_collapse_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.before_collapse = Some(Rc::new(move |mut s, name, tx| {
            s.reborrow().cast::<S>().is_none_or(|st| f(st, name, tx))
        }));
        self
    }

    /// Registers a state-erased synchronous guard invoked before a panel toggles.
    pub fn before_collapse_any(mut self, f: impl Fn(&str, &mut Tx) -> bool + 'static) -> Self {
        self.before_collapse = Some(Rc::new(move |_, name, tx| f(name, tx)));
        self
    }

    /// Registers a raw type-erased `before_collapse` guard receiving [`StateAccess`].
    pub fn before_collapse_handler(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.before_collapse = Some(Rc::new(f));
        self
    }

    /// Registers a typed change callback invoked with the next active panel names.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[String]) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, active, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, active);
            }
        }));
        self
    }

    /// Registers a typed change callback receiving `&mut S`, active panel names, and `&mut Tx`.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |mut s, active, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, active, tx);
            }
        }));
        self
    }

    /// Registers a state-erased change callback receiving active panel names and `&mut Tx`.
    pub fn on_change_any(mut self, f: impl Fn(&[String], &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, active, tx| f(active, tx)));
        self
    }

    /// Registers a raw type-erased change callback receiving [`StateAccess`].
    pub fn on_change_handler(
        mut self,
        f: impl Fn(StateAccess<'_>, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Builds the collapse container using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope().to_owned();
        let root_key = self
            .key
            .unwrap_or_else(|| DEFAULT_COLLAPSE_KEY.to_owned());
        let accordion = self.accordion;
        let is_controlled = self.active.is_some();

        let controlled_state = self
            .active
            .map(|names| CollapseState(normalize_active(names, accordion)));
        let default_active = self.default_active;
        let mut active_names = store
            .resolve_state(&scope, &root_key, controlled_state.as_ref(), || {
                CollapseState(normalize_active(default_active, accordion))
            })
            .0;
        if accordion && active_names.len() > 1 {
            active_names.truncate(1);
        }

        let border_color = theme.border_color_lighter;
        let bg_color = theme.fill_color_blank;
        let header_font = TextStyle::new(COLLAPSE_HEADER_FONT_SIZE, 500.0)
            .lh(COLLAPSE_HEADER_LINE_HEIGHT);
        let content_font = TextStyle::new(COLLAPSE_CONTENT_FONT_SIZE, 400.0)
            .lh(COLLAPSE_CONTENT_LINE_HEIGHT);
        let total = self.items.len();

        let mut item_els = Vec::with_capacity(total);
        for (idx, item) in self.items.into_iter().enumerate() {
            let item_name = item.name.unwrap_or_else(|| idx.to_string());
            let is_active = active_names.iter().any(|n| n == &item_name);
            let disabled = item.disabled;

            let header_fg = if disabled {
                theme.text_color_disabled
            } else {
                theme.text_color_primary
            };

            let aria_label = item
                .title
                .as_ref()
                .and_then(Slot::search_text)
                .filter(|s| !s.is_empty())
                .unwrap_or(item_name.as_str())
                .to_owned();

            let title_el = if let Some(ref slot_fn) = item.title_slot {
                slot_fn(is_active, cx)
            } else if let Some(ref title_slot) = item.title {
                title_slot.render_text_with(cx, |s, _| {
                    text(s.to_owned())
                        .font(header_font)
                        .color(header_fg)
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap()
                })
            } else {
                text("")
                    .font(header_font)
                    .color(header_fg)
            };
            let title_wrap = row().grow(1.0).min_w(0.0).center_y().child(title_el);

            let arrow_el = if let Some(ref icon_fn) = item.icon_slot {
                icon_fn(is_active, cx)
            } else {
                let icon_src = item
                    .icon
                    .unwrap_or(IconSource::Static(&ARROW_RIGHT));
                ElIcon::new(icon_src)
                    .size(COLLAPSE_ARROW_SIZE)
                    .color(header_fg)
                    .rotate(if is_active { 90.0 } else { 0.0 })
                    .build(cx)
            };
            let arrow_wrap = el().shrink_by(0.0).center().child(arrow_el);

            let mut header = row()
                .key(format!("{root_key}/header/{idx}"))
                .w_full()
                .min_w(0.0)
                .min_h(COLLAPSE_HEADER_HEIGHT)
                .py(COLLAPSE_HEADER_PADDING_Y)
                .center_y()
                .fill(bg_color)
                .role("button")
                .label(aria_label)
                .expanded(is_active)
                .focusable(!disabled)
                .keyboard_focus_only();

            header = match self.expand_icon_position {
                CollapseIconPosition::Left => header
                    .gap(COLLAPSE_ICON_GAP)
                    .child(arrow_wrap)
                    .child(title_wrap),
                CollapseIconPosition::Right => header
                    .pr(COLLAPSE_ICON_GAP)
                    .child(title_wrap)
                    .child(arrow_wrap),
            };

            if disabled {
                header = header
                    .aria_disabled(true)
                    .cursor(Cursor::NotAllowed);
            } else {
                let p_name = item_name.clone();
                let p_active = active_names.clone();
                let p_before = self.before_collapse.clone();
                let p_change = self.on_change.clone();
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_root = root_key.clone();
                let motion = theme.motion;

                let k_name = item_name;
                let k_active = active_names.clone();
                let k_before = self.before_collapse.clone();
                let k_change = self.on_change.clone();
                let k_store = store.clone();
                let k_scope = scope.clone();
                let k_root = root_key.clone();

                header = header
                    .cursor(Cursor::Pointer)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        toggle_collapse_item(
                            &p_name,
                            accordion,
                            is_controlled,
                            &p_active,
                            &p_before,
                            &p_change,
                            &p_store,
                            &p_scope,
                            &p_root,
                            motion,
                            s,
                            tx,
                        );
                    }))
                    .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        let activates = matches!(&ev.key, Key::Enter)
                            || matches!(&ev.key, Key::Text(t) if t == " ");
                        if !activates {
                            return false;
                        }
                        toggle_collapse_item(
                            &k_name,
                            accordion,
                            is_controlled,
                            &k_active,
                            &k_before,
                            &k_change,
                            &k_store,
                            &k_scope,
                            &k_root,
                            motion,
                            s,
                            tx,
                        );
                        true
                    }));
            }

            let mut body_col = col()
                .w_full()
                .min_w(0.0)
                .pb(COLLAPSE_CONTENT_PADDING_BOTTOM)
                .fill(bg_color);
            if let Some(content_slot) = item.content {
                let content_el = content_slot.render_text_with(cx, |s, _| {
                    text(s.to_owned())
                        .font(content_font)
                        .color(theme.text_color_primary)
                        .w_full()
                        .min_w(0.0)
                        .wrap()
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22))
                });
                body_col = body_col.child(content_el);
            }
            if !item.children.is_empty() {
                body_col = body_col.children(item.children);
            }

            let body = CollapseTransition::new(is_active, body_col)
                .key(format!("{root_key}/body/{idx}"))
                .build(cx)
                .role("region");

            let mut item_el = col()
                .key(format!("{root_key}/item/{idx}"))
                .w_full()
                .min_w(0.0)
                .child(header)
                .child(body);
            // Place a single 1px divider between consecutive items so collapsed headers
            // never double up with the root container's bottom border.
            if idx + 1 < total {
                item_el = item_el
                    .border_sides([0.0, 0.0, 1.0, 0.0], border_color)
                    .border_layout();
            }
            item_els.push(item_el);
        }

        col()
            .key(root_key)
            .w_full()
            .min_w(0.0)
            .border_sides([1.0, 0.0, 1.0, 0.0], border_color)
            .border_layout()
            .children(item_els)
    }
}

fn normalize_active(names: Vec<String>, accordion: bool) -> Vec<String> {
    let mut out = Vec::new();
    for name in names {
        if name.is_empty() || out.iter().any(|existing| existing == &name) {
            continue;
        }
        out.push(name);
        if accordion {
            break;
        }
    }
    out
}

fn compute_next_active(current: &[String], target: &str, accordion: bool) -> Vec<String> {
    if accordion {
        if current.first().map(String::as_str) == Some(target) {
            Vec::new()
        } else {
            vec![target.to_owned()]
        }
    } else {
        let mut next = current.to_vec();
        if let Some(pos) = next.iter().position(|n| n == target) {
            next.remove(pos);
        } else {
            next.push(target.to_owned());
        }
        next
    }
}

#[allow(clippy::too_many_arguments)]
fn toggle_collapse_item(
    item_name: &str,
    accordion: bool,
    is_controlled: bool,
    current_active: &[String],
    before_collapse: &Option<CollapseBeforeFn>,
    on_change: &Option<CollapseChangeFn>,
    store: &WidgetStore,
    scope: &str,
    store_key: &str,
    motion: bool,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if let Some(guard) = before_collapse
        && !guard(s.reborrow(), item_name, tx)
    {
        return;
    }
    let next = if is_controlled {
        compute_next_active(current_active, item_name, accordion)
    } else {
        let mut updated = Vec::new();
        store.update(scope, store_key, CollapseState::default, |st| {
            st.0 = compute_next_active(&st.0, item_name, accordion);
            updated = st.0.clone();
        });
        updated
    };
    if motion {
        tx.animated();
    }
    if let Some(cb) = on_change {
        cb(s, &next, tx);
    }
}

#[cfg(test)]
mod tests {
    use ep_primitives::app_root::ElApp;
    use ep_primitives::store::DEFAULT_GRACE_EPOCHS;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::{DensityProfile, ThemeConfig};

    use super::*;

    fn body_opacity<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> f32 {
        h.runtime()
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .map(|e| e.opacity)
            .expect("collapse body mounted")
    }

    fn four_items() -> Vec<CollapseItem> {
        vec![
            CollapseItem::new("Consistency")
                .name("1")
                .content("Consistent with real life."),
            CollapseItem::new("Feedback")
                .name("2")
                .content("Operation feedback."),
            CollapseItem::new("Efficiency")
                .name("3")
                .content("Simplify the process."),
            CollapseItem::new("Controllability")
                .name("4")
                .content("Decision making."),
        ]
    }

    #[test]
    fn uncontrolled_multi_panel_toggles_cleanly_at_zero_fps_idle() {
        #[derive(Default)]
        struct State {
            changes: Vec<Vec<String>>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Collapse::new()
                    .key("c-basic")
                    .default_active(["1"])
                    .items(four_items())
                    .on_change(|s: &mut State, names| s.changes.push(names.to_vec()))
                    .build(cx)
            },
            (480.0, 420.0),
        );
        h.assert_no_duplicate_keys();
        h.pump_until_idle(1.0 / 60.0, 8);
        assert_eq!(body_opacity(&h, "c-basic/body/0"), 1.0);
        assert_eq!(body_opacity(&h, "c-basic/body/1"), 0.0);

        // Opening item 2 keeps item 1 open in multi-panel mode.
        h.click_key("c-basic/header/1");
        h.assert_no_sticky_mouse_focus();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert_eq!(body_opacity(&h, "c-basic/body/0"), 1.0);
        assert_eq!(body_opacity(&h, "c-basic/body/1"), 1.0);
        assert_eq!(h.state().changes.last().unwrap(), &vec!["1", "2"]);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        // Clicking item 1 collapses only item 1.
        h.click_key("c-basic/header/0");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(body_opacity(&h, "c-basic/body/0"), 0.0);
        assert_eq!(body_opacity(&h, "c-basic/body/1"), 1.0);
        assert_eq!(h.state().changes.last().unwrap(), &vec!["2"]);
    }

    #[test]
    fn accordion_mode_keeps_at_most_one_panel_open_and_allows_closing_all() {
        let mut h = RuneTestHarness::new(
            Vec::<Vec<String>>::new(),
            |_, cx| {
                Collapse::new()
                    .key("c-acc")
                    .accordion(true)
                    .default_active(["1", "2"])
                    .items(four_items())
                    .on_change(|s: &mut Vec<Vec<String>>, names| s.push(names.to_vec()))
                    .build(cx)
            },
            (480.0, 420.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);
        assert_eq!(body_opacity(&h, "c-acc/body/0"), 1.0);
        assert_eq!(body_opacity(&h, "c-acc/body/1"), 0.0);

        h.click_key("c-acc/header/1");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(body_opacity(&h, "c-acc/body/0"), 0.0);
        assert_eq!(body_opacity(&h, "c-acc/body/1"), 1.0);
        assert_eq!(h.state().last().unwrap(), &vec!["2"]);

        h.click_key("c-acc/header/1");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(body_opacity(&h, "c-acc/body/1"), 0.0);
        assert!(h.state().last().unwrap().is_empty());
    }

    #[test]
    fn controlled_mode_respects_caller_truth_and_emits_proposed_names() {
        struct State {
            active: Vec<String>,
            proposed: Vec<Vec<String>>,
        }

        let mut h = RuneTestHarness::new(
            State {
                active: vec![String::from("1")],
                proposed: Vec::new(),
            },
            |s, cx| {
                Collapse::new()
                    .key("c-ctrl")
                    .active(s.active.clone())
                    .items(four_items())
                    .on_change(|st: &mut State, names| st.proposed.push(names.to_vec()))
                    .build(cx)
            },
            (480.0, 420.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);
        h.click_key("c-ctrl/header/1");
        h.pump_until_idle(1.0 / 60.0, 8);
        assert_eq!(h.state().proposed, vec![vec!["1", "2"]]);
        assert_eq!(body_opacity(&h, "c-ctrl/body/0"), 1.0);
        assert_eq!(body_opacity(&h, "c-ctrl/body/1"), 0.0);
    }

    #[test]
    fn before_collapse_veto_blocks_toggle_and_suppresses_on_change() {
        struct State {
            allow: bool,
            attempts: Vec<String>,
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            State {
                allow: false,
                attempts: Vec::new(),
                changes: 0,
            },
            |_, cx| {
                Collapse::new()
                    .key("c-guard")
                    .default_active_name("1")
                    .items(four_items())
                    .before_collapse(|s: &mut State, name| {
                        s.attempts.push(name.to_owned());
                        s.allow
                    })
                    .on_change(|s: &mut State, _| s.changes += 1)
                    .build(cx)
            },
            (480.0, 420.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);
        h.click_key("c-guard/header/1");
        h.pump_until_idle(1.0 / 60.0, 8);
        assert_eq!(h.state().attempts, vec!["2"]);
        assert_eq!(h.state().changes, 0);
        assert_eq!(body_opacity(&h, "c-guard/body/1"), 0.0);

        h.update_state(|s, _| s.allow = true);
        h.click_key("c-guard/header/1");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(h.state().attempts, vec!["2", "2"]);
        assert_eq!(h.state().changes, 1);
        assert_eq!(body_opacity(&h, "c-guard/body/1"), 1.0);
    }

    #[test]
    fn disabled_panel_ignored_while_keyboard_toggles_enabled_panel() {
        #[derive(Default)]
        struct State {
            changes: Vec<Vec<String>>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Collapse::new()
                    .key("c-kb")
                    .item(CollapseItem::new("First").name("1").content("Body 1"))
                    .item(
                        CollapseItem::new("Disabled")
                            .name("2")
                            .disabled(true)
                            .content("Body 2"),
                    )
                    .item(CollapseItem::new("Third").name("3").content("Body 3"))
                    .on_change(|s: &mut State, names| s.changes.push(names.to_vec()))
                    .build(cx)
            },
            (480.0, 360.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);

        h.click_key("c-kb/header/1");
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(h.state().changes.is_empty());
        assert_eq!(body_opacity(&h, "c-kb/body/1"), 0.0);

        // Focus first header and toggle via Enter then Space.
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(body_opacity(&h, "c-kb/body/0"), 1.0);
        assert_eq!(h.state().changes.last().unwrap(), &vec!["1"]);

        h.press_key(Key::Text(String::from(" ")));
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(body_opacity(&h, "c-kb/body/0"), 0.0);
        assert!(h.state().changes.last().unwrap().is_empty());
    }

    #[test]
    fn disclosure_motion_inside_el_app_animates_and_respects_reduced_motion() {
        let mut h = RuneTestHarness::with_config(
            false,
            |open, cx| {
                let panel = CollapseTransition::new(
                    *open,
                    el().w(300.0).h(80.0).child(text("Animated panel")),
                )
                .key("ct-box")
                .build(cx);
                ElApp::new(col().w_full().child(panel)).build(cx)
            },
            (400.0, 200.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.set_motion(true);
        h.pump_until_idle(1.0 / 60.0, 4);
        assert!(h.presented("ct-box").expect("closed").0[3] <= 0.5);

        h.update_state(|open, tx| {
            *open = true;
            tx.animated();
        });
        h.runtime_mut().frame(0.016);
        h.runtime_mut().frame(0.04);
        let mid_h = h.presented("ct-box").expect("mid").0[3];
        assert!(mid_h > 4.0 && mid_h < 78.0, "expected animated mid height, got {mid_h}");
        h.pump_until_idle(1.0 / 60.0, 30);
        let end_h = h.presented("ct-box").expect("settled").0[3];
        assert!((end_h - 80.0).abs() <= 1.0, "expected settled height 80, got {end_h}");
        assert!(!h.animating());

        // Reduced motion snaps in a single frame.
        let mut h_off = RuneTestHarness::with_config(
            false,
            |open, cx| {
                let panel = CollapseTransition::new(
                    *open,
                    el().w(300.0).h(80.0).child(text("Static panel")),
                )
                .key("ct-box-off")
                .build(cx);
                ElApp::new(col().w_full().child(panel)).build(cx)
            },
            (400.0, 200.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h_off.set_motion(false);
        h_off.pump_until_idle(1.0 / 60.0, 2);
        h_off.update_state(|open, tx| {
            *open = true;
            tx.animated();
        });
        let still_anim = h_off.runtime_mut().frame(0.016);
        assert!(!still_anim);
        let snap_h = h_off.presented("ct-box-off").expect("snapped").0[3];
        assert!((snap_h - 80.0).abs() <= 0.5, "expected snapped height 80, got {snap_h}");
    }

    #[test]
    fn eight_way_matrix_and_custom_slots_render_cleanly_at_zero_fps_idle() {
        for dark in [false, true] {
            for density in [DensityProfile::Standard, DensityProfile::IdeDense] {
                for loc in [ElLocale::en_us(), ElLocale::zh_cn()] {
                    let cfg = ThemeConfig {
                        dark,
                        density: Some(density),
                        ..ThemeConfig::default()
                    };
                    let mut h = RuneTestHarness::with_config(
                        (),
                        |_, cx| {
                            Collapse::new()
                                .key("c-matrix")
                                .expand_icon_position(CollapseIconPosition::Left)
                                .default_active_name("1")
                                .item(
                                    CollapseItem::empty()
                                        .name("1")
                                        .title_slot(|active, c| {
                                            text(if active { "Active" } else { "Idle" })
                                                .color(c.theme().primary.base)
                                        })
                                        .icon_slot(|active, c| {
                                            text(if active { "-" } else { "+" })
                                                .color(c.theme().text_color_secondary)
                                        })
                                        .content("Matrix panel body"),
                                )
                                .item(CollapseItem::new("Second").name("2").content("Second body"))
                                .build(cx)
                        },
                        (480.0, 320.0),
                        cfg,
                        loc,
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
    fn store_gc_reclaims_unmounted_collapse_state() {
        let mut h = RuneTestHarness::new(
            true,
            |mounted, cx| {
                if *mounted {
                    Collapse::new()
                        .key("c-gc")
                        .default_active(["1"])
                        .items(four_items())
                        .build(cx)
                } else {
                    el().key("empty")
                }
            },
            (400.0, 300.0),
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
}
