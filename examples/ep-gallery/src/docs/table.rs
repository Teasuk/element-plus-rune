//! Interactive Element Plus `2.14.10` `Table` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/table/{basic,striped,with-border,with-status,
//! fixed-header,fixed-column,single-select,multi-select,sort,filter,custom-column,
//! expandable-row,summary}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::{
    Table, TableColumn, TableColumnAlign, TableFilterOption, TableSortOrder,
};
use element_plus_rune::feedback::Popover;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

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
        "single-select" => build_single_select(sz, cx),
        "multi-select" => build_multi_select(sz, cx),
        "sort" => build_sort(sz, cx),
        "filter" => build_filter(sz, cx),
        "custom-column" => build_custom_column(sz, cx),
        "expandable-row" => build_expandable(sz, &ui, cx),
        "summary" => build_summary(sz, cx),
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
];
