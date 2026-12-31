//! Element Plus `2.14.10` `Button` and `ButtonGroup` (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/button/` and
//! `.ref/element-plus/packages/theme-chalk/src/{button.scss,mixins/_button.scss,button-group.scss}`.

use rune::{Anim, Color, Cursor, Curve, Easing, El, TxHandler, col, el, row, text};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{IconSource, PartModifiers};
use ep_tokens::theme::{ElColorRamp, ElTheme, derive_color_ramp};
use ep_tokens::types::{ComponentSize, hex, relative_luminance, rgba};

/// Semantic button type matching Element Plus `ButtonProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonType {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Info,
    Danger,
}

/// Direction of a [`ButtonGroup`] matching Element Plus `ButtonGroupProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonGroupDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// Semantic sub-parts of [`Button`] customizable via [`PartModifiers<ButtonPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonPart {
    Root,
    Content,
    Icon,
}

/// Element Plus `Button` builder (`<el-button>`).
pub struct Button {
    key: Option<String>,
    label: Option<String>,
    button_type: ButtonType,
    plain: Option<bool>,
    text: Option<bool>,
    bg: bool,
    link: bool,
    dashed: bool,
    round: Option<bool>,
    circle: bool,
    active: bool,
    loading: bool,
    loading_icon: Option<IconSource>,
    disabled: Option<bool>,
    size: Option<ComponentSize>,
    icon: Option<IconSource>,
    icon_right: bool,
    color: Option<Color>,
    dark_color: Option<bool>,
    tag: Option<String>,
    auto_insert_space: Option<bool>,
    tooltip: Option<String>,
    block: bool,
    default_button: bool,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    padding_x_override: Option<f32>,
    press_handlers: Vec<TxHandler>,
    parts: PartModifiers<ButtonPart>,
}

impl Button {
    /// Creates a button with text label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: Some(label.into()),
            button_type: ButtonType::Default,
            plain: None,
            text: None,
            bg: false,
            link: false,
            dashed: false,
            round: None,
            circle: false,
            active: false,
            loading: false,
            loading_icon: None,
            disabled: None,
            size: None,
            icon: None,
            icon_right: false,
            color: None,
            dark_color: None,
            tag: None,
            auto_insert_space: None,
            tooltip: None,
            block: false,
            default_button: false,
            corners_override: None,
            border_sides_override: None,
            padding_x_override: None,
            press_handlers: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Creates an icon-only button without label text.
    pub fn icon_only(icon: impl Into<IconSource>) -> Self {
        Self {
            label: None,
            icon: Some(icon.into()),
            ..Self::new("")
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`ButtonType`].
    pub fn button_type(mut self, ty: ButtonType) -> Self {
        self.button_type = ty;
        self
    }

    /// Shorthand for [`ButtonType::Primary`].
    pub fn primary(mut self) -> Self {
        self.button_type = ButtonType::Primary;
        self
    }

    /// Shorthand for [`ButtonType::Success`].
    pub fn success(mut self) -> Self {
        self.button_type = ButtonType::Success;
        self
    }

    /// Shorthand for [`ButtonType::Warning`].
    pub fn warning(mut self) -> Self {
        self.button_type = ButtonType::Warning;
        self
    }

    /// Shorthand for [`ButtonType::Info`].
    pub fn info(mut self) -> Self {
        self.button_type = ButtonType::Info;
        self
    }

    /// Shorthand for [`ButtonType::Danger`].
    pub fn danger(mut self) -> Self {
        self.button_type = ButtonType::Danger;
        self
    }

    /// Enables Element Plus `plain` styling (`light-9` fill, `light-5` border, `base` text).
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = Some(plain);
        self
    }

    /// Enables Element Plus `text` button styling.
    pub fn text(mut self, text: bool) -> Self {
        self.text = Some(text);
        self
    }

    /// Keeps background visible on `text` buttons (`is-has-bg`).
    pub fn bg(mut self, bg: bool) -> Self {
        self.bg = bg;
        self
    }

    /// Enables Element Plus `link` button styling.
    pub fn link(mut self, link: bool) -> Self {
        self.link = link;
        self
    }

    /// Enables Element Plus `dashed` button border styling.
    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    /// Applies Element Plus pill radius (`--el-border-radius-round: 20px`).
    pub fn round(mut self, round: bool) -> Self {
        self.round = Some(round);
        self
    }

    /// Applies circular silhouette (`w == h`, `radius = h / 2`).
    pub fn circle(mut self, circle: bool) -> Self {
        self.circle = circle;
        self
    }

    /// Renders the button in its active visual state (`is-active`).
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Renders a spinning loading indicator and disables pointer presses (`is-loading`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Sets a custom loading indicator icon (defaults to official `LOADING`).
    pub fn loading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.loading_icon = Some(icon.into());
        self
    }

    /// Explicitly disables or enables the button (inherits enclosing form scope when omitted).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Overrides the button size (`Large` 40px, `Default` 32px, `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Attaches an official or custom [`IconSource`].
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Places the icon after the label text (`el-icon--right`).
    pub fn icon_right(mut self, right: bool) -> Self {
        self.icon_right = right;
        self
    }

    /// Sets a custom base color (matching Element Plus `color` prop), automatically computing
    /// hover, active, plain, text, link, and disabled shades.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides dark-mode shade derivation for a custom [`Self::color`] button.
    pub fn dark(mut self, dark: bool) -> Self {
        self.dark_color = Some(dark);
        self
    }

    /// Records a custom semantic element tag (`"button"`, `"a"`, `"div"`, etc.).
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// Automatically inserts a space between exactly two Chinese Han characters
    /// (matching Element Plus `autoInsertSpace`, default `false`).
    pub fn auto_insert_space(mut self, enabled: bool) -> Self {
        self.auto_insert_space = Some(enabled);
        self
    }

    /// Sets a hover tooltip / accessible description.
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    /// Stretches the button to fill its parent container width.
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Marks this button as the default return-key action.
    pub fn default_button(mut self, is_default: bool) -> Self {
        self.default_button = is_default;
        self
    }

    /// Overrides individual corner radii `[top_left, top_right, bottom_right, bottom_left]`.
    pub fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corners_override = Some(corners);
        self
    }

    /// Overrides individual border widths `[top, right, bottom, left]`.
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self {
        self.border_sides_override = Some(sides);
        self
    }

    /// Overrides horizontal padding (`px`), allowing non-circle icon-only buttons to use
    /// rectangular Element Plus padding (e.g. `15.0`) instead of the default square `h × h`.
    pub fn padding_x(mut self, pad_x: f32) -> Self {
        self.padding_x_override = Some(pad_x.max(0.0));
        self
    }

    /// Registers a typed state mutation handler on press.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(move |s: &mut S, _| f(s)));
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

    /// Attaches a [`PartModifiers<ButtonPart>`] collection for customizing root and sub-part elements.
    pub fn parts(mut self, parts: PartModifiers<ButtonPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`ButtonPart`].
    pub fn map_part(
        mut self,
        part: ButtonPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root button element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the button using the active [`UiCtx`].
    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let btn_cfg = &theme.component_config.button;
        let plain = self.plain.or(btn_cfg.plain).unwrap_or(false);
        let text_mode = self.text.or(btn_cfg.text).unwrap_or(false);
        let round = self.round.or(btn_cfg.round).unwrap_or(false);
        let auto_insert_space = self
            .auto_insert_space
            .or(btn_cfg.auto_insert_space)
            .unwrap_or(false);
        self.plain = Some(plain);
        self.text = Some(text_mode);
        self.round = Some(round);
        self.auto_insert_space = Some(auto_insert_space);

        let size = self.size.or_else(|| cx.field_size()).unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font_size = match size {
            ComponentSize::Large | ComponentSize::Default => theme.font_size_base,
            ComponentSize::Small => theme.font_size_extra_small,
        };
        let font = rune::TextStyle::new(font_size, theme.components.button_font_weight).lh(font_size);

        let base_radius = match size {
            ComponentSize::Large | ComponentSize::Default => theme.border_radius_base,
            ComponentSize::Small => (theme.border_radius_base - 1.0).max(0.0),
        };
        let radius = if self.circle {
            h * 0.5
        } else if round {
            theme.border_radius_round
        } else {
            base_radius
        };

        let disabled = self.disabled.unwrap_or_else(|| cx.field_disabled());
        let interactive = !disabled && !self.loading;

        let style_tokens = resolve_button_tokens(theme, &self, disabled);

        let icon_only = self.label.as_ref().is_none_or(|s| s.trim().is_empty());
        let gap = match size {
            ComponentSize::Large => 8.0,
            ComponentSize::Default => 6.0,
            ComponentSize::Small => 4.0,
        };

        let is_link_mode = self.link && !text_mode;
        let bg_initial = if self.active && interactive {
            style_tokens.active_bg
        } else {
            style_tokens.bg
        };
        let fg_initial = if self.active && interactive {
            style_tokens.active_fg
        } else {
            style_tokens.fg
        };
        let border_initial = if self.active && interactive {
            style_tokens.active_border
        } else {
            style_tokens.border
        };

        let mut container = row()
            .role(if self.tag.as_deref() == Some("a") {
                "link"
            } else {
                "button"
            })
            .center()
            .gap(gap)
            .fill(bg_initial)
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if is_link_mode {
            container = container.px(2.0).py(2.0);
        } else if self.circle || (icon_only && self.padding_x_override.is_none()) {
            container = container.size(h, h);
        } else {
            let pad_x = self.padding_x_override.unwrap_or(match size {
                ComponentSize::Large => 19.0,
                ComponentSize::Default => 15.0,
                ComponentSize::Small => 11.0,
            });
            container = container.h(h).px(pad_x);
        }

        if let Some(corners) = self.corners_override {
            container = container.corners(corners);
        } else {
            container = container.radius(radius);
        }

        if self.block && !self.circle {
            container = container.w_full();
        }
        if let Some(key) = self.key {
            container = container.key(key);
        }
        if self.default_button && interactive {
            container = container.default_button();
        }
        if let Some(tip) = &self.tooltip {
            container = container.help(tip.clone());
        }

        if let Some(border_c) = border_initial {
            if let Some(sides) = self.border_sides_override {
                container = container.border_sides(sides, border_c).border_layout();
            } else {
                container = container.border(1.0, border_c).border_layout();
            }
            if self.dashed {
                container = container.border_dash(4.0, 3.0);
            }
            if interactive {
                if let Some(hb) = style_tokens.hover_border {
                    container = container.hover_border(hb);
                }
                if let Some(ab) = style_tokens.active_border {
                    container = container.press_border(ab);
                }
            }
        }

        if interactive {
            container = container
                .hover_group_pointer()
                .hover_fill(style_tokens.hover_bg)
                .press_fill(style_tokens.active_bg)
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, style_tokens.outline_color);
            if style_tokens.active_fg != fg_initial {
                container = container.press_color(style_tokens.active_fg);
            }
            if theme.motion {
                // Element Plus button.scss: `transition: 0.1s`.
                let ease = Curve::tween(0.10, Easing::EASE_IN_OUT);
                let down = Curve::tween(0.06, Easing::EASE_OUT);
                container = container.hover_motion(ease, ease).press_motion(down, ease);
            } else {
                container = container
                    .hover_motion(Anim::INSTANT, Anim::INSTANT)
                    .press_motion(Anim::INSTANT, Anim::INSTANT);
            }
        } else {
            container = container.cursor(if self.loading {
                Cursor::Default
            } else {
                Cursor::NotAllowed
            });
        }

        if let Some(label_text) = self.label.as_deref().filter(|s| !s.trim().is_empty()) {
            container = container.label(label_text.to_owned());
        } else if let Some(tip) = self.tooltip.as_deref().filter(|s| !s.trim().is_empty()) {
            container = container.label(tip.to_owned());
        } else if let Some(name) = self.icon.as_ref().and_then(IconSource::name) {
            container = container.label(name);
        } else {
            container = container.label("Button");
        }

        let icon_size = match size {
            ComponentSize::Large | ComponentSize::Default => 14.0,
            ComponentSize::Small => 12.0,
        };
        let hover_tint =
            (interactive && style_tokens.hover_fg != fg_initial).then_some(style_tokens.hover_fg);
        let has_icon = self.icon.is_some();

        let icon_el = if self.loading {
            let load_ic = self
                .loading_icon
                .unwrap_or_else(|| (&ep_primitives::icons::LOADING).into());
            let built = ElIcon::new(load_ic)
                .size(icon_size)
                .color(fg_initial)
                .spin(true)
                .build(cx);
            Some(self.parts.apply_part(ButtonPart::Icon, built, theme))
        } else {
            self.icon.map(|ic| {
                let mut builder = ElIcon::new(ic).size(icon_size).color(fg_initial);
                if let Some(hc) = hover_tint {
                    builder = builder.group_color(hc);
                }
                self.parts
                    .apply_part(ButtonPart::Icon, builder.build(cx), theme)
            })
        };

        let should_insert_space =
            self.auto_insert_space.unwrap_or(false) && !has_icon && !self.loading;
        let text_el = self.label.filter(|s| !s.is_empty()).map(|s| {
            let display = format_cjk_label(&s, should_insert_space);
            let mut t = text(display).font(font).color(fg_initial);
            if let Some(hc) = hover_tint {
                t = t.group_color(hc);
            }
            self.parts.apply_part(ButtonPart::Content, t, theme)
        });

        match (icon_el, text_el, self.icon_right) {
            (Some(ic), Some(tx), false) => container = container.child(ic).child(tx),
            (Some(ic), Some(tx), true) => container = container.child(tx).child(ic),
            (Some(ic), None, _) => container = container.child(ic),
            (None, Some(tx), _) => container = container.child(tx),
            (None, None, _) => {}
        }

        // Element Plus `is-loading:before`: translucent mask overlay over the button face.
        if self.loading {
            container = container.child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radius)
                    .fill(theme.mask_color_extra_light)
                    .hit()
                    .on_press(TxHandler::from_erased(|_, tx| tx.live_only())),
            );
        }

        if disabled {
            container = container.disabled(true);
        } else if self.loading {
            container = container.aria_disabled(true);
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

        container = self.parts.apply_part(ButtonPart::Root, container, theme);
        self.parts.apply_root(container, theme)
    }
}

struct ButtonStyleTokens {
    bg: Color,
    hover_bg: Color,
    active_bg: Color,
    fg: Color,
    hover_fg: Color,
    active_fg: Color,
    border: Option<Color>,
    hover_border: Option<Color>,
    active_border: Option<Color>,
    outline_color: Color,
}

fn format_cjk_label(label: &str, auto_insert_space: bool) -> String {
    if !auto_insert_space {
        return label.to_owned();
    }
    let trimmed = label.trim();
    let mut chars = trimmed.chars();
    let (Some(a), Some(b), None) = (chars.next(), chars.next(), chars.next()) else {
        return label.to_owned();
    };
    if is_cjk_han(a) && is_cjk_han(b) {
        format!("{a} {b}")
    } else {
        label.to_owned()
    }
}

#[inline]
fn is_cjk_han(ch: char) -> bool {
    matches!(ch, '\u{4E00}'..='\u{9FFF}')
}

fn ramp_for_type(theme: &ElTheme, ty: ButtonType) -> Option<ElColorRamp> {
    match ty {
        ButtonType::Default => None,
        ButtonType::Primary => Some(theme.primary),
        ButtonType::Success => Some(theme.success),
        ButtonType::Warning => Some(theme.warning),
        ButtonType::Info => Some(theme.info),
        ButtonType::Danger => Some(theme.danger),
    }
}

fn resolve_button_tokens(theme: &ElTheme, btn: &Button, disabled: bool) -> ButtonStyleTokens {
    let white = theme.color_white;
    let black = theme.color_black;
    let default_disabled_text = theme.components.button_disabled_text_color;

    // Element Plus `color` prop custom derivation (`button-custom.ts`).
    if let Some(custom_base) = btn.color {
        let is_dark = btn.dark_color.unwrap_or(theme.dark);
        let ramp = derive_color_ramp(custom_base, is_dark, Some(theme.bg_color));
        return resolve_custom_color_tokens(theme, btn, ramp, is_dark, disabled, white, black);
    }

    let ramp = ramp_for_type(theme, btn.button_type);

    // Link mode (`is-link`).
    if btn.link && !btn.text.unwrap_or(false) {
        return match ramp {
            Some(r) if disabled => ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: r.light_5,
                hover_fg: r.light_5,
                active_fg: r.light_5,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: r.light_5,
            },
            Some(r) => ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: r.base,
                hover_fg: r.light_5,
                active_fg: r.dark_2,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: r.light_5,
            },
            None if disabled => ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: default_disabled_text,
                hover_fg: default_disabled_text,
                active_fg: default_disabled_text,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: theme.primary.light_5,
            },
            None => ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: theme.text_color_regular,
                hover_fg: theme.text_color_secondary,
                active_fg: theme.text_color_primary,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: theme.primary.light_5,
            },
        };
    }

    // Text mode (`is-text`, optional `is-has-bg`).
    if btn.text.unwrap_or(false) {
        let fg = match ramp {
            Some(r) => r.base,
            None => theme.text_color_regular,
        };
        let outline = ramp.map_or(theme.primary.light_5, |r| r.light_5);
        if disabled {
            let dis_fg = ramp.map_or(default_disabled_text, |r| r.light_5);
            return ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: dis_fg,
                hover_fg: dis_fg,
                active_fg: dis_fg,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: outline,
            };
        }
        let (bg, hover_bg, active_bg) = if btn.bg {
            (theme.fill_color_light, theme.fill_color, theme.fill_color_dark)
        } else {
            (Color::TRANSPARENT, theme.fill_color_light, theme.fill_color)
        };
        return ButtonStyleTokens {
            bg,
            hover_bg,
            active_bg,
            fg,
            hover_fg: fg,
            active_fg: fg,
            border: None,
            hover_border: None,
            active_border: None,
            outline_color: outline,
        };
    }

    // Semantic button (`Primary`, `Success`, `Warning`, `Info`, `Danger`).
    if let Some(r) = ramp {
        if btn.plain.unwrap_or(false) {
            if disabled {
                return ButtonStyleTokens {
                    bg: r.light_9,
                    hover_bg: r.light_9,
                    active_bg: r.light_9,
                    fg: r.light_5,
                    hover_fg: r.light_5,
                    active_fg: r.light_5,
                    border: Some(r.light_8),
                    hover_border: None,
                    active_border: None,
                    outline_color: r.light_5,
                };
            }
            return ButtonStyleTokens {
                bg: r.light_9,
                hover_bg: r.base,
                active_bg: r.dark_2,
                fg: r.base,
                hover_fg: white,
                active_fg: white,
                border: Some(r.light_5),
                hover_border: Some(r.base),
                active_border: Some(r.dark_2),
                outline_color: r.light_5,
            };
        }

        if btn.dashed {
            if disabled {
                return ButtonStyleTokens {
                    bg: r.light_9,
                    hover_bg: r.light_9,
                    active_bg: r.light_9,
                    fg: r.light_5,
                    hover_fg: r.light_5,
                    active_fg: r.light_5,
                    border: Some(r.light_8),
                    hover_border: None,
                    active_border: None,
                    outline_color: r.light_5,
                };
            }
            return ButtonStyleTokens {
                bg: r.light_9,
                hover_bg: r.light_9,
                active_bg: r.light_9,
                fg: r.base,
                hover_fg: r.base,
                active_fg: r.dark_2,
                border: Some(r.light_5),
                hover_border: Some(r.light_3),
                active_border: Some(r.dark_2),
                outline_color: r.light_5,
            };
        }

        if disabled {
            return ButtonStyleTokens {
                bg: r.light_5,
                hover_bg: r.light_5,
                active_bg: r.light_5,
                fg: white,
                hover_fg: white,
                active_fg: white,
                border: Some(r.light_5),
                hover_border: None,
                active_border: None,
                outline_color: r.light_5,
            };
        }

        return ButtonStyleTokens {
            bg: r.base,
            hover_bg: r.light_3,
            active_bg: r.dark_2,
            fg: white,
            hover_fg: white,
            active_fg: white,
            border: Some(r.base),
            hover_border: Some(r.light_3),
            active_border: Some(r.dark_2),
            outline_color: r.light_5,
        };
    }

    // Default neutral button.
    let base_bg = theme.components.button_bg_color;
    let base_fg = theme.components.button_text_color;
    let base_border = theme.components.button_border_color;

    if disabled {
        let dis_bg = theme.components.button_disabled_bg_color;
        let dis_fg = theme.components.button_disabled_text_color;
        let dis_border = theme.components.button_disabled_border_color;
        return ButtonStyleTokens {
            bg: dis_bg,
            hover_bg: dis_bg,
            active_bg: dis_bg,
            fg: dis_fg,
            hover_fg: dis_fg,
            active_fg: dis_fg,
            border: Some(dis_border),
            hover_border: None,
            active_border: None,
            outline_color: theme.primary.light_5,
        };
    }

    if btn.plain.unwrap_or(false) || btn.dashed {
        return ButtonStyleTokens {
            bg: base_bg,
            hover_bg: theme.fill_color_blank,
            active_bg: theme.fill_color_blank,
            fg: base_fg,
            hover_fg: theme.primary.base,
            active_fg: theme.primary.base,
            border: Some(base_border),
            hover_border: Some(theme.primary.base),
            active_border: Some(theme.primary.base),
            outline_color: theme.primary.light_5,
        };
    }

    ButtonStyleTokens {
        bg: base_bg,
        hover_bg: theme.primary.light_9,
        active_bg: theme.primary.light_9,
        fg: base_fg,
        hover_fg: theme.primary.base,
        active_fg: theme.primary.base,
        border: Some(base_border),
        hover_border: Some(theme.primary.light_7),
        active_border: Some(theme.primary.base),
        outline_color: theme.primary.light_5,
    }
}

fn resolve_custom_color_tokens(
    theme: &ElTheme,
    btn: &Button,
    ramp: ElColorRamp,
    is_dark: bool,
    disabled: bool,
    white: Color,
    black: Color,
) -> ButtonStyleTokens {
    let active_bg = if is_dark {
        ramp.dark_2
    } else {
        // Match button-custom.ts: `darken(color, 20)` mixes toward `#141414`.
        ep_tokens::types::ep_color_mix_level(ramp.base, 2, hex(0x141414))
    };

    if btn.plain.unwrap_or(false) {
        if disabled {
            return ButtonStyleTokens {
                bg: ramp.light_9,
                hover_bg: ramp.light_9,
                active_bg: ramp.light_9,
                fg: ramp.light_5,
                hover_fg: ramp.light_5,
                active_fg: ramp.light_5,
                border: Some(ramp.light_8),
                hover_border: None,
                active_border: None,
                outline_color: ramp.light_5,
            };
        }
        return ButtonStyleTokens {
            bg: ramp.light_9,
            hover_bg: ramp.base,
            active_bg,
            fg: ramp.base,
            hover_fg: white,
            active_fg: white,
            border: Some(ramp.light_5),
            hover_border: Some(ramp.base),
            active_border: Some(active_bg),
            outline_color: ramp.light_5,
        };
    }

    if btn.link || btn.text.unwrap_or(false) {
        let hover_fg = ramp.light_3;
        if disabled {
            return ButtonStyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: ramp.light_5,
                hover_fg: ramp.light_5,
                active_fg: ramp.light_5,
                border: None,
                hover_border: None,
                active_border: None,
                outline_color: ramp.light_5,
            };
        }
        let (bg, hover_bg, press_bg) = if btn.text.unwrap_or(false) {
            if btn.bg {
                (theme.fill_color_light, theme.fill_color, theme.fill_color_dark)
            } else {
                (Color::TRANSPARENT, theme.fill_color_light, theme.fill_color)
            }
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT, Color::TRANSPARENT)
        };
        return ButtonStyleTokens {
            bg,
            hover_bg,
            active_bg: press_bg,
            fg: ramp.base,
            hover_fg,
            active_fg: active_bg,
            border: None,
            hover_border: None,
            active_border: None,
            outline_color: ramp.light_5,
        };
    }

    if disabled {
        let dis_fg = if is_dark {
            rgba(255, 255, 255, 0.5)
        } else {
            white
        };
        return ButtonStyleTokens {
            bg: ramp.light_5,
            hover_bg: ramp.light_5,
            active_bg: ramp.light_5,
            fg: dis_fg,
            hover_fg: dis_fg,
            active_fg: dis_fg,
            border: Some(ramp.light_5),
            hover_border: None,
            active_border: None,
            outline_color: ramp.light_5,
        };
    }

    let text_color = if relative_luminance(ramp.base) > 0.45 {
        black
    } else {
        white
    };
    ButtonStyleTokens {
        bg: ramp.base,
        hover_bg: ramp.light_3,
        active_bg,
        fg: text_color,
        hover_fg: text_color,
        active_fg: text_color,
        border: Some(ramp.base),
        hover_border: Some(ramp.light_3),
        active_border: Some(active_bg),
        outline_color: ramp.light_5,
    }
}

/// Groups multiple [`Button`] controls flush along a horizontal or vertical axis
/// matching Element Plus `<el-button-group>`.
pub struct ButtonGroup {
    key: Option<String>,
    direction: ButtonGroupDirection,
    size: Option<ComponentSize>,
    button_type: Option<ButtonType>,
    children: Vec<El>,
    builders: Vec<Button>,
}

impl ButtonGroup {
    /// Creates an empty horizontal [`ButtonGroup`].
    pub fn new() -> Self {
        Self {
            key: None,
            direction: ButtonGroupDirection::Horizontal,
            size: None,
            button_type: None,
            children: Vec::new(),
            builders: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets layout direction (`Horizontal` default or `Vertical`).
    pub fn direction(mut self, direction: ButtonGroupDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Controls default size for buttons added via [`Self::button`] / [`Self::buttons`].
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Controls default [`ButtonType`] for buttons added via [`Self::button`] / [`Self::buttons`].
    pub fn button_type(mut self, ty: ButtonType) -> Self {
        self.button_type = Some(ty);
        self
    }

    /// Appends a pre-built child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends pre-built child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Appends a [`Button`] builder that inherits group defaults and flush corner radii.
    pub fn button(mut self, btn: Button) -> Self {
        self.builders.push(btn);
        self
    }

    /// Appends multiple [`Button`] builders that inherit group defaults and flush corner radii.
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = Button>) -> Self {
        self.builders.extend(buttons);
        self
    }

    /// Builds the button group using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let radius = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let base_r = match radius {
            ComponentSize::Large | ComponentSize::Default => theme.border_radius_base,
            ComponentSize::Small => (theme.border_radius_base - 1.0).max(0.0),
        };
        let total = self.builders.len();
        let mut built_children = Vec::with_capacity(self.children.len() + total);
        built_children.extend(self.children);

        for (i, mut btn) in self.builders.into_iter().enumerate() {
            if btn.size.is_none() {
                btn.size = self.size;
            }
            if btn.button_type == ButtonType::Default
                && let Some(ty) = self.button_type
            {
                btn.button_type = ty;
            }
            let is_round = btn
                .round
                .or(cx.theme().component_config.button.round)
                .unwrap_or(false);
            if total > 1 && btn.corners_override.is_none() && !btn.circle && !is_round {
                let is_first = i == 0;
                let is_last = i + 1 == total;
                btn.corners_override = Some(match (self.direction, is_first, is_last) {
                    (ButtonGroupDirection::Horizontal, true, false) => [base_r, 0.0, 0.0, base_r],
                    (ButtonGroupDirection::Horizontal, false, true) => [0.0, base_r, base_r, 0.0],
                    (ButtonGroupDirection::Vertical, true, false) => [base_r, base_r, 0.0, 0.0],
                    (ButtonGroupDirection::Vertical, false, true) => [0.0, 0.0, base_r, base_r],
                    _ => [0.0; 4],
                });
            }
            built_children.push(btn.build(cx));
        }

        let mut container = match self.direction {
            ButtonGroupDirection::Horizontal => row().gap(0.0).center_y(),
            ButtonGroupDirection::Vertical => col().gap(0.0),
        };
        if let Some(key) = self.key {
            container = container.key(key);
        }
        container.children(built_children)
    }
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use ep_tokens::types::to_hex;

    #[test]
    fn button_colors_match_element_plus_2_14_10_light_and_dark() {
        let light = ElTheme::light();
        let primary = Button::new("Primary").primary();
        let primary_tokens = resolve_button_tokens(&light, &primary, false);
        assert_eq!(to_hex(primary_tokens.bg), "#409EFF");
        assert_eq!(to_hex(primary_tokens.hover_bg), "#79BBFF");
        assert_eq!(to_hex(primary_tokens.active_bg), "#337ECC");
        assert_eq!(to_hex(primary_tokens.fg), "#FFFFFF");

        let plain = Button::new("Plain").primary().plain(true);
        let plain_tokens = resolve_button_tokens(&light, &plain, false);
        assert_eq!(to_hex(plain_tokens.bg), "#ECF5FF");
        assert_eq!(to_hex(plain_tokens.border.unwrap()), "#A0CFFF");
        assert_eq!(to_hex(plain_tokens.fg), "#409EFF");
        assert_eq!(to_hex(plain_tokens.hover_bg), "#409EFF");
        assert_eq!(to_hex(plain_tokens.hover_fg), "#FFFFFF");
        assert_eq!(to_hex(plain_tokens.active_bg), "#337ECC");

        let plain_dis = resolve_button_tokens(&light, &plain, true);
        assert_eq!(to_hex(plain_dis.fg), "#A0CFFF");
        assert_eq!(to_hex(plain_dis.bg), "#ECF5FF");
        assert_eq!(to_hex(plain_dis.border.unwrap()), "#D9ECFF");

        let dark = ElTheme::dark();
        let dark_plain = resolve_button_tokens(&dark, &plain, false);
        assert_eq!(to_hex(dark_plain.bg), "#18222C");
        assert_eq!(to_hex(dark_plain.border.unwrap()), "#2A598A");
        assert_eq!(to_hex(dark_plain.active_bg), "#66B1FF");

        // Element Plus `var.scss`: default disabled link/text uses `disabled-text-color` (`#A8ABB2`).
        let link_dis = resolve_button_tokens(&light, &Button::new("plain").link(true), true);
        let text_dis = resolve_button_tokens(&light, &Button::new("plain").text(true), true);
        assert_eq!(to_hex(link_dis.fg), "#A8ABB2");
        assert_eq!(to_hex(text_dis.fg), "#A8ABB2");
    }

    #[test]
    fn button_sizes_radii_and_cjk_spacing_render_cleanly() {
        assert_eq!(format_cjk_label("确定", true), "确 定");
        assert_eq!(format_cjk_label("确定", false), "确定");
        assert_eq!(format_cjk_label("Save", true), "Save");
        assert_eq!(format_cjk_label("确认提交", true), "确认提交");

        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            row()
                .size(600.0, 80.0)
                .gap(8.0)
                .child(Button::new("Large").size(ComponentSize::Large).key("b-lg").build(&cx))
                .child(Button::new("Default").key("b-md").build(&cx))
                .child(Button::new("Small").size(ComponentSize::Small).key("b-sm").build(&cx))
                .child(Button::new("Round").round(true).key("b-rd").build(&cx))
                .child(
                    Button::icon_only(&ep_primitives::icons::SEARCH)
                        .circle(true)
                        .key("b-circ")
                        .build(&cx),
                )
                .child(
                    Button::icon_only(&ep_primitives::icons::EDIT)
                        .padding_x(15.0)
                        .key("b-ic-rect")
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (600.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        let h_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect[3];
        let w_of = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap().rect[2];
        assert_eq!(h_of("b-lg"), 40.0);
        assert_eq!(h_of("b-md"), 32.0);
        assert_eq!(h_of("b-sm"), 24.0);
        assert_eq!((w_of("b-circ"), h_of("b-circ")), (32.0, 32.0));
        assert_eq!((w_of("b-ic-rect"), h_of("b-ic-rect")), (46.0, 32.0));
    }
}
