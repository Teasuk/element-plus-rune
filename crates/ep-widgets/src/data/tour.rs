//! Element Plus `2.14.10` `Tour` and `TourStep` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/tour/` and
//! `.ref/element-plus/packages/theme-chalk/src/tour.scss`.
//!
//! Emits spotlight mask, optional `PopupDismiss` passive outside-press handler (when
//! non-modal), anchored or centered guide card, and focus-return hooks via `cx.push_modal(...)`.
//! Depends strictly on `ep_primitives`, `ep_tokens`, `rune`, and `crate::basic::button`.

use std::rc::Rc;

use rune::{
    Align, Anim, Color, El, Key, KeyEvent, KeyHandler, Shadow, Side, StateAccess, TextStyle,
    Transition, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons;
use ep_primitives::primitives::{
    CloseIconButton, IconSource, MotionPrimitives, PartModifiers, PopperFrame, PopupDismiss,
    PopupWidthMode, Slot,
};
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, rgba};

use crate::basic::button::{Button, ButtonPart, ButtonType};

/// Official Element Plus `--el-tour-width` default (`520px`, `common/var.scss`).
pub const TOUR_DEFAULT_WIDTH: f32 = 520.0;

/// Official Element Plus `--el-tour-padding-primary` (`12px`, `common/var.scss`).
pub const TOUR_PADDING_PRIMARY: f32 = 12.0;

/// Official Element Plus `--el-tour-title-font-size` (`16px`, `common/var.scss`).
pub const TOUR_TITLE_FONT_SIZE: f32 = 16.0;

/// Official Element Plus `--el-tour-title-font-weight` (`400`, `common/var.scss`).
pub const TOUR_TITLE_FONT_WEIGHT: f32 = 400.0;

/// Official Element Plus `.el-tour__closebtn` box size (`40px`, `tour.scss`).
pub const TOUR_CLOSE_BTN_SIZE: f32 = 40.0;

/// Official Element Plus `.el-tour__close` glyph size (`16px`, `$message.close-size`).
pub const TOUR_CLOSE_ICON_SIZE: f32 = 16.0;

/// Official Element Plus `.el-tour-indicator` diameter (`6px`, `tour.scss`).
pub const TOUR_INDICATOR_SIZE: f32 = 6.0;

/// Official Element Plus `.el-tour-indicator` spacing (`6px`, `tour.scss`).
pub const TOUR_INDICATOR_GAP: f32 = 6.0;

/// Official Element Plus `TourContent` default offset from target (`10px`, `content.ts`).
pub const TOUR_DEFAULT_OFFSET: f32 = 10.0;

/// Official Element Plus `Tour` default gap offset `[6.0, 6.0]` (`tour.ts`).
pub const TOUR_DEFAULT_GAP_OFFSET: [f32; 2] = [6.0, 6.0];

/// Official Element Plus `Tour` default gap corner radius (`2px`, `tour.ts`).
pub const TOUR_DEFAULT_GAP_RADIUS: f32 = 2.0;

const RECT_EPS: f32 = 0.5;
const FALLBACK_VIEWPORT_W: f32 = 1280.0;
const FALLBACK_VIEWPORT_H: f32 = 720.0;

/// Default Tour mask fill matching `mask.ts` (`rgba(0, 0, 0, 0.5)`).
fn default_mask_color() -> Color {
    rgba(0, 0, 0, 0.5)
}

/// Callback invoked when Tour open state changes (`update:modelValue`).
pub type TourOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Callback invoked when Tour step index changes (`update:current` or `change`).
pub type TourStepChangeFn = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

/// Callback invoked when Tour closes (`close(current)`).
pub type TourCloseFn = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

/// Custom indicators slot renderer receiving `(&UiCtx, current_zero_based, total)`.
pub type TourIndicatorsFn = Rc<dyn Fn(&UiCtx, usize, usize) -> El>;

/// Visual theme variant matching Element Plus `TourProps['type']` (`default` / `primary`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TourType {
    /// Surface background (`bg_color`), dark/light theme text, primary next button.
    #[default]
    Default,
    /// Primary brand background (`primary.base`), white text, inverted action buttons.
    Primary,
}

/// Mask configuration matching Element Plus `TourMask` (`boolean | { color?, style? }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TourMask {
    /// Default semi-transparent mask (`rgba(0, 0, 0, 0.5)`).
    #[default]
    Enabled,
    /// Disables the backdrop mask (non-modal mode with passive `PopupDismiss`).
    Disabled,
    /// Custom mask tint and optional cutout border/halo accent.
    Custom {
        /// Optional mask backdrop color (defaults to `rgba(0, 0, 0, 0.5)`).
        color: Option<Color>,
        /// Optional cutout border color around the highlighted target element.
        border_color: Option<Color>,
        /// Optional diffused halo color around the highlighted target element (`blur: 15px`).
        shadow_color: Option<Color>,
    },
}

impl TourMask {
    /// Creates a custom mask with the given fill color.
    pub fn color(color: Color) -> Self {
        Self::Custom {
            color: Some(color),
            border_color: None,
            shadow_color: None,
        }
    }

    /// Creates a custom mask with fill color and optional diffused cutout halo/border.
    pub fn styled(
        color: Color,
        border_color: Option<Color>,
        shadow_color: Option<Color>,
    ) -> Self {
        Self::Custom {
            color: Some(color),
            border_color,
            shadow_color,
        }
    }

    /// Returns `true` when masking is enabled.
    pub fn is_enabled(self) -> bool {
        !matches!(self, Self::Disabled)
    }

    fn resolve_fill(self) -> Color {
        match self {
            Self::Custom {
                color: Some(c), ..
            } => c,
            _ => default_mask_color(),
        }
    }

    fn resolve_accents(self) -> (Option<Color>, Option<Color>) {
        match self {
            Self::Custom {
                border_color,
                shadow_color,
                ..
            } => (border_color, shadow_color),
            _ => (None, None),
        }
    }
}

impl From<bool> for TourMask {
    fn from(enabled: bool) -> Self {
        if enabled {
            Self::Enabled
        } else {
            Self::Disabled
        }
    }
}

/// Transparent padding and corner radius around the highlighted target (`TourGap`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TourGap {
    /// Horizontal and vertical gap offset `[x, y]` around the target bounds.
    pub offset: [f32; 2],
    /// Corner radius applied to the cutout frame.
    pub radius: f32,
}

impl Default for TourGap {
    fn default() -> Self {
        Self {
            offset: TOUR_DEFAULT_GAP_OFFSET,
            radius: TOUR_DEFAULT_GAP_RADIUS,
        }
    }
}

impl TourGap {
    /// Creates a gap with uniform offset on both axes.
    pub const fn uniform(offset: f32, radius: f32) -> Self {
        Self {
            offset: [offset, offset],
            radius,
        }
    }

    /// Creates a gap with separate horizontal and vertical offsets.
    pub const fn xy(offset_x: f32, offset_y: f32, radius: f32) -> Self {
        Self {
            offset: [offset_x, offset_y],
            radius,
        }
    }
}

/// Button override properties matching Element Plus `TourBtnProps`.
#[derive(Clone, Default)]
pub struct TourButtonProps {
    /// Optional label override (falls back lazily to `cx.locale().tour.{previous,next,finish}`).
    pub label: Option<String>,
    /// Optional semantic `ButtonType` override.
    pub button_type: Option<ButtonType>,
    /// Optional `plain` variant override.
    pub plain: Option<bool>,
    /// Disables the button when `true`.
    pub disabled: bool,
    /// Optional extra click callback fired after step navigation.
    pub on_click: Option<TxHandler>,
}

impl TourButtonProps {
    /// Creates empty button overrides.
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the button label text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Overrides the semantic [`ButtonType`].
    pub fn button_type(mut self, button_type: ButtonType) -> Self {
        self.button_type = Some(button_type);
        self
    }

    /// Overrides whether the button renders as `plain`.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = Some(plain);
        self
    }

    /// Disables or enables the button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Attaches a typed click callback fired after navigation.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_click = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Attaches a state-erased click callback fired after navigation.
    pub fn on_click_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_click = Some(TxHandler::any(f));
        self
    }

    /// Attaches a pre-built type-erased [`TxHandler`].
    pub fn on_click_handler(mut self, handler: TxHandler) -> Self {
        self.on_click = Some(handler);
        self
    }
}

/// Semantic sub-parts of [`Tour`] customizable via [`PartModifiers<TourPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TourPart {
    Root,
    Mask,
    Card,
    Header,
    Title,
    Body,
    Footer,
    Indicators,
    CloseBtn,
}

/// A single step inside [`Tour`] (`<el-tour-step>`).
#[derive(Clone, Default)]
pub struct TourStep {
    target_key: Option<String>,
    title: Option<Slot>,
    description: Option<Slot>,
    show_close: Option<bool>,
    close_icon: Option<IconSource>,
    show_arrow: Option<bool>,
    placement: Option<Placement>,
    mask: Option<TourMask>,
    step_type: Option<TourType>,
    width: Option<f32>,
    prev_button_props: Option<TourButtonProps>,
    next_button_props: Option<TourButtonProps>,
    on_close: Option<TxHandler>,
}

impl TourStep {
    /// Creates an empty centered tour step.
    pub fn new() -> Self {
        Self::default()
    }

    /// Targets the element with the given Rune element key.
    ///
    /// Empty strings or `None` display the step centered in the viewport with arrow hidden.
    pub fn target_key(mut self, key: impl Into<String>) -> Self {
        let k = key.into();
        self.target_key = (!k.is_empty()).then_some(k);
        self
    }

    /// Optionally sets the target element key.
    pub fn target_key_opt(mut self, key: Option<String>) -> Self {
        self.target_key = key.filter(|k| !k.is_empty());
        self
    }

    /// Sets the step title (plain text or custom [`Slot`]).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the step description/body content (plain text or custom [`Slot`]).
    pub fn description(mut self, description: impl Into<Slot>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Alias for [`Self::description`].
    pub fn body(self, body: impl Into<Slot>) -> Self {
        self.description(body)
    }

    /// Overrides whether the close button is shown on this step.
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = Some(show);
        self
    }

    /// Overrides the close button icon on this step.
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    /// Overrides whether the pointer arrow is shown on this step (ignored when no target).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = Some(show);
        self
    }

    /// Overrides card placement relative to the target element.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// Overrides mask configuration for this step (`bool` or [`TourMask`]).
    pub fn mask(mut self, mask: impl Into<TourMask>) -> Self {
        self.mask = Some(mask.into());
        self
    }

    /// Overrides visual [`TourType`] for this step.
    pub fn step_type(mut self, step_type: TourType) -> Self {
        self.step_type = Some(step_type);
        self
    }

    /// Overrides card width in logical pixels for this step.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(120.0));
        self
    }

    /// Configures overrides for the Previous button on this step.
    pub fn prev_button(mut self, props: TourButtonProps) -> Self {
        self.prev_button_props = Some(props);
        self
    }

    /// Configures overrides for the Next/Finish button on this step.
    pub fn next_button(mut self, props: TourButtonProps) -> Self {
        self.next_button_props = Some(props);
        self
    }

    /// Attaches a typed close callback scoped to this step.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Attaches a pre-built type-erased close callback scoped to this step.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close = Some(handler);
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct TourOpenState {
    open: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct TourCurrentState {
    current: usize,
}

#[derive(Clone, Debug, Default)]
struct TourTargetRectState {
    target_key: String,
    tl: Option<[f32; 2]>,
    br: Option<[f32; 2]>,
}

impl TourTargetRectState {
    fn resolved_bounds(&self, expected_key: &str) -> Option<[f32; 4]> {
        if self.target_key != expected_key {
            return None;
        }
        let tl = self.tl?;
        let br = self.br?;
        if !(tl[0].is_finite() && tl[1].is_finite() && br[0].is_finite() && br[1].is_finite()) {
            return None;
        }
        let x0 = tl[0].min(br[0]);
        let y0 = tl[1].min(br[1]);
        let x1 = tl[0].max(br[0]);
        let y1 = tl[1].max(br[1]);
        if (x1 - x0) <= 0.5 || (y1 - y0) <= 0.5 {
            return None;
        }
        Some([x0, y0, x1, y1])
    }
}

/// Element Plus `2.14.10` `Tour` builder (`<el-tour>`).
///
/// Emits mask, passive outside-press dismissal (when non-modal), and guide card via
/// `cx.push_modal(...)`, returning a zero-size inert anchor host.
pub struct Tour {
    key: String,
    open: Option<bool>,
    default_open: bool,
    current: Option<usize>,
    default_current: usize,
    tour_type: TourType,
    placement: Placement,
    width: f32,
    show_arrow: bool,
    show_close: bool,
    close_icon: Option<IconSource>,
    mask: TourMask,
    gap: TourGap,
    offset: f32,
    close_on_press_escape: bool,
    close_on_mask_click: bool,
    target_area_clickable: bool,
    focus_return: Option<String>,
    indicators: Option<TourIndicatorsFn>,
    steps: Vec<TourStep>,
    on_open_change: Vec<TourOpenChangeFn>,
    on_current_change: Vec<TourStepChangeFn>,
    on_change: Vec<TourStepChangeFn>,
    on_close: Vec<TourCloseFn>,
    on_finish: Vec<TxHandler>,
    parts: PartModifiers<TourPart>,
}

impl Tour {
    /// Creates a new `Tour` keyed by `key` with official Element Plus `2.14.10` defaults.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: None,
            default_open: false,
            current: None,
            default_current: 0,
            tour_type: TourType::Default,
            placement: Placement::Bottom,
            width: TOUR_DEFAULT_WIDTH,
            show_arrow: true,
            show_close: true,
            close_icon: None,
            mask: TourMask::Enabled,
            gap: TourGap::default(),
            offset: TOUR_DEFAULT_OFFSET,
            close_on_press_escape: true,
            close_on_mask_click: false,
            target_area_clickable: true,
            focus_return: None,
            indicators: None,
            steps: Vec::new(),
            on_open_change: Vec::new(),
            on_current_change: Vec::new(),
            on_change: Vec::new(),
            on_close: Vec::new(),
            on_finish: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Controlled visibility (`v-model`). Omit to use `WidgetStore` uncontrolled state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Initial uncontrolled visibility when [`Self::open`] is omitted.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Controlled zero-based step index (`v-model:current`). Omit for uncontrolled state.
    pub fn current(mut self, current: usize) -> Self {
        self.current = Some(current);
        self
    }

    /// Initial uncontrolled step index when [`Self::current`] is omitted.
    pub fn default_current(mut self, current: usize) -> Self {
        self.default_current = current;
        self
    }

    /// Sets the visual [`TourType`] (`Default` or `Primary`).
    pub fn tour_type(mut self, tour_type: TourType) -> Self {
        self.tour_type = tour_type;
        self
    }

    /// Sets default card placement relative to each step's target element.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets default card width in logical pixels (defaults to `520.0`).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(120.0);
        self
    }

    /// Sets whether pointer arrows are shown on targeted steps (default `true`).
    pub fn show_arrow(mut self, show: bool) -> Self {
        self.show_arrow = show;
        self
    }

    /// Sets whether the close icon button is shown (default `true`).
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Overrides the default close button icon.
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    /// Sets the backdrop mask (`bool` or [`TourMask`], default `TourMask::Enabled`).
    pub fn mask(mut self, mask: impl Into<TourMask>) -> Self {
        self.mask = mask.into();
        self
    }

    /// Sets the transparent cutout gap offset and radius around targeted elements.
    pub fn gap(mut self, gap: TourGap) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the gap between the guide card and target edge (default `10.0`).
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = offset.max(0.0);
        self
    }

    /// Controls whether pressing Escape dismisses the tour (default `true`).
    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    /// Controls whether clicking the dimmed mask dismisses the tour (default `false`).
    pub fn close_on_mask_click(mut self, close: bool) -> Self {
        self.close_on_mask_click = close;
        self
    }

    /// Controls whether the highlighted target area stays clickable under the mask (default `true`).
    pub fn target_area_clickable(mut self, clickable: bool) -> Self {
        self.target_area_clickable = clickable;
        self
    }

    /// Sets the trigger key receiving keyboard focus when the tour closes.
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return = Some(trigger_key.into());
        self
    }

    /// Sets a custom indicators slot renderer receiving `(&UiCtx, current, total)`.
    pub fn indicators(mut self, f: impl Fn(&UiCtx, usize, usize) -> El + 'static) -> Self {
        self.indicators = Some(Rc::new(f));
        self
    }

    /// Appends a single [`TourStep`].
    pub fn step(mut self, step: TourStep) -> Self {
        self.steps.push(step);
        self
    }

    /// Appends multiple [`TourStep`] entries.
    pub fn steps(mut self, steps: impl IntoIterator<Item = TourStep>) -> Self {
        self.steps.extend(steps);
        self
    }

    /// Registers a typed visibility-change callback (`update:modelValue`).
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change.push(Rc::new(move |s, open, _| {
            let st: &mut S = s.downcast::<S>();
            f(st, open);
        }));
        self
    }

    /// Registers a state-erased visibility-change callback (`update:modelValue`).
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change
            .push(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Registers a typed current-step update callback (`update:current`).
    pub fn on_current_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_current_change.push(Rc::new(move |s, idx, _| {
            let st: &mut S = s.downcast::<S>();
            f(st, idx);
        }));
        self
    }

    /// Registers a state-erased current-step update callback (`update:current`).
    pub fn on_current_change_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_current_change
            .push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    /// Registers a typed step-change callback (`change`).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_change.push(Rc::new(move |s, idx, _| {
            let st: &mut S = s.downcast::<S>();
            f(st, idx);
        }));
        self
    }

    /// Registers a state-erased step-change callback (`change`).
    pub fn on_change_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_change.push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    /// Registers a typed close callback (`close(current)`).
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_close.push(Rc::new(move |s, idx, _| {
            let st: &mut S = s.downcast::<S>();
            f(st, idx);
        }));
        self
    }

    /// Registers a state-erased close callback (`close(current)`).
    pub fn on_close_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_close.push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    /// Registers a typed finish callback (`finish`).
    pub fn on_finish<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_finish.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a state-erased finish callback (`finish`).
    pub fn on_finish_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_finish.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased finish [`TxHandler`].
    pub fn on_finish_handler(mut self, handler: TxHandler) -> Self {
        self.on_finish.push(handler);
        self
    }

    /// Attaches a [`PartModifiers<TourPart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<TourPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`TourPart`].
    pub fn map_part(mut self, part: TourPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled Tour card element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `Tour`, emitting overlays via `cx.push_modal(...)` and returning a zero-size
    /// inert host element.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();

        let open_store_key = format!("__tour_open:{}", self.key);
        let current_store_key = format!("__tour_current:{}", self.key);
        let rect_store_key = format!("__tour_rect:{}", self.key);

        let is_open_controlled = self.open.is_some();
        let is_current_controlled = self.current.is_some();

        let controlled_open = self.open.map(|open| TourOpenState { open });
        let resolved_open = store
            .resolve_state(&scope, &open_store_key, controlled_open.as_ref(), || {
                TourOpenState {
                    open: self.default_open,
                }
            })
            .open;

        let controlled_current = self.current.map(|current| TourCurrentState { current });
        let resolved_current = store
            .resolve_state(
                &scope,
                &current_store_key,
                controlled_current.as_ref(),
                || TourCurrentState {
                    current: self.default_current,
                },
            )
            .current;

        let host = el()
            .key(self.key.clone())
            .role("none")
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden();

        let total = self.steps.len();
        if !resolved_open || total == 0 {
            return host;
        }

        let current_idx = resolved_current.min(total - 1);
        let step = &self.steps[current_idx];

        let merged_type = step.step_type.unwrap_or(self.tour_type);
        let merged_placement = step.placement.unwrap_or(self.placement);
        let merged_mask = step.mask.unwrap_or(self.mask);
        let merged_show_close = step.show_close.unwrap_or(self.show_close);
        let merged_close_icon = step
            .close_icon
            .clone()
            .or_else(|| self.close_icon.clone())
            .unwrap_or_else(|| (&core_icons::CLOSE).into());
        let merged_width = step.width.unwrap_or(self.width);
        let target_key = step.target_key.clone();
        let merged_show_arrow = target_key.is_some() && step.show_arrow.unwrap_or(self.show_arrow);
        let is_primary = merged_type == TourType::Primary;
        let card_key = format!("{}/card", self.key);

        let vw = if theme.viewport_width.is_finite() && theme.viewport_width > 0.0 {
            theme.viewport_width
        } else {
            FALLBACK_VIEWPORT_W
        };
        let vh = if theme.viewport_height.is_finite() && theme.viewport_height > 0.0 {
            theme.viewport_height
        } else {
            FALLBACK_VIEWPORT_H
        };

        // Shared close handler (resets uncontrolled current to 0, matching `tour.vue`).
        let close_handler = {
            let store = store.clone();
            let scope = scope.clone();
            let open_key = open_store_key.clone();
            let cur_key = current_store_key.clone();
            let on_open_change = self.on_open_change.clone();
            let on_current_change = self.on_current_change.clone();
            let on_close = self.on_close.clone();
            let step_on_close = step.on_close.clone();
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                if !is_open_controlled {
                    store.set(&scope, &open_key, TourOpenState { open: false });
                }
                if !is_current_controlled && current_idx != 0 {
                    store.set(&scope, &cur_key, TourCurrentState { current: 0 });
                }
                for cb in &on_open_change {
                    cb(s.reborrow(), false, tx);
                }
                if current_idx != 0 {
                    for cb in &on_current_change {
                        cb(s.reborrow(), 0, tx);
                    }
                }
                for cb in &on_close {
                    cb(s.reborrow(), current_idx, tx);
                }
                if let Some(ref scb) = step_on_close {
                    scb.call(s, tx);
                }
            })
        };

        // Previous step handler.
        let prev_extra = step
            .prev_button_props
            .as_ref()
            .and_then(|p| p.on_click.clone());
        let prev_handler = {
            let store = store.clone();
            let scope = scope.clone();
            let cur_key = current_store_key.clone();
            let on_current_change = self.on_current_change.clone();
            let on_change = self.on_change.clone();
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                if current_idx == 0 {
                    return;
                }
                let next_idx = current_idx - 1;
                if !is_current_controlled {
                    store.set(&scope, &cur_key, TourCurrentState { current: next_idx });
                }
                for cb in &on_current_change {
                    cb(s.reborrow(), next_idx, tx);
                }
                if !is_current_controlled {
                    for cb in &on_change {
                        cb(s.reborrow(), next_idx, tx);
                    }
                }
                if let Some(ref extra) = prev_extra {
                    extra.call(s, tx);
                }
            })
        };

        // Next / Finish step handler.
        let is_last_step = current_idx + 1 >= total;
        let next_extra = step
            .next_button_props
            .as_ref()
            .and_then(|p| p.on_click.clone());
        let next_handler = {
            let store = store.clone();
            let scope = scope.clone();
            let cur_key = current_store_key.clone();
            let on_current_change = self.on_current_change.clone();
            let on_change = self.on_change.clone();
            let on_finish = self.on_finish.clone();
            let close_h = close_handler.clone();
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                if is_last_step {
                    close_h.call(s.reborrow(), tx);
                    for cb in &on_finish {
                        cb.call(s.reborrow(), tx);
                    }
                } else {
                    let next_idx = current_idx + 1;
                    if !is_current_controlled {
                        store.set(&scope, &cur_key, TourCurrentState { current: next_idx });
                    }
                    for cb in &on_current_change {
                        cb(s.reborrow(), next_idx, tx);
                    }
                    if !is_current_controlled {
                        for cb in &on_change {
                            cb(s.reborrow(), next_idx, tx);
                        }
                    }
                }
                if let Some(ref extra) = next_extra {
                    extra.call(s, tx);
                }
            })
        };

        // 1. Mask layer or passive non-modal `PopupDismiss`.
        if merged_mask.is_enabled() {
            let mask_fill = merged_mask.resolve_fill();
            let (border_accent, shadow_accent) = merged_mask.resolve_accents();
            let band_press = if self.close_on_mask_click {
                close_handler.clone()
            } else {
                TxHandler::from_erased(|_, tx| tx.live_only())
            };

            if let Some(ref tkey) = target_key {
                // Mount zero-area anchored layout probes so the spotlight cutout tracks the
                // target element and settles immediately to 0 FPS idle once measured.
                let probe_tl = build_target_probe(
                    format!("{}/probe-tl", self.key),
                    tkey.clone(),
                    Side::Top,
                    Align::Start,
                    true,
                    store.clone(),
                    scope.clone(),
                    rect_store_key.clone(),
                );
                let probe_br = build_target_probe(
                    format!("{}/probe-br", self.key),
                    tkey.clone(),
                    Side::Bottom,
                    Align::End,
                    false,
                    store.clone(),
                    scope.clone(),
                    rect_store_key.clone(),
                );
                cx.push_modal(probe_tl);
                cx.push_modal(probe_br);

                let bounds = store
                    .get::<TourTargetRectState>(&scope, &rect_store_key)
                    .and_then(|st| st.resolved_bounds(tkey));

                if let Some([rx0, ry0, rx1, ry1]) = bounds {
                    let [ox, oy] = self.gap.offset;
                    let x0 = (rx0 - ox).clamp(0.0, vw);
                    let y0 = (ry0 - oy).clamp(0.0, vh);
                    let x1 = (rx1 + ox).clamp(x0, vw);
                    let y1 = (ry1 + oy).clamp(y0, vh);
                    let cut_w = (x1 - x0).max(0.0);
                    let cut_h = (y1 - y0).max(0.0);

                    let top_band = mask_band(
                        format!("{}/mask-top", self.key),
                        mask_fill,
                        band_press.clone(),
                    )
                    .pin(Some(0.0), Some(0.0), Some(0.0), None)
                    .h(y0);
                    let bottom_band = mask_band(
                        format!("{}/mask-bottom", self.key),
                        mask_fill,
                        band_press.clone(),
                    )
                    .pin(Some(0.0), Some(y1), Some(0.0), Some(0.0));
                    let left_band = mask_band(
                        format!("{}/mask-left", self.key),
                        mask_fill,
                        band_press.clone(),
                    )
                    .pin(Some(0.0), Some(y0), None, None)
                    .w(x0)
                    .h(cut_h);
                    let right_band = mask_band(
                        format!("{}/mask-right", self.key),
                        mask_fill,
                        band_press.clone(),
                    )
                    .pin(Some(x1), Some(y0), Some(0.0), None)
                    .h(cut_h);

                    for band in [top_band, bottom_band, left_band, right_band] {
                        let mapped = self.parts.apply_part(TourPart::Mask, band, theme);
                        cx.push_modal(mapped);
                    }

                    if border_accent.is_some() || shadow_accent.is_some() {
                        let mut frame = el()
                            .key(format!("{}/mask-frame", self.key))
                            .role("none")
                            .pin(Some(x0), Some(y0), None, None)
                            .w(cut_w)
                            .h(cut_h)
                            .radius(self.gap.radius)
                            .inert()
                            .a11y_hidden();
                        if let Some(bc) = border_accent {
                            frame = frame.border(1.0, bc);
                        }
                        if let Some(sc) = shadow_accent {
                            frame = frame.box_shadow(Shadow {
                                blur: 15.0,
                                color: sc,
                                ..Shadow::default()
                            });
                        }
                        cx.push_modal(frame);
                    }

                    if !self.target_area_clickable {
                        let blocker = el()
                            .key(format!("{}/mask-target-blocker", self.key))
                            .role("none")
                            .pin(Some(x0), Some(y0), None, None)
                            .w(cut_w)
                            .h(cut_h)
                            .a11y_hidden()
                            .hit()
                            .on_press(band_press);
                        cx.push_modal(blocker);
                    }
                } else {
                    let full_mask = mask_band(format!("{}/mask", self.key), mask_fill, band_press)
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
                    let mapped = self.parts.apply_part(TourPart::Mask, full_mask, theme);
                    cx.push_modal(mapped);
                }
            } else {
                let full_mask = mask_band(format!("{}/mask", self.key), mask_fill, band_press)
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
                let mapped = self.parts.apply_part(TourPart::Mask, full_mask, theme);
                cx.push_modal(mapped);
            }
        } else {
            // Non-modal mode: passive outside-press dismissal lets background UI stay interactive.
            let mut dismiss = PopupDismiss::new(
                format!("{}/dismiss", self.key),
                close_handler.clone(),
            )
            .protect_popup(card_key.clone());
            if self.target_area_clickable {
                dismiss = dismiss.protect_trigger_opt(target_key.clone());
            }
            let (observer, probes) = dismiss.build_with_probes(cx);
            cx.push_modal(observer);
            for probe in probes {
                cx.push_modal(probe);
            }
        }

        // 2. Card palette matching `tour.scss` (`Default` vs `Primary`).
        let card_bg = if is_primary {
            theme.primary.base
        } else {
            theme.bg_color
        };
        let card_border = if is_primary {
            (0.0, Color::TRANSPARENT)
        } else {
            (1.0, theme.border_color_light)
        };
        let title_color = if is_primary {
            Color::WHITE
        } else {
            theme.text_color_primary
        };
        let body_color = if is_primary {
            Color::WHITE
        } else {
            theme.text_color_primary
        };
        let close_color = if is_primary {
            Color::WHITE
        } else {
            theme.info.base
        };
        let close_hover_color = if is_primary {
            Color::WHITE
        } else {
            theme.primary.base
        };
        let close_hover_fill = if is_primary {
            Color::WHITE.alpha(0.16)
        } else {
            theme.fill_color_light
        };

        // 3. Header, body, indicators, action buttons, and close button.
        let title_style =
            TextStyle::new(TOUR_TITLE_FONT_SIZE, TOUR_TITLE_FONT_WEIGHT).lh(theme.font_line_height_primary);
        let aria_label = step
            .title
            .as_ref()
            .and_then(Slot::search_text)
            .map(str::to_owned);

        let mut header_el = row()
            .key(format!("{}/header", self.key))
            .w_full()
            .min_w(0.0)
            .pb(TOUR_PADDING_PRIMARY)
            .center_y();
        if merged_show_close {
            header_el = header_el.pr(TOUR_PADDING_PRIMARY + TOUR_CLOSE_ICON_SIZE + 8.0);
        }
        if let Some(ref title_slot) = step.title {
            let rendered_title = title_slot.render_text_with(cx, |txt, _| {
                text(txt.to_owned())
                    .w_full()
                    .min_w(0.0)
                    .font(title_style)
                    .color(title_color)
                    .wrap()
            });
            let mapped_title = self.parts.apply_part(TourPart::Title, rendered_title, theme);
            header_el = header_el.child(mapped_title);
        }
        let header_el = self.parts.apply_part(TourPart::Header, header_el, theme);

        let mut body_el = col()
            .key(format!("{}/body", self.key))
            .w_full()
            .min_w(0.0)
            .gap(8.0);
        if let Some(ref desc_slot) = step.description {
            let rendered_body = desc_slot.render_text_with(cx, |txt, _| {
                text(txt.to_owned())
                    .w_full()
                    .min_w(0.0)
                    .font(theme.font_base())
                    .color(body_color)
                    .wrap()
            });
            body_el = body_el.child(rendered_body);
        }
        let body_el = self.parts.apply_part(TourPart::Body, body_el, theme);

        let indicators_el = if let Some(ref render_ind) = self.indicators {
            render_ind(cx, current_idx, total)
        } else {
            let mut dots = row().gap(TOUR_INDICATOR_GAP).center_y();
            for i in 0..total {
                let dot_color = if i == current_idx {
                    if is_primary {
                        Color::WHITE
                    } else {
                        theme.primary.base
                    }
                } else if is_primary {
                    Color::WHITE.alpha(0.15)
                } else {
                    theme.info.light_9
                };
                dots = dots.child(
                    el().key(format!("{}/dot-{i}", self.key))
                        .w(TOUR_INDICATOR_SIZE)
                        .h(TOUR_INDICATOR_SIZE)
                        .radius(TOUR_INDICATOR_SIZE * 0.5)
                        .fill(dot_color),
                );
            }
            dots
        };
        let indicators_el = self
            .parts
            .apply_part(TourPart::Indicators, indicators_el, theme);

        let mut buttons_row = row().gap(8.0).center_y();
        if current_idx > 0 {
            let props = step.prev_button_props.as_ref();
            let prev_label = props
                .and_then(|p| p.label.clone())
                .unwrap_or_else(|| locale.tour.previous.clone());
            let prev_type = props.and_then(|p| p.button_type).unwrap_or(ButtonType::Default);
            let mut prev_btn = Button::new(prev_label)
                .key(format!("{}/prev", self.key))
                .size(ComponentSize::Small)
                .button_type(prev_type)
                .disabled(props.is_some_and(|p| p.disabled))
                .on_press_handler(prev_handler.clone());
            if let Some(plain) = props.and_then(|p| p.plain) {
                prev_btn = prev_btn.plain(plain);
            }
            if is_primary && prev_type == ButtonType::Default {
                let p_base = theme.primary.base;
                let p_l9 = theme.primary.light_9;
                prev_btn = prev_btn
                    .map_part(ButtonPart::Root, move |node, _| {
                        node.fill(Color::WHITE)
                            .border(1.0, p_base)
                            .hover_fill(p_l9)
                    })
                    .map_part(ButtonPart::Content, move |node, _| node.color(p_base));
            }
            buttons_row = buttons_row.child(prev_btn.build(cx));
        }

        {
            let props = step.next_button_props.as_ref();
            let next_label = props.and_then(|p| p.label.clone()).unwrap_or_else(|| {
                if is_last_step {
                    locale.tour.finish.clone()
                } else {
                    locale.tour.next.clone()
                }
            });
            let default_next_type = ButtonType::Primary;
            let next_type = props.and_then(|p| p.button_type).unwrap_or(default_next_type);
            let mut next_btn = Button::new(next_label)
                .key(format!("{}/next", self.key))
                .size(ComponentSize::Small)
                .button_type(next_type)
                .disabled(props.is_some_and(|p| p.disabled))
                .on_press_handler(next_handler.clone());
            if let Some(plain) = props.and_then(|p| p.plain) {
                next_btn = next_btn.plain(plain);
            }
            if is_primary && next_type == ButtonType::Primary {
                next_btn = next_btn.map_part(ButtonPart::Root, |node, _| {
                    node.border(1.0, Color::WHITE)
                });
            }
            buttons_row = buttons_row.child(next_btn.build(cx));
        }

        let footer_el = row()
            .key(format!("{}/footer", self.key))
            .w_full()
            .min_w(0.0)
            .pt(TOUR_PADDING_PRIMARY)
            .justify_between()
            .center_y()
            .gap(12.0)
            .child(indicators_el)
            .child(buttons_row);
        let footer_el = self.parts.apply_part(TourPart::Footer, footer_el, theme);

        let mut card = col()
            .key(card_key.clone())
            .role("dialog")
            .padding(TOUR_PADDING_PRIMARY)
            .max_w(vw.max(120.0))
            .child(header_el)
            .child(body_el)
            .child(footer_el);

        if merged_show_close {
            let close_btn = CloseIconButton::new()
                .key(format!("{}/close", self.key))
                .size(TOUR_CLOSE_BTN_SIZE)
                .icon_size(TOUR_CLOSE_ICON_SIZE)
                .icon(merged_close_icon)
                .label(locale.tour.close.clone())
                .icon_color(close_color)
                .hover_icon_color(close_hover_color)
                .hover_fill(close_hover_fill)
                .on_press(close_handler.clone())
                .build(cx)
                .pin(None, Some(0.0), Some(0.0), None);
            let mapped_close = self.parts.apply_part(TourPart::CloseBtn, close_btn, theme);
            card = card.child(mapped_close);
        }

        // Left / Right arrow key navigation matching `step.vue`.
        let nav_prev = prev_handler;
        let nav_next = next_handler;
        let kb_handler = KeyHandler::from_erased(move |s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
            match ev.key {
                Key::Left => {
                    if current_idx > 0 {
                        nav_prev.call(s, tx);
                        true
                    } else {
                        false
                    }
                }
                Key::Right => {
                    nav_next.call(s, tx);
                    true
                }
                _ => false,
            }
        });

        let ret_key = self.focus_return.clone();
        if let Some(ref anchor_key) = target_key {
            let mut frame = PopperFrame::new(card_key.clone(), anchor_key.clone())
                .placement(merged_placement)
                .gap(self.offset)
                .width_mode(PopupWidthMode::Fixed(merged_width.min(vw)))
                .radius(theme.border_radius_base)
                .bg(card_bg)
                .border(card_border.0, card_border.1)
                .role("dialog")
                .arrow(merged_show_arrow)
                .anchored(true)
                .instant_hover(false)
                .swallow_press(true);
            if let Some(lbl) = aria_label {
                frame = frame.label(lbl);
            }
            if let Some(ret) = ret_key {
                frame = frame.focus_return(ret);
            }
            if self.close_on_press_escape {
                frame = frame.on_close(close_handler);
            }
            let mut built_card = frame.apply(card, cx).chain_on_key_handler(kb_handler);
            built_card = self.parts.apply_part(TourPart::Card, built_card, theme);
            built_card = self.parts.apply_root(built_card, theme);
            cx.push_modal(built_card);
        } else {
            card = card
                .w(merged_width.min(vw))
                .max_w_frac(1.0)
                .radius(theme.border_radius_base)
                .fill(card_bg)
                .hit()
                .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
            if card_border.0 > 0.0 {
                card = card.border(card_border.0, card_border.1);
            }
            card = theme.apply_shadow(card, &theme.box_shadow_light);
            if let Some(lbl) = aria_label {
                card = card.label(lbl);
            }
            if let Some(ret) = ret_key {
                card = card.focus_return(ret);
            }
            if self.close_on_press_escape {
                card = card.on_escape_handler(close_handler);
            }
            card = card.chain_on_key_handler(kb_handler);
            card = self.parts.apply_part(TourPart::Card, card, theme);
            card = self.parts.apply_root(card, theme);
            let tr = MotionPrimitives::modal_transition(theme);
            let layer = col()
                .key(format!("{}/center-layer", self.key))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .frame_motion(Anim::INSTANT)
                .child(tr.apply_dialog(card));
            cx.push_modal(layer);
        }

        host
    }
}

fn mask_band(key: String, fill: Color, on_press: TxHandler) -> El {
    el().key(key)
        .role("none")
        .fill(fill)
        .a11y_hidden()
        .frame_motion(Anim::INSTANT)
        .transition(Transition::none())
        .instant_changes()
        .hit()
        .on_press(on_press)
}

#[allow(clippy::too_many_arguments)]
fn build_target_probe(
    key: String,
    target_key: String,
    side: Side,
    align: Align,
    is_tl: bool,
    store: ep_primitives::store::WidgetStore,
    scope: String,
    rect_store_key: String,
) -> El {
    let tkey_for_cb = target_key.clone();
    el().key(key)
        .role("none")
        .w(0.0)
        .h(0.0)
        .inert()
        .a11y_hidden()
        .frame_motion(Anim::INSTANT)
        .transition(Transition::none())
        .instant_changes()
        .anchored(target_key, side, align, 0.0)
        .anchored_margin(0.0)
        .on_layout_any(move |rect, tx| {
            let pt = [rect[0], rect[1]];
            let mut changed = false;
            store.update_in_place_silent::<TourTargetRectState>(
                &scope,
                &rect_store_key,
                TourTargetRectState::default,
                |st| {
                    if st.target_key != tkey_for_cb {
                        st.target_key = tkey_for_cb.clone();
                        st.tl = None;
                        st.br = None;
                        changed = true;
                    }
                    let slot = if is_tl { &mut st.tl } else { &mut st.br };
                    let diff = slot.is_none_or(|prev| {
                        (prev[0] - pt[0]).abs() > RECT_EPS || (prev[1] - pt[1]).abs() > RECT_EPS
                    });
                    if diff {
                        *slot = Some(pt);
                        changed = true;
                    }
                },
            );
            if !changed {
                tx.live_only();
            }
        })
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    use super::*;

    #[derive(Default)]
    struct TestState {
        open: bool,
        current: usize,
        changes: Vec<usize>,
        closes: Vec<usize>,
        finishes: usize,
        target_clicks: usize,
        bg_clicks: usize,
    }

    fn has_text(h: &RuneTestHarness<TestState>, needle: &str) -> bool {
        h.elements()
            .into_iter()
            .any(|e| e.text.as_deref() == Some(needle))
    }

    #[test]
    fn uncontrolled_step_navigation_finish_and_reset() {
        let mut h = RuneTestHarness::with_config(
            TestState::default(),
            |_, cx| {
                col()
                    .padding(24.0)
                    .gap(16.0)
                    .child(
                        Button::new("Begin Tour")
                            .key("start-btn")
                            .primary()
                            .on_press_any({
                                let st = cx.store().clone();
                                let sc = cx.scope().to_owned();
                                move |_| {
                                    st.set(&sc, "__tour_open:t1", TourOpenState { open: true });
                                }
                            })
                            .build(cx),
                    )
                    .child(Button::new("Target 1").key("tgt-1").build(cx))
                    .child(Button::new("Target 2").key("tgt-2").build(cx))
                    .child(
                        Tour::new("t1")
                            .focus_return("start-btn")
                            .step(
                                TourStep::new()
                                    .target_key("tgt-1")
                                    .title("Step One")
                                    .description("First description"),
                            )
                            .step(
                                TourStep::new()
                                    .target_key("tgt-2")
                                    .title("Step Two")
                                    .description("Second description"),
                            )
                            .on_change(|s: &mut TestState, idx| s.changes.push(idx))
                            .on_close(|s: &mut TestState, idx| s.closes.push(idx))
                            .on_finish(|s: &mut TestState| s.finishes += 1)
                            .build(cx),
                    )
            },
            (960.0, 640.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.set_motion(false);
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        // Initially closed.
        assert!(!has_text(&h, "Step One"));

        h.click_key("start-btn");
        h.pump_until_idle(1.0 / 60.0, 10);
        h.assert_no_duplicate_keys();
        assert!(has_text(&h, "Step One"));
        assert!(h.presented("t1/prev").is_none());
        assert!(has_text(&h, "Next"));

        // Advance to step 2.
        h.click_key("t1/next");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_text(&h, "Step Two"));
        assert!(h.presented("t1/prev").is_some());
        assert!(has_text(&h, "Finish"));
        assert_eq!(h.state().changes, vec![1]);

        // Go back to step 1.
        h.click_key("t1/prev");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_text(&h, "Step One"));
        assert_eq!(h.state().changes, vec![1, 0]);

        // Advance with Right arrow and finish.
        h.click_key("t1/next");
        h.pump_until_idle(1.0 / 60.0, 10);
        h.click_key("t1/next");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(!has_text(&h, "Step Two"));
        assert_eq!(h.state().finishes, 1);
        assert_eq!(h.state().closes, vec![1]);

        // Re-opening resets uncontrolled step index to 0.
        h.click_key("start-btn");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_text(&h, "Step One"));
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn escape_policy_focus_return_and_locale_copy() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: false,
                current: 1,
                ..TestState::default()
            },
            |s, cx| {
                col()
                    .padding(24.0)
                    .gap(16.0)
                    .child(
                        Button::new("Open")
                            .key("esc-trigger")
                            .on_press(|st: &mut TestState| st.open = true)
                            .build(cx),
                    )
                    .child(
                        Tour::new("t-esc")
                            .open(s.open)
                            .current(s.current)
                            .tour_type(TourType::Primary)
                            .focus_return("esc-trigger")
                            .step(TourStep::new().title("Center One").description("D1"))
                            .step(TourStep::new().title("Center Two").description("D2"))
                            .on_open_change(|st: &mut TestState, open| st.open = open)
                            .on_current_change(|st: &mut TestState, idx| st.current = idx)
                            .on_close(|st: &mut TestState, idx| st.closes.push(idx))
                            .build(cx),
                    )
            },
            (800.0, 560.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.set_motion(false);

        // Open via keyboard so focus_return has an active keyboard focus origin.
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(has_text(&h, "Previous"));
        assert!(has_text(&h, "Finish"));

        h.set_locale(ElLocale::zh_cn());
        h.pump_until_idle(1.0 / 60.0, 5);
        assert!(has_text(&h, "上一步"));
        assert!(has_text(&h, "结束导览"));

        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(!h.state().open);
        assert_eq!(h.state().closes, vec![1]);
        h.assert_focus_returned("esc-trigger");
    }

    #[test]
    fn non_modal_popup_dismiss_and_target_click_passthrough() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                col()
                    .padding(24.0)
                    .gap(16.0)
                    .child(
                        row()
                            .gap(16.0)
                            .child(
                                Button::new("Target")
                                    .key("nm-target")
                                    .on_press(|st: &mut TestState| st.target_clicks += 1)
                                    .build(cx),
                            )
                            .child(
                                Button::new("Outside")
                                    .key("nm-outside")
                                    .on_press(|st: &mut TestState| st.bg_clicks += 1)
                                    .build(cx),
                            ),
                    )
                    .child(
                        Tour::new("t-nm")
                            .open(s.open)
                            .mask(false)
                            .tour_type(TourType::Primary)
                            .step(
                                TourStep::new()
                                    .target_key("nm-target")
                                    .title("Non-modal")
                                    .description("Click outside to dismiss"),
                            )
                            .on_open_change(|st: &mut TestState, open| st.open = open)
                            .build(cx),
                    )
            },
            (800.0, 560.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.set_motion(false);
        h.pump_until_idle(1.0 / 60.0, 10);
        h.assert_no_duplicate_keys();

        // Clicking the target keeps the tour open and triggers target click.
        h.click_key("nm-target");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(h.state().open);
        assert_eq!(h.state().target_clicks, 1);

        // Clicking outside dismisses via passive `PopupDismiss` while firing background click.
        h.click_key("nm-outside");
        h.pump_until_idle(1.0 / 60.0, 10);
        assert!(!h.state().open);
        assert_eq!(h.state().bg_clicks, 1);
    }

    #[test]
    fn custom_indicators_and_zero_fps_idle() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                col()
                    .padding(24.0)
                    .child(
                        Tour::new("t-ind")
                            .open(s.open)
                            .indicators(|icx, cur, total| {
                                text(format!("{} / {}", cur + 1, total))
                                    .font(icx.theme().font_sm())
                                    .color(icx.theme().text_color_secondary)
                            })
                            .step(TourStep::new().title("A").description("Body A"))
                            .step(
                                TourStep::new()
                                    .title("B")
                                    .description("Body B")
                                    .next_button(TourButtonProps::new().label("Done Now")),
                            )
                            .on_open_change(|st: &mut TestState, open| st.open = open)
                            .build(cx),
                    )
            },
            (800.0, 560.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(has_text(&h, "1 / 2"));
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        h.click_key("t-ind/next");
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(has_text(&h, "2 / 2"));
        assert!(has_text(&h, "Done Now"));
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }
}
