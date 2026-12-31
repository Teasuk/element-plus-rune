//! Interactive Element Plus `2.14.10` `Checkbox` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/checkbox/`:
//! `basic`, `disabled`, `grouping`, `intermediate`, `limitation`, `button-style`, `with-border`,
//! and `options`.

use element_plus_rune::form::checkbox::{
    Checkbox, CheckboxGroup, CheckboxOption,
};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const CHECKBOX_DOC_SCOPE: &str = "ep-doc-checkbox";
const INTERMEDIATE_KEY: &str = "intermediate-cities";
const CITIES: [&str; 4] = ["Shanghai", "Beijing", "Guangzhou", "Shenzhen"];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "一组备选项中进行多选，完整对齐 Element Plus 2.14.10 的多选框、半选态、数量限制、按钮样式、带边框与选项数组。"
    } else {
        "A group of options for multiple choices, matching Element Plus 2.14.10 indeterminate states, min/max limits, button style, borders, and options arrays."
    };

    col()
        .key("ep-doc-checkbox")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "checkbox-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Standalone checkboxes across Large (40px), Default (32px), and Small (24px) sizes.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled state" },
            "Disabled checkboxes ignore pointer and keyboard toggling.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-grouping",
            if is_zh { "多选框组 (grouping)" } else { "Checkbox group" },
            "Multiple checkboxes bound to a single group value list, including disabled and selected-disabled items.",
            build_grouping(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-intermediate",
            if is_zh { "中间状态 (intermediate)" } else { "Indeterminate" },
            "Check-all checkbox synchronized with city selections using the tri-state CheckIndicator.",
            build_intermediate(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-limitation",
            if is_zh { "可选项目数量的限制 (limitation)" } else { "Minimum / Maximum items checked" },
            "Enforces `min(1)` and `max(2)` by disabling toggles that would cross either bound.",
            build_limitation(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-button-style",
            if is_zh { "按钮样式 (button-style)" } else { "Button style" },
            "Flush CheckboxButton groups in Large, Default, Small (single disabled), and fully disabled states.",
            build_button_style(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-with-border",
            if is_zh { "带有边框 (with-border)" } else { "With borders" },
            "Bordered checkbox cards across Large, Default, Small group, and disabled Small group.",
            build_with_border(cx),
            cx,
        ))
        .child(demo_card(
            "checkbox-demo-options",
            if is_zh { "选项数组 (options)" } else { "Options" },
            "Data-driven CheckboxGroup populated via `CheckboxOption` items with distinct labels and values.",
            build_options(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Checkbox 属性" } else { "Checkbox Attributes" },
            CHECKBOX_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "CheckboxGroup 属性" } else { "CheckboxGroup Attributes" },
            CHECKBOX_GROUP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "grouping" => build_grouping(cx),
        "intermediate" => build_intermediate(cx),
        "limitation" => build_limitation(cx),
        "button-style" => build_button_style(cx),
        "with-border" => build_with_border(cx),
        "options" => build_options(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(
            row()
                .flex_wrap()
                .gaps(8.0, 30.0)
                .center_y()
                .child(
                    Checkbox::new("Option 1")
                        .key("cb-basic-lg-1")
                        .size(ComponentSize::Large)
                        .default_checked(true)
                        .build(cx),
                )
                .child(
                    Checkbox::new("Option 2")
                        .key("cb-basic-lg-2")
                        .size(ComponentSize::Large)
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gaps(8.0, 30.0)
                .center_y()
                .child(Checkbox::new("Option 1").key("cb-basic-md-1").build(cx))
                .child(Checkbox::new("Option 2").key("cb-basic-md-2").build(cx)),
        )
        .child(
            row()
                .flex_wrap()
                .gaps(8.0, 30.0)
                .center_y()
                .child(
                    Checkbox::new("Option 1")
                        .key("cb-basic-sm-1")
                        .size(ComponentSize::Small)
                        .build(cx),
                )
                .child(
                    Checkbox::new("Option 2")
                        .key("cb-basic-sm-2")
                        .size(ComponentSize::Small)
                        .build(cx),
                ),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gaps(8.0, 30.0)
        .center_y()
        .child(
            Checkbox::new("Disabled")
                .key("cb-disabled-1")
                .disabled(true)
                .build(cx),
        )
        .child(
            Checkbox::new("Not disabled")
                .key("cb-disabled-2")
                .default_checked(true)
                .build(cx),
        )
}

fn build_grouping(cx: &UiCtx) -> El {
    CheckboxGroup::new()
        .key("cb-grouping-demo")
        .default_values(["Value selected and disabled", "Value A"])
        .checkbox(Checkbox::new("Option A").value("Value A"))
        .checkbox(Checkbox::new("Option B").value("Value B"))
        .checkbox(Checkbox::new("Option C").value("Value C"))
        .checkbox(
            Checkbox::new("disabled")
                .value("Value disabled")
                .disabled(true),
        )
        .checkbox(
            Checkbox::new("selected and disabled")
                .value("Value selected and disabled")
                .disabled(true),
        )
        .build(cx)
}

fn build_intermediate(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let selected = store.get_or_insert_with(CHECKBOX_DOC_SCOPE, INTERMEDIATE_KEY, || {
        vec![String::from("Shanghai"), String::from("Beijing")]
    });
    let checked_count = selected.len();
    let check_all = checked_count == CITIES.len();
    let is_indeterminate = checked_count > 0 && checked_count < CITIES.len();

    let s_all = store.clone();
    let s_grp = store;

    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Checkbox::new("Check all")
                        .key("cb-inter-all")
                        .checked(check_all)
                        .indeterminate(is_indeterminate)
                        .on_change_any(move |_, next, _| {
                            let vals = if next {
                                CITIES.iter().map(|&c| c.to_owned()).collect()
                            } else {
                                Vec::new()
                            };
                            s_all.set(CHECKBOX_DOC_SCOPE, INTERMEDIATE_KEY, vals);
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("{checked_count}/{}", CITIES.len()),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-inter-group")
                .values(selected)
                .options(CITIES.iter().map(|&city| CheckboxOption::new(city)))
                .on_change_any(move |_, vals, _| {
                    s_grp.set(CHECKBOX_DOC_SCOPE, INTERMEDIATE_KEY, vals.to_vec());
                })
                .build(cx),
        )
}

fn build_limitation(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .gap(8.0)
        .child(
            CheckboxGroup::new()
                .key("cb-limitation-demo")
                .default_values(["Shanghai", "Beijing"])
                .min(1)
                .max(2)
                .options(CITIES.iter().map(|&city| CheckboxOption::new(city)))
                .build(cx),
        )
        .child(
            text("min = 1, max = 2")
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary),
        )
}

fn build_button_style(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(24.0)
        .child(
            CheckboxGroup::new()
                .key("cb-btn-lg")
                .button_style()
                .size(ComponentSize::Large)
                .default_values(["Shanghai"])
                .options(CITIES.iter().map(|&city| CheckboxOption::new(city)))
                .build(cx),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-btn-md")
                .button_style()
                .default_values(["Shanghai"])
                .options(CITIES.iter().map(|&city| CheckboxOption::new(city)))
                .build(cx),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-btn-sm")
                .button_style()
                .size(ComponentSize::Small)
                .default_values(["Shanghai"])
                .options(
                    CITIES
                        .iter()
                        .map(|&city| CheckboxOption::new(city).disabled(city == "Beijing")),
                )
                .build(cx),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-btn-sm-dis")
                .button_style()
                .size(ComponentSize::Small)
                .disabled(true)
                .default_values(["Shanghai"])
                .options(CITIES.iter().map(|&city| CheckboxOption::new(city)))
                .build(cx),
        )
}

fn build_with_border(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gaps(8.0, 30.0)
                .center_y()
                .child(
                    Checkbox::new("Option1")
                        .key("cb-border-lg-1")
                        .size(ComponentSize::Large)
                        .border(true)
                        .default_checked(true)
                        .build(cx),
                )
                .child(
                    Checkbox::new("Option2")
                        .key("cb-border-lg-2")
                        .size(ComponentSize::Large)
                        .border(true)
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gaps(8.0, 30.0)
                .center_y()
                .child(
                    Checkbox::new("Option1")
                        .key("cb-border-md-1")
                        .border(true)
                        .build(cx),
                )
                .child(
                    Checkbox::new("Option2")
                        .key("cb-border-md-2")
                        .border(true)
                        .default_checked(true)
                        .build(cx),
                ),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-border-sm-grp")
                .size(ComponentSize::Small)
                .border(true)
                .default_values(["Value1"])
                .option(CheckboxOption::with_value("Option1", "Value1"))
                .option(CheckboxOption::with_value("Option2", "Value2"))
                .build(cx),
        )
        .child(
            CheckboxGroup::new()
                .key("cb-border-sm-dis")
                .size(ComponentSize::Small)
                .border(true)
                .disabled(true)
                .default_values(["Value1"])
                .option(CheckboxOption::with_value("Option1", "Value1"))
                .option(CheckboxOption::with_value("Option2", "Value2"))
                .build(cx),
        )
}

fn build_options(cx: &UiCtx) -> El {
    let options = [
        CheckboxOption::with_value("Option A", "Value A"),
        CheckboxOption::with_value("Option B", "Value B"),
        CheckboxOption::with_value("Option C", "Value C"),
        CheckboxOption::with_value("disabled", "Value disabled").disabled(true),
        CheckboxOption::with_value("selected and disabled", "Value selected and disabled")
            .disabled(true),
    ];

    CheckboxGroup::new()
        .key("cb-options-demo")
        .default_values(["Value selected and disabled", "Value A"])
        .options(options)
        .build(cx)
}

const CHECKBOX_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "label", desc: "Visible checkbox label text", ty: "Option<String>", default: "None" },
    ApiRow { name: "value", desc: "Option value when inside CheckboxGroup", ty: "Option<String>", default: "label" },
    ApiRow { name: "checked", desc: "Controlled checked state", ty: "Option<bool>", default: "None" },
    ApiRow { name: "default_checked", desc: "Initial uncontrolled checked state", ty: "bool", default: "false" },
    ApiRow { name: "indeterminate", desc: "Visual mixed state (CheckIndicator)", ty: "bool", default: "false" },
    ApiRow { name: "border", desc: "Wrap checkbox in a bordered card", ty: "bool", default: "false" },
    ApiRow { name: "size", desc: "Component height & box scale", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FieldScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "name", desc: "Native name metadata", ty: "Option<String>", default: "None" },
    ApiRow { name: "true_value", desc: "Value representing checked state", ty: "Option<String>", default: "None" },
    ApiRow { name: "false_value", desc: "Value representing unchecked state", ty: "Option<String>", default: "None" },
    ApiRow { name: "on_change", desc: "Callback fired when toggled", ty: "Fn(&mut S, bool)", default: "None" },
];

const CHECKBOX_GROUP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "values", desc: "Controlled selected value list", ty: "Option<Vec<String>>", default: "None" },
    ApiRow { name: "default_values", desc: "Initial uncontrolled selected values", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "group_type", desc: "Render Checkbox or CheckboxButton items", ty: "CheckboxGroupType", default: "Checkbox" },
    ApiRow { name: "size", desc: "Group component size", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable all items in the group", ty: "Option<bool>", default: "None" },
    ApiRow { name: "min", desc: "Minimum number of checked items", ty: "Option<usize>", default: "None" },
    ApiRow { name: "max", desc: "Maximum number of checked items", ty: "Option<usize>", default: "None" },
    ApiRow { name: "border", desc: "Bordered style for child checkboxes", ty: "bool", default: "false" },
    ApiRow { name: "fill", desc: "Active fill/border color for CheckboxButton", ty: "Option<Color>", default: "None" },
    ApiRow { name: "text_color", desc: "Active text color for CheckboxButton", ty: "Option<Color>", default: "None" },
    ApiRow { name: "options", desc: "Data-driven CheckboxOption items", ty: "Vec<CheckboxOption>", default: "[]" },
    ApiRow { name: "on_change", desc: "Callback fired with updated selections", ty: "Fn(&mut S, &[String])", default: "None" },
];
