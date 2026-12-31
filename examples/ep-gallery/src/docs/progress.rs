//! Interactive Element Plus `2.14.10` `Progress` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/progress/`:
//! - `linear-progress-bar`
//! - `internal-percentage`
//! - `custom-color`
//! - `circular-progress-bar`
//! - `dashboard-progress-bar`
//! - `customized-content`
//! - `indeterminate-progress`
//! - `striped-progress`

use element_plus_rune::basic::{Button, ButtonGroup, ButtonType};
use element_plus_rune::data::progress::{
    Progress, ProgressColorStop, ProgressStatus, ProgressType,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_KEY_DEMO_STATE: &str = "ep-doc-progress-demo-state";

#[derive(Clone, Debug, PartialEq)]
struct ProgressDemoState {
    custom_color_pct: f32,
    dashboard_pct: f32,
    dashboard_auto_pct: f32,
    striped_pct: f32,
    indeterminate_active: bool,
}

impl Default for ProgressDemoState {
    fn default() -> Self {
        Self {
            custom_color_pct: 20.0,
            dashboard_pct: 10.0,
            dashboard_auto_pct: 40.0,
            striped_pct: 70.0,
            indeterminate_active: true,
        }
    }
}

fn read_state(cx: &UiCtx) -> ProgressDemoState {
    cx.store()
        .get::<ProgressDemoState>(cx.scope(), STORE_KEY_DEMO_STATE)
        .unwrap_or_default()
}

fn update_state(store: &WidgetStore, scope: &str, f: impl FnOnce(&mut ProgressDemoState)) {
    let mut st = store
        .get::<ProgressDemoState>(scope, STORE_KEY_DEMO_STATE)
        .unwrap_or_default();
    f(&mut st);
    store.set(scope, STORE_KEY_DEMO_STATE, st);
}

fn official_color_stops() -> Vec<ProgressColorStop> {
    vec![
        ProgressColorStop::new(hex(0xF56C6C), 20.0),
        ProgressColorStop::new(hex(0xE6A23C), 40.0),
        ProgressColorStop::new(hex(0x5CB87A), 60.0),
        ProgressColorStop::new(hex(0x1989FA), 80.0),
        ProgressColorStop::new(hex(0x6F7AD3), 100.0),
    ]
}

fn custom_color_method(percentage: f32) -> rune::Color {
    if percentage < 30.0 {
        hex(0x909399)
    } else if percentage < 70.0 {
        hex(0xE6A23C)
    } else {
        hex(0x67C23A)
    }
}

fn full_format(percentage: f32) -> String {
    if (percentage - 100.0).abs() < f32::EPSILON {
        "Full".into()
    } else {
        format!("{}%", percentage.round() as i32)
    }
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于展示操作进度，完整对齐 Element Plus 2.14.10 的线形、内显百分比、自定义颜色、环形、仪表盘、自定义内容、动画与条纹进度条；环形与仪表盘复用 4× RGSS CircularArc 着色器并保持静态 0 FPS 空闲。"
    } else {
        "Show the progress of an operation, matching Element Plus 2.14.10 linear, internal percentage, custom colors, circular, dashboard, customized content, indeterminate, and striped progress bars. Circular and dashboard rings reuse the 4× RGSS CircularArc shader with 0 FPS static idle."
    };

    col()
        .key("ep-doc-progress")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "progress-demo-linear",
            if is_zh {
                "直线进度条 (linear-progress-bar)"
            } else {
                "Linear progress bar"
            },
            if is_zh {
                "支持默认 percentage、自定义 format 以及 success / warning / exception 状态色与图标。"
            } else {
                "Standard percentage bar, custom format callback, and semantic status colors with icons."
            },
            build_linear(cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-internal",
            if is_zh {
                "进度条内显示百分比标识 (internal-percentage)"
            } else {
                "Internal percentage"
            },
            if is_zh {
                "通过 text_inside(true) 与 stroke_width 将百分比文本置于进度条内部。"
            } else {
                "Use `text_inside(true)` and larger `stroke_width` to display percentage text inside the bar."
            },
            build_internal_percentage(cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-custom-color",
            if is_zh {
                "自定义进度条的颜色 (custom-color)"
            } else {
                "Custom color"
            },
            if is_zh {
                "支持单色 color、回调函数 color_fn 以及色阶数组 color_stops。"
            } else {
                "Override status colors with a single `color`, callback `color_fn`, or threshold `color_stops`."
            },
            build_custom_color(s, cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-circular",
            if is_zh {
                "环形进度条 (circular-progress-bar)"
            } else {
                "Circular progress bar"
            },
            if is_zh {
                "复用 4× RGSS CircularArc 着色器（clock = false），在静态下保持 0 FPS 空闲。"
            } else {
                "Reuses the 4× RGSS `CircularArc` shader (`clock = false`) for smooth rings with 0 FPS idle."
            },
            build_circular(cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-dashboard",
            if is_zh {
                "仪表盘形进度条 (dashboard-progress-bar)"
            } else {
                "Dashboard progress bar"
            },
            if is_zh {
                "底部留空 90°（rate = 0.75）的仪表盘进度条，配合按钮组交互调节数值。"
            } else {
                "Dashboard arc (`90°` bottom gap, `rate = 0.75`) with interactive value controls."
            },
            build_dashboard(s, cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-customized-content",
            if is_zh {
                "自定义内容 (customized-content)"
            } else {
                "Customized content"
            },
            if is_zh {
                "通过 content 插槽自定义进度条右侧、内部或环中心的内容。"
            } else {
                "Replace default percentage text or status icons via the `content` slot."
            },
            build_customized_content(cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-indeterminate",
            if is_zh {
                "动画进度条 (indeterminate-progress)"
            } else {
                "Indeterminate progress"
            },
            if is_zh {
                "通过 indeterminate(true) 与 duration 控制不确定进度的滑过周期，可切换静止态验证 0 FPS。"
            } else {
                "Indeterminate sweeping animation with configurable `duration`, toggleable to idle 0 FPS."
            },
            build_indeterminate(s, cx),
            cx,
        ))
        .child(demo_card(
            "progress-demo-striped",
            if is_zh {
                "条纹进度条 (striped-progress)"
            } else {
                "Striped progress"
            },
            if is_zh {
                "支持静态 45° 条纹（0 FPS）与 striped_flow 动态流动条纹，可动态增减进度并调整速度。"
            } else {
                "Static 45° diagonal stripes (0 FPS) and flowing `striped_flow` stripes with dynamic duration."
            },
            build_striped(s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Progress 属性"
            } else {
                "Progress Attributes"
            },
            PROGRESS_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "linear-progress-bar" => build_linear(cx),
        "internal-percentage" => build_internal_percentage(cx),
        "custom-color" => build_custom_color(s, cx),
        "circular-progress-bar" => build_circular(cx),
        "dashboard-progress-bar" => build_dashboard(s, cx),
        "customized-content" => build_customized_content(cx),
        "indeterminate-progress" => build_indeterminate(s, cx),
        "striped-progress" => build_striped(s, cx),
        _ => return None,
    })
}

fn build_linear(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(Progress::new(50.0).key("prog-lin-50").build(cx))
        .child(
            Progress::new(100.0)
                .key("prog-lin-full")
                .format(full_format)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-lin-success")
                .status(ProgressStatus::Success)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-lin-warning")
                .status(ProgressStatus::Warning)
                .build(cx),
        )
        .child(
            Progress::new(50.0)
                .key("prog-lin-exception")
                .status(ProgressStatus::Exception)
                .build(cx),
        )
}

fn build_internal_percentage(cx: &UiCtx) -> El {
    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(
            Progress::new(70.0)
                .key("prog-in-70")
                .text_inside(true)
                .stroke_width(26.0)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-in-100")
                .text_inside(true)
                .stroke_width(24.0)
                .status(ProgressStatus::Success)
                .build(cx),
        )
        .child(
            Progress::new(80.0)
                .key("prog-in-80")
                .text_inside(true)
                .stroke_width(22.0)
                .status(ProgressStatus::Warning)
                .build(cx),
        )
        .child(
            Progress::new(50.0)
                .key("prog-in-50")
                .text_inside(true)
                .stroke_width(20.0)
                .status(ProgressStatus::Exception)
                .build(cx),
        )
}

fn build_custom_color(_s: &GalleryState, cx: &UiCtx) -> El {
    let st = read_state(cx);
    let pct = st.custom_color_pct;
    let stops = official_color_stops();

    let store_dec = cx.store().clone();
    let scope_dec = cx.scope().to_owned();
    let store_inc = cx.store().clone();
    let scope_inc = cx.scope().to_owned();

    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(
            Progress::new(pct)
                .key("prog-cc-single")
                .color(hex(0x409EFF))
                .build(cx),
        )
        .child(
            Progress::new(pct)
                .key("prog-cc-fn")
                .color_fn(custom_color_method)
                .build(cx),
        )
        .child(
            Progress::new(pct)
                .key("prog-cc-stops-1")
                .color_stops(stops.clone())
                .build(cx),
        )
        .child(
            Progress::new(pct)
                .key("prog-cc-stops-2")
                .color_stops(stops)
                .build(cx),
        )
        .child(
            row().gap(10.0).center_y().child(
                ButtonGroup::new()
                    .key("prog-cc-btns")
                    .button(
                        Button::icon_only(&icons::MINUS)
                            .key("prog-cc-dec")
                            .tooltip("Decrease by 10%")
                            .on_press_any(move |_| {
                                update_state(&store_dec, &scope_dec, |d| {
                                    d.custom_color_pct = (d.custom_color_pct - 10.0).clamp(0.0, 100.0);
                                });
                            }),
                    )
                    .button(
                        Button::icon_only(&icons::PLUS)
                            .key("prog-cc-inc")
                            .tooltip("Increase by 10%")
                            .on_press_any(move |_| {
                                update_state(&store_inc, &scope_inc, |d| {
                                    d.custom_color_pct = (d.custom_color_pct + 10.0).clamp(0.0, 100.0);
                                });
                            }),
                    )
                    .build(cx),
            ),
        )
}

fn build_circular(cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(15.0)
        .center_y()
        .child(
            Progress::new(0.0)
                .key("prog-cir-0")
                .progress_type(ProgressType::Circle)
                .build(cx),
        )
        .child(
            Progress::new(25.0)
                .key("prog-cir-25")
                .progress_type(ProgressType::Circle)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-cir-100")
                .progress_type(ProgressType::Circle)
                .status(ProgressStatus::Success)
                .build(cx),
        )
        .child(
            Progress::new(70.0)
                .key("prog-cir-70")
                .progress_type(ProgressType::Circle)
                .status(ProgressStatus::Warning)
                .build(cx),
        )
        .child(
            Progress::new(50.0)
                .key("prog-cir-50")
                .progress_type(ProgressType::Circle)
                .status(ProgressStatus::Exception)
                .build(cx),
        )
}

fn build_dashboard(_s: &GalleryState, cx: &UiCtx) -> El {
    let st = read_state(cx);
    let stops = official_color_stops();

    let store_dec = cx.store().clone();
    let scope_dec = cx.scope().to_owned();
    let store_inc = cx.store().clone();
    let scope_inc = cx.scope().to_owned();
    let store_step = cx.store().clone();
    let scope_step = cx.scope().to_owned();

    col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(15.0)
                .center_y()
                .child(
                    Progress::new(st.dashboard_pct)
                        .key("prog-dash-1")
                        .progress_type(ProgressType::Dashboard)
                        .color_stops(stops.clone())
                        .build(cx),
                )
                .child(
                    Progress::new(st.dashboard_auto_pct)
                        .key("prog-dash-2")
                        .progress_type(ProgressType::Dashboard)
                        .color_stops(stops)
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .key("prog-dash-btns")
                        .button(
                            Button::icon_only(&icons::MINUS)
                                .key("prog-dash-dec")
                                .tooltip("Decrease first dashboard")
                                .on_press_any(move |_| {
                                    update_state(&store_dec, &scope_dec, |d| {
                                        d.dashboard_pct = (d.dashboard_pct - 10.0).clamp(0.0, 100.0);
                                    });
                                }),
                        )
                        .button(
                            Button::icon_only(&icons::PLUS)
                                .key("prog-dash-inc")
                                .tooltip("Increase first dashboard")
                                .on_press_any(move |_| {
                                    update_state(&store_inc, &scope_inc, |d| {
                                        d.dashboard_pct = (d.dashboard_pct + 10.0).clamp(0.0, 100.0);
                                    });
                                }),
                        )
                        .build(cx),
                )
                .child(
                    Button::new("Step #2 (+10%)")
                        .key("prog-dash-step")
                        .size(ComponentSize::Small)
                        .plain(true)
                        .on_press_any(move |_| {
                            update_state(&store_step, &scope_step, |d| {
                                d.dashboard_auto_pct = (d.dashboard_auto_pct % 100.0) + 10.0;
                            });
                        })
                        .build(cx),
                ),
        )
}

fn build_customized_content(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(
            Progress::new(50.0)
                .key("prog-cus-line")
                .content(
                    Button::new("Content")
                        .key("prog-cus-line-btn")
                        .text(true)
                        .size(ComponentSize::Small)
                        .build(cx),
                )
                .build(cx),
        )
        .child(
            Progress::new(50.0)
                .key("prog-cus-inside")
                .text_inside(true)
                .stroke_width(20.0)
                .status(ProgressStatus::Exception)
                .content(text("Content").font(theme.font_tabular(12.0)).color(rune::Color::WHITE))
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(18.0)
                .center_y()
                .child(
                    Progress::new(100.0)
                        .key("prog-cus-circle")
                        .progress_type(ProgressType::Circle)
                        .status(ProgressStatus::Success)
                        .content(
                            Button::icon_only(&icons::CHECK)
                                .key("prog-cus-circle-btn")
                                .button_type(ButtonType::Success)
                                .circle(true)
                                .build(cx),
                        )
                        .build(cx),
                )
                .child(
                    Progress::new(80.0)
                        .key("prog-cus-dash")
                        .progress_type(ProgressType::Dashboard)
                        .content(
                            col()
                                .items_center()
                                .gap(6.0)
                                .child(
                                    text("80%")
                                        .font(theme.font_tabular(28.0))
                                        .color(theme.text_color_regular),
                                )
                                .child(
                                    text("Progressing")
                                        .font(theme.font_extra_small())
                                        .color(theme.text_color_secondary),
                                ),
                        )
                        .build(cx),
                ),
        )
}

fn build_indeterminate(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = read_state(cx);
    let active = st.indeterminate_active;
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(if active {
                        if is_zh { "暂停动画 (0 FPS)" } else { "Pause (0 FPS)" }
                    } else if is_zh {
                        "启动动画"
                    } else {
                        "Start Animation"
                    })
                    .key("prog-ind-toggle")
                    .primary()
                    .size(ComponentSize::Small)
                    .plain(active)
                    .on_press_any(move |_| {
                        update_state(&store, &scope, |d| {
                            d.indeterminate_active = !d.indeterminate_active;
                        });
                    })
                    .build(cx),
                )
                .child(pill_badge(
                    if active {
                        "indeterminate: true"
                    } else {
                        "indeterminate: false (0 FPS)"
                    },
                    if active { theme.primary.light_9 } else { theme.success.light_9 },
                    if active { theme.primary.base } else { theme.success.base },
                    Some(if active { theme.primary.light_5 } else { theme.success.light_5 }),
                    cx,
                )),
        )
        .child(
            Progress::new(50.0)
                .key("prog-ind-50")
                .indeterminate(active)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-ind-full")
                .format(full_format)
                .indeterminate(active)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-ind-success")
                .status(ProgressStatus::Success)
                .indeterminate(active)
                .duration(5.0)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-ind-warning")
                .status(ProgressStatus::Warning)
                .indeterminate(active)
                .duration(1.0)
                .build(cx),
        )
        .child(
            Progress::new(50.0)
                .key("prog-ind-exception")
                .status(ProgressStatus::Exception)
                .indeterminate(active)
                .build(cx),
        )
}

fn build_striped(_s: &GalleryState, cx: &UiCtx) -> El {
    let st = read_state(cx);
    let pct = st.striped_pct;
    let dur = (pct / 10.0).floor().max(1.0);

    let store_dec = cx.store().clone();
    let scope_dec = cx.scope().to_owned();
    let store_inc = cx.store().clone();
    let scope_inc = cx.scope().to_owned();

    col()
        .w_full()
        .max_w(600.0)
        .gap(15.0)
        .child(
            Progress::new(50.0)
                .key("prog-str-static")
                .stroke_width(15.0)
                .striped(true)
                .build(cx),
        )
        .child(
            Progress::new(30.0)
                .key("prog-str-warning")
                .stroke_width(15.0)
                .status(ProgressStatus::Warning)
                .striped(true)
                .striped_flow(true)
                .build(cx),
        )
        .child(
            Progress::new(100.0)
                .key("prog-str-success")
                .stroke_width(15.0)
                .status(ProgressStatus::Success)
                .striped(true)
                .striped_flow(true)
                .duration(10.0)
                .build(cx),
        )
        .child(
            Progress::new(pct)
                .key("prog-str-exception")
                .stroke_width(15.0)
                .status(ProgressStatus::Exception)
                .striped(true)
                .striped_flow(true)
                .duration(dur)
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    ButtonGroup::new()
                        .key("prog-str-btns")
                        .button(
                            Button::icon_only(&icons::MINUS)
                                .key("prog-str-dec")
                                .tooltip("Decrease by 10%")
                                .on_press_any(move |_| {
                                    update_state(&store_dec, &scope_dec, |d| {
                                        d.striped_pct = (d.striped_pct - 10.0).clamp(0.0, 100.0);
                                    });
                                }),
                        )
                        .button(
                            Button::icon_only(&icons::PLUS)
                                .key("prog-str-inc")
                                .tooltip("Increase by 10%")
                                .on_press_any(move |_| {
                                    update_state(&store_inc, &scope_inc, |d| {
                                        d.striped_pct = (d.striped_pct + 10.0).clamp(0.0, 100.0);
                                    });
                                }),
                        )
                        .build(cx),
                )
                .child(
                    text(format!("duration: {dur:.0}s"))
                        .font(cx.theme().font_tabular(cx.theme().font_size_extra_small))
                        .color(cx.theme().text_color_secondary),
                ),
        )
}

const PROGRESS_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "percentage", desc: "Progress value clamped to 0..=100", ty: "f32", default: "0.0" },
    ApiRow { name: "progress_type", desc: "Bar geometry (Line / Circle / Dashboard)", ty: "ProgressType", default: "Line" },
    ApiRow { name: "status", desc: "Semantic color & icon state", ty: "ProgressStatus", default: "None" },
    ApiRow { name: "indeterminate", desc: "Sweep bar continuously across track (Line)", ty: "bool", default: "false" },
    ApiRow { name: "duration", desc: "Animation duration in seconds for indeterminate / striped_flow", ty: "f32", default: "3.0" },
    ApiRow { name: "stroke_width", desc: "Bar height or arc stroke thickness in logical px", ty: "f32", default: "6.0" },
    ApiRow { name: "stroke_linecap", desc: "Arc end cap shape (Round / Butt / Square)", ty: "CircularArcCap", default: "Round" },
    ApiRow { name: "text_inside", desc: "Render text inside the progress bar (Line only)", ty: "bool", default: "false" },
    ApiRow { name: "width", desc: "Canvas diameter for Circle and Dashboard", ty: "f32", default: "126.0" },
    ApiRow { name: "show_text", desc: "Show percentage readout or status icon", ty: "bool", default: "true" },
    ApiRow { name: "color", desc: "Single color overriding status", ty: "Color", default: "None" },
    ApiRow { name: "color_stops", desc: "Threshold color stops overriding status", ty: "Vec<ProgressColorStop>", default: "None" },
    ApiRow { name: "color_fn", desc: "Dynamic color callback overriding status", ty: "Fn(f32) -> Color", default: "None" },
    ApiRow { name: "striped", desc: "Render 45° diagonal stripes across the bar", ty: "bool", default: "false" },
    ApiRow { name: "striped_flow", desc: "Animate diagonal stripes smoothly on the GPU", ty: "bool", default: "false" },
    ApiRow { name: "format", desc: "Custom readout text formatter", ty: "Fn(f32) -> String", default: "{pct}%" },
    ApiRow { name: "content", desc: "Custom slot content replacing label/icon", ty: "El", default: "None" },
];
