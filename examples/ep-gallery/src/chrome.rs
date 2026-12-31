//! Responsive `Element Plus Rune` shell chrome: top toolbar, primary swatches,
//! size/density/locale toggles, collapsible sidebar, and `< 768px` mobile navigation Drawer.

use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use element_plus_rune::theme::DensityProfile;
use rune::{Anim, Cursor, El, ScrollSpec, col, el, row, text};

use crate::routes::{COMPONENT_CATEGORIES, count_in_category, routes_in_category};
use crate::state::{GalleryChromeTokens, GalleryShellLocale, GalleryState, PrimaryPreset};

pub const HEADER_HEIGHT: f32 = 56.0;
pub const SIDER_WIDTH_LG: f32 = 248.0;
pub const SIDER_WIDTH_SM: f32 = 216.0;

/// Renders the `56px` branded header bar with responsive toolbar controls.
pub fn render_header(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let tok = cx.theme_ext::<GalleryChromeTokens>();
    let scr = theme.screens();
    let is_mobile = scr.is_mobile();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let show_swatches = scr.width >= 720.0;
    let show_brand_version = scr.width >= 520.0;
    let show_density_badge = scr.width >= 600.0;

    let mut left = row()
        .center_y()
        .gap(if is_mobile { 6.0 } else { 10.0 })
        .shrink_by(0.0);

    if is_mobile {
        left = left.child(
            Button::icon_only(&icons::MENU)
                .key("ep-mobile-menu-btn")
                .text(true)
                .size(ComponentSize::Small)
                .tooltip(loc.mobile_nav_title)
                .on_press(|st: &mut GalleryState| st.mobile_nav_open = !st.mobile_nav_open)
                .build(cx),
        );
    }

    let mut brand = row()
        .key("ep-brand-home")
        .role("button")
        .label(crate::APP_BRAND)
        .center_y()
        .gap(8.0)
        .px(4.0)
        .py(4.0)
        .radius(theme.border_radius_base)
        .hover_fill(theme.fill_color_light)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(|st: &mut GalleryState| st.open_route("overview"))
        .child(
            ElIcon::new(&icons::ELEMENT_PLUS)
                .size(22.0)
                .color(theme.primary.base)
                .build(cx),
        )
        .child(
            text(crate::APP_BRAND)
                .font(rune::TextStyle::new(if is_mobile { 14.0 } else { 16.0 }, 600.0).lh(22.0))
                .color(theme.text_color_primary),
        );
    if show_brand_version {
        brand = brand.child(
            row()
                .px(6.0)
                .py(2.0)
                .radius(theme.border_radius_base)
                .fill(theme.primary.light_9)
                .border(1.0, theme.primary.light_7)
                .child(
                    text(crate::APP_VERSION_TAG)
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.primary.base),
                ),
        );
    }
    left = left.child(brand);

    let mut right = row()
        .center_y()
        .gap(if is_mobile { 4.0 } else { 8.0 })
        .shrink_by(0.0);

    if show_swatches {
        right = right.child(render_swatches(s, cx));
    }

    let size_short = match s.size {
        ComponentSize::Large => "L",
        ComponentSize::Default => "D",
        ComponentSize::Small => "S",
    };
    right = right.child(
        Button::new(format!("Size:{size_short}"))
            .key("ep-hdr-size-btn")
            .size(ComponentSize::Small)
            .plain(true)
            .tooltip(if is_zh { "切换组件尺寸" } else { "Cycle ComponentSize" })
            .on_press(|st: &mut GalleryState| st.cycle_size())
            .build(cx),
    );

    if show_density_badge {
        right = right.child(
            Button::new(tok.density_short)
                .key("ep-hdr-density-btn")
                .size(ComponentSize::Small)
                .plain(true)
                .tooltip(tok.density_label)
                .on_press(|st: &mut GalleryState| st.cycle_density())
                .build(cx),
        );
    }

    right = right
        .child(
            Button::new(if is_zh { "中文" } else { "EN" })
                .key("ep-hdr-locale-btn")
                .size(ComponentSize::Small)
                .plain(true)
                .tooltip(if is_zh { "切换为 English" } else { "Switch to 简体中文" })
                .on_press(|st: &mut GalleryState| st.toggle_locale())
                .build(cx),
        )
        .child(
            Button::icon_only(if s.dark { &icons::MOON } else { &icons::SUNNY })
                .key("ep-hdr-theme-btn")
                .size(ComponentSize::Small)
                .tooltip(if s.dark { loc.light_label } else { loc.dark_label })
                .on_press(|st: &mut GalleryState| st.toggle_dark())
                .build(cx),
        );

    row()
        .key("ep-header")
        .w_full()
        .h(HEADER_HEIGHT)
        .px(if is_mobile { 10.0 } else { 18.0 })
        .justify_between()
        .center_y()
        .gap(8.0)
        .fill(theme.bg_color)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(left)
        .child(right)
}

/// Anti-aliased concentric borderless primary color swatches (never uses circular `.border(...)`).
pub fn render_swatches(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .key("ep-hdr-swatches")
        .center_y()
        .gap(6.0)
        .px(4.0)
        .children(PrimaryPreset::ALL.into_iter().map(|preset| {
            let active = s.preset == preset;
            let fill_c = preset.color();
            let ring_bg = theme.bg_color;
            let inner = if active {
                el().size(14.0, 14.0)
                    .radius(7.0)
                    .fill(ring_bg)
                    .center()
                    .child(el().size(10.0, 10.0).radius(5.0).fill(fill_c))
            } else {
                el().size(14.0, 14.0).radius(7.0).fill(fill_c)
            };
            el().key(format!("ep-swatch-{}", preset.short_hex()))
                .role("button")
                .label(preset.label())
                .size(18.0, 18.0)
                .radius(9.0)
                .fill(if active { fill_c } else { rune::Color::TRANSPARENT })
                .center()
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .help(preset.label())
                .on_press(move |st: &mut GalleryState| st.preset = preset)
                .child(inner)
        }))
}

/// Renders the inline scrollable left sidebar for viewports `>= 768px`.
pub fn render_sider(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let width = if theme.screens().lg {
        SIDER_WIDTH_LG
    } else {
        SIDER_WIDTH_SM
    };
    col()
        .key("ep-sider")
        .w(width)
        .h_full()
        .min_h(0.0)
        .shrink_by(0.0)
        .fill(theme.bg_color)
        .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter)
        .child(
            col()
                .key("ep-sider-scroll")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(10.0)
                .py(12.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(render_nav_list(s, cx)),
        )
}

/// Pushes the collapsible `< 768px` navigation Drawer onto `cx`'s modal overlay tier.
pub fn push_mobile_drawer(s: &GalleryState, cx: &UiCtx) {
    if !s.mobile_nav_open {
        return;
    }
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let tok = cx.theme_ext::<GalleryChromeTokens>();
    let drawer_w = (theme.screens().width * 0.82).clamp(240.0, 310.0);

    let panel = theme.apply_shadow(
        col()
            .key("ep-mobile-drawer-panel")
            .w(drawer_w)
            .h_full()
            .fill(theme.bg_color_overlay)
            .border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color_lighter)
            .hit()
            .on_press(rune::TxHandler::from_erased(|_, tx| tx.live_only())),
        &theme.box_shadow_dark,
    )
        .child(
            row()
                .w_full()
                .h(HEADER_HEIGHT)
                .px(14.0)
                .justify_between()
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(
                    text(loc.mobile_nav_title)
                        .font(theme.font_strong())
                        .color(theme.text_color_primary),
                )
                .child(
                    Button::icon_only(&icons::CLOSE)
                        .key("ep-mobile-drawer-close")
                        .text(true)
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.mobile_nav_open = false)
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(render_swatches(s, cx))
                .child(
                    row()
                        .flex_wrap()
                        .gap(6.0)
                        .child(
                            Button::new(format!("Density: {}", tok.density_short))
                                .key("ep-drawer-density")
                                .size(ComponentSize::Small)
                                .plain(true)
                                .on_press(|st: &mut GalleryState| st.cycle_density())
                                .build(cx),
                        )
                        .child(
                            Button::new(match s.density {
                                DensityProfile::Standard => "Std",
                                DensityProfile::Compact => "Cmp",
                                DensityProfile::DesktopCompact => "DC",
                                DensityProfile::IdeDense => "IDE",
                            })
                            .key("ep-drawer-ide-toggle")
                            .size(ComponentSize::Small)
                            .primary()
                            .plain(s.density != DensityProfile::IdeDense)
                            .on_press(|st: &mut GalleryState| {
                                st.density = if st.density == DensityProfile::IdeDense {
                                    DensityProfile::Standard
                                } else {
                                    DensityProfile::IdeDense
                                };
                            })
                            .build(cx),
                        ),
                ),
        )
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .px(10.0)
                .py(10.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(render_nav_list(s, cx)),
        );

    let scrim = row()
        .key("ep-mobile-drawer-overlay")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(theme.overlay_color_light)
        .cursor(Cursor::Default)
        .frame_motion(if theme.motion {
            element_plus_rune::motion::slide_anim(theme)
        } else {
            Anim::INSTANT
        })
        .focus_return("ep-mobile-menu-btn")
        .on_press(|st: &mut GalleryState| st.mobile_nav_open = false)
        .on_escape_handler(rune::TxHandler::new(|st: &mut GalleryState, _| {
            st.mobile_nav_open = false;
        }))
        .child(panel);

    cx.push_modal(scrim);
}

fn render_nav_list(s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let mut list = col().w_full().min_w(0.0).gap(4.0);

    // Overview link
    list = list.child(nav_item(
        &crate::routes::ALL_ROUTES[0],
        if is_zh { "总览 Overview" } else { "Overview" },
        s.active_route == "overview",
        cx,
    ));

    // All 7 official categories (82 pages)
    for &cat in COMPONENT_CATEGORIES {
        let count = count_in_category(cat);
        list = list.child(
            row()
                .w_full()
                .pt(14.0)
                .pb(4.0)
                .px(10.0)
                .justify_between()
                .center_y()
                .child(
                    text(cat.label(is_zh))
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary),
                )
                .child(
                    text(format!("{count}"))
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.text_color_placeholder),
                ),
        );
        for route in routes_in_category(cat) {
            let label = if is_zh {
                format!("{} {}", route.en, route.zh)
            } else {
                route.en.to_owned()
            };
            list = list.child(nav_item(
                route,
                &label,
                s.active_route == route.slug,
                cx,
            ));
        }
    }

    list
}

fn nav_item(route: &crate::routes::RouteMeta, label: &str, active: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let slug = route.slug;
    let wave = route.wave;
    let is_live = route.is_live();
    let bg = if active {
        theme.primary.light_9
    } else {
        rune::Color::TRANSPARENT
    };
    let fg = if active {
        theme.primary.base
    } else if is_live {
        theme.text_color_primary
    } else {
        theme.text_color_regular
    };

    row()
        .key(format!("ep-sider-item-{slug}"))
        .role("button")
        .label(label.to_owned())
        .w_full()
        .min_w(0.0)
        .h(32.0)
        .px(10.0)
        .justify_between()
        .center_y()
        .gap(6.0)
        .radius(theme.border_radius_base)
        .fill(bg)
        .hover_fill(if active {
            theme.primary.light_9
        } else {
            theme.fill_color_light
        })
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .on_press(move |st: &mut GalleryState| st.open_route(slug))
        .child(
            text(label.to_owned())
                .font(if active {
                    theme.font_strong()
                } else {
                    theme.font_sm()
                })
                .color(fg)
                .truncate()
                .shrink_by(0.0)
                .grow(1.0)
                .min_w(0.0),
        )
        .child(
            text(if is_live { "●" } else { wave.label() })
                .font(theme.font_extra_small())
                .color(if is_live {
                    theme.success.base
                } else {
                    theme.text_color_placeholder
                }),
        )
}
