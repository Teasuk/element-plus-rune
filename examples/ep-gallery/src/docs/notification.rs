//! Interactive Element Plus `2.14.10` `Notification` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/notification/{basic,different-types,positioning,offsetting,no-close}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::feedback::notification::{
    NotificationController, NotificationOptions, NotificationPosition, NotificationType,
};
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const CTRL_KEY: &str = "ep-gallery-notification-ctrl";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ctrl = NotificationController::from_ctx(cx, CTRL_KEY);
    let active_count = ctrl.len();

    let subtitle = if is_zh {
        "悬浮出现在页面角落，显示全局的通知提醒消息。对齐 Element Plus 2.14.10 的类型图标、四角定位、垂直偏移、隐藏关闭按钮与 WidgetStore 队列控制。"
    } else {
        "Displays a global notification message at a corner of the page, matching Element Plus 2.14.10 semantic types, corner positioning, offset, close button visibility, and WidgetStore-backed queue control."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {active_count}",
                if is_zh { "当前通知" } else { "Active" }
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            Button::new(if is_zh { "关闭全部" } else { "Close all" })
                .key("notif-doc-close-all")
                .plain(true)
                .disabled(active_count == 0)
                .on_press({
                    let ctrl = ctrl.clone();
                    move |_st: &mut GalleryState| ctrl.close_all()
                })
                .build(cx),
        );

    col()
        .key("ep-doc-notification")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "notif-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Open a notification with a custom styled Slot message or a persistent notice (`duration: 0`).",
            build_basic(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "notif-demo-types",
            if is_zh { "不同类型 (different-types)" } else { "Different types" },
            "Semantic notification icons for Primary, Success, Warning, Info, and Error.",
            build_types(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "notif-demo-positions",
            if is_zh { "自定义弹出位置 (positioning)" } else { "Custom position" },
            "Place notifications in any of the four corners: top-right, bottom-right, bottom-left, or top-left.",
            build_positions(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "notif-demo-offset",
            if is_zh { "带有偏移 (offsetting)" } else { "With offset" },
            "Shift notification stacking away from the top or bottom edge using `offset`.",
            build_offset(&ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "notif-demo-no-close",
            if is_zh { "隐藏关闭按钮 (no-close)" } else { "Hide close button" },
            "Set `show_close(false)` to omit the close affordance (still dismissible with Escape or Close all).",
            build_no_close(&ctrl, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Notification 属性" } else { "Notification Attributes" },
            NOTIFICATION_API_ROWS,
            cx,
        ))
        .child(ctrl.build(cx))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let ctrl = NotificationController::from_ctx(cx, CTRL_KEY);
    let body = match demo_id {
        "basic" => build_basic(&ctrl, cx),
        "different-types" | "types" => build_types(&ctrl, cx),
        "positioning" | "positions" => build_positions(&ctrl, cx),
        "offsetting" | "offset" => build_offset(&ctrl, cx),
        "no-close" => build_no_close(&ctrl, cx),
        _ => return None,
    };

    Some(col().w_full().min_w(0.0).child(body).child(ctrl.build(cx)))
}

fn build_basic(ctrl: &NotificationController, cx: &UiCtx) -> El {
    let ctrl_auto = ctrl.clone();
    let ctrl_persist = ctrl.clone();

    row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("Closes automatically")
                .key("notif-btn-basic-auto")
                .plain(true)
                .on_press(move |_st: &mut GalleryState| {
                    let _ = ctrl_auto.open(
                        NotificationOptions::new()
                            .title("Title")
                            .message(Slot::render(|cx| {
                                text("This is a reminder")
                                    .font(cx.theme().font_base())
                                    .color(hex(0x008080))
                            }))
                            .duration(4500),
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Won't close automatically")
                .key("notif-btn-basic-persist")
                .plain(true)
                .on_press(move |_st: &mut GalleryState| {
                    let _ = ctrl_persist.open(
                        NotificationOptions::new()
                            .title("Prompt")
                            .message("This is a message that does not automatically close")
                            .duration(0),
                    );
                })
                .build(cx),
        )
}

fn build_types(ctrl: &NotificationController, cx: &UiCtx) -> El {
    let specs = [
        (NotificationType::Primary, ButtonType::Primary, "Primary", "This is a primary message"),
        (NotificationType::Success, ButtonType::Success, "Success", "This is a success message"),
        (NotificationType::Warning, ButtonType::Warning, "Warning", "This is a warning message"),
        (NotificationType::Info, ButtonType::Info, "Info", "This is an info message"),
        (NotificationType::Error, ButtonType::Danger, "Error", "This is an error message"),
    ];

    row().flex_wrap().gap(10.0).children(
        specs.into_iter().map(|(nty, bty, title, msg)| {
            let ctrl = ctrl.clone();
            Button::new(title)
                .key(format!("notif-btn-type-{}", nty.as_str()))
                .button_type(bty)
                .plain(true)
                .on_press(move |_st: &mut GalleryState| {
                    let _ = ctrl.open(
                        NotificationOptions::new()
                            .title(title)
                            .message(msg)
                            .notification_type(nty),
                    );
                })
                .build(cx)
        }),
    )
}

fn build_positions(ctrl: &NotificationController, cx: &UiCtx) -> El {
    let specs = [
        (NotificationPosition::TopRight, "Top Right", "I'm at the top right corner"),
        (NotificationPosition::BottomRight, "Bottom Right", "I'm at the bottom right corner"),
        (NotificationPosition::BottomLeft, "Bottom Left", "I'm at the bottom left corner"),
        (NotificationPosition::TopLeft, "Top Left", "I'm at the top left corner"),
    ];

    row().flex_wrap().gap(10.0).children(
        specs.into_iter().map(|(pos, label, msg)| {
            let ctrl = ctrl.clone();
            Button::new(label)
                .key(format!("notif-btn-pos-{}", pos.as_str()))
                .plain(true)
                .on_press(move |_st: &mut GalleryState| {
                    let _ = ctrl.open(
                        NotificationOptions::new()
                            .title("Custom Position")
                            .message(msg)
                            .position(pos),
                    );
                })
                .build(cx)
        }),
    )
}

fn build_offset(ctrl: &NotificationController, cx: &UiCtx) -> El {
    let ctrl = ctrl.clone();
    row().flex_wrap().gap(10.0).child(
        Button::new("Notification with offset")
            .key("notif-btn-offset")
            .plain(true)
            .on_press(move |_st: &mut GalleryState| {
                let _ = ctrl.open(
                    NotificationOptions::new()
                        .title("Success")
                        .message("This is a success message")
                        .success()
                        .offset(100.0),
                );
            })
            .build(cx),
    )
}

fn build_no_close(ctrl: &NotificationController, cx: &UiCtx) -> El {
    let ctrl = ctrl.clone();
    row().flex_wrap().gap(10.0).child(
        Button::new("Hide close button")
            .key("notif-btn-no-close")
            .plain(true)
            .on_press(move |_st: &mut GalleryState| {
                let _ = ctrl.open(
                    NotificationOptions::new()
                        .title("Info")
                        .message("This is a message without close button")
                        .success()
                        .show_close(false),
                );
            })
            .build(cx),
    )
}

const NOTIFICATION_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "title",
        desc: "Notification heading text",
        ty: "impl Into<String>",
        default: "\"\"",
    },
    ApiRow {
        name: "message",
        desc: "Notification body content (plain text or custom Slot renderer)",
        ty: "impl Into<Slot>",
        default: "\"\"",
    },
    ApiRow {
        name: "notification_type",
        desc: "Semantic type icon (overrides custom icon when not None)",
        ty: "NotificationType",
        default: "None",
    },
    ApiRow {
        name: "position",
        desc: "Viewport corner placement",
        ty: "NotificationPosition",
        default: "TopRight",
    },
    ApiRow {
        name: "offset",
        desc: "Additional vertical offset in px from the top or bottom edge",
        ty: "f32",
        default: "0.0",
    },
    ApiRow {
        name: "duration",
        desc: "Auto-close duration metadata in milliseconds (0 disables auto-close)",
        ty: "u64",
        default: "4500",
    },
    ApiRow {
        name: "show_close",
        desc: "Whether to display the top-right close button",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "icon",
        desc: "Custom leading icon when notification_type is None",
        ty: "impl Into<IconSource>",
        default: "None",
    },
    ApiRow {
        name: "close_icon",
        desc: "Custom close button icon",
        ty: "impl Into<IconSource>",
        default: "Close",
    },
    ApiRow {
        name: "on_close",
        desc: "Callback invoked when dismissed via close button or Escape",
        ty: "TxHandler",
        default: "None",
    },
    ApiRow {
        name: "on_click",
        desc: "Callback invoked when clicking the notification card",
        ty: "TxHandler",
        default: "None",
    },
];
