//! Interactive Element Plus `2.14.10` `Slider` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/slider/{basic-usage,discrete-values,slider-with-input-box,range-selection,vertical-mode,show-marks,placement,sizes,restrict-value}.vue`.

use element_plus_rune::form::{Slider, SliderMark};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

#[derive(Clone, Copy, Debug, PartialEq)]
struct GallerySliderSizesValue(f32);

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过拖动滑块在一个固定区间内进行选择，完整对齐 Element Plus 2.14.10 的离散值、输入框、范围选择、垂直模式、标记点与步长限制。"
    } else {
        "Drag the handle within a fixed range. Mirrors Element Plus 2.14.10 discrete stops, input box, range selection, vertical mode, marks, tooltip placement, sizes, and mark-restricted stepping."
    };

    col()
        .key("ep-doc-slider")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "slider-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Default value, customized initial value, hidden tooltip, custom tooltip formatter, and disabled state.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-discrete-values",
            if is_zh { "离散值 (discrete-values)" } else { "Discrete values" },
            "Set step to 10 with breakpoints hidden or displayed via show_stops.",
            build_discrete_values(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-slider-with-input-box",
            if is_zh { "带有输入框的滑块 (slider-with-input-box)" } else { "Slider with input box" },
            "Synchronized numeric stepper box displayed beside the slider runway.",
            build_slider_with_input_box(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-range-selection",
            if is_zh { "选择范围 (range-selection)" } else { "Range selection" },
            "Dual-thumb range mode with discrete stops between 0 and 10.",
            build_range_selection(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-vertical-mode",
            if is_zh { "竖向模式 (vertical-mode)" } else { "Vertical mode" },
            "Vertical slider runway with explicit height.",
            build_vertical_mode(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-show-marks",
            if is_zh { "展示标记 (show-marks)" } else { "Show marks" },
            "Range slider with custom mark labels and per-mark color styling.",
            build_show_marks(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-placement",
            if is_zh { "位置 (placement)" } else { "Placement" },
            "Tooltip placement anchored to top, bottom, right, and left.",
            build_placement(cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-sizes",
            if is_zh { "尺寸 (sizes)" } else { "Sizes" },
            "Synchronized sliders across Large (40px), Default (32px), and Small (24px) heights.",
            build_sizes(s, cx),
            cx,
        ))
        .child(demo_card(
            "slider-demo-restrict-value",
            if is_zh { "限制可选值为标记值 (restrict-value)" } else { "Restrict values to marks" },
            "Set step to Mark so dragging and Arrow keys snap strictly to defined marks.",
            build_restrict_value(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Slider 属性" } else { "Slider Attributes" },
            SLIDER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "discrete-values" => build_discrete_values(cx),
        "slider-with-input-box" => build_slider_with_input_box(cx),
        "range-selection" => build_range_selection(cx),
        "vertical-mode" => build_vertical_mode(cx),
        "show-marks" => build_show_marks(cx),
        "placement" => build_placement(cx),
        "sizes" => build_sizes(s, cx),
        "restrict-value" => build_restrict_value(cx),
        _ => return None,
    })
}

fn demo_labeled_row(label: &str, slider: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            el().w(196.0).shrink_by(0.0).child(
                text(label.to_owned())
                    .font(theme.font_base())
                    .color(theme.text_color_secondary),
            ),
        )
        .child(row().grow(1.0).min_w(160.0).child(slider))
}

fn build_basic_usage(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(demo_labeled_row(
            "Default value",
            Slider::new().key("sl-basic-1").build(cx),
            cx,
        ))
        .child(demo_labeled_row(
            "Customized initial value",
            Slider::new()
                .key("sl-basic-2")
                .default_value(50.0)
                .build(cx),
            cx,
        ))
        .child(demo_labeled_row(
            "Hide Tooltip",
            Slider::new()
                .key("sl-basic-3")
                .default_value(0.0)
                .show_tooltip(false)
                .build(cx),
            cx,
        ))
        .child(demo_labeled_row(
            "Format Tooltip",
            Slider::new()
                .key("sl-basic-4")
                .default_value(0.0)
                .format_tooltip(|v| format!("{}", v / 100.0))
                .build(cx),
            cx,
        ))
        .child(demo_labeled_row(
            "Disabled",
            Slider::new()
                .key("sl-basic-5")
                .default_value(0.0)
                .disabled(true)
                .build(cx),
            cx,
        ))
}

fn build_discrete_values(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(demo_labeled_row(
            "Breakpoints not displayed",
            Slider::new().key("sl-disc-1").step(10.0).build(cx),
            cx,
        ))
        .child(demo_labeled_row(
            "Breakpoints displayed",
            Slider::new()
                .key("sl-disc-2")
                .step(10.0)
                .show_stops(true)
                .build(cx),
            cx,
        ))
}

fn build_slider_with_input_box(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).child(
        Slider::new()
            .key("sl-input-1")
            .show_input(true)
            .build(cx),
    )
}

fn build_range_selection(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).child(
        Slider::new()
            .key("sl-range-1")
            .range(true)
            .show_stops(true)
            .max(10.0)
            .default_range(4.0, 8.0)
            .build(cx),
    )
}

fn build_vertical_mode(cx: &UiCtx) -> El {
    row().w_full().max_w(600.0).py(12.0).child(
        Slider::new()
            .key("sl-vert-1")
            .vertical(true)
            .height(200.0)
            .build(cx),
    )
}

fn build_show_marks(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).child(
        Slider::new()
            .key("sl-marks-1")
            .range(true)
            .default_range(30.0, 60.0)
            .marks([
                (0.0, SliderMark::new("0°C")),
                (8.0, SliderMark::new("8°C")),
                (37.0, SliderMark::new("37°C")),
                (
                    50.0,
                    SliderMark::new("50%").color(hex(0x1989FA)).bold(true),
                ),
            ])
            .build(cx),
    )
}

fn build_placement(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(12.0)
        .child(Slider::new().key("sl-place-top").placement(Placement::Top).build(cx))
        .child(Slider::new().key("sl-place-bottom").placement(Placement::Bottom).build(cx))
        .child(Slider::new().key("sl-place-right").placement(Placement::Right).build(cx))
        .child(Slider::new().key("sl-place-left").placement(Placement::Left).build(cx))
}

fn build_sizes(_s: &GalleryState, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let shared_key = "sl-sizes-shared";
    let val = store
        .get_or_insert_with(&scope, shared_key, || GallerySliderSizesValue(0.0))
        .0;

    let make = |k: &str, sz: ComponentSize| {
        let st_i = store.clone();
        let sc_i = scope.clone();
        let st_c = store.clone();
        let sc_c = scope.clone();
        Slider::new()
            .key(k)
            .value(val)
            .show_input(true)
            .size(sz)
            .on_input_any(move |v, _| st_i.set(&sc_i, shared_key, GallerySliderSizesValue(v)))
            .on_change_any(move |v, _| st_c.set(&sc_c, shared_key, GallerySliderSizesValue(v)))
            .build(cx)
    };

    col()
        .w_full()
        .max_w(600.0)
        .gap(20.0)
        .child(make("sl-size-large", ComponentSize::Large))
        .child(make("sl-size-default", ComponentSize::Default))
        .child(make("sl-size-small", ComponentSize::Small))
}

fn build_restrict_value(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(24.0)
        .child(
            row().py(12.0).child(
                Slider::new()
                    .key("sl-restrict-1")
                    .vertical(true)
                    .height(200.0)
                    .default_value(37.0)
                    .placement(Placement::Right)
                    .format_tooltip(|v| format!("{}°C", v.round() as i32))
                    .step_mark()
                    .marks([
                        (0.0, SliderMark::new("0°C")),
                        (37.0, SliderMark::new("37°C")),
                        (100.0, SliderMark::new("100°C")),
                    ])
                    .build(cx),
            ),
        )
        .child(
            Slider::new()
                .key("sl-restrict-2")
                .default_value(50.0)
                .step_mark()
                .marks([
                    (0.0, SliderMark::new("0cm")),
                    (10.0, SliderMark::new("10cm")),
                    (25.0, SliderMark::new("25cm")),
                    (50.0, SliderMark::new("50cm")),
                    (75.0, SliderMark::new("75cm")),
                    (100.0, SliderMark::new("100cm")),
                ])
                .build(cx),
        )
        .child(
            Slider::new()
                .key("sl-restrict-3")
                .range(true)
                .default_range(13.0, 42.0)
                .step_mark()
                .marks([
                    (0.0, SliderMark::new("0")),
                    (13.0, SliderMark::new("13")),
                    (42.0, SliderMark::new("42")),
                    (58.0, SliderMark::new("58")),
                    (89.0, SliderMark::new("89")),
                    (100.0, SliderMark::new("100")),
                ])
                .build(cx),
        )
}

const SLIDER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Controlled single-thumb value", ty: "f32", default: "None" },
    ApiRow { name: "range_value", desc: "Controlled dual-thumb range value", ty: "(f32, f32)", default: "None" },
    ApiRow { name: "default_value", desc: "Initial uncontrolled single value", ty: "f32", default: "0.0" },
    ApiRow { name: "default_range", desc: "Initial uncontrolled range value", ty: "(f32, f32)", default: "(0.0, 0.0)" },
    ApiRow { name: "min", desc: "Minimum value", ty: "f32", default: "0.0" },
    ApiRow { name: "max", desc: "Maximum value", ty: "f32", default: "100.0" },
    ApiRow { name: "step", desc: "Step size (number or step_mark())", ty: "SliderStep", default: "Number(1.0)" },
    ApiRow { name: "range", desc: "Whether to select a range", ty: "bool", default: "false" },
    ApiRow { name: "vertical", desc: "Vertical orientation", ty: "bool", default: "false" },
    ApiRow { name: "height", desc: "Runway height in vertical mode", ty: "f32", default: "200.0" },
    ApiRow { name: "size", desc: "Wrapper height size", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "input_size", desc: "Size of show_input stepper box", ty: "ComponentSize", default: "size" },
    ApiRow { name: "show_stops", desc: "Whether to display breakpoints", ty: "bool", default: "false" },
    ApiRow { name: "show_tooltip", desc: "Whether to display value tooltip", ty: "bool", default: "true" },
    ApiRow { name: "placement", desc: "Tooltip placement", ty: "Placement", default: "Top" },
    ApiRow { name: "format_tooltip", desc: "Custom tooltip value formatter", ty: "Fn(f32) -> String", default: "None" },
    ApiRow { name: "show_input", desc: "Display numeric stepper box (non-range)", ty: "bool", default: "false" },
    ApiRow { name: "show_input_controls", desc: "Show - / + buttons inside input box", ty: "bool", default: "true" },
    ApiRow { name: "marks", desc: "Labeled tick marks along the runway", ty: "(f32, SliderMark)", default: "[]" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FormScope)", ty: "bool", default: "false" },
];
