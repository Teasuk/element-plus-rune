//! Element Plus `2.14.10` 4-variant (`Outlined`, `Filled`, `Underlined`, `Borderless`) field
//! chrome primitive with `ValidateStatus`, `disabled`, semantic overrides, and
//! `WidgetStore`-backed `focus_within` state tracking.

use rune::{Anim, BoolHandler, Color, Cursor, El, Shadow, row};

use crate::context::UiCtx;
use crate::primitives::motion::MotionPrimitives;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, ValidateStatus, Variant};

/// Private wrapper type so `FieldChrome`'s uncontrolled `focus_within` state never collides
/// with other `bool` entries under the same `(scope, key)` in [`crate::WidgetStore`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FieldFocusState(bool);

/// Resolved Element Plus `2.14.10` color palette for a 4-variant field shell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldChromePalette {
    /// Resting fill color.
    pub bg: Color,
    /// Hovered fill color.
    pub hover_bg: Color,
    /// Active (focus-within) fill color.
    pub active_bg: Color,
    /// Resting border color (`None` for `Variant::Borderless`).
    pub border: Option<Color>,
    /// Hovered border color (`None` for `Variant::Borderless` or `disabled`).
    pub hover_border: Option<Color>,
    /// Active (focus-within) border color (`None` for `Variant::Borderless`).
    pub active_border: Option<Color>,
    /// Outer 2px focus halo color (`Some(...)` only for enabled `Variant::Outlined`).
    pub focus_halo: Option<Color>,
    /// Text foreground color inside the field.
    pub text_color: Color,
    /// Prefix/suffix icon foreground color inside the field.
    pub affix_color: Color,
}

/// Reusable Element Plus 4-variant field container chrome (`Outlined`, `Filled`, `Underlined`,
/// `Borderless`) with validation status tinting, disabled states, and `WidgetStore`-backed
/// `focus_within` transitions.
///
/// # Parity Guarantees (`theme-chalk/src/common/var.scss`)
/// - **`Outlined`**: `--el-input-bg-color` (`#FFFFFF` light / `#141414` dark), 1px `#DCDFE6`
///   border, `#C0C4CC` hover border, `#409EFF` focus border, `4px` base radius, subtle soft halo.
/// - **`Filled`**: Tinted `fill_color_light` (`#F5F7FA`) with transparent 1px border at rest,
///   flipping to `fill_color_blank` + 1px accent border with **no** outer halo on focus.
/// - **`Underlined`**: Zero corner radius and bottom-only border (`[0, 0, bw, 0]`) tinted on
///   hover/focus with no outer halo.
/// - **`Borderless`**: Transparent fill, zero border, and zero halo.
pub struct FieldChrome {
    key: String,
    variant: Variant,
    size: Option<ComponentSize>,
    status: Option<ValidateStatus>,
    disabled: bool,
    focused: Option<bool>,
    track_focus_within: bool,
    width: Option<f32>,
    px_override: Option<f32>,
    radius_override: Option<f32>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    border_color_override: Option<Color>,
    bg_override: Option<Color>,
    border_width_override: Option<f32>,
    active_border_color_override: Option<Color>,
}

impl FieldChrome {
    /// Creates a new [`FieldChrome`] builder keyed at `key` (scoped via [`UiCtx::scope`] in
    /// [`crate::WidgetStore`] for uncontrolled `focus_within` tracking).
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            variant: Variant::Outlined,
            size: None,
            status: None,
            disabled: false,
            focused: None,
            track_focus_within: true,
            width: None,
            px_override: None,
            radius_override: None,
            corners_override: None,
            border_sides_override: None,
            border_color_override: None,
            bg_override: None,
            border_width_override: None,
            active_border_color_override: None,
        }
    }

    /// Sets the surface variant (`Outlined`, `Filled`, `Underlined`, `Borderless`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the component size used for default radius, height, and padding in [`Self::shell`].
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the validation status (`None`, `Some(Error)`, `Some(Warning)`, `Some(Success)`).
    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    /// Disables hover, focus, and pointer interaction while applying disabled surface tokens.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Explicitly controls active focus styling instead of reading uncontrolled `focus_within`
    /// state from [`crate::WidgetStore`].
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }

    /// Optional controlled focus override (`None` falls back to [`crate::WidgetStore`] tracking).
    pub fn focused_opt(mut self, focused: Option<bool>) -> Self {
        self.focused = focused;
        self
    }

    /// Enables or disables attaching `on_focus_within_change_any` onto the element (default `true`).
    pub fn track_focus_within(mut self, track: bool) -> Self {
        self.track_focus_within = track;
        self
    }

    /// Fixes the shell width when constructing via [`Self::shell`] (defaults to `w_full()`).
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// Overrides horizontal padding in [`Self::shell`].
    pub fn padding_x(mut self, px: f32) -> Self {
        self.px_override = Some(px);
        self
    }

    /// Overrides uniform corner radius (`Underlined` still defaults to `0.0` unless overridden).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius_override = Some(radius);
        self
    }

    /// Overrides per-corner radii `[top_left, top_right, bottom_right, bottom_left]`.
    pub fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corners_override = Some(corners);
        self
    }

    /// Overrides active border side multipliers `[top, right, bottom, left]` (for input groups).
    pub fn border_sides(mut self, sides: [f32; 4]) -> Self {
        self.border_sides_override = Some(sides);
        self
    }

    /// Overrides resting border color.
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color_override = Some(color);
        self
    }

    /// Overrides border color when the field is active/focused (including hover while active).
    pub fn active_border_color(mut self, color: Color) -> Self {
        self.active_border_color_override = Some(color);
        self
    }

    /// Overrides background fill color across rest and hover states.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg_override = Some(color);
        self
    }

    /// Overrides border thickness in logical points (default `1.0`).
    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width_override = Some(width.max(0.0));
        self
    }

    /// Returns whether `(cx.scope(), key)` currently has uncontrolled `focus_within` recorded in
    /// [`crate::WidgetStore`], touching its frame epoch if present.
    pub fn is_focused(cx: &UiCtx, key: &str) -> bool {
        cx.store()
            .get::<FieldFocusState>(cx.scope(), key)
            .is_some_and(|st| st.0)
    }

    /// Programmatically sets or clears uncontrolled `focus_within` state in [`crate::WidgetStore`].
    pub fn set_focused(cx: &UiCtx, key: &str, focused: bool) {
        if focused {
            cx.store().set(cx.scope(), key, FieldFocusState(true));
        } else {
            cx.store().remove::<FieldFocusState>(cx.scope(), key);
        }
    }

    /// Computes default Element Plus corner radius for `(variant, _size)` (`border-radius-base 4px`).
    pub fn default_radius(theme: &ElTheme, variant: Variant, _size: ComponentSize) -> f32 {
        if variant == Variant::Underlined {
            0.0
        } else {
            theme.border_radius_base
        }
    }

    /// Computes default Element Plus horizontal inner padding (minus 1px border) for `size`:
    /// `Large => 15.0` (16px), `Default => 11.0` (12px), `Small => 7.0` (8px).
    pub fn default_pad_x(size: ComponentSize) -> f32 {
        match size {
            ComponentSize::Large => 15.0,
            ComponentSize::Default => 11.0,
            ComponentSize::Small => 7.0,
        }
    }

    /// Computes the focus outer halo color for `(theme, status)` (`Outlined` variant).
    pub fn focus_halo(theme: &ElTheme, status: Option<ValidateStatus>) -> Color {
        let alpha = if theme.dark { 0.24 } else { 0.12 };
        match status {
            Some(ValidateStatus::Error) => theme.danger.base.alpha(alpha),
            Some(ValidateStatus::Warning) => theme.warning.base.alpha(alpha),
            Some(ValidateStatus::Success) => theme.success.base.alpha(alpha),
            _ => theme.primary.base.alpha(alpha),
        }
    }

    /// Computes the hover border color for `(theme, status)`.
    pub fn hover_border(theme: &ElTheme, status: Option<ValidateStatus>) -> Color {
        match status {
            Some(ValidateStatus::Error) => theme.danger.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            Some(ValidateStatus::Success) => theme.success.base,
            _ => theme.border_color_hover,
        }
    }

    /// Computes the default text foreground color inside a field.
    pub fn text_color(
        theme: &ElTheme,
        variant: Variant,
        status: Option<ValidateStatus>,
        disabled: bool,
    ) -> Color {
        if disabled {
            theme.disabled_text_color
        } else if matches!(variant, Variant::Filled | Variant::Borderless) {
            match status {
                Some(ValidateStatus::Error) => theme.danger.base,
                Some(ValidateStatus::Warning) => theme.warning.base,
                _ => theme.components.input_text_color,
            }
        } else {
            theme.components.input_text_color
        }
    }

    /// Computes the default prefix/suffix icon color inside a field (`--el-input-icon-color`).
    pub fn affix_color(
        theme: &ElTheme,
        status: Option<ValidateStatus>,
        disabled: bool,
    ) -> Color {
        if disabled {
            theme.disabled_text_color
        } else {
            match status {
                Some(ValidateStatus::Error) => theme.danger.base,
                Some(ValidateStatus::Warning) => theme.warning.base,
                Some(ValidateStatus::Success) => theme.success.base,
                _ => theme.text_color_placeholder,
            }
        }
    }

    /// Resolves the full Element Plus [`FieldChromePalette`] for `(theme, variant, status, disabled)`.
    pub fn palette(
        theme: &ElTheme,
        variant: Variant,
        status: Option<ValidateStatus>,
        disabled: bool,
    ) -> FieldChromePalette {
        let accent = match status {
            Some(ValidateStatus::Error) => theme.danger.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            Some(ValidateStatus::Success) => theme.success.base,
            _ => theme.primary.base,
        };
        let status_border = match status {
            Some(ValidateStatus::Error) => theme.danger.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            Some(ValidateStatus::Success) => theme.success.base,
            _ => theme.components.input_border_color,
        };
        let text_color = Self::text_color(theme, variant, status, disabled);
        let affix_color = Self::affix_color(theme, status, disabled);

        if disabled {
            let (bg, border) = match variant {
                Variant::Borderless => (Color::TRANSPARENT, None),
                Variant::Underlined => (theme.components.input_bg_color, Some(theme.disabled_border_color)),
                Variant::Outlined | Variant::Filled => {
                    (theme.disabled_bg_color, Some(theme.disabled_border_color))
                }
            };
            return FieldChromePalette {
                bg,
                hover_bg: bg,
                active_bg: bg,
                border,
                hover_border: None,
                active_border: border,
                focus_halo: None,
                text_color,
                affix_color,
            };
        }

        let hover_b = Self::hover_border(theme, status);
        match variant {
            Variant::Outlined => FieldChromePalette {
                bg: theme.components.input_bg_color,
                hover_bg: theme.components.input_bg_color,
                active_bg: theme.components.input_bg_color,
                border: Some(status_border),
                hover_border: Some(hover_b),
                active_border: Some(accent),
                focus_halo: Some(Self::focus_halo(theme, status)),
                text_color,
                affix_color,
            },
            Variant::Filled => {
                let (rest_bg, h_bg) = match status {
                    Some(ValidateStatus::Error) => (theme.danger.light_9, theme.danger.light_8),
                    Some(ValidateStatus::Warning) => (theme.warning.light_9, theme.warning.light_8),
                    Some(ValidateStatus::Success) => (theme.success.light_9, theme.success.light_8),
                    _ => (theme.fill_color_light, theme.fill_color),
                };
                FieldChromePalette {
                    bg: rest_bg,
                    hover_bg: h_bg,
                    active_bg: theme.fill_color_blank,
                    border: Some(Color::TRANSPARENT),
                    hover_border: Some(Color::TRANSPARENT),
                    active_border: Some(accent),
                    focus_halo: None,
                    text_color,
                    affix_color,
                }
            }
            Variant::Underlined => FieldChromePalette {
                bg: theme.components.input_bg_color,
                hover_bg: theme.components.input_bg_color,
                active_bg: theme.components.input_bg_color,
                border: Some(status_border),
                hover_border: Some(hover_b),
                active_border: Some(accent),
                focus_halo: None,
                text_color,
                affix_color,
            },
            Variant::Borderless => FieldChromePalette {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                border: None,
                hover_border: None,
                active_border: None,
                focus_halo: None,
                text_color,
                affix_color,
            },
        }
    }

    /// Applies Element Plus 4-variant field chrome and `WidgetStore`-backed `focus_within`
    /// transitions onto an existing container `box_el`.
    pub fn apply(self, mut box_el: El, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let pal = Self::palette(theme, self.variant, self.status, self.disabled);
        let uncontrolled = self.focused.is_none();
        let active = if self.disabled {
            false
        } else {
            self.focused.unwrap_or_else(|| Self::is_focused(cx, &self.key))
        };
        let bw = self.border_width_override.unwrap_or(1.0);

        if let Some(corners) = self.corners_override {
            box_el = box_el.corners(corners);
        } else if let Some(r) = self.radius_override {
            box_el = box_el.radius(r);
        } else if self.variant == Variant::Underlined {
            box_el = box_el.radius(0.0);
        } else if let Some(sz) = self.size {
            box_el = box_el.radius(Self::default_radius(theme, self.variant, sz));
        }

        let fill_color = self
            .bg_override
            .unwrap_or(if active { pal.active_bg } else { pal.bg });
        box_el = box_el.fill(fill_color);

        if bw > 0.0
            && (self.variant != Variant::Borderless
                || self.border_color_override.is_some()
                || self.active_border_color_override.is_some())
        {
            let eff_border = if active {
                self.active_border_color_override
                    .unwrap_or_else(|| pal.active_border.unwrap_or(theme.primary.base))
            } else {
                self.border_color_override
                    .unwrap_or_else(|| pal.border.unwrap_or(theme.border_color))
            };
            box_el = match (self.variant, self.border_sides_override) {
                (Variant::Underlined, _) => box_el
                    .border_sides([0.0, 0.0, bw, 0.0], eff_border)
                    .border_layout(),
                (_, Some(sides)) => box_el
                    .border_sides(
                        [sides[0] * bw, sides[1] * bw, sides[2] * bw, sides[3] * bw],
                        eff_border,
                    )
                    .border_layout(),
                _ => box_el.border(bw, eff_border).border_layout(),
            };
        }

        if self.disabled {
            return box_el.cursor(Cursor::NotAllowed);
        }

        let hover_bg = self
            .bg_override
            .unwrap_or(if active { pal.active_bg } else { pal.hover_bg });
        match self.variant {
            Variant::Outlined => {
                let hb = if active {
                    self.active_border_color_override
                        .or(pal.active_border)
                        .unwrap_or(theme.primary.base)
                } else {
                    self.border_color_override
                        .or(pal.hover_border)
                        .unwrap_or(theme.border_color_hover)
                };
                box_el = box_el.hover_border(hb).hover_fill(hover_bg);
                if active && let Some(halo) = pal.focus_halo {
                    box_el = box_el.box_shadow(Shadow {
                        spread: 2.0,
                        blur: 2.0,
                        color: halo,
                        ..Shadow::default()
                    });
                }
            }
            Variant::Filled => {
                let hb = if active {
                    self.active_border_color_override
                        .or(pal.active_border)
                        .unwrap_or(theme.primary.base)
                } else {
                    self.border_color_override.unwrap_or(Color::TRANSPARENT)
                };
                box_el = box_el.hover_border(hb).hover_fill(hover_bg);
            }
            Variant::Underlined => {
                let hb = if active {
                    self.active_border_color_override
                        .or(pal.active_border)
                        .unwrap_or(theme.primary.base)
                } else {
                    self.border_color_override
                        .or(pal.hover_border)
                        .unwrap_or(theme.border_color_hover)
                };
                box_el = box_el.hover_border(hb);
            }
            Variant::Borderless => {
                if let Some(bc) = if active {
                    self.active_border_color_override
                        .or(self.border_color_override)
                } else {
                    self.border_color_override
                } {
                    box_el = box_el.hover_border(bc);
                }
            }
        }

        if !theme.motion {
            box_el = box_el.hover_motion(Anim::INSTANT, Anim::INSTANT);
        } else {
            let hover_anim = MotionPrimitives::hover_anim(theme);
            box_el = box_el.hover_motion(hover_anim, hover_anim);
        }

        if self.track_focus_within && uncontrolled {
            let store = cx.store().clone();
            let scope: String = cx.scope().to_owned();
            let key = self.key;
            box_el = box_el.chain_on_focus_within_change_handler(BoolHandler::from_erased(
                move |_, within, tx| {
                    let prev = store
                        .get::<FieldFocusState>(&scope, &key)
                        .is_some_and(|st| st.0);
                    if prev == within {
                        tx.live_only();
                        return;
                    }
                    if within {
                        store.set(&scope, &key, FieldFocusState(true));
                    } else {
                        store.remove::<FieldFocusState>(&scope, &key);
                    }
                },
            ));
        }
        box_el
    }

    /// Builds a ready-sized Element Plus field shell around `child` using `size`
    /// height/padding/radii and applies [`Self::apply`].
    pub fn shell(self, child: El, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let pad_x = self
            .px_override
            .unwrap_or_else(|| Self::default_pad_x(size));
        let radius = self
            .radius_override
            .unwrap_or_else(|| Self::default_radius(theme, self.variant, size));
        let mut container = row()
            .key(format!("{}/box", self.key))
            .h(h)
            .px(pad_x)
            .gap(theme.padding_xs)
            .center_y()
            .corners(self.corners_override.unwrap_or([radius; 4]))
            .child(child.grow(1.0).min_w(0.0));
        container = if let Some(w) = self.width {
            container.w(w)
        } else {
            container.w_full()
        };
        self.apply(container, cx)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, col, el, text_input, TextEdit};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use ep_tokens::types::hex;

    fn el_by_key<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected clickable key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    #[test]
    fn runtime_four_variant_focus_within_transitions_and_store_isolation() {
        struct State {
            out_ed: TextEdit,
            fill_ed: TextEdit,
            under_ed: TextEdit,
            borderless_ed: TextEdit,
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

            let mk_field = |id: &str,
                            ed: &TextEdit,
                            lens: rune::EditLens,
                            variant: Variant,
                            status: Option<ValidateStatus>| {
                let inner = text_input(ed, theme.font_base())
                    .key(id.to_owned())
                    .single_line()
                    .h_full()
                    .color(theme.text_color_regular)
                    .on_edit_handler(lens);
                FieldChrome::new(id)
                    .variant(variant)
                    .status(status)
                    .width(240.0)
                    .shell(inner, &ui_cx)
            };

            let body = col()
                .padding(16.0)
                .gap(12.0)
                .child(mk_field(
                    "f-out",
                    &s.out_ed,
                    rune::EditLens::new(|s: &mut State| &mut s.out_ed),
                    Variant::Outlined,
                    None,
                ))
                .child(mk_field(
                    "f-fill",
                    &s.fill_ed,
                    rune::EditLens::new(|s: &mut State| &mut s.fill_ed),
                    Variant::Filled,
                    None,
                ))
                .child(mk_field(
                    "f-under",
                    &s.under_ed,
                    rune::EditLens::new(|s: &mut State| &mut s.under_ed),
                    Variant::Underlined,
                    Some(ValidateStatus::Error),
                ))
                .child(mk_field(
                    "f-none",
                    &s.borderless_ed,
                    rune::EditLens::new(|s: &mut State| &mut s.borderless_ed),
                    Variant::Borderless,
                    Some(ValidateStatus::Success),
                ))
                .child(el().key("blur-target").size(60.0, 24.0).focusable(true));
            ElApp::new(body).build(&ui_cx)
        }

        let store = WidgetStore::new();
        let mut rt = Runtime::new(
            State {
                out_ed: TextEdit::new("a"),
                fill_ed: TextEdit::new("b"),
                under_ed: TextEdit::new("c"),
                borderless_ed: TextEdit::new("d"),
                store: store.clone(),
            },
            view,
            (400.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        let theme = ElTheme::light();

        let out_rest = el_by_key(&rt, "f-out/box");
        let fill_rest = el_by_key(&rt, "f-fill/box");
        let under_rest = el_by_key(&rt, "f-under/box");
        let none_rest = el_by_key(&rt, "f-none/box");

        assert_eq!(out_rest.fill, theme.components.input_bg_color);
        assert_eq!(fill_rest.fill, theme.fill_color_light);
        assert_eq!(under_rest.fill, theme.components.input_bg_color);
        assert_eq!(none_rest.fill, Color::TRANSPARENT);

        click_key(&mut rt, "f-fill");
        rt.frame(0.016);
        let fill_focus = el_by_key(&rt, "f-fill/box");
        assert_eq!(fill_focus.fill, theme.fill_color_blank);
        assert_eq!(store.active_entry_count(), 1);
        let pal_fill = FieldChrome::palette(&theme, Variant::Filled, None, false);
        assert_eq!(pal_fill.active_border, Some(theme.primary.base));
        assert_eq!(pal_fill.focus_halo, None);

        click_key(&mut rt, "f-out");
        rt.frame(0.016);
        assert_eq!(el_by_key(&rt, "f-fill/box").fill, theme.fill_color_light);
        let pal_out = FieldChrome::palette(&theme, Variant::Outlined, None, false);
        assert!(pal_out.focus_halo.is_some());

        click_key(&mut rt, "f-under");
        rt.frame(0.016);
        let under_focus = el_by_key(&rt, "f-under/box");
        assert_eq!(under_focus.fill, theme.components.input_bg_color);
        assert_eq!(
            FieldChrome::default_radius(&theme, Variant::Underlined, ComponentSize::Default),
            0.0
        );
        let pal_under =
            FieldChrome::palette(&theme, Variant::Underlined, Some(ValidateStatus::Error), false);
        assert_eq!(pal_under.active_border, Some(theme.danger.base));
        assert_eq!(pal_under.focus_halo, None);

        click_key(&mut rt, "blur-target");
        rt.frame(0.016);
        assert_eq!(store.active_entry_count(), 0);
    }

    #[test]
    fn palette_matches_element_plus_defaults_disabled_and_statuses() {
        let theme = ElTheme::light();
        let out = FieldChrome::palette(&theme, Variant::Outlined, None, false);
        assert_eq!(out.border, Some(hex(0xDCDFE6)));
        assert_eq!(out.hover_border, Some(hex(0xC0C4CC)));
        assert_eq!(out.active_border, Some(hex(0x409EFF)));
        assert_eq!(
            FieldChrome::default_radius(&theme, Variant::Outlined, ComponentSize::Default),
            4.0
        );

        let dis_out = FieldChrome::palette(&theme, Variant::Outlined, None, true);
        assert_eq!(dis_out.bg, hex(0xF5F7FA));
        assert_eq!(dis_out.hover_border, None);
        assert_eq!(dis_out.focus_halo, None);

        let warn_fill =
            FieldChrome::palette(&theme, Variant::Filled, Some(ValidateStatus::Warning), false);
        assert_eq!(warn_fill.bg, theme.warning.light_9);
        assert_eq!(warn_fill.hover_bg, theme.warning.light_8);
        assert_eq!(warn_fill.active_bg, theme.fill_color_blank);
        assert_eq!(warn_fill.active_border, Some(theme.warning.base));
        assert_eq!(warn_fill.focus_halo, None);
    }

    #[test]
    fn active_border_color_override_persists_when_focused() {
        struct State {
            focused: bool,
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
            let purple = hex(0x722ED1);
            let body = FieldChrome::new("ovr")
                .variant(Variant::Outlined)
                .focused(s.focused)
                .track_focus_within(false)
                .border_color(purple)
                .active_border_color(purple)
                .apply(el().key("ovr-box").w(120.0).h(32.0), &ui_cx);
            ElApp::new(body).build(&ui_cx)
        }

        let purple = hex(0x722ED1);
        let mut rt = Runtime::new(
            State {
                focused: false,
                store: WidgetStore::new(),
            },
            view,
            (200.0, 100.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_eq!(el_by_key(&rt, "ovr-box").border_color, Some(purple));

        rt.update(|s, _| s.focused = true);
        rt.frame(0.016);
        assert_eq!(el_by_key(&rt, "ovr-box").border_color, Some(purple));
    }
}
