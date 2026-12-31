//! Element Plus `2.14.10` `Autocomplete` & `AutocompleteSuggestion` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/autocomplete/src/{autocomplete.ts,autocomplete.vue}`
//! and `.ref/element-plus/packages/theme-chalk/src/autocomplete.scss`.
//!
//! Built strictly on canonical `ep_primitives::primitives`:
//! - [`FieldChrome`] for 4-variant input chrome, focus halo, and disabled/status styling.
//! - [`FieldClearButton`] for clearable inputs with focus preservation on press.
//! - [`PopperFrame`] (`role="listbox"`) for elevated overlay card, placement, arrow, and
//!   instant hover propagation (`Anim::INSTANT`).
//! - [`MenuRow`] / [`MenuRowPalette::option`] for neutral hover/highlight suggestion rows
//!   (`Spring::NONE` + `Anim::INSTANT`, zero blue substring highlights) with
//!   `.preserve_focus_on_press(true)`.
//! - [`PopupDismiss::attach_outside_press`] for passive non-modal outside-click dismissal
//!   protecting the input bounding box.
//! - [`CircularArc`] (`clock = false`) for the loading indicator when `loading == true`.

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Cursor, EditLens, El, Key, KeyEvent, KeyHandler, Live, LoopSpec,
    ScrollSpec, StateAccess, TextEdit, Tx, TxHandler, col, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::ime::{mirror_slot_text, write_slot_text};
use ep_primitives::primitives::{
    CircularArc, CircularArcCap, FieldChrome, FieldClearButton, MenuRow, MenuRowPalette,
    PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode, Slot, menu_divider,
};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, ValidateStatus, Variant};

/// Default suggestion popup scroll container max-height (`--el-autocomplete-suggestion` `280px`).
pub const AUTOCOMPLETE_MAX_HEIGHT: f32 = 280.0;

/// Default suggestion row height matching `autocomplete.scss` (`line-height: 34px`).
pub const AUTOCOMPLETE_ITEM_HEIGHT: f32 = 34.0;

/// Default vertical padding inside `.el-autocomplete-suggestion__wrap` (`padding: 10px 0`).
pub const AUTOCOMPLETE_WRAP_PAD_Y: f32 = 10.0;

/// Default loading row height matching `autocomplete.scss` (`height: 100px`).
pub const AUTOCOMPLETE_LOADING_HEIGHT: f32 = 100.0;

const ARROW_POPUP_GAP: f32 = 10.0;
const PLAIN_POPUP_GAP: f32 = 4.0;
const DEFAULT_FALLBACK_WIDTH: f32 = 220.0;
const DEFAULT_LOADING_ARC_FRAC: f32 = 0.72;
const DEFAULT_LOADING_PERIOD_SECS: f64 = 2.0;

/// Semantic sub-parts of [`Autocomplete`] customizable via [`PartModifiers<AutocompletePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AutocompletePart {
    Root,
    Input,
    Popper,
    Header,
    List,
    Option,
    Loading,
    Footer,
}

/// Callback invoked when a suggestion item is selected via click or `Enter`.
pub type AutocompleteSelectFn = Rc<dyn Fn(StateAccess<'_>, &AutocompleteSuggestion, &mut Tx)>;

/// Callback invoked when the input text changes or a value is selected/cleared.
pub type AutocompleteTextFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Dynamic suggestion resolver mirroring Element Plus `fetch-suggestions(queryString)`.
pub type FetchSuggestionsFn = Rc<dyn Fn(&str) -> Vec<AutocompleteSuggestion>>;

/// Controlled popup visibility change callback.
pub type AutocompleteOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Custom item template renderer `(item, highlighted, cx) -> El`.
pub type AutocompleteItemRenderer =
    Rc<dyn Fn(&AutocompleteSuggestion, bool, &UiCtx) -> El>;

/// Single suggestion entry for [`Autocomplete`], mirroring Element Plus `AutocompleteDataItem`
/// (`value` key default plus optional link/meta metadata, disabled, and divider flags).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutocompleteSuggestion {
    /// Display and insertion value (`item[valueKey]`, default key `"value"`).
    pub value: String,
    /// Optional secondary URL/link metadata (used in official Element Plus docs demos).
    pub link: Option<String>,
    /// Optional secondary description text.
    pub meta: Option<String>,
    /// Prevents selection and skips this item during keyboard traversal.
    pub disabled: bool,
    /// Renders a horizontal divider line above this suggestion row.
    pub divided: bool,
}

impl AutocompleteSuggestion {
    /// Creates an enabled suggestion entry with display/insertion `value`.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            link: None,
            meta: None,
            disabled: false,
            divided: false,
        }
    }

    /// Creates a suggestion with `value` and secondary `link` metadata.
    pub fn with_link(value: impl Into<String>, link: impl Into<String>) -> Self {
        Self::new(value).link(link)
    }

    /// Creates a suggestion with `value` and secondary `meta` description.
    pub fn with_meta(value: impl Into<String>, meta: impl Into<String>) -> Self {
        Self::new(value).meta(meta)
    }

    /// Attaches optional URL/link metadata.
    pub fn link(mut self, link: impl Into<String>) -> Self {
        self.link = Some(link.into());
        self
    }

    /// Attaches optional secondary description text.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Marks this suggestion as disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders a horizontal divider above this suggestion (`li.divider`).
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// Case-insensitive prefix filter matching the official Element Plus autocomplete demos
    /// (`item.value.toLowerCase().indexOf(query.toLowerCase()) === 0`).
    pub fn prefix_match(&self, query: &str) -> bool {
        if query.is_empty() {
            return true;
        }
        let val = self.value.to_lowercase();
        let q = query.to_lowercase();
        val.starts_with(&q)
    }
}

impl From<&str> for AutocompleteSuggestion {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for AutocompleteSuggestion {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

/// Internal runtime state persisted in [`ep_primitives::WidgetStore`] keyed by `(scope, key)`.
#[derive(Clone, Debug)]
struct AutocompleteStoreState {
    activated: bool,
    highlighted_idx: Option<usize>,
    /// Updated exclusively via `update_in_place_silent` + `tx.live_only()`.
    /// Never read inside `view()` — consulted solely as keyboard-navigation handoff anchor.
    pointer_hovered_idx: Option<usize>,
    fallback_text: String,
    fallback_initialized: bool,
    trigger_rect: Live<[f32; 4]>,
}

impl Default for AutocompleteStoreState {
    fn default() -> Self {
        Self {
            activated: false,
            highlighted_idx: None,
            pointer_hovered_idx: None,
            fallback_text: String::new(),
            fallback_initialized: false,
            trigger_rect: Live::new([0.0; 4]),
        }
    }
}

/// Element Plus `2.14.10` `Autocomplete` input with anchored suggestion listbox.
pub struct Autocomplete {
    key: Option<String>,
    value: Option<String>,
    default_value: String,
    edit: Option<(TextEdit, EditLens)>,
    suggestions: Vec<AutocompleteSuggestion>,
    fetch_suggestions: Option<FetchSuggestionsFn>,
    placeholder: Option<String>,
    aria_label: Option<String>,
    size: Option<ComponentSize>,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: Option<bool>,
    readonly: bool,
    clearable: bool,
    trigger_on_focus: bool,
    highlight_first_item: bool,
    select_when_unmatched: bool,
    fit_input_width: bool,
    loop_navigation: bool,
    placement: Placement,
    show_arrow: bool,
    loading: bool,
    hide_loading: bool,
    max_height: f32,
    width: Option<f32>,
    open: Option<bool>,
    prefix: Option<El>,
    suffix: Option<El>,
    header: Option<Slot>,
    footer: Option<Slot>,
    loading_slot: Option<Slot>,
    item_renderer: Option<AutocompleteItemRenderer>,
    on_select: Option<AutocompleteSelectFn>,
    on_input: Option<AutocompleteTextFn>,
    on_change: Option<AutocompleteTextFn>,
    on_clear: Option<TxHandler>,
    on_focus: Option<TxHandler>,
    on_blur: Option<TxHandler>,
    on_open_change: Option<AutocompleteOpenChangeFn>,
    parts: PartModifiers<AutocompletePart>,
}

impl Default for Autocomplete {
    fn default() -> Self {
        Self::new()
    }
}

impl Autocomplete {
    /// Creates an [`Autocomplete`] builder with official Element Plus `2.14.10` defaults:
    /// `trigger_on_focus = true`, `highlight_first_item = false`, `loop_navigation = true`,
    /// `placement = BottomStart`, `show_arrow = true`, `max_height = 280.0`.
    pub fn new() -> Self {
        Self {
            key: None,
            value: None,
            default_value: String::new(),
            edit: None,
            suggestions: Vec::new(),
            fetch_suggestions: None,
            placeholder: None,
            aria_label: None,
            size: None,
            variant: Variant::Outlined,
            status: None,
            disabled: None,
            readonly: false,
            clearable: false,
            trigger_on_focus: true,
            highlight_first_item: false,
            select_when_unmatched: false,
            fit_input_width: false,
            loop_navigation: true,
            placement: Placement::BottomStart,
            show_arrow: true,
            loading: false,
            hide_loading: false,
            max_height: AUTOCOMPLETE_MAX_HEIGHT,
            width: None,
            open: None,
            prefix: None,
            suffix: None,
            header: None,
            footer: None,
            loading_slot: None,
            item_renderer: None,
            on_select: None,
            on_input: None,
            on_change: None,
            on_clear: None,
            on_focus: None,
            on_blur: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix (recommended for multi-instance pages and tests).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Controlled string value (`modelValue`).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Optional controlled string value.
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = value;
        self
    }

    /// Initial text when uncontrolled.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Binds this input to an app-owned [`TextEdit`] and type-erased [`EditLens`] for native IME,
    /// caret navigation, selection, and clipboard editing.
    pub fn edit(mut self, edit: &TextEdit, lens: EditLens) -> Self {
        self.edit = Some((edit.clone(), lens));
        self
    }

    /// Static suggestion list filtered by case-insensitive prefix match against the live query.
    pub fn suggestions(
        mut self,
        items: impl IntoIterator<Item = AutocompleteSuggestion>,
    ) -> Self {
        self.suggestions = items.into_iter().collect();
        self
    }

    /// Dynamic suggestion resolver (`fetch-suggestions`).
    pub fn fetch_suggestions(
        mut self,
        f: impl Fn(&str) -> Vec<AutocompleteSuggestion> + 'static,
    ) -> Self {
        self.fetch_suggestions = Some(Rc::new(f));
        self
    }

    /// Sets lazy placeholder text (`None` resolves to empty string in `.build(cx)`).
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Sets optional placeholder text lazily (`None` keeps the default).
    pub fn placeholder_opt(mut self, placeholder: Option<String>) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Explicit accessible label for the combobox textbox.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Component size (`Large` 40px / `Default` 32px / `Small` 24px); inherits `Form` scope.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Field visual variant (`Outlined`, `Filled`, `Underlined`, `Borderless`).
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Validation status override; inherits `FormItem` scope when `None`.
    pub fn status(mut self, status: ValidateStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Disables interaction and popup opening (inherits `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Makes the input read-only and suppresses focus-triggered suggestion opening.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// Displays a [`FieldClearButton`] when non-empty and enabled.
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Whether to display suggestions immediately when the input receives focus (default `true`).
    pub fn trigger_on_focus(mut self, trigger: bool) -> Self {
        self.trigger_on_focus = trigger;
        self
    }

    /// Whether to highlight the first enabled suggestion when suggestions appear (default `false`).
    pub fn highlight_first_item(mut self, highlight: bool) -> Self {
        self.highlight_first_item = highlight;
        self
    }

    /// Emits `on_select` with the current raw input value on `Enter` when no suggestion is highlighted.
    pub fn select_when_unmatched(mut self, select: bool) -> Self {
        self.select_when_unmatched = select;
        self
    }

    /// Matches popup width exactly to the input width when `true`; otherwise uses trigger width as `min_w`.
    pub fn fit_input_width(mut self, fit: bool) -> Self {
        self.fit_input_width = fit;
        self
    }

    /// Whether ArrowUp / ArrowDown wrap around list boundaries (default `true`).
    pub fn loop_navigation(mut self, loop_nav: bool) -> Self {
        self.loop_navigation = loop_nav;
        self
    }

    /// Suggestion popup placement (default `Placement::BottomStart`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Shows or hides the S-curve popper pointer arrow (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Displays the loading state inside the suggestion popup when open (default `false`).
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Hides the loading indicator while `loading` is `true`.
    pub fn hide_loading(mut self, hide: bool) -> Self {
        self.hide_loading = hide;
        self
    }

    /// Maximum height of the scrollable suggestion list (default `280.0`).
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height.max(AUTOCOMPLETE_ITEM_HEIGHT);
        self
    }

    /// Explicit input width in logical points (defaults to `w_full()`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.0));
        self
    }

    /// Controlled suggestion popup visibility override.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Leading affix element placed inside an inheriting affix-color container.
    pub fn prefix(mut self, prefix: El) -> Self {
        self.prefix = Some(prefix);
        self
    }

    /// Trailing affix element placed inside an inheriting affix-color container.
    pub fn suffix(mut self, suffix: El) -> Self {
        self.suffix = Some(suffix);
        self
    }

    /// Custom header slot rendered above the scrollable suggestion list.
    pub fn header(mut self, header: impl Into<Slot>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Custom footer slot rendered below the scrollable suggestion list.
    pub fn footer(mut self, footer: impl Into<Slot>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Custom loading slot replacing the default [`CircularArc`] spinner.
    pub fn loading_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.loading_slot = Some(slot.into());
        self
    }

    /// Custom suggestion item template renderer (`(item, highlighted, cx) -> El`).
    pub fn item_renderer(
        mut self,
        f: impl Fn(&AutocompleteSuggestion, bool, &UiCtx) -> El + 'static,
    ) -> Self {
        self.item_renderer = Some(Rc::new(f));
        self
    }

    /// Invoked when a suggestion is selected via click or `Enter`.
    pub fn on_select<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &AutocompleteSuggestion, &mut Tx) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(move |sa, item, tx| {
            if let Some(s) = sa.cast::<S>() {
                f(s, item, tx);
            }
        }));
        self
    }

    /// Type-erased variant of [`Self::on_select`].
    pub fn on_select_handler(mut self, handler: AutocompleteSelectFn) -> Self {
        self.on_select = Some(handler);
        self
    }

    /// Invoked on input changes, selections, and clears with the next text value.
    pub fn on_input<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_input = Some(Rc::new(move |sa, val, tx| {
            if let Some(s) = sa.cast::<S>() {
                f(s, val, tx);
            }
        }));
        self
    }

    /// Type-erased variant of [`Self::on_input`].
    pub fn on_input_handler(mut self, handler: AutocompleteTextFn) -> Self {
        self.on_input = Some(handler);
        self
    }

    /// Invoked when a value is committed (selection or clear).
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |sa, val, tx| {
            if let Some(s) = sa.cast::<S>() {
                f(s, val, tx);
            }
        }));
        self
    }

    /// Type-erased variant of [`Self::on_change`].
    pub fn on_change_handler(mut self, handler: AutocompleteTextFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Invoked when the clear button resets the input value.
    pub fn on_clear(mut self, handler: TxHandler) -> Self {
        self.on_clear = Some(handler);
        self
    }

    /// Invoked when focus enters the input.
    pub fn on_focus(mut self, handler: TxHandler) -> Self {
        self.on_focus = Some(handler);
        self
    }

    /// Invoked when focus leaves the input.
    pub fn on_blur(mut self, handler: TxHandler) -> Self {
        self.on_blur = Some(handler);
        self
    }

    /// Invoked when popup visibility transitions.
    pub fn on_open_change_handler(mut self, handler: AutocompleteOpenChangeFn) -> Self {
        self.on_open_change = Some(handler);
        self
    }

    /// Customizes the root element before returning from [`Self::build`].
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts = self.parts.map_root(f);
        self
    }

    /// Customizes a named semantic sub-part (`AutocompletePart`).
    pub fn map_part(
        mut self,
        part: AutocompletePart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Builds the `Autocomplete` field and pushes its anchored suggestion popup onto `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let Autocomplete {
            key,
            value: controlled_str,
            default_value,
            edit,
            suggestions: static_suggestions,
            fetch_suggestions,
            placeholder,
            aria_label,
            size,
            variant,
            status,
            disabled,
            readonly,
            clearable,
            trigger_on_focus,
            highlight_first_item,
            select_when_unmatched,
            fit_input_width,
            loop_navigation,
            placement,
            show_arrow,
            loading,
            hide_loading,
            max_height,
            width,
            open: controlled_open,
            prefix,
            suffix,
            header,
            footer,
            loading_slot,
            item_renderer,
            on_select,
            on_input,
            on_change,
            on_clear,
            on_focus,
            on_blur,
            on_open_change,
            parts,
        } = self;

        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = key.unwrap_or_else(|| "autocomplete".to_owned());
        let input_key = key.clone();
        let box_key = format!("{key}/box");
        let popup_key = format!("{key}/popper");
        let clear_key = format!("{key}/clear");

        let size = size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let status = status.or_else(|| cx.field_status());
        let disabled = disabled.unwrap_or(false) || cx.field_disabled();
        let placeholder = placeholder.unwrap_or_default();
        let aria_label = aria_label.unwrap_or_else(|| {
            if !placeholder.is_empty() {
                placeholder.clone()
            } else {
                String::from("Autocomplete")
            }
        });
        let clear_label = cx.locale().common.clear.clone();
        let pal = FieldChrome::palette(theme, variant, status, disabled);

        // Keep closed trigger width entry alive across GC epochs.
        let _ = store.trigger_width(&scope, &box_key);

        let state = store.get_or_insert_with(&scope, &key, AutocompleteStoreState::default);
        let trigger_rect_live = state.trigger_rect.clone();

        // Determine editing backend: explicit EditLens -> pooled TextEdit -> store fallback.
        let (edit_snap, active_lens, is_pooled) = if let Some((ed, lens)) = edit {
            (Some(ed), Some(lens), false)
        } else if controlled_str.is_none() && cx.has_text_edit_pool() {
            let seed = TextEdit::new(default_value.clone());
            let snap = cx.resolve_pooled_text_edit(&input_key, &seed);
            let lens = cx.pooled_text_edit_lens(&input_key, seed);
            let has_lens = lens.is_some();
            (Some(snap), lens, has_lens)
        } else {
            (None, None, false)
        };

        let live_query = if let Some(ref v) = controlled_str {
            v.clone()
        } else if let Some(ref ed) = edit_snap {
            ed.text.clone()
        } else if state.fallback_initialized {
            state.fallback_text.clone()
        } else {
            default_value
        };

        let show_loading = loading && !hide_loading;
        let suggestions = if disabled || readonly {
            Vec::new()
        } else if let Some(ref fetcher) = fetch_suggestions {
            fetcher(&live_query)
        } else {
            static_suggestions
                .iter()
                .filter(|item| item.prefix_match(&live_query))
                .cloned()
                .collect()
        };
        let query_allows_open = trigger_on_focus || !live_query.is_empty();
        let is_open_state = controlled_open.unwrap_or_else(|| state.activated && query_allows_open);
        let has_content = show_loading || !suggestions.is_empty();
        let suggestion_visible = !disabled && !readonly && is_open_state && has_content;

        let active_idx = if show_loading || suggestions.is_empty() {
            None
        } else {
            state.highlighted_idx.and_then(|idx| {
                if idx < suggestions.len() && !suggestions[idx].disabled {
                    Some(idx)
                } else {
                    first_enabled_index(&suggestions)
                }
            })
        };
        let is_kb_mode = active_idx.is_some();

        let close_handler = {
            let (st, sc, k, oc) = (
                store.clone(),
                scope.clone(),
                key.clone(),
                on_open_change.clone(),
            );
            let was_open = suggestion_visible;
            TxHandler::from_erased(move |sa, tx| {
                st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                    s.activated = false;
                    s.highlighted_idx = None;
                    s.pointer_hovered_idx = None;
                });
                if was_open && let Some(ref cb) = oc {
                    cb(sa, false, tx);
                }
                tx.instant();
            })
        };

        let make_select_handler = |item: AutocompleteSuggestion| -> TxHandler {
            let (st, sc, k, ik) = (
                store.clone(),
                scope.clone(),
                key.clone(),
                input_key.clone(),
            );
            let lens_c = active_lens.clone();
            let controlled = controlled_str.is_some();
            let on_input = on_input.clone();
            let on_change = on_change.clone();
            let on_select = on_select.clone();
            let on_open_change = on_open_change.clone();
            TxHandler::from_erased(move |mut sa, tx| {
                let next_val = item.value.clone();
                apply_text_write(
                    sa.reborrow(),
                    &st,
                    &sc,
                    &k,
                    &ik,
                    lens_c.as_ref(),
                    is_pooled,
                    controlled,
                    &next_val,
                );
                st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                    s.activated = false;
                    s.highlighted_idx = None;
                    s.pointer_hovered_idx = None;
                });
                if let Some(ref cb) = on_input {
                    cb(sa.reborrow(), &next_val, tx);
                }
                if let Some(ref cb) = on_change {
                    cb(sa.reborrow(), &next_val, tx);
                }
                if let Some(ref cb) = on_select {
                    cb(sa.reborrow(), &item, tx);
                }
                if let Some(ref cb) = on_open_change {
                    cb(sa.reborrow(), false, tx);
                }
                tx.instant();
            })
        };

        let key_handler = {
            let (st, sc, k, ik) = (
                store.clone(),
                scope.clone(),
                key.clone(),
                input_key.clone(),
            );
            let items = suggestions.clone();
            let lens_c = active_lens.clone();
            let use_text_input = edit_snap.is_some() && active_lens.is_some();
            let cur_query = live_query.clone();
            let controlled = controlled_str.is_some();
            let on_input = on_input.clone();
            let on_change = on_change.clone();
            let on_select = on_select.clone();
            let on_open_change = on_open_change.clone();

            KeyHandler::from_erased(move |mut sa, ev: &KeyEvent, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                    return false;
                }
                if readonly {
                    return false;
                }
                let snap = st.get_or_insert_with(&sc, &k, AutocompleteStoreState::default);
                let anchor = snap.highlighted_idx.or(snap.pointer_hovered_idx);
                match &ev.key {
                    Key::Down => {
                        if !suggestion_visible {
                            if trigger_on_focus || !cur_query.is_empty() {
                                st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                    s.activated = true;
                                    s.highlighted_idx = first_enabled_index(&items);
                                    s.pointer_hovered_idx = None;
                                });
                                if let Some(ref cb) = on_open_change {
                                    cb(sa, true, tx);
                                }
                                tx.instant();
                                return true;
                            }
                            return false;
                        }
                        if let Some(next_idx) = step_highlight(&items, anchor, 1, loop_navigation) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(next_idx);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::Up => {
                        if !suggestion_visible {
                            return false;
                        }
                        if let Some(next_idx) = step_highlight(&items, anchor, -1, loop_navigation) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(next_idx);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::Home => {
                        if !suggestion_visible {
                            return false;
                        }
                        if let Some(first) = first_enabled_index(&items) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(first);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::End => {
                        if !suggestion_visible {
                            return false;
                        }
                        if let Some(last) = last_enabled_index(&items) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(last);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::PageUp => {
                        if !suggestion_visible {
                            return false;
                        }
                        if let Some(next_idx) = step_highlight_by(&items, anchor, -10) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(next_idx);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::PageDown => {
                        if !suggestion_visible {
                            return false;
                        }
                        if let Some(next_idx) = step_highlight_by(&items, anchor, 10) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.highlighted_idx = Some(next_idx);
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::Enter => {
                        if suggestion_visible
                            && let Some(idx) = active_idx
                            && let Some(chosen) = items.get(idx).cloned()
                            && !chosen.disabled
                        {
                            let next_val = chosen.value.clone();
                            apply_text_write(
                                sa.reborrow(),
                                &st,
                                &sc,
                                &k,
                                &ik,
                                lens_c.as_ref(),
                                is_pooled,
                                controlled,
                                &next_val,
                            );
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = false;
                                s.highlighted_idx = None;
                                s.pointer_hovered_idx = None;
                            });
                            if let Some(ref cb) = on_input {
                                cb(sa.reborrow(), &next_val, tx);
                            }
                            if let Some(ref cb) = on_change {
                                cb(sa.reborrow(), &next_val, tx);
                            }
                            if let Some(ref cb) = on_select {
                                cb(sa.reborrow(), &chosen, tx);
                            }
                            if let Some(ref cb) = on_open_change {
                                cb(sa.reborrow(), false, tx);
                            }
                            tx.instant();
                            return true;
                        }
                        if select_when_unmatched {
                            let custom_item = AutocompleteSuggestion::new(cur_query.clone());
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = false;
                                s.highlighted_idx = None;
                                s.pointer_hovered_idx = None;
                            });
                            if let Some(ref cb) = on_select {
                                cb(sa.reborrow(), &custom_item, tx);
                            }
                            if let Some(ref cb) = on_open_change {
                                cb(sa.reborrow(), false, tx);
                            }
                            tx.instant();
                            return true;
                        }
                        if !suggestion_visible && (trigger_on_focus || !cur_query.is_empty()) {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = true;
                                s.highlighted_idx = highlight_first_item.then_some(0);
                                s.pointer_hovered_idx = None;
                            });
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::Escape => {
                        if suggestion_visible {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = false;
                                s.highlighted_idx = None;
                                s.pointer_hovered_idx = None;
                            });
                            if let Some(ref cb) = on_open_change {
                                cb(sa, false, tx);
                            }
                            tx.instant();
                            return true;
                        }
                        false
                    }
                    Key::Tab => {
                        if suggestion_visible {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = false;
                                s.highlighted_idx = None;
                                s.pointer_hovered_idx = None;
                            });
                            if let Some(ref cb) = on_open_change {
                                cb(sa, false, tx);
                            }
                        }
                        false
                    }
                    Key::Text(t) => {
                        if use_text_input {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = true;
                                s.highlighted_idx = highlight_first_item.then_some(0);
                                s.pointer_hovered_idx = None;
                            });
                            if let Some(ref cb) = on_input {
                                let mut next = cur_query.clone();
                                next.push_str(t);
                                cb(sa, &next, tx);
                            }
                            false
                        } else {
                            let mut next = cur_query.clone();
                            next.push_str(t);
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = true;
                                s.highlighted_idx = highlight_first_item.then_some(0);
                                s.pointer_hovered_idx = None;
                                if !controlled {
                                    s.fallback_text = next.clone();
                                    s.fallback_initialized = true;
                                }
                            });
                            if !controlled {
                                mirror_slot_text(&st, &sc, &ik, &next);
                            }
                            if let Some(ref cb) = on_input {
                                cb(sa, &next, tx);
                            }
                            tx.instant();
                            true
                        }
                    }
                    Key::Backspace | Key::Delete => {
                        if use_text_input {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = true;
                                s.highlighted_idx = highlight_first_item.then_some(0);
                                s.pointer_hovered_idx = None;
                            });
                            false
                        } else {
                            let mut next = cur_query.clone();
                            if matches!(ev.key, Key::Backspace) {
                                next.pop();
                            }
                            let keep_open = trigger_on_focus || !next.is_empty();
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = keep_open;
                                s.highlighted_idx = if keep_open && highlight_first_item {
                                    Some(0)
                                } else {
                                    None
                                };
                                s.pointer_hovered_idx = None;
                                if !controlled {
                                    s.fallback_text = next.clone();
                                    s.fallback_initialized = true;
                                }
                            });
                            if !controlled {
                                mirror_slot_text(&st, &sc, &ik, &next);
                            }
                            if let Some(ref cb) = on_input {
                                cb(sa, &next, tx);
                            }
                            tx.instant();
                            true
                        }
                    }
                    _ => false,
                }
            })
        };

        // Inner editable control (genuine `rune::text_input` or store-backed fallback textbox).
        let font = theme.font_base();
        let inner_input = if let (Some(ed), Some(lens)) = (edit_snap, active_lens.clone()) {
            let mut ti = text_input(&ed, font)
                .key(input_key.clone())
                .role("combobox")
                .label(aria_label.clone())
                .single_line()
                .h_full()
                .align_y(rune::Align::Center)
                .color(pal.text_color)
                .caret(pal.text_color, theme.primary.base.alpha(0.22))
                .placeholder(placeholder.clone(), theme.text_color_placeholder)
                .expanded(suggestion_visible)
                .on_edit_handler(lens);
            if disabled {
                ti = ti.disabled(true);
            } else {
                if readonly {
                    ti = ti.read_only(true);
                }
                ti = ti.chain_on_key_preview_handler(key_handler);
            }
            ti
        } else {
            let display_text = if live_query.is_empty() {
                text(placeholder.clone())
                    .w_full()
                    .min_w(0.0)
                    .truncate()
                    .font(font)
                    .color(theme.text_color_placeholder)
            } else {
                text(live_query.clone())
                    .w_full()
                    .min_w(0.0)
                    .truncate()
                    .font(font)
                    .color(pal.text_color)
            };
            let focus_target = input_key.clone();
            let mut fb = row()
                .key(input_key.clone())
                .role("combobox")
                .label(aria_label)
                .w_full()
                .h_full()
                .center_y()
                .clip_x()
                .expanded(suggestion_visible)
                .cursor(if disabled {
                    Cursor::NotAllowed
                } else {
                    Cursor::Text
                })
                .focusable(!disabled)
                .child(display_text);
            if disabled {
                fb = fb.disabled(true);
            } else {
                fb = fb
                    .focus_on_press()
                    .on_press(TxHandler::any(move |tx| {
                        tx.focus(&focus_target, false);
                    }))
                    .on_key_handler(key_handler);
            }
            fb
        };

        let inner_input = parts.apply_part(AutocompletePart::Input, inner_input, theme);

        let show_clear = clearable && !disabled && !readonly && !live_query.is_empty();
        let mut field_row = row().w_full().h_full().gap(6.0).center_y();
        if let Some(prefix_el) = prefix {
            field_row = field_row.child(
                row()
                    .shrink_by(0.0)
                    .center_y()
                    .color(pal.affix_color)
                    .child(prefix_el),
            );
        }
        field_row = field_row.child(inner_input.grow(1.0).min_w(0.0));
        if show_clear {
            let (st, sc, k, ik) = (
                store.clone(),
                scope.clone(),
                key.clone(),
                input_key.clone(),
            );
            let lens_c = active_lens.clone();
            let controlled = controlled_str.is_some();
            let on_input = on_input.clone();
            let on_change = on_change.clone();
            let on_clear = on_clear.clone();
            let on_open_change = on_open_change.clone();
            let was_open = suggestion_visible;
            let clear_btn = FieldClearButton::new(clear_key, clear_label)
                .preserve_focus_on_press(true)
                .on_press(TxHandler::from_erased(move |mut sa, tx| {
                    apply_text_write(
                        sa.reborrow(),
                        &st,
                        &sc,
                        &k,
                        &ik,
                        lens_c.as_ref(),
                        is_pooled,
                        controlled,
                        "",
                    );
                    st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                        s.activated = false;
                        s.highlighted_idx = None;
                        s.pointer_hovered_idx = None;
                    });
                    if let Some(ref cb) = on_input {
                        cb(sa.reborrow(), "", tx);
                    }
                    if let Some(ref cb) = on_change {
                        cb(sa.reborrow(), "", tx);
                    }
                    if let Some(ref cb) = on_clear {
                        cb.call(sa.reborrow(), tx);
                    }
                    if was_open && let Some(ref cb) = on_open_change {
                        cb(sa.reborrow(), false, tx);
                    }
                    tx.instant();
                }))
                .build(cx);
            field_row = field_row.child(clear_btn);
        }
        if let Some(suffix_el) = suffix {
            field_row = field_row.child(
                row()
                    .shrink_by(0.0)
                    .center_y()
                    .color(pal.affix_color)
                    .child(suffix_el),
            );
        }

        let mut chrome = FieldChrome::new(&key)
            .variant(variant)
            .size(size)
            .status(status)
            .disabled(disabled)
            .track_focus_within(!disabled);
        if let Some(w) = width {
            chrome = chrome.width(w);
        }
        let mut field_box = chrome.shell(field_row, cx);

        if !disabled {
            let (st, sc, k) = (store.clone(), scope.clone(), key.clone());
            let was_open = suggestion_visible;
            let on_open_change = on_open_change.clone();
            field_box = field_box.chain_on_focus_within_change_handler(BoolHandler::from_erased(
                move |mut sa, within, tx| {
                    let mut changed = false;
                    if within {
                        if trigger_on_focus && !readonly {
                            st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                                s.activated = true;
                                s.highlighted_idx = highlight_first_item.then_some(0);
                                s.pointer_hovered_idx = None;
                            });
                            changed = true;
                            if let Some(ref cb) = on_open_change {
                                cb(sa.reborrow(), true, tx);
                            }
                        }
                        if let Some(ref cb) = on_focus {
                            changed = true;
                            cb.call(sa.reborrow(), tx);
                        }
                    } else {
                        st.update(&sc, &k, AutocompleteStoreState::default, |s| {
                            if s.activated
                                || s.highlighted_idx.is_some()
                                || s.pointer_hovered_idx.is_some()
                            {
                                changed = true;
                            }
                            s.activated = false;
                            s.highlighted_idx = None;
                            s.pointer_hovered_idx = None;
                        });
                        if let Some(ref cb) = on_blur {
                            changed = true;
                            cb.call(sa.reborrow(), tx);
                        }
                        if was_open && let Some(ref cb) = on_open_change {
                            cb(sa.reborrow(), false, tx);
                        }
                    }
                    if changed {
                        tx.instant();
                    } else {
                        tx.live_only();
                    }
                },
            ));
        }

        // Single layout observer updating both `PopupDismiss` trigger rect and `PopperFrame` width.
        let rect_obs = trigger_rect_live.clone();
        let st_lay = store.clone();
        let sc_lay = scope.clone();
        let bk_lay = box_key.clone();
        field_box = field_box.on_layout_any(move |rect, tx| {
            rect_obs.set(rect);
            let changed = rect[2].is_finite()
                && rect[2] > 0.0
                && st_lay.set_trigger_width(&sc_lay, &bk_lay, rect[2]);
            if !(suggestion_visible && changed) {
                tx.live_only();
            }
        });

        let root_el = parts.apply_root(field_box, theme);

        if suggestion_visible {
            let popup_gap = if show_arrow {
                ARROW_POPUP_GAP
            } else {
                PLAIN_POPUP_GAP
            };
            let width_mode = if fit_input_width {
                PopupWidthMode::MatchTrigger
            } else {
                PopupWidthMode::MinTrigger
            };

            let mut popper = PopperFrame::new(popup_key.clone(), box_key)
                .role("listbox")
                .placement(placement)
                .gap(popup_gap)
                .arrow(show_arrow)
                .width_mode(width_mode)
                .fallback_width(width.unwrap_or(DEFAULT_FALLBACK_WIDTH))
                .padding(0.0)
                .child_gap(0.0)
                .radius(theme.border_radius_base)
                .swallow_press(true)
                .focus_return(input_key.clone())
                .on_close(close_handler.clone());

            if let Some(ref hdr) = header {
                let hdr_el = col()
                    .key(format!("{popup_key}/header"))
                    .w_full()
                    .padding(10.0)
                    .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                    .child(hdr.render_styled(cx, theme.font_base(), theme.text_color_regular));
                popper = popper.child(parts.apply_part(AutocompletePart::Header, hdr_el, theme));
            }

            let mut list_wrap = col()
                .key(format!("{popup_key}/list"))
                .w_full()
                .py(AUTOCOMPLETE_WRAP_PAD_Y)
                .max_h(max_height)
                .scroll(ScrollSpec { stick_bottom: false });

            if show_loading {
                let loading_el =
                    build_loading_row(loading_slot.as_ref(), &parts, &popup_key, cx);
                list_wrap = list_wrap.child(loading_el);
            } else {
                for (idx, item) in suggestions.iter().enumerate() {
                    if item.divided {
                        list_wrap = list_wrap.child(menu_divider(
                            format!("{popup_key}/div-{idx}"),
                            theme.dark,
                            6.0,
                            theme,
                        ));
                    }
                    let is_highlighted = active_idx == Some(idx);
                    let row_pal = MenuRowPalette::option(theme, false, item.disabled);
                    let row_content = if let Some(ref renderer) = item_renderer {
                        renderer(item, is_highlighted, cx)
                    } else {
                        text(item.value.clone())
                            .grow(1.0)
                            .min_w(0.0)
                            .truncate()
                            .clip_x()
                            .font(theme.font_base())
                            .color(row_pal.fg)
                    };
                    let mut row_builder = MenuRow::new(format!("{popup_key}/opt-{idx}"), row_pal)
                        .role("option")
                        .label(item.value.clone())
                        .px(20.0)
                        .radius(0.0)
                        .clip_x(true)
                        .active(is_highlighted)
                        .suppress_hover(is_kb_mode && !is_highlighted)
                        .disabled(item.disabled)
                        .a11y_selected(is_highlighted)
                        .focusable(false)
                        .focus_ring_width(0.0)
                        .preserve_focus_on_press(true)
                        .child(row_content);
                    if item_renderer.is_some() {
                        row_builder = row_builder.py(7.0);
                    } else {
                        row_builder = row_builder.min_height(AUTOCOMPLETE_ITEM_HEIGHT);
                    }
                    let mut row_el = row_builder.build(theme);

                    if !item.disabled {
                        let st_h = store.clone();
                        let sc_h = scope.clone();
                        let k_h = key.clone();
                        row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(
                            move |_, inside, tx| {
                                if inside {
                                    let mut cleared_kb = false;
                                    st_h.update_in_place_silent(
                                        &sc_h,
                                        &k_h,
                                        AutocompleteStoreState::default,
                                        |s| {
                                            s.pointer_hovered_idx = Some(idx);
                                            if s.highlighted_idx.take().is_some() {
                                                cleared_kb = true;
                                            }
                                        },
                                    );
                                    if cleared_kb {
                                        st_h.update(
                                            &sc_h,
                                            &k_h,
                                            AutocompleteStoreState::default,
                                            |_| {},
                                        );
                                        tx.instant();
                                    } else {
                                        tx.live_only();
                                    }
                                } else {
                                    st_h.update_in_place_silent(
                                        &sc_h,
                                        &k_h,
                                        AutocompleteStoreState::default,
                                        |s| {
                                            if s.pointer_hovered_idx == Some(idx) {
                                                s.pointer_hovered_idx = None;
                                            }
                                        },
                                    );
                                    tx.live_only();
                                }
                            },
                        ));
                        row_el = row_el.on_press(make_select_handler(item.clone()));
                    }
                    list_wrap =
                        list_wrap.child(parts.apply_part(AutocompletePart::Option, row_el, theme));
                }
            }

            popper = popper.child(parts.apply_part(AutocompletePart::List, list_wrap, theme));

            if let Some(ref ftr) = footer {
                let ftr_el = col()
                    .key(format!("{popup_key}/footer"))
                    .w_full()
                    .padding(10.0)
                    .border_sides([1.0, 0.0, 0.0, 0.0], theme.border_color_lighter)
                    .child(ftr.render_styled(cx, theme.font_base(), theme.text_color_regular));
                popper = popper.child(parts.apply_part(AutocompletePart::Footer, ftr_el, theme));
            }

            let card = parts.apply_part(AutocompletePart::Popper, popper.build(cx), theme);
            let popup = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trigger_rect_live.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                close_handler,
            );
            cx.push_popup(popup);
        }

        root_el
    }
}

fn build_loading_row(
    loading_slot: Option<&Slot>,
    parts: &PartModifiers<AutocompletePart>,
    popup_key: &str,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let loading_key = format!("{popup_key}/loading");
    let graphic = if let Some(slot) = loading_slot {
        slot.render_el(cx)
    } else {
        let arc = CircularArc::new(22.0, DEFAULT_LOADING_ARC_FRAC)
            .stroke_width(2.0)
            .cap(CircularArcCap::Round)
            .trail_color(Color::TRANSPARENT)
            .active_color(theme.text_color_secondary)
            .build_ctx(cx);
        let mut spin_wrap = el()
            .key(format!("{loading_key}/spinner"))
            .size(22.0, 22.0)
            .center()
            .origin(0.5, 0.5)
            .child(arc);
        if theme.motion {
            spin_wrap = spin_wrap.looping(LoopSpec::rotation(DEFAULT_LOADING_PERIOD_SECS));
        }
        spin_wrap
    };

    let container = row()
        .key(loading_key)
        .w_full()
        .h(AUTOCOMPLETE_LOADING_HEIGHT)
        .center()
        .color(theme.text_color_secondary)
        .child(graphic);
    parts.apply_part(AutocompletePart::Loading, container, theme)
}

#[allow(clippy::too_many_arguments)]
fn apply_text_write(
    sa: StateAccess<'_>,
    store: &ep_primitives::store::WidgetStore,
    scope: &str,
    key: &str,
    input_key: &str,
    lens: Option<&EditLens>,
    is_pooled: bool,
    controlled: bool,
    next_val: &str,
) {
    if is_pooled {
        write_slot_text(store, scope, input_key, next_val);
    } else if let Some(lens) = lens
        && let Some(ed) = lens.try_call(sa)
    {
        ed.text.clear();
        ed.text.push_str(next_val);
        let end = ed.text.len();
        ed.anchor = end;
        ed.focus = end;
        ed.cancel_composition();
    }
    if !controlled {
        store.update(scope, key, AutocompleteStoreState::default, |s| {
            s.fallback_text = next_val.to_owned();
            s.fallback_initialized = true;
        });
        if !is_pooled {
            mirror_slot_text(store, scope, input_key, next_val);
        }
    }
}

fn first_enabled_index(items: &[AutocompleteSuggestion]) -> Option<usize> {
    items.iter().position(|it| !it.disabled)
}

fn last_enabled_index(items: &[AutocompleteSuggestion]) -> Option<usize> {
    items.iter().rposition(|it| !it.disabled)
}

fn step_highlight(
    items: &[AutocompleteSuggestion],
    current: Option<usize>,
    delta: isize,
    loop_navigation: bool,
) -> Option<usize> {
    let enabled: Vec<usize> = items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| (!it.disabled).then_some(i))
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let pos = match current.and_then(|cur| enabled.iter().position(|&i| i == cur)) {
        Some(p) => {
            if loop_navigation {
                (p as isize + delta).rem_euclid(enabled.len() as isize) as usize
            } else {
                (p as isize + delta).clamp(0, enabled.len() as isize - 1) as usize
            }
        }
        None if delta >= 0 => 0,
        None => enabled.len() - 1,
    };
    Some(enabled[pos])
}

fn step_highlight_by(
    items: &[AutocompleteSuggestion],
    current: Option<usize>,
    delta: isize,
) -> Option<usize> {
    let enabled: Vec<usize> = items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| (!it.disabled).then_some(i))
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let base = current
        .and_then(|cur| enabled.iter().position(|&i| i == cur))
        .unwrap_or(0) as isize;
    let target = (base + delta).clamp(0, enabled.len() as isize - 1) as usize;
    Some(enabled[target])
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn sample_items() -> Vec<AutocompleteSuggestion> {
        vec![
            AutocompleteSuggestion::with_link("vue", "https://github.com/vuejs/vue"),
            AutocompleteSuggestion::with_link("element", "https://github.com/ElemeFE/element"),
            AutocompleteSuggestion::with_link("cooking", "https://github.com/ElemeFE/cooking"),
            AutocompleteSuggestion::with_link("vuex", "https://github.com/vuejs/vuex"),
            AutocompleteSuggestion::with_link("vue-router", "https://github.com/vuejs/vue-router"),
            AutocompleteSuggestion::with_link("babel", "https://github.com/babel/babel"),
        ]
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn el_by_key<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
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
    fn unit_highlight_navigation_and_filtering() {
        let mut items = sample_items();
        items[1].disabled = true;

        assert!(items[0].prefix_match("V"));
        assert!(items[3].prefix_match("vue"));
        assert!(!items[2].prefix_match("vue"));
        assert!(items[5].prefix_match(""));

        assert_eq!(first_enabled_index(&items), Some(0));
        assert_eq!(last_enabled_index(&items), Some(5));
        // Skips disabled index 1.
        assert_eq!(step_highlight(&items, Some(0), 1, true), Some(2));
        assert_eq!(step_highlight(&items, Some(2), -1, true), Some(0));
        // Wrap-around vs non-looping.
        assert_eq!(step_highlight(&items, Some(5), 1, true), Some(0));
        assert_eq!(step_highlight(&items, Some(0), -1, true), Some(5));
        assert_eq!(step_highlight(&items, Some(5), 1, false), Some(5));
        assert_eq!(step_highlight(&items, Some(0), -1, false), Some(0));
        // Page jumps clamp cleanly.
        assert_eq!(step_highlight_by(&items, Some(0), 10), Some(5));
        assert_eq!(step_highlight_by(&items, Some(5), -10), Some(0));
    }

    #[test]
    fn runtime_trigger_on_focus_clearable_and_select_preserve_focus() {
        struct State {
            selected: Option<String>,
            cleared: usize,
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

            let ac_focus = Autocomplete::new()
                .key("ac-focus")
                .suggestions(sample_items())
                .placeholder("Focus input")
                .clearable(true)
                .width(220.0)
                .on_select(|st: &mut State, item, _| st.selected = Some(item.value.clone()))
                .on_clear(TxHandler::new(|st: &mut State, _| st.cleared += 1))
                .build(&ui_cx);

            let ac_input = Autocomplete::new()
                .key("ac-input")
                .suggestions(sample_items())
                .trigger_on_focus(false)
                .placeholder("Type input")
                .width(220.0)
                .build(&ui_cx);

            ElApp::new(col().padding(24.0).gap(16.0).child(ac_focus).child(ac_input))
                .build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                selected: None,
                cleared: 0,
                store: WidgetStore::new(),
            },
            view,
            (520.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(!rt.frame(0.016), "settled autocomplete must stay 0-FPS idle");
        assert!(!has_key(&rt, "ac-focus/popper"));

        // Focusing `trigger_on_focus(true)` opens popup immediately.
        click_key(&mut rt, "ac-focus");
        assert!(has_key(&rt, "ac-focus/popper"));
        assert!(has_key(&rt, "ac-focus/popper/opt-0"));

        // Selecting a row updates value, fires on_select, closes popup, and preserves focus.
        click_key(&mut rt, "ac-focus/popper/opt-0");
        assert_eq!(rt.state.selected.as_deref(), Some("vue"));
        assert!(!has_key(&rt, "ac-focus/popper"));
        assert_eq!(rt.presented_focus_key(), Some("ac-focus"));
        assert!(has_key(&rt, "ac-focus/clear"));

        // Clicking clear resets text, fires on_clear, and keeps focus on input.
        click_key(&mut rt, "ac-focus/clear");
        assert_eq!(rt.state.cleared, 1);
        assert!(!has_key(&rt, "ac-focus/clear"));
        assert_eq!(rt.presented_focus_key(), Some("ac-focus"));

        // `trigger_on_focus(false)` does not open on focus until user types.
        click_key(&mut rt, "ac-input");
        assert!(!has_key(&rt, "ac-input/popper"));
        rt.key(KeyEvent::from(Key::Text("v".into())));
        rt.frame(0.016);
        assert!(has_key(&rt, "ac-input/popper"));
        for _ in 0..40 {
            if !rt.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "open static popup must stay 0-FPS idle"
        );
    }

    #[test]
    fn runtime_escape_dismiss_outside_press_and_neutral_highlight() {
        struct State {
            outside_clicks: usize,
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

            let out_btn = el()
                .key("outside-btn")
                .role("button")
                .w(100.0)
                .h(32.0)
                .on_press(|st: &mut State| st.outside_clicks += 1)
                .child(text("Outside"));

            let ac = Autocomplete::new()
                .key("ac-kb")
                .suggestions(sample_items())
                .highlight_first_item(true)
                .width(220.0)
                .build(&ui_cx);

            ElApp::new(row().padding(24.0).gap(24.0).child(ac).child(out_btn)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                outside_clicks: 0,
                store: WidgetStore::new(),
            },
            view,
            (520.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        click_key(&mut rt, "ac-kb");
        assert!(has_key(&rt, "ac-kb/popper"));

        // `highlight_first_item(true)` applies neutral `fill_color_light` (not blue primary).
        let theme = ElTheme::light();
        let row0 = el_by_key(&rt, "ac-kb/popper/opt-0");
        assert_eq!(row0.fill, theme.fill_color_light);
        assert_ne!(row0.fill, theme.primary.light_9);

        // ArrowDown shifts highlight from row 0 to row 1.
        rt.key(KeyEvent::from(Key::Down));
        rt.frame(0.016);
        assert_eq!(el_by_key(&rt, "ac-kb/popper/opt-0").fill, Color::TRANSPARENT);
        assert_eq!(
            el_by_key(&rt, "ac-kb/popper/opt-1").fill,
            theme.fill_color_light
        );

        // Hovering row 2 clears keyboard highlight so never double-highlighted.
        let (rx, ry) = rt.find("ac-kb/popper/opt-2").expect("opt-2");
        rt.pointer_move(rx, ry);
        rt.frame(0.016);
        assert_eq!(el_by_key(&rt, "ac-kb/popper/opt-1").fill, Color::TRANSPARENT);

        // Escape dismisses popup cleanly.
        rt.key(KeyEvent::from(Key::Escape));
        rt.frame(0.016);
        assert!(!has_key(&rt, "ac-kb/popper"));

        // Reopen with ArrowDown, then click outside button -> closes & clicks in 1 click.
        rt.key(KeyEvent::from(Key::Down));
        rt.frame(0.016);
        assert!(has_key(&rt, "ac-kb/popper"));

        click_key(&mut rt, "outside-btn");
        assert!(!has_key(&rt, "ac-kb/popper"));
        assert_eq!(rt.state.outside_clicks, 1);
    }

    #[test]
    fn runtime_header_footer_loading_and_disabled() {
        struct State {
            loading: bool,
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

            let ac = Autocomplete::new()
                .key("ac-hf")
                .suggestions(sample_items())
                .loading(s.loading)
                .header(Slot::text("Header"))
                .footer(Slot::text("Footer"))
                .width(220.0)
                .build(&ui_cx);

            let ac_dis = Autocomplete::new()
                .key("ac-dis")
                .suggestions(sample_items())
                .disabled(true)
                .width(220.0)
                .build(&ui_cx);

            ElApp::new(col().padding(24.0).gap(16.0).child(ac).child(ac_dis)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                loading: true,
                store: WidgetStore::new(),
            },
            view,
            (480.0, 460.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        click_key(&mut rt, "ac-hf");
        assert!(has_key(&rt, "ac-hf/popper/header"));
        assert!(has_key(&rt, "ac-hf/popper/loading"));
        assert!(has_key(&rt, "ac-hf/popper/footer"));

        rt.update(|s, _| s.loading = false);
        rt.frame(0.016);
        assert!(!has_key(&rt, "ac-hf/popper/loading"));
        assert!(has_key(&rt, "ac-hf/popper/opt-0"));
        for _ in 0..40 {
            if !rt.frame(0.016) {
                break;
            }
        }
        assert!(
            !rt.animating() && rt.next_wake().is_none(),
            "settled loaded popup must be 0-FPS idle"
        );

        click_key(&mut rt, "ac-dis");
        assert!(!has_key(&rt, "ac-dis/popper"));
    }

    #[test]
    fn runtime_edit_lens_select_and_clear() {
        struct State {
            ed: TextEdit,
            selected: Option<String>,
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

            let ac = Autocomplete::new()
                .key("ac-ed")
                .edit(&s.ed, EditLens::new(|st: &mut State| &mut st.ed))
                .suggestions(sample_items())
                .clearable(true)
                .width(220.0)
                .on_select(|st: &mut State, item, _| st.selected = Some(item.value.clone()))
                .build(&ui_cx);

            ElApp::new(col().padding(24.0).child(ac)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                ed: TextEdit::new(""),
                selected: None,
                store: WidgetStore::new(),
            },
            view,
            (400.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        click_key(&mut rt, "ac-ed");
        assert!(has_key(&rt, "ac-ed/popper"));

        click_key(&mut rt, "ac-ed/popper/opt-1");
        assert_eq!(rt.state.ed.text, "element");
        assert_eq!(rt.state.selected.as_deref(), Some("element"));
        assert!(!has_key(&rt, "ac-ed/popper"));

        click_key(&mut rt, "ac-ed/clear");
        assert_eq!(rt.state.ed.text, "");
        assert_eq!(rt.presented_focus_key(), Some("ac-ed"));
    }
}
