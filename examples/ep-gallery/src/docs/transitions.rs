//! Interactive Element Plus `2.14.10` `Transitions` documentation demos.
//!
//! Mirrors `.ref/element-plus/docs/examples/transitions/{collapse,fade,zoom}.vue`
//! and `.ref/element-plus/packages/theme-chalk/src/common/{transition,var}.scss`.
//!
//! State for each demo is isolated in `cx.store()` (`WidgetStore`) so toggling one
//! demo never affects another, with zero `thread_local!`. Every transition uses
//! fixed-topology layers with proportional eased curves so rapid toggles reverse
//! cleanly and settle to `0 FPS` idle.

use std::f32::consts::FRAC_PI_2;

use element_plus_rune::basic::Button;
use element_plus_rune::data::collapse::CollapseTransition;
use element_plus_rune::prelude::*;
use rune::{Anim, Curve, Easing, El, col, el, row, text};

const TRANSITIONS_SCOPE: &str = "ep-doc-transitions";
const KEY_COLLAPSE_SHOW: &str = "collapse-show";
const KEY_FADE_SHOW: &str = "fade-show";
const KEY_ZOOM_SHOW: &str = "zoom-show";

const BOX_WIDTH: f32 = 200.0;
const BOX_HEIGHT: f32 = 100.0;
const COLLAPSE_BOX_GAP: f32 = 10.0;
const COLLAPSE_STAGE_HEIGHT: f32 = 210.0;
const FLEX_BOX_GAP: f32 = 16.0;
const STAGE_MARGIN_TOP: f32 = 20.0;

/// Official `$transition-duration` (`0.3s`).
const TRANSITION_DURATION_DEFAULT: f32 = 0.30;
/// Official `$transition-duration.fast` (`0.2s`).
const TRANSITION_DURATION_FAST: f32 = 0.20;
/// Official `.el-fade-in` / `.el-zoom-in-center` timing function (`cubic-bezier(0.55, 0, 0.1, 1)`).
const FADE_IN_EASING: Easing = Easing::cubic(0.55, 0.0, 0.1, 1.0);
/// Official `$transition-function.fast-bezier` (`cubic-bezier(0.23, 1, 0.32, 1)`).
const MD_FADE_EASING: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);
/// Near-orthographic viewing distance so `rotate_x` / `rotate_y` match pure `scaleY` / `scaleX`.
const ORTHO_PERSPECTIVE_PT: f32 = 1.0e15;

#[derive(Clone, Copy)]
enum ZoomKind {
    Left,
    Center,
    Top,
    Bottom,
}

/// Renders an individual Element Plus `2.14.10` transitions demo by official example ID.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "collapse" => build_collapse(cx),
        "fade" => build_fade(cx),
        "zoom" => build_zoom(cx),
        _ => return None,
    })
}

fn build_collapse(cx: &UiCtx) -> El {
    let show = cx
        .store()
        .get_or_insert_with(TRANSITIONS_SCOPE, KEY_COLLAPSE_SHOW, || true);

    let boxes = col()
        .w_full()
        .gap(COLLAPSE_BOX_GAP)
        .child(transition_box(
            "transitions-collapse-box-1",
            "el-collapse-transition",
            cx,
        ))
        .child(transition_box(
            "transitions-collapse-box-2",
            "el-collapse-transition",
            cx,
        ));

    let body = CollapseTransition::new(show, boxes)
        .key("transitions-collapse-body")
        .build(cx);

    col()
        .key("transitions-demo-collapse")
        .w_full()
        .min_w(0.0)
        .items_start()
        .gap(STAGE_MARGIN_TOP)
        .child(toggle_button(
            "transitions-collapse-btn",
            KEY_COLLAPSE_SHOW,
            cx,
        ))
        .child(
            el().key("transitions-collapse-stage")
                .w_full()
                .h(COLLAPSE_STAGE_HEIGHT)
                .child(body),
        )
}

fn build_fade(cx: &UiCtx) -> El {
    let show = cx
        .store()
        .get_or_insert_with(TRANSITIONS_SCOPE, KEY_FADE_SHOW, || true);
    let motion = cx.theme().motion;

    let linear_anim = Curve::tween_proportional(TRANSITION_DURATION_FAST, Easing::LINEAR);
    let fade_anim = Curve::tween_proportional(TRANSITION_DURATION_DEFAULT, FADE_IN_EASING);

    let linear_box = apply_opacity_motion(
        transition_box("transitions-fade-linear-box", ".el-fade-in-linear", cx),
        show,
        linear_anim,
        motion,
    );
    let fade_box = apply_opacity_motion(
        transition_box("transitions-fade-in-box", ".el-fade-in", cx),
        show,
        fade_anim,
        motion,
    );

    col()
        .key("transitions-demo-fade")
        .w_full()
        .min_w(0.0)
        .items_start()
        .gap(STAGE_MARGIN_TOP)
        .child(toggle_button(
            "transitions-fade-btn",
            KEY_FADE_SHOW,
            cx,
        ))
        .child(
            row()
                .key("transitions-fade-stage")
                .w_full()
                .min_w(0.0)
                .min_h(BOX_HEIGHT)
                .flex_wrap()
                .gap(FLEX_BOX_GAP)
                .child(linear_box)
                .child(fade_box),
        )
}

fn build_zoom(cx: &UiCtx) -> El {
    let show = cx
        .store()
        .get_or_insert_with(TRANSITIONS_SCOPE, KEY_ZOOM_SHOW, || true);
    let motion = cx.theme().motion;

    let md_fade_anim = Curve::tween_proportional(TRANSITION_DURATION_DEFAULT, MD_FADE_EASING);
    let center_anim = Curve::tween_proportional(TRANSITION_DURATION_DEFAULT, FADE_IN_EASING);

    let zoom_left = apply_zoom_motion(
        transition_box("transitions-zoom-left-box", ".el-zoom-in-left", cx),
        show,
        ZoomKind::Left,
        md_fade_anim,
        motion,
    );
    let zoom_center = apply_zoom_motion(
        transition_box("transitions-zoom-center-box", ".el-zoom-in-center", cx),
        show,
        ZoomKind::Center,
        center_anim,
        motion,
    );
    let zoom_top = apply_zoom_motion(
        transition_box("transitions-zoom-top-box", ".el-zoom-in-top", cx),
        show,
        ZoomKind::Top,
        md_fade_anim,
        motion,
    );
    let zoom_bottom = apply_zoom_motion(
        transition_box("transitions-zoom-bottom-box", ".el-zoom-in-bottom", cx),
        show,
        ZoomKind::Bottom,
        md_fade_anim,
        motion,
    );

    col()
        .key("transitions-demo-zoom")
        .w_full()
        .min_w(0.0)
        .items_start()
        .gap(STAGE_MARGIN_TOP)
        .child(toggle_button(
            "transitions-zoom-btn",
            KEY_ZOOM_SHOW,
            cx,
        ))
        .child(
            row()
                .key("transitions-zoom-stage")
                .w_full()
                .min_w(0.0)
                .min_h(BOX_HEIGHT)
                .flex_wrap()
                .gap(FLEX_BOX_GAP)
                .child(zoom_left)
                .child(zoom_center)
                .child(zoom_top)
                .child(zoom_bottom),
        )
}

fn toggle_button(key: &str, store_key: &'static str, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    Button::new("Click Me")
        .key(key)
        .on_press_any(move |tx| {
            let _ = store.update(TRANSITIONS_SCOPE, store_key, || true, |v| *v = !*v);
            tx.animated();
        })
        .build(cx)
}

fn transition_box(key: &str, label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    el().key(key)
        .size(BOX_WIDTH, BOX_HEIGHT)
        .px(20.0)
        .radius(theme.border_radius_base)
        .fill(theme.primary.base)
        .center()
        .child(
            text(label)
                .font(theme.font_base())
                .color(theme.color_white),
        )
}

fn apply_opacity_motion(mut node: El, show: bool, anim: Anim, motion: bool) -> El {
    node = node.opacity(if show { 1.0 } else { 0.0 });
    if !show {
        node = node.inert().a11y_hidden();
    }
    if motion {
        node.animated_changes().opacity_motion(anim)
    } else {
        node.instant_changes().opacity_motion(Anim::INSTANT)
    }
}

fn apply_zoom_motion(mut node: El, show: bool, kind: ZoomKind, anim: Anim, motion: bool) -> El {
    let eff_anim = if motion { anim } else { Anim::INSTANT };
    node = node.opacity(if show { 1.0 } else { 0.0 });
    if !show {
        node = node.inert().a11y_hidden();
    }
    node = match kind {
        ZoomKind::Left => node
            .origin(0.0, 0.0)
            .scale(if show { 1.0 } else { 0.45 })
            .scale_motion(eff_anim),
        ZoomKind::Center => node
            .origin(0.5, 0.5)
            .perspective(ORTHO_PERSPECTIVE_PT)
            .rotate_y(if show { 0.0 } else { FRAC_PI_2 })
            .rotate_y_motion(eff_anim),
        ZoomKind::Top => node
            .origin(0.5, 0.0)
            .perspective(ORTHO_PERSPECTIVE_PT)
            .rotate_x(if show { 0.0 } else { FRAC_PI_2 })
            .rotate_x_motion(eff_anim),
        ZoomKind::Bottom => node
            .origin(0.5, 1.0)
            .perspective(ORTHO_PERSPECTIVE_PT)
            .rotate_x(if show { 0.0 } else { FRAC_PI_2 })
            .rotate_x_motion(eff_anim),
    };
    if motion {
        node.animated_changes().opacity_motion(eff_anim)
    } else {
        node.instant_changes().opacity_motion(Anim::INSTANT)
    }
}
