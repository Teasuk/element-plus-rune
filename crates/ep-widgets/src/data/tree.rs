//! Element Plus `2.14.10` `Tree` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/tree/` and
//! `.ref/element-plus/packages/theme-chalk/src/tree.scss`.
//!
//! Built strictly on [`ep_primitives`]:
//! - [`MenuRow`] + [`MenuRowPalette`] (`Anim::INSTANT`, `Spring::NONE`) for crisp zero-ghosting
//!   row hover and keyboard focus.
//! - `.aria_disabled(true)` (never `.disabled(true)`) on disabled tree rows so expand chevrons
//!   remain clickable.
//! - [`CheckIndicator`] + [`CheckIndicatorHover`] for tri-state checkboxes.
//! - Instance-isolated [`WidgetStore`] state (zero `thread_local!`, 0 FPS idle).

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, StateAccess, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::CARET_RIGHT;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, IconSource, MenuRow, MenuRowPalette,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;

/// Default horizontal indentation step per tree depth level (`tree.ts`: `indent = 18`).
pub const DEFAULT_INDENT: f32 = 18.0;
/// Default tree row height (`common/var.scss`: `--el-tree-node-content-height: 26px`).
pub const DEFAULT_NODE_HEIGHT: f32 = 26.0;
/// Default expand chevron glyph size (`tree.scss`: `font-size: 12px`).
pub const DEFAULT_EXPAND_ICON_SIZE: f32 = 12.0;

const EXPAND_ICON_PAD: f32 = 6.0;
const EXPAND_HITBOX_SIZE: f32 = DEFAULT_EXPAND_ICON_SIZE + EXPAND_ICON_PAD * 2.0;
const CHECKBOX_RIGHT_GAP: f32 = 8.0;
const EMPTY_BLOCK_MIN_HEIGHT: f32 = 60.0;
const DRAG_ACTIVATION_PX: f32 = 4.0;
const DROP_INDICATOR_HEIGHT: f32 = 1.0;

/// Relative insertion position when dropping a dragged tree node onto a target row.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeDropType {
    /// Insert immediately before the target node as a sibling.
    Before,
    /// Insert inside the target node as its last child.
    Inner,
    /// Insert immediately after the target node as a sibling.
    After,
}

impl TreeDropType {
    /// Canonical Element Plus string label (`"before"`, `"inner"`, `"after"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::Inner => "inner",
            Self::After => "after",
        }
    }
}

/// Hierarchical data record rendered by [`Tree`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub key: String,
    pub label: String,
    pub disabled: bool,
    pub is_leaf: Option<bool>,
    pub children: Vec<TreeNode>,
    pub class_tag: Option<String>,
    pub meta: Option<String>,
}

impl TreeNode {
    /// Creates a tree node with the given stable `key` and display `label`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            disabled: false,
            is_leaf: None,
            children: Vec::new(),
            class_tag: None,
            meta: None,
        }
    }

    /// Creates an explicit leaf node (`is_leaf = Some(true)`).
    pub fn leaf(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(key, label).is_leaf(true)
    }

    /// Marks whether this node's checkbox and selection interactions are disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Explicitly marks whether this node is a leaf (primarily for `lazy` trees).
    pub fn is_leaf(mut self, is_leaf: bool) -> Self {
        self.is_leaf = Some(is_leaf);
        self
    }

    /// Replaces the child node list.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// Appends a single child node.
    pub fn child(mut self, child: TreeNode) -> Self {
        self.children.push(child);
        self
    }

    /// Attaches an optional semantic class tag (mirrors Element Plus `props.class`).
    pub fn class_tag(mut self, tag: impl Into<String>) -> Self {
        self.class_tag = Some(tag.into());
        self
    }

    /// Attaches optional domain metadata string.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Resolves whether this node renders as a leaf given `lazy` mode and whether its children
    /// have already been loaded.
    pub fn effective_is_leaf(&self, lazy: bool, loaded: bool) -> bool {
        if let Some(explicit) = self.is_leaf {
            return explicit;
        }
        if lazy && !loaded {
            return false;
        }
        self.children.is_empty()
    }
}

/// Snapshot of checked and half-checked keys passed to `on_check` callbacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeCheckedInfo {
    pub checked_keys: Vec<String>,
    pub half_checked_keys: Vec<String>,
}

/// Computed per-node state passed to [`Tree::render_content`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNodeContext {
    /// 1-based depth matching Element Plus `node.level`.
    pub level: usize,
    pub expanded: bool,
    pub checked: bool,
    pub indeterminate: bool,
    pub is_current: bool,
    pub is_leaf: bool,
    pub disabled: bool,
}

/// State-erased callback fired when an enabled node label is clicked.
pub type TreeNodeClickFn = Rc<dyn Fn(StateAccess<'_>, &TreeNode, &mut Tx)>;
/// State-erased callback fired when a node expands or collapses.
pub type TreeExpandChangeFn = Rc<dyn Fn(StateAccess<'_>, &TreeNode, &mut Tx)>;
/// State-erased callback fired when a node's checked/indeterminate state changes.
pub type TreeCheckChangeFn = Rc<dyn Fn(StateAccess<'_>, &TreeNode, bool, bool, &mut Tx)>;
/// State-erased callback fired when a checkbox toggles, carrying full checked info.
pub type TreeCheckFn = Rc<dyn Fn(StateAccess<'_>, &TreeNode, &TreeCheckedInfo, &mut Tx)>;
/// State-erased callback fired when the current node changes.
pub type TreeCurrentChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&TreeNode>, &mut Tx)>;
/// State-erased callback fired after a valid drag-and-drop operation completes.
pub type TreeDropFn = Rc<dyn Fn(StateAccess<'_>, &str, &str, TreeDropType, &mut Tx)>;
/// Predicate determining whether a node matches the active filter query.
pub type TreeFilterMethodFn = Rc<dyn Fn(&str, &TreeNode) -> bool>;
/// Custom node content renderer.
pub type TreeRenderContentFn = Rc<dyn Fn(&TreeNode, &TreeNodeContext, &UiCtx) -> El>;
/// Custom label color hook (mirrors Element Plus `custom-node-class` label tinting).
pub type TreeLabelColorFn = Rc<dyn Fn(&TreeNode) -> Option<Color>>;
/// Predicate arranging a node's direct children in a wrapping inline row.
pub type TreeInlineChildrenFn = Rc<dyn Fn(&TreeNode) -> bool>;
/// Predicate controlling whether a node may start a drag gesture.
pub type TreeAllowDragFn = Rc<dyn Fn(&TreeNode) -> bool>;
/// Predicate controlling whether `dragging_node` may drop at `type` relative to `drop_node`.
pub type TreeAllowDropFn = Rc<dyn Fn(&TreeNode, &TreeNode, TreeDropType) -> bool>;
/// Synchronous lazy loader returning child nodes or an error message for retry.
pub type TreeLoadFn = Rc<dyn Fn(&TreeNode, usize) -> Result<Vec<TreeNode>, String>>;

/// Internal `WidgetStore` state per `(scope, tree_key)`.
#[derive(Clone, Debug, Default)]
struct TreeState {
    expanded: BTreeSet<String>,
    checked: BTreeSet<String>,
    current: Option<String>,
    nodes_override: Option<Vec<TreeNode>>,
    loaded_keys: BTreeSet<String>,
    load_attempts: HashMap<String, usize>,
    load_errors: HashMap<String, String>,
    dragging_key: Option<String>,
    drop_target_key: Option<String>,
    drop_type: Option<TreeDropType>,
}

/// Resolved visual check flags for a single node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NodeCheckVisual {
    checked: bool,
    indeterminate: bool,
}

/// Flat visible row descriptor used for keyboard traversal and drag hit-testing.
#[derive(Clone, Debug)]
struct VisibleRow {
    key: String,
    parent_key: Option<String>,
    depth: usize,
    disabled: bool,
}

/// Element Plus `2.14.10` `Tree` builder (`<el-tree>`).
pub struct Tree {
    key: String,
    data: Vec<TreeNode>,
    empty_text: Option<String>,
    show_checkbox: bool,
    check_strictly: bool,
    check_descendants: bool,
    check_on_click_node: bool,
    check_on_click_leaf: bool,
    default_expand_all: bool,
    default_expanded_keys: Vec<String>,
    expanded_keys: Option<Vec<String>>,
    default_checked_keys: Vec<String>,
    checked_keys: Option<Vec<String>>,
    default_current_node_key: Option<String>,
    current_node_key: Option<String>,
    expand_on_click_node: bool,
    auto_expand_parent: bool,
    accordion: bool,
    highlight_current: bool,
    draggable: bool,
    allow_drag: Option<TreeAllowDragFn>,
    allow_drop: Option<TreeAllowDropFn>,
    filter_text: Option<String>,
    filter_node_method: Option<TreeFilterMethodFn>,
    indent: f32,
    node_height: f32,
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    lazy: bool,
    load_fn: Option<TreeLoadFn>,
    render_content: Option<TreeRenderContentFn>,
    label_color_fn: Option<TreeLabelColorFn>,
    inline_children_fn: Option<TreeInlineChildrenFn>,
    max_width: Option<f32>,
    on_node_click: Option<TreeNodeClickFn>,
    on_node_expand: Option<TreeExpandChangeFn>,
    on_node_collapse: Option<TreeExpandChangeFn>,
    on_check_change: Option<TreeCheckChangeFn>,
    on_check: Option<TreeCheckFn>,
    on_current_change: Option<TreeCurrentChangeFn>,
    on_node_drop: Option<TreeDropFn>,
}

impl Tree {
    /// Creates an Element Plus `Tree` keyed at `key` displaying `data`.
    pub fn new(key: impl Into<String>, data: Vec<TreeNode>) -> Self {
        Self {
            key: key.into(),
            data,
            empty_text: None,
            show_checkbox: false,
            check_strictly: false,
            check_descendants: false,
            check_on_click_node: false,
            check_on_click_leaf: true,
            default_expand_all: false,
            default_expanded_keys: Vec::new(),
            expanded_keys: None,
            default_checked_keys: Vec::new(),
            checked_keys: None,
            default_current_node_key: None,
            current_node_key: None,
            expand_on_click_node: true,
            auto_expand_parent: true,
            accordion: false,
            highlight_current: false,
            draggable: false,
            allow_drag: None,
            allow_drop: None,
            filter_text: None,
            filter_node_method: None,
            indent: DEFAULT_INDENT,
            node_height: DEFAULT_NODE_HEIGHT,
            expand_icon: None,
            expand_icon_size: DEFAULT_EXPAND_ICON_SIZE,
            lazy: false,
            load_fn: None,
            render_content: None,
            label_color_fn: None,
            inline_children_fn: None,
            max_width: None,
            on_node_click: None,
            on_node_expand: None,
            on_node_collapse: None,
            on_check_change: None,
            on_check: None,
            on_current_change: None,
            on_node_drop: None,
        }
    }

    /// Replaces the tree data nodes.
    pub fn data(mut self, data: Vec<TreeNode>) -> Self {
        self.data = data;
        self
    }

    /// Overrides the empty-state copy (lazily defaults to `cx.locale().tree.empty_text`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// Shows tri-state selection checkboxes (`CheckIndicator`) beside each node.
    pub fn show_checkbox(mut self, show: bool) -> Self {
        self.show_checkbox = show;
        self
    }

    /// Decouples parent and child checked states when `true`.
    pub fn check_strictly(mut self, strictly: bool) -> Self {
        self.check_strictly = strictly;
        self
    }

    /// Also checks descendant nodes when clicking a parent checkbox while `check_strictly` is set.
    pub fn check_descendants(mut self, check: bool) -> Self {
        self.check_descendants = check;
        self
    }

    /// Toggles node selection checkbox when clicking anywhere on the row label.
    pub fn check_on_click_node(mut self, enable: bool) -> Self {
        self.check_on_click_node = enable;
        self
    }

    /// Controls whether leaf node clicks toggle checkboxes when `check_on_click_node` is set.
    pub fn check_on_click_leaf(mut self, enable: bool) -> Self {
        self.check_on_click_leaf = enable;
        self
    }

    /// Expands all expandable nodes on initial mount.
    pub fn default_expand_all(mut self, expand_all: bool) -> Self {
        self.default_expand_all = expand_all;
        self
    }

    /// Initial uncontrolled expanded node keys.
    pub fn default_expanded_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.default_expanded_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Controlled expanded node keys (overrides internal `WidgetStore` state when set).
    pub fn expanded_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expanded_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Initial uncontrolled checked node keys.
    pub fn default_checked_keys(
        mut self,
        keys: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.default_checked_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Controlled checked node keys (overrides internal `WidgetStore` state when set).
    pub fn checked_keys(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.checked_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Initial uncontrolled current node key.
    pub fn default_current_node_key(mut self, key: impl Into<String>) -> Self {
        self.default_current_node_key = Some(key.into());
        self
    }

    /// Controlled current node key.
    pub fn current_node_key(mut self, key: impl Into<String>) -> Self {
        self.current_node_key = Some(key.into());
        self
    }

    /// Whether clicking a node label expands or collapses non-leaf nodes (default `true`).
    pub fn expand_on_click_node(mut self, expand: bool) -> Self {
        self.expand_on_click_node = expand;
        self
    }

    /// Automatically expands ancestor nodes for `default_expanded_keys` (default `true`).
    pub fn auto_expand_parent(mut self, auto: bool) -> Self {
        self.auto_expand_parent = auto;
        self
    }

    /// Collapses sibling nodes whenever another sibling expands.
    pub fn accordion(mut self, accordion: bool) -> Self {
        self.accordion = accordion;
        self
    }

    /// Highlights the active current node row with `theme.primary.light_9`.
    pub fn highlight_current(mut self, highlight: bool) -> Self {
        self.highlight_current = highlight;
        self
    }

    /// Enables drag-and-drop node reordering with visual drop indicators.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// Predicate deciding whether a node can be dragged.
    pub fn allow_drag(mut self, f: impl Fn(&TreeNode) -> bool + 'static) -> Self {
        self.allow_drag = Some(Rc::new(f));
        self
    }

    /// Predicate deciding whether `dragging` can drop at `drop_type` relative to `target`.
    pub fn allow_drop(
        mut self,
        f: impl Fn(&TreeNode, &TreeNode, TreeDropType) -> bool + 'static,
    ) -> Self {
        self.allow_drop = Some(Rc::new(f));
        self
    }

    /// Filters displayed nodes, retaining ancestors of matching descendants.
    pub fn filter_text(mut self, query: impl Into<String>) -> Self {
        self.filter_text = Some(query.into());
        self
    }

    /// Sets an optional filter query (`None` clears filtering).
    pub fn filter_text_opt(mut self, query: Option<String>) -> Self {
        self.filter_text = query;
        self
    }

    /// Custom node filter predicate `(query, node) -> visible`.
    pub fn filter_node_method(mut self, f: impl Fn(&str, &TreeNode) -> bool + 'static) -> Self {
        self.filter_node_method = Some(Rc::new(f));
        self
    }

    /// Sets horizontal indentation per nesting level in logical points (default `18.0`).
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }

    /// Sets row content height in logical points (default `26.0`).
    pub fn node_height(mut self, height: f32) -> Self {
        self.node_height = height.max(18.0);
        self
    }

    /// Overrides the expand chevron icon (defaults to official `CARET_RIGHT`).
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_icon = Some(icon.into());
        self
    }

    /// Sets expand chevron icon size in logical points (default `12.0`).
    pub fn expand_icon_size(mut self, size: f32) -> Self {
        self.expand_icon_size = size.max(8.0);
        self
    }

    /// Enables lazy child loading on expand via [`Self::load_fn`].
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Registers a synchronous lazy loader `(node, attempt) -> Result<children, err_msg>`.
    pub fn load_fn(
        mut self,
        f: impl Fn(&TreeNode, usize) -> Result<Vec<TreeNode>, String> + 'static,
    ) -> Self {
        self.lazy = true;
        self.load_fn = Some(Rc::new(f));
        self
    }

    /// Custom node content renderer receiving node data, computed context, and `&UiCtx`.
    pub fn render_content(
        mut self,
        f: impl Fn(&TreeNode, &TreeNodeContext, &UiCtx) -> El + 'static,
    ) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Optional hook customizing a node label's foreground color.
    pub fn label_color_fn(mut self, f: impl Fn(&TreeNode) -> Option<Color> + 'static) -> Self {
        self.label_color_fn = Some(Rc::new(f));
        self
    }

    /// Optional predicate rendering a node's direct children inline in a wrapping row.
    pub fn inline_children_fn(mut self, f: impl Fn(&TreeNode) -> bool + 'static) -> Self {
        self.inline_children_fn = Some(Rc::new(f));
        self
    }

    /// Caps maximum container width in logical points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.0));
        self
    }

    /// Registers a typed click handler invoked when a node label is clicked.
    pub fn on_node_click<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &TreeNode, &mut Tx) + 'static,
    ) -> Self {
        self.on_node_click = Some(Rc::new(move |s, n, tx| f(s.downcast::<S>(), n, tx)));
        self
    }

    /// Registers a state-erased click handler.
    pub fn on_node_click_handler(mut self, handler: TreeNodeClickFn) -> Self {
        self.on_node_click = Some(handler);
        self
    }

    /// Registers a state-erased expand handler.
    pub fn on_node_expand_handler(mut self, handler: TreeExpandChangeFn) -> Self {
        self.on_node_expand = Some(handler);
        self
    }

    /// Registers a state-erased collapse handler.
    pub fn on_node_collapse_handler(mut self, handler: TreeExpandChangeFn) -> Self {
        self.on_node_collapse = Some(handler);
        self
    }

    /// Registers a state-erased check-change handler `(node, checked, indeterminate)`.
    pub fn on_check_change_handler(mut self, handler: TreeCheckChangeFn) -> Self {
        self.on_check_change = Some(handler);
        self
    }

    /// Registers a state-erased check handler `(node, checked_info)`.
    pub fn on_check_handler(mut self, handler: TreeCheckFn) -> Self {
        self.on_check = Some(handler);
        self
    }

    /// Registers a state-erased current-node change handler.
    pub fn on_current_change_handler(mut self, handler: TreeCurrentChangeFn) -> Self {
        self.on_current_change = Some(handler);
        self
    }

    /// Registers a typed drop handler `(dragging_key, target_key, drop_type)`.
    pub fn on_node_drop<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &str, TreeDropType, &mut Tx) + 'static,
    ) -> Self {
        self.on_node_drop = Some(Rc::new(move |s, drag_k, drop_k, ty, tx| {
            f(s.downcast::<S>(), drag_k, drop_k, ty, tx)
        }));
        self
    }

    /// Registers a state-erased drop handler.
    pub fn on_node_drop_handler(mut self, handler: TreeDropFn) -> Self {
        self.on_node_drop = Some(handler);
        self
    }

    // --- Instance-isolated `WidgetStore` helpers for imperative controls ---

    /// Reads the currently checked keys stored for `(scope, key)`.
    pub fn get_checked_keys(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        leaf_only: bool,
        fallback_data: &[TreeNode],
        check_strictly: bool,
    ) -> Vec<String> {
        let Some(st) = store.get::<TreeState>(scope, key) else {
            return Vec::new();
        };
        let nodes = st.nodes_override.as_deref().unwrap_or(fallback_data);
        let visuals = compute_check_visuals(nodes, &st.checked, check_strictly);
        let mut out = Vec::new();
        collect_checked_keys(nodes, &visuals, leaf_only, &mut out);
        out
    }

    /// Replaces the checked keys stored for `(scope, key)`, expanding parent keys to non-disabled
    /// descendants when `check_strictly` is `false`.
    pub fn set_checked_keys(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        keys: impl IntoIterator<Item = impl Into<String>>,
        fallback_data: &[TreeNode],
        check_strictly: bool,
    ) {
        let wanted: BTreeSet<String> = keys.into_iter().map(Into::into).collect();
        store.update_in_place(scope, key, TreeState::default, |st| {
            let nodes = st.nodes_override.as_deref().unwrap_or(fallback_data);
            st.checked = expand_initial_checked(nodes, &wanted, check_strictly);
        });
    }

    /// Clears all checked keys stored for `(scope, key)`.
    pub fn reset_checked(store: &WidgetStore, scope: &str, key: &str) {
        store.update_in_place(scope, key, TreeState::default, |st| {
            st.checked.clear();
        });
    }

    /// Appends `child` under `parent_key` in the uncontrolled tree store.
    pub fn append_node(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        parent_key: &str,
        child: TreeNode,
        fallback_data: &[TreeNode],
    ) {
        store.update_in_place(scope, key, TreeState::default, |st| {
            let mut nodes = st
                .nodes_override
                .clone()
                .unwrap_or_else(|| fallback_data.to_vec());
            if append_child_recursive(&mut nodes, parent_key, child) {
                st.nodes_override = Some(nodes);
                st.expanded.insert(parent_key.to_owned());
            }
        });
    }

    /// Removes the node matching `target_key` from the uncontrolled tree store.
    pub fn remove_node(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        target_key: &str,
        fallback_data: &[TreeNode],
    ) {
        store.update_in_place(scope, key, TreeState::default, |st| {
            let mut nodes = st
                .nodes_override
                .clone()
                .unwrap_or_else(|| fallback_data.to_vec());
            if remove_node_recursive(&mut nodes, target_key).is_some() {
                st.nodes_override = Some(nodes);
                st.checked.remove(target_key);
                st.expanded.remove(target_key);
                if st.current.as_deref() == Some(target_key) {
                    st.current = None;
                }
            }
        });
    }

    /// Builds the Element Plus `Tree` element against `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let tree_key = self.key.clone();
        let st = store.get_or_insert_with(&scope, &tree_key, || {
            let mut init = TreeState::default();
            if self.default_expand_all {
                collect_all_expandable_keys(&self.data, &mut init.expanded);
            } else if !self.default_expanded_keys.is_empty() {
                for k in &self.default_expanded_keys {
                    init.expanded.insert(k.clone());
                }
                if self.auto_expand_parent {
                    let mut ancestors = Vec::new();
                    for k in &self.default_expanded_keys {
                        collect_ancestor_keys(&self.data, k, &mut ancestors);
                    }
                    init.expanded.extend(ancestors);
                }
            }
            if !self.default_checked_keys.is_empty() {
                let wanted: BTreeSet<String> = self.default_checked_keys.iter().cloned().collect();
                init.checked = expand_initial_checked(&self.data, &wanted, self.check_strictly);
            }
            init.current = self.default_current_node_key.clone();
            init
        });

        let active_nodes: Vec<TreeNode> = if let Some(ref ov) = st.nodes_override {
            ov.clone()
        } else {
            self.data.clone()
        };

        let expanded_set: BTreeSet<String> = match &self.expanded_keys {
            Some(ctrl) => ctrl.iter().cloned().collect(),
            None => st.expanded.clone(),
        };
        let checked_raw: BTreeSet<String> = match &self.checked_keys {
            Some(ctrl) => {
                let wanted: BTreeSet<String> = ctrl.iter().cloned().collect();
                expand_initial_checked(&active_nodes, &wanted, self.check_strictly)
            }
            None => st.checked.clone(),
        };
        let current_key: Option<String> = match &self.current_node_key {
            Some(ctrl) => Some(ctrl.clone()),
            None => st.current.clone(),
        };

        let query = self.filter_text.as_deref().unwrap_or("").trim();
        let is_filtering = !query.is_empty();
        let filter_fn: TreeFilterMethodFn = self
            .filter_node_method
            .clone()
            .unwrap_or_else(|| {
                Rc::new(|q: &str, node: &TreeNode| {
                    node.label.to_lowercase().contains(&q.to_lowercase())
                })
            });

        let mut visible_keys = BTreeSet::new();
        let mut filter_expand_keys = BTreeSet::new();
        if is_filtering {
            for node in &active_nodes {
                compute_filter_visibility(
                    node,
                    query,
                    &filter_fn,
                    &mut visible_keys,
                    &mut filter_expand_keys,
                );
            }
        }

        let effective_expanded: BTreeSet<String> = if is_filtering {
            let mut merged = expanded_set.clone();
            merged.extend(filter_expand_keys);
            merged
        } else {
            expanded_set.clone()
        };

        let check_visuals =
            compute_check_visuals(&active_nodes, &checked_raw, self.check_strictly);

        let mut flat_rows = Vec::new();
        collect_visible_rows(
            &active_nodes,
            None,
            0,
            is_filtering,
            &visible_keys,
            &effective_expanded,
            self.lazy,
            &st.loaded_keys,
            &mut flat_rows,
        );

        let shared = Rc::new(TreeBuildShared {
            key: tree_key.clone(),
            scope: scope.clone(),
            store: store.clone(),
            theme: theme.clone(),
            nodes: active_nodes.clone(),
            flat_rows: flat_rows.clone(),
            visible_keys,
            is_filtering,
            effective_expanded,
            checked_raw,
            check_visuals,
            current_key,
            loaded_keys: st.loaded_keys.clone(),
            load_errors: st.load_errors.clone(),
            dragging_key: st.dragging_key.clone(),
            drop_target_key: st.drop_target_key.clone(),
            drop_type: st.drop_type,
            expanded_controlled: self.expanded_keys.is_some(),
            checked_controlled: self.checked_keys.is_some(),
            current_controlled: self.current_node_key.is_some(),
            show_checkbox: self.show_checkbox,
            check_strictly: self.check_strictly,
            check_descendants: self.check_descendants,
            check_on_click_node: self.check_on_click_node,
            check_on_click_leaf: self.check_on_click_leaf,
            expand_on_click_node: self.expand_on_click_node,
            accordion: self.accordion,
            highlight_current: self.highlight_current,
            draggable: self.draggable,
            allow_drag: self.allow_drag.clone(),
            allow_drop: self.allow_drop.clone(),
            indent: self.indent,
            node_height: self.node_height,
            expand_icon: self.expand_icon.clone(),
            expand_icon_size: self.expand_icon_size,
            lazy: self.lazy,
            load_fn: self.load_fn.clone(),
            render_content: self.render_content.clone(),
            label_color_fn: self.label_color_fn.clone(),
            inline_children_fn: self.inline_children_fn.clone(),
            on_node_click: self.on_node_click.clone(),
            on_node_expand: self.on_node_expand.clone(),
            on_node_collapse: self.on_node_collapse.clone(),
            on_check_change: self.on_check_change.clone(),
            on_check: self.on_check.clone(),
            on_current_change: self.on_current_change.clone(),
            on_node_drop: self.on_node_drop.clone(),
        });

        let mut root = col()
            .key(tree_key.clone())
            .role("tree")
            .w_full()
            .min_w(0.0)
            .fill(theme.fill_color_blank)
            .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

        if let Some(mw) = self.max_width {
            root = root.max_w(mw);
        }

        if flat_rows.is_empty() {
            let empty_copy = self
                .empty_text
                .unwrap_or_else(|| cx.locale().tree.empty_text.clone());
            let empty = row()
                .key(format!("{tree_key}/empty"))
                .w_full()
                .min_h(EMPTY_BLOCK_MIN_HEIGHT)
                .center()
                .child(
                    text(empty_copy)
                        .font(theme.font_base())
                        .color(theme.text_color_secondary),
                );
            return root.child(empty);
        }

        let mut row_cursor = 0usize;
        let children: Vec<El> = active_nodes
            .iter()
            .filter(|n| !is_filtering || shared.visible_keys.contains(&n.key))
            .map(|n| render_node_subtree(n, 0, false, &mut row_cursor, &shared, cx))
            .collect();

        root.children(children)
    }
}

struct TreeBuildShared {
    key: String,
    scope: String,
    store: WidgetStore,
    theme: ElTheme,
    nodes: Vec<TreeNode>,
    flat_rows: Vec<VisibleRow>,
    visible_keys: BTreeSet<String>,
    is_filtering: bool,
    effective_expanded: BTreeSet<String>,
    checked_raw: BTreeSet<String>,
    check_visuals: HashMap<String, NodeCheckVisual>,
    current_key: Option<String>,
    loaded_keys: BTreeSet<String>,
    load_errors: HashMap<String, String>,
    dragging_key: Option<String>,
    drop_target_key: Option<String>,
    drop_type: Option<TreeDropType>,
    expanded_controlled: bool,
    checked_controlled: bool,
    current_controlled: bool,
    show_checkbox: bool,
    check_strictly: bool,
    check_descendants: bool,
    check_on_click_node: bool,
    check_on_click_leaf: bool,
    expand_on_click_node: bool,
    accordion: bool,
    highlight_current: bool,
    draggable: bool,
    allow_drag: Option<TreeAllowDragFn>,
    allow_drop: Option<TreeAllowDropFn>,
    indent: f32,
    node_height: f32,
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    lazy: bool,
    load_fn: Option<TreeLoadFn>,
    render_content: Option<TreeRenderContentFn>,
    label_color_fn: Option<TreeLabelColorFn>,
    inline_children_fn: Option<TreeInlineChildrenFn>,
    on_node_click: Option<TreeNodeClickFn>,
    on_node_expand: Option<TreeExpandChangeFn>,
    on_node_collapse: Option<TreeExpandChangeFn>,
    on_check_change: Option<TreeCheckChangeFn>,
    on_check: Option<TreeCheckFn>,
    on_current_change: Option<TreeCurrentChangeFn>,
    on_node_drop: Option<TreeDropFn>,
}

fn render_node_subtree(
    node: &TreeNode,
    depth: usize,
    inline_item: bool,
    flat_idx_cursor: &mut usize,
    shared: &Rc<TreeBuildShared>,
    cx: &UiCtx,
) -> El {
    let flat_idx = *flat_idx_cursor;
    *flat_idx_cursor += 1;

    let loaded = shared.loaded_keys.contains(&node.key);
    let is_leaf = node.effective_is_leaf(shared.lazy, loaded);
    let is_expanded = !is_leaf && shared.effective_expanded.contains(&node.key);
    let visual = shared
        .check_visuals
        .get(&node.key)
        .copied()
        .unwrap_or_default();
    let is_current = shared.current_key.as_deref() == Some(node.key.as_str());
    let load_err = shared.load_errors.get(&node.key).cloned();

    let row_el = render_single_row(
        node,
        depth,
        flat_idx,
        inline_item,
        is_leaf,
        is_expanded,
        visual,
        is_current,
        load_err.as_deref(),
        shared,
        cx,
    );

    if is_leaf || !is_expanded {
        return row_el;
    }

    let visible_children: Vec<&TreeNode> = node
        .children
        .iter()
        .filter(|c| !shared.is_filtering || shared.visible_keys.contains(&c.key))
        .collect();
    if visible_children.is_empty() {
        return row_el;
    }

    let inline_children = shared
        .inline_children_fn
        .as_ref()
        .is_some_and(|f| f(node));

    let children_container = if inline_children {
        let pad_left = (depth + 1) as f32 * shared.indent;
        row()
            .key(format!("{}/children/{}", shared.key, node.key))
            .w_full()
            .flex_wrap()
            .pl(pad_left)
            .gap(4.0)
            .children(visible_children.into_iter().map(|c| {
                render_node_subtree(c, depth + 1, true, flat_idx_cursor, shared, cx)
            }))
    } else {
        col()
            .key(format!("{}/children/{}", shared.key, node.key))
            .w_full()
            .children(visible_children.into_iter().map(|c| {
                render_node_subtree(c, depth + 1, false, flat_idx_cursor, shared, cx)
            }))
    };

    if inline_item {
        col()
            .key(format!("{}/wrap/{}", shared.key, node.key))
            .w_fit()
            .child(row_el)
            .child(children_container)
    } else {
        col()
            .key(format!("{}/wrap/{}", shared.key, node.key))
            .w_full()
            .child(row_el)
            .child(children_container)
    }
}

#[allow(clippy::too_many_arguments)]
fn render_single_row(
    node: &TreeNode,
    depth: usize,
    flat_idx: usize,
    inline_item: bool,
    is_leaf: bool,
    is_expanded: bool,
    visual: NodeCheckVisual,
    is_current: bool,
    load_err: Option<&str>,
    shared: &Rc<TreeBuildShared>,
    cx: &UiCtx,
) -> El {
    let theme = &shared.theme;
    let row_key = format!("{}/node/{}", shared.key, node.key);
    let drop_kind = if shared.drop_target_key.as_deref() == Some(node.key.as_str()) {
        shared.drop_type
    } else {
        None
    };
    let is_drop_inner = drop_kind == Some(TreeDropType::Inner);
    let is_dragging_self = shared.dragging_key.as_deref() == Some(node.key.as_str());

    let palette = MenuRowPalette {
        fg: if node.disabled {
            theme.text_color_disabled
        } else {
            theme.text_color_regular
        },
        bg: if is_current && shared.highlight_current {
            theme.primary.light_9
        } else {
            Color::TRANSPARENT
        },
        active_bg: if node.disabled {
            Color::TRANSPARENT
        } else if is_current && shared.highlight_current {
            theme.primary.light_9
        } else {
            theme.fill_color_light
        },
        active_fg: None,
        press_bg: if node.disabled {
            Color::TRANSPARENT
        } else if is_current && shared.highlight_current {
            theme.primary.light_8
        } else {
            theme.fill_color_light
        },
    };

    let pad_left = if inline_item {
        0.0
    } else {
        depth as f32 * shared.indent
    };
    let pad_right = if inline_item { 12.0 } else { 4.0 };

    // Expand chevron: sibling of checkbox & label inside an `aria_disabled(true)` row so it
    // stays genuinely clickable even when `node.disabled == true`.
    let icon_src = shared
        .expand_icon
        .clone()
        .unwrap_or_else(|| IconSource::Static(&CARET_RIGHT));
    let mut chevron = el()
        .key(format!("{}/expand/{}", shared.key, node.key))
        .size(EXPAND_HITBOX_SIZE, EXPAND_HITBOX_SIZE)
        .shrink_by(0.0)
        .center();
    if is_leaf {
        chevron = chevron.a11y_hidden();
    } else {
        let angle = if is_expanded { 90.0 } else { 0.0 };
        let glyph = ElIcon::new(icon_src)
            .size(shared.expand_icon_size)
            .color(theme.text_color_placeholder)
            .rotate(angle)
            .build(cx);
        let exp_handler = make_expand_handler(node.clone(), is_expanded, Rc::clone(shared));
        chevron = chevron
            .cursor(Cursor::Pointer)
            .role("button")
            .label(if is_expanded {
                format!("Collapse {}", node.label)
            } else {
                format!("Expand {}", node.label)
            })
            .keyboard_focus_only()
            .child(glyph)
            .on_press(exp_handler);
    }

    let mut row_children = Vec::with_capacity(4);
    row_children.push(chevron);

    if shared.show_checkbox {
        let cb_state = CheckIndicatorState::from_flags(visual.checked, visual.indeterminate);
        let cb_el = CheckIndicator::new(cb_state)
            .disabled(node.disabled)
            .hover(if node.disabled {
                CheckIndicatorHover::None
            } else {
                CheckIndicatorHover::Direct
            })
            .mark_key_prefix(format!("{}/cb/{}", shared.key, node.key))
            .build(cx);
        let mut cb_wrap = row()
            .key(format!("{}/check/{}", shared.key, node.key))
            .h_full()
            .pr(CHECKBOX_RIGHT_GAP)
            .center_y()
            .shrink_by(0.0)
            .role("checkbox")
            .checked(visual.checked)
            .keyboard_focus_only()
            .child(cb_el);
        if node.disabled {
            cb_wrap = cb_wrap.aria_disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let toggle_h = make_check_handler(node.clone(), visual.checked, Rc::clone(shared));
            cb_wrap = cb_wrap.cursor(Cursor::Pointer).on_press(toggle_h);
        }
        row_children.push(cb_wrap);
    }

    let content_node = if let Some(ref custom_render) = shared.render_content {
        let ctx_info = TreeNodeContext {
            level: depth + 1,
            expanded: is_expanded,
            checked: visual.checked,
            indeterminate: visual.indeterminate,
            is_current,
            is_leaf,
            disabled: node.disabled,
        };
        custom_render(node, &ctx_info, cx)
    } else {
        let custom_color = shared.label_color_fn.as_ref().and_then(|f| f(node));
        let label_fg = if is_drop_inner {
            theme.color_white
        } else if node.disabled {
            theme.text_color_disabled
        } else {
            custom_color.unwrap_or(theme.text_color_regular)
        };
        let mut lbl = text(node.label.clone())
            .font(theme.font_base())
            .color(label_fg)
            .truncate();
        if is_drop_inner {
            lbl = row()
                .w_fit()
                .px(4.0)
                .radius(theme.border_radius_small)
                .fill(theme.primary.base)
                .child(lbl);
        }
        if let Some(err) = load_err {
            row()
                .min_w(0.0)
                .gap(8.0)
                .center_y()
                .child(lbl)
                .child(
                    text(err.to_owned())
                        .font(theme.font_extra_small())
                        .color(theme.danger.base)
                        .truncate(),
                )
        } else {
            lbl
        }
    };

    let mut content_wrap = row()
        .key(format!("{}/content/{}", shared.key, node.key))
        .h_full()
        .min_w(0.0)
        .center_y()
        .child(content_node);
    if !inline_item {
        content_wrap = content_wrap.grow(1.0);
    }
    if !node.disabled {
        let click_h = make_row_click_handler(
            node.clone(),
            is_leaf,
            is_expanded,
            visual.checked,
            Rc::clone(shared),
        );
        content_wrap = content_wrap.cursor(Cursor::Pointer).on_press(click_h);
    } else if shared.expand_on_click_node && !is_leaf {
        // Mirror Element Plus: clicking a disabled branch's label still toggles expand/collapse
        // without changing current selection or checkbox state.
        let exp_h = make_expand_handler(node.clone(), is_expanded, Rc::clone(shared));
        content_wrap = content_wrap.cursor(Cursor::Pointer).on_press(exp_h);
    }
    row_children.push(content_wrap);

    // IMPORTANT: `aria_disabled(true)` keeps disabled rows accessible while leaving child expand
    // chevrons hit-testable and clickable.
    let mut row_builder = MenuRow::new(row_key.clone(), palette)
        .role("treeitem")
        .label(node.label.clone())
        .height(shared.node_height)
        .pl(pad_left)
        .pr(pad_right)
        .gap(0.0)
        .radius(0.0)
        .clip_x(true)
        .aria_disabled(node.disabled)
        .a11y_selected(is_current)
        .focusable(!node.disabled)
        .focus_ring_width(1.0)
        .children(row_children);
    if !is_leaf {
        row_builder = row_builder.expanded(is_expanded);
    }
    if shared.show_checkbox {
        row_builder = row_builder.checked(visual.checked);
    }

    let mut row_el = row_builder.build(theme);
    if inline_item {
        row_el = row_el.w_fit();
    }
    if is_dragging_self {
        row_el = row_el.opacity(0.5);
    }

    // Keyboard navigation on enabled rows.
    if !node.disabled {
        row_el = row_el.on_key_handler(make_key_handler(
            node.clone(),
            flat_idx,
            is_leaf,
            is_expanded,
            visual.checked,
            Rc::clone(shared),
        ));
    }

    // Drag-and-drop reorder support (zero-drift element-local Y coordinate math).
    if shared.draggable {
        let can_drag = shared
            .allow_drag
            .as_ref()
            .map_or(true, |f| f(node));
        if can_drag && !node.disabled {
            row_el = row_el.on_drag_handler(make_drag_handler(
                node.key.clone(),
                flat_idx,
                Rc::clone(shared),
            ));
        }
    }

    // Overlay `1px` drop indicator lines pinned cleanly for `Before` / `After` drops.
    if let Some(kind) = drop_kind
        && matches!(kind, TreeDropType::Before | TreeDropType::After)
    {
        let line = match kind {
            TreeDropType::Before => el()
                .key(format!("{}/drop-line/{}", shared.key, node.key))
                .pin(Some(pad_left), Some(0.0), Some(0.0), None)
                .h(DROP_INDICATOR_HEIGHT)
                .fill(theme.primary.base)
                .a11y_hidden(),
            TreeDropType::After => el()
                .key(format!("{}/drop-line/{}", shared.key, node.key))
                .pin(Some(pad_left), None, Some(0.0), Some(0.0))
                .h(DROP_INDICATOR_HEIGHT)
                .fill(theme.primary.base)
                .a11y_hidden(),
            TreeDropType::Inner => unreachable!(),
        };
        row_el = row_el.child(line);
    }

    row_el
}

fn make_expand_handler(
    node: TreeNode,
    was_expanded: bool,
    shared: Rc<TreeBuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_expand(&node, was_expanded, &shared, s, tx);
    })
}

fn perform_expand(
    node: &TreeNode,
    was_expanded: bool,
    shared: &Rc<TreeBuildShared>,
    s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if !was_expanded {
        if shared.lazy
            && !shared.loaded_keys.contains(&node.key)
            && let Some(ref loader) = shared.load_fn
        {
            let mut attempt = 0usize;
            shared
                .store
                .update_in_place(&shared.scope, &shared.key, TreeState::default, |st| {
                    let cnt = st.load_attempts.entry(node.key.clone()).or_insert(0);
                    *cnt += 1;
                    attempt = *cnt;
                });
            match loader(node, attempt) {
                Ok(children) => {
                    shared.store.update_in_place(
                        &shared.scope,
                        &shared.key,
                        TreeState::default,
                        |st| {
                            let mut nodes = st
                                .nodes_override
                                .clone()
                                .unwrap_or_else(|| shared.nodes.clone());
                            replace_children_recursive(&mut nodes, &node.key, children);
                            st.nodes_override = Some(nodes);
                            st.loaded_keys.insert(node.key.clone());
                            st.load_errors.remove(&node.key);
                            if !shared.expanded_controlled {
                                if shared.accordion {
                                    collapse_siblings(&shared.nodes, &node.key, &mut st.expanded);
                                }
                                st.expanded.insert(node.key.clone());
                            }
                        },
                    );
                }
                Err(msg) => {
                    shared.store.update_in_place(
                        &shared.scope,
                        &shared.key,
                        TreeState::default,
                        |st| {
                            st.load_errors.insert(node.key.clone(), msg);
                        },
                    );
                    tx.instant();
                    return;
                }
            }
            if let Some(ref cb) = shared.on_node_expand {
                cb(s, node, tx);
            }
            tx.instant();
            return;
        }
        if !shared.expanded_controlled {
            shared
                .store
                .update_in_place(&shared.scope, &shared.key, TreeState::default, |st| {
                    if shared.accordion {
                        collapse_siblings(&shared.nodes, &node.key, &mut st.expanded);
                    }
                    st.expanded.insert(node.key.clone());
                });
        }
        if let Some(ref cb) = shared.on_node_expand {
            cb(s, node, tx);
        }
    } else {
        if !shared.expanded_controlled {
            shared
                .store
                .update_in_place(&shared.scope, &shared.key, TreeState::default, |st| {
                    st.expanded.remove(&node.key);
                });
        }
        if let Some(ref cb) = shared.on_node_collapse {
            cb(s, node, tx);
        }
    }
    tx.instant();
}

fn make_check_handler(
    node: TreeNode,
    was_checked: bool,
    shared: Rc<TreeBuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_check(&node, was_checked, &shared, s, tx);
    })
}

fn perform_check(
    node: &TreeNode,
    was_checked: bool,
    shared: &Rc<TreeBuildShared>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if node.disabled {
        return;
    }
    let target_checked = !was_checked;
    let next_raw = compute_next_checked_set(
        &shared.nodes,
        &shared.checked_raw,
        &node.key,
        target_checked,
        shared.check_strictly,
        shared.check_descendants,
    );
    if !shared.checked_controlled {
        shared
            .store
            .update_in_place(&shared.scope, &shared.key, TreeState::default, |st| {
                st.checked = next_raw.clone();
            });
    }
    let next_visuals = compute_check_visuals(&shared.nodes, &next_raw, shared.check_strictly);
    let node_vis = next_visuals.get(&node.key).copied().unwrap_or_default();
    if let Some(ref cb) = shared.on_check_change {
        cb(
            s.reborrow(),
            node,
            node_vis.checked,
            node_vis.indeterminate,
            tx,
        );
    }
    if let Some(ref cb) = shared.on_check {
        let mut ck = Vec::new();
        let mut hk = Vec::new();
        collect_checked_info(&shared.nodes, &next_visuals, &mut ck, &mut hk);
        let info = TreeCheckedInfo {
            checked_keys: ck,
            half_checked_keys: hk,
        };
        cb(s, node, &info, tx);
    }
    tx.instant();
}

fn make_row_click_handler(
    node: TreeNode,
    is_leaf: bool,
    was_expanded: bool,
    was_checked: bool,
    shared: Rc<TreeBuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_row_click(&node, is_leaf, was_expanded, was_checked, &shared, s, tx);
    })
}

fn perform_row_click(
    node: &TreeNode,
    is_leaf: bool,
    was_expanded: bool,
    was_checked: bool,
    shared: &Rc<TreeBuildShared>,
    mut s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if node.disabled {
        return;
    }
    let current_changed = shared.current_key.as_deref() != Some(node.key.as_str());
    if !shared.current_controlled {
        shared
            .store
            .update_in_place(&shared.scope, &shared.key, TreeState::default, |st| {
                st.current = Some(node.key.clone());
            });
    }
    if current_changed
        && let Some(ref cb) = shared.on_current_change
    {
        cb(s.reborrow(), Some(node), tx);
    }
    if shared.show_checkbox
        && shared.check_on_click_node
        && (!is_leaf || shared.check_on_click_leaf)
    {
        perform_check(node, was_checked, shared, s.reborrow(), tx);
    }
    if shared.expand_on_click_node && !is_leaf {
        perform_expand(node, was_expanded, shared, s.reborrow(), tx);
    }
    if let Some(ref cb) = shared.on_node_click {
        cb(s, node, tx);
    }
    tx.instant();
}

fn make_key_handler(
    node: TreeNode,
    flat_idx: usize,
    is_leaf: bool,
    is_expanded: bool,
    is_checked: bool,
    shared: Rc<TreeBuildShared>,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd {
            return false;
        }
        let rows = &shared.flat_rows;
        match &ev.key {
            Key::Down => {
                if let Some(next) = rows.iter().skip(flat_idx + 1).find(|r| !r.disabled) {
                    tx.focus(&format!("{}/node/{}", shared.key, next.key), false);
                }
                true
            }
            Key::Up => {
                if let Some(prev) = rows[..flat_idx].iter().rev().find(|r| !r.disabled) {
                    tx.focus(&format!("{}/node/{}", shared.key, prev.key), false);
                }
                true
            }
            Key::Home => {
                if let Some(first) = rows.iter().find(|r| !r.disabled) {
                    tx.focus(&format!("{}/node/{}", shared.key, first.key), false);
                }
                true
            }
            Key::End => {
                if let Some(last) = rows.iter().rev().find(|r| !r.disabled) {
                    tx.focus(&format!("{}/node/{}", shared.key, last.key), false);
                }
                true
            }
            Key::Right => {
                if !is_leaf && !is_expanded {
                    perform_expand(&node, false, &shared, s, tx);
                } else if !is_leaf
                    && let Some(child) = rows
                        .iter()
                        .skip(flat_idx + 1)
                        .take_while(|r| r.depth > rows[flat_idx].depth)
                        .find(|r| !r.disabled)
                {
                    tx.focus(&format!("{}/node/{}", shared.key, child.key), false);
                }
                true
            }
            Key::Left => {
                if !is_leaf && is_expanded {
                    perform_expand(&node, true, &shared, s, tx);
                } else if let Some(ref pk) = rows[flat_idx].parent_key {
                    tx.focus(&format!("{}/node/{pk}", shared.key), false);
                }
                true
            }
            Key::Enter => {
                perform_row_click(&node, is_leaf, is_expanded, is_checked, &shared, s, tx);
                true
            }
            Key::Text(t) if t == " " => {
                if shared.show_checkbox {
                    perform_check(&node, is_checked, &shared, s, tx);
                } else {
                    perform_row_click(&node, is_leaf, is_expanded, is_checked, &shared, s, tx);
                }
                true
            }
            _ => false,
        }
    })
}

fn make_drag_handler(
    drag_key: String,
    start_idx: usize,
    shared: Rc<TreeBuildShared>,
) -> DragHandler {
    DragHandler::from_erased(move |s, d: &mut Drag, tx: &mut Tx| {
        let len = shared.flat_rows.len();
        if len == 0 {
            return;
        }
        match d.phase {
            Phase::Down => {
                // Snapshot drag origin index and uniform row metrics (`zero-drift` drag math).
                d.data = start_idx as f32;
                d.set_data_rect([start_idx as f32, shared.node_height, len as f32, 0.0]);
            }
            Phase::Move => {
                let [saved_idx, nh, total_f, _] = d.data_rect();
                if d.dx.hypot(d.dy) < DRAG_ACTIVATION_PX {
                    tx.live_only();
                    return;
                }
                let target = resolve_drag_drop_target(
                    &drag_key,
                    saved_idx,
                    d.y,
                    nh.max(1.0),
                    total_f.max(1.0) as usize,
                    &shared,
                );
                let (next_target_key, next_drop_type) = match target {
                    Some((k, t)) => (Some(k), Some(t)),
                    None => (None, None),
                };
                let mut changed = false;
                shared.store.update_in_place_silent(
                    &shared.scope,
                    &shared.key,
                    TreeState::default,
                    |st| {
                        if st.dragging_key.as_deref() != Some(drag_key.as_str())
                            || st.drop_target_key != next_target_key
                            || st.drop_type != next_drop_type
                        {
                            st.dragging_key = Some(drag_key.clone());
                            st.drop_target_key = next_target_key.clone();
                            st.drop_type = next_drop_type;
                            changed = true;
                        }
                    },
                );
                if changed {
                    shared
                        .store
                        .update_in_place(&shared.scope, &shared.key, TreeState::default, |_| {});
                    tx.instant();
                } else {
                    tx.live_only();
                }
            }
            Phase::Up => {
                let [saved_idx, nh, total_f, _] = d.data_rect();
                let target = if d.cancelled() || d.dx.hypot(d.dy) < DRAG_ACTIVATION_PX {
                    None
                } else {
                    resolve_drag_drop_target(
                        &drag_key,
                        saved_idx,
                        d.y,
                        nh.max(1.0),
                        total_f.max(1.0) as usize,
                        &shared,
                    )
                };
                shared.store.update_in_place(
                    &shared.scope,
                    &shared.key,
                    TreeState::default,
                    |st| {
                        st.dragging_key = None;
                        st.drop_target_key = None;
                        st.drop_type = None;
                        if let Some((ref target_key, drop_type)) = target {
                            let mut nodes = st
                                .nodes_override
                                .clone()
                                .unwrap_or_else(|| shared.nodes.clone());
                            if move_node(&mut nodes, &drag_key, target_key, drop_type) {
                                st.nodes_override = Some(nodes);
                                if drop_type == TreeDropType::Inner {
                                    st.expanded.insert(target_key.clone());
                                }
                            }
                        }
                    },
                );
                if let Some((target_key, drop_type)) = target
                    && let Some(ref cb) = shared.on_node_drop
                {
                    cb(s, &drag_key, &target_key, drop_type, tx);
                }
                tx.instant();
            }
        }
    })
}

fn resolve_drag_drop_target(
    drag_key: &str,
    start_idx_f: f32,
    local_y: f32,
    node_height: f32,
    total_len: usize,
    shared: &TreeBuildShared,
) -> Option<(String, TreeDropType)> {
    let raw_f = start_idx_f + local_y / node_height;
    let clamped_f = raw_f.clamp(0.0, (total_len.saturating_sub(1)) as f32 + 0.999);
    let target_idx = (clamped_f.floor() as usize).min(shared.flat_rows.len().saturating_sub(1));
    let frac = clamped_f - target_idx as f32;
    let drop_type = if frac < 0.25 {
        TreeDropType::Before
    } else if frac > 0.75 {
        TreeDropType::After
    } else {
        TreeDropType::Inner
    };
    let target_row = shared.flat_rows.get(target_idx)?;
    if target_row.key == drag_key {
        return None;
    }
    let drag_node = find_node(&shared.nodes, drag_key)?;
    if is_descendant_of(drag_node, &target_row.key) {
        return None;
    }
    let drop_node = find_node(&shared.nodes, &target_row.key)?;
    if let Some(ref allow_drop) = shared.allow_drop
        && !allow_drop(drag_node, drop_node, drop_type)
    {
        return None;
    }
    Some((target_row.key.clone(), drop_type))
}

// --- Pure tree data & state algorithms ---

fn find_node<'a>(nodes: &'a [TreeNode], key: &str) -> Option<&'a TreeNode> {
    for n in nodes {
        if n.key == key {
            return Some(n);
        }
        if let Some(found) = find_node(&n.children, key) {
            return Some(found);
        }
    }
    None
}

fn is_descendant_of(ancestor: &TreeNode, key: &str) -> bool {
    for child in &ancestor.children {
        if child.key == key || is_descendant_of(child, key) {
            return true;
        }
    }
    false
}

fn collect_all_expandable_keys(nodes: &[TreeNode], out: &mut BTreeSet<String>) {
    for n in nodes {
        if !n.children.is_empty() {
            out.insert(n.key.clone());
            collect_all_expandable_keys(&n.children, out);
        }
    }
}

fn collect_ancestor_keys(nodes: &[TreeNode], target: &str, out: &mut Vec<String>) -> bool {
    for n in nodes {
        if n.key == target {
            return true;
        }
        if collect_ancestor_keys(&n.children, target, out) {
            out.push(n.key.clone());
            return true;
        }
    }
    false
}

fn collapse_siblings(nodes: &[TreeNode], target_key: &str, expanded: &mut BTreeSet<String>) {
    if nodes.iter().any(|n| n.key == target_key) {
        for sib in nodes {
            if sib.key != target_key {
                expanded.remove(&sib.key);
            }
        }
        return;
    }
    for n in nodes {
        collapse_siblings(&n.children, target_key, expanded);
    }
}

fn compute_filter_visibility(
    node: &TreeNode,
    query: &str,
    predicate: &TreeFilterMethodFn,
    visible: &mut BTreeSet<String>,
    expand: &mut BTreeSet<String>,
) -> bool {
    let self_matches = predicate(query, node);
    let mut any_child = false;
    for child in &node.children {
        if compute_filter_visibility(child, query, predicate, visible, expand) {
            any_child = true;
        }
    }
    if any_child {
        expand.insert(node.key.clone());
    }
    if self_matches || any_child {
        visible.insert(node.key.clone());
        true
    } else {
        false
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_visible_rows(
    nodes: &[TreeNode],
    parent_key: Option<&str>,
    depth: usize,
    is_filtering: bool,
    visible_keys: &BTreeSet<String>,
    effective_expanded: &BTreeSet<String>,
    lazy: bool,
    loaded_keys: &BTreeSet<String>,
    out: &mut Vec<VisibleRow>,
) {
    for n in nodes {
        if is_filtering && !visible_keys.contains(&n.key) {
            continue;
        }
        let loaded = loaded_keys.contains(&n.key);
        let is_leaf = n.effective_is_leaf(lazy, loaded);
        let expanded = !is_leaf && effective_expanded.contains(&n.key);
        out.push(VisibleRow {
            key: n.key.clone(),
            parent_key: parent_key.map(str::to_owned),
            depth,
            disabled: n.disabled,
        });
        if expanded && !n.children.is_empty() {
            collect_visible_rows(
                &n.children,
                Some(&n.key),
                depth + 1,
                is_filtering,
                visible_keys,
                effective_expanded,
                lazy,
                loaded_keys,
                out,
            );
        }
    }
}

fn expand_initial_checked(
    nodes: &[TreeNode],
    wanted: &BTreeSet<String>,
    check_strictly: bool,
) -> BTreeSet<String> {
    if check_strictly {
        return wanted.clone();
    }
    let mut out = BTreeSet::new();
    fn visit(nodes: &[TreeNode], wanted: &BTreeSet<String>, parent_hit: bool, out: &mut BTreeSet<String>) {
        for n in nodes {
            let hit = wanted.contains(&n.key) || (parent_hit && !n.disabled);
            if n.children.is_empty() {
                if hit {
                    out.insert(n.key.clone());
                }
            } else {
                visit(&n.children, wanted, hit, out);
            }
        }
    }
    visit(nodes, wanted, false, &mut out);
    out
}

fn compute_check_visuals(
    nodes: &[TreeNode],
    checked_raw: &BTreeSet<String>,
    check_strictly: bool,
) -> HashMap<String, NodeCheckVisual> {
    let mut out = HashMap::new();
    fn visit(
        node: &TreeNode,
        checked_raw: &BTreeSet<String>,
        check_strictly: bool,
        out: &mut HashMap<String, NodeCheckVisual>,
    ) -> NodeCheckVisual {
        if check_strictly || node.children.is_empty() {
            let v = NodeCheckVisual {
                checked: checked_raw.contains(&node.key),
                indeterminate: false,
            };
            out.insert(node.key.clone(), v);
            return v;
        }
        let mut all_checked = true;
        let mut any_on = false;
        for c in &node.children {
            let cv = visit(c, checked_raw, check_strictly, out);
            if !cv.checked || cv.indeterminate {
                all_checked = false;
            }
            if cv.checked || cv.indeterminate {
                any_on = true;
            }
        }
        let v = if all_checked {
            NodeCheckVisual {
                checked: true,
                indeterminate: false,
            }
        } else if any_on {
            NodeCheckVisual {
                checked: false,
                indeterminate: true,
            }
        } else {
            NodeCheckVisual::default()
        };
        out.insert(node.key.clone(), v);
        v
    }
    for n in nodes {
        visit(n, checked_raw, check_strictly, &mut out);
    }
    out
}

fn compute_next_checked_set(
    nodes: &[TreeNode],
    current_raw: &BTreeSet<String>,
    target_key: &str,
    target_checked: bool,
    check_strictly: bool,
    check_descendants: bool,
) -> BTreeSet<String> {
    let mut next = current_raw.clone();
    if check_strictly {
        if target_checked {
            next.insert(target_key.to_owned());
        } else {
            next.remove(target_key);
        }
        if check_descendants && let Some(target) = find_node(nodes, target_key) {
            set_descendants_strict(target, target_checked, &mut next);
        }
        return next;
    }
    if let Some(target) = find_node(nodes, target_key) {
        if target.children.is_empty() {
            if !target.disabled {
                if target_checked {
                    next.insert(target.key.clone());
                } else {
                    next.remove(&target.key);
                }
            }
        } else {
            set_leaves_cascaded(target, target_checked, &mut next);
        }
    }
    next
}

fn set_descendants_strict(node: &TreeNode, checked: bool, out: &mut BTreeSet<String>) {
    for c in &node.children {
        if !c.disabled {
            if checked {
                out.insert(c.key.clone());
            } else {
                out.remove(&c.key);
            }
        }
        set_descendants_strict(c, checked, out);
    }
}

fn set_leaves_cascaded(node: &TreeNode, checked: bool, out: &mut BTreeSet<String>) {
    if node.disabled {
        return;
    }
    if node.children.is_empty() {
        if checked {
            out.insert(node.key.clone());
        } else {
            out.remove(&node.key);
        }
        return;
    }
    for c in &node.children {
        set_leaves_cascaded(c, checked, out);
    }
}

fn collect_checked_keys(
    nodes: &[TreeNode],
    visuals: &HashMap<String, NodeCheckVisual>,
    leaf_only: bool,
    out: &mut Vec<String>,
) {
    for n in nodes {
        let vis = visuals.get(&n.key).copied().unwrap_or_default();
        let include = vis.checked && (!leaf_only || n.children.is_empty());
        if include {
            out.push(n.key.clone());
        }
        collect_checked_keys(&n.children, visuals, leaf_only, out);
    }
}

fn collect_checked_info(
    nodes: &[TreeNode],
    visuals: &HashMap<String, NodeCheckVisual>,
    checked: &mut Vec<String>,
    half_checked: &mut Vec<String>,
) {
    for n in nodes {
        let vis = visuals.get(&n.key).copied().unwrap_or_default();
        if vis.indeterminate {
            half_checked.push(n.key.clone());
        } else if vis.checked {
            checked.push(n.key.clone());
        }
        collect_checked_info(&n.children, visuals, checked, half_checked);
    }
}

fn append_child_recursive(nodes: &mut [TreeNode], parent_key: &str, child: TreeNode) -> bool {
    for n in nodes {
        if n.key == parent_key {
            n.children.push(child);
            n.is_leaf = Some(false);
            return true;
        }
        if append_child_recursive(&mut n.children, parent_key, child.clone()) {
            return true;
        }
    }
    false
}

fn replace_children_recursive(
    nodes: &mut [TreeNode],
    parent_key: &str,
    children: Vec<TreeNode>,
) -> bool {
    for n in nodes {
        if n.key == parent_key {
            n.children = children;
            return true;
        }
        if replace_children_recursive(&mut n.children, parent_key, children.clone()) {
            return true;
        }
    }
    false
}

fn remove_node_recursive(nodes: &mut Vec<TreeNode>, target_key: &str) -> Option<TreeNode> {
    if let Some(pos) = nodes.iter().position(|n| n.key == target_key) {
        return Some(nodes.remove(pos));
    }
    for n in nodes {
        if let Some(removed) = remove_node_recursive(&mut n.children, target_key) {
            return Some(removed);
        }
    }
    None
}

fn insert_relative_recursive(
    nodes: &mut Vec<TreeNode>,
    target_key: &str,
    drop_type: TreeDropType,
    moving: TreeNode,
) -> bool {
    if let Some(pos) = nodes.iter().position(|n| n.key == target_key) {
        match drop_type {
            TreeDropType::Before => nodes.insert(pos, moving),
            TreeDropType::After => nodes.insert(pos + 1, moving),
            TreeDropType::Inner => {
                nodes[pos].children.push(moving);
                nodes[pos].is_leaf = Some(false);
            }
        }
        return true;
    }
    for n in nodes {
        if insert_relative_recursive(&mut n.children, target_key, drop_type, moving.clone()) {
            return true;
        }
    }
    false
}

fn move_node(
    nodes: &mut Vec<TreeNode>,
    drag_key: &str,
    target_key: &str,
    drop_type: TreeDropType,
) -> bool {
    if drag_key == target_key {
        return false;
    }
    if let Some(src) = find_node(nodes, drag_key)
        && is_descendant_of(src, target_key)
    {
        return false;
    }
    let Some(moving) = remove_node_recursive(nodes, drag_key) else {
        return false;
    };
    if !insert_relative_recursive(nodes, target_key, drop_type, moving.clone()) {
        nodes.push(moving);
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use rune::{Key, KeyEvent, Runtime};
    use ep_primitives::testing::{RuneTestHarness, run_matrix};

    use super::*;

    fn sample_nodes() -> Vec<TreeNode> {
        vec![
            TreeNode::new("1", "Level one 1").children([
                TreeNode::new("1-1", "Level two 1-1").children([
                    TreeNode::new("1-1-1", "Level three 1-1-1"),
                    TreeNode::new("1-1-2", "Level three 1-1-2"),
                ]),
            ]),
            TreeNode::new("2", "Level one 2").children([
                TreeNode::new("2-1", "Level two 2-1"),
                TreeNode::new("2-2", "Level two 2-2"),
            ]),
        ]
    }

    fn disabled_branch_nodes() -> Vec<TreeNode> {
        vec![TreeNode::new("1", "Level one 1").children([
            TreeNode::new("2", "Level two disabled")
                .disabled(true)
                .children([
                    TreeNode::new("2-1", "Level three 2-1"),
                    TreeNode::new("2-2", "Level three 2-2").disabled(true),
                ]),
        ])]
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (rect, _) = rt
            .presented(key)
            .unwrap_or_else(|| panic!("expected presented key `{key}`"));
        let cx = rect[0] + rect[2] * 0.5;
        let cy = rect[1] + rect[3] * 0.5;
        rt.pointer_down(cx, cy);
        rt.pointer_up(cx, cy);
        rt.frame(0.016);
    }

    #[test]
    fn disabled_row_uses_aria_disabled_and_expand_chevron_stays_clickable() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-dis", disabled_branch_nodes())
                    .show_checkbox(true)
                    .default_expanded_keys(["1"])
                    .build(cx)
            },
            (420.0, 320.0),
        );
        h.step(0.016);
        let rt = h.runtime_mut();

        // Disabled branch is visible, its children are initially collapsed.
        assert!(has_key(rt, "t-dis/node/2"));
        assert!(!has_key(rt, "t-dis/node/2-1"));

        // Clicking the expand chevron inside the `aria_disabled(true)` row MUST expand it.
        click_key(rt, "t-dis/expand/2");
        assert!(
            has_key(rt, "t-dis/node/2-1"),
            "expand chevron inside disabled row must remain clickable"
        );
        assert!(has_key(rt, "t-dis/node/2-2"));

        // Clicking the disabled row's checkbox MUST NOT check it.
        click_key(rt, "t-dis/check/2");
        assert!(
            Tree::get_checked_keys(
                &h.store(),
                "",
                "t-dis",
                false,
                &disabled_branch_nodes(),
                false
            )
            .is_empty()
        );

        // Clicking the chevron again collapses it.
        click_key(h.runtime_mut(), "t-dis/expand/2");
        assert!(!has_key(h.runtime(), "t-dis/node/2-1"));
    }

    #[test]
    fn checkbox_cascade_indeterminate_and_check_strictly() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-ck", sample_nodes())
                    .show_checkbox(true)
                    .default_expand_all(true)
                    .build(cx)
            },
            (420.0, 320.0),
        );
        h.step(0.016);
        let nodes = sample_nodes();

        // Checking one leaf makes ancestors indeterminate.
        click_key(h.runtime_mut(), "t-ck/check/1-1-1");
        assert!(has_key(h.runtime(), "t-ck/cb/1-1-1-check"));
        assert!(has_key(h.runtime(), "t-ck/cb/1-1-mixed"));
        assert!(has_key(h.runtime(), "t-ck/cb/1-mixed"));
        assert_eq!(
            Tree::get_checked_keys(&h.store(), "", "t-ck", true, &nodes, false),
            vec!["1-1-1".to_owned()]
        );

        // Checking the sibling leaf completes the subtree to Checked.
        click_key(h.runtime_mut(), "t-ck/check/1-1-2");
        assert!(has_key(h.runtime(), "t-ck/cb/1-1-check"));
        assert!(has_key(h.runtime(), "t-ck/cb/1-check"));

        // `check_strictly` keeps parent and child decoupled.
        let mut hs = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-strict", sample_nodes())
                    .show_checkbox(true)
                    .check_strictly(true)
                    .default_expand_all(true)
                    .build(cx)
            },
            (420.0, 320.0),
        );
        hs.step(0.016);
        click_key(hs.runtime_mut(), "t-strict/check/1");
        assert!(has_key(hs.runtime(), "t-strict/cb/1-check"));
        assert!(!has_key(hs.runtime(), "t-strict/cb/1-1-check"));
        assert!(!has_key(hs.runtime(), "t-strict/cb/1-1-mixed"));
    }

    #[test]
    fn accordion_collapses_sibling_when_expanding_another() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| Tree::new("t-acc", sample_nodes()).accordion(true).build(cx),
            (420.0, 320.0),
        );
        h.step(0.016);
        click_key(h.runtime_mut(), "t-acc/expand/1");
        assert!(has_key(h.runtime(), "t-acc/node/1-1"));
        assert!(!has_key(h.runtime(), "t-acc/node/2-1"));

        click_key(h.runtime_mut(), "t-acc/expand/2");
        assert!(!has_key(h.runtime(), "t-acc/node/1-1"));
        assert!(has_key(h.runtime(), "t-acc/node/2-1"));
    }

    #[test]
    fn filter_text_reveals_ancestors_and_empty_uses_lazy_locale() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-flt", sample_nodes())
                    .filter_text("1-1-2")
                    .build(cx)
            },
            (420.0, 320.0),
        );
        h.step(0.016);
        assert!(has_key(h.runtime(), "t-flt/node/1"));
        assert!(has_key(h.runtime(), "t-flt/node/1-1"));
        assert!(has_key(h.runtime(), "t-flt/node/1-1-2"));
        assert!(!has_key(h.runtime(), "t-flt/node/1-1-1"));
        assert!(!has_key(h.runtime(), "t-flt/node/2"));

        // Non-matching filter shows localized empty text (`No Data` / `暂无数据`).
        let mut he = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-empty", sample_nodes())
                    .filter_text("zzzz-no-match")
                    .build(cx)
            },
            (420.0, 200.0),
        );
        he.step(0.016);
        assert!(has_key(he.runtime(), "t-empty/empty"));
    }

    #[test]
    fn zero_fps_idle_no_sticky_focus_and_8way_matrix() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-mat", sample_nodes())
                    .show_checkbox(true)
                    .highlight_current(true)
                    .default_expand_all(true)
                    .build(cx)
            },
            (480.0, 360.0),
        );
        h.step(0.016);
        h.assert_no_duplicate_keys();
        h.assert_motion_curve_and_zero_fps_idle("t-mat/node/1", 0.016, 0.4);
        // Clicking row does not leave sticky mouse focus ring.
        click_key(h.runtime_mut(), "t-mat/content/1");
        h.assert_no_sticky_mouse_focus();

        // Escape after drag cancels cleanly without moving nodes.
        let mut hd = RuneTestHarness::new(
            (),
            |_, cx| {
                Tree::new("t-drag", sample_nodes())
                    .draggable(true)
                    .default_expand_all(true)
                    .build(cx)
            },
            (480.0, 360.0),
        );
        hd.step(0.016);
        let (r1, _) = hd.runtime().presented("t-drag/node/1").unwrap();
        let (r2, _) = hd.runtime().presented("t-drag/node/2").unwrap();
        hd.runtime_mut()
            .pointer_down(r1[0] + 40.0, r1[1] + r1[3] * 0.5);
        hd.runtime_mut()
            .pointer_move(r2[0] + 40.0, r2[1] + r2[3] * 0.9);
        hd.step(0.016);
        hd.runtime_mut().key(KeyEvent::from(Key::Escape));
        hd.step(0.016);
        let st = hd.store().get::<TreeState>("", "t-drag").unwrap();
        assert!(st.dragging_key.is_none());
        assert!(st.nodes_override.is_none());

        let report = run_matrix(
            (480.0, 360.0),
            || (),
            |_, cx| {
                Tree::new("t-mx", Vec::<TreeNode>::new())
                    .show_checkbox(true)
                    .build(cx)
            },
            |mh, _| {
                mh.assert_no_duplicate_keys();
            },
        );
        assert_eq!(report.variants.len(), 8);
    }
}
