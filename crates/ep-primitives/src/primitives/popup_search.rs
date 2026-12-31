//! Reusable Element Plus popup/panel search box (`PopupSearchBox`) built on `SEARCH` and
//! [`FieldClearButton`] for `Select`, `Cascader`, `TreeSelect`, and `Transfer`.

use rune::{Color, Cursor, El, KeyHandler, TextStyle, Tx, TxHandler, row, text};

use crate::context::UiCtx;
use crate::core_icons::SEARCH;
use crate::icons::ElIcon;
use crate::ime::{
    ImeCommitFn, active_app_ime_preedit, clear_app_ime_preedit, is_app_ime_focused,
    set_app_ime_focus, sync_app_ime_target,
};
use crate::primitives::field_clear::FieldClearButton;

/// Focusable inline search bar used inside floating option popups and transfer panels.
pub struct PopupSearchBox {
    key: String,
    label: String,
    query: String,
    placeholder: String,
    height: f32,
    px: f32,
    radius: Option<f32>,
    font: Option<TextStyle>,
    icon_size: f32,
    icon_color: Option<Color>,
    border_color: Option<Color>,
    focus_ring_alpha: f32,
    disabled: bool,
    preserve_focus_on_press: bool,
    clear_key: Option<String>,
    clear_label: String,
    clear_focusable: bool,
    clear_preserve_focus: bool,
    on_key: Option<KeyHandler>,
    on_escape: Option<TxHandler>,
    on_clear: Option<TxHandler>,
    on_ime_commit: Option<ImeCommitFn>,
}

impl PopupSearchBox {
    /// Creates a new [`PopupSearchBox`] keyed at `key` showing `query` or `placeholder`.
    pub fn new(
        key: impl Into<String>,
        query: impl Into<String>,
        placeholder: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: "Search options".into(),
            query: query.into(),
            placeholder: placeholder.into(),
            height: 28.0,
            px: 8.0,
            radius: None,
            font: None,
            icon_size: 14.0,
            icon_color: None,
            border_color: None,
            focus_ring_alpha: 0.20,
            disabled: false,
            preserve_focus_on_press: true,
            clear_key: None,
            clear_label: "Clear search".into(),
            clear_focusable: true,
            clear_preserve_focus: true,
            on_key: None,
            on_escape: None,
            on_clear: None,
            on_ime_commit: None,
        }
    }

    /// Sets the accessible label on the search box.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Sets box height in logical points (default `28.0`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(0.0);
        self
    }

    /// Sets horizontal padding in logical points (default `8.0`).
    pub fn px(mut self, px: f32) -> Self {
        self.px = px.max(0.0);
        self
    }

    /// Overrides corner radius (defaults to `theme.border_radius_base`, `4px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides text font (defaults to `theme.font_sm()`).
    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets search icon size in logical points (default `14.0`).
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size.max(0.0);
        self
    }

    /// Overrides search icon color (defaults to `theme.text_color_placeholder`).
    pub fn icon_color(mut self, color: Color) -> Self {
        self.icon_color = Some(color);
        self
    }

    /// Overrides resting border color (defaults to `theme.border_color`).
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Sets focus halo alpha over `theme.primary.base` (default `0.20`).
    pub fn focus_ring_alpha(mut self, alpha: f32) -> Self {
        self.focus_ring_alpha = alpha.clamp(0.0, 1.0);
        self
    }

    /// Disables focus, typing, hover, and clear button interaction.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets `.preserve_focus_on_press(...)` on the search box (default `true`).
    pub fn preserve_focus_on_press(mut self, preserve: bool) -> Self {
        self.preserve_focus_on_press = preserve;
        self
    }

    /// Overrides the clear button element key (defaults to `"{key}-clear"`).
    pub fn clear_key(mut self, key: impl Into<String>) -> Self {
        self.clear_key = Some(key.into());
        self
    }

    /// Overrides the clear button accessible label (default `"Clear search"`).
    pub fn clear_label(mut self, label: impl Into<String>) -> Self {
        self.clear_label = label.into();
        self
    }

    /// Sets whether the clear button can receive Tab focus (default `true`).
    pub fn clear_focusable(mut self, focusable: bool) -> Self {
        self.clear_focusable = focusable;
        self
    }

    /// Sets whether pressing the clear button preserves focus (default `true`).
    pub fn clear_preserve_focus(mut self, preserve: bool) -> Self {
        self.clear_preserve_focus = preserve;
        self
    }

    /// Attaches the keyboard input handler for typing and Backspace/Escape handling.
    pub fn on_key(mut self, handler: KeyHandler) -> Self {
        self.on_key = Some(handler);
        self
    }

    /// Attaches an Escape key dismissal handler.
    pub fn on_escape(mut self, handler: TxHandler) -> Self {
        self.on_escape = Some(handler);
        self
    }

    /// Attaches the clear button click handler (shown only when `query` is non-empty).
    pub fn on_clear(mut self, handler: TxHandler) -> Self {
        self.on_clear = Some(handler);
        self
    }

    /// Attaches a UTF-8 IME commit callback used when this custom search box owns `AppCursor`.
    pub fn on_ime_commit(mut self, handler: ImeCommitFn) -> Self {
        self.on_ime_commit = Some(handler);
        self
    }

    /// Wraps an external `text_input` element inside the standard 28px Element Plus search chrome.
    pub fn wrap_input(
        cx: &UiCtx,
        input: El,
        icon_color: Option<Color>,
        focus_ring_alpha: f32,
    ) -> El {
        let theme = cx.theme();
        row()
            .w_full()
            .h(28.0)
            .px(8.0)
            .gap(6.0)
            .center_y()
            .radius(theme.border_radius_base)
            .fill(theme.bg_color)
            .border(1.0, theme.border_color)
            .border_layout()
            .hover_border(theme.border_color_hover)
            .focus_within_ring(2.0, 0.0, theme.primary.base.alpha(focus_ring_alpha))
            .child(
                ElIcon::new(&SEARCH)
                    .size(14.0)
                    .color(icon_color.unwrap_or(theme.text_color_placeholder))
                    .build(cx),
            )
            .child(input)
    }

    /// Builds the search box element styled from `cx.theme()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let radius = self.radius.unwrap_or(theme.border_radius_base);
        let font = self.font.unwrap_or_else(|| theme.font_sm());
        let icon_c = self.icon_color.unwrap_or(theme.text_color_placeholder);
        let border_c = self.border_color.unwrap_or(theme.border_color);
        let is_empty = self.query.is_empty();
        let focus_sk = self.key.clone();
        let clear_k = self.clear_key.unwrap_or_else(|| format!("{}-clear", self.key));
        let store = cx.store();
        let scope = cx.scope();
        let is_focused = !self.disabled && is_app_ime_focused(store, scope, &self.key);
        let preedit = if is_focused {
            sync_app_ime_target(store, scope, &self.key, self.on_ime_commit.clone());
            active_app_ime_preedit(store, scope, &self.key)
        } else {
            None
        };
        let has_preedit = preedit.is_some();
        let show_placeholder = is_empty && !has_preedit;
        let caret_h = (font.line_height.max(font.size + 4.0)).min((self.height - 8.0).max(12.0));

        let mut content_row = rune::row()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .clip_x()
            .center_y()
            .gap(0.0);
        if show_placeholder {
            if is_focused {
                content_row = content_row.child(
                    rune::el()
                        .key(format!("{}/ime-caret", self.key))
                        .w(1.5)
                        .h(caret_h)
                        .shrink_by(0.0)
                        .fill(theme.primary.base)
                        .ime_cursor(),
                );
            }
            content_row = content_row.child(
                text(self.placeholder)
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
                    .font(font)
                    .color(theme.text_color_placeholder),
            );
        } else {
            if !is_empty {
                content_row = content_row.child(
                    text(self.query)
                        .shrink_by(0.0)
                        .font(font)
                        .color(theme.text_color_primary),
                );
            }
            if let Some((pre_txt, _)) = preedit {
                content_row = content_row.child(
                    rune::el()
                        .shrink_by(0.0)
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.primary.base)
                        .child(text(pre_txt).font(font).color(theme.text_color_primary)),
                );
            }
            if is_focused {
                content_row = content_row.child(
                    rune::el()
                        .key(format!("{}/ime-caret", self.key))
                        .w(1.5)
                        .h(caret_h)
                        .shrink_by(0.0)
                        .fill(theme.primary.base)
                        .ime_cursor(),
                );
            }
        }

        let mut sb = row()
            .key(self.key.clone())
            .role("textbox")
            .label(self.label)
            .w_full()
            .h(self.height)
            .px(self.px)
            .gap(6.0)
            .center_y()
            .radius(radius)
            .fill(if self.disabled {
                theme.disabled_bg_color
            } else {
                theme.bg_color
            })
            .border(1.0, border_c)
            .border_layout()
            .focusable(!self.disabled)
            .focus_on_press()
            .child(
                ElIcon::new(&SEARCH)
                    .size(self.icon_size)
                    .color(icon_c)
                    .build(cx),
            )
            .child(content_row);

        if self.disabled {
            return sb.disabled(true).cursor(Cursor::NotAllowed);
        }

        let (st_f, sc_f, k_f, commit_f) = (
            store.clone(),
            scope.to_owned(),
            self.key.clone(),
            self.on_ime_commit.clone(),
        );
        sb = sb
            .hover_border(theme.border_color_hover)
            .focus_border(theme.primary.base)
            .focus_ring(2.0, 0.0, theme.primary.base.alpha(self.focus_ring_alpha))
            .cursor(Cursor::Text)
            .preserve_focus_on_press(self.preserve_focus_on_press)
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_sk, false);
            }))
            .on_focus_change_handler(rune::BoolHandler::from_erased(move |_, focused, tx| {
                set_app_ime_focus(&st_f, &sc_f, &k_f, focused, commit_f.clone());
                tx.instant();
            }));

        if let Some(kh) = self.on_key {
            sb = sb.on_key_handler(kh);
        }
        if let Some(eh) = self.on_escape {
            let (st_e, sc_e, k_e) = (store.clone(), scope.to_owned(), self.key.clone());
            sb = sb.on_escape_handler(TxHandler::from_erased(move |s, tx| {
                clear_app_ime_preedit(&st_e, &sc_e, &k_e);
                eh.call(s, tx);
            }));
        }
        if (!is_empty || has_preedit)
            && let Some(ch) = self.on_clear
        {
            let (st_c, sc_c, k_c) = (store.clone(), scope.to_owned(), self.key.clone());
            sb = sb.child(
                FieldClearButton::new(clear_k, self.clear_label)
                    .focusable(self.clear_focusable)
                    .preserve_focus_on_press(self.clear_preserve_focus)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        clear_app_ime_preedit(&st_c, &sc_c, &k_c);
                        ch.call(s, tx);
                    }))
                    .build(cx),
            );
        }
        sb
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, TextEdit, col, text_input};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::{ConfigProvider, ElLocale};

    #[test]
    fn popup_search_box_focuses_types_clears_and_wraps_input() {
        #[derive(Default)]
        struct State {
            query: String,
            ext: TextEdit,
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
            let builtin = PopupSearchBox::new("psb", s.query.clone(), "Find...")
                .clear_key("psb-clr")
                .on_key(KeyHandler::new(|st: &mut State, ev: &KeyEvent, _| {
                    if let Key::Text(t) = &ev.key {
                        st.query.push_str(t);
                        return true;
                    }
                    false
                }))
                .on_clear(TxHandler::new(|st: &mut State, _| st.query.clear()))
                .build(&ui_cx);
            let ext_in = text_input(&s.ext, theme.font_sm())
                .key("psb-ext")
                .label("External search")
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .on_edit(|st: &mut State| &mut st.ext);
            let wrapped = PopupSearchBox::wrap_input(&ui_cx, ext_in, None, 0.20).key("psb-wrap");
            ElApp::new(
                col()
                    .padding(12.0)
                    .gap(8.0)
                    .w(240.0)
                    .child(builtin)
                    .child(wrapped),
            )
            .build(&ui_cx)
        }

        let mut rt = Runtime::new(State::default(), view, (280.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let (sx, sy) = rt.find("psb").expect("search box");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(0.016);
        assert_eq!(rt.presented_focus_key(), Some("psb"));
        assert!(rt.find("psb-clr").is_none());

        rt.key(KeyEvent::from(Key::Text("a".into())));
        rt.frame(0.016);
        assert_eq!(rt.state.query, "a");
        let (cx_b, cy_b) = rt.find("psb-clr").expect("clear button visible");
        rt.pointer_down(cx_b, cy_b);
        rt.pointer_up(cx_b, cy_b);
        rt.frame(0.016);
        assert_eq!(rt.state.query, "");
        assert!(
            rt.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("psb-wrap"))
        );
    }
}
