//! Element Plus Rune Overview page showing all 7 categories and 82 component docs with live Wave status.

use element_plus_rune::prelude::*;
use rune::{Cursor, El, col, el, row, text};

use crate::docs::{pill_badge, search_field};
use crate::routes::{
    ALL_ROUTES, COMPONENT_CATEGORIES, available_route_count, count_in_category,
    routes_in_category,
};
use crate::state::{GalleryChromeTokens, GalleryShellLocale, GalleryState};

pub fn render(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let tok = cx.theme_ext::<GalleryChromeTokens>();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let query = s.overview_search.text.trim().to_ascii_lowercase();
    let is_mobile = theme.screens().is_mobile();

    let total_routes = ALL_ROUTES.len();
    let live_count = available_route_count();

    let hero = col()
        .key("ep-overview-hero")
        .w_full()
        .min_w(0.0)
        .padding(if is_mobile { 16.0 } else { 24.0 })
        .gap(12.0)
        .radius(theme.border_radius_base)
        .fill(tok.hero_tint)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(
                            ElIcon::new(&element_plus_rune::icons::ELEMENT_PLUS)
                                .size(28.0)
                                .color(theme.primary.base)
                                .build(cx),
                        )
                        .child(
                            text(crate::APP_BRAND)
                                .font(theme.heading(if is_mobile { 3 } else { 1 }))
                                .color(theme.text_color_primary)
                                .selectable(true)
                                .selection_color(sel_tint),
                        )
                        .child(pill_badge(
                            crate::APP_VERSION_TAG,
                            theme.primary.base,
                            theme.color_white,
                            None,
                            cx,
                        )),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(6.0)
                        .center_y()
                        .child(pill_badge(
                            tok.density_label,
                            theme.bg_color,
                            theme.text_color_regular,
                            Some(theme.border_color_lighter),
                            cx,
                        ))
                        .child(pill_badge(
                            cx.locale().lang_tag(),
                            theme.bg_color,
                            theme.text_color_regular,
                            Some(theme.border_color_lighter),
                            cx,
                        )),
                ),
        )
        .child(
            text(loc.overview_subtitle)
                .w_full()
                .min_w(0.0)
                .font(theme.font_md())
                .color(theme.text_color_regular)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(stat_chip(
                    if is_zh { "总路由" } else { "Total Routes" },
                    &format!("{total_routes}"),
                    theme.primary.base,
                    cx,
                ))
                .child(stat_chip(
                    if is_zh { "已上线" } else { "Live" },
                    &format!("{live_count}"),
                    theme.success.base,
                    cx,
                ))
                .child(stat_chip(
                    if is_zh { "待实现波次" } else { "Scheduled" },
                    &format!("{}", total_routes - live_count),
                    theme.info.base,
                    cx,
                ))
                .child(stat_chip(
                    if is_zh { "断点" } else { "Breakpoint" },
                    theme.breakpoint().as_str(),
                    theme.warning.base,
                    cx,
                )),
        );

    let search_bar = search_field(
        "ep-overview-search",
        &s.overview_search,
        loc.search_routes_placeholder,
        |st: &mut GalleryState| &mut st.overview_search,
        |st: &mut GalleryState| st.overview_search = rune::TextEdit::default(),
        cx,
    );

    let mut category_sections = col().w_full().min_w(0.0).gap(24.0);
    let mut matched_total = 0usize;
    for &cat in COMPONENT_CATEGORIES {
        let items: Vec<_> = routes_in_category(cat)
            .filter(|r| {
                query.is_empty()
                    || r.slug.to_ascii_lowercase().contains(&query)
                    || r.en.to_ascii_lowercase().contains(&query)
                    || r.zh.to_lowercase().contains(&query)
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        matched_total += items.len();
        let cat_count = count_in_category(cat);
        let cards = row()
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .gap(12.0)
            .children(items.into_iter().map(|route| {
                let slug = route.slug;
                let is_live = route.is_live();
                let wave_bg = if is_live {
                    theme.success.light_9
                } else {
                    theme.fill_color_light
                };
                let wave_fg = if is_live {
                    theme.success.base
                } else {
                    theme.text_color_secondary
                };
                let card_w = if is_mobile { 196.0 } else { 232.0 };
                col()
                    .key(format!("ep-ov-card-{slug}"))
                    .role("button")
                    .label(route.title(is_zh))
                    .w(card_w)
                    .min_w(if is_mobile { 160.0 } else { 228.0 })
                    .grow(1.0)
                    .max_w(if is_mobile { 480.0 } else { 290.0 })
                    .padding(14.0)
                    .gap(8.0)
                    .radius(theme.border_radius_base)
                    .fill(theme.bg_color)
                    .border(
                        1.0,
                        if is_live {
                            theme.primary.light_5
                        } else {
                            theme.border_color_lighter
                        },
                    )
                    .hover_fill(theme.fill_color_extra_light)
                    .cursor(Cursor::Pointer)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(move |st: &mut GalleryState| st.open_route(slug))
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(6.0)
                            .child(
                                text(route.en)
                                    .font(theme.font_strong())
                                    .color(theme.text_color_primary)
                                    .truncate()
                                    .shrink_by(0.0)
                                    .grow(1.0)
                                    .min_w(0.0),
                            )
                            .child(pill_badge(route.wave.label(), wave_bg, wave_fg, None, cx)),
                    )
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(6.0)
                            .child(
                                text(if is_zh { route.zh } else { route.slug })
                                    .font(theme.font_extra_small())
                                    .color(theme.text_color_secondary)
                                    .truncate()
                                    .min_w(0.0),
                            )
                            .child(
                                text(route.live_status_text(is_zh))
                                    .font(theme.font_extra_small())
                                    .color(if is_live {
                                        theme.success.base
                                    } else {
                                        theme.text_color_placeholder
                                    }),
                            ),
                    )
            }));

        category_sections = category_sections.child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(12.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .gap(8.0)
                        .child(
                            text(cat.label(is_zh))
                                .font(theme.heading(3))
                                .color(theme.text_color_primary)
                                .selectable(true)
                                .selection_color(sel_tint),
                        )
                        .child(pill_badge(
                            &format!("{cat_count}"),
                            theme.fill_color_light,
                            theme.text_color_secondary,
                            Some(theme.border_color_lighter),
                            cx,
                        )),
                )
                .child(cards),
        );
    }

    if matched_total == 0 {
        category_sections = category_sections.child(
            col()
                .w_full()
                .padding(32.0)
                .center()
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter)
                .child(
                    text(if is_zh {
                        "未找到匹配的组件"
                    } else {
                        "No matching components found"
                    })
                    .font(theme.font_base())
                    .color(theme.text_color_secondary),
                ),
        );
    }

    col()
        .key("ep-overview-page")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(hero)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(10.0)
                .child(
                    text(loc.wave_matrix_heading)
                        .font(theme.font_strong())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    el().w(if is_mobile { 260.0 } else { 320.0 })
                        .min_w(0.0)
                        .child(search_bar),
                ),
        )
        .child(category_sections)
}

fn stat_chip(label: &str, value: &str, accent: rune::Color, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .w_fit()
        .px(10.0)
        .py(6.0)
        .gap(8.0)
        .center_y()
        .radius(theme.border_radius_base)
        .fill(theme.bg_color)
        .border(1.0, theme.border_color_lighter)
        .child(
            text(value.to_owned())
                .font({
                    let mut st = theme.font_tabular(theme.font_size_base);
                    st.weight = 600.0;
                    st
                })
                .color(accent),
        )
        .child(
            text(label.to_owned())
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary),
        )
}
