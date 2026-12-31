//! Element Plus `2.14.10` `Alert` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/alert/` and
//! `.ref/element-plus/packages/theme-chalk/src/alert.scss`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use rune::{Align, Color, El, Icon, TextStyle, TxHandler, col, row};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CIRCLE_CLOSE_FILLED, INFO_FILLED, SUCCESS_FILLED, WARNING_FILLED,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{CloseIconButton, IconSource, MotionPrimitives, Slot};
use ep_tokens::theme::{ElColorRamp, ElTheme};
use ep_tokens::types::Effect;

/// Horizontal padding matching Element Plus `$alert.padding` (`8px 16px`).
const ALERT_PADDING_X: f32 = 16.0;
/// Vertical padding matching Element Plus `$alert.padding` (`8px 16px`).
const ALERT_PADDING_Y: f32 = 8.0;
/// Vertical gap between title and description inside `.el-alert__content` (`gap: 4px`).
const CONTENT_GAP: f32 = 4.0;
/// Single-line icon size (`$alert.icon-size: 16px`).
const ICON_SIZE_NORMAL: f32 = 16.0;
/// Icon size when description is present (`$alert.icon-large-size: 28px`).
const ICON_SIZE_BIG: f32 = 28.0;
/// Gap between single-line icon and content (`margin-right: 8px`).
const ICON_GAP_NORMAL: f32 = 8.0;
/// Gap between large icon and content (`margin-right: 12px`).
const ICON_GAP_BIG: f32 = 12.0;
/// Title/custom-close line-height in logical px (`line-height: 24px`).
const TITLE_LINE_HEIGHT_PX: f32 = 24.0;
/// Description normal line-height multiplier matching browser default (`~20px` at `14px`).
const DESCRIPTION_LINE_HEIGHT_RATIO: f32 = 1.4;
/// Default close icon glyph size (`$alert.close-font-size: 16px`).
const CLOSE_ICON_SIZE: f32 = 16.0;
/// Default close icon button hit box size (centered around the `16px` glyph).
const CLOSE_ICON_BOX_SIZE: f32 = 20.0;
/// Pinned top offset for the `20px` close icon button so the `16px` glyph sits at `top: 12px`.
const CLOSE_ICON_TOP: f32 = 10.0;
/// Pinned right offset for the `20px` close icon button so the `16px` glyph sits at `right: 16px`.
const CLOSE_ICON_RIGHT: f32 = 14.0;
/// Height of a custom text close button (`line-height: 24px`).
const CLOSE_TEXT_HEIGHT: f32 = 24.0;
/// Pinned top offset for a custom text close button (`top: 8px`).
const CLOSE_TEXT_TOP: f32 = 8.0;
/// Pinned right offset for a custom text close button (`right: 16px`).
const CLOSE_TEXT_RIGHT: f32 = 16.0;
/// Right padding reserved when default close icon is visible (`16 + 16 + 8 = 40px`).
const CLOSE_ICON_RESERVE_X: f32 = 40.0;

/// Private wrapper preventing `TypeId` collisions inside [`ep_primitives::store::WidgetStore`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AlertVisible(bool);

/// Semantic alert type matching Element Plus `AlertProps['type']` (`TypeComponentsMap`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertType {
    Primary,
    Success,
    Warning,
    #[default]
    Info,
    Error,
}

impl AlertType {
    /// Canonical Element Plus type keyword (`"primary"`, `"success"`, `"warning"`, `"info"`, `"error"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Error => "error",
        }
    }

    /// Official Element Plus default icon for this type from `TypeComponentsMap`.
    pub fn default_icon(self) -> &'static Icon {
        match self {
            Self::Primary | Self::Info => &INFO_FILLED,
            Self::Success => &SUCCESS_FILLED,
            Self::Warning => &WARNING_FILLED,
            Self::Error => &CIRCLE_CLOSE_FILLED,
        }
    }
}

/// Element Plus `Alert` builder (`<el-alert>`).
pub struct Alert {
    key: Option<String>,
    title: Option<Slot>,
    description: Option<Slot>,
    alert_type: AlertType,
    effect: Effect,
    closable: bool,
    center: bool,
    close_text: Option<String>,
    show_icon: bool,
    icon: Option<IconSource>,
    visible: Option<bool>,
    close_handlers: Vec<TxHandler>,
}

impl Default for Alert {
    fn default() -> Self {
        Self::empty()
    }
}

impl Alert {
    /// Creates an [`Alert`] with the given title content (`type = Info`, `effect = Light`, `closable = true`).
    pub fn new(title: impl Into<Slot>) -> Self {
        Self {
            title: Some(title.into()),
            ..Self::empty()
        }
    }

    /// Creates an empty [`Alert`] with Element Plus default props (`type = Info`, `effect = Light`, `closable = true`).
    pub fn empty() -> Self {
        Self {
            key: None,
            title: None,
            description: None,
            alert_type: AlertType::Info,
            effect: Effect::Light,
            closable: true,
            center: false,
            close_text: None,
            show_icon: false,
            icon: None,
            visible: None,
            close_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key (and scopes uncontrolled dismiss state to this key).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the alert title content (`Option<Slot>`, omitted when empty).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the auxiliary descriptive text or custom content slot.
    pub fn description(mut self, description: impl Into<Slot>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the semantic [`AlertType`] (defaults to [`AlertType::Info`]).
    pub fn alert_type(mut self, ty: AlertType) -> Self {
        self.alert_type = ty;
        self
    }

    /// Shorthand for [`AlertType::Primary`].
    pub fn primary(mut self) -> Self {
        self.alert_type = AlertType::Primary;
        self
    }

    /// Shorthand for [`AlertType::Success`].
    pub fn success(mut self) -> Self {
        self.alert_type = AlertType::Success;
        self
    }

    /// Shorthand for [`AlertType::Warning`].
    pub fn warning(mut self) -> Self {
        self.alert_type = AlertType::Warning;
        self
    }

    /// Shorthand for [`AlertType::Info`].
    pub fn info(mut self) -> Self {
        self.alert_type = AlertType::Info;
        self
    }

    /// Shorthand for [`AlertType::Error`].
    pub fn error(mut self) -> Self {
        self.alert_type = AlertType::Error;
        self
    }

    /// Sets the surface theme effect (`Light` default or `Dark`).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Controls whether the alert can be dismissed (defaults to `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Centers the icon, title, and description horizontally.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Replaces the default close `×` icon with custom text (ignored when empty/whitespace).
    pub fn close_text(mut self, text: impl Into<String>) -> Self {
        let s = text.into();
        self.close_text = (!s.trim().is_empty()).then_some(s);
        self
    }

    /// Controls whether the leading semantic or custom icon is displayed (defaults to `false`).
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    /// Overrides the default type icon when [`Self::show_icon`] is `true`.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Controls alert visibility explicitly (when omitted, dismiss state persists in `cx.store()`).
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    /// Registers a typed state mutation handler invoked when the close button is pressed.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler invoked when the close button is pressed.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler invoked when the close button is pressed.
    pub fn on_close_any(mut self, f: impl Fn(&mut rune::Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the close button is pressed.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.close_handlers.push(handler);
        self
    }

    /// Builds the alert using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let colors = resolve_alert_colors(theme, self.alert_type, self.effect);
        let controlled = self.visible.is_some();
        let controlled_state = self.visible.map(AlertVisible);
        let store_key = resolve_store_key(
            self.key.as_deref(),
            self.alert_type,
            self.title.as_ref(),
            self.description.as_ref(),
        );
        // Always call `resolve_state` every frame so dismissed uncontrolled alerts touch
        // `last_seen_epoch` and are not resurrected by `WidgetStore` epoch GC while mounted.
        let visible = cx
            .store()
            .resolve_state(cx.scope(), &store_key, controlled_state.as_ref(), || {
                AlertVisible(true)
            })
            .0;

        let title_slot = self.title.filter(slot_is_non_empty);
        let desc_slot = self.description.filter(slot_is_non_empty);
        let has_desc = desc_slot.is_some();
        let icon_size = if has_desc {
            ICON_SIZE_BIG
        } else {
            ICON_SIZE_NORMAL
        };
        let icon_gap = if has_desc {
            ICON_GAP_BIG
        } else {
            ICON_GAP_NORMAL
        };

        let title_font_size = if has_desc {
            theme.font_size_medium
        } else {
            theme.font_size_base
        };
        let title_font = TextStyle::new(title_font_size, 400.0).lh(TITLE_LINE_HEIGHT_PX);
        let desc_font = TextStyle::new(theme.font_size_base, 400.0)
            .lh((theme.font_size_base * DESCRIPTION_LINE_HEIGHT_RATIO).round());
        let close_text_font =
            TextStyle::new(theme.font_size_base, 400.0).lh(TITLE_LINE_HEIGHT_PX);

        let text_align = if self.center {
            Align::Center
        } else {
            Align::Start
        };

        let mut content = col().min_w(0.0).gap(CONTENT_GAP);
        content = if self.center {
            content.items_center()
        } else {
            content.grow(1.0)
        };

        let accessible_label = title_slot
            .as_ref()
            .and_then(Slot::search_text)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                desc_slot
                    .as_ref()
                    .and_then(Slot::search_text)
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or("Alert")
            .to_owned();

        if let Some(title) = title_slot {
            let title_el = title.render_text_with(cx, |txt, _| {
                let t = rune::text(txt.to_owned())
                    .font(title_font)
                    .color(colors.fg)
                    .align(text_align)
                    .wrap()
                    .min_w(0.0);
                if self.center { t } else { t.w_full() }
            });
            content = content.child(title_el);
        }

        if let Some(desc) = desc_slot {
            let desc_el = desc.render_text_with(cx, |txt, _| {
                let t = rune::text(txt.to_owned())
                    .font(desc_font)
                    .color(colors.fg)
                    .align(text_align)
                    .wrap()
                    .min_w(0.0);
                if self.center { t } else { t.w_full() }
            });
            content = content.child(desc_el);
        }

        let reserve_x = if self.closable {
            match self.close_text.as_deref() {
                Some(txt) => estimate_close_text_reserve(txt),
                None => CLOSE_ICON_RESERVE_X,
            }
        } else {
            ALERT_PADDING_X
        };
        let pad_l = if self.center && self.closable {
            reserve_x
        } else {
            ALERT_PADDING_X
        };
        let pad_r = reserve_x;

        let mut surface = row()
            .role("alert")
            .label(accessible_label)
            .w_full()
            .min_w(0.0)
            .py(ALERT_PADDING_Y)
            .pl(pad_l)
            .pr(pad_r)
            .center_y()
            .radius(theme.border_radius_base)
            .fill(colors.bg)
            .clip_x()
            .clip_y();

        if self.center {
            surface = surface.justify_center();
        }
        if let Some(ref k) = self.key {
            surface = surface.key(format!("{k}/surface"));
        }

        if self.show_icon {
            let ic = self
                .icon
                .unwrap_or_else(|| self.alert_type.default_icon().into());
            let mut icon_wrap = row()
                .shrink_by(0.0)
                .pr(icon_gap)
                .center_y()
                .child(ElIcon::new(ic).size(icon_size).color(colors.fg).build(cx));
            if let Some(ref k) = self.key {
                icon_wrap = icon_wrap.key(format!("{k}/icon"));
            }
            surface = surface.child(icon_wrap);
        }

        surface = surface.child(content);

        if self.closable {
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let handlers = self.close_handlers;
            let on_close = TxHandler::from_erased(move |mut s, tx| {
                if !controlled {
                    store.set(&scope, &store_key, AlertVisible(false));
                }
                for h in &handlers {
                    h.call(s.reborrow(), tx);
                }
            });

            let close_key = self.key.as_ref().map(|k| format!("{k}/close"));
            let close_el = match self.close_text {
                Some(txt) => CloseIconButton::new()
                    .key_opt(close_key)
                    .label(txt.clone())
                    .size(CLOSE_TEXT_HEIGHT)
                    .fit_width(0.0, 2.0)
                    .no_hover_fill()
                    .custom_content(
                        rune::text(txt)
                            .font(close_text_font)
                            .color(colors.close_fg)
                            .group_color(colors.close_hover_fg),
                    )
                    .on_press(on_close)
                    .build(cx)
                    .pin(None, Some(CLOSE_TEXT_TOP), Some(CLOSE_TEXT_RIGHT), None),
                None => CloseIconButton::new()
                    .key_opt(close_key)
                    .size(CLOSE_ICON_BOX_SIZE)
                    .icon_size(CLOSE_ICON_SIZE)
                    .icon_color(colors.close_fg)
                    .hover_icon_color(colors.close_hover_fg)
                    .no_hover_fill()
                    .on_press(on_close)
                    .build(cx)
                    .pin(None, Some(CLOSE_ICON_TOP), Some(CLOSE_ICON_RIGHT), None),
            };
            surface = surface.child(close_el);
        }

        let mut outer = MotionPrimitives::animated_disclosure_box(surface, visible, theme);
        if let Some(k) = self.key {
            outer = outer.key(k);
        }
        outer
    }
}

struct AlertColors {
    bg: Color,
    fg: Color,
    close_fg: Color,
    close_hover_fg: Color,
}

fn ramp_for_type(theme: &ElTheme, ty: AlertType) -> ElColorRamp {
    match ty {
        AlertType::Primary => theme.primary,
        AlertType::Success => theme.success,
        AlertType::Warning => theme.warning,
        AlertType::Info => theme.info,
        AlertType::Error => theme.error,
    }
}

fn resolve_alert_colors(theme: &ElTheme, ty: AlertType, effect: Effect) -> AlertColors {
    let ramp = ramp_for_type(theme, ty);
    match effect {
        Effect::Light => AlertColors {
            bg: ramp.light_9,
            fg: ramp.base,
            close_fg: theme.text_color_placeholder,
            close_hover_fg: theme.text_color_regular,
        },
        Effect::Dark => AlertColors {
            bg: ramp.base,
            fg: theme.color_white,
            close_fg: theme.color_white,
            close_hover_fg: theme.color_white.alpha(0.85),
        },
    }
}

fn slot_is_non_empty(slot: &Slot) -> bool {
    !slot.as_text().is_some_and(str::is_empty)
}

fn estimate_close_text_reserve(text: &str) -> f32 {
    let width_est: f32 = text
        .chars()
        .map(|c| if c.is_ascii() { 8.5 } else { 14.5 })
        .sum();
    (CLOSE_TEXT_RIGHT + width_est + 12.0).max(CLOSE_ICON_RESERVE_X)
}

fn resolve_store_key(
    explicit_key: Option<&str>,
    ty: AlertType,
    title: Option<&Slot>,
    description: Option<&Slot>,
) -> String {
    if let Some(k) = explicit_key {
        return format!("el-alert/{k}");
    }
    let mut h = DefaultHasher::new();
    ty.as_str().hash(&mut h);
    title.and_then(Slot::search_text).hash(&mut h);
    description.and_then(Slot::search_text).hash(&mut h);
    format!("el-alert/auto/{}/{:016x}", ty.as_str(), h.finish())
}

#[cfg(test)]
mod tests {
    use rune::col;

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use ep_tokens::types::to_hex;

    #[test]
    fn alert_colors_match_element_plus_light_and_dark() {
        for theme in [ElTheme::light(), ElTheme::dark()] {
            for (ty, ramp) in [
                (AlertType::Primary, theme.primary),
                (AlertType::Success, theme.success),
                (AlertType::Warning, theme.warning),
                (AlertType::Info, theme.info),
                (AlertType::Error, theme.error),
            ] {
                let light = resolve_alert_colors(&theme, ty, Effect::Light);
                assert_eq!(to_hex(light.bg), to_hex(ramp.light_9));
                assert_eq!(to_hex(light.fg), to_hex(ramp.base));
                assert_eq!(to_hex(light.close_fg), to_hex(theme.text_color_placeholder));

                let dark = resolve_alert_colors(&theme, ty, Effect::Dark);
                assert_eq!(to_hex(dark.bg), to_hex(ramp.base));
                assert_eq!(to_hex(dark.fg), to_hex(theme.color_white));
                assert_eq!(to_hex(dark.close_fg), to_hex(theme.color_white));
            }
        }
    }

    #[test]
    fn alert_default_icons_match_element_plus_type_components_map() {
        assert_eq!(AlertType::Primary.default_icon().name, "el-icon-info-filled");
        assert_eq!(AlertType::Success.default_icon().name, "el-icon-success-filled");
        assert_eq!(AlertType::Warning.default_icon().name, "el-icon-warning-filled");
        assert_eq!(AlertType::Info.default_icon().name, "el-icon-info-filled");
        assert_eq!(AlertType::Error.default_icon().name, "el-icon-circle-close-filled");
    }

    #[test]
    fn alert_unkeyed_distinct_alerts_do_not_collide_in_store() {
        let a = Slot::text("First");
        let b = Slot::text("Second");
        let k1 = resolve_store_key(None, AlertType::Info, Some(&a), None);
        let k2 = resolve_store_key(None, AlertType::Info, Some(&b), None);
        let k3 = resolve_store_key(None, AlertType::Success, Some(&a), None);
        assert_ne!(k1, k2);
        assert_ne!(k1, k3);
    }

    #[test]
    fn alert_uncontrolled_dismiss_persists_across_grace_epochs_and_fires_callback() {
        let mut h = RuneTestHarness::new(
            0usize,
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Alert::new("Warning alert")
                        .key("warn-alert")
                        .warning()
                        .show_icon(true)
                        .on_close(|count: &mut usize| *count += 1)
                        .build(cx),
                )
            },
            (480.0, 200.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let before = h.presented("warn-alert").expect("alert visible").0;
        assert!(before[3] >= 39.0, "expected single-line ~40px height, got {}", before[3]);

        let role = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("warn-alert/surface"))
            .map(|e| e.role);
        assert_eq!(role.as_deref(), Some("alert"));

        h.click_key("warn-alert/close");
        assert_eq!(*h.state(), 1);
        h.assert_no_sticky_mouse_focus();

        h.pump_until_idle(1.0 / 60.0, 60);
        let after = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("warn-alert"))
            .expect("collapsed node mounted");
        assert!(after.rect[3] < 0.5, "expected collapsed height 0, got {}", after.rect[3]);
        assert_eq!(after.opacity, 0.0);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        // Grace epochs must NOT sweep the dismissed state while the alert stays mounted.
        h.pump_grace_epochs(1.0 / 60.0);
        let after_gc = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("warn-alert"))
            .expect("still mounted");
        assert!(after_gc.rect[3] < 0.5, "dismissed alert resurrected after GC: {}", after_gc.rect[3]);
    }

    #[test]
    fn alert_unclosable_custom_close_text_and_lazy_locale() {
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col()
                    .w_full()
                    .padding(16.0)
                    .gap(12.0)
                    .child(
                        Alert::new("Unclosable")
                            .key("unclosable")
                            .success()
                            .closable(false)
                            .build(cx),
                    )
                    .child(
                        Alert::new("Custom close")
                            .key("custom")
                            .info()
                            .close_text("Gotcha")
                            .build(cx),
                    )
                    .child(Alert::new("Default close").key("default").error().build(cx))
            },
            (520.0, 260.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.assert_no_duplicate_keys();

        assert!(h.presented("unclosable/close").is_none());
        let custom_rect = h.presented("custom/close").expect("custom close").0;
        assert!(custom_rect[2] > CLOSE_ICON_BOX_SIZE);
        let custom_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("custom/close"))
            .and_then(|e| e.label);
        assert_eq!(custom_label.as_deref(), Some("Gotcha"));

        let en_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("default/close"))
            .and_then(|e| e.label);
        assert_eq!(en_label.as_deref(), Some("Close"));

        h.set_locale(ElLocale::zh_cn());
        let zh_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("default/close"))
            .and_then(|e| e.label);
        assert_eq!(zh_label.as_deref(), Some("关闭"));
    }

    #[test]
    fn alert_controlled_visibility_respects_caller_state_and_reduced_motion() {
        struct St {
            visible: bool,
            closes: usize,
        }
        let mut h = RuneTestHarness::new(
            St {
                visible: true,
                closes: 0,
            },
            |s, cx| {
                col().w_full().padding(16.0).child(
                    Alert::new("Controlled")
                        .key("ctrl-alert")
                        .primary()
                        .description("Caller controls visibility.")
                        .show_icon(true)
                        .visible(s.visible)
                        .on_close(|st: &mut St| st.closes += 1)
                        .build(cx),
                )
            },
            (480.0, 200.0),
        );
        h.set_motion(false);
        assert!(h.presented("ctrl-alert").unwrap().0[3] > 50.0);

        h.click_key("ctrl-alert/close");
        assert_eq!(h.state().closes, 1);
        assert!(
            h.presented("ctrl-alert").unwrap().0[3] > 50.0,
            "controlled visible(true) must stay open until caller updates prop"
        );

        h.state_mut().visible = false;
        h.invalidate();
        h.step(1.0 / 60.0);
        let collapsed = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("ctrl-alert"))
            .expect("controlled alert mounted");
        assert!(
            collapsed.rect[3] < 0.5,
            "reduced-motion controlled close must collapse immediately, got {}",
            collapsed.rect[3]
        );
    }

    #[test]
    fn alert_store_unmount_gc_clean() {
        let mut h = RuneTestHarness::new(
            true,
            |&mounted, cx| {
                if mounted {
                    col().w_full().padding(16.0).child(
                        Alert::new("Transient")
                            .key("transient")
                            .info()
                            .build(cx),
                    )
                } else {
                    col().w_full()
                }
            },
            (400.0, 160.0),
        );
        let baseline = 0;
        h.click_key("transient/close");
        assert!(h.store().entry_count() >= 1);

        *h.state_mut() = false;
        h.invalidate();
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(baseline);
    }
}
