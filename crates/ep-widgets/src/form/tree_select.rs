//! Element Plus `2.14.10` `TreeSelect`, `TreeSelectNode`, and `TreeSelectNodeContext` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/tree-select/` and
//! `.ref/element-plus/packages/theme-chalk/src/{tree-select,tree}.scss`.
//!
//! Built strictly on `ep_primitives::primitives::{FieldChrome, FieldClearButton, PopperFrame,
//! PopupDismiss, MenuSurfaceCard, MenuRow, MenuRowPalette, MenuFocusState, PopupSearchBox,
//! CheckIndicator, SelectionTag, SelectionOverflowTag, OverlayScrollbar, CircularArc,
//! attach_menu_kb_pointer_exit, handle_menu_key}` and `crate::feedback::Tooltip`.
//!
//! Feature-gate invariant: `form` depends only on `basic` + `feedback` (zero `crate::data::*`
//! imports); [`TreeSelectNode`] is self-contained inside this module.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, Key, KeyHandler, Live, LoopSpec, ScrollPos, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_UP, CARET_RIGHT, ElIcon};
use ep_primitives::primitives::IconSource;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, CircularArc, CircularArcCap,
    FieldChrome, FieldClearButton, MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind,
    MenuRow, MenuRowPalette, MenuSurfaceCard, OverlayScrollBarInsets, OverlayScrollBarStyle,
    PartModifiers, PopperFrame, PopupDismiss, PopupSearchBox, PopupWidthMode, ScrollBarConfig,
    ScrollBarVisibility, SelectionOverflowTag, SelectionTag, attach_menu_kb_pointer_exit,
    build_overlay_scrollbar_track, get_or_init_overlay_scrollbar_handles, handle_menu_key,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement, ValidateStatus, Variant};

use crate::feedback::Tooltip;

/// Default maximum dropdown height matching Element Plus `--el-select-dropdown-max-height`.
pub const DEFAULT_TREE_SELECT_MAX_HEIGHT: f32 = 274.0;
/// Default horizontal indentation per nesting level (`--el-tree-indent` default).
pub const DEFAULT_TREE_SELECT_INDENT: f32 = 18.0;
/// Default height of a single tree node row (`--el-tree-node-content-height`).
pub const DEFAULT_TREE_SELECT_NODE_HEIGHT: f32 = 26.0;
/// Default fallback width when the trigger has not been measured yet.
const TREE_SELECT_FALLBACK_WIDTH: f32 = 240.0;
/// Gap between trigger and popper card in logical points.
const TREE_SELECT_POPUP_GAP: f32 = 6.0;
const TREE_SELECT_PLAIN_POPUP_GAP: f32 = 4.0;
/// Square hit area around the expand chevron matching `tree.scss` padding.
const EXPAND_HITBOX_SIZE: f32 = 24.0;
/// Right margin between checkbox indicator and node label (`tree.scss` `margin-right: 8px`).
const CHECKBOX_RIGHT_GAP: f32 = 8.0;
/// Default loading spinner rotation period in seconds.
const LOADING_ROTATE_PERIOD_SECS: f64 = 2.0;

/// Callback invoked when a single-select value changes.
pub type TreeSelectChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when a multi-select value list changes.
pub type TreeSelectMultiChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;
/// Callback invoked when the filter query changes.
pub type TreeSelectFilterFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Per-node filter predicate `(query, node) -> visible`.
pub type TreeSelectFilterNodeFn = Rc<dyn Fn(&str, &TreeSelectNode) -> bool>;
/// Callback invoked when the dropdown open state changes.
pub type TreeSelectOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Lazy child loader `(node, level) -> Ok(children) | Err(message)`.
///
/// For root lazy loading (`lazy(true)` with empty `data`), invoked once with a synthetic root
/// node (`value == ""`, `level == 0`).
pub type TreeSelectLoadFn = Rc<dyn Fn(&TreeSelectNode, usize) -> Result<Vec<TreeSelectNode>, String>>;
/// Custom node content renderer `(node, ctx, ui_cx) -> El`.
pub type TreeSelectRenderContentFn = Rc<dyn Fn(&TreeSelectNode, &TreeSelectNodeContext, &UiCtx) -> El>;
/// Custom tag renderer for multiple selection `(ui_cx, value, label) -> El`.
pub type TreeSelectTagRenderFn = Rc<dyn Fn(&UiCtx, &str, &str) -> El>;

/// Semantic sub-parts of [`TreeSelect`] customizable via [`PartModifiers<TreeSelectPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TreeSelectPart {
    Root,
    Trigger,
    Selection,
    Suffix,
    ClearButton,
    Popup,
    Search,
    Header,
    List,
    NodeRow,
    Footer,
    Empty,
}

/// Self-contained hierarchical node for [`TreeSelect`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeSelectNode {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub is_leaf: Option<bool>,
    pub children: Vec<TreeSelectNode>,
    pub class_tag: Option<String>,
    pub meta: Option<String>,
}

impl TreeSelectNode {
    /// Creates an enabled node with unique `value` (node key) and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            is_leaf: None,
            children: Vec::new(),
            class_tag: None,
            meta: None,
        }
    }

    /// Creates a leaf node explicitly marked with `is_leaf = Some(true)`.
    pub fn leaf(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self::new(value, label).is_leaf(true)
    }

    /// Marks this node disabled (uses `.aria_disabled(true)` so its expand chevron stays clickable).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Explicitly sets whether this node is a leaf (primarily used in `lazy` mode).
    pub fn is_leaf(mut self, is_leaf: bool) -> Self {
        self.is_leaf = Some(is_leaf);
        self
    }

    /// Replaces child nodes with `children`.
    pub fn children(mut self, children: impl IntoIterator<Item = TreeSelectNode>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    /// Appends one child node.
    pub fn child(mut self, child: TreeSelectNode) -> Self {
        self.children.push(child);
        self
    }

    /// Attaches an optional semantic class tag (for custom styling hooks).
    pub fn class_tag(mut self, tag: impl Into<String>) -> Self {
        self.class_tag = Some(tag.into());
        self
    }

    /// Attaches optional opaque metadata text.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Unique node key / value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Display label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether this node is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Child nodes slice.
    pub fn children_slice(&self) -> &[TreeSelectNode] {
        &self.children
    }

    /// Resolves whether this node should be treated as a leaf given `lazy` and loaded children.
    pub fn effective_is_leaf(&self, lazy: bool, loaded: Option<&[TreeSelectNode]>) -> bool {
        if let Some(explicit) = self.is_leaf {
            return explicit;
        }
        if let Some(kids) = loaded {
            return kids.is_empty();
        }
        if !self.children.is_empty() {
            return false;
        }
        !lazy
    }
}

/// Runtime state snapshot passed to custom [`TreeSelect::render_content`] renderers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeSelectNodeContext {
    pub level: usize,
    pub expanded: bool,
    pub checked: bool,
    pub indeterminate: bool,
    pub selected: bool,
    pub is_leaf: bool,
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct NodeCheckVisual {
    checked: bool,
    indeterminate: bool,
}

/// Private wrapper for trigger window-space rect used by [`PopupDismiss::attach_outside_press`].
#[derive(Clone)]
struct TreeSelectTriggerRect(Live<[f32; 4]>);

impl Default for TreeSelectTriggerRect {
    fn default() -> Self {
        Self(Live::new([f32::NAN; 4]))
    }
}

/// Uncontrolled runtime state stored per `(cx.scope(), key)` in [`WidgetStore`].
#[derive(Clone, Debug, Default)]
struct TreeSelectState {
    initialized: bool,
    expanded_initialized: bool,
    open: bool,
    single_value: Option<String>,
    multi_values: Vec<String>,
    expanded_keys: BTreeSet<String>,
    filter_query: String,
    loaded_children: HashMap<String, Vec<TreeSelectNode>>,
    load_errors: HashMap<String, String>,
    root_loaded: bool,
}

#[derive(Clone)]
struct NavNode {
    nav_id: String,
    disabled: bool,
}

impl MenuNavItem for NavNode {
    fn nav_id(&self) -> &str {
        &self.nav_id
    }

    fn nav_disabled(&self) -> bool {
        self.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

#[derive(Clone, Copy)]
struct TreeSelectMetrics {
    min_h: f32,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    font_size: f32,
    line_height: f32,
    tag_h: f32,
    tag_font_size: f32,
    icon_size: f32,
    row_h: f32,
}

fn tree_select_metrics(theme: &ElTheme, size: ComponentSize, row_h_override: Option<f32>) -> TreeSelectMetrics {
    let base_row_h = row_h_override.unwrap_or(DEFAULT_TREE_SELECT_NODE_HEIGHT);
    match size {
        ComponentSize::Large => TreeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Large),
            pad_x: 15.0,
            pad_y: 4.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_small,
            icon_size: 14.0,
            row_h: row_h_override.unwrap_or((base_row_h + 4.0).max(30.0)),
        },
        ComponentSize::Default => TreeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Default),
            pad_x: 11.0,
            pad_y: 3.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_extra_small,
            icon_size: 14.0,
            row_h: base_row_h,
        },
        ComponentSize::Small => TreeSelectMetrics {
            min_h: theme.size_height(ComponentSize::Small),
            pad_x: 7.0,
            pad_y: 2.0,
            gap: 4.0,
            font_size: theme.font_size_extra_small,
            line_height: 20.0,
            tag_h: 18.0,
            tag_font_size: (theme.font_size_extra_small - 1.0).max(10.0),
            icon_size: 12.0,
            row_h: row_h_override.unwrap_or(24.0),
        },
    }
}

/// Element Plus `2.14.10` `TreeSelect` builder (`<el-tree-select>`).
pub struct TreeSelect {
    key: String,
    data: Vec<TreeSelectNode>,
    cache_data: Vec<TreeSelectNode>,
    node_key: String,
    value: Option<Option<String>>,
    default_value: Option<String>,
    values: Option<Vec<String>>,
    default_values: Vec<String>,
    multiple: bool,
    multiple_limit: usize,
    collapse_tags: bool,
    collapse_tags_tooltip: bool,
    max_collapse_tags: usize,
    show_checkbox: bool,
    check_strictly: bool,
    check_on_click_node: bool,
    check_descendants: bool,
    default_expand_all: bool,
    default_expanded_keys: Vec<String>,
    expanded_keys: Option<BTreeSet<String>>,
    expand_on_click_node: bool,
    render_after_expand: bool,
    indent: f32,
    node_height: Option<f32>,
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    filterable: bool,
    filter_method: Option<TreeSelectFilterFn>,
    filter_node_method: Option<TreeSelectFilterNodeFn>,
    lazy: bool,
    load_fn: Option<TreeSelectLoadFn>,
    clearable: bool,
    disabled: bool,
    loading: bool,
    loading_text: Option<String>,
    empty_text: Option<String>,
    no_match_text: Option<String>,
    placeholder: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    width: Option<f32>,
    fit_input_width: bool,
    placement: Placement,
    max_height: Option<f32>,
    open: Option<bool>,
    show_arrow: bool,
    prefix: Option<El>,
    header: Option<El>,
    footer: Option<El>,
    render_content: Option<TreeSelectRenderContentFn>,
    tag_renderer: Option<TreeSelectTagRenderFn>,
    on_change: Option<TreeSelectChangeFn>,
    on_multi_change: Option<TreeSelectMultiChangeFn>,
    on_clear: Option<TxHandler>,
    on_filter: Option<TreeSelectFilterFn>,
    on_open_change: Option<TreeSelectOpenChangeFn>,
    parts: PartModifiers<TreeSelectPart>,
}

impl TreeSelect {
    /// Creates a new [`TreeSelect`] keyed at `key` with Element Plus `2.14.10` defaults.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            data: Vec::new(),
            cache_data: Vec::new(),
            node_key: "value".into(),
            value: None,
            default_value: None,
            values: None,
            default_values: Vec::new(),
            multiple: false,
            multiple_limit: 0,
            collapse_tags: false,
            collapse_tags_tooltip: false,
            max_collapse_tags: 1,
            show_checkbox: false,
            check_strictly: false,
            check_on_click_node: false,
            check_descendants: false,
            default_expand_all: false,
            default_expanded_keys: Vec::new(),
            expanded_keys: None,
            expand_on_click_node: true,
            render_after_expand: true,
            indent: DEFAULT_TREE_SELECT_INDENT,
            node_height: None,
            expand_icon: None,
            expand_icon_size: 12.0,
            filterable: false,
            filter_method: None,
            filter_node_method: None,
            lazy: false,
            load_fn: None,
            clearable: false,
            disabled: false,
            loading: false,
            loading_text: None,
            empty_text: None,
            no_match_text: None,
            placeholder: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            width: None,
            fit_input_width: false,
            placement: Placement::BottomStart,
            max_height: None,
            open: None,
            show_arrow: true,
            prefix: None,
            header: None,
            footer: None,
            render_content: None,
            tag_renderer: None,
            on_change: None,
            on_multi_change: None,
            on_clear: None,
            on_filter: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets hierarchical tree data.
    pub fn data(mut self, data: impl IntoIterator<Item = TreeSelectNode>) -> Self {
        self.data = data.into_iter().collect();
        self
    }

    /// Supplies cached label metadata for pre-selected lazy nodes before they are loaded.
    pub fn cache_data(mut self, cache_data: impl IntoIterator<Item = TreeSelectNode>) -> Self {
        self.cache_data = cache_data.into_iter().collect();
        self
    }

    /// Records the conceptual node key field name (`"value"` by default, e.g. `"id"`).
    pub fn node_key(mut self, node_key: impl Into<String>) -> Self {
        self.node_key = node_key.into();
        self
    }

    /// Sets controlled single-select value.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sets optional controlled single-select value (`Some(None)` = explicitly cleared).
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = Some(value);
        self
    }

    /// Seeds uncontrolled initial single-select value in [`WidgetStore`].
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets controlled multi-select values.
    pub fn values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.values = Some(values.into_iter().collect());
        self
    }

    /// Sets optional controlled multi-select values.
    pub fn values_opt(mut self, values: Option<Vec<String>>) -> Self {
        self.values = values;
        self
    }

    /// Seeds uncontrolled initial multi-select values in [`WidgetStore`].
    pub fn default_values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.default_values = values.into_iter().collect();
        self
    }

    /// Enables multi-selection mode with [`SelectionTag`] chips.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Maximum selectable items in multiple mode (`0` = unlimited).
    pub fn multiple_limit(mut self, limit: usize) -> Self {
        self.multiple_limit = limit;
        self
    }

    /// Collapses overflow multi-select chips into a `+N ...` pill.
    pub fn collapse_tags(mut self, collapse: bool) -> Self {
        self.collapse_tags = collapse;
        self
    }

    /// Shows a light [`Tooltip`] listing collapsed tags when hovering the overflow pill.
    pub fn collapse_tags_tooltip(mut self, show: bool) -> Self {
        self.collapse_tags_tooltip = show;
        self
    }

    /// Maximum visible tags before collapsing (default `1`).
    pub fn max_collapse_tags(mut self, max: usize) -> Self {
        self.max_collapse_tags = max.max(1);
        self
    }

    /// Renders tri-state [`CheckIndicator`] checkboxes on every tree node row.
    pub fn show_checkbox(mut self, show: bool) -> Self {
        self.show_checkbox = show;
        self
    }

    /// Decouples parent and child selection state and allows selecting non-leaf branches.
    pub fn check_strictly(mut self, strictly: bool) -> Self {
        self.check_strictly = strictly;
        self
    }

    /// Checks or selects a node when clicking anywhere on its row content.
    pub fn check_on_click_node(mut self, enabled: bool) -> Self {
        self.check_on_click_node = enabled;
        self
    }

    /// Cascades strict-mode check toggles to descendant nodes when enabled.
    pub fn check_descendants(mut self, enabled: bool) -> Self {
        self.check_descendants = enabled;
        self
    }

    /// Initially expands all non-leaf nodes.
    pub fn default_expand_all(mut self, expand_all: bool) -> Self {
        self.default_expand_all = expand_all;
        self
    }

    /// Seeds initially expanded node values in [`WidgetStore`].
    pub fn default_expanded_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.default_expanded_keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Sets controlled expanded node values.
    pub fn expanded_keys<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.expanded_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// Controls whether clicking a branch label expands/collapses it (default `true`).
    pub fn expand_on_click_node(mut self, enabled: bool) -> Self {
        self.expand_on_click_node = enabled;
        self
    }

    /// Mirrors Element Plus `render-after-expand` (default `true`).
    pub fn render_after_expand(mut self, enabled: bool) -> Self {
        self.render_after_expand = enabled;
        self
    }

    /// Horizontal indentation per nesting level in logical points (default `18.0`).
    pub fn indent(mut self, indent: f32) -> Self {
        self.indent = indent.max(0.0);
        self
    }

    /// Overrides tree row height in logical points.
    pub fn node_height(mut self, height: f32) -> Self {
        self.node_height = Some(height.max(18.0));
        self
    }

    /// Overrides the expand chevron icon (defaults to official Element Plus `CARET_RIGHT`).
    pub fn expand_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.expand_icon = Some(icon.into());
        self
    }

    /// Sets the expand chevron icon size in logical points (default `12.0`).
    pub fn expand_icon_size(mut self, size: f32) -> Self {
        self.expand_icon_size = size.max(8.0);
        self
    }

    /// Enables live filtering via the embedded [`PopupSearchBox`].
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Custom external filter callback invoked when the search query changes (disables built-in
    /// filtering so caller-supplied `data` drives visible nodes).
    pub fn filter_method<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.filter_method = Some(Rc::new(move |s, q, tx| {
            f(s.downcast::<S>(), q, tx);
        }));
        self
    }

    /// State-erased custom external filter callback.
    pub fn filter_method_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.filter_method = Some(Rc::new(move |_, q, tx| f(q, tx)));
        self
    }

    /// Custom per-node filter predicate `(query, node) -> visible`.
    pub fn filter_node_method(
        mut self,
        f: impl Fn(&str, &TreeSelectNode) -> bool + 'static,
    ) -> Self {
        self.filter_node_method = Some(Rc::new(f));
        self
    }

    /// Enables lazy loading of child nodes (and root nodes if `data` is empty).
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Registers the lazy child loader `(node, level) -> Result<Vec<TreeSelectNode>, String>`.
    pub fn load_fn(
        mut self,
        f: impl Fn(&TreeSelectNode, usize) -> Result<Vec<TreeSelectNode>, String> + 'static,
    ) -> Self {
        self.load_fn = Some(Rc::new(f));
        self
    }

    /// Displays [`FieldClearButton`] when a value is selected.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Disables the entire control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the WGSL [`CircularArc`] loading indicator inside trigger suffix and popup.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Overrides loading text (lazy fallback: `cx.locale().select.loading`).
    pub fn loading_text(mut self, text: impl Into<String>) -> Self {
        self.loading_text = Some(text.into());
        self
    }

    /// Overrides empty tree text (lazy fallback: `cx.locale().tree.empty_text`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// Overrides no-match filter text (lazy fallback: `cx.locale().select.no_match`).
    pub fn no_match_text(mut self, text: impl Into<String>) -> Self {
        self.no_match_text = Some(text.into());
        self
    }

    /// Overrides placeholder text (lazy fallback: `cx.locale().select.placeholder`).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets optional placeholder text (`None` resolves lazily from `cx.locale().select.placeholder`).
    pub fn placeholder_opt(mut self, placeholder: Option<String>) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Sets component size (`Large 40px` / `Default 32px` / `Small 24px`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets [`FieldChrome`] variant (`Outlined`, `Filled`, `Underlined`, `Borderless`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets validation status tinting.
    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    /// Fixes trigger width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Forces popup width to match trigger width instead of expanding to fit long node labels.
    pub fn fit_input_width(mut self, fit: bool) -> Self {
        self.fit_input_width = fit;
        self
    }

    /// Sets 12-way popup placement (default `BottomStart`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Overrides maximum dropdown height (default `274.0`).
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height.max(60.0));
        self
    }

    /// Sets controlled dropdown open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets optional controlled dropdown open state.
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Shows or hides the S-curve popper pointer arrow (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Optional leading slot inside the trigger chrome.
    pub fn prefix(mut self, el: El) -> Self {
        self.prefix = Some(el);
        self
    }

    /// Optional header slot inside the popup card.
    pub fn header(mut self, el: El) -> Self {
        self.header = Some(el);
        self
    }

    /// Optional footer slot inside the popup card.
    pub fn footer(mut self, el: El) -> Self {
        self.footer = Some(el);
        self
    }

    /// Custom renderer for tree node label content.
    pub fn render_content(
        mut self,
        f: impl Fn(&TreeSelectNode, &TreeSelectNodeContext, &UiCtx) -> El + 'static,
    ) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Custom renderer for multi-select tag chips `(cx, value, label) -> El`.
    pub fn tag_renderer(mut self, f: impl Fn(&UiCtx, &str, &str) -> El + 'static) -> Self {
        self.tag_renderer = Some(Rc::new(f));
        self
    }

    /// Typed single-select change callback.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, val, tx| {
            f(s.downcast::<S>(), val, tx);
        }));
        self
    }

    /// State-erased single-select change callback.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed multi-select change callback.
    pub fn on_multi_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_multi_change = Some(Rc::new(move |s, vals, tx| {
            f(s.downcast::<S>(), vals, tx);
        }));
        self
    }

    /// State-erased multi-select change callback.
    pub fn on_multi_change_any(mut self, f: impl Fn(&[String], &mut Tx) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |_, vals, tx| f(vals, tx)));
        self
    }

    /// Typed clear callback.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |s, tx| {
            f(s.downcast::<S>(), tx);
        }));
        self
    }

    /// State-erased clear callback.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::any(f));
        self
    }

    /// Typed filter query change callback.
    pub fn on_filter<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_filter = Some(Rc::new(move |s, q, tx| {
            f(s.downcast::<S>(), q, tx);
        }));
        self
    }

    /// State-erased filter query change callback.
    pub fn on_filter_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_filter = Some(Rc::new(move |_, q, tx| f(q, tx)));
        self
    }

    /// Typed dropdown open-state callback.
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// State-erased dropdown open-state callback.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Applies bulk [`PartModifiers<TreeSelectPart>`] overrides.
    pub fn parts(mut self, parts: PartModifiers<TreeSelectPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Maps a single semantic sub-part element.
    pub fn map_part(
        mut self,
        part: TreeSelectPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Maps the outermost root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

    /// Builds the `TreeSelect` widget using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let trigger_key = key.clone();
        let popup_key = format!("{key}/popup");
        let focus_key = format!("{key}/focus");
        let search_key = format!("{key}/search");
        let vp_key = format!("{key}/viewport");
        let sb_prefix = format!("{key}/sb");

        let size = self.size.unwrap_or(theme.component_size);
        let metrics = tree_select_metrics(theme, size, self.node_height);
        let disabled = self.disabled;

        // Lazy i18n fallbacks resolved from `cx.locale().{select,tree}`.
        let placeholder = self
            .placeholder
            .unwrap_or_else(|| locale.select.placeholder.clone());
        let empty_text = self
            .empty_text
            .unwrap_or_else(|| locale.tree.empty_text.clone());
        let no_match_text = self
            .no_match_text
            .unwrap_or_else(|| locale.select.no_match.clone());
        let loading_text = self
            .loading_text
            .unwrap_or_else(|| locale.select.loading.clone());

        let mut state = read_or_seed_state(
            &store,
            &scope,
            &key,
            self.default_value.as_deref(),
            &self.default_values,
            &self.data,
            self.default_expand_all,
            &self.default_expanded_keys,
        );

        // Perform one-time lazy root load when opened in lazy mode with empty static data.
        let is_open_preview = !disabled && self.open.unwrap_or(state.open);
        if is_open_preview
            && self.lazy
            && self.data.is_empty()
            && !state.root_loaded
            && let Some(loader) = &self.load_fn
        {
            let synthetic_root = TreeSelectNode::new("", "");
            match loader(&synthetic_root, 0) {
                Ok(roots) => {
                    state.loaded_children.insert(String::new(), roots);
                    state.load_errors.remove("");
                    state.root_loaded = true;
                }
                Err(msg) => {
                    state.load_errors.insert(String::new(), msg);
                    state.root_loaded = true;
                }
            }
            store.set_silent(&scope, &key, state.clone());
        }

        let effective_roots = if self.lazy && self.data.is_empty() {
            state
                .loaded_children
                .get("")
                .cloned()
                .unwrap_or_default()
        } else {
            self.data.clone()
        };

        let single_controlled = self.value.is_some();
        let multi_controlled = self.values.is_some();
        let open_controlled = self.open.is_some();
        let expanded_controlled = self.expanded_keys.is_some();

        let current_single = match &self.value {
            Some(v) => v.clone(),
            None => state.single_value.clone(),
        };
        let current_multi = match &self.values {
            Some(v) => v.clone(),
            None => state.multi_values.clone(),
        };
        let is_open = !disabled && self.open.unwrap_or(state.open);
        let current_expanded = self
            .expanded_keys
            .clone()
            .unwrap_or_else(|| state.expanded_keys.clone());

        let has_selection = if self.multiple {
            !current_multi.is_empty()
        } else {
            current_single.is_some()
        };

        let mut selected_set: BTreeSet<String> = BTreeSet::new();
        if self.multiple {
            for v in &current_multi {
                selected_set.insert(v.clone());
            }
        } else if let Some(v) = &current_single {
            selected_set.insert(v.clone());
        }

        let shared = Rc::new(TreeSelectShared {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            focus_key: focus_key.clone(),
            node_key: self.node_key.clone(),
            multiple: self.multiple,
            multiple_limit: self.multiple_limit,
            show_checkbox: self.show_checkbox,
            check_strictly: self.check_strictly,
            check_on_click_node: self.check_on_click_node,
            check_descendants: self.check_descendants,
            expand_on_click_node: self.expand_on_click_node,
            lazy: self.lazy,
            indent: self.indent,
            expand_icon: self.expand_icon.clone(),
            expand_icon_size: self.expand_icon_size,
            single_controlled,
            multi_controlled,
            open_controlled,
            expanded_controlled,
            current_multi: current_multi.clone(),
            selected_set: selected_set.clone(),
            roots: effective_roots.clone(),
            loaded_children: state.loaded_children.clone(),
            load_errors: state.load_errors.clone(),
            load_fn: self.load_fn.clone(),
            filter_method: self.filter_method.clone(),
            on_change: self.on_change.clone(),
            on_multi_change: self.on_multi_change.clone(),
            on_filter: self.on_filter.clone(),
            on_open_change: self.on_open_change.clone(),
            render_content: self.render_content.clone(),
            metrics,
        });

        let close_handler = make_close_handler(Rc::clone(&shared));
        let escape_close = {
            let base = close_handler.clone();
            let ret_k = trigger_key.clone();
            TxHandler::from_erased(move |s, tx| {
                base.call(s, tx);
                tx.focus(&ret_k, false);
            })
        };
        let toggle_handler = make_toggle_handler(Rc::clone(&shared), is_open);

        // Track trigger rect for `PopupDismiss::attach_outside_press` + trigger width for `PopperFrame`.
        let trigger_rect_live = store
            .get_or_insert_with(&scope, &trigger_key, TreeSelectTriggerRect::default)
            .0;

        let selection_el = build_selection_display(
            SelectionDisplayParams {
                key: &key,
                multiple: self.multiple,
                collapse_tags: self.collapse_tags,
                collapse_tags_tooltip: self.collapse_tags_tooltip,
                max_collapse_tags: self.max_collapse_tags,
                current_single: current_single.as_deref(),
                current_multi: &current_multi,
                placeholder: &placeholder,
                roots: &effective_roots,
                loaded_children: &state.loaded_children,
                cache_data: &self.cache_data,
                disabled,
                metrics,
                tag_renderer: self.tag_renderer.as_ref(),
                shared: &shared,
            },
            cx,
        );
        let selection_el = self
            .parts
            .apply_part(TreeSelectPart::Selection, selection_el, theme);

        let show_clear = self.clearable && !disabled && has_selection && !self.loading;
        let suffix_el = build_suffix(
            SuffixParams {
                key: &key,
                is_open,
                loading: self.loading,
                show_clear,
                clear_label: &locale.common.clear,
                disabled,
                metrics,
                on_clear: self.on_clear.clone(),
                shared: &shared,
                parts: &self.parts,
            },
            cx,
        );
        let suffix_el = self.parts.apply_part(TreeSelectPart::Suffix, suffix_el, theme);

        let mut inner_row = row()
            .key(format!("{key}/inner"))
            .min_h(metrics.min_h)
            .px(metrics.pad_x)
            .py(metrics.pad_y)
            .gap(metrics.gap)
            .center_y()
            .role("combobox")
            .label(placeholder.clone())
            .expanded(is_open);

        if let Some(w) = self.width {
            inner_row = inner_row.w(w);
        } else {
            inner_row = inner_row.w_full();
        }
        if let Some(prefix_el) = self.prefix {
            let affix_color = FieldChrome::affix_color(theme, self.status, disabled);
            inner_row = inner_row.child(el().shrink_by(0.0).color(affix_color).child(prefix_el));
        }
        inner_row = inner_row
            .child(selection_el.grow(1.0).min_w(0.0))
            .child(suffix_el.shrink_by(0.0));

        let mut trigger_el = FieldChrome::new(trigger_key.clone())
            .variant(self.variant)
            .size(size)
            .status(self.status)
            .disabled(disabled)
            .focused_opt(if is_open { Some(true) } else { None })
            .apply(inner_row, cx)
            .key(trigger_key.clone())
            .focusable(!disabled)
            .keyboard_focus_only();

        if disabled {
            trigger_el = trigger_el.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let kb_trigger = build_trigger_key_handler(is_open, Rc::clone(&shared), escape_close.clone());
            trigger_el = trigger_el
                .cursor(if self.filterable {
                    Cursor::Text
                } else {
                    Cursor::Pointer
                })
                .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.0))
                .chain_on_press(toggle_handler)
                .chain_on_key_handler(kb_trigger);
        }

        // Compose trigger rect + trigger width sync in ONE `on_layout_any` slot.
        let rect_writer = trigger_rect_live.clone();
        let obs_store = store.clone();
        let obs_scope = scope.clone();
        let obs_key = trigger_key.clone();
        let _ = obs_store.trigger_width(&obs_scope, &obs_key);
        trigger_el = trigger_el.on_layout_any(move |rect, tx| {
            rect_writer.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && obs_store.set_trigger_width(&obs_scope, &obs_key, rect[2]);
            if !(is_open && width_changed) {
                tx.live_only();
            }
        });
        trigger_el = self
            .parts
            .apply_part(TreeSelectPart::Trigger, trigger_el, theme);

        // --- Floating Tree Dropdown Popup ---
        if is_open {
            let focus_state = store
                .get::<MenuFocusState>(&scope, &focus_key)
                .unwrap_or_default();
            let is_kb_mode = focus_state.is_keyboard_mode();
            let max_h = self
                .max_height
                .unwrap_or(theme.components.select_dropdown_max_height.max(DEFAULT_TREE_SELECT_MAX_HEIGHT));

            let use_builtin_filter = self.filterable && self.filter_method.is_none();
            let filter_query = state.filter_query.trim();
            let (visible_nodes, filter_expand_keys) = if use_builtin_filter && !filter_query.is_empty() {
                compute_filter_visibility(
                    &effective_roots,
                    &state.loaded_children,
                    filter_query,
                    self.filter_node_method.as_deref(),
                )
            } else {
                (None, BTreeSet::new())
            };

            let mut effective_expanded = current_expanded.clone();
            if use_builtin_filter && !filter_query.is_empty() {
                effective_expanded.extend(filter_expand_keys);
            }

            let visuals = compute_check_visuals(
                &effective_roots,
                &state.loaded_children,
                &selected_set,
                self.check_strictly,
            );

            let mut flat_rows: Vec<FlatRow> = Vec::new();
            collect_visible_rows(
                &effective_roots,
                &state.loaded_children,
                &effective_expanded,
                visible_nodes.as_ref(),
                self.lazy,
                0,
                &mut flat_rows,
            );
            let nav_nodes: Vec<NavNode> = flat_rows
                .iter()
                .map(|r| NavNode {
                    nav_id: r.node.value.clone(),
                    disabled: r.node.disabled,
                })
                .collect();

            let mut popup_children: Vec<El> = Vec::new();

            if let Some(header_el) = self.header {
                let hdr = el()
                    .key(format!("{popup_key}/header"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(header_el);
                popup_children.push(self.parts.apply_part(TreeSelectPart::Header, hdr, theme));
            }

            if self.filterable {
                let search_kb = build_search_key_handler(
                    nav_nodes.clone(),
                    flat_rows.clone(),
                    Rc::clone(&shared),
                    close_handler.clone(),
                );
                let on_clear_search = {
                    let sh = Rc::clone(&shared);
                    TxHandler::from_erased(move |mut s, tx| {
                        sh.store
                            .update(&sh.scope, &sh.key, TreeSelectState::default, |st| {
                                st.filter_query.clear();
                            });
                        sh.store
                            .update(&sh.scope, &sh.focus_key, MenuFocusState::default, |f| {
                                f.kb_active_id = None;
                            });
                        if let Some(cb) = &sh.filter_method {
                            cb(s.reborrow(), "", tx);
                        }
                        if let Some(cb) = &sh.on_filter {
                            cb(s.reborrow(), "", tx);
                        }
                    })
                };
                let sh_ime = Rc::clone(&shared);
                let search_box = PopupSearchBox::new(
                    search_key,
                    state.filter_query.clone(),
                    locale.common.search.clone(),
                )
                .label(locale.common.search.clone())
                .clear_label(locale.common.clear.clone())
                .clear_focusable(false)
                .clear_preserve_focus(true)
                .preserve_focus_on_press(true)
                .on_key(search_kb)
                .on_escape(close_handler.clone())
                .on_clear(on_clear_search)
                .on_ime_commit(Rc::new(move |committed: &str, _tx: &mut Tx| {
                    sh_ime
                        .store
                        .update(&sh_ime.scope, &sh_ime.key, TreeSelectState::default, |st| {
                            st.filter_query.push_str(committed);
                        });
                    true
                }))
                .build(cx);

                let search_wrap = el()
                    .key(format!("{popup_key}/search-wrap"))
                    .w_full()
                    .px(8.0)
                    .pt(8.0)
                    .pb(6.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(search_box);
                popup_children.push(
                    self.parts
                        .apply_part(TreeSelectPart::Search, search_wrap, theme),
                );
            }

            let list_el = build_tree_list(
                TreeListParams {
                    popup_key: &popup_key,
                    vp_key: &vp_key,
                    sb_prefix: &sb_prefix,
                    loading: self.loading,
                    loading_text: &loading_text,
                    empty_text: &empty_text,
                    no_match_text: &no_match_text,
                    has_query: !filter_query.is_empty(),
                    has_source_nodes: !effective_roots.is_empty(),
                    flat_rows: &flat_rows,
                    visuals: &visuals,
                    focus_state: &focus_state,
                    is_kb_mode,
                    max_h,
                    shared: &shared,
                    parts: &self.parts,
                },
                cx,
            );
            popup_children.push(self.parts.apply_part(TreeSelectPart::List, list_el, theme));

            if let Some(footer_el) = self.footer {
                let ftr = el()
                    .key(format!("{popup_key}/footer"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                    .child(footer_el);
                popup_children.push(self.parts.apply_part(TreeSelectPart::Footer, ftr, theme));
            }

            let width_mode = if self.fit_input_width {
                PopupWidthMode::MatchTrigger
            } else {
                PopupWidthMode::MinTrigger
            };
            let popup_gap = if self.show_arrow {
                TREE_SELECT_POPUP_GAP
            } else {
                TREE_SELECT_PLAIN_POPUP_GAP
            };

            // Reuse `MenuSurfaceCard` for instant hover propagation (`Anim::INSTANT`) inside
            // `PopperFrame::apply`, keeping a single elevated border/shadow/arrow surface.
            let inner_card = MenuSurfaceCard::new(popup_key.clone())
                .padding(0.0)
                .gap(0.0)
                .bg(Color::TRANSPARENT)
                .border(0.0, Color::TRANSPARENT)
                .label(placeholder.clone())
                .swallow_press(true)
                .children(popup_children)
                .build(theme)
                .role("tree");

            let mut card = PopperFrame::new(popup_key.clone(), trigger_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .width_mode(width_mode)
                .fallback_width(self.width.unwrap_or(TREE_SELECT_FALLBACK_WIDTH))
                .padding(0.0)
                .child_gap(0.0)
                .role("tree")
                .label(placeholder)
                .arrow(self.show_arrow)
                .swallow_press(true)
                .preserve_focus_on_press(true)
                .focus_return(trigger_key)
                .on_close(escape_close.clone())
                .apply(inner_card, cx);

            let popup_kb = build_popup_key_handler(nav_nodes, flat_rows, Rc::clone(&shared), escape_close);
            card = card.key_layer_handler(popup_kb);
            card = attach_menu_kb_pointer_exit(
                card,
                is_kb_mode,
                store.clone(),
                scope.clone(),
                focus_key,
                MenuFocusState::default,
                |f| f,
            );
            card = self.parts.apply_part(TreeSelectPart::Popup, card, theme);

            let popup = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trigger_rect_live.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                close_handler,
            );
            cx.push_popup(popup);
        }

        let root = row()
            .key(format!("{key}/root"))
            .w_fit()
            .center_y()
            .child(trigger_el);
        let root = self.parts.apply_part(TreeSelectPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

struct TreeSelectShared {
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    #[allow(dead_code)]
    node_key: String,
    multiple: bool,
    multiple_limit: usize,
    show_checkbox: bool,
    check_strictly: bool,
    check_on_click_node: bool,
    check_descendants: bool,
    expand_on_click_node: bool,
    lazy: bool,
    indent: f32,
    expand_icon: Option<IconSource>,
    expand_icon_size: f32,
    single_controlled: bool,
    multi_controlled: bool,
    open_controlled: bool,
    expanded_controlled: bool,
    current_multi: Vec<String>,
    selected_set: BTreeSet<String>,
    roots: Vec<TreeSelectNode>,
    loaded_children: HashMap<String, Vec<TreeSelectNode>>,
    load_errors: HashMap<String, String>,
    load_fn: Option<TreeSelectLoadFn>,
    filter_method: Option<TreeSelectFilterFn>,
    on_change: Option<TreeSelectChangeFn>,
    on_multi_change: Option<TreeSelectMultiChangeFn>,
    on_filter: Option<TreeSelectFilterFn>,
    on_open_change: Option<TreeSelectOpenChangeFn>,
    render_content: Option<TreeSelectRenderContentFn>,
    metrics: TreeSelectMetrics,
}

#[derive(Clone)]
struct FlatRow {
    node: TreeSelectNode,
    depth: usize,
    is_leaf: bool,
    is_expanded: bool,
}

#[allow(clippy::too_many_arguments)]
fn read_or_seed_state(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    default_value: Option<&str>,
    default_values: &[String],
    roots: &[TreeSelectNode],
    default_expand_all: bool,
    default_expanded_keys: &[String],
) -> TreeSelectState {
    if let Some(mut existing) = store.get::<TreeSelectState>(scope, key)
        && existing.initialized
    {
        if !existing.expanded_initialized && (default_expand_all || !default_expanded_keys.is_empty()) {
            seed_expanded(&mut existing.expanded_keys, roots, default_expand_all, default_expanded_keys);
            existing.expanded_initialized = true;
            store.set_silent(scope, key, existing.clone());
        }
        return existing;
    }
    let mut expanded_keys = BTreeSet::new();
    seed_expanded(&mut expanded_keys, roots, default_expand_all, default_expanded_keys);
    let seeded = TreeSelectState {
        initialized: true,
        expanded_initialized: true,
        open: false,
        single_value: default_value.map(str::to_owned),
        multi_values: default_values.to_vec(),
        expanded_keys,
        filter_query: String::new(),
        loaded_children: HashMap::new(),
        load_errors: HashMap::new(),
        root_loaded: false,
    };
    store.set_silent(scope, key, seeded.clone());
    seeded
}

fn seed_expanded(
    out: &mut BTreeSet<String>,
    roots: &[TreeSelectNode],
    expand_all: bool,
    explicit: &[String],
) {
    if expand_all {
        collect_all_branch_values(roots, out);
    }
    for k in explicit {
        out.insert(k.clone());
    }
}

fn collect_all_branch_values(nodes: &[TreeSelectNode], out: &mut BTreeSet<String>) {
    for n in nodes {
        if !n.children.is_empty() {
            out.insert(n.value.clone());
            collect_all_branch_values(&n.children, out);
        }
    }
}

fn node_children<'a>(
    node: &'a TreeSelectNode,
    loaded: &'a HashMap<String, Vec<TreeSelectNode>>,
) -> &'a [TreeSelectNode] {
    if let Some(kids) = loaded.get(&node.value) {
        kids.as_slice()
    } else {
        node.children.as_slice()
    }
}

fn find_node<'a>(
    roots: &'a [TreeSelectNode],
    loaded: &'a HashMap<String, Vec<TreeSelectNode>>,
    value: &str,
) -> Option<&'a TreeSelectNode> {
    for n in roots {
        if n.value == value {
            return Some(n);
        }
        let kids = node_children(n, loaded);
        if let Some(found) = find_node(kids, loaded, value) {
            return Some(found);
        }
    }
    None
}

fn resolve_label(
    value: &str,
    roots: &[TreeSelectNode],
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    cache_data: &[TreeSelectNode],
) -> String {
    if let Some(n) = find_node(roots, loaded, value) {
        return n.label.clone();
    }
    if let Some(n) = find_node(cache_data, loaded, value) {
        return n.label.clone();
    }
    value.to_owned()
}

fn compute_filter_visibility(
    roots: &[TreeSelectNode],
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    query: &str,
    custom_fn: Option<&dyn Fn(&str, &TreeSelectNode) -> bool>,
) -> (Option<BTreeSet<String>>, BTreeSet<String>) {
    let q_lower = query.to_lowercase();
    let mut visible = BTreeSet::new();
    let mut auto_expand = BTreeSet::new();

    fn visit(
        node: &TreeSelectNode,
        loaded: &HashMap<String, Vec<TreeSelectNode>>,
        query: &str,
        q_lower: &str,
        custom_fn: Option<&dyn Fn(&str, &TreeSelectNode) -> bool>,
        visible: &mut BTreeSet<String>,
        auto_expand: &mut BTreeSet<String>,
    ) -> bool {
        let self_match = if let Some(pred) = custom_fn {
            pred(query, node)
        } else {
            node.label.to_lowercase().contains(q_lower)
                || node.value.to_lowercase().contains(q_lower)
        };
        let mut child_match = false;
        for c in node_children(node, loaded) {
            if visit(c, loaded, query, q_lower, custom_fn, visible, auto_expand) {
                child_match = true;
            }
        }
        if self_match || child_match {
            visible.insert(node.value.clone());
            if child_match {
                auto_expand.insert(node.value.clone());
            }
            true
        } else {
            false
        }
    }

    for n in roots {
        let _ = visit(n, loaded, query, &q_lower, custom_fn, &mut visible, &mut auto_expand);
    }
    (Some(visible), auto_expand)
}

fn collect_visible_rows(
    nodes: &[TreeSelectNode],
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    expanded: &BTreeSet<String>,
    visible_filter: Option<&BTreeSet<String>>,
    lazy: bool,
    depth: usize,
    out: &mut Vec<FlatRow>,
) {
    for n in nodes {
        if let Some(vis) = visible_filter
            && !vis.contains(&n.value)
        {
            continue;
        }
        let loaded_opt = loaded.get(&n.value).map(Vec::as_slice);
        let is_leaf = n.effective_is_leaf(lazy, loaded_opt);
        let is_expanded = !is_leaf && expanded.contains(&n.value);
        out.push(FlatRow {
            node: n.clone(),
            depth,
            is_leaf,
            is_expanded,
        });
        if is_expanded {
            let kids = node_children(n, loaded);
            collect_visible_rows(kids, loaded, expanded, visible_filter, lazy, depth + 1, out);
        }
    }
}

fn compute_check_visuals(
    roots: &[TreeSelectNode],
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    selected: &BTreeSet<String>,
    check_strictly: bool,
) -> HashMap<String, NodeCheckVisual> {
    let mut out = HashMap::new();
    fn visit(
        node: &TreeSelectNode,
        loaded: &HashMap<String, Vec<TreeSelectNode>>,
        selected: &BTreeSet<String>,
        check_strictly: bool,
        out: &mut HashMap<String, NodeCheckVisual>,
    ) -> NodeCheckVisual {
        let kids = node_children(node, loaded);
        if check_strictly || kids.is_empty() {
            let v = NodeCheckVisual {
                checked: selected.contains(&node.value),
                indeterminate: false,
            };
            out.insert(node.value.clone(), v);
            return v;
        }
        let mut all_checked = true;
        let mut any_on = false;
        for c in kids {
            let cv = visit(c, loaded, selected, check_strictly, out);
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
        out.insert(node.value.clone(), v);
        v
    }
    for n in roots {
        let _ = visit(n, loaded, selected, check_strictly, &mut out);
    }
    out
}

fn compute_next_selected_set(
    roots: &[TreeSelectNode],
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    current: &BTreeSet<String>,
    target_value: &str,
    target_checked: bool,
    check_strictly: bool,
    check_descendants: bool,
) -> BTreeSet<String> {
    let mut next = current.clone();
    if check_strictly {
        if target_checked {
            next.insert(target_value.to_owned());
        } else {
            next.remove(target_value);
        }
        if check_descendants && let Some(target) = find_node(roots, loaded, target_value) {
            set_descendants_strict(target, loaded, target_checked, &mut next);
        }
        return next;
    }
    if let Some(target) = find_node(roots, loaded, target_value) {
        let kids = node_children(target, loaded);
        if kids.is_empty() {
            if !target.disabled {
                if target_checked {
                    next.insert(target.value.clone());
                } else {
                    next.remove(&target.value);
                }
            }
        } else {
            set_leaves_cascaded(target, loaded, target_checked, &mut next);
        }
    }
    next
}

fn set_descendants_strict(
    node: &TreeSelectNode,
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    checked: bool,
    out: &mut BTreeSet<String>,
) {
    for c in node_children(node, loaded) {
        if !c.disabled {
            if checked {
                out.insert(c.value.clone());
            } else {
                out.remove(&c.value);
            }
        }
        set_descendants_strict(c, loaded, checked, out);
    }
}

fn set_leaves_cascaded(
    node: &TreeSelectNode,
    loaded: &HashMap<String, Vec<TreeSelectNode>>,
    checked: bool,
    out: &mut BTreeSet<String>,
) {
    if node.disabled {
        return;
    }
    let kids = node_children(node, loaded);
    if kids.is_empty() {
        if checked {
            out.insert(node.value.clone());
        } else {
            out.remove(&node.value);
        }
        return;
    }
    for c in kids {
        set_leaves_cascaded(c, loaded, checked, out);
    }
}

struct SelectionDisplayParams<'a> {
    key: &'a str,
    multiple: bool,
    collapse_tags: bool,
    collapse_tags_tooltip: bool,
    max_collapse_tags: usize,
    current_single: Option<&'a str>,
    current_multi: &'a [String],
    placeholder: &'a str,
    roots: &'a [TreeSelectNode],
    loaded_children: &'a HashMap<String, Vec<TreeSelectNode>>,
    cache_data: &'a [TreeSelectNode],
    disabled: bool,
    metrics: TreeSelectMetrics,
    tag_renderer: Option<&'a TreeSelectTagRenderFn>,
    shared: &'a Rc<TreeSelectShared>,
}

fn build_selection_display(p: SelectionDisplayParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let base_font = TextStyle::new(p.metrics.font_size, 400.0).lh(p.metrics.line_height);
    let tag_font = TextStyle::new(p.metrics.tag_font_size, 400.0);

    if p.multiple {
        if p.current_multi.is_empty() {
            return text(p.placeholder.to_owned())
                .font(base_font)
                .color(theme.text_color_placeholder)
                .truncate()
                .shrink_by(0.0)
                .clip_x();
        }
        let visible_count = if p.collapse_tags {
            p.max_collapse_tags.min(p.current_multi.len())
        } else {
            p.current_multi.len()
        };
        let overflow_count = p.current_multi.len().saturating_sub(visible_count);

        let mut tags_row = row().w_full().min_w(0.0).flex_wrap().gap(4.0).center_y();
        for val in &p.current_multi[..visible_count] {
            let lbl = resolve_label(val, p.roots, p.loaded_children, p.cache_data);
            let chip = if let Some(render_tag) = p.tag_renderer {
                render_tag(cx, val, &lbl)
            } else {
                let mut tag = SelectionTag::new(lbl)
                    .key(format!("{}/tag-{val}", p.key))
                    .close_key(format!("{}/tag-close-{val}", p.key))
                    .height(p.metrics.tag_h)
                    .font(tag_font)
                    .disabled(p.disabled);
                if !p.disabled {
                    let remove_val = val.clone();
                    let sh = Rc::clone(p.shared);
                    tag = tag.on_close(TxHandler::from_erased(move |mut s, tx| {
                        let next_vals = if sh.multi_controlled {
                            sh.current_multi
                                .iter()
                                .filter(|v| *v != &remove_val)
                                .cloned()
                                .collect::<Vec<_>>()
                        } else {
                            let mut next = Vec::new();
                            sh.store
                                .update(&sh.scope, &sh.key, TreeSelectState::default, |st| {
                                    st.multi_values.retain(|v| v != &remove_val);
                                    next = st.multi_values.clone();
                                });
                            next
                        };
                        if let Some(cb) = &sh.on_multi_change {
                            cb(s.reborrow(), &next_vals, tx);
                        }
                    }));
                }
                tag.build(cx)
            };
            tags_row = tags_row.child(chip);
        }

        if overflow_count > 0 {
            let overflow_pill = SelectionOverflowTag::new(overflow_count)
                .key(format!("{}/overflow", p.key))
                .height(p.metrics.tag_h)
                .font(tag_font)
                .build(cx);
            if p.collapse_tags_tooltip && !p.disabled {
                let hidden_labels: Vec<String> = p.current_multi[visible_count..]
                    .iter()
                    .map(|v| resolve_label(v, p.roots, p.loaded_children, p.cache_data))
                    .collect();
                let tip_body = row()
                    .flex_wrap()
                    .gap(4.0)
                    .children(hidden_labels.into_iter().map(|lbl| {
                        SelectionTag::new(lbl)
                            .height(p.metrics.tag_h)
                            .font(tag_font)
                            .closable(false)
                            .build(cx)
                    }));
                let tip = Tooltip::new(tip_body, overflow_pill)
                    .key(format!("{}/overflow-tip", p.key))
                    .effect(Effect::Light)
                    .placement(Placement::Top)
                    .build(cx);
                tags_row = tags_row.child(tip);
            } else {
                tags_row = tags_row.child(overflow_pill);
            }
        }
        tags_row
    } else if let Some(val) = p.current_single {
        let lbl = resolve_label(val, p.roots, p.loaded_children, p.cache_data);
        let fg = if p.disabled {
            theme.disabled_text_color
        } else {
            theme.components.input_text_color
        };
        text(lbl)
            .font(base_font)
            .color(fg)
            .truncate()
            .shrink_by(0.0)
            .clip_x()
    } else {
        text(p.placeholder.to_owned())
            .font(base_font)
            .color(theme.text_color_placeholder)
            .truncate()
            .shrink_by(0.0)
            .clip_x()
    }
}

struct SuffixParams<'a> {
    key: &'a str,
    is_open: bool,
    loading: bool,
    show_clear: bool,
    clear_label: &'a str,
    disabled: bool,
    metrics: TreeSelectMetrics,
    on_clear: Option<TxHandler>,
    shared: &'a Rc<TreeSelectShared>,
    parts: &'a PartModifiers<TreeSelectPart>,
}

fn build_suffix(p: SuffixParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    if p.loading {
        let arc = CircularArc::new(p.metrics.icon_size, 0.72)
            .key(format!("{}/loading-arc", p.key))
            .stroke_width(1.6)
            .cap(CircularArcCap::Round)
            .trail_color(Color::TRANSPARENT)
            .active_color(theme.text_color_placeholder)
            .build_ctx(cx);
        let mut wrap = el()
            .size(p.metrics.icon_size, p.metrics.icon_size)
            .center()
            .origin(0.5, 0.5)
            .child(arc);
        if theme.motion {
            wrap = wrap.looping(LoopSpec::rotation(LOADING_ROTATE_PERIOD_SECS));
        }
        return wrap;
    }
    if p.show_clear {
        let sh = Rc::clone(p.shared);
        let user_clear = p.on_clear;
        let btn = FieldClearButton::new(format!("{}/clear", p.key), p.clear_label.to_owned())
            .icon_size(p.metrics.icon_size)
            .focusable(false)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                clear_selection(&sh, &mut s, tx);
                if let Some(cb) = &user_clear {
                    cb.call(s, tx);
                }
            }))
            .build(cx);
        return p.parts.apply_part(TreeSelectPart::ClearButton, btn, theme);
    }

    let arrow_icon = if p.is_open { &ARROW_UP } else { &ARROW_DOWN };
    let color = if p.disabled {
        theme.disabled_text_color
    } else {
        theme.text_color_placeholder
    };
    ElIcon::new(arrow_icon)
        .size(p.metrics.icon_size)
        .color(color)
        .build(cx)
}

struct TreeListParams<'a> {
    popup_key: &'a str,
    vp_key: &'a str,
    sb_prefix: &'a str,
    loading: bool,
    loading_text: &'a str,
    empty_text: &'a str,
    no_match_text: &'a str,
    has_query: bool,
    has_source_nodes: bool,
    flat_rows: &'a [FlatRow],
    visuals: &'a HashMap<String, NodeCheckVisual>,
    focus_state: &'a MenuFocusState,
    is_kb_mode: bool,
    max_h: f32,
    shared: &'a Rc<TreeSelectShared>,
    parts: &'a PartModifiers<TreeSelectPart>,
}

fn build_tree_list(p: TreeListParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let shared = p.shared;

    if p.loading {
        let arc = CircularArc::new(16.0, 0.72)
            .key(format!("{}/list-loading-arc", p.popup_key))
            .stroke_width(1.8)
            .cap(CircularArcCap::Round)
            .trail_color(Color::TRANSPARENT)
            .active_color(theme.primary.base)
            .build_ctx(cx);
        let mut spin = el()
            .size(16.0, 16.0)
            .center()
            .origin(0.5, 0.5)
            .child(arc);
        if theme.motion {
            spin = spin.looping(LoopSpec::rotation(LOADING_ROTATE_PERIOD_SECS));
        }
        return row()
            .key(format!("{}/loading-state", p.popup_key))
            .w_full()
            .py(16.0)
            .px(16.0)
            .gap(8.0)
            .center()
            .child(spin)
            .child(
                text(p.loading_text.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            );
    }

    if p.flat_rows.is_empty() {
        let msg = if p.has_query || p.has_source_nodes {
            p.no_match_text
        } else {
            p.empty_text
        };
        let empty = el()
            .key(format!("{}/empty", p.popup_key))
            .w_full()
            .min_h(60.0)
            .py(14.0)
            .px(16.0)
            .center()
            .child(
                text(msg.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            );
        return p.parts.apply_part(TreeSelectPart::Empty, empty, theme);
    }

    let handles = get_or_init_overlay_scrollbar_handles(&shared.store, &shared.scope, p.sb_prefix);
    let sb_style = OverlayScrollBarStyle::listy(theme);
    let visibility = ScrollBarVisibility::Optional;
    handles.configure(ScrollBarConfig {
        visibility,
        allow_v: true,
        allow_h: false,
        split_axes: false,
        gutter_h: false,
        insets: OverlayScrollBarInsets::ZERO,
        style: sb_style,
    });

    let mut content = col()
        .key(format!("{}/content", p.popup_key))
        .w_full()
        .py(6.0)
        .gap(0.0)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

    for flat in p.flat_rows {
        let visual = p
            .visuals
            .get(&flat.node.value)
            .copied()
            .unwrap_or_default();
        let row_el = build_tree_row(flat, visual, p.focus_state, p.is_kb_mode, shared, cx);
        content = content.child(p.parts.apply_part(TreeSelectPart::NodeRow, row_el, theme));
    }

    let h_sync = Rc::clone(&handles);
    let viewport = col()
        .key(p.vp_key.to_owned())
        .w_full()
        .min_w(0.0)
        .max_h(p.max_h)
        .scroll(ScrollSpec::default())
        .chain_scroll_offset(move |pos: ScrollPos| {
            h_sync.sync(pos);
        })
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .child(content);

    let h_hov = Rc::clone(&handles);
    el().key(format!("{}/list-shell", p.popup_key))
        .w_full()
        .min_w(0.0)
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
            p.sb_prefix,
            p.vp_key.to_owned(),
            visibility,
            sb_style,
        ))
}

fn build_tree_row(
    flat: &FlatRow,
    visual: NodeCheckVisual,
    focus_state: &MenuFocusState,
    is_kb_mode: bool,
    shared: &Rc<TreeSelectShared>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let node = &flat.node;
    let is_selected = if shared.show_checkbox {
        visual.checked
    } else {
        shared.selected_set.contains(&node.value)
    };
    let active = focus_state.is_row_active(0, &node.value);
    let pal = MenuRowPalette::option(theme, is_selected && !shared.show_checkbox, node.disabled);
    let fg = pal.resolved_fg(active);
    let pad_left = 8.0 + flat.depth as f32 * shared.indent;
    let load_err = shared.load_errors.get(&node.value).map(String::as_str);

    // Sibling expand chevron: stays clickable even when `node.disabled == true` because the
    // enclosing `MenuRow` uses `.aria_disabled(true)` instead of `.disabled(true)`.
    let icon_src = shared
        .expand_icon
        .clone()
        .unwrap_or_else(|| IconSource::Static(&CARET_RIGHT));
    let mut chevron = el()
        .key(format!("{}/expand/{}", shared.key, node.value))
        .size(EXPAND_HITBOX_SIZE, EXPAND_HITBOX_SIZE)
        .shrink_by(0.0)
        .center();
    if flat.is_leaf {
        chevron = chevron.a11y_hidden();
    } else {
        let angle = if flat.is_expanded { 90.0 } else { 0.0 };
        let glyph = ElIcon::new(icon_src)
            .size(shared.expand_icon_size)
            .color(theme.text_color_placeholder)
            .rotate(angle)
            .build(cx);
        let exp_handler = make_expand_handler(node.clone(), flat.depth, flat.is_expanded, Rc::clone(shared));
        chevron = chevron
            .cursor(Cursor::Pointer)
            .role("button")
            .label(if flat.is_expanded {
                format!("Collapse {}", node.label)
            } else {
                format!("Expand {}", node.label)
            })
            .keyboard_focus_only()
            .preserve_focus_on_press(true)
            .child(glyph)
            .on_press(exp_handler);
    }

    let mut row_children: Vec<El> = Vec::with_capacity(3);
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
            .mark_key_prefix(format!("{}/cb/{}", shared.key, node.value))
            .build(cx);
        let mut cb_wrap = row()
            .key(format!("{}/check/{}", shared.key, node.value))
            .h_full()
            .pr(CHECKBOX_RIGHT_GAP)
            .center_y()
            .shrink_by(0.0)
            .role("checkbox")
            .checked(visual.checked)
            .keyboard_focus_only()
            .preserve_focus_on_press(true)
            .child(cb_el);
        if node.disabled {
            cb_wrap = cb_wrap.aria_disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let ck_h = make_check_handler(node.clone(), visual.checked, Rc::clone(shared));
            cb_wrap = cb_wrap.cursor(Cursor::Pointer).on_press(ck_h);
        }
        row_children.push(cb_wrap);
    }

    let content_inner = if let Some(render_fn) = &shared.render_content {
        let node_ctx = TreeSelectNodeContext {
            level: flat.depth + 1,
            expanded: flat.is_expanded,
            checked: visual.checked,
            indeterminate: visual.indeterminate,
            selected: is_selected,
            is_leaf: flat.is_leaf,
            disabled: node.disabled,
        };
        render_fn(node, &node_ctx, cx)
    } else {
        let font_weight = if is_selected && !shared.show_checkbox {
            700.0
        } else {
            400.0
        };
        let font = TextStyle::new(shared.metrics.font_size, font_weight).lh(shared.metrics.row_h);
        let lbl = text(node.label.clone())
            .font(font)
            .color(fg)
            .truncate()
            .shrink_by(0.0)
            .clip_x();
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
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x(),
                )
        } else {
            lbl
        }
    };

    let mut content_wrap = row()
        .key(format!("{}/content/{}", shared.key, node.value))
        .h_full()
        .grow(1.0)
        .min_w(0.0)
        .clip_x()
        .center_y()
        .preserve_focus_on_press(true)
        .child(content_inner);

    if node.disabled {
        content_wrap = content_wrap.cursor(Cursor::NotAllowed);
    } else {
        let click_h = make_row_click_handler(
            node.clone(),
            flat.depth,
            flat.is_leaf,
            flat.is_expanded,
            visual.checked,
            Rc::clone(shared),
        );
        content_wrap = content_wrap.cursor(Cursor::Pointer).on_press(click_h);
    }
    row_children.push(content_wrap);

    // IMPORTANT: `.aria_disabled(true)` (NOT `.disabled(true)`) keeps disabled rows accessible
    // while leaving sibling expand chevrons hit-testable and clickable.
    let mut row_builder = MenuRow::new(format!("{}/node/{}", shared.key, node.value), pal)
        .role("treeitem")
        .label(node.label.clone())
        .height(shared.metrics.row_h)
        .pl(pad_left)
        .pr(12.0)
        .gap(0.0)
        .radius(0.0)
        .clip_x(true)
        .active(active)
        .suppress_hover(is_kb_mode)
        .aria_disabled(node.disabled)
        .a11y_selected(is_selected)
        .focusable(false)
        .focus_ring_width(0.0)
        .preserve_focus_on_press(true)
        .children(row_children);
    if !flat.is_leaf {
        row_builder = row_builder.expanded(flat.is_expanded);
    }
    if shared.show_checkbox {
        row_builder = row_builder.checked(visual.checked);
    }

    let mut row_el = row_builder.build(theme);

    if !node.disabled {
        // Silent pointer hover tracking (zero view commits during pure pointer sweeps).
        let st_h = shared.store.clone();
        let sc_h = shared.scope.clone();
        let fk_h = shared.focus_key.clone();
        let id_h = node.value.clone();
        row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
            if inside {
                let mut need_commit = false;
                st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                    need_commit = f.on_row_hover_enter(0, &id_h, false, false).0;
                });
                if need_commit {
                    st_h.update(&sc_h, &fk_h, MenuFocusState::default, |_| {});
                    tx.instant();
                } else {
                    tx.live_only();
                }
            } else {
                st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                    f.on_row_hover_leave(&id_h);
                });
                tx.live_only();
            }
        }));
    }

    row_el
}

fn make_expand_handler(
    node: TreeSelectNode,
    depth: usize,
    is_expanded: bool,
    shared: Rc<TreeSelectShared>,
) -> TxHandler {
    TxHandler::from_erased(move |_, tx| {
        perform_expand(&node, depth, is_expanded, &shared, tx);
    })
}

fn perform_expand(
    node: &TreeSelectNode,
    depth: usize,
    is_expanded: bool,
    shared: &TreeSelectShared,
    _tx: &mut Tx,
) {
    if is_expanded {
        if !shared.expanded_controlled {
            shared
                .store
                .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                    st.expanded_keys.remove(&node.value);
                });
        }
        return;
    }

    // Lazy load children on first expand (or retry after error).
    if shared.lazy
        && !shared.loaded_children.contains_key(&node.value)
        && node.children.is_empty()
        && let Some(loader) = &shared.load_fn
    {
        match loader(node, depth + 1) {
            Ok(children) => {
                let has_children = !children.is_empty();
                shared.store.update(
                    &shared.scope,
                    &shared.key,
                    TreeSelectState::default,
                    |st| {
                        st.loaded_children.insert(node.value.clone(), children);
                        st.load_errors.remove(&node.value);
                        if has_children && !shared.expanded_controlled {
                            st.expanded_keys.insert(node.value.clone());
                        }
                    },
                );
            }
            Err(msg) => {
                shared.store.update(
                    &shared.scope,
                    &shared.key,
                    TreeSelectState::default,
                    |st| {
                        st.load_errors.insert(node.value.clone(), msg);
                    },
                );
            }
        }
        return;
    }

    if !shared.expanded_controlled {
        shared
            .store
            .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                st.expanded_keys.insert(node.value.clone());
            });
    }
}

fn make_check_handler(
    node: TreeSelectNode,
    currently_checked: bool,
    shared: Rc<TreeSelectShared>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        perform_check(&node, !currently_checked, &shared, &mut s, tx);
    })
}

fn perform_check(
    node: &TreeSelectNode,
    target_checked: bool,
    shared: &TreeSelectShared,
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    if node.disabled {
        return;
    }
    if shared.multiple {
        let next_set = compute_next_selected_set(
            &shared.roots,
            &shared.loaded_children,
            &shared.selected_set,
            &node.value,
            target_checked,
            shared.check_strictly,
            shared.check_descendants,
        );
        let mut next_vals: Vec<String> = next_set.into_iter().collect();
        if shared.multiple_limit > 0 && next_vals.len() > shared.multiple_limit {
            if target_checked {
                tx.live_only();
                return;
            }
            next_vals.truncate(shared.multiple_limit);
        }
        if !shared.multi_controlled {
            shared
                .store
                .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                    st.multi_values = next_vals.clone();
                });
        }
        if let Some(cb) = &shared.on_multi_change {
            cb(s.reborrow(), &next_vals, tx);
        }
    } else {
        perform_single_select(&node.value, shared, s, tx);
    }
}

fn make_row_click_handler(
    node: TreeSelectNode,
    depth: usize,
    is_leaf: bool,
    is_expanded: bool,
    currently_checked: bool,
    shared: Rc<TreeSelectShared>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        if node.disabled {
            return;
        }
        if shared.show_checkbox && shared.check_on_click_node {
            perform_check(&node, !currently_checked, &shared, &mut s, tx);
            return;
        }
        if !is_leaf && !shared.check_strictly {
            if shared.expand_on_click_node {
                perform_expand(&node, depth, is_expanded, &shared, tx);
            }
            return;
        }
        if shared.multiple {
            perform_check(&node, !currently_checked, &shared, &mut s, tx);
        } else {
            perform_single_select(&node.value, &shared, &mut s, tx);
        }
    })
}

fn perform_single_select(
    value: &str,
    shared: &TreeSelectShared,
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    if !shared.single_controlled {
        shared
            .store
            .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                st.single_value = Some(value.to_owned());
                if !shared.open_controlled {
                    st.open = false;
                }
            });
    } else if !shared.open_controlled {
        shared
            .store
            .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                st.open = false;
            });
    }
    shared
        .store
        .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |f| {
            f.reset();
        });
    if let Some(cb) = &shared.on_change {
        cb(s.reborrow(), value, tx);
    }
    if let Some(cb) = &shared.on_open_change {
        cb(s.reborrow(), false, tx);
    }
}

fn clear_selection(shared: &TreeSelectShared, s: &mut StateAccess<'_>, tx: &mut Tx) {
    let mut cleared_filter = false;
    shared
        .store
        .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
            if shared.multiple {
                if !shared.multi_controlled {
                    st.multi_values.clear();
                }
            } else if !shared.single_controlled {
                st.single_value = None;
            }
            if !st.filter_query.is_empty() {
                st.filter_query.clear();
                cleared_filter = true;
            }
        });
    if shared.multiple {
        if let Some(cb) = &shared.on_multi_change {
            cb(s.reborrow(), &[], tx);
        }
    } else if let Some(cb) = &shared.on_change {
        cb(s.reborrow(), "", tx);
    }
    if cleared_filter {
        if let Some(cb) = &shared.filter_method {
            cb(s.reborrow(), "", tx);
        }
        if let Some(cb) = &shared.on_filter {
            cb(s.reborrow(), "", tx);
        }
    }
}

fn make_close_handler(shared: Rc<TreeSelectShared>) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        if !shared.open_controlled {
            shared
                .store
                .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                    st.open = false;
                });
        }
        shared
            .store
            .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |f| {
                f.reset();
            });
        if let Some(cb) = &shared.on_open_change {
            cb(s.reborrow(), false, tx);
        }
    })
}

fn make_toggle_handler(shared: Rc<TreeSelectShared>, is_open: bool) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let next = !is_open;
        if !shared.open_controlled {
            shared
                .store
                .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                    st.open = next;
                });
        }
        if !next {
            shared
                .store
                .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |f| {
                    f.reset();
                });
        }
        if let Some(cb) = &shared.on_open_change {
            cb(s.reborrow(), next, tx);
        }
    })
}

fn build_trigger_key_handler(
    is_open: bool,
    shared: Rc<TreeSelectShared>,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd {
            return false;
        }
        match &ev.key {
            Key::Escape if is_open => {
                close_handler.call(s, tx);
                true
            }
            Key::Enter | Key::Down | Key::Up if !is_open => {
                if !shared.open_controlled {
                    shared
                        .store
                        .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                            st.open = true;
                        });
                }
                if let Some(cb) = &shared.on_open_change {
                    cb(s.reborrow(), true, tx);
                }
                true
            }
            Key::Text(t) if t == " " && !is_open => {
                if !shared.open_controlled {
                    shared
                        .store
                        .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                            st.open = true;
                        });
                }
                if let Some(cb) = &shared.on_open_change {
                    cb(s.reborrow(), true, tx);
                }
                true
            }
            _ => false,
        }
    })
}

fn activate_nav_id(
    id: &str,
    flat_rows: &[FlatRow],
    shared: &TreeSelectShared,
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) -> bool {
    let Some(flat) = flat_rows.iter().find(|r| r.node.value == id) else {
        return false;
    };
    if flat.node.disabled {
        return false;
    }
    let currently_checked = shared.selected_set.contains(&flat.node.value);
    if shared.show_checkbox && shared.check_on_click_node {
        perform_check(&flat.node, !currently_checked, shared, s, tx);
    } else if !flat.is_leaf && !shared.check_strictly {
        perform_expand(&flat.node, flat.depth, flat.is_expanded, shared, tx);
    } else if shared.multiple {
        perform_check(&flat.node, !currently_checked, shared, s, tx);
    } else {
        perform_single_select(&flat.node.value, shared, s, tx);
    }
    true
}

fn build_popup_key_handler(
    nav_nodes: Vec<NavNode>,
    flat_rows: Vec<FlatRow>,
    shared: Rc<TreeSelectShared>,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        let mut outcome = MenuKeyOutcome::Ignored;
        shared.store.update_in_place_silent(
            &shared.scope,
            &shared.focus_key,
            MenuFocusState::default,
            |f| {
                outcome = handle_menu_key(ev, &nav_nodes, f);
            },
        );
        match outcome {
            MenuKeyOutcome::Handled => {
                shared
                    .store
                    .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |_| {});
                tx.instant();
                true
            }
            MenuKeyOutcome::Close { .. } => {
                close_handler.call(s, tx);
                true
            }
            MenuKeyOutcome::Activate(id) => activate_nav_id(&id, &flat_rows, &shared, &mut s, tx),
            MenuKeyOutcome::Ignored => false,
        }
    })
}

fn build_search_key_handler(
    nav_nodes: Vec<NavNode>,
    flat_rows: Vec<FlatRow>,
    shared: Rc<TreeSelectShared>,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape => {
                let _ = &close_handler;
                false
            }
            Key::Down | Key::Up | Key::Home | Key::End => {
                let mut outcome = MenuKeyOutcome::Ignored;
                shared.store.update_in_place_silent(
                    &shared.scope,
                    &shared.focus_key,
                    MenuFocusState::default,
                    |f| {
                        outcome = handle_menu_key(ev, &nav_nodes, f);
                    },
                );
                if matches!(outcome, MenuKeyOutcome::Handled) {
                    shared.store.update(
                        &shared.scope,
                        &shared.focus_key,
                        MenuFocusState::default,
                        |_| {},
                    );
                    tx.instant();
                    true
                } else {
                    false
                }
            }
            Key::Enter => {
                let mut active_id = None;
                shared.store.update_in_place_silent(
                    &shared.scope,
                    &shared.focus_key,
                    MenuFocusState::default,
                    |f| {
                        active_id = f
                            .kb_active_id
                            .clone()
                            .or_else(|| f.pointer_hovered_id.clone());
                    },
                );
                if let Some(id) = active_id {
                    activate_nav_id(&id, &flat_rows, &shared, &mut s, tx)
                } else {
                    false
                }
            }
            Key::Backspace => {
                let mut next_q = String::new();
                let mut removed_tag = false;
                let mut next_multi = Vec::new();
                shared
                    .store
                    .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                        if !st.filter_query.is_empty() {
                            st.filter_query.pop();
                            next_q = st.filter_query.clone();
                        } else if shared.multiple
                            && !shared.multi_controlled
                            && !st.multi_values.is_empty()
                        {
                            st.multi_values.pop();
                            next_multi = st.multi_values.clone();
                            removed_tag = true;
                        }
                    });
                if removed_tag {
                    if let Some(cb) = &shared.on_multi_change {
                        cb(s.reborrow(), &next_multi, tx);
                    }
                } else {
                    if let Some(cb) = &shared.filter_method {
                        cb(s.reborrow(), &next_q, tx);
                    }
                    if let Some(cb) = &shared.on_filter {
                        cb(s.reborrow(), &next_q, tx);
                    }
                }
                shared
                    .store
                    .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |f| {
                        f.kb_active_id = None;
                    });
                true
            }
            Key::Text(t) if !t.is_empty() && t.chars().all(|c| !c.is_control()) => {
                let mut next_q = String::new();
                shared
                    .store
                    .update(&shared.scope, &shared.key, TreeSelectState::default, |st| {
                        st.filter_query.push_str(t);
                        next_q = st.filter_query.clone();
                    });
                if let Some(cb) = &shared.filter_method {
                    cb(s.reborrow(), &next_q, tx);
                }
                if let Some(cb) = &shared.on_filter {
                    cb(s.reborrow(), &next_q, tx);
                }
                shared
                    .store
                    .update(&shared.scope, &shared.focus_key, MenuFocusState::default, |f| {
                        f.kb_active_id = None;
                    });
                true
            }
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::{ElLocale, ThemeConfig};

    use super::*;

    fn sample_tree() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("1", "Level one 1").child(
                TreeSelectNode::new("1-1", "Level two 1-1")
                    .child(TreeSelectNode::new("1-1-1", "Level three 1-1-1")),
            ),
            TreeSelectNode::new("2", "Level one 2")
                .child(
                    TreeSelectNode::new("2-1", "Level two 2-1")
                        .child(TreeSelectNode::new("2-1-1", "Level three 2-1-1")),
                )
                .child(
                    TreeSelectNode::new("2-2", "Level two 2-2")
                        .child(TreeSelectNode::new("2-2-1", "Level three 2-2-1")),
                ),
        ]
    }

    fn disabled_tree() -> Vec<TreeSelectNode> {
        vec![
            TreeSelectNode::new("1", "Level one 1")
                .disabled(true)
                .child(
                    TreeSelectNode::new("1-1", "Level two 1-1")
                        .disabled(true)
                        .child(TreeSelectNode::new("1-1-1", "Level three 1-1-1").disabled(true)),
                ),
            TreeSelectNode::new("2", "Level one 2"),
        ]
    }

    fn has_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.runtime()
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    #[test]
    fn expand_collapse_and_disabled_row_chevron_stays_clickable() {
        #[derive(Default)]
        struct State {
            selected: Option<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |s, ui| {
                col().w_full().padding(24.0).child(
                    TreeSelect::new("ts-dis")
                        .width(240.0)
                        .data(disabled_tree())
                        .value_opt(s.selected.clone())
                        .on_change(|st: &mut State, v, _| st.selected = Some(v.to_owned()))
                        .build(ui),
                )
            },
            (600.0, 480.0),
        );

        h.click_key("ts-dis");
        assert!(has_key(&h, "ts-dis/popup"));
        assert!(has_key(&h, "ts-dis/node/1"));
        assert!(!has_key(&h, "ts-dis/node/1-1"));

        // Disabled row uses `aria_disabled(true)` (NOT `disabled(true)`).
        let row1 = h
            .runtime()
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ts-dis/node/1"))
            .expect("row 1");
        assert!(!row1.disabled, "disabled row must use aria_disabled so chevron stays clickable");

        // Clicking expand chevron on disabled node expands its children without selecting it.
        h.click_key("ts-dis/expand/1");
        assert!(has_key(&h, "ts-dis/node/1-1"));
        assert_eq!(h.state().selected, None);

        // Clicking disabled node content does not select it.
        h.click_key("ts-dis/content/1");
        assert_eq!(h.state().selected, None);

        // Collapsing hides child again.
        h.click_key("ts-dis/expand/1");
        assert!(!has_key(&h, "ts-dis/node/1-1"));
        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn single_select_and_clearable_with_escape_focus_return() {
        #[derive(Default)]
        struct State {
            value: Option<String>,
            clears: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |s, ui| {
                col().w_full().padding(24.0).child(
                    TreeSelect::new("ts-single")
                        .width(240.0)
                        .clearable(true)
                        .default_expand_all(true)
                        .data(sample_tree())
                        .value_opt(s.value.clone())
                        .on_change(|st: &mut State, v, _| {
                            st.value = (!v.is_empty()).then(|| v.to_owned());
                        })
                        .on_clear(|st: &mut State, _| st.clears += 1)
                        .build(ui),
                )
            },
            (600.0, 480.0),
        );

        // Open and select leaf `1-1-1`.
        h.click_key("ts-single");
        assert!(has_key(&h, "ts-single/node/1-1-1"));
        h.click_key("ts-single/content/1-1-1");
        assert_eq!(h.state().value.as_deref(), Some("1-1-1"));
        assert!(!has_key(&h, "ts-single/popup"));

        // Clearable button resets value without reopening popup.
        h.click_key("ts-single/clear");
        assert_eq!(h.state().value, None);
        assert_eq!(h.state().clears, 1);
        assert!(!has_key(&h, "ts-single/popup"));

        // Reopen with keyboard & close via Escape returning focus to trigger.
        h.click_key("ts-single");
        assert!(has_key(&h, "ts-single/popup"));
        h.press_key(Key::Escape);
        assert!(!has_key(&h, "ts-single/popup"));
        h.assert_focus_returned("ts-single");
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn multiple_checkbox_cascade_and_check_strictly() {
        #[derive(Default)]
        struct State {
            cascade: Vec<String>,
            strict: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |s, ui| {
                row().w_full().padding(24.0).gap(20.0)
                    .child(
                        TreeSelect::new("ts-cas")
                            .width(240.0)
                            .multiple(true)
                            .show_checkbox(true)
                            .default_expand_all(true)
                            .data(sample_tree())
                            .values(s.cascade.clone())
                            .on_multi_change(|st: &mut State, vals, _| {
                                st.cascade = vals.to_vec();
                            })
                            .build(ui),
                    )
                    .child(
                        TreeSelect::new("ts-str")
                            .width(240.0)
                            .multiple(true)
                            .show_checkbox(true)
                            .check_strictly(true)
                            .check_on_click_node(true)
                            .default_expand_all(true)
                            .data(sample_tree())
                            .values(s.strict.clone())
                            .on_multi_change(|st: &mut State, vals, _| {
                                st.strict = vals.to_vec();
                            })
                            .build(ui),
                    )
            },
            (720.0, 520.0),
        );

        // Cascade mode: checking branch `2` selects descendant leaves `2-1-1` and `2-2-1`.
        h.click_key("ts-cas");
        h.click_key("ts-cas/check/2");
        assert_eq!(h.state().cascade, vec!["2-1-1", "2-2-1"]);
        h.click_key("ts-cas/tag-close-2-1-1");
        assert_eq!(h.state().cascade, vec!["2-2-1"]);
        h.press_key(Key::Escape);

        // Strict + check_on_click_node mode: clicking branch `1` content selects ONLY `"1"`.
        h.click_key("ts-str");
        h.click_key("ts-str/content/1");
        assert_eq!(h.state().strict, vec!["1"]);
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn filterable_and_lazy_loading_work_with_locale_and_zero_fps_idle() {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        let mut h = RuneTestHarness::with_config(
            (),
            |_, ui| {
                row().w_full().padding(24.0).gap(20.0)
                    .child(
                        TreeSelect::new("ts-flt")
                            .width(240.0)
                            .filterable(true)
                            .data(sample_tree())
                            .build(ui),
                    )
                    .child(
                        TreeSelect::new("ts-lazy")
                            .width(240.0)
                            .lazy(true)
                            .default_value("5")
                            .cache_data([TreeSelectNode::leaf("5", "lazy load node5")])
                            .load_fn(|node, level| {
                                if level == 0 {
                                    Ok(vec![TreeSelectNode::new("root-1", "Lazy Root 1")])
                                } else {
                                    Ok(vec![TreeSelectNode::leaf(
                                        format!("{}-c", node.value),
                                        "Lazy Child",
                                    )])
                                }
                            })
                            .build(ui),
                    )
            },
            (720.0, 520.0),
            cfg,
            ElLocale::zh_cn(),
        );

        // Open filterable and narrow to `2-2-1`.
        h.click_key("ts-flt");
        h.click_key("ts-flt/search");
        h.type_text("2-2-1");
        assert!(has_key(&h, "ts-flt/node/2-2-1"));
        assert!(!has_key(&h, "ts-flt/node/1"));

        // Non-matching query displays lazy zh-CN `select.no_match` message.
        h.type_text("zzz");
        assert!(has_key(&h, "ts-flt/popup/empty"));
        h.press_key(Key::Escape);

        // Lazy root loads on open and child loads on expand.
        h.click_key("ts-lazy");
        assert!(has_key(&h, "ts-lazy/node/root-1"));
        h.click_key("ts-lazy/expand/root-1");
        assert!(has_key(&h, "ts-lazy/node/root-1-c"));

        // 0-FPS idle invariant once settled.
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.runtime().animating());
        assert!(h.runtime().next_wake().is_none());
        h.assert_no_duplicate_keys();
    }
}
