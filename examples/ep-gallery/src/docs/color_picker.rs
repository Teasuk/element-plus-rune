//! Interactive Element Plus `2.14.10` `ColorPicker` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/color-picker/{basic,alpha,predefined-color,sizes}.vue`.

use element_plus_rune::form::{ColorPicker, ColorPickerFormat};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card};

#[derive(Clone, Debug, PartialEq, Eq)]
struct SharedSizesColor(Option<String>);

const PREDEFINE_COLORS: &[&str] = &[
    "#ff4500",
    "#ff8c00",
    "#ffd700",
    "#90ee90",
    "#00ced1",
    "#1e90ff",
    "#c71585",
    "rgba(255, 69, 0, 0.68)",
    "rgb(255, 120, 0)",
    "hsv(51, 100, 98)",
    "hsva(120, 40, 94, 0.5)",
    "hsl(181, 100%, 37%)",
    "hsla(209, 100%, 56%, 0.73)",
    "#c7158577",
];

/// Renders an isolated official Element Plus `2.14.10` demo by `demo_id`.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "alpha" => build_alpha(cx),
        "predefined-color" => build_predefined_color(cx),
        "sizes" => build_sizes(cx),
        _ => return None,
    })
}

/// Renders the full `ColorPicker` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let title = if is_zh {
        "ColorPicker 颜色选择器"
    } else {
        "ColorPicker"
    };
    let subtitle = if is_zh {
        "用于颜色选择，支持透明度、多种颜色格式与预定义颜色，完整对齐 Element Plus 2.14.10。"
    } else {
        "Used for color selection, supporting alpha transparency, multiple color formats, and predefined swatches matching Element Plus 2.14.10."
    };

    col()
        .key("ep-doc-color-picker")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .selection_group(true)
                .child(
                    text(title)
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22)),
                )
                .child(
                    text(subtitle)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_base())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(theme.primary.base.alpha(0.22)),
                ),
        )
        .child(demo_card(
            "color-picker-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "ColorPicker with a default value (#409EFF) and with no initial value.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-demo-alpha",
            if is_zh { "选择透明度 (alpha)" } else { "Alpha" },
            "Enable the alpha slider and checkerboard swatch preview with show_alpha(true).",
            build_alpha(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-demo-predefined-color",
            if is_zh {
                "预定义颜色 (predefined-color)"
            } else {
                "Predefined colors"
            },
            "Pick from 14 official Element Plus predefined swatches in hex, hex8, rgb, rgba, hsv, hsva, hsl, and hsla formats.",
            build_predefined_color(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-demo-sizes",
            if is_zh { "不同尺寸 (sizes)" } else { "Sizes" },
            "Synchronized triggers across Large (40px), Default (32px), and Small (24px).",
            build_sizes(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "ColorPicker 属性"
            } else {
                "ColorPicker Attributes"
            },
            COLOR_PICKER_API_ROWS,
            cx,
        ))
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    text("With default value")
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .child(
                    ColorPicker::new("cp-basic-default")
                        .default_value("#409EFF")
                        .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    text("With no default value")
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .child(ColorPicker::new("cp-basic-empty").build(cx)),
        )
}

fn build_alpha(cx: &UiCtx) -> El {
    row().w_full().center_y().child(
        ColorPicker::new("cp-alpha")
            .default_value("rgba(19, 206, 102, 0.8)")
            .show_alpha(true)
            .color_format(ColorPickerFormat::Rgb)
            .build(cx),
    )
}

fn build_predefined_color(cx: &UiCtx) -> El {
    row().w_full().center_y().child(
        ColorPicker::new("cp-predefine")
            .default_value("rgba(255, 69, 0, 0.68)")
            .show_alpha(true)
            .predefine(PREDEFINE_COLORS.iter().copied())
            .build(cx),
    )
}

fn build_sizes(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let shared_key = "cp-sizes-shared";
    let current = store
        .get_or_insert_with(&scope, shared_key, || {
            SharedSizesColor(Some("#409EFF".to_owned()))
        })
        .0;

    let make = |k: &str, sz: ComponentSize| {
        let st = store.clone();
        let sc = scope.clone();
        ColorPicker::new(k)
            .value(current.as_deref())
            .size(sz)
            .on_change_any(move |val, _| {
                st.set(&sc, shared_key, SharedSizesColor(val.map(str::to_owned)));
            })
            .build(cx)
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(make("cp-size-large", ComponentSize::Large))
        .child(make("cp-size-default", ComponentSize::Default))
        .child(make("cp-size-small", ComponentSize::Small))
}

const COLOR_PICKER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Controlled color string value (None for empty)", ty: "Option<&str>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial uncontrolled color string", ty: "String", default: "None" },
    ApiRow { name: "open", desc: "Controlled panel visibility", ty: "bool", default: "None" },
    ApiRow { name: "show_alpha", desc: "Whether to display alpha slider and checkerboard preview", ty: "bool", default: "false" },
    ApiRow { name: "color_format", desc: "Output color format (Hex, Rgb, Hsl, Hsv)", ty: "ColorPickerFormat", default: "Hex / Rgb" },
    ApiRow { name: "size", desc: "Trigger swatch size (Large 40 / Default 32 / Small 24)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits Form scope)", ty: "bool", default: "false" },
    ApiRow { name: "clearable", desc: "Show Clear button in footer", ty: "bool", default: "true" },
    ApiRow { name: "placement", desc: "Floating panel placement", ty: "Placement", default: "BottomStart" },
    ApiRow { name: "predefine", desc: "Predefined color swatch list", ty: "IntoIterator<String>", default: "[]" },
    ApiRow { name: "on_change", desc: "Fired when confirmed or cleared", ty: "Fn(&mut S, Option<&str>)", default: "None" },
    ApiRow { name: "on_active_change", desc: "Fired while dragging or selecting draft color", ty: "Fn(&mut S, Option<&str>)", default: "None" },
    ApiRow { name: "on_clear", desc: "Fired when Clear button is clicked", ty: "Fn(&mut S)", default: "None" },
];
