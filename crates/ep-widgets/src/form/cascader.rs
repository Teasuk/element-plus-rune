//! Element Plus `2.14.10` `Cascader` and `CascaderPanel` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/cascader/`,
//! `.ref/element-plus/packages/components/cascader-panel/`, and
//! `.ref/element-plus/packages/theme-chalk/src/{cascader,cascader-panel}.scss`.
//!
//! Built strictly on `ep_primitives::primitives`:
//! - [`FieldChrome`] for the 4-variant trigger shell
//! - [`FieldClearButton`] for the `clearable` action
//! - [`PopperFrame`] for the anchored floating panel (`instant_hover`, `swallow_press`, `focus_return`)
//! - [`PopupDismiss`] for passive non-modal outside-press dismissal
//! - [`PopupSearchBox`] for `filterable` search input with IME and clear button
//! - [`MenuRow`] + [`MenuRowPalette::option`] for instant-hover, zero-ghosting option rows
//! - [`CheckIndicator`] for `multiple` tri-state checkboxes
//! - [`ConcentricRing`] for anti-aliased borderless single-`check_strictly` radio indicators
//! - [`SelectionTag`] + [`SelectionOverflowTag`] for multi-select tags and collapsed pills
//! - [`Tooltip`] from `crate::feedback` for `collapse_tags_tooltip`

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Cursor, El, Key, KeyEvent, KeyHandler, ScrollSpec, StateAccess, TextStyle,
    Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_RIGHT, CHECK, ElIcon};
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, ConcentricRing, FieldChrome,
    FieldClearButton, IconSource, MenuRow, MenuRowPalette, OpenChangeFn, PartModifiers,
    PopperFrame, PopupDismiss, PopupSearchBox, PopupWidthMode, SelectionOverflowTag, SelectionTag,
    Slot,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

use crate::feedback::tooltip::Tooltip;

/// Official Element Plus cascader column min-width (`min-width: 180px` in `cascader-panel.scss`).
pub const CASCADER_MENU_MIN_WIDTH: f32 = 180.0;
/// Official Element Plus cascader menu height (`CASCADER_PANEL_HEIGHT = 204`).
pub const CASCADER_MENU_HEIGHT: f32 = 204.0;
/// Official Element Plus cascader option row height (`CASCADER_PANEL_ITEM_SIZE = 34`).
pub const CASCADER_ITEM_HEIGHT: f32 = 34.0;
/// Official Element Plus default level separator (`' / '`).
pub const CASCADER_DEFAULT_SEPARATOR: &str = " / ";

/// Child expansion trigger matching Element Plus `CascaderProps['expandTrigger']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CascaderExpandTrigger {
    #[default]
    Click,
    Hover,
}

/// Checked-tag reporting strategy matching Element Plus `showCheckedStrategy`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CascaderCheckedStrategy {
    #[default]
    Child,
    Parent,
}

/// Semantic sub-parts of [`Cascader`] and [`CascaderPanel`] customizable via [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CascaderPart {
    Root,
    Trigger,
    Popup,
    Panel,
    Column,
    OptionRow,
    SearchInput,
    Tag,
    Header,
    Footer,
    Empty,
}

/// Hierarchical option node consumed by [`Cascader`] and [`CascaderPanel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CascaderNode {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub leaf: Option<bool>,
    pub children: Vec<CascaderNode>,
}

impl CascaderNode {
    /// Creates an enabled node with `value` and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            leaf: None,
            children: Vec::new(),
        }
    }

    /// Creates a leaf node whose `value` and `label` are identical.
    pub fn leaf_value(label: impl Into<String>) -> Self {
        let s = label.into();
        Self {
            value: s.clone(),
            label: s,
            disabled: false,
            leaf: Some(true),
            children: Vec::new(),
        }
    }

    /// Disables selection and expansion of this node.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Explicitly marks whether this node is a leaf (defaults to `children.is_empty()`).
    pub fn leaf(mut self, leaf: bool) -> Self {
        self.leaf = Some(leaf);
        self
    }

    /// Appends one child node.
    pub fn child(mut self, child: CascaderNode) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes.
    pub fn children(mut self, children: impl IntoIterator<Item = CascaderNode>) -> Self {
        self.children.extend(children);
        self
    }

    /// Returns `true` when this node has no expandable submenu level.
    #[inline]
    pub fn is_leaf(&self) -> bool {
        self.leaf.unwrap_or(self.children.is_empty())
    }
}

/// Type-erased single-selection change callback receiving the selected value path.
pub type CascaderChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;
/// Type-erased multi-selection change callback receiving all selected value paths.
pub type CascaderMultiChangeFn = Rc<dyn Fn(StateAccess<'_>, &[Vec<String>], &mut Tx)>;
/// Custom suggestion filter predicate `(value_path, label_path, query) -> matched`.
pub type CascaderFilterFn = Rc<dyn Fn(&[String], &[String], &str) -> bool>;
/// Custom node label renderer `(node, is_leaf, cx) -> El`.
pub type CascaderLabelFn = Rc<dyn Fn(&CascaderNode, bool, &UiCtx) -> El>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CascaderRuntimeState {
    open: bool,
    single_value: Vec<String>,
    multi_values: Vec<Vec<String>>,
    active_path: Vec<String>,
    search_query: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CascaderPanelState {
    single_value: Vec<String>,
    multi_values: Vec<Vec<String>>,
    active_path: Vec<String>,
}

/// Silently tracked transient pointer hover state (never read during `view()`).
#[derive(Clone, Debug, Default)]
struct CascaderHoverState {
    hovered_row: Option<String>,
}

/// Shared panel configuration used by both standalone [`CascaderPanel`] and [`Cascader`]'s popup.
#[derive(Clone)]
struct PanelRenderConfig {
    panel_key: String,
    options: Rc<[CascaderNode]>,
    expand_trigger: CascaderExpandTrigger,
    multiple: bool,
    check_strictly: bool,
    show_prefix: bool,
    check_on_click_node: bool,
    disabled: bool,
    border: bool,
    menu_height: f32,
    column_min_width: f32,
    empty_text: String,
    render_label: Option<CascaderLabelFn>,
    parts: PartModifiers<CascaderPart>,
}

// ---------------------------------------------------------------------------
// Pure tree & checked-state helpers
// ---------------------------------------------------------------------------

fn find_node_by_path<'a>(nodes: &'a [CascaderNode], path: &[String]) -> Option<&'a CascaderNode> {
    let (first, rest) = path.split_first()?;
    let node = nodes.iter().find(|n| n.value == *first)?;
    if rest.is_empty() {
        Some(node)
    } else {
        find_node_by_path(&node.children, rest)
    }
}

fn labels_for_path(nodes: &[CascaderNode], path: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(path.len());
    let mut cur = nodes;
    for seg in path {
        if let Some(n) = cur.iter().find(|n| n.value == *seg) {
            out.push(n.label.clone());
            cur = &n.children;
        } else {
            out.push(seg.clone());
            break;
        }
    }
    out
}

fn children_at_depth<'a>(
    nodes: &'a [CascaderNode],
    active_path: &[String],
    depth: usize,
) -> Option<&'a [CascaderNode]> {
    if depth == 0 {
        return Some(nodes);
    }
    let parent_path = active_path.get(..depth)?;
    let parent = find_node_by_path(nodes, parent_path)?;
    if parent.is_leaf() || parent.children.is_empty() {
        None
    } else {
        Some(&parent.children)
    }
}

fn is_path_disabled(nodes: &[CascaderNode], path: &[String]) -> bool {
    let mut cur = nodes;
    for seg in path {
        let Some(node) = cur.iter().find(|n| n.value == *seg) else {
            return false;
        };
        if node.disabled {
            return true;
        }
        cur = &node.children;
    }
    false
}

fn collect_enabled_leaf_paths(
    node: &CascaderNode,
    path: &[String],
    out: &mut Vec<Vec<String>>,
) {
    if node.disabled {
        return;
    }
    if node.is_leaf() {
        out.push(path.to_vec());
        return;
    }
    for child in &node.children {
        if child.disabled {
            continue;
        }
        let mut next = path.to_vec();
        next.push(child.value.clone());
        collect_enabled_leaf_paths(child, &next, out);
    }
}

fn node_check_state(
    node: &CascaderNode,
    path: &[String],
    selected: &[Vec<String>],
    check_strictly: bool,
) -> CheckIndicatorState {
    if check_strictly || node.is_leaf() {
        return if selected.iter().any(|p| p == path) {
            CheckIndicatorState::Checked
        } else {
            CheckIndicatorState::Unchecked
        };
    }
    let mut leaves = Vec::new();
    collect_enabled_leaf_paths(node, path, &mut leaves);
    if leaves.is_empty() {
        return if selected.iter().any(|p| p == path) {
            CheckIndicatorState::Checked
        } else {
            CheckIndicatorState::Unchecked
        };
    }
    let count = leaves
        .iter()
        .filter(|leaf| selected.iter().any(|s| s == *leaf))
        .count();
    if count == 0 {
        CheckIndicatorState::Unchecked
    } else if count == leaves.len() {
        CheckIndicatorState::Checked
    } else {
        CheckIndicatorState::Indeterminate
    }
}

fn toggle_multi_path(
    nodes: &[CascaderNode],
    selected: &[Vec<String>],
    target_path: &[String],
    check_strictly: bool,
) -> Vec<Vec<String>> {
    let Some(node) = find_node_by_path(nodes, target_path) else {
        return selected.to_vec();
    };
    if is_path_disabled(nodes, target_path) {
        return selected.to_vec();
    }
    if check_strictly || node.is_leaf() {
        let mut next = selected.to_vec();
        if let Some(pos) = next.iter().position(|p| p == target_path) {
            next.remove(pos);
        } else {
            next.push(target_path.to_vec());
        }
        return next;
    }

    let mut leaves = Vec::new();
    collect_enabled_leaf_paths(node, target_path, &mut leaves);
    if leaves.is_empty() {
        return selected.to_vec();
    }
    let all_checked = leaves
        .iter()
        .all(|leaf| selected.iter().any(|s| s == leaf));
    let mut next = selected.to_vec();
    if all_checked {
        next.retain(|p| !leaves.iter().any(|leaf| leaf == p));
    } else {
        for leaf in leaves {
            if !next.iter().any(|p| p == &leaf) {
                next.push(leaf);
            }
        }
    }
    next
}

fn remove_visible_path(
    nodes: &[CascaderNode],
    selected: &[Vec<String>],
    target_path: &[String],
    check_strictly: bool,
) -> Vec<Vec<String>> {
    if check_strictly {
        return selected
            .iter()
            .filter(|p| p.as_slice() != target_path)
            .cloned()
            .collect();
    }
    let Some(node) = find_node_by_path(nodes, target_path) else {
        return selected
            .iter()
            .filter(|p| p.as_slice() != target_path)
            .cloned()
            .collect();
    };
    if node.is_leaf() {
        return selected
            .iter()
            .filter(|p| p.as_slice() != target_path)
            .cloned()
            .collect();
    }
    let mut leaves = Vec::new();
    collect_enabled_leaf_paths(node, target_path, &mut leaves);
    selected
        .iter()
        .filter(|p| !leaves.iter().any(|leaf| leaf == *p))
        .cloned()
        .collect()
}

fn collect_parent_strategy_paths(
    nodes: &[CascaderNode],
    prefix: &[String],
    selected: &[Vec<String>],
    out: &mut Vec<Vec<String>>,
) {
    for node in nodes {
        let mut path = prefix.to_vec();
        path.push(node.value.clone());
        if node.is_leaf() {
            if selected.iter().any(|s| s == &path) {
                out.push(path);
            }
            continue;
        }
        let mut leaves = Vec::new();
        collect_enabled_leaf_paths(node, &path, &mut leaves);
        if !leaves.is_empty()
            && leaves
                .iter()
                .all(|leaf| selected.iter().any(|s| s == leaf))
        {
            out.push(path);
        } else {
            collect_parent_strategy_paths(&node.children, &path, selected, out);
        }
    }
}

fn visible_checked_paths(
    nodes: &[CascaderNode],
    selected: &[Vec<String>],
    strategy: CascaderCheckedStrategy,
    check_strictly: bool,
) -> Vec<Vec<String>> {
    if check_strictly || strategy == CascaderCheckedStrategy::Child {
        return selected.to_vec();
    }
    let mut out = Vec::new();
    collect_parent_strategy_paths(nodes, &[], selected, &mut out);
    out
}

fn format_path_label(labels: &[String], show_all_levels: bool, separator: &str) -> String {
    if labels.is_empty() {
        return String::new();
    }
    if show_all_levels {
        labels.join(separator)
    } else {
        labels.last().cloned().unwrap_or_default()
    }
}

fn collect_all_suggestion_paths(
    nodes: &[CascaderNode],
    val_prefix: &[String],
    lbl_prefix: &[String],
    ancestor_disabled: bool,
    only_leaves: bool,
    out: &mut Vec<(Vec<String>, Vec<String>, bool)>,
) {
    for node in nodes {
        let mut vp = val_prefix.to_vec();
        vp.push(node.value.clone());
        let mut lp = lbl_prefix.to_vec();
        lp.push(node.label.clone());
        let dis = ancestor_disabled || node.disabled;
        let is_leaf = node.is_leaf();
        if !only_leaves || is_leaf {
            out.push((vp.clone(), lp.clone(), dis));
        }
        if !is_leaf {
            collect_all_suggestion_paths(&node.children, &vp, &lp, dis, only_leaves, out);
        }
    }
}

fn expand_seed_path(nodes: &[CascaderNode], value_path: &[String]) -> Vec<String> {
    if value_path.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut cur = nodes;
    for seg in value_path {
        if let Some(n) = cur.iter().find(|n| n.value == *seg) {
            if !n.is_leaf() && !n.children.is_empty() {
                out.push(n.value.clone());
                cur = &n.children;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    out
}

fn is_path_prefix(prefix: &[String], full: &[String]) -> bool {
    prefix.len() <= full.len() && full.iter().zip(prefix.iter()).all(|(a, b)| a == b)
}

fn resolve_initial_active_path(
    nodes: &[CascaderNode],
    multiple: bool,
    single_value: &[String],
    multi_values: &[Vec<String>],
) -> Vec<String> {
    if multiple {
        multi_values
            .first()
            .map(|p| expand_seed_path(nodes, p))
            .unwrap_or_default()
    } else {
        expand_seed_path(nodes, single_value)
    }
}

// ---------------------------------------------------------------------------
// CascaderPanel
// ---------------------------------------------------------------------------

/// Standalone Element Plus `2.14.10` `CascaderPanel` (`<el-cascader-panel>`).
pub struct CascaderPanel {
    key: String,
    options: Vec<CascaderNode>,
    value: Option<Vec<String>>,
    default_value: Vec<String>,
    values: Option<Vec<Vec<String>>>,
    default_values: Vec<Vec<String>>,
    expand_trigger: CascaderExpandTrigger,
    multiple: bool,
    check_strictly: bool,
    show_prefix: bool,
    check_on_click_node: bool,
    border: bool,
    disabled: bool,
    menu_height: f32,
    column_min_width: f32,
    empty_text: Option<String>,
    render_label: Option<CascaderLabelFn>,
    parts: PartModifiers<CascaderPart>,
    on_change: Option<CascaderChangeFn>,
    on_multi_change: Option<CascaderMultiChangeFn>,
}

impl CascaderPanel {
    /// Creates a new [`CascaderPanel`] keyed at `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            options: Vec::new(),
            value: None,
            default_value: Vec::new(),
            values: None,
            default_values: Vec::new(),
            expand_trigger: CascaderExpandTrigger::Click,
            multiple: false,
            check_strictly: false,
            show_prefix: true,
            check_on_click_node: false,
            border: true,
            disabled: false,
            menu_height: CASCADER_MENU_HEIGHT,
            column_min_width: CASCADER_MENU_MIN_WIDTH,
            empty_text: None,
            render_label: None,
            parts: PartModifiers::new(),
            on_change: None,
            on_multi_change: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn options(mut self, options: Vec<CascaderNode>) -> Self {
        self.options = options;
        self
    }

    pub fn value(mut self, path: Vec<String>) -> Self {
        self.value = Some(path);
        self
    }

    pub fn default_value(mut self, path: Vec<String>) -> Self {
        self.default_value = path;
        self
    }

    pub fn values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.values = Some(paths);
        self
    }

    pub fn default_values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.default_values = paths;
        self
    }

    pub fn expand_trigger(mut self, trigger: CascaderExpandTrigger) -> Self {
        self.expand_trigger = trigger;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn check_strictly(mut self, strictly: bool) -> Self {
        self.check_strictly = strictly;
        self
    }

    pub fn show_prefix(mut self, show: bool) -> Self {
        self.show_prefix = show;
        self
    }

    pub fn check_on_click_node(mut self, enabled: bool) -> Self {
        self.check_on_click_node = enabled;
        self
    }

    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn menu_height(mut self, height: f32) -> Self {
        self.menu_height = height.max(CASCADER_ITEM_HEIGHT);
        self
    }

    pub fn column_min_width(mut self, width: f32) -> Self {
        self.column_min_width = width.max(80.0);
        self
    }

    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    pub fn render_label(mut self, f: impl Fn(&CascaderNode, bool, &UiCtx) -> El + 'static) -> Self {
        self.render_label = Some(Rc::new(f));
        self
    }

    pub fn part_modifier(
        mut self,
        part: CascaderPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<CascaderPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, path, tx| {
            f(s.downcast::<S>(), path, tx);
        }));
        self
    }

    pub fn on_change_any(mut self, f: impl Fn(&[String], &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, path, tx| f(path, tx)));
        self
    }

    pub fn on_change_erased(mut self, f: CascaderChangeFn) -> Self {
        self.on_change = Some(f);
        self
    }

    pub fn on_multi_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[Vec<String>], &mut Tx) + 'static,
    ) -> Self {
        self.on_multi_change = Some(Rc::new(move |s, paths, tx| {
            f(s.downcast::<S>(), paths, tx);
        }));
        self
    }

    pub fn on_multi_change_any(mut self, f: impl Fn(&[Vec<String>], &mut Tx) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |_, paths, tx| f(paths, tx)));
        self
    }

    pub fn on_multi_change_erased(mut self, f: CascaderMultiChangeFn) -> Self {
        self.on_multi_change = Some(f);
        self
    }

    /// Builds the standalone cascading panel element.
    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let opts: Rc<[CascaderNode]> = self.options.into();
        let single_controlled = self.value.is_some();
        let multi_controlled = self.values.is_some();

        let state = store.get_or_insert_with(&scope, &key, || CascaderPanelState {
            single_value: self.default_value.clone(),
            multi_values: self.default_values.clone(),
            active_path: resolve_initial_active_path(
                &opts,
                self.multiple,
                self.value.as_deref().unwrap_or(&self.default_value),
                self.values.as_deref().unwrap_or(&self.default_values),
            ),
        });

        let cur_single = self.value.unwrap_or_else(|| state.single_value.clone());
        let cur_multi = self.values.unwrap_or_else(|| state.multi_values.clone());
        let cur_multi_snap = cur_multi.clone();
        let active_path = state.active_path;

        let empty_text = self
            .empty_text
            .unwrap_or_else(|| cx.locale().cascader.no_data.clone());
        let cfg = PanelRenderConfig {
            panel_key: key.clone(),
            options: Rc::clone(&opts),
            expand_trigger: self.expand_trigger,
            multiple: self.multiple,
            check_strictly: self.check_strictly,
            show_prefix: self.show_prefix,
            check_on_click_node: self.check_on_click_node,
            disabled: self.disabled,
            border: self.border,
            menu_height: self.menu_height,
            column_min_width: self.column_min_width,
            empty_text,
            render_label: self.render_label,
            parts: self.parts.clone(),
        };

        let store_exp = store.clone();
        let scope_exp = scope.clone();
        let key_exp = key.clone();
        let on_expand: Rc<dyn Fn(Vec<String>, &mut Tx)> = Rc::new(move |next_path, tx| {
            let mut changed = false;
            store_exp.update(&scope_exp, &key_exp, CascaderPanelState::default, |st| {
                if st.active_path != next_path {
                    st.active_path = next_path;
                    changed = true;
                }
            });
            if changed {
                tx.instant();
            } else {
                tx.live_only();
            }
        });

        let store_sel = store.clone();
        let scope_sel = scope.clone();
        let key_sel = key.clone();
        let on_change_cb = self.on_change;
        let on_multi_cb = self.on_multi_change;
        let opts_sel = Rc::clone(&opts);
        let multiple = self.multiple;
        let check_strictly = self.check_strictly;
        let on_select: Rc<dyn Fn(StateAccess<'_>, Vec<String>, bool, &mut Tx)> =
            Rc::new(move |s, path, _is_leaf, tx| {
                if multiple {
                    let base = if multi_controlled {
                        cur_multi_snap.clone()
                    } else {
                        store_sel
                            .get::<CascaderPanelState>(&scope_sel, &key_sel)
                            .map(|st| st.multi_values)
                            .unwrap_or_default()
                    };
                    let next = toggle_multi_path(&opts_sel, &base, &path, check_strictly);
                    if !multi_controlled {
                        store_sel.update(&scope_sel, &key_sel, CascaderPanelState::default, |st| {
                            st.multi_values = next.clone();
                        });
                    }
                    if let Some(cb) = &on_multi_cb {
                        cb(s, &next, tx);
                    }
                } else {
                    if !single_controlled {
                        store_sel.update(&scope_sel, &key_sel, CascaderPanelState::default, |st| {
                            st.single_value = path.clone();
                        });
                    }
                    if let Some(cb) = &on_change_cb {
                        cb(s, &path, tx);
                    }
                }
            });

        let panel_el = build_panel_columns(
            &cfg,
            &cur_single,
            &cur_multi,
            &active_path,
            on_expand,
            on_select,
            cx,
        );
        self.parts.apply_root(panel_el, cx.theme())
    }
}

fn build_panel_columns(
    cfg: &PanelRenderConfig,
    single_value: &[String],
    multi_values: &[Vec<String>],
    active_path: &[String],
    on_expand: Rc<dyn Fn(Vec<String>, &mut Tx)>,
    on_select: Rc<dyn Fn(StateAccess<'_>, Vec<String>, bool, &mut Tx)>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope().to_owned();
    let hover_key = format!("{}/hover", cfg.panel_key);

    if cfg.options.is_empty() {
        let empty = el()
            .key(format!("{}/empty", cfg.panel_key))
            .min_w(cfg.column_min_width)
            .h(cfg.menu_height.min(120.0))
            .center()
            .child(
                text(cfg.empty_text.clone())
                    .font(theme.font_base())
                    .color(theme.text_color_placeholder),
            );
        let mut root = row()
            .key(format!("{}/panel", cfg.panel_key))
            .radius(theme.border_radius_base)
            .fill(theme.bg_color_overlay)
            .child(cfg.parts.apply_part(CascaderPart::Empty, empty, theme));
        if cfg.border {
            root = root.border(1.0, theme.border_color_light).border_layout();
        }
        return cfg.parts.apply_part(CascaderPart::Panel, root, theme);
    }

    let mut cols: Vec<El> = Vec::new();
    let mut depth = 0usize;
    let mut column_slices: Vec<&[CascaderNode]> = Vec::new();
    while let Some(slice) = children_at_depth(&cfg.options, active_path, depth) {
        if depth > 0 && slice.is_empty() {
            break;
        }
        column_slices.push(slice);
        depth += 1;
        if depth > 16 {
            break;
        }
    }
    let total_cols = column_slices.len();

    for (d, nodes) in column_slices.into_iter().enumerate() {
        let is_last_col = d + 1 == total_cols;
        let prefix_path: Vec<String> = active_path[..d].to_vec();
        let mut rows_col = col()
            .w_full()
            .py(6.0)
            .gap(0.0);

        for (idx, node) in nodes.iter().enumerate() {
            let mut node_path = prefix_path.clone();
            node_path.push(node.value.clone());
            let is_leaf = node.is_leaf();
            let row_disabled = cfg.disabled || node.disabled;
            let in_active_path = active_path.get(d).is_some_and(|v| v == &node.value);
            let is_single_selected = !cfg.multiple && single_value == node_path.as_slice();
            let in_checked_path = !cfg.multiple
                && !single_value.is_empty()
                && is_path_prefix(&node_path, single_value);
            let check_state = if cfg.multiple {
                node_check_state(node, &node_path, multi_values, cfg.check_strictly)
            } else {
                CheckIndicatorState::Unchecked
            };

            let is_highlighted_text = in_active_path || is_single_selected || in_checked_path;
            let is_bold = in_active_path || is_single_selected || (cfg.check_strictly && in_checked_path);
            let row_key = format!("{}/row-{d}-{idx}", cfg.panel_key);

            let mut pal = MenuRowPalette::option(theme, false, row_disabled);
            if !row_disabled && is_highlighted_text {
                pal.fg = if cfg.check_strictly && in_active_path && !is_single_selected && !in_checked_path {
                    theme.text_color_regular
                } else {
                    theme.primary.base
                };
            }
            if !row_disabled && in_active_path {
                pal.bg = theme.fill_color_light;
            }

            let mut prefix_el: Option<El> = None;
            if cfg.show_prefix {
                if cfg.multiple {
                    let cb = CheckIndicator::new(check_state)
                        .size(14.0)
                        .disabled(row_disabled)
                        .hover(CheckIndicatorHover::Group)
                        .mark_key_prefix(format!("{row_key}-cb"))
                        .build(cx);
                    let mut p_hit = el()
                        .key(format!("{}/prefix-{d}-{idx}", cfg.panel_key))
                        .w(20.0)
                        .h(CASCADER_ITEM_HEIGHT)
                        .center()
                        .shrink_by(0.0)
                        .preserve_focus_on_press(true)
                        .child(cb);
                    if !row_disabled {
                        let on_sel_p = Rc::clone(&on_select);
                        let path_p = node_path.clone();
                        p_hit = p_hit
                            .cursor(Cursor::Pointer)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                on_sel_p(s, path_p.clone(), is_leaf, tx);
                            }));
                    }
                    prefix_el = Some(p_hit);
                } else if cfg.check_strictly {
                    let ring_color = if row_disabled {
                        theme.border_color
                    } else if is_single_selected {
                        theme.primary.base
                    } else {
                        theme.border_color
                    };
                    let inner_bg = if row_disabled {
                        theme.disabled_bg_color
                    } else if in_active_path {
                        theme.fill_color_light
                    } else {
                        theme.bg_color_overlay
                    };
                    let ring = ConcentricRing::new(
                        14.0,
                        if is_single_selected { 4.5 } else { 1.0 },
                        ring_color,
                        inner_bg,
                    )
                    .key(format!("{row_key}-radio"))
                    .build();
                    let mut p_hit = el()
                        .key(format!("{}/prefix-{d}-{idx}", cfg.panel_key))
                        .w(20.0)
                        .h(CASCADER_ITEM_HEIGHT)
                        .center()
                        .shrink_by(0.0)
                        .preserve_focus_on_press(true)
                        .child(ring);
                    if !row_disabled {
                        let on_sel_p = Rc::clone(&on_select);
                        let path_p = node_path.clone();
                        p_hit = p_hit
                            .cursor(Cursor::Pointer)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                on_sel_p(s, path_p.clone(), is_leaf, tx);
                            }));
                    }
                    prefix_el = Some(p_hit);
                } else if is_single_selected {
                    prefix_el = Some(
                        el()
                            .w(18.0)
                            .center()
                            .shrink_by(0.0)
                            .child(
                                ElIcon::new(&CHECK)
                                    .size(14.0)
                                    .color(pal.fg)
                                    .build(cx),
                            ),
                    );
                } else {
                    prefix_el = Some(el().w(18.0).shrink_by(0.0));
                }
            }

            let label_el = if let Some(ref render_fn) = cfg.render_label {
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .clip_x()
                    .center_y()
                    .child(render_fn(node, is_leaf, cx))
            } else {
                let mut ts = theme.font_base();
                if is_bold {
                    ts = TextStyle::new(ts.size, 700.0).lh(ts.line_height);
                }
                text(node.label.clone())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
                    .clip_x()
                    .font(ts)
                    .color(pal.fg)
            };

            let pr = if is_last_col { 20.0 } else { 10.0 };
            let pl = if cfg.show_prefix { 8.0 } else { 16.0 };
            let mut row_builder = MenuRow::new(row_key.clone(), pal)
                .role("option")
                .label(node.label.clone())
                .height(CASCADER_ITEM_HEIGHT)
                .pl(pl)
                .pr(pr)
                .gap(6.0)
                .radius(0.0)
                .clip_x(true)
                .active(in_active_path)
                .a11y_selected(is_single_selected || check_state == CheckIndicatorState::Checked)
                .expanded(!is_leaf && in_active_path)
                .disabled(row_disabled)
                .focusable(false)
                .focus_ring_width(0.0)
                .preserve_focus_on_press(true);

            if let Some(p) = prefix_el {
                row_builder = row_builder.child(p);
            }
            row_builder = row_builder.child(label_el);
            if !is_leaf {
                row_builder = row_builder.child(
                    ElIcon::new(&ARROW_RIGHT)
                        .size(12.0)
                        .color(if row_disabled {
                            theme.text_color_disabled
                        } else if in_active_path {
                            theme.primary.base
                        } else {
                            theme.text_color_secondary
                        })
                        .build(cx),
                );
            }

            let mut row_el = row_builder.build(theme);
            if !row_disabled {
                let st_h = store.clone();
                let sc_h = scope.clone();
                let hk_h = hover_key.clone();
                let rk_h = row_key.clone();
                let expand_on_hover = cfg.expand_trigger == CascaderExpandTrigger::Hover && !is_leaf;
                let on_exp_h = Rc::clone(&on_expand);
                let path_h = node_path.clone();
                row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(
                    move |_, inside, tx| {
                        st_h.update_in_place_silent(
                            &sc_h,
                            &hk_h,
                            CascaderHoverState::default,
                            |h| {
                                if inside {
                                    h.hovered_row = Some(rk_h.clone());
                                } else if h.hovered_row.as_deref() == Some(rk_h.as_str()) {
                                    h.hovered_row = None;
                                }
                            },
                        );
                        if inside && expand_on_hover {
                            on_exp_h(path_h.clone(), tx);
                        } else {
                            tx.live_only();
                        }
                    },
                ));

                let on_exp_c = Rc::clone(&on_expand);
                let on_sel_c = Rc::clone(&on_select);
                let path_c = node_path.clone();
                let check_on_click = cfg.check_on_click_node;
                let multiple = cfg.multiple;
                let check_strictly = cfg.check_strictly;
                row_el = row_el.on_press(TxHandler::from_erased(move |s, tx| {
                    if is_leaf {
                        on_sel_c(s, path_c.clone(), true, tx);
                    } else {
                        on_exp_c(path_c.clone(), tx);
                        if check_on_click && (multiple || check_strictly) {
                            on_sel_c(s, path_c.clone(), false, tx);
                        }
                    }
                }));
            }

            rows_col = rows_col.child(cfg.parts.apply_part(CascaderPart::OptionRow, row_el, theme));
        }

        let mut col_el = col()
            .key(format!("{}/col-{d}", cfg.panel_key))
            .min_w(cfg.column_min_width)
            .h(cfg.menu_height)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(rows_col);
        if !is_last_col {
            col_el = col_el
                .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_light)
                .border_layout();
        }
        cols.push(cfg.parts.apply_part(CascaderPart::Column, col_el, theme));
    }

    let mut root = row()
        .key(format!("{}/panel", cfg.panel_key))
        .radius(theme.border_radius_base)
        .fill(theme.bg_color_overlay)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .children(cols);
    if cfg.border {
        root = root.border(1.0, theme.border_color_light).border_layout();
    }
    cfg.parts.apply_part(CascaderPart::Panel, root, theme)
}

// ---------------------------------------------------------------------------
// Cascader
// ---------------------------------------------------------------------------

/// Official Element Plus `2.14.10` `Cascader` (`<el-cascader>`).
pub struct Cascader {
    key: String,
    options: Vec<CascaderNode>,
    value: Option<Vec<String>>,
    default_value: Vec<String>,
    values: Option<Vec<Vec<String>>>,
    default_values: Vec<Vec<String>>,
    expand_trigger: CascaderExpandTrigger,
    multiple: bool,
    check_strictly: bool,
    show_checked_strategy: CascaderCheckedStrategy,
    show_all_levels: bool,
    separator: String,
    collapse_tags: bool,
    max_collapse_tags: usize,
    collapse_tags_tooltip: bool,
    clearable: bool,
    clear_icon: Option<IconSource>,
    filterable: bool,
    filter_method: Option<CascaderFilterFn>,
    fit_input_width: bool,
    popper_width: Option<f32>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    placeholder: Option<String>,
    empty_text: Option<String>,
    no_match_text: Option<String>,
    placement: Placement,
    open: Option<bool>,
    on_open_change: Option<OpenChangeFn>,
    show_prefix: bool,
    check_on_click_node: bool,
    width: Option<f32>,
    header: Option<Slot>,
    footer: Option<Slot>,
    render_label: Option<CascaderLabelFn>,
    parts: PartModifiers<CascaderPart>,
    on_change: Option<CascaderChangeFn>,
    on_multi_change: Option<CascaderMultiChangeFn>,
    on_clear: Option<TxHandler>,
}

impl Cascader {
    /// Creates a new [`Cascader`] keyed at `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            options: Vec::new(),
            value: None,
            default_value: Vec::new(),
            values: None,
            default_values: Vec::new(),
            expand_trigger: CascaderExpandTrigger::Click,
            multiple: false,
            check_strictly: false,
            show_checked_strategy: CascaderCheckedStrategy::Child,
            show_all_levels: true,
            separator: CASCADER_DEFAULT_SEPARATOR.to_owned(),
            collapse_tags: false,
            max_collapse_tags: 1,
            collapse_tags_tooltip: false,
            clearable: false,
            clear_icon: None,
            filterable: false,
            filter_method: None,
            fit_input_width: false,
            popper_width: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            placeholder: None,
            empty_text: None,
            no_match_text: None,
            placement: Placement::BottomStart,
            open: None,
            on_open_change: None,
            show_prefix: true,
            check_on_click_node: false,
            width: Some(240.0),
            header: None,
            footer: None,
            render_label: None,
            parts: PartModifiers::new(),
            on_change: None,
            on_multi_change: None,
            on_clear: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn options(mut self, options: Vec<CascaderNode>) -> Self {
        self.options = options;
        self
    }

    pub fn value(mut self, path: Vec<String>) -> Self {
        self.value = Some(path);
        self
    }

    pub fn default_value(mut self, path: Vec<String>) -> Self {
        self.default_value = path;
        self
    }

    pub fn values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.values = Some(paths);
        self
    }

    pub fn default_values(mut self, paths: Vec<Vec<String>>) -> Self {
        self.default_values = paths;
        self
    }

    pub fn expand_trigger(mut self, trigger: CascaderExpandTrigger) -> Self {
        self.expand_trigger = trigger;
        self
    }

    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn check_strictly(mut self, strictly: bool) -> Self {
        self.check_strictly = strictly;
        self
    }

    pub fn show_checked_strategy(mut self, strategy: CascaderCheckedStrategy) -> Self {
        self.show_checked_strategy = strategy;
        self
    }

    pub fn show_all_levels(mut self, show: bool) -> Self {
        self.show_all_levels = show;
        self
    }

    pub fn separator(mut self, sep: impl Into<String>) -> Self {
        self.separator = sep.into();
        self
    }

    pub fn collapse_tags(mut self, collapse: bool) -> Self {
        self.collapse_tags = collapse;
        self
    }

    pub fn max_collapse_tags(mut self, max: usize) -> Self {
        self.max_collapse_tags = max.max(1);
        self
    }

    pub fn collapse_tags_tooltip(mut self, enabled: bool) -> Self {
        self.collapse_tags_tooltip = enabled;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    pub fn clear_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.clear_icon = Some(icon.into());
        self
    }

    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    pub fn filter_method(
        mut self,
        f: impl Fn(&[String], &[String], &str) -> bool + 'static,
    ) -> Self {
        self.filter_method = Some(Rc::new(f));
        self
    }

    pub fn fit_input_width(mut self, fit: bool) -> Self {
        self.fit_input_width = fit;
        self
    }

    pub fn popper_width(mut self, width: f32) -> Self {
        self.popper_width = Some(width.max(120.0));
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    pub fn no_match_text(mut self, text: impl Into<String>) -> Self {
        self.no_match_text = Some(text.into());
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    pub fn show_prefix(mut self, show: bool) -> Self {
        self.show_prefix = show;
        self
    }

    pub fn check_on_click_node(mut self, enabled: bool) -> Self {
        self.check_on_click_node = enabled;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(100.0));
        self
    }

    pub fn header(mut self, slot: impl Into<Slot>) -> Self {
        self.header = Some(slot.into());
        self
    }

    pub fn footer(mut self, slot: impl Into<Slot>) -> Self {
        self.footer = Some(slot.into());
        self
    }

    pub fn render_label(mut self, f: impl Fn(&CascaderNode, bool, &UiCtx) -> El + 'static) -> Self {
        self.render_label = Some(Rc::new(f));
        self
    }

    pub fn part_modifier(
        mut self,
        part: CascaderPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<CascaderPart>) -> Self {
        self.parts = parts;
        self
    }

    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, path, tx| {
            f(s.downcast::<S>(), path, tx);
        }));
        self
    }

    pub fn on_change_any(mut self, f: impl Fn(&[String], &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, path, tx| f(path, tx)));
        self
    }

    pub fn on_change_erased(mut self, f: CascaderChangeFn) -> Self {
        self.on_change = Some(f);
        self
    }

    pub fn on_multi_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[Vec<String>], &mut Tx) + 'static,
    ) -> Self {
        self.on_multi_change = Some(Rc::new(move |s, paths, tx| {
            f(s.downcast::<S>(), paths, tx);
        }));
        self
    }

    pub fn on_multi_change_any(mut self, f: impl Fn(&[Vec<String>], &mut Tx) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |_, paths, tx| f(paths, tx)));
        self
    }

    pub fn on_multi_change_erased(mut self, f: CascaderMultiChangeFn) -> Self {
        self.on_multi_change = Some(f);
        self
    }

    pub fn on_clear(mut self, handler: TxHandler) -> Self {
        self.on_clear = Some(handler);
        self
    }

    /// Builds the `Cascader` trigger and emits its floating popup when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let opts: Rc<[CascaderNode]> = self.options.into();
        let size = self.size.unwrap_or(theme.component_size);
        let min_h = theme.size_height(size);
        let pad_x = FieldChrome::default_pad_x(size);
        let font = match size {
            ComponentSize::Large => theme.font_base(),
            ComponentSize::Default => theme.font_base(),
            ComponentSize::Small => theme.font_extra_small(),
        };

        let loc = &cx.locale().cascader;
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| loc.placeholder.clone());
        let empty_text = self.empty_text.unwrap_or_else(|| loc.no_data.clone());
        let no_match_text = self.no_match_text.unwrap_or_else(|| loc.no_match.clone());

        let open_controlled = self.open.is_some();
        let single_controlled = self.value.is_some();
        let multi_controlled = self.values.is_some();

        let state = store.get_or_insert_with(&scope, &key, || CascaderRuntimeState {
            open: false,
            single_value: self.default_value.clone(),
            multi_values: self.default_values.clone(),
            active_path: resolve_initial_active_path(
                &opts,
                self.multiple,
                self.value.as_deref().unwrap_or(&self.default_value),
                self.values.as_deref().unwrap_or(&self.default_values),
            ),
            search_query: String::new(),
        });

        let is_open = !self.disabled && self.open.unwrap_or(state.open);
        let cur_single = self.value.unwrap_or_else(|| state.single_value.clone());
        let cur_multi = self.values.unwrap_or_else(|| state.multi_values.clone());
        let cur_multi_snap = cur_multi.clone();
        let active_path = state.active_path;
        let search_query = state.search_query;

        let visible_multi = if self.multiple {
            visible_checked_paths(
                &opts,
                &cur_multi,
                self.show_checked_strategy,
                self.check_strictly,
            )
        } else {
            Vec::new()
        };
        let has_value = if self.multiple {
            !visible_multi.is_empty()
        } else {
            !cur_single.is_empty()
        };

        let set_open_fn: Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)> = {
            let st_o = store.clone();
            let sc_o = scope.clone();
            let k_o = key.clone();
            let opts_o = Rc::clone(&opts);
            let on_oc = self.on_open_change.clone();
            let multiple = self.multiple;
            let cur_s = cur_single.clone();
            let cur_m = cur_multi.clone();
            Rc::new(move |s, next_open, tx| {
                st_o.update(&sc_o, &k_o, CascaderRuntimeState::default, |st| {
                    if !open_controlled {
                        st.open = next_open;
                    }
                    if next_open {
                        if st.active_path.is_empty() {
                            st.active_path =
                                resolve_initial_active_path(&opts_o, multiple, &cur_s, &cur_m);
                        }
                    } else {
                        st.search_query.clear();
                    }
                });
                if let Some(cb) = &on_oc {
                    cb(s, next_open, tx);
                }
            })
        };

        let clear_handler: TxHandler = {
            let st_c = store.clone();
            let sc_c = scope.clone();
            let k_c = key.clone();
            let multiple = self.multiple;
            let on_change_cb = self.on_change.clone();
            let on_multi_cb = self.on_multi_change.clone();
            let on_clr = self.on_clear.clone();
            TxHandler::from_erased(move |mut s, tx| {
                st_c.update(&sc_c, &k_c, CascaderRuntimeState::default, |st| {
                    if multiple && !multi_controlled {
                        st.multi_values.clear();
                    } else if !multiple && !single_controlled {
                        st.single_value.clear();
                    }
                    st.active_path.clear();
                    st.search_query.clear();
                });
                if multiple {
                    if let Some(cb) = &on_multi_cb {
                        cb(s.reborrow(), &[], tx);
                    }
                } else if let Some(cb) = &on_change_cb {
                    cb(s.reborrow(), &[], tx);
                }
                if let Some(h) = &on_clr {
                    h.call(s, tx);
                }
            })
        };

        // Trigger content (single text or multi SelectionTags)
        let content_el: El = if self.multiple && !visible_multi.is_empty() {
            let tag_h = match size {
                ComponentSize::Large => 24.0,
                ComponentSize::Default => 24.0,
                ComponentSize::Small => 20.0,
            };
            let tag_gap = match size {
                ComponentSize::Small => 4.0,
                _ => 6.0,
            };
            let shown_len = if self.collapse_tags {
                self.max_collapse_tags.min(visible_multi.len())
            } else {
                visible_multi.len()
            };
            let mut tags_row = row().flex_wrap().grow(1.0).min_w(0.0).gap(tag_gap).center_y();

            for (idx, path) in visible_multi.iter().take(shown_len).enumerate() {
                let lbls = labels_for_path(&opts, path);
                let tag_lbl = format_path_label(&lbls, self.show_all_levels, &self.separator);
                let st_r = store.clone();
                let sc_r = scope.clone();
                let k_r = key.clone();
                let opts_r = Rc::clone(&opts);
                let path_r = path.clone();
                let check_strictly = self.check_strictly;
                let on_multi_cb = self.on_multi_change.clone();
                let multi_snap_r = cur_multi_snap.clone();
                let chip = SelectionTag::new(tag_lbl)
                    .key(format!("{key}/tag-{idx}"))
                    .close_key(format!("{key}/tag-{idx}-x"))
                    .height(tag_h)
                    .disabled(self.disabled)
                    .on_close(TxHandler::from_erased(move |s, tx| {
                        let base = if multi_controlled {
                            multi_snap_r.clone()
                        } else {
                            st_r.get::<CascaderRuntimeState>(&sc_r, &k_r)
                                .map(|st| st.multi_values)
                                .unwrap_or_default()
                        };
                        let next = remove_visible_path(&opts_r, &base, &path_r, check_strictly);
                        if !multi_controlled {
                            st_r.update(&sc_r, &k_r, CascaderRuntimeState::default, |st| {
                                st.multi_values = next.clone();
                            });
                        }
                        if let Some(cb) = &on_multi_cb {
                            cb(s, &next, tx);
                        }
                    }))
                    .build(cx);
                tags_row = tags_row.child(self.parts.apply_part(CascaderPart::Tag, chip, theme));
            }

            if self.collapse_tags && visible_multi.len() > shown_len {
                let overflow_count = visible_multi.len() - shown_len;
                let pill = SelectionOverflowTag::new(overflow_count)
                    .key(format!("{key}/tag-overflow"))
                    .height(tag_h)
                    .build(cx);
                let pill = if self.collapse_tags_tooltip && !self.disabled {
                    let hidden_txt = visible_multi
                        .iter()
                        .skip(shown_len)
                        .map(|p| {
                            let ls = labels_for_path(&opts, p);
                            format_path_label(&ls, self.show_all_levels, &self.separator)
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    Tooltip::new(hidden_txt, pill)
                        .key(format!("{key}/collapse-tip"))
                        .placement(Placement::Bottom)
                        .build(cx)
                } else {
                    pill
                };
                tags_row = tags_row.child(pill);
            }
            tags_row
        } else if !self.multiple && !cur_single.is_empty() {
            let lbls = labels_for_path(&opts, &cur_single);
            let display = format_path_label(&lbls, self.show_all_levels, &self.separator);
            text(display)
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .clip_x()
                .font(font)
                .color(if self.disabled {
                    theme.disabled_text_color
                } else {
                    theme.text_color_regular
                })
        } else {
            text(placeholder.clone())
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .clip_x()
                .font(font)
                .color(theme.text_color_placeholder)
        };

        let mut suffix = row().gap(4.0).center_y().shrink_by(0.0);
        if self.clearable && has_value && !self.disabled {
            let mut clr = FieldClearButton::new(
                format!("{key}/clear"),
                cx.locale().common.clear.clone(),
            )
            .preserve_focus_on_press(true)
            .on_press(clear_handler);
            if let Some(ic) = self.clear_icon {
                clr = clr.icon(ic);
            }
            suffix = suffix.child(clr.build(cx));
        } else {
            let arrow_el = ElIcon::new(&ARROW_DOWN)
                .size(14.0)
                .color(if self.disabled {
                    theme.disabled_text_color
                } else {
                    theme.text_color_placeholder
                })
                .build(cx)
                .rotate(if is_open { 180.0 } else { 0.0 });
            suffix = suffix.child(arrow_el);
        }

        let mut trig = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(placeholder)
            .expanded(is_open)
            .min_h(min_h)
            .py(if self.multiple && has_value { 3.0 } else { 0.0 })
            .px(pad_x)
            .gap(6.0)
            .center_y()
            .cursor(if self.disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(content_el)
            .child(suffix);

        trig = if let Some(w) = self.width {
            trig.w(w)
        } else {
            trig.w_fit().min_w(180.0)
        };

        if !self.disabled {
            let toggle_open = Rc::clone(&set_open_fn);
            trig = trig.on_press(TxHandler::from_erased(move |s, tx| {
                toggle_open(s, !is_open, tx);
            }));

            let key_open = Rc::clone(&set_open_fn);
            trig = trig.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || ev.mods.logo {
                    return false;
                }
                let opens = matches!(ev.key, Key::Enter | Key::Down)
                    || matches!(&ev.key, Key::Text(t) if t == " ");
                if opens && !is_open {
                    key_open(s, true, tx);
                    return true;
                }
                if ev.key == Key::Escape && is_open {
                    key_open(s, false, tx);
                    return true;
                }
                false
            }));
        }

        let styled_trig = FieldChrome::new(&key)
            .variant(self.variant)
            .size(size)
            .status(self.status)
            .disabled(self.disabled)
            .focused_opt(is_open.then_some(true))
            .track_focus_within(true)
            .apply(trig, cx);
        let styled_trig =
            PopperFrame::attach_trigger_width_observer(styled_trig, cx, &trigger_key, is_open);
        let styled_trig = self
            .parts
            .apply_part(CascaderPart::Trigger, styled_trig, theme);

        // Emit floating popup when open
        if is_open {
            let close_h = {
                let fn_c = Rc::clone(&set_open_fn);
                TxHandler::from_erased(move |s, tx| fn_c(s, false, tx))
            };
            PopupDismiss::new(format!("{key}/scrim"), close_h.clone())
                .protect_popup(popup_key.clone())
                .protect_trigger(trigger_key.clone())
                .push(cx);

            let mut popup_children: Vec<El> = Vec::new();
            if self.filterable {
                let st_q = store.clone();
                let sc_q = scope.clone();
                let k_q = key.clone();
                let st_bk = store.clone();
                let sc_bk = scope.clone();
                let k_bk = key.clone();
                let st_clr = store.clone();
                let sc_clr = scope.clone();
                let k_clr = key.clone();
                let search_el = PopupSearchBox::new(
                    format!("{key}/search"),
                    search_query.clone(),
                    cx.locale().common.search.clone(),
                )
                .label(cx.locale().common.search.clone())
                .on_key(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
                    if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || ev.mods.logo {
                        return false;
                    }
                    match &ev.key {
                        Key::Text(t) => {
                            st_q.update(&sc_q, &k_q, CascaderRuntimeState::default, |st| {
                                st.search_query.push_str(t);
                            });
                            tx.instant();
                            true
                        }
                        Key::Backspace => {
                            let mut changed = false;
                            st_bk.update(&sc_bk, &k_bk, CascaderRuntimeState::default, |st| {
                                if st.search_query.pop().is_some() {
                                    changed = true;
                                }
                            });
                            if changed {
                                tx.instant();
                            } else {
                                tx.live_only();
                            }
                            true
                        }
                        _ => false,
                    }
                }))
                .on_clear(TxHandler::from_erased(move |_, tx| {
                    st_clr.update(&sc_clr, &k_clr, CascaderRuntimeState::default, |st| {
                        st.search_query.clear();
                    });
                    tx.instant();
                }))
                .on_escape(close_h.clone())
                .build(cx);
                let search_wrap = el()
                    .w_full()
                    .padding(6.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_light)
                    .border_layout()
                    .child(self.parts.apply_part(CascaderPart::SearchInput, search_el, theme));
                popup_children.push(search_wrap);
            }

            if let Some(ref hdr) = self.header {
                let hdr_el = el()
                    .key(format!("{key}/header"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_light)
                    .border_layout()
                    .child(hdr.render_styled(cx, theme.font_base(), theme.text_color_regular));
                popup_children.push(self.parts.apply_part(CascaderPart::Header, hdr_el, theme));
            }

            let show_suggestions = self.filterable && !search_query.trim().is_empty();
            if show_suggestions {
                let mut candidates = Vec::new();
                collect_all_suggestion_paths(
                    &opts,
                    &[],
                    &[],
                    false,
                    !self.check_strictly,
                    &mut candidates,
                );
                let q_lower = search_query.trim().to_lowercase();
                let filter_fn = self.filter_method.clone();
                let matches: Vec<(Vec<String>, Vec<String>, bool)> = candidates
                    .into_iter()
                    .filter(|(vp, lp, _)| {
                        if let Some(ref f) = filter_fn {
                            f(vp, lp, search_query.trim())
                        } else {
                            lp.iter().any(|l| l.to_lowercase().contains(&q_lower))
                        }
                    })
                    .collect();

                if matches.is_empty() {
                    let empty = el()
                        .key(format!("{key}/no-match"))
                        .w_full()
                        .h(68.0)
                        .center()
                        .child(
                            text(no_match_text)
                                .font(theme.font_base())
                                .color(theme.text_color_placeholder),
                        );
                    popup_children.push(self.parts.apply_part(CascaderPart::Empty, empty, theme));
                } else {
                    let mut list_col = col().w_full().py(6.0);
                    let sep = self.separator.clone();
                    for (idx, (vp, lp, dis)) in matches.into_iter().enumerate() {
                        let is_checked = if self.multiple {
                            cur_multi.iter().any(|p| p == &vp)
                        } else {
                            cur_single == vp
                        };
                        let label_txt = lp.join(&sep);
                        let pal = MenuRowPalette::option(theme, is_checked, dis);
                        let mut ts = theme.font_base();
                        if is_checked {
                            ts = TextStyle::new(ts.size, 700.0).lh(ts.line_height);
                        }
                        let mut mr = MenuRow::new(format!("{key}/suggest-{idx}"), pal)
                            .role("option")
                            .label(label_txt.clone())
                            .height(CASCADER_ITEM_HEIGHT)
                            .px(15.0)
                            .gap(8.0)
                            .radius(0.0)
                            .justify_between(true)
                            .clip_x(true)
                            .a11y_selected(is_checked)
                            .disabled(dis)
                            .focusable(false)
                            .focus_ring_width(0.0)
                            .preserve_focus_on_press(true)
                            .child(
                                text(label_txt)
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .truncate()
                                    .clip_x()
                                    .font(ts)
                                    .color(pal.fg),
                            );
                        if is_checked {
                            mr = mr.child(
                                ElIcon::new(&CHECK)
                                    .size(14.0)
                                    .color(theme.primary.base)
                                    .build(cx),
                            );
                        }
                        let mut row_el = mr.build(theme);
                        if !dis {
                            let st_s = store.clone();
                            let sc_s = scope.clone();
                            let k_s = key.clone();
                            let opts_s = Rc::clone(&opts);
                            let multiple = self.multiple;
                            let check_strictly = self.check_strictly;
                            let on_change_cb = self.on_change.clone();
                            let on_multi_cb = self.on_multi_change.clone();
                            let on_close_sel = Rc::clone(&set_open_fn);
                            let multi_snap_s = cur_multi_snap.clone();
                            row_el = row_el.on_press(TxHandler::from_erased(move |mut s, tx| {
                                if multiple {
                                    let base = if multi_controlled {
                                        multi_snap_s.clone()
                                    } else {
                                        st_s.get::<CascaderRuntimeState>(&sc_s, &k_s)
                                            .map(|st| st.multi_values)
                                            .unwrap_or_default()
                                    };
                                    let next =
                                        toggle_multi_path(&opts_s, &base, &vp, check_strictly);
                                    if !multi_controlled {
                                        st_s.update(
                                            &sc_s,
                                            &k_s,
                                            CascaderRuntimeState::default,
                                            |st| {
                                                st.multi_values = next.clone();
                                            },
                                        );
                                    }
                                    if let Some(cb) = &on_multi_cb {
                                        cb(s.reborrow(), &next, tx);
                                    }
                                } else {
                                    if !single_controlled {
                                        st_s.update(
                                            &sc_s,
                                            &k_s,
                                            CascaderRuntimeState::default,
                                            |st| {
                                                st.single_value = vp.clone();
                                            },
                                        );
                                    }
                                    if let Some(cb) = &on_change_cb {
                                        cb(s.reborrow(), &vp, tx);
                                    }
                                    on_close_sel(s, false, tx);
                                }
                            }));
                        }
                        list_col = list_col.child(
                            self.parts.apply_part(CascaderPart::OptionRow, row_el, theme),
                        );
                    }
                    let scroll_wrap = col()
                        .w_full()
                        .max_h(CASCADER_MENU_HEIGHT)
                        .scroll(ScrollSpec {
                            stick_bottom: false,
                        })
                        .child(list_col);
                    popup_children.push(scroll_wrap);
                }
            } else {
                let panel_cfg = PanelRenderConfig {
                    panel_key: format!("{key}/inner"),
                    options: Rc::clone(&opts),
                    expand_trigger: self.expand_trigger,
                    multiple: self.multiple,
                    check_strictly: self.check_strictly,
                    show_prefix: self.show_prefix,
                    check_on_click_node: self.check_on_click_node,
                    disabled: false,
                    border: false,
                    menu_height: CASCADER_MENU_HEIGHT,
                    column_min_width: CASCADER_MENU_MIN_WIDTH,
                    empty_text,
                    render_label: self.render_label,
                    parts: self.parts.clone(),
                };
                let on_expand: Rc<dyn Fn(Vec<String>, &mut Tx)> = {
                    let st_e = store.clone();
                    let sc_e = scope.clone();
                    let k_e = key.clone();
                    Rc::new(move |next_path, tx| {
                        let mut changed = false;
                        st_e.update(&sc_e, &k_e, CascaderRuntimeState::default, |st| {
                            if st.active_path != next_path {
                                st.active_path = next_path;
                                changed = true;
                            }
                        });
                        if changed {
                            tx.instant();
                        } else {
                            tx.live_only();
                        }
                    })
                };
                let on_select: Rc<dyn Fn(StateAccess<'_>, Vec<String>, bool, &mut Tx)> = {
                    let st_s = store.clone();
                    let sc_s = scope.clone();
                    let k_s = key.clone();
                    let opts_s = Rc::clone(&opts);
                    let multiple = self.multiple;
                    let check_strictly = self.check_strictly;
                    let on_change_cb = self.on_change.clone();
                    let on_multi_cb = self.on_multi_change.clone();
                    let on_close_sel = Rc::clone(&set_open_fn);
                    let multi_snap_p = cur_multi_snap.clone();
                    Rc::new(move |mut s, path, is_leaf, tx| {
                        if multiple {
                            let base = if multi_controlled {
                                multi_snap_p.clone()
                            } else {
                                st_s.get::<CascaderRuntimeState>(&sc_s, &k_s)
                                    .map(|st| st.multi_values)
                                    .unwrap_or_default()
                            };
                            let next = toggle_multi_path(&opts_s, &base, &path, check_strictly);
                            if !multi_controlled {
                                st_s.update(&sc_s, &k_s, CascaderRuntimeState::default, |st| {
                                    st.multi_values = next.clone();
                                });
                            }
                            if let Some(cb) = &on_multi_cb {
                                cb(s.reborrow(), &next, tx);
                            }
                        } else {
                            if !single_controlled {
                                st_s.update(&sc_s, &k_s, CascaderRuntimeState::default, |st| {
                                    st.single_value = path.clone();
                                });
                            }
                            if let Some(cb) = &on_change_cb {
                                cb(s.reborrow(), &path, tx);
                            }
                            if is_leaf {
                                on_close_sel(s, false, tx);
                            }
                        }
                    })
                };
                popup_children.push(build_panel_columns(
                    &panel_cfg,
                    &cur_single,
                    &cur_multi,
                    &active_path,
                    on_expand,
                    on_select,
                    cx,
                ));
            }

            if let Some(ref ftr) = self.footer {
                let ftr_el = el()
                    .key(format!("{key}/footer"))
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_light)
                    .border_layout()
                    .child(ftr.render_styled(cx, theme.font_base(), theme.text_color_regular));
                popup_children.push(self.parts.apply_part(CascaderPart::Footer, ftr_el, theme));
            }

            let width_mode = if let Some(pw) = self.popper_width {
                PopupWidthMode::Fixed(pw)
            } else if self.fit_input_width && show_suggestions {
                PopupWidthMode::MatchTrigger
            } else {
                PopupWidthMode::MinTrigger
            };

            let pop_card = PopperFrame::new(popup_key, trigger_key)
                .role("listbox")
                .placement(self.placement)
                .gap(4.0)
                .padding(0.0)
                .child_gap(0.0)
                .width_mode(width_mode)
                .fallback_width(self.width.unwrap_or(CASCADER_MENU_MIN_WIDTH))
                .instant_hover(true)
                .swallow_press(true)
                .on_close(close_h)
                .children(popup_children)
                .build(cx);
            cx.push_popup(self.parts.apply_part(CascaderPart::Popup, pop_card, theme));
        }

        let root = el().key(key).w_fit().child(styled_trig);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, col, el};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn sample_tree() -> Vec<CascaderNode> {
        vec![
            CascaderNode::new("guide", "Guide")
                .child(
                    CascaderNode::new("disciplines", "Disciplines")
                        .child(CascaderNode::new("consistency", "Consistency"))
                        .child(CascaderNode::new("feedback", "Feedback")),
                )
                .child(
                    CascaderNode::new("navigation", "Navigation")
                        .child(CascaderNode::new("side", "Side Nav")),
                ),
            CascaderNode::new("disabled-root", "Disabled")
                .disabled(true)
                .child(CascaderNode::new("hidden", "Hidden")),
            CascaderNode::new("resource", "Resource")
                .child(CascaderNode::new("docs", "Docs")),
        ]
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    #[test]
    fn tree_helpers_handle_strict_parent_strategy_and_labels() {
        let opts = sample_tree();
        let all_disc = vec![
            vec!["guide".into(), "disciplines".into(), "consistency".into()],
            vec!["guide".into(), "disciplines".into(), "feedback".into()],
        ];
        let disc = find_node_by_path(&opts, &["guide".into(), "disciplines".into()]).unwrap();
        assert_eq!(
            node_check_state(disc, &["guide".into(), "disciplines".into()], &all_disc, false),
            CheckIndicatorState::Checked
        );
        assert_eq!(
            node_check_state(
                disc,
                &["guide".into(), "disciplines".into()],
                &all_disc[..1],
                false
            ),
            CheckIndicatorState::Indeterminate
        );
        assert_eq!(
            node_check_state(disc, &["guide".into(), "disciplines".into()], &all_disc, true),
            CheckIndicatorState::Unchecked
        );

        let vis_parent =
            visible_checked_paths(&opts, &all_disc, CascaderCheckedStrategy::Parent, false);
        assert_eq!(vis_parent, vec![vec!["guide".to_owned(), "disciplines".to_owned()]]);

        let lbls = labels_for_path(&opts, &all_disc[0]);
        assert_eq!(
            format_path_label(&lbls, true, CASCADER_DEFAULT_SEPARATOR),
            "Guide / Disciplines / Consistency"
        );
        assert_eq!(format_path_label(&lbls, false, CASCADER_DEFAULT_SEPARATOR), "Consistency");
    }

    #[test]
    fn single_click_expand_select_clear_and_zero_fps_idle() {
        #[derive(Default)]
        struct State {
            last_path: Vec<String>,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let body = col()
                .padding(16.0)
                .gap(12.0)
                .child(
                    Cascader::new("cas")
                        .options(sample_tree())
                        .clearable(true)
                        .on_change(|st: &mut State, path, _| st.last_path = path.to_vec())
                        .build(&ui_cx),
                )
                .child(el().key("outside").w(40.0).h(20.0));
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (640.0, 420.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(!rt.frame(0.016), "closed cascader must stay 0 FPS idle");

        click_key(&mut rt, "cas/trigger");
        assert!(has_key(&rt, "cas/popup"));
        for _ in 0..40 {
            if !rt.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "open settled cascader must stay 0 FPS idle"
        );

        // Disabled root node must not expand.
        click_key(&mut rt, "cas/inner/row-0-1");
        assert!(!has_key(&rt, "cas/inner/col-1"));

        // Expand Guide -> Disciplines -> Consistency
        click_key(&mut rt, "cas/inner/row-0-0");
        assert!(has_key(&rt, "cas/inner/col-1"));
        click_key(&mut rt, "cas/inner/row-1-0");
        assert!(has_key(&rt, "cas/inner/col-2"));
        click_key(&mut rt, "cas/inner/row-2-0");

        assert_eq!(
            rt.state.last_path,
            vec!["guide", "disciplines", "consistency"]
        );
        assert!(!has_key(&rt, "cas/popup"), "single leaf select closes popup");
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.text.as_deref() == Some("Guide / Disciplines / Consistency"))
        );

        // Clear via FieldClearButton
        click_key(&mut rt, "cas/clear");
        assert!(rt.state.last_path.is_empty());
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("Select")));
    }

    #[test]
    fn multiple_collapse_tags_filterable_and_panel_isolation() {
        #[derive(Default)]
        struct State {
            multi: Vec<Vec<String>>,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::zh_cn(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let body = col()
                .padding(16.0)
                .gap(12.0)
                .child(
                    Cascader::new("mc")
                        .options(sample_tree())
                        .multiple(true)
                        .collapse_tags(true)
                        .max_collapse_tags(1)
                        .filterable(true)
                        .default_values(vec![
                            vec!["guide".into(), "disciplines".into(), "consistency".into()],
                            vec!["guide".into(), "disciplines".into(), "feedback".into()],
                        ])
                        .on_multi_change(|st: &mut State, paths, _| st.multi = paths.to_vec())
                        .build(&ui_cx),
                )
                .child(
                    Cascader::new("zh-empty")
                        .options(sample_tree())
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (640.0, 480.0), Env::new(true, 1.0));
        rt.frame(0.0);

        // zh-CN lazy placeholder
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("请选择")));
        // Collapsed tag pill shows "+1 ..."
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("+1 ...")));

        // Open filterable cascader and type query matching "Docs"
        click_key(&mut rt, "mc/trigger");
        click_key(&mut rt, "mc/search");
        for ch in ["d", "o", "c", "s"] {
            rt.key(KeyEvent::from(Key::Text(ch.into())));
            rt.frame(0.016);
        }
        assert!(has_key(&rt, "mc/suggest-0"));
        click_key(&mut rt, "mc/suggest-0");
        assert_eq!(rt.state.multi.len(), 3);

        // Typing unmatched query shows zh-CN no_match
        rt.key(KeyEvent::from(Key::Text("z".into())));
        rt.frame(0.016);
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("无匹配数据")));

        // Escape closes popup
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "mc/popup"));
    }

    #[test]
    fn standalone_panel_supports_hover_expand_and_check_strictly() {
        #[derive(Default)]
        struct State {
            selected: Vec<String>,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let body = col().padding(16.0).child(
                CascaderPanel::new("pnl")
                    .options(sample_tree())
                    .expand_trigger(CascaderExpandTrigger::Hover)
                    .check_strictly(true)
                    .on_change(|st: &mut State, path, _| st.selected = path.to_vec())
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (640.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let (x, y) = rt.find("pnl/row-0-0").expect("Guide row");
        rt.pointer_move(x, y);
        rt.frame(0.016);
        assert!(has_key(&rt, "pnl/col-1"));

        // Selecting radio prefix selects non-leaf node directly in check_strictly mode.
        click_key(&mut rt, "pnl/prefix-0-0");
        assert_eq!(rt.state.selected, vec!["guide"]);
    }
}
