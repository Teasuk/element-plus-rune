//! Element Plus `2.14.10` `Select`, `SelectOption`, and `SelectOptionGroup` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/select/` and
//! `.ref/element-plus/packages/theme-chalk/src/{select,option,option-group,select-dropdown}.scss`.
//!
//! Built strictly on `ep_primitives::primitives::{FieldChrome, FieldClearButton, PopperFrame,
//! MenuSurfaceCard, MenuRow, MenuRowPalette, MenuFocusState, PopupDismiss, PopupSearchBox,
//! SelectionTag, SelectionOverflowTag, CircularArc, attach_menu_kb_pointer_exit, handle_menu_key,
//! menu_divider, menu_group_header}` and `crate::feedback::Tooltip`.

use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, HasPopup, Key, KeyHandler, LoopSpec, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_UP, CHECK, ElIcon, PLUS};
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, FieldChrome, FieldClearButton, MenuFocusState, MenuKeyOutcome,
    MenuNavItem, MenuNavKind, MenuRow, MenuRowPalette, MenuSurfaceCard, PartModifiers, PopperFrame,
    PopupDismiss, PopupSearchBox, PopupWidthMode, SelectionOverflowTag, SelectionTag,
    attach_menu_kb_pointer_exit, first_enabled_id, handle_menu_key, menu_divider,
    menu_group_header,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement, ValidateStatus, Variant};

use crate::feedback::Tooltip;

/// Default maximum popup height matching Element Plus `--el-select-dropdown-max-height`.
pub const DEFAULT_SELECT_MAX_HEIGHT: f32 = 274.0;
/// Default gap between trigger and popper card in logical points.
const SELECT_POPUP_GAP: f32 = 6.0;
const SELECT_PLAIN_POPUP_GAP: f32 = 4.0;
/// Default horizontal width fallback when trigger has not been measured yet.
const SELECT_FALLBACK_WIDTH: f32 = 240.0;
/// Default rotation period for the loading `CircularArc` spinner.
const LOADING_ROTATE_PERIOD_SECS: f64 = 2.0;

/// Callback invoked when a single-select value changes.
pub type SelectChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when a multi-select value list changes.
pub type SelectMultiChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;
/// Callback invoked when the filter query changes.
pub type SelectFilterFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when `allow_create` creates a new option value.
pub type SelectCreateFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when the dropdown open state changes.
pub type SelectOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Custom option content renderer `(cx, option, is_selected) -> El`.
pub type SelectOptionRenderFn = Rc<dyn Fn(&UiCtx, &SelectOption, bool) -> El>;
/// Custom selected tag or label renderer `(cx, option) -> El`.
pub type SelectSelectedRenderFn = Rc<dyn Fn(&UiCtx, &SelectOption) -> El>;

/// Semantic sub-parts of [`Select`] customizable via [`PartModifiers<SelectPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectPart {
    Root,
    Trigger,
    Selection,
    Suffix,
    ClearButton,
    Popup,
    Search,
    Header,
    List,
    GroupHeader,
    OptionRow,
    Footer,
}

/// Single option entry inside [`Select`] or [`SelectOptionGroup`] (`<el-option>`).
#[derive(Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
    pub description: Option<String>,
    pub tag_color: Option<Color>,
    pub created: bool,
    pub render_content: Option<SelectOptionRenderFn>,
}

impl SelectOption {
    /// Creates an enabled option with `value` and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
            description: None,
            tag_color: None,
            created: false,
            render_content: None,
        }
    }

    /// Creates an option where `label` equals `value`.
    pub fn label(value: impl Into<String>) -> Self {
        let v = value.into();
        Self::new(v.clone(), v)
    }

    /// Disables selection and keyboard activation for this option.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches optional trailing secondary text (for template-style options).
    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Attaches an optional color swatch associated with this option.
    pub fn tag_color(mut self, color: Color) -> Self {
        self.tag_color = Some(color);
        self
    }

    /// Marks whether this option was dynamically created via `allow_create`.
    pub fn created(mut self, created: bool) -> Self {
        self.created = created;
        self
    }

    /// Supplies a custom option-row body renderer `(cx, option, is_selected) -> El`.
    pub fn content_renderer(
        mut self,
        f: impl Fn(&UiCtx, &SelectOption, bool) -> El + 'static,
    ) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Option value identifier.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Option display label.
    pub fn label_text(&self) -> &str {
        &self.label
    }

    /// Whether this option is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }
}

/// Option group container inside [`Select`] (`<el-option-group>`).
#[derive(Clone)]
pub struct SelectOptionGroup {
    pub label: String,
    pub disabled: bool,
    pub options: Vec<SelectOption>,
}

impl SelectOptionGroup {
    /// Creates an enabled option group with heading `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            options: Vec::new(),
        }
    }

    /// Disables all options inside this group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Appends one [`SelectOption`] to this group.
    pub fn option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple [`SelectOption`] entries to this group.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// Group heading label.
    pub fn label_text(&self) -> &str {
        &self.label
    }

    /// Whether this entire group is disabled.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Child options in this group.
    pub fn items(&self) -> &[SelectOption] {
        &self.options
    }
}

#[derive(Clone)]
enum SelectEntry {
    Option(SelectOption),
    Group(SelectOptionGroup),
}

/// Uncontrolled runtime state stored per `(cx.scope(), key)` in [`WidgetStore`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SelectState {
    initialized: bool,
    open: bool,
    single_value: Option<String>,
    multi_values: Vec<String>,
    filter_query: String,
    created_options: Vec<(String, String)>,
}

/// Flattened navigation entry implementing [`MenuNavItem`] for shared keyboard traversal.
#[derive(Clone)]
struct NavEntry {
    nav_id: String,
    is_group: bool,
    group_label: String,
    disabled: bool,
    option: Option<SelectOption>,
    children: Vec<NavEntry>,
}

impl MenuNavItem for NavEntry {
    fn nav_id(&self) -> &str {
        &self.nav_id
    }

    fn nav_disabled(&self) -> bool {
        self.disabled
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        if self.is_group {
            MenuNavKind::Group(&self.children)
        } else {
            MenuNavKind::Leaf
        }
    }
}

#[derive(Clone, Copy)]
struct SelectMetrics {
    min_h: f32,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    font_size: f32,
    line_height: f32,
    tag_h: f32,
    tag_font_size: f32,
    icon_size: f32,
    option_h: f32,
    option_px: f32,
    group_h: f32,
    group_font_size: f32,
    menu_py: f32,
}

fn select_metrics(theme: &ElTheme, size: ComponentSize) -> SelectMetrics {
    match size {
        ComponentSize::Large => SelectMetrics {
            min_h: theme.size_height(ComponentSize::Large),
            pad_x: 15.0,
            pad_y: 4.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_small,
            icon_size: 14.0,
            option_h: (theme.components.select_option_height + 4.0).max(36.0),
            option_px: 20.0,
            group_h: 32.0,
            group_font_size: theme.font_size_extra_small,
            menu_py: 6.0,
        },
        ComponentSize::Default => SelectMetrics {
            min_h: theme.size_height(ComponentSize::Default),
            pad_x: 11.0,
            pad_y: 3.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_extra_small,
            icon_size: 14.0,
            option_h: theme.components.select_option_height,
            option_px: 20.0,
            group_h: 30.0,
            group_font_size: theme.font_size_extra_small,
            menu_py: 6.0,
        },
        ComponentSize::Small => SelectMetrics {
            min_h: theme.size_height(ComponentSize::Small),
            pad_x: 7.0,
            pad_y: 2.0,
            gap: 4.0,
            font_size: theme.font_size_extra_small,
            line_height: 20.0,
            tag_h: 18.0,
            tag_font_size: (theme.font_size_extra_small - 1.0).max(10.0),
            icon_size: 12.0,
            option_h: 28.0,
            option_px: 14.0,
            group_h: 26.0,
            group_font_size: (theme.font_size_extra_small - 1.0).max(10.0),
            menu_py: 4.0,
        },
    }
}

/// Element Plus `2.14.10` `Select` builder (`<el-select>`).
pub struct Select {
    key: String,
    value: Option<Option<String>>,
    default_value: Option<String>,
    values: Option<Vec<String>>,
    default_values: Vec<String>,
    multiple: bool,
    multiple_limit: usize,
    collapse_tags: bool,
    collapse_tags_tooltip: bool,
    max_collapse_tags: usize,
    clearable: bool,
    filterable: bool,
    allow_create: bool,
    default_first_option: bool,
    reserve_keyword: bool,
    remote: bool,
    remote_show_suffix: bool,
    loading: bool,
    loading_text: Option<String>,
    no_match_text: Option<String>,
    no_data_text: Option<String>,
    placeholder: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    width: Option<f32>,
    fit_input_width: bool,
    placement: Placement,
    max_height: Option<f32>,
    open: Option<bool>,
    show_arrow: bool,
    allow_empty_value: bool,
    header: Option<El>,
    footer: Option<El>,
    prefix: Option<El>,
    label_renderer: Option<SelectSelectedRenderFn>,
    tag_renderer: Option<SelectSelectedRenderFn>,
    entries: Vec<SelectEntry>,
    on_change: Option<SelectChangeFn>,
    on_multi_change: Option<SelectMultiChangeFn>,
    on_clear: Option<TxHandler>,
    on_filter: Option<SelectFilterFn>,
    on_create: Option<SelectCreateFn>,
    on_open_change: Option<SelectOpenChangeFn>,
    parts: PartModifiers<SelectPart>,
}

impl Select {
    /// Creates a new [`Select`] keyed at `key` with Element Plus `2.14.10` defaults.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: None,
            default_value: None,
            values: None,
            default_values: Vec::new(),
            multiple: false,
            multiple_limit: 0,
            collapse_tags: false,
            collapse_tags_tooltip: false,
            max_collapse_tags: 1,
            clearable: false,
            filterable: false,
            allow_create: false,
            default_first_option: false,
            reserve_keyword: true,
            remote: false,
            remote_show_suffix: false,
            loading: false,
            loading_text: None,
            no_match_text: None,
            no_data_text: None,
            placeholder: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: false,
            width: None,
            fit_input_width: false,
            placement: Placement::BottomStart,
            max_height: None,
            open: None,
            show_arrow: true,
            allow_empty_value: false,
            header: None,
            footer: None,
            prefix: None,
            label_renderer: None,
            tag_renderer: None,
            entries: Vec::new(),
            on_change: None,
            on_multi_change: None,
            on_clear: None,
            on_filter: None,
            on_create: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets controlled single-select value (`Some(value)`).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sets optional controlled single-select value (`Some(None)` = explicitly empty controlled).
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = Some(value);
        self
    }

    /// Seeds uncontrolled initial single-select value in [`WidgetStore`].
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets controlled multi-select values.
    pub fn values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.values = Some(values.into_iter().collect());
        self
    }

    /// Sets optional controlled multi-select values (`None` uses uncontrolled `WidgetStore`).
    pub fn values_opt(mut self, values: Option<Vec<String>>) -> Self {
        self.values = values;
        self
    }

    /// Seeds uncontrolled initial multi-select values in [`WidgetStore`].
    pub fn default_values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.default_values = values.into_iter().collect();
        self
    }

    /// Enables multi-selection mode (`multiple`).
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Maximum number of selectable items in `multiple` mode (`0` = unlimited).
    pub fn multiple_limit(mut self, limit: usize) -> Self {
        self.multiple_limit = limit;
        self
    }

    /// Collapses overflow tags in `multiple` mode into a `+N ...` [`SelectionOverflowTag`].
    pub fn collapse_tags(mut self, collapse: bool) -> Self {
        self.collapse_tags = collapse;
        self
    }

    /// Displays a [`Tooltip`] listing hidden selected tags when hovering `+N ...`.
    pub fn collapse_tags_tooltip(mut self, show: bool) -> Self {
        self.collapse_tags_tooltip = show;
        self
    }

    /// Maximum visible tag count when `collapse_tags` is enabled (default `1`).
    pub fn max_collapse_tags(mut self, max: usize) -> Self {
        self.max_collapse_tags = max.max(1);
        self
    }

    /// Shows a [`FieldClearButton`] to clear current selection(s).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Enables inline search filtering inside the dropdown via [`PopupSearchBox`].
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Allows creating new custom options while `filterable` is enabled.
    pub fn allow_create(mut self, allow: bool) -> Self {
        self.allow_create = allow;
        self
    }

    /// Highlights the first matching option automatically while filtering.
    pub fn default_first_option(mut self, enabled: bool) -> Self {
        self.default_first_option = enabled;
        self
    }

    /// Preserves the search query after picking an option (default `true`).
    pub fn reserve_keyword(mut self, reserve: bool) -> Self {
        self.reserve_keyword = reserve;
        self
    }

    /// Disables local filtering so the caller supplies remote search options.
    pub fn remote(mut self, remote: bool) -> Self {
        self.remote = remote;
        self
    }

    /// Keeps rendering the suffix chevron icon in `remote` mode.
    pub fn remote_show_suffix(mut self, show: bool) -> Self {
        self.remote_show_suffix = show;
        self
    }

    /// Shows a [`CircularArc`] loading indicator in the trigger and dropdown body.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Overrides loading text (lazy fallback: `cx.locale().select.loading`).
    pub fn loading_text(mut self, text: impl Into<String>) -> Self {
        self.loading_text = Some(text.into());
        self
    }

    /// Overrides no-match text (lazy fallback: `cx.locale().select.no_match`).
    pub fn no_match_text(mut self, text: impl Into<String>) -> Self {
        self.no_match_text = Some(text.into());
        self
    }

    /// Overrides empty-data text (lazy fallback: `cx.locale().select.no_data`).
    pub fn no_data_text(mut self, text: impl Into<String>) -> Self {
        self.no_data_text = Some(text.into());
        self
    }

    /// Overrides placeholder text (lazy fallback: `cx.locale().select.placeholder`).
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    /// Sets optional placeholder text (`None` resolves lazily from `cx.locale().select.placeholder`).
    pub fn placeholder_opt(mut self, text: Option<String>) -> Self {
        self.placeholder = text;
        self
    }

    /// Overrides component size (`Large` 40px, `Default` 32px, `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the [`FieldChrome`] surface variant (`Outlined` default).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets explicit validation status (`Error`, `Warning`, `Success`).
    pub fn status(mut self, status: Option<ValidateStatus>) -> Self {
        self.status = status;
        self
    }

    /// Disables the select trigger and popup interactions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fixes explicit trigger width in logical points (otherwise `.w_fit()`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Forces the dropdown width to exactly match the trigger width.
    pub fn fit_input_width(mut self, fit: bool) -> Self {
        self.fit_input_width = fit;
        self
    }

    /// Sets popper placement relative to trigger (default [`Placement::BottomStart`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Overrides maximum dropdown list height (default `theme.components.select_dropdown_max_height`).
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(60.0));
        self
    }

    /// Controls popup open state explicitly (`None` uses uncontrolled `WidgetStore` state).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets optional controlled popup open state.
    pub fn open_opt(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Controls whether the S-curve pointer arrow is rendered on the popup (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Treats an empty string `""` as a valid selectable value (e.g., `"All"` option).
    pub fn allow_empty_value(mut self, allow: bool) -> Self {
        self.allow_empty_value = allow;
        self
    }

    /// Sets a custom header element rendered above the option list inside the popup.
    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    /// Sets a custom footer element rendered below the option list inside the popup.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Sets a leading prefix element inside the trigger chrome.
    pub fn prefix(mut self, prefix: El) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// Customizes how selected single-value or multi-value labels render inside the trigger.
    pub fn label_renderer(mut self, f: impl Fn(&UiCtx, &SelectOption) -> El + 'static) -> Self {
        self.label_renderer = Some(Rc::new(f));
        self
    }

    /// Customizes how selected tags render in `multiple` mode.
    pub fn tag_renderer(mut self, f: impl Fn(&UiCtx, &SelectOption) -> El + 'static) -> Self {
        self.tag_renderer = Some(Rc::new(f));
        self
    }

    /// Appends one [`SelectOption`].
    pub fn option(mut self, option: SelectOption) -> Self {
        self.entries.push(SelectEntry::Option(option));
        self
    }

    /// Appends multiple [`SelectOption`] entries.
    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        for opt in options {
            self.entries.push(SelectEntry::Option(opt));
        }
        self
    }

    /// Appends one [`SelectOptionGroup`].
    pub fn group(mut self, group: SelectOptionGroup) -> Self {
        self.entries.push(SelectEntry::Group(group));
        self
    }

    /// Appends multiple [`SelectOptionGroup`] entries.
    pub fn groups(mut self, groups: impl IntoIterator<Item = SelectOptionGroup>) -> Self {
        for g in groups {
            self.entries.push(SelectEntry::Group(g));
        }
        self
    }

    /// Typed single-select change callback.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased single-select change callback.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed multi-select change callback.
    pub fn on_multi_change<S: 'static>(mut self, f: impl Fn(&mut S, &[String]) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |s: StateAccess<'_>, vals, _| {
            f(s.downcast::<S>(), vals);
        }));
        self
    }

    /// State-erased multi-select change callback.
    pub fn on_multi_change_any(mut self, f: impl Fn(&[String], &mut Tx) + 'static) -> Self {
        self.on_multi_change = Some(Rc::new(move |_, vals, tx| f(vals, tx)));
        self
    }

    /// Typed clear callback.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |s: StateAccess<'_>, _| {
            f(s.downcast::<S>());
        }));
        self
    }

    /// State-erased clear callback.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::from_erased(move |_, tx| f(tx)));
        self
    }

    /// Typed filter query callback.
    pub fn on_filter<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_filter = Some(Rc::new(move |s: StateAccess<'_>, q, _| {
            f(s.downcast::<S>(), q);
        }));
        self
    }

    /// State-erased filter query callback.
    pub fn on_filter_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_filter = Some(Rc::new(move |_, q, tx| f(q, tx)));
        self
    }

    /// Typed option-creation callback (`allow_create`).
    pub fn on_create<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_create = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased option-creation callback (`allow_create`).
    pub fn on_create_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_create = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed open-change callback.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, _| {
            f(s.downcast::<S>(), open);
        }));
        self
    }

    /// State-erased open-change callback.
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Attaches a [`PartModifiers<SelectPart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<SelectPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`SelectPart`].
    pub fn map_part(
        mut self,
        part: SelectPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds a standalone option menu card using [`MenuSurfaceCard`] (instant hover, no popper anchor).
    pub fn build_options_card(&self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = select_metrics(theme, size);
        let state = read_or_seed_state(
            cx.store(),
            cx.scope(),
            &self.key,
            self.default_value.as_deref(),
            &self.default_values,
        );
        let (nav_entries, _) = resolve_entries(
            &self.entries,
            &state.created_options,
            "",
            self.filterable,
            self.allow_create,
            self.remote,
        );
        let selected_single = self.value.as_ref().unwrap_or(&state.single_value);
        let selected_multi = self.values.as_ref().unwrap_or(&state.multi_values);
        let max_h = self
            .max_height
            .unwrap_or(theme.components.select_dropdown_max_height);

        let rows = build_static_option_rows(
            &format!("{}/card", self.key),
            &nav_entries,
            self.multiple,
            selected_single.as_deref(),
            selected_multi,
            metrics,
            cx,
        );

        let mut card = MenuSurfaceCard::new(format!("{}/menu-card", self.key))
            .min_width(self.width.unwrap_or(SELECT_FALLBACK_WIDTH))
            .max_height(max_h)
            .py(metrics.menu_py)
            .gap(0.0)
            .swallow_press(true);
        for r in rows {
            card = card.child(r);
        }
        card.build(theme)
    }

    /// Builds the interactive `Select` widget against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = self.disabled || cx.field_disabled();
        let metrics = select_metrics(theme, size);

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let focus_key = format!("{key}/focus");
        let search_key = format!("{key}/search");
        let open_controlled = self.open.is_some();

        let state = read_or_seed_state(
            &store,
            &scope,
            &key,
            self.default_value.as_deref(),
            &self.default_values,
        );
        let is_open = !disabled && self.open.unwrap_or(state.open);

        let current_single: Option<String> = self
            .value
            .clone()
            .unwrap_or_else(|| state.single_value.clone());
        let current_multi: Vec<String> = self
            .values
            .clone()
            .unwrap_or_else(|| state.multi_values.clone());

        let empty_cfg = &theme.component_config.empty_values;
        let has_value = if self.multiple {
            !current_multi.is_empty()
        } else if self.allow_empty_value {
            current_single.is_some()
        } else if let Some(ref list) = empty_cfg.empty_values {
            current_single
                .as_deref()
                .is_some_and(|v| !list.iter().any(|item| item == v))
        } else {
            current_single.as_deref().is_some_and(|v| !v.is_empty())
        };

        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| locale.select.placeholder.clone());
        let loading_text = self
            .loading_text
            .clone()
            .unwrap_or_else(|| locale.select.loading.clone());
        let no_match_text = self
            .no_match_text
            .clone()
            .unwrap_or_else(|| locale.select.no_match.clone());
        let no_data_text = self
            .no_data_text
            .clone()
            .unwrap_or_else(|| locale.select.no_data.clone());
        let clear_label = locale.common.clear.clone();

        let all_options = collect_all_options(&self.entries, &state.created_options);
        let (nav_entries, has_any_source_options) = resolve_entries(
            &self.entries,
            &state.created_options,
            &state.filter_query,
            self.filterable,
            self.allow_create,
            self.remote,
        );

        let close_handler = make_close_handler(
            store.clone(),
            scope.clone(),
            key.clone(),
            focus_key.clone(),
            open_controlled,
            self.on_open_change.clone(),
        );
        let escape_close = {
            let ch = close_handler.clone();
            let ret_key = trigger_key.clone();
            TxHandler::from_erased(move |s, tx| {
                ch.call(s, tx);
                tx.focus(&ret_key, false);
            })
        };
        let toggle_handler = make_toggle_handler(
            store.clone(),
            scope.clone(),
            key.clone(),
            focus_key.clone(),
            open_controlled,
            is_open,
            self.on_open_change.clone(),
        );

        let ctx_cfg = SelectionConfig {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            focus_key: focus_key.clone(),
            multiple: self.multiple,
            multiple_limit: self.multiple_limit,
            single_controlled: self.value.is_some(),
            multi_controlled: self.values.is_some(),
            open_controlled,
            reserve_keyword: self.reserve_keyword,
            value_on_clear: empty_cfg.value_on_clear.clone().flatten(),
            on_change: self.on_change.clone(),
            on_multi_change: self.on_multi_change.clone(),
            on_create: self.on_create.clone(),
            on_open_change: self.on_open_change.clone(),
            on_filter: self.on_filter.clone(),
        };

        // --- Selection display (placeholder / single label / tags) ---
        let selection_el = build_selection_display(
            SelectionDisplayParams {
                key: &key,
                multiple: self.multiple,
                collapse_tags: self.collapse_tags,
                collapse_tags_tooltip: self.collapse_tags_tooltip,
                max_collapse_tags: self.max_collapse_tags,
                disabled,
                current_single: current_single.as_deref(),
                current_multi: &current_multi,
                all_options: &all_options,
                placeholder: &placeholder,
                metrics,
                label_renderer: self.label_renderer.as_ref(),
                tag_renderer: self.tag_renderer.as_ref(),
                cfg: &ctx_cfg,
            },
            cx,
        );
        let selection_el = self
            .parts
            .apply_part(SelectPart::Selection, selection_el, theme);

        // --- Suffix (clear button + loading CircularArc / chevron) ---
        let suffix_el = build_suffix(
            SuffixParams {
                key: &key,
                clearable: self.clearable,
                has_value,
                disabled,
                loading: self.loading,
                remote: self.remote,
                remote_show_suffix: self.remote_show_suffix,
                is_open,
                clear_label: &clear_label,
                metrics,
                on_clear: self.on_clear.clone(),
                cfg: &ctx_cfg,
            },
            cx,
        );
        let suffix_el = self.parts.apply_part(SelectPart::Suffix, suffix_el, theme);

        // --- Trigger shell (FieldChrome) ---
        let mut inner_row = row()
            .key(trigger_key.clone())
            .role("combobox")
            .label(placeholder.clone())
            .has_popup(HasPopup::Listbox)
            .expanded(is_open)
            .min_h(metrics.min_h)
            .px(metrics.pad_x)
            .py(metrics.pad_y)
            .gap(metrics.gap)
            .center_y()
            .focusable(!disabled)
            .keyboard_focus_only();

        if let Some(w) = self.width {
            inner_row = inner_row.w(w);
        } else {
            inner_row = inner_row.w_fit().min_w(160.0);
        }
        if let Some(prefix_el) = self.prefix {
            inner_row = inner_row.child(
                el().shrink_by(0.0)
                    .center_y()
                    .color(FieldChrome::affix_color(theme, status, disabled))
                    .child(prefix_el),
            );
        }
        inner_row = inner_row
            .child(selection_el.grow(1.0).min_w(0.0))
            .child(suffix_el.shrink_by(0.0));

        let mut trigger_el = FieldChrome::new(key.clone())
            .variant(self.variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .focused_opt(if is_open { Some(true) } else { None })
            .apply(inner_row, cx);

        if disabled {
            trigger_el = trigger_el.disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let kb_open = build_trigger_key_handler(
                is_open,
                open_controlled,
                self.multiple,
                current_single.clone(),
                nav_entries.clone(),
                key.clone(),
                focus_key.clone(),
                store.clone(),
                scope.clone(),
                self.on_open_change.clone(),
                escape_close.clone(),
            );
            trigger_el = trigger_el
                .cursor(if self.filterable {
                    Cursor::Text
                } else {
                    Cursor::Pointer
                })
                .focus_ring(2.0, 0.0, theme.primary.base.alpha(0.0))
                .chain_on_press(toggle_handler)
                .chain_on_key_handler(kb_open);
        }
        trigger_el = PopperFrame::attach_trigger_width_observer(
            trigger_el,
            cx,
            &trigger_key,
            is_open,
        );
        trigger_el = self.parts.apply_part(SelectPart::Trigger, trigger_el, theme);

        // --- Floating Dropdown Popup ---
        if is_open {
            let focus_state = store
                .get::<MenuFocusState>(&scope, &focus_key)
                .unwrap_or_default();
            let is_kb_mode = focus_state.is_keyboard_mode();
            let max_h = self
                .max_height
                .unwrap_or(theme.components.select_dropdown_max_height);

            let mut popup_children: Vec<El> = Vec::new();

            if let Some(header_el) = self.header {
                let hdr = el()
                    .key(format!("{popup_key}/header"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(header_el);
                popup_children.push(self.parts.apply_part(SelectPart::Header, hdr, theme));
            }

            if self.filterable {
                let search_placeholder = locale.common.search.clone();
                let search_kb = build_search_key_handler(
                    nav_entries.clone(),
                    self.default_first_option,
                    self.multiple,
                    current_multi.clone(),
                    state.filter_query.clone(),
                    ctx_cfg.clone(),
                    close_handler.clone(),
                );
                let st_ime = store.clone();
                let sc_ime = scope.clone();
                let k_ime = key.clone();
                let fk_ime = focus_key.clone();
                let on_filter_ime = self.on_filter.clone();
                let default_first_ime = self.default_first_option;
                let entries_ime = self.entries.clone();
                let allow_create_ime = self.allow_create;
                let remote_ime = self.remote;

                let on_clear_search = {
                    let st_c = store.clone();
                    let sc_c = scope.clone();
                    let k_c = key.clone();
                    let fk_c = focus_key.clone();
                    let of_c = self.on_filter.clone();
                    TxHandler::from_erased(move |mut s, tx| {
                        st_c.update(&sc_c, &k_c, SelectState::default, |st| {
                            st.filter_query.clear();
                        });
                        st_c.update(&sc_c, &fk_c, MenuFocusState::default, |f| {
                            f.kb_active_id = None;
                        });
                        if let Some(cb) = &of_c {
                            cb(s.reborrow(), "", tx);
                        }
                    })
                };

                let search_box = PopupSearchBox::new(
                    search_key.clone(),
                    state.filter_query.clone(),
                    search_placeholder,
                )
                .label(locale.common.search.clone())
                .clear_label(locale.common.clear.clone())
                .clear_focusable(false)
                .clear_preserve_focus(true)
                .preserve_focus_on_press(true)
                .on_key(search_kb)
                .on_escape(close_handler.clone())
                .on_clear(on_clear_search)
                .on_ime_commit(Rc::new(move |committed: &str, tx: &mut Tx| {
                    let mut next_q = String::new();
                    let mut created = Vec::new();
                    st_ime.update(&sc_ime, &k_ime, SelectState::default, |st| {
                        st.filter_query.push_str(committed);
                        next_q = st.filter_query.clone();
                        created = st.created_options.clone();
                    });
                    if default_first_ime {
                        let (vis, _) = resolve_entries(
                            &entries_ime,
                            &created,
                            &next_q,
                            true,
                            allow_create_ime,
                            remote_ime,
                        );
                        let first = first_enabled_id(&vis);
                        st_ime.update(&sc_ime, &fk_ime, MenuFocusState::default, |f| {
                            f.kb_active_id = first;
                        });
                    }
                    let _ = (&on_filter_ime, tx);
                    true
                }))
                .build(cx);
                let search_wrap = el()
                    .key(format!("{popup_key}/search-wrap"))
                    .w_full()
                    .px(8.0)
                    .pt(8.0)
                    .pb(6.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(search_box);
                popup_children.push(self.parts.apply_part(SelectPart::Search, search_wrap, theme));
            }

            let list_el = build_option_list(
                OptionListParams {
                    popup_key: &popup_key,
                    loading: self.loading,
                    loading_text: &loading_text,
                    no_match_text: &no_match_text,
                    no_data_text: &no_data_text,
                    has_query: !state.filter_query.is_empty(),
                    has_any_source_options,
                    nav_entries: &nav_entries,
                    multiple: self.multiple,
                    multiple_limit: self.multiple_limit,
                    current_single: current_single.as_deref(),
                    current_multi: &current_multi,
                    focus_state: &focus_state,
                    is_kb_mode,
                    max_h,
                    metrics,
                    cfg: &ctx_cfg,
                    parts: &self.parts,
                },
                cx,
            );
            popup_children.push(self.parts.apply_part(SelectPart::List, list_el, theme));

            if let Some(footer_el) = self.footer {
                let ftr = el()
                    .key(format!("{popup_key}/footer"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                    .child(footer_el);
                popup_children.push(self.parts.apply_part(SelectPart::Footer, ftr, theme));
            }

            let width_mode = if self.fit_input_width {
                PopupWidthMode::MatchTrigger
            } else {
                PopupWidthMode::MinTrigger
            };
            let popup_gap = if self.show_arrow {
                SELECT_POPUP_GAP
            } else {
                SELECT_PLAIN_POPUP_GAP
            };

            let mut card = PopperFrame::new(popup_key.clone(), trigger_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .width_mode(width_mode)
                .fallback_width(self.width.unwrap_or(SELECT_FALLBACK_WIDTH))
                .padding(0.0)
                .child_gap(0.0)
                .role("listbox")
                .label(placeholder.clone())
                .arrow(self.show_arrow)
                .swallow_press(true)
                .preserve_focus_on_press(true)
                .focus_return(trigger_key.clone())
                .on_close(escape_close.clone())
                .children(popup_children)
                .build(cx);

            let kb_popup = build_popup_key_handler(
                nav_entries,
                self.multiple,
                current_multi,
                ctx_cfg,
                escape_close,
            );
            card = card.key_layer_handler(kb_popup);
            card = attach_menu_kb_pointer_exit(
                card,
                is_kb_mode,
                store.clone(),
                scope.clone(),
                focus_key,
                MenuFocusState::default,
                |f| f,
            );
            card = self.parts.apply_part(SelectPart::Popup, card, theme);

            PopupDismiss::new(format!("{key}/scrim"), close_handler)
                .protect_popup(&popup_key)
                .protect_trigger(&trigger_key)
                .push(cx);
            cx.push_popup(card);
        }

        let root = row().key(format!("{key}/root")).w_fit().center_y().child(trigger_el);
        let root = self.parts.apply_part(SelectPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[derive(Clone)]
struct SelectionConfig {
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    multiple: bool,
    multiple_limit: usize,
    single_controlled: bool,
    multi_controlled: bool,
    open_controlled: bool,
    reserve_keyword: bool,
    value_on_clear: Option<String>,
    on_change: Option<SelectChangeFn>,
    on_multi_change: Option<SelectMultiChangeFn>,
    on_create: Option<SelectCreateFn>,
    on_open_change: Option<SelectOpenChangeFn>,
    on_filter: Option<SelectFilterFn>,
}

fn read_or_seed_state(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    default_value: Option<&str>,
    default_values: &[String],
) -> SelectState {
    if let Some(existing) = store.get::<SelectState>(scope, key)
        && existing.initialized
    {
        return existing;
    }
    let seeded = SelectState {
        initialized: true,
        open: false,
        single_value: default_value.map(str::to_owned),
        multi_values: default_values.to_vec(),
        filter_query: String::new(),
        created_options: Vec::new(),
    };
    store.set_silent(scope, key, seeded.clone());
    seeded
}

fn collect_all_options(entries: &[SelectEntry], created: &[(String, String)]) -> Vec<SelectOption> {
    let mut out = Vec::new();
    for entry in entries {
        match entry {
            SelectEntry::Option(opt) => out.push(opt.clone()),
            SelectEntry::Group(g) => {
                for opt in &g.options {
                    let mut o = opt.clone();
                    if g.disabled {
                        o.disabled = true;
                    }
                    out.push(o);
                }
            }
        }
    }
    for (val, lbl) in created {
        if !out.iter().any(|o| o.value == *val) {
            out.push(SelectOption::new(val.clone(), lbl.clone()).created(true));
        }
    }
    out
}

fn resolve_entries(
    entries: &[SelectEntry],
    created: &[(String, String)],
    query: &str,
    filterable: bool,
    allow_create: bool,
    remote: bool,
) -> (Vec<NavEntry>, bool) {
    let trimmed = query.trim();
    let do_filter = filterable && !remote && !trimmed.is_empty();
    let q_lower = trimmed.to_lowercase();
    let mut nav = Vec::new();
    let mut has_any_source = false;
    let mut exact_exists = false;
    let mut counter: usize = 0;

    let matches_query = |opt: &SelectOption| -> bool {
        if !do_filter {
            return true;
        }
        opt.label.to_lowercase().contains(&q_lower) || opt.value.to_lowercase().contains(&q_lower)
    };

    for entry in entries {
        match entry {
            SelectEntry::Option(opt) => {
                has_any_source = true;
                if opt.label == trimmed || opt.value == trimmed {
                    exact_exists = true;
                }
                if matches_query(opt) {
                    counter += 1;
                    nav.push(NavEntry {
                        nav_id: format!("opt-{counter}-{}", opt.value),
                        is_group: false,
                        group_label: String::new(),
                        disabled: opt.disabled,
                        option: Some(opt.clone()),
                        children: Vec::new(),
                    });
                }
            }
            SelectEntry::Group(g) => {
                let mut children = Vec::new();
                for opt in &g.options {
                    has_any_source = true;
                    if opt.label == trimmed || opt.value == trimmed {
                        exact_exists = true;
                    }
                    let mut o = opt.clone();
                    if g.disabled {
                        o.disabled = true;
                    }
                    if matches_query(&o) {
                        counter += 1;
                        children.push(NavEntry {
                            nav_id: format!("opt-{counter}-{}", o.value),
                            is_group: false,
                            group_label: String::new(),
                            disabled: o.disabled,
                            option: Some(o),
                            children: Vec::new(),
                        });
                    }
                }
                if !children.is_empty() {
                    counter += 1;
                    nav.push(NavEntry {
                        nav_id: format!("grp-{counter}-{}", g.label),
                        is_group: true,
                        group_label: g.label.clone(),
                        disabled: g.disabled,
                        option: None,
                        children,
                    });
                }
            }
        }
    }

    for (val, lbl) in created {
        has_any_source = true;
        if val == trimmed || lbl == trimmed {
            exact_exists = true;
        }
        let opt = SelectOption::new(val.clone(), lbl.clone()).created(true);
        if matches_query(&opt) {
            let already = nav.iter().any(|e| {
                e.option.as_ref().is_some_and(|o| o.value == *val)
                    || e.children
                        .iter()
                        .any(|c| c.option.as_ref().is_some_and(|o| o.value == *val))
            });
            if !already {
                counter += 1;
                nav.push(NavEntry {
                    nav_id: format!("opt-{counter}-{val}"),
                    is_group: false,
                    group_label: String::new(),
                    disabled: false,
                    option: Some(opt),
                    children: Vec::new(),
                });
            }
        }
    }

    if filterable && allow_create && !trimmed.is_empty() && !exact_exists {
        let create_opt = SelectOption::new(trimmed.to_owned(), trimmed.to_owned()).created(true);
        nav.insert(
            0,
            NavEntry {
                nav_id: format!("create-{trimmed}"),
                is_group: false,
                group_label: String::new(),
                disabled: false,
                option: Some(create_opt),
                children: Vec::new(),
            },
        );
    }

    (nav, has_any_source)
}

fn find_nav_option<'a>(entries: &'a [NavEntry], nav_id: &str) -> Option<&'a SelectOption> {
    for entry in entries {
        if entry.is_group {
            if let Some(found) = find_nav_option(&entry.children, nav_id) {
                return Some(found);
            }
        } else if entry.nav_id == nav_id {
            return entry.option.as_ref();
        }
    }
    None
}

fn first_nav_option_id_for_value(entries: &[NavEntry], val: &str) -> Option<String> {
    for entry in entries {
        if entry.is_group {
            if let Some(id) = first_nav_option_id_for_value(&entry.children, val) {
                return Some(id);
            }
        } else if !entry.disabled
            && entry
                .option
                .as_ref()
                .is_some_and(|o| o.value == val)
        {
            return Some(entry.nav_id.clone());
        }
    }
    None
}

fn lookup_option_by_value(options: &[SelectOption], val: &str) -> SelectOption {
    options
        .iter()
        .find(|o| o.value == val)
        .cloned()
        .unwrap_or_else(|| SelectOption::new(val.to_owned(), val.to_owned()))
}

struct SelectionDisplayParams<'a> {
    key: &'a str,
    multiple: bool,
    collapse_tags: bool,
    collapse_tags_tooltip: bool,
    max_collapse_tags: usize,
    disabled: bool,
    current_single: Option<&'a str>,
    current_multi: &'a [String],
    all_options: &'a [SelectOption],
    placeholder: &'a str,
    metrics: SelectMetrics,
    label_renderer: Option<&'a SelectSelectedRenderFn>,
    tag_renderer: Option<&'a SelectSelectedRenderFn>,
    cfg: &'a SelectionConfig,
}

fn build_selection_display(p: SelectionDisplayParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let base_font = TextStyle::new(p.metrics.font_size, 400.0).lh(p.metrics.line_height);
    let tag_font = TextStyle::new(p.metrics.tag_font_size, 400.0);

    if p.multiple {
        if p.current_multi.is_empty() {
            return text(p.placeholder.to_owned())
                .font(base_font)
                .color(theme.text_color_placeholder)
                .truncate()
                .shrink_by(0.0)
                .clip_x();
        }

        let visible_count = if p.collapse_tags {
            p.max_collapse_tags.min(p.current_multi.len())
        } else {
            p.current_multi.len()
        };
        let overflow_count = p.current_multi.len().saturating_sub(visible_count);

        let mut tags_row = row().w_full().min_w(0.0).flex_wrap().gap(4.0).center_y();
        for val in &p.current_multi[..visible_count] {
            let opt = lookup_option_by_value(p.all_options, val);
            let chip = if let Some(render_tag) = p.tag_renderer {
                render_tag(cx, &opt)
            } else {
                let mut tag = SelectionTag::new(opt.label.clone())
                    .key(format!("{}/tag-{}", p.key, opt.value))
                    .close_key(format!("{}/tag-close-{}", p.key, opt.value))
                    .height(p.metrics.tag_h)
                    .font(tag_font)
                    .disabled(p.disabled);
                if !p.disabled {
                    let remove_val = opt.value.clone();
                    let cfg_r = p.cfg.clone();
                    let controlled_snapshot = p.current_multi.to_vec();
                    tag = tag.on_close(TxHandler::from_erased(move |mut s, tx| {
                        let next_vals = if cfg_r.multi_controlled {
                            controlled_snapshot
                                .iter()
                                .filter(|v| *v != &remove_val)
                                .cloned()
                                .collect::<Vec<_>>()
                        } else {
                            let mut next = Vec::new();
                            cfg_r.store.update(
                                &cfg_r.scope,
                                &cfg_r.key,
                                SelectState::default,
                                |st| {
                                    st.multi_values.retain(|v| v != &remove_val);
                                    next = st.multi_values.clone();
                                },
                            );
                            next
                        };
                        if let Some(cb) = &cfg_r.on_multi_change {
                            cb(s.reborrow(), &next_vals, tx);
                        }
                    }));
                }
                tag.build(cx)
            };
            tags_row = tags_row.child(chip);
        }

        if overflow_count > 0 {
            let overflow_pill = SelectionOverflowTag::new(overflow_count)
                .key(format!("{}/overflow", p.key))
                .height(p.metrics.tag_h)
                .font(tag_font)
                .build(cx);
            if p.collapse_tags_tooltip && !p.disabled {
                let hidden_labels: Vec<String> = p.current_multi[visible_count..]
                    .iter()
                    .map(|v| lookup_option_by_value(p.all_options, v).label)
                    .collect();
                let tip_body = row()
                    .flex_wrap()
                    .gap(4.0)
                    .children(hidden_labels.into_iter().map(|lbl| {
                        SelectionTag::new(lbl)
                            .height(p.metrics.tag_h)
                            .font(tag_font)
                            .closable(false)
                            .build(cx)
                    }));
                let tip = Tooltip::new(tip_body, overflow_pill)
                    .key(format!("{}/overflow-tip", p.key))
                    .effect(Effect::Light)
                    .placement(Placement::Top)
                    .build(cx);
                tags_row = tags_row.child(tip);
            } else {
                tags_row = tags_row.child(overflow_pill);
            }
        }
        tags_row
    } else if let Some(val) = p.current_single {
        let opt = lookup_option_by_value(p.all_options, val);
        if let Some(render_lbl) = p.label_renderer {
            row()
                .w_full()
                .min_w(0.0)
                .center_y()
                .clip_x()
                .child(render_lbl(cx, &opt))
        } else {
            let fg = if p.disabled {
                theme.disabled_text_color
            } else {
                theme.components.input_text_color
            };
            text(opt.label)
                .font(base_font)
                .color(fg)
                .truncate()
                .shrink_by(0.0)
                .clip_x()
        }
    } else {
        text(p.placeholder.to_owned())
            .font(base_font)
            .color(theme.text_color_placeholder)
            .truncate()
            .shrink_by(0.0)
            .clip_x()
    }
}

struct SuffixParams<'a> {
    key: &'a str,
    clearable: bool,
    has_value: bool,
    disabled: bool,
    loading: bool,
    remote: bool,
    remote_show_suffix: bool,
    is_open: bool,
    clear_label: &'a str,
    metrics: SelectMetrics,
    on_clear: Option<TxHandler>,
    cfg: &'a SelectionConfig,
}

fn build_suffix(p: SuffixParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let mut wrap = row().gap(4.0).center_y();

    if p.clearable && p.has_value && !p.disabled {
        let clear_cfg = p.cfg.clone();
        let on_clear = p.on_clear;
        let clr = FieldClearButton::new(format!("{}/clear", p.key), p.clear_label.to_owned())
            .icon_size(p.metrics.icon_size)
            .preserve_focus_on_press(true)
            .on_press(TxHandler::from_erased(move |mut s, tx| {
                clear_selection(&clear_cfg, &mut s, tx);
                if let Some(cb) = &on_clear {
                    cb.call(s, tx);
                }
            }))
            .build(cx);
        wrap = wrap.child(clr);
    }

    if p.loading {
        let arc_sz = p.metrics.icon_size;
        let arc = CircularArc::new(arc_sz, 0.72)
            .key(format!("{}/loading-arc", p.key))
            .stroke_width(1.6)
            .cap(CircularArcCap::Round)
            .trail_color(Color::TRANSPARENT)
            .active_color(theme.primary.base)
            .build_ctx(cx);
        let mut spin_wrap = el()
            .key(format!("{}/loading-wrap", p.key))
            .size(arc_sz, arc_sz)
            .center()
            .origin(0.5, 0.5)
            .child(arc);
        if theme.motion {
            spin_wrap = spin_wrap.looping(LoopSpec::rotation(LOADING_ROTATE_PERIOD_SECS));
        }
        wrap = wrap.child(spin_wrap);
    } else if !p.remote || p.remote_show_suffix {
        let icon = if p.is_open { &ARROW_UP } else { &ARROW_DOWN };
        let color = if p.disabled {
            theme.disabled_text_color
        } else {
            theme.text_color_placeholder
        };
        wrap = wrap.child(
            ElIcon::new(icon)
                .size(p.metrics.icon_size)
                .color(color)
                .build(cx),
        );
    }

    wrap
}

struct OptionListParams<'a> {
    popup_key: &'a str,
    loading: bool,
    loading_text: &'a str,
    no_match_text: &'a str,
    no_data_text: &'a str,
    has_query: bool,
    has_any_source_options: bool,
    nav_entries: &'a [NavEntry],
    multiple: bool,
    multiple_limit: usize,
    current_single: Option<&'a str>,
    current_multi: &'a [String],
    focus_state: &'a MenuFocusState,
    is_kb_mode: bool,
    max_h: f32,
    metrics: SelectMetrics,
    cfg: &'a SelectionConfig,
    parts: &'a PartModifiers<SelectPart>,
}

fn build_option_list(p: OptionListParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let mut list_col = col()
        .key(format!("{}/list", p.popup_key))
        .w_full()
        .py(p.metrics.menu_py)
        .gap(0.0)
        .max_h(p.max_h)
        .scroll(ScrollSpec::default())
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT);

    if p.loading {
        let arc = CircularArc::new(16.0, 0.72)
            .key(format!("{}/list-loading-arc", p.popup_key))
            .stroke_width(1.8)
            .cap(CircularArcCap::Round)
            .trail_color(Color::TRANSPARENT)
            .active_color(theme.primary.base)
            .build_ctx(cx);
        let mut spin_wrap = el()
            .size(16.0, 16.0)
            .center()
            .origin(0.5, 0.5)
            .child(arc);
        if theme.motion {
            spin_wrap = spin_wrap.looping(LoopSpec::rotation(LOADING_ROTATE_PERIOD_SECS));
        }
        return list_col.child(
            row()
                .key(format!("{}/loading-state", p.popup_key))
                .w_full()
                .py(14.0)
                .px(16.0)
                .gap(8.0)
                .center()
                .child(spin_wrap)
                .child(
                    text(p.loading_text.to_owned())
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                ),
        );
    }

    if p.nav_entries.is_empty() {
        let empty_msg = if p.has_query || p.has_any_source_options {
            p.no_match_text
        } else {
            p.no_data_text
        };
        return list_col.child(
            el().key(format!("{}/empty", p.popup_key))
                .w_full()
                .py(12.0)
                .px(16.0)
                .center()
                .child(
                    text(empty_msg.to_owned())
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                ),
        );
    }

    let at_limit = p.multiple && p.multiple_limit > 0 && p.current_multi.len() >= p.multiple_limit;

    for (gi, entry) in p.nav_entries.iter().enumerate() {
        if entry.is_group {
            if gi > 0 {
                list_col = list_col.child(menu_divider(
                    format!("{}/gdiv-{gi}", p.popup_key),
                    theme.dark,
                    4.0,
                    theme,
                ));
            }
            let hdr_label = text(entry.group_label.clone())
                .font(TextStyle::new(p.metrics.group_font_size, 400.0).lh(p.metrics.group_h))
                .color(theme.text_color_secondary)
                .truncate()
                .shrink_by(0.0)
                .clip_x();
            let hdr = menu_group_header(
                format!("{}/ghdr-{}", p.popup_key, entry.nav_id),
                hdr_label,
                p.metrics.option_px,
                0.0,
            )
            .h(p.metrics.group_h)
            .center_y()
            .role("presentation");
            list_col = list_col.child(p.parts.apply_part(SelectPart::GroupHeader, hdr, theme));

            for child in &entry.children {
                if let Some(opt) = &child.option {
                    let row_el = build_option_row(
                        p.popup_key,
                        &child.nav_id,
                        opt,
                        child.disabled,
                        p.multiple,
                        at_limit,
                        p.current_single,
                        p.current_multi,
                        p.focus_state,
                        p.is_kb_mode,
                        p.metrics,
                        p.cfg,
                        cx,
                    );
                    list_col =
                        list_col.child(p.parts.apply_part(SelectPart::OptionRow, row_el, theme));
                }
            }
        } else if let Some(opt) = &entry.option {
            let row_el = build_option_row(
                p.popup_key,
                &entry.nav_id,
                opt,
                entry.disabled,
                p.multiple,
                at_limit,
                p.current_single,
                p.current_multi,
                p.focus_state,
                p.is_kb_mode,
                p.metrics,
                p.cfg,
                cx,
            );
            list_col = list_col.child(p.parts.apply_part(SelectPart::OptionRow, row_el, theme));
        }
    }

    list_col
}

#[allow(clippy::too_many_arguments)]
fn build_option_row(
    popup_key: &str,
    nav_id: &str,
    opt: &SelectOption,
    base_disabled: bool,
    multiple: bool,
    at_limit: bool,
    current_single: Option<&str>,
    current_multi: &[String],
    focus_state: &MenuFocusState,
    is_kb_mode: bool,
    metrics: SelectMetrics,
    cfg: &SelectionConfig,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let is_selected = if multiple {
        current_multi.iter().any(|v| v == &opt.value)
    } else {
        current_single == Some(opt.value.as_str())
    };
    let eff_disabled = base_disabled || (at_limit && !is_selected);
    let active = focus_state.is_row_active(0, nav_id);
    let pal = MenuRowPalette::option(theme, is_selected, eff_disabled);
    let fg = pal.resolved_fg(active);
    let font_weight = if is_selected { 700.0 } else { 400.0 };
    let font = TextStyle::new(metrics.font_size, font_weight).lh(metrics.option_h);

    let mut content: Vec<El> = Vec::new();
    if let Some(render_fn) = &opt.render_content {
        content.push(
            el().grow(1.0)
                .min_w(0.0)
                .clip_x()
                .child(render_fn(cx, opt, is_selected)),
        );
    } else {
        let mut left = row().grow(1.0).min_w(0.0).gap(8.0).center_y().clip_x();
        if opt.created && nav_id.starts_with("create-") {
            left = left.child(
                ElIcon::new(&PLUS)
                    .size(metrics.icon_size)
                    .color(theme.primary.base)
                    .build(cx),
            );
        } else if let Some(swatch) = opt.tag_color {
            left = left.child(
                el().w(12.0)
                    .h(12.0)
                    .shrink_by(0.0)
                    .radius(2.0)
                    .fill(swatch),
            );
        }
        left = left.child(
            text(opt.label.clone())
                .font(font)
                .color(if opt.tag_color.is_some() && !eff_disabled {
                    opt.tag_color.unwrap_or(fg)
                } else {
                    fg
                })
                .truncate()
                .shrink_by(0.0)
                .clip_x(),
        );
        content.push(left);

        if let Some(desc) = &opt.description {
            content.push(
                text(desc.clone())
                    .font(TextStyle::new(metrics.tag_font_size, 400.0).lh(metrics.option_h))
                    .color(theme.text_color_secondary)
                    .shrink_by(0.0),
            );
        }
    }

    if multiple && is_selected {
        content.push(
            el().shrink_by(0.0).center().child(
                ElIcon::new(&CHECK)
                    .size(12.0)
                    .color(if eff_disabled {
                        theme.text_color_disabled
                    } else {
                        theme.primary.base
                    })
                    .build(cx),
            ),
        );
    }

    let mut row_el = MenuRow::new(format!("{popup_key}/opt-{nav_id}"), pal)
        .role("option")
        .label(opt.label.clone())
        .height(metrics.option_h)
        .px(metrics.option_px)
        .gap(8.0)
        .radius(0.0)
        .justify_between(true)
        .clip_x(true)
        .active(active)
        .suppress_hover(is_kb_mode)
        .disabled(eff_disabled)
        .a11y_selected(is_selected)
        .focusable(false)
        .focus_ring_width(0.0)
        .preserve_focus_on_press(true)
        .children(content)
        .build(theme);

    if !eff_disabled {
        // Silent pointer hover tracking (zero commit during pure pointer sweeps!).
        let st_h = cfg.store.clone();
        let sc_h = cfg.scope.clone();
        let fk_h = cfg.focus_key.clone();
        let id_h = nav_id.to_owned();
        row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
            if inside {
                let mut need_commit = false;
                st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                    need_commit = f.on_row_hover_enter(0, &id_h, false, false).0;
                });
                if need_commit {
                    st_h.update(&sc_h, &fk_h, MenuFocusState::default, |_| {});
                    tx.instant();
                } else {
                    tx.live_only();
                }
            } else {
                st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                    f.on_row_hover_leave(&id_h);
                });
                tx.live_only();
            }
        }));

        let opt_c = opt.clone();
        let is_create = nav_id.starts_with("create-");
        let cfg_c = cfg.clone();
        let multi_snap = current_multi.to_vec();
        row_el = row_el.on_press(TxHandler::from_erased(move |mut s, tx| {
            apply_option_selection(&cfg_c, &opt_c, is_create, &multi_snap, &mut s, tx);
        }));
    }

    row_el
}

fn build_static_option_rows(
    popup_key: &str,
    nav_entries: &[NavEntry],
    multiple: bool,
    current_single: Option<&str>,
    current_multi: &[String],
    metrics: SelectMetrics,
    cx: &UiCtx,
) -> Vec<El> {
    let theme = cx.theme();
    let mut rows = Vec::new();
    for entry in nav_entries {
        if entry.is_group {
            let hdr_label = text(entry.group_label.clone())
                .font(TextStyle::new(metrics.group_font_size, 400.0).lh(metrics.group_h))
                .color(theme.text_color_secondary)
                .truncate()
                .shrink_by(0.0)
                .clip_x();
            rows.push(
                menu_group_header(
                    format!("{popup_key}/ghdr-{}", entry.nav_id),
                    hdr_label,
                    metrics.option_px,
                    0.0,
                )
                .h(metrics.group_h)
                .center_y(),
            );
            rows.extend(build_static_option_rows(
                popup_key,
                &entry.children,
                multiple,
                current_single,
                current_multi,
                metrics,
                cx,
            ));
        } else if let Some(opt) = &entry.option {
            let is_selected = if multiple {
                current_multi.iter().any(|v| v == &opt.value)
            } else {
                current_single == Some(opt.value.as_str())
            };
            let pal = MenuRowPalette::option(theme, is_selected, entry.disabled);
            let fg = pal.resolved_fg(false);
            let font = TextStyle::new(metrics.font_size, if is_selected { 700.0 } else { 400.0 })
                .lh(metrics.option_h);
            rows.push(
                MenuRow::new(format!("{popup_key}/opt-{}", entry.nav_id), pal)
                    .role("option")
                    .label(opt.label.clone())
                    .height(metrics.option_h)
                    .px(metrics.option_px)
                    .radius(0.0)
                    .clip_x(true)
                    .disabled(entry.disabled)
                    .a11y_selected(is_selected)
                    .focusable(false)
                    .focus_ring_width(0.0)
                    .child(
                        text(opt.label.clone())
                            .font(font)
                            .color(fg)
                            .truncate()
                            .shrink_by(0.0)
                            .clip_x(),
                    )
                    .build(theme),
            );
        }
    }
    rows
}

fn clear_selection(cfg: &SelectionConfig, s: &mut StateAccess<'_>, tx: &mut Tx) {
    let mut cleared_filter = false;
    cfg.store
        .update(&cfg.scope, &cfg.key, SelectState::default, |st| {
            if cfg.multiple {
                if !cfg.multi_controlled {
                    st.multi_values.clear();
                }
            } else if !cfg.single_controlled {
                st.single_value = cfg.value_on_clear.clone();
            }
            if !st.filter_query.is_empty() {
                st.filter_query.clear();
                cleared_filter = true;
            }
        });
    if cfg.multiple {
        if let Some(cb) = &cfg.on_multi_change {
            cb(s.reborrow(), &[], tx);
        }
    } else if let Some(cb) = &cfg.on_change {
        cb(s.reborrow(), cfg.value_on_clear.as_deref().unwrap_or(""), tx);
    }
    if cleared_filter && let Some(cb) = &cfg.on_filter {
        cb(s.reborrow(), "", tx);
    }
}

fn apply_option_selection(
    cfg: &SelectionConfig,
    opt: &SelectOption,
    is_create: bool,
    current_multi_snap: &[String],
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    let mut next_multi = Vec::new();
    let mut did_create = false;
    let mut cleared_filter = false;
    let mut hit_limit = false;

    cfg.store
        .update(&cfg.scope, &cfg.key, SelectState::default, |st| {
            if is_create && !st.created_options.iter().any(|(v, _)| v == &opt.value) {
                st.created_options
                    .push((opt.value.clone(), opt.label.clone()));
                did_create = true;
            }
            if cfg.multiple {
                if cfg.multi_controlled {
                    let mut next = current_multi_snap.to_vec();
                    if let Some(pos) = next.iter().position(|v| v == &opt.value) {
                        next.remove(pos);
                    } else if cfg.multiple_limit > 0 && next.len() >= cfg.multiple_limit {
                        hit_limit = true;
                    } else {
                        next.push(opt.value.clone());
                    }
                    next_multi = next;
                } else if let Some(pos) = st.multi_values.iter().position(|v| v == &opt.value) {
                    st.multi_values.remove(pos);
                    next_multi = st.multi_values.clone();
                } else if cfg.multiple_limit > 0 && st.multi_values.len() >= cfg.multiple_limit {
                    hit_limit = true;
                } else {
                    st.multi_values.push(opt.value.clone());
                    next_multi = st.multi_values.clone();
                }
            } else {
                if !cfg.single_controlled {
                    st.single_value = Some(opt.value.clone());
                }
                if !cfg.open_controlled {
                    st.open = false;
                }
            }
            if !cfg.reserve_keyword && !st.filter_query.is_empty() {
                st.filter_query.clear();
                cleared_filter = true;
            }
        });

    if hit_limit {
        tx.live_only();
        return;
    }

    if did_create && let Some(cb) = &cfg.on_create {
        cb(s.reborrow(), &opt.value, tx);
    }

    if cfg.multiple {
        if let Some(cb) = &cfg.on_multi_change {
            cb(s.reborrow(), &next_multi, tx);
        }
    } else {
        cfg.store
            .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                f.reset();
            });
        if let Some(cb) = &cfg.on_change {
            cb(s.reborrow(), &opt.value, tx);
        }
        if let Some(cb) = &cfg.on_open_change {
            cb(s.reborrow(), false, tx);
        }
    }

    if cleared_filter && let Some(cb) = &cfg.on_filter {
        cb(s.reborrow(), "", tx);
    }
}

fn make_close_handler(
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    open_controlled: bool,
    on_open_change: Option<SelectOpenChangeFn>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        if !open_controlled {
            store.update(&scope, &key, SelectState::default, |st| {
                st.open = false;
            });
        }
        store.update(&scope, &focus_key, MenuFocusState::default, |f| {
            f.reset();
        });
        if let Some(cb) = &on_open_change {
            cb(s.reborrow(), false, tx);
        }
    })
}

fn make_toggle_handler(
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    open_controlled: bool,
    is_open: bool,
    on_open_change: Option<SelectOpenChangeFn>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let next = !is_open;
        if !open_controlled {
            store.update(&scope, &key, SelectState::default, |st| {
                st.open = next;
            });
        }
        if !next {
            store.update(&scope, &focus_key, MenuFocusState::default, |f| {
                f.reset();
            });
        }
        if let Some(cb) = &on_open_change {
            cb(s.reborrow(), next, tx);
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn build_trigger_key_handler(
    is_open: bool,
    open_controlled: bool,
    multiple: bool,
    current_single: Option<String>,
    nav_entries: Vec<NavEntry>,
    key: String,
    focus_key: String,
    store: WidgetStore,
    scope: String,
    on_open_change: Option<SelectOpenChangeFn>,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape if is_open => {
                close_handler.call(s, tx);
                true
            }
            Key::Enter | Key::Down | Key::Up => {
                if !is_open {
                    if !open_controlled {
                        store.update(&scope, &key, SelectState::default, |st| {
                            st.open = true;
                        });
                    }
                    let target = if !multiple
                        && let Some(val) = current_single.as_deref()
                    {
                        first_nav_option_id_for_value(&nav_entries, val)
                            .or_else(|| first_enabled_id(&nav_entries))
                    } else {
                        first_enabled_id(&nav_entries)
                    };
                    store.update(&scope, &focus_key, MenuFocusState::default, |f| {
                        f.reset();
                        f.kb_active_id = target;
                    });
                    if let Some(cb) = &on_open_change {
                        cb(s.reborrow(), true, tx);
                    }
                    true
                } else {
                    false
                }
            }
            Key::Text(t) if t == " " && !is_open => {
                if !open_controlled {
                    store.update(&scope, &key, SelectState::default, |st| {
                        st.open = true;
                    });
                }
                let target = first_enabled_id(&nav_entries);
                store.update(&scope, &focus_key, MenuFocusState::default, |f| {
                    f.reset();
                    f.kb_active_id = target;
                });
                if let Some(cb) = &on_open_change {
                    cb(s.reborrow(), true, tx);
                }
                true
            }
            _ => false,
        }
    })
}

fn build_popup_key_handler(
    nav_entries: Vec<NavEntry>,
    _multiple: bool,
    current_multi: Vec<String>,
    cfg: SelectionConfig,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        let mut outcome = MenuKeyOutcome::Ignored;
        cfg.store
            .update_in_place_silent(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                outcome = handle_menu_key(ev, &nav_entries, f);
            });
        match outcome {
            MenuKeyOutcome::Handled => {
                cfg.store
                    .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |_| {});
                tx.instant();
                true
            }
            MenuKeyOutcome::Close { .. } => {
                close_handler.call(s, tx);
                true
            }
            MenuKeyOutcome::Activate(id) => {
                if let Some(opt) = find_nav_option(&nav_entries, &id) {
                    apply_option_selection(
                        &cfg,
                        opt,
                        id.starts_with("create-"),
                        &current_multi,
                        &mut s,
                        tx,
                    );
                    true
                } else {
                    false
                }
            }
            MenuKeyOutcome::Ignored => false,
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn build_search_key_handler(
    nav_entries: Vec<NavEntry>,
    default_first_option: bool,
    multiple: bool,
    current_multi: Vec<String>,
    _query: String,
    cfg: SelectionConfig,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape => {
                // Let `PopupSearchBox::on_escape` clear preedit and invoke `close_handler`.
                let _ = &close_handler;
                false
            }
            Key::Down | Key::Up | Key::Home | Key::End => {
                let mut outcome = MenuKeyOutcome::Ignored;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| {
                        outcome = handle_menu_key(ev, &nav_entries, f);
                    },
                );
                if matches!(outcome, MenuKeyOutcome::Handled) {
                    cfg.store.update(
                        &cfg.scope,
                        &cfg.focus_key,
                        MenuFocusState::default,
                        |_| {},
                    );
                    tx.instant();
                    true
                } else {
                    false
                }
            }
            Key::Enter => {
                let mut active_id = None;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| {
                        active_id = f
                            .kb_active_id
                            .clone()
                            .or_else(|| f.pointer_hovered_id.clone());
                    },
                );
                if active_id.is_none() && default_first_option {
                    active_id = first_enabled_id(&nav_entries);
                }
                if let Some(id) = active_id
                    && let Some(opt) = find_nav_option(&nav_entries, &id)
                {
                    apply_option_selection(
                        &cfg,
                        opt,
                        id.starts_with("create-"),
                        &current_multi,
                        &mut s,
                        tx,
                    );
                    true
                } else {
                    false
                }
            }
            Key::Backspace => {
                let mut next_q = String::new();
                let mut removed_tag = false;
                let mut next_multi = Vec::new();
                cfg.store
                    .update(&cfg.scope, &cfg.key, SelectState::default, |st| {
                        if !st.filter_query.is_empty() {
                            st.filter_query.pop();
                            next_q = st.filter_query.clone();
                        } else if multiple && !cfg.multi_controlled && !st.multi_values.is_empty() {
                            st.multi_values.pop();
                            next_multi = st.multi_values.clone();
                            removed_tag = true;
                        }
                    });
                if removed_tag {
                    if let Some(cb) = &cfg.on_multi_change {
                        cb(s.reborrow(), &next_multi, tx);
                    }
                } else if let Some(cb) = &cfg.on_filter {
                    cb(s.reborrow(), &next_q, tx);
                }
                cfg.store.update(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| f.kb_active_id = None,
                );
                true
            }
            Key::Text(t) if !t.is_empty() && t.chars().all(|c| !c.is_control()) => {
                let mut next_q = String::new();
                cfg.store
                    .update(&cfg.scope, &cfg.key, SelectState::default, |st| {
                        st.filter_query.push_str(t);
                        next_q = st.filter_query.clone();
                    });
                if let Some(cb) = &cfg.on_filter {
                    cb(s.reborrow(), &next_q, tx);
                }
                cfg.store.update(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| f.kb_active_id = None,
                );
                true
            }
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Key, KeyEvent, Runtime, col};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_tokens::{ConfigProvider, ElLocale};

    fn make_ctx(dark: bool, zh: bool, motion: bool, store: &WidgetStore) -> UiCtx {
        let theme = ConfigProvider::new()
            .dark(dark)
            .motion(motion)
            .resolve();
        let locale = if zh {
            ElLocale::zh_cn()
        } else {
            ElLocale::en_us()
        };
        UiCtx::new(theme, locale, store.clone(), Rc::new(HeadlessHost::new()))
    }

    fn sample_options() -> Vec<SelectOption> {
        vec![
            SelectOption::new("Option1", "Option 1"),
            SelectOption::new("Option2", "Option 2"),
            SelectOption::new("Option3", "Option 3").disabled(true),
            SelectOption::new("Option4", "Option 4 with a very long display label for truncation"),
        ]
    }

    fn click_key<S: 'static>(rt: &mut Runtime<S>, key: &str) {
        let (x, y) = rt
            .find(key)
            .unwrap_or_else(|| panic!("missing element `{key}`"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
    }

    fn press_key<S: 'static>(rt: &mut Runtime<S>, key: Key) {
        rt.key(KeyEvent::from(key));
        rt.frame(0.016);
    }

    #[test]
    fn select_single_open_choose_escape_and_focus_return() {
        struct State {
            store: WidgetStore,
            selected: String,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_ctx(false, false, false, &s.store);
            configure_cx(cx, ui_cx.theme());
            let sel = Select::new("sel")
                .width(240.0)
                .options(sample_options())
                .on_change(|st: &mut State, val| st.selected = val.to_owned())
                .build(&ui_cx);
            ElApp::new(col().padding(24.0).child(sel)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                selected: String::new(),
            },
            view,
            (400.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(!rt.frame(0.016), "closed select must stay 0 FPS idle");

        click_key(&mut rt, "sel/trigger");
        assert!(rt.find("sel/popup").is_some(), "popup should open");
        for _ in 0..40 {
            if !rt.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "settled open popup must stay 0 FPS idle"
        );

        click_key(&mut rt, "sel/popup/opt-opt-2-Option2");
        assert_eq!(rt.state.selected, "Option2");
        assert!(rt.find("sel/popup").is_none(), "single select closes popup");

        // Reopen and dismiss via Escape; verify focus returns to trigger.
        click_key(&mut rt, "sel/trigger");
        assert!(rt.find("sel/popup").is_some());
        press_key(&mut rt, Key::Escape);
        assert!(rt.find("sel/popup").is_none(), "Escape must close popup");
        assert_eq!(
            rt.presented_focus_key(),
            Some("sel/trigger"),
            "focus must return to trigger on Escape"
        );
    }

    #[test]
    fn select_clearable_and_hover_sweep_stay_clean() {
        struct State {
            store: WidgetStore,
            clears: usize,
            value: String,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_ctx(false, false, false, &s.store);
            configure_cx(cx, ui_cx.theme());
            let sel = Select::new("clr")
                .width(240.0)
                .clearable(true)
                .default_value("Option1")
                .options(sample_options())
                .on_change(|st: &mut State, v| st.value = v.to_owned())
                .on_clear(|st: &mut State| st.clears += 1)
                .build(&ui_cx);
            ElApp::new(col().padding(24.0).child(sel)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                clears: 0,
                value: "Option1".into(),
            },
            view,
            (400.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(rt.find("clr/clear").is_some(), "clear button must appear when value set");

        // Clicking clear clears value without opening popup.
        click_key(&mut rt, "clr/clear");
        assert_eq!(rt.state.clears, 1);
        assert_eq!(rt.state.value, "");
        assert!(rt.find("clr/popup").is_none(), "clear must not open popup");

        // Open and sweep pointer across options — must stay silent & 0 FPS idle.
        click_key(&mut rt, "clr/trigger");
        let (x1, y1) = rt.find("clr/popup/opt-opt-1-Option1").expect("opt1");
        let (x2, y2) = rt.find("clr/popup/opt-opt-2-Option2").expect("opt2");
        rt.pointer_move(x1, y1);
        rt.frame(0.016);
        rt.pointer_move(x2, y2);
        for _ in 0..40 {
            if !rt.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "hover sweep must stay 0 FPS idle"
        );
    }

    #[test]
    fn select_multiple_collapse_tags_and_limit() {
        struct State {
            store: WidgetStore,
            values: Vec<String>,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_ctx(false, false, false, &s.store);
            configure_cx(cx, ui_cx.theme());
            let sel = Select::new("multi")
                .width(260.0)
                .multiple(true)
                .collapse_tags(true)
                .max_collapse_tags(1)
                .multiple_limit(2)
                .options(sample_options())
                .on_multi_change(|st: &mut State, vs| st.values = vs.to_vec())
                .build(&ui_cx);
            ElApp::new(col().padding(24.0).child(sel)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                values: Vec::new(),
            },
            view,
            (420.0, 460.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        click_key(&mut rt, "multi/trigger");

        click_key(&mut rt, "multi/popup/opt-opt-1-Option1");
        assert!(rt.find("multi/popup").is_some(), "multi select stays open");
        assert_eq!(rt.state.values, vec!["Option1"]);

        click_key(&mut rt, "multi/popup/opt-opt-2-Option2");
        assert_eq!(rt.state.values, vec!["Option1", "Option2"]);
        assert!(rt.find("multi/overflow").is_some(), "overflow pill should render");

        // Close popup and remove Option1 via tag close button.
        press_key(&mut rt, Key::Escape);
        click_key(&mut rt, "multi/tag-close-Option1");
        assert_eq!(rt.state.values, vec!["Option2"]);
    }

    #[test]
    fn select_filterable_allow_create_and_groups() {
        struct State {
            store: WidgetStore,
            created: Vec<String>,
            selected: String,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_ctx(false, false, false, &s.store);
            configure_cx(cx, ui_cx.theme());
            let sel = Select::new("flt")
                .width(240.0)
                .filterable(true)
                .allow_create(true)
                .group(
                    SelectOptionGroup::new("Cities")
                        .option(SelectOption::new("Beijing", "Beijing"))
                        .option(SelectOption::new("Shanghai", "Shanghai")),
                )
                .on_create(|st: &mut State, v| st.created.push(v.to_owned()))
                .on_change(|st: &mut State, v| st.selected = v.to_owned())
                .build(&ui_cx);
            ElApp::new(col().padding(24.0).child(sel)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                created: Vec::new(),
                selected: String::new(),
            },
            view,
            (400.0, 460.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        click_key(&mut rt, "flt/trigger");
        click_key(&mut rt, "flt/search");
        press_key(&mut rt, Key::Text("T".into()));
        press_key(&mut rt, Key::Text("o".into()));
        press_key(&mut rt, Key::Text("k".into()));

        assert!(
            rt.find("flt/popup/opt-create-Tok").is_some(),
            "allow_create option should appear"
        );
        click_key(&mut rt, "flt/popup/opt-create-Tok");
        assert_eq!(rt.state.created, vec!["Tok"]);
        assert_eq!(rt.state.selected, "Tok");
    }

    #[test]
    fn select_loading_and_zh_locale_lazy_copy() {
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let ui_cx = make_ctx(true, true, false, &s.store);
            configure_cx(cx, ui_cx.theme());
            let sel = Select::new("ld")
                .width(240.0)
                .loading(true)
                .open(true)
                .build(&ui_cx);
            ElApp::new(col().padding(24.0).child(sel)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (400.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(rt.find("ld/loading-arc").is_some(), "CircularArc spinner must render");
        assert!(!rt.frame(0.016), "motion=false loading select stays 0 FPS idle");
    }

    #[test]
    fn allow_empty_value_overrides_config_provider_empty_values() {
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new()
                .empty_values(["", "N/A"])
                .resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let explicit = Select::new("sel-allow-empty")
                .width(200.0)
                .clearable(true)
                .allow_empty_value(true)
                .value("")
                .option(SelectOption::new("", "Empty"))
                .option(SelectOption::new("a", "Alpha"))
                .build(&ui_cx);
            let inherited = Select::new("sel-inherit-empty")
                .width(200.0)
                .clearable(true)
                .value("N/A")
                .option(SelectOption::new("N/A", "Not Available"))
                .option(SelectOption::new("a", "Alpha"))
                .build(&ui_cx);
            ElApp::new(col().padding(16.0).gap(8.0).child(explicit).child(inherited))
                .build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (400.0, 200.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);
        assert!(
            rt.find("sel-allow-empty/clear").is_some(),
            "explicit allow_empty_value(true) must beat ConfigProvider empty_values"
        );
        assert!(
            rt.find("sel-inherit-empty/clear").is_none(),
            "inherited empty_values should treat 'N/A' as empty"
        );
    }
}
