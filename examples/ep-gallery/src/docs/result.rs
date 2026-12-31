//! Interactive Element Plus `2.14.10` `Result` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/result/{basic-usage,customized-content}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::basic::layout::{Col, Row};
use element_plus_rune::data::result::{Result as EpResult, ResultIcon};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const ACTION_LOG_STORE_KEY: &str = "ep-gallery/result/action-log";

#[derive(Clone, Debug, Default)]
struct ResultActionLog {
    clicks: usize,
    last_tip: String,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<ResultActionLog>(cx.scope(), ACTION_LOG_STORE_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "用于对用户的操作结果或者异常状态做反馈，完整对齐 Element Plus 2.14.10 的 5 种语义图标与自定义插槽。"
    } else {
        "Used to give feedback on the result of user operations or access exceptions, matching Element Plus 2.14.10 semantic icons and customizable slots."
    };

    let last_label = if log.last_tip.is_empty() {
        if is_zh { "无" } else { "None" }
    } else {
        log.last_tip.as_str()
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "点击次数" } else { "Actions" },
                log.clicks
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {last_label}",
                if is_zh { "最近触发" } else { "Last action" }
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-result")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "result-demo-basic-usage",
            if is_zh {
                "基础用法 (basic-usage)"
            } else {
                "Basic usage"
            },
            "Responsive grid showcasing all 5 Element Plus semantic icon types (`primary`, `success`, `warning`, `error`, `info`) and a custom `sub_title` slot.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "result-demo-customized-content",
            if is_zh {
                "自定义内容 (customized-content)"
            } else {
                "Customized content"
            },
            "Replace the default semantic icon with a custom `icon` slot and attach interactive actions in `extra`.",
            build_customized_content(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Result 属性"
            } else {
                "Result Attributes"
            },
            RESULT_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "customized-content" => build_customized_content(cx),
        _ => return None,
    })
}

fn back_button(key: &str, tip_name: &'static str, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    Button::new("Back")
        .key(key)
        .primary()
        .on_press_any(move |_| {
            store.update_in_place(
                &scope,
                ACTION_LOG_STORE_KEY,
                ResultActionLog::default,
                |log| {
                    log.clicks += 1;
                    log.last_tip = tip_name.to_owned();
                },
            );
        })
        .build(cx)
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let items: [(ResultIcon, &str, &str, bool); 5] = [
        (
            ResultIcon::Primary,
            "Primary Tip",
            "Please follow the instructions",
            false,
        ),
        (
            ResultIcon::Success,
            "Success Tip",
            "Please follow the instructions",
            false,
        ),
        (
            ResultIcon::Warning,
            "Warning Tip",
            "Please follow the instructions",
            false,
        ),
        (
            ResultIcon::Error,
            "Error Tip",
            "Please follow the instructions",
            false,
        ),
        (ResultIcon::Info, "Info Tip", "Using slot as subtitle", true),
    ];

    let mut grid = Row::new().key("result-basic-grid");
    for (icon_ty, title, sub_title, custom_sub_slot) in items {
        let mut res = EpResult::new()
            .key(format!("result-basic-{}", icon_ty.as_str()))
            .icon_type(icon_ty)
            .title(title)
            .extra(back_button(
                &format!("result-basic-{}-back", icon_ty.as_str()),
                title,
                cx,
            ));

        if custom_sub_slot {
            let sub_color = theme.text_color_regular;
            let sub_font = theme.font_base();
            res = res.sub_title(
                Slot::render(move |_| {
                    text("Using slot as subtitle")
                        .font(sub_font)
                        .color(sub_color)
                })
                .with_search_text(sub_title),
            );
        } else {
            res = res.sub_title(sub_title);
        }

        grid = grid.col(
            Col::new(24)
                .sm(12)
                .lg(6)
                .xl(4)
                .child(res.build(cx)),
        );
    }

    grid.build(cx)
}

fn build_customized_content(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let card_bg = theme.fill_color_light;
    let card_border = theme.border_color_lighter;
    let icon_color = theme.text_color_secondary;
    let radius = theme.border_radius_base;

    let custom_icon = Slot::render(move |inner_cx| {
        row()
            .key("result-custom-image-placeholder")
            .size(96.0, 96.0)
            .center()
            .radius(radius)
            .fill(card_bg)
            .border(1.0, card_border)
            .child(
                ElIcon::new(&icons::PICTURE_FILLED)
                    .size(44.0)
                    .color(icon_color)
                    .build(inner_cx),
            )
    })
    .with_search_text("Custom image icon");

    EpResult::new()
        .key("result-customized")
        .icon(custom_icon)
        .title("404")
        .sub_title("Sorry, request error")
        .extra(back_button("result-customized-back", "404", cx))
        .build(cx)
}

const RESULT_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "title",
        desc: "Title text or custom slot content",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "sub_title",
        desc: "Subtitle text or custom slot content",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "icon_type",
        desc: "Semantic icon type (`Primary`, `Success`, `Warning`, `Info`, `Error`)",
        ty: "ResultIcon",
        default: "Info",
    },
    ApiRow {
        name: "icon",
        desc: "Custom icon slot overriding the default semantic icon",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "extra",
        desc: "Custom action slot rendered beneath the subtitle",
        ty: "Slot",
        default: "None",
    },
    ApiRow {
        name: "key",
        desc: "Stable element key deriving child section keys (`{key}/icon`, `/title`, `/subtitle`, `/extra`)",
        ty: "String",
        default: "None",
    },
];
