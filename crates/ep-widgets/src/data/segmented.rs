//! Element Plus `2.14.10` `Segmented` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/segmented/` and
//! `.ref/element-plus/packages/theme-chalk/src/segmented.scss`:
//! - `SegmentedDirection`: `Horizontal` (default) and `Vertical`
//! - `SegmentedOption`: plain text, label/value pair, custom [`Slot`], and per-option `disabled`
//! - `ComponentSize`: `Large` (`40px`), `Default` (`32px`), `Small` (`24px`) respecting `DensityProfile`
//! - Fixed-topology non-overshooting `slide_anim` sliding thumb measured via `on_layout_any`
//!   (snaps on initial mount with zero fly-in; glides on switches; `0 FPS` idle at rest)
//! - Instance-isolated `WidgetStore` uncontrolled state (`cx.store()`, zero `thread_local!`)
//! - Full keyboard navigation (`ArrowLeft`/`ArrowUp`, `ArrowRight`/`ArrowDown`, `Home`, `End`,
//!   `Enter`, `Space`) skipping disabled items, with `.keyboard_focus_only()` on every control
//! - Custom style overrides (`selected_color`, `selected_bg`, `selected_disabled_bg`, `track_bg`,
//!   `border_radius`) and `#default`-equivalent `render_option` slot closure.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::motion::slide_anim;
use ep_primitives::primitives::Slot;
use ep_tokens::types::ComponentSize;
use rune::{
    Anim, Color, Cursor, Curve, Easing, El, Key, KeyEvent, KeyHandler, StateAccess, Tx, TxHandler,
    col, el, row, text,
};

/// Outer track padding matching `$segmented: ('padding': 2px)` in `var.scss`.
pub const SEGMENTED_PADDING: f32 = 2.0;
/// Horizontal item padding for `Large` and `Default` (`0 11px` in `segmented.scss`).
const ITEM_PAD_X_DEFAULT: f32 = 11.0;
/// Horizontal item padding for `Small` (`0 7px` in `segmented.scss`).
const ITEM_PAD_X_SMALL: f32 = 7.0;
/// Vertical item padding for `Large` and `Default` (`11px 11px` in `segmented.scss`).
const ITEM_PAD_Y_DEFAULT: f32 = 11.0;
/// Vertical item padding for `Small` (`7px 7px` in `segmented.scss`).
const ITEM_PAD_Y_SMALL: f32 = 7.0;
/// Layout convergence tolerance in logical pixels to guarantee `0 FPS` idle.
const RECT_EPS: f32 = 0.5;
/// Hover transition duration matching `segmented.scss` crisp feedback.
const HOVER_DURATION: f32 = 0.15;
/// Fallback root key when the caller omits `.key(...)`.
const DEFAULT_SEGMENTED_KEY: &str = "ep-segmented";

/// Type-erased change handler: `(state, value, tx)`.
pub type SegmentedChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// Custom item content renderer matching Element Plus `#default="{ item }"`.
/// Arguments: `(option, is_selected, is_disabled, cx)`.
pub type SegmentedOptionRenderFn = Rc<dyn Fn(&SegmentedOption, bool, bool, &UiCtx) -> El>;

/// Orientation of [`Segmented`] matching Element Plus `SegmentedProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedDirection {
    /// Horizontal strip (`direction="horizontal"`).
    #[default]
    Horizontal,
    /// Vertical stacked strip (`direction="vertical"`).
    Vertical,
}

impl SegmentedDirection {
    /// Returns `true` when laid out horizontally.
    pub const fn is_horizontal(self) -> bool {
        matches!(self, Self::Horizontal)
    }
}

/// Option descriptor matching Element Plus `SegmentedProps['options']`.
#[derive(Clone, Debug)]
pub struct SegmentedOption {
    /// Underlying selection value.
    pub value: String,
    /// Visible label or custom [`Slot`] content.
    pub label: Slot,
    /// Disables selection of this individual option.
    pub disabled: bool,
}

impl SegmentedOption {
    /// Creates an option whose display label and value are identical.
    pub fn new(value: impl Into<String>) -> Self {
        let v = value.into();
        Self {
            label: Slot::text(v.clone()),
            value: v,
            disabled: false,
        }
    }

    /// Creates an option with separate display `label` and `value`.
    pub fn pair(label: impl Into<Slot>, value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// Creates an option with a custom [`Slot`] rendered inside the item.
    pub fn custom(value: impl Into<String>, content: impl Into<Slot>) -> Self {
        Self {
            value: value.into(),
            label: content.into(),
            disabled: false,
        }
    }

    /// Overrides the underlying selection value.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    /// Overrides the display label or custom [`Slot`].
    pub fn label(mut self, label: impl Into<Slot>) -> Self {
        self.label = label.into();
        self
    }

    /// Marks this option as disabled or enabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl From<&str> for SegmentedOption {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl From<String> for SegmentedOption {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&String> for SegmentedOption {
    fn from(value: &String) -> Self {
        Self::new(value.as_str())
    }
}

/// Separate typed wrapper so `resolve_state` for selection never clobbers layout rects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SegmentedSelection(Option<String>);

/// Measured layout state persisted per instance in `WidgetStore` (zero `thread_local!`).
#[derive(Clone, Debug, Default, PartialEq)]
struct SegmentedLayout {
    group_origin: [f32; 2],
    group_extent: f32,
    group_measured: bool,
    item_rects: Vec<[f32; 4]>,
    thumb_ready: bool,
    last_direction: Option<SegmentedDirection>,
    last_count: usize,
}

/// Element Plus `2.14.10` `Segmented` control builder.
#[derive(Clone)]
pub struct Segmented {
    key: Option<String>,
    options: Vec<SegmentedOption>,
    value: Option<String>,
    default_value: Option<String>,
    direction: SegmentedDirection,
    size: Option<ComponentSize>,
    block: bool,
    disabled: Option<bool>,
    aria_label: Option<String>,
    selected_color: Option<Color>,
    selected_bg: Option<Color>,
    selected_disabled_bg: Option<Color>,
    track_bg: Option<Color>,
    border_radius: Option<f32>,
    render_option: Option<SegmentedOptionRenderFn>,
    on_change: Option<SegmentedChangeFn>,
}

impl Default for Segmented {
    fn default() -> Self {
        Self::new()
    }
}

impl Segmented {
    /// Creates an empty horizontal `Segmented` control with default sizing and styling.
    pub fn new() -> Self {
        Self {
            key: None,
            options: Vec::new(),
            value: None,
            default_value: None,
            direction: SegmentedDirection::Horizontal,
            size: None,
            block: false,
            disabled: None,
            aria_label: None,
            selected_color: None,
            selected_bg: None,
            selected_disabled_bg: None,
            track_bg: None,
            border_radius: None,
            render_option: None,
            on_change: None,
        }
    }

    /// Sets the stable element and `WidgetStore` key for this segmented control.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Appends a single option.
    pub fn option(mut self, option: impl Into<SegmentedOption>) -> Self {
        self.options.push(option.into());
        self
    }

    /// Replaces the option list from any iterator convertible into [`SegmentedOption`].
    pub fn options<I, O>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = O>,
        O: Into<SegmentedOption>,
    {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the controlled selected value (caller truth overrides uncontrolled store state).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets the initial selected value for uncontrolled `WidgetStore` mode.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets layout orientation (`Horizontal` default or `Vertical`).
    pub fn direction(mut self, direction: SegmentedDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Overrides the control size (`None` inherits `cx.field_size()`, then `ComponentSize::Default`).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Expands to fit the full width of its parent container (`block`).
    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    /// Disables the entire segmented control (`None` inherits `cx.field_disabled()`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Overrides the `radiogroup` accessible label (defaults to `"segmented"`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Overrides `--el-segmented-item-selected-color`.
    pub fn selected_color(mut self, color: Color) -> Self {
        self.selected_color = Some(color);
        self
    }

    /// Overrides `--el-segmented-item-selected-bg-color`.
    pub fn selected_bg(mut self, color: Color) -> Self {
        self.selected_bg = Some(color);
        self
    }

    /// Overrides `--el-segmented-item-selected-disabled-bg-color`.
    pub fn selected_disabled_bg(mut self, color: Color) -> Self {
        self.selected_disabled_bg = Some(color);
        self
    }

    /// Overrides `--el-segmented-bg-color`.
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the outer corner radius (inner thumb/item automatically subtracts `2px`).
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(radius);
        self
    }

    /// Provides a custom item renderer matching Element Plus `#default="{ item }"`.
    pub fn render_option(
        mut self,
        f: impl Fn(&SegmentedOption, bool, bool, &UiCtx) -> El + 'static,
    ) -> Self {
        self.render_option = Some(Rc::new(f));
        self
    }

    /// Registers a typed callback invoked when selection changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |mut s, val, _| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val);
            }
        }));
        self
    }

    /// Registers a typed callback with transaction access invoked when selection changes.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |mut s, val, tx| {
            if let Some(st) = s.reborrow().cast::<S>() {
                f(st, val, tx);
            }
        }));
        self
    }

    /// Registers a type-erased callback invoked when selection changes.
    pub fn on_change_any(
        mut self,
        f: impl Fn(StateAccess<'_>, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// Registers a pre-built type-erased change handler.
    pub fn on_change_handler(mut self, handler: SegmentedChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Builds the interactive Element Plus `Segmented` widget using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = self
            .key
            .unwrap_or_else(|| DEFAULT_SEGMENTED_KEY.to_owned());

        // Official `segmented.vue`: `v-if="options.length"`.
        if self.options.is_empty() {
            return el()
                .key(root_key)
                .w(0.0)
                .h(0.0)
                .inert()
                .a11y_hidden();
        }

        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(ComponentSize::Default);
        let group_disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let is_horizontal = self.direction.is_horizontal();
        let is_controlled = self.value.is_some();

        let controlled_state = self.value.as_ref().map(|v| SegmentedSelection(Some(v.clone())));
        let default_val = self.default_value;
        let selected_value = store
            .resolve_state(&scope, &root_key, controlled_state.as_ref(), || {
                SegmentedSelection(default_val)
            })
            .0;

        let selected_idx = selected_value
            .as_deref()
            .and_then(|val| self.options.iter().position(|o| o.value == val));

        // Reset cached measurements cleanly whenever direction or option count changes.
        let mut layout = store.get_or_insert_with(&scope, &root_key, SegmentedLayout::default);
        let structure_changed = layout.last_direction != Some(self.direction)
            || layout.last_count != self.options.len();
        if structure_changed {
            layout = SegmentedLayout {
                group_origin: [0.0, 0.0],
                group_extent: 0.0,
                group_measured: false,
                item_rects: Vec::new(),
                thumb_ready: false,
                last_direction: Some(self.direction),
                last_count: self.options.len(),
            };
            store.set_silent(&scope, &root_key, layout.clone());
        }

        let (thumb_offset, thumb_size, has_thumb) =
            compute_thumb(&layout, selected_idx, is_horizontal);
        let use_slide = theme.motion && layout.thumb_ready && has_thumb;

        if has_thumb && !layout.thumb_ready {
            let dir = self.direction;
            let count = self.options.len();
            store.update_in_place_silent(&scope, &root_key, SegmentedLayout::default, |st| {
                st.thumb_ready = true;
                st.last_direction = Some(dir);
                st.last_count = count;
            });
        }

        // Resolve colors and metrics matching `theme-chalk/src/segmented.scss`.
        let track_bg = self.track_bg.unwrap_or(theme.fill_color_light);
        let selected_fg = self.selected_color.unwrap_or(theme.color_white);
        let selected_bg = self.selected_bg.unwrap_or(theme.primary.base);
        let selected_disabled_bg = self
            .selected_disabled_bg
            .unwrap_or(theme.primary.light_5);
        let outer_height = theme.size_height(size);
        let inner_min_h = (outer_height - SEGMENTED_PADDING * 2.0).max(0.0);
        let outer_radius = self.border_radius.unwrap_or(match size {
            ComponentSize::Small => theme.border_radius_small,
            ComponentSize::Default | ComponentSize::Large => theme.border_radius_base,
        });
        let inner_radius = (outer_radius - SEGMENTED_PADDING).max(0.0);
        let base_font = match size {
            ComponentSize::Large => theme.font_md(),
            ComponentSize::Default | ComponentSize::Small => theme.font_base(),
        };
        let font = if is_horizontal {
            base_font
        } else {
            base_font.lh((base_font.size * 1.2).round())
        };
        let (pad_x, pad_y) = item_padding(size, is_horizontal);
        let hover_anim: Anim = if theme.motion {
            Curve::tween(HOVER_DURATION, Easing::EASE_IN_OUT).into()
        } else {
            Anim::INSTANT
        };

        let selected_item_disabled = selected_idx
            .and_then(|i| self.options.get(i))
            .is_some_and(|opt| group_disabled || opt.disabled);
        let thumb_color = if !has_thumb {
            Color::TRANSPARENT
        } else if selected_item_disabled {
            selected_disabled_bg
        } else {
            selected_bg
        };

        let enabled_indices: Vec<usize> = self
            .options
            .iter()
            .enumerate()
            .filter_map(|(i, opt)| (!(group_disabled || opt.disabled)).then_some(i))
            .collect();
        let option_values: Vec<String> = self.options.iter().map(|o| o.value.clone()).collect();

        // Fixed-topology sliding thumb layer rendered behind items.
        let thumb_anim = if use_slide {
            slide_anim(theme)
        } else {
            Anim::INSTANT
        };
        let thumb_track =
            build_thumb_track(&root_key, is_horizontal, thumb_offset, thumb_size, inner_radius, thumb_color, thumb_anim);

        // Build option items.
        let mut item_els = Vec::with_capacity(self.options.len());
        for (idx, opt) in self.options.iter().enumerate() {
            let is_selected = selected_idx == Some(idx);
            let item_disabled = group_disabled || opt.disabled;
            let item_key = format!("{root_key}/item/{idx}");
            let opt_val = opt.value.clone();
            let a11y_label = opt
                .label
                .search_text()
                .map(str::to_owned)
                .unwrap_or_else(|| opt.value.clone());

            let content = if let Some(ref custom_fn) = self.render_option {
                custom_fn(opt, is_selected, item_disabled, cx)
            } else {
                let fg = if is_selected {
                    selected_fg
                } else if item_disabled {
                    theme.text_color_placeholder
                } else {
                    theme.text_color_regular
                };
                match &opt.label {
                    Slot::Text(s) => {
                        let mut lbl = text(s.clone())
                            .font(font)
                            .color(fg)
                            .min_w(0.0)
                            .truncate();
                        if !is_selected && !item_disabled {
                            lbl = lbl.group_color(theme.text_color_primary);
                        }
                        lbl
                    }
                    Slot::Custom { render, .. } => render(cx),
                }
            };

            let mut item = row()
                .key(item_key)
                .role("radio")
                .label(a11y_label)
                .checked(is_selected)
                .min_h(inner_min_h)
                .px(pad_x)
                .py(pad_y)
                .radius(inner_radius)
                .center()
                .clip_x()
                .focusable(!item_disabled)
                .keyboard_focus_only();

            if is_horizontal {
                if self.block {
                    item = item.grow(1.0).min_w(0.0);
                }
            } else {
                item = item.w_full().min_w(0.0);
            }

            if item_disabled {
                item = item.aria_disabled(true).cursor(Cursor::NotAllowed);
            } else {
                // Keep hover/press calls present on interactive items while never painting over
                // the selected item's thumb background.
                let hover_bg = if is_selected {
                    Color::TRANSPARENT
                } else {
                    theme.fill_color_dark
                };
                let press_bg = if is_selected {
                    Color::TRANSPARENT
                } else {
                    theme.fill_color_darker
                };
                item = item
                    .hover_group_pointer()
                    .cursor(Cursor::Pointer)
                    .hover_fill(hover_bg)
                    .press_fill(press_bg)
                    .hover_motion(hover_anim, hover_anim)
                    .focus_ring(2.0, 1.0, selected_bg)
                    .press_on_return();

                // Pointer press handler.
                let p_store = store.clone();
                let p_scope = scope.clone();
                let p_root = root_key.clone();
                let p_val = opt_val.clone();
                let p_selected = selected_value.clone();
                let p_motion = theme.motion;
                let p_on_change = self.on_change.clone();
                item = item.on_press(TxHandler::from_erased(move |s, tx| {
                    if p_selected.as_deref() != Some(p_val.as_str()) {
                        if !is_controlled {
                            p_store.set(&p_scope, &p_root, SegmentedSelection(Some(p_val.clone())));
                        }
                        if p_motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = p_on_change {
                            cb(s, &p_val, tx);
                        }
                    }
                }));

                // Keyboard navigation matching `radiogroup` semantics.
                let k_store = store.clone();
                let k_scope = scope.clone();
                let k_root = root_key.clone();
                let k_enabled = enabled_indices.clone();
                let k_vals = option_values.clone();
                let k_selected = selected_value.clone();
                let k_motion = theme.motion;
                let k_on_change = self.on_change.clone();
                item = item.on_key_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                    let target_idx = match resolve_key_target(&ev.key, idx, &k_enabled) {
                        SegmentedKeyTarget::Move(next) => next,
                        SegmentedKeyTarget::Activate => idx,
                        SegmentedKeyTarget::Ignore => return false,
                    };
                    let target_val = &k_vals[target_idx];
                    let target_key = format!("{k_root}/item/{target_idx}");
                    tx.focus(&target_key, false);
                    if k_selected.as_deref() != Some(target_val.as_str()) {
                        if !is_controlled {
                            k_store.set(
                                &k_scope,
                                &k_root,
                                SegmentedSelection(Some(target_val.clone())),
                            );
                        }
                        if k_motion {
                            tx.animated();
                        }
                        if let Some(ref cb) = k_on_change {
                            cb(s, target_val, tx);
                        }
                    }
                    true
                }));
            }

            // Record laid-out item rect for pixel-exact thumb alignment (0 FPS once settled).
            let l_store = store.clone();
            let l_scope = scope.clone();
            let l_root = root_key.clone();
            item = item.on_layout_any(move |rect, tx| {
                let mut changed = false;
                l_store.update_in_place_silent(&l_scope, &l_root, SegmentedLayout::default, |st| {
                    if st.item_rects.len() <= idx {
                        st.item_rects.resize(idx + 1, [0.0; 4]);
                    }
                    if rect_changed(st.item_rects[idx], rect) {
                        st.item_rects[idx] = rect;
                        changed = true;
                    }
                });
                if !changed {
                    tx.live_only();
                }
            });

            item = item.child(content);
            item_els.push(item);
        }

        // Assemble inner group container (`thumb-track` first so items paint above it).
        let aria_label = self
            .aria_label
            .unwrap_or_else(|| String::from("segmented"));
        let mut group = if is_horizontal {
            let r = row()
                .key(format!("{root_key}/group"))
                .role("radiogroup")
                .label(aria_label);
            if self.block {
                r.w_full().min_w(0.0)
            } else {
                r.w_fit()
            }
        } else {
            let c = col()
                .key(format!("{root_key}/group"))
                .role("radiogroup")
                .label(aria_label);
            if self.block {
                c.w_full().min_w(0.0)
            } else {
                c.w_fit()
            }
        };

        let g_store = store;
        let g_scope = scope;
        let g_root = root_key.clone();
        group = group
            .on_layout_any(move |rect, tx| {
                let extent = if is_horizontal { rect[2] } else { rect[3] };
                let mut extent_changed = false;
                g_store.update_in_place_silent(&g_scope, &g_root, SegmentedLayout::default, |st| {
                    let prev_origin = st.group_origin;
                    let dx = rect[0] - prev_origin[0];
                    let dy = rect[1] - prev_origin[1];
                    let origin_moved = dx.abs() > RECT_EPS || dy.abs() > RECT_EPS;
                    if !st.group_measured {
                        st.group_origin = [rect[0], rect[1]];
                        st.group_extent = extent;
                        st.group_measured = true;
                        extent_changed = true;
                    } else if origin_moved {
                        // Shift stored item rects with the container so scrolling stays 0 FPS idle.
                        st.group_origin = [rect[0], rect[1]];
                        for ir in &mut st.item_rects {
                            if ir[2] > 0.0 || ir[3] > 0.0 {
                                ir[0] += dx;
                                ir[1] += dy;
                            }
                        }
                    }
                    if (st.group_extent - extent).abs() > RECT_EPS {
                        st.group_extent = extent;
                        extent_changed = true;
                    }
                });
                if !extent_changed {
                    tx.live_only();
                }
            })
            .child(thumb_track)
            .children(item_els);

        let mut outer = row()
            .key(root_key)
            .min_h(outer_height)
            .padding(SEGMENTED_PADDING)
            .radius(outer_radius)
            .fill(track_bg)
            .center_y();
        if self.block {
            outer = outer.w_full().min_w(0.0);
        } else {
            outer = outer.w_fit();
        }
        outer.child(group)
    }
}

fn item_padding(size: ComponentSize, is_horizontal: bool) -> (f32, f32) {
    if is_horizontal {
        let px = match size {
            ComponentSize::Small => ITEM_PAD_X_SMALL,
            ComponentSize::Default | ComponentSize::Large => ITEM_PAD_X_DEFAULT,
        };
        (px, 0.0)
    } else {
        let p = match size {
            ComponentSize::Small => ITEM_PAD_Y_SMALL,
            ComponentSize::Default | ComponentSize::Large => ITEM_PAD_Y_DEFAULT,
        };
        (p, p)
    }
}

fn build_thumb_track(
    root_key: &str,
    is_horizontal: bool,
    offset: f32,
    size: f32,
    radius: f32,
    color: Color,
    anim: Anim,
) -> El {
    let offset = offset.max(0.0);
    let size = size.max(0.0);
    if is_horizontal {
        let spacer = el()
            .key(format!("{root_key}/thumb-spacer"))
            .w(offset)
            .h_full()
            .shrink_by(0.0)
            .animated_changes()
            .frame_motion(anim);
        let thumb = el()
            .key(format!("{root_key}/thumb"))
            .w(size)
            .h_full()
            .shrink_by(0.0)
            .radius(radius)
            .fill(color)
            .animated_changes()
            .frame_motion(anim);
        row()
            .key(format!("{root_key}/thumb-track"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .child(spacer)
            .child(thumb)
    } else {
        let spacer = el()
            .key(format!("{root_key}/thumb-spacer"))
            .w_full()
            .h(offset)
            .shrink_by(0.0)
            .animated_changes()
            .frame_motion(anim);
        let thumb = el()
            .key(format!("{root_key}/thumb"))
            .w_full()
            .h(size)
            .shrink_by(0.0)
            .radius(radius)
            .fill(color)
            .animated_changes()
            .frame_motion(anim);
        col()
            .key(format!("{root_key}/thumb-track"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .inert()
            .a11y_hidden()
            .child(spacer)
            .child(thumb)
    }
}

fn rect_changed(a: [f32; 4], b: [f32; 4]) -> bool {
    (a[0] - b[0]).abs() > RECT_EPS
        || (a[1] - b[1]).abs() > RECT_EPS
        || (a[2] - b[2]).abs() > RECT_EPS
        || (a[3] - b[3]).abs() > RECT_EPS
}

fn compute_thumb(
    layout: &SegmentedLayout,
    selected_idx: Option<usize>,
    is_horizontal: bool,
) -> (f32, f32, bool) {
    if !layout.group_measured {
        return (0.0, 0.0, false);
    }
    let Some(idx) = selected_idx else {
        return (0.0, 0.0, false);
    };
    let Some(&rect) = layout.item_rects.get(idx) else {
        return (0.0, 0.0, false);
    };
    if is_horizontal {
        if rect[2] <= 0.0 {
            return (0.0, 0.0, false);
        }
        let offset = (rect[0] - layout.group_origin[0]).max(0.0);
        (offset, rect[2].max(0.0), true)
    } else {
        if rect[3] <= 0.0 {
            return (0.0, 0.0, false);
        }
        let offset = (rect[1] - layout.group_origin[1]).max(0.0);
        (offset, rect[3].max(0.0), true)
    }
}

enum SegmentedKeyTarget {
    Move(usize),
    Activate,
    Ignore,
}

fn resolve_key_target(key: &Key, current_idx: usize, enabled: &[usize]) -> SegmentedKeyTarget {
    if enabled.is_empty() {
        return SegmentedKeyTarget::Ignore;
    }
    let cur_pos = enabled
        .iter()
        .position(|&i| i == current_idx)
        .unwrap_or(0);
    match key {
        Key::Right | Key::Down => {
            let next_pos = (cur_pos + 1) % enabled.len();
            SegmentedKeyTarget::Move(enabled[next_pos])
        }
        Key::Left | Key::Up => {
            let prev_pos = (cur_pos + enabled.len() - 1) % enabled.len();
            SegmentedKeyTarget::Move(enabled[prev_pos])
        }
        Key::Home => SegmentedKeyTarget::Move(enabled[0]),
        Key::End => SegmentedKeyTarget::Move(enabled[enabled.len() - 1]),
        Key::Enter => SegmentedKeyTarget::Activate,
        Key::Text(t) if t == " " => SegmentedKeyTarget::Activate,
        _ => SegmentedKeyTarget::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::store::DEFAULT_GRACE_EPOCHS;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use ep_tokens::types::hex;

    #[test]
    fn uncontrolled_selection_glides_thumb_and_settles_to_zero_fps_idle() {
        #[derive(Default)]
        struct State {
            changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Segmented::new()
                        .key("seg-basic")
                        .default_value("Mon")
                        .options(["Mon", "Tue", "Wed", "Thu"])
                        .on_change(|s: &mut State, val| s.changes.push(val.to_owned()))
                        .build(cx),
                )
            },
            (520.0, 140.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();
        h.pump_until_idle(1.0 / 60.0, 10);

        let start = h.presented("seg-basic/thumb").expect("thumb mounted").0;
        assert!(start[2] > 0.0, "expected measured thumb width > 0");

        h.click_key("seg-basic/item/2");
        h.assert_no_sticky_mouse_focus();
        assert_eq!(h.state().changes, vec!["Wed"]);

        // Confirm non-overshooting slide transition.
        h.runtime_mut().frame(0.032);
        let mut max_x = h.presented("seg-basic/thumb").expect("thumb mid").0[0];
        for _ in 0..30 {
            h.runtime_mut().frame(1.0 / 60.0);
            if let Some((r, _)) = h.presented("seg-basic/thumb") {
                max_x = max_x.max(r[0]);
            }
        }
        let end = h.presented("seg-basic/thumb").expect("thumb end").0;
        assert!(
            end[0] > start[0] + 20.0,
            "expected thumb to move right: start={} end={}",
            start[0],
            end[0]
        );
        assert!(
            max_x <= end[0] + 0.5,
            "thumb must not overshoot: max_x={max_x} end_x={}",
            end[0]
        );
        assert!(!h.animating(), "segmented must settle to 0 FPS idle");
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn reduced_motion_snaps_thumb_instantly() {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = false;
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Segmented::new()
                        .key("seg-nomotion")
                        .default_value("A")
                        .options(["A", "Longer B", "C"])
                        .build(cx),
                )
            },
            (460.0, 120.0),
            cfg,
            ElLocale::en_us(),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let start = h.presented("seg-nomotion/thumb").expect("thumb start").0;

        h.click_key("seg-nomotion/item/1");
        let _ = h.runtime_mut().frame(1.0 / 60.0);
        let snapped = h.presented("seg-nomotion/thumb").expect("thumb snapped").0;
        assert!(snapped[0] > start[0] + 10.0);
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(!h.animating(), "reduced motion must settle cleanly to 0 FPS idle");
    }

    #[test]
    fn controlled_value_is_authoritative_and_emits_change() {
        struct State {
            value: String,
            requested: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State {
                value: String::from("Mon"),
                requested: Vec::new(),
            },
            |s, cx| {
                Segmented::new()
                    .key("seg-ctrl")
                    .value(s.value.clone())
                    .options(["Mon", "Tue", "Wed"])
                    .on_change(|st: &mut State, val| st.requested.push(val.to_owned()))
                    .build(cx)
            },
            (420.0, 120.0),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let before = h.presented("seg-ctrl/thumb").expect("thumb").0;

        h.click_key("seg-ctrl/item/2");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert_eq!(h.state().requested, vec!["Wed"]);
        assert_eq!(h.state().value, "Mon");
        let after = h.presented("seg-ctrl/thumb").expect("thumb").0;
        assert!((after[0] - before[0]).abs() <= 0.5);
    }

    #[test]
    fn disabled_control_and_disabled_options_ignore_press_and_keyboard_skips() {
        #[derive(Default)]
        struct State {
            changes: Vec<String>,
            disabled_changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col()
                    .w_full()
                    .gap(12.0)
                    .padding(16.0)
                    .child(
                        Segmented::new()
                            .key("seg-all-dis")
                            .default_value("Mon")
                            .disabled(true)
                            .options(["Mon", "Tue"])
                            .on_change(|s: &mut State, v| s.disabled_changes.push(v.to_owned()))
                            .build(cx),
                    )
                    .child(
                        Segmented::new()
                            .key("seg-opt-dis")
                            .default_value("Tue")
                            .options([
                                SegmentedOption::new("Mon").disabled(true),
                                SegmentedOption::new("Tue"),
                                SegmentedOption::new("Wed").disabled(true),
                                SegmentedOption::new("Thu"),
                            ])
                            .on_change(|s: &mut State, v| s.changes.push(v.to_owned()))
                            .build(cx),
                    )
            },
            (480.0, 180.0),
        );
        h.pump_until_idle(1.0 / 60.0, 10);

        // Disabled control ignores click.
        h.click_key("seg-all-dis/item/1");
        assert!(h.state().disabled_changes.is_empty());

        // Disabled option ignores click.
        h.click_key("seg-opt-dis/item/2");
        assert!(h.state().changes.is_empty());

        // Keyboard Tab lands on first enabled option (`Tue`), ArrowRight skips `Wed` -> `Thu`,
        // ArrowRight wraps to `Tue`, End jumps to `Thu`, Home jumps to `Tue`.
        h.press_key(Key::Tab);
        h.press_key(Key::Right);
        assert_eq!(h.state().changes, vec!["Thu"]);
        h.press_key(Key::Right);
        assert_eq!(h.state().changes, vec!["Thu", "Tue"]);
        h.press_key(Key::End);
        assert_eq!(h.state().changes, vec!["Thu", "Tue", "Thu"]);
        h.press_key(Key::Home);
        assert_eq!(h.state().changes, vec!["Thu", "Tue", "Thu", "Tue"]);
    }

    #[test]
    fn vertical_direction_moves_thumb_vertically() {
        #[derive(Default)]
        struct State {
            changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, cx| {
                col().w_full().padding(16.0).child(
                    Segmented::new()
                        .key("seg-vert")
                        .direction(SegmentedDirection::Vertical)
                        .default_value("One")
                        .options(["One", "Two", "Three"])
                        .on_change(|s: &mut State, v| s.changes.push(v.to_owned()))
                        .build(cx),
                )
            },
            (320.0, 260.0),
        );
        h.pump_until_idle(1.0 / 60.0, 10);
        let start = h.presented("seg-vert/thumb").expect("vertical thumb").0;
        assert!(start[3] > 0.0);

        h.click_key("seg-vert/item/2");
        h.pump_until_idle(1.0 / 60.0, 40);
        let end = h.presented("seg-vert/thumb").expect("vertical thumb end").0;
        assert_eq!(h.state().changes, vec!["Three"]);
        assert!(
            end[1] > start[1] + 20.0,
            "expected vertical thumb to move down: start_y={} end_y={}",
            start[1],
            end[1]
        );
        assert!(!h.animating());
    }

    #[test]
    fn empty_block_custom_style_and_store_gc_behave_cleanly() {
        struct State {
            mounted: bool,
        }

        let mut h = RuneTestHarness::new(
            State { mounted: true },
            |s, cx| {
                if !s.mounted {
                    return el().key("empty-host");
                }
                col()
                    .w_full()
                    .gap(10.0)
                    .padding(16.0)
                    .child(Segmented::new().key("seg-empty").build(cx))
                    .child(
                        Segmented::new()
                            .key("seg-custom")
                            .block(true)
                            .size(ComponentSize::Large)
                            .default_value("Delicacy")
                            .selected_bg(hex(0xFFD100))
                            .selected_color(cx.theme().text_color_primary)
                            .border_radius(16.0)
                            .options(["Delicacy", "Drinks", "Fresh"])
                            .render_option(|opt, selected, _disabled, ui_cx| {
                                text(opt.value.clone())
                                    .font(ui_cx.theme().font_base())
                                    .color(if selected {
                                        ui_cx.theme().text_color_primary
                                    } else {
                                        ui_cx.theme().text_color_regular
                                    })
                            })
                            .build(cx),
                    )
            },
            (480.0, 180.0),
        );
        h.assert_no_duplicate_keys();
        h.pump_until_idle(1.0 / 60.0, 10);
        let store = h.store();
        assert!(store.active_entry_count() > 0);

        h.update_state(|s, _| s.mounted = false);
        h.pump_until_idle(1.0 / 60.0, 2);
        for _ in 0..=DEFAULT_GRACE_EPOCHS + 1 {
            store.finish_frame();
        }
        assert_eq!(store.active_entry_count(), 0);
    }
}
