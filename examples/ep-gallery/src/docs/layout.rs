//! Interactive Element Plus `2.14.10` `Layout` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/layout/{basic-layout,column-spacing,hybrid-layout,column-offset,alignment,responsive-layout}.vue`.

use element_plus_rune::basic::button::Button;
use element_plus_rune::basic::layout::{Col, ColSpec, Row, RowAlign, RowJustify};
use element_plus_rune::prelude::*;
use rune::{Color, El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_GUTTER: &str = "layout-doc-gutter";
const STORE_PUSH_PULL_SWAPPED: &str = "layout-doc-push-pull";
const STORE_ALIGN: &str = "layout-doc-align";
const STORE_BP_SIM: &str = "layout-doc-bp-sim";
const STORE_API_TAB: &str = "layout-doc-api-tab";

const BLOCK_HEIGHT: f32 = 36.0;
const ROW_GAP: f32 = 20.0;

#[derive(Clone, Copy)]
struct LayoutPalette {
    row_bg: Color,
    purple: Color,
    purple_dark: Color,
    purple_light: Color,
    label_fg: Color,
    label_dark_bg_fg: Color,
}

impl LayoutPalette {
    /// Matches `.ref/element-plus/docs/examples/layout/index.scss` light and dark variables.
    fn from_theme(theme: &ElTheme) -> Self {
        if theme.dark {
            Self {
                row_bg: hex(0x18191A),
                purple: hex(0x46494D),
                purple_dark: hex(0x242526),
                purple_light: hex(0x667180),
                label_fg: hex(0xE5EAF3),
                label_dark_bg_fg: hex(0xE5EAF3),
            }
        } else {
            Self {
                row_bg: hex(0xF9FAFC),
                purple: hex(0xD3DCE6),
                purple_dark: hex(0x99A9BF),
                purple_light: hex(0xE5E9F2),
                label_fg: hex(0x303133),
                label_dark_bg_fg: hex(0x1E242E),
            }
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过基础的 24 分栏，迅速简便地创建布局；支持分栏间隔、混合布局、偏移、推拉排序、Flex 对齐及五档响应式断点。"
    } else {
        "Quickly and easily create layouts with the basic 24-column flex grid, supporting gutters, hybrid spans, offsets, push/pull reordering, alignment, and five responsive breakpoints."
    };

    col()
        .key("ep-doc-layout")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "layout-demo-basic",
            if is_zh { "基础布局 (basic-layout)" } else { "Basic layout" },
            "Create basic 24-column grid rows using `Row` and `Col` with `span`.",
            build_basic_layout(cx),
            cx,
        ))
        .child(demo_card(
            "layout-demo-gutter",
            if is_zh { "分栏间隔 (column-spacing)" } else { "Column spacing" },
            "Specify horizontal spacing between columns with `Row::gutter` (default `0`, official demo `20`). Outer edges stay flush.",
            build_column_spacing(cx),
            cx,
        ))
        .child(demo_card(
            "layout-demo-hybrid",
            if is_zh { "混合布局 (hybrid-layout)" } else { "Hybrid layout" },
            "Combine 1/24 column spans with `gutter(20)` to form asymmetric multi-column rows.",
            build_hybrid_layout(cx),
            cx,
        ))
        .child(demo_card(
            "layout-demo-offset",
            if is_zh { "分栏偏移 (column-offset)" } else { "Column offset" },
            "Shift columns rightward with `Col::offset`, or reorder visually without moving siblings via `Col::push` / `Col::pull`.",
            build_column_offset(cx),
            cx,
        ))
        .child(demo_card(
            "layout-demo-alignment",
            if is_zh { "对齐方式 (alignment)" } else { "Alignment" },
            "Arrange columns along the main axis with `RowJustify` and along the cross axis with `RowAlign`.",
            build_alignment(cx),
            cx,
        ))
        .child(demo_card(
            "layout-demo-responsive",
            if is_zh { "响应式布局 (responsive-layout)" } else { "Responsive Layout" },
            "Five preset breakpoints (`xs <768`, `sm ≥768`, `md ≥992`, `lg ≥1200`, `xl ≥1920`). Toggle a simulated viewport width to inspect resolved `ColSpec` spans live.",
            build_responsive_layout(cx),
            cx,
        ))
        .child(build_api_section(is_zh, cx))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-layout" | "basic" => build_basic_layout(cx),
        "column-spacing" | "gutter" => build_column_spacing(cx),
        "hybrid-layout" | "hybrid" => build_hybrid_layout(cx),
        "column-offset" | "offset" => build_column_offset(cx),
        "alignment" => build_alignment(cx),
        "responsive-layout" | "responsive" => build_responsive_layout(cx),
        _ => return None,
    })
}

fn grid_block(key: &str, bg: Color, fg: Color, label: &str, height: f32, cx: &UiCtx) -> El {
    let theme = cx.theme();
    el().key(format!("{key}-box"))
        .w_full()
        .min_w(0.0)
        .h(height)
        .px(4.0)
        .center()
        .clip_x()
        .radius(theme.border_radius_base)
        .fill(bg)
        .child(
            text(label.to_owned())
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(fg)
                .truncate()
                .min_w(0.0),
        )
}

fn make_col(key: &str, span: u8, bg: Color, fg: Color, label: &str, cx: &UiCtx) -> Col {
    Col::new(span)
        .key(key.to_owned())
        .child(grid_block(key, bg, fg, label, BLOCK_HEIGHT, cx))
}

fn build_basic_layout(cx: &UiCtx) -> El {
    let pal = LayoutPalette::from_theme(cx.theme());

    col()
        .key("layout-basic-rows")
        .w_full()
        .min_w(0.0)
        .gap(ROW_GAP)
        .child(
            Row::new()
                .key("layout-basic-r1")
                .col(make_col("layout-basic-r1-c0", 24, pal.purple_dark, pal.label_dark_bg_fg, "24", cx))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-basic-r2")
                .cols((0..2).map(|i| {
                    let bg = if i % 2 == 0 { pal.purple } else { pal.purple_light };
                    make_col(&format!("layout-basic-r2-c{i}"), 12, bg, pal.label_fg, "12", cx)
                }))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-basic-r3")
                .cols((0..3).map(|i| {
                    let bg = if i % 2 == 0 { pal.purple } else { pal.purple_light };
                    make_col(&format!("layout-basic-r3-c{i}"), 8, bg, pal.label_fg, "8", cx)
                }))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-basic-r4")
                .cols((0..4).map(|i| {
                    let bg = if i % 2 == 0 { pal.purple } else { pal.purple_light };
                    make_col(&format!("layout-basic-r4-c{i}"), 6, bg, pal.label_fg, "6", cx)
                }))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-basic-r5")
                .cols((0..6).map(|i| {
                    let bg = if i % 2 == 0 { pal.purple } else { pal.purple_light };
                    make_col(&format!("layout-basic-r5-c{i}"), 4, bg, pal.label_fg, "4", cx)
                }))
                .build(cx),
        )
}

fn build_column_spacing(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let pal = LayoutPalette::from_theme(theme);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let gutter_val = store.get_or_insert_with(&scope, STORE_GUTTER, || 20.0_f32);
    let presets = [(0.0_f32, "0px"), (10.0, "10px"), (20.0, "20px"), (32.0, "32px")];

    let controls = row()
        .key("layout-gutter-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            text("gutter:")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .children(presets.into_iter().map(|(val, lbl)| {
            let store = store.clone();
            let scope = scope.clone();
            let active = (gutter_val - val).abs() < 0.1;
            Button::new(lbl)
                .key(format!("layout-gutter-btn-{lbl}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!active)
                .on_press_any(move |_| store.set(&scope, STORE_GUTTER, val))
                .build(cx)
        }))
        .child(pill_badge(
            &format!("gutter = {gutter_val:.0}px"),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ));

    col()
        .key("layout-gutter-root")
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(controls)
        .child(
            Row::new()
                .key("layout-gutter-row")
                .gutter(gutter_val)
                .cols((0..4).map(|i| {
                    make_col(
                        &format!("layout-gutter-c{i}"),
                        6,
                        pal.purple,
                        pal.label_fg,
                        "6",
                        cx,
                    )
                }))
                .build(cx),
        )
}

fn build_hybrid_layout(cx: &UiCtx) -> El {
    let pal = LayoutPalette::from_theme(cx.theme());

    col()
        .key("layout-hybrid-rows")
        .w_full()
        .min_w(0.0)
        .gap(ROW_GAP)
        .child(
            Row::new()
                .key("layout-hybrid-r1")
                .gutter(20.0)
                .col(make_col("layout-hybrid-r1-c0", 16, pal.purple, pal.label_fg, "16", cx))
                .col(make_col("layout-hybrid-r1-c1", 8, pal.purple, pal.label_fg, "8", cx))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-hybrid-r2")
                .gutter(20.0)
                .col(make_col("layout-hybrid-r2-c0", 8, pal.purple, pal.label_fg, "8", cx))
                .col(make_col("layout-hybrid-r2-c1", 8, pal.purple, pal.label_fg, "8", cx))
                .col(make_col("layout-hybrid-r2-c2", 4, pal.purple, pal.label_fg, "4", cx))
                .col(make_col("layout-hybrid-r2-c3", 4, pal.purple, pal.label_fg, "4", cx))
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-hybrid-r3")
                .gutter(20.0)
                .col(make_col("layout-hybrid-r3-c0", 4, pal.purple, pal.label_fg, "4", cx))
                .col(make_col("layout-hybrid-r3-c1", 16, pal.purple, pal.label_fg, "16", cx))
                .col(make_col("layout-hybrid-r3-c2", 4, pal.purple, pal.label_fg, "4", cx))
                .build(cx),
        )
}

fn build_column_offset(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let pal = LayoutPalette::from_theme(theme);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let swapped = store.get_or_insert_with(&scope, STORE_PUSH_PULL_SWAPPED, || false);

    let (first_push, second_pull, first_lbl, second_lbl) = if swapped {
        (16, 8, "8 (push 16)", "16 (pull 8)")
    } else {
        (0, 0, "8 (first)", "16 (second)")
    };

    col()
        .key("layout-offset-rows")
        .w_full()
        .min_w(0.0)
        .gap(ROW_GAP)
        .child(
            Row::new()
                .key("layout-offset-r1")
                .gutter(20.0)
                .col(make_col("layout-offset-r1-c0", 6, pal.purple, pal.label_fg, "6", cx))
                .col(
                    make_col("layout-offset-r1-c1", 6, pal.purple, pal.label_fg, "6 / off 6", cx)
                        .offset(6),
                )
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-offset-r2")
                .gutter(20.0)
                .col(
                    make_col("layout-offset-r2-c0", 6, pal.purple, pal.label_fg, "6 / off 6", cx)
                        .offset(6),
                )
                .col(
                    make_col("layout-offset-r2-c1", 6, pal.purple, pal.label_fg, "6 / off 6", cx)
                        .offset(6),
                )
                .build(cx),
        )
        .child(
            Row::new()
                .key("layout-offset-r3")
                .gutter(20.0)
                .col(
                    make_col("layout-offset-r3-c0", 12, pal.purple, pal.label_fg, "12 / off 6", cx)
                        .offset(6),
                )
                .build(cx),
        )
        .child(
            col()
                .key("layout-push-pull-demo")
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .pt(4.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(
                            text("Interactive push / pull reorder:")
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Button::new(if swapped { "Reset order" } else { "Swap via push/pull" })
                                .key("layout-push-pull-toggle")
                                .size(ComponentSize::Small)
                                .primary()
                                .plain(!swapped)
                                .on_press_any(move |_| {
                                    store.set(&scope, STORE_PUSH_PULL_SWAPPED, !swapped);
                                })
                                .build(cx),
                        ),
                )
                .child(
                    Row::new()
                        .key("layout-push-pull-row")
                        .gutter(20.0)
                        .col(
                            make_col(
                                "layout-pp-c0",
                                8,
                                pal.purple_dark,
                                pal.label_dark_bg_fg,
                                first_lbl,
                                cx,
                            )
                            .push(first_push),
                        )
                        .col(
                            make_col(
                                "layout-pp-c1",
                                16,
                                pal.purple_light,
                                pal.label_fg,
                                second_lbl,
                                cx,
                            )
                            .pull(second_pull),
                        )
                        .build(cx),
                ),
        )
}

fn build_alignment(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let pal = LayoutPalette::from_theme(theme);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let active_align_idx = store.get_or_insert_with(&scope, STORE_ALIGN, || 1_u8);

    let justify_cases = [
        ("start", RowJustify::Start),
        ("center", RowJustify::Center),
        ("end", RowJustify::End),
        ("space-between", RowJustify::SpaceBetween),
        ("space-around", RowJustify::SpaceAround),
        ("space-evenly", RowJustify::SpaceEvenly),
    ];

    let align_cases = [
        (0_u8, "top", RowAlign::Top),
        (1_u8, "middle", RowAlign::Middle),
        (2_u8, "bottom", RowAlign::Bottom),
    ];
    let active_align = align_cases
        .iter()
        .find(|(idx, _, _)| *idx == active_align_idx)
        .map(|(_, _, a)| *a)
        .unwrap_or(RowAlign::Middle);

    let justify_rows = justify_cases.into_iter().map(|(label, justify)| {
        col()
            .key(format!("layout-align-{label}-wrap"))
            .w_full()
            .min_w(0.0)
            .gap(6.0)
            .child(
                text(format!("justify=\"{label}\""))
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary),
            )
            .child(
                el().w_full()
                    .min_w(0.0)
                    .py(10.0)
                    .radius(theme.border_radius_base)
                    .fill(pal.row_bg)
                    .child(
                        Row::new()
                            .key(format!("layout-align-{label}"))
                            .justify(justify)
                            .cols((0..3).map(|i| {
                                let bg = if i % 2 == 0 { pal.purple } else { pal.purple_light };
                                make_col(
                                    &format!("layout-align-{label}-c{i}"),
                                    6,
                                    bg,
                                    pal.label_fg,
                                    "6",
                                    cx,
                                )
                            }))
                            .build(cx),
                    ),
            )
    });

    let align_controls = row()
        .key("layout-valign-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            text("align:")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .children(align_cases.into_iter().map(|(idx, label, _)| {
            let store = store.clone();
            let scope = scope.clone();
            Button::new(label)
                .key(format!("layout-valign-btn-{label}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(active_align_idx != idx)
                .on_press_any(move |_| store.set(&scope, STORE_ALIGN, idx))
                .build(cx)
        }));

    let align_demo = el()
        .w_full()
        .min_w(0.0)
        .py(10.0)
        .radius(theme.border_radius_base)
        .fill(pal.row_bg)
        .child(
            Row::new()
                .key("layout-valign-row")
                .gutter(12.0)
                .justify(RowJustify::SpaceAround)
                .align(active_align)
                .col(
                    Col::new(6)
                        .key("layout-valign-c0")
                        .child(grid_block("layout-valign-c0", pal.purple, pal.label_fg, "h:28", 28.0, cx)),
                )
                .col(
                    Col::new(6)
                        .key("layout-valign-c1")
                        .child(grid_block("layout-valign-c1", pal.purple_light, pal.label_fg, "h:56", 56.0, cx)),
                )
                .col(
                    Col::new(6)
                        .key("layout-valign-c2")
                        .child(grid_block("layout-valign-c2", pal.purple_dark, pal.label_dark_bg_fg, "h:36", 36.0, cx)),
                )
                .build(cx),
        );

    col()
        .key("layout-alignment-root")
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .children(justify_rows)
        .child(
            col()
                .key("layout-valign-section")
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .pt(8.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                .child(align_controls)
                .child(align_demo),
        )
}

fn bp_label(bp: Breakpoint) -> &'static str {
    match bp {
        Breakpoint::Xs => "xs (<768px)",
        Breakpoint::Sm => "sm (≥768px)",
        Breakpoint::Md => "md (≥992px)",
        Breakpoint::Lg => "lg (≥1200px)",
        Breakpoint::Xl => "xl (≥1920px)",
    }
}

fn build_responsive_layout(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let pal = LayoutPalette::from_theme(theme);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let sim_idx = store.get_or_insert_with(&scope, STORE_BP_SIM, || 0_u8);

    let sim_options: [(u8, &str, Option<f32>); 6] = [
        (0, "Auto", None),
        (1, "xs (600)", Some(600.0)),
        (2, "sm (800)", Some(800.0)),
        (3, "md (1024)", Some(1024.0)),
        (4, "lg (1440)", Some(1440.0)),
        (5, "xl (1920)", Some(1920.0)),
    ];
    let sim_width = sim_options
        .iter()
        .find(|(idx, _, _)| *idx == sim_idx)
        .and_then(|(_, _, w)| *w);

    let sim_cx = match sim_width {
        Some(w) => cx.with_theme(theme.clone().with_viewport(w)),
        None => cx.clone(),
    };
    let active_bp = sim_cx.theme().breakpoint();

    let (outer_span, inner_span) = match active_bp {
        Breakpoint::Xs => (8_u8, 4_u8),
        Breakpoint::Sm => (6, 6),
        Breakpoint::Md => (4, 8),
        Breakpoint::Lg => (3, 9),
        Breakpoint::Xl => (1, 11),
    };

    let controls = row()
        .key("layout-resp-controls")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children(sim_options.into_iter().map(|(idx, label, _)| {
            let store = store.clone();
            let scope = scope.clone();
            Button::new(label)
                .key(format!("layout-resp-btn-{idx}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(sim_idx != idx)
                .on_press_any(move |_| store.set(&scope, STORE_BP_SIM, idx))
                .build(cx)
        }))
        .child(pill_badge(
            &format!("Active: {}", bp_label(active_bp)),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    let outer_lbl = format!("{outer_span}");
    let inner_lbl = format!("{inner_span}");

    let responsive_row = Row::new()
        .key("layout-resp-row")
        .gutter(10.0)
        .col(
            Col::new(24)
                .key("layout-resp-c0")
                .xs(8)
                .sm(6)
                .md(4)
                .lg(3)
                .xl(1)
                .child(grid_block("layout-resp-c0", pal.purple, pal.label_fg, &outer_lbl, BLOCK_HEIGHT, &sim_cx)),
        )
        .col(
            Col::new(24)
                .key("layout-resp-c1")
                .xs(4)
                .sm(6)
                .md(8)
                .lg(9)
                .xl(11)
                .child(grid_block("layout-resp-c1", pal.purple_light, pal.label_fg, &inner_lbl, BLOCK_HEIGHT, &sim_cx)),
        )
        .col(
            Col::new(24)
                .key("layout-resp-c2")
                .xs(4)
                .sm(6)
                .md(8)
                .lg(9)
                .xl(11)
                .child(grid_block("layout-resp-c2", pal.purple, pal.label_fg, &inner_lbl, BLOCK_HEIGHT, &sim_cx)),
        )
        .col(
            Col::new(24)
                .key("layout-resp-c3")
                .xs(8)
                .sm(6)
                .md(4)
                .lg(3)
                .xl(1)
                .child(grid_block("layout-resp-c3", pal.purple_light, pal.label_fg, &outer_lbl, BLOCK_HEIGHT, &sim_cx)),
        )
        .build(&sim_cx);

    let spec_row = Row::new()
        .key("layout-resp-spec-row")
        .gutter(10.0)
        .col(
            Col::new(24)
                .key("layout-resp-spec-c0")
                .xs_spec(ColSpec::span(24))
                .sm_spec(ColSpec::new().with_span(12).offset(0))
                .md_spec(ColSpec::new().with_span(10).offset(2))
                .lg_spec(ColSpec::new().with_span(8).offset(4))
                .xl_spec(ColSpec::new().with_span(6).offset(6))
                .child(grid_block(
                    "layout-resp-spec-c0",
                    pal.purple_dark,
                    pal.label_dark_bg_fg,
                    "ColSpec (span + offset)",
                    BLOCK_HEIGHT,
                    &sim_cx,
                )),
        )
        .build(&sim_cx);

    col()
        .key("layout-resp-root")
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(controls)
        .child(responsive_row)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text("Cascade object syntax (`ColSpec` with responsive `span` + `offset`):")
                        .font(theme.font_extra_small())
                        .color(theme.text_color_secondary),
                )
                .child(spec_row),
        )
}

fn build_api_section(is_zh: bool, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let tab = store.get_or_insert_with(&scope, STORE_API_TAB, || 0_u8);
    let tabs = [
        (0_u8, if is_zh { "全部" } else { "All" }),
        (1_u8, "Row"),
        (2_u8, "Col"),
        (3_u8, "ColSpec"),
    ];

    let tab_bar = row()
        .key("layout-api-tabs")
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children(tabs.into_iter().map(|(idx, label)| {
            let store = store.clone();
            let scope = scope.clone();
            Button::new(label)
                .key(format!("layout-api-tab-{idx}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(tab != idx)
                .on_press_any(move |_| store.set(&scope, STORE_API_TAB, idx))
                .build(cx)
        }));

    let mut section = col()
        .key("layout-api-section")
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(tab_bar);

    if tab == 0 || tab == 1 {
        section = section.child(api_table(
            if is_zh { "Row 属性" } else { "Row Attributes" },
            ROW_API_ROWS,
            cx,
        ));
    }
    if tab == 0 || tab == 2 {
        section = section.child(api_table(
            if is_zh { "Col 属性" } else { "Col Attributes" },
            COL_API_ROWS,
            cx,
        ));
    }
    if tab == 0 || tab == 3 {
        section = section.child(api_table(
            if is_zh { "ColSpec 字段" } else { "ColSpec Fields" },
            COL_SPEC_API_ROWS,
            cx,
        ));
    }

    section
}

const ROW_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "gutter", desc: "Grid spacing between columns in logical pixels", ty: "f32", default: "0.0" },
    ApiRow { name: "justify", desc: "Horizontal flex alignment of columns", ty: "RowJustify", default: "Start" },
    ApiRow { name: "align", desc: "Vertical cross-axis alignment (None keeps stretch)", ty: "Option<RowAlign>", default: "None" },
    ApiRow { name: "wrap", desc: "Allow columns to wrap onto multiple lines", ty: "bool", default: "true" },
    ApiRow { name: "key", desc: "Stable Rune element key for this row", ty: "impl Into<String>", default: "None" },
];

const COL_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "span", desc: "Number of 24-grid columns spanned (0 hides col)", ty: "u8", default: "24" },
    ApiRow { name: "offset", desc: "Left spacing offset in columns (0..=24)", ty: "u8", default: "0" },
    ApiRow { name: "push", desc: "Columns shifted right visually without moving siblings", ty: "u8", default: "0" },
    ApiRow { name: "pull", desc: "Columns shifted left visually without moving siblings", ty: "u8", default: "0" },
    ApiRow { name: "xs / xs_spec", desc: "Responsive columns for <768px", ty: "u8 / ColSpec", default: "None" },
    ApiRow { name: "sm / sm_spec", desc: "Responsive columns for ≥768px", ty: "u8 / ColSpec", default: "None" },
    ApiRow { name: "md / md_spec", desc: "Responsive columns for ≥992px", ty: "u8 / ColSpec", default: "None" },
    ApiRow { name: "lg / lg_spec", desc: "Responsive columns for ≥1200px", ty: "u8 / ColSpec", default: "None" },
    ApiRow { name: "xl / xl_spec", desc: "Responsive columns for ≥1920px", ty: "u8 / ColSpec", default: "None" },
    ApiRow { name: "key", desc: "Stable Rune element key for the column content", ty: "impl Into<String>", default: "None" },
];

const COL_SPEC_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "span", desc: "Responsive column span override (0..=24)", ty: "Option<u8>", default: "None" },
    ApiRow { name: "offset", desc: "Responsive left offset override (0..=24)", ty: "Option<u8>", default: "None" },
    ApiRow { name: "push", desc: "Responsive visual push override (0..=24)", ty: "Option<u8>", default: "None" },
    ApiRow { name: "pull", desc: "Responsive visual pull override (0..=24)", ty: "Option<u8>", default: "None" },
];
