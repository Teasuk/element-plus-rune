//! Interactive Element Plus `2.14.10` `Table` documentation page.
//!
//! Mirrors all 25 official demos in `.ref/element-plus/docs/examples/table/`:
//! `basic`, `striped`, `with-border`, `with-status`, `fixed-header`, `fixed-column`,
//! `fixed-column-and-header`, `fixed-header-with-fluid-header`, `grouping-header`,
//! `fixed-column-and-group-header`, `single-select`, `multi-select`, `sort`, `filter`,
//! `custom-column`, `custom-header`, `expandable-row`, `tree-and-lazy`, `check-strictly`,
//! `summary`, `rowspan-and-colspan`, `custom-index`, `show-overflow-tooltip`,
//! `tooltip-formatter`, and `table-layout`.

use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonType, Link, LinkType};
use element_plus_rune::data::table::{TableLayout, TableTooltipData, TableTreeProps};
use element_plus_rune::data::{
    Table, TableColumn, TableColumnAlign, TableFilterOption, TableSortOrder, Tag,
};
use element_plus_rune::feedback::Popover;
use element_plus_rune::form::{Input, RadioButton, RadioGroup};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DOC_STATE_KEY: &str = "ep-doc-table-ui";

#[derive(Clone, Debug)]
struct TableDocState {
    last_action: String,
    selected_count: usize,
    current_row: Option<String>,
    parent_border: bool,
    child_border: bool,
    size_idx: usize,
    check_strictly: bool,
    custom_header_search: String,
    table_layout_auto: bool,
    fluid_rows: Vec<(u64, String)>,
    fluid_next_id: u64,
    fluid_day: u32,
}

impl Default for TableDocState {
    fn default() -> Self {
        Self {
            last_action: "None".to_owned(),
            selected_count: 0,
            current_row: None,
            parent_border: false,
            child_border: false,
            size_idx: 1,
            check_strictly: false,
            custom_header_search: String::new(),
            table_layout_auto: false,
            fluid_rows: vec![
                (1, "2016-05-01".to_owned()),
                (2, "2016-05-02".to_owned()),
                (3, "2016-05-03".to_owned()),
            ],
            fluid_next_id: 4,
            fluid_day: 3,
        }
    }
}

impl TableDocState {
    fn component_size(&self) -> ComponentSize {
        match self.size_idx {
            0 => ComponentSize::Large,
            2 => ComponentSize::Small,
            _ => ComponentSize::Default,
        }
    }
}

#[derive(Clone)]
struct UserRow {
    id: &'static str,
    date: &'static str,
    name: &'static str,
    state: &'static str,
    city: &'static str,
    address: &'static str,
    zip: &'static str,
    tag: &'static str,
}

#[derive(Clone)]
struct ProductRow {
    id: &'static str,
    name: &'static str,
    amount1: f64,
    amount2: f64,
    amount3: f64,
}

#[derive(Clone)]
struct FamilyMember {
    name: &'static str,
    state: &'static str,
    city: &'static str,
    address: &'static str,
    zip: &'static str,
}

#[derive(Clone)]
struct TreeUserRow {
    id: &'static str,
    date: &'static str,
    name: &'static str,
    address: &'static str,
    has_children: bool,
    children: Vec<TreeUserRow>,
}

#[derive(Clone)]
struct OverflowUserRow {
    date: &'static str,
    name: &'static str,
    address: &'static str,
}

#[derive(Clone)]
struct TooltipFmtRow {
    address: &'static str,
    tags: &'static [&'static str],
    url: &'static str,
}

fn users_4() -> Vec<UserRow> {
    vec![
        UserRow {
            id: "1",
            date: "2016-05-03",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
        UserRow {
            id: "2",
            date: "2016-05-02",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Office",
        },
        UserRow {
            id: "3",
            date: "2016-05-04",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
        UserRow {
            id: "4",
            date: "2016-05-01",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Office",
        },
    ]
}

fn users_7() -> Vec<UserRow> {
    let mut rows = users_4();
    rows.extend([
        UserRow {
            id: "5",
            date: "2016-05-08",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
        UserRow {
            id: "6",
            date: "2016-05-06",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Office",
        },
        UserRow {
            id: "7",
            date: "2016-05-07",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
    ]);
    rows
}

fn products_5() -> Vec<ProductRow> {
    vec![
        ProductRow {
            id: "12987122",
            name: "Tom",
            amount1: 234.0,
            amount2: 3.2,
            amount3: 10.0,
        },
        ProductRow {
            id: "12987123",
            name: "Tom",
            amount1: 165.0,
            amount2: 4.43,
            amount3: 12.0,
        },
        ProductRow {
            id: "12987124",
            name: "Tom",
            amount1: 324.0,
            amount2: 1.9,
            amount3: 9.0,
        },
        ProductRow {
            id: "12987125",
            name: "Tom",
            amount1: 621.0,
            amount2: 2.2,
            amount3: 17.0,
        },
        ProductRow {
            id: "12987126",
            name: "Tom",
            amount1: 539.0,
            amount2: 4.1,
            amount3: 15.0,
        },
    ]
}

fn family_rows() -> Vec<FamilyMember> {
    vec![
        FamilyMember {
            name: "Jerry",
            state: "California",
            city: "San Francisco",
            address: "3650 21st St, San Francisco",
            zip: "CA 94114",
        },
        FamilyMember {
            name: "Spike",
            state: "California",
            city: "San Francisco",
            address: "3650 21st St, San Francisco",
            zip: "CA 94114",
        },
        FamilyMember {
            name: "Tyke",
            state: "California",
            city: "San Francisco",
            address: "3650 21st St, San Francisco",
            zip: "CA 94114",
        },
    ]
}

fn doc_state(cx: &UiCtx) -> TableDocState {
    cx.store()
        .get_or_insert_with(cx.scope(), DOC_STATE_KEY, TableDocState::default)
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ui = doc_state(cx);
    let active_size = ui.component_size();

    let subtitle = if is_zh {
        "用于展示多条结构类似的数据，支持排序、筛选、对比、固定列/表头、多选、展开行、合计行与自定义单元格浮层。"
    } else {
        "Display multiple data with similar format. Supports sorting, filtering, fixed header/columns, selection, expandable rows, summaries, and custom cell overlays."
    };

    let store_sz = cx.store().clone();
    let scope_sz = cx.scope().to_owned();
    let status_bar = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "最近操作" } else { "Last action" },
                ui.last_action
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "已选行数" } else { "Selected" },
                ui.selected_count
            ),
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        ))
        .child(
            row().gap(6.0).center_y().children(
                [(0, "Large"), (1, "Default"), (2, "Small")]
                    .into_iter()
                    .map(move |(idx, lbl)| {
                        let st = store_sz.clone();
                        let sc = scope_sz.clone();
                        Button::new(lbl)
                            .key(format!("tbl-doc-size-{lbl}"))
                            .size(ComponentSize::Small)
                            .button_type(if ui.size_idx == idx {
                                ButtonType::Primary
                            } else {
                                ButtonType::Default
                            })
                            .plain(ui.size_idx != idx)
                            .on_press_any(move |_| {
                                st.update(&sc, DOC_STATE_KEY, TableDocState::default, |d| {
                                    d.size_idx = idx;
                                });
                            })
                            .build(cx)
                    }),
            ),
        );

    col()
        .key("ep-doc-table")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "table-demo-basic",
            if is_zh { "基础表格 (basic)" } else { "Basic table" },
            "Default table displaying structured rows with crisp bottom hairlines.",
            build_basic(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-striped",
            if is_zh { "带斑马纹表格 (striped)" } else { "Table with striped rows" },
            "Enable `stripe(true)` to alternate row backgrounds using `fill_color_lighter`.",
            build_striped(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-border",
            if is_zh { "带边框表格 (with-border)" } else { "Table with border" },
            "Enable `border(true)` for outer and vertical column gridlines.",
            build_border(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-status",
            if is_zh { "带状态表格 (with-status)" } else { "Table with status" },
            "Tint individual rows via `row_bg` to emphasize warning or success records.",
            build_with_status(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-fixed-header",
            if is_zh { "固定表头 (fixed-header)" } else { "Table with fixed header" },
            "Set `height(250.0)` to keep the header sticky with `OverlayScrollbar` scrolling.",
            build_fixed_header(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-fixed-column",
            if is_zh { "固定列 (fixed-column)" } else { "Table with fixed column" },
            "Pin leading/trailing columns (`TableColumnFixed::{Left, Right}`) with synced horizontal scroll and edge shadows.",
            build_fixed_column(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-single-select",
            if is_zh { "单选 (single-select)" } else { "Single select" },
            "Click any row to highlight it with `highlight_current_row(true)` and an index column.",
            build_single_select(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-multi-select",
            if is_zh { "多选 (multi-select)" } else { "Multiple select" },
            "Tri-state `CheckIndicator` header checkbox with indeterminate state and per-row `row_selectable`.",
            build_multi_select(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-sort",
            if is_zh { "排序 (sort)" } else { "Sorting" },
            "Cycles `None -> Ascending -> Descending -> None` with `default_sort` and dual caret indicators.",
            build_sort(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-filter",
            if is_zh { "筛选 (filter)" } else { "Filter" },
            "Anchored `PopperFrame` filter menus with multi-select checkboxes and localized Confirm/Reset buttons.",
            build_filter(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-custom-column",
            if is_zh { "自定义列模板 (custom-column)" } else { "Custom column template" },
            "Custom cell renderers receive `&UiCtx`, enabling inline icons, hover `Popover` overlays, and action buttons.",
            build_custom_column(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-expandable",
            if is_zh { "展开行 (expandable-row)" } else { "Expandable row" },
            "Toggle row details containing nested `Table` views and live border switches.",
            build_expandable(active_size, &ui, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-summary",
            if is_zh { "表尾合计行 (summary)" } else { "Summary row" },
            "Automatic numeric totals (`show_summary`) and custom `summary_method` with tabular numerals.",
            build_summary(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-fixed-column-and-header",
            if is_zh { "固定列和表头 (fixed-column-and-header)" } else { "Fixed column and header" },
            "Combine `height(250.0)` sticky header with `fixed_left()` pinned columns.",
            build_fixed_column_and_header(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-fixed-header-with-fluid-header",
            if is_zh { "流体高度 (fixed-header-with-fluid-header)" } else { "Fluid height with sticky header" },
            "Use `max_height(250.0)` so the table grows with content up to the cap and then scrolls smoothly.",
            build_fixed_header_with_fluid_header(active_size, &ui, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-grouping-header",
            if is_zh { "多级表头 (grouping-header)" } else { "Grouping table head" },
            "Nested `TableColumn::child(...)` groups produce multi-row headers with exact alignment.",
            build_grouping_header(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-fixed-column-and-group-header",
            if is_zh { "固定列和多级表头 (fixed-column-and-group-header)" } else { "Fixed column and grouping header" },
            "Setting `fixed_right()` on a grouped column propagates pinning to all descendant leaves.",
            build_fixed_column_and_group_header(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-custom-header",
            if is_zh { "自定义表头 (custom-header)" } else { "Table with custom header" },
            "Embed an interactive search `Input` inside `render_header` to filter rows live.",
            build_custom_header(active_size, &ui, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-tree-and-lazy",
            if is_zh { "树形数据与懒加载 (tree-and-lazy)" } else { "Tree data and lazy mode" },
            "Hierarchical `tree_children` with per-level sorting and `lazy` + `load` with a spinning loader.",
            build_tree_and_lazy(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-check-strictly",
            if is_zh { "树形选择严格模式 (check-strictly)" } else { "Tree selection check-strictly" },
            "Toggle `tree_props.check_strictly` between independent checkboxes and cascading parent selection.",
            build_check_strictly(active_size, &ui, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-rowspan-and-colspan",
            if is_zh { "合并行或列 (rowspan-and-colspan)" } else { "Rowspan and colspan" },
            "Merge horizontal and vertical cell ranges via `span_method` returning `(rowspan, colspan)`.",
            build_rowspan_and_colspan(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-custom-index",
            if is_zh { "自定义索引 (custom-index)" } else { "Custom index" },
            "Format index column values with `index_method` (e.g. `index * 2`).",
            build_custom_index(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-show-overflow-tooltip",
            if is_zh { "溢出提示 (show-overflow-tooltip)" } else { "Show overflow tooltip" },
            "Truncate single-line cells with ellipsis and display a hover `PopperFrame` tooltip.",
            build_show_overflow_tooltip(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-tooltip-formatter",
            if is_zh { "自定义提示内容 (tooltip-formatter)" } else { "Tooltip formatter" },
            "Override table-level and column-level overflow tooltip content with formatted text or links.",
            build_tooltip_formatter(active_size, cx),
            cx,
        ))
        .child(demo_card(
            "table-demo-table-layout",
            if is_zh { "表格布局 (table-layout)" } else { "Table layout" },
            "Switch between equal-width `TableLayout::Fixed` and content-weighted `TableLayout::Auto`.",
            build_table_layout(active_size, &ui, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Table 属性" } else { "Table Attributes" },
            TABLE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let ui = doc_state(cx);
    let sz = ui.component_size();
    Some(match demo_id {
        "basic" => build_basic(sz, cx),
        "striped" => build_striped(sz, cx),
        "with-border" => build_border(sz, cx),
        "with-status" => build_with_status(sz, cx),
        "fixed-header" => build_fixed_header(sz, cx),
        "fixed-column" => build_fixed_column(sz, cx),
        "fixed-column-and-header" => build_fixed_column_and_header(sz, cx),
        "fixed-header-with-fluid-header" => build_fixed_header_with_fluid_header(sz, &ui, cx),
        "grouping-header" => build_grouping_header(sz, cx),
        "fixed-column-and-group-header" => build_fixed_column_and_group_header(sz, cx),
        "single-select" => build_single_select(sz, cx),
        "multi-select" => build_multi_select(sz, cx),
        "sort" => build_sort(sz, cx),
        "filter" => build_filter(sz, cx),
        "custom-column" => build_custom_column(sz, cx),
        "custom-header" => build_custom_header(sz, &ui, cx),
        "expandable-row" => build_expandable(sz, &ui, cx),
        "tree-and-lazy" => build_tree_and_lazy(sz, cx),
        "check-strictly" => build_check_strictly(sz, &ui, cx),
        "summary" => build_summary(sz, cx),
        "rowspan-and-colspan" => build_rowspan_and_colspan(sz, cx),
        "custom-index" => build_custom_index(sz, cx),
        "show-overflow-tooltip" => build_show_overflow_tooltip(sz, cx),
        "tooltip-formatter" => build_tooltip_formatter(sz, cx),
        "table-layout" => build_table_layout(sz, &ui, cx),
        _ => return None,
    })
}

fn build_basic(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_4())
        .key("tbl-demo-basic")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_striped(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_4())
        .key("tbl-demo-striped")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .stripe(true)
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_border(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_4())
        .key("tbl-demo-border")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .border(true)
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_with_status(size: ComponentSize, cx: &UiCtx) -> El {
    let warn_bg = cx.theme().warning.light_9;
    let ok_bg = cx.theme().success.light_9;
    Table::new(users_4())
        .key("tbl-demo-status")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .row_bg(move |_, idx| match idx {
            1 => Some(warn_bg),
            3 => Some(ok_bg),
            _ => None,
        })
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_fixed_header(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_7())
        .key("tbl-demo-fixed-header")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .height(220.0)
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_fixed_column(size: ComponentSize, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    Table::new(users_4())
        .key("tbl-demo-fixed-column")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(
            TableColumn::new("date", "Date")
                .width(150.0)
                .fixed_left()
                .value(|r: &UserRow| r.date.to_owned()),
        )
        .column(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("state", "State").width(120.0).value(|r: &UserRow| r.state.to_owned()))
        .column(TableColumn::new("city", "City").width(120.0).value(|r: &UserRow| r.city.to_owned()))
        .column(TableColumn::new("address", "Address").width(460.0).value(|r: &UserRow| r.address.to_owned()))
        .column(TableColumn::new("zip", "Zip").width(120.0).value(|r: &UserRow| r.zip.to_owned()))
        .column(
            TableColumn::new("ops", "Operations")
                .width(130.0)
                .fixed_right()
                .render(move |r: &UserRow, _, cell_cx| {
                    let id = r.id;
                    let s1 = store.clone();
                    let sc1 = scope.clone();
                    let s2 = store.clone();
                    let sc2 = scope.clone();
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            Button::new("Detail")
                                .key(format!("tbl-fix-detail-{id}"))
                                .link(true)
                                .button_type(ButtonType::Primary)
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    s1.update(&sc1, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Detail row #{id}");
                                    });
                                })
                                .build(cell_cx),
                        )
                        .child(
                            Button::new("Edit")
                                .key(format!("tbl-fix-edit-{id}"))
                                .link(true)
                                .button_type(ButtonType::Primary)
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    s2.update(&sc2, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Edit row #{id}");
                                    });
                                })
                                .build(cell_cx),
                        )
                }),
        )
        .build(cx)
}

fn build_single_select(size: ComponentSize, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let store_btn = store.clone();
    let scope_btn = scope.clone();
    let cur = doc_state(cx).current_row;

    col()
        .w_full()
        .gap(12.0)
        .child(
            Table::new(users_4())
                .key("tbl-demo-single")
                .row_key(|r, _| r.id.to_owned())
                .size(size)
                .highlight_current_row(true)
                .current_row_key(cur)
                .on_current_change_any(move |key, _| {
                    store.update(&scope, DOC_STATE_KEY, TableDocState::default, |d| {
                        d.current_row = key.clone();
                        d.last_action = format!(
                            "Current row: {}",
                            key.as_deref().unwrap_or("None")
                        );
                    });
                })
                .column(TableColumn::index("#"))
                .column(TableColumn::new("date", "Date").width(140.0).value(|r: &UserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
                .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
                .build(cx),
        )
        .child(
            row().gap(8.0).child(
                Button::new("Clear selection")
                    .key("tbl-demo-single-clear")
                    .size(ComponentSize::Small)
                    .on_press_any(move |_| {
                        store_btn.update(&scope_btn, DOC_STATE_KEY, TableDocState::default, |d| {
                            d.current_row = None;
                            d.last_action = "Cleared current row".to_owned();
                        });
                    })
                    .build(cx),
            ),
        )
}

fn build_multi_select(size: ComponentSize, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    Table::new(users_7())
        .key("tbl-demo-multi")
        .row_key(|r, _| r.id.to_owned())
        .size(size)
        .row_selectable(|r, _| !matches!(r.id, "1" | "2"))
        .on_selection_change_any(move |keys, _| {
            store.update(&scope, DOC_STATE_KEY, TableDocState::default, |d| {
                d.selected_count = keys.len();
                d.last_action = format!("Selected {} rows", keys.len());
            });
        })
        .column(TableColumn::new("date", "Date").width(130.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_sort(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_4())
        .key("tbl-demo-sort")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .default_sort("date", TableSortOrder::Descending)
        .column(
            TableColumn::new("date", "Date")
                .width(180.0)
                .sortable(true)
                .value(|r: &UserRow| r.date.to_owned()),
        )
        .column(TableColumn::new("name", "Name").width(160.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn build_filter(size: ComponentSize, cx: &UiCtx) -> El {
    let theme = cx.theme().clone();
    Table::new(users_4())
        .key("tbl-demo-filter")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(
            TableColumn::new("date", "Date")
                .width(160.0)
                .sortable(true)
                .value(|r: &UserRow| r.date.to_owned())
                .filters([
                    TableFilterOption::new("2016-05-01", "2016-05-01"),
                    TableFilterOption::new("2016-05-02", "2016-05-02"),
                    TableFilterOption::new("2016-05-03", "2016-05-03"),
                    TableFilterOption::new("2016-05-04", "2016-05-04"),
                ]),
        )
        .column(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .column(
            TableColumn::new("tag", "Tag")
                .width(110.0)
                .value(|r: &UserRow| r.tag.to_owned())
                .filters([
                    TableFilterOption::new("Home", "Home"),
                    TableFilterOption::new("Office", "Office"),
                ])
                .filter_placement(Placement::BottomEnd)
                .render(move |r, _, cell_cx| {
                    let (bg, fg, bd) = if r.tag == "Home" {
                        (theme.primary.light_9, theme.primary.base, theme.primary.light_5)
                    } else {
                        (theme.success.light_9, theme.success.base, theme.success.light_5)
                    };
                    pill_badge(r.tag, bg, fg, Some(bd), cell_cx)
                }),
        )
        .build(cx)
}

fn build_custom_column(size: ComponentSize, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    Table::new(users_4())
        .key("tbl-demo-custom")
        .row_key(|r, _| r.id.to_owned())
        .size(size)
        .column(
            TableColumn::new("date", "Date")
                .width(170.0)
                .render(|r: &UserRow, _, cell_cx| {
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(
                            ElIcon::new(&icons::CLOCK)
                                .size(14.0)
                                .color(cell_cx.theme().text_color_secondary)
                                .build(cell_cx),
                        )
                        .child(
                            text(r.date)
                                .font(cell_cx.theme().font_tabular(cell_cx.theme().font_size_base))
                                .color(cell_cx.theme().text_color_regular),
                        )
                }),
        )
        .column(
            TableColumn::new("name", "Name")
                .width(150.0)
                .render(|r: &UserRow, _, cell_cx| {
                    let t = cell_cx.theme();
                    let badge = pill_badge(
                        r.name,
                        t.primary.light_9,
                        t.primary.base,
                        Some(t.primary.light_5),
                        cell_cx,
                    );
                    Popover::new()
                        .key(format!("tbl-custom-pop-{}", r.id))
                        .trigger(PopupTriggerMode::Hover)
                        .placement(Placement::Top)
                        .width(240.0)
                        .content(
                            col()
                                .gap(4.0)
                                .child(text(format!("name: {}", r.name)).font(t.font_sm()))
                                .child(text(format!("address: {}", r.address)).font(t.font_sm()).wrap()),
                        )
                        .trigger_el(el().w_fit().child(badge))
                        .build(cell_cx)
                }),
        )
        .column(
            TableColumn::new("ops", "Operations")
                .render(move |r: &UserRow, idx, cell_cx| {
                    let id = r.id;
                    let s1 = store.clone();
                    let sc1 = scope.clone();
                    let s2 = store.clone();
                    let sc2 = scope.clone();
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            Button::new("Edit")
                                .key(format!("tbl-cust-edit-{id}"))
                                .size(ComponentSize::Small)
                                .icon(&icons::EDIT)
                                .on_press_any(move |_| {
                                    s1.update(&sc1, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Edited row {idx} (id={id})");
                                    });
                                })
                                .build(cell_cx),
                        )
                        .child(
                            Button::new("Delete")
                                .key(format!("tbl-cust-del-{id}"))
                                .size(ComponentSize::Small)
                                .button_type(ButtonType::Danger)
                                .icon(&icons::DELETE)
                                .on_press_any(move |_| {
                                    s2.update(&sc2, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Deleted row {idx} (id={id})");
                                    });
                                })
                                .build(cell_cx),
                        )
                }),
        )
        .build(cx)
}

fn build_expandable(size: ComponentSize, ui: &TableDocState, cx: &UiCtx) -> El {
    let parent_border = ui.parent_border;
    let child_border = ui.child_border;
    let store1 = cx.store().clone();
    let scope1 = cx.scope().to_owned();
    let store2 = cx.store().clone();
    let scope2 = cx.scope().to_owned();

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new(format!(
                        "Parent border: {}",
                        if parent_border { "ON" } else { "OFF" }
                    ))
                    .key("tbl-exp-parent-border")
                    .size(ComponentSize::Small)
                    .button_type(if parent_border {
                        ButtonType::Primary
                    } else {
                        ButtonType::Default
                    })
                    .on_press_any(move |_| {
                        store1.update(&scope1, DOC_STATE_KEY, TableDocState::default, |d| {
                            d.parent_border = !d.parent_border;
                        });
                    })
                    .build(cx),
                )
                .child(
                    Button::new(format!(
                        "Child border: {}",
                        if child_border { "ON" } else { "OFF" }
                    ))
                    .key("tbl-exp-child-border")
                    .size(ComponentSize::Small)
                    .button_type(if child_border {
                        ButtonType::Primary
                    } else {
                        ButtonType::Default
                    })
                    .on_press_any(move |_| {
                        store2.update(&scope2, DOC_STATE_KEY, TableDocState::default, |d| {
                            d.child_border = !d.child_border;
                        });
                    })
                    .build(cx),
                ),
        )
        .child(
            Table::new(users_4())
                .key("tbl-demo-expand")
                .row_key(|r, _| r.id.to_owned())
                .size(size)
                .border(parent_border)
                .expandable(move |r, _, exp_cx| {
                    let t = exp_cx.theme();
                    col()
                        .w_full()
                        .gap(6.0)
                        .child(text(format!("State: {}", r.state)).font(t.font_sm()))
                        .child(text(format!("City: {}", r.city)).font(t.font_sm()))
                        .child(text(format!("Address: {}", r.address)).font(t.font_sm()))
                        .child(text(format!("Zip: {}", r.zip)).font(t.font_sm()))
                        .child(
                            text("Family")
                                .font(t.font_strong())
                                .color(t.text_color_primary),
                        )
                        .child(
                            Table::new(family_rows())
                                .key(format!("tbl-demo-expand-family-{}", r.id))
                                .size(ComponentSize::Small)
                                .border(child_border)
                                .column(TableColumn::new("name", "Name").width(100.0).value(|f: &FamilyMember| f.name.to_owned()))
                                .column(TableColumn::new("state", "State").width(120.0).value(|f: &FamilyMember| f.state.to_owned()))
                                .column(TableColumn::new("city", "City").width(120.0).value(|f: &FamilyMember| f.city.to_owned()))
                                .column(TableColumn::new("address", "Address").value(|f: &FamilyMember| f.address.to_owned()))
                                .column(TableColumn::new("zip", "Zip").width(100.0).value(|f: &FamilyMember| f.zip.to_owned()))
                                .build(exp_cx),
                        )
                })
                .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &UserRow| r.name.to_owned()))
                .build(cx),
        )
}

fn build_summary(size: ComponentSize, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            Table::new(products_5())
                .key("tbl-demo-summary-default")
                .row_key(|r: &ProductRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .show_summary(true)
                .column(TableColumn::new("id", "ID").width(140.0).value(|r: &ProductRow| r.id.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &ProductRow| r.name.to_owned()))
                .column(
                    TableColumn::new("amount1", "Amount 1")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .sortable(true)
                        .numeric(|r: &ProductRow| Some(r.amount1)),
                )
                .column(
                    TableColumn::new("amount2", "Amount 2")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .sortable(true)
                        .numeric(|r: &ProductRow| Some(r.amount2)),
                )
                .column(
                    TableColumn::new("amount3", "Amount 3")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .sortable(true)
                        .numeric(|r: &ProductRow| Some(r.amount3)),
                )
                .build(cx),
        )
        .child(
            Table::new(products_5())
                .key("tbl-demo-summary-custom")
                .row_key(|r: &ProductRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .height(210.0)
                .show_summary(true)
                .summary_method(|cols, rows, _| {
                    cols.iter()
                        .enumerate()
                        .map(|(i, _)| match i {
                            0 => "Total Cost".to_owned(),
                            2 => format!("$ {:.2}", rows.iter().map(|r| r.amount1).sum::<f64>()),
                            3 => format!("$ {:.2}", rows.iter().map(|r| r.amount2).sum::<f64>()),
                            4 => format!("$ {:.2}", rows.iter().map(|r| r.amount3).sum::<f64>()),
                            _ => "N/A".to_owned(),
                        })
                        .collect()
                })
                .column(TableColumn::new("id", "ID").width(140.0).value(|r: &ProductRow| r.id.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &ProductRow| r.name.to_owned()))
                .column(
                    TableColumn::new("amount1", "Cost 1 ($)")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .numeric(|r: &ProductRow| Some(r.amount1)),
                )
                .column(
                    TableColumn::new("amount2", "Cost 2 ($)")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .numeric(|r: &ProductRow| Some(r.amount2)),
                )
                .column(
                    TableColumn::new("amount3", "Cost 3 ($)")
                        .width(120.0)
                        .align(TableColumnAlign::Right)
                        .numeric(|r: &ProductRow| Some(r.amount3)),
                )
                .build(cx),
        )
}

fn build_fixed_column_and_header(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_7())
        .key("tbl-demo-fixed-col-hdr")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .height(250.0)
        .column(
            TableColumn::new("date", "Date")
                .width(150.0)
                .fixed_left()
                .value(|r: &UserRow| r.date.to_owned()),
        )
        .column(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("state", "State").width(120.0).value(|r: &UserRow| r.state.to_owned()))
        .column(TableColumn::new("city", "City").width(320.0).value(|r: &UserRow| r.city.to_owned()))
        .column(TableColumn::new("address", "Address").width(600.0).value(|r: &UserRow| r.address.to_owned()))
        .column(TableColumn::new("zip", "Zip").value(|r: &UserRow| r.zip.to_owned()))
        .build(cx)
}

fn format_fluid_date(day_offset: u32) -> String {
    let month = 5 + ((day_offset.saturating_sub(1)) / 30);
    let day = ((day_offset.saturating_sub(1)) % 30) + 1;
    let year = 2016 + ((month - 1) / 12);
    let m = ((month - 1) % 12) + 1;
    format!("{year:04}-{m:02}-{day:02}")
}

fn build_fixed_header_with_fluid_header(
    size: ComponentSize,
    ui: &TableDocState,
    cx: &UiCtx,
) -> El {
    let store_rm = cx.store().clone();
    let scope_rm = cx.scope().to_owned();
    let store_add = cx.store().clone();
    let scope_add = cx.scope().to_owned();

    col()
        .w_full()
        .gap(12.0)
        .child(
            Table::new(ui.fluid_rows.clone())
                .key("tbl-demo-fluid-hdr")
                .row_key(|(id, _), _| id.to_string())
                .size(size)
                .max_height(250.0)
                .column(
                    TableColumn::new("date", "Date")
                        .width(150.0)
                        .fixed_left()
                        .value(|(_, d): &(u64, String)| d.clone()),
                )
                .column(TableColumn::new("name", "Name").width(120.0).value(|_| "Tom".to_owned()))
                .column(TableColumn::new("state", "State").width(120.0).value(|_| "California".to_owned()))
                .column(TableColumn::new("city", "City").width(120.0).value(|_| "Los Angeles".to_owned()))
                .column(TableColumn::new("address", "Address").width(600.0).value(|_| "No. 189, Grove St, Los Angeles".to_owned()))
                .column(TableColumn::new("zip", "Zip").width(120.0).value(|_| "CA 90036".to_owned()))
                .column(
                    TableColumn::new("ops", "Operations")
                        .min_width(120.0)
                        .fixed_right()
                        .render(move |(id, _), _, cell_cx| {
                            let row_id = *id;
                            let st = store_rm.clone();
                            let sc = scope_rm.clone();
                            Button::new("Remove")
                                .key(format!("tbl-fluid-rm-{row_id}"))
                                .link(true)
                                .button_type(ButtonType::Primary)
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    st.update(&sc, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.fluid_rows.retain(|(rid, _)| *rid != row_id);
                                        d.last_action = format!("Removed fluid row #{row_id}");
                                    });
                                })
                                .build(cell_cx)
                        }),
                )
                .build(cx),
        )
        .child(
            Button::new("Add Item")
                .key("tbl-demo-fluid-add")
                .block(true)
                .on_press_any(move |_| {
                    store_add.update(&scope_add, DOC_STATE_KEY, TableDocState::default, |d| {
                        let id = d.fluid_next_id;
                        d.fluid_next_id += 1;
                        d.fluid_day += 1;
                        let date = format_fluid_date(d.fluid_day);
                        d.fluid_rows.push((id, date.clone()));
                        d.last_action = format!("Added fluid row {date}");
                    });
                })
                .build(cx),
        )
}

fn build_grouping_header(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_7())
        .key("tbl-demo-group-hdr")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(TableColumn::new("date", "Date").width(150.0).value(|r: &UserRow| r.date.to_owned()))
        .column(
            TableColumn::new("delivery-info", "Delivery Info")
                .child(TableColumn::new("name", "Name").width(120.0).value(|r: &UserRow| r.name.to_owned()))
                .child(
                    TableColumn::new("address-info", "Address Info")
                        .child(TableColumn::new("state", "State").width(120.0).value(|r: &UserRow| r.state.to_owned()))
                        .child(TableColumn::new("city", "City").width(120.0).value(|r: &UserRow| r.city.to_owned()))
                        .child(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
                        .child(TableColumn::new("zip", "Zip").width(120.0).value(|r: &UserRow| r.zip.to_owned())),
                ),
        )
        .build(cx)
}

fn build_fixed_column_and_group_header(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_7())
        .key("tbl-demo-fixed-group-hdr")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .height(250.0)
        .column(TableColumn::new("date", "Date").width(130.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(110.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("zip", "Zip").width(110.0).value(|r: &UserRow| r.zip.to_owned()))
        .column(
            TableColumn::new("address-info", "Address Info")
                .fixed_right()
                .child(TableColumn::new("state", "State").width(110.0).value(|r: &UserRow| r.state.to_owned()))
                .child(TableColumn::new("city", "City").width(120.0).value(|r: &UserRow| r.city.to_owned()))
                .child(TableColumn::new("address", "Address").min_width(200.0).value(|r: &UserRow| r.address.to_owned())),
        )
        .build(cx)
}

fn custom_header_users() -> Vec<UserRow> {
    vec![
        UserRow {
            id: "ch-1",
            date: "2016-05-03",
            name: "Tom",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
        UserRow {
            id: "ch-2",
            date: "2016-05-02",
            name: "John",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Office",
        },
        UserRow {
            id: "ch-3",
            date: "2016-05-04",
            name: "Morgan",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Home",
        },
        UserRow {
            id: "ch-4",
            date: "2016-05-01",
            name: "Jessy",
            state: "California",
            city: "Los Angeles",
            address: "No. 189, Grove St, Los Angeles",
            zip: "CA 90036",
            tag: "Office",
        },
    ]
}

fn build_custom_header(size: ComponentSize, ui: &TableDocState, cx: &UiCtx) -> El {
    let q = ui.custom_header_search.to_lowercase();
    let filtered: Vec<UserRow> = custom_header_users()
        .into_iter()
        .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
        .collect();

    let s_in = cx.store().clone();
    let sc_in = cx.scope().to_owned();
    let s_clr = cx.store().clone();
    let sc_clr = cx.scope().to_owned();
    let s_act = cx.store().clone();
    let sc_act = cx.scope().to_owned();

    Table::new(filtered)
        .key("tbl-demo-custom-hdr")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(TableColumn::new("date", "Date").width(150.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(150.0).value(|r: &UserRow| r.name.to_owned()))
        .column(
            TableColumn::new("ops", "")
                .align(TableColumnAlign::Right)
                .render_header(move |_, hdr_cx| {
                    let s1 = s_in.clone();
                    let sc1 = sc_in.clone();
                    let s2 = s_clr.clone();
                    let sc2 = sc_clr.clone();
                    Input::new("tbl-custom-hdr-search")
                        .size(ComponentSize::Small)
                        .width(180.0)
                        .placeholder("Type to search")
                        .clearable(true)
                        .on_input_handler(Rc::new(move |_, val, _| {
                            s1.update(&sc1, DOC_STATE_KEY, TableDocState::default, |d| {
                                d.custom_header_search = val.to_owned();
                            });
                        }))
                        .on_clear_handler(TxHandler::from_erased(move |_, _| {
                            s2.update(&sc2, DOC_STATE_KEY, TableDocState::default, |d| {
                                d.custom_header_search.clear();
                            });
                        }))
                        .build(hdr_cx)
                })
                .render(move |r: &UserRow, idx, cell_cx| {
                    let name = r.name;
                    let s1 = s_act.clone();
                    let sc1 = sc_act.clone();
                    let s2 = s_act.clone();
                    let sc2 = sc_act.clone();
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(
                            Button::new("Edit")
                                .key(format!("tbl-ch-edit-{}", r.id))
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    s1.update(&sc1, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Edit {name} (row {idx})");
                                    });
                                })
                                .build(cell_cx),
                        )
                        .child(
                            Button::new("Delete")
                                .key(format!("tbl-ch-del-{}", r.id))
                                .size(ComponentSize::Small)
                                .button_type(ButtonType::Danger)
                                .on_press_any(move |_| {
                                    s2.update(&sc2, DOC_STATE_KEY, TableDocState::default, |d| {
                                        d.last_action = format!("Delete {name} (row {idx})");
                                    });
                                })
                                .build(cell_cx),
                        )
                }),
        )
        .build(cx)
}

fn tree_users_inline() -> Vec<TreeUserRow> {
    vec![
        TreeUserRow {
            id: "1",
            date: "2016-05-02",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
        TreeUserRow {
            id: "2",
            date: "2016-05-04",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
        TreeUserRow {
            id: "3",
            date: "2016-05-01",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: vec![
                TreeUserRow {
                    id: "31",
                    date: "2016-05-01",
                    name: "wangxiaohu",
                    address: "No. 189, Grove St, Los Angeles",
                    has_children: false,
                    children: Vec::new(),
                },
                TreeUserRow {
                    id: "32",
                    date: "2016-05-01",
                    name: "wangxiaohu",
                    address: "No. 189, Grove St, Los Angeles",
                    has_children: false,
                    children: Vec::new(),
                },
            ],
        },
        TreeUserRow {
            id: "4",
            date: "2016-05-03",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
    ]
}

fn tree_users_lazy() -> Vec<TreeUserRow> {
    vec![
        TreeUserRow {
            id: "1",
            date: "2016-05-02",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
        TreeUserRow {
            id: "2",
            date: "2016-05-04",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
        TreeUserRow {
            id: "3",
            date: "2016-05-01",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: true,
            children: Vec::new(),
        },
        TreeUserRow {
            id: "4",
            date: "2016-05-03",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        },
    ]
}

fn tree_users_strict() -> Vec<TreeUserRow> {
    let mut rows = tree_users_inline();
    if let Some(p) = rows.iter_mut().find(|r| r.id == "3") {
        p.children.push(TreeUserRow {
            id: "33",
            date: "2016-05-01",
            name: "wangxiaohu",
            address: "No. 189, Grove St, Los Angeles",
            has_children: false,
            children: Vec::new(),
        });
    }
    rows
}

fn build_tree_and_lazy(size: ComponentSize, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            Table::new(tree_users_inline())
                .key("tbl-demo-tree-inline")
                .row_key(|r: &TreeUserRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .default_expand_all(true)
                .tree_children(|r: &TreeUserRow| r.children.clone())
                .column(TableColumn::new("date", "Date").sortable(true).width(190.0).value(|r: &TreeUserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").sortable(true).width(160.0).value(|r: &TreeUserRow| r.name.to_owned()))
                .column(TableColumn::new("address", "Address").sortable(true).value(|r: &TreeUserRow| r.address.to_owned()))
                .build(cx),
        )
        .child(
            Table::new(tree_users_lazy())
                .key("tbl-demo-tree-lazy")
                .row_key(|r: &TreeUserRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .lazy(true)
                .load_delay_ms(1000)
                .tree_props(TableTreeProps::default())
                .has_children(|r: &TreeUserRow| r.has_children)
                .load(|_, _, _| {
                    vec![
                        TreeUserRow {
                            id: "31",
                            date: "2016-05-01",
                            name: "wangxiaohu",
                            address: "No. 189, Grove St, Los Angeles",
                            has_children: false,
                            children: Vec::new(),
                        },
                        TreeUserRow {
                            id: "32",
                            date: "2016-05-01",
                            name: "wangxiaohu",
                            address: "No. 189, Grove St, Los Angeles",
                            has_children: false,
                            children: Vec::new(),
                        },
                    ]
                })
                .column(TableColumn::new("date", "Date").width(190.0).value(|r: &TreeUserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").width(160.0).value(|r: &TreeUserRow| r.name.to_owned()))
                .column(TableColumn::new("address", "Address").value(|r: &TreeUserRow| r.address.to_owned()))
                .build(cx),
        )
}

fn build_check_strictly(size: ComponentSize, ui: &TableDocState, cx: &UiCtx) -> El {
    let st_radio = cx.store().clone();
    let sc_radio = cx.scope().to_owned();
    let st_sel = cx.store().clone();
    let sc_sel = cx.scope().to_owned();

    col()
        .w_full()
        .gap(12.0)
        .child(
            RadioGroup::new()
                .key("tbl-demo-strict-radio")
                .model_value(if ui.check_strictly { "true" } else { "false" })
                .button(RadioButton::new("true").value("true"))
                .button(RadioButton::new("false").value("false"))
                .on_change_any(move |_, val, _| {
                    let strict = val == "true";
                    st_radio.update(&sc_radio, DOC_STATE_KEY, TableDocState::default, |d| {
                        d.check_strictly = strict;
                        d.last_action = format!("checkStrictly = {strict}");
                    });
                })
                .build(cx),
        )
        .child(
            Table::new(tree_users_strict())
                .key("tbl-demo-check-strictly")
                .row_key(|r: &TreeUserRow, _| r.id.to_owned())
                .size(size)
                .default_expand_all(true)
                .check_strictly(ui.check_strictly)
                .tree_children(|r: &TreeUserRow| r.children.clone())
                .on_selection_change_any(move |keys, _| {
                    st_sel.update(&sc_sel, DOC_STATE_KEY, TableDocState::default, |d| {
                        d.selected_count = keys.len();
                        d.last_action = format!("Tree selected: [{}]", keys.join(", "));
                    });
                })
                .column(
                    TableColumn::selection()
                        .width(55.0)
                        .selectable(|r: &TreeUserRow, _| !matches!(r.id, "1" | "31")),
                )
                .column(TableColumn::new("date", "Date").width(180.0).value(|r: &TreeUserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").width(150.0).value(|r: &TreeUserRow| r.name.to_owned()))
                .column(TableColumn::new("address", "Address").value(|r: &TreeUserRow| r.address.to_owned()))
                .build(cx),
        )
}

fn build_rowspan_and_colspan(size: ComponentSize, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            Table::new(products_5())
                .key("tbl-demo-span-array")
                .row_key(|r: &ProductRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .span_method(|_, _, ri, ci| {
                    if ri % 2 == 0 {
                        if ci == 0 {
                            (1, 2)
                        } else if ci == 1 {
                            (0, 0)
                        } else {
                            (1, 1)
                        }
                    } else {
                        (1, 1)
                    }
                })
                .column(TableColumn::new("id", "ID").width(180.0).value(|r: &ProductRow| r.id.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &ProductRow| r.name.to_owned()))
                .column(TableColumn::new("amount1", "Amount 1").sortable(true).numeric(|r: &ProductRow| Some(r.amount1)))
                .column(TableColumn::new("amount2", "Amount 2").sortable(true).numeric(|r: &ProductRow| Some(r.amount2)))
                .column(TableColumn::new("amount3", "Amount 3").sortable(true).numeric(|r: &ProductRow| Some(r.amount3)))
                .build(cx),
        )
        .child(
            Table::new(products_5())
                .key("tbl-demo-span-object")
                .row_key(|r: &ProductRow, _| r.id.to_owned())
                .size(size)
                .border(true)
                .span_method(|_, _, ri, ci| {
                    if ci == 0 {
                        if ri % 2 == 0 {
                            (2, 1)
                        } else {
                            (0, 0)
                        }
                    } else {
                        (1, 1)
                    }
                })
                .column(TableColumn::new("id", "ID").width(180.0).value(|r: &ProductRow| r.id.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &ProductRow| r.name.to_owned()))
                .column(TableColumn::new("amount1", "Amount 1").numeric(|r: &ProductRow| Some(r.amount1)))
                .column(TableColumn::new("amount2", "Amount 2").numeric(|r: &ProductRow| Some(r.amount2)))
                .column(TableColumn::new("amount3", "Amount 3").numeric(|r: &ProductRow| Some(r.amount3)))
                .build(cx),
        )
}

fn build_custom_index(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(users_4())
        .key("tbl-demo-custom-index")
        .row_key(|r: &UserRow, _| r.id.to_owned())
        .size(size)
        .column(TableColumn::index("#").index_method(|i| (i * 2).to_string()))
        .column(TableColumn::new("date", "Date").width(180.0).value(|r: &UserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(180.0).value(|r: &UserRow| r.name.to_owned()))
        .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
        .build(cx)
}

fn overflow_users() -> Vec<OverflowUserRow> {
    vec![
        OverflowUserRow {
            date: "2016-05-04",
            name: "Aleyna Kutzner",
            address: "Lohrbergstr. 86c, Süd Lilli, Saarland",
        },
        OverflowUserRow {
            date: "2016-05-03",
            name: "Helen Jacobi",
            address: "760 A Street, South Frankfield, Illinois",
        },
        OverflowUserRow {
            date: "2016-05-02",
            name: "Brandon Deckert",
            address: "Arnold-Ohletz-Str. 41a, Alt Malinascheid, Thüringen",
        },
        OverflowUserRow {
            date: "2016-05-01",
            name: "Margie Smith",
            address: "23618 Windsor Drive, West Ricardoview, Idaho",
        },
    ]
}

fn build_show_overflow_tooltip(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(overflow_users())
        .key("tbl-demo-overflow-tip")
        .row_key(|r: &OverflowUserRow, _| r.date.to_owned())
        .size(size)
        .column(TableColumn::selection().width(55.0))
        .column(TableColumn::new("date", "Date").width(120.0).value(|r: &OverflowUserRow| r.date.to_owned()))
        .column(TableColumn::new("name", "Name").width(120.0).value(|r: &OverflowUserRow| r.name.to_owned()))
        .column(
            TableColumn::new("address-tip", "use show-overflow-tooltip")
                .width(240.0)
                .show_overflow_tooltip(true)
                .value(|r: &OverflowUserRow| r.address.to_owned()),
        )
        .column(TableColumn::new("address", "address").value(|r: &OverflowUserRow| r.address.to_owned()))
        .build(cx)
}

fn tooltip_fmt_rows() -> Vec<TooltipFmtRow> {
    vec![
        TooltipFmtRow {
            address: "Lohrbergstr. 86c, Süd Lilli, Saarland",
            tags: &["Office", "Home", "Park", "Garden"],
            url: "https://github.com/element-plus/element-plus/issues",
        },
        TooltipFmtRow {
            address: "760 A Street, South Frankfield, Illinois",
            tags: &["error", "warning", "success", "info"],
            url: "https://github.com/element-plus/element-plus/pulls",
        },
        TooltipFmtRow {
            address: "Arnold-Ohletz-Str. 41a, Alt Malinascheid, Thüringen",
            tags: &["one", "two", "three", "four", "five"],
            url: "https://github.com/element-plus/element-plus/discussions",
        },
        TooltipFmtRow {
            address: "23618 Windsor Drive, West Ricardoview, Idaho",
            tags: &["blue", "white", "dark", "gray", "red", "bright"],
            url: "https://github.com/element-plus/element-plus/actions",
        },
    ]
}

fn build_tooltip_formatter(size: ComponentSize, cx: &UiCtx) -> El {
    Table::new(tooltip_fmt_rows())
        .key("tbl-demo-tip-fmt")
        .row_key(|r: &TooltipFmtRow, _| r.url.to_owned())
        .size(size)
        .show_overflow_tooltip(true)
        .tooltip_formatter(|data: TableTooltipData<'_, TooltipFmtRow>, tip_cx| {
            text(format!("{}: table formatter", data.cell_value))
                .font(tip_cx.theme().font_sm())
                .wrap()
        })
        .column(
            TableColumn::new("address", "extends table formatter")
                .width(240.0)
                .value(|r: &TooltipFmtRow| r.address.to_owned()),
        )
        .column(
            TableColumn::new("tags", "formatter object")
                .width(240.0)
                .value(|r: &TooltipFmtRow| r.tags.join(", "))
                .tooltip_formatter(|data: TableTooltipData<'_, TooltipFmtRow>, tip_cx| {
                    text(data.row.tags.join(", "))
                        .font(tip_cx.theme().font_sm())
                        .wrap()
                })
                .render(|r: &TooltipFmtRow, _, cell_cx| {
                    row()
                        .min_w(0.0)
                        .gap(4.0)
                        .center_y()
                        .clip_x()
                        .children(r.tags.iter().map(|t| {
                            Tag::new(*t)
                                .size(ComponentSize::Small)
                                .build(cell_cx)
                        }))
                }),
        )
        .column(
            TableColumn::new("url", "with vnode")
                .width(240.0)
                .value(|r: &TooltipFmtRow| r.url.to_owned())
                .tooltip_formatter(|data: TableTooltipData<'_, TooltipFmtRow>, tip_cx| {
                    Link::new(data.cell_value.to_owned())
                        .link_type(LinkType::Primary)
                        .href(data.cell_value)
                        .build(tip_cx)
                }),
        )
        .build(cx)
}

fn build_table_layout(size: ComponentSize, ui: &TableDocState, cx: &UiCtx) -> El {
    let st = cx.store().clone();
    let sc = cx.scope().to_owned();
    let layout = if ui.table_layout_auto {
        TableLayout::Auto
    } else {
        TableLayout::Fixed
    };

    col()
        .w_full()
        .gap(12.0)
        .child(
            RadioGroup::new()
                .key("tbl-demo-layout-radio")
                .model_value(if ui.table_layout_auto { "auto" } else { "fixed" })
                .button(RadioButton::new("fixed").value("fixed"))
                .button(RadioButton::new("auto").value("auto"))
                .on_change_any(move |_, val, _| {
                    let is_auto = val == "auto";
                    st.update(&sc, DOC_STATE_KEY, TableDocState::default, |d| {
                        d.table_layout_auto = is_auto;
                        d.last_action = format!("tableLayout = {val}");
                    });
                })
                .build(cx),
        )
        .child(
            Table::new(users_4())
                .key("tbl-demo-table-layout")
                .row_key(|r: &UserRow, _| r.id.to_owned())
                .size(size)
                .table_layout(layout)
                .column(TableColumn::new("date", "Date").value(|r: &UserRow| r.date.to_owned()))
                .column(TableColumn::new("name", "Name").value(|r: &UserRow| r.name.to_owned()))
                .column(TableColumn::new("address", "Address").value(|r: &UserRow| r.address.to_owned()))
                .build(cx),
        )
}

const TABLE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "columns", desc: "Column definitions (`TableColumn<T>`)", ty: "Vec<TableColumn<T>>", default: "[]" },
    ApiRow { name: "row_key", desc: "Stable unique key extractor per row", ty: "Fn(&T, usize) -> String", default: "row index" },
    ApiRow { name: "stripe", desc: "Alternate zebra row backgrounds", ty: "bool", default: "false" },
    ApiRow { name: "border", desc: "Outer and vertical column borders", ty: "bool", default: "false" },
    ApiRow { name: "size", desc: "Table density (`Large`/`Default`/`Small`)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "height", desc: "Fixed height with sticky header & `OverlayScrollbar`", ty: "Option<f32>", default: "None" },
    ApiRow { name: "max_height", desc: "Maximum height with sticky header scrolling", ty: "Option<f32>", default: "None" },
    ApiRow { name: "show_header", desc: "Toggle header row visibility", ty: "bool", default: "true" },
    ApiRow { name: "highlight_current_row", desc: "Highlight clicked row with `primary.light_9`", ty: "bool", default: "false" },
    ApiRow { name: "selectable", desc: "Enable multi-row checkbox column (`CheckIndicator`)", ty: "bool", default: "false" },
    ApiRow { name: "expandable", desc: "Expandable detail panel renderer receiving `&UiCtx`", ty: "Fn(&T, usize, &UiCtx) -> El", default: "None" },
    ApiRow { name: "show_summary", desc: "Display footer summary row", ty: "bool", default: "false" },
    ApiRow { name: "sum_text", desc: "Summary label (lazy `cx.locale().table.sum_text`)", ty: "Option<String>", default: "locale" },
    ApiRow { name: "empty_text", desc: "Empty message (lazy `cx.locale().table.empty_text`)", ty: "Option<String>", default: "locale" },
    ApiRow { name: "default_sort", desc: "Initial sort column key and direction", ty: "(String, TableSortOrder)", default: "None" },
    ApiRow { name: "table_layout", desc: "Column width distribution mode (`Fixed`/`Auto`)", ty: "TableLayout", default: "Fixed" },
    ApiRow { name: "span_method", desc: "Cell merge callback returning `(rowspan, colspan)`", ty: "TableSpanFn<T>", default: "None" },
    ApiRow { name: "show_overflow_tooltip", desc: "Truncate cells and show hover `PopperFrame` tooltip", ty: "bool", default: "false" },
    ApiRow { name: "tooltip_formatter", desc: "Custom overflow tooltip content formatter", ty: "TooltipFormatterFn<T>", default: "None" },
    ApiRow { name: "tree_props", desc: "Tree indent and `check_strictly` coupling", ty: "TableTreeProps", default: "default" },
    ApiRow { name: "tree_children", desc: "Inline child row extractor for tree tables", ty: "TableTreeChildrenFn<T>", default: "None" },
    ApiRow { name: "lazy / load", desc: "Lazy child row loading with spinning indicator", ty: "bool / TableLoadFn<T>", default: "false / None" },
];
