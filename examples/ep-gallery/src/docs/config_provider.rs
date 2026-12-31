//! Interactive Element Plus `2.14.10` `ConfigProvider` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/config-provider/{usage,button}.vue` plus live nested
//! Dark/Light, `en-US`/`zh-CN`, `ComponentSize`, and `DensityProfile::IdeDense` subtree demos.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::configuration::ConfigProvider as ConfigProviderWidget;
use element_plus_rune::locale::ElLocale;
use element_plus_rune::prelude::*;
use element_plus_rune::theme::DensityProfile;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::{GalleryState, PrimaryPreset};

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过 ConfigProvider 为任意子树独立覆盖明暗主题、主色种子、语言包、组件尺寸与高密度布局。"
    } else {
        "Override dark/light mode, primary seed color, locale pack, component size, and density profile for any nested subtree without mutating the parent context."
    };

    col()
        .key("ep-doc-config-provider")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "cfg-demo-usage",
            if is_zh { "子树国际化 (usage)" } else { "Scoped Locale" },
            "Switch between `zh-CN` and `en-US` inside a nested `ConfigProvider` while parent chrome stays unchanged.",
            build_usage(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-theme",
            if is_zh { "嵌套明暗与主色" } else { "Nested Theme & Primary Seed" },
            "Toggle Dark/Light mode and seed color exclusively for the inner preview card.",
            build_theme(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-size-density",
            if is_zh { "尺寸与桌面密度" } else { "Size & DensityProfile" },
            "Compare `Large (40px)` / `Default (32px)` / `Small (24px)` and `Standard` / `Compact` / `DesktopCompact` / `IdeDense (24px)`.",
            build_size_density(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-button-config",
            if is_zh { "按钮配置 (button)" } else { "Scoped Button Config" },
            "Interactive toggles mirroring Element Plus `config-provider/button.vue`.",
            build_button_config(s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "ConfigProvider 属性" } else { "ConfigProvider Attributes" },
            CONFIG_PROVIDER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "usage" => build_usage(s, cx),
        "theme" => build_theme(s, cx),
        "size-density" => build_size_density(s, cx),
        "button-config" => build_button_config(s, cx),
        _ => return None,
    })
}

fn build_usage(s: &GalleryState, cx: &UiCtx) -> El {
    let scoped_locale = if s.cfg_zh {
        ElLocale::zh_cn()
    } else {
        ElLocale::en_us()
    };
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Switch Language")
                        .key("cfg-switch-lang")
                        .primary()
                        .on_press(|st: &mut GalleryState| st.cfg_zh = !st.cfg_zh)
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("Parent: {}", cx.locale().lang_tag()),
                    cx.theme().fill_color_light,
                    cx.theme().text_color_regular,
                    Some(cx.theme().border_color_lighter),
                    cx,
                )),
        )
        .child(
            ConfigProviderWidget::new()
                .locale(scoped_locale)
                .child(|scx| {
                    let t = scx.theme();
                    let loc = scx.locale();
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(10.0)
                        .radius(t.border_radius_base)
                        .fill(t.fill_color_light)
                        .border(1.0, t.border_color_lighter)
                        .child(
                            row()
                                .flex_wrap()
                                .gap(8.0)
                                .center_y()
                                .child(pill_badge(
                                    &format!("Scoped: {}", loc.lang_tag()),
                                    t.primary.light_9,
                                    t.primary.base,
                                    Some(t.primary.light_5),
                                    scx,
                                ))
                                .child(
                                    text(format!("first_day_of_week = {}", loc.datepicker.first_day_of_week))
                                        .font(t.font_tabular(t.font_size_small))
                                        .color(t.text_color_secondary),
                                ),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(16.0)
                                .child(
                                    text(format!("Empty: {}", loc.table.empty_text))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Confirm: {}", loc.messagebox.confirm))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Cancel: {}", loc.messagebox.cancel))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Pagination: {}", loc.pagination.format_total(100)))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                ),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(8.0)
                                .child(Button::new(loc.messagebox.confirm.clone()).key("cfg-loc-ok").primary().build(scx))
                                .child(Button::new(loc.messagebox.cancel.clone()).key("cfg-loc-cancel").build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_theme(s: &GalleryState, cx: &UiCtx) -> El {
    let dark = s.cfg_nested_dark;
    let primary = s.cfg_primary;
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if dark { "Scoped: Dark" } else { "Scoped: Light" })
                        .key("cfg-theme-toggle")
                        .icon(if dark {
                            &element_plus_rune::icons::MOON
                        } else {
                            &element_plus_rune::icons::SUNNY
                        })
                        .on_press(|st: &mut GalleryState| st.cfg_nested_dark = !st.cfg_nested_dark)
                        .build(cx),
                )
                .children(PrimaryPreset::ALL.into_iter().map(|preset| {
                    let active = primary == preset;
                    Button::new(preset.short_hex())
                        .key(format!("cfg-seed-{}", preset.short_hex()))
                        .size(ComponentSize::Small)
                        .color(preset.color())
                        .plain(!active)
                        .on_press(move |st: &mut GalleryState| st.cfg_primary = preset)
                        .build(cx)
                })),
        )
        .child(
            ConfigProviderWidget::new()
                .dark(dark)
                .primary(primary.color())
                .child(move |scx| {
                    let t = scx.theme();
                    col()
                        .w_full()
                        .padding(18.0)
                        .gap(12.0)
                        .radius(t.border_radius_base)
                        .fill(t.bg_color)
                        .border(1.0, t.border_color)
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .center_y()
                                .child(
                                    text(if t.dark {
                                        "Nested Dark Surface (#141414)"
                                    } else {
                                        "Nested Light Surface (#FFFFFF)"
                                    })
                                    .font(t.font_strong())
                                    .color(t.text_color_primary),
                                )
                                .child(pill_badge(
                                    &element_plus_rune::to_hex(t.primary.base),
                                    t.primary.light_9,
                                    t.primary.base,
                                    Some(t.primary.light_5),
                                    scx,
                                )),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .child(Button::new("Primary").key("cfg-inner-pri").primary().build(scx))
                                .child(Button::new("Plain").key("cfg-inner-plain").primary().plain(true).build(scx))
                                .child(Button::new("Default").key("cfg-inner-def").build(scx))
                                .child(Button::new("Disabled").key("cfg-inner-dis").primary().disabled(true).build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_size_density(s: &GalleryState, cx: &UiCtx) -> El {
    let sizes = [
        (ComponentSize::Large, "Large"),
        (ComponentSize::Default, "Default"),
        (ComponentSize::Small, "Small"),
    ];
    let densities = [
        (DensityProfile::Standard, "Standard"),
        (DensityProfile::Compact, "Compact"),
        (DensityProfile::DesktopCompact, "DesktopCompact"),
        (DensityProfile::IdeDense, "IdeDense"),
    ];
    let sz = s.cfg_size;
    let dens = s.cfg_density;

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(text("Size:").font(cx.theme().font_sm()).color(cx.theme().text_color_secondary))
                .children(sizes.into_iter().map(|(val, lbl)| {
                    Button::new(lbl)
                        .key(format!("cfg-sz-{lbl}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(sz != val)
                        .on_press(move |st: &mut GalleryState| st.cfg_size = val)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text("Density:")
                        .font(cx.theme().font_sm())
                        .color(cx.theme().text_color_secondary),
                )
                .children(densities.into_iter().map(|(val, lbl)| {
                    Button::new(lbl)
                        .key(format!("cfg-dens-{lbl}"))
                        .size(ComponentSize::Small)
                        .success()
                        .plain(dens != val)
                        .on_press(move |st: &mut GalleryState| st.cfg_density = val)
                        .build(cx)
                })),
        )
        .child(
            ConfigProviderWidget::new()
                .size(sz)
                .density(dens)
                .child(|scx| {
                    let t = scx.theme();
                    let active_h = t.size_height(t.component_size);
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(10.0)
                        .radius(t.border_radius_base)
                        .fill(t.fill_color_light)
                        .border(1.0, t.border_color_lighter)
                        .child(
                            text(format!(
                                "control_height = {:.0}px · font_size = {:.0}px · border_radius = {:.0}px · active_height = {:.0}px",
                                t.control_height, t.font_size_base, t.border_radius_base, active_h
                            ))
                            .font(t.font_tabular(t.font_size_small))
                            .color(t.text_color_regular)
                            .selectable(true),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .center_y()
                                .child(Button::new("Scoped Primary").key("cfg-sd-pri").primary().build(scx))
                                .child(Button::new("Scoped Default").key("cfg-sd-def").build(scx))
                                .child(Button::new("Scoped Round").key("cfg-sd-rnd").round(true).build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_button_config(s: &GalleryState, cx: &UiCtx) -> El {
    let types = [
        ButtonType::Default,
        ButtonType::Primary,
        ButtonType::Success,
        ButtonType::Warning,
        ButtonType::Danger,
    ];
    let active_ty = types[s.cfg_btn_type % types.len()];

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(toggle_btn("autoInsertSpace", s.cfg_auto_insert_space, |st| st.cfg_auto_insert_space = !st.cfg_auto_insert_space, cx))
                .child(toggle_btn("plain", s.cfg_plain, |st| st.cfg_plain = !st.cfg_plain, cx))
                .child(toggle_btn("round", s.cfg_round, |st| st.cfg_round = !st.cfg_round, cx))
                .child(toggle_btn("text", s.cfg_text, |st| st.cfg_text = !st.cfg_text, cx))
                .child(toggle_btn("dashed", s.cfg_dashed, |st| st.cfg_dashed = !st.cfg_dashed, cx))
                .child(
                    Button::new("Cycle Type")
                        .key("cfg-btn-cycle-type")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.cfg_btn_type = (st.cfg_btn_type + 1) % 5)
                        .build(cx),
                ),
        )
        .child(
            row().pt(4.0).child(
                Button::new("中文")
                    .key("cfg-btn-preview")
                    .button_type(active_ty)
                    .auto_insert_space(s.cfg_auto_insert_space)
                    .plain(s.cfg_plain)
                    .round(s.cfg_round)
                    .text(s.cfg_text)
                    .dashed(s.cfg_dashed)
                    .build(cx),
            ),
        )
}

fn toggle_btn(label: &str, active: bool, on_toggle: fn(&mut GalleryState), cx: &UiCtx) -> El {
    Button::new(format!("{}: {}", label, if active { "ON" } else { "OFF" }))
        .key(format!("cfg-tog-{label}"))
        .size(ComponentSize::Small)
        .primary()
        .plain(!active)
        .on_press(on_toggle)
        .build(cx)
}

const CONFIG_PROVIDER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "dark", desc: "Override light/dark mode for subtree", ty: "bool", default: "inherit" },
    ApiRow { name: "primary", desc: "Override primary seed color", ty: "Color", default: "inherit" },
    ApiRow { name: "size", desc: "Override default ComponentSize", ty: "ComponentSize", default: "inherit" },
    ApiRow { name: "density", desc: "Override desktop DensityProfile", ty: "DensityProfile", default: "inherit" },
    ApiRow { name: "locale", desc: "Override active ElLocale pack", ty: "ElLocale", default: "inherit" },
    ApiRow { name: "motion", desc: "Enable/disable subtree transitions", ty: "bool", default: "inherit" },
    ApiRow { name: "border_radius", desc: "Override base corner radius", ty: "f32", default: "inherit" },
    ApiRow { name: "font_size", desc: "Override base font size", ty: "f32", default: "inherit" },
    ApiRow { name: "register_token", desc: "Pre-derive CustomToken on scoped theme", ty: "fn()", default: "-" },
];
