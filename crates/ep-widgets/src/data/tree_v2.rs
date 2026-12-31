//! Element Plus `2.14.10` `TreeV2` (`Data` — Virtualized Tree).
//!
//! Mirrors `.ref/element-plus/packages/components/tree-v2/` and
//! `.ref/element-plus/packages/theme-chalk/src/{tree,virtual-list}.scss`.
//!
//! Built strictly on [`ep_primitives`] (zero `feedback`/`form`/`navigation`/`others` deps):
//! - True `O(visible + 2 * overscan)` row virtualization over flattened expanded tree nodes
//!   with exact top/bottom spacers inside [`ep_primitives::primitives::overlay_scrollbar`].
//! - [`MenuRow`] + [`MenuRowPalette`] (`Anim::INSTANT`, `Spring::NONE`) with silent pointer
//!   hover tracking (`update_in_place_silent` + `tx.live_only()`).
//! - `.aria_disabled(true)` (never `.disabled(true)`) on disabled tree rows so expand chevrons
//!   remain clickable.
//! - [`CheckIndicator`] + [`CheckIndicatorHover`] for tri-state checkboxes.
//! - Instance-isolated [`WidgetStore`] state (zero `thread_local!`, 0-FPS idle).

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, El, Key, KeyEvent, KeyHandler, ScrollPos, ScrollSpec, StateAccess, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::CARET_RIGHT;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, IconSource, MenuRow, MenuRowPalette,
    OverlayScrollBarInsets, OverlayScrollBarStyle, PartModifiers, ScrollBarConfig,
    ScrollBarVisibility, build_overlay_scrollbar_track, get_or_init_overlay_scrollbar_handles,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;

/// Default viewport height in logical points (`virtual-tree.ts`: `height = 200`).
pub const DEFAULT_TREE_V2_HEIGHT: f32 = 200.0;
/// Default virtualized row height in logical points (`virtual-tree.ts`: `itemSize = 26`).
pub const DEFAULT_TREE_V2_ITEM_SIZE: f32 = 26.0;
/// Default horizontal indentation per depth level in logical points (`virtual-tree.ts`: `indent = 16`).
pub const DEFAULT_TREE_V2_INDENT: f32 = 16.0;
/// Default overscan row count rendered above and below the visible viewport window.
pub const DEFAULT_TREE_V2_OVERSCAN: usize = 4;
/// Default expand chevron glyph size in logical points (`tree.scss`: `font-size: 12px`).
pub const DEFAULT_TREE_V2_EXPAND_ICON_SIZE: f32 = 12.0;

const EXPAND_ICON_PAD: f32 = 6.0;
const EXPAND_HITBOX_SIZE: f32 = DEFAULT_TREE_V2_EXPAND_ICON_SIZE + EXPAND_ICON_PAD * 2.0;
const CHECKBOX_RIGHT_GAP: f32 = 8.0;
const EMPTY_BLOCK_MIN_HEIGHT: f32 = 60.0;

/// Semantic sub-parts of [`TreeV2`] customizable via [`PartModifiers<TreeV2Part>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeV2Part {
    Root,
    Viewport,
    Empty,
    Row,
    ExpandIcon,
    Content,
    Label,
}

/// Scroll alignment mode for [`TreeV2::compute_scroll_to_offset`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TreeV2ScrollAlignment {
    #[default]
    Auto,
    Start,
    Center,
    End,
    Smart,
}

/// Computed virtualization slice `[first..last]` and spacer heights for a fixed-row viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreeV2Window {
    pub first: usize,
    pub last: usize,
    pub top_spacer: f32,
    pub bottom_spacer: f32,
    pub total_height: f32,
}

impl TreeV2Window {
    /// Number of rows rendered in this window (`last - first`).
    #[inline]
    pub const fn rendered_count(self) -> usize {
        self.last.saturating_sub(self.first)
    }
}

/// Pure virtualization window calculation (`O(1)`) guaranteeing exact total height parity:
/// `top_spacer + rendered_count * item_size + bottom_spacer == total_height`.
pub fn compute_tree_v2_window(
    total: usize,
    scroll_offset: f32,
    viewport_height: f32,
    item_size: f32,
    overscan: usize,
) -> TreeV2Window {
    if total == 0 {
        return TreeV2Window::default();
    }
    let item_h = item_size.max(1.0);
    let vp_h = viewport_height.max(item_h);
    let total_height = total as f32 * item_h;
    let max_scroll = (total_height - vp_h).max(0.0);
    let clamped_scroll = if scroll_offset.is_finite() {
        scroll_offset.clamp(0.0, max_scroll)
    } else {
        0.0
    };
    let visible_count = (vp_h / item_h).ceil().max(1.0) as usize;
    let raw_first = ((clamped_scroll / item_h).floor() as usize).min(total.saturating_sub(1));
    let first = raw_first.saturating_sub(overscan);
    let last = raw_first
        .saturating_add(visible_count)
        .saturating_add(overscan)
        .min(total);
    let top_spacer = first as f32 * item_h;
    let bottom_spacer = total.saturating_sub(last) as f32 * item_h;
    TreeV2Window {
        first,
        last,
        top_spacer,
        bottom_spacer,
        total_height,
    }
}

/// Hierarchical data record rendered by [`TreeV2`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeV2Node {
    pub key: String,
    pub label: String,
    pub disabled: bool,
    pub is_leaf: Option<bool>,
    pub children: Vec<TreeV2Node>,
    pub class_tag: Option<String>,
    pub meta: Option<String>,
}

impl TreeV2Node {
    /// Creates a virtual tree node with the given stable `key` and display `label`.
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

    /// Explicitly marks whether this node is a leaf.
    pub fn is_leaf(mut self, is_leaf: bool) -> Self {
        self.is_leaf = Some(is_leaf);
        self
    }

    /// Replaces the child node list.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeV2Node>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// Appends a single child node.
    pub fn child(mut self, child: TreeV2Node) -> Self {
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

    /// Resolves whether this node renders as a leaf.
    #[inline]
    pub fn effective_is_leaf(&self) -> bool {
        self.is_leaf.unwrap_or_else(|| self.children.is_empty())
    }
}

/// Computed per-node state passed to [`TreeV2::render_content`] and [`TreeV2Props::node_class`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeV2NodeContext {
    /// 1-based depth matching Element Plus `node.level`.
    pub level: usize,
    pub expanded: bool,
    pub checked: bool,
    pub indeterminate: bool,
    pub is_current: bool,
    pub is_leaf: bool,
    pub disabled: bool,
    pub class_tag: Option<String>,
}

/// Snapshot of checked and half-checked keys passed to `on_check` callbacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeV2CheckedInfo {
    pub checked_keys: Vec<String>,
    pub half_checked_keys: Vec<String>,
}

/// Flattened visible row metadata returned by [`TreeV2::flatten_nodes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeV2FlatNode {
    pub key: String,
    pub label: String,
    pub parent_key: Option<String>,
    /// 1-based nesting depth (`node.level`).
    pub level: usize,
    /// 0-based indentation depth.
    pub depth: usize,
    pub is_leaf: bool,
    pub expanded: bool,
    pub disabled: bool,
    pub class_tag: Option<String>,
    pub meta: Option<String>,
}

/// Configuration hooks mirroring Element Plus `TreeV2` `props` (`TreeOptionProps`).
#[derive(Clone, Default)]
pub struct TreeV2Props {
    pub node_class: Option<TreeV2NodeClassFn>,
    pub label_color: Option<TreeV2LabelColorFn>,
}

impl TreeV2Props {
    /// Creates an empty `TreeV2Props` bundle.
    pub fn new() -> Self {
        Self::default()
    }

    /// Assigns a dynamic class-tag resolver `(node, ctx) -> Option<String>`.
    pub fn node_class(
        mut self,
        f: impl Fn(&TreeV2Node, &TreeV2NodeContext) -> Option<String> + 'static,
    ) -> Self {
        self.node_class = Some(Rc::new(f));
        self
    }

    /// Assigns a label foreground color hook `(node) -> Option<Color>`.
    pub fn label_color(mut self, f: impl Fn(&TreeV2Node) -> Option<Color> + 'static) -> Self {
        self.label_color = Some(Rc::new(f));
        self
    }
}

/// State-erased callback fired when an enabled node label is clicked.
pub type TreeV2NodeClickFn = Rc<dyn Fn(StateAccess<'_>, &TreeV2Node, &mut Tx)>;
/// State-erased callback fired when a node expands or collapses.
pub type TreeV2ExpandChangeFn = Rc<dyn Fn(StateAccess<'_>, &TreeV2Node, &mut Tx)>;
/// State-erased callback fired when a node's checked/indeterminate state changes.
pub type TreeV2CheckChangeFn = Rc<dyn Fn(StateAccess<'_>, &TreeV2Node, bool, bool, &mut Tx)>;
/// State-erased callback fired when a checkbox toggles, carrying full checked info.
pub type TreeV2CheckFn = Rc<dyn Fn(StateAccess<'_>, &TreeV2Node, &TreeV2CheckedInfo, &mut Tx)>;
/// State-erased callback fired when the current node changes.
pub type TreeV2CurrentChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&TreeV2Node>, &mut Tx)>;
/// Predicate determining whether a node matches the active filter query.
pub type TreeV2FilterMethodFn = Rc<dyn Fn(&str, &TreeV2Node) -> bool>;
/// Custom node content renderer.
pub type TreeV2RenderContentFn = Rc<dyn Fn(&TreeV2Node, &TreeV2NodeContext, &UiCtx) -> El>;
/// Custom label color hook.
pub type TreeV2LabelColorFn = Rc<dyn Fn(&TreeV2Node) -> Option<Color>>;
/// Custom node class-tag resolver mirroring Element Plus `props.class`.
pub type TreeV2NodeClassFn = Rc<dyn Fn(&TreeV2Node, &TreeV2NodeContext) -> Option<String>>;

/// Internal `WidgetStore` state per `(scope, tree_key)`.
#[derive(Clone, Debug, Default)]
struct TreeV2State {
    expanded: BTreeSet<String>,
    checked: BTreeSet<String>,
    current: Option<String>,
    filter_query: Option<String>,
    scroll_top: f32,
    last_window_first: usize,
    last_window_last: usize,
    nodes_override: Option<Rc<Vec<TreeV2Node>>>,
}

#[derive(Clone, Default)]
struct TreeV2FlatMetaCache {
    source: std::rc::Weak<Vec<TreeV2Node>>,
    source_len: usize,
    expanded: BTreeSet<String>,
    query: String,
    is_filtering: bool,
    meta: Rc<Vec<FlatRowMeta>>,
}

/// Separate silent hover tracker stored in `WidgetStore` (never read in `view()`).
#[derive(Clone, Debug, Default)]
struct TreeV2HoverState {
    hovered_key: Option<String>,
}

/// Resolved visual check flags for a single node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NodeCheckVisual {
    checked: bool,
    indeterminate: bool,
}

/// Lightweight navigation metadata kept per flattened row for keyboard traversal.
#[derive(Clone, Debug)]
struct FlatRowMeta {
    key: String,
    parent_key: Option<String>,
    depth: usize,
    disabled: bool,
}

/// Flattened borrowed row pointing straight into `active_nodes` during `build()`.
struct FlatRowRef<'a> {
    node: &'a TreeV2Node,
    parent_key: Option<&'a str>,
    depth: usize,
    is_leaf: bool,
    expanded: bool,
}

/// Element Plus `2.14.10` virtualized `TreeV2` builder (`<el-tree-v2>`).
pub struct TreeV2 {
    key: String,
    data: Rc<Vec<TreeV2Node>>,
    height: f32,
    item_size: f32,
    overscan: usize,
    indent: f32,
    scrollbar_always_on: bool,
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
    filter_text: Option<String>,
    filter_method: Option<TreeV2FilterMethodFn>,
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    render_content: Option<TreeV2RenderContentFn>,
    props: TreeV2Props,
    max_width: Option<f32>,
    parts: PartModifiers<TreeV2Part>,
    on_node_click: Option<TreeV2NodeClickFn>,
    on_node_expand: Option<TreeV2ExpandChangeFn>,
    on_node_collapse: Option<TreeV2ExpandChangeFn>,
    on_check_change: Option<TreeV2CheckChangeFn>,
    on_check: Option<TreeV2CheckFn>,
    on_current_change: Option<TreeV2CurrentChangeFn>,
}

impl TreeV2 {
    /// Creates an Element Plus `TreeV2` keyed at `key` displaying owned `Vec<TreeV2Node>` or shared `Rc<Vec<TreeV2Node>>`.
    pub fn new(key: impl Into<String>, data: impl Into<Rc<Vec<TreeV2Node>>>) -> Self {
        Self {
            key: key.into(),
            data: data.into(),
            height: DEFAULT_TREE_V2_HEIGHT,
            item_size: DEFAULT_TREE_V2_ITEM_SIZE,
            overscan: DEFAULT_TREE_V2_OVERSCAN,
            indent: DEFAULT_TREE_V2_INDENT,
            scrollbar_always_on: false,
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
            filter_text: None,
            filter_method: None,
            expand_icon: None,
            expand_icon_size: DEFAULT_TREE_V2_EXPAND_ICON_SIZE,
            render_content: None,
            props: TreeV2Props::default(),
            max_width: None,
            parts: PartModifiers::new(),
            on_node_click: None,
            on_node_expand: None,
            on_node_collapse: None,
            on_check_change: None,
            on_check: None,
            on_current_change: None,
        }
    }

    /// Replaces the tree data nodes.
    pub fn data(mut self, data: impl Into<Rc<Vec<TreeV2Node>>>) -> Self {
        self.data = data.into();
        self
    }

    /// Sets the fixed viewport height in logical points (default `200.0`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(DEFAULT_TREE_V2_ITEM_SIZE);
        self
    }

    /// Sets uniform row height in logical points (default `26.0`).
    pub fn item_size(mut self, size: f32) -> Self {
        self.item_size = size.max(18.0);
        self
    }

    /// Sets overscan row count rendered above and below the viewport (default `4`).
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Sets horizontal indentation per nesting level in logical points (default `16.0`).
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }

    /// Keeps the overlay vertical scrollbar visible whenever content overflows.
    pub fn scrollbar_always_on(mut self, always_on: bool) -> Self {
        self.scrollbar_always_on = always_on;
        self
    }

    /// Overrides empty-state copy (lazily defaults to `cx.locale().tree.empty_text`).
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

    /// Controlled filter query (retains ancestors of matching descendants).
    pub fn filter_text(mut self, query: impl Into<String>) -> Self {
        self.filter_text = Some(query.into());
        self
    }

    /// Sets an optional controlled filter query (`None` clears or defers to store filter).
    pub fn filter_text_opt(mut self, query: Option<String>) -> Self {
        self.filter_text = query;
        self
    }

    /// Custom node filter predicate `(query, node) -> visible`.
    pub fn filter_method(mut self, f: impl Fn(&str, &TreeV2Node) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(f));
        self
    }

    /// Alias for [`Self::filter_method`] matching [`crate::data::tree::Tree`].
    pub fn filter_node_method(self, f: impl Fn(&str, &TreeV2Node) -> bool + 'static) -> Self {
        self.filter_method(f)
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

    /// Custom node content renderer receiving node data, computed context, and `&UiCtx`.
    pub fn render_content(
        mut self,
        f: impl Fn(&TreeV2Node, &TreeV2NodeContext, &UiCtx) -> El + 'static,
    ) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Applies a [`TreeV2Props`] configuration bundle.
    pub fn props(mut self, props: TreeV2Props) -> Self {
        self.props = props;
        self
    }

    /// Optional hook customizing a node label's foreground color.
    pub fn label_color_fn(mut self, f: impl Fn(&TreeV2Node) -> Option<Color> + 'static) -> Self {
        self.props.label_color = Some(Rc::new(f));
        self
    }

    /// Caps maximum container width in logical points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.0));
        self
    }

    /// Customizes the root container element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Customizes a named [`TreeV2Part`] sub-element.
    pub fn map_part(
        mut self,
        part: TreeV2Part,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Registers a typed click handler invoked when an enabled node label is clicked.
    pub fn on_node_click<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &TreeV2Node, &mut Tx) + 'static,
    ) -> Self {
        self.on_node_click = Some(Rc::new(move |s, n, tx| f(s.downcast::<S>(), n, tx)));
        self
    }

    /// Registers a state-erased click handler.
    pub fn on_node_click_handler(mut self, handler: TreeV2NodeClickFn) -> Self {
        self.on_node_click = Some(handler);
        self
    }

    /// Registers a state-erased expand handler.
    pub fn on_node_expand_handler(mut self, handler: TreeV2ExpandChangeFn) -> Self {
        self.on_node_expand = Some(handler);
        self
    }

    /// Registers a state-erased collapse handler.
    pub fn on_node_collapse_handler(mut self, handler: TreeV2ExpandChangeFn) -> Self {
        self.on_node_collapse = Some(handler);
        self
    }

    /// Registers a state-erased check-change handler `(node, checked, indeterminate)`.
    pub fn on_check_change_handler(mut self, handler: TreeV2CheckChangeFn) -> Self {
        self.on_check_change = Some(handler);
        self
    }

    /// Registers a state-erased check handler `(node, checked_info)`.
    pub fn on_check_handler(mut self, handler: TreeV2CheckFn) -> Self {
        self.on_check = Some(handler);
        self
    }

    /// Registers a state-erased current-node change handler.
    pub fn on_current_change_handler(mut self, handler: TreeV2CurrentChangeFn) -> Self {
        self.on_current_change = Some(handler);
        self
    }

    // --- Instance-isolated `WidgetStore` imperative helpers ---

    /// Updates the imperative filter query stored for `(scope, key)` and resets scroll offset.
    pub fn filter(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        query: impl Into<String>,
    ) {
        let q = query.into();
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            st.filter_query = Some(q);
            st.scroll_top = 0.0;
            st.last_window_first = 0;
            st.last_window_last = 0;
        });
    }

    /// Updates the imperative vertical scroll offset stored for `(scope, key)`.
    pub fn set_scroll_offset(store: &WidgetStore, scope: &str, key: &str, offset: f32) {
        let next = if offset.is_finite() {
            offset.max(0.0)
        } else {
            0.0
        };
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            st.scroll_top = next;
        });
    }

    /// Reads the currently stored scroll offset for `(scope, key)`.
    pub fn get_scroll_offset(store: &WidgetStore, scope: &str, key: &str) -> f32 {
        store
            .get::<TreeV2State>(scope, key)
            .map_or(0.0, |st| st.scroll_top)
    }

    /// Reads the currently checked keys stored for `(scope, key)`.
    pub fn get_checked_keys(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        leaf_only: bool,
        fallback_data: &[TreeV2Node],
        check_strictly: bool,
    ) -> Vec<String> {
        let Some(st) = store.get::<TreeV2State>(scope, key) else {
            return Vec::new();
        };
        let nodes = st.nodes_override.as_deref().map_or(fallback_data, Vec::as_slice);
        let visuals = compute_check_visuals(nodes, &st.checked, check_strictly);
        let mut out = Vec::new();
        collect_checked_keys(nodes, &visuals, leaf_only, &mut out);
        out
    }

    /// Replaces the checked keys stored for `(scope, key)`.
    pub fn set_checked_keys(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        keys: impl IntoIterator<Item = impl Into<String>>,
        fallback_data: &[TreeV2Node],
        check_strictly: bool,
    ) {
        let wanted: BTreeSet<String> = keys.into_iter().map(Into::into).collect();
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            let nodes = st.nodes_override.as_deref().map_or(fallback_data, Vec::as_slice);
            st.checked = expand_initial_checked(nodes, &wanted, check_strictly);
        });
    }

    /// Clears all checked keys stored for `(scope, key)`.
    pub fn reset_checked(store: &WidgetStore, scope: &str, key: &str) {
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            st.checked.clear();
        });
    }

    /// Replaces the expanded node keys stored for `(scope, key)`.
    pub fn set_expanded_keys(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        keys: impl IntoIterator<Item = impl Into<String>>,
    ) {
        let next: BTreeSet<String> = keys.into_iter().map(Into::into).collect();
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            st.expanded = next;
        });
    }

    /// Replaces the current node key stored for `(scope, key)`.
    pub fn set_current_key(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        current_key: Option<String>,
    ) {
        store.update_in_place(scope, key, TreeV2State::default, |st| {
            st.current = current_key;
        });
    }

    /// Computes the target scroll offset bringing `row_index` into view under `alignment`.
    pub fn compute_scroll_to_offset(
        row_index: usize,
        total: usize,
        current_scroll: f32,
        viewport_height: f32,
        item_size: f32,
        alignment: TreeV2ScrollAlignment,
    ) -> f32 {
        if total == 0 {
            return 0.0;
        }
        let item_h = item_size.max(1.0);
        let vp_h = viewport_height.max(item_h);
        let max_scroll = (total as f32 * item_h - vp_h).max(0.0);
        let idx = row_index.min(total.saturating_sub(1));
        let row_top = idx as f32 * item_h;
        let row_bottom = row_top + item_h;
        let target = match alignment {
            TreeV2ScrollAlignment::Start => row_top,
            TreeV2ScrollAlignment::Center => row_top - (vp_h - item_h) * 0.5,
            TreeV2ScrollAlignment::End => row_bottom - vp_h,
            TreeV2ScrollAlignment::Auto => {
                if row_top < current_scroll {
                    row_top
                } else if row_bottom > current_scroll + vp_h {
                    row_bottom - vp_h
                } else {
                    current_scroll
                }
            }
            TreeV2ScrollAlignment::Smart => {
                if row_top >= current_scroll && row_bottom <= current_scroll + vp_h {
                    current_scroll
                } else if (row_top - current_scroll).abs() < vp_h {
                    if row_top < current_scroll {
                        row_top
                    } else {
                        row_bottom - vp_h
                    }
                } else {
                    row_top - (vp_h - item_h) * 0.5
                }
            }
        };
        target.clamp(0.0, max_scroll)
    }

    /// Pure flattening helper producing the ordered list of visible rows matching `expanded_keys`
    /// and an optional filter query.
    pub fn flatten_nodes(
        nodes: &[TreeV2Node],
        expanded_keys: &BTreeSet<String>,
        filter_query: Option<&str>,
        filter_method: Option<&TreeV2FilterMethodFn>,
    ) -> Vec<TreeV2FlatNode> {
        let query = filter_query.unwrap_or("").trim();
        let is_filtering = !query.is_empty();
        let default_pred: TreeV2FilterMethodFn;
        let pred: &TreeV2FilterMethodFn = match filter_method {
            Some(f) => f,
            None => {
                default_pred = Rc::new(default_filter_match);
                &default_pred
            }
        };

        let mut visible_keys = BTreeSet::new();
        let mut filter_expand_keys = BTreeSet::new();
        if is_filtering {
            for node in nodes {
                compute_filter_visibility(
                    node,
                    query,
                    pred,
                    &mut visible_keys,
                    &mut filter_expand_keys,
                );
            }
        }

        let effective_expanded: BTreeSet<String> = if is_filtering {
            let mut merged = expanded_keys.clone();
            merged.extend(filter_expand_keys);
            merged
        } else {
            expanded_keys.clone()
        };

        let mut refs = Vec::new();
        collect_visible_refs(
            nodes,
            None,
            0,
            is_filtering,
            &visible_keys,
            &effective_expanded,
            &mut refs,
        );
        refs.into_iter()
            .map(|r| TreeV2FlatNode {
                key: r.node.key.clone(),
                label: r.node.label.clone(),
                parent_key: r.parent_key.map(str::to_owned),
                level: r.depth + 1,
                depth: r.depth,
                is_leaf: r.is_leaf,
                expanded: r.expanded,
                disabled: r.node.disabled,
                class_tag: r.node.class_tag.clone(),
                meta: r.node.meta.clone(),
            })
            .collect()
    }

    /// Builds the virtualized Element Plus `TreeV2` element against `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let tree_key = self.key.clone();
        let vp_key = format!("{tree_key}/vp");
        let sb_key = format!("{tree_key}/sb");

        let st = store.get_or_insert_with(&scope, &tree_key, || {
            let mut init = TreeV2State::default();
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

        let nodes_rc: Rc<Vec<TreeV2Node>> = match st.nodes_override {
            Some(ref ov) => Rc::clone(ov),
            None => self.data,
        };

        let expanded_set: BTreeSet<String> = match &self.expanded_keys {
            Some(ctrl) => ctrl.iter().cloned().collect(),
            None => st.expanded,
        };
        let checked_raw: BTreeSet<String> = match &self.checked_keys {
            Some(ctrl) => {
                let wanted: BTreeSet<String> = ctrl.iter().cloned().collect();
                expand_initial_checked(&nodes_rc, &wanted, self.check_strictly)
            }
            None => st.checked,
        };
        let current_key: Option<String> = match &self.current_node_key {
            Some(ctrl) => Some(ctrl.clone()),
            None => st.current,
        };

        let raw_query = self
            .filter_text
            .as_deref()
            .or(st.filter_query.as_deref())
            .unwrap_or("");
        let query = raw_query.trim();
        let is_filtering = !query.is_empty();
        let filter_fn: TreeV2FilterMethodFn = self
            .filter_method
            .unwrap_or_else(|| Rc::new(default_filter_match));

        let mut visible_keys = BTreeSet::new();
        let mut filter_expand_keys = BTreeSet::new();
        if is_filtering {
            for node in nodes_rc.iter() {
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
            let mut merged = expanded_set;
            merged.extend(filter_expand_keys);
            merged
        } else {
            expanded_set
        };

        let check_visuals = if self.show_checkbox {
            compute_check_visuals(&nodes_rc, &checked_raw, self.check_strictly)
        } else {
            HashMap::new()
        };

        let nodes_for_refs = Rc::clone(&nodes_rc);
        let mut flat_refs = Vec::new();
        collect_visible_refs(
            &nodes_for_refs,
            None,
            0,
            is_filtering,
            &visible_keys,
            &effective_expanded,
            &mut flat_refs,
        );
        let total_rows = flat_refs.len();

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

        if total_rows == 0 {
            let empty_copy = self
                .empty_text
                .unwrap_or_else(|| cx.locale().tree.empty_text.clone());
            let mut empty = row()
                .key(format!("{tree_key}/empty"))
                .w_full()
                .min_h(EMPTY_BLOCK_MIN_HEIGHT.min(self.height))
                .h(self.height)
                .center()
                .child(
                    text(empty_copy)
                        .font(theme.font_base())
                        .color(theme.text_color_secondary),
                );
            empty = self.parts.apply_part(TreeV2Part::Empty, empty, theme);
            return self.parts.apply_root(root.child(empty), theme);
        }

        let window = compute_tree_v2_window(
            total_rows,
            st.scroll_top,
            self.height,
            self.item_size,
            self.overscan,
        );
        store.update_in_place_silent(&scope, &tree_key, TreeV2State::default, |cur| {
            cur.last_window_first = window.first;
            cur.last_window_last = window.last;
        });

        let meta_cache_key = format!("{tree_key}/flat-meta-cache");
        let flat_meta: Rc<Vec<FlatRowMeta>> = if let Some(hit) =
            store.get::<TreeV2FlatMetaCache>(&scope, &meta_cache_key)
            && hit.source_len == nodes_rc.len()
            && hit.is_filtering == is_filtering
            && hit.query == query
            && hit.expanded == effective_expanded
            && hit
                .source
                .upgrade()
                .is_some_and(|prev| Rc::ptr_eq(&prev, &nodes_rc))
        {
            Rc::clone(&hit.meta)
        } else {
            let built: Rc<Vec<FlatRowMeta>> = Rc::new(
                flat_refs
                    .iter()
                    .map(|r| FlatRowMeta {
                        key: r.node.key.clone(),
                        parent_key: r.parent_key.map(str::to_owned),
                        depth: r.depth,
                        disabled: r.node.disabled,
                    })
                    .collect(),
            );
            store.set_silent(
                &scope,
                &meta_cache_key,
                TreeV2FlatMetaCache {
                    source: Rc::downgrade(&nodes_rc),
                    source_len: nodes_rc.len(),
                    expanded: effective_expanded.clone(),
                    query: query.to_owned(),
                    is_filtering,
                    meta: Rc::clone(&built),
                },
            );
            built
        };

        let parts = Rc::new(self.parts);
        let shared = Rc::new(TreeV2BuildShared {
            key: tree_key.clone(),
            vp_key: vp_key.clone(),
            scope: scope.clone(),
            store: store.clone(),
            theme: theme.clone(),
            nodes: nodes_rc,
            flat_meta,
            check_visuals,
            checked_raw,
            current_key,
            window,
            viewport_height: self.height,
            item_size: self.item_size,
            overscan: self.overscan,
            indent: self.indent,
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
            expand_icon: self.expand_icon,
            expand_icon_size: self.expand_icon_size,
            render_content: self.render_content,
            props: self.props,
            parts: Rc::clone(&parts),
            on_node_click: self.on_node_click,
            on_node_expand: self.on_node_expand,
            on_node_collapse: self.on_node_collapse,
            on_check_change: self.on_check_change,
            on_check: self.on_check,
            on_current_change: self.on_current_change,
        });

        let mut list_col = col()
            .key(format!("{tree_key}/list"))
            .w_full()
            .min_w(0.0)
            .gap(0.0);

        if window.top_spacer > 0.0 {
            list_col = list_col.child(
                el().key(format!("{tree_key}/spacer-top"))
                    .w_full()
                    .h(window.top_spacer)
                    .shrink_by(0.0)
                    .a11y_hidden(),
            );
        }

        for flat_idx in window.first..window.last {
            let row_ref = &flat_refs[flat_idx];
            list_col = list_col.child(render_virtual_row(row_ref, flat_idx, &shared, cx));
        }

        if window.bottom_spacer > 0.0 {
            list_col = list_col.child(
                el().key(format!("{tree_key}/spacer-bottom"))
                    .w_full()
                    .h(window.bottom_spacer)
                    .shrink_by(0.0)
                    .a11y_hidden(),
            );
        }

        let sb_visibility = if self.scrollbar_always_on {
            ScrollBarVisibility::Always
        } else {
            ScrollBarVisibility::Optional
        };
        let sb_style = OverlayScrollBarStyle::listy(theme);
        let handles = get_or_init_overlay_scrollbar_handles(&store, &scope, &sb_key);
        handles.configure(ScrollBarConfig {
            visibility: sb_visibility,
            allow_v: true,
            allow_h: false,
            split_axes: false,
            gutter_h: false,
            insets: OverlayScrollBarInsets::ZERO,
            style: sb_style,
        });

        let h_sync = Rc::clone(&handles);
        let h_hov = Rc::clone(&handles);
        let scr_store = store.clone();
        let scr_scope = scope.clone();
        let scr_key = tree_key.clone();
        let item_size = self.item_size;
        let default_vp_h = self.height;
        let overscan = self.overscan;

        let mut vp = col()
            .key(vp_key.clone())
            .w_full()
            .h(self.height)
            .min_w(0.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .chain_scroll_offset(move |pos: ScrollPos| h_sync.sync(pos))
            .chain_scroll_offset_handler(move |_, pos: ScrollPos, tx: &mut Tx| {
                let offset_y = if pos.offset[1].is_finite() {
                    pos.offset[1].max(0.0)
                } else {
                    0.0
                };
                let vp_h = if pos.drawn[1] > 0.0 {
                    pos.drawn[1]
                } else if pos.viewport[1] > 0.0 {
                    pos.viewport[1]
                } else {
                    default_vp_h
                };
                let next_win =
                    compute_tree_v2_window(total_rows, offset_y, vp_h, item_size, overscan);
                let mut window_changed = false;
                scr_store.update_in_place_silent(
                    &scr_scope,
                    &scr_key,
                    TreeV2State::default,
                    |cur| {
                        cur.scroll_top = offset_y;
                        if cur.last_window_first != next_win.first
                            || cur.last_window_last != next_win.last
                        {
                            cur.last_window_first = next_win.first;
                            cur.last_window_last = next_win.last;
                            window_changed = true;
                        }
                    },
                );
                if window_changed {
                    scr_store.update_in_place(
                        &scr_scope,
                        &scr_key,
                        TreeV2State::default,
                        |_| {},
                    );
                    tx.instant();
                } else {
                    tx.live_only();
                }
            })
            .child(list_col);
        vp = parts.apply_part(TreeV2Part::Viewport, vp, theme);

        let area = el()
            .key(format!("{tree_key}/body-area"))
            .w_full()
            .h(self.height)
            .min_w(0.0)
            .min_h(0.0)
            .clip_x()
            .clip_y()
            .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                tx.live_only();
                h_hov.set_area_hovered(inside);
            })
            .child(vp)
            .child(build_overlay_scrollbar_track(
                handles,
                1,
                &tree_key,
                vp_key,
                sb_visibility,
                sb_style,
            ));

        parts.apply_root(root.child(area), theme)
    }
}

struct TreeV2BuildShared {
    key: String,
    vp_key: String,
    scope: String,
    store: WidgetStore,
    theme: ElTheme,
    nodes: Rc<Vec<TreeV2Node>>,
    flat_meta: Rc<Vec<FlatRowMeta>>,
    check_visuals: HashMap<String, NodeCheckVisual>,
    checked_raw: BTreeSet<String>,
    current_key: Option<String>,
    window: TreeV2Window,
    viewport_height: f32,
    item_size: f32,
    overscan: usize,
    indent: f32,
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
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    render_content: Option<TreeV2RenderContentFn>,
    props: TreeV2Props,
    parts: Rc<PartModifiers<TreeV2Part>>,
    on_node_click: Option<TreeV2NodeClickFn>,
    on_node_expand: Option<TreeV2ExpandChangeFn>,
    on_node_collapse: Option<TreeV2ExpandChangeFn>,
    on_check_change: Option<TreeV2CheckChangeFn>,
    on_check: Option<TreeV2CheckFn>,
    on_current_change: Option<TreeV2CurrentChangeFn>,
}

fn render_virtual_row(
    row_ref: &FlatRowRef<'_>,
    flat_idx: usize,
    shared: &Rc<TreeV2BuildShared>,
    cx: &UiCtx,
) -> El {
    let node = row_ref.node;
    let theme = &shared.theme;
    let row_key = format!("{}/node/{}", shared.key, node.key);
    let is_leaf = row_ref.is_leaf;
    let is_expanded = row_ref.expanded;
    let visual = shared
        .check_visuals
        .get(&node.key)
        .copied()
        .unwrap_or_default();
    let is_current = shared.current_key.as_deref() == Some(node.key.as_str());

    let mut ctx_info = TreeV2NodeContext {
        level: row_ref.depth + 1,
        expanded: is_expanded,
        checked: visual.checked,
        indeterminate: visual.indeterminate,
        is_current,
        is_leaf,
        disabled: node.disabled,
        class_tag: node.class_tag.clone(),
    };
    if let Some(ref class_fn) = shared.props.node_class {
        ctx_info.class_tag = class_fn(node, &ctx_info).or(ctx_info.class_tag);
    }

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

    let pad_left = row_ref.depth as f32 * shared.indent;

    // Expand chevron: sibling of checkbox & label inside an `aria_disabled(true)` row so it
    // stays hit-testable and clickable even when `node.disabled == true`.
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
    chevron = shared
        .parts
        .apply_part(TreeV2Part::ExpandIcon, chevron, theme);

    let mut row_children = Vec::with_capacity(3);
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
        custom_render(node, &ctx_info, cx)
    } else {
        let custom_color = shared.props.label_color.as_ref().and_then(|f| f(node));
        let label_fg = if node.disabled {
            theme.text_color_disabled
        } else {
            custom_color.unwrap_or(theme.text_color_regular)
        };
        let lbl = text(node.label.clone())
            .font(theme.font_base().lh((theme.font_size_base * 1.5).round()))
            .color(label_fg)
            .truncate()
            .shrink_by(0.0)
            .clip_x();
        shared.parts.apply_part(TreeV2Part::Label, lbl, theme)
    };

    let mut content_wrap = row()
        .key(format!("{}/content/{}", shared.key, node.key))
        .h_full()
        .grow(1.0)
        .min_w(0.0)
        .center_y()
        .child(content_node);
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
    content_wrap = shared
        .parts
        .apply_part(TreeV2Part::Content, content_wrap, theme);
    row_children.push(content_wrap);

    // IMPORTANT: `aria_disabled(true)` keeps disabled rows accessible while leaving child expand
    // chevrons hit-testable and clickable.
    let mut row_builder = MenuRow::new(row_key, palette)
        .role("treeitem")
        .label(node.label.clone())
        .height(shared.item_size)
        .pl(pad_left)
        .pr(4.0)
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

    let hs_store = shared.store.clone();
    let hs_scope = shared.scope.clone();
    let hs_key = format!("{}/hover", shared.key);
    let hover_node_key = node.key.clone();

    let mut row_el = row_builder
        .build(theme)
        .shrink_by(0.0)
        .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
            tx.live_only();
            hs_store.update_in_place_silent(&hs_scope, &hs_key, TreeV2HoverState::default, |st| {
                if inside {
                    st.hovered_key = Some(hover_node_key.clone());
                } else if st.hovered_key.as_deref() == Some(hover_node_key.as_str()) {
                    st.hovered_key = None;
                }
            });
        });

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

    shared.parts.apply_part(TreeV2Part::Row, row_el, theme)
}

fn make_expand_handler(
    node: TreeV2Node,
    was_expanded: bool,
    shared: Rc<TreeV2BuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_expand(&node, was_expanded, &shared, s, tx);
    })
}

fn perform_expand(
    node: &TreeV2Node,
    was_expanded: bool,
    shared: &Rc<TreeV2BuildShared>,
    s: StateAccess<'_>,
    tx: &mut Tx,
) {
    if !was_expanded {
        if !shared.expanded_controlled {
            shared
                .store
                .update_in_place(&shared.scope, &shared.key, TreeV2State::default, |st| {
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
                .update_in_place(&shared.scope, &shared.key, TreeV2State::default, |st| {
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
    node: TreeV2Node,
    was_checked: bool,
    shared: Rc<TreeV2BuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_check(&node, was_checked, &shared, s, tx);
    })
}

fn perform_check(
    node: &TreeV2Node,
    was_checked: bool,
    shared: &Rc<TreeV2BuildShared>,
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
            .update_in_place(&shared.scope, &shared.key, TreeV2State::default, |st| {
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
        let info = TreeV2CheckedInfo {
            checked_keys: ck,
            half_checked_keys: hk,
        };
        cb(s, node, &info, tx);
    }
    tx.instant();
}

fn make_row_click_handler(
    node: TreeV2Node,
    is_leaf: bool,
    was_expanded: bool,
    was_checked: bool,
    shared: Rc<TreeV2BuildShared>,
) -> TxHandler {
    TxHandler::from_erased(move |s, tx| {
        perform_row_click(&node, is_leaf, was_expanded, was_checked, &shared, s, tx);
    })
}

fn perform_row_click(
    node: &TreeV2Node,
    is_leaf: bool,
    was_expanded: bool,
    was_checked: bool,
    shared: &Rc<TreeV2BuildShared>,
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
            .update_in_place(&shared.scope, &shared.key, TreeV2State::default, |st| {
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

fn focus_flat_index(idx: usize, shared: &TreeV2BuildShared, tx: &mut Tx) {
    let Some(target) = shared.flat_meta.get(idx) else {
        return;
    };
    if idx < shared.window.first || idx >= shared.window.last {
        let current_scroll = TreeV2::get_scroll_offset(&shared.store, &shared.scope, &shared.key);
        let next_scroll = TreeV2::compute_scroll_to_offset(
            idx,
            shared.flat_meta.len(),
            current_scroll,
            shared.viewport_height,
            shared.item_size,
            TreeV2ScrollAlignment::Auto,
        );
        let next_win = compute_tree_v2_window(
            shared.flat_meta.len(),
            next_scroll,
            shared.viewport_height,
            shared.item_size,
            shared.overscan,
        );
        shared
            .store
            .update_in_place(&shared.scope, &shared.key, TreeV2State::default, |st| {
                st.scroll_top = next_scroll;
                st.last_window_first = next_win.first;
                st.last_window_last = next_win.last;
            });
        tx.scroll_bar_to(&shared.vp_key, 0.0, next_scroll);
        tx.instant();
    }
    tx.focus(&format!("{}/node/{}", shared.key, target.key), false);
}

fn make_key_handler(
    node: TreeV2Node,
    flat_idx: usize,
    is_leaf: bool,
    is_expanded: bool,
    is_checked: bool,
    shared: Rc<TreeV2BuildShared>,
) -> KeyHandler {
    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd {
            return false;
        }
        let rows = &shared.flat_meta;
        match &ev.key {
            Key::Down => {
                if let Some(next_idx) = rows
                    .iter()
                    .enumerate()
                    .skip(flat_idx + 1)
                    .find(|(_, r)| !r.disabled)
                    .map(|(i, _)| i)
                {
                    focus_flat_index(next_idx, &shared, tx);
                }
                true
            }
            Key::Up => {
                if let Some(prev_idx) = rows[..flat_idx]
                    .iter()
                    .enumerate()
                    .rev()
                    .find(|(_, r)| !r.disabled)
                    .map(|(i, _)| i)
                {
                    focus_flat_index(prev_idx, &shared, tx);
                }
                true
            }
            Key::Home => {
                if let Some(first_idx) = rows.iter().position(|r| !r.disabled) {
                    focus_flat_index(first_idx, &shared, tx);
                }
                true
            }
            Key::End => {
                if let Some(last_idx) = rows.iter().rposition(|r| !r.disabled) {
                    focus_flat_index(last_idx, &shared, tx);
                }
                true
            }
            Key::Right => {
                if !is_leaf && !is_expanded {
                    perform_expand(&node, false, &shared, s, tx);
                } else if !is_leaf
                    && let Some(cur) = rows.get(flat_idx)
                    && let Some(child_idx) = rows
                        .iter()
                        .enumerate()
                        .skip(flat_idx + 1)
                        .take_while(|(_, r)| r.depth > cur.depth)
                        .find(|(_, r)| !r.disabled)
                        .map(|(i, _)| i)
                {
                    focus_flat_index(child_idx, &shared, tx);
                }
                true
            }
            Key::Left => {
                if !is_leaf && is_expanded {
                    perform_expand(&node, true, &shared, s, tx);
                } else if let Some(ref pk) = rows.get(flat_idx).and_then(|r| r.parent_key.as_ref())
                    && let Some(parent_idx) = rows.iter().position(|r| r.key == **pk)
                {
                    focus_flat_index(parent_idx, &shared, tx);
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

// --- Pure tree data & state algorithms ---

fn default_filter_match(query: &str, node: &TreeV2Node) -> bool {
    node.label.to_lowercase().contains(&query.to_lowercase())
}

fn find_node<'a>(nodes: &'a [TreeV2Node], key: &str) -> Option<&'a TreeV2Node> {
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

fn collect_all_expandable_keys(nodes: &[TreeV2Node], out: &mut BTreeSet<String>) {
    for n in nodes {
        if !n.children.is_empty() {
            out.insert(n.key.clone());
            collect_all_expandable_keys(&n.children, out);
        }
    }
}

fn collect_ancestor_keys(nodes: &[TreeV2Node], target: &str, out: &mut Vec<String>) -> bool {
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

fn collapse_siblings(nodes: &[TreeV2Node], target_key: &str, expanded: &mut BTreeSet<String>) {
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
    node: &TreeV2Node,
    query: &str,
    predicate: &TreeV2FilterMethodFn,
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

fn collect_visible_refs<'a>(
    nodes: &'a [TreeV2Node],
    parent_key: Option<&'a str>,
    depth: usize,
    is_filtering: bool,
    visible_keys: &BTreeSet<String>,
    effective_expanded: &BTreeSet<String>,
    out: &mut Vec<FlatRowRef<'a>>,
) {
    for n in nodes {
        if is_filtering && !visible_keys.contains(&n.key) {
            continue;
        }
        let is_leaf = n.effective_is_leaf();
        let expanded = !is_leaf && effective_expanded.contains(&n.key);
        out.push(FlatRowRef {
            node: n,
            parent_key,
            depth,
            is_leaf,
            expanded,
        });
        if expanded && !n.children.is_empty() {
            collect_visible_refs(
                &n.children,
                Some(&n.key),
                depth + 1,
                is_filtering,
                visible_keys,
                effective_expanded,
                out,
            );
        }
    }
}

fn expand_initial_checked(
    nodes: &[TreeV2Node],
    wanted: &BTreeSet<String>,
    check_strictly: bool,
) -> BTreeSet<String> {
    if check_strictly {
        return wanted.clone();
    }
    let mut out = BTreeSet::new();
    fn visit(
        nodes: &[TreeV2Node],
        wanted: &BTreeSet<String>,
        parent_hit: bool,
        out: &mut BTreeSet<String>,
    ) {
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
    nodes: &[TreeV2Node],
    checked_raw: &BTreeSet<String>,
    check_strictly: bool,
) -> HashMap<String, NodeCheckVisual> {
    let mut out = HashMap::with_capacity(nodes.len());
    fn visit(
        node: &TreeV2Node,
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
    nodes: &[TreeV2Node],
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
        if check_descendants
            && let Some(target) = find_node(nodes, target_key)
        {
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

fn set_descendants_strict(node: &TreeV2Node, checked: bool, out: &mut BTreeSet<String>) {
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

fn set_leaves_cascaded(node: &TreeV2Node, checked: bool, out: &mut BTreeSet<String>) {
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
    nodes: &[TreeV2Node],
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
    nodes: &[TreeV2Node],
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

#[cfg(test)]
mod tests {
    use rune::Runtime;
    use ep_primitives::testing::{RuneTestHarness, run_matrix};
    use ep_tokens::locale::ElLocale;

    use super::*;

    fn sample_nodes() -> Vec<TreeV2Node> {
        vec![
            TreeV2Node::new("1", "Level one 1").children([
                TreeV2Node::new("1-1", "Level two 1-1").children([
                    TreeV2Node::new("1-1-1", "Level three 1-1-1"),
                    TreeV2Node::new("1-1-2", "Level three 1-1-2"),
                ]),
            ]),
            TreeV2Node::new("2", "Level one 2").children([
                TreeV2Node::new("2-1", "Level two 2-1"),
                TreeV2Node::new("2-2", "Level two 2-2"),
            ]),
        ]
    }

    fn disabled_branch_nodes() -> Vec<TreeV2Node> {
        vec![TreeV2Node::new("1", "Level one 1").children([
            TreeV2Node::new("2", "Level two disabled")
                .disabled(true)
                .children([
                    TreeV2Node::new("2-1", "Level three 2-1"),
                    TreeV2Node::new("2-2", "Level three 2-2").disabled(true),
                ]),
        ])]
    }

    /// Generates a deterministic 2,000+ node tree (`40` roots × `5` branches × `10` leaves = `2,240` nodes).
    fn large_tree_nodes() -> Vec<TreeV2Node> {
        (1..=40)
            .map(|r| {
                let rk = format!("node-{r}");
                let branches = (1..=5).map(|b| {
                    let bk = format!("{rk}-{b}");
                    let leaves = (1..=10)
                        .map(|l| {
                            let lk = format!("{bk}-{l}");
                            TreeV2Node::leaf(lk.clone(), lk)
                        })
                        .collect::<Vec<_>>();
                    TreeV2Node::new(bk.clone(), bk).children(leaves)
                })
                .collect::<Vec<_>>();
                TreeV2Node::new(rk.clone(), rk).children(branches)
            })
            .collect()
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements().iter().any(|e| e.key.as_deref() == Some(key))
    }

    fn count_treeitem_rows<S: 'static>(rt: &Runtime<S>, prefix: &str) -> usize {
        let needle = format!("{prefix}/node/");
        rt.elements()
            .iter()
            .filter(|e| e.key.as_deref().is_some_and(|k| k.starts_with(&needle)))
            .count()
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
    fn window_math_bounds_and_exact_total_height() {
        let empty = compute_tree_v2_window(0, 0.0, 200.0, 26.0, 4);
        assert_eq!(empty.first, 0);
        assert_eq!(empty.last, 0);
        assert_eq!(empty.total_height, 0.0);

        let top = compute_tree_v2_window(2240, 0.0, 200.0, 26.0, 4);
        assert_eq!(top.first, 0);
        assert_eq!(top.last, 12);
        assert_eq!(top.top_spacer, 0.0);
        assert!((top.bottom_spacer - (2240 - 12) as f32 * 26.0).abs() < 1e-3);
        assert!(
            (top.top_spacer + top.rendered_count() as f32 * 26.0 + top.bottom_spacer
                - top.total_height)
                .abs()
                < 1e-2
        );

        let mid = compute_tree_v2_window(2240, 500.0 * 26.0, 200.0, 26.0, 4);
        assert_eq!(mid.first, 496);
        assert_eq!(mid.last, 512);
        assert!((mid.top_spacer - 496.0 * 26.0).abs() < 1e-3);
        assert!(
            (mid.top_spacer + mid.rendered_count() as f32 * 26.0 + mid.bottom_spacer
                - mid.total_height)
                .abs()
                < 1e-2
        );

        let bottom = compute_tree_v2_window(2240, 999_999.0, 200.0, 26.0, 4);
        assert_eq!(bottom.last, 2240);
        assert_eq!(bottom.bottom_spacer, 0.0);
        assert!(bottom.rendered_count() <= 16);

        let nan_case = compute_tree_v2_window(2240, f32::NAN, 200.0, 26.0, 4);
        assert_eq!(nan_case.first, 0);
        assert_eq!(nan_case.top_spacer, 0.0);
    }

    #[test]
    fn virtualizes_2000_plus_nodes_to_o_visible_rows() {
        let nodes = large_tree_nodes();
        let mut expanded = BTreeSet::new();
        collect_all_expandable_keys(&nodes, &mut expanded);
        let flat = TreeV2::flatten_nodes(&nodes, &expanded, None, None);
        assert!(
            flat.len() >= 2000,
            "expected >= 2000 flattened nodes, got {}",
            flat.len()
        );
        let target_key = flat[500].key.clone();

        let nodes_for_view = nodes.clone();
        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-big", nodes_for_view.clone())
                        .height(200.0)
                        .item_size(26.0)
                        .overscan(4)
                        .default_expand_all(true)
                        .build(cx),
                )
            },
            (480.0, 320.0),
        );
        h.step(0.016);
        h.assert_no_duplicate_keys();

        let initial_rendered = count_treeitem_rows(h.runtime(), "tv2-big");
        assert!(
            initial_rendered > 0 && initial_rendered <= 20,
            "expected O(visible) rows on 2240 nodes, got {initial_rendered}"
        );
        assert!(has_key(h.runtime(), "tv2-big/spacer-bottom"));
        assert!(!has_key(h.runtime(), "tv2-big/spacer-top"));

        // Scroll to row 500 and confirm window moves while keeping rendered row count O(visible).
        TreeV2::set_scroll_offset(&h.store(), "", "tv2-big", 500.0 * 26.0);
        h.invalidate();
        h.step(0.016);

        let scrolled_rendered = count_treeitem_rows(h.runtime(), "tv2-big");
        assert!(
            scrolled_rendered > 0 && scrolled_rendered <= 20,
            "expected O(visible) rows after scroll, got {scrolled_rendered}"
        );
        assert!(has_key(h.runtime(), "tv2-big/spacer-top"));
        assert!(
            has_key(h.runtime(), &format!("tv2-big/node/{target_key}")),
            "row 500 ({target_key}) must be mounted in scrolled window"
        );
        assert!(
            !has_key(h.runtime(), "tv2-big/node/node-1"),
            "row 0 must be virtualized out when scrolled to row 500"
        );
    }

    #[test]
    fn expand_and_collapse_and_accordion_update_visible_rows() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-acc", sample_nodes())
                        .height(240.0)
                        .accordion(true)
                        .build(cx),
                )
            },
            (420.0, 320.0),
        );
        h.step(0.016);
        assert!(has_key(h.runtime(), "tv2-acc/node/1"));
        assert!(!has_key(h.runtime(), "tv2-acc/node/1-1"));

        click_key(h.runtime_mut(), "tv2-acc/expand/1");
        assert!(has_key(h.runtime(), "tv2-acc/node/1-1"));
        assert!(!has_key(h.runtime(), "tv2-acc/node/2-1"));

        click_key(h.runtime_mut(), "tv2-acc/expand/2");
        assert!(!has_key(h.runtime(), "tv2-acc/node/1-1"));
        assert!(has_key(h.runtime(), "tv2-acc/node/2-1"));

        click_key(h.runtime_mut(), "tv2-acc/expand/2");
        assert!(!has_key(h.runtime(), "tv2-acc/node/2-1"));
    }

    #[test]
    fn disabled_row_uses_aria_disabled_and_chevron_stays_clickable() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-dis", disabled_branch_nodes())
                        .height(240.0)
                        .show_checkbox(true)
                        .default_expanded_keys(["1"])
                        .build(cx),
                )
            },
            (420.0, 320.0),
        );
        h.step(0.016);

        assert!(has_key(h.runtime(), "tv2-dis/node/2"));
        assert!(!has_key(h.runtime(), "tv2-dis/node/2-1"));

        // Expand chevron inside `aria_disabled(true)` row MUST remain clickable.
        click_key(h.runtime_mut(), "tv2-dis/expand/2");
        assert!(
            has_key(h.runtime(), "tv2-dis/node/2-1"),
            "expand chevron inside disabled row must remain clickable"
        );
        assert!(has_key(h.runtime(), "tv2-dis/node/2-2"));

        // Disabled checkbox MUST NOT toggle.
        click_key(h.runtime_mut(), "tv2-dis/check/2");
        assert!(
            TreeV2::get_checked_keys(
                &h.store(),
                "",
                "tv2-dis",
                false,
                &disabled_branch_nodes(),
                false
            )
            .is_empty()
        );

        // Clicking chevron again collapses children.
        click_key(h.runtime_mut(), "tv2-dis/expand/2");
        assert!(!has_key(h.runtime(), "tv2-dis/node/2-1"));
    }

    #[test]
    fn checkbox_cascade_indeterminate_and_check_strictly() {
        let nodes = sample_nodes();
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-ck", sample_nodes())
                        .height(280.0)
                        .show_checkbox(true)
                        .default_expand_all(true)
                        .build(cx),
                )
            },
            (420.0, 320.0),
        );
        h.step(0.016);

        click_key(h.runtime_mut(), "tv2-ck/check/1-1-1");
        assert!(has_key(h.runtime(), "tv2-ck/cb/1-1-1-check"));
        assert!(has_key(h.runtime(), "tv2-ck/cb/1-1-mixed"));
        assert!(has_key(h.runtime(), "tv2-ck/cb/1-mixed"));
        assert_eq!(
            TreeV2::get_checked_keys(&h.store(), "", "tv2-ck", true, &nodes, false),
            vec!["1-1-1".to_owned()]
        );

        click_key(h.runtime_mut(), "tv2-ck/check/1-1-2");
        assert!(has_key(h.runtime(), "tv2-ck/cb/1-1-check"));
        assert!(has_key(h.runtime(), "tv2-ck/cb/1-check"));

        let mut hs = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-strict", sample_nodes())
                        .height(280.0)
                        .show_checkbox(true)
                        .check_strictly(true)
                        .default_expand_all(true)
                        .build(cx),
                )
            },
            (420.0, 320.0),
        );
        hs.step(0.016);
        click_key(hs.runtime_mut(), "tv2-strict/check/1");
        assert!(has_key(hs.runtime(), "tv2-strict/cb/1-check"));
        assert!(!has_key(hs.runtime(), "tv2-strict/cb/1-1-check"));
        assert!(!has_key(hs.runtime(), "tv2-strict/cb/1-1-mixed"));
    }

    #[test]
    fn filter_reveals_ancestors_and_empty_uses_lazy_locale() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-flt", sample_nodes())
                        .height(240.0)
                        .build(cx),
                )
            },
            (420.0, 320.0),
        );
        h.step(0.016);
        TreeV2::filter(&h.store(), "", "tv2-flt", "1-1-2");
        h.invalidate();
        h.step(0.016);

        assert!(has_key(h.runtime(), "tv2-flt/node/1"));
        assert!(has_key(h.runtime(), "tv2-flt/node/1-1"));
        assert!(has_key(h.runtime(), "tv2-flt/node/1-1-2"));
        assert!(!has_key(h.runtime(), "tv2-flt/node/1-1-1"));
        assert!(!has_key(h.runtime(), "tv2-flt/node/2"));

        // Non-matching filter renders empty block with lazy `zh-CN` locale copy.
        let mut hz = RuneTestHarness::new(
            (),
            |_, cx| {
                let zh = ElLocale::zh_cn();
                let zcx = cx.with_locale(zh);
                col().w_full().child(
                    TreeV2::new("tv2-empty-zh", sample_nodes())
                        .height(200.0)
                        .filter_text("zzzz-no-match")
                        .build(&zcx),
                )
            },
            (420.0, 240.0),
        );
        hz.step(0.016);
        assert!(has_key(hz.runtime(), "tv2-empty-zh/empty"));
        assert!(
            hz.runtime()
                .elements()
                .iter()
                .any(|e| e.text.as_deref() == Some("暂无数据"))
        );
    }

    #[test]
    fn zero_fps_idle_silent_hover_no_sticky_focus_and_8way_matrix() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-mat", sample_nodes())
                        .height(240.0)
                        .show_checkbox(true)
                        .highlight_current(true)
                        .default_expand_all(true)
                        .build(cx),
                )
            },
            (480.0, 320.0),
        );
        h.step(0.016);
        h.assert_no_duplicate_keys();
        h.assert_motion_curve_and_zero_fps_idle("tv2-mat/node/1", 0.016, 0.4);

        // Disable Rune's debug `LIVE_ONLY_CHECK` (0.25s post-commit spot-check commit) after the
        // 0.4s idle window so this test measures real handler-triggered rebuilds (matches Rune's
        // `live_only.rs` integration tests).
        h.runtime_mut().check_live_only(false);

        // Silent hover tracking triggers 0 view rebuilds and clears on pointer exit.
        let rebuilds0 = h.runtime().stats.rebuilds;
        let (r1, _) = h.runtime().presented("tv2-mat/node/1").unwrap();
        h.runtime_mut()
            .pointer_move(r1[0] + 40.0, r1[1] + r1[3] * 0.5);
        h.step(0.016);
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "pointer hover must not trigger view rebuilds"
        );
        h.runtime_mut().pointer_move(470.0, 310.0);
        h.step(0.016);
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "pointer exit must not trigger view rebuilds"
        );
        assert!(
            h.runtime().live_only_warnings().is_empty(),
            "silent hover must produce zero live_only warnings: {:?}",
            h.runtime().live_only_warnings()
        );

        // Clicking row does not leave sticky mouse focus ring.
        click_key(h.runtime_mut(), "tv2-mat/content/1");
        h.assert_no_sticky_mouse_focus();

        let report = run_matrix(
            (480.0, 320.0),
            || (),
            |_, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-mx", Vec::<TreeV2Node>::new())
                        .height(200.0)
                        .show_checkbox(true)
                        .build(cx),
                )
            },
            |mh, _| {
                mh.assert_no_duplicate_keys();
            },
        );
        assert_eq!(report.variants.len(), 8);
    }

    #[test]
    fn shared_rc_nodes_zero_copy_scroll_and_cache() {
        let nodes = Rc::new(
            (0..50)
                .map(|r| {
                    TreeV2Node::new(format!("r-{r}"), format!("Root {r}")).children(
                        (0..10).map(|c| TreeV2Node::leaf(format!("r-{r}-{c}"), format!("Leaf {r}-{c}"))),
                    )
                })
                .collect::<Vec<_>>(),
        );
        let mut h = RuneTestHarness::new(
            nodes,
            |data, cx| {
                col().w_full().child(
                    TreeV2::new("tv2-rc", Rc::clone(data))
                        .height(220.0)
                        .default_expanded_keys(vec!["r-0".to_owned(), "r-1".to_owned()])
                        .build(cx),
                )
            },
            (480.0, 280.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.find("tv2-rc/node/r-0").is_some());
        assert!(h.next_wake().is_none());
    }
}
