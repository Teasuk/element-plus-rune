//! Interactive Element Plus `2.14.10` `TreeV2` (Virtualized Tree) documentation page.
//!
//! Mirrors all 8 official demos under `.ref/element-plus/docs/examples/tree-v2/`:
//! `basic`, `selectable`, `disabled`, `default-state`, `custom-node`, `custom-icon`,
//! `custom-node-class`, `filter`.

use std::rc::Rc;

use element_plus_rune::data::tree_v2::{TreeV2, TreeV2Node, TreeV2Props};
use element_plus_rune::form::Input;
use element_plus_rune::icons::{DOCUMENT, FOLDER, FOLDER_OPENED};
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::find_route;

#[derive(Clone, Debug, Default)]
struct TreeV2DocFilter(String);

#[derive(Clone, Debug, Default)]
struct TreeV2DocOutput(String);

#[derive(Clone)]
struct TreeV2DocDataCache(Rc<Vec<TreeV2Node>>);

/// Renders the full Element Plus Rune `TreeV2` documentation page with all 8 official demos.
pub fn page(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "虚拟化树形控件，面向大规模层级数据集，仅渲染可视窗口与少量 overscan 行（O(visible)），完整对齐 Element Plus 2.14.10 的复选框级联、禁用行展开、自定义节点/图标、节点类名与过滤。"
    } else {
        "Virtualized tree control for large hierarchies rendering only the visible window plus overscan rows (O(visible)), matching Element Plus 2.14.10 checkboxes, disabled rows with clickable expand chevrons, custom content/icons, custom node classes, and filtering."
    };

    let header = if let Some(route) = find_route("tree-v2") {
        doc_header(route, subtitle, cx)
    } else {
        col()
            .w_full()
            .gap(6.0)
            .child(
                text(if is_zh {
                    "Tree V2 虚拟化树形控件"
                } else {
                    "Virtualized Tree"
                })
                .font(cx.theme().heading(2))
                .color(cx.theme().text_color_primary),
            )
            .child(
                text(subtitle)
                    .font(cx.theme().font_base())
                    .color(cx.theme().text_color_regular)
                    .wrap(),
            )
    };

    col()
        .key("ep-doc-tree-v2")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header)
        .child(demo_card(
            "tree-v2-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            "Virtualized 4-level hierarchy with 2,000+ nodes rendered in a 200px viewport.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-selectable",
            if is_zh {
                "可选择 (selectable)"
            } else {
                "Selectable"
            },
            "Tri-state checkboxes (`CheckIndicator`) cascading across virtualized branches.",
            build_selectable(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-disabled",
            if is_zh {
                "禁用状态 (disabled)"
            } else {
                "Disabled"
            },
            "Nodes containing `2` are disabled using `.aria_disabled(true)` while expand chevrons stay clickable.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-default-state",
            if is_zh {
                "默认展开和默认选中 (default-state)"
            } else {
                "Default expanded and default checked"
            },
            "Initializes uncontrolled `default_expanded_keys` and `default_checked_keys` on the first branch.",
            build_default_state(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-custom-node",
            if is_zh {
                "自定义节点内容 (custom-node)"
            } else {
                "Custom node"
            },
            "Custom `render_content` combining official `Document`/`Folder`/`FolderOpened` icons with colored `[ElementPlus]` prefix.",
            build_custom_node(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-custom-icon",
            if is_zh {
                "自定义图标 (custom-icon)"
            } else {
                "Custom icon"
            },
            "Renders warning-tinted official `Document`, `Folder`, and `FolderOpened` icons by node state.",
            build_custom_icon(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-custom-node-class",
            if is_zh {
                "自定义节点类名 (custom-node-class)"
            } else {
                "Custom node class"
            },
            "Highlights penultimate nodes in `#626AEF` semibold via `TreeV2Props::node_class` and `render_content`.",
            build_custom_node_class(cx),
            cx,
        ))
        .child(demo_card(
            "tree-v2-demo-filter",
            if is_zh {
                "树节点过滤 (filter)"
            } else {
                "Filter"
            },
            "Live keyword filter revealing matching ancestors; non-matching queries display localized `cx.locale().tree.empty_text`.",
            build_filter(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "TreeV2 属性"
            } else {
                "TreeV2 Attributes"
            },
            TREE_V2_API_ROWS,
            cx,
        ))
}

/// Dispatches an individual official `tree-v2` demo by `demo_id`.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "selectable" => build_selectable(cx),
        "disabled" => build_disabled(cx),
        "default-state" => build_default_state(cx),
        "custom-node" => build_custom_node(cx),
        "custom-icon" => build_custom_icon(cx),
        "custom-node-class" => build_custom_node_class(cx),
        "filter" => build_filter(cx),
        _ => return None,
    })
}

/// Deterministically builds a 4-level hierarchy (`2,000+` nodes when `root_count = 40`)
/// matching the structure of `.ref/element-plus/docs/examples/tree-v2/*.vue`.
fn create_tree_data(
    max_deep: usize,
    max_children: usize,
    count: usize,
    deep: usize,
    prefix: &str,
    mark_disabled_2: bool,
    seed: &mut u64,
) -> Vec<TreeV2Node> {
    let mut out = Vec::with_capacity(count);
    for id in 1..=count {
        let node_key = format!("{prefix}-{id}");
        let children = if deep < max_deep {
            *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let span = (max_children + 1) as u64;
            let num = (((*seed >> 32) % span) as usize).max(usize::from(deep == 1));
            let next_max = (max_children / 2).max(2);
            if num > 0 {
                create_tree_data(
                    max_deep,
                    next_max,
                    num,
                    deep + 1,
                    &node_key,
                    mark_disabled_2,
                    seed,
                )
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        let mut node = TreeV2Node::new(node_key.clone(), node_key.clone()).children(children);
        if mark_disabled_2 && node_key.contains('2') {
            node = node.disabled(true);
        }
        out.push(node);
    }
    out
}

fn cached_dataset(
    cx: &UiCtx,
    cache_key: &str,
    root_count: usize,
    max_children: usize,
    mark_disabled_2: bool,
) -> Rc<Vec<TreeV2Node>> {
    let store = cx.store();
    let scope = cx.scope();
    let entry = store.get_or_insert_with(scope, cache_key, || {
        let mut seed = 0x5EED_CAFE_1234_5678u64;
        let nodes = create_tree_data(4, max_children, root_count, 1, "node", mark_disabled_2, &mut seed);
        TreeV2DocDataCache(Rc::new(nodes))
    });
    Rc::clone(&entry.0)
}

fn custom_node_class_data() -> Vec<TreeV2Node> {
    vec![
        TreeV2Node::new("1", "Level one 1").children([TreeV2Node::new("4", "Level two 1-1")
            .class_tag("is-penultimate")
            .children([
                TreeV2Node::new("9", "Level three 1-1-1"),
                TreeV2Node::new("10", "Level three 1-1-2"),
            ])]),
        TreeV2Node::new("2", "Level one 2")
            .class_tag("is-penultimate")
            .children([
                TreeV2Node::new("5", "Level two 2-1"),
                TreeV2Node::new("6", "Level two 2-2"),
            ]),
        TreeV2Node::new("3", "Level one 3")
            .class_tag("is-penultimate")
            .children([
                TreeV2Node::new("7", "Level two 3-1"),
                TreeV2Node::new("8", "Level two 3-2"),
            ]),
    ]
}

fn build_basic(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-basic", 40, 14, false);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let last = store
        .get_or_insert_with(&scope, "doc-tree-v2-basic-last", TreeV2DocOutput::default)
        .0;
    let s_click = store;
    let sc_click = scope;

    col()
        .w_full()
        .gap(8.0)
        .child(
            TreeV2::new("doc-tree-v2-basic", data)
                .max_width(600.0)
                .height(200.0)
                .on_node_click_handler(Rc::new(move |_, node, _| {
                    s_click.set(
                        &sc_click,
                        "doc-tree-v2-basic-last",
                        TreeV2DocOutput(format!("Clicked: {}", node.label)),
                    );
                }))
                .build(cx),
        )
        .child(
            text(if last.is_empty() {
                "Click a node to inspect selection.".to_owned()
            } else {
                last
            })
            .font(cx.theme().font_extra_small())
            .color(cx.theme().text_color_secondary),
        )
}

fn build_selectable(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-selectable", 40, 14, false);
    TreeV2::new("doc-tree-v2-selectable", data)
        .max_width(600.0)
        .height(200.0)
        .show_checkbox(true)
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-disabled", 40, 14, true);
    TreeV2::new("doc-tree-v2-disabled", data)
        .max_width(600.0)
        .height(200.0)
        .show_checkbox(true)
        .build(cx)
}

fn build_default_state(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-default", 40, 14, false);
    let mut default_expanded = Vec::new();
    let mut default_checked = Vec::new();
    for datum in data.iter() {
        if let Some(first_child) = datum.children.first() {
            default_expanded.push(datum.key.clone());
            default_checked.push(first_child.key.clone());
            break;
        }
    }
    TreeV2::new("doc-tree-v2-default-state", data)
        .max_width(600.0)
        .height(200.0)
        .show_checkbox(true)
        .default_expanded_keys(default_expanded)
        .default_checked_keys(default_checked)
        .build(cx)
}

fn build_custom_node(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-custom-node", 40, 14, false);
    TreeV2::new("doc-tree-v2-custom-node", data)
        .max_width(600.0)
        .height(200.0)
        .render_content(|node, info, inner_cx| {
            let theme = inner_cx.theme();
            let icon = if info.is_leaf {
                &DOCUMENT
            } else if !info.expanded {
                &FOLDER
            } else {
                &FOLDER_OPENED
            };
            let prefix_color = if info.is_leaf {
                theme.success.base
            } else {
                theme.primary.base
            };
            let node_font = theme.font_base().lh((theme.font_size_base * 1.5).round());
            row()
                .min_w(0.0)
                .center_y()
                .child(
                    ElIcon::new(icon)
                        .size(14.0)
                        .color(theme.text_color_regular)
                        .build(inner_cx),
                )
                .child(
                    text("[ElementPlus]")
                        .font(node_font)
                        .color(prefix_color)
                        .pl(5.0)
                        .pr(10.0)
                        .shrink_by(0.0),
                )
                .child(
                    text(node.label.clone())
                        .font(node_font)
                        .color(theme.text_color_regular)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x(),
                )
        })
        .build(cx)
}

fn build_custom_icon(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-custom-icon", 40, 14, false);
    TreeV2::new("doc-tree-v2-custom-icon", data)
        .max_width(600.0)
        .height(200.0)
        .render_content(|node, info, inner_cx| {
            let theme = inner_cx.theme();
            let icon = if info.is_leaf {
                &DOCUMENT
            } else if !info.expanded {
                &FOLDER
            } else {
                &FOLDER_OPENED
            };
            row()
                .min_w(0.0)
                .gap(5.0)
                .center_y()
                .child(
                    ElIcon::new(icon)
                        .size(14.0)
                        .color(theme.warning.base)
                        .build(inner_cx),
                )
                .child(
                    text(node.label.clone())
                        .font(theme.font_base().lh((theme.font_size_base * 1.5).round()))
                        .color(theme.text_color_regular)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x(),
                )
        })
        .build(cx)
}

fn build_custom_node_class(cx: &UiCtx) -> El {
    let accent = hex(0x626AEF);
    let props = TreeV2Props::new().node_class(|node, _ctx| node.class_tag.clone());
    TreeV2::new("doc-tree-v2-custom-class", custom_node_class_data())
        .max_width(600.0)
        .height(200.0)
        .show_checkbox(true)
        .expand_on_click_node(false)
        .default_expand_all(true)
        .props(props)
        .render_content(move |node, info, inner_cx| {
            let theme = inner_cx.theme();
            let is_penultimate = info.class_tag.as_deref() == Some("is-penultimate");
            let font = if is_penultimate {
                theme.font_strong()
            } else {
                theme.font_base()
            };
            let color = if is_penultimate {
                accent
            } else {
                theme.text_color_regular
            };
            text(node.label.clone())
                .font(font)
                .color(color)
                .truncate()
                .shrink_by(0.0)
                .clip_x()
        })
        .build(cx)
}

fn build_filter(cx: &UiCtx) -> El {
    let data = cached_dataset(cx, "doc-tree-v2-data-filter", 5, 10, false);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let query = store
        .get_or_insert_with(&scope, "doc-tree-v2-filter-q", TreeV2DocFilter::default)
        .0;

    let s_in = store.clone();
    let sc_in = scope.clone();
    let s_clr = store;
    let sc_clr = scope;

    col()
        .w_full()
        .gap(10.0)
        .child(
            Input::new("doc-tree-v2-filter-input")
                .width(240.0)
                .placeholder("Please enter keyword")
                .clearable(true)
                .on_input_handler(Rc::new(move |_, val, _| {
                    s_in.set(
                        &sc_in,
                        "doc-tree-v2-filter-q",
                        TreeV2DocFilter(val.to_owned()),
                    );
                }))
                .on_clear_handler(TxHandler::from_erased(move |_, _| {
                    s_clr.set(
                        &sc_clr,
                        "doc-tree-v2-filter-q",
                        TreeV2DocFilter(String::new()),
                    );
                }))
                .build(cx),
        )
        .child(
            TreeV2::new("doc-tree-v2-filter", data)
                .max_width(600.0)
                .height(200.0)
                .filter_text(query)
                .filter_method(|q, node| node.label.contains(q))
                .build(cx),
        )
}

const TREE_V2_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "data", desc: "Hierarchical virtualized tree nodes", ty: "Vec<TreeV2Node>", default: "[]" },
    ApiRow { name: "height", desc: "Fixed viewport height in logical points", ty: "f32", default: "200.0" },
    ApiRow { name: "item_size", desc: "Uniform row height in logical points", ty: "f32", default: "26.0" },
    ApiRow { name: "overscan", desc: "Extra rows rendered above/below viewport", ty: "usize", default: "4" },
    ApiRow { name: "indent", desc: "Horizontal indent per depth level (px)", ty: "f32", default: "16.0" },
    ApiRow { name: "scrollbar_always_on", desc: "Keep overlay scrollbar always visible", ty: "bool", default: "false" },
    ApiRow { name: "empty_text", desc: "Empty copy override (lazy locale default)", ty: "Option<String>", default: "cx.locale().tree" },
    ApiRow { name: "show_checkbox", desc: "Render tri-state CheckIndicator beside rows", ty: "bool", default: "false" },
    ApiRow { name: "check_strictly", desc: "Decouple parent and child check state", ty: "bool", default: "false" },
    ApiRow { name: "check_on_click_node", desc: "Toggle check when clicking row label", ty: "bool", default: "false" },
    ApiRow { name: "default_expand_all", desc: "Expand all branch nodes initially", ty: "bool", default: "false" },
    ApiRow { name: "default_expanded_keys", desc: "Initial uncontrolled expanded keys", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "default_checked_keys", desc: "Initial uncontrolled checked keys", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "expand_on_click_node", desc: "Expand/collapse branch on label click", ty: "bool", default: "true" },
    ApiRow { name: "auto_expand_parent", desc: "Expand ancestors for default_expanded_keys", ty: "bool", default: "true" },
    ApiRow { name: "accordion", desc: "Allow only one sibling expanded at a time", ty: "bool", default: "false" },
    ApiRow { name: "highlight_current", desc: "Highlight active current node row", ty: "bool", default: "false" },
    ApiRow { name: "filter_text / filter", desc: "Filter query preserving ancestor paths", ty: "Option<String>", default: "None" },
    ApiRow { name: "filter_method", desc: "Custom node filter predicate", ty: "Fn(&str,&TreeV2Node)", default: "substring" },
    ApiRow { name: "props", desc: "Custom node_class and label_color hooks", ty: "TreeV2Props", default: "default" },
    ApiRow { name: "render_content", desc: "Custom node row content renderer", ty: "Fn(node,ctx,cx)", default: "None" },
];
