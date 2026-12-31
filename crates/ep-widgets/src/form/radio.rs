//! Element Plus `2.14.10` `Radio`, `RadioGroup`, and `RadioButton` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/radio/` and
//! `.ref/element-plus/packages/theme-chalk/src/{radio,radio-button}.scss`:
//! - `Radio`: circular indicator rendered exclusively via [`ConcentricRing`] (even-parity
//!   borderless disks — never circular `.border(...)`), optional rectangular `border(true)` card,
//!   `Large` (`40px`) / `Default` (`32px`) / `Small` (`24px`) sizing, disabled inheritance from
//!   `RadioGroup` and [`UiCtx::field_disabled`].
//! - `RadioButton`: flush joined segmented buttons inside [`RadioGroup`] with `1px` crisp shared
//!   dividers (`border_sides([1,1,1,0])`), customizable `fill` and `text_color`, and matched
//!   `Large`/`Default`/`Small` heights and padding.
//! - `RadioGroup`: manages controlled (`model_value`) or uncontrolled (`WidgetStore`) single
//!   selection, `options` shorthand (`RadioOption`), `RadioGroupType` (`Radio` | `Button`), and
//!   full keyboard navigation (`ArrowLeft`/`ArrowUp`, `ArrowRight`/`ArrowDown`, `Home`, `End`,
//!   `Space`, `Enter`) skipping disabled items, with `.keyboard_focus_only()` on all controls.
//! - Zero `thread_local!` caches, zero continuous animations (`0 FPS` idle).

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::ConcentricRing;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::ComponentSize;
use rune::{
    Anim, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, StateAccess, TextStyle, Tx,
    TxHandler, row, text,
};

/// Official Element Plus radio height (`$common-component-size`).
pub const RADIO_HEIGHT_LARGE: f32 = 40.0;
pub const RADIO_HEIGHT_DEFAULT: f32 = 32.0;
pub const RADIO_HEIGHT_SMALL: f32 = 24.0;

/// Unbordered radio inner dot diameter (`radio.scss`: `&::after { width: 4px; height: 4px; }`).
const RADIO_DOT_SIZE: f32 = 4.0;
/// Unbordered radio circle stroke thickness (`1px`).
const RADIO_RING_THICKNESS: f32 = 1.0;
/// Spacing between circle indicator and label (`radio.scss`: `padding-left: 8px`).
const RADIO_LABEL_GAP: f32 = 8.0;
/// Default horizontal spacing between radios in a group (`radio.scss`: `margin-right: 30px`).
const RADIO_GROUP_GAP: f32 = 30.0;

type RadioChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Display style for [`RadioGroup::options`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioGroupType {
    /// Standard circular [`Radio`] items (default).
    #[default]
    Radio,
    /// Segmented [`RadioButton`] items.
    Button,
}

/// Option descriptor for [`RadioGroup::options`], mirroring Element Plus `radioOption`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadioOption {
    pub label: String,
    pub value: String,
    pub disabled: bool,
    pub border: bool,
}

impl RadioOption {
    /// Creates an enabled option with display `label` and selection `value`.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            disabled: false,
            border: false,
        }
    }

    /// Marks the option as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders a rectangular border around the option when `group_type == RadioGroupType::Radio`.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RadioGroupState(String);

#[derive(Clone, Debug, PartialEq, Eq)]
struct StandaloneRadioState(bool);

struct GroupContext {
    selected: String,
    group_key: String,
    is_controlled: bool,
    size: Option<ComponentSize>,
    disabled: bool,
    fill: Option<Color>,
    text_color: Option<Color>,
    surface: Option<Color>,
    on_change: Option<RadioChangeFn>,
    nav_keys: Rc<Vec<String>>,
    nav_values: Rc<Vec<String>>,
    nav_enabled: Rc<Vec<usize>>,
    item_idx: usize,
    item_key: String,
    /// Corner radii override for joined `RadioButton`s (`[tl, tr, br, bl]`).
    button_corners: Option<[f32; 4]>,
    /// Border widths override for joined `RadioButton`s (`[top, right, bottom, left]`).
    button_border_sides: Option<[f32; 4]>,
}

/// Element Plus `2.14.10` `Radio` builder (`<el-radio>`).
pub struct Radio {
    key: Option<String>,
    value: String,
    label: Option<String>,
    model_value: Option<String>,
    checked: Option<bool>,
    default_checked: bool,
    border: bool,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    name: Option<String>,
    surface: Option<Color>,
    on_change: Option<RadioChangeFn>,
}

impl Radio {
    /// Creates a radio item with display `label` (also used as fallback `value` if unset).
    pub fn new(label: impl Into<String>) -> Self {
        let lbl = label.into();
        Self {
            key: None,
            value: lbl.clone(),
            label: Some(lbl),
            model_value: None,
            checked: None,
            default_checked: false,
            border: false,
            size: None,
            disabled: None,
            name: None,
            surface: None,
            on_change: None,
        }
    }

    /// Creates a radio item with explicit `value` and optional display label.
    pub fn with_value(value: impl Into<String>) -> Self {
        Self {
            key: None,
            value: value.into(),
            label: None,
            model_value: None,
            checked: None,
            default_checked: false,
            border: false,
            size: None,
            disabled: None,
            name: None,
            surface: None,
            on_change: None,
        }
    }

    /// Sets the stable element key (and uncontrolled `WidgetStore` slot key).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the radio selection `value` (compared against `model_value` or group selection).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the display label text (falls back to `value` when omitted).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets a controlled `model_value` matching Element Plus `v-model`.
    pub fn model_value(mut self, model_value: impl Into<String>) -> Self {
        self.model_value = Some(model_value.into());
        self
    }

    /// Optional variant of [`Self::model_value`].
    pub fn model_value_opt(mut self, model_value: Option<String>) -> Self {
        self.model_value = model_value;
        self
    }

    /// Directly controls whether this radio is selected.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Initial checked state when used standalone in uncontrolled mode.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Renders a rectangular Element Plus border around the radio item (`border` prop).
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets the radio size (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Explicitly enables or disables this radio item.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Sets the logical group `name` attribute.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Overrides the enclosing surface token used for [`ConcentricRing`] alpha compositing.
    pub fn surface(mut self, surface: Color) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Registers a typed callback invoked with the newly selected value when this radio is chosen.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when this radio is chosen.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Attaches a pre-wrapped type-erased change handler.
    pub fn on_change_handler(mut self, handler: RadioChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Builds the radio element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, None)
    }

    fn build_inner(self, cx: &UiCtx, group: Option<&GroupContext>) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| group.and_then(|g| g.size))
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let disabled =
            cx.field_disabled() || group.is_some_and(|g| g.disabled) || self.disabled.unwrap_or(false);
        let interactive = !disabled;

        let display_label = self
            .label
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.value.clone());

        let item_key = if let Some(g) = group {
            g.item_key.clone()
        } else if let Some(k) = self.key.clone() {
            k
        } else {
            format!(
                "radio:{}:{}",
                self.name.as_deref().unwrap_or(""),
                self.value
            )
        };

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let (checked, is_controlled_standalone) = if let Some(g) = group {
            (g.selected == self.value, true)
        } else if let Some(c) = self.checked {
            let _ = store.resolve_state(&scope, &item_key, Some(&StandaloneRadioState(c)), || {
                StandaloneRadioState(c)
            });
            (c, true)
        } else if let Some(ref mv) = self.model_value {
            let is_eq = mv == &self.value;
            let _ = store.resolve_state(
                &scope,
                &item_key,
                Some(&StandaloneRadioState(is_eq)),
                || StandaloneRadioState(is_eq),
            );
            (is_eq, true)
        } else {
            let st = store.resolve_state(&scope, &item_key, None, || {
                StandaloneRadioState(self.default_checked)
            });
            (st.0, false)
        };

        let height = radio_height(size);
        let circle_size = if self.border {
            bordered_radio_circle_size(size)
        } else {
            unbordered_radio_circle_size(size)
        };
        let label_font = radio_font(theme, size);
        let enclosing_surface = self
            .surface
            .or_else(|| group.and_then(|g| g.surface))
            .unwrap_or(theme.bg_color);

        let (outer_color, inner_fill, dot_color, label_color, group_outer) =
            resolve_radio_colors(theme, checked, disabled);

        let mut ring = ConcentricRing::new(
            circle_size,
            RADIO_RING_THICKNESS,
            outer_color,
            inner_fill,
        )
        .key(format!("{item_key}/ring"))
        .inner_over(inner_fill, enclosing_surface)
        .center_dot(RADIO_DOT_SIZE, dot_color);
        if let Some(hover_outer) = group_outer {
            ring = ring.group_outer_color(hover_outer);
        }
        let ring_el = ring.build().shrink_by(0.0);

        let label_el = text(display_label.clone())
            .font(label_font)
            .color(label_color);

        let mut container = row()
            .key(item_key.clone())
            .role("radio")
            .label(display_label)
            .w_fit()
            .h(height)
            .center_y()
            .gap(RADIO_LABEL_GAP)
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if self.border {
            let (pad_l, pad_r) = bordered_radio_padding(size);
            let card_border = if disabled {
                theme.border_color_lighter
            } else if checked {
                theme.primary.base
            } else {
                theme.border_color
            };
            container = container
                .pl(pad_l)
                .pr(pad_r)
                .radius(theme.border_radius_base)
                .border(1.0, card_border)
                .border_layout();
            if interactive && !checked {
                container = container.hover_border(theme.primary.light_5);
            }
        } else {
            container = container.radius(theme.border_radius_small);
        }

        if interactive {
            container = container
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, theme.primary.base);
            if theme.motion {
                let ease = Curve::tween(0.15, Easing::EASE_IN_OUT);
                container = container.hover_motion(ease, ease);
            } else {
                container = container.hover_motion(Anim::INSTANT, Anim::INSTANT);
            }
        } else {
            container = container.disabled(true).cursor(Cursor::NotAllowed);
        }

        container = container.child(ring_el).child(label_el);

        if interactive {
            let value_for_press = self.value.clone();
            let item_cb = self.on_change.clone();
            let motion = theme.motion;

            if let Some(g) = group {
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_group_key = g.group_key.clone();
                let p_ctrl = g.is_controlled;
                let p_selected = g.selected.clone();
                let p_group_cb = g.on_change.clone();
                let p_item_cb = item_cb.clone();
                let p_val = value_for_press.clone();

                container = container.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if p_selected != p_val {
                        if !p_ctrl {
                            p_store.set(&p_scope, &p_group_key, RadioGroupState(p_val.clone()));
                        }
                        if motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = p_group_cb {
                            cb(s.reborrow(), &p_val, tx);
                        }
                        if let Some(ref cb) = p_item_cb {
                            cb(s, &p_val, tx);
                        }
                    }
                }));

                container = container.on_key_handler(build_group_key_handler(
                    store,
                    scope,
                    g,
                    item_cb,
                    motion,
                ));
            } else {
                let p_store = store;
                let p_scope = scope;
                let p_key = item_key;
                container = container.on_press(TxHandler::from_erased(move |s, tx| {
                    if !checked {
                        if !is_controlled_standalone {
                            p_store.set(&p_scope, &p_key, StandaloneRadioState(true));
                        }
                        if motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = item_cb {
                            cb(s, &value_for_press, tx);
                        }
                    }
                }));
            }
        }

        container
    }
}

/// Element Plus `2.14.10` `RadioButton` builder (`<el-radio-button>`).
pub struct RadioButton {
    key: Option<String>,
    value: String,
    label: Option<String>,
    model_value: Option<String>,
    checked: Option<bool>,
    default_checked: bool,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    name: Option<String>,
    fill: Option<Color>,
    text_color: Option<Color>,
    on_change: Option<RadioChangeFn>,
}

impl RadioButton {
    /// Creates a radio button with display `label` (also used as fallback `value` if unset).
    pub fn new(label: impl Into<String>) -> Self {
        let lbl = label.into();
        Self {
            key: None,
            value: lbl.clone(),
            label: Some(lbl),
            model_value: None,
            checked: None,
            default_checked: false,
            size: None,
            disabled: None,
            name: None,
            fill: None,
            text_color: None,
            on_change: None,
        }
    }

    /// Creates a radio button with explicit `value` and optional display label.
    pub fn with_value(value: impl Into<String>) -> Self {
        Self {
            key: None,
            value: value.into(),
            label: None,
            model_value: None,
            checked: None,
            default_checked: false,
            size: None,
            disabled: None,
            name: None,
            fill: None,
            text_color: None,
            on_change: None,
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the radio button selection `value`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Sets the display label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets a controlled `model_value`.
    pub fn model_value(mut self, model_value: impl Into<String>) -> Self {
        self.model_value = Some(model_value.into());
        self
    }

    /// Optional variant of [`Self::model_value`].
    pub fn model_value_opt(mut self, model_value: Option<String>) -> Self {
        self.model_value = model_value;
        self
    }

    /// Directly controls whether this radio button is active.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Initial active state when used standalone in uncontrolled mode.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Sets the button size (`Large`, `Default`, `Small`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Explicitly enables or disables this button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Sets the logical group `name` attribute.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Overrides the active background and border color.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Overrides the active label text color.
    pub fn text_color(mut self, text_color: Color) -> Self {
        self.text_color = Some(text_color);
        self
    }

    /// Registers a typed callback invoked when this radio button is chosen.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when this radio button is chosen.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Attaches a pre-wrapped type-erased change handler.
    pub fn on_change_handler(mut self, handler: RadioChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Builds the radio button element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, None)
    }

    fn build_inner(self, cx: &UiCtx, group: Option<&GroupContext>) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| group.and_then(|g| g.size))
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let disabled =
            cx.field_disabled() || group.is_some_and(|g| g.disabled) || self.disabled.unwrap_or(false);
        let interactive = !disabled;

        let display_label = self
            .label
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| self.value.clone());

        let item_key = if let Some(g) = group {
            g.item_key.clone()
        } else if let Some(k) = self.key.clone() {
            k
        } else {
            format!(
                "radio-button:{}:{}",
                self.name.as_deref().unwrap_or(""),
                self.value
            )
        };

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let (active, is_controlled_standalone) = if let Some(g) = group {
            (g.selected == self.value, true)
        } else if let Some(c) = self.checked {
            let _ = store.resolve_state(&scope, &item_key, Some(&StandaloneRadioState(c)), || {
                StandaloneRadioState(c)
            });
            (c, true)
        } else if let Some(ref mv) = self.model_value {
            let is_eq = mv == &self.value;
            let _ = store.resolve_state(
                &scope,
                &item_key,
                Some(&StandaloneRadioState(is_eq)),
                || StandaloneRadioState(is_eq),
            );
            (is_eq, true)
        } else {
            let st = store.resolve_state(&scope, &item_key, None, || {
                StandaloneRadioState(self.default_checked)
            });
            (st.0, false)
        };

        let height = radio_height(size);
        let pad_x = radio_button_pad_x(size);
        let font = radio_button_font(theme, size);
        let active_fill = self
            .fill
            .or_else(|| group.and_then(|g| g.fill))
            .unwrap_or(theme.primary.base);
        let active_text = self
            .text_color
            .or_else(|| group.and_then(|g| g.text_color))
            .unwrap_or(theme.color_white);

        let (bg, fg, border_c, hover_fg) = if disabled {
            let dis_bg = if active {
                theme.border_color_extra_light
            } else {
                theme.components.button_disabled_bg_color
            };
            (
                dis_bg,
                theme.disabled_text_color,
                theme.components.button_disabled_border_color,
                None,
            )
        } else if active {
            (active_fill, active_text, active_fill, None)
        } else {
            (
                theme.components.button_bg_color,
                theme.components.button_text_color,
                theme.components.button_border_color,
                Some(theme.primary.base),
            )
        };

        let corners = group
            .and_then(|g| g.button_corners)
            .unwrap_or([theme.border_radius_base; 4]);
        let border_sides = group
            .and_then(|g| g.button_border_sides)
            .unwrap_or([1.0; 4]);

        let mut lbl = text(display_label.clone()).font(font).color(fg);
        if let Some(hfg) = hover_fg {
            lbl = lbl.group_color(hfg);
        }

        let mut container = row()
            .key(item_key.clone())
            .role("radio")
            .label(display_label)
            .w_fit()
            .h(height)
            .px(pad_x)
            .center()
            .fill(bg)
            .corners(corners)
            .border_sides(border_sides, border_c)
            .border_layout()
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if interactive {
            container = container
                .hover_group_pointer()
                .cursor(Cursor::Pointer)
                .focus_ring(2.0, 1.0, active_fill);
            if theme.motion {
                let ease = Curve::tween(0.15, Easing::EASE_IN_OUT);
                container = container.hover_motion(ease, ease);
            } else {
                container = container.hover_motion(Anim::INSTANT, Anim::INSTANT);
            }
        } else {
            container = container.disabled(true).cursor(Cursor::NotAllowed);
        }

        container = container.child(lbl);

        if interactive {
            let value_for_press = self.value.clone();
            let item_cb = self.on_change.clone();
            let motion = theme.motion;

            if let Some(g) = group {
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_group_key = g.group_key.clone();
                let p_ctrl = g.is_controlled;
                let p_selected = g.selected.clone();
                let p_group_cb = g.on_change.clone();
                let p_item_cb = item_cb.clone();
                let p_val = value_for_press.clone();

                container = container.on_press(TxHandler::from_erased(move |mut s, tx| {
                    if p_selected != p_val {
                        if !p_ctrl {
                            p_store.set(&p_scope, &p_group_key, RadioGroupState(p_val.clone()));
                        }
                        if motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = p_group_cb {
                            cb(s.reborrow(), &p_val, tx);
                        }
                        if let Some(ref cb) = p_item_cb {
                            cb(s, &p_val, tx);
                        }
                    }
                }));

                container = container.on_key_handler(build_group_key_handler(
                    store,
                    scope,
                    g,
                    item_cb,
                    motion,
                ));
            } else {
                let p_store = store;
                let p_scope = scope;
                let p_key = item_key;
                container = container.on_press(TxHandler::from_erased(move |s, tx| {
                    if !active {
                        if !is_controlled_standalone {
                            p_store.set(&p_scope, &p_key, StandaloneRadioState(true));
                        }
                        if motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = item_cb {
                            cb(s, &value_for_press, tx);
                        }
                    }
                }));
            }
        }

        container
    }
}

enum GroupItem {
    Radio(Radio),
    Button(RadioButton),
}

impl GroupItem {
    fn explicit_key(&self) -> Option<&str> {
        match self {
            Self::Radio(r) => r.key.as_deref(),
            Self::Button(b) => b.key.as_deref(),
        }
    }

    fn value(&self) -> &str {
        match self {
            Self::Radio(r) => &r.value,
            Self::Button(b) => &b.value,
        }
    }

    fn is_disabled(&self, group_disabled: bool, inherited_disabled: bool) -> bool {
        let item_dis = match self {
            Self::Radio(r) => r.disabled.unwrap_or(false),
            Self::Button(b) => b.disabled.unwrap_or(false),
        };
        inherited_disabled || group_disabled || item_dis
    }
}

/// Element Plus `2.14.10` `RadioGroup` builder (`<el-radio-group>`).
pub struct RadioGroup {
    key: Option<String>,
    model_value: Option<String>,
    default_value: Option<String>,
    size: Option<ComponentSize>,
    disabled: bool,
    fill: Option<Color>,
    text_color: Option<Color>,
    name: Option<String>,
    aria_label: Option<String>,
    group_type: RadioGroupType,
    options: Vec<RadioOption>,
    items: Vec<GroupItem>,
    surface: Option<Color>,
    gap: Option<f32>,
    wrap: Option<bool>,
    on_change: Option<RadioChangeFn>,
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl RadioGroup {
    /// Creates an empty [`RadioGroup`].
    pub fn new() -> Self {
        Self {
            key: None,
            model_value: None,
            default_value: None,
            size: None,
            disabled: false,
            fill: None,
            text_color: None,
            name: None,
            aria_label: None,
            group_type: RadioGroupType::Radio,
            options: Vec::new(),
            items: Vec::new(),
            surface: None,
            gap: None,
            wrap: None,
            on_change: None,
        }
    }

    /// Sets the stable element key (and uncontrolled `WidgetStore` slot key).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets a controlled selected value (`v-model`).
    pub fn model_value(mut self, value: impl Into<String>) -> Self {
        self.model_value = Some(value.into());
        self
    }

    /// Optional variant of [`Self::model_value`].
    pub fn model_value_opt(mut self, value: Option<String>) -> Self {
        self.model_value = value;
        self
    }

    /// Sets the initial selected value in uncontrolled mode.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets the inherited size for all nested radios or radio buttons.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables all nested radios or radio buttons.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the active background and border color for nested [`RadioButton`]s.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Sets the active text color for nested [`RadioButton`]s.
    pub fn text_color(mut self, text_color: Color) -> Self {
        self.text_color = Some(text_color);
        self
    }

    /// Sets the logical group `name`.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the accessible `aria-label` for the `radiogroup`.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Chooses whether [`Self::options`] renders as `Radio` or `RadioButton`.
    pub fn group_type(mut self, group_type: RadioGroupType) -> Self {
        self.group_type = group_type;
        self
    }

    /// Appends a declarative [`RadioOption`].
    pub fn option(mut self, option: RadioOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple declarative [`RadioOption`]s.
    pub fn options(mut self, options: impl IntoIterator<Item = RadioOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Appends a [`Radio`] child builder.
    pub fn radio(mut self, radio: Radio) -> Self {
        self.items.push(GroupItem::Radio(radio));
        self
    }

    /// Appends multiple [`Radio`] child builders.
    pub fn radios(mut self, radios: impl IntoIterator<Item = Radio>) -> Self {
        self.items.extend(radios.into_iter().map(GroupItem::Radio));
        self
    }

    /// Appends a [`RadioButton`] child builder.
    pub fn button(mut self, button: RadioButton) -> Self {
        self.items.push(GroupItem::Button(button));
        self
    }

    /// Appends multiple [`RadioButton`] child builders.
    pub fn buttons(mut self, buttons: impl IntoIterator<Item = RadioButton>) -> Self {
        self.items
            .extend(buttons.into_iter().map(GroupItem::Button));
        self
    }

    /// Overrides the enclosing surface color propagated to child [`ConcentricRing`]s.
    pub fn surface(mut self, surface: Color) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Overrides spacing between items (defaults to `30px` for radios, `0px` for buttons).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Controls wrapping of horizontal rows (defaults to `true` for radios, `false` for buttons).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = Some(wrap);
        self
    }

    /// Registers a typed callback invoked when the selected value changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when the selected value changes.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Attaches a pre-wrapped type-erased change handler.
    pub fn on_change_handler(mut self, handler: RadioChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Builds the radio group using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let inherited_disabled = cx.field_disabled();
        let group_key = self.key.clone().unwrap_or_else(|| {
            format!(
                "radiogroup:{}",
                self.name
                    .as_deref()
                    .or(self.aria_label.as_deref())
                    .unwrap_or("default")
            )
        });
        let a11y_label = self
            .aria_label
            .clone()
            .or_else(|| self.name.clone())
            .unwrap_or_else(|| String::from("radio-group"));

        let is_controlled = self.model_value.is_some();
        let controlled_state = self.model_value.clone().map(RadioGroupState);
        let default_state = self.default_value.clone().unwrap_or_default();
        let selected = cx
            .store()
            .resolve_state(cx.scope(), &group_key, controlled_state.as_ref(), || {
                RadioGroupState(default_state)
            })
            .0;

        let mut all_items = self.items;
        for opt in self.options {
            let item = match self.group_type {
                RadioGroupType::Radio => GroupItem::Radio(
                    Radio::new(opt.label)
                        .value(opt.value)
                        .disabled(opt.disabled)
                        .border(opt.border),
                ),
                RadioGroupType::Button => GroupItem::Button(
                    RadioButton::new(opt.label)
                        .value(opt.value)
                        .disabled(opt.disabled),
                ),
            };
            all_items.push(item);
        }

        let total = all_items.len();
        let has_buttons =
            self.group_type == RadioGroupType::Button
                || all_items.iter().any(|i| matches!(i, GroupItem::Button(_)));

        let nav_keys: Vec<String> = all_items
            .iter()
            .enumerate()
            .map(|(idx, item)| {
                item.explicit_key()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("{group_key}/item/{idx}"))
            })
            .collect();
        let nav_values: Vec<String> = all_items
            .iter()
            .map(|item| item.value().to_owned())
            .collect();
        let nav_enabled: Vec<usize> = all_items
            .iter()
            .enumerate()
            .filter_map(|(idx, item)| {
                (!item.is_disabled(self.disabled, inherited_disabled)).then_some(idx)
            })
            .collect();

        let nav_keys_rc = Rc::new(nav_keys);
        let nav_values_rc = Rc::new(nav_values);
        let nav_enabled_rc = Rc::new(nav_enabled);
        let base_r = theme.border_radius_base;

        let mut built = Vec::with_capacity(total);
        for (idx, item) in all_items.into_iter().enumerate() {
            let is_first = idx == 0;
            let is_last = idx + 1 == total;
            let button_corners = if total <= 1 {
                Some([base_r; 4])
            } else if is_first {
                Some([base_r, 0.0, 0.0, base_r])
            } else if is_last {
                Some([0.0, base_r, base_r, 0.0])
            } else {
                Some([0.0; 4])
            };
            let button_border_sides = if is_first {
                Some([1.0, 1.0, 1.0, 1.0])
            } else {
                Some([1.0, 1.0, 1.0, 0.0])
            };

            let gctx = GroupContext {
                selected: selected.clone(),
                group_key: group_key.clone(),
                is_controlled,
                size: self.size,
                disabled: self.disabled,
                fill: self.fill,
                text_color: self.text_color,
                surface: self.surface,
                on_change: self.on_change.clone(),
                nav_keys: Rc::clone(&nav_keys_rc),
                nav_values: Rc::clone(&nav_values_rc),
                nav_enabled: Rc::clone(&nav_enabled_rc),
                item_idx: idx,
                item_key: nav_keys_rc[idx].clone(),
                button_corners,
                button_border_sides,
            };

            let el = match item {
                GroupItem::Radio(r) => r.build_inner(cx, Some(&gctx)),
                GroupItem::Button(b) => b.build_inner(cx, Some(&gctx)),
            };
            built.push(el);
        }

        let gap = self
            .gap
            .unwrap_or(if has_buttons { 0.0 } else { RADIO_GROUP_GAP });
        let should_wrap = self.wrap.unwrap_or(!has_buttons);

        let mut container = row()
            .key(group_key)
            .role("radiogroup")
            .label(a11y_label)
            .w_fit()
            .center_y()
            .gap(gap);
        if should_wrap {
            container = container.flex_wrap();
        }
        container.children(built)
    }
}

fn radio_height(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => RADIO_HEIGHT_LARGE,
        ComponentSize::Default => RADIO_HEIGHT_DEFAULT,
        ComponentSize::Small => RADIO_HEIGHT_SMALL,
    }
}

fn unbordered_radio_circle_size(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large | ComponentSize::Default => 14.0,
        ComponentSize::Small => 12.0,
    }
}

fn bordered_radio_circle_size(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 14.0,
        ComponentSize::Default | ComponentSize::Small => 12.0,
    }
}

fn bordered_radio_padding(size: ComponentSize) -> (f32, f32) {
    // Element Plus `radio.scss`: `$checkbox-bordered-padding-{left,right} - $border-width (1px)`.
    match size {
        ComponentSize::Large => (11.0, 19.0),
        ComponentSize::Default => (9.0, 15.0),
        ComponentSize::Small => (7.0, 11.0),
    }
}

fn radio_button_pad_x(size: ComponentSize) -> f32 {
    // Element Plus `radio-button.scss`: `$button-padding-horizontal - $button-border-width (1px)`.
    match size {
        ComponentSize::Large => 19.0,
        ComponentSize::Default => 15.0,
        ComponentSize::Small => 11.0,
    }
}

fn radio_font(theme: &ElTheme, size: ComponentSize) -> TextStyle {
    match size {
        ComponentSize::Large | ComponentSize::Default => theme.font_base(),
        ComponentSize::Small => theme.font_extra_small(),
    }
}

fn radio_button_font(theme: &ElTheme, size: ComponentSize) -> TextStyle {
    match size {
        ComponentSize::Large | ComponentSize::Default => theme.font_base(),
        ComponentSize::Small => theme.font_extra_small(),
    }
}

fn resolve_radio_colors(
    theme: &ElTheme,
    checked: bool,
    disabled: bool,
) -> (Color, Color, Color, Color, Option<Color>) {
    if disabled {
        if checked {
            (
                theme.disabled_border_color,
                theme.disabled_bg_color,
                theme.text_color_placeholder,
                theme.text_color_placeholder,
                None,
            )
        } else {
            (
                theme.disabled_border_color,
                theme.disabled_bg_color,
                Color::TRANSPARENT,
                theme.text_color_placeholder,
                None,
            )
        }
    } else if checked {
        (
            theme.primary.base,
            theme.primary.base,
            theme.color_white,
            theme.primary.base,
            None,
        )
    } else {
        (
            theme.border_color,
            theme.fill_color_blank,
            Color::TRANSPARENT,
            theme.text_color_regular,
            Some(theme.primary.base),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RadioKeyTarget {
    Move(usize),
    Activate,
    Ignore,
}

fn resolve_radio_key_target(key: &Key, current_idx: usize, enabled: &[usize]) -> RadioKeyTarget {
    if enabled.is_empty() {
        return RadioKeyTarget::Ignore;
    }
    let pos = enabled.iter().position(|&i| i == current_idx);
    match key {
        Key::Left | Key::Up => {
            let next_pos = match pos {
                Some(0) | None => enabled.len() - 1,
                Some(p) => p - 1,
            };
            RadioKeyTarget::Move(enabled[next_pos])
        }
        Key::Right | Key::Down => {
            let next_pos = match pos {
                Some(p) if p + 1 < enabled.len() => p + 1,
                _ => 0,
            };
            RadioKeyTarget::Move(enabled[next_pos])
        }
        Key::Home => RadioKeyTarget::Move(enabled[0]),
        Key::End => RadioKeyTarget::Move(enabled[enabled.len() - 1]),
        Key::Enter => RadioKeyTarget::Activate,
        Key::Text(t) if t == " " => RadioKeyTarget::Activate,
        _ => RadioKeyTarget::Ignore,
    }
}

fn build_group_key_handler(
    store: ep_primitives::store::WidgetStore,
    scope: String,
    g: &GroupContext,
    item_cb: Option<RadioChangeFn>,
    motion: bool,
) -> KeyHandler {
    let k_group_key = g.group_key.clone();
    let k_ctrl = g.is_controlled;
    let k_selected = g.selected.clone();
    let k_group_cb = g.on_change.clone();
    let k_keys = Rc::clone(&g.nav_keys);
    let k_values = Rc::clone(&g.nav_values);
    let k_enabled = Rc::clone(&g.nav_enabled);
    let k_idx = g.item_idx;

    KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        let target_idx = match resolve_radio_key_target(&ev.key, k_idx, &k_enabled) {
            RadioKeyTarget::Move(next) => next,
            RadioKeyTarget::Activate => k_idx,
            RadioKeyTarget::Ignore => return false,
        };
        let target_key = &k_keys[target_idx];
        let target_val = &k_values[target_idx];
        tx.focus(target_key, false);
        if k_selected != *target_val {
            if !k_ctrl {
                store.set(&scope, &k_group_key, RadioGroupState(target_val.clone()));
            }
            if motion {
                tx.animated();
            }
            if let Some(ref cb) = k_group_cb {
                cb(s.reborrow(), target_val, tx);
            }
            if let Some(ref cb) = item_cb {
                cb(s, target_val, tx);
            }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::types::hex;
    use rune::col;

    #[derive(Clone, Default)]
    struct TestState {
        selected: String,
        changes: Vec<String>,
    }

    #[test]
    fn radio_group_uncontrolled_click_updates_and_never_uses_circular_border() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_, cx| {
                RadioGroup::new()
                    .key("rg-basic")
                    .default_value("1")
                    .radio(Radio::new("Option 1").key("r-1").value("1"))
                    .radio(Radio::new("Option 2").key("r-2").value("2"))
                    .radio(Radio::new("Option 3").key("r-3").value("3").disabled(true))
                    .on_change(|st: &mut TestState, val| st.changes.push(val.to_owned()))
                    .build(cx)
            },
            (480.0, 200.0),
        );

        // Verify all circular ConcentricRing layers are strictly borderless.
        for key in [
            "r-1/ring",
            "r-1/ring/inner",
            "r-1/ring/dot",
            "r-2/ring",
            "r-2/ring/inner",
            "r-2/ring/dot",
            "r-3/ring",
            "r-3/ring/inner",
            "r-3/ring/dot",
        ] {
            let elem = h
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing ring element {key}"));
            assert!(
                elem.border_color.is_none(),
                "radio circle element {key} must use ConcentricRing without .border()"
            );
        }

        // Clicking an already selected radio does not fire on_change.
        h.click_key("r-1");
        assert!(h.state().changes.is_empty());

        // Clicking Option 2 selects it and fires on_change once.
        h.click_key("r-2");
        assert_eq!(h.state().changes, vec!["2"]);

        // Clicking disabled Option 3 is ignored.
        h.click_key("r-3");
        assert_eq!(h.state().changes, vec!["2"]);

        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn radio_group_controlled_and_options_respect_disabled_and_keyboard() {
        let mut h = RuneTestHarness::new(
            TestState {
                selected: String::from("3"),
                changes: Vec::new(),
            },
            |st, cx| {
                RadioGroup::new()
                    .key("rg-opts")
                    .model_value(st.selected.clone())
                    .options([
                        RadioOption::new("Option A", "3"),
                        RadioOption::new("Option B", "6"),
                        RadioOption::new("Option C", "9").disabled(true),
                    ])
                    .on_change(|s: &mut TestState, val| {
                        s.selected = val.to_owned();
                        s.changes.push(val.to_owned());
                    })
                    .build(cx)
            },
            (480.0, 200.0),
        );

        // Clicking disabled Option C does nothing.
        h.click_key("rg-opts/item/2");
        assert_eq!(h.state().selected, "3");
        assert!(h.state().changes.is_empty());

        // Tab focuses first enabled radio (index 0, "3"); ArrowRight moves to index 1 ("6").
        h.press_key(Key::Tab);
        h.press_key(Key::Right);
        assert_eq!(h.state().selected, "6");

        // ArrowRight from index 1 skips disabled index 2 and wraps to index 0 ("3").
        h.press_key(Key::Right);
        assert_eq!(h.state().selected, "3");

        // ArrowLeft from index 0 wraps to last enabled index 1 ("6").
        h.press_key(Key::Left);
        assert_eq!(h.state().selected, "6");

        // Home/End jump to first/last enabled items.
        h.press_key(Key::Home);
        assert_eq!(h.state().selected, "3");
        h.press_key(Key::End);
        assert_eq!(h.state().selected, "6");

        // Clicking Option A switches selection back to "3".
        h.click_key("rg-opts/item/0");
        assert_eq!(h.state().selected, "3");

        h.assert_no_duplicate_keys();
    }

    #[test]
    fn radio_button_group_applies_sizes_custom_fill_and_joined_borders() {
        let mut h = RuneTestHarness::new(
            TestState {
                selected: String::from("NY"),
                changes: Vec::new(),
            },
            |st, cx| {
                RadioGroup::new()
                    .key("rg-btn")
                    .size(ComponentSize::Large)
                    .fill(hex(0x6C6CFF))
                    .text_color(hex(0xFFFFFF))
                    .model_value(st.selected.clone())
                    .button(RadioButton::new("New York").key("rb-ny").value("NY"))
                    .button(RadioButton::new("Washington").key("rb-dc").value("DC").disabled(true))
                    .button(RadioButton::new("Chicago").key("rb-chi").value("CHI"))
                    .on_change(|s: &mut TestState, val| s.selected = val.to_owned())
                    .build(cx)
            },
            (600.0, 200.0),
        );

        let ny = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("rb-ny"))
            .expect("rb-ny");
        assert_eq!(ny.rect[3], RADIO_HEIGHT_LARGE);

        // Clicking disabled button does nothing.
        h.click_key("rb-dc");
        assert_eq!(h.state().selected, "NY");

        // Clicking enabled Chicago switches selection.
        h.click_key("rb-chi");
        assert_eq!(h.state().selected, "CHI");

        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn radio_bordered_and_standalone_uncontrolled_work_across_sizes() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_, cx| {
                col()
                    .gap(8.0)
                    .child(
                        Radio::new("Standalone")
                            .key("r-alone")
                            .value("solo")
                            .border(true)
                            .size(ComponentSize::Small)
                            .on_change(|s: &mut TestState, v| s.changes.push(v.to_owned()))
                            .build(cx),
                    )
                    .child(
                        Radio::new("Bordered Default")
                            .key("r-border-def")
                            .value("def")
                            .border(true)
                            .size(ComponentSize::Default)
                            .build(cx),
                    )
                    .child(
                        Radio::new("Bordered Large")
                            .key("r-border-lg")
                            .value("lg")
                            .border(true)
                            .size(ComponentSize::Large)
                            .build(cx),
                    )
            },
            (480.0, 240.0),
        );

        let sm = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r-alone"))
            .expect("r-alone");
        let df = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r-border-def"))
            .expect("r-border-def");
        let lg = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r-border-lg"))
            .expect("r-border-lg");

        assert_eq!(sm.rect[3], RADIO_HEIGHT_SMALL);
        assert_eq!(df.rect[3], RADIO_HEIGHT_DEFAULT);
        assert_eq!(lg.rect[3], RADIO_HEIGHT_LARGE);

        // Standalone rectangular bordered radio has a border, while its inner circular ring does not.
        assert!(sm.border_color.is_some());
        let sm_ring = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("r-alone/ring"))
            .expect("r-alone/ring");
        assert!(sm_ring.border_color.is_none());

        h.click_key("r-alone");
        assert_eq!(h.state().changes, vec!["solo"]);
        // Clicking again keeps it selected without re-emitting on_change.
        h.click_key("r-alone");
        assert_eq!(h.state().changes, vec!["solo"]);

        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn radio_store_gc_cleans_unmounted_entries() {
        let mut h = RuneTestHarness::new(
            true,
            |show, cx| {
                if *show {
                    RadioGroup::new()
                        .key("rg-gc")
                        .default_value("a")
                        .radio(Radio::new("A").key("rg-gc-a").value("a"))
                        .radio(Radio::new("B").key("rg-gc-b").value("b"))
                        .build(cx)
                } else {
                    row().key("empty")
                }
            },
            (320.0, 120.0),
        );

        assert_eq!(h.store().active_entry_count(), 1);
        *h.state_mut() = false;
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(0);
    }
}
