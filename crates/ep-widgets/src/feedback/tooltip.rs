//! Element Plus `2.14.10` `Tooltip` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/tooltip/`,
//! `.ref/element-plus/packages/components/popper/src/content.ts`, and
//! `.ref/element-plus/packages/theme-chalk/src/popper.scss`.
//!
//! Built strictly on [`ep_primitives::primitives`]:
//! - [`PopperFrame`] for elevated popper layout, anchoring, focus return, Escape handling, and motion
//! - [`PopupArrow`] for the tangent-continuous S-curve pointer arrow (`clock = false`)
//! - [`PopupTriggerController`] + [`PopupTriggerMode`] for hover delays, gap bridging, click, focus,
//!   and context-menu triggering backed by [`ep_primitives::store::WidgetStore`]
//! - [`PopupDismiss`] for passive outside-press dismissal in click / context-menu modes

use std::rc::Rc;

use rune::{Color, El, TextStyle, Tx, col};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{
    OpenChangeFn, PopperFrame, PopupArrow, PopupDismiss, PopupTriggerController, PopupTriggerMode,
    Slot,
};
use ep_tokens::types::{Effect, Placement};

/// Official Element Plus popper default offset (`offset: 12` in `popper/src/content.ts`).
pub const DEFAULT_TOOLTIP_OFFSET: f32 = 12.0;
/// Official Element Plus default hover show delay (`showAfter: 0` ms in `use-delayed-toggle`).
pub const DEFAULT_TOOLTIP_SHOW_AFTER: f32 = 0.0;
/// Official Element Plus default hover hide delay (`hideAfter: 200` ms in `use-delayed-toggle`).
pub const DEFAULT_TOOLTIP_HIDE_AFTER: f32 = 0.20;
/// Official Element Plus tooltip vertical padding (`padding: 5px 11px` in `popper.scss`).
pub const DEFAULT_TOOLTIP_PAD_Y: f32 = 5.0;
/// Official Element Plus tooltip horizontal padding (`padding: 5px 11px` in `popper.scss`).
pub const DEFAULT_TOOLTIP_PAD_X: f32 = 11.0;
/// Official Element Plus tooltip line height (`line-height: 20px` in `popper.scss`).
pub const DEFAULT_TOOLTIP_LINE_HEIGHT: f32 = 20.0;

/// Element Plus `2.14.10` `Tooltip` builder (`<el-tooltip>`).
///
/// Defaults match official Element Plus:
/// - `effect`: [`Effect::Dark`]
/// - `placement`: [`Placement::Bottom`]
/// - `show_arrow`: `true`
/// - `offset`: `12.0` pt
/// - `trigger`: [`PopupTriggerMode::Hover`]
/// - `enterable`: `true`
/// - `show_after`: `0.0` s
/// - `hide_after`: `0.20` s
pub struct Tooltip {
    key: Option<String>,
    content: Slot,
    trigger_el: El,
    effect: Effect,
    placement: Placement,
    show_arrow: bool,
    offset: f32,
    disabled: bool,
    enterable: bool,
    modes: Vec<PopupTriggerMode>,
    show_after: f32,
    hide_after: f32,
    open: Option<bool>,
    on_open_change: Option<OpenChangeFn>,
    aria_label: Option<String>,
    max_width: Option<f32>,
    bg: Option<Color>,
    text_color: Option<Color>,
    border: Option<(f32, Color)>,
    pad_y: f32,
    pad_x: f32,
    radius: Option<f32>,
    motion: Option<bool>,
}

impl Tooltip {
    /// Creates a tooltip with `content` anchored to `trigger`.
    pub fn new(content: impl Into<Slot>, trigger: El) -> Self {
        Self {
            key: None,
            content: content.into(),
            trigger_el: trigger,
            effect: Effect::Dark,
            placement: Placement::Bottom,
            show_arrow: true,
            offset: DEFAULT_TOOLTIP_OFFSET,
            disabled: false,
            enterable: true,
            modes: vec![PopupTriggerMode::Hover],
            show_after: DEFAULT_TOOLTIP_SHOW_AFTER,
            hide_after: DEFAULT_TOOLTIP_HIDE_AFTER,
            open: None,
            on_open_change: None,
            aria_label: None,
            max_width: None,
            bg: None,
            text_color: None,
            border: None,
            pad_y: DEFAULT_TOOLTIP_PAD_Y,
            pad_x: DEFAULT_TOOLTIP_PAD_X,
            radius: None,
            motion: None,
        }
    }

    /// Sets the stable base key for uncontrolled state, popup card, bridge, arrow, and scrim.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets surface effect ([`Effect::Dark`] default, or [`Effect::Light`]).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Shorthand for [`Effect::Dark`].
    pub fn dark(mut self) -> Self {
        self.effect = Effect::Dark;
        self
    }

    /// Shorthand for [`Effect::Light`].
    pub fn light(mut self) -> Self {
        self.effect = Effect::Light;
        self
    }

    /// Sets the 12-way Element Plus [`Placement`] (default [`Placement::Bottom`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Controls whether the S-curve pointer arrow is rendered (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Sets gap offset in logical points between trigger and tooltip bubble (default `12.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() {
            offset.max(0.0)
        } else {
            DEFAULT_TOOLTIP_OFFSET
        };
        self
    }

    /// Disables the tooltip when `true` (hides popup and suppresses trigger interaction).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether the pointer can move into the tooltip bubble without closing it
    /// (default `true`, matching Element Plus `enterable`).
    pub fn enterable(mut self, enterable: bool) -> Self {
        self.enterable = enterable;
        self
    }

    /// Sets a single trigger interaction mode (default [`PopupTriggerMode::Hover`]).
    pub fn trigger(mut self, mode: PopupTriggerMode) -> Self {
        self.modes = vec![mode];
        self
    }

    /// Sets multiple trigger interaction modes (e.g. `[Hover, Focus]`).
    pub fn triggers(mut self, modes: impl IntoIterator<Item = PopupTriggerMode>) -> Self {
        let collected: Vec<PopupTriggerMode> = modes.into_iter().collect();
        self.modes = if collected.is_empty() {
            vec![PopupTriggerMode::Hover]
        } else {
            collected
        };
        self
    }

    /// Hover open delay in seconds (default `0.0`).
    pub fn show_after(mut self, secs: f32) -> Self {
        self.show_after = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Hover close delay in seconds (default `0.20`).
    pub fn hide_after(mut self, secs: f32) -> Self {
        self.hide_after = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Sets controlled open state (`visible` prop in Element Plus).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Optionally sets controlled open state (`None` uses uncontrolled `cx.store()` state).
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Typed callback fired when user interaction requests opening or closing the tooltip.
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// State-erased callback fired when user interaction requests opening or closing the tooltip.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Pre-built erased open-change callback.
    pub fn on_open_change_erased(mut self, f: OpenChangeFn) -> Self {
        self.on_open_change = Some(f);
        self
    }

    /// Overrides the tooltip accessible label (defaults to `content.search_text()`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Constrains maximum tooltip bubble width so long text wraps cleanly.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.is_finite().then_some(width.max(10.0));
        self
    }

    /// Overrides tooltip bubble and arrow background fill (for customized themes).
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides default text color inside the tooltip bubble.
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Overrides tooltip bubble and arrow border (`(0.0, Color::TRANSPARENT)` for borderless).
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width.max(0.0), color));
        self
    }

    /// Overrides uniform tooltip padding.
    pub fn padding(mut self, pad: f32) -> Self {
        let p = if pad.is_finite() { pad.max(0.0) } else { 0.0 };
        self.pad_y = p;
        self.pad_x = p;
        self
    }

    /// Overrides vertical and horizontal tooltip padding (default `5.0`, `11.0`).
    pub fn padding_xy(mut self, pad_y: f32, pad_x: f32) -> Self {
        self.pad_y = if pad_y.is_finite() {
            pad_y.max(0.0)
        } else {
            DEFAULT_TOOLTIP_PAD_Y
        };
        self.pad_x = if pad_x.is_finite() {
            pad_x.max(0.0)
        } else {
            DEFAULT_TOOLTIP_PAD_X
        };
        self
    }

    /// Overrides tooltip corner radius (defaults to `theme.border_radius_base`, `4px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.is_finite().then_some(radius.max(0.0));
        self
    }

    /// Overrides popup transition animation (defaults to `theme.motion`).
    pub fn motion(mut self, enabled: bool) -> Self {
        self.motion = Some(enabled);
        self
    }

    /// Resolves `(bg, fg, border_width, border_color)` matching `popper.scss` for the active theme.
    fn resolve_colors(&self, cx: &UiCtx) -> (Color, Color, f32, Color) {
        let theme = cx.theme();
        let (default_bg, default_fg, default_border) = match self.effect {
            Effect::Dark => (
                theme.text_color_primary,
                theme.bg_color,
                (1.0, self.bg.unwrap_or(theme.text_color_primary)),
            ),
            Effect::Light => (
                theme.bg_color_overlay,
                theme.text_color_primary,
                (1.0, theme.border_color_light),
            ),
        };
        let bg = self.bg.unwrap_or(default_bg);
        let fg = self.text_color.unwrap_or(default_fg);
        let (bw, bc) = self.border.unwrap_or(default_border);
        (bg, fg, bw, bc)
    }

    /// Builds the tooltip trigger element and pushes the tooltip overlay into `cx.push_popup(...)`
    /// while active.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let base_key = self
            .key
            .clone()
            .unwrap_or_else(|| String::from("ep-tooltip"));
        let popup_key = format!("{base_key}/popup");
        let shell_key = format!("{base_key}/bridge");
        let scrim_key = format!("{base_key}/scrim");
        let arrow_key = format!("{base_key}/arrow");

        let (bg, fg, border_w, border_c) = self.resolve_colors(cx);
        let font = TextStyle::new(theme.font_size_extra_small, 400.0).lh(DEFAULT_TOOLTIP_LINE_HEIGHT);

        let controlled = self.open.is_some();
        let strictly_controlled = controlled && self.on_open_change.is_none();

        let mut ctrl = PopupTriggerController::new(base_key.clone())
            .modes(self.modes.clone())
            .mouse_enter_delay(self.show_after)
            .mouse_leave_delay(self.hide_after)
            .disabled(self.disabled);
        if let Some(cb) = self.on_open_change.clone() {
            ctrl = ctrl.on_open_change_erased(cb);
        }

        let is_open = ctrl.is_open(cx, self.open);

        let mut trigger = self.trigger_el;
        let anchor_key = match trigger.key_ref() {
            Some(existing) => existing.to_owned(),
            None => {
                let k = format!("{base_key}/trigger");
                trigger = trigger.key(k.clone());
                k
            }
        };

        // Ensure triggers hug their content width and only display focus rings for keyboard nav.
        trigger = trigger.w_fit().keyboard_focus_only();

        if !strictly_controlled {
            trigger = ctrl.attach_trigger(cx, trigger, is_open, controlled);
        }

        if is_open {
            let uses_hover = self.modes.contains(&PopupTriggerMode::Hover);
            let use_hover_bridge = uses_hover && self.enterable && !strictly_controlled;
            let needs_outside_dismiss = !strictly_controlled
                && self
                    .modes
                    .iter()
                    .all(|m| !matches!(m, PopupTriggerMode::Hover | PopupTriggerMode::Focus));

            let close_h = ctrl.close_handler(cx, controlled, None);

            if needs_outside_dismiss {
                PopupDismiss::new(scrim_key, close_h.clone())
                    .protect_popup(popup_key.clone())
                    .protect_trigger(anchor_key.clone())
                    .push(cx);
            }

            let content_node = self
                .content
                .render_text_with(cx, |txt, _| {
                    rune::text(txt.to_owned()).font(font).color(fg).wrap()
                });
            let content_wrap = col().min_w(0.0).color(fg).child(content_node);

            let (side, align) = self.placement.to_side_align();
            let placement_key = if use_hover_bridge {
                shell_key.as_str()
            } else {
                popup_key.as_str()
            };
            let (resolved_side, resolved_align) =
                rune::memo::anchor_placement(placement_key).unwrap_or((side, align));

            let mut frame = PopperFrame::new(popup_key.clone(), anchor_key.clone())
                .placement(self.placement)
                .gap(self.offset)
                .bg(bg)
                .border(border_w, border_c)
                .role("tooltip")
                .arrow(false)
                .anchored(!use_hover_bridge)
                .child(content_wrap);

            if let Some(r) = self.radius {
                frame = frame.radius(r);
            }
            if let Some(mw) = self.max_width {
                frame = frame.max_width(mw);
            }
            if let Some(lbl) = self
                .aria_label
                .or_else(|| {
                    self.content
                        .search_text()
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_owned)
                })
            {
                frame = frame.label(lbl);
            }
            if let Some(motion) = self.motion {
                frame = frame.motion(motion);
            }
            if !strictly_controlled {
                frame = frame.on_close(close_h);
            }

            if self.show_arrow {
                let mut arrow = PopupArrow::new(resolved_side, bg)
                    .align(resolved_align)
                    .key(arrow_key);
                if border_w > 0.0 {
                    arrow = arrow.border(border_w, border_c);
                }
                frame = frame.child(arrow.build());
            }

            let card_shell = col()
                .key(popup_key)
                .role("tooltip")
                .min_w(10.0)
                .py(self.pad_y)
                .px(self.pad_x)
                .gap(2.0);
            let card = frame.apply(card_shell, cx);

            let popup_el = if use_hover_bridge {
                let mut bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    shell_key,
                    anchor_key,
                    side,
                    align,
                    self.offset,
                    controlled,
                    card,
                );
                if let Some(bnd) = cx.popup_boundary() {
                    bridged = bridged.anchored_in(bnd);
                }
                bridged
            } else {
                card
            };

            cx.push_popup(popup_el);
        }

        trigger
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, col, el, row, text};

    use super::*;
    use crate::basic::Button;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::{ConfigProvider, ElTheme};

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .rect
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
    fn tooltip_hover_bridge_enterable_and_delays_stay_idle() {
        struct State {
            store: WidgetStore,
            enterable: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let trig = Tooltip::new(
                "Hover tip",
                Button::new("Hover me").key("tt-btn").build(&ui_cx),
            )
            .key("tt-hov")
            .placement(Placement::Bottom)
            .show_after(0.10)
            .hide_after(0.12)
            .enterable(s.enterable)
            .build(&ui_cx);

            ElApp::new(col().padding(40.0).child(trig)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                enterable: true,
            },
            view,
            (400.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(!rt.frame(0.016), "closed tooltip must stay 0-FPS idle");
        assert!(!has_key(&rt, "tt-hov/popup"));

        let (tx, ty) = center_of(rect_of(&rt, "tt-btn"));
        rt.pointer_move(tx, ty);
        step_time(&mut rt, 0.04);
        assert!(!has_key(&rt, "tt-hov/popup"), "respects show_after delay");

        step_time(&mut rt, 0.10);
        assert!(has_key(&rt, "tt-hov/popup"));
        assert!(has_key(&rt, "tt-hov/arrow"));
        let mut settle = 0;
        while rt.animating() && settle < 120 {
            rt.frame(1.0 / 60.0);
            settle += 1;
        }
        assert!(!rt.animating(), "settled tooltip must remain 0-FPS idle");

        // Move across the gap into the tooltip bubble when enterable = true.
        let trig_r = rect_of(&rt, "tt-btn");
        let pop_r = rect_of(&rt, "tt-hov/popup");
        rt.pointer_move(tx, (trig_r[1] + trig_r[3] + pop_r[1]) * 0.5);
        step_time(&mut rt, 0.16);
        assert!(
            has_key(&rt, "tt-hov/popup"),
            "enterable hover bridge keeps tooltip open across offset gap"
        );

        let (px, py) = center_of(pop_r);
        rt.pointer_move(px, py);
        step_time(&mut rt, 0.20);
        assert!(has_key(&rt, "tt-hov/popup"));

        // Move far outside -> closes after hide_after.
        rt.pointer_move(360.0, 220.0);
        step_time(&mut rt, 0.18);
        assert!(!has_key(&rt, "tt-hov/popup"));

        // With enterable = false, leaving the trigger closes even without a bridge shell.
        rt.update(|s, _| s.enterable = false);
        rt.pointer_move(tx, ty);
        step_time(&mut rt, 0.14);
        assert!(has_key(&rt, "tt-hov/popup"));
        assert!(!has_key(&rt, "tt-hov/bridge"));

        rt.pointer_move(360.0, 220.0);
        step_time(&mut rt, 0.18);
        assert!(!has_key(&rt, "tt-hov/popup"));
    }

    #[test]
    fn tooltip_click_mode_composes_with_button_escape_and_outside_dismiss() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
            btn_clicks: usize,
            outside_clicks: usize,
            events: Vec<bool>,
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

            let trig = Tooltip::new(
                "Click tip",
                Button::new("Toggle")
                    .key("clk-btn")
                    .on_press(|st: &mut State| st.btn_clicks += 1)
                    .build(&ui_cx),
            )
            .key("tt-clk")
            .trigger(PopupTriggerMode::Click)
            .on_open_change(|st: &mut State, open, _| st.events.push(open))
            .build(&ui_cx);

            let outside = el()
                .key("out-btn")
                .role("button")
                .w(90.0)
                .h(32.0)
                .fill(theme.fill_color_light)
                .on_press(|st: &mut State| st.outside_clicks += 1)
                .child(text("Outside"));

            ElApp::new(row().padding(24.0).gap(40.0).child(trig).child(outside)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State::default(),
            view,
            (480.0, 240.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        let (bx, by) = center_of(rect_of(&rt, "clk-btn"));
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.016);
        assert!(has_key(&rt, "tt-clk/popup"));
        assert_eq!(rt.state.btn_clicks, 1, "button on_press must still fire");
        assert_eq!(rt.state.events, vec![true]);

        // Escape dismisses the open tooltip.
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "tt-clk/popup"));
        assert_eq!(rt.state.events, vec![true, false]);

        // Reopen and verify passive outside-press closes AND fires background button in 1 click.
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.016);
        assert!(has_key(&rt, "tt-clk/popup"));

        let (ox, oy) = center_of(rect_of(&rt, "out-btn"));
        rt.pointer_down(ox, oy);
        rt.pointer_up(ox, oy);
        rt.frame(0.016);
        assert!(!has_key(&rt, "tt-clk/popup"));
        assert_eq!(rt.state.outside_clicks, 1);
    }

    #[test]
    fn tooltip_effects_placements_arrow_toggle_controlled_and_disabled() {
        struct State {
            store: WidgetStore,
            dark_mode: bool,
            controlled_open: bool,
            disabled: bool,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().dark(s.dark_mode).resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let dark_tip = Tooltip::new("Dark", el().key("t-dark").w(48.0).h(24.0))
                .key("tip-dark")
                .effect(Effect::Dark)
                .placement(Placement::Top)
                .open(true)
                .build(&ui_cx);

            let light_tip = Tooltip::new(
                Slot::render(|c| text("Custom").color(c.theme().primary.base)),
                el().key("t-light").w(48.0).h(24.0),
            )
            .key("tip-light")
            .effect(Effect::Light)
            .placement(Placement::BottomStart)
            .show_arrow(false)
            .open(s.controlled_open)
            .build(&ui_cx);

            let disabled_tip = Tooltip::new("Hidden", el().key("t-dis").w(48.0).h(24.0))
                .key("tip-dis")
                .open(true)
                .disabled(s.disabled)
                .build(&ui_cx);

            ElApp::new(
                row()
                    .padding(60.0)
                    .gap(40.0)
                    .child(dark_tip)
                    .child(light_tip)
                    .child(disabled_tip),
            )
            .build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                dark_mode: false,
                controlled_open: true,
                disabled: true,
            },
            view,
            (520.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(has_key(&rt, "tip-dark/popup"));
        assert!(has_key(&rt, "tip-dark/arrow"));
        assert!(has_key(&rt, "tip-light/popup"));
        assert!(!has_key(&rt, "tip-light/arrow"));
        assert!(!has_key(&rt, "tip-dis/popup"));

        let light_theme = ElTheme::light();
        let dark_pop = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tip-dark/popup"))
            .expect("dark tooltip popup");
        let light_pop = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tip-light/popup"))
            .expect("light tooltip popup");
        assert_eq!(dark_pop.fill, light_theme.text_color_primary);
        assert_eq!(light_pop.fill, light_theme.bg_color_overlay);
        assert_eq!(dark_pop.role, "tooltip");

        // Switch to dark theme and close controlled light tooltip.
        rt.update(|s, _| {
            s.dark_mode = true;
            s.controlled_open = false;
            s.disabled = false;
        });
        step_time(&mut rt, 0.50);
        let dark_theme = ElTheme::dark();
        let dark_pop = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tip-dark/popup"))
            .expect("dark-mode dark tooltip popup");
        assert_eq!(dark_pop.fill, dark_theme.text_color_primary);
        assert!(!has_key(&rt, "tip-light/popup"));
        assert!(has_key(&rt, "tip-dis/popup"));

        // Verify all 12 Placement variants mount cleanly without duplicate keys.
        struct AllPlacementsState {
            store: WidgetStore,
        }
        fn all_view(s: &AllPlacementsState, cx: &mut Cx<AllPlacementsState>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let mut grid = row().flex_wrap().padding(80.0).gap(24.0);
            for (i, &p) in Placement::ALL.iter().enumerate() {
                grid = grid.child(
                    Tooltip::new(p.as_str(), el().key(format!("p-trig-{i}")).w(32.0).h(24.0))
                        .key(format!("p-tip-{i}"))
                        .placement(p)
                        .open(true)
                        .build(&ui_cx),
                );
            }
            ElApp::new(grid).build(&ui_cx)
        }
        let mut rt_all = Runtime::new(
            AllPlacementsState {
                store: WidgetStore::new(),
            },
            all_view,
            (960.0, 480.0),
            Env::new(true, 1.0),
        );
        rt_all.frame(0.0);
        assert!(rt_all.duplicate_keys().is_empty());
        for i in 0..Placement::ALL.len() {
            assert!(has_key(&rt_all, &format!("p-tip-{i}/popup")));
        }
    }
}
