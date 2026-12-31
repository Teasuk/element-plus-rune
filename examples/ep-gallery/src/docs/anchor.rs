//! Interactive Element Plus `2.14.10` `Anchor` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/anchor/{basic,horizontal,scroll,change,underline,affix}.vue`.

use element_plus_rune::navigation::anchor::{
    Anchor, AnchorDirection, AnchorLink, AnchorType,
};
use element_plus_rune::prelude::*;
use rune::{El, ScrollSpec, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-anchor";
const KEY_CHANGE_LOG: &str = "change-log";
const SCROLL_DEMO_VP_KEY: &str = "anc-scroll-demo-vp";

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChangeLogState {
    current: String,
    count: usize,
}

impl Default for ChangeLogState {
    fn default() -> Self {
        Self {
            current: String::from("#basic-usage"),
            count: 0,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过锚点快速跳转到页面指定位置，支持垂直/水平布局、下划线样式、自定义滚动容器双向联动与平滑滚动指示条。"
    } else {
        "Quickly jump to page sections with vertical/horizontal orientation, underline rail style, custom scroll container scroll-spy, and smooth ink marker motion."
    };

    col()
        .key("ep-doc-anchor")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "anc-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Vertical anchor list with nested sub-links and a sliding pill marker.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "anc-demo-horizontal",
            if is_zh { "水平模式 (horizontal)" } else { "Horizontal mode" },
            "Horizontally aligned anchors (`sub-link` slots are omitted in horizontal mode).",
            build_horizontal(cx),
            cx,
        ))
        .child(demo_card(
            "anc-demo-scroll",
            if is_zh { "滚动容器 (scroll)" } else { "Scroll container" },
            "Custom scroll viewport with `offset = 30`, fixed top block, smooth glide on click, and bidirectional scroll-spy.",
            build_scroll(cx),
            cx,
        ))
        .child(demo_card(
            "anc-demo-change",
            if is_zh { "锚点变化监听 (change)" } else { "Anchor link change" },
            "Listen for active link changes via `on_change` with live event counter.",
            build_change(cx),
            cx,
        ))
        .child(demo_card(
            "anc-demo-underline",
            if is_zh { "下划线模式 (underline)" } else { "Underline type" },
            "Set `anchor_type(AnchorType::Underline)` to render a full-height `2px` rail with a sharp active bar.",
            build_underline(cx),
            cx,
        ))
        .child(demo_card(
            "anc-demo-affix",
            if is_zh { "固定模式预览 (affix)" } else { "Affix mode" },
            "Anchor paired with a pinned sidebar container and `offset = 70`.",
            build_affix(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Anchor 属性" } else { "Anchor Attributes" },
            ANCHOR_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "AnchorLink 属性" } else { "AnchorLink Attributes" },
            ANCHOR_LINK_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "horizontal" => build_horizontal(cx),
        "scroll" => build_scroll(cx),
        "change" => build_change(cx),
        "underline" => build_underline(cx),
        "affix" => build_affix(cx),
        _ => return None,
    })
}

fn official_nested_links(is_zh: bool, key_prefix: &str) -> Vec<AnchorLink> {
    let (basic, horiz, scroll, api, attrs, events) = if is_zh {
        ("基础用法", "水平模式", "滚动容器", "Anchor API", "Anchor 属性", "Anchor 事件")
    } else {
        (
            "Basic Usage",
            "Horizontal Mode",
            "Scroll Container",
            "Anchor API",
            "Anchor Attributes",
            "Anchor Events",
        )
    };
    vec![
        AnchorLink::new("#basic-usage", basic).key(format!("{key_prefix}-basic")),
        AnchorLink::new("#horizontal-mode", horiz).key(format!("{key_prefix}-horiz")),
        AnchorLink::new("#scroll-container", scroll).key(format!("{key_prefix}-scroll")),
        AnchorLink::new("#anchor-api", api)
            .key(format!("{key_prefix}-api"))
            .sub_link(AnchorLink::new("#anchor-attributes", attrs).key(format!("{key_prefix}-attrs")))
            .sub_link(AnchorLink::new("#anchor-events", events).key(format!("{key_prefix}-events"))),
    ]
}

fn build_basic(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    Anchor::new()
        .key("anc-basic")
        .offset(70.0)
        .default_href("#basic-usage")
        .links(official_nested_links(is_zh, "anc-basic-l"))
        .build(cx)
}

fn build_horizontal(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let (basic, horiz, scroll) = if is_zh {
        ("基础用法", "水平模式", "滚动容器")
    } else {
        ("Basic Usage", "Horizontal Mode", "Scroll Container")
    };
    col()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .child(
            Anchor::new()
                .key("anc-horizontal")
                .direction(AnchorDirection::Horizontal)
                .offset(70.0)
                .default_href("#basic-usage")
                .link(AnchorLink::new("#basic-usage", basic).key("anc-h-basic"))
                .link(AnchorLink::new("#horizontal-mode", horiz).key("anc-h-horiz"))
                .link(AnchorLink::new("#scroll-container", scroll).key("anc-h-scroll"))
                .build(cx),
        )
}

fn build_scroll(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let anchor = Anchor::new()
        .key("anc-scroll-nav")
        .scroll_key(SCROLL_DEMO_VP_KEY)
        .direction(AnchorDirection::Vertical)
        .anchor_type(AnchorType::Default)
        .offset(30.0)
        .default_href("#part1")
        .link(AnchorLink::new("#part1", "part1").key("anc-scroll-l1").target_offset(30.0))
        .link(AnchorLink::new("#part2", "part2").key("anc-scroll-l2").target_offset(360.0))
        .link(AnchorLink::new("#part3", "part3").key("anc-scroll-l3").target_offset(690.0));

    let part_bg = |r: u8, g: u8, b: u8| {
        if theme.dark {
            rgba(r, g, b, 0.14)
        } else {
            rgba(r, g, b, 0.05)
        }
    };

    let section = |key: &str, label: &str, bg: rune::Color| {
        col()
            .key(key.to_owned())
            .w_full()
            .h(300.0)
            .shrink_by(0.0)
            .padding(12.0)
            .fill(bg)
            .child(
                text(label.to_owned())
                    .font(theme.font_strong())
                    .color(theme.text_color_primary),
            )
    };

    let raw_viewport = col()
        .key(SCROLL_DEMO_VP_KEY)
        .w_full()
        .h(300.0)
        .scroll(ScrollSpec::default())
        .child(el().w_full().h(30.0).shrink_by(0.0))
        .child(section("anc-scroll-p1", "part1", part_bg(255, 0, 0)))
        .child(el().w_full().h(30.0).shrink_by(0.0))
        .child(section("anc-scroll-p2", "part2", part_bg(0, 200, 0)))
        .child(el().w_full().h(30.0).shrink_by(0.0))
        .child(section("anc-scroll-p3", "part3", part_bg(0, 120, 255)));

    let viewport = anchor.bind_viewport(raw_viewport, cx);

    let fixed_header = row()
        .key("anc-scroll-fixed-top")
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(30.0)
        .px(12.0)
        .center_y()
        .fill(if theme.dark {
            theme.fill_color_darker
        } else {
            theme.text_color_primary
        })
        .child(
            text(if is_zh { "顶部固定块" } else { "Fixed Top Block" })
                .font(theme.font_extra_small())
                .color(if theme.dark {
                    theme.text_color_primary
                } else {
                    theme.color_white
                }),
        );

    let container_col = col()
        .grow(3.0)
        .min_w(0.0)
        .h(300.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .clip_x()
        .child(viewport)
        .child(fixed_header);

    let nav_col = col()
        .grow(1.0)
        .min_w(120.0)
        .pt(8.0)
        .child(anchor.build(cx));

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .items_start()
        .child(container_col)
        .child(nav_col)
}

fn build_change(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_CHANGE_LOG, ChangeLogState::default);
    let store = cx.store().clone();

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(pill_badge(
                    &format!(
                        "{}: {}",
                        if is_zh { "当前锚点" } else { "Active" },
                        log.current
                    ),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                ))
                .child(pill_badge(
                    &format!(
                        "{}: {}",
                        if is_zh { "切换次数" } else { "Changes" },
                        log.count
                    ),
                    theme.fill_color_light,
                    theme.text_color_regular,
                    Some(theme.border_color_lighter),
                    cx,
                )),
        )
        .child(
            Anchor::new()
                .key("anc-change")
                .offset(70.0)
                .default_href("#basic-usage")
                .links(official_nested_links(is_zh, "anc-change-l"))
                .on_change_any(move |href, _| {
                    let prev = store
                        .get_or_insert_with(STORE_SCOPE, KEY_CHANGE_LOG, ChangeLogState::default);
                    store.set(
                        STORE_SCOPE,
                        KEY_CHANGE_LOG,
                        ChangeLogState {
                            current: href.to_owned(),
                            count: prev.count + 1,
                        },
                    );
                })
                .build(cx),
        )
}

fn build_underline(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    Anchor::new()
        .key("anc-underline")
        .anchor_type(AnchorType::Underline)
        .offset(70.0)
        .default_href("#basic-usage")
        .links(official_nested_links(is_zh, "anc-underline-l"))
        .build(cx)
}

fn build_affix(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    col()
        .w_full()
        .max_w(320.0)
        .padding(14.0)
        .radius(theme.border_radius_base)
        .fill(theme.bg_color)
        .border(1.0, theme.border_color_lighter)
        .gap(8.0)
        .child(
            text(if is_zh {
                "固定偏移 offset = 70"
            } else {
                "Pinned anchor preview (offset = 70)"
            })
            .font(theme.font_extra_small())
            .color(theme.text_color_secondary),
        )
        .child(
            Anchor::new()
                .key("anc-affix")
                .offset(70.0)
                .default_href("#basic-usage")
                .links(official_nested_links(is_zh, "anc-affix-l"))
                .build(cx),
        )
}

const ANCHOR_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "scroll_key",
        desc: "Key of the target scroll viewport for click glide scrolling.",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "offset",
        desc: "Vertical scroll offset from the viewport top when jumping to a target.",
        ty: "f32",
        default: "0.0",
    },
    ApiRow {
        name: "bound",
        desc: "Distance threshold at which a section activates during scroll-spy.",
        ty: "f32",
        default: "15.0",
    },
    ApiRow {
        name: "duration_ms",
        desc: "Smooth glide scroll duration in milliseconds.",
        ty: "u64",
        default: "300",
    },
    ApiRow {
        name: "marker",
        desc: "Whether to render the sliding active indicator marker.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "anchor_type",
        desc: "Visual style: rounded pill marker (`Default`) or full `2px` rail (`Underline`).",
        ty: "AnchorType",
        default: "Default",
    },
    ApiRow {
        name: "direction",
        desc: "Orientation: stacked `Vertical` (with sub-links) or inline `Horizontal`.",
        ty: "AnchorDirection",
        default: "Vertical",
    },
    ApiRow {
        name: "select_scroll_top",
        desc: "Whether the first link is active when `scrollTop == 0`.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "bind_viewport",
        desc: "Attaches non-destructive bidirectional scroll-spy observation to a viewport.",
        ty: "(&self, El, &UiCtx) -> El",
        default: "—",
    },
    ApiRow {
        name: "on_change",
        desc: "Callback invoked when the active anchor `href` changes.",
        ty: "Fn(&mut S, &str)",
        default: "—",
    },
];

const ANCHOR_LINK_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "href",
        desc: "Anchor target identifier (e.g. `#basic-usage`).",
        ty: "String",
        default: "—",
    },
    ApiRow {
        name: "title",
        desc: "Link text or custom `Slot` renderer.",
        ty: "Option<Slot>",
        default: "None",
    },
    ApiRow {
        name: "target_offset",
        desc: "Optional explicit content-space top offset (logical points).",
        ty: "Option<f32>",
        default: "None",
    },
    ApiRow {
        name: "sub_link",
        desc: "Nested child links (rendered only in vertical direction).",
        ty: "Vec<AnchorLink>",
        default: "[]",
    },
];
