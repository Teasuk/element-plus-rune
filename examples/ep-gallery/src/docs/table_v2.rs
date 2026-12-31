//! Interactive Element Plus `2.14.10` `TableV2` (Virtualized Table) documentation page.
//!
//! Covers all 23 official demos in `.ref/element-plus/docs/examples/table-v2/`:
//! `basic`, `auto-resizer`, `fixed-columns`, `grouping-header`, `filter`, `sort`,
//! `controlled-sort`, `selection`, `inline-editing`, `cell-templating`, `row-class`,
//! `colspan`, `rowspan`, `spans`, `sticky-rows`, `tree-data`, `detailed-view`,
//! `dynamic-height`, `footer`, `empty`, `overlay`, `manual-scroll`, and `cross-hovering`.

use std::collections::BTreeMap;
use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::table_v2::{
    AutoResizer, TableV2, TableV2Align, TableV2Column, TableV2FilterOption, TableV2FixedDir,
    TableV2HeaderGroup, TableV2ScrollTarget, TableV2SortBy, TableV2SortOrder,
};
use element_plus_rune::data::{Empty, Tag};
use element_plus_rune::feedback::Tooltip;
use element_plus_rune::form::Input;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, pill_badge};

const DOC_STATE_KEY: &str = "ep-doc-table-v2-ui";

#[derive(Clone, Debug)]
struct TableV2DocState {
    last_action: String,
    sort_state: BTreeMap<String, TableV2SortOrder>,
    sticky_index: usize,
    editing_row: Option<usize>,
    edited_values: BTreeMap<usize, String>,
    scroll_px_text: String,
    scroll_row_text: String,
    scroll_target: TableV2ScrollTarget,
    scroll_seq: u64,
}

impl Default for TableV2DocState {
    fn default() -> Self {
        let mut sort_state = BTreeMap::new();
        sort_state.insert("column-0".to_owned(), TableV2SortOrder::Desc);
        sort_state.insert("column-1".to_owned(), TableV2SortOrder::Asc);
        Self {
            last_action: "None".to_owned(),
            sort_state,
            sticky_index: 0,
            editing_row: None,
            edited_values: BTreeMap::new(),
            scroll_px_text: "200".to_owned(),
            scroll_row_text: "10".to_owned(),
            scroll_target: TableV2ScrollTarget::default(),
            scroll_seq: 0,
        }
    }
}

#[derive(Clone)]
struct GenericRow {
    id: String,
    index: usize,
    cells: Vec<String>,
    children: Vec<GenericRow>,
    detail: Option<String>,
}

#[derive(Clone)]
struct PersonRow {
    id: String,
    name: &'static str,
    date: &'static str,
    description: &'static str,
}

fn doc_state(cx: &UiCtx) -> TableV2DocState {
    cx.store()
        .get_or_insert_with(cx.scope(), DOC_STATE_KEY, TableV2DocState::default)
}

#[derive(Clone)]
struct CachedGenericRows(Rc<Vec<GenericRow>>);

#[derive(Clone)]
struct CachedPersonRows(Rc<Vec<PersonRow>>);

fn cached_generic_rows(
    cx: &UiCtx,
    row_count: usize,
    col_count: usize,
    prefix: &str,
) -> Rc<Vec<GenericRow>> {
    let key = format!("tv2-doc-generic-{row_count}-{col_count}-{prefix}");
    cx.store()
        .get_or_insert_with(cx.scope(), &key, || {
            CachedGenericRows(Rc::new(make_generic_rows(row_count, col_count, prefix)))
        })
        .0
}

fn cached_person_rows(cx: &UiCtx, count: usize) -> Rc<Vec<PersonRow>> {
    let key = format!("tv2-doc-person-{count}");
    cx.store()
        .get_or_insert_with(cx.scope(), &key, || {
            CachedPersonRows(Rc::new(make_person_rows(count)))
        })
        .0
}

fn make_generic_rows(row_count: usize, col_count: usize, prefix: &str) -> Vec<GenericRow> {
    (0..row_count)
        .map(|r| GenericRow {
            id: format!("{prefix}{r}"),
            index: r,
            cells: (0..col_count)
                .map(|c| format!("Row {r} - Col {c}"))
                .collect(),
            children: Vec::new(),
            detail: None,
        })
        .collect()
}

fn make_generic_cols(col_count: usize, width: f32) -> Vec<TableV2Column<GenericRow>> {
    (0..col_count)
        .map(|c| {
            TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                .width(width)
                .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default())
        })
        .collect()
}

fn make_person_rows(count: usize) -> Vec<PersonRow> {
    const TEXTS: &[&str] = &[
        "Eius optio fugiat.",
        "Corrupti doloremque a quos vero delectus consequatur.",
        "Quaerat ipsam necessitatibus eum quibusdam est id voluptatem cumque mollitia.",
    ];
    (0..count)
        .map(|i| PersonRow {
            id: format!("random-id-{}", i + 1),
            name: "Tom",
            date: "2020-10-1",
            description: TEXTS[i % TEXTS.len()],
        })
        .collect()
}

fn format_date_slash(raw: &str) -> String {
    let parts: Vec<&str> = raw.split('-').collect();
    if parts.len() == 3 {
        let m = parts[1].parse::<u32>().unwrap_or(1);
        let d = parts[2].parse::<u32>().unwrap_or(1);
        format!("{}/{m:02}/{d:02}", parts[0])
    } else {
        raw.to_owned()
    }
}

/// Renders a single official Element Plus `table-v2` demo by `demo_id`.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    let ui = doc_state(cx);
    match demo_id {
        "basic" => Some(build_basic(cx)),
        "auto-resizer" => Some(build_auto_resizer(cx)),
        "fixed-columns" => Some(build_fixed_columns(cx)),
        "grouping-header" => Some(build_grouping_header(cx)),
        "filter" => Some(build_filter(cx)),
        "sort" => Some(build_sort(cx)),
        "controlled-sort" => Some(build_controlled_sort(&ui, cx)),
        "selection" => Some(build_selection(cx)),
        "inline-editing" => Some(build_inline_editing(&ui, cx)),
        "cell-templating" => Some(build_cell_templating(cx)),
        "row-class" => Some(build_row_class(cx)),
        "colspan" => Some(build_colspan(cx)),
        "rowspan" => Some(build_rowspan(cx)),
        "spans" => Some(build_spans(cx)),
        "sticky-rows" => Some(build_sticky_rows(&ui, cx)),
        "tree-data" => Some(build_tree_data(cx)),
        "detailed-view" => Some(build_detailed_view(cx)),
        "dynamic-height" => Some(build_dynamic_height(cx)),
        "footer" => Some(build_footer(cx)),
        "empty" => Some(build_empty(cx)),
        "overlay" => Some(build_overlay(cx)),
        "manual-scroll" => Some(build_manual_scroll(&ui, cx)),
        "cross-hovering" => Some(build_cross_hovering(cx)),
        _ => None,
    }
}

/// Renders the full `TableV2` documentation page covering all 23 official demos and API table.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ui = doc_state(cx);
    let sel_tint = theme.primary.base.alpha(0.22);

    let title = if is_zh {
        "TableV2 虚拟化表格"
    } else {
        "TableV2 Virtualized Table"
    };
    let subtitle = if is_zh {
        "基于真正的 O(visible) 窗口虚拟化构建的高性能表格，轻松流畅渲染 10,000+ 行数据。支持 AutoResizer、固定列、多级表头、筛选、排序、多选、行内编辑、合并单元格、树形数据与明细视图。"
    } else {
        "High-performance virtualized table with true O(visible) row windowing for 10,000+ rows. Supports AutoResizer, fixed columns, grouping headers, filtering, sorting, selection, inline editing, spans, sticky rows, tree data, and detailed views."
    };

    let header = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(title)
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(pill_badge(
                            if is_zh { "数据展示" } else { "Data" },
                            theme.fill_color_light,
                            theme.text_color_regular,
                            Some(theme.border_color_lighter),
                            cx,
                        ))
                        .child(pill_badge(
                            "Wave 5",
                            theme.success.light_9,
                            theme.success.base,
                            Some(theme.success.light_5),
                            cx,
                        ))
                        .child(pill_badge(
                            "EP 2.2+",
                            theme.primary.light_9,
                            theme.primary.base,
                            Some(theme.primary.light_5),
                            cx,
                        )),
                ),
        )
        .child(
            text(subtitle)
                .w_full()
                .min_w(0.0)
                .font(theme.font_base())
                .color(theme.text_color_regular)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近操作" } else { "Last action" },
                ui.last_action
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-table-v2")
        .w_full()
        .min_w(0.0)
        .gap(24.0)
        .child(header)
        .child(demo_card(
            "tv2-card-basic",
            if is_zh { "基础用法" } else { "Basic usage" },
            if is_zh {
                "10 列 × 1,000 行虚拟化渲染，仅挂载可见窗口 + overscan 行。"
            } else {
                "10 columns × 1,000 rows rendered with true O(visible) windowing and overscan."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-auto-resizer",
            "AutoResizer",
            if is_zh {
                "使用 AutoResizer 自动测量父容器宽高。"
            } else {
                "Wraps TableV2 in AutoResizer to measure container bounds automatically."
            },
            build_auto_resizer(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-fixed",
            if is_zh { "固定列" } else { "Fixed columns" },
            if is_zh {
                "左侧固定两列、右侧固定一列，并支持排序与水平阴影。"
            } else {
                "Pin columns to the left and right edges with synchronized scrolling and shadows."
            },
            build_fixed_columns(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-group-hdr",
            if is_zh { "多级分组表头" } else { "Grouping header" },
            if is_zh {
                "多行表头高度 [50, 40, 50] 与自定义行样式。"
            } else {
                "Multi-row header heights [50, 40, 50] with grouped header cells and row styling."
            },
            build_grouping_header(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-filter",
            if is_zh { "筛选" } else { "Filter" },
            if is_zh {
                "基于 PopperFrame + CheckIndicator 的表头筛选弹层。"
            } else {
                "Header filter popover built with PopperFrame and CheckIndicator."
            },
            build_filter(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-sort",
            if is_zh { "排序" } else { "Sort" },
            if is_zh {
                "单列升序/降序切换。"
            } else {
                "Single-column ascending and descending sorting."
            },
            build_sort(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-ctrl-sort",
            if is_zh { "受控多列排序" } else { "Controlled sort" },
            if is_zh {
                "使用 sort_state 控制多列排序状态。"
            } else {
                "Multi-column controlled sort state map."
            },
            build_controlled_sort(&ui, cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-selection",
            if is_zh { "多选" } else { "Selection" },
            if is_zh {
                "三态全选表头复选框与行勾选状态。"
            } else {
                "Tri-state select-all header checkbox and row selection built on CheckIndicator."
            },
            build_selection(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-inline-edit",
            if is_zh { "行内编辑" } else { "Inline editing" },
            if is_zh {
                "点击首列单元格切换到 Input 进行实时编辑。"
            } else {
                "Click a cell in the first column to enter inline editing mode with Input."
            },
            build_inline_editing(&ui, cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-cell-tpl",
            if is_zh { "自定义单元格" } else { "Cell templating" },
            if is_zh {
                "作用域隔离的 &UiCtx 支持嵌套 Tooltip、Tag 与 Button。"
            } else {
                "Scope-isolated &UiCtx enables nested Tooltip, Tag, and Button widgets inside cells."
            },
            build_cell_templating(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-row-class",
            if is_zh { "自定义行样式" } else { "Row class" },
            if is_zh {
                "根据 row_class 与 row_class_style 高亮指定行。"
            } else {
                "Highlight specific rows using row_class and theme-aware row_class_style."
            },
            build_row_class(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-colspan",
            "Colspan",
            if is_zh { "按行合并多列单元格。" } else { "Merge consecutive columns per row." },
            build_colspan(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-rowspan",
            "Rowspan",
            if is_zh { "跨行合并垂直单元格。" } else { "Merge vertical cells across rows." },
            build_rowspan(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-spans",
            if is_zh { "行列同时合并" } else { "Rowspan & Colspan" },
            if is_zh {
                "同时组合 row_span 与 col_span。"
            } else {
                "Combine vertical row_span and horizontal col_span in the same virtualized table."
            },
            build_spans(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-sticky",
            if is_zh { "粘性固定行" } else { "Sticky rows" },
            if is_zh {
                "随滚动位置更新顶部固定的 sticky_rows。"
            } else {
                "Pin sticky rows below the header and update them dynamically on scroll."
            },
            build_sticky_rows(&ui, cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-tree",
            if is_zh { "树形数据" } else { "Tree data" },
            if is_zh {
                "虚拟化展平树形子节点并支持固定列。"
            } else {
                "Virtualized hierarchical tree rows with expand chevrons and fixed columns."
            },
            build_tree_data(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-detail",
            if is_zh { "明细视图" } else { "Detailed view" },
            if is_zh {
                "展开行渲染全宽详细内容面板。"
            } else {
                "Expand a row to reveal a full-width detail content row."
            },
            build_detailed_view(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-dyn-h",
            if is_zh { "动态行高" } else { "Dynamic height" },
            if is_zh {
                "基于前缀和与二分查找的变高虚拟滚动。"
            } else {
                "Variable row heights using prefix sums and O(log N) binary window search."
            },
            build_dynamic_height(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-footer",
            if is_zh { "表尾" } else { "Footer" },
            if is_zh {
                "通过 footer_height 与 footer 插槽渲染底部汇总区。"
            } else {
                "Display a pinned footer area below the virtualized body."
            },
            build_footer(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-empty",
            if is_zh { "空状态" } else { "Empty" },
            if is_zh {
                "自定义 Empty 插槽与表尾。"
            } else {
                "Custom Empty slot with header and footer preserved."
            },
            build_empty(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-overlay",
            if is_zh { "遮罩层" } else { "Overlay" },
            if is_zh {
                "使用 overlay 插槽呈现加载中遮罩。"
            } else {
                "Overlay slot displaying a centered loading indicator."
            },
            build_overlay(cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-manual-scroll",
            if is_zh { "手动滚动" } else { "Manual scroll" },
            if is_zh {
                "按像素偏移或目标行号编程式滚动。"
            } else {
                "Imperative one-shot scrolling by pixel offset or target row index."
            },
            build_manual_scroll(&ui, cx),
            cx,
        ))
        .child(demo_card(
            "tv2-card-cross-hover",
            if is_zh { "十字高亮" } else { "Cross hovering" },
            if is_zh {
                "基于 Live<Color> 的零重建整列+整行十字高亮。"
            } else {
                "Zero-rebuild Live-driven row and column crosshair highlighting on hover."
            },
            build_cross_hovering(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "TableV2 属性" } else { "TableV2 API" },
            TABLE_V2_API_ROWS,
            cx,
        ))
}

fn fixed_table_box(
    ar_key: &str,
    cx: &UiCtx,
    render: impl Fn(f32, f32, &UiCtx) -> El + 'static,
) -> El {
    col().w_full().max_w(700.0).h(400.0).child(
        AutoResizer::new(ar_key)
            .default_width(696.0)
            .default_height(400.0)
            .render(move |sz, ar_cx| render(sz.width.min(700.0), sz.height, ar_cx))
            .build(cx),
    )
}

fn build_basic(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-basic-ar", cx, |w, h, ar_cx| {
        TableV2::new(cached_generic_rows(ar_cx, 1000, 10, "row-"))
            .key("tv2-demo-basic")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .columns(make_generic_cols(10, 150.0))
            .build(ar_cx)
    })
}

fn build_auto_resizer(cx: &UiCtx) -> El {
    col().w_full().h(400.0).child(
        AutoResizer::new("tv2-demo-auto-resizer")
            .default_width(700.0)
            .default_height(400.0)
            .render(|sz, ar_cx| {
                TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
                    .key("tv2-demo-ar-tbl")
                    .width(sz.width)
                    .height(sz.height)
                    .fixed(true)
                    .row_key(|r, _| r.id.clone())
                    .columns(make_generic_cols(10, 150.0))
                    .build(ar_cx)
            })
            .build(cx),
    )
}

fn build_fixed_columns(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-fixed-ar", cx, |w, h, ar_cx| {
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c <= 1 {
                    col_def = col_def.fixed_left();
                } else if c == 9 {
                    col_def = col_def.fixed_right();
                }
                if c < 3 {
                    col_def = col_def.sortable(true);
                }
                col_def
            })
            .collect();

        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-fixed")
            .width(w)
            .height(h)
            .fixed(true)
            .default_sort_by(TableV2SortBy::new("column-0", TableV2SortOrder::Asc))
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_grouping_header(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-group-hdr-ar", cx, |w, h, ar_cx| {
        let cols: Vec<TableV2Column<GenericRow>> = (0..15)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(100.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c < 3 {
                    col_def = col_def.fixed_left();
                } else if c > 12 {
                    col_def = col_def.fixed_right();
                }
                col_def
            })
            .collect();

        let groups = vec![
            vec![
                TableV2HeaderGroup::new("Group width 400", 4),
                TableV2HeaderGroup::new("Group width 400", 4),
                TableV2HeaderGroup::new("Group width 200", 2),
            ],
            vec![
                TableV2HeaderGroup::new("Group width 200", 2),
                TableV2HeaderGroup::new("Group width 200", 2),
                TableV2HeaderGroup::new("Group width 200", 2),
                TableV2HeaderGroup::new("Group width 200", 2),
                TableV2HeaderGroup::new("Group width 200", 2),
            ],
        ];

        TableV2::new(cached_generic_rows(ar_cx, 200, 15, "row-"))
            .key("tv2-demo-group-hdr")
            .width(w)
            .height(h)
            .fixed(true)
            .header_heights([50.0, 40.0, 50.0])
            .header_groups(groups)
            .header_group_title(|_, span_w| format!("Group width {}", span_w.round() as i32))
            .header_row_style(|h_idx, theme| {
                if h_idx == 1 {
                    Some((theme.primary.base, theme.color_white))
                } else {
                    None
                }
            })
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_filter(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-filter-ar", cx, |w, h, ar_cx| {
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(100.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c < 2 {
                    col_def = col_def.fixed_left();
                } else if c > 8 {
                    col_def = col_def.fixed_right();
                }
                if c == 0 {
                    col_def = col_def
                        .filters([
                            TableV2FilterOption::new("Even rows", "even"),
                            TableV2FilterOption::new("Odd rows", "odd"),
                        ])
                        .filter_method(|val, r| match val {
                            "even" => r.index % 2 == 0,
                            "odd" => r.index % 2 == 1,
                            _ => true,
                        });
                }
                col_def
            })
            .collect();

        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-filter")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_sort(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-sort-ar", cx, |w, h, ar_cx| {
        let mut cols = make_generic_cols(10, 150.0);
        let c0 = TableV2Column::new("column-0", "Column 0")
            .width(150.0)
            .sortable(true)
            .value(|r: &GenericRow| r.cells.first().cloned().unwrap_or_default());
        cols[0] = c0;

        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-sort")
            .width(w)
            .height(h)
            .fixed(true)
            .default_sort_by(TableV2SortBy::new("column-0", TableV2SortOrder::Asc))
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_controlled_sort(ui: &TableV2DocState, cx: &UiCtx) -> El {
    let sort_state = ui.sort_state.clone();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    fixed_table_box("tv2-demo-ctrl-sort-ar", cx, move |w, h, ar_cx| {
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c <= 1 {
                    col_def = col_def.sortable(true);
                }
                col_def
            })
            .collect();
        let s_cb = store.clone();
        let sc_cb = scope.clone();

        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-ctrl-sort")
            .width(w)
            .height(h)
            .fixed(true)
            .sort_state(sort_state.clone())
            .on_sort_state_change_any(move |next_state, _| {
                s_cb.update(&sc_cb, DOC_STATE_KEY, TableV2DocState::default, |d| {
                    d.sort_state = next_state;
                    d.last_action = "Updated controlled sort_state".to_owned();
                });
            })
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_selection(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    col().w_full().h(400.0).child(
        AutoResizer::new("tv2-demo-selection-ar")
            .default_width(700.0)
            .default_height(400.0)
            .render(move |sz, ar_cx| {
                let s_cb = store.clone();
                let sc_cb = scope.clone();
                let rows: Vec<GenericRow> = make_generic_rows(200, 10, "row-")
                    .into_iter()
                    .map(|mut r| {
                        r.cells = (0..10)
                            .map(|c| format!("Row {} - Col {}", r.index, c + 1))
                            .collect();
                        r
                    })
                    .collect();
                TableV2::new(rows)
                    .key("tv2-demo-selection")
                    .width(sz.width)
                    .height(sz.height)
                    .fixed(true)
                    .selectable(true)
                    .selection_fixed(TableV2FixedDir::Left)
                    .row_key(|r, _| r.id.clone())
                    .columns(make_generic_cols(10, 150.0))
                    .on_selection_change_any(move |keys, _| {
                        s_cb.update(&sc_cb, DOC_STATE_KEY, TableV2DocState::default, |d| {
                            d.last_action = format!("Selected {} rows", keys.len());
                        });
                    })
                    .build(ar_cx)
            })
            .build(cx),
    )
}

fn build_inline_editing(ui: &TableV2DocState, cx: &UiCtx) -> El {
    let editing_row = ui.editing_row;
    let edited_values = ui.edited_values.clone();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    col().w_full().h(400.0).child(
        AutoResizer::new("tv2-demo-edit-ar")
            .default_width(700.0)
            .default_height(400.0)
            .render(move |sz, ar_cx| {
                let mut cols: Vec<TableV2Column<GenericRow>> = Vec::with_capacity(10);
                let ev_col = edited_values.clone();
                let st_col = store.clone();
                let sc_col = scope.clone();
                cols.push(
                    TableV2Column::new("column-0", "Editable Column")
                        .width(180.0)
                        .render(move |r: &GenericRow, _, cell_cx| {
                            let theme = cell_cx.theme();
                            let row_idx = r.index;
                            let val = ev_col
                                .get(&row_idx)
                                .cloned()
                                .unwrap_or_else(|| r.cells.first().cloned().unwrap_or_default());

                            if editing_row == Some(row_idx) {
                                let s_in = st_col.clone();
                                let sc_in = sc_col.clone();
                                let s_done = st_col.clone();
                                let sc_done = sc_col.clone();
                                let s_blur = st_col.clone();
                                let sc_blur = sc_col.clone();
                                Input::new(format!("tv2-edit-input-{row_idx}"))
                                    .value(val)
                                    .size(ComponentSize::Small)
                                    .on_input_handler(Rc::new(move |_, next, _| {
                                        let next_owned = next.to_owned();
                                        s_in.update(
                                            &sc_in,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| {
                                                d.edited_values.insert(row_idx, next_owned);
                                            },
                                        );
                                    }))
                                    .on_submit_handler(TxHandler::from_erased(move |_, _| {
                                        s_done.update(
                                            &sc_done,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| {
                                                d.editing_row = None;
                                                d.last_action =
                                                    format!("Committed edit on row {row_idx}");
                                            },
                                        );
                                    }))
                                    .on_blur_handler(TxHandler::from_erased(move |_, _| {
                                        s_blur.update(
                                            &sc_blur,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| {
                                                if d.editing_row == Some(row_idx) {
                                                    d.editing_row = None;
                                                }
                                            },
                                        );
                                    }))
                                    .build(cell_cx)
                            } else {
                                let s_click = st_col.clone();
                                let sc_click = sc_col.clone();
                                el().key(format!("tv2-edit-trig-{row_idx}"))
                                    .w_full()
                                    .px(6.0)
                                    .py(4.0)
                                    .radius(theme.border_radius_small)
                                    .border(1.0, rune::Color::TRANSPARENT)
                                    .hover_border(theme.primary.base)
                                    .cursor(Cursor::Pointer)
                                    .on_press(TxHandler::from_erased(move |_, _| {
                                        s_click.update(
                                            &sc_click,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| {
                                                d.editing_row = Some(row_idx);
                                            },
                                        );
                                    }))
                                    .child(
                                        text(val)
                                            .font(theme.font_base())
                                            .color(theme.text_color_regular)
                                            .truncate(),
                                    )
                            }
                        }),
                );
                for c in 1..10 {
                    cols.push(
                        TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                            .width(150.0)
                            .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default()),
                    );
                }

                TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
                    .key("tv2-demo-inline-edit")
                    .width(sz.width)
                    .height(sz.height)
                    .fixed(true)
                    .row_key(|r, _| r.id.clone())
                    .columns(cols)
                    .build(ar_cx)
            })
            .build(cx),
    )
}

fn build_cell_templating(cx: &UiCtx) -> El {
    let store1 = cx.store().clone();
    let scope1 = cx.scope().to_owned();
    let store2 = cx.store().clone();
    let scope2 = cx.scope().to_owned();

    fixed_table_box("tv2-demo-cell-tpl-ar", cx, move |w, h, ar_cx| {
        let store1 = store1.clone();
        let scope1 = scope1.clone();
        let store2 = store2.clone();
        let scope2 = scope2.clone();
        TableV2::new(cached_person_rows(ar_cx, 200))
            .key("tv2-demo-cell-tpl")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .column(
                TableV2Column::new("date", "Date")
                    .width(150.0)
                    .fixed_left()
                    .render(|r: &PersonRow, _, cell_cx| {
                        let t = cell_cx.theme();
                        let formatted = format_date_slash(r.date);
                        let trig = row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                ElIcon::new(&icons::TIMER)
                                    .size(14.0)
                                    .color(t.text_color_secondary)
                                    .build(cell_cx),
                            )
                            .child(
                                text(formatted.clone())
                                    .font(t.font_tabular(t.font_size_base))
                                    .color(t.text_color_regular),
                            );
                        Tooltip::new(formatted, trig)
                            .key(format!("tv2-tpl-tip-{}", r.id))
                            .build(cell_cx)
                    }),
            )
            .column(
                TableV2Column::new("name", "Name")
                    .width(150.0)
                    .align(TableV2Align::Center)
                    .render(|r: &PersonRow, _, cell_cx| {
                        Tag::new(r.name)
                            .key(format!("tv2-tpl-tag-{}", r.id))
                            .size(ComponentSize::Small)
                            .build(cell_cx)
                    }),
            )
            .column(
                TableV2Column::new("operations", "Operations")
                    .width(180.0)
                    .align(TableV2Align::Center)
                    .render(move |r: &PersonRow, idx, cell_cx| {
                        let s1 = store1.clone();
                        let sc1 = scope1.clone();
                        let s2 = store2.clone();
                        let sc2 = scope2.clone();
                        let id = r.id.clone();
                        let id2 = r.id.clone();
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                Button::new("Edit")
                                    .key(format!("tv2-tpl-edit-{id}"))
                                    .size(ComponentSize::Small)
                                    .on_press_any(move |_| {
                                        s1.update(&sc1, DOC_STATE_KEY, TableV2DocState::default, |d| {
                                            d.last_action = format!("Edited row {idx}");
                                        });
                                    })
                                    .build(cell_cx),
                            )
                            .child(
                                Button::new("Delete")
                                    .key(format!("tv2-tpl-del-{id2}"))
                                    .size(ComponentSize::Small)
                                    .button_type(ButtonType::Danger)
                                    .on_press_any(move |_| {
                                        s2.update(&sc2, DOC_STATE_KEY, TableV2DocState::default, |d| {
                                            d.last_action = format!("Deleted row {idx}");
                                        });
                                    })
                                    .build(cell_cx),
                            )
                    }),
            )
            .build(ar_cx)
    })
}

fn build_row_class(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-row-class-ar", cx, |w, h, ar_cx| {
        TableV2::new(cached_person_rows(ar_cx, 200))
            .key("tv2-demo-row-class")
            .width(w)
            .height(h)
            .row_key(|r, _| r.id.clone())
            .row_class(|_, idx| {
                if idx % 10 == 5 {
                    "bg-red-100".to_owned()
                } else if idx % 10 == 0 {
                    "bg-blue-200".to_owned()
                } else {
                    String::new()
                }
            })
            .row_class_style(|cls, theme| match cls {
                "bg-red-100" => Some(theme.danger.light_9),
                "bg-blue-200" => Some(theme.primary.light_9),
                _ => None,
            })
            .column(
                TableV2Column::new("date", "Date")
                    .width(150.0)
                    .fixed_left()
                    .value(|r: &PersonRow| format_date_slash(r.date)),
            )
            .column(
                TableV2Column::new("name", "Name")
                    .width(150.0)
                    .align(TableV2Align::Center)
                    .render(|r: &PersonRow, _, cell_cx| Tag::new(r.name).build(cell_cx)),
            )
            .column(
                TableV2Column::new("operations", "Operations")
                    .width(180.0)
                    .flex_grow(1.0)
                    .align(TableV2Align::Center)
                    .render(|r: &PersonRow, _, cell_cx| {
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                Button::new("Edit")
                                    .key(format!("tv2-rc-edit-{}", r.id))
                                    .size(ComponentSize::Small)
                                    .build(cell_cx),
                            )
                            .child(
                                Button::new("Delete")
                                    .key(format!("tv2-rc-del-{}", r.id))
                                    .size(ComponentSize::Small)
                                    .button_type(ButtonType::Danger)
                                    .build(cell_cx),
                            )
                    }),
            )
            .build(ar_cx)
    })
}

fn build_colspan(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-colspan-ar", cx, |w, h, ar_cx| {
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c == 1 {
                    col_def = col_def
                        .align(TableV2Align::Center)
                        .col_span(|_, idx| (idx % 4) + 1)
                        .span_bg(|_, _, theme| Some(theme.primary.light_3));
                }
                col_def
            })
            .collect();

        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-colspan")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_rowspan(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-rowspan-ar", cx, |w, h, ar_cx| {
        let data_len = 200usize;
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c == 0 {
                    col_def = col_def
                        .row_span(move |_, idx| {
                            if idx % 2 == 0 && idx + 2 <= data_len {
                                2
                            } else {
                                1
                            }
                        })
                        .span_bg(|_, _, theme| Some(theme.primary.light_5));
                }
                col_def
            })
            .collect();

        TableV2::new(cached_generic_rows(ar_cx, data_len, 10, "row-"))
            .key("tv2-demo-rowspan")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_spans(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-spans-ar", cx, |w, h, ar_cx| {
        let data_len = 200usize;
        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c == 0 {
                    col_def = col_def
                        .row_span(move |_, idx| {
                            if idx % 2 == 0 && idx + 2 <= data_len {
                                2
                            } else {
                                1
                            }
                        })
                        .span_bg(|_, _, theme| Some(theme.danger.light_5));
                } else if c == 1 {
                    col_def = col_def
                        .align(TableV2Align::Center)
                        .col_span(|_, idx| (idx % 4) + 1)
                        .span_bg(|_, _, theme| Some(theme.primary.light_5));
                }
                col_def
            })
            .collect();

        TableV2::new(cached_generic_rows(ar_cx, data_len, 10, "row-"))
            .key("tv2-demo-spans")
            .width(w)
            .height(h)
            .fixed(true)
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_sticky_rows(ui: &TableV2DocState, cx: &UiCtx) -> El {
    let sticky_index = ui.sticky_index;
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    fixed_table_box("tv2-demo-sticky-ar", cx, move |w, h, ar_cx| {
        let all = make_generic_rows(200, 10, "row-");
        let sticky_idx = sticky_index.min(all.len().saturating_sub(1));
        let sticky = vec![all[sticky_idx].clone()];
        let body = all[1..].to_vec();
        let store = store.clone();
        let scope = scope.clone();

        TableV2::new(body)
            .key("tv2-demo-sticky")
            .width(w)
            .height(h)
            .fixed(true)
            .sticky_rows(sticky)
            .row_key(|r, _| r.id.clone())
            .columns(make_generic_cols(10, 150.0))
            .on_scroll_any(move |ev, _| {
                let next_idx = ((ev.scroll_top / 250.0).floor() as usize) * 5;
                let cur_idx = store
                    .read_with(&scope, DOC_STATE_KEY, |d: &TableV2DocState| d.sticky_index)
                    .unwrap_or(0);
                if cur_idx != next_idx {
                    store.update(&scope, DOC_STATE_KEY, TableV2DocState::default, |d| {
                        d.sticky_index = next_idx;
                    });
                }
            })
            .build(ar_cx)
    })
}

fn build_tree_data(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-tree-ar", cx, |w, h, ar_cx| {
        let mut roots = make_generic_rows(60, 10, "row-");
        for root_idx in [0usize, 2usize] {
            let mut kids = Vec::new();
            for i in 0..10 {
                let mut sub_cells = (0..10).map(|c| format!("Row {root_idx} - Col {c}")).collect::<Vec<_>>();
                sub_cells[0] = format!("Sub {i}");
                let sub_kids = if root_idx == 2 {
                    (0..3)
                        .map(|j| {
                            let mut ss_cells = sub_cells.clone();
                            ss_cells[0] = format!("Sub-Sub {i}-{j}");
                            GenericRow {
                                id: format!("row-{root_idx}-sub-{i}-{j}"),
                                index: i * 10 + j,
                                cells: ss_cells,
                                children: Vec::new(),
                                detail: None,
                            }
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                kids.push(GenericRow {
                    id: format!("row-{root_idx}-sub-{i}"),
                    index: i,
                    cells: sub_cells,
                    children: sub_kids,
                    detail: None,
                });
            }
            roots[root_idx].children = kids;
        }

        let cols: Vec<TableV2Column<GenericRow>> = (0..10)
            .map(|c| {
                let mut col_def = TableV2Column::new(format!("column-{c}"), format!("Column {c}"))
                    .width(150.0)
                    .value(move |r: &GenericRow| r.cells.get(c).cloned().unwrap_or_default());
                if c < 2 {
                    col_def = col_def.fixed_left();
                } else if c > 8 {
                    col_def = col_def.fixed_right();
                }
                col_def
            })
            .collect();

        TableV2::new(roots)
            .key("tv2-demo-tree")
            .width(w)
            .height(h)
            .fixed(true)
            .expand_column_key("column-0")
            .children_fn(|r: &GenericRow| r.children.clone())
            .row_key(|r, _| r.id.clone())
            .columns(cols)
            .build(ar_cx)
    })
}

fn build_detailed_view(cx: &UiCtx) -> El {
    const DETAIL: &str = "Velit sed aspernatur tempora. Natus consequatur officiis dicta vel assumenda. Itaque est temporibus minus quis. Ipsum commodiab porro vel voluptas illum.";
    fixed_table_box("tv2-demo-detail-ar", cx, |w, h, ar_cx| {
        let rows: Vec<GenericRow> = make_generic_rows(120, 10, "row-")
            .into_iter()
            .map(|mut r| {
                let det_id = format!("{}-detail-content", r.id);
                r.children.push(GenericRow {
                    id: det_id,
                    index: r.index,
                    cells: Vec::new(),
                    children: Vec::new(),
                    detail: Some(DETAIL.to_owned()),
                });
                r
            })
            .collect();

        TableV2::new(rows)
            .key("tv2-demo-detail")
            .width(w)
            .height(h)
            .estimated_row_height(50.0)
            .expand_column_key("column-0")
            .children_fn(|r: &GenericRow| r.children.clone())
            .is_detail_row(|r: &GenericRow, _| r.detail.is_some())
            .detail_renderer(|r: &GenericRow, _, d_cx| {
                let t = d_cx.theme();
                text(r.detail.clone().unwrap_or_default())
                    .w_full()
                    .min_w(0.0)
                    .font(t.font_sm())
                    .color(t.text_color_regular)
                    .wrap()
            })
            .row_key(|r, _| r.id.clone())
            .columns(make_generic_cols(10, 150.0))
            .build(ar_cx)
    })
}

fn build_dynamic_height(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-dyn-h-ar", cx, |w, h, ar_cx| {
        let rows: Vec<PersonRow> = make_person_rows(200)
            .into_iter()
            .enumerate()
            .map(|(i, mut r)| {
                r.id = format!("random-{}", 200 - i);
                r
            })
            .collect();

        TableV2::new(rows)
            .key("tv2-demo-dyn-h")
            .width(w)
            .height(h)
            .fixed(true)
            .estimated_row_height(40.0)
            .row_height_fn(|r: &PersonRow, _| {
                if r.description.len() > 60 {
                    72.0
                } else if r.description.len() > 35 {
                    54.0
                } else {
                    40.0
                }
            })
            .row_key(|r, _| r.id.clone())
            .column(
                TableV2Column::new("id", "Id")
                    .width(150.0)
                    .sortable(true)
                    .fixed_left()
                    .value(|r: &PersonRow| r.id.clone()),
            )
            .column(
                TableV2Column::new("name", "Name")
                    .width(120.0)
                    .align(TableV2Align::Center)
                    .render(|_: &PersonRow, _, _| el()),
            )
            .column(
                TableV2Column::new("description", "Description")
                    .width(240.0)
                    .render(|r: &PersonRow, _, cell_cx| {
                        let t = cell_cx.theme();
                        text(r.description)
                            .w_full()
                            .min_w(0.0)
                            .font(t.font_sm())
                            .color(t.text_color_regular)
                            .wrap()
                    }),
            )
            .column(
                TableV2Column::new("operations", "Operations")
                    .width(160.0)
                    .align(TableV2Align::Center)
                    .render(|r: &PersonRow, _, cell_cx| {
                        row()
                            .gap(6.0)
                            .center_y()
                            .child(
                                Button::new("Edit")
                                    .key(format!("tv2-dh-edit-{}", r.id))
                                    .size(ComponentSize::Small)
                                    .build(cell_cx),
                            )
                            .child(
                                Button::new("Delete")
                                    .key(format!("tv2-dh-del-{}", r.id))
                                    .size(ComponentSize::Small)
                                    .button_type(ButtonType::Danger)
                                    .build(cell_cx),
                            )
                    }),
            )
            .build(ar_cx)
    })
}

fn build_footer(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-footer-ar", cx, |w, h, ar_cx| {
        let theme = ar_cx.theme();
        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-footer")
            .width(w)
            .height(h)
            .row_height(40.0)
            .footer_height(50.0)
            .fixed(true)
            .footer(
                row()
                    .w_full()
                    .h_full()
                    .center()
                    .fill(theme.primary.light_7)
                    .child(
                        text("Display a message in the footer")
                            .font(theme.font_base())
                            .color(theme.text_color_primary),
                    ),
            )
            .row_key(|r, _| r.id.clone())
            .columns(make_generic_cols(10, 150.0))
            .build(ar_cx)
    })
}

fn build_empty(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-empty-ar", cx, |w, h, ar_cx| {
        TableV2::<GenericRow>::new(Vec::new())
            .key("tv2-demo-empty")
            .width(w)
            .height(h)
            .row_height(40.0)
            .footer_height(50.0)
            .empty(Empty::new().key("tv2-demo-empty-slot").build(ar_cx))
            .columns(make_generic_cols(10, 150.0))
            .build(ar_cx)
    })
}

fn build_overlay(cx: &UiCtx) -> El {
    fixed_table_box("tv2-demo-overlay-ar", cx, |w, h, ar_cx| {
        let theme = ar_cx.theme();
        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
            .key("tv2-demo-overlay")
            .width(w)
            .height(h)
            .row_height(40.0)
            .overlay(
                ElIcon::new(&icons::LOADING)
                    .size(26.0)
                    .color(theme.primary.base)
                    .spin(true)
                    .build(ar_cx),
            )
            .row_key(|r, _| r.id.clone())
            .columns(make_generic_cols(10, 150.0))
            .build(ar_cx)
    })
}

fn build_manual_scroll(ui: &TableV2DocState, cx: &UiCtx) -> El {
    let s_px = cx.store().clone();
    let sc_px = cx.scope().to_owned();
    let s_row = cx.store().clone();
    let sc_row = cx.scope().to_owned();
    let s_btn_px = cx.store().clone();
    let sc_btn_px = cx.scope().to_owned();
    let s_btn_row = cx.store().clone();
    let sc_btn_row = cx.scope().to_owned();
    let target = ui.scroll_target;

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("Scroll pixels").font(cx.theme().font_sm()))
                        .child(
                            el().w(100.0).child(
                                Input::new("tv2-ms-px-in")
                                    .value(ui.scroll_px_text.clone())
                                    .size(ComponentSize::Small)
                                    .on_input_handler(Rc::new(move |_, v, _| {
                                        let owned = v.to_owned();
                                        s_px.update(
                                            &sc_px,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| d.scroll_px_text = owned,
                                        );
                                    }))
                                    .build(cx),
                            ),
                        ),
                )
                .child(
                    row()
                        .gap(6.0)
                        .center_y()
                        .child(text("Scroll rows").font(cx.theme().font_sm()))
                        .child(
                            el().w(100.0).child(
                                Input::new("tv2-ms-row-in")
                                    .value(ui.scroll_row_text.clone())
                                    .size(ComponentSize::Small)
                                    .on_input_handler(Rc::new(move |_, v, _| {
                                        let owned = v.to_owned();
                                        s_row.update(
                                            &sc_row,
                                            DOC_STATE_KEY,
                                            TableV2DocState::default,
                                            |d| d.scroll_row_text = owned,
                                        );
                                    }))
                                    .build(cx),
                            ),
                        ),
                )
                .child(
                    Button::new("Scroll by pixels")
                        .key("tv2-ms-btn-px")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            s_btn_px.update(
                                &sc_btn_px,
                                DOC_STATE_KEY,
                                TableV2DocState::default,
                                |d| {
                                    let px = d.scroll_px_text.trim().parse::<f32>().unwrap_or(200.0);
                                    d.scroll_seq = d.scroll_seq.saturating_add(1);
                                    d.scroll_target = TableV2ScrollTarget::top(px, d.scroll_seq);
                                    d.last_action = format!("Scrolled to {px}px");
                                },
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Scroll by rows")
                        .key("tv2-ms-btn-row")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            s_btn_row.update(
                                &sc_btn_row,
                                DOC_STATE_KEY,
                                TableV2DocState::default,
                                |d| {
                                    let r = d.scroll_row_text.trim().parse::<usize>().unwrap_or(10);
                                    d.scroll_seq = d.scroll_seq.saturating_add(1);
                                    d.scroll_target = TableV2ScrollTarget::row(r, d.scroll_seq);
                                    d.last_action = format!("Scrolled to row {r}");
                                },
                            );
                        })
                        .build(cx),
                ),
        )
        .child(
            col().w_full().h(400.0).child(
                AutoResizer::new("tv2-demo-manual-ar")
                    .default_width(700.0)
                    .default_height(400.0)
                    .render(move |sz, ar_cx| {
                        TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
                            .key("tv2-demo-manual-scroll")
                            .width(sz.width)
                            .height(sz.height)
                            .fixed(true)
                            .manual_scroll(target)
                            .row_key(|r, _| r.id.clone())
                            .columns(make_generic_cols(10, 150.0))
                            .build(ar_cx)
                    })
                    .build(cx),
            ),
        )
}

fn build_cross_hovering(cx: &UiCtx) -> El {
    col().w_full().h(400.0).child(
        AutoResizer::new("tv2-demo-cross-ar")
            .default_width(700.0)
            .default_height(400.0)
            .render(move |sz, ar_cx| {
                let mut cols: Vec<TableV2Column<GenericRow>> = Vec::with_capacity(11);
                cols.push(
                    TableV2Column::new("row-no", "Row No.")
                        .width(64.0)
                        .align(TableV2Align::Center)
                        .tabular(true)
                        .formatter(|_, idx| (idx + 1).to_string()),
                );
                cols.extend(make_generic_cols(10, 150.0));
                TableV2::new(cached_generic_rows(ar_cx, 200, 10, "row-"))
                    .key("tv2-demo-cross-hover")
                    .width(sz.width)
                    .height(sz.height)
                    .cross_hover(true)
                    .row_key(|r, _| r.id.clone())
                    .columns(cols)
                    .build(ar_cx)
            })
            .build(cx),
    )
}

const TABLE_V2_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "columns", desc: "Column definitions (`TableV2Column<T>`)", ty: "Vec<TableV2Column<T>>", default: "[]" },
    ApiRow { name: "width / height", desc: "Viewport dimensions (pair with `AutoResizer`)", ty: "f32", default: "700 / 400" },
    ApiRow { name: "row_height", desc: "Uniform virtualized row height (O(1) math)", ty: "f32", default: "50.0" },
    ApiRow { name: "row_height_fn", desc: "Per-row dynamic height (prefix sums, O(log N))", ty: "Fn(&T, usize) -> f32", default: "None" },
    ApiRow { name: "overscan", desc: "Extra rows materialized above/below viewport", ty: "usize", default: "3" },
    ApiRow { name: "header_heights", desc: "Single or multi-row grouped header heights", ty: "Vec<f32>", default: "[50.0]" },
    ApiRow { name: "footer_height", desc: "Pinned footer height below body", ty: "f32", default: "0.0" },
    ApiRow { name: "sticky_rows", desc: "Rows pinned directly below header (`fixed-data`)", ty: "Vec<T>", default: "[]" },
    ApiRow { name: "selectable", desc: "Enable tri-state checkbox column (`CheckIndicator`)", ty: "bool", default: "false" },
    ApiRow { name: "cross_hover", desc: "Zero-rebuild `Live<Color>` column crosshair hover", ty: "bool", default: "false" },
    ApiRow { name: "manual_scroll", desc: "One-shot scroll by pixel offset or row index", ty: "TableV2ScrollTarget", default: "None" },
    ApiRow { name: "empty_text", desc: "Empty copy (lazy `cx.locale().table.empty_text`)", ty: "Option<String>", default: "locale" },
    ApiRow { name: "overlay", desc: "Full-bounds overlay slot (e.g., loading spinner)", ty: "Slot", default: "None" },
];
