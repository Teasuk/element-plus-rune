//! Interactive Element Plus `2.14.10` `Watermark` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/watermark/{basic,multi-line,image,custom}.vue` using
//! `element_plus_rune::others::watermark::{Watermark, WatermarkFont, WatermarkImage, WatermarkTextAlign}`.
//! The `image` demo uses the official Element Plus SVG brand logo geometry inlined offline
//! (zero network fetches at runtime).

use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::others::watermark::{
    DEFAULT_WATERMARK_FONT_GAP, DEFAULT_WATERMARK_FONT_SIZE, DEFAULT_WATERMARK_FONT_WEIGHT,
    DEFAULT_WATERMARK_GAP, DEFAULT_WATERMARK_ROTATE, DEFAULT_WATERMARK_Z_INDEX, Watermark,
    WatermarkFont, WatermarkTextAlign,
};
use element_plus_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const CUSTOM_CONFIG_KEY: &str = "ep-doc-watermark-custom-config";
const CUSTOM_CLICKS_KEY: &str = "ep-doc-watermark-custom-clicks";

/// Official Element Plus brand logo SVG from `.ref/element-plus/docs/public/images/element-plus-logo.svg`,
/// canonicalized offline (inlined `fill="#409eff"` / `fill-rule="evenodd"`, zero external refs).
const ELEMENT_PLUS_LOGO_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 153.71 38"><path fill="#409eff" fill-rule="evenodd" d="M142,26.16s.28,0,.82,0a.72.72,0,0,1,.69.41s1.08,2,1.37,2.48,0,.42-.12.41h0s-.31,0-3.45,0a4.93,4.93,0,0,1-4.54-4.54v-7H134.3V15.28c0-.36.41-.41.41-.41h2.07V12.25a.6.6,0,0,1,.41-.55l2.3-.66c.34-.1.59,0,.59.35V15h3.58c.34,0,.41.41.41.41V18h-4v6.06c0,1.76,1.93,2.07,1.93,2.07Zm-10.6,3h-2.2c-.43,0-.41-.55-.41-.55V18.45c0-.62-.83-.83-.83-.83h-4.54c-.68,0-.69.83-.69.83V28.77a.41.41,0,0,1-.41.42h-2.2c-.48,0-.41-.55-.41-.55V15.83c0-1,1.24-1.24,1.24-1.24h9.63c1,0,1.23,1.24,1.23,1.24V28.5c0,.72-.41.69-.41.69ZM115.73,23.4H107.2v2.07c0,.74,1,1,1,1H115a1.16,1.16,0,0,1,.82.42s.61,1.25.83,1.79-.41.55-.41.55H106c-1.24,0-1.51-1.52-1.51-1.52V16c0-.67,1-1,1-1h10.32c1,0,1.24,1.23,1.24,1.23v5.93c0,1-1.24,1.23-1.24,1.23Zm-1.52-4.95s-.08-.69-.68-.69h-5.65s-.68.18-.68.69V20a.69.69,0,0,0,.68.69h5.65a.9.9,0,0,0,.68-.83V18.45ZM101.28,29.19h-2.2c-.29,0-.41-.42-.41-.42V18.45c0-.64-.83-.83-.83-.83H95.78c-.58,0-.69.83-.69.83V28.77c0,.35-.41.42-.41.42h-2.2c-.31,0-.42-.42-.42-.42V18.45c0-.66-.82-.83-.82-.83H89.17c-.63,0-.68.83-.68.83V28.77a.39.39,0,0,1-.42.42h-2.2a.41.41,0,0,1-.41-.42V15.69c0-.75,1.1-1.1,1.1-1.1h13.76c1.1,0,1.37,1.38,1.37,1.38v12.8c0,.48-.41.42-.41.42Zm-20-5.79H72.8v2.07c0,.74,1,1,1,1h6.88a1.19,1.19,0,0,1,.83.42s.6,1.25.82,1.79-.41.55-.41.55H71.56c-1.24,0-1.51-1.52-1.51-1.52V16c0-.67,1-1,1-1H81.33c1,0,1.24,1.23,1.24,1.23v5.93c0,1-1.24,1.23-1.24,1.23Zm-1.51-4.95s-.09-.69-.69-.69H73.49s-.69.18-.69.69V20a.69.69,0,0,0,.69.69h5.64a.91.91,0,0,0,.69-.83V18.45ZM68,29.19H62.76a4.35,4.35,0,0,1-4.13-4c0-3.91,0-16.1,0-16.1h2.48a.79.79,0,0,1,.82.82V24.37A2.58,2.58,0,0,0,63.86,26h2.2s.72-.23,1.24.69l1.1,1.93s.08.55-.41.55Zm-26.56-.83V10.19a1,1,0,0,1,.69-1H55.05c.73,0,.42.83.42.83s-.41,1.12-.69,1.65a1,1,0,0,1-.83.55H45.56a.77.77,0,0,0-.83.69v4.54h9.5c.55,0,.27.69.27.69s-.71,1.52-1,1.93a1.05,1.05,0,0,1-.83.41h-8v4.82a.91.91,0,0,0,.69.83h8.81a.85.85,0,0,1,.82.41l1.24,1.93c.37.56-.14.69-.14.69H42.26C41.68,29.19,41.43,28.36,41.43,28.36Zm-8.14-1.14c0,1.57-.83,1.93-.83,1.93S18.32,37.31,17.4,37.83a1.68,1.68,0,0,1-1.52,0S1.09,29.25.55,28.87a1.29,1.29,0,0,1-.55-1s0-17,0-17.78S1,8.76,1,8.76L15.75.21a2,2,0,0,1,1.79,0S30.6,7.8,32,8.62a2.08,2.08,0,0,1,1.25,2.06s0,15.07,0,16.54Zm-5.9-17c-3-1.74-10.16-5.87-10.16-5.87a1.58,1.58,0,0,0-1.41,0L4.22,11s-.77.46-.76,1.08S3.46,26,3.46,26a1,1,0,0,0,.43.75c.43.3,12,7,12,7a1.3,1.3,0,0,0,1.19,0c.72-.4,11.82-6.79,11.82-6.79s.65-.28.65-1.51c0-.36,0-1.74,0-3.47L16.53,29.88v-3a3,3,0,0,1,1-2.07l11.56-7a2.49,2.49,0,0,0,.55-1.46c0-1.27,0-2.37,0-3.07L16.53,21.2V18a2.17,2.17,0,0,1,.83-1.79Z"/><path fill="#409eff" fill-rule="evenodd" d="M150.32,11.21h-2.24v-5c0-.11.12-.21.29-.24l1.44-.26c.26,0,.51.07.51.24Z"/><path fill="#409eff" fill-rule="evenodd" d="M148.08,9h2.24v5.11c0,.11-.11.21-.28.25l-1.45.26c-.26.05-.51-.07-.51-.24Z"/><path fill="#409eff" d="M145.09,9h8.22a.4.4,0,0,1,.4.4v1.85a0,0,0,0,1,0,0h-9a0,0,0,0,1,0,0V9.36A.4.4,0,0,1,145.09,9Z"/></svg>"##;

const CONTENT_PRESETS: [(&str, &str); 4] = [
    ("Element Plus", "Element Plus"),
    ("Rune", "Element Plus Rune"),
    ("Confidential", "Confidential"),
    ("Draft", "内部资料 · Draft"),
];

const ROTATE_PRESETS: [f32; 5] = [-45.0, -22.0, 0.0, 22.0, 45.0];
const GAP_PRESETS: [(f32, f32); 4] = [(60.0, 60.0), (100.0, 100.0), (140.0, 80.0), (180.0, 140.0)];
const FONT_SIZE_PRESETS: [f32; 5] = [12.0, 16.0, 20.0, 24.0, 32.0];
const OFFSET_PRESETS: [(Option<(f32, f32)>, &str); 3] = [
    (None, "Auto (gap/2)"),
    (Some((24.0, 24.0)), "24, 24"),
    (Some((80.0, 60.0)), "80, 60"),
];
const ALIGN_PRESETS: [(WatermarkTextAlign, &str); 3] = [
    (WatermarkTextAlign::Left, "Left"),
    (WatermarkTextAlign::Center, "Center"),
    (WatermarkTextAlign::Right, "Right"),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ColorPreset {
    #[default]
    Auto,
    Primary,
    Success,
    Danger,
}

impl ColorPreset {
    const ALL: [Self; 4] = [Self::Auto, Self::Primary, Self::Success, Self::Danger];

    const fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Primary => "Primary",
            Self::Success => "Success",
            Self::Danger => "Danger",
        }
    }

    fn resolve(self) -> Option<Color> {
        match self {
            Self::Auto => None,
            Self::Primary => Some(rgba(64, 158, 255, 0.24)),
            Self::Success => Some(rgba(103, 194, 58, 0.24)),
            Self::Danger => Some(rgba(245, 108, 108, 0.24)),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct WatermarkCustomConfig {
    content_idx: usize,
    rotate: f32,
    gap: (f32, f32),
    font_size: f32,
    font_weight: f32,
    italic: bool,
    text_align: WatermarkTextAlign,
    z_index: i32,
    offset: Option<(f32, f32)>,
    color: ColorPreset,
}

impl Default for WatermarkCustomConfig {
    fn default() -> Self {
        Self {
            content_idx: 0,
            rotate: DEFAULT_WATERMARK_ROTATE,
            gap: DEFAULT_WATERMARK_GAP,
            font_size: DEFAULT_WATERMARK_FONT_SIZE,
            font_weight: DEFAULT_WATERMARK_FONT_WEIGHT,
            italic: false,
            text_align: WatermarkTextAlign::Center,
            z_index: DEFAULT_WATERMARK_Z_INDEX,
            offset: None,
            color: ColorPreset::Auto,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "在页面或指定区域添加文字水印，完整对齐 Element Plus 2.14.10 的默认参数、亮暗自动配色、指针穿透与零帧率静止渲染（0 FPS idle）。"
    } else {
        "Add staggered text watermarks over containers matching Element Plus 2.14.10 defaults, automatic light/dark ink, pointer pass-through, and strictly 0 FPS idle rendering."
    };

    col()
        .key("ep-doc-watermark")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "wm-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Default single-line watermark (`\"Element Plus\"`, `rotate = -22°`, `gap = [100, 100]`). Automatically adapts between `rgba(0,0,0,0.15)` in light mode and `rgba(255,255,255,0.15)` in dark mode.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "wm-demo-multi-line",
            if is_zh { "多行水印 (multi-line)" } else { "Multi-line watermark" },
            "Pass multiple strings via `lines(vec![...])` with `font_gap` (`3px` default) between lines.",
            build_multi_line(cx),
            cx,
        ))
        .child(demo_card(
            "wm-demo-image",
            if is_zh { "图片水印 (image)" } else { "Image watermark" },
            "Offline SVG brand logo matching Element Plus `image.vue` (`width = 130`, `height = 30`, `500px` container, `rotate = -22°`, `gap = [100, 100]`). Zero runtime network fetches; adapts cleanly in light and dark modes.",
            build_image(cx),
            cx,
        ))
        .child(demo_card(
            "wm-demo-custom",
            if is_zh { "自定义配置 (custom)" } else { "Custom configuration" },
            "Interactive controls backed by `WidgetStore` for content, rotation, gap, font size, weight, italic, alignment, color tint, z-index layer, and offset. Click the inner button to confirm pointer pass-through.",
            build_custom(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Watermark 属性" } else { "Watermark Attributes" },
            WATERMARK_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "WatermarkFont 属性" } else { "WatermarkFont Attributes" },
            WATERMARK_FONT_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "multi-line" => build_multi_line(cx),
        "image" => build_image(cx),
        "custom" => build_custom(cx),
        _ => return None,
    })
}

fn preview_surface(key: &str, height: f32, body: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .key(key.to_owned())
        .w_full()
        .min_w(0.0)
        .h(height)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_blank)
        .border(1.0, theme.border_color_lighter)
        .child(body)
}

fn build_basic(cx: &UiCtx) -> El {
    Watermark::new()
        .key("wm-basic")
        .child(preview_surface(
            "wm-basic-surface",
            360.0,
            el().w_full().h_full(),
            cx,
        ))
        .build(cx)
}

fn build_multi_line(cx: &UiCtx) -> El {
    Watermark::new()
        .key("wm-multi-line")
        .lines(vec!["Element+".to_owned(), "Element Plus".to_owned()])
        .child(preview_surface(
            "wm-multi-line-surface",
            360.0,
            el().w_full().h_full(),
            cx,
        ))
        .build(cx)
}

fn build_image(cx: &UiCtx) -> El {
    let opacity = if cx.theme().dark { 0.30 } else { 0.22 };
    Watermark::new()
        .key("wm-image")
        .width(130.0)
        .height(30.0)
        .image(ELEMENT_PLUS_LOGO_SVG)
        .opacity(opacity)
        .child(preview_surface(
            "wm-image-surface",
            500.0,
            el().w_full().h_full(),
            cx,
        ))
        .build(cx)
}

fn update_config(
    store: &WidgetStore,
    scope: &str,
    f: impl FnOnce(&mut WatermarkCustomConfig),
) {
    store.update(
        scope,
        CUSTOM_CONFIG_KEY,
        WatermarkCustomConfig::default,
        f,
    );
}

fn option_group(label: &str, controls: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .min_w(0.0)
        .gap(6.0)
        .child(
            text(label.to_owned())
                .font(theme.font_strong())
                .color(theme.text_color_regular),
        )
        .child(controls)
}

fn build_custom(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_mobile = theme.screens().is_mobile();
    let sel_tint = theme.primary.base.alpha(0.22);

    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let cfg = store.get_or_insert_with(
        &scope,
        CUSTOM_CONFIG_KEY,
        WatermarkCustomConfig::default,
    );
    let inner_clicks = store.get_or_insert_with(&scope, CUSTOM_CLICKS_KEY, || 0_usize);
    let content_text = CONTENT_PRESETS
        .get(cfg.content_idx)
        .map_or(CONTENT_PRESETS[0].1, |&(_, text_val)| text_val);

    let mut font = WatermarkFont::new()
        .font_size(cfg.font_size)
        .font_weight(cfg.font_weight)
        .font_gap(DEFAULT_WATERMARK_FONT_GAP)
        .text_align(cfg.text_align)
        .italic(cfg.italic);
    if let Some(tint) = cfg.color.resolve() {
        font = font.color(tint);
    }

    let inner_card = col()
        .key("wm-custom-surface")
        .w_full()
        .min_w(0.0)
        .h(if is_mobile { 320.0 } else { 420.0 })
        .padding(if is_mobile { 16.0 } else { 24.0 })
        .gap(14.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_blank)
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
                    text("Element Plus Rune")
                        .font(theme.heading(3))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(pill_badge(
                    if cfg.z_index < 0 {
                        "z-index: -1 (behind)"
                    } else {
                        "z-index: 9 (above)"
                    },
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
        )
        .child(
            text(if is_zh {
                "原生 GPU 渲染组件库；水印层标记为 inert，不拦截鼠标点击与文字选择，静止时保持 0 FPS。"
            } else {
                "A native GPU-rendered component library for designers and developers. The watermark overlay is inert so pointer hits and text selection pass directly through at 0 FPS idle."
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
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    ElIcon::new(&icons::ELEMENT_PLUS)
                        .size(28.0)
                        .color(theme.primary.base)
                        .build(cx),
                )
                .child(
                    Button::new(if is_zh {
                        format!("穿透点击测试 ({inner_clicks})")
                    } else {
                        format!("Click through ({inner_clicks})")
                    })
                    .key("wm-custom-click-through")
                    .primary()
                    .on_press_any({
                        let store = store.clone();
                        let scope = scope.clone();
                        move |_| {
                            store.update(&scope, CUSTOM_CLICKS_KEY, || 0_usize, |c| *c += 1);
                        }
                    })
                    .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(pill_badge(
                    &format!("rotate: {:.0}°", cfg.rotate),
                    theme.fill_color_light,
                    theme.text_color_regular,
                    Some(theme.border_color_lighter),
                    cx,
                ))
                .child(pill_badge(
                    &format!("gap: [{:.0}, {:.0}]", cfg.gap.0, cfg.gap.1),
                    theme.fill_color_light,
                    theme.text_color_regular,
                    Some(theme.border_color_lighter),
                    cx,
                ))
                .child(pill_badge(
                    &format!("fontSize: {:.0}px", cfg.font_size),
                    theme.fill_color_light,
                    theme.text_color_regular,
                    Some(theme.border_color_lighter),
                    cx,
                )),
        );

    let mut watermark = Watermark::new()
        .key("wm-custom")
        .content(content_text)
        .rotate(cfg.rotate)
        .gap(cfg.gap.0, cfg.gap.1)
        .z_index(cfg.z_index)
        .font(font)
        .child(inner_card);
    if let Some((ox, oy)) = cfg.offset {
        watermark = watermark.offset(ox, oy);
    }

    let preview = el()
        .key("wm-custom-preview")
        .w_full()
        .min_w(0.0)
        .child(watermark.build(cx));

    let content_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(CONTENT_PRESETS.iter().enumerate().map(|(idx, &(lbl, _))| {
            let active = cfg.content_idx == idx;
            Button::new(lbl)
                .key(format!("wm-cfg-content-{idx}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.content_idx = idx)
                })
                .build(cx)
        }));

    let rotate_controls = row()
        .flex_wrap()
        .gap(6.0)
        .center_y()
        .child(
            Button::new("-10°")
                .key("wm-cfg-rot-dec")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        update_config(&store, &scope, |c| {
                            c.rotate = (c.rotate - 10.0).clamp(-180.0, 180.0);
                        })
                    }
                })
                .build(cx),
        )
        .children(ROTATE_PRESETS.into_iter().map(|deg| {
            let active = (cfg.rotate - deg).abs() < 0.01;
            Button::new(format!("{deg:.0}°"))
                .key(format!("wm-cfg-rot-{deg:.0}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.rotate = deg)
                })
                .build(cx)
        }))
        .child(
            Button::new("+10°")
                .key("wm-cfg-rot-inc")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        update_config(&store, &scope, |c| {
                            c.rotate = (c.rotate + 10.0).clamp(-180.0, 180.0);
                        })
                    }
                })
                .build(cx),
        );

    let gap_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(GAP_PRESETS.into_iter().map(|(gx, gy)| {
            let active = (cfg.gap.0 - gx).abs() < 0.01 && (cfg.gap.1 - gy).abs() < 0.01;
            Button::new(format!("{gx:.0}×{gy:.0}"))
                .key(format!("wm-cfg-gap-{gx:.0}-{gy:.0}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.gap = (gx, gy))
                })
                .build(cx)
        }));

    let font_size_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(FONT_SIZE_PRESETS.into_iter().map(|sz| {
            let active = (cfg.font_size - sz).abs() < 0.01;
            Button::new(format!("{sz:.0}px"))
                .key(format!("wm-cfg-fs-{sz:.0}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.font_size = sz)
                })
                .build(cx)
        }));

    let style_controls = row()
        .flex_wrap()
        .gap(6.0)
        .child(
            Button::new("Normal 400")
                .key("wm-cfg-fw-400")
                .size(ComponentSize::Small)
                .primary()
                .plain((cfg.font_weight - 400.0).abs() > 0.01)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.font_weight = 400.0)
                })
                .build(cx),
        )
        .child(
            Button::new("Bold 700")
                .key("wm-cfg-fw-700")
                .size(ComponentSize::Small)
                .primary()
                .plain((cfg.font_weight - 700.0).abs() > 0.01)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.font_weight = 700.0)
                })
                .build(cx),
        )
        .child(
            Button::new("Italic")
                .key("wm-cfg-italic")
                .size(ComponentSize::Small)
                .primary()
                .plain(!cfg.italic)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.italic = !c.italic)
                })
                .build(cx),
        );

    let align_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(ALIGN_PRESETS.into_iter().map(|(align, lbl)| {
            let active = cfg.text_align == align;
            Button::new(lbl)
                .key(format!("wm-cfg-align-{lbl}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.text_align = align)
                })
                .build(cx)
        }));

    let color_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(ColorPreset::ALL.into_iter().map(|preset| {
            let active = cfg.color == preset;
            let mut btn = Button::new(preset.label())
                .key(format!("wm-cfg-color-{}", preset.label()))
                .size(ComponentSize::Small)
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.color = preset)
                });
            btn = match preset {
                ColorPreset::Auto | ColorPreset::Primary => btn.primary(),
                ColorPreset::Success => btn.color(theme.success.base).dark(theme.dark),
                ColorPreset::Danger => btn.color(theme.danger.base).dark(theme.dark),
            };
            btn.build(cx)
        }));

    let layer_controls = row()
        .flex_wrap()
        .gap(6.0)
        .child(
            Button::new("Above (z=9)")
                .key("wm-cfg-z-above")
                .size(ComponentSize::Small)
                .primary()
                .plain(cfg.z_index < 0)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.z_index = 9)
                })
                .build(cx),
        )
        .child(
            Button::new("Behind (z=-1)")
                .key("wm-cfg-z-behind")
                .size(ComponentSize::Small)
                .primary()
                .plain(cfg.z_index >= 0)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.z_index = -1)
                })
                .build(cx),
        );

    let offset_controls = row()
        .flex_wrap()
        .gap(6.0)
        .children(OFFSET_PRESETS.into_iter().enumerate().map(|(idx, (off, lbl))| {
            let active = cfg.offset == off;
            Button::new(lbl)
                .key(format!("wm-cfg-offset-{idx}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| update_config(&store, &scope, |c| c.offset = off)
                })
                .build(cx)
        }));

    let controls_panel = col()
        .key("wm-custom-controls")
        .min_w(0.0)
        .gap(12.0)
        .pl(if is_mobile { 0.0 } else { 18.0 })
        .pt(if is_mobile { 12.0 } else { 0.0 })
        .border_sides(
            if is_mobile {
                [1.0, 0.0, 0.0, 0.0]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            },
            theme.border_color_lighter,
        )
        .child(option_group(
            if is_zh { "水印内容 (Content)" } else { "Content" },
            content_controls,
            cx,
        ))
        .child(option_group(
            &format!(
                "{}: {:.0}°",
                if is_zh { "旋转角度 (Rotate)" } else { "Rotate" },
                cfg.rotate
            ),
            rotate_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "水印间距 (Gap)" } else { "Gap [x, y]" },
            gap_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "字号 (FontSize)" } else { "Font size" },
            font_size_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "字重与斜体 (Style)" } else { "Font weight & style" },
            style_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "对齐方式 (TextAlign)" } else { "Text align" },
            align_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "颜色 (Color)" } else { "Color tint" },
            color_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "层级 (zIndex)" } else { "Layer (z_index)" },
            layer_controls,
            cx,
        ))
        .child(option_group(
            if is_zh { "偏移量 (Offset)" } else { "Offset" },
            offset_controls,
            cx,
        ))
        .child(
            row().pt(4.0).child(
                Button::new(if is_zh { "重置参数" } else { "Reset" })
                    .key("wm-cfg-reset")
                    .size(ComponentSize::Small)
                    .icon(&icons::REFRESH_LEFT)
                    .on_press_any({
                        let store = store.clone();
                        let scope = scope.clone();
                        move |_| {
                            store.set(
                                &scope,
                                CUSTOM_CONFIG_KEY,
                                WatermarkCustomConfig::default(),
                            );
                        }
                    })
                    .build(cx),
            ),
        );

    if is_mobile {
        col()
            .w_full()
            .min_w(0.0)
            .gap(16.0)
            .child(preview)
            .child(controls_panel.w_full())
    } else {
        row()
            .w_full()
            .min_w(0.0)
            .gap(18.0)
            .items_start()
            .child(el().grow(1.0).min_w(260.0).child(preview))
            .child(controls_panel.w(320.0).shrink_by(0.0))
    }
}

const WATERMARK_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "content", desc: "Single-line watermark text content", ty: "impl Into<String>", default: "\"Element Plus\"" },
    ApiRow { name: "lines", desc: "Multi-line watermark text content", ty: "Vec<String>", default: "[\"Element Plus\"]" },
    ApiRow { name: "image", desc: "Offline image source (SVG, bytes, IconSource, Pixels)", ty: "impl Into<WatermarkImage>", default: "None" },
    ApiRow { name: "image_renderer", desc: "Custom per-tile renderer callback", ty: "Fn(&UiCtx, f32, f32) -> El", default: "None" },
    ApiRow { name: "width", desc: "Watermark stamp width in logical px", ty: "f32", default: "120.0" },
    ApiRow { name: "height", desc: "Watermark stamp height in logical px", ty: "f32", default: "64.0" },
    ApiRow { name: "rotate", desc: "Rotation angle in degrees (-180..=180)", ty: "f32", default: "-22.0" },
    ApiRow { name: "z_index", desc: "Overlay stacking (>= 0 above, < 0 behind)", ty: "i32", default: "9" },
    ApiRow { name: "gap", desc: "Horizontal and vertical tile spacing", ty: "(f32, f32)", default: "(100.0, 100.0)" },
    ApiRow { name: "offset", desc: "Top-left offset; defaults to gap / 2", ty: "Option<(f32, f32)>", default: "None" },
    ApiRow { name: "opacity", desc: "Overlay opacity clamped to 0.0..=1.0", ty: "f32", default: "1.0" },
    ApiRow { name: "font", desc: "Watermark typography configuration", ty: "WatermarkFont", default: "default()" },
    ApiRow { name: "child", desc: "Content element wrapped by watermark", ty: "El", default: "empty" },
    ApiRow { name: "key", desc: "Stable key prefix for overlay/content", ty: "impl Into<String>", default: "None" },
];

const WATERMARK_FONT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "color", desc: "Text color; auto dark/light 15% ink if None", ty: "Option<Color>", default: "None" },
    ApiRow { name: "font_size", desc: "Font size in logical points (8..=96)", ty: "f32", default: "16.0" },
    ApiRow { name: "font_weight", desc: "Numeric font weight (100..=900)", ty: "f32", default: "400.0" },
    ApiRow { name: "font_family", desc: "Optional font family name or list", ty: "Option<String>", default: "None" },
    ApiRow { name: "text_align", desc: "Horizontal alignment inside each stamp", ty: "WatermarkTextAlign", default: "Center" },
    ApiRow { name: "font_gap", desc: "Vertical spacing between multi-line rows", ty: "f32", default: "3.0" },
    ApiRow { name: "italic", desc: "Render watermark text in italic style", ty: "bool", default: "false" },
];
