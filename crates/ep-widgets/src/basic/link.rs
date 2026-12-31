//! Element Plus `2.14.10` `Link` (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/link/` and
//! `.ref/element-plus/packages/theme-chalk/src/link.scss`.

use rune::{Anim, Color, Cursor, Curve, Easing, El, TxHandler, el, row};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{IconSource, Slot};
use ep_tokens::theme::{ElColorRamp, ElTheme, LinkTypeConfig, LinkUnderlineConfig};

const ICON_GAP: f32 = 6.0;
const UNDERLINE_THICKNESS: f32 = 1.0;

/// Semantic link type matching Element Plus `LinkProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkType {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

/// Underline visibility mode matching Element Plus `LinkProps['underline']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkUnderline {
    /// Always display the `1px` bottom underline (`underline="always"`).
    Always,
    /// Display the `1px` bottom underline only while hovered (`underline="hover"`, default).
    #[default]
    Hover,
    /// Never display an underline (`underline="never"`).
    Never,
}

/// Element Plus `Link` builder (`<el-link>`).
pub struct Link {
    key: Option<String>,
    content: Slot,
    link_type: Option<LinkType>,
    underline: Option<LinkUnderline>,
    disabled: bool,
    icon: Option<IconSource>,
    icon_right: bool,
    href: Option<String>,
    target: String,
    press_handlers: Vec<TxHandler>,
}

impl Link {
    /// Creates a link with text or custom [`Slot`] content.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            key: None,
            content: content.into(),
            link_type: None,
            underline: None,
            disabled: false,
            icon: None,
            icon_right: false,
            href: None,
            target: String::from("_self"),
            press_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`LinkType`].
    pub fn link_type(mut self, ty: LinkType) -> Self {
        self.link_type = Some(ty);
        self
    }

    /// Shorthand for [`LinkType::Primary`].
    pub fn primary(mut self) -> Self {
        self.link_type = Some(LinkType::Primary);
        self
    }

    /// Shorthand for [`LinkType::Success`].
    pub fn success(mut self) -> Self {
        self.link_type = Some(LinkType::Success);
        self
    }

    /// Shorthand for [`LinkType::Warning`].
    pub fn warning(mut self) -> Self {
        self.link_type = Some(LinkType::Warning);
        self
    }

    /// Shorthand for [`LinkType::Danger`].
    pub fn danger(mut self) -> Self {
        self.link_type = Some(LinkType::Danger);
        self
    }

    /// Shorthand for [`LinkType::Info`].
    pub fn info(mut self) -> Self {
        self.link_type = Some(LinkType::Info);
        self
    }

    /// Sets when the `1px` bottom underline is shown (`Always`, `Hover`, or `Never`).
    pub fn underline(mut self, underline: LinkUnderline) -> Self {
        self.underline = Some(underline);
        self
    }

    /// Disables pointer interaction, focus, underline hover, and suppresses `href`/`target`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches an official or custom [`IconSource`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Places the icon after the content slot (`el-icon--right`).
    pub fn icon_right(mut self, right: bool) -> Self {
        self.icon_right = right;
        self
    }

    /// Sets the hyperlink destination URL (suppressed while disabled or empty).
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Sets the hyperlink target attribute (defaults to `"_self"`, suppressed while disabled or
    /// when `href` is empty).
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = target.into();
        self
    }

    /// Returns the active `(href, target)` pair when enabled with a non-empty `href`, mirroring
    /// Element Plus `:href="disabled || !href ? undefined : href"`.
    pub fn resolved_target(&self) -> Option<(&str, &str)> {
        if self.disabled {
            return None;
        }
        let clean = self.href.as_deref().map(str::trim).filter(|s| !s.is_empty())?;
        Some((clean, self.target.as_str()))
    }

    /// Registers a typed state mutation handler on press.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler on press.
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler on press.
    pub fn on_press_any(mut self, f: impl Fn(&mut rune::Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] on press.
    pub fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.press_handlers.push(handler);
        self
    }

    /// Builds the link using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let link_cfg = &theme.component_config.link;
        let effective_type = self.link_type.unwrap_or_else(|| match link_cfg.type_name {
            Some(LinkTypeConfig::Default) | None => LinkType::Default,
            Some(LinkTypeConfig::Primary) => LinkType::Primary,
            Some(LinkTypeConfig::Success) => LinkType::Success,
            Some(LinkTypeConfig::Warning) => LinkType::Warning,
            Some(LinkTypeConfig::Danger) => LinkType::Danger,
            Some(LinkTypeConfig::Info) => LinkType::Info,
        });
        let effective_underline = self.underline.unwrap_or_else(|| match link_cfg.underline {
            Some(LinkUnderlineConfig::Always) => LinkUnderline::Always,
            Some(LinkUnderlineConfig::Hover) | None => LinkUnderline::Hover,
            Some(LinkUnderlineConfig::Never) => LinkUnderline::Never,
        });
        let disabled = self.disabled;
        let interactive = !disabled;
        let colors = resolve_link_colors(theme, effective_type);
        let fg_initial = if disabled {
            colors.disabled_fg
        } else {
            colors.fg
        };
        let hover_tint =
            (interactive && colors.hover_fg != fg_initial).then_some(colors.hover_fg);
        let font = theme.font_strong();
        let icon_size = theme.font_size_base;
        let active_href = self.resolved_target().map(|(h, _)| h.to_owned());

        let mut container = row()
            .role("link")
            .w_fit()
            .center_y()
            .gap(ICON_GAP)
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if let Some(ref key) = self.key {
            container = container.key(key.clone());
        }

        if let Some(href) = &active_href {
            container = container.help(href.clone());
        }

        if interactive {
            container = container
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, colors.outline_color);
            if theme.motion {
                let ease = Curve::tween(0.10, Easing::EASE_IN_OUT);
                container = container.hover_motion(ease, ease);
            } else {
                container = container.hover_motion(Anim::INSTANT, Anim::INSTANT);
            }
        } else {
            container = container.cursor(Cursor::NotAllowed).disabled(true);
        }

        let accessible_label = self
            .content
            .search_text()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .or(active_href)
            .or_else(|| self.icon.as_ref().and_then(IconSource::name).map(str::to_owned))
            .unwrap_or_else(|| String::from("Link"));
        container = container.label(accessible_label);

        let icon_el = self.icon.map(|ic| {
            let mut builder = ElIcon::new(ic).size(icon_size).color(fg_initial);
            if let Some(hc) = hover_tint {
                builder = builder.group_color(hc);
            }
            builder.build(cx)
        });

        let content_is_empty = self.content.as_text().is_some_and(str::is_empty);
        let content_el = (!content_is_empty).then(|| {
            self.content.render_text_with(cx, |txt, _| {
                let mut t = rune::text(txt.to_owned()).font(font).color(fg_initial);
                if let Some(hc) = hover_tint {
                    t = t.group_color(hc);
                }
                t
            })
        });

        match (icon_el, content_el, self.icon_right) {
            (Some(ic), Some(ct), false) => container = container.child(ic).child(ct),
            (Some(ic), Some(ct), true) => container = container.child(ct).child(ic),
            (Some(ic), None, _) => container = container.child(ic),
            (None, Some(ct), _) => container = container.child(ct),
            (None, None, _) => {}
        }

        let underline_el = match (effective_underline, disabled) {
            (LinkUnderline::Always, true) => Some(
                el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(UNDERLINE_THICKNESS)
                    .fill(colors.disabled_fg),
            ),
            (LinkUnderline::Always, false) => Some(
                el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(UNDERLINE_THICKNESS)
                    .fill(colors.fg)
                    .group_fill(colors.hover_fg),
            ),
            (LinkUnderline::Hover, false) => Some(
                el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(UNDERLINE_THICKNESS)
                    .fill(colors.hover_fg.alpha(0.0))
                    .group_fill(colors.hover_fg),
            ),
            (LinkUnderline::Hover, true) | (LinkUnderline::Never, _) => None,
        };
        if let Some(mut bar) = underline_el {
            if let Some(ref k) = self.key {
                bar = bar.key(format!("{k}/underline"));
            }
            container = container.child(bar);
        }

        if interactive {
            let handlers = self.press_handlers;
            if !handlers.is_empty() {
                container = container.on_press(TxHandler::from_erased(move |mut s, tx| {
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
            } else {
                container = container.on_press(TxHandler::any(|tx| tx.live_only()));
            }
        }

        container
    }
}

struct LinkColors {
    fg: Color,
    hover_fg: Color,
    disabled_fg: Color,
    outline_color: Color,
}

fn ramp_for_type(theme: &ElTheme, ty: LinkType) -> Option<ElColorRamp> {
    match ty {
        LinkType::Default => None,
        LinkType::Primary => Some(theme.primary),
        LinkType::Success => Some(theme.success),
        LinkType::Warning => Some(theme.warning),
        LinkType::Danger => Some(theme.danger),
        LinkType::Info => Some(theme.info),
    }
}

fn resolve_link_colors(theme: &ElTheme, ty: LinkType) -> LinkColors {
    match ramp_for_type(theme, ty) {
        Some(r) => LinkColors {
            fg: r.base,
            hover_fg: r.light_3,
            disabled_fg: r.light_5,
            outline_color: r.light_5,
        },
        None => LinkColors {
            fg: theme.text_color_regular,
            hover_fg: theme.primary.base,
            disabled_fg: theme.text_color_placeholder,
            outline_color: theme.primary.light_5,
        },
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use ep_tokens::types::to_hex;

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
    fn link_colors_match_element_plus_light_and_dark() {
        let light = ElTheme::light();
        let def = resolve_link_colors(&light, LinkType::Default);
        assert_eq!(to_hex(def.fg), "#606266");
        assert_eq!(to_hex(def.hover_fg), "#409EFF");
        assert_eq!(to_hex(def.disabled_fg), "#A8ABB2");

        for (ty, ramp) in [
            (LinkType::Primary, light.primary),
            (LinkType::Success, light.success),
            (LinkType::Warning, light.warning),
            (LinkType::Danger, light.danger),
            (LinkType::Info, light.info),
        ] {
            let c = resolve_link_colors(&light, ty);
            assert_eq!(to_hex(c.fg), to_hex(ramp.base));
            assert_eq!(to_hex(c.hover_fg), to_hex(ramp.light_3));
            assert_eq!(to_hex(c.disabled_fg), to_hex(ramp.light_5));
        }

        let dark = ElTheme::dark();
        let dark_def = resolve_link_colors(&dark, LinkType::Default);
        assert_eq!(to_hex(dark_def.fg), to_hex(dark.text_color_regular));
        assert_eq!(to_hex(dark_def.hover_fg), to_hex(dark.primary.base));
        assert_eq!(
            to_hex(dark_def.disabled_fg),
            to_hex(dark.text_color_placeholder)
        );

        for (ty, ramp) in [
            (LinkType::Primary, dark.primary),
            (LinkType::Success, dark.success),
            (LinkType::Warning, dark.warning),
            (LinkType::Danger, dark.danger),
            (LinkType::Info, dark.info),
        ] {
            let c = resolve_link_colors(&dark, ty);
            assert_eq!(to_hex(c.fg), to_hex(ramp.base));
            assert_eq!(to_hex(c.hover_fg), to_hex(ramp.light_3));
            assert_eq!(to_hex(c.disabled_fg), to_hex(ramp.light_5));
        }
    }

    #[test]
    fn link_href_target_respects_disabled_and_empty() {
        assert_eq!(Link::new("Docs").resolved_target(), None);
        assert_eq!(Link::new("Docs").href("   ").resolved_target(), None);
        assert_eq!(
            Link::new("Docs")
                .href("https://element-plus.org")
                .resolved_target(),
            Some(("https://element-plus.org", "_self"))
        );
        assert_eq!(
            Link::new("Docs")
                .href("https://element-plus.org")
                .target("_blank")
                .resolved_target(),
            Some(("https://element-plus.org", "_blank"))
        );
        assert_eq!(
            Link::new("Docs")
                .href("https://element-plus.org")
                .target("_blank")
                .disabled(true)
                .resolved_target(),
            None
        );
    }

    #[test]
    fn link_renders_variants_icons_underline_and_press_handling() {
        #[derive(Default)]
        struct St {
            clicks: usize,
        }

        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            col()
                .size(400.0, 260.0)
                .gap(8.0)
                .child(Link::new("Edit").key("lnk-plain").build(&cx))
                .child(
                    Link::new("Edit")
                        .icon(&ep_primitives::icons::EDIT)
                        .underline(LinkUnderline::Always)
                        .key("lnk-icon")
                        .build(&cx),
                )
                .child(
                    Link::new("Check")
                        .icon(&ep_primitives::icons::VIEW)
                        .icon_right(true)
                        .underline(LinkUnderline::Never)
                        .key("lnk-trailing")
                        .build(&cx),
                )
                .child(
                    Link::new("Action")
                        .primary()
                        .href("https://element-plus.org")
                        .target("_blank")
                        .key("lnk-action")
                        .on_press(|s: &mut St| s.clicks += 1)
                        .build(&cx),
                )
                .child(
                    Link::new("Disabled")
                        .danger()
                        .disabled(true)
                        .underline(LinkUnderline::Always)
                        .key("lnk-disabled")
                        .on_press(|s: &mut St| s.clicks += 100)
                        .build(&cx),
                )
                .child(
                    Link::new(
                        Slot::render(|_| rune::text("Custom").key("lnk-custom-inner"))
                            .with_search_text("Custom"),
                    )
                    .success()
                    .key("lnk-custom")
                    .build(&cx),
                )
        }

        let mut rt = Runtime::new(St::default(), view, (400.0, 260.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let rect_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect;
        let w_of = |k: &str| rect_of(k)[2];
        assert!(w_of("lnk-icon") > w_of("lnk-plain") + ICON_GAP + 10.0);

        // Verify Always underline spans full link width flush against the bottom edge.
        for link_key in ["lnk-icon", "lnk-disabled"] {
            let lr = rect_of(link_key);
            let ur = rect_of(&format!("{link_key}/underline"));
            assert!((ur[0] - lr[0]).abs() < 0.5, "{link_key} underline left: {ur:?} vs {lr:?}");
            assert!((ur[2] - lr[2]).abs() < 0.5, "{link_key} underline width: {ur:?} vs {lr:?}");
            assert!((ur[3] - UNDERLINE_THICKNESS).abs() < 0.1, "{link_key} underline h: {ur:?}");
            assert!(
                ((ur[1] + ur[3]) - (lr[1] + lr[3])).abs() < 0.5,
                "{link_key} underline bottom: {ur:?} vs {lr:?}"
            );
        }
        assert!(
            els.iter().all(|e| e.key.as_deref() != Some("lnk-trailing/underline")),
            "LinkUnderline::Never must omit underline bar"
        );
        assert!(els.iter().any(|e| e.key.as_deref() == Some("lnk-custom-inner")));
        assert_eq!(
            els.iter()
                .find(|e| e.key.as_deref() == Some("lnk-action"))
                .and_then(|e| e.label.as_deref()),
            Some("Action")
        );

        click_key(&mut rt, "lnk-action");
        assert_eq!(rt.state.clicks, 1);

        click_key(&mut rt, "lnk-disabled");
        assert_eq!(rt.state.clicks, 1);
    }

    #[test]
    fn link_inherits_config_provider_defaults_unless_explicit() {
        use ep_tokens::theme::{ConfigProvider as ThemeCfg, LinkConfig};

        let themed = ThemeCfg::new()
            .link_config(
                LinkConfig::new()
                    .link_type(LinkTypeConfig::Success)
                    .underline(LinkUnderlineConfig::Always),
            )
            .resolve();

        fn view(st: &ElTheme, _: &mut Cx<ElTheme>) -> El {
            let cx = UiCtx::standalone(st);
            col()
                .size(300.0, 120.0)
                .gap(8.0)
                .child(Link::new("Inherited").key("lnk-inh").build(&cx))
                .child(
                    Link::new("Explicit")
                        .danger()
                        .underline(LinkUnderline::Never)
                        .key("lnk-exp")
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(themed, view, (300.0, 120.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        assert!(
            els.iter().any(|e| e.key.as_deref() == Some("lnk-inh/underline")),
            "Link without explicit underline should inherit Always from ConfigProvider"
        );
        assert!(
            els.iter().all(|e| e.key.as_deref() != Some("lnk-exp/underline")),
            "Explicit LinkUnderline::Never must override ConfigProvider"
        );
    }
}
