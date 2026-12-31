//! Interactive Element Plus `2.14.10` `DatePicker` documentation page.
//!
//! Mirrors all 13 official `.ref/element-plus/docs/examples/date-picker/*.vue` demos:
//! `enter-date`, `other-measurements`, `date-range`, `single-panel`, `month-range`,
//! `quarter-range`, `year-range`, `default-value`, `date-formats`, `custom-content`,
//! `default-time`, `custom-prefix-icon`, `custom-icon`.

use element_plus_rune::calendar::{CalendarDate, TimeValue};
use element_plus_rune::form::{
    DatePicker, DatePickerShortcut, DatePickerType, DatePickerValue, RadioButton, RadioGroup,
    format_date_with_value_format,
};
use element_plus_rune::icons::{BACK, CARET_LEFT, CARET_RIGHT, RIGHT};
use element_plus_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, pill_badge};

const ENTER_SIZE_KEY: &str = "ep-doc-date-picker/enter-size";
const RANGE_SIZE_KEY: &str = "ep-doc-date-picker/range-size";
const FMT_VAL1_KEY: &str = "ep-doc-date-picker/fmt-val1";
const FMT_VAL2_KEY: &str = "ep-doc-date-picker/fmt-val2";
const FMT_VAL3_KEY: &str = "ep-doc-date-picker/fmt-val3";
const DEFAULT_TIME_VAL_KEY: &str = "ep-doc-date-picker/default-time-val";

fn parse_size(s: &str) -> ComponentSize {
    match s {
        "large" => ComponentSize::Large,
        "small" => ComponentSize::Small,
        _ => ComponentSize::Default,
    }
}

fn size_key_label(sz: ComponentSize) -> &'static str {
    match sz {
        ComponentSize::Large => "large",
        ComponentSize::Default => "default",
        ComponentSize::Small => "small",
    }
}

fn size_switcher(key: &'static str, store_key: &'static str, current: ComponentSize, cx: &UiCtx) -> El {
    let st = cx.store().clone();
    let sc = cx.scope().to_owned();
    RadioGroup::new()
        .key(key)
        .model_value(size_key_label(current))
        .button(RadioButton::new("large").value("large"))
        .button(RadioButton::new("default").value("default"))
        .button(RadioButton::new("small").value("small"))
        .on_change_any(move |_, val, _| {
            st.set(&sc, store_key, val.to_owned());
        })
        .build(cx)
}

fn demo_block(title: &str, body: El, bordered_right: bool, min_w: f32, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let mut b = col()
        .grow(1.0)
        .min_w(if theme.screens().is_mobile() { 0.0 } else { min_w })
        .py(18.0)
        .px(12.0)
        .gap(12.0)
        .center()
        .child(
            text(title.to_owned())
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(body);
    if bordered_right && !theme.screens().is_mobile() {
        b = b.border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter);
    }
    b
}

/// Renders a single standalone `DatePicker` demo by `demo_id`.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "enter-date" => build_enter_date(cx),
        "other-measurements" => build_other_measurements(cx),
        "date-range" => build_date_range(cx),
        "single-panel" => build_single_panel(cx),
        "month-range" => build_month_range(cx),
        "quarter-range" => build_quarter_range(cx),
        "year-range" => build_year_range(cx),
        "default-value" => build_default_value(cx),
        "date-formats" => build_date_formats(cx),
        "custom-content" => build_custom_content(cx),
        "default-time" => build_default_time(cx),
        "custom-prefix-icon" => build_custom_prefix_icon(cx),
        "custom-icon" => build_custom_icon(cx),
        _ => return None,
    })
}

/// Renders the full interactive `DatePicker` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    let title = if is_zh {
        "DatePicker 日期选择器"
    } else {
        "DatePicker"
    };
    let subtitle = if is_zh {
        "用于选择或输入日期，对齐 Element Plus 2.14.10 的单选/多选/周/月/季/年、范围选择、单面板、快捷选项、禁用日期、格式化、自定义内容与图标插槽。"
    } else {
        "Use Date Picker for date input, matching Element Plus 2.14.10 single/multi dates, week/month/quarter/year modes, linked/unlinked/single-panel ranges, shortcuts, disabled dates, formats, custom cells, and icon slots."
    };

    let header = col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(title)
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(pill_badge(
                            if is_zh { "表单组件" } else { "Form" },
                            theme.fill_color_light,
                            theme.text_color_regular,
                            Some(theme.border_color_lighter),
                            cx,
                        ))
                        .child(pill_badge(
                            "Wave 5",
                            theme.success.light_9,
                            theme.success.base,
                            Some(theme.success.light_5),
                            cx,
                        )),
                ),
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
        );

    col()
        .key("ep-doc-date-picker")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header)
        .child(demo_card(
            "dp-demo-enter-date",
            if is_zh { "选择某一天 (enter-date)" } else { "Enter Date" },
            "Basic date picker with size selector, shortcuts sidebar, and disabled future dates.",
            build_enter_date(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-other-measurements",
            if is_zh { "其他日期单位 (other-measurements)" } else { "Other measurements" },
            "Pick week, year, month, quarter, or multiple dates, years, months, and quarters.",
            build_other_measurements(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-date-range",
            if is_zh { "选择一段时间 (date-range)" } else { "Date Range" },
            "Dual-panel date range picker with linked default, unlink_panels, shortcuts, and sizes.",
            build_date_range(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-single-panel",
            if is_zh { "单面板范围选择 (single-panel)" } else { "Single panel" },
            "Render range pickers inside a compact single panel.",
            build_single_panel(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-month-range",
            if is_zh { "选择月份范围 (month-range)" } else { "Month Range" },
            "Dual-panel month range picker with linked and unlinked shortcut presets.",
            build_month_range(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-quarter-range",
            if is_zh { "选择季度范围 (quarter-range)" } else { "Quarter Range" },
            "Dual-panel quarter range picker with linked and unlinked shortcut presets.",
            build_quarter_range(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-year-range",
            if is_zh { "选择年份范围 (year-range)" } else { "Year Range" },
            "Dual-panel year range picker with linked and unlinked shortcut presets.",
            build_year_range(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-default-value",
            if is_zh { "默认显示日期 (default-value)" } else { "Default Value" },
            "Open empty pickers directly on a configured anchor date or month pair.",
            build_default_value(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-date-formats",
            if is_zh { "日期格式 (date-formats)" } else { "Date Formats" },
            "Separate display `format` from emitted `value_format`, including Unix ms timestamp `x`.",
            build_date_formats(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-custom-content",
            if is_zh { "自定义内容 (custom-content)" } else { "Custom content" },
            "Customize day, month, year, and quarter cells via `cell_renderer`.",
            build_custom_content(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-default-time",
            if is_zh { "开始与结束日期的默认时间 (default-time)" } else { "Default time" },
            "Apply `00:00:00` and `23:59:59` default times to formatted range outputs.",
            build_default_time(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-custom-prefix-icon",
            if is_zh { "自定义前缀图标 (custom-prefix-icon)" } else { "Custom prefix icon" },
            "Replace the leading calendar glyph with custom prefix content.",
            build_custom_prefix_icon(cx),
            cx,
        ))
        .child(demo_card(
            "dp-demo-custom-icon",
            if is_zh { "自定义切换图标 (custom-icon)" } else { "Custom icon" },
            "Override previous/next month and year header navigation icons.",
            build_custom_icon(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "DatePicker 属性" } else { "DatePicker Attributes" },
            DATE_PICKER_API_ROWS,
            cx,
        ))
}

fn build_enter_date(cx: &UiCtx) -> El {
    let sz = cx
        .store()
        .get::<String>(cx.scope(), ENTER_SIZE_KEY)
        .map(|s| parse_size(&s))
        .unwrap_or(ComponentSize::Default);

    let shortcuts = vec![
        DatePickerShortcut::single_fn("Today", CalendarDate::today),
        DatePickerShortcut::single_fn("Yesterday", || CalendarDate::today().add_days(-1)),
        DatePickerShortcut::single_fn("A week ago", || CalendarDate::today().add_days(-7)),
    ];

    col()
        .w_full()
        .gap(12.0)
        .child(size_switcher("dp-enter-size", ENTER_SIZE_KEY, sz, cx))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .child(demo_block(
                    "Default",
                    DatePicker::new("dp-enter-default")
                        .size(sz)
                        .placeholder("Pick a day")
                        .build(cx),
                    true,
                    260.0,
                    cx,
                ))
                .child(demo_block(
                    "Picker with quick options",
                    DatePicker::new("dp-enter-shortcuts")
                        .size(sz)
                        .placeholder("Pick a day")
                        .disabled_date(|d| d > CalendarDate::today())
                        .shortcuts(shortcuts)
                        .build(cx),
                    false,
                    260.0,
                    cx,
                )),
        )
}

fn build_other_measurements(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let stacked = |title: &str, el: El| {
        col()
            .w_full()
            .py(14.0)
            .px(12.0)
            .gap(10.0)
            .center()
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                text(title.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            )
            .child(el)
    };

    let left_col = col()
        .grow(1.0)
        .min_w(if theme.screens().is_mobile() { 0.0 } else { 260.0 })
        .border_sides(
            if theme.screens().is_mobile() {
                [0.0; 4]
            } else {
                [0.0, 1.0, 0.0, 0.0]
            },
            theme.border_color_lighter,
        )
        .child(stacked(
            "Week",
            DatePicker::new("dp-meas-week")
                .picker_type(DatePickerType::Week)
                .format("[Week] ww")
                .placeholder("Pick a week")
                .build(cx),
        ))
        .child(stacked(
            "Year",
            DatePicker::new("dp-meas-year")
                .picker_type(DatePickerType::Year)
                .placeholder("Pick a year")
                .build(cx),
        ))
        .child(stacked(
            "Month",
            DatePicker::new("dp-meas-month")
                .picker_type(DatePickerType::Month)
                .placeholder("Pick a month")
                .build(cx),
        ))
        .child(stacked(
            "Quarter",
            DatePicker::new("dp-meas-quarter")
                .picker_type(DatePickerType::Quarter)
                .placeholder("Pick a quarter")
                .build(cx),
        ));

    let right_col = col()
        .grow(1.0)
        .min_w(if theme.screens().is_mobile() { 0.0 } else { 260.0 })
        .child(stacked(
            "Dates",
            DatePicker::new("dp-meas-dates")
                .picker_type(DatePickerType::Dates)
                .placeholder("Pick one or more dates")
                .build(cx),
        ))
        .child(stacked(
            "Years",
            DatePicker::new("dp-meas-years")
                .picker_type(DatePickerType::Years)
                .placeholder("Pick one or more years")
                .build(cx),
        ))
        .child(stacked(
            "Months",
            DatePicker::new("dp-meas-months")
                .picker_type(DatePickerType::Months)
                .placeholder("Pick one or more months")
                .build(cx),
        ))
        .child(stacked(
            "Quarters",
            DatePicker::new("dp-meas-quarters")
                .picker_type(DatePickerType::Quarters)
                .placeholder("Pick one or more quarters")
                .build(cx),
        ));

    row().w_full().flex_wrap().child(left_col).child(right_col)
}

fn build_date_range(cx: &UiCtx) -> El {
    let sz = cx
        .store()
        .get::<String>(cx.scope(), RANGE_SIZE_KEY)
        .map(|s| parse_size(&s))
        .unwrap_or(ComponentSize::Default);

    let shortcuts = vec![
        DatePickerShortcut::range_fn("Last week", || {
            let end = CalendarDate::today();
            (end.add_days(-7), end)
        }),
        DatePickerShortcut::range_fn("Last month", || {
            let end = CalendarDate::today();
            (end.add_days(-30), end)
        }),
        DatePickerShortcut::range_fn("Last 3 months", || {
            let end = CalendarDate::today();
            (end.add_days(-90), end)
        }),
    ];

    col()
        .w_full()
        .gap(12.0)
        .child(size_switcher("dp-range-size", RANGE_SIZE_KEY, sz, cx))
        .child(
            row()
                .w_full()
                .flex_wrap()
                .child(demo_block(
                    "Default",
                    DatePicker::new("dp-range-default")
                        .picker_type(DatePickerType::DateRange)
                        .size(sz)
                        .range_separator("To")
                        .start_placeholder("Start date")
                        .end_placeholder("End date")
                        .build(cx),
                    true,
                    360.0,
                    cx,
                ))
                .child(demo_block(
                    "With quick options",
                    DatePicker::new("dp-range-shortcuts")
                        .picker_type(DatePickerType::DateRange)
                        .size(sz)
                        .unlink_panels(true)
                        .range_separator("To")
                        .start_placeholder("Start date")
                        .end_placeholder("End date")
                        .shortcuts(shortcuts)
                        .build(cx),
                    false,
                    360.0,
                    cx,
                )),
        )
}

fn build_single_panel(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "date range",
            DatePicker::new("dp-sp-date")
                .picker_type(DatePickerType::DateRange)
                .single_panel(true)
                .width(280.0)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "month range",
            DatePicker::new("dp-sp-month")
                .picker_type(DatePickerType::MonthRange)
                .single_panel(true)
                .width(280.0)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "year range",
            DatePicker::new("dp-sp-year")
                .picker_type(DatePickerType::YearRange)
                .single_panel(true)
                .width(280.0)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "quarter range",
            DatePicker::new("dp-sp-quarter")
                .picker_type(DatePickerType::QuarterRange)
                .single_panel(true)
                .width(280.0)
                .build(cx),
            false,
            290.0,
            cx,
        ))
}

fn build_month_range(cx: &UiCtx) -> El {
    let shortcuts = vec![
        DatePickerShortcut::range_fn("This month", || {
            let now = CalendarDate::today();
            (now, now)
        }),
        DatePickerShortcut::range_fn("This year", || {
            let now = CalendarDate::today();
            (CalendarDate::new(now.year, 1, 1), now)
        }),
        DatePickerShortcut::range_fn("Last 6 months", || {
            let now = CalendarDate::today();
            (now.add_months(-6), now)
        }),
    ];

    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "Default",
            DatePicker::new("dp-mrange-default")
                .picker_type(DatePickerType::MonthRange)
                .range_separator("To")
                .start_placeholder("Start month")
                .end_placeholder("End month")
                .build(cx),
            true,
            310.0,
            cx,
        ))
        .child(demo_block(
            "With quick options",
            DatePicker::new("dp-mrange-shortcuts")
                .picker_type(DatePickerType::MonthRange)
                .unlink_panels(true)
                .range_separator("To")
                .start_placeholder("Start month")
                .end_placeholder("End month")
                .shortcuts(shortcuts)
                .build(cx),
            false,
            310.0,
            cx,
        ))
}

fn build_quarter_range(cx: &UiCtx) -> El {
    let shortcuts = vec![
        DatePickerShortcut::range_fn("This quarter", || {
            let now = CalendarDate::today();
            let qm = (now.quarter().saturating_sub(1)) * 3 + 1;
            (CalendarDate::new(now.year, qm, 1), now)
        }),
        DatePickerShortcut::range_fn("Last 4 quarters", || {
            let now = CalendarDate::today();
            (now.add_months(-12), now)
        }),
        DatePickerShortcut::range_fn("Next 8 quarters", || {
            let now = CalendarDate::today();
            (now, now.add_months(24))
        }),
    ];

    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "Default",
            DatePicker::new("dp-qrange-default")
                .picker_type(DatePickerType::QuarterRange)
                .range_separator("To")
                .start_placeholder("Start quarter")
                .end_placeholder("End quarter")
                .build(cx),
            true,
            310.0,
            cx,
        ))
        .child(demo_block(
            "With quick options",
            DatePicker::new("dp-qrange-shortcuts")
                .picker_type(DatePickerType::QuarterRange)
                .unlink_panels(true)
                .range_separator("To")
                .start_placeholder("Start quarter")
                .end_placeholder("End quarter")
                .shortcuts(shortcuts)
                .build(cx),
            false,
            310.0,
            cx,
        ))
}

fn build_year_range(cx: &UiCtx) -> El {
    let shortcuts = vec![
        DatePickerShortcut::range_fn("This Year", || {
            let now = CalendarDate::today();
            (now, now)
        }),
        DatePickerShortcut::range_fn("Last 10 years", || {
            let now = CalendarDate::today();
            (now.add_years(-10), now)
        }),
        DatePickerShortcut::range_fn("Next 50 years", || {
            let now = CalendarDate::today();
            (now, now.add_years(50))
        }),
    ];

    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "Default",
            DatePicker::new("dp-yrange-default")
                .picker_type(DatePickerType::YearRange)
                .range_separator("To")
                .start_placeholder("Start Year")
                .end_placeholder("End Year")
                .build(cx),
            true,
            310.0,
            cx,
        ))
        .child(demo_block(
            "With quick options",
            DatePicker::new("dp-yrange-shortcuts")
                .picker_type(DatePickerType::YearRange)
                .unlink_panels(true)
                .range_separator("To")
                .start_placeholder("Start Year")
                .end_placeholder("End Year")
                .shortcuts(shortcuts)
                .build(cx),
            false,
            310.0,
            cx,
        ))
}

fn build_default_value(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "date",
            DatePicker::new("dp-dv-date")
                .placeholder("Pick a date")
                .default_value(CalendarDate::new(2010, 10, 1))
                .build(cx),
            true,
            260.0,
            cx,
        ))
        .child(demo_block(
            "daterange",
            DatePicker::new("dp-dv-range")
                .picker_type(DatePickerType::DateRange)
                .start_placeholder("Start Date")
                .end_placeholder("End Date")
                .default_value_pair(
                    CalendarDate::new(2010, 10, 1),
                    CalendarDate::new(2010, 11, 1),
                )
                .build(cx),
            false,
            360.0,
            cx,
        ))
}

fn build_date_formats(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let v1 = store.get::<String>(&scope, FMT_VAL1_KEY).unwrap_or_default();
    let v2 = store.get::<String>(&scope, FMT_VAL2_KEY).unwrap_or_default();
    let v3 = store.get::<String>(&scope, FMT_VAL3_KEY).unwrap_or_default();

    let st1 = store.clone();
    let sc1 = scope.clone();
    let st2 = store.clone();
    let sc2 = scope.clone();
    let st3 = store;
    let sc3 = scope;

    let fmt_block = |title: &str, value_str: &str, picker: El, br: bool| {
        demo_block(
            title,
            col()
                .gap(8.0)
                .center()
                .child(
                    text(format!("Value: {value_str}"))
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.text_color_secondary),
                )
                .child(picker),
            br,
            260.0,
            cx,
        )
    };

    row()
        .w_full()
        .flex_wrap()
        .child(fmt_block(
            "Emits Date object",
            &v1,
            DatePicker::new("dp-fmt-date")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD")
                .on_change_any(move |v, _| {
                    let s = match v {
                        Some(DatePickerValue::Single(d)) => d.format_iso(),
                        _ => String::new(),
                    };
                    st1.set(&sc1, FMT_VAL1_KEY, s);
                })
                .build(cx),
            true,
        ))
        .child(fmt_block(
            "Use value-format",
            &v2,
            DatePicker::new("dp-fmt-str")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD")
                .value_format("YYYY-MM-DD")
                .on_change_any(move |v, _| {
                    let s = match v {
                        Some(DatePickerValue::Single(d)) => {
                            format_date_with_value_format(*d, "YYYY-MM-DD", None)
                        }
                        _ => String::new(),
                    };
                    st2.set(&sc2, FMT_VAL2_KEY, s);
                })
                .build(cx),
            true,
        ))
        .child(fmt_block(
            "Timestamp",
            &v3,
            DatePicker::new("dp-fmt-ts")
                .placeholder("Pick a Date")
                .format("YYYY/MM/DD")
                .value_format("x")
                .on_change_any(move |v, _| {
                    let s = match v {
                        Some(DatePickerValue::Single(d)) => {
                            format_date_with_value_format(*d, "x", None)
                        }
                        _ => String::new(),
                    };
                    st3.set(&sc3, FMT_VAL3_KEY, s);
                })
                .build(cx),
            false,
        ))
}

fn build_custom_content(cx: &UiCtx) -> El {
    const HOLIDAYS: &[CalendarDate] = &[
        CalendarDate::new(2021, 10, 1),
        CalendarDate::new(2021, 10, 2),
        CalendarDate::new(2021, 10, 3),
        CalendarDate::new(2021, 10, 4),
        CalendarDate::new(2021, 10, 5),
        CalendarDate::new(2021, 10, 6),
        CalendarDate::new(2021, 10, 7),
    ];

    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .child(
            DatePicker::new("dp-custom-date")
                .default_date(CalendarDate::new(2021, 10, 29))
                .placeholder("Pick a day")
                .format("YYYY/MM/DD")
                .value_format("YYYY-MM-DD")
                .cell_renderer(|icx, cell| {
                    let th = icx.theme();
                    let holiday = HOLIDAYS.contains(&cell.date);
                    let fg = if cell.is_current {
                        Color::WHITE
                    } else if cell.is_prev_month || cell.is_next_month {
                        th.text_color_placeholder
                    } else {
                        th.text_color_regular
                    };
                    col()
                        .size(30.0, 30.0)
                        .center()
                        .gap(1.0)
                        .child(
                            el().size(24.0, 24.0)
                                .radius(12.0)
                                .fill(if cell.is_current {
                                    hex(0x626AEF)
                                } else {
                                    Color::TRANSPARENT
                                })
                                .center()
                                .child(
                                    text(cell.text.clone())
                                        .font(th.font_tabular(th.font_size_extra_small))
                                        .color(fg),
                                ),
                        )
                        .child(
                            el().size(5.0, 5.0)
                                .radius(2.5)
                                .fill(if holiday {
                                    th.danger.base
                                } else {
                                    Color::TRANSPARENT
                                }),
                        )
                })
                .build(cx),
        )
        .child(
            DatePicker::new("dp-custom-month")
                .picker_type(DatePickerType::Month)
                .placeholder("Pick a month")
                .cell_renderer(|icx, cell| {
                    let th = icx.theme();
                    el().size(54.0, 36.0)
                        .radius(18.0)
                        .fill(if cell.is_current {
                            th.primary.base
                        } else {
                            Color::TRANSPARENT
                        })
                        .center()
                        .child(
                            text(format!("{}期", cell.index + 1))
                                .font(th.font_tabular(th.font_size_extra_small))
                                .color(if cell.is_current {
                                    Color::WHITE
                                } else {
                                    th.text_color_regular
                                }),
                        )
                })
                .build(cx),
        )
        .child(
            DatePicker::new("dp-custom-year")
                .picker_type(DatePickerType::Year)
                .placeholder("Pick a year")
                .cell_renderer(|icx, cell| {
                    let th = icx.theme();
                    el().size(60.0, 36.0)
                        .radius(18.0)
                        .fill(if cell.is_current {
                            th.primary.base
                        } else {
                            Color::TRANSPARENT
                        })
                        .center()
                        .child(
                            text(format!("{}y", cell.date.year + 1))
                                .font(th.font_tabular(th.font_size_extra_small))
                                .color(if cell.is_current {
                                    Color::WHITE
                                } else {
                                    th.text_color_regular
                                }),
                        )
                })
                .build(cx),
        )
        .child(
            DatePicker::new("dp-custom-quarter")
                .picker_type(DatePickerType::Quarter)
                .placeholder("Pick a quarter")
                .cell_renderer(|icx, cell| {
                    let th = icx.theme();
                    el().size(48.0, 36.0)
                        .radius(18.0)
                        .fill(if cell.is_current {
                            th.primary.base
                        } else {
                            Color::TRANSPARENT
                        })
                        .center()
                        .child(
                            text(format!("Q{}", cell.index + 1))
                                .font(th.font_tabular(th.font_size_extra_small))
                                .color(if cell.is_current {
                                    Color::WHITE
                                } else {
                                    th.text_color_regular
                                }),
                        )
                })
                .build(cx),
        )
}

fn build_default_time(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let val_str = store
        .get::<String>(&scope, DEFAULT_TIME_VAL_KEY)
        .unwrap_or_default();
    let st_c = store;
    let sc_c = scope;
    let dt_pair = (TimeValue::new(0, 0, 0), TimeValue::new(23, 59, 59));

    col()
        .w_full()
        .py(18.0)
        .gap(12.0)
        .center()
        .child(
            text(format!("Component value: {val_str}"))
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.text_color_secondary),
        )
        .child(
            DatePicker::new("dp-default-time")
                .picker_type(DatePickerType::DateRange)
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .value_format("YYYY-MM-DD HH:mm:ss")
                .default_time_pair(dt_pair.0, dt_pair.1)
                .on_change_any(move |v, _| {
                    let s = v
                        .map(|val| {
                            val.format_with(
                                "YYYY-MM-DD HH:mm:ss",
                                Some((dt_pair.0, Some(dt_pair.1))),
                            )
                        })
                        .unwrap_or_default();
                    st_c.set(&sc_c, DEFAULT_TIME_VAL_KEY, s);
                })
                .build(cx),
        )
}

fn build_custom_prefix_icon(cx: &UiCtx) -> El {
    let theme = cx.theme();
    demo_block(
        "set prefix-icon",
        DatePicker::new("dp-custom-prefix")
            .placeholder("Pick a day")
            .prefix(
                text("pre")
                    .font(TextStyle::new(theme.font_size_extra_small, 500.0).lh(16.0))
                    .color(theme.text_color_secondary),
            )
            .build(cx),
        false,
        260.0,
        cx,
    )
}

fn build_custom_icon(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .child(demo_block(
            "date",
            DatePicker::new("dp-icon-date")
                .placeholder("Pick a day")
                .format("YYYY/MM/DD")
                .value_format("YYYY-MM-DD")
                .prev_month_icon(&CARET_LEFT)
                .next_month_icon(&CARET_RIGHT)
                .prev_year_icon(&BACK)
                .next_year_icon(&RIGHT)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "date range",
            DatePicker::new("dp-icon-daterange")
                .picker_type(DatePickerType::DateRange)
                .unlink_panels(true)
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .format("YYYY/MM/DD")
                .value_format("YYYY-MM-DD")
                .prev_month_icon(&CARET_LEFT)
                .next_month_icon(&CARET_RIGHT)
                .prev_year_icon(&BACK)
                .next_year_icon(&RIGHT)
                .build(cx),
            false,
            340.0,
            cx,
        ))
        .child(demo_block(
            "month range",
            DatePicker::new("dp-icon-monthrange")
                .picker_type(DatePickerType::MonthRange)
                .unlink_panels(true)
                .start_placeholder("Start date")
                .end_placeholder("End date")
                .format("YYYY/MM/DD")
                .value_format("YYYY-MM-DD")
                .prev_month_icon(&CARET_LEFT)
                .next_month_icon(&CARET_RIGHT)
                .prev_year_icon(&BACK)
                .next_year_icon(&RIGHT)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "year range",
            DatePicker::new("dp-icon-yearrange")
                .picker_type(DatePickerType::YearRange)
                .range_separator("To")
                .start_placeholder("Start Year")
                .end_placeholder("End Year")
                .prev_year_icon(&BACK)
                .next_year_icon(&RIGHT)
                .build(cx),
            true,
            290.0,
            cx,
        ))
        .child(demo_block(
            "quarter range",
            DatePicker::new("dp-icon-quarterrange")
                .picker_type(DatePickerType::QuarterRange)
                .range_separator("To")
                .start_placeholder("Start quarter")
                .end_placeholder("End quarter")
                .prev_year_icon(&BACK)
                .next_year_icon(&RIGHT)
                .build(cx),
            false,
            290.0,
            cx,
        ))
}

const DATE_PICKER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "picker_type", desc: "Mode: Date, Dates, Week, Month, Months, Quarter, Quarters, Year, Years, DateRange, MonthRange, QuarterRange, YearRange.", ty: "DatePickerType", default: "Date" },
    ApiRow { name: "value / value_opt / date / range", desc: "Controlled selected value(s).", ty: "DatePickerValue", default: "None" },
    ApiRow { name: "default_model_value / default_date / default_range", desc: "Initial uncontrolled value stored in WidgetStore.", ty: "DatePickerValue", default: "None" },
    ApiRow { name: "default_value / default_value_pair", desc: "Calendar anchor date(s) opened when value is empty.", ty: "CalendarDate", default: "today" },
    ApiRow { name: "default_time / default_time_pair", desc: "Default time(s) applied when formatting with time tokens or timestamps.", ty: "TimeValue", default: "00:00:00" },
    ApiRow { name: "format / value_format", desc: "Display format and emitted value format (dayjs tokens or x / X timestamp).", ty: "Option<String>", default: "type default" },
    ApiRow { name: "placeholder / start_placeholder / end_placeholder", desc: "Lazy localized placeholder text (fallback: cx.locale().datepicker).", ty: "Option<String>", default: "None" },
    ApiRow { name: "range_separator", desc: "Separator text rendered between range start and end values.", ty: "Option<String>", default: "\"-\"" },
    ApiRow { name: "shortcuts / shortcut", desc: "Quick selection sidebar presets for single or range values.", ty: "Vec<DatePickerShortcut>", default: "[]" },
    ApiRow { name: "disabled_date", desc: "Predicate disabling individual calendar cells.", ty: "Fn(CalendarDate) -> bool", default: "None" },
    ApiRow { name: "clearable", desc: "Display FieldClearButton when a value is selected.", ty: "bool", default: "true" },
    ApiRow { name: "disabled / readonly / editable", desc: "Interaction flags controlling editing and popup opening.", ty: "bool", default: "false / false / true" },
    ApiRow { name: "size", desc: "Control height: Large (40px), Default (32px), Small (24px).", ty: "ComponentSize", default: "inherited" },
    ApiRow { name: "unlink_panels", desc: "Decouple left and right panel navigation in range mode.", ty: "bool", default: "false" },
    ApiRow { name: "single_panel", desc: "Render range pickers inside a single 322px panel.", ty: "bool", default: "false" },
    ApiRow { name: "prefix_icon / prefix / clear_icon", desc: "Customize trigger prefix glyph/slot and clear button icon.", ty: "IconSource / El", default: "CALENDAR / CIRCLE_CLOSE_FILLED" },
    ApiRow { name: "prev_year_icon / next_year_icon / prev_month_icon / next_month_icon", desc: "Customize panel header navigation icons.", ty: "IconSource", default: "DArrow / Arrow" },
    ApiRow { name: "cell_renderer", desc: "Custom cell content renderer matching Element Plus #default=\"cell\".", ty: "Fn(&UiCtx, &DatePickerCellInfo) -> El", default: "None" },
];
