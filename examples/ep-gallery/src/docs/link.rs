//! Interactive Element Plus `2.14.10` `Link` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/link/{basic,disabled,underline,with-icon}.vue`.

use element_plus_rune::basic::link::{Link, LinkType, LinkUnderline};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const ALL_TYPES: [(LinkType, &str); 6] = [
    (LinkType::Default, "default"),
    (LinkType::Primary, "primary"),
    (LinkType::Success, "success"),
    (LinkType::Warning, "warning"),
    (LinkType::Danger, "danger"),
    (LinkType::Info, "info"),
];

const LINK_STATS_SCOPE: &str = "ep-doc-link";
const LINK_STATS_KEY: &str = "stats";

#[derive(Clone, Debug, PartialEq, Eq)]
struct LinkDocStats {
    count: usize,
    last: String,
}

impl Default for LinkDocStats {
    fn default() -> Self {
        Self {
            count: 0,
            last: String::from("None"),
        }
    }
}

fn read_link_stats(cx: &UiCtx) -> LinkDocStats {
    cx.store()
        .get_or_insert_with(LINK_STATS_SCOPE, LINK_STATS_KEY, LinkDocStats::default)
}

fn on_link_press(cx: &UiCtx, label: impl Into<String>) -> TxHandler {
    let store = cx.store().clone();
    let label = label.into();
    TxHandler::any(move |_| {
        store.update(
            LINK_STATS_SCOPE,
            LINK_STATS_KEY,
            LinkDocStats::default,
            |stats| {
                stats.count += 1;
                stats.last = label.clone();
            },
        );
    })
}

fn on_reset_stats(cx: &UiCtx) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.set(LINK_STATS_SCOPE, LINK_STATS_KEY, LinkDocStats::default());
    })
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let stats = read_link_stats(cx);
    let subtitle = if is_zh {
        "文字超链接，完整对齐 Element Plus 2.14.10 的 6 种语义色、禁用态、always/hover/never 下划线模式与前后置图标。"
    } else {
        "Text hyperlink matching Element Plus 2.14.10 semantic types, disabled state, always/hover/never underline modes, and leading/trailing icons."
    };

    let click_badge = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "点击次数" } else { "Clicks" },
                stats.count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近触发" } else { "Last action" },
                stats.last
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        )
        .child(
            Link::new(if is_zh { "重置" } else { "Reset" })
                .key("link-stats-reset")
                .primary()
                .underline(LinkUnderline::Hover)
                .disabled(stats.count == 0)
                .on_press_handler(on_reset_stats(cx))
                .build(cx),
        );

    col()
        .key("ep-doc-link")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(click_badge)
        .child(demo_card(
            "link-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Basic text links across all 6 semantic types; default demonstrates `href` and `target=\"_blank\"`.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "link-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled state" },
            "Disabled links remain visibly muted, suppress `href`/`target` and hover underlines, and ignore presses.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "link-demo-underline",
            if is_zh { "下划线 (underline)" } else { "Underline" },
            "Control when the 1px bottom underline appears: default (`hover`), `always`, `hover`, or `never`.",
            build_underline(cx),
            cx,
        ))
        .child(demo_card(
            "link-demo-with-icon",
            if is_zh { "图标 (with-icon)" } else { "Icon" },
            "Leading icon (`icon`) and trailing icon (`icon_right(true)`) using official synced SVGs.",
            build_with_icon(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Link 属性" } else { "Link Attributes" },
            LINK_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "underline" => build_underline(cx),
        "with-icon" => build_with_icon(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
            let mut link = Link::new(lbl)
                .key(format!("link-basic-{lbl}"))
                .link_type(ty)
                .on_press_handler(on_link_press(cx, format!("Basic {lbl}")));
            if ty == LinkType::Default {
                link = link
                    .href("https://element-plus.org")
                    .target("_blank");
            }
            link.build(cx)
        }))
}

fn build_disabled(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
            Link::new(lbl)
                .key(format!("link-dis-{lbl}"))
                .link_type(ty)
                .disabled(true)
                .build(cx)
        }))
}

fn build_underline(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Link::new("default")
                .key("link-ul-default")
                .on_press_handler(on_link_press(cx, "Underline default (hover)"))
                .build(cx),
        )
        .child(
            Link::new("always")
                .key("link-ul-always")
                .underline(LinkUnderline::Always)
                .on_press_handler(on_link_press(cx, "Underline always"))
                .build(cx),
        )
        .child(
            Link::new("hover")
                .key("link-ul-hover")
                .underline(LinkUnderline::Hover)
                .on_press_handler(on_link_press(cx, "Underline hover"))
                .build(cx),
        )
        .child(
            Link::new("never")
                .key("link-ul-never")
                .underline(LinkUnderline::Never)
                .on_press_handler(on_link_press(cx, "Underline never"))
                .build(cx),
        )
}

fn build_with_icon(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Link::new("Edit")
                .key("link-ic-edit")
                .icon(&icons::EDIT)
                .on_press_handler(on_link_press(cx, "Icon Edit"))
                .build(cx),
        )
        .child(
            Link::new("Check")
                .key("link-ic-check")
                .icon(&icons::VIEW)
                .icon_right(true)
                .on_press_handler(on_link_press(cx, "Icon Check"))
                .build(cx),
        )
}

const LINK_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "link_type", desc: "Semantic link color type", ty: "LinkType", default: "Default" },
    ApiRow { name: "underline", desc: "When the 1px bottom underline appears", ty: "LinkUnderline", default: "Hover" },
    ApiRow { name: "disabled", desc: "Disable interaction and suppress href/target", ty: "bool", default: "false" },
    ApiRow { name: "href", desc: "Hyperlink destination URL (shown in tooltip)", ty: "Option<String>", default: "None" },
    ApiRow { name: "target", desc: "Hyperlink target attribute", ty: "String", default: "\"_self\"" },
    ApiRow { name: "icon", desc: "Leading or trailing official SVG icon", ty: "IconSource", default: "None" },
    ApiRow { name: "icon_right", desc: "Place icon after the content slot", ty: "bool", default: "false" },
    ApiRow { name: "key", desc: "Stable element key", ty: "Option<String>", default: "None" },
    ApiRow { name: "on_press", desc: "Typed state press handler", ty: "Fn(&mut S)", default: "None" },
    ApiRow { name: "on_press_any", desc: "State-erased press handler", ty: "Fn(&mut Tx)", default: "None" },
];
