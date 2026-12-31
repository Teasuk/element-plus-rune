//! Interactive Element Plus `2.14.10` `Menu` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/menu/{basic,left-and-right,vertical,collapse,popper-offset}.vue`.
//! All demo state (collapse toggle and last event log) lives in `cx.store()` so every instance is
//! genuinely interactive without modifying `GalleryState`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::icons;
use element_plus_rune::navigation::menu::{Menu, MenuItem, MenuItemGroup, MenuMode, SubMenu};
use element_plus_rune::prelude::*;
use rune::{Color, El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_EVENT_LOG: &str = "menu-doc-event-log";
const KEY_COLLAPSE_STATE: &str = "menu-doc-collapse-state";

#[derive(Clone, Debug)]
struct MenuDocLog {
    last_event: String,
    last_key: String,
    last_path: String,
}

impl Default for MenuDocLog {
    fn default() -> Self {
        Self {
            last_event: "—".to_owned(),
            last_key: "—".to_owned(),
            last_path: "—".to_owned(),
        }
    }
}

fn record_event(cx: &UiCtx, kind: &'static str) -> impl Fn(&str, &[String], &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |key: &str, path: &[String], _| {
        let joined = path.join(" / ");
        store.update(&scope, KEY_EVENT_LOG, MenuDocLog::default, |log| {
            log.last_event = kind.to_owned();
            log.last_key = key.to_owned();
            log.last_path = joined;
        });
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<MenuDocLog>(cx.scope(), KEY_EVENT_LOG)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "为网站提供导航功能的菜单，完整对齐 Element Plus 2.14.10 的顶栏、侧栏、自定义深色主题、折叠弹窗及溢出省略菜单。"
    } else {
        "Menu providing site navigation matching Element Plus 2.14.10 horizontal top bars, vertical sidebars, custom dark themes, collapsible icon rail poppers, and ellipsis overflow."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "最近事件" } else { "Last event" },
                log.last_event
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "key: {}  |  path: {}",
                log.last_key, log.last_path
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-menu")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "menu-demo-basic",
            if is_zh { "顶栏 (basic)" } else { "Top bar" },
            if is_zh {
                "水平导航栏默认配色与自定义深色配色（#545c64 / #fff / #ffd04b），支持多级悬浮弹窗与禁用项。"
            } else {
                "Default and custom dark (#545c64 / #fff / #ffd04b) horizontal top bars with nested floating submenus and a disabled item."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "menu-demo-left-and-right",
            if is_zh { "左右布局 (left-and-right)" } else { "Left & right" },
            if is_zh {
                "关闭 ellipsis 并在首项使用 push_end(true) 将后续菜单项推至右侧。"
            } else {
                "Disable `ellipsis` and mark the leading logo item with `push_end(true)` to align subsequent items to the right edge."
            },
            build_left_and_right(cx),
            cx,
        ))
        .child(demo_card(
            "menu-demo-vertical",
            if is_zh { "侧栏 (vertical)" } else { "Side bar" },
            if is_zh {
                "可垂直展开收起的导航菜单，包含分组、嵌套子菜单、禁用项以及自定义深色主题对比。"
            } else {
                "Vertical inline sidebars comparing default colors and custom dark colors with `MenuItemGroup`, nested `SubMenu`, and icons."
            },
            build_vertical(cx),
            cx,
        ))
        .child(demo_card(
            "menu-demo-collapse",
            if is_zh { "折叠菜单 (collapse)" } else { "Collapse" },
            if is_zh {
                "点击切换展开或折叠为 64px 图标栏；折叠状态下悬停子菜单弹出浮层，悬停菜单项显示提示。"
            } else {
                "Toggle between expanded 200px sidebar and collapsed 64px icon rail with floating poppers and hover tooltips."
            },
            build_collapse(cx),
            cx,
        ))
        .child(demo_card(
            "menu-demo-popper-offset",
            if is_zh { "省略号与弹窗偏移 (popper-offset)" } else { "Ellipsis & popper offset" },
            if is_zh {
                "限制最大宽度 600px 自动折叠溢出菜单项，并演示全局与子菜单级别的 popper_offset 覆盖。"
            } else {
                "Constrained to 600px width with `ellipsis(true)` overflow, menu-level `popper_offset(16)`, and per-submenu overrides (8px / 20px)."
            },
            build_popper_offset(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Menu 属性" } else { "Menu Attributes" },
            MENU_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "SubMenu 属性" } else { "SubMenu Attributes" },
            SUB_MENU_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "MenuItem / MenuItemGroup 属性" } else { "MenuItem / MenuItemGroup Attributes" },
            MENU_ITEM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "left-and-right" => build_left_and_right(cx),
        "vertical" => build_vertical(cx),
        "collapse" => build_collapse(cx),
        "popper-offset" => build_popper_offset(cx),
        _ => return None,
    })
}

fn horizontal_workspace_items() -> SubMenu {
    SubMenu::new("2", "Workspace")
        .item(MenuItem::new("2-1", "item one"))
        .item(MenuItem::new("2-2", "item two"))
        .item(MenuItem::new("2-3", "item three"))
        .sub_menu(
            SubMenu::new("2-4", "item four")
                .item(MenuItem::new("2-4-1", "item one"))
                .item(MenuItem::new("2-4-2", "item two"))
                .item(MenuItem::new("2-4-3", "item three")),
        )
}

fn build_basic(cx: &UiCtx) -> El {
    let top_light = Menu::new()
        .key("doc-menu-basic-light")
        .mode(MenuMode::Horizontal)
        .default_active("1")
        .item(MenuItem::new("1", "Processing Center"))
        .sub_menu(horizontal_workspace_items())
        .item(MenuItem::new("3", "Info").disabled(true))
        .item(MenuItem::new("4", "Orders"))
        .on_select_any(record_event(cx, "select"))
        .on_open_any(record_event(cx, "open"))
        .on_close_any(record_event(cx, "close"))
        .build(cx);

    let top_dark = Menu::new()
        .key("doc-menu-basic-dark")
        .mode(MenuMode::Horizontal)
        .default_active("1")
        .background_color(hex(0x545c64))
        .text_color(Color::WHITE)
        .active_text_color(hex(0xffd04b))
        .item(MenuItem::new("1", "Processing Center"))
        .sub_menu(horizontal_workspace_items())
        .item(MenuItem::new("3", "Info").disabled(true))
        .item(MenuItem::new("4", "Orders"))
        .on_select_any(record_event(cx, "select"))
        .on_open_any(record_event(cx, "open"))
        .on_close_any(record_event(cx, "close"))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(24.0)
        .child(top_light)
        .child(top_dark)
}

fn build_left_and_right(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let logo_slot = Slot::el(
        row()
            .center_y()
            .gap(8.0)
            .child(
                ElIcon::new(&icons::ELEMENT_PLUS)
                    .size(20.0)
                    .color(theme.primary.base)
                    .build(cx),
            )
            .child(
                text("Element Plus Rune")
                    .font(theme.font_strong())
                    .color(theme.text_color_primary),
            ),
    );

    Menu::new()
        .key("doc-menu-lr")
        .mode(MenuMode::Horizontal)
        .ellipsis(false)
        .default_active("1")
        .item(MenuItem::with_slot("0", logo_slot).push_end(true))
        .item(MenuItem::new("1", "Processing Center"))
        .sub_menu(horizontal_workspace_items())
        .on_select_any(record_event(cx, "select"))
        .build(cx)
}

fn vertical_nav_nodes() -> Vec<element_plus_rune::navigation::menu::MenuNode> {
    vec![
        SubMenu::new("1", "Navigator One")
            .icon(&icons::FOLDER)
            .group(
                MenuItemGroup::new("Group One")
                    .item(MenuItem::new("1-1", "item one"))
                    .item(MenuItem::new("1-2", "item two")),
            )
            .group(MenuItemGroup::new("Group Two").item(MenuItem::new("1-3", "item three")))
            .sub_menu(SubMenu::new("1-4", "item four").item(MenuItem::new("1-4-1", "item one")))
            .into(),
        MenuItem::new("2", "Navigator Two")
            .icon(&icons::MENU)
            .into(),
        MenuItem::new("3", "Navigator Three")
            .icon(&icons::DOCUMENT)
            .disabled(true)
            .into(),
        MenuItem::new("4", "Navigator Four")
            .icon(&icons::SETTING)
            .into(),
    ]
}

fn build_vertical(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let default_sidebar = col()
        .w_fit()
        .gap(8.0)
        .child(
            text(if is_zh { "默认颜色" } else { "Default colors" })
                .font(theme.font_strong())
                .color(theme.text_color_primary),
        )
        .child(
            Menu::new()
                .key("doc-menu-vertical-default")
                .mode(MenuMode::Vertical)
                .default_active("2")
                .width(220.0)
                .children(vertical_nav_nodes())
                .on_select_any(record_event(cx, "select"))
                .on_open_any(record_event(cx, "open"))
                .on_close_any(record_event(cx, "close"))
                .build(cx),
        );

    let custom_sidebar = col()
        .w_fit()
        .gap(8.0)
        .child(
            text(if is_zh { "自定义颜色" } else { "Custom colors" })
                .font(theme.font_strong())
                .color(theme.text_color_primary),
        )
        .child(
            Menu::new()
                .key("doc-menu-vertical-custom")
                .mode(MenuMode::Vertical)
                .default_active("2")
                .width(220.0)
                .background_color(hex(0x545c64))
                .text_color(Color::WHITE)
                .active_text_color(hex(0xffd04b))
                .children(vertical_nav_nodes())
                .on_select_any(record_event(cx, "select"))
                .on_open_any(record_event(cx, "open"))
                .on_close_any(record_event(cx, "close"))
                .build(cx),
        );

    row()
        .w_full()
        .flex_wrap()
        .gap(32.0)
        .child(default_sidebar)
        .child(custom_sidebar)
}

fn build_collapse(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let is_collapse = store
        .get::<bool>(&scope, KEY_COLLAPSE_STATE)
        .unwrap_or(true);
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let st_exp = store.clone();
    let sc_exp = scope.clone();
    let expand_btn = Button::new(if is_zh { "展开" } else { "expand" })
        .key("doc-menu-btn-expand")
        .button_type(if !is_collapse {
            ButtonType::Primary
        } else {
            ButtonType::Default
        })
        .icon(&icons::EXPAND)
        .on_press_any(move |_| {
            st_exp.set(&sc_exp, KEY_COLLAPSE_STATE, false);
        })
        .build(cx);

    let st_col = store.clone();
    let sc_col = scope.clone();
    let collapse_btn = Button::new(if is_zh { "折叠" } else { "collapse" })
        .key("doc-menu-btn-collapse")
        .button_type(if is_collapse {
            ButtonType::Primary
        } else {
            ButtonType::Default
        })
        .icon(&icons::FOLD)
        .on_press_any(move |_| {
            st_col.set(&sc_col, KEY_COLLAPSE_STATE, true);
        })
        .build(cx);

    let menu = Menu::new()
        .key("doc-menu-collapse")
        .mode(MenuMode::Vertical)
        .default_active("2")
        .collapse(is_collapse)
        .width(200.0)
        .height(260.0)
        .children(vertical_nav_nodes())
        .on_select_any(record_event(cx, "select"))
        .on_open_any(record_event(cx, "open"))
        .on_close_any(record_event(cx, "close"))
        .build(cx);

    col()
        .w_full()
        .gap(16.0)
        .child(row().gap(8.0).child(expand_btn).child(collapse_btn))
        .child(menu)
}

fn build_popper_offset(cx: &UiCtx) -> El {
    Menu::new()
        .key("doc-menu-popper-offset")
        .mode(MenuMode::Horizontal)
        .ellipsis(true)
        .popper_offset(16.0)
        .max_width(600.0)
        .item(MenuItem::new("1", "Processing Center"))
        .sub_menu(horizontal_workspace_items())
        .sub_menu(
            SubMenu::new("3", "Override Popper Offset")
                .popper_offset(8.0)
                .item(MenuItem::new("3-1", "item one"))
                .item(MenuItem::new("3-2", "item two"))
                .item(MenuItem::new("3-3", "item three"))
                .sub_menu(
                    SubMenu::new("3-4", "override child")
                        .popper_offset(20.0)
                        .item(MenuItem::new("3-4-1", "item one"))
                        .item(MenuItem::new("3-4-2", "item two"))
                        .item(MenuItem::new("3-4-3", "item three")),
                ),
        )
        .item(MenuItem::new("4", "Info").disabled(true))
        .item(MenuItem::new("5", "Orders"))
        .on_select_any(record_event(cx, "select"))
        .build(cx)
}

const MENU_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "mode",
        desc: "Menu display mode.",
        ty: "MenuMode (Horizontal | Vertical)",
        default: "Vertical",
    },
    ApiRow {
        name: "default_active",
        desc: "Initial active menu item index for uncontrolled mode.",
        ty: "impl Into<String>",
        default: "None",
    },
    ApiRow {
        name: "active",
        desc: "Controlled active menu item index.",
        ty: "impl Into<String>",
        default: "None",
    },
    ApiRow {
        name: "default_openeds",
        desc: "Initial open submenu indices in vertical mode.",
        ty: "IntoIterator<Item = Into<String>>",
        default: "[]",
    },
    ApiRow {
        name: "unique_opened",
        desc: "Whether only one submenu branch can remain expanded.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "menu_trigger",
        desc: "How horizontal/collapsed submenus open.",
        ty: "MenuTrigger (Hover | Click)",
        default: "Hover",
    },
    ApiRow {
        name: "collapse",
        desc: "Collapse vertical menu into a 64px icon rail with poppers.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "ellipsis",
        desc: "Collapse overflowing horizontal items into a More submenu.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "popper_offset",
        desc: "Default gap in px between trigger and popup menu.",
        ty: "f32",
        default: "6.0",
    },
    ApiRow {
        name: "background_color",
        desc: "Custom bar/surface fill color (auto-shades hover by 20%).",
        ty: "Color",
        default: "theme.fill_color_blank",
    },
    ApiRow {
        name: "text_color",
        desc: "Custom resting text and icon color.",
        ty: "Color",
        default: "theme.text_color_primary",
    },
    ApiRow {
        name: "active_text_color",
        desc: "Custom active item text and underline color.",
        ty: "Color",
        default: "theme.primary.base",
    },
    ApiRow {
        name: "on_select / on_select_any",
        desc: "Fired when a leaf menu item is selected with `(index, key_path)`.",
        ty: "Fn(&mut S, &str, &[String])",
        default: "None",
    },
    ApiRow {
        name: "on_open / on_close",
        desc: "Fired when a submenu opens or closes with `(index, key_path)`.",
        ty: "Fn(&mut S, &str, &[String])",
        default: "None",
    },
];

const SUB_MENU_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "index",
        desc: "Unique submenu identifier.",
        ty: "String",
        default: "required",
    },
    ApiRow {
        name: "title / title_slot",
        desc: "Display title text or custom Slot.",
        ty: "String / Slot",
        default: "—",
    },
    ApiRow {
        name: "icon",
        desc: "Optional leading icon.",
        ty: "IconSource",
        default: "None",
    },
    ApiRow {
        name: "disabled",
        desc: "Disables expanding and interaction.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "popper_offset",
        desc: "Overrides Menu popper_offset for this submenu.",
        ty: "f32",
        default: "inherit",
    },
    ApiRow {
        name: "show_timeout / hide_timeout",
        desc: "Hover open/close delay overrides in seconds.",
        ty: "f32",
        default: "0.15",
    },
];

const MENU_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "index",
        desc: "Unique menu item identifier.",
        ty: "String",
        default: "required",
    },
    ApiRow {
        name: "label / content",
        desc: "Display label or custom Slot.",
        ty: "String / Slot",
        default: "—",
    },
    ApiRow {
        name: "icon",
        desc: "Optional leading icon.",
        ty: "IconSource",
        default: "None",
    },
    ApiRow {
        name: "disabled",
        desc: "Disables selection (`opacity: 0.25`, not-allowed).",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "push_end",
        desc: "Pushes subsequent horizontal items to the trailing edge.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "MenuItemGroup::new(title)",
        desc: "Non-interactive group header containing child items or submenus.",
        ty: "MenuItemGroup",
        default: "—",
    },
];
