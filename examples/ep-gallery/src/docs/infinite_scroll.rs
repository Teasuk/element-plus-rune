//! Interactive Element Plus `2.14.10` `InfiniteScroll` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/infinite-scroll/{basic,disable-loading}.vue`.

use element_plus_rune::data::infinite_scroll::InfiniteScroll;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-infinite-scroll";
const KEY_BASIC: &str = "basic";
const KEY_DISABLE: &str = "disable-loading";
const MAX_DISABLE_ITEMS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct BasicDemoState {
    count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DisableDemoState {
    count: usize,
    loading: bool,
}

impl Default for DisableDemoState {
    fn default() -> Self {
        Self {
            count: 10,
            loading: false,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "滚动至底部时加载更多数据。基于 Scrollbar / OverlayScrollbar 复用实现，完整对齐 Element Plus 2.14.10 的 distance、delay_ms、disabled、immediate 与 height。"
    } else {
        "Load more data while reaching the bottom of the container. Built over Scrollbar / OverlayScrollbar with full Element Plus 2.14.10 distance, delay_ms, disabled, immediate, and height parity."
    };

    col()
        .key("ep-doc-infinite-scroll")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "is-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "列表在初始化时会自动填充容器高度（immediate = true），滚动到底部自动加载 +2 项。"
            } else {
                "Automatically fills the 300px container on mount (`immediate = true`) and loads +2 items when scrolling to the bottom."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "is-demo-disable-loading",
            if is_zh {
                "禁用加载 (disable-loading)"
            } else {
                "Disable Loading"
            },
            if is_zh {
                "滚动到底部自动加载 +2 项直到 20 项；可通过切换加载中状态验证 disabled 会阻止触发加载。"
            } else {
                "Loads +2 items until reaching 20 (`No more`). Toggle simulated loading to verify `disabled` blocks further triggers while showing the spinner."
            },
            build_disable_loading(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "InfiniteScroll 属性"
            } else {
                "InfiniteScroll Attributes"
            },
            INFINITE_SCROLL_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "InfiniteScroll 事件与插槽"
            } else {
                "InfiniteScroll Events & Slots"
            },
            INFINITE_SCROLL_EVENT_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disable-loading" => build_disable_loading(cx),
        _ => return None,
    })
}

fn list_item(key: String, idx: usize, danger: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let (bg, fg) = if danger {
        (theme.danger.light_9, theme.danger.base)
    } else {
        (theme.primary.light_9, theme.primary.base)
    };
    row()
        .key(key)
        .w_full()
        .h(50.0)
        .shrink_by(0.0)
        .center()
        .radius(theme.border_radius_base)
        .fill(bg)
        .child(
            text(idx.to_string())
                .font(theme.font_tabular(theme.font_size_base))
                .color(fg),
        )
}

fn build_basic(cx: &UiCtx) -> El {
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_BASIC, BasicDemoState::default);

    let store_load = cx.store().clone();
    let items = (1..=st.count).map(|i| list_item(format!("is-basic-item-{i}"), i, false, cx));

    InfiniteScroll::new("is-basic-list")
        .height(300.0)
        .immediate(true)
        .on_load_any(move |_| {
            store_load.update(STORE_SCOPE, KEY_BASIC, BasicDemoState::default, |s| {
                s.count = s.count.saturating_add(2);
            });
        })
        .child(col().w_full().padding(10.0).gap(10.0).children(items))
        .build(cx)
}

fn build_disable_loading(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_DISABLE, DisableDemoState::default);

    let no_more = st.count >= MAX_DISABLE_ITEMS;
    let disabled = st.loading || no_more;

    let store_load = cx.store().clone();

    let items = (1..=st.count).map(|i| list_item(format!("is-dis-item-{i}"), i, true, cx));

    let mut list_content = col().w_full().padding(10.0).gap(10.0).children(items);
    if st.loading {
        list_content = list_content.child(
            row()
                .key("is-dis-loading-row")
                .w_full()
                .h(36.0)
                .center()
                .gap(8.0)
                .child(
                    ElIcon::new(&icons::LOADING)
                        .size(14.0)
                        .color(theme.danger.base)
                        .spin(true)
                        .build(cx),
                )
                .child(
                    text(if is_zh { "加载中..." } else { "Loading..." })
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                ),
        );
    } else if no_more {
        list_content = list_content.child(
            row()
                .key("is-dis-nomore-row")
                .w_full()
                .h(36.0)
                .center()
                .child(
                    text(if is_zh { "没有更多了" } else { "No more" })
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                ),
        );
    }

    InfiniteScroll::new("is-disable-list")
        .height(300.0)
        .disabled(disabled)
        .on_load_any(move |_| {
            store_load.update(STORE_SCOPE, KEY_DISABLE, DisableDemoState::default, |s| {
                if !s.loading && s.count < MAX_DISABLE_ITEMS {
                    s.count = (s.count + 2).min(MAX_DISABLE_ITEMS);
                }
            });
        })
        .child(list_content)
        .build(cx)
}

const INFINITE_SCROLL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "height", desc: "Fixed height of the scroll container (pt)", ty: "f32", default: "None" },
    ApiRow { name: "max_height", desc: "Maximum height before vertical scrolling activates", ty: "f32", default: "None" },
    ApiRow { name: "distance", desc: "Trigger distance from the bottom edge (pt)", ty: "f32", default: "0.0" },
    ApiRow { name: "delay_ms", desc: "Throttle delay for scroll-triggered loads (ms)", ty: "u64", default: "200" },
    ApiRow { name: "disabled", desc: "Disable immediate fill checks and bottom loading", ty: "bool", default: "false" },
    ApiRow { name: "immediate", desc: "Run on_load immediately until content fills container", ty: "bool", default: "true" },
    ApiRow { name: "always", desc: "Always show overlay scrollbar thumb when overflowing", ty: "bool", default: "false" },
    ApiRow { name: "native", desc: "Suppress custom overlay scrollbar tracks", ty: "bool", default: "false" },
    ApiRow { name: "mask", desc: "Edge fade gradient mask forwarded to Scrollbar", ty: "ScrollbarMask", default: "None" },
    ApiRow { name: "scroll_to_y", desc: "One-shot declarative vertical scroll target", ty: "f32", default: "None" },
];

const INFINITE_SCROLL_EVENT_ROWS: &[ApiRow] = &[
    ApiRow { name: "on_load", desc: "Typed callback invoked when more items should load", ty: "Fn(&mut S, &mut Tx)", default: "-" },
    ApiRow { name: "on_load_any", desc: "State-erased load callback", ty: "Fn(&mut Tx)", default: "-" },
    ApiRow { name: "footer", desc: "Optional status/loading element below list content", ty: "El", default: "None" },
    ApiRow { name: "handle()", desc: "Imperative ScrollbarHandle for programmatic scrolling", ty: "ScrollbarHandle", default: "-" },
    ApiRow { name: "scroll_offset_key()", desc: "Inner Rune viewport key ({key}/wrap)", ty: "&str", default: "{key}/wrap" },
];
