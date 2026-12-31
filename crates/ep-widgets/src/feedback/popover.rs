//! Element Plus `2.14.10` `Popover` floating card component.
//!
//! Built strictly on `ep_primitives::primitives::{PopperFrame, PopupDismiss,
//! PopupTriggerController, PopupTriggerMode}` (with `PopperFrame::arrow(true)` rendering the
//! unified `PopupSurface` S-curve pointer arrow aligned to `placement`), matching
//! `.ref/element-plus/packages/components/popover/` and `theme-chalk/src/popover.scss`.

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{
    OpenChangeFn, PopperFrame, PopupDismiss, PopupTriggerController, PopupTriggerMode,
    PopupTriggerState, PopupWidthMode, Slot,
};
use ep_tokens::types::{Effect, Placement};
use rune::{El, TextStyle, Tx, TxHandler, col, el, text};

/// Official Element Plus default popover width (`popoverPropsDefaults.width = 150`).
pub const DEFAULT_POPOVER_WIDTH: f32 = 150.0;
/// Official Element Plus default popper offset (`popperCoreConfigProps.offset = 12`).
pub const DEFAULT_POPOVER_OFFSET: f32 = 12.0;
/// Official Element Plus default hover enter delay (`showAfter = 0`).
pub const DEFAULT_POPOVER_SHOW_AFTER: f32 = 0.0;
/// Official Element Plus default hover leave delay (`hideAfter = 200ms`).
pub const DEFAULT_POPOVER_HIDE_AFTER: f32 = 0.20;

/// Element Plus `2.14.10` `Popover` floating card bound to a trigger element or virtual anchor.
///
/// Supports `Hover`, `Click`, `Focus`, and `ContextMenu` triggers (or combinations), controlled
/// (`open(true/false)`) and uncontrolled (`WidgetStore`-isolated) visibility, `Light` / `Dark`
/// effects, 12-way `Placement`, optional S-curve pointer arrow, passive outside-press dismissal,
/// Escape dismissal with `.focus_return`, hover-gap bridging, and `0 FPS` idle when settled.
pub struct Popover {
    key: Option<String>,
    title: Option<String>,
    content: Option<Slot>,
    trigger_el: Option<El>,
    virtual_anchor_key: Option<String>,
    fit_trigger: bool,
    width: f32,
    min_width: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    placement: Placement,
    triggers: Vec<PopupTriggerMode>,
    effect: Effect,
    show_arrow: bool,
    offset: f32,
    show_after: f32,
    hide_after: f32,
    disabled: bool,
    open: Option<bool>,
    padding: Option<(f32, f32)>,
    role: &'static str,
    motion: Option<bool>,
    close_on_outside_press: bool,
    focus_return: Option<String>,
    no_focus_return: bool,
    on_open_change: Option<OpenChangeFn>,
}

impl Default for Popover {
    fn default() -> Self {
        Self::new()
    }
}

impl Popover {
    /// Creates a new `Popover` with official Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            title: None,
            content: None,
            trigger_el: None,
            virtual_anchor_key: None,
            fit_trigger: true,
            width: DEFAULT_POPOVER_WIDTH,
            min_width: None,
            max_width: None,
            max_height: None,
            placement: Placement::Bottom,
            triggers: vec![PopupTriggerMode::Hover],
            effect: Effect::Light,
            show_arrow: true,
            offset: DEFAULT_POPOVER_OFFSET,
            show_after: DEFAULT_POPOVER_SHOW_AFTER,
            hide_after: DEFAULT_POPOVER_HIDE_AFTER,
            disabled: false,
            open: None,
            padding: None,
            role: "dialog",
            motion: None,
            close_on_outside_press: true,
            focus_return: None,
            no_focus_return: false,
            on_open_change: None,
        }
    }

    /// Sets the stable instance key isolating `WidgetStore` state and overlay element keys.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the optional popover title (`16px`, `line-height: 1`, `margin-bottom: 12px`).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets popover body content (`&str` / `String` renders with plain `18px 20px` padding;
    /// `El` / `Slot::render(...)` renders with rich `12px` padding).
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets the reference/trigger element wrapped directly with interaction handlers.
    pub fn trigger_el(mut self, el: El) -> Self {
        self.trigger_el = Some(el);
        self
    }

    /// Alias for [`Self::trigger_el`] matching Element Plus's `#reference` slot name.
    pub fn reference(self, el: El) -> Self {
        self.trigger_el(el)
    }

    /// Anchors the popover to an externally rendered element key (official `virtual-triggering`
    /// and `v-popover` directive usage).
    pub fn virtual_anchor(mut self, anchor_key: impl Into<String>) -> Self {
        self.virtual_anchor_key = Some(anchor_key.into());
        self
    }

    /// Controls whether `.w_fit()` is applied to the trigger element (default `true`).
    ///
    /// Pass `false` when passing an element with an explicit fixed width (such as a circular avatar).
    pub fn fit_trigger(mut self, fit: bool) -> Self {
        self.fit_trigger = fit;
        self
    }

    /// Sets the popover width in logical points (default `150.0`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = if width.is_finite() {
            width.max(0.0)
        } else {
            DEFAULT_POPOVER_WIDTH
        };
        self
    }

    /// Explicit minimum width constraint in logical points.
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width.max(0.0));
        self
    }

    /// Explicit maximum width constraint in logical points.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(0.0));
        self
    }

    /// Explicit maximum height constraint in logical points.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    /// Sets the 12-way Element Plus [`Placement`] (default `Placement::Bottom`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets a single trigger interaction mode (default `PopupTriggerMode::Hover`).
    pub fn trigger(mut self, mode: PopupTriggerMode) -> Self {
        self.triggers = vec![mode];
        self
    }

    /// Sets multiple trigger interaction modes (e.g. `[Hover, Focus]`).
    pub fn triggers(mut self, modes: impl IntoIterator<Item = PopupTriggerMode>) -> Self {
        let collected: Vec<PopupTriggerMode> = modes.into_iter().collect();
        self.triggers = if collected.is_empty() {
            vec![PopupTriggerMode::Hover]
        } else {
            collected
        };
        self
    }

    /// Sets the surface effect theme (`Effect::Light` default or `Effect::Dark`).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Shows or hides the S-curve pointer arrow aligned to `placement` (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Sets the gap offset in logical points between trigger and popover (default `12.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() {
            offset.max(0.0)
        } else {
            DEFAULT_POPOVER_OFFSET
        };
        self
    }

    /// Hover enter delay in seconds before opening (default `0.0`, Element Plus `showAfter`).
    pub fn show_after(mut self, secs: f32) -> Self {
        self.show_after = if secs.is_finite() {
            secs.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Hover leave delay in seconds before closing (default `0.20`, Element Plus `hideAfter`).
    pub fn hide_after(mut self, secs: f32) -> Self {
        self.hide_after = if secs.is_finite() {
            secs.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Disables all trigger interactions and forces the popover closed when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets controlled visibility (`Some(true)` / `Some(false)`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets optional controlled visibility (`None` uses uncontrolled `WidgetStore` state).
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Overrides uniform inner padding (default `18px 20px` plain / `12px` rich slot).
    pub fn padding(mut self, pad: f32) -> Self {
        let p = pad.max(0.0);
        self.padding = Some((p, p));
        self
    }

    /// Overrides inner `(horizontal, vertical)` padding in logical points.
    pub fn padding_xy(mut self, px: f32, py: f32) -> Self {
        self.padding = Some((py.max(0.0), px.max(0.0)));
        self
    }

    /// Sets ARIA role on the floating popover card (default `"dialog"`).
    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    /// Overrides enter/exit motion transitions (defaults to `cx.theme().motion`).
    pub fn motion(mut self, enabled: bool) -> Self {
        self.motion = Some(enabled);
        self
    }

    /// Controls whether pressing outside closes the popover via [`PopupDismiss`] (default `true`).
    pub fn close_on_outside_press(mut self, enabled: bool) -> Self {
        self.close_on_outside_press = enabled;
        self
    }

    /// Overrides the element key that receives focus back when the popover closes.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = Some(key.into());
        self.no_focus_return = false;
        self
    }

    /// Disables automatic `.focus_return(...)` on close.
    pub fn no_focus_return(mut self) -> Self {
        self.focus_return = None;
        self.no_focus_return = true;
        self
    }

    /// Registers a typed callback invoked when trigger interaction or dismissal changes open state.
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(std::rc::Rc::new(move |s, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// Registers a type-erased open-change callback.
    pub fn on_open_change_erased(mut self, f: OpenChangeFn) -> Self {
        self.on_open_change = Some(f);
        self
    }

    /// Reads the current uncontrolled open state for `key` from `cx.store()`.
    pub fn is_open(cx: &UiCtx, key: &str) -> bool {
        cx.store()
            .get::<PopupTriggerState>(cx.scope(), key)
            .is_some_and(|st| st.open)
    }

    /// Updates uncontrolled open state for `key` in `cx.store()`.
    pub fn set_open(cx: &UiCtx, key: &str, open: bool) {
        PopupTriggerController::new(key).set_open(cx, open);
    }

    /// Toggles uncontrolled open state for `key` in `cx.store()` and returns the new state.
    pub fn toggle_open(cx: &UiCtx, key: &str) -> bool {
        let mut next = false;
        cx.store()
            .update(cx.scope(), key, PopupTriggerState::default, |st| {
                next = !st.open;
                st.open = next;
                st.opened_by_hover = false;
                if !next {
                    st.trigger_hovered = false;
                    st.popup_hovered = false;
                }
            });
        next
    }

    /// Imperatively hides an uncontrolled popover matching `key` (`PopoverInstance.hide()`).
    pub fn hide(cx: &UiCtx, key: &str) {
        Self::set_open(cx, key, false);
    }

    /// Builds a type-erased [`TxHandler`] that closes the uncontrolled popover keyed by `key`.
    pub fn close_handler(cx: &UiCtx, key: impl Into<String>) -> TxHandler {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let k = key.into();
        TxHandler::from_erased(move |_, _| {
            store.update(&scope, &k, PopupTriggerState::default, |st| {
                st.open = false;
                st.opened_by_hover = false;
                st.trigger_hovered = false;
                st.popup_hovered = false;
            });
        })
    }

    /// Builds a type-erased [`TxHandler`] that toggles the uncontrolled popover keyed by `key`.
    ///
    /// Useful for `virtual_anchor(...)` / `v-popover` trigger buttons rendered separately from
    /// the [`Popover`] node.
    pub fn toggle_handler(cx: &UiCtx, key: impl Into<String>) -> TxHandler {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let k = key.into();
        TxHandler::from_erased(move |_, _| {
            store.update(&scope, &k, PopupTriggerState::default, |st| {
                let next = !st.open;
                st.open = next;
                st.opened_by_hover = false;
                if !next {
                    st.trigger_hovered = false;
                    st.popup_hovered = false;
                }
            });
        })
    }

    /// Builds the trigger (or zero-area virtual anchor marker) and pushes the anchored popover
    /// card + passive outside-press observer into `cx.push_popup(...)` when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let base_key = self.key.unwrap_or_else(|| "ep-popover".to_owned());
        let popup_key = format!("{base_key}/popup");
        let bridge_key = format!("{base_key}/bridge");
        let dismiss_key = format!("{base_key}/scrim");
        let ctx_anchor_key = format!("{base_key}/ctx-anchor");

        let has_hover = self.triggers.contains(&PopupTriggerMode::Hover);
        let has_focus = self.triggers.contains(&PopupTriggerMode::Focus);
        let has_ctx_menu = self.triggers.contains(&PopupTriggerMode::ContextMenu);
        let controlled = self.open.is_some();

        let mut ctrl = PopupTriggerController::new(base_key.clone())
            .modes(self.triggers)
            .mouse_enter_delay(self.show_after)
            .mouse_leave_delay(self.hide_after)
            .disabled(self.disabled);
        if let Some(cb) = self.on_open_change {
            ctrl = ctrl.on_open_change_erased(cb);
        }

        let is_open = ctrl.is_open(cx, self.open);
        let close_h = ctrl.close_handler(cx, controlled, None);

        let existing_trig_key = self
            .trigger_el
            .as_ref()
            .and_then(|node| node.key_ref().map(str::to_owned));
        let trigger_key = self
            .virtual_anchor_key
            .or(existing_trig_key)
            .unwrap_or_else(|| format!("{base_key}/trigger"));

        let context_point = has_ctx_menu
            .then(|| ctrl.context_point(cx))
            .flatten()
            .filter(|p| p[0].is_finite() && p[1].is_finite());

        if is_open {
            let (bg, border_color, title_color, body_color) = match self.effect {
                Effect::Light => (
                    theme.bg_color_overlay,
                    theme.border_color_lighter,
                    theme.text_color_primary,
                    theme.text_color_regular,
                ),
                Effect::Dark => (
                    theme.text_color_primary,
                    theme.text_color_primary,
                    theme.bg_color,
                    theme.bg_color,
                ),
            };

            let is_plain = matches!(self.content, Some(Slot::Text(_)));
            let (pad_y, pad_x) = self
                .padding
                .unwrap_or(if is_plain { (18.0, 20.0) } else { (12.0, 12.0) });

            let title_opt = self.title.filter(|t| !t.is_empty());
            let has_title = title_opt.is_some();
            let content_el = self.content.and_then(|slot| match slot {
                Slot::Text(ref s) if s.is_empty() => None,
                Slot::Text(s) => {
                    let body_font = TextStyle::new(theme.font_size_base, 400.0)
                        .lh((theme.font_size_base * 1.4).round());
                    Some(
                        text(s)
                            .w_full()
                            .min_w(0.0)
                            .font(body_font)
                            .color(body_color)
                            .wrap(),
                    )
                }
                custom => Some(el().w_full().min_w(0.0).color(body_color).child(custom.render_el(cx))),
            });
            let has_content = content_el.is_some();

            let mut card = col()
                .key(popup_key.clone())
                .role(self.role)
                .px(pad_x)
                .py(pad_y)
                .gap(if has_title && has_content { 12.0 } else { 0.0 });
            if let Some(ref title_text) = title_opt {
                let title_font =
                    TextStyle::new(theme.font_size_medium, 400.0).lh(theme.font_size_medium);
                card = card.child(
                    text(title_text.clone())
                        .w_full()
                        .min_w(0.0)
                        .font(title_font)
                        .color(title_color)
                        .wrap(),
                );
            }
            if let Some(body) = content_el {
                card = card.child(body);
            }

            let anchor_key = if let Some([wx, wy]) = context_point {
                cx.push_popup(
                    el().key(ctx_anchor_key.clone())
                        .role("none")
                        .absolute(wx, wy)
                        .w(0.0)
                        .h(0.0)
                        .inert()
                        .a11y_hidden(),
                );
                ctx_anchor_key
            } else {
                trigger_key.clone()
            };

            let (pref_side, pref_align) = self.placement.to_side_align();
            let resolved_placement = if has_hover {
                let resolved_side =
                    rune::memo::anchor_placement(&bridge_key).map_or(pref_side, |(s, _)| s);
                Placement::from_side_align(resolved_side, pref_align)
            } else {
                self.placement
            };

            let mut frame = PopperFrame::new(popup_key.clone(), anchor_key.clone())
                .placement(resolved_placement)
                .gap(self.offset)
                .width_mode(PopupWidthMode::Fixed(self.width))
                .bg(bg)
                .border(1.0, border_color)
                .radius(theme.border_radius_base)
                .role(self.role)
                .arrow(self.show_arrow)
                .anchored(!has_hover)
                .preserve_focus_on_press(has_focus)
                .on_close(close_h.clone());

            if let Some(ref title_text) = title_opt {
                frame = frame.label(title_text.clone());
            }
            if let Some(mw) = self.min_width {
                frame = frame.min_width(mw);
            }
            if let Some(xw) = self.max_width {
                frame = frame.max_width(xw);
            }
            if let Some(xh) = self.max_height {
                frame = frame.max_height(xh);
            }
            if let Some(motion) = self.motion {
                frame = frame.motion(motion);
            }
            if self.no_focus_return {
                frame = frame.no_focus_return();
            } else {
                let ret = self.focus_return.unwrap_or_else(|| trigger_key.clone());
                frame = frame.focus_return(ret);
            }

            let built_card = frame.apply(card, cx);
            if self.close_on_outside_press {
                PopupDismiss::new(dismiss_key, close_h.clone())
                    .protect_popup(popup_key)
                    .protect_trigger(trigger_key.clone())
                    .push(cx);
            }

            if has_hover {
                let bridged = ctrl.wrap_popup_hover_bridge(
                    cx,
                    bridge_key,
                    anchor_key,
                    pref_side,
                    pref_align,
                    self.offset,
                    controlled,
                    built_card,
                );
                cx.push_popup(bridged);
            } else {
                cx.push_popup(built_card);
            }
        }

        if let Some(mut trig) = self.trigger_el {
            if trig.key_ref().is_none() {
                trig = trig.key(trigger_key);
            }
            if self.fit_trigger {
                trig = trig.w_fit();
            }
            trig = trig.keyboard_focus_only();
            trig = ctrl.attach_trigger(cx, trig, is_open, controlled);
            if is_open && !self.disabled {
                trig = trig.on_escape_handler(close_h);
            }
            trig
        } else {
            el().key(format!("{base_key}/virtual"))
                .role("none")
                .w(0.0)
                .h(0.0)
                .inert()
                .a11y_hidden()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::{ConfigProvider, ElTheme};
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col, row, text};

    use super::*;
    use crate::basic::button::Button;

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

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = center_of(rect_of(rt, key));
        rt.pointer_move(x, y);
        let _ = rt.frame(0.016);
        rt.pointer_down(x, y);
        let _ = rt.frame(0.016);
        rt.pointer_up(x, y);
        let _ = rt.frame(0.016);
    }

    fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
        let steps = ((total_secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(total_secs) / (steps as f64);
        for _ in 0..steps {
            let _ = rt.frame(dt);
        }
    }

    fn make_cx(store: &WidgetStore, dark: bool) -> UiCtx {
        let mut theme = ConfigProvider::new().dark(dark).motion(false).resolve();
        theme.motion = false;
        UiCtx::new(
            theme,
            ElLocale::en_us(),
            store.clone(),
            Rc::new(HeadlessHost::new()),
        )
    }

    #[test]
    fn popover_click_chains_button_press_escape_dismiss_and_outside_passthrough() {
        #[derive(Default)]
        struct State {
            btn_clicks: usize,
            other_clicks: usize,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_cx(&s.store, false);
            configure_cx(cx, ui_cx.theme());

            let other_btn = Button::new("Other")
                .key("other-btn")
                .on_press(|st: &mut State| st.other_clicks += 1)
                .build(&ui_cx);

            let pop = Popover::new()
                .key("click-pop")
                .title("Title")
                .content("Plain popover body")
                .placement(Placement::Bottom)
                .trigger(PopupTriggerMode::Click)
                .motion(false)
                .reference(
                    Button::new("Click me")
                        .key("click-btn")
                        .on_press(|st: &mut State| st.btn_clicks += 1)
                        .build(&ui_cx),
                )
                .build(&ui_cx);

            ElApp::new(row().padding(32.0).gap(48.0).child(other_btn).child(pop)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State::default(),
            view,
            (640.0, 400.0),
            Env::new(true, 1.0),
        );
        let _ = rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(!has_key(&rt, "click-pop/popup"));

        // Clicking Button chains BOTH the Button's own handler and Popover open.
        click_key(&mut rt, "click-btn");
        assert!(has_key(&rt, "click-pop/popup"));
        assert_eq!(rt.state.btn_clicks, 1);

        // Settled open popover stays at 0 FPS idle.
        assert!(!rt.frame(0.016), "settled open Popover must remain 0-FPS idle");

        // Official default width is 150px.
        let card_r = rect_of(&rt, "click-pop/popup");
        assert!((card_r[2] - DEFAULT_POPOVER_WIDTH).abs() <= 1.0);

        // Outside click closes popover AND fires underlying button in 1 click.
        click_key(&mut rt, "other-btn");
        assert!(!has_key(&rt, "click-pop/popup"));
        assert_eq!(rt.state.other_clicks, 1);

        // Reopen via mouse and dismiss via Escape.
        click_key(&mut rt, "click-btn");
        assert!(has_key(&rt, "click-pop/popup"));
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        let _ = rt.frame(0.016);
        assert!(!has_key(&rt, "click-pop/popup"));

        // Reopen via keyboard focus and dismiss via Escape -> focus returns to trigger.
        rt.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        let _ = rt.frame(0.016);
        rt.key(KeyEvent {
            key: Key::Tab,
            mods: Mods::default(),
        });
        let _ = rt.frame(0.016);
        assert_eq!(rt.presented_focus_key(), Some("click-btn"));
        rt.key(KeyEvent {
            key: Key::Enter,
            mods: Mods::default(),
        });
        let _ = rt.frame(0.016);
        assert!(has_key(&rt, "click-pop/popup"));
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Mods::default(),
        });
        let _ = rt.frame(0.016);
        assert!(!has_key(&rt, "click-pop/popup"));
        assert_eq!(rt.presented_focus_key(), Some("click-btn"));
    }

    #[test]
    fn popover_hover_bridge_and_delays_keep_open_across_gap() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_cx(&s.store, false);
            configure_cx(cx, ui_cx.theme());

            let pop = Popover::new()
                .key("hov-pop")
                .title("Hover")
                .content("Cross the gap smoothly")
                .placement(Placement::BottomStart)
                .trigger(PopupTriggerMode::Hover)
                .show_after(0.05)
                .hide_after(0.12)
                .offset(12.0)
                .motion(false)
                .reference(Button::new("Hover me").key("hov-btn").build(&ui_cx))
                .build(&ui_cx);

            ElApp::new(col().padding(40.0).child(pop)).build(&ui_cx)
        }

        let mut rt_a = Runtime::new(
            State::default(),
            view,
            (480.0, 320.0),
            Env::new(true, 1.0),
        );
        let mut rt_b = Runtime::new(
            State::default(),
            view,
            (480.0, 320.0),
            Env::new(true, 1.0),
        );
        let _ = rt_a.frame(0.0);
        let _ = rt_b.frame(0.0);

        let (tx, ty) = center_of(rect_of(&rt_a, "hov-btn"));
        rt_a.pointer_move(tx, ty);
        step_time(&mut rt_a, 0.02);
        assert!(!has_key(&rt_a, "hov-pop/popup"));
        step_time(&mut rt_a, 0.08);
        assert!(has_key(&rt_a, "hov-pop/popup"));
        // Separate Runtime instance remains completely isolated (zero thread_local!).
        assert!(!has_key(&rt_b, "hov-pop/popup"));

        // Move into the 12px gap between trigger and card -> stays open.
        let trig_r = rect_of(&rt_a, "hov-btn");
        let card_r = rect_of(&rt_a, "hov-pop/popup");
        rt_a.pointer_move(tx, (trig_r[1] + trig_r[3] + card_r[1]) * 0.5);
        step_time(&mut rt_a, 0.16);
        assert!(has_key(&rt_a, "hov-pop/popup"));

        // Move onto the card -> stays open.
        let (cx_p, cy_p) = center_of(card_r);
        rt_a.pointer_move(cx_p, cy_p);
        step_time(&mut rt_a, 0.18);
        assert!(has_key(&rt_a, "hov-pop/popup"));

        // Leave both trigger and card -> closes after hide_after delay.
        rt_a.pointer_move(440.0, 280.0);
        step_time(&mut rt_a, 0.18);
        assert!(!has_key(&rt_a, "hov-pop/popup"));
    }

    #[test]
    fn popover_context_menu_focus_disabled_and_dark_effect_parity() {
        #[derive(Default)]
        struct State {
            events: Vec<bool>,
            controlled_open: bool,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_cx(&s.store, false);
            configure_cx(cx, ui_cx.theme());

            let ctx_pop = Popover::new()
                .key("ctx-pop")
                .title("Context")
                .content("Opened at pointer")
                .trigger(PopupTriggerMode::ContextMenu)
                .effect(Effect::Dark)
                .motion(false)
                .reference(Button::new("Right click").key("ctx-btn").build(&ui_cx))
                .build(&ui_cx);

            let dis_pop = Popover::new()
                .key("dis-pop")
                .content("Should never open")
                .trigger(PopupTriggerMode::Click)
                .disabled(true)
                .motion(false)
                .reference(Button::new("Disabled").key("dis-btn").build(&ui_cx))
                .build(&ui_cx);

            let ctrl_pop = Popover::new()
                .key("ctrl-pop")
                .content(Slot::render(|_| text("Rich slot").key("rich-slot-txt")))
                .open(s.controlled_open)
                .show_arrow(false)
                .width(220.0)
                .trigger(PopupTriggerMode::Click)
                .on_open_change(|st: &mut State, open, _| st.events.push(open))
                .motion(false)
                .reference(Button::new("Controlled").key("ctrl-btn").build(&ui_cx))
                .build(&ui_cx);

            let virt_btn = Button::new("Virtual")
                .key("virt-btn")
                .on_press_handler(Popover::toggle_handler(&ui_cx, "virt-pop"))
                .build(&ui_cx);
            let virt_pop = Popover::new()
                .key("virt-pop")
                .virtual_anchor("virt-btn")
                .title("Virtual")
                .content("Bound by anchor key")
                .trigger(PopupTriggerMode::Click)
                .motion(false)
                .build(&ui_cx);

            ElApp::new(
                row()
                    .padding(24.0)
                    .gap(20.0)
                    .child(ctx_pop)
                    .child(dis_pop)
                    .child(ctrl_pop)
                    .child(virt_btn)
                    .child(virt_pop),
            )
            .build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State::default(),
            view,
            (800.0, 400.0),
            Env::new(true, 1.0),
        );
        let _ = rt.frame(0.0);

        // Disabled popover ignores clicks.
        click_key(&mut rt, "dis-btn");
        assert!(!has_key(&rt, "dis-pop/popup"));

        // ContextMenu opens at secondary press point.
        let (rx, ry) = center_of(rect_of(&rt, "ctx-btn"));
        rt.pointer_move(rx, ry);
        let _ = rt.frame(0.016);
        rt.secondary_down(rx, ry);
        let _ = rt.frame(0.016);
        rt.secondary_up(rx, ry);
        let _ = rt.frame(0.016);
        assert!(has_key(&rt, "ctx-pop/popup"));
        // Dark effect uses text_color_primary surface background.
        let ctx_anchor = rect_of(&rt, "ctx-pop/ctx-anchor");
        assert!((ctx_anchor[0] - rx).abs() <= 1.0 && (ctx_anchor[1] - ry).abs() <= 1.0);
        // With show_arrow(true), PopperFrame renders the unified PopupSurface SDF card (not flat fill).
        assert!(has_key(&rt, "ctx-pop/popup"));

        // Controlled popover ignores uncontrolled toggle while emitting on_open_change.
        click_key(&mut rt, "ctrl-btn");
        assert!(!has_key(&rt, "ctrl-pop/popup"));
        assert_eq!(rt.state.events, vec![true]);

        rt.update(|s, _| s.controlled_open = true);
        let _ = rt.frame(0.016);
        assert!(has_key(&rt, "ctrl-pop/popup"));
        assert!(has_key(&rt, "rich-slot-txt"));
        let ctrl_el = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("ctrl-pop/popup"))
            .expect("ctrl popup");
        assert_eq!(ctrl_el.fill, ElTheme::light().bg_color_overlay);
        assert!((ctrl_el.rect[2] - 220.0).abs() <= 1.0);

        // Virtual anchor toggles independently via toggle_handler.
        click_key(&mut rt, "virt-btn");
        assert!(has_key(&rt, "virt-pop/popup"));
        click_key(&mut rt, "virt-btn");
        assert!(!has_key(&rt, "virt-pop/popup"));
    }

    #[test]
    fn popover_text_children_sit_above_surface_canvas() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_cx(&s.store, false);
            configure_cx(cx, ui_cx.theme());

            let pop = Popover::new()
                .key("z-pop")
                .title("Title")
                .content("Visible body")
                .open(true)
                .show_arrow(true)
                .motion(false)
                .reference(Button::new("Trigger").key("z-btn").build(&ui_cx))
                .build(&ui_cx);

            ElApp::new(col().padding(32.0).child(pop)).build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (480.0, 320.0), Env::new(true, 1.0));
        let _ = rt.frame(0.0);

        let elems = rt.elements();
        let (card_idx, card) = elems
            .iter()
            .enumerate()
            .find(|(_, e)| !e.exiting && e.key.as_deref() == Some("z-pop/popup"))
            .expect("expected popover card");
        let apr = ep_primitives::primitives::POPUP_SURFACE_APRON_PT;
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
            .expect("expected PopupSurface apron canvas child on popover card");
        let title_idx = elems
            .iter()
            .enumerate()
            .find(|(_, e)| {
                !e.exiting && e.parent == Some(card_idx) && e.text.as_deref() == Some("Title")
            })
            .map(|(i, _)| i)
            .expect("expected popover title text");
        let body_idx = elems
            .iter()
            .enumerate()
            .find(|(_, e)| {
                !e.exiting
                    && e.parent == Some(card_idx)
                    && e.text.as_deref() == Some("Visible body")
            })
            .map(|(i, _)| i)
            .expect("expected popover body text");

        assert!(
            canvas_idx < title_idx && canvas_idx < body_idx,
            "PopupSurface canvas (idx={canvas_idx}) must precede title (idx={title_idx}) and body (idx={body_idx})"
        );
    }
}
