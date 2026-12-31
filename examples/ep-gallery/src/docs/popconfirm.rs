//! Interactive Element Plus `2.14.10` `Popconfirm` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/popconfirm/{basic-usage,customize,placement,trigger-event}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::popconfirm::Popconfirm;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const CUSTOMIZE_CLICKED_KEY: &str = "doc-popconfirm/customize-clicked";
const EVENT_LOG_KEY: &str = "doc-popconfirm/event-log";

#[derive(Clone, Debug, Default)]
struct TriggerEventLog {
    confirms: usize,
    cancels: usize,
    last: String,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "点击元素，弹出气泡确认框，完整对齐 Element Plus 2.14.10 的基础用法、自定义插槽、12 向定位与触发事件。"
    } else {
        "A simple confirmation dialog of an element click action, matching Element Plus 2.14.10 basic usage, custom slots, 12-way placements, and trigger events."
    };

    col()
        .key("ep-doc-popconfirm")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "popconfirm-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Popconfirm is similar to Popover. Click the button to open a compact confirmation dialog with localized Yes/No buttons.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "popconfirm-demo-customize",
            if is_zh { "自定义弹出框的内容 (customize)" } else { "Customize" },
            "Customize width, icon, icon color, and footer buttons via the `#actions` slot. Clicking `No!` enables the danger `Yes?` button.",
            build_customize(cx),
            cx,
        ))
        .child(demo_card(
            "popconfirm-demo-placement",
            if is_zh { "多种位置 (placement)" } else { "Placement" },
            "All 12 official Element Plus `[orientation]-[alignment]` placements around the reference trigger.",
            build_placement(cx),
            cx,
        ))
        .child(demo_card(
            "popconfirm-demo-trigger-event",
            if is_zh { "触发事件 (trigger-event)" } else { "Trigger event" },
            "Listen to `on_confirm` and `on_cancel` callbacks with custom button labels and icon styling.",
            build_trigger_event(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Popconfirm 属性" } else { "Popconfirm Attributes" },
            POPCONFIRM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "customize" => build_customize(cx),
        "placement" => build_placement(cx),
        "trigger-event" => build_trigger_event(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    row().w_full().min_w(0.0).child(
        Popconfirm::new("doc-pc-basic")
            .title("Are you sure to delete this?")
            .reference(Button::new("Delete").build(cx))
            .build(cx),
    )
}

fn build_customize(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let clicked = cx
        .store()
        .get::<bool>(cx.scope(), CUSTOMIZE_CLICKED_KEY)
        .unwrap_or(false);
    let store_cancel = cx.store().clone();
    let scope_cancel = cx.scope().to_owned();

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Popconfirm::new("doc-pc-customize")
                .width(220.0)
                .icon(&icons::INFO_FILLED)
                .icon_color(hex(0x626AEF))
                .title("Are you sure to delete this?")
                .on_cancel_any(move |_| {
                    store_cancel.set(scope_cancel.as_str(), CUSTOMIZE_CLICKED_KEY, true);
                })
                .actions(move |ui, confirm, cancel| {
                    row()
                        .w_full()
                        .justify_end()
                        .center_y()
                        .gap(8.0)
                        .child(
                            Button::new("No!")
                                .key("doc-pc-customize/no")
                                .size(ComponentSize::Small)
                                .on_press_handler(cancel)
                                .build(ui),
                        )
                        .child(
                            Button::new("Yes?")
                                .key("doc-pc-customize/yes")
                                .danger()
                                .size(ComponentSize::Small)
                                .disabled(!clicked)
                                .on_press_handler(confirm)
                                .build(ui),
                        )
                })
                .reference(Button::new("Delete").build(cx))
                .build(cx),
        )
        .child(pill_badge(
            if clicked {
                "Yes? enabled"
            } else {
                "Click No! to enable Yes?"
            },
            if clicked {
                theme.success.light_9
            } else {
                theme.info.light_9
            },
            if clicked {
                theme.success.base
            } else {
                theme.info.base
            },
            Some(if clicked {
                theme.success.light_5
            } else {
                theme.info.light_5
            }),
            cx,
        ))
}

fn placement_item(placement: Placement, title: &str, cx: &UiCtx) -> El {
    let label = placement.as_str();
    row()
        .w(116.0)
        .center()
        .child(
            Popconfirm::new(format!("doc-pc-pl-{label}"))
                .title(title)
                .placement(placement)
                .reference(Button::new(label).build(cx))
                .build(cx),
        )
}

fn build_placement(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(8.0)
                .child(placement_item(
                    Placement::TopStart,
                    "Top Left prompts info",
                    cx,
                ))
                .child(placement_item(Placement::Top, "Top Center prompts info", cx))
                .child(placement_item(
                    Placement::TopEnd,
                    "Top Right prompts info",
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_item(
                    Placement::LeftStart,
                    "Left Top prompts info",
                    cx,
                ))
                .child(placement_item(
                    Placement::RightStart,
                    "Right Top prompts info",
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_item(
                    Placement::Left,
                    "Left Center prompts info",
                    cx,
                ))
                .child(placement_item(
                    Placement::Right,
                    "Right Center prompts info",
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_item(
                    Placement::LeftEnd,
                    "Left Bottom prompts info",
                    cx,
                ))
                .child(placement_item(
                    Placement::RightEnd,
                    "Right Bottom prompts info",
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(8.0)
                .child(placement_item(
                    Placement::BottomStart,
                    "Bottom Left prompts info",
                    cx,
                ))
                .child(placement_item(
                    Placement::Bottom,
                    "Bottom Center prompts info",
                    cx,
                ))
                .child(placement_item(
                    Placement::BottomEnd,
                    "Bottom Right prompts info",
                    cx,
                )),
        )
}

fn build_trigger_event(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let log = cx
        .store()
        .get::<TriggerEventLog>(cx.scope(), EVENT_LOG_KEY)
        .unwrap_or_default();

    let store_ok = cx.store().clone();
    let scope_ok = cx.scope().to_owned();
    let store_cancel = cx.store().clone();
    let scope_cancel = cx.scope().to_owned();

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Popconfirm::new("doc-pc-event")
                .confirm_button_text("Yes")
                .cancel_button_text("No")
                .icon(&icons::INFO_FILLED)
                .icon_color(hex(0x626AEF))
                .title("Are you sure to delete this?")
                .on_confirm_any(move |_| {
                    store_ok.update(
                        scope_ok.as_str(),
                        EVENT_LOG_KEY,
                        TriggerEventLog::default,
                        |st| {
                            st.confirms += 1;
                            st.last = "confirm!".to_owned();
                        },
                    );
                })
                .on_cancel_any(move |_| {
                    store_cancel.update(
                        scope_cancel.as_str(),
                        EVENT_LOG_KEY,
                        TriggerEventLog::default,
                        |st| {
                            st.cancels += 1;
                            st.last = "cancel!".to_owned();
                        },
                    );
                })
                .reference(Button::new("Delete").build(cx))
                .build(cx),
        )
        .child(pill_badge(
            &format!("confirm: {} / cancel: {}", log.confirms, log.cancels),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(if log.last.is_empty() {
                "Last event: —".to_owned()
            } else {
                format!("Last event: {}", log.last)
            })
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        )
}

const POPCONFIRM_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "title",
        desc: "Title displayed in the confirmation body",
        ty: "impl Into<String>",
        default: "—",
    },
    ApiRow {
        name: "confirm_button_text",
        desc: "Confirm button label (lazy locale fallback)",
        ty: "Option<String>",
        default: "cx.locale()",
    },
    ApiRow {
        name: "cancel_button_text",
        desc: "Cancel button label (lazy locale fallback)",
        ty: "Option<String>",
        default: "cx.locale()",
    },
    ApiRow {
        name: "confirm_button_type",
        desc: "Semantic type of the confirm button",
        ty: "ButtonType",
        default: "Primary",
    },
    ApiRow {
        name: "cancel_button_type",
        desc: "Semantic type of the cancel button (text style by default)",
        ty: "ButtonType",
        default: "text",
    },
    ApiRow {
        name: "icon",
        desc: "Leading status icon",
        ty: "impl Into<IconSource>",
        default: "QUESTION_FILLED",
    },
    ApiRow {
        name: "icon_color",
        desc: "Color of the leading icon",
        ty: "Color",
        default: "#FF9900",
    },
    ApiRow {
        name: "hide_icon",
        desc: "Whether to hide the leading icon",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "width",
        desc: "Popconfirm card width (min 150px)",
        ty: "f32",
        default: "150.0",
    },
    ApiRow {
        name: "placement",
        desc: "12-way popper anchor placement",
        ty: "Placement",
        default: "Bottom",
    },
    ApiRow {
        name: "effect",
        desc: "Surface effect theme (`Light` / `Dark`)",
        ty: "Effect",
        default: "Light",
    },
    ApiRow {
        name: "show_arrow",
        desc: "Whether to render the unified S-curve pointer arrow",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "offset",
        desc: "Gap distance between trigger and popper card",
        ty: "f32",
        default: "12.0",
    },
    ApiRow {
        name: "open",
        desc: "Optional controlled visibility state",
        ty: "bool",
        default: "uncontrolled",
    },
    ApiRow {
        name: "disabled",
        desc: "Disables trigger interaction and suppresses popup",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "actions",
        desc: "Custom `#actions=\"{ confirm, cancel }\"` footer renderer",
        ty: "Fn(&UiCtx, TxHandler, TxHandler) -> El",
        default: "—",
    },
    ApiRow {
        name: "on_confirm / _any",
        desc: "Triggered when confirm button is clicked (before close)",
        ty: "TxHandler",
        default: "—",
    },
    ApiRow {
        name: "on_cancel / _any",
        desc: "Triggered when cancel button is clicked (before close)",
        ty: "TxHandler",
        default: "—",
    },
];
