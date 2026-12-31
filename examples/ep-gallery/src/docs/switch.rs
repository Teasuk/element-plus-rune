//! Interactive Element Plus `2.14.10` `Switch` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/switch/`:
//! `basic`, `sizes`, `text-description`, `custom-icons`, `extended-value-types`,
//! `disabled`, `loading`, `prevent-switching`, `custom-action-icon`, and `custom-action-slot`.

use element_plus_rune::feedback::message::{MessageController, MessageItem};
use element_plus_rune::feedback::tooltip::Tooltip;
use element_plus_rune::form::switch::{Switch, SwitchValue};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const SWITCH_DOC_SCOPE: &str = "ep-doc-switch";
const SIZES_KEY: &str = "sizes-shared";
const EXT_VAL_KEY: &str = "extended-value";
const CUSTOM_ON_HEX: u32 = 0x13CE66;
const CUSTOM_OFF_HEX: u32 = 0xFF4949;

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let msg_ctrl = MessageController::for_ctx(cx);
    msg_ctrl.emit_all(cx);

    let subtitle = if is_zh {
        "表示两种相互对立的状态间的切换，多用于触发「开/关」。完整对齐 Element Plus 2.14.10 的尺寸、内联文字/图标、扩展值类型、禁用/加载与切换前拦截。"
    } else {
        "Switches between two opposing states, matching Element Plus 2.14.10 sizes, inline prompts, custom icons/colors, extended value types, disabled/loading states, and before-change guards."
    };

    let ext_val = cx
        .store()
        .get_or_insert_with(SWITCH_DOC_SCOPE, EXT_VAL_KEY, || SwitchValue::from("100"));

    col()
        .key("ep-doc-switch")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(pill_badge(
                    &format!(
                        "{}: {}",
                        if is_zh { "扩展值" } else { "Extended value" },
                        ext_val
                    ),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
        )
        .child(demo_card(
            "switch-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default primary switch and custom active/inactive colors (`#13ce66` / `#ff4949`).",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-sizes",
            if is_zh { "尺寸 (sizes)" } else { "Sizes" },
            "Large (40px row / 50x24 core), Default (32px / 40x20), and Small (24px / 30x16) sharing synced state.",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-text-description",
            if is_zh { "文字描述 (text-description)" } else { "Text description" },
            "Side labels and `inline_prompt` labels with fixed `width(60)` ellipsis truncation or automatic width expansion.",
            build_text_description(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-custom-icons",
            if is_zh { "自定义图标 (custom-icons)" } else { "Display custom icons" },
            "External and `inline_prompt` icons using official synced `CHECK` and `CLOSE` SVGs.",
            build_custom_icons(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-extended-value-types",
            if is_zh { "扩展的 value 类型 (extended-value-types)" } else { "Extended value types" },
            "String `active_value(\"100\")` and `inactive_value(\"0\")` paired with a live `Tooltip` readout.",
            build_extended_value_types(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Disabled switches use `opacity: 0.6` and `not-allowed` cursor while ignoring presses.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-loading",
            if is_zh { "加载状态 (loading)" } else { "Loading" },
            "Renders an anti-aliased `CircularArc` (`clock = false`) spinner inside the thumb and blocks switching.",
            build_loading(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-prevent-switching",
            if is_zh { "阻止切换 (prevent-switching)" } else { "Prevent switching" },
            "`before_change_handler` approves the first switch and blocks the second while emitting `Message` feedback.",
            build_prevent_switching(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-custom-action-icon",
            if is_zh { "自定义动作图标 (custom-action-icon)" } else { "Custom action icon" },
            "Official `VIEW` and `HIDE` SVG icons rendered inside the sliding circular thumb.",
            build_custom_action_icon(cx),
            cx,
        ))
        .child(demo_card(
            "switch-demo-custom-action-slot",
            if is_zh { "自定义动作插槽 (custom-action-slot)" } else { "Custom action slot" },
            "Custom `T` / `F` elements rendered inside the thumb via `active_action_slot` and `inactive_action_slot`.",
            build_custom_action_slot(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Switch 属性" } else { "Switch Attributes" },
            SWITCH_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "sizes" => build_sizes(cx),
        "text-description" => build_text_description(cx),
        "custom-icons" => build_custom_icons(cx),
        "extended-value-types" => build_extended_value_types(cx),
        "disabled" => build_disabled(cx),
        "loading" => build_loading(cx),
        "prevent-switching" => {
            let msg_ctrl = MessageController::for_ctx(cx);
            msg_ctrl.emit_all(cx);
            build_prevent_switching(&msg_ctrl, cx)
        }
        "custom-action-icon" => build_custom_action_icon(cx),
        "custom-action-slot" => build_custom_action_slot(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Switch::new()
                .key("sw-basic-1")
                .aria_label("Primary switch")
                .default_checked(true)
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-basic-2")
                .aria_label("Custom color switch")
                .default_checked(true)
                .active_color(hex(CUSTOM_ON_HEX))
                .inactive_color(hex(CUSTOM_OFF_HEX))
                .build(cx),
        )
}

fn build_sizes(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let val = store.get_or_insert_with(SWITCH_DOC_SCOPE, SIZES_KEY, || true);
    let make_on_change = |store: WidgetStore| {
        move |next: SwitchValue, _tx: &mut rune::Tx| {
            let b = next.as_bool().unwrap_or(false);
            store.set(SWITCH_DOC_SCOPE, SIZES_KEY, b);
        }
    };

    col()
        .w_full()
        .gap(8.0)
        .child(
            Switch::new()
                .key("sw-size-large")
                .size(ComponentSize::Large)
                .checked(val)
                .active_text("Open")
                .inactive_text("Close")
                .on_change_handler(make_on_change(store.clone()))
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-size-default")
                .checked(val)
                .active_text("Open")
                .inactive_text("Close")
                .on_change_handler(make_on_change(store.clone()))
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-size-small")
                .size(ComponentSize::Small)
                .checked(val)
                .active_text("Open")
                .inactive_text("Close")
                .on_change_handler(make_on_change(store))
                .build(cx),
        )
}

fn build_text_description(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            Switch::new()
                .key("sw-text-1")
                .default_checked(true)
                .active_text("Pay by month")
                .inactive_text("Pay by year")
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-text-2")
                .default_checked(true)
                .active_color(hex(CUSTOM_ON_HEX))
                .inactive_color(hex(CUSTOM_OFF_HEX))
                .active_text("Pay by month")
                .inactive_text("Pay by year")
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Switch::new()
                        .key("sw-text-3")
                        .default_checked(true)
                        .inline_prompt(true)
                        .active_text("是")
                        .inactive_text("否")
                        .build(cx),
                )
                .child(
                    Switch::new()
                        .key("sw-text-4")
                        .default_checked(true)
                        .inline_prompt(true)
                        .active_color(hex(CUSTOM_ON_HEX))
                        .inactive_color(hex(CUSTOM_OFF_HEX))
                        .active_text("Y")
                        .inactive_text("N")
                        .build(cx),
                )
                .child(
                    Switch::new()
                        .key("sw-text-6")
                        .default_checked(true)
                        .width(60.0)
                        .inline_prompt(true)
                        .active_text("超出省略")
                        .inactive_text("超出省略")
                        .build(cx),
                )
                .child(
                    Switch::new()
                        .key("sw-text-5")
                        .default_checked(true)
                        .inline_prompt(true)
                        .active_color(hex(CUSTOM_ON_HEX))
                        .inactive_color(hex(CUSTOM_OFF_HEX))
                        .active_text("完整展示多个内容")
                        .inactive_text("多个内容")
                        .build(cx),
                ),
        )
}

fn build_custom_icons(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            Switch::new()
                .key("sw-icon-outside")
                .aria_label("Custom icon switch")
                .default_checked(true)
                .active_icon(&icons::CHECK)
                .inactive_icon(&icons::CLOSE)
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-icon-inline")
                .aria_label("Inline custom icon switch")
                .default_checked(true)
                .inline_prompt(true)
                .active_icon(&icons::CHECK)
                .inactive_icon(&icons::CLOSE)
                .build(cx),
        )
}

fn build_extended_value_types(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let value = store.get_or_insert_with(SWITCH_DOC_SCOPE, EXT_VAL_KEY, || SwitchValue::from("100"));
    let tip_text = format!("Switch value: {value}");
    let sw = Switch::new()
        .key("sw-ext-value")
        .aria_label("Extended value switch")
        .model_value(value)
        .active_value("100")
        .inactive_value("0")
        .active_color(hex(CUSTOM_ON_HEX))
        .inactive_color(hex(CUSTOM_OFF_HEX))
        .on_change_handler(move |next, _| {
            store.set(SWITCH_DOC_SCOPE, EXT_VAL_KEY, next);
        })
        .build(cx);

    Tooltip::new(tip_text, sw)
        .key("sw-ext-tooltip")
        .placement(Placement::Top)
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Switch::new()
                .key("sw-disabled-true")
                .aria_label("Disabled switch")
                .default_checked(true)
                .disabled(true)
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-disabled-false")
                .aria_label("Enabled switch")
                .default_checked(true)
                .build(cx),
        )
}

fn build_loading(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Switch::new()
                .key("sw-loading-on")
                .aria_label("Loading switch (on)")
                .default_checked(true)
                .loading(true)
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-loading-off")
                .aria_label("Loading switch (off)")
                .default_checked(false)
                .loading(true)
                .build(cx),
        )
}

fn build_prevent_switching(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let ok_ctrl = msg_ctrl.clone();
    let err_ctrl = msg_ctrl.clone();
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Switch::new()
                .key("sw-prevent-allow")
                .aria_label("Allowed switch")
                .default_checked(false)
                .before_change_handler(move |_, _, _| {
                    ok_ctrl.push(MessageItem::success("Switch success"));
                    true
                })
                .build(cx),
        )
        .child(
            Switch::new()
                .key("sw-prevent-block")
                .aria_label("Blocked switch")
                .default_checked(false)
                .before_change_handler(move |_, _, _| {
                    err_ctrl.push(MessageItem::error("Switch failed"));
                    false
                })
                .build(cx),
        )
}

fn build_custom_action_icon(cx: &UiCtx) -> El {
    Switch::new()
        .key("sw-action-icon")
        .aria_label("Custom action icon switch")
        .default_checked(true)
        .active_action_icon(&icons::VIEW)
        .inactive_action_icon(&icons::HIDE)
        .build(cx)
}

fn build_custom_action_slot(cx: &UiCtx) -> El {
    let on_fg = cx.theme().primary.base;
    let off_fg = cx.theme().border_color;
    Switch::new()
        .key("sw-action-slot")
        .aria_label("Custom action slot switch")
        .default_checked(true)
        .active_action_slot(Slot::render(move |ctx| {
            text("T")
                .font(ctx.theme().font_extra_small())
                .color(on_fg)
        }))
        .inactive_action_slot(Slot::render(move |ctx| {
            text("F")
                .font(ctx.theme().font_extra_small())
                .color(off_fg)
        }))
        .build(cx)
}

const SWITCH_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "model_value / checked", desc: "Controlled binding value", ty: "SwitchValue / bool", default: "None" },
    ApiRow { name: "default_value / default_checked", desc: "Initial uncontrolled value in WidgetStore", ty: "SwitchValue / bool", default: "inactive_value" },
    ApiRow { name: "active_value", desc: "Value representing the on state", ty: "SwitchValue", default: "true" },
    ApiRow { name: "inactive_value", desc: "Value representing the off state", ty: "SwitchValue", default: "false" },
    ApiRow { name: "size", desc: "Switch size (`Large`, `Default`, `Small`)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "width", desc: "Explicit core width in logical points", ty: "f32", default: "None" },
    ApiRow { name: "inline_prompt", desc: "Render text or icon inside the track", ty: "bool", default: "false" },
    ApiRow { name: "active_text / inactive_text", desc: "Text shown for on / off states", ty: "String", default: "None" },
    ApiRow { name: "active_icon / inactive_icon", desc: "Icon shown for on / off states (overrides text)", ty: "IconSource", default: "None" },
    ApiRow { name: "active_slot / inactive_slot", desc: "Custom slot for on / off label content", ty: "Slot", default: "None" },
    ApiRow { name: "active_action_icon / inactive_action_icon", desc: "Icon rendered inside the circular thumb", ty: "IconSource", default: "None" },
    ApiRow { name: "active_action_slot / inactive_action_slot", desc: "Custom slot rendered inside the thumb", ty: "Slot", default: "None" },
    ApiRow { name: "active_color / inactive_color", desc: "Custom track colors for on / off states", ty: "Color", default: "primary / border_color" },
    ApiRow { name: "border_color", desc: "Custom core border color override", ty: "Color", default: "track color" },
    ApiRow { name: "loading", desc: "Show `CircularArc` spinner and block switching", ty: "bool", default: "false" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "before_change / before_change_handler", desc: "Guard invoked before toggling; return false to veto", ty: "Fn -> bool", default: "None" },
    ApiRow { name: "on_change / on_change_value / on_change_handler", desc: "Callbacks fired when toggled", ty: "Fn(val)", default: "None" },
];
