//! Element Plus `2.14.10` `TableV2` (Virtualized Table) and `AutoResizer` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/table-v2/`,
//! `.ref/element-plus/packages/components/auto-resizer/`, and
//! `.ref/element-plus/packages/theme-chalk/src/table-v2.scss`.
//!
//! Built strictly on `ep_primitives` (`OverlayScrollbar`, `CheckIndicator`, `SelectionModel`,
//! `PopperFrame`, `PopupDismiss`, `ElIcon`, `PartModifiers`, `Slot`, `WidgetStore`) and
//! `ep_tokens` — zero dependencies on `feedback`, `form`, `navigation`, or `others`, zero
//! `thread_local!`, `#![forbid(unsafe_code)]`, true `O(visible rows)` virtualization over
//! 10,000+ rows, lazy `ElLocale::table` copy, tabular numerals (`theme.font_tabular`),
//! scope-isolated nested cell `&UiCtx`, and `0 FPS` idle when settled.

use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{
    Align, Anim, Color, Cursor, El, Live, ScrollPos, ScrollSpec, StateAccess, TextStyle, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_RIGHT, CARET_BOTTOM, CARET_TOP, FILTER};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{
    CheckIndicator, CheckIndicatorHover, CheckIndicatorState, OverlayScrollBarInsets,
    OverlayScrollBarStyle, PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode,
    ScrollBarConfig, ScrollBarVisibility, SelectionMode, SelectionModel, Slot,
    build_overlay_scrollbar_track, get_or_init_overlay_scrollbar_handles,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, rgba};

/// Default virtualized row height matching Element Plus `table-v2` (`50px`).
pub const TABLE_V2_DEFAULT_ROW_HEIGHT: f32 = 50.0;
/// Default virtualized header row height matching Element Plus `table-v2` (`50px`).
pub const TABLE_V2_DEFAULT_HEADER_HEIGHT: f32 = 50.0;
/// Default overscan row count rendered above and below the visible viewport.
pub const TABLE_V2_DEFAULT_OVERSCAN: usize = 3;
/// Default column width when omitted (`150px` in official demos).
pub const TABLE_V2_DEFAULT_COL_WIDTH: f32 = 150.0;
/// Minimum width clamp for flexible columns.
pub const TABLE_V2_DEFAULT_MIN_COL_WIDTH: f32 = 60.0;
/// Default selection checkbox column width (`50px` in official `selection.vue`).
pub const TABLE_V2_DEFAULT_SELECTION_WIDTH: f32 = 50.0;
/// Default tree indentation step per nesting level.
pub const TABLE_V2_DEFAULT_EXPAND_INDENT: f32 = 18.0;
/// Default expanded detail panel height when using `expandable(...)` on flat tables.
pub const TABLE_V2_DEFAULT_EXPAND_ROW_HEIGHT: f32 = 120.0;

const FIXED_SHADOW_WIDTH: f32 = 10.0;
const CELL_PAD_X: f32 = 8.0;
const EMPTY_MIN_HEIGHT: f32 = 120.0;
const DEFAULT_TABLE_WIDTH: f32 = 700.0;
const DEFAULT_TABLE_HEIGHT: f32 = 400.0;
const AUTO_RESIZER_DEADBAND: f32 = 0.5;
const HEADER_SORT_ICON_SIZE: f32 = 9.0;
const EXPAND_ICON_SIZE: f32 = 12.0;

/// Zero-copy data source backing [`TableV2`] (`Vec<T>`, `Rc<[T]>`, or `Rc<Vec<T>>`).
pub enum TableV2Data<T> {
    Owned(Vec<T>),
    Shared(Rc<[T]>),
    SharedVec(Rc<Vec<T>>),
}

impl<T> TableV2Data<T> {
    /// Returns a contiguous slice view over the underlying rows without cloning.
    #[inline]
    pub fn as_slice(&self) -> &[T] {
        match self {
            Self::Owned(v) => v.as_slice(),
            Self::Shared(s) => s.as_ref(),
            Self::SharedVec(v) => v.as_slice(),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }
}

impl<T> std::ops::Index<usize> for TableV2Data<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        &self.as_slice()[index]
    }
}

impl<T> From<Vec<T>> for TableV2Data<T> {
    #[inline]
    fn from(value: Vec<T>) -> Self {
        Self::Owned(value)
    }
}

impl<T> From<Rc<[T]>> for TableV2Data<T> {
    #[inline]
    fn from(value: Rc<[T]>) -> Self {
        Self::Shared(value)
    }
}

impl<T> From<Rc<Vec<T>>> for TableV2Data<T> {
    #[inline]
    fn from(value: Rc<Vec<T>>) -> Self {
        Self::SharedVec(value)
    }
}

enum DisplayOrder {
    Identity(usize),
    Mapped(Vec<usize>),
}

impl DisplayOrder {
    #[inline]
    fn len(&self) -> usize {
        match self {
            Self::Identity(n) => *n,
            Self::Mapped(v) => v.len(),
        }
    }

    #[inline]
    fn get(&self, idx: usize) -> usize {
        match self {
            Self::Identity(_) => idx,
            Self::Mapped(v) => v[idx],
        }
    }
}

enum TreeRowItem<'a, T> {
    Borrowed(&'a T),
    Owned(T),
}

impl<T> TreeRowItem<'_, T> {
    #[inline]
    fn as_ref(&self) -> &T {
        match self {
            Self::Borrowed(r) => r,
            Self::Owned(v) => v,
        }
    }
}

/// Horizontal alignment for `TableV2` headers and cells (`left` / `center` / `right`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableV2Align {
    #[default]
    Left,
    Center,
    Right,
}

/// Sort direction matching Element Plus `TableV2SortOrder` (`asc` / `desc`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TableV2SortOrder {
    #[default]
    Asc,
    Desc,
}

impl TableV2SortOrder {
    /// Returns the toggled sort direction (`Asc <-> Desc`).
    pub const fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }

    /// Canonical Element Plus string representation (`"asc"` / `"desc"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

/// Column pinning direction matching Element Plus `TableV2FixedDir` (`left` / `right`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableV2FixedDir {
    Left,
    Right,
}

/// Active sort descriptor matching Element Plus `SortBy` (`{ key, order }`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableV2SortBy {
    pub key: String,
    pub order: TableV2SortOrder,
}

impl TableV2SortBy {
    /// Creates a new sort descriptor for column `key` and direction `order`.
    pub fn new(key: impl Into<String>, order: TableV2SortOrder) -> Self {
        Self {
            key: key.into(),
            order,
        }
    }
}

/// Scroll event payload matching Element Plus `TableV2` `@scroll`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableV2ScrollEvent {
    pub scroll_left: f32,
    pub scroll_top: f32,
    pub x_backward: bool,
    pub y_backward: bool,
}

/// Row expand event payload matching Element Plus `RowExpandHandler`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableV2RowEvent {
    pub row_key: String,
    pub row_index: usize,
    pub expanded: bool,
}

/// Measured dimensions passed to [`AutoResizer`] render closures.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableV2Size {
    pub width: f32,
    pub height: f32,
}

/// Declarative one-shot manual scroll command (`scrollToTop` / `scrollToRow` / `scrollToLeft`).
///
/// Increment `seq` whenever dispatching a new scroll command (even to the same target offset)
/// so the widget executes it exactly once without interfering with subsequent user scrolling.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TableV2ScrollTarget {
    pub top: Option<f32>,
    pub left: Option<f32>,
    pub row: Option<usize>,
    pub seq: u64,
}

impl TableV2ScrollTarget {
    /// Creates a one-shot vertical pixel scroll command.
    pub fn top(y: f32, seq: u64) -> Self {
        Self {
            top: Some(y.max(0.0)),
            left: None,
            row: None,
            seq,
        }
    }

    /// Creates a one-shot horizontal pixel scroll command.
    pub fn left(x: f32, seq: u64) -> Self {
        Self {
            top: None,
            left: Some(x.max(0.0)),
            row: None,
            seq,
        }
    }

    /// Creates a one-shot row-index scroll command (`scrollToRow`).
    pub fn row(row_index: usize, seq: u64) -> Self {
        Self {
            top: None,
            left: None,
            row: Some(row_index),
            seq,
        }
    }

    /// Creates a one-shot `(left, top)` scroll command.
    pub fn offset(left: f32, top: f32, seq: u64) -> Self {
        Self {
            top: Some(top.max(0.0)),
            left: Some(left.max(0.0)),
            row: None,
            seq,
        }
    }
}

/// Lightweight handle addressing a [`TableV2`] scroll viewport for imperative scrolling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableV2Handle {
    base_key: String,
    v_vp_key: String,
    h_vp_key: String,
}

impl TableV2Handle {
    /// Creates a handle targeting a [`TableV2`] keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        let base_key = key.into();
        let v_vp_key = format!("{base_key}/v-vp");
        let h_vp_key = format!("{base_key}/h-vp");
        Self {
            base_key,
            v_vp_key,
            h_vp_key,
        }
    }

    /// Returns the root table key.
    pub fn key(&self) -> &str {
        &self.base_key
    }

    /// Returns the vertical scroll viewport key.
    pub fn vertical_viewport_key(&self) -> &str {
        &self.v_vp_key
    }

    /// Returns the horizontal scroll viewport key.
    pub fn horizontal_viewport_key(&self) -> &str {
        &self.h_vp_key
    }

    /// Instantly scrolls the vertical viewport to `y` logical points.
    pub fn scroll_to_top(&self, tx: &mut Tx, y: f32) {
        tx.scroll_to_y(&self.v_vp_key, y.max(0.0));
    }

    /// Instantly scrolls the horizontal viewport to `x` logical points.
    pub fn scroll_to_left(&self, tx: &mut Tx, x: f32) {
        tx.scroll_to_x(&self.h_vp_key, x.max(0.0));
    }

    /// Instantly scrolls the vertical viewport to `row_index * row_height`.
    pub fn scroll_to_row(&self, tx: &mut Tx, row_index: usize, row_height: f32) {
        tx.scroll_to_y(&self.v_vp_key, (row_index as f32 * row_height).max(0.0));
    }

    /// Instantly scrolls both axes to `(left, top)`.
    pub fn scroll_to(&self, tx: &mut Tx, left: f32, top: f32) {
        tx.scroll_to_x(&self.h_vp_key, left.max(0.0));
        tx.scroll_to_y(&self.v_vp_key, top.max(0.0));
    }
}

/// Filter menu option matching Element Plus `{ text, value }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableV2FilterOption {
    pub text: String,
    pub value: String,
}

impl TableV2FilterOption {
    /// Creates a new filter option with display `text` and match `value`.
    pub fn new(text: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            value: value.into(),
        }
    }
}

/// Declarative grouped header span cell for multi-row [`TableV2`] headers (`grouping-header.vue`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableV2HeaderGroup {
    pub title: String,
    pub span: usize,
}

impl TableV2HeaderGroup {
    /// Creates a merged header group spanning `span` consecutive columns within its pane.
    pub fn new(title: impl Into<String>, span: usize) -> Self {
        Self {
            title: title.into(),
            span: span.max(1),
        }
    }
}

/// Semantic sub-parts of [`TableV2`] customizable via [`PartModifiers<TableV2Part>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TableV2Part {
    Root,
    Header,
    HeaderRow,
    HeaderCell,
    Body,
    Row,
    Cell,
    StickyRow,
    Footer,
    Empty,
    Overlay,
}

/// Computed `O(visible)` virtualization window and spacer heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableV2Window {
    /// First materialized row index (inclusive).
    pub first_row: usize,
    /// One-past-the-last materialized row index (exclusive).
    pub last_row: usize,
    /// Top spacer height in logical points.
    pub top_spacer: f32,
    /// Bottom spacer height in logical points.
    pub bottom_spacer: f32,
    /// Total scrollable body height in logical points.
    pub total_height: f32,
}

impl TableV2Window {
    /// Empty virtualization window.
    pub const EMPTY: Self = Self {
        first_row: 0,
        last_row: 0,
        top_spacer: 0.0,
        bottom_spacer: 0.0,
        total_height: 0.0,
    };

    /// Number of materialized rows in `[first_row..last_row]`.
    pub const fn materialized_count(&self) -> usize {
        self.last_row.saturating_sub(self.first_row)
    }
}

/// Computes the `O(1)` virtualization window for uniform-height tables.
pub fn compute_virtual_window_fixed(
    row_count: usize,
    row_height: f32,
    scroll_top: f32,
    viewport_height: f32,
    overscan: usize,
) -> TableV2Window {
    if row_count == 0 || !row_height.is_finite() || row_height <= 0.0 {
        return TableV2Window::EMPTY;
    }
    let y0 = if scroll_top.is_finite() {
        scroll_top.max(0.0)
    } else {
        0.0
    };
    let vp_h = if viewport_height.is_finite() {
        viewport_height.max(0.0)
    } else {
        0.0
    };
    let total_height = (row_count as f32) * row_height;
    let clamped_y0 = y0.min((total_height - vp_h).max(0.0));
    let raw_first = ((clamped_y0 / row_height).floor() as usize).min(row_count);
    let raw_last = (((clamped_y0 + vp_h) / row_height).ceil() as usize).min(row_count);
    let first_row = raw_first.saturating_sub(overscan).min(row_count);
    let last_row = raw_last.saturating_add(overscan).min(row_count).max(first_row);
    let top_spacer = (first_row as f32) * row_height;
    let bottom_spacer = (row_count.saturating_sub(last_row) as f32) * row_height;
    TableV2Window {
        first_row,
        last_row,
        top_spacer,
        bottom_spacer,
        total_height,
    }
}

/// Computes exclusive prefix sums (`len == heights.len() + 1`) for dynamic row heights.
pub fn compute_prefix_sums(heights: &[f32]) -> Vec<f32> {
    let mut prefix = Vec::with_capacity(heights.len() + 1);
    let mut acc = 0.0_f32;
    prefix.push(0.0);
    for &h in heights {
        let clamped = if h.is_finite() { h.max(1.0) } else { 1.0 };
        acc += clamped;
        prefix.push(acc);
    }
    prefix
}

/// Computes the `O(log N)` virtualization window over a prefix-sum height table.
pub fn compute_virtual_window_prefix(
    prefix: &[f32],
    scroll_top: f32,
    viewport_height: f32,
    overscan: usize,
) -> TableV2Window {
    if prefix.len() <= 1 {
        return TableV2Window::EMPTY;
    }
    let row_count = prefix.len() - 1;
    let total_height = prefix[row_count];
    if !total_height.is_finite() || total_height <= 0.0 {
        return TableV2Window::EMPTY;
    }
    let y0 = if scroll_top.is_finite() {
        scroll_top.max(0.0)
    } else {
        0.0
    };
    let vp_h = if viewport_height.is_finite() {
        viewport_height.max(0.0)
    } else {
        0.0
    };
    let clamped_y0 = y0.min((total_height - vp_h).max(0.0));
    let y1 = clamped_y0 + vp_h;
    // First row whose bottom edge (`prefix[i + 1]`) is strictly below `clamped_y0`.
    let raw_first = prefix[1..].partition_point(|&bottom| bottom <= clamped_y0).min(row_count);
    // First row whose top edge (`prefix[i]`) reaches or exceeds `y1`.
    let raw_last = prefix[..row_count]
        .partition_point(|&top| top < y1)
        .min(row_count)
        .max(raw_first);
    let first_row = raw_first.saturating_sub(overscan).min(row_count);
    let last_row = raw_last.saturating_add(overscan).min(row_count).max(first_row);
    let top_spacer = prefix[first_row];
    let bottom_spacer = (total_height - prefix[last_row]).max(0.0);
    TableV2Window {
        first_row,
        last_row,
        top_spacer,
        bottom_spacer,
        total_height,
    }
}

/// Callback extracting a unique stable key for a row (`(row, index) -> String`).
pub type TableV2RowKeyFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Callback extracting plain text for a cell (`(row, index) -> String`).
pub type TableV2CellTextFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Callback rendering custom cell content with a scope-isolated `&UiCtx`.
pub type TableV2CellRenderFn<T> = Rc<dyn Fn(&T, usize, &UiCtx) -> El>;
/// Callback rendering custom header content with a scope-isolated `&UiCtx`.
pub type TableV2HeaderRenderFn = Rc<dyn Fn(&str, &UiCtx) -> El>;
/// Callback rendering expanded row detail content with a scope-isolated `&UiCtx`.
pub type TableV2ExpandRenderFn<T> = Rc<dyn Fn(&T, usize, &UiCtx) -> El>;
/// Callback comparing two rows for sorting.
pub type TableV2SortCmpFn<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
/// Callback matching a row against active filter values (`(value, row) -> bool`).
pub type TableV2FilterMatchFn<T> = Rc<dyn Fn(&str, &T) -> bool>;
/// Callback returning a CSS-style row class name for a row.
pub type TableV2RowClassFn<T> = Rc<dyn Fn(&T, usize) -> String>;
/// Callback mapping a row class name to a theme-aware background color.
pub type TableV2RowClassStyleFn = Rc<dyn Fn(&str, &ElTheme) -> Option<Color>>;
/// Callback returning a theme-aware row background color directly.
pub type TableV2RowBgFn<T> = Rc<dyn Fn(&T, usize, &ElTheme) -> Option<Color>>;
/// Callback returning a per-row dynamic height in logical points.
pub type TableV2RowHeightFn<T> = Rc<dyn Fn(&T, usize) -> f32>;
/// Callback returning a `colSpan` or `rowSpan` count (`>= 1`).
pub type TableV2SpanFn<T> = Rc<dyn Fn(&T, usize) -> usize>;
/// Callback returning an optional background tint for a spanned cell.
pub type TableV2SpanBgFn<T> = Rc<dyn Fn(&T, usize, &ElTheme) -> Option<Color>>;
/// Callback deciding whether a row checkbox is enabled.
pub type TableV2SelectableFn<T> = Rc<dyn Fn(&T, usize) -> bool>;
/// Callback deciding whether a row can be expanded.
pub type TableV2RowExpandableFn<T> = Rc<dyn Fn(&T, usize) -> bool>;
/// Callback extracting child rows for hierarchical tree-data virtualization.
pub type TableV2ChildrenFn<T> = Rc<dyn Fn(&T) -> Vec<T>>;
/// Callback identifying a full-width detail child row (`detailed-view.vue`).
pub type TableV2DetailPredFn<T> = Rc<dyn Fn(&T, usize) -> bool>;
/// Callback styling a header row by `header_index`, returning `(background, text_color)`.
pub type TableV2HeaderStyleFn = Rc<dyn Fn(usize, &ElTheme) -> Option<(Color, Color)>>;
/// Formats a grouped header cell title from `(header_row_index, resolved_span_width)`.
pub type TableV2HeaderGroupTitleFn = Rc<dyn Fn(usize, f32) -> String>;
/// Callback invoked on single-column sort change.
pub type TableV2SortChangeFn = Rc<dyn Fn(StateAccess<'_>, TableV2SortBy, &mut Tx)>;
/// Callback invoked on multi-column sort state change.
pub type TableV2SortStateChangeFn =
    Rc<dyn Fn(StateAccess<'_>, BTreeMap<String, TableV2SortOrder>, &mut Tx)>;
/// Callback invoked on row selection change.
pub type TableV2SelectionChangeFn = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;
/// Callback invoked when a single row expands or collapses.
pub type TableV2RowExpandFn = Rc<dyn Fn(StateAccess<'_>, TableV2RowEvent, &mut Tx)>;
/// Callback invoked when the expanded row key list changes.
pub type TableV2ExpandedRowsChangeFn = Rc<dyn Fn(StateAccess<'_>, Vec<String>, &mut Tx)>;
/// Callback invoked on column filter change.
pub type TableV2FilterChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, Vec<String>, &mut Tx)>;
/// Callback invoked on scroll changes.
pub type TableV2ScrollFn = Rc<dyn Fn(StateAccess<'_>, TableV2ScrollEvent, &mut Tx)>;
/// Callback invoked on row press.
pub type TableV2RowClickFn = Rc<dyn Fn(StateAccess<'_>, String, usize, &mut Tx)>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TableV2ColKind {
    Data,
    Selection,
}

/// Column definition for [`TableV2`].
pub struct TableV2Column<T: 'static> {
    kind: TableV2ColKind,
    key: String,
    title: String,
    width: f32,
    min_width: f32,
    max_width: Option<f32>,
    flex_grow: f32,
    align: TableV2Align,
    header_align: Option<TableV2Align>,
    fixed: Option<TableV2FixedDir>,
    hidden: bool,
    sortable: bool,
    sort_cmp: Option<TableV2SortCmpFn<T>>,
    value_fn: Option<TableV2CellTextFn<T>>,
    numeric_fn: Option<Rc<dyn Fn(&T) -> Option<f64>>>,
    tabular: bool,
    render: Option<TableV2CellRenderFn<T>>,
    header_render: Option<TableV2HeaderRenderFn>,
    filters: Vec<TableV2FilterOption>,
    filter_method: Option<TableV2FilterMatchFn<T>>,
    filter_multiple: bool,
    filter_placement: Placement,
    col_span: Option<TableV2SpanFn<T>>,
    row_span: Option<TableV2SpanFn<T>>,
    span_bg: Option<TableV2SpanBgFn<T>>,
    show_overflow_tooltip: bool,
}

impl<T: 'static> TableV2Column<T> {
    /// Creates a new data column with default `150px` width.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            kind: TableV2ColKind::Data,
            key: key.into(),
            title: title.into(),
            width: TABLE_V2_DEFAULT_COL_WIDTH,
            min_width: TABLE_V2_DEFAULT_MIN_COL_WIDTH,
            max_width: None,
            flex_grow: 0.0,
            align: TableV2Align::Left,
            header_align: None,
            fixed: None,
            hidden: false,
            sortable: false,
            sort_cmp: None,
            value_fn: None,
            numeric_fn: None,
            tabular: false,
            render: None,
            header_render: None,
            filters: Vec::new(),
            filter_method: None,
            filter_multiple: true,
            filter_placement: Placement::BottomStart,
            col_span: None,
            row_span: None,
            span_bg: None,
            show_overflow_tooltip: true,
        }
    }

    fn internal_selection(width: f32, fixed: Option<TableV2FixedDir>) -> Self {
        let mut c = Self::new("__ep_table_v2_selection", "");
        c.kind = TableV2ColKind::Selection;
        c.width = width.max(36.0);
        c.min_width = 36.0;
        c.align = TableV2Align::Center;
        c.fixed = fixed;
        c.show_overflow_tooltip = false;
        c
    }

    /// Column key identifier.
    pub fn key_str(&self) -> &str {
        &self.key
    }

    /// Column display title.
    pub fn title_str(&self) -> &str {
        &self.title
    }

    /// Sets explicit column width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(24.0);
        }
        self
    }

    /// Sets minimum width when flex-growing.
    pub fn min_width(mut self, min_width: f32) -> Self {
        if min_width.is_finite() {
            self.min_width = min_width.max(24.0);
        }
        self
    }

    /// Sets optional maximum width when flex-growing.
    pub fn max_width(mut self, max_width: f32) -> Self {
        if max_width.is_finite() {
            self.max_width = Some(max_width.max(self.min_width));
        }
        self
    }

    /// Sets CSS-like `flexGrow` weight used to absorb spare horizontal table width.
    pub fn flex_grow(mut self, grow: f32) -> Self {
        if grow.is_finite() {
            self.flex_grow = grow.max(0.0);
        }
        self
    }

    /// Sets cell horizontal alignment (`Left`, `Center`, `Right`).
    pub fn align(mut self, align: TableV2Align) -> Self {
        self.align = align;
        self
    }

    /// Sets header-specific horizontal alignment.
    pub fn header_align(mut self, align: TableV2Align) -> Self {
        self.header_align = Some(align);
        self
    }

    /// Pins this column to the left or right edge.
    pub fn fixed(mut self, dir: TableV2FixedDir) -> Self {
        self.fixed = Some(dir);
        self
    }

    /// Pins this column to the left edge.
    pub fn fixed_left(self) -> Self {
        self.fixed(TableV2FixedDir::Left)
    }

    /// Pins this column to the right edge.
    pub fn fixed_right(self) -> Self {
        self.fixed(TableV2FixedDir::Right)
    }

    /// Hides or shows this column.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Marks this column as sortable (`CARET_TOP`/`CARET_BOTTOM` header affordance).
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }

    /// Supplies a custom sort comparator for automatic in-widget sorting.
    pub fn sort_cmp(mut self, cmp: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.sort_cmp = Some(Rc::new(cmp));
        self
    }

    /// Extracts plain string cell value from `&T`.
    pub fn value(mut self, f: impl Fn(&T) -> String + 'static) -> Self {
        self.value_fn = Some(Rc::new(move |r, _| f(r)));
        self
    }

    /// Extracts formatted cell value with row index `(&T, usize) -> String`.
    pub fn formatter(mut self, f: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.value_fn = Some(Rc::new(f));
        self
    }

    /// Configures a numeric column using `theme.font_tabular(size)` and right-aligned text.
    pub fn numeric(mut self, f: impl Fn(&T) -> Option<f64> + 'static) -> Self {
        let rc = Rc::new(f);
        let rc_txt = Rc::clone(&rc);
        self.numeric_fn = Some(rc);
        self.tabular = true;
        self.align = TableV2Align::Right;
        if self.value_fn.is_none() {
            self.value_fn = Some(Rc::new(move |r, _| {
                rc_txt(r).map_or_else(String::new, format_number)
            }));
        }
        self
    }

    /// Enables or disables OpenType tabular numerals (`theme.font_tabular`).
    pub fn tabular(mut self, tabular: bool) -> Self {
        self.tabular = tabular;
        self
    }

    /// Supplies a custom cell renderer receiving a scope-isolated `&UiCtx`.
    pub fn render(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.render = Some(Rc::new(f));
        self
    }

    /// Supplies a custom header cell renderer receiving `(title, &UiCtx)`.
    pub fn render_header(mut self, f: impl Fn(&str, &UiCtx) -> El + 'static) -> Self {
        self.header_render = Some(Rc::new(f));
        self
    }

    /// Configures filter menu options rendered via `PopperFrame` + `CheckIndicator`.
    pub fn filters(mut self, options: impl IntoIterator<Item = TableV2FilterOption>) -> Self {
        self.filters = options.into_iter().collect();
        self
    }

    /// Custom filter predicate `(selected_value, row) -> bool`.
    pub fn filter_method(mut self, f: impl Fn(&str, &T) -> bool + 'static) -> Self {
        self.filter_method = Some(Rc::new(f));
        self
    }

    /// Allows multi-select (default `true`) or single-select in the filter popover.
    pub fn filter_multiple(mut self, multiple: bool) -> Self {
        self.filter_multiple = multiple;
        self
    }

    /// Overrides the filter popover placement.
    pub fn filter_placement(mut self, placement: Placement) -> Self {
        self.filter_placement = placement;
        self
    }

    /// Configures per-row horizontal cell spanning (`colSpan`).
    pub fn col_span(mut self, f: impl Fn(&T, usize) -> usize + 'static) -> Self {
        self.col_span = Some(Rc::new(f));
        self
    }

    /// Configures per-row vertical cell spanning (`rowSpan`).
    pub fn row_span(mut self, f: impl Fn(&T, usize) -> usize + 'static) -> Self {
        self.row_span = Some(Rc::new(f));
        self
    }

    /// Optional background color override for spanned cells (`rowSpan > 1` or `colSpan > 1`).
    pub fn span_bg(mut self, f: impl Fn(&T, usize, &ElTheme) -> Option<Color> + 'static) -> Self {
        self.span_bg = Some(Rc::new(f));
        self
    }

    /// Controls whether truncated cell text attaches a hover tooltip (`help`).
    pub fn show_overflow_tooltip(mut self, show: bool) -> Self {
        self.show_overflow_tooltip = show;
        self
    }

    fn effective_header_align(&self) -> TableV2Align {
        self.header_align.unwrap_or(self.align)
    }

    fn extract_text(&self, row: &T, idx: usize) -> String {
        self.value_fn
            .as_ref()
            .map_or_else(String::new, |f| f(row, idx))
    }

    fn compare_rows(&self, a: &T, b: &T, idx_a: usize, idx_b: usize) -> Ordering {
        if let Some(cmp) = &self.sort_cmp {
            return cmp(a, b);
        }
        if let Some(num) = &self.numeric_fn {
            return match (num(a), num(b)) {
                (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => Ordering::Equal,
            };
        }
        self.extract_text(a, idx_a)
            .cmp(&self.extract_text(b, idx_b))
    }

    fn matches_filter(&self, selected: &[String], row: &T, idx: usize) -> bool {
        if selected.is_empty() {
            return true;
        }
        if let Some(pred) = &self.filter_method {
            return selected.iter().any(|v| pred(v, row));
        }
        let cell_val = self.extract_text(row, idx);
        selected.iter().any(|v| v == &cell_val)
    }
}

/// Persistent uncontrolled state stored in [`ep_primitives::store::WidgetStore`].
#[derive(Clone, Debug)]
struct TableV2InternalState {
    scroll_top: f32,
    scroll_left: f32,
    sort_by: Option<TableV2SortBy>,
    sort_state: BTreeMap<String, TableV2SortOrder>,
    selected_keys: Vec<String>,
    selection_model: SelectionModel,
    expanded_keys: Vec<String>,
    filters: BTreeMap<String, Vec<String>>,
    open_filter_col: Option<String>,
    draft_filter_values: Vec<String>,
}

impl Default for TableV2InternalState {
    fn default() -> Self {
        Self {
            scroll_top: 0.0,
            scroll_left: 0.0,
            sort_by: None,
            sort_state: BTreeMap::new(),
            selected_keys: Vec::new(),
            selection_model: SelectionModel::new(SelectionMode::Multiple),
            expanded_keys: Vec::new(),
            filters: BTreeMap::new(),
            open_filter_col: None,
            draft_filter_values: Vec::new(),
        }
    }
}

/// Transient `Live` handles for zero-rebuild fixed-column shadows, cross-hovering, and scroll sync.
#[derive(Clone)]
struct TableV2LiveState {
    left_shadow: Live<f32>,
    right_shadow: Live<f32>,
    cross_cols: Rc<std::cell::RefCell<Vec<Live<Color>>>>,
    sort_hovers: Rc<std::cell::RefCell<BTreeMap<String, Live<f32>>>>,
    active_hover_col: Rc<Cell<Option<usize>>>,
    last_window: Rc<Cell<(usize, usize)>>,
    last_scroll_top: Rc<Cell<f32>>,
    last_scroll_left: Rc<Cell<f32>>,
    last_manual_seq: Rc<Cell<u64>>,
    pending_scroll_seq: Rc<Cell<u64>>,
    total_height: Rc<Cell<f32>>,
    body_vp_h: Rc<Cell<f32>>,
    fixed_row_h: Rc<Cell<Option<f32>>>,
    prefix_cache: Rc<std::cell::RefCell<Vec<f32>>>,
    overscan: Rc<Cell<usize>>,
}

impl Default for TableV2LiveState {
    fn default() -> Self {
        Self {
            left_shadow: Live::new(0.0),
            right_shadow: Live::new(0.0),
            cross_cols: Rc::new(std::cell::RefCell::new(Vec::new())),
            sort_hovers: Rc::new(std::cell::RefCell::new(BTreeMap::new())),
            active_hover_col: Rc::new(Cell::new(None)),
            last_window: Rc::new(Cell::new((0, 0))),
            last_scroll_top: Rc::new(Cell::new(0.0)),
            last_scroll_left: Rc::new(Cell::new(0.0)),
            last_manual_seq: Rc::new(Cell::new(0)),
            pending_scroll_seq: Rc::new(Cell::new(0)),
            total_height: Rc::new(Cell::new(0.0)),
            body_vp_h: Rc::new(Cell::new(0.0)),
            fixed_row_h: Rc::new(Cell::new(Some(TABLE_V2_DEFAULT_ROW_HEIGHT))),
            prefix_cache: Rc::new(std::cell::RefCell::new(Vec::new())),
            overscan: Rc::new(Cell::new(TABLE_V2_DEFAULT_OVERSCAN)),
        }
    }
}

impl TableV2LiveState {
    fn ensure_cross_cols(&self, count: usize) {
        let mut cols = self.cross_cols.borrow_mut();
        while cols.len() < count {
            cols.push(Live::new(Color::TRANSPARENT));
        }
    }

    fn col_live(&self, idx: usize) -> Live<Color> {
        let cols = self.cross_cols.borrow();
        cols.get(idx).cloned().unwrap_or_else(|| Live::new(Color::TRANSPARENT))
    }

    fn sort_hover_live(&self, col_key: &str) -> Live<f32> {
        let mut map = self.sort_hovers.borrow_mut();
        map.entry(col_key.to_owned())
            .or_insert_with(|| Live::new(0.0))
            .clone()
    }

    fn set_hover_col(&self, idx: Option<usize>, highlight: Color) {
        let prev = self.active_hover_col.get();
        if prev == idx {
            return;
        }
        let cols = self.cross_cols.borrow();
        if let Some(p) = prev
            && let Some(lv) = cols.get(p)
        {
            lv.snap(Color::TRANSPARENT);
        }
        if let Some(n) = idx
            && let Some(lv) = cols.get(n)
        {
            lv.snap(highlight);
        }
        self.active_hover_col.set(idx);
    }

    fn compute_window_for(&self, scroll_top: f32) -> TableV2Window {
        let vp_h = self.body_vp_h.get();
        let overscan = self.overscan.get();
        if let Some(rh) = self.fixed_row_h.get() {
            let total = self.total_height.get();
            let row_count = if rh > 0.0 {
                (total / rh).round().max(0.0) as usize
            } else {
                0
            };
            compute_virtual_window_fixed(row_count, rh, scroll_top, vp_h, overscan)
        } else {
            let pref = self.prefix_cache.borrow();
            compute_virtual_window_prefix(&pref, scroll_top, vp_h, overscan)
        }
    }

    fn update_shadows(&self, pos: ScrollPos) {
        let show_l = if pos.max[0] > 0.5 && pos.offset[0] > 0.5 {
            1.0
        } else {
            0.0
        };
        let show_r = if pos.max[0] > 0.5 && pos.offset[0] + 0.5 < pos.max[0] {
            1.0
        } else {
            0.0
        };
        self.left_shadow.snap(show_l);
        self.right_shadow.snap(show_r);
    }
}

/// Persisted container size for [`AutoResizer`] stored in [`ep_primitives::store::WidgetStore`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct AutoResizerState {
    width: f32,
    height: f32,
    measured: bool,
}

/// Element Plus `2.14.10` `AutoResizer` container (`<el-auto-resizer>`).
///
/// Measures its available container bounds via `on_layout_any` (with a `0.5px` deadband in
/// `WidgetStore` to prevent layout feedback loops and preserve `0 FPS` idle) and passes
/// [`TableV2Size`] to its render closure.
pub struct AutoResizer {
    key: String,
    default_width: f32,
    default_height: f32,
    min_width: Option<f32>,
    min_height: Option<f32>,
    render: Option<Rc<dyn Fn(TableV2Size, &UiCtx) -> El>>,
}

impl AutoResizer {
    /// Creates a new [`AutoResizer`] keyed `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            default_width: 0.0,
            default_height: 0.0,
            min_width: None,
            min_height: None,
            render: None,
        }
    }

    /// Sets fallback width before first layout measurement.
    pub fn default_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.default_width = width.max(0.0);
        }
        self
    }

    /// Sets fallback height before first layout measurement.
    pub fn default_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.default_height = height.max(0.0);
        }
        self
    }

    /// Clamps measured width to at least `min_width`.
    pub fn min_width(mut self, min_width: f32) -> Self {
        if min_width.is_finite() {
            self.min_width = Some(min_width.max(0.0));
        }
        self
    }

    /// Clamps measured height to at least `min_height`.
    pub fn min_height(mut self, min_height: f32) -> Self {
        if min_height.is_finite() {
            self.min_height = Some(min_height.max(0.0));
        }
        self
    }

    /// Supplies the child builder receiving the measured [`TableV2Size`] and scoped `&UiCtx`.
    pub fn render(mut self, f: impl Fn(TableV2Size, &UiCtx) -> El + 'static) -> Self {
        self.render = Some(Rc::new(f));
        self
    }

    /// Builds the self-measuring container element.
    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let state_key = format!("{}/auto-resizer", self.key);
        let st = cx.store().get_or_insert_with::<AutoResizerState>(
            cx.scope(),
            &state_key,
            AutoResizerState::default,
        );

        let raw_w = if st.measured && st.width > 0.0 {
            st.width
        } else {
            self.default_width
        };
        let raw_h = if st.measured && st.height > 0.0 {
            st.height
        } else {
            self.default_height
        };
        let width = self.min_width.map_or(raw_w, |m| raw_w.max(m));
        let height = self.min_height.map_or(raw_h, |m| raw_h.max(m));
        let size = TableV2Size { width, height };

        let child_cx = cx.with_scope(&self.key);
        let child = self.render.map(|r| r(size, &child_cx));

        let mut root = el()
            .key(self.key)
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .clip_x()
            .clip_y()
            .on_layout_any(move |rect: [f32; 4], tx: &mut Tx| {
                let w = rect[2].max(0.0);
                let h = rect[3].max(0.0);
                let cur = store
                    .get::<AutoResizerState>(&scope, &state_key)
                    .unwrap_or_default();
                let changed = !cur.measured
                    || (cur.width - w).abs() > AUTO_RESIZER_DEADBAND
                    || (cur.height - h).abs() > AUTO_RESIZER_DEADBAND;
                if changed && w > 0.0 && h > 0.0 {
                    store.set(
                        &scope,
                        &state_key,
                        AutoResizerState {
                            width: w,
                            height: h,
                            measured: true,
                        },
                    );
                } else {
                    tx.live_only();
                }
            });

        if let Some(c) = child {
            root = root.child(c);
        }
        root
    }
}

/// Resolved typography and spacing metrics for [`TableV2`].
#[derive(Clone, Copy, Debug)]
struct TableV2Metrics {
    font_size: f32,
    line_height: f32,
    check_compact: bool,
    cell_px: f32,
}

impl TableV2Metrics {
    fn from_size(theme: &ElTheme, size: ComponentSize) -> Self {
        match size {
            ComponentSize::Large => Self {
                font_size: theme.font_size_base,
                line_height: theme.line_height_base,
                check_compact: false,
                cell_px: CELL_PAD_X + 2.0,
            },
            ComponentSize::Default => Self {
                font_size: theme.font_size_base,
                line_height: theme.line_height_base,
                check_compact: false,
                cell_px: CELL_PAD_X,
            },
            ComponentSize::Small => Self {
                font_size: theme.font_size_small,
                line_height: theme.line_height_sm,
                check_compact: true,
                cell_px: CELL_PAD_X - 2.0,
            },
        }
    }
}

/// Element Plus `2.14.10` `TableV2` virtualized table builder (`<el-table-v2>`).
pub struct TableV2<T: 'static> {
    key: String,
    data: TableV2Data<T>,
    columns: Vec<TableV2Column<T>>,
    width: f32,
    height: f32,
    fixed: bool,
    row_height: f32,
    estimated_row_height: Option<f32>,
    row_height_fn: Option<TableV2RowHeightFn<T>>,
    header_heights: Vec<f32>,
    header_groups: Vec<Vec<TableV2HeaderGroup>>,
    header_group_title: Option<TableV2HeaderGroupTitleFn>,
    header_row_style: Option<TableV2HeaderStyleFn>,
    footer_height: f32,
    footer: Option<Slot>,
    overscan: usize,
    sticky_rows: Vec<T>,
    sticky_row_bg: Option<Color>,
    row_key: Option<TableV2RowKeyFn<T>>,
    row_class: Option<TableV2RowClassFn<T>>,
    row_class_style: Option<TableV2RowClassStyleFn>,
    row_bg: Option<TableV2RowBgFn<T>>,
    cross_hover: bool,
    stripe: bool,
    border: bool,
    size: Option<ComponentSize>,
    scrollbar_visibility: ScrollBarVisibility,
    // Sorting
    sort_by: Option<TableV2SortBy>,
    default_sort_by: Option<TableV2SortBy>,
    sort_state: Option<BTreeMap<String, TableV2SortOrder>>,
    default_sort_state: Option<BTreeMap<String, TableV2SortOrder>>,
    auto_sort: bool,
    on_column_sort: Option<TableV2SortChangeFn>,
    on_sort_state_change: Option<TableV2SortStateChangeFn>,
    // Selection
    selectable: bool,
    selection_fixed: Option<TableV2FixedDir>,
    selection_width: f32,
    row_selectable: Option<TableV2SelectableFn<T>>,
    selected_row_keys: Option<Vec<String>>,
    default_selected_row_keys: Option<Vec<String>>,
    on_selection_change: Option<TableV2SelectionChangeFn>,
    // Expand / Tree / Detail
    expand_column_key: Option<String>,
    expanded_row_keys: Option<Vec<String>>,
    default_expanded_row_keys: Option<Vec<String>>,
    children_fn: Option<TableV2ChildrenFn<T>>,
    expand_indent: f32,
    expandable: Option<TableV2ExpandRenderFn<T>>,
    expand_row_height: f32,
    row_expandable: Option<TableV2RowExpandableFn<T>>,
    is_detail_row: Option<TableV2DetailPredFn<T>>,
    detail_renderer: Option<TableV2ExpandRenderFn<T>>,
    on_row_expand: Option<TableV2RowExpandFn>,
    on_expanded_rows_change: Option<TableV2ExpandedRowsChangeFn>,
    // Filter / Scroll / Empty / Overlay / Events
    on_filter_change: Option<TableV2FilterChangeFn>,
    manual_scroll: Option<TableV2ScrollTarget>,
    on_scroll: Option<TableV2ScrollFn>,
    on_row_click: Option<TableV2RowClickFn>,
    empty_text: Option<String>,
    empty_slot: Option<Slot>,
    overlay_slot: Option<Slot>,
    parts: PartModifiers<TableV2Part>,
}

impl<T: 'static> TableV2<T> {
    /// Creates a new virtualized [`TableV2`] from owned `Vec<T>` or zero-copy `Rc<[T]>` / `Rc<Vec<T>>`.
    pub fn new(data: impl Into<TableV2Data<T>>) -> Self {
        Self {
            key: "ep-table-v2".to_owned(),
            data: data.into(),
            columns: Vec::new(),
            width: DEFAULT_TABLE_WIDTH,
            height: DEFAULT_TABLE_HEIGHT,
            fixed: false,
            row_height: TABLE_V2_DEFAULT_ROW_HEIGHT,
            estimated_row_height: None,
            row_height_fn: None,
            header_heights: vec![TABLE_V2_DEFAULT_HEADER_HEIGHT],
            header_groups: Vec::new(),
            header_group_title: None,
            header_row_style: None,
            footer_height: 0.0,
            footer: None,
            overscan: TABLE_V2_DEFAULT_OVERSCAN,
            sticky_rows: Vec::new(),
            sticky_row_bg: None,
            row_key: None,
            row_class: None,
            row_class_style: None,
            row_bg: None,
            cross_hover: false,
            stripe: false,
            border: true,
            size: None,
            scrollbar_visibility: ScrollBarVisibility::Optional,
            sort_by: None,
            default_sort_by: None,
            sort_state: None,
            default_sort_state: None,
            auto_sort: true,
            on_column_sort: None,
            on_sort_state_change: None,
            selectable: false,
            selection_fixed: None,
            selection_width: TABLE_V2_DEFAULT_SELECTION_WIDTH,
            row_selectable: None,
            selected_row_keys: None,
            default_selected_row_keys: None,
            on_selection_change: None,
            expand_column_key: None,
            expanded_row_keys: None,
            default_expanded_row_keys: None,
            children_fn: None,
            expand_indent: TABLE_V2_DEFAULT_EXPAND_INDENT,
            expandable: None,
            expand_row_height: TABLE_V2_DEFAULT_EXPAND_ROW_HEIGHT,
            row_expandable: None,
            is_detail_row: None,
            detail_renderer: None,
            on_row_expand: None,
            on_expanded_rows_change: None,
            on_filter_change: None,
            manual_scroll: None,
            on_scroll: None,
            on_row_click: None,
            empty_text: None,
            empty_slot: None,
            overlay_slot: None,
            parts: PartModifiers::new(),
        }
    }

    /// Returns a [`TableV2Handle`] targeting this table's scroll viewports.
    pub fn handle(&self) -> TableV2Handle {
        TableV2Handle::new(self.key.clone())
    }

    /// Sets the stable element and `WidgetStore` key for this table.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Appends a single column definition.
    pub fn column(mut self, column: TableV2Column<T>) -> Self {
        self.columns.push(column);
        self
    }

    /// Appends multiple column definitions.
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableV2Column<T>>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// Sets table viewport width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = width.max(0.0);
        }
        self
    }

    /// Sets table viewport height in logical points.
    pub fn height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.height = height.max(0.0);
        }
        self
    }

    /// Enables fixed-width column sizing (disables auto-shrinking columns below declared widths).
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// Sets uniform row height in logical points (default `50.0`).
    pub fn row_height(mut self, row_height: f32) -> Self {
        if row_height.is_finite() {
            self.row_height = row_height.max(16.0);
        }
        self
    }

    /// Sets estimated row height for dynamic-height mode (`estimated-row-height`).
    pub fn estimated_row_height(mut self, estimated: f32) -> Self {
        if estimated.is_finite() {
            self.estimated_row_height = Some(estimated.max(16.0));
        }
        self
    }

    /// Supplies a per-row height function enabling prefix-sum dynamic virtualization.
    pub fn row_height_fn(mut self, f: impl Fn(&T, usize) -> f32 + 'static) -> Self {
        self.row_height_fn = Some(Rc::new(f));
        self
    }

    /// Sets single header row height in logical points (default `50.0`).
    pub fn header_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.header_heights = vec![height.max(0.0)];
        }
        self
    }

    /// Sets multi-row header heights (`header-height: [50, 40, 50]`).
    pub fn header_heights(mut self, heights: impl IntoIterator<Item = f32>) -> Self {
        let vals: Vec<f32> = heights
            .into_iter()
            .filter(|h| h.is_finite())
            .map(|h| h.max(0.0))
            .collect();
        self.header_heights = if vals.is_empty() {
            vec![TABLE_V2_DEFAULT_HEADER_HEIGHT]
        } else {
            vals
        };
        self
    }

    /// Supplies declarative header group rows rendered above the main column header row.
    pub fn header_groups(mut self, groups: Vec<Vec<TableV2HeaderGroup>>) -> Self {
        self.header_groups = groups;
        self
    }

    /// Formats grouped header cell titles from `(header_row_index, resolved_span_width)`.
    pub fn header_group_title(
        mut self,
        f: impl Fn(usize, f32) -> String + 'static,
    ) -> Self {
        self.header_group_title = Some(Rc::new(f));
        self
    }

    /// Supplies a per-header-row style callback returning `(background, text_color)`.
    pub fn header_row_style(
        mut self,
        f: impl Fn(usize, &ElTheme) -> Option<(Color, Color)> + 'static,
    ) -> Self {
        self.header_row_style = Some(Rc::new(f));
        self
    }

    /// Sets footer height in logical points (`0.0` hides the footer).
    pub fn footer_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.footer_height = height.max(0.0);
        }
        self
    }

    /// Sets optional footer content (`#footer` slot).
    pub fn footer(mut self, slot: impl Into<Slot>) -> Self {
        self.footer = Some(slot.into());
        self
    }

    /// Sets overscan row count rendered before and after the visible window.
    pub fn overscan(mut self, overscan: usize) -> Self {
        self.overscan = overscan;
        self
    }

    /// Sets pinned sticky rows rendered directly beneath the header (`fixed-data`).
    pub fn sticky_rows(mut self, rows: Vec<T>) -> Self {
        self.sticky_rows = rows;
        self
    }

    /// Alias for [`Self::sticky_rows`] matching Element Plus `fixed-data`.
    pub fn fixed_data(self, rows: Vec<T>) -> Self {
        self.sticky_rows(rows)
    }

    /// Sets background color override for pinned sticky rows.
    pub fn sticky_row_bg(mut self, color: Color) -> Self {
        self.sticky_row_bg = Some(color);
        self
    }

    /// Sets stable unique row key extractor.
    pub fn row_key(mut self, f: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.row_key = Some(Rc::new(f));
        self
    }

    /// Sets class name getter matching Element Plus `row-class`.
    pub fn row_class(mut self, f: impl Fn(&T, usize) -> String + 'static) -> Self {
        self.row_class = Some(Rc::new(f));
        self
    }

    /// Maps class names returned by [`Self::row_class`] to theme-aware background colors.
    pub fn row_class_style(
        mut self,
        f: impl Fn(&str, &ElTheme) -> Option<Color> + 'static,
    ) -> Self {
        self.row_class_style = Some(Rc::new(f));
        self
    }

    /// Sets direct per-row theme-aware background override.
    pub fn row_bg(mut self, f: impl Fn(&T, usize, &ElTheme) -> Option<Color> + 'static) -> Self {
        self.row_bg = Some(Rc::new(f));
        self
    }

    /// Enables zero-rebuild `Live`-driven cross-column hover highlighting (`cross-hovering.vue`).
    pub fn cross_hover(mut self, enabled: bool) -> Self {
        self.cross_hover = enabled;
        self
    }

    /// Enables alternating zebra row backgrounds.
    pub fn stripe(mut self, stripe: bool) -> Self {
        self.stripe = stripe;
        self
    }

    /// Toggles outer table border frame.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets component density size (`Large` / `Default` / `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Configures dual-axis overlay scrollbar visibility policy.
    pub fn scrollbar_visibility(mut self, visibility: ScrollBarVisibility) -> Self {
        self.scrollbar_visibility = visibility;
        self
    }

    /// Sets controlled single-column sort state (`sort-by`).
    pub fn sort_by(mut self, sort_by: TableV2SortBy) -> Self {
        self.sort_by = Some(sort_by);
        self
    }

    /// Sets initial uncontrolled single-column sort state.
    pub fn default_sort_by(mut self, sort_by: TableV2SortBy) -> Self {
        self.default_sort_by = Some(sort_by);
        self
    }

    /// Sets controlled multi-column sort map (`v-model:sort-state`).
    pub fn sort_state(mut self, state: BTreeMap<String, TableV2SortOrder>) -> Self {
        self.sort_state = Some(state);
        self
    }

    /// Sets initial uncontrolled multi-column sort map.
    pub fn default_sort_state(mut self, state: BTreeMap<String, TableV2SortOrder>) -> Self {
        self.default_sort_state = Some(state);
        self
    }

    /// Controls whether the table automatically reorders displayed indices on sort (default `true`).
    pub fn auto_sort(mut self, auto_sort: bool) -> Self {
        self.auto_sort = auto_sort;
        self
    }

    /// Registers a typed single-column sort callback.
    pub fn on_column_sort<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TableV2SortBy, &mut Tx) + 'static,
    ) -> Self {
        self.on_column_sort = Some(Rc::new(move |s, sb, tx| {
            f(s.downcast::<S>(), sb, tx);
        }));
        self
    }

    /// Registers a state-erased single-column sort callback.
    pub fn on_column_sort_any(
        mut self,
        f: impl Fn(TableV2SortBy, &mut Tx) + 'static,
    ) -> Self {
        self.on_column_sort = Some(Rc::new(move |_, sb, tx| f(sb, tx)));
        self
    }

    /// Registers a typed multi-column sort state callback.
    pub fn on_sort_state_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, BTreeMap<String, TableV2SortOrder>, &mut Tx) + 'static,
    ) -> Self {
        self.on_sort_state_change = Some(Rc::new(move |s, st, tx| {
            f(s.downcast::<S>(), st, tx);
        }));
        self
    }

    /// Registers a state-erased multi-column sort state callback.
    pub fn on_sort_state_change_any(
        mut self,
        f: impl Fn(BTreeMap<String, TableV2SortOrder>, &mut Tx) + 'static,
    ) -> Self {
        self.on_sort_state_change = Some(Rc::new(move |_, st, tx| f(st, tx)));
        self
    }

    /// Enables a built-in checkbox selection column (`CheckIndicator` + `SelectionModel`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Pins the built-in selection column (`Left` / `Right`).
    pub fn selection_fixed(mut self, dir: TableV2FixedDir) -> Self {
        self.selection_fixed = Some(dir);
        self
    }

    /// Sets the built-in selection column width (default `50.0`).
    pub fn selection_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.selection_width = width.max(36.0);
        }
        self
    }

    /// Restricts which rows can be selected via checkboxes.
    pub fn row_selectable(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.row_selectable = Some(Rc::new(f));
        self
    }

    /// Sets controlled selected row keys.
    pub fn selected_row_keys(mut self, keys: impl IntoIterator<Item = String>) -> Self {
        self.selected_row_keys = Some(keys.into_iter().collect());
        self
    }

    /// Sets initial uncontrolled selected row keys.
    pub fn default_selected_row_keys(mut self, keys: impl IntoIterator<Item = String>) -> Self {
        self.default_selected_row_keys = Some(keys.into_iter().collect());
        self
    }

    /// Registers a typed row selection change callback.
    pub fn on_selection_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |s, keys, tx| {
            f(s.downcast::<S>(), keys, tx);
        }));
        self
    }

    /// Registers a state-erased row selection change callback.
    pub fn on_selection_change_any(
        mut self,
        f: impl Fn(Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(move |_, keys, tx| f(keys, tx)));
        self
    }

    /// Specifies the column key that displays expand/collapse chevrons (`expand-column-key`).
    pub fn expand_column_key(mut self, col_key: impl Into<String>) -> Self {
        self.expand_column_key = Some(col_key.into());
        self
    }

    /// Sets controlled expanded row keys (`v-model:expanded-row-keys`).
    pub fn expanded_row_keys(mut self, keys: impl IntoIterator<Item = String>) -> Self {
        self.expanded_row_keys = Some(keys.into_iter().collect());
        self
    }

    /// Sets initial uncontrolled expanded row keys.
    pub fn default_expanded_row_keys(mut self, keys: impl IntoIterator<Item = String>) -> Self {
        self.default_expanded_row_keys = Some(keys.into_iter().collect());
        self
    }

    /// Enables hierarchical tree-data flattening (`tree-data.vue`, `detailed-view.vue`).
    pub fn children_fn(mut self, f: impl Fn(&T) -> Vec<T> + 'static) -> Self {
        self.children_fn = Some(Rc::new(f));
        self
    }

    /// Sets horizontal indentation per tree nesting depth (default `18.0`).
    pub fn expand_indent(mut self, indent: f32) -> Self {
        if indent.is_finite() {
            self.expand_indent = indent.max(0.0);
        }
        self
    }

    /// Supplies a flat-table expandable detail panel renderer (`Fn(&T, usize, &UiCtx) -> El`).
    pub fn expandable(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.expandable = Some(Rc::new(f));
        self
    }

    /// Sets the height of expanded detail panels on flat tables (default `120.0`).
    pub fn expand_row_height(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.expand_row_height = height.max(24.0);
        }
        self
    }

    /// Controls whether a row shows an active expand toggle.
    pub fn row_expandable(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.row_expandable = Some(Rc::new(f));
        self
    }

    /// Identifies tree child rows rendered as full-width detail panels (`detailed-view.vue`).
    pub fn is_detail_row(mut self, f: impl Fn(&T, usize) -> bool + 'static) -> Self {
        self.is_detail_row = Some(Rc::new(f));
        self
    }

    /// Renders full-width detail rows identified by [`Self::is_detail_row`].
    pub fn detail_renderer(mut self, f: impl Fn(&T, usize, &UiCtx) -> El + 'static) -> Self {
        self.detail_renderer = Some(Rc::new(f));
        self
    }

    /// Registers a typed single-row expand event callback.
    pub fn on_row_expand<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TableV2RowEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_row_expand = Some(Rc::new(move |s, ev, tx| {
            f(s.downcast::<S>(), ev, tx);
        }));
        self
    }

    /// Registers a typed expanded-keys-change callback.
    pub fn on_expanded_rows_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_expanded_rows_change = Some(Rc::new(move |s, keys, tx| {
            f(s.downcast::<S>(), keys, tx);
        }));
        self
    }

    /// Registers a typed column filter change callback.
    pub fn on_filter_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, Vec<String>, &mut Tx) + 'static,
    ) -> Self {
        self.on_filter_change = Some(Rc::new(move |s, col_key, vals, tx| {
            f(s.downcast::<S>(), col_key, vals, tx);
        }));
        self
    }

    /// Applies a declarative one-shot manual scroll command (`manual-scroll.vue`).
    pub fn manual_scroll(mut self, target: TableV2ScrollTarget) -> Self {
        self.manual_scroll = Some(target);
        self
    }

    /// Registers a typed scroll callback receiving [`TableV2ScrollEvent`].
    pub fn on_scroll<S: 'static>(
        mut self,
        f: impl Fn(&mut S, TableV2ScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |s, ev, tx| {
            f(s.downcast::<S>(), ev, tx);
        }));
        self
    }

    /// Registers a state-erased scroll callback receiving [`TableV2ScrollEvent`].
    pub fn on_scroll_any(
        mut self,
        f: impl Fn(TableV2ScrollEvent, &mut Tx) + 'static,
    ) -> Self {
        self.on_scroll = Some(Rc::new(move |_, ev, tx| f(ev, tx)));
        self
    }

    /// Registers a typed row-click callback.
    pub fn on_row_click<S: 'static>(
        mut self,
        f: impl Fn(&mut S, String, usize, &mut Tx) + 'static,
    ) -> Self {
        self.on_row_click = Some(Rc::new(move |s, rk, idx, tx| {
            f(s.downcast::<S>(), rk, idx, tx);
        }));
        self
    }

    /// Overrides the empty-state text (defaults lazily to `cx.locale().table.empty_text`).
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.empty_text = Some(text.into());
        self
    }

    /// Supplies a custom empty-state [`Slot`] (`#empty`).
    pub fn empty(mut self, slot: impl Into<Slot>) -> Self {
        self.empty_slot = Some(slot.into());
        self
    }

    /// Supplies a full-table overlay [`Slot`] (`#overlay`, e.g., loading spinner).
    pub fn overlay(mut self, slot: impl Into<Slot>) -> Self {
        self.overlay_slot = Some(slot.into());
        self
    }

    /// Registers a semantic part modifier targeting `part`.
    pub fn map_part(
        mut self,
        part: TableV2Part,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the virtualized Element Plus `TableV2` element tree.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let effective_size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = TableV2Metrics::from_size(theme, effective_size);
        let scope = cx.scope();
        let base_key = self.key.clone();
        let live_key = format!("{base_key}/live");
        let empty_text = self
            .empty_text
            .clone()
            .unwrap_or_else(|| cx.locale().table.empty_text.clone());

        // Read uncontrolled state without mutating store revision during build.
        let internal = cx.store().get_or_insert_with::<TableV2InternalState>(
            scope,
            &base_key,
            || TableV2InternalState {
                sort_by: self.default_sort_by.clone(),
                sort_state: self.default_sort_state.clone().unwrap_or_default(),
                selected_keys: self.default_selected_row_keys.clone().unwrap_or_default(),
                expanded_keys: self.default_expanded_row_keys.clone().unwrap_or_default(),
                ..TableV2InternalState::default()
            },
        );
        let live = cx
            .store()
            .get_or_insert_with::<TableV2LiveState>(scope, &live_key, TableV2LiveState::default);

        // Build effective column list (visible columns + optional built-in selection column).
        let mut eff_cols: Vec<TableV2Column<T>> = Vec::new();
        if self.selectable {
            eff_cols.push(TableV2Column::internal_selection(
                self.selection_width,
                self.selection_fixed,
            ));
        }
        for c in self.columns {
            if !c.hidden {
                eff_cols.push(c);
            }
        }
        live.ensure_cross_cols(eff_cols.len());

        // Resolve controlled vs uncontrolled state.
        let sort_by_controlled = self.sort_by.is_some();
        let active_sort_by = self.sort_by.clone().or_else(|| internal.sort_by.clone());
        let sort_state_controlled = self.sort_state.is_some();
        let active_sort_state = self
            .sort_state
            .clone()
            .unwrap_or_else(|| internal.sort_state.clone());
        let use_multi_sort = sort_state_controlled
            || !active_sort_state.is_empty()
            || self.on_sort_state_change.is_some();

        let sel_controlled = self.selected_row_keys.is_some();
        let active_selected = self
            .selected_row_keys
            .clone()
            .unwrap_or_else(|| internal.selected_keys.clone());
        let active_selected_set: BTreeSet<&str> =
            active_selected.iter().map(String::as_str).collect();

        let exp_controlled = self.expanded_row_keys.is_some();
        let active_expanded = self
            .expanded_row_keys
            .clone()
            .unwrap_or_else(|| internal.expanded_keys.clone());
        let active_expanded_set: BTreeSet<&str> =
            active_expanded.iter().map(String::as_str).collect();

        let active_filters = &internal.filters;

        // Partition columns into left / center / right panes.
        let mut left_indices = Vec::new();
        let mut center_indices = Vec::new();
        let mut right_indices = Vec::new();
        for (i, c) in eff_cols.iter().enumerate() {
            match c.fixed {
                Some(TableV2FixedDir::Left) => left_indices.push(i),
                Some(TableV2FixedDir::Right) => right_indices.push(i),
                None => center_indices.push(i),
            }
        }

        // Resolve column widths (honoring `flex_grow` when not overflowing `self.width`).
        let col_widths = resolve_column_widths(&eff_cols, self.width, self.fixed);
        let left_w: f32 = left_indices.iter().map(|&i| col_widths[i]).sum();
        let center_w: f32 = center_indices.iter().map(|&i| col_widths[i]).sum();
        let right_w: f32 = right_indices.iter().map(|&i| col_widths[i]).sum();
        let effective_table_w = self.width.max(0.0);
        let border_inset = if self.border { 2.0 } else { 0.0 };

        // Compute display order indices (zero-allocation Identity when unfiltered and unsorted).
        let data_slice = self.data.as_slice();
        let has_active_filter = active_filters.values().any(|vals| !vals.is_empty());
        let order_pairs: Vec<(usize, TableV2SortOrder)> = if self.auto_sort && use_multi_sort && !active_sort_state.is_empty() {
            active_sort_state
                .iter()
                .filter_map(|(k, &ord)| {
                    eff_cols
                        .iter()
                        .position(|c| c.key == *k)
                        .map(|idx| (idx, ord))
                })
                .collect()
        } else {
            Vec::new()
        };
        let single_sort_col: Option<(usize, bool)> = if self.auto_sort && order_pairs.is_empty() {
            active_sort_by.as_ref().and_then(|sb| {
                eff_cols
                    .iter()
                    .position(|c| c.key == sb.key)
                    .map(|ci| (ci, sb.order == TableV2SortOrder::Desc))
            })
        } else {
            None
        };
        let needs_sort = !order_pairs.is_empty() || single_sort_col.is_some();

        let display_order = if !has_active_filter && !needs_sort {
            DisplayOrder::Identity(data_slice.len())
        } else {
            let mut indices: Vec<usize> = if !has_active_filter {
                (0..data_slice.len()).collect()
            } else {
                (0..data_slice.len())
                    .filter(|&i| {
                        let row = &data_slice[i];
                        active_filters.iter().all(|(col_key, vals)| {
                            if vals.is_empty() {
                                return true;
                            }
                            eff_cols
                                .iter()
                                .find(|c| c.key == *col_key)
                                .is_none_or(|c| c.matches_filter(vals, row, i))
                        })
                    })
                    .collect()
            };
            if !order_pairs.is_empty() {
                indices.sort_by(|&a, &b| {
                    for &(ci, ord) in &order_pairs {
                        let c = eff_cols[ci].compare_rows(&data_slice[a], &data_slice[b], a, b);
                        let c = if ord == TableV2SortOrder::Desc {
                            c.reverse()
                        } else {
                            c
                        };
                        if c != Ordering::Equal {
                            return c;
                        }
                    }
                    Ordering::Equal
                });
            } else if let Some((ci, desc)) = single_sort_col {
                indices.sort_by(|&a, &b| {
                    let c = eff_cols[ci].compare_rows(&data_slice[a], &data_slice[b], a, b);
                    if desc { c.reverse() } else { c }
                });
            }
            DisplayOrder::Mapped(indices)
        };

        // Selectable keys for header select-all checkbox (evaluated lazily without cloning rows).
        let selectable_keys: Vec<String> = if self.selectable {
            (0..display_order.len())
                .map(|pos| display_order.get(pos))
                .filter(|&di| {
                    self.row_selectable
                        .as_ref()
                        .is_none_or(|f| f(&data_slice[di], di))
                })
                .map(|di| key_for(self.row_key.as_ref(), &data_slice[di], di))
                .collect()
        } else {
            Vec::new()
        };
        let all_selected = !selectable_keys.is_empty()
            && selectable_keys
                .iter()
                .all(|k| active_selected_set.contains(k.as_str()));
        let some_selected = !all_selected
            && selectable_keys
                .iter()
                .any(|k| active_selected_set.contains(k.as_str()));

        // Zero-copy handling: borrow root items directly from `data_slice` without cloning `T`.
        let mut tree_rows: Vec<(TreeRowItem<'_, T>, String, usize, bool, bool, bool)> = Vec::new();
        let is_tree_mode = self.children_fn.is_some();
        if let Some(children_fn) = self.children_fn.as_ref() {
            let rk_fn = self.row_key.as_ref();
            let det_fn = self.is_detail_row.as_ref();
            for pos in 0..display_order.len() {
                let di = display_order.get(pos);
                flatten_tree_item(
                    TreeRowItem::Borrowed(&data_slice[di]),
                    di,
                    0,
                    children_fn,
                    rk_fn,
                    det_fn,
                    &active_expanded_set,
                    &mut tree_rows,
                );
            }
        }

        let row_count = if is_tree_mode {
            tree_rows.len()
        } else {
            display_order.len()
        };

        // Compute header, sticky, footer, and body viewport heights.
        let total_header_h: f32 = self.header_heights.iter().copied().sum();
        let base_row_h = self.estimated_row_height.unwrap_or(self.row_height).max(16.0);
        let sticky_rows_h = (self.sticky_rows.len() as f32) * base_row_h;
        let footer_h = if self.footer.is_some() || self.footer_height > 0.0 {
            self.footer_height
        } else {
            0.0
        };
        let body_vp_h = (self.height - border_inset - total_header_h - sticky_rows_h - footer_h).max(0.0);

        // Determine uniform vs dynamic height virtualization.
        let has_flat_expand = self.expandable.is_some() && !active_expanded_set.is_empty();
        let use_dynamic_h =
            self.row_height_fn.is_some() || has_flat_expand || (is_tree_mode && self.detail_renderer.is_some());

        let prefix_sums: Option<Vec<f32>> = if use_dynamic_h {
            let mut heights = Vec::with_capacity(row_count);
            if is_tree_mode {
                for (row_idx, (item, _rk, _d, _hk, _ex, is_det)) in tree_rows.iter().enumerate() {
                    let h = if *is_det {
                        self.expand_row_height
                    } else if let Some(rh_fn) = &self.row_height_fn {
                        rh_fn(item.as_ref(), row_idx).max(16.0)
                    } else {
                        base_row_h
                    };
                    heights.push(h);
                }
            } else {
                for pos in 0..display_order.len() {
                    let di = display_order.get(pos);
                    let item = &data_slice[di];
                    let rk = key_for(self.row_key.as_ref(), item, di);
                    let mut h = if let Some(rh_fn) = &self.row_height_fn {
                        rh_fn(item, di).max(16.0)
                    } else {
                        base_row_h
                    };
                    if self.expandable.is_some() && active_expanded_set.contains(rk.as_str()) {
                        h += self.expand_row_height;
                    }
                    heights.push(h);
                }
            }
            Some(compute_prefix_sums(&heights))
        } else {
            None
        };

        // Handle declarative one-shot `manual_scroll` before window calculation so the target
        // window renders immediately on the very frame `seq` changes (no flash of row 0).
        let mut eff_scroll_top = internal.scroll_top.max(0.0);
        let mut eff_scroll_left = internal.scroll_left.max(0.0);
        let mut fire_manual: Option<(Option<f32>, Option<f32>, u64)> = None;
        if let Some(target) = self.manual_scroll
            && target.seq != live.last_manual_seq.get()
        {
            live.last_manual_seq.set(target.seq);
            live.pending_scroll_seq.set(target.seq);
            let target_y = if let Some(r_idx) = target.row {
                let clamped = r_idx.min(row_count.saturating_sub(1));
                Some(if let Some(pref) = &prefix_sums {
                    pref.get(clamped).copied().unwrap_or(0.0)
                } else {
                    (clamped as f32) * base_row_h
                })
            } else {
                target.top.map(|y| y.max(0.0))
            };
            if let Some(y) = target_y {
                let total_h = prefix_sums
                    .as_ref()
                    .and_then(|p| p.last().copied())
                    .unwrap_or((row_count as f32) * base_row_h);
                let max_y = (total_h - body_vp_h).max(0.0);
                eff_scroll_top = y.min(max_y);
                live.last_scroll_top.set(eff_scroll_top);
            }
            if let Some(x) = target.left {
                let max_x = (center_w - (effective_table_w - border_inset - left_w - right_w).max(0.0)).max(0.0);
                eff_scroll_left = x.max(0.0).min(max_x);
                live.last_scroll_left.set(eff_scroll_left);
            }
            cx.store().update_silent(scope, &base_key, TableV2InternalState::default, |st| {
                st.scroll_top = eff_scroll_top;
                st.scroll_left = eff_scroll_left;
            });
            fire_manual = Some((target.left.map(|_| eff_scroll_left), target_y.map(|_| eff_scroll_top), target.seq));
        }

        // Compute the `O(visible)` virtualization window.
        let win = if let Some(pref) = &prefix_sums {
            compute_virtual_window_prefix(pref, eff_scroll_top, body_vp_h, self.overscan)
        } else {
            compute_virtual_window_fixed(row_count, base_row_h, eff_scroll_top, body_vp_h, self.overscan)
        };

        // Sync live runtime metadata used by scroll handlers (zero store rev bumps).
        live.total_height.set(win.total_height);
        live.body_vp_h.set(body_vp_h);
        live.overscan.set(self.overscan);
        live.last_window.set((win.first_row, win.last_row));
        if let Some(pref) = &prefix_sums {
            live.fixed_row_h.set(None);
            *live.prefix_cache.borrow_mut() = pref.clone();
        } else {
            live.fixed_row_h.set(Some(base_row_h));
        }

        // Determine whether horizontal scrolling is needed inside the center pane.
        let center_avail_w = (effective_table_w - border_inset - left_w - right_w).max(0.0);
        let has_fixed_cols = !left_indices.is_empty() || !right_indices.is_empty();
        let has_h_scroll = center_w > center_avail_w + 0.5;
        let has_v_scroll = win.total_height > body_vp_h + 0.5 && row_count > 0;

        // Configure dual-axis OverlayScrollbar.
        let sb_key = format!("{base_key}/sb");
        let v_vp_key = format!("{base_key}/v-vp");
        let h_vp_key = format!("{base_key}/h-vp");
        let hdr_h_vp_key = format!("{base_key}/hdr-h-vp");
        let sticky_h_vp_key = format!("{base_key}/sticky-h-vp");
        let sb_handles = get_or_init_overlay_scrollbar_handles(cx.store(), scope, &sb_key);
        let sb_style = OverlayScrollBarStyle::table_virtual(theme);
        sb_handles.configure(ScrollBarConfig {
            visibility: self.scrollbar_visibility,
            allow_v: has_v_scroll,
            allow_h: has_h_scroll,
            split_axes: true,
            gutter_h: false,
            insets: OverlayScrollBarInsets {
                top: total_header_h + sticky_rows_h,
                bottom: footer_h,
                left: left_w,
                right: right_w,
            },
            style: sb_style,
        });

        let has_rowspan = eff_cols.iter().any(|c| c.row_span.is_some());
        let has_multi_header = self.header_heights.len() > 1;
        let hover_col_bg = theme.components.table_row_hover_bg_color;
        let rctx = RenderCtx {
            cx,
            theme,
            metrics,
            base_key: &base_key,
            scope,
            eff_cols: &eff_cols,
            col_widths: &col_widths,
            base_row_h,
            expand_row_height: self.expand_row_height,
            expand_indent: self.expand_indent,
            stripe: self.stripe,
            border: self.border,
            cross_hover: self.cross_hover,
            hover_col_bg,
            live: &live,
            active_sort_by: active_sort_by.as_ref(),
            active_sort_state: &active_sort_state,
            use_multi_sort,
            sort_by_controlled,
            sort_state_controlled,
            on_column_sort: self.on_column_sort.as_ref(),
            on_sort_state_change: self.on_sort_state_change.as_ref(),
            active_selected: &active_selected,
            active_selected_set: &active_selected_set,
            selectable_keys: &selectable_keys,
            all_selected,
            some_selected,
            sel_controlled,
            row_selectable: self.row_selectable.as_ref(),
            on_selection_change: self.on_selection_change.as_ref(),
            expand_column_key: self.expand_column_key.as_deref(),
            active_expanded: &active_expanded,
            exp_controlled,
            expandable: self.expandable.as_ref(),
            detail_renderer: self.detail_renderer.as_ref(),
            on_row_expand: self.on_row_expand.as_ref(),
            on_expanded_rows_change: self.on_expanded_rows_change.as_ref(),
            active_filters,
            open_filter_col: internal.open_filter_col.as_deref(),
            draft_filter_values: &internal.draft_filter_values,
            on_filter_change: self.on_filter_change.as_ref(),
            row_class: self.row_class.as_ref(),
            row_class_style: self.row_class_style.as_ref(),
            row_bg: self.row_bg.as_ref(),
            sticky_row_bg: self.sticky_row_bg,
            on_row_click: self.on_row_click.as_ref(),
            header_heights: &self.header_heights,
            header_groups: &self.header_groups,
            header_group_title: self.header_group_title.as_ref(),
            header_row_style: self.header_row_style.as_ref(),
            has_multi_header,
            row_key_fn: self.row_key.as_ref(),
            parts: &self.parts,
        };

        // 1. Sticky Header Block (left + horizontally-synced center + right).
        let hdr_block = build_header_block(
            &rctx,
            &left_indices,
            &center_indices,
            &right_indices,
            left_w,
            center_w,
            right_w,
            &hdr_h_vp_key,
        );

        // 2. Sticky Rows Block (`fixed-data`) pinned below header.
        let sticky_block = (!self.sticky_rows.is_empty()).then(|| {
            build_sticky_block(
                &rctx,
                &self.sticky_rows,
                &left_indices,
                &center_indices,
                &right_indices,
                left_w,
                center_w,
                right_w,
                &sticky_h_vp_key,
            )
        });

        // 3. Body Area: Empty state OR virtualized `O(visible)` panes inside a single vertical viewport.
        let body_area = if row_count == 0 {
            let empty_inner = match self.empty_slot {
                Some(slot) => slot.render_styled(cx, theme.font_base(), theme.text_color_secondary),
                None => text(empty_text)
                    .font(theme.font_base())
                    .color(theme.text_color_secondary),
            };
            let mut empty_el = el()
                .key(format!("{base_key}/empty"))
                .w_full()
                .h(body_vp_h.max(EMPTY_MIN_HEIGHT))
                .center()
                .fill(theme.bg_color)
                .child(empty_inner);
            empty_el = self.parts.apply_part(TableV2Part::Empty, empty_el, theme);
            empty_el
        } else {
            let build_pane_body = |pane_indices: &[usize], pane_w: f32, pane_tag: &str, include_detail_in_pane: bool| -> El {
                let mut rows_col = col()
                    .w(pane_w)
                    .shrink_by(0.0);
                // Top spacer (virtualized offset above `first_row`).
                if win.top_spacer > 0.0 {
                    rows_col = rows_col.child(
                        el().key(format!("{base_key}/spacer-top/{pane_tag}"))
                            .w(pane_w)
                            .h(win.top_spacer)
                            .shrink_by(0.0),
                    );
                }

                // Materialize ONLY `[win.first_row..win.last_row]` rows — TRUE O(visible)!
                for vis_idx in win.first_row..win.last_row {
                    let row_h = if let Some(pref) = &prefix_sums {
                        (pref[vis_idx + 1] - pref[vis_idx]).max(1.0)
                    } else {
                        base_row_h
                    };
                    if is_tree_mode {
                        let (item, rk, depth, has_kids, is_exp, is_det) = &tree_rows[vis_idx];
                        let el_row = build_data_row(
                            &rctx,
                            pane_indices,
                            item.as_ref(),
                            vis_idx,
                            rk,
                            *depth,
                            *has_kids,
                            *is_exp,
                            *is_det,
                            row_h,
                            pane_w,
                            pane_tag,
                            include_detail_in_pane,
                        );
                        rows_col = rows_col.child(el_row);
                    } else {
                        let di = display_order.get(vis_idx);
                        let item = &data_slice[di];
                        let rk = key_for(self.row_key.as_ref(), item, di);
                        let is_exp =
                            self.expandable.is_some() && active_expanded_set.contains(rk.as_str());
                        let can_exp = self.expandable.is_some()
                            && self.row_expandable.as_ref().is_none_or(|f| f(item, di));
                        let el_row = build_data_row(
                            &rctx,
                            pane_indices,
                            item,
                            di,
                            &rk,
                            0,
                            can_exp,
                            is_exp,
                            false,
                            if is_exp {
                                (row_h - self.expand_row_height).max(16.0)
                            } else {
                                row_h
                            },
                            pane_w,
                            pane_tag,
                            include_detail_in_pane,
                        );
                        rows_col = rows_col.child(el_row);
                    }
                }

                // Bottom spacer (virtualized offset below `last_row`).
                if win.bottom_spacer > 0.0 {
                    rows_col = rows_col.child(
                        el().key(format!("{base_key}/spacer-bot/{pane_tag}"))
                            .w(pane_w)
                            .h(win.bottom_spacer)
                            .shrink_by(0.0),
                    );
                }

                if !has_rowspan {
                    return rows_col;
                }

                // Rowspan overlay layer painted after all rows in this pane so spanned cells
                // cleanly cover subsequent rows without background bleed.
                let mut pane_wrap = el()
                    .w(pane_w)
                    .h(win.total_height)
                    .shrink_by(0.0)
                    .child(rows_col);

                let lookback = win.first_row.saturating_sub(16);
                let mut x_acc = 0.0_f32;
                for &ci in pane_indices {
                    let c_w = col_widths[ci];
                    if let Some(rs_fn) = &eff_cols[ci].row_span {
                        let col_def = &eff_cols[ci];
                        for r_idx in lookback..win.last_row {
                            let (item_ref, di, rk) = if is_tree_mode {
                                let (it, key_s, _, _, _, is_det) = &tree_rows[r_idx];
                                if *is_det {
                                    continue;
                                }
                                (it.as_ref(), r_idx, key_s.clone())
                            } else {
                                let di = display_order.get(r_idx);
                                let it = &data_slice[di];
                                (it, di, key_for(self.row_key.as_ref(), it, di))
                            };
                            let span = rs_fn(item_ref, di);
                            if span <= 1 {
                                continue;
                            }
                            let end_idx = (r_idx + span).min(row_count);
                            if end_idx <= win.first_row {
                                continue;
                            }
                            let (y0, y1) = if let Some(pref) = &prefix_sums {
                                (pref[r_idx], pref[end_idx])
                            } else {
                                (r_idx as f32 * base_row_h, end_idx as f32 * base_row_h)
                            };
                            let span_h = (y1 - y0).max(1.0);
                            let bg = col_def
                                .span_bg
                                .as_ref()
                                .and_then(|f| f(item_ref, di, theme))
                                .unwrap_or(theme.primary.light_7);
                            let span_cell = build_cell_inner(
                                &rctx,
                                col_def,
                                ci,
                                item_ref,
                                di,
                                &rk,
                                0,
                                false,
                                false,
                                c_w,
                                span_h,
                                bg,
                                pane_tag,
                                true,
                            )
                            .key(format!("{base_key}/rspan/{rk}/{pane_tag}/{}", col_def.key))
                            .absolute(x_acc, y0);
                            pane_wrap = pane_wrap.child(span_cell);
                        }
                    }
                    x_acc += c_w;
                }
                pane_wrap
            };

            let include_detail_in_left = !left_indices.is_empty();
            let include_detail_in_center = left_indices.is_empty();

            let center_body = build_pane_body(&center_indices, center_w, "c", include_detail_in_center);

            let h_sync = Rc::clone(&sb_handles);
            let live_h = live.clone();
            let hdr_h_key = hdr_h_vp_key.clone();
            let sticky_h_key = sticky_h_vp_key.clone();
            let has_sticky = sticky_block.is_some();
            let on_scroll_h = self.on_scroll.clone();
            let center_vp = el()
                .key(h_vp_key.clone())
                .grow(1.0)
                .min_w(0.0)
                .scroll_x()
                .chain_scroll_offset(move |pos: ScrollPos| {
                    h_sync.sync_h(pos);
                    live_h.update_shadows(pos);
                })
                .chain_scroll_offset_handler({
                    let live_hs = live.clone();
                    let store_hs = cx.store().clone();
                    let scope_hs = scope.to_owned();
                    let bk_hs = base_key.clone();
                    move |s: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
                        let next_x = pos.offset[0].max(0.0);
                        let prev_x = live_hs.last_scroll_left.replace(next_x);
                        let cur_y = live_hs.last_scroll_top.get();
                        tx.scroll_bar_to(&hdr_h_key, next_x, 0.0);
                        if has_sticky {
                            tx.scroll_bar_to(&sticky_h_key, next_x, 0.0);
                        }
                        if (next_x - prev_x).abs() > 0.5 {
                            store_hs.update_silent(&scope_hs, &bk_hs, TableV2InternalState::default, |st| {
                                st.scroll_left = next_x;
                            });
                            if let Some(cb) = &on_scroll_h {
                                cb(
                                    s,
                                    TableV2ScrollEvent {
                                        scroll_left: next_x,
                                        scroll_top: cur_y,
                                        x_backward: next_x < prev_x,
                                        y_backward: false,
                                    },
                                    tx,
                                );
                                return;
                            }
                        }
                        tx.live_only();
                    }
                })
                .child(center_body);

            let mut panes_row = row().w_full().min_w(0.0).items_start();
            if !left_indices.is_empty() {
                panes_row = panes_row.child(
                    col()
                        .key(format!("{base_key}/pane-left"))
                        .w(left_w)
                        .shrink_by(0.0)
                        .fill(theme.bg_color)
                        .child(build_pane_body(&left_indices, left_w, "l", include_detail_in_left)),
                );
            }
            panes_row = panes_row.child(center_vp);
            if !right_indices.is_empty() {
                panes_row = panes_row.child(
                    col()
                        .key(format!("{base_key}/pane-right"))
                        .w(right_w)
                        .shrink_by(0.0)
                        .fill(theme.bg_color)
                        .child(build_pane_body(&right_indices, right_w, "r", false)),
                );
            }

            let v_sync = Rc::clone(&sb_handles);
            let live_vs = live.clone();
            let store_vs = cx.store().clone();
            let scope_vs = scope.to_owned();
            let bk_vs = base_key.clone();
            let on_scroll_v = self.on_scroll.clone();

            let v_vp = col()
                .key(v_vp_key.clone())
                .w_full()
                .h(body_vp_h)
                .min_w(0.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .chain_scroll_offset(move |pos: ScrollPos| {
                    v_sync.sync_v(pos);
                })
                .chain_scroll_offset_handler(move |s: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
                    let next_y = pos.offset[1].max(0.0);
                    let prev_y = live_vs.last_scroll_top.replace(next_y);
                    let cur_x = live_vs.last_scroll_left.get();
                    let next_win = live_vs.compute_window_for(next_y);
                    let prev_win = live_vs.last_window.get();
                    let win_changed = (next_win.first_row, next_win.last_row) != prev_win;

                    if win_changed {
                        live_vs.last_window.set((next_win.first_row, next_win.last_row));
                        store_vs.update(&scope_vs, &bk_vs, TableV2InternalState::default, |st| {
                            st.scroll_top = next_y;
                        });
                    } else if (next_y - prev_y).abs() > 0.5 {
                        store_vs.update_silent(&scope_vs, &bk_vs, TableV2InternalState::default, |st| {
                            st.scroll_top = next_y;
                        });
                    }

                    if let Some(cb) = &on_scroll_v
                        && (next_y - prev_y).abs() > 0.5
                    {
                        cb(
                            s,
                            TableV2ScrollEvent {
                                scroll_left: cur_x,
                                scroll_top: next_y,
                                x_backward: false,
                                y_backward: next_y < prev_y,
                            },
                            tx,
                        );
                        if !win_changed {
                            return;
                        }
                    }

                    if !win_changed {
                        tx.live_only();
                    }
                })
                .child(panes_row);

            self.parts.apply_part(TableV2Part::Body, v_vp, theme)
        };

        // 4. Optional Footer Block.
        let footer_el = (footer_h > 0.0).then(|| {
            let content = self
                .footer
                .map(|sl| sl.render_styled(cx, theme.font_base(), theme.text_color_regular));
            let mut f = row()
                .key(format!("{base_key}/footer"))
                .w_full()
                .h(footer_h)
                .shrink_by(0.0)
                .fill(theme.fill_color_lighter)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                .border_layout()
                .center_y();
            if let Some(c) = content {
                f = f.child(c);
            }
            self.parts.apply_part(TableV2Part::Footer, f, theme)
        });

        // 5. Root Assembly + Fixed-Column Shadows + Dual-Axis OverlayScrollbar + Overlay Slot.
        let h_hov = Rc::clone(&sb_handles);
        let live_leave = live.clone();
        let cross_on = self.cross_hover;
        let mut root = col()
            .key(base_key.clone())
            .role("table")
            .w(effective_table_w.max(if has_fixed_cols { left_w + right_w } else { 0.0 }))
            .h(self.height)
            .min_w(0.0)
            .min_h(0.0)
            .clip_x()
            .clip_y()
            .fill(theme.bg_color)
            .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                tx.live_only();
                h_hov.set_area_hovered(inside);
                if cross_on && !inside {
                    live_leave.set_hover_col(None, Color::TRANSPARENT);
                }
            })
            .child(hdr_block);

        if self.border {
            root = root.border(1.0, theme.border_color_lighter).border_layout();
        }
        if let Some(sb) = sticky_block {
            root = root.child(sb);
        }
        root = root.child(body_area);
        if let Some(f) = footer_el {
            root = root.child(f);
        }

        // Fixed-column soft scroll shadows (`Live<f32>` opacity, 0 view rebuilds).
        if has_fixed_cols {
            let sh_color = if theme.dark {
                rgba(0, 0, 0, 0.45)
            } else {
                rgba(0, 0, 0, 0.12)
            };
            let clear = Color::TRANSPARENT;
            if !left_indices.is_empty() {
                root = root.child(
                    el().key(format!("{base_key}/fixed-shadow-l"))
                        .pin(Some(left_w), Some(0.0), None, Some(footer_h))
                        .w(FIXED_SHADOW_WIDTH)
                        .linear_gradient(3.0 * FRAC_PI_2, [(0.0, clear), (1.0, sh_color)])
                        .live_opacity(live.left_shadow.smooth_with(Anim::INSTANT))
                        .inert()
                        .a11y_hidden(),
                );
            }
            if !right_indices.is_empty() {
                root = root.child(
                    el().key(format!("{base_key}/fixed-shadow-r"))
                        .pin(None, Some(0.0), Some(right_w), Some(footer_h))
                        .w(FIXED_SHADOW_WIDTH)
                        .linear_gradient(FRAC_PI_2, [(0.0, clear), (1.0, sh_color)])
                        .live_opacity(live.right_shadow.smooth_with(Anim::INSTANT))
                        .inert()
                        .a11y_hidden(),
                );
            }
        }

        // Dual-axis OverlayScrollbar tracks.
        if has_v_scroll {
            root = root.child(build_overlay_scrollbar_track(
                Rc::clone(&sb_handles),
                1,
                &base_key,
                v_vp_key.clone(),
                self.scrollbar_visibility,
                sb_style,
            ));
        }
        if has_h_scroll {
            root = root.child(build_overlay_scrollbar_track(
                sb_handles,
                0,
                &base_key,
                h_vp_key.clone(),
                self.scrollbar_visibility,
                sb_style,
            ));
        }

        // One-shot imperative viewport scroll sentinel for `manual_scroll`.
        if let Some((opt_x, opt_y, seq)) = fire_manual {
            let live_m = live.clone();
            let v_key = v_vp_key;
            let h_key = h_vp_key;
            let hdr_k = hdr_h_vp_key;
            let stk_k = sticky_h_vp_key;
            root = root.child(
                el().key(format!("{base_key}/manual-scroll-{seq}"))
                    .pin(Some(0.0), Some(0.0), None, None)
                    .size(1.0, 1.0)
                    .opacity(0.0)
                    .inert()
                    .a11y_hidden()
                    .on_layout_any(move |_, tx: &mut Tx| {
                        tx.live_only();
                        if live_m.pending_scroll_seq.get() != seq {
                            return;
                        }
                        live_m.pending_scroll_seq.set(0);
                        if let Some(y) = opt_y {
                            tx.scroll_to_y(&v_key, y);
                        }
                        if let Some(x) = opt_x {
                            tx.scroll_to_x(&h_key, x);
                            tx.scroll_bar_to(&hdr_k, x, 0.0);
                            tx.scroll_bar_to(&stk_k, x, 0.0);
                        }
                    }),
            );
        }

        // Optional full-bounds overlay slot (`#overlay`, e.g., loading spinner mask).
        if let Some(ov_slot) = self.overlay_slot {
            let ov_inner = ov_slot.render_styled(cx, theme.font_base(), theme.text_color_primary);
            let mut ov = el()
                .key(format!("{base_key}/overlay"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .fill(theme.bg_color.alpha(0.90))
                .child(ov_inner);
            ov = self.parts.apply_part(TableV2Part::Overlay, ov, theme);
            root = root.child(ov);
        }

        self.parts.apply_part(TableV2Part::Root, root, theme)
    }
}

fn key_for<T: 'static>(rk_fn: Option<&TableV2RowKeyFn<T>>, row: &T, idx: usize) -> String {
    rk_fn.map_or_else(|| idx.to_string(), |f| f(row, idx))
}

#[allow(clippy::too_many_arguments)]
fn flatten_tree_item<'a, T: 'static>(
    item: TreeRowItem<'a, T>,
    data_idx: usize,
    depth: usize,
    children_fn: &TableV2ChildrenFn<T>,
    rk_fn: Option<&TableV2RowKeyFn<T>>,
    det_fn: Option<&TableV2DetailPredFn<T>>,
    expanded: &BTreeSet<&str>,
    out: &mut Vec<(TreeRowItem<'a, T>, String, usize, bool, bool, bool)>,
) {
    let rk = key_for(rk_fn, item.as_ref(), data_idx);
    let kids = children_fn(item.as_ref());
    let has_kids = !kids.is_empty();
    let is_exp = has_kids && expanded.contains(rk.as_str());
    let is_det = det_fn.is_some_and(|pred| pred(item.as_ref(), data_idx));
    out.push((item, rk, depth, has_kids, is_exp, is_det));
    if is_exp {
        for (ci, child) in kids.into_iter().enumerate() {
            flatten_tree_item(
                TreeRowItem::Owned(child),
                data_idx.saturating_mul(1000).saturating_add(ci + 1),
                depth + 1,
                children_fn,
                rk_fn,
                det_fn,
                expanded,
                out,
            );
        }
    }
}

fn resolve_column_widths<T: 'static>(
    cols: &[TableV2Column<T>],
    table_width: f32,
    fixed: bool,
) -> Vec<f32> {
    let mut widths: Vec<f32> = cols.iter().map(|c| c.width).collect();
    if fixed || cols.is_empty() || table_width <= 0.0 {
        return widths;
    }
    let sum: f32 = widths.iter().copied().sum();
    let spare = table_width - sum;
    if spare <= 0.5 {
        return widths;
    }
    let grow_sum: f32 = cols.iter().map(|c| c.flex_grow).sum();
    if grow_sum > 0.0 {
        for (i, c) in cols.iter().enumerate() {
            if c.flex_grow > 0.0 {
                let mut next = widths[i] + spare * (c.flex_grow / grow_sum);
                if let Some(max_w) = c.max_width {
                    next = next.min(max_w);
                }
                widths[i] = next.max(c.min_width);
            }
        }
    }
    widths
}

struct RenderCtx<'a, T: 'static> {
    cx: &'a UiCtx,
    theme: &'a ElTheme,
    metrics: TableV2Metrics,
    base_key: &'a str,
    scope: &'a str,
    eff_cols: &'a [TableV2Column<T>],
    col_widths: &'a [f32],
    base_row_h: f32,
    expand_row_height: f32,
    expand_indent: f32,
    stripe: bool,
    border: bool,
    cross_hover: bool,
    hover_col_bg: Color,
    live: &'a TableV2LiveState,
    active_sort_by: Option<&'a TableV2SortBy>,
    active_sort_state: &'a BTreeMap<String, TableV2SortOrder>,
    use_multi_sort: bool,
    sort_by_controlled: bool,
    sort_state_controlled: bool,
    on_column_sort: Option<&'a TableV2SortChangeFn>,
    on_sort_state_change: Option<&'a TableV2SortStateChangeFn>,
    active_selected: &'a [String],
    active_selected_set: &'a BTreeSet<&'a str>,
    selectable_keys: &'a [String],
    all_selected: bool,
    some_selected: bool,
    sel_controlled: bool,
    row_selectable: Option<&'a TableV2SelectableFn<T>>,
    on_selection_change: Option<&'a TableV2SelectionChangeFn>,
    expand_column_key: Option<&'a str>,
    active_expanded: &'a [String],
    exp_controlled: bool,
    expandable: Option<&'a TableV2ExpandRenderFn<T>>,
    detail_renderer: Option<&'a TableV2ExpandRenderFn<T>>,
    on_row_expand: Option<&'a TableV2RowExpandFn>,
    on_expanded_rows_change: Option<&'a TableV2ExpandedRowsChangeFn>,
    active_filters: &'a BTreeMap<String, Vec<String>>,
    open_filter_col: Option<&'a str>,
    draft_filter_values: &'a [String],
    on_filter_change: Option<&'a TableV2FilterChangeFn>,
    row_class: Option<&'a TableV2RowClassFn<T>>,
    row_class_style: Option<&'a TableV2RowClassStyleFn>,
    row_bg: Option<&'a TableV2RowBgFn<T>>,
    sticky_row_bg: Option<Color>,
    on_row_click: Option<&'a TableV2RowClickFn>,
    header_heights: &'a [f32],
    header_groups: &'a [Vec<TableV2HeaderGroup>],
    header_group_title: Option<&'a TableV2HeaderGroupTitleFn>,
    header_row_style: Option<&'a TableV2HeaderStyleFn>,
    has_multi_header: bool,
    row_key_fn: Option<&'a TableV2RowKeyFn<T>>,
    parts: &'a PartModifiers<TableV2Part>,
}

#[allow(clippy::too_many_arguments)]
fn build_header_block<T: 'static>(
    rcx: &RenderCtx<'_, T>,
    left_indices: &[usize],
    center_indices: &[usize],
    right_indices: &[usize],
    left_w: f32,
    center_w: f32,
    right_w: f32,
    hdr_h_vp_key: &str,
) -> El {
    let mut left_col = col().w(left_w).shrink_by(0.0);
    let mut center_col = col().w(center_w).shrink_by(0.0);
    let mut right_col = col().w(right_w).shrink_by(0.0);

    let last_idx = rcx.header_heights.len().saturating_sub(1);
    for (h_idx, &h_height) in rcx.header_heights.iter().enumerate() {
        let is_group_row = rcx.has_multi_header && h_idx < last_idx;
        let groups = rcx.header_groups.get(h_idx).map(Vec::as_slice);
        if !left_indices.is_empty() {
            left_col = left_col.child(build_header_row(
                rcx,
                left_indices,
                left_w,
                h_idx,
                h_height,
                is_group_row,
                groups,
                "l",
            ));
        }
        center_col = center_col.child(build_header_row(
            rcx,
            center_indices,
            center_w,
            h_idx,
            h_height,
            is_group_row,
            groups,
            "c",
        ));
        if !right_indices.is_empty() {
            right_col = right_col.child(build_header_row(
                rcx,
                right_indices,
                right_w,
                h_idx,
                h_height,
                is_group_row,
                groups,
                "r",
            ));
        }
    }

    let mut hdr = row()
        .key(format!("{}/hdr-wrap", rcx.base_key))
        .w_full()
        .min_w(0.0)
        .shrink_by(0.0)
        .fill(rcx.theme.components.table_header_bg_color);
    if !left_indices.is_empty() {
        hdr = hdr.child(left_col);
    }
    hdr = hdr.child(
        el().key(hdr_h_vp_key.to_owned())
            .grow(1.0)
            .min_w(0.0)
            .scroll_x()
            .child(center_col),
    );
    if !right_indices.is_empty() {
        hdr = hdr.child(right_col);
    }
    rcx.parts.apply_part(TableV2Part::Header, hdr, rcx.theme)
}

#[allow(clippy::too_many_arguments)]
fn build_header_row<T: 'static>(
    rcx: &RenderCtx<'_, T>,
    pane_indices: &[usize],
    pane_w: f32,
    h_idx: usize,
    h_height: f32,
    is_group_row: bool,
    groups: Option<&[TableV2HeaderGroup]>,
    pane_tag: &str,
) -> El {
    let theme = rcx.theme;
    let custom_colors = rcx.header_row_style.and_then(|f| f(h_idx, theme));
    let bg = custom_colors
        .map(|c| c.0)
        .unwrap_or(theme.components.table_header_bg_color);
    let fg = custom_colors
        .map(|c| c.1)
        .unwrap_or(theme.text_color_secondary);

    let mut hr = row()
        .key(format!("{}/hdr-row/{h_idx}/{pane_tag}", rcx.base_key))
        .role("row")
        .w(pane_w)
        .h(h_height)
        .shrink_by(0.0)
        .fill(bg)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .border_layout();

    if is_group_row {
        let mut cursor = 0usize;
        if let Some(gs) = groups {
            let mut g_i = 0usize;
            for g in gs {
                if cursor >= pane_indices.len() {
                    break;
                }
                let take = g.span.min(pane_indices.len() - cursor);
                let span_w: f32 = pane_indices[cursor..cursor + take]
                    .iter()
                    .map(|&ci| rcx.col_widths[ci])
                    .sum();
                let show_r = rcx.border && cursor + take < pane_indices.len();
                let g_title = rcx
                    .header_group_title
                    .map_or_else(|| g.title.clone(), |f| f(h_idx, span_w));
                let g_cell = row()
                    .key(format!(
                        "{}/hdr-grp/{h_idx}/{pane_tag}/{g_i}",
                        rcx.base_key
                    ))
                    .role("columnheader")
                    .w(span_w)
                    .h(h_height)
                    .shrink_by(0.0)
                    .px(if h_idx == 1 { 4.0 } else { rcx.metrics.cell_px })
                    .center()
                    .border_sides(
                        [0.0, if show_r { 1.0 } else { 0.0 }, 0.0, 0.0],
                        theme.border_color_lighter,
                    )
                    .border_layout()
                    .child(
                        text(g_title)
                            .w_full()
                            .min_w(0.0)
                            .font(TextStyle::new(rcx.metrics.font_size, 700.0).lh(rcx.metrics.line_height))
                            .color(fg)
                            .align(Align::Center)
                            .wrap(),
                    );
                hr = hr.child(g_cell);
                cursor += take;
                g_i += 1;
            }
        }
        // Fill any remaining pane width if groups stopped early.
        if cursor < pane_indices.len() {
            let rem_w: f32 = pane_indices[cursor..].iter().map(|&ci| rcx.col_widths[ci]).sum();
            let title = if groups.is_none() {
                format!("Group {}", h_idx + 1)
            } else {
                String::new()
            };
            hr = hr.child(
                row()
                    .w(rem_w)
                    .h(h_height)
                    .shrink_by(0.0)
                    .center()
                    .child(
                        text(title)
                            .font(TextStyle::new(rcx.metrics.font_size, 700.0).lh(rcx.metrics.line_height))
                            .color(fg),
                    ),
            );
        }
    } else {
        for &ci in pane_indices {
            let col_def = &rcx.eff_cols[ci];
            let cw = rcx.col_widths[ci];
            let mut hcell = row()
                .key(format!(
                    "{}/hdr-cell/{h_idx}/{pane_tag}/{}",
                    rcx.base_key, col_def.key
                ))
                .role("columnheader")
                .w(cw)
                .h(h_height)
                .shrink_by(0.0)
                .px(rcx.metrics.cell_px)
                .center_y()
                .fill(bg);
            hcell = apply_align(hcell, col_def.effective_header_align());

            match col_def.kind {
                TableV2ColKind::Selection => {
                    let cb_state =
                        CheckIndicatorState::from_flags(rcx.all_selected, rcx.some_selected);
                    let disabled = rcx.selectable_keys.is_empty();
                    let cb = CheckIndicator::new(cb_state)
                        .compact(rcx.metrics.check_compact)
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
                        let bk = rcx.base_key.to_owned();
                        let vis_keys = rcx.selectable_keys.to_vec();
                        let cur_sel = rcx.active_selected.to_vec();
                        let all_sel = rcx.all_selected;
                        let controlled = rcx.sel_controlled;
                        let cb_fn = rcx.on_selection_change.cloned();
                        trig = trig
                            .cursor(Cursor::Pointer)
                            .on_press(TxHandler::from_erased(move |s, tx| {
                                let mut next = cur_sel.clone();
                                if all_sel {
                                    next.retain(|k| !vis_keys.contains(k));
                                } else {
                                    for k in &vis_keys {
                                        if !next.contains(k) {
                                            next.push(k.clone());
                                        }
                                    }
                                }
                                if !controlled {
                                    store.update(
                                        &scope,
                                        &bk,
                                        TableV2InternalState::default,
                                        |st| {
                                            if all_sel {
                                                st.selection_model.clear();
                                            } else {
                                                st.selection_model.select_all(vis_keys.len(), |_| false);
                                            }
                                            st.selected_keys = next.clone();
                                        },
                                    );
                                }
                                if let Some(f) = &cb_fn {
                                    f(s, next, tx);
                                }
                            }));
                    }
                    hcell = hcell.child(trig);
                }
                TableV2ColKind::Data => {
                    let active_dir = if rcx.use_multi_sort {
                        rcx.active_sort_state.get(&col_def.key).copied()
                    } else {
                        rcx.active_sort_by
                            .filter(|sb| sb.key == col_def.key)
                            .map(|sb| sb.order)
                    };
                    let lbl_color = if active_dir.is_some() {
                        theme.primary.base
                    } else {
                        fg
                    };

                    let label_node = if let Some(hr_fn) = &col_def.header_render {
                        let h_cx = rcx
                            .cx
                            .with_scope(&format!("{}/hdr/{}", rcx.base_key, col_def.key));
                        hr_fn(&col_def.title, &h_cx)
                    } else {
                        text(col_def.title.clone())
                            .font(
                                TextStyle::new(rcx.metrics.font_size, 700.0)
                                    .lh(rcx.metrics.line_height),
                            )
                            .color(lbl_color)
                            .truncate()
                            .shrink_by(0.0)
                            .clip_x()
                    };

                    if col_def.sortable {
                        let up_c = if active_dir == Some(TableV2SortOrder::Asc) {
                            theme.primary.base
                        } else {
                            theme.text_color_placeholder
                        };
                        let dn_c = if active_dir == Some(TableV2SortOrder::Desc) {
                            theme.primary.base
                        } else {
                            theme.text_color_placeholder
                        };
                        let mut carets = col()
                            .w(14.0)
                            .shrink_by(0.0)
                            .center()
                            .child(
                                ElIcon::new(&CARET_TOP)
                                    .size(HEADER_SORT_ICON_SIZE)
                                    .color(up_c)
                                    .build(rcx.cx),
                            )
                            .child(
                                ElIcon::new(&CARET_BOTTOM)
                                    .size(HEADER_SORT_ICON_SIZE)
                                    .color(dn_c)
                                    .build(rcx.cx),
                            );
                        if active_dir.is_none() {
                            let sort_live = rcx.live.sort_hover_live(&col_def.key);
                            carets = carets.live_opacity(sort_live.smooth_with(Anim::INSTANT));
                            let sort_live_h = sort_live;
                            hcell = hcell.on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                                tx.live_only();
                                sort_live_h.snap(if inside { 0.6 } else { 0.0 });
                            });
                        }

                        let store = rcx.cx.store().clone();
                        let scope = rcx.scope.to_owned();
                        let bk = rcx.base_key.to_owned();
                        let ck = col_def.key.clone();
                        let use_multi = rcx.use_multi_sort;
                        let sb_ctrl = rcx.sort_by_controlled;
                        let ss_ctrl = rcx.sort_state_controlled;
                        let cur_state = rcx.active_sort_state.clone();
                        let cb_single = rcx.on_column_sort.cloned();
                        let cb_multi = rcx.on_sort_state_change.cloned();

                        let sort_btn = row()
                            .key(format!("{}/sort/{}", rcx.base_key, col_def.key))
                            .role("button")
                            .label(rcx.cx.locale().table.format_sort_label(&col_def.title))
                            .w_fit()
                            .min_w(0.0)
                            .gap(3.0)
                            .center_y()
                            .cursor(Cursor::Pointer)
                            .focusable(true)
                            .keyboard_focus_only()
                            .focus_ring(2.0, -1.0, theme.primary.base)
                            .on_press(TxHandler::from_erased(move |mut s, tx| {
                                let next_order = active_dir.map_or(TableV2SortOrder::Asc, |d| d.toggle());
                                if use_multi {
                                    let mut next_map = cur_state.clone();
                                    next_map.insert(ck.clone(), next_order);
                                    if !ss_ctrl {
                                        store.update(
                                            &scope,
                                            &bk,
                                            TableV2InternalState::default,
                                            |st| {
                                                st.sort_state = next_map.clone();
                                            },
                                        );
                                    }
                                    if let Some(f) = &cb_single {
                                        f(s.reborrow(), TableV2SortBy::new(ck.clone(), next_order), tx);
                                    }
                                    if let Some(f) = &cb_multi {
                                        f(s, next_map, tx);
                                    }
                                } else {
                                    let next_sb = TableV2SortBy::new(ck.clone(), next_order);
                                    if !sb_ctrl {
                                        store.update(
                                            &scope,
                                            &bk,
                                            TableV2InternalState::default,
                                            |st| {
                                                st.sort_by = Some(next_sb.clone());
                                            },
                                        );
                                    }
                                    if let Some(f) = &cb_single {
                                        f(s, next_sb, tx);
                                    }
                                }
                            }))
                            .child(label_node)
                            .child(carets);
                        hcell = hcell.child(sort_btn);
                    } else {
                        hcell = hcell.child(label_node);
                    }

                    if !col_def.filters.is_empty() {
                        hcell = hcell.child(build_filter_control(rcx, col_def));
                    }
                }
            }

            hcell = rcx.parts.apply_part(TableV2Part::HeaderCell, hcell, theme);
            hr = hr.child(hcell);
        }
    }

    rcx.parts.apply_part(TableV2Part::HeaderRow, hr, theme)
}

fn build_filter_control<T: 'static>(rcx: &RenderCtx<'_, T>, col_def: &TableV2Column<T>) -> El {
    let theme = rcx.theme;
    let col_key = col_def.key.clone();
    let is_open = rcx.open_filter_col == Some(col_def.key.as_str());
    let active_vals = rcx
        .active_filters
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
    let bk = rcx.base_key.to_owned();
    let ck_tog = col_key.clone();
    let av_init = active_vals.clone();

    let trig = el()
        .key(trig_key.clone())
        .role("button")
        .label(rcx.cx.locale().table.format_filter_label(&col_def.title))
        .expanded(is_open)
        .w_fit()
        .padding(2.0)
        .ml(3.0)
        .radius(theme.border_radius_small)
        .center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(2.0, -1.0, theme.primary.base)
        .hover_fill(theme.fill_color_light)
        .on_press(TxHandler::from_erased(move |_, _| {
            store.update(&scope, &bk, TableV2InternalState::default, |st| {
                if st.open_filter_col.as_deref() == Some(ck_tog.as_str()) {
                    st.open_filter_col = None;
                    st.draft_filter_values.clear();
                } else {
                    st.open_filter_col = Some(ck_tog.clone());
                    st.draft_filter_values = av_init.clone();
                }
            });
        }))
        .child(ElIcon::new(&FILTER).size(12.0).color(icon_color).build(rcx.cx));

    if is_open {
        let store_c = rcx.cx.store().clone();
        let scope_c = rcx.scope.to_owned();
        let bk_c = rcx.base_key.to_owned();
        let close_h = TxHandler::from_erased(move |_, _| {
            store_c.update(&scope_c, &bk_c, TableV2InternalState::default, |st| {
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
            let bk_a = rcx.base_key.to_owned();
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
                        store_a.update(&scope_a, &bk_a, TableV2InternalState::default, |st| {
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
            let bk_o = rcx.base_key.to_owned();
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
                        store_o.update(&scope_o, &bk_o, TableV2InternalState::default, |st| {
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
                        store_o.update(&scope_o, &bk_o, TableV2InternalState::default, |st| {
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
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
            );
            list = list.child(opt_row);
        }

        let mut pop = PopperFrame::new(&pop_key, &trig_key)
            .role("dialog")
            .placement(col_def.filter_placement)
            .gap(4.0)
            .width_mode(PopupWidthMode::Fixed(168.0))
            .min_width(120.0)
            .padding(0.0)
            .child_gap(0.0)
            .swallow_press(true)
            .on_close(close_h)
            .child(list);

        if col_def.filter_multiple {
            let store_ok = rcx.cx.store().clone();
            let scope_ok = rcx.scope.to_owned();
            let bk_ok = rcx.base_key.to_owned();
            let ck_ok = col_key.clone();
            let draft_ok = rcx.draft_filter_values.to_vec();
            let cb_ok = rcx.on_filter_change.cloned();

            let store_rst = rcx.cx.store().clone();
            let scope_rst = rcx.scope.to_owned();
            let bk_rst = rcx.base_key.to_owned();
            let ck_rst = col_key;
            let cb_rst = rcx.on_filter_change.cloned();

            let footer = row()
                .w_full()
                .px(12.0)
                .py(6.0)
                .gap(12.0)
                .justify_between()
                .center_y()
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                .border_layout()
                .child(
                    el().key(format!("{pop_key}/confirm"))
                        .role("button")
                        .px(6.0)
                        .py(2.0)
                        .radius(theme.border_radius_small)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .hover_fill(theme.primary.light_9)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            let committed = draft_ok.clone();
                            store_ok.update(
                                &scope_ok,
                                &bk_ok,
                                TableV2InternalState::default,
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
                        .child(
                            text(rcx.cx.locale().table.confirm_filter.clone())
                                .font(theme.font_sm())
                                .color(theme.primary.base),
                        ),
                )
                .child(
                    el().key(format!("{pop_key}/reset"))
                        .role("button")
                        .px(6.0)
                        .py(2.0)
                        .radius(theme.border_radius_small)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .hover_fill(theme.fill_color_light)
                        .on_press(TxHandler::from_erased(move |s, tx| {
                            store_rst.update(
                                &scope_rst,
                                &bk_rst,
                                TableV2InternalState::default,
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
                        .child(
                            text(rcx.cx.locale().table.reset_filter.clone())
                                .font(theme.font_sm())
                                .color(theme.text_color_regular),
                        ),
                );
            pop = pop.child(footer);
        }

        pop.push(rcx.cx);
    }

    trig
}

#[allow(clippy::too_many_arguments)]
fn build_sticky_block<T: 'static>(
    rcx: &RenderCtx<'_, T>,
    sticky_rows: &[T],
    left_indices: &[usize],
    center_indices: &[usize],
    right_indices: &[usize],
    left_w: f32,
    center_w: f32,
    right_w: f32,
    sticky_h_vp_key: &str,
) -> El {
    let theme = rcx.theme;
    let bg = rcx.sticky_row_bg.unwrap_or(theme.primary.light_9);
    let build_pane = |pane_indices: &[usize], pane_w: f32, pane_tag: &str| -> El {
        let mut p = col().w(pane_w).shrink_by(0.0);
        for (i, item) in sticky_rows.iter().enumerate() {
            let rk = key_for(rcx.row_key_fn, item, i);
            let mut r = row()
                .key(format!("{}/sticky/{i}/{pane_tag}", rcx.base_key))
                .role("row")
                .w(pane_w)
                .h(rcx.base_row_h)
                .shrink_by(0.0)
                .fill(bg)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .border_layout();
            for &ci in pane_indices {
                let col_def = &rcx.eff_cols[ci];
                let cw = rcx.col_widths[ci];
                r = r.child(build_cell_inner(
                    rcx,
                    col_def,
                    ci,
                    item,
                    i,
                    &format!("sticky-{rk}"),
                    0,
                    false,
                    false,
                    cw,
                    rcx.base_row_h,
                    Color::TRANSPARENT,
                    pane_tag,
                    false,
                ));
            }
            r = rcx.parts.apply_part(TableV2Part::StickyRow, r, theme);
            p = p.child(r);
        }
        p
    };

    let mut wrap = row()
        .key(format!("{}/sticky-wrap", rcx.base_key))
        .w_full()
        .min_w(0.0)
        .shrink_by(0.0)
        .fill(bg);
    if !left_indices.is_empty() {
        wrap = wrap.child(build_pane(left_indices, left_w, "l"));
    }
    wrap = wrap.child(
        el().key(sticky_h_vp_key.to_owned())
            .grow(1.0)
            .min_w(0.0)
            .scroll_x()
            .child(build_pane(center_indices, center_w, "c")),
    );
    if !right_indices.is_empty() {
        wrap = wrap.child(build_pane(right_indices, right_w, "r"));
    }
    wrap
}

#[allow(clippy::too_many_arguments)]
fn build_data_row<T: 'static>(
    rcx: &RenderCtx<'_, T>,
    pane_indices: &[usize],
    item: &T,
    row_idx: usize,
    row_key: &str,
    depth: usize,
    has_expand: bool,
    is_expanded: bool,
    is_detail_row: bool,
    row_h: f32,
    pane_w: f32,
    pane_tag: &str,
    include_detail_in_pane: bool,
) -> El {
    let theme = rcx.theme;

    // Tree detailed child row (`detailed-view.vue`).
    if is_detail_row {
        let mut det = el()
            .key(format!("{}/row/{row_key}/{pane_tag}", rcx.base_key))
            .role("row")
            .w(pane_w)
            .h(row_h)
            .shrink_by(0.0)
            .fill(theme.fill_color_lighter)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .border_layout()
            .px(16.0)
            .center_y();
        if include_detail_in_pane && let Some(det_fn) = rcx.detail_renderer {
            let d_cx = rcx
                .cx
                .with_scope(&format!("{}/detail/{row_key}", rcx.base_key));
            det = det.child(det_fn(item, row_idx, &d_cx));
        }
        return rcx.parts.apply_part(TableV2Part::Row, det, theme);
    }

    let cls_bg = rcx.row_class.and_then(|cf| {
        let cls = cf(item, row_idx);
        if cls.is_empty() {
            None
        } else {
            rcx.row_class_style.and_then(|sf| sf(&cls, theme))
        }
    });
    let base_bg = rcx
        .row_bg
        .and_then(|f| f(item, row_idx, theme))
        .or(cls_bg)
        .unwrap_or_else(|| {
            if rcx.stripe && row_idx % 2 == 1 {
                theme.fill_color_lighter
            } else {
                theme.bg_color
            }
        });

    let mut row_el = row()
        .key(format!("{}/row/{row_key}/{pane_tag}", rcx.base_key))
        .role("row")
        .w(pane_w)
        .h(row_h)
        .shrink_by(0.0)
        .fill(base_bg)
        .hover_fill(theme.components.table_row_hover_bg_color)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .border_layout();

    if let Some(click_fn) = rcx.on_row_click {
        let cb = Rc::clone(click_fn);
        let rk = row_key.to_owned();
        row_el = row_el
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |s, tx| {
                cb(s, rk.clone(), row_idx, tx);
            }));
    }

    // Walk pane columns applying per-row `colSpan` merging cleanly within the pane.
    let mut i = 0usize;
    while i < pane_indices.len() {
        let ci = pane_indices[i];
        let col_def = &rcx.eff_cols[ci];
        let raw_span = col_def.col_span.as_ref().map_or(1, |f| f(item, row_idx)).max(1);
        let take = raw_span.min(pane_indices.len() - i);
        let span_w: f32 = pane_indices[i..i + take]
            .iter()
            .map(|&k| rcx.col_widths[k])
            .sum();
        let bg = if take > 1 {
            col_def
                .span_bg
                .as_ref()
                .and_then(|f| f(item, row_idx, theme))
                .unwrap_or(theme.primary.light_7)
        } else {
            Color::TRANSPARENT
        };

        let cell = build_cell_inner(
            rcx,
            col_def,
            ci,
            item,
            row_idx,
            row_key,
            depth,
            has_expand,
            is_expanded,
            span_w,
            row_h,
            bg,
            pane_tag,
            take > 1,
        );
        row_el = row_el.child(cell);
        i += take;
    }

    let row_el = rcx.parts.apply_part(TableV2Part::Row, row_el, theme);

    // Flat-table expandable detail panel beneath the row.
    if rcx.expandable.is_some() && is_expanded {
        let mut exp_panel = el()
            .key(format!("{}/expand-panel/{row_key}/{pane_tag}", rcx.base_key))
            .w(pane_w)
            .h(rcx.expand_row_height)
            .shrink_by(0.0)
            .fill(theme.fill_color_lighter)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .border_layout()
            .px(20.0)
            .center_y();
        if include_detail_in_pane && let Some(exp_fn) = rcx.expandable {
            let e_cx = rcx
                .cx
                .with_scope(&format!("{}/expand/{row_key}", rcx.base_key));
            exp_panel = exp_panel.child(exp_fn(item, row_idx, &e_cx));
        }
        return col()
            .w(pane_w)
            .shrink_by(0.0)
            .child(row_el)
            .child(exp_panel);
    }

    row_el
}

#[allow(clippy::too_many_arguments)]
fn build_cell_inner<T: 'static>(
    rcx: &RenderCtx<'_, T>,
    col_def: &TableV2Column<T>,
    col_idx: usize,
    item: &T,
    row_idx: usize,
    row_key: &str,
    depth: usize,
    has_expand: bool,
    is_expanded: bool,
    cell_w: f32,
    cell_h: f32,
    bg: Color,
    pane_tag: &str,
    is_spanned: bool,
) -> El {
    let theme = rcx.theme;
    let m = rcx.metrics;

    let mut cell = row()
        .key(format!(
            "{}/cell/{row_key}/{pane_tag}/{}",
            rcx.base_key, col_def.key
        ))
        .role("cell")
        .w(cell_w)
        .h(cell_h)
        .shrink_by(0.0)
        .px(m.cell_px)
        .center_y()
        .clip_x();

    if bg.a > 0.0 {
        cell = cell.fill(bg);
    } else if rcx.cross_hover && !is_spanned {
        let lv = rcx.live.col_live(col_idx);
        let live_h = rcx.live.clone();
        let hi = rcx.hover_col_bg;
        cell = cell
            .live_fill(lv.smooth_with(Anim::INSTANT))
            .on_hover_change_any(move |inside: bool, tx: &mut Tx| {
                tx.live_only();
                if inside {
                    live_h.set_hover_col(Some(col_idx), hi);
                } else if live_h.active_hover_col.get() == Some(col_idx) {
                    live_h.set_hover_col(None, Color::TRANSPARENT);
                }
            });
    }

    if is_spanned && rcx.border {
        cell = cell.border(1.0, theme.border_color_lighter).border_layout();
    }

    cell = apply_align(cell, col_def.align);

    // Optional tree / expand chevron rendered in `expand_column_key`.
    let show_expand_slot = rcx.expand_column_key == Some(col_def.key.as_str());
    if show_expand_slot {
        let indent_w = (depth as f32) * rcx.expand_indent;
        if indent_w > 0.0 {
            cell = cell.child(el().w(indent_w).h(1.0).shrink_by(0.0));
        }
        if has_expand {
            let lbl = if is_expanded {
                rcx.cx.locale().table.collapse_row_label.clone()
            } else {
                rcx.cx.locale().table.expand_row_label.clone()
            };
            let store = rcx.cx.store().clone();
            let scope = rcx.scope.to_owned();
            let bk = rcx.base_key.to_owned();
            let rk = row_key.to_owned();
            let cur_exp = rcx.active_expanded.to_vec();
            let controlled = rcx.exp_controlled;
            let cb_row = rcx.on_row_expand.cloned();
            let cb_all = rcx.on_expanded_rows_change.cloned();

            let exp_btn = el()
                .key(format!("{}/expand-btn/{row_key}", rcx.base_key))
                .role("button")
                .label(lbl)
                .expanded(is_expanded)
                .size(20.0, 20.0)
                .shrink_by(0.0)
                .radius(theme.border_radius_base)
                .center()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, -1.0, theme.primary.base)
                .hover_fill(theme.fill_color_light)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    let next_expanded = !is_expanded;
                    let mut next_keys = cur_exp.clone();
                    if next_expanded {
                        if !next_keys.contains(&rk) {
                            next_keys.push(rk.clone());
                        }
                    } else {
                        next_keys.retain(|k| k != &rk);
                    }
                    if !controlled {
                        store.update(&scope, &bk, TableV2InternalState::default, |st| {
                            st.expanded_keys = next_keys.clone();
                        });
                    }
                    if let Some(f) = &cb_row {
                        f(
                            s.reborrow(),
                            TableV2RowEvent {
                                row_key: rk.clone(),
                                row_index: row_idx,
                                expanded: next_expanded,
                            },
                            tx,
                        );
                    }
                    if let Some(f) = &cb_all {
                        f(s, next_keys, tx);
                    }
                }))
                .child(
                    ElIcon::new(&ARROW_RIGHT)
                        .size(EXPAND_ICON_SIZE)
                        .color(theme.text_color_regular)
                        .rotate(if is_expanded { 90.0 } else { 0.0 })
                        .build(rcx.cx),
                );
            cell = cell.child(exp_btn);
        } else {
            cell = cell.child(el().w(20.0).h(1.0).shrink_by(0.0));
        }
    }

    match col_def.kind {
        TableV2ColKind::Selection => {
            let is_sel = rcx.active_selected_set.contains(row_key);
            let enabled = rcx
                .row_selectable
                .is_none_or(|f| f(item, row_idx));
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
                let bk = rcx.base_key.to_owned();
                let rk = row_key.to_owned();
                let cur_sel = rcx.active_selected.to_vec();
                let controlled = rcx.sel_controlled;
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
                            store.update(&scope, &bk, TableV2InternalState::default, |st| {
                                st.selection_model.toggle_item(row_idx);
                                st.selected_keys = next.clone();
                            });
                        }
                        if let Some(f) = &cb_fn {
                            f(s, next, tx);
                        }
                    }));
            }
            cell = cell.child(trig);
        }
        TableV2ColKind::Data => {
            if let Some(render_fn) = &col_def.render {
                let cell_cx = rcx.cx.with_scope(&format!(
                    "{}/cell/{row_key}/{}",
                    rcx.base_key, col_def.key
                ));
                cell = cell.child(render_fn(item, row_idx, &cell_cx));
            } else {
                let txt = col_def.extract_text(item, row_idx);
                let style = if col_def.tabular || col_def.align == TableV2Align::Right {
                    theme.font_tabular(m.font_size).lh(m.line_height)
                } else {
                    TextStyle::new(m.font_size, 400.0).lh(m.line_height)
                };
                let t = text(txt.clone())
                    .font(style)
                    .color(theme.text_color_regular)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x();
                if col_def.show_overflow_tooltip && !txt.is_empty() {
                    cell = cell.help(txt);
                }
                cell = cell.child(t);
            }
        }
    }

    rcx.parts.apply_part(TableV2Part::Cell, cell, theme)
}

fn apply_align(node: El, align: TableV2Align) -> El {
    match align {
        TableV2Align::Left => node,
        TableV2Align::Center => node.justify_center(),
        TableV2Align::Right => node.justify_end(),
    }
}

fn format_number(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    if (v - v.round()).abs() < 1e-9 {
        format!("{:.0}", v.round())
    } else {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    #[derive(Clone, Debug)]
    struct TestRow {
        id: usize,
        name: String,
        score: f64,
        group: &'static str,
    }

    fn make_rows(count: usize) -> Vec<TestRow> {
        (0..count)
            .map(|i| TestRow {
                id: i,
                name: format!("Row-{i}"),
                score: ((count.saturating_sub(i)) * 10) as f64,
                group: if i % 2 == 0 { "A" } else { "B" },
            })
            .collect()
    }

    fn count_materialized_rows<S: 'static>(h: &RuneTestHarness<S>, prefix: &str) -> usize {
        let needle = format!("{prefix}/row/");
        h.elements()
            .into_iter()
            .filter(|e| !e.exiting && e.key.as_deref().is_some_and(|k| k.starts_with(&needle)))
            .count()
    }

    fn has_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| !e.exiting && (e.text.as_deref() == Some(needle) || e.label.as_deref() == Some(needle)))
    }

    fn y_of_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> f32 {
        h.elements()
            .into_iter()
            .find(|e| !e.exiting && e.text.as_deref() == Some(needle))
            .unwrap_or_else(|| panic!("missing text `{needle}`"))
            .rect[1]
    }

    #[test]
    fn virtual_window_math_fixed_and_dynamic_prefix_sums() {
        // Fixed height: 10,000 rows × 50px, viewport 350px, overscan 3
        let w0 = compute_virtual_window_fixed(10_000, 50.0, 0.0, 350.0, 3);
        assert_eq!(w0.first_row, 0);
        assert_eq!(w0.last_row, 10);
        assert_eq!(w0.top_spacer, 0.0);
        assert_eq!(w0.total_height, 500_000.0);
        assert_eq!(w0.bottom_spacer, 499_500.0);

        let w_mid = compute_virtual_window_fixed(10_000, 50.0, 250_000.0, 350.0, 3);
        assert_eq!(w_mid.first_row, 4997);
        assert_eq!(w_mid.last_row, 5010);
        assert_eq!(w_mid.materialized_count(), 13);
        assert_eq!(w_mid.top_spacer, 4997.0 * 50.0);

        let w_end = compute_virtual_window_fixed(10_000, 50.0, 500_000.0, 350.0, 3);
        assert_eq!(w_end.last_row, 10_000);
        assert_eq!(w_end.bottom_spacer, 0.0);

        assert_eq!(
            compute_virtual_window_fixed(0, 50.0, 0.0, 350.0, 3),
            TableV2Window::EMPTY
        );

        // Dynamic prefix sums: [30, 80, 40, 100, 50] -> [0, 30, 110, 150, 250, 300]
        let pref = compute_prefix_sums(&[30.0, 80.0, 40.0, 100.0, 50.0]);
        assert_eq!(pref, vec![0.0, 30.0, 110.0, 150.0, 250.0, 300.0]);
        let wd = compute_virtual_window_prefix(&pref, 100.0, 80.0, 1);
        assert_eq!(wd.first_row, 0);
        assert_eq!(wd.last_row, 5);
        assert_eq!(wd.total_height, 300.0);
        assert_eq!(wd.bottom_spacer, 0.0);
    }

    #[test]
    fn virtualization_10000_rows_materializes_o_visible_and_shifts_on_scroll() {
        struct St {
            target: TableV2ScrollTarget,
        }

        let mut h = RuneTestHarness::new(
            St {
                target: TableV2ScrollTarget::default(),
            },
            |s, cx| {
                col().w_full().child(
                    TableV2::new(make_rows(10_000))
                        .key("tv2-10k")
                        .width(640.0)
                        .height(400.0)
                        .header_height(50.0)
                        .row_height(50.0)
                        .overscan(3)
                        .manual_scroll(s.target)
                        .row_key(|r, _| r.id.to_string())
                        .column(
                            TableV2Column::new("name", "Name")
                                .width(200.0)
                                .value(|r: &TestRow| r.name.clone()),
                        )
                        .column(
                            TableV2Column::new("score", "Score")
                                .width(160.0)
                                .numeric(|r: &TestRow| Some(r.score)),
                        )
                        .build(cx),
                )
            },
            (720.0, 480.0),
        );
        h.pump_frames(3, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        let initial_rows = count_materialized_rows(&h, "tv2-10k");
        assert!(
            initial_rows > 0 && initial_rows <= 16,
            "10,000-row TableV2 must materialize O(visible) rows, got {initial_rows}"
        );
        assert!(has_text(&h, "Row-0"));
        assert!(!has_text(&h, "Row-5000"));
        assert!(h.next_wake().is_none(), "settled TableV2 must be 0-FPS idle");

        // Shift window to row 5,000 via manual_scroll and verify O(visible) window shifts cleanly.
        h.state_mut().target = TableV2ScrollTarget::row(5000, 1);
        h.pump_frames(3, 1.0 / 60.0);
        // Let the `ScrollBarVisibility::Optional` overlay scrollbar finish its 3s hold + 0.24s fade
        // (calling bare `h.settle_all()` without stepping a frame leaves `commit.dirty = true` and
        // does not expire the logical-clock `Live::pulse` deadline).
        h.pump_secs(4.0, 1.0 / 60.0);
        h.pump_until_idle(1.0 / 60.0, 30);
        h.assert_no_duplicate_keys();

        let shifted_rows = count_materialized_rows(&h, "tv2-10k");
        assert!(
            shifted_rows > 0 && shifted_rows <= 16,
            "shifted 10,000-row window must stay O(visible), got {shifted_rows}"
        );
        assert!(!has_text(&h, "Row-0"));
        assert!(has_text(&h, "Row-5000"));
        assert!(h.next_wake().is_none(), "settled shifted TableV2 must be 0-FPS idle");
    }

    #[test]
    fn sort_selection_fixed_columns_and_empty_locale() {
        #[derive(Default)]
        struct St {
            last_sort: Option<TableV2SortBy>,
            selected: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                let zh_cx = cx.with_locale(ElLocale::zh_cn());
                col()
                    .w_full()
                    .gap(12.0)
                    .child(
                        TableV2::new(make_rows(5))
                            .key("tv2-main")
                            .width(420.0)
                            .height(260.0)
                            .fixed(true)
                            .selectable(true)
                            .selection_fixed(TableV2FixedDir::Left)
                            .row_selectable(|r, _| r.id != 0)
                            .row_key(|r, _| r.id.to_string())
                            .column(
                                TableV2Column::new("name", "Name")
                                    .width(120.0)
                                    .fixed_left()
                                    .value(|r: &TestRow| r.name.clone()),
                            )
                            .column(
                                TableV2Column::new("mid", "Middle")
                                    .width(360.0)
                                    .value(|r: &TestRow| r.group.to_owned()),
                            )
                            .column(
                                TableV2Column::new("score", "Score")
                                    .width(100.0)
                                    .fixed_right()
                                    .sortable(true)
                                    .numeric(|r: &TestRow| Some(r.score)),
                            )
                            .on_column_sort(|st: &mut St, sb, _| st.last_sort = Some(sb))
                            .on_selection_change(|st: &mut St, keys, _| st.selected = keys)
                            .build(cx),
                    )
                    .child(
                        TableV2::<TestRow>::new(Vec::new())
                            .key("tv2-empty")
                            .width(420.0)
                            .height(180.0)
                            .footer_height(40.0)
                            .footer(text("Footer Summary"))
                            .column(TableV2Column::new("name", "Name").width(160.0))
                            .build(&zh_cx),
                    )
            },
            (520.0, 520.0),
        );
        h.pump_frames(3, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        // Dual-axis h-scrollbar mounts for fixed-column overflow.
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tv2-main/h-scrollbar"))
        );

        // Empty state lazily resolves zh-CN locale copy + footer renders.
        assert!(has_text(&h, "暂无数据"));
        assert!(has_text(&h, "Footer Summary"));

        // Click Score header -> Asc (Row-4 score=10 before Row-0 score=50).
        h.click_key("tv2-main/sort/score");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(
            h.state().last_sort,
            Some(TableV2SortBy::new("score", TableV2SortOrder::Asc))
        );
        assert!(y_of_text(&h, "Row-4") < y_of_text(&h, "Row-0"));

        // Click Score again -> Desc.
        h.click_key("tv2-main/sort/score");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(
            h.state().last_sort,
            Some(TableV2SortBy::new("score", TableV2SortOrder::Desc))
        );
        assert!(y_of_text(&h, "Row-0") < y_of_text(&h, "Row-4"));

        // Disabled row 0 rejects selection.
        h.click_key("tv2-main/sel/0");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.state().selected.is_empty());

        // Select row 1 -> indeterminate header checkbox mark.
        h.click_key("tv2-main/sel/1");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().selected, vec!["1".to_owned()]);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tv2-main/select-all-mark-mixed"))
        );

        // Select-all picks remaining enabled rows (1..=4).
        h.click_key("tv2-main/select-all");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().selected.len(), 4);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("tv2-main/select-all-mark-check"))
        );
        h.assert_no_sticky_mouse_focus();
        assert!(h.next_wake().is_none(), "TableV2 must stay 0-FPS idle");
    }

    #[test]
    fn auto_resizer_measures_container_and_nested_cell_overlay_drains() {
        #[derive(Default)]
        struct St {
            pop_open: bool,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |s, cx| {
                let open = s.pop_open;
                col().w(500.0).h(320.0).child(
                    AutoResizer::new("tv2-ar")
                        .default_width(300.0)
                        .default_height(200.0)
                        .render(move |sz, ar_cx| {
                            TableV2::new(make_rows(3))
                                .key("tv2-ar-tbl")
                                .width(sz.width)
                                .height(sz.height)
                                .row_key(|r, _| r.id.to_string())
                                .column(
                                    TableV2Column::new("name", "Name")
                                        .width(180.0)
                                        .render(move |r: &TestRow, _, cell_cx| {
                                            let trig_k = format!("tv2-trig-{}", r.id);
                                            let pop_k = format!("tv2-pop-{}", r.id);
                                            if open && r.id == 0 {
                                                PopperFrame::new(&pop_k, &trig_k)
                                                    .role("dialog")
                                                    .child(text("Cell Overlay OK"))
                                                    .push(cell_cx);
                                            }
                                            el().key(trig_k)
                                                .role("button")
                                                .px(6.0)
                                                .py(4.0)
                                                .on_press(|st: &mut St| st.pop_open = true)
                                                .child(text(r.name.clone()))
                                        }),
                                )
                                .build(ar_cx)
                        })
                        .build(cx),
                )
            },
            (600.0, 400.0),
        );
        h.pump_frames(4, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(h.next_wake().is_none(), "AutoResizer must settle to 0-FPS idle");

        h.click_key("tv2-trig-0");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(has_text(&h, "Cell Overlay OK"));
        assert!(h.next_wake().is_none(), "nested overlay must settle to 0-FPS idle");
    }

    #[test]
    fn shared_rc_vec_and_rc_slice_zero_copy_scroll_idle_clean() {
        let rows_vec = Rc::new(make_rows(500));
        let rows_slice: Rc<[TestRow]> = rows_vec.iter().cloned().collect();
        let cols_fn = || {
            vec![
                TableV2Column::new("name", "Name")
                    .width(200.0)
                    .value(|r: &TestRow| r.name.clone()),
                TableV2Column::new("group", "Group")
                    .width(120.0)
                    .value(|r: &TestRow| r.group.to_owned()),
            ]
        };

        let mut h_vec = RuneTestHarness::new(
            rows_vec,
            move |rows, cx| {
                TableV2::new(Rc::clone(rows))
                    .key("tv2-rc-vec")
                    .width(500.0)
                    .height(260.0)
                    .fixed(true)
                    .row_key(|r, _| r.id.to_string())
                    .columns(cols_fn())
                    .build(cx)
            },
            (540.0, 300.0),
        );
        h_vec.pump_frames(2, 1.0 / 60.0);
        assert!(has_text(&h_vec, "Row-0"));
        assert!(h_vec.next_wake().is_none());

        let mut h_slice = RuneTestHarness::new(
            rows_slice,
            move |rows, cx| {
                TableV2::new(Rc::clone(rows))
                    .key("tv2-rc-slice")
                    .width(500.0)
                    .height(260.0)
                    .fixed(true)
                    .row_key(|r, _| r.id.to_string())
                    .columns(cols_fn())
                    .build(cx)
            },
            (540.0, 300.0),
        );
        h_slice.pump_frames(2, 1.0 / 60.0);
        assert!(has_text(&h_slice, "Row-0"));
        assert!(h_slice.next_wake().is_none());
    }
}
