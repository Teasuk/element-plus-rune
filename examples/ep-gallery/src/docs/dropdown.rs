//! Interactive Element Plus `2.14.10` `Dropdown` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/dropdown/{basic-usage,triggering-element,how-to-trigger,menu-hiding-behavior,command-event,dropdown-methods,sizes,placements,virtual-trigger}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::{Card, CardShadow};
use element_plus_rune::icons;
use element_plus_rune::navigation::{
    Dropdown, DropdownItem, DropdownMenu, DropdownPart, DropdownTrigger,
};
use element_plus_rune::prelude::*;
use rune::{El, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_LOG_KEY: &str = "ep-doc-dropdown/log";
const METHODS_STATE_KEY: &str = "ep-doc-dropdown/methods";

#[derive(Clone, Debug, Default)]
struct DropdownDemoLog {
    last_command: Option<String>,
    main_clicks: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct DropdownMethodsState {
    d1_open: bool,
    d2_open: bool,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<DropdownDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "将动作或菜单折叠到下拉菜单中，完整对齐 Element Plus 2.14.10 的悬停/点击/右键触发、分割按钮、指令事件、尺寸、位置与虚拟触发。"
    } else {
        "Toggleable menu for displaying lists of links and actions, matching Element Plus 2.14.10 hover/click/contextmenu triggers, split buttons, command events, sizes, placements, and virtual triggering."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "主按钮点击" } else { "Split clicks" },
                log.main_clicks
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近指令" } else { "Last command" },
                log.last_command.as_deref().unwrap_or(if is_zh { "暂无" } else { "None" })
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-dropdown")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "dd-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Hover on the dropdown link to unfold the menu, with disabled and divided items.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-triggering-element",
            if is_zh { "触发对象 (triggering-element)" } else { "Triggering element" },
            "Use a primary button trigger or split-button group where the main button fires its own click action.",
            build_triggering_element(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-how-to-trigger",
            if is_zh { "触发方式 (how-to-trigger)" } else { "How to trigger" },
            "Open the dropdown on hover, click, or secondary click (contextmenu) with official Element Plus icons.",
            build_how_to_trigger(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-menu-hiding-behavior",
            if is_zh { "菜单隐藏方式 (menu-hiding-behavior)" } else { "Menu hiding behavior" },
            "Set `hide_on_click(false)` to keep the menu open after selecting items.",
            build_menu_hiding_behavior(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-command-event",
            if is_zh { "指令事件 (command-event)" } else { "Command event" },
            "Clicking each dropdown item dispatches its `command` payload to `on_command`.",
            build_command_event(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-dropdown-methods",
            if is_zh { "下拉菜单方法 (dropdown-methods)" } else { "Dropdown methods" },
            "Controlled open/close synchronization: opening Dropdown List2 closes Dropdown List1, and clicking Show opens List1.",
            build_dropdown_methods(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-sizes",
            if is_zh { "不同尺寸 (sizes)" } else { "Sizes" },
            "Official Element Plus split-button and menu heights: Large (40px), Default (32px), and Small (24px).",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-placements",
            if is_zh { "弹出位置 (placements)" } else { "Placements" },
            "Supports top-start, top, top-end, bottom-start, bottom, and bottom-end anchored placements.",
            build_placements(cx),
            cx,
        ))
        .child(demo_card(
            "dd-demo-virtual-trigger",
            if is_zh { "虚拟触发 (virtual-trigger)" } else { "Virtual triggering" },
            "Right click inside the card area to open a contextmenu dropdown anchored at the pointer coordinate.",
            build_virtual_trigger(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Dropdown 属性" } else { "Dropdown Attributes" },
            DROPDOWN_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "triggering-element" => build_triggering_element(cx),
        "how-to-trigger" => build_how_to_trigger(cx),
        "menu-hiding-behavior" => build_menu_hiding_behavior(cx),
        "command-event" => build_command_event(cx),
        "dropdown-methods" => build_dropdown_methods(cx),
        "sizes" => build_sizes(cx),
        "placements" => build_placements(cx),
        "virtual-trigger" => build_virtual_trigger(cx),
        _ => return None,
    })
}

fn record_command(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |cmd: &str, _| {
        store.update(&scope, DEMO_LOG_KEY, DropdownDemoLog::default, |log| {
            log.last_command = Some(cmd.to_owned());
        });
    }
}

fn standard_menu() -> DropdownMenu {
    DropdownMenu::new()
        .item(DropdownItem::new("Action 1"))
        .item(DropdownItem::new("Action 2"))
        .item(DropdownItem::new("Action 3"))
        .item(DropdownItem::new("Action 4").disabled(true))
        .item(DropdownItem::new("Action 5").divided(true))
}

fn icon_menu() -> DropdownMenu {
    DropdownMenu::new()
        .item(DropdownItem::new("Action 1").icon(&icons::PLUS))
        .item(DropdownItem::new("Action 2").icon(&icons::CIRCLE_PLUS_FILLED))
        .item(DropdownItem::new("Action 3").icon(&icons::CIRCLE_PLUS))
        .item(DropdownItem::new("Action 4").icon(&icons::CHECK))
        .item(DropdownItem::new("Action 5").icon(&icons::CIRCLE_CHECK))
}

fn build_basic_usage(cx: &UiCtx) -> El {
    Dropdown::new("dd-basic")
        .trigger_label("Dropdown List")
        .menu(standard_menu())
        .on_command_any(record_command(cx))
        .build(cx)
}

fn build_triggering_element(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Dropdown::new("dd-trig-btn")
                .trigger_button(
                    Button::new("Dropdown List")
                        .primary()
                        .icon(&icons::ARROW_DOWN)
                        .icon_right(true),
                )
                .menu(
                    DropdownMenu::new()
                        .item(DropdownItem::new("Action 1"))
                        .item(DropdownItem::new("Action 2"))
                        .item(DropdownItem::new("Action 3"))
                        .item(DropdownItem::new("Action 4"))
                        .item(DropdownItem::new("Action 5")),
                )
                .on_command_any(record_command(cx))
                .build(cx),
        )
        .child(
            Dropdown::new("dd-trig-split")
                .split_button(true)
                .button_type(ButtonType::Primary)
                .trigger_label("Dropdown List")
                .menu(
                    DropdownMenu::new()
                        .item(DropdownItem::new("Action 1"))
                        .item(DropdownItem::new("Action 2"))
                        .item(DropdownItem::new("Action 3"))
                        .item(DropdownItem::new("Action 4").divided(true))
                        .item(DropdownItem::new("Action 5")),
                )
                .on_click_any(move |_| {
                    store.update(&scope, DEMO_LOG_KEY, DropdownDemoLog::default, |log| {
                        log.main_clicks += 1;
                    });
                })
                .on_command_any(record_command(cx))
                .build(cx),
        )
}

fn build_how_to_trigger(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let cell = |title: &'static str, dd: El| {
        col()
            .min_w(160.0)
            .grow(1.0)
            .gap(12.0)
            .child(text(title).font(theme.font_sm()).color(theme.text_color_secondary))
            .child(dd)
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(24.0)
        .child(cell(
            "hover to trigger",
            Dropdown::new("dd-how-hover")
                .trigger(DropdownTrigger::Hover)
                .trigger_label("Dropdown List")
                .menu(icon_menu())
                .on_command_any(record_command(cx))
                .build(cx),
        ))
        .child(cell(
            "click to trigger",
            Dropdown::new("dd-how-click")
                .trigger(DropdownTrigger::Click)
                .trigger_label("Dropdown List")
                .menu(icon_menu())
                .on_command_any(record_command(cx))
                .build(cx),
        ))
        .child(cell(
            "right click to trigger",
            Dropdown::new("dd-how-ctx")
                .trigger(DropdownTrigger::ContextMenu)
                .trigger_label("Dropdown List")
                .menu(icon_menu())
                .on_command_any(record_command(cx))
                .build(cx),
        ))
}

fn build_menu_hiding_behavior(cx: &UiCtx) -> El {
    Dropdown::new("dd-hide-false")
        .trigger(DropdownTrigger::Click)
        .hide_on_click(false)
        .trigger_label("Dropdown List")
        .menu(
            DropdownMenu::new()
                .item(DropdownItem::new("Action 1"))
                .item(DropdownItem::new("Action 2"))
                .item(DropdownItem::new("Action 3"))
                .item(DropdownItem::new("Action 4").disabled(true))
                .item(DropdownItem::new("Action 5").divided(true))
                .item(DropdownItem::new("Action 6").divided(true)),
        )
        .on_command_any(record_command(cx))
        .build(cx)
}

fn build_command_event(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let log = cx
        .store()
        .get::<DropdownDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();

    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Dropdown::new("dd-command")
                .trigger(DropdownTrigger::Click)
                .trigger_label("Dropdown List")
                .menu(
                    DropdownMenu::new()
                        .item(DropdownItem::with_command("a", "Action 1"))
                        .item(DropdownItem::with_command("b", "Action 2"))
                        .item(DropdownItem::with_command("c", "Action 3"))
                        .item(DropdownItem::with_command("d", "Action 4").disabled(true))
                        .item(DropdownItem::with_command("e", "Action 5").divided(true)),
                )
                .on_command_any(record_command(cx))
                .build(cx),
        )
        .child(
            text(match log.last_command.as_deref() {
                Some(cmd) => format!("click on item {cmd}"),
                None => "Select an item to dispatch a command".to_owned(),
            })
            .font(theme.font_sm())
            .color(theme.text_color_regular),
        )
}

fn build_dropdown_methods(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = cx
        .store()
        .get::<DropdownMethodsState>(cx.scope(), METHODS_STATE_KEY)
        .unwrap_or_default();

    let s_show = cx.store().clone();
    let sc_show = cx.scope().to_owned();
    let s_d1 = cx.store().clone();
    let sc_d1 = cx.scope().to_owned();
    let s_d2 = cx.store().clone();
    let sc_d2 = cx.scope().to_owned();

    let link_font = TextStyle::new(theme.font_size_base, 400.0).lh(22.0);
    col()
        .w_full()
        .gap(0.0)
        .child(
            text("open(close) the Dropdown list2 will close(open) the Dropdown List1.")
                .font(theme.font_base())
                .color(theme.text_color_regular),
        )
        .child(
            el().padding(15.0).w_fit().child(
                Button::new("show")
                    .key("dd-methods-show-btn")
                    .on_press_any(move |_| {
                        s_show.update(
                            &sc_show,
                            METHODS_STATE_KEY,
                            DropdownMethodsState::default,
                            |m| {
                                m.d1_open = true;
                            },
                        );
                    })
                    .build(cx)
                    .w_fit(),
            ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(30.0)
                .center_y()
                .child(
                    Dropdown::new("dd-methods-1")
                        .trigger(DropdownTrigger::ContextMenu)
                        .open(st.d1_open)
                        .trigger_el(
                            text("Dropdown List1")
                                .font(link_font)
                                .color(theme.text_color_regular),
                        )
                        .menu(standard_menu())
                        .on_open_change_any(move |open, _| {
                            s_d1.update(
                                &sc_d1,
                                METHODS_STATE_KEY,
                                DropdownMethodsState::default,
                                |m| {
                                    m.d1_open = open;
                                },
                            );
                        })
                        .on_command_any(record_command(cx))
                        .build(cx),
                )
                .child(
                    Dropdown::new("dd-methods-2")
                        .trigger(DropdownTrigger::ContextMenu)
                        .open(st.d2_open)
                        .trigger_el(
                            text("Dropdown List2")
                                .font(link_font)
                                .color(theme.text_color_regular),
                        )
                        .menu(standard_menu())
                        .on_open_change_any(move |open, _| {
                            s_d2.update(
                                &sc_d2,
                                METHODS_STATE_KEY,
                                DropdownMethodsState::default,
                                |m| {
                                    m.d2_open = open;
                                    m.d1_open = !open;
                                },
                            );
                        })
                        .on_command_any(record_command(cx))
                        .build(cx),
                ),
        )
}

fn build_sizes(cx: &UiCtx) -> El {
    let menu = || {
        DropdownMenu::new()
            .item(DropdownItem::new("Action 1"))
            .item(DropdownItem::new("Action 2"))
            .item(DropdownItem::new("Action 3"))
            .item(DropdownItem::new("Action 4"))
    };

    row()
        .flex_wrap()
        .gap(15.0)
        .items_start()
        .child(
            Dropdown::new("dd-size-lg")
                .size(ComponentSize::Large)
                .split_button(true)
                .button_type(ButtonType::Primary)
                .trigger_label("Large")
                .menu(menu())
                .on_command_any(record_command(cx))
                .build(cx),
        )
        .child(
            Dropdown::new("dd-size-md")
                .size(ComponentSize::Default)
                .split_button(true)
                .button_type(ButtonType::Primary)
                .trigger_label("Default")
                .menu(menu())
                .on_command_any(record_command(cx))
                .build(cx),
        )
        .child(
            Dropdown::new("dd-size-sm")
                .size(ComponentSize::Small)
                .split_button(true)
                .button_type(ButtonType::Primary)
                .trigger_label("Small")
                .menu(menu())
                .on_command_any(record_command(cx))
                .build(cx),
        )
}

fn build_placements(cx: &UiCtx) -> El {
    let placements = [
        (Placement::TopStart, "topStart"),
        (Placement::Top, "top"),
        (Placement::TopEnd, "topEnd"),
        (Placement::BottomStart, "bottomStart"),
        (Placement::Bottom, "bottom"),
        (Placement::BottomEnd, "bottomEnd"),
    ];

    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .children(placements.into_iter().map(|(placement, label)| {
            Dropdown::new(format!("dd-place-{label}"))
                .placement(placement)
                .trigger_button(Button::new(label))
                .menu(
                    DropdownMenu::new()
                        .item(DropdownItem::new("The Action 1st"))
                        .item(DropdownItem::new("The Action 2nd"))
                        .item(DropdownItem::new("The Action 3rd")),
                )
                .on_command_any(record_command(cx))
                .build(cx)
        }))
}

fn build_virtual_trigger(cx: &UiCtx) -> El {
    let theme = cx.theme();
    Dropdown::new("dd-virtual")
        .trigger(DropdownTrigger::ContextMenu)
        .virtual_trigger(true)
        .show_arrow(false)
        .placement(Placement::BottomStart)
        .map_part(DropdownPart::Trigger, |e, _| e.w_full())
        .map_root(|e, _| e.w_full())
        .trigger_el(
            Card::new()
                .key("dd-virtual-card")
                .w_full()
                .h(200.0)
                .shadow(CardShadow::Always)
                .child(
                    el().w_full()
                        .grow(1.0)
                        .center()
                        .child(
                            text("Right click")
                                .font(theme.font_base())
                                .color(theme.text_color_primary),
                        ),
                )
                .build(cx),
        )
        .menu(icon_menu())
        .on_command_any(record_command(cx))
        .build(cx)
}

const DROPDOWN_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "trigger",
        desc: "How to trigger the menu.",
        ty: "DropdownTrigger",
        default: "Hover",
    },
    ApiRow {
        name: "placement",
        desc: "Placement of the pop menu.",
        ty: "Placement",
        default: "Bottom",
    },
    ApiRow {
        name: "split_button",
        desc: "Whether a button group with a caret trigger is displayed.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "button_type",
        desc: "Button type used when split_button is true.",
        ty: "ButtonType",
        default: "Default",
    },
    ApiRow {
        name: "size",
        desc: "Menu and split-button size.",
        ty: "ComponentSize",
        default: "Default",
    },
    ApiRow {
        name: "hide_on_click",
        desc: "Whether to hide the menu after clicking a menu item.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "show_arrow",
        desc: "Whether the popper displays an S-curve pointer arrow.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "disabled",
        desc: "Whether the dropdown is disabled.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "open",
        desc: "Optional controlled visibility state.",
        ty: "Option<bool>",
        default: "None",
    },
    ApiRow {
        name: "max_height",
        desc: "Max height of the menu before vertical scrolling.",
        ty: "Option<f32>",
        default: "None",
    },
    ApiRow {
        name: "virtual_trigger",
        desc: "Anchors ContextMenu popups at the pointer press coordinate.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "on_command",
        desc: "Dispatched when an enabled DropdownItem is activated.",
        ty: "Fn(&mut S, &str)",
        default: "-",
    },
];
