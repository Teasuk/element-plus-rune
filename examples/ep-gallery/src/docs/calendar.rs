//! Interactive Element Plus `2.14.10` `Calendar` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/calendar/{basic,customize,range,header,controller-type}.vue`.

use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonGroup};
use element_plus_rune::calendar::CalendarDate;
use element_plus_rune::data::calendar::{
    Calendar, CalendarControllerType, CalendarDateType,
};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::find_route;

const STORE_CONTROLLER_TYPE: &str = "ep-doc-calendar-controller-type";

/// Renders an individual `Calendar` demo by official Element Plus example ID.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "customize" => build_customize(cx),
        "range" => build_range(cx),
        "header" => build_header(cx),
        "controller-type" => build_controller_type(cx),
        _ => return None,
    })
}

/// Renders the full `Calendar` documentation page.
pub fn page(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "显示日期的交互式日历，完整对齐 Element Plus 2.14.10 的基础用法、自定义内容、范围、自定义头部、Select/Button 控制器与本地化周起始规则。"
    } else {
        "Display dates interactively, matching Element Plus 2.14.10 basic usage, custom date cells, bounded ranges, custom headers, Select/Button controllers, and locale-aware week ordering."
    };

    let header_el = match find_route("calendar") {
        Some(route) => doc_header(route, subtitle, cx),
        None => {
            let theme = cx.theme();
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh { "Calendar 日历" } else { "Calendar" })
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true),
                )
                .child(
                    text(subtitle)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_base())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true),
                )
        }
    };

    col()
        .key("ep-doc-calendar")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(header_el)
        .child(demo_card(
            "cal-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic" },
            "Interactive month grid with Previous Month, Today, and Next Month controls.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "cal-demo-customize",
            if is_zh { "自定义内容 (customize)" } else { "Custom Content" },
            "Customize every cell via `date_cell` to render MM-DD and highlight the selected day.",
            build_customize(cx),
            cx,
        ))
        .child(demo_card(
            "cal-demo-range",
            if is_zh { "范围 (range)" } else { "Range" },
            "Bounded calendar spanning March 4–24, 2019 (aligned to locale week start/end).",
            build_range(cx),
            cx,
        ))
        .child(demo_card(
            "cal-demo-header",
            if is_zh { "自定义头部 (header)" } else { "Custom Header" },
            "Replace the default header via `header` slot with year/month/today navigation buttons.",
            build_header(cx),
            cx,
        ))
        .child(demo_card(
            "cal-demo-controller-type",
            if is_zh { "控制器类型 (controller-type)" } else { "Controller Type" },
            "Switch interactively between `Select` (year/month dropdowns) and `Button` header controls.",
            build_controller_type(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Calendar 属性" } else { "Calendar Attributes" },
            CALENDAR_API_ROWS,
            cx,
        ))
}

fn build_basic(cx: &UiCtx) -> El {
    let today = CalendarDate::today();
    Calendar::new()
        .key("cal-basic")
        .default_value(today)
        .build(cx)
}

fn build_customize(cx: &UiCtx) -> El {
    Calendar::new()
        .key("cal-customize")
        .date_cell(Rc::new(|data, inner_cx| {
            let theme = inner_cx.theme();
            let short = if data.day.len() >= 10 {
                &data.day[5..10]
            } else {
                &data.day
            };
            let label = if data.is_selected {
                format!("{short} ✔️")
            } else {
                short.to_owned()
            };
            let fg = if data.is_selected {
                hex(0x1989FA)
            } else if data.is_today {
                theme.primary.base
            } else {
                theme.text_color_primary
            };
            text(label)
                .font(
                    theme
                        .font_tabular(theme.font_size_base)
                        .lh((theme.font_size_base * 1.5).round()),
                )
                .color(fg)
        }))
        .build(cx)
}

fn build_range(cx: &UiCtx) -> El {
    Calendar::new()
        .key("cal-range")
        .range(CalendarDate::new(2019, 3, 4), CalendarDate::new(2019, 3, 24))
        .build(cx)
}

fn build_header(cx: &UiCtx) -> El {
    let today = CalendarDate::today();
    Calendar::new()
        .key("cal-header")
        .default_value(today)
        .header(Rc::new(|hctx, inner_cx| {
            let theme = inner_cx.theme();
            let dp = &inner_cx.locale().datepicker;
            let is_zh = element_plus_rune::locale::is_zh_cn_tag(inner_cx.locale().lang_tag());
            let actions = [
                ("prev-year", CalendarDateType::PrevYear, dp.prev_year.as_str()),
                ("prev-month", CalendarDateType::PrevMonth, dp.prev_month.as_str()),
                ("today", CalendarDateType::Today, dp.today.as_str()),
                ("next-month", CalendarDateType::NextMonth, dp.next_month.as_str()),
                ("next-year", CalendarDateType::NextYear, dp.next_year.as_str()),
            ];

            let mut grp = ButtonGroup::new()
                .key("cal-hdr-btn-grp")
                .size(ComponentSize::Small);
            for (id, action, lbl) in actions {
                grp = grp.button(
                    Button::new(lbl)
                        .key(format!("cal-hdr-{id}"))
                        .size(ComponentSize::Small)
                        .on_press_handler(hctx.select_date_handler(action)),
                );
            }

            row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(if is_zh { "自定义头部内容" } else { "Custom header content" })
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                )
                .child(
                    text(hctx.date.clone())
                        .font(theme.font_tabular(theme.font_size_base))
                        .color(theme.text_color_regular),
                )
                .child(grp.build(inner_cx))
        }))
        .build(cx)
}

fn build_controller_type(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let is_select = store.get_or_insert_with(&scope, STORE_CONTROLLER_TYPE, || true);
    let controller_type = if is_select {
        CalendarControllerType::Select
    } else {
        CalendarControllerType::Button
    };

    let st_sel = store.clone();
    let sc_sel = scope.clone();
    let st_btn = store;
    let sc_btn = scope;

    let switcher = ButtonGroup::new()
        .key("cal-ctrl-switcher")
        .size(ComponentSize::Small)
        .button(
            Button::new("select")
                .key("cal-ctrl-opt-select")
                .size(ComponentSize::Small)
                .primary()
                .plain(!is_select)
                .on_press_any(move |_| st_sel.set(&sc_sel, STORE_CONTROLLER_TYPE, true)),
        )
        .button(
            Button::new("button")
                .key("cal-ctrl-opt-button")
                .size(ComponentSize::Small)
                .primary()
                .plain(is_select)
                .on_press_any(move |_| st_btn.set(&sc_btn, STORE_CONTROLLER_TYPE, false)),
        )
        .build(cx);

    let today = CalendarDate::today();
    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(switcher)
        .child(
            Calendar::new()
                .key("cal-controller-type")
                .default_value(today)
                .controller_type(controller_type)
                .build(cx),
        )
}

const CALENDAR_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "model_value", desc: "Controlled selected date (`CalendarDate`)", ty: "Option<CalendarDate>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial selected date when uncontrolled", ty: "Option<CalendarDate>", default: "None" },
    ApiRow { name: "range", desc: "Bounded date range (max 2 consecutive months)", ty: "Option<(CalendarDate, CalendarDate)>", default: "None" },
    ApiRow { name: "controller_type", desc: "Header controller style (`Button` or `Select`)", ty: "CalendarControllerType", default: "Button" },
    ApiRow { name: "formatter", desc: "Custom label formatter for `Select` controller options", ty: "Option<CalendarFormatterFn>", default: "None" },
    ApiRow { name: "header", desc: "Custom header slot renderer receiving `CalendarHeaderCtx`", ty: "Option<CalendarHeaderFn>", default: "None" },
    ApiRow { name: "date_cell", desc: "Custom day cell slot renderer receiving `CalendarDateCellData`", ty: "Option<CalendarCellFn>", default: "None" },
    ApiRow { name: "cell_height", desc: "Day cell height in logical pixels", ty: "f32", default: "85.0" },
    ApiRow { name: "today", desc: "Optional override for current date (deterministic testing)", ty: "Option<CalendarDate>", default: "CalendarDate::today()" },
    ApiRow { name: "on_change", desc: "State-erased callback fired when date changes", ty: "Option<CalendarChangeFn>", default: "None" },
];
