//! Interactive Element Plus `2.14.10` `Input` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/input/{basic,disabled,clearable,clear-icon,formatter,password,with-icon,textarea,auto-sizing-textarea,mixed-input,various-size,length-limiting,count-graphemes}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::form::{Input, InputAutoSize, InputType, WordLimitPosition};
use element_plus_rune::icons;
use element_plus_rune::navigation::{Dropdown, DropdownItem, DropdownTrigger};
use element_plus_rune::prelude::*;
use rune::{Cursor, El, Tx, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

#[derive(Clone, Debug, PartialEq, Eq)]
struct MixedSelectLabel(String);

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过鼠标或键盘输入字符，完整对齐 Element Plus 2.14.10 的清空按钮、密码切换、前后缀图标、复合型输入框、文本域自适应、字数统计与自定义字素计数。"
    } else {
        "Input data using mouse or keyboard, matching Element Plus 2.14.10 clearable, password toggle, prefix/suffix icons & slots, compound prepend/append groups, autosize textarea, word limits, and grapheme counting."
    };

    col()
        .key("ep-doc-input")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "input-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Standard uncontrolled single-line text input backed by TextEditPool and WidgetStore.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Disabled input uses muted surface tokens, not-allowed cursor, and blocks editing.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-clearable",
            if is_zh { "一键清空 (clearable)" } else { "Clearable" },
            "Shows FieldClearButton on hover or focus when non-empty for both text input and textarea.",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-clear-icon",
            if is_zh { "自定义清空图标 (clear-icon)" } else { "Custom clear icon" },
            "Replace the default CircleCloseFilled clear glyph with any synced IconSource such as CloseBold.",
            build_clear_icon(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-formatter",
            if is_zh { "格式化 (formatter)" } else { "Formatter" },
            "Display currency-formatted text via `formatter` and `parser` while preserving raw digits.",
            build_formatter(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-password",
            if is_zh { "密码框 (password)" } else { "Password box" },
            "Toggleable password masking with default View/Hide icon and custom Lock/Unlock slot (without preserve_focus_on_press).",
            build_password(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-with-icon",
            if is_zh { "带图标的输入框 (with-icon)" } else { "Input with icon" },
            "Leading and trailing icons via `prefix_icon`/`suffix_icon` attributes or custom `prefix`/`suffix` slots.",
            build_with_icon(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-textarea",
            if is_zh { "文本域 (textarea)" } else { "Textarea" },
            "Multi-line textarea with Enter inserting newlines and explicit initial row count (`rows(2)`).",
            build_textarea(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-auto-sizing-textarea",
            if is_zh { "自适应文本高度的文本域 (auto-sizing-textarea)" } else { "Autosize Textarea" },
            "Automatic height growth with `autosize(true)` and bounded `autosize_range(2, 4)`.",
            build_auto_sizing_textarea(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-mixed-input",
            if is_zh { "复合型输入框 (mixed-input)" } else { "Mixed input" },
            "Compound `prepend` and `append` slots combining static labels, interactive Dropdown selectors, and icon Buttons.",
            build_mixed_input(s, cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-various-size",
            if is_zh { "不同尺寸 (various-size)" } else { "Sizes" },
            "Official Element Plus heights: Large (40px), Default (32px), and Small (24px), with suffix and prefix icons.",
            build_various_size(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-length-limiting",
            if is_zh { "输入长度限制 (length-limiting)" } else { "Limit length" },
            "Enforced `maxlength` with live `count / max` status displayed inside or outside the field.",
            build_length_limiting(cx),
            cx,
        ))
        .child(demo_card(
            "input-demo-count-graphemes",
            if is_zh { "字素计数 (count-graphemes)" } else { "Count graphemes" },
            "Custom `count_graphemes` callback counts visual Unicode code points without clamping via native maxlength.",
            build_count_graphemes(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Input 属性" } else { "Input Attributes" },
            INPUT_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "clearable" => build_clearable(cx),
        "clear-icon" => build_clear_icon(cx),
        "formatter" => build_formatter(cx),
        "password" => build_password(cx),
        "with-icon" => build_with_icon(cx),
        "textarea" => build_textarea(cx),
        "auto-sizing-textarea" => build_auto_sizing_textarea(cx),
        "mixed-input" => build_mixed_input(s, cx),
        "various-size" => build_various_size(cx),
        "length-limiting" => build_length_limiting(cx),
        "count-graphemes" => build_count_graphemes(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    Input::new("ep-input-basic")
        .width(240.0)
        .placeholder("Please input")
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    Input::new("ep-input-disabled")
        .width(240.0)
        .disabled(true)
        .placeholder("Please input")
        .build(cx)
}

fn build_clearable(cx: &UiCtx) -> El {
    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .items_start()
        .child(
            Input::new("ep-input-clearable-text")
                .width(240.0)
                .placeholder("Please input")
                .default_value("Clear me")
                .clearable(true)
                .build(cx),
        )
        .child(
            Input::new("ep-input-clearable-textarea")
                .textarea()
                .width(240.0)
                .placeholder("Please input")
                .default_value("Clear this textarea")
                .clearable(true)
                .build(cx),
        )
}

fn build_clear_icon(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Input::new("ep-input-clear-icon-text")
                .width(320.0)
                .default_value("Custom clear icon")
                .placeholder("Custom clear icon")
                .clearable(true)
                .clear_icon(&icons::CLOSE_BOLD)
                .build(cx),
        )
        .child(
            Input::new("ep-input-clear-icon-textarea")
                .textarea()
                .width(320.0)
                .default_value("Custom clear icon")
                .placeholder("Custom clear icon")
                .clearable(true)
                .clear_icon(&icons::CLOSE_BOLD)
                .build(cx),
        )
}

fn build_formatter(cx: &UiCtx) -> El {
    Input::new("ep-input-formatter")
        .width(240.0)
        .placeholder("Please input")
        .formatter(format_currency)
        .parser(parse_currency)
        .build(cx)
}

fn build_password(cx: &UiCtx) -> El {
    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Input::new("ep-input-password-default")
                .password()
                .width(240.0)
                .placeholder("Please input password")
                .show_password(true)
                .build(cx),
        )
        .child(
            Input::new("ep-input-password-custom")
                .password()
                .width(240.0)
                .placeholder("Please input password")
                .show_password(true)
                .password_icon_renderer(|visible, c| {
                    let ic = if visible { &icons::UNLOCK } else { &icons::LOCK };
                    ElIcon::new(ic)
                        .size(16.0)
                        .color(c.theme().text_color_placeholder)
                        .group_color(c.theme().text_color_secondary)
                        .build(c)
                })
                .build(cx),
        )
}

fn build_with_icon(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(
                    text("Using attributes")
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                )
                .child(
                    row()
                        .w_full()
                        .min_w(0.0)
                        .flex_wrap()
                        .gap(16.0)
                        .child(
                            Input::new("ep-input-icon-attr-suffix")
                                .width(240.0)
                                .placeholder("Pick a date")
                                .suffix_icon(&icons::CALENDAR)
                                .build(cx),
                        )
                        .child(
                            Input::new("ep-input-icon-attr-prefix")
                                .width(240.0)
                                .placeholder("Type something")
                                .prefix_icon(&icons::SEARCH)
                                .build(cx),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(
                    text("Using slots")
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                )
                .child(
                    row()
                        .w_full()
                        .min_w(0.0)
                        .flex_wrap()
                        .gap(16.0)
                        .child(
                            Input::new("ep-input-icon-slot-suffix")
                                .width(240.0)
                                .placeholder("Pick a date")
                                .suffix(Slot::render(|c| {
                                    ElIcon::new(&icons::CALENDAR).size(14.0).build(c)
                                }))
                                .build(cx),
                        )
                        .child(
                            Input::new("ep-input-icon-slot-prefix")
                                .width(240.0)
                                .placeholder("Type something")
                                .prefix(Slot::render(|c| {
                                    ElIcon::new(&icons::SEARCH).size(14.0).build(c)
                                }))
                                .build(cx),
                        ),
                ),
        )
}

fn build_textarea(cx: &UiCtx) -> El {
    Input::new("ep-input-textarea")
        .input_type(InputType::Textarea)
        .width(240.0)
        .rows(2)
        .placeholder("Please input")
        .build(cx)
}

fn build_auto_sizing_textarea(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Input::new("ep-input-autosize-auto")
                .textarea()
                .width(240.0)
                .autosize_spec(InputAutoSize::Auto)
                .placeholder("Please input")
                .build(cx),
        )
        .child(
            Input::new("ep-input-autosize-range")
                .textarea()
                .width(240.0)
                .autosize_range(2, 4)
                .placeholder("Please input")
                .build(cx),
        )
}

fn build_mixed_select_slot(slot_key: &str, s: &GalleryState, cx: &UiCtx) -> Slot {
    let theme = cx.theme();
    let store = s.store.clone();
    let scope = "gallery/input-mixed";
    let current = store
        .get::<MixedSelectLabel>(scope, slot_key)
        .map(|st| st.0)
        .unwrap_or_else(|| "Select".to_owned());
    let key_owned = slot_key.to_owned();
    let text_color = if current == "Select" {
        theme.text_color_placeholder
    } else {
        theme.text_color_regular
    };

    let trigger = row()
        .w(115.0)
        .h_full()
        .px(12.0)
        .justify_between()
        .center_y()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .child(
            text(current)
                .font(theme.font_base())
                .color(text_color)
                .truncate()
                .shrink_by(0.0),
        )
        .child(
            ElIcon::new(&icons::ARROW_DOWN)
                .size(12.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        );

    let dropdown = Dropdown::new(format!("ep-input-mixed-dd-{slot_key}"))
        .trigger(DropdownTrigger::Click)
        .trigger_el(trigger)
        .item(DropdownItem::new("Restaurant").command("Restaurant"))
        .item(DropdownItem::new("Order No.").command("Order No."))
        .item(DropdownItem::new("Tel").command("Tel"))
        .on_command_any(move |cmd, tx: &mut Tx| {
            store.set(scope, &key_owned, MixedSelectLabel(cmd.to_owned()));
            tx.instant();
        })
        .build(cx);

    Slot::el(dropdown)
}

fn build_mixed_input(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let search_btn = |key: &str| {
        Slot::el(
            Button::icon_only(&icons::SEARCH)
                .key(key.to_owned())
                .text(true)
                .tooltip("Search")
                .on_press(|_: &mut GalleryState| {})
                .build(cx),
        )
    };

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Input::new("ep-input-mixed-prepend")
                .max_width(600.0)
                .placeholder("Please input")
                .prepend("Http://")
                .build(cx),
        )
        .child(
            Input::new("ep-input-mixed-append")
                .max_width(600.0)
                .placeholder("Please input")
                .append(".com")
                .build(cx),
        )
        .child(
            Input::new("ep-input-mixed-select-pre")
                .max_width(600.0)
                .placeholder("Please input")
                .prepend(build_mixed_select_slot("sel-a", s, cx))
                .prepend_bg(theme.fill_color_blank)
                .prepend_padding_x(0.0)
                .append(search_btn("ep-input-mixed-btn-a"))
                .append_padding_x(6.0)
                .build(cx),
        )
        .child(
            Input::new("ep-input-mixed-select-app")
                .max_width(600.0)
                .placeholder("Please input")
                .prepend(search_btn("ep-input-mixed-btn-b"))
                .prepend_padding_x(6.0)
                .append(build_mixed_select_slot("sel-b", s, cx))
                .append_bg(theme.fill_color_blank)
                .append_padding_x(0.0)
                .build(cx),
        )
}

fn build_various_size(cx: &UiCtx) -> El {
    let sizes = [
        (ComponentSize::Large, "lg"),
        (ComponentSize::Default, "md"),
        (ComponentSize::Small, "sm"),
    ];
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, id)| {
                    Input::new(format!("ep-input-sz-plain-{id}"))
                        .width(240.0)
                        .size(sz)
                        .placeholder("Please Input")
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, id)| {
                    Input::new(format!("ep-input-sz-suffix-{id}"))
                        .width(240.0)
                        .size(sz)
                        .placeholder("Please Input")
                        .suffix_icon(&icons::SEARCH)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, id)| {
                    Input::new(format!("ep-input-sz-prefix-{id}"))
                        .width(240.0)
                        .size(sz)
                        .placeholder("Please Input")
                        .prefix_icon(&icons::SEARCH)
                        .build(cx)
                })),
        )
}

fn build_length_limiting(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .gap(16.0)
                .child(
                    Input::new("ep-input-limit-text-in")
                        .width(240.0)
                        .maxlength(10)
                        .show_word_limit(true)
                        .placeholder("Please input")
                        .build(cx),
                )
                .child(
                    Input::new("ep-input-limit-text-out")
                        .width(240.0)
                        .maxlength(10)
                        .show_word_limit(true)
                        .word_limit_position(WordLimitPosition::Outside)
                        .placeholder("Please input")
                        .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .gap(16.0)
                .child(
                    Input::new("ep-input-limit-ta-in")
                        .textarea()
                        .width(240.0)
                        .maxlength(30)
                        .show_word_limit(true)
                        .placeholder("Please input")
                        .build(cx),
                )
                .child(
                    Input::new("ep-input-limit-ta-out")
                        .textarea()
                        .width(240.0)
                        .maxlength(30)
                        .show_word_limit(true)
                        .word_limit_position(WordLimitPosition::Outside)
                        .placeholder("Please input")
                        .build(cx),
                ),
        )
}

fn build_count_graphemes(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(
            Input::new("ep-input-graphemes-text")
                .maxlength(10)
                .default_value("😀😁")
                .show_word_limit(true)
                .count_graphemes(|v| v.chars().count())
                .placeholder("Please input")
                .build(cx),
        )
        .child(
            Input::new("ep-input-graphemes-ta")
                .textarea()
                .maxlength(20)
                .default_value("😀😁")
                .show_word_limit(true)
                .count_graphemes(|v| v.chars().count())
                .placeholder("Please input")
                .build(cx),
        )
}

fn parse_currency(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect()
}

fn format_currency(raw: &str) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (raw, None),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let int_fmt: String = grouped.chars().rev().collect();
    match frac_part {
        Some(f) => format!("$ {int_fmt}.{f}"),
        None => format!("$ {int_fmt}"),
    }
}

const INPUT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "input_type", desc: "Input type (Text, Password, Textarea, etc.)", ty: "InputType", default: "Text" },
    ApiRow { name: "size", desc: "Input box size (inherits FieldScope)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "variant", desc: "FieldChrome surface variant", ty: "Variant", default: "Outlined" },
    ApiRow { name: "disabled", desc: "Whether to disable (monotonic FieldScope)", ty: "bool", default: "false" },
    ApiRow { name: "readonly", desc: "Read-only input state", ty: "bool", default: "false" },
    ApiRow { name: "clearable", desc: "Show clear button via FieldClearButton", ty: "bool", default: "false" },
    ApiRow { name: "clear_icon", desc: "Custom clear icon", ty: "IconSource", default: "CIRCLE_CLOSE_FILLED" },
    ApiRow { name: "show_password", desc: "Toggleable password visibility icon", ty: "bool", default: "false" },
    ApiRow { name: "show_word_limit", desc: "Show word count when maxlength is set", ty: "bool", default: "false" },
    ApiRow { name: "word_limit_position", desc: "Word counter placement", ty: "WordLimitPosition", default: "Inside" },
    ApiRow { name: "maxlength", desc: "Maximum input length", ty: "Option<usize>", default: "None" },
    ApiRow { name: "count_graphemes", desc: "Custom grapheme counter", ty: "Fn(&str) -> usize", default: "None" },
    ApiRow { name: "placeholder", desc: "Placeholder (lazy from cx.locale())", ty: "Option<String>", default: "None" },
    ApiRow { name: "rows", desc: "Textarea row count", ty: "usize", default: "2" },
    ApiRow { name: "autosize", desc: "Adaptive textarea height", ty: "InputAutoSize", default: "None" },
    ApiRow { name: "prefix_icon / suffix_icon", desc: "Leading or trailing SVG icon", ty: "IconSource", default: "None" },
    ApiRow { name: "prefix / suffix", desc: "Inheriting .color() affix slots", ty: "Slot", default: "None" },
    ApiRow { name: "prepend / append", desc: "Compound input group slots", ty: "Slot", default: "None" },
    ApiRow { name: "formatter / parser", desc: "Display formatter and parser pair", ty: "Fn(&str) -> String", default: "None" },
    ApiRow { name: "validate_status", desc: "Validation status (inherits FieldScope)", ty: "Option<ValidateStatus>", default: "None" },
];
