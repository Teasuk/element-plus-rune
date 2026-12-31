//! Element Plus elevated popper card primitive (`PopperFrame`, aliased as `PopupFrame`).

use rune::{Anim, Color, El, Side, Transition, TxHandler, col, el};

use crate::context::UiCtx;
use crate::primitives::motion::MotionPrimitives;
use crate::primitives::popup_arrow::PopupArrow;
use crate::primitives::popup_surface::PopupSurface;
use crate::theme_ext::ElThemeExt;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::Placement;

pub use super::popup_trigger::{
    OpenChangeFn, PopupTriggerController, PopupTriggerMode, PopupTriggerState,
};

/// Canonical alias kept for ergonomic parity with `PopupFrame` call sites.
pub type PopupFrame = PopperFrame;

/// Width sizing policy for [`PopperFrame`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PopupWidthMode {
    /// Hug popup content width.
    #[default]
    FitContent,
    /// At least as wide as the measured trigger width (`min_w`).
    MinTrigger,
    /// Exactly the measured trigger width (`w`).
    MatchTrigger,
    /// Fixed explicit width in logical points (`w`).
    Fixed(f32),
}

enum PopupMotionMode {
    Default,
    Enabled,
    Disabled,
    PickerSlide(Option<rune::Tween<f32>>),
}

/// Applies shared Element Plus elevated popper chrome (`bg_color_overlay` — `#FFFFFF` light /
/// `#1D1E1F` dark, `1px border_color_light`, `box_shadow_light`, or custom [`PopupSurface`] arrow
/// canvas).
///
/// Passing `border = Some((0.0, _))` explicitly opts out of the default `1px` popper border.
pub(crate) fn apply_elevated_chrome(
    mut card: El,
    bg: Color,
    border: Option<(f32, Color)>,
    surface: Option<PopupSurface>,
    theme: &ElTheme,
) -> El {
    if let Some(surf) = surface {
        let had_children = !card.children.is_empty();
        card = card.hit().child(surf.build_canvas());
        if had_children {
            // Paint the opaque PopupSurface canvas behind any pre-populated card children.
            card.children.rotate_right(1);
        }
        card
    } else {
        let eff_border = match border {
            Some((bw, bc)) if bw > 0.0 => Some((bw, bc)),
            Some(_) => None,
            None => Some((1.0, theme.border_color_light)),
        };
        card = card.fill(bg);
        if let Some((bw, bc)) = eff_border {
            card = card.border(bw, bc);
        }
        theme.apply_shadow(card, &theme.box_shadow_light)
    }
}

/// Element Plus elevated popper card primitive (`bg_color_overlay`, `border_radius_base` `4px`,
/// `box_shadow_light`, `1px border_color_light`, anchored placement, directional transition,
/// optional S-curve pointer arrow, and `WidgetStore`-backed trigger-width synchronization).
pub struct PopperFrame {
    popup_key: String,
    anchor_key: String,
    placement: Placement,
    gap: f32,
    width_mode: PopupWidthMode,
    fallback_width: f32,
    min_width: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    padding: f32,
    child_gap: f32,
    radius: Option<f32>,
    bg: Option<Color>,
    border: Option<(f32, Color)>,
    role: &'static str,
    label: Option<String>,
    arrow: bool,
    focus_return: Option<String>,
    preserve_focus_on_press: bool,
    instant_hover: Option<bool>,
    swallow_press: bool,
    motion_mode: PopupMotionMode,
    anchored: bool,
    on_close: Option<TxHandler>,
    children: Vec<El>,
}

impl PopperFrame {
    /// Creates an Element Plus elevated popper card anchored to `anchor_key`.
    pub fn new(popup_key: impl Into<String>, anchor_key: impl Into<String>) -> Self {
        let anchor = anchor_key.into();
        Self {
            popup_key: popup_key.into(),
            anchor_key: anchor.clone(),
            placement: Placement::BottomStart,
            gap: 4.0,
            width_mode: PopupWidthMode::FitContent,
            fallback_width: 200.0,
            min_width: None,
            max_width: None,
            max_height: None,
            padding: 4.0,
            child_gap: 2.0,
            radius: None,
            bg: None,
            border: None,
            role: "dialog",
            label: None,
            arrow: false,
            focus_return: Some(anchor),
            preserve_focus_on_press: false,
            instant_hover: None,
            swallow_press: false,
            motion_mode: PopupMotionMode::Default,
            anchored: true,
            on_close: None,
            children: Vec::new(),
        }
    }

    /// Sets the popup's 12-way Element Plus [`Placement`] (default `BottomStart`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
    /// Sets gap distance in logical points from the anchor edge (default `4.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }
    /// Configures how popup width relates to the measured trigger width in [`crate::WidgetStore`].
    pub fn width_mode(mut self, mode: PopupWidthMode) -> Self {
        self.width_mode = mode;
        self
    }
    /// Fallback width in points when no trigger width has been measured yet (default `200.0`).
    pub fn fallback_width(mut self, width: f32) -> Self {
        self.fallback_width = width.max(0.0);
        self
    }
    /// Explicit minimum width constraint in points.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width.max(0.0));
        self
    }
    /// Explicit maximum width constraint in points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.0));
        self
    }
    /// Explicit maximum height constraint in points.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }
    /// Inner padding around popup content (default `4.0`).
    pub fn padding(mut self, pad: f32) -> Self {
        self.padding = pad.max(0.0);
        self
    }
    /// Vertical spacing between child elements inside the popup card (default `2.0`).
    pub fn child_gap(mut self, gap: f32) -> Self {
        self.child_gap = gap.max(0.0);
        self
    }
    /// Overrides corner radius (defaults to `theme.border_radius_base`, `4px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }
    /// Overrides background fill (defaults to `theme.bg_color_overlay`, `#1D1E1F` in dark mode).
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }
    /// Overrides popup border (`width`, `color`). Defaults to `1px border_color_light`; pass
    /// `(0.0, Color::TRANSPARENT)` for a borderless popper.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width.max(0.0), color));
        self
    }
    /// Sets ARIA role on the popup card (default `"dialog"`, e.g. `"listbox"` or `"menu"`).
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }
    /// Sets accessible label on the popup card.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Renders an aligned tangent-continuous S-curve pointer arrow pointing toward the trigger.
    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }
    /// Overrides which element key receives focus back when the popup unmounts.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = Some(key.into());
        self
    }
    /// Disables automatic `focus_return`.
    pub fn no_focus_return(mut self) -> Self {
        self.focus_return = None;
        self
    }
    /// Preserves focus on the current field when pressing inside this popup (comboboxes/pickers).
    pub fn preserve_focus_on_press(mut self, preserve: bool) -> Self {
        self.preserve_focus_on_press = preserve;
        self
    }
    /// Overrides instant hover propagation inside the popup (defaults to `true` for `"menu"`,
    /// `"listbox"`, and `"tree"` roles to eliminate fast-movement hover ghosting).
    pub fn instant_hover(mut self, enabled: bool) -> Self {
        self.instant_hover = Some(enabled);
        self
    }
    /// Swallows presses landing on popup padding or disabled rows so they never fall through.
    pub fn swallow_press(mut self, swallow: bool) -> Self {
        self.swallow_press = swallow;
        self
    }
    /// Overrides whether directional popup transition is applied (defaults to `theme.motion`).
    pub fn motion(mut self, enabled: bool) -> Self {
        self.motion_mode = if enabled {
            PopupMotionMode::Enabled
        } else {
            PopupMotionMode::Disabled
        };
        self
    }
    /// Uses Element Plus's vertical zoom-in-top / zoom-in-bottom unfold + reveal exit transition.
    pub fn picker_slide_motion(mut self, enter_tween: Option<rune::Tween<f32>>) -> Self {
        self.motion_mode = PopupMotionMode::PickerSlide(enter_tween);
        self
    }
    /// Controls whether [`Self::build`] attaches `.anchored_fit(...)` directly (set `false` when
    /// wrapping the card inside [`PopupTriggerController::wrap_popup_hover_bridge`]).
    pub fn anchored(mut self, anchored: bool) -> Self {
        self.anchored = anchored;
        self
    }
    /// Attaches an Escape-key dismissal handler onto the popup card.
    pub fn on_close(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }
    /// Appends one child element to the popup card.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }
    /// Appends multiple child elements to the popup card.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Records the laid-out width of `trigger_key` into [`UiCtx::store()`] scoped by `cx.scope()`,
    /// returning `true` when the width is newly recorded or changed by more than `0.5px`.
    pub fn record_trigger_width(cx: &UiCtx, trigger_key: &str, width: f32) -> bool {
        width.is_finite()
            && width > 0.0
            && cx.store().set_trigger_width(cx.scope(), trigger_key, width)
    }

    /// Reads the last measured trigger width for `trigger_key` from [`UiCtx::store()`].
    pub fn measured_trigger_width(cx: &UiCtx, trigger_key: &str) -> Option<f32> {
        cx.store().trigger_width(cx.scope(), trigger_key)
    }

    /// Resolves popup width from measured trigger width in [`UiCtx::store()`], falling back to
    /// `explicit`, then `fallback`.
    pub fn measured_or_width(
        cx: &UiCtx,
        trigger_key: &str,
        explicit: Option<f32>,
        fallback: f32,
    ) -> f32 {
        Self::measured_trigger_width(cx, trigger_key)
            .filter(|&w| w > 1.0)
            .or(explicit)
            .unwrap_or(fallback)
    }

    /// Attaches a layout observer on a trigger element that syncs its measured width (`rect[2]`)
    /// into [`UiCtx::store()`] without unnecessary view rebuilds while closed.
    pub fn attach_trigger_width_observer(
        trigger_el: El,
        cx: &UiCtx,
        trigger_key: impl Into<String>,
        is_open: bool,
    ) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = trigger_key.into();
        // Refresh `last_seen_epoch` while the trigger stays mounted so closed triggers survive GC.
        let _ = store.trigger_width(&scope, &key);
        trigger_el.on_layout_any(move |rect, tx| {
            let changed = rect[2].is_finite()
                && rect[2] > 0.0
                && store.set_trigger_width(&scope, &key, rect[2]);
            if !(is_open && changed) {
                tx.live_only();
            }
        })
    }

    /// Wraps `popup_card` in a transparent hover-bridge container padded along the edge facing
    /// `side` so pointer movement across `gap` never drops hover continuity.
    pub fn hover_bridge_shell(
        shell_key: impl Into<String>,
        side: Side,
        gap: f32,
        popup_card: El,
    ) -> El {
        let pad = gap.max(0.0);
        let s = el().key(shell_key.into()).child(popup_card);
        match side {
            Side::Bottom => s.pt(pad),
            Side::Top => s.pb(pad),
            Side::Right => s.pl(pad),
            Side::Left => s.pr(pad),
        }
    }

    /// Returns `Some(rect)` when all 4 components are finite and `width`/`height` exceed `0.5pt`.
    #[inline]
    pub fn valid_rect(rect: [f32; 4]) -> Option<[f32; 4]> {
        (rect[0].is_finite()
            && rect[1].is_finite()
            && rect[2].is_finite()
            && rect[3].is_finite()
            && rect[2] > 0.5
            && rect[3] > 0.5)
            .then_some(rect)
    }

    /// Returns `true` when `prev` is `None` or any component of `next` differs by more than `0.5pt`.
    #[inline]
    pub fn rect_changed(prev: Option<[f32; 4]>, next: [f32; 4]) -> bool {
        prev.is_none_or(|p| {
            (p[0] - next[0]).abs() > 0.5
                || (p[1] - next[1]).abs() > 0.5
                || (p[2] - next[2]).abs() > 0.5
                || (p[3] - next[3]).abs() > 0.5
        })
    }

    /// Builds a tangent-continuous S-curve popup pointer arrow aligned to `placement`.
    pub fn aligned_arrow(placement: Placement, theme: &ElTheme) -> El {
        PopupArrow::elevated(placement, theme).build()
    }

    /// Applies elevated popup chrome, anchoring, focus return, Escape handling, and motion
    /// transitions directly onto an existing container `card` without wrapping it or overwriting
    /// its existing `key`, `role`, `padding`, or `gap`.
    pub fn apply(self, mut card: El, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let (side, align) = self.placement.to_side_align();
        let resolved_key = card.key_ref().unwrap_or(&self.popup_key);
        let (resolved_side, resolved_align) = self
            .anchored
            .then(|| rune::memo::anchor_placement(resolved_key))
            .flatten()
            .unwrap_or((side, align));
        let radius = self.radius.unwrap_or(theme.border_radius_base);
        let bg = self.bg.unwrap_or(theme.bg_color_overlay);
        let eff_border = match self.border {
            Some((bw, bc)) if bw > 0.0 => Some((bw, bc)),
            Some(_) => None,
            None => Some((1.0, theme.border_color_light)),
        };

        card = card.radius(radius);
        let surface = self.arrow.then(|| {
            PopupSurface::new(resolved_side, bg)
                .align(resolved_align)
                .radius(radius)
                .border_opt(eff_border)
                .shadow_alpha(if theme.dark { 0.34 } else { 0.12 })
        });
        card = apply_elevated_chrome(card, bg, self.border, surface, theme);
        if self
            .instant_hover
            .unwrap_or(matches!(self.role, "menu" | "listbox" | "tree"))
        {
            card = card.hover_motion_within(Anim::INSTANT, Anim::INSTANT);
        }
        if self.swallow_press {
            card = card
                .hit()
                .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        }

        if let Some(lbl) = self.label {
            card = card.label(lbl);
        }
        match self.width_mode {
            PopupWidthMode::FitContent => {}
            PopupWidthMode::MinTrigger => {
                card = card.min_w(Self::measured_or_width(
                    cx,
                    &self.anchor_key,
                    None,
                    self.fallback_width,
                ));
            }
            PopupWidthMode::MatchTrigger => {
                card = card.w(Self::measured_or_width(
                    cx,
                    &self.anchor_key,
                    None,
                    self.fallback_width,
                ));
            }
            PopupWidthMode::Fixed(w) => card = card.w(w),
        }
        if let Some(mw) = self.min_width {
            card = card.min_w(mw);
        }
        if let Some(xw) = self.max_width {
            card = card.max_w(xw);
        }
        if let Some(xh) = self.max_height {
            card = card.max_h(xh);
        }

        if self.anchored {
            card = card.anchored_fit(self.anchor_key.clone(), side, align, self.gap);
            if let Some(bnd) = cx.popup_boundary() {
                card = card.anchored_in(bnd);
            }
        }
        if let Some(ret) = self.focus_return {
            card = card.focus_return(ret);
        }
        if self.preserve_focus_on_press {
            card = card.preserve_focus_on_press(true);
        }
        if let Some(ch) = self.on_close {
            card = card.on_escape_handler(ch);
        }

        card = match self.motion_mode {
            PopupMotionMode::Default if theme.motion => {
                MotionPrimitives::popup_transition(card, self.placement, theme)
            }
            PopupMotionMode::Enabled => {
                MotionPrimitives::popup_transition(card, self.placement, theme)
            }
            PopupMotionMode::PickerSlide(ref tw) => {
                MotionPrimitives::apply_picker_slide_transition(
                    card,
                    self.placement,
                    theme,
                    tw.as_ref(),
                )
            }
            PopupMotionMode::Default | PopupMotionMode::Disabled => card
                .transition(Transition::none())
                .transition_motion(Anim::INSTANT, Anim::INSTANT)
                .instant_changes(),
        };
        if !self.children.is_empty() {
            card = card.children(self.children);
        }
        card
    }

    /// Builds the elevated popup card `El` styled from `cx.theme()` and trigger width from `cx.store()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let card = col()
            .key(self.popup_key.clone())
            .role(self.role)
            .padding(self.padding)
            .gap(self.child_gap);
        self.apply(card, cx)
    }

    /// Builds this popup card and pushes it into [`UiCtx::push_popup`].
    pub fn push(self, cx: &UiCtx) {
        cx.push_popup(self.build(cx));
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Align, Cx, Env, Runtime, col, el, row, text};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .rect
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn center_of(rect: [f32; 4]) -> (f32, f32) {
        (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)
    }

    fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
        let steps = ((total_secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(total_secs) / (steps as f64);
        for _ in 0..steps {
            rt.frame(dt);
        }
    }

    #[test]
    fn popper_frame_measures_trigger_width_in_widget_store_with_scope_isolation() {
        struct State {
            open: bool,
            mount_left: bool,
            tick: u64,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let _ = s.tick;
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let root_cx = UiCtx::new(
                theme.clone(),
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let mut body = row().padding(16.0).gap(24.0);
            if s.mount_left {
                let left_cx = root_cx.with_scope("left");
                let trig = PopperFrame::attach_trigger_width_observer(
                    el().key("sel-trig").w(180.0).h(32.0).fill(theme.bg_color),
                    &left_cx,
                    "sel-trig",
                    s.open,
                );
                if s.open {
                    PopperFrame::new("left-pop", "sel-trig")
                        .width_mode(PopupWidthMode::MatchTrigger)
                        .child(text("Left Option").key("left-opt"))
                        .push(&left_cx);
                }
                body = body.child(trig);
            }

            let right_cx = root_cx.with_scope("right");
            let right_trig = PopperFrame::attach_trigger_width_observer(
                el().key("right-trig").w(260.0).h(32.0).fill(theme.bg_color),
                &right_cx,
                "sel-trig",
                s.open,
            );
            if s.open {
                PopperFrame::new("right-pop", "right-trig")
                    .width_mode(PopupWidthMode::Fixed(PopperFrame::measured_or_width(
                        &right_cx, "sel-trig", None, 120.0,
                    )))
                    .child(text("Right Option").key("right-opt"))
                    .push(&right_cx);
            }
            ElApp::new(body.child(right_trig)).build(&root_cx)
        }

        let store = WidgetStore::new();
        let mut rt = Runtime::new(
            State {
                open: false,
                mount_left: true,
                tick: 0,
                store: store.clone(),
            },
            view,
            (600.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(0.016);
        assert_eq!(store.trigger_width("left", "sel-trig"), Some(180.0));
        assert_eq!(store.trigger_width("right", "sel-trig"), Some(260.0));

        rt.update(|s, _| s.open = true);
        rt.frame(0.016);
        let left_pop = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("left-pop"))
            .expect("left popup");
        let right_pop = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("right-pop"))
            .expect("right popup");
        assert_eq!(left_pop.fill, ElTheme::light().bg_color_overlay);
        assert!((left_pop.rect[2] - 180.0).abs() <= 1.0);
        assert!((right_pop.rect[2] - 260.0).abs() <= 1.0);

        rt.update(|s, _| {
            s.open = false;
            s.mount_left = false;
        });
        rt.frame(0.016);
        for _ in 0..=crate::store::DEFAULT_GRACE_EPOCHS {
            rt.update(|s, _| s.tick += 1);
            rt.frame(0.016);
        }
        assert_eq!(store.trigger_width("left", "sel-trig"), None);
        assert_eq!(store.trigger_width("right", "sel-trig"), Some(260.0));
    }

    #[test]
    fn popup_trigger_controller_hover_delays_and_gap_bridge_prevent_flicker() {
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme.clone(),
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let ctrl = PopupTriggerController::new("hov-card")
                .mode(PopupTriggerMode::Hover)
                .mouse_enter_delay(0.15)
                .mouse_leave_delay(0.10);
            let is_open = ctrl.is_open(&ui_cx, None);

            let trig = ctrl.attach_trigger(
                &ui_cx,
                el().key("hov-card/trigger")
                    .w(120.0)
                    .h(32.0)
                    .fill(theme.primary.light_9)
                    .child(text("Hover Trigger")),
                is_open,
                false,
            );
            if is_open {
                let card = PopperFrame::new("hov-card/card", "hov-card/trigger")
                    .anchored(false)
                    .width_mode(PopupWidthMode::Fixed(180.0))
                    .child(
                        el().key("hov-card/item")
                            .w_full()
                            .h(36.0)
                            .child(text("Inside card")),
                    )
                    .build(&ui_cx);
                let bridged = ctrl.wrap_popup_hover_bridge(
                    &ui_cx,
                    "hov-card/bridge",
                    "hov-card/trigger",
                    Side::Bottom,
                    Align::Start,
                    8.0,
                    false,
                    card,
                );
                ui_cx.push_popup(bridged);
            }
            ElApp::new(col().padding(24.0).child(trig)).build(&ui_cx)
        }

        let mut rt_a = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (400.0, 300.0),
            Env::new(true, 1.0),
        );
        let mut rt_b = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (400.0, 300.0),
            Env::new(true, 1.0),
        );
        rt_a.frame(0.0);
        rt_b.frame(0.0);

        let (tx, ty) = center_of(rect_of(&rt_a, "hov-card/trigger"));
        rt_a.pointer_move(tx, ty);
        step_time(&mut rt_a, 0.05);
        assert!(!has_key(&rt_a, "hov-card/card"));
        step_time(&mut rt_a, 0.14);
        assert!(has_key(&rt_a, "hov-card/card"));
        assert!(!has_key(&rt_b, "hov-card/card"));

        let trig_r = rect_of(&rt_a, "hov-card/trigger");
        let card_r = rect_of(&rt_a, "hov-card/card");
        rt_a.pointer_move(tx, (trig_r[1] + trig_r[3] + card_r[1]) * 0.5);
        step_time(&mut rt_a, 0.14);
        assert!(has_key(&rt_a, "hov-card/card"));

        let (cx_p, cy_p) = center_of(card_r);
        rt_a.pointer_move(cx_p, cy_p);
        step_time(&mut rt_a, 0.16);
        assert!(has_key(&rt_a, "hov-card/card"));

        rt_a.pointer_move(tx, ty);
        step_time(&mut rt_a, 0.02);
        assert!(has_key(&rt_a, "hov-card/card"));
        step_time(&mut rt_a, 0.16);
        assert!(has_key(&rt_a, "hov-card/card"));

        rt_a.pointer_move(360.0, 260.0);
        step_time(&mut rt_a, 0.16);
        assert!(!has_key(&rt_a, "hov-card/card"));
    }

    #[test]
    fn popper_frame_listbox_fast_sweep_has_zero_ghosting() {
        use crate::primitives::{MenuRow, MenuRowPalette};

        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme.clone(),
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let trig = el().key("lb-trig").w(160.0).h(32.0).child(text("Open"));
            let mut pop = PopperFrame::new("lb-pop", "lb-trig")
                .role("listbox")
                .width_mode(PopupWidthMode::Fixed(180.0))
                .padding(4.0)
                .child_gap(2.0);
            for i in 0..5 {
                let pal = MenuRowPalette::option(&theme, false, false);
                pop = pop.child(
                    MenuRow::new(format!("lb-opt-{i}"), pal)
                        .role("option")
                        .height(28.0)
                        .px(8.0)
                        .focusable(false)
                        .focus_ring_width(0.0)
                        .child(text(format!("Option {i}")).font(theme.font_base()).color(pal.fg))
                        .build(&theme),
                );
            }
            ui_cx.push_popup(pop.build(&ui_cx));
            ElApp::new(col().padding(20.0).child(trig)).build(&ui_cx)
        }

        let lit_opts = |rt: &Runtime<State>| -> Vec<String> {
            rt.elements()
                .into_iter()
                .filter(|e| {
                    !e.exiting
                        && e.role == "option"
                        && e.effective_fill.is_some_and(|c| c.a > 0.001)
                })
                .filter_map(|e| e.key)
                .collect()
        };

        let mut rt = Runtime::new(State::default(), view, (400.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        step_time(&mut rt, 0.25);
        for i in [0, 1, 2, 3, 4, 2, 0] {
            let key = format!("lb-opt-{i}");
            let (x, y) = center_of(rect_of(&rt, &key));
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            assert_eq!(lit_opts(&rt), vec![key.clone()], "only {key} must be lit");
        }
        rt.pointer_move(360.0, 280.0);
        rt.frame(1.0 / 60.0);
        assert!(
            lit_opts(&rt).is_empty(),
            "leaving listbox must clear highlight immediately"
        );
    }

    #[test]
    fn popper_frame_apply_preserves_existing_key_and_applies_dark_chrome() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().dark(true).motion(true).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme.clone(),
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let trig = el().key("pf-trig").w(120.0).h(32.0);
            let panel = PopperFrame::new("ignored-key", "pf-trig")
                .picker_slide_motion(None)
                .swallow_press(true)
                .apply(col().key("my-panel").w(180.0).h(90.0), &ui_cx);
            ui_cx.push_popup(panel);
            ElApp::new(col().padding(20.0).child(trig)).build(&ui_cx)
        }

        let dark = ConfigProvider::new().dark(true).motion(true).resolve();
        let mut rt = Runtime::new(State::default(), view, (360.0, 240.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let el_info = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("my-panel"))
            .expect("apply must preserve existing panel key");
        assert_eq!(el_info.fill, dark.bg_color_overlay);
        assert_eq!(el_info.border_color, Some(dark.border_color_light));
    }

    #[test]
    fn popper_frame_apply_places_surface_canvas_behind_prepopulated_children() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().motion(false).resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let trig = el().key("pf-arr-trig").w(120.0).h(32.0);
            let card = col()
                .key("pf-arr-card")
                .role("dialog")
                .padding(12.0)
                .child(text("Header").key("pf-arr-header"))
                .child(text("Body").key("pf-arr-body"));
            let panel = PopperFrame::new("ignored", "pf-arr-trig")
                .arrow(true)
                .width_mode(PopupWidthMode::Fixed(180.0))
                .apply(card, &ui_cx);
            ui_cx.push_popup(panel);
            ElApp::new(col().padding(24.0).child(trig)).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (400.0, 280.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let elems = rt.elements();
        let (card_idx, card) = elems
            .iter()
            .enumerate()
            .find(|(_, e)| !e.exiting && e.key.as_deref() == Some("pf-arr-card"))
            .expect("expected card");
        let apr = crate::primitives::POPUP_SURFACE_APRON_PT;
        let canvas_idx = elems
            .iter()
            .enumerate()
            .find(|(_, e)| {
                !e.exiting
                    && e.parent == Some(card_idx)
                    && e.inert
                    && (e.rect[0] - (card.rect[0] - apr)).abs() < 1.0
                    && (e.rect[1] - (card.rect[1] - apr)).abs() < 1.0
                    && (e.rect[2] - (card.rect[2] + apr * 2.0)).abs() < 1.0
                    && (e.rect[3] - (card.rect[3] + apr * 2.0)).abs() < 1.0
            })
            .map(|(i, _)| i)
            .expect("expected PopupSurface canvas child");
        let header_idx = elems
            .iter()
            .enumerate()
            .find(|(_, e)| !e.exiting && e.key.as_deref() == Some("pf-arr-header"))
            .map(|(i, _)| i)
            .expect("expected header");
        let body_idx = elems
            .iter()
            .enumerate()
            .find(|(_, e)| !e.exiting && e.key.as_deref() == Some("pf-arr-body"))
            .map(|(i, _)| i)
            .expect("expected body");
        assert!(
            canvas_idx < header_idx && canvas_idx < body_idx,
            "surface canvas ({canvas_idx}) must precede header ({header_idx}) and body ({body_idx})"
        );
        assert!(
            header_idx < body_idx,
            "pre-populated child order must be preserved ({header_idx} < {body_idx})"
        );
    }
}
