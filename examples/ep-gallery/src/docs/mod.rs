//! Documentation pages and shared doc chrome helpers for `ep-gallery`.

pub mod button;
pub mod config_provider;
pub mod icon;
pub mod overview;

use element_plus_rune::basic::Button;
use element_plus_rune::prelude::*;
use rune::{El, Family, TextStyle, col, el, row, text};

use crate::routes::{RouteMeta, find_route};
use crate::state::{GalleryShellLocale, GalleryState};

/// Static list of Wave 0 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE0_DEMOS: &[(&str, &str, &str)] = &[
    // Button (10 official Element Plus 2.14.10 examples)
    ("button", "basic", "Basic usage"),
    ("button", "disabled", "Disabled state"),
    ("button", "link", "Link button"),
    ("button", "text", "Text button"),
    ("button", "icon", "Icon button"),
    ("button", "group", "Button Group"),
    ("button", "loading", "Loading button"),
    ("button", "size", "Sizes"),
    ("button", "tag", "Tag & autoInsertSpace"),
    ("button", "custom", "Custom Color"),
    // Icon
    ("icon", "usage", "Icon sizing & spin"),
    ("icon", "catalog", "Searchable icon catalog"),
    // ConfigProvider
    ("config-provider", "usage", "Scoped Locale"),
    ("config-provider", "theme", "Nested Theme & Primary Seed"),
    ("config-provider", "size-density", "Size & DensityProfile"),
    ("config-provider", "button-config", "Scoped Button Config"),
];

/// Returns all `(slug, id, title)` demo descriptors.
pub fn collect_all_demos() -> Vec<(String, String, String)> {
    WAVE0_DEMOS
        .iter()
        .map(|&(slug, id, title)| (slug.to_owned(), id.to_owned(), title.to_owned()))
        .collect()
}

/// Finds the component slug owning `target_id` without rendering any widget tree.
pub fn find_demo_slug(target_id: &str) -> Option<String> {
    if let Some((slug, _)) = target_id.split_once('/') {
        return find_route(slug).map(|r| r.slug.to_owned());
    }
    WAVE0_DEMOS
        .iter()
        .find(|&&(_, id, _)| id.eq_ignore_ascii_case(target_id))
        .map(|&(slug, _, _)| slug.to_owned())
}

/// Dispatches the active route to its interactive Wave 0 page or scheduled roadmap status card.
pub fn render_route(s: &GalleryState, cx: &UiCtx) -> El {
    let route = find_route(&s.active_route).unwrap_or(&crate::routes::ALL_ROUTES[0]);
    if let Some(target_id) = s.isolate_demo.as_deref() {
        return render_isolated_demo(route, target_id, s, cx);
    }
    match route.slug {
        "overview" => overview::render(s, cx),
        "button" => button::render(route, s, cx),
        "icon" => icon::render(route, s, cx),
        "config-provider" => config_provider::render(route, s, cx),
        _ => render_planned_page(route, cx),
    }
}

fn render_isolated_demo(route: &RouteMeta, demo_id: &str, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let content = match route.slug {
        "button" => button::render_demo(demo_id, s, cx),
        "icon" => icon::render_demo(demo_id, s, cx),
        "config-provider" => config_provider::render_demo(demo_id, s, cx),
        _ => None,
    }
    .unwrap_or_else(|| render_planned_page(route, cx));

    col()
        .key("parity-root")
        .w_full()
        .min_w(0.0)
        .padding(20.0)
        .fill(theme.bg_color)
        .child(content)
}

/// Reusable selectable documentation header for component pages.
pub fn doc_header(route: &RouteMeta, subtitle: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let title = if is_zh {
        format!("{} {}", route.en, route.zh)
    } else {
        route.en.to_owned()
    };
    let mut badges = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            route.category.label(is_zh),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            route.wave.label(),
            if route.wave.is_available() {
                theme.success.light_9
            } else {
                theme.info.light_9
            },
            if route.wave.is_available() {
                theme.success.base
            } else {
                theme.info.base
            },
            Some(if route.wave.is_available() {
                theme.success.light_5
            } else {
                theme.info.light_5
            }),
            cx,
        ));
    if let Some(since) = route.since {
        badges = badges.child(pill_badge(
            &format!("EP {since}+"),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));
    }

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(title)
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(badges),
        )
        .child(
            text(subtitle.to_owned())
                .w_full()
                .min_w(0.0)
                .font(theme.font_base())
                .color(theme.text_color_regular)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
}

/// Reusable compact pill badge (non-clickable indicator).
pub fn pill_badge(
    label: &str,
    bg: rune::Color,
    fg: rune::Color,
    border: Option<rune::Color>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let mut node = row()
        .w_fit()
        .h(22.0)
        .px(8.0)
        .center()
        .radius(theme.border_radius_base)
        .fill(bg)
        .child(
            text(label.to_owned())
                .font(theme.font_extra_small())
                .color(fg),
        );
    if let Some(bc) = border {
        node = node.border(1.0, bc);
    }
    node
}

/// Standard Element Plus documentation demo card (`4px` radius, `1px` `border_color_lighter`).
pub fn demo_card(key: &str, title: &str, description: &str, body: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    col()
        .key(key.to_owned())
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(4.0)
                .selection_group(true)
                .child(
                    text(title.to_owned())
                        .font(theme.heading(4))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text(description.to_owned())
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(if theme.screens().is_mobile() { 14.0 } else { 20.0 })
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .child(body),
        )
}

/// Selectable API table row `(name, description, type_expr, default_val)`.
pub struct ApiRow {
    pub name: &'static str,
    pub desc: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
}

/// Selectable Element Plus API table matching official doc table styling.
pub fn api_table(title: &str, rows: &[ApiRow], cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let headers = if is_zh {
        ["属性名", "说明", "类型", "默认值"]
    } else {
        ["Name", "Description", "Type", "Default"]
    };
    let cell_style = theme.font_sm();
    let code_style = TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono);

    let header_row = row()
        .w_full()
        .min_w(520.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(120.0).shrink_by(0.0).child(
                text(headers[0])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(160.0).child(
                text(headers[1])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(140.0).shrink_by(0.0).child(
                text(headers[2])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(84.0).shrink_by(0.0).child(
                text(headers[3])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let body_rows = rows.iter().enumerate().map(|(i, r)| {
        row()
            .key(format!("api-row-{i}"))
            .w_full()
            .min_w(520.0)
            .py(10.0)
            .px(12.0)
            .gap(12.0)
            .fill(theme.bg_color)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(120.0).shrink_by(0.0).child(
                    text(r.name)
                        .font(code_style)
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(160.0).child(
                    text(r.desc)
                        .w_full()
                        .min_w(0.0)
                        .font(cell_style)
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(140.0).shrink_by(0.0).child(
                    text(r.ty)
                        .w_full()
                        .min_w(0.0)
                        .font(code_style)
                        .color(theme.primary.base)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(84.0).shrink_by(0.0).child(
                    text(r.default)
                        .font(code_style)
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
    });

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            text(title.to_owned())
                .font(theme.heading(3))
                .color(theme.text_color_primary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .clip_x()
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter)
                .child(header_row)
                .children(body_rows),
        )
}

/// Clean status card rendered for scheduled Wave 1–5 routes (zero dead links).
pub fn render_planned_page(route: &RouteMeta, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    let subtitle = if is_zh {
        format!(
            "分类：{} · 路径：/{} · 计划波次：{}",
            route.category.label(true),
            route.slug,
            route.wave.label()
        )
    } else {
        format!(
            "Category: {} · Route: /{} · Scheduled: {}",
            route.category.label(false),
            route.slug,
            route.wave.label()
        )
    };

    col()
        .key(format!("ep-planned-{}", route.slug))
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, &subtitle, cx))
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(24.0)
                .gap(14.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .child(
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(
                            ElIcon::new(&element_plus_rune::icons::CLOCK)
                                .size(22.0)
                                .color(theme.info.base)
                                .build(cx),
                        )
                        .child(
                            text(loc.planned_title)
                                .font(theme.heading(4))
                                .color(theme.text_color_primary)
                                .selectable(true)
                                .selection_color(sel_tint),
                        ),
                )
                .child(
                    text(loc.planned_hint)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_base())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(pill_badge(
                            &format!("{} · {}", route.wave.label(), route.wave.status_text(is_zh)),
                            theme.info.light_9,
                            theme.info.base,
                            Some(theme.info.light_5),
                            cx,
                        ))
                        .child(pill_badge(
                            &format!("/{}", route.slug),
                            theme.fill_color_light,
                            theme.text_color_secondary,
                            Some(theme.border_color_lighter),
                            cx,
                        )),
                )
                .child(
                    row().pt(4.0).child(
                        Button::new(loc.back_to_overview)
                            .key("ep-planned-back-btn")
                            .primary()
                            .plain(true)
                            .icon(&element_plus_rune::icons::ARROW_LEFT)
                            .on_press(|st: &mut GalleryState| st.open_route("overview"))
                            .build(cx),
                    ),
                ),
        )
}

/// Shared clean single-line search bar field built with canonical `rune::text_input`.
pub fn search_field<F>(
    key: &str,
    edit: &rune::TextEdit,
    placeholder: &str,
    on_edit: F,
    on_clear: fn(&mut GalleryState),
    cx: &UiCtx,
) -> El
where
    F: Fn(&mut GalleryState) -> &mut rune::TextEdit + 'static,
{
    let theme = cx.theme();
    let has_text = !edit.text.is_empty();
    let mut bar = row()
        .key(format!("{key}/wrap"))
        .w_full()
        .min_w(0.0)
        .h(theme.control_height)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_blank)
        .border(1.0, theme.border_color)
        .child(
            ElIcon::new(&element_plus_rune::icons::SEARCH)
                .size(14.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        )
        .child(
            rune::text_input(edit, theme.font_base())
                .key(key.to_owned())
                .label(placeholder.to_owned())
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .align_y(rune::Align::Center)
                .color(theme.text_color_primary)
                .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                .placeholder(placeholder.to_owned(), theme.text_color_placeholder)
                .on_edit(on_edit),
        );

    if has_text {
        bar = bar.child(
            el().key(format!("{key}/clear"))
                .role("button")
                .label("Clear search")
                .size(20.0, 20.0)
                .center()
                .radius(10.0)
                .cursor(rune::Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .hover_fill(theme.fill_color)
                .on_press(on_clear)
                .child(
                    ElIcon::new(&element_plus_rune::icons::CIRCLE_CLOSE)
                        .size(14.0)
                        .color(theme.text_color_secondary)
                        .build(cx),
                ),
        );
    }
    bar
}
