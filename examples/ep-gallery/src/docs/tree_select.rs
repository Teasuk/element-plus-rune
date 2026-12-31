//! Interactive Element Plus `2.14.10` `TreeSelect` documentation page.
//!
//! Mirrors all 8 official demos under `.ref/element-plus/docs/examples/tree-select/`:
//! `basic`, `check-strictly`, `disabled`, `filterable`, `lazy`, `multiple`, `node-key`, `slots`.

use std::cell::Cell;
use std::rc::Rc;

use element_plus_rune::form::{TreeSelect, TreeSelectNode};
use element_plus_rune::prelude::*;
use rune::{El, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, pill_badge};

const DEMO_LOG_KEY: &str = "ep-doc-tree-select/log";
const FILTER_METHOD_KEY: &str = "ep-doc-tree-select/filter-method-query";
const LAZY_SEQ_KEY: &str = "ep-doc-tree-select/lazy-seq";

#[derive(Clone, Debug, Default)]
struct TreeSelectDemoLog {
    last_value: Option<String>,
}

fn sample_data() -> Vec<TreeSelectNode> {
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
        TreeSelectNode::new("3", "Level one 3")
            .child(
                TreeSelectNode::new("3-1", "Level two 3-1")
                    .child(TreeSelectNode::new("3-1-1", "Level three 3-1-1")),
            )
            .child(
                TreeSelectNode::new("3-2", "Level two 3-2")
                    .child(TreeSelectNode::new("3-2-1", "Level three 3-2-1")),
            ),
    ]
}

fn disabled_data() -> Vec<TreeSelectNode> {
    vec![
        TreeSelectNode::new("1", "Level one 1")
            .disabled(true)
            .child(
                TreeSelectNode::new("1-1", "Level two 1-1")
                    .disabled(true)
                    .child(TreeSelectNode::new("1-1-1", "Level three 1-1-1").disabled(true)),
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
        TreeSelectNode::new("3", "Level one 3")
            .child(
                TreeSelectNode::new("3-1", "Level two 3-1")
                    .child(TreeSelectNode::new("3-1-1", "Level three 3-1-1")),
            )
            .child(
                TreeSelectNode::new("3-2", "Level two 3-2")
                    .child(TreeSelectNode::new("3-2-1", "Level three 3-2-1")),
            ),
    ]
}

fn node_key_data() -> Vec<TreeSelectNode> {
    vec![
        TreeSelectNode::new("1", "Level one 1")
            .child(TreeSelectNode::new("2", "Level two 1-1"))
            .child(TreeSelectNode::new("3", "Level two 1-2")),
    ]
}

fn record_single(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val: &str, _| {
        store.update(&scope, DEMO_LOG_KEY, TreeSelectDemoLog::default, |log| {
            log.last_value = Some(if val.is_empty() {
                "(cleared)".into()
            } else {
                val.to_owned()
            });
        });
    }
}

fn record_multi(cx: &UiCtx) -> impl Fn(&[String], &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |vals: &[String], _| {
        store.update(&scope, DEMO_LOG_KEY, TreeSelectDemoLog::default, |log| {
            log.last_value = Some(format!("[{}]", vals.join(", ")));
        });
    }
}

fn labeled_item(title: &'static str, widget: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .gap(6.0)
        .child(
            text(title)
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(widget)
}

/// Full interactive Element Plus Rune `TreeSelect` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<TreeSelectDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();
    let sel_tint = theme.primary.base.alpha(0.22);

    let title = if is_zh {
        "TreeSelect 树形选择"
    } else {
        "TreeSelect"
    };
    let subtitle = if is_zh {
        "带有下拉菜单的树形选择器，兼容 Select 与 Tree 的核心能力，支持复选框级联、严格模式、禁用节点展开、搜索过滤、懒加载与自定义节点内容。"
    } else {
        "A tree selector inside a dropdown combining Select and Tree capabilities: checkbox cascade, check-strictly, clickable expand chevrons on disabled nodes, filtering, lazy loading, and custom node content."
    };

    let header = col()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .selection_group(true)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    text(title)
                        .font(theme.heading(1))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(pill_badge(
                    "Form",
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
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
                if is_zh { "最近选择" } else { "Last value" },
                log.last_value
                    .as_deref()
                    .unwrap_or(if is_zh { "暂无" } else { "None" })
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-tree-select")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header)
        .child(demo_card(
            "ts-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Standard single-selection tree dropdown and variant with `show_checkbox`.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-check-strictly",
            if is_zh {
                "选择任意级别 (check-strictly)"
            } else {
                "Select any level"
            },
            "Enable `check_strictly` to select parent branches directly; combine with `show_checkbox` and `check_on_click_node`.",
            build_check_strictly(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-disabled",
            if is_zh { "禁用选项 (disabled)" } else { "Disabled option" },
            "Disabled rows use `.aria_disabled(true)` so selection locks while expand chevrons stay clickable.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-filterable",
            if is_zh { "可筛选 (filterable)" } else { "Filterable" },
            "Built-in filtering, external `filter_method`, and per-node `filter_node_method`.",
            build_filterable(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-lazy",
            if is_zh { "懒加载 (lazy)" } else { "Lazy load" },
            "Load root and child nodes dynamically on open/expand, with `cache_data` label fallback for pre-selected values.",
            build_lazy(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-multiple",
            if is_zh { "多选 (multiple)" } else { "Multiple select" },
            "Multi-select tags with plain selection, cascading checkboxes, and strict `check_on_click_node`.",
            build_multiple(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-node-key",
            if is_zh { "自定义节点键 (node-key)" } else { "Custom node key" },
            "Configure `node_key(\"id\")` with `default_values`, `show_checkbox`, `multiple`, and `default_expand_all`.",
            build_node_key(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-slots",
            if is_zh { "自定义内容 (slots)" } else { "Custom content" },
            "Render custom node labels via `render_content` (suffix tag and `#626AEF` styled label).",
            build_slots(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "TreeSelect 属性"
            } else {
                "TreeSelect Attributes"
            },
            TREE_SELECT_API_ROWS,
            cx,
        ))
}

/// Renders an individual official demo by filename slug (`--demo tree-select/<demo_id>`).
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "check-strictly" => build_check_strictly(cx),
        "disabled" => build_disabled(cx),
        "filterable" => build_filterable(cx),
        "lazy" => build_lazy(cx),
        "multiple" => build_multiple(cx),
        "node-key" => build_node_key(cx),
        "slots" => build_slots(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled_item(
            "default",
            TreeSelect::new("ts-basic-default")
                .width(240.0)
                .data(sample_data())
                .render_after_expand(false)
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "show checkbox",
            TreeSelect::new("ts-basic-checkbox")
                .width(240.0)
                .data(sample_data())
                .render_after_expand(false)
                .show_checkbox(true)
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
}

fn build_check_strictly(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let divider = || el().w_full().h(1.0).fill(theme.border_color);
    let inline_row = |label: &'static str, field: El| {
        row()
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .center_y()
            .gap(8.0)
            .child(
                text(label)
                    .font(theme.font_base())
                    .color(theme.text_color_regular),
            )
            .child(field)
    };
    col()
        .w_full()
        .min_w(0.0)
        .gap(24.0)
        .child(
            TreeSelect::new("ts-strict-plain")
                .width(240.0)
                .data(sample_data())
                .check_strictly(true)
                .render_after_expand(false)
                .on_change_any(record_single(cx))
                .build(cx),
        )
        .child(divider())
        .child(inline_row(
            "show checkbox:",
            TreeSelect::new("ts-strict-cb")
                .width(240.0)
                .data(sample_data())
                .check_strictly(true)
                .render_after_expand(false)
                .show_checkbox(true)
                .on_change_any(record_single(cx))
                .build(cx),
        ))
        .child(divider())
        .child(inline_row(
            "show checkbox with `check-on-click-node`:",
            TreeSelect::new("ts-strict-click")
                .width(240.0)
                .data(sample_data())
                .check_strictly(true)
                .render_after_expand(false)
                .show_checkbox(true)
                .check_on_click_node(true)
                .on_change_any(record_single(cx))
                .build(cx),
        ))
}

fn build_disabled(cx: &UiCtx) -> El {
    TreeSelect::new("ts-disabled-demo")
        .width(240.0)
        .data(disabled_data())
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_filterable(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let ext_query = store
        .get::<String>(&scope, FILTER_METHOD_KEY)
        .unwrap_or_default();
    let ext_data: Vec<TreeSelectNode> = if ext_query.is_empty() {
        sample_data()
    } else {
        sample_data()
            .into_iter()
            .filter(|n| n.label.contains(ext_query.as_str()))
            .collect()
    };

    let st_f = store;
    let sc_f = scope;
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled_item(
            "filterable",
            TreeSelect::new("ts-filter-basic")
                .width(240.0)
                .data(sample_data())
                .filterable(true)
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "filter method",
            TreeSelect::new("ts-filter-method")
                .width(240.0)
                .data(ext_data)
                .filterable(true)
                .filter_method_any(move |q, _| {
                    st_f.set(&sc_f, FILTER_METHOD_KEY, q.to_owned());
                })
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "filter node method",
            TreeSelect::new("ts-filter-node")
                .width(240.0)
                .data(sample_data())
                .filterable(true)
                .filter_node_method(|q, node| node.label.contains(q))
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
}

fn make_lazy_loader(store: element_plus_rune::WidgetStore, scope: String, slot_key: &'static str) -> impl Fn(&TreeSelectNode, usize) -> std::result::Result<Vec<TreeSelectNode>, String> + 'static {
    let counter = Rc::new(Cell::new(
        store.get::<usize>(&scope, slot_key).unwrap_or(0),
    ));
    move |node: &TreeSelectNode, _level: usize| {
        if node.is_leaf == Some(true) {
            return Ok(Vec::new());
        }
        let next = |c: &Rc<Cell<usize>>| {
            let v = c.get() + 1;
            c.set(v);
            v
        };
        let id1 = next(&counter);
        let id2 = next(&counter);
        store.set_silent(&scope, slot_key, id2);
        Ok(vec![
            TreeSelectNode::new(id1.to_string(), format!("lazy load node{id1}")),
            TreeSelectNode::leaf(id2.to_string(), format!("lazy load node{id2}")),
        ])
    }
}

fn build_lazy(cx: &UiCtx) -> El {
    let loader1 = make_lazy_loader(cx.store().clone(), cx.scope().to_owned(), LAZY_SEQ_KEY);
    let loader2 = make_lazy_loader(
        cx.store().clone(),
        cx.scope().to_owned(),
        "ep-doc-tree-select/lazy-seq-cached",
    );
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled_item(
            "lazy",
            TreeSelect::new("ts-lazy-basic")
                .width(240.0)
                .lazy(true)
                .load_fn(loader1)
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "show lazy load label (cache-data)",
            TreeSelect::new("ts-lazy-cached")
                .width(240.0)
                .lazy(true)
                .default_value("5")
                .cache_data([TreeSelectNode::leaf("5", "lazy load node5")])
                .load_fn(loader2)
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
}

fn build_multiple(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled_item(
            "multiple",
            TreeSelect::new("ts-multi-plain")
                .width(240.0)
                .multiple(true)
                .render_after_expand(false)
                .data(sample_data())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "show checkbox",
            TreeSelect::new("ts-multi-cb")
                .width(240.0)
                .multiple(true)
                .show_checkbox(true)
                .render_after_expand(false)
                .data(sample_data())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "check-strictly + check-on-click-node",
            TreeSelect::new("ts-multi-strict")
                .width(240.0)
                .multiple(true)
                .show_checkbox(true)
                .check_strictly(true)
                .check_on_click_node(true)
                .render_after_expand(false)
                .data(sample_data())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
            cx,
        ))
}

fn build_node_key(cx: &UiCtx) -> El {
    TreeSelect::new("ts-node-key-demo")
        .width(240.0)
        .node_key("id")
        .data(node_key_data())
        .default_values(["2".into()])
        .show_checkbox(true)
        .multiple(true)
        .default_expand_all(true)
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_slots(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled_item(
            "default slot",
            TreeSelect::new("ts-slots-default")
                .width(240.0)
                .data(sample_data())
                .render_content(|node, _ctx, inner_cx| {
                    let th = inner_cx.theme();
                    row()
                        .gap(2.0)
                        .min_w(0.0)
                        .center_y()
                        .child(
                            text(node.label.clone())
                                .font(th.font_base())
                                .color(th.text_color_regular)
                                .truncate()
                                .shrink_by(0.0)
                                .clip_x(),
                        )
                        .child(
                            text("(suffix)")
                                .font(th.font_sm())
                                .color(th.text_color_secondary)
                                .shrink_by(0.0),
                        )
                })
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
        .child(labeled_item(
            "render-content",
            TreeSelect::new("ts-slots-render")
                .width(240.0)
                .data(sample_data())
                .render_content(|node, _ctx, inner_cx| {
                    let th = inner_cx.theme();
                    text(node.label.clone())
                        .font(TextStyle::new(th.font_size_base, 400.0))
                        .color(hex(0x626AEF))
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x()
                })
                .on_change_any(record_single(cx))
                .build(cx),
            cx,
        ))
}

const TREE_SELECT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "data", desc: "Hierarchical TreeSelectNode list.", ty: "Vec<TreeSelectNode>", default: "[]" },
    ApiRow { name: "value / values", desc: "Controlled single or multiple selected value(s).", ty: "String / Vec<String>", default: "None" },
    ApiRow { name: "default_value / default_values", desc: "Initial uncontrolled value(s) stored in WidgetStore.", ty: "String / Vec<String>", default: "None / []" },
    ApiRow { name: "node_key", desc: "Conceptual key field name (e.g. \"value\" or \"id\").", ty: "String", default: "\"value\"" },
    ApiRow { name: "multiple", desc: "Enable multi-selection mode with SelectionTag chips.", ty: "bool", default: "false" },
    ApiRow { name: "show_checkbox", desc: "Render tri-state CheckIndicator checkboxes on rows.", ty: "bool", default: "false" },
    ApiRow { name: "check_strictly", desc: "Decouple parent/child checks and allow selecting branches.", ty: "bool", default: "false" },
    ApiRow { name: "check_on_click_node", desc: "Check/select node when clicking anywhere on row content.", ty: "bool", default: "false" },
    ApiRow { name: "default_expand_all", desc: "Expand all branch nodes on initial mount.", ty: "bool", default: "false" },
    ApiRow { name: "filterable", desc: "Embed PopupSearchBox for live tree filtering.", ty: "bool", default: "false" },
    ApiRow { name: "filter_method / filter_node_method", desc: "External filter callback or per-node predicate.", ty: "Fn", default: "None" },
    ApiRow { name: "lazy / load_fn / cache_data", desc: "Lazy load nodes on open/expand with cached label lookup.", ty: "bool / Fn / Vec", default: "false / None / []" },
    ApiRow { name: "clearable", desc: "Display FieldClearButton when a value is selected.", ty: "bool", default: "false" },
    ApiRow { name: "disabled / size", desc: "Disable control or override ComponentSize height.", ty: "bool / ComponentSize", default: "false / inherited" },
    ApiRow { name: "placeholder / empty_text / no_match_text", desc: "Optional copy (lazy fallback: cx.locale().{select,tree}).", ty: "Option<String>", default: "None" },
    ApiRow { name: "render_content / tag_renderer", desc: "Custom node content and multi-select tag renderers.", ty: "Fn", default: "None" },
];
