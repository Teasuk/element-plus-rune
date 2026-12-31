//! Interactive Element Plus `2.14.10` `Badge` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/badge/{basic,max,customize,dot,offset}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::data::badge::{Badge, BadgeType};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const BADGE_DOC_SCOPE: &str = "ep-doc-badge";
const BADGE_DOC_STATE_KEY: &str = "state";
const DROPDOWN_CTRL_KEY: &str = "badge-basic-dd";
const DROPDOWN_TRIGGER_KEY: &str = "badge-basic-dd-trigger";
const DROPDOWN_POPUP_KEY: &str = "badge-basic-dd-popup";

#[derive(Clone, Debug, PartialEq)]
struct BadgeDocState {
    comments: i64,
    replies: i64,
    hidden: bool,
    show_zero: bool,
    is_dot: bool,
    offset_x: f32,
    offset_y: f32,
    last_action: String,
}

impl Default for BadgeDocState {
    fn default() -> Self {
        Self {
            comments: 12,
            replies: 3,
            hidden: false,
            show_zero: true,
            is_dot: false,
            offset_x: 10.0,
            offset_y: 5.0,
            last_action: String::from("None"),
        }
    }
}

fn read_state(cx: &UiCtx) -> BadgeDocState {
    cx.store()
        .get_or_insert_with(BADGE_DOC_SCOPE, BADGE_DOC_STATE_KEY, BadgeDocState::default)
}

fn update_state(cx: &UiCtx, f: impl Fn(&mut BadgeDocState) + 'static) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            BADGE_DOC_SCOPE,
            BADGE_DOC_STATE_KEY,
            BadgeDocState::default,
            |st| f(st),
        );
    })
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = read_state(cx);

    let subtitle = if is_zh {
        "出现在按钮、图标旁的数字或状态标记，完整对齐 Element Plus 2.14.10 的语义色、最大值封顶、自定义内容、小红点与偏移量。"
    } else {
        "A number or status mark on buttons and icons, matching Element Plus 2.14.10 semantic types, max cap, custom content slot, red dot, and offset."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "评论" } else { "Comments" },
                st.comments
            ),
            theme.danger.light_9,
            theme.danger.base,
            Some(theme.danger.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "回复" } else { "Replies" },
                st.replies
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近操作" } else { "Last action" },
                st.last_action
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    let controls_row = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new(if st.hidden {
                if is_zh { "显示徽标" } else { "Show badges" }
            } else if is_zh {
                "隐藏徽标"
            } else {
                "Hide badges"
            })
            .key("badge-ctl-hidden")
            .plain(true)
            .on_press_handler(update_state(cx, |s| {
                s.hidden = !s.hidden;
                s.last_action = format!("hidden = {}", s.hidden);
            }))
            .build(cx),
        )
        .child(
            Button::new(if st.show_zero {
                if is_zh { "隐藏 0 值" } else { "show_zero: true" }
            } else if is_zh {
                "显示 0 值"
            } else {
                "show_zero: false"
            })
            .key("badge-ctl-show-zero")
            .plain(true)
            .on_press_handler(update_state(cx, |s| {
                s.show_zero = !s.show_zero;
                s.comments = 0;
                s.last_action = format!("show_zero = {} (comments = 0)", s.show_zero);
            }))
            .build(cx),
        )
        .child(
            Button::new(if st.is_dot {
                "is_dot: true"
            } else {
                "is_dot: false"
            })
            .key("badge-ctl-dot")
            .plain(true)
            .on_press_handler(update_state(cx, |s| {
                s.is_dot = !s.is_dot;
                s.last_action = format!("is_dot = {}", s.is_dot);
            }))
            .build(cx),
        )
        .child(
            Button::new(if is_zh { "重置" } else { "Reset" })
                .key("badge-ctl-reset")
                .text(true)
                .on_press_handler(update_state(cx, |s| {
                    *s = BadgeDocState::default();
                    s.last_action = String::from("Reset");
                }))
                .build(cx),
        );

    col()
        .key("ep-doc-badge")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(controls_row)
        .child(demo_card(
            "badge-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Displays numeric badge counts across semantic types, custom background color, and an interactive dropdown menu with inline badges.",
            build_basic(&st, cx),
            cx,
        ))
        .child(demo_card(
            "badge-demo-max",
            if is_zh { "最大值 (max)" } else { "Max value" },
            "Caps numeric values at `max`, rendering `{max}+` when exceeded.",
            build_max(&st, cx),
            cx,
        ))
        .child(demo_card(
            "badge-demo-customize",
            if is_zh { "自定义内容 (customize)" } else { "Customizations" },
            "String badge values and a custom `#content` slot rendering an icon alongside the resolved value.",
            build_customize(&st, cx),
            cx,
        ))
        .child(demo_card(
            "badge-demo-dot",
            if is_zh { "小红点 (dot)" } else { "Red dot" },
            "Compact 8px status dot rendered via borderless even-parity `ConcentricRing`.",
            build_dot(&st, cx),
            cx,
        ))
        .child(demo_card(
            "badge-demo-offset",
            if is_zh { "偏移量 (offset)" } else { "Offset" },
            "Adjusts badge placement by `[x, y]` logical pixels relative to the default top-right anchor.",
            build_offset(&st, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Badge 属性" } else { "Badge Attributes" },
            BADGE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let st = read_state(cx);
    Some(match demo_id {
        "basic" => build_basic(&st, cx),
        "max" => build_max(&st, cx),
        "customize" => build_customize(&st, cx),
        "dot" => build_dot(&st, cx),
        "offset" => build_offset(&st, cx),
        _ => return None,
    })
}

fn build_basic(st: &BadgeDocState, cx: &UiCtx) -> El {
    let custom_green = hex(0x008000);

    let dropdown_trigger = build_basic_dropdown(st, cx);

    row()
        .flex_wrap()
        .gap(32.0)
        .pt(8.0)
        .center_y()
        .child(
            Badge::new()
                .key("badge-basic-comments")
                .value(st.comments)
                .hidden(st.hidden)
                .show_zero(st.show_zero)
                .is_dot(st.is_dot)
                .child(
                    Button::new("comments")
                        .key("badge-basic-comments-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.comments += 1;
                            s.last_action = format!("comments -> {}", s.comments);
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-basic-replies")
                .value(st.replies)
                .hidden(st.hidden)
                .show_zero(st.show_zero)
                .is_dot(st.is_dot)
                .child(
                    Button::new("replies")
                        .key("badge-basic-replies-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.replies += 1;
                            s.last_action = format!("replies -> {}", s.replies);
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-basic-primary")
                .value(1)
                .badge_type(BadgeType::Primary)
                .hidden(st.hidden)
                .is_dot(st.is_dot)
                .child(
                    Button::new("comments")
                        .key("badge-basic-primary-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("primary badge clicked");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-basic-warning")
                .value(2)
                .badge_type(BadgeType::Warning)
                .hidden(st.hidden)
                .is_dot(st.is_dot)
                .child(
                    Button::new("replies")
                        .key("badge-basic-warning-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("warning badge clicked");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-basic-custom")
                .value(1)
                .color(custom_green)
                .hidden(st.hidden)
                .is_dot(st.is_dot)
                .child(
                    Button::new("custom background")
                        .key("badge-basic-custom-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("custom color badge clicked");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(dropdown_trigger)
}

fn build_basic_dropdown(st: &BadgeDocState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let ctrl = PopupTriggerController::new(DROPDOWN_CTRL_KEY).mode(PopupTriggerMode::Click);
    let open = ctrl.is_open(cx, None);

    let trigger_el = row()
        .key(DROPDOWN_TRIGGER_KEY)
        .w_fit()
        .gap(4.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .role("button")
        .label("Click Me")
        .child(
            text("Click Me")
                .font(theme.font_base())
                .color(theme.text_color_regular),
        )
        .child(
            ElIcon::new(&icons::CARET_BOTTOM)
                .size(12.0)
                .color(theme.text_color_regular)
                .build(cx),
        );
    let trigger_el = ctrl.attach_trigger(cx, trigger_el, open, false);

    if open {
        let close_h = ctrl.close_handler(cx, false, None);
        PopupDismiss::new(format!("{DROPDOWN_CTRL_KEY}/scrim"), close_h.clone())
            .protect_popup(DROPDOWN_POPUP_KEY)
            .protect_trigger(DROPDOWN_TRIGGER_KEY)
            .push(cx);

        let pal = MenuRowPalette::dropdown(theme, false, false, false);
        let item_comments = MenuRow::new("badge-dd-item-comments", pal)
            .role("menuitem")
            .label("comments")
            .justify_between(true)
            .px(12.0)
            .min_height(32.0)
            .gap(16.0)
            .child(text("comments").font(theme.font_base()).color(pal.fg))
            .child(
                Badge::new()
                    .key("badge-dd-comments")
                    .value(st.comments)
                    .ring_color(theme.bg_color_overlay)
                    .hidden(st.hidden)
                    .show_zero(st.show_zero)
                    .build(cx),
            )
            .build(theme)
            .on_press({
                let close = close_h.clone();
                let store = cx.store().clone();
                TxHandler::from_erased(move |s, tx| {
                    store.update(
                        BADGE_DOC_SCOPE,
                        BADGE_DOC_STATE_KEY,
                        BadgeDocState::default,
                        |d| {
                            d.comments += 1;
                            d.last_action = format!("dropdown comments -> {}", d.comments);
                        },
                    );
                    close.call(s, tx);
                })
            });

        let item_replies = MenuRow::new("badge-dd-item-replies", pal)
            .role("menuitem")
            .label("replies")
            .justify_between(true)
            .px(12.0)
            .min_height(32.0)
            .gap(16.0)
            .child(text("replies").font(theme.font_base()).color(pal.fg))
            .child(
                Badge::new()
                    .key("badge-dd-replies")
                    .value(st.replies)
                    .ring_color(theme.bg_color_overlay)
                    .hidden(st.hidden)
                    .show_zero(st.show_zero)
                    .build(cx),
            )
            .build(theme)
            .on_press({
                let close = close_h.clone();
                let store = cx.store().clone();
                TxHandler::from_erased(move |s, tx| {
                    store.update(
                        BADGE_DOC_SCOPE,
                        BADGE_DOC_STATE_KEY,
                        BadgeDocState::default,
                        |d| {
                            d.replies += 1;
                            d.last_action = format!("dropdown replies -> {}", d.replies);
                        },
                    );
                    close.call(s, tx);
                })
            });

        let popup = PopperFrame::new(DROPDOWN_POPUP_KEY, DROPDOWN_TRIGGER_KEY)
            .placement(Placement::BottomStart)
            .arrow(true)
            .role("menu")
            .swallow_press(true)
            .min_width(148.0)
            .padding(4.0)
            .child_gap(0.0)
            .on_close(close_h)
            .child(item_comments)
            .child(item_replies)
            .build(cx);
        cx.push_popup(popup);
    }

    trigger_el
}

fn build_max(st: &BadgeDocState, cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(40.0)
        .pt(8.0)
        .center_y()
        .child(
            Badge::new()
                .key("badge-max-99")
                .value(200)
                .max(99)
                .hidden(st.hidden)
                .is_dot(st.is_dot)
                .child(
                    Button::new("comments")
                        .key("badge-max-99-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("value=200, max=99 -> 99+");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-max-10")
                .value(100)
                .max(10)
                .hidden(st.hidden)
                .is_dot(st.is_dot)
                .child(
                    Button::new("replies")
                        .key("badge-max-10-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("value=100, max=10 -> 10+");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
}

fn build_customize(st: &BadgeDocState, cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(40.0)
        .pt(8.0)
        .center_y()
        .child(
            Badge::new()
                .key("badge-cus-new")
                .value("new")
                .hidden(st.hidden)
                .child(
                    Button::new("comments")
                        .key("badge-cus-new-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("custom text: new");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-cus-hot")
                .value("hot")
                .hidden(st.hidden)
                .child(
                    Button::new("replies")
                        .key("badge-cus-hot-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("custom text: hot");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-cus-slot")
                .value("99")
                .hidden(st.hidden)
                .content_with(|val, inner_cx| {
                    let t = inner_cx.theme();
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(
                            ElIcon::new(&icons::catalog::MESSAGE)
                                .size(12.0)
                                .color(t.color_white)
                                .build(inner_cx),
                        )
                        .child(
                            text(val.to_owned())
                                .font(t.font_tabular(12.0).lh(16.0))
                                .color(t.color_white),
                        )
                })
                .child(
                    Button::new("share")
                        .key("badge-cus-slot-btn")
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("custom content slot: icon + 99");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
}

fn build_dot(st: &BadgeDocState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .flex_wrap()
        .gap(40.0)
        .pt(8.0)
        .center_y()
        .child(
            Badge::new()
                .key("badge-dot-query")
                .is_dot(true)
                .hidden(st.hidden)
                .child(
                    text("query")
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .build(cx),
        )
        .child(
            Badge::new()
                .key("badge-dot-share")
                .is_dot(true)
                .hidden(st.hidden)
                .child(
                    Button::icon_only(&icons::catalog::SHARE)
                        .key("badge-dot-share-btn")
                        .primary()
                        .on_press_handler(update_state(cx, |s| {
                            s.last_action = String::from("dot share button clicked");
                        }))
                        .build(cx),
                )
                .build(cx),
        )
}

fn build_offset(st: &BadgeDocState, cx: &UiCtx) -> El {
    col()
        .gap(14.0)
        .child(
            row().pt(8.0).flex_wrap().gap(32.0).center_y().child(
                Badge::new()
                    .key("badge-offset-demo")
                    .value(1)
                    .offset(st.offset_x, st.offset_y)
                    .hidden(st.hidden)
                    .is_dot(st.is_dot)
                    .child(
                        Button::new("offset")
                            .key("badge-offset-btn")
                            .on_press_handler(update_state(cx, |s| {
                                s.last_action =
                                    format!("offset = [{}, {}]", s.offset_x, s.offset_y);
                            }))
                            .build(cx),
                    )
                    .build(cx),
            ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("x + 5")
                        .key("badge-offset-xp")
                        .plain(true)
                        .on_press_handler(update_state(cx, |s| {
                            s.offset_x = (s.offset_x + 5.0).min(30.0);
                            s.last_action = format!("offset = [{}, {}]", s.offset_x, s.offset_y);
                        }))
                        .build(cx),
                )
                .child(
                    Button::new("x - 5")
                        .key("badge-offset-xm")
                        .plain(true)
                        .on_press_handler(update_state(cx, |s| {
                            s.offset_x = (s.offset_x - 5.0).max(-20.0);
                            s.last_action = format!("offset = [{}, {}]", s.offset_x, s.offset_y);
                        }))
                        .build(cx),
                )
                .child(
                    Button::new("y + 5")
                        .key("badge-offset-yp")
                        .plain(true)
                        .on_press_handler(update_state(cx, |s| {
                            s.offset_y = (s.offset_y + 5.0).min(20.0);
                            s.last_action = format!("offset = [{}, {}]", s.offset_x, s.offset_y);
                        }))
                        .build(cx),
                )
                .child(
                    Button::new("y - 5")
                        .key("badge-offset-ym")
                        .plain(true)
                        .on_press_handler(update_state(cx, |s| {
                            s.offset_y = (s.offset_y - 5.0).max(-15.0);
                            s.last_action = format!("offset = [{}, {}]", s.offset_x, s.offset_y);
                        }))
                        .build(cx),
                )
                .child(
                    text(format!("offset: [{}, {}]", st.offset_x, st.offset_y))
                        .font(cx.theme().font_code())
                        .color(cx.theme().text_color_secondary),
                ),
        )
}

const BADGE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Display value (number or string)", ty: "BadgeValue", default: "\"\"" },
    ApiRow { name: "max", desc: "Maximum value; shows {max}+ when numeric value exceeds max", ty: "i64", default: "99" },
    ApiRow { name: "is_dot", desc: "Display a compact 8px status dot (ConcentricRing)", ty: "bool", default: "false" },
    ApiRow { name: "hidden", desc: "Hide badge indicator while keeping child mounted", ty: "bool", default: "false" },
    ApiRow { name: "badge_type", desc: "Semantic badge color type", ty: "BadgeType", default: "Danger" },
    ApiRow { name: "show_zero", desc: "Whether to display badge when numeric value is zero", ty: "bool", default: "true" },
    ApiRow { name: "color", desc: "Custom background color overriding badge_type", ty: "Color", default: "None" },
    ApiRow { name: "ring_color", desc: "Custom 1px border / dot outer ring color", ty: "Color", default: "bg_color" },
    ApiRow { name: "offset", desc: "Offset `[x, y]` in logical px relative to default position", ty: "(f32, f32)", default: "(0.0, 0.0)" },
    ApiRow { name: "child", desc: "Wrapped element for fixed top-right badge positioning", ty: "El", default: "None" },
    ApiRow { name: "content", desc: "Static custom slot rendered inside badge pill", ty: "Slot", default: "None" },
    ApiRow { name: "content_with", desc: "Value-aware custom content renderer `(&str, &UiCtx) -> El`", ty: "Fn", default: "None" },
];
