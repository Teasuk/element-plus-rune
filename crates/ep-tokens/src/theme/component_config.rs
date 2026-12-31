//! Pure-data global component configuration (`<el-config-provider>` defaults).
//!
//! Mirrors Element Plus `2.14.10` `ConfigProviderProps` component configuration contexts
//! (`button`, `card`, `dialog`, `link`, `message`, `table`, `emptyValues`, `valueOnClear`).
//!
//! All types in this module are pure data (`Clone`, `Debug`, `Default`, `PartialEq`) with zero
//! upward crate dependencies and zero `rune::El` values. Every field defaults to `None` so
//! nested providers compose by overriding only explicitly set fields via [`ComponentConfig::merge_from`].

/// Global card shadow policy mirroring Element Plus `CardConfigContext['shadow']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardShadowConfig {
    /// Always display card elevation shadow (`"always"`).
    Always,
    /// Display card elevation shadow on hover or focus (`"hover"`).
    Hover,
    /// Never display card elevation shadow (`"never"`).
    Never,
}

impl CardShadowConfig {
    /// Canonical Element Plus prop string (`"always"`, `"hover"`, or `"never"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hover => "hover",
            Self::Never => "never",
        }
    }
}

/// Global link semantic type mirroring Element Plus `LinkConfigContext['type']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LinkTypeConfig {
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

impl LinkTypeConfig {
    /// Canonical Element Plus prop string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Global link underline visibility mode mirroring Element Plus `LinkConfigContext['underline']`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LinkUnderlineConfig {
    /// Always display bottom underline (`"always"`).
    Always,
    /// Display bottom underline on hover (`"hover"`).
    Hover,
    /// Never display bottom underline (`"never"`).
    Never,
}

impl LinkUnderlineConfig {
    /// Canonical Element Plus prop string (`"always"`, `"hover"`, or `"never"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hover => "hover",
            Self::Never => "never",
        }
    }
}

/// Global `<el-button>` defaults (`ButtonConfigContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ButtonConfig {
    /// Insert a space between two Chinese characters when `true`.
    pub auto_insert_space: Option<bool>,
    /// Default `plain` appearance.
    pub plain: Option<bool>,
    /// Default `text` appearance.
    pub text: Option<bool>,
    /// Default `round` pill shape.
    pub round: Option<bool>,
}

impl ButtonConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn auto_insert_space(mut self, value: bool) -> Self {
        self.auto_insert_space = Some(value);
        self
    }

    pub fn plain(mut self, value: bool) -> Self {
        self.plain = Some(value);
        self
    }

    pub fn text(mut self, value: bool) -> Self {
        self.text = Some(value);
        self
    }

    pub fn round(mut self, value: bool) -> Self {
        self.round = Some(value);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.auto_insert_space.is_some() {
            self.auto_insert_space = other.auto_insert_space;
        }
        if other.plain.is_some() {
            self.plain = other.plain;
        }
        if other.text.is_some() {
            self.text = other.text;
        }
        if other.round.is_some() {
            self.round = other.round;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.auto_insert_space.is_none()
            && self.plain.is_none()
            && self.text.is_none()
            && self.round.is_none()
    }
}

/// Global `<el-card>` defaults (`CardConfigContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardConfig {
    /// Default card shadow policy (`Always`, `Hover`, or `Never`).
    pub shadow: Option<CardShadowConfig>,
}

impl CardConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shadow(mut self, shadow: CardShadowConfig) -> Self {
        self.shadow = Some(shadow);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.shadow.is_some() {
            self.shadow = other.shadow;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.shadow.is_none()
    }
}

/// Global `<el-dialog>` defaults (`DialogConfigContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DialogConfig {
    /// Default header-drag enablement.
    pub draggable: Option<bool>,
    /// Allow draggable dialogs to overflow viewport bounds.
    pub overflow: Option<bool>,
    /// Optional transition name identifier (e.g. `"dialog-bounce"`).
    pub transition: Option<String>,
    /// Vertically and horizontally center dialogs in the viewport.
    pub align_center: Option<bool>,
}

impl DialogConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn draggable(mut self, value: bool) -> Self {
        self.draggable = Some(value);
        self
    }

    pub fn overflow(mut self, value: bool) -> Self {
        self.overflow = Some(value);
        self
    }

    pub fn transition(mut self, name: impl Into<String>) -> Self {
        self.transition = Some(name.into());
        self
    }

    pub fn align_center(mut self, value: bool) -> Self {
        self.align_center = Some(value);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.draggable.is_some() {
            self.draggable = other.draggable;
        }
        if other.overflow.is_some() {
            self.overflow = other.overflow;
        }
        if other.transition.is_some() {
            self.transition = other.transition.clone();
        }
        if other.align_center.is_some() {
            self.align_center = other.align_center;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.draggable.is_none()
            && self.overflow.is_none()
            && self.transition.is_none()
            && self.align_center.is_none()
    }
}

/// Global `<el-link>` defaults (`LinkConfigContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkConfig {
    /// Default semantic link type.
    pub type_name: Option<LinkTypeConfig>,
    /// Default underline visibility mode.
    pub underline: Option<LinkUnderlineConfig>,
}

impl LinkConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn link_type(mut self, ty: LinkTypeConfig) -> Self {
        self.type_name = Some(ty);
        self
    }

    pub fn type_name(mut self, ty: LinkTypeConfig) -> Self {
        self.type_name = Some(ty);
        self
    }

    pub fn underline(mut self, underline: LinkUnderlineConfig) -> Self {
        self.underline = Some(underline);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.type_name.is_some() {
            self.type_name = other.type_name;
        }
        if other.underline.is_some() {
            self.underline = other.underline;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.type_name.is_none() && self.underline.is_none()
    }
}

/// Global `Message` defaults (`MessageConfigContext`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MessageConfig {
    /// Maximum number of concurrent messages per placement.
    pub max: Option<usize>,
    /// Group duplicate messages with a repeat badge.
    pub grouping: Option<bool>,
    /// Default auto-close duration in milliseconds (`0` = persistent).
    pub duration_ms: Option<u64>,
    /// Default distance from viewport edge in logical points.
    pub offset: Option<f32>,
    /// Default trailing close button visibility.
    pub show_close: Option<bool>,
    /// Default plain elevated styling (`is-plain`).
    pub plain: Option<bool>,
}

impl MessageConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    pub fn grouping(mut self, value: bool) -> Self {
        self.grouping = Some(value);
        self
    }

    pub fn duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn show_close(mut self, value: bool) -> Self {
        self.show_close = Some(value);
        self
    }

    pub fn plain(mut self, value: bool) -> Self {
        self.plain = Some(value);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.max.is_some() {
            self.max = other.max;
        }
        if other.grouping.is_some() {
            self.grouping = other.grouping;
        }
        if other.duration_ms.is_some() {
            self.duration_ms = other.duration_ms;
        }
        if other.offset.is_some() {
            self.offset = other.offset;
        }
        if other.show_close.is_some() {
            self.show_close = other.show_close;
        }
        if other.plain.is_some() {
            self.plain = other.plain;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.max.is_none()
            && self.grouping.is_none()
            && self.duration_ms.is_none()
            && self.offset.is_none()
            && self.show_close.is_none()
            && self.plain.is_none()
    }
}

/// Global `<el-table>` defaults (`TableConfigContext`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableConfig {
    /// Default overflow tooltip truncation policy for table columns.
    pub show_overflow_tooltip: Option<bool>,
}

impl TableConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show_overflow_tooltip(mut self, value: bool) -> Self {
        self.show_overflow_tooltip = Some(value);
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.show_overflow_tooltip.is_some() {
            self.show_overflow_tooltip = other.show_overflow_tooltip;
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.show_overflow_tooltip.is_none()
    }
}

/// Global empty-value semantics (`emptyValues` & `valueOnClear`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmptyValuesConfig {
    /// String values considered empty by form widgets (in addition to `None`).
    pub empty_values: Option<Vec<String>>,
    /// Value emitted when a clearable widget is cleared:
    /// - `None`: inherit parent provider / widget default
    /// - `Some(None)`: explicitly clear to empty / `null`
    /// - `Some(Some(val))`: explicitly clear to `val`
    pub value_on_clear: Option<Option<String>>,
}

impl EmptyValuesConfig {
    /// Creates an empty config (all fields inherit parent or widget defaults).
    pub fn new() -> Self {
        Self::default()
    }

    pub fn empty_values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.empty_values = Some(values.into_iter().map(Into::into).collect());
        self
    }

    pub fn value_on_clear(mut self, value: Option<impl Into<String>>) -> Self {
        self.value_on_clear = Some(value.map(Into::into));
        self
    }

    /// Merges explicitly set (`Some`) fields from `other` into `self`.
    pub fn merge_from(&mut self, other: &Self) {
        if other.empty_values.is_some() {
            self.empty_values = other.empty_values.clone();
        }
        if other.value_on_clear.is_some() {
            self.value_on_clear = other.value_on_clear.clone();
        }
    }

    /// Returns `true` when no field is set.
    pub fn is_empty(&self) -> bool {
        self.empty_values.is_none() && self.value_on_clear.is_none()
    }

    /// Returns whether `value` matches the configured empty-value list (always treating `None`
    /// as empty when configured or defaulting to `""` when unconfigured).
    pub fn is_empty_value(&self, value: Option<&str>) -> bool {
        let Some(s) = value else {
            return true;
        };
        match &self.empty_values {
            Some(list) => list.iter().any(|item| item == s),
            None => s.is_empty(),
        }
    }
}

/// Aggregated pure-data global component defaults attached to [`ElTheme`](super::ElTheme).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentConfig {
    pub button: ButtonConfig,
    pub card: CardConfig,
    pub dialog: DialogConfig,
    pub link: LinkConfig,
    pub message: MessageConfig,
    pub table: TableConfig,
    pub empty_values: EmptyValuesConfig,
}

impl ComponentConfig {
    /// Creates an empty [`ComponentConfig`] with every section defaulting to all `None`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Merges every non-`None` field from `other` into `self`, preserving sibling fields.
    pub fn merge_from(&mut self, other: &Self) {
        self.button.merge_from(&other.button);
        self.card.merge_from(&other.card);
        self.dialog.merge_from(&other.dialog);
        self.link.merge_from(&other.link);
        self.message.merge_from(&other.message);
        self.table.merge_from(&other.table);
        self.empty_values.merge_from(&other.empty_values);
    }

    /// Returns `true` when every section is empty.
    pub fn is_empty(&self) -> bool {
        self.button.is_empty()
            && self.card.is_empty()
            && self.dialog.is_empty()
            && self.link.is_empty()
            && self.message.is_empty()
            && self.table.is_empty()
            && self.empty_values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_config_default_is_empty_and_merges_without_wiping_siblings() {
        let mut parent = ComponentConfig::new();
        assert!(parent.is_empty());

        let first = ComponentConfig {
            button: ButtonConfig::new().auto_insert_space(true).plain(true),
            card: CardConfig::new().shadow(CardShadowConfig::Hover),
            dialog: DialogConfig::new()
                .draggable(true)
                .overflow(false)
                .transition("dialog-bounce")
                .align_center(true),
            link: LinkConfig::new()
                .link_type(LinkTypeConfig::Success)
                .underline(LinkUnderlineConfig::Always),
            message: MessageConfig::new()
                .max(3)
                .grouping(true)
                .duration_ms(4000)
                .offset(24.0)
                .show_close(true)
                .plain(true),
            table: TableConfig::new().show_overflow_tooltip(true),
            empty_values: EmptyValuesConfig::new()
                .empty_values(["", "N/A"])
                .value_on_clear(Some("fallback")),
        };
        parent.merge_from(&first);
        assert!(!parent.is_empty());

        let nested = ComponentConfig {
            button: ButtonConfig::new().round(true),
            card: CardConfig::new().shadow(CardShadowConfig::Never),
            dialog: DialogConfig::new().overflow(true),
            link: LinkConfig::new().underline(LinkUnderlineConfig::Never),
            message: MessageConfig::new().max(5),
            empty_values: EmptyValuesConfig::new().value_on_clear(None::<&str>),
            ..ComponentConfig::default()
        };
        parent.merge_from(&nested);

        assert_eq!(parent.button.auto_insert_space, Some(true));
        assert_eq!(parent.button.plain, Some(true));
        assert_eq!(parent.button.round, Some(true));
        assert_eq!(parent.button.text, None);
        assert_eq!(parent.card.shadow, Some(CardShadowConfig::Never));
        assert_eq!(parent.dialog.draggable, Some(true));
        assert_eq!(parent.dialog.overflow, Some(true));
        assert_eq!(parent.dialog.transition.as_deref(), Some("dialog-bounce"));
        assert_eq!(parent.dialog.align_center, Some(true));
        assert_eq!(parent.link.type_name, Some(LinkTypeConfig::Success));
        assert_eq!(parent.link.underline, Some(LinkUnderlineConfig::Never));
        assert_eq!(parent.message.max, Some(5));
        assert_eq!(parent.message.plain, Some(true));
        assert_eq!(parent.message.duration_ms, Some(4000));
        assert_eq!(parent.table.show_overflow_tooltip, Some(true));
        assert_eq!(
            parent.empty_values.empty_values,
            Some(vec!["", "N/A"].into_iter().map(String::from).collect())
        );
        assert_eq!(parent.empty_values.value_on_clear, Some(None));
        assert!(parent.empty_values.is_empty_value(None));
        assert!(parent.empty_values.is_empty_value(Some("N/A")));
        assert!(!parent.empty_values.is_empty_value(Some("Option1")));
    }

    #[test]
    fn enum_as_str_matches_element_plus_names() {
        assert_eq!(CardShadowConfig::Always.as_str(), "always");
        assert_eq!(CardShadowConfig::Hover.as_str(), "hover");
        assert_eq!(CardShadowConfig::Never.as_str(), "never");
        assert_eq!(LinkTypeConfig::Default.as_str(), "default");
        assert_eq!(LinkTypeConfig::Primary.as_str(), "primary");
        assert_eq!(LinkTypeConfig::Success.as_str(), "success");
        assert_eq!(LinkTypeConfig::Warning.as_str(), "warning");
        assert_eq!(LinkTypeConfig::Danger.as_str(), "danger");
        assert_eq!(LinkTypeConfig::Info.as_str(), "info");
        assert_eq!(LinkUnderlineConfig::Always.as_str(), "always");
        assert_eq!(LinkUnderlineConfig::Hover.as_str(), "hover");
        assert_eq!(LinkUnderlineConfig::Never.as_str(), "never");
    }
}
