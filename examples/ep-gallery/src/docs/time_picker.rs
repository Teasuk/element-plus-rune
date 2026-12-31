//! Interactive Element Plus `2.14.10` `TimePicker` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/time-picker/{basic,basic-range,range}.vue`.

use element_plus_rune::form::TimePicker;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::find_route;

/// Renders a single official `time-picker` demo (`basic`, `limit-range`, `range`).
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "limit-range" => build_limit_range(cx),
        "range" => build_range(cx),
        _ => return None,
    })
}

/// Renders the full interactive `TimePicker` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let subtitle = if is_zh {
        "用于选择或输入日期中的时间，对齐 Element Plus 2.14.10 的任意时间点、箭头选择、时间范围限制与双栏时间范围选择。"
    } else {
        "Use Time Picker for time input, matching Element Plus 2.14.10 arbitrary time spinners, arrow controls, disabled time ranges, and dual-column range selection."
    };

    let mut root = col()
        .key("ep-doc-time-picker")
        .w_full()
        .min_w(0.0)
        .gap(20.0);

    if let Some(route) = find_route("time-picker") {
        root = root.child(doc_header(route, subtitle, cx));
    } else {
        root = root.child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    text(if is_zh {
                        "Time Picker 时间选择器"
                    } else {
                        "Time Picker"
                    })
                    .font(theme.heading(2))
                    .color(theme.text_color_primary),
                )
                .child(
                    text(subtitle)
                        .font(theme.font_base())
                        .color(theme.text_color_regular)
                        .wrap(),
                ),
        );
    }

    root.child(demo_card(
        "tp-demo-basic",
        if is_zh {
            "任意时间点 (basic)"
        } else {
            "Arbitrary time picker"
        },
        "Can pick any time using either mouse-wheel spinner columns or `arrow_control` step buttons.",
        build_basic(cx),
        cx,
    ))
    .child(demo_card(
        "tp-demo-limit-range",
        if is_zh {
            "限制时间选择范围 (limit-range)"
        } else {
            "Limit the time range"
        },
        "Disable specific hours, minutes, and seconds via `disabled_hours`, `disabled_minutes`, and `disabled_seconds` callbacks.",
        build_limit_range(cx),
        cx,
    ))
    .child(demo_card(
        "tp-demo-range",
        if is_zh {
            "任意时间范围 (range)"
        } else {
            "Arbitrary time range"
        },
        "Use `is_range(true)` to pick a start and end time range, with both spinner list and `arrow_control` modes.",
        build_range(cx),
        cx,
    ))
    .child(api_table(
        if is_zh {
            "TimePicker 属性"
        } else {
            "TimePicker Attributes"
        },
        TIME_PICKER_API_ROWS,
        cx,
    ))
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            TimePicker::new("tp-basic-scroll")
                .placeholder("Arbitrary time")
                .build(cx),
        )
        .child(
            TimePicker::new("tp-basic-arrow")
                .arrow_control(true)
                .placeholder("Arbitrary time")
                .build(cx),
        )
}

fn build_limit_range(cx: &UiCtx) -> El {
    TimePicker::new("tp-limit-range")
        .default_value(TimeValue::new(18, 30, 0))
        .placeholder("Arbitrary time")
        .disabled_hours(|_| (0..=16).chain(19..=23).collect())
        .disabled_minutes(|hour, _| match hour {
            17 => (0..=29).collect(),
            18 => (31..=59).collect(),
            _ => Vec::new(),
        })
        .disabled_seconds(|hour, minute, _| {
            if hour == 18 && minute == 30 {
                (1..=59).collect()
            } else {
                Vec::new()
            }
        })
        .build(cx)
}

fn build_range(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            TimePicker::new("tp-range-scroll")
                .is_range(true)
                .range_separator("To")
                .start_placeholder("Start time")
                .end_placeholder("End time")
                .default_range_value((TimeValue::new(8, 40, 0), TimeValue::new(9, 40, 0)))
                .build(cx),
        )
        .child(
            TimePicker::new("tp-range-arrow")
                .is_range(true)
                .arrow_control(true)
                .range_separator("To")
                .start_placeholder("Start time")
                .end_placeholder("End time")
                .default_range_value((TimeValue::new(8, 40, 0), TimeValue::new(9, 40, 0)))
                .build(cx),
        )
}

const TIME_PICKER_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "value / default_value",
        desc: "Controlled or initial uncontrolled single time value.",
        ty: "Option<TimeValue>",
        default: "None",
    },
    ApiRow {
        name: "range_value / default_range_value",
        desc: "Controlled or initial uncontrolled `(start, end)` time range.",
        ty: "Option<(TimeValue, TimeValue)>",
        default: "None",
    },
    ApiRow {
        name: "is_range",
        desc: "Enable dual-column start/end range selection mode.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "arrow_control",
        desc: "Pick time using up/down step arrow buttons instead of scrolling.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "format",
        desc: "Display format using dayjs-compatible tokens (`HH`, `hh`, `mm`, `ss`, `A`, `a`).",
        ty: "String",
        default: "HH:mm:ss",
    },
    ApiRow {
        name: "placeholder",
        desc: "Placeholder in single mode (lazy fallback: `cx.locale().datepicker.select_time`).",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "start_placeholder / end_placeholder",
        desc: "Range placeholders (lazy fallback: `cx.locale().datepicker.{start,end}_time`).",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "range_separator",
        desc: "Separator shown between start and end values in range mode.",
        ty: "String",
        default: "-",
    },
    ApiRow {
        name: "disabled_hours / minutes / seconds",
        desc: "Callbacks returning disabled slot indices (`0..=23` / `0..=59`) for a role.",
        ty: "Fn(..., TimePickerRole) -> Vec<u8>",
        default: "None",
    },
    ApiRow {
        name: "clearable",
        desc: "Display `FieldClearButton` when a value is selected.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "disabled / readonly",
        desc: "Disable interactions or prevent opening while keeping enabled styling.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "size",
        desc: "Control height: `Large` (40px), `Default` (32px), `Small` (24px).",
        ty: "ComponentSize",
        default: "inherited",
    },
    ApiRow {
        name: "placement / show_arrow",
        desc: "Popper placement and optional S-curve pointer arrow.",
        ty: "Placement / bool",
        default: "BottomStart / false",
    },
];
