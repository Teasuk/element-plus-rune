//! Interactive Element Plus `2.14.10` `Radio` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/radio/`:
//! `basic-usage`, `disabled`, `radio-group`, `radio-button`, `with-borders`, and `options`.

use element_plus_rune::form::radio::{Radio, RadioButton, RadioGroup, RadioOption};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const RADIO_DOC_SCOPE: &str = "ep-doc-radio";
const CITY_STATE_KEY: &str = "shared-city";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "在一组备选项中进行单选，完整对齐 Element Plus 2.14.10 的基础尺寸、禁用态、单选框组、按钮样式、边框与 options 快捷属性。"
    } else {
        "Single selection among multiple options matching Element Plus 2.14.10 sizing, disabled state, RadioGroup, RadioButton, bordered style, and declarative options."
    };

    col()
        .key("ep-doc-radio")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "radio-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Radio groups across Large (40px), Default (32px), and Small (24px) heights.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "radio-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Unchecked and checked disabled radios render muted indicators and ignore presses.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "radio-demo-radio-group",
            if is_zh { "单选框组 (radio-group)" } else { "Radio group" },
            "Exclusive selection managed by RadioGroup with keyboard arrow navigation.",
            build_radio_group(cx),
            cx,
        ))
        .child(demo_card(
            "radio-demo-radio-button",
            if is_zh { "按钮样式 (radio-button)" } else { "Button style" },
            "Segmented RadioButton groups sharing one selected city, including custom fill/text colors and disabled items.",
            build_radio_button(cx),
            cx,
        ))
        .child(demo_card(
            "radio-demo-with-borders",
            if is_zh { "带有边框 (with-borders)" } else { "With borders" },
            "Bordered radios across all sizes, individual disabled option, and fully disabled group.",
            build_with_borders(cx),
            cx,
        ))
        .child(demo_card(
            "radio-demo-options",
            if is_zh { "选项配置 (options)" } else { "Options" },
            "Declarative RadioGroup::options list with per-option disabled state.",
            build_options(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Radio 属性" } else { "Radio Attributes" },
            RADIO_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "RadioGroup 属性" } else { "RadioGroup Attributes" },
            RADIO_GROUP_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "RadioButton 属性" } else { "RadioButton Attributes" },
            RADIO_BUTTON_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "disabled" => build_disabled(cx),
        "radio-group" => build_radio_group(cx),
        "radio-button" => build_radio_button(cx),
        "with-borders" => build_with_borders(cx),
        "options" => build_options(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            RadioGroup::new()
                .key("doc-radio-basic-lg")
                .size(ComponentSize::Large)
                .default_value("1")
                .radio(Radio::new("Option 1").key("doc-radio-basic-lg-1").value("1"))
                .radio(Radio::new("Option 2").key("doc-radio-basic-lg-2").value("2"))
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("doc-radio-basic-def")
                .default_value("1")
                .radio(Radio::new("Option 1").key("doc-radio-basic-def-1").value("1"))
                .radio(Radio::new("Option 2").key("doc-radio-basic-def-2").value("2"))
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("doc-radio-basic-sm")
                .size(ComponentSize::Small)
                .default_value("1")
                .radio(Radio::new("Option 1").key("doc-radio-basic-sm-1").value("1"))
                .radio(Radio::new("Option 2").key("doc-radio-basic-sm-2").value("2"))
                .build(cx),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(30.0)
        .center_y()
        .child(
            Radio::new("Option A")
                .key("doc-radio-dis-a")
                .value("disabled")
                .model_value("selected and disabled")
                .disabled(true)
                .build(cx),
        )
        .child(
            Radio::new("Option B")
                .key("doc-radio-dis-b")
                .value("selected and disabled")
                .model_value("selected and disabled")
                .disabled(true)
                .build(cx),
        )
}

fn build_radio_group(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let val = cx
        .store()
        .get_or_insert_with(RADIO_DOC_SCOPE, "group-value", || String::from("3"));
    let store_for_cb = cx.store().clone();

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            RadioGroup::new()
                .key("doc-radio-group")
                .model_value(val.clone())
                .radio(Radio::new("Option A").key("doc-radio-group-3").value("3"))
                .radio(Radio::new("Option B").key("doc-radio-group-6").value("6"))
                .radio(Radio::new("Option C").key("doc-radio-group-9").value("9"))
                .on_change_any(move |_, next, _| {
                    store_for_cb.set(RADIO_DOC_SCOPE, "group-value", next.to_owned());
                })
                .build(cx),
        )
        .child(
            text(format!("Selected: {val}"))
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
}

fn build_radio_button(cx: &UiCtx) -> El {
    let cities = ["New York", "Washington", "Los Angeles", "Chicago"];
    let city = cx
        .store()
        .get_or_insert_with(RADIO_DOC_SCOPE, CITY_STATE_KEY, || {
            String::from("New York")
        });

    let make_group = |key: &str,
                      size: ComponentSize,
                      fill: Option<rune::Color>,
                      text_color: Option<rune::Color>,
                      disable_dc: bool| {
        let store_cb = cx.store().clone();
        let mut group = RadioGroup::new()
            .key(key)
            .size(size)
            .model_value(city.clone())
            .on_change_any(move |_, next, _| {
                store_cb.set(RADIO_DOC_SCOPE, CITY_STATE_KEY, next.to_owned());
            });
        if let Some(f) = fill {
            group = group.fill(f);
        }
        if let Some(tc) = text_color {
            group = group.text_color(tc);
        }
        for c in cities {
            group = group.button(
                RadioButton::new(c)
                    .key(format!("{key}-{c}"))
                    .value(c)
                    .disabled(disable_dc && c == "Washington"),
            );
        }
        group.build(cx)
    };

    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(make_group(
            "doc-radio-btn-lg",
            ComponentSize::Large,
            Some(hex(0x409EFF)),
            None,
            false,
        ))
        .child(make_group(
            "doc-radio-btn-def",
            ComponentSize::Default,
            Some(hex(0x6C6CFF)),
            Some(hex(0xFFFFFF)),
            false,
        ))
        .child(make_group(
            "doc-radio-btn-sm",
            ComponentSize::Small,
            None,
            None,
            true,
        ))
}

fn build_with_borders(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(
            RadioGroup::new()
                .key("doc-radio-border-lg")
                .size(ComponentSize::Large)
                .default_value("1")
                .radio(
                    Radio::new("Option A")
                        .key("doc-radio-border-lg-1")
                        .value("1")
                        .border(true),
                )
                .radio(
                    Radio::new("Option B")
                        .key("doc-radio-border-lg-2")
                        .value("2")
                        .border(true),
                )
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("doc-radio-border-def")
                .default_value("1")
                .radio(
                    Radio::new("Option A")
                        .key("doc-radio-border-def-1")
                        .value("1")
                        .border(true),
                )
                .radio(
                    Radio::new("Option B")
                        .key("doc-radio-border-def-2")
                        .value("2")
                        .border(true),
                )
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("doc-radio-border-sm-part")
                .size(ComponentSize::Small)
                .default_value("1")
                .radio(
                    Radio::new("Option A")
                        .key("doc-radio-border-sm-1")
                        .value("1")
                        .border(true),
                )
                .radio(
                    Radio::new("Option B")
                        .key("doc-radio-border-sm-2")
                        .value("2")
                        .border(true)
                        .disabled(true),
                )
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("doc-radio-border-sm-all")
                .size(ComponentSize::Small)
                .disabled(true)
                .default_value("1")
                .radio(
                    Radio::new("Option A")
                        .key("doc-radio-border-sm-all-1")
                        .value("1")
                        .border(true),
                )
                .radio(
                    Radio::new("Option B")
                        .key("doc-radio-border-sm-all-2")
                        .value("2")
                        .border(true),
                )
                .build(cx),
        )
}

fn build_options(cx: &UiCtx) -> El {
    RadioGroup::new()
        .key("doc-radio-options")
        .default_value("3")
        .options([
            RadioOption::new("Option A", "3"),
            RadioOption::new("Option B", "6"),
            RadioOption::new("Option C", "9").disabled(true),
        ])
        .build(cx)
}

const RADIO_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Selection value of the radio", ty: "String", default: "label" },
    ApiRow { name: "label", desc: "Displayed radio label text", ty: "String", default: "value" },
    ApiRow { name: "model_value", desc: "Controlled binding value", ty: "Option<String>", default: "None" },
    ApiRow { name: "checked", desc: "Direct controlled checked state", ty: "Option<bool>", default: "None" },
    ApiRow { name: "default_checked", desc: "Initial uncontrolled state (standalone)", ty: "bool", default: "false" },
    ApiRow { name: "border", desc: "Add rectangular border around radio", ty: "bool", default: "false" },
    ApiRow { name: "size", desc: "Radio size (inherits group / FormScope)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction", ty: "bool", default: "false" },
    ApiRow { name: "name", desc: "Logical name attribute", ty: "Option<String>", default: "None" },
    ApiRow { name: "surface", desc: "Enclosing surface color for ConcentricRing", ty: "Option<Color>", default: "theme.bg_color" },
    ApiRow { name: "on_change", desc: "Invoked when selected value changes", ty: "Fn(&mut S, &str)", default: "None" },
];

const RADIO_GROUP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "model_value", desc: "Controlled binding value", ty: "Option<String>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial uncontrolled selection", ty: "Option<String>", default: "None" },
    ApiRow { name: "size", desc: "Size propagated to nested items", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable all nested items", ty: "bool", default: "false" },
    ApiRow { name: "fill", desc: "Active fill & border for RadioButton", ty: "Option<Color>", default: "primary.base" },
    ApiRow { name: "text_color", desc: "Active text color for RadioButton", ty: "Option<Color>", default: "color_white" },
    ApiRow { name: "group_type", desc: "Widget style used for options()", ty: "RadioGroupType", default: "Radio" },
    ApiRow { name: "options", desc: "Declarative option descriptors", ty: "Vec<RadioOption>", default: "[]" },
    ApiRow { name: "aria_label", desc: "Accessible label for radiogroup", ty: "Option<String>", default: "\"radio-group\"" },
    ApiRow { name: "on_change", desc: "Invoked when group selection changes", ty: "Fn(&mut S, &str)", default: "None" },
];

const RADIO_BUTTON_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Selection value of the radio button", ty: "String", default: "label" },
    ApiRow { name: "label", desc: "Displayed button label text", ty: "String", default: "value" },
    ApiRow { name: "model_value", desc: "Controlled binding value", ty: "Option<String>", default: "None" },
    ApiRow { name: "size", desc: "Button size (inherits group)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction", ty: "bool", default: "false" },
    ApiRow { name: "fill", desc: "Override active fill & border color", ty: "Option<Color>", default: "group / primary" },
    ApiRow { name: "text_color", desc: "Override active label color", ty: "Option<Color>", default: "group / white" },
    ApiRow { name: "on_change", desc: "Invoked when button is selected", ty: "Fn(&mut S, &str)", default: "None" },
];
