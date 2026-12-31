//! Shared floating menu card, row, divider, and group header primitives with instant hover
//! transitions (`Anim::INSTANT`, `Spring::NONE`) eliminating fast-sweep hover ghosting.

use rune::{Anim, Color, Cursor, El, HasPopup, ScrollSpec, Spring, TxHandler, col, el, row};

use crate::primitives::popup_frame::apply_elevated_chrome;
use crate::primitives::popup_surface::PopupSurface;
use ep_tokens::theme::ElTheme;

/// Resolved resting, active/hover, and press colors for a single [`MenuRow`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuRowPalette {
    pub fg: Color,
    pub bg: Color,
    pub active_bg: Color,
    pub active_fg: Option<Color>,
    pub press_bg: Color,
}

impl MenuRowPalette {
    /// Official Element Plus `Dropdown` item colors (`primary.light_9` hover tint with
    /// `primary.base` ink, solid `danger.base` danger hover with white ink, `primary.light_9`
    /// selected tint).
    pub fn dropdown(theme: &ElTheme, selected: bool, danger: bool, disabled: bool) -> Self {
        let fg = if disabled {
            theme.text_color_disabled
        } else if danger {
            theme.danger.base
        } else if selected {
            theme.primary.base
        } else {
            theme.text_color_regular
        };
        let (bg, active_bg, press_bg, active_fg) = if disabled {
            (
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                None,
            )
        } else if danger {
            (
                Color::TRANSPARENT,
                theme.danger.base,
                theme.danger.dark_2,
                Some(theme.color_white),
            )
        } else if selected {
            (
                theme.primary.light_9,
                theme.primary.light_8,
                theme.primary.light_7,
                Some(theme.primary.base),
            )
        } else {
            (
                Color::TRANSPARENT,
                theme.primary.light_9,
                theme.primary.light_8,
                Some(theme.primary.base),
            )
        };
        Self {
            fg,
            bg,
            active_bg,
            active_fg,
            press_bg,
        }
    }

    /// Desktop `ContextMenu` item colors (`fill_color_light` active/hover, `danger.light_9`
    /// danger tint with `danger.base` ink across both pointer hover and keyboard focus).
    pub fn context_menu(theme: &ElTheme, danger: bool, disabled: bool) -> Self {
        let fg = if disabled {
            theme.text_color_disabled
        } else if danger {
            theme.danger.base
        } else {
            theme.text_color_regular
        };
        let (active_bg, press_bg) = if disabled {
            (Color::TRANSPARENT, Color::TRANSPARENT)
        } else if danger {
            (theme.danger.light_9, theme.danger.light_8)
        } else {
            (theme.fill_color_light, theme.fill_color)
        };
        Self {
            fg,
            bg: Color::TRANSPARENT,
            active_bg,
            active_fg: None,
            press_bg,
        }
    }

    /// Element Plus vertical/popup/inline `Menu` item palette supporting both light and dark
    /// surfaces.
    #[allow(clippy::too_many_arguments)]
    pub fn popup_menu(
        theme: &ElTheme,
        dark: bool,
        selected: bool,
        has_selected_child: bool,
        is_popup_open: bool,
        has_children: bool,
        danger: bool,
        disabled: bool,
    ) -> Self {
        if disabled {
            return Self {
                bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                press_bg: Color::TRANSPARENT,
                fg: if dark {
                    Color::WHITE.alpha(0.35)
                } else {
                    theme.text_color_disabled
                },
                active_fg: None,
            };
        }
        if selected && !has_children {
            if danger {
                return if dark {
                    Self {
                        bg: theme.danger.base,
                        active_bg: theme.danger.base,
                        press_bg: theme.danger.dark_2,
                        fg: theme.color_white,
                        active_fg: None,
                    }
                } else {
                    Self {
                        bg: theme.danger.light_9,
                        active_bg: theme.danger.light_9,
                        press_bg: theme.danger.light_8,
                        fg: theme.danger.base,
                        active_fg: None,
                    }
                };
            }
            return if dark {
                Self {
                    bg: theme.primary.base,
                    active_bg: theme.primary.base,
                    press_bg: theme.primary.dark_2,
                    fg: theme.color_white,
                    active_fg: None,
                }
            } else {
                Self {
                    bg: theme.primary.light_9,
                    active_bg: theme.primary.light_9,
                    press_bg: theme.primary.light_8,
                    fg: theme.primary.base,
                    active_fg: None,
                }
            };
        }
        if has_selected_child {
            return if dark {
                Self {
                    bg: Color::TRANSPARENT,
                    active_bg: Color::TRANSPARENT,
                    press_bg: Color::TRANSPARENT,
                    fg: theme.color_white,
                    active_fg: None,
                }
            } else {
                Self {
                    bg: Color::TRANSPARENT,
                    active_bg: theme.primary.light_9,
                    press_bg: theme.primary.light_8,
                    fg: theme.primary.base,
                    active_fg: None,
                }
            };
        }
        if dark && is_popup_open {
            return Self {
                bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                press_bg: Color::TRANSPARENT,
                fg: theme.color_white,
                active_fg: None,
            };
        }
        if danger {
            return if dark {
                Self {
                    bg: Color::TRANSPARENT,
                    active_bg: Color::TRANSPARENT,
                    press_bg: theme.danger.base,
                    fg: theme.danger.base,
                    active_fg: Some(theme.danger.light_3),
                }
            } else {
                Self {
                    bg: Color::TRANSPARENT,
                    active_bg: theme.danger.light_9,
                    press_bg: theme.danger.light_8,
                    fg: theme.danger.base,
                    active_fg: None,
                }
            };
        }
        if dark {
            Self {
                bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                press_bg: Color::TRANSPARENT,
                fg: Color::WHITE.alpha(0.65),
                active_fg: Some(theme.color_white),
            }
        } else {
            Self {
                bg: Color::TRANSPARENT,
                active_bg: theme.primary.light_9,
                press_bg: theme.primary.light_8,
                fg: theme.text_color_primary,
                active_fg: Some(theme.primary.base),
            }
        }
    }

    /// Option row palette for listboxes and comboboxes (`Select`, `Autocomplete`, `Cascader`,
    /// `Mention`, `TreeSelect`, `Pagination`, `CommandPalette`).
    pub fn option(theme: &ElTheme, selected: bool, disabled: bool) -> Self {
        if disabled && selected {
            Self {
                fg: theme.text_color_disabled,
                bg: theme.fill_color_light,
                active_bg: theme.fill_color_light,
                active_fg: None,
                press_bg: theme.fill_color_light,
            }
        } else if disabled {
            Self {
                fg: theme.text_color_disabled,
                bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                active_fg: None,
                press_bg: Color::TRANSPARENT,
            }
        } else if selected {
            Self {
                fg: theme.primary.base,
                bg: theme.primary.light_9,
                active_bg: theme.primary.light_8,
                active_fg: None,
                press_bg: theme.primary.light_7,
            }
        } else {
            Self {
                fg: theme.text_color_regular,
                bg: Color::TRANSPARENT,
                active_bg: theme.fill_color_light,
                active_fg: None,
                press_bg: theme.fill_color,
            }
        }
    }

    /// Foreground color taking keyboard/submenu `active` state into account.
    pub fn resolved_fg(&self, active: bool) -> Color {
        if active {
            self.active_fg.unwrap_or(self.fg)
        } else {
            self.fg
        }
    }

    /// Optional `.group_color(...)` tint applied on pointer hover (suppressed while already
    /// active, disabled, or while keyboard mode owns highlighting).
    pub fn hover_group_fg(
        &self,
        active: bool,
        disabled: bool,
        suppress_hover: bool,
    ) -> Option<Color> {
        (!active && !disabled && !suppress_hover)
            .then_some(self.active_fg)
            .flatten()
    }
}

/// Shared menu row builder enforcing instant hover/press/color updates (`Spring::NONE` +
/// `Anim::INSTANT`) so rapid pointer sweeps never leave fading afterimages.
pub struct MenuRow {
    key: String,
    role: &'static str,
    a11y_label: Option<String>,
    height: Option<f32>,
    min_height: Option<f32>,
    px: Option<f32>,
    py: Option<f32>,
    pl: Option<f32>,
    pr: Option<f32>,
    mx: f32,
    gap: f32,
    radius: Option<f32>,
    justify_between: bool,
    clip_x: bool,
    palette: MenuRowPalette,
    active: bool,
    suppress_hover: bool,
    disabled: bool,
    aria_disabled: bool,
    a11y_selected: Option<bool>,
    checked: Option<bool>,
    has_popup_menu: bool,
    expanded: Option<bool>,
    shortcut_hint: Option<String>,
    focusable: bool,
    preserve_focus_on_press: bool,
    press_on_return: bool,
    focus_ring_width: f32,
    children: Vec<El>,
}

impl MenuRow {
    /// Creates a new menu row keyed by `key` with the given [`MenuRowPalette`].
    pub fn new(key: impl Into<String>, palette: MenuRowPalette) -> Self {
        Self {
            key: key.into(),
            role: "menuitem",
            a11y_label: None,
            height: None,
            min_height: None,
            px: None,
            py: None,
            pl: None,
            pr: None,
            mx: 0.0,
            gap: 8.0,
            radius: None,
            justify_between: false,
            clip_x: false,
            palette,
            active: false,
            suppress_hover: false,
            disabled: false,
            aria_disabled: false,
            a11y_selected: None,
            checked: None,
            has_popup_menu: false,
            expanded: None,
            shortcut_hint: None,
            focusable: true,
            preserve_focus_on_press: false,
            press_on_return: false,
            focus_ring_width: 2.0,
            children: Vec::new(),
        }
    }

    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.a11y_label = Some(label.into());
        self
    }
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }
    pub fn min_height(mut self, h: f32) -> Self {
        self.min_height = Some(h);
        self
    }
    pub fn px(mut self, px: f32) -> Self {
        self.px = Some(px);
        self
    }
    pub fn py(mut self, py: f32) -> Self {
        self.py = Some(py);
        self
    }
    pub fn pl(mut self, pl: f32) -> Self {
        self.pl = Some(pl);
        self
    }
    pub fn pr(mut self, pr: f32) -> Self {
        self.pr = Some(pr);
        self
    }
    pub fn mx(mut self, mx: f32) -> Self {
        self.mx = mx;
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = Some(r);
        self
    }
    pub fn justify_between(mut self, enabled: bool) -> Self {
        self.justify_between = enabled;
        self
    }
    pub fn clip_x(mut self, enabled: bool) -> Self {
        self.clip_x = enabled;
        self
    }
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    pub fn suppress_hover(mut self, suppress: bool) -> Self {
        self.suppress_hover = suppress;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn aria_disabled(mut self, aria_disabled: bool) -> Self {
        self.aria_disabled = aria_disabled;
        self
    }
    pub fn a11y_selected(mut self, selected: bool) -> Self {
        self.a11y_selected = Some(selected);
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
    pub fn has_popup_menu(mut self, has_popup: bool) -> Self {
        self.has_popup_menu = has_popup;
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }
    pub fn shortcut_hint(mut self, hint: impl Into<String>) -> Self {
        self.shortcut_hint = Some(hint.into());
        self
    }
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }
    pub fn preserve_focus_on_press(mut self, preserve: bool) -> Self {
        self.preserve_focus_on_press = preserve;
        self
    }
    pub fn press_on_return(mut self, enabled: bool) -> Self {
        self.press_on_return = enabled;
        self
    }
    pub fn focus_ring_width(mut self, width: f32) -> Self {
        self.focus_ring_width = width;
        self
    }
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the menu row element with `Spring::NONE` and instant hover/press curves.
    pub fn build(self, theme: &ElTheme) -> El {
        let effective_bg = if !self.disabled && self.active {
            self.palette.active_bg
        } else {
            self.palette.bg
        };
        let mut r = row()
            .key(self.key)
            .role(self.role)
            .w_full()
            .gap(self.gap)
            .center_y()
            .radius(self.radius.unwrap_or(theme.border_radius_small))
            .fill(effective_bg)
            .motion(Spring::NONE)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .press_motion(Anim::INSTANT, Anim::INSTANT)
            .keyboard_focus_only();

        if self.mx > 0.0 {
            r = r.mx(self.mx);
        }
        if let Some(lbl) = self.a11y_label {
            r = r.label(lbl);
        }
        if let Some(h) = self.height {
            r = r.h(h);
        }
        if let Some(mh) = self.min_height {
            r = r.min_h(mh);
        }
        if let Some(px) = self.px {
            r = r.px(px);
        }
        if let Some(py) = self.py {
            r = r.py(py);
        }
        if let Some(pl) = self.pl {
            r = r.pl(pl);
        }
        if let Some(pr) = self.pr {
            r = r.pr(pr);
        }
        if self.justify_between {
            r = r.justify_between();
        }
        if self.clip_x {
            r = r.clip_x();
        }
        if let Some(sel) = self.a11y_selected {
            r = r.a11y_selected(sel);
        }
        if let Some(ck) = self.checked {
            r = r.checked(ck);
        }
        if self.has_popup_menu {
            r = r.has_popup(HasPopup::Menu);
        }
        if let Some(exp) = self.expanded {
            r = r.expanded(exp);
        }
        if let Some(hint) = self.shortcut_hint {
            r = r.shortcut_hint(hint);
        }
        if self.preserve_focus_on_press {
            r = r.preserve_focus_on_press(true);
        }

        if self.disabled {
            r = r.cursor(Cursor::NotAllowed);
            if self.aria_disabled {
                r = r.aria_disabled(true);
            } else {
                r = r.disabled(true);
            }
        } else {
            let hover_bg = if self.suppress_hover {
                effective_bg
            } else {
                self.palette.active_bg
            };
            let press_bg = if self.suppress_hover {
                effective_bg
            } else {
                self.palette.press_bg
            };
            r = r
                .cursor(Cursor::Pointer)
                .hover_group_pointer()
                .hover_fill(hover_bg)
                .press_fill(press_bg);
            if self.press_on_return {
                r = r.press_on_return();
            }
            if self.active && self.a11y_selected.is_none() {
                r = r.focus_selected(true);
            }
            if self.focusable {
                r = r.focusable(true);
                if self.focus_ring_width > 0.0 {
                    r = r.focus_ring(self.focus_ring_width, 1.0, theme.primary.light_5);
                }
            }
        }
        r.children(self.children)
    }
}

/// Shared floating menu card container enforcing `role("menu")` and
/// `.hover_motion_within(Anim::INSTANT, Anim::INSTANT)` across all menu surfaces.
pub struct MenuSurfaceCard {
    key: String,
    min_width: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    padding: Option<f32>,
    py: Option<f32>,
    gap: f32,
    w_fit: bool,
    radius: Option<f32>,
    bg: Option<Color>,
    border: Option<(f32, Color)>,
    label: Option<String>,
    surface: Option<PopupSurface>,
    swallow_press: bool,
    children: Vec<El>,
}

impl MenuSurfaceCard {
    /// Creates an elevated menu card keyed by `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            min_width: None,
            max_width: None,
            max_height: None,
            padding: None,
            py: None,
            gap: 0.0,
            w_fit: false,
            radius: None,
            bg: None,
            border: None,
            label: None,
            surface: None,
            swallow_press: false,
            children: Vec::new(),
        }
    }

    pub fn min_width(mut self, w: f32) -> Self {
        self.min_width = Some(w);
        self
    }
    pub fn max_width(mut self, w: f32) -> Self {
        self.max_width = Some(w);
        self
    }
    pub fn max_height(mut self, h: f32) -> Self {
        self.max_height = Some(h);
        self
    }
    pub fn padding(mut self, p: f32) -> Self {
        self.padding = Some(p);
        self
    }
    pub fn py(mut self, py: f32) -> Self {
        self.py = Some(py);
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn w_fit(mut self, fit: bool) -> Self {
        self.w_fit = fit;
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = Some(r);
        self
    }
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width, color));
        self
    }
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn surface(mut self, surface: PopupSurface) -> Self {
        self.surface = Some(surface);
        self
    }
    pub fn swallow_press(mut self, swallow: bool) -> Self {
        self.swallow_press = swallow;
        self
    }
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the menu card with instant hover propagation and standard Element Plus elevated chrome.
    pub fn build(self, theme: &ElTheme) -> El {
        let mut card = col()
            .key(self.key)
            .role("menu")
            .gap(self.gap)
            .radius(self.radius.unwrap_or(theme.border_radius_base))
            .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

        if self.w_fit {
            card = card.w_fit();
        }
        if let Some(p) = self.padding {
            card = card.padding(p);
        }
        if let Some(py) = self.py {
            card = card.py(py);
        }
        if let Some(mw) = self.min_width {
            card = card.min_w(mw);
        }
        if let Some(xw) = self.max_width {
            card = card.max_w(xw);
        }
        if let Some(mh) = self.max_height {
            card = card.max_h(mh).scroll(ScrollSpec::default());
        }
        if let Some(lbl) = self.label {
            card = card.label(lbl);
        }
        card = apply_elevated_chrome(
            card,
            self.bg.unwrap_or(theme.bg_color_overlay),
            self.border,
            self.surface,
            theme,
        );
        if self.swallow_press {
            card = card.on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        }
        card.children(self.children)
    }
}

/// Shared horizontal divider line inside a floating menu card (`border_color_lighter`).
pub fn menu_divider(key: impl Into<String>, dark: bool, margin_y: f32, theme: &ElTheme) -> El {
    let mut div = el()
        .key(key.into())
        .role("separator")
        .w_full()
        .h(1.0)
        .fill(if dark {
            Color::WHITE.alpha(0.12)
        } else {
            theme.border_color_lighter
        });
    if margin_y > 0.0 {
        div = div.my(margin_y);
    }
    div
}

/// Shared non-interactive group header row inside a floating menu card.
pub fn menu_group_header(key: impl Into<String>, label_el: El, px: f32, py: f32) -> El {
    row().key(key.into()).w_full().px(px).py(py).child(label_el)
}

#[cfg(test)]
mod tests {
    use rune::{BoolHandler, Cx, Env, Runtime, col, text};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::context::UiCtx;
    use crate::primitives::menu::focus::{
        MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, attach_menu_kb_pointer_exit,
        handle_menu_key,
    };
    use crate::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use std::rc::Rc;

    #[derive(Clone)]
    struct Item {
        id: &'static str,
        danger: bool,
    }

    impl MenuNavItem for Item {
        fn nav_id(&self) -> &str {
            self.id
        }
        fn nav_disabled(&self) -> bool {
            false
        }
        fn nav_kind(&self) -> MenuNavKind<'_, Self> {
            MenuNavKind::Leaf
        }
    }

    #[derive(Default)]
    struct AppSt {
        store: WidgetStore,
    }

    const ITEMS: &[Item] = &[
        Item {
            id: "r0",
            danger: false,
        },
        Item {
            id: "r1",
            danger: false,
        },
        Item {
            id: "r2",
            danger: false,
        },
        Item {
            id: "r3",
            danger: false,
        },
        Item {
            id: "del",
            danger: true,
        },
    ];

    fn view(s: &AppSt, cx: &mut Cx<AppSt>) -> El {
        let theme = ConfigProvider::new().motion(true).resolve();
        configure_cx(cx, &theme);
        let ui = UiCtx::new(
            theme.clone(),
            ElLocale::en_us(),
            s.store.clone(),
            Rc::new(crate::host::HeadlessHost::new()),
        );
        let focus = ui
            .store()
            .get::<MenuFocusState>(ui.scope(), "m")
            .unwrap_or_default();
        let kb = focus.is_keyboard_mode();
        let mut card = MenuSurfaceCard::new("m/card")
            .min_width(180.0)
            .padding(4.0)
            .gap(2.0);
        for it in ITEMS {
            let pal = MenuRowPalette::dropdown(&theme, false, it.danger, false);
            let active = focus.is_row_active(0, it.id);
            let st_h = ui.store().clone();
            let sc_h = ui.scope().to_owned();
            let id = it.id;
            let row_el = MenuRow::new(format!("m/{id}"), pal)
                .height(28.0)
                .px(8.0)
                .active(active)
                .suppress_hover(kb)
                .child(
                    text(id)
                        .font(theme.font_base())
                        .color(pal.resolved_fg(active)),
                )
                .build(&theme)
                .on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                    if inside {
                        let mut need_commit = false;
                        st_h.update_in_place_silent(&sc_h, "m", MenuFocusState::default, |f| {
                            need_commit = f.on_row_hover_enter(0, id, false, true).0;
                        });
                        if need_commit {
                            st_h.update(&sc_h, "m", MenuFocusState::default, |_| {});
                            tx.instant();
                        } else {
                            tx.live_only();
                        }
                    } else {
                        st_h.update_in_place_silent(&sc_h, "m", MenuFocusState::default, |f| {
                            f.on_row_hover_leave(id);
                        });
                        tx.live_only();
                    }
                }));
            card = card.child(row_el);
        }
        let st_k = ui.store().clone();
        let sc_k = ui.scope().to_owned();
        let card_el = attach_menu_kb_pointer_exit(
            card.build(&theme)
                .key_layer_handler(rune::KeyHandler::from_erased(move |_, ev, tx| {
                    let mut outcome = MenuKeyOutcome::Ignored;
                    st_k.update_in_place_silent(&sc_k, "m", MenuFocusState::default, |f| {
                        outcome = handle_menu_key(ev, ITEMS, f);
                    });
                    if outcome == MenuKeyOutcome::Handled {
                        st_k.update(&sc_k, "m", MenuFocusState::default, |_| {});
                        tx.instant();
                        true
                    } else {
                        false
                    }
                })),
            kb,
            ui.store().clone(),
            ui.scope().to_owned(),
            "m".to_owned(),
            MenuFocusState::default,
            |f| f,
        );
        ElApp::new(col().padding(20.0).child(card_el)).build(&ui)
    }

    fn lit_rows(rt: &Runtime<AppSt>) -> Vec<String> {
        rt.elements()
            .into_iter()
            .filter(|e| {
                !e.exiting
                    && e.role == "menuitem"
                    && e.effective_fill.is_some_and(|c| c.a > 0.001)
            })
            .filter_map(|e| e.key)
            .collect()
    }

    #[test]
    fn fast_pointer_sweep_and_keyboard_handoff_produce_zero_ghosts_and_zero_commits() {
        let mut rt = Runtime::new(AppSt::default(), view, (400.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);
        let base_commits = rt.stats.commits;

        for id in ["r0", "r1", "r2", "r3", "del", "r2", "r0"] {
            let (x, y) = rt.find(&format!("m/{id}")).unwrap();
            rt.pointer_move(x, y);
            rt.frame(1.0 / 60.0);
            let lit = lit_rows(&rt);
            assert_eq!(
                lit,
                vec![format!("m/{id}")],
                "expected only m/{id} lit, got {lit:?}"
            );
        }
        assert_eq!(
            rt.stats.commits, base_commits,
            "pointer sweep must produce 0 commits"
        );

        // Exit menu -> 0 rows highlighted immediately.
        rt.pointer_move(360.0, 280.0);
        rt.frame(1.0 / 60.0);
        assert!(
            lit_rows(&rt).is_empty(),
            "leaving menu must clear highlight immediately"
        );

        // Park pointer on r0, press Down -> only r1 highlighted (no double highlight).
        let (x0, y0) = rt.find("m/r0").unwrap();
        rt.pointer_move(x0, y0);
        rt.frame(1.0 / 60.0);
        rt.key(rune::KeyEvent::from(rune::Key::Down));
        rt.frame(1.0 / 60.0);
        assert_eq!(lit_rows(&rt), vec!["m/r1".to_owned()]);

        // First move latches anchor (synthetic move right after key press), >2px exits kb mode.
        rt.pointer_move(x0, y0);
        rt.frame(1.0 / 60.0);
        assert_eq!(lit_rows(&rt), vec!["m/r1".to_owned()]);
        rt.pointer_move(x0 + 6.0, y0);
        rt.frame(1.0 / 60.0);
        assert_eq!(lit_rows(&rt), vec!["m/r0".to_owned()]);
    }
}
