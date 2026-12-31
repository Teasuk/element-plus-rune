//! Element Plus `2.14.10` `Form` and `FormItem` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/form/` and
//! `.ref/element-plus/packages/theme-chalk/src/{form.scss,form-item.scss}`.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use rune::{El, TxHandler, col, el, row, text};

use ep_primitives::context::{FieldScope, UiCtx};
use ep_primitives::icons::{CIRCLE_CHECK, CIRCLE_CLOSE, LOADING, WARNING, ElIcon};
use ep_primitives::primitives::{IconSource, PartModifiers};
use ep_primitives::store::WidgetStore;
use ep_tokens::locale::FormLocale;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, ValidateStatus};

/// Horizontal gap between inline form items (`margin-right: 32px` in `form.scss`).
pub const FORM_INLINE_ITEM_GAP: f32 = 32.0;
/// Right padding between a left/right-aligned label and its control (`padding: 0 12px 0 0`).
pub const FORM_ITEM_LABEL_PADDING_RIGHT: f32 = 12.0;
/// Spacing between the required asterisk (`*`) and the label text.
pub const FORM_ITEM_ASTERISK_GAP: f32 = 4.0;
/// Left gap for inline validation error messages (`margin-left: 10px`).
pub const FORM_ITEM_ERROR_INLINE_GAP: f32 = 10.0;
/// Validation status indicator icon size.
pub const FORM_ITEM_STATUS_ICON_SIZE: f32 = 14.0;
/// Line height reserved for single-line 12px validation errors (avoids descender clipping).
const FORM_ITEM_ERROR_LINE_HEIGHT: f32 = 14.0;
/// Maximum quantifier expansion / NFA state budget for built-in [`FormRule::Pattern`] matching.
const MAX_PATTERN_STATES: usize = 512;
const MAX_QUANTIFIER_REPEAT: usize = 128;

const DEFAULT_FORM_KEY: &str = "ep-form";

/// Form label alignment matching Element Plus `FormProps['labelPosition']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormLabelPosition {
    Left,
    #[default]
    Right,
    Top,
}

impl FormLabelPosition {
    /// Canonical Element Plus keyword (`"left"`, `"right"`, `"top"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
        }
    }
}

/// Required asterisk placement matching Element Plus `FormProps['requireAsteriskPosition']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormAsteriskPosition {
    #[default]
    Left,
    Right,
}

impl FormAsteriskPosition {
    /// Canonical Element Plus keyword (`"left"`, `"right"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// Semantic sub-parts of [`Form`] customizable via [`PartModifiers<FormPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormPart {
    Root,
}

/// Semantic sub-parts of [`FormItem`] customizable via [`PartModifiers<FormItemPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormItemPart {
    Root,
    Label,
    Content,
    Error,
}

/// Resolved label width mode for [`Form`] and [`FormItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FormLabelWidth {
    /// Compute uniform max label width across sibling direct [`FormItem`]s.
    #[default]
    Auto,
    /// Fixed label width in logical pixels.
    Px(f32),
}

/// Validation callback invoked when [`Form`] validates a field: `(prop, is_valid, message)`.
pub type FormValidateFn = Rc<dyn Fn(&str, bool, &str)>;

/// Custom field validator returning `Ok(())` when valid or `Err(message)` when invalid.
pub type FormCustomValidator = Rc<dyn Fn(&str) -> Result<(), String>>;

/// Synchronous validation rule matching Element Plus `FormItemRule` essentials.
#[derive(Clone)]
pub enum FormRule {
    /// Requires a non-empty (trimmed) value. When `message` is `None`, falls back lazily to
    /// `cx.locale().form.format_required(label)`.
    Required { message: Option<String> },
    /// Minimum Unicode scalar length (skipped when value is empty unless `Required` is present).
    MinLen { min: usize, message: Option<String> },
    /// Maximum Unicode scalar length (skipped when value is empty unless `Required` is present).
    MaxLen { max: usize, message: Option<String> },
    /// Inclusive numeric range `[min, max]` parsed as `f64` (skipped when value is empty).
    Range {
        min: f64,
        max: f64,
        message: Option<String>,
    },
    /// Built-in zero-dependency regex match (supports literals, `.`, `^`, `$`, `\d`/`\w`/`\s`,
    /// `[...]`, `[^...]`, `*`/`+`/`?`/`{n,m}`, `|`, and `(...)`). Skipped when value is empty.
    Pattern {
        pattern: String,
        message: Option<String>,
    },
    /// Custom predicate validator returning `Ok(())` or `Err(message)`.
    Custom { validator: FormCustomValidator },
}

impl fmt::Debug for FormRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Required { message } => f.debug_struct("Required").field("message", message).finish(),
            Self::MinLen { min, message } => f
                .debug_struct("MinLen")
                .field("min", min)
                .field("message", message)
                .finish(),
            Self::MaxLen { max, message } => f
                .debug_struct("MaxLen")
                .field("max", max)
                .field("message", message)
                .finish(),
            Self::Range { min, max, message } => f
                .debug_struct("Range")
                .field("min", min)
                .field("max", max)
                .field("message", message)
                .finish(),
            Self::Pattern { pattern, message } => f
                .debug_struct("Pattern")
                .field("pattern", pattern)
                .field("message", message)
                .finish(),
            Self::Custom { .. } => f.write_str("Custom(<fn>)"),
        }
    }
}

impl FormRule {
    /// Required rule using the active locale's `format_required(label)` default message.
    pub fn required() -> Self {
        Self::Required { message: None }
    }

    /// Required rule with an explicit error message.
    pub fn required_msg(message: impl Into<String>) -> Self {
        Self::Required {
            message: Some(message.into()),
        }
    }

    /// Minimum length rule with default message.
    pub fn min_len(min: usize) -> Self {
        Self::MinLen { min, message: None }
    }

    /// Minimum length rule with an explicit error message.
    pub fn min_len_msg(min: usize, message: impl Into<String>) -> Self {
        Self::MinLen {
            min,
            message: Some(message.into()),
        }
    }

    /// Maximum length rule with default message.
    pub fn max_len(max: usize) -> Self {
        Self::MaxLen { max, message: None }
    }

    /// Maximum length rule with an explicit error message.
    pub fn max_len_msg(max: usize, message: impl Into<String>) -> Self {
        Self::MaxLen {
            max,
            message: Some(message.into()),
        }
    }

    /// Numeric range rule `[min, max]` with default message.
    pub fn range(min: f64, max: f64) -> Self {
        Self::Range {
            min,
            max,
            message: None,
        }
    }

    /// Numeric range rule `[min, max]` with an explicit error message.
    pub fn range_msg(min: f64, max: f64, message: impl Into<String>) -> Self {
        Self::Range {
            min,
            max,
            message: Some(message.into()),
        }
    }

    /// Regex pattern rule with default message.
    pub fn pattern(pattern: impl Into<String>) -> Self {
        Self::Pattern {
            pattern: pattern.into(),
            message: None,
        }
    }

    /// Regex pattern rule with an explicit error message.
    pub fn pattern_msg(pattern: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Pattern {
            pattern: pattern.into(),
            message: Some(message.into()),
        }
    }

    /// Custom validator rule.
    pub fn custom(validator: impl Fn(&str) -> Result<(), String> + 'static) -> Self {
        Self::Custom {
            validator: Rc::new(validator),
        }
    }

    /// Returns `true` if this rule marks a field as required.
    pub fn is_required(&self) -> bool {
        matches!(self, Self::Required { .. })
    }

    /// Evaluates this rule against `value` using `label` and `locale` for default messages.
    pub fn validate(&self, value: &str, label: &str, locale: &FormLocale) -> Result<(), String> {
        match self {
            Self::Required { message } => {
                if value.trim().is_empty() {
                    Err(message
                        .clone()
                        .unwrap_or_else(|| locale.format_required(label)))
                } else {
                    Ok(())
                }
            }
            Self::MinLen { min, message } => {
                if value.is_empty() {
                    return Ok(());
                }
                if value.chars().count() < *min {
                    Err(message
                        .clone()
                        .unwrap_or_else(|| format!("{label} must be at least {min} characters")))
                } else {
                    Ok(())
                }
            }
            Self::MaxLen { max, message } => {
                if value.is_empty() {
                    return Ok(());
                }
                if value.chars().count() > *max {
                    Err(message
                        .clone()
                        .unwrap_or_else(|| format!("{label} must be at most {max} characters")))
                } else {
                    Ok(())
                }
            }
            Self::Range { min, max, message } => {
                let trimmed = value.trim();
                if trimmed.is_empty() {
                    return Ok(());
                }
                match trimmed.parse::<f64>() {
                    Ok(num) if num.is_finite() && num >= *min && num <= *max => Ok(()),
                    Ok(_) => Err(message.clone().unwrap_or_else(|| {
                        format!("{label} must be between {min} and {max}")
                    })),
                    Err(_) => Err(message
                        .clone()
                        .unwrap_or_else(|| format!("{label} must be a valid number"))),
                }
            }
            Self::Pattern { pattern, message } => {
                if value.is_empty() {
                    return Ok(());
                }
                match pattern_matches(pattern, value) {
                    Ok(true) => Ok(()),
                    Ok(false) => Err(message
                        .clone()
                        .unwrap_or_else(|| format!("{label} format is invalid"))),
                    Err(err) => Err(message.clone().unwrap_or(err)),
                }
            }
            Self::Custom { validator } => validator(value),
        }
    }
}

/// Form field values, registered rules, validation errors, and statuses stored in [`WidgetStore`].
#[derive(Clone, Default)]
pub struct FormState {
    pub values: BTreeMap<String, String>,
    pub initial_values: BTreeMap<String, String>,
    pub rules: BTreeMap<String, Vec<FormRule>>,
    pub labels: BTreeMap<String, String>,
    pub errors: BTreeMap<String, String>,
    pub statuses: BTreeMap<String, ValidateStatus>,
    on_validate: Option<FormValidateFn>,
}

impl fmt::Debug for FormState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormState")
            .field("values", &self.values)
            .field("initial_values", &self.initial_values)
            .field("rules", &self.rules)
            .field("labels", &self.labels)
            .field("errors", &self.errors)
            .field("statuses", &self.statuses)
            .field("has_on_validate", &self.on_validate.is_some())
            .finish()
    }
}

impl FormState {
    /// Creates an empty [`FormState`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Seeds both initial and current value for `prop`.
    pub fn with_initial(mut self, prop: impl Into<String>, value: impl Into<String>) -> Self {
        let p = prop.into();
        let v = value.into();
        self.initial_values.insert(p.clone(), v.clone());
        self.values.insert(p, v);
        self
    }

    /// Returns the current value for `prop`, or `""` when unset.
    pub fn value(&self, prop: &str) -> &str {
        self.values.get(prop).map(String::as_str).unwrap_or("")
    }

    /// Updates the current value for `prop`, recording the initial value if not yet seeded.
    pub fn set_value(&mut self, prop: impl Into<String>, value: impl Into<String>) {
        let p = prop.into();
        self.initial_values.entry(p.clone()).or_default();
        self.values.insert(p, value.into());
    }

    /// Sets the reset snapshot value for `prop`.
    pub fn set_initial(&mut self, prop: impl Into<String>, value: impl Into<String>) {
        let p = prop.into();
        let v = value.into();
        self.initial_values.insert(p.clone(), v.clone());
        self.values.entry(p).or_insert(v);
    }

    /// Registers validation rules for `prop`.
    pub fn set_rules(&mut self, prop: impl Into<String>, rules: Vec<FormRule>) {
        self.rules.insert(prop.into(), rules);
    }

    /// Registers display label for `prop` (used by lazy `FormLocale::format_required`).
    pub fn set_label(&mut self, prop: impl Into<String>, label: impl Into<String>) {
        self.labels.insert(prop.into(), label.into());
    }

    /// Returns the active validation error message for `prop`, if any.
    pub fn error(&self, prop: &str) -> Option<&str> {
        self.errors.get(prop).map(String::as_str)
    }

    /// Returns the active [`ValidateStatus`] for `prop` (`None` when untouched).
    pub fn status(&self, prop: &str) -> ValidateStatus {
        self.statuses.get(prop).copied().unwrap_or(ValidateStatus::None)
    }

    /// Returns `true` when there are currently no validation errors.
    pub fn is_valid(&self) -> bool {
        self.errors.is_empty()
    }

    /// Returns a read-only map of active validation errors keyed by `prop`.
    pub fn errors(&self) -> &BTreeMap<String, String> {
        &self.errors
    }

    /// Validates a single field with explicit `rules` and `label`. Returns `true` when valid.
    pub fn validate_field(
        &mut self,
        prop: &str,
        rules: &[FormRule],
        label: &str,
        locale: &FormLocale,
    ) -> bool {
        let value = self.value(prop).to_owned();
        let eff_label = if label.is_empty() { prop } else { label };
        for rule in rules {
            if let Err(msg) = rule.validate(&value, eff_label, locale) {
                self.errors.insert(prop.to_owned(), msg);
                self.statuses.insert(prop.to_owned(), ValidateStatus::Error);
                return false;
            }
        }
        self.errors.remove(prop);
        if rules.is_empty() {
            self.statuses.remove(prop);
        } else {
            self.statuses.insert(prop.to_owned(), ValidateStatus::Success);
        }
        true
    }

    /// Validates all registered fields in `self.rules`. Returns `true` when every field passes.
    pub fn validate(&mut self, locale: &FormLocale) -> bool {
        let props: Vec<String> = self.rules.keys().cloned().collect();
        let mut all_valid = true;
        for prop in props {
            let rules = self.rules.get(&prop).cloned().unwrap_or_default();
            let label = self.labels.get(&prop).cloned().unwrap_or_else(|| prop.clone());
            if !self.validate_field(&prop, &rules, &label, locale) {
                all_valid = false;
            }
        }
        all_valid
    }

    /// Validates only the specified `props`. Returns `true` when every listed field passes.
    pub fn validate_props(&mut self, props: &[&str], locale: &FormLocale) -> bool {
        let mut all_valid = true;
        for &prop in props {
            let rules = self.rules.get(prop).cloned().unwrap_or_default();
            let label = self
                .labels
                .get(prop)
                .cloned()
                .unwrap_or_else(|| prop.to_owned());
            if !self.validate_field(prop, &rules, &label, locale) {
                all_valid = false;
            }
        }
        all_valid
    }

    /// Clears validation errors and statuses for `props`, or for all fields when `props` is empty.
    pub fn clear_validate(&mut self, props: &[&str]) {
        if props.is_empty() {
            self.errors.clear();
            self.statuses.clear();
            return;
        }
        for &prop in props {
            self.errors.remove(prop);
            self.statuses.remove(prop);
        }
    }

    /// Resets all values to their initial snapshots and clears all validation errors/statuses.
    pub fn reset(&mut self) {
        self.values = self.initial_values.clone();
        self.errors.clear();
        self.statuses.clear();
    }

    /// Resets only the specified `props` to their initial snapshots and clears their validation.
    pub fn reset_props(&mut self, props: &[&str]) {
        for &prop in props {
            if let Some(init) = self.initial_values.get(prop) {
                self.values.insert(prop.to_owned(), init.clone());
            } else {
                self.values.remove(prop);
            }
            self.errors.remove(prop);
            self.statuses.remove(prop);
        }
    }

    /// Loads a clone of `FormState` from `store` at `(scope, key)` (default when absent).
    pub fn load(store: &WidgetStore, scope: &str, key: &str) -> Self {
        store.get::<Self>(scope, key).unwrap_or_default()
    }

    /// Updates a single field value in `store` and bumps scope revision so the UI re-renders.
    pub fn set_field_value(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        prop: impl Into<String>,
        value: impl Into<String>,
    ) {
        let p = prop.into();
        let v = value.into();
        store.update_in_place(scope, key, Self::default, |st| {
            st.set_value(p, v);
        });
    }

    /// Validates all registered fields inside `store`. Returns `true` when valid.
    pub fn validate_in_store(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        locale: &FormLocale,
    ) -> bool {
        let mut valid = true;
        let mut callback = None;
        let mut events: Vec<(String, bool, String)> = Vec::new();
        store.update_in_place(scope, key, Self::default, |st| {
            callback = st.on_validate.clone();
            let props: Vec<String> = st.rules.keys().cloned().collect();
            for prop in props {
                let rules = st.rules.get(&prop).cloned().unwrap_or_default();
                let label = st.labels.get(&prop).cloned().unwrap_or_else(|| prop.clone());
                let ok = st.validate_field(&prop, &rules, &label, locale);
                if !ok {
                    valid = false;
                }
                let msg = st.error(&prop).unwrap_or("").to_owned();
                events.push((prop, ok, msg));
            }
        });
        if let Some(cb) = callback {
            for (prop, ok, msg) in events {
                cb(&prop, ok, &msg);
            }
        }
        valid
    }

    /// Validates a single registered field inside `store`. Returns `true` when valid.
    pub fn validate_field_in_store(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        prop: &str,
        locale: &FormLocale,
    ) -> bool {
        let mut valid = true;
        let mut callback = None;
        let mut msg = String::new();
        store.update_in_place(scope, key, Self::default, |st| {
            callback = st.on_validate.clone();
            valid = st.validate_props(&[prop], locale);
            msg = st.error(prop).unwrap_or("").to_owned();
        });
        if let Some(cb) = callback {
            cb(prop, valid, &msg);
        }
        valid
    }

    /// Clears validation errors/statuses in `store` (`props = &[]` clears all).
    pub fn clear_validate_in_store(store: &WidgetStore, scope: &str, key: &str, props: &[&str]) {
        store.update_in_place(scope, key, Self::default, |st| {
            st.clear_validate(props);
        });
    }

    /// Resets all values and validation state in `store` back to initial snapshots.
    pub fn reset_in_store(store: &WidgetStore, scope: &str, key: &str) {
        store.update_in_place(scope, key, Self::default, |st| {
            st.reset();
        });
    }
}

enum FormEntry {
    Item(FormItem),
    Element(El),
}

enum FormItemContent {
    None,
    Element(El),
    Builder(Box<dyn FnOnce(&UiCtx) -> El>),
    MultiBuilder(Box<dyn FnOnce(&UiCtx) -> Vec<El>>),
}

/// Element Plus `Form` builder (`<el-form>`).
pub struct Form {
    key: Option<String>,
    label_position: FormLabelPosition,
    label_width: FormLabelWidth,
    label_suffix: String,
    inline: bool,
    inline_message: bool,
    show_message: bool,
    status_icon: bool,
    hide_required_asterisk: bool,
    require_asterisk_position: FormAsteriskPosition,
    size: Option<ComponentSize>,
    disabled: bool,
    max_width: Option<f32>,
    rules: BTreeMap<String, Vec<FormRule>>,
    model: BTreeMap<String, String>,
    on_validate: Option<FormValidateFn>,
    entries: Vec<FormEntry>,
    parts: PartModifiers<FormPart>,
}

impl Default for Form {
    fn default() -> Self {
        Self::new()
    }
}

impl Form {
    /// Creates a new [`Form`] matching Element Plus default props.
    pub fn new() -> Self {
        Self {
            key: None,
            label_position: FormLabelPosition::Right,
            label_width: FormLabelWidth::Auto,
            label_suffix: String::new(),
            inline: false,
            inline_message: false,
            show_message: true,
            status_icon: false,
            hide_required_asterisk: false,
            require_asterisk_position: FormAsteriskPosition::Left,
            size: None,
            disabled: false,
            max_width: None,
            rules: BTreeMap::new(),
            model: BTreeMap::new(),
            on_validate: None,
            entries: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key (also scopes [`FormState`] in [`WidgetStore`]).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets label alignment (`Left`, `Right`, or `Top`).
    pub fn label_position(mut self, pos: FormLabelPosition) -> Self {
        self.label_position = pos;
        self
    }

    /// Sets a fixed label width in logical pixels.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = FormLabelWidth::Px(width.max(0.0));
        self
    }

    /// Aligns sibling labels to the maximum computed label width (`label-width="auto"`).
    pub fn label_width_auto(mut self) -> Self {
        self.label_width = FormLabelWidth::Auto;
        self
    }

    /// Appends a suffix string (for example `":"`) after every item label.
    pub fn label_suffix(mut self, suffix: impl Into<String>) -> Self {
        self.label_suffix = suffix.into();
        self
    }

    /// Lays out form items inline horizontally with wrapping.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// Displays validation error messages inline to the right of controls.
    pub fn inline_message(mut self, inline_message: bool) -> Self {
        self.inline_message = inline_message;
        self
    }

    /// Controls whether validation error messages are rendered.
    pub fn show_message(mut self, show_message: bool) -> Self {
        self.show_message = show_message;
        self
    }

    /// Displays validation status icons beside controls inside items.
    pub fn status_icon(mut self, status_icon: bool) -> Self {
        self.status_icon = status_icon;
        self
    }

    /// Hides the red required asterisk (`*`) beside required field labels.
    pub fn hide_required_asterisk(mut self, hide: bool) -> Self {
        self.hide_required_asterisk = hide;
        self
    }

    /// Places the required asterisk before (`Left`) or after (`Right`) label text.
    pub fn require_asterisk_position(mut self, pos: FormAsteriskPosition) -> Self {
        self.require_asterisk_position = pos;
        self
    }

    /// Controls the inherited [`ComponentSize`] of descendant form items and controls via
    /// [`UiCtx::with_field_context`].
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables all descendant form items and controls via [`UiCtx::with_field_context`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets an optional maximum width in logical pixels on the form container.
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width.max(0.0));
        self
    }

    /// Sets the complete form-level validation rule map keyed by `prop`.
    pub fn rules(mut self, rules: BTreeMap<String, Vec<FormRule>>) -> Self {
        self.rules = rules;
        self
    }

    /// Adds or replaces validation rules for a single `prop`.
    pub fn rule(mut self, prop: impl Into<String>, rules: Vec<FormRule>) -> Self {
        self.rules.insert(prop.into(), rules);
        self
    }

    /// Seeds initial model values for reset and validation.
    pub fn model(mut self, model: BTreeMap<String, String>) -> Self {
        self.model = model;
        self
    }

    /// Seeds a single initial model value for `prop`.
    pub fn model_value(mut self, prop: impl Into<String>, value: impl Into<String>) -> Self {
        self.model.insert(prop.into(), value.into());
        self
    }

    /// Registers a validation callback invoked when fields are validated via `FormState`.
    pub fn on_validate(
        mut self,
        f: impl Fn(&str, bool, &str) + 'static,
    ) -> Self {
        self.on_validate = Some(Rc::new(f));
        self
    }

    /// Appends a structured [`FormItem`] inheriting form layout, validation, size, and disabled state.
    pub fn item(mut self, item: FormItem) -> Self {
        self.entries.push(FormEntry::Item(item));
        self
    }

    /// Appends multiple structured [`FormItem`]s.
    pub fn items(mut self, items: impl IntoIterator<Item = FormItem>) -> Self {
        for item in items {
            self.entries.push(FormEntry::Item(item));
        }
        self
    }

    /// Appends an arbitrary child element inside the form's [`FieldScope`] subtree.
    pub fn child(mut self, el: El) -> Self {
        self.entries.push(FormEntry::Element(el));
        self
    }

    /// Transforms the rendered [`FormPart`] element.
    pub fn map_part(mut self, part: FormPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Transforms the root form container element.
    pub fn map_root(self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.map_part(FormPart::Root, f)
    }

    /// Builds the Element Plus `Form` using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let form_key = self.key.unwrap_or_else(|| DEFAULT_FORM_KEY.to_owned());
        let scope = cx.scope();
        let store = cx.store();

        let eff_size = self.size.or_else(|| cx.field_size()).unwrap_or(theme.component_size);
        let form_cx = cx.with_field_context(FieldScope {
            status: None,
            disabled: self.disabled,
            size: self.size,
        });

        // Register rules, labels, and initial values silently so idle builds stay 0 FPS.
        let mut item_meta: Vec<(String, String, Vec<FormRule>, Option<String>)> = Vec::new();
        for entry in &self.entries {
            if let FormEntry::Item(item) = entry
                && let Some(ref prop) = item.prop
            {
                let merged_rules = merge_rules(self.rules.get(prop), &item.rules);
                let label = item.label.clone().unwrap_or_default();
                item_meta.push((prop.clone(), label, merged_rules, item.initial_value.clone()));
            }
        }
        let form_rules_snapshot = self.rules.clone();
        let form_model_snapshot = self.model.clone();
        let on_validate_snapshot = self.on_validate;
        store.update_in_place_silent(scope, &form_key, FormState::default, |st| {
            st.on_validate = on_validate_snapshot;
            for (prop, init_val) in &form_model_snapshot {
                if !st.initial_values.contains_key(prop) {
                    st.initial_values.insert(prop.clone(), init_val.clone());
                }
                if !st.values.contains_key(prop) {
                    st.values.insert(prop.clone(), init_val.clone());
                }
            }
            for (prop, rules) in &form_rules_snapshot {
                st.rules.insert(prop.clone(), rules.clone());
            }
            for (prop, label, rules, item_init) in &item_meta {
                if let Some(iv) = item_init {
                    if !st.initial_values.contains_key(prop) {
                        st.initial_values.insert(prop.clone(), iv.clone());
                    }
                    if !st.values.contains_key(prop) {
                        st.values.insert(prop.clone(), iv.clone());
                    }
                } else {
                    st.initial_values.entry(prop.clone()).or_default();
                }
                st.labels.insert(prop.clone(), label.clone());
                if !rules.is_empty() {
                    st.rules.insert(prop.clone(), rules.clone());
                }
            }
        });

        let state_snap = store.get::<FormState>(scope, &form_key).unwrap_or_default();

        // Compute uniform auto label width across direct non-top FormItems.
        let resolved_label_width = match self.label_width {
            FormLabelWidth::Px(px) => px,
            FormLabelWidth::Auto => {
                if self.inline {
                    0.0
                } else {
                    compute_auto_label_width(
                        &self.entries,
                        self.label_position,
                        &self.label_suffix,
                        self.hide_required_asterisk,
                        &self.rules,
                        eff_size,
                        theme,
                    )
                }
            }
        };

        let margin_bottom = form_item_margin_bottom(eff_size);
        let mut root = if self.inline {
            row()
                .flex_wrap()
                .gaps(margin_bottom, FORM_INLINE_ITEM_GAP)
                .items_start()
                .w_full()
                .min_w(0.0)
        } else {
            col().w_full().min_w(0.0)
        };
        root = root.key(form_key.clone());
        if let Some(max_w) = self.max_width {
            root = root.max_w(max_w);
        }

        let mut item_idx = 0usize;
        for entry in self.entries {
            match entry {
                FormEntry::Item(item) => {
                    let item_key = item
                        .key
                        .clone()
                        .unwrap_or_else(|| format!("{form_key}/item-{item_idx}"));
                    item_idx += 1;
                    let form_item_rules = item
                        .prop
                        .as_deref()
                        .and_then(|p| self.rules.get(p));
                    let ctx_info = InheritedFormCtx {
                        form_key: &form_key,
                        item_key: &item_key,
                        label_position: self.label_position,
                        label_width: resolved_label_width,
                        label_suffix: &self.label_suffix,
                        inline: self.inline,
                        inline_message: self.inline_message,
                        show_message: self.show_message,
                        status_icon: self.status_icon,
                        hide_required_asterisk: self.hide_required_asterisk,
                        require_asterisk_position: self.require_asterisk_position,
                        form_size: eff_size,
                        form_rules: form_item_rules,
                        state: &state_snap,
                    };
                    root = root.child(item.build_with_inherited(&form_cx, &ctx_info));
                }
                FormEntry::Element(el_node) => {
                    root = root.child(el_node);
                }
            }
        }

        self.parts.apply_part(FormPart::Root, root, theme)
    }
}

struct InheritedFormCtx<'a> {
    form_key: &'a str,
    item_key: &'a str,
    label_position: FormLabelPosition,
    label_width: f32,
    label_suffix: &'a str,
    inline: bool,
    inline_message: bool,
    show_message: bool,
    status_icon: bool,
    hide_required_asterisk: bool,
    require_asterisk_position: FormAsteriskPosition,
    form_size: ComponentSize,
    form_rules: Option<&'a Vec<FormRule>>,
    state: &'a FormState,
}

/// Element Plus `FormItem` builder (`<el-form-item>`).
pub struct FormItem {
    key: Option<String>,
    label: Option<String>,
    prop: Option<String>,
    label_position: Option<FormLabelPosition>,
    label_width: Option<FormLabelWidth>,
    required: Option<bool>,
    rules: Vec<FormRule>,
    initial_value: Option<String>,
    error: Option<String>,
    validate_status: Option<ValidateStatus>,
    inline_message: Option<bool>,
    show_message: Option<bool>,
    status_icon: Option<bool>,
    size: Option<ComponentSize>,
    disabled: bool,
    is_group: bool,
    content: FormItemContent,
    parts: PartModifiers<FormItemPart>,
}

impl Default for FormItem {
    fn default() -> Self {
        Self::new()
    }
}

impl FormItem {
    /// Creates an unlabeled [`FormItem`] (for action button rows or custom fields).
    pub fn new() -> Self {
        Self {
            key: None,
            label: None,
            prop: None,
            label_position: None,
            label_width: None,
            required: None,
            rules: Vec::new(),
            initial_value: None,
            error: None,
            validate_status: None,
            inline_message: None,
            show_message: None,
            status_icon: None,
            size: None,
            disabled: false,
            is_group: false,
            content: FormItemContent::None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a [`FormItem`] with the given label text.
    pub fn labeled(label: impl Into<String>) -> Self {
        Self::new().label(label)
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Binds this item to a [`FormState`] property key for validation and reset.
    pub fn prop(mut self, prop: impl Into<String>) -> Self {
        self.prop = Some(prop.into());
        self
    }

    /// Overrides the enclosing form's [`FormLabelPosition`] for this item.
    pub fn label_position(mut self, pos: FormLabelPosition) -> Self {
        self.label_position = Some(pos);
        self
    }

    /// Overrides the enclosing form's label width in logical pixels.
    pub fn label_width(mut self, width: f32) -> Self {
        self.label_width = Some(FormLabelWidth::Px(width.max(0.0)));
        self
    }

    /// Uses automatic label width for this item.
    pub fn label_width_auto(mut self) -> Self {
        self.label_width = Some(FormLabelWidth::Auto);
        self
    }

    /// Explicitly sets whether the required asterisk (`*`) is shown (inferred from rules if unset).
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Replaces item-level validation rules.
    pub fn rules(mut self, rules: Vec<FormRule>) -> Self {
        self.rules = rules;
        self
    }

    /// Appends a single item-level validation rule.
    pub fn rule(mut self, rule: FormRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Seeds the initial value for this item's `prop` when first mounted.
    pub fn initial_value(mut self, value: impl Into<String>) -> Self {
        self.initial_value = Some(value.into());
        self
    }

    /// Explicitly sets a validation error message, switching status to [`ValidateStatus::Error`].
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Explicitly sets the item's [`ValidateStatus`].
    pub fn validate_status(mut self, status: ValidateStatus) -> Self {
        self.validate_status = Some(status);
        self
    }

    /// Overrides whether the error message displays inline beside the control.
    pub fn inline_message(mut self, inline: bool) -> Self {
        self.inline_message = Some(inline);
        self
    }

    /// Overrides whether validation error messages are shown.
    pub fn show_message(mut self, show: bool) -> Self {
        self.show_message = Some(show);
        self
    }

    /// Overrides whether the trailing validation status icon is displayed.
    pub fn status_icon(mut self, show: bool) -> Self {
        self.status_icon = Some(show);
        self
    }

    /// Overrides the inherited [`ComponentSize`] for this item and its child subtree.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables this item and its child subtree via [`UiCtx::with_field_context`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marks this item as an accessibility group (`role="group"`).
    pub fn group(mut self, is_group: bool) -> Self {
        self.is_group = is_group;
        self
    }

    /// Sets a pre-built child element.
    pub fn child(mut self, el: El) -> Self {
        self.content = FormItemContent::Element(el);
        self
    }

    /// Sets a lazily built child element receiving the item's derived [`UiCtx`] with propagated
    /// `size`, `disabled`, and `status` [`FieldScope`].
    pub fn child_fn(mut self, f: impl FnOnce(&UiCtx) -> El + 'static) -> Self {
        self.content = FormItemContent::Builder(Box::new(f));
        self
    }

    /// Sets multiple lazily built child elements receiving the item's derived [`UiCtx`].
    pub fn children_fn(mut self, f: impl FnOnce(&UiCtx) -> Vec<El> + 'static) -> Self {
        self.content = FormItemContent::MultiBuilder(Box::new(f));
        self
    }

    /// Transforms a rendered [`FormItemPart`] element.
    pub fn map_part(
        mut self,
        part: FormItemPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Transforms the root form item element.
    pub fn map_root(self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.map_part(FormItemPart::Root, f)
    }

    /// Builds a standalone [`FormItem`] using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let fallback_key = self
            .key
            .clone()
            .or_else(|| self.prop.clone().map(|p| format!("ep-form-item-{p}")))
            .unwrap_or_else(|| String::from("ep-form-item"));
        let empty_state = FormState::default();
        let eff_size = self.size.or_else(|| cx.field_size()).unwrap_or(theme.component_size);
        let ctx_info = InheritedFormCtx {
            form_key: "",
            item_key: &fallback_key,
            label_position: FormLabelPosition::Right,
            label_width: match self.label_width {
                Some(FormLabelWidth::Px(px)) => px,
                _ => 0.0,
            },
            label_suffix: "",
            inline: false,
            inline_message: false,
            show_message: true,
            status_icon: false,
            hide_required_asterisk: false,
            require_asterisk_position: FormAsteriskPosition::Left,
            form_size: eff_size,
            form_rules: None,
            state: &empty_state,
        };
        self.build_with_inherited(cx, &ctx_info)
    }

    fn build_with_inherited(self, cx: &UiCtx, parent: &InheritedFormCtx<'_>) -> El {
        let theme = cx.theme();
        let key = self.key.unwrap_or_else(|| parent.item_key.to_owned());
        let label_pos = self.label_position.unwrap_or(parent.label_position);
        let eff_size = self.size.unwrap_or(parent.form_size);
        let eff_inline_msg = self.inline_message.unwrap_or(parent.inline_message);
        let eff_show_msg = self.show_message.unwrap_or(parent.show_message);
        let eff_status_icon = self.status_icon.unwrap_or(parent.status_icon);

        let merged_rules = merge_rules(parent.form_rules, &self.rules);
        let is_required = self
            .required
            .unwrap_or_else(|| merged_rules.iter().any(FormRule::is_required));

        // Resolve error message & validation status.
        let store_err = if !parent.form_key.is_empty() {
            self.prop
                .as_deref()
                .and_then(|p| parent.state.error(p))
                .map(str::to_owned)
        } else {
            None
        };
        let eff_error = self.error.or(store_err);
        let eff_status = if let Some(st) = self.validate_status {
            st
        } else if eff_error.is_some() {
            ValidateStatus::Error
        } else if !parent.form_key.is_empty()
            && let Some(prop) = self.prop.as_deref()
        {
            parent.state.status(prop)
        } else {
            cx.field_status().unwrap_or(ValidateStatus::None)
        };

        let item_cx = cx.with_field_context(FieldScope {
            status: (eff_status != ValidateStatus::None).then_some(eff_status),
            disabled: self.disabled,
            size: self.size,
        });

        // Resolve label width.
        let eff_label_width = match self.label_width {
            Some(FormLabelWidth::Px(px)) => px,
            Some(FormLabelWidth::Auto) => {
                if label_pos == FormLabelPosition::Top || parent.inline {
                    0.0
                } else {
                    parent.label_width
                }
            }
            None => {
                if label_pos == FormLabelPosition::Top || parent.inline {
                    0.0
                } else {
                    parent.label_width
                }
            }
        };

        let line_h = theme.size_height(eff_size);
        let label_font = theme.size_font(eff_size);
        let margin_bottom = form_item_margin_bottom(eff_size);
        let err_pt = form_item_error_pt(eff_size);
        let label_text = self.label.as_deref().filter(|l| !l.is_empty());
        let has_label = label_text.is_some();

        // Build label element.
        let label_el = label_text.map(|lbl| {
            let full_text = if parent.label_suffix.is_empty() {
                lbl.to_owned()
            } else {
                format!("{lbl}{}", parent.label_suffix)
            };
            let show_asterisk = is_required && !parent.hide_required_asterisk;
            let asterisk_el = || {
                text("*")
                    .font(label_font)
                    .color(theme.danger.base)
                    .shrink_by(0.0)
            };

            let mut lbl_row = row().key(format!("{key}/label")).center_y();
            if show_asterisk && parent.require_asterisk_position == FormAsteriskPosition::Left {
                lbl_row = lbl_row
                    .child(asterisk_el())
                    .child(el().w(FORM_ITEM_ASTERISK_GAP).shrink_by(0.0));
            }
            lbl_row = lbl_row.child(
                text(full_text)
                    .font(label_font)
                    .color(theme.text_color_regular)
                    .min_w(0.0),
            );
            if show_asterisk && parent.require_asterisk_position == FormAsteriskPosition::Right {
                lbl_row = lbl_row
                    .child(el().w(FORM_ITEM_ASTERISK_GAP).shrink_by(0.0))
                    .child(asterisk_el());
            }

            lbl_row = if label_pos == FormLabelPosition::Top {
                let top_lh = form_item_label_top_line_height(eff_size);
                let top_mb = form_item_label_top_mb(eff_size);
                lbl_row
                    .w_fit()
                    .min_h(top_lh)
                    .pb(top_mb)
                    .justify_start()
            } else {
                let mut l = lbl_row
                    .h(line_h)
                    .pr(FORM_ITEM_LABEL_PADDING_RIGHT)
                    .shrink_by(0.0);
                l = match label_pos {
                    FormLabelPosition::Left => l.justify_start(),
                    FormLabelPosition::Right => l.justify_end(),
                    FormLabelPosition::Top => l.justify_start(),
                };
                if eff_label_width > 0.0 {
                    l = l.w(eff_label_width);
                } else {
                    l = l.w_fit();
                }
                l
            };

            self.parts.apply_part(FormItemPart::Label, lbl_row, theme)
        });

        // Build content control row.
        let mut control_row = row()
            .key(format!("{key}/controls"))
            .flex_wrap()
            .center_y()
            .gap(8.0)
            .min_w(0.0);
        control_row = if parent.inline {
            control_row.w_fit()
        } else {
            control_row.w_full()
        };

        let mut inner_control = match self.content {
            FormItemContent::None => None,
            FormItemContent::Element(el_node) => Some(el_node),
            FormItemContent::Builder(f) => Some(f(&item_cx)),
            FormItemContent::MultiBuilder(f) => {
                let mut children_row = row()
                    .flex_wrap()
                    .center_y()
                    .gap(8.0)
                    .min_w(0.0);
                children_row = if parent.inline {
                    children_row.w_fit()
                } else {
                    children_row.grow(1.0)
                };
                for c in f(&item_cx) {
                    children_row = children_row.child(c);
                }
                Some(children_row)
            }
        };

        if let Some(ctrl) = inner_control.take() {
            control_row = control_row.child(if parent.inline {
                ctrl
            } else {
                ctrl.grow(1.0).min_w(0.0)
            });
        }

        if eff_status_icon
            && let Some(status_icon_el) = build_status_icon(&key, eff_status, &item_cx)
        {
            control_row = control_row.child(status_icon_el);
        }

        let show_err_text = eff_show_msg && eff_error.as_deref().is_some_and(|e| !e.is_empty());
        let err_el = show_err_text.then(|| {
            let msg = eff_error.clone().unwrap_or_default();
            let err_style = theme.font_extra_small().lh(FORM_ITEM_ERROR_LINE_HEIGHT);
            let mut node = el()
                .key(format!("{key}/error"))
                .role("alert")
                .min_w(0.0)
                .child(
                    text(msg)
                        .font(err_style)
                        .color(theme.danger.base)
                        .wrap()
                        .min_w(0.0),
                );
            node = if eff_inline_msg {
                node.pl(FORM_ITEM_ERROR_INLINE_GAP).shrink_by(0.0)
            } else {
                node.w_full().pt(err_pt)
            };
            self.parts.apply_part(FormItemPart::Error, node, theme)
        });

        let content_el = if eff_inline_msg {
            let mut c = row()
                .key(format!("{key}/content"))
                .min_h(line_h)
                .min_w(0.0)
                .flex_wrap()
                .center_y()
                .child(control_row);
            c = if parent.inline { c.w_fit() } else { c.grow(1.0) };
            if let Some(e) = err_el {
                c = c.child(e);
            }
            self.parts.apply_part(FormItemPart::Content, c, theme)
        } else {
            let mut c = col()
                .key(format!("{key}/content"))
                .min_w(0.0)
                .child(control_row);
            c = if parent.inline { c.w_fit() } else { c.grow(1.0) };
            if let Some(e) = err_el {
                c = c.child(e);
            }
            self.parts.apply_part(FormItemPart::Content, c, theme)
        };

        let mut root = if label_pos == FormLabelPosition::Top {
            let mut c = col().key(key.clone()).min_w(0.0);
            c = if parent.inline { c.w_fit() } else { c.w_full() };
            if let Some(l) = label_el {
                c = c.child(l);
            }
            c.child(content_el)
        } else {
            let mut r = row().key(key.clone()).items_start().min_w(0.0);
            r = if parent.inline { r.w_fit() } else { r.w_full() };
            if let Some(l) = label_el {
                r = r.child(l);
            } else if !has_label && !parent.inline && eff_label_width > 0.0 {
                // Element Plus aligns unlabeled action rows under the input column.
                r = r.child(el().w(eff_label_width).shrink_by(0.0));
            }
            r.child(content_el)
        };

        if !parent.inline {
            let reserved_pb = if show_err_text && !eff_inline_msg {
                (margin_bottom - err_pt - FORM_ITEM_ERROR_LINE_HEIGHT).max(2.0)
            } else {
                margin_bottom
            };
            root = root.pb(reserved_pb);
        }

        if self.is_group {
            root = root.role("group");
            if let Some(ref lbl) = self.label {
                root = root.label(lbl.clone());
            }
        }

        self.parts.apply_part(FormItemPart::Root, root, theme)
    }
}

fn form_item_margin_bottom(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 22.0,
        ComponentSize::Default | ComponentSize::Small => 18.0,
    }
}

fn form_item_error_pt(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 4.0,
        ComponentSize::Default | ComponentSize::Small => 2.0,
    }
}

fn form_item_label_top_line_height(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large | ComponentSize::Default => 22.0,
        ComponentSize::Small => 20.0,
    }
}

fn form_item_label_top_mb(size: ComponentSize) -> f32 {
    match size {
        ComponentSize::Large => 12.0,
        ComponentSize::Default => 8.0,
        ComponentSize::Small => 4.0,
    }
}

fn merge_rules(form_rules: Option<&Vec<FormRule>>, item_rules: &[FormRule]) -> Vec<FormRule> {
    match form_rules {
        Some(fr) if !fr.is_empty() && !item_rules.is_empty() => {
            let mut merged = Vec::with_capacity(fr.len() + item_rules.len());
            merged.extend(fr.iter().cloned());
            merged.extend(item_rules.iter().cloned());
            merged
        }
        Some(fr) if !fr.is_empty() => fr.clone(),
        _ => item_rules.to_vec(),
    }
}

fn build_status_icon(key: &str, status: ValidateStatus, cx: &UiCtx) -> Option<El> {
    let theme = cx.theme();
    let (icon, color, spin) = match status {
        ValidateStatus::None => return None,
        ValidateStatus::Success => (&CIRCLE_CHECK, theme.success.base, false),
        ValidateStatus::Error => (&CIRCLE_CLOSE, theme.danger.base, false),
        ValidateStatus::Warning => (&WARNING, theme.warning.base, false),
        ValidateStatus::Validating => (&LOADING, theme.info.base, true),
    };
    Some(
        el().key(format!("{key}/status-icon"))
            .shrink_by(0.0)
            .child(
                ElIcon::new(IconSource::from(icon))
                    .size(FORM_ITEM_STATUS_ICON_SIZE)
                    .color(color)
                    .spin(spin)
                    .build(cx),
            ),
    )
}

fn estimate_label_px(text: &str, font_size: f32) -> f32 {
    let mut width = 0.0;
    for ch in text.chars() {
        width += if ch.is_ascii() {
            font_size * 0.56
        } else {
            font_size * 1.02
        };
    }
    width
}

fn compute_auto_label_width(
    entries: &[FormEntry],
    form_label_pos: FormLabelPosition,
    suffix: &str,
    hide_asterisk: bool,
    form_rules: &BTreeMap<String, Vec<FormRule>>,
    eff_size: ComponentSize,
    theme: &ElTheme,
) -> f32 {
    let font_size = theme.size_font(eff_size).size;
    let mut max_w = 0.0f32;
    for entry in entries {
        let FormEntry::Item(item) = entry else {
            continue;
        };
        let pos = item.label_position.unwrap_or(form_label_pos);
        if pos == FormLabelPosition::Top {
            continue;
        }
        let Some(ref lbl) = item.label else {
            continue;
        };
        if lbl.is_empty() {
            continue;
        }
        let merged_required = item.required.unwrap_or_else(|| {
            item.rules.iter().any(FormRule::is_required)
                || item
                    .prop
                    .as_deref()
                    .and_then(|p| form_rules.get(p))
                    .is_some_and(|rs| rs.iter().any(FormRule::is_required))
        });
        let mut w = estimate_label_px(lbl, font_size) + estimate_label_px(suffix, font_size);
        if merged_required && !hide_asterisk {
            w += estimate_label_px("*", font_size) + FORM_ITEM_ASTERISK_GAP;
        }
        w += FORM_ITEM_LABEL_PADDING_RIGHT + 4.0;
        max_w = max_w.max(w.ceil());
    }
    max_w
}

/// Optional helper attaching an error-clearing handler to a [`FormState`] prop inside `store`.
pub fn clear_field_error_handler(store: WidgetStore, scope: String, form_key: String, prop: String) -> TxHandler {
    TxHandler::any(move |_| {
        store.update_in_place(&scope, &form_key, FormState::default, |st| {
            st.errors.remove(&prop);
            st.statuses.remove(&prop);
        });
    })
}

// ---------------------------------------------------------------------------
// Zero-dependency Thompson-NFA pattern matcher for `FormRule::Pattern`.
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
enum RegexAst {
    Empty,
    Literal(char),
    Any,
    Class { negated: bool, items: Vec<ClassItem> },
    AnchorStart,
    AnchorEnd,
    Seq(Vec<RegexAst>),
    Alt(Vec<RegexAst>),
    Repeat { inner: Box<RegexAst>, min: usize, max: Option<usize> },
}

#[derive(Clone, Debug)]
enum ClassItem {
    Single(char),
    Range(char, char),
    Digit,
    NotDigit,
    Word,
    NotWord,
    Space,
    NotSpace,
}

impl ClassItem {
    fn matches(&self, ch: char) -> bool {
        match *self {
            Self::Single(c) => ch == c,
            Self::Range(a, b) => ch >= a && ch <= b,
            Self::Digit => ch.is_ascii_digit(),
            Self::NotDigit => !ch.is_ascii_digit(),
            Self::Word => ch.is_ascii_alphanumeric() || ch == '_',
            Self::NotWord => !(ch.is_ascii_alphanumeric() || ch == '_'),
            Self::Space => ch.is_whitespace(),
            Self::NotSpace => !ch.is_whitespace(),
        }
    }
}

struct RegexParser {
    chars: Vec<char>,
    pos: usize,
}

impl RegexParser {
    fn new(pattern: &str) -> Self {
        Self {
            chars: pattern.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        Some(ch)
    }

    fn parse_alt(&mut self) -> Result<RegexAst, String> {
        let mut branches = vec![self.parse_seq()?];
        while self.peek() == Some('|') {
            self.next();
            branches.push(self.parse_seq()?);
        }
        if branches.len() == 1 {
            Ok(branches.pop().unwrap_or(RegexAst::Empty))
        } else {
            Ok(RegexAst::Alt(branches))
        }
    }

    fn parse_seq(&mut self) -> Result<RegexAst, String> {
        let mut items = Vec::new();
        while let Some(ch) = self.peek() {
            if ch == ')' || ch == '|' {
                break;
            }
            let atom = self.parse_atom()?;
            let quantified = self.parse_quantifier(atom)?;
            items.push(quantified);
        }
        match items.len() {
            0 => Ok(RegexAst::Empty),
            1 => Ok(items.pop().unwrap_or(RegexAst::Empty)),
            _ => Ok(RegexAst::Seq(items)),
        }
    }

    fn parse_atom(&mut self) -> Result<RegexAst, String> {
        match self.next() {
            Some('^') => Ok(RegexAst::AnchorStart),
            Some('$') => Ok(RegexAst::AnchorEnd),
            Some('.') => Ok(RegexAst::Any),
            Some('(') => {
                // Ignore non-capturing prefix `(?:` cleanly.
                if self.peek() == Some('?') && self.chars.get(self.pos + 1) == Some(&':') {
                    self.pos += 2;
                }
                let inner = self.parse_alt()?;
                if self.next() != Some(')') {
                    return Err(String::from("unclosed '(' in pattern"));
                }
                Ok(inner)
            }
            Some('[') => self.parse_class(),
            Some('\\') => {
                let esc = self.next().ok_or_else(|| String::from("trailing '\\' in pattern"))?;
                Ok(match esc {
                    'd' => RegexAst::Class { negated: false, items: vec![ClassItem::Digit] },
                    'D' => RegexAst::Class { negated: false, items: vec![ClassItem::NotDigit] },
                    'w' => RegexAst::Class { negated: false, items: vec![ClassItem::Word] },
                    'W' => RegexAst::Class { negated: false, items: vec![ClassItem::NotWord] },
                    's' => RegexAst::Class { negated: false, items: vec![ClassItem::Space] },
                    'S' => RegexAst::Class { negated: false, items: vec![ClassItem::NotSpace] },
                    'n' => RegexAst::Literal('\n'),
                    'r' => RegexAst::Literal('\r'),
                    't' => RegexAst::Literal('\t'),
                    other => RegexAst::Literal(other),
                })
            }
            Some('*' | '+' | '?') => Err(String::from("dangling quantifier in pattern")),
            Some(ch) => Ok(RegexAst::Literal(ch)),
            None => Ok(RegexAst::Empty),
        }
    }

    fn parse_class(&mut self) -> Result<RegexAst, String> {
        let negated = if self.peek() == Some('^') {
            self.next();
            true
        } else {
            false
        };
        let mut items = Vec::new();
        let mut first = true;
        while let Some(ch) = self.next() {
            if ch == ']' && !first {
                return Ok(RegexAst::Class { negated, items });
            }
            first = false;
            if ch == '\\' {
                let esc = self.next().ok_or_else(|| String::from("trailing '\\' in class"))?;
                items.push(match esc {
                    'd' => ClassItem::Digit,
                    'D' => ClassItem::NotDigit,
                    'w' => ClassItem::Word,
                    'W' => ClassItem::NotWord,
                    's' => ClassItem::Space,
                    'S' => ClassItem::NotSpace,
                    'n' => ClassItem::Single('\n'),
                    'r' => ClassItem::Single('\r'),
                    't' => ClassItem::Single('\t'),
                    other => ClassItem::Single(other),
                });
                continue;
            }
            if self.peek() == Some('-') && self.chars.get(self.pos + 1).is_some_and(|&c| c != ']') {
                self.next();
                let end = self.next().ok_or_else(|| String::from("incomplete range in class"))?;
                let end_ch = if end == '\\' {
                    self.next().ok_or_else(|| String::from("trailing '\\' in range"))?
                } else {
                    end
                };
                if ch <= end_ch {
                    items.push(ClassItem::Range(ch, end_ch));
                } else {
                    items.push(ClassItem::Single(ch));
                    items.push(ClassItem::Single('-'));
                    items.push(ClassItem::Single(end_ch));
                }
            } else {
                items.push(ClassItem::Single(ch));
            }
        }
        Err(String::from("unclosed '[' in pattern"))
    }

    fn parse_quantifier(&mut self, atom: RegexAst) -> Result<RegexAst, String> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.next();
                (0, None)
            }
            Some('+') => {
                self.next();
                (1, None)
            }
            Some('?') => {
                self.next();
                (0, Some(1))
            }
            Some('{') => {
                let saved = self.pos;
                self.next();
                let Some(min_n) = self.read_usize() else {
                    self.pos = saved;
                    return Ok(atom);
                };
                let max_n = if self.peek() == Some(',') {
                    self.next();
                    if self.peek() == Some('}') {
                        None
                    } else {
                        match self.read_usize() {
                            Some(m) => Some(m),
                            None => {
                                self.pos = saved;
                                return Ok(atom);
                            }
                        }
                    }
                } else {
                    Some(min_n)
                };
                if self.peek() == Some('}') {
                    self.next();
                    if min_n > MAX_QUANTIFIER_REPEAT || max_n.is_some_and(|m| m > MAX_QUANTIFIER_REPEAT) {
                        return Err(String::from("quantifier exceeds limit"));
                    }
                    if max_n.is_some_and(|m| m < min_n) {
                        return Err(String::from("invalid quantifier bounds"));
                    }
                    (min_n, max_n)
                } else {
                    self.pos = saved;
                    return Ok(atom);
                }
            }
            _ => return Ok(atom),
        };
        Ok(RegexAst::Repeat {
            inner: Box::new(atom),
            min,
            max,
        })
    }

    fn read_usize(&mut self) -> Option<usize> {
        let start = self.pos;
        let mut val = 0usize;
        while let Some(ch) = self.peek() {
            if let Some(d) = ch.to_digit(10) {
                val = val.checked_mul(10)?.checked_add(d as usize)?;
                self.next();
            } else {
                break;
            }
        }
        (self.pos > start).then_some(val)
    }
}

#[derive(Clone, Debug)]
enum NfaState {
    Match,
    Split(usize, usize),
    Jump(usize),
    Literal(char, usize),
    Any(usize),
    Class {
        negated: bool,
        items: Vec<ClassItem>,
        next: usize,
    },
    AnchorStart(usize),
    AnchorEnd(usize),
}

struct NfaBuilder {
    states: Vec<NfaState>,
}

impl NfaBuilder {
    fn new() -> Self {
        Self { states: Vec::new() }
    }

    fn push(&mut self, st: NfaState) -> Result<usize, String> {
        if self.states.len() >= MAX_PATTERN_STATES {
            return Err(String::from("pattern is too complex"));
        }
        let id = self.states.len();
        self.states.push(st);
        Ok(id)
    }

    fn compile(&mut self, ast: &RegexAst, after: usize) -> Result<usize, String> {
        match ast {
            RegexAst::Empty => Ok(after),
            RegexAst::Literal(c) => self.push(NfaState::Literal(*c, after)),
            RegexAst::Any => self.push(NfaState::Any(after)),
            RegexAst::Class { negated, items } => self.push(NfaState::Class {
                negated: *negated,
                items: items.clone(),
                next: after,
            }),
            RegexAst::AnchorStart => self.push(NfaState::AnchorStart(after)),
            RegexAst::AnchorEnd => self.push(NfaState::AnchorEnd(after)),
            RegexAst::Seq(parts) => {
                let mut cur = after;
                for part in parts.iter().rev() {
                    cur = self.compile(part, cur)?;
                }
                Ok(cur)
            }
            RegexAst::Alt(branches) => {
                let mut cur = self.compile(branches.last().unwrap_or(&RegexAst::Empty), after)?;
                for b in branches.iter().rev().skip(1) {
                    let branch_start = self.compile(b, after)?;
                    cur = self.push(NfaState::Split(branch_start, cur))?;
                }
                Ok(cur)
            }
            RegexAst::Repeat { inner, min, max } => {
                let mut tail = match max {
                    None => {
                        let split = self.push(NfaState::Jump(after))?;
                        let body = self.compile(inner, split)?;
                        self.states[split] = NfaState::Split(body, after);
                        split
                    }
                    Some(max_n) => {
                        let opt_count = max_n.saturating_sub(*min);
                        let mut cur = after;
                        for _ in 0..opt_count {
                            let body = self.compile(inner, cur)?;
                            cur = self.push(NfaState::Split(body, cur))?;
                        }
                        cur
                    }
                };
                for _ in 0..*min {
                    tail = self.compile(inner, tail)?;
                }
                Ok(tail)
            }
        }
    }
}

fn epsilon_closure(
    states: &[NfaState],
    initial: &[usize],
    pos: usize,
    total_len: usize,
) -> Vec<usize> {
    let mut visited = vec![false; states.len()];
    let mut stack = initial.to_vec();
    let mut out = Vec::new();
    while let Some(id) = stack.pop() {
        if id >= states.len() || visited[id] {
            continue;
        }
        visited[id] = true;
        match states[id] {
            NfaState::Split(a, b) => {
                stack.push(a);
                stack.push(b);
            }
            NfaState::Jump(next) => stack.push(next),
            NfaState::AnchorStart(next) => {
                if pos == 0 {
                    stack.push(next);
                }
            }
            NfaState::AnchorEnd(next) => {
                if pos == total_len {
                    stack.push(next);
                }
            }
            _ => out.push(id),
        }
    }
    out
}

/// Evaluates `pattern` against `text` with unanchored search semantics (use `^...$` for full match).
fn pattern_matches(pattern: &str, input: &str) -> Result<bool, String> {
    let mut parser = RegexParser::new(pattern);
    let ast = parser.parse_alt()?;
    if parser.pos != parser.chars.len() {
        return Err(String::from("unexpected ')' in pattern"));
    }
    let mut builder = NfaBuilder::new();
    let match_id = builder.push(NfaState::Match)?;
    let start_id = builder.compile(&ast, match_id)?;
    let states = &builder.states;

    let chars: Vec<char> = input.chars().collect();
    let total = chars.len();
    for start_pos in 0..=total {
        let mut active = epsilon_closure(states, &[start_id], start_pos, total);
        if active.iter().any(|&id| matches!(states[id], NfaState::Match)) {
            return Ok(true);
        }
        for (offset, &ch) in chars[start_pos..].iter().enumerate() {
            let mut next_seeds = Vec::new();
            for &id in &active {
                match &states[id] {
                    NfaState::Literal(expected, next) if ch == *expected => next_seeds.push(*next),
                    NfaState::Any(next) if ch != '\n' => next_seeds.push(*next),
                    NfaState::Class { negated, items, next } => {
                        let hit = items.iter().any(|item| item.matches(ch));
                        if hit != *negated {
                            next_seeds.push(*next);
                        }
                    }
                    _ => {}
                }
            }
            if next_seeds.is_empty() {
                break;
            }
            active = epsilon_closure(states, &next_seeds, start_pos + offset + 1, total);
            if active.iter().any(|&id| matches!(states[id], NfaState::Match)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::basic::Button;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    #[test]
    fn form_rules_validate_all_variants_and_lazy_locale_copy() {
        let en = ElLocale::en_us().form;
        let zh = ElLocale::zh_cn().form;

        let req = FormRule::required();
        assert!(req.is_required());
        assert_eq!(req.validate("   ", "Username", &en), Err(en.format_required("Username")));
        assert_eq!(req.validate("", "用户名", &zh), Err(zh.format_required("用户名")));
        assert_eq!(req.validate("ok", "Username", &en), Ok(()));

        let min = FormRule::min_len_msg(3, "min 3");
        assert_eq!(min.validate("", "Name", &en), Ok(()));
        assert_eq!(min.validate("ab", "Name", &en), Err(String::from("min 3")));
        assert_eq!(min.validate("你好呀", "Name", &en), Ok(()));

        let max = FormRule::max_len(4);
        assert_eq!(max.validate("abcd", "Code", &en), Ok(()));
        assert!(max.validate("abcde", "Code", &en).is_err());

        let range = FormRule::range_msg(18.0, 65.0, "18..65");
        assert_eq!(range.validate("", "Age", &en), Ok(()));
        assert_eq!(range.validate("17", "Age", &en), Err(String::from("18..65")));
        assert_eq!(range.validate("30", "Age", &en), Ok(()));
        assert_eq!(range.validate("abc", "Age", &en), Err(String::from("18..65")));

        let email = FormRule::pattern_msg(r"^[^@\s]+@[^@\s]+\.[^@\s]+$", "bad email");
        assert_eq!(email.validate("user@example.com", "Email", &en), Ok(()));
        assert_eq!(email.validate("not-an-email", "Email", &en), Err(String::from("bad email")));

        let num = FormRule::pattern(r"^-?\d+(\.\d+)?$");
        assert_eq!(num.validate("-42.5", "Amount", &en), Ok(()));
        assert!(num.validate("42x", "Amount", &en).is_err());

        let custom = FormRule::custom(|v| {
            if v == "secret" {
                Ok(())
            } else {
                Err(String::from("wrong secret"))
            }
        });
        assert_eq!(custom.validate("nope", "Token", &en), Err(String::from("wrong secret")));
        assert_eq!(custom.validate("secret", "Token", &en), Ok(()));
    }

    #[test]
    fn form_state_validate_clear_and_reset_round_trip() {
        let locale = ElLocale::en_us().form;
        let mut st = FormState::new().with_initial("name", "Hello");
        st.set_label("name", "Activity name");
        st.set_rules(
            "name",
            vec![FormRule::required(), FormRule::min_len(3), FormRule::max_len(5)],
        );

        assert!(st.validate(&locale));
        assert_eq!(st.status("name"), ValidateStatus::Success);

        st.set_value("name", "Hi");
        assert!(!st.validate(&locale));
        assert_eq!(st.status("name"), ValidateStatus::Error);
        assert!(st.error("name").is_some());

        st.clear_validate(&["name"]);
        assert_eq!(st.status("name"), ValidateStatus::None);
        assert!(st.error("name").is_none());

        st.set_value("name", "");
        assert!(!st.validate(&locale));
        st.reset();
        assert_eq!(st.value("name"), "Hello");
        assert_eq!(st.status("name"), ValidateStatus::None);
        assert!(st.is_valid());
    }

    #[test]
    fn form_propagates_field_scope_size_disabled_and_validates_in_store() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                let loc = cx.locale().form.clone();
                let store_r = store.clone();
                let scope_r = scope.clone();

                let f = Form::new()
                    .key("demo-form")
                    .label_position(FormLabelPosition::Right)
                    .size(ComponentSize::Large)
                    .status_icon(true)
                    .item(
                        FormItem::labeled("Name")
                            .key("item-name")
                            .prop("name")
                            .rule(FormRule::required())
                            .child_fn(|item_cx| {
                                Button::new("FieldBtn")
                                    .key("field-btn")
                                    .build(item_cx)
                            }),
                    )
                    .item(
                        FormItem::new().key("item-actions").children_fn(move |item_cx| {
                            let s1 = store.clone();
                            let sc1 = scope.clone();
                            let l1 = loc.clone();
                            let s2 = store_r.clone();
                            let sc2 = scope_r.clone();
                            vec![
                                Button::new("Submit")
                                    .key("submit-btn")
                                    .primary()
                                    .on_press_any(move |_| {
                                        FormState::validate_in_store(&s1, &sc1, "demo-form", &l1);
                                    })
                                    .build(item_cx),
                                Button::new("Reset")
                                    .key("reset-btn")
                                    .on_press_any(move |_| {
                                        FormState::reset_in_store(&s2, &sc2, "demo-form");
                                    })
                                    .build(item_cx),
                            ]
                        }),
                    )
                    .build(cx);
                col().w(480.0).padding(16.0).child(f)
            },
            (560.0, 320.0),
        );

        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        let btn_rect = h.presented("field-btn").expect("field button mounted").0;
        assert!(
            (btn_rect[3] - 40.0).abs() < 1.5,
            "expected inherited Large (40px) height, got {}",
            btn_rect[3]
        );

        h.click_key("submit-btn");
        h.pump_until_idle(1.0 / 60.0, 20);
        let err_el = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("item-name/error"));
        assert!(err_el.is_some(), "expected validation error element after submit");
        let status_icon = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("item-name/status-icon"));
        assert!(status_icon.is_some(), "expected status icon when status_icon(true)");
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        h.click_key("reset-btn");
        h.pump_until_idle(1.0 / 60.0, 20);
        let cleared = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("item-name/error"));
        assert!(cleared.is_none(), "expected error cleared after reset");
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn form_disabled_inline_and_top_label_render_idle_and_gc_clean() {
        let mut h = RuneTestHarness::new(
            (true, 0usize),
            |(show, clicks), cx| {
                if !*show {
                    return el();
                }
                let inline_form = Form::new()
                    .key("inline-f")
                    .inline(true)
                    .label_position(FormLabelPosition::Top)
                    .disabled(true)
                    .item(
                        FormItem::labeled("Approved by")
                            .key("in-user")
                            .child_fn(|item_cx| {
                                Button::new("Pick")
                                    .key("in-btn")
                                    .on_press(|st: &mut (bool, usize)| st.1 += 1)
                                    .build(item_cx)
                            }),
                    )
                    .item(
                        FormItem::labeled("Zone")
                            .key("in-zone")
                            .label_position(FormLabelPosition::Left)
                            .child_fn(|item_cx| Button::new("Go").key("in-go").build(item_cx)),
                    )
                    .build(cx);
                let _ = clicks;
                col().w(600.0).padding(16.0).child(inline_form)
            },
            (640.0, 240.0),
        );

        h.assert_no_duplicate_keys();
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        h.click_key("in-btn");
        assert_eq!(h.state().1, 0, "expected Form::disabled to suppress inner button press");

        h.state_mut().0 = false;
        h.pump_grace_epochs(1.0 / 60.0);
        h.assert_store_gc_clean(0);
    }
}
