//! Element Plus `2.14.10` `Switch` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/switch/` and
//! `.ref/element-plus/packages/theme-chalk/src/switch.scss`.

use std::fmt;
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, El, LoopSpec, StateAccess, TextStyle, Tx, TxHandler, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::motion::slide_anim;
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, IconSource, PartModifiers, Slot,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::ComponentSize;

const DEFAULT_STORE_KEY: &str = "el-switch";
const SWITCH_LABEL_GAP: f32 = 10.0;
const SWITCH_THUMB_INSET: f32 = 1.0;
const SWITCH_INNER_GAP: f32 = 2.0;
const SWITCH_DISABLED_OPACITY: f32 = 0.6;
const SWITCH_LOADING_ARC_FRAC: f32 = 0.72;
const SWITCH_LOADING_PERIOD_SECS: f32 = 1.0;
const SWITCH_INNER_FONT_SIZE: f32 = 12.0;

/// Type-erased value change callback invoked with the target [`SwitchValue`] and [`Tx`].
pub type SwitchChangeFn = Rc<dyn Fn(StateAccess<'_>, &SwitchValue, &mut Tx)>;

/// Type-erased synchronous guard invoked before toggling (matches Element Plus `beforeChange`).
/// Returning `false` cancels the state transition.
pub type SwitchBeforeChangeFn = Rc<dyn Fn(StateAccess<'_>, &SwitchValue, &mut Tx) -> bool>;

/// Switch model value matching Element Plus `SwitchProps['modelValue']`
/// (`boolean | string | number`).
#[derive(Clone, Debug, PartialEq)]
pub enum SwitchValue {
    Bool(bool),
    String(String),
    Number(f64),
}

impl Default for SwitchValue {
    fn default() -> Self {
        Self::Bool(false)
    }
}

impl SwitchValue {
    /// Returns the boolean value when this variant is [`SwitchValue::Bool`].
    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Returns the string slice when this variant is [`SwitchValue::String`].
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// Returns the numeric value when this variant is [`SwitchValue::Number`].
    pub const fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }
}

impl fmt::Display for SwitchValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(b) => write!(f, "{b}"),
            Self::String(s) => f.write_str(s),
            Self::Number(n) => write!(f, "{n}"),
        }
    }
}

impl From<bool> for SwitchValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<&str> for SwitchValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for SwitchValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<i32> for SwitchValue {
    fn from(value: i32) -> Self {
        Self::Number(value as f64)
    }
}

impl From<i64> for SwitchValue {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f64> for SwitchValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

/// Semantic sub-parts of [`Switch`] customizable via [`PartModifiers<SwitchPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwitchPart {
    Root,
    LeftLabel,
    RightLabel,
    Core,
    Inner,
    Action,
}

#[derive(Clone, Debug, PartialEq)]
struct SwitchState {
    value: SwitchValue,
}

#[derive(Clone, Copy, Debug)]
struct SwitchMetrics {
    height: f32,
    font_size: f32,
    core_width: f32,
    core_height: f32,
    core_radius: f32,
    button_size: f32,
    content_padding: f32,
    action_icon_size: f32,
    inner_icon_size: f32,
    loading_stroke_width: f32,
}

impl SwitchMetrics {
    fn for_size(size: ComponentSize) -> Self {
        match size {
            ComponentSize::Large => Self {
                height: 40.0,
                font_size: 14.0,
                core_width: 50.0,
                core_height: 24.0,
                core_radius: 12.0,
                button_size: 20.0,
                content_padding: 6.0,
                action_icon_size: 14.0,
                inner_icon_size: 12.0,
                loading_stroke_width: 1.6,
            },
            ComponentSize::Default => Self {
                height: 32.0,
                font_size: 14.0,
                core_width: 40.0,
                core_height: 20.0,
                core_radius: 10.0,
                button_size: 16.0,
                content_padding: 4.0,
                action_icon_size: 12.0,
                inner_icon_size: 12.0,
                loading_stroke_width: 1.6,
            },
            ComponentSize::Small => Self {
                height: 24.0,
                font_size: 12.0,
                core_width: 30.0,
                core_height: 16.0,
                core_radius: 8.0,
                button_size: 12.0,
                content_padding: 2.0,
                action_icon_size: 8.0,
                inner_icon_size: 10.0,
                loading_stroke_width: 1.4,
            },
        }
    }
}

/// Element Plus `2.14.10` `Switch` builder (`<el-switch>`).
///
/// Supports both controlled mode (via [`Self::checked`] / [`Self::model_value`]) and uncontrolled
/// mode backed by [`ep_primitives::store::WidgetStore`] (zero `thread_local!`).
pub struct Switch {
    key: Option<String>,
    model_value: Option<SwitchValue>,
    default_value: Option<SwitchValue>,
    active_value: SwitchValue,
    inactive_value: SwitchValue,
    disabled: Option<bool>,
    loading: bool,
    size: Option<ComponentSize>,
    width: Option<f32>,
    inline_prompt: bool,
    active_text: Option<String>,
    inactive_text: Option<String>,
    active_icon: Option<IconSource>,
    inactive_icon: Option<IconSource>,
    active_slot: Option<Slot>,
    inactive_slot: Option<Slot>,
    active_action_icon: Option<IconSource>,
    inactive_action_icon: Option<IconSource>,
    active_action_slot: Option<Slot>,
    inactive_action_slot: Option<Slot>,
    active_color: Option<Color>,
    inactive_color: Option<Color>,
    border_color: Option<Color>,
    name: Option<String>,
    aria_label: Option<String>,
    before_change: Option<SwitchBeforeChangeFn>,
    change_handlers: Vec<SwitchChangeFn>,
    parts: PartModifiers<SwitchPart>,
}

impl Default for Switch {
    fn default() -> Self {
        Self::new()
    }
}

impl Switch {
    /// Creates an uncontrolled `Switch` defaulting to `false`.
    pub fn new() -> Self {
        Self {
            key: None,
            model_value: None,
            default_value: None,
            active_value: SwitchValue::Bool(true),
            inactive_value: SwitchValue::Bool(false),
            disabled: None,
            loading: false,
            size: None,
            width: None,
            inline_prompt: false,
            active_text: None,
            inactive_text: None,
            active_icon: None,
            inactive_icon: None,
            active_slot: None,
            inactive_slot: None,
            active_action_icon: None,
            inactive_action_icon: None,
            active_action_slot: None,
            inactive_action_slot: None,
            active_color: None,
            inactive_color: None,
            border_color: None,
            name: None,
            aria_label: None,
            before_change: None,
            change_handlers: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element and [`WidgetStore`] key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the controlled boolean value.
    pub fn checked(mut self, checked: bool) -> Self {
        self.model_value = Some(SwitchValue::Bool(checked));
        self
    }

    /// Sets the controlled [`SwitchValue`] (supports `bool`, `&str`, `String`, `i32`, `i64`, `f64`).
    pub fn model_value(mut self, value: impl Into<SwitchValue>) -> Self {
        self.model_value = Some(value.into());
        self
    }

    /// Sets the initial boolean value for uncontrolled mode.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_value = Some(SwitchValue::Bool(checked));
        self
    }

    /// Sets the initial [`SwitchValue`] for uncontrolled mode.
    pub fn default_value(mut self, value: impl Into<SwitchValue>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets the value representing the `on` state (default `true`).
    pub fn active_value(mut self, value: impl Into<SwitchValue>) -> Self {
        self.active_value = value.into();
        self
    }

    /// Sets the value representing the `off` state (default `false`).
    pub fn inactive_value(mut self, value: impl Into<SwitchValue>) -> Self {
        self.inactive_value = value.into();
        self
    }

    /// Disables or enables the switch (`None` inherits `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Renders a [`CircularArc`] loading indicator inside the thumb and blocks switching.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Overrides the switch [`ComponentSize`] (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Fixes the width of the switch core track in logical points (`>= 0.0`).
    pub fn width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.width = Some(width.max(0.0));
        }
        self
    }

    /// Displays `active_text`/`inactive_text` or icons inside the track instead of beside it.
    pub fn inline_prompt(mut self, enabled: bool) -> Self {
        self.inline_prompt = enabled;
        self
    }

    /// Text displayed when in the `on` state.
    pub fn active_text(mut self, text: impl Into<String>) -> Self {
        self.active_text = Some(text.into());
        self
    }

    /// Text displayed when in the `off` state.
    pub fn inactive_text(mut self, text: impl Into<String>) -> Self {
        self.inactive_text = Some(text.into());
        self
    }

    /// Icon displayed when in the `on` state (overrides `active_text`).
    pub fn active_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.active_icon = Some(icon.into());
        self
    }

    /// Icon displayed when in the `off` state (overrides `inactive_text`).
    pub fn inactive_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.inactive_icon = Some(icon.into());
        self
    }

    /// Custom slot displayed when in the `on` state (overrides `active_icon` and `active_text`).
    pub fn active_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.active_slot = Some(slot.into());
        self
    }

    /// Custom slot displayed when in the `off` state (overrides `inactive_icon` and `inactive_text`).
    pub fn inactive_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.inactive_slot = Some(slot.into());
        self
    }

    /// Icon displayed inside the thumb when in the `on` state.
    pub fn active_action_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.active_action_icon = Some(icon.into());
        self
    }

    /// Icon displayed inside the thumb when in the `off` state.
    pub fn inactive_action_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.inactive_action_icon = Some(icon.into());
        self
    }

    /// Custom slot displayed inside the thumb when in the `on` state (overrides `active_action_icon`).
    pub fn active_action_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.active_action_slot = Some(slot.into());
        self
    }

    /// Custom slot displayed inside the thumb when in the `off` state (overrides `inactive_action_icon`).
    pub fn inactive_action_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.inactive_action_slot = Some(slot.into());
        self
    }

    /// Overrides the active (`--el-switch-on-color`) track color (defaults to `theme.primary.base`).
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Overrides the inactive (`--el-switch-off-color`) track color (defaults to `theme.border_color`).
    pub fn inactive_color(mut self, color: Color) -> Self {
        self.inactive_color = Some(color);
        self
    }

    /// Overrides `--el-switch-border-color` (defaults to the active/inactive track color).
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Records an optional form field name used as fallback accessible label.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the accessible `aria-label`.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Synchronous guard invoked before toggling; return `false` to prevent switching.
    pub fn before_change(mut self, f: impl Fn() -> bool + 'static) -> Self {
        self.before_change = Some(Rc::new(move |_, _, _| f()));
        self
    }

    /// Type-erased `before_change` guard receiving `StateAccess`, the proposed next value, and `Tx`.
    pub fn before_change_handler(
        mut self,
        f: impl Fn(StateAccess<'_>, &SwitchValue, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.before_change = Some(Rc::new(f));
        self
    }

    /// Typed boolean change callback for standard `bool` switches.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.change_handlers.push(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val.as_bool().unwrap_or(false));
            }
        }));
        self
    }

    /// Typed value change callback for extended `SwitchValue` switches.
    pub fn on_change_value<S: 'static>(
        mut self,
        f: impl Fn(&mut S, SwitchValue) + 'static,
    ) -> Self {
        self.change_handlers.push(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val.clone());
            }
        }));
        self
    }

    /// Typed value + [`Tx`] change callback.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, SwitchValue, &mut Tx) + 'static,
    ) -> Self {
        self.change_handlers.push(Rc::new(move |mut s, val, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val.clone(), tx);
            }
        }));
        self
    }

    /// State-erased value + [`Tx`] change callback.
    pub fn on_change_handler(
        mut self,
        f: impl Fn(SwitchValue, &mut Tx) + 'static,
    ) -> Self {
        self.change_handlers
            .push(Rc::new(move |_, val, tx| f(val.clone(), tx)));
        self
    }

    /// Attaches a [`PartModifiers<SwitchPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<SwitchPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`SwitchPart`].
    pub fn map_part(
        mut self,
        part: SwitchPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root switch element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `Switch` element against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = SwitchMetrics::for_size(size);

        let root_key = self
            .key
            .clone()
            .unwrap_or_else(|| DEFAULT_STORE_KEY.to_owned());
        let is_controlled = self.model_value.is_some();
        let controlled_state = self
            .model_value
            .as_ref()
            .map(|v| SwitchState { value: v.clone() });
        let default_val = self
            .default_value
            .clone()
            .unwrap_or_else(|| self.inactive_value.clone());

        let state = cx.store().resolve_state(
            cx.scope(),
            &root_key,
            controlled_state.as_ref(),
            || SwitchState { value: default_val },
        );

        let checked = state.value == self.active_value;
        let disabled = self.disabled.unwrap_or_else(|| cx.field_disabled());
        let switch_disabled = disabled || self.loading;
        let interactive = !switch_disabled;

        let on_color = self.active_color.unwrap_or(theme.primary.base);
        let off_color = self.inactive_color.unwrap_or(theme.border_color);
        let track_bg = if checked { on_color } else { off_color };
        let track_border = self.border_color.unwrap_or(track_bg);
        let action_fg = track_bg;

        let anim = if theme.motion {
            slide_anim(theme)
        } else {
            Anim::INSTANT
        };

        let has_inactive_content = self.inactive_slot.is_some()
            || self.inactive_icon.is_some()
            || self
                .inactive_text
                .as_deref()
                .is_some_and(|s| !s.is_empty());
        let has_active_content = self.active_slot.is_some()
            || self.active_icon.is_some()
            || self
                .active_text
                .as_deref()
                .is_some_and(|s| !s.is_empty());

        let label_font = TextStyle::new(metrics.font_size, 500.0).lh(metrics.core_height);
        let inner_font = TextStyle::new(SWITCH_INNER_FONT_SIZE, 400.0).lh(metrics.button_size);

        let mut root = row()
            .key(root_key.clone())
            .role("switch")
            .checked(checked)
            .w_fit()
            .h(metrics.height)
            .center_y()
            .gap(SWITCH_LABEL_GAP)
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if let Some(lbl) = resolve_aria_label(&self) {
            root = root.label(lbl);
        }

        if interactive {
            root = root
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, on_color);
        } else {
            root = root
                .opacity(SWITCH_DISABLED_OPACITY)
                .cursor(Cursor::NotAllowed);
            if disabled {
                root = root.disabled(true);
            } else {
                root = root.aria_disabled(true);
            }
        }

        // Left label (`!inline_prompt`).
        if !self.inline_prompt && has_inactive_content {
            let color = if !checked {
                theme.primary.base
            } else {
                theme.text_color_primary
            };
            let content = build_prompt_content(
                self.inactive_slot.as_ref(),
                self.inactive_icon.as_ref(),
                self.inactive_text.as_deref(),
                metrics.inner_icon_size,
                label_font,
                color,
                false,
                cx,
            );
            let left_lbl = row()
                .key(format!("{root_key}/label-left"))
                .h(metrics.core_height)
                .center_y()
                .color(color)
                .child(content);
            root = root.child(self.parts.apply_part(SwitchPart::LeftLabel, left_lbl, theme));
        }

        // Core pill track.
        let mut core = row()
            .key(format!("{root_key}/core"))
            .h(metrics.core_height)
            .radius(metrics.core_radius)
            .fill(track_bg)
            .border(1.0, track_border)
            .center_y();

        if let Some(explicit_w) = self.width {
            core = core.w(explicit_w).min_w(explicit_w);
        } else {
            core = core.min_w(metrics.core_width);
        }

        // Inline prompt stays mounted inside core with fixed topology when `inline_prompt` is set.
        if self.inline_prompt {
            let truncate = self.width.is_some();
            let (slot, icon, txt) = if checked {
                (
                    self.active_slot.as_ref(),
                    self.active_icon.as_ref(),
                    self.active_text.as_deref(),
                )
            } else {
                (
                    self.inactive_slot.as_ref(),
                    self.inactive_icon.as_ref(),
                    self.inactive_text.as_deref(),
                )
            };
            let inner_content = build_prompt_content(
                slot,
                icon,
                txt,
                metrics.inner_icon_size,
                inner_font,
                theme.color_white,
                truncate,
                cx,
            );
            let (pad_left, pad_right) = if checked {
                (
                    metrics.content_padding + SWITCH_THUMB_INSET,
                    metrics.button_size + SWITCH_INNER_GAP + SWITCH_THUMB_INSET,
                )
            } else {
                (
                    metrics.button_size + SWITCH_INNER_GAP + SWITCH_THUMB_INSET,
                    metrics.content_padding + SWITCH_THUMB_INSET,
                )
            };
            let mut inner = row()
                .key(format!("{root_key}/inner"))
                .h(metrics.button_size)
                .pl(pad_left)
                .pr(pad_right)
                .center()
                .clip_x()
                .color(theme.color_white)
                .child(inner_content);
            if truncate {
                inner = inner.w_full().min_w(0.0);
            } else {
                inner = inner.grow(1.0);
            }
            core = core.child(self.parts.apply_part(SwitchPart::Inner, inner, theme));
        }

        // Action thumb content (loading CircularArc > custom action slot > action icon).
        let mut thumb = el()
            .key(format!("{root_key}/action"))
            .w(metrics.button_size)
            .h(metrics.button_size)
            .shrink_by(0.0)
            .radius(metrics.button_size * 0.5)
            .fill(theme.color_white)
            .center()
            .color(action_fg)
            .animated_changes()
            .frame_motion(anim);

        if self.loading {
            let spinner_sz = metrics.action_icon_size.max(8.0);
            let arc = CircularArc::new(spinner_sz, SWITCH_LOADING_ARC_FRAC)
                .key(format!("{root_key}/loading-arc"))
                .stroke_width(metrics.loading_stroke_width)
                .cap(CircularArcCap::Round)
                .trail_color(Color::TRANSPARENT)
                .active_color(action_fg)
                .build_ctx(cx);
            let mut arc_wrap = el()
                .key(format!("{root_key}/loading-wrap"))
                .size(spinner_sz, spinner_sz)
                .center()
                .origin(0.5, 0.5)
                .child(arc);
            if theme.motion {
                arc_wrap = arc_wrap.looping(LoopSpec::rotation(SWITCH_LOADING_PERIOD_SECS as f64));
            }
            thumb = thumb.child(arc_wrap);
        } else {
            let (action_slot, action_icon) = if checked {
                (
                    self.active_action_slot.as_ref(),
                    self.active_action_icon.as_ref(),
                )
            } else {
                (
                    self.inactive_action_slot.as_ref(),
                    self.inactive_action_icon.as_ref(),
                )
            };
            if let Some(slot) = action_slot {
                let slot_font = TextStyle::new(SWITCH_INNER_FONT_SIZE, 500.0).lh(metrics.button_size);
                thumb = thumb.child(slot.render_styled(cx, slot_font, action_fg));
            } else if let Some(ic) = action_icon {
                thumb = thumb.child(
                    ElIcon::new(ic.clone())
                        .size(metrics.action_icon_size)
                        .color(action_fg)
                        .build(cx),
                );
            }
        }

        let thumb = self.parts.apply_part(SwitchPart::Action, thumb, theme);

        // Fixed-topology pinned overlay track lets the circular thumb slide smoothly across any
        // core width (default, explicit `width`, or auto-expanded `inline_prompt`).
        let thumb_track = row()
            .key(format!("{root_key}/thumb-track"))
            .pin(
                Some(SWITCH_THUMB_INSET),
                Some(SWITCH_THUMB_INSET),
                Some(SWITCH_THUMB_INSET),
                Some(SWITCH_THUMB_INSET),
            )
            .center_y()
            .inert()
            .a11y_hidden()
            .child(
                el().key(format!("{root_key}/thumb-spacer-start"))
                    .grow(if checked { 1.0 } else { 0.0 })
                    .h(metrics.button_size)
                    .animated_changes()
                    .frame_motion(anim),
            )
            .child(thumb)
            .child(
                el().key(format!("{root_key}/thumb-spacer-end"))
                    .grow(if checked { 0.0 } else { 1.0 })
                    .h(metrics.button_size)
                    .animated_changes()
                    .frame_motion(anim),
            );

        core = core.child(thumb_track);
        root = root.child(self.parts.apply_part(SwitchPart::Core, core, theme));

        // Right label (`!inline_prompt`).
        if !self.inline_prompt && has_active_content {
            let color = if checked {
                theme.primary.base
            } else {
                theme.text_color_primary
            };
            let content = build_prompt_content(
                self.active_slot.as_ref(),
                self.active_icon.as_ref(),
                self.active_text.as_deref(),
                metrics.inner_icon_size,
                label_font,
                color,
                false,
                cx,
            );
            let right_lbl = row()
                .key(format!("{root_key}/label-right"))
                .h(metrics.core_height)
                .center_y()
                .color(color)
                .child(content);
            root = root.child(
                self.parts
                    .apply_part(SwitchPart::RightLabel, right_lbl, theme),
            );
        }

        if interactive {
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let state_key = root_key.clone();
            let next_value = if checked {
                self.inactive_value.clone()
            } else {
                self.active_value.clone()
            };
            let before_change = self.before_change.clone();
            let handlers = self.change_handlers.clone();
            let motion_enabled = theme.motion;

            root = root.on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some(ref guard) = before_change
                    && !guard(s.reborrow(), &next_value, tx)
                {
                    tx.live_only();
                    return;
                }
                if !is_controlled {
                    let next_for_store = next_value.clone();
                    store.update(
                        &scope,
                        &state_key,
                        || SwitchState {
                            value: next_for_store.clone(),
                        },
                        |st| {
                            st.value = next_for_store.clone();
                        },
                    );
                    if motion_enabled {
                        tx.animated();
                    } else {
                        tx.instant();
                        tx.color_motion(rune::Spring::NONE);
                    }
                }
                for cb in &handlers {
                    cb(s.reborrow(), &next_value, tx);
                }
                if !motion_enabled {
                    tx.instant();
                    tx.color_motion(rune::Spring::NONE);
                }
            }));
        }

        let root = self.parts.apply_part(SwitchPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[allow(clippy::too_many_arguments)]
fn build_prompt_content(
    slot: Option<&Slot>,
    icon: Option<&IconSource>,
    label_text: Option<&str>,
    icon_size: f32,
    font: TextStyle,
    color: Color,
    truncate: bool,
    cx: &UiCtx,
) -> El {
    if let Some(s) = slot {
        return s.render_styled(cx, font, color);
    }
    if let Some(ic) = icon {
        return ElIcon::new(ic.clone())
            .size(icon_size)
            .color(color)
            .build(cx);
    }
    if let Some(txt) = label_text.filter(|s| !s.is_empty()) {
        let mut node = text(txt.to_owned()).font(font).color(color);
        if truncate {
            node = node.min_w(0.0).truncate().clip_x();
        }
        return node;
    }
    el()
}

fn resolve_aria_label(sw: &Switch) -> Option<String> {
    if let Some(label) = sw.aria_label.as_deref().filter(|s| !s.trim().is_empty()) {
        return Some(label.to_owned());
    }
    if let Some(name) = sw.name.as_deref().filter(|s| !s.trim().is_empty()) {
        return Some(name.to_owned());
    }
    let active = sw.active_text.as_deref().filter(|s| !s.trim().is_empty());
    let inactive = sw.inactive_text.as_deref().filter(|s| !s.trim().is_empty());
    match (inactive, active) {
        (Some(a), Some(b)) => Some(format!("{a} / {b}")),
        (Some(a), None) => Some(a.to_owned()),
        (None, Some(b)) => Some(b.to_owned()),
        (None, None) => None,
    }
}

#[cfg(test)]
mod tests {
    use rune::{Key, col};

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::types::hex;

    #[test]
    fn uncontrolled_toggle_persists_in_store_and_has_no_sticky_focus() {
        let mut h = RuneTestHarness::new(
            Vec::<bool>::new(),
            |_, ui| {
                col().padding(16.0).child(
                    Switch::new()
                        .key("sw-unctrl")
                        .default_checked(false)
                        .on_change(|log: &mut Vec<bool>, val| log.push(val))
                        .build(ui),
                )
            },
            (200.0, 100.0),
        );

        assert!(!h.step(0.016), "static switch must stay 0-FPS idle");
        h.assert_no_duplicate_keys();

        h.click_key("sw-unctrl");
        h.pump_until_idle(0.016, 40);
        assert_eq!(h.state().as_slice(), &[true]);
        h.assert_no_sticky_mouse_focus();

        h.click_key("sw-unctrl");
        h.pump_until_idle(0.016, 40);
        assert_eq!(h.state().as_slice(), &[true, false]);
        h.assert_no_sticky_mouse_focus();

        // Keyboard toggle via Enter while focused.
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        h.pump_until_idle(0.016, 40);
        assert_eq!(h.state().as_slice(), &[true, false, true]);
    }

    #[test]
    fn controlled_sizes_match_official_scss_dimensions() {
        let h = RuneTestHarness::new(
            true,
            |&on, ui| {
                col()
                    .padding(16.0)
                    .gap(8.0)
                    .child(
                        Switch::new()
                            .key("sw-lg")
                            .size(ComponentSize::Large)
                            .checked(on)
                            .build(ui),
                    )
                    .child(
                        Switch::new()
                            .key("sw-md")
                            .size(ComponentSize::Default)
                            .checked(on)
                            .build(ui),
                    )
                    .child(
                        Switch::new()
                            .key("sw-sm")
                            .size(ComponentSize::Small)
                            .checked(on)
                            .build(ui),
                    )
            },
            (240.0, 200.0),
        );

        let check = |key: &str, w: f32, ch: f32, rh: f32, btn: f32| {
            let root = h
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key))
                .expect(key);
            let core = h
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(&format!("{key}/core")))
                .expect("core");
            let action = h
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(&format!("{key}/action")))
                .expect("action");
            assert_eq!(root.rect[3], rh, "{key} root height");
            assert_eq!((core.rect[2], core.rect[3]), (w, ch), "{key} core size");
            assert_eq!((action.rect[2], action.rect[3]), (btn, btn), "{key} thumb size");
        };

        check("sw-lg", 50.0, 24.0, 40.0, 20.0);
        check("sw-md", 40.0, 20.0, 32.0, 16.0);
        check("sw-sm", 30.0, 16.0, 24.0, 12.0);
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn extended_value_types_and_before_change_guard() {
        struct State {
            value: SwitchValue,
            allow_change: bool,
            events: Vec<SwitchValue>,
        }
        let mut h = RuneTestHarness::new(
            State {
                value: SwitchValue::from("100"),
                allow_change: false,
                events: Vec::new(),
            },
            |st, ui| {
                col().padding(16.0).child(
                    Switch::new()
                        .key("sw-ext")
                        .model_value(st.value.clone())
                        .active_value("100")
                        .inactive_value("0")
                        .active_color(hex(0x13CE66))
                        .inactive_color(hex(0xFF4949))
                        .before_change_handler(|mut s, _, _| {
                            s.reborrow()
                                .cast::<State>()
                                .is_some_and(|st| st.allow_change)
                        })
                        .on_change_value(|st: &mut State, next| {
                            st.events.push(next.clone());
                            st.value = next;
                        })
                        .build(ui),
                )
            },
            (200.0, 100.0),
        );

        // Guard rejects toggle.
        h.click_key("sw-ext");
        assert_eq!(h.state().value, SwitchValue::from("100"));
        assert!(h.state().events.is_empty());

        // Allow toggle and verify extended value emitted.
        h.update_state(|st, _| st.allow_change = true);
        h.click_key("sw-ext");
        assert_eq!(h.state().value, SwitchValue::from("0"));
        assert_eq!(h.state().events, vec![SwitchValue::from("0")]);

        // Toggle back.
        h.click_key("sw-ext");
        assert_eq!(h.state().value, SwitchValue::from("100"));
    }

    #[test]
    fn disabled_and_loading_block_switching_and_mount_circular_arc() {
        let mut h = RuneTestHarness::new(
            0usize,
            |_, ui| {
                col()
                    .padding(16.0)
                    .gap(8.0)
                    .child(
                        Switch::new()
                            .key("sw-dis")
                            .disabled(true)
                            .on_change(|c: &mut usize, _| *c += 1)
                            .build(ui),
                    )
                    .child(
                        Switch::new()
                            .key("sw-load")
                            .loading(true)
                            .on_change(|c: &mut usize, _| *c += 1)
                            .build(ui),
                    )
            },
            (200.0, 140.0),
        );

        h.click_key("sw-dis");
        h.click_key("sw-load");
        assert_eq!(*h.state(), 0);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.key.as_deref() == Some("sw-load/loading-arc")),
            "loading switch must render CircularArc indicator"
        );
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn inline_prompt_and_explicit_width_render_and_respect_reduced_motion() {
        let mut h = RuneTestHarness::new(
            false,
            |&on, ui| {
                col()
                    .padding(16.0)
                    .gap(8.0)
                    .child(
                        Switch::new()
                            .key("sw-inline")
                            .checked(on)
                            .width(60.0)
                            .inline_prompt(true)
                            .active_text("超出省略")
                            .inactive_text("超出省略")
                            .on_change(|st: &mut bool, v| *st = v)
                            .build(ui),
                    )
                    .child(
                        Switch::new()
                            .key("sw-auto")
                            .checked(on)
                            .inline_prompt(true)
                            .active_text("完整展示多个内容")
                            .inactive_text("多个内容")
                            .build(ui),
                    )
            },
            (320.0, 160.0),
        );

        let fixed_core = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("sw-inline/core"))
            .expect("sw-inline core");
        assert_eq!(fixed_core.rect[2], 60.0);

        let auto_core = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("sw-auto/core"))
            .expect("sw-auto core");
        assert!(
            auto_core.rect[2] > 40.0,
            "unconstrained inline_prompt switch should expand past default 40px"
        );

        h.set_motion(false);
        h.click_key("sw-inline");
        assert!(*h.state());
        assert!(
            !h.step(0.016),
            "reduced-motion switch must snap immediately with 0-FPS idle"
        );
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn unmounted_uncontrolled_switch_cleans_widget_store_after_grace_epochs() {
        let mut h = RuneTestHarness::new(
            true,
            |&show, ui| {
                col().padding(8.0).children(
                    show.then(|| {
                        Switch::new()
                            .key("sw-gc")
                            .default_checked(true)
                            .build(ui)
                    }),
                )
            },
            (160.0, 80.0),
        );

        let baseline = 0usize;
        assert!(h.store().entry_count() > baseline);

        h.update_state(|show, _| *show = false);
        h.pump_grace_epochs(0.016);
        h.assert_store_gc_clean(baseline);
    }
}
