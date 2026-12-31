//! Interactive Element Plus `2.14.10` `InputNumber` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/input-number/{basic,disabled,steps,step-strictly,precision,size,controlled,custom,formatter,with-prefix-suffix}.vue`.

use element_plus_rune::form::{InputNumber, InputNumberControlsPosition};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DOC_SCOPE: &str = "doc/input-number";
const BASIC_KEY: &str = "basic-val";
const BASIC_LAST_KEY: &str = "basic-last";
const CONTROLLED_KEY: &str = "controlled-val";
const CUSTOM_KEY: &str = "custom-val";
const AFFIX_KEY: &str = "affix-val";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "仅允许输入标准的数字值，可定义范围、步长、精度、严格步数、控制按钮位置、格式化与前后缀。"
    } else {
        "Input numerical values with a customizable range, step, precision, strict stepping, control placement, formatting, and prefix/suffix slots."
    };

    col()
        .key("ep-doc-input-number")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "in-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Constrained numeric range (`min: 1`, `max: 10`) with live change feedback.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Disabled input ignores typing, arrow keys, and stepper clicks.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-steps",
            if is_zh { "步进 (steps)" } else { "Steps" },
            "Increment or decrement by a custom step size (`step: 2`).",
            build_steps(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-step-strictly",
            if is_zh { "严格步进 (step-strictly)" } else { "Step strictly" },
            "Committed values snap to the nearest multiple of `step` (`step: 2`).",
            build_step_strictly(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-precision",
            if is_zh { "精度 (precision)" } else { "Precision" },
            "Fixed two-decimal formatting (`precision: 2`, `step: 0.1`, `max: 10`).",
            build_precision(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-size",
            if is_zh { "不同的输入框尺寸 (size)" } else { "Sizes" },
            "Official Element Plus sizes: Large (40px / 180w), Default (32px / 150w), and Small (24px / 120w).",
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-controlled",
            if is_zh { "按钮位置 (controlled)" } else { "Controls Position" },
            "Three right-stacked `controls-position=\"right\"` inputs sharing a synchronized value.",
            build_controlled(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-custom",
            if is_zh { "自定义图标 (custom)" } else { "Custom Icon" },
            "Replace default stepper icons on both split and right-stacked layouts.",
            build_custom(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-formatter",
            if is_zh { "格式化 (formatter)" } else { "Formatter" },
            "Display currency formatting (`$ 10,000`) while parsing back to numeric values on edit.",
            build_formatter(cx),
            cx,
        ))
        .child(demo_card(
            "in-demo-with-prefix-suffix",
            if is_zh { "前缀与后缀 (with-prefix-suffix)" } else { "With prefix and suffix" },
            "Attach inheriting prefix (`￥`) or suffix (`RMB`) content inside the input shell.",
            build_with_prefix_suffix(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "InputNumber 属性" } else { "InputNumber Attributes" },
            INPUT_NUMBER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "steps" => build_steps(cx),
        "step-strictly" => build_step_strictly(cx),
        "precision" => build_precision(cx),
        "size" => build_size(cx),
        "controlled" => build_controlled(cx),
        "custom" => build_custom(cx),
        "formatter" => build_formatter(cx),
        "with-prefix-suffix" => build_with_prefix_suffix(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let val = store.get_or_insert_with(DOC_SCOPE, BASIC_KEY, || 1.0_f64);
    let last = store.get_or_insert_with(DOC_SCOPE, BASIC_LAST_KEY, || String::from("1"));
    let st_cb = store.clone();

    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            InputNumber::new()
                .key("in-basic")
                .value(val)
                .min(1.0)
                .max(10.0)
                .on_change_any(move |cur, prev, _| {
                    if let Some(v) = cur {
                        st_cb.set(DOC_SCOPE, BASIC_KEY, v);
                    }
                    let cur_s = cur.map_or_else(|| "null".into(), |v| format!("{v}"));
                    let prev_s = prev.map_or_else(|| "null".into(), |v| format!("{v}"));
                    st_cb.set(DOC_SCOPE, BASIC_LAST_KEY, format!("{prev_s} -> {cur_s}"));
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!("change: {last}"),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
}

fn build_disabled(cx: &UiCtx) -> El {
    InputNumber::new()
        .key("in-disabled")
        .default_value(1.0)
        .disabled(true)
        .build(cx)
}

fn build_steps(cx: &UiCtx) -> El {
    InputNumber::new()
        .key("in-steps")
        .default_value(5.0)
        .step(2.0)
        .build(cx)
}

fn build_step_strictly(cx: &UiCtx) -> El {
    InputNumber::new()
        .key("in-step-strictly")
        .default_value(2.0)
        .step(2.0)
        .step_strictly(true)
        .build(cx)
}

fn build_precision(cx: &UiCtx) -> El {
    InputNumber::new()
        .key("in-precision")
        .default_value(1.0)
        .precision(2)
        .step(0.1)
        .max(10.0)
        .build(cx)
}

fn build_size(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            InputNumber::new()
                .key("in-size-lg")
                .default_value(1.0)
                .size(ComponentSize::Large)
                .build(cx),
        )
        .child(
            InputNumber::new()
                .key("in-size-md")
                .default_value(2.0)
                .build(cx),
        )
        .child(
            InputNumber::new()
                .key("in-size-sm")
                .default_value(3.0)
                .size(ComponentSize::Small)
                .build(cx),
        )
}

fn build_controlled(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let num = store.get_or_insert_with(DOC_SCOPE, CONTROLLED_KEY, || 1.0_f64);
    let make_cb = |s: WidgetStore| {
        move |cur: Option<f64>, _prev: Option<f64>, _tx: &mut rune::Tx| {
            if let Some(v) = cur {
                s.set(DOC_SCOPE, CONTROLLED_KEY, v);
            }
        }
    };

    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            InputNumber::new()
                .key("in-ctrl-lg")
                .value(num)
                .min(1.0)
                .max(10.0)
                .controls_position(InputNumberControlsPosition::Right)
                .size(ComponentSize::Large)
                .on_change_any(make_cb(store.clone()))
                .build(cx),
        )
        .child(
            InputNumber::new()
                .key("in-ctrl-md")
                .value(num)
                .min(1.0)
                .max(10.0)
                .controls_position(InputNumberControlsPosition::Right)
                .on_change_any(make_cb(store.clone()))
                .build(cx),
        )
        .child(
            InputNumber::new()
                .key("in-ctrl-sm")
                .value(num)
                .min(1.0)
                .max(10.0)
                .size(ComponentSize::Small)
                .controls_position(InputNumberControlsPosition::Right)
                .on_change_any(make_cb(store))
                .build(cx),
        )
}

fn build_custom(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let num = store.get_or_insert_with(DOC_SCOPE, CUSTOM_KEY, || 1.0_f64);
    let make_cb = |s: WidgetStore| {
        move |cur: Option<f64>, _prev: Option<f64>, _tx: &mut rune::Tx| {
            if let Some(v) = cur {
                s.set(DOC_SCOPE, CUSTOM_KEY, v);
            }
        }
    };

    col()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    InputNumber::new()
                        .key("in-custom-1")
                        .value(num)
                        .on_change_any(make_cb(store.clone()))
                        .build(cx),
                )
                .child(
                    InputNumber::new()
                        .key("in-custom-2")
                        .value(num)
                        .decrease_icon(&icons::ARROW_DOWN)
                        .increase_icon(&icons::ARROW_UP)
                        .on_change_any(make_cb(store.clone()))
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    InputNumber::new()
                        .key("in-custom-3")
                        .value(num)
                        .controls_position(InputNumberControlsPosition::Right)
                        .on_change_any(make_cb(store.clone()))
                        .build(cx),
                )
                .child(
                    InputNumber::new()
                        .key("in-custom-4")
                        .value(num)
                        .controls_position(InputNumberControlsPosition::Right)
                        .decrease_icon(&icons::MINUS)
                        .increase_icon(&icons::PLUS)
                        .on_change_any(make_cb(store))
                        .build(cx),
                ),
        )
}

fn format_currency(raw: &str) -> String {
    let (sign, rest) = match raw.strip_prefix('-') {
        Some(r) => ("-", r),
        None => ("", raw),
    };
    let (int_part, frac_part) = match rest.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (rest, None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let int_fmt: String = grouped.chars().rev().collect();
    match frac_part {
        Some(f) => format!("$ {sign}{int_fmt}.{f}"),
        None => format!("$ {sign}{int_fmt}"),
    }
}

fn parse_currency(raw: &str) -> String {
    raw.replace(['$', ' ', ','], "")
}

fn build_formatter(cx: &UiCtx) -> El {
    InputNumber::new()
        .key("in-formatter")
        .default_value(10_000.0)
        .formatter(format_currency)
        .parser(parse_currency)
        .build(cx)
}

fn build_with_prefix_suffix(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let num = store.get_or_insert_with(DOC_SCOPE, AFFIX_KEY, || 1.0_f64);
    let make_cb = |s: WidgetStore| {
        move |cur: Option<f64>, _prev: Option<f64>, _tx: &mut rune::Tx| {
            if let Some(v) = cur {
                s.set(DOC_SCOPE, AFFIX_KEY, v);
            }
        }
    };

    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            InputNumber::new()
                .key("in-affix-prefix")
                .value(num)
                .min(1.0)
                .max(10.0)
                .prefix("￥")
                .on_change_any(make_cb(store.clone()))
                .build(cx),
        )
        .child(
            InputNumber::new()
                .key("in-affix-suffix")
                .value(num)
                .min(1.0)
                .max(10.0)
                .suffix("RMB")
                .on_change_any(make_cb(store))
                .build(cx),
        )
        .child(
            text(format!("num = {num}"))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_secondary),
        )
}

const INPUT_NUMBER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value / value_opt", desc: "Controlled numeric value", ty: "f64 / Option<f64>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial value in uncontrolled WidgetStore mode", ty: "f64", default: "None" },
    ApiRow { name: "min", desc: "Minimum allowed value", ty: "f64", default: "MIN_SAFE_INTEGER" },
    ApiRow { name: "max", desc: "Maximum allowed value", ty: "f64", default: "MAX_SAFE_INTEGER" },
    ApiRow { name: "step", desc: "Incremental step size", ty: "f64", default: "1.0" },
    ApiRow { name: "step_strictly", desc: "Snap committed values to multiples of step", ty: "bool", default: "false" },
    ApiRow { name: "precision", desc: "Decimal precision for rounding and display", ty: "Option<u32>", default: "None" },
    ApiRow { name: "controls", desc: "Whether to show increment/decrement buttons", ty: "bool", default: "true" },
    ApiRow { name: "controls_position", desc: "Position of stepper control buttons", ty: "InputNumberControlsPosition", default: "Default" },
    ApiRow { name: "value_on_clear", desc: "Value emitted when the input box is cleared", ty: "InputNumberValueOnClear", default: "Null" },
    ApiRow { name: "size", desc: "Component size (inherits FieldScope)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FieldScope)", ty: "bool", default: "false" },
    ApiRow { name: "readonly", desc: "Make input read-only while keeping focus", ty: "bool", default: "false" },
    ApiRow { name: "align", desc: "Horizontal alignment for inner input text", ty: "InputNumberAlign", default: "Center" },
    ApiRow { name: "disabled_scientific", desc: "Block entering 'e' / 'E' scientific notation", ty: "bool", default: "false" },
    ApiRow { name: "prefix / suffix", desc: "Leading or trailing slot content inside the shell", ty: "Slot", default: "None" },
    ApiRow { name: "decrease_icon / increase_icon", desc: "Custom stepper button icons", ty: "IconSource", default: "MINUS/PLUS or ARROW_*" },
    ApiRow { name: "formatter / parser", desc: "Format displayed value and parse user input", ty: "Fn(&str) -> String", default: "None" },
    ApiRow { name: "on_change", desc: "Fired when committed value changes (current, prev)", ty: "Handler", default: "None" },
];
