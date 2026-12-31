//! Interactive Element Plus `2.14.10` `DateTimePicker` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/datetime-picker/{date-and-time,date-and-time-range,single-panel,default-time,date-and-time-formats,date-and-time-formats-panel,custom-icon}.vue`.

use element_plus_rune::calendar::{CalendarDate, TimeValue};
use element_plus_rune::form::{DateTimePicker, DateTimeShortcut, DateTimeValue};
use element_plus_rune::icons::{CARET_LEFT, CARET_RIGHT};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::{Category, RouteMeta, Wave, find_route};

const DEMO_LOG_KEY: &str = "ep-doc-datetime-picker/log";
const FMT_DATE_KEY: &str = "ep-doc-datetime-picker/fmt-date";
const FMT_VALUE_KEY: &str = "ep-doc-datetime-picker/fmt-value";
const FMT_TS_KEY: &str = "ep-doc-datetime-picker/fmt-ts";

const FALLBACK_ROUTE: RouteMeta = RouteMeta {
    slug: "datetime-picker",
    en: "DateTime Picker",
    zh: "日期时间选择器",
    category: Category::Form,
    wave: Wave::Wave5,
    since: None,
};

const PREV_YEAR_SVG: &str = r#"<svg viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M8.73171,16.7949 C9.03264,17.0795 9.50733,17.0663 9.79196,16.7654 C10.0766,16.4644 10.0634,15.9897 9.76243,15.7051 L4.52339,10.75 L17.2471,10.75 C17.6613,10.75 17.9971,10.4142 17.9971,10 C17.9971,9.58579 17.6613,9.25 17.2471,9.25 L4.52112,9.25 L9.76243,4.29275 C10.0634,4.00812 10.0766,3.53343 9.79196,3.2325 C9.50733,2.93156 9.03264,2.91834 8.73171,3.20297 L2.31449,9.27241 C2.14819,9.4297 2.04819,9.62981 2.01448,9.8386 C2.00308,9.89058 1.99707,9.94459 1.99707,10 C1.99707,10.0576 2.00356,10.1137 2.01585,10.1675 C2.05084,10.3733 2.15039,10.5702 2.31449,10.7254 L8.73171,16.7949 Z"/></svg>"#;

const NEXT_YEAR_SVG: &str = r#"<svg viewBox="0 0 20 20" xmlns="http://www.w3.org/2000/svg"><path fill="currentColor" d="M11.2654,3.20511 C10.9644,2.92049 10.4897,2.93371 10.2051,3.23464 C9.92049,3.53558 9.93371,4.01027 10.2346,4.29489 L15.4737,9.25 L2.75,9.25 C2.33579,9.25 2,9.58579 2,10.0000012 C2,10.4142 2.33579,10.75 2.75,10.75 L15.476,10.75 L10.2346,15.7073 C9.93371,15.9919 9.92049,16.4666 10.2051,16.7675 C10.4897,17.0684 10.9644,17.0817 11.2654,16.797 L17.6826,10.7276 C17.8489,10.5703 17.9489,10.3702 17.9826,10.1614 C17.994,10.1094 18,10.0554 18,10.0000012 C18,9.94241 17.9935,9.88633 17.9812,9.83246 C17.9462,9.62667 17.8467,9.42976 17.6826,9.27455 L11.2654,3.20511 Z"/></svg>"#;

#[derive(Clone, Debug, Default)]
struct DateTimeDemoLog {
    last_value: Option<String>,
    clear_count: usize,
}

/// Renders the full Element Plus `2.14.10` `DateTimePicker` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let route = find_route("datetime-picker").unwrap_or(&FALLBACK_ROUTE);
    let log = cx
        .store()
        .get::<DateTimeDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "在同一个选择器中同时选择日期和时间，对齐 Element Plus 2.14.10 的单值/范围模式、快捷选项、单面板、默认时间、格式化输出与自定义导航图标。"
    } else {
        "Select date and time in one picker with Element Plus 2.14.10 single/range modes, shortcuts, single-panel, default time, custom display/value formats, and custom navigation icons."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "清空次数" } else { "Clears" },
                log.clear_count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近选择" } else { "Last value" },
                log.last_value
                    .as_deref()
                    .unwrap_or(if is_zh { "暂无" } else { "None" })
            ))
            .font(theme.font_tabular(theme.font_size_extra_small))
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-datetime-picker")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "dt-demo-date-and-time",
            if is_zh {
                "日期和时间点 (date-and-time)"
            } else {
                "Date and time"
            },
            "Select date and time together, with optional shortcuts sidebar and default time.",
            build_date_and_time(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-date-and-time-range",
            if is_zh {
                "日期和时间范围 (date-and-time-range)"
            } else {
                "Date and time range"
            },
            "Dual-panel range selection with range separator and quick-select shortcuts.",
            build_date_and_time_range(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-single-panel",
            if is_zh {
                "单面板范围选择 (single-panel)"
            } else {
                "Single panel"
            },
            "Enable `single_panel(true)` to pick a datetime range inside one compact calendar panel.",
            build_single_panel(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-default-time",
            if is_zh {
                "默认的起始与结束时刻 (default-time)"
            } else {
                "Default time value for start date and end date"
            },
            "Set uniform `default_time(12:00:00)` or distinct `default_range_time(12:00:00, 08:00:00)`.",
            build_default_time(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-formats",
            if is_zh {
                "日期和时间格式 (date-and-time-formats)"
            } else {
                "Formats"
            },
            "Customize display `format` and encoded `value_format` (including `YYYY-MM-DD h:m:s a` and `x` ms timestamp).",
            build_formats(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-formats-panel",
            if is_zh {
                "面板内日期与时间格式 (date-and-time-formats-panel)"
            } else {
                "Date and time panel formats"
            },
            "Format the panel header date/time inputs independently via `date_format` and `time_format` (e.g. hiding seconds or using 12-hour AM/PM).",
            build_formats_panel(cx),
            cx,
        ))
        .child(demo_card(
            "dt-demo-custom-icon",
            if is_zh {
                "自定义导航图标 (custom-icon)"
            } else {
                "Custom icon"
            },
            "Override `#prev-month`, `#next-month`, `#prev-year`, and `#next-year` navigation icons with official icons or custom SVGs (`unlink_panels`).",
            build_custom_icon(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "DateTimePicker 属性"
            } else {
                "DateTimePicker Attributes"
            },
            API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "DateTimeShortcut 属性"
            } else {
                "DateTimeShortcut Attributes"
            },
            SHORTCUT_API_ROWS,
            cx,
        ))
}

/// Renders an isolated single demo matching Element Plus `datetime-picker/*.vue` example names.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "date-and-time" => build_date_and_time(cx),
        "date-and-time-range" => build_date_and_time_range(cx),
        "single-panel" => build_single_panel(cx),
        "default-time" => build_default_time(cx),
        "date-and-time-formats" => build_formats(cx),
        "date-and-time-formats-panel" => build_formats_panel(cx),
        "custom-icon" => build_custom_icon(cx),
        _ => return None,
    })
}

fn record_single(cx: &UiCtx) -> impl Fn(Option<DateTimeValue>, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val, _| {
        store.update(&scope, DEMO_LOG_KEY, DateTimeDemoLog::default, |log| {
            log.last_value = Some(
                val.map(DateTimeValue::format_iso)
                    .unwrap_or_else(|| "(empty)".into()),
            );
        });
    }
}

fn record_range(
    cx: &UiCtx,
) -> impl Fn(Option<(DateTimeValue, DateTimeValue)>, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val, _| {
        store.update(&scope, DEMO_LOG_KEY, DateTimeDemoLog::default, |log| {
            log.last_value = Some(match val {
                Some((a, b)) => format!("{} ~ {}", a.format_iso(), b.format_iso()),
                None => "(empty)".into(),
            });
        });
    }
}

fn record_clear(cx: &UiCtx) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        store.update(&scope, DEMO_LOG_KEY, DateTimeDemoLog::default, |log| {
            log.clear_count += 1;
            log.last_value = Some("(cleared)".into());
        });
    }
}

fn demo_block(label: &str, value_line: Option<&str>, content: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let mut c = col()
        .grow(1.0)
        .min_w(260.0)
        .py(18.0)
        .px(12.0)
        .gap(12.0)
        .center()
        .child(
            text(label.to_owned())
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        );
    if let Some(vl) = value_line {
        c = c.child(
            text(vl.to_owned())
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_regular),
        );
    }
    c.child(content)
}

fn single_shortcuts() -> Vec<DateTimeShortcut> {
    vec![
        DateTimeShortcut::single("Today", DateTimeValue::now),
        DateTimeShortcut::single("Yesterday", || {
            let (d, t) = CalendarDate::now_local();
            DateTimeValue::new(d.add_days(-1), t)
        }),
        DateTimeShortcut::single("A week ago", || {
            let (d, t) = CalendarDate::now_local();
            DateTimeValue::new(d.add_days(-7), t)
        }),
    ]
}

fn range_shortcuts() -> Vec<DateTimeShortcut> {
    vec![
        DateTimeShortcut::range("Last week", || {
            let end = DateTimeValue::now();
            let start = DateTimeValue::new(end.date.add_days(-7), end.time);
            (start, end)
        }),
        DateTimeShortcut::range("Last month", || {
            let end = DateTimeValue::now();
            let start = DateTimeValue::new(end.date.add_months(-1), end.time);
            (start, end)
        }),
        DateTimeShortcut::range("Last 3 months", || {
            let end = DateTimeValue::now();
            let start = DateTimeValue::new(end.date.add_months(-3), end.time);
            (start, end)
        }),
    ]
}

fn build_date_and_time(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sep = || el().w(1.0).h(88.0).fill(theme.border_color_lighter);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "Default",
            None,
            DateTimePicker::new("dt-basic-default")
                .placeholder("Select date and time")
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "With shortcuts",
            None,
            DateTimePicker::new("dt-basic-shortcuts")
                .placeholder("Select date and time")
                .shortcuts(single_shortcuts())
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "With default time",
            None,
            DateTimePicker::new("dt-basic-default-time")
                .placeholder("Select date and time")
                .default_time(TimeValue::new(12, 0, 0))
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_date_and_time_range(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sep = || el().w(1.0).h(88.0).fill(theme.border_color_lighter);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "Default",
            None,
            DateTimePicker::range("dt-range-default")
                .range_separator("To")
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .default_range_value(
                    DateTimeValue::from_parts(2000, 11, 10, 10, 10, 0),
                    DateTimeValue::from_parts(2000, 11, 11, 10, 10, 0),
                )
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "With shortcuts",
            None,
            DateTimePicker::range("dt-range-shortcuts")
                .range_separator("To")
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .shortcuts(range_shortcuts())
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_single_panel(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "single-panel",
            None,
            DateTimePicker::range("dt-single-panel")
                .single_panel(true)
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_default_time(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sep = || el().w(1.0).h(88.0).fill(theme.border_color_lighter);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "Start and end date time 12:00:00",
            None,
            DateTimePicker::range("dt-deftime-uniform")
                .start_placeholder("Start Date")
                .end_placeholder("End Date")
                .default_time(TimeValue::new(12, 0, 0))
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "Start 12:00:00, end 08:00:00",
            None,
            DateTimePicker::range("dt-deftime-pair")
                .start_placeholder("Start Date")
                .end_placeholder("End Date")
                .default_range_time(TimeValue::new(12, 0, 0), TimeValue::new(8, 0, 0))
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_formats(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let sep = || el().w(1.0).h(108.0).fill(theme.border_color_lighter);

    let v1 = store.get::<String>(&scope, FMT_DATE_KEY).unwrap_or_default();
    let v2 = store.get::<String>(&scope, FMT_VALUE_KEY).unwrap_or_default();
    let v3 = store.get::<String>(&scope, FMT_TS_KEY).unwrap_or_default();

    let (st1, sc1) = (store.clone(), scope.clone());
    let (st2, sc2) = (store.clone(), scope.clone());
    let (st3, sc3) = (store, scope);

    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "Emits Date object",
            Some(&format!("Value: {v1}")),
            DateTimePicker::new("dt-fmt-date")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD HH:mm:ss")
                .on_change_any(move |v, _| {
                    st1.set(
                        &sc1,
                        FMT_DATE_KEY,
                        v.map(DateTimeValue::format_iso).unwrap_or_default(),
                    );
                })
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "Use value-format",
            Some(&format!("Value: {v2}")),
            DateTimePicker::new("dt-fmt-value")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD hh:mm:ss")
                .value_format("YYYY-MM-DD h:m:s a")
                .on_formatted_change_any(move |v, _| {
                    st2.set(&sc2, FMT_VALUE_KEY, v.to_owned());
                })
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "Timestamp",
            Some(&format!("Value: {v3}")),
            DateTimePicker::new("dt-fmt-ts")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD hh:mm:ss")
                .value_format("x")
                .on_formatted_change_any(move |v, _| {
                    st3.set(&sc3, FMT_TS_KEY, v.to_owned());
                })
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_formats_panel(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sep = || el().w(1.0).h(88.0).fill(theme.border_color_lighter);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "MMM DD, YYYY + HH:mm",
            None,
            DateTimePicker::new("dt-panel-fmt-single")
                .placeholder("Pick a Date")
                .format("YYYY-MM-DD HH:mm:ss")
                .date_format("MMM DD, YYYY")
                .time_format("HH:mm")
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "YYYY/MM/DD ddd + A hh:mm:ss",
            None,
            DateTimePicker::range("dt-panel-fmt-range")
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .format("YYYY-MM-DD HH:mm:ss")
                .date_format("YYYY/MM/DD ddd")
                .time_format("A hh:mm:ss")
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

fn build_custom_icon(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sep = || el().w(1.0).h(88.0).fill(theme.border_color_lighter);
    let prev_year = IconSource::svg("dt-custom-prev-year", PREV_YEAR_SVG);
    let next_year = IconSource::svg("dt-custom-next-year", NEXT_YEAR_SVG);
    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .child(demo_block(
            "Single with custom arrows",
            None,
            DateTimePicker::new("dt-icon-single")
                .placeholder("Pick a Date")
                .format("YYYY-MM-DD HH:mm:ss")
                .date_format("MMM DD, YYYY")
                .time_format("HH:mm")
                .prev_month_icon(&CARET_LEFT)
                .next_month_icon(&CARET_RIGHT)
                .prev_year_icon(prev_year.clone())
                .next_year_icon(next_year.clone())
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
        .child(sep())
        .child(demo_block(
            "Range with unlink-panels",
            None,
            DateTimePicker::range("dt-icon-range")
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .format("YYYY-MM-DD HH:mm:ss")
                .date_format("YYYY/MM/DD ddd")
                .time_format("A hh:mm:ss")
                .unlink_panels(true)
                .prev_month_icon(&CARET_LEFT)
                .next_month_icon(&CARET_RIGHT)
                .prev_year_icon(prev_year)
                .next_year_icon(next_year)
                .on_range_change_any(record_range(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
            cx,
        ))
}

const API_ROWS: &[ApiRow] = &[
    ApiRow { name: "mode", desc: "Single `DateTime` or `DateTimeRange` selection mode.", ty: "DateTimePickerMode", default: "DateTime" },
    ApiRow { name: "value / default_value", desc: "Controlled or initial uncontrolled single datetime value.", ty: "Option<DateTimeValue>", default: "None" },
    ApiRow { name: "range_value / default_range_value", desc: "Controlled or initial uncontrolled datetime range tuple.", ty: "Option<DateTimeRange>", default: "None" },
    ApiRow { name: "default_time / default_range_time", desc: "Default wall-clock time(s) applied when picking dates.", ty: "TimeValue / (TimeValue, TimeValue)", default: "00:00:00" },
    ApiRow { name: "shortcuts", desc: "Sidebar quick-select shortcut items (`110px` left rail).", ty: "Vec<DateTimeShortcut>", default: "[]" },
    ApiRow { name: "single_panel", desc: "Render a single calendar grid in `DateTimeRange` mode.", ty: "bool", default: "false" },
    ApiRow { name: "unlink_panels", desc: "Decouple left/right month navigation in dual-panel range mode.", ty: "bool", default: "false" },
    ApiRow { name: "format", desc: "Display format pattern in the trigger input.", ty: "String", default: "YYYY-MM-DD HH:mm:ss" },
    ApiRow { name: "value_format", desc: "Output encoding format for formatted callbacks (`x`/`X` timestamps supported).", ty: "Option<String>", default: "format" },
    ApiRow { name: "date_format / time_format", desc: "Panel header & spinner date/time formats (`HH:mm` hides seconds, `A hh` enables AM/PM).", ty: "String", default: "YYYY-MM-DD / HH:mm:ss" },
    ApiRow { name: "disabled_date", desc: "Predicate returning `true` for non-selectable calendar dates.", ty: "Fn(CalendarDate) -> bool", default: "None" },
    ApiRow { name: "clearable / disabled", desc: "Show `FieldClearButton` when non-empty / disable picker.", ty: "bool", default: "true / false" },
    ApiRow { name: "size / width", desc: "Control height (`Large`/`Default`/`Small`) and trigger width.", ty: "ComponentSize / f32", default: "inherited / 220|400" },
    ApiRow { name: "prefix_icon / clear_icon", desc: "Override leading calendar or trailing clear icons.", ty: "IconSource", default: "CALENDAR / CIRCLE_CLOSE_FILLED" },
    ApiRow { name: "prev_month_icon / next_month_icon / prev_year_icon / next_year_icon", desc: "Override panel header navigation arrows (`#prev-month`, etc.).", ty: "IconSource", default: "ARROW_* / D_ARROW_*" },
    ApiRow { name: "placeholder / start_placeholder / end_placeholder / range_separator", desc: "Lazy-localized trigger copy (falls back to `cx.locale().datepicker`).", ty: "Option<String>", default: "None / \"-\"" },
];

const SHORTCUT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "text", desc: "Shortcut label shown in the left sidebar.", ty: "String", default: "required" },
    ApiRow { name: "value", desc: "Dynamic closure or fixed single/range datetime value.", ty: "DateTimeShortcutValue", default: "required" },
];
