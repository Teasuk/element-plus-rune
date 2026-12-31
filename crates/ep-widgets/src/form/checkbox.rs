//! Element Plus `2.14.10` `Checkbox`, `CheckboxGroup`, and `CheckboxButton` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/checkbox/` and
//! `.ref/element-plus/packages/theme-chalk/src/{checkbox,checkbox-button}.scss`:
//! - Reuses [`CheckIndicator`] (`Unchecked` / `Checked` / `Indeterminate`) for tri-state boxes
//! - `Checkbox`: `checked` / `default_checked`, `indeterminate`, `border`, `size(ComponentSize)`,
//!   `disabled` (monotonic with `FieldScope`), `label`, `value`, `name`, `true_value`/`false_value`
//! - `CheckboxButton`: flush toggle-button style with `fill` / `text_color` overrides and shared
//!   group corner/border merging
//! - `CheckboxGroup`: `values` / `default_values`, `group_type` (`Checkbox` / `Button`),
//!   `min` / `max` limit disabling, data-driven `options`, child `checkbox`/`button` builders
//! - Instance-isolated `WidgetStore` uncontrolled state (`cx.store()`, zero `thread_local!`)
//! - `.keyboard_focus_only()` on all interactive controls and `0 FPS` idle when static

use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, StateAccess, TextStyle, Tx,
    TxHandler, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{CheckIndicator, CheckIndicatorHover, CheckIndicatorState};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::ComponentSize;

const DEFAULT_CHECKBOX_KEY: &str = "ep-checkbox";
const DEFAULT_CHECKBOX_BUTTON_KEY: &str = "ep-checkbox-button";
const DEFAULT_CHECKBOX_GROUP_KEY: &str = "ep-checkbox-group";
const CHECKBOX_LABEL_GAP: f32 = 8.0;
const GROUP_COL_GAP: f32 = 30.0;
const GROUP_ROW_GAP: f32 = 8.0;

/// Type-erased change handler for [`Checkbox`] and [`CheckboxButton`]: `(state, checked, tx)`.
pub type CheckboxChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Type-erased change handler for [`CheckboxGroup`]: `(state, values, tx)`.
pub type CheckboxGroupChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;

/// Rendering mode of a [`CheckboxGroup`], matching Element Plus `CheckboxGroupProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckboxGroupType {
    /// Renders [`Checkbox`] items (`type="checkbox"`).
    #[default]
    Checkbox,
    /// Renders flush [`CheckboxButton`] items (`type="button"`).
    Button,
}

/// Data-driven option item matching Element Plus `CheckboxOption`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckboxOption {
    pub label: String,
    pub value: String,
    pub disabled: bool,
    pub border: Option<bool>,
    pub indeterminate: bool,
    pub name: Option<String>,
    pub key: Option<String>,
}

impl CheckboxOption {
    /// Creates an option whose `value` equals its `label`.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        let value = label.clone();
        Self {
            label,
            value,
            disabled: false,
            border: None,
            indeterminate: false,
            name: None,
            key: None,
        }
    }

    /// Creates an option with distinct display `label` and group `value`.
    pub fn with_value(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            disabled: false,
            border: None,
            indeterminate: false,
            name: None,
            key: None,
        }
    }

    /// Sets whether this option is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides group-level border rendering for this option.
    pub fn border(mut self, border: bool) -> Self {
        self.border = Some(border);
        self
    }

    /// Sets visual indeterminate state for this option.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets the native/ARIA name metadata for this option.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets an explicit element key for this option inside the group.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }
}

/// Element Plus `2.14.10` `Checkbox` builder (`<el-checkbox>`).
pub struct Checkbox {
    key: Option<String>,
    label: Option<String>,
    value: Option<String>,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    border: bool,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    name: Option<String>,
    aria_label: Option<String>,
    true_value: Option<String>,
    false_value: Option<String>,
    on_change: Option<CheckboxChangeFn>,
}

impl Default for Checkbox {
    fn default() -> Self {
        Self::empty()
    }
}

impl Checkbox {
    /// Creates a checkbox with a text label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::empty()
        }
    }

    /// Creates a standalone checkbox without label text.
    pub fn empty() -> Self {
        Self {
            key: None,
            label: None,
            value: None,
            checked: None,
            default_checked: false,
            indeterminate: false,
            border: false,
            size: None,
            disabled: None,
            name: None,
            aria_label: None,
            true_value: None,
            false_value: None,
            on_change: None,
        }
    }

    /// Sets the stable element key (also used for `WidgetStore` isolation).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the displayed label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the option value used when placed inside a [`CheckboxGroup`].
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the controlled checked state (`modelValue`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Optionally sets the controlled checked state.
    pub fn checked_opt(mut self, checked: Option<bool>) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the initial checked state used when [`Self::checked`] is unset.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Sets the visual indeterminate (mixed) state (`CheckIndicatorState::Indeterminate`).
    ///
    /// Matches Element Plus: purely visual, taking precedence over `checked`; toggling still
    /// emits `!checked`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Wraps the checkbox in an Element Plus bordered card container.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Sets an explicit [`ComponentSize`] override (otherwise inherits `FieldScope` / theme).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables interaction (monotonic with `FieldScope::disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Optionally overrides disabled state.
    pub fn disabled_opt(mut self, disabled: Option<bool>) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the native `name` metadata attribute.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets an accessible label when no visible label is provided.
    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    /// Records the string value representing the checked state (API parity with Element Plus).
    pub fn true_value(mut self, value: impl Into<String>) -> Self {
        self.true_value = Some(value.into());
        self
    }

    /// Records the string value representing the unchecked state (API parity with Element Plus).
    pub fn false_value(mut self, value: impl Into<String>) -> Self {
        self.false_value = Some(value.into());
        self
    }

    /// Registers a typed change callback receiving the next checked boolean.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, checked, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, checked);
            }
        }));
        self
    }

    /// Registers a typed change callback with access to Rune's [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |mut s, checked, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, checked, tx);
            }
        }));
        self
    }

    /// Registers a state-erased change callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Returns the stored option descriptor when converting into a [`CheckboxGroup`].
    fn into_option(self) -> CheckboxOption {
        let label = self.label.unwrap_or_default();
        let value = self.value.unwrap_or_else(|| label.clone());
        CheckboxOption {
            label,
            value,
            disabled: self.disabled.unwrap_or(false),
            border: self.border.then_some(true),
            indeterminate: self.indeterminate,
            name: self.name,
            key: self.key,
        }
    }

    /// Builds the checkbox element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let store_key = self
            .key
            .clone()
            .or_else(|| self.label.as_deref().map(|l| format!("{DEFAULT_CHECKBOX_KEY}-{l}")))
            .unwrap_or_else(|| DEFAULT_CHECKBOX_KEY.to_owned());

        let is_controlled = self.checked.is_some();
        let default_checked = self.default_checked;
        let is_checked =
            store.resolve_state(&scope, &store_key, self.checked.as_ref(), || default_checked);

        let disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(cx.theme().component_size);

        let next_checked = !is_checked;
        let on_change = self.on_change.clone();
        let p_store = store.clone();
        let p_scope = scope.clone();
        let p_key = store_key.clone();
        let k_store = store;
        let k_scope = scope;
        let k_key = store_key;
        let k_on_change = self.on_change;

        let press_handler = (!disabled).then(|| {
            TxHandler::from_erased(move |s, tx| {
                if !is_controlled {
                    p_store.set(&p_scope, &p_key, next_checked);
                }
                if let Some(ref cb) = on_change {
                    cb(s, next_checked, tx);
                }
            })
        });

        let key_handler = (!disabled).then(|| {
            KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if is_toggle_key(&ev.key) {
                    if !is_controlled {
                        k_store.set(&k_scope, &k_key, next_checked);
                    }
                    if let Some(ref cb) = k_on_change {
                        cb(s, next_checked, tx);
                    }
                    return true;
                }
                false
            })
        });

        render_checkbox_el(
            CheckboxRenderSpec {
                key: self.key,
                label: self.label,
                aria_label: self.aria_label,
                checked: is_checked,
                indeterminate: self.indeterminate,
                border: self.border,
                size,
                disabled,
                press_handler,
                key_handler,
            },
            cx,
        )
    }
}

/// Element Plus `2.14.10` `CheckboxButton` builder (`<el-checkbox-button>`).
pub struct CheckboxButton {
    key: Option<String>,
    label: Option<String>,
    value: Option<String>,
    checked: Option<bool>,
    default_checked: bool,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    fill: Option<Color>,
    text_color: Option<Color>,
    name: Option<String>,
    aria_label: Option<String>,
    on_change: Option<CheckboxChangeFn>,
}

impl Default for CheckboxButton {
    fn default() -> Self {
        Self::new("")
    }
}

impl CheckboxButton {
    /// Creates a checkbox button with a text label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: Some(label.into()),
            value: None,
            checked: None,
            default_checked: false,
            size: None,
            disabled: None,
            fill: None,
            text_color: None,
            name: None,
            aria_label: None,
            on_change: None,
        }
    }

    /// Sets the stable element key (also used for `WidgetStore` isolation).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the displayed button label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the option value used when placed inside a [`CheckboxGroup`].
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the controlled checked state (`modelValue`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Optionally sets the controlled checked state.
    pub fn checked_opt(mut self, checked: Option<bool>) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the initial checked state used when [`Self::checked`] is unset.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Sets an explicit [`ComponentSize`] override (otherwise inherits `FieldScope` / theme).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables interaction (monotonic with `FieldScope::disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Optionally overrides disabled state.
    pub fn disabled_opt(mut self, disabled: Option<bool>) -> Self {
        self.disabled = disabled;
        self
    }

    /// Overrides the checked background and border color.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Overrides the checked text color.
    pub fn text_color(mut self, text_color: Color) -> Self {
        self.text_color = Some(text_color);
        self
    }

    /// Sets the native `name` metadata attribute.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets an accessible label override.
    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    /// Registers a typed change callback receiving the next checked boolean.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, checked, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, checked);
            }
        }));
        self
    }

    /// Registers a typed change callback with access to Rune's [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |mut s, checked, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, checked, tx);
            }
        }));
        self
    }

    /// Registers a state-erased change callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    fn into_option(self) -> CheckboxOption {
        let label = self.label.unwrap_or_default();
        let value = self.value.unwrap_or_else(|| label.clone());
        CheckboxOption {
            label,
            value,
            disabled: self.disabled.unwrap_or(false),
            border: None,
            indeterminate: false,
            name: self.name,
            key: self.key,
        }
    }

    /// Builds the checkbox button element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let store_key = self
            .key
            .clone()
            .or_else(|| {
                self.label
                    .as_deref()
                    .map(|l| format!("{DEFAULT_CHECKBOX_BUTTON_KEY}-{l}"))
            })
            .unwrap_or_else(|| DEFAULT_CHECKBOX_BUTTON_KEY.to_owned());

        let is_controlled = self.checked.is_some();
        let default_checked = self.default_checked;
        let is_checked =
            store.resolve_state(&scope, &store_key, self.checked.as_ref(), || default_checked);

        let disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(cx.theme().component_size);
        let radius = checkbox_button_radius(cx.theme(), size);

        let next_checked = !is_checked;
        let on_change = self.on_change.clone();
        let p_store = store.clone();
        let p_scope = scope.clone();
        let p_key = store_key.clone();
        let k_store = store;
        let k_scope = scope;
        let k_key = store_key;
        let k_on_change = self.on_change;

        let press_handler = (!disabled).then(|| {
            TxHandler::from_erased(move |s, tx| {
                if !is_controlled {
                    p_store.set(&p_scope, &p_key, next_checked);
                }
                if let Some(ref cb) = on_change {
                    cb(s, next_checked, tx);
                }
            })
        });

        let key_handler = (!disabled).then(|| {
            KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                if is_toggle_key(&ev.key) {
                    if !is_controlled {
                        k_store.set(&k_scope, &k_key, next_checked);
                    }
                    if let Some(ref cb) = k_on_change {
                        cb(s, next_checked, tx);
                    }
                    return true;
                }
                false
            })
        });

        render_checkbox_button_el(
            CheckboxButtonRenderSpec {
                key: self.key,
                label: self.label.unwrap_or_default(),
                aria_label: self.aria_label,
                checked: is_checked,
                size,
                disabled,
                fill: self.fill,
                text_color: self.text_color,
                corners: [radius, radius, radius, radius],
                border_sides: [1.0, 1.0, 1.0, 1.0],
                show_left_divider: false,
                press_handler,
                key_handler,
            },
            cx,
        )
    }
}

/// Element Plus `2.14.10` `CheckboxGroup` builder (`<el-checkbox-group>`).
pub struct CheckboxGroup {
    key: Option<String>,
    values: Option<Vec<String>>,
    default_values: Vec<String>,
    group_type: CheckboxGroupType,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    min: Option<usize>,
    max: Option<usize>,
    border: bool,
    fill: Option<Color>,
    text_color: Option<Color>,
    aria_label: Option<String>,
    options: Vec<CheckboxOption>,
    on_change: Option<CheckboxGroupChangeFn>,
}

impl Default for CheckboxGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl CheckboxGroup {
    /// Creates an empty [`CheckboxGroup`].
    pub fn new() -> Self {
        Self {
            key: None,
            values: None,
            default_values: Vec::new(),
            group_type: CheckboxGroupType::Checkbox,
            size: None,
            disabled: None,
            min: None,
            max: None,
            border: false,
            fill: None,
            text_color: None,
            aria_label: None,
            options: Vec::new(),
            on_change: None,
        }
    }

    /// Sets the stable root element key (also used for `WidgetStore` isolation).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the controlled selected values (`modelValue`).
    pub fn values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Optionally sets the controlled selected values.
    pub fn values_opt(mut self, values: Option<Vec<String>>) -> Self {
        self.values = values;
        self
    }

    /// Sets the initial selected values used when [`Self::values`] is unset.
    pub fn default_values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.default_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Sets whether options render as [`Checkbox`] or [`CheckboxButton`] items.
    pub fn group_type(mut self, group_type: CheckboxGroupType) -> Self {
        self.group_type = group_type;
        self
    }

    /// Shorthand for [`CheckboxGroupType::Button`].
    pub fn button_style(mut self) -> Self {
        self.group_type = CheckboxGroupType::Button;
        self
    }

    /// Sets the group [`ComponentSize`] (otherwise inherits `FieldScope` / theme).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables all items inside the group (monotonic with `FieldScope::disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Sets the minimum number of items that must remain checked.
    pub fn min(mut self, min: usize) -> Self {
        self.min = Some(min);
        self
    }

    /// Sets the maximum number of items that may be checked simultaneously.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// Applies Element Plus bordered card styling to child checkboxes.
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Overrides the active background and border color for [`CheckboxButton`] items.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// Overrides the active text color for [`CheckboxButton`] items.
    pub fn text_color(mut self, text_color: Color) -> Self {
        self.text_color = Some(text_color);
        self
    }

    /// Sets the group's accessible label (defaults to `"checkbox-group"`).
    pub fn aria_label(mut self, aria_label: impl Into<String>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    /// Appends a data-driven [`CheckboxOption`].
    pub fn option(mut self, option: CheckboxOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple data-driven [`CheckboxOption`] items.
    pub fn options(mut self, options: impl IntoIterator<Item = CheckboxOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Appends a [`Checkbox`] item descriptor to the group.
    pub fn checkbox(mut self, checkbox: Checkbox) -> Self {
        self.options.push(checkbox.into_option());
        self
    }

    /// Appends a [`CheckboxButton`] item descriptor to the group.
    ///
    /// Combine with [`Self::button_style`] to render items as flush toggle buttons.
    pub fn button(mut self, button: CheckboxButton) -> Self {
        self.options.push(button.into_option());
        self
    }

    /// Registers a typed change callback receiving the updated selected values slice.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &[String]) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, vals, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, vals);
            }
        }));
        self
    }

    /// Registers a typed change callback with access to Rune's [`Tx`].
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |mut s, vals, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, vals, tx);
            }
        }));
        self
    }

    /// Registers a state-erased change callback.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &[String], &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Builds the checkbox group element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = self
            .key
            .clone()
            .unwrap_or_else(|| DEFAULT_CHECKBOX_GROUP_KEY.to_owned());

        let is_controlled = self.values.is_some();
        let default_vals = self.default_values;
        let selected =
            store.resolve_state(&scope, &root_key, self.values.as_ref(), || default_vals);

        let group_disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let min = self.min;
        let max = self.max;
        let item_count = self.options.len();
        let btn_radius = checkbox_button_radius(theme, size);

        let mut container = row()
            .flex_wrap()
            .center_y()
            .role("group")
            .label(self.aria_label.unwrap_or_else(|| "checkbox-group".to_owned()));

        if let Some(k) = self.key {
            container = container.key(k);
        }

        container = match self.group_type {
            CheckboxGroupType::Checkbox => container.gaps(GROUP_ROW_GAP, GROUP_COL_GAP),
            CheckboxGroupType::Button => container.gaps(0.0, 0.0),
        };

        let mut children = Vec::with_capacity(item_count);
        for (idx, opt) in self.options.into_iter().enumerate() {
            let is_checked = selected.iter().any(|v| v == &opt.value);
            let limit_disabled = is_limit_disabled(selected.len(), is_checked, min, max);
            let item_disabled = group_disabled || opt.disabled || limit_disabled;
            let item_key = opt
                .key
                .unwrap_or_else(|| format!("{root_key}/item/{idx}"));

            let press_handler = (!item_disabled).then(|| {
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_root = root_key.clone();
                let p_selected = selected.clone();
                let p_val = opt.value.clone();
                let p_cb = self.on_change.clone();
                TxHandler::from_erased(move |s, tx| {
                    if let Some(next) = toggle_group_value(&p_selected, &p_val, min, max) {
                        if !is_controlled {
                            p_store.set(&p_scope, &p_root, next.clone());
                        }
                        if let Some(ref cb) = p_cb {
                            cb(s, &next, tx);
                        }
                    }
                })
            });

            let key_handler = (!item_disabled).then(|| {
                let k_store = store.clone();
                let k_scope = scope.clone();
                let k_root = root_key.clone();
                let k_selected = selected.clone();
                let k_val = opt.value.clone();
                let k_cb = self.on_change.clone();
                KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    if is_toggle_key(&ev.key) {
                        if let Some(next) = toggle_group_value(&k_selected, &k_val, min, max) {
                            if !is_controlled {
                                k_store.set(&k_scope, &k_root, next.clone());
                            }
                            if let Some(ref cb) = k_cb {
                                cb(s, &next, tx);
                            }
                        }
                        return true;
                    }
                    false
                })
            });

            let el = match self.group_type {
                CheckboxGroupType::Checkbox => render_checkbox_el(
                    CheckboxRenderSpec {
                        key: Some(item_key),
                        label: (!opt.label.is_empty()).then_some(opt.label),
                        aria_label: None,
                        checked: is_checked,
                        indeterminate: opt.indeterminate,
                        border: opt.border.unwrap_or(self.border),
                        size,
                        disabled: item_disabled,
                        press_handler,
                        key_handler,
                    },
                    cx,
                ),
                CheckboxGroupType::Button => {
                    let is_first = idx == 0;
                    let is_last = idx + 1 == item_count;
                    let corners = group_button_corners(btn_radius, is_first, is_last);
                    let border_sides = [1.0, 1.0, 1.0, if is_first { 1.0 } else { 0.0 }];
                    render_checkbox_button_el(
                        CheckboxButtonRenderSpec {
                            key: Some(item_key),
                            label: opt.label,
                            aria_label: None,
                            checked: is_checked,
                            size,
                            disabled: item_disabled,
                            fill: self.fill,
                            text_color: self.text_color,
                            corners,
                            border_sides,
                            show_left_divider: is_checked && !is_first,
                            press_handler,
                            key_handler,
                        },
                        cx,
                    )
                }
            };
            children.push(el);
        }

        container.children(children)
    }
}

struct CheckboxRenderSpec {
    key: Option<String>,
    label: Option<String>,
    aria_label: Option<String>,
    checked: bool,
    indeterminate: bool,
    border: bool,
    size: ComponentSize,
    disabled: bool,
    press_handler: Option<TxHandler>,
    key_handler: Option<KeyHandler>,
}

struct CheckboxButtonRenderSpec {
    key: Option<String>,
    label: String,
    aria_label: Option<String>,
    checked: bool,
    size: ComponentSize,
    disabled: bool,
    fill: Option<Color>,
    text_color: Option<Color>,
    corners: [f32; 4],
    border_sides: [f32; 4],
    show_left_divider: bool,
    press_handler: Option<TxHandler>,
    key_handler: Option<KeyHandler>,
}

/// Official `checkbox.scss` rule: matches `use-checkbox-disabled.ts`.
const fn is_limit_disabled(
    selected_count: usize,
    is_checked: bool,
    min: Option<usize>,
    max: Option<usize>,
) -> bool {
    let over_max = match max {
        Some(m) => selected_count >= m && !is_checked,
        None => false,
    };
    let under_min = match min {
        Some(m) => selected_count <= m && is_checked,
        None => false,
    };
    over_max || under_min
}

/// Computes the next group selection, returning `None` if `min`/`max` blocks the toggle.
fn toggle_group_value(
    current: &[String],
    target: &str,
    min: Option<usize>,
    max: Option<usize>,
) -> Option<Vec<String>> {
    if let Some(pos) = current.iter().position(|v| v == target) {
        if min.is_some_and(|m| current.len() <= m) {
            return None;
        }
        let mut next = current.to_vec();
        next.remove(pos);
        Some(next)
    } else {
        if max.is_some_and(|m| current.len() >= m) {
            return None;
        }
        let mut next = current.to_vec();
        next.push(target.to_owned());
        Some(next)
    }
}

fn is_toggle_key(key: &Key) -> bool {
    matches!(key, Key::Enter) || matches!(key, Key::Text(t) if t == " ")
}

fn checkbox_font_size(theme: &ElTheme, size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large | ComponentSize::Default => theme.font_size_base,
        ComponentSize::Small => theme.font_size_extra_small,
    }
}

fn checkbox_button_radius(theme: &ElTheme, _size: ComponentSize) -> f32 {
    // Official `checkbox-button.scss:105,119`: outer corners use `border-radius-base` even on `small`.
    theme.border_radius_base
}

fn group_button_corners(radius: f32, is_first: bool, is_last: bool) -> [f32; 4] {
    match (is_first, is_last) {
        (true, true) => [radius, radius, radius, radius],
        (true, false) => [radius, 0.0, 0.0, radius],
        (false, true) => [0.0, radius, radius, 0.0],
        (false, false) => [0.0, 0.0, 0.0, 0.0],
    }
}

fn checkbox_hover_anim(theme: &ElTheme) -> Anim {
    if theme.motion {
        Anim::from(Curve::tween(0.15, Easing::EASE_IN_OUT))
    } else {
        Anim::INSTANT
    }
}

fn render_checkbox_el(spec: CheckboxRenderSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let h = theme.size_height(spec.size);
    let font_sz = checkbox_font_size(theme, spec.size);
    let label_font = TextStyle::new(font_sz, theme.font_weight_primary).lh(font_sz);
    let indicator_state = CheckIndicatorState::from_flags(spec.checked, spec.indeterminate);
    let compact_box = if spec.border {
        !matches!(spec.size, ComponentSize::Large)
    } else {
        matches!(spec.size, ComponentSize::Small)
    };

    let mut indicator = CheckIndicator::new(indicator_state)
        .compact(compact_box)
        .disabled(spec.disabled)
        .hover(if spec.disabled {
            CheckIndicatorHover::None
        } else {
            CheckIndicatorHover::Group
        });
    if let Some(ref k) = spec.key {
        indicator = indicator.mark_key_prefix(k.clone());
    }

    let mut root = row()
        .w_fit()
        .h(h)
        .center_y()
        .gap(CHECKBOX_LABEL_GAP)
        .role("checkbox")
        .checked(spec.checked)
        .focusable(!spec.disabled)
        .keyboard_focus_only()
        .focus_ring(2.0, 1.0, theme.primary.base);

    if let Some(k) = spec.key {
        root = root.key(k);
    }

    if let Some(a11y) = spec.aria_label.or_else(|| spec.label.clone()) {
        root = root.label(a11y);
    }

    if spec.border {
        // Official `checkbox.scss` + `common/var.scss` bordered padding minus 1px border width.
        let (pad_l, pad_r) = match spec.size {
            ComponentSize::Large => (11.0, 19.0),
            ComponentSize::Default => (9.0, 15.0),
            ComponentSize::Small => (7.0, 11.0),
        };
        // Official `checkbox.scss:81` + `common/var.scss:810-816`: bordered small uses `radius - 1`.
        let radius = match spec.size {
            ComponentSize::Large | ComponentSize::Default => theme.border_radius_base,
            ComponentSize::Small => (theme.border_radius_base - 1.0).max(0.0),
        };
        let border_color = if spec.disabled {
            theme.border_color_lighter
        } else if spec.checked {
            theme.primary.base
        } else {
            theme.border_color
        };
        root = root
            .pl(pad_l)
            .pr(pad_r)
            .radius(radius)
            .border(1.0, border_color)
            .border_layout();
    }

    if spec.disabled {
        root = root.aria_disabled(true).cursor(Cursor::NotAllowed);
    } else {
        let hover_anim = checkbox_hover_anim(theme);
        root = root
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .hover_motion(hover_anim, hover_anim);
        if let Some(handler) = spec.press_handler {
            root = root.on_press(handler);
        }
        if let Some(handler) = spec.key_handler {
            root = root.on_key_handler(handler);
        }
    }

    root = root.child(indicator.build(cx));

    if let Some(label_text) = spec.label.filter(|s| !s.is_empty()) {
        let text_color = if spec.disabled {
            theme.disabled_text_color
        } else if spec.checked {
            theme.primary.base
        } else {
            theme.text_color_regular
        };
        root = root.child(text(label_text).font(label_font).color(text_color));
    }

    root
}

fn render_checkbox_button_el(spec: CheckboxButtonRenderSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let h = theme.size_height(spec.size);
    let font_sz = checkbox_font_size(theme, spec.size);
    let label_font = TextStyle::new(font_sz, theme.font_weight_primary).lh(font_sz);
    let pad_x = match spec.size {
        ComponentSize::Large => 19.0,
        ComponentSize::Default => 15.0,
        ComponentSize::Small => 11.0,
    };

    let (bg, fg, border_c) = if spec.disabled {
        if spec.checked {
            (
                theme.border_color_extra_light,
                theme.disabled_text_color,
                theme.components.button_disabled_border_color,
            )
        } else {
            (
                theme.components.button_disabled_bg_color,
                theme.disabled_text_color,
                theme.components.button_disabled_border_color,
            )
        }
    } else if spec.checked {
        let active_bg = spec.fill.unwrap_or(theme.primary.base);
        let active_fg = spec.text_color.unwrap_or(theme.color_white);
        (active_bg, active_fg, active_bg)
    } else {
        (
            theme.components.button_bg_color,
            theme.components.button_text_color,
            theme.border_color,
        )
    };

    let divider_color = if spec.show_left_divider {
        spec.fill.unwrap_or(theme.primary.light_7)
    } else {
        Color::TRANSPARENT
    };

    let mut label_el = text(spec.label.clone()).font(label_font).color(fg);
    if !spec.disabled && !spec.checked {
        label_el = label_el.group_color(theme.primary.base);
    }

    // Fixed-topology `1px` left divider mirroring `box-shadow: -1px 0 0 0 primary-light-7`.
    let divider_el = el()
        .w(1.0)
        .pin(Some(0.0), Some(0.0), None, Some(0.0))
        .fill(divider_color)
        .inert()
        .a11y_hidden();

    let mut root = row()
        .w_fit()
        .h(h)
        .px(pad_x)
        .center()
        .corners(spec.corners)
        .fill(bg)
        .border_sides(spec.border_sides, border_c)
        .border_layout()
        .role("checkbox")
        .checked(spec.checked)
        .label(spec.aria_label.unwrap_or(spec.label))
        .focusable(!spec.disabled)
        .keyboard_focus_only()
        .focus_ring(2.0, -1.0, theme.primary.base)
        .child(divider_el)
        .child(label_el);

    if let Some(k) = spec.key {
        root = root.key(k);
    }

    if spec.disabled {
        root = root.aria_disabled(true).cursor(Cursor::NotAllowed);
    } else {
        let hover_anim = checkbox_hover_anim(theme);
        root = root
            .hover_group_pointer()
            .cursor(Cursor::Pointer)
            .hover_motion(hover_anim, hover_anim);
        if let Some(handler) = spec.press_handler {
            root = root.on_press(handler);
        }
        if let Some(handler) = spec.key_handler {
            root = root.on_key_handler(handler);
        }
    }

    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::store::DEFAULT_GRACE_EPOCHS;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    fn has_key<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
        h.runtime()
            .elements()
            .iter()
            .any(|e| e.key.as_deref() == Some(key))
    }

    fn info_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> rune::ElementInfo {
        h.runtime()
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
    }

    #[test]
    fn standalone_checkbox_uncontrolled_toggle_and_keyboard() {
        #[derive(Default)]
        struct State {
            events: Vec<bool>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                Checkbox::new("Option 1")
                    .key("cb-1")
                    .default_checked(true)
                    .on_change(|s: &mut State, v| s.events.push(v))
                    .build(cx)
            },
            (320.0, 120.0),
        );

        h.assert_no_duplicate_keys();
        assert!(has_key(&h, "cb-1-check"));

        // Click toggles true -> false.
        h.click_key("cb-1");
        assert_eq!(h.state().events, vec![false]);
        assert!(!has_key(&h, "cb-1-check"));
        h.assert_no_sticky_mouse_focus();

        // Tab focuses, Space toggles false -> true.
        h.press_key(Key::Tab);
        h.press_key(Key::Text(String::from(" ")));
        assert_eq!(h.state().events, vec![false, true]);
        assert!(has_key(&h, "cb-1-check"));

        // Enter toggles true -> false.
        h.press_key(Key::Enter);
        assert_eq!(h.state().events, vec![false, true, false]);
        assert!(!has_key(&h, "cb-1-check"));
    }

    #[test]
    fn indeterminate_and_disabled_checkbox_semantics() {
        #[derive(Default)]
        struct State {
            toggles: Vec<bool>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                row()
                    .gap(16.0)
                    .child(
                        Checkbox::new("All")
                            .key("cb-all")
                            .checked(false)
                            .indeterminate(true)
                            .on_change(|s: &mut State, v| s.toggles.push(v))
                            .build(cx),
                    )
                    .child(
                        Checkbox::new("Disabled")
                            .key("cb-dis")
                            .default_checked(true)
                            .disabled(true)
                            .on_change(|s: &mut State, v| s.toggles.push(v))
                            .build(cx),
                    )
            },
            (360.0, 120.0),
        );

        // Indeterminate mark takes precedence over checked=false.
        assert!(has_key(&h, "cb-all-mixed"));
        assert!(!has_key(&h, "cb-all-check"));

        // Clicking controlled indeterminate emits !checked (true) without overriding prop.
        h.click_key("cb-all");
        assert_eq!(h.state().toggles, vec![true]);
        assert!(has_key(&h, "cb-all-mixed"));

        // Disabled checkbox ignores clicks.
        h.click_key("cb-dis");
        assert_eq!(h.state().toggles, vec![true]);
        assert!(has_key(&h, "cb-dis-check"));
    }

    #[test]
    fn group_min_max_limitation_blocks_over_and_under_selection() {
        #[derive(Default)]
        struct State {
            last: Vec<String>,
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                CheckboxGroup::new()
                    .key("grp-lim")
                    .default_values(["Shanghai", "Beijing"])
                    .min(1)
                    .max(2)
                    .options([
                        CheckboxOption::new("Shanghai"),
                        CheckboxOption::new("Beijing"),
                        CheckboxOption::new("Guangzhou"),
                        CheckboxOption::new("Shenzhen"),
                    ])
                    .on_change(|s: &mut State, vals| {
                        s.last = vals.to_vec();
                        s.changes += 1;
                    })
                    .build(cx)
            },
            (520.0, 120.0),
        );

        h.assert_no_duplicate_keys();
        assert!(has_key(&h, "grp-lim/item/0-check"));
        assert!(has_key(&h, "grp-lim/item/1-check"));
        assert!(!has_key(&h, "grp-lim/item/2-check"));

        // At max=2, clicking unchecked Guangzhou must be blocked.
        h.click_key("grp-lim/item/2");
        assert_eq!(h.state().changes, 0);

        // Uncheck Beijing -> count becomes 1 (at min=1).
        h.click_key("grp-lim/item/1");
        assert_eq!(h.state().last, vec!["Shanghai"]);
        assert_eq!(h.state().changes, 1);

        // At min=1, clicking last checked Shanghai must be blocked.
        h.click_key("grp-lim/item/0");
        assert_eq!(h.state().changes, 1);

        // Checking Guangzhou now succeeds -> count becomes 2.
        h.click_key("grp-lim/item/2");
        assert_eq!(h.state().last, vec!["Shanghai", "Guangzhou"]);
        assert_eq!(h.state().changes, 2);
    }

    #[test]
    fn checkbox_button_group_sizes_and_custom_fill_render_at_zero_fps_idle() {
        for dark in [false, true] {
            let cfg = ThemeConfig {
                dark,
                ..ThemeConfig::default()
            };
            let loc = if dark {
                ElLocale::zh_cn()
            } else {
                ElLocale::en_us()
            };
            let mut h = RuneTestHarness::with_config(
                (),
                |_, cx| {
                    CheckboxGroup::new()
                        .key("grp-btn")
                        .button_style()
                        .size(ComponentSize::Large)
                        .default_values(["Shanghai"])
                        .options([
                            CheckboxOption::new("Shanghai"),
                            CheckboxOption::new("Beijing").disabled(true),
                            CheckboxOption::new("Guangzhou"),
                        ])
                        .build(cx)
                },
                (520.0, 120.0),
                cfg,
                loc,
            );

            h.assert_no_duplicate_keys();
            let theme = h.theme();
            let first = info_of(&h, "grp-btn/item/0");
            assert_eq!(first.fill, theme.primary.base);
            assert_eq!(first.rect[3], theme.size_height(ComponentSize::Large));

            h.click_key("grp-btn/item/1"); // disabled
            assert_eq!(info_of(&h, "grp-btn/item/1").fill, theme.components.button_disabled_bg_color);

            h.click_key("grp-btn/item/2"); // enabled
            h.pump_until_idle(1.0 / 60.0, 40);
            assert_eq!(info_of(&h, "grp-btn/item/2").fill, theme.primary.base);

            assert!(!h.animating());
            assert!(h.next_wake().is_none());
        }
    }

    #[test]
    fn bordered_sizes_and_store_gc_reclaim_unmounted_checkboxes() {
        let mut h = RuneTestHarness::new(
            true,
            |mounted, cx| {
                if *mounted {
                    row()
                        .gap(12.0)
                        .child(
                            Checkbox::new("Lg")
                                .key("cb-lg")
                                .size(ComponentSize::Large)
                                .border(true)
                                .default_checked(true)
                                .build(cx),
                        )
                        .child(
                            Checkbox::new("Sm")
                                .key("cb-sm")
                                .size(ComponentSize::Small)
                                .border(true)
                                .build(cx),
                        )
                } else {
                    el().key("empty")
                }
            },
            (400.0, 120.0),
        );

        let store = h.store();
        assert_eq!(info_of(&h, "cb-lg").rect[3], 40.0);
        assert_eq!(info_of(&h, "cb-sm").rect[3], 24.0);
        assert!(store.active_entry_count() >= 2);

        h.update_state(|m, _| *m = false);
        h.pump_until_idle(1.0 / 60.0, 2);
        for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
            store.finish_frame();
        }
        assert_eq!(store.active_entry_count(), 0);
    }
}
