//! Element Plus `2.14.10` `Popconfirm` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/popconfirm/` and
//! `.ref/element-plus/packages/theme-chalk/src/popconfirm.scss`.
//!
//! Built strictly on `ep_primitives::primitives::{PopperFrame, PopupDismiss, PopupTriggerController}`
//! (`PopperFrame::arrow(true)` renders the unified tangent-continuous S-curve `PopupSurface` arrow
//! matching `PopupArrow` with zero neck seam and automatic side flipping) and
//! `crate::basic::button::{Button, ButtonType}`.

use std::rc::Rc;

use rune::{Color, El, Tx, TxHandler, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons;
use ep_primitives::primitives::{
    IconSource, OpenChangeFn, PartModifiers, PopperFrame, PopupDismiss, PopupTriggerController,
    PopupTriggerMode, PopupWidthMode, Slot,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement, hex};

use crate::basic::button::{Button, ButtonType};

/// Official Element Plus `Popconfirm` default width (`150px`, matching `popconfirm.ts`).
pub const POPCONFIRM_DEFAULT_WIDTH: f32 = 150.0;

/// Official Element Plus `Popconfirm` default popper offset (`12px`, matching `popper/src/content.ts`).
pub const POPCONFIRM_DEFAULT_OFFSET: f32 = 12.0;

/// Official Element Plus `Popconfirm` default icon color (`#f90`, matching `popconfirm.ts`).
pub const POPCONFIRM_DEFAULT_ICON_COLOR: u32 = 0xFF9900;

/// Official Element Plus popover inner padding (`12px`, matching `$popover-padding`).
const POPCONFIRM_PADDING: f32 = 12.0;

/// Official Element Plus `.el-popconfirm__action` top spacing (`8px`).
const POPCONFIRM_ACTION_MARGIN_TOP: f32 = 8.0;

/// Official Element Plus `.el-popconfirm__icon` right spacing (`5px`).
const POPCONFIRM_ICON_GAP: f32 = 5.0;

/// Spacing between the Cancel and Confirm action buttons.
const POPCONFIRM_ACTION_GAP: f32 = 8.0;

/// Official Element Plus `el-icon` default size inside `.el-popover` (`14px`).
const POPCONFIRM_ICON_SIZE: f32 = 14.0;

/// Custom actions slot renderer receiving `(&UiCtx, confirm_handler, cancel_handler)`,
/// mirroring Element Plus `#actions="{ confirm, cancel }"`.
pub type PopconfirmActionsFn = Rc<dyn Fn(&UiCtx, TxHandler, TxHandler) -> El>;

/// Semantic sub-parts of [`Popconfirm`] customizable via [`PartModifiers<PopconfirmPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PopconfirmPart {
    Root,
    Trigger,
    Popup,
    Main,
    Icon,
    Title,
    Actions,
}

/// Element Plus `2.14.10` `Popconfirm` builder (`<el-popconfirm>`).
pub struct Popconfirm {
    key: String,
    title: Option<String>,
    confirm_button_text: Option<String>,
    cancel_button_text: Option<String>,
    confirm_button_type: ButtonType,
    confirm_button_text_style: bool,
    cancel_button_type: ButtonType,
    cancel_button_text_style: bool,
    icon: Option<IconSource>,
    icon_color: Option<Color>,
    hide_icon: bool,
    width: f32,
    placement: Placement,
    effect: Effect,
    show_arrow: bool,
    offset: f32,
    disabled: bool,
    open: Option<bool>,
    on_open_change: Option<OpenChangeFn>,
    on_confirm: Vec<TxHandler>,
    on_cancel: Vec<TxHandler>,
    reference: Option<Slot>,
    actions: Option<PopconfirmActionsFn>,
    parts: PartModifiers<PopconfirmPart>,
}

impl Popconfirm {
    /// Creates a new `Popconfirm` keyed by `key` with official Element Plus `2.14.10` defaults.
    ///
    /// Default confirm/cancel button copy stays `None` and is lazily resolved from
    /// `cx.locale().popconfirm` inside [`Self::build`].
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: None,
            confirm_button_text: None,
            cancel_button_text: None,
            confirm_button_type: ButtonType::Primary,
            confirm_button_text_style: false,
            cancel_button_type: ButtonType::Default,
            cancel_button_text_style: true,
            icon: Some((&core_icons::QUESTION_FILLED).into()),
            icon_color: None,
            hide_icon: false,
            width: POPCONFIRM_DEFAULT_WIDTH,
            placement: Placement::Bottom,
            effect: Effect::Light,
            show_arrow: true,
            offset: POPCONFIRM_DEFAULT_OFFSET,
            disabled: false,
            open: None,
            on_open_change: None,
            on_confirm: Vec::new(),
            on_cancel: Vec::new(),
            reference: None,
            actions: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the confirmation title text displayed inside `.el-popconfirm__main`.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Overrides the confirm button label (defaults lazily to `cx.locale().popconfirm.confirm_button_text`).
    pub fn confirm_button_text(mut self, text: impl Into<String>) -> Self {
        self.confirm_button_text = Some(text.into());
        self
    }

    /// Overrides the cancel button label (defaults lazily to `cx.locale().popconfirm.cancel_button_text`).
    pub fn cancel_button_text(mut self, text: impl Into<String>) -> Self {
        self.cancel_button_text = Some(text.into());
        self
    }

    /// Sets the confirm button semantic [`ButtonType`] (default [`ButtonType::Primary`]).
    pub fn confirm_button_type(mut self, ty: ButtonType) -> Self {
        self.confirm_button_type = ty;
        self.confirm_button_text_style = false;
        self
    }

    /// Renders the confirm button in Element Plus `text` style (equivalent to `confirmButtonType="text"`).
    pub fn confirm_button_text_style(mut self, text_style: bool) -> Self {
        self.confirm_button_text_style = text_style;
        self
    }

    /// Sets the cancel button semantic [`ButtonType`] (switches away from default `text` style).
    pub fn cancel_button_type(mut self, ty: ButtonType) -> Self {
        self.cancel_button_type = ty;
        self.cancel_button_text_style = false;
        self
    }

    /// Renders the cancel button in Element Plus `text` style (default `true`, matching `cancelButtonType="text"`).
    pub fn cancel_button_text_style(mut self, text_style: bool) -> Self {
        self.cancel_button_text_style = text_style;
        self
    }

    /// Overrides the leading status icon (defaults to official `QUESTION_FILLED`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Overrides the leading icon color (defaults to `#f90`).
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Hides the leading icon when `true` (default `false`).
    pub fn hide_icon(mut self, hide: bool) -> Self {
        self.hide_icon = hide;
        self
    }

    /// Sets the popconfirm width in logical points (min `150.0`, default `150.0`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = if width.is_finite() {
            width.max(POPCONFIRM_DEFAULT_WIDTH)
        } else {
            POPCONFIRM_DEFAULT_WIDTH
        };
        self
    }

    /// Sets the 12-way Element Plus [`Placement`] (default [`Placement::Bottom`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the popper surface theme (`Light` default or `Dark`, matching EP 2.11.2+ `effect`).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Controls whether the unified S-curve pointer arrow is displayed (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Sets the gap offset in logical points between trigger and popper card (default `12.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() {
            offset.max(0.0)
        } else {
            POPCONFIRM_DEFAULT_OFFSET
        };
        self
    }

    /// Disables trigger interaction and suppresses popup rendering when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controlled visibility flag (`None` uses uncontrolled `WidgetStore` state).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Registers a typed callback invoked when trigger/dismiss interaction requests an open-state change.
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s, next, tx| {
            f(s.downcast::<S>(), next, tx);
        }));
        self
    }

    /// Registers a state-erased callback invoked when open state changes.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, next, tx| f(next, tx)));
        self
    }

    /// Registers a typed handler fired when the confirm button is clicked (before closing).
    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_confirm.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler fired on confirm (before closing).
    pub fn on_confirm_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_confirm.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler fired on confirm (before closing).
    pub fn on_confirm_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_confirm.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] fired on confirm (before closing).
    pub fn on_confirm_handler(mut self, handler: TxHandler) -> Self {
        self.on_confirm.push(handler);
        self
    }

    /// Registers a typed handler fired when the cancel button is clicked (before closing).
    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_cancel.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler fired on cancel (before closing).
    pub fn on_cancel_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_cancel.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler fired on cancel (before closing).
    pub fn on_cancel_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_cancel.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] fired on cancel (before closing).
    pub fn on_cancel_handler(mut self, handler: TxHandler) -> Self {
        self.on_cancel.push(handler);
        self
    }

    /// Sets the reference trigger slot (plain text builds a default [`Button`]; custom [`El`]
    /// attaches trigger toggling directly so nested buttons never swallow presses).
    pub fn reference(mut self, reference: impl Into<Slot>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Replaces the default footer action buttons with a custom `#actions="{ confirm, cancel }"` slot.
    pub fn actions(mut self, f: impl Fn(&UiCtx, TxHandler, TxHandler) -> El + 'static) -> Self {
        self.actions = Some(Rc::new(f));
        self
    }

    /// Attaches a [`PartModifiers<PopconfirmPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<PopconfirmPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`PopconfirmPart`].
    pub fn map_part(
        mut self,
        part: PopconfirmPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the trigger element and pushes the anchored popconfirm overlay into `cx` when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let default_trigger_key = format!("{}/trigger", self.key);
        let popup_key = format!("{}/popup", self.key);
        let scrim_key = format!("{}/scrim", self.key);
        let controlled_open = self.open.is_some();

        let mut ctrl = PopupTriggerController::new(&self.key)
            .mode(PopupTriggerMode::Click)
            .disabled(self.disabled);
        if let Some(cb) = self.on_open_change {
            ctrl = ctrl.on_open_change_erased(cb);
        }
        let is_open = ctrl.is_open(cx, self.open);
        let close_handler = ctrl.close_handler(cx, controlled_open, None);

        let mut trigger_el = match self.reference {
            Some(Slot::Text(label)) => Button::new(label)
                .key(default_trigger_key.clone())
                .disabled(self.disabled)
                .build(cx),
            Some(slot) => slot.render_el(cx),
            None => Button::new(cx.locale().popconfirm.confirm_button_text.clone())
                .key(default_trigger_key.clone())
                .disabled(self.disabled)
                .build(cx),
        };

        let anchor_key = match trigger_el.key_ref() {
            Some(k) => k.to_owned(),
            None => {
                trigger_el = trigger_el.key(default_trigger_key.clone());
                default_trigger_key
            }
        };

        trigger_el = trigger_el.w_fit();
        trigger_el = ctrl.attach_trigger(cx, trigger_el, is_open, controlled_open);
        if is_open && !self.disabled {
            trigger_el = trigger_el.on_escape_handler(close_handler.clone());
        }
        let trigger_el = self
            .parts
            .apply_part(PopconfirmPart::Trigger, trigger_el, theme);

        if is_open {
            PopupDismiss::new(scrim_key, close_handler.clone())
                .protect_popup(&popup_key)
                .protect_trigger(&anchor_key)
                .push(cx);

            let confirm_handlers = self.on_confirm;
            let close_for_confirm = close_handler.clone();
            let confirm_handler = TxHandler::from_erased(move |mut s, tx| {
                for h in &confirm_handlers {
                    h.call(s.reborrow(), tx);
                }
                close_for_confirm.call(s, tx);
            });

            let cancel_handlers = self.on_cancel;
            let close_for_cancel = close_handler.clone();
            let cancel_handler = TxHandler::from_erased(move |mut s, tx| {
                for h in &cancel_handlers {
                    h.call(s.reborrow(), tx);
                }
                close_for_cancel.call(s, tx);
            });

            let title_color = match self.effect {
                Effect::Light => theme.text_color_regular,
                Effect::Dark => theme.bg_color,
            };

            let mut main_row = row()
                .key(format!("{}/main", self.key))
                .w_full()
                .min_w(0.0)
                .center_y()
                .gap(POPCONFIRM_ICON_GAP);

            if !self.hide_icon
                && let Some(icon_src) = self.icon
            {
                let ic_color = self
                    .icon_color
                    .unwrap_or_else(|| hex(POPCONFIRM_DEFAULT_ICON_COLOR));
                let ic_el = row()
                    .w_fit()
                    .shrink_by(0.0)
                    .center_y()
                    .child(icon_src.render(cx, POPCONFIRM_ICON_SIZE, ic_color));
                main_row = main_row.child(self.parts.apply_part(PopconfirmPart::Icon, ic_el, theme));
            }

            let aria_label = self.title.clone();
            if let Some(title_text) = self.title {
                let title_el = text(title_text)
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_base().lh(theme.font_size_base * 1.4))
                    .color(title_color)
                    .wrap();
                main_row = main_row.child(self.parts.apply_part(
                    PopconfirmPart::Title,
                    title_el,
                    theme,
                ));
            }
            let main_row = self.parts.apply_part(PopconfirmPart::Main, main_row, theme);

            let actions_el = if let Some(render_actions) = self.actions {
                render_actions(cx, confirm_handler, cancel_handler)
            } else {
                let cancel_label = self
                    .cancel_button_text
                    .unwrap_or_else(|| cx.locale().popconfirm.cancel_button_text.clone());
                let confirm_label = self
                    .confirm_button_text
                    .unwrap_or_else(|| cx.locale().popconfirm.confirm_button_text.clone());

                let mut cancel_btn = Button::new(cancel_label)
                    .key(format!("{}/cancel", self.key))
                    .size(ComponentSize::Small)
                    .on_press_handler(cancel_handler);
                cancel_btn = if self.cancel_button_text_style {
                    cancel_btn.text(true)
                } else {
                    cancel_btn.button_type(self.cancel_button_type)
                };

                let mut confirm_btn = Button::new(confirm_label)
                    .key(format!("{}/confirm", self.key))
                    .size(ComponentSize::Small)
                    .on_press_handler(confirm_handler);
                confirm_btn = if self.confirm_button_text_style {
                    confirm_btn.text(true)
                } else {
                    confirm_btn.button_type(self.confirm_button_type)
                };

                row()
                    .key(format!("{}/action", self.key))
                    .w_full()
                    .justify_end()
                    .center_y()
                    .gap(POPCONFIRM_ACTION_GAP)
                    .child(cancel_btn.build(cx))
                    .child(confirm_btn.build(cx))
            };
            let actions_el = self
                .parts
                .apply_part(PopconfirmPart::Actions, actions_el, theme);

            let mut frame = PopperFrame::new(&popup_key, &anchor_key)
                .placement(self.placement)
                .gap(self.offset)
                .width_mode(PopupWidthMode::Fixed(self.width))
                .min_width(POPCONFIRM_DEFAULT_WIDTH)
                .padding(POPCONFIRM_PADDING)
                .child_gap(POPCONFIRM_ACTION_MARGIN_TOP)
                .role("dialog")
                .arrow(self.show_arrow)
                .swallow_press(true)
                .focus_return(&anchor_key)
                .on_close(close_handler)
                .child(main_row)
                .child(actions_el);

            if self.effect == Effect::Dark {
                frame = frame
                    .bg(theme.text_color_primary)
                    .border(1.0, theme.text_color_primary);
            }
            if let Some(lbl) = aria_label {
                frame = frame.label(lbl);
            }
            let popup_el = self
                .parts
                .apply_part(PopconfirmPart::Popup, frame.build(cx), theme);
            cx.push_popup(popup_el);
        }

        let root = self
            .parts
            .apply_part(PopconfirmPart::Root, trigger_el, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Key, col, row};

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    #[derive(Default)]
    struct TestState {
        confirms: usize,
        cancels: usize,
        open_log: Vec<bool>,
        outside_clicks: usize,
        unlocked: bool,
    }

    fn has_live_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.runtime()
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn has_live_text<S: 'static>(h: &RuneTestHarness<S>, needle: &str) -> bool {
        h.runtime()
            .elements()
            .into_iter()
            .any(|e| !e.exiting && e.text.as_deref() == Some(needle))
    }

    fn static_theme_config() -> ThemeConfig {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        cfg
    }

    #[test]
    fn popconfirm_click_confirm_cancel_and_zero_fps_idle() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |_, ui| {
                let btn = Button::new("Delete").build(ui);
                let outside = Button::new("Outside")
                    .key("outside-btn")
                    .on_press(|s: &mut TestState| s.outside_clicks += 1)
                    .build(ui);
                row()
                    .padding(24.0)
                    .gap(24.0)
                    .child(
                        Popconfirm::new("pc-basic")
                            .title("Are you sure to delete this?")
                            .reference(btn)
                            .on_open_change(|s: &mut TestState, next, _| s.open_log.push(next))
                            .on_confirm(|s: &mut TestState| s.confirms += 1)
                            .on_cancel(|s: &mut TestState| s.cancels += 1)
                            .build(ui),
                    )
                    .child(outside)
            },
            (640.0, 320.0),
            static_theme_config(),
            ElLocale::en_us(),
        );

        assert!(!has_live_key(&h, "pc-basic/popup"));
        assert!(!h.runtime().animating());
        h.assert_no_duplicate_keys();

        // Open by clicking trigger button directly.
        h.click_key("pc-basic/trigger");
        assert!(has_live_key(&h, "pc-basic/popup"));
        assert!(has_live_text(&h, "Are you sure to delete this?"));
        assert!(has_live_text(&h, "Yes"));
        assert!(has_live_text(&h, "No"));
        assert!(!h.runtime().animating(), "settled popconfirm must stay 0-FPS idle");
        assert_eq!(h.state().open_log, vec![true]);
        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();

        // Confirm fires callback and closes popconfirm.
        h.click_key("pc-basic/confirm");
        assert!(!has_live_key(&h, "pc-basic/popup"));
        assert_eq!(h.state().confirms, 1);
        assert_eq!(h.state().cancels, 0);
        assert_eq!(h.state().open_log, vec![true, false]);

        // Reopen and cancel.
        h.click_key("pc-basic/trigger");
        assert!(has_live_key(&h, "pc-basic/popup"));
        h.click_key("pc-basic/cancel");
        assert!(!has_live_key(&h, "pc-basic/popup"));
        assert_eq!(h.state().cancels, 1);
        assert_eq!(h.state().open_log, vec![true, false, true, false]);

        // Reopen and click outside -> dismisses and triggers outside button in one click.
        h.click_key("pc-basic/trigger");
        assert!(has_live_key(&h, "pc-basic/popup"));
        h.click_key("outside-btn");
        assert!(!has_live_key(&h, "pc-basic/popup"));
        assert_eq!(h.state().outside_clicks, 1);
    }

    #[test]
    fn popconfirm_escape_dismiss_returns_focus_to_trigger() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |_, ui| {
                col().padding(24.0).child(
                    Popconfirm::new("pc-kb")
                        .title("Confirm action?")
                        .reference("Trigger")
                        .build(ui),
                )
            },
            (480.0, 280.0),
            static_theme_config(),
            ElLocale::en_us(),
        );

        // Navigate focus to trigger via Tab and open with Enter.
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        assert!(has_live_key(&h, "pc-kb/popup"));

        // Tab into popup cancel button, then press Escape -> closes & returns focus to trigger.
        h.press_key(Key::Tab);
        h.press_key(Key::Escape);
        assert!(!has_live_key(&h, "pc-kb/popup"));
        h.assert_focus_returned("pc-kb/trigger");
    }

    #[test]
    fn popconfirm_resolves_zh_cn_locale_copy_lazily() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |_, ui| {
                col().padding(24.0).child(
                    Popconfirm::new("pc-zh")
                        .title("确定删除吗？")
                        .reference("删除")
                        .build(ui),
                )
            },
            (480.0, 280.0),
            static_theme_config(),
            ElLocale::zh_cn(),
        );

        h.click_key("pc-zh/trigger");
        assert!(has_live_key(&h, "pc-zh/popup"));
        assert!(has_live_text(&h, "确定"));
        assert!(has_live_text(&h, "取消"));
    }

    #[test]
    fn popconfirm_custom_actions_slot_and_width_min_clamp() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |s, ui| {
                let unlocked = s.unlocked;
                col().padding(24.0).child(
                    Popconfirm::new("pc-custom")
                        .title("Are you sure to delete this?")
                        .width(220.0)
                        .hide_icon(true)
                        .reference("Delete")
                        .on_cancel(|st: &mut TestState| st.unlocked = true)
                        .on_confirm(|st: &mut TestState| st.confirms += 1)
                        .actions(move |cx, confirm, cancel| {
                            row()
                                .w_full()
                                .justify_end()
                                .gap(8.0)
                                .child(
                                    Button::new("No!")
                                        .key("custom-no")
                                        .size(ComponentSize::Small)
                                        .on_press_handler(cancel)
                                        .build(cx),
                                )
                                .child(
                                    Button::new("Yes?")
                                        .key("custom-yes")
                                        .danger()
                                        .size(ComponentSize::Small)
                                        .disabled(!unlocked)
                                        .on_press_handler(confirm)
                                        .build(cx),
                                )
                        })
                        .build(ui),
                )
            },
            (480.0, 320.0),
            static_theme_config(),
            ElLocale::en_us(),
        );

        h.click_key("pc-custom/trigger");
        let popup_rect = h
            .runtime()
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("pc-custom/popup"))
            .expect("popup rect")
            .rect;
        assert!((popup_rect[2] - 220.0).abs() <= 1.0);

        // Disabled Yes? does not fire confirm yet.
        h.click_key("custom-yes");
        assert_eq!(h.state().confirms, 0);
        assert!(has_live_key(&h, "pc-custom/popup"));

        // Clicking No! unlocks Yes? and closes; reopening lets Yes? confirm.
        h.click_key("custom-no");
        assert!(h.state().unlocked);
        assert!(!has_live_key(&h, "pc-custom/popup"));

        h.click_key("pc-custom/trigger");
        h.click_key("custom-yes");
        assert_eq!(h.state().confirms, 1);
        assert!(!has_live_key(&h, "pc-custom/popup"));
    }

    #[test]
    fn popconfirm_respects_trigger_w_fit_and_disabled() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |_, ui| {
                col()
                    .w(400.0)
                    .padding(16.0)
                    .gap(12.0)
                    .child(
                        Popconfirm::new("pc-fit")
                            .title("Delete?")
                            .reference("Go")
                            .build(ui),
                    )
                    .child(
                        Popconfirm::new("pc-dis")
                            .title("Disabled?")
                            .disabled(true)
                            .reference("Off")
                            .build(ui),
                    )
            },
            (480.0, 280.0),
            static_theme_config(),
            ElLocale::en_us(),
        );

        let trig_rect = h
            .runtime()
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some("pc-fit/trigger"))
            .expect("trigger rect")
            .rect;
        assert!(trig_rect[2] < 120.0, "trigger must hug content via .w_fit()");

        h.click_key("pc-dis/trigger");
        assert!(!has_live_key(&h, "pc-dis/popup"));
    }
}
