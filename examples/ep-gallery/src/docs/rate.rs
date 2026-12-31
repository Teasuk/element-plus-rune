//! Interactive Element Plus `2.14.10` `Rate` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/rate/{basic-usage,sizes,allow-half,text,clearable,more-icons,readonly}.vue`.

use element_plus_rune::form::rate::Rate;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "评分组件，完整对齐 Element Plus 2.14.10 的分段配色、尺寸、半选、辅助文字、可清空、自定义图标与只读分数展示。"
    } else {
        "Used for rating, matching Element Plus 2.14.10 multi-level colors, sizes, half-star selection, helper texts, clearable reset, custom icons, and read-only fractional scores."
    };

    col()
        .key("ep-doc-rate")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "rate-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Default uniform active color `#F7BA2A` alongside threshold-based 3-level coloring (`#99A9BF`, `#F7BA2A`, `#FF9900`).",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-sizes",
            if is_zh { "尺寸 (sizes)" } else { "Sizes" },
            "Official Element Plus component heights: Large (40px), Default (32px), and Small (24px with 14px icons).",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-allow-half",
            if is_zh { "允许半选 (allow-half)" } else { "Allow half selection" },
            "Hover or click the left or right half of any star to select `0.5`-step ratings.",
            build_allow_half(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-text",
            if is_zh { "辅助文字 (text)" } else { "With text" },
            "Display custom descriptive labels corresponding to the hovered or selected rating level.",
            build_text(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-clearable",
            if is_zh { "可清空 (clearable)" } else { "Clearable" },
            "Starts at 3 stars; clicking the currently selected value resets the rating back to 0.",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-more-icons",
            if is_zh { "更多图标 (more-icons)" } else { "More icons" },
            "Substitute official Element Plus chat icons (`ChatRound`, `ChatLineRound`, `ChatDotRound`) with per-level colors.",
            build_more_icons(cx),
            cx,
        ))
        .child(demo_card(
            "rate-demo-readonly",
            if is_zh { "只读 (readonly)" } else { "Read-only" },
            "Disabled read-only rating rendering an exact fractional star (`3.7`) with a custom formatted score.",
            build_readonly(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Rate 属性" } else { "Rate Attributes" },
            RATE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "sizes" => build_sizes(cx),
        "allow-half" => build_allow_half(cx),
        "text" => build_text(cx),
        "clearable" => build_clearable(cx),
        "more-icons" => build_more_icons(cx),
        "readonly" => build_readonly(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .grow(1.0)
                .min_w(180.0)
                .center()
                .gap(12.0)
                .py(12.0)
                .child(
                    text("Default")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(Rate::new().key("rate-doc-basic-default").build(cx)),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(180.0)
                .center()
                .gap(12.0)
                .py(12.0)
                .child(
                    text("Color for different levels")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    Rate::new()
                        .key("rate-doc-basic-colors")
                        .colors([hex(0x99A9BF), hex(0xF7BA2A), hex(0xFF9900)])
                        .build(cx),
                ),
        )
}

fn build_sizes(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .child(
            Rate::new()
                .key("rate-doc-size-large")
                .size(ComponentSize::Large)
                .build(cx),
        )
        .child(
            Rate::new()
                .key("rate-doc-size-default")
                .size(ComponentSize::Default)
                .build(cx),
        )
        .child(
            Rate::new()
                .key("rate-doc-size-small")
                .size(ComponentSize::Small)
                .build(cx),
        )
}

fn build_allow_half(cx: &UiCtx) -> El {
    Rate::new()
        .key("rate-doc-allow-half")
        .allow_half(true)
        .build(cx)
}

fn build_text(cx: &UiCtx) -> El {
    Rate::new()
        .key("rate-doc-text")
        .texts(["oops", "disappointed", "normal", "good", "great"])
        .show_text(true)
        .build(cx)
}

fn build_clearable(cx: &UiCtx) -> El {
    Rate::new()
        .key("rate-doc-clearable")
        .default_value(3.0)
        .clearable(true)
        .build(cx)
}

fn build_more_icons(cx: &UiCtx) -> El {
    Rate::new()
        .key("rate-doc-more-icons")
        .icons([
            &icons::catalog::CHAT_ROUND,
            &icons::catalog::CHAT_LINE_ROUND,
            &icons::catalog::CHAT_DOT_ROUND,
        ])
        .void_icon(&icons::catalog::CHAT_ROUND)
        .colors([hex(0x409EFF), hex(0x67C23A), hex(0xFF9900)])
        .build(cx)
}

fn build_readonly(cx: &UiCtx) -> El {
    Rate::new()
        .key("rate-doc-readonly")
        .value(3.7)
        .disabled(true)
        .show_score(true)
        .text_color(hex(0xFF9900))
        .score_template("{value} points")
        .build(cx)
}

const RATE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value / model_value", desc: "Controlled binding value", ty: "f32", default: "0" },
    ApiRow { name: "default_value", desc: "Initial value in uncontrolled mode", ty: "f32", default: "0" },
    ApiRow { name: "max", desc: "Maximum rating score", ty: "u32", default: "5" },
    ApiRow { name: "allow_half", desc: "Whether picking half stars is allowed", ty: "bool", default: "false" },
    ApiRow { name: "low_threshold", desc: "Threshold between low and medium levels (inclusive)", ty: "f32", default: "2.0" },
    ApiRow { name: "high_threshold", desc: "Threshold between medium and high levels (exclusive for medium)", ty: "f32", default: "4.0" },
    ApiRow { name: "colors", desc: "3-element level colors array", ty: "[Color; 3]", default: "#F7BA2A" },
    ApiRow { name: "void_color", desc: "Color of unselected icons", ty: "Color", default: "border_color_darker" },
    ApiRow { name: "disabled_void_color", desc: "Color of unselected read-only icons", ty: "Color", default: "fill_color" },
    ApiRow { name: "icons", desc: "3-element level icons array", ty: "[IconSource; 3]", default: "STAR_FILLED" },
    ApiRow { name: "void_icon", desc: "Icon for unselected stars", ty: "IconSource", default: "STAR" },
    ApiRow { name: "disabled_void_icon", desc: "Icon for unselected read-only stars", ty: "IconSource", default: "STAR_FILLED" },
    ApiRow { name: "disabled", desc: "Whether Rate is read-only (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "show_text", desc: "Display descriptive text next to stars", ty: "bool", default: "false" },
    ApiRow { name: "show_score", desc: "Display current score (overrides show_text)", ty: "bool", default: "false" },
    ApiRow { name: "texts", desc: "Custom level description texts", ty: "Vec<String>", default: "locale defaults" },
    ApiRow { name: "text_color", desc: "Color of descriptive text or score", ty: "Color", default: "text_color_primary" },
    ApiRow { name: "score_template", desc: "Score template string supporting {value}", ty: "String", default: "\"{value}\"" },
    ApiRow { name: "size", desc: "Size of Rate (inherits FormScope)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "clearable", desc: "Whether clicking the selected value resets to 0", ty: "bool", default: "false" },
    ApiRow { name: "aria_label", desc: "Accessible slider label", ty: "String", default: "\"rating\"" },
    ApiRow { name: "on_change", desc: "Callback fired when committed value changes", ty: "Fn(&mut S, f32)", default: "None" },
];
