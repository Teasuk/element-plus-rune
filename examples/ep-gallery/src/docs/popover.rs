//! Interactive Element Plus `2.14.10` `Popover` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/popover/{basic-usage,placement,virtual-triggering,nested-information,nested-operation,directive-usage}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::popover::Popover;
use element_plus_rune::prelude::*;
use element_plus_rune::primitives::{PopupTriggerMode, Slot};
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const MANUAL_OPEN_KEY: &str = "popover-doc/manual-open";
const NESTED_OP_OPEN_KEY: &str = "popover-doc/nested-op-open";
const EFFECT_NO_ARROW_KEY: &str = "popover-doc/effect-no-arrow";

const GRID_DATA: [(&str, &str, &str); 4] = [
    ("2016-05-02", "Jack", "New York City"),
    ("2016-05-04", "Jack", "New York City"),
    ("2016-05-01", "Jack", "New York City"),
    ("2016-05-03", "Jack", "New York City"),
];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "弹出框用于展示丰富的上下文内容与操作，完整对齐 Element Plus 2.14.10 的 4 种触发方式、12 方向定位、虚拟触发、嵌套内容与嵌套操作。"
    } else {
        "Floating card popover matching Element Plus 2.14.10 trigger modes, 12-way placements, virtual triggering, nested rich content, and nested operations."
    };

    col()
        .key("ep-doc-popover")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "popover-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Hover, click, focus, contextmenu, and manually controlled popovers.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-placement",
            if is_zh { "位置 (placement)" } else { "Placement" },
            "All 12 official Element Plus popper placements arranged in a responsive compass grid.",
            build_placement(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-virtual-triggering",
            if is_zh { "虚拟触发 (virtual-triggering)" } else { "Virtual triggering" },
            "Separate reference button bound by anchor key with click-outside dismissal.",
            build_virtual_triggering(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-nested-information",
            if is_zh { "嵌套信息 (nested-information)" } else { "Nested information" },
            "Rich slot content displaying a structured table on click and a profile card on hover.",
            build_nested_information(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-nested-operation",
            if is_zh { "嵌套操作 (nested-operation)" } else { "Nested operation" },
            "Controlled confirmation popover with inline cancel and confirm actions.",
            build_nested_operation(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-directive-usage",
            if is_zh { "指令用法 (directive-usage)" } else { "Directive usage" },
            "Imperative external trigger binding equivalent to `v-popover`.",
            build_directive_usage(cx),
            cx,
        ))
        .child(demo_card(
            "popover-demo-effect",
            if is_zh { "主题与箭头 (effect)" } else { "Effect & arrow" },
            "Light/dark popover surfaces and optional S-curve pointer arrow toggle.",
            build_effect(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Popover 属性" } else { "Popover Attributes" },
            POPOVER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "placement" => build_placement(cx),
        "virtual-triggering" => build_virtual_triggering(cx),
        "nested-information" => build_nested_information(cx),
        "nested-operation" => build_nested_operation(cx),
        "directive-usage" => build_directive_usage(cx),
        "effect" => build_effect(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let manual_open = cx
        .store()
        .get::<bool>(cx.scope(), MANUAL_OPEN_KEY)
        .unwrap_or(false);
    let store_toggle = cx.store().clone();
    let scope_toggle = cx.scope().to_owned();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Popover::new()
                .key("pop-basic-hover")
                .placement(Placement::TopStart)
                .title("Title")
                .width(200.0)
                .trigger(PopupTriggerMode::Hover)
                .content("this is content, this is content, this is content")
                .reference(Button::new("Hover to activate").key("pop-basic-hover-btn").build(cx))
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-basic-click")
                .placement(Placement::Bottom)
                .title("Title")
                .width(200.0)
                .trigger(PopupTriggerMode::Click)
                .content("this is content, this is content, this is content")
                .reference(Button::new("Click to activate").key("pop-basic-click-btn").build(cx))
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-basic-focus")
                .placement(Placement::Right)
                .title("Title")
                .width(200.0)
                .trigger(PopupTriggerMode::Focus)
                .content("this is content, this is content, this is content")
                .reference(Button::new("Focus to activate").key("pop-basic-focus-btn").build(cx))
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-basic-ctx")
                .title("Title")
                .width(200.0)
                .trigger(PopupTriggerMode::ContextMenu)
                .content("this is content, this is content, this is content")
                .reference(
                    Button::new("contextmenu to activate")
                        .key("pop-basic-ctx-btn")
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-basic-manual")
                .placement(Placement::Bottom)
                .title("Title")
                .width(200.0)
                .open(manual_open)
                .trigger(PopupTriggerMode::Click)
                .content("this is content, this is content, this is content")
                .on_open_change_erased({
                    let st = cx.store().clone();
                    let sc = cx.scope().to_owned();
                    std::rc::Rc::new(move |_, next, _| {
                        st.set(&sc, MANUAL_OPEN_KEY, next);
                    })
                })
                .reference(
                    Button::new("Manual to activate")
                        .key("pop-basic-manual-btn")
                        .on_press_any(move |_| {
                            let cur = store_toggle
                                .get::<bool>(&scope_toggle, MANUAL_OPEN_KEY)
                                .unwrap_or(false);
                            store_toggle.set(&scope_toggle, MANUAL_OPEN_KEY, !cur);
                        })
                        .build(cx),
                )
                .build(cx),
        )
}

fn placement_btn(
    cx: &UiCtx,
    placement: Placement,
    label: &str,
    content: &str,
) -> El {
    let key = format!("pop-plc-{}", placement.as_str());
    Popover::new()
        .key(key.clone())
        .title("Title")
        .content(content)
        .placement(placement)
        .trigger(PopupTriggerMode::Hover)
        .reference(Button::new(label).key(format!("{key}-btn")).build(cx))
        .build(cx)
}

fn build_placement(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(8.0)
                .child(placement_btn(
                    cx,
                    Placement::TopStart,
                    "top-start",
                    "Top Left prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::Top,
                    "top",
                    "Top Center prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::TopEnd,
                    "top-end",
                    "Top Right prompts info",
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_btn(
                    cx,
                    Placement::LeftStart,
                    "left-start",
                    "Left Top prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::RightStart,
                    "right-start",
                    "Right Top prompts info",
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_btn(
                    cx,
                    Placement::Left,
                    "left",
                    "Left Center prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::Right,
                    "right",
                    "Right Center prompts info",
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .gap(8.0)
                .child(placement_btn(
                    cx,
                    Placement::LeftEnd,
                    "left-end",
                    "Left Bottom prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::RightEnd,
                    "right-end",
                    "Right Bottom prompts info",
                )),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_center()
                .gap(8.0)
                .child(placement_btn(
                    cx,
                    Placement::BottomStart,
                    "bottom-start",
                    "Bottom Left prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::Bottom,
                    "bottom",
                    "Bottom Center prompts info",
                ))
                .child(placement_btn(
                    cx,
                    Placement::BottomEnd,
                    "bottom-end",
                    "Bottom Right prompts info",
                )),
        )
}

fn build_virtual_triggering(cx: &UiCtx) -> El {
    let pop_key = "pop-virtual-trigger";
    let btn_key = "pop-virtual-trigger-btn";

    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("Click me")
                .key(btn_key)
                .on_press_handler(Popover::toggle_handler(cx, pop_key))
                .build(cx),
        )
        .child(
            Popover::new()
                .key(pop_key)
                .virtual_anchor(btn_key)
                .trigger(PopupTriggerMode::Click)
                .title("With title")
                .content("Some content")
                .build(cx),
        )
}

fn build_nested_information(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let table_slot = Slot::render(|ui| {
        let t = ui.theme();
        let header = row()
            .w_full()
            .py(8.0)
            .px(8.0)
            .gap(8.0)
            .fill(t.fill_color_light)
            .border_sides([0.0, 0.0, 1.0, 0.0], t.border_color_lighter)
            .child(
                el().w(96.0).shrink_by(0.0).child(
                    text("date")
                        .font(t.font_strong())
                        .color(t.text_color_secondary),
                ),
            )
            .child(
                el().w(68.0).shrink_by(0.0).child(
                    text("name")
                        .font(t.font_strong())
                        .color(t.text_color_secondary),
                ),
            )
            .child(
                el().grow(1.0).min_w(0.0).child(
                    text("address")
                        .font(t.font_strong())
                        .color(t.text_color_secondary),
                ),
            );
        let rows = GRID_DATA.iter().enumerate().map(|(i, &(date, name, addr))| {
            row()
                .key(format!("pop-grid-row-{i}"))
                .w_full()
                .py(8.0)
                .px(8.0)
                .gap(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], t.border_color_lighter)
                .child(
                    el().w(96.0).shrink_by(0.0).child(
                        text(date)
                            .font(t.font_tabular(t.font_size_extra_small))
                            .color(t.text_color_regular),
                    ),
                )
                .child(
                    el().w(68.0)
                        .shrink_by(0.0)
                        .child(text(name).font(t.font_sm()).color(t.text_color_regular)),
                )
                .child(
                    el().grow(1.0).min_w(0.0).child(
                        text(addr)
                            .font(t.font_sm())
                            .color(t.text_color_regular)
                            .wrap(),
                    ),
                )
        });
        col().w_full().min_w(0.0).child(header).children(rows)
    });

    let profile_slot = Slot::render(|ui| {
        let t = ui.theme();
        col()
            .w_full()
            .min_w(0.0)
            .gap(16.0)
            .child(
                row()
                    .size(60.0, 60.0)
                    .radius(30.0)
                    .center()
                    .fill(t.primary.base)
                    .child(
                        text("EP")
                            .font(t.font_xl())
                            .color(hex(0xFFFFFF)),
                    ),
            )
            .child(
                col()
                    .gap(2.0)
                    .child(
                        text("Element Plus")
                            .font(t.font_strong())
                            .color(t.text_color_primary),
                    )
                    .child(
                        text("@element-plus")
                            .font(t.font_base())
                            .color(t.info.base),
                    ),
            )
            .child(
                text("Element Plus, a Vue 3 based component library for developers, designers and product managers")
                    .w_full()
                    .min_w(0.0)
                    .font(t.font_sm())
                    .color(t.text_color_regular)
                    .wrap(),
            )
    });

    let avatar_trigger = row()
        .key("pop-nested-avatar-btn")
        .role("button")
        .size(40.0, 40.0)
        .radius(20.0)
        .center()
        .fill(theme.primary.light_9)
        .border(1.0, theme.primary.light_5)
        .cursor(rune::Cursor::Pointer)
        .child(
            text("EP")
                .font(theme.font_strong())
                .color(theme.primary.base),
        );

    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Popover::new()
                .key("pop-nested-table")
                .placement(Placement::Right)
                .width(400.0)
                .trigger(PopupTriggerMode::Click)
                .content(table_slot)
                .reference(
                    Button::new("Click to activate")
                        .key("pop-nested-table-btn")
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-nested-profile")
                .placement(Placement::Bottom)
                .width(300.0)
                .padding(20.0)
                .trigger(PopupTriggerMode::Hover)
                .fit_trigger(false)
                .content(profile_slot)
                .reference(avatar_trigger)
                .build(cx),
        )
}

fn build_nested_operation(cx: &UiCtx) -> El {
    let is_open = cx
        .store()
        .get::<bool>(cx.scope(), NESTED_OP_OPEN_KEY)
        .unwrap_or(false);
    let st_open = cx.store().clone();
    let sc_open = cx.scope().to_owned();
    let st_cancel = cx.store().clone();
    let sc_cancel = cx.scope().to_owned();
    let st_confirm = cx.store().clone();
    let sc_confirm = cx.scope().to_owned();
    let st_change = cx.store().clone();
    let sc_change = cx.scope().to_owned();

    let body = Slot::render(move |ui| {
        let t = ui.theme();
        let st_c1 = st_cancel.clone();
        let sc_c1 = sc_cancel.clone();
        let st_c2 = st_confirm.clone();
        let sc_c2 = sc_confirm.clone();
        col()
            .w_full()
            .min_w(0.0)
            .gap(12.0)
            .child(
                text("Are you sure to delete this?")
                    .w_full()
                    .min_w(0.0)
                    .font(t.font_sm())
                    .color(t.text_color_regular)
                    .wrap(),
            )
            .child(
                row()
                    .w_full()
                    .justify_end()
                    .gap(6.0)
                    .child(
                        Button::new("cancel")
                            .key("pop-op-cancel")
                            .size(ComponentSize::Small)
                            .text(true)
                            .on_press_any(move |_| {
                                st_c1.set(&sc_c1, NESTED_OP_OPEN_KEY, false);
                            })
                            .build(ui),
                    )
                    .child(
                        Button::new("confirm")
                            .key("pop-op-confirm")
                            .size(ComponentSize::Small)
                            .primary()
                            .on_press_any(move |_| {
                                st_c2.set(&sc_c2, NESTED_OP_OPEN_KEY, false);
                            })
                            .build(ui),
                    ),
            )
    });

    Popover::new()
        .key("pop-nested-op")
        .placement(Placement::Top)
        .width(180.0)
        .open(is_open)
        .trigger(PopupTriggerMode::Click)
        .content(body)
        .on_open_change_erased(std::rc::Rc::new(move |_, next, _| {
            st_change.set(&sc_change, NESTED_OP_OPEN_KEY, next);
        }))
        .reference(
            Button::new("Delete")
                .key("pop-op-delete-btn")
                .on_press_any(move |_| {
                    st_open.set(&sc_open, NESTED_OP_OPEN_KEY, true);
                })
                .build(cx),
        )
        .build(cx)
}

fn build_directive_usage(cx: &UiCtx) -> El {
    let pop_key = "pop-directive-usage";
    let btn_key = "pop-directive-usage-btn";

    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Button::new("Click me")
                .key(btn_key)
                .on_press_handler(Popover::toggle_handler(cx, pop_key))
                .build(cx),
        )
        .child(
            Popover::new()
                .key(pop_key)
                .virtual_anchor(btn_key)
                .trigger(PopupTriggerMode::Click)
                .title("With title")
                .content("Some content")
                .build(cx),
        )
}

fn build_effect(cx: &UiCtx) -> El {
    let hide_arrow = cx
        .store()
        .get::<bool>(cx.scope(), EFFECT_NO_ARROW_KEY)
        .unwrap_or(false);
    let st_arr = cx.store().clone();
    let sc_arr = cx.scope().to_owned();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Popover::new()
                .key("pop-effect-light")
                .title("Light effect")
                .content("Matches bg_color_overlay and border_color_lighter.")
                .width(220.0)
                .effect(Effect::Light)
                .show_arrow(!hide_arrow)
                .trigger(PopupTriggerMode::Click)
                .reference(Button::new("Light").key("pop-effect-light-btn").build(cx))
                .build(cx),
        )
        .child(
            Popover::new()
                .key("pop-effect-dark")
                .title("Dark effect")
                .content("Uses text_color_primary background with inverted text.")
                .width(220.0)
                .effect(Effect::Dark)
                .show_arrow(!hide_arrow)
                .trigger(PopupTriggerMode::Click)
                .reference(
                    Button::new("Dark")
                        .key("pop-effect-dark-btn")
                        .primary()
                        .plain(true)
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Button::new(if hide_arrow { "Show arrow" } else { "Hide arrow" })
                .key("pop-effect-arrow-toggle")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    let cur = st_arr
                        .get::<bool>(&sc_arr, EFFECT_NO_ARROW_KEY)
                        .unwrap_or(false);
                    st_arr.set(&sc_arr, EFFECT_NO_ARROW_KEY, !cur);
                })
                .build(cx),
        )
}

const POPOVER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "trigger", desc: "How the popover is triggered", ty: "PopupTriggerMode", default: "Hover" },
    ApiRow { name: "title", desc: "Title text shown above content", ty: "Option<String>", default: "None" },
    ApiRow { name: "content", desc: "Plain text or rich custom Slot content", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "width", desc: "Popover card width in logical px", ty: "f32", default: "150.0" },
    ApiRow { name: "placement", desc: "12-way popper placement", ty: "Placement", default: "Bottom" },
    ApiRow { name: "effect", desc: "Surface effect theme (light / dark)", ty: "Effect", default: "Light" },
    ApiRow { name: "show_arrow", desc: "Render aligned S-curve pointer arrow", ty: "bool", default: "true" },
    ApiRow { name: "offset", desc: "Gap distance from trigger edge (px)", ty: "f32", default: "12.0" },
    ApiRow { name: "show_after", desc: "Hover enter delay (seconds)", ty: "f32", default: "0.0" },
    ApiRow { name: "hide_after", desc: "Hover leave delay (seconds)", ty: "f32", default: "0.20" },
    ApiRow { name: "disabled", desc: "Whether popover interaction is disabled", ty: "bool", default: "false" },
    ApiRow { name: "open", desc: "Controlled visibility (None = uncontrolled)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "virtual_anchor", desc: "Anchor key for external virtual trigger", ty: "Option<String>", default: "None" },
    ApiRow { name: "on_open_change", desc: "Callback fired when visibility changes", ty: "Fn(&mut S, bool, &mut Tx)", default: "None" },
];
