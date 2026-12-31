//! Interactive Element Plus `2.14.10` `Avatar` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/avatar/{basic,types,fit,fallback,group}.vue`.

use std::sync::OnceLock;

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::{Avatar, AvatarFit, AvatarGroup, AvatarShape, AvatarSize};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, Pixels, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const FALLBACK_ERROR_KEY: &str = "doc-avatar-fallback-error";
const GROUP_DARK_EFFECT_KEY: &str = "doc-avatar-group-dark-effect";

static CIRCLE_AVATAR_PX: OnceLock<Pixels> = OnceLock::new();
static SQUARE_AVATAR_PX: OnceLock<Pixels> = OnceLock::new();
static LANDSCAPE_PX: OnceLock<Pixels> = OnceLock::new();
static FALLBACK_PX: OnceLock<Pixels> = OnceLock::new();

fn circle_avatar_pixels() -> Pixels {
    CIRCLE_AVATAR_PX
        .get_or_init(|| make_portrait_pixels(96, 96, [0x40, 0x9E, 0xFF], [0xC6, 0xE2, 0xFF]))
        .clone()
}

fn square_avatar_pixels() -> Pixels {
    SQUARE_AVATAR_PX
        .get_or_init(|| make_portrait_pixels(96, 96, [0x67, 0xC2, 0x3A], [0xD1, 0xED, 0xC4]))
        .clone()
}

fn landscape_pixels() -> Pixels {
    LANDSCAPE_PX.get_or_init(|| make_landscape_pixels(160, 96)).clone()
}

fn fallback_pixels() -> Pixels {
    FALLBACK_PX
        .get_or_init(|| make_portrait_pixels(96, 96, [0xE6, 0xA2, 0x3C], [0xFA, 0xEC, 0xD8]))
        .clone()
}

fn make_portrait_pixels(w: u32, h: u32, accent: [u8; 3], bg_light: [u8; 3]) -> Pixels {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    let wf = w as f32;
    let hf = h as f32;
    for y in 0..h {
        let ny = y as f32 / hf;
        for x in 0..w {
            let nx = x as f32 / wf;
            let dx = nx - 0.5;
            let head_dist = (dx * dx + (ny - 0.36).powi(2)).sqrt();
            let body_dist = ((dx * 0.72).powi(2) + (ny - 0.94).powi(2)).sqrt();
            let is_fg = head_dist < 0.19 || body_dist < 0.34;
            if is_fg {
                rgba.extend_from_slice(&[255, 255, 255, 245]);
            } else {
                let t = (nx * 0.45 + ny * 0.55).clamp(0.0, 1.0);
                let r = (bg_light[0] as f32 * (1.0 - t) + accent[0] as f32 * t).round() as u8;
                let g = (bg_light[1] as f32 * (1.0 - t) + accent[1] as f32 * t).round() as u8;
                let b = (bg_light[2] as f32 * (1.0 - t) + accent[2] as f32 * t).round() as u8;
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
    }
    Pixels::from_rgba(w, h, rgba)
}

fn make_landscape_pixels(w: u32, h: u32) -> Pixels {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    let wf = w as f32;
    let hf = h as f32;
    for y in 0..h {
        let ny = y as f32 / hf;
        for x in 0..w {
            let nx = x as f32 / wf;
            let sun = ((nx - 0.74).powi(2) + ((ny - 0.28) * 0.65).powi(2)).sqrt() < 0.12;
            let mtn1 = ny > 0.66 - (nx - 0.32).abs() * 0.62;
            let mtn2 = ny > 0.72 - (nx - 0.72).abs() * 0.52;
            let pixel = if mtn2 {
                [0x2F, 0x6F, 0x4E, 255]
            } else if mtn1 {
                [0x4D, 0x8B, 0x66, 255]
            } else if sun {
                [0xFA, 0xCE, 0x64, 255]
            } else {
                let r = (0x53 as f32 * (1.0 - ny) + 0xD9 as f32 * ny).round() as u8;
                let g = (0xA8 as f32 * (1.0 - ny) + 0xEC as f32 * ny).round() as u8;
                let b = (0xFF as f32 * (1.0 - ny) + 0xFF as f32 * ny).round() as u8;
                [r, g, b, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    Pixels::from_rgba(w, h, rgba)
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用图标、图片或者字符的形式展示用户或事物信息，支持 AvatarGroup 叠加折叠与悬浮提示。"
    } else {
        "The Avatar component represents people or objects with icons, images, or text, plus AvatarGroup stacking, collapse, and hover tooltips."
    };

    col()
        .key("ep-doc-avatar")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "avatar-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "通过 shape 和 size 设置头像的形状（circle / square）与大小（50、small、default、large）。"
            } else {
                "Use `shape` and `size` to configure circle and square avatars across 50px, small (24px), default (40px), and large (56px)."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "avatar-demo-types",
            if is_zh { "展示类型 (types)" } else { "Types" },
            if is_zh {
                "支持图标、图片和字符三种展示类型。"
            } else {
                "Display an avatar as an icon (`UserFilled`), an image (`pixels` / `src`), or text content."
            },
            build_types(cx),
            cx,
        ))
        .child(demo_card(
            "avatar-demo-fit",
            if is_zh { "适应容器框 (fit)" } else { "Fit container" },
            if is_zh {
                "当展示类型为图片时，通过 fit 属性控制图片在 100×100 容器内的填充方式。"
            } else {
                "Set how an image fits its 100×100 square avatar container (`fill`, `contain`, `cover`, `none`, `scale-down`)."
            },
            build_fit(cx),
            cx,
        ))
        .child(demo_card(
            "avatar-demo-fallback",
            if is_zh { "图片加载失败的 fallback 行为 (fallback)" } else { "Fallback" },
            if is_zh {
                "图片加载失败时回退至备选内容。点击按钮可交互切换正常/失败状态。"
            } else {
                "Fall back gracefully to backup content when an image fails to load. Use the toggle button to switch states interactively."
            },
            build_fallback(cx),
            cx,
        ))
        .child(demo_card(
            "avatar-demo-group",
            if is_zh { "头像组 (group)" } else { "Avatar Group" },
            if is_zh {
                "支持默认重叠排布、collapse-avatars 折叠、自定义折叠样式、max-collapse-avatars 与悬浮提示。"
            } else {
                "Stack avatars with `-8px` overlap, collapse overflow into `+ N`, customize collapse styling, set `max_collapse_avatars`, and hover to preview hidden avatars."
            },
            build_group(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Avatar 属性" } else { "Avatar Attributes" },
            AVATAR_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "AvatarGroup 属性" } else { "AvatarGroup Attributes" },
            AVATAR_GROUP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "types" => build_types(cx),
        "fit" => build_fit(cx),
        "fallback" => build_fallback(cx),
        "group" => build_group(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let circle_px = circle_avatar_pixels();
    let square_px = square_avatar_pixels();
    let sizes = [
        (AvatarSize::Px(50.0), "50"),
        (AvatarSize::Small, "small"),
        (AvatarSize::Default, "default"),
        (AvatarSize::Large, "large"),
    ];

    let build_group_col = |key: &str, title: &str, shape: AvatarShape, px: &Pixels| {
        col()
            .key(key.to_owned())
            .grow(1.0)
            .min_w(220.0)
            .gap(12.0)
            .child(
                text(title.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            )
            .child(
                row()
                    .w_full()
                    .flex_wrap()
                    .center_y()
                    .gap(16.0)
                    .children(sizes.iter().enumerate().map(|(i, &(sz, lbl))| {
                        col()
                            .key(format!("{key}-{lbl}"))
                            .center()
                            .gap(6.0)
                            .child(
                                Avatar::new()
                                    .key(format!("{key}-av-{i}"))
                                    .size(sz)
                                    .shape(shape)
                                    .pixels(px.clone())
                                    .alt(format!("{title} {lbl}"))
                                    .build(cx),
                            )
                            .child(
                                text(lbl)
                                    .font(theme.font_extra_small())
                                    .color(theme.text_color_secondary),
                            )
                    })),
            )
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(24.0)
        .child(build_group_col(
            "avatar-basic-circle",
            "circle",
            AvatarShape::Circle,
            &circle_px,
        ))
        .child(build_group_col(
            "avatar-basic-square",
            "square",
            AvatarShape::Square,
            &square_px,
        ))
}

fn build_types(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let circle_px = circle_avatar_pixels();

    let cell = |key: &str, caption: &str, av: El| {
        col()
            .key(key.to_owned())
            .grow(1.0)
            .min_w(100.0)
            .center()
            .gap(8.0)
            .py(6.0)
            .child(av)
            .child(
                text(caption.to_owned())
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary),
            )
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(cell(
            "avatar-type-icon",
            "icon (UserFilled)",
            Avatar::new()
                .key("avatar-type-icon-el")
                .icon(&icons::USER_FILLED)
                .label("User icon")
                .build(cx),
        ))
        .child(cell(
            "avatar-type-image",
            "image",
            Avatar::new()
                .key("avatar-type-image-el")
                .pixels(circle_px)
                .alt("User avatar")
                .build(cx),
        ))
        .child(cell(
            "avatar-type-text",
            "text",
            Avatar::new()
                .key("avatar-type-text-el")
                .text("user")
                .build(cx),
        ))
}

fn build_fit(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let landscape = landscape_pixels();
    let fits = [
        AvatarFit::Fill,
        AvatarFit::Contain,
        AvatarFit::Cover,
        AvatarFit::None,
        AvatarFit::ScaleDown,
    ];

    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .children(fits.iter().map(|&fit| {
            let lbl = fit.as_str();
            col()
                .key(format!("avatar-fit-{lbl}"))
                .center()
                .gap(8.0)
                .child(
                    text(lbl)
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    el()
                        .radius(theme.border_radius_base)
                        .border(1.0, theme.border_color_lighter)
                        .child(
                            Avatar::new()
                                .key(format!("avatar-fit-av-{lbl}"))
                                .shape(AvatarShape::Square)
                                .size_px(100.0)
                                .fit(fit)
                                .pixels(landscape.clone())
                                .alt(format!("fit {lbl}"))
                                .build(cx),
                        ),
                )
        }))
}

fn build_fallback(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let has_error = store.get::<bool>(&scope, FALLBACK_ERROR_KEY).unwrap_or(true);

    let fallback_el = el()
        .size(60.0, 60.0)
        .radius(30.0)
        .pixels_fit(&fallback_pixels(), rune::SurfaceFit::Fill);

    let av = Avatar::new()
        .key("avatar-fallback-demo")
        .size_px(60.0)
        .pixels(circle_avatar_pixels())
        .load_error(has_error)
        .child(fallback_el)
        .alt("Fallback avatar")
        .build(cx);

    let status_badge = if has_error {
        pill_badge(
            if is_zh { "已触发 fallback" } else { "Fallback active" },
            theme.warning.light_9,
            theme.warning.base,
            Some(theme.warning.light_5),
            cx,
        )
    } else {
        pill_badge(
            if is_zh { "主图加载成功" } else { "Primary image loaded" },
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        )
    };

    let toggle_label = if has_error {
        if is_zh { "恢复主图" } else { "Restore image" }
    } else if is_zh {
        "模拟加载失败"
    } else {
        "Simulate error"
    };

    let store_btn = store;
    let scope_btn = scope;
    let toggle_btn = Button::new(toggle_label)
        .key("avatar-fallback-toggle")
        .button_type(if has_error {
            ButtonType::Primary
        } else {
            ButtonType::Warning
        })
        .plain(true)
        .on_press_any(move |_| {
            store_btn.set(&scope_btn, FALLBACK_ERROR_KEY, !has_error);
        })
        .build(cx);

    row()
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(16.0)
        .child(av)
        .child(status_badge)
        .child(toggle_btn)
}

fn build_group(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let dark_tip = store
        .get::<bool>(&scope, GROUP_DARK_EFFECT_KEY)
        .unwrap_or(false);
    let circle_px = circle_avatar_pixels();

    fn make_avatars(prefix: &str, px: &Pixels) -> Vec<Avatar> {
        (1..=5)
            .map(|i| {
                Avatar::new()
                    .key(format!("{prefix}-{i}"))
                    .pixels(px.clone())
                    .alt(format!("Member {i}"))
            })
            .collect()
    }

    let section = |label: &str, content: El| {
        col()
            .w_full()
            .gap(8.0)
            .child(
                text(label.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            )
            .child(content)
    };

    let store_eff = store;
    let scope_eff = scope;
    let effect_btn = Button::new(if dark_tip {
        "Tooltip effect: dark"
    } else {
        "Tooltip effect: light"
    })
    .key("avatar-group-effect-toggle")
    .size(ComponentSize::Small)
    .plain(true)
    .on_press_any(move |_| {
        store_eff.set(&scope_eff, GROUP_DARK_EFFECT_KEY, !dark_tip);
    })
    .build(cx);

    col()
        .w_full()
        .gap(16.0)
        .child(section(
            "default",
            AvatarGroup::new()
                .key("avatar-grp-default")
                .avatars(make_avatars("grp-def", &circle_px))
                .build(cx),
        ))
        .child(section(
            "collapse-avatars",
            AvatarGroup::new()
                .key("avatar-grp-collapse")
                .collapse_avatars(true)
                .avatars(make_avatars("grp-col", &circle_px))
                .build(cx),
        ))
        .child(section(
            "collapse-class & collapse-style (#d9ecff / #409eff)",
            AvatarGroup::new()
                .key("avatar-grp-custom")
                .collapse_avatars(true)
                .collapse_bg_color(hex(0xD9ECFF))
                .collapse_text_color(hex(0x409EFF))
                .avatars(make_avatars("grp-cus", &circle_px))
                .build(cx),
        ))
        .child(section(
            "max-collapse-avatars = 3",
            AvatarGroup::new()
                .key("avatar-grp-max3")
                .collapse_avatars(true)
                .max_collapse_avatars(3)
                .avatars(make_avatars("grp-max", &circle_px))
                .build(cx),
        ))
        .child(section(
            "collapse-avatars-tooltip (hover the + 2 avatar)",
            row()
                .w_full()
                .flex_wrap()
                .center_y()
                .gap(16.0)
                .child(
                    AvatarGroup::new()
                        .key("avatar-grp-tooltip")
                        .collapse_avatars(true)
                        .max_collapse_avatars(3)
                        .collapse_avatars_tooltip(true)
                        .effect(if dark_tip { Effect::Dark } else { Effect::Light })
                        .avatars(make_avatars("grp-tip", &circle_px))
                        .build(cx),
                )
                .child(effect_btn)
                .child(
                    el().w_fit().child(
                        text("Hover `+ 2` to preview hidden avatars")
                            .font(theme.font_extra_small())
                            .color(theme.text_color_placeholder),
                    ),
                ),
        ))
}

const AVATAR_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "size", desc: "Avatar diameter", ty: "AvatarSize", default: "Default (40px)" },
    ApiRow { name: "shape", desc: "Avatar silhouette", ty: "AvatarShape", default: "Circle" },
    ApiRow { name: "icon", desc: "Icon representation when no image", ty: "IconSource", default: "None" },
    ApiRow { name: "src", desc: "Image URL source", ty: "String", default: "\"\"" },
    ApiRow { name: "src_set", desc: "Native image srcset string", ty: "String", default: "\"\"" },
    ApiRow { name: "alt", desc: "Native alt / accessible label", ty: "String", default: "None" },
    ApiRow { name: "fit", desc: "Image object-fit mode", ty: "AvatarFit", default: "Cover" },
    ApiRow { name: "pixels", desc: "In-memory GPU pixel buffer", ty: "Pixels", default: "None" },
    ApiRow { name: "text", desc: "Text content fallback", ty: "String", default: "None" },
    ApiRow { name: "child", desc: "Custom fallback slot element", ty: "El", default: "None" },
    ApiRow { name: "load_error", desc: "Controlled image load-error flag", ty: "bool", default: "Store" },
    ApiRow { name: "bg_color", desc: "Override avatar background color", ty: "Color", default: "text_color_disabled" },
    ApiRow { name: "text_color", desc: "Override icon/text color", ty: "Color", default: "color_white" },
];

const AVATAR_GROUP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "size", desc: "Default size for child avatars", ty: "AvatarSize", default: "Default" },
    ApiRow { name: "shape", desc: "Default shape for child avatars", ty: "AvatarShape", default: "Circle" },
    ApiRow { name: "collapse_avatars", desc: "Collapse overflow into `+ N`", ty: "bool", default: "false" },
    ApiRow { name: "collapse_avatars_tooltip", desc: "Show hidden avatars on hover", ty: "bool", default: "false" },
    ApiRow { name: "max_collapse_avatars", desc: "Max visible avatars when collapsed", ty: "usize", default: "1" },
    ApiRow { name: "effect", desc: "Tooltip theme (`Light` / `Dark`)", ty: "Effect", default: "Light" },
    ApiRow { name: "placement", desc: "Tooltip placement", ty: "Placement", default: "Top" },
    ApiRow { name: "collapse_bg_color", desc: "Collapse avatar background color", ty: "Color", default: "None" },
    ApiRow { name: "collapse_text_color", desc: "Collapse avatar text color", ty: "Color", default: "None" },
    ApiRow { name: "item_gap", desc: "Overlap gap between avatars", ty: "f32", default: "-8.0" },
    ApiRow { name: "collapse_item_gap", desc: "Gap inside tooltip avatars row", ty: "f32", default: "4.0" },
];
