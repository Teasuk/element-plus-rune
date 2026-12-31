//! Interactive Element Plus `2.14.10` `Steps` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/steps/{basic,with-status,centered,with-description,with-icon,vertical,simple}.vue`.
//! Every demo stores its own active step inside `cx.store()` so controls are genuinely interactive.

use element_plus_rune::basic::Button;
use element_plus_rune::icons;
use element_plus_rune::navigation::steps::{Step, StepStatus, Steps, StepsDirection};
use element_plus_rune::prelude::*;
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_BASIC_ACTIVE: &str = "steps-doc-basic-active";
const KEY_STATUS_ACTIVE: &str = "steps-doc-status-active";
const KEY_STATUS_FINISH_ERROR: &str = "steps-doc-status-finish-error";
const KEY_CENTERED_ACTIVE: &str = "steps-doc-centered-active";
const KEY_DESC_ACTIVE: &str = "steps-doc-desc-active";
const KEY_ICON_ACTIVE: &str = "steps-doc-icon-active";
const KEY_VERTICAL_ACTIVE: &str = "steps-doc-vertical-active";
const KEY_SIMPLE_ACTIVE: &str = "steps-doc-simple-active";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "引导用户按照流程完成任务的分步导航条，完整对齐 Element Plus 2.14.10 的水平/垂直方向、状态、居中、描述、图标与简洁风格。"
    } else {
        "Guide users through a task step by step, matching Element Plus 2.14.10 horizontal/vertical directions, statuses, centered layout, descriptions, custom icons, and simple style."
    };

    col()
        .key("ep-doc-steps")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "steps-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "简单的步骤条，点击 Next step 在 0–3 之间循环切换当前激活步骤。"
            } else {
                "Simple step bar with `finish_status(StepStatus::Success)` and an interactive `Next step` button."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-with-status",
            if is_zh { "含状态步骤条 (with-status)" } else { "Step bar that indicates status" },
            if is_zh {
                "显示每一步的状态；支持固定间距 `space(200.0)` 与 `finish_status` 切换。"
            } else {
                "Shows step statuses with fixed `space(200.0)`, plus interactive controls to test `Success` vs `Error` finish status."
            },
            build_with_status(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-centered",
            if is_zh { "居中的步骤条 (centered)" } else { "Center" },
            if is_zh {
                "设置 `align_center(true)` 可使标题和描述居中对齐。"
            } else {
                "Title and description are centered beneath each badge via `align_center(true)`."
            },
            build_centered(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-with-description",
            if is_zh { "有描述的步骤条 (with-description)" } else { "Step bar with description" },
            if is_zh {
                "为每个步骤添加辅助说明文字。"
            } else {
                "Attach supporting description text to each step."
            },
            build_with_description(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-with-icon",
            if is_zh { "带图标的步骤条 (with-icon)" } else { "Step bar with icon" },
            if is_zh {
                "使用官方同步 SVG 图标替代默认的圆形数字徽标。"
            } else {
                "Replace default concentric number badges with official Element Plus SVG icons."
            },
            build_with_icon(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-vertical",
            if is_zh { "垂直步骤条 (vertical)" } else { "Vertical step bar" },
            if is_zh {
                "设置 `direction(StepsDirection::Vertical)` 在固定高度容器内呈现垂直步骤流。"
            } else {
                "Vertical step layout inside a 300px tall container via `StepsDirection::Vertical`."
            },
            build_vertical(cx),
            cx,
        ))
        .child(demo_card(
            "steps-demo-simple",
            if is_zh { "简洁风格的步骤条 (simple)" } else { "Simple step bar" },
            if is_zh {
                "启用 `simple(true)` 呈现紧凑箭头风格；忽略 `direction`、`align_center` 与描述。"
            } else {
                "Compact bar with vector chevron separators using `simple(true)` (with and without custom icons)."
            },
            build_simple(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Steps 属性" } else { "Steps Attributes" },
            STEPS_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "Step 属性" } else { "Step Attributes" },
            STEP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "with-status" => build_with_status(cx),
        "centered" => build_centered(cx),
        "with-description" => build_with_description(cx),
        "with-icon" => build_with_icon(cx),
        "vertical" => build_vertical(cx),
        "simple" => build_simple(cx),
        _ => return None,
    })
}

fn step_cycle_controls(
    key_prefix: &str,
    store_key: &'static str,
    default_active: usize,
    active: usize,
    max_active: usize,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();

    let store_prev = store.clone();
    let scope_prev = scope.to_owned();
    let store_next = store.clone();
    let scope_next = scope.to_owned();

    row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Prev")
                .key(format!("{key_prefix}-prev"))
                .size(ComponentSize::Small)
                .disabled(active == 0)
                .on_press_any(move |tx| {
                    store_prev.update(&scope_prev, store_key, || default_active, |v| {
                        *v = v.saturating_sub(1);
                    });
                    tx.instant();
                })
                .build(cx),
        )
        .child(
            Button::new("Next")
                .key(format!("{key_prefix}-next"))
                .size(ComponentSize::Small)
                .on_press_any(move |tx| {
                    store_next.update(&scope_next, store_key, || default_active, |v| {
                        *v = if *v >= max_active { 0 } else { *v + 1 };
                    });
                    tx.instant();
                })
                .build(cx),
        )
        .child(
            text(format!("active: {active}"))
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.text_color_secondary),
        )
}

fn build_basic(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let active = store.get_or_insert_with(scope, KEY_BASIC_ACTIVE, || 0usize);

    let store_next = store.clone();
    let scope_next = scope.to_owned();

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(12.0)
        .child(
            Steps::new()
                .key("steps-basic")
                .active(active)
                .finish_status(StepStatus::Success)
                .step(Step::new("Step 1"))
                .step(Step::new("Step 2"))
                .step(Step::new("Step 3"))
                .build(cx),
        )
        .child(
            row().child(
                Button::new("Next step")
                    .key("steps-basic-next")
                    .on_press_any(move |tx| {
                        store_next.update(&scope_next, KEY_BASIC_ACTIVE, || 0usize, |v| {
                            *v = if *v >= 3 { 0 } else { *v + 1 };
                        });
                        tx.instant();
                    })
                    .build(cx),
            ),
        )
}

fn build_with_status(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let active = store.get_or_insert_with(scope, KEY_STATUS_ACTIVE, || 1usize);
    let finish_error = store.get_or_insert_with(scope, KEY_STATUS_FINISH_ERROR, || false);

    let finish_status = if finish_error {
        StepStatus::Error
    } else {
        StepStatus::Success
    };

    let store_tog = store.clone();
    let scope_tog = scope.to_owned();
    let controls = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(step_cycle_controls(
            "steps-status",
            KEY_STATUS_ACTIVE,
            1,
            active,
            3,
            cx,
        ))
        .child(
            Button::new(if finish_error {
                "finish_status: Error"
            } else {
                "finish_status: Success"
            })
            .key("steps-status-toggle-finish")
            .size(ComponentSize::Small)
            .plain(true)
            .button_type(if finish_error {
                element_plus_rune::basic::ButtonType::Danger
            } else {
                element_plus_rune::basic::ButtonType::Success
            })
            .on_press_any(move |tx| {
                store_tog.update(&scope_tog, KEY_STATUS_FINISH_ERROR, || false, |v| *v = !*v);
                tx.instant();
            })
            .build(cx),
        );

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(14.0)
        .child(
            Steps::new()
                .key("steps-status")
                .space(200.0)
                .active(active)
                .finish_status(finish_status)
                .step(Step::new("Done"))
                .step(Step::new("Processing"))
                .step(Step::new("Step 3"))
                .build(cx),
        )
        .child(controls)
}

fn build_centered(cx: &UiCtx) -> El {
    let active = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_CENTERED_ACTIVE, || 2usize);

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(14.0)
        .child(
            Steps::new()
                .key("steps-centered")
                .active(active)
                .align_center(true)
                .step(Step::new("Step 1").description("Some description"))
                .step(Step::new("Step 2").description("Some description"))
                .step(Step::new("Step 3").description("Some description"))
                .build(cx),
        )
        .child(step_cycle_controls(
            "steps-centered",
            KEY_CENTERED_ACTIVE,
            2,
            active,
            3,
            cx,
        ))
}

fn build_with_description(cx: &UiCtx) -> El {
    let active = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_DESC_ACTIVE, || 1usize);

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(14.0)
        .child(
            Steps::new()
                .key("steps-desc")
                .active(active)
                .step(Step::new("Step 1").description("Some description"))
                .step(Step::new("Step 2").description("Some description"))
                .step(Step::new("Step 3").description("Some description"))
                .build(cx),
        )
        .child(step_cycle_controls(
            "steps-desc",
            KEY_DESC_ACTIVE,
            1,
            active,
            3,
            cx,
        ))
}

fn build_with_icon(cx: &UiCtx) -> El {
    let active = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_ICON_ACTIVE, || 1usize);

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(14.0)
        .child(
            Steps::new()
                .key("steps-icon")
                .active(active)
                .step(Step::new("Step 1").icon(&icons::EDIT))
                .step(Step::new("Step 2").icon(&icons::UPLOAD))
                .step(Step::new("Step 3").icon(&icons::PICTURE))
                .build(cx),
        )
        .child(step_cycle_controls(
            "steps-icon",
            KEY_ICON_ACTIVE,
            1,
            active,
            3,
            cx,
        ))
}

fn build_vertical(cx: &UiCtx) -> El {
    let active = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_VERTICAL_ACTIVE, || 1usize);

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(14.0)
        .child(
            el().w_full().h(300.0).child(
                Steps::new()
                    .key("steps-vertical")
                    .direction(StepsDirection::Vertical)
                    .active(active)
                    .step(Step::new("Step 1"))
                    .step(Step::new("Step 2"))
                    .step(Step::new("Step 3"))
                    .build(cx),
            ),
        )
        .child(step_cycle_controls(
            "steps-vertical",
            KEY_VERTICAL_ACTIVE,
            1,
            active,
            3,
            cx,
        ))
}

fn build_simple(cx: &UiCtx) -> El {
    let active = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_SIMPLE_ACTIVE, || 1usize);

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(16.0)
        .child(
            Steps::new()
                .key("steps-simple-icons")
                .space(200.0)
                .active(active)
                .simple(true)
                .step(Step::new("Step 1").icon(&icons::EDIT))
                .step(Step::new("Step 2").icon(&icons::UPLOAD_FILLED))
                .step(Step::new("Step 3").icon(&icons::PICTURE))
                .build(cx),
        )
        .child(
            Steps::new()
                .key("steps-simple-plain")
                .active(active)
                .finish_status(StepStatus::Success)
                .simple(true)
                .step(Step::new("Step 1"))
                .step(Step::new("Step 2"))
                .step(Step::new("Step 3"))
                .build(cx),
        )
        .child(step_cycle_controls(
            "steps-simple",
            KEY_SIMPLE_ACTIVE,
            1,
            active,
            3,
            cx,
        ))
}

const STEPS_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "space", desc: "Fixed spacing per step in logical pixels (ignored in simple mode)", ty: "f32", default: "Auto" },
    ApiRow { name: "space_pct", desc: "Percentage spacing per step in 0..=100 (ignored in simple mode)", ty: "f32", default: "Auto" },
    ApiRow { name: "active", desc: "Zero-based current activation step index", ty: "usize", default: "0" },
    ApiRow { name: "direction", desc: "Display direction (Horizontal or Vertical)", ty: "StepsDirection", default: "Horizontal" },
    ApiRow { name: "align_center", desc: "Center badges, titles, and descriptions horizontally", ty: "bool", default: "false" },
    ApiRow { name: "simple", desc: "Apply compact simple theme with chevron separators", ty: "bool", default: "false" },
    ApiRow { name: "finish_status", desc: "Status assigned to completed steps (index < active)", ty: "StepStatus", default: "Finish" },
    ApiRow { name: "process_status", desc: "Status assigned to the active step (index == active)", ty: "StepStatus", default: "Process" },
    ApiRow { name: "surface", desc: "Enclosing surface fill for ConcentricRing inner disks", ty: "Color", default: "theme.bg_color" },
];

const STEP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "title", desc: "Step title text or custom Slot", ty: "Slot", default: "\"\"" },
    ApiRow { name: "description", desc: "Secondary step description (hidden in simple mode)", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "icon", desc: "Custom icon replacing the step badge numeral or status glyph", ty: "Option<IconSource>", default: "None" },
    ApiRow { name: "status", desc: "Explicit status override (otherwise computed from Steps::active)", ty: "Option<StepStatus>", default: "None" },
    ApiRow { name: "key", desc: "Explicit stable element key for this step", ty: "Option<String>", default: "None" },
];
