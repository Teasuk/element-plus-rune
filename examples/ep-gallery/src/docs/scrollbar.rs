//! Interactive Element Plus `2.14.10` `Scrollbar` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/scrollbar/{basic-usage,max-height,horizontal-scroll,infinite-scroll,manual-scroll,scroll-mask}.vue`
//! plus an interactive `always` / `native` visibility mode showcase.

use element_plus_rune::basic::scrollbar::{
    Scrollbar, ScrollbarDirection, ScrollbarHandle, ScrollbarMask, ScrollbarScrollEvent,
};
use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, Drag, El, Phase, Tx, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-scrollbar";
const KEY_MAX_HEIGHT: &str = "max-height";
const KEY_INFINITE: &str = "infinite";
const KEY_MANUAL: &str = "manual";
const KEY_MANUAL_TRACK_W: &str = "manual-track-w";
const KEY_MASK_MODE: &str = "mask-mode";
const KEY_ALWAYS_MODE: &str = "always-mode";

const MANUAL_BAR_KEY: &str = "sb-manual-bar";
const DEFAULT_MANUAL_MAX: f32 = 820.0;
const DEFAULT_TRACK_W: f32 = 360.0;
const THUMB_SIZE: f32 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MaxHeightState {
    count: usize,
}

impl Default for MaxHeightState {
    fn default() -> Self {
        Self { count: 3 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct InfiniteState {
    count: usize,
}

impl Default for InfiniteState {
    fn default() -> Self {
        Self { count: 30 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ManualScrollState {
    scroll_top: f32,
    max_scroll: f32,
}

impl Default for ManualScrollState {
    fn default() -> Self {
        Self {
            scroll_top: 0.0,
            max_scroll: DEFAULT_MANUAL_MAX,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ManualTrackWidth(f32);

impl Default for ManualTrackWidth {
    fn default() -> Self {
        Self(DEFAULT_TRACK_W)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MaskModeState(ScrollbarMask);

impl Default for MaskModeState {
    fn default() -> Self {
        Self(ScrollbarMask::All)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AlwaysModeState {
    always: bool,
    native: bool,
}

impl Default for AlwaysModeState {
    fn default() -> Self {
        Self {
            always: true,
            native: false,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于替换浏览器原生滚动条，复用零重建 OverlayScrollbar 原语，完整对齐 Element Plus 2.14.10 的最大高度、横向滚动、常显/原生模式、无限滚动、手动滚动与边缘渐隐遮罩。"
    } else {
        "Replaces native scrollbars using the shared zero-rebuild OverlayScrollbar primitive, matching Element Plus 2.14.10 max-height, horizontal, always/native, infinite, manual scroll, and edge mask behaviors."
    };

    col()
        .key("ep-doc-scrollbar")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "sb-demo-basic",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Set a fixed container height (`400px`) to enable smooth vertical overlay scrolling.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-max-height",
            if is_zh { "最大高度 (max-height)" } else { "Max height" },
            "The scrollbar appears automatically only after content exceeds `max-height` (`400px`).",
            build_max_height(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-horizontal",
            if is_zh { "横向滚动 (horizontal-scroll)" } else { "Horizontal scroll" },
            "Enable horizontal overflow scrolling when flex content exceeds container width.",
            build_horizontal_scroll(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-always",
            if is_zh { "常显与原生模式 (always / native)" } else { "Always & native modes" },
            "Toggle between hover auto-hide (`always=false`), persistent thumb (`always=true`), and hidden overlay (`native=true`).",
            build_always(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-manual",
            if is_zh { "手动滚动 (manual-scroll)" } else { "Manual scroll" },
            "Control scroll position imperatively via `ScrollbarHandle` buttons or the 1:1 draggable scrub bar (Escape rolls back).",
            build_manual_scroll(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-infinite",
            if is_zh { "无限滚动 (infinite-scroll)" } else { "Infinite scroll" },
            "Listen to `on_end_reached` and append 5 more items whenever the user scrolls to the bottom.",
            build_infinite_scroll(cx),
            cx,
        ))
        .child(demo_card(
            "sb-demo-mask",
            if is_zh { "滚动遮罩 (scroll-mask)" } else { "Scroll mask" },
            "Fade overflowing edges with live `mask` gradients (`Off`, `All`, `Top`, `Bottom`, `Left`, `Right`).",
            build_scroll_mask(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Scrollbar 属性" } else { "Scrollbar Attributes" },
            SCROLLBAR_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Scrollbar 事件与句柄" } else { "Scrollbar Events & Handle" },
            SCROLLBAR_EVENT_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" | "basic" => build_basic_usage(cx),
        "max-height" => build_max_height(cx),
        "horizontal-scroll" | "horizontal" => build_horizontal_scroll(cx),
        "always" => build_always(cx),
        "manual-scroll" => build_manual_scroll(cx),
        "infinite-scroll" => build_infinite_scroll(cx),
        "scroll-mask" => build_scroll_mask(cx),
        _ => return None,
    })
}

fn demo_v_item(key: String, idx: usize, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .key(key)
        .w_full()
        .h(50.0)
        .shrink_by(0.0)
        .center()
        .radius(theme.border_radius_base)
        .fill(theme.primary.light_9)
        .child(
            text(idx.to_string())
                .font(theme.font_tabular(theme.font_size_base))
                .color(theme.primary.base),
        )
}

fn demo_h_item(key: String, idx: usize, danger: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let (bg, fg) = if danger {
        (theme.danger.light_9, theme.danger.base)
    } else {
        (theme.primary.light_9, theme.primary.base)
    };
    row()
        .key(key)
        .w(100.0)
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

fn build_basic_usage(cx: &UiCtx) -> El {
    let items = (1..=20).map(|i| demo_v_item(format!("sb-basic-item-{i}"), i, cx));
    Scrollbar::new("sb-basic-bar")
        .height(400.0)
        .child(col().w_full().padding(10.0).gap(10.0).children(items))
        .build(cx)
}

fn build_max_height(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_MAX_HEIGHT, MaxHeightState::default);

    let store_add = cx.store().clone();
    let store_del = cx.store().clone();

    let items = (1..=st.count).map(|i| demo_v_item(format!("sb-maxh-item-{i}"), i, cx));

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if is_zh { "添加项" } else { "Add Item" })
                        .key("sb-maxh-add")
                        .primary()
                        .plain(true)
                        .size(ComponentSize::Small)
                        .icon(&icons::PLUS)
                        .on_press_any(move |_| {
                            store_add.update(
                                STORE_SCOPE,
                                KEY_MAX_HEIGHT,
                                MaxHeightState::default,
                                |s| {
                                    s.count = s.count.saturating_add(1);
                                },
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new(if is_zh { "删除项" } else { "Delete Item" })
                        .key("sb-maxh-del")
                        .size(ComponentSize::Small)
                        .icon(&icons::MINUS)
                        .disabled(st.count == 0)
                        .on_press_any(move |_| {
                            store_del.update(
                                STORE_SCOPE,
                                KEY_MAX_HEIGHT,
                                MaxHeightState::default,
                                |s| {
                                    s.count = s.count.saturating_sub(1);
                                },
                            );
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("count = {}", st.count),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
        )
        .child(
            Scrollbar::new("sb-maxh-bar")
                .max_height(400.0)
                .child(col().w_full().padding(10.0).gap(10.0).children(items))
                .build(cx),
        )
}

fn build_horizontal_scroll(cx: &UiCtx) -> El {
    let items = (1..=50).map(|i| demo_h_item(format!("sb-horiz-item-{i}"), i, true, cx));
    Scrollbar::new("sb-horiz-bar")
        .horizontal(true)
        .vertical(false)
        .child(row().padding(10.0).gap(10.0).children(items))
        .build(cx)
}

fn build_always(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let mode = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_ALWAYS_MODE, AlwaysModeState::default);

    let active_idx = if mode.native {
        2
    } else if mode.always {
        1
    } else {
        0
    };
    let options = [
        (if is_zh { "悬停显示 (optional)" } else { "Hover reveal" }, false, false),
        (if is_zh { "始终显示 (always)" } else { "Always visible" }, true, false),
        (if is_zh { "隐藏覆盖条 (native)" } else { "Native / hidden" }, false, true),
    ];

    let items = (1..=16).map(|i| demo_v_item(format!("sb-always-item-{i}"), i, cx));

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(options.into_iter().enumerate().map(|(idx, (lbl, always, native))| {
                    let store = cx.store().clone();
                    Button::new(lbl)
                        .key(format!("sb-always-opt-{idx}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(active_idx != idx)
                        .on_press_any(move |_| {
                            store.set(
                                STORE_SCOPE,
                                KEY_ALWAYS_MODE,
                                AlwaysModeState { always, native },
                            );
                        })
                        .build(cx)
                }))
                .child(pill_badge(
                    &format!("always={} native={}", mode.always, mode.native),
                    theme.fill_color_light,
                    theme.text_color_regular,
                    Some(theme.border_color_lighter),
                    cx,
                )),
        )
        .child(
            Scrollbar::new("sb-always-bar")
                .height(260.0)
                .always(mode.always)
                .native(mode.native)
                .child(col().w_full().padding(10.0).gap(10.0).children(items))
                .build(cx),
        )
}

fn build_manual_scroll(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_MANUAL, ManualScrollState::default);
    let max_scroll = st.max_scroll.max(1.0);
    let current_y = st.scroll_top.clamp(0.0, max_scroll);
    let pct = (current_y / max_scroll).clamp(0.0, 1.0);
    let track_w = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_MANUAL_TRACK_W, ManualTrackWidth::default)
        .0
        .max(40.0);

    let handle = ScrollbarHandle::new(MANUAL_BAR_KEY);
    let store_scroll = cx.store().clone();

    let items = (1..=20).map(|i| demo_v_item(format!("sb-manual-item-{i}"), i, cx));

    let bar = Scrollbar::new(MANUAL_BAR_KEY)
        .height(400.0)
        .always(true)
        .on_scroll_any(move |ev: ScrollbarScrollEvent, _tx: &mut Tx| {
            let next_max = ev.pos.max[1].max(0.0);
            store_scroll.set(
                STORE_SCOPE,
                KEY_MANUAL,
                ManualScrollState {
                    scroll_top: ev.scroll_top.max(0.0),
                    max_scroll: if next_max > 0.5 {
                        next_max
                    } else {
                        DEFAULT_MANUAL_MAX
                    },
                },
            );
        })
        .child(col().w_full().padding(10.0).gap(10.0).children(items))
        .build(cx);

    let make_jump_btn = |key: &str, label: &str, icon: &'static rune::Icon, target: f32, glide: bool| {
        let h = handle.clone();
        let store = cx.store().clone();
        Button::new(label)
            .key(key)
            .size(ComponentSize::Small)
            .icon(icon)
            .on_press_any(move |tx: &mut Tx| {
                let st_now = store.get::<ManualScrollState>(STORE_SCOPE, KEY_MANUAL).unwrap_or_default();
                let max_now = st_now.max_scroll.max(0.0);
                let next_y = target.clamp(0.0, max_now);
                store.set(
                    STORE_SCOPE,
                    KEY_MANUAL,
                    ManualScrollState {
                        scroll_top: next_y,
                        max_scroll: st_now.max_scroll,
                    },
                );
                if glide {
                    h.scroll_to_glide(tx, 0.0, next_y);
                } else {
                    h.set_scroll_top(tx, next_y);
                }
            })
            .build(cx)
    };

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(make_jump_btn("sb-man-top", if is_zh { "顶部" } else { "Top" }, &icons::TOP, 0.0, true))
        .child(make_jump_btn("sb-man-up", "-200px", &icons::ARROW_UP, current_y - 200.0, false))
        .child(make_jump_btn("sb-man-down", "+200px", &icons::ARROW_DOWN, current_y + 200.0, false))
        .child(make_jump_btn(
            "sb-man-mid",
            if is_zh { "中间 (50%)" } else { "Mid (50%)" },
            &icons::SORT,
            max_scroll * 0.5,
            true,
        ))
        .child(make_jump_btn(
            "sb-man-bottom",
            if is_zh { "底部" } else { "Bottom" },
            &icons::BOTTOM,
            max_scroll,
            true,
        ))
        .child(pill_badge(
            &format!("{:.0} / {:.0} px", current_y, max_scroll),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    // 1:1 draggable/clickable scrub bar mirroring manual-scroll.vue's <el-slider>.
    let store_layout = cx.store().clone();
    let store_drag = cx.store().clone();
    let handle_drag = handle.clone();
    let fill_w = (track_w * pct).clamp(0.0, track_w);
    let thumb_left = (fill_w - THUMB_SIZE * 0.5).clamp(0.0, (track_w - THUMB_SIZE).max(0.0));

    let slider_track = el()
        .key("sb-man-slider")
        .w_full()
        .h(24.0)
        .min_w(0.0)
        .cursor(Cursor::Pointer)
        .role("slider")
        .label("Manual scroll position")
        .on_layout_any(move |rect: [f32; 4], tx: &mut Tx| {
            let new_w = rect[2];
            if new_w > 1.0 {
                let prev = store_layout
                    .get::<ManualTrackWidth>(STORE_SCOPE, KEY_MANUAL_TRACK_W)
                    .map(|w| w.0)
                    .unwrap_or(0.0);
                if (prev - new_w).abs() > 0.5 {
                    store_layout.set_silent(STORE_SCOPE, KEY_MANUAL_TRACK_W, ManualTrackWidth(new_w));
                    tx.instant();
                    return;
                }
            }
            tx.live_only();
        })
        .on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
            if d.phase == Phase::Down {
                let cur = store_drag
                    .get::<ManualScrollState>(STORE_SCOPE, KEY_MANUAL)
                    .unwrap_or_default();
                let w = store_drag
                    .get::<ManualTrackWidth>(STORE_SCOPE, KEY_MANUAL_TRACK_W)
                    .map(|v| v.0)
                    .filter(|&v| v > 1.0)
                    .unwrap_or(DEFAULT_TRACK_W);
                d.set_data_rect([cur.scroll_top, w, cur.max_scroll.max(0.0), 0.0]);
            }
            let [orig_y, saved_w, saved_max, _] = d.data_rect();
            let target = if d.cancelled() {
                orig_y
            } else {
                let ratio = (d.x / saved_w.max(1.0)).clamp(0.0, 1.0);
                ratio * saved_max
            };
            store_drag.set(
                STORE_SCOPE,
                KEY_MANUAL,
                ManualScrollState {
                    scroll_top: target,
                    max_scroll: if saved_max > 0.5 {
                        saved_max
                    } else {
                        DEFAULT_MANUAL_MAX
                    },
                },
            );
            handle_drag.set_scroll_top(tx, target);
        })
        .child(
            el().key("sb-man-rail")
                .pin(Some(0.0), Some(9.0), Some(0.0), None)
                .h(6.0)
                .radius(3.0)
                .fill(theme.border_color_lighter),
        )
        .child(
            el().key("sb-man-fill")
                .pin(Some(0.0), Some(9.0), None, None)
                .w(fill_w)
                .h(6.0)
                .radius(3.0)
                .fill(theme.primary.base),
        )
        .child(
            el().key("sb-man-thumb")
                .pin(Some(thumb_left), Some(4.0), None, None)
                .size(THUMB_SIZE, THUMB_SIZE)
                .radius(THUMB_SIZE * 0.5)
                .center()
                .fill(theme.primary.base)
                .child(
                    el().size(THUMB_SIZE - 4.0, THUMB_SIZE - 4.0)
                        .radius((THUMB_SIZE - 4.0) * 0.5)
                        .fill(theme.bg_color),
                ),
        );

    col()
        .w_full()
        .gap(12.0)
        .child(bar)
        .child(slider_track)
        .child(controls)
}

fn build_infinite_scroll(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_INFINITE, InfiniteState::default);

    let store_end = cx.store().clone();
    let store_reset = cx.store().clone();

    let items = (1..=st.count).map(|i| demo_v_item(format!("sb-inf-item-{i}"), i, cx));

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(pill_badge(
                    &format!(
                        "{}: {}",
                        if is_zh { "已加载" } else { "Loaded items" },
                        st.count
                    ),
                    theme.success.light_9,
                    theme.success.base,
                    Some(theme.success.light_5),
                    cx,
                ))
                .child(
                    Button::new(if is_zh { "重置为 30 项" } else { "Reset (30)" })
                        .key("sb-inf-reset")
                        .size(ComponentSize::Small)
                        .icon(&icons::REFRESH_LEFT)
                        .on_press_any(move |_| {
                            store_reset.set(STORE_SCOPE, KEY_INFINITE, InfiniteState::default());
                        })
                        .build(cx),
                )
                .child(
                    text(if is_zh {
                        "滚动到底部自动加载 +5 项"
                    } else {
                        "Scroll to bottom to load +5 items"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                ),
        )
        .child(
            Scrollbar::new("sb-inf-bar")
                .height(400.0)
                .on_end_reached_any(move |dir: ScrollbarDirection, _tx: &mut Tx| {
                    if dir == ScrollbarDirection::Bottom {
                        store_end.update(
                            STORE_SCOPE,
                            KEY_INFINITE,
                            InfiniteState::default,
                            |s| {
                                s.count = s.count.saturating_add(5);
                            },
                        );
                    }
                })
                .child(col().w_full().padding(10.0).gap(10.0).children(items))
                .build(cx),
        )
}

fn build_scroll_mask(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let mode = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_MASK_MODE, MaskModeState::default)
        .0;

    let modes = [
        ("Off", ScrollbarMask::None),
        ("All", ScrollbarMask::All),
        ("Top", ScrollbarMask::Edge(ScrollbarDirection::Top)),
        ("Bottom", ScrollbarMask::Edge(ScrollbarDirection::Bottom)),
        ("Left", ScrollbarMask::Edge(ScrollbarDirection::Left)),
        ("Right", ScrollbarMask::Edge(ScrollbarDirection::Right)),
    ];

    let v_items = (1..=20).map(|i| demo_v_item(format!("sb-mask-v-item-{i}"), i, cx));
    let h_items = (1..=20).map(|i| demo_h_item(format!("sb-mask-h-item-{i}"), i, false, cx));

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(modes.into_iter().map(|(lbl, val)| {
                    let store = cx.store().clone();
                    Button::new(lbl)
                        .key(format!("sb-mask-btn-{lbl}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(mode != val)
                        .on_press_any(move |_| {
                            store.set(STORE_SCOPE, KEY_MASK_MODE, MaskModeState(val));
                        })
                        .build(cx)
                })),
        )
        .child(
            text(if is_zh { "纵向滚动" } else { "Vertical scrolling" })
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            Scrollbar::new("sb-mask-v-bar")
                .height(240.0)
                .mask(mode)
                .mask_size(48.0)
                .mask_color(theme.bg_color)
                .child(col().w_full().padding(10.0).gap(10.0).children(v_items))
                .build(cx),
        )
        .child(
            text(if is_zh { "横向滚动" } else { "Horizontal scrolling" })
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            Scrollbar::new("sb-mask-h-bar")
                .horizontal(true)
                .vertical(false)
                .mask(mode)
                .mask_size(48.0)
                .mask_color(theme.bg_color)
                .child(row().padding(10.0).gap(10.0).children(h_items))
                .build(cx),
        )
}

const SCROLLBAR_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "height", desc: "Fixed height of scrollbar container (pt)", ty: "f32", default: "None" },
    ApiRow { name: "max_height", desc: "Maximum height before vertical scrolling activates", ty: "f32", default: "None" },
    ApiRow { name: "always", desc: "Always show overlay thumbs when overflowing", ty: "bool", default: "false" },
    ApiRow { name: "native", desc: "Suppress custom overlay scrollbar tracks", ty: "bool", default: "false" },
    ApiRow { name: "min_size", desc: "Minimum thumb length (pt)", ty: "f32", default: "20.0" },
    ApiRow { name: "noresize", desc: "Mark container as fixed-size (noresize parity)", ty: "bool", default: "false" },
    ApiRow { name: "horizontal", desc: "Enable horizontal scroll axis", ty: "bool", default: "false" },
    ApiRow { name: "vertical", desc: "Enable vertical scroll axis", ty: "bool", default: "true" },
    ApiRow { name: "distance", desc: "Trigger distance from edge for on_end_reached (pt)", ty: "f32", default: "0.0" },
    ApiRow { name: "mask", desc: "Edge fade mask (bool, direction, or ScrollbarMask)", ty: "ScrollbarMask", default: "None" },
    ApiRow { name: "mask_size", desc: "Edge fade mask thickness (pt)", ty: "f32", default: "40.0" },
    ApiRow { name: "mask_color", desc: "Opaque edge color for gradient mask", ty: "Color", default: "bg_color" },
    ApiRow { name: "scroll_to_x / y", desc: "One-shot declarative scroll target per value change", ty: "f32", default: "None" },
    ApiRow { name: "insets", desc: "Four-side track clearance for sticky/pinned areas", ty: "OverlayScrollBarInsets", default: "ZERO" },
];

const SCROLLBAR_EVENT_ROWS: &[ApiRow] = &[
    ApiRow { name: "on_scroll", desc: "Typed callback receiving ScrollbarScrollEvent + Tx", ty: "Fn(&mut S, Ev, &mut Tx)", default: "-" },
    ApiRow { name: "on_scroll_any", desc: "State-erased scroll callback", ty: "Fn(Ev, &mut Tx)", default: "-" },
    ApiRow { name: "on_end_reached", desc: "Triggered when scroll hits an edge within distance", ty: "Fn(&mut S, Dir, &mut Tx)", default: "-" },
    ApiRow { name: "on_end_reached_any", desc: "State-erased end-reached callback", ty: "Fn(Dir, &mut Tx)", default: "-" },
    ApiRow { name: "handle()", desc: "Imperative handle (set_scroll_top, scroll_to_glide)", ty: "ScrollbarHandle", default: "-" },
    ApiRow { name: "scroll_offset_key()", desc: "Inner Rune viewport key ({key}/wrap)", ty: "&str", default: "{key}/wrap" },
];
