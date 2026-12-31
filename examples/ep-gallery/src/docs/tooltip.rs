//! Interactive Element Plus `2.14.10` `Tooltip` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/tooltip/{basic,theme,rich-content,html-content,advanced-usage,controlled,animations,append-to,singleton,virtual-trigger}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::tooltip::Tooltip;
use element_plus_rune::prelude::*;
use rune::{El, TextStyle, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const TOOLTIP_DOC_SCOPE: &str = "ep-doc-tooltip";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SingletonTooltipState {
    active_index: Option<usize>,
    open: bool,
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "常用于展示鼠标 hover 时的提示信息，完整对齐 Element Plus 2.14.10 的 12 方向定位、Dark/Light 主题、受控与非受控模式、交互触发方式及可进入气泡。"
    } else {
        "Display prompt information for mouse hover, focus, click, or context menu matching Element Plus 2.14.10 placements, Dark/Light effects, controlled state, and enterable poppers."
    };

    col()
        .key("ep-doc-tooltip")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "tooltip-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "All 12 official Element Plus placements around a responsive trigger grid.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-theme",
            if is_zh { "主题 (theme)" } else { "Theme" },
            "Default `dark` effect, `light` effect, and customized background/text/padding colors.",
            build_theme(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-rich-content",
            if is_zh { "更多内容的文字提示 (rich-content)" } else { "More Content" },
            "Multi-line tooltip rendered through a custom `Slot::render` closure.",
            build_rich_content(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-html-content",
            if is_zh { "富文本内容 (html-content)" } else { "Rich / Formatted Content" },
            "Inline styled content rendered safely with native GPU text spans (no unsafe HTML parsing).",
            build_html_content(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-advanced-usage",
            if is_zh { "高级扩展 (advanced-usage)" } else { "Advanced usage" },
            "Click the button to toggle `disabled` on its own tooltip (`cx.store()`-backed).",
            build_advanced_usage(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-controlled",
            if is_zh { "受控模式 (controlled)" } else { "Controlled" },
            "Tooltip visibility driven externally via `open(bool)` and `on_open_change`.",
            build_controlled(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-animations",
            if is_zh { "自定义动画 (animations)" } else { "Animations" },
            "Toggle directional tooltip motion (`motion(true)` vs instant `motion(false)`).",
            build_animations(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-append-to",
            if is_zh { "点击触发与顶层挂载 (append-to)" } else { "Click trigger & overlay layer" },
            "Click-triggered tooltip mounted into the top overlay tier with Escape and outside-click dismissal.",
            build_append_to(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-singleton",
            if is_zh { "单例模式 (singleton)" } else { "Singleton" },
            "Three buttons sharing a single logical tooltip state in `WidgetStore`.",
            build_singleton(cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-virtual-trigger",
            if is_zh { "虚拟触发 (virtual-trigger)" } else { "Virtual triggering" },
            "External toggle button controlling a light-effect bottom tooltip.",
            build_virtual_trigger(s, cx),
            cx,
        ))
        .child(demo_card(
            "tooltip-demo-triggers",
            if is_zh { "触发方式与箭头配置" } else { "Trigger modes & arrow" },
            "Interactive hover, click, focus, context-menu, `enterable(false)`, and `show_arrow(false)` examples.",
            build_triggers(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Tooltip 属性" } else { "Tooltip Attributes" },
            TOOLTIP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "theme" => build_theme(cx),
        "rich-content" => build_rich_content(cx),
        "html-content" => build_html_content(cx),
        "advanced-usage" => build_advanced_usage(cx),
        "controlled" => build_controlled(cx),
        "animations" => build_animations(cx),
        "append-to" => build_append_to(cx),
        "singleton" => build_singleton(cx),
        "virtual-trigger" => build_virtual_trigger(s, cx),
        _ => return None,
    })
}

fn placement_btn(
    key: &str,
    label: &str,
    placement: Placement,
    content: Slot,
    cx: &UiCtx,
) -> El {
    Tooltip::new(
        content,
        Button::new(label)
            .key(format!("{key}-btn"))
            .map_root(|el, _| el.min_w(110.0))
            .build(cx),
    )
    .key(key)
    .effect(Effect::Dark)
    .placement(placement)
    .build(cx)
}

fn multiline_slot(line1: &'static str, line2: &'static str) -> Slot {
    Slot::render(move |c| {
        let theme = c.theme();
        let font = TextStyle::new(theme.font_size_extra_small, 400.0).lh(20.0);
        col()
            .gap(0.0)
            .child(text(line1).font(font).color(theme.bg_color))
            .child(text(line2).font(font).color(theme.bg_color))
    })
    .with_search_text(format!("{line1} {line2}"))
}

fn build_basic(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(10.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(10.0)
                .child(placement_btn(
                    "tt-top-start",
                    "top-start",
                    Placement::TopStart,
                    "Top Left prompts info".into(),
                    cx,
                ))
                .child(placement_btn(
                    "tt-top",
                    "top",
                    Placement::Top,
                    "Top Center prompts info".into(),
                    cx,
                ))
                .child(placement_btn(
                    "tt-top-end",
                    "top-end",
                    Placement::TopEnd,
                    "Top Right prompts info".into(),
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(10.0)
                .child(placement_btn(
                    "tt-left-start",
                    "left-start",
                    Placement::LeftStart,
                    multiline_slot("Left Top", "prompts info"),
                    cx,
                ))
                .child(placement_btn(
                    "tt-right-start",
                    "right-start",
                    Placement::RightStart,
                    multiline_slot("Right Top", "prompts info"),
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(10.0)
                .child(placement_btn(
                    "tt-left",
                    "left",
                    Placement::Left,
                    multiline_slot("Left Center", "prompts info"),
                    cx,
                ))
                .child(placement_btn(
                    "tt-right",
                    "right",
                    Placement::Right,
                    multiline_slot("Right Center", "prompts info"),
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(10.0)
                .child(placement_btn(
                    "tt-left-end",
                    "left-end",
                    Placement::LeftEnd,
                    multiline_slot("Left Bottom", "prompts info"),
                    cx,
                ))
                .child(placement_btn(
                    "tt-right-end",
                    "right-end",
                    Placement::RightEnd,
                    multiline_slot("Right Bottom", "prompts info"),
                    cx,
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(10.0)
                .child(placement_btn(
                    "tt-bottom-start",
                    "bottom-start",
                    Placement::BottomStart,
                    "Bottom Left prompts info".into(),
                    cx,
                ))
                .child(placement_btn(
                    "tt-bottom",
                    "bottom",
                    Placement::Bottom,
                    "Bottom Center prompts info".into(),
                    cx,
                ))
                .child(placement_btn(
                    "tt-bottom-end",
                    "bottom-end",
                    Placement::BottomEnd,
                    "Bottom Right prompts info".into(),
                    cx,
                )),
        )
}

fn build_theme(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .child(
            Tooltip::new(
                "Top center",
                Button::new("Dark").key("tt-theme-dark-btn").build(cx),
            )
            .key("tt-theme-dark")
            .effect(Effect::Dark)
            .placement(Placement::Top)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Bottom center",
                Button::new("Light").key("tt-theme-light-btn").build(cx),
            )
            .key("tt-theme-light")
            .effect(Effect::Light)
            .placement(Placement::Bottom)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Bottom center",
                Button::new("Customized theme")
                    .key("tt-theme-custom-btn")
                    .build(cx),
            )
            .key("tt-theme-custom")
            .placement(Placement::Bottom)
            .bg(hex(0xB2E68D))
            .text_color(hex(0x303133))
            .border(1.0, hex(0x95D475))
            .padding_xy(6.0, 12.0)
            .build(cx),
        )
}

fn build_rich_content(cx: &UiCtx) -> El {
    Tooltip::new(
        multiline_slot("multiple lines", "second line"),
        Button::new("Top center").key("tt-rich-btn").build(cx),
    )
    .key("tt-rich")
    .placement(Placement::Top)
    .build(cx)
}

fn build_html_content(cx: &UiCtx) -> El {
    let rich = Slot::render(|c| {
        let theme = c.theme();
        let regular = TextStyle::new(theme.font_size_extra_small, 400.0).lh(20.0);
        let bold = TextStyle::new(theme.font_size_extra_small, 700.0).lh(20.0);
        row()
            .gap(0.0)
            .child(text("The content can be ").font(regular).color(theme.bg_color))
            .child(text("HTML").font(bold).color(theme.bg_color))
    })
    .with_search_text("The content can be HTML");

    Tooltip::new(
        rich,
        Button::new("hover me").key("tt-html-btn").build(cx),
    )
    .key("tt-html")
    .build(cx)
}

fn build_advanced_usage(cx: &UiCtx) -> El {
    let disabled = cx
        .store()
        .get_or_insert_with(TOOLTIP_DOC_SCOPE, "adv-disabled", || false);
    let store = cx.store().clone();
    let label = if disabled {
        "click to active tooltip function"
    } else {
        "click to close tooltip function"
    };
    Tooltip::new(
        "click to close tooltip function",
        Button::new(label)
            .key("tt-adv-btn")
            .on_press_handler(TxHandler::any(move |_| {
                store.set(TOOLTIP_DOC_SCOPE, "adv-disabled", !disabled);
            }))
            .build(cx),
    )
    .key("tt-adv")
    .disabled(disabled)
    .effect(Effect::Light)
    .placement(Placement::Bottom)
    .build(cx)
}

fn build_controlled(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let open = cx
        .store()
        .get_or_insert_with(TOOLTIP_DOC_SCOPE, "ctrl-open", || false);
    let store_btn = cx.store().clone();
    let store_cb = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(12.0)
        .child(
            Tooltip::new(
                "Controlled Content",
                Button::new("Hover or click me")
                    .key("tt-ctrl-btn")
                    .on_press_handler(TxHandler::any(move |_| {
                        store_btn.set(TOOLTIP_DOC_SCOPE, "ctrl-open", !open);
                    }))
                    .build(cx),
            )
            .key("tt-ctrl")
            .open(open)
            .on_open_change_any(move |next, _| {
                store_cb.set(TOOLTIP_DOC_SCOPE, "ctrl-open", next);
            })
            .build(cx),
        )
        .child(pill_badge(
            if open { "open: true" } else { "open: false" },
            if open {
                theme.success.light_9
            } else {
                theme.info.light_9
            },
            if open {
                theme.success.base
            } else {
                theme.info.base
            },
            Some(if open {
                theme.success.light_5
            } else {
                theme.info.light_5
            }),
            cx,
        ))
}

fn build_animations(cx: &UiCtx) -> El {
    let animate = cx
        .store()
        .get_or_insert_with(TOOLTIP_DOC_SCOPE, "anim-enabled", || true);
    let store = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(12.0)
        .child(
            Tooltip::new(
                "I am an el-tooltip",
                Button::new("trigger me").key("tt-anim-btn").build(cx),
            )
            .key("tt-anim")
            .motion(animate)
            .build(cx),
        )
        .child(
            Button::new(if animate {
                "Disable motion"
            } else {
                "Enable motion"
            })
            .key("tt-anim-toggle")
            .plain(true)
            .on_press_handler(TxHandler::any(move |_| {
                store.set(TOOLTIP_DOC_SCOPE, "anim-enabled", !animate);
            }))
            .build(cx),
        )
}

fn build_append_to(cx: &UiCtx) -> El {
    Tooltip::new(
        "Append to overlay layer",
        Button::new("Click to open tooltip")
            .key("tt-append-btn")
            .build(cx),
    )
    .key("tt-append")
    .trigger(PopupTriggerMode::Click)
    .placement(Placement::Top)
    .build(cx)
}

fn build_singleton(cx: &UiCtx) -> El {
    let st = cx.store().get_or_insert_with(
        TOOLTIP_DOC_SCOPE,
        "singleton",
        SingletonTooltipState::default,
    );
    let mut r = row().w_full().flex_wrap().gap(10.0);
    for i in 1..=3 {
        let is_active = st.open && st.active_index == Some(i);
        let store_click = cx.store().clone();
        let store_oc = cx.store().clone();
        r = r.child(
            Tooltip::new(
                format!("Singleton content #{i}"),
                Button::new(format!("Target {i}"))
                    .key(format!("tt-single-btn-{i}"))
                    .active(is_active)
                    .on_press_handler(TxHandler::any(move |_| {
                        store_click.update(
                            TOOLTIP_DOC_SCOPE,
                            "singleton",
                            SingletonTooltipState::default,
                            |cur| {
                                if cur.open && cur.active_index == Some(i) {
                                    cur.open = false;
                                } else {
                                    cur.active_index = Some(i);
                                    cur.open = true;
                                }
                            },
                        );
                    }))
                    .build(cx),
            )
            .key(format!("tt-single-{i}"))
            .trigger(PopupTriggerMode::Click)
            .open(is_active)
            .on_open_change_any(move |next, _| {
                store_oc.update(
                    TOOLTIP_DOC_SCOPE,
                    "singleton",
                    SingletonTooltipState::default,
                    |cur| {
                        if next {
                            cur.active_index = Some(i);
                            cur.open = true;
                        } else if cur.active_index == Some(i) {
                            cur.open = false;
                        }
                    },
                );
            })
            .build(cx),
        );
    }
    r
}

fn build_virtual_trigger(s: &GalleryState, cx: &UiCtx) -> El {
    let _ = s;
    let open = cx
        .store()
        .get_or_insert_with(TOOLTIP_DOC_SCOPE, "virtual-open", || false);
    let store_btn = cx.store().clone();
    let store_oc = cx.store().clone();

    Tooltip::new(
        "Bottom center",
        Button::new(if open { "Hide tooltip" } else { "test" })
            .key("tt-virtual-btn")
            .on_press_handler(TxHandler::any(move |_| {
                store_btn.set(TOOLTIP_DOC_SCOPE, "virtual-open", !open);
            }))
            .build(cx),
    )
    .key("tt-virtual")
    .effect(Effect::Light)
    .placement(Placement::Bottom)
    .trigger(PopupTriggerMode::Click)
    .open(open)
    .on_open_change_any(move |next, _| {
        store_oc.set(TOOLTIP_DOC_SCOPE, "virtual-open", next);
    })
    .build(cx)
}

fn build_triggers(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Tooltip::new(
                "Triggered on hover (enterable)",
                Button::new("Hover").key("tt-mode-hover-btn").build(cx),
            )
            .key("tt-mode-hover")
            .trigger(PopupTriggerMode::Hover)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Triggered on click (Esc / outside dismiss)",
                Button::new("Click").key("tt-mode-click-btn").build(cx),
            )
            .key("tt-mode-click")
            .trigger(PopupTriggerMode::Click)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Triggered on focus",
                Button::new("Focus").key("tt-mode-focus-btn").build(cx),
            )
            .key("tt-mode-focus")
            .trigger(PopupTriggerMode::Focus)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Triggered on right-click",
                Button::new("ContextMenu")
                    .key("tt-mode-ctx-btn")
                    .build(cx),
            )
            .key("tt-mode-ctx")
            .trigger(PopupTriggerMode::ContextMenu)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Arrow hidden",
                Button::new("No arrow").key("tt-mode-noarrow-btn").build(cx),
            )
            .key("tt-mode-noarrow")
            .show_arrow(false)
            .build(cx),
        )
        .child(
            Tooltip::new(
                "Pointer cannot enter bubble",
                Button::new("enterable=false")
                    .key("tt-mode-noenter-btn")
                    .build(cx),
            )
            .key("tt-mode-noenter")
            .enterable(false)
            .build(cx),
        )
}

const TOOLTIP_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "content",
        desc: "Display content text or custom context-aware `Slot::render` closure.",
        ty: "impl Into<Slot>",
        default: "—",
    },
    ApiRow {
        name: "effect",
        desc: "Tooltip surface theme (`Dark` or `Light`).",
        ty: "Effect",
        default: "Effect::Dark",
    },
    ApiRow {
        name: "placement",
        desc: "Position of the tooltip relative to its trigger across 12 standard placements.",
        ty: "Placement",
        default: "Placement::Bottom",
    },
    ApiRow {
        name: "show_arrow",
        desc: "Whether the tooltip displays a tangent-continuous S-curve pointer arrow.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "offset",
        desc: "Distance in logical points between trigger edge and tooltip bubble.",
        ty: "f32",
        default: "12.0",
    },
    ApiRow {
        name: "disabled",
        desc: "Whether the tooltip is disabled and suppressed.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "enterable",
        desc: "Whether the pointer can move into the tooltip bubble across the offset gap.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "trigger",
        desc: "How the tooltip is triggered (`Hover`, `Click`, `Focus`, `ContextMenu`).",
        ty: "PopupTriggerMode",
        default: "Hover",
    },
    ApiRow {
        name: "show_after",
        desc: "Delay in seconds before hover opens the tooltip.",
        ty: "f32",
        default: "0.0",
    },
    ApiRow {
        name: "hide_after",
        desc: "Delay in seconds before hover closes the tooltip.",
        ty: "f32",
        default: "0.20",
    },
    ApiRow {
        name: "open",
        desc: "Controlled open visibility (`None` uses uncontrolled `cx.store()` state).",
        ty: "Option<bool>",
        default: "None",
    },
    ApiRow {
        name: "on_open_change",
        desc: "Callback invoked when interaction requests an open/close state change.",
        ty: "Fn(&mut S, bool, &mut Tx)",
        default: "None",
    },
];
