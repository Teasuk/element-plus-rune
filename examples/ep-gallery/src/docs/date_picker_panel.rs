//! Interactive Element Plus `2.14.10` `DatePickerPanel` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/date-picker-panel/{basic,all-types,border,disabled}.vue`.

use element_plus_rune::data::card::Card;
use element_plus_rune::form::date_picker_panel::{
    DatePickerPanel, DatePickerPanelType, DatePickerPanelValue,
};
use element_plus_rune::form::select::{Select, SelectOption};
use element_plus_rune::form::switch::Switch;
use element_plus_rune::others::divider::{Divider, DividerDirection};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

#[derive(Clone, Debug, PartialEq, Eq)]
struct DemoTypeState(String);

#[derive(Clone, Debug, PartialEq, Eq)]
struct DemoDisabledState(bool);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DemoValueState(DatePickerPanelValue);

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "独立日期选择器面板，支持单选、多选、周/月/季度/年份、日期时间与范围选择，对齐 Element Plus 2.14.10。"
    } else {
        "Standalone date picker panel supporting single, multiple, week, month, quarter, year, datetime, and range selection modes matching Element Plus 2.14.10."
    };

    col()
        .key("ep-doc-date-picker-panel")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "date-picker-panel-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Standalone inline DatePickerPanel with default bordered surface and locale-aware weekday headers.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "date-picker-panel-demo-all-types",
            if is_zh { "全部类型 (all-types)" } else { "All types" },
            "Switch dynamically across all 15 Element Plus DatePickerPanel modes: year, years, month, months, date, dates, week, quarter, quarters, quarterrange, datetime, datetimerange, daterange, monthrange, and yearrange.",
            build_all_types(cx),
            cx,
        ))
        .child(demo_card(
            "date-picker-panel-demo-border",
            if is_zh { "无边框 (border)" } else { "No border" },
            "Compare a borderless DatePickerPanel placed directly on the page surface versus embedded inside a Card container with shared selection.",
            build_border(cx),
            cx,
        ))
        .child(demo_card(
            "date-picker-panel-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Toggle the Switch to enable or disable panel navigation and cell selection.",
            build_disabled(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "DatePickerPanel 属性"
            } else {
                "DatePickerPanel Attributes"
            },
            DATE_PICKER_PANEL_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "all-types" => build_all_types(cx),
        "border" => build_border(cx),
        "disabled" => build_disabled(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let val_key = "dpp-doc-basic-val";
    let current = store
        .get::<DemoValueState>(&scope, val_key)
        .unwrap_or_default()
        .0;
    let summary = if current.is_empty() {
        "No date selected".to_owned()
    } else {
        current.format_summary()
    };

    col()
        .w_full()
        .min_w(0.0)
        .center()
        .gap(12.0)
        .child(
            DatePickerPanel::new()
                .key("dpp-doc-basic")
                .value(current)
                .on_change_any({
                    let st = store.clone();
                    let sc = scope.clone();
                    move |v, _| {
                        st.set(&sc, val_key, DemoValueState(v.clone()));
                    }
                })
                .build(cx),
        )
        .child(
            text(summary)
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.text_color_secondary)
                .selectable(true),
        )
}

fn build_all_types(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let type_key = "dpp-doc-all-types-kind";
    let val_key = "dpp-doc-all-types-val";

    let active_str = store
        .get_or_insert_with(&scope, type_key, || DemoTypeState("date".to_owned()))
        .0;
    let active_type = DatePickerPanelType::from_str_name(&active_str).unwrap_or_default();
    let current = store
        .get::<DemoValueState>(&scope, val_key)
        .unwrap_or_default()
        .0;

    let options = DatePickerPanelType::all()
        .iter()
        .map(|ty| SelectOption::label(ty.as_str()));

    col()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(16.0)
                .child(
                    col()
                        .w(180.0)
                        .gap(4.0)
                        .child(
                            text("Type:")
                                .font(theme.font_sm())
                                .color(theme.text_color_regular),
                        )
                        .child(
                            Select::new("dpp-doc-type-select")
                                .value(active_type.as_str())
                                .options(options)
                                .on_change_any({
                                    let st = store.clone();
                                    let sc = scope.clone();
                                    move |selected, _| {
                                        st.set(&sc, type_key, DemoTypeState(selected.to_owned()));
                                        st.set(&sc, val_key, DemoValueState::default());
                                    }
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(Divider::new().margin(12.0).build(cx))
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .center()
                .child(
                    DatePickerPanel::new()
                        .key(format!("dpp-doc-all-types-{}", active_type.as_str()))
                        .panel_type(active_type)
                        .value(current.clone())
                        .on_change_any({
                            let st = store.clone();
                            let sc = scope.clone();
                            move |v, _| {
                                st.set(&sc, val_key, DemoValueState(v.clone()));
                            }
                        })
                        .build(cx),
                ),
        )
        .child(
            row().w_full().center().child(
                text(if current.is_empty() {
                    format!("Mode: {}", active_type.as_str())
                } else {
                    format!("{} -> {}", active_type.as_str(), current.format_summary())
                })
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.text_color_secondary)
                .selectable(true),
            ),
        )
}

fn build_border(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let val_key = "dpp-doc-border-val";
    let current = store
        .get::<DemoValueState>(&scope, val_key)
        .unwrap_or_default()
        .0;
    let is_narrow = theme.viewport_width < 815.0;

    let left_panel = el().padding(16.0).child(
        DatePickerPanel::new()
            .key("dpp-doc-border-bare")
            .border(false)
            .value(current.clone())
            .on_change_any({
                let st = store.clone();
                let sc = scope.clone();
                move |v, _| {
                    st.set(&sc, val_key, DemoValueState(v.clone()));
                }
            })
            .build(cx),
    );

    let card_panel = Card::new()
        .key("dpp-doc-border-card")
        .child(
            DatePickerPanel::new()
                .key("dpp-doc-border-in-card")
                .border(false)
                .value(current)
                .on_change_any({
                    let st = store.clone();
                    let sc = scope.clone();
                    move |v, _| {
                        st.set(&sc, val_key, DemoValueState(v.clone()));
                    }
                })
                .build(cx),
        )
        .build(cx);

    let divider = if is_narrow {
        Divider::new().margin(8.0).build(cx)
    } else {
        Divider::new()
            .direction(DividerDirection::Vertical)
            .margin(8.0)
            .build(cx)
    };

    col()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .child(
            row().w_full().center().child(
                text("No border:")
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(Divider::new().margin(8.0).build(cx))
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .center()
                .gap(16.0)
                .child(left_panel)
                .child(divider)
                .child(card_panel),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let dis_key = "dpp-doc-disabled-flag";
    let disabled = store
        .get_or_insert_with(&scope, dis_key, || DemoDisabledState(true))
        .0;

    col()
        .w_full()
        .min_w(0.0)
        .center()
        .gap(16.0)
        .child(
            Switch::new()
                .key("dpp-doc-disabled-switch")
                .checked(disabled)
                .active_text("Disabled")
                .inactive_text("Enabled")
                .on_change_handler({
                    let st = store.clone();
                    let sc = scope.clone();
                    move |val, _| {
                        st.set(&sc, dis_key, DemoDisabledState(val.as_bool().unwrap_or(false)));
                    }
                })
                .build(cx),
        )
        .child(
            DatePickerPanel::new()
                .key("dpp-doc-disabled-panel")
                .disabled(disabled)
                .build(cx),
        )
}

const DATE_PICKER_PANEL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "panel_type", desc: "Picker mode (`date`, `dates`, `week`, `month`, `months`, `year`, `years`, `quarter`, `quarters`, `datetime`, `daterange`, `monthrange`, `quarterrange`, `yearrange`, `datetimerange`)", ty: "DatePickerPanelType", default: "Date" },
    ApiRow { name: "value / model_value", desc: "Controlled selection value", ty: "DatePickerPanelValue", default: "Empty" },
    ApiRow { name: "default_value", desc: "Default calendar viewport date when unset", ty: "CalendarDate", default: "today" },
    ApiRow { name: "default_panel_value", desc: "Initial uncontrolled selection value", ty: "DatePickerPanelValue", default: "Empty" },
    ApiRow { name: "default_time", desc: "Initial wall-clock time for DateTime / DateTimeRange", ty: "TimeValue", default: "00:00:00" },
    ApiRow { name: "border", desc: "Whether outer 1px border is displayed", ty: "bool", default: "true" },
    ApiRow { name: "disabled", desc: "Whether panel interaction is disabled (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "show_week_number", desc: "Show leading calendar week-number column", ty: "bool", default: "false" },
    ApiRow { name: "unlink_panels", desc: "Unlink left and right navigation in dual range panels", ty: "bool", default: "false" },
    ApiRow { name: "single_panel", desc: "Display a single panel in range modes", ty: "bool", default: "false" },
    ApiRow { name: "show_now", desc: "Show Now button in footer", ty: "bool", default: "true" },
    ApiRow { name: "show_confirm", desc: "Show Confirm button in footer", ty: "bool", default: "false" },
    ApiRow { name: "show_footer", desc: "Force footer bar visibility", ty: "bool", default: "false" },
    ApiRow { name: "disabled_date", desc: "Predicate returning true for disabled dates", ty: "Fn(CalendarDate) -> bool", default: "None" },
    ApiRow { name: "shortcuts", desc: "Shortcut options rendered in left sidebar", ty: "Vec<DatePickerPanelShortcut>", default: "[]" },
    ApiRow { name: "on_change", desc: "Callback emitted when selection changes", ty: "Fn(&mut S, &DatePickerPanelValue)", default: "None" },
    ApiRow { name: "on_confirm_any", desc: "Callback emitted when Confirm is clicked", ty: "Fn(&DatePickerPanelValue, &mut Tx)", default: "None" },
];
