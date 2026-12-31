//! Interactive Element Plus `2.14.10` `PageHeader` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/page-header/{basic,custom-icon,no-icon,breadcrumb,additional-sections,main-content,complete}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::navigation::page_header::PageHeader;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, Span, TextStyle, col, el, rich, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_STORE_KEY: &str = "ep-doc-page-header-state";

#[derive(Clone, Debug)]
struct PageHeaderDemoState {
    back_count: usize,
    active_crumb: String,
    last_action: String,
}

impl Default for PageHeaderDemoState {
    fn default() -> Self {
        Self {
            back_count: 0,
            active_crumb: String::from("route 2"),
            last_action: String::from("None"),
        }
    }
}

fn read_demo_state(cx: &UiCtx) -> PageHeaderDemoState {
    cx.store()
        .get_or_insert_with(cx.scope(), DEMO_STORE_KEY, PageHeaderDemoState::default)
}

fn record_back(cx: &UiCtx, label: &'static str) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        let _ = store.update(
            &scope,
            DEMO_STORE_KEY,
            PageHeaderDemoState::default,
            |st: &mut PageHeaderDemoState| {
                st.back_count += 1;
                st.last_action = format!("{label}: Back");
            },
        );
    }
}

fn record_action(cx: &UiCtx, action: &'static str) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        let _ = store.update(
            &scope,
            DEMO_STORE_KEY,
            PageHeaderDemoState::default,
            |st: &mut PageHeaderDemoState| {
                st.last_action = action.to_owned();
            },
        );
    }
}

fn record_crumb(cx: &UiCtx, crumb: &'static str) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        let _ = store.update(
            &scope,
            DEMO_STORE_KEY,
            PageHeaderDemoState::default,
            |st: &mut PageHeaderDemoState| {
                st.active_crumb = crumb.to_owned();
                st.last_action = format!("Breadcrumb: {crumb}");
            },
        );
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let demo_st = read_demo_state(cx);
    let subtitle = if is_zh {
        "如果页面的路径比较简单，推荐使用页头组件而非面包屑组件。完整对齐 Element Plus 2.14.10 的图标、文案、面包屑、额外操作区与主体内容。"
    } else {
        "If the path of the page is simple, PageHeader is recommended instead of Breadcrumb. Matches Element Plus 2.14.10 icon, locale title, breadcrumb, extra actions, and main section."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "返回次数" } else { "Back clicks" },
                demo_st.back_count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "当前路径" } else { "Route" },
                demo_st.active_crumb
            ),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近触发" } else { "Last action" },
                demo_st.last_action
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-page-header")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "ph-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default ARROW_LEFT icon with lazily localized title (`Back` / `返回`) and `on_back` event.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-custom-icon",
            if is_zh { "自定义图标 (custom-icon)" } else { "Custom icon" },
            "Override the default `ARROW_LEFT` icon with any official or custom `IconSource` (shown with `BACK`).",
            build_custom_icon(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-no-icon",
            if is_zh { "无图标 (no-icon)" } else { "No icon" },
            "Call `.no_icon()` (equivalent to `icon=\"\"` in Element Plus) to hide the leading icon.",
            build_no_icon(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-breadcrumb",
            if is_zh { "面包屑导航 (breadcrumb)" } else { "Breadcrumb" },
            "Place an interactive breadcrumb trail above the header row.",
            build_breadcrumb(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-additional-sections",
            if is_zh { "额外操作区 (additional-sections)" } else { "Additional sections" },
            "Combine rich content (avatar, subtitle, tag) with right-aligned extra action buttons.",
            build_additional_sections(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-main-content",
            if is_zh { "主体内容 (main-content)" } else { "Main content" },
            "Add detailed content below the header separated by a 1px top border.",
            build_main_content(cx),
            cx,
        ))
        .child(demo_card(
            "ph-demo-complete",
            if is_zh { "完整示例 (complete)" } else { "Complete example" },
            "Combines breadcrumb, rich header content, extra actions, description metadata, and prose.",
            build_complete(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "PageHeader 属性" } else { "PageHeader Attributes" },
            PAGE_HEADER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "custom-icon" => build_custom_icon(cx),
        "no-icon" => build_no_icon(cx),
        "breadcrumb" => build_breadcrumb(cx),
        "additional-sections" | "extra" => build_additional_sections(cx),
        "main-content" => build_main_content(cx),
        "complete" => build_complete(cx),
        _ => return None,
    })
}

fn title_content(label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(label.to_owned())
        .font(TextStyle::new(theme.font_size_large, 600.0).lh(24.0))
        .color(theme.text_color_primary)
}

fn rich_content(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let avatar = el()
        .size(32.0, 32.0)
        .radius(16.0)
        .shrink_by(0.0)
        .center()
        .fill(theme.fill_color_dark)
        .child(
            ElIcon::new(&icons::USER_FILLED)
                .size(18.0)
                .color(theme.color_white)
                .build(cx),
        );
    row()
        .flex_wrap()
        .center_y()
        .gap(10.0)
        .child(avatar)
        .child(title_content("Title", cx))
        .child(
            text("Sub title")
                .font(theme.font_sm())
                .color(theme.text_color_regular),
        )
        .child(pill_badge(
            "Default",
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
}

fn extra_actions(prefix: &str, cx: &UiCtx) -> El {
    let print_act = if prefix == "complete" {
        "Complete: Print"
    } else {
        "Extra: Print"
    };
    let edit_act = if prefix == "complete" {
        "Complete: Edit"
    } else {
        "Extra: Edit"
    };
    row()
        .center_y()
        .gap(8.0)
        .child(
            Button::new("Print")
                .key(format!("ph-{prefix}-print"))
                .on_press_any(record_action(cx, print_act))
                .build(cx),
        )
        .child(
            Button::new("Edit")
                .key(format!("ph-{prefix}-edit"))
                .primary()
                .on_press_any(record_action(cx, edit_act))
                .build(cx),
        )
}

fn breadcrumb_trail(key_prefix: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let active = read_demo_state(cx).active_crumb;
    let sep = || {
        text("/")
            .font(theme.font_sm())
            .color(theme.text_color_placeholder)
    };
    let crumb_link = |id: &'static str, label: &'static str, is_current: bool| {
        let fg = if is_current {
            theme.text_color_regular
        } else {
            theme.text_color_primary
        };
        let weight = if is_current { 400.0 } else { 600.0 };
        let mut link = row()
            .key(format!("{key_prefix}-{id}"))
            .role("link")
            .label(label)
            .focusable(!is_current)
            .keyboard_focus_only()
            .cursor(if is_current {
                Cursor::Default
            } else {
                Cursor::Pointer
            });
        if !is_current {
            link = link
                .press_on_return()
                .hover_group_pointer()
                .on_press(rune::TxHandler::any(record_crumb(cx, label)));
        }
        link.child(
            text(label)
                .font(TextStyle::new(theme.font_size_base, weight).lh(20.0))
                .color(fg)
                .group_color(if is_current { fg } else { theme.primary.base }),
        )
    };

    row()
        .flex_wrap()
        .center_y()
        .gap(8.0)
        .child(crumb_link("home", "homepage", active == "homepage"))
        .child(sep())
        .child(crumb_link("r1", "route 1", active == "route 1"))
        .child(sep())
        .child(crumb_link("r2", "route 2", active == "route 2"))
}

fn build_basic(cx: &UiCtx) -> El {
    PageHeader::new()
        .key("ph-basic")
        .content(title_content("Title", cx))
        .on_back_any(record_back(cx, "Basic"))
        .build(cx)
}

fn build_custom_icon(cx: &UiCtx) -> El {
    PageHeader::new()
        .key("ph-custom-icon")
        .icon(&icons::BACK)
        .content(title_content("Title", cx))
        .on_back_any(record_back(cx, "Custom icon"))
        .build(cx)
}

fn build_no_icon(cx: &UiCtx) -> El {
    PageHeader::new()
        .key("ph-no-icon")
        .no_icon()
        .content(title_content("Title", cx))
        .on_back_any(record_back(cx, "No icon"))
        .build(cx)
}

fn build_breadcrumb(cx: &UiCtx) -> El {
    PageHeader::new()
        .key("ph-breadcrumb")
        .breadcrumb(breadcrumb_trail("ph-bc", cx))
        .content(title_content("Title", cx))
        .on_back_any(record_back(cx, "Breadcrumb"))
        .build(cx)
}

fn build_additional_sections(cx: &UiCtx) -> El {
    PageHeader::new()
        .key("ph-additional")
        .no_icon()
        .content(rich_content(cx))
        .extra(extra_actions("additional", cx))
        .on_back_any(record_back(cx, "Additional"))
        .build(cx)
}

fn build_main_content(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let body = col().w_full().min_w(0.0).pt(16.0).child(
        text(
            "Your additional content can be added with the main slot. You may put as much content as you want here.",
        )
        .w_full()
        .min_w(0.0)
        .font(TextStyle::new(theme.font_size_small, 600.0).lh(theme.line_height_base))
        .color(theme.text_color_primary)
        .wrap(),
    );

    PageHeader::new()
        .key("ph-main-content")
        .content(title_content("Title", cx))
        .main(body)
        .on_back_any(record_back(cx, "Main content"))
        .build(cx)
}

fn build_complete(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let desc_item = |label: &str, value: El| {
        row()
            .min_w(160.0)
            .grow(1.0)
            .gap(8.0)
            .center_y()
            .child(
                text(format!("{label}:"))
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary),
            )
            .child(value)
    };
    let val_text = |v: &str| {
        text(v.to_owned())
            .grow(1.0)
            .min_w(0.0)
            .font(theme.font_extra_small())
            .color(theme.text_color_primary)
            .wrap()
    };

    const COMPLETE_PROSE: &str = "Element Plus team uses weekly release strategy under normal circumstance, but critical bug fixes would require hotfix so the actual release number could be more than 1 per week.";
    let mut prose_spans = Vec::with_capacity(2);
    if let Some(pos) = COMPLETE_PROSE.find("weekly") {
        prose_spans.push(Span::new(pos, pos + "weekly".len()).bold());
    }
    if let Some(pos) = COMPLETE_PROSE.find("could be") {
        prose_spans.push(Span::new(pos, pos + "could be".len()).bold());
    }

    let main_body = col()
        .w_full()
        .min_w(0.0)
        .pt(16.0)
        .gap(16.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(12.0)
                .child(
                    row()
                        .w_full()
                        .min_w(0.0)
                        .flex_wrap()
                        .gap(12.0)
                        .child(desc_item("Username", val_text("kooriookami")))
                        .child(desc_item("Telephone", val_text("18100000000")))
                        .child(desc_item("Place", val_text("Suzhou"))),
                )
                .child(
                    row()
                        .w_full()
                        .min_w(0.0)
                        .flex_wrap()
                        .gap(12.0)
                        .child(
                            row()
                                .w_fit()
                                .min_w(140.0)
                                .shrink_by(0.0)
                                .gap(8.0)
                                .center_y()
                                .child(
                                    text("Remarks:")
                                        .font(theme.font_extra_small())
                                        .color(theme.text_color_secondary),
                                )
                                .child(pill_badge(
                                    "School",
                                    theme.primary.light_9,
                                    theme.primary.base,
                                    Some(theme.primary.light_5),
                                    cx,
                                )),
                        )
                        .child(
                            row()
                                .grow(3.0)
                                .min_w(0.0)
                                .gap(8.0)
                                .center_y()
                                .child(
                                    text("Address:")
                                        .font(theme.font_extra_small())
                                        .color(theme.text_color_secondary),
                                )
                                .child(val_text(
                                    "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
                                )),
                        ),
                ),
        )
        .child(
            rich(COMPLETE_PROSE, prose_spans)
                .w_full()
                .min_w(0.0)
                .font(theme.font_sm())
                .color(theme.text_color_regular)
                .wrap(),
        );

    PageHeader::new()
        .key("ph-complete")
        .breadcrumb(breadcrumb_trail("ph-complete-bc", cx))
        .content(rich_content(cx))
        .extra(extra_actions("complete", cx))
        .main(main_body)
        .on_back_any(record_back(cx, "Complete"))
        .build(cx)
}

const PAGE_HEADER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "icon", desc: "Icon component rendered on the back button", ty: "Option<IconSource>", default: "ARROW_LEFT" },
    ApiRow { name: "no_icon", desc: "Hide the leading icon (matches icon=\"\" in Element Plus)", ty: "fn(self)", default: "-" },
    ApiRow { name: "title", desc: "Back button label; falls back lazily to cx.locale().page_header.title", ty: "Option<String>", default: "Back / 返回" },
    ApiRow { name: "content", desc: "Header content slot rendered after the vertical divider", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "extra", desc: "Right-aligned operation slot in the header row", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "breadcrumb", desc: "Optional breadcrumb element rendered above the header row", ty: "Option<El>", default: "None" },
    ApiRow { name: "main", desc: "Optional main section rendered below the header with a 1px top border", ty: "Option<El>", default: "None" },
    ApiRow { name: "on_back", desc: "Callback triggered when the back button is clicked or activated via keyboard", ty: "Fn(&mut S)", default: "-" },
    ApiRow { name: "on_back_any", desc: "State-erased callback triggered on back button press", ty: "Fn(&mut Tx)", default: "-" },
];
