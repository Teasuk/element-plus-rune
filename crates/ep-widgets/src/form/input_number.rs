//! Element Plus `2.14.10` `InputNumber` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/input-number/src/{input-number.ts,input-number.vue}`
//! and `.ref/element-plus/packages/theme-chalk/src/input-number.scss`.

use std::rc::Rc;

use rune::{
    Align, Anim, BoolHandler, Color, Cursor, Curve, Easing, EditLens, El, Key, KeyEvent,
    KeyHandler, StateAccess, TextEdit, Tx, TxHandler, col, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_DOWN, ARROW_UP, MINUS, PLUS};
use ep_primitives::icons::ElIcon;
use ep_primitives::ime::{read_slot_state, write_slot_text};
use ep_primitives::primitives::{FieldChrome, IconSource, PartModifiers, Slot};
use ep_primitives::store::WidgetStore;
use ep_tokens::locale::is_zh_cn_tag;
use ep_tokens::types::{ComponentSize, Variant};

const MIN_SAFE_INTEGER: f64 = -9_007_199_254_740_991.0;
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// Position of stepper control buttons matching Element Plus `controlsPosition`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputNumberControlsPosition {
    /// Split left (`-`) and right (`+`) buttons (Element Plus default `""`).
    #[default]
    Default,
    /// Stacked increase (`^`) / decrease (`v`) buttons on the right edge (`"right"`).
    Right,
}

/// Horizontal text alignment inside [`InputNumber`] matching Element Plus `align`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputNumberAlign {
    Left,
    #[default]
    Center,
    Right,
}

/// Value emitted when the input box is cleared matching Element Plus `valueOnClear`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum InputNumberValueOnClear {
    #[default]
    Null,
    Min,
    Max,
    Value(f64),
}

/// Semantic sub-parts exposed to [`PartModifiers`] on [`InputNumber`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputNumberPart {
    Root,
    Decrease,
    Increase,
    Input,
    Prefix,
    Suffix,
}

/// Type-erased change callback receiving `(state, current_value, previous_value, tx)`.
pub type InputNumberChangeHandler =
    Rc<dyn Fn(StateAccess<'_>, Option<f64>, Option<f64>, &mut Tx)>;

/// Type-erased live input callback receiving `(state, parsed_value, tx)`.
pub type InputNumberInputHandler = Rc<dyn Fn(StateAccess<'_>, Option<f64>, &mut Tx)>;

/// Display formatter converting a numeric string into the rendered string.
pub type InputNumberFormatterFn = Rc<dyn Fn(&str) -> String>;

/// Input parser converting a formatted string back into a raw numeric string.
pub type InputNumberParserFn = Rc<dyn Fn(&str) -> String>;

#[derive(Clone, Debug, Default, PartialEq)]
struct InputNumberStoreState {
    value: Option<f64>,
    initialized: bool,
    user_input: Option<String>,
    editing: bool,
    last_synced_display: String,
}

#[derive(Clone)]
struct MathConfig {
    min: f64,
    max: f64,
    step: f64,
    step_strictly: bool,
    precision: Option<u32>,
    value_on_clear: InputNumberValueOnClear,
    disabled_scientific: bool,
    formatter: Option<InputNumberFormatterFn>,
    parser: Option<InputNumberParserFn>,
}

enum ParsedInput {
    Empty,
    Number(f64),
    Invalid,
}

/// Element Plus `2.14.10` numeric input with stepper controls, precision rounding,
/// strict step snapping, formatter/parser hooks, prefix/suffix slots, and keyboard stepping.
pub struct InputNumber {
    key: String,
    value: Option<Option<f64>>,
    default_value: Option<f64>,
    min: f64,
    max: f64,
    step: f64,
    step_strictly: bool,
    precision: Option<u32>,
    controls: bool,
    controls_position: InputNumberControlsPosition,
    value_on_clear: InputNumberValueOnClear,
    size: Option<ComponentSize>,
    disabled: bool,
    readonly: bool,
    align: InputNumberAlign,
    placeholder: Option<String>,
    aria_label: Option<String>,
    disabled_scientific: bool,
    width: Option<f32>,
    prefix: Option<Slot>,
    suffix: Option<Slot>,
    decrease_icon: Option<IconSource>,
    increase_icon: Option<IconSource>,
    formatter: Option<InputNumberFormatterFn>,
    parser: Option<InputNumberParserFn>,
    on_change: Vec<InputNumberChangeHandler>,
    on_input: Vec<InputNumberInputHandler>,
    on_focus: Vec<TxHandler>,
    on_blur: Vec<TxHandler>,
    parts: PartModifiers<InputNumberPart>,
}

impl Default for InputNumber {
    fn default() -> Self {
        Self::new()
    }
}

impl InputNumber {
    /// Creates a new [`InputNumber`] with Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: String::from("ep-input-number"),
            value: None,
            default_value: None,
            min: MIN_SAFE_INTEGER,
            max: MAX_SAFE_INTEGER,
            step: 1.0,
            step_strictly: false,
            precision: None,
            controls: true,
            controls_position: InputNumberControlsPosition::Default,
            value_on_clear: InputNumberValueOnClear::Null,
            size: None,
            disabled: false,
            readonly: false,
            align: InputNumberAlign::Center,
            placeholder: None,
            aria_label: None,
            disabled_scientific: false,
            width: None,
            prefix: None,
            suffix: None,
            decrease_icon: None,
            increase_icon: None,
            formatter: None,
            parser: None,
            on_change: Vec::new(),
            on_input: Vec::new(),
            on_focus: Vec::new(),
            on_blur: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key used for focus, hit-testing, and [`WidgetStore`] isolation.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets a controlled numeric value.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(Some(value));
        self
    }

    /// Sets a controlled optional numeric value (`None` renders empty).
    pub fn value_opt(mut self, value: Option<f64>) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets the initial value for uncontrolled [`WidgetStore`] mode.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = Some(value);
        self
    }

    /// Sets an optional initial value for uncontrolled [`WidgetStore`] mode.
    pub fn default_value_opt(mut self, value: Option<f64>) -> Self {
        self.default_value = value;
        self
    }

    /// Sets the minimum allowed value (default `MIN_SAFE_INTEGER`).
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// Sets the maximum allowed value (default `MAX_SAFE_INTEGER`).
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// Sets the increment/decrement step (default `1.0`).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Restricts values to exact multiples of `step` (default `false`).
    pub fn step_strictly(mut self, strict: bool) -> Self {
        self.step_strictly = strict;
        self
    }

    /// Sets fixed decimal precision for rounding and display formatting.
    pub fn precision(mut self, precision: u32) -> Self {
        self.precision = Some(precision);
        self
    }

    /// Enables or hides the increment/decrement stepper buttons (default `true`).
    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    /// Sets control button layout (`Default` split vs `Right` stacked).
    pub fn controls_position(mut self, pos: InputNumberControlsPosition) -> Self {
        self.controls_position = pos;
        self
    }

    /// Configures what value is committed when the input is cleared (default `Null`).
    pub fn value_on_clear(mut self, mode: InputNumberValueOnClear) -> Self {
        self.value_on_clear = mode;
        self
    }

    /// Overrides component size (`Large 40px`, `Default 32px`, `Small 24px`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables user interaction (also inherits `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks the input as read-only (blocks typing and stepping while remaining focusable).
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Sets inner text horizontal alignment (default `Center`).
    pub fn align(mut self, align: InputNumberAlign) -> Self {
        self.align = align;
        self
    }

    /// Sets placeholder text displayed when the value is `None`.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets the accessible label on the spinbutton input.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Blocks entering scientific notation characters (`'e'`, `'E'`).
    pub fn disabled_scientific(mut self, disabled: bool) -> Self {
        self.disabled_scientific = disabled;
        self
    }

    /// Overrides outer width in logical points (defaults: `Large 180`, `Default 150`, `Small 120`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(48.0));
        self
    }

    /// Sets leading prefix slot content inside the input area.
    pub fn prefix(mut self, slot: impl Into<Slot>) -> Self {
        self.prefix = Some(slot.into());
        self
    }

    /// Sets trailing suffix slot content inside the input area.
    pub fn suffix(mut self, slot: impl Into<Slot>) -> Self {
        self.suffix = Some(slot.into());
        self
    }

    /// Overrides the decrease stepper button icon.
    pub fn decrease_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.decrease_icon = Some(icon.into());
        self
    }

    /// Overrides the increase stepper button icon.
    pub fn increase_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.increase_icon = Some(icon.into());
        self
    }

    /// Formats the displayed numeric string (paired with [`Self::parser`]).
    pub fn formatter(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.formatter = Some(Rc::new(f));
        self
    }

    /// Attaches a pre-wrapped `Rc` display formatter.
    pub fn formatter_rc(mut self, f: InputNumberFormatterFn) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Parses a formatted input string back into a raw numeric string before conversion.
    pub fn parser(mut self, f: impl Fn(&str) -> String + 'static) -> Self {
        self.parser = Some(Rc::new(f));
        self
    }

    /// Attaches a pre-wrapped `Rc` input parser.
    pub fn parser_rc(mut self, f: InputNumberParserFn) -> Self {
        self.parser = Some(f);
        self
    }

    /// Subscribes to committed value changes `(state, current, previous)`.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<f64>, Option<f64>) + 'static,
    ) -> Self {
        self.on_change.push(Rc::new(move |s, cur, prev, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, cur, prev);
            }
        }));
        self
    }

    /// Subscribes to committed value changes with `&mut Tx`.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<f64>, Option<f64>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change.push(Rc::new(move |s, cur, prev, tx| {
            if let Some(st) = s.cast::<S>() {
                f(st, cur, prev, tx);
            }
        }));
        self
    }

    /// Subscribes to committed value changes without naming root app state `S`.
    pub fn on_change_any(
        mut self,
        f: impl Fn(Option<f64>, Option<f64>, &mut Tx) + 'static,
    ) -> Self {
        self.on_change
            .push(Rc::new(move |_, cur, prev, tx| f(cur, prev, tx)));
        self
    }

    /// Appends a pre-erased [`InputNumberChangeHandler`].
    pub fn on_change_handler(mut self, handler: InputNumberChangeHandler) -> Self {
        self.on_change.push(handler);
        self
    }

    /// Subscribes to live input value updates `(state, parsed_value)`.
    pub fn on_input<S: 'static>(mut self, f: impl Fn(&mut S, Option<f64>) + 'static) -> Self {
        self.on_input.push(Rc::new(move |s, val, _| {
            if let Some(st) = s.cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Subscribes to live input value updates without naming root app state `S`.
    pub fn on_input_any(mut self, f: impl Fn(Option<f64>, &mut Tx) + 'static) -> Self {
        self.on_input.push(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Subscribes to input focus events.
    pub fn on_focus<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_focus.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Subscribes to input focus events without naming root app state `S`.
    pub fn on_focus_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_focus.push(TxHandler::any(f));
        self
    }

    /// Subscribes to input blur events.
    pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_blur.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Subscribes to input blur events without naming root app state `S`.
    pub fn on_blur_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_blur.push(TxHandler::any(f));
        self
    }

    /// Customizes a semantic sub-part element.
    pub fn part_mod(
        mut self,
        part: InputNumberPart,
        f: impl Fn(El, &ep_tokens::theme::ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Customizes the outer root container element.
    pub fn root_mod(
        mut self,
        f: impl Fn(El, &ep_tokens::theme::ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the [`InputNumber`] element tree using the unified [`UiCtx`] protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let disabled = self.disabled || cx.field_disabled();
        let readonly = self.readonly;
        let h = theme.size_height(size);
        let radius = theme.border_radius_base;
        let r_in = (radius - 1.0).max(0.0);
        let width = self.width.unwrap_or(default_width(size));
        let font_size = match size {
            ComponentSize::Small => theme.font_size_extra_small,
            ComponentSize::Default | ComponentSize::Large => theme.font_size_base,
        };
        let font = theme.font_tabular(font_size);

        let math = MathConfig {
            min: self.min,
            max: self.max,
            step: if self.step.is_finite() && self.step > 0.0 {
                self.step
            } else {
                1.0
            },
            step_strictly: self.step_strictly,
            precision: self.precision,
            value_on_clear: self.value_on_clear,
            disabled_scientific: self.disabled_scientific,
            formatter: self.formatter,
            parser: self.parser,
        };

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let input_key = format!("{key}/input");
        let is_controlled = self.value.is_some();

        let seed_val = self
            .value
            .unwrap_or(self.default_value)
            .and_then(|v| verify_value(Some(v), &math));

        let mut st = store.get_or_insert_with(&scope, &key, || InputNumberStoreState {
            value: seed_val,
            initialized: true,
            user_input: None,
            editing: false,
            last_synced_display: format_display(seed_val, math.precision, math.formatter.as_ref()),
        });
        if !st.initialized {
            st.value = seed_val;
            st.initialized = true;
            store.set_silent(&scope, &key, st.clone());
        }

        let current_val = if let Some(ext) = self.value {
            verify_value(ext, &math)
        } else {
            st.value.and_then(|v| verify_value(Some(v), &math))
        };

        let target_display = format_display(current_val, math.precision, math.formatter.as_ref());

        // Keep `TextEditPool` coherent when external controlled state changes while not editing.
        let use_pooled = !disabled && !readonly && cx.has_text_edit_pool();
        let pooled_edit = if use_pooled {
            let mut ed = cx.resolve_pooled_text_edit(&input_key, &TextEdit::new(target_display.clone()));
            if !st.editing && (st.last_synced_display != target_display || ed.text != target_display)
            {
                let prev_gen = read_slot_state(&store, &scope, &input_key).map_or(0, |s| s.write_gen);
                let fresh = TextEdit::new(target_display.clone());
                store.set_silent(
                    &scope,
                    &input_key,
                    ep_primitives::ime::TextEditSlotState {
                        edit: fresh.clone(),
                        write_gen: prev_gen.wrapping_add(1),
                    },
                );
                let mut next_st = st.clone();
                next_st.last_synced_display = target_display.clone();
                next_st.user_input = None;
                if is_controlled {
                    next_st.value = current_val;
                }
                store.set_silent(&scope, &key, next_st);
                ed = fresh;
            }
            Some(ed)
        } else {
            if !st.editing && st.last_synced_display != target_display {
                let mut next_st = st.clone();
                next_st.last_synced_display = target_display.clone();
                next_st.user_input = None;
                if is_controlled {
                    next_st.value = current_val;
                }
                store.set_silent(&scope, &key, next_st);
            }
            None
        };

        let dec_disabled = disabled || readonly || current_val.is_some_and(|v| v <= math.min);
        let inc_disabled = disabled || readonly || current_val.is_some_and(|v| v >= math.max);
        let on_change = Rc::new(self.on_change);
        let on_input = Rc::new(self.on_input);
        let on_focus = Rc::new(self.on_focus);
        let on_blur = Rc::new(self.on_blur);

        let dec_label = cx.locale().input_number.decrease.clone();
        let inc_label = cx.locale().input_number.increase.clone();
        let default_aria = if is_zh_cn_tag(cx.locale().lang_tag()) {
            "数字输入框"
        } else {
            "Number input"
        };
        let aria_label = self
            .aria_label
            .unwrap_or_else(|| default_aria.to_owned());
        let placeholder = self.placeholder.unwrap_or_default();

        let controls_right =
            self.controls && self.controls_position == InputNumberControlsPosition::Right;
        let pad_left = match (self.controls, controls_right, size) {
            (false, _, ComponentSize::Small) => 11.0,
            (false, _, _) => 15.0,
            (true, true, ComponentSize::Small) => 7.0,
            (true, true, ComponentSize::Default) => 11.0,
            (true, true, ComponentSize::Large) => 15.0,
            (true, false, ComponentSize::Small) => 7.0,
            (true, false, _) => 10.0,
        };
        let pad_right = if controls_right {
            6.0
        } else {
            pad_left
        };

        let affix_color = if disabled {
            theme.disabled_text_color
        } else {
            theme.text_color_placeholder
        };
        let text_color = if disabled {
            theme.disabled_text_color
        } else {
            theme.components.input_text_color
        };

        let pooled_lens = if use_pooled {
            cx.pooled_text_edit_lens(&input_key, TextEdit::new(target_display.clone()))
        } else {
            None
        };

        let input_el = if let (Some(ed), Some(lens)) = (pooled_edit, pooled_lens) {
            build_pooled_input(PooledInputArgs {
                input_key: &input_key,
                key: &key,
                edit: &ed,
                lens,
                font,
                text_color,
                caret_color: theme.text_color_primary,
                sel_color: theme.primary.base.alpha(0.22),
                placeholder_color: theme.text_color_placeholder,
                placeholder: &placeholder,
                aria_label: &aria_label,
                align: self.align,
                current_val,
                is_controlled,
                math: &math,
                store: &store,
                scope: &scope,
                on_change: &on_change,
                on_input: &on_input,
                on_focus: &on_focus,
                on_blur: &on_blur,
            })
        } else {
            let shown_text = if st.editing {
                st.user_input.as_deref().unwrap_or(&target_display)
            } else {
                &target_display
            };
            build_store_input(StoreInputArgs {
                input_key: &input_key,
                key: &key,
                shown_text,
                font,
                text_color,
                placeholder_color: theme.text_color_placeholder,
                placeholder: &placeholder,
                aria_label: &aria_label,
                align: self.align,
                disabled,
                readonly,
                current_val,
                is_controlled,
                math: &math,
                store: &store,
                scope: &scope,
                on_change: &on_change,
                on_input: &on_input,
                on_focus: &on_focus,
                on_blur: &on_blur,
            })
        };

        let input_el = self.parts.apply_part(InputNumberPart::Input, input_el, theme);

        let mut center_row = row()
            .grow(1.0)
            .min_w(0.0)
            .h_full()
            .pl(pad_left)
            .pr(pad_right)
            .gap(6.0)
            .center_y()
            .clip_x();

        if let Some(prefix) = self.prefix {
            let p_el = row()
                .key(format!("{key}/prefix"))
                .center_y()
                .color(affix_color)
                .child(prefix.render_styled(cx, font, affix_color));
            let p_el = self.parts.apply_part(InputNumberPart::Prefix, p_el, theme);
            center_row = center_row.child(p_el);
        }

        center_row = center_row.child(input_el.grow(1.0).min_w(0.0));

        if let Some(suffix) = self.suffix {
            let s_el = row()
                .key(format!("{key}/suffix"))
                .center_y()
                .color(affix_color)
                .child(suffix.render_styled(cx, font, affix_color));
            let s_el = self.parts.apply_part(InputNumberPart::Suffix, s_el, theme);
            center_row = center_row.child(s_el);
        }

        let make_step_handler = |dir: f64| {
            let store = store.clone();
            let scope = scope.clone();
            let key = key.clone();
            let input_key = input_key.clone();
            let math = math.clone();
            let on_change = Rc::clone(&on_change);
            let on_input = Rc::clone(&on_input);
            TxHandler::from_erased(move |mut s, tx| {
                if disabled || readonly {
                    tx.live_only();
                    return;
                }
                let prev = if is_controlled {
                    current_val
                } else {
                    store
                        .get::<InputNumberStoreState>(&scope, &key)
                        .and_then(|st| st.value)
                };
                let base_text = store
                    .get::<InputNumberStoreState>(&scope, &key)
                    .and_then(|st| st.user_input);
                let base = base_text
                    .as_deref()
                    .and_then(|raw| match parse_input_text(raw, math.parser.as_ref()) {
                        ParsedInput::Number(n) => Some(n),
                        _ => None,
                    })
                    .or(prev);
                let next = step_value(base, dir, &math);
                if next == prev && base_text.is_none() {
                    tx.live_only();
                    return;
                }
                let formatted = format_display(next, math.precision, math.formatter.as_ref());
                store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        if !is_controlled {
                            st.value = next;
                        }
                        st.user_input = None;
                        st.editing = false;
                        st.last_synced_display = formatted.clone();
                    },
                );
                if use_pooled {
                    write_slot_text(&store, &scope, &input_key, formatted);
                }
                for h in on_input.iter() {
                    h(s.reborrow(), next, tx);
                }
                if next != prev {
                    for h in on_change.iter() {
                        h(s.reborrow(), next, prev, tx);
                    }
                }
            })
        };

        let mut container = row().key(format!("{key}/box")).gap(0.0).center_y();

        if self.controls {
            let divider_color = if disabled {
                theme.disabled_border_color
            } else {
                theme.border_color
            };
            let dec_ic = self.decrease_icon.unwrap_or_else(|| {
                if controls_right {
                    (&ARROW_DOWN).into()
                } else {
                    (&MINUS).into()
                }
            });
            let inc_ic = self.increase_icon.unwrap_or_else(|| {
                if controls_right {
                    (&ARROW_UP).into()
                } else {
                    (&PLUS).into()
                }
            });
            let icon_size = if controls_right {
                match size {
                    ComponentSize::Small => 10.0,
                    _ => 11.0,
                }
            } else {
                match size {
                    ComponentSize::Small => 11.0,
                    _ => 13.0,
                }
            };

            if controls_right {
                let inc_btn = build_stepper_button(StepperArgs {
                    key: format!("{key}/increase"),
                    label: inc_label,
                    icon: inc_ic,
                    icon_size,
                    corners: [0.0, r_in, 0.0, 0.0],
                    border_sides: [0.0, 0.0, 1.0, 1.0],
                    border_color: divider_color,
                    widget_disabled: disabled,
                    btn_disabled: inc_disabled,
                    on_press: make_step_handler(1.0),
                    cx,
                })
                .w_full()
                .grow(1.0)
                .min_h(0.0);
                let inc_btn = self.parts.apply_part(InputNumberPart::Increase, inc_btn, theme);

                let dec_btn = build_stepper_button(StepperArgs {
                    key: format!("{key}/decrease"),
                    label: dec_label,
                    icon: dec_ic,
                    icon_size,
                    corners: [0.0, 0.0, r_in, 0.0],
                    border_sides: [0.0, 0.0, 0.0, 1.0],
                    border_color: divider_color,
                    widget_disabled: disabled,
                    btn_disabled: dec_disabled,
                    on_press: make_step_handler(-1.0),
                    cx,
                })
                .w_full()
                .grow(1.0)
                .min_h(0.0);
                let dec_btn = self.parts.apply_part(InputNumberPart::Decrease, dec_btn, theme);

                let right_col = col().w(h).h_full().gap(0.0).child(inc_btn).child(dec_btn);
                container = container.child(center_row).child(right_col);
            } else {
                let dec_btn = build_stepper_button(StepperArgs {
                    key: format!("{key}/decrease"),
                    label: dec_label,
                    icon: dec_ic,
                    icon_size,
                    corners: [r_in, 0.0, 0.0, r_in],
                    border_sides: [0.0, 1.0, 0.0, 0.0],
                    border_color: divider_color,
                    widget_disabled: disabled,
                    btn_disabled: dec_disabled,
                    on_press: make_step_handler(-1.0),
                    cx,
                })
                .w(h)
                .h_full();
                let dec_btn = self.parts.apply_part(InputNumberPart::Decrease, dec_btn, theme);

                let inc_btn = build_stepper_button(StepperArgs {
                    key: format!("{key}/increase"),
                    label: inc_label,
                    icon: inc_ic,
                    icon_size,
                    corners: [0.0, r_in, r_in, 0.0],
                    border_sides: [0.0, 0.0, 0.0, 1.0],
                    border_color: divider_color,
                    widget_disabled: disabled,
                    btn_disabled: inc_disabled,
                    on_press: make_step_handler(1.0),
                    cx,
                })
                .w(h)
                .h_full();
                let inc_btn = self.parts.apply_part(InputNumberPart::Increase, inc_btn, theme);

                container = container.child(dec_btn).child(center_row).child(inc_btn);
            }
        } else {
            container = container.child(center_row);
        }

        container = container.w(width).h(h);
        let chrome = FieldChrome::new(&key)
            .variant(Variant::Outlined)
            .size(size)
            .disabled(disabled)
            .width(width)
            .apply(container, cx);

        let root = self.parts.apply_part(InputNumberPart::Root, chrome, theme);
        self.parts.apply_root(root, theme)
    }
}

struct PooledInputArgs<'a> {
    input_key: &'a str,
    key: &'a str,
    edit: &'a TextEdit,
    lens: EditLens,
    font: rune::TextStyle,
    text_color: Color,
    caret_color: Color,
    sel_color: Color,
    placeholder_color: Color,
    placeholder: &'a str,
    aria_label: &'a str,
    align: InputNumberAlign,
    current_val: Option<f64>,
    is_controlled: bool,
    math: &'a MathConfig,
    store: &'a WidgetStore,
    scope: &'a str,
    on_change: &'a Rc<Vec<InputNumberChangeHandler>>,
    on_input: &'a Rc<Vec<InputNumberInputHandler>>,
    on_focus: &'a Rc<Vec<TxHandler>>,
    on_blur: &'a Rc<Vec<TxHandler>>,
}

fn build_pooled_input(args: PooledInputArgs<'_>) -> El {
    let align = match args.align {
        InputNumberAlign::Left => Align::Start,
        InputNumberAlign::Center => Align::Center,
        InputNumberAlign::Right => Align::End,
    };

    let mut inp = text_input(args.edit, args.font)
        .key(args.input_key.to_owned())
        .role("spinbutton")
        .label(args.aria_label.to_owned())
        .single_line()
        .h_full()
        .align(align)
        .align_y(Align::Center)
        .color(args.text_color)
        .caret(args.caret_color, args.sel_color)
        .placeholder(args.placeholder.to_owned(), args.placeholder_color)
        .range_step(args.math.step)
        .on_edit_handler(args.lens.clone());

    if let Some(v) = args.current_val
        && args.math.min.is_finite()
        && args.math.max.is_finite()
    {
        inp = inp.range_value(v, args.math.min, args.math.max);
    }

    // Live input handler reads latest text directly from `EditLens`.
    {
        let lens = args.lens.clone();
        let store = args.store.clone();
        let scope = args.scope.to_owned();
        let key = args.key.to_owned();
        let math = args.math.clone();
        let on_input = Rc::clone(args.on_input);
        inp = inp.on_input_change_handler(TxHandler::from_erased(move |mut s, tx| {
            let live_text = lens
                .try_call(s.reborrow())
                .map(|ed| ed.text.clone())
                .unwrap_or_default();
            store.update_in_place_silent::<InputNumberStoreState>(
                &scope,
                &key,
                InputNumberStoreState::default,
                |st| {
                    st.initialized = true;
                    st.editing = true;
                    st.user_input = Some(live_text.clone());
                },
            );
            let parsed = match parse_input_text(&live_text, math.parser.as_ref()) {
                ParsedInput::Number(n) => Some(n),
                ParsedInput::Empty | ParsedInput::Invalid => None,
            };
            for h in on_input.iter() {
                h(s.reborrow(), parsed, tx);
            }
        }));
    }

    // Shared commit helper for Enter and blur.
    let make_commit = |lens: EditLens, clear_editing: bool| {
        let store = args.store.clone();
        let scope = args.scope.to_owned();
        let key = args.key.to_owned();
        let input_key = args.input_key.to_owned();
        let math = args.math.clone();
        let is_controlled = args.is_controlled;
        let current_val = args.current_val;
        let on_change = Rc::clone(args.on_change);
        move |mut s: StateAccess<'_>, tx: &mut Tx| {
            let prev = if is_controlled {
                current_val
            } else {
                store
                    .get::<InputNumberStoreState>(&scope, &key)
                    .and_then(|st| st.value)
            };
            let live_text = lens
                .try_call(s.reborrow())
                .map(|ed| ed.text.clone())
                .or_else(|| {
                    store
                        .get::<InputNumberStoreState>(&scope, &key)
                        .and_then(|st| st.user_input)
                })
                .unwrap_or_default();
            let next = resolve_commit_value(&live_text, prev, &math);
            let formatted = format_display(next, math.precision, math.formatter.as_ref());
            if let Some(ed) = lens.try_call(s.reborrow()) {
                set_edit_text(ed, &formatted);
            }
            store.update::<InputNumberStoreState>(
                &scope,
                &key,
                InputNumberStoreState::default,
                |st| {
                    st.initialized = true;
                    if !is_controlled {
                        st.value = next;
                    }
                    st.user_input = None;
                    if clear_editing {
                        st.editing = false;
                    }
                    st.last_synced_display = formatted.clone();
                },
            );
            write_slot_text(&store, &scope, &input_key, formatted);
            if next != prev {
                for h in on_change.iter() {
                    h(s.reborrow(), next, prev, tx);
                }
            }
        }
    };

    {
        let commit = make_commit(args.lens.clone(), false);
        inp = inp.on_submit_handler(TxHandler::from_erased(commit));
    }

    // Focus/blur tracking + blur commit.
    {
        let commit = make_commit(args.lens.clone(), true);
        let store = args.store.clone();
        let scope = args.scope.to_owned();
        let key = args.key.to_owned();
        let on_focus = Rc::clone(args.on_focus);
        let on_blur = Rc::clone(args.on_blur);
        inp = inp.chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, focused, tx| {
            if focused {
                store.update_in_place_silent::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        st.editing = true;
                    },
                );
                for h in on_focus.iter() {
                    h.call(s.reborrow(), tx);
                }
                if on_focus.is_empty() {
                    tx.live_only();
                }
            } else {
                commit(s.reborrow(), tx);
                for h in on_blur.iter() {
                    h.call(s.reborrow(), tx);
                }
            }
        }));
    }

    // Preview keys: ArrowUp/ArrowDown stepping + optional scientific notation block.
    {
        let lens = args.lens;
        let store = args.store.clone();
        let scope = args.scope.to_owned();
        let key = args.key.to_owned();
        let input_key = args.input_key.to_owned();
        let math = args.math.clone();
        let is_controlled = args.is_controlled;
        let current_val = args.current_val;
        let on_change = Rc::clone(args.on_change);
        let on_input = Rc::clone(args.on_input);
        inp = inp.chain_on_key_preview_handler(KeyHandler::from_erased(
            move |mut s, ev: &KeyEvent, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                    return false;
                }
                if math.disabled_scientific
                    && matches!(&ev.key, Key::Text(t) if t == "e" || t == "E")
                {
                    tx.live_only();
                    return true;
                }
                let dir = match ev.key {
                    Key::Up => 1.0,
                    Key::Down => -1.0,
                    _ => return false,
                };
                let prev = if is_controlled {
                    current_val
                } else {
                    store
                        .get::<InputNumberStoreState>(&scope, &key)
                        .and_then(|st| st.value)
                };
                let live_base = lens
                    .try_call(s.reborrow())
                    .and_then(|ed| match parse_input_text(&ed.text, math.parser.as_ref()) {
                        ParsedInput::Number(n) => Some(n),
                        _ => None,
                    })
                    .or(prev);
                let next = step_value(live_base, dir, &math);
                let formatted = format_display(next, math.precision, math.formatter.as_ref());
                if let Some(ed) = lens.try_call(s.reborrow()) {
                    set_edit_text(ed, &formatted);
                }
                store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        if !is_controlled {
                            st.value = next;
                        }
                        st.user_input = None;
                        st.last_synced_display = formatted.clone();
                    },
                );
                write_slot_text(&store, &scope, &input_key, formatted);
                for h in on_input.iter() {
                    h(s.reborrow(), next, tx);
                }
                if next != prev {
                    for h in on_change.iter() {
                        h(s.reborrow(), next, prev, tx);
                    }
                }
                true
            },
        ));
    }

    inp
}

struct StoreInputArgs<'a> {
    input_key: &'a str,
    key: &'a str,
    shown_text: &'a str,
    font: rune::TextStyle,
    text_color: Color,
    placeholder_color: Color,
    placeholder: &'a str,
    aria_label: &'a str,
    align: InputNumberAlign,
    disabled: bool,
    readonly: bool,
    current_val: Option<f64>,
    is_controlled: bool,
    math: &'a MathConfig,
    store: &'a WidgetStore,
    scope: &'a str,
    on_change: &'a Rc<Vec<InputNumberChangeHandler>>,
    on_input: &'a Rc<Vec<InputNumberInputHandler>>,
    on_focus: &'a Rc<Vec<TxHandler>>,
    on_blur: &'a Rc<Vec<TxHandler>>,
}

fn build_store_input(args: StoreInputArgs<'_>) -> El {
    let justify = match args.align {
        InputNumberAlign::Left => "start",
        InputNumberAlign::Center => "center",
        InputNumberAlign::Right => "end",
    };

    let display_el = if args.shown_text.is_empty() && !args.placeholder.is_empty() {
        text(args.placeholder.to_owned())
            .font(args.font)
            .color(args.placeholder_color)
            .truncate()
            .shrink_by(0.0)
    } else {
        text(args.shown_text.to_owned())
            .font(args.font)
            .color(args.text_color)
            .truncate()
            .shrink_by(0.0)
    };

    let mut inner = row()
        .key(args.input_key.to_owned())
        .role("spinbutton")
        .label(args.aria_label.to_owned())
        .h_full()
        .center_y()
        .clip_x()
        .range_step(args.math.step)
        .read_only(args.readonly)
        .disabled(args.disabled)
        .child(display_el);

    inner = match justify {
        "start" => inner.justify_start(),
        "end" => inner.justify_end(),
        _ => inner.justify_center(),
    };

    if let Some(v) = args.current_val
        && args.math.min.is_finite()
        && args.math.max.is_finite()
    {
        inner = inner.range_value(v, args.math.min, args.math.max);
    }

    if args.disabled {
        return inner.cursor(Cursor::NotAllowed);
    }

    let focus_target = args.input_key.to_owned();
    inner = inner
        .cursor(if args.readonly {
            Cursor::Default
        } else {
            Cursor::Text
        })
        .focusable(true)
        .focus_on_press()
        .on_press(TxHandler::any(move |tx: &mut Tx| {
            tx.focus(&focus_target, false);
        }));

    if args.readonly {
        return inner;
    }

    let store = args.store.clone();
    let scope = args.scope.to_owned();
    let key = args.key.to_owned();
    let math = args.math.clone();
    let is_controlled = args.is_controlled;
    let current_val = args.current_val;
    let on_change = Rc::clone(args.on_change);
    let on_input = Rc::clone(args.on_input);
    let on_focus = Rc::clone(args.on_focus);
    let on_blur = Rc::clone(args.on_blur);

    let (st_f, sc_f, k_f, m_f, oc_f) = (
        store.clone(),
        scope.clone(),
        key.clone(),
        math.clone(),
        Rc::clone(&on_change),
    );
    inner = inner.chain_on_focus_change_handler(BoolHandler::from_erased(move |mut s, focused, tx| {
        if focused {
            let seed_display = format_display(
                if is_controlled {
                    current_val
                } else {
                    st_f.get::<InputNumberStoreState>(&sc_f, &k_f)
                        .and_then(|st| st.value)
                },
                m_f.precision,
                m_f.formatter.as_ref(),
            );
            st_f.update_in_place_silent::<InputNumberStoreState>(
                &sc_f,
                &k_f,
                InputNumberStoreState::default,
                |st| {
                    st.initialized = true;
                    st.editing = true;
                    if st.user_input.is_none() {
                        st.user_input = Some(seed_display);
                    }
                },
            );
            for h in on_focus.iter() {
                h.call(s.reborrow(), tx);
            }
            if on_focus.is_empty() {
                tx.live_only();
            }
        } else {
            let st_now = st_f
                .get::<InputNumberStoreState>(&sc_f, &k_f)
                .unwrap_or_default();
            let prev = if is_controlled {
                current_val
            } else {
                st_now.value
            };
            if let Some(raw) = st_now.user_input {
                let next = resolve_commit_value(&raw, prev, &m_f);
                let formatted = format_display(next, m_f.precision, m_f.formatter.as_ref());
                st_f.update::<InputNumberStoreState>(
                    &sc_f,
                    &k_f,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        if !is_controlled {
                            st.value = next;
                        }
                        st.user_input = None;
                        st.editing = false;
                        st.last_synced_display = formatted;
                    },
                );
                if next != prev {
                    for h in oc_f.iter() {
                        h(s.reborrow(), next, prev, tx);
                    }
                }
            } else {
                st_f.update_in_place_silent::<InputNumberStoreState>(
                    &sc_f,
                    &k_f,
                    InputNumberStoreState::default,
                    |st| {
                        st.editing = false;
                    },
                );
            }
            for h in on_blur.iter() {
                h.call(s.reborrow(), tx);
            }
        }
    }));

    inner.on_key_handler(KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
        if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
            return false;
        }
        match &ev.key {
            Key::Up | Key::Down => {
                let dir = if ev.key == Key::Up { 1.0 } else { -1.0 };
                let st_now = store
                    .get::<InputNumberStoreState>(&scope, &key)
                    .unwrap_or_default();
                let prev = if is_controlled {
                    current_val
                } else {
                    st_now.value
                };
                let base = st_now
                    .user_input
                    .as_deref()
                    .and_then(|raw| match parse_input_text(raw, math.parser.as_ref()) {
                        ParsedInput::Number(n) => Some(n),
                        _ => None,
                    })
                    .or(prev);
                let next = step_value(base, dir, &math);
                let formatted = format_display(next, math.precision, math.formatter.as_ref());
                store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        if !is_controlled {
                            st.value = next;
                        }
                        st.user_input = None;
                        st.editing = false;
                        st.last_synced_display = formatted;
                    },
                );
                for h in on_input.iter() {
                    h(s.reborrow(), next, tx);
                }
                if next != prev {
                    for h in on_change.iter() {
                        h(s.reborrow(), next, prev, tx);
                    }
                }
                true
            }
            Key::Text(t) => {
                if math.disabled_scientific && (t == "e" || t == "E") {
                    tx.live_only();
                    return true;
                }
                let updated = store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        st.editing = true;
                        let buf = st.user_input.get_or_insert_with(|| {
                            format_display(
                                if is_controlled { current_val } else { st.value },
                                math.precision,
                                math.formatter.as_ref(),
                            )
                        });
                        buf.push_str(t);
                    },
                );
                let parsed = updated
                    .user_input
                    .as_deref()
                    .and_then(|raw| match parse_input_text(raw, math.parser.as_ref()) {
                        ParsedInput::Number(n) => Some(n),
                        _ => None,
                    });
                for h in on_input.iter() {
                    h(s.reborrow(), parsed, tx);
                }
                tx.instant();
                true
            }
            Key::Backspace | Key::Delete => {
                let updated = store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        st.editing = true;
                        let buf = st.user_input.get_or_insert_with(|| {
                            format_display(
                                if is_controlled { current_val } else { st.value },
                                math.precision,
                                math.formatter.as_ref(),
                            )
                        });
                        buf.pop();
                    },
                );
                let parsed = updated
                    .user_input
                    .as_deref()
                    .and_then(|raw| match parse_input_text(raw, math.parser.as_ref()) {
                        ParsedInput::Number(n) => Some(n),
                        _ => None,
                    });
                for h in on_input.iter() {
                    h(s.reborrow(), parsed, tx);
                }
                tx.instant();
                true
            }
            Key::Enter => {
                let st_now = store
                    .get::<InputNumberStoreState>(&scope, &key)
                    .unwrap_or_default();
                let prev = if is_controlled {
                    current_val
                } else {
                    st_now.value
                };
                let raw = st_now.user_input.unwrap_or_else(|| {
                    format_display(prev, math.precision, math.formatter.as_ref())
                });
                let next = resolve_commit_value(&raw, prev, &math);
                let formatted = format_display(next, math.precision, math.formatter.as_ref());
                store.update::<InputNumberStoreState>(
                    &scope,
                    &key,
                    InputNumberStoreState::default,
                    |st| {
                        st.initialized = true;
                        if !is_controlled {
                            st.value = next;
                        }
                        st.user_input = None;
                        st.editing = false;
                        st.last_synced_display = formatted;
                    },
                );
                if next != prev {
                    for h in on_change.iter() {
                        h(s.reborrow(), next, prev, tx);
                    }
                }
                true
            }
            _ => false,
        }
    }))
}

struct StepperArgs<'a> {
    key: String,
    label: String,
    icon: IconSource,
    icon_size: f32,
    corners: [f32; 4],
    border_sides: [f32; 4],
    border_color: Color,
    widget_disabled: bool,
    btn_disabled: bool,
    on_press: TxHandler,
    cx: &'a UiCtx,
}

fn build_stepper_button(args: StepperArgs<'_>) -> El {
    let theme = args.cx.theme();
    let fg = if args.widget_disabled {
        theme.disabled_border_color
    } else if args.btn_disabled {
        theme.disabled_text_color
    } else {
        theme.text_color_regular
    };

    let mut ic_builder = ElIcon::new(args.icon).size(args.icon_size).color(fg);
    if !args.btn_disabled {
        ic_builder = ic_builder.group_color(theme.primary.base);
    }

    let mut btn = row()
        .key(args.key)
        .role("button")
        .label(args.label)
        .center()
        .corners(args.corners)
        .fill(theme.fill_color_light)
        .border_sides(args.border_sides, args.border_color)
        .border_layout()
        .keyboard_focus_only()
        .child(ic_builder.build(args.cx));

    if args.btn_disabled {
        btn = btn
            .focusable(false)
            .disabled(true)
            .cursor(Cursor::NotAllowed);
    } else {
        btn = btn
            .focusable(true)
            .press_on_return()
            .hover_group_pointer()
            .press_fill(theme.fill_color)
            .cursor(Cursor::Pointer)
            .focus_ring(2.0, -1.0, theme.primary.light_5)
            .on_press(args.on_press);
        if theme.motion {
            let ease = Curve::tween(0.10, Easing::EASE_IN_OUT);
            btn = btn.hover_motion(ease, ease).press_motion(ease, ease);
        } else {
            btn = btn
                .hover_motion(Anim::INSTANT, Anim::INSTANT)
                .press_motion(Anim::INSTANT, Anim::INSTANT);
        }
    }

    btn
}

fn default_width(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 180.0,
        ComponentSize::Default => 150.0,
        ComponentSize::Small => 120.0,
    }
}

fn set_edit_text(ed: &mut TextEdit, text: &str) {
    ed.text.clear();
    ed.text.push_str(text);
    let end = ed.text.len();
    ed.anchor = end;
    ed.focus = end;
    ed.cancel_composition();
}

#[inline]
fn normalize_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

/// Counts decimal digits of a floating-point value (matching Element Plus `getPrecision`).
fn get_precision(value: Option<f64>) -> u32 {
    let Some(v) = value.filter(|n| n.is_finite()) else {
        return 0;
    };
    let s = format!("{}", normalize_zero(v));
    if let Some((mantissa, exp)) = s.split_once(['e', 'E']) {
        let exp_val = exp.parse::<i32>().unwrap_or(0);
        let frac = mantissa.split_once('.').map_or(0usize, |(_, f)| f.len()) as i32;
        return (frac - exp_val).max(0) as u32;
    }
    s.split_once('.').map_or(0, |(_, f)| f.len() as u32)
}

fn num_precision(value: Option<f64>, step: f64, precision: Option<u32>) -> u32 {
    if let Some(p) = precision {
        p
    } else {
        get_precision(value).max(get_precision(Some(step)))
    }
}

/// Rounds `num` to `pre` decimal places without binary float artifacts like `0.30000000000000004`.
fn to_precision(num: f64, pre: u32) -> f64 {
    if !num.is_finite() {
        return num;
    }
    let pre = pre.min(15);
    if pre == 0 {
        return normalize_zero(num.round());
    }
    let formatted = format!("{num:.prec$}", prec = pre as usize);
    normalize_zero(formatted.parse::<f64>().unwrap_or(num))
}

fn verify_value(raw: Option<f64>, cfg: &MathConfig) -> Option<f64> {
    let mut val = raw.filter(|n| n.is_finite())?;
    let (lo, hi) = if cfg.min <= cfg.max {
        (cfg.min, cfg.max)
    } else {
        (cfg.min, cfg.min)
    };
    if cfg.step_strictly && cfg.step.is_finite() && cfg.step > 0.0 {
        let snap_pre = cfg
            .precision
            .unwrap_or_else(|| get_precision(Some(cfg.step)));
        let ratio = to_precision(val / cfg.step, 12);
        val = to_precision(ratio.round() * cfg.step, snap_pre);
    }
    if let Some(p) = cfg.precision {
        val = to_precision(val, p);
    }
    Some(normalize_zero(val.clamp(lo, hi)))
}

fn step_value(base: Option<f64>, dir: f64, cfg: &MathConfig) -> Option<f64> {
    let current = base.filter(|n| n.is_finite()).unwrap_or(0.0);
    if current >= MAX_SAFE_INTEGER && dir > 0.0 {
        return verify_value(Some(current), cfg);
    }
    if current <= MIN_SAFE_INTEGER && dir < 0.0 {
        return verify_value(Some(current), cfg);
    }
    let pre = num_precision(Some(current), cfg.step, cfg.precision);
    let raw = to_precision(current + cfg.step * dir, pre);
    verify_value(Some(raw), cfg)
}

fn parse_input_text(raw: &str, parser: Option<&InputNumberParserFn>) -> ParsedInput {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return ParsedInput::Empty;
    }
    let stripped = match parser {
        Some(p) => p(trimmed),
        None => trimmed.to_owned(),
    };
    let s = stripped.trim();
    if s.is_empty() {
        return ParsedInput::Empty;
    }
    match s.parse::<f64>() {
        Ok(n) if n.is_finite() => ParsedInput::Number(normalize_zero(n)),
        _ => ParsedInput::Invalid,
    }
}

fn resolve_commit_value(raw: &str, fallback: Option<f64>, cfg: &MathConfig) -> Option<f64> {
    match parse_input_text(raw, cfg.parser.as_ref()) {
        ParsedInput::Empty => match cfg.value_on_clear {
            InputNumberValueOnClear::Null => None,
            InputNumberValueOnClear::Min => verify_value(Some(cfg.min), cfg),
            InputNumberValueOnClear::Max => verify_value(Some(cfg.max), cfg),
            InputNumberValueOnClear::Value(v) => verify_value(Some(v), cfg),
        },
        ParsedInput::Number(n) => verify_value(Some(n), cfg),
        ParsedInput::Invalid => fallback,
    }
}

fn format_plain_number(val: Option<f64>, precision: Option<u32>) -> String {
    let Some(v) = val.filter(|n| n.is_finite()) else {
        return String::new();
    };
    let v = normalize_zero(v);
    if let Some(p) = precision {
        format!("{v:.prec$}", prec = (p.min(15)) as usize)
    } else {
        format!("{v}")
    }
}

fn format_display(
    val: Option<f64>,
    precision: Option<u32>,
    formatter: Option<&InputNumberFormatterFn>,
) -> String {
    let plain = format_plain_number(val, precision);
    if plain.is_empty() {
        return plain;
    }
    match formatter {
        Some(f) => f(&plain),
        None => plain,
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::ime::TextEditPool;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::{ConfigProvider, ElTheme};

    fn base_math() -> MathConfig {
        MathConfig {
            min: MIN_SAFE_INTEGER,
            max: MAX_SAFE_INTEGER,
            step: 1.0,
            step_strictly: false,
            precision: None,
            value_on_clear: InputNumberValueOnClear::Null,
            disabled_scientific: false,
            formatter: None,
            parser: None,
        }
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("expected key `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn text_of<S: 'static>(rt: &Runtime<S>, key: &str) -> String {
        rt.elements()
            .into_iter()
            .filter(|e| e.key.as_deref() == Some(key))
            .filter_map(|e| e.text)
            .next()
            .unwrap_or_else(|| {
                rt.elements()
                    .into_iter()
                    .find_map(|e| {
                        let k = e.key.as_deref()?;
                        if k.starts_with(key) && e.text.is_some() {
                            e.text
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default()
            })
    }

    #[test]
    fn math_precision_step_strictly_clamping_and_clear() {
        assert_eq!(to_precision(0.1 + 0.2, 1), 0.3);
        assert_eq!(to_precision(-0.0, 2), 0.0);
        assert_eq!(get_precision(Some(0.01)), 2);
        assert_eq!(get_precision(Some(10.0)), 0);

        let strict_cfg = MathConfig {
            step: 2.0,
            step_strictly: true,
            ..base_math()
        };
        assert_eq!(verify_value(Some(5.0), &strict_cfg), Some(6.0));
        assert_eq!(verify_value(Some(3.0), &strict_cfg), Some(4.0));
        assert_eq!(verify_value(Some(2.0), &strict_cfg), Some(2.0));

        let prec_cfg = MathConfig {
            step: 0.1,
            precision: Some(2),
            max: 10.0,
            min: 0.0,
            ..base_math()
        };
        assert_eq!(step_value(Some(0.1), 1.0, &prec_cfg), Some(0.2));
        assert_eq!(step_value(Some(0.2), 1.0, &prec_cfg), Some(0.3));
        assert_eq!(verify_value(Some(12.345), &prec_cfg), Some(10.0));
        assert_eq!(verify_value(Some(-1.0), &prec_cfg), Some(0.0));
        assert_eq!(format_display(Some(1.0), Some(2), None), "1.00");

        let clear_min = MathConfig {
            min: 3.0,
            max: 9.0,
            value_on_clear: InputNumberValueOnClear::Min,
            ..base_math()
        };
        assert_eq!(resolve_commit_value("", Some(5.0), &clear_min), Some(3.0));
        let clear_max = MathConfig {
            value_on_clear: InputNumberValueOnClear::Max,
            ..clear_min.clone()
        };
        assert_eq!(resolve_commit_value("   ", Some(5.0), &clear_max), Some(9.0));
        let clear_null = MathConfig {
            value_on_clear: InputNumberValueOnClear::Null,
            ..clear_min
        };
        assert_eq!(resolve_commit_value("", Some(5.0), &clear_null), None);
    }

    #[test]
    fn runtime_uncontrolled_steppers_min_max_and_keyboard_arrows() {
        struct State {
            store: WidgetStore,
            changes: Vec<(Option<f64>, Option<f64>)>,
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
            let body = col().padding(16.0).child(
                InputNumber::new()
                    .key("num")
                    .default_value(1.0)
                    .min(1.0)
                    .max(3.0)
                    .on_change(|st: &mut State, cur, prev| st.changes.push((cur, prev)))
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                changes: Vec::new(),
            },
            view,
            (320.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        // Decrease is disabled at min=1.0
        click_key(&mut rt, "num/decrease");
        assert!(rt.state.changes.is_empty());

        // Increase 1 -> 2 -> 3
        click_key(&mut rt, "num/increase");
        click_key(&mut rt, "num/increase");
        assert_eq!(rt.state.changes, vec![(Some(2.0), Some(1.0)), (Some(3.0), Some(2.0))]);

        // Increase blocked at max=3.0
        click_key(&mut rt, "num/increase");
        assert_eq!(rt.state.changes.len(), 2);

        // Focus input and step via ArrowDown (3 -> 2) then ArrowUp (2 -> 3)
        click_key(&mut rt, "num/input");
        rt.key(KeyEvent::from(Key::Down));
        rt.frame(0.016);
        rt.key(KeyEvent::from(Key::Up));
        rt.frame(0.016);
        assert_eq!(
            rt.state.changes.last().copied(),
            Some((Some(3.0), Some(2.0)))
        );
    }

    #[test]
    fn runtime_readonly_disabled_and_controls_variants() {
        struct State {
            store: WidgetStore,
            changes: usize,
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
            let body = col()
                .padding(16.0)
                .gap(8.0)
                .child(
                    InputNumber::new()
                        .key("ro")
                        .default_value(5.0)
                        .readonly(true)
                        .on_change(|st: &mut State, _, _| st.changes += 1)
                        .build(&ui_cx),
                )
                .child(
                    InputNumber::new()
                        .key("dis")
                        .default_value(5.0)
                        .disabled(true)
                        .on_change(|st: &mut State, _, _| st.changes += 1)
                        .build(&ui_cx),
                )
                .child(
                    InputNumber::new()
                        .key("right")
                        .default_value(2.0)
                        .controls_position(InputNumberControlsPosition::Right)
                        .size(ComponentSize::Small)
                        .build(&ui_cx),
                )
                .child(
                    InputNumber::new()
                        .key("noc")
                        .default_value(7.0)
                        .controls(false)
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                changes: 0,
            },
            view,
            (320.0, 220.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        click_key(&mut rt, "ro/increase");
        click_key(&mut rt, "ro/input");
        rt.key(KeyEvent::from(Key::Up));
        rt.frame(0.016);
        click_key(&mut rt, "dis/increase");
        assert_eq!(rt.state.changes, 0);

        assert!(rt.find("right/increase").is_some());
        assert!(rt.find("right/decrease").is_some());
        assert!(rt.find("noc/increase").is_none());
        assert!(rt.find("noc/decrease").is_none());
    }

    #[test]
    fn runtime_fallback_typing_commit_and_scientific_block() {
        struct State {
            store: WidgetStore,
            last: Option<f64>,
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
            let body = col().padding(16.0).child(
                InputNumber::new()
                    .key("typed")
                    .default_value(2.0)
                    .step(2.0)
                    .step_strictly(true)
                    .disabled_scientific(true)
                    .value_on_clear(InputNumberValueOnClear::Value(4.0))
                    .on_change(|st: &mut State, cur, _| st.last = cur)
                    .build(&ui_cx),
            );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                last: None,
            },
            view,
            (320.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        click_key(&mut rt, "typed/input");
        rt.key(KeyEvent::from(Key::Backspace));
        rt.key(KeyEvent::from(Key::Text("5".into())));
        rt.key(KeyEvent::from(Key::Text("e".into())));
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert_eq!(rt.state.last, Some(6.0));

        // Clearing and pressing Enter applies value_on_clear (4.0)
        rt.key(KeyEvent::from(Key::Backspace));
        rt.key(KeyEvent::from(Key::Enter));
        rt.frame(0.016);
        assert_eq!(rt.state.last, Some(4.0));
    }

    #[test]
    fn runtime_controlled_shared_value_and_formatter_sync() {
        struct State {
            store: WidgetStore,
            edits: TextEditPool,
            shared: f64,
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
            )
            .with_text_edit_pool(&s.edits, |st: &mut State| &mut st.edits);

            let fmt_fn = |v: &str| format!("$ {v}");
            let parse_fn = |v: &str| v.replace(['$', ' ', ','], "");

            let body = col()
                .padding(16.0)
                .gap(8.0)
                .child(
                    InputNumber::new()
                        .key("c1")
                        .value(s.shared)
                        .min(0.0)
                        .max(10.0)
                        .prefix("￥")
                        .on_change(|st: &mut State, cur, _| {
                            if let Some(v) = cur {
                                st.shared = v;
                            }
                        })
                        .build(&ui_cx),
                )
                .child(
                    InputNumber::new()
                        .key("c2")
                        .value(s.shared)
                        .formatter(fmt_fn)
                        .parser(parse_fn)
                        .suffix("RMB")
                        .on_change(|st: &mut State, cur, _| {
                            if let Some(v) = cur {
                                st.shared = v;
                            }
                        })
                        .build(&ui_cx),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                edits: TextEditPool::new(),
                shared: 2.0,
            },
            view,
            (320.0, 160.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_eq!(text_of(&rt, "c2/input"), "$ 2");
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("￥")));
        assert!(rt.elements().iter().any(|e| e.text.as_deref() == Some("RMB")));

        click_key(&mut rt, "c1/increase");
        rt.frame(0.016);
        assert_eq!(rt.state.shared, 3.0);
        assert_eq!(text_of(&rt, "c2/input"), "$ 3");
    }

    #[test]
    fn store_entries_gc_cleanly_after_unmount() {
        let store = WidgetStore::new().with_grace_epochs(2);
        let theme = ElTheme::light();
        let cx = UiCtx::new(theme, ElLocale::en_us(), store.clone(), Rc::new(HeadlessHost::new()));
        let _ = InputNumber::new().key("gc-num").default_value(4.0).build(&cx);
        assert!(store.entry_count() > 0);
        for _ in 0..4 {
            store.finish_frame();
        }
        assert_eq!(store.entry_count(), 0);
    }
}
