//! Interactive Element Plus `2.14.10` `Backtop` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/backtop/{basic,custom,target-element}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::navigation::backtop::{
    BACKTOP_SIZE, Backtop, BacktopHandle, DEFAULT_BACKTOP_BOTTOM, DEFAULT_BACKTOP_RIGHT,
    DEFAULT_BACKTOP_VISIBILITY_HEIGHT,
};
use element_plus_rune::prelude::*;
use rune::{El, ScrollGlide, ScrollPos, ScrollSpec, StateAccess, Tx, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-backtop";
const KEY_BASIC_PRESSES: &str = "basic-presses";
const KEY_CUSTOM_PRESSES: &str = "custom-presses";
const KEY_TARGET_STATE: &str = "target-state";

const BASIC_SCROLLER_KEY: &str = "bt-basic-scroller";
const BASIC_BACKTOP_KEY: &str = "bt-basic-btn";
const CUSTOM_SCROLLER_KEY: &str = "bt-custom-scroller";
const CUSTOM_BACKTOP_KEY: &str = "bt-custom-btn";
const TARGET_SCROLLER_KEY: &str = "bt-target-scroller";
const TARGET_BACKTOP_KEY: &str = "bt-target-btn";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct TargetDemoState {
    scroll_top: f32,
    presses: usize,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "返回页面或指定滚动容器顶部的悬浮按钮，对齐 Element Plus 2.14.10 的 40×40 圆形投影外观、平滑回顶与自定义插槽。"
    } else {
        "A floating button that smoothly glides a scroll container back to top, matching Element Plus 2.14.10 sizing, elevation, threshold visibility, and custom slot support."
    };

    col()
        .key("ep-doc-backtop")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "backtop-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Scroll down past 200px (or click Jump Down) to reveal the floating 40×40 Backtop button, then press it to glide smoothly to top.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "backtop-demo-custom",
            if is_zh { "自定义内容 (custom)" } else { "Customizations" },
            "Replace the default CaretTop icon via `child(Some(Slot::render(...)))` inside the 40×40 display area.",
            build_custom(cx),
            cx,
        ))
        .child(demo_card(
            "backtop-demo-target-element",
            if is_zh { "指定滚动容器 (target-element)" } else { "Scroll container" },
            "Bind `target_scroll_key` and `BacktopHandle::attach_observer` to a dedicated 200px-tall bordered scroll container (`right: 20, bottom: 20`).",
            build_target_element(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Backtop 属性" } else { "Backtop Attributes" },
            BACKTOP_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "BacktopHandle 方法" } else { "BacktopHandle Methods" },
            BACKTOP_HANDLE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "custom" | "customization" => build_custom(cx),
        "target-element" => build_target_element(cx),
        _ => return None,
    })
}

fn scroll_demo_row(key: String, idx: usize, hint: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .key(key)
        .w_full()
        .h(36.0)
        .shrink_by(0.0)
        .px(12.0)
        .center_y()
        .gap(10.0)
        .radius(theme.border_radius_base)
        .fill(if idx % 2 == 0 {
            theme.fill_color_extra_light
        } else {
            theme.fill_color_lighter
        })
        .child(
            text(format!("{idx:02}"))
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.primary.base),
        )
        .child(
            text(hint)
                .font(theme.font_base())
                .color(theme.text_color_regular),
        )
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let presses = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_BASIC_PRESSES, || 0usize);
    let store_press = cx.store().clone();

    let handle = BacktopHandle::new(BASIC_BACKTOP_KEY);
    let items = (1..=30).map(|i| {
        scroll_demo_row(
            format!("bt-basic-row-{i}"),
            i,
            if is_zh {
                "向下滚动超过 200px 后右下角显示回到顶部按钮。"
            } else {
                "Scroll down past 200px to see the bottom-right Backtop button."
            },
            cx,
        )
    });

    let scroller = col()
        .key(BASIC_SCROLLER_KEY)
        .w_full()
        .h(260.0)
        .padding(12.0)
        .gap(6.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(items);
    let scroller = handle.attach_observer(scroller, cx);

    let backtop = Backtop::new()
        .key(BASIC_BACKTOP_KEY)
        .target_scroll_key(BASIC_SCROLLER_KEY)
        .visibility_height(DEFAULT_BACKTOP_VISIBILITY_HEIGHT)
        .right(DEFAULT_BACKTOP_RIGHT)
        .bottom(DEFAULT_BACKTOP_BOTTOM)
        .on_press_any(move |_| {
            let cur = store_press
                .get::<usize>(STORE_SCOPE, KEY_BASIC_PRESSES)
                .unwrap_or(0);
            store_press.set(STORE_SCOPE, KEY_BASIC_PRESSES, cur + 1);
        })
        .build(cx);

    let toolbar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new(if is_zh { "滚动到底部" } else { "Jump Down" })
                .key("bt-basic-jump")
                .size(ComponentSize::Small)
                .icon(&icons::CARET_BOTTOM)
                .on_press_any(|tx: &mut Tx| {
                    tx.scroll_to_glide(
                        BASIC_SCROLLER_KEY,
                        0.0,
                        520.0,
                        ScrollGlide::new().pre_jump(false),
                    );
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!("{}: {presses}", if is_zh { "触发次数" } else { "Triggers" }),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    let viewport = el()
        .key("bt-basic-viewport")
        .w_full()
        .h(260.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_light)
        .fill(theme.bg_color)
        .child(scroller)
        .child(backtop);

    col().w_full().gap(10.0).child(toolbar).child(viewport)
}

fn build_custom(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let presses = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_CUSTOM_PRESSES, || 0usize);
    let store_press = cx.store().clone();

    let handle = BacktopHandle::new(CUSTOM_BACKTOP_KEY);
    let items = (1..=30).map(|i| {
        scroll_demo_row(
            format!("bt-custom-row-{i}"),
            i,
            if is_zh {
                "自定义 40×40 UP 按钮将在滚动超过 160px 后出现。"
            } else {
                "Scroll past 160px to reveal the custom 40×40 UP Backtop slot."
            },
            cx,
        )
    });

    let scroller = col()
        .key(CUSTOM_SCROLLER_KEY)
        .w_full()
        .h(260.0)
        .padding(12.0)
        .gap(6.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(items);
    let scroller = handle.attach_observer(scroller, cx);

    let custom_slot = Slot::render(|ui| {
        let t = ui.theme();
        el().key("bt-custom-slot-box")
            .size(BACKTOP_SIZE, BACKTOP_SIZE)
            .radius(t.border_radius_base)
            .fill(t.bg_color_overlay)
            .center()
            .child(
                text("UP")
                    .font(t.font_base())
                    .color(t.primary.base),
            )
    })
    .with_search_text("UP");

    let backtop = Backtop::new()
        .key(CUSTOM_BACKTOP_KEY)
        .target_scroll_key(CUSTOM_SCROLLER_KEY)
        .visibility_height(160.0)
        .right(32.0)
        .bottom(32.0)
        .child(Some(custom_slot))
        .on_press_any(move |_| {
            let cur = store_press
                .get::<usize>(STORE_SCOPE, KEY_CUSTOM_PRESSES)
                .unwrap_or(0);
            store_press.set(STORE_SCOPE, KEY_CUSTOM_PRESSES, cur + 1);
        })
        .build(cx);

    let toolbar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new(if is_zh { "滚动到 480px" } else { "Scroll to 480px" })
                .key("bt-custom-jump")
                .size(ComponentSize::Small)
                .icon(&icons::CARET_BOTTOM)
                .on_press_any(|tx: &mut Tx| {
                    tx.scroll_to_glide(
                        CUSTOM_SCROLLER_KEY,
                        0.0,
                        480.0,
                        ScrollGlide::new().pre_jump(false),
                    );
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!("{}: {presses}", if is_zh { "触发次数" } else { "Triggers" }),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    let viewport = el()
        .key("bt-custom-viewport")
        .w_full()
        .h(260.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_light)
        .fill(theme.bg_color)
        .child(scroller)
        .child(backtop);

    col().w_full().gap(10.0).child(toolbar).child(viewport)
}

fn build_target_element(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let state = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_TARGET_STATE, TargetDemoState::default);
    let store_scroll = cx.store().clone();
    let store_press = cx.store().clone();

    let handle = BacktopHandle::new(TARGET_BACKTOP_KEY);
    let items = (1..=30).map(|i| {
        scroll_demo_row(
            format!("bt-target-row-{i}"),
            i,
            if is_zh {
                "滚动此容器以查看右下角按钮。"
            } else {
                "Scroll the container to see the button."
            },
            cx,
        )
    });

    let scroller = col()
        .key(TARGET_SCROLLER_KEY)
        .w_full()
        .h(200.0)
        .px(16.0)
        .py(8.0)
        .gap(6.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .children(items)
        .chain_scroll_offset_handler(move |_: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
            let cur = store_scroll
                .get::<TargetDemoState>(STORE_SCOPE, KEY_TARGET_STATE)
                .unwrap_or_default();
            let rounded = pos.offset[1].round();
            if (rounded - cur.scroll_top.round()).abs() >= 1.0 {
                store_scroll.set(
                    STORE_SCOPE,
                    KEY_TARGET_STATE,
                    TargetDemoState {
                        scroll_top: rounded,
                        presses: cur.presses,
                    },
                );
            } else {
                tx.live_only();
            }
        });
    let scroller = handle.attach_observer(scroller, cx);

    let backtop = Backtop::new()
        .key(TARGET_BACKTOP_KEY)
        .target_scroll_key(TARGET_SCROLLER_KEY)
        .visibility_height(DEFAULT_BACKTOP_VISIBILITY_HEIGHT)
        .right(20.0)
        .bottom(20.0)
        .on_press_any(move |_| {
            let cur = store_press
                .get::<TargetDemoState>(STORE_SCOPE, KEY_TARGET_STATE)
                .unwrap_or_default();
            store_press.set(
                STORE_SCOPE,
                KEY_TARGET_STATE,
                TargetDemoState {
                    scroll_top: cur.scroll_top,
                    presses: cur.presses + 1,
                },
            );
        })
        .build(cx);

    let toolbar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new(if is_zh { "滚动到 600px" } else { "Scroll to 600px" })
                .key("bt-target-jump")
                .size(ComponentSize::Small)
                .icon(&icons::CARET_BOTTOM)
                .on_press_any(|tx: &mut Tx| {
                    tx.scroll_to_glide(
                        TARGET_SCROLLER_KEY,
                        0.0,
                        600.0,
                        ScrollGlide::new().pre_jump(false),
                    );
                })
                .build(cx),
        )
        .child(
            Button::new(if is_zh { "重置顶部" } else { "Reset Top" })
                .key("bt-target-reset")
                .size(ComponentSize::Small)
                .icon(&icons::REFRESH_LEFT)
                .on_press_any(|tx: &mut Tx| {
                    tx.scroll_to_glide(
                        TARGET_SCROLLER_KEY,
                        0.0,
                        0.0,
                        ScrollGlide::new().pre_jump(false),
                    );
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!("scrollTop: {}px", state.scroll_top.round() as i32),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_light),
            cx,
        ))
        .child(pill_badge(
            &format!("{}: {}", if is_zh { "回顶次数" } else { "Clicks" }, state.presses),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    let viewport = el()
        .key("bt-target-viewport")
        .w_full()
        .h(200.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color)
        .fill(theme.bg_color)
        .child(scroller)
        .child(backtop);

    col().w_full().gap(10.0).child(toolbar).child(viewport)
}

const BACKTOP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "key", desc: "Stable element & WidgetStore key shared with BacktopHandle", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "target_scroll_key", desc: "Target Rune scroll viewport key to glide to top", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "visibility_height", desc: "Scroll offset threshold before button becomes visible", ty: "f32", default: "200.0" },
    ApiRow { name: "right", desc: "Pinned distance from right edge in logical points", ty: "f32", default: "40.0" },
    ApiRow { name: "bottom", desc: "Pinned distance from bottom edge in logical points", ty: "f32", default: "40.0" },
    ApiRow { name: "visible", desc: "Optional controlled visibility override", ty: "bool", default: "None" },
    ApiRow { name: "child", desc: "Optional custom slot replacing default CaretTop icon", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "aria_label", desc: "Accessible button label (localized from cx.locale() when None)", ty: "impl Into<String>", default: "Back to top" },
    ApiRow { name: "on_press / on_press_any", desc: "Callbacks fired when Backtop is pressed", ty: "Fn(...) / TxHandler", default: "-" },
    ApiRow { name: "part", desc: "Customize BacktopPart::{Root, Icon} via PartModifiers", ty: "Fn(El, &ElTheme) -> El", default: "-" },
];

const BACKTOP_HANDLE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "BacktopHandle::new", desc: "Create a handle bound to a Backtop key", ty: "impl Into<String>", default: "-" },
    ApiRow { name: "visibility_height", desc: "Optional threshold override before first Backtop build", ty: "f32", default: "200.0" },
    ApiRow { name: "attach_observer", desc: "Chain scroll-offset observer onto target scroll viewport El", ty: "(El, &UiCtx) -> El", default: "-" },
    ApiRow { name: "sync_scroll_top", desc: "Imperatively sync visibility from raw scroll_top", ty: "(f32, &UiCtx) -> bool", default: "-" },
    ApiRow { name: "scroll_to_top", desc: "Smoothly glide target_scroll_key to y = 0.0", ty: "(impl Into<String>, &mut Tx)", default: "-" },
];
