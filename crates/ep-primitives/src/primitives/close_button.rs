//! Shared Element Plus close icon button primitive (`CloseIconButton`) used by `Dialog`,
//! `Drawer`, `Alert`, `Notification`, `Tour`, `Tabs`, and `Tag` close affordances.

use rune::{Color, Cursor, El, TxHandler, el};

use crate::context::UiCtx;
use crate::core_icons::CLOSE;
use crate::icons::ElIcon;
use crate::primitives::icon_source::IconSource;

/// Reusable Element Plus close button with lazy locale aria label (`cx.locale().common.close`),
/// `hover_group_pointer`, `hover_fill`, `keyboard_focus_only`, disabled cursor/dimming parity,
/// optional custom icon or text content, and fixed or fit-width geometry.
pub struct CloseIconButton {
    key: Option<String>,
    label: Option<String>,
    size: f32,
    width: Option<f32>,
    fit_width: Option<(f32, f32)>,
    radius: Option<f32>,
    icon: IconSource,
    icon_size: f32,
    icon_color: Option<Color>,
    hover_icon_color: Option<Color>,
    hover_fill: Option<Option<Color>>,
    custom_content: Option<El>,
    disabled: bool,
    focusable: bool,
    on_press: Option<TxHandler>,
}

impl Default for CloseIconButton {
    fn default() -> Self {
        Self::new()
    }
}

impl CloseIconButton {
    /// Creates a default `24x24` close button with a `14pt` outlined close icon.
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            size: 24.0,
            width: None,
            fit_width: None,
            radius: None,
            icon: (&CLOSE).into(),
            icon_size: 14.0,
            icon_color: None,
            hover_icon_color: None,
            hover_fill: None,
            custom_content: None,
            disabled: false,
            focusable: true,
            on_press: None,
        }
    }

    /// Sets the element key on the close button.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Optionally sets the element key on the close button.
    pub fn key_opt(mut self, key: Option<String>) -> Self {
        self.key = key;
        self
    }

    /// Overrides the accessible label (defaults lazily to `cx.locale().common.close`).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the square button height (and default width when `width`/`fit_width` are unset).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(0.0);
        self
    }

    /// Overrides the explicit button width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self.fit_width = None;
        self
    }

    /// Uses content-fitting width with optional `min_width` (skipped if `<= 0.0`) and horizontal `px`.
    pub fn fit_width(mut self, min_width: f32, px: f32) -> Self {
        self.fit_width = Some((min_width.max(0.0), px.max(0.0)));
        self.width = None;
        self
    }

    /// Overrides corner radius (defaults to `theme.border_radius_small`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Sets the close glyph icon (defaults to `&CLOSE`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Sets the close icon size in logical points (defaults to `14.0`).
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size.max(0.0);
        self
    }

    /// Overrides the resting icon color (defaults to `theme.text_color_secondary`).
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Overrides the hovered icon color (defaults to `theme.primary.base`).
    pub fn hover_icon_color(mut self, color: Color) -> Self {
        self.hover_icon_color = Some(color);
        self
    }

    /// Overrides the hover background fill (defaults to `theme.fill_color_light`).
    pub fn hover_fill(mut self, color: Color) -> Self {
        self.hover_fill = Some(Some(color));
        self
    }

    /// Disables the hover background fill.
    pub fn no_hover_fill(mut self) -> Self {
        self.hover_fill = Some(None);
        self
    }

    /// Replaces the default close icon with arbitrary custom content (e.g. text or custom element).
    pub fn custom_content(mut self, content: El) -> Self {
        self.custom_content = Some(content);
        self
    }

    /// Disables interactions, hover feedback, and sets `Cursor::NotAllowed`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether the close button is keyboard-focusable (defaults to `true`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Attaches the press handler.
    pub fn on_press(mut self, handler: TxHandler) -> Self {
        self.on_press = Some(handler);
        self
    }

    /// Optionally attaches the press handler.
    pub fn on_press_opt(mut self, handler: Option<TxHandler>) -> Self {
        self.on_press = handler;
        self
    }

    /// Builds the styled close button using `cx.theme()` and `cx.locale()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let aria_label = self
            .label
            .unwrap_or_else(|| cx.locale().common.close.clone());
        let radius = self.radius.unwrap_or(theme.border_radius_small);
        let icon_color = self.icon_color.unwrap_or(theme.text_color_secondary);
        let hover_icon_color = self.hover_icon_color.unwrap_or(theme.primary.base);
        let hover_fill = self.hover_fill.unwrap_or(Some(theme.fill_color_light));

        let mut btn = el()
            .role("button")
            .label(aria_label)
            .h(self.size)
            .center()
            .radius(radius)
            .focusable(self.focusable && !self.disabled)
            .keyboard_focus_only();

        if let Some(k) = self.key {
            btn = btn.key(k);
        }

        btn = if let Some((min_w, px)) = self.fit_width {
            let b = btn.w_fit().px(px);
            if min_w > 0.0 { b.min_w(min_w) } else { b }
        } else {
            btn.w(self.width.unwrap_or(self.size))
        };

        if self.disabled {
            btn = btn.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            btn = btn.hover_group_pointer().cursor(Cursor::Pointer);
            if let Some(hf) = hover_fill {
                btn = btn.hover_fill(hf);
            }
            if let Some(h) = self.on_press {
                btn = btn.on_press(h);
            }
        }

        let child = if let Some(custom) = self.custom_content {
            custom
        } else {
            let mut ic = ElIcon::new(self.icon)
                .size(self.icon_size)
                .color(icon_color);
            if !self.disabled {
                ic = ic.group_color(hover_icon_color);
            }
            ic.build(cx)
        };

        btn.child(child)
    }
}

#[cfg(test)]
mod tests {
    use rune::{TxHandler, text};

    use super::*;
    use crate::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    #[test]
    fn default_close_button_uses_locale_fires_press_and_stays_idle() {
        let mut h = RuneTestHarness::with_config(
            0usize,
            |_, cx| {
                rune::row().padding(16.0).child(
                    CloseIconButton::new()
                        .key("dlg/close")
                        .on_press(TxHandler::new(|s: &mut usize, _| {
                            *s += 1;
                        }))
                        .build(cx),
                )
            },
            (200.0, 120.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let rect = h.presented("dlg/close").unwrap().0;
        assert!((rect[2] - 24.0).abs() < 0.5 && (rect[3] - 24.0).abs() < 0.5);

        let en_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dlg/close"))
            .and_then(|e| e.label);
        assert_eq!(en_label.as_deref(), Some("Close"));

        h.click_key("dlg/close");
        assert_eq!(*h.state(), 1);
        h.assert_no_sticky_mouse_focus();

        h.set_locale(ElLocale::zh_cn());
        let zh_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("dlg/close"))
            .and_then(|e| e.label);
        assert_eq!(zh_label.as_deref(), Some("关闭"));

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn disabled_close_button_ignores_clicks() {
        let mut h = RuneTestHarness::new(
            0usize,
            |_, cx| {
                CloseIconButton::new()
                    .key("tag/close")
                    .size(14.0)
                    .icon_size(10.0)
                    .disabled(true)
                    .on_press(TxHandler::new(|s: &mut usize, _| {
                        *s += 1;
                    }))
                    .build(cx)
            },
            (160.0, 100.0),
        );
        h.click_key("tag/close");
        assert_eq!(*h.state(), 0);
    }

    #[test]
    fn fit_width_custom_content_expands_horizontally() {
        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                rune::row().padding(16.0).child(
                    CloseIconButton::new()
                        .key("alert/close")
                        .size(22.0)
                        .fit_width(22.0, 4.0)
                        .custom_content(text("Close Now").font(cx.theme().font_sm()))
                        .build(cx),
                )
            },
            (240.0, 100.0),
        );
        h.assert_no_duplicate_keys();
        let rect = h.presented("alert/close").unwrap().0;
        assert!(
            rect[2] > 22.0,
            "expected fit_width to expand beyond 22.0, got {}",
            rect[2]
        );
        assert!((rect[3] - 22.0).abs() < 0.5);
    }
}
