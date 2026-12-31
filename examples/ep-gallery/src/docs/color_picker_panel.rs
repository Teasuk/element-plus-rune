//! Interactive Element Plus `2.14.10` `ColorPickerPanel` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/color-picker-panel/{basic,alpha,predefined-color,disabled,border}.vue`.

use element_plus_rune::form::color_picker_panel::ColorPickerPanel;
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};

const DOC_SCOPE: &str = "ep-doc-color-picker-panel";
const KEY_BASIC: &str = "basic-color";
const KEY_ALPHA: &str = "alpha-color";
const KEY_PREDEFINE: &str = "predefine-color";
const KEY_BORDER: &str = "border-color";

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

const DISABLED_PREDEFINE_COLORS: &[&str] = &[
    "#ff4500",
    "#ff8c00",
    "#ffd700",
    "#90ee90",
    "#00ced1",
    "#1e90ff",
    "#c71585",
];

fn read_color(cx: &UiCtx, key: &str, default: &str) -> String {
    cx.store()
        .get_or_insert_with(DOC_SCOPE, key, || default.to_owned())
}

pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "内联颜色选择器面板，完整对齐 Element Plus 2.14.10 的 2D 饱和度/明度画板、色相与透明度滑块、预设色块、颜色格式切换、输入框与无边框模式。"
    } else {
        "Inline color picker panel matching Element Plus 2.14.10 2D saturation/value palette, hue and alpha sliders, predefined swatches, color format switcher, editable input, and borderless mode."
    };

    let header = match crate::routes::find_route("color-picker-panel") {
        Some(route) => doc_header(route, subtitle, cx),
        None => {
            let sel_tint = theme.primary.base.alpha(0.22);
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .selection_group(true)
                .child(
                    text(if is_zh {
                        "ColorPickerPanel 颜色选择器面板"
                    } else {
                        "ColorPickerPanel"
                    })
                    .font(theme.heading(2))
                    .color(theme.text_color_primary)
                    .selectable(true)
                    .selection_color(sel_tint),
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
        }
    };

    col()
        .key("ep-doc-color-picker-panel")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header)
        .child(demo_card(
            "color-picker-panel-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "拖动二维 SV 色板或右侧色相条选择颜色，支持键盘微调、Escape 回滚与输入框直填。"
            } else {
                "Drag the 2D SV palette or vertical hue slider, edit the color input directly, or press Escape during drag to roll back."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-panel-demo-alpha",
            if is_zh { "透明度 (alpha)" } else { "Alpha" },
            if is_zh {
                "设置 `show_alpha(true)` 显示棋盘格背景透明度滑块，默认以 `rgba(...)` 格式输出。"
            } else {
                "Enable `show_alpha(true)` to show the checkerboard alpha slider and output translucent colors."
            },
            build_alpha(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-panel-demo-predefined-color",
            if is_zh {
                "预定义颜色 (predefined-color)"
            } else {
                "Predefined colors"
            },
            if is_zh {
                "支持十六进制、RGB/RGBA、HSV/HSVA 与 HSL/HSLA 格式预设色块点击切换。"
            } else {
                "Supports predefined swatches in hex, RGB/RGBA, HSV/HSVA, and HSL/HSLA formats."
            },
            build_predefined_color(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-panel-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            if is_zh {
                "禁用后 SV 色板、色相条、透明度条与预设色块均降透明度并阻断交互。"
            } else {
                "Disabled state dims interactive regions and ignores pointer and keyboard input."
            },
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "color-picker-panel-demo-border",
            if is_zh { "无边框 (border)" } else { "Border" },
            if is_zh {
                "通过 `border(false)` 移除外框，便于直接嵌入自定义容器或卡片。"
            } else {
                "Pass `border(false)` to remove the outer border when embedding inside cards or panels."
            },
            build_border(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "ColorPickerPanel 属性"
            } else {
                "ColorPickerPanel Attributes"
            },
            COLOR_PICKER_PANEL_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "alpha" => build_alpha(cx),
        "predefined-color" => build_predefined_color(cx),
        "disabled" => build_disabled(cx),
        "border" => build_border(cx),
        _ => return None,
    })
}

fn value_caption(val: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(format!("Value: {val}"))
        .font(theme.font_tabular(theme.font_size_extra_small))
        .color(theme.text_color_secondary)
        .selectable(true)
}

fn build_basic(cx: &UiCtx) -> El {
    let val = read_color(cx, KEY_BASIC, "#409EFF");
    let st = cx.store().clone();
    let st_a = cx.store().clone();
    col()
        .w_full()
        .gap(10.0)
        .child(
            ColorPickerPanel::new()
                .key("cpp-doc-basic")
                .value(val.clone())
                .on_active_change_any(move |v, _| st_a.set(DOC_SCOPE, KEY_BASIC, v.to_owned()))
                .on_change_any(move |v, _| st.set(DOC_SCOPE, KEY_BASIC, v.to_owned()))
                .build(cx),
        )
        .child(value_caption(&val, cx))
}

fn build_alpha(cx: &UiCtx) -> El {
    let val = read_color(cx, KEY_ALPHA, "rgba(19, 206, 102, 0.8)");
    let st = cx.store().clone();
    let st_a = cx.store().clone();
    col()
        .w_full()
        .gap(10.0)
        .child(
            ColorPickerPanel::new()
                .key("cpp-doc-alpha")
                .value(val.clone())
                .show_alpha(true)
                .on_active_change_any(move |v, _| st_a.set(DOC_SCOPE, KEY_ALPHA, v.to_owned()))
                .on_change_any(move |v, _| st.set(DOC_SCOPE, KEY_ALPHA, v.to_owned()))
                .build(cx),
        )
        .child(value_caption(&val, cx))
}

fn build_predefined_color(cx: &UiCtx) -> El {
    let val = read_color(cx, KEY_PREDEFINE, "rgba(255, 69, 0, 0.68)");
    let st = cx.store().clone();
    let st_a = cx.store().clone();
    col()
        .w_full()
        .gap(10.0)
        .child(
            ColorPickerPanel::new()
                .key("cpp-doc-predefine")
                .value(val.clone())
                .show_alpha(true)
                .predefine(PREDEFINE_COLORS.iter().copied())
                .on_active_change_any(move |v, _| {
                    st_a.set(DOC_SCOPE, KEY_PREDEFINE, v.to_owned())
                })
                .on_change_any(move |v, _| st.set(DOC_SCOPE, KEY_PREDEFINE, v.to_owned()))
                .build(cx),
        )
        .child(value_caption(&val, cx))
}

fn build_disabled(cx: &UiCtx) -> El {
    ColorPickerPanel::new()
        .key("cpp-doc-disabled")
        .default_value("#ff6900")
        .disabled(true)
        .show_alpha(true)
        .predefine(DISABLED_PREDEFINE_COLORS.iter().copied())
        .build(cx)
}

fn build_border(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let val = read_color(cx, KEY_BORDER, "#ff6900");
    let st_l = cx.store().clone();
    let st_la = cx.store().clone();
    let st_r = cx.store().clone();
    let st_ra = cx.store().clone();
    let is_narrow = theme.screens().is_mobile();

    let left_panel = col().padding(20.0).child(
        ColorPickerPanel::new()
            .key("cpp-doc-border-plain")
            .value(val.clone())
            .border(false)
            .on_active_change_any(move |v, _| st_la.set(DOC_SCOPE, KEY_BORDER, v.to_owned()))
            .on_change_any(move |v, _| st_l.set(DOC_SCOPE, KEY_BORDER, v.to_owned()))
            .build(cx),
    );

    let right_card = col()
        .padding(20.0)
        .radius(theme.border_radius_base)
        .fill(theme.bg_color)
        .border(1.0, theme.border_color_lighter)
        .child(
            ColorPickerPanel::new()
                .key("cpp-doc-border-card")
                .value(val)
                .border(false)
                .on_active_change_any(move |v, _| st_ra.set(DOC_SCOPE, KEY_BORDER, v.to_owned()))
                .on_change_any(move |v, _| st_r.set(DOC_SCOPE, KEY_BORDER, v.to_owned()))
                .build(cx),
        );

    let sep = if is_narrow {
        el().w_full().h(1.0).fill(theme.border_color_lighter)
    } else {
        el().w(1.0).min_h(260.0).fill(theme.border_color_lighter)
    };

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            row().w_full().center().child(
                text("No border:")
                    .font(theme.font_sm())
                    .color(theme.text_color_regular)
                    .selectable(true),
            ),
        )
        .child(el().w_full().h(1.0).fill(theme.border_color_lighter))
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .center()
                .gap(16.0)
                .child(left_panel)
                .child(sep)
                .child(right_card),
        )
}

const COLOR_PICKER_PANEL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "key", desc: "Stable element and WidgetStore key", ty: "String", default: "\"ep-color-picker-panel\"" },
    ApiRow { name: "value / model_value", desc: "Controlled color string binding", ty: "Option<String>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial color string in uncontrolled mode", ty: "Option<String>", default: "\"#409EFF\"" },
    ApiRow { name: "border", desc: "Whether to render the outer 1px panel border", ty: "bool", default: "true" },
    ApiRow { name: "show_alpha", desc: "Whether to display the checkerboard alpha slider", ty: "bool", default: "false" },
    ApiRow { name: "color_format", desc: "Explicit output format (overrides switcher state)", ty: "Option<ColorFormat>", default: "Hex / Rgb" },
    ApiRow { name: "disabled", desc: "Disable SV palette, sliders, swatches, input (inherits FieldScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "predefine", desc: "Predefined swatch color strings (hex/rgb/hsl/hsv)", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "show_format_switcher", desc: "Display compact HEX/RGB/HSL/HSV cycle button", ty: "bool", default: "true" },
    ApiRow { name: "show_actions", desc: "Display footer Clear / OK buttons using lazy locale copy", ty: "bool", default: "false" },
    ApiRow { name: "clear_text / confirm_text", desc: "Override action button labels", ty: "Option<String>", default: "locale" },
    ApiRow { name: "footer", desc: "Custom trailing footer slot", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "on_change", desc: "Fires when a color change commits", ty: "Fn(&mut S, &str)", default: "None" },
    ApiRow { name: "on_active_change", desc: "Fires continuously during drag and on Escape rollback", ty: "Fn(&mut S, &str)", default: "None" },
    ApiRow { name: "on_format_change", desc: "Fires when switching color format", ty: "Fn(&mut S, ColorFormat)", default: "None" },
    ApiRow { name: "on_clear", desc: "Fires when the optional Clear button is clicked", ty: "Fn(&mut S)", default: "None" },
    ApiRow { name: "on_confirm", desc: "Fires when the optional OK button is clicked", ty: "Fn(&mut S, &str)", default: "None" },
];
