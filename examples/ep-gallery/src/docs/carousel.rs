//! Interactive Element Plus `2.14.10` `Carousel` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/carousel/`:
//! `basic`, `arrows`, `indicator`, `card`, `vertical`, `motion-blur`, and `auto-height`.

use element_plus_rune::data::carousel::{
    Carousel, CarouselArrow, CarouselDirection, CarouselIndicatorPosition, CarouselItem,
    CarouselTrigger, CarouselType,
};
use element_plus_rune::prelude::*;
use rune::{El, col, el, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

fn slide_box(label: impl Into<String>, idx: usize, height: f32, cx: &UiCtx) -> CarouselItem {
    let theme = cx.theme();
    let bg = if idx % 2 == 1 {
        hex(0x99A9BF)
    } else {
        hex(0xD3DCE6)
    };
    let fg = hex(0x475669).alpha(0.75);
    let content = el()
        .w_full()
        .h(height)
        .fill(bg)
        .center()
        .child(text(label.into()).font(theme.heading(2)).color(fg));
    CarouselItem::new(content).height(height)
}

fn numbered_slides(count: usize, height: f32, cx: &UiCtx) -> Vec<CarouselItem> {
    (0..count)
        .map(|i| slide_box((i + 1).to_string(), i, height, cx))
        .collect()
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "在有限空间内，循环播放同一类型的图片、文字等内容，对齐 Element Plus 2.14.10 的指示器触发、切换箭头、卡片化、垂直方向、动态模糊与自适应高度。"
    } else {
        "Loop a series of images or texts in a limited space, matching Element Plus 2.14.10 hover/click indicators, arrows, card mode, vertical layout, motion blur, and auto height."
    };

    col()
        .key("ep-doc-carousel")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "carousel-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Switch when indicator is hovered (default) or clicked (`trigger=\"click\"`).",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-arrows",
            if is_zh { "切换箭头 (arrows)" } else { "Arrows" },
            "Keep left/right navigation arrows always visible (`arrow=\"always\"`).",
            build_arrows(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-indicator",
            if is_zh { "指示器 (indicator)" } else { "Indicator" },
            "Place indicators outside the carousel container (`indicator-position=\"outside\"`).",
            build_indicator(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-card",
            if is_zh { "卡片化 (card)" } else { "Card mode" },
            "Scaled neighbor cards with click-to-center navigation (`type=\"card\"`).",
            build_card(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-vertical",
            if is_zh { "垂直布局 (vertical)" } else { "Vertical layout" },
            "Normal vertical carousel and vertical card carousel (`direction=\"vertical\"`).",
            build_vertical(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-motion-blur",
            if is_zh { "动态模糊 (motion-blur)" } else { "Motion blur" },
            "Soft transition hint in both horizontal and vertical directions (`motion-blur`).",
            build_motion_blur(cx),
            cx,
        ))
        .child(demo_card(
            "carousel-demo-auto-height",
            if is_zh { "自适应高度 (auto-height)" } else { "Auto height" },
            "Each slide defines a different height (100px / 200px / 300px) with `height=\"auto\"`.",
            build_auto_height(cx),
            cx,
        ))
        .child(api_table("Carousel Attributes", CAROUSEL_API_ROWS, cx))
        .child(api_table("CarouselItem Attributes", CAROUSEL_ITEM_API_ROWS, cx))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "arrows" => build_arrows(cx),
        "indicator" => build_indicator(cx),
        "card" => build_card(cx),
        "vertical" => build_vertical(cx),
        "motion-blur" => build_motion_blur(cx),
        "auto-height" => build_auto_height(cx),
        _ => return None,
    })
}

fn demo_caption(label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(label.to_owned())
        .font(theme.font_sm())
        .color(theme.text_color_secondary)
}

fn build_basic(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("Switch when indicator is hovered (default)", cx))
                .child(
                    Carousel::new()
                        .key("car-basic-hover")
                        .height(150.0)
                        .trigger(CarouselTrigger::Hover)
                        .autoplay(false)
                        .items(numbered_slides(4, 150.0, cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("Switch when indicator is clicked", cx))
                .child(
                    Carousel::new()
                        .key("car-basic-click")
                        .height(150.0)
                        .trigger(CarouselTrigger::Click)
                        .autoplay(false)
                        .items(numbered_slides(4, 150.0, cx))
                        .build(cx),
                ),
        )
}

fn build_arrows(cx: &UiCtx) -> El {
    Carousel::new()
        .key("car-arrows")
        .height(300.0)
        .interval(5000)
        .arrow(CarouselArrow::Always)
        .autoplay(false)
        .items(numbered_slides(4, 300.0, cx))
        .build(cx)
}

fn build_indicator(cx: &UiCtx) -> El {
    Carousel::new()
        .key("car-indicator")
        .height(300.0)
        .indicator_position(CarouselIndicatorPosition::Outside)
        .autoplay(false)
        .items(numbered_slides(4, 300.0, cx))
        .build(cx)
}

fn build_card(cx: &UiCtx) -> El {
    Carousel::new()
        .key("car-card")
        .height(200.0)
        .interval(4000)
        .carousel_type(CarouselType::Card)
        .autoplay(false)
        .items(numbered_slides(6, 200.0, cx))
        .build(cx)
}

fn build_vertical(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("normal vertical layout", cx))
                .child(
                    Carousel::new()
                        .key("car-vertical-normal")
                        .height(200.0)
                        .direction(CarouselDirection::Vertical)
                        .autoplay(false)
                        .items(numbered_slides(4, 200.0, cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("card vertical layout", cx))
                .child(
                    Carousel::new()
                        .key("car-vertical-card")
                        .height(400.0)
                        .direction(CarouselDirection::Vertical)
                        .carousel_type(CarouselType::Card)
                        .autoplay(false)
                        .items(numbered_slides(4, 200.0, cx))
                        .build(cx),
                ),
        )
}

fn build_motion_blur(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("Motion blur the switch (default)", cx))
                .child(
                    Carousel::new()
                        .key("car-blur-h")
                        .height(200.0)
                        .motion_blur(true)
                        .autoplay(false)
                        .items(numbered_slides(4, 200.0, cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(demo_caption("Vertical effect", cx))
                .child(
                    Carousel::new()
                        .key("car-blur-v")
                        .height(200.0)
                        .direction(CarouselDirection::Vertical)
                        .motion_blur(true)
                        .autoplay(false)
                        .items(numbered_slides(4, 200.0, cx))
                        .build(cx),
                ),
        )
}

fn build_auto_height(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(demo_caption("each carousel-item has a different height", cx))
        .child(
            Carousel::new()
                .key("car-auto-height")
                .height_auto()
                .autoplay(false)
                .item(slide_box("height 100px", 0, 100.0, cx))
                .item(slide_box("height 200px", 1, 200.0, cx))
                .item(slide_box("height 300px", 2, 300.0, cx))
                .build(cx),
        )
}

const CAROUSEL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "height", desc: "Fixed logical-pixel height or `CarouselHeight::Auto`", ty: "CarouselHeight", default: "Fixed(300.0)" },
    ApiRow { name: "initial_index", desc: "Index of the initially active slide (0-based)", ty: "usize", default: "0" },
    ApiRow { name: "active_index", desc: "Controlled active slide index", ty: "Option<usize>", default: "None" },
    ApiRow { name: "trigger", desc: "How indicators switch slides", ty: "CarouselTrigger", default: "Hover" },
    ApiRow { name: "autoplay", desc: "Whether automatic cycling is configured (`false` keeps 0 FPS idle)", ty: "bool", default: "true" },
    ApiRow { name: "interval", desc: "Autoplay interval in milliseconds", ty: "u64", default: "3000" },
    ApiRow { name: "indicator_position", desc: "Position of indicator buttons", ty: "CarouselIndicatorPosition", default: "Default" },
    ApiRow { name: "arrow", desc: "When left/right arrows are shown (hidden in vertical mode)", ty: "CarouselArrow", default: "Hover" },
    ApiRow { name: "carousel_type", desc: "Normal track or scaled card stack", ty: "CarouselType", default: "Default" },
    ApiRow { name: "card_scale", desc: "Scale of secondary cards when `carousel_type` is `Card`", ty: "f32", default: "0.83" },
    ApiRow { name: "loop_carousel", desc: "Wrap around past the first/last slide", ty: "bool", default: "true" },
    ApiRow { name: "direction", desc: "Horizontal or vertical slide axis", ty: "CarouselDirection", default: "Horizontal" },
    ApiRow { name: "pause_on_hover", desc: "Pause autoplay when hovered", ty: "bool", default: "true" },
    ApiRow { name: "motion_blur", desc: "Enable soft transition hint while switching", ty: "bool", default: "false" },
    ApiRow { name: "on_change", desc: "Fired when the active slide changes `(current, prev)`", ty: "Fn(&mut S, usize, usize)", default: "None" },
];

const CAROUSEL_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "name", desc: "Identifier of the slide item", ty: "Option<String>", default: "None" },
    ApiRow { name: "label", desc: "Text shown inside the corresponding indicator button", ty: "String", default: "\"\"" },
    ApiRow { name: "height", desc: "Optional explicit height for `height_auto()` carousels", ty: "Option<f32>", default: "None" },
    ApiRow { name: "child", desc: "Slide body content slot", ty: "Slot", default: "empty" },
];
