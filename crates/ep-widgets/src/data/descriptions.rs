//! Element Plus `2.14.10` `Descriptions` & `DescriptionsItem` component.
//!
//! Mirrors `.ref/element-plus/packages/components/descriptions/` and
//! `.ref/element-plus/packages/theme-chalk/src/{descriptions,descriptions-item}.scss`.

use rune::{Align, Color, El, TextStyle, col, el, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{PartModifiers, Slot};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::ComponentSize;

/// Layout direction matching Element Plus `DescriptionProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DescriptionsDirection {
    /// Label and content appear side-by-side (`'horizontal'`, default).
    #[default]
    Horizontal,
    /// Label appears above content (`'vertical'`).
    Vertical,
}

/// Cell content/label alignment matching Element Plus `ColumnAlignment`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DescriptionsAlign {
    /// Align left (`'left'`, default).
    #[default]
    Left,
    /// Align center (`'center'`).
    Center,
    /// Align right (`'right'`).
    Right,
}

impl DescriptionsAlign {
    const fn to_rune_align(self) -> Align {
        match self {
            Self::Left => Align::Start,
            Self::Center => Align::Center,
            Self::Right => Align::End,
        }
    }

    fn apply_cross(self, node: El) -> El {
        match self {
            Self::Left => node.items_start(),
            Self::Center => node.items_center(),
            Self::Right => node.items_end(),
        }
    }

    fn apply_main(self, node: El) -> El {
        match self {
            Self::Left => node.justify_start(),
            Self::Center => node.justify_center(),
            Self::Right => node.justify_end(),
        }
    }
}

/// Typed semantic sub-parts for [`Descriptions`] and [`DescriptionsItem`] customization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DescriptionsPart {
    Root,
    Header,
    Title,
    Extra,
    Body,
    Table,
    Cell,
    Label,
    Content,
}

/// Resolved Element Plus `2.14.10` metrics from `descriptions.scss` & `descriptions-item.scss`.
#[derive(Clone, Copy, Debug)]
struct DescriptionsMetrics {
    header_mb: f32,
    title_font_size: f32,
    cell_font_size: f32,
    cell_line_height: f32,
    cell_pb: f32,
    bordered_pad_y: f32,
    bordered_pad_x: f32,
    label_mr: f32,
    vertical_label_pb: f32,
}

impl DescriptionsMetrics {
    fn from_size(size: ComponentSize) -> Self {
        match size {
            ComponentSize::Large => Self {
                header_mb: 20.0,
                title_font_size: 16.0,
                cell_font_size: 14.0,
                cell_line_height: 23.0,
                cell_pb: 16.0,
                bordered_pad_y: 12.0,
                bordered_pad_x: 15.0,
                label_mr: 16.0,
                vertical_label_pb: 8.0,
            },
            ComponentSize::Default => Self {
                header_mb: 16.0,
                title_font_size: 16.0,
                cell_font_size: 14.0,
                cell_line_height: 23.0,
                cell_pb: 12.0,
                bordered_pad_y: 8.0,
                bordered_pad_x: 11.0,
                label_mr: 16.0,
                vertical_label_pb: 6.0,
            },
            ComponentSize::Small => Self {
                header_mb: 12.0,
                title_font_size: 14.0,
                cell_font_size: 12.0,
                cell_line_height: 23.0,
                cell_pb: 8.0,
                bordered_pad_y: 4.0,
                bordered_pad_x: 7.0,
                label_mr: 12.0,
                vertical_label_pb: 4.0,
            },
        }
    }
}

/// Single key-value entry matching Element Plus `ElDescriptionsItem`.
#[derive(Clone, Debug)]
pub struct DescriptionsItem {
    key: Option<String>,
    label: Option<Slot>,
    content: Option<Slot>,
    span: usize,
    rowspan: usize,
    width: Option<f32>,
    min_width: Option<f32>,
    label_width: Option<f32>,
    align: DescriptionsAlign,
    label_align: Option<DescriptionsAlign>,
    label_bg: Option<Color>,
    content_bg: Option<Color>,
    label_color: Option<Color>,
    content_color: Option<Color>,
    label_class_name: Option<String>,
    class_name: Option<String>,
    parts: PartModifiers<DescriptionsPart>,
}

impl Default for DescriptionsItem {
    fn default() -> Self {
        Self::empty()
    }
}

impl DescriptionsItem {
    /// Creates an item with a label and content slot.
    pub fn new(label: impl Into<Slot>, content: impl Into<Slot>) -> Self {
        let lbl: Slot = label.into();
        let cnt: Slot = content.into();
        Self {
            key: None,
            label: if lbl.as_text() == Some("") {
                None
            } else {
                Some(lbl)
            },
            content: Some(cnt),
            span: 1,
            rowspan: 1,
            width: None,
            min_width: None,
            label_width: None,
            align: DescriptionsAlign::Left,
            label_align: None,
            label_bg: None,
            content_bg: None,
            label_color: None,
            content_color: None,
            label_class_name: None,
            class_name: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates an empty item suitable for configuring slots fluently.
    pub fn empty() -> Self {
        Self {
            key: None,
            label: None,
            content: None,
            span: 1,
            rowspan: 1,
            width: None,
            min_width: None,
            label_width: None,
            align: DescriptionsAlign::Left,
            label_align: None,
            label_bg: None,
            content_bg: None,
            label_color: None,
            content_color: None,
            label_class_name: None,
            class_name: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets an explicit Rune element key prefix for this item.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets or replaces the label slot (plain text or custom `Slot::render`).
    pub fn label(mut self, label: impl Into<Slot>) -> Self {
        let slot: Slot = label.into();
        self.label = if slot.as_text() == Some("") {
            None
        } else {
            Some(slot)
        };
        self
    }

    /// Sets or replaces the content slot (plain text or custom `Slot::render` / `El`).
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets column span (`>= 1`).
    pub fn span(mut self, span: usize) -> Self {
        self.span = span.max(1);
        self
    }

    /// Sets row span (`>= 1`).
    pub fn rowspan(mut self, rowspan: usize) -> Self {
        self.rowspan = rowspan.max(1);
        self
    }

    /// Sets fixed column width in logical pixels (applies to label & content when bordered).
    pub fn width(mut self, width: f32) -> Self {
        self.width = (width.is_finite() && width > 0.0).then_some(width);
        self
    }

    /// Sets minimum column width in logical pixels.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = (min_width.is_finite() && min_width > 0.0).then_some(min_width);
        self
    }

    /// Sets label column width in logical pixels (overrides [`Descriptions::label_width`]).
    pub fn label_width(mut self, label_width: f32) -> Self {
        self.label_width = (label_width.is_finite() && label_width > 0.0).then_some(label_width);
        self
    }

    /// Sets content alignment (and default label alignment when `label_align` is unset).
    pub fn align(mut self, align: DescriptionsAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides label alignment independently from content alignment.
    pub fn label_align(mut self, align: DescriptionsAlign) -> Self {
        self.label_align = Some(align);
        self
    }

    /// Overrides label cell background color (matching `label-class-name` styling).
    pub fn label_bg(mut self, color: Color) -> Self {
        self.label_bg = Some(color);
        self
    }

    /// Overrides content cell background color (matching `class-name` styling).
    pub fn content_bg(mut self, color: Color) -> Self {
        self.content_bg = Some(color);
        self
    }

    /// Overrides label text color.
    pub fn label_color(mut self, color: Color) -> Self {
        self.label_color = Some(color);
        self
    }

    /// Overrides content text color.
    pub fn content_color(mut self, color: Color) -> Self {
        self.content_color = Some(color);
        self
    }

    /// Stores Element Plus `label-class-name` semantic metadata.
    pub fn label_class_name(mut self, class_name: impl Into<String>) -> Self {
        self.label_class_name = Some(class_name.into());
        self
    }

    /// Stores Element Plus `class-name` semantic metadata.
    pub fn class_name(mut self, class_name: impl Into<String>) -> Self {
        self.class_name = Some(class_name.into());
        self
    }

    /// Returns stored `label-class-name` semantic metadata, if any.
    pub fn label_class(&self) -> Option<&str> {
        self.label_class_name.as_deref()
    }

    /// Returns stored `class-name` semantic metadata, if any.
    pub fn content_class(&self) -> Option<&str> {
        self.class_name.as_deref()
    }

    /// Registers a modifier hook for a semantic sub-part of this item.
    pub fn customize_part(
        mut self,
        part: DescriptionsPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    fn has_label(&self) -> bool {
        match &self.label {
            None => false,
            Some(Slot::Text(s)) => !s.is_empty(),
            Some(Slot::Custom { .. }) => true,
        }
    }

    fn effective_label_align(&self) -> DescriptionsAlign {
        self.label_align.unwrap_or(self.align)
    }
}

/// Element Plus `2.14.10` `Descriptions` component displaying key-value pairs in a grid.
#[derive(Clone, Debug)]
pub struct Descriptions {
    key: Option<String>,
    border: bool,
    column: usize,
    direction: DescriptionsDirection,
    size: Option<ComponentSize>,
    title: Option<Slot>,
    extra: Option<Slot>,
    label_width: Option<f32>,
    selectable: bool,
    items: Vec<DescriptionsItem>,
    parts: PartModifiers<DescriptionsPart>,
}

impl Default for Descriptions {
    fn default() -> Self {
        Self::new()
    }
}

impl Descriptions {
    /// Creates a new `Descriptions` list (`column = 3`, `direction = Horizontal`, `selectable = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            border: false,
            column: 3,
            direction: DescriptionsDirection::Horizontal,
            size: None,
            title: None,
            extra: None,
            label_width: None,
            selectable: true,
            items: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the root Rune element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Toggles collapsed 1px table borders and shaded label cells.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets the number of `DescriptionsItem` columns per row (default `3`, clamped `>= 1`).
    pub fn column(mut self, column: usize) -> Self {
        self.column = column.max(1);
        self
    }

    /// Sets layout direction (`Horizontal` or `Vertical`).
    pub fn direction(mut self, direction: DescriptionsDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the component size (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the header title slot (top-left).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        let slot: Slot = title.into();
        self.title = if slot.as_text() == Some("") {
            None
        } else {
            Some(slot)
        };
        self
    }

    /// Sets the header extra slot (top-right).
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self {
        let slot: Slot = extra.into();
        self.extra = if slot.as_text() == Some("") {
            None
        } else {
            Some(slot)
        };
        self
    }

    /// Sets a default label column width in logical pixels for all items.
    pub fn label_width(mut self, label_width: f32) -> Self {
        self.label_width = (label_width.is_finite() && label_width > 0.0).then_some(label_width);
        self
    }

    /// Enables or disables drag-selection of plain-text labels and values (default `true`).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Appends a single [`DescriptionsItem`].
    pub fn item(mut self, item: DescriptionsItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`DescriptionsItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = DescriptionsItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Registers a modifier hook for the root element.
    pub fn customize_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Registers a modifier hook for a semantic sub-part.
    pub fn customize_part(
        mut self,
        part: DescriptionsPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the [`Descriptions`] element tree using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = DescriptionsMetrics::from_size(size);
        let column = self.column.max(1);
        let sel_tint = theme.primary.base.alpha(0.22);
        let root_key = self.key.as_deref();

        let mut root = col().w_full().min_w(0.0);
        if let Some(k) = root_key {
            root = root.key(k.to_owned());
        }

        if self.title.is_some() || self.extra.is_some() {
            let header = build_header(&self, &metrics, sel_tint, cx);
            root = root.child(header);
        }

        let table_layout = compute_layout(&self.items, column);
        let col_widths = compute_column_widths(&self.items, &table_layout, column, self.label_width);
        let body = build_body(
            &self,
            &table_layout,
            &col_widths,
            column,
            &metrics,
            sel_tint,
            cx,
        );
        root = root.child(body);

        self.parts.apply_root(root, theme)
    }
}

/// A single placed item within the logical `column`-wide descriptions grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PlacedCell {
    item_idx: usize,
    row: usize,
    col: usize,
    span: usize,
    rowspan: usize,
}

/// Logical row placement result mirroring Element Plus `description.vue::getRows()`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct TableLayout {
    rows: Vec<Vec<PlacedCell>>,
    total_rows: usize,
}

/// Per-column resolved width constraints (taking the max across single-span rows).
#[derive(Clone, Copy, Debug, Default)]
struct ColumnWidthSpec {
    label_width: Option<f32>,
    content_width: Option<f32>,
    min_width: Option<f32>,
}

/// Packs items into rows with exact Element Plus `span` clamping, `rowspan` occupancy,
/// and last-item trailing span expansion.
fn compute_layout(items: &[DescriptionsItem], column: usize) -> TableLayout {
    let column = column.max(1);
    if items.is_empty() {
        return TableLayout {
            rows: Vec::new(),
            total_rows: 0,
        };
    }

    let mut rows: Vec<Vec<PlacedCell>> = Vec::new();
    let mut temp: Vec<PlacedCell> = Vec::new();
    let mut occupied: Vec<Vec<bool>> = Vec::new();
    let mut cur_row: usize = 0;
    let mut cur_col: usize = 0;
    let mut total_span: usize = 0;

    let ensure_row = |occ: &mut Vec<Vec<bool>>, r: usize| {
        while occ.len() <= r {
            occ.push(vec![false; column]);
        }
    };

    for (index, item) in items.iter().enumerate() {
        ensure_row(&mut occupied, cur_row);
        while cur_col < column && occupied[cur_row][cur_col] {
            cur_col += 1;
        }
        if cur_col >= column {
            rows.push(std::mem::take(&mut temp));
            cur_row += 1;
            cur_col = 0;
            ensure_row(&mut occupied, cur_row);
            while cur_col < column && occupied[cur_row][cur_col] {
                cur_col += 1;
            }
        }

        // Count contiguous free slots from `cur_col`.
        let mut remaining = 0usize;
        while cur_col + remaining < column && !occupied[cur_row][cur_col + remaining] {
            remaining += 1;
        }
        if remaining == 0 {
            remaining = column - cur_col;
        }

        let raw_span = item.span.max(1);
        let rowspan = item.rowspan.max(1);
        let is_last = index + 1 == items.len();

        let eff_span = if is_last {
            // Fill the remainder of the current row so bordered tables never leave a trailing gap.
            // Mirrors `lastSpan = column - (totalSpan % column)` clamped cleanly to `remaining`.
            let mod_span = column - (total_span % column);
            mod_span.min(remaining).max(1)
        } else {
            raw_span.min(remaining).max(1)
        };

        // Mark occupancy across `cur_row..cur_row + rowspan` and `cur_col..cur_col + eff_span`.
        if rowspan > 1 {
            for r_off in 1..rowspan {
                ensure_row(&mut occupied, cur_row + r_off);
                for c_off in 0..eff_span {
                    if cur_col + c_off < column {
                        occupied[cur_row + r_off][cur_col + c_off] = true;
                        total_span += 1;
                    }
                }
            }
        }
        for c_off in 0..eff_span {
            if cur_col + c_off < column {
                occupied[cur_row][cur_col + c_off] = true;
            }
        }

        if !is_last {
            total_span += eff_span;
        }

        temp.push(PlacedCell {
            item_idx: index,
            row: cur_row,
            col: cur_col,
            span: eff_span,
            rowspan,
        });
        cur_col += eff_span;

        // Skip any occupied cells immediately ahead.
        while cur_col < column && occupied[cur_row][cur_col] {
            cur_col += 1;
        }

        if is_last {
            rows.push(std::mem::take(&mut temp));
        } else if cur_col >= column {
            rows.push(std::mem::take(&mut temp));
            cur_row += 1;
            cur_col = 0;
        }
    }

    let total_rows = rows.len();
    TableLayout { rows, total_rows }
}

fn compute_column_widths(
    items: &[DescriptionsItem],
    layout: &TableLayout,
    column: usize,
    default_label_width: Option<f32>,
) -> Vec<ColumnWidthSpec> {
    let mut specs = vec![ColumnWidthSpec::default(); column];
    for row_cells in &layout.rows {
        for cell in row_cells {
            if cell.span != 1 || cell.col >= column {
                continue;
            }
            let item = &items[cell.item_idx];
            let spec = &mut specs[cell.col];
            let lw = item.label_width.or(default_label_width).or(item.width);
            if let Some(v) = lw {
                spec.label_width = Some(spec.label_width.map_or(v, |prev| prev.max(v)));
            }
            if let Some(v) = item.width {
                spec.content_width = Some(spec.content_width.map_or(v, |prev| prev.max(v)));
            }
            if let Some(v) = item.min_width {
                spec.min_width = Some(spec.min_width.map_or(v, |prev| prev.max(v)));
            }
        }
    }
    specs
}

fn build_header(
    desc: &Descriptions,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let title_style = TextStyle::new(metrics.title_font_size, theme.font_weight_bold)
        .lh((metrics.title_font_size + 8.0).round());

    let mut header = row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(8.0)
        .mb(metrics.header_mb);
    if let Some(k) = desc.key.as_deref() {
        header = header.key(format!("{k}/header"));
    }

    let title_el = match &desc.title {
        Some(slot) => {
            let mut inner = slot.render_text_with(cx, |s, _| {
                let mut t = text(s.to_owned())
                    .font(title_style)
                    .color(theme.text_color_primary);
                if desc.selectable {
                    t = t.selectable(true).selection_color(sel_tint);
                }
                t
            });
            if let Some(k) = desc.key.as_deref() {
                inner = inner.key(format!("{k}/title"));
            }
            desc.parts.apply_part(DescriptionsPart::Title, inner, theme)
        }
        None => el().w(0.0),
    };
    header = header.child(title_el);

    if let Some(slot) = &desc.extra {
        let mut extra_el = slot.render_styled(cx, theme.font_base(), theme.text_color_regular);
        if let Some(k) = desc.key.as_deref() {
            extra_el = extra_el.key(format!("{k}/extra"));
        }
        header = header.child(desc.parts.apply_part(DescriptionsPart::Extra, extra_el, theme));
    }

    desc.parts.apply_part(DescriptionsPart::Header, header, theme)
}

fn build_body(
    desc: &Descriptions,
    layout: &TableLayout,
    col_widths: &[ColumnWidthSpec],
    column: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let mut table = col().w_full().min_w(0.0);
    if let Some(k) = desc.key.as_deref() {
        table = table.key(format!("{k}/table"));
    }
    if desc.border {
        table = table
            .border_sides([1.0, 0.0, 0.0, 1.0], theme.border_color_lighter)
            .border_layout();
    }

    // Partition logical rows into horizontal bands where no `rowspan` crosses band boundaries.
    let mut r = 0usize;
    while r < layout.total_rows {
        let mut band_end = r + 1;
        let mut idx = r;
        while idx < band_end {
            for cell in &layout.rows[idx] {
                let end = (cell.row + cell.rowspan).min(layout.total_rows);
                if end > band_end {
                    band_end = end;
                }
            }
            idx += 1;
        }

        let band_el = build_band(
            desc,
            layout,
            col_widths,
            column,
            r,
            band_end,
            metrics,
            sel_tint,
            cx,
        );
        table = table.child(band_el);
        r = band_end;
    }

    let table = desc.parts.apply_part(DescriptionsPart::Table, table, theme);
    let mut body = col()
        .w_full()
        .min_w(0.0)
        .fill(theme.fill_color_blank)
        .child(table);
    if desc.selectable {
        body = body.selection_group(true);
    }
    if let Some(k) = desc.key.as_deref() {
        body = body.key(format!("{k}/body"));
    }
    desc.parts.apply_part(DescriptionsPart::Body, body, theme)
}

#[allow(clippy::too_many_arguments)]
fn build_band(
    desc: &Descriptions,
    layout: &TableLayout,
    col_widths: &[ColumnWidthSpec],
    column: usize,
    band_start: usize,
    band_end: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
) -> El {
    let band_height = band_end - band_start;
    if band_height == 1 {
        let row_cells = &layout.rows[band_start];
        return match desc.direction {
            DescriptionsDirection::Horizontal => {
                build_horizontal_row(desc, row_cells, col_widths, column, metrics, sel_tint, cx, band_start)
            }
            DescriptionsDirection::Vertical => {
                build_vertical_row(desc, row_cells, col_widths, column, metrics, sel_tint, cx, band_start)
            }
        };
    }

    // Multi-row band: separate top-row cells whose `rowspan` spans the full band height.
    let top_row = &layout.rows[band_start];
    let has_left_span = top_row
        .first()
        .is_some_and(|c| c.col == 0 && c.rowspan > 1);

    if !has_left_span {
        // Fallback: render rows sequentially inside the band.
        let mut stacked = col().w_full().min_w(0.0);
        for r in band_start..band_end {
            let row_el = match desc.direction {
                DescriptionsDirection::Horizontal => {
                    build_horizontal_row(desc, &layout.rows[r], col_widths, column, metrics, sel_tint, cx, r)
                }
                DescriptionsDirection::Vertical => {
                    build_vertical_row(desc, &layout.rows[r], col_widths, column, metrics, sel_tint, cx, r)
                }
            };
            stacked = stacked.child(row_el);
        }
        return stacked;
    }

    // Collect contiguous leading cells in `top_row` that span the full band.
    let mut left_cells = Vec::new();
    let mut split_col = 0usize;
    for cell in top_row {
        if cell.col == split_col && cell.rowspan >= band_height {
            left_cells.push(*cell);
            split_col += cell.span;
        } else {
            break;
        }
    }

    if left_cells.is_empty() || split_col >= column {
        let mut stacked = col().w_full().min_w(0.0);
        for r in band_start..band_end {
            let row_el = match desc.direction {
                DescriptionsDirection::Horizontal => {
                    build_horizontal_row(desc, &layout.rows[r], col_widths, column, metrics, sel_tint, cx, r)
                }
                DescriptionsDirection::Vertical => {
                    build_vertical_row(desc, &layout.rows[r], col_widths, column, metrics, sel_tint, cx, r)
                }
            };
            stacked = stacked.child(row_el);
        }
        return stacked;
    }

    let sub_cols = column - split_col;
    let right_col_widths = &col_widths[split_col..];

    match desc.direction {
        DescriptionsDirection::Horizontal => {
            let mut left_wrap = row().items_stretch().min_w(0.0);
            let mut fixed_left_total = 0.0f32;
            let mut all_fixed = true;
            for lc in &left_cells {
                let item = &desc.items[lc.item_idx];
                let (l_el, c_el, lw_fixed, cw_fixed) =
                    build_horiz_bordered_or_plain_pair(desc, *lc, item, col_widths, metrics, sel_tint, cx);
                if desc.border {
                    match (lw_fixed, cw_fixed) {
                        (Some(lw), Some(cw)) => fixed_left_total += lw + cw,
                        _ => all_fixed = false,
                    }
                    left_wrap = left_wrap.child(l_el).child(c_el);
                } else {
                    if let Some(cw) = cw_fixed {
                        fixed_left_total += cw;
                    } else {
                        all_fixed = false;
                    }
                    left_wrap = left_wrap.child(l_el);
                }
            }
            if all_fixed && fixed_left_total > 0.0 {
                left_wrap = left_wrap.w(fixed_left_total).shrink_by(0.0);
            } else {
                left_wrap = left_wrap.w(0.0).grow(split_col as f32).min_w(0.0);
            }

            let mut right_stack = col().w(0.0).grow(if all_fixed && fixed_left_total > 0.0 {
                1.0
            } else {
                sub_cols as f32
            }).min_w(0.0);

            for r in band_start..band_end {
                let sub_cells: Vec<PlacedCell> = layout.rows[r]
                    .iter()
                    .copied()
                    .filter(|c| c.col >= split_col)
                    .map(|mut c| {
                        c.col -= split_col;
                        c
                    })
                    .collect();
                right_stack = right_stack.child(
                    build_horizontal_row(
                        desc,
                        &sub_cells,
                        right_col_widths,
                        sub_cols,
                        metrics,
                        sel_tint,
                        cx,
                        r,
                    )
                    .grow(1.0),
                );
            }

            let mut band_row = row().w_full().min_w(0.0).items_stretch();
            if let Some(k) = desc.key.as_deref() {
                band_row = band_row.key(format!("{k}/band-{band_start}"));
            }
            band_row.child(left_wrap).child(right_stack)
        }
        DescriptionsDirection::Vertical => {
            // Top label row spans full width so all row-0 labels share exact height.
            let label_row = build_vertical_label_row(
                desc,
                top_row,
                col_widths,
                column,
                metrics,
                sel_tint,
                cx,
                band_start,
            );

            // Below row-0 labels: spanning content cell(s) stretch alongside stacked sub-rows.
            let mut left_content = row().items_stretch().min_w(0.0);
            let mut fixed_left_total = 0.0f32;
            let mut all_fixed = true;
            for lc in &left_cells {
                let item = &desc.items[lc.item_idx];
                let spec = &col_widths[lc.col];
                let w_fixed = spec.content_width.or(item.width);
                if let Some(w) = w_fixed {
                    fixed_left_total += w;
                } else {
                    all_fixed = false;
                }
                let c_el = build_vertical_content_cell(
                    desc,
                    *lc,
                    item,
                    w_fixed,
                    spec.min_width.or(item.min_width),
                    metrics,
                    sel_tint,
                    cx,
                );
                left_content = left_content.child(c_el);
            }
            if all_fixed && fixed_left_total > 0.0 {
                left_content = left_content.w(fixed_left_total).shrink_by(0.0);
            } else {
                left_content = left_content.w(0.0).grow(split_col as f32).min_w(0.0);
            }

            let mut right_stack = col()
                .w(0.0)
                .grow(if all_fixed && fixed_left_total > 0.0 {
                    1.0
                } else {
                    sub_cols as f32
                })
                .min_w(0.0);

            for r in band_start..band_end {
                let sub_cells: Vec<PlacedCell> = layout.rows[r]
                    .iter()
                    .copied()
                    .filter(|c| c.col >= split_col)
                    .map(|mut c| {
                        c.col -= split_col;
                        c
                    })
                    .collect();
                if r > band_start {
                    right_stack = right_stack.child(build_vertical_label_row(
                        desc,
                        &sub_cells,
                        right_col_widths,
                        sub_cols,
                        metrics,
                        sel_tint,
                        cx,
                        r,
                    ));
                }
                right_stack = right_stack.child(build_vertical_content_row(
                    desc,
                    &sub_cells,
                    right_col_widths,
                    sub_cols,
                    metrics,
                    sel_tint,
                    cx,
                    r,
                ));
            }

            let mut band_col = col().w_full().min_w(0.0);
            if let Some(k) = desc.key.as_deref() {
                band_col = band_col.key(format!("{k}/band-{band_start}"));
            }
            band_col
                .child(label_row)
                .child(row().w_full().min_w(0.0).items_stretch().child(left_content).child(right_stack))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_horizontal_row(
    desc: &Descriptions,
    cells: &[PlacedCell],
    col_widths: &[ColumnWidthSpec],
    _column: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
    row_idx: usize,
) -> El {
    let mut r_el = row().w_full().min_w(0.0).items_stretch();
    if let Some(k) = desc.key.as_deref() {
        r_el = r_el.key(format!("{k}/row-{row_idx}"));
    }

    for cell in cells {
        let item = &desc.items[cell.item_idx];
        if desc.border {
            let (label_el, content_el, _, _) =
                build_horiz_bordered_or_plain_pair(desc, *cell, item, col_widths, metrics, sel_tint, cx);
            r_el = r_el.child(label_el).child(content_el);
        } else {
            let (both_el, _, _, _) =
                build_horiz_bordered_or_plain_pair(desc, *cell, item, col_widths, metrics, sel_tint, cx);
            r_el = r_el.child(both_el);
        }
    }

    r_el
}

/// Returns `(label_or_both, content_if_bordered, fixed_label_w, fixed_content_w)`.
fn build_horiz_bordered_or_plain_pair(
    desc: &Descriptions,
    cell: PlacedCell,
    item: &DescriptionsItem,
    col_widths: &[ColumnWidthSpec],
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
) -> (El, El, Option<f32>, Option<f32>) {
    let theme = cx.theme();
    let spec = col_widths.get(cell.col).copied().unwrap_or_default();
    let min_w = item.min_width.or(spec.min_width).unwrap_or(0.0);
    let cell_prefix = cell_key_prefix(desc.key.as_deref(), item, cell.item_idx);
    let text_style = TextStyle::new(metrics.cell_font_size, 400.0).lh(metrics.cell_line_height);
    let label_style = TextStyle::new(
        metrics.cell_font_size,
        if desc.border {
            theme.font_weight_bold
        } else {
            400.0
        },
    )
    .lh(metrics.cell_line_height);

    if desc.border {
        let lw_fixed = item
            .label_width
            .or(desc.label_width)
            .or(spec.label_width)
            .or(item.width);
        let cw_fixed = if cell.span == 1 {
            item.width.or(spec.content_width)
        } else {
            None
        };

        let label_align = item.effective_label_align();
        let content_align = item.align;

        let label_bg = item.label_bg.unwrap_or(theme.fill_color_light);
        let label_fg = item.label_color.unwrap_or(theme.text_color_regular);
        let content_bg = item.content_bg.unwrap_or(theme.fill_color_blank);
        let content_fg = item.content_color.unwrap_or(theme.text_color_primary);

        let mut label_cell = col()
            .key(format!("{cell_prefix}/label"))
            .px(metrics.bordered_pad_x)
            .py(metrics.bordered_pad_y)
            .fill(label_bg)
            .border_sides([0.0, 1.0, 1.0, 0.0], theme.border_color_lighter)
            .border_layout()
            .justify_center();
        label_cell = label_align.apply_cross(label_cell);
        label_cell = match lw_fixed {
            Some(w) => label_cell.w(w.max(min_w)).shrink_by(0.0).min_w(min_w),
            None => label_cell.w_fit().shrink_by(0.0).min_w(min_w),
        };

        if let Some(slot) = &item.label {
            if item.has_label() {
                let inner = render_slot_text(
                    slot,
                    cx,
                    label_style,
                    label_fg,
                    label_align.to_rune_align(),
                    desc.selectable,
                    sel_tint,
                );
                label_cell = label_cell.child(inner);
            }
        }
        let label_cell = item.parts.apply_part(
            DescriptionsPart::Label,
            desc.parts.apply_part(DescriptionsPart::Label, label_cell, theme),
            theme,
        );

        let mut content_cell = col()
            .key(format!("{cell_prefix}/content"))
            .px(metrics.bordered_pad_x)
            .py(metrics.bordered_pad_y)
            .fill(content_bg)
            .border_sides([0.0, 1.0, 1.0, 0.0], theme.border_color_lighter)
            .border_layout()
            .justify_center();
        content_cell = content_align.apply_cross(content_cell);
        let content_weight = cell.span as f32;
        content_cell = apply_cell_width(content_cell, cw_fixed, min_w, content_weight.max(0.2));

        if let Some(slot) = &item.content {
            let inner = render_slot_text(
                slot,
                cx,
                text_style,
                content_fg,
                content_align.to_rune_align(),
                desc.selectable,
                sel_tint,
            );
            content_cell = content_cell.child(inner);
        }
        let content_cell = item.parts.apply_part(
            DescriptionsPart::Content,
            desc.parts.apply_part(DescriptionsPart::Content, content_cell, theme),
            theme,
        );

        (label_cell, content_cell, lw_fixed, cw_fixed)
    } else {
        let align = item.align;
        let cw_fixed = if cell.span == 1 {
            item.width.or(spec.content_width)
        } else {
            None
        };
        let label_fg = item.label_color.unwrap_or(theme.text_color_primary);
        let content_fg = item.content_color.unwrap_or(theme.text_color_regular);

        let mut both = row()
            .key(format!("{cell_prefix}/cell"))
            .pb(metrics.cell_pb)
            .pr(12.0)
            .items_start();
        both = align.apply_main(both);
        both = apply_cell_width(both, cw_fixed, min_w, cell.span as f32);

        if let Some(slot) = &item.label {
            if item.has_label() {
                let mut l_wrap = col()
                    .key(format!("{cell_prefix}/label"))
                    .mr(metrics.label_mr)
                    .shrink_by(0.0);
                if let Some(lw) = item.label_width.or(desc.label_width) {
                    l_wrap = l_wrap.w(lw);
                }
                let inner = render_slot_text(
                    slot,
                    cx,
                    label_style,
                    label_fg,
                    align.to_rune_align(),
                    desc.selectable,
                    sel_tint,
                );
                l_wrap = l_wrap.child(inner);
                both = both.child(item.parts.apply_part(
                    DescriptionsPart::Label,
                    desc.parts.apply_part(DescriptionsPart::Label, l_wrap, theme),
                    theme,
                ));
            }
        }

        if let Some(slot) = &item.content {
            let mut c_wrap = col().key(format!("{cell_prefix}/content")).min_w(0.0);
            if align == DescriptionsAlign::Left {
                c_wrap = c_wrap.grow(1.0);
            }
            let inner = render_slot_text(
                slot,
                cx,
                text_style,
                content_fg,
                align.to_rune_align(),
                desc.selectable,
                sel_tint,
            );
            c_wrap = c_wrap.child(inner);
            both = both.child(item.parts.apply_part(
                DescriptionsPart::Content,
                desc.parts.apply_part(DescriptionsPart::Content, c_wrap, theme),
                theme,
            ));
        }

        let both = item.parts.apply_part(
            DescriptionsPart::Cell,
            desc.parts.apply_part(DescriptionsPart::Cell, both, theme),
            theme,
        );
        (both, el().w(0.0), None, cw_fixed)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_vertical_row(
    desc: &Descriptions,
    cells: &[PlacedCell],
    col_widths: &[ColumnWidthSpec],
    column: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
    row_idx: usize,
) -> El {
    let mut wrap = col().w_full().min_w(0.0);
    if let Some(k) = desc.key.as_deref() {
        wrap = wrap.key(format!("{k}/vrow-{row_idx}"));
    }
    wrap.child(build_vertical_label_row(
        desc, cells, col_widths, column, metrics, sel_tint, cx, row_idx,
    ))
    .child(build_vertical_content_row(
        desc, cells, col_widths, column, metrics, sel_tint, cx, row_idx,
    ))
}

#[allow(clippy::too_many_arguments)]
fn build_vertical_label_row(
    desc: &Descriptions,
    cells: &[PlacedCell],
    col_widths: &[ColumnWidthSpec],
    _column: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
    row_idx: usize,
) -> El {
    let theme = cx.theme();
    let label_style = TextStyle::new(
        metrics.cell_font_size,
        if desc.border {
            theme.font_weight_bold
        } else {
            400.0
        },
    )
    .lh(metrics.cell_line_height);

    let mut r_el = row().w_full().min_w(0.0).items_stretch();
    if let Some(k) = desc.key.as_deref() {
        r_el = r_el.key(format!("{k}/vlabel-row-{row_idx}"));
    }

    for cell in cells {
        let item = &desc.items[cell.item_idx];
        let spec = col_widths.get(cell.col).copied().unwrap_or_default();
        let w_fixed = if cell.span == 1 {
            item.label_width
                .or(desc.label_width)
                .or(item.width)
                .or(spec.label_width)
        } else {
            None
        };
        let min_w = item.min_width.or(spec.min_width).unwrap_or(0.0);
        let label_align = item.effective_label_align();
        let cell_prefix = cell_key_prefix(desc.key.as_deref(), item, cell.item_idx);

        let mut l_cell = col().key(format!("{cell_prefix}/label")).justify_center();
        if desc.border {
            l_cell = l_cell
                .px(metrics.bordered_pad_x)
                .py(metrics.bordered_pad_y)
                .fill(item.label_bg.unwrap_or(theme.fill_color_light))
                .border_sides([0.0, 1.0, 1.0, 0.0], theme.border_color_lighter)
                .border_layout();
        } else {
            l_cell = l_cell.pb(metrics.vertical_label_pb).pr(12.0);
        }
        l_cell = label_align.apply_cross(l_cell);
        l_cell = apply_cell_width(l_cell, w_fixed, min_w, cell.span as f32);

        if let Some(slot) = &item.label {
            if item.has_label() {
                let fg = item.label_color.unwrap_or(if desc.border {
                    theme.text_color_regular
                } else {
                    theme.text_color_primary
                });
                let inner = render_slot_text(
                    slot,
                    cx,
                    label_style,
                    fg,
                    label_align.to_rune_align(),
                    desc.selectable,
                    sel_tint,
                );
                l_cell = l_cell.child(inner);
            }
        }
        let l_cell = item.parts.apply_part(
            DescriptionsPart::Label,
            desc.parts.apply_part(DescriptionsPart::Label, l_cell, theme),
            theme,
        );
        r_el = r_el.child(l_cell);
    }

    r_el
}

#[allow(clippy::too_many_arguments)]
fn build_vertical_content_row(
    desc: &Descriptions,
    cells: &[PlacedCell],
    col_widths: &[ColumnWidthSpec],
    _column: usize,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
    row_idx: usize,
) -> El {
    let mut r_el = row().w_full().min_w(0.0).items_stretch();
    if let Some(k) = desc.key.as_deref() {
        r_el = r_el.key(format!("{k}/vcontent-row-{row_idx}"));
    }

    for cell in cells {
        let item = &desc.items[cell.item_idx];
        let spec = col_widths.get(cell.col).copied().unwrap_or_default();
        let w_fixed = if cell.span == 1 {
            item.width.or(spec.content_width)
        } else {
            None
        };
        let c_el = build_vertical_content_cell(
            desc,
            *cell,
            item,
            w_fixed,
            item.min_width.or(spec.min_width),
            metrics,
            sel_tint,
            cx,
        );
        r_el = r_el.child(c_el);
    }

    r_el
}

#[allow(clippy::too_many_arguments)]
fn build_vertical_content_cell(
    desc: &Descriptions,
    cell: PlacedCell,
    item: &DescriptionsItem,
    w_fixed: Option<f32>,
    min_w: Option<f32>,
    metrics: &DescriptionsMetrics,
    sel_tint: Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let text_style = TextStyle::new(metrics.cell_font_size, 400.0).lh(metrics.cell_line_height);
    let align = item.align;
    let cell_prefix = cell_key_prefix(desc.key.as_deref(), item, cell.item_idx);

    let mut c_cell = col().key(format!("{cell_prefix}/content")).justify_center();
    if desc.border {
        c_cell = c_cell
            .px(metrics.bordered_pad_x)
            .py(metrics.bordered_pad_y)
            .fill(item.content_bg.unwrap_or(theme.fill_color_blank))
            .border_sides([0.0, 1.0, 1.0, 0.0], theme.border_color_lighter)
            .border_layout();
    } else {
        c_cell = c_cell.pb(metrics.cell_pb).pr(12.0);
    }
    c_cell = align.apply_cross(c_cell);
    c_cell = apply_cell_width(c_cell, w_fixed, min_w.unwrap_or(0.0), cell.span as f32);

    if let Some(slot) = &item.content {
        let fg = item.content_color.unwrap_or(if desc.border {
            theme.text_color_primary
        } else {
            theme.text_color_regular
        });
        let inner = render_slot_text(
            slot,
            cx,
            text_style,
            fg,
            align.to_rune_align(),
            desc.selectable,
            sel_tint,
        );
        c_cell = c_cell.child(inner);
    }

    item.parts.apply_part(
        DescriptionsPart::Content,
        desc.parts.apply_part(DescriptionsPart::Content, c_cell, theme),
        theme,
    )
}

fn apply_cell_width(node: El, fixed_w: Option<f32>, min_w: f32, flex_weight: f32) -> El {
    match fixed_w {
        Some(w) => node.w(w.max(min_w)).shrink_by(0.0).min_w(min_w),
        None => node.w(0.0).grow(flex_weight.max(0.1)).min_w(min_w),
    }
}

fn render_slot_text(
    slot: &Slot,
    cx: &UiCtx,
    style: TextStyle,
    color: Color,
    align: Align,
    selectable: bool,
    sel_tint: Color,
) -> El {
    slot.render_text_with(cx, |s, _| {
        let mut t = text(s.to_owned())
            .font(style)
            .color(color)
            .align(align)
            .wrap();
        if selectable {
            t = t.selectable(true).selection_color(sel_tint);
        }
        t
    })
}

fn cell_key_prefix(root_key: Option<&str>, item: &DescriptionsItem, idx: usize) -> String {
    if let Some(k) = item.key.as_deref() {
        return k.to_owned();
    }
    match root_key {
        Some(rk) => format!("{rk}/item-{idx}"),
        None => format!("ep-desc-item-{idx}"),
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use ep_tokens::types::to_hex;

    #[test]
    fn metrics_match_element_plus_2_14_10_scss() {
        let lg = DescriptionsMetrics::from_size(ComponentSize::Large);
        assert_eq!(lg.header_mb, 20.0);
        assert_eq!(lg.title_font_size, 16.0);
        assert_eq!(lg.cell_font_size, 14.0);
        assert_eq!(lg.cell_pb, 16.0);
        assert_eq!(lg.bordered_pad_y, 12.0);
        assert_eq!(lg.bordered_pad_x, 15.0);
        assert_eq!(lg.label_mr, 16.0);
        assert_eq!(lg.vertical_label_pb, 8.0);

        let def = DescriptionsMetrics::from_size(ComponentSize::Default);
        assert_eq!(def.header_mb, 16.0);
        assert_eq!(def.title_font_size, 16.0);
        assert_eq!(def.cell_font_size, 14.0);
        assert_eq!(def.cell_pb, 12.0);
        assert_eq!(def.bordered_pad_y, 8.0);
        assert_eq!(def.bordered_pad_x, 11.0);
        assert_eq!(def.label_mr, 16.0);
        assert_eq!(def.vertical_label_pb, 6.0);

        let sm = DescriptionsMetrics::from_size(ComponentSize::Small);
        assert_eq!(sm.header_mb, 12.0);
        assert_eq!(sm.title_font_size, 14.0);
        assert_eq!(sm.cell_font_size, 12.0);
        assert_eq!(sm.cell_pb, 8.0);
        assert_eq!(sm.bordered_pad_y, 4.0);
        assert_eq!(sm.bordered_pad_x, 7.0);
        assert_eq!(sm.label_mr, 12.0);
        assert_eq!(sm.vertical_label_pb, 4.0);
    }

    #[test]
    fn layout_packs_span_and_last_item_expansion() {
        let items = vec![
            DescriptionsItem::new("1", "a"),
            DescriptionsItem::new("2", "b").span(2),
            DescriptionsItem::new("3", "c"),
            DescriptionsItem::new("4", "d"),
        ];
        let layout = compute_layout(&items, 3);
        assert_eq!(layout.total_rows, 2);
        assert_eq!(layout.rows[0].len(), 2);
        assert_eq!(layout.rows[0][0].span, 1);
        assert_eq!(layout.rows[0][1].span, 2);
        assert_eq!(layout.rows[1].len(), 2);
        assert_eq!(layout.rows[1][0].span, 1);
        assert_eq!(layout.rows[1][1].span, 2);
    }

    #[test]
    fn layout_handles_rowspan_2_like_official_demo() {
        let items = vec![
            DescriptionsItem::new("Photo", "img").rowspan(2).width(140.0),
            DescriptionsItem::new("Username", "kooriookami"),
            DescriptionsItem::new("Telephone", "18100000000"),
            DescriptionsItem::new("Place", "Suzhou"),
            DescriptionsItem::new("Remarks", "School"),
            DescriptionsItem::new("Address", "No.1188"),
        ];
        let layout = compute_layout(&items, 3);
        assert_eq!(layout.total_rows, 3);
        assert_eq!(layout.rows[0].len(), 3);
        assert_eq!(layout.rows[0][0].col, 0);
        assert_eq!(layout.rows[0][0].rowspan, 2);
        assert_eq!(layout.rows[0][1].col, 1);
        assert_eq!(layout.rows[0][2].col, 2);
        assert_eq!(layout.rows[1].len(), 2);
        assert_eq!(layout.rows[1][0].col, 1);
        assert_eq!(layout.rows[1][1].col, 2);
        assert_eq!(layout.rows[2].len(), 1);
        assert_eq!(layout.rows[2][0].col, 0);
        assert_eq!(layout.rows[2][0].span, 3);
    }

    #[test]
    fn renders_horizontal_and_vertical_without_duplicate_keys() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let ui = UiCtx::standalone(&ElTheme::light());
            let horiz = Descriptions::new()
                .key("d-horiz")
                .title("User Info")
                .extra("Action")
                .border(true)
                .column(3)
                .item(DescriptionsItem::new("Username", "kooriookami"))
                .item(DescriptionsItem::new("Telephone", "18100000000"))
                .item(DescriptionsItem::new("Place", "Suzhou"))
                .item(DescriptionsItem::new("Remarks", "School"))
                .item(DescriptionsItem::new("Address", "No.1188, Wuzhong Avenue"))
                .build(&ui);

            let vert = Descriptions::new()
                .key("d-vert")
                .title("Vertical")
                .direction(DescriptionsDirection::Vertical)
                .border(true)
                .column(3)
                .item(DescriptionsItem::new("Photo", "img").rowspan(2).width(140.0).align(DescriptionsAlign::Center))
                .item(DescriptionsItem::new("Username", "kooriookami"))
                .item(DescriptionsItem::new("Telephone", "18100000000"))
                .item(DescriptionsItem::new("Place", "Suzhou"))
                .item(DescriptionsItem::new("Remarks", "School"))
                .item(DescriptionsItem::new("Address", "No.1188"))
                .build(&ui);

            col().w(800.0).gap(16.0).child(horiz).child(vert)
        }

        let mut rt = Runtime::new(St, view, (800.0, 600.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty(), "duplicate keys: {:?}", rt.duplicate_keys());
        let els = rt.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("d-horiz/header")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("d-horiz/title")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("d-horiz/extra")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("d-vert/band-0")));
    }

    #[test]
    fn empty_label_omits_label_node_and_dark_theme_resolves() {
        let dark = ElTheme::dark();
        assert_eq!(to_hex(dark.fill_color_blank), "#141414");
        assert_ne!(dark.fill_color_light, dark.fill_color_blank);

        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let ui = UiCtx::standalone(&ElTheme::dark());
            Descriptions::new()
                .key("d-empty")
                .column(3)
                .item(DescriptionsItem::empty().content("Only value"))
                .item(DescriptionsItem::new("", "Also value"))
                .build(&ui)
        }

        let mut rt = Runtime::new(St, view, (600.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("d-empty/item-0/label")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("d-empty/item-1/label")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("d-empty/item-0/content")));
    }

    #[test]
    fn customized_style_and_alignment_inherit_properly() {
        let item = DescriptionsItem::new("Username", "kooriookami")
            .align(DescriptionsAlign::Center)
            .label_align(DescriptionsAlign::Right)
            .width(150.0);
        assert_eq!(item.effective_label_align(), DescriptionsAlign::Right);

        let item_inherit = DescriptionsItem::new("Place", "Suzhou").align(DescriptionsAlign::Center);
        assert_eq!(item_inherit.effective_label_align(), DescriptionsAlign::Center);
    }

    #[test]
    fn empty_descriptions_renders_cleanly_at_narrow_width() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let ui = UiCtx::standalone(&ElTheme::light());
            Descriptions::new().key("d-none").build(&ui)
        }

        let mut rt = Runtime::new(St, view, (480.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("d-none")));
    }
}
