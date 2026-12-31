//! Interactive Element Plus `2.14.10` `Divider` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/divider/{basic-usage,custom-content,line-dashed,vertical-divider}.vue`.

use element_plus_rune::icons;
use element_plus_rune::others::divider::{
    Divider, DividerBorderStyle, DividerContentPosition, DividerDirection,
};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "区隔内容的分割线，完整对齐 Element Plus 2.14.10 的水平/垂直方向、自定义内容位置与虚线/点线/双线样式。"
    } else {
        "The dividing line that separates content, matching Element Plus 2.14.10 horizontal/vertical directions, custom content positions, and solid/dashed/dotted/double line styles."
    };

    col()
        .key("ep-doc-divider")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "divider-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Divide the text of different paragraphs with a solid horizontal rule.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "divider-demo-custom-content",
            if is_zh { "设置文案 (custom-content)" } else { "Custom content" },
            "Place text or official icon slots at left, center, or right along the divider line.",
            build_custom_content(cx),
            cx,
        ))
        .child(demo_card(
            "divider-demo-line-dashed",
            if is_zh { "虚线样式 (line-dashed)" } else { "Dashed, dotted & double lines" },
            "Configure `border_style` using `Dashed`, `Dotted`, and `Double` line variants.",
            build_line_dashed(cx),
            cx,
        ))
        .child(demo_card(
            "divider-demo-vertical-divider",
            if is_zh { "垂直分割线 (vertical-divider)" } else { "Vertical divider" },
            "Separate inline elements vertically with solid or dashed strokes.",
            build_vertical_divider(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Divider 属性" } else { "Divider Attributes" },
            DIVIDER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "custom-content" => build_custom_content(cx),
        "line-dashed" => build_line_dashed(cx),
        "vertical-divider" => build_vertical_divider(cx),
        _ => return None,
    })
}

fn paragraph(content: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    text(content.to_owned())
        .w_full()
        .min_w(0.0)
        .font(theme.font_base())
        .color(theme.text_color_regular)
        .wrap()
        .selectable(true)
        .selection_color(sel_tint)
}

fn inline_span(content: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    text(content.to_owned())
        .font(theme.font_base())
        .color(theme.text_color_regular)
        .selectable(true)
        .selection_color(sel_tint)
}

fn build_basic_usage(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .child(paragraph(
            "I sit at my window this morning where the world like a passer-by stops for a moment, nods to me and goes.",
            cx,
        ))
        .child(
            Divider::new()
                .direction(DividerDirection::Horizontal)
                .border_style(DividerBorderStyle::Solid)
                .build(cx),
        )
        .child(paragraph(
            "There little thoughts are the rustle of leaves; they have their whisper of joy in my mind.",
            cx,
        ))
}

fn build_custom_content(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .child(paragraph(
            "What you are you do not see, what you see is your shadow.",
            cx,
        ))
        .child(
            Divider::new()
                .content_position(DividerContentPosition::Left)
                .content("Rabindranath Tagore")
                .build(cx),
        )
        .child(paragraph(
            "My wishes are fools, they shout across thy song, my Master. Let me but listen.",
            cx,
        ))
        .child(
            Divider::new()
                .content_position(DividerContentPosition::Center)
                .content(
                    ElIcon::new(&icons::STAR_FILLED)
                        .size(14.0)
                        .color(theme.text_color_primary)
                        .build(cx),
                )
                .build(cx),
        )
        .child(paragraph(
            "I cannot choose the best. The best chooses me.",
            cx,
        ))
        .child(
            Divider::new()
                .content_position(DividerContentPosition::Right)
                .content("Rabindranath Tagore")
                .build(cx),
        )
}

fn build_line_dashed(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .selection_group(true)
        .child(paragraph("What language is thine, O sea?", cx))
        .child(
            Divider::new()
                .border_style(DividerBorderStyle::Dashed)
                .build(cx),
        )
        .child(paragraph("The language of eternal question.", cx))
        .child(
            Divider::new()
                .border_style(DividerBorderStyle::Dotted)
                .build(cx),
        )
        .child(paragraph("What language is thy answer, O sky?", cx))
        .child(
            Divider::new()
                .border_style(DividerBorderStyle::Double)
                .build(cx),
        )
        .child(paragraph("The language of eternal silence.", cx))
}

fn build_vertical_divider(cx: &UiCtx) -> El {
    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .center_y()
        .selection_group(true)
        .child(inline_span("Rain", cx))
        .child(Divider::new().direction(DividerDirection::Vertical).build(cx))
        .child(inline_span("Home", cx))
        .child(
            Divider::new()
                .direction(DividerDirection::Vertical)
                .border_style(DividerBorderStyle::Dashed)
                .build(cx),
        )
        .child(inline_span("Grass", cx))
}

const DIVIDER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "direction", desc: "Set divider's direction", ty: "DividerDirection", default: "Horizontal" },
    ApiRow { name: "border_style", desc: "Set the style of divider line", ty: "DividerBorderStyle", default: "Solid" },
    ApiRow { name: "content_position", desc: "Position of customized content on the horizontal divider line", ty: "DividerContentPosition", default: "Center" },
    ApiRow { name: "content", desc: "Customized text or element slot on the horizontal divider line", ty: "Slot", default: "None" },
    ApiRow { name: "color", desc: "Override divider stroke color", ty: "Color", default: "border_color" },
    ApiRow { name: "margin", desc: "Override outer margin in px (vertical for horizontal, horizontal for vertical)", ty: "f32", default: "24 / 8" },
];
