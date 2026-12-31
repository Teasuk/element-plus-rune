//! Interactive Element Plus `2.14.10` `Button` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/button/{basic,disabled,link,text,icon,group,loading,size,tag,custom}.vue`.

use element_plus_rune::basic::{Button, ButtonGroup, ButtonGroupDirection, ButtonType};
use element_plus_rune::form::{Radio, RadioGroup};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const ALL_TYPES: [(ButtonType, &str); 6] = [
    (ButtonType::Default, "Default"),
    (ButtonType::Primary, "Primary"),
    (ButtonType::Success, "Success"),
    (ButtonType::Info, "Info"),
    (ButtonType::Warning, "Warning"),
    (ButtonType::Danger, "Danger"),
];

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "常用的操作按钮，完整对齐 Element Plus 2.14.10 的 6 种语义色、plain/round/dashed/circle/text/link、loading 与 ButtonGroup。"
    } else {
        "Commonly used button matching Element Plus 2.14.10 semantic types, plain/round/dashed/circle/text/link variants, loading states, and ButtonGroup."
    };

    let click_badge = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "点击次数" } else { "Clicks" },
                s.btn_click_count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近触发" } else { "Last action" },
                s.btn_last_action
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-button")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(click_badge)
        .child(demo_card(
            "btn-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default, plain, round, dashed, and circle icon buttons across all 6 semantic types.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled state" },
            "Solid and plain disabled variants remain visibly muted and ignore presses.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-link",
            if is_zh { "链接按钮 (link)" } else { "Link button" },
            "Borderless inline action links in enabled and disabled states.",
            build_link(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-text",
            if is_zh { "文字按钮 (text)" } else { "Text button" },
            "Text buttons with default hover fill, always-on background (`bg`), and disabled states.",
            build_text(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-icon",
            if is_zh { "图标按钮 (icon)" } else { "Icon button" },
            "Icon-only, leading icon, and trailing icon (`icon_right(true)`) buttons using official synced SVGs.",
            build_icon(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-group",
            if is_zh { "按钮组 (group)" } else { "Button Group" },
            "Flush horizontal pagination group and switchable horizontal/vertical icon group.",
            build_group(s, cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-loading",
            if is_zh { "加载中 (loading)" } else { "Loading button" },
            "Automatic spinning indicator, custom `loading_icon`, and interactive toggle.",
            build_loading(s, cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-size",
            if is_zh { "调整尺寸 (size)" } else { "Sizes" },
            "Official Element Plus component heights: Large (40px), Default (32px), and Small (24px).",
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-tag",
            if is_zh { "自定义标签与字间距 (tag)" } else { "Tag & autoInsertSpace" },
            "Semantic tag roles (`button`, `div`, `a`) and optional CJK two-character spacing.",
            build_tag(cx),
            cx,
        ))
        .child(demo_card(
            "btn-demo-custom",
            if is_zh { "自定义颜色 (custom)" } else { "Custom Color" },
            "Custom base color `#626AEF` automatically derives light/dark hover, active, plain, and disabled shades.",
            build_custom(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Button 属性" } else { "Button Attributes" },
            BUTTON_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "disabled" => build_disabled(cx),
        "link" => build_link(cx),
        "text" => build_text(cx),
        "icon" => build_icon(cx),
        "group" => build_group(s, cx),
        "loading" => build_loading(s, cx),
        "size" => build_size(cx),
        "tag" => build_tag(cx),
        "custom" => build_custom(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let circle_icons = [
        (&icons::SEARCH, ButtonType::Default, "Search"),
        (&icons::EDIT, ButtonType::Primary, "Edit"),
        (&icons::CHECK, ButtonType::Success, "Check"),
        (&icons::catalog::MESSAGE, ButtonType::Info, "Message"),
        (&icons::STAR, ButtonType::Warning, "Star"),
        (&icons::DELETE, ButtonType::Danger, "Delete"),
    ];

    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-basic-{lbl}"))
                        .button_type(ty)
                        .on_press(move |st: &mut GalleryState| st.record_button_click(lbl))
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    let text_lbl = if ty == ButtonType::Default { "Plain" } else { lbl };
                    Button::new(text_lbl)
                        .key(format!("btn-plain-{lbl}"))
                        .button_type(ty)
                        .plain(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Plain {lbl}"))
                        })
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    let text_lbl = if ty == ButtonType::Default { "Round" } else { lbl };
                    Button::new(text_lbl)
                        .key(format!("btn-round-{lbl}"))
                        .button_type(ty)
                        .round(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Round {lbl}"))
                        })
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    let text_lbl = if ty == ButtonType::Default { "Dashed" } else { lbl };
                    Button::new(text_lbl)
                        .key(format!("btn-dashed-{lbl}"))
                        .button_type(ty)
                        .dashed(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Dashed {lbl}"))
                        })
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(circle_icons.into_iter().map(|(ic, ty, tip)| {
                    Button::icon_only(ic)
                        .key(format!("btn-circle-{tip}"))
                        .button_type(ty)
                        .circle(true)
                        .tooltip(tip)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Circle {tip}"))
                        })
                        .build(cx)
                })),
        )
}

fn build_disabled(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-dis-{lbl}"))
                        .button_type(ty)
                        .disabled(true)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .children(ALL_TYPES.iter().map(|&(ty, lbl)| {
                    let text_lbl = if ty == ButtonType::Default { "Plain" } else { lbl };
                    Button::new(text_lbl)
                        .key(format!("btn-dis-plain-{lbl}"))
                        .button_type(ty)
                        .plain(true)
                        .disabled(true)
                        .build(cx)
                })),
        )
}

fn build_link(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let labels = ["plain", "primary", "success", "info", "warning", "danger"];
    col()
        .w_full()
        .gap(14.0)
        .child(
            text("Basic link button")
                .font(theme.font_base())
                .color(theme.text_color_primary),
        )
        .child(
            row().flex_wrap().gap(12.0).children(
                ALL_TYPES.iter().zip(labels).map(|(&(ty, _), lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-link-{lbl}"))
                        .button_type(ty)
                        .link(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Link {lbl}"))
                        })
                        .build(cx)
                }),
            ),
        )
        .child(
            text("Disabled link button")
                .font(theme.font_base())
                .color(theme.text_color_primary),
        )
        .child(
            row().flex_wrap().gap(12.0).children(
                ALL_TYPES.iter().zip(labels).map(|(&(ty, _), lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-link-dis-{lbl}"))
                        .button_type(ty)
                        .link(true)
                        .disabled(true)
                        .build(cx)
                }),
            ),
        )
}

fn build_text(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let labels = ["plain", "primary", "success", "info", "warning", "danger"];
    col()
        .w_full()
        .gap(14.0)
        .child(
            text("Basic text button")
                .font(theme.font_base())
                .color(theme.text_color_primary),
        )
        .child(
            row().flex_wrap().gap(12.0).children(
                ALL_TYPES.iter().zip(labels).map(|(&(ty, _), lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-text-{lbl}"))
                        .button_type(ty)
                        .text(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Text {lbl}"))
                        })
                        .build(cx)
                }),
            ),
        )
        .child(
            text("Background color always on")
                .font(theme.font_base())
                .color(theme.text_color_primary),
        )
        .child(
            row().flex_wrap().gap(12.0).children(
                ALL_TYPES.iter().zip(labels).map(|(&(ty, _), lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-text-bg-{lbl}"))
                        .button_type(ty)
                        .text(true)
                        .bg(true)
                        .on_press(move |st: &mut GalleryState| {
                            st.record_button_click(format!("Text BG {lbl}"))
                        })
                        .build(cx)
                }),
            ),
        )
        .child(
            text("Disabled text button")
                .font(theme.font_base())
                .color(theme.text_color_primary),
        )
        .child(
            row().flex_wrap().gap(12.0).children(
                ALL_TYPES.iter().zip(labels).map(|(&(ty, _), lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-text-dis-{lbl}"))
                        .button_type(ty)
                        .text(true)
                        .disabled(true)
                        .build(cx)
                }),
            ),
        )
}

fn build_icon(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            Button::icon_only(&icons::EDIT)
                .key("btn-ic-edit")
                .primary()
                .padding_x(15.0)
                .tooltip("Edit")
                .on_press(|st: &mut GalleryState| st.record_button_click("Icon Edit"))
                .build(cx),
        )
        .child(
            Button::icon_only(&icons::catalog::SHARE)
                .key("btn-ic-share")
                .primary()
                .padding_x(15.0)
                .tooltip("Share")
                .on_press(|st: &mut GalleryState| st.record_button_click("Icon Share"))
                .build(cx),
        )
        .child(
            Button::icon_only(&icons::DELETE)
                .key("btn-ic-del")
                .primary()
                .padding_x(15.0)
                .tooltip("Delete")
                .on_press(|st: &mut GalleryState| st.record_button_click("Icon Delete"))
                .build(cx),
        )
        .child(
            Button::new("Search")
                .key("btn-ic-search")
                .primary()
                .icon(&icons::SEARCH)
                .on_press(|st: &mut GalleryState| st.record_button_click("Search"))
                .build(cx),
        )
        .child(
            Button::new("Upload")
                .key("btn-ic-upload")
                .primary()
                .icon(&icons::UPLOAD)
                .icon_right(true)
                .on_press(|st: &mut GalleryState| st.record_button_click("Upload"))
                .build(cx),
        )
}

fn build_group(s: &GalleryState, cx: &UiCtx) -> El {
    let dir = if s.btn_group_vertical {
        ButtonGroupDirection::Vertical
    } else {
        ButtonGroupDirection::Horizontal
    };
    col()
        .w_full()
        .gap(12.0)
        .child(
            ButtonGroup::new()
                .key("btn-grp-pager")
                .button_type(ButtonType::Primary)
                .button(
                    Button::new("Previous Page")
                        .key("btn-grp-prev")
                        .icon(&icons::ARROW_LEFT)
                        .on_press(|st: &mut GalleryState| st.record_button_click("Previous Page")),
                )
                .button(
                    Button::new("Next Page")
                        .key("btn-grp-next")
                        .icon(&icons::ARROW_RIGHT)
                        .icon_right(true)
                        .on_press(|st: &mut GalleryState| st.record_button_click("Next Page")),
                )
                .build(cx),
        )
        .child(
            RadioGroup::new()
                .key("btn-grp-dir-radio")
                .model_value(if s.btn_group_vertical { "vertical" } else { "horizontal" })
                .radio(Radio::new("Horizontal").value("horizontal"))
                .radio(Radio::new("Vertical").value("vertical"))
                .on_change(|st: &mut GalleryState, val: &str| {
                    st.btn_group_vertical = val == "vertical";
                })
                .build(cx),
        )
        .child(
            ButtonGroup::new()
                .key("btn-grp-dir")
                .direction(dir)
                .button_type(ButtonType::Primary)
                .button(
                    Button::icon_only(&icons::catalog::HOUSE)
                        .key("btn-grp-ic-1")
                        .padding_x(15.0)
                        .tooltip("House")
                        .on_press(|st: &mut GalleryState| st.record_button_click("Group House")),
                )
                .button(
                    Button::icon_only(&icons::catalog::OPERATION)
                        .key("btn-grp-ic-2")
                        .padding_x(15.0)
                        .tooltip("Operation")
                        .on_press(|st: &mut GalleryState| st.record_button_click("Group Operation")),
                )
                .button(
                    Button::icon_only(&icons::catalog::NOTIFICATION)
                        .key("btn-grp-ic-3")
                        .padding_x(15.0)
                        .tooltip("Notification")
                        .on_press(|st: &mut GalleryState| {
                            st.record_button_click("Group Notification")
                        }),
                )
                .build(cx),
        )
}

fn build_loading(s: &GalleryState, cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Button::new("Loading")
                .key("btn-load-default")
                .primary()
                .loading(true)
                .build(cx),
        )
        .child(
            Button::new("Loading")
                .key("btn-load-eleme")
                .primary()
                .loading(true)
                .loading_icon(&icons::ELEME)
                .build(cx),
        )
        .child(
            Button::new(if s.btn_loading { "Stop Loading" } else { "Toggle Loading" })
                .key("btn-load-toggle")
                .success()
                .plain(true)
                .loading(s.btn_loading)
                .on_press(|st: &mut GalleryState| {
                    st.btn_loading = !st.btn_loading;
                    st.record_button_click("Toggle Loading");
                })
                .build(cx),
        )
        .child(
            Button::new("Reset")
                .key("btn-load-reset")
                .size(ComponentSize::Small)
                .on_press(|st: &mut GalleryState| {
                    st.btn_loading = false;
                    st.record_button_click("Reset Loading");
                })
                .build(cx),
        )
}

fn build_size(cx: &UiCtx) -> El {
    let sizes = [
        (ComponentSize::Large, "Large"),
        (ComponentSize::Default, "Default"),
        (ComponentSize::Small, "Small"),
    ];
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-sz-{lbl}"))
                        .size(sz)
                        .build(cx)
                }))
                .children(sizes.iter().map(|&(sz, lbl)| {
                    Button::new("Search")
                        .key(format!("btn-sz-ic-{lbl}"))
                        .size(sz)
                        .icon(&icons::SEARCH)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, lbl)| {
                    Button::new(lbl)
                        .key(format!("btn-sz-rnd-{lbl}"))
                        .size(sz)
                        .round(true)
                        .build(cx)
                }))
                .children(sizes.iter().map(|&(sz, lbl)| {
                    Button::new("Search")
                        .key(format!("btn-sz-rnd-ic-{lbl}"))
                        .size(sz)
                        .icon(&icons::SEARCH)
                        .round(true)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .children(sizes.iter().map(|&(sz, lbl)| {
                    Button::icon_only(&icons::SEARCH)
                        .key(format!("btn-sz-cir-{lbl}"))
                        .size(sz)
                        .circle(true)
                        .tooltip(lbl)
                        .build(cx)
                })),
        )
}

fn build_tag(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(Button::new("button").key("btn-tag-button").build(cx))
        .child(
            Button::new("div")
                .key("btn-tag-div")
                .tag("div")
                .on_press(|st: &mut GalleryState| st.record_button_click("Tag div"))
                .build(cx),
        )
        .child(
            Button::new("a")
                .key("btn-tag-a")
                .primary()
                .tag("a")
                .on_press(|st: &mut GalleryState| st.record_button_click("Tag a"))
                .build(cx),
        )
        .child(
            Button::new("确定")
                .key("btn-tag-cjk-space")
                .primary()
                .plain(true)
                .auto_insert_space(true)
                .on_press(|st: &mut GalleryState| st.record_button_click("AutoInsertSpace 确定"))
                .build(cx),
        )
}

fn build_custom(cx: &UiCtx) -> El {
    let custom_c = hex(0x626AEF);
    let is_dark = cx.theme().dark;
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .child(Button::new("Default").key("btn-cus-def").color(custom_c).dark(is_dark).build(cx))
                .child(Button::new("Plain").key("btn-cus-plain").color(custom_c).dark(is_dark).plain(true).build(cx))
                .child(Button::new("Link").key("btn-cus-link").color(custom_c).dark(is_dark).link(true).build(cx))
                .child(Button::new("Text").key("btn-cus-text").color(custom_c).dark(is_dark).text(true).build(cx))
                .child(
                    Button::new("Text BG")
                        .key("btn-cus-text-bg")
                        .color(custom_c)
                        .dark(is_dark)
                        .text(true)
                        .bg(true)
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .child(
                    Button::new("Disabled")
                        .key("btn-cus-dis")
                        .color(custom_c)
                        .dark(is_dark)
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    Button::new("Disabled Plain")
                        .key("btn-cus-dis-plain")
                        .color(custom_c)
                        .dark(is_dark)
                        .plain(true)
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    Button::new("Disabled Link")
                        .key("btn-cus-dis-link")
                        .color(custom_c)
                        .dark(is_dark)
                        .link(true)
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    Button::new("Disabled Text")
                        .key("btn-cus-dis-text")
                        .color(custom_c)
                        .dark(is_dark)
                        .text(true)
                        .disabled(true)
                        .build(cx),
                )
                .child(
                    Button::new("Disabled Text BG")
                        .key("btn-cus-dis-text-bg")
                        .color(custom_c)
                        .dark(is_dark)
                        .text(true)
                        .bg(true)
                        .disabled(true)
                        .build(cx),
                ),
        )
}

const BUTTON_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "size", desc: "Button size", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "button_type", desc: "Semantic color type", ty: "ButtonType", default: "Default" },
    ApiRow { name: "plain", desc: "Determine whether it is a plain button", ty: "bool", default: "false" },
    ApiRow { name: "text", desc: "Determine whether it is a text button", ty: "bool", default: "false" },
    ApiRow { name: "bg", desc: "Keep text button background always visible", ty: "bool", default: "false" },
    ApiRow { name: "link", desc: "Determine whether it is a link button", ty: "bool", default: "false" },
    ApiRow { name: "dashed", desc: "Use dashed outline style", ty: "bool", default: "false" },
    ApiRow { name: "round", desc: "Apply pill border radius (20px)", ty: "bool", default: "false" },
    ApiRow { name: "circle", desc: "Circular icon button silhouette", ty: "bool", default: "false" },
    ApiRow { name: "loading", desc: "Show spinning icon and block presses", ty: "bool", default: "false" },
    ApiRow { name: "loading_icon", desc: "Custom loading indicator icon", ty: "IconSource", default: "LOADING" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "icon", desc: "Leading or trailing SVG icon", ty: "IconSource", default: "None" },
    ApiRow { name: "icon_right", desc: "Place icon after label text", ty: "bool", default: "false" },
    ApiRow { name: "color", desc: "Custom seed color with auto shades", ty: "Color", default: "None" },
    ApiRow { name: "tag", desc: "Semantic element tag / role", ty: "String", default: "\"button\"" },
    ApiRow { name: "auto_insert_space", desc: "Insert space between two Han chars", ty: "bool", default: "false" },
];
