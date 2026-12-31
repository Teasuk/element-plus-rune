//! Element Plus `2.14.10` `Breadcrumb` & `BreadcrumbItem` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/breadcrumb/`,
//! `.ref/element-plus/packages/theme-chalk/src/breadcrumb.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/breadcrumb-item.scss`.

use rune::{Anim, Cursor, Curve, Easing, El, TextStyle, TxHandler, el, row};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{IconSource, Slot};
use ep_tokens::theme::ElTheme;

/// Default text separator character matching Element Plus `BreadcrumbProps['separator']`.
pub const DEFAULT_SEPARATOR: &str = "/";

/// Horizontal margin on each side of a text separator (`margin: 0 9px`).
const TEXT_SEPARATOR_MARGIN_X: f32 = 9.0;

/// Horizontal margin on each side of an icon separator (`.el-icon { margin: 0 6px }`).
const ICON_SEPARATOR_MARGIN_X: f32 = 6.0;

/// Color transition duration matching `--el-transition-duration-fast` (`0.2s`).
const COLOR_TRANSITION_SECS: f32 = 0.20;

/// Element Plus `Breadcrumb` builder (`<el-breadcrumb>`).
pub struct Breadcrumb {
    key: Option<String>,
    separator: String,
    separator_icon: Option<IconSource>,
    aria_label: Option<String>,
    items: Vec<BreadcrumbItem>,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new()
    }
}

impl Breadcrumb {
    /// Creates a breadcrumb navigation trail with the default `"/"` separator.
    pub fn new() -> Self {
        Self {
            key: None,
            separator: String::from(DEFAULT_SEPARATOR),
            separator_icon: None,
            aria_label: None,
            items: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the separator text character(s) (defaults to `"/"`).
    ///
    /// Ignored when [`Self::separator_icon`] is provided, matching Element Plus `v-if`.
    pub fn separator(mut self, separator: impl Into<String>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Sets an official or custom [`IconSource`] as the separator, overriding [`Self::separator`].
    pub fn separator_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.separator_icon = Some(icon.into());
        self
    }

    /// Overrides the accessible `navigation` landmark label.
    ///
    /// When omitted (`None`), resolves lazily from `cx.locale().breadcrumb.label`.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Appends a single [`BreadcrumbItem`].
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`BreadcrumbItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Returns the configured separator text.
    pub fn separator_text(&self) -> &str {
        self.separator.as_str()
    }

    /// Returns the configured separator icon, if any.
    pub fn separator_icon_ref(&self) -> Option<&IconSource> {
        self.separator_icon.as_ref()
    }

    /// Builds the breadcrumb navigation using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let label = self
            .aria_label
            .unwrap_or_else(|| cx.locale().breadcrumb.label.clone());

        let mut root = row()
            .role("navigation")
            .label(label)
            .w_full()
            .min_w(0.0)
            .flex_wrap()
            .center_y();

        if let Some(ref k) = self.key {
            root = root.key(k.clone());
        }

        let total = self.items.len();
        let separator = self.separator;
        let separator_icon = self.separator_icon;
        let root_key = self.key;

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx + 1 == total;
            let fallback_item_key = root_key.as_deref().map(|k| format!("{k}/item-{idx}"));
            let sep_key = (!is_last).then(|| {
                item.key
                    .as_deref()
                    .map(|k| format!("{k}/sep"))
                    .or_else(|| root_key.as_deref().map(|k| format!("{k}/sep-{idx}")))
            }).flatten();

            let mut item_wrap = row().w_fit().center_y();
            let inner = item.build_with_state(cx, is_last, fallback_item_key);
            item_wrap = item_wrap.child(inner);

            if !is_last {
                let sep = build_separator(cx, theme, &separator, separator_icon.as_ref(), sep_key);
                item_wrap = item_wrap.child(sep);
            }

            root = root.child(item_wrap);
        }

        root
    }
}

/// Element Plus `BreadcrumbItem` builder (`<el-breadcrumb-item>`).
pub struct BreadcrumbItem {
    key: Option<String>,
    content: Slot,
    to: Option<String>,
    replace: bool,
    is_link: Option<bool>,
    press_handlers: Vec<TxHandler>,
}

impl BreadcrumbItem {
    /// Creates a breadcrumb item with text or custom [`Slot`] content.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            key: None,
            content: content.into(),
            to: None,
            replace: false,
            is_link: None,
            press_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the target route string (`to`).
    ///
    /// Non-empty values mark the item as a link when it is not the last item in the trail and
    /// display the route in a hover tooltip.
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// Sets whether navigation replaces the current history entry (`replace`).
    pub fn replace(mut self, replace: bool) -> Self {
        self.replace = replace;
        self
    }

    /// Explicitly forces or disables link styling (`is-link`).
    ///
    /// When omitted (`None`), link styling is enabled automatically if `to` is non-empty or a
    /// press handler is registered. The last item in a [`Breadcrumb`] is always styled as the
    /// current page.
    pub fn is_link(mut self, is_link: bool) -> Self {
        self.is_link = Some(is_link);
        self
    }

    /// Returns the trimmed non-empty target route, if set.
    pub fn resolved_target(&self) -> Option<&str> {
        self.to
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    /// Returns whether `replace` navigation mode is enabled.
    pub fn is_replace(&self) -> bool {
        self.replace
    }

    /// Registers a typed state mutation handler on press (active when not the last item).
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler on press (active when not the last item).
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler on press (active when not the last item).
    pub fn on_press_any(mut self, f: impl Fn(&mut rune::Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] on press (active when not the last item).
    pub fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.press_handlers.push(handler);
        self
    }

    /// Builds a standalone breadcrumb item (rendered as the current/last item with no separator).
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_with_state(cx, true, None)
    }

    fn build_with_state(self, cx: &UiCtx, is_last: bool, fallback_key: Option<String>) -> El {
        let theme = cx.theme();
        let active_to = self.resolved_target().map(str::to_owned);
        let has_handlers = !self.press_handlers.is_empty();
        let is_link_like = self.is_link.unwrap_or(active_to.is_some() || has_handlers);
        let interactive = !is_last && is_link_like;

        let font_weight = if interactive {
            theme.font_weight_bold
        } else {
            400.0
        };
        let font = TextStyle::new(theme.font_size_base, font_weight).lh(theme.font_size_base);
        let fg = if interactive {
            theme.text_color_primary
        } else {
            theme.text_color_regular
        };
        let hover_fg = interactive.then_some(theme.primary.base);

        let content_el = self.content.render_text_with(cx, |txt, _| {
            let mut t = rune::text(txt.to_owned()).font(font).color(fg);
            if let Some(hc) = hover_fg {
                t = t.group_color(hc);
            }
            t
        });

        let accessible_label = self
            .content
            .search_text()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .or_else(|| active_to.clone())
            .unwrap_or_else(|| String::from("Breadcrumb item"));

        let mut inner = row().w_fit().center_y().label(accessible_label);

        if let Some(key) = self.key.or(fallback_key) {
            inner = inner.key(key);
        }

        if interactive {
            inner = inner
                .role("link")
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, theme.primary.light_5);

            if let Some(to) = active_to {
                inner = inner.help(to);
            }

            if theme.motion {
                let ease = Curve::tween(COLOR_TRANSITION_SECS, Easing::EASE_IN_OUT);
                inner = inner.hover_motion(ease, ease);
            } else {
                inner = inner.hover_motion(Anim::INSTANT, Anim::INSTANT);
            }

            let handlers = self.press_handlers;
            if !handlers.is_empty() {
                inner = inner.on_press(TxHandler::from_erased(move |mut s, tx| {
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
            } else {
                inner = inner.on_press(TxHandler::any(|tx| tx.live_only()));
            }
        } else if is_last {
            inner = inner.cursor(Cursor::Text);
        }

        inner.child(content_el)
    }
}

fn build_separator(
    cx: &UiCtx,
    theme: &ElTheme,
    separator: &str,
    separator_icon: Option<&IconSource>,
    sep_key: Option<String>,
) -> El {
    let mut node = if let Some(icon) = separator_icon {
        row()
            .role("presentation")
            .px(ICON_SEPARATOR_MARGIN_X)
            .center_y()
            .child(
                ElIcon::new(icon.clone())
                    .size(theme.font_size_base)
                    .color(theme.text_color_placeholder)
                    .build(cx),
            )
    } else {
        row()
            .role("presentation")
            .px(TEXT_SEPARATOR_MARGIN_X)
            .center_y()
            .child(
                el().child(
                    rune::text(separator.to_owned())
                        .font(
                            TextStyle::new(theme.font_size_base, theme.font_weight_bold)
                                .lh(theme.font_size_base),
                        )
                        .color(theme.text_color_placeholder),
                ),
            )
    };

    if let Some(k) = sep_key {
        node = node.key(k);
    }

    node
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use ep_primitives::core_icons::ARROW_RIGHT;
    use ep_tokens::locale::ElLocale;

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let el = rt
            .elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("element `{key}` not found"));
        let r = if el.visible[2] > 0.0 && el.visible[3] > 0.0 {
            el.visible
        } else {
            el.rect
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
    fn breadcrumb_defaults_and_locale_label() {
        let bc = Breadcrumb::new();
        assert_eq!(bc.separator_text(), "/");
        assert!(bc.separator_icon_ref().is_none());

        let item = BreadcrumbItem::new("Home").to("  /home  ").replace(true);
        assert_eq!(item.resolved_target(), Some("/home"));
        assert!(item.is_replace());
        assert_eq!(BreadcrumbItem::new("Empty").to("   ").resolved_target(), None);

        fn view_en(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let locale = ElLocale::en_us();
            let cx = UiCtx::standalone_with(&theme, &locale);
            Breadcrumb::new()
                .key("bc-en")
                .item(BreadcrumbItem::new("Home"))
                .build(&cx)
        }

        let mut rt_en = Runtime::new((), view_en, (320.0, 60.0), Env::new(true, 1.0));
        rt_en.frame(0.0);
        let nav_en = rt_en
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("bc-en"))
            .unwrap();
        assert_eq!(nav_en.role, "navigation");
        assert_eq!(nav_en.label.as_deref(), Some("Breadcrumb"));

        fn view_zh(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let locale = ElLocale::zh_cn();
            let cx = UiCtx::standalone_with(&theme, &locale);
            Breadcrumb::new()
                .key("bc-zh")
                .aria_label("当前位置")
                .item(BreadcrumbItem::new("首页"))
                .build(&cx)
        }

        let mut rt_zh = Runtime::new((), view_zh, (320.0, 60.0), Env::new(true, 1.0));
        rt_zh.frame(0.0);
        let nav_zh = rt_zh
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("bc-zh"))
            .unwrap();
        assert_eq!(nav_zh.label.as_deref(), Some("当前位置"));

        fn view_zh_default(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let locale = ElLocale::zh_cn();
            let cx = UiCtx::standalone_with(&theme, &locale);
            Breadcrumb::new()
                .key("bc-zh-def")
                .item(BreadcrumbItem::new("首页"))
                .build(&cx)
        }

        let mut rt_zh_def = Runtime::new((), view_zh_default, (320.0, 60.0), Env::new(true, 1.0));
        rt_zh_def.frame(0.0);
        let nav_zh_def = rt_zh_def
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("bc-zh-def"))
            .unwrap();
        assert_eq!(nav_zh_def.label.as_deref(), Some("面包屑"));
    }

    #[test]
    fn breadcrumb_renders_basic_links_last_item_and_press_handling() {
        struct St {
            clicks: usize,
            any_clicks: Rc<Cell<usize>>,
        }

        fn view(st: &St, _: &mut Cx<St>) -> El {
            let theme = ElTheme::light();
            let cx = UiCtx::standalone(&theme);
            let any_clicks = Rc::clone(&st.any_clicks);
            let any_clicks_last = Rc::clone(&st.any_clicks);
            col().size(640.0, 80.0).child(
                Breadcrumb::new()
                    .key("bc-basic")
                    .items([
                        BreadcrumbItem::new("homepage")
                            .key("bc-home")
                            .to("/")
                            .on_press(|s: &mut St| s.clicks += 1),
                        BreadcrumbItem::new("promotion management")
                            .key("bc-mgmt")
                            .is_link(true)
                            .on_press_any(move |_| {
                                any_clicks.set(any_clicks.get() + 1);
                            }),
                        BreadcrumbItem::new("promotion list").key("bc-list"),
                        BreadcrumbItem::new("promotion detail")
                            .key("bc-detail")
                            .to("/detail")
                            .on_press(|s: &mut St| s.clicks += 100)
                            .on_press_any(move |_| {
                                any_clicks_last.set(any_clicks_last.get() + 100);
                            }),
                    ])
                    .build(&cx),
            )
        }

        let any_clicks = Rc::new(Cell::new(0));
        let mut rt = Runtime::new(
            St {
                clicks: 0,
                any_clicks: Rc::clone(&any_clicks),
            },
            view,
            (640.0, 80.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k));
        assert_eq!(by_key("bc-home").unwrap().role, "link");
        assert_eq!(by_key("bc-mgmt").unwrap().role, "link");
        assert_ne!(by_key("bc-list").unwrap().role, "link");
        assert_ne!(by_key("bc-detail").unwrap().role, "link");

        // 4 items => 3 separators, none after the last item.
        assert!(by_key("bc-home/sep").is_some());
        assert!(by_key("bc-mgmt/sep").is_some());
        assert!(by_key("bc-list/sep").is_some());
        assert!(by_key("bc-detail/sep").is_none());

        click_key(&mut rt, "bc-home");
        assert_eq!(rt.state.clicks, 1);

        click_key(&mut rt, "bc-mgmt");
        assert_eq!(any_clicks.get(), 1);

        // Last/current item and non-link item do not fire handlers.
        click_key(&mut rt, "bc-list");
        click_key(&mut rt, "bc-detail");
        assert_eq!(rt.state.clicks, 1);
        assert_eq!(any_clicks.get(), 1);
    }

    #[test]
    fn breadcrumb_separator_icon_and_single_item() {
        fn view(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::dark();
            let cx = UiCtx::standalone(&theme);
            col()
                .size(640.0, 120.0)
                .gap(12.0)
                .child(
                    Breadcrumb::new()
                        .key("bc-icon")
                        .separator("?")
                        .separator_icon(&ARROW_RIGHT)
                        .items([
                            BreadcrumbItem::new("homepage").key("ic-home").to("/"),
                            BreadcrumbItem::new("detail").key("ic-detail"),
                        ])
                        .build(&cx),
                )
                .child(
                    Breadcrumb::new()
                        .key("bc-single")
                        .item(BreadcrumbItem::new("Only").key("only-item"))
                        .build(&cx),
                )
                .child(BreadcrumbItem::new("Standalone").key("standalone-item").build(&cx))
        }

        let mut rt = Runtime::new((), view, (640.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("ic-home/sep")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("ic-detail/sep")));
        assert!(els.iter().all(|e| e.key.as_deref() != Some("only-item/sep")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("standalone-item")));
    }
}
