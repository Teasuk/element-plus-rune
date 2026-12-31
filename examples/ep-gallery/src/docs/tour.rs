//! Interactive Element Plus `2.14.10` `Tour` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/tour/{basic,non-modal,placement,mask,indicator,target}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::data::tour::{Tour, TourMask, TourStep, TourType};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_BASIC_OPEN: &str = "tour-doc-basic-open";
const KEY_NON_MODAL_OPEN: &str = "tour-doc-non-modal-open";
const KEY_NON_MODAL_CLICKS: &str = "tour-doc-non-modal-clicks";
const KEY_PLACEMENT_OPEN: &str = "tour-doc-placement-open";
const KEY_MASK_OPEN: &str = "tour-doc-mask-open";
const KEY_INDICATOR_OPEN: &str = "tour-doc-indicator-open";
const KEY_TARGET_OPEN: &str = "tour-doc-target-open";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于分步引导用户了解产品功能，完整对齐 Element Plus 2.14.10 的遮罩镂空、非模态穿透、多方位锚定、自定义指示器与目标元素绑定。"
    } else {
        "A popup component for guiding users through a product step by step, matching Element Plus 2.14.10 spotlight mask, non-modal dismiss, placements, custom indicators, and target binding."
    };

    col()
        .key("ep-doc-tour")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "tour-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "最简单的漫游式引导用法，支持图文自定义内容、步骤指示点与键盘左右方向键切换。"
            } else {
                "The simplest usage guiding across Upload, Save, and Other Actions with rich body slots and Left/Right keyboard navigation."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tour-demo-non-modal",
            if is_zh { "非模态 (non-modal)" } else { "Non-modal" },
            if is_zh {
                "设置 `mask(false)` 与 `TourType::Primary` 启用非模态主色引导，点击卡片外即可关闭并穿透触发背景按钮。"
            } else {
                "Set `mask(false)` with `TourType::Primary` for non-modal guidance where background controls remain clickable and outside presses dismiss."
            },
            build_non_modal(cx),
            cx,
        ))
        .child(demo_card(
            "tour-demo-placement",
            if is_zh { "位置 (placement)" } else { "Placement" },
            if is_zh {
                "无目标时自动居中且隐藏箭头；绑定目标后支持 `Placement::Right` 与 `Placement::Top` 等 12 个方位。"
            } else {
                "Steps without `target_key` center in the viewport with arrows hidden; targeted steps support all 12 Element Plus placements."
            },
            build_placement(cx),
            cx,
        ))
        .child(demo_card(
            "tour-demo-mask",
            if is_zh { "自定义遮罩样式 (mask)" } else { "Custom mask style" },
            if is_zh {
                "在 Tour 级别或单个 TourStep 上自定义遮罩颜色、镂空边框/光晕，或对单步关闭遮罩。"
            } else {
                "Customize mask color and cutout accents globally on `Tour`, override per `TourStep`, or disable masking on a single step."
            },
            build_mask(cx),
            cx,
        ))
        .child(demo_card(
            "tour-demo-indicator",
            if is_zh { "自定义指示器 (indicator)" } else { "Custom indicator" },
            if is_zh {
                "通过 `indicators(|cx, current, total| ...)` 自定义底部进度指示器。"
            } else {
                "Replace default dot indicators with a custom counter via `indicators(|cx, current, total| ...)`."
            },
            build_indicator(cx),
            cx,
        ))
        .child(demo_card(
            "tour-demo-target",
            if is_zh { "自定义目标 (target)" } else { "Custom target" },
            if is_zh {
                "通过显式 `target_key` 绑定页面上的任意组件，并在关闭后自动将焦点归还触发按钮。"
            } else {
                "Bind each step to any Rune element via explicit `target_key` strings with automatic focus return on close."
            },
            build_target(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Tour / TourStep 属性"
            } else {
                "Tour / TourStep Attributes"
            },
            TOUR_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "non-modal" => build_non_modal(cx),
        "placement" => build_placement(cx),
        "mask" => build_mask(cx),
        "indicator" => build_indicator(cx),
        "target" => build_target(cx),
        _ => return None,
    })
}

fn flag_get(cx: &UiCtx, key: &str) -> bool {
    cx.store().get_or_insert_with(cx.scope(), key, || false)
}

fn flag_set(cx: &UiCtx, key: &'static str, value: bool) -> TxHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    TxHandler::any(move |_| {
        store.set(&scope, key, value);
    })
}

fn close_on_false(cx: &UiCtx, key: &'static str) -> impl Fn(bool, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |next_open, _| {
        if !next_open {
            store.set(&scope, key, false);
        }
    }
}

fn thin_divider(cx: &UiCtx) -> El {
    el().w_full()
        .h(1.0)
        .fill(cx.theme().border_color_lighter)
}

fn target_buttons_row(prefix: &str, cx: &UiCtx) -> El {
    row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Upload")
                .key(format!("{prefix}-btn1"))
                .build(cx),
        )
        .child(
            Button::new("Save")
                .key(format!("{prefix}-btn2"))
                .primary()
                .build(cx),
        )
        .child(
            Button::icon_only(&icons::MORE_FILLED)
                .key(format!("{prefix}-btn3"))
                .tooltip("Other Actions")
                .build(cx),
        )
}

fn build_basic(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_BASIC_OPEN);

    col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("Begin Tour")
                    .key("tour-basic-trigger")
                    .primary()
                    .on_press_handler(flag_set(cx, KEY_BASIC_OPEN, true))
                    .build(cx),
            ),
        )
        .child(thin_divider(cx))
        .child(target_buttons_row("tour-basic", cx))
        .child(
            Tour::new("tour-basic")
                .open(open)
                .focus_return("tour-basic-trigger")
                .step(
                    TourStep::new()
                        .target_key("tour-basic-btn1")
                        .title("Upload File")
                        .description(Slot::render(|icx| {
                            let theme = icx.theme();
                            col()
                                .w_full()
                                .gap(10.0)
                                .child(
                                    row()
                                        .w(240.0)
                                        .max_w_frac(1.0)
                                        .h(72.0)
                                        .radius(theme.border_radius_base)
                                        .fill(theme.primary.light_9)
                                        .border(1.0, theme.primary.light_7)
                                        .center()
                                        .gap(10.0)
                                        .child(
                                            ElIcon::new(&icons::UPLOAD)
                                                .size(28.0)
                                                .color(theme.primary.base)
                                                .build(icx),
                                        )
                                        .child(
                                            text("Element Plus Rune")
                                                .font(theme.font_strong())
                                                .color(theme.primary.base),
                                        ),
                                )
                                .child(
                                    text("Put your files here.")
                                        .font(theme.font_base())
                                        .color(theme.text_color_primary)
                                        .wrap(),
                                )
                        })),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-basic-btn2")
                        .title("Save")
                        .description("Save your changes"),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-basic-btn3")
                        .title("Other Actions")
                        .description("Click to see other"),
                )
                .on_open_change_any(close_on_false(cx, KEY_BASIC_OPEN))
                .build(cx),
        )
}

fn build_non_modal(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_NON_MODAL_OPEN);
    let bg_clicks = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_NON_MODAL_CLICKS, || 0usize);
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let theme = cx.theme();

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new("Begin Tour")
                        .key("tour-nm-trigger")
                        .primary()
                        .on_press_handler(flag_set(cx, KEY_NON_MODAL_OPEN, true))
                        .build(cx),
                )
                .child(
                    Button::new("Background Action")
                        .key("tour-nm-bg")
                        .plain(true)
                        .on_press_any(move |_| {
                            let _ = store.update(&scope, KEY_NON_MODAL_CLICKS, || 0usize, |c| *c += 1);
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("Bg clicks: {bg_clicks}"),
                    theme.primary.light_9,
                    theme.primary.base,
                    Some(theme.primary.light_5),
                    cx,
                )),
        )
        .child(thin_divider(cx))
        .child(target_buttons_row("tour-nm", cx))
        .child(
            Tour::new("tour-nm")
                .open(open)
                .tour_type(TourType::Primary)
                .mask(false)
                .focus_return("tour-nm-trigger")
                .step(
                    TourStep::new()
                        .target_key("tour-nm-btn1")
                        .title("Upload File")
                        .description("Put your files here."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-nm-btn2")
                        .title("Save")
                        .description("Save your changes"),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-nm-btn3")
                        .title("Other Actions")
                        .description("Click to see other"),
                )
                .on_open_change_any(close_on_false(cx, KEY_NON_MODAL_OPEN))
                .build(cx),
        )
}

fn build_placement(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_PLACEMENT_OPEN);

    col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("Begin Tour")
                    .key("tour-place-trigger")
                    .primary()
                    .on_press_handler(flag_set(cx, KEY_PLACEMENT_OPEN, true))
                    .build(cx),
            ),
        )
        .child(
            Tour::new("tour-place")
                .open(open)
                .focus_return("tour-place-trigger")
                .step(
                    TourStep::new()
                        .title("Center")
                        .description("Displayed in the center of screen."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-place-trigger")
                        .placement(Placement::Right)
                        .title("Right")
                        .description("On the right of target."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-place-trigger")
                        .placement(Placement::Top)
                        .title("Top")
                        .description("On the top of target."),
                )
                .on_open_change_any(close_on_false(cx, KEY_PLACEMENT_OPEN))
                .build(cx),
        )
}

fn build_mask(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_MASK_OPEN);

    col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("Begin Tour")
                    .key("tour-mask-trigger")
                    .primary()
                    .on_press_handler(flag_set(cx, KEY_MASK_OPEN, true))
                    .build(cx),
            ),
        )
        .child(thin_divider(cx))
        .child(target_buttons_row("tour-mask", cx))
        .child(
            Tour::new("tour-mask")
                .open(open)
                .mask(TourMask::styled(
                    rgba(80, 255, 255, 0.4),
                    Some(rgba(51, 51, 51, 0.65)),
                    Some(rgba(51, 51, 51, 0.45)),
                ))
                .focus_return("tour-mask-trigger")
                .step(
                    TourStep::new()
                        .target_key("tour-mask-btn1")
                        .title("Upload File")
                        .description("Put your files here."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-mask-btn2")
                        .title("Save")
                        .description("Save your changes")
                        .mask(TourMask::styled(
                            rgba(40, 0, 255, 0.4),
                            Some(rgba(255, 255, 255, 0.8)),
                            Some(rgba(255, 255, 255, 0.5)),
                        )),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-mask-btn3")
                        .title("Other Actions")
                        .description("Click to see other")
                        .mask(false),
                )
                .on_open_change_any(close_on_false(cx, KEY_MASK_OPEN))
                .build(cx),
        )
}

fn build_indicator(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_INDICATOR_OPEN);

    col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("Begin Tour")
                    .key("tour-ind-trigger")
                    .primary()
                    .on_press_handler(flag_set(cx, KEY_INDICATOR_OPEN, true))
                    .build(cx),
            ),
        )
        .child(thin_divider(cx))
        .child(target_buttons_row("tour-ind", cx))
        .child(
            Tour::new("tour-ind")
                .open(open)
                .focus_return("tour-ind-trigger")
                .indicators(|icx, current, total| {
                    let theme = icx.theme();
                    text(format!("{} / {}", current + 1, total))
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.text_color_secondary)
                })
                .step(
                    TourStep::new()
                        .target_key("tour-ind-btn1")
                        .title("Upload File")
                        .description("Put your files here."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-ind-btn2")
                        .title("Save")
                        .description("Save your changes"),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-ind-btn3")
                        .title("Other Actions")
                        .description("Click to see other"),
                )
                .on_open_change_any(close_on_false(cx, KEY_INDICATOR_OPEN))
                .build(cx),
        )
}

fn build_target(cx: &UiCtx) -> El {
    let open = flag_get(cx, KEY_TARGET_OPEN);

    col()
        .w_full()
        .gap(12.0)
        .child(
            row().child(
                Button::new("Begin Tour")
                    .key("tour-tgt-trigger")
                    .primary()
                    .on_press_handler(flag_set(cx, KEY_TARGET_OPEN, true))
                    .build(cx),
            ),
        )
        .child(thin_divider(cx))
        .child(target_buttons_row("tour-tgt", cx))
        .child(
            Tour::new("tour-tgt")
                .open(open)
                .focus_return("tour-tgt-trigger")
                .step(
                    TourStep::new()
                        .target_key("tour-tgt-btn1")
                        .title("Upload File")
                        .description("Put your files here."),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-tgt-btn2")
                        .title("Save")
                        .description("Save your changes"),
                )
                .step(
                    TourStep::new()
                        .target_key("tour-tgt-btn3")
                        .title("Other Actions")
                        .description("Click to see other"),
                )
                .on_open_change_any(close_on_false(cx, KEY_TARGET_OPEN))
                .build(cx),
        )
}

const TOUR_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "open", desc: "Controlled visibility (falls back to WidgetStore when omitted)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "current", desc: "Controlled zero-based step index (falls back to WidgetStore)", ty: "Option<usize>", default: "None" },
    ApiRow { name: "tour_type", desc: "Guide card style variant (Default or Primary)", ty: "TourType", default: "Default" },
    ApiRow { name: "placement", desc: "Default card placement relative to target element", ty: "Placement", default: "Bottom" },
    ApiRow { name: "width", desc: "Guide card width in logical pixels", ty: "f32", default: "520.0" },
    ApiRow { name: "mask", desc: "Spotlight mask toggle or custom color/border/shadow", ty: "TourMask", default: "Enabled" },
    ApiRow { name: "gap", desc: "Transparent offset [x, y] and corner radius around target", ty: "TourGap", default: "[6, 6], r=2" },
    ApiRow { name: "offset", desc: "Distance between guide card and target edge", ty: "f32", default: "10.0" },
    ApiRow { name: "show_arrow", desc: "Show pointer arrow when step has a target_key", ty: "bool", default: "true" },
    ApiRow { name: "show_close", desc: "Show top-right close icon button", ty: "bool", default: "true" },
    ApiRow { name: "close_icon", desc: "Custom close button icon glyph", ty: "IconSource", default: "CLOSE" },
    ApiRow { name: "close_on_press_escape", desc: "Dismiss Tour when pressing Escape", ty: "bool", default: "true" },
    ApiRow { name: "close_on_mask_click", desc: "Dismiss Tour when clicking the dimmed mask", ty: "bool", default: "false" },
    ApiRow { name: "target_area_clickable", desc: "Keep highlighted target clickable through mask", ty: "bool", default: "true" },
    ApiRow { name: "focus_return", desc: "Element key receiving focus after Tour closes", ty: "Option<String>", default: "None" },
    ApiRow { name: "indicators", desc: "Custom footer indicator slot (cx, current, total)", ty: "TourIndicatorsFn", default: "None" },
    ApiRow { name: "step.target_key", desc: "Target element key (empty/None centers the card)", ty: "Option<String>", default: "None" },
    ApiRow { name: "step.title / description", desc: "Header title and body content slots", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "step.prev_button / next_button", desc: "Button label, type, plain, disabled, and click overrides", ty: "TourButtonProps", default: "None" },
    ApiRow { name: "on_open_change / on_current_change / on_change / on_close / on_finish", desc: "Lifecycle callbacks for open, step, close, and finish", ty: "Callback", default: "—" },
];
