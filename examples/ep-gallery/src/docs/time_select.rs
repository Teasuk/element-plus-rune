//! Interactive Element Plus `2.14.10` `TimeSelect` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/time-select/{basic,time-formats,time-range}.vue`.

use element_plus_rune::form::TimeSelect;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::find_route;

const BASIC_VALUE_KEY: &str = "ep-doc-time-select/basic";
const FORMAT_VALUE_KEY: &str = "ep-doc-time-select/format";
const RANGE_STATE_KEY: &str = "ep-doc-time-select/range";

#[derive(Clone, Debug, Default)]
struct TimeRangeDemoState {
    start_time: String,
    end_time: String,
}

/// Renders the full interactive `TimeSelect` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let basic_val = cx
        .store()
        .get::<String>(cx.scope(), BASIC_VALUE_KEY)
        .unwrap_or_default();
    let fmt_val = cx
        .store()
        .get::<String>(cx.scope(), FORMAT_VALUE_KEY)
        .unwrap_or_default();
    let range = cx
        .store()
        .get::<TimeRangeDemoState>(cx.scope(), RANGE_STATE_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "用于选择固定时间间隔列表中的时间点，对齐 Element Plus 2.14.10 的时间步长、格式、最小/最大禁用范围与筛选能力。"
    } else {
        "Select a time value from a generated fixed-interval dropdown list, matching Element Plus 2.14.10 step, format, min/max bounds, clearable, and editable filtering."
    };

    let header = if let Some(route) = find_route("time-select") {
        doc_header(route, subtitle, cx)
    } else {
        col()
            .w_full()
            .min_w(0.0)
            .gap(8.0)
            .child(
                text(if is_zh { "Time Select 时间选择" } else { "Time Select" })
                    .font(theme.heading(2))
                    .color(theme.text_color_primary),
            )
            .child(
                text(subtitle)
                    .w_full()
                    .min_w(0.0)
                    .font(theme.font_base())
                    .color(theme.text_color_regular)
                    .wrap(),
            )
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "基础" } else { "Basic" },
                if basic_val.is_empty() { "-" } else { &basic_val }
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "格式" } else { "Format" },
                if fmt_val.is_empty() { "-" } else { &fmt_val }
            ),
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {} – {}",
                if is_zh { "范围" } else { "Range" },
                if range.start_time.is_empty() {
                    "-"
                } else {
                    &range.start_time
                },
                if range.end_time.is_empty() {
                    "-"
                } else {
                    &range.end_time
                }
            ),
            theme.info.light_9,
            theme.info.base,
            Some(theme.info.light_5),
            cx,
        ));

    col()
        .key("ep-doc-time-select")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header)
        .child(status_bar)
        .child(demo_card(
            "ts-demo-basic",
            if is_zh { "固定时间点 (basic)" } else { "Fixed time picker" },
            "Provide a list of fixed time slots for users to choose from.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-time-formats",
            if is_zh { "时间格式 (time-formats)" } else { "Time formats" },
            "Customize the displayed and emitted time string via dayjs-style format tokens (`hh:mm A`).",
            build_time_formats(cx),
            cx,
        ))
        .child(demo_card(
            "ts-demo-time-range",
            if is_zh { "固定时间范围 (time-range)" } else { "Fixed time range" },
            "Link two TimeSelect controls via `max_time` and `min_time` to disable out-of-range options dynamically.",
            build_time_range(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "TimeSelect 属性"
            } else {
                "TimeSelect Attributes"
            },
            TIME_SELECT_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "TimeSelect 事件"
            } else {
                "TimeSelect Events"
            },
            TIME_SELECT_EVENT_ROWS,
            cx,
        ))
}

/// Renders a single isolated `TimeSelect` demo by official Element Plus stem ID.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "time-formats" => build_time_formats(cx),
        "time-range" => build_time_range(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let value = store
        .get::<String>(&scope, BASIC_VALUE_KEY)
        .filter(|s| !s.is_empty());

    let st_chg = store.clone();
    let sc_chg = scope.clone();
    let st_clr = store;
    let sc_clr = scope;

    TimeSelect::new("doc-ts-basic")
        .width(240.0)
        .value_opt(value)
        .start("08:30")
        .step("00:15")
        .end("18:30")
        .on_change_any(move |val, _| {
            st_chg.set(&sc_chg, BASIC_VALUE_KEY, val.to_owned());
        })
        .on_clear_any(move |_| {
            st_clr.set(&sc_clr, BASIC_VALUE_KEY, String::new());
        })
        .build(cx)
}

fn build_time_formats(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let value = store
        .get::<String>(&scope, FORMAT_VALUE_KEY)
        .filter(|s| !s.is_empty());

    let st_chg = store.clone();
    let sc_chg = scope.clone();
    let st_clr = store;
    let sc_clr = scope;

    TimeSelect::new("doc-ts-formats")
        .width(240.0)
        .value_opt(value)
        .start("00:00")
        .step("00:30")
        .end("23:59")
        .format("hh:mm A")
        .on_change_any(move |val, _| {
            st_chg.set(&sc_chg, FORMAT_VALUE_KEY, val.to_owned());
        })
        .on_clear_any(move |_| {
            st_clr.set(&sc_clr, FORMAT_VALUE_KEY, String::new());
        })
        .build(cx)
}

fn build_time_range(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let locale = cx.locale();
    let range = store
        .get::<TimeRangeDemoState>(&scope, RANGE_STATE_KEY)
        .unwrap_or_default();

    let start_opt = (!range.start_time.is_empty()).then_some(range.start_time.clone());
    let end_opt = (!range.end_time.is_empty()).then_some(range.end_time.clone());

    let st_s = store.clone();
    let sc_s = scope.clone();
    let st_sc = store.clone();
    let sc_sc = scope.clone();
    let st_e = store.clone();
    let sc_e = scope.clone();
    let st_ec = store;
    let sc_ec = scope;

    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            TimeSelect::new("doc-ts-range-start")
                .width(240.0)
                .value_opt(start_opt.clone())
                .max_time_opt(end_opt)
                .placeholder(locale.datepicker.start_time.clone())
                .start("08:30")
                .step("00:15")
                .end("18:30")
                .on_change_any(move |val, _| {
                    st_s.update(&sc_s, RANGE_STATE_KEY, TimeRangeDemoState::default, |r| {
                        r.start_time = val.to_owned();
                    });
                })
                .on_clear_any(move |_| {
                    st_sc.update(&sc_sc, RANGE_STATE_KEY, TimeRangeDemoState::default, |r| {
                        r.start_time.clear();
                    });
                })
                .build(cx),
        )
        .child(
            TimeSelect::new("doc-ts-range-end")
                .width(240.0)
                .value_opt(end_opt_from(&range))
                .min_time_opt(start_opt)
                .placeholder(locale.datepicker.end_time.clone())
                .start("08:30")
                .step("00:15")
                .end("18:30")
                .on_change_any(move |val, _| {
                    st_e.update(&sc_e, RANGE_STATE_KEY, TimeRangeDemoState::default, |r| {
                        r.end_time = val.to_owned();
                    });
                })
                .on_clear_any(move |_| {
                    st_ec.update(&sc_ec, RANGE_STATE_KEY, TimeRangeDemoState::default, |r| {
                        r.end_time.clear();
                    });
                })
                .build(cx),
        )
}

fn end_opt_from(range: &TimeRangeDemoState) -> Option<String> {
    (!range.end_time.is_empty()).then_some(range.end_time.clone())
}

const TIME_SELECT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value / default_value", desc: "Controlled or initial uncontrolled time string.", ty: "Option<String>", default: "None" },
    ApiRow { name: "start", desc: "Start time of generated slots.", ty: "String", default: "\"09:00\"" },
    ApiRow { name: "end", desc: "End time of generated slots.", ty: "String", default: "\"18:00\"" },
    ApiRow { name: "step", desc: "Interval between consecutive slots.", ty: "String", default: "\"00:30\"" },
    ApiRow { name: "min_time / max_time", desc: "Inclusive lower/upper bounds disabling out-of-range options.", ty: "Option<String>", default: "None" },
    ApiRow { name: "format", desc: "dayjs-compatible time pattern (HH, H, hh, h, mm, m, ss, s, A, a).", ty: "String", default: "\"HH:mm\"" },
    ApiRow { name: "include_end_time", desc: "Append `end` when step does not divide the range evenly.", ty: "bool", default: "false" },
    ApiRow { name: "clearable", desc: "Show FieldClearButton when a non-empty value is selected.", ty: "bool", default: "true" },
    ApiRow { name: "editable", desc: "Show PopupSearchBox inside dropdown for live slot filtering.", ty: "bool", default: "true" },
    ApiRow { name: "disabled", desc: "Disable trigger (explicit value overrides Form disabled scope).", ty: "Option<bool>", default: "None" },
    ApiRow { name: "size", desc: "Control height: Large (40px), Default (32px), Small (24px).", ty: "ComponentSize", default: "inherited" },
    ApiRow { name: "prefix_icon / clear_icon", desc: "Customizable leading and clear IconSource glyphs.", ty: "IconSource", default: "CLOCK / CIRCLE_CLOSE" },
    ApiRow { name: "placeholder", desc: "Placeholder override (lazy fallback: cx.locale().datepicker.select_time).", ty: "Option<String>", default: "None" },
    ApiRow { name: "empty_values", desc: "Values treated as empty for placeholder & clear button.", ty: "Vec<String>", default: "[\"\"]" },
    ApiRow { name: "width / fit_input_width", desc: "Explicit trigger width and popup width matching mode.", ty: "f32 / bool", default: "w_fit / false" },
    ApiRow { name: "max_height", desc: "Maximum scrollable dropdown list height.", ty: "f32", default: "200.0" },
];

const TIME_SELECT_EVENT_ROWS: &[ApiRow] = &[
    ApiRow { name: "on_change / on_change_any", desc: "Fired when a time slot is selected or cleared.", ty: "Fn(&str)", default: "None" },
    ApiRow { name: "on_clear / on_clear_any", desc: "Fired when FieldClearButton resets the selection.", ty: "Fn()", default: "None" },
    ApiRow { name: "on_open_change / on_open_change_any", desc: "Fired when the dropdown opens or closes.", ty: "Fn(bool)", default: "None" },
    ApiRow { name: "on_focus / on_blur", desc: "Fired when the combobox trigger gains or loses focus.", ty: "Fn()", default: "None" },
];
