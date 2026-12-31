//! Element Plus `2.14.10` `Typography` design system documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/typography/{font,convention,line-height}.vue`,
//! `docs/en-US/component/typography.md`, and `packages/theme-chalk/src/common/var.scss`,
//! extended with Rune CJK + emoji fallback preview, font weight ladder, tabular-numeral
//! comparison (`theme.font_tabular(size)`), and selectable prose specimens.

use element_plus_rune::prelude::*;
use rune::{El, Family, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const EP_CSS_FONT_STACK: &str = "Inter, 'Helvetica Neue', Helvetica, 'PingFang SC', 'Hiragino Sans GB', 'Microsoft YaHei', '微软雅黑', Arial, sans-serif";

const FONT_SPECIMENS: &[(&str, &str, &str)] = &[
    ("PingFang SC", "苹方", "Aa 永"),
    ("Hiragino Sans GB", "冬青黑体", "Aa 永"),
    ("Microsoft YaHei", "微软雅黑", "Aa 永"),
    ("Helvetica Neue", "Latin Sans", "Aa Rg"),
    ("Arial", "Fallback Sans", "Aa Rg"),
];

const TABULAR_SAMPLES: &[&str] = &[
    "0123456789",
    "1,111,111.11",
    "8,888,888.88",
    "99,001,420.50",
    "00:14:27.089",
];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "我们对字体进行统一规范，力求在各个操作系统下都有最佳展示效果，并内置 CJK 与彩色 Emoji 回退、等宽数字（tnum）与可选中排版规范。"
    } else {
        "A unified typography convention matching Element Plus 2.14.10 across platforms, with CJK + color emoji fallback, tabular numerals ('tnum' 1), and selectable prose."
    };

    col()
        .key("ep-doc-typography")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "typography-demo-font",
            if is_zh { "字体与回退栈 (font)" } else { "Font Family Stack" },
            "Official Element Plus CSS font stack, active Rune `(sans, mono)` runtime stack from `default_font_families()`, and CJK + Emoji fallback preview.",
            build_font(cx),
            cx,
        ))
        .child(demo_card(
            "typography-demo-convention",
            if is_zh { "字号规范 (convention)" } else { "Font Convention" },
            "Six-step scale from `extra-small (12px)` up to `extra-large (20px)` reacting live to the active `DensityProfile`.",
            build_convention(cx),
            cx,
        ))
        .child(demo_card(
            "typography-demo-weights",
            if is_zh { "字重与标题层级" } else { "Font Weights & Headings" },
            "Regular (400), Primary/Medium (500), SemiBold headings (600), and Bold (700) token styles.",
            build_weights(cx),
            cx,
        ))
        .child(demo_card(
            "typography-demo-line-height",
            if is_zh { "行高规范 (line-height)" } else { "Font Line Height" },
            "Official Element Plus ratios (`1.0`, `1.3`, `1.5`, `1.7`) with live computed pixel line heights.",
            build_line_height(cx),
            cx,
        ))
        .child(demo_card(
            "typography-demo-tabular",
            if is_zh { "等宽数字对比 (tnum)" } else { "Tabular Numerals Comparison" },
            "Side-by-side comparison of proportional numerals versus `theme.font_tabular(size)` (`'tnum' 1`) for jitter-free counters and tables.",
            build_tabular(cx),
            cx,
        ))
        .child(demo_card(
            "typography-demo-prose",
            if is_zh { "可选中正文排版" } else { "Selectable Prose" },
            "Readable prose measure with selectable mixed CJK/Latin paragraphs, semantic text colors, and inline monospace snippets.",
            build_prose(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Typography 令牌" } else { "Typography Tokens" },
            TYPOGRAPHY_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "font" => build_font(cx),
        "convention" => build_convention(cx),
        "weights" => build_weights(cx),
        "line-height" => build_line_height(cx),
        "tabular" => build_tabular(cx),
        "prose" => build_prose(cx),
        _ => return None,
    })
}

fn build_font(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let (sans_stack, mono_stack) = default_font_families();
    let mono_style = TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono);

    let specimen_cards = FONT_SPECIMENS.iter().enumerate().map(|(i, &(name, sub, glyph))| {
        col()
            .key(format!("typo-font-card-{i}"))
            .w(196.0)
            .min_w(0.0)
            .padding(16.0)
            .gap(10.0)
            .radius(theme.border_radius_base)
            .fill(theme.fill_color_lighter)
            .border(1.0, theme.border_color_lighter)
            .selection_group(true)
            .child(
                text(glyph)
                    .font(TextStyle::new(34.0, 500.0).lh(42.0))
                    .color(theme.text_color_primary)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(
                col()
                    .w_full()
                    .min_w(0.0)
                    .gap(2.0)
                    .child(
                        text(name)
                            .font(theme.font_strong())
                            .color(theme.text_color_primary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    )
                    .child(
                        text(sub)
                            .font(theme.font_extra_small())
                            .color(theme.text_color_secondary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
            )
    });

    let mono_card = col()
        .key("typo-font-card-mono")
        .w(196.0)
        .min_w(0.0)
        .padding(16.0)
        .gap(10.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_lighter)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(
            text("0x4F · { }")
                .font(TextStyle::new(26.0, 400.0).lh(42.0).family(Family::SystemMono))
                .color(theme.primary.base)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text("SystemMono")
                        .font(theme.font_strong())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text("Code / Tokens")
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
        );

    let fallback_preview = col()
        .key("typo-fallback-preview")
        .w_full()
        .min_w(0.0)
        .padding(16.0)
        .gap(10.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_light)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .center_y()
                .gap(8.0)
                .child(
                    text(if is_zh {
                        "CJK 与彩色 Emoji 回退预览"
                    } else {
                        "CJK + Color Emoji Fallback Preview"
                    })
                    .font(theme.font_strong())
                    .color(theme.text_color_primary)
                    .selectable(true)
                    .selection_color(sel_tint),
                )
                .child(pill_badge(
                    "No Tofu",
                    theme.success.light_9,
                    theme.success.base,
                    Some(theme.success.light_5),
                    cx,
                )),
        )
        .child(
            text("Element Plus Rune · 排版系统与跨平台字体回退测试 · 你好，世界！「标点」—…·")
                .w_full()
                .min_w(0.0)
                .font(theme.font_md())
                .color(theme.text_color_primary)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(14.0)
                .center_y()
                .child(
                    text("🚀 🎨 ✅")
                        .font(TextStyle::new(22.0, 400.0).lh(30.0))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text(if is_zh {
                        "构建发布 🚀 · 主题配色 🎨 · 校验通过 ✅"
                    } else {
                        "Launch 🚀 · Theme palette 🎨 · Verified ✅"
                    })
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_base())
                    .color(theme.text_color_regular)
                    .wrap()
                    .selectable(true)
                    .selection_color(sel_tint),
                ),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .children(specimen_cards)
                .child(mono_card),
        )
        .child(fallback_preview)
        .child(font_stack_box(
            if is_zh {
                "Element Plus 官方 CSS font-family"
            } else {
                "Official Element Plus CSS font-family"
            },
            EP_CSS_FONT_STACK,
            mono_style,
            cx,
        ))
        .child(font_stack_box(
            if is_zh {
                "Rune 运行时 Sans 字体栈 (`default_font_families().0`)"
            } else {
                "Active Rune Sans Stack (`default_font_families().0`)"
            },
            sans_stack,
            mono_style,
            cx,
        ))
        .child(font_stack_box(
            if is_zh {
                "Rune 运行时 Mono 字体栈 (`default_font_families().1`)"
            } else {
                "Active Rune Mono Stack (`default_font_families().1`)"
            },
            mono_stack,
            mono_style,
            cx,
        ))
}

fn font_stack_box(label: &str, value: &str, mono_style: TextStyle, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    col()
        .w_full()
        .min_w(0.0)
        .padding(12.0)
        .gap(6.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_light)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(
            text(label.to_owned())
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            text(value.to_owned())
                .w_full()
                .min_w(0.0)
                .font(mono_style)
                .color(theme.text_color_primary)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
}

fn build_convention(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let code_style = TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono);

    let scales: [(&str, &str, &str, f32, TextStyle); 6] = [
        (
            if is_zh { "辅助文字" } else { "Supplementary text" },
            "extra-small",
            "--el-font-size-extra-small",
            theme.font_size_extra_small,
            theme.font_extra_small(),
        ),
        (
            if is_zh { "正文（小）" } else { "Body (small)" },
            "small",
            "--el-font-size-small",
            theme.font_size_small,
            theme.font_sm(),
        ),
        (
            if is_zh { "正文" } else { "Body" },
            "base",
            "--el-font-size-base",
            theme.font_size_base,
            theme.font_base(),
        ),
        (
            if is_zh { "小标题" } else { "Small Title" },
            "medium",
            "--el-font-size-medium",
            theme.font_size_medium,
            theme.font_md(),
        ),
        (
            if is_zh { "标题" } else { "Title" },
            "large",
            "--el-font-size-large",
            theme.font_size_large,
            theme.font_lg(),
        ),
        (
            if is_zh { "主标题" } else { "Main Title" },
            "extra-large",
            "--el-font-size-extra-large",
            theme.font_size_extra_large,
            theme.font_xl(),
        ),
    ];

    let header = row()
        .w_full()
        .min_w(560.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(140.0).shrink_by(0.0).child(
                text(if is_zh { "层级" } else { "Level" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(196.0).shrink_by(0.0).child(
                text(if is_zh { "字号 / 令牌" } else { "Font Size / Token" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(76.0).shrink_by(0.0).child(
                text(if is_zh { "行高" } else { "Line H." })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(140.0).child(
                text(if is_zh { "示例" } else { "Demo" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let body_rows = scales.into_iter().enumerate().map(|(i, (level, slug, css_var, px, style))| {
        let lh = style.line_height;
        let demo_copy = if is_zh {
            "构建 Element 体验 · Build with Element"
        } else {
            "Build with Element"
        };
        row()
            .key(format!("typo-scale-{slug}-{i}"))
            .w_full()
            .min_w(560.0)
            .py(12.0)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .fill(theme.bg_color)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(140.0).shrink_by(0.0).child(
                    text(level)
                        .font(theme.font_sm())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                col()
                    .w(196.0)
                    .shrink_by(0.0)
                    .gap(2.0)
                    .child(
                        text(format!("{px:.0}px {slug}"))
                            .font(theme.font_tabular(theme.font_size_small))
                            .color(theme.primary.base)
                            .selectable(true)
                            .selection_color(sel_tint),
                    )
                    .child(
                        text(css_var)
                            .w_full()
                            .min_w(0.0)
                            .font(code_style)
                            .color(theme.text_color_secondary)
                            .wrap()
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
            )
            .child(
                el().w(76.0).shrink_by(0.0).child(
                    text(format!("{lh:.0}px"))
                        .font(theme.font_tabular(theme.font_size_small))
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(140.0).child(
                    text(demo_copy)
                        .w_full()
                        .min_w(0.0)
                        .font(style)
                        .color(theme.text_color_primary)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
    });

    col()
        .w_full()
        .min_w(0.0)
        .clip_x()
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(header)
        .children(body_rows)
}

fn build_weights(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let code_style = TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono);

    let weights: [(&str, f32, &str); 4] = [
        ("Regular", 400.0, "theme.font_base()"),
        ("Primary / Medium", theme.font_weight_primary, "theme.font_strong()"),
        ("SemiBold", 600.0, "theme.heading(level)"),
        ("Bold", theme.font_weight_bold, "theme.font_weight_bold"),
    ];

    let weight_cards = weights.into_iter().enumerate().map(|(i, (name, weight, api))| {
        col()
            .key(format!("typo-weight-{i}"))
            .grow(1.0)
            .min_w(180.0)
            .padding(14.0)
            .gap(6.0)
            .radius(theme.border_radius_base)
            .fill(theme.fill_color_lighter)
            .border(1.0, theme.border_color_lighter)
            .selection_group(true)
            .child(
                row()
                    .w_full()
                    .justify_between()
                    .center_y()
                    .gap(8.0)
                    .child(
                        text(name)
                            .font(TextStyle::new(theme.font_size_base, weight).lh(theme.line_height_base))
                            .color(theme.text_color_primary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    )
                    .child(pill_badge(
                        &format!("{weight:.0}"),
                        theme.primary.light_9,
                        theme.primary.base,
                        Some(theme.primary.light_5),
                        cx,
                    )),
            )
            .child(
                text(if is_zh {
                    "Element Plus 字体字重示例"
                } else {
                    "The quick brown fox jumps"
                })
                .font(TextStyle::new(theme.font_size_medium, weight).lh(theme.line_height_lg))
                .color(theme.text_color_primary)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
            )
            .child(
                text(api)
                    .font(code_style)
                    .color(theme.text_color_secondary)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
    });

    let headings = (1_u8..=5).map(|level| {
        let style = theme.heading(level);
        let lh = style.line_height;
        row()
            .key(format!("typo-heading-{level}"))
            .w_full()
            .flex_wrap()
            .center_y()
            .gap(12.0)
            .py(8.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                text(format!("H{level} · {:.0} / {lh:.0}px", style.size))
                    .w(116.0)
                    .shrink_by(0.0)
                    .font(theme.font_tabular(theme.font_size_extra_small))
                    .color(theme.text_color_secondary)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(
                text(if is_zh {
                    format!("标题层级 H{level} — 清晰的信息架构")
                } else {
                    format!("Heading Level {level} — Clear Visual Hierarchy")
                })
                .grow(1.0)
                .min_w(0.0)
                .font(style)
                .color(theme.text_color_primary)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
            )
    });

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .children(weight_cards),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .px(14.0)
                .py(6.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .selection_group(true)
                .children(headings),
        )
}

fn build_line_height(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    let ratios: [(f32, &str, &str); 4] = [
        (1.0, "No line height", "无行高"),
        (1.3, "Compact", "紧凑"),
        (1.5, "Regular", "常规"),
        (1.7, "Loose", "宽松"),
    ];

    let sample_text = if is_zh {
        "良好的行高节奏能帮助视线在多行文本之间平滑移动，减少长篇文档与表格说明的阅读疲劳，使界面层次更加舒展。"
    } else {
        "Balanced line height guides the eye smoothly across wrapped lines, reducing fatigue in documentation prose and multi-line form descriptions."
    };

    let cards = ratios.into_iter().enumerate().map(|(i, (ratio, en_lbl, zh_lbl))| {
        let px_lh = (theme.font_size_base * ratio).round();
        let style = TextStyle::new(theme.font_size_base, 400.0).lh(px_lh);
        col()
            .key(format!("typo-lh-{i}"))
            .grow(1.0)
            .min_w(210.0)
            .padding(14.0)
            .gap(10.0)
            .radius(theme.border_radius_base)
            .fill(theme.fill_color_lighter)
            .border(1.0, theme.border_color_lighter)
            .selection_group(true)
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .justify_between()
                    .center_y()
                    .gap(6.0)
                    .child(
                        text(format!("line-height: {ratio}"))
                            .font(theme.font_strong())
                            .color(theme.text_color_primary)
                            .selectable(true)
                            .selection_color(sel_tint),
                    )
                    .child(pill_badge(
                        &format!("{px_lh:.0}px"),
                        theme.primary.light_9,
                        theme.primary.base,
                        Some(theme.primary.light_5),
                        cx,
                    )),
            )
            .child(
                text(if is_zh { zh_lbl } else { en_lbl })
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary)
                    .selectable(true)
                    .selection_color(sel_tint),
            )
            .child(
                col()
                    .w_full()
                    .min_w(0.0)
                    .padding(10.0)
                    .radius(theme.border_radius_small)
                    .fill(theme.bg_color)
                    .border(1.0, theme.border_color_lighter)
                    .child(
                        text(sample_text)
                            .w_full()
                            .min_w(0.0)
                            .font(style)
                            .color(theme.text_color_regular)
                            .wrap()
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
            )
    });

    let token_strip = row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!("font_line_height_primary: {:.0}px", theme.font_line_height_primary),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            &format!("line_height_sm: {:.0}px", theme.line_height_sm),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            &format!("line_height_base: {:.0}px", theme.line_height_base),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            &format!("line_height_lg: {:.0}px", theme.line_height_lg),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ));

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .children(cards),
        )
        .child(token_strip)
}

fn build_tabular(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let sample_size = theme.font_size_extra_large;
    let lh = (sample_size + 8.0).round();

    let proportional_style = TextStyle::new(sample_size, 400.0).lh(lh);
    let tabular_style = theme.font_tabular(sample_size);

    let prop_panel = numeric_comparison_panel(
        if is_zh { "比例数字（默认）" } else { "Proportional (default)" },
        "Default glyphs vary in advance width",
        "TextStyle::new(size, 400.0)",
        proportional_style,
        false,
        cx,
    );
    let tnum_panel = numeric_comparison_panel(
        if is_zh { "等宽数字 ('tnum' 1)" } else { "Tabular ('tnum' 1)" },
        "Columns stay locked with zero horizontal jitter",
        "theme.font_tabular(size)",
        tabular_style,
        true,
        cx,
    );

    let size_strip = row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .padding(12.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_light)
        .border(1.0, theme.border_color_lighter)
        .selection_group(true)
        .child(
            text(format!("{:.0}px: 0123456789", theme.font_size_extra_small))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_regular)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            text(format!("{:.0}px: 0123456789", theme.font_size_base))
                .font(theme.font_tabular(theme.font_size_base))
                .color(theme.text_color_primary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            text(format!("{:.0}px: 0123456789", theme.font_size_large))
                .font(theme.font_tabular(theme.font_size_large))
                .color(theme.primary.base)
                .selectable(true)
                .selection_color(sel_tint),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .child(prop_panel)
                .child(tnum_panel),
        )
        .child(size_strip)
}

fn numeric_comparison_panel(
    title: &str,
    hint: &str,
    api: &str,
    num_style: TextStyle,
    accent: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    let badge_bg = if accent {
        theme.success.light_9
    } else {
        theme.fill_color_light
    };
    let badge_fg = if accent {
        theme.success.base
    } else {
        theme.text_color_secondary
    };
    let badge_border = if accent {
        theme.success.light_5
    } else {
        theme.border_color_lighter
    };

    col()
        .grow(1.0)
        .min_w(240.0)
        .padding(16.0)
        .gap(10.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_lighter)
        .border(
            1.0,
            if accent {
                theme.primary.light_5
            } else {
                theme.border_color_lighter
            },
        )
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    text(title.to_owned())
                        .font(theme.font_strong())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(pill_badge(api, badge_bg, badge_fg, Some(badge_border), cx)),
        )
        .child(
            text(hint.to_owned())
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(12.0)
                .gap(4.0)
                .radius(theme.border_radius_small)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .children(TABULAR_SAMPLES.iter().enumerate().map(|(i, sample)| {
                    text(*sample)
                        .key(format!("typo-num-{accent}-{i}"))
                        .font(num_style)
                        .color(if accent {
                            theme.text_color_primary
                        } else {
                            theme.text_color_regular
                        })
                        .selectable(true)
                        .selection_color(sel_tint)
                })),
        )
}

fn build_prose(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    col()
        .w_full()
        .max_w(680.0)
        .min_w(0.0)
        .gap(12.0)
        .selection_group(true)
        .child(
            text(if is_zh {
                "为高密度桌面与文档界面构建清晰的阅读韵律"
            } else {
                "Designing Readable Prose for Desktop & Documentation Surfaces"
            })
            .font(theme.heading(3))
            .color(theme.text_color_primary)
            .wrap()
            .selectable(true)
            .selection_color(sel_tint),
        )
        .child(
            text(if is_zh {
                "正文默认采用 14px 字号与 24px 行高（Standard 密度），并结合 `theme.text_color_regular` 降低长篇阅读时的眩光对比。当窗口宽度收缩至移动端阈值（< 768px）或切换为 `IdeDense` 高密度配置时，所有字号与行高令牌会同步缩放。"
            } else {
                "Body prose defaults to 14px with a 24px line height under Standard density, pairing `theme.text_color_regular` for comfortable reading contrast. When the viewport narrows below 768px or switches into `IdeDense`, every scale token adapts cohesively without clipping."
            })
            .w_full()
            .min_w(0.0)
            .font(theme.font_base())
            .color(theme.text_color_regular)
            .wrap()
            .selectable(true)
            .selection_color(sel_tint),
        )
        .child(
            text(if is_zh {
                "你可以直接拖选此段落中的任意中文、English、符号或 Emoji（🚀 🎨 ✅）并复制。技术文档中的代码示例使用 `theme.font_code()` 等宽字体渲染："
            } else {
                "Drag to select and copy any English, 中文, punctuation, or Emoji (🚀 🎨 ✅) inside this group. Inline technical references and API snippets use `theme.font_code()`:"
            })
            .w_full()
            .min_w(0.0)
            .font(theme.font_base())
            .color(theme.text_color_regular)
            .wrap()
            .selectable(true)
            .selection_color(sel_tint),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(12.0)
                .radius(theme.border_radius_base)
                .fill(theme.fill_color_light)
                .border(1.0, theme.border_color_lighter)
                .child(
                    text("let price_style = cx.theme().font_tabular(cx.theme().font_size_base);")
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_code())
                        .color(theme.text_color_primary)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .pt(4.0)
                .child(
                    text("text_color_primary")
                        .font(theme.font_sm())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text("text_color_regular")
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text("text_color_secondary")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    text("text_color_placeholder")
                        .font(theme.font_sm())
                        .color(theme.text_color_placeholder)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
        )
}

const TYPOGRAPHY_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "font_size_extra_large", desc: "Main Title (--el-font-size-extra-large)", ty: "f32", default: "20.0" },
    ApiRow { name: "font_size_large", desc: "Title (--el-font-size-large)", ty: "f32", default: "18.0" },
    ApiRow { name: "font_size_medium", desc: "Small Title (--el-font-size-medium)", ty: "f32", default: "16.0" },
    ApiRow { name: "font_size_base", desc: "Body (--el-font-size-base)", ty: "f32", default: "14.0" },
    ApiRow { name: "font_size_small", desc: "Body small (--el-font-size-small)", ty: "f32", default: "13.0" },
    ApiRow { name: "font_size_extra_small", desc: "Supplementary (--el-font-size-extra-small)", ty: "f32", default: "12.0" },
    ApiRow { name: "font_weight_primary", desc: "Primary UI weight (--el-font-weight-primary)", ty: "f32", default: "500.0" },
    ApiRow { name: "font_weight_bold", desc: "Bold emphasis weight", ty: "f32", default: "700.0" },
    ApiRow { name: "font_line_height_primary", desc: "Primary line height token", ty: "f32", default: "24.0" },
    ApiRow { name: "line_height_base", desc: "Density-scaled base line height", ty: "f32", default: "24.0" },
    ApiRow { name: "line_height_sm", desc: "Density-scaled small line height", ty: "f32", default: "20.0" },
    ApiRow { name: "line_height_lg", desc: "Density-scaled medium line height", ty: "f32", default: "26.0" },
    ApiRow { name: "font_tabular(size)", desc: "Tabular numerals ('tnum' 1) TextStyle helper", ty: "TextStyle", default: "—" },
    ApiRow { name: "font_code()", desc: "SystemMono code TextStyle helper", ty: "TextStyle", default: "13px" },
    ApiRow { name: "heading(level)", desc: "SemiBold (600) heading styles 1..=5", ty: "TextStyle", default: "32..16px" },
    ApiRow { name: "default_font_families()", desc: "Platform (sans, mono) stack with CJK + Emoji", ty: "(&str, &str)", default: "OS" },
];
