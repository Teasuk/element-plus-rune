//! Interactive Element Plus `2.14.10` `Skeleton` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/skeleton/`:
//! - `basic-usage.vue`
//! - `configurable-rows.vue`
//! - `animation.vue`
//! - `customized-template.vue`
//! - `loading-state.vue`
//! - `rendering-with-data.vue`
//! - `avoiding-rendering-bouncing.vue`
//! - `initial-rendering-loading.vue`
//! - `leading-trailing-without-bouncing.vue`
//!
//! All demos default to `animated = false` on initial render so the documentation page stays at
//! strict `0 FPS` idle until the user toggles animation on.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::skeleton::{
    Skeleton, SkeletonItem, SkeletonThrottle, SkeletonVariant, resolve_throttled_loading,
};
use element_plus_rune::form::{Switch, SwitchValue};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_KEY_DEMO_STATE: &str = "ep-doc-skeleton-demo-state";

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkeletonDemoState {
    rows: usize,
    animation_on: bool,
    loading_state: bool,
    loading_animated: bool,
    data_loading: bool,
    bounce_loading: bool,
    bounce_elapsed_ms: u64,
    initial_loading: bool,
    initial_elapsed_ms: u64,
    lt_loading: bool,
    lt_elapsed_ms: u64,
}

impl Default for SkeletonDemoState {
    fn default() -> Self {
        Self {
            rows: 5,
            animation_on: false,
            loading_state: true,
            loading_animated: false,
            data_loading: false,
            bounce_loading: false,
            bounce_elapsed_ms: 0,
            initial_loading: true,
            initial_elapsed_ms: 0,
            lt_loading: false,
            lt_elapsed_ms: 0,
        }
    }
}

fn read_state(cx: &UiCtx) -> SkeletonDemoState {
    cx.store()
        .get::<SkeletonDemoState>(cx.scope(), STORE_KEY_DEMO_STATE)
        .unwrap_or_default()
}

fn update_state(store: &WidgetStore, scope: &str, f: impl FnOnce(&mut SkeletonDemoState)) {
    let mut st = store
        .get::<SkeletonDemoState>(scope, STORE_KEY_DEMO_STATE)
        .unwrap_or_default();
    f(&mut st);
    store.set(scope, STORE_KEY_DEMO_STATE, st);
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "在需要等待加载内容的位置设置一个骨架屏，完整对齐 Element Plus 2.14.10 的 9 种占位形态、行数/数量控制、自定义模板、节流配置与 0 FPS 静态待机。"
    } else {
        "Show placeholder shapes while content loads, matching Element Plus 2.14.10 Skeleton & SkeletonItem variants, rows/count controls, custom templates, throttle options, and 0 FPS idle when static."
    };

    col()
        .key("ep-doc-skeleton")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "sk-demo-basic-usage",
            if is_zh {
                "基础用法 (basic-usage)"
            } else {
                "Basic usage"
            },
            "Default 4-line paragraph skeleton and a 100px circular avatar placeholder.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-configurable-rows",
            if is_zh {
                "更多参数 (configurable-rows)"
            } else {
                "Configurable rows"
            },
            "Adjust the paragraph row count interactively (official default: 5 rows plus first line).",
            build_configurable_rows(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-animation",
            if is_zh {
                "动画效果 (animation)"
            } else {
                "Animation"
            },
            "Official 1.4s CSS-ease WGSL shimmer sweep. Defaults to off so the page stays 0 FPS idle.",
            build_animation(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-customized-template",
            if is_zh {
                "自定义样式 (customized-template)"
            } else {
                "Customized template"
            },
            "Compose image, heading, and text SkeletonItem placeholders inside a 240px card.",
            build_customized_template(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-loading-state",
            if is_zh {
                "加载状态 (loading-state)"
            } else {
                "Loading state"
            },
            "Toggle between the skeleton card template and loaded card content.",
            build_loading_state(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-rendering-with-data",
            if is_zh {
                "渲染多条数据 (rendering-with-data)"
            } else {
                "Rendering with data"
            },
            "Horizontal `count = 3` skeleton card strip swapping cleanly into 3 loaded cards.",
            build_rendering_with_data(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-avoiding-rendering-bouncing",
            if is_zh {
                "防止渲染抖动 (avoiding-rendering-bouncing)"
            } else {
                "Avoiding rendering bouncing"
            },
            "Numeric `throttle = 500ms` delays entering the skeleton state; step elapsed time to preview.",
            build_avoiding_rendering_bouncing(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-initial-rendering-loading",
            if is_zh {
                "初始渲染加载 (initial-rendering-loading)"
            } else {
                "Initial rendering loading"
            },
            "Object `throttle = { leading: 500, initVal: true }` renders loading immediately on mount.",
            build_initial_rendering_loading(cx),
            cx,
        ))
        .child(demo_card(
            "sk-demo-leading-trailing-without-bouncing",
            if is_zh {
                "防抖动显示与隐藏 (leading-trailing-without-bouncing)"
            } else {
                "Leading & trailing without bouncing"
            },
            "Object `throttle = { leading: 500, trailing: 500, initVal: true }` delays both enter and exit.",
            build_leading_trailing_without_bouncing(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Skeleton 属性"
            } else {
                "Skeleton Attributes"
            },
            SKELETON_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "SkeletonItem 属性"
            } else {
                "SkeletonItem Attributes"
            },
            SKELETON_ITEM_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Skeleton 插槽"
            } else {
                "Skeleton Slots"
            },
            SKELETON_SLOT_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "configurable-rows" => build_configurable_rows(cx),
        "animation" => build_animation(cx),
        "customized-template" => build_customized_template(cx),
        "loading-state" => build_loading_state(cx),
        "rendering-with-data" => build_rendering_with_data(cx),
        "avoiding-rendering-bouncing" => build_avoiding_rendering_bouncing(cx),
        "initial-rendering-loading" => build_initial_rendering_loading(cx),
        "leading-trailing-without-bouncing" => build_leading_trailing_without_bouncing(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(Skeleton::new().key("sk-basic-default").build(cx))
        .child(
            Skeleton::new()
                .key("sk-basic-circle")
                .circle_size(100.0)
                .template(
                    SkeletonItem::with_variant(SkeletonVariant::Circle)
                        .key("sk-basic-circle/item")
                        .size(100.0)
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .pt(4.0)
                .child(
                    text(if is_zh {
                        "全部 9 种 SkeletonItem 形态"
                    } else {
                        "All 9 SkeletonItem variants"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(12.0)
                        .items_center()
                        .child(variant_chip("circle", SkeletonItem::with_variant(SkeletonVariant::Circle).size(32.0).build(cx), cx))
                        .child(variant_chip("button", SkeletonItem::with_variant(SkeletonVariant::Button).width(64.0).height(32.0).build(cx), cx))
                        .child(variant_chip("image", SkeletonItem::with_variant(SkeletonVariant::Image).size(48.0).build(cx), cx))
                        .child(variant_chip("h1", SkeletonItem::with_variant(SkeletonVariant::H1).width(72.0).build(cx), cx))
                        .child(variant_chip("h3", SkeletonItem::with_variant(SkeletonVariant::H3).width(72.0).build(cx), cx))
                        .child(variant_chip("p", SkeletonItem::with_variant(SkeletonVariant::P).width(72.0).build(cx), cx))
                        .child(variant_chip("text", SkeletonItem::with_variant(SkeletonVariant::Text).width(72.0).build(cx), cx))
                        .child(variant_chip("caption", SkeletonItem::with_variant(SkeletonVariant::Caption).width(72.0).build(cx), cx))
                        .child(variant_chip("rect", SkeletonItem::with_variant(SkeletonVariant::Rect).width(72.0).height(24.0).build(cx), cx)),
                ),
        )
}

fn variant_chip(label: &str, preview: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_fit()
        .gap(4.0)
        .items_center()
        .child(preview)
        .child(
            text(label)
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary),
        )
}

fn build_configurable_rows(cx: &UiCtx) -> El {
    let st = read_state(cx);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let theme = cx.theme();

    let s_dec = store.clone();
    let sc_dec = scope.clone();
    let s_inc = store.clone();
    let sc_inc = scope.clone();

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("-")
                        .key("sk-rows-dec")
                        .size(ComponentSize::Small)
                        .disabled(st.rows <= 1)
                        .on_press_any(move |_| {
                            update_state(&s_dec, &sc_dec, |d| {
                                d.rows = d.rows.saturating_sub(1).max(1);
                            });
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("rows = {}", st.rows),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                ))
                .child(
                    Button::new("+")
                        .key("sk-rows-inc")
                        .size(ComponentSize::Small)
                        .disabled(st.rows >= 8)
                        .on_press_any(move |_| {
                            update_state(&s_inc, &sc_inc, |d| {
                                d.rows = (d.rows + 1).min(8);
                            });
                        })
                        .build(cx),
                ),
        )
        .child(Skeleton::new().key("sk-cfg-rows").rows(st.rows).build(cx))
}

fn build_animation(cx: &UiCtx) -> El {
    let st = read_state(cx);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    text(if is_zh { "启用流光动画" } else { "Animated shimmer" })
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .child(
                    Switch::new()
                        .key("sk-anim-switch")
                        .checked(st.animation_on)
                        .on_change_handler(move |v: SwitchValue, _| {
                            let on = v.as_bool().unwrap_or(false);
                            update_state(&store, &scope, |d| d.animation_on = on);
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    if st.animation_on { "60 FPS" } else { "0 FPS idle" },
                    if st.animation_on {
                        theme.warning.light_9
                    } else {
                        theme.success.light_9
                    },
                    if st.animation_on {
                        theme.warning.base
                    } else {
                        theme.success.base
                    },
                    None,
                    cx,
                )),
        )
        .child(
            Skeleton::new()
                .key("sk-anim-target")
                .rows(5)
                .animated(st.animation_on)
                .build(cx),
        )
}

fn build_customized_template(cx: &UiCtx) -> El {
    let tpl = card_skeleton_template("sk-custom-tpl", 240.0, false, cx);
    Skeleton::new()
        .key("sk-custom")
        .width(240.0)
        .template(tpl)
        .build(cx)
}

fn build_loading_state(cx: &UiCtx) -> El {
    let st = read_state(cx);
    let store_l = cx.store().clone();
    let scope_l = cx.scope().to_owned();
    let store_a = cx.store().clone();
    let scope_a = cx.scope().to_owned();
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    row()
                        .w_fit()
                        .gap(8.0)
                        .center_y()
                        .child(
                            text(if is_zh { "切换加载状态" } else { "Switch Loading" })
                                .font(theme.font_base())
                                .color(theme.text_color_regular),
                        )
                        .child(
                            Switch::new()
                                .key("sk-loading-switch")
                                .checked(st.loading_state)
                                .on_change_handler(move |v: SwitchValue, _| {
                                    let on = v.as_bool().unwrap_or(false);
                                    update_state(&store_l, &scope_l, |d| d.loading_state = on);
                                })
                                .build(cx),
                        ),
                )
                .child(
                    row()
                        .w_fit()
                        .gap(8.0)
                        .center_y()
                        .child(
                            text(if is_zh { "动画" } else { "Animated" })
                                .font(theme.font_base())
                                .color(theme.text_color_regular),
                        )
                        .child(
                            Switch::new()
                                .key("sk-loading-anim-switch")
                                .checked(st.loading_animated)
                                .on_change_handler(move |v: SwitchValue, _| {
                                    let on = v.as_bool().unwrap_or(false);
                                    update_state(&store_a, &scope_a, |d| d.loading_animated = on);
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(
            Skeleton::new()
                .key("sk-loading-demo")
                .width(240.0)
                .loading(st.loading_state)
                .animated(st.loading_animated)
                .template(card_skeleton_template(
                    "sk-loading-tpl",
                    240.0,
                    st.loading_animated,
                    cx,
                ))
                .child(sample_media_card(
                    "sk-loading-card",
                    "Delicious hamburger",
                    "Element Plus Rune Demo",
                    theme.warning.light_8,
                    theme.warning.base,
                    cx,
                ))
                .build(cx),
        )
}

fn build_rendering_with_data(cx: &UiCtx) -> El {
    let st = read_state(cx);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let cards = row()
        .w_full()
        .min_w(0.0)
        .gap(8.0)
        .child(sample_data_card(
            "sk-data-card-0",
            "Deer",
            "Thu Dec 31 2026",
            "Operation button",
            theme.success.light_8,
            theme.success.base,
            cx,
        ))
        .child(sample_data_card(
            "sk-data-card-1",
            "Horse",
            "Thu Dec 31 2026",
            "Operation button",
            theme.primary.light_8,
            theme.primary.base,
            cx,
        ))
        .child(sample_data_card(
            "sk-data-card-2",
            "Mountain Lion",
            "Thu Dec 31 2026",
            "Operation button",
            theme.warning.light_8,
            theme.warning.base,
            cx,
        ));

    col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(if st.data_loading {
                        if is_zh { "显示已加载数据" } else { "Show loaded data" }
                    } else if is_zh {
                        "点击重新加载"
                    } else {
                        "Click me to reload"
                    })
                    .key("sk-data-reload-btn")
                    .on_press_any(move |_| {
                        update_state(&store, &scope, |d| d.data_loading = !d.data_loading);
                    })
                    .build(cx),
                ),
        )
        .child(
            Skeleton::new()
                .key("sk-data-list")
                .loading(st.data_loading)
                .count(3)
                .horizontal(true)
                .group_gap(8.0)
                .template_builder(|inner_cx, idx, anim| {
                    card_skeleton_template(&format!("sk-data-tpl-{idx}"), 180.0, anim, inner_cx)
                })
                .child(cards)
                .build(cx),
        )
}

fn build_avoiding_rendering_bouncing(cx: &UiCtx) -> El {
    let st = read_state(cx);
    build_throttle_demo(
        ThrottleDemoSpec {
            id_prefix: "sk-bounce",
            throttle: SkeletonThrottle::ms(500),
            loading: st.bounce_loading,
            elapsed_ms: st.bounce_elapsed_ms,
            label: "throttle = 500ms",
            card_meta: "Thu Dec 31 2026",
            card_btn: "operation button",
            show_controls: false,
            on_toggle: |d, on| {
                d.bounce_loading = on;
                d.bounce_elapsed_ms = 0;
            },
            on_step: |d, ms| d.bounce_elapsed_ms = ms,
        },
        cx,
    )
}

fn build_initial_rendering_loading(cx: &UiCtx) -> El {
    let st = read_state(cx);
    build_throttle_demo(
        ThrottleDemoSpec {
            id_prefix: "sk-initial",
            throttle: SkeletonThrottle::leading(500, true),
            loading: st.initial_loading,
            elapsed_ms: st.initial_elapsed_ms,
            label: "{ leading: 500, initVal: true }",
            card_meta: "{ leading: 500, initVal: true }",
            card_btn: "Action",
            show_controls: true,
            on_toggle: |d, on| {
                d.initial_loading = on;
                d.initial_elapsed_ms = 0;
            },
            on_step: |d, ms| d.initial_elapsed_ms = ms,
        },
        cx,
    )
}

fn build_leading_trailing_without_bouncing(cx: &UiCtx) -> El {
    let st = read_state(cx);
    build_throttle_demo(
        ThrottleDemoSpec {
            id_prefix: "sk-lt",
            throttle: SkeletonThrottle::options(Some(500), Some(500), true),
            loading: st.lt_loading,
            elapsed_ms: st.lt_elapsed_ms,
            label: "{ leading: 500, trailing: 500, initVal: true }",
            card_meta: "{ leading: 500, trailing: 500, initVal: true }",
            card_btn: "Action",
            show_controls: true,
            on_toggle: |d, on| {
                d.lt_loading = on;
                d.lt_elapsed_ms = 0;
            },
            on_step: |d, ms| d.lt_elapsed_ms = ms,
        },
        cx,
    )
}

struct ThrottleDemoSpec {
    id_prefix: &'static str,
    throttle: SkeletonThrottle,
    loading: bool,
    elapsed_ms: u64,
    label: &'static str,
    card_meta: &'static str,
    card_btn: &'static str,
    show_controls: bool,
    on_toggle: fn(&mut SkeletonDemoState, bool),
    on_step: fn(&mut SkeletonDemoState, u64),
}

fn build_throttle_demo(spec: ThrottleDemoSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ui_loading = resolve_throttled_loading(
        spec.loading,
        Some(spec.throttle),
        Some(spec.elapsed_ms),
    );

    let store_sw = cx.store().clone();
    let scope_sw = cx.scope().to_owned();
    let on_toggle = spec.on_toggle;

    let mut header = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            text(if is_zh { "切换加载状态" } else { "Switch Loading" })
                .font(theme.font_base())
                .color(theme.text_color_regular),
        )
        .child(
            Switch::new()
                .key(format!("{}-switch", spec.id_prefix))
                .checked(spec.loading)
                .on_change_handler(move |v: SwitchValue, _| {
                    let on = v.as_bool().unwrap_or(false);
                    update_state(&store_sw, &scope_sw, |d| on_toggle(d, on));
                })
                .build(cx),
        );

    if spec.show_controls {
        header = header
            .child(pill_badge(
                spec.label,
                theme.fill_color_light,
                theme.text_color_secondary,
                Some(theme.border_color_lighter),
                cx,
            ))
            .child(pill_badge(
                &format!("elapsed: {}ms -> uiLoading={ui_loading}", spec.elapsed_ms),
                if ui_loading {
                    theme.primary.light_9
                } else {
                    theme.success.light_9
                },
                if ui_loading {
                    theme.primary.base
                } else {
                    theme.success.base
                },
                None,
                cx,
            ));
    }

    let mut container = col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(header);

    if spec.show_controls {
        let store_0 = cx.store().clone();
        let scope_0 = cx.scope().to_owned();
        let on_step_0 = spec.on_step;
        let store_500 = cx.store().clone();
        let scope_500 = cx.scope().to_owned();
        let on_step_500 = spec.on_step;

        container = container.child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("t = 0ms")
                        .key(format!("{}-t0", spec.id_prefix))
                        .size(ComponentSize::Small)
                        .plain(spec.elapsed_ms != 0)
                        .button_type(if spec.elapsed_ms == 0 {
                            ButtonType::Primary
                        } else {
                            ButtonType::Default
                        })
                        .on_press_any(move |_| {
                            update_state(&store_0, &scope_0, |d| on_step_0(d, 0));
                        })
                        .build(cx),
                )
                .child(
                    Button::new("t = 500ms")
                        .key(format!("{}-t500", spec.id_prefix))
                        .size(ComponentSize::Small)
                        .plain(spec.elapsed_ms < 500)
                        .button_type(if spec.elapsed_ms >= 500 {
                            ButtonType::Primary
                        } else {
                            ButtonType::Default
                        })
                        .on_press_any(move |_| {
                            update_state(&store_500, &scope_500, |d| on_step_500(d, 500));
                        })
                        .build(cx),
                ),
        );
    }

    let card = if spec.show_controls {
        sample_media_card(
            &format!("{}-card", spec.id_prefix),
            "Delicious hamburger",
            spec.card_meta,
            theme.warning.light_8,
            theme.warning.base,
            cx,
        )
    } else {
        sample_official_card(
            &format!("{}-card", spec.id_prefix),
            "Delicious hamburger",
            spec.card_meta,
            spec.card_btn,
            cx,
        )
    };

    container.child(
        Skeleton::new()
            .key(format!("{}-sk", spec.id_prefix))
            .width(240.0)
            .loading(spec.loading)
            .throttle(spec.throttle)
            .throttle_elapsed_ms(spec.elapsed_ms)
            .template(card_skeleton_template(
                &format!("{}-tpl", spec.id_prefix),
                240.0,
                false,
                cx,
            ))
            .child(card)
            .build(cx),
    )
}

fn card_skeleton_template(key: &str, image_h: f32, animated: bool, cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .key(key.to_owned())
        .w_full()
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .fill(theme.bg_color)
        .clip_soft(0.0)
        .child(
            SkeletonItem::with_variant(SkeletonVariant::Image)
                .key(format!("{key}/img"))
                .height(image_h)
                .animated(animated)
                .build(cx),
        )
        .child(
            col()
                .w_full()
                .padding(14.0)
                .gap(12.0)
                .child(
                    SkeletonItem::with_variant(SkeletonVariant::H3)
                        .key(format!("{key}/title"))
                        .width_frac(0.5)
                        .animated(animated)
                        .build(cx),
                )
                .child(
                    row()
                        .w_full()
                        .gap(16.0)
                        .center_y()
                        .child(
                            el().grow(1.0).min_w(0.0).child(
                                SkeletonItem::with_variant(SkeletonVariant::Text)
                                    .key(format!("{key}/meta-l"))
                                    .animated(animated)
                                    .build(cx),
                            ),
                        )
                        .child(
                            SkeletonItem::with_variant(SkeletonVariant::Text)
                                .key(format!("{key}/meta-r"))
                                .width_frac(0.3)
                                .animated(animated)
                                .build(cx),
                        ),
                ),
        )
}

fn sample_data_card(
    key: &str,
    title: &str,
    meta: &str,
    btn_label: &str,
    banner_bg: rune::Color,
    accent: rune::Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let card = col()
        .key(key.to_owned())
        .grow(1.0)
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_light)
        .fill(theme.bg_color)
        .clip_soft(0.0)
        .child(
            el().w_full()
                .h(140.0)
                .fill(banner_bg)
                .center()
                .child(
                    ElIcon::new(&icons::PICTURE_FILLED)
                        .size(48.0)
                        .color(accent)
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(14.0)
                .gap(4.0)
                .child(
                    text(title)
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                )
                .child(
                    text(meta)
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                )
                .child(
                    row().w_full().justify_start().child(
                        Button::new(btn_label)
                            .key(format!("{key}/btn"))
                            .text(true)
                            .build(cx),
                    ),
                ),
        );
    theme.apply_shadow(card, &theme.box_shadow_light).shadow_outside()
}

fn sample_official_card(
    key: &str,
    title: &str,
    meta: &str,
    btn_label: &str,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let card = col()
        .key(key.to_owned())
        .w(240.0)
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_light)
        .fill(theme.bg_color)
        .clip_soft(0.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(14.0)
                .gap(4.0)
                .child(
                    text(title)
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                )
                .child(
                    text(meta)
                        .font(theme.font_base())
                        .color(theme.text_color_primary),
                )
                .child(
                    row().w_full().justify_start().child(
                        Button::new(btn_label)
                            .key(format!("{key}/btn"))
                            .text(true)
                            .build(cx),
                    ),
                ),
        );
    theme.apply_shadow(card, &theme.box_shadow_light).shadow_outside()
}

fn sample_media_card(
    key: &str,
    title: &str,
    meta: &str,
    banner_bg: rune::Color,
    accent: rune::Color,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    col()
        .key(key.to_owned())
        .w(240.0)
        .min_w(0.0)
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .fill(theme.bg_color)
        .clip_soft(0.0)
        .child(
            el().w_full()
                .h(140.0)
                .fill(banner_bg)
                .center()
                .child(
                    ElIcon::new(&icons::PICTURE_FILLED)
                        .size(48.0)
                        .color(accent)
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .padding(14.0)
                .gap(8.0)
                .child(
                    text(title)
                        .font(theme.font_strong())
                        .color(theme.text_color_primary),
                )
                .child(
                    row()
                        .w_full()
                        .justify_between()
                        .center_y()
                        .gap(8.0)
                        .child(
                            text(meta)
                                .font(theme.font_extra_small())
                                .color(theme.text_color_secondary)
                                .truncate()
                                .shrink_by(0.0)
                                .clip_x(),
                        )
                        .child(
                            Button::new("Action")
                                .key(format!("{key}/btn"))
                                .text(true)
                                .size(ComponentSize::Small)
                                .button_type(ButtonType::Primary)
                                .build(cx),
                        ),
                ),
        )
}

const SKELETON_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "animated",
        desc: "Whether to play the 1.4s CSS-ease WGSL shimmer sweep (false stays 0 FPS idle)",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "count",
        desc: "How many repeated placeholder groups to render",
        ty: "usize",
        default: "1",
    },
    ApiRow {
        name: "rows",
        desc: "Number of paragraph rows in the default template (renders 1 first line + rows)",
        ty: "usize",
        default: "3",
    },
    ApiRow {
        name: "loading",
        desc: "Whether to show the skeleton placeholder (false renders child)",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "throttle",
        desc: "Leading/trailing rendering delay and initVal mirror of useThrottleRender",
        ty: "Option<SkeletonThrottle>",
        default: "None",
    },
    ApiRow {
        name: "throttle_elapsed_ms",
        desc: "Elapsed ms since the last loading transition for deterministic throttle evaluation",
        ty: "Option<u64>",
        default: "None",
    },
    ApiRow {
        name: "horizontal",
        desc: "Lay out repeated groups horizontally (display: flex) with group_gap spacing",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "row_gap / group_gap",
        desc: "Spacing between paragraph lines and repeated groups in logical points",
        ty: "f32",
        default: "16.0",
    },
    ApiRow {
        name: "width",
        desc: "Optional explicit container width in logical points",
        ty: "f32",
        default: "100%",
    },
];

const SKELETON_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "variant",
        desc: "Placeholder shape preset",
        ty: "SkeletonVariant (p|text|h1|h3|caption|button|image|circle|rect)",
        default: "Text",
    },
    ApiRow {
        name: "animated",
        desc: "Enable shimmer shader on this item (respects theme.motion)",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "width / width_frac",
        desc: "Explicit pixel width or fractional parent width (0.0..=1.0)",
        ty: "f32",
        default: "variant preset",
    },
    ApiRow {
        name: "height / size",
        desc: "Explicit height or square diameter (circle defaults to 40px)",
        ty: "f32",
        default: "variant preset",
    },
    ApiRow {
        name: "radius",
        desc: "Corner radius override in logical points",
        ty: "f32",
        default: "border_radius_base / 50% / 0",
    },
    ApiRow {
        name: "is_first / is_last",
        desc: "Applies official 33% / 61% width for SkeletonVariant::P",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "bg_color / to_color",
        desc: "Overrides --el-skeleton-color and --el-skeleton-to-color",
        ty: "Color",
        default: "fill_color / fill_color_darker",
    },
    ApiRow {
        name: "icon_color / icon_size",
        desc: "Overrides PictureFilled tint/size for SkeletonVariant::Image",
        ty: "Color / f32",
        default: "border_color / 22%",
    },
];

const SKELETON_SLOT_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "template",
        desc: "Custom single placeholder tree (#template slot)",
        ty: "El",
        default: "default rows",
    },
    ApiRow {
        name: "template_builder",
        desc: "Per-index factory Fn(&UiCtx, usize, bool) -> El for multi-count or animated templates",
        ty: "Fn(&UiCtx, usize, bool) -> El",
        default: "None",
    },
    ApiRow {
        name: "child",
        desc: "Real content rendered when uiLoading is false (#default slot)",
        ty: "El",
        default: "empty",
    },
];
