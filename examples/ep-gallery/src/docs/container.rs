//! Interactive Element Plus `2.14.10` `Container` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/container/{layout-hm,layout-hmf,layout-am,layout-ham,layout-hamf,layout-ahm,layout-ahmf,example}.vue`.

use element_plus_rune::basic::container::{
    Aside, Container, ContainerDirection, Footer, Header, Main,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, ScrollSpec, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_MAIN_HEIGHT: f32 = 150.0;
const DEMO_ASIDE_WIDTH: f32 = 200.0;
const DEMO_ASIDE_WIDTH_MOBILE: f32 = 84.0;
const EXAMPLE_SHELL_HEIGHT: f32 = 500.0;
const EXAMPLE_ROW_COUNT: usize = 20;

const EXAMPLE_STORE_SCOPE: &str = "ep-doc-container";
const EXAMPLE_STORE_KEY: &str = "shell-state";

const TOOLBAR_ACTIONS: [&str; 3] = ["View", "Add", "Delete"];

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExampleShellState {
    open_groups: [bool; 3],
    active_item: String,
    action_idx: usize,
    menu_open: bool,
}

impl Default for ExampleShellState {
    fn default() -> Self {
        Self {
            // Mirrors `:default-openeds="['1', '3']"` in official `example.vue`.
            open_groups: [true, false, true],
            active_item: String::from("1-1"),
            action_idx: 0,
            menu_open: false,
        }
    }
}

fn read_shell_state(cx: &UiCtx) -> ExampleShellState {
    cx.store()
        .get_or_insert_with(EXAMPLE_STORE_SCOPE, EXAMPLE_STORE_KEY, ExampleShellState::default)
}

fn on_toggle_group(cx: &UiCtx, idx: usize) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            EXAMPLE_STORE_SCOPE,
            EXAMPLE_STORE_KEY,
            ExampleShellState::default,
            |st| st.open_groups[idx] = !st.open_groups[idx],
        );
    })
}

fn on_select_item(cx: &UiCtx, id: &'static str) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            EXAMPLE_STORE_SCOPE,
            EXAMPLE_STORE_KEY,
            ExampleShellState::default,
            |st| st.active_item = id.to_owned(),
        );
    })
}

fn on_toggle_toolbar_menu(cx: &UiCtx) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            EXAMPLE_STORE_SCOPE,
            EXAMPLE_STORE_KEY,
            ExampleShellState::default,
            |st| st.menu_open = !st.menu_open,
        );
    })
}

fn on_pick_toolbar_action(cx: &UiCtx, idx: usize) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            EXAMPLE_STORE_SCOPE,
            EXAMPLE_STORE_KEY,
            ExampleShellState::default,
            |st| {
                st.action_idx = idx;
                st.menu_open = false;
            },
        );
    })
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    let subtitle = if is_zh {
        "用于布局的容器组件，方便快速搭建页面的基本结构。包含 Header / Footer 时自动切换为垂直排列，否则水平排列。"
    } else {
        "Container components for scaffolding basic page structure. Automatically stacks vertically when nested with Header or Footer, and arranges horizontally otherwise."
    };

    let swatch_legend = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            "Header / Footer · primary-light-7",
            theme.primary.light_7,
            theme.text_color_primary,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            "Aside · primary-light-8",
            theme.primary.light_8,
            theme.text_color_primary,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            "Main · primary-light-9",
            theme.primary.light_9,
            theme.text_color_primary,
            Some(theme.primary.light_5),
            cx,
        ));

    let tip_box = row()
        .w_full()
        .min_w(0.0)
        .padding(14.0)
        .gap(10.0)
        .radius(theme.border_radius_base)
        .fill(theme.primary.light_9)
        .border(1.0, theme.primary.light_7)
        .selection_group(true)
        .child(
            ElIcon::new(&icons::INFO_FILLED)
                .size(16.0)
                .color(theme.primary.base)
                .build(cx),
        )
        .child(
            text(if is_zh {
                "提示：这些组件基于 Flex 布局实现。Header / Aside / Main / Footer 应作为 Container 的直接子元素放置；通过 .direction(ContainerDirection::...) 可显式覆盖自动方向。"
            } else {
                "Tip: These components use flex layout. Header, Aside, Main, and Footer are designed as direct children of Container; pass .direction(ContainerDirection::...) to override automatic direction detection."
            })
            .grow(1.0)
            .min_w(0.0)
            .font(theme.font_sm())
            .color(theme.text_color_primary)
            .wrap()
            .selectable(true)
            .selection_color(sel_tint),
        );

    col()
        .key("ep-doc-container")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(swatch_legend)
        .child(tip_box)
        .child(demo_card(
            "container-demo-hm",
            if is_zh { "上中布局 (Header + Main)" } else { "Header + Main" },
            "Vertical Container auto-detected from its typed Header child.",
            build_layout_hm(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-hmf",
            if is_zh { "上中下布局 (Header + Main + Footer)" } else { "Header + Main + Footer" },
            "Three stacked regions with 60px Header/Footer and 150px Main preview height.",
            build_layout_hmf(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-am",
            if is_zh { "左中右布局 (Aside + Main + Aside)" } else { "Aside + Main + Aside" },
            "Horizontal Container flanked by two 200px Aside panels (compact on mobile).",
            build_layout_am(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-ham",
            if is_zh { "顶栏 + 侧边栏 + 主区域" } else { "Header + Aside + Main" },
            "Outer vertical Container with a nested horizontal Aside + Main row.",
            build_layout_ham(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-hamf",
            if is_zh { "顶栏 + 侧边栏 + (主区域 + 底栏)" } else { "Header + Aside + Main + Footer" },
            "Three-level nesting placing Footer exclusively beneath Main.",
            build_layout_hamf(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-ahm",
            if is_zh { "侧边栏 + (顶栏 + 主区域)" } else { "Aside + Header + Main" },
            "Full-height left Aside next to a nested Header + Main vertical Container.",
            build_layout_ahm(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-ahmf",
            if is_zh { "侧边栏 + (顶栏 + 主区域 + 底栏)" } else { "Aside + Header + Main + Footer" },
            "Full-height left Aside alongside a complete Header + Main + Footer workspace.",
            build_layout_ahmf(cx),
            cx,
        ))
        .child(demo_card(
            "container-demo-example",
            if is_zh { "典型页面实例 (example)" } else { "Interactive App Shell Example" },
            "500px-tall composite layout with collapsible sidebar groups, header toolbar action selector, and scrollable 20-row table.",
            build_example(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Container 属性" } else { "Container Attributes" },
            CONTAINER_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Header 属性" } else { "Header Attributes" },
            HEADER_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Aside 属性" } else { "Aside Attributes" },
            ASIDE_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Main 属性" } else { "Main Attributes" },
            MAIN_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Footer 属性" } else { "Footer Attributes" },
            FOOTER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "layout-hm" => build_layout_hm(cx),
        "layout-hmf" => build_layout_hmf(cx),
        "layout-am" => build_layout_am(cx),
        "layout-ham" => build_layout_ham(cx),
        "layout-hamf" => build_layout_hamf(cx),
        "layout-ahm" => build_layout_ahm(cx),
        "layout-ahmf" => build_layout_ahmf(cx),
        "example" => build_example(cx),
        _ => return None,
    })
}

fn demo_aside_width(cx: &UiCtx) -> f32 {
    if cx.theme().screens().is_mobile() {
        DEMO_ASIDE_WIDTH_MOBILE
    } else {
        DEMO_ASIDE_WIDTH
    }
}

fn region_label(label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(label.to_owned())
        .font(theme.font_base())
        .color(theme.text_color_primary)
}

fn make_header(key: &str, cx: &UiCtx) -> Header {
    Header::new()
        .key(key)
        .bg(cx.theme().primary.light_7)
        .center(true)
        .child(region_label("Header", cx))
}

fn make_aside(key: &str, cx: &UiCtx) -> Aside {
    Aside::new()
        .key(key)
        .width(demo_aside_width(cx))
        .bg(cx.theme().primary.light_8)
        .center(true)
        .child(region_label("Aside", cx))
}

fn make_main(key: &str, cx: &UiCtx) -> Main {
    Main::new()
        .key(key)
        .height(DEMO_MAIN_HEIGHT)
        .bg(cx.theme().primary.light_9)
        .center(true)
        .child(region_label("Main", cx))
}

fn make_footer(key: &str, cx: &UiCtx) -> Footer {
    Footer::new()
        .key(key)
        .bg(cx.theme().primary.light_7)
        .center(true)
        .child(region_label("Footer", cx))
}

fn build_layout_hm(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-hm")
        .header(make_header("ep-container-hm-header", cx))
        .main(make_main("ep-container-hm-main", cx))
        .build(cx)
}

fn build_layout_hmf(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-hmf")
        .header(make_header("ep-container-hmf-header", cx))
        .main(make_main("ep-container-hmf-main", cx))
        .footer(make_footer("ep-container-hmf-footer", cx))
        .build(cx)
}

fn build_layout_am(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-am")
        .direction(ContainerDirection::Horizontal)
        .aside(make_aside("ep-container-am-aside-left", cx))
        .main(make_main("ep-container-am-main", cx))
        .aside(make_aside("ep-container-am-aside-right", cx))
        .build(cx)
}

fn build_layout_ham(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-ham")
        .header(make_header("ep-container-ham-header", cx))
        .container(
            Container::new()
                .key("ep-container-ham-inner")
                .direction(ContainerDirection::Horizontal)
                .aside(make_aside("ep-container-ham-aside", cx))
                .main(make_main("ep-container-ham-main", cx)),
        )
        .build(cx)
}

fn build_layout_hamf(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-hamf")
        .header(make_header("ep-container-hamf-header", cx))
        .container(
            Container::new()
                .key("ep-container-hamf-body")
                .direction(ContainerDirection::Horizontal)
                .aside(make_aside("ep-container-hamf-aside", cx))
                .container(
                    Container::new()
                        .key("ep-container-hamf-right")
                        .direction(ContainerDirection::Vertical)
                        .main(make_main("ep-container-hamf-main", cx))
                        .footer(make_footer("ep-container-hamf-footer", cx)),
                ),
        )
        .build(cx)
}

fn build_layout_ahm(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-ahm")
        .direction(ContainerDirection::Horizontal)
        .aside(make_aside("ep-container-ahm-aside", cx))
        .container(
            Container::new()
                .key("ep-container-ahm-right")
                .header(make_header("ep-container-ahm-header", cx))
                .main(make_main("ep-container-ahm-main", cx)),
        )
        .build(cx)
}

fn build_layout_ahmf(cx: &UiCtx) -> El {
    Container::new()
        .key("ep-container-ahmf")
        .direction(ContainerDirection::Horizontal)
        .aside(make_aside("ep-container-ahmf-aside", cx))
        .container(
            Container::new()
                .key("ep-container-ahmf-right")
                .header(make_header("ep-container-ahmf-header", cx))
                .main(make_main("ep-container-ahmf-main", cx))
                .footer(make_footer("ep-container-ahmf-footer", cx)),
        )
        .build(cx)
}

struct NavGroupSpec {
    title: &'static str,
    icon: &'static rune::Icon,
    items: &'static [(&'static str, &'static str)],
}

const NAV_GROUPS: [NavGroupSpec; 3] = [
    NavGroupSpec {
        title: "Navigator One",
        icon: &icons::BELL,
        items: &[
            ("1-1", "Option 1"),
            ("1-2", "Option 2"),
            ("1-3", "Option 3"),
            ("1-4-1", "Option 4-1"),
        ],
    },
    NavGroupSpec {
        title: "Navigator Two",
        icon: &icons::MENU,
        items: &[
            ("2-1", "Option 1"),
            ("2-2", "Option 2"),
            ("2-3", "Option 3"),
            ("2-4-1", "Option 4-1"),
        ],
    },
    NavGroupSpec {
        title: "Navigator Three",
        icon: &icons::SETTING,
        items: &[
            ("3-1", "Option 1"),
            ("3-2", "Option 2"),
            ("3-3", "Option 3"),
            ("3-4-1", "Option 4-1"),
        ],
    },
];

fn build_example_sidebar(st: &ExampleShellState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let mut nav = col().w_full().min_w(0.0).fill(theme.bg_color);

    for (gi, group) in NAV_GROUPS.iter().enumerate() {
        let open = st.open_groups[gi];
        let chevron = if open {
            &icons::ARROW_DOWN
        } else {
            &icons::ARROW_RIGHT
        };

        nav = nav.child(
            row()
                .key(format!("ep-container-ex-grp-{gi}"))
                .w_full()
                .h(44.0)
                .px(14.0)
                .gap(8.0)
                .center_y()
                .role("button")
                .label(group.title)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .hover_fill(theme.primary.light_9)
                .on_press(on_toggle_group(cx, gi))
                .child(
                    ElIcon::new(group.icon)
                        .size(15.0)
                        .color(theme.text_color_regular)
                        .build(cx),
                )
                .child(
                    text(group.title)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate()
                        .font(theme.font_sm())
                        .color(theme.text_color_primary),
                )
                .child(
                    ElIcon::new(chevron)
                        .size(12.0)
                        .color(theme.text_color_secondary)
                        .build(cx),
                ),
        );

        if open {
            for &(id, label) in group.items {
                let active = st.active_item == id;
                let item_bg = if active {
                    theme.primary.light_9
                } else {
                    theme.bg_color
                };
                let item_fg = if active {
                    theme.primary.base
                } else {
                    theme.text_color_regular
                };

                nav = nav.child(
                    row()
                        .key(format!("ep-container-ex-item-{id}"))
                        .w_full()
                        .h(38.0)
                        .px(36.0)
                        .center_y()
                        .role("button")
                        .label(format!("{} - {label}", group.title))
                        .fill(item_bg)
                        .cursor(Cursor::Pointer)
                        .focusable(true)
                        .keyboard_focus_only()
                        .hover_fill(theme.fill_color_light)
                        .on_press(on_select_item(cx, id))
                        .child(
                            text(label)
                                .min_w(0.0)
                                .truncate()
                                .font(theme.font_sm())
                                .color(item_fg),
                        ),
                );
            }
        }
    }

    nav
}

fn build_example(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = read_shell_state(cx);
    let aside_w = if theme.screens().is_mobile() {
        140.0
    } else {
        DEMO_ASIDE_WIDTH
    };
    let shell_h = if theme.screens().is_mobile() {
        420.0
    } else {
        EXAMPLE_SHELL_HEIGHT
    };
    let selected_action = TOOLBAR_ACTIONS[st.action_idx % TOOLBAR_ACTIONS.len()];

    let mut action_bar = row().flex_wrap().gap(8.0).center_y();
    action_bar = action_bar.child(
        row()
            .key("ep-container-ex-toolbar-toggle")
            .h(30.0)
            .px(10.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_base)
            .role("button")
            .label("Toolbar actions")
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .hover_fill(theme.primary.light_8)
            .on_press(on_toggle_toolbar_menu(cx))
            .child(
                ElIcon::new(&icons::SETTING)
                    .size(14.0)
                    .color(theme.text_color_primary)
                    .build(cx),
            )
            .child(
                text(format!("Tom · {selected_action}"))
                    .font(theme.font_extra_small())
                    .color(theme.text_color_primary),
            ),
    );

    if st.menu_open {
        for (idx, act) in TOOLBAR_ACTIONS.iter().enumerate() {
            let active = st.action_idx == idx;
            action_bar = action_bar.child(
                row()
                    .key(format!("ep-container-ex-action-{act}"))
                    .h(26.0)
                    .px(8.0)
                    .center()
                    .radius(theme.border_radius_base)
                    .fill(if active {
                        theme.primary.base
                    } else {
                        theme.bg_color_overlay
                    })
                    .border(
                        1.0,
                        if active {
                            theme.primary.base
                        } else {
                            theme.border_color_lighter
                        },
                    )
                    .role("button")
                    .label(*act)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .hover_fill(if active {
                        theme.primary.light_3
                    } else {
                        theme.primary.light_9
                    })
                    .on_press(on_pick_toolbar_action(cx, idx))
                    .child(
                        text(*act)
                            .font(theme.font_extra_small())
                            .color(if active {
                                theme.color_white
                            } else {
                                theme.text_color_primary
                            }),
                    ),
            );
        }
    }

    let header_bar = row()
        .w_full()
        .h_full()
        .center_y()
        .justify_between()
        .gap(8.0)
        .child(
            text(format!("Active: {}", st.active_item))
                .font(theme.font_extra_small())
                .color(theme.text_color_regular),
        )
        .child(action_bar);

    let is_mobile = theme.screens().is_mobile();
    let date_col_w = if is_mobile { 84.0 } else { 110.0 };
    let name_col_w = if is_mobile { 48.0 } else { 84.0 };
    let addr_min_w = if is_mobile { 0.0 } else { 140.0 };

    let table_header = row()
        .w_full()
        .min_w(0.0)
        .h(40.0)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(date_col_w).shrink_by(0.0).child(
                text("Date")
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(name_col_w).shrink_by(0.0).child(
                text("Name")
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(addr_min_w).child(
                text("Address")
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let table_rows = (0..EXAMPLE_ROW_COUNT).map(|i| {
        row()
            .key(format!("ep-container-ex-row-{i}"))
            .w_full()
            .min_w(0.0)
            .h(40.0)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .fill(theme.bg_color)
            .hover_fill(theme.fill_color_light)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(date_col_w).shrink_by(0.0).child(
                    text("2016-05-02")
                        .font(theme.font_tabular(theme.font_size_small))
                        .color(theme.text_color_regular),
                ),
            )
            .child(
                el().w(name_col_w).shrink_by(0.0).child(
                    text("Tom")
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                ),
            )
            .child(
                el().grow(1.0).min_w(addr_min_w).child(
                    text("No. 189, Grove St, Los Angeles")
                        .w_full()
                        .min_w(0.0)
                        .truncate()
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                ),
            )
    });

    let table_scroller = col()
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .clip_x()
        .scroll(ScrollSpec::default())
        .children(table_rows);

    let shell = Container::new()
        .key("ep-container-example")
        .direction(ContainerDirection::Horizontal)
        .height(shell_h)
        .aside(
            Aside::new()
                .key("ep-container-ex-aside")
                .width(aside_w)
                .bg(theme.primary.light_8)
                .scrollable(true)
                .child(build_example_sidebar(&st, cx)),
        )
        .container(
            Container::new()
                .key("ep-container-ex-right")
                .direction(ContainerDirection::Vertical)
                .header(
                    Header::new()
                        .key("ep-container-ex-header")
                        .bg(theme.primary.light_7)
                        .child(header_bar),
                )
                .main(
                    Main::new()
                        .key("ep-container-ex-main")
                        .padding(0.0)
                        .bg(theme.bg_color)
                        .child(table_header)
                        .child(table_scroller),
                ),
        )
        .build(cx);

    el().w_full()
        .min_w(0.0)
        .clip_x()
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .child(shell)
}

const CONTAINER_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "direction",
        desc: "Layout direction for child elements (vertical when nested with Header/Footer; else horizontal)",
        ty: "ContainerDirection",
        default: "auto",
    },
    ApiRow {
        name: "auto_vertical",
        desc: "Trigger vertical layout for pre-built El children",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "bg",
        desc: "Optional background fill color",
        ty: "Color",
        default: "None",
    },
    ApiRow {
        name: "width / height",
        desc: "Explicit pixel dimensions (disables default w_full when width is set)",
        ty: "f32",
        default: "None",
    },
    ApiRow {
        name: "header / footer",
        desc: "Typed Header or Footer region (auto-enables vertical direction)",
        ty: "Header / Footer",
        default: "—",
    },
    ApiRow {
        name: "aside / main",
        desc: "Typed Aside or Main region builder",
        ty: "Aside / Main",
        default: "—",
    },
    ApiRow {
        name: "container",
        desc: "Nested Container region builder",
        ty: "Container",
        default: "—",
    },
];

const HEADER_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "height",
        desc: "Height of the header",
        ty: "f32",
        default: "60.0",
    },
    ApiRow {
        name: "px",
        desc: "Horizontal padding inside header",
        ty: "f32",
        default: "20.0",
    },
    ApiRow {
        name: "bg",
        desc: "Background fill color",
        ty: "Color",
        default: "None",
    },
    ApiRow {
        name: "center",
        desc: "Center children on both axes",
        ty: "bool",
        default: "false",
    },
];

const ASIDE_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "width",
        desc: "Width of the side section",
        ty: "f32",
        default: "300.0",
    },
    ApiRow {
        name: "scrollable",
        desc: "Enable vertical scrolling inside height-bounded parent",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "bg",
        desc: "Background fill color",
        ty: "Color",
        default: "None",
    },
    ApiRow {
        name: "center",
        desc: "Center children on both axes",
        ty: "bool",
        default: "false",
    },
];

const MAIN_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "padding",
        desc: "Uniform inner padding in logical pixels",
        ty: "f32",
        default: "20.0",
    },
    ApiRow {
        name: "height",
        desc: "Optional fixed height for preview layouts",
        ty: "f32",
        default: "None",
    },
    ApiRow {
        name: "grow",
        desc: "Explicit flex-grow factor override (defaults to 1.0 when horizontal or height-bounded)",
        ty: "f32",
        default: "auto",
    },
    ApiRow {
        name: "scrollable",
        desc: "Enable vertical scrolling inside height-bounded parent",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "bg / center",
        desc: "Background fill color and optional axis centering",
        ty: "Color / bool",
        default: "None / false",
    },
];

const FOOTER_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "height",
        desc: "Height of the footer",
        ty: "f32",
        default: "60.0",
    },
    ApiRow {
        name: "px",
        desc: "Horizontal padding inside footer",
        ty: "f32",
        default: "20.0",
    },
    ApiRow {
        name: "bg",
        desc: "Background fill color",
        ty: "Color",
        default: "None",
    },
    ApiRow {
        name: "center",
        desc: "Center children on both axes",
        ty: "bool",
        default: "false",
    },
];
