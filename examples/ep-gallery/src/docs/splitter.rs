//! Interactive Element Plus `2.14.10` `Splitter` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/splitter/{basic,vertical,collapsible,disableDrag,size,lazy}.vue`
//! plus a dedicated standalone `nested` split layout demo. Every instance uses uncontrolled
//! `WidgetStore` state for genuine drag, collapse, toggle, and reset interactivity.

use element_plus_rune::basic::Button;
use element_plus_rune::basic::splitter::{
    Splitter, SplitterCollapseType, SplitterLayout, SplitterPanel,
};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_COLLAPSIBLE_ENABLED: &str = "splitter-doc-collapsible-enabled";
const KEY_DISABLE_DRAG_RESIZABLE: &str = "splitter-doc-disable-drag-resizable";
const KEY_SIZE_STATE: &str = "splitter-doc-size-state";
const KEY_NESTED_STATE: &str = "splitter-doc-nested-state";

#[derive(Clone, Debug)]
struct SizeDemoState {
    middle_px: f32,
    last_event: String,
    epoch: u32,
}

impl Default for SizeDemoState {
    fn default() -> Self {
        Self {
            middle_px: 100.0,
            last_event: "—".to_owned(),
            epoch: 0,
        }
    }
}

#[derive(Clone, Debug)]
struct NestedDemoState {
    last_event: String,
    epoch: u32,
}

impl Default for NestedDemoState {
    fn default() -> Self {
        Self {
            last_event: "—".to_owned(),
            epoch: 0,
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "自由分割水平或垂直区域，支持拖拽调整尺寸、最小/最大限制、快速折叠、禁用拖拽、延迟预览以及嵌套布局。"
    } else {
        "Divide an area horizontally or vertically with draggable split bars, min/max size bounds, quick-collapse controls, drag lock, lazy preview dragging, and nested layouts."
    };

    col()
        .key("ep-doc-splitter")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "splitter-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "默认平均分配；第一个面板初始占比 30%，第二个面板最小宽度 200px，可自由拖拽调整。"
            } else {
                "First panel starts at 30% width and second panel enforces a 200px minimum. Press Escape mid-drag to roll back."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-vertical",
            if is_zh { "垂直布局 (vertical)" } else { "Vertical" },
            if is_zh {
                "设置 layout 为 SplitterLayout::Vertical 即可实现上下分栏。"
            } else {
                "Set `layout(SplitterLayout::Vertical)` to split panels top to bottom."
            },
            build_vertical(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-collapsible",
            if is_zh { "可折叠面板 (collapsible)" } else { "Collapsible" },
            if is_zh {
                "配置 collapsible 后，悬停分割线可快速折叠/展开；内含垂直嵌套分栏。"
            } else {
                "Hover a split bar to reveal quick-collapse chevrons. Toggle collapsible state live; panel 4 hosts a nested vertical splitter."
            },
            build_collapsible(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-disable-drag",
            if is_zh { "禁用拖拽 (disableDrag)" } else { "Disable drag" },
            if is_zh {
                "任意相邻面板设置 resizable(false) 时，对应分割线将禁止拖拽。"
            } else {
                "When either adjacent panel sets `resizable(false)`, dragging on that split bar is disabled."
            },
            build_disable_drag(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-size",
            if is_zh { "面板尺寸限制 (size)" } else { "Panel size & limits" },
            if is_zh {
                "中间面板初始 100px，限制在 50px–200px 之间，并实时反馈拖拽事件与宽度。"
            } else {
                "Middle panel starts at 100px clamped between 50px and 200px with live pixel readout and resize event callbacks."
            },
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-nested",
            if is_zh { "嵌套布局 (nested)" } else { "Nested layout" },
            if is_zh {
                "水平主区域与垂直右侧栏组合，演示可折叠侧栏、编辑器与终端的多层分栏。"
            } else {
                "Combine horizontal and vertical splitters for an IDE-style sidebar, editor, and collapsible terminal layout."
            },
            build_nested(cx),
            cx,
        ))
        .child(demo_card(
            "splitter-demo-lazy",
            if is_zh { "延迟渲染 (lazy)" } else { "Lazy" },
            if is_zh {
                "启用 lazy 后，拖拽期间仅移动半透明预览线，松手后再提交面板尺寸；按 Escape 可取消。"
            } else {
                "With `lazy(true)`, dragging moves a translucent preview rail and commits panel sizes only on release (Escape cancels)."
            },
            build_lazy(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Splitter 属性与事件" } else { "Splitter Attributes & Events" },
            SPLITTER_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "SplitterPanel 属性" } else { "SplitterPanel Attributes" },
            SPLITTER_PANEL_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "vertical" => build_vertical(cx),
        "collapsible" => build_collapsible(cx),
        "disable-drag" | "disableDrag" => build_disable_drag(cx),
        "size" => build_size(cx),
        "nested" => build_nested(cx),
        "lazy" => build_lazy(cx),
        _ => return None,
    })
}

fn demo_panel(label: impl Into<String>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    el().w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .center()
        .child(
            text(label.into())
                .font(theme.font_base())
                .color(theme.text_color_regular)
                .selectable(true),
        )
}

fn demo_panel_tinted(title: &str, detail: &str, bg: rune::Color, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .center()
        .gap(4.0)
        .padding(8.0)
        .fill(bg)
        .child(
            text(title.to_owned())
                .font(theme.font_strong())
                .color(theme.text_color_primary)
                .selectable(true),
        )
        .child(
            text(detail.to_owned())
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary)
                .selectable(true),
        )
}

fn splitter_frame(height: f32, body: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let inner = col()
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .radius(theme.border_radius_base)
        .clip_soft(0.0)
        .child(body);
    let outer = col()
        .w_full()
        .h(height)
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .fill(theme.bg_color)
        .border(1.0, theme.border_color_lighter)
        .child(inner);
    theme.apply_shadow(outer, &theme.box_shadow_light)
}

fn toggle_pill_button(
    key: &str,
    label: &str,
    enabled: bool,
    on_toggle: impl Fn(&mut rune::Tx) + 'static,
    cx: &UiCtx,
) -> El {
    Button::new(format!("{label}: {}", if enabled { "enable" } else { "disable" }))
        .key(key.to_owned())
        .size(ComponentSize::Small)
        .primary()
        .plain(!enabled)
        .on_press_any(on_toggle)
        .build(cx)
}

fn build_basic(cx: &UiCtx) -> El {
    let splitter = Splitter::new("splitter-basic")
        .panel(SplitterPanel::new().default_size_pct(30.0).content(demo_panel("1", cx)))
        .panel(SplitterPanel::new().min(200.0).content(demo_panel("2", cx)))
        .build(cx);
    splitter_frame(250.0, splitter, cx)
}

fn build_vertical(cx: &UiCtx) -> El {
    let splitter = Splitter::new("splitter-vertical")
        .layout(SplitterLayout::Vertical)
        .panel(SplitterPanel::new().content(demo_panel("1", cx)))
        .panel(SplitterPanel::new().content(demo_panel("2", cx)))
        .build(cx);
    splitter_frame(250.0, splitter, cx)
}

fn build_collapsible(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let is_collapsible = store.get_or_insert_with(scope, KEY_COLLAPSIBLE_ENABLED, || true);

    let store_tog = store.clone();
    let scope_tog = scope.to_owned();
    let toggle = toggle_pill_button(
        "splitter-collapsible-toggle",
        "collapsible",
        is_collapsible,
        move |tx| {
            store_tog.update(&scope_tog, KEY_COLLAPSIBLE_ENABLED, || true, |v| *v = !*v);
            tx.instant();
        },
        cx,
    );

    let inner_vertical = Splitter::new("splitter-collapsible-nested")
        .layout(SplitterLayout::Vertical)
        .panel(SplitterPanel::new().collapsible(is_collapsible).content(demo_panel("4", cx)))
        .panel(SplitterPanel::new().collapsible(is_collapsible).content(demo_panel("5", cx)))
        .build(cx);

    let outer = Splitter::new("splitter-collapsible")
        .panel(
            SplitterPanel::new()
                .collapsible(is_collapsible)
                .min(50.0)
                .content(demo_panel("1", cx)),
        )
        .panel(SplitterPanel::new().collapsible(is_collapsible).content(demo_panel("2", cx)))
        .panel(SplitterPanel::new().content(demo_panel("3", cx)))
        .panel(SplitterPanel::new().collapsible(is_collapsible).content(inner_vertical))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(row().flex_wrap().gap(8.0).center_y().child(toggle))
        .child(splitter_frame(250.0, outer, cx))
}

fn build_disable_drag(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let resizable = store.get_or_insert_with(scope, KEY_DISABLE_DRAG_RESIZABLE, || false);

    let store_tog = store.clone();
    let scope_tog = scope.to_owned();
    let toggle = toggle_pill_button(
        "splitter-disable-drag-toggle",
        "resizable",
        resizable,
        move |tx| {
            store_tog.update(&scope_tog, KEY_DISABLE_DRAG_RESIZABLE, || false, |v| *v = !*v);
            tx.instant();
        },
        cx,
    );

    let middle_label = if resizable { "drag enable" } else { "drag disable" };
    let splitter = Splitter::new("splitter-disable-drag")
        .panel(SplitterPanel::new().content(demo_panel("1", cx)))
        .panel(
            SplitterPanel::new()
                .resizable(resizable)
                .content(demo_panel(middle_label, cx)),
        )
        .panel(SplitterPanel::new().content(demo_panel("3", cx)))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(row().flex_wrap().gap(8.0).center_y().child(toggle))
        .child(splitter_frame(250.0, splitter, cx))
}

fn build_size(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let state = store.get_or_insert_with(scope, KEY_SIZE_STATE, SizeDemoState::default);

    let store_start = store.clone();
    let scope_start = scope.to_owned();
    let store_move = store.clone();
    let scope_move = scope.to_owned();
    let store_end = store.clone();
    let scope_end = scope.to_owned();
    let store_reset = store.clone();
    let scope_reset = scope.to_owned();

    let middle_content = el()
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .center()
        .child(
            text(format!("{:.0}px", state.middle_px))
                .font(theme.font_tabular(theme.font_size_base))
                .color(theme.text_color_regular)
                .selectable(true),
        );

    let splitter_key = format!("splitter-size-g{}", state.epoch);
    let splitter = Splitter::new(splitter_key)
        .on_resize_start_any(move |_, idx, sizes, tx| {
            let mid = sizes.get(1).copied();
            store_start.update(&scope_start, KEY_SIZE_STATE, SizeDemoState::default, |st| {
                if let Some(px) = mid {
                    st.middle_px = px;
                }
                st.last_event = format!("resizeStart(bar={idx})");
            });
            tx.instant();
        })
        .on_resize_any(move |_, idx, sizes, tx| {
            let mid = sizes.get(1).copied();
            store_move.update(&scope_move, KEY_SIZE_STATE, SizeDemoState::default, |st| {
                if let Some(px) = mid {
                    st.middle_px = px;
                }
                st.last_event = format!("resize(bar={idx}, mid={:.0}px)", st.middle_px);
            });
            tx.instant();
        })
        .on_resize_end_any(move |_, idx, sizes, tx| {
            let mid = sizes.get(1).copied();
            store_end.update(&scope_end, KEY_SIZE_STATE, SizeDemoState::default, |st| {
                if let Some(px) = mid {
                    st.middle_px = px;
                }
                st.last_event = format!("resizeEnd(bar={idx}, mid={:.0}px)", st.middle_px);
            });
            tx.instant();
        })
        .panel(SplitterPanel::new().content(demo_panel("1", cx)))
        .panel(
            SplitterPanel::new()
                .default_size(100.0)
                .min(50.0)
                .max(Some(200.0))
                .content(middle_content),
        )
        .panel(SplitterPanel::new().content(demo_panel("3", cx)))
        .build(cx);

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!("mid: {:.0}px (50–200)", state.middle_px),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(
            text(format!("event: {}", state.last_event))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_secondary)
                .selectable(true),
        )
        .child(
            Button::new("Reset")
                .key("splitter-size-reset")
                .size(ComponentSize::Small)
                .on_press_any(move |tx| {
                    store_reset.update(&scope_reset, KEY_SIZE_STATE, SizeDemoState::default, |st| {
                        st.middle_px = 100.0;
                        st.last_event = "reset".to_owned();
                        st.epoch = st.epoch.wrapping_add(1);
                    });
                    tx.instant();
                })
                .build(cx),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(status_bar)
        .child(splitter_frame(250.0, splitter, cx))
}

fn build_nested(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let state = store.get_or_insert_with(scope, KEY_NESTED_STATE, NestedDemoState::default);

    let store_col_h = store.clone();
    let scope_col_h = scope.to_owned();
    let store_col_v = store.clone();
    let scope_col_v = scope.to_owned();
    let store_reset = store.clone();
    let scope_reset = scope.to_owned();

    let collapse_label = |kind: SplitterCollapseType| match kind {
        SplitterCollapseType::Start => "start",
        SplitterCollapseType::End => "end",
    };

    let inner_key = format!("splitter-nested-inner-g{}", state.epoch);
    let inner = Splitter::new(inner_key)
        .layout(SplitterLayout::Vertical)
        .on_collapse_any(move |_, idx, kind, _, tx| {
            let side = collapse_label(kind);
            store_col_v.update(&scope_col_v, KEY_NESTED_STATE, NestedDemoState::default, |st| {
                st.last_event = format!("vertical collapse(bar={idx}, {side})");
            });
            tx.instant();
        })
        .panel(
            SplitterPanel::new()
                .default_size_pct(65.0)
                .min(72.0)
                .content(demo_panel_tinted(
                    "Editor",
                    "min 72px",
                    theme.primary.light_9,
                    cx,
                )),
        )
        .panel(
            SplitterPanel::new()
                .min(56.0)
                .collapsible(true)
                .content(demo_panel_tinted(
                    "Terminal",
                    "collapsible · min 56px",
                    theme.fill_color_light,
                    cx,
                )),
        )
        .build(cx);

    let outer_key = format!("splitter-nested-outer-g{}", state.epoch);
    let outer = Splitter::new(outer_key)
        .on_collapse_any(move |_, idx, kind, _, tx| {
            let side = collapse_label(kind);
            store_col_h.update(&scope_col_h, KEY_NESTED_STATE, NestedDemoState::default, |st| {
                st.last_event = format!("horizontal collapse(bar={idx}, {side})");
            });
            tx.instant();
        })
        .panel(
            SplitterPanel::new()
                .default_size_pct(26.0)
                .min(90.0)
                .max(Some(280.0))
                .collapsible(true)
                .content(demo_panel_tinted(
                    "Sidebar",
                    "collapsible · 90–280px",
                    theme.fill_color_lighter,
                    cx,
                )),
        )
        .panel(SplitterPanel::new().min(220.0).content(inner))
        .build(cx);

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            text(format!("event: {}", state.last_event))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_secondary)
                .selectable(true),
        )
        .child(
            Button::new("Reset")
                .key("splitter-nested-reset")
                .size(ComponentSize::Small)
                .on_press_any(move |tx| {
                    store_reset.update(&scope_reset, KEY_NESTED_STATE, NestedDemoState::default, |st| {
                        st.last_event = "reset".to_owned();
                        st.epoch = st.epoch.wrapping_add(1);
                    });
                    tx.instant();
                })
                .build(cx),
        );

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(controls)
        .child(splitter_frame(280.0, outer, cx))
}

fn build_lazy(cx: &UiCtx) -> El {
    let splitter = Splitter::new("splitter-lazy")
        .lazy(true)
        .panel(SplitterPanel::new().collapsible(true).min(50.0).content(demo_panel("1", cx)))
        .panel(SplitterPanel::new().collapsible(true).content(demo_panel("2", cx)))
        .panel(SplitterPanel::new().collapsible(true).content(demo_panel("3", cx)))
        .build(cx);
    splitter_frame(250.0, splitter, cx)
}

const SPLITTER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "layout", desc: "Layout direction of the splitter", ty: "SplitterLayout", default: "Horizontal" },
    ApiRow { name: "lazy", desc: "Preview drag rail and commit sizes on release", ty: "bool", default: "false" },
    ApiRow { name: "sizes", desc: "Controlled panel sizes in logical pixels", ty: "Vec<f32>", default: "None" },
    ApiRow { name: "on_resize_start", desc: "Triggered when dragging a split bar starts", ty: "(idx, sizes, tx)", default: "None" },
    ApiRow { name: "on_resize", desc: "Triggered while resizing a panel", ty: "(idx, sizes, tx)", default: "None" },
    ApiRow { name: "on_resize_end", desc: "Triggered when dragging a split bar ends", ty: "(idx, sizes, tx)", default: "None" },
    ApiRow { name: "on_collapse", desc: "Triggered when a panel collapses or expands", ty: "(idx, type, sizes, tx)", default: "None" },
];

const SPLITTER_PANEL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "size", desc: "Controlled panel size in px (or size_pct / size_spec)", ty: "Option<f32>", default: "None" },
    ApiRow { name: "default_size", desc: "Initial uncontrolled size in px (or default_size_pct)", ty: "f32", default: "auto" },
    ApiRow { name: "min", desc: "Minimum panel size in px (or min_pct)", ty: "f32", default: "0.0" },
    ApiRow { name: "max", desc: "Maximum panel size in px (or max_pct)", ty: "Option<f32>", default: "None" },
    ApiRow { name: "resizable", desc: "Whether adjacent split bars can be dragged", ty: "bool", default: "true" },
    ApiRow { name: "collapsible", desc: "Enable quick-collapse controls on both edges", ty: "bool", default: "false" },
    ApiRow { name: "collapsible_start", desc: "Enable start-edge collapse control", ty: "bool", default: "false" },
    ApiRow { name: "collapsible_end", desc: "Enable end-edge collapse control", ty: "bool", default: "false" },
    ApiRow { name: "start_collapsible_icon", desc: "Custom slot for start-edge collapse chevron", ty: "Slot", default: "Arrow" },
    ApiRow { name: "end_collapsible_icon", desc: "Custom slot for end-edge collapse chevron", ty: "Slot", default: "Arrow" },
];
