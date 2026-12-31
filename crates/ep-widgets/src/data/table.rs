//! Element Plus `2.14.10` `Table` and `TableColumn` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/table/` and
//! `.ref/element-plus/packages/theme-chalk/src/table.scss`.
//!
//! Built strictly on `ep_primitives` (`OverlayScrollbar`, `CheckIndicator`, `PopperFrame`,
//! `PopupDismiss`, `ElIcon`, `PartModifiers`, `WidgetStore`) and `crate::basic::Button`, with
//! zero `thread_local!`, `#![forbid(unsafe_code)]`, instance-isolated uncontrolled state, lazy
//! `ElLocale::table` copy, tabular numerals (`theme.font_tabular`), nested overlay support via
//! `&UiCtx`, and `0 FPS` idle when settled.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, El, Live, ScrollPos, ScrollSpec, StateAccess, TextStyle, Tx, TxHandler,
    col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_RIGHT, CARET_BOTTOM, CARET_TOP, FILTER};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, OverlayScrollBarInsets,
    OverlayScrollBarStyle, PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode,
    ScrollBarConfig, ScrollBarVisibility, build_overlay_scrollbar_track,
    get_or_init_overlay_scrollbar_handles,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, rgba};

use crate::basic::{Button, ButtonType};

const DEFAULT_SELECTION_WIDTH: f32 = 48.0;
const DEFAULT_INDEX_WIDTH: f32 = 50.0;
const DEFAULT_EXPAND_WIDTH: f32 = 48.0;
const DEFAULT_MIN_COL_WIDTH: f32 = 80.0;
const FIXED_SHADOW_WIDTH: f32 = 10.0;
const EMPTY_BLOCK_MIN_HEIGHT: f32 = 60.0;

/// Horizontal alignment for table column headers and cells (`align` / `header-align`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableColumnAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// Sort direction matching Element Plus `TableSortOrder` (`ascending` / `descending` / `null`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableSortOrder {
    #[default]
    None,
    Ascending,
    Descending,
}

impl TableSortOrder {
    /// Cycles `None -> Ascending -> Descending -> None` matching Element Plus header clicks.
    pub const fn next(self) -> Self {
        match self {
            Self::None => Self::Ascending,
            Self::Ascending => Self::Descending,
            Self::Descending => Self::None,
        }
    }
}

/// Column pinning side matching Element Plus `fixed` (`left` / `right`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableColumnFixed {
    Left,
    Right,
}

/// Single filter menu option matching Element Plus `{ text, value }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableFilterOption {
    pub text: String,
    pub value: String,
}

impl TableFilterOption {
    /// Creates a new filter option with display `text` and match `value`.
    pub fn new(text: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            value: value.into(),
        }
    }
}

/// Semantic sub-parts of [`Table`] customizable via [`PartModifiers<TablePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TablePart {
    Root,
    Header,
    HeaderCell,
    Body,
    Row,
    Cell,
    Summary,
    Empty,
}

/// Callback type for custom row keys (`(row, index) -> String`).
pub type TableRowKeyFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Callback type for extracting plain text for a cell (`(row, index) -> String`).
pub type TableCellTextFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Callback type for custom cell rendering receiving `&UiCtx` (supports nested overlay poppers).
pub type TableCellRenderFn<T> = Rc<dyn Fn(&T, usize, &UiCtx) -> El>;
/// Callback type for custom header rendering receiving `(label, &UiCtx)`.
pub type TableHeaderRenderFn = Rc<dyn Fn(&str, &UiCtx) -> El>;
/// Callback type for expanded row detail panel rendering receiving `(row, index, &UiCtx)`.
pub type TableExpandRenderFn<T> = Rc<dyn Fn(&T, usize, &UiCtx) -> El>;
/// Callback type for custom column sorting comparator.
pub type TableSortCmpFn<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
/// Callback type for custom column filter predicate (`(filter_value, row) -> bool`).
pub type TableFilterMatchFn<T> = Rc<dyn Fn(&str, &T) -> bool>;
/// Callback type determining whether a row's selection checkbox is enabled.
pub type TableSelectableFn<T> = Rc<dyn Fn(&T, usize) -> bool>;
/// Callback type determining whether a row can be expanded.
pub type TableRowExpandableFn<T> = Rc<dyn Fn(&T, usize) -> bool>;
/// Callback type returning an optional custom background tint for status rows.
pub type TableRowBgFn<T> = Rc<dyn Fn(&T, usize) -> Option<Color>>;
/// Callback type computing custom summary row text per column.
pub type TableSummaryFn<T> = Rc<dyn Fn(&[TableColumn<T>], &[&T], &UiCtx) -> Vec<String>>;
/// Callback type extracting an optional numeric value for sorting and summary aggregation.
pub type TableNumericFn<T> = Rc<dyn Fn(&T) -> Option<f64>>;
/// Callback type formatting row index labels.
pub type TableIndexFn = Rc<dyn Fn(usize) -> String>;

type SortChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, TableSortOrder, &mut Tx)>;
type SelectionChangeFn = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;
type CurrentChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<String>, &mut Tx)>;
type ExpandChangeFn = Rc<dyn Fn(StateAccess<'_>, String, bool, &mut Tx)>;
type RowClickFn = Rc<dyn Fn(StateAccess<'_>, String, usize, &mut Tx)>;
type FilterChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, Vec<String>, &mut Tx)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableColumnKind {
    Data,
    Selection,
    Index,
    Expand,
}

/// Column definition for [`Table`].
pub struct TableColumn<T: 'static> {
    kind: TableColumnKind,
    key: String,
    label: String,
    width: Option<f32>,
    min_width: f32,
    align: TableColumnAlign,
    header_align: Option<TableColumnAlign>,
    fixed: Option<TableColumnFixed>,
    sortable: bool,
    sort_cmp: Option<TableSortCmpFn<T>>,
    formatter: Option<TableCellTextFn<T>>,
    numeric: Option<TableNumericFn<T>>,
    render: Option<TableCellRenderFn<T>>,
    header_render: Option<TableHeaderRenderFn>,
    filters: Vec<TableFilterOption>,
    filter_method: Option<TableFilterMatchFn<T>>,
    filter_multiple: bool,
    filter_placement: Placement,
    show_overflow_tooltip: bool,
    tabular: bool,
    sum: bool,
    index_method: Option<TableIndexFn>,
    selectable: Option<TableSelectableFn<T>>,
}

impl<T: 'static> TableColumn<T> {
    /// Creates a data column identified by `key` with header `label`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            kind: TableColumnKind::Data,
            key: key.into(),
            label: label.into(),
            width: None,
            min_width: DEFAULT_MIN_COL_WIDTH,
            align: TableColumnAlign::Left,
            header_align: None,
            fixed: None,
            sortable: false,
            sort_cmp: None,
            formatter: None,
            numeric: None,
            render: None,
            header_render: None,
            filters: Vec::new(),
            filter_method: None,
            filter_multiple: true,
            filter_placement: Placement::BottomStart,
            show_overflow_tooltip: false,
            tabular: false,
            sum: true,
            index_method: None,
            selectable: None,
        }
    }

    /// Creates a checkbox selection column (`type="selection"`).
    pub fn selection() -> Self {
        Self {
            kind: TableColumnKind::Selection,
            key: "__selection".to_owned(),
            label: String::new(),
            width: Some(DEFAULT_SELECTION_WIDTH),
            min_width: DEFAULT_SELECTION_WIDTH,
            align: TableColumnAlign::Center,
            header_align: Some(TableColumnAlign::Center),
            sum: false,
            ..Self::new("__selection", "")
        }
    }

    /// Creates a row-index column (`type="index"`).
    pub fn index(label: impl Into<String>) -> Self {
        Self {
            kind: TableColumnKind::Index,
            key: "__index".to_owned(),
            label: label.into(),
            width: Some(DEFAULT_INDEX_WIDTH),
            min_width: DEFAULT_INDEX_WIDTH,
            align: TableColumnAlign::Center,
            header_align: Some(TableColumnAlign::Center),
            tabular: true,
            sum: false,
            ..Self::new("__index", "")
        }
    }

    /// Creates a row-expand chevron column (`type="expand"`).
    pub fn expand() -> Self {
        Self {
            kind: TableColumnKind::Expand,
            key: "__expand".to_owned(),
            label: String::new(),
            width: Some(DEFAULT_EXPAND_WIDTH),
            min_width: DEFAULT_EXPAND_WIDTH,
            align: TableColumnAlign::Center,
            header_align: Some(TableColumnAlign::Center),
            sum: false,
            ..Self::new("__expand", "")
        }
    }

    /// Returns this column's stable key.
    pub fn key_str(&self) -> &str {
        &self.key
    }

    /// Returns this column's header label text.
    pub fn label_str(&self) -> &str {
        &self.label
    }

    /// Sets explicit fixed column width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.width = Some(width);
        }
        self
    }

    /// Sets minimum flexible column width in logical points (default `80.0`).
    pub fn min_width(mut self, min_width: f32) -> Self {
        if min_width.is_finite() && min_width > 0.0 {
            self.min_width = min_width;
        }
        self
    }

    /// Sets horizontal alignment for cell content (and header unless `header_align` overrides it).
    pub fn align(mut self, align: TableColumnAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets horizontal alignment for header content independently of body cells.
    pub fn header_align(mut self, align: TableColumnAlign) -> Self {
        self.header_align = Some(align);
        self
    }

    /// Pins this column to the left or right edge during horizontal scrolling.
    pub fn fixed(mut self, fixed: TableColumnFixed) -> Self {
        self.fixed = Some(fixed);
        self
    }

    /// Pins this column to the left edge.
    pub fn fixed_left(self) -> Self {
        self.fixed(TableColumnFixed::Left)
    }

    /// Pins this column to the right edge.
    pub fn fixed_right(self) -> Self {
        self.fixed(TableColumnFixed::Right)
    }

    /// Enables or disables header sorting for this column.
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Supplies a custom comparator and marks the column sortable.
    pub fn sort_by(mut self, cmp: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.sortable = true;
        self.sort_cmp = Some(Rc::new(cmp));
        self
    }

    /// Formats cell text given `(row, row_index)` (also used for default sort/filter/summary).
    pub fn formatter(mut self, f: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    /// Convenience formatter ignoring the row index.
    pub fn value(mut self, f: impl Fn(&T) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(move |row, _| f(row)));
        self
    }

    /// Supplies a numeric extractor for exact numeric sorting and automatic summary sums.
    /// Automatically enables tabular numerals (`theme.font_tabular`).
    pub fn numeric(mut self, f: impl Fn(&T) -> Option<f64> + 'static) -> Self {
        self.numeric = Some(Rc::new(f));
        self.tabular = true;
        self
    }

    /// Custom cell renderer receiving `(&row, row_index, &UiCtx)`.
    ///
    /// Nested poppers/popovers/tooltips emitted via `&UiCtx` are routed into the root overlay
    /// collector with scope-isolated keys.
    pub fn render(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.render = Some(Rc::new(f));
        self
    }

    /// Custom header renderer receiving `(label, &UiCtx)`.
    pub fn render_header(mut self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self {
        self.header_render = Some(Rc::new(f));
        self
    }

    /// Configures column filter options displayed in an anchored `PopperFrame` menu.
    pub fn filters(mut self, options: impl IntoIterator<Item = TableFilterOption>) -> Self {
        self.filters = options.into_iter().collect();
        self
    }

    /// Supplies a custom predicate matching `(filter_value, row)`.
    /// When omitted, defaults to comparing `formatter(row, 0) == filter_value`.
    pub fn filter_method(mut self, f: impl Fn(&str, &T) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(f));
        self
    }

    /// Toggles multi-select checkboxes (`true`, default) vs instant single-pick (`false`) in filters.
    pub fn filter_multiple(mut self, multiple: bool) -> Self {
        self.filter_multiple = multiple;
        self
    }

    /// Placement of the anchored filter popup (default `Placement::BottomStart`).
    pub fn filter_placement(mut self, placement: Placement) -> Self {
        self.filter_placement = placement;
        self
    }

    /// Truncates long single-line text with ellipsis and attaches the full string as hover help.
    pub fn show_overflow_tooltip(mut self, show: bool) -> Self {
        self.show_overflow_tooltip = show;
        self
    }

    /// Forces tabular numerals (`'tnum' 1`) for jitter-free numeric alignment.
    pub fn tabular(mut self, tabular: bool) -> Self {
        self.tabular = tabular;
        self
    }

    /// Controls whether default summary computation aggregates this column (default `true`).
    pub fn sum(mut self, include: bool) -> Self {
        self.sum = include;
        self
    }

    /// Custom index label formatter for `TableColumn::index(...)` (0-based row index).
    pub fn index_method(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.index_method = Some(Rc::new(f));
        self
    }

    /// Per-row predicate controlling whether selection checkboxes are enabled.
    pub fn selectable(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.selectable = Some(Rc::new(f));
        self
    }

    fn effective_header_align(&self) -> TableColumnAlign {
        self.header_align.unwrap_or(self.align)
    }

    fn layout_width(&self) -> f32 {
        self.width.unwrap_or(self.min_width)
    }

    fn extract_text(&self, row: &T, idx: usize) -> String {
        if let Some(f) = &self.formatter {
            f(row, idx)
        } else if let Some(n) = &self.numeric {
            n(row).map(format_number).unwrap_or_default()
        } else {
            String::new()
        }
    }

    fn extract_numeric(&self, row: &T, idx: usize) -> Option<f64> {
        if let Some(n) = &self.numeric {
            n(row)
        } else if let Some(f) = &self.formatter {
            parse_numeric_str(&f(row, idx))
        } else {
            None
        }
    }

    fn matches_filter(&self, value: &str, row: &T) -> bool {
        if let Some(f) = &self.filter_method {
            f(value, row)
        } else {
            self.extract_text(row, 0) == value
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct TableInternalState {
    sort_col: Option<String>,
    sort_order: TableSortOrder,
    sort_initialized: bool,
    selected_keys: Vec<String>,
    expanded_keys: Vec<String>,
    expand_initialized: bool,
    current_row_key: Option<String>,
    filters: BTreeMap<String, Vec<String>>,
    open_filter_col: Option<String>,
    draft_filter_values: Vec<String>,
}

#[derive(Clone)]
struct TableShadowLives {
    left: Live<f32>,
    right: Live<f32>,
}

impl Default for TableShadowLives {
    fn default() -> Self {
        Self {
            left: Live::new(0.0),
            right: Live::new(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TableMetrics {
    font_size: f32,
    line_height: f32,
    cell_px: f32,
    cell_py: f32,
    row_h: f32,
    header_h: f32,
    check_compact: bool,
}

impl TableMetrics {
    fn from_theme(theme: &ElTheme, size: ComponentSize) -> Self {
        match size {
            ComponentSize::Large => {
                let fs = theme.font_size_base;
                let lh = theme.line_height_base;
                let py = 12.0;
                let h = (lh + py * 2.0).round();
                Self {
                    font_size: fs,
                    line_height: lh,
                    cell_px: 16.0,
                    cell_py: py,
                    row_h: h,
                    header_h: h,
                    check_compact: false,
                }
            }
            ComponentSize::Default => {
                let fs = theme.font_size_base;
                let lh = theme.line_height_base;
                let py = 8.0;
                let h = (lh + py * 2.0).round();
                Self {
                    font_size: fs,
                    line_height: lh,
                    cell_px: 12.0,
                    cell_py: py,
                    row_h: h,
                    header_h: h,
                    check_compact: false,
                }
            }
            ComponentSize::Small => {
                let fs = theme.font_size_extra_small;
                let lh = theme.line_height_sm.max(18.0);
                let py = 4.0;
                let h = (lh + py * 2.0).round();
                Self {
                    font_size: fs,
                    line_height: lh,
                    cell_px: 8.0,
                    cell_py: py,
                    row_h: h,
                    header_h: h,
                    check_compact: true,
                }
            }
        }
    }
}

/// Element Plus `2.14.10` `Table` widget (`<el-table>`).
pub struct Table<T: 'static> {
    key: Option<String>,
    data: Vec<T>,
    columns: Vec<TableColumn<T>>,
    row_key: Option<TableRowKeyFn<T>>,
    stripe: bool,
    border: bool,
    size: Option<ComponentSize>,
    height: Option<f32>,
    max_height: Option<f32>,
    show_header: bool,
    highlight_current_row: bool,
    current_row_key: Option<Option<String>>,
    default_sort: Option<(String, TableSortOrder)>,
    controlled_sort: Option<(Option<String>, TableSortOrder)>,
    selectable: bool,
    row_selectable: Option<TableSelectableFn<T>>,
    selected_keys: Option<Vec<String>>,
    expand_render: Option<TableExpandRenderFn<T>>,
    row_expandable: Option<TableRowExpandableFn<T>>,
    expanded_keys: Option<Vec<String>>,
    default_expand_all: bool,
    show_summary: bool,
    sum_text: Option<String>,
    summary_method: Option<TableSummaryFn<T>>,
    empty_text: Option<String>,
    row_bg: Option<TableRowBgFn<T>>,
    scrollbar_visibility: ScrollBarVisibility,
    on_sort_change: Option<SortChangeFn>,
    on_selection_change: Option<SelectionChangeFn>,
    on_current_change: Option<CurrentChangeFn>,
    on_expand_change: Option<ExpandChangeFn>,
    on_row_click: Option<RowClickFn>,
    on_filter_change: Option<FilterChangeFn>,
    parts: PartModifiers<TablePart>,
}

impl<T: 'static> Table<T> {
    /// Creates a new `Table` backed by `data`.
    pub fn new(data: Vec<T>) -> Self {
        Self {
            key: None,
            data,
            columns: Vec::new(),
            row_key: None,
            stripe: false,
            border: false,
            size: None,
            height: None,
            max_height: None,
            show_header: true,
            highlight_current_row: false,
            current_row_key: None,
            default_sort: None,
            controlled_sort: None,
            selectable: false,
            row_selectable: None,
            selected_keys: None,
            expand_render: None,
            row_expandable: None,
            expanded_keys: None,
            default_expand_all: false,
            show_summary: false,
            sum_text: None,
            summary_method: None,
            empty_text: None,
            row_bg: None,
            scrollbar_visibility: ScrollBarVisibility::Optional,
            on_sort_change: None,
            on_selection_change: None,
            on_current_change: None,
            on_expand_change: None,
            on_row_click: None,
            on_filter_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable instance key isolating `WidgetStore` state, scrollbars, and overlay keys.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Supplies a stable unique key extractor for each row so selection and expansion persist
    /// across sorting and filtering. Defaults to the original row index string.
    pub fn row_key(mut self, f: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.row_key = Some(Rc::new(f));
        self
    }

    /// Appends one [`TableColumn`].
    pub fn column(mut self, column: TableColumn<T>) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends multiple [`TableColumn`] definitions.
    pub fn columns(mut self, cols: impl IntoIterator<Item = TableColumn<T>>) -> Self {
        self.columns.extend(cols);
        self
    }

    /// Enables zebra-striped rows (`stripe`).
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Enables outer and vertical column borders (`border`).
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets table density size (`Large`, `Default`, or `Small`). Inherits `FieldScope` when omitted.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets a fixed outer table height in logical points with sticky header and `OverlayScrollbar`.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0.0 {
            self.height = Some(height);
        }
        self
    }

    /// Sets a maximum outer table height in logical points with sticky header and `OverlayScrollbar`.
    pub fn max_height(mut self, max_height: f32) -> Self {
        if max_height.is_finite() && max_height > 0.0 {
            self.max_height = Some(max_height);
        }
        self
    }

    /// Toggles column header visibility (`show-header`, default `true`).
    pub fn show_header(mut self, show: bool) -> Self {
        self.show_header = show;
        self
    }

    /// Highlights the active/clicked row with `primary.light_9` (`highlight-current-row`).
    pub fn highlight_current_row(mut self, highlight: bool) -> Self {
        self.highlight_current_row = highlight;
        self
    }

    /// Controlled current-row key override (`Some(Some(k))` selects `k`, `Some(None)` clears).
    pub fn current_row_key(mut self, key: Option<String>) -> Self {
        self.current_row_key = Some(key);
        self
    }

    /// Sets the initial sort column and order applied once for uncontrolled sorting.
    pub fn default_sort(mut self, col_key: impl Into<String>, order: TableSortOrder) -> Self {
        self.default_sort = Some((col_key.into(), order));
        self
    }

    /// Controlled sort state override.
    pub fn sort(mut self, col_key: Option<String>, order: TableSortOrder) -> Self {
        self.controlled_sort = Some((col_key, order));
        self
    }

    /// Enables row multi-selection, automatically prepending a selection column if none exists.
    pub fn selectable(mut self, enabled: bool) -> Self {
        self.selectable = enabled;
        self
    }

    /// Supplies a per-row predicate restricting which rows can be selected.
    pub fn row_selectable(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.row_selectable = Some(Rc::new(f));
        self.selectable = true;
        self
    }

    /// Controlled selected row keys override.
    pub fn selected_keys(mut self, keys: Vec<String>) -> Self {
        self.selected_keys = Some(keys);
        self
    }

    /// Enables expandable rows with a custom detail renderer receiving `(&row, index, &UiCtx)`.
    /// Automatically prepends an expand chevron column if none exists.
    pub fn expandable(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.expand_render = Some(Rc::new(f));
        self
    }

    /// Per-row predicate controlling whether each row's expand chevron is enabled.
    pub fn row_expandable(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.row_expandable = Some(Rc::new(f));
        self
    }

    /// Controlled expanded row keys override.
    pub fn expanded_keys(mut self, keys: Vec<String>) -> Self {
        self.expanded_keys = Some(keys);
        self
    }

    /// Expands all expandable rows on initial mount when uncontrolled.
    pub fn default_expand_all(mut self, expand_all: bool) -> Self {
        self.default_expand_all = expand_all;
        self
    }

    /// Displays a summary row at the bottom of the table (`show-summary`).
    pub fn show_summary(mut self, show: bool) -> Self {
        self.show_summary = show;
        self
    }

    /// Overrides the first-column summary label (defaults lazily to `cx.locale().table.sum_text`).
    pub fn sum_text(mut self, text: impl Into<String>) -> Self {
        self.sum_text = Some(text.into());
        self
    }

    /// Supplies a custom summary row generator receiving `(&columns, &visible_rows, &UiCtx)`.
    pub fn summary_method(
        mut self,
        f: impl Fn(&[TableColumn<T>], &[&T], &UiCtx) -> Vec<String> + 'static,
    ) -> Self {
        self.summary_method = Some(Rc::new(f));
        self
    }

    /// Overrides the empty-data message (defaults lazily to `cx.locale().table.empty_text`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// Optional per-row status background override (e.g., warning/success tinted rows).
    pub fn row_bg(mut self, f: impl Fn(&T, usize) -> Option<Color> + 'static) -> Self {
        self.row_bg = Some(Rc::new(f));
        self
    }

    /// Configures overlay scrollbar visibility (`Optional` by default).
    pub fn scrollbar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.scrollbar_visibility = visibility;
        self
    }

    /// Typed callback invoked when a column header changes sort state.
    pub fn on_sort_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, TableSortOrder, &mut Tx) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Rc::new(move |s: StateAccess<'_>, col, order, tx| {
            f(s.downcast::<S>(), col, order, tx);
        }));
        self
    }

    /// State-erased sort change callback.
    pub fn on_sort_change_any(
        mut self,
        f: impl Fn(&str, TableSortOrder, &mut Tx) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Rc::new(move |_, col, order, tx| f(col, order, tx)));
        self
    }

    /// Typed callback invoked when row selection changes.
    pub fn on_selection_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |s: StateAccess<'_>, keys, tx| {
            f(s.downcast::<S>(), keys, tx);
        }));
        self
    }

    /// State-erased selection change callback.
    pub fn on_selection_change_any(
        mut self,
        f: impl Fn(Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |_, keys, tx| f(keys, tx)));
        self
    }

    /// Typed callback invoked when the highlighted current row changes.
    pub fn on_current_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_current_change = Some(Rc::new(move |s: StateAccess<'_>, key, tx| {
            f(s.downcast::<S>(), key, tx);
        }));
        self
    }

    /// State-erased current row change callback.
    pub fn on_current_change_any(
        mut self,
        f: impl Fn(Option<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_current_change = Some(Rc::new(move |_, key, tx| f(key, tx)));
        self
    }

    /// Typed callback invoked when a row expands or collapses.
    pub fn on_expand_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_expand_change = Some(Rc::new(move |s: StateAccess<'_>, key, expanded, tx| {
            f(s.downcast::<S>(), key, expanded, tx);
        }));
        self
    }

    /// Typed callback invoked when a body row is clicked.
    pub fn on_row_click<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_row_click = Some(Rc::new(move |s: StateAccess<'_>, key, idx, tx| {
            f(s.downcast::<S>(), key, idx, tx);
        }));
        self
    }

    /// Typed callback invoked when a column filter is confirmed or reset.
    pub fn on_filter_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_filter_change = Some(Rc::new(move |s: StateAccess<'_>, col, vals, tx| {
            f(s.downcast::<S>(), col, vals, tx);
        }));
        self
    }

    /// Customizes a semantic [`TablePart`] sub-element.
    pub fn map_part(
        mut self,
        part: TablePart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the `Table` element styled from `cx.theme()` and localized from `cx.locale()`.
    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let base_key = self.key.take().unwrap_or_else(|| "ep-table".to_owned());
        let size = self
            .size
            .or(cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = TableMetrics::from_theme(theme, size);

        if self.selectable
            && !self
                .columns
                .iter()
                .any(|c| c.kind == TableColumnKind::Selection)
        {
            self.columns.insert(0, TableColumn::selection());
        }
        if self.expand_render.is_some()
            && !self
                .columns
                .iter()
                .any(|c| c.kind == TableColumnKind::Expand)
        {
            let insert_at = usize::from(
                self.columns
                    .first()
                    .is_some_and(|c| c.kind == TableColumnKind::Selection),
            );
            self.columns.insert(insert_at, TableColumn::expand());
        }

        let row_keys: Vec<String> = self
            .data
            .iter()
            .enumerate()
            .map(|(i, row)| {
                self.row_key
                    .as_ref()
                    .map_or_else(|| i.to_string(), |f| f(row, i))
            })
            .collect();

        let row_selectable_flags: Vec<bool> = {
            let col_pred = self
                .columns
                .iter()
                .find(|c| c.kind == TableColumnKind::Selection)
                .and_then(|c| c.selectable.as_ref());
            let pred = self.row_selectable.as_ref().or(col_pred);
            self.data
                .iter()
                .enumerate()
                .map(|(i, row)| pred.is_none_or(|f| f(row, i)))
                .collect()
        };

        let store = cx.store();
        let scope = cx.scope().to_owned();
        let mut st = store.get_or_insert_with(&scope, &base_key, TableInternalState::default);

        if !st.sort_initialized {
            st.sort_initialized = true;
            if let Some((col_key, order)) = &self.default_sort {
                st.sort_col = Some(col_key.clone());
                st.sort_order = *order;
            }
            store.set_silent(&scope, &base_key, st.clone());
        }
        if !st.expand_initialized {
            st.expand_initialized = true;
            if self.default_expand_all && self.expand_render.is_some() {
                st.expanded_keys = self
                    .data
                    .iter()
                    .enumerate()
                    .filter(|(i, row)| self.row_expandable.as_ref().is_none_or(|f| f(row, *i)))
                    .map(|(i, _)| row_keys[i].clone())
                    .collect();
            }
            store.set_silent(&scope, &base_key, st.clone());
        }

        let (active_sort_col, active_sort_order) = match &self.controlled_sort {
            Some((col, order)) => (col.clone(), *order),
            None => (st.sort_col.clone(), st.sort_order),
        };
        let active_selected = self
            .selected_keys
            .clone()
            .unwrap_or_else(|| st.selected_keys.clone());
        let active_expanded = self
            .expanded_keys
            .clone()
            .unwrap_or_else(|| st.expanded_keys.clone());
        let active_current = self
            .current_row_key
            .clone()
            .unwrap_or_else(|| st.current_row_key.clone());

        // Compute filtered + stably sorted visible row indices.
        let mut visible_indices: Vec<usize> = (0..self.data.len())
            .filter(|&i| {
                let row = &self.data[i];
                for col in &self.columns {
                    if let Some(selected_vals) = st.filters.get(&col.key)
                        && !selected_vals.is_empty()
                        && !selected_vals.iter().any(|v| col.matches_filter(v, row))
                    {
                        return false;
                    }
                }
                true
            })
            .collect();

        if active_sort_order != TableSortOrder::None
            && let Some(sort_key) = active_sort_col.as_deref()
            && let Some(sort_col) = self.columns.iter().find(|c| c.key == sort_key)
        {
            visible_indices.sort_by(|&a, &b| {
                let ord = compare_rows(sort_col, &self.data[a], a, &self.data[b], b);
                if active_sort_order == TableSortOrder::Descending {
                    ord.reverse()
                } else {
                    ord
                }
            });
        }

        let selectable_visible_keys: Vec<String> = visible_indices
            .iter()
            .copied()
            .filter(|&i| row_selectable_flags[i])
            .map(|i| row_keys[i].clone())
            .collect();

        let selected_visible_count = selectable_visible_keys
            .iter()
            .filter(|k| active_selected.contains(k))
            .count();
        let all_selected = !selectable_visible_keys.is_empty()
            && selected_visible_count == selectable_visible_keys.len();
        let some_selected = selected_visible_count > 0 && !all_selected;

        let summary_values = if self.show_summary && !visible_indices.is_empty() {
            let rows_ref: Vec<&T> = visible_indices.iter().map(|&i| &self.data[i]).collect();
            if let Some(sum_fn) = &self.summary_method {
                sum_fn(&self.columns, &rows_ref, cx)
            } else {
                let sum_label = self
                    .sum_text
                    .as_deref()
                    .unwrap_or(&cx.locale().table.sum_text);
                compute_default_summaries(&self.columns, &self.data, &visible_indices, sum_label)
            }
        } else {
            Vec::new()
        };

        // Partition columns for fixed-column support.
        let left_indices: Vec<usize> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.fixed == Some(TableColumnFixed::Left))
            .map(|(i, _)| i)
            .collect();
        let center_indices: Vec<usize> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.fixed.is_none())
            .map(|(i, _)| i)
            .collect();
        let right_indices: Vec<usize> = self
            .columns
            .iter()
            .enumerate()
            .filter(|(_, c)| c.fixed == Some(TableColumnFixed::Right))
            .map(|(i, _)| i)
            .collect();
        let has_fixed = !left_indices.is_empty() || !right_indices.is_empty();
        let has_v_scroll = self.height.is_some() || self.max_height.is_some();

        let render_ctx = TableRenderCtx {
            base_key: &base_key,
            scope: &scope,
            cx,
            theme,
            metrics,
            border: self.border,
            stripe: self.stripe,
            highlight_current_row: self.highlight_current_row,
            active_sort_col: active_sort_col.as_deref(),
            active_sort_order,
            active_selected: &active_selected,
            active_expanded: &active_expanded,
            active_current: active_current.as_deref(),
            all_selected,
            some_selected,
            selectable_visible_keys: &selectable_visible_keys,
            row_keys: &row_keys,
            row_selectable_flags: &row_selectable_flags,
            filters: &st.filters,
            open_filter_col: st.open_filter_col.as_deref(),
            draft_filter_values: &st.draft_filter_values,
            selection_controlled: self.selected_keys.is_some(),
            sort_controlled: self.controlled_sort.is_some(),
            expand_controlled: self.expanded_keys.is_some(),
            current_controlled: self.current_row_key.is_some(),
            row_expandable: self.row_expandable.as_ref(),
            expand_render: self.expand_render.as_ref(),
            row_bg: self.row_bg.as_ref(),
            on_sort_change: self.on_sort_change.as_ref(),
            on_selection_change: self.on_selection_change.as_ref(),
            on_current_change: self.on_current_change.as_ref(),
            on_expand_change: self.on_expand_change.as_ref(),
            on_row_click: self.on_row_click.as_ref(),
            on_filter_change: self.on_filter_change.as_ref(),
            parts: &self.parts,
        };

        let empty_text = self
            .empty_text
            .as_deref()
            .unwrap_or(&cx.locale().table.empty_text);
        let border_color = theme.border_color_lighter;

        // Build content according to fixed-column & vertical-scroll configuration.
        let inner = if has_fixed {
            self.build_fixed_layout(
                &render_ctx,
                &left_indices,
                &center_indices,
                &right_indices,
                &visible_indices,
                &summary_values,
                empty_text,
                has_v_scroll,
            )
        } else {
            self.build_standard_layout(
                &render_ctx,
                &visible_indices,
                &summary_values,
                empty_text,
                has_v_scroll,
            )
        };

        let mut root = col()
            .key(base_key.clone())
            .role("table")
            .w_full()
            .min_w(0.0)
            .fill(theme.fill_color_blank)
            .clip_x()
            .clip_y();

        if let Some(h) = self.height {
            root = root.h(h);
        } else if let Some(mh) = self.max_height {
            root = root.max_h(mh);
        }
        if self.border {
            root = root.border(1.0, border_color).border_layout();
        }
        root = root.child(inner);

        self.parts.apply_part(TablePart::Root, root, theme)
    }

    fn build_standard_layout(
        &self,
        rcx: &TableRenderCtx<'_, T>,
        visible_indices: &[usize],
        summary_values: &[String],
        empty_text: &str,
        has_v_scroll: bool,
    ) -> El {
        let all_col_indices: Vec<usize> = (0..self.columns.len()).collect();
        let mut container = col().w_full().min_w(0.0);
        if self.height.is_some() {
            container = container.grow(1.0).min_h(0.0);
        } else if let Some(mh) = self.max_height {
            container = container.max_h(mh).min_h(0.0);
        }

        if self.show_header {
            let hdr = self.build_header_row(
                rcx,
                &all_col_indices,
                self.columns.len(),
                false,
                "hdr",
            );
            container = container.child(hdr);
        }

        let mut body_rows = col()
            .key(format!("{}/body", rcx.base_key))
            .w_full()
            .min_w(0.0);
        if visible_indices.is_empty() {
            body_rows = body_rows.child(build_empty_block(rcx, empty_text));
        } else {
            for (vis_idx, &data_idx) in visible_indices.iter().enumerate() {
                let row_el = self.build_data_row(
                    rcx,
                    &all_col_indices,
                    self.columns.len(),
                    data_idx,
                    vis_idx,
                    false,
                    "row",
                );
                body_rows = body_rows.child(row_el);

                let row_key = &rcx.row_keys[data_idx];
                if let Some(expand_fn) = rcx.expand_render
                    && rcx.active_expanded.contains(row_key)
                {
                    let expand_cx = rcx
                        .cx
                        .with_scope(&format!("{}/expand/{row_key}", rcx.base_key));
                    let panel_content = expand_fn(&self.data[data_idx], data_idx, &expand_cx);
                    let mut panel = el()
                        .key(format!("{}/expand-panel/{row_key}", rcx.base_key))
                        .w_full()
                        .min_w(0.0)
                        .py(20.0)
                        .px(50.0)
                        .fill(rcx.theme.fill_color_blank)
                        .border_sides([0.0, 0.0, 1.0, 0.0], rcx.theme.border_color_lighter)
                        .border_layout()
                        .child(panel_content);
                    panel = rcx.parts.apply_part(TablePart::Cell, panel, rcx.theme);
                    body_rows = body_rows.child(panel);
                }
            }
        }
        let body_rows = rcx.parts.apply_part(TablePart::Body, body_rows, rcx.theme);

        if has_v_scroll {
            let sb_key = format!("{}/sb", rcx.base_key);
            let vp_key = format!("{}/v-vp", rcx.base_key);
            let handles = get_or_init_overlay_scrollbar_handles(rcx.cx.store(), rcx.scope, &sb_key);
            let sb_style = OverlayScrollBarStyle::table(rcx.theme);
            handles.configure(ScrollBarConfig {
                visibility: self.scrollbar_visibility,
                allow_v: true,
                allow_h: false,
                split_axes: false,
                gutter_h: false,
                insets: OverlayScrollBarInsets::ZERO,
                style: sb_style,
            });
            let h_sync = Rc::clone(&handles);
            let h_hov = Rc::clone(&handles);
            let mut vp = col()
                .key(vp_key.clone())
                .w_full()
                .min_w(0.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .chain_scroll_offset(move |pos: ScrollPos| h_sync.sync(pos))
                .child(body_rows);
            if self.height.is_some() {
                vp = vp.grow(1.0);
            } else if let Some(mh) = self.max_height {
                let overhead = if self.show_header {
                    rcx.metrics.header_h
                } else {
                    0.0
                } + if self.show_summary && !summary_values.is_empty() {
                    rcx.metrics.row_h
                } else {
                    0.0
                };
                vp = vp.max_h((mh - overhead).max(40.0));
            }

            let mut body_area = el()
                .key(format!("{}/body-area", rcx.base_key))
                .w_full()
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
                    rcx.base_key,
                    vp_key,
                    self.scrollbar_visibility,
                    sb_style,
                ));
            if self.height.is_some() {
                body_area = body_area.grow(1.0);
            }
            container = container.child(body_area);
        } else {
            container = container.child(body_rows);
        }

        if self.show_summary && !summary_values.is_empty() {
            container = container.child(self.build_summary_row(
                rcx,
                &all_col_indices,
                self.columns.len(),
                summary_values,
                false,
                has_v_scroll,
                "sum",
            ));
        }

        container
    }

    #[allow(clippy::too_many_arguments)]
    fn build_fixed_layout(
        &self,
        rcx: &TableRenderCtx<'_, T>,
        left_indices: &[usize],
        center_indices: &[usize],
        right_indices: &[usize],
        visible_indices: &[usize],
        summary_values: &[String],
        empty_text: &str,
        has_v_scroll: bool,
    ) -> El {
        let total_cols = self.columns.len();
        let left_w: f32 = left_indices
            .iter()
            .map(|&i| self.columns[i].layout_width())
            .sum();
        let right_w: f32 = right_indices
            .iter()
            .map(|&i| self.columns[i].layout_width())
            .sum();
        let center_w: f32 = center_indices
            .iter()
            .map(|&i| self.columns[i].layout_width())
            .sum();
        let has_summary = self.show_summary && !summary_values.is_empty();

        let sb_key = format!("{}/sb", rcx.base_key);
        let h_vp_key = format!("{}/h-vp", rcx.base_key);
        let hdr_h_vp_key = format!("{}/hdr-h-vp", rcx.base_key);
        let sum_h_vp_key = format!("{}/sum-h-vp", rcx.base_key);
        let v_vp_key = format!("{}/v-vp", rcx.base_key);
        let shadow_key = format!("{}/shadows", rcx.base_key);

        let handles = get_or_init_overlay_scrollbar_handles(rcx.cx.store(), rcx.scope, &sb_key);
        let shadows = rcx
            .cx
            .store()
            .get_or_insert_with(rcx.scope, &shadow_key, TableShadowLives::default);
        let sb_style = OverlayScrollBarStyle::table(rcx.theme);
        let top_ins = if has_v_scroll && self.show_header {
            rcx.metrics.header_h
        } else {
            0.0
        };
        let bot_ins = if has_v_scroll && has_summary {
            rcx.metrics.row_h
        } else {
            0.0
        };
        handles.configure(ScrollBarConfig {
            visibility: self.scrollbar_visibility,
            allow_v: has_v_scroll,
            allow_h: true,
            split_axes: true,
            gutter_h: false,
            insets: OverlayScrollBarInsets {
                top: top_ins,
                bottom: bot_ins,
                left: left_w,
                right: right_w,
            },
            style: sb_style,
        });

        let sh_color = if rcx.theme.dark {
            rgba(0, 0, 0, 0.45)
        } else {
            rgba(0, 0, 0, 0.14)
        };
        let clear = Color::TRANSPARENT;
        let left_shadow_el = (!left_indices.is_empty()).then(|| {
            el().key(format!("{}/fixed-shadow-l", rcx.base_key))
                .pin(Some(left_w), Some(0.0), None, Some(0.0))
                .w(FIXED_SHADOW_WIDTH)
                .linear_gradient(3.0 * FRAC_PI_2, [(0.0, clear), (1.0, sh_color)])
                .live_opacity(shadows.left.smooth_with(Anim::INSTANT))
                .inert()
                .a11y_hidden()
        });
        let right_shadow_el = (!right_indices.is_empty()).then(|| {
            el().key(format!("{}/fixed-shadow-r", rcx.base_key))
                .pin(None, Some(0.0), Some(right_w), Some(0.0))
                .w(FIXED_SHADOW_WIDTH)
                .linear_gradient(FRAC_PI_2, [(0.0, clear), (1.0, sh_color)])
                .live_opacity(shadows.right.smooth_with(Anim::INSTANT))
                .inert()
                .a11y_hidden()
        });

        if !has_v_scroll {
            // Single shared horizontal scroll viewport holds Center Header + Body + Summary in lockstep.
            let mut left_pane = col()
                .key(format!("{}/pane-left", rcx.base_key))
                .w(left_w)
                .shrink_by(0.0)
                .fill(rcx.theme.fill_color_blank);
            let mut center_inner = col()
                .key(format!("{}/pane-center-inner", rcx.base_key))
                .min_w(center_w)
                .w(center_w);
            let mut right_pane = col()
                .key(format!("{}/pane-right", rcx.base_key))
                .w(right_w)
                .shrink_by(0.0)
                .fill(rcx.theme.fill_color_blank);

            if self.show_header {
                if !left_indices.is_empty() {
                    left_pane = left_pane.child(self.build_header_row(
                        rcx,
                        left_indices,
                        total_cols,
                        true,
                        "hdr-l",
                    ));
                }
                center_inner = center_inner.child(self.build_header_row(
                    rcx,
                    center_indices,
                    total_cols,
                    true,
                    "hdr-c",
                ));
                if !right_indices.is_empty() {
                    right_pane = right_pane.child(self.build_header_row(
                        rcx,
                        right_indices,
                        total_cols,
                        true,
                        "hdr-r",
                    ));
                }
            }

            if visible_indices.is_empty() {
                if !left_indices.is_empty() {
                    left_pane = left_pane.child(
                        el().w_full()
                            .h(EMPTY_BLOCK_MIN_HEIGHT)
                            .border_sides([0.0, 0.0, 1.0, 0.0], rcx.theme.border_color_lighter)
                            .border_layout(),
                    );
                }
                center_inner = center_inner.child(build_empty_block(rcx, empty_text));
                if !right_indices.is_empty() {
                    right_pane = right_pane.child(
                        el().w_full()
                            .h(EMPTY_BLOCK_MIN_HEIGHT)
                            .border_sides([0.0, 0.0, 1.0, 0.0], rcx.theme.border_color_lighter)
                            .border_layout(),
                    );
                }
            } else {
                for (vis_idx, &data_idx) in visible_indices.iter().enumerate() {
                    if !left_indices.is_empty() {
                        left_pane = left_pane.child(self.build_data_row(
                            rcx,
                            left_indices,
                            total_cols,
                            data_idx,
                            vis_idx,
                            true,
                            "row-l",
                        ));
                    }
                    center_inner = center_inner.child(self.build_data_row(
                        rcx,
                        center_indices,
                        total_cols,
                        data_idx,
                        vis_idx,
                        true,
                        "row-c",
                    ));
                    if !right_indices.is_empty() {
                        right_pane = right_pane.child(self.build_data_row(
                            rcx,
                            right_indices,
                            total_cols,
                            data_idx,
                            vis_idx,
                            true,
                            "row-r",
                        ));
                    }
                }
            }

            if has_summary {
                if !left_indices.is_empty() {
                    left_pane = left_pane.child(self.build_summary_row(
                        rcx,
                        left_indices,
                        total_cols,
                        summary_values,
                        true,
                        false,
                        "sum-l",
                    ));
                }
                center_inner = center_inner.child(self.build_summary_row(
                    rcx,
                    center_indices,
                    total_cols,
                    summary_values,
                    true,
                    false,
                    "sum-c",
                ));
                if !right_indices.is_empty() {
                    right_pane = right_pane.child(self.build_summary_row(
                        rcx,
                        right_indices,
                        total_cols,
                        summary_values,
                        true,
                        false,
                        "sum-r",
                    ));
                }
            }

            let h_sync = Rc::clone(&handles);
            let h_hov = Rc::clone(&handles);
            let sh_sync = shadows.clone();
            let center_vp = el()
                .key(h_vp_key.clone())
                .grow(1.0)
                .min_w(0.0)
                .scroll_x()
                .chain_scroll_offset(move |pos: ScrollPos| {
                    h_sync.sync_h(pos);
                    update_fixed_shadows(&sh_sync, pos);
                })
                .child(center_inner);

            let mut panes_row = row().w_full().min_w(0.0);
            if !left_indices.is_empty() {
                panes_row = panes_row.child(left_pane);
            }
            panes_row = panes_row.child(center_vp);
            if !right_indices.is_empty() {
                panes_row = panes_row.child(right_pane);
            }

            let mut wrap = el()
                .key(format!("{}/fixed-wrap", rcx.base_key))
                .w_full()
                .min_w(0.0)
                .clip_x()
                .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                    tx.live_only();
                    h_hov.set_area_hovered(inside);
                })
                .child(panes_row);
            if let Some(ls) = left_shadow_el {
                wrap = wrap.child(ls);
            }
            if let Some(rs) = right_shadow_el {
                wrap = wrap.child(rs);
            }
            wrap.child(build_overlay_scrollbar_track(
                handles,
                0,
                rcx.base_key,
                h_vp_key,
                self.scrollbar_visibility,
                sb_style,
            ))
        } else {
            // Sticky header + vertically scrolling body + sticky summary with synchronized X scroll.
            let mut root = col().key(format!("{}/fixed-v-wrap", rcx.base_key)).w_full().min_w(0.0);
            if self.height.is_some() {
                root = root.grow(1.0).min_h(0.0);
            } else if let Some(mh) = self.max_height {
                root = root.max_h(mh).min_h(0.0);
            }

            if self.show_header {
                let mut hdr_row = row()
                    .w_full()
                    .min_w(0.0)
                    .shrink_by(0.0)
                    .fill(rcx.theme.components.table_header_bg_color);
                if !left_indices.is_empty() {
                    hdr_row = hdr_row.child(
                        el().w(left_w)
                            .shrink_by(0.0)
                            .child(self.build_header_row(rcx, left_indices, total_cols, true, "hdr-l")),
                    );
                }
                let center_hdr = el()
                    .key(hdr_h_vp_key.clone())
                    .grow(1.0)
                    .min_w(0.0)
                    .scroll_x()
                    .child(
                        el().w(center_w).child(self.build_header_row(
                            rcx,
                            center_indices,
                            total_cols,
                            true,
                            "hdr-c",
                        )),
                    );
                hdr_row = hdr_row.child(center_hdr);
                if !right_indices.is_empty() {
                    hdr_row = hdr_row.child(
                        el().w(right_w)
                            .shrink_by(0.0)
                            .child(self.build_header_row(rcx, right_indices, total_cols, true, "hdr-r")),
                    );
                }
                root = root.child(hdr_row);
            }

            let mut left_body = col().w(left_w).shrink_by(0.0).fill(rcx.theme.fill_color_blank);
            let mut center_body = col().w(center_w);
            let mut right_body = col().w(right_w).shrink_by(0.0).fill(rcx.theme.fill_color_blank);

            if visible_indices.is_empty() {
                center_body = center_body.child(build_empty_block(rcx, empty_text));
            } else {
                for (vis_idx, &data_idx) in visible_indices.iter().enumerate() {
                    if !left_indices.is_empty() {
                        left_body = left_body.child(self.build_data_row(
                            rcx,
                            left_indices,
                            total_cols,
                            data_idx,
                            vis_idx,
                            true,
                            "row-l",
                        ));
                    }
                    center_body = center_body.child(self.build_data_row(
                        rcx,
                        center_indices,
                        total_cols,
                        data_idx,
                        vis_idx,
                        true,
                        "row-c",
                    ));
                    if !right_indices.is_empty() {
                        right_body = right_body.child(self.build_data_row(
                            rcx,
                            right_indices,
                            total_cols,
                            data_idx,
                            vis_idx,
                            true,
                            "row-r",
                        ));
                    }
                }
            }

            let h_sync = Rc::clone(&handles);
            let sh_sync = shadows.clone();
            let hdr_sync_key = hdr_h_vp_key;
            let sum_sync_key = sum_h_vp_key.clone();
            let sync_hdr = self.show_header;
            let center_body_vp = el()
                .key(h_vp_key.clone())
                .grow(1.0)
                .min_w(0.0)
                .scroll_x()
                .chain_scroll_offset(move |pos: ScrollPos| {
                    h_sync.sync_h(pos);
                    update_fixed_shadows(&sh_sync, pos);
                })
                .chain_scroll_offset_handler(move |_, pos: ScrollPos, tx: &mut Tx| {
                    tx.live_only();
                    if sync_hdr {
                        tx.scroll_bar_to(&hdr_sync_key, pos.offset[0], 0.0);
                    }
                    if has_summary {
                        tx.scroll_bar_to(&sum_sync_key, pos.offset[0], 0.0);
                    }
                })
                .child(center_body);

            let mut body_row = row().w_full().min_w(0.0);
            if !left_indices.is_empty() {
                body_row = body_row.child(left_body);
            }
            body_row = body_row.child(center_body_vp);
            if !right_indices.is_empty() {
                body_row = body_row.child(right_body);
            }

            let v_sync = Rc::clone(&handles);
            let mut v_vp = col()
                .key(v_vp_key.clone())
                .w_full()
                .min_w(0.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .chain_scroll_offset(move |pos: ScrollPos| v_sync.sync_v(pos))
                .child(body_row);
            if self.height.is_some() {
                v_vp = v_vp.grow(1.0);
            } else if let Some(mh) = self.max_height {
                let overhead = top_ins + bot_ins;
                v_vp = v_vp.max_h((mh - overhead).max(40.0));
            }
            root = root.child(v_vp);

            if has_summary {
                let mut sum_row = row()
                    .w_full()
                    .min_w(0.0)
                    .shrink_by(0.0)
                    .fill(rcx.theme.fill_color_light);
                if !left_indices.is_empty() {
                    sum_row = sum_row.child(
                        el().w(left_w).shrink_by(0.0).child(self.build_summary_row(
                            rcx,
                            left_indices,
                            total_cols,
                            summary_values,
                            true,
                            true,
                            "sum-l",
                        )),
                    );
                }
                sum_row = sum_row.child(
                    el().key(sum_h_vp_key)
                        .grow(1.0)
                        .min_w(0.0)
                        .scroll_x()
                        .child(el().w(center_w).child(self.build_summary_row(
                            rcx,
                            center_indices,
                            total_cols,
                            summary_values,
                            true,
                            true,
                            "sum-c",
                        ))),
                );
                if !right_indices.is_empty() {
                    sum_row = sum_row.child(
                        el().w(right_w).shrink_by(0.0).child(self.build_summary_row(
                            rcx,
                            right_indices,
                            total_cols,
                            summary_values,
                            true,
                            true,
                            "sum-r",
                        )),
                    );
                }
                root = root.child(sum_row);
            }

            if let Some(ls) = left_shadow_el {
                root = root.child(ls);
            }
            if let Some(rs) = right_shadow_el {
                root = root.child(rs);
            }

            let h_hov = Rc::clone(&handles);
            root = root
                .clip_x()
                .clip_y()
                .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                    tx.live_only();
                    h_hov.set_area_hovered(inside);
                })
                .child(build_overlay_scrollbar_track(
                    Rc::clone(&handles),
                    1,
                    rcx.base_key,
                    v_vp_key,
                    self.scrollbar_visibility,
                    sb_style,
                ))
                .child(build_overlay_scrollbar_track(
                    handles,
                    0,
                    rcx.base_key,
                    h_vp_key,
                    self.scrollbar_visibility,
                    sb_style,
                ));
            root
        }
    }

    fn build_header_row(
        &self,
        rcx: &TableRenderCtx<'_, T>,
        col_indices: &[usize],
        total_cols: usize,
        fixed_h: bool,
        tag: &str,
    ) -> El {
        let theme = rcx.theme;
        let m = rcx.metrics;
        let header_bg = theme.components.table_header_bg_color;
        let header_fg = theme.text_color_secondary;
        let border_c = theme.border_color_lighter;

        let mut hdr = row()
            .key(format!("{}/{tag}", rcx.base_key))
            .role("row")
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .fill(header_bg);
        if fixed_h {
            hdr = hdr.h(m.header_h);
        } else {
            hdr = hdr.min_h(m.header_h);
        }

        for &col_idx in col_indices {
            let col_def = &self.columns[col_idx];
            let is_last_col = col_idx + 1 == total_cols;
            let show_r = rcx.border && !is_last_col;
            let sides = [0.0, if show_r { 1.0 } else { 0.0 }, 1.0, 0.0];

            let mut cell = row()
                .key(format!("{}/{tag}/{}", rcx.base_key, col_def.key))
                .role("columnheader")
                .center_y()
                .px(m.cell_px)
                .py(m.cell_py)
                .fill(header_bg)
                .border_sides(sides, border_c)
                .border_layout();
            if fixed_h {
                cell = cell.h(m.header_h);
            } else {
                cell = cell.min_h(m.header_h);
            }
            cell = apply_col_sizing(cell, col_def, fixed_h);
            cell = apply_align(cell, col_def.effective_header_align());

            match col_def.kind {
                TableColumnKind::Selection => {
                    let cb_state =
                        CheckIndicatorState::from_flags(rcx.all_selected, rcx.some_selected);
                    let disabled = rcx.selectable_visible_keys.is_empty();
                    let cb = CheckIndicator::new(cb_state)
                        .compact(m.check_compact)
                        .disabled(disabled)
                        .hover(CheckIndicatorHover::Direct)
                        .mark_key_prefix(format!("{}/select-all-mark", rcx.base_key))
                        .build(rcx.cx);
                    let mut trig = el()
                        .key(format!("{}/select-all", rcx.base_key))
                        .role("checkbox")
                        .label(rcx.cx.locale().table.select_all_label.clone())
                        .checked(rcx.all_selected)
                        .w_fit()
                        .center()
                        .focusable(!disabled)
                        .keyboard_focus_only()
                        .focus_ring(2.0, 1.0, theme.primary.base)
                        .child(cb);
                    if disabled {
                        trig = trig.aria_disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        let store = rcx.cx.store().clone();
                        let scope = rcx.scope.to_owned();
                        let base_key = rcx.base_key.to_owned();
                        let visible_sel = rcx.selectable_visible_keys.to_vec();
                        let cur_selected = rcx.active_selected.to_vec();
                        let all_sel = rcx.all_selected;
                        let controlled = rcx.selection_controlled;
                        let cb_fn = rcx.on_selection_change.cloned();
                        trig = trig
                            .cursor(Cursor::Pointer)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                let mut next = cur_selected.clone();
                                if all_sel {
                                    next.retain(|k| !visible_sel.contains(k));
                                } else {
                                    for k in &visible_sel {
                                        if !next.contains(k) {
                                            next.push(k.clone());
                                        }
                                    }
                                }
                                if !controlled {
                                    store.update(
                                        &scope,
                                        &base_key,
                                        TableInternalState::default,
                                        |st| st.selected_keys = next.clone(),
                                    );
                                }
                                if let Some(f) = &cb_fn {
                                    f(s, next, tx);
                                }
                            }));
                    }
                    cell = cell.child(trig);
                }
                TableColumnKind::Expand => {}
                TableColumnKind::Index | TableColumnKind::Data => {
                    let is_sorted = rcx.active_sort_col == Some(col_def.key.as_str())
                        && rcx.active_sort_order != TableSortOrder::None;
                    let label_color = if is_sorted {
                        theme.primary.base
                    } else {
                        header_fg
                    };

                    let label_node = if let Some(h_render) = &col_def.header_render {
                        let h_cx = rcx
                            .cx
                            .with_scope(&format!("{}/hdr-cell/{}", rcx.base_key, col_def.key));
                        h_render(&col_def.label, &h_cx)
                    } else {
                        let label_style = TextStyle::new(m.font_size, 600.0).lh(m.line_height);
                        text(col_def.label.clone())
                            .font(label_style)
                            .color(label_color)
                            .truncate()
                    };

                    if col_def.sortable {
                        let cur_order = if rcx.active_sort_col == Some(col_def.key.as_str()) {
                            rcx.active_sort_order
                        } else {
                            TableSortOrder::None
                        };
                        let up_c = if cur_order == TableSortOrder::Ascending {
                            theme.primary.base
                        } else {
                            theme.text_color_placeholder
                        };
                        let down_c = if cur_order == TableSortOrder::Descending {
                            theme.primary.base
                        } else {
                            theme.text_color_placeholder
                        };
                        let carets = col()
                            .w(14.0)
                            .shrink_by(0.0)
                            .center()
                            .child(ElIcon::new(&CARET_TOP).size(9.0).color(up_c).build(rcx.cx))
                            .child(ElIcon::new(&CARET_BOTTOM).size(9.0).color(down_c).build(rcx.cx));

                        let store = rcx.cx.store().clone();
                        let scope = rcx.scope.to_owned();
                        let base_key = rcx.base_key.to_owned();
                        let col_key = col_def.key.clone();
                        let controlled = rcx.sort_controlled;
                        let cb_fn = rcx.on_sort_change.cloned();

                        let sort_btn = row()
                            .key(format!("{}/sort/{}", rcx.base_key, col_def.key))
                            .role("button")
                            .label(rcx.cx.locale().table.format_sort_label(&col_def.label))
                            .w_fit()
                            .min_w(0.0)
                            .gap(2.0)
                            .center_y()
                            .cursor(Cursor::Pointer)
                            .focusable(true)
                            .keyboard_focus_only()
                            .focus_ring(2.0, -1.0, theme.primary.base)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                let next_order = cur_order.next();
                                if !controlled {
                                    store.update(
                                        &scope,
                                        &base_key,
                                        TableInternalState::default,
                                        |st| {
                                            if next_order == TableSortOrder::None {
                                                st.sort_col = None;
                                                st.sort_order = TableSortOrder::None;
                                            } else {
                                                st.sort_col = Some(col_key.clone());
                                                st.sort_order = next_order;
                                            }
                                        },
                                    );
                                }
                                if let Some(f) = &cb_fn {
                                    f(s, &col_key, next_order, tx);
                                }
                            }))
                            .child(label_node)
                            .child(carets);
                        cell = cell.child(sort_btn);
                    } else {
                        cell = cell.child(label_node);
                    }

                    if !col_def.filters.is_empty() {
                        cell = cell.child(self.build_filter_control(rcx, col_def));
                    }
                }
            }

            cell = rcx.parts.apply_part(TablePart::HeaderCell, cell, theme);
            hdr = hdr.child(cell);
        }

        rcx.parts.apply_part(TablePart::Header, hdr, theme)
    }

    fn build_filter_control(&self, rcx: &TableRenderCtx<'_, T>, col_def: &TableColumn<T>) -> El {
        let theme = rcx.theme;
        let col_key = col_def.key.clone();
        let is_open = rcx.open_filter_col == Some(col_def.key.as_str());
        let active_vals = rcx
            .filters
            .get(&col_def.key)
            .cloned()
            .unwrap_or_default();
        let has_active = !active_vals.is_empty();
        let icon_color = if is_open || has_active {
            theme.primary.base
        } else {
            theme.text_color_placeholder
        };

        let trig_key = format!("{}/filter-btn/{}", rcx.base_key, col_def.key);
        let pop_key = format!("{}/filter-pop/{}", rcx.base_key, col_def.key);
        let scrim_key = format!("{}/filter-scrim/{}", rcx.base_key, col_def.key);

        let store = rcx.cx.store().clone();
        let scope = rcx.scope.to_owned();
        let base_key = rcx.base_key.to_owned();
        let ck_toggle = col_key.clone();
        let av_init = active_vals.clone();

        let trig = el()
            .key(trig_key.clone())
            .role("button")
            .label(rcx.cx.locale().table.format_filter_label(&col_def.label))
            .expanded(is_open)
            .w_fit()
            .padding(2.0)
            .ml(2.0)
            .radius(theme.border_radius_small)
            .center()
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(2.0, -1.0, theme.primary.base)
            .hover_fill(theme.fill_color_light)
            .on_press(TxHandler::from_erased(move |_, _| {
                store.update(&scope, &base_key, TableInternalState::default, |st| {
                    if st.open_filter_col.as_deref() == Some(ck_toggle.as_str()) {
                        st.open_filter_col = None;
                        st.draft_filter_values.clear();
                    } else {
                        st.open_filter_col = Some(ck_toggle.clone());
                        st.draft_filter_values = av_init.clone();
                    }
                });
            }))
            .child(ElIcon::new(&FILTER).size(12.0).color(icon_color).build(rcx.cx));

        if is_open {
            let store_close = rcx.cx.store().clone();
            let scope_close = rcx.scope.to_owned();
            let base_close = rcx.base_key.to_owned();
            let close_h = TxHandler::from_erased(move |_, _| {
                store_close.update(&scope_close, &base_close, TableInternalState::default, |st| {
                    st.open_filter_col = None;
                    st.draft_filter_values.clear();
                });
            });

            PopupDismiss::new(scrim_key, close_h.clone())
                .protect_popup(&pop_key)
                .protect_trigger(&trig_key)
                .push(rcx.cx);

            let mut list = col().w_full().py(4.0).gap(1.0);
            if !col_def.filter_multiple {
                let all_lbl = rcx.cx.locale().table.clear_filter.clone();
                let store_a = rcx.cx.store().clone();
                let scope_a = rcx.scope.to_owned();
                let base_a = rcx.base_key.to_owned();
                let ck_a = col_key.clone();
                let cb_a = rcx.on_filter_change.cloned();
                let is_all = active_vals.is_empty();
                list = list.child(
                    el().key(format!("{pop_key}/all"))
                        .role("option")
                        .w_full()
                        .px(12.0)
                        .py(6.0)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .hover_fill(theme.fill_color_light)
                        .preserve_focus_on_press(true)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            store_a.update(&scope_a, &base_a, TableInternalState::default, |st| {
                                st.filters.remove(&ck_a);
                                st.open_filter_col = None;
                                st.draft_filter_values.clear();
                            });
                            if let Some(f) = &cb_a {
                                f(s, &ck_a, Vec::new(), tx);
                            }
                        }))
                        .child(text(all_lbl).font(theme.font_sm()).color(if is_all {
                            theme.primary.base
                        } else {
                            theme.text_color_regular
                        })),
                );
            }

            for opt in &col_def.filters {
                let opt_val = opt.value.clone();
                let checked = if col_def.filter_multiple {
                    rcx.draft_filter_values.contains(&opt_val)
                } else {
                    active_vals.contains(&opt_val)
                };
                let store_o = rcx.cx.store().clone();
                let scope_o = rcx.scope.to_owned();
                let base_o = rcx.base_key.to_owned();
                let ck_o = col_key.clone();
                let cb_o = rcx.on_filter_change.cloned();
                let multi = col_def.filter_multiple;

                let mut opt_row = row()
                    .key(format!("{pop_key}/opt/{opt_val}"))
                    .role("option")
                    .w_full()
                    .px(12.0)
                    .py(6.0)
                    .gap(8.0)
                    .center_y()
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .hover_fill(theme.fill_color_light)
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        if multi {
                            store_o.update(&scope_o, &base_o, TableInternalState::default, |st| {
                                if let Some(pos) =
                                    st.draft_filter_values.iter().position(|v| v == &opt_val)
                                {
                                    st.draft_filter_values.remove(pos);
                                } else {
                                    st.draft_filter_values.push(opt_val.clone());
                                }
                            });
                        } else {
                            let next = vec![opt_val.clone()];
                            store_o.update(&scope_o, &base_o, TableInternalState::default, |st| {
                                st.filters.insert(ck_o.clone(), next.clone());
                                st.open_filter_col = None;
                                st.draft_filter_values.clear();
                            });
                            if let Some(f) = &cb_o {
                                f(s, &ck_o, next, tx);
                            }
                        }
                    }));

                if multi {
                    opt_row = opt_row.child(
                        CheckIndicator::new(CheckIndicatorState::from_flags(checked, false))
                            .compact(true)
                            .hover(CheckIndicatorHover::Group)
                            .build(rcx.cx),
                    );
                }
                opt_row = opt_row.child(
                    text(opt.text.clone())
                        .font(theme.font_sm())
                        .color(if checked && !multi {
                            theme.primary.base
                        } else {
                            theme.text_color_regular
                        })
                        .truncate(),
                );
                list = list.child(opt_row);
            }

            let mut pop = PopperFrame::new(&pop_key, &trig_key)
                .role("dialog")
                .placement(col_def.filter_placement)
                .gap(4.0)
                .width_mode(PopupWidthMode::Fixed(164.0))
                .min_width(120.0)
                .padding(0.0)
                .child_gap(0.0)
                .swallow_press(true)
                .on_close(close_h)
                .child(list);

            if col_def.filter_multiple {
                let store_ok = rcx.cx.store().clone();
                let scope_ok = rcx.scope.to_owned();
                let base_ok = rcx.base_key.to_owned();
                let ck_ok = col_key.clone();
                let draft_ok = rcx.draft_filter_values.to_vec();
                let cb_ok = rcx.on_filter_change.cloned();

                let store_rst = rcx.cx.store().clone();
                let scope_rst = rcx.scope.to_owned();
                let base_rst = rcx.base_key.to_owned();
                let ck_rst = col_key;
                let cb_rst = rcx.on_filter_change.cloned();

                let footer = row()
                    .w_full()
                    .px(12.0)
                    .py(6.0)
                    .gap(12.0)
                    .center_y()
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                    .border_layout()
                    .child(
                        Button::new(rcx.cx.locale().table.confirm_filter.clone())
                            .key(format!("{pop_key}/confirm"))
                            .button_type(ButtonType::Primary)
                            .link(true)
                            .size(ComponentSize::Small)
                            .on_press_handler(TxHandler::from_erased(move |s, tx| {
                                let committed = draft_ok.clone();
                                store_ok.update(
                                    &scope_ok,
                                    &base_ok,
                                    TableInternalState::default,
                                    |st| {
                                        if committed.is_empty() {
                                            st.filters.remove(&ck_ok);
                                        } else {
                                            st.filters.insert(ck_ok.clone(), committed.clone());
                                        }
                                        st.open_filter_col = None;
                                        st.draft_filter_values.clear();
                                    },
                                );
                                if let Some(f) = &cb_ok {
                                    f(s, &ck_ok, committed, tx);
                                }
                            }))
                            .build(rcx.cx),
                    )
                    .child(
                        Button::new(rcx.cx.locale().table.reset_filter.clone())
                            .key(format!("{pop_key}/reset"))
                            .link(true)
                            .size(ComponentSize::Small)
                            .on_press_handler(TxHandler::from_erased(move |s, tx| {
                                store_rst.update(
                                    &scope_rst,
                                    &base_rst,
                                    TableInternalState::default,
                                    |st| {
                                        st.filters.remove(&ck_rst);
                                        st.open_filter_col = None;
                                        st.draft_filter_values.clear();
                                    },
                                );
                                if let Some(f) = &cb_rst {
                                    f(s, &ck_rst, Vec::new(), tx);
                                }
                            }))
                            .build(rcx.cx),
                    );
                pop = pop.child(footer);
            }

            pop.push(rcx.cx);
        }

        trig
    }

    #[allow(clippy::too_many_arguments)]
    fn build_data_row(
        &self,
        rcx: &TableRenderCtx<'_, T>,
        col_indices: &[usize],
        total_cols: usize,
        data_idx: usize,
        vis_idx: usize,
        fixed_h: bool,
        tag: &str,
    ) -> El {
        let theme = rcx.theme;
        let m = rcx.metrics;
        let row_data = &self.data[data_idx];
        let row_key = &rcx.row_keys[data_idx];
        let is_current =
            rcx.highlight_current_row && rcx.active_current == Some(row_key.as_str());
        let custom_bg = rcx.row_bg.and_then(|f| f(row_data, data_idx));
        let base_bg = if is_current {
            theme.primary.light_9
        } else if let Some(bg) = custom_bg {
            bg
        } else if rcx.stripe && vis_idx % 2 == 1 {
            theme.fill_color_lighter
        } else {
            theme.fill_color_blank
        };
        let hover_bg = theme.components.table_row_hover_bg_color;
        let border_c = theme.border_color_lighter;

        let mut row_el = row()
            .key(format!("{}/{tag}/{row_key}", rcx.base_key))
            .role("row")
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .fill(base_bg)
            .hover_fill(hover_bg);
        if fixed_h {
            row_el = row_el.h(m.row_h);
        } else {
            row_el = row_el.min_h(m.row_h);
        }

        if rcx.highlight_current_row || rcx.on_row_click.is_some() {
            let store = rcx.cx.store().clone();
            let scope = rcx.scope.to_owned();
            let base_key = rcx.base_key.to_owned();
            let rk = row_key.clone();
            let hl = rcx.highlight_current_row;
            let cur_ctrl = rcx.current_controlled;
            let cb_cur = rcx.on_current_change.cloned();
            let cb_click = rcx.on_row_click.cloned();
            row_el = row_el
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    if hl && !cur_ctrl {
                        store.update(&scope, &base_key, TableInternalState::default, |st| {
                            st.current_row_key = Some(rk.clone());
                        });
                    }
                    if let Some(f) = &cb_cur {
                        f(s.reborrow(), Some(rk.clone()), tx);
                    }
                    if let Some(f) = &cb_click {
                        f(s, rk.clone(), data_idx, tx);
                    }
                }));
        }

        for &col_idx in col_indices {
            let col_def = &self.columns[col_idx];
            let is_last_col = col_idx + 1 == total_cols;
            let show_r = rcx.border && !is_last_col;
            let sides = [0.0, if show_r { 1.0 } else { 0.0 }, 1.0, 0.0];

            let mut cell = row()
                .key(format!("{}/{tag}/{row_key}/{}", rcx.base_key, col_def.key))
                .role("cell")
                .center_y()
                .px(m.cell_px)
                .py(m.cell_py)
                .border_sides(sides, border_c)
                .border_layout();
            if fixed_h {
                cell = cell.h(m.row_h);
            } else {
                cell = cell.min_h(m.row_h);
            }
            cell = apply_col_sizing(cell, col_def, fixed_h);
            cell = apply_align(cell, col_def.align);

            match col_def.kind {
                TableColumnKind::Selection => {
                    let is_sel = rcx.active_selected.contains(row_key);
                    let enabled = rcx.row_selectable_flags[data_idx];
                    let cb = CheckIndicator::new(CheckIndicatorState::from_flags(is_sel, false))
                        .compact(m.check_compact)
                        .disabled(!enabled)
                        .hover(CheckIndicatorHover::Direct)
                        .mark_key_prefix(format!("{}/sel/{row_key}-mark", rcx.base_key))
                        .build(rcx.cx);
                    let mut trig = el()
                        .key(format!("{}/sel/{row_key}", rcx.base_key))
                        .role("checkbox")
                        .label(rcx.cx.locale().table.select_row_label.clone())
                        .checked(is_sel)
                        .w_fit()
                        .center()
                        .focusable(enabled)
                        .keyboard_focus_only()
                        .focus_ring(2.0, 1.0, theme.primary.base)
                        .child(cb);
                    if !enabled {
                        trig = trig.aria_disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        let store = rcx.cx.store().clone();
                        let scope = rcx.scope.to_owned();
                        let base_key = rcx.base_key.to_owned();
                        let rk = row_key.clone();
                        let cur_sel = rcx.active_selected.to_vec();
                        let controlled = rcx.selection_controlled;
                        let cb_fn = rcx.on_selection_change.cloned();
                        trig = trig
                            .cursor(Cursor::Pointer)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                let mut next = cur_sel.clone();
                                if let Some(pos) = next.iter().position(|k| k == &rk) {
                                    next.remove(pos);
                                } else {
                                    next.push(rk.clone());
                                }
                                if !controlled {
                                    store.update(
                                        &scope,
                                        &base_key,
                                        TableInternalState::default,
                                        |st| st.selected_keys = next.clone(),
                                    );
                                }
                                if let Some(f) = &cb_fn {
                                    f(s, next, tx);
                                }
                            }));
                    }
                    cell = cell.child(trig);
                }
                TableColumnKind::Expand => {
                    let can_expand = rcx
                        .row_expandable
                        .is_none_or(|f| f(row_data, data_idx));
                    let is_expanded = rcx.active_expanded.contains(row_key);
                    let arrow_fg = if can_expand {
                        theme.text_color_regular
                    } else {
                        theme.text_color_disabled
                    };
                    let lbl = if is_expanded {
                        rcx.cx.locale().table.collapse_row_label.clone()
                    } else {
                        rcx.cx.locale().table.expand_row_label.clone()
                    };
                    let mut btn = el()
                        .key(format!("{}/expand-btn/{row_key}", rcx.base_key))
                        .role("button")
                        .label(lbl)
                        .expanded(is_expanded)
                        .w(23.0)
                        .h(23.0)
                        .radius(theme.border_radius_small)
                        .center()
                        .focusable(can_expand)
                        .keyboard_focus_only()
                        .focus_ring(2.0, -1.0, theme.primary.base)
                        .child(
                            ElIcon::new(&ARROW_RIGHT)
                                .size(12.0)
                                .color(arrow_fg)
                                .rotate(if is_expanded { 90.0 } else { 0.0 })
                                .build(rcx.cx),
                        );
                    if !can_expand {
                        btn = btn.aria_disabled(true).cursor(Cursor::NotAllowed);
                    } else {
                        let store = rcx.cx.store().clone();
                        let scope = rcx.scope.to_owned();
                        let base_key = rcx.base_key.to_owned();
                        let rk = row_key.clone();
                        let controlled = rcx.expand_controlled;
                        let cb_fn = rcx.on_expand_change.cloned();
                        btn = btn
                            .cursor(Cursor::Pointer)
                            .hover_fill(theme.fill_color_light)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                let next_expanded = !is_expanded;
                                if !controlled {
                                    store.update(
                                        &scope,
                                        &base_key,
                                        TableInternalState::default,
                                        |st| {
                                            if next_expanded {
                                                if !st.expanded_keys.contains(&rk) {
                                                    st.expanded_keys.push(rk.clone());
                                                }
                                            } else {
                                                st.expanded_keys.retain(|k| k != &rk);
                                            }
                                        },
                                    );
                                }
                                if let Some(f) = &cb_fn {
                                    f(s, rk.clone(), next_expanded, tx);
                                }
                            }));
                    }
                    cell = cell.child(btn);
                }
                TableColumnKind::Index => {
                    let lbl = col_def
                        .index_method
                        .as_ref()
                        .map_or_else(|| (vis_idx + 1).to_string(), |f| f(vis_idx));
                    cell = cell.child(
                        text(lbl)
                            .font(theme.font_tabular(m.font_size).lh(m.line_height))
                            .color(theme.text_color_regular),
                    );
                }
                TableColumnKind::Data => {
                    if let Some(render_fn) = &col_def.render {
                        let cell_cx = rcx.cx.with_scope(&format!(
                            "{}/cell/{row_key}/{}",
                            rcx.base_key, col_def.key
                        ));
                        cell = cell.child(render_fn(row_data, data_idx, &cell_cx));
                    } else {
                        let txt = col_def.extract_text(row_data, data_idx);
                        let style = if col_def.tabular || col_def.align == TableColumnAlign::Right {
                            theme.font_tabular(m.font_size).lh(m.line_height)
                        } else {
                            theme
                                .size_font(if m.check_compact {
                                    ComponentSize::Small
                                } else {
                                    ComponentSize::Default
                                })
                                .lh(m.line_height)
                        };
                        let mut t = text(txt.clone()).font(style).color(theme.text_color_regular);
                        if col_def.show_overflow_tooltip {
                            t = t.truncate().shrink_by(0.0).clip_x();
                            cell = cell.help(txt);
                        } else {
                            t = t.wrap();
                        }
                        cell = cell.child(t);
                    }
                }
            }

            cell = rcx.parts.apply_part(TablePart::Cell, cell, theme);
            row_el = row_el.child(cell);
        }

        rcx.parts.apply_part(TablePart::Row, row_el, theme)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_summary_row(
        &self,
        rcx: &TableRenderCtx<'_, T>,
        col_indices: &[usize],
        total_cols: usize,
        summary_values: &[String],
        fixed_h: bool,
        top_border: bool,
        tag: &str,
    ) -> El {
        let theme = rcx.theme;
        let m = rcx.metrics;
        let border_c = theme.border_color_lighter;

        let mut sum_row = row()
            .key(format!("{}/{tag}", rcx.base_key))
            .role("row")
            .w_full()
            .min_w(0.0)
            .shrink_by(0.0)
            .fill(theme.fill_color_light);
        if fixed_h {
            sum_row = sum_row.h(m.row_h);
        } else {
            sum_row = sum_row.min_h(m.row_h);
        }

        for &col_idx in col_indices {
            let col_def = &self.columns[col_idx];
            let is_last_col = col_idx + 1 == total_cols;
            let show_r = rcx.border && !is_last_col;
            let sides = [
                if top_border { 1.0 } else { 0.0 },
                if show_r { 1.0 } else { 0.0 },
                if top_border { 0.0 } else { 1.0 },
                0.0,
            ];
            let val = summary_values.get(col_idx).map(String::as_str).unwrap_or("");
            let is_num = col_idx > 0
                && (col_def.tabular
                    || col_def.numeric.is_some()
                    || col_def.align == TableColumnAlign::Right
                    || parse_numeric_str(val).is_some());
            let style = if is_num {
                theme.font_tabular(m.font_size).lh(m.line_height)
            } else {
                theme
                    .size_font(if m.check_compact {
                        ComponentSize::Small
                    } else {
                        ComponentSize::Default
                    })
                    .lh(m.line_height)
            };

            let mut cell = row()
                .key(format!("{}/{tag}/{}", rcx.base_key, col_def.key))
                .role("cell")
                .center_y()
                .px(m.cell_px)
                .py(m.cell_py)
                .border_sides(sides, border_c)
                .border_layout()
                .child(text(val.to_owned()).font(style).color(theme.text_color_regular));
            if fixed_h {
                cell = cell.h(m.row_h);
            } else {
                cell = cell.min_h(m.row_h);
            }
            cell = apply_col_sizing(cell, col_def, fixed_h);
            cell = apply_align(cell, col_def.align);
            sum_row = sum_row.child(cell);
        }

        rcx.parts.apply_part(TablePart::Summary, sum_row, theme)
    }
}

struct TableRenderCtx<'a, T: 'static> {
    base_key: &'a str,
    scope: &'a str,
    cx: &'a UiCtx,
    theme: &'a ElTheme,
    metrics: TableMetrics,
    border: bool,
    stripe: bool,
    highlight_current_row: bool,
    active_sort_col: Option<&'a str>,
    active_sort_order: TableSortOrder,
    active_selected: &'a [String],
    active_expanded: &'a [String],
    active_current: Option<&'a str>,
    all_selected: bool,
    some_selected: bool,
    selectable_visible_keys: &'a [String],
    row_keys: &'a [String],
    row_selectable_flags: &'a [bool],
    filters: &'a BTreeMap<String, Vec<String>>,
    open_filter_col: Option<&'a str>,
    draft_filter_values: &'a [String],
    selection_controlled: bool,
    sort_controlled: bool,
    expand_controlled: bool,
    current_controlled: bool,
    row_expandable: Option<&'a TableRowExpandableFn<T>>,
    expand_render: Option<&'a TableExpandRenderFn<T>>,
    row_bg: Option<&'a TableRowBgFn<T>>,
    on_sort_change: Option<&'a SortChangeFn>,
    on_selection_change: Option<&'a SelectionChangeFn>,
    on_current_change: Option<&'a CurrentChangeFn>,
    on_expand_change: Option<&'a ExpandChangeFn>,
    on_row_click: Option<&'a RowClickFn>,
    on_filter_change: Option<&'a FilterChangeFn>,
    parts: &'a PartModifiers<TablePart>,
}

fn apply_col_sizing<T: 'static>(cell: El, col_def: &TableColumn<T>, fixed_layout: bool) -> El {
    if let Some(w) = col_def.width {
        cell.w(w).shrink_by(0.0)
    } else if fixed_layout {
        cell.w(col_def.min_width).shrink_by(0.0)
    } else {
        cell.grow(1.0).min_w(col_def.min_width)
    }
}

fn apply_align(cell: El, align: TableColumnAlign) -> El {
    match align {
        TableColumnAlign::Left => cell,
        TableColumnAlign::Center => cell.justify_center(),
        TableColumnAlign::Right => cell.justify_end(),
    }
}

fn build_empty_block<T: 'static>(rcx: &TableRenderCtx<'_, T>, empty_text: &str) -> El {
    let theme = rcx.theme;
    let empty_el = el()
        .key(format!("{}/empty", rcx.base_key))
        .w_full()
        .min_h(EMPTY_BLOCK_MIN_HEIGHT)
        .center()
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .border_layout()
        .child(
            text(empty_text.to_owned())
                .font(theme.font_base())
                .color(theme.text_color_secondary),
        );
    rcx.parts.apply_part(TablePart::Empty, empty_el, theme)
}

fn update_fixed_shadows(shadows: &TableShadowLives, pos: ScrollPos) {
    let show_left = if pos.max[0] > 0.5 && pos.offset[0] > 0.5 {
        1.0
    } else {
        0.0
    };
    let show_right = if pos.max[0] > 0.5 && pos.offset[0] + 0.5 < pos.max[0] {
        1.0
    } else {
        0.0
    };
    if (shadows.left.get() - show_left).abs() > 0.01 {
        shadows.left.snap(show_left);
    }
    if (shadows.right.get() - show_right).abs() > 0.01 {
        shadows.right.snap(show_right);
    }
}

fn compare_rows<T: 'static>(
    col_def: &TableColumn<T>,
    a: &T,
    idx_a: usize,
    b: &T,
    idx_b: usize,
) -> Ordering {
    if let Some(cmp) = &col_def.sort_cmp {
        return cmp(a, b);
    }
    if let Some(num) = &col_def.numeric {
        return match (num(a), num(b)) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
    }
    let ta = col_def.extract_text(a, idx_a);
    let tb = col_def.extract_text(b, idx_b);
    match (parse_numeric_str(&ta), parse_numeric_str(&tb)) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        _ => ta.cmp(&tb),
    }
}

fn compute_default_summaries<T: 'static>(
    columns: &[TableColumn<T>],
    data: &[T],
    visible_indices: &[usize],
    sum_label: &str,
) -> Vec<String> {
    columns
        .iter()
        .enumerate()
        .map(|(col_idx, col_def)| {
            if col_idx == 0 {
                return sum_label.to_owned();
            }
            if col_def.kind != TableColumnKind::Data || !col_def.sum {
                return String::new();
            }
            let mut sum = 0.0_f64;
            let mut any_num = false;
            for &row_idx in visible_indices {
                if let Some(v) = col_def.extract_numeric(&data[row_idx], row_idx) {
                    sum += v;
                    any_num = true;
                }
            }
            if any_num {
                format_number(sum)
            } else {
                String::new()
            }
        })
        .collect()
}

fn parse_numeric_str(s: &str) -> Option<f64> {
    let cleaned: String = s
        .trim()
        .trim_start_matches('$')
        .trim_start_matches('¥')
        .trim_start_matches('€')
        .replace(',', "");
    if cleaned.is_empty() {
        return None;
    }
    cleaned.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

fn format_number(val: f64) -> String {
    if !val.is_finite() {
        return String::new();
    }
    if (val - val.round()).abs() < 1e-6 {
        format!("{}", val.round() as i64)
    } else {
        let s = format!("{val:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use rune::Key;

    #[derive(Clone)]
    struct SampleRow {
        id: &'static str,
        name: &'static str,
        amount: f64,
        tag: &'static str,
    }

    fn sample_rows() -> Vec<SampleRow> {
        vec![
            SampleRow {
                id: "1",
                name: "Bravo",
                amount: 20.0,
                tag: "Office",
            },
            SampleRow {
                id: "2",
                name: "Alpha",
                amount: 100.0,
                tag: "Home",
            },
            SampleRow {
                id: "3",
                name: "Charlie",
                amount: 5.0,
                tag: "Home",
            },
        ]
    }

    fn text_index_of<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> Option<usize> {
        h.elements().iter().position(|e| {
            !e.exiting && (e.label.as_deref() == Some(needle) || e.text.as_deref() == Some(needle))
        })
    }

    fn y_of_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> f32 {
        h.elements()
            .into_iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(needle))
            .unwrap_or_else(|| panic!("expected text `{needle}`"))
            .rect[1]
    }

    #[test]
    fn table_sort_cycles_ascending_descending_none_and_stays_idle() {
        #[derive(Default)]
        struct State {
            last_sort: Option<(String, TableSortOrder)>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Table::new(sample_rows())
                    .key("tbl-sort")
                    .row_key(|r, _| r.id.to_owned())
                    .column(
                        TableColumn::new("name", "Name")
                            .width(160.0)
                            .sortable(true)
                            .value(|r: &SampleRow| r.name.to_owned()),
                    )
                    .column(
                        TableColumn::new("amount", "Amount")
                            .width(120.0)
                            .align(TableColumnAlign::Right)
                            .sortable(true)
                            .numeric(|r: &SampleRow| Some(r.amount)),
                    )
                    .on_sort_change(|s: &mut State, col, order, _| {
                        s.last_sort = Some((col.to_owned(), order));
                    })
                    .build(cx)
            },
            (480.0, 320.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(h.next_wake().is_none(), "table must settle to 0-FPS idle");

        // Initial order: Bravo, Alpha, Charlie
        assert!(y_of_text(&h, "Bravo") < y_of_text(&h, "Alpha"));
        assert!(y_of_text(&h, "Alpha") < y_of_text(&h, "Charlie"));

        // Click Amount header -> Ascending: 5 (Charlie), 20 (Bravo), 100 (Alpha)
        h.click_key("tbl-sort/sort/amount");
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_sticky_mouse_focus();
        assert_eq!(
            h.state().last_sort,
            Some(("amount".to_owned(), TableSortOrder::Ascending))
        );
        assert!(y_of_text(&h, "Charlie") < y_of_text(&h, "Bravo"));
        assert!(y_of_text(&h, "Bravo") < y_of_text(&h, "Alpha"));

        // Click Amount again -> Descending: 100 (Alpha), 20 (Bravo), 5 (Charlie)
        h.click_key("tbl-sort/sort/amount");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(
            h.state().last_sort,
            Some(("amount".to_owned(), TableSortOrder::Descending))
        );
        assert!(y_of_text(&h, "Alpha") < y_of_text(&h, "Bravo"));
        assert!(y_of_text(&h, "Bravo") < y_of_text(&h, "Charlie"));

        // Click Amount again -> None (original order)
        h.click_key("tbl-sort/sort/amount");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(
            h.state().last_sort,
            Some(("amount".to_owned(), TableSortOrder::None))
        );
        assert!(y_of_text(&h, "Bravo") < y_of_text(&h, "Alpha"));
        assert!(h.next_wake().is_none(), "table must remain 0-FPS idle");
    }

    #[test]
    fn table_selection_indeterminate_select_all_and_disabled_row() {
        #[derive(Default)]
        struct State {
            selected: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Table::new(sample_rows())
                    .key("tbl-sel")
                    .row_key(|r, _| r.id.to_owned())
                    .row_selectable(|r, _| r.id != "1")
                    .column(
                        TableColumn::new("name", "Name")
                            .width(160.0)
                            .value(|r: &SampleRow| r.name.to_owned()),
                    )
                    .on_selection_change(|s: &mut State, keys, _| {
                        s.selected = keys;
                    })
                    .build(cx)
            },
            (400.0, 280.0),
        );
        h.pump_frames(2, 1.0 / 60.0);

        // Disabled row 1 ignores clicks.
        h.click_key("tbl-sel/sel/1");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().selected.is_empty());

        // Select row 2 -> indeterminate mark on header select-all.
        h.click_key("tbl-sel/sel/2");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().selected, vec!["2".to_owned()]);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tbl-sel/select-all-mark-mixed"))
        );

        // Click select-all -> selects remaining selectable row 3 (skips disabled row 1).
        h.click_key("tbl-sel/select-all");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().selected, vec!["2".to_owned(), "3".to_owned()]);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tbl-sel/select-all-mark-check"))
        );

        // Click select-all again -> clears selection.
        h.click_key("tbl-sel/select-all");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().selected.is_empty());
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn table_expand_row_and_custom_cell_nested_overlay_popper() {
        #[derive(Default)]
        struct State {
            active_pop_row: Option<String>,
            expanded_events: Vec<(String, bool)>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |s, cx| {
                let active_row = s.active_pop_row.clone();
                Table::new(sample_rows())
                    .key("tbl-nested")
                    .row_key(|r, _| r.id.to_owned())
                    .expandable(|r, _, _| {
                        text(format!("Details for {}", r.name)).key(format!("detail-{}", r.id))
                    })
                    .column(
                        TableColumn::new("name", "Name")
                            .width(200.0)
                            .render(move |r: &SampleRow, _, cell_cx| {
                                let rid = r.id.to_owned();
                                let trig_key = format!("cell-trig-{}", r.id);
                                let pop_key = format!("cell-pop-{}", r.id);
                                if active_row.as_deref() == Some(r.id) {
                                    PopperFrame::new(&pop_key, &trig_key)
                                        .role("dialog")
                                        .child(text(format!("Overlay for {}", r.name)))
                                        .push(cell_cx);
                                }
                                Button::new(r.name)
                                    .key(trig_key)
                                    .size(ComponentSize::Small)
                                    .on_press(move |st: &mut State| {
                                        st.active_pop_row = Some(rid.clone());
                                    })
                                    .build(cell_cx)
                            }),
                    )
                    .on_expand_change(|st: &mut State, key, exp, _| {
                        st.expanded_events.push((key, exp));
                    })
                    .build(cx)
            },
            (480.0, 360.0),
        );
        h.pump_frames(2, 1.0 / 60.0);

        // Expand row 2 and verify expanded content renders.
        h.click_key("tbl-nested/expand-btn/2");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(text_index_of(&h, "Details for Alpha").is_some());
        assert_eq!(h.state().expanded_events, vec![("2".to_owned(), true)]);

        // Trigger nested overlay popper emitted from custom cell renderer via `&UiCtx`.
        h.click_key("cell-trig-2");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(
            h.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("cell-pop-2")),
            "nested cell overlay popper must be drained into root overlay stack"
        );
        assert!(text_index_of(&h, "Overlay for Alpha").is_some());
        assert!(h.next_wake().is_none(), "settled nested overlay stays 0-FPS idle");
    }

    #[test]
    fn table_filter_summary_empty_and_lazy_locale() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                let zh_cx = cx.with_locale(ElLocale::zh_cn());
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        Table::new(sample_rows())
                            .key("tbl-filter")
                            .row_key(|r, _| r.id.to_owned())
                            .show_summary(true)
                            .column(
                                TableColumn::new("name", "Name")
                                    .width(120.0)
                                    .value(|r: &SampleRow| r.name.to_owned()),
                            )
                            .column(
                                TableColumn::new("amount", "Amount")
                                    .width(100.0)
                                    .align(TableColumnAlign::Right)
                                    .numeric(|r: &SampleRow| Some(r.amount)),
                            )
                            .column(
                                TableColumn::new("tag", "Tag")
                                    .width(120.0)
                                    .value(|r: &SampleRow| r.tag.to_owned())
                                    .filters([
                                        TableFilterOption::new("Home", "Home"),
                                        TableFilterOption::new("Office", "Office"),
                                    ]),
                            )
                            .build(&zh_cx),
                    )
                    .child(
                        Table::<SampleRow>::new(Vec::new())
                            .key("tbl-empty")
                            .column(TableColumn::new("name", "Name").width(120.0))
                            .build(&zh_cx),
                    )
            },
            (520.0, 420.0),
        );
        h.pump_frames(2, 1.0 / 60.0);

        // Lazy zh-CN locale copy for empty & summary rows.
        assert!(text_index_of(&h, "暂无数据").is_some());
        assert!(text_index_of(&h, "合计").is_some());
        assert!(text_index_of(&h, "125").is_some());

        // Open filter popup, verify localized Confirm/Reset buttons, select Home, confirm.
        h.click_key("tbl-filter/filter-btn/tag");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(text_index_of(&h, "筛选").is_some());
        assert!(text_index_of(&h, "重置").is_some());

        h.click_key("tbl-filter/filter-pop/tag/opt/Home");
        h.pump_frames(2, 1.0 / 60.0);
        h.click_key("tbl-filter/filter-pop/tag/confirm");
        h.pump_frames(2, 1.0 / 60.0);

        assert!(text_index_of(&h, "Bravo").is_none(), "Office row must be filtered out");
        assert!(text_index_of(&h, "Alpha").is_some());
        assert!(text_index_of(&h, "Charlie").is_some());
        assert!(text_index_of(&h, "105").is_some(), "summary updates for filtered rows");

        // Escape closes filter popup cleanly.
        h.click_key("tbl-filter/filter-btn/tag");
        h.pump_frames(2, 1.0 / 60.0);
        h.press_key(Key::Escape);
        h.pump_frames(2, 1.0 / 60.0);
        assert!(
            !h.elements()
                .iter()
                .any(|e| !e.exiting && e.key.as_deref() == Some("tbl-filter/filter-pop/tag"))
        );
    }

    #[test]
    fn table_fixed_columns_and_height_mount_overlay_scrollbar_without_duplicate_keys() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                Table::new(sample_rows())
                    .key("tbl-fixed")
                    .row_key(|r, _| r.id.to_owned())
                    .border(true)
                    .stripe(true)
                    .height(140.0)
                    .column(
                        TableColumn::new("name", "Name")
                            .width(120.0)
                            .fixed_left()
                            .value(|r: &SampleRow| r.name.to_owned()),
                    )
                    .column(
                        TableColumn::new("tag", "Tag")
                            .width(420.0)
                            .value(|r: &SampleRow| r.tag.to_owned()),
                    )
                    .column(
                        TableColumn::new("amount", "Amount")
                            .width(100.0)
                            .fixed_right()
                            .align(TableColumnAlign::Right)
                            .numeric(|r: &SampleRow| Some(r.amount)),
                    )
                    .build(cx)
            },
            (400.0, 260.0),
        );
        h.pump_frames(3, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tbl-fixed/h-scrollbar"))
        );
        assert!(h.next_wake().is_none(), "fixed table must settle to 0-FPS idle");
    }
}
