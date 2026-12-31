//! Element Plus `2.14.10` `Pagination` component (`<el-pagination>`).
//!
//! Mirrors `.ref/element-plus/packages/components/pagination/` and
//! `theme-chalk/src/pagination.scss`:
//! - Configurable [`PaginationLayout`] (`Prev`, `Pager`, `Next`, `Jumper`, `Total`, `Sizes`,
//!   `RightWrapper` (`->`), `Slot`) with comma-separated parsing via [`PaginationLayout::parse`].
//! - Exact `pager.vue` ellipsis folding (`MoreFilled` <-> `DArrowLeft` / `DArrowRight` on hover or
//!   keyboard focus) with normalized odd `pager_count` in `5..=21`.
//! - `background`, `size(ComponentSize)` (plus legacy `small`), `disabled` (inheriting
//!   `cx.field_disabled()`), and `hide_on_single_page`.
//! - Lazy `cx.locale().pagination` copy (`total`, `pagesize`, `goto`, `page_classifier`, `page`,
//!   `prev`, `next`, `current_page`, `prev_pages`, `next_pages`).
//! - Tabular numerals via `theme.font_tabular(...)`, `.keyboard_focus_only()` focus rings,
//!   `PopperFrame` + `MenuRow` (`Anim::INSTANT` + `Spring::NONE`) + `PopupDismiss` for the
//!   page-size selector, and `FieldChrome` + pooled/fallback `TextEdit` for the jumper input.
//! - Instance-isolated `WidgetStore` state when controlled props are omitted, with `0 FPS` idle.

use std::rc::Rc;

use ep_primitives::icons::{
    ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, ARROW_UP, CHECK, D_ARROW_LEFT, D_ARROW_RIGHT, ElIcon,
    MORE_FILLED,
};
use ep_primitives::ime::{TextEditSlotState, read_slot_state, write_slot_text};
use ep_primitives::primitives::{
    FieldChrome, IconSource, MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, MenuRow,
    MenuRowPalette, PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode,
    attach_menu_kb_pointer_exit, handle_menu_key,
};
use ep_primitives::store::WidgetStore;
use ep_primitives::{ComponentSize, ElTheme, Placement, UiCtx, Variant};
use rune::{
    Align, Anim, BoolHandler, Color, Cursor, El, HasPopup, Key, KeyEvent, KeyHandler,
    StateAccess, TextEdit, TextStyle, Tx, TxHandler, col, el, row, text, text_input,
};

/// Default page-size choices matching Element Plus `paginationProps.pageSizes`.
pub const DEFAULT_PAGE_SIZES: &[usize] = &[10, 20, 30, 40, 50, 100];

/// Default visible pager count matching Element Plus `paginationProps.pagerCount`.
pub const DEFAULT_PAGER_COUNT: usize = 7;

/// Default page size matching Element Plus `pagination.ts` `innerPageSize`.
pub const DEFAULT_PAGE_SIZE: usize = 10;

/// Default layout matching Element Plus `paginationProps.layout`:
/// `"prev, pager, next, jumper, ->, total"`.
pub const DEFAULT_LAYOUT: &[PaginationLayout] = &[
    PaginationLayout::Prev,
    PaginationLayout::Pager,
    PaginationLayout::Next,
    PaginationLayout::Jumper,
    PaginationLayout::RightWrapper,
    PaginationLayout::Total,
];

/// Gap between top-level pagination elements (`--el-pagination-item-gap: 16px`).
const ITEM_GAP: f32 = 16.0;

/// Horizontal margin on each side of pager/prev/next buttons when `background(true)`.
const BG_BUTTON_GAP: f32 = 8.0;

/// Horizontal gap between jumper label, input, and classifier (`8px`).
const JUMPER_GAP: f32 = 8.0;

/// Jumper editor width matching `pagination.scss` (`.el-pagination__editor.el-input { width: 56px; }`).
const JUMPER_INPUT_WIDTH: f32 = 56.0;

/// Type-erased callback invoked when the active page number changes.
pub type PaginationPageFn = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

/// Type-erased callback invoked when the page size changes.
pub type PaginationSizeFn = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

/// Type-erased callback invoked when `(current_page, page_size)` changes.
pub type PaginationChangeFn = Rc<dyn Fn(StateAccess<'_>, usize, usize, &mut Tx)>;

/// Type-erased total-label formatter receiving `total`.
pub type PaginationTotalFormatter = Rc<dyn Fn(usize) -> String>;

/// Layout token for Element Plus `Pagination`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaginationLayout {
    Prev,
    Pager,
    Next,
    Jumper,
    Total,
    Sizes,
    /// Official `->` spacer pushing subsequent layout items to the right edge.
    RightWrapper,
    /// Custom slot element supplied via [`Pagination::slot`].
    Slot,
}

impl PaginationLayout {
    /// Parses a comma-separated Element Plus layout string (e.g. `"total, sizes, prev, pager, next, jumper"`).
    ///
    /// Unknown tokens are ignored.
    pub fn parse(spec: &str) -> Vec<Self> {
        spec.split(',')
            .filter_map(|raw| match raw.trim().to_ascii_lowercase().as_str() {
                "prev" => Some(Self::Prev),
                "pager" => Some(Self::Pager),
                "next" => Some(Self::Next),
                "jumper" => Some(Self::Jumper),
                "total" => Some(Self::Total),
                "sizes" => Some(Self::Sizes),
                "->" => Some(Self::RightWrapper),
                "slot" => Some(Self::Slot),
                _ => None,
            })
            .collect()
    }
}

/// Named sub-parts of [`Pagination`] customizable via [`Pagination::part`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaginationPart {
    Root,
    Prev,
    Pager,
    Next,
    Sizes,
    SizesPopup,
    Jumper,
    Total,
}

/// Computed pager slot model matching Element Plus `pager.vue`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagerModel {
    pub show_first: bool,
    pub show_prev_more: bool,
    pub middle: Vec<usize>,
    pub show_next_more: bool,
    pub show_last: bool,
}

/// Normalizes `pager_count` to an odd integer in `5..=21` (matching Element Plus validator).
#[inline]
pub fn normalize_pager_count(value: usize) -> usize {
    let clamped = value.clamp(5, 21);
    if clamped % 2 == 0 {
        (clamped - 1).max(5)
    } else {
        clamped
    }
}

/// Computes effective total page count matching `pagination.ts` `pageCountBridge`.
#[inline]
pub fn effective_page_count(
    total: Option<usize>,
    page_count: Option<usize>,
    page_size: usize,
) -> usize {
    if let Some(pc) = page_count {
        pc
    } else if let Some(t) = total {
        t.div_ceil(page_size.max(1)).max(1)
    } else {
        0
    }
}

/// Computes exact Element Plus `pager.vue` visible page numbers and quick-jump ellipses.
pub fn compute_pagers(current_page: usize, page_count: usize, pager_count: usize) -> PagerModel {
    let pager_count = normalize_pager_count(pager_count);
    let half = (pager_count - 1) / 2;
    let mut show_prev_more = false;
    let mut show_next_more = false;
    if page_count > pager_count {
        if current_page > pager_count - half {
            show_prev_more = true;
        }
        if current_page < page_count - half {
            show_next_more = true;
        }
    }

    let mut middle = Vec::new();
    if show_prev_more && !show_next_more {
        let start_page = page_count.saturating_sub(pager_count - 2);
        for i in start_page..page_count {
            middle.push(i);
        }
    } else if !show_prev_more && show_next_more {
        for i in 2..pager_count {
            middle.push(i);
        }
    } else if show_prev_more && show_next_more {
        let offset = (pager_count / 2).saturating_sub(1);
        let start = current_page.saturating_sub(offset).max(2);
        let end = (current_page + offset).min(page_count.saturating_sub(1));
        for i in start..=end {
            middle.push(i);
        }
    } else {
        for i in 2..page_count {
            middle.push(i);
        }
    }

    PagerModel {
        show_first: page_count > 0,
        show_prev_more,
        middle,
        show_next_more,
        show_last: page_count > 1,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PaginationStoreState {
    initialized: bool,
    current_page: usize,
    page_size: usize,
    sizes_open: bool,
    quick_prev_hover: bool,
    quick_next_hover: bool,
    jumper_editing: bool,
    jumper_input: Option<String>,
    last_synced_page: usize,
}

impl Default for PaginationStoreState {
    fn default() -> Self {
        Self {
            initialized: false,
            current_page: 1,
            page_size: DEFAULT_PAGE_SIZE,
            sizes_open: false,
            quick_prev_hover: false,
            quick_next_hover: false,
            jumper_editing: false,
            jumper_input: None,
            last_synced_page: 1,
        }
    }
}

#[derive(Clone)]
struct SizeNavItem {
    id: String,
    value: usize,
}

impl MenuNavItem for SizeNavItem {
    fn nav_id(&self) -> &str {
        &self.id
    }

    fn nav_disabled(&self) -> bool {
        false
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

#[derive(Clone)]
struct PaginationRuntime {
    store: WidgetStore,
    scope: String,
    key: String,
    current_controlled: bool,
    size_controlled: bool,
    current_page: usize,
    page_size: usize,
    page_count: usize,
    pager_count: usize,
    disabled: bool,
    on_current_change: Rc<Vec<PaginationPageFn>>,
    on_size_change: Rc<Vec<PaginationSizeFn>>,
    on_change: Rc<Vec<PaginationChangeFn>>,
    on_prev_click: Rc<Vec<PaginationPageFn>>,
    on_next_click: Rc<Vec<PaginationPageFn>>,
}

impl PaginationRuntime {
    fn clamp_page(&self, page: usize) -> usize {
        if self.page_count == 0 {
            1
        } else {
            page.clamp(1, self.page_count)
        }
    }

    fn page_count_for(&self, total: Option<usize>, explicit_page_count: Option<usize>, page_size: usize) -> usize {
        effective_page_count(total, explicit_page_count, page_size)
    }

    fn apply_page_change(&self, mut s: StateAccess<'_>, target: usize, tx: &mut Tx) {
        if self.disabled {
            tx.live_only();
            return;
        }
        let next = self.clamp_page(target);
        let prev = self.current_page;
        if next == prev {
            tx.live_only();
            return;
        }
        self.store.update::<PaginationStoreState>(
            &self.scope,
            &self.key,
            PaginationStoreState::default,
            |st| {
                st.initialized = true;
                if !self.current_controlled {
                    st.current_page = next;
                }
                st.jumper_input = None;
                st.jumper_editing = false;
                st.last_synced_page = next;
                st.quick_prev_hover = false;
                st.quick_next_hover = false;
            },
        );
        for h in self.on_current_change.iter() {
            h(s.reborrow(), next, tx);
        }
        for h in self.on_change.iter() {
            h(s.reborrow(), next, self.page_size, tx);
        }
    }

    fn apply_prev_click(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        if self.disabled || self.current_page <= 1 {
            tx.live_only();
            return;
        }
        let next = self.current_page.saturating_sub(1).max(1);
        self.apply_page_change(s.reborrow(), next, tx);
        for h in self.on_prev_click.iter() {
            h(s.reborrow(), next, tx);
        }
    }

    fn apply_next_click(&self, mut s: StateAccess<'_>, tx: &mut Tx) {
        if self.disabled || self.page_count == 0 || self.current_page >= self.page_count {
            tx.live_only();
            return;
        }
        let next = (self.current_page + 1).min(self.page_count);
        self.apply_page_change(s.reborrow(), next, tx);
        for h in self.on_next_click.iter() {
            h(s.reborrow(), next, tx);
        }
    }

    fn apply_size_change(
        &self,
        mut s: StateAccess<'_>,
        new_size: usize,
        total: Option<usize>,
        explicit_page_count: Option<usize>,
        tx: &mut Tx,
    ) {
        let new_size = new_size.max(1);
        let new_page_count = self.page_count_for(total, explicit_page_count, new_size);
        let clamped_page = if new_page_count == 0 {
            1
        } else {
            self.current_page.clamp(1, new_page_count)
        };
        let size_changed = new_size != self.page_size;
        let page_changed = clamped_page != self.current_page;

        self.store.update::<PaginationStoreState>(
            &self.scope,
            &self.key,
            PaginationStoreState::default,
            |st| {
                st.initialized = true;
                st.sizes_open = false;
                if !self.size_controlled {
                    st.page_size = new_size;
                }
                if !self.current_controlled && page_changed {
                    st.current_page = clamped_page;
                    st.last_synced_page = clamped_page;
                    st.jumper_input = None;
                }
            },
        );
        self.store.remove_silent::<MenuFocusState>(
            &self.scope,
            format!("{}/sizes-focus", self.key),
        );

        if size_changed {
            for h in self.on_size_change.iter() {
                h(s.reborrow(), new_size, tx);
            }
        }
        if page_changed {
            for h in self.on_current_change.iter() {
                h(s.reborrow(), clamped_page, tx);
            }
        }
        if size_changed || page_changed {
            for h in self.on_change.iter() {
                h(s.reborrow(), clamped_page, new_size, tx);
            }
        }
    }

    fn close_sizes_popup(&self) {
        self.store.update::<PaginationStoreState>(
            &self.scope,
            &self.key,
            PaginationStoreState::default,
            |st| {
                st.initialized = true;
                st.sizes_open = false;
            },
        );
        self.store.remove_silent::<MenuFocusState>(
            &self.scope,
            format!("{}/sizes-focus", self.key),
        );
    }
}

/// Element Plus `2.14.10` `Pagination` builder (`<el-pagination>`).
pub struct Pagination {
    key: Option<String>,
    total: Option<usize>,
    page_count: Option<usize>,
    page_size: Option<usize>,
    default_page_size: usize,
    page_sizes: Vec<usize>,
    current_page: Option<usize>,
    default_current_page: usize,
    pager_count: usize,
    layout: Vec<PaginationLayout>,
    background: bool,
    small: bool,
    size: Option<ComponentSize>,
    disabled: bool,
    hide_on_single_page: bool,
    prev_text: Option<String>,
    next_text: Option<String>,
    prev_icon: Option<IconSource>,
    next_icon: Option<IconSource>,
    total_formatter: Option<PaginationTotalFormatter>,
    slot_el: Option<El>,
    parts: PartModifiers<PaginationPart>,
    on_current_change: Vec<PaginationPageFn>,
    on_size_change: Vec<PaginationSizeFn>,
    on_change: Vec<PaginationChangeFn>,
    on_prev_click: Vec<PaginationPageFn>,
    on_next_click: Vec<PaginationPageFn>,
}

impl Default for Pagination {
    fn default() -> Self {
        Self::new()
    }
}

impl Pagination {
    /// Creates a new `Pagination` builder with Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            total: None,
            page_count: None,
            page_size: None,
            default_page_size: DEFAULT_PAGE_SIZE,
            page_sizes: DEFAULT_PAGE_SIZES.to_vec(),
            current_page: None,
            default_current_page: 1,
            pager_count: DEFAULT_PAGER_COUNT,
            layout: DEFAULT_LAYOUT.to_vec(),
            background: false,
            small: false,
            size: None,
            disabled: false,
            hide_on_single_page: false,
            prev_text: None,
            next_text: None,
            prev_icon: None,
            next_icon: None,
            total_formatter: None,
            slot_el: None,
            parts: PartModifiers::default(),
            on_current_change: Vec::new(),
            on_size_change: Vec::new(),
            on_change: Vec::new(),
            on_prev_click: Vec::new(),
            on_next_click: Vec::new(),
        }
    }

    /// Sets the stable widget key used for `WidgetStore` isolation and accessibility targeting.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Total item count.
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// Optional explicit total page count (takes precedence over `total / page_size`).
    pub fn page_count(mut self, count: usize) -> Self {
        self.page_count = Some(count);
        self
    }

    /// Controlled item count per page.
    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = Some(size.max(1));
        self
    }

    /// Optional controlled item count per page.
    pub fn page_size_opt(mut self, size: Option<usize>) -> Self {
        self.page_size = size.map(|v| v.max(1));
        self
    }

    /// Initial uncontrolled item count per page (default `10`).
    pub fn default_page_size(mut self, size: usize) -> Self {
        self.default_page_size = size.max(1);
        self
    }

    /// Selectable page-size choices rendered by `PaginationLayout::Sizes`.
    pub fn page_sizes(mut self, sizes: impl IntoIterator<Item = usize>) -> Self {
        let collected: Vec<usize> = sizes.into_iter().filter(|&v| v > 0).collect();
        if !collected.is_empty() {
            self.page_sizes = collected;
        }
        self
    }

    /// Controlled active page number (`1`-indexed).
    pub fn current_page(mut self, page: usize) -> Self {
        self.current_page = Some(page.max(1));
        self
    }

    /// Optional controlled active page number (`1`-indexed).
    pub fn current_page_opt(mut self, page: Option<usize>) -> Self {
        self.current_page = page.map(|v| v.max(1));
        self
    }

    /// Initial uncontrolled active page number (default `1`).
    pub fn default_current_page(mut self, page: usize) -> Self {
        self.default_current_page = page.max(1);
        self
    }

    /// Number of visible pager buttons before folding (odd integer in `5..=21`, default `7`).
    pub fn pager_count(mut self, count: usize) -> Self {
        self.pager_count = normalize_pager_count(count);
        self
    }

    /// Sets layout items from a slice/iterator of [`PaginationLayout`].
    pub fn layout(mut self, items: impl IntoIterator<Item = PaginationLayout>) -> Self {
        self.layout = items.into_iter().collect();
        self
    }

    /// Parses and sets layout from an Element Plus comma-separated string.
    pub fn layout_str(mut self, spec: &str) -> Self {
        self.layout = PaginationLayout::parse(spec);
        self
    }

    /// Whether pager/prev/next buttons render with solid background fills.
    pub fn background(mut self, background: bool) -> Self {
        self.background = background;
        self
    }

    /// Legacy alias equivalent to `size(ComponentSize::Small)`.
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// Component size (`Large 40px / Default 32px / Small 24px` in Standard density).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables all pagination controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Hides pagination entirely when total page count is `<= 1`.
    pub fn hide_on_single_page(mut self, hide: bool) -> Self {
        self.hide_on_single_page = hide;
        self
    }

    /// Optional text label for the previous button (icon takes precedence when explicitly set).
    pub fn prev_text(mut self, text: impl Into<String>) -> Self {
        self.prev_text = Some(text.into());
        self
    }

    /// Optional text label for the next button (icon takes precedence when explicitly set).
    pub fn next_text(mut self, text: impl Into<String>) -> Self {
        self.next_text = Some(text.into());
        self
    }

    /// Overrides the previous-button icon (default `ARROW_LEFT`).
    pub fn prev_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.prev_icon = Some(icon.into());
        self
    }

    /// Overrides the next-button icon (default `ARROW_RIGHT`).
    pub fn next_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.next_icon = Some(icon.into());
        self
    }

    /// Custom formatter for `PaginationLayout::Total` (defaults lazily to `cx.locale().pagination.format_total`).
    pub fn total_formatter(mut self, f: impl Fn(usize) -> String + 'static) -> Self {
        self.total_formatter = Some(Rc::new(f));
        self
    }

    /// Custom element rendered at `PaginationLayout::Slot`.
    pub fn slot(mut self, element: El) -> Self {
        self.slot_el = Some(element);
        self
    }

    /// Modifies the root element after layout and styling.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

    /// Modifies a named semantic sub-part after construction.
    pub fn part(mut self, part: PaginationPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Fires when the active page number changes.
    pub fn on_current_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_current_change
            .push(Rc::new(move |s, page, _tx| {
                f(s.downcast::<S>(), page);
            }));
        self
    }

    /// State-erased callback fired when the active page number changes.
    pub fn on_current_change_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_current_change
            .push(Rc::new(move |_s, page, tx| f(page, tx)));
        self
    }

    /// Fires when the page size changes.
    pub fn on_size_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_size_change.push(Rc::new(move |s, size, _tx| {
            f(s.downcast::<S>(), size);
        }));
        self
    }

    /// State-erased callback fired when the page size changes.
    pub fn on_size_change_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_size_change
            .push(Rc::new(move |_s, size, tx| f(size, tx)));
        self
    }

    /// Fires when `(current_page, page_size)` changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize, usize) + 'static) -> Self {
        self.on_change
            .push(Rc::new(move |s, page, size, _tx| {
                f(s.downcast::<S>(), page, size);
            }));
        self
    }

    /// State-erased callback fired when `(current_page, page_size)` changes.
    pub fn on_change_any(mut self, f: impl Fn(usize, usize, &mut Tx) + 'static) -> Self {
        self.on_change
            .push(Rc::new(move |_s, page, size, tx| f(page, size, tx)));
        self
    }

    /// Fires when the previous button is clicked.
    pub fn on_prev_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_prev_click.push(Rc::new(move |s, page, _tx| {
            f(s.downcast::<S>(), page);
        }));
        self
    }

    /// State-erased callback fired when the previous button is clicked.
    pub fn on_prev_click_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_prev_click
            .push(Rc::new(move |_s, page, tx| f(page, tx)));
        self
    }

    /// Fires when the next button is clicked.
    pub fn on_next_click<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_next_click.push(Rc::new(move |s, page, _tx| {
            f(s.downcast::<S>(), page);
        }));
        self
    }

    /// State-erased callback fired when the next button is clicked.
    pub fn on_next_click_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_next_click
            .push(Rc::new(move |_s, page, tx| f(page, tx)));
        self
    }

    /// Builds the `Pagination` element using the unified `&UiCtx` build protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let loc = &cx.locale().pagination;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.unwrap_or_else(|| "pagination".to_owned());
        let disabled = self.disabled || cx.field_disabled();
        let size = if self.small {
            ComponentSize::Small
        } else {
            self.size
                .or_else(|| cx.field_size())
                .unwrap_or(theme.component_size)
        };
        let pager_count = normalize_pager_count(self.pager_count);
        let current_controlled = self.current_page.is_some();
        let size_controlled = self.page_size.is_some();

        let default_ps = self.default_page_size;
        let default_cp = self.default_current_page;
        let st = store.get_or_insert_with(&scope, &key, || PaginationStoreState {
            initialized: true,
            current_page: default_cp,
            page_size: default_ps,
            last_synced_page: default_cp,
            ..PaginationStoreState::default()
        });

        let raw_page_size = self.page_size.unwrap_or(st.page_size).max(1);
        let page_count = effective_page_count(self.total, self.page_count, raw_page_size);
        let raw_current_page = self.current_page.unwrap_or(st.current_page);
        let current_page = if page_count == 0 {
            1
        } else {
            raw_current_page.clamp(1, page_count)
        };

        // Keep uncontrolled store in sync when controlled props change or page count shrinks.
        if (current_controlled && st.current_page != current_page)
            || (size_controlled && st.page_size != raw_page_size)
            || (!current_controlled && st.current_page != current_page)
        {
            let mut synced = st.clone();
            synced.initialized = true;
            synced.current_page = current_page;
            synced.page_size = raw_page_size;
            if !synced.jumper_editing {
                synced.last_synced_page = current_page;
                synced.jumper_input = None;
            }
            store.set_silent(&scope, &key, synced);
        }

        if self.layout.is_empty() || (self.hide_on_single_page && page_count <= 1) {
            return el().key(format!("{key}/hidden")).w(0.0).h(0.0);
        }

        let sizes_open = !disabled && st.sizes_open;
        let quick_prev_hover = !disabled && st.quick_prev_hover;
        let quick_next_hover = !disabled && st.quick_next_hover;

        let rt = PaginationRuntime {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            current_controlled,
            size_controlled,
            current_page,
            page_size: raw_page_size,
            page_count,
            pager_count,
            disabled,
            on_current_change: Rc::new(self.on_current_change),
            on_size_change: Rc::new(self.on_size_change),
            on_change: Rc::new(self.on_change),
            on_prev_click: Rc::new(self.on_prev_click),
            on_next_click: Rc::new(self.on_next_click),
        };

        let metrics = PaginationMetrics::resolve(theme, size, self.background);
        let prev_text = self.prev_text.as_deref();
        let next_text = self.next_text.as_deref();
        let prev_icon = self.prev_icon.as_ref();
        let next_icon = self.next_icon.as_ref();
        let mut slot_el = self.slot_el;

        let mut left_children: Vec<El> = Vec::new();
        let mut right_children: Vec<El> = Vec::new();
        let mut to_right = false;

        for item in &self.layout {
            if *item == PaginationLayout::RightWrapper {
                to_right = true;
                continue;
            }
            let built = match item {
                PaginationLayout::Prev => {
                    let el = build_step_button(
                        format!("{key}/prev"),
                        &loc.prev,
                        current_page <= 1 || disabled,
                        prev_text,
                        prev_icon.cloned().or_else(|| {
                            prev_text
                                .filter(|t| !t.is_empty())
                                .is_none()
                                .then(|| (&ARROW_LEFT).into())
                        }),
                        &metrics,
                        theme,
                        cx,
                        {
                            let rt = rt.clone();
                            TxHandler::from_erased(move |s, tx| rt.apply_prev_click(s, tx))
                        },
                    );
                    Some(self.parts.apply_part(PaginationPart::Prev, el, theme))
                }
                PaginationLayout::Next => {
                    let el = build_step_button(
                        format!("{key}/next"),
                        &loc.next,
                        page_count == 0 || current_page >= page_count || disabled,
                        next_text,
                        next_icon.cloned().or_else(|| {
                            next_text
                                .filter(|t| !t.is_empty())
                                .is_none()
                                .then(|| (&ARROW_RIGHT).into())
                        }),
                        &metrics,
                        theme,
                        cx,
                        {
                            let rt = rt.clone();
                            TxHandler::from_erased(move |s, tx| rt.apply_next_click(s, tx))
                        },
                    );
                    Some(self.parts.apply_part(PaginationPart::Next, el, theme))
                }
                PaginationLayout::Pager => {
                    let el = build_pager(
                        &rt,
                        quick_prev_hover,
                        quick_next_hover,
                        &metrics,
                        loc,
                        theme,
                        cx,
                    );
                    Some(self.parts.apply_part(PaginationPart::Pager, el, theme))
                }
                PaginationLayout::Total => {
                    let total_val = self.total.unwrap_or(0);
                    let total_label = match &self.total_formatter {
                        Some(fmt) => fmt(total_val),
                        None => loc.format_total(total_val),
                    };
                    let fg = if disabled {
                        theme.text_color_placeholder
                    } else {
                        theme.text_color_regular
                    };
                    let el = text(total_label)
                        .key(format!("{key}/total"))
                        .font(tabular_font(theme, metrics.font_size, false))
                        .color(fg);
                    Some(self.parts.apply_part(PaginationPart::Total, el, theme))
                }
                PaginationLayout::Sizes => {
                    let el = build_sizes_selector(
                        &rt,
                        &self.page_sizes,
                        self.total,
                        self.page_count,
                        sizes_open,
                        size,
                        &metrics,
                        &self.parts,
                        loc,
                        theme,
                        cx,
                    );
                    Some(self.parts.apply_part(PaginationPart::Sizes, el, theme))
                }
                PaginationLayout::Jumper => {
                    let el = build_jumper(&rt, &st, size, &metrics, loc, theme, cx);
                    Some(self.parts.apply_part(PaginationPart::Jumper, el, theme))
                }
                PaginationLayout::Slot => slot_el.take(),
                PaginationLayout::RightWrapper => None,
            };

            if let Some(child) = built {
                if to_right {
                    right_children.push(child);
                } else {
                    left_children.push(child);
                }
            }
        }

        let mut root = row()
            .key(key)
            .role("navigation")
            .label(loc.page.clone())
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .center_y()
            .gap(ITEM_GAP)
            .children(left_children);

        if to_right && !right_children.is_empty() {
            let right_wrap = row()
                .grow(1.0)
                .min_w(0.0)
                .flex_wrap()
                .justify_end()
                .center_y()
                .gap(ITEM_GAP)
                .children(right_children);
            root = root.child(right_wrap);
        }

        let root = self.parts.apply_part(PaginationPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

struct PaginationMetrics {
    btn_h: f32,
    btn_min_w: f32,
    font_size: f32,
    icon_size: f32,
    btn_gap: f32,
    sizes_w: f32,
    radius: f32,
    background: bool,
    bg_rest: Color,
    bg_active: Color,
    bg_disabled: Color,
    bg_active_disabled: Color,
    fg_rest: Color,
    fg_hover: Color,
    fg_active: Color,
    fg_disabled: Color,
    fg_active_disabled: Color,
}

impl PaginationMetrics {
    fn resolve(theme: &ElTheme, size: ComponentSize, background: bool) -> Self {
        let btn_h = theme.size_height(size);
        let font_size = match size {
            ComponentSize::Small => theme.font_size_extra_small,
            ComponentSize::Default | ComponentSize::Large => theme.font_size_base,
        };
        let sizes_w = match size {
            ComponentSize::Small => 100.0,
            ComponentSize::Default => 128.0,
            ComponentSize::Large => 160.0,
        };
        let icon_size = match size {
            ComponentSize::Small => 11.0,
            ComponentSize::Default | ComponentSize::Large => 12.0,
        };
        let (bg_rest, bg_active, bg_disabled, bg_active_disabled, fg_active, fg_active_disabled) =
            if background {
                (
                    theme.fill_color,
                    theme.primary.base,
                    theme.disabled_bg_color,
                    theme.fill_color_dark,
                    theme.color_white,
                    theme.text_color_secondary,
                )
            } else {
                (
                    theme.fill_color_blank,
                    theme.fill_color_blank,
                    theme.fill_color_blank,
                    theme.fill_color_blank,
                    theme.primary.base,
                    theme.text_color_secondary,
                )
            };

        Self {
            btn_h,
            btn_min_w: btn_h,
            font_size,
            icon_size,
            btn_gap: if background { BG_BUTTON_GAP } else { 0.0 },
            sizes_w,
            radius: theme.border_radius_small,
            background,
            bg_rest,
            bg_active,
            bg_disabled,
            bg_active_disabled,
            fg_rest: theme.text_color_primary,
            fg_hover: theme.primary.base,
            fg_active,
            fg_disabled: theme.text_color_placeholder,
            fg_active_disabled,
        }
    }
}

#[inline]
fn tabular_font(theme: &ElTheme, size: f32, bold: bool) -> TextStyle {
    if !bold {
        return theme.font_tabular(size);
    }
    let sz = if size.is_finite() && size > 0.0 {
        size
    } else {
        theme.font_size_base
    };
    let lh_pad = (theme.line_height_base - theme.font_size_base).max(4.0);
    TextStyle::new(sz, theme.font_weight_bold)
        .lh((sz + lh_pad).round())
        .features("'tnum' 1")
}

#[allow(clippy::too_many_arguments)]
fn build_step_button(
    key: String,
    aria_label: &str,
    disabled: bool,
    text_override: Option<&str>,
    icon: Option<IconSource>,
    m: &PaginationMetrics,
    theme: &ElTheme,
    cx: &UiCtx,
    on_press: TxHandler,
) -> El {
    let fg = if disabled { m.fg_disabled } else { m.fg_rest };
    let bg = if disabled { m.bg_disabled } else { m.bg_rest };

    let mut btn = row()
        .key(key)
        .role("button")
        .label(aria_label.to_owned())
        .min_w(m.btn_min_w)
        .h(m.btn_h)
        .px(4.0)
        .center()
        .radius(m.radius)
        .fill(bg);

    if let Some(txt) = text_override.filter(|s| !s.is_empty()) {
        let mut lbl = text(txt.to_owned())
            .font(tabular_font(theme, m.font_size, false))
            .color(fg);
        if !disabled {
            lbl = lbl.group_color(m.fg_hover);
        }
        btn = btn.child(lbl);
    } else if let Some(ic) = icon {
        let mut icon_builder = ElIcon::new(ic).size(m.icon_size).color(fg);
        if !disabled {
            icon_builder = icon_builder.group_color(m.fg_hover);
        }
        btn = btn.child(icon_builder.build(cx));
    }

    if disabled {
        btn.disabled(true).cursor(Cursor::NotAllowed)
    } else {
        btn.cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .focus_ring(1.0, -1.0, m.fg_hover)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .on_press(on_press)
    }
}

fn build_pager(
    rt: &PaginationRuntime,
    quick_prev_hover: bool,
    quick_next_hover: bool,
    m: &PaginationMetrics,
    loc: &ep_primitives::locale::PaginationLocale,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let model = compute_pagers(rt.current_page, rt.page_count, rt.pager_count);
    let jump_offset = rt.pager_count.saturating_sub(2);
    let mut items: Vec<El> = Vec::with_capacity(model.middle.len() + 4);

    if model.show_first {
        items.push(build_page_button(1, rt, m, loc, theme));
    }
    if model.show_prev_more {
        let target = rt.current_page.saturating_sub(jump_offset).max(1);
        items.push(build_quick_button(
            true,
            target,
            quick_prev_hover,
            jump_offset,
            rt,
            m,
            loc,
            cx,
        ));
    }
    for page in model.middle {
        items.push(build_page_button(page, rt, m, loc, theme));
    }
    if model.show_next_more {
        let target = (rt.current_page + jump_offset).min(rt.page_count.max(1));
        items.push(build_quick_button(
            false,
            target,
            quick_next_hover,
            jump_offset,
            rt,
            m,
            loc,
            cx,
        ));
    }
    if model.show_last {
        items.push(build_page_button(rt.page_count, rt, m, loc, theme));
    }

    row()
        .key(format!("{}/pager", rt.key))
        .role("list")
        .center_y()
        .gap(m.btn_gap)
        .children(items)
}

fn build_page_button(
    page: usize,
    rt: &PaginationRuntime,
    m: &PaginationMetrics,
    loc: &ep_primitives::locale::PaginationLocale,
    theme: &ElTheme,
) -> El {
    let active = rt.current_page == page;
    let disabled = rt.disabled;
    let (bg, fg) = match (active, disabled) {
        (true, true) => (m.bg_active_disabled, m.fg_active_disabled),
        (true, false) => (m.bg_active, m.fg_active),
        (false, true) => (m.bg_disabled, m.fg_disabled),
        (false, false) => (m.bg_rest, m.fg_rest),
    };

    let mut lbl = text(page.to_string())
        .font(tabular_font(theme, m.font_size, active))
        .color(fg);
    if !active && !disabled {
        lbl = lbl.group_color(m.fg_hover);
    }

    let mut btn = row()
        .key(format!("{}/page-{page}", rt.key))
        .role("button")
        .label(loc.format_current_page(page))
        .a11y_selected(active)
        .min_w(m.btn_min_w)
        .h(m.btn_h)
        .px(4.0)
        .center()
        .radius(m.radius)
        .fill(bg)
        .child(lbl);

    if disabled {
        btn = btn.disabled(true).cursor(Cursor::NotAllowed);
    } else if active {
        btn = btn
            .cursor(Cursor::Default)
            .focusable(true)
            .keyboard_focus_only()
            .focus_ring(1.0, -1.0, m.fg_hover);
    } else {
        let rt_c = rt.clone();
        btn = btn
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .focus_ring(1.0, -1.0, m.fg_hover)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .on_press(TxHandler::from_erased(move |s, tx| {
                rt_c.apply_page_change(s, page, tx);
            }));
    }

    // Ensure background buttons keep crisp visual separation even when wrapped.
    if m.background {
        btn = btn.hover_fill(if active || disabled { bg } else { m.bg_rest });
    }
    btn
}

#[allow(clippy::too_many_arguments)]
fn build_quick_button(
    is_prev: bool,
    target_page: usize,
    hovered_or_focused: bool,
    jump_offset: usize,
    rt: &PaginationRuntime,
    m: &PaginationMetrics,
    loc: &ep_primitives::locale::PaginationLocale,
    cx: &UiCtx,
) -> El {
    let suffix = if is_prev { "quick-prev" } else { "quick-next" };
    let aria = if is_prev {
        loc.format_prev_pages(jump_offset)
    } else {
        loc.format_next_pages(jump_offset)
    };
    let fg = if rt.disabled {
        m.fg_disabled
    } else if hovered_or_focused {
        m.fg_hover
    } else {
        m.fg_rest
    };
    let bg = if rt.disabled { m.bg_disabled } else { m.bg_rest };
    let ic = if !rt.disabled && hovered_or_focused {
        if is_prev {
            &D_ARROW_LEFT
        } else {
            &D_ARROW_RIGHT
        }
    } else {
        &MORE_FILLED
    };

    let btn = row()
        .key(format!("{}/{suffix}", rt.key))
        .role("button")
        .label(aria)
        .min_w(m.btn_min_w)
        .h(m.btn_h)
        .px(4.0)
        .center()
        .radius(m.radius)
        .fill(bg)
        .child(ElIcon::new(ic).size(m.icon_size).color(fg).build(cx));

    if rt.disabled {
        return btn.disabled(true).cursor(Cursor::NotAllowed);
    }

    let st_h = rt.store.clone();
    let sc_h = rt.scope.clone();
    let k_h = rt.key.clone();
    let set_hover = move |inside: bool, tx: &mut Tx| {
        let mut changed = false;
        st_h.update_in_place_silent::<PaginationStoreState>(
            &sc_h,
            &k_h,
            PaginationStoreState::default,
            |st| {
                let slot = if is_prev {
                    &mut st.quick_prev_hover
                } else {
                    &mut st.quick_next_hover
                };
                if *slot != inside {
                    *slot = inside;
                    changed = true;
                }
            },
        );
        if changed {
            st_h.update::<PaginationStoreState>(&sc_h, &k_h, PaginationStoreState::default, |_| {});
            tx.instant();
        } else {
            tx.live_only();
        }
    };
    let set_hover_focus = set_hover.clone();
    let rt_c = rt.clone();

    btn.cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .focus_ring(1.0, -1.0, m.fg_hover)
        .hover_motion(Anim::INSTANT, Anim::INSTANT)
        .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
            set_hover(inside, tx);
        }))
        .chain_on_focus_change_handler(BoolHandler::from_erased(move |_, focused, tx| {
            set_hover_focus(focused, tx);
        }))
        .on_press(TxHandler::from_erased(move |s, tx| {
            rt_c.apply_page_change(s, target_page, tx);
        }))
}

#[allow(clippy::too_many_arguments)]
fn build_sizes_selector(
    rt: &PaginationRuntime,
    page_sizes: &[usize],
    total: Option<usize>,
    explicit_page_count: Option<usize>,
    is_open: bool,
    size: ComponentSize,
    m: &PaginationMetrics,
    parts: &PartModifiers<PaginationPart>,
    loc: &ep_primitives::locale::PaginationLocale,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let trigger_key = format!("{}/sizes-trigger", rt.key);
    let popup_key = format!("{}/sizes-popup", rt.key);
    let focus_key = format!("{}/sizes-focus", rt.key);
    let label_text = loc.format_pagesize(rt.page_size);
    let fg = if rt.disabled {
        theme.disabled_text_color
    } else {
        theme.components.input_text_color
    };
    let arrow_fg = if rt.disabled {
        theme.disabled_text_color
    } else {
        theme.text_color_placeholder
    };
    let chevron = if is_open { &ARROW_UP } else { &ARROW_DOWN };

    let content = row()
        .w_full()
        .min_w(0.0)
        .center_y()
        .justify_between()
        .gap(4.0)
        .child(
            text(label_text.clone())
                .font(tabular_font(theme, m.font_size, false))
                .color(fg)
                .truncate()
                .shrink_by(0.0)
                .clip_x(),
        )
        .child(ElIcon::new(chevron).size(m.icon_size).color(arrow_fg).build(cx));

    let pad_x = match size {
        ComponentSize::Small => 7.0,
        ComponentSize::Default | ComponentSize::Large => 11.0,
    };

    let mut trigger = FieldChrome::new(&trigger_key)
        .variant(Variant::Outlined)
        .size(size)
        .disabled(rt.disabled)
        .focused_opt(is_open.then_some(true))
        .track_focus_within(false)
        .width(m.sizes_w)
        .padding_x(pad_x)
        .shell(content, cx)
        .key(trigger_key.clone())
        .role("combobox")
        .label(label_text.clone())
        .has_popup(HasPopup::Listbox)
        .expanded(is_open);

    if !rt.disabled {
        let rt_press = rt.clone();
        let focus_key_press = focus_key.clone();
        trigger = trigger
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .on_press(TxHandler::from_erased(move |_, tx| {
                let mut next_open = false;
                rt_press.store.update::<PaginationStoreState>(
                    &rt_press.scope,
                    &rt_press.key,
                    PaginationStoreState::default,
                    |st| {
                        st.initialized = true;
                        st.sizes_open = !st.sizes_open;
                        next_open = st.sizes_open;
                    },
                );
                if next_open {
                    rt_press.store.update::<MenuFocusState>(
                        &rt_press.scope,
                        &focus_key_press,
                        MenuFocusState::default,
                        |f| {
                            f.reset();
                        },
                    );
                } else {
                    rt_press
                        .store
                        .remove_silent::<MenuFocusState>(&rt_press.scope, &focus_key_press);
                }
                tx.instant();
            }));

        let rt_kb = rt.clone();
        let focus_key_kb = focus_key.clone();
        let selected_id_kb = format!("size-{}", rt.page_size);
        trigger = trigger.on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Escape if is_open => {
                    rt_kb.close_sizes_popup();
                    tx.instant();
                    true
                }
                Key::Enter | Key::Down | Key::Up => {
                    if !is_open {
                        rt_kb.store.update::<PaginationStoreState>(
                            &rt_kb.scope,
                            &rt_kb.key,
                            PaginationStoreState::default,
                            |st| {
                                st.initialized = true;
                                st.sizes_open = true;
                            },
                        );
                        rt_kb.store.update::<MenuFocusState>(
                            &rt_kb.scope,
                            &focus_key_kb,
                            MenuFocusState::default,
                            |f| {
                                f.reset();
                                f.kb_active_id = Some(selected_id_kb.clone());
                            },
                        );
                        tx.instant();
                        return true;
                    }
                    false
                }
                Key::Text(t) if t == " " && !is_open => {
                    rt_kb.store.update::<PaginationStoreState>(
                        &rt_kb.scope,
                        &rt_kb.key,
                        PaginationStoreState::default,
                        |st| {
                            st.initialized = true;
                            st.sizes_open = true;
                        },
                    );
                    rt_kb.store.update::<MenuFocusState>(
                        &rt_kb.scope,
                        &focus_key_kb,
                        MenuFocusState::default,
                        |f| {
                            f.reset();
                            f.kb_active_id = Some(selected_id_kb.clone());
                        },
                    );
                    tx.instant();
                    true
                }
                _ => false,
            }
        }));
    }

    let trigger = PopperFrame::attach_trigger_width_observer(trigger, cx, &trigger_key, is_open);

    if is_open {
        let focus_state = rt
            .store
            .get::<MenuFocusState>(&rt.scope, &focus_key)
            .unwrap_or_default();
        let is_kb_mode = focus_state.is_keyboard_mode();
        let option_h = match size {
            ComponentSize::Small => 28.0,
            ComponentSize::Default | ComponentSize::Large => 34.0,
        };
        let nav_items: Vec<SizeNavItem> = page_sizes
            .iter()
            .map(|&ps| SizeNavItem {
                id: format!("size-{ps}"),
                value: ps,
            })
            .collect();

        let mut rows: Vec<El> = Vec::with_capacity(page_sizes.len());
        for item in &nav_items {
            let ps = item.value;
            let selected = ps == rt.page_size;
            let active = focus_state.is_row_active(0, &item.id);
            let pal = MenuRowPalette::option(theme, selected, false);
            let opt_label = loc.format_pagesize(ps);

            let mut row_content = vec![
                text(opt_label.clone())
                    .font(tabular_font(theme, m.font_size, selected))
                    .color(pal.resolved_fg(active))
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
            ];
            if selected {
                row_content.push(
                    ElIcon::new(&CHECK)
                        .size(12.0)
                        .color(theme.primary.base)
                        .build(cx),
                );
            }

            let mut row_el = MenuRow::new(format!("{popup_key}/opt-{ps}"), pal)
                .role("option")
                .label(opt_label)
                .height(option_h)
                .px(12.0)
                .radius(0.0)
                .justify_between(true)
                .clip_x(true)
                .active(active)
                .suppress_hover(is_kb_mode)
                .a11y_selected(selected)
                .focusable(false)
                .focus_ring_width(0.0)
                .preserve_focus_on_press(true)
                .children(row_content)
                .build(theme);

            let st_h = rt.store.clone();
            let sc_h = rt.scope.clone();
            let fk_h = focus_key.clone();
            let id_h = item.id.clone();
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

            let rt_sel = rt.clone();
            row_el = row_el.on_press(TxHandler::from_erased(move |s, tx| {
                rt_sel.apply_size_change(s, ps, total, explicit_page_count, tx);
            }));
            rows.push(row_el);
        }

        let close_handler = {
            let rt_c = rt.clone();
            TxHandler::from_erased(move |_, tx| {
                rt_c.close_sizes_popup();
                tx.instant();
            })
        };

        let mut card = PopperFrame::new(popup_key.clone(), trigger_key.clone())
            .placement(Placement::BottomStart)
            .gap(4.0)
            .width_mode(PopupWidthMode::MatchTrigger)
            .fallback_width(m.sizes_w)
            .padding(0.0)
            .child_gap(0.0)
            .role("listbox")
            .label(label_text.clone())
            .instant_hover(true)
            .swallow_press(true)
            .preserve_focus_on_press(true)
            .focus_return(trigger_key.clone())
            .on_close(close_handler.clone())
            .child(col().w_full().py(4.0).children(rows))
            .build(cx);

        let rt_k = rt.clone();
        let fk_k = focus_key.clone();
        card = card.key_layer_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            let mut outcome = MenuKeyOutcome::Ignored;
            rt_k.store.update_in_place_silent(
                &rt_k.scope,
                &fk_k,
                MenuFocusState::default,
                |f| {
                    outcome = handle_menu_key(ev, &nav_items, f);
                },
            );
            match outcome {
                MenuKeyOutcome::Handled => {
                    rt_k.store
                        .update(&rt_k.scope, &fk_k, MenuFocusState::default, |_| {});
                    tx.instant();
                    true
                }
                MenuKeyOutcome::Close { .. } => {
                    rt_k.close_sizes_popup();
                    tx.instant();
                    true
                }
                MenuKeyOutcome::Activate(id) => {
                    if let Some(found) = nav_items.iter().find(|it| it.id == id) {
                        rt_k.apply_size_change(s, found.value, total, explicit_page_count, tx);
                        return true;
                    }
                    false
                }
                MenuKeyOutcome::Ignored => false,
            }
        }));
        card = attach_menu_kb_pointer_exit(
            card,
            is_kb_mode,
            rt.store.clone(),
            rt.scope.clone(),
            focus_key,
            MenuFocusState::default,
            |f| f,
        );
        let card = parts.apply_part(PaginationPart::SizesPopup, card, theme);

        PopupDismiss::new(format!("{}/sizes-scrim", rt.key), close_handler)
            .protect_popup(&popup_key)
            .protect_trigger(&trigger_key)
            .push(cx);
        cx.push_popup(card);
    }

    trigger
}

#[inline]
fn set_edit_text(ed: &mut TextEdit, text: &str) {
    ed.text.clear();
    ed.text.push_str(text);
    let end = ed.text.len();
    ed.anchor = end;
    ed.focus = end;
    ed.cancel_composition();
}

#[inline]
fn parse_jumper_page(raw: &str, fallback: usize) -> usize {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return fallback;
    }
    if let Ok(n) = trimmed.parse::<isize>() {
        return n.max(1) as usize;
    }
    if let Ok(f) = trimmed.parse::<f64>()
        && f.is_finite()
    {
        return (f.trunc() as isize).max(1) as usize;
    }
    fallback
}

fn build_jumper(
    rt: &PaginationRuntime,
    st: &PaginationStoreState,
    size: ComponentSize,
    m: &PaginationMetrics,
    loc: &ep_primitives::locale::PaginationLocale,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let jumper_key = format!("{}/jumper", rt.key);
    let input_key = format!("{}/jumper-input", rt.key);
    let target_display = rt.current_page.to_string();
    let label_fg = if rt.disabled {
        theme.text_color_placeholder
    } else {
        theme.text_color_regular
    };
    let text_fg = if rt.disabled {
        theme.disabled_text_color
    } else {
        theme.components.input_text_color
    };
    let font = tabular_font(theme, m.font_size, false);
    let use_pooled = !rt.disabled && cx.has_text_edit_pool();

    let input_inner = if use_pooled {
        let mut ed =
            cx.resolve_pooled_text_edit(&input_key, &TextEdit::new(target_display.clone()));
        if !st.jumper_editing && (st.last_synced_page != rt.current_page || ed.text != target_display)
        {
            let prev_gen =
                read_slot_state(&rt.store, &rt.scope, &input_key).map_or(0, |s| s.write_gen);
            let fresh = TextEdit::new(target_display.clone());
            rt.store.set_silent(
                &rt.scope,
                &input_key,
                TextEditSlotState {
                    edit: fresh.clone(),
                    write_gen: prev_gen.wrapping_add(1),
                },
            );
            let mut next_st = st.clone();
            next_st.last_synced_page = rt.current_page;
            next_st.jumper_input = None;
            rt.store.set_silent(&rt.scope, &rt.key, next_st);
            ed = fresh;
        }
        if let Some(lens) =
            cx.pooled_text_edit_lens(&input_key, TextEdit::new(target_display.clone()))
        {
            let mut inp = text_input(&ed, font)
                .key(input_key.clone())
                .role("spinbutton")
                .label(loc.page.clone())
                .single_line()
                .h_full()
                .align(Align::Center)
                .align_y(Align::Center)
                .color(text_fg)
                .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                .on_edit_handler(lens.clone());

            let rt_inp = rt.clone();
            let lens_inp = lens.clone();
            inp = inp.on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
                let raw = lens_inp
                    .try_call(s.reborrow())
                    .map(|e| e.text.clone())
                    .unwrap_or_default();
                rt_inp.store.update_in_place_silent::<PaginationStoreState>(
                    &rt_inp.scope,
                    &rt_inp.key,
                    PaginationStoreState::default,
                    |cur| {
                        cur.initialized = true;
                        cur.jumper_editing = true;
                        cur.jumper_input = Some(raw);
                    },
                );
                tx.live_only();
            }));

            let make_commit = |clear_editing: bool| {
                let rt_c = rt.clone();
                let lens_c = lens.clone();
                let ik = input_key.clone();
                move |mut s: StateAccess<'_>, tx: &mut Tx| {
                    let raw = lens_c
                        .try_call(s.reborrow())
                        .map(|e| e.text.clone())
                        .or_else(|| {
                            rt_c.store
                                .get::<PaginationStoreState>(&rt_c.scope, &rt_c.key)
                                .and_then(|cur| cur.jumper_input)
                        })
                        .unwrap_or_default();
                    let parsed = parse_jumper_page(&raw, rt_c.current_page);
                    let next = rt_c.clamp_page(parsed);
                    let formatted = next.to_string();
                    if let Some(e) = lens_c.try_call(s.reborrow()) {
                        set_edit_text(e, &formatted);
                    }
                    write_slot_text(&rt_c.store, &rt_c.scope, &ik, formatted);
                    rt_c.store.update::<PaginationStoreState>(
                        &rt_c.scope,
                        &rt_c.key,
                        PaginationStoreState::default,
                        |cur| {
                            cur.initialized = true;
                            if clear_editing {
                                cur.jumper_editing = false;
                            }
                            cur.jumper_input = None;
                            cur.last_synced_page = next;
                        },
                    );
                    if next != rt_c.current_page {
                        rt_c.apply_page_change(s.reborrow(), next, tx);
                    }
                }
            };

            let commit_enter = make_commit(false);
            let commit_blur = make_commit(true);
            let rt_f = rt.clone();
            inp.on_submit_handler(TxHandler::from_erased(commit_enter))
                .chain_on_focus_change_handler(BoolHandler::from_erased(
                    move |s, focused, tx| {
                        if focused {
                            rt_f.store.update_in_place_silent::<PaginationStoreState>(
                                &rt_f.scope,
                                &rt_f.key,
                                PaginationStoreState::default,
                                |cur| {
                                    cur.initialized = true;
                                    cur.jumper_editing = true;
                                },
                            );
                            tx.live_only();
                        } else {
                            commit_blur(s, tx);
                        }
                    },
                ))
        } else {
            build_store_jumper_input(rt, st, &input_key, &target_display, font, text_fg, loc)
        }
    } else {
        build_store_jumper_input(rt, st, &input_key, &target_display, font, text_fg, loc)
    };

    let editor = FieldChrome::new(&jumper_key)
        .variant(Variant::Outlined)
        .size(size)
        .disabled(rt.disabled)
        .width(JUMPER_INPUT_WIDTH)
        .padding_x(6.0)
        .shell(input_inner, cx);

    let mut jumper = row()
        .key(jumper_key)
        .center_y()
        .gap(JUMPER_GAP)
        .child(text(loc.goto.clone()).font(font).color(label_fg))
        .child(editor);

    if !loc.page_classifier.is_empty() {
        jumper = jumper.child(
            text(loc.page_classifier.clone())
                .font(font)
                .color(label_fg),
        );
    }
    jumper
}

fn build_store_jumper_input(
    rt: &PaginationRuntime,
    st: &PaginationStoreState,
    input_key: &str,
    target_display: &str,
    font: TextStyle,
    text_fg: Color,
    loc: &ep_primitives::locale::PaginationLocale,
) -> El {
    let shown = if st.jumper_editing {
        st.jumper_input.as_deref().unwrap_or(target_display)
    } else {
        target_display
    };
    let inner = row()
        .key(input_key.to_owned())
        .role("spinbutton")
        .label(loc.page.clone())
        .w_full()
        .h_full()
        .center()
        .child(text(shown.to_owned()).font(font).color(text_fg));

    if rt.disabled {
        return inner.cursor(Cursor::NotAllowed);
    }

    let focus_target = input_key.to_owned();
    let rt_f = rt.clone();
    let rt_k = rt.clone();
    inner
        .cursor(Cursor::Text)
        .focusable(true)
        .focus_on_press()
        .on_press(TxHandler::any(move |tx: &mut Tx| {
            tx.focus(&focus_target, false);
        }))
        .chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, focused, tx| {
            if focused {
                rt_f.store.update_in_place_silent::<PaginationStoreState>(
                    &rt_f.scope,
                    &rt_f.key,
                    PaginationStoreState::default,
                    |cur| {
                        cur.initialized = true;
                        cur.jumper_editing = true;
                        if cur.jumper_input.is_none() {
                            cur.jumper_input = Some(rt_f.current_page.to_string());
                        }
                    },
                );
                tx.live_only();
            } else {
                let raw = rt_f
                    .store
                    .get::<PaginationStoreState>(&rt_f.scope, &rt_f.key)
                    .and_then(|cur| cur.jumper_input);
                rt_f.store.update::<PaginationStoreState>(
                    &rt_f.scope,
                    &rt_f.key,
                    PaginationStoreState::default,
                    |cur| {
                        cur.initialized = true;
                        cur.jumper_editing = false;
                        cur.jumper_input = None;
                    },
                );
                if let Some(raw_text) = raw {
                    let parsed = parse_jumper_page(&raw_text, rt_f.current_page);
                    let next = rt_f.clamp_page(parsed);
                    if next != rt_f.current_page {
                        rt_f.apply_page_change(s.reborrow(), next, tx);
                    }
                }
            }
        }))
        .on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Text(t) => {
                    let digits: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
                    if digits.is_empty() {
                        return false;
                    }
                    rt_k.store.update::<PaginationStoreState>(
                        &rt_k.scope,
                        &rt_k.key,
                        PaginationStoreState::default,
                        |cur| {
                            cur.initialized = true;
                            cur.jumper_editing = true;
                            let buf = cur.jumper_input.get_or_insert_with(String::new);
                            buf.push_str(&digits);
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Backspace | Key::Delete => {
                    rt_k.store.update::<PaginationStoreState>(
                        &rt_k.scope,
                        &rt_k.key,
                        PaginationStoreState::default,
                        |cur| {
                            cur.initialized = true;
                            cur.jumper_editing = true;
                            if let Some(buf) = cur.jumper_input.as_mut() {
                                buf.pop();
                            }
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Enter => {
                    let raw = rt_k
                        .store
                        .get::<PaginationStoreState>(&rt_k.scope, &rt_k.key)
                        .and_then(|cur| cur.jumper_input)
                        .unwrap_or_else(|| rt_k.current_page.to_string());
                    let parsed = parse_jumper_page(&raw, rt_k.current_page);
                    let next = rt_k.clamp_page(parsed);
                    rt_k.store.update::<PaginationStoreState>(
                        &rt_k.scope,
                        &rt_k.key,
                        PaginationStoreState::default,
                        |cur| {
                            cur.initialized = true;
                            cur.jumper_editing = false;
                            cur.jumper_input = None;
                            cur.last_synced_page = next;
                        },
                    );
                    rt_k.apply_page_change(s, next, tx);
                    true
                }
                Key::Up => {
                    rt_k.apply_next_click(s, tx);
                    true
                }
                Key::Down => {
                    rt_k.apply_prev_click(s, tx);
                    true
                }
                _ => false,
            }
        }))
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::ime::TextEditPool;
    use ep_primitives::locale::ElLocale;
    use ep_primitives::theme::ConfigProvider;
    use rune::{Cx, Env, Runtime, col};

    use super::*;

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable element `{key}`"));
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
    fn pager_math_matches_element_plus_pager_vue() {
        assert_eq!(normalize_pager_count(3), 5);
        assert_eq!(normalize_pager_count(8), 7);
        assert_eq!(normalize_pager_count(11), 11);
        assert_eq!(normalize_pager_count(25), 21);

        // No pages
        let empty = compute_pagers(1, 0, 7);
        assert!(!empty.show_first && !empty.show_last && empty.middle.is_empty());

        // Few pages (<= pager_count)
        let few = compute_pagers(1, 5, 7);
        assert!(few.show_first && few.show_last);
        assert!(!few.show_prev_more && !few.show_next_more);
        assert_eq!(few.middle, vec![2, 3, 4]);

        // Start of many pages
        let start = compute_pagers(1, 100, 7);
        assert!(!start.show_prev_more && start.show_next_more);
        assert_eq!(start.middle, vec![2, 3, 4, 5, 6]);

        // Middle of many pages
        let mid = compute_pagers(50, 100, 7);
        assert!(mid.show_prev_more && mid.show_next_more);
        assert_eq!(mid.middle, vec![48, 49, 50, 51, 52]);

        // End of many pages (matches Element Plus pager.vue: startPage = 100 - 5 = 95, i < 100)
        let end = compute_pagers(99, 100, 7);
        assert!(end.show_prev_more && !end.show_next_more);
        assert_eq!(end.middle, vec![95, 96, 97, 98, 99]);

        // Layout parser
        assert_eq!(
            PaginationLayout::parse("total, sizes, prev, pager, next, ->, jumper, unknown"),
            vec![
                PaginationLayout::Total,
                PaginationLayout::Sizes,
                PaginationLayout::Prev,
                PaginationLayout::Pager,
                PaginationLayout::Next,
                PaginationLayout::RightWrapper,
                PaginationLayout::Jumper,
            ]
        );
    }

    #[test]
    fn uncontrolled_navigation_sizes_jumper_and_zero_fps_idle() {
        struct State {
            store: WidgetStore,
            edits: TextEditPool,
            last_page: Option<usize>,
            last_size: Option<usize>,
            prev_clicks: usize,
            next_clicks: usize,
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
            )
            .with_text_edit_pool(&s.edits, |st: &mut State| &mut st.edits);

            let pag = Pagination::new()
                .key("pg")
                .total(100)
                .default_page_size(10)
                .page_sizes([10, 20, 50])
                .layout_str("total, sizes, prev, pager, next, jumper")
                .background(true)
                .on_current_change(|st: &mut State, p| st.last_page = Some(p))
                .on_size_change(|st: &mut State, sz| st.last_size = Some(sz))
                .on_prev_click(|st: &mut State, _| st.prev_clicks += 1)
                .on_next_click(|st: &mut State, _| st.next_clicks += 1)
                .build(&ui_cx);

            ElApp::new(col().padding(16.0).child(pag)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                edits: TextEditPool::new(),
                last_page: None,
                last_size: None,
                prev_clicks: 0,
                next_clicks: 0,
            },
            view,
            (960.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(!rt.frame(0.016), "settled pagination must stay at 0 FPS idle");

        // Next button advances from 1 -> 2
        click_key(&mut rt, "pg/next");
        assert_eq!(rt.state.last_page, Some(2));
        assert_eq!(rt.state.next_clicks, 1);

        // Quick-next ellipsis jumps forward by pager_count - 2 (5) -> page 7
        click_key(&mut rt, "pg/quick-next");
        assert_eq!(rt.state.last_page, Some(7));

        // Prev button steps back 7 -> 6
        click_key(&mut rt, "pg/prev");
        assert_eq!(rt.state.last_page, Some(6));
        assert_eq!(rt.state.prev_clicks, 1);

        // Open page-size popper and choose 50/page (total=100 -> page_count=2, clamps 6 -> 2!)
        click_key(&mut rt, "pg/sizes-trigger");
        assert!(has_key(&rt, "pg/sizes-popup"));
        let mut settled = false;
        for _ in 0..40 {
            if !rt.frame(0.016) {
                settled = true;
                break;
            }
        }
        assert!(settled, "open sizes popup must settle to 0 FPS idle");

        click_key(&mut rt, "pg/sizes-popup/opt-50");
        assert!(!has_key(&rt, "pg/sizes-popup"));
        assert_eq!(rt.state.last_size, Some(50));
        assert_eq!(rt.state.last_page, Some(2));

        // Open again via click and close with Escape -> returns focus
        click_key(&mut rt, "pg/sizes-trigger");
        assert!(has_key(&rt, "pg/sizes-popup"));
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "pg/sizes-popup"));
        let mut close_settled = false;
        for _ in 0..40 {
            if !rt.frame(0.016) {
                close_settled = true;
                break;
            }
        }
        assert!(close_settled, "closed sizes popup must settle to 0 FPS idle");
    }

    #[test]
    fn hide_on_single_page_and_locale_copy_and_store_jumper_fallback() {
        struct State {
            store: WidgetStore,
            hide: bool,
            zh: bool,
            page: usize,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let locale = if s.zh {
                ElLocale::zh_cn()
            } else {
                ElLocale::en_us()
            };
            let ui_cx = UiCtx::new(theme, locale, s.store.clone(), Rc::new(HeadlessHost::new()));
            let single = Pagination::new()
                .key("single")
                .total(5)
                .page_size(10)
                .hide_on_single_page(s.hide)
                .layout_str("prev, pager, next")
                .build(&ui_cx);
            let full = Pagination::new()
                .key("full")
                .total(100)
                .current_page(s.page)
                .layout_str("total, sizes, prev, pager, next, jumper")
                .on_current_change(|st: &mut State, p| st.page = p)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).gap(12.0).child(single).child(full)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                hide: true,
                zh: false,
                page: 1,
            },
            view,
            (960.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(!has_key(&rt, "single/pager"));
        assert!(has_key(&rt, "single/hidden"));

        rt.update(|s, _| s.hide = false);
        rt.frame(0.016);
        assert!(has_key(&rt, "single/pager"));

        // Verify en-US lazy copy
        let en_texts: Vec<String> = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(en_texts.iter().any(|t| t == "Total 100"));
        assert!(en_texts.iter().any(|t| t == "10/page"));
        assert!(en_texts.iter().any(|t| t == "Go to"));

        // Switch to zh-CN
        rt.update(|s, _| s.zh = true);
        rt.frame(0.016);
        let zh_texts: Vec<String> = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(zh_texts.iter().any(|t| t == "共 100 条"));
        assert!(zh_texts.iter().any(|t| t == "10条/页"));
        assert!(zh_texts.iter().any(|t| t == "前往"));
        assert!(zh_texts.iter().any(|t| t == "页"));

        // Store-backed jumper fallback works without TextEditPool
        click_key(&mut rt, "full/jumper-input");
        rt.key(KeyEvent::from(Key::Backspace));
        rt.key(KeyEvent::from(Key::Text("4".into())));
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert_eq!(rt.state.page, 4);
    }

    #[test]
    fn disabled_pagination_ignores_clicks() {
        struct State {
            store: WidgetStore,
            changes: usize,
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
            let pag = Pagination::new()
                .key("dis")
                .total(100)
                .default_current_page(2)
                .disabled(true)
                .layout_str("sizes, prev, pager, next, jumper")
                .on_current_change(|st: &mut State, _| st.changes += 1)
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).child(pag)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                changes: 0,
            },
            view,
            (800.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        click_key(&mut rt, "dis/next");
        click_key(&mut rt, "dis/page-4");
        click_key(&mut rt, "dis/sizes-trigger");
        assert_eq!(rt.state.changes, 0);
        assert!(!has_key(&rt, "dis/sizes-popup"));
    }
}
