//! Interactive Element Plus `2.14.10` `Tabs` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/tabs/`:
//! `basic`, `card-style`, `border-card`, `tab-position`, `custom-tab`,
//! `dynamic-tabs`, `customized-trigger`, `customized-add-button-icon`, and `default-value`.

use element_plus_rune::basic::Button;
use element_plus_rune::form::{RadioButton, RadioGroup};
use element_plus_rune::icons;
use element_plus_rune::navigation::tabs::{TabPane, TabPosition, Tabs, TabsType};
use element_plus_rune::prelude::*;
use rune::{El, TextStyle, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const TABS_DOC_SCOPE: &str = "ep-doc-tabs";
const POS_STATE_KEY: &str = "tab-position";
const DYN_STATE_KEY: &str = "dynamic-tabs";
const TRIG_STATE_KEY: &str = "trigger-tabs";
const ICON_STATE_KEY: &str = "custom-add-icon-tabs";
const DEF_VAL_KEY: &str = "default-value-active";

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicTabItem {
    name: String,
    title: String,
    content: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DynamicTabsState {
    next_index: usize,
    active: String,
    tabs: Vec<DynamicTabItem>,
}

impl Default for DynamicTabsState {
    fn default() -> Self {
        Self {
            next_index: 2,
            active: String::from("2"),
            tabs: vec![
                DynamicTabItem {
                    name: String::from("1"),
                    title: String::from("Tab 1"),
                    content: String::from("Tab 1 content"),
                },
                DynamicTabItem {
                    name: String::from("2"),
                    title: String::from("Tab 2"),
                    content: String::from("Tab 2 content"),
                },
            ],
        }
    }
}

impl DynamicTabsState {
    fn add_tab(&mut self) {
        self.next_index += 1;
        let name = self.next_index.to_string();
        self.tabs.push(DynamicTabItem {
            name: name.clone(),
            title: String::from("New Tab"),
            content: String::from("New Tab content"),
        });
        self.active = name;
    }

    fn remove_tab(&mut self, target: &str) {
        if self.active == target
            && let Some(pos) = self.tabs.iter().position(|t| t.name == target)
        {
            if let Some(next) = self
                .tabs
                .get(pos + 1)
                .or_else(|| pos.checked_sub(1).and_then(|p| self.tabs.get(p)))
            {
                self.active = next.name.clone();
            } else {
                self.active.clear();
            }
        }
        self.tabs.retain(|t| t.name != target);
    }
}

/// Official `.demo-tabs > .el-tabs__content` padding, color, size, and weight.
const DEMO_TABS_CONTENT_PADDING: f32 = 32.0;

fn demo_pane_content(label: impl Into<String>) -> El {
    text(label.into())
        .font(TextStyle::new(32.0, 600.0))
        .color(hex(0x6B778C))
}

fn plain_pane_content(label: impl Into<String>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(label.into())
        .font(theme.font_base())
        .color(theme.text_color_primary)
}

fn default_four_panes() -> Vec<TabPane> {
    vec![
        TabPane::new("User")
            .name("first")
            .child(demo_pane_content("User")),
        TabPane::new("Config")
            .name("second")
            .child(demo_pane_content("Config")),
        TabPane::new("Role")
            .name("third")
            .child(demo_pane_content("Role")),
        TabPane::new("Task")
            .name("fourth")
            .child(demo_pane_content("Task")),
    ]
}

fn plain_four_panes(cx: &UiCtx) -> Vec<TabPane> {
    vec![
        TabPane::new("User")
            .name("first")
            .child(plain_pane_content("User", cx)),
        TabPane::new("Config")
            .name("second")
            .child(plain_pane_content("Config", cx)),
        TabPane::new("Role")
            .name("third")
            .child(plain_pane_content("Role", cx)),
        TabPane::new("Task")
            .name("fourth")
            .child(plain_pane_content("Task", cx)),
    ]
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "分隔内容上有关联但属于不同类别的数据集合，对齐 Element Plus 2.14.10 的默认/卡片/边框卡片样式、四方向位置、动态增删与自定义标签。"
    } else {
        "Divide data collections which are related yet belong to different types, matching Element Plus 2.14.10 default/card/border-card styles, 4 tab positions, dynamic add/remove, and custom labels."
    };

    col()
        .key("ep-doc-tabs")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "tabs-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default tabs with a fixed-topology non-overshooting sliding primary ink bar.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-card-style",
            if is_zh { "卡片风格 (card-style)" } else { "Card Style" },
            "Card-style tabs framed seamlessly into the header baseline.",
            build_card_style(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-border-card",
            if is_zh { "边框卡片 (border-card)" } else { "Border card" },
            "Full bordered overlay card container with a tinted tab strip.",
            build_border_card(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-tab-position",
            if is_zh { "标签页位置 (tab-position)" } else { "Tab position" },
            "Switch tab header placement between top, right, bottom, and left.",
            build_tab_position(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-custom-tab",
            if is_zh { "自定义标签页 (custom-tab)" } else { "Custom Tab" },
            "Custom tab header slot combining an official Calendar icon with label text.",
            build_custom_tab(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-dynamic-tabs",
            if is_zh { "动态增减标签页 (dynamic-tabs)" } else { "Add & close tab" },
            "Editable card tabs with built-in `+` add trigger and per-tab close buttons.",
            build_dynamic_tabs(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-customized-trigger",
            if is_zh {
                "自定义增加标签页触发器 (customized-trigger)"
            } else {
                "Customized trigger button of new tab"
            },
            "External button appends a new tab while each existing tab remains closable.",
            build_customized_trigger(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-customized-add-button-icon",
            if is_zh {
                "自定义新增图标 (customized-add-button-icon)"
            } else {
                "Customized add button icon"
            },
            "Editable card tabs replacing the default `+` icon with the official Select icon.",
            build_customized_add_icon(cx),
            cx,
        ))
        .child(demo_card(
            "tabs-demo-default-value",
            if is_zh { "默认值 (default-value)" } else { "Default Value" },
            "Uncontrolled tabs initialized with `default_active(\"third\")`.",
            build_default_value(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Tabs 属性" } else { "Tabs Attributes" },
            TABS_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "card-style" => build_card_style(cx),
        "border-card" => build_border_card(cx),
        "tab-position" => build_tab_position(cx),
        "custom-tab" => build_custom_tab(cx),
        "dynamic-tabs" => build_dynamic_tabs(cx),
        "customized-trigger" => build_customized_trigger(cx),
        "customized-add-button-icon" => build_customized_add_icon(cx),
        "default-value" => build_default_value(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    Tabs::new()
        .key("tabs-basic")
        .default_active("first")
        .content_padding(DEMO_TABS_CONTENT_PADDING)
        .panes(default_four_panes())
        .build(cx)
}

fn build_card_style(cx: &UiCtx) -> El {
    Tabs::new()
        .key("tabs-card-style")
        .tabs_type(TabsType::Card)
        .default_active("first")
        .content_padding(DEMO_TABS_CONTENT_PADDING)
        .panes(default_four_panes())
        .build(cx)
}

fn build_border_card(cx: &UiCtx) -> El {
    Tabs::new()
        .key("tabs-border-card")
        .tabs_type(TabsType::BorderCard)
        .default_active("first")
        .panes(plain_four_panes(cx))
        .build(cx)
}

fn build_tab_position(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let current = store.get_or_insert_with(TABS_DOC_SCOPE, POS_STATE_KEY, || TabPosition::Left);
    let current_val = match current {
        TabPosition::Top => "top",
        TabPosition::Right => "right",
        TabPosition::Bottom => "bottom",
        TabPosition::Left => "left",
    };
    let s_change = store.clone();
    let group = RadioGroup::new()
        .key("tabs-pos-switcher")
        .model_value(current_val)
        .on_change_any(move |_, next, _| {
            let pos = match next {
                "top" => TabPosition::Top,
                "right" => TabPosition::Right,
                "bottom" => TabPosition::Bottom,
                _ => TabPosition::Left,
            };
            s_change.set(TABS_DOC_SCOPE, POS_STATE_KEY, pos);
        })
        .button(RadioButton::new("top").key("tabs-pos-top").value("top"))
        .button(RadioButton::new("right").key("tabs-pos-right").value("right"))
        .button(RadioButton::new("bottom").key("tabs-pos-bottom").value("bottom"))
        .button(RadioButton::new("left").key("tabs-pos-left").value("left"));

    col()
        .w_full()
        .gap(30.0)
        .child(row().flex_wrap().child(group.build(cx)))
        .child(
            Tabs::new()
                .key("tabs-position-demo")
                .tab_position(current)
                .height(200.0)
                .default_active("first")
                .content_padding(DEMO_TABS_CONTENT_PADDING)
                .panes(default_four_panes())
                .build(cx),
        )
}

fn build_custom_tab(cx: &UiCtx) -> El {
    let custom_label = Slot::render(|c| {
        row()
            .center_y()
            .gap(4.0)
            .child(ElIcon::new(&icons::CALENDAR).size(14.0).build(c))
            .child(text("Route").font(c.theme().font_strong()))
    })
    .with_search_text("Route");

    Tabs::new()
        .key("tabs-custom-label")
        .tabs_type(TabsType::BorderCard)
        .default_active("route")
        .content_padding(DEMO_TABS_CONTENT_PADDING)
        .pane(
            TabPane::new(custom_label)
                .name("route")
                .child(demo_pane_content("Route")),
        )
        .pane(
            TabPane::new("Config")
                .name("config")
                .child(demo_pane_content("Config")),
        )
        .pane(
            TabPane::new("Role")
                .name("role")
                .child(demo_pane_content("Role")),
        )
        .pane(
            TabPane::new("Task")
                .name("task")
                .child(demo_pane_content("Task")),
        )
        .build(cx)
}

fn build_dynamic_section(
    key: &str,
    state_key: &'static str,
    add_icon: Option<Slot>,
    cx: &UiCtx,
) -> El {
    let store = cx.store().clone();
    let st = store.get_or_insert_with(TABS_DOC_SCOPE, state_key, DynamicTabsState::default);
    let panes: Vec<TabPane> = st
        .tabs
        .iter()
        .map(|t| {
            TabPane::new(t.title.clone())
                .name(t.name.clone())
                .child(demo_pane_content(t.content.clone()))
        })
        .collect();

    let s_change = store.clone();
    let s_add = store.clone();
    let s_rm = store.clone();
    let mut tabs = Tabs::new()
        .key(key)
        .card()
        .editable(true)
        .active(st.active)
        .content_padding(DEMO_TABS_CONTENT_PADDING)
        .panes(panes)
        .on_change_any(move |_, name, _| {
            let next = name.to_owned();
            s_change.update(TABS_DOC_SCOPE, state_key, DynamicTabsState::default, |d| {
                d.active = next;
            });
        })
        .on_tab_add_any(move |_, _| {
            s_add.update(TABS_DOC_SCOPE, state_key, DynamicTabsState::default, |d| {
                d.add_tab();
            });
        })
        .on_tab_remove_any(move |_, name, _| {
            let target = name.to_owned();
            s_rm.update(TABS_DOC_SCOPE, state_key, DynamicTabsState::default, |d| {
                d.remove_tab(&target);
            });
        });

    if let Some(icon) = add_icon {
        tabs = tabs.add_icon(icon);
    }
    tabs.build(cx)
}

fn build_dynamic_tabs(cx: &UiCtx) -> El {
    build_dynamic_section("tabs-dynamic", DYN_STATE_KEY, None, cx)
}

fn build_customized_trigger(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let st = store.get_or_insert_with(TABS_DOC_SCOPE, TRIG_STATE_KEY, DynamicTabsState::default);
    let panes: Vec<TabPane> = st
        .tabs
        .iter()
        .map(|t| {
            TabPane::new(t.title.clone())
                .name(t.name.clone())
                .child(demo_pane_content(t.content.clone()))
        })
        .collect();

    let s_btn = store.clone();
    let s_change = store.clone();
    let s_rm = store.clone();
    col()
        .w_full()
        .gap(16.0)
        .child(
            row().child(
                Button::new("add tab")
                    .key("tabs-trigger-add-btn")
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::any(move |_| {
                        s_btn.update(
                            TABS_DOC_SCOPE,
                            TRIG_STATE_KEY,
                            DynamicTabsState::default,
                            |d| d.add_tab(),
                        );
                    }))
                    .build(cx),
            ),
        )
        .child(
            Tabs::new()
                .key("tabs-customized-trigger")
                .card()
                .closable(true)
                .active(st.active)
                .content_padding(DEMO_TABS_CONTENT_PADDING)
                .panes(panes)
                .on_change_any(move |_, name, _| {
                    let next = name.to_owned();
                    s_change.update(
                        TABS_DOC_SCOPE,
                        TRIG_STATE_KEY,
                        DynamicTabsState::default,
                        |d| d.active = next,
                    );
                })
                .on_tab_remove_any(move |_, name, _| {
                    let target = name.to_owned();
                    s_rm.update(
                        TABS_DOC_SCOPE,
                        TRIG_STATE_KEY,
                        DynamicTabsState::default,
                        |d| d.remove_tab(&target),
                    );
                })
                .build(cx),
        )
}

fn build_customized_add_icon(cx: &UiCtx) -> El {
    let icon_slot = Slot::render(|c| ElIcon::new(&icons::SELECT).size(12.0).build(c));
    build_dynamic_section("tabs-custom-add-icon", ICON_STATE_KEY, Some(icon_slot), cx)
}

fn build_default_value(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let active_display =
        store.get_or_insert_with(TABS_DOC_SCOPE, DEF_VAL_KEY, || String::from("third"));
    let s_change = store.clone();

    let def_panes = ["User", "Config", "Role", "Task"]
        .into_iter()
        .zip(["first", "second", "third", "fourth"])
        .map(|(lbl, name)| {
            TabPane::new(lbl).name(name).child(
                col()
                    .child(demo_pane_content("default-value: third"))
                    .child(demo_pane_content(format!("active: {active_display}"))),
            )
        })
        .collect::<Vec<_>>();

    Tabs::new()
        .key("tabs-default-value")
        .default_active("third")
        .content_padding(DEMO_TABS_CONTENT_PADDING)
        .panes(def_panes)
        .on_change_any(move |_, name, _| {
            s_change.set(TABS_DOC_SCOPE, DEF_VAL_KEY, name.to_owned());
        })
        .build(cx)
}

const TABS_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "tabs_type",
        desc: "Visual style of the tab header and container",
        ty: "TabsType",
        default: "Default",
    },
    ApiRow {
        name: "tab_position",
        desc: "Header edge placement relative to the active panel",
        ty: "TabPosition",
        default: "Top",
    },
    ApiRow {
        name: "active",
        desc: "Controlled active tab pane name (overrides internal state)",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "default_active",
        desc: "Initial active tab name when `active` is unset",
        ty: "Option<String>",
        default: "first pane",
    },
    ApiRow {
        name: "closable",
        desc: "Whether tabs display close affordances by default",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "addable",
        desc: "Whether the trailing `+` add-tab button is shown",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "editable",
        desc: "Enables both adding and closing tabs",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "stretch",
        desc: "Whether horizontal tabs evenly fill the header width",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "add_icon",
        desc: "Custom slot replacing the default `+` icon",
        ty: "Option<Slot>",
        default: "Plus icon",
    },
    ApiRow {
        name: "on_change",
        desc: "Fired when the active tab switches to a new pane name",
        ty: "Fn(&mut S, &str)",
        default: "None",
    },
    ApiRow {
        name: "on_tab_click",
        desc: "Fired when an enabled tab header item is clicked",
        ty: "Fn(&mut S, &str)",
        default: "None",
    },
    ApiRow {
        name: "on_tab_remove",
        desc: "Fired when a tab close button is pressed",
        ty: "Fn(&mut S, &str)",
        default: "None",
    },
    ApiRow {
        name: "on_tab_add",
        desc: "Fired when the `+` add-tab button is pressed",
        ty: "Fn(&mut S)",
        default: "None",
    },
    ApiRow {
        name: "on_edit",
        desc: "Fired on add or remove matching Element Plus `@edit`",
        ty: "Fn(&mut S, Option<&str>, TabsEditAction)",
        default: "None",
    },
];
