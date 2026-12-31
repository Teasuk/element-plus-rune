//! Interactive Element Plus `2.14.10` `Breadcrumb` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/breadcrumb/{basic,icon}.vue`.

use element_plus_rune::basic::link::{Link, LinkUnderline};
use element_plus_rune::icons;
use element_plus_rune::navigation::breadcrumb::{Breadcrumb, BreadcrumbItem};
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const BC_STATS_SCOPE: &str = "ep-doc-breadcrumb";
const BC_STATS_KEY: &str = "stats";

#[derive(Clone, Debug, PartialEq, Eq)]
struct BreadcrumbDocStats {
    count: usize,
    last_route: String,
}

impl Default for BreadcrumbDocStats {
    fn default() -> Self {
        Self {
            count: 0,
            last_route: String::from("None"),
        }
    }
}

fn read_stats(cx: &UiCtx) -> BreadcrumbDocStats {
    cx.store()
        .get_or_insert_with(BC_STATS_SCOPE, BC_STATS_KEY, BreadcrumbDocStats::default)
}

fn on_navigate(cx: &UiCtx, label: impl Into<String>) -> TxHandler {
    let store = cx.store().clone();
    let label = label.into();
    TxHandler::any(move |_| {
        store.update(
            BC_STATS_SCOPE,
            BC_STATS_KEY,
            BreadcrumbDocStats::default,
            |stats| {
                stats.count += 1;
                stats.last_route = label.clone();
            },
        );
    })
}

fn on_reset_stats(cx: &UiCtx) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.set(BC_STATS_SCOPE, BC_STATS_KEY, BreadcrumbDocStats::default());
    })
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let stats = read_stats(cx);
    let subtitle = if is_zh {
        "显示当前页面的路径，快速返回之前的任意页面。对齐 Element Plus 2.14.10 的文本分隔符、图标分隔符与当前页样式。"
    } else {
        "Displays the location of the current page, matching Element Plus 2.14.10 text separator, icon separator, link states, and current-page styling."
    };

    let nav_badge = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "跳转次数" } else { "Navigations" },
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
                if is_zh { "最近路径" } else { "Last route" },
                stats.last_route
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        )
        .child(
            Link::new(if is_zh { "重置" } else { "Reset" })
                .key("breadcrumb-stats-reset")
                .primary()
                .underline(LinkUnderline::Hover)
                .disabled(stats.count == 0)
                .on_press_handler(on_reset_stats(cx))
                .build(cx),
        );

    col()
        .key("ep-doc-breadcrumb")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(nav_badge)
        .child(demo_card(
            "breadcrumb-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default `/` separator with clickable route links, a plain intermediate item, and the muted current page.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "breadcrumb-demo-icon",
            if is_zh { "图标分隔符 (icon)" } else { "Icon separator" },
            "Set `separator_icon` to an official SVG icon (`ARROW_RIGHT`), which overrides the text `separator`.",
            build_icon(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Breadcrumb 属性" } else { "Breadcrumb Attributes" },
            BREADCRUMB_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "BreadcrumbItem 属性"
            } else {
                "BreadcrumbItem Attributes"
            },
            BREADCRUMB_ITEM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "icon" => build_icon(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    Breadcrumb::new()
        .key("bc-demo-basic")
        .separator("/")
        .items([
            BreadcrumbItem::new("homepage")
                .key("bc-basic-home")
                .to("/")
                .on_press_handler(on_navigate(cx, "Basic: / (homepage)")),
            BreadcrumbItem::new("promotion management")
                .key("bc-basic-mgmt")
                .to("/promotion")
                .on_press_handler(on_navigate(cx, "Basic: /promotion (promotion management)")),
            BreadcrumbItem::new("promotion list").key("bc-basic-list"),
            BreadcrumbItem::new("promotion detail").key("bc-basic-detail"),
        ])
        .build(cx)
}

fn build_icon(cx: &UiCtx) -> El {
    Breadcrumb::new()
        .key("bc-demo-icon")
        .separator_icon(&icons::ARROW_RIGHT)
        .items([
            BreadcrumbItem::new("homepage")
                .key("bc-icon-home")
                .to("/")
                .on_press_handler(on_navigate(cx, "Icon: / (homepage)")),
            BreadcrumbItem::new("promotion management").key("bc-icon-mgmt"),
            BreadcrumbItem::new("promotion list").key("bc-icon-list"),
            BreadcrumbItem::new("promotion detail").key("bc-icon-detail"),
        ])
        .build(cx)
}

const BREADCRUMB_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "separator", desc: "Separator character string", ty: "String", default: "\"/\"" },
    ApiRow { name: "separator_icon", desc: "Icon separator overriding text separator", ty: "Option<IconSource>", default: "None" },
    ApiRow { name: "aria_label", desc: "Accessible navigation landmark label (defaults to locale)", ty: "Option<String>", default: "locale" },
    ApiRow { name: "items", desc: "Ordered trail of BreadcrumbItem entries", ty: "Vec<BreadcrumbItem>", default: "[]" },
    ApiRow { name: "key", desc: "Stable element key", ty: "Option<String>", default: "None" },
];

const BREADCRUMB_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "to", desc: "Target route string (shows tooltip and marks as link)", ty: "Option<String>", default: "None" },
    ApiRow { name: "replace", desc: "Replace history entry instead of pushing", ty: "bool", default: "false" },
    ApiRow { name: "is_link", desc: "Explicitly override link styling before the last item", ty: "Option<bool>", default: "auto" },
    ApiRow { name: "key", desc: "Stable element key", ty: "Option<String>", default: "None" },
    ApiRow { name: "on_press", desc: "Typed state press handler", ty: "Fn(&mut S)", default: "None" },
    ApiRow { name: "on_press_any", desc: "State-erased press handler", ty: "Fn(&mut Tx)", default: "None" },
];
