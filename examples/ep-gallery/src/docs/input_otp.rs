//! Interactive Element Plus `2.14.10` `InputOtp` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/input-otp/{basic,custom-length,types,sizes,disabled,mask,separator,validator}.vue`.
//! Every demo stores feedback strings in `cx.store()` so all instances remain genuinely interactive.

use element_plus_rune::form::input_otp::{InputOtp, InputOtpType};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const OTP_DOC_SCOPE: &str = "ep-doc-input-otp";
const KEY_BASIC_VAL: &str = "basic-val";
const KEY_MASK_VAL: &str = "mask-val";
const KEY_NUM_VAL: &str = "num-val";
const KEY_ALPHA_VAL: &str = "alpha-val";
const KEY_LAST_FINISH: &str = "last-finish";

fn read_doc_str(cx: &UiCtx, key: &str, default: &str) -> String {
    cx.store()
        .get_or_insert_with(OTP_DOC_SCOPE, key, || default.to_owned())
}

fn wire_feedback(otp: InputOtp, cx: &UiCtx, val_key: &'static str, record_finish: bool) -> InputOtp {
    let store_u = cx.store().clone();
    let mut otp = otp.on_update_any(move |v, _| {
        store_u.set(OTP_DOC_SCOPE, val_key, v.to_owned());
    });
    if record_finish {
        let store_f = cx.store().clone();
        otp = otp.on_finish_any(move |v, _| {
            store_f.set(OTP_DOC_SCOPE, KEY_LAST_FINISH, v.to_owned());
        });
    }
    otp
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于输入一次性验证码（OTP），完整对齐 Element Plus 2.14.10 的长度、outlined/filled/underlined 风格、尺寸、禁用/只读、掩码、分隔符、校验与粘贴分发。"
    } else {
        "Used to enter a one-time password (OTP), matching Element Plus 2.14.10 length, outlined/filled/underlined types, sizes, disabled/readonly, mask, separator, validation, and paste distribution."
    };

    let last_finish = read_doc_str(cx, KEY_LAST_FINISH, "—");
    let status_bar = row().flex_wrap().gap(8.0).center_y().child(pill_badge(
        &format!(
            "{}: {}",
            if is_zh { "最近完成" } else { "Last finish" },
            last_finish
        ),
        theme.success.light_9,
        theme.success.base,
        Some(theme.success.light_5),
        cx,
    ));

    col()
        .key("ep-doc-input-otp")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "input-otp-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "默认 6 位输入框；支持方向键、Home/End、Backspace/Delete 与 Ctrl/Cmd+V 粘贴分发，仅高亮当前真正聚焦的单元格。"
            } else {
                "Default 6-cell OTP input supporting arrows, Home/End, Backspace/Delete, and Ctrl/Cmd+V paste distribution; highlights only the genuinely focused cell."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-custom-length",
            if is_zh { "自定义长度 (custom-length)" } else { "Custom Length" },
            if is_zh {
                "通过 `length` 属性自定义验证码位数（4 位 / 8 位）。"
            } else {
                "Customize the number of input cells via `length` (4 and 8 shown)."
            },
            build_custom_length(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-types",
            if is_zh { "不同风格 (types)" } else { "Types" },
            if is_zh {
                "支持 `outlined`（默认）、`filled` 与 `underlined` 三种样式。"
            } else {
                "Three types are available: `outlined` (default), `filled`, and `underlined`."
            },
            build_types(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-sizes",
            if is_zh { "不同尺寸 (sizes)" } else { "Sizes" },
            if is_zh {
                "支持 `large` (40px)、`default` (32px) 与 `small` (24px) 三种尺寸。"
            } else {
                "Three sizes matching Element Plus height tokens: `large` (40px), `default` (32px), and `small` (24px)."
            },
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-disabled",
            if is_zh { "禁用与只读 (disabled)" } else { "Disabled & Readonly" },
            if is_zh {
                "禁用态阻断交互并应用禁用令牌；只读态保留聚焦与方向键导航，但忽略编辑与粘贴。"
            } else {
                "Disabled cells block interaction with muted tokens; readonly cells stay focusable and navigable while ignoring edits."
            },
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-mask",
            if is_zh { "密码掩码 (mask)" } else { "Mask" },
            if is_zh {
                "设置 `mask(true)` 将已输入字符渲染为圆点，同时保留底层真实值。"
            } else {
                "Set `mask(true)` to obscure characters with centered dots while keeping the underlying value intact."
            },
            build_mask(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-separator",
            if is_zh { "分隔符 (separator)" } else { "Separator" },
            if is_zh {
                "支持固定分隔符字符串或基于索引的动态分隔符函数。"
            } else {
                "Customize separators with a fixed string or a per-index closure."
            },
            build_separator(cx),
            cx,
        ))
        .child(demo_card(
            "input-otp-demo-validator",
            if is_zh { "自定义校验 (validator)" } else { "Custom Validation" },
            if is_zh {
                "内置 `numeric_only(true)` 仅允许数字输入与粘贴，也可传入 `validator` 仅允许字母。"
            } else {
                "Use `numeric_only(true)` for digits only or pass a custom `validator` closure for letters only."
            },
            build_validator(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "InputOtp 属性" } else { "InputOtp Attributes" },
            INPUT_OTP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "custom-length" => build_custom_length(cx),
        "types" => build_types(cx),
        "sizes" => build_sizes(cx),
        "disabled" => build_disabled(cx),
        "mask" => build_mask(cx),
        "separator" => build_separator(cx),
        "validator" => build_validator(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let val = read_doc_str(cx, KEY_BASIC_VAL, "123");
    let otp = wire_feedback(
        InputOtp::new().key("doc-otp-basic").default_value("123"),
        cx,
        KEY_BASIC_VAL,
        true,
    );
    col()
        .w_full()
        .gap(16.0)
        .child(otp.build(cx))
        .child(
            text(format!("Value: {val}"))
                .font(theme.font_sm())
                .color(theme.text_color_regular)
                .selectable(true),
        )
}

fn build_custom_length(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(20.0)
        .child(InputOtp::new().key("doc-otp-len-4").length(4).build(cx))
        .child(InputOtp::new().key("doc-otp-len-8").length(8).build(cx))
}

fn build_types(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let lbl = |s: &'static str| {
        text(s)
            .font(theme.font_sm())
            .color(theme.text_color_secondary)
    };
    col()
        .w_full()
        .gap(20.0)
        .child(
            col()
                .gap(8.0)
                .child(lbl("Outlined (Default)"))
                .child(
                    InputOtp::new()
                        .key("doc-otp-type-outlined")
                        .input_type(InputOtpType::Outlined)
                        .build(cx),
                ),
        )
        .child(
            col().gap(8.0).child(lbl("Filled")).child(
                InputOtp::new()
                    .key("doc-otp-type-filled")
                    .input_type(InputOtpType::Filled)
                    .build(cx),
            ),
        )
        .child(
            col().gap(8.0).child(lbl("Underlined")).child(
                InputOtp::new()
                    .key("doc-otp-type-underlined")
                    .input_type(InputOtpType::Underlined)
                    .build(cx),
            ),
        )
}

fn build_sizes(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let lbl = |s: &'static str| {
        text(s)
            .font(theme.font_base().lh(21.0))
            .color(theme.text_color_secondary)
    };
    col()
        .w_full()
        .gap(20.0)
        .child(
            col().gap(8.0).child(lbl("Large")).child(
                InputOtp::new()
                    .key("doc-otp-size-large")
                    .size(ComponentSize::Large)
                    .build(cx),
            ),
        )
        .child(
            col().gap(8.0).child(lbl("Default")).child(
                InputOtp::new()
                    .key("doc-otp-size-default")
                    .size(ComponentSize::Default)
                    .build(cx),
            ),
        )
        .child(
            col().gap(8.0).child(lbl("Small")).child(
                InputOtp::new()
                    .key("doc-otp-size-small")
                    .size(ComponentSize::Small)
                    .build(cx),
            ),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let lbl = |s: &'static str| {
        text(s)
            .font(theme.font_base().lh(21.0))
            .color(theme.text_color_secondary)
            .pb(8.0)
    };
    col()
        .w_full()
        .gap(20.0)
        .child(
            col()
                .gap(12.0)
                .child(lbl("Disabled"))
                .child(
                    InputOtp::new()
                        .key("doc-otp-dis-outlined")
                        .default_value("123")
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    InputOtp::new()
                        .key("doc-otp-dis-filled")
                        .default_value("123")
                        .input_type(InputOtpType::Filled)
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    InputOtp::new()
                        .key("doc-otp-dis-underlined")
                        .default_value("123")
                        .input_type(InputOtpType::Underlined)
                        .disabled(true)
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(12.0)
                .child(lbl("Readonly"))
                .child(
                    InputOtp::new()
                        .key("doc-otp-ro-outlined")
                        .default_value("456")
                        .readonly(true)
                        .build(cx),
                )
                .child(
                    InputOtp::new()
                        .key("doc-otp-ro-filled")
                        .default_value("456")
                        .input_type(InputOtpType::Filled)
                        .readonly(true)
                        .build(cx),
                )
                .child(
                    InputOtp::new()
                        .key("doc-otp-ro-underlined")
                        .default_value("456")
                        .input_type(InputOtpType::Underlined)
                        .readonly(true)
                        .build(cx),
                ),
        )
}

fn build_mask(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let val = read_doc_str(cx, KEY_MASK_VAL, "123");
    let otp = wire_feedback(
        InputOtp::new()
            .key("doc-otp-mask")
            .default_value("123")
            .mask(true),
        cx,
        KEY_MASK_VAL,
        true,
    );
    col()
        .w_full()
        .gap(16.0)
        .child(otp.build(cx))
        .child(
            text(format!("Value: {val}"))
                .font(theme.font_sm())
                .color(theme.text_color_regular)
                .selectable(true),
        )
}

fn build_separator(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(20.0)
        .child(
            InputOtp::new()
                .key("doc-otp-sep-slash")
                .separator("/")
                .build(cx),
        )
        .child(
            InputOtp::new()
                .key("doc-otp-sep-fn")
                .separator_fn(|index| {
                    if (index & 1) != 0 {
                        Some(String::from("—"))
                    } else {
                        None
                    }
                })
                .build(cx),
        )
        .child(
            InputOtp::new()
                .key("doc-otp-sep-dot")
                .separator("•")
                .build(cx),
        )
}

fn build_validator(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let num_val = read_doc_str(cx, KEY_NUM_VAL, "");
    let alpha_val = read_doc_str(cx, KEY_ALPHA_VAL, "");
    let num_otp = wire_feedback(
        InputOtp::new()
            .key("doc-otp-val-numeric")
            .numeric_only(true),
        cx,
        KEY_NUM_VAL,
        true,
    );
    let alpha_otp = wire_feedback(
        InputOtp::new()
            .key("doc-otp-val-letter")
            .validator(|ch, _| ch.is_ascii_alphabetic()),
        cx,
        KEY_ALPHA_VAL,
        true,
    );
    col()
        .w_full()
        .gap(20.0)
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Numbers only")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(num_otp.build(cx))
                .child(
                    text(format!("Value: {num_val}"))
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary),
                ),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Letters only")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(alpha_otp.build(cx))
                .child(
                    text(format!("Value: {alpha_val}"))
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary),
                ),
        )
}

const INPUT_OTP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "key", desc: "Stable element and WidgetStore key", ty: "String", default: "\"input-otp\"" },
    ApiRow { name: "value", desc: "Controlled OTP value (authoritative over internal state)", ty: "Option<String>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial value for uncontrolled WidgetStore mode", ty: "Option<String>", default: "None" },
    ApiRow { name: "length", desc: "Number of OTP character cells", ty: "usize", default: "6" },
    ApiRow { name: "input_type", desc: "Visual style variant of the OTP cells", ty: "InputOtpType", default: "Outlined" },
    ApiRow { name: "size", desc: "Cell height/width/gap preset (inherits FieldScope)", ty: "Option<ComponentSize>", default: "None" },
    ApiRow { name: "status", desc: "Validation border/halo status (inherits FieldScope)", ty: "Option<ValidateStatus>", default: "None" },
    ApiRow { name: "mask", desc: "Mask filled characters with centered dots", ty: "bool", default: "false" },
    ApiRow { name: "numeric_only", desc: "Restrict typed/pasted chars to ASCII digits", ty: "bool", default: "false" },
    ApiRow { name: "validator", desc: "Custom per-character predicate (ch, index) -> bool", ty: "Fn(char, usize) -> bool", default: "None" },
    ApiRow { name: "separator", desc: "Uniform separator text between adjacent cells", ty: "Option<String>", default: "None" },
    ApiRow { name: "separator_fn", desc: "Dynamic per-gap separator resolver", ty: "Fn(usize) -> Option<String>", default: "None" },
    ApiRow { name: "disabled", desc: "Disable all cells (inherits FieldScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "readonly", desc: "Keep focus/navigation while rejecting edits", ty: "bool", default: "false" },
    ApiRow { name: "aria_label", desc: "Group accessible label (defaults to locale)", ty: "Option<String>", default: "None" },
    ApiRow { name: "on_update", desc: "Fires immediately when the value changes", ty: "Fn(&mut S, &str)", default: "None" },
    ApiRow { name: "on_change", desc: "Fires on blur when value changed since focus", ty: "Fn(&mut S, &str)", default: "None" },
    ApiRow { name: "on_finish", desc: "Fires when an update fills all cells", ty: "Fn(&mut S, &str)", default: "None" },
    ApiRow { name: "on_focus", desc: "Fires when focus enters the OTP group", ty: "Fn(&mut S)", default: "None" },
    ApiRow { name: "on_blur", desc: "Fires when focus leaves the OTP group", ty: "Fn(&mut S)", default: "None" },
];
