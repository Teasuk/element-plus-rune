//! Interactive Element Plus `2.14.10` `Tree` documentation page.
//!
//! Mirrors all 12 official demos under `.ref/element-plus/docs/examples/tree/`:
//! `basic`, `selectable`, `custom-leaf`, `multiple-times-load`, `disabled`, `default-state`,
//! `checking-tree`, `customized-node`, `custom-node-class`, `filtering`, `accordion`, `draggable`.

use std::rc::Rc;

use element_plus_rune::basic::Button;
use element_plus_rune::data::{Tree, TreeDropType, TreeNode};
use element_plus_rune::form::Input;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

#[derive(Clone, Debug, Default)]
struct TreeDocFilter(String);

#[derive(Clone, Debug, Default)]
struct TreeDocOutput(String);

#[derive(Clone, Copy, Debug)]
struct TreeDocNextId(usize);

impl Default for TreeDocNextId {
    fn default() -> Self {
        Self(1000)
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用清晰的层级结构展示信息，可展开或折叠。完整对齐 Element Plus 2.14.10 的复选框级联、懒加载重试、禁用行展开、节点过滤、手风琴与拖拽排序。"
    } else {
        "Display a set of data with hierarchies matching Element Plus 2.14.10 tri-state checkboxes, lazy loading with retry, disabled rows with clickable expand chevrons, filtering, accordion mode, and drag-and-drop."
    };

    col()
        .key("ep-doc-tree")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "tree-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Basic tree structure with expandable nested levels.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-selectable",
            if is_zh { "可选择 (selectable)" } else { "Selectable" },
            "Lazy-loaded tree with checkboxes displaying dynamically generated zones on expand.",
            build_selectable(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-custom-leaf",
            if is_zh { "懒加载自定义叶子节点 (custom-leaf)" } else { "Custom leaf node in lazy mode" },
            "Explicit `is_leaf(true)` hides the expand chevron immediately; empty lazy results hide it after load.",
            build_custom_leaf(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-multiple-times-load",
            if is_zh { "多次加载 (multiple-times-load)" } else { "Multiple times load" },
            "Simulates failed lazy loads for the first 3 clicks on `region`; the 4th click resolves `zone1`–`zone3`.",
            build_multiple_times_load(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled checkbox" },
            "Disabled rows use `.aria_disabled(true)` so checkboxes lock while expand chevrons stay clickable.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-default-state",
            if is_zh { "默认展开和默认选中 (default-state)" } else { "Default expanded and default checked" },
            "Initialize uncontrolled expansion (`default_expanded_keys`) and selection (`default_checked_keys`).",
            build_default_state(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-checking-tree",
            if is_zh { "树节点的选择 (checking-tree)" } else { "Tree node checking" },
            "Read and update checked keys imperatively via `WidgetStore` helpers (`get`, `set`, `reset`).",
            build_checking_tree(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-customized-node",
            if is_zh { "自定义节点内容 (customized-node)" } else { "Custom node content" },
            "Interactive `Append` and `Delete` actions rendered via `render_content`.",
            build_customized_node(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-custom-node-class",
            if is_zh { "自定义节点类名 (custom-node-class)" } else { "Custom node class" },
            "Penultimate nodes tinted `#626AEF` with inline wrapping leaf children.",
            build_custom_node_class(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-filtering",
            if is_zh { "树节点过滤 (filtering)" } else { "Tree node filtering" },
            "Filter tree nodes dynamically while auto-expanding matching ancestor paths; empty state uses `cx.locale().tree.empty_text`.",
            build_filtering(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-accordion",
            if is_zh { "手风琴模式 (accordion)" } else { "Accordion" },
            "Only one sibling node at the same level may be expanded at a time.",
            build_accordion(cx),
            cx,
        ))
        .child(demo_card(
            "tree-demo-draggable",
            if is_zh { "可拖拽节点 (draggable)" } else { "Draggable" },
            "Drag nodes to reorder (`before`, `inner`, `after`). Disallows dropping inside `Level two 3-1` and dragging `Level three 3-1-1`.",
            build_draggable(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Tree 属性" } else { "Tree Attributes" },
            TREE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "selectable" => build_selectable(cx),
        "custom-leaf" => build_custom_leaf(cx),
        "multiple-times-load" => build_multiple_times_load(cx),
        "disabled" => build_disabled(cx),
        "default-state" => build_default_state(cx),
        "checking-tree" => build_checking_tree(cx),
        "customized-node" => build_customized_node(cx),
        "custom-node-class" => build_custom_node_class(cx),
        "filtering" => build_filtering(cx),
        "accordion" => build_accordion(cx),
        "draggable" => build_draggable(cx),
        _ => return None,
    })
}

fn basic_data() -> Vec<TreeNode> {
    vec![
        TreeNode::new("1", "Level one 1").children([
            TreeNode::new("1-1", "Level two 1-1").children([
                TreeNode::new("1-1-1", "Level three 1-1-1"),
            ]),
        ]),
        TreeNode::new("2", "Level one 2").children([
            TreeNode::new("2-1", "Level two 2-1").children([
                TreeNode::new("2-1-1", "Level three 2-1-1"),
            ]),
            TreeNode::new("2-2", "Level two 2-2").children([
                TreeNode::new("2-2-1", "Level three 2-2-1"),
            ]),
        ]),
        TreeNode::new("3", "Level one 3").children([
            TreeNode::new("3-1", "Level two 3-1").children([
                TreeNode::new("3-1-1", "Level three 3-1-1"),
            ]),
            TreeNode::new("3-2", "Level two 3-2").children([
                TreeNode::new("3-2-1", "Level three 3-2-1"),
            ]),
        ]),
    ]
}

fn id_data() -> Vec<TreeNode> {
    vec![
        TreeNode::new("1", "Level one 1").children([
            TreeNode::new("4", "Level two 1-1").children([
                TreeNode::new("9", "Level three 1-1-1"),
                TreeNode::new("10", "Level three 1-1-2"),
            ]),
        ]),
        TreeNode::new("2", "Level one 2").children([
            TreeNode::new("5", "Level two 2-1"),
            TreeNode::new("6", "Level two 2-2"),
        ]),
        TreeNode::new("3", "Level one 3").children([
            TreeNode::new("7", "Level two 3-1"),
            TreeNode::new("8", "Level two 3-2"),
        ]),
    ]
}

fn disabled_data() -> Vec<TreeNode> {
    vec![TreeNode::new("1", "Level one 1").children([
        TreeNode::new("3", "Level two 2-1").children([
            TreeNode::new("4", "Level three 3-1-1"),
            TreeNode::new("5", "Level three 3-1-2").disabled(true),
        ]),
        TreeNode::new("2", "Level two 2-2")
            .disabled(true)
            .children([
                TreeNode::new("6", "Level three 3-2-1"),
                TreeNode::new("7", "Level three 3-2-2").disabled(true),
            ]),
    ])]
}

fn custom_node_class_data() -> Vec<TreeNode> {
    vec![
        TreeNode::new("1", "Level one 1").children([
            TreeNode::new("4", "Level two 1-1")
                .class_tag("penultimate")
                .children([
                    TreeNode::new("9", "Level three 1-1-1"),
                    TreeNode::new("10", "Level three 1-1-2"),
                ]),
        ]),
        TreeNode::new("2", "Level one 2")
            .class_tag("penultimate")
            .children([
                TreeNode::new("5", "Level two 2-1"),
                TreeNode::new("6", "Level two 2-2"),
            ]),
        TreeNode::new("3", "Level one 3")
            .class_tag("penultimate")
            .children([
                TreeNode::new("7", "Level two 3-1"),
                TreeNode::new("8", "Level two 3-2"),
            ]),
    ]
}

fn build_basic(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let status = store
        .get_or_insert_with(&scope, "doc-tree-basic-last", TreeDocOutput::default)
        .0;
    let s_click = store.clone();
    let sc_click = scope.clone();

    col()
        .w_full()
        .gap(8.0)
        .child(
            Tree::new("doc-tree-basic", basic_data())
                .max_width(600.0)
                .on_node_click_handler(Rc::new(move |_, node, _| {
                    let msg = format!("Clicked: {}", node.label);
                    s_click.set(&sc_click, "doc-tree-basic-last", TreeDocOutput(msg));
                }))
                .build(cx),
        )
        .child(
            text(if status.is_empty() {
                "Click a node to inspect selection.".to_owned()
            } else {
                status
            })
            .font(cx.theme().font_extra_small())
            .color(cx.theme().text_color_secondary),
        )
}

fn build_selectable(cx: &UiCtx) -> El {
    let roots = vec![TreeNode::new("root-1", "Root1"), TreeNode::new("root-2", "Root2")];
    Tree::new("doc-tree-selectable", roots)
        .max_width(600.0)
        .show_checkbox(true)
        .lazy(true)
        .load_fn(|node, _attempt| {
            let depth = node.key.matches('/').count();
            if depth >= 2 {
                return Ok(Vec::new());
            }
            let a = format!("{}/a", node.key);
            let b = format!("{}/b", node.key);
            Ok(vec![
                TreeNode::new(a, format!("zone {}A", depth + 1)),
                TreeNode::new(b, format!("zone {}B", depth + 1)),
            ])
        })
        .build(cx)
}

fn build_custom_leaf(cx: &UiCtx) -> El {
    let roots = vec![TreeNode::new("region", "region")];
    Tree::new("doc-tree-custom-leaf", roots)
        .max_width(600.0)
        .show_checkbox(true)
        .lazy(true)
        .load_fn(|node, _attempt| {
            if node.key == "region" {
                Ok(vec![
                    TreeNode::leaf("leaf", "leaf"),
                    TreeNode::new("zone", "zone"),
                ])
            } else {
                Ok(Vec::new())
            }
        })
        .build(cx)
}

fn build_multiple_times_load(cx: &UiCtx) -> El {
    let roots = vec![TreeNode::new("region", "region")];
    Tree::new("doc-tree-multi-load", roots)
        .max_width(600.0)
        .lazy(true)
        .load_fn(|_node, attempt| {
            if attempt > 3 {
                Ok(vec![
                    TreeNode::leaf("zone1", "zone1"),
                    TreeNode::leaf("zone2", "zone2"),
                    TreeNode::leaf("zone3", "zone3"),
                ])
            } else {
                Err(format!("Attempt {attempt}/3 rejected — click again to retry"))
            }
        })
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    Tree::new("doc-tree-disabled", disabled_data())
        .max_width(600.0)
        .show_checkbox(true)
        .default_expanded_keys(["1", "3"])
        .build(cx)
}

fn build_default_state(cx: &UiCtx) -> El {
    Tree::new("doc-tree-default-state", id_data())
        .max_width(600.0)
        .show_checkbox(true)
        .default_expanded_keys(["2", "3"])
        .default_checked_keys(["5"])
        .build(cx)
}

fn build_checking_tree(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let tree_key = "doc-tree-checking";
    let fallback = id_data();
    let output = store
        .get_or_insert_with(&scope, "doc-tree-checking-out", TreeDocOutput::default)
        .0;

    let tree_el = Tree::new(tree_key, fallback.clone())
        .max_width(600.0)
        .show_checkbox(true)
        .default_expand_all(true)
        .highlight_current(true)
        .build(cx);

    let (s1, sc1, f1) = (store.clone(), scope.clone(), fallback.clone());
    let (s2, sc2, f2) = (store.clone(), scope.clone(), fallback.clone());
    let (s3, sc3, f3) = (store.clone(), scope.clone(), fallback.clone());
    let (s4, sc4, f4) = (store.clone(), scope.clone(), fallback);
    let (s5, sc5) = (store, scope);

    col()
        .w_full()
        .gap(10.0)
        .child(tree_el)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("get by node")
                        .key("doc-tree-ck-get-node")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            let keys = Tree::get_checked_keys(&s1, &sc1, tree_key, false, &f1, false);
                            s1.set(
                                &sc1,
                                "doc-tree-checking-out",
                                TreeDocOutput(format!("Checked nodes: [{}]", keys.join(", "))),
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("get by key")
                        .key("doc-tree-ck-get-key")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            let keys = Tree::get_checked_keys(&s2, &sc2, tree_key, true, &f2, false);
                            s2.set(
                                &sc2,
                                "doc-tree-checking-out",
                                TreeDocOutput(format!("Checked leaf keys: [{}]", keys.join(", "))),
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("set by node")
                        .key("doc-tree-ck-set-node")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            Tree::set_checked_keys(&s3, &sc3, tree_key, ["5", "9"], &f3, false);
                            s3.set(
                                &sc3,
                                "doc-tree-checking-out",
                                TreeDocOutput("Set keys: [5, 9]".into()),
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("set by key")
                        .key("doc-tree-ck-set-key")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            Tree::set_checked_keys(&s4, &sc4, tree_key, ["3"], &f4, false);
                            s4.set(
                                &sc4,
                                "doc-tree-checking-out",
                                TreeDocOutput("Set keys: [3]".into()),
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new("reset")
                        .key("doc-tree-ck-reset")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            Tree::reset_checked(&s5, &sc5, tree_key);
                            s5.set(
                                &sc5,
                                "doc-tree-checking-out",
                                TreeDocOutput("Checked reset.".into()),
                            );
                        })
                        .build(cx),
                ),
        )
        .child(
            text(if output.is_empty() {
                "Use the buttons above to read or mutate checked keys.".to_owned()
            } else {
                output
            })
            .font(theme.font_extra_small())
            .color(theme.text_color_secondary),
        )
}

fn build_customized_node(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let tree_key = "doc-tree-custom-node";
    let fallback = id_data();

    Tree::new(tree_key, fallback.clone())
        .max_width(600.0)
        .show_checkbox(true)
        .default_expand_all(true)
        .expand_on_click_node(false)
        .render_content(move |node, _info, inner_cx| {
            let s_add = store.clone();
            let sc_add = scope.clone();
            let pk = node.key.clone();
            let fb_add = fallback.clone();

            let s_del = store.clone();
            let sc_del = scope.clone();
            let dk = node.key.clone();
            let fb_del = fallback.clone();

            row()
                .w_full()
                .min_w(0.0)
                .justify_between()
                .center_y()
                .pr(8.0)
                .child(
                    text(node.label.clone())
                        .font(inner_cx.theme().font_base())
                        .color(inner_cx.theme().text_color_regular)
                        .truncate(),
                )
                .child(
                    row()
                        .gap(4.0)
                        .shrink_by(0.0)
                        .child(
                            Button::new("Append")
                                .key(format!("doc-tree-cn-add-{}", node.key))
                                .primary()
                                .link(true)
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    let mut next = 1000usize;
                                    s_add.update_in_place(
                                        &sc_add,
                                        "doc-tree-next-id",
                                        TreeDocNextId::default,
                                        |st| {
                                            next = st.0;
                                            st.0 += 1;
                                        },
                                    );
                                    let child = TreeNode::new(next.to_string(), "testtest");
                                    Tree::append_node(&s_add, &sc_add, tree_key, &pk, child, &fb_add);
                                })
                                .build(inner_cx),
                        )
                        .child(
                            Button::new("Delete")
                                .key(format!("doc-tree-cn-del-{}", node.key))
                                .danger()
                                .link(true)
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    Tree::remove_node(&s_del, &sc_del, tree_key, &dk, &fb_del);
                                })
                                .build(inner_cx),
                        ),
                )
        })
        .build(cx)
}

fn build_custom_node_class(cx: &UiCtx) -> El {
    let accent = hex(0x626AEF);
    Tree::new("doc-tree-custom-class", custom_node_class_data())
        .max_width(600.0)
        .show_checkbox(true)
        .default_expand_all(true)
        .expand_on_click_node(false)
        .label_color_fn(move |node| {
            (node.class_tag.as_deref() == Some("penultimate")).then_some(accent)
        })
        .inline_children_fn(|node| node.class_tag.as_deref() == Some("penultimate"))
        .build(cx)
}

fn build_filtering(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let query = store
        .get_or_insert_with(&scope, "doc-tree-filter-q", TreeDocFilter::default)
        .0;

    let s_in = store.clone();
    let sc_in = scope.clone();
    let s_clr = store;
    let sc_clr = scope;

    col()
        .w_full()
        .gap(10.0)
        .child(
            Input::new("doc-tree-filter-input")
                .width(240.0)
                .placeholder("Filter keyword")
                .clearable(true)
                .on_input_handler(Rc::new(move |_, val, _| {
                    s_in.set(&sc_in, "doc-tree-filter-q", TreeDocFilter(val.to_owned()));
                }))
                .on_clear_handler(TxHandler::from_erased(move |_, _| {
                    s_clr.set(&sc_clr, "doc-tree-filter-q", TreeDocFilter(String::new()));
                }))
                .build(cx),
        )
        .child(
            Tree::new("doc-tree-filtering", id_data())
                .max_width(600.0)
                .default_expand_all(true)
                .filter_text(query)
                .build(cx),
        )
}

fn build_accordion(cx: &UiCtx) -> El {
    Tree::new("doc-tree-accordion", basic_data())
        .max_width(600.0)
        .accordion(true)
        .build(cx)
}

fn build_draggable(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let last_drop = store
        .get_or_insert_with(&scope, "doc-tree-drag-out", TreeDocOutput::default)
        .0;
    let s_drop = store;
    let sc_drop = scope;

    col()
        .w_full()
        .gap(10.0)
        .child(
            Tree::new("doc-tree-draggable", basic_data())
                .max_width(600.0)
                .draggable(true)
                .default_expand_all(true)
                .allow_drag(|node| !node.label.contains("Level three 3-1-1"))
                .allow_drop(|_, drop_node, ty| {
                    !(drop_node.label == "Level two 3-1" && ty == TreeDropType::Inner)
                })
                .on_node_drop_handler(Rc::new(move |_, drag_k, drop_k, ty, _| {
                    let msg = format!("Dropped {drag_k} {} {drop_k}", ty.as_str());
                    s_drop.set(&sc_drop, "doc-tree-drag-out", TreeDocOutput(msg));
                }))
                .build(cx),
        )
        .child(pill_badge(
            if last_drop.is_empty() {
                "Drag any node except Level three 3-1-1"
            } else {
                &last_drop
            },
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
}

const TREE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "data", desc: "Hierarchical tree nodes", ty: "Vec<TreeNode>", default: "[]" },
    ApiRow { name: "empty_text", desc: "Empty copy override (lazy locale default)", ty: "Option<String>", default: "cx.locale().tree" },
    ApiRow { name: "show_checkbox", desc: "Render tri-state CheckIndicator beside rows", ty: "bool", default: "false" },
    ApiRow { name: "check_strictly", desc: "Decouple parent and child check state", ty: "bool", default: "false" },
    ApiRow { name: "check_descendants", desc: "Propagate checks downward in strict mode", ty: "bool", default: "false" },
    ApiRow { name: "check_on_click_node", desc: "Toggle check when clicking row label", ty: "bool", default: "false" },
    ApiRow { name: "default_expand_all", desc: "Expand all branch nodes initially", ty: "bool", default: "false" },
    ApiRow { name: "default_expanded_keys", desc: "Initial uncontrolled expanded keys", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "default_checked_keys", desc: "Initial uncontrolled checked keys", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "expand_on_click_node", desc: "Expand/collapse branch on label click", ty: "bool", default: "true" },
    ApiRow { name: "auto_expand_parent", desc: "Expand ancestors for default_expanded_keys", ty: "bool", default: "true" },
    ApiRow { name: "accordion", desc: "Allow only one sibling expanded at a time", ty: "bool", default: "false" },
    ApiRow { name: "highlight_current", desc: "Highlight active current node row", ty: "bool", default: "false" },
    ApiRow { name: "draggable", desc: "Enable drag-and-drop node reordering", ty: "bool", default: "false" },
    ApiRow { name: "allow_drag / allow_drop", desc: "Predicates gating drag and drop targets", ty: "Fn(...)->bool", default: "None" },
    ApiRow { name: "filter_text", desc: "Filter query preserving ancestor paths", ty: "Option<String>", default: "None" },
    ApiRow { name: "filter_node_method", desc: "Custom node filter predicate", ty: "Fn(&str,&TreeNode)", default: "substring" },
    ApiRow { name: "indent", desc: "Horizontal indent per depth level (px)", ty: "f32", default: "18.0" },
    ApiRow { name: "node_height", desc: "Tree row content height (px)", ty: "f32", default: "26.0" },
    ApiRow { name: "lazy / load_fn", desc: "Synchronous lazy child loading with retry", ty: "bool / Fn", default: "false / None" },
    ApiRow { name: "render_content", desc: "Custom node row content renderer", ty: "Fn(node,ctx,cx)", default: "None" },
];
