//! Reusable Element Plus multi-select chip (`SelectionTag`) and overflow pill
//! (`SelectionOverflowTag`) primitives for `Select`, `Cascader`, `TreeSelect`, and
//! `DatePicker` (`multiple` mode).

use rune::{Color, Cursor, El, TextStyle, TxHandler, el, row, text};

use crate::context::UiCtx;
use crate::core_icons::CLOSE;
use crate::icons::ElIcon;

/// Removable multi-select tag chip with optional bordered contrast, disabled state, and
/// keyboard-focus-only close button preserving input focus on press.
pub struct SelectionTag {
    key: Option<String>,
    label: String,
    height: Option<f32>,
    pl: f32,
    pr: Option<f32>,
    radius: Option<f32>,
    font: Option<TextStyle>,
    bg: Option<Color>,
    fg: Option<Color>,
    bordered: bool,
    disabled: bool,
    closable: bool,
    show_close_when_disabled: bool,
    close_key: Option<String>,
    close_label: Option<String>,
    close_box_width: f32,
    close_icon_size: f32,
    close_focusable: bool,
    on_close: Option<TxHandler>,
}

impl SelectionTag {
    /// Creates a new removable [`SelectionTag`] displaying `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            height: None,
            pl: 8.0,
            pr: None,
            radius: None,
            font: None,
            bg: None,
            fg: None,
            bordered: false,
            disabled: false,
            closable: true,
            show_close_when_disabled: false,
            close_key: None,
            close_label: None,
            close_box_width: 14.0,
            close_icon_size: 10.0,
            close_focusable: false,
            on_close: None,
        }
    }

    /// Sets the chip element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Fixes chip height in logical points (omit for vertical padding `py(2.0)`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Sets equal left and right horizontal padding.
    pub fn px(mut self, px: f32) -> Self {
        self.pl = px.max(0.0);
        self.pr = Some(px.max(0.0));
        self
    }

    /// Sets left horizontal padding (default `8.0`).
    pub fn pl(mut self, pl: f32) -> Self {
        self.pl = pl.max(0.0);
        self
    }

    /// Sets right horizontal padding (defaults to `4.0` when close button is shown, else `pl`).
    pub fn pr(mut self, pr: f32) -> Self {
        self.pr = Some(pr.max(0.0));
        self
    }

    /// Overrides corner radius (defaults to `theme.border_radius_base = 4px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides label font (defaults to `theme.font_extra_small()`).
    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    /// Overrides background fill (defaults to `theme.fill_color`).
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides foreground text color (defaults to disabled/secondary text token).
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Adds a 1px `theme.border_color_lighter` border.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Marks the tag disabled (suppresses close interaction and uses disabled foreground token).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether the tag renders a close button at all (default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Keeps rendering the close glyph (with `NotAllowed` cursor) even while disabled.
    pub fn show_close_when_disabled(mut self, show: bool) -> Self {
        self.show_close_when_disabled = show;
        self
    }

    /// Sets the close button element key.
    pub fn close_key(mut self, key: impl Into<String>) -> Self {
        self.close_key = Some(key.into());
        self
    }

    /// Overrides the close button accessible label (defaults to `"Remove {label}"`).
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Overrides the close button hit width in logical points (default `14.0`).
    pub fn close_box_width(mut self, width: f32) -> Self {
        self.close_box_width = width.max(0.0);
        self
    }

    /// Overrides the close icon size in logical points (default `10.0`).
    pub fn close_icon_size(mut self, size: f32) -> Self {
        self.close_icon_size = size.max(0.0);
        self
    }

    /// Controls whether the close button can receive keyboard Tab focus (default `false`).
    pub fn close_focusable(mut self, focusable: bool) -> Self {
        self.close_focusable = focusable;
        self
    }

    /// Attaches the close button click handler.
    pub fn on_close(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }

    /// Conditionally attaches an optional close button click handler.
    pub fn on_close_opt(mut self, handler: Option<TxHandler>) -> Self {
        self.on_close = handler;
        self
    }

    /// Builds the tag chip element styled from `cx.theme()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let show_close = self.closable && (!self.disabled || self.show_close_when_disabled);
        let radius = self.radius.unwrap_or(theme.border_radius_base);
        let font = self.font.unwrap_or_else(|| theme.font_extra_small());
        let bg = self.bg.unwrap_or(theme.fill_color);
        let fg = self.fg.unwrap_or(if self.disabled {
            theme.text_color_disabled
        } else {
            theme.text_color_secondary
        });
        let pr = self.pr.unwrap_or(if show_close { 4.0 } else { self.pl });

        let mut chip = row()
            .pl(self.pl)
            .pr(pr)
            .gap(4.0)
            .center_y()
            .radius(radius)
            .fill(bg)
            .child(text(self.label.clone()).font(font).color(fg));
        if let Some(k) = self.key {
            chip = chip.key(k);
        }
        chip = if let Some(h) = self.height {
            chip.h(h)
        } else {
            chip.py(2.0)
        };
        if self.bordered {
            chip = chip.border(1.0, theme.border_color_lighter).border_layout();
        }
        if show_close {
            let close_lbl = self
                .close_label
                .unwrap_or_else(|| format!("Remove {}", self.label));
            let mut x = el()
                .role("button")
                .label(close_lbl)
                .w(self.close_box_width)
                .h(14.0)
                .radius(7.0)
                .center()
                .hover_group_pointer()
                .cursor(if self.disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Pointer
                })
                .focusable(self.close_focusable && !self.disabled)
                .preserve_focus_on_press(true)
                .keyboard_focus_only()
                .child(
                    ElIcon::new(&CLOSE)
                        .size(self.close_icon_size)
                        .color(theme.text_color_secondary)
                        .group_color(theme.text_color_primary)
                        .build(cx),
                );
            if !self.disabled {
                x = x.hover_fill(theme.fill_color_dark);
            }
            if let Some(ck) = self.close_key {
                x = x.key(ck);
            }
            if !self.disabled
                && let Some(h) = self.on_close
            {
                x = x.on_press(h);
            }
            chip = chip.child(x);
        }
        chip
    }
}

/// Non-removable `+N ...` overflow counter pill shared by multi-select triggers.
pub struct SelectionOverflowTag {
    key: Option<String>,
    count: usize,
    content: Option<El>,
    height: Option<f32>,
    px: f32,
    radius: Option<f32>,
    font: Option<TextStyle>,
    bg: Option<Color>,
    fg: Option<Color>,
    bordered: bool,
}

impl SelectionOverflowTag {
    /// Creates an overflow pill representing `count` hidden selected items.
    pub fn new(count: usize) -> Self {
        Self {
            key: None,
            count,
            content: None,
            height: None,
            px: 8.0,
            radius: None,
            font: None,
            bg: None,
            fg: None,
            bordered: false,
        }
    }

    /// Sets the pill element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Supplies custom placeholder content instead of `"+{count} ..."`.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Conditionally supplies custom placeholder content instead of `"+{count} ..."`.
    pub fn content_opt(mut self, content: Option<El>) -> Self {
        self.content = content;
        self
    }

    /// Fixes pill height in logical points (omit for vertical padding `py(2.0)`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(0.0));
        self
    }

    /// Sets horizontal padding (default `8.0`).
    pub fn px(mut self, px: f32) -> Self {
        self.px = px.max(0.0);
        self
    }

    /// Overrides corner radius (defaults to `theme.border_radius_base = 4px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides default label font (defaults to `theme.font_extra_small()`).
    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    /// Overrides background fill (defaults to `theme.fill_color`).
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides default label foreground color (defaults to `theme.text_color_secondary`).
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Adds a 1px `theme.border_color_lighter` border.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Builds the overflow pill element styled from `cx.theme()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let radius = self.radius.unwrap_or(theme.border_radius_base);
        let font = self.font.unwrap_or_else(|| theme.font_extra_small());
        let bg = self.bg.unwrap_or(theme.fill_color);
        let fg = self.fg.unwrap_or(theme.text_color_secondary);
        let inner = self
            .content
            .unwrap_or_else(|| text(format!("+{} ...", self.count)).font(font).color(fg));

        let mut pill = row()
            .px(self.px)
            .center_y()
            .radius(radius)
            .fill(bg)
            .child(inner);
        if let Some(k) = self.key {
            pill = pill.key(k);
        }
        pill = if let Some(h) = self.height {
            pill.h(h)
        } else {
            pill.py(2.0)
        };
        if self.bordered {
            pill = pill.border(1.0, theme.border_color_lighter).border_layout();
        }
        pill
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, row};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::{ConfigProvider, ElLocale, ElTheme};

    #[test]
    fn selection_tag_close_overflow_and_disabled_states() {
        #[derive(Default)]
        struct State {
            closed: usize,
            store: WidgetStore,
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
            let body = row()
                .padding(12.0)
                .gap(8.0)
                .child(
                    SelectionTag::new("Alpha")
                        .key("tag-a")
                        .height(24.0)
                        .bordered(true)
                        .close_key("tag-a-x")
                        .on_close(TxHandler::new(|st: &mut State, _| st.closed += 1))
                        .build(&ui_cx),
                )
                .child(
                    SelectionTag::new("Locked")
                        .key("tag-d")
                        .height(24.0)
                        .disabled(true)
                        .show_close_when_disabled(true)
                        .close_key("tag-d-x")
                        .on_close(TxHandler::new(|st: &mut State, _| st.closed += 100))
                        .build(&ui_cx),
                )
                .child(
                    SelectionOverflowTag::new(3)
                        .key("tag-rest")
                        .height(24.0)
                        .bordered(true)
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let mut rt = Runtime::new(State::default(), view, (320.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let rest = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-rest"))
            .expect("overflow pill");
        assert_eq!(rest.border_color, Some(theme.border_color_lighter));
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("+3 ...")));

        let (ax, ay) = rt.find("tag-a-x").expect("tag close button");
        rt.pointer_down(ax, ay);
        rt.pointer_up(ax, ay);
        rt.frame(0.016);
        assert_eq!(rt.state.closed, 1);
        assert!(
            !rt.elements()
                .into_iter()
                .any(|e| e.key.as_deref() == Some("tag-a-x") && e.focused)
        );

        let (dx, dy) = rt.find("tag-d-x").expect("disabled close icon");
        rt.pointer_down(dx, dy);
        rt.pointer_up(dx, dy);
        rt.frame(0.016);
        assert_eq!(rt.state.closed, 1, "disabled tag close must not fire handler");
    }
}
