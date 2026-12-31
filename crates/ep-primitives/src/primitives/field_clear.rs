//! Reusable Element Plus clear button (`CircleCloseFilled`) primitive for text inputs,
//! comboboxes, pickers, command palettes, and file pickers.

use rune::{Color, Cursor, El, TxHandler, el};

use crate::context::UiCtx;
use crate::core_icons::CIRCLE_CLOSE_FILLED;
use crate::icons::ElIcon;
use crate::primitives::icon_source::IconSource;

/// Reusable Element Plus clear button rendering `CIRCLE_CLOSE_FILLED` (or a custom
/// [`IconSource`]) with keyboard-only focus rings, optional focus preservation on press,
/// and consistent hover/press color transitions.
pub struct FieldClearButton {
    key: String,
    label: String,
    icon: IconSource,
    box_size: Option<f32>,
    padding: Option<f32>,
    radius: Option<f32>,
    icon_size: f32,
    color: Option<Color>,
    hover_color: Option<Color>,
    press_color: Option<Color>,
    hover_fill: Option<Color>,
    focusable: bool,
    preserve_focus_on_press: bool,
    press_on_return: bool,
    on_press: Option<TxHandler>,
}

impl FieldClearButton {
    /// Creates a new [`FieldClearButton`] keyed at `key` with accessible label `label`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: IconSource::from(&CIRCLE_CLOSE_FILLED),
            box_size: Some(16.0),
            padding: None,
            radius: None,
            icon_size: 14.0,
            color: None,
            hover_color: None,
            press_color: None,
            hover_fill: None,
            focusable: false,
            preserve_focus_on_press: true,
            press_on_return: false,
            on_press: None,
        }
    }

    /// Overrides the clear glyph (defaults to official Element Plus `CIRCLE_CLOSE_FILLED`).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Uses a fixed square hit box (`box_size x box_size`, default `16.0`).
    pub fn size(mut self, box_size: f32) -> Self {
        self.box_size = Some(box_size.max(0.0));
        self.padding = None;
        self
    }

    /// Uses a padded hit area with uniform corner radius instead of a fixed square box.
    pub fn padded(mut self, padding: f32, radius: f32) -> Self {
        self.box_size = None;
        self.padding = Some(padding.max(0.0));
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Sets the clear glyph size in logical points (default `14.0`).
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size.max(0.0);
        self
    }

    /// Overrides the resting icon color (defaults to `theme.text_color_placeholder`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the hover icon color (defaults to `theme.text_color_secondary`).
    pub fn hover_color(mut self, color: Color) -> Self {
        self.hover_color = Some(color);
        self
    }

    /// Sets an optional pressed foreground tint (`El::press_color`).
    pub fn press_color(mut self, color: Color) -> Self {
        self.press_color = Some(color);
        self
    }

    /// Sets an optional hover background fill (`El::hover_fill`).
    pub fn hover_fill(mut self, color: Color) -> Self {
        self.hover_fill = Some(color);
        self
    }

    /// Sets whether the button can receive keyboard Tab focus (default `false`).
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Controls whether pressing this button preserves focus on the active input (default `true`).
    pub fn preserve_focus_on_press(mut self, preserve: bool) -> Self {
        self.preserve_focus_on_press = preserve;
        self
    }

    /// Triggers `on_press` when pressing Return while focused (default `false`).
    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.press_on_return = enabled;
        self
    }

    /// Attaches the clear click handler.
    pub fn on_press(mut self, handler: TxHandler) -> Self {
        self.on_press = Some(handler);
        self
    }

    /// Conditionally attaches an optional clear click handler.
    pub fn on_press_opt(mut self, handler: Option<TxHandler>) -> Self {
        self.on_press = handler;
        self
    }

    /// Builds the clear button element styled from `cx.theme()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let icon_c = self.color.unwrap_or(theme.text_color_placeholder);
        let hover_c = self.hover_color.unwrap_or_else(|| {
            if self.color.is_some() {
                icon_c
            } else {
                theme.text_color_secondary
            }
        });

        let mut icon = ElIcon::new(self.icon).size(self.icon_size).color(icon_c);
        if hover_c != icon_c {
            icon = icon.group_color(hover_c);
        }

        let mut btn = el()
            .key(self.key)
            .role("button")
            .label(self.label)
            .center()
            .cursor(Cursor::Pointer)
            .hover_group_pointer()
            .focusable(self.focusable)
            .preserve_focus_on_press(self.preserve_focus_on_press)
            .keyboard_focus_only()
            .child(icon.build(cx));

        if let Some(sz) = self.box_size {
            btn = btn.w(sz).h(sz);
        } else if let Some(pad) = self.padding {
            btn = btn.padding(pad);
        }
        if let Some(r) = self.radius {
            btn = btn.radius(r);
        }
        if let Some(hf) = self.hover_fill {
            btn = btn.hover_fill(hf);
        }
        if let Some(pc) = self.press_color {
            btn = btn.press_color(pc);
        }
        if self.press_on_return {
            btn = btn.press_on_return();
        }
        if let Some(h) = self.on_press {
            btn = btn.on_press(h);
        }
        btn
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, TextEdit, row, text_input};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::{ConfigProvider, ElLocale};

    #[test]
    fn clear_button_fires_handler_preserves_input_focus_and_avoids_sticky_focus() {
        struct State {
            ed: TextEdit,
            clears: usize,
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
            let inp = text_input(&s.ed, theme.font_base())
                .key("clr-input")
                .label("Clear target")
                .w(120.0)
                .h(28.0)
                .single_line()
                .on_edit(|st: &mut State| &mut st.ed);
            let clr = FieldClearButton::new("clr-btn", "Clear")
                .on_press(TxHandler::new(|st: &mut State, _| {
                    st.ed.text.clear();
                    st.clears += 1;
                }))
                .build(&ui_cx);
            ElApp::new(row().padding(16.0).gap(8.0).center_y().child(inp).child(clr)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                ed: TextEdit::new("hello"),
                clears: 0,
                store: WidgetStore::new(),
            },
            view,
            (240.0, 80.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        let (ix, iy) = rt.find("clr-input").expect("input");
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.016);
        assert_eq!(rt.presented_focus_key(), Some("clr-input"));

        let (bx, by) = rt.find("clr-btn").expect("clear button");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(0.016);
        assert_eq!(rt.state.clears, 1);
        assert_eq!(rt.state.ed.text, "");
        assert_eq!(rt.presented_focus_key(), Some("clr-input"));
        assert!(
            !rt.elements()
                .into_iter()
                .any(|e| e.key.as_deref() == Some("clr-btn") && e.focused)
        );
    }
}
