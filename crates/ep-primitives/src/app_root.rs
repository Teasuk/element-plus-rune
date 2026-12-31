//! `ElApp`: top-level wrapper mounting body + `UiCtx` 4-tier overlays, plus window typography
//! and interaction defaults (`configure_cx`, `default_font_families`, `default_font_smoothing`).

use std::rc::Rc;

use ep_tokens::theme::ElTheme;
use rune::{Cursor, Cx, El, HelpLook, Side, el};

use crate::context::UiCtx;

/// Element Plus platform-matched `(sans, mono)` font family stack with CJK and color emoji fallback.
///
/// Appends platform emoji fallback fonts (`Segoe UI Emoji, Segoe UI Symbol` on Windows,
/// `Apple Color Emoji, Noto Color Emoji` on macOS/Linux) after CJK fonts so emojis never render
/// as tofu.
pub const fn default_font_families() -> (&'static str, &'static str) {
    #[cfg(target_os = "windows")]
    {
        (
            "Segoe UI, Microsoft YaHei, PingFang SC, Noto Sans CJK SC, Segoe UI Emoji, Segoe UI Symbol, sans-serif",
            "Consolas, Cascadia Code, ui-monospace",
        )
    }
    #[cfg(not(target_os = "windows"))]
    {
        (
            "Helvetica Neue, Helvetica, PingFang SC, Hiragino Sans GB, Noto Sans CJK SC, Microsoft YaHei, Arial, Apple Color Emoji, Noto Color Emoji, sans-serif",
            "ui-monospace",
        )
    }
}

/// Platform-native glyph rasterization matching Chromium/Edge on each OS:
/// - Windows: `FontSmoothing::ClearType` (DirectWrite `CLEARTYPE_3x1` + Skia gamma per subpixel,
///   with automatic grayscale fallback inside transparent layers).
/// - macOS: `FontSmoothing::On` (CoreText smoothing).
/// - Linux/other: `FontSmoothing::Hinted` (FreeType light autohint).
pub const fn default_font_smoothing() -> rune::FontSmoothing {
    #[cfg(target_os = "windows")]
    {
        rune::FontSmoothing::ClearType
    }
    #[cfg(target_os = "macos")]
    {
        rune::FontSmoothing::On
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        rune::FontSmoothing::Hinted
    }
}

/// Configures Rune's window defaults (`Cx`) to match Element Plus `2.14.10` interaction conventions:
/// - `:focus-visible` only focus rings (`keyboard_focus_only`) so mouse clicks never leave sticky focus borders
/// - Soft primary focus ring (`primary.light_5`)
/// - Element Plus `popper.scss` dark tooltip (`HelpLook`) for `.help(...)`
/// - Pointer/NotAllowed cursors and `text_color_primary` default ink
pub fn configure_cx<S: 'static>(cx: &mut Cx<S>, theme: &ElTheme) {
    cx.foreground(theme.text_color_primary);
    cx.caption_color(theme.text_color_primary);
    cx.keyboard_focus_only();
    cx.focus_ring(2.0, 1.0, theme.primary.light_5);
    cx.press_cursor(Cursor::Pointer);
    cx.disabled_cursor(Cursor::NotAllowed);
    cx.help_look(
        HelpLook::system(theme.dark)
            .fill(theme.text_color_primary)
            .ink(theme.bg_color)
            .ring(0.0, rune::Color::TRANSPARENT)
            .radius(theme.border_radius_base)
            .padding(11.0, 5.0)
            .font(theme.font_extra_small())
            .side(Side::Top)
            .arrow(5.0)
            .delay(0.1)
            .skip_delay(0.15)
            .fade(
                if theme.motion { 0.1 } else { 0.0 },
                if theme.motion { 0.1 } else { 0.0 },
                0.92,
            )
            .on_focus(true),
    );
}

/// Root application wrapper that establishes the `bg_color_page` canvas and mounts all
/// `UiCtx` overlay tiers (`popups`, `modals`, `notifications`, `messages`) above the main tree.
///
/// Body elements default to instant mount/unmount (`.instant_changes()`) while preserving
/// smooth color/hover transitions, loops, overlay popup/modal transitions, and components that
/// opt into motion via `.animated_changes()`.
pub struct ElApp {
    key: String,
    body: El,
    fill_layout_bg: bool,
}

impl ElApp {
    /// Creates an [`ElApp`] wrapping `body`, draining collected overlays from [`UiCtx`] in
    /// [`Self::build`].
    pub fn new(body: El) -> Self {
        Self {
            key: "ep-app-root".into(),
            body,
            fill_layout_bg: true,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn transparent(mut self) -> Self {
        self.fill_layout_bg = false;
        self
    }

    /// Builds the root element from `&UiCtx`, draining its 4-tier overlay collector in
    /// `popups -> modals -> notifications -> messages` order and advancing `cx.finish_frame()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let overlays = cx.drain_overlays();
        let mut root = el().key(self.key).w_full().h_full().min_h(0.0);
        if self.fill_layout_bg {
            root = root.fill(cx.theme().bg_color_page);
        }
        let built = root
            .child(self.body.w_full().h_full().min_h(0.0).instant_changes())
            .children(overlays.into_elements());
        let paste_handlers = cx.drain_paste_handlers();
        let built = if paste_handlers.is_empty() {
            cx.host().clear_root_paste();
            built
        } else {
            cx.host().attach_root_paste(
                built,
                Rc::new(move |mut state, data, tx| {
                    for h in &paste_handlers {
                        h(state.reborrow(), &data, tx);
                    }
                }),
            )
        };
        let wf_handlers = cx.drain_window_focus_handlers();
        let built = if wf_handlers.is_empty() {
            built
        } else {
            built.on_window_focus_handler(rune::BoolHandler::from_erased(
                move |mut state, focused, tx| {
                    let mut needs_rebuild = false;
                    for h in &wf_handlers {
                        if h(state.reborrow(), focused, tx) {
                            needs_rebuild = true;
                        }
                    }
                    if !needs_rebuild {
                        tx.live_only();
                    }
                },
            ))
        };
        let _ = cx.finish_frame();
        cx.release_text_pool_snap();
        built
    }

    /// Convenience alias for [`crate::ime::handle_ime`] suitable for `AppSpec::on_ime`.
    pub fn handle_ime(
        store: &crate::store::WidgetStore,
        ime: &rune::Ime,
        tx: &mut rune::Tx,
    ) -> bool {
        crate::ime::handle_ime(store, ime, tx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{App, AppSpec, Env, row, text};

    #[test]
    fn font_tabular_shapes_with_equal_advance_width() {
        fn view_tabular(_: &(), cx: &mut Cx<()>) -> El {
            let theme = ElTheme::ide_dense();
            configure_cx(cx, &theme);
            let style = theme.font_tabular(14.0);
            row()
                .child(text("111.1").key("num-ones").font(style))
                .child(text("888.8").key("num-eights").font(style))
        }
        let app = App::new(AppSpec::new(
            "tabular-test",
            (400.0, 120.0),
            || (),
            view_tabular,
        ));
        let mut rt = app.headless_runtime((400.0, 120.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let width_of = |key: &str| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("expected `{key}`"))
                .rect[2]
        };
        let w1 = width_of("num-ones");
        let w8 = width_of("num-eights");
        assert!(w1 > 0.0 && w8 > 0.0);
        assert!(
            (w1 - w8).abs() < 0.5,
            "tabular numerals should keep equal advance width: 111.1={w1:.2}, 888.8={w8:.2}",
        );
    }

    #[test]
    fn default_font_stack_includes_cjk_and_emoji_fallbacks() {
        let (sans, mono) = default_font_families();
        assert!(!mono.is_empty());
        assert!(sans.contains("PingFang SC") || sans.contains("Microsoft YaHei"));
        assert!(sans.contains("Emoji"), "missing emoji fallback in `{sans}`");
    }
}
