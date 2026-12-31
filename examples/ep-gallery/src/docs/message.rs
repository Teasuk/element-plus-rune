//! Interactive Element Plus `2.14.10` `Message` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/message/{basic,different-types,closable,plain,grouping,raw-html,placement}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::message::{
    Message, MessageController, MessageItem, MessagePlacement, MessageType,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TextStyle, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ctrl = MessageController::for_ctx(cx);
    ctrl.emit_all(cx);
    let active_count = ctrl.len();

    let subtitle = if is_zh {
        "常用于主动操作后的反馈提示，完整对齐 Element Plus 2.14.10 的语义色、plain、可关闭、消息分组角标、居中与 6 方向位置。"
    } else {
        "Used to show feedback after an activity, matching Element Plus 2.14.10 semantic types, plain surfaces, close button, grouping badge counts, centered layout, and 6-way placements."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "当前显示" } else { "Active" },
                active_count
            ),
            if active_count > 0 {
                theme.primary.light_9
            } else {
                theme.fill_color_light
            },
            if active_count > 0 {
                theme.primary.base
            } else {
                theme.text_color_secondary
            },
            Some(if active_count > 0 {
                theme.primary.light_5
            } else {
                theme.border_color_lighter
            }),
            cx,
        ))
        .child(
            Button::new(if is_zh { "关闭全部" } else { "Close all" })
                .key("msg-close-all-btn")
                .plain(true)
                .size(ComponentSize::Small)
                .disabled(active_count == 0)
                .on_press_handler(ctrl.build_dismiss_all_handler())
                .build(cx),
        );

    col()
        .key("ep-doc-message")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "msg-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Displays a top-centered info message or a custom Slot (VNode) rich message.",
            build_basic(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-types",
            if is_zh { "不同状态 (types)" } else { "Different types" },
            "Trigger Primary, Success, Warning, Info, and Error feedback messages with synced icons.",
            build_types(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-closable",
            if is_zh { "可关闭 (closable)" } else { "Closable" },
            "Add `show_close(true)` to render a keyboard-focus-only close button (`duration(0)` disables auto-close).",
            build_closable(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-plain",
            if is_zh { "素雅样式 (plain)" } else { "Plain" },
            "Plain messages use `bg_color_overlay` and `box_shadow_light` matching `theme-chalk`.",
            build_plain(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-grouping",
            if is_zh { "分组消息合并 (grouping)" } else { "Grouping" },
            "Repeated triggers with `grouping(true)` merge into a single toast and increment its badge count.",
            build_grouping(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-raw-html",
            if is_zh { "使用 HTML 片段 (raw-html)" } else { "Use HTML string" },
            "Enable `dangerously_use_html_string(true)` to render a safe structured HTML subset (`strong`, `i`, `em`, `span[style=color]`, `p`, `br`, `a[href]`).",
            build_raw_html(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-centered",
            if is_zh { "文字居中 (centered)" } else { "Centered" },
            "Center toast content horizontally with `center(true)`.",
            build_centered(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "msg-demo-placement",
            if is_zh { "自定义位置 (placement)" } else { "Placement" },
            "Stack messages at Top, Top Left, Top Right, Bottom, Bottom Left, or Bottom Right.",
            build_placement(&ctrl, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Message / MessageItem 属性" } else { "Message / MessageItem Attributes" },
            MESSAGE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let ctrl = MessageController::for_ctx(cx);
    ctrl.emit_all(cx);
    Some(match demo_id {
        "basic" => build_basic(&ctrl, cx),
        "types" => build_types(&ctrl, cx),
        "closable" => build_closable(&ctrl, cx),
        "plain" => build_plain(&ctrl, cx),
        "grouping" => build_grouping(&ctrl, cx),
        "raw-html" => build_raw_html(&ctrl, cx),
        "centered" => build_centered(&ctrl, cx),
        "placement" => build_placement(&ctrl, cx),
        _ => return None,
    })
}

fn custom_vnode_slot() -> Slot {
    Slot::render(|cx| {
        let theme = cx.theme();
        let base_font = TextStyle::new(theme.font_size_base, 400.0).lh(theme.font_size_base);
        let italic_font = base_font.italic();
        row()
            .gap(4.0)
            .center_y()
            .child(
                text("Message can be ")
                    .font(base_font)
                    .color(theme.text_color_regular),
            )
            .child(
                text("VNode")
                    .font(italic_font)
                    .color(hex(0x008080)),
            )
    })
    .with_search_text("Message can be VNode")
}

fn build_basic(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Button::new("Show message")
                        .key("msg-btn-basic-open")
                        .plain(true)
                        .on_press_handler(
                            ctrl.build_handler(|| MessageItem::info("This is a message.")),
                        )
                        .build(cx),
                )
                .child(
                    Button::new("VNode")
                        .key("msg-btn-basic-vnode")
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::info(custom_vnode_slot())
                        }))
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Message::info("This is a message.")
                        .key("msg-preview-basic-info")
                        .build(cx),
                )
                .child(
                    Message::info(custom_vnode_slot())
                        .key("msg-preview-basic-vnode")
                        .build(cx),
                ),
        )
}

fn type_label_and_copy(ty: MessageType) -> (&'static str, &'static str) {
    match ty {
        MessageType::Primary => ("Primary", "This is a primary message."),
        MessageType::Success => ("Success", "Congrats, this is a success message."),
        MessageType::Warning => ("Warning", "Warning, this is a warning message."),
        MessageType::Info => ("Info", "This is an info message."),
        MessageType::Error => ("Error", "Oops, this is an error message."),
    }
}

fn build_types(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .children(MessageType::ALL.into_iter().map(|ty| {
                    let (label, copy) = type_label_and_copy(ty);
                    Button::new(label)
                        .key(format!("msg-btn-type-{}", ty.as_str()))
                        .plain(true)
                        .on_press_handler(
                            ctrl.build_handler(move || MessageItem::new(copy).message_type(ty)),
                        )
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .children(MessageType::ALL.into_iter().map(|ty| {
                    let (_, copy) = type_label_and_copy(ty);
                    Message::new(copy)
                        .key(format!("msg-preview-type-{}", ty.as_str()))
                        .message_type(ty)
                        .build(cx)
                })),
        )
}

fn build_closable(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .children(MessageType::ALL.into_iter().map(|ty| {
                    let (label, copy) = type_label_and_copy(ty);
                    Button::new(label)
                        .key(format!("msg-btn-close-{}", ty.as_str()))
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(move || {
                            MessageItem::new(copy).message_type(ty).show_close(true)
                        }))
                        .build(cx)
                }))
                .child(
                    Button::new("Won't close automatically")
                        .key("msg-btn-close-persist")
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::info(
                                "Oops, this is a message that does not automatically close.",
                            )
                            .show_close(true)
                            .duration(0)
                        }))
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Message::success("Congrats, this is a closable success message.")
                        .key("msg-preview-closable-success")
                        .show_close(true)
                        .build(cx),
                )
                .child(
                    Message::warning("Warning, press Close or Escape to dismiss.")
                        .key("msg-preview-closable-warning")
                        .show_close(true)
                        .build(cx),
                ),
        )
}

fn build_plain(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .children(MessageType::ALL.into_iter().map(|ty| {
                    let (label, copy) = type_label_and_copy(ty);
                    Button::new(label)
                        .key(format!("msg-btn-plain-{}", ty.as_str()))
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(move || {
                            MessageItem::new(copy).message_type(ty).plain(true)
                        }))
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .children(MessageType::ALL.into_iter().map(|ty| {
                    let (_, copy) = type_label_and_copy(ty);
                    Message::new(copy)
                        .key(format!("msg-preview-plain-{}", ty.as_str()))
                        .message_type(ty)
                        .plain(true)
                        .build(cx)
                })),
        )
}

fn build_grouping(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Button::new("Show grouped success")
                        .key("msg-btn-group-success")
                        .plain(true)
                        .icon(&icons::SUCCESS_FILLED)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::success("This is a message.")
                                .grouping(true)
                                .show_close(true)
                        }))
                        .build(cx),
                )
                .child(
                    Button::new("Show grouped error")
                        .key("msg-btn-group-error")
                        .plain(true)
                        .icon(&icons::CIRCLE_CLOSE_FILLED)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::error("This is a message.")
                                .grouping(true)
                                .show_close(true)
                        }))
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .child(
                    Message::success("This is a message.")
                        .key("msg-preview-grouping")
                        .grouping(true)
                        .repeat_num(3)
                        .show_close(true)
                        .build(cx),
                ),
        )
}

fn build_raw_html(ctrl: &MessageController, cx: &UiCtx) -> El {
    let html_sample = "<strong>This is <i>HTML</i> string</strong>";
    col()
        .w_full()
        .gap(12.0)
        .child(
            row().flex_wrap().gap(10.0).child(
                Button::new("Use HTML string")
                    .key("msg-btn-raw-html-open")
                    .plain(true)
                    .on_press_handler(ctrl.build_handler(move || {
                        MessageItem::info(html_sample).dangerously_use_html_string(true)
                    }))
                    .build(cx),
            ),
        )
        .child(
            row().flex_wrap().gap(10.0).child(
                Message::info(html_sample)
                    .key("msg-preview-raw-html")
                    .dangerously_use_html_string(true)
                    .build(cx),
            ),
        )
}

fn build_centered(ctrl: &MessageController, cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Button::new("Centered text")
                        .key("msg-btn-center-basic")
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::info("Centered text").center(true)
                        }))
                        .build(cx),
                )
                .child(
                    Button::new("Centered with close")
                        .key("msg-btn-center-close")
                        .plain(true)
                        .on_press_handler(ctrl.build_handler(|| {
                            MessageItem::success("Centered success message")
                                .center(true)
                                .show_close(true)
                        }))
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .child(
                    Message::info("Centered text")
                        .key("msg-preview-centered")
                        .center(true)
                        .show_close(true)
                        .build(cx),
                ),
        )
}

fn build_placement(ctrl: &MessageController, cx: &UiCtx) -> El {
    let presets = [
        (MessagePlacement::Top, "Top", MessageType::Success),
        (MessagePlacement::TopLeft, "Top Left", MessageType::Info),
        (MessagePlacement::TopRight, "Top Right", MessageType::Primary),
        (MessagePlacement::Bottom, "Bottom", MessageType::Warning),
        (MessagePlacement::BottomLeft, "Bottom Left", MessageType::Warning),
        (MessagePlacement::BottomRight, "Bottom Right", MessageType::Error),
    ];

    row()
        .flex_wrap()
        .gap(10.0)
        .children(presets.into_iter().map(|(placement, label, ty)| {
            Button::new(label)
                .key(format!("msg-btn-place-{}", placement.as_str()))
                .plain(true)
                .on_press_handler(ctrl.build_handler(move || {
                    MessageItem::new(format!("This is a message from {}", placement.as_str()))
                        .message_type(ty)
                        .placement(placement)
                        .show_close(true)
                }))
                .build(cx)
        }))
}

const MESSAGE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "message", desc: "Message text or custom Slot (VNode)", ty: "Slot", default: "\"\"" },
    ApiRow { name: "message_type", desc: "Semantic message type", ty: "MessageType", default: "Info" },
    ApiRow { name: "plain", desc: "Use elevated overlay surface and light shadow", ty: "bool", default: "false" },
    ApiRow { name: "show_close", desc: "Show keyboard-focus-only CloseIconButton", ty: "bool", default: "false" },
    ApiRow { name: "center", desc: "Center content horizontally inside toast", ty: "bool", default: "false" },
    ApiRow { name: "duration", desc: "Configured display duration in ms (0 = persistent)", ty: "u64", default: "3000" },
    ApiRow { name: "offset", desc: "Distance from viewport top/bottom edge in pt", ty: "f32", default: "16.0" },
    ApiRow { name: "placement", desc: "Viewport anchor corner or edge", ty: "MessagePlacement", default: "Top" },
    ApiRow { name: "grouping", desc: "Merge identical plain-text messages into a badge count", ty: "bool", default: "false" },
    ApiRow { name: "repeat_num", desc: "Initial badge count shown when > 1", ty: "usize", default: "1" },
    ApiRow { name: "dangerously_use_html_string", desc: "Parse safe HTML subset into styled spans", ty: "bool", default: "false" },
    ApiRow { name: "icon", desc: "Custom icon overriding type default", ty: "Option<IconSource>", default: "None" },
    ApiRow { name: "on_close", desc: "Dismiss callback (composed with queue removal)", ty: "Option<TxHandler>", default: "None" },
    ApiRow { name: "MessageController", desc: "WidgetStore-backed queue with push/dismiss/close_all/emit_all", ty: "struct", default: "-" },
    ApiRow { name: "max", desc: "Max concurrent messages per placement", ty: "Option<usize>", default: "None" },
];
