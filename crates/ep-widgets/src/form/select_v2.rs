//! Element Plus `2.14.10` `SelectV2` — Virtualized Select (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/select-v2/` and
//! `.ref/element-plus/packages/theme-chalk/src/{select-v2,select-dropdown-v2,option,option-group}.scss`.
//!
//! Features true `O(visible rows)` vertical windowing with top/bottom spacer blocks and overscan,
//! built strictly on `ep_primitives::primitives::{FieldChrome, FieldClearButton, PopperFrame,
//! PopupDismiss, PopupSearchBox, MenuSurfaceCard, MenuRow, MenuRowPalette, MenuFocusState,
//! OverlayScrollBarHandles, ScrollBarConfig, ScrollBarVisibility, SelectionMode, SelectionModel,
//! SelectionTag, SelectionOverflowTag, CircularArc, attach_menu_kb_pointer_exit,
//! build_overlay_scrollbar_track, get_or_init_overlay_scrollbar_handles, menu_group_header}`
//! and `crate::feedback::Tooltip`.

use std::cell::Cell;
use std::rc::Rc;

use rune::{
    Anim, BoolHandler, Color, Cursor, El, HasPopup, Key, KeyHandler, LoopSpec, ScrollPos,
    ScrollSpec, StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_UP, CHECK, ElIcon, PLUS};
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, FieldChrome, FieldClearButton, MenuFocusState, MenuRow,
    MenuRowPalette, MenuSurfaceCard, OverlayScrollBarStyle, PartModifiers, PopperFrame,
    PopupDismiss, PopupSearchBox, PopupWidthMode, ScrollBarConfig, ScrollBarVisibility,
    SelectionMode, SelectionModel, SelectionOverflowTag, SelectionTag,
    attach_menu_kb_pointer_exit, build_overlay_scrollbar_track,
    get_or_init_overlay_scrollbar_handles, menu_group_header,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement, ValidateStatus, Variant};

use crate::feedback::Tooltip;

/// Default virtual dropdown height matching Element Plus `select-v2` (`height = 274`).
pub const DEFAULT_SELECT_V2_HEIGHT: f32 = 274.0;
/// Default uniform virtual row height matching Element Plus `select-v2` (`itemHeight = 34`).
pub const DEFAULT_SELECT_V2_ITEM_HEIGHT: f32 = 34.0;
/// Default overscan row count rendered above and below the visible scroll viewport.
pub const DEFAULT_SELECT_V2_OVERSCAN: usize = 4;

const SELECT_V2_POPUP_GAP: f32 = 6.0;
const SELECT_V2_PLAIN_POPUP_GAP: f32 = 4.0;
const SELECT_V2_FALLBACK_WIDTH: f32 = 240.0;
const LOADING_ROTATE_PERIOD_SECS: f64 = 2.0;
const MENU_PAD_Y: f32 = 6.0;

/// Callback invoked when a single-select value changes.
pub type SelectV2ChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when a multi-select value list changes.
pub type SelectV2MultiChangeFn = Rc<dyn Fn(StateAccess<'_>, &[String], &mut Tx)>;
/// Callback invoked when the filter query changes.
pub type SelectV2FilterFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when `allow_create` creates a new option value.
pub type SelectV2CreateFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Callback invoked when the dropdown open state changes.
pub type SelectV2OpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
/// Custom option row body renderer `(cx, option, is_selected) -> El`.
pub type SelectV2OptionRenderFn = Rc<dyn Fn(&UiCtx, &SelectV2Option, bool) -> El>;
/// Custom selected label or tag renderer `(cx, option) -> El`.
pub type SelectV2SelectedRenderFn = Rc<dyn Fn(&UiCtx, &SelectV2Option) -> El>;
/// Custom loading indicator renderer `(cx) -> El`.
pub type SelectV2LoadingRenderFn = Rc<dyn Fn(&UiCtx) -> El>;

/// Semantic sub-parts of [`SelectV2`] customizable via [`PartModifiers<SelectV2Part>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectV2Part {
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
    Scrollbar,
}

/// Controls how [`SelectV2`] dropdown width relates to trigger width (`fit-input-width`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SelectV2FitWidth {
    /// Popup may expand wider than trigger (`min-width = trigger width`).
    #[default]
    Off,
    /// Popup width strictly matches measured trigger width.
    MatchTrigger,
    /// Popup uses an explicit fixed width in logical points (`:fit-input-width="440"`).
    Fixed(f32),
}

impl From<bool> for SelectV2FitWidth {
    fn from(fit: bool) -> Self {
        if fit { Self::MatchTrigger } else { Self::Off }
    }
}

/// Field-name alias descriptor mirroring Element Plus `select-v2` `:props`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectV2Props {
    pub value: String,
    pub label: String,
    pub options: String,
    pub disabled: String,
}

impl Default for SelectV2Props {
    fn default() -> Self {
        Self {
            value: "value".into(),
            label: "label".into(),
            options: "options".into(),
            disabled: "disabled".into(),
        }
    }
}

impl SelectV2Props {
    /// Creates a descriptor mapping custom `value` and `label` keys.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            options: "options".into(),
            disabled: "disabled".into(),
        }
    }

    /// Overrides the nested group children field name (default `"options"`).
    pub fn options_key(mut self, key: impl Into<String>) -> Self {
        self.options = key.into();
        self
    }

    /// Overrides the disabled flag field name (default `"disabled"`).
    pub fn disabled_key(mut self, key: impl Into<String>) -> Self {
        self.disabled = key.into();
        self
    }
}

/// Single option or option-group entry inside [`SelectV2`] (`options` array item).
#[derive(Clone)]
pub struct SelectV2Option {
    pub value: String,
    pub label: String,
    pub value_key: Option<String>,
    pub disabled: bool,
    pub description: Option<String>,
    pub tag_color: Option<Color>,
    pub created: bool,
    pub options: Vec<SelectV2Option>,
    pub render_content: Option<SelectV2OptionRenderFn>,
}

impl SelectV2Option {
    /// Creates an enabled leaf option with `value` and display `label`.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            value_key: None,
            disabled: false,
            description: None,
            tag_color: None,
            created: false,
            options: Vec::new(),
            render_content: None,
        }
    }

    /// Creates a leaf option whose `label` equals `value`.
    pub fn label(value: impl Into<String>) -> Self {
        let v = value.into();
        Self::new(v.clone(), v)
    }

    /// Creates an option group heading containing nested child options.
    pub fn group(
        label: impl Into<String>,
        children: impl IntoIterator<Item = SelectV2Option>,
    ) -> Self {
        let lbl = label.into();
        Self {
            value: lbl.clone(),
            label: lbl,
            value_key: None,
            disabled: false,
            description: None,
            tag_color: None,
            created: false,
            options: children.into_iter().collect(),
            render_content: None,
        }
    }

    /// Attaches an explicit identity key (for object-valued `value-key` parity).
    pub fn value_key(mut self, key: impl Into<String>) -> Self {
        self.value_key = Some(key.into());
        self
    }

    /// Disables selection (or all child options when this entry is a group).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches optional right-aligned secondary metadata text.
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

    /// Appends one nested child option, turning this entry into an option group.
    pub fn child(mut self, child: SelectV2Option) -> Self {
        self.options.push(child);
        self
    }

    /// Appends nested child options, turning this entry into an option group.
    pub fn children(mut self, children: impl IntoIterator<Item = SelectV2Option>) -> Self {
        self.options.extend(children);
        self
    }

    /// Supplies a per-option custom body renderer `(cx, option, is_selected) -> El`.
    pub fn content_renderer(
        mut self,
        f: impl Fn(&UiCtx, &SelectV2Option, bool) -> El + 'static,
    ) -> Self {
        self.render_content = Some(Rc::new(f));
        self
    }

    /// Canonical equality key (`value_key` when specified, otherwise `value`).
    #[inline]
    pub fn identity(&self) -> &str {
        self.value_key.as_deref().unwrap_or(&self.value)
    }

    /// Returns `true` when this entry carries nested group child options.
    #[inline]
    pub fn is_group(&self) -> bool {
        !self.options.is_empty()
    }
}

/// Convenience builder for creating grouped [`SelectV2Option`] entries.
pub struct SelectV2Group;

impl SelectV2Group {
    /// Creates a group heading [`SelectV2Option`] containing `children`.
    pub fn new(
        label: impl Into<String>,
        children: impl IntoIterator<Item = SelectV2Option>,
    ) -> SelectV2Option {
        SelectV2Option::group(label, children)
    }
}

/// Computes the half-open virtual window `[start, end)` for a uniform-height list.
///
/// Guarantees `O(visible + 2 * overscan)` row materialization regardless of `total`.
pub fn compute_virtual_window(
    total: usize,
    scroll_offset: f32,
    viewport_height: f32,
    item_height: f32,
    overscan: usize,
) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let ih = item_height.max(1.0);
    let vp_h = viewport_height.max(ih);
    let offset = if scroll_offset.is_finite() {
        scroll_offset.max(0.0)
    } else {
        0.0
    };
    let visible_first = (offset / ih).floor() as usize;
    let clamped_first = visible_first.min(total.saturating_sub(1));
    let visible_count = (vp_h / ih).ceil().max(1.0) as usize;
    let start = clamped_first.saturating_sub(overscan);
    let end = clamped_first
        .saturating_add(visible_count)
        .saturating_add(overscan)
        .min(total);
    (start, end.max(start.saturating_add(1)).min(total))
}

#[derive(Clone, Debug, PartialEq)]
struct SelectV2State {
    initialized: bool,
    open: bool,
    single_value: Option<String>,
    multi_values: Vec<String>,
    filter_query: String,
    created_options: Vec<(String, String)>,
    scroll_offset_y: f32,
    scroll_window_start: usize,
    pending_scroll_y: Option<f32>,
    selection: SelectionModel,
}

impl Default for SelectV2State {
    fn default() -> Self {
        Self {
            initialized: false,
            open: false,
            single_value: None,
            multi_values: Vec::new(),
            filter_query: String::new(),
            created_options: Vec::new(),
            scroll_offset_y: 0.0,
            scroll_window_start: 0,
            pending_scroll_y: None,
            selection: SelectionModel::single(),
        }
    }
}

#[derive(Clone, Default)]
struct SelectV2TriggerRect(Rc<Cell<[f32; 4]>>);

#[derive(Clone)]
enum FlatRow {
    GroupHeader {
        nav_id: String,
        label: String,
    },
    Option {
        nav_id: String,
        option: SelectV2Option,
        disabled: bool,
        is_create: bool,
    },
}

impl FlatRow {
    fn nav_id(&self) -> &str {
        match self {
            Self::GroupHeader { nav_id, .. } | Self::Option { nav_id, .. } => nav_id,
        }
    }

    fn is_disabled(&self) -> bool {
        match self {
            Self::GroupHeader { .. } => true,
            Self::Option { disabled, .. } => *disabled,
        }
    }

    fn option(&self) -> Option<&SelectV2Option> {
        match self {
            Self::GroupHeader { .. } => None,
            Self::Option { option, .. } => Some(option),
        }
    }

    fn is_create(&self) -> bool {
        matches!(self, Self::Option { is_create: true, .. })
    }
}

#[derive(Clone, Copy)]
struct SelectV2Metrics {
    min_h: f32,
    pad_x: f32,
    pad_y: f32,
    gap: f32,
    font_size: f32,
    line_height: f32,
    tag_h: f32,
    tag_font_size: f32,
    icon_size: f32,
    item_h: f32,
    option_px: f32,
    group_font_size: f32,
}

fn select_v2_metrics(
    theme: &ElTheme,
    size: ComponentSize,
    item_height_override: Option<f32>,
) -> SelectV2Metrics {
    let default_item_h = match size {
        ComponentSize::Large => (theme.components.select_option_height + 2.0).max(36.0),
        ComponentSize::Default => theme.components.select_option_height.max(DEFAULT_SELECT_V2_ITEM_HEIGHT),
        ComponentSize::Small => 28.0,
    };
    let item_h = item_height_override.unwrap_or(default_item_h).max(16.0);
    match size {
        ComponentSize::Large => SelectV2Metrics {
            min_h: theme.size_height(ComponentSize::Large),
            pad_x: 15.0,
            pad_y: 4.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_small,
            icon_size: 14.0,
            item_h,
            option_px: 20.0,
            group_font_size: theme.font_size_extra_small,
        },
        ComponentSize::Default => SelectV2Metrics {
            min_h: theme.size_height(ComponentSize::Default),
            pad_x: 11.0,
            pad_y: 3.0,
            gap: 6.0,
            font_size: theme.font_size_base,
            line_height: 24.0,
            tag_h: 24.0,
            tag_font_size: theme.font_size_extra_small,
            icon_size: 14.0,
            item_h,
            option_px: 20.0,
            group_font_size: theme.font_size_extra_small,
        },
        ComponentSize::Small => SelectV2Metrics {
            min_h: theme.size_height(ComponentSize::Small),
            pad_x: 7.0,
            pad_y: 2.0,
            gap: 4.0,
            font_size: theme.font_size_extra_small,
            line_height: 20.0,
            tag_h: 18.0,
            tag_font_size: (theme.font_size_extra_small - 1.0).max(10.0),
            icon_size: 12.0,
            item_h,
            option_px: 14.0,
            group_font_size: (theme.font_size_extra_small - 1.0).max(10.0),
        },
    }
}

/// Internal storage backing [`SelectV2`] options without copying large `Rc<Vec<_>>` datasets.
enum SelectV2Options {
    Owned(Vec<SelectV2Option>),
    Shared(Rc<Vec<SelectV2Option>>),
}

impl SelectV2Options {
    fn as_slice(&self) -> &[SelectV2Option] {
        match self {
            Self::Owned(v) => v.as_slice(),
            Self::Shared(v) => v.as_slice(),
        }
    }

    fn push(&mut self, option: SelectV2Option) {
        match self {
            Self::Owned(v) => v.push(option),
            Self::Shared(rc) => {
                let mut v = (**rc).clone();
                v.push(option);
                *self = Self::Owned(v);
            }
        }
    }

    fn extend(&mut self, options: impl IntoIterator<Item = SelectV2Option>) {
        match self {
            Self::Owned(v) => v.extend(options),
            Self::Shared(rc) => {
                let mut v = (**rc).clone();
                v.extend(options);
                *self = Self::Owned(v);
            }
        }
    }

    fn into_rc(self) -> Rc<Vec<SelectV2Option>> {
        match self {
            Self::Owned(v) => Rc::new(v),
            Self::Shared(rc) => rc,
        }
    }
}

#[derive(Clone, Default)]
struct SelectV2FlatCache {
    source: std::rc::Weak<Vec<SelectV2Option>>,
    source_len: usize,
    query: String,
    created_len: usize,
    filterable: bool,
    allow_create: bool,
    remote: bool,
    has_any_source_options: bool,
    rows: Rc<Vec<FlatRow>>,
}

fn cached_flatten_options(
    store: &WidgetStore,
    scope: &str,
    cache_key: &str,
    options_rc: &Rc<Vec<SelectV2Option>>,
    created: &[(String, String)],
    query: &str,
    filterable: bool,
    allow_create: bool,
    remote: bool,
) -> (Rc<Vec<FlatRow>>, bool) {
    if let Some(hit) = store.get::<SelectV2FlatCache>(scope, cache_key)
        && hit.source_len == options_rc.len()
        && hit.created_len == created.len()
        && hit.filterable == filterable
        && hit.allow_create == allow_create
        && hit.remote == remote
        && hit.query == query
        && hit
            .source
            .upgrade()
            .is_some_and(|prev| Rc::ptr_eq(&prev, options_rc))
    {
        return (Rc::clone(&hit.rows), hit.has_any_source_options);
    }
    let (flat, has_any) = flatten_options(
        options_rc.as_slice(),
        created,
        query,
        filterable,
        allow_create,
        remote,
    );
    let rows = Rc::new(flat);
    store.set_silent(
        scope,
        cache_key,
        SelectV2FlatCache {
            source: Rc::downgrade(options_rc),
            source_len: options_rc.len(),
            query: query.to_owned(),
            created_len: created.len(),
            filterable,
            allow_create,
            remote,
            has_any_source_options: has_any,
            rows: Rc::clone(&rows),
        },
    );
    (rows, has_any)
}

/// Element Plus `2.14.10` `SelectV2` builder (`<el-select-v2>`).
pub struct SelectV2 {
    key: String,
    options: SelectV2Options,
    props_map: SelectV2Props,
    value_key: Option<String>,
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
    fit_input_width: SelectV2FitWidth,
    placement: Placement,
    height: f32,
    item_height: Option<f32>,
    overscan: usize,
    scrollbar_always_on: bool,
    open: Option<bool>,
    show_arrow: bool,
    empty_values: Vec<String>,
    value_on_clear: Option<String>,
    header: Option<El>,
    footer: Option<El>,
    prefix: Option<El>,
    option_renderer: Option<SelectV2OptionRenderFn>,
    label_renderer: Option<SelectV2SelectedRenderFn>,
    tag_renderer: Option<SelectV2SelectedRenderFn>,
    loading_renderer: Option<SelectV2LoadingRenderFn>,
    on_change: Option<SelectV2ChangeFn>,
    on_multi_change: Option<SelectV2MultiChangeFn>,
    on_clear: Option<TxHandler>,
    on_filter: Option<SelectV2FilterFn>,
    on_create: Option<SelectV2CreateFn>,
    on_open_change: Option<SelectV2OpenChangeFn>,
    parts: PartModifiers<SelectV2Part>,
}

impl SelectV2 {
    /// Creates a new virtualized [`SelectV2`] keyed at `key` with Element Plus `2.14.10` defaults.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            options: SelectV2Options::Owned(Vec::new()),
            props_map: SelectV2Props::default(),
            value_key: None,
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
            fit_input_width: SelectV2FitWidth::Off,
            placement: Placement::BottomStart,
            height: DEFAULT_SELECT_V2_HEIGHT,
            item_height: None,
            overscan: DEFAULT_SELECT_V2_OVERSCAN,
            scrollbar_always_on: false,
            open: None,
            show_arrow: true,
            empty_values: vec![String::new()],
            value_on_clear: None,
            header: None,
            footer: None,
            prefix: None,
            option_renderer: None,
            label_renderer: None,
            tag_renderer: None,
            loading_renderer: None,
            on_change: None,
            on_multi_change: None,
            on_clear: None,
            on_filter: None,
            on_create: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Imperatively updates stored scroll window to bring `index` into view inside `SelectV2`.
    pub fn scroll_to_index(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        index: usize,
        item_height: f32,
        viewport_height: f32,
    ) {
        let ih = item_height.max(1.0);
        let target_y = (index as f32 * ih - (viewport_height - ih).max(0.0)).max(0.0);
        let next_start = (target_y / ih).floor() as usize;
        store.update(scope, key, SelectV2State::default, |st| {
            st.scroll_offset_y = target_y;
            st.scroll_window_start = next_start;
            st.pending_scroll_y = Some(target_y);
        });
    }

    /// Appends one [`SelectV2Option`] (leaf or group).
    pub fn option(mut self, option: SelectV2Option) -> Self {
        self.options.push(option);
        self
    }

    /// Appends multiple [`SelectV2Option`] entries (leaves and/or groups).
    pub fn options(mut self, options: impl IntoIterator<Item = SelectV2Option>) -> Self {
        self.options.extend(options);
        self
    }

    /// Supplies a shared, zero-copy [`Rc<Vec<SelectV2Option>>`] dataset.
    pub fn options_shared(mut self, options: Rc<Vec<SelectV2Option>>) -> Self {
        self.options = SelectV2Options::Shared(options);
        self
    }

    /// Attaches a field-name alias descriptor (`:props`).
    pub fn props(mut self, props: SelectV2Props) -> Self {
        self.props_map = props;
        self
    }

    /// Sets the object identity key name (`value-key`).
    pub fn value_key(mut self, key: impl Into<String>) -> Self {
        self.value_key = Some(key.into());
        self
    }

    /// Sets controlled single-select value (`Some(value)`).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sets optional controlled single-select value (`Some(None)` = explicitly cleared).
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

    /// Collapses overflow tags into a `+N ...` [`SelectionOverflowTag`].
    pub fn collapse_tags(mut self, collapse: bool) -> Self {
        self.collapse_tags = collapse;
        self
    }

    /// Displays a [`Tooltip`] listing hidden selected tags on hover over `+N ...`.
    pub fn collapse_tags_tooltip(mut self, show: bool) -> Self {
        self.collapse_tags_tooltip = show;
        self
    }

    /// Maximum visible tags before collapsing (default `1`).
    pub fn max_collapse_tags(mut self, max: usize) -> Self {
        self.max_collapse_tags = max.max(1);
        self
    }

    /// Shows [`FieldClearButton`] to clear current selection(s).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Enables inline search filtering inside the dropdown via [`PopupSearchBox`].
    pub fn filterable(mut self, filterable: bool) -> Self {
        self.filterable = filterable;
        self
    }

    /// Allows creating new options from the filter query while `filterable` is enabled.
    pub fn allow_create(mut self, allow: bool) -> Self {
        self.allow_create = allow;
        self
    }

    /// Highlights the first matching option while filtering.
    pub fn default_first_option(mut self, enabled: bool) -> Self {
        self.default_first_option = enabled;
        self
    }

    /// Keeps the search query after selecting an option (default `true`).
    pub fn reserve_keyword(mut self, reserve: bool) -> Self {
        self.reserve_keyword = reserve;
        self
    }

    /// Disables local filtering so the caller supplies remote search results.
    pub fn remote(mut self, remote: bool) -> Self {
        self.remote = remote;
        self
    }

    /// Keeps rendering the suffix chevron in `remote` mode.
    pub fn remote_show_suffix(mut self, show: bool) -> Self {
        self.remote_show_suffix = show;
        self
    }

    /// Shows a loading indicator in the trigger and dropdown body.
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

    /// Configures dropdown width behavior (`false`, `true`, or fixed pixel width).
    pub fn fit_input_width(mut self, mode: impl Into<SelectV2FitWidth>) -> Self {
        self.fit_input_width = mode.into();
        self
    }

    /// Sets explicit fixed dropdown width in logical points (`:fit-input-width="440"`).
    pub fn fit_input_width_px(mut self, width: f32) -> Self {
        self.fit_input_width = SelectV2FitWidth::Fixed(width.max(60.0));
        self
    }

    /// Sets popper placement relative to trigger (default [`Placement::BottomStart`]).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets virtual dropdown viewport height in logical points (default `274.0`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self
    }

    /// Sets uniform virtual row height in logical points (default `34.0`).
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = Some(height.max(16.0));
        self
    }

    /// Sets overscan row count rendered above and below the viewport (default `4`).
    pub fn overscan(mut self, rows: usize) -> Self {
        self.overscan = rows;
        self
    }

    /// Keeps the virtual list [`OverlayScrollBar`] permanently visible when overflowing.
    pub fn scrollbar_always_on(mut self, always: bool) -> Self {
        self.scrollbar_always_on = always;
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

    /// Defines string values treated as empty (default `vec![""]`). Pass `vec![]` to allow `""`
    /// as a valid selected option such as `"All"`.
    pub fn empty_values(mut self, values: impl IntoIterator<Item = String>) -> Self {
        self.empty_values = values.into_iter().collect();
        self
    }

    /// Convenience for allowing `""` as a valid selectable value.
    pub fn allow_empty_value(mut self, allow: bool) -> Self {
        if allow {
            self.empty_values.retain(|v| !v.is_empty());
        } else if !self.empty_values.iter().any(String::is_empty) {
            self.empty_values.push(String::new());
        }
        self
    }

    /// Explicit value emitted on clear (`value-on-clear`; defaults to `None`).
    pub fn value_on_clear(mut self, val: Option<String>) -> Self {
        self.value_on_clear = val;
        self
    }

    /// Custom header element rendered above the virtualized list.
    pub fn header(mut self, header: El) -> Self {
        self.header = Some(header);
        self
    }

    /// Custom footer element rendered below the virtualized list.
    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    /// Leading prefix element inside trigger chrome.
    pub fn prefix(mut self, prefix: El) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// Custom option row body renderer `(cx, option, is_selected) -> El`.
    pub fn option_renderer(
        mut self,
        f: impl Fn(&UiCtx, &SelectV2Option, bool) -> El + 'static,
    ) -> Self {
        self.option_renderer = Some(Rc::new(f));
        self
    }

    /// Custom selected label renderer `(cx, option) -> El`.
    pub fn label_renderer(mut self, f: impl Fn(&UiCtx, &SelectV2Option) -> El + 'static) -> Self {
        self.label_renderer = Some(Rc::new(f));
        self
    }

    /// Custom selected tag renderer in `multiple` mode `(cx, option) -> El`.
    pub fn tag_renderer(mut self, f: impl Fn(&UiCtx, &SelectV2Option) -> El + 'static) -> Self {
        self.tag_renderer = Some(Rc::new(f));
        self
    }

    /// Custom loading indicator renderer `(cx) -> El`.
    pub fn loading_renderer(mut self, f: impl Fn(&UiCtx) -> El + 'static) -> Self {
        self.loading_renderer = Some(Rc::new(f));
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

    /// Typed option creation callback (`allow_create`).
    pub fn on_create<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_create = Some(Rc::new(move |s: StateAccess<'_>, val, _| {
            f(s.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased option creation callback (`allow_create`).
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

    /// Attaches a [`PartModifiers<SelectV2Part>`] collection.
    pub fn parts(mut self, parts: PartModifiers<SelectV2Part>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`SelectV2Part`].
    pub fn map_part(
        mut self,
        part: SelectV2Part,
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

    /// Builds a standalone virtualized option menu card using [`MenuSurfaceCard`].
    pub fn build_options_card(&self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let metrics = select_v2_metrics(theme, size, self.item_height);
        let state = read_or_seed_state(
            cx.store(),
            cx.scope(),
            &self.key,
            self.multiple,
            self.default_value.as_deref(),
            &self.default_values,
        );
        let (rows, _) = flatten_options(
            self.options.as_slice(),
            &state.created_options,
            "",
            self.filterable,
            self.allow_create,
            self.remote,
        );
        let selected_single = self.value.as_ref().unwrap_or(&state.single_value);
        let selected_multi = self.values.as_ref().unwrap_or(&state.multi_values);
        let total = rows.len();
        let total_h = total as f32 * metrics.item_h;
        let eff_h = self.height.min(total_h.max(metrics.item_h));
        let (win_start, win_end) = compute_virtual_window(
            total,
            state.scroll_offset_y,
            eff_h,
            metrics.item_h,
            self.overscan,
        );

        let mut card = MenuSurfaceCard::new(format!("{}/menu-card", self.key))
            .min_width(self.width.unwrap_or(SELECT_V2_FALLBACK_WIDTH))
            .max_height(self.height + MENU_PAD_Y * 2.0)
            .py(MENU_PAD_Y)
            .gap(0.0)
            .swallow_press(true);

        if win_start > 0 {
            card = card.child(
                el().key(format!("{}/card-spacer-top", self.key))
                    .w_full()
                    .h(win_start as f32 * metrics.item_h)
                    .shrink_by(0.0),
            );
        }
        for flat in &rows[win_start..win_end] {
            match flat {
                FlatRow::GroupHeader { nav_id, label } => {
                    let lbl = text(label.clone())
                        .font(TextStyle::new(metrics.group_font_size, 400.0).lh(metrics.item_h))
                        .color(theme.text_color_secondary)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x();
                    card = card.child(
                        menu_group_header(
                            format!("{}/card-ghdr-{nav_id}", self.key),
                            lbl,
                            metrics.option_px,
                            0.0,
                        )
                        .h(metrics.item_h)
                        .center_y(),
                    );
                }
                FlatRow::Option {
                    nav_id,
                    option,
                    disabled,
                    ..
                } => {
                    let id = option.identity();
                    let is_selected = if self.multiple {
                        selected_multi.iter().any(|v| v == id)
                    } else {
                        selected_single.as_deref() == Some(id)
                    };
                    let pal = MenuRowPalette::option(theme, is_selected, *disabled);
                    let fg = pal.resolved_fg(false);
                    let font = TextStyle::new(
                        metrics.font_size,
                        if is_selected { 700.0 } else { 400.0 },
                    )
                    .lh(metrics.item_h);
                    card = card.child(
                        MenuRow::new(format!("{}/card-opt-{nav_id}", self.key), pal)
                            .role("option")
                            .label(option.label.clone())
                            .height(metrics.item_h)
                            .px(metrics.option_px)
                            .radius(0.0)
                            .clip_x(true)
                            .disabled(*disabled)
                            .a11y_selected(is_selected)
                            .focusable(false)
                            .focus_ring_width(0.0)
                            .child(
                                text(option.label.clone())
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
        }
        if win_end < total {
            card = card.child(
                el().key(format!("{}/card-spacer-bottom", self.key))
                    .w_full()
                    .h((total - win_end) as f32 * metrics.item_h)
                    .shrink_by(0.0),
            );
        }
        card.build(theme)
    }

    /// Builds the interactive virtualized `SelectV2` widget against the unified [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let status = self.status.or_else(|| cx.field_status());
        let disabled = self.disabled || cx.field_disabled();
        let metrics = select_v2_metrics(theme, size, self.item_height);

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/popup");
        let vp_key = format!("{popup_key}/viewport");
        let focus_key = format!("{key}/focus");
        let search_key = format!("{key}/search");
        let sb_key = format!("{key}/scrollbar");
        let open_controlled = self.open.is_some();

        let state = read_or_seed_state(
            &store,
            &scope,
            &key,
            self.multiple,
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

        let has_value = if self.multiple {
            !current_multi.is_empty()
        } else {
            current_single
                .as_deref()
                .is_some_and(|v| !self.empty_values.iter().any(|e| e == v))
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

        let _ = (&self.props_map, &self.value_key);

        let options_rc = self.options.into_rc();
        let flat_cache_key = format!("{key}/flat-cache");
        let (flat_rows, has_any_source_options) = if is_open {
            cached_flatten_options(
                &store,
                &scope,
                &flat_cache_key,
                &options_rc,
                &state.created_options,
                &state.filter_query,
                self.filterable,
                self.allow_create,
                self.remote,
            )
        } else {
            (Rc::new(Vec::new()), !options_rc.is_empty())
        };

        let trigger_rect = store
            .get_or_insert_with(&scope, &trigger_key, SelectV2TriggerRect::default)
            .0;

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

        let cfg = SelectionCfg {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            vp_key: vp_key.clone(),
            focus_key: focus_key.clone(),
            multiple: self.multiple,
            multiple_limit: self.multiple_limit,
            single_controlled: self.value.is_some(),
            multi_controlled: self.values.is_some(),
            open_controlled,
            reserve_keyword: self.reserve_keyword,
            value_on_clear: self.value_on_clear.clone(),
            item_h: metrics.item_h,
            list_h: self.height,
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
                options: options_rc.as_slice(),
                created_options: &state.created_options,
                placeholder: &placeholder,
                metrics,
                label_renderer: self.label_renderer.as_ref(),
                tag_renderer: self.tag_renderer.as_ref(),
                cfg: &cfg,
            },
            cx,
        );
        let selection_el = self
            .parts
            .apply_part(SelectV2Part::Selection, selection_el, theme);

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
                cfg: &cfg,
            },
            cx,
        );
        let suffix_el = self.parts.apply_part(SelectV2Part::Suffix, suffix_el, theme);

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
                Rc::clone(&options_rc),
                state.created_options.clone(),
                state.filter_query.clone(),
                self.filterable,
                self.allow_create,
                self.remote,
                Rc::clone(&flat_rows),
                cfg.clone(),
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

        // Compose trigger-rect tracking (`PopupDismiss::attach_outside_press`) and trigger-width
        // measurement (`PopperFrame` width modes) into ONE `on_layout_any` slot.
        let rect_writer = Rc::clone(&trigger_rect);
        let obs_store = store.clone();
        let obs_scope = scope.clone();
        let obs_key = trigger_key.clone();
        let _ = obs_store.trigger_width(&obs_scope, &obs_key);
        trigger_el = trigger_el.on_layout_any(move |rect, tx| {
            rect_writer.set(rect);
            let width_changed = rect[2].is_finite()
                && rect[2] > 0.0
                && obs_store.set_trigger_width(&obs_scope, &obs_key, rect[2]);
            if !(is_open && width_changed) {
                tx.live_only();
            }
        });
        trigger_el = self
            .parts
            .apply_part(SelectV2Part::Trigger, trigger_el, theme);

        // --- Floating Virtualized Dropdown Popup ---
        if is_open {
            let focus_state = store
                .get::<MenuFocusState>(&scope, &focus_key)
                .unwrap_or_default();
            let is_kb_mode = focus_state.is_keyboard_mode();
            let mut popup_children: Vec<El> = Vec::new();

            if let Some(header_el) = self.header {
                let hdr = el()
                    .key(format!("{popup_key}/header"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(header_el);
                popup_children.push(self.parts.apply_part(SelectV2Part::Header, hdr, theme));
            }

            if self.filterable {
                let search_placeholder = locale.common.search.clone();
                let search_kb = build_search_key_handler(
                    Rc::clone(&flat_rows),
                    self.default_first_option,
                    self.multiple,
                    current_multi.clone(),
                    cfg.clone(),
                    close_handler.clone(),
                );
                let st_ime = store.clone();
                let sc_ime = scope.clone();
                let k_ime = key.clone();
                let fk_ime = focus_key.clone();
                let on_filter_ime = self.on_filter.clone();
                let default_first_ime = self.default_first_option;
                let opts_ime = Rc::clone(&options_rc);
                let allow_create_ime = self.allow_create;
                let remote_ime = self.remote;
                let vp_ime = vp_key.clone();

                let on_clear_search = {
                    let st_c = store.clone();
                    let sc_c = scope.clone();
                    let k_c = key.clone();
                    let fk_c = focus_key.clone();
                    let of_c = self.on_filter.clone();
                    let vp_c = vp_key.clone();
                    TxHandler::from_erased(move |mut s, tx| {
                        st_c.update(&sc_c, &k_c, SelectV2State::default, |st| {
                            st.filter_query.clear();
                            st.scroll_offset_y = 0.0;
                            st.scroll_window_start = 0;
                            st.selection.set_cursor(None);
                        });
                        st_c.update(&sc_c, &fk_c, MenuFocusState::default, |f| {
                            f.kb_active_id = None;
                        });
                        tx.scroll_to_instant(&vp_c, 0.0, 0.0);
                        if let Some(cb) = &of_c {
                            cb(s.reborrow(), "", tx);
                        }
                    })
                };

                let search_box = PopupSearchBox::new(
                    search_key,
                    state.filter_query.clone(),
                    search_placeholder,
                )
                .label(locale.common.search.clone())
                .clear_label(locale.common.clear.clone())
                .clear_focusable(false)
                .clear_preserve_focus(true)
                .preserve_focus_on_press(true)
                .on_key(search_kb)
                .on_escape(escape_close.clone())
                .on_clear(on_clear_search)
                .on_ime_commit(Rc::new(move |committed: &str, tx: &mut Tx| {
                    let mut next_q = String::new();
                    let mut created = Vec::new();
                    st_ime.update(&sc_ime, &k_ime, SelectV2State::default, |st| {
                        st.filter_query.push_str(committed);
                        st.scroll_offset_y = 0.0;
                        st.scroll_window_start = 0;
                        next_q = st.filter_query.clone();
                        created = st.created_options.clone();
                    });
                    tx.scroll_to_instant(&vp_ime, 0.0, 0.0);
                    if default_first_ime {
                        let (vis, _) = flatten_options(
                            &opts_ime,
                            &created,
                            &next_q,
                            true,
                            allow_create_ime,
                            remote_ime,
                        );
                        let first = vis.iter().position(|r| !r.is_disabled());
                        let first_id = first.map(|i| vis[i].nav_id().to_owned());
                        st_ime.update(&sc_ime, &k_ime, SelectV2State::default, |st| {
                            st.selection.set_cursor(first);
                        });
                        st_ime.update(&sc_ime, &fk_ime, MenuFocusState::default, |f| {
                            f.kb_active_id = first_id;
                        });
                    }
                    let _ = &on_filter_ime;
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
                popup_children.push(
                    self.parts
                        .apply_part(SelectV2Part::Search, search_wrap, theme),
                );
            }

            let list_el = build_virtual_list(
                VirtualListParams {
                    popup_key: &popup_key,
                    vp_key: &vp_key,
                    sb_key: &sb_key,
                    loading: self.loading,
                    loading_text: &loading_text,
                    loading_renderer: self.loading_renderer.as_ref(),
                    no_match_text: &no_match_text,
                    no_data_text: &no_data_text,
                    has_query: !state.filter_query.is_empty(),
                    has_any_source_options,
                    rows: &flat_rows,
                    scroll_offset_y: state.scroll_offset_y,
                    scroll_window_start: state.scroll_window_start,
                    pending_scroll_y: state.pending_scroll_y,
                    height: self.height,
                    overscan: self.overscan,
                    scrollbar_always_on: self.scrollbar_always_on,
                    multiple: self.multiple,
                    multiple_limit: self.multiple_limit,
                    current_single: current_single.as_deref(),
                    current_multi: &current_multi,
                    focus_state: &focus_state,
                    is_kb_mode,
                    metrics,
                    option_renderer: self.option_renderer.as_ref(),
                    cfg: &cfg,
                    parts: &self.parts,
                },
                cx,
            );
            popup_children.push(self.parts.apply_part(SelectV2Part::List, list_el, theme));

            if let Some(footer_el) = self.footer {
                let ftr = el()
                    .key(format!("{popup_key}/footer"))
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                    .child(footer_el);
                popup_children.push(self.parts.apply_part(SelectV2Part::Footer, ftr, theme));
            }

            let width_mode = match self.fit_input_width {
                SelectV2FitWidth::Off => PopupWidthMode::MinTrigger,
                SelectV2FitWidth::MatchTrigger => PopupWidthMode::MatchTrigger,
                SelectV2FitWidth::Fixed(w) => PopupWidthMode::Fixed(w),
            };
            let popup_gap = if self.show_arrow {
                SELECT_V2_POPUP_GAP
            } else {
                SELECT_V2_PLAIN_POPUP_GAP
            };

            let mut card = PopperFrame::new(popup_key, trigger_key.clone())
                .placement(self.placement)
                .gap(popup_gap)
                .width_mode(width_mode)
                .fallback_width(self.width.unwrap_or(SELECT_V2_FALLBACK_WIDTH))
                .padding(0.0)
                .child_gap(0.0)
                .role("listbox")
                .label(placeholder)
                .arrow(self.show_arrow)
                .swallow_press(true)
                .preserve_focus_on_press(true)
                .focus_return(trigger_key)
                .on_close(escape_close.clone())
                .children(popup_children)
                .build(cx);

            let kb_popup =
                build_popup_key_handler(Rc::clone(&flat_rows), current_multi, cfg, escape_close);
            card = card.key_layer_handler(kb_popup);
            card = attach_menu_kb_pointer_exit(
                card,
                is_kb_mode,
                store,
                scope,
                focus_key,
                MenuFocusState::default,
                |f| f,
            );
            card = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trigger_rect.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                close_handler,
            );
            card = self.parts.apply_part(SelectV2Part::Popup, card, theme);
            cx.push_popup(card);
        }

        let root = row()
            .key(format!("{key}/root"))
            .w_fit()
            .center_y()
            .child(trigger_el);
        let root = self.parts.apply_part(SelectV2Part::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[derive(Clone)]
struct SelectionCfg {
    store: WidgetStore,
    scope: String,
    key: String,
    vp_key: String,
    focus_key: String,
    multiple: bool,
    multiple_limit: usize,
    single_controlled: bool,
    multi_controlled: bool,
    open_controlled: bool,
    reserve_keyword: bool,
    value_on_clear: Option<String>,
    item_h: f32,
    list_h: f32,
    on_change: Option<SelectV2ChangeFn>,
    on_multi_change: Option<SelectV2MultiChangeFn>,
    on_create: Option<SelectV2CreateFn>,
    on_open_change: Option<SelectV2OpenChangeFn>,
    on_filter: Option<SelectV2FilterFn>,
}

fn read_or_seed_state(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    multiple: bool,
    default_value: Option<&str>,
    default_values: &[String],
) -> SelectV2State {
    if let Some(existing) = store.get::<SelectV2State>(scope, key)
        && existing.initialized
    {
        return existing;
    }
    let seeded = SelectV2State {
        initialized: true,
        open: false,
        single_value: default_value.map(str::to_owned),
        multi_values: default_values.to_vec(),
        filter_query: String::new(),
        created_options: Vec::new(),
        scroll_offset_y: 0.0,
        scroll_window_start: 0,
        pending_scroll_y: None,
        selection: SelectionModel::new(if multiple {
            SelectionMode::Multiple
        } else {
            SelectionMode::Single
        }),
    };
    store.set_silent(scope, key, seeded.clone());
    seeded
}

fn flatten_options(
    options: &[SelectV2Option],
    created: &[(String, String)],
    query: &str,
    filterable: bool,
    allow_create: bool,
    remote: bool,
) -> (Vec<FlatRow>, bool) {
    let trimmed = query.trim();
    let do_filter = filterable && !remote && !trimmed.is_empty();
    let q_lower = if do_filter {
        trimmed.to_lowercase()
    } else {
        String::new()
    };

    let mut rows = Vec::new();
    let mut has_any_source = false;
    let mut exact_exists = false;
    let mut opt_idx: usize = 0;

    let matches = |opt: &SelectV2Option| -> bool {
        if !do_filter {
            return true;
        }
        opt.label.to_lowercase().contains(&q_lower)
            || opt.value.to_lowercase().contains(&q_lower)
            || opt
                .value_key
                .as_deref()
                .is_some_and(|vk| vk.to_lowercase().contains(&q_lower))
    };

    for opt in options {
        if opt.is_group() {
            let group_start = rows.len();
            let mut matched_any = false;
            for child in &opt.options {
                has_any_source = true;
                if child.label == trimmed || child.identity() == trimmed {
                    exact_exists = true;
                }
                if matches(child) {
                    if !matched_any {
                        rows.push(FlatRow::GroupHeader {
                            nav_id: format!("grp-{group_start}"),
                            label: opt.label.clone(),
                        });
                        matched_any = true;
                    }
                    let child_disabled = opt.disabled || child.disabled;
                    rows.push(FlatRow::Option {
                        nav_id: format!("opt-{opt_idx}"),
                        option: child.clone(),
                        disabled: child_disabled,
                        is_create: false,
                    });
                    opt_idx += 1;
                }
            }
        } else {
            has_any_source = true;
            if opt.label == trimmed || opt.identity() == trimmed {
                exact_exists = true;
            }
            if matches(opt) {
                rows.push(FlatRow::Option {
                    nav_id: format!("opt-{opt_idx}"),
                    option: opt.clone(),
                    disabled: opt.disabled,
                    is_create: false,
                });
                opt_idx += 1;
            }
        }
    }

    for (val, lbl) in created {
        has_any_source = true;
        if val == trimmed || lbl == trimmed {
            exact_exists = true;
        }
        let opt = SelectV2Option::new(val.clone(), lbl.clone()).created(true);
        if matches(&opt) {
            let already = rows
                .iter()
                .any(|r| r.option().is_some_and(|o| o.identity() == val.as_str()));
            if !already {
                rows.push(FlatRow::Option {
                    nav_id: format!("opt-{opt_idx}"),
                    option: opt,
                    disabled: false,
                    is_create: false,
                });
                opt_idx += 1;
            }
        }
    }

    if filterable && allow_create && !trimmed.is_empty() && !exact_exists {
        let create_opt = SelectV2Option::new(trimmed.to_owned(), trimmed.to_owned()).created(true);
        rows.insert(
            0,
            FlatRow::Option {
                nav_id: format!("create-{trimmed}"),
                option: create_opt,
                disabled: false,
                is_create: true,
            },
        );
    }

    (rows, has_any_source)
}

fn find_option_by_id(
    options: &[SelectV2Option],
    created: &[(String, String)],
    id: &str,
) -> SelectV2Option {
    for opt in options {
        if opt.is_group() {
            for child in &opt.options {
                if child.identity() == id {
                    return child.clone();
                }
            }
        } else if opt.identity() == id {
            return opt.clone();
        }
    }
    if let Some((v, l)) = created.iter().find(|(v, _)| v == id) {
        return SelectV2Option::new(v.clone(), l.clone()).created(true);
    }
    SelectV2Option::new(id.to_owned(), id.to_owned())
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
    options: &'a [SelectV2Option],
    created_options: &'a [(String, String)],
    placeholder: &'a str,
    metrics: SelectV2Metrics,
    label_renderer: Option<&'a SelectV2SelectedRenderFn>,
    tag_renderer: Option<&'a SelectV2SelectedRenderFn>,
    cfg: &'a SelectionCfg,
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
            let opt = find_option_by_id(p.options, p.created_options, val);
            let id_owned = opt.identity().to_owned();
            let chip = if let Some(render_tag) = p.tag_renderer {
                render_tag(cx, &opt)
            } else if let Some(render_lbl) = p.label_renderer {
                let mut inner = row()
                    .key(format!("{}/tag-{id_owned}", p.key))
                    .h(p.metrics.tag_h)
                    .px(6.0)
                    .gap(4.0)
                    .center_y()
                    .radius(theme.border_radius_base)
                    .fill(theme.fill_color)
                    .child(render_lbl(cx, &opt));
                if !p.disabled {
                    let remove_val = id_owned.clone();
                    let cfg_r = p.cfg.clone();
                    let snap = p.current_multi.to_vec();
                    inner = inner.child(
                        el().key(format!("{}/tag-close-{id_owned}", p.key))
                            .role("button")
                            .label("Remove tag")
                            .size(14.0, 14.0)
                            .center()
                            .radius(7.0)
                            .cursor(Cursor::Pointer)
                            .hover_fill(theme.border_color)
                            .preserve_focus_on_press(true)
                            .on_press(TxHandler::from_erased(move |mut s, tx| {
                                remove_multi_value(&cfg_r, &remove_val, &snap, &mut s, tx);
                            }))
                            .child(
                                text("×")
                                    .font(TextStyle::new(11.0, 600.0))
                                    .color(theme.text_color_secondary),
                            ),
                    );
                }
                inner
            } else {
                let mut tag = SelectionTag::new(opt.label.clone())
                    .key(format!("{}/tag-{id_owned}", p.key))
                    .close_key(format!("{}/tag-close-{id_owned}", p.key))
                    .height(p.metrics.tag_h)
                    .font(tag_font)
                    .disabled(p.disabled);
                if !p.disabled {
                    let remove_val = id_owned;
                    let cfg_r = p.cfg.clone();
                    let snap = p.current_multi.to_vec();
                    tag = tag.on_close(TxHandler::from_erased(move |mut s, tx| {
                        remove_multi_value(&cfg_r, &remove_val, &snap, &mut s, tx);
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
                    .map(|v| find_option_by_id(p.options, p.created_options, v).label)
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
                tags_row = tags_row.child(
                    Tooltip::new(tip_body, overflow_pill)
                        .key(format!("{}/overflow-tip", p.key))
                        .effect(Effect::Light)
                        .placement(Placement::Top)
                        .build(cx),
                );
            } else {
                tags_row = tags_row.child(overflow_pill);
            }
        }
        tags_row
    } else if let Some(val) = p.current_single {
        let opt = find_option_by_id(p.options, p.created_options, val);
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
    metrics: SelectV2Metrics,
    on_clear: Option<TxHandler>,
    cfg: &'a SelectionCfg,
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

struct VirtualListParams<'a> {
    popup_key: &'a str,
    vp_key: &'a str,
    sb_key: &'a str,
    loading: bool,
    loading_text: &'a str,
    loading_renderer: Option<&'a SelectV2LoadingRenderFn>,
    no_match_text: &'a str,
    no_data_text: &'a str,
    has_query: bool,
    has_any_source_options: bool,
    rows: &'a [FlatRow],
    scroll_offset_y: f32,
    scroll_window_start: usize,
    pending_scroll_y: Option<f32>,
    height: f32,
    overscan: usize,
    scrollbar_always_on: bool,
    multiple: bool,
    multiple_limit: usize,
    current_single: Option<&'a str>,
    current_multi: &'a [String],
    focus_state: &'a MenuFocusState,
    is_kb_mode: bool,
    metrics: SelectV2Metrics,
    option_renderer: Option<&'a SelectV2OptionRenderFn>,
    cfg: &'a SelectionCfg,
    parts: &'a PartModifiers<SelectV2Part>,
}

fn build_virtual_list(p: VirtualListParams<'_>, cx: &UiCtx) -> El {
    let theme = cx.theme();

    if p.loading {
        let body = if let Some(render_loading) = p.loading_renderer {
            render_loading(cx)
        } else {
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
            row()
                .gap(8.0)
                .center()
                .child(spin_wrap)
                .child(
                    text(p.loading_text.to_owned())
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
        };
        return el()
            .key(format!("{}/loading-state", p.popup_key))
            .w_full()
            .py(18.0)
            .px(16.0)
            .center()
            .child(body);
    }

    if p.rows.is_empty() {
        let empty_msg = if p.has_query || p.has_any_source_options {
            p.no_match_text
        } else {
            p.no_data_text
        };
        return el()
            .key(format!("{}/empty", p.popup_key))
            .w_full()
            .py(12.0)
            .px(16.0)
            .center()
            .child(
                text(empty_msg.to_owned())
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            );
    }

    let total = p.rows.len();
    let item_h = p.metrics.item_h;
    let total_h = total as f32 * item_h;
    let eff_h = p.height.min(total_h.max(item_h));
    let scroll_y = p
        .pending_scroll_y
        .unwrap_or(p.scroll_offset_y)
        .clamp(0.0, (total_h - eff_h).max(0.0));

    let (win_start, win_end) =
        compute_virtual_window(total, scroll_y, eff_h, item_h, p.overscan);
    let top_spacer_h = win_start as f32 * item_h;
    let bot_spacer_h = total.saturating_sub(win_end) as f32 * item_h;

    let at_limit = p.multiple && p.multiple_limit > 0 && p.current_multi.len() >= p.multiple_limit;

    let mut content = col()
        .key(format!("{}/content", p.popup_key))
        .w_full()
        .gap(0.0)
        .hover_motion_within(Anim::INSTANT, Anim::INSTANT)
        .child(
            el().key(format!("{}/spacer-top", p.popup_key))
                .w_full()
                .h(top_spacer_h)
                .shrink_by(0.0),
        );

    for (rel_idx, flat) in p.rows[win_start..win_end].iter().enumerate() {
        let abs_idx = win_start + rel_idx;
        match flat {
            FlatRow::GroupHeader { nav_id, label } => {
                let lbl = text(label.clone())
                    .font(TextStyle::new(p.metrics.group_font_size, 400.0).lh(item_h))
                    .color(theme.text_color_secondary)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x();
                let hdr = menu_group_header(
                    format!("{}/ghdr-{nav_id}", p.popup_key),
                    lbl,
                    p.metrics.option_px,
                    0.0,
                )
                .h(item_h)
                .center_y()
                .role("presentation");
                content = content.child(p.parts.apply_part(SelectV2Part::GroupHeader, hdr, theme));
            }
            FlatRow::Option {
                nav_id,
                option,
                disabled,
                is_create,
            } => {
                let row_el = build_option_row(
                    p.popup_key,
                    abs_idx,
                    nav_id,
                    option,
                    *disabled,
                    *is_create,
                    p.multiple,
                    at_limit,
                    p.current_single,
                    p.current_multi,
                    p.focus_state,
                    p.is_kb_mode,
                    p.metrics,
                    p.option_renderer,
                    p.cfg,
                    cx,
                );
                content = content.child(p.parts.apply_part(SelectV2Part::OptionRow, row_el, theme));
            }
        }
    }

    content = content.child(
        el().key(format!("{}/spacer-bottom", p.popup_key))
            .w_full()
            .h(bot_spacer_h)
            .shrink_by(0.0),
    );

    let visibility = if p.scrollbar_always_on {
        ScrollBarVisibility::Always
    } else {
        ScrollBarVisibility::Optional
    };
    let sb_style = OverlayScrollBarStyle::listy(theme);
    let handles = get_or_init_overlay_scrollbar_handles(cx.store(), cx.scope(), p.sb_key);
    handles.configure(ScrollBarConfig {
        visibility,
        allow_v: true,
        allow_h: false,
        split_axes: false,
        gutter_h: false,
        insets: Default::default(),
        style: sb_style,
    });
    if p.pending_scroll_y.is_some() {
        p.cfg.store.update_in_place_silent(
            &p.cfg.scope,
            &p.cfg.key,
            SelectV2State::default,
            |st| {
                st.pending_scroll_y = None;
            },
        );
    }

    let h_sync = Rc::clone(&handles);
    let st_v = p.cfg.store.clone();
    let sc_v = p.cfg.scope.clone();
    let k_v = p.cfg.key.clone();
    let last_start = p.scroll_window_start;
    let viewport = col()
        .key(p.vp_key.to_owned())
        .w_full()
        .h(eff_h)
        .min_w(0.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .chain_scroll_offset(move |pos: ScrollPos| {
            h_sync.sync(pos);
        })
        .chain_scroll_offset_handler(move |_: StateAccess<'_>, pos: ScrollPos, tx: &mut Tx| {
            let offset_y = pos.offset[1].max(0.0);
            let vp_h = pos.viewport[1].max(eff_h);
            let vis_rows = ((vp_h / item_h).ceil() as usize).max(1);
            let max_start = total.saturating_sub(vis_rows);
            let next_start = ((offset_y / item_h).floor() as usize).min(max_start);
            if next_start == last_start {
                tx.live_only();
                return;
            }
            st_v.update(&sc_v, &k_v, SelectV2State::default, |st| {
                st.scroll_window_start = next_start;
                st.scroll_offset_y = offset_y;
            });
        })
        .child(content);

    let h_hov = Rc::clone(&handles);
    let sb_track = build_overlay_scrollbar_track(
        handles,
        1,
        p.popup_key,
        p.vp_key.to_owned(),
        visibility,
        sb_style,
    );
    let sb_track = p.parts.apply_part(SelectV2Part::Scrollbar, sb_track, theme);

    el().key(format!("{}/list-wrap", p.popup_key))
        .w_full()
        .h(eff_h)
        .min_w(0.0)
        .clip_x()
        .clip_y()
        .py(0.0)
        .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
            tx.live_only();
            h_hov.set_area_hovered(hovered);
        })
        .child(viewport)
        .child(sb_track)
}

#[allow(clippy::too_many_arguments)]
fn build_option_row(
    popup_key: &str,
    row_index: usize,
    nav_id: &str,
    opt: &SelectV2Option,
    base_disabled: bool,
    is_create: bool,
    multiple: bool,
    at_limit: bool,
    current_single: Option<&str>,
    current_multi: &[String],
    focus_state: &MenuFocusState,
    is_kb_mode: bool,
    metrics: SelectV2Metrics,
    shared_renderer: Option<&SelectV2OptionRenderFn>,
    cfg: &SelectionCfg,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let id = opt.identity();
    let is_selected = if multiple {
        current_multi.iter().any(|v| v == id)
    } else {
        current_single == Some(id)
    };
    let eff_disabled = base_disabled || (at_limit && !is_selected);
    let active = focus_state.is_row_active(0, nav_id);
    let pal = MenuRowPalette::option(theme, is_selected, eff_disabled);
    let fg = pal.resolved_fg(active);
    let font_weight = if is_selected { 700.0 } else { 400.0 };
    let font = TextStyle::new(metrics.font_size, font_weight).lh(metrics.item_h);

    let mut content: Vec<El> = Vec::new();
    let renderer = opt.render_content.as_ref().or(shared_renderer);
    if let Some(render_fn) = renderer
        && !is_create
    {
        content.push(
            el().grow(1.0)
                .min_w(0.0)
                .clip_x()
                .child(render_fn(cx, opt, is_selected)),
        );
    } else {
        let mut left = row().grow(1.0).min_w(0.0).gap(8.0).center_y().clip_x();
        if is_create {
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
                    .font(TextStyle::new(metrics.tag_font_size, 400.0).lh(metrics.item_h))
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
        .height(metrics.item_h)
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
        let cfg_c = cfg.clone();
        let multi_snap = current_multi.to_vec();
        row_el = row_el.on_press(TxHandler::from_erased(move |mut s, tx| {
            apply_option_selection(&cfg_c, row_index, &opt_c, is_create, &multi_snap, &mut s, tx);
        }));
    }

    row_el
}

fn remove_multi_value(
    cfg: &SelectionCfg,
    remove_id: &str,
    controlled_snapshot: &[String],
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    let next_vals = if cfg.multi_controlled {
        controlled_snapshot
            .iter()
            .filter(|v| v.as_str() != remove_id)
            .cloned()
            .collect::<Vec<_>>()
    } else {
        let mut next = Vec::new();
        cfg.store
            .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
                st.multi_values.retain(|v| v != remove_id);
                next = st.multi_values.clone();
            });
        next
    };
    if let Some(cb) = &cfg.on_multi_change {
        cb(s.reborrow(), &next_vals, tx);
    }
}

fn clear_selection(cfg: &SelectionCfg, s: &mut StateAccess<'_>, tx: &mut Tx) {
    let mut cleared_filter = false;
    cfg.store
        .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
            if cfg.multiple {
                if !cfg.multi_controlled {
                    st.multi_values.clear();
                }
            } else if !cfg.single_controlled {
                st.single_value = cfg.value_on_clear.clone();
            }
            st.selection.clear();
            if !st.filter_query.is_empty() {
                st.filter_query.clear();
                st.scroll_offset_y = 0.0;
                st.scroll_window_start = 0;
                cleared_filter = true;
            }
        });
    if cfg.multiple {
        if let Some(cb) = &cfg.on_multi_change {
            cb(s.reborrow(), &[], tx);
        }
    } else if let Some(cb) = &cfg.on_change {
        let val = cfg.value_on_clear.as_deref().unwrap_or("");
        cb(s.reborrow(), val, tx);
    }
    if cleared_filter {
        tx.scroll_to_instant(&cfg.vp_key, 0.0, 0.0);
        if let Some(cb) = &cfg.on_filter {
            cb(s.reborrow(), "", tx);
        }
    }
}

fn apply_option_selection(
    cfg: &SelectionCfg,
    row_index: usize,
    opt: &SelectV2Option,
    is_create: bool,
    current_multi_snap: &[String],
    s: &mut StateAccess<'_>,
    tx: &mut Tx,
) {
    let id = opt.identity().to_owned();
    let mut next_multi = Vec::new();
    let mut did_create = false;
    let mut cleared_filter = false;
    let mut hit_limit = false;

    cfg.store
        .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
            if is_create && !st.created_options.iter().any(|(v, _)| v == &id) {
                st.created_options.push((id.clone(), opt.label.clone()));
                did_create = true;
            }
            if cfg.multiple {
                if cfg.multi_controlled {
                    let mut next = current_multi_snap.to_vec();
                    if let Some(pos) = next.iter().position(|v| v == &id) {
                        next.remove(pos);
                    } else if cfg.multiple_limit > 0 && next.len() >= cfg.multiple_limit {
                        hit_limit = true;
                    } else {
                        next.push(id.clone());
                    }
                    next_multi = next;
                } else if let Some(pos) = st.multi_values.iter().position(|v| v == &id) {
                    st.multi_values.remove(pos);
                    next_multi = st.multi_values.clone();
                } else if cfg.multiple_limit > 0 && st.multi_values.len() >= cfg.multiple_limit {
                    hit_limit = true;
                } else {
                    st.multi_values.push(id.clone());
                    next_multi = st.multi_values.clone();
                }
                if !hit_limit {
                    st.selection.toggle_item(row_index);
                }
            } else {
                if !cfg.single_controlled {
                    st.single_value = Some(id.clone());
                }
                if !cfg.open_controlled {
                    st.open = false;
                }
                st.selection.select_only(row_index);
            }
            if !cfg.reserve_keyword && !st.filter_query.is_empty() {
                st.filter_query.clear();
                st.scroll_offset_y = 0.0;
                st.scroll_window_start = 0;
                cleared_filter = true;
            }
        });

    if hit_limit {
        tx.live_only();
        return;
    }

    if did_create && let Some(cb) = &cfg.on_create {
        cb(s.reborrow(), &id, tx);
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
            cb(s.reborrow(), &id, tx);
        }
        if let Some(cb) = &cfg.on_open_change {
            cb(s.reborrow(), false, tx);
        }
    }

    if cleared_filter {
        tx.scroll_to_instant(&cfg.vp_key, 0.0, 0.0);
        if let Some(cb) = &cfg.on_filter {
            cb(s.reborrow(), "", tx);
        }
    }
}

fn make_close_handler(
    store: WidgetStore,
    scope: String,
    key: String,
    focus_key: String,
    open_controlled: bool,
    on_open_change: Option<SelectV2OpenChangeFn>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        if !open_controlled {
            store.update(&scope, &key, SelectV2State::default, |st| {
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
    on_open_change: Option<SelectV2OpenChangeFn>,
) -> TxHandler {
    TxHandler::from_erased(move |mut s, tx| {
        let next = !is_open;
        if !open_controlled {
            store.update(&scope, &key, SelectV2State::default, |st| {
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

fn move_cursor_and_scroll(
    rows: &[FlatRow],
    cfg: &SelectionCfg,
    key: &Key,
    tx: &mut Tx,
) -> bool {
    if rows.is_empty() {
        return false;
    }
    let page = ((cfg.list_h / cfg.item_h).floor() as isize).max(1);
    let mut moved_to: Option<usize> = None;
    let mut scroll_target: Option<(f32, usize)> = None;

    cfg.store
        .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
            let is_dis = |i: usize| rows.get(i).is_none_or(FlatRow::is_disabled);
            moved_to = match key {
                Key::Down => st.selection.move_cursor(1, rows.len(), is_dis),
                Key::Up => st.selection.move_cursor(-1, rows.len(), is_dis),
                Key::PageDown => st.selection.move_cursor(page, rows.len(), is_dis),
                Key::PageUp => st.selection.move_cursor(-page, rows.len(), is_dis),
                Key::Home => st.selection.move_cursor_home(rows.len(), is_dis),
                Key::End => st.selection.move_cursor_end(rows.len(), is_dis),
                _ => None,
            };
            if let Some(idx) = moved_to {
                let row_top = idx as f32 * cfg.item_h;
                let row_bot = row_top + cfg.item_h;
                let cur_y = st.scroll_offset_y;
                let max_y = (rows.len() as f32 * cfg.item_h - cfg.list_h).max(0.0);
                let next_y = if row_top < cur_y {
                    row_top
                } else if row_bot > cur_y + cfg.list_h {
                    (row_bot - cfg.list_h).clamp(0.0, max_y)
                } else {
                    cur_y
                };
                if (next_y - cur_y).abs() > 0.5 {
                    let next_start = (next_y / cfg.item_h).floor() as usize;
                    st.scroll_offset_y = next_y;
                    st.scroll_window_start = next_start;
                    scroll_target = Some((next_y, next_start));
                }
            }
        });

    if let Some(idx) = moved_to {
        let id = rows[idx].nav_id().to_owned();
        cfg.store
            .update(&cfg.scope, &cfg.focus_key, MenuFocusState::default, |f| {
                f.kb_active_id = Some(id);
                f.pointer_hovered_id = None;
            });
        if let Some((y, _)) = scroll_target {
            tx.scroll_to_instant(&cfg.vp_key, 0.0, y);
        }
        tx.instant();
        true
    } else {
        false
    }
}

#[allow(clippy::too_many_arguments)]
fn build_trigger_key_handler(
    is_open: bool,
    open_controlled: bool,
    multiple: bool,
    current_single: Option<String>,
    options_rc: Rc<Vec<SelectV2Option>>,
    created_options: Vec<(String, String)>,
    filter_query: String,
    filterable: bool,
    allow_create: bool,
    remote: bool,
    cached_rows: Rc<Vec<FlatRow>>,
    cfg: SelectionCfg,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        let resolve_rows = || -> Rc<Vec<FlatRow>> {
            if !cached_rows.is_empty() || options_rc.is_empty() {
                Rc::clone(&cached_rows)
            } else {
                let (flat, _) = flatten_options(
                    options_rc.as_slice(),
                    &created_options,
                    &filter_query,
                    filterable,
                    allow_create,
                    remote,
                );
                Rc::new(flat)
            }
        };
        match &ev.key {
            Key::Escape if is_open => {
                close_handler.call(s, tx);
                true
            }
            Key::Enter | Key::Down | Key::Up => {
                if !is_open {
                    let rows = resolve_rows();
                    if !open_controlled {
                        cfg.store.update(
                            &cfg.scope,
                            &cfg.key,
                            SelectV2State::default,
                            |st| st.open = true,
                        );
                    }
                    let target_idx = if !multiple
                        && let Some(val) = current_single.as_deref()
                    {
                        rows.iter()
                            .position(|r| {
                                !r.is_disabled()
                                    && r.option().is_some_and(|o| o.identity() == val)
                            })
                            .or_else(|| rows.iter().position(|r| !r.is_disabled()))
                    } else {
                        rows.iter().position(|r| !r.is_disabled())
                    };
                    let target_id = target_idx.map(|i| rows[i].nav_id().to_owned());
                    cfg.store.update(
                        &cfg.scope,
                        &cfg.key,
                        SelectV2State::default,
                        |st| st.selection.set_cursor(target_idx),
                    );
                    cfg.store.update(
                        &cfg.scope,
                        &cfg.focus_key,
                        MenuFocusState::default,
                        |f| {
                            f.reset();
                            f.kb_active_id = target_id;
                        },
                    );
                    if let Some(cb) = &cfg.on_open_change {
                        cb(s.reborrow(), true, tx);
                    }
                    true
                } else {
                    false
                }
            }
            Key::Text(t) if t == " " && !is_open => {
                let rows = resolve_rows();
                if !open_controlled {
                    cfg.store.update(
                        &cfg.scope,
                        &cfg.key,
                        SelectV2State::default,
                        |st| st.open = true,
                    );
                }
                let first = rows.iter().position(|r| !r.is_disabled());
                let first_id = first.map(|i| rows[i].nav_id().to_owned());
                cfg.store
                    .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
                        st.selection.set_cursor(first);
                    });
                cfg.store.update(
                    &cfg.scope,
                    &cfg.focus_key,
                    MenuFocusState::default,
                    |f| {
                        f.reset();
                        f.kb_active_id = first_id;
                    },
                );
                if let Some(cb) = &cfg.on_open_change {
                    cb(s.reborrow(), true, tx);
                }
                true
            }
            _ => false,
        }
    })
}

fn build_popup_key_handler(
    rows: Rc<Vec<FlatRow>>,
    current_multi: Vec<String>,
    cfg: SelectionCfg,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape => {
                close_handler.call(s, tx);
                true
            }
            Key::Down | Key::Up | Key::Home | Key::End | Key::PageDown | Key::PageUp => {
                move_cursor_and_scroll(&rows, &cfg, &ev.key, tx)
            }
            Key::Enter => {
                let mut idx_opt = None;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.key,
                    SelectV2State::default,
                    |st| {
                        idx_opt = st.selection.cursor();
                    },
                );
                if idx_opt.is_none() {
                    let mut hovered = None;
                    cfg.store.update_in_place_silent(
                        &cfg.scope,
                        &cfg.focus_key,
                        MenuFocusState::default,
                        |f| {
                            hovered = f
                                .kb_active_id
                                .clone()
                                .or_else(|| f.pointer_hovered_id.clone());
                        },
                    );
                    if let Some(hid) = hovered {
                        idx_opt = rows.iter().position(|r| r.nav_id() == hid);
                    }
                }
                if let Some(idx) = idx_opt
                    && let Some(row) = rows.get(idx)
                    && !row.is_disabled()
                    && let Some(opt) = row.option()
                {
                    apply_option_selection(
                        &cfg,
                        idx,
                        opt,
                        row.is_create(),
                        &current_multi,
                        &mut s,
                        tx,
                    );
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    })
}

fn build_search_key_handler(
    rows: Rc<Vec<FlatRow>>,
    default_first_option: bool,
    multiple: bool,
    current_multi: Vec<String>,
    cfg: SelectionCfg,
    close_handler: TxHandler,
) -> KeyHandler {
    KeyHandler::from_erased(move |mut s, ev, tx| {
        if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
            return false;
        }
        match &ev.key {
            Key::Escape => {
                let _ = &close_handler;
                false
            }
            Key::Down | Key::Up | Key::Home | Key::End | Key::PageDown | Key::PageUp => {
                move_cursor_and_scroll(&rows, &cfg, &ev.key, tx)
            }
            Key::Enter => {
                let mut idx_opt = None;
                cfg.store.update_in_place_silent(
                    &cfg.scope,
                    &cfg.key,
                    SelectV2State::default,
                    |st| {
                        idx_opt = st.selection.cursor();
                    },
                );
                if idx_opt.is_none() && default_first_option {
                    idx_opt = rows.iter().position(|r| !r.is_disabled());
                }
                if let Some(idx) = idx_opt
                    && let Some(row) = rows.get(idx)
                    && !row.is_disabled()
                    && let Some(opt) = row.option()
                {
                    apply_option_selection(
                        &cfg,
                        idx,
                        opt,
                        row.is_create(),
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
                    .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
                        if !st.filter_query.is_empty() {
                            st.filter_query.pop();
                            st.scroll_offset_y = 0.0;
                            st.scroll_window_start = 0;
                            st.selection.set_cursor(None);
                            next_q = st.filter_query.clone();
                        } else if multiple && !cfg.multi_controlled && !st.multi_values.is_empty() {
                            st.multi_values.pop();
                            next_multi = st.multi_values.clone();
                            removed_tag = true;
                        }
                    });
                tx.scroll_to_instant(&cfg.vp_key, 0.0, 0.0);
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
                    .update(&cfg.scope, &cfg.key, SelectV2State::default, |st| {
                        st.filter_query.push_str(t);
                        st.scroll_offset_y = 0.0;
                        st.scroll_window_start = 0;
                        st.selection.set_cursor(None);
                        next_q = st.filter_query.clone();
                    });
                tx.scroll_to_instant(&cfg.vp_key, 0.0, 0.0);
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
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::theme::ThemeConfig;
    use ep_tokens::ElLocale;

    fn make_options(n: usize) -> Vec<SelectV2Option> {
        const INITIALS: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
        (0..n)
            .map(|i| {
                SelectV2Option::new(
                    format!("Option {}", i + 1),
                    format!("{}{i}", INITIALS[i % 10]),
                )
            })
            .collect()
    }

    fn no_motion_theme() -> ThemeConfig {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        cfg
    }

    #[test]
    fn compute_virtual_window_slices_large_lists_with_overscan() {
        let (s0, e0) = compute_virtual_window(5000, 0.0, 274.0, 34.0, 4);
        assert_eq!(s0, 0);
        assert!(e0 <= 16, "expected small initial window, got {e0}");

        let (s1, e1) = compute_virtual_window(5000, 3400.0, 274.0, 34.0, 4);
        assert_eq!(s1, 96);
        assert!(e1 >= 109 && e1 <= 116, "got ({s1}, {e1})");

        let (s2, e2) = compute_virtual_window(5000, 170_000.0, 274.0, 34.0, 4);
        assert_eq!(e2, 5000);
        assert!(s2 >= 4990, "got ({s2}, {e2})");
    }

    #[test]
    fn five_thousand_options_virtualize_rendered_rows_and_shift_on_scroll() {
        let opts = make_options(5000);
        let mut h = RuneTestHarness::with_config(
            String::new(),
            move |_, cx| {
                let sel = SelectV2::new("v2")
                    .width(240.0)
                    .height(274.0)
                    .item_height(34.0)
                    .overscan(4)
                    .open(true)
                    .options(opts.clone())
                    .build(cx);
                col().w_full().padding(24.0).child(sel)
            },
            (480.0, 460.0),
            no_motion_theme(),
            ElLocale::en_us(),
        );
        h.pump_frames(3, 1.0 / 60.0);
        h.assert_no_duplicate_keys();

        let rendered_opts: Vec<String> = h
            .elements()
            .into_iter()
            .filter_map(|e| {
                e.key.filter(|k| k.starts_with("v2/popup/opt-opt-"))
            })
            .collect();
        assert!(
            rendered_opts.len() > 0 && rendered_opts.len() <= 25,
            "5,000 options must virtualize to O(visible) rows, got {}",
            rendered_opts.len()
        );
        assert!(
            rendered_opts.iter().any(|k| k == "v2/popup/opt-opt-0"),
            "initial window must include row 0"
        );

        // Shift scroll window to row 500 (`y = 500 * 34.0 = 17000.0`).
        SelectV2::scroll_to_index(&h.store(), "", "v2", 500, 34.0, 274.0);
        h.invalidate();
        h.pump_frames(3, 1.0 / 60.0);

        let shifted_opts: Vec<String> = h
            .elements()
            .into_iter()
            .filter_map(|e| {
                e.key.filter(|k| k.starts_with("v2/popup/opt-opt-"))
            })
            .collect();
        assert!(
            shifted_opts.len() > 0 && shifted_opts.len() <= 25,
            "shifted window must stay bounded, got {}",
            shifted_opts.len()
        );
        assert!(
            !shifted_opts.iter().any(|k| k == "v2/popup/opt-opt-0"),
            "row 0 must unmount after scrolling deep into list"
        );
        assert!(
            shifted_opts.iter().any(|k| k == "v2/popup/opt-opt-495"),
            "shifted window must materialize rows near index 500, got {:?}",
            &shifted_opts[..shifted_opts.len().min(6)]
        );
        assert!(h.next_wake().is_none(), "settled virtual popup must be 0-FPS idle");
    }

    #[test]
    fn single_select_escape_and_focus_return_with_zero_idle_fps() {
        #[derive(Default)]
        struct State {
            selected: String,
        }

        let opts = make_options(1000);
        let mut h = RuneTestHarness::with_config(
            State::default(),
            move |_, cx| {
                let sel = SelectV2::new("sv2")
                    .width(240.0)
                    .options(opts.clone())
                    .on_change(|st: &mut State, v| st.selected = v.to_owned())
                    .build(cx);
                col().w_full().padding(24.0).child(sel)
            },
            (480.0, 460.0),
            no_motion_theme(),
            ElLocale::en_us(),
        );
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.next_wake().is_none(), "closed SelectV2 must be 0-FPS idle");

        h.click_key("sv2/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.find("sv2/popup").is_some(), "popup should open");
        assert!(h.next_wake().is_none(), "settled open popup must be 0-FPS idle");

        h.click_key("sv2/popup/opt-opt-2");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert_eq!(h.state().selected, "Option 3");
        assert!(h.find("sv2/popup").is_none(), "single select closes popup");

        // Reopen and press Escape; focus must return to trigger.
        h.click_key("sv2/trigger");
        assert!(h.find("sv2/popup").is_some());
        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.find("sv2/popup").is_none(), "Escape must close popup");
        h.assert_focus_returned("sv2/trigger");
    }

    #[test]
    fn multiple_filter_and_clearable_flow() {
        #[derive(Default)]
        struct State {
            values: Vec<String>,
            clears: usize,
        }

        let opts = make_options(1000);
        let mut h = RuneTestHarness::with_config(
            State::default(),
            move |_, cx| {
                let sel = SelectV2::new("mv2")
                    .width(260.0)
                    .multiple(true)
                    .clearable(true)
                    .filterable(true)
                    .collapse_tags(true)
                    .max_collapse_tags(1)
                    .options(opts.clone())
                    .on_multi_change(|st: &mut State, vs| st.values = vs.to_vec())
                    .on_clear(|st: &mut State| st.clears += 1)
                    .build(cx);
                col().w_full().padding(24.0).child(sel)
            },
            (480.0, 480.0),
            no_motion_theme(),
            ElLocale::en_us(),
        );
        h.pump_frames(2, 1.0 / 60.0);

        h.click_key("mv2/trigger");
        h.click_key("mv2/popup/opt-opt-0");
        h.click_key("mv2/popup/opt-opt-1");
        assert_eq!(h.state().values, vec!["Option 1", "Option 2"]);
        assert!(h.find("mv2/overflow").is_some(), "collapse overflow pill must appear");

        // Filter down to "Option 999".
        h.click_key("mv2/search");
        h.type_text("Option 999");
        h.pump_frames(2, 1.0 / 60.0);
        assert!(
            h.find("mv2/popup/opt-opt-0").is_some(),
            "filtered match must appear at index 0"
        );
        assert!(
            h.find("mv2/popup/opt-opt-5").is_none(),
            "non-matching rows must be filtered out"
        );

        // Close and clear via FieldClearButton.
        h.press_key(Key::Escape);
        h.click_key("mv2/clear");
        assert_eq!(h.state().clears, 1);
        assert!(h.state().values.is_empty());
        assert!(h.find("mv2/popup").is_none(), "clear must not reopen popup");
    }

    #[test]
    fn groups_skip_header_and_disabled_options_and_support_zh_locale() {
        let mut h = RuneTestHarness::with_config(
            String::new(),
            |_, cx| {
                let sel = SelectV2::new("gv2")
                    .width(240.0)
                    .open(true)
                    .option(SelectV2Group::new(
                        "Group 1",
                        vec![
                            SelectV2Option::new("v1", "Disabled 1").disabled(true),
                            SelectV2Option::new("v2", "Enabled 2"),
                        ],
                    ))
                    .on_change(|st: &mut String, v| *st = v.to_owned())
                    .build(cx);
                col().w_full().padding(24.0).child(sel)
            },
            (480.0, 420.0),
            no_motion_theme(),
            ElLocale::zh_cn(),
        );
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.find("gv2/popup/ghdr-grp-0").is_some(), "group header must render");

        // Pressing Down skips header + disabled row and activates Enabled 2 on Enter.
        h.press_key(Key::Down);
        h.press_key(Key::Enter);
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().as_str(), "v2");
    }

    #[test]
    fn options_shared_zero_copy_opens_and_selects_cleanly() {
        let shared = Rc::new(
            (0..2000)
                .map(|i| SelectV2Option::new(format!("k-{i}"), format!("Item {i}")))
                .collect::<Vec<_>>(),
        );
        let mut h = RuneTestHarness::with_config(
            (shared, String::new()),
            |st, cx| {
                col().w_full().padding(16.0).child(
                    SelectV2::new("sv2-sh")
                        .width(240.0)
                        .open(true)
                        .options_shared(Rc::clone(&st.0))
                        .on_change(|s: &mut (Rc<Vec<SelectV2Option>>, String), v| {
                            s.1 = v.to_owned();
                        })
                        .build(cx),
                )
            },
            (480.0, 420.0),
            no_motion_theme(),
            ElLocale::en_us(),
        );
        h.pump_frames(2, 1.0 / 60.0);
        assert!(h.find("sv2-sh/popup/opt-opt-0").is_some());
        h.press_key(Key::Down);
        h.press_key(Key::Enter);
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().1.as_str(), "k-0");
    }
}
