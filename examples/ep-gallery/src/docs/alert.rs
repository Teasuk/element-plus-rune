//! Interactive Element Plus `2.14.10` `Alert` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/alert/{basic,theme,close-button,icon,center,description,icon-description}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::alert::{Alert, AlertType};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_MAX_WIDTH: f32 = 600.0;
const ALERT_GAP: f32 = 20.0;
const CALLBACK_STORE_KEY: &str = "ep-gallery/alert/callback-log";
const RESET_GEN_STORE_KEY: &str = "ep-gallery/alert/reset-gen";

const ALL_TYPES: [(AlertType, &str); 5] = [
    (AlertType::Primary, "Primary alert"),
    (AlertType::Success, "Success alert"),
    (AlertType::Info, "Info alert"),
    (AlertType::Warning, "Warning alert"),
    (AlertType::Error, "Error alert"),
];

#[derive(Clone, Debug, Default)]
struct AlertCallbackLog {
    count: usize,
    last_message: String,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let reset_gen = cx
        .store()
        .get::<u64>(cx.scope(), RESET_GEN_STORE_KEY)
        .unwrap_or(0);
    let subtitle = if is_zh {
        "用于页面中展示重要的提示信息，完整对齐 Element Plus 2.14.10 的 5 种语义色、亮/暗主题、图标、居中、描述文字与关闭回调。"
    } else {
        "Displays important alert messages, matching Element Plus 2.14.10 semantic types, light/dark effects, icons, centered layout, descriptions, and close callbacks."
    };

    let store_reset = cx.store().clone();
    let scope_reset = cx.scope().to_owned();
    let toolbar = row().w_full().flex_wrap().gap(8.0).center_y().child(
        Button::new(if is_zh {
            "恢复已关闭的警告"
        } else {
            "Restore dismissed alerts"
        })
        .key("alert-doc-restore-btn")
        .size(ComponentSize::Small)
        .primary()
        .plain(true)
        .icon(&icons::REFRESH)
        .on_press_any(move |_| {
            store_reset.update_in_place(&scope_reset, RESET_GEN_STORE_KEY, || 0u64, |g| *g += 1);
            let _ = store_reset.remove::<AlertCallbackLog>(&scope_reset, CALLBACK_STORE_KEY);
        })
        .build(cx),
    );

    col()
        .key("ep-doc-alert")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(toolbar)
        .child(demo_card(
            "alert-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            "Non-floating alert elements in all 5 semantic types: primary, success, info, warning, and error.",
            build_basic(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-theme",
            if is_zh {
                "主题 (theme)"
            } else {
                "Theme"
            },
            "Switch between `Effect::Light` (default) and `Effect::Dark` surface themes.",
            build_theme(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-close-button",
            if is_zh {
                "自定义关闭按钮 (close-button)"
            } else {
                "Customizable close button"
            },
            "Disable dismissal with `closable(false)`, replace the close icon with `close_text`, or attach an `on_close` callback.",
            build_close_button(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-icon",
            if is_zh {
                "带有 icon (icon)"
            } else {
                "With icon"
            },
            "Display the default semantic icon via `show_icon(true)` or override it with `.icon(...)`.",
            build_icon(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-center",
            if is_zh {
                "文字居中 (center)"
            } else {
                "Centered text"
            },
            "Center icon and text horizontally using `center(true)`.",
            build_center(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-description",
            if is_zh {
                "带有辅助性文字介绍 (description)"
            } else {
                "With description"
            },
            "Add auxiliary text below the alert title via `description(...)`.",
            build_description(cx, Some(reset_gen)),
            cx,
        ))
        .child(demo_card(
            "alert-demo-icon-description",
            if is_zh {
                "带有 icon 和辅助性文字介绍 (icon-description)"
            } else {
                "With icon and description"
            },
            "Combining `show_icon(true)` with `description(...)` automatically enlarges the icon to 28px and title to 16px.",
            build_icon_description(cx, Some(reset_gen)),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Alert 属性"
            } else {
                "Alert Attributes"
            },
            ALERT_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx, None),
        "theme" => build_theme(cx, None),
        "close-button" => build_close_button(cx, None),
        "icon" => build_icon(cx, None),
        "center" => build_center(cx, None),
        "description" => build_description(cx, None),
        "icon-description" => build_icon_description(cx, None),
        _ => return None,
    })
}

fn demo_stack() -> El {
    col().w_full().min_w(0.0).max_w(DEMO_MAX_WIDTH).gap(ALERT_GAP)
}

fn alert_key(base: &str, reset_gen: Option<u64>) -> String {
    match reset_gen {
        Some(g) => format!("{base}-g{g}"),
        None => base.to_owned(),
    }
}

fn build_basic(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack().children(ALL_TYPES.iter().map(|&(ty, title)| {
        Alert::new(title)
            .key(alert_key(&format!("alert-basic-{}", ty.as_str()), reset_gen))
            .alert_type(ty)
            .build(cx)
    }))
}

fn build_theme(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack().children(ALL_TYPES.iter().map(|&(ty, title)| {
        Alert::new(title)
            .key(alert_key(&format!("alert-theme-{}", ty.as_str()), reset_gen))
            .alert_type(ty)
            .effect(Effect::Dark)
            .build(cx)
    }))
}

fn build_close_button(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let callback_log = cx
        .store()
        .get::<AlertCallbackLog>(cx.scope(), CALLBACK_STORE_KEY)
        .unwrap_or_default();

    let mut stack = demo_stack()
        .child(
            Alert::new("Unclosable alert")
                .key(alert_key("alert-close-unclosable", reset_gen))
                .success()
                .closable(false)
                .build(cx),
        )
        .child(
            Alert::new("Customized close text")
                .key(alert_key("alert-close-custom-text", reset_gen))
                .info()
                .close_text("Gotcha")
                .build(cx),
        )
        .child(
            Alert::new("Alert with callback")
                .key(alert_key("alert-close-callback", reset_gen))
                .warning()
                .on_close_any(move |_| {
                    store.update_in_place(
                        &scope,
                        CALLBACK_STORE_KEY,
                        AlertCallbackLog::default,
                        |log| {
                            log.count += 1;
                            log.last_message = "Hello World!".to_owned();
                        },
                    );
                })
                .build(cx),
        );

    if callback_log.count > 0 {
        stack = stack.child(
            text(format!(
                "Callback: {} ({}x)",
                callback_log.last_message, callback_log.count
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );
    }
    stack
}

fn build_icon(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack()
        .children(ALL_TYPES.iter().map(|&(ty, title)| {
            Alert::new(title)
                .key(alert_key(&format!("alert-icon-{}", ty.as_str()), reset_gen))
                .alert_type(ty)
                .show_icon(true)
                .build(cx)
        }))
        .child(
            Alert::new("Error alert with custom icon")
                .key(alert_key("alert-icon-custom-bell", reset_gen))
                .error()
                .show_icon(true)
                .icon(&icons::BELL)
                .build(cx),
        )
}

fn build_center(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack().children(ALL_TYPES.iter().map(|&(ty, title)| {
        Alert::new(title)
            .key(alert_key(&format!("alert-center-{}", ty.as_str()), reset_gen))
            .alert_type(ty)
            .center(true)
            .show_icon(true)
            .build(cx)
    }))
}

fn build_description(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack().child(
        Alert::new("With description")
            .key(alert_key("alert-description-success", reset_gen))
            .success()
            .description("This is a description.")
            .build(cx),
    )
}

fn build_icon_description(cx: &UiCtx, reset_gen: Option<u64>) -> El {
    demo_stack().children(ALL_TYPES.iter().map(|&(ty, title)| {
        Alert::new(title)
            .key(alert_key(
                &format!("alert-icon-desc-{}", ty.as_str()),
                reset_gen,
            ))
            .alert_type(ty)
            .description("More text description")
            .show_icon(true)
            .build(cx)
    }))
}

const ALERT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "title", desc: "Alert title content", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "alert_type", desc: "Semantic alert type", ty: "AlertType", default: "Info" },
    ApiRow { name: "description", desc: "Descriptive text or custom slot below title", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "closable", desc: "Whether the alert can be dismissed", ty: "bool", default: "true" },
    ApiRow { name: "center", desc: "Center icon and text horizontally", ty: "bool", default: "false" },
    ApiRow { name: "close_text", desc: "Custom text replacing the close icon", ty: "Option<String>", default: "None" },
    ApiRow { name: "show_icon", desc: "Whether to display the leading icon", ty: "bool", default: "false" },
    ApiRow { name: "icon", desc: "Custom icon overriding the default type icon", ty: "Option<IconSource>", default: "None" },
    ApiRow { name: "effect", desc: "Surface theme style (Light or Dark)", ty: "Effect", default: "Light" },
    ApiRow { name: "visible", desc: "Optional controlled visibility override", ty: "Option<bool>", default: "None" },
    ApiRow { name: "on_close", desc: "Callback triggered when alert is closed", ty: "TxHandler", default: "—" },
];
