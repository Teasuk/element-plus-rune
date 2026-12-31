//! Interactive Element Plus `2.14.10` `Transfer` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/transfer/{basic,filterable,customizable,empty-content,prop-alias,virtual-scroll}.vue`
//! plus an interactive `target-order` comparison (`Original`, `Push`, `Unshift`).

use element_plus_rune::basic::Button;
use element_plus_rune::form::{Transfer, TransferFormat, TransferItem, TransferTargetOrder};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "双栏穿梭选择框，完整对齐 Element Plus 2.14.10 的数据筛选、自定义渲染、自定义空状态、属性别名、目标列表排序策略与虚拟滚动。"
    } else {
        "Dual-panel transfer selector matching Element Plus 2.14.10 filtering, custom rendering, empty/footer slots, prop mapping, targetOrder strategies, and virtual scrolling."
    };

    col()
        .key("ep-doc-transfer")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "transfer-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "15 options with every 4th item disabled. Check items and use the primary arrow buttons to move between lists.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-filterable",
            if is_zh { "可搜索 (filterable)" } else { "Filterable" },
            "Custom filter_method matching state abbreviations (CA, IL, MD, TX, FL, CO, CT) stored on item metadata.",
            build_filterable(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-customizable",
            if is_zh { "可自定义 (customizable)" } else { "Customizable" },
            "Custom titles, button_texts, format ({total} / {checked}/{total}), default checked keys, render_content, and panel footer slots.",
            build_customizable(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-empty-content",
            if is_zh { "自定义空内容 (empty-content)" } else { "Empty content" },
            "Custom left_empty and right_empty slots rendered when a panel has no data.",
            build_empty_content(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-prop-alias",
            if is_zh { "数据项属性别名 (prop-alias)" } else { "Prop alias" },
            "Domain records using (value, desc, disabled) mapped cleanly into TransferItem.",
            build_prop_alias(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-target-order",
            if is_zh { "目标列表排序策略 (target-order)" } else { "Target order" },
            "Compare TransferTargetOrder::Original, Push, and Unshift when moving items into the target panel.",
            build_target_order(cx),
            cx,
        ))
        .child(demo_card(
            "transfer-demo-virtual-scroll",
            if is_zh { "虚拟滚动 (virtual-scroll)" } else { "Virtual scroll" },
            "2,000 items rendered through a windowed viewport with OverlayScrollbar and 0-FPS idle.",
            build_virtual_scroll(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Transfer 属性" } else { "Transfer Attributes" },
            TRANSFER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "filterable" => build_filterable(cx),
        "customizable" => build_customizable(cx),
        "empty-content" => build_empty_content(cx),
        "prop-alias" => build_prop_alias(cx),
        "target-order" => build_target_order(cx),
        "virtual-scroll" => build_virtual_scroll(cx),
        _ => return None,
    })
}

fn generate_options(count: usize) -> Vec<TransferItem> {
    (1..=count)
        .map(|i| TransferItem::new(i.to_string(), format!("Option {i}")).disabled(i % 4 == 0))
        .collect()
}

fn build_basic(cx: &UiCtx) -> El {
    Transfer::new("doc-tr-basic", generate_options(15)).build(cx)
}

fn build_filterable(cx: &UiCtx) -> El {
    let states = [
        ("California", "CA"),
        ("Illinois", "IL"),
        ("Maryland", "MD"),
        ("Texas", "TX"),
        ("Florida", "FL"),
        ("Colorado", "CO"),
        ("Connecticut", "CT"),
    ];
    let data = states
        .into_iter()
        .enumerate()
        .map(|(i, (city, abbr))| TransferItem::new(i.to_string(), city).meta(abbr))
        .collect();

    Transfer::new("doc-tr-filterable", data)
        .filterable(true)
        .filter_placeholder("State Abbreviations")
        .filter_method(|query, item| {
            query.is_empty()
                || item
                    .meta
                    .as_deref()
                    .is_some_and(|m| m.to_lowercase().contains(&query.to_lowercase()))
        })
        .build(cx)
}

fn build_customizable(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let data = generate_options(15);

    let first = Transfer::new("doc-tr-custom-render", data.clone())
        .filterable(true)
        .default_value(["1"])
        .left_default_checked(["2", "3"])
        .right_default_checked(["1"])
        .titles("Source", "Target")
        .button_texts("To left", "To right")
        .format(TransferFormat::new("${total}", "${checked}/${total}"))
        .render_content(|item, inner_cx| {
            text(item.label.clone())
                .font(inner_cx.theme().font_base())
                .color(if item.disabled {
                    inner_cx.theme().disabled_text_color
                } else {
                    inner_cx.theme().text_color_regular
                })
                .truncate()
        })
        .left_footer(Slot::render(|inner_cx| {
            row().pl(15.0).child(
                Button::new("Operation")
                    .key("doc-tr-custom-1-lbtn")
                    .size(ComponentSize::Small)
                    .build(inner_cx)
                    .px(5.0),
            )
        }))
        .right_footer(Slot::render(|inner_cx| {
            row().pl(15.0).child(
                Button::new("Operation")
                    .key("doc-tr-custom-1-rbtn")
                    .size(ComponentSize::Small)
                    .build(inner_cx)
                    .px(5.0),
            )
        }))
        .build(cx);

    let second = Transfer::new("doc-tr-custom-slot", data)
        .filterable(true)
        .default_value(["1"])
        .left_default_checked(["2", "3"])
        .right_default_checked(["1"])
        .titles("Source", "Target")
        .button_texts("To left", "To right")
        .format(TransferFormat::new("${total}", "${checked}/${total}"))
        .render_content(|item, inner_cx| {
            text(format!("{} - {}", item.key, item.label))
                .font(inner_cx.theme().font_base())
                .color(if item.disabled {
                    inner_cx.theme().disabled_text_color
                } else {
                    inner_cx.theme().text_color_regular
                })
                .truncate()
        })
        .left_footer(Slot::render(|inner_cx| {
            row().pl(15.0).child(
                Button::new("Operation")
                    .key("doc-tr-custom-2-lbtn")
                    .size(ComponentSize::Small)
                    .build(inner_cx)
                    .px(5.0),
            )
        }))
        .right_footer(Slot::render(|inner_cx| {
            row().pl(15.0).child(
                Button::new("Operation")
                    .key("doc-tr-custom-2-rbtn")
                    .size(ComponentSize::Small)
                    .build(inner_cx)
                    .px(5.0),
            )
        }))
        .build(cx);

    col()
        .w_full()
        .items_center()
        .child(
            col()
                .w_full()
                .items_center()
                .pb(20.0)
                .child(
                    text("Customize data items using render-content")
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                ),
        )
        .child(first)
        .child(
            col()
                .w_full()
                .items_center()
                .pt(50.0)
                .pb(20.0)
                .child(
                    text("Customize data items using scoped slot")
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                ),
        )
        .child(second)
}

fn empty_placeholder(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .pt(32.0)
        .gap(8.0)
        .items_center()
        .child(
            ElIcon::new(&icons::DOCUMENT)
                .size(44.0)
                .color(theme.border_color)
                .build(cx),
        )
        .child(
            text(cx.locale().transfer.no_data.clone())
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
}

fn build_empty_content(cx: &UiCtx) -> El {
    Transfer::new("doc-tr-empty", generate_options(15))
        .left_empty(Slot::render(empty_placeholder))
        .right_empty(Slot::render(empty_placeholder))
        .build(cx)
}

fn build_prop_alias(cx: &UiCtx) -> El {
    struct DomainOption {
        value: usize,
        desc: String,
        disabled: bool,
    }

    let domain: Vec<DomainOption> = (1..=15)
        .map(|i| DomainOption {
            value: i,
            desc: format!("Option {i}"),
            disabled: i % 4 == 0,
        })
        .collect();
    let mapped = domain
        .into_iter()
        .map(|o| TransferItem::new(o.value.to_string(), o.desc).disabled(o.disabled))
        .collect();

    Transfer::new("doc-tr-prop-alias", mapped).build(cx)
}

fn build_target_order(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let data = generate_options(6);
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Original")
                        .font(theme.font_strong())
                        .color(theme.text_color_regular),
                )
                .child(
                    Transfer::new("doc-tr-order-orig", data.clone())
                        .default_value(["3"])
                        .left_default_checked(["1", "5"])
                        .target_order(TransferTargetOrder::Original)
                        .panel_width(150.0)
                        .panel_body_height(200.0)
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Push")
                        .font(theme.font_strong())
                        .color(theme.text_color_regular),
                )
                .child(
                    Transfer::new("doc-tr-order-push", data.clone())
                        .default_value(["3"])
                        .left_default_checked(["1", "5"])
                        .target_order(TransferTargetOrder::Push)
                        .panel_width(150.0)
                        .panel_body_height(200.0)
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Unshift")
                        .font(theme.font_strong())
                        .color(theme.text_color_regular),
                )
                .child(
                    Transfer::new("doc-tr-order-unshift", data)
                        .default_value(["3"])
                        .left_default_checked(["1", "5"])
                        .target_order(TransferTargetOrder::Unshift)
                        .panel_width(150.0)
                        .panel_body_height(200.0)
                        .build(cx),
                ),
        )
}

fn build_virtual_scroll(cx: &UiCtx) -> El {
    Transfer::new("doc-tr-virtual", generate_options(2000))
        .virtual_scroll(true)
        .item_size(30.0)
        .build(cx)
}

const TRANSFER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "data", desc: "Data source items", ty: "Vec<TransferItem>", default: "[]" },
    ApiRow { name: "value", desc: "Controlled target item keys", ty: "Vec<String>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial uncontrolled target keys", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "titles", desc: "Custom panel titles (lazy locale fallback)", ty: "Option<(String, String)>", default: "cx.locale()" },
    ApiRow { name: "button_texts", desc: "Custom transfer button labels", ty: "Option<(String, String)>", default: "None" },
    ApiRow { name: "filterable", desc: "Enable panel search inputs", ty: "bool", default: "false" },
    ApiRow { name: "filter_placeholder", desc: "Filter input placeholder", ty: "Option<String>", default: "cx.locale()" },
    ApiRow { name: "filter_method", desc: "Custom filter predicate (query, item)", ty: "Fn(&str, &TransferItem) -> bool", default: "substring" },
    ApiRow { name: "left_default_checked", desc: "Initially checked keys in left panel", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "right_default_checked", desc: "Initially checked keys in right panel", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "format", desc: "Header count format ({total}, {checked})", ty: "TransferFormat", default: "checked/total" },
    ApiRow { name: "no_data", desc: "Empty list copy override", ty: "Option<String>", default: "cx.locale()" },
    ApiRow { name: "no_match", desc: "No filter match copy override", ty: "Option<String>", default: "cx.locale()" },
    ApiRow { name: "target_order", desc: "Target panel insertion order strategy", ty: "TransferTargetOrder", default: "Original" },
    ApiRow { name: "virtual_scroll", desc: "Window rows for large lists", ty: "bool", default: "false" },
    ApiRow { name: "item_size", desc: "Item row height in logical points", ty: "f32", default: "30.0" },
    ApiRow { name: "render_content", desc: "Custom row label renderer", ty: "Fn(&TransferItem, &UiCtx) -> El", default: "None" },
    ApiRow { name: "left_empty / right_empty", desc: "Custom empty-state slots", ty: "Slot", default: "None" },
    ApiRow { name: "left_footer / right_footer", desc: "Custom panel footer slots", ty: "Slot", default: "None" },
    ApiRow { name: "on_change", desc: "Fired when items transfer between panels", ty: "(val, dir, moved)", default: "None" },
];
