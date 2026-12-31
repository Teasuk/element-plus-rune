//! Element Plus `2.14.10` `PageHeader` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/page-header/` and
//! `.ref/element-plus/packages/theme-chalk/src/page-header.scss`.

use rune::{
    Cursor, Curve, Easing, El, Orientation, TextStyle, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_LEFT, ElIcon};
use ep_primitives::primitives::{IconSource, Slot};
use ep_tokens::theme::ElTheme;

/// Header row line height (`line-height: 24px` in `page-header.scss`).
const HEADER_LINE_HEIGHT: f32 = 24.0;
/// Back icon size (`font-size: 16px` in `page-header.scss`).
const BACK_ICON_SIZE: f32 = 16.0;
/// Gap between back icon and back title (`margin-right: 10px` in `page-header.scss`).
const BACK_ICON_GAP: f32 = 10.0;
/// Horizontal margin on each side of the vertical divider (`margin: 0 16px` in `page-header.scss`).
const DIVIDER_MARGIN_X: f32 = 16.0;
/// Vertical gap between breadcrumb/header/main sections (`margin-bottom/top: 16px`).
const SECTION_GAP: f32 = 16.0;
/// Minimum horizontal spacing between left header group and extra slot on desktop
/// (`margin-right: 40px` in `page-header.scss`).
const LEFT_EXTRA_GAP: f32 = 40.0;
/// Vertical/wrap gap inside the header row for narrow viewports.
const HEADER_WRAP_GAP: f32 = 12.0;

/// Element Plus `PageHeader` builder (`<el-page-header>`).
///
/// Displays a compact navigation header with an optional breadcrumb trail, clickable back control
/// (icon + localized title), vertical separator, main content slot, optional right-aligned extra
/// actions, and optional main body section separated by a `1px` top border.
pub struct PageHeader {
    key: Option<String>,
    icon: Option<IconSource>,
    title: Option<String>,
    content: Option<Slot>,
    extra: Option<Slot>,
    breadcrumb: Option<El>,
    main: Option<El>,
    back_handlers: Vec<TxHandler>,
}

impl Default for PageHeader {
    fn default() -> Self {
        Self::new()
    }
}

impl PageHeader {
    /// Creates a [`PageHeader`] with the default `ARROW_LEFT` icon and lazily resolved locale
    /// title (`cx.locale().page_header.title`).
    pub fn new() -> Self {
        Self {
            key: None,
            icon: Some(IconSource::Static(&ARROW_LEFT)),
            title: None,
            content: None,
            extra: None,
            breadcrumb: None,
            main: None,
            back_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key on the root node (and derived keys on sub-parts).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets a custom leading icon for the back button.
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Explicitly sets or clears the leading icon (`None` hides the icon).
    pub fn icon_opt(mut self, icon: Option<IconSource>) -> Self {
        self.icon = icon;
        self
    }

    /// Hides the leading icon on the back button (matching `icon=""` in Element Plus).
    pub fn no_icon(mut self) -> Self {
        self.icon = None;
        self
    }

    /// Overrides the back button title. Empty strings or `None` fall back lazily to
    /// `cx.locale().page_header.title` in [`Self::build`].
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the header content slot (rendered after the vertical divider at `18px`).
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets the right-aligned extra operation slot in the header row.
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    /// Sets the optional breadcrumb element displayed above the header row.
    pub fn breadcrumb(mut self, breadcrumb: El) -> Self {
        self.breadcrumb = Some(breadcrumb);
        self
    }

    /// Sets the optional main content element displayed below the header row with a `1px` top
    /// border (`border_color_light`).
    pub fn main(mut self, main: El) -> Self {
        self.main = Some(main);
        self
    }

    /// Registers a typed state mutation handler triggered when the back control is pressed.
    pub fn on_back<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.back_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler triggered when the back control is pressed.
    pub fn on_back_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.back_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler triggered when the back control is pressed.
    pub fn on_back_any(mut self, f: impl Fn(&mut rune::Tx) + 'static) -> Self {
        self.back_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] triggered when the back control is pressed.
    pub fn on_back_handler(mut self, handler: TxHandler) -> Self {
        self.back_handlers.push(handler);
        self
    }

    /// Builds the page header element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let resolved_title =
            resolve_title(self.title.as_deref(), cx.locale().page_header.title.as_str());
        let root_key = self.key;
        let has_extra = self.extra.is_some();

        let mut root = col().w_full().min_w(0.0).gap(SECTION_GAP);
        if let Some(ref k) = root_key {
            root = root.key(k.clone());
        }

        if let Some(bc) = self.breadcrumb {
            let mut bc_wrap = col().w_full().min_w(0.0).child(bc);
            if let Some(ref k) = root_key {
                bc_wrap = bc_wrap.key(format!("{k}/breadcrumb"));
            }
            root = root.child(bc_wrap);
        }

        // Back button (`el-page-header__back`): keyboard-focus-only, hover tints icon + title.
        let hover_fg = theme.primary.base;
        let fg = theme.text_color_primary;
        let ease = if theme.motion {
            Curve::tween(0.10, Easing::EASE_IN_OUT)
        } else {
            Curve::tween(0.0, Easing::LINEAR)
        };

        let mut back_btn = row()
            .role("button")
            .w_fit()
            .shrink_by(0.0)
            .center_y()
            .label(resolved_title.to_owned())
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .hover_motion(ease, ease)
            .focus_ring(2.0, 1.0, theme.primary.light_5);
        if self.icon.is_some() {
            back_btn = back_btn.gap(BACK_ICON_GAP);
        }
        if let Some(ref k) = root_key {
            back_btn = back_btn.key(format!("{k}/back"));
        }

        if let Some(ic) = self.icon {
            let mut ic_wrap = row()
                .shrink_by(0.0)
                .center()
                .child(
                    ElIcon::new(ic)
                        .size(BACK_ICON_SIZE)
                        .color(fg)
                        .group_color(hover_fg)
                        .build(cx),
                );
            if let Some(ref k) = root_key {
                ic_wrap = ic_wrap.key(format!("{k}/icon"));
            }
            back_btn = back_btn.child(ic_wrap);
        }

        let mut title_el = text(resolved_title.to_owned())
            .font(title_style(theme))
            .color(fg)
            .group_color(hover_fg);
        if let Some(ref k) = root_key {
            title_el = title_el.key(format!("{k}/title"));
        }
        back_btn = back_btn.child(title_el);

        let handlers = self.back_handlers;
        if !handlers.is_empty() {
            back_btn = back_btn.on_press(TxHandler::from_erased(move |mut s, tx| {
                for h in &handlers {
                    h.call(s.reborrow(), tx);
                }
            }));
        } else {
            back_btn = back_btn.on_press(TxHandler::any(|tx| tx.live_only()));
        }

        // Left group: back control + vertical divider + content slot.
        let mut left = row().min_w(0.0).center_y().child(back_btn);
        if let Some(ref k) = root_key {
            left = left.key(format!("{k}/left"));
        }
        if has_extra && !theme.screens().is_mobile() {
            left = left.mr((LEFT_EXTRA_GAP - HEADER_WRAP_GAP).max(0.0));
        }

        if let Some(content_slot) = self.content {
            let mut divider = el()
                .w(1.0)
                .h(theme.font_size_base)
                .mx(DIVIDER_MARGIN_X)
                .shrink_by(0.0)
                .fill(theme.border_color)
                .role("separator")
                .orientation(Orientation::Vertical);
            if let Some(ref k) = root_key {
                divider = divider.key(format!("{k}/divider"));
            }

            let rendered_content =
                content_slot.render_styled(cx, content_style(theme), theme.text_color_primary);
            let mut content_wrap = row()
                .min_w(0.0)
                .center_y()
                .color(theme.text_color_primary)
                .child(rendered_content);
            if let Some(ref k) = root_key {
                content_wrap = content_wrap.key(format!("{k}/content"));
            }

            left = left.child(divider).child(content_wrap);
        }

        let mut header = row()
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .justify_between()
            .center_y()
            .gap(HEADER_WRAP_GAP)
            .child(left);
        if let Some(ref k) = root_key {
            header = header.key(format!("{k}/header"));
        }

        if let Some(extra_slot) = self.extra {
            let rendered_extra =
                extra_slot.render_styled(cx, theme.font_base(), theme.text_color_regular);
            let mut extra_wrap = row()
                .shrink_by(0.0)
                .center_y()
                .color(theme.text_color_regular)
                .child(rendered_extra);
            if let Some(ref k) = root_key {
                extra_wrap = extra_wrap.key(format!("{k}/extra"));
            }
            header = header.child(extra_wrap);
        }

        root = root.child(header);

        if let Some(main_el) = self.main {
            let mut main_wrap = col()
                .w_full()
                .min_w(0.0)
                .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_light)
                .child(main_el);
            if let Some(ref k) = root_key {
                main_wrap = main_wrap.key(format!("{k}/main"));
            }
            root = root.child(main_wrap);
        }

        root
    }
}

fn resolve_title<'a>(title: Option<&'a str>, locale_default: &'a str) -> &'a str {
    title.filter(|s| !s.is_empty()).unwrap_or(locale_default)
}

fn title_style(theme: &ElTheme) -> TextStyle {
    TextStyle::new(theme.font_size_base, theme.font_weight_primary).lh(HEADER_LINE_HEIGHT)
}

fn content_style(theme: &ElTheme) -> TextStyle {
    TextStyle::new(theme.font_size_large, 400.0).lh(HEADER_LINE_HEIGHT)
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, row};

    use super::*;
    use ep_primitives::icons::BACK;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ElTheme;

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let target = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        let r = if target.visible[2] > 0.0 && target.visible[3] > 0.0 {
            target.visible
        } else {
            target.rect
        };
        let x = r[0] + r[2] * 0.5;
        let y = r[1] + r[3] * 0.5;
        rt.pointer_move(x, y);
        let _ = rt.frame(1.0 / 60.0);
        rt.pointer_down(x, y);
        let _ = rt.frame(1.0 / 60.0);
        rt.pointer_up(x, y);
        let _ = rt.frame(1.0 / 60.0);
    }

    #[test]
    fn defaults_and_locale_lazy_resolution() {
        let ph = PageHeader::new();
        assert_eq!(ph.icon, Some(IconSource::Static(&ARROW_LEFT)));
        assert!(ph.title.is_none());
        assert!(ph.content.is_none());
        assert!(ph.extra.is_none());
        assert!(ph.breadcrumb.is_none());
        assert!(ph.main.is_none());

        let en = ElLocale::en_us();
        let zh = ElLocale::zh_cn();
        assert_eq!(resolve_title(None, &en.page_header.title), "Back");
        assert_eq!(resolve_title(Some(""), &en.page_header.title), "Back");
        assert_eq!(resolve_title(None, &zh.page_header.title), "返回");
        assert_eq!(resolve_title(Some("Details"), &zh.page_header.title), "Details");

        let custom = PageHeader::new().icon(&BACK);
        assert_eq!(custom.icon, Some(IconSource::Static(&BACK)));
        let hidden = PageHeader::new().no_icon();
        assert!(hidden.icon.is_none());
    }

    #[test]
    fn renders_back_button_divider_and_content_and_triggers_composed_callbacks() {
        #[derive(Default)]
        struct St {
            back_clicks: usize,
        }

        fn view(_: &St, _: &mut Cx<St>) -> El {
            let light = ElTheme::light();
            let cx = UiCtx::standalone(&light);
            col().w(640.0).child(
                PageHeader::new()
                    .key("ph")
                    .content("Title")
                    .on_back(|s: &mut St| s.back_clicks += 1)
                    .on_back_any(|_| {})
                    .build(&cx),
            )
        }

        let mut rt = Runtime::new(St::default(), view, (640.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
        let light = ElTheme::light();

        let back = by_key("ph/back");
        assert_eq!(back.role, "button");
        assert_eq!(back.label.as_deref(), Some("Back"));

        assert!(els.iter().any(|e| e.key.as_deref() == Some("ph/icon")));
        let title_el = by_key("ph/title");
        assert_eq!(title_el.text.as_deref(), Some("Back"));

        let divider = by_key("ph/divider");
        assert_eq!(divider.role, "separator");
        assert_eq!(divider.fill, light.border_color);
        assert_eq!(divider.rect[2], 1.0);
        assert_eq!(divider.rect[3], light.font_size_base);

        assert!(els.iter().any(|e| e.text.as_deref() == Some("Title")));

        click_key(&mut rt, "ph/back");
        assert_eq!(rt.state.back_clicks, 1);
    }

    #[test]
    fn renders_no_icon_custom_icon_breadcrumb_extra_and_main() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let light = ElTheme::light();
            let cx = UiCtx::standalone(&light);
            col()
                .w(680.0)
                .gap(24.0)
                .child(
                    PageHeader::new()
                        .key("ph-no-icon")
                        .no_icon()
                        .content("Plain")
                        .build(&cx),
                )
                .child(
                    PageHeader::new()
                        .key("ph-full")
                        .icon(&BACK)
                        .title("Return")
                        .breadcrumb(row().key("bc-node").child(text("home / route")))
                        .content("Detail")
                        .extra(row().key("extra-node").child(text("Edit")))
                        .main(col().key("main-node").child(text("Body content")))
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (680.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;

        assert!(
            els.iter().all(|e| e.key.as_deref() != Some("ph-no-icon/icon")),
            "no_icon() must omit the back icon wrapper"
        );
        assert!(els.iter().all(|e| e.key.as_deref() != Some("ph-no-icon/breadcrumb")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("ph-no-icon/extra")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("ph-no-icon/main")));

        assert!(els.iter().any(|e| e.key.as_deref() == Some("ph-full/icon")));
        let bc_rect = rect_of("ph-full/breadcrumb");
        let hdr_rect = rect_of("ph-full/header");
        let main_rect = rect_of("ph-full/main");
        assert!(bc_rect[1] < hdr_rect[1]);
        assert!(hdr_rect[1] < main_rect[1]);

        let left_rect = rect_of("ph-full/left");
        let extra_rect = rect_of("ph-full/extra");
        assert!(extra_rect[0] > left_rect[0] + left_rect[2]);
    }

    #[test]
    fn zh_cn_locale_resolves_back_title_in_dark_theme() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let dark = ElTheme::dark();
            let zh = ElLocale::zh_cn();
            let cx = UiCtx::standalone_with(&dark, &zh);
            col().w(480.0).child(
                PageHeader::new()
                    .key("ph-zh")
                    .content("详情标题")
                    .build(&cx),
            )
        }

        let mut rt = Runtime::new(St, view, (480.0, 100.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let back = els
            .iter()
            .find(|e| e.key.as_deref() == Some("ph-zh/back"))
            .unwrap();
        assert_eq!(back.label.as_deref(), Some("返回"));
        let title_el = els
            .iter()
            .find(|e| e.key.as_deref() == Some("ph-zh/title"))
            .unwrap();
        assert_eq!(title_el.text.as_deref(), Some("返回"));
    }
}
