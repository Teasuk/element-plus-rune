//! Interactive Element Plus `2.14.10` `Empty` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/empty/{basic-usage,custom-image,image-size,bottom-content}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::empty::Empty;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, Shape, ShapeGradient, col, el, row};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const BASIC_DESC_MODE_KEY: &str = "empty-doc-basic-desc-mode";
const CUSTOM_IMG_MODE_KEY: &str = "empty-doc-custom-img-mode";
const IMAGE_SIZE_KEY: &str = "empty-doc-image-size";
const BOTTOM_CLICKS_KEY: &str = "empty-doc-bottom-clicks";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "空状态时的占位提示，完整对齐 Element Plus 2.14.10 的浅色/深色矢量插画、尺寸缩放、自定义图片与底部插槽。"
    } else {
        "Placeholder hints for empty states, matching Element Plus 2.14.10 light/dark vector illustration, image sizing, custom image slot, and bottom footer slot."
    };

    col()
        .key("ep-doc-empty")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "empty-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Default vector box illustration with explicit description or lazy `cx.locale().empty.description` fallback.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "empty-demo-custom-image",
            if is_zh { "自定义图片 (custom-image)" } else { "Custom image" },
            "Replace the default illustration using the `image(Slot)` builder with custom vector or icon content.",
            build_custom_image(cx),
            cx,
        ))
        .child(demo_card(
            "empty-demo-image-size",
            if is_zh { "图片尺寸 (image-size)" } else { "Image size" },
            "Control the illustration width via `image_size` (default `160px`) while preserving the `79:86` aspect ratio.",
            build_image_size(cx),
            cx,
        ))
        .child(demo_card(
            "empty-demo-bottom-content",
            if is_zh { "底部内容 (bottom-content)" } else { "Bottom content" },
            "Pass any interactive control or layout into `child(...)` for the `.el-empty__bottom` footer slot.",
            build_bottom_content(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Empty 属性" } else { "Empty Attributes" },
            EMPTY_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "custom-image" => build_custom_image(cx),
        "image-size" => build_image_size(cx),
        "bottom-content" => build_bottom_content(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let mode = store.get_or_insert_with(&scope, BASIC_DESC_MODE_KEY, || 0u8);

    let options: [(u8, &str); 3] = [
        (0, if is_zh { "显式文案" } else { "description" }),
        (1, if is_zh { "默认语言包" } else { "Locale default" }),
        (2, if is_zh { "自定义提示" } else { "Custom message" }),
    ];

    let controls = row().flex_wrap().gap(8.0).children(options.into_iter().map(
        |(id, label)| {
            let st = store.clone();
            let sc = scope.clone();
            Button::new(label)
                .key(format!("empty-basic-mode-{id}"))
                .size(ComponentSize::Small)
                .button_type(if mode == id {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(mode != id)
                .on_press_any(move |_| st.set(&sc, BASIC_DESC_MODE_KEY, id))
                .build(cx)
        },
    ));

    let mut empty = Empty::new().key("empty-basic-instance");
    empty = match mode {
        0 => empty.description("description"),
        1 => empty,
        _ => empty.description(if is_zh {
            "当前筛选条件下没有匹配记录"
        } else {
            "No records match the current filter"
        }),
    };

    col().w_full().min_w(0.0).gap(12.0).child(controls).child(empty.build(cx))
}

fn build_custom_image(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let mode = store.get_or_insert_with(&scope, CUSTOM_IMG_MODE_KEY, || 0u8);

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .child({
            let st = store.clone();
            let sc = scope.clone();
            Button::new(if is_zh { "矢量徽章" } else { "Vector badge" })
                .key("empty-custom-img-vector")
                .size(ComponentSize::Small)
                .button_type(if mode == 0 {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(mode != 0)
                .on_press_any(move |_| st.set(&sc, CUSTOM_IMG_MODE_KEY, 0u8))
                .build(cx)
        })
        .child({
            let st = store.clone();
            let sc = scope.clone();
            Button::new(if is_zh { "图标卡片" } else { "Icon card" })
                .key("empty-custom-img-icon")
                .size(ComponentSize::Small)
                .button_type(if mode == 1 {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(mode != 1)
                .on_press_any(move |_| st.set(&sc, CUSTOM_IMG_MODE_KEY, 1u8))
                .build(cx)
        });

    let custom_slot = if mode == 0 {
        let g = ShapeGradient::linear(
            [16.0, 12.0],
            [104.0, 108.0],
            [(0.0, theme.primary.light_7), (1.0, theme.primary.light_9)],
        );
        let badge_shape = Shape::new()
            .view_box(120.0, 120.0)
            .rounded_rect_gradient([16.0, 12.0, 88.0, 96.0], 18.0, g)
            .rounded_rect([32.0, 34.0, 56.0, 10.0], 5.0, theme.primary.light_3)
            .rounded_rect([32.0, 54.0, 42.0, 8.0], 4.0, theme.primary.light_5)
            .rounded_rect([32.0, 70.0, 50.0, 8.0], 4.0, theme.primary.light_5)
            .rounded_rect([46.0, 88.0, 28.0, 8.0], 4.0, theme.primary.base);
        Slot::el(el().key("empty-custom-vector-el").size(120.0, 120.0).shape(badge_shape))
    } else {
        Slot::el(
            col()
                .key("empty-custom-icon-card")
                .size(112.0, 112.0)
                .radius(theme.border_radius_round)
                .fill(theme.fill_color_light)
                .border(theme.border_width, theme.border_color_lighter)
                .center()
                .child(
                    ElIcon::new(&icons::PICTURE)
                        .size(48.0)
                        .color(theme.text_color_placeholder)
                        .build(cx),
                ),
        )
    };

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(controls)
        .child(
            Empty::new()
                .key("empty-custom-image-instance")
                .image(custom_slot)
                .image_size(120.0)
                .build(cx),
        )
}

fn build_image_size(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let size = store.get_or_insert_with(&scope, IMAGE_SIZE_KEY, || 200.0_f32);

    let presets = [100.0_f32, 160.0, 200.0, 240.0];
    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children(presets.into_iter().map(|px| {
            let st = store.clone();
            let sc = scope.clone();
            let active = (size - px).abs() < 0.5;
            Button::new(format!("{px:.0}px"))
                .key(format!("empty-size-btn-{px:.0}"))
                .size(ComponentSize::Small)
                .button_type(if active {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(!active)
                .on_press_any(move |_| st.set(&sc, IMAGE_SIZE_KEY, px))
                .build(cx)
        }));

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(controls)
        .child(
            Empty::new()
                .key("empty-size-instance")
                .image_size(size)
                .build(cx),
        )
}

fn build_bottom_content(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let clicks = store.get_or_insert_with(&scope, BOTTOM_CLICKS_KEY, || 0usize);

    let footer = row()
        .flex_wrap()
        .gap(10.0)
        .center()
        .child(
            Button::new(if is_zh { "按钮" } else { "Button" })
                .key("empty-bottom-btn")
                .button_type(ButtonType::Primary)
                .on_press_any(move |_| {
                    store.update(&scope, BOTTOM_CLICKS_KEY, || 0usize, |c| *c += 1);
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!(
                "{}: {clicks}",
                if is_zh { "点击次数" } else { "Clicks" }
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    Empty::new()
        .key("empty-bottom-instance")
        .child(footer)
        .build(cx)
}

const EMPTY_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "image",
        desc: "Custom `#image` slot replacing the default light/dark vector box illustration",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "image_size",
        desc: "Image container width in points (default `79:86` aspect ratio for built-in illustration)",
        ty: "f32",
        default: "160.0",
    },
    ApiRow {
        name: "description",
        desc: "Description text; `None` or empty falls back lazily to `cx.locale().empty.description`",
        ty: "String",
        default: "None",
    },
    ApiRow {
        name: "description_slot",
        desc: "Custom `#description` slot overriding `description`",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "child",
        desc: "Optional footer content rendered in `.el-empty__bottom` (`margin-top: 20px`)",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "padding_y",
        desc: "Override outer vertical padding in points",
        ty: "f32",
        default: "40.0",
    },
];
