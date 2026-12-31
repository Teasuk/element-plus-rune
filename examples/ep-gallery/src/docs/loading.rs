//! Interactive Element Plus `2.14.10` `Loading` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/loading/{basic,customization,fullscreen}.vue`
//! using `element_plus_rune::feedback::loading::Loading`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::feedback::loading::Loading;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_KEY_DEMO_STATE: &str = "ep-doc-loading-demo-state";

#[derive(Clone, Debug, PartialEq, Eq)]
struct LoadingDemoState {
    basic_loading: bool,
    custom_loading: bool,
    fullscreen_directive: bool,
    fullscreen_service: bool,
}

impl Default for LoadingDemoState {
    fn default() -> Self {
        Self {
            basic_loading: true,
            custom_loading: true,
            fullscreen_directive: false,
            fullscreen_service: false,
        }
    }
}

fn read_state(cx: &UiCtx) -> LoadingDemoState {
    cx.store()
        .get::<LoadingDemoState>(cx.scope(), STORE_KEY_DEMO_STATE)
        .unwrap_or_default()
}

fn update_state(store: &WidgetStore, scope: &str, f: impl FnOnce(&mut LoadingDemoState)) {
    let mut st = store
        .get::<LoadingDemoState>(scope, STORE_KEY_DEMO_STATE)
        .unwrap_or_default();
    f(&mut st);
    store.set(scope, STORE_KEY_DEMO_STATE, st);
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "加载数据时显示动效，完整对齐 Element Plus 2.14.10 的区域加载、自定义文案/背景/图标与全屏加载，基于 4× RGSS CircularArc 着色器并保持固定拓扑与非加载态 0 FPS 静止。"
    } else {
        "Show animation while loading data, matching Element Plus 2.14.10 region loading, custom text/background/spinner, and fullscreen modal overlays using the 4× RGSS CircularArc shader with fixed topology and 0 FPS idle when inactive."
    };

    col()
        .key("ep-doc-loading")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "loading-demo-basic",
            if is_zh {
                "区域加载 (basic)"
            } else {
                "Loading inside a container"
            },
            if is_zh {
                "在容器内覆盖加载遮罩，切换 loading 时保持固定节点拓扑，关闭后严格回到 0 FPS 静止。"
            } else {
                "Displays an animation in a container while data is loading. Toggle loading on/off to verify fixed topology and 0 FPS idle."
            },
            build_basic(s, cx),
            cx,
        ))
        .child(demo_card(
            "loading-demo-customization",
            if is_zh {
                "自定义 (customization)"
            } else {
                "Customization"
            },
            if is_zh {
                "自定义加载文案、遮罩背景色与旋转图标（支持默认 CircularArc 或自定义 IconSource）。"
            } else {
                "Customize loading text, mask background color, and spinner icon (CircularArc or custom IconSource)."
            },
            build_customization(s, cx),
            cx,
        ))
        .child(demo_card(
            "loading-demo-fullscreen",
            if is_zh {
                "全屏加载 (fullscreen)"
            } else {
                "Full screen loading"
            },
            if is_zh {
                "通过 `cx.push_modal` 渲染全屏加载遮罩（默认 50px 旋转器），点击遮罩或按 Escape 关闭。"
            } else {
                "Emits a fullscreen modal mask via `cx.push_modal` (default 50px spinner). Click the overlay or press Escape to close."
            },
            build_fullscreen(s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Loading 属性"
            } else {
                "Loading Attributes"
            },
            LOADING_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(s, cx),
        "customization" => build_customization(s, cx),
        "fullscreen" => build_fullscreen(s, cx),
        _ => return None,
    })
}

fn build_basic(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = read_state(cx);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    let status_badge = pill_badge(
        if st.basic_loading {
            if is_zh { "状态：加载中" } else { "loading: true" }
        } else if is_zh {
            "状态：空闲 (0 FPS)"
        } else {
            "loading: false (0 FPS)"
        },
        if st.basic_loading {
            theme.primary.light_9
        } else {
            theme.success.light_9
        },
        if st.basic_loading {
            theme.primary.base
        } else {
            theme.success.base
        },
        Some(if st.basic_loading {
            theme.primary.light_5
        } else {
            theme.success.light_5
        }),
        cx,
    );

    let toolbar = row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Button::new(if st.basic_loading {
                if is_zh { "停止加载" } else { "Stop Loading" }
            } else if is_zh {
                "开始加载"
            } else {
                "Start Loading"
            })
            .key("loading-basic-toggle")
            .button_type(ButtonType::Primary)
            .size(ComponentSize::Small)
            .on_press_any(move |_| {
                update_state(&store, &scope, |d| d.basic_loading = !d.basic_loading);
            })
            .build(cx),
        )
        .child(status_badge);

    let table = sample_table("loading-basic-table", cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(toolbar)
        .child(
            Loading::new()
                .key("loading-basic-region")
                .loading(st.basic_loading)
                .child(table)
                .build(cx),
        )
}

fn build_customization(_s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = read_state(cx);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    let toggle = row().flex_wrap().gap(10.0).center_y().child(
        Button::new(if st.custom_loading {
            if is_zh { "隐藏加载" } else { "Hide Loading" }
        } else if is_zh {
            "显示加载"
        } else {
            "Show Loading"
        })
        .key("loading-custom-toggle")
        .button_type(ButtonType::Primary)
        .size(ComponentSize::Small)
        .plain(true)
        .on_press_any(move |_| {
            update_state(&store, &scope, |d| d.custom_loading = !d.custom_loading);
        })
        .build(cx),
    );

    let first = Loading::new()
        .key("loading-custom-bg")
        .loading(st.custom_loading)
        .text(Some(if is_zh {
            "拼命加载中...".into()
        } else {
            "Loading...".into()
        }))
        .background(rgba(122, 122, 122, 0.8))
        .spinner_color(rgba(255, 255, 255, 0.95))
        .spinner_icon(&icons::LOADING)
        .child(sample_table("loading-custom-table-1", cx))
        .build(cx);

    let second = Loading::new()
        .key("loading-custom-arc")
        .loading(st.custom_loading)
        .spinner_size(46.0)
        .stroke_width(3.0)
        .child(sample_table("loading-custom-table-2", cx))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(toggle)
        .child(first)
        .child(second)
}

fn build_fullscreen(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let st = read_state(cx);
    let store_dir = cx.store().clone();
    let scope_dir = cx.scope().to_owned();
    let store_dir_close = store_dir.clone();
    let scope_dir_close = scope_dir.clone();

    let store_svc = cx.store().clone();
    let scope_svc = cx.scope().to_owned();
    let store_svc_close = store_svc.clone();
    let scope_svc_close = scope_svc.clone();

    let directive_btn = Loading::new()
        .key("loading-fs-directive")
        .loading(st.fullscreen_directive)
        .fullscreen(true)
        .lock(true)
        .text(Some(if is_zh {
            "加载中（点击遮罩关闭）".into()
        } else {
            "Loading (click overlay to close)".into()
        }))
        .dismiss_on_press(true)
        .on_close_handler(TxHandler::from_erased(move |_, _| {
            update_state(&store_dir_close, &scope_dir_close, |d| {
                d.fullscreen_directive = false;
            });
        }))
        .child(
            Button::new(if is_zh {
                "指令方式"
            } else {
                "As a directive"
            })
            .key("loading-fs-directive-btn")
            .button_type(ButtonType::Primary)
            .on_press_any(move |_| {
                update_state(&store_dir, &scope_dir, |d| {
                    d.fullscreen_directive = true;
                });
            })
            .build(cx),
        )
        .build(cx);

    let service_btn = Loading::new()
        .key("loading-fs-service")
        .loading(st.fullscreen_service)
        .fullscreen(true)
        .lock(true)
        .background(rgba(0, 0, 0, 0.7))
        .spinner_color(rgba(255, 255, 255, 0.95))
        .text(Some(if is_zh {
            "加载中（点击遮罩关闭）".into()
        } else {
            "Loading (click overlay to close)".into()
        }))
        .dismiss_on_press(true)
        .on_close_handler(TxHandler::from_erased(move |_, _| {
            update_state(&store_svc_close, &scope_svc_close, |d| {
                d.fullscreen_service = false;
            });
        }))
        .child(
            Button::new(if is_zh {
                "服务方式"
            } else {
                "As a service"
            })
            .key("loading-fs-service-btn")
            .button_type(ButtonType::Primary)
            .plain(true)
            .on_press_any(move |_| {
                update_state(&store_svc, &scope_svc, |d| {
                    d.fullscreen_service = true;
                });
            })
            .build(cx),
        )
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(directive_btn)
                .child(service_btn),
        )
        .child(
            text(if is_zh {
                "提示：在桌面端演示中点击遮罩任意位置或按 Escape 即可关闭全屏加载。"
            } else {
                "Tip: In the gallery demo, click anywhere on the overlay or press Escape to dismiss."
            })
            .w_full()
            .min_w(0.0)
            .font(theme.font_extra_small())
            .color(theme.text_color_secondary)
            .wrap(),
        )
}

fn sample_table(key: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    let rows = [
        (
            "2016-05-02",
            "John Smith",
            "No.1518, Jinshajiang Road, Putuo District",
        ),
        (
            "2016-05-04",
            "John Smith",
            "No.1518, Jinshajiang Road, Putuo District",
        ),
        (
            "2016-05-01",
            "John Smith",
            "No.1518, Jinshajiang Road, Putuo District",
        ),
    ];

    let header = row()
        .w_full()
        .min_w(420.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(120.0).shrink_by(0.0).child(
                text("Date")
                    .font(theme.font_strong())
                    .color(theme.text_color_secondary),
            ),
        )
        .child(
            el().w(120.0).shrink_by(0.0).child(
                text("Name")
                    .font(theme.font_strong())
                    .color(theme.text_color_secondary),
            ),
        )
        .child(
            el().grow(1.0).min_w(140.0).child(
                text("Address")
                    .font(theme.font_strong())
                    .color(theme.text_color_secondary),
            ),
        );

    let body_rows = rows.iter().enumerate().map(|(i, &(date, name, addr))| {
        row()
            .key(format!("{key}-row-{i}"))
            .w_full()
            .min_w(420.0)
            .py(10.0)
            .px(12.0)
            .gap(12.0)
            .fill(theme.bg_color)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(120.0).shrink_by(0.0).child(
                    text(date)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(120.0).shrink_by(0.0).child(
                    text(name)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(140.0).child(
                    text(addr)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
    });

    col()
        .key(key.to_owned())
        .w_full()
        .min_w(0.0)
        .clip_x()
        .radius(theme.border_radius_base)
        .border(1.0, theme.border_color_lighter)
        .child(header)
        .children(body_rows)
}

const LOADING_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "loading",
        desc: "Whether the loading overlay is visible and blocks pointer hits",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "text",
        desc: "Optional loading caption displayed beneath the spinner",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "background",
        desc: "Custom backdrop mask color (`theme.mask_color` when omitted)",
        ty: "Color",
        default: "mask_color",
    },
    ApiRow {
        name: "fullscreen",
        desc: "Emit the loading overlay as a full-viewport modal via `cx.push_modal`",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "lock",
        desc: "Fullscreen scroll-lock flag mirroring `v-loading.lock`",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "spinner_size",
        desc: "Spinner diameter in logical px (42.0 region / 50.0 fullscreen)",
        ty: "f32",
        default: "42.0 / 50.0",
    },
    ApiRow {
        name: "stroke_width",
        desc: "CircularArc stroke width in logical px",
        ty: "f32",
        default: "2.0",
    },
    ApiRow {
        name: "spinner_color",
        desc: "Override tint color for spinner and caption text",
        ty: "Color",
        default: "primary.base",
    },
    ApiRow {
        name: "spinner_icon",
        desc: "Custom IconSource replacing the default 4x RGSS CircularArc",
        ty: "impl Into<IconSource>",
        default: "CircularArc",
    },
    ApiRow {
        name: "dismiss_on_press",
        desc: "Invoke `on_close` when clicking the fullscreen mask",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "on_close_handler",
        desc: "State-erased close handler for Escape (and optional mask press)",
        ty: "TxHandler",
        default: "None",
    },
    ApiRow {
        name: "child",
        desc: "Content wrapped inside the fixed-topology region container",
        ty: "El",
        default: "empty",
    },
];
