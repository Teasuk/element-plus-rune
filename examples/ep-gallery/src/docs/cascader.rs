//! Interactive Element Plus `2.14.10` `Cascader` documentation page.
//!
//! Mirrors all 18 official Element Plus `2.14.10` demos under `.ref/element-plus/docs/examples/cascader/`:
//! `basic`, `option-disabling`, `clearable`, `last-level`, `multiple-selection`, `any-level`,
//! `filterable`, `custom-content`, `custom-suggestion-item`, `custom-tag`, `dynamic-loading`,
//! `virtual-scroll`, `panel`, `clear-icon`, `show-checked-strategy`, `check-on-click-node`,
//! `custom-header-footer`, `fit-input-width`.

use std::collections::BTreeSet;
use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::Tag;
use element_plus_rune::form::{
    Cascader, CascaderCheckedStrategy, CascaderExpandTrigger, CascaderNode, CascaderPanel,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use element_plus_rune::types::hex;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_LOG_KEY: &str = "ep-doc-cascader/log";
const PREFIX_TOGGLE_KEY: &str = "ep-doc-cascader/show-prefix";
const HEADER_FOOTER_KEY: &str = "ep-doc-cascader/header-footer-vals";
const DYNAMIC_LOADING_SEQ_KEY: &str = "ep-doc-cascader/dynamic-loading-seq";
const VIRTUAL_OPTIONS_KEY: &str = "ep-doc-cascader/virtual-options-20k";

#[derive(Clone, Debug, Default)]
struct CascaderDemoLog {
    last_value: Option<String>,
    change_count: usize,
}

#[derive(Clone, Debug)]
struct ShowPrefixFlag(bool);

impl Default for ShowPrefixFlag {
    fn default() -> Self {
        Self(true)
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<CascaderDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "当一个数据集合有清晰的层级结构时，可通过级联选择器逐级查看并选择，对齐 Element Plus 2.14.10。"
    } else {
        "If the options have a clear hierarchical structure, Cascader can be used to view and select them level by level with Element Plus 2.14.10 parity."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "变更次数" } else { "Changes" },
                log.change_count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近选中" } else { "Last value" },
                log.last_value
                    .as_deref()
                    .unwrap_or(if is_zh { "暂无" } else { "None" })
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-cascader")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "cas-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Child options expand on click (default) or on hover (`CascaderExpandTrigger::Hover`).",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-option-disabling",
            if is_zh { "禁用选项 (option-disabling)" } else { "Disabled option" },
            "Nodes marked `.disabled(true)` remain muted and cannot be expanded or selected.",
            build_option_disabling(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-clearable",
            if is_zh { "可清空 (clearable)" } else { "Clearable" },
            "Enable `clearable(true)` to reset selection with the shared `FieldClearButton`.",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-last-level",
            if is_zh { "仅显示最后一级 (last-level)" } else { "Display only the last level" },
            "Set `show_all_levels(false)` to display only the leaf node label inside the input.",
            build_last_level(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-multiple-selection",
            if is_zh { "多选 (multiple-selection)" } else { "Multiple Selection" },
            "Display all tags, collapse tags, add a hover tooltip for collapsed tags, or cap visible tags via `max_collapse_tags(3)`.",
            build_multiple_selection(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-any-level",
            if is_zh { "选择任意一级选项 (any-level)" } else { "Select any level of options" },
            "Enable `check_strictly(true)` to allow selecting parent nodes independently in single (radio) and multiple modes.",
            build_any_level(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-filterable",
            if is_zh { "可搜索 (filterable)" } else { "Filterable" },
            "Enable `filterable(true)` to search cascading paths with `PopupSearchBox` in single or multiple mode.",
            build_filterable(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-custom-content",
            if is_zh { "自定义节点内容 (custom-content)" } else { "Custom option content" },
            "Use `.render_label(...)` to display custom node metadata such as child counts.",
            build_custom_content(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-custom-suggestion-item",
            if is_zh { "自定义建议项 (custom-suggestion-item)" } else { "Custom suggestion item" },
            "Use `.render_suggestion_item(...)` to customize filterable search suggestion rows with icons and custom separators.",
            build_custom_suggestion_item(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-custom-tag",
            if is_zh { "自定义标签 (custom-tag)" } else { "Custom tag" },
            "Use `.render_tag(...)` receiving the full tag list to style alternating chips or summarize top-level labels.",
            build_custom_tag(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-dynamic-loading",
            if is_zh { "动态加载 (dynamic-loading)" } else { "Dynamic loading" },
            "Enable `.lazy(true)` with `.lazy_load(|node, level, resolve| ...)` to load options dynamically on open/expand (with `CircularArc` spinner while pending and 0-FPS idle when settled).",
            build_dynamic_loading(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-virtual-scroll",
            if is_zh { "虚拟滚动 (virtual-scroll)" } else { "Virtual scrolling" },
            "Render 20,000 top-level options (80,000 nodes) in `O(visible)` time via `OverlayScrollbar` windowing and virtualized search suggestions.",
            build_virtual_scroll(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-panel",
            if is_zh { "级联面板 (panel)" } else { "Cascader panel" },
            "Standalone `CascaderPanel` renders the multi-column selector inline.",
            build_panel(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-clear-icon",
            if is_zh { "自定义清除图标 (clear-icon)" } else { "Custom clear icon" },
            "Pass `.clear_icon(&icons::CLOSE_BOLD)` to override the default `CircleCloseFilled` glyph.",
            build_clear_icon(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-show-checked-strategy",
            if is_zh { "显示勾选策略 (show-checked-strategy)" } else { "Show checked strategy" },
            "Compare `CascaderCheckedStrategy::Child` vs `CascaderCheckedStrategy::Parent` tag summarization.",
            build_show_checked_strategy(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-check-on-click-node",
            if is_zh { "点击节点选中 (check-on-click-node)" } else { "Check on click node" },
            "Toggle `show_prefix` and click any row to check/select directly with `check_on_click_node(true)`.",
            build_check_on_click_node(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-custom-header-footer",
            if is_zh { "自定义头部与底部 (custom-header-footer)" } else { "Custom header and footer" },
            "Mount custom actions in the dropdown via `.header(...)` and `.footer(...)` slots.",
            build_custom_header_footer(cx),
            cx,
        ))
        .child(demo_card(
            "cas-demo-fit-input-width",
            if is_zh { "匹配输入框宽度 (fit-input-width)" } else { "Fit input width" },
            "Default auto width, `fit_input_width(true)`, and fixed `popper_width(400.0)` during search.",
            build_fit_input_width(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Cascader 属性" } else { "Cascader Attributes" },
            CASCADER_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "CascaderPanel 属性" } else { "CascaderPanel Attributes" },
            CASCADER_PANEL_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "option-disabling" => build_option_disabling(cx),
        "clearable" => build_clearable(cx),
        "last-level" => build_last_level(cx),
        "multiple-selection" => build_multiple_selection(cx),
        "any-level" => build_any_level(cx),
        "filterable" => build_filterable(cx),
        "custom-content" => build_custom_content(cx),
        "custom-suggestion-item" => build_custom_suggestion_item(cx),
        "custom-tag" => build_custom_tag(cx),
        "dynamic-loading" => build_dynamic_loading(cx),
        "virtual-scroll" => build_virtual_scroll(cx),
        "panel" => build_panel(cx),
        "clear-icon" => build_clear_icon(cx),
        "show-checked-strategy" => build_show_checked_strategy(cx),
        "check-on-click-node" => build_check_on_click_node(cx),
        "custom-header-footer" => build_custom_header_footer(cx),
        "fit-input-width" => build_fit_input_width(cx),
        _ => return None,
    })
}

fn make_single_cb(cx: &UiCtx) -> impl Fn(&[String], &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |path: &[String], _| {
        store.update(&scope, DEMO_LOG_KEY, CascaderDemoLog::default, |log| {
            log.change_count += 1;
            log.last_value = if path.is_empty() {
                None
            } else {
                Some(path.join(" / "))
            };
        });
    }
}

fn make_multi_cb(cx: &UiCtx) -> impl Fn(&[Vec<String>], &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |paths: &[Vec<String>], _| {
        store.update(&scope, DEMO_LOG_KEY, CascaderDemoLog::default, |log| {
            log.change_count += 1;
            log.last_value = if paths.is_empty() {
                None
            } else {
                Some(format!("{} selected", paths.len()))
            };
        });
    }
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = element_plus_options(false);
    row()
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Child options expand when clicked (default)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-basic-click")
                        .options(opts.clone())
                        .on_change_any(make_single_cb(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Child options expand when hovered")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-basic-hover")
                        .options(opts)
                        .expand_trigger(CascaderExpandTrigger::Hover)
                        .on_change_any(make_single_cb(cx))
                        .build(cx),
                ),
        )
}

fn build_option_disabling(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-disabled-opt")
        .options(element_plus_options(true))
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_clearable(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-clearable")
        .options(element_plus_options(false))
        .default_value(vec!["guide".into(), "disciplines".into(), "consistency".into()])
        .width(280.0)
        .clearable(true)
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_last_level(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-last-level")
        .options(element_plus_options(false))
        .default_value(vec!["component".into(), "basic".into(), "button".into()])
        .show_all_levels(false)
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_multiple_selection(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = region_options();
    let preset = vec![
        vec!["asia".into(), "china".into(), "beijing".into()],
        vec!["asia".into(), "china".into(), "shanghai".into()],
        vec!["asia".into(), "japan".into(), "tokyo".into()],
        vec!["europe".into(), "france".into(), "paris".into()],
    ];

    let labeled = |title: &str, widget: El| {
        col()
            .gap(6.0)
            .child(text(title).font(theme.font_sm()).color(theme.text_color_secondary))
            .child(widget)
    };

    row()
        .flex_wrap()
        .gap(20.0)
        .child(labeled(
            "Display all tags (default)",
            Cascader::new("doc-cas-multi-all")
                .options(opts.clone())
                .multiple(true)
                .clearable(true)
                .width(260.0)
                .default_values(preset.clone())
                .on_multi_change_any(make_multi_cb(cx))
                .build(cx),
        ))
        .child(labeled(
            "Collapse tags",
            Cascader::new("doc-cas-multi-collapse")
                .options(opts.clone())
                .multiple(true)
                .collapse_tags(true)
                .clearable(true)
                .width(260.0)
                .default_values(preset.clone())
                .on_multi_change_any(make_multi_cb(cx))
                .build(cx),
        ))
        .child(labeled(
            "Collapse tags tooltip",
            Cascader::new("doc-cas-multi-tooltip")
                .options(opts.clone())
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .clearable(true)
                .width(260.0)
                .default_values(preset.clone())
                .on_multi_change_any(make_multi_cb(cx))
                .build(cx),
        ))
        .child(labeled(
            "Max Collapse Tags (3)",
            Cascader::new("doc-cas-multi-max3")
                .options(opts)
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .max_collapse_tags(3)
                .clearable(true)
                .width(300.0)
                .default_values(preset)
                .on_multi_change_any(make_multi_cb(cx))
                .build(cx),
        ))
}

fn build_any_level(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = element_plus_options(false);
    row()
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Select any level (Single)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-any-single")
                        .options(opts.clone())
                        .check_strictly(true)
                        .clearable(true)
                        .on_change_any(make_single_cb(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Select any level (Multiple)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-any-multi")
                        .options(opts)
                        .multiple(true)
                        .check_strictly(true)
                        .clearable(true)
                        .width(280.0)
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
}

fn build_filterable(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = element_plus_options(false);
    row()
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Filterable (Single)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-filter-single")
                        .options(opts.clone())
                        .filterable(true)
                        .placeholder("Try searching: Guide")
                        .on_change_any(make_single_cb(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Filterable (Multiple)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-filter-multi")
                        .options(opts)
                        .multiple(true)
                        .filterable(true)
                        .placeholder("Try searching: Guide")
                        .width(280.0)
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
}

fn build_custom_content(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-custom-content")
        .options(element_plus_options(false))
        .render_label(|node, is_leaf, inner_cx| {
            let t = inner_cx.theme();
            row()
                .gap(4.0)
                .center_y()
                .child(text(node.label.clone()).font(t.font_base()).color(t.text_color_regular))
                .child(if !is_leaf {
                    text(format!("({})", node.children.len()))
                        .font(t.font_extra_small())
                        .color(t.text_color_placeholder)
                } else {
                    text("").font(t.font_extra_small())
                })
        })
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_custom_suggestion_item(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-custom-suggestion")
        .options(element_plus_options(false))
        .filterable(true)
        .placeholder("Try searching: Guide")
        .width(300.0)
        .render_suggestion_item(|item, inner_cx| {
            let t = inner_cx.theme();
            let fg = if item.disabled {
                t.text_color_disabled
            } else if item.checked {
                t.primary.base
            } else {
                t.text_color_regular
            };
            row()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .center_y()
                .child(ElIcon::new(&icons::SEARCH).size(13.0).color(t.primary.base).build(inner_cx))
                .child(
                    text(item.path_labels.join(" > "))
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate()
                        .clip_x()
                        .font(t.font_base())
                        .color(fg),
                )
        })
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_custom_tag(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = region_options();
    let preset = vec![
        vec!["asia".into(), "china".into(), "beijing".into()],
        vec!["asia".into(), "china".into(), "shanghai".into()],
        vec!["europe".into(), "france".into(), "paris".into()],
        vec!["na".into(), "us".into(), "ny".into()],
    ];

    col()
        .gap(14.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Using custom tag slot with alternating colors")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-custom-tag-alt")
                        .options(opts.clone())
                        .multiple(true)
                        .clearable(true)
                        .width(340.0)
                        .default_values(preset.clone())
                        .render_tag(|tags, inner_cx| {
                            let t = inner_cx.theme();
                            let yellow = hex(0xFFDE0A);
                            let yellow_fg = hex(0x303133);
                            row()
                                .flex_wrap()
                                .gap(4.0)
                                .center_y()
                                .children(tags.iter().map(|item| {
                                    if item.index % 2 == 0 {
                                        el().h(24.0)
                                            .px(8.0)
                                            .radius(t.border_radius_base)
                                            .fill(yellow)
                                            .center_y()
                                            .child(
                                                text(item.text.clone())
                                                    .font(t.font_extra_small())
                                                    .color(yellow_fg),
                                            )
                                    } else {
                                        Tag::new(item.text.clone()).build(inner_cx)
                                    }
                                }))
                        })
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Display top-level tags only")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-custom-tag-top")
                        .options(opts)
                        .multiple(true)
                        .clearable(true)
                        .width(340.0)
                        .default_values(preset)
                        .render_tag(|tags, inner_cx| {
                            let mut seen = BTreeSet::new();
                            let mut top_labels = Vec::new();
                            for item in tags {
                                if let Some(top) = item.path_labels.first()
                                    && seen.insert(top.as_str())
                                {
                                    top_labels.push(top.clone());
                                }
                            }
                            row()
                                .flex_wrap()
                                .gap(4.0)
                                .center_y()
                                .children(top_labels.into_iter().map(|lbl| Tag::new(lbl).build(inner_cx)))
                        })
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
}

fn build_dynamic_loading(cx: &UiCtx) -> El {
    let seq_store = cx.store().clone();
    let seq_scope = cx.scope().to_owned();
    Cascader::new("doc-cas-dynamic-loading")
        .lazy(true)
        .clearable(true)
        .width(280.0)
        .placeholder("Expand to dynamically load")
        .lazy_load(move |_node, level, resolve| {
            let count = level + 1;
            let mut nodes = Vec::with_capacity(count);
            seq_store.update_in_place_silent(
                &seq_scope,
                DYNAMIC_LOADING_SEQ_KEY,
                || 0usize,
                |id| {
                    for _ in 0..count {
                        *id += 1;
                        nodes.push(
                            CascaderNode::new(id.to_string(), format!("Option - {id}"))
                                .leaf(level >= 2),
                        );
                    }
                },
            );
            resolve.resolve(nodes);
        })
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn generate_virtual_options(count: usize) -> Rc<[CascaderNode]> {
    (0..count)
        .map(|i| {
            CascaderNode::new(format!("option-{i}"), format!("Option {}", i + 1))
                .child(
                    CascaderNode::new(format!("child-{i}-1"), format!("Child {}-1", i + 1))
                        .child(CascaderNode::new(
                            format!("grandchild-{i}-1-1"),
                            format!("Grandchild {}-1-1", i + 1),
                        ))
                        .child(CascaderNode::new(
                            format!("grandchild-{i}-1-2"),
                            format!("Grandchild {}-1-2", i + 1),
                        )),
                )
                .child(CascaderNode::new(
                    format!("child-{i}-2"),
                    format!("Child {}-2", i + 1),
                ))
        })
        .collect::<Vec<_>>()
        .into()
}

fn build_virtual_scroll(cx: &UiCtx) -> El {
    let opts = cx
        .store()
        .get_or_insert_with(cx.scope(), VIRTUAL_OPTIONS_KEY, || generate_virtual_options(20_000));
    Cascader::new("doc-cas-virtual-scroll")
        .options_rc(opts)
        .filterable(true)
        .virtual_scroll(true)
        .clearable(true)
        .width(280.0)
        .filter_method(|_vp, lp, kw| {
            let k = kw.to_lowercase();
            lp.iter().any(|l| l.to_lowercase().contains(&k))
        })
        .placeholder("Select with large data")
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_panel(cx: &UiCtx) -> El {
    CascaderPanel::new("doc-cas-panel")
        .options(element_plus_options(false))
        .default_value(vec!["guide".into(), "disciplines".into(), "consistency".into()])
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_clear_icon(cx: &UiCtx) -> El {
    Cascader::new("doc-cas-clear-icon")
        .options(vec![
            CascaderNode::new("guide", "Guide").child(CascaderNode::new("disciplines", "Disciplines")),
        ])
        .default_value(vec!["guide".into(), "disciplines".into()])
        .clearable(true)
        .clear_icon(&icons::CLOSE_BOLD)
        .placeholder("Custom clear icon")
        .on_change_any(make_single_cb(cx))
        .build(cx)
}

fn build_show_checked_strategy(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = region_options();
    let preset = vec![
        vec!["asia".into(), "china".into(), "beijing".into()],
        vec!["asia".into(), "china".into(), "shanghai".into()],
        vec!["asia".into(), "china".into(), "hangzhou".into()],
    ];
    row()
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Strategy: Child (default)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-strat-child")
                        .options(opts.clone())
                        .multiple(true)
                        .show_checked_strategy(CascaderCheckedStrategy::Child)
                        .clearable(true)
                        .width(280.0)
                        .default_values(preset.clone())
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("Strategy: Parent (collapsed China)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Cascader::new("doc-cas-strat-parent")
                        .options(opts)
                        .multiple(true)
                        .show_checked_strategy(CascaderCheckedStrategy::Parent)
                        .clearable(true)
                        .width(280.0)
                        .default_values(preset)
                        .on_multi_change_any(make_multi_cb(cx))
                        .build(cx),
                ),
        )
}

fn build_check_on_click_node(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let show_prefix = store
        .get_or_insert_with(&scope, PREFIX_TOGGLE_KEY, ShowPrefixFlag::default)
        .0;
    let st_t = store.clone();
    let sc_t = scope.clone();

    col()
        .gap(12.0)
        .child(
            Button::new(if show_prefix {
                "Prefix: Visible (click to hide)"
            } else {
                "Prefix: Hidden (click to show)"
            })
            .key("doc-cas-toggle-prefix")
            .button_type(ButtonType::Default)
            .plain(true)
            .size(ComponentSize::Small)
            .on_press_any(move |_| {
                st_t.update(&sc_t, PREFIX_TOGGLE_KEY, ShowPrefixFlag::default, |f| {
                    f.0 = !f.0;
                });
            })
            .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(24.0)
                .child(
                    col()
                        .gap(6.0)
                        .child(
                            text("checkStrictly | Single mode")
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Cascader::new("doc-cas-click-node-single")
                                .options(region_options())
                                .check_strictly(true)
                                .check_on_click_node(true)
                                .show_prefix(show_prefix)
                                .clearable(true)
                                .on_change_any(make_single_cb(cx))
                                .build(cx),
                        ),
                )
                .child(
                    col()
                        .gap(6.0)
                        .child(
                            text("Multiple mode (Parent strategy)")
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Cascader::new("doc-cas-click-node-multi")
                                .options(region_options())
                                .multiple(true)
                                .show_checked_strategy(CascaderCheckedStrategy::Parent)
                                .check_on_click_node(true)
                                .show_prefix(show_prefix)
                                .clearable(true)
                                .width(280.0)
                                .on_multi_change_any(make_multi_cb(cx))
                                .build(cx),
                        ),
                ),
        )
}

fn build_custom_header_footer(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let selected: Vec<Vec<String>> = store
        .get(&scope, HEADER_FOOTER_KEY)
        .unwrap_or_else(|| vec![vec!["asia".into(), "china".into(), "beijing".into()]]);

    let all_leaves: Vec<Vec<String>> = vec![
        vec!["asia".into(), "china".into(), "beijing".into()],
        vec!["asia".into(), "china".into(), "shanghai".into()],
        vec!["asia".into(), "china".into(), "hangzhou".into()],
        vec!["asia".into(), "japan".into(), "tokyo".into()],
    ];
    let st_sel = store.clone();
    let sc_sel = scope.clone();
    let st_all = store.clone();
    let sc_all = scope.clone();
    let leaves_for_btn = all_leaves.clone();
    let st_clr = store.clone();
    let sc_clr = scope.clone();

    let hdr = move |inner_cx: &UiCtx| -> El {
        let st_a = st_all.clone();
        let sc_a = sc_all.clone();
        let lv = leaves_for_btn.clone();
        row()
            .justify_between()
            .center_y()
            .child(
                text("Quick actions")
                    .font(inner_cx.theme().font_sm())
                    .color(inner_cx.theme().text_color_secondary),
            )
            .child(
                Button::new("Select all")
                    .key("doc-cas-hdr-all")
                    .button_type(ButtonType::Primary)
                    .link(true)
                    .size(ComponentSize::Small)
                    .on_press_any(move |_| {
                        st_a.set(&sc_a, HEADER_FOOTER_KEY, lv.clone());
                    })
                    .build(inner_cx),
            )
    };

    let ftr = move |inner_cx: &UiCtx| -> El {
        let st_c = st_clr.clone();
        let sc_c = sc_clr.clone();
        row()
            .justify_end()
            .child(
                Button::new("Clear")
                    .key("doc-cas-ftr-clear")
                    .button_type(ButtonType::Primary)
                    .link(true)
                    .size(ComponentSize::Small)
                    .on_press_any(move |_| {
                        st_c.set::<Vec<Vec<String>>>(&sc_c, HEADER_FOOTER_KEY, Vec::new());
                    })
                    .build(inner_cx),
            )
    };

    let on_sync = move |paths: &[Vec<String>], _: &mut rune::Tx| {
        st_sel.set(&sc_sel, HEADER_FOOTER_KEY, paths.to_vec());
    };

    col()
        .gap(6.0)
        .child(
            text("Controlled header & footer slots")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            Cascader::new("doc-cas-hdr-ftr")
                .options(vec![
                    CascaderNode::new("asia", "Asia")
                        .child(
                            CascaderNode::new("china", "China")
                                .child(CascaderNode::new("beijing", "Beijing"))
                                .child(CascaderNode::new("shanghai", "Shanghai"))
                                .child(CascaderNode::new("hangzhou", "Hangzhou")),
                        )
                        .child(
                            CascaderNode::new("japan", "Japan")
                                .child(CascaderNode::new("tokyo", "Tokyo")),
                        ),
                ])
                .multiple(true)
                .clearable(true)
                .width(300.0)
                .values(selected)
                .header(Slot::render(hdr))
                .footer(Slot::render(ftr))
                .on_clear(TxHandler::from_erased({
                    let st_x = store;
                    let sc_x = scope;
                    move |_, _| {
                        st_x.set::<Vec<Vec<String>>>(&sc_x, HEADER_FOOTER_KEY, Vec::new());
                    }
                }))
                .on_multi_change_any(on_sync)
                .build(cx),
        )
}

fn build_fit_input_width(cx: &UiCtx) -> El {
    let opts = element_plus_options(false);
    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Cascader::new("doc-cas-fit-default")
                .options(opts.clone())
                .filterable(true)
                .placeholder("Default expanding panel")
                .build(cx),
        )
        .child(
            Cascader::new("doc-cas-fit-match")
                .options(opts.clone())
                .filterable(true)
                .fit_input_width(true)
                .width(220.0)
                .placeholder("Fit input width")
                .build(cx),
        )
        .child(
            Cascader::new("doc-cas-fit-fixed")
                .options(opts)
                .filterable(true)
                .popper_width(400.0)
                .placeholder("Fixed width (400px)")
                .build(cx),
        )
}

fn element_plus_options(disable_guide: bool) -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("guide", "Guide")
            .disabled(disable_guide)
            .child(
                CascaderNode::new("disciplines", "Disciplines")
                    .child(CascaderNode::new("consistency", "Consistency"))
                    .child(CascaderNode::new("feedback", "Feedback"))
                    .child(CascaderNode::new("efficiency", "Efficiency"))
                    .child(CascaderNode::new("controllability", "Controllability")),
            )
            .child(
                CascaderNode::new("navigation", "Navigation")
                    .child(CascaderNode::new("side nav", "Side Navigation"))
                    .child(CascaderNode::new("top nav", "Top Navigation")),
            ),
        CascaderNode::new("component", "Component")
            .child(
                CascaderNode::new("basic", "Basic")
                    .child(CascaderNode::new("layout", "Layout"))
                    .child(CascaderNode::new("color", "Color"))
                    .child(CascaderNode::new("typography", "Typography"))
                    .child(CascaderNode::new("icon", "Icon"))
                    .child(CascaderNode::new("button", "Button")),
            )
            .child(
                CascaderNode::new("form", "Form")
                    .child(CascaderNode::new("radio", "Radio"))
                    .child(CascaderNode::new("checkbox", "Checkbox"))
                    .child(CascaderNode::new("input", "Input"))
                    .child(CascaderNode::new("select", "Select"))
                    .child(CascaderNode::new("cascader", "Cascader"))
                    .child(CascaderNode::new("switch", "Switch"))
                    .child(CascaderNode::new("slider", "Slider")),
            )
            .child(
                CascaderNode::new("data", "Data")
                    .child(CascaderNode::new("table", "Table"))
                    .child(CascaderNode::new("tag", "Tag"))
                    .child(CascaderNode::new("progress", "Progress"))
                    .child(CascaderNode::new("tree", "Tree")),
            )
            .child(
                CascaderNode::new("navigation", "Navigation")
                    .child(CascaderNode::new("menu", "Menu"))
                    .child(CascaderNode::new("tabs", "Tabs"))
                    .child(CascaderNode::new("breadcrumb", "Breadcrumb"))
                    .child(CascaderNode::new("dropdown", "Dropdown"))
                    .child(CascaderNode::new("steps", "Steps")),
            ),
        CascaderNode::new("resource", "Resource")
            .child(CascaderNode::new("axure", "Axure Components"))
            .child(CascaderNode::new("sketch", "Sketch Templates"))
            .child(CascaderNode::new("docs", "Design Documentation")),
    ]
}

fn region_options() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("asia", "Asia")
            .child(
                CascaderNode::new("china", "China")
                    .child(CascaderNode::new("beijing", "Beijing"))
                    .child(CascaderNode::new("shanghai", "Shanghai"))
                    .child(CascaderNode::new("hangzhou", "Hangzhou")),
            )
            .child(
                CascaderNode::new("japan", "Japan")
                    .child(CascaderNode::new("tokyo", "Tokyo"))
                    .child(CascaderNode::new("osaka", "Osaka"))
                    .child(CascaderNode::new("kyoto", "Kyoto")),
            )
            .child(
                CascaderNode::new("korea", "Korea")
                    .child(CascaderNode::new("seoul", "Seoul"))
                    .child(CascaderNode::new("busan", "Busan"))
                    .child(CascaderNode::new("taegu", "Taegu")),
            ),
        CascaderNode::new("europe", "Europe")
            .child(
                CascaderNode::new("france", "France")
                    .child(CascaderNode::new("paris", "Paris"))
                    .child(CascaderNode::new("marseille", "Marseille"))
                    .child(CascaderNode::new("lyon", "Lyon")),
            )
            .child(
                CascaderNode::new("uk", "UK")
                    .child(CascaderNode::new("london", "London"))
                    .child(CascaderNode::new("birmingham", "Birmingham"))
                    .child(CascaderNode::new("manchester", "Manchester")),
            ),
        CascaderNode::new("na", "North America")
            .child(
                CascaderNode::new("us", "US")
                    .child(CascaderNode::new("ny", "New York"))
                    .child(CascaderNode::new("la", "Los Angeles"))
                    .child(CascaderNode::new("dc", "Washington")),
            )
            .child(
                CascaderNode::new("canada", "Canada")
                    .child(CascaderNode::new("toronto", "Toronto"))
                    .child(CascaderNode::new("montreal", "Montreal"))
                    .child(CascaderNode::new("ottawa", "Ottawa")),
            ),
    ]
}

const CASCADER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "options", desc: "Hierarchical `Vec<CascaderNode>` tree data", ty: "Vec<CascaderNode>", default: "[]" },
    ApiRow { name: "value / default_value", desc: "Controlled or uncontrolled single selected value path", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "values / default_values", desc: "Controlled or uncontrolled multi-selected value paths", ty: "Vec<Vec<String>>", default: "[]" },
    ApiRow { name: "expand_trigger", desc: "Trigger mode for expanding child columns", ty: "CascaderExpandTrigger", default: "Click" },
    ApiRow { name: "multiple", desc: "Enable multi-selection with tri-state checkboxes and tags", ty: "bool", default: "false" },
    ApiRow { name: "check_strictly", desc: "Allow selecting any level without parent-child linkage", ty: "bool", default: "false" },
    ApiRow { name: "show_checked_strategy", desc: "Tag reporting strategy (`Child` or `Parent`)", ty: "CascaderCheckedStrategy", default: "Child" },
    ApiRow { name: "show_all_levels", desc: "Display full path labels or only the leaf label", ty: "bool", default: "true" },
    ApiRow { name: "separator", desc: "Separator between level labels", ty: "String", default: "\" / \"" },
    ApiRow { name: "collapse_tags", desc: "Collapse multiple selected tags into a `+N ...` pill", ty: "bool", default: "false" },
    ApiRow { name: "max_collapse_tags", desc: "Maximum visible tags when `collapse_tags` is enabled", ty: "usize", default: "1" },
    ApiRow { name: "collapse_tags_tooltip", desc: "Show tooltip with collapsed tag labels on hover", ty: "bool", default: "false" },
    ApiRow { name: "clearable", desc: "Allow clearing selection via `FieldClearButton`", ty: "bool", default: "false" },
    ApiRow { name: "clear_icon", desc: "Custom icon overriding `CircleCloseFilled`", ty: "IconSource", default: "CIRCLE_CLOSE_FILLED" },
    ApiRow { name: "filterable", desc: "Enable path search via `PopupSearchBox`", ty: "bool", default: "false" },
    ApiRow { name: "fit_input_width", desc: "Match suggestion popup width to trigger width", ty: "bool", default: "false" },
    ApiRow { name: "popper_width", desc: "Explicit fixed popup width in logical points", ty: "Option<f32>", default: "None" },
    ApiRow { name: "size", desc: "Trigger height (`Large`, `Default`, `Small`)", ty: "ComponentSize", default: "theme.component_size" },
    ApiRow { name: "disabled", desc: "Disable interaction and apply disabled chrome", ty: "bool", default: "false" },
    ApiRow { name: "placeholder", desc: "Placeholder copy (lazily resolved from `cx.locale().cascader`)", ty: "Option<String>", default: "None" },
    ApiRow { name: "show_prefix", desc: "Display checkbox/radio/check prefix indicator", ty: "bool", default: "true" },
    ApiRow { name: "check_on_click_node", desc: "Select/toggle node when clicking its row body", ty: "bool", default: "false" },
    ApiRow { name: "header / footer", desc: "Custom dropdown header and footer slots", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "render_label", desc: "Custom node label renderer `(node, is_leaf, cx) -> El`", ty: "CascaderLabelFn", default: "None" },
    ApiRow { name: "render_suggestion_item", desc: "Custom filter suggestion row renderer `(item, cx) -> El`", ty: "CascaderSuggestionItemFn", default: "None" },
    ApiRow { name: "render_tag", desc: "Custom multi-select tag strip renderer `(tags, cx) -> El`", ty: "CascaderTagFn", default: "None" },
    ApiRow { name: "lazy / lazy_load", desc: "Dynamic child loading on expand with pending `CircularArc` spinner", ty: "bool / CascaderLazyLoadFn", default: "false / None" },
    ApiRow { name: "virtual_scroll", desc: "Enable `O(visible)` windowed rendering via `OverlayScrollbar`", ty: "bool", default: "false" },
    ApiRow { name: "item_height / overscan", desc: "Uniform row height and overscan rows for `virtual_scroll`", ty: "f32 / usize", default: "34.0 / 4" },
];

const CASCADER_PANEL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "options / options_rc", desc: "Hierarchical `CascaderNode` tree data (owned or shared `Rc<[T]>`)", ty: "Vec / Rc<[CascaderNode]>", default: "[]" },
    ApiRow { name: "expand_trigger", desc: "Trigger mode for expanding child columns", ty: "CascaderExpandTrigger", default: "Click" },
    ApiRow { name: "multiple", desc: "Enable multi-selection checkboxes", ty: "bool", default: "false" },
    ApiRow { name: "check_strictly", desc: "Decouple parent and child check states", ty: "bool", default: "false" },
    ApiRow { name: "lazy / lazy_load", desc: "Dynamic child loading on expand with pending spinner", ty: "bool / CascaderLazyLoadFn", default: "false / None" },
    ApiRow { name: "virtual_scroll", desc: "Enable `O(visible)` windowed columns via `OverlayScrollbar`", ty: "bool", default: "false" },
    ApiRow { name: "border", desc: "Render outer 1px panel border", ty: "bool", default: "true" },
    ApiRow { name: "menu_height", desc: "Fixed height of each scrolling column", ty: "f32", default: "204.0" },
    ApiRow { name: "column_min_width", desc: "Minimum width of each column", ty: "f32", default: "180.0" },
];
