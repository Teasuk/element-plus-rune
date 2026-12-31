//! Interactive Element Plus `2.14.10` `Segmented` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/segmented/`:
//! `basic`, `disabled`, `block`, `custom-content`, `custom-direction`, `custom-style`, and `props`.

use element_plus_rune::data::segmented::{Segmented, SegmentedDirection, SegmentedOption};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const SEGMENTED_DOC_SCOPE: &str = "ep-doc-segmented";
const BASIC_VALUE_KEY: &str = "basic-value";
const DISABLED_VALUE_KEY: &str = "disabled-value";
const DIR_VALUE_KEY: &str = "direction-value";
const DIR_SIZE_KEY: &str = "direction-size";
const DIR_MODE_KEY: &str = "direction-mode";

const WEEK_DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

struct FruitItem {
    label: &'static str,
    icon: &'static rune::Icon,
    disabled: bool,
}

const FRUITS: [FruitItem; 6] = [
    FruitItem { label: "Apple", icon: &icons::catalog::APPLE, disabled: false },
    FruitItem { label: "Cherry", icon: &icons::catalog::CHERRY, disabled: false },
    FruitItem { label: "Grape", icon: &icons::catalog::GRAPE, disabled: false },
    FruitItem { label: "Orange", icon: &icons::catalog::ORANGE, disabled: false },
    FruitItem { label: "Pear", icon: &icons::catalog::PEAR, disabled: false },
    FruitItem { label: "Watermelon", icon: &icons::catalog::WATERMELON, disabled: false },
];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "分段控制器用于展示多个选项并允许用户选择其中单个选项，完整对齐 Element Plus 2.14.10 的尺寸、禁用态、块级布局、自定义内容、方向切换、自定义样式与字段映射。"
    } else {
        "Segmented displays multiple options and allows selecting one with a smooth sliding thumb, matching Element Plus 2.14.10 sizing, disabled states, block layout, custom content, direction, custom styling, and field mapping."
    };

    col()
        .key("ep-doc-segmented")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "segmented-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Large (40px), Default (32px), and Small (24px) segmented controls sharing one selected value.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Globally disabled segmented control and individually disabled options sharing one value.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-block",
            if is_zh { "占满父容器 (block)" } else { "Block" },
            "Expands to fill the parent width and truncates long option labels cleanly.",
            build_block(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-custom-content",
            if is_zh { "自定义内容 (custom-content)" } else { "Custom content" },
            "Custom item slot rendering official synced SVG icons stacked above labels.",
            build_custom_content(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-custom-direction",
            if is_zh { "自定义方向 (custom-direction)" } else { "Custom direction" },
            "Interactive size and Horizontal/Vertical direction selectors driving a fruit segmented control.",
            build_custom_direction(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-custom-style",
            if is_zh { "自定义样式 (custom-style)" } else { "Custom style" },
            "Custom selected fill (`#FFD100`), selected text color, and outer radius (`16px`).",
            build_custom_style(cx),
            cx,
        ))
        .child(demo_card(
            "segmented-demo-props",
            if is_zh { "自定义配置 (props)" } else { "Custom props" },
            "Maps custom record fields (`my_label`, `my_value`, `my_disabled`) into `SegmentedOption`.",
            build_props(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Segmented 属性" } else { "Segmented Attributes" },
            SEGMENTED_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "SegmentedOption 字段" } else { "SegmentedOption Fields" },
            OPTION_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "block" => build_block(cx),
        "custom-content" => build_custom_content(cx),
        "custom-direction" => build_custom_direction(cx),
        "custom-style" => build_custom_style(cx),
        "props" => build_props(cx),
        _ => return None,
    })
}

fn shared_store_value(cx: &UiCtx, key: &str, default_val: &str) -> String {
    cx.store()
        .get_or_insert_with(SEGMENTED_DOC_SCOPE, key, || default_val.to_owned())
}

fn make_shared_on_change(cx: &UiCtx, key: &'static str) -> impl Fn(rune::StateAccess<'_>, &str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    move |_state, val: &str, _tx| {
        store.set(SEGMENTED_DOC_SCOPE, key, val.to_owned());
    }
}

fn build_basic(cx: &UiCtx) -> El {
    let value = shared_store_value(cx, BASIC_VALUE_KEY, "Mon");
    let on_lg = make_shared_on_change(cx, BASIC_VALUE_KEY);
    let on_def = make_shared_on_change(cx, BASIC_VALUE_KEY);
    let on_sm = make_shared_on_change(cx, BASIC_VALUE_KEY);

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(4.0)
        .center_y()
        .child(
            Segmented::new()
                .key("doc-seg-basic-lg")
                .size(ComponentSize::Large)
                .value(value.clone())
                .options(WEEK_DAYS)
                .on_change_any(on_lg)
                .build(cx),
        )
        .child(
            Segmented::new()
                .key("doc-seg-basic-def")
                .size(ComponentSize::Default)
                .value(value.clone())
                .options(WEEK_DAYS)
                .on_change_any(on_def)
                .build(cx),
        )
        .child(
            Segmented::new()
                .key("doc-seg-basic-sm")
                .size(ComponentSize::Small)
                .value(value)
                .options(WEEK_DAYS)
                .on_change_any(on_sm)
                .build(cx),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    let value = shared_store_value(cx, DISABLED_VALUE_KEY, "Mon");
    let opts = [
        SegmentedOption::new("Mon").disabled(true),
        SegmentedOption::new("Tue"),
        SegmentedOption::new("Wed").disabled(true),
        SegmentedOption::new("Thu"),
        SegmentedOption::new("Fri").disabled(true),
        SegmentedOption::new("Sat"),
        SegmentedOption::new("Sun"),
    ];
    let on_change = make_shared_on_change(cx, DISABLED_VALUE_KEY);

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Segmented::new()
                .key("doc-seg-disabled-all")
                .value(value.clone())
                .disabled(true)
                .options(opts.clone())
                .build(cx),
        )
        .child(
            Segmented::new()
                .key("doc-seg-disabled-partial")
                .value(value)
                .options(opts)
                .on_change_any(on_change)
                .build(cx),
        )
}

fn build_block(cx: &UiCtx) -> El {
    Segmented::new()
        .key("doc-seg-block")
        .block(true)
        .default_value("Mon")
        .options([
            "Mon",
            "Tue",
            "Wed",
            "Thu",
            "Fri",
            "Sat",
            "Sunday long long long long long long long",
        ])
        .build(cx)
}

fn fruit_icon_for(label: &str) -> &'static rune::Icon {
    FRUITS
        .iter()
        .find(|f| f.label == label)
        .map(|f| f.icon)
        .unwrap_or(&icons::catalog::APPLE)
}

fn render_fruit_item(opt: &SegmentedOption, selected: bool, disabled: bool, pad: f32, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let fg = if selected {
        theme.color_white
    } else if disabled {
        theme.text_color_placeholder
    } else {
        theme.text_color_regular
    };
    col()
        .padding(pad)
        .gap(6.0)
        .center()
        .child(
            ElIcon::new(fruit_icon_for(&opt.value))
                .size(20.0)
                .color(fg)
                .build(cx),
        )
        .child(
            text(opt.value.clone())
                .font(theme.font_base().lh((theme.font_size_base * 1.15).round()))
                .color(fg),
        )
}

fn build_custom_content(cx: &UiCtx) -> El {
    let opts = FRUITS
        .iter()
        .map(|f| SegmentedOption::new(f.label).disabled(f.disabled));

    Segmented::new()
        .key("doc-seg-custom-content")
        .default_value("Apple")
        .options(opts)
        .render_option(|opt, selected, disabled, ui_cx| {
            render_fruit_item(opt, selected, disabled, 8.0, ui_cx)
        })
        .build(cx)
}

fn build_custom_direction(cx: &UiCtx) -> El {
    let size_val = shared_store_value(cx, DIR_SIZE_KEY, "default");
    let dir_val = shared_store_value(cx, DIR_MODE_KEY, "horizontal");
    let fruit_val = shared_store_value(cx, DIR_VALUE_KEY, "Apple");

    let size = match size_val.as_str() {
        "large" => ComponentSize::Large,
        "small" => ComponentSize::Small,
        _ => ComponentSize::Default,
    };
    let direction = if dir_val == "vertical" {
        SegmentedDirection::Vertical
    } else {
        SegmentedDirection::Horizontal
    };
    let item_pad = if direction.is_horizontal() { 8.0 } else { 0.0 };

    let opts = FRUITS.iter().map(|f| {
        SegmentedOption::new(f.label).disabled(f.label == "Watermelon")
    });

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Segmented::new()
                .key("doc-seg-dir-size")
                .value(size_val)
                .options(["large", "default", "small"])
                .on_change_any(make_shared_on_change(cx, DIR_SIZE_KEY))
                .build(cx),
        )
        .child(
            Segmented::new()
                .key("doc-seg-dir-mode")
                .value(dir_val)
                .options([
                    SegmentedOption::pair("Horizontal", "horizontal"),
                    SegmentedOption::pair("Vertical", "vertical"),
                ])
                .on_change_any(make_shared_on_change(cx, DIR_MODE_KEY))
                .build(cx),
        )
        .child(
            row().w_fit().child(
                Segmented::new()
                    .key("doc-seg-dir-fruits")
                    .direction(direction)
                    .size(size)
                    .value(fruit_val)
                    .options(opts)
                    .on_change_any(make_shared_on_change(cx, DIR_VALUE_KEY))
                    .render_option(move |opt, selected, disabled, ui_cx| {
                        render_fruit_item(opt, selected, disabled, item_pad, ui_cx)
                    })
                    .build(cx),
            ),
        )
}

fn build_custom_style(cx: &UiCtx) -> El {
    let theme = cx.theme();
    Segmented::new()
        .key("doc-seg-custom-style")
        .default_value("Delicacy")
        .selected_color(theme.text_color_primary)
        .selected_bg(hex(0xFFD100))
        .border_radius(16.0)
        .options(["Delicacy", "Desserts&Drinks", "Fresh foods", "Supermarket"])
        .build(cx)
}

struct CustomDayRecord {
    my_label: &'static str,
    my_value: &'static str,
    my_disabled: bool,
}

fn build_props(cx: &UiCtx) -> El {
    let records = [
        CustomDayRecord { my_label: "Mon", my_value: "Mon", my_disabled: true },
        CustomDayRecord { my_label: "Tue", my_value: "Tue", my_disabled: false },
        CustomDayRecord { my_label: "Wed", my_value: "Wed", my_disabled: true },
        CustomDayRecord { my_label: "Thu", my_value: "Thu", my_disabled: false },
        CustomDayRecord { my_label: "Fri", my_value: "Fri", my_disabled: true },
        CustomDayRecord { my_label: "Sat", my_value: "Sat", my_disabled: false },
        CustomDayRecord { my_label: "Sun", my_value: "Sun", my_disabled: false },
    ];
    let mapped = records.into_iter().map(|r| {
        SegmentedOption::pair(r.my_label, r.my_value).disabled(r.my_disabled)
    });

    Segmented::new()
        .key("doc-seg-props")
        .default_value("Mon")
        .options(mapped)
        .build(cx)
}

const SEGMENTED_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "options", desc: "List of selectable options", ty: "IntoIterator<SegmentedOption>", default: "[]" },
    ApiRow { name: "value", desc: "Controlled selected value", ty: "String", default: "None" },
    ApiRow { name: "default_value", desc: "Initial value in uncontrolled WidgetStore mode", ty: "String", default: "None" },
    ApiRow { name: "direction", desc: "Horizontal or vertical layout orientation", ty: "SegmentedDirection", default: "Horizontal" },
    ApiRow { name: "size", desc: "Control height preset (inherits FieldScope)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "block", desc: "Expand to fit parent container width", ty: "bool", default: "false" },
    ApiRow { name: "disabled", desc: "Disable all options (inherits FieldScope)", ty: "bool", default: "false" },
    ApiRow { name: "aria_label", desc: "Accessible radiogroup label", ty: "String", default: "\"segmented\"" },
    ApiRow { name: "selected_color", desc: "Text color on the active option", ty: "Color", default: "color_white" },
    ApiRow { name: "selected_bg", desc: "Sliding thumb background color", ty: "Color", default: "primary.base" },
    ApiRow { name: "selected_disabled_bg", desc: "Thumb color when selected option is disabled", ty: "Color", default: "primary.light_5" },
    ApiRow { name: "track_bg", desc: "Outer track background color", ty: "Color", default: "fill_color_light" },
    ApiRow { name: "border_radius", desc: "Outer track corner radius (inner subtracts 2px)", ty: "f32", default: "border_radius_base" },
    ApiRow { name: "render_option", desc: "Custom item renderer (#default slot)", ty: "Fn(&SegmentedOption, bool, bool, &UiCtx) -> El", default: "None" },
    ApiRow { name: "on_change", desc: "Callback invoked when selected value changes", ty: "Fn(&mut S, &str)", default: "None" },
];

const OPTION_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Underlying selection value", ty: "String", default: "required" },
    ApiRow { name: "label", desc: "Display label text or custom Slot", ty: "Slot", default: "same as value" },
    ApiRow { name: "disabled", desc: "Disable this individual option", ty: "bool", default: "false" },
];
