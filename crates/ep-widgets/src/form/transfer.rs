//! Element Plus `2.14.10` `Transfer` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/transfer/`,
//! `.ref/element-plus/packages/theme-chalk/src/transfer.scss`, and
//! `.ref/element-plus/docs/examples/transfer/*.vue`.
//!
//! Reuses canonical primitives (`CheckIndicator`, `FieldChrome`, `FieldClearButton`,
//! `OverlayScrollbar`, `PartModifiers`, `Slot`) and `crate::basic::button::Button`.
//! Keeps all uncontrolled state isolated inside `cx.store()` (`WidgetStore`) with zero
//! `thread_local!` caches and strict `0 FPS` idle behavior.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rune::{
    Align, Cursor, El, Key, KeyEvent, KeyHandler, ScrollPos, ScrollSpec, StateAccess, TextEdit,
    TextStyle, Tx, TxHandler, col, el, row, text, text_input,
};

use crate::basic::button::{Button, ButtonType};
use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_LEFT, ARROW_RIGHT, SEARCH};
use ep_primitives::icons::ElIcon;
use ep_primitives::ime::write_slot_text;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, FieldChrome, FieldClearButton,
    OverlayScrollBarInsets, OverlayScrollBarStyle, PartModifiers, ScrollBarConfig,
    ScrollBarVisibility, Slot, build_overlay_scrollbar_track,
    get_or_init_overlay_scrollbar_handles,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::locale::TransferLocale;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Variant};

/// Default panel width in logical points (`$transfer-panel-width`).
pub const DEFAULT_PANEL_WIDTH: f32 = 200.0;
/// Default panel body height in logical points (`$transfer-panel-body-height`).
pub const DEFAULT_PANEL_BODY_HEIGHT: f32 = 278.0;
/// Default panel header height in logical points (`$transfer-panel-header-height`).
pub const TRANSFER_HEADER_HEIGHT: f32 = 40.0;
/// Default panel footer height in logical points (`$transfer-panel-footer-height`).
pub const TRANSFER_FOOTER_HEIGHT: f32 = 40.0;
/// Default item row height in logical points (`$transfer-item-height`).
pub const DEFAULT_ITEM_SIZE: f32 = 30.0;
/// Default filter box height in logical points (`$transfer-filter-height`).
pub const DEFAULT_FILTER_HEIGHT: f32 = 32.0;
/// Vertical padding around the filter box in logical points (`transfer.scss`).
const FILTER_PAD: f32 = 15.0;
/// Overscan rows above and below the visible virtual-scroll window.
const VIRTUAL_OVERSCAN: usize = 6;

/// Canonical identifier type for items in [`Transfer`].
pub type TransferKey = String;

/// Direction emitted by [`Transfer`] change callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferDirection {
    Left,
    Right,
}

/// Ordering strategy for items in the target (right) list (`TransferProps['targetOrder']`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransferTargetOrder {
    /// Keep target items in the same relative order as `data`.
    #[default]
    Original,
    /// Append newly transferred items to the bottom of the target list.
    Push,
    /// Prepend newly transferred items to the top of the target list.
    Unshift,
}

/// Custom panel header count format strings (`TransferFormat`).
///
/// Mirrors Element Plus `format: { noChecked, hasChecked }`, accepting both `${total}`/`${checked}`
/// and `{total}`/`{checked}` placeholders. When either field is `None` or empty, falls back to
/// `"{checked}/{total}"` matching `.ref/element-plus/packages/components/transfer/src/composables/use-check.ts`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TransferFormat {
    pub no_checked: Option<String>,
    pub has_checked: Option<String>,
}

impl TransferFormat {
    /// Creates a custom header count format from `no_checked` and `has_checked` templates.
    pub fn new(no_checked: impl Into<String>, has_checked: impl Into<String>) -> Self {
        Self {
            no_checked: Some(no_checked.into()),
            has_checked: Some(has_checked.into()),
        }
    }

    /// Creates a format matching the active [`TransferLocale`] count templates.
    pub fn from_locale(loc: &TransferLocale) -> Self {
        Self {
            no_checked: Some(loc.no_checked_format.clone()),
            has_checked: Some(loc.has_checked_format.clone()),
        }
    }

    /// Formats a panel header count given `(checked, total)`.
    pub fn format(&self, checked: usize, total: usize) -> String {
        let (Some(no_checked), Some(has_checked)) = (&self.no_checked, &self.has_checked) else {
            return format!("{checked}/{total}");
        };
        if no_checked.is_empty() || has_checked.is_empty() {
            return format!("{checked}/{total}");
        }
        let template = if checked > 0 { has_checked } else { no_checked };
        template
            .replace("${checked}", &checked.to_string())
            .replace("${total}", &total.to_string())
            .replace("{checked}", &checked.to_string())
            .replace("{total}", &total.to_string())
    }
}

/// Data item rendered in a [`Transfer`] source or target panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferItem {
    pub key: TransferKey,
    pub label: String,
    pub disabled: bool,
    /// Optional auxiliary search metadata (e.g. state abbreviation in `filterable.vue`).
    pub meta: Option<String>,
}

impl TransferItem {
    /// Creates an enabled [`TransferItem`] with `key` and display `label`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
            meta: None,
        }
    }

    /// Marks whether this item cannot be checked or transferred.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches optional auxiliary search metadata (read by custom `filter_method` closures).
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// Semantic sub-parts of [`Transfer`] customizable via [`PartModifiers<TransferPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransferPart {
    Root,
    LeftPanel,
    RightPanel,
    Buttons,
    Header,
    Body,
    Footer,
    Item,
}

type FilterMethod = Rc<dyn Fn(&str, &TransferItem) -> bool>;
type ContentRenderer = Rc<dyn Fn(&TransferItem, &UiCtx) -> El>;
type ChangeHandlerFn = Rc<dyn Fn(StateAccess<'_>, &[String], TransferDirection, &[String], &mut Tx)>;
type CheckChangeHandlerFn = Rc<dyn Fn(StateAccess<'_>, &[String], &[String], &mut Tx)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TransferValueState {
    value: Vec<String>,
    initialized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct TransferPanelState {
    checked: Vec<String>,
    query: String,
    scroll_window_start: usize,
    initialized: bool,
    last_default_checked: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelSide {
    Left,
    Right,
}

/// Splits `data` into `(source_data, target_data)` following Element Plus `use-computed-data.ts`.
fn split_data(
    data: &[TransferItem],
    model_value: &[String],
    target_order: TransferTargetOrder,
) -> (Vec<TransferItem>, Vec<TransferItem>) {
    let selected: HashSet<&str> = model_value.iter().map(String::as_str).collect();
    let source = data
        .iter()
        .filter(|item| !selected.contains(item.key.as_str()))
        .cloned()
        .collect();

    let target = match target_order {
        TransferTargetOrder::Original => data
            .iter()
            .filter(|item| selected.contains(item.key.as_str()))
            .cloned()
            .collect(),
        TransferTargetOrder::Push | TransferTargetOrder::Unshift => {
            let map: HashMap<&str, &TransferItem> =
                data.iter().map(|it| (it.key.as_str(), it)).collect();
            model_value
                .iter()
                .filter_map(|k| map.get(k.as_str()).copied().cloned())
                .collect()
        }
    };
    (source, target)
}

/// Moves `right_checked` keys back to the source list, returning `(next_value, moved_keys)`.
fn compute_move_to_left(current_value: &[String], right_checked: &[String]) -> (Vec<String>, Vec<String>) {
    let checked_set: HashSet<&str> = right_checked.iter().map(String::as_str).collect();
    let mut next = Vec::with_capacity(current_value.len());
    let mut moved = Vec::new();
    for key in current_value {
        if checked_set.contains(key.as_str()) {
            moved.push(key.clone());
        } else {
            next.push(key.clone());
        }
    }
    (next, moved)
}

/// Moves `left_checked` keys into the target list according to `target_order`.
fn compute_move_to_right(
    data: &[TransferItem],
    current_value: &[String],
    left_checked: &[String],
    target_order: TransferTargetOrder,
) -> (Vec<String>, Vec<String>) {
    let current_set: HashSet<&str> = current_value.iter().map(String::as_str).collect();
    let checked_set: HashSet<&str> = left_checked.iter().map(String::as_str).collect();
    let items_to_move: Vec<String> = data
        .iter()
        .filter(|it| !it.disabled && checked_set.contains(it.key.as_str()) && !current_set.contains(it.key.as_str()))
        .map(|it| it.key.clone())
        .collect();

    if items_to_move.is_empty() {
        return (current_value.to_vec(), Vec::new());
    }

    let next = match target_order {
        TransferTargetOrder::Unshift => {
            let mut v = items_to_move.clone();
            v.extend(current_value.iter().cloned());
            v
        }
        TransferTargetOrder::Push => {
            let mut v = current_value.to_vec();
            v.extend(items_to_move.iter().cloned());
            v
        }
        TransferTargetOrder::Original => {
            let mut union: HashSet<&str> = current_set;
            for k in &items_to_move {
                union.insert(k.as_str());
            }
            data.iter()
                .filter(|it| union.contains(it.key.as_str()))
                .map(|it| it.key.clone())
                .collect()
        }
    };
    (next, items_to_move)
}

fn default_filter_match(query: &str, item: &TransferItem) -> bool {
    if query.is_empty() {
        return true;
    }
    let needle = query.to_lowercase();
    let haystack = if item.label.is_empty() {
        item.key.as_str()
    } else {
        item.label.as_str()
    };
    haystack.to_lowercase().contains(&needle)
}

fn filter_items<'a>(
    items: &'a [TransferItem],
    query: &str,
    filter_method: Option<&FilterMethod>,
) -> Vec<&'a TransferItem> {
    if query.is_empty() && filter_method.is_none() {
        return items.iter().collect();
    }
    items
        .iter()
        .filter(|item| match filter_method {
            Some(f) => f(query, item),
            None => default_filter_match(query, item),
        })
        .collect()
}

fn symmetric_diff(prev: &[String], next: &[String]) -> Vec<String> {
    let prev_set: HashSet<&str> = prev.iter().map(String::as_str).collect();
    let next_set: HashSet<&str> = next.iter().map(String::as_str).collect();
    let mut moved = Vec::new();
    for k in next {
        if !prev_set.contains(k.as_str()) {
            moved.push(k.clone());
        }
    }
    for k in prev {
        if !next_set.contains(k.as_str()) {
            moved.push(k.clone());
        }
    }
    moved
}

/// Element Plus `2.14.10` dual-panel `Transfer` widget.
///
/// Builds two synchronized scrollable checklist panels separated by primary transfer arrow buttons.
/// Controlled (`value`) and uncontrolled (`WidgetStore`) modes share identical move and check-all
/// semantics, including `TransferTargetOrder::{Original, Push, Unshift}`, `filterable`, custom
/// `filter_method`, `format`, `render_content`, empty/footer slots, and optional virtual scrolling.
pub struct Transfer {
    key: String,
    data: Vec<TransferItem>,
    value: Option<Vec<String>>,
    default_value: Vec<String>,
    titles: Option<(String, String)>,
    button_texts: Option<(String, String)>,
    filterable: bool,
    filter_placeholder: Option<String>,
    filter_method: Option<FilterMethod>,
    left_default_checked: Vec<String>,
    right_default_checked: Vec<String>,
    format: Option<TransferFormat>,
    no_data: Option<String>,
    no_match: Option<String>,
    target_order: TransferTargetOrder,
    virtual_scroll: bool,
    item_size: f32,
    panel_width: f32,
    panel_body_height: f32,
    render_content: Option<ContentRenderer>,
    left_empty: Option<Slot>,
    right_empty: Option<Slot>,
    left_footer: Option<Slot>,
    right_footer: Option<Slot>,
    change_handlers: Vec<ChangeHandlerFn>,
    left_check_handlers: Vec<CheckChangeHandlerFn>,
    right_check_handlers: Vec<CheckChangeHandlerFn>,
    parts: PartModifiers<TransferPart>,
}

impl Transfer {
    /// Creates a new [`Transfer`] keyed at `key` displaying `data`.
    pub fn new(key: impl Into<String>, data: Vec<TransferItem>) -> Self {
        Self {
            key: key.into(),
            data,
            value: None,
            default_value: Vec::new(),
            titles: None,
            button_texts: None,
            filterable: false,
            filter_placeholder: None,
            filter_method: None,
            left_default_checked: Vec::new(),
            right_default_checked: Vec::new(),
            format: None,
            no_data: None,
            no_match: None,
            target_order: TransferTargetOrder::Original,
            virtual_scroll: false,
            item_size: DEFAULT_ITEM_SIZE,
            panel_width: DEFAULT_PANEL_WIDTH,
            panel_body_height: DEFAULT_PANEL_BODY_HEIGHT,
            render_content: None,
            left_empty: None,
            right_empty: None,
            left_footer: None,
            right_footer: None,
            change_handlers: Vec::new(),
            left_check_handlers: Vec::new(),
            right_check_handlers: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the controlled list of item keys displayed in the target (right) panel.
    pub fn value(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.value = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Sets the initial target item keys when running in uncontrolled `WidgetStore` mode.
    pub fn default_value(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.default_value = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Overrides the left and right panel titles (lazily defaults to `cx.locale().transfer.titles`).
    pub fn titles(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.titles = Some((left.into(), right.into()));
        self
    }

    /// Sets optional text labels rendered beside the transfer arrow buttons.
    pub fn button_texts(mut self, left: impl Into<String>, right: impl Into<String>) -> Self {
        self.button_texts = Some((left.into(), right.into()));
        self
    }

    /// Enables or disables search filtering inputs inside both panels.
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Overrides the filter input placeholder (lazily defaults to `cx.locale().transfer.filter_placeholder`).
    pub fn filter_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.filter_placeholder = Some(placeholder.into());
        self
    }

    /// Installs a custom filter predicate `(query, item) -> bool`.
    pub fn filter_method(mut self, f: impl Fn(&str, &TransferItem) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(f));
        self
    }

    /// Sets initially checked item keys for the left (source) panel.
    pub fn left_default_checked(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.left_default_checked = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Sets initially checked item keys for the right (target) panel.
    pub fn right_default_checked(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.right_default_checked = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Customizes header count formatting (`noChecked` / `hasChecked`).
    pub fn format(mut self, format: TransferFormat) -> Self {
        self.format = Some(format);
        self
    }

    /// Overrides the empty-list fallback copy (lazily defaults to `cx.locale().transfer.no_data`).
    pub fn no_data(mut self, copy: impl Into<String>) -> Self {
        self.no_data = Some(copy.into());
        self
    }

    /// Overrides the no-search-match fallback copy (lazily defaults to `cx.locale().transfer.no_match`).
    pub fn no_match(mut self, copy: impl Into<String>) -> Self {
        self.no_match = Some(copy.into());
        self
    }

    /// Sets the target-list ordering strategy (`Original`, `Push`, `Unshift`).
    pub fn target_order(mut self, order: TransferTargetOrder) -> Self {
        self.target_order = order;
        self
    }

    /// Enables virtual-windowed row rendering for large data sets (e.g. 2,000+ rows).
    pub fn virtual_scroll(mut self, enabled: bool) -> Self {
        self.virtual_scroll = enabled;
        self
    }

    /// Sets row height in logical points (default `30.0`, `$transfer-item-height`).
    pub fn item_size(mut self, item_size: f32) -> Self {
        self.item_size = item_size.max(16.0);
        self
    }

    /// Overrides each panel's width in logical points (default `200.0`).
    pub fn panel_width(mut self, width: f32) -> Self {
        self.panel_width = width.max(120.0);
        self
    }

    /// Overrides each panel body's height in logical points (default `278.0`).
    pub fn panel_body_height(mut self, height: f32) -> Self {
        self.panel_body_height = height.max(80.0);
        self
    }

    /// Supplies a custom renderer for each item label inside both panels.
    pub fn render_content(mut self, f: impl Fn(&TransferItem, &UiCtx) -> El + 'static) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Supplies custom empty-state content for the left panel.
    pub fn left_empty(mut self, slot: impl Into<Slot>) -> Self {
        self.left_empty = Some(slot.into());
        self
    }

    /// Supplies custom empty-state content for the right panel.
    pub fn right_empty(mut self, slot: impl Into<Slot>) -> Self {
        self.right_empty = Some(slot.into());
        self
    }

    /// Supplies custom footer content for the left panel (`left-footer`).
    pub fn left_footer(mut self, slot: impl Into<Slot>) -> Self {
        self.left_footer = Some(slot.into());
        self
    }

    /// Supplies custom footer content for the right panel (`right-footer`).
    pub fn right_footer(mut self, slot: impl Into<Slot>) -> Self {
        self.right_footer = Some(slot.into());
        self
    }

    /// Registers a typed callback fired when items transfer between panels.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], TransferDirection, &[String]) + 'static,
    ) -> Self {
        self.change_handlers.push(Rc::new(
            move |sa: StateAccess<'_>, val, dir, moved, _tx| {
                if let Some(st) = sa.cast::<S>() {
                    f(st, val, dir, moved);
                }
            },
        ));
        self
    }

    /// Registers a state-erased callback fired when items transfer between panels.
    pub fn on_change_any(
        mut self,
        f: impl Fn(&[String], TransferDirection, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.change_handlers.push(Rc::new(
            move |_sa: StateAccess<'_>, val, dir, moved, tx| {
                f(val, dir, moved, tx);
            },
        ));
        self
    }

    /// Registers a typed callback fired when left-panel checked keys change.
    pub fn on_left_check_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &[String]) + 'static,
    ) -> Self {
        self.left_check_handlers
            .push(Rc::new(move |sa: StateAccess<'_>, checked, moved, _tx| {
                if let Some(st) = sa.cast::<S>() {
                    f(st, checked, moved);
                }
            }));
        self
    }

    /// Registers a state-erased callback fired when left-panel checked keys change.
    pub fn on_left_check_change_any(
        mut self,
        f: impl Fn(&[String], &[String], &mut Tx) + 'static,
    ) -> Self {
        self.left_check_handlers
            .push(Rc::new(move |_sa: StateAccess<'_>, checked, moved, tx| {
                f(checked, moved, tx);
            }));
        self
    }

    /// Registers a typed callback fired when right-panel checked keys change.
    pub fn on_right_check_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &[String]) + 'static,
    ) -> Self {
        self.right_check_handlers
            .push(Rc::new(move |sa: StateAccess<'_>, checked, moved, _tx| {
                if let Some(st) = sa.cast::<S>() {
                    f(st, checked, moved);
                }
            }));
        self
    }

    /// Registers a state-erased callback fired when right-panel checked keys change.
    pub fn on_right_check_change_any(
        mut self,
        f: impl Fn(&[String], &[String], &mut Tx) + 'static,
    ) -> Self {
        self.right_check_handlers
            .push(Rc::new(move |_sa: StateAccess<'_>, checked, moved, tx| {
                f(checked, moved, tx);
            }));
        self
    }

    /// Attaches a [`PartModifiers<TransferPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<TransferPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`TransferPart`].
    pub fn map_part(
        mut self,
        part: TransferPart,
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

    /// Builds the `Transfer` element tree from `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let loc = &cx.locale().transfer;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let (left_title, right_title) = self
            .titles
            .clone()
            .unwrap_or_else(|| (loc.titles[0].clone(), loc.titles[1].clone()));
        let filter_placeholder = self
            .filter_placeholder
            .clone()
            .unwrap_or_else(|| loc.filter_placeholder.clone());
        let no_data = self.no_data.clone().unwrap_or_else(|| loc.no_data.clone());
        let no_match = self.no_match.clone().unwrap_or_else(|| loc.no_match.clone());
        let format = self.format.clone().unwrap_or_default();

        let is_controlled = self.value.is_some();
        let current_value = match &self.value {
            Some(v) => v.clone(),
            None => {
                let st = store.get_or_insert_with::<TransferValueState>(&scope, &self.key, || {
                    TransferValueState {
                        value: self.default_value.clone(),
                        initialized: true,
                    }
                });
                st.value
            }
        };

        let (source_data, target_data) = split_data(&self.data, &current_value, self.target_order);

        let left_key = format!("{}/left", self.key);
        let right_key = format!("{}/right", self.key);
        let left_filter_key = format!("{left_key}/filter");
        let right_filter_key = format!("{right_key}/filter");

        let left_state = resolve_panel_state(
            &store,
            &scope,
            &left_key,
            &source_data,
            &self.left_default_checked,
        );
        let right_state = resolve_panel_state(
            &store,
            &scope,
            &right_key,
            &target_data,
            &self.right_default_checked,
        );

        let (left_query, left_pooled_edit) =
            resolve_filter_query(cx, &left_filter_key, &left_state.query, self.filterable);
        let (right_query, right_pooled_edit) =
            resolve_filter_query(cx, &right_filter_key, &right_state.query, self.filterable);

        let left_filtered = filter_items(&source_data, &left_query, self.filter_method.as_ref());
        let right_filtered = filter_items(&target_data, &right_query, self.filter_method.as_ref());

        let left_checked_valid = prune_checked_to_data(&left_state.checked, &source_data);
        let right_checked_valid = prune_checked_to_data(&right_state.checked, &target_data);

        let left_panel = build_panel(
            PanelBuildArgs {
                root_key: &self.key,
                panel_key: &left_key,
                filter_key: &left_filter_key,
                side: PanelSide::Left,
                title: &left_title,
                filterable: self.filterable,
                filter_placeholder: &filter_placeholder,
                no_data: &no_data,
                no_match: &no_match,
                format: &format,
                data: &source_data,
                filtered: &left_filtered,
                checked: &left_checked_valid,
                query: &left_query,
                pooled_edit: left_pooled_edit,
                scroll_window_start: if left_query != left_state.query {
                    0
                } else {
                    left_state.scroll_window_start
                },
                virtual_scroll: self.virtual_scroll,
                item_size: self.item_size,
                panel_width: self.panel_width,
                panel_body_height: self.panel_body_height,
                render_content: self.render_content.as_ref(),
                empty_slot: self.left_empty.as_ref(),
                footer_slot: self.left_footer.as_ref(),
                check_handlers: &self.left_check_handlers,
                parts: &self.parts,
            },
            cx,
        );

        let right_panel = build_panel(
            PanelBuildArgs {
                root_key: &self.key,
                panel_key: &right_key,
                filter_key: &right_filter_key,
                side: PanelSide::Right,
                title: &right_title,
                filterable: self.filterable,
                filter_placeholder: &filter_placeholder,
                no_data: &no_data,
                no_match: &no_match,
                format: &format,
                data: &target_data,
                filtered: &right_filtered,
                checked: &right_checked_valid,
                query: &right_query,
                pooled_edit: right_pooled_edit,
                scroll_window_start: if right_query != right_state.query {
                    0
                } else {
                    right_state.scroll_window_start
                },
                virtual_scroll: self.virtual_scroll,
                item_size: self.item_size,
                panel_width: self.panel_width,
                panel_body_height: self.panel_body_height,
                render_content: self.render_content.as_ref(),
                empty_slot: self.right_empty.as_ref(),
                footer_slot: self.right_footer.as_ref(),
                check_handlers: &self.right_check_handlers,
                parts: &self.parts,
            },
            cx,
        );

        let compact_layout = theme.screens().width < (self.panel_width * 2.0 + 180.0);
        let buttons = build_transfer_buttons(
            &self.key,
            &self.data,
            &current_value,
            &left_checked_valid,
            &right_checked_valid,
            self.button_texts.as_ref(),
            self.target_order,
            is_controlled,
            compact_layout,
            &self.change_handlers,
            cx,
        );
        let buttons = self.parts.apply_part(TransferPart::Buttons, buttons, theme);

        let root = row()
            .key(self.key)
            .w_fit()
            .min_w(0.0)
            .flex_wrap()
            .center_y()
            .gap(if compact_layout { 12.0 } else { 0.0 })
            .child(left_panel)
            .child(buttons)
            .child(right_panel);

        self.parts.apply_root(root, theme)
    }
}

fn resolve_panel_state(
    store: &WidgetStore,
    scope: &str,
    panel_key: &str,
    data: &[TransferItem],
    default_checked: &[String],
) -> TransferPanelState {
    let checkable_set: HashSet<&str> = data
        .iter()
        .filter(|it| !it.disabled)
        .map(|it| it.key.as_str())
        .collect();

    let existing = store.get::<TransferPanelState>(scope, panel_key);
    match existing {
        None => {
            let seeded: Vec<String> = default_checked
                .iter()
                .filter(|k| checkable_set.contains(k.as_str()))
                .cloned()
                .collect();
            let st = TransferPanelState {
                checked: seeded,
                query: String::new(),
                scroll_window_start: 0,
                initialized: true,
                last_default_checked: default_checked.to_vec(),
            };
            store.set_silent(scope, panel_key, st.clone());
            st
        }
        Some(mut st) => {
            let defaults_changed = !st.initialized || st.last_default_checked != default_checked;
            if defaults_changed {
                let seeded: Vec<String> = default_checked
                    .iter()
                    .filter(|k| checkable_set.contains(k.as_str()))
                    .cloned()
                    .collect();
                st.checked = seeded;
                st.initialized = true;
                st.last_default_checked = default_checked.to_vec();
                store.set_silent(scope, panel_key, st.clone());
            } else {
                let pruned = prune_checked_to_data(&st.checked, data);
                if pruned.len() != st.checked.len() {
                    st.checked = pruned;
                    store.set_silent(scope, panel_key, st.clone());
                }
            }
            st
        }
    }
}

fn prune_checked_to_data(checked: &[String], data: &[TransferItem]) -> Vec<String> {
    let valid: HashSet<&str> = data
        .iter()
        .filter(|it| !it.disabled)
        .map(|it| it.key.as_str())
        .collect();
    checked
        .iter()
        .filter(|k| valid.contains(k.as_str()))
        .cloned()
        .collect()
}

fn resolve_filter_query(
    cx: &UiCtx,
    filter_key: &str,
    store_query: &str,
    filterable: bool,
) -> (String, Option<TextEdit>) {
    if !filterable || !cx.has_text_edit_pool() {
        return (store_query.to_owned(), None);
    }
    let seed = TextEdit::new(store_query);
    let pooled = cx.resolve_pooled_text_edit(filter_key, &seed);
    let q = pooled.text.clone();
    (q, Some(pooled))
}

#[allow(clippy::too_many_arguments)]
fn build_transfer_buttons(
    root_key: &str,
    data: &[TransferItem],
    current_value: &[String],
    left_checked: &[String],
    right_checked: &[String],
    button_texts: Option<&(String, String)>,
    target_order: TransferTargetOrder,
    is_controlled: bool,
    compact_layout: bool,
    change_handlers: &[ChangeHandlerFn],
    cx: &UiCtx,
) -> El {
    let _ = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let left_panel_key = format!("{root_key}/left");
    let right_panel_key = format!("{root_key}/right");

    let (left_text, right_text) = match button_texts {
        Some((l, r)) => (
            (!l.is_empty()).then_some(l.as_str()),
            (!r.is_empty()).then_some(r.as_str()),
        ),
        None => (None, None),
    };

    let move_left_disabled = right_checked.is_empty();
    let move_right_disabled = left_checked.is_empty();

    let left_btn = {
        let mut b = match left_text {
            Some(lbl) => Button::new(lbl).icon(&ARROW_LEFT),
            None => Button::icon_only(&ARROW_LEFT),
        }
        .key(format!("{root_key}/btn-left"))
        .button_type(ButtonType::Primary)
        .disabled(move_left_disabled);

        if !move_left_disabled {
            let st_l = store.clone();
            let sc_l = scope.clone();
            let rk_l = root_key.to_owned();
            let rpk_l = right_panel_key.clone();
            let cur_l = current_value.to_vec();
            let chk_l = right_checked.to_vec();
            let handlers_l = change_handlers.to_vec();
            b = b.on_press_handler(TxHandler::from_erased(move |mut sa, tx| {
                let (next_val, moved) = compute_move_to_left(&cur_l, &chk_l);
                if moved.is_empty() {
                    return;
                }
                if !is_controlled {
                    st_l.set(
                        &sc_l,
                        &rk_l,
                        TransferValueState {
                            value: next_val.clone(),
                            initialized: true,
                        },
                    );
                }
                let moved_set: HashSet<&str> = moved.iter().map(String::as_str).collect();
                st_l.update::<TransferPanelState>(
                    &sc_l,
                    &rpk_l,
                    TransferPanelState::default,
                    |ps| {
                        ps.checked.retain(|k| !moved_set.contains(k.as_str()));
                    },
                );
                for h in &handlers_l {
                    h(sa.reborrow(), &next_val, TransferDirection::Left, &moved, tx);
                }
            }));
        }
        let built = b.build(cx);
        if left_text.is_none() { built.w(46.0) } else { built }
    };

    let right_btn = {
        let mut b = match right_text {
            Some(lbl) => Button::new(lbl).icon(&ARROW_RIGHT).icon_right(true),
            None => Button::icon_only(&ARROW_RIGHT),
        }
        .key(format!("{root_key}/btn-right"))
        .button_type(ButtonType::Primary)
        .disabled(move_right_disabled);

        if !move_right_disabled {
            let st_r = store;
            let sc_r = scope;
            let rk_r = root_key.to_owned();
            let lpk_r = left_panel_key;
            let data_r = data.to_vec();
            let cur_r = current_value.to_vec();
            let chk_r = left_checked.to_vec();
            let handlers_r = change_handlers.to_vec();
            b = b.on_press_handler(TxHandler::from_erased(move |mut sa, tx| {
                let (next_val, moved) = compute_move_to_right(&data_r, &cur_r, &chk_r, target_order);
                if moved.is_empty() {
                    return;
                }
                if !is_controlled {
                    st_r.set(
                        &sc_r,
                        &rk_r,
                        TransferValueState {
                            value: next_val.clone(),
                            initialized: true,
                        },
                    );
                }
                let moved_set: HashSet<&str> = moved.iter().map(String::as_str).collect();
                st_r.update::<TransferPanelState>(
                    &sc_r,
                    &lpk_r,
                    TransferPanelState::default,
                    |ps| {
                        ps.checked.retain(|k| !moved_set.contains(k.as_str()));
                    },
                );
                for h in &handlers_r {
                    h(sa.reborrow(), &next_val, TransferDirection::Right, &moved, tx);
                }
            }));
        }
        let built = b.build(cx);
        if right_text.is_none() { built.w(46.0) } else { built }
    };

    let pad_x = if compact_layout { 8.0 } else { 30.0 };
    row()
        .key(format!("{root_key}/buttons"))
        .shrink_by(0.0)
        .px(pad_x)
        .gap(10.0)
        .center_y()
        .child(left_btn)
        .child(right_btn)
}

struct PanelBuildArgs<'a> {
    root_key: &'a str,
    panel_key: &'a str,
    filter_key: &'a str,
    side: PanelSide,
    title: &'a str,
    filterable: bool,
    filter_placeholder: &'a str,
    no_data: &'a str,
    no_match: &'a str,
    format: &'a TransferFormat,
    data: &'a [TransferItem],
    filtered: &'a [&'a TransferItem],
    checked: &'a [String],
    query: &'a str,
    pooled_edit: Option<TextEdit>,
    scroll_window_start: usize,
    virtual_scroll: bool,
    item_size: f32,
    panel_width: f32,
    panel_body_height: f32,
    render_content: Option<&'a ContentRenderer>,
    empty_slot: Option<&'a Slot>,
    footer_slot: Option<&'a Slot>,
    check_handlers: &'a [CheckChangeHandlerFn],
    parts: &'a PartModifiers<TransferPart>,
}

fn build_panel(args: PanelBuildArgs<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let radius = theme.border_radius_base;
    let border_color = theme.border_color_lighter;
    let has_footer = args.footer_slot.is_some();

    let header = build_panel_header(&args, cx);
    let header = args.parts.apply_part(TransferPart::Header, header, theme);

    let body = build_panel_body(&args, has_footer, cx);
    let body = args.parts.apply_part(TransferPart::Body, body, theme);

    let mut panel = col()
        .key(args.panel_key.to_owned())
        .w(args.panel_width)
        .shrink_by(0.0)
        .min_w(0.0)
        .clip_x()
        .fill(theme.bg_color_overlay)
        .child(header)
        .child(body);

    if let Some(footer_slot) = args.footer_slot {
        let footer_content = match footer_slot {
            Slot::Text(s) => el().px(12.0).child(
                text(s.clone())
                    .font(theme.font_sm())
                    .color(theme.text_color_regular),
            ),
            Slot::Custom { render, .. } => render(cx),
        };
        let footer = row()
            .key(format!("{}/footer", args.panel_key))
            .w_full()
            .h(TRANSFER_FOOTER_HEIGHT)
            .center_y()
            .fill(theme.bg_color_overlay)
            .border_sides([1.0, 1.0, 1.0, 1.0], border_color)
            .corners([0.0, 0.0, radius, radius])
            .child(footer_content);
        panel = panel.child(args.parts.apply_part(TransferPart::Footer, footer, theme));
    }

    let part = match args.side {
        PanelSide::Left => TransferPart::LeftPanel,
        PanelSide::Right => TransferPart::RightPanel,
    };
    let _ = args.root_key;
    args.parts.apply_part(part, panel, theme)
}

fn build_panel_header(args: &PanelBuildArgs<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let radius = theme.border_radius_base;
    let border_color = theme.border_color_lighter;

    let checkable_keys: Vec<String> = args
        .filtered
        .iter()
        .filter(|it| !it.disabled)
        .map(|it| it.key.clone())
        .collect();
    let checked_set: HashSet<&str> = args.checked.iter().map(String::as_str).collect();
    let checked_in_checkable = checkable_keys
        .iter()
        .filter(|k| checked_set.contains(k.as_str()))
        .count();

    let all_checked = !checkable_keys.is_empty() && checked_in_checkable == checkable_keys.len();
    let indeterminate = !all_checked && !args.checked.is_empty();

    let check_state = CheckIndicatorState::from_flags(all_checked, indeterminate);
    let summary = args.format.format(args.checked.len(), args.data.len());

    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let panel_key = args.panel_key.to_owned();
    let prev_checked = args.checked.to_vec();
    let next_all_keys = checkable_keys;
    let handlers = args.check_handlers.to_vec();

    let check_row = row()
        .key(format!("{}/header-check", args.panel_key))
        .role("checkbox")
        .label(args.title.to_owned())
        .w_full()
        .h_full()
        .pl(15.0)
        .pr(15.0)
        .gap(8.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .on_press(TxHandler::from_erased(move |mut sa, tx| {
            let next_checked = if all_checked {
                Vec::new()
            } else {
                next_all_keys.clone()
            };
            if next_checked == prev_checked {
                return;
            }
            let moved = symmetric_diff(&prev_checked, &next_checked);
            store.update::<TransferPanelState>(
                &scope,
                &panel_key,
                TransferPanelState::default,
                |ps| {
                    ps.checked = next_checked.clone();
                },
            );
            for h in &handlers {
                h(sa.reborrow(), &next_checked, &moved, tx);
            }
        }))
        .child(
            CheckIndicator::new(check_state)
                .hover(CheckIndicatorHover::Group)
                .mark_key_prefix(format!("{}/header-cb", args.panel_key))
                .build(cx),
        )
        .child(
            text(args.title.to_owned())
                .font(TextStyle::new(16.0, 400.0).lh(20.0))
                .color(theme.text_color_primary)
                .truncate()
                .grow(1.0)
                .min_w(0.0),
        )
        .child(
            text(summary)
                .key(format!("{}/header-count", args.panel_key))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_secondary)
                .shrink_by(0.0),
        );

    row()
        .key(format!("{}/header", args.panel_key))
        .w_full()
        .h(TRANSFER_HEADER_HEIGHT)
        .fill(theme.fill_color_light)
        .border(1.0, border_color)
        .corners([radius, radius, 0.0, 0.0])
        .child(check_row)
}

fn build_panel_body(args: &PanelBuildArgs<'_>, has_footer: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let radius = theme.border_radius_base;
    let border_color = theme.border_color_lighter;

    let body_sides = if has_footer {
        [0.0, 1.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 1.0, 1.0]
    };
    let body_corners = if has_footer {
        [0.0; 4]
    } else {
        [0.0, 0.0, radius, radius]
    };

    let mut body = col()
        .key(format!("{}/body", args.panel_key))
        .w_full()
        .h(args.panel_body_height)
        .min_h(0.0)
        .clip_x()
        .clip_y()
        .border_sides(body_sides, border_color)
        .corners(body_corners);

    if args.filterable {
        body = body.child(build_filter_bar(args, cx));
    }

    let is_empty_data = args.data.is_empty();
    let has_no_match = !args.query.is_empty() && args.filtered.is_empty();
    if is_empty_data || has_no_match {
        body = body.child(build_empty_state(args, has_no_match, cx));
    } else {
        body = body.child(build_panel_list(args, cx));
    }
    body
}

fn build_filter_bar(args: &PanelBuildArgs<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let panel_key = args.panel_key.to_owned();
    let filter_key = args.filter_key.to_owned();

    let input_el = if let Some(pooled) = &args.pooled_edit
        && let Some(lens) = cx.pooled_text_edit_lens(args.filter_key, TextEdit::new(args.query))
    {
        text_input(pooled, theme.font_extra_small())
            .key(filter_key.clone())
            .label(args.filter_placeholder.to_owned())
            .single_line()
            .h_full()
            .align_y(Align::Center)
            .color(theme.text_color_regular)
            .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
            .placeholder(
                args.filter_placeholder.to_owned(),
                theme.text_color_placeholder,
            )
            .on_edit_handler(lens)
    } else {
        let display = if args.query.is_empty() {
            text(args.filter_placeholder.to_owned())
                .w_full()
                .min_w(0.0)
                .truncate()
                .font(theme.font_extra_small())
                .color(theme.text_color_placeholder)
        } else {
            text(args.query.to_owned())
                .w_full()
                .min_w(0.0)
                .truncate()
                .font(theme.font_extra_small())
                .color(theme.text_color_regular)
        };
        let st_k = store.clone();
        let sc_k = scope.clone();
        let pk_k = panel_key.clone();
        let focus_k = filter_key.clone();
        row()
            .key(filter_key.clone())
            .role("textbox")
            .label(args.filter_placeholder.to_owned())
            .w_full()
            .h_full()
            .center_y()
            .clip_x()
            .cursor(Cursor::Text)
            .focusable(true)
            .focus_on_press()
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_k, false);
            }))
            .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                    return false;
                }
                match &ev.key {
                    Key::Text(t) => {
                        st_k.update::<TransferPanelState>(
                            &sc_k,
                            &pk_k,
                            TransferPanelState::default,
                            |ps| {
                                ps.query.push_str(t);
                                ps.scroll_window_start = 0;
                            },
                        );
                        tx.instant();
                        true
                    }
                    Key::Backspace => {
                        let changed = st_k
                            .read_with::<TransferPanelState, _>(&sc_k, &pk_k, |ps| {
                                !ps.query.is_empty()
                            })
                            .unwrap_or(false);
                        if changed {
                            st_k.update::<TransferPanelState>(
                                &sc_k,
                                &pk_k,
                                TransferPanelState::default,
                                |ps| {
                                    ps.query.pop();
                                    ps.scroll_window_start = 0;
                                },
                            );
                            tx.instant();
                            true
                        } else {
                            false
                        }
                    }
                    Key::Escape => {
                        let changed = st_k
                            .read_with::<TransferPanelState, _>(&sc_k, &pk_k, |ps| {
                                !ps.query.is_empty()
                            })
                            .unwrap_or(false);
                        if changed {
                            st_k.update::<TransferPanelState>(
                                &sc_k,
                                &pk_k,
                                TransferPanelState::default,
                                |ps| {
                                    ps.query.clear();
                                    ps.scroll_window_start = 0;
                                },
                            );
                            tx.instant();
                            true
                        } else {
                            false
                        }
                    }
                    _ => false,
                }
            }))
            .child(display)
    };

    let mut inner = row()
        .w_full()
        .h_full()
        .gap(6.0)
        .center_y()
        .child(
            ElIcon::new(&SEARCH)
                .size(14.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        )
        .child(input_el.grow(1.0).min_w(0.0));

    if !args.query.is_empty() {
        let has_pool = args.pooled_edit.is_some();
        let clear_btn = FieldClearButton::new(
            format!("{}/filter-clear", args.panel_key),
            cx.locale().common.clear.clone(),
        )
            .preserve_focus_on_press(true)
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                store.update::<TransferPanelState>(
                    &scope,
                    &panel_key,
                    TransferPanelState::default,
                    |ps| {
                        ps.query.clear();
                        ps.scroll_window_start = 0;
                    },
                );
                if has_pool {
                    write_slot_text(&store, &scope, &filter_key, "");
                }
                tx.instant();
            }))
            .build(cx);
        inner = inner.child(clear_btn);
    }

    let chrome = FieldChrome::new(args.filter_key)
        .variant(Variant::Outlined)
        .size(ComponentSize::Default)
        .shell(inner, cx);

    el().key(format!("{}/filter-wrap", args.panel_key))
        .w_full()
        .padding(FILTER_PAD)
        .shrink_by(0.0)
        .child(chrome)
}

fn build_empty_state(args: &PanelBuildArgs<'_>, has_no_match: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_custom = matches!(args.empty_slot, Some(Slot::Custom { .. }));
    let content = match args.empty_slot {
        Some(Slot::Custom { render, .. }) => render(cx),
        Some(Slot::Text(s)) => text(s.clone())
            .font(theme.font_base().lh(args.item_size))
            .color(theme.text_color_secondary),
        None => {
            let msg = if has_no_match {
                args.no_match
            } else {
                args.no_data
            };
            text(msg.to_owned())
                .font(theme.font_base().lh(args.item_size))
                .color(theme.text_color_secondary)
        }
    };

    let base = col()
        .key(format!("{}/empty", args.panel_key))
        .w_full()
        .px(15.0)
        .pt(6.0)
        .items_center();
    if is_custom {
        base.grow(1.0).min_h(0.0).child(content)
    } else {
        base.h(args.item_size + 6.0).shrink_by(0.0).child(content)
    }
}

fn build_panel_list(args: &PanelBuildArgs<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let vp_key = format!("{}/viewport", args.panel_key);
    let sb_prefix = format!("{}/sb", args.panel_key);
    let style = OverlayScrollBarStyle::listy(theme);
    let visibility = ScrollBarVisibility::Optional;

    let handles = get_or_init_overlay_scrollbar_handles(&store, &scope, &sb_prefix);
    handles.configure(ScrollBarConfig {
        visibility,
        allow_v: true,
        allow_h: false,
        split_axes: false,
        gutter_h: false,
        insets: OverlayScrollBarInsets::ZERO,
        style,
    });

    let list_h = if args.filterable {
        (args.panel_body_height - DEFAULT_FILTER_HEIGHT - FILTER_PAD * 2.0).max(args.item_size)
    } else {
        args.panel_body_height
    };
    let total = args.filtered.len();
    let checked_set: HashSet<&str> = args.checked.iter().map(String::as_str).collect();

    let (win_start, win_end) = if args.virtual_scroll && total > 0 {
        let vis_rows = ((list_h / args.item_size).ceil() as usize).max(1);
        let max_start = total.saturating_sub(vis_rows);
        let start = args.scroll_window_start.min(max_start).saturating_sub(VIRTUAL_OVERSCAN);
        let end = (args.scroll_window_start.min(max_start) + vis_rows + VIRTUAL_OVERSCAN).min(total);
        (start, end)
    } else {
        (0, total)
    };

    let mut content = col()
        .key(format!("{}/content", args.panel_key))
        .w_full()
        .min_w(0.0);
    if !args.filterable {
        content = content.pt(6.0);
    }
    content = content.pb(6.0);

    if args.virtual_scroll && win_start > 0 {
        content = content.child(
            el().key(format!("{}/spacer-top", args.panel_key))
                .w_full()
                .h(win_start as f32 * args.item_size)
                .shrink_by(0.0),
        );
    }

    for item in &args.filtered[win_start..win_end] {
        let is_checked = checked_set.contains(item.key.as_str());
        content = content.child(build_item_row(args, item, is_checked, cx));
    }

    if args.virtual_scroll && win_end < total {
        content = content.child(
            el().key(format!("{}/spacer-bottom", args.panel_key))
                .w_full()
                .h((total - win_end) as f32 * args.item_size)
                .shrink_by(0.0),
        );
    }

    let h_sync = Rc::clone(&handles);
    let mut viewport = col()
        .key(vp_key.clone())
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .chain_scroll_offset(move |pos: ScrollPos| {
            h_sync.sync(pos);
        })
        .child(content);

    if args.virtual_scroll {
        let st_v = store;
        let sc_v = scope;
        let pk_v = args.panel_key.to_owned();
        let item_sz = args.item_size;
        let last_start = args.scroll_window_start;
        viewport = viewport.chain_scroll_offset_handler(
            move |_: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
                let next_start = (pos.offset[1].max(0.0) / item_sz).floor() as usize;
                let vis_rows = ((pos.viewport[1].max(list_h) / item_sz).ceil() as usize).max(1);
                let max_start = total.saturating_sub(vis_rows);
                let clamped = next_start.min(max_start);
                if clamped == last_start || clamped.abs_diff(last_start) < 2 {
                    tx.live_only();
                    return;
                }
                st_v.update::<TransferPanelState>(
                    &sc_v,
                    &pk_v,
                    TransferPanelState::default,
                    |ps| {
                        ps.scroll_window_start = clamped;
                    },
                );
            },
        );
    }

    let h_hov = Rc::clone(&handles);
    el().key(format!("{}/list", args.panel_key))
        .role("listbox")
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .clip_x()
        .clip_y()
        .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
            tx.live_only();
            h_hov.set_area_hovered(hovered);
        })
        .child(viewport)
        .child(build_overlay_scrollbar_track(
            handles,
            1,
            &sb_prefix,
            vp_key,
            visibility,
            style,
        ))
}

fn build_item_row(
    args: &PanelBuildArgs<'_>,
    item: &TransferItem,
    is_checked: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let item_key = format!("{}/item/{}", args.panel_key, item.key);
    let label_text = if item.label.is_empty() {
        item.key.as_str()
    } else {
        item.label.as_str()
    };

    let fg = if item.disabled {
        theme.disabled_text_color
    } else {
        theme.text_color_regular
    };

    let label_el = match args.render_content {
        Some(render) => render(item, cx).min_w(0.0),
        None => {
            let mut t = text(label_text.to_owned())
                .font(theme.font_base().lh(args.item_size))
                .color(fg)
                .truncate()
                .min_w(0.0)
                .clip_x();
            if !item.disabled {
                t = t.group_color(theme.primary.base);
            }
            t
        }
    };

    let indicator = CheckIndicator::new(CheckIndicatorState::from_flags(is_checked, false))
        .disabled(item.disabled)
        .hover(if item.disabled {
            CheckIndicatorHover::None
        } else {
            CheckIndicatorHover::Group
        })
        .mark_key_prefix(format!("{item_key}-cb"))
        .build(cx);

    let mut r = row()
        .key(item_key)
        .role("option")
        .label(label_text.to_owned())
        .w_full()
        .h(args.item_size)
        .shrink_by(0.0)
        .pl(15.0)
        .pr(15.0)
        .gap(8.0)
        .center_y()
        .clip_x()
        .child(indicator)
        .child(label_el);

    if item.disabled {
        r = r.cursor(Cursor::NotAllowed).aria_disabled(true);
    } else {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let panel_key = args.panel_key.to_owned();
        let toggled_key = item.key.clone();
        let prev_checked = args.checked.to_vec();
        let handlers = args.check_handlers.to_vec();

        r = r
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .on_press(TxHandler::from_erased(move |mut sa, tx| {
                let mut next = prev_checked.clone();
                if let Some(idx) = next.iter().position(|k| k == &toggled_key) {
                    next.remove(idx);
                } else {
                    next.push(toggled_key.clone());
                }
                let moved = vec![toggled_key.clone()];
                store.update::<TransferPanelState>(
                    &scope,
                    &panel_key,
                    TransferPanelState::default,
                    |ps| {
                        ps.checked = next.clone();
                    },
                );
                for h in &handlers {
                    h(sa.reborrow(), &next, &moved, tx);
                }
            }));
    }

    args.parts.apply_part(TransferPart::Item, r, theme)
}

#[cfg(test)]
mod tests {
    use rune::Key;

    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    use super::*;

    fn sample_items(count: usize) -> Vec<TransferItem> {
        (1..=count)
            .map(|i| {
                TransferItem::new(i.to_string(), format!("Option {i}")).disabled(i % 4 == 0)
            })
            .collect()
    }

    fn state_items() -> Vec<TransferItem> {
        [
            ("California", "CA"),
            ("Illinois", "IL"),
            ("Maryland", "MD"),
            ("Texas", "TX"),
            ("Florida", "FL"),
        ]
        .into_iter()
        .enumerate()
        .map(|(idx, (name, abbr))| TransferItem::new(idx.to_string(), name).meta(abbr))
        .collect()
    }

    #[derive(Default)]
    struct TestState {
        last_value: Vec<String>,
        last_dir: Option<TransferDirection>,
        last_moved: Vec<String>,
    }

    #[test]
    fn move_order_original_push_and_unshift_match_element_plus() {
        let data = sample_items(6);
        let current = vec!["3".to_owned()];
        let checked = vec!["5".to_owned(), "1".to_owned()];

        let (orig, moved_o) =
            compute_move_to_right(&data, &current, &checked, TransferTargetOrder::Original);
        assert_eq!(orig, vec!["1", "3", "5"]);
        assert_eq!(moved_o, vec!["1", "5"]);

        let (push, moved_p) =
            compute_move_to_right(&data, &current, &checked, TransferTargetOrder::Push);
        assert_eq!(push, vec!["3", "1", "5"]);
        assert_eq!(moved_p, vec!["1", "5"]);

        let (unshift, moved_u) =
            compute_move_to_right(&data, &current, &checked, TransferTargetOrder::Unshift);
        assert_eq!(unshift, vec!["1", "5", "3"]);
        assert_eq!(moved_u, vec!["1", "5"]);

        let (left, moved_l) = compute_move_to_left(&orig, &["3".to_owned()]);
        assert_eq!(left, vec!["1", "5"]);
        assert_eq!(moved_l, vec!["3"]);
    }

    #[test]
    fn uncontrolled_check_transfer_and_header_all_toggle_work() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_st, ui| {
                Transfer::new("tr-basic", sample_items(6))
                    .left_default_checked(["2"])
                    .on_change(|s: &mut TestState, val, dir, moved| {
                        s.last_value = val.to_vec();
                        s.last_dir = Some(dir);
                        s.last_moved = moved.to_vec();
                    })
                    .build(ui)
            },
            (720.0, 420.0),
        );

        // Item 2 starts checked; move it right.
        h.click_key("tr-basic/btn-right");
        assert_eq!(h.state().last_value, vec!["2"]);
        assert_eq!(h.state().last_dir, Some(TransferDirection::Right));
        assert_eq!(h.state().last_moved, vec!["2"]);

        // Disabled item 4 ignores press.
        h.click_key("tr-basic/left/item/4");
        h.click_key("tr-basic/btn-right");
        assert_eq!(h.state().last_value, vec!["2"]);

        // Check all remaining enabled items on the left (1, 3, 5, 6) and move right.
        h.click_key("tr-basic/left/header-check");
        h.click_key("tr-basic/btn-right");
        assert_eq!(h.state().last_value, vec!["1", "2", "3", "5", "6"]);

        // Move item 2 back left.
        h.click_key("tr-basic/right/item/2");
        h.click_key("tr-basic/btn-left");
        assert_eq!(h.state().last_value, vec!["1", "3", "5", "6"]);
        assert_eq!(h.state().last_dir, Some(TransferDirection::Left));

        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();
        assert_eq!(h.next_wake(), None);
    }

    #[test]
    fn filterable_custom_method_and_clear_button_update_rows() {
        let mut h = RuneTestHarness::new(
            (),
            |_st, ui| {
                Transfer::new("tr-filter", state_items())
                    .filterable(true)
                    .filter_method(|query, item| {
                        query.is_empty()
                            || item
                                .meta
                                .as_deref()
                                .is_some_and(|m| m.to_lowercase().contains(&query.to_lowercase()))
                    })
                    .build(ui)
            },
            (720.0, 420.0),
        );

        assert!(h.find("tr-filter/left/item/0").is_some());
        assert!(h.find("tr-filter/left/item/3").is_some());

        h.click_key("tr-filter/left/filter");
        h.type_text("tx");
        assert!(h.find("tr-filter/left/item/3").is_some());
        assert!(h.find("tr-filter/left/item/0").is_none());

        h.click_key("tr-filter/left/filter-clear");
        assert!(h.find("tr-filter/left/item/0").is_some());
        assert!(h.find("tr-filter/left/item/3").is_some());

        h.click_key("tr-filter/left/filter");
        h.type_text("zzz");
        assert!(h.find("tr-filter/left/empty").is_some());

        h.press_key(Key::Escape);
        assert!(h.find("tr-filter/left/item/0").is_some());
    }

    #[test]
    fn lazy_locale_defaults_and_custom_format_work() {
        let mut h = RuneTestHarness::new(
            (),
            |_st, ui| Transfer::new("tr-loc", sample_items(3)).filterable(true).build(ui),
            (720.0, 420.0),
        );
        h.set_locale(ElLocale::zh_cn());
        h.step(0.016);
        let texts: Vec<String> = h
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(texts.iter().any(|t| t == "列表 1"));
        assert!(texts.iter().any(|t| t == "列表 2"));
        assert!(texts.iter().any(|t| t == "无数据"));

        let fmt = TransferFormat::new("${total}", "${checked}/${total}");
        assert_eq!(fmt.format(0, 15), "15");
        assert_eq!(fmt.format(2, 15), "2/15");
        let default_fmt = TransferFormat::default();
        assert_eq!(default_fmt.format(0, 15), "0/15");
    }

    #[test]
    fn virtual_scroll_windows_2000_items_with_zero_fps_idle() {
        let h = RuneTestHarness::new(
            (),
            |_st, ui| {
                Transfer::new("tr-virt", sample_items(2000))
                    .virtual_scroll(true)
                    .item_size(30.0)
                    .build(ui)
            },
            (720.0, 420.0),
        );

        let item_count = h
            .elements()
            .into_iter()
            .filter(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.starts_with("tr-virt/left/item/"))
            })
            .count();
        assert!(item_count > 0 && item_count < 40, "expected windowed rows, got {item_count}");
        assert_eq!(h.next_wake(), None);
    }
}
