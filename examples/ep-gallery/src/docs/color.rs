//! Interactive Element Plus `2.14.10` `Color` design tokens page.
//!
//! Mirrors `.ref/element-plus/docs/en-US/component/color.md` and
//! `.ref/element-plus/packages/theme-chalk/src/{common,dark}/var.scss`.

use std::rc::Rc;

use element_plus_rune::prelude::*;
use element_plus_rune::types::{contrast_ratio, to_hex};
use rune::{
    Anim, Color, Cursor, Curve, Easing, El, Family, TextStyle, TxHandler, col, el, row, text,
};

use crate::docs::{demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const COPIED_STORE_KEY: &str = "ep-color-copied";

#[derive(Clone, Debug, PartialEq, Eq)]
struct CopiedColor {
    token: String,
    hex: String,
    count: usize,
}

#[derive(Clone, Copy)]
struct NeutralSpec {
    label: &'static str,
    label_zh: &'static str,
    css_var: &'static str,
    field: &'static str,
    color: Color,
    light_note: &'static str,
    dark_note: &'static str,
}

struct RampSpec {
    slug: &'static str,
    title: &'static str,
    title_zh: &'static str,
    css_prefix: &'static str,
    field_name: &'static str,
    ramp: ElColorRamp,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let subtitle = if is_zh {
        "Element Plus 2.14.10 色彩体系，实时读取当前主题（主色种子与明暗模式）；点击任意色块即可通过 cx.host() 复制 Hex。"
    } else {
        "Element Plus 2.14.10 color system resolved live from the active theme (seed primary & dark mode). Click any swatch to copy its hex value via cx.host()."
    };

    col()
        .key("ep-doc-color")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(build_status_bar(cx))
        .child(demo_card(
            "color-demo-main",
            if is_zh { "主色 (Main Color)" } else { "Main Color" },
            if is_zh {
                "Primary 色阶随顶部主色预设与明暗模式实时计算：包含 base、dark-2 与 light-1..9。"
            } else {
                "Primary ramp computed live from `cx.theme().primary` with `base`, `dark-2`, and `light-1..9`. Switch seed color or dark mode in the toolbar to watch all shades update."
            },
            build_main_color(cx),
            cx,
        ))
        .child(demo_card(
            "color-demo-secondary",
            if is_zh { "辅助色 (Secondary Color)" } else { "Secondary Color" },
            if is_zh {
                "除主色外，用于表达成功、警告、危险与信息等语义场景的完整色阶。"
            } else {
                "Semantic scene palettes (`Success`, `Warning`, `Danger`, `Info`), each with interactive `dark-2`, `base`, and `light-1..9` copyable swatches."
            },
            build_secondary_colors(cx),
            cx,
        ))
        .child(demo_card(
            "color-demo-neutral",
            if is_zh { "中性色 (Neutral Color)" } else { "Neutral Color" },
            if is_zh {
                "用于文字、边框、填充与背景层级的中性色令牌，附带 WCAG 2.1 对比度参考。"
            } else {
                "Neutral tokens for text, border, fill, and background hierarchy with live hex values and WCAG 2.1 contrast ratios."
            },
            build_neutral_colors(cx),
            cx,
        ))
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .selection_group(true)
                .child(
                    text(if is_zh {
                        "色阶派生规则（var.scss）"
                    } else {
                        "Ramp Derivation Rules (var.scss)"
                    })
                    .font(theme.heading(3))
                    .color(theme.text_color_primary)
                    .selectable(true)
                    .selection_color(sel_tint),
                )
                .child(build_token_reference_table(cx)),
        )
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "main" => build_main_color(cx),
        "secondary" => build_secondary_colors(cx),
        "neutral" => build_neutral_colors(cx),
        _ => return None,
    })
}

fn build_status_bar(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let copied = read_copied(cx);
    let primary_hex = to_hex(theme.primary.base);
    let bg_hex = to_hex(theme.bg_color);

    let mode_text = if theme.dark {
        if is_zh {
            format!("暗色模式 · 混合基色 {bg_hex}")
        } else {
            format!("Dark · mix base {bg_hex}")
        }
    } else if is_zh {
        "亮色模式 · 混合基色 #FFFFFF".to_owned()
    } else {
        "Light · mix base #FFFFFF".to_owned()
    };

    let copy_pill = match copied {
        Some(state) => row()
            .key("color-copied-pill")
            .w_fit()
            .h(22.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_base)
            .fill(theme.success.light_9)
            .border(1.0, theme.success.light_5)
            .child(
                el().size(10.0, 10.0)
                    .radius(2.0)
                    .fill(element_plus_rune::types::parse_hex(&state.hex).unwrap_or(theme.success.base))
                    .border(1.0, theme.border_color_darker),
            )
            .child(
                text(format!(
                    "{}: {} ({}) #{}",
                    if is_zh { "已复制" } else { "Copied" },
                    state.token,
                    state.hex,
                    state.count
                ))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.success.base),
            ),
        None => pill_badge(
            if is_zh {
                "点击任意色块复制 Hex"
            } else {
                "Click any swatch to copy hex"
            },
            theme.fill_color_light,
            theme.text_color_secondary,
            Some(theme.border_color_lighter),
            cx,
        ),
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &mode_text,
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            &format!("Primary {primary_hex}"),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(copy_pill)
}

fn build_main_color(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let spec = RampSpec {
        slug: "primary",
        title: "Brand Color (Primary)",
        title_zh: "品牌主色 (Primary)",
        css_prefix: "--el-color-primary",
        field_name: "theme.primary",
        ramp: theme.primary,
    };
    build_ramp_section(&spec, true, cx)
}

fn build_secondary_colors(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let specs = [
        RampSpec {
            slug: "success",
            title: "Success",
            title_zh: "成功 (Success)",
            css_prefix: "--el-color-success",
            field_name: "theme.success",
            ramp: theme.success,
        },
        RampSpec {
            slug: "warning",
            title: "Warning",
            title_zh: "警告 (Warning)",
            css_prefix: "--el-color-warning",
            field_name: "theme.warning",
            ramp: theme.warning,
        },
        RampSpec {
            slug: "danger",
            title: "Danger",
            title_zh: "危险 (Danger)",
            css_prefix: "--el-color-danger",
            field_name: "theme.danger",
            ramp: theme.danger,
        },
        RampSpec {
            slug: "info",
            title: "Info",
            title_zh: "信息 (Info)",
            css_prefix: "--el-color-info",
            field_name: "theme.info",
            ramp: theme.info,
        },
    ];

    if theme.screens().is_mobile() {
        return col()
            .w_full()
            .min_w(0.0)
            .gap(16.0)
            .children(specs.iter().map(|spec| build_ramp_section(spec, false, cx)));
    }

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(16.0)
                .child(el().grow(1.0).min_w(0.0).child(build_ramp_section(&specs[0], false, cx)))
                .child(el().grow(1.0).min_w(0.0).child(build_ramp_section(&specs[1], false, cx))),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(16.0)
                .child(el().grow(1.0).min_w(0.0).child(build_ramp_section(&specs[2], false, cx)))
                .child(el().grow(1.0).min_w(0.0).child(build_ramp_section(&specs[3], false, cx))),
        )
}

fn build_ramp_section(spec: &RampSpec, hero: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let copied = read_copied(cx);
    let r = theme.border_radius_base;
    let inner_r = (r - 1.0).max(0.0);
    let base_hex = to_hex(spec.ramp.base);
    let base_fg = readable_fg(spec.ramp.base, theme);
    let base_ratio = contrast_ratio(spec.ramp.base, base_fg);
    let base_var = spec.css_prefix.to_owned();
    let is_base_copied = copied.as_ref().is_some_and(|c| c.token == base_var);
    let display_title = if is_zh { spec.title_zh } else { spec.title };
    let code_font = mono_style(theme);

    let hero_header = make_copyable_box(
        &format!("color-hero-{}", spec.slug),
        &base_var,
        &base_hex,
        &format!("{} {base_hex} ({:.2}:1 {})", spec.css_prefix, base_ratio, wcag_grade(base_ratio)),
        cx,
    )
    .w_full()
    .min_w(0.0)
    .h(if hero { 82.0 } else { 72.0 })
    .px(if hero { 20.0 } else { 16.0 })
    .py(12.0)
    .justify_center()
    .corners([inner_r, inner_r, 0.0, 0.0])
    .fill(spec.ramp.base)
    .border(
        1.0,
        if is_base_copied {
            base_fg
        } else {
            spec.ramp.base
        },
    )
    .border_layout()
    .hover_fill(hover_swatch_tint(spec.ramp.base, theme.dark))
    .press_fill(press_swatch_tint(spec.ramp.base, theme.dark))
    .child(
        row()
            .w_full()
            .min_w(0.0)
            .justify_between()
            .center_y()
            .gap(8.0)
            .child(
                col()
                    .min_w(0.0)
                    .grow(1.0)
                    .gap(2.0)
                    .child(
                        text(display_title)
                            .font(TextStyle::new(
                                if hero {
                                    theme.font_size_medium
                                } else {
                                    theme.font_size_base
                                },
                                600.0,
                            ))
                            .color(base_fg)
                            .truncate(),
                    )
                    .child(
                        text(format!("{} · {}", spec.css_prefix, spec.field_name))
                            .font(code_font)
                            .color(base_fg.alpha(0.86))
                            .truncate(),
                    ),
            )
            .child(
                col()
                    .shrink_by(0.0)
                    .items_end()
                    .gap(2.0)
                    .child(
                        text(base_hex)
                            .font(theme.font_tabular(theme.font_size_small))
                            .color(base_fg),
                    )
                    .child(
                        text(format!("{base_ratio:.2}:1 {}", wcag_grade(base_ratio)))
                            .font(theme.font_tabular(theme.font_size_extra_small))
                            .color(base_fg.alpha(0.84)),
                    ),
            ),
    );

    // Attached bottom bar matching Element Plus official `bg-color-sub` (`dark-2` + `light-1..9`).
    let bar_steps = ramp_sub_steps(spec.ramp);
    let last_idx = bar_steps.len() - 1;
    let attached_strip = row()
        .w_full()
        .min_w(0.0)
        .h(if hero { 40.0 } else { 32.0 })
        .gap(0.0)
        .children(bar_steps.into_iter().enumerate().map(|(i, (step_key, color))| {
            let var_name = format!("{}-{step_key}", spec.css_prefix);
            let hex_val = to_hex(color);
            let corners = if i == 0 {
                [0.0, 0.0, 0.0, inner_r]
            } else if i == last_idx {
                [0.0, 0.0, inner_r, 0.0]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            let is_copied = copied.as_ref().is_some_and(|c| c.token == var_name);
            let fg = readable_fg(color, theme);
            let ratio = contrast_ratio(color, fg);
            let mut seg = make_copyable_box(
                &format!("color-bar-{}-{step_key}", spec.slug),
                &var_name,
                &hex_val,
                &format!("{var_name} {hex_val} ({ratio:.2}:1)"),
                cx,
            )
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .center()
            .corners(corners)
            .fill(color)
            .hover_fill(hover_swatch_tint(color, theme.dark))
            .press_fill(press_swatch_tint(color, theme.dark));
            if is_copied {
                seg = seg.child(el().size(6.0, 6.0).radius(3.0).fill(fg));
            }
            seg
        }));

    let hero_card = col()
        .w_full()
        .min_w(0.0)
        .radius(r)
        .border(1.0, theme.border_color_lighter)
        .border_layout()
        .child(hero_header)
        .child(attached_strip);

    // Full individually labeled swatch chips (`dark-2`, `base`, `light-1..9`).
    let chip_steps = ramp_all_steps(spec.ramp, theme.dark);
    let chip_grid = row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(6.0)
        .children(chip_steps.into_iter().map(|(step_key, pct_label, color)| {
            let var_name = if step_key == "base" {
                spec.css_prefix.to_owned()
            } else {
                format!("{}-{step_key}", spec.css_prefix)
            };
            let hex_val = to_hex(color);
            let is_copied = copied.as_ref().is_some_and(|c| c.token == var_name);
            let fg = readable_fg(color, theme);
            let ratio = contrast_ratio(color, fg);
            let chip_w = if hero { 96.0 } else { 88.0 };

            col()
                .w(chip_w)
                .min_w(0.0)
                .radius(r)
                .border(
                    1.0,
                    if is_copied {
                        theme.primary.base
                    } else {
                        theme.border_color_lighter
                    },
                )
                .border_layout()
                .fill(theme.bg_color)
                .child(
                    make_copyable_box(
                        &format!("color-chip-{}-{step_key}", spec.slug),
                        &var_name,
                        &hex_val,
                        &format!("{var_name}: {hex_val} ({pct_label}, {ratio:.2}:1 {})", wcag_grade(ratio)),
                        cx,
                    )
                    .w_full()
                    .h(34.0)
                    .px(6.0)
                    .center()
                    .corners([inner_r, inner_r, 0.0, 0.0])
                    .fill(color)
                    .hover_fill(hover_swatch_tint(color, theme.dark))
                    .press_fill(press_swatch_tint(color, theme.dark))
                    .child(
                        text(if is_copied { "✓" } else { step_key })
                            .font(TextStyle::new(theme.font_size_extra_small, 500.0))
                            .color(fg)
                            .truncate(),
                    ),
                )
                .child(
                    col()
                        .w_full()
                        .px(6.0)
                        .py(5.0)
                        .gap(1.0)
                        .child(
                            text(hex_val)
                                .font(theme.font_tabular(theme.font_size_extra_small))
                                .color(theme.text_color_primary),
                        )
                        .child(
                            text(format!("{pct_label} · {ratio:.1}:1"))
                                .font(theme.font_tabular(11.0))
                                .color(theme.text_color_secondary)
                                .truncate(),
                        ),
                )
        }));

    col()
        .key(format!("color-ramp-{}", spec.slug))
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(hero_card)
        .child(chip_grid)
}

fn build_neutral_colors(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let text_tokens = [
        NeutralSpec {
            label: "Primary Text",
            label_zh: "主要文字",
            css_var: "--el-text-color-primary",
            field: "text_color_primary",
            color: theme.text_color_primary,
            light_note: "Hex",
            dark_note: "95% #F0F5FF",
        },
        NeutralSpec {
            label: "Regular Text",
            label_zh: "常规文字",
            css_var: "--el-text-color-regular",
            field: "text_color_regular",
            color: theme.text_color_regular,
            light_note: "Hex",
            dark_note: "85% #F0F5FF",
        },
        NeutralSpec {
            label: "Secondary Text",
            label_zh: "次要文字",
            css_var: "--el-text-color-secondary",
            field: "text_color_secondary",
            color: theme.text_color_secondary,
            light_note: "Hex",
            dark_note: "65% #F0F5FF",
        },
        NeutralSpec {
            label: "Placeholder",
            label_zh: "占位文字",
            css_var: "--el-text-color-placeholder",
            field: "text_color_placeholder",
            color: theme.text_color_placeholder,
            light_note: "Hex",
            dark_note: "55% #F0F5FF",
        },
        NeutralSpec {
            label: "Disabled Text",
            label_zh: "禁用文字",
            css_var: "--el-text-color-disabled",
            field: "text_color_disabled",
            color: theme.text_color_disabled,
            light_note: "Hex",
            dark_note: "40% #F0F5FF",
        },
    ];

    let border_tokens = [
        NeutralSpec {
            label: "Darker Border",
            label_zh: "更深边框",
            css_var: "--el-border-color-darker",
            field: "border_color_darker",
            color: theme.border_color_darker,
            light_note: "Hex",
            dark_note: "35% #F5F8FF",
        },
        NeutralSpec {
            label: "Dark Border",
            label_zh: "深色边框",
            css_var: "--el-border-color-dark",
            field: "border_color_dark",
            color: theme.border_color_dark,
            light_note: "Hex",
            dark_note: "30% #F5F8FF",
        },
        NeutralSpec {
            label: "Base Border",
            label_zh: "基础边框",
            css_var: "--el-border-color",
            field: "border_color",
            color: theme.border_color,
            light_note: "Hex",
            dark_note: "25% #F5F8FF",
        },
        NeutralSpec {
            label: "Light Border",
            label_zh: "浅色边框",
            css_var: "--el-border-color-light",
            field: "border_color_light",
            color: theme.border_color_light,
            light_note: "Hex",
            dark_note: "20% #F5F8FF",
        },
        NeutralSpec {
            label: "Lighter Border",
            label_zh: "更浅边框",
            css_var: "--el-border-color-lighter",
            field: "border_color_lighter",
            color: theme.border_color_lighter,
            light_note: "Hex",
            dark_note: "15% #F5F8FF",
        },
        NeutralSpec {
            label: "Extra Light",
            label_zh: "极浅边框",
            css_var: "--el-border-color-extra-light",
            field: "border_color_extra_light",
            color: theme.border_color_extra_light,
            light_note: "Hex",
            dark_note: "10% #F5F8FF",
        },
        NeutralSpec {
            label: "Hover Border",
            label_zh: "悬浮边框",
            css_var: "--el-border-color-hover",
            field: "border_color_hover",
            color: theme.border_color_hover,
            light_note: "text-disabled",
            dark_note: "text-disabled",
        },
    ];

    let fill_tokens = [
        NeutralSpec {
            label: "Darker Fill",
            label_zh: "更深填充",
            css_var: "--el-fill-color-darker",
            field: "fill_color_darker",
            color: theme.fill_color_darker,
            light_note: "Hex",
            dark_note: "20% #FAFCFF",
        },
        NeutralSpec {
            label: "Dark Fill",
            label_zh: "深色填充",
            css_var: "--el-fill-color-dark",
            field: "fill_color_dark",
            color: theme.fill_color_dark,
            light_note: "Hex",
            dark_note: "16% #FAFCFF",
        },
        NeutralSpec {
            label: "Base Fill",
            label_zh: "基础填充",
            css_var: "--el-fill-color",
            field: "fill_color",
            color: theme.fill_color,
            light_note: "Hex",
            dark_note: "12% #FAFCFF",
        },
        NeutralSpec {
            label: "Light Fill",
            label_zh: "浅色填充",
            css_var: "--el-fill-color-light",
            field: "fill_color_light",
            color: theme.fill_color_light,
            light_note: "Hex",
            dark_note: "8% #FAFCFF",
        },
        NeutralSpec {
            label: "Lighter Fill",
            label_zh: "更浅填充",
            css_var: "--el-fill-color-lighter",
            field: "fill_color_lighter",
            color: theme.fill_color_lighter,
            light_note: "Hex",
            dark_note: "4% #FAFCFF",
        },
        NeutralSpec {
            label: "Extra Light",
            label_zh: "极浅填充",
            css_var: "--el-fill-color-extra-light",
            field: "fill_color_extra_light",
            color: theme.fill_color_extra_light,
            light_note: "Hex",
            dark_note: "2% #FAFCFF",
        },
        NeutralSpec {
            label: "Blank Fill",
            label_zh: "空白填充",
            css_var: "--el-fill-color-blank",
            field: "fill_color_blank",
            color: theme.fill_color_blank,
            light_note: "#FFFFFF",
            dark_note: "bg_color",
        },
    ];

    let bg_tokens = [
        NeutralSpec {
            label: "Page Background",
            label_zh: "页面背景色",
            css_var: "--el-bg-color-page",
            field: "bg_color_page",
            color: theme.bg_color_page,
            light_note: "#F2F3F5",
            dark_note: "#0A0A0A",
        },
        NeutralSpec {
            label: "Base Background",
            label_zh: "基础背景色",
            css_var: "--el-bg-color",
            field: "bg_color",
            color: theme.bg_color,
            light_note: "#FFFFFF",
            dark_note: "#141414",
        },
        NeutralSpec {
            label: "Overlay Background",
            label_zh: "浮层背景色",
            css_var: "--el-bg-color-overlay",
            field: "bg_color_overlay",
            color: theme.bg_color_overlay,
            light_note: "#FFFFFF",
            dark_note: "#1D1E1F",
        },
        NeutralSpec {
            label: "Basic White",
            label_zh: "基础白色",
            css_var: "--el-color-white",
            field: "color_white",
            color: theme.color_white,
            light_note: "Pure white",
            dark_note: "Pure white",
        },
        NeutralSpec {
            label: "Basic Black",
            label_zh: "基础黑色",
            css_var: "--el-color-black",
            field: "color_black",
            color: theme.color_black,
            light_note: "Pure black",
            dark_note: "Pure black",
        },
    ];

    col()
        .w_full()
        .min_w(0.0)
        .gap(18.0)
        .child(build_neutral_group(
            if is_zh { "文字颜色 (Text)" } else { "Text Colors" },
            if is_zh {
                "对比度基于当前 bg_color 计算"
            } else {
                "Contrast measured against active `bg_color`"
            },
            &text_tokens,
            NeutralKind::Text,
            cx,
        ))
        .child(build_neutral_group(
            if is_zh { "边框颜色 (Border)" } else { "Border Colors" },
            if is_zh {
                "对比度基于当前 bg_color 计算"
            } else {
                "Contrast measured against active `bg_color`"
            },
            &border_tokens,
            NeutralKind::Border,
            cx,
        ))
        .child(build_neutral_group(
            if is_zh { "填充颜色 (Fill)" } else { "Fill Colors" },
            if is_zh {
                "对比度基于 text_color_primary 计算"
            } else {
                "Contrast measured against `text_color_primary`"
            },
            &fill_tokens,
            NeutralKind::Fill,
            cx,
        ))
        .child(build_neutral_group(
            if is_zh { "背景颜色 (Background)" } else { "Background Colors" },
            if is_zh {
                "bg_color / bg_color_page / bg_color_overlay 表面层级与基础黑白"
            } else {
                "`bg_color`, `bg_color_page`, and `bg_color_overlay` surface tiers plus pure white/black"
            },
            &bg_tokens,
            NeutralKind::Background,
            cx,
        ))
}

#[derive(Clone, Copy)]
enum NeutralKind {
    Text,
    Border,
    Fill,
    Background,
}

fn build_neutral_group(
    heading: &str,
    note: &str,
    tokens: &[NeutralSpec],
    kind: NeutralKind,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let copied = read_copied(cx);
    let sel_tint = theme.primary.base.alpha(0.22);
    let code_font = mono_style(theme);
    let card_w = if theme.screens().is_mobile() {
        164.0
    } else {
        match kind {
            NeutralKind::Background => 196.0,
            _ => 176.0,
        }
    };

    let header = row()
        .w_full()
        .flex_wrap()
        .justify_between()
        .center_y()
        .gap(6.0)
        .selection_group(true)
        .child(
            text(heading.to_owned())
                .font(TextStyle::new(theme.font_size_base, 600.0))
                .color(theme.text_color_primary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            text(note.to_owned())
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary)
                .selectable(true)
                .selection_color(sel_tint),
        );

    let tiles = row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(10.0)
        .children(tokens.iter().map(|spec| {
            let hex_val = to_hex(spec.color);
            let is_copied = copied.as_ref().is_some_and(|c| c.token == spec.css_var);
            let title = if is_zh { spec.label_zh } else { spec.label };
            let source_note = if theme.dark { spec.dark_note } else { spec.light_note };
            let ratio = match kind {
                NeutralKind::Text | NeutralKind::Border => contrast_ratio(spec.color, theme.bg_color),
                NeutralKind::Fill => contrast_ratio(spec.color, theme.text_color_primary),
                NeutralKind::Background => contrast_ratio(spec.color, readable_fg(spec.color, theme)),
            };
            let grade = wcag_grade(ratio);

            let preview_r = (theme.border_radius_base - 1.0).max(0.0);
            let preview = match kind {
                NeutralKind::Text => row()
                    .w_full()
                    .h(46.0)
                    .px(10.0)
                    .center_y()
                    .justify_between()
                    .fill(theme.bg_color)
                    .corners([preview_r, preview_r, 0.0, 0.0])
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_extra_light)
                    .child(
                        text("Aa")
                            .font(TextStyle::new(22.0, 600.0))
                            .color(spec.color),
                    )
                    .child(
                        el().size(18.0, 18.0)
                            .radius(theme.border_radius_small)
                            .fill(spec.color)
                            .border(1.0, theme.border_color_lighter),
                    ),
                NeutralKind::Border => row()
                    .w_full()
                    .h(46.0)
                    .px(10.0)
                    .center()
                    .fill(theme.bg_color)
                    .corners([preview_r, preview_r, 0.0, 0.0])
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_extra_light)
                    .child(
                        el().w_full()
                            .h(24.0)
                            .radius(theme.border_radius_small)
                            .fill(theme.bg_color)
                            .border(2.0, spec.color),
                    ),
                NeutralKind::Fill => el()
                    .w_full()
                    .h(46.0)
                    .fill(spec.color)
                    .corners([preview_r, preview_r, 0.0, 0.0])
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter),
                NeutralKind::Background => {
                    let sample_fg = readable_fg(spec.color, theme);
                    row()
                        .w_full()
                        .h(52.0)
                        .px(10.0)
                        .center_y()
                        .justify_between()
                        .fill(spec.color)
                        .corners([preview_r, preview_r, 0.0, 0.0])
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                        .child(
                            text(spec.field)
                                .font(code_font)
                                .color(sample_fg)
                                .truncate(),
                        )
                        .child(
                            text(format!("{ratio:.1}:1"))
                                .font(theme.font_tabular(11.0))
                                .color(sample_fg.alpha(0.82)),
                        )
                }
            };

            let tip = format!("{} · {} ({hex_val}) · {ratio:.2}:1 {grade}", spec.css_var, spec.field);
            make_copyable_box(
                &format!("color-neutral-{}", spec.field),
                spec.css_var,
                &hex_val,
                &tip,
                cx,
            )
            .w(card_w)
            .min_w(0.0)
            .radius(theme.border_radius_base)
            .fill(theme.fill_color_lighter)
            .border(
                1.0,
                if is_copied {
                    theme.primary.base
                } else {
                    theme.border_color_lighter
                },
            )
            .border_layout()
            .hover_fill(theme.fill_color_light)
            .press_fill(theme.fill_color)
            .child(preview)
            .child(
                col()
                    .w_full()
                    .px(10.0)
                    .py(8.0)
                    .gap(2.0)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(4.0)
                            .child(
                                text(title)
                                    .font(TextStyle::new(theme.font_size_small, 500.0))
                                    .color(theme.text_color_primary)
                                    .truncate()
                                    .grow(1.0)
                                    .min_w(0.0),
                            )
                            .child(
                                text(if is_copied { "✓" } else { grade })
                                    .font(theme.font_tabular(11.0))
                                    .color(if is_copied {
                                        theme.success.base
                                    } else {
                                        contrast_badge_color(ratio, theme)
                                    }),
                            ),
                    )
                    .child(
                        text(spec.css_var)
                            .font(code_font)
                            .color(theme.text_color_secondary)
                            .truncate(),
                    )
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(6.0)
                            .child(
                                text(hex_val)
                                    .font(theme.font_tabular(theme.font_size_extra_small))
                                    .color(theme.text_color_primary),
                            )
                            .child(
                                text(format!("{ratio:.1}:1 · {source_note}"))
                                    .font(theme.font_tabular(11.0))
                                    .color(theme.text_color_secondary)
                                    .truncate(),
                            ),
                    ),
            )
        }));

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(header)
        .child(tiles)
}

fn build_token_reference_table(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let code_font = mono_style(theme);

    let rows: [(&str, &str, Color, &str); 8] = [
        (
            "--el-color-<type>",
            "theme.{primary..info}.base",
            theme.primary.base,
            if is_zh { "语义主色种子" } else { "Semantic base seed color" },
        ),
        (
            "--el-color-<type>-dark-2",
            "theme.{primary..info}.dark_2",
            theme.primary.dark_2,
            if theme.dark {
                "mix(#FFFFFF, base, 20%)"
            } else {
                "mix(#000000, base, 20%)"
            },
        ),
        (
            "--el-color-<type>-light-1..9",
            "theme.{primary..info}.light_1..9",
            theme.primary.light_5,
            if theme.dark {
                "mix(#141414, base, 10%..90%)"
            } else {
                "mix(#FFFFFF, base, 10%..90%)"
            },
        ),
        (
            "--el-text-color-*",
            "theme.text_color_*",
            theme.text_color_primary,
            if theme.dark {
                "mix-overlay(#F0F5FF, 0.95..0.40, bg)"
            } else {
                "#303133 / #606266 / #909399 / #A8ABB2 / #C0C4CC"
            },
        ),
        (
            "--el-border-color-*",
            "theme.border_color_*",
            theme.border_color,
            if theme.dark {
                "mix-overlay(#F5F8FF, 0.35..0.10, bg)"
            } else {
                "#CDD0D6 / #D4D7DE / #DCDFE6 / #E4E7ED / #EBEEF5 / #F2F6FC"
            },
        ),
        (
            "--el-fill-color-*",
            "theme.fill_color_*",
            theme.fill_color,
            if theme.dark {
                "mix-overlay(#FAFCFF, 0.20..0.02, bg)"
            } else {
                "#E6E8EB / #EBEDF0 / #F0F2F5 / #F5F7FA / #FAFAFA / #FAFCFF"
            },
        ),
        (
            "--el-bg-color-page",
            "theme.bg_color_page",
            theme.bg_color_page,
            if theme.dark { "#0A0A0A" } else { "#F2F3F5" },
        ),
        (
            "--el-bg-color / overlay",
            "theme.bg_color / bg_color_overlay",
            theme.bg_color_overlay,
            if theme.dark { "#141414 / #1D1E1F" } else { "#FFFFFF / #FFFFFF" },
        ),
    ];

    let headers = if is_zh {
        ["CSS 变量", "ElTheme 字段", "当前值", "派生规则"]
    } else {
        ["CSS Variable", "ElTheme Field", "Sample", "Derivation"]
    };

    let header_row = row()
        .w_full()
        .min_w(560.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(el().w(180.0).shrink_by(0.0).child(text(headers[0]).font(theme.font_strong()).color(theme.text_color_regular)))
        .child(el().w(190.0).shrink_by(0.0).child(text(headers[1]).font(theme.font_strong()).color(theme.text_color_regular)))
        .child(el().w(92.0).shrink_by(0.0).child(text(headers[2]).font(theme.font_strong()).color(theme.text_color_regular)))
        .child(el().grow(1.0).min_w(160.0).child(text(headers[3]).font(theme.font_strong()).color(theme.text_color_regular)));

    col()
        .w_full()
        .min_w(0.0)
        .clip_x()
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .child(header_row)
        .children(rows.into_iter().enumerate().map(|(i, (css_var, field, sample, rule))| {
            let sample_hex = to_hex(sample);
            row()
                .key(format!("color-ref-row-{i}"))
                .w_full()
                .min_w(560.0)
                .py(9.0)
                .px(12.0)
                .gap(12.0)
                .center_y()
                .fill(theme.bg_color)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(
                    el().w(180.0).shrink_by(0.0).child(
                        text(css_var)
                            .font(code_font)
                            .color(theme.text_color_primary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
                )
                .child(
                    el().w(190.0).shrink_by(0.0).child(
                        text(field)
                            .font(code_font)
                            .color(theme.primary.base)
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
                )
                .child(
                    row()
                        .w(92.0)
                        .shrink_by(0.0)
                        .gap(6.0)
                        .center_y()
                        .child(
                            el().size(12.0, 12.0)
                                .radius(2.0)
                                .fill(sample)
                                .border(1.0, theme.border_color_darker),
                        )
                        .child(
                            text(sample_hex)
                                .font(theme.font_tabular(11.0))
                                .color(theme.text_color_regular)
                                .selectable(true)
                                .selection_color(sel_tint),
                        ),
                )
                .child(
                    el().grow(1.0).min_w(160.0).child(
                        text(rule)
                            .w_full()
                            .min_w(0.0)
                            .font(theme.font_sm())
                            .color(theme.text_color_secondary)
                            .wrap()
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
                )
        }))
}

fn make_copyable_box(
    key: &str,
    token: &str,
    hex_val: &str,
    tooltip: &str,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let host = Rc::clone(cx.host());
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let token_owned = token.to_owned();
    let hex_owned = hex_val.to_owned();

    let mut node = col()
        .key(key.to_owned())
        .role("button")
        .label(format!("Copy {token} ({hex_val})"))
        .help(tooltip.to_owned())
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(2.0, 1.0, theme.primary.base)
        .on_press(TxHandler::any(move |_tx| {
            let _ = host.write_clipboard_text(&hex_owned);
            let prev_count = store
                .get::<CopiedColor>(&scope, COPIED_STORE_KEY)
                .map_or(0, |c| c.count);
            store.set(
                &scope,
                COPIED_STORE_KEY,
                CopiedColor {
                    token: token_owned.clone(),
                    hex: hex_owned.clone(),
                    count: prev_count + 1,
                },
            );
        }));

    if theme.motion {
        let ease = Curve::tween(0.10, Easing::EASE_IN_OUT);
        node = node.hover_motion(ease, ease).press_motion(ease, ease);
    } else {
        node = node
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .press_motion(Anim::INSTANT, Anim::INSTANT);
    }
    node
}

fn read_copied(cx: &UiCtx) -> Option<CopiedColor> {
    cx.store().get::<CopiedColor>(cx.scope(), COPIED_STORE_KEY)
}

fn ramp_sub_steps(ramp: ElColorRamp) -> [(&'static str, Color); 10] {
    [
        ("dark-2", ramp.dark_2),
        ("light-1", ramp.light_1),
        ("light-2", ramp.light_2),
        ("light-3", ramp.light_3),
        ("light-4", ramp.light_4),
        ("light-5", ramp.light_5),
        ("light-6", ramp.light_6),
        ("light-7", ramp.light_7),
        ("light-8", ramp.light_8),
        ("light-9", ramp.light_9),
    ]
}

fn ramp_all_steps(ramp: ElColorRamp, dark: bool) -> [(&'static str, &'static str, Color); 11] {
    let dark_label = if dark { "20%→W" } else { "20%→B" };
    [
        ("dark-2", dark_label, ramp.dark_2),
        ("base", "0%", ramp.base),
        ("light-1", "10%", ramp.light_1),
        ("light-2", "20%", ramp.light_2),
        ("light-3", "30%", ramp.light_3),
        ("light-4", "40%", ramp.light_4),
        ("light-5", "50%", ramp.light_5),
        ("light-6", "60%", ramp.light_6),
        ("light-7", "70%", ramp.light_7),
        ("light-8", "80%", ramp.light_8),
        ("light-9", "90%", ramp.light_9),
    ]
}

fn readable_fg(bg: Color, theme: &ElTheme) -> Color {
    let white = theme.color_white;
    let dark_text = hex(0x303133);
    if contrast_ratio(bg, white) >= contrast_ratio(bg, dark_text) {
        white
    } else {
        dark_text
    }
}

fn hover_swatch_tint(c: Color, dark: bool) -> Color {
    mix(c, if dark { hex(0xFFFFFF) } else { hex(0x000000) }, 0.06)
}

fn press_swatch_tint(c: Color, dark: bool) -> Color {
    mix(c, if dark { hex(0xFFFFFF) } else { hex(0x000000) }, 0.12)
}

fn wcag_grade(ratio: f32) -> &'static str {
    if ratio >= 7.0 {
        "AAA"
    } else if ratio >= 4.5 {
        "AA"
    } else if ratio >= 3.0 {
        "AA-L"
    } else {
        "Low"
    }
}

fn contrast_badge_color(ratio: f32, theme: &ElTheme) -> Color {
    if ratio >= 4.5 {
        theme.success.base
    } else if ratio >= 3.0 {
        theme.warning.base
    } else {
        theme.text_color_secondary
    }
}

fn mono_style(theme: &ElTheme) -> TextStyle {
    TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono)
}
