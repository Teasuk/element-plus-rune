//! Official Element Plus SVG Icon catalog page (all 293 synced icons under `full-icons`).

use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge, search_field};
use crate::routes::RouteMeta;
use crate::state::{GalleryShellLocale, GalleryState};

struct IconEntry {
    name: &'static str,
    component: &'static str,
    icon: &'static rune::Icon,
}

fn available_icons() -> Vec<IconEntry> {
    icons::ALL_ICONS
        .iter()
        .map(|meta| IconEntry {
            name: meta.name,
            component: meta.component,
            icon: meta.icon,
        })
        .collect()
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "直接从 @element-plus/icons-svg v2.3.2 自动同步的 293 个官方矢量图标；点击任意图标即可通过 cx.host() 复制名称。"
    } else {
        "All 293 official vector icons synced directly from @element-plus/icons-svg v2.3.2. Click any icon tile to copy its name via cx.host()."
    };

    col()
        .key("ep-doc-icon")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "icon-demo-usage",
            if is_zh { "尺寸、颜色与旋转" } else { "Sizing, Color & Spin" },
            "Using `ElIcon` (`Icon` alias) with explicit pixel size, semantic colors, and motion-aware spin.",
            build_usage(cx),
            cx,
        ))
        .child(demo_card(
            "icon-demo-catalog",
            if is_zh { "官方图标集合" } else { "Official Icon Catalog" },
            "Search by kebab-case name (`arrow-down`) or PascalCase component (`ArrowDown`).",
            build_catalog(s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "ElIcon 属性" } else { "ElIcon Attributes" },
            ICON_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "usage" => build_usage(cx),
        "catalog" => build_catalog(s, cx),
        _ => return None,
    })
}

fn build_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(ElIcon::new(&icons::ELEMENT_PLUS).size(28.0).color(theme.primary.base).build(cx))
        .child(ElIcon::new(&icons::EDIT).size(22.0).color(theme.text_color_primary).build(cx))
        .child(ElIcon::new(&icons::SEARCH).size(20.0).color(theme.text_color_regular).build(cx))
        .child(ElIcon::new(&icons::SUCCESS_FILLED).size(20.0).color(theme.success.base).build(cx))
        .child(ElIcon::new(&icons::WARNING_FILLED).size(20.0).color(theme.warning.base).build(cx))
        .child(ElIcon::new(&icons::CIRCLE_CLOSE_FILLED).size(20.0).color(theme.danger.base).build(cx))
        .child(ElIcon::new(&icons::INFO_FILLED).size(20.0).color(theme.info.base).build(cx))
        .child(ElIcon::new(&icons::LOADING).size(20.0).color(theme.primary.base).spin(true).build(cx))
}

fn build_catalog(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let all = available_icons();
    let total = all.len();
    let q = s.icon_search.text.trim().to_ascii_lowercase();

    let filtered: Vec<IconEntry> = all
        .into_iter()
        .filter(|e| {
            q.is_empty()
                || e.name.to_ascii_lowercase().contains(&q)
                || e.component.to_ascii_lowercase().contains(&q)
        })
        .collect();
    let shown = filtered.len();

    let copy_status = match s.last_copied_icon.as_deref() {
        Some(name) => pill_badge(
            &format!("{} {} (#{})", loc.copied_prefix, name, s.icon_copy_count),
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        ),
        None => pill_badge(
            loc.click_to_copy,
            theme.fill_color_light,
            theme.text_color_secondary,
            Some(theme.border_color_lighter),
            cx,
        ),
    };

    let grid = row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(8.0)
        .children(filtered.into_iter().map(|entry| {
            let name = entry.name;
            let comp = entry.component;
            let is_copied = s.last_copied_icon.as_deref() == Some(comp);
            col()
                .key(format!("ep-icon-tile-{name}"))
                .role("button")
                .label(comp)
                .w(108.0)
                .h(84.0)
                .padding(8.0)
                .center()
                .gap(8.0)
                .radius(theme.border_radius_base)
                .fill(if is_copied {
                    theme.primary.light_9
                } else {
                    theme.bg_color
                })
                .border(
                    1.0,
                    if is_copied {
                        theme.primary.base
                    } else {
                        theme.border_color_lighter
                    },
                )
                .hover_fill(theme.fill_color_light)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(move |st: &mut GalleryState| st.copy_icon_name(comp))
                .child(
                    ElIcon::new(entry.icon)
                        .size(20.0)
                        .color(if is_copied {
                            theme.primary.base
                        } else {
                            theme.text_color_primary
                        })
                        .build(cx),
                )
                .child(
                    text(comp)
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular)
                        .truncate()
                        .max_w(92.0),
                )
        }));

    col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    rune::el()
                        .w(if theme.screens().is_mobile() { 260.0 } else { 340.0 })
                        .min_w(0.0)
                        .child(search_field(
                            "ep-icon-search",
                            &s.icon_search,
                            loc.search_icons_placeholder,
                            |st: &mut GalleryState| &mut st.icon_search,
                            |st: &mut GalleryState| st.icon_search = rune::TextEdit::default(),
                            cx,
                        )),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(pill_badge(
                            &format!("{shown} / {total}"),
                            theme.primary.light_9,
                            theme.primary.base,
                            Some(theme.primary.light_5),
                            cx,
                        ))
                        .child(copy_status),
                ),
        )
        .child(grid)
}

const ICON_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "source", desc: "Official icon static or custom IconSource", ty: "IconSource", default: "-" },
    ApiRow { name: "size", desc: "Rendered icon width and height in px", ty: "f32", default: "16.0" },
    ApiRow { name: "color", desc: "Monochrome tint override", ty: "Option<Color>", default: "inherit" },
    ApiRow { name: "spin", desc: "Rotate continuously when motion is enabled", ty: "Option<bool>", default: "auto" },
    ApiRow { name: "preserve_colors", desc: "Preserve native multicolor SVG fills", ty: "bool", default: "false" },
];
