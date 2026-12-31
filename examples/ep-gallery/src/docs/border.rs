//! Interactive Element Plus `2.14.10` `Border` design token documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/border/{border,radius,shadow}.vue` and
//! `packages/theme-chalk/src/{common,dark}/var.scss`.

use element_plus_rune::configuration::ConfigProvider as ConfigProviderWidget;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use element_plus_rune::types::to_hex;
use rune::{Cursor, El, Family, Shadow, TextStyle, TxHandler, col, el, row, text};

use crate::docs::{demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_KEY_COPIED: &str = "ep-doc-border/copied";
const STORE_KEY_COUNT: &str = "ep-doc-border/copy-count";

#[derive(Clone, Copy)]
struct BorderTokenRow {
    field: &'static str,
    css_var: &'static str,
    light: &'static str,
    dark: &'static str,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "我们对边框进行统一规范，可用于按钮、卡片、弹窗等组件里；完整对齐 Element Plus 2.14.10 的边框样式、圆角与阴影令牌，并实时响应明暗主题切换。"
    } else {
        "We standardize the borders that can be used in buttons, cards, pop-ups and other components, matching Element Plus 2.14.10 border styles, radii, and elevation shadows with live light/dark adaptation."
    };

    let copied = cx
        .store()
        .get_or_insert_with(cx.scope(), STORE_KEY_COPIED, || Option::<String>::None);
    let copy_count = cx
        .store()
        .get_or_insert_with(cx.scope(), STORE_KEY_COUNT, || 0usize);

    let status_strip = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            if theme.dark {
                if is_zh { "当前模式：暗色" } else { "Mode: Dark" }
            } else if is_zh {
                "当前模式：亮色"
            } else {
                "Mode: Light"
            },
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!("border-width: {:.0}px", theme.border_width),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            &format!("radius-base: {:.0}px", theme.border_radius_base),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(match copied {
            Some(val) => pill_badge(
                &format!(
                    "{} {val} (#{copy_count})",
                    if is_zh { "已复制" } else { "Copied" }
                ),
                theme.success.light_9,
                theme.success.base,
                Some(theme.success.light_5),
                cx,
            ),
            None => text(if is_zh {
                "点击任意边框色阶、圆角或阴影卡片可复制 CSS 变量"
            } else {
                "Click any border color swatch, radius card, or shadow card to copy its token"
            })
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        });

    col()
        .key("ep-doc-border")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_strip)
        .child(demo_card(
            "border-demo-style",
            if is_zh { "边框样式 (border)" } else { "Border style" },
            if is_zh {
                "提供实线、虚线与点线样式，并展示实时响应明暗模式的 6 级边框色阶。"
            } else {
                "Solid (1px), dashed (2px), and dotted (2px) border styles plus the 6 live Element Plus border color levels."
            },
            build_border_styles(cx),
            cx,
        ))
        .child(demo_card(
            "border-demo-radius",
            if is_zh { "圆角 (radius)" } else { "Radius" },
            if is_zh {
                "包含无圆角 (0px)、小圆角 (2px)、大圆角/基础圆角 (4px)、圆角按钮 (20px) 与正圆 (ConcentricRing)。"
            } else {
                "None (0px), small (2px), base/large (4px), round (20px), and circle (100% rendered via borderless ConcentricRing)."
            },
            build_radius_demo(cx),
            cx,
        ))
        .child(demo_card(
            "border-demo-shadow",
            if is_zh { "阴影 (shadow)" } else { "Shadow" },
            if is_zh {
                "完整对齐官方 base / light / lighter / dark 4 档扩散阴影（blur > 0 + .shadow_outside()）。"
            } else {
                "Official base, light, lighter, and dark diffused shadows rendered with blur > 0.0 and .shadow_outside()."
            },
            build_shadow_demo(cx),
            cx,
        ))
        .child(demo_card(
            "border-demo-theme-compare",
            if is_zh {
                "明暗主题适配对比"
            } else {
                "Light & Dark Adaptation"
            },
            if is_zh {
                "通过嵌套 ConfigProvider 并排对比亮色 (#FFFFFF) 与暗色 (#141414) 表面下的边框与阴影表现。"
            } else {
                "Side-by-side preview via nested ConfigProvider comparing border contrast and diffused shadows on #FFFFFF (light) vs #141414 (dark)."
            },
            build_light_dark_comparison(cx),
            cx,
        ))
        .child(border_token_table(
            if is_zh {
                "边框、圆角与阴影令牌"
            } else {
                "Border, Radius & Shadow Tokens"
            },
            BORDER_TOKEN_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "border" => build_border_styles(cx),
        "radius" => build_radius_demo(cx),
        "shadow" => build_shadow_demo(cx),
        _ => return None,
    })
}

fn mono_style(theme: &ElTheme) -> TextStyle {
    TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono)
}

fn copy_token_handler(cx: &UiCtx, token: String) -> TxHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let host = std::rc::Rc::clone(cx.host());
    TxHandler::from_erased(move |_, tx| {
        let _ = host.request_write_clipboard(&token, tx);
        store.set(&scope, STORE_KEY_COPIED, Some(token.clone()));
        store.update(&scope, STORE_KEY_COUNT, || 0usize, |c| *c = c.saturating_add(1));
    })
}

fn build_border_styles(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let mono = mono_style(theme);

    let header = row()
        .w_full()
        .min_w(0.0)
        .py(10.0)
        .px(12.0)
        .gap(16.0)
        .center_y()
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(88.0).shrink_by(0.0).child(
                text(if is_zh { "名称" } else { "Name" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(84.0).shrink_by(0.0).child(
                text(if is_zh { "粗细" } else { "Thickness" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(0.0).child(
                text(if is_zh { "示例" } else { "Demo" })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let style_rows: [(&str, f32, Option<(f32, f32)>, &str); 3] = [
        ("Solid", 1.0, None, "border-top: 1px solid var(--el-border-color)"),
        (
            "Dashed",
            2.0,
            Some((6.0, 4.0)),
            "border-top: 2px dashed var(--el-border-color)",
        ),
        (
            "Dotted",
            2.0,
            Some((2.0, 3.0)),
            "border-top: 2px dotted var(--el-border-color)",
        ),
    ];

    let rows_el = style_rows.into_iter().enumerate().map(|(idx, (name, thickness, dash, spec))| {
        let mut line = el()
            .w_full()
            .h(thickness)
            .border_sides([thickness, 0.0, 0.0, 0.0], theme.border_color);
        if let Some((dash_len, gap_len)) = dash {
            line = line.border_dash(dash_len, gap_len);
        }

        row()
            .key(format!("border-style-row-{name}"))
            .w_full()
            .min_w(0.0)
            .py(14.0)
            .px(12.0)
            .gap(16.0)
            .center_y()
            .fill(theme.bg_color)
            .border_sides(
                [0.0, 0.0, if idx + 1 < style_rows.len() { 1.0 } else { 0.0 }, 0.0],
                theme.border_color_lighter,
            )
            .child(
                el().w(88.0).shrink_by(0.0).child(
                    text(name)
                        .font(theme.font_base())
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(84.0).shrink_by(0.0).child(
                    text(format!("{thickness:.0}px"))
                        .font(mono)
                        .color(theme.text_color_regular)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(6.0)
                    .child(line)
                    .child(
                        text(spec)
                            .font(mono)
                            .color(theme.text_color_secondary)
                            .wrap()
                            .selectable(true)
                            .selection_color(sel_tint),
                    ),
            )
    });

    let color_levels = [
        ("Darker", "--el-border-color-darker", theme.border_color_darker),
        ("Dark", "--el-border-color-dark", theme.border_color_dark),
        ("Base", "--el-border-color", theme.border_color),
        ("Light", "--el-border-color-light", theme.border_color_light),
        ("Lighter", "--el-border-color-lighter", theme.border_color_lighter),
        (
            "Extra Light",
            "--el-border-color-extra-light",
            theme.border_color_extra_light,
        ),
        ("Hover", "--el-border-color-hover", theme.border_color_hover),
    ];

    let swatches = row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(10.0)
        .children(color_levels.into_iter().map(|(label, css_var, color)| {
            let hex_str = to_hex(color);
            col()
                .key(format!("border-color-swatch-{css_var}"))
                .role("button")
                .label(format!("{label} {css_var} {hex_str}"))
                .grow(1.0)
                .min_w(136.0)
                .padding(10.0)
                .gap(6.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .hover_fill(theme.fill_color_lighter)
                .hover_border(theme.border_color_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5)
                .on_press(copy_token_handler(cx, format!("{css_var}: {hex_str}")))
                .child(
                    el().w_full()
                        .h(20.0)
                        .radius(theme.border_radius_small)
                        .fill(color)
                        .border(1.0, theme.border_color_extra_light),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(4.0)
                        .child(
                            text(label)
                                .font(theme.font_sm())
                                .color(theme.text_color_primary),
                        )
                        .child(
                            text(hex_str)
                                .font(theme.font_tabular(theme.font_size_extra_small))
                                .color(theme.text_color_secondary),
                        ),
                )
                .child(
                    text(css_var)
                        .font(mono)
                        .color(theme.text_color_secondary)
                        .truncate()
                        .max_w(180.0),
                )
        }));

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .selection_group(true)
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter)
                .clip_x()
                .child(header)
                .children(rows_el),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh {
                        "边框色阶（随明暗模式自动派生）"
                    } else {
                        "Border Color Levels (live light/dark palette)"
                    })
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
                )
                .child(swatches),
        )
}

fn build_radius_demo(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let mono = mono_style(theme);

    let items: [(&str, &str, String, f32, bool); 5] = [
        (
            if is_zh { "无圆角" } else { "No Radius" },
            "none",
            "0px".to_owned(),
            0.0,
            false,
        ),
        (
            if is_zh { "小圆角" } else { "Small Radius" },
            "--el-border-radius-small",
            format!("{:.0}px", theme.border_radius_small),
            theme.border_radius_small,
            false,
        ),
        (
            if is_zh { "大圆角 (base)" } else { "Large / Base Radius" },
            "--el-border-radius-base",
            format!("{:.0}px", theme.border_radius_base),
            theme.border_radius_base,
            false,
        ),
        (
            if is_zh { "圆角 (round)" } else { "Round Radius" },
            "--el-border-radius-round",
            format!("{:.0}px", theme.border_radius_round),
            theme.border_radius_round,
            false,
        ),
        (
            if is_zh { "正圆 (circle)" } else { "Circle Radius" },
            "--el-border-radius-circle",
            "100%".to_owned(),
            theme.border_radius_circle,
            true,
        ),
    ];

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(12.0)
        .children(items.into_iter().map(|(title, css_var, display_val, rad, is_circle)| {
            let copy_val = if css_var == "none" {
                "border-radius: 0px".to_owned()
            } else {
                format!("border-radius: var({css_var})")
            };
            let swatch = if is_circle {
                // Anti-aliased borderless concentric ring (avoids thin circular border aliasing).
                row().w_full().h(44.0).center_y().child(
                    ConcentricRing::new(40.0, 1.0, theme.border_color, theme.bg_color)
                        .key("border-radius-circle-ring")
                        .build(),
                )
            } else {
                el().key(format!("border-radius-box-{title}"))
                    .w_full()
                    .h(40.0)
                    .radius(rad)
                    .fill(theme.fill_color_lighter)
                    .border(1.0, theme.border_color)
            };

            col()
                .key(format!("border-radius-card-{css_var}"))
                .role("button")
                .label(format!("{title} {display_val}"))
                .grow(1.0)
                .min_w(148.0)
                .padding(14.0)
                .gap(8.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .hover_fill(theme.fill_color_lighter)
                .hover_border(theme.border_color_hover)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5)
                .on_press(copy_token_handler(cx, copy_val))
                .child(
                    text(title)
                        .font(theme.font_strong())
                        .color(theme.text_color_regular),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(6.0)
                        .center_y()
                        .child(
                            text(format!("border-radius: {display_val}"))
                                .font(mono)
                                .color(theme.text_color_primary),
                        ),
                )
                .child(
                    text(css_var)
                        .font(mono)
                        .color(theme.text_color_secondary)
                        .truncate()
                        .max_w(200.0),
                )
                .child(el().w_full().pt(4.0).child(swatch))
        }))
}

fn format_shadows_css(shadows: &[Shadow]) -> String {
    shadows
        .iter()
        .map(|sh| {
            let color_str = if sh.color.a >= 0.999 {
                to_hex(sh.color)
            } else {
                format!("rgba(0,0,0,{:.2})", sh.color.a)
            };
            if sh.spread.abs() > f32::EPSILON {
                format!(
                    "{:.0}px {:.0}px {:.0}px {:.0}px {color_str}",
                    sh.x, sh.y, sh.blur, sh.spread
                )
            } else {
                format!("{:.0}px {:.0}px {:.0}px {color_str}", sh.x, sh.y, sh.blur)
            }
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn build_shadow_demo(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let mono = mono_style(theme);

    let items: [(&str, &str, &[Shadow]); 4] = [
        (
            if is_zh { "基础阴影" } else { "Basic Shadow" },
            "--el-box-shadow",
            &theme.box_shadow,
        ),
        (
            if is_zh { "浅色阴影" } else { "Light Shadow" },
            "--el-box-shadow-light",
            &theme.box_shadow_light,
        ),
        (
            if is_zh { "更浅阴影" } else { "Lighter Shadow" },
            "--el-box-shadow-lighter",
            &theme.box_shadow_lighter,
        ),
        (
            if is_zh { "深色阴影" } else { "Dark Shadow" },
            "--el-box-shadow-dark",
            &theme.box_shadow_dark,
        ),
    ];

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .justify_between()
        .gap(24.0)
        .py(20.0)
        .px(12.0)
        .children(items.into_iter().map(|(label, css_var, shadows)| {
            let layers = format_shadows_css(shadows);
            let mut swatch = el()
                .key(format!("border-shadow-swatch-{css_var}"))
                .w(120.0)
                .h(96.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color_overlay)
                .shadow_outside()
                .center()
                .child(
                    ElIcon::new(&icons::SUNNY)
                        .size(18.0)
                        .color(if theme.dark {
                            theme.text_color_secondary
                        } else {
                            theme.primary.light_3
                        })
                        .build(cx),
                );
            if theme.dark {
                swatch = swatch.border(1.0, theme.border_color_extra_light);
            }
            swatch = theme.apply_shadow(swatch, shadows);

            col()
                .key(format!("border-shadow-card-{css_var}"))
                .role("button")
                .label(format!("{label} {css_var}"))
                .grow(1.0)
                .min_w(168.0)
                .center()
                .gap(10.0)
                .py(12.0)
                .px(8.0)
                .radius(theme.border_radius_base)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5)
                .on_press(copy_token_handler(cx, format!("var({css_var})")))
                .child(swatch)
                .child(
                    text(label)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                )
                .child(
                    text(css_var)
                        .font(mono)
                        .color(theme.text_color_primary),
                )
                .child(
                    text(layers)
                        .w_full()
                        .min_w(0.0)
                        .font(mono)
                        .color(theme.text_color_secondary)
                        .wrap()
                        .align(rune::Align::Center),
                )
        }))
}

fn build_light_dark_comparison(cx: &UiCtx) -> El {
    let build_surface_card = |dark: bool| -> El {
        ConfigProviderWidget::new()
            .dark(dark)
            .child(move |scx| {
                let t = scx.theme();
                let is_zh = element_plus_rune::locale::is_zh_cn_tag(scx.locale().lang_tag());
                let mono = mono_style(t);
                let mut elevated = el()
                    .w_full()
                    .h(48.0)
                    .px(12.0)
                    .radius(t.border_radius_base)
                    .fill(t.bg_color_overlay)
                    .shadow_outside()
                    .border(1.0, t.border_color_lighter)
                    .center_y()
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .gap(8.0)
                            .child(
                                text(if is_zh { "box-shadow + border" } else { "box-shadow + border" })
                                    .font(mono)
                                    .color(t.text_color_primary),
                            )
                            .child(
                                text(to_hex(t.border_color))
                                    .font(t.font_tabular(t.font_size_extra_small))
                                    .color(t.text_color_secondary),
                            ),
                    );
                elevated = t.apply_shadow(elevated, &t.box_shadow_light);

                col()
                    .key(if dark { "border-cmp-dark" } else { "border-cmp-light" })
                    .grow(1.0)
                    .min_w(240.0)
                    .padding(18.0)
                    .gap(12.0)
                    .radius(t.border_radius_base)
                    .fill(t.bg_color)
                    .border(1.0, t.border_color)
                    .child(
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .child(
                                row()
                                    .gap(6.0)
                                    .center_y()
                                    .child(
                                        ElIcon::new(if dark { &icons::MOON } else { &icons::SUNNY })
                                            .size(14.0)
                                            .color(t.text_color_primary)
                                            .build(scx),
                                    )
                                    .child(
                                        text(if dark {
                                            if is_zh { "暗色模式 (#141414)" } else { "Dark (#141414)" }
                                        } else if is_zh {
                                            "亮色模式 (#FFFFFF)"
                                        } else {
                                            "Light (#FFFFFF)"
                                        })
                                        .font(t.font_strong())
                                        .color(t.text_color_primary),
                                    ),
                            )
                            .child(
                                text(to_hex(t.bg_color))
                                    .font(mono)
                                    .color(t.text_color_secondary),
                            ),
                    )
                    .child(
                        el().w_full()
                            .h(2.0)
                            .border_sides([2.0, 0.0, 0.0, 0.0], t.border_color)
                            .border_dash(6.0, 4.0),
                    )
                    .child(elevated)
            })
            .build(cx)
    };

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .child(build_surface_card(false))
        .child(build_surface_card(true))
}

fn border_token_table(title: &str, rows: &[BorderTokenRow], cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let headers = if is_zh {
        ["ElTheme 字段", "CSS 变量", "亮色值", "暗色值"]
    } else {
        ["ElTheme Field", "CSS Variable", "Light", "Dark"]
    };
    let mono = mono_style(theme);

    let header_row = row()
        .w_full()
        .min_w(600.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(168.0).shrink_by(0.0).child(
                text(headers[0])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(196.0).shrink_by(0.0).child(
                text(headers[1])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(110.0).child(
                text(headers[2])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(110.0).child(
                text(headers[3])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let body_rows = rows.iter().enumerate().map(|(i, r)| {
        row()
            .key(format!("border-tok-row-{i}"))
            .w_full()
            .min_w(600.0)
            .py(10.0)
            .px(12.0)
            .gap(12.0)
            .fill(theme.bg_color)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(168.0).shrink_by(0.0).child(
                    text(r.field)
                        .font(mono)
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(196.0).shrink_by(0.0).child(
                    text(r.css_var)
                        .font(mono)
                        .color(theme.primary.base)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(110.0).child(
                    text(r.light)
                        .w_full()
                        .min_w(0.0)
                        .font(mono)
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(110.0).child(
                    text(r.dark)
                        .w_full()
                        .min_w(0.0)
                        .font(mono)
                        .color(theme.text_color_secondary)
                        .wrap()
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

const BORDER_TOKEN_ROWS: &[BorderTokenRow] = &[
    BorderTokenRow {
        field: "border_width",
        css_var: "--el-border-width",
        light: "1px",
        dark: "1px",
    },
    BorderTokenRow {
        field: "border_color_darker",
        css_var: "--el-border-color-darker",
        light: "#CDD0D6",
        dark: "mix(#F5F8FF 35%, #141414)",
    },
    BorderTokenRow {
        field: "border_color_dark",
        css_var: "--el-border-color-dark",
        light: "#D4D7DE",
        dark: "mix(#F5F8FF 30%, #141414)",
    },
    BorderTokenRow {
        field: "border_color",
        css_var: "--el-border-color",
        light: "#DCDFE6",
        dark: "mix(#F5F8FF 25%, #141414)",
    },
    BorderTokenRow {
        field: "border_color_light",
        css_var: "--el-border-color-light",
        light: "#E4E7ED",
        dark: "mix(#F5F8FF 20%, #141414)",
    },
    BorderTokenRow {
        field: "border_color_lighter",
        css_var: "--el-border-color-lighter",
        light: "#EBEEF5",
        dark: "mix(#F5F8FF 15%, #141414)",
    },
    BorderTokenRow {
        field: "border_color_extra_light",
        css_var: "--el-border-color-extra-light",
        light: "#F2F6FC",
        dark: "mix(#F5F8FF 10%, #141414)",
    },
    BorderTokenRow {
        field: "border_color_hover",
        css_var: "--el-border-color-hover",
        light: "#C0C4CC",
        dark: "mix(#F0F5FF 40%, #141414)",
    },
    BorderTokenRow {
        field: "border_radius_base",
        css_var: "--el-border-radius-base",
        light: "4px",
        dark: "4px",
    },
    BorderTokenRow {
        field: "border_radius_small",
        css_var: "--el-border-radius-small",
        light: "2px",
        dark: "2px",
    },
    BorderTokenRow {
        field: "border_radius_round",
        css_var: "--el-border-radius-round",
        light: "20px",
        dark: "20px",
    },
    BorderTokenRow {
        field: "border_radius_circle",
        css_var: "--el-border-radius-circle",
        light: "100% (9999px)",
        dark: "100% (9999px)",
    },
    BorderTokenRow {
        field: "box_shadow",
        css_var: "--el-box-shadow",
        light: "0 12 32 4 rgba(0,0,0,0.04), 0 8 20 rgba(0,0,0,0.08)",
        dark: "0 12 32 4 rgba(0,0,0,0.36), 0 8 20 rgba(0,0,0,0.72)",
    },
    BorderTokenRow {
        field: "box_shadow_light",
        css_var: "--el-box-shadow-light",
        light: "0 0 12 rgba(0,0,0,0.12)",
        dark: "0 0 12 rgba(0,0,0,0.72)",
    },
    BorderTokenRow {
        field: "box_shadow_lighter",
        css_var: "--el-box-shadow-lighter",
        light: "0 0 6 rgba(0,0,0,0.12)",
        dark: "0 0 6 rgba(0,0,0,0.72)",
    },
    BorderTokenRow {
        field: "box_shadow_dark",
        css_var: "--el-box-shadow-dark",
        light: "0 16 48 16 rgba(0,0,0,0.08), 0 12 32 rgba(0,0,0,0.12), 0 8 16 -8 rgba(0,0,0,0.16)",
        dark: "0 16 48 16 rgba(0,0,0,0.72), 0 12 32 #000000, 0 8 16 -8 #000000",
    },
];
