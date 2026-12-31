//! Interactive Element Plus `2.14.10` `Affix` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/affix/{basic,fixed,target}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::basic::scrollbar::{Scrollbar, ScrollbarHandle};
use element_plus_rune::navigation::{Affix, AffixPosition};
use element_plus_rune::prelude::*;
use rune::{El, Tx, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-affix";
const KEY_BASIC: &str = "basic";
const KEY_FIXED: &str = "fixed";
const KEY_TARGET: &str = "target";

const SB_BASIC: &str = "affix-basic-sb";
const SB_FIXED: &str = "affix-fixed-sb";
const SB_TARGET: &str = "affix-target-sb";

#[derive(Clone, Copy, Debug, PartialEq)]
struct AffixDemoState {
    fixed: bool,
    changes: usize,
    offset: f32,
}

impl AffixDemoState {
    const fn new(offset: f32) -> Self {
        Self {
            fixed: false,
            changes: 0,
            offset,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "将页面元素固定在特定可视区域，基于 Rune 原生粘性绘制偏移实现零延迟固钉与 0 FPS 静止开销。"
    } else {
        "Fix an element to a specific visible viewport edge with zero-lag native sticky paint shifts and 0-FPS idle cost."
    };

    col()
        .key("ep-doc-affix")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "affix-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Scroll inside the viewport to pin the button `offset` px below the top edge (default demo: `120px`).",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "affix-demo-target",
            if is_zh { "指定容器 (target)" } else { "Target container" },
            "The affix stays fixed inside its parent container (`360px` tinted box) and is smoothly pushed out as the container scrolls away.",
            build_target(cx),
            cx,
        ))
        .child(demo_card(
            "affix-demo-fixed",
            if is_zh { "固定位置 (fixed)" } else { "Fixed position" },
            "Set `position` to `AffixPosition::Bottom` with `offset = 20px` to pin the button above the bottom edge until scrolling reaches it.",
            build_fixed(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Affix 属性" } else { "Affix Attributes" },
            AFFIX_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Affix 事件与查询" } else { "Affix Events & Helpers" },
            AFFIX_EVENT_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "fixed" => build_fixed(cx),
        "target" => build_target(cx),
        _ => return None,
    })
}

fn status_pill(fixed: bool, changes: usize, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let (label, bg, fg, border) = if fixed {
        (
            if is_zh { "已固定" } else { "Fixed" },
            theme.success.light_9,
            theme.success.base,
            theme.success.light_5,
        )
    } else {
        (
            if is_zh { "未固定" } else { "Normal" },
            theme.info.light_9,
            theme.info.base,
            theme.info.light_5,
        )
    };
    row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(label, bg, fg, Some(border), cx))
        .child(
            text(format!(
                "{}: {changes}",
                if is_zh { "状态切换" } else { "Changes" }
            ))
            .font(theme.font_tabular(theme.font_size_extra_small))
            .color(theme.text_color_secondary),
        )
}

fn spacer_note(key: &str, h: f32, label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .key(key.to_owned())
        .w_full()
        .h(h)
        .padding(12.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_light)
        .child(
            text(label.to_owned())
                .w_full()
                .min_w(0.0)
                .font(theme.font_sm())
                .color(theme.text_color_secondary)
                .wrap(),
        )
}

fn jump_button(key: &str, label: &str, sb: ScrollbarHandle, y: f32, cx: &UiCtx) -> El {
    Button::new(label)
        .key(key)
        .size(ComponentSize::Small)
        .on_press_any(move |tx: &mut Tx| sb.scroll_to_glide(tx, 0.0, y))
        .build(cx)
}

fn build_basic(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_BASIC, || AffixDemoState::new(120.0));
    let sb_handle = ScrollbarHandle::new(SB_BASIC);
    let store_change = cx.store().clone();

    let offset_buttons = [0.0_f32, 48.0, 120.0].into_iter().map(|off| {
        let store = cx.store().clone();
        let active = (st.offset - off).abs() < 0.5;
        Button::new(format!("{off:.0}px"))
            .key(format!("affix-basic-off-{off:.0}"))
            .size(ComponentSize::Small)
            .primary()
            .plain(!active)
            .on_press_any(move |_| {
                store.update(
                    STORE_SCOPE,
                    KEY_BASIC,
                    || AffixDemoState::new(120.0),
                    |cur| cur.offset = off,
                );
            })
            .build(cx)
    });

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(status_pill(st.fixed, st.changes, cx))
                .children(offset_buttons)
                .child(jump_button(
                    "affix-basic-top",
                    if is_zh { "顶部" } else { "Top" },
                    sb_handle.clone(),
                    0.0,
                    cx,
                ))
                .child(jump_button(
                    "affix-basic-mid",
                    if is_zh { "向下滚动" } else { "Scroll Down" },
                    sb_handle.clone(),
                    320.0,
                    cx,
                )),
        )
        .child(
            Scrollbar::new(SB_BASIC)
                .height(300.0)
                .always(true)
                .child(
                    col()
                        .w_full()
                        .padding(14.0)
                        .gap(12.0)
                        .child(spacer_note(
                            "affix-basic-lead",
                            180.0,
                            if is_zh {
                                "向下滚动以触发顶部固钉…"
                            } else {
                                "Scroll down to trigger the top affix..."
                            },
                            cx,
                        ))
                        .child(
                            Affix::new("affix-basic-widget")
                                .position(AffixPosition::Top)
                                .offset(st.offset)
                                .target_scroll_key(sb_handle.scroll_offset_key())
                                .on_change_any(move |fixed, _| {
                                    store_change.update(
                                        STORE_SCOPE,
                                        KEY_BASIC,
                                        || AffixDemoState::new(120.0),
                                        |cur| {
                                            cur.fixed = fixed;
                                            cur.changes = cur.changes.saturating_add(1);
                                        },
                                    );
                                })
                                .child(
                                    Button::new(format!("Offset top {:.0}px", st.offset))
                                        .key("affix-basic-btn")
                                        .primary()
                                        .build(cx),
                                )
                                .build(cx),
                        )
                        .child(spacer_note(
                            "affix-basic-trail",
                            620.0,
                            if is_zh {
                                "继续滚动，按钮将保持固定在设定偏移位置。"
                            } else {
                                "Keep scrolling: the button stays pinned at the configured top offset."
                            },
                            cx,
                        )),
                )
                .build(cx),
        )
}

fn build_target(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_TARGET, || AffixDemoState::new(80.0));
    let sb_handle = ScrollbarHandle::new(SB_TARGET);
    let store_change = cx.store().clone();

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(status_pill(st.fixed, st.changes, cx))
                .child(jump_button(
                    "affix-target-top",
                    if is_zh { "顶部" } else { "Top" },
                    sb_handle.clone(),
                    0.0,
                    cx,
                ))
                .child(jump_button(
                    "affix-target-mid",
                    if is_zh { "容器内部" } else { "Inside Target" },
                    sb_handle.clone(),
                    220.0,
                    cx,
                ))
                .child(jump_button(
                    "affix-target-past",
                    if is_zh { "滚出容器" } else { "Past Target" },
                    sb_handle.clone(),
                    520.0,
                    cx,
                )),
        )
        .child(
            Scrollbar::new(SB_TARGET)
                .height(280.0)
                .always(true)
                .child(
                    col()
                        .w_full()
                        .padding(14.0)
                        .gap(12.0)
                        .child(
                            col()
                                .key("affix-target-container")
                                .w_full()
                                .h(360.0)
                                .pt(16.0)
                                .radius(theme.border_radius_base)
                                .fill(theme.primary.light_9)
                                .child(
                                    Affix::new("affix-target-widget")
                                        .position(AffixPosition::Top)
                                        .offset(80.0)
                                        .target_scroll_key(sb_handle.scroll_offset_key())
                                        .on_change_any(move |fixed, _| {
                                            store_change.update(
                                                STORE_SCOPE,
                                                KEY_TARGET,
                                                || AffixDemoState::new(80.0),
                                                |cur| {
                                                    cur.fixed = fixed;
                                                    cur.changes = cur.changes.saturating_add(1);
                                                },
                                            );
                                        })
                                        .child(
                                            row().w_full().justify_center().child(
                                                Button::new("Target container")
                                                    .key("affix-target-btn")
                                                    .primary()
                                                    .build(cx),
                                            ),
                                        )
                                        .build(cx),
                                )
                                .child(el().h(1.0)),
                        )
                        .child(spacer_note(
                            "affix-target-after",
                            540.0,
                            if is_zh {
                                "超出目标容器后，固钉随容器底部平稳推离可视区。"
                            } else {
                                "Once the tinted container scrolls out, the affix is pushed away cleanly."
                            },
                            cx,
                        )),
                )
                .build(cx),
        )
}

fn build_fixed(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_FIXED, || AffixDemoState::new(20.0));
    let sb_handle = ScrollbarHandle::new(SB_FIXED);
    let store_change = cx.store().clone();

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(status_pill(st.fixed, st.changes, cx))
                .child(jump_button(
                    "affix-fixed-top",
                    if is_zh { "顶部 (固定)" } else { "Top (Fixed)" },
                    sb_handle.clone(),
                    0.0,
                    cx,
                ))
                .child(jump_button(
                    "affix-fixed-bottom",
                    if is_zh { "底部 (释放)" } else { "Bottom (Released)" },
                    sb_handle.clone(),
                    420.0,
                    cx,
                )),
        )
        .child(
            Scrollbar::new(SB_FIXED)
                .height(280.0)
                .always(true)
                .child(
                    col()
                        .w_full()
                        .padding(14.0)
                        .gap(12.0)
                        .child(spacer_note(
                            "affix-fixed-lead",
                            480.0,
                            if is_zh {
                                "向下滚动到底部，观察底部固钉按钮释放回文档流。"
                            } else {
                                "Scroll toward the bottom to watch the bottom-pinned button release into flow."
                            },
                            cx,
                        ))
                        .child(
                            Affix::new("affix-fixed-widget")
                                .position(AffixPosition::Bottom)
                                .offset(20.0)
                                .target_scroll_key(sb_handle.scroll_offset_key())
                                .on_change_any(move |fixed, _| {
                                    store_change.update(
                                        STORE_SCOPE,
                                        KEY_FIXED,
                                        || AffixDemoState::new(20.0),
                                        |cur| {
                                            cur.fixed = fixed;
                                            cur.changes = cur.changes.saturating_add(1);
                                        },
                                    );
                                })
                                .child(
                                    Button::new("Offset bottom 20px")
                                        .key("affix-fixed-btn")
                                        .primary()
                                        .build(cx),
                                )
                                .build(cx),
                        )
                        .child(spacer_note(
                            "affix-fixed-trail",
                            80.0,
                            if is_zh { "已到达容器底部区域。" } else { "Bottom section reached." },
                            cx,
                        )),
                )
                .build(cx),
        )
}

const AFFIX_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "position",
        desc: "Viewport edge to pin to",
        ty: "AffixPosition",
        default: "Top",
    },
    ApiRow {
        name: "offset",
        desc: "Offset distance from the pinned edge in logical points",
        ty: "f32",
        default: "0.0",
    },
    ApiRow {
        name: "z_index",
        desc: "Preserved for EP API parity (Rune lifts sticky elements above later siblings automatically)",
        ty: "i32",
        default: "100",
    },
    ApiRow {
        name: "target_scroll_key",
        desc: "Optional scroll viewport key for accurate scroll_top reporting",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "teleported",
        desc: "Preserved for Element Plus API parity",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "child / children",
        desc: "Content mounted inside the affixed container",
        ty: "El",
        default: "—",
    },
];

const AFFIX_EVENT_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "on_change",
        desc: "Typed callback fired when fixed state transitions",
        ty: "Fn(&mut S, bool, &mut Tx)",
        default: "None",
    },
    ApiRow {
        name: "on_change_any",
        desc: "State-erased callback fired when fixed state transitions",
        ty: "Fn(bool, &mut Tx)",
        default: "None",
    },
    ApiRow {
        name: "on_scroll",
        desc: "Typed callback receiving AffixScrollEvent { scroll_top, fixed }",
        ty: "Fn(&mut S, AffixScrollEvent, &mut Tx)",
        default: "None",
    },
    ApiRow {
        name: "on_scroll_any",
        desc: "State-erased callback receiving AffixScrollEvent",
        ty: "Fn(AffixScrollEvent, &mut Tx)",
        default: "None",
    },
    ApiRow {
        name: "Affix::is_fixed",
        desc: "Reads last observed fixed flag from WidgetStore",
        ty: "fn(&WidgetStore, &str, &str) -> bool",
        default: "false",
    },
];
