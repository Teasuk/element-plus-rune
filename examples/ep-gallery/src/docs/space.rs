//! Interactive Element Plus `2.14.10` `Space` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/space/{basic,vertical-layout,control-size,customized-size,auto-wrapping,literal-type-spacer,vnode-type-spacer,alignment,fill,fill-ratio}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::basic::space::{Space, SpaceAlign, SpaceDirection, SpaceSize};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_CONTROL_SIZE: &str = "ep-doc-space-control-size";
const STORE_CUSTOM_SIZE: &str = "ep-doc-space-custom-size";
const STORE_FILL_ENABLED: &str = "ep-doc-space-fill-enabled";
const STORE_FILL_RATIO: &str = "ep-doc-space-fill-ratio";
const STORE_FILL_VERTICAL: &str = "ep-doc-space-fill-vertical";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "设置组件之间的间距，完整对齐 Element Plus 2.14.10 的方向、预设/自定义尺寸、自动换行、分隔符、对齐方式以及 fill / fill-ratio 填充。"
    } else {
        "Manage spacing between elements matching Element Plus 2.14.10 direction, preset/custom sizes, wrapping, spacers, cross-axis alignment, and fill / fill-ratio layouts."
    };

    col()
        .key("ep-doc-space")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "space-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Horizontal wrapping space containing three cards with consistent gaps.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-vertical-layout",
            if is_zh { "垂直布局 (vertical-layout)" } else { "Vertical Layout" },
            "Stack cards vertically using `SpaceDirection::Vertical`.",
            build_vertical_layout(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-control-size",
            if is_zh { "控制间距大小 (control-size)" } else { "Control the size of the space" },
            "Switch interactively between `Large (16px)`, `Default (12px)`, and `Small (8px)` preset gaps.",
            build_control_size(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-customized-size",
            if is_zh { "自定义尺寸 (customized-size)" } else { "Customized Size" },
            "Adjust an exact pixel gap with `SpaceSize::Px(f32)` using `-`/`+` steps or presets.",
            build_customized_size(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-auto-wrapping",
            if is_zh { "自动换行 (auto-wrapping)" } else { "Auto wrapping" },
            "Twenty text buttons automatically wrap across multiple rows with uniform row and column gaps.",
            build_auto_wrapping(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-literal-type-spacer",
            if is_zh { "字符串分隔符 (literal-type-spacer)" } else { "Literal type spacer" },
            "Insert a literal `\"|\"` spacer between adjacent items using `Space::spacer(\"|\")`.",
            build_literal_type_spacer(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-vnode-type-spacer",
            if is_zh { "自定义节点分隔符 (vnode-type-spacer)" } else { "Custom element spacer" },
            "Insert a vertical divider rule between adjacent items via `Slot::render(...)`.",
            build_vnode_type_spacer(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-alignment",
            if is_zh { "对齐方式 (alignment)" } else { "Alignment" },
            "Compare cross-axis alignment modes: default `Center`, `Start` (`flex-start`), and `End` (`flex-end`).",
            build_alignment(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-fill",
            if is_zh { "填充容器 (fill)" } else { "Fill the container" },
            "Toggle `fill` to stretch each wrapped card to occupy the container width.",
            build_fill(cx),
            cx,
        ))
        .child(demo_card(
            "space-demo-fill-ratio",
            if is_zh { "填充比例 (fill-ratio)" } else { "Fill ratio" },
            "Toggle `direction` (`horizontal` / `vertical`) and adjust `fill_ratio` across five cards.",
            build_fill_ratio(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Space 属性" } else { "Space Attributes" },
            SPACE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "vertical-layout" => build_vertical_layout(cx),
        "control-size" => build_control_size(cx),
        "customized-size" => build_customized_size(cx),
        "auto-wrapping" => build_auto_wrapping(cx),
        "literal-type-spacer" => build_literal_type_spacer(cx),
        "vnode-type-spacer" => build_vnode_type_spacer(cx),
        "alignment" => build_alignment(cx),
        "fill" => build_fill(cx),
        "fill-ratio" => build_fill_ratio(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    Space::new()
        .key("space-basic")
        .wrap(true)
        .children((1..=3).map(|i| box_card(&format!("space-basic-card-{i}"), Some(250.0), cx)))
        .build(cx)
}

fn build_vertical_layout(cx: &UiCtx) -> El {
    Space::new()
        .key("space-vertical")
        .direction(SpaceDirection::Vertical)
        .alignment(SpaceAlign::Start)
        .children((1..=2).map(|i| box_card(&format!("space-vertical-card-{i}"), Some(250.0), cx)))
        .build(cx)
}

fn build_control_size(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let active_idx = store.get_or_insert_with(&scope, STORE_CONTROL_SIZE, || 1_u8);
    let presets = [
        (0_u8, SpaceSize::Large, "Large"),
        (1_u8, SpaceSize::Default, "Default"),
        (2_u8, SpaceSize::Small, "Small"),
    ];
    let active_size = presets
        .iter()
        .find(|(idx, _, _)| *idx == active_idx)
        .map(|(_, sz, _)| *sz)
        .unwrap_or(SpaceSize::Default);

    let selector = row()
        .key("space-ctrl-selector")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children(presets.into_iter().map(|(idx, _sz, label)| {
            let store = store.clone();
            let scope = scope.clone();
            Button::new(label)
                .key(format!("space-ctrl-size-{label}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(active_idx != idx)
                .on_press_any(move |_| store.set(&scope, STORE_CONTROL_SIZE, idx))
                .build(cx)
        }))
        .child(pill_badge(
            match active_size {
                SpaceSize::Large => "16px",
                SpaceSize::Default => "12px",
                _ => "8px",
            },
            cx.theme().fill_color_light,
            cx.theme().text_color_regular,
            Some(cx.theme().border_color_lighter),
            cx,
        ));

    Space::new()
        .key("space-ctrl-outer")
        .direction(SpaceDirection::Vertical)
        .alignment(SpaceAlign::Start)
        .size(SpaceSize::Px(30.0))
        .child(selector)
        .child(
            Space::new()
                .key("space-ctrl-inner")
                .wrap(true)
                .size(active_size)
                .children((1..=3).map(|i| {
                    box_card(&format!("space-ctrl-card-{i}"), Some(250.0), cx)
                }))
                .build(cx),
        )
        .build(cx)
}

fn build_customized_size(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let custom_px = store.get_or_insert_with(&scope, STORE_CUSTOM_SIZE, || 20.0_f32);
    let presets = [0.0_f32, 8.0, 12.0, 16.0, 20.0, 32.0, 48.0];

    let controls = row()
        .key("space-custom-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("-4")
                .key("space-custom-dec")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        store.update(
                            &scope,
                            STORE_CUSTOM_SIZE,
                            || 20.0_f32,
                            |v| *v = (*v - 4.0).clamp(0.0, 100.0),
                        );
                    }
                })
                .build(cx),
        )
        .child(
            Button::new("+4")
                .key("space-custom-inc")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        store.update(
                            &scope,
                            STORE_CUSTOM_SIZE,
                            || 20.0_f32,
                            |v| *v = (*v + 4.0).clamp(0.0, 100.0),
                        );
                    }
                })
                .build(cx),
        )
        .children(presets.into_iter().map(|val| {
            let store = store.clone();
            let scope = scope.clone();
            let active = (custom_px - val).abs() < 0.01;
            Button::new(format!("{val:.0}"))
                .key(format!("space-custom-preset-{val:.0}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any(move |_| store.set(&scope, STORE_CUSTOM_SIZE, val))
                .build(cx)
        }))
        .child(
            text(format!("{custom_px:.0}px"))
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.text_color_regular),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(controls)
        .child(
            Space::new()
                .key("space-custom-inner")
                .wrap(true)
                .size(SpaceSize::Px(custom_px))
                .children((1..=2).map(|i| {
                    box_card(&format!("space-custom-card-{i}"), Some(250.0), cx)
                }))
                .build(cx),
        )
}

fn build_auto_wrapping(cx: &UiCtx) -> El {
    Space::new()
        .key("space-wrap")
        .wrap(true)
        .children((1..=20).map(|i| {
            Button::new("Text button")
                .key(format!("space-wrap-btn-{i}"))
                .text(true)
                .on_press(move |st: &mut GalleryState| {
                    st.record_button_click(format!("Space wrap #{i}"))
                })
                .build(cx)
        }))
        .build(cx)
}

fn build_literal_type_spacer(cx: &UiCtx) -> El {
    Space::new()
        .key("space-spacer-literal")
        .size(SpaceSize::Px(10.0))
        .spacer("|")
        .children((1..=2).map(|i| {
            Button::new(format!("button {i}"))
                .key(format!("space-lit-btn-{i}"))
                .on_press(move |st: &mut GalleryState| {
                    st.record_button_click(format!("Space literal button {i}"))
                })
                .build(cx)
        }))
        .build(cx)
}

fn build_vnode_type_spacer(cx: &UiCtx) -> El {
    Space::new()
        .key("space-spacer-vnode")
        .size(SpaceSize::Px(10.0))
        .spacer(Slot::render(|scx| {
            row()
                .px(4.0)
                .center_y()
                .child(el().w(1.0).h(14.0).fill(scx.theme().border_color))
        }))
        .children((1..=2).map(|i| {
            Button::new(format!("button {i}"))
                .key(format!("space-vnode-btn-{i}"))
                .on_press(move |st: &mut GalleryState| {
                    st.record_button_click(format!("Space divider button {i}"))
                })
                .build(cx)
        }))
        .build(cx)
}

fn build_alignment(cx: &UiCtx) -> El {
    let cases = [
        ("center", SpaceAlign::Center, "default (center)"),
        ("start", SpaceAlign::Start, "alignment=\"flex-start\""),
        ("end", SpaceAlign::End, "alignment=\"flex-end\""),
    ];

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .children(cases.into_iter().map(|(id, align, caption)| {
            let theme = cx.theme();
            col()
                .key(format!("space-align-wrap-{id}"))
                .gap(6.0)
                .child(
                    text(caption)
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary),
                )
                .child(
                    row()
                        .key(format!("space-align-box-{id}"))
                        .w(240.0)
                        .padding(8.0)
                        .border(1.0, theme.border_color)
                        .radius(theme.border_radius_base)
                        .child(
                            Space::new()
                                .key(format!("space-align-{id}"))
                                .alignment(align)
                                .child(
                                    text("string")
                                        .font(theme.font_base())
                                        .color(theme.text_color_primary),
                                )
                                .child(
                                    Button::new("button")
                                        .key(format!("space-align-btn-{id}"))
                                        .on_press(move |st: &mut GalleryState| {
                                            st.record_button_click(format!("Space align {id}"))
                                        })
                                        .build(cx),
                                )
                                .child(mini_card(&format!("space-align-card-{id}"), cx))
                                .build(cx),
                        ),
                )
        }))
}

fn build_fill(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let fill = store.get_or_insert_with(&scope, STORE_FILL_ENABLED, || true);

    col()
        .w_full()
        .min_w(0.0)
        .gap(15.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text("fill:")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Button::new(if fill { "ON" } else { "OFF" })
                        .key("space-fill-toggle")
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(!fill)
                        .on_press_any(move |_| store.set(&scope, STORE_FILL_ENABLED, !fill))
                        .build(cx),
                ),
        )
        .child(
            Space::new()
                .key("space-fill-inner")
                .fill(fill)
                .wrap(true)
                .children((1..=3).map(|i| box_card(&format!("space-fill-card-{i}"), None, cx)))
                .build(cx),
        )
}

fn build_fill_ratio(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let is_vertical = store.get_or_insert_with(&scope, STORE_FILL_VERTICAL, || false);
    let ratio = store.get_or_insert_with(&scope, STORE_FILL_RATIO, || 30.0_f32);
    let direction = if is_vertical {
        SpaceDirection::Vertical
    } else {
        SpaceDirection::Horizontal
    };
    let ratio_presets = [20.0_f32, 30.0, 50.0, 100.0];

    let dir_controls = row()
        .key("space-fr-dir-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            text("direction:")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            Button::new("horizontal")
                .key("space-fr-dir-h")
                .size(ComponentSize::Small)
                .primary()
                .plain(is_vertical)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| store.set(&scope, STORE_FILL_VERTICAL, false)
                })
                .build(cx),
        )
        .child(
            Button::new("vertical")
                .key("space-fr-dir-v")
                .size(ComponentSize::Small)
                .primary()
                .plain(!is_vertical)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| store.set(&scope, STORE_FILL_VERTICAL, true)
                })
                .build(cx),
        );

    let ratio_controls = row()
        .key("space-fr-ratio-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            text("fillRatio:")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            Button::new("-10%")
                .key("space-fr-dec")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        store.update(
                            &scope,
                            STORE_FILL_RATIO,
                            || 30.0_f32,
                            |v| *v = (*v - 10.0).clamp(0.0, 100.0),
                        );
                    }
                })
                .build(cx),
        )
        .child(
            Button::new("+10%")
                .key("space-fr-inc")
                .size(ComponentSize::Small)
                .on_press_any({
                    let store = store.clone();
                    let scope = scope.clone();
                    move |_| {
                        store.update(
                            &scope,
                            STORE_FILL_RATIO,
                            || 30.0_f32,
                            |v| *v = (*v + 10.0).clamp(0.0, 100.0),
                        );
                    }
                })
                .build(cx),
        )
        .children(ratio_presets.into_iter().map(|val| {
            let store = store.clone();
            let scope = scope.clone();
            let active = (ratio - val).abs() < 0.01;
            Button::new(format!("{val:.0}%"))
                .key(format!("space-fr-preset-{val:.0}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any(move |_| store.set(&scope, STORE_FILL_RATIO, val))
                .build(cx)
        }))
        .child(
            text(format!("{ratio:.0}%"))
                .font(theme.font_tabular(theme.font_size_small))
                .color(theme.text_color_regular),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(15.0)
        .child(dir_controls)
        .child(ratio_controls)
        .child(
            Space::new()
                .key("space-fr-inner")
                .fill(true)
                .wrap(true)
                .fill_ratio(ratio)
                .direction(direction)
                .children((1..=5).map(|i| box_card(&format!("space-fr-card-{i}"), None, cx)))
                .build(cx),
        )
}

fn box_card(key: &str, width: Option<f32>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let op_key = format!("{key}-op");
    let mut card = col()
        .key(key.to_owned())
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .fill(if theme.dark {
            theme.bg_color_overlay
        } else {
            theme.bg_color
        })
        .border(1.0, theme.border_color_light)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .px(16.0)
                .py(12.0)
                .justify_between()
                .center_y()
                .gap(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(
                    text("Card name")
                        .font(theme.font_strong())
                        .color(theme.text_color_primary),
                )
                .child(
                    Button::new("Operation button")
                        .key(op_key)
                        .size(ComponentSize::Small)
                        .text(true)
                        .primary()
                        .on_press({
                            let lbl = format!("Card operation ({key})");
                            move |st: &mut GalleryState| st.record_button_click(lbl.clone())
                        })
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .px(16.0)
                .py(12.0)
                .gap(6.0)
                .children((1..=4).map(|o| {
                    text(format!("List item {o}"))
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                })),
        );

    if let Some(w) = width {
        card = card.w(w);
    }
    card
}

fn mini_card(key: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .key(key.to_owned())
        .radius(theme.border_radius_base)
        .fill(if theme.dark {
            theme.bg_color_overlay
        } else {
            theme.bg_color
        })
        .border(1.0, theme.border_color_light)
        .child(
            row()
                .px(10.0)
                .py(8.0)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(
                    text("header")
                        .font(theme.font_sm())
                        .color(theme.text_color_primary),
                ),
        )
        .child(
            row()
                .px(10.0)
                .py(8.0)
                .child(
                    text("body")
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                ),
        )
}

const SPACE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "direction", desc: "Main-axis placement direction", ty: "SpaceDirection", default: "Horizontal" },
    ApiRow { name: "size", desc: "Gap size preset (Small=8, Default=12, Large=16), Px, or XY", ty: "SpaceSize", default: "Small" },
    ApiRow { name: "alignment", desc: "Cross-axis alignment of items", ty: "SpaceAlign", default: "Center" },
    ApiRow { name: "wrap", desc: "Whether to auto-wrap lines horizontally", ty: "bool", default: "false" },
    ApiRow { name: "fill", desc: "Whether to fill container width (enables wrap)", ty: "bool", default: "false" },
    ApiRow { name: "fill_ratio", desc: "Ratio percentage (0..=100) for fill items", ty: "f32", default: "100.0" },
    ApiRow { name: "spacer", desc: "Literal text or custom Slot inserted between items", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "child / children", desc: "Child element(s) laid out with spacing", ty: "El / IntoIterator<El>", default: "-" },
    ApiRow { name: "key", desc: "Stable element key (derives item/spacer keys)", ty: "Option<String>", default: "None" },
];
