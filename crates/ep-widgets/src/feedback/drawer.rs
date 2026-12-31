//! Element Plus `2.14.10` `Drawer` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/drawer/` and
//! `.ref/element-plus/packages/theme-chalk/src/drawer.scss`.

use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Drag, DragHandler, El, Phase, ScrollSpec, StateAccess, Transition, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
pub use ep_primitives::drawer::DrawerPlacement;
use ep_primitives::primitives::{
    CloseIconButton, DragSession, MotionPrimitives, PartModifiers, Slot,
};
use ep_primitives::theme_ext::ElThemeExt;

/// Default drawer size matching Element Plus `drawerProps.size` (`"30%"`).
pub const DEFAULT_DRAWER_SIZE_PERCENT: f32 = 30.0;

/// Primary padding matching Element Plus `$drawer-padding-primary` fallback (`20px`).
pub const DRAWER_PADDING_PRIMARY: f32 = 20.0;

/// Gap below the drawer header matching Element Plus `.el-drawer__header { margin-bottom: 32px; }`.
pub const DRAWER_HEADER_MARGIN_BOTTOM: f32 = 32.0;

/// Resize hit-strip thickness matching Element Plus `$drawer-dragger-size` (`8px`).
pub const DRAWER_DRAGGER_SIZE: f32 = 8.0;

/// Hover indicator thickness matching Element Plus `.el-drawer__dragger::before` (`3px`).
const DRAWER_DRAGGER_BAR_THICKNESS: f32 = 3.0;

/// Minimum fallback width/height (in logical points) when viewport dimensions are unset.
const FALLBACK_VIEWPORT_WIDTH: f32 = 1280.0;
const FALLBACK_VIEWPORT_HEIGHT: f32 = 720.0;
const DEFAULT_MIN_RESIZE_PX: f32 = 48.0;

/// Drawer panel extent along its opening axis (`Percent` of viewport or fixed `Px`).
///
/// Mirrors Element Plus `DrawerProps['size']`: numeric values are interpreted as pixels, and
/// strings ending with `'%'` are interpreted as percentages (otherwise parsed as pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawerSize {
    /// Percentage of the viewport span along the opening axis (`0.0..=100.0`).
    Percent(f32),
    /// Fixed size in logical points (`>= 0.0`).
    Px(f32),
}

impl Default for DrawerSize {
    fn default() -> Self {
        Self::Percent(DEFAULT_DRAWER_SIZE_PERCENT)
    }
}

impl DrawerSize {
    /// Parses an Element Plus size string (e.g. `"30%"`, `"360px"`, `"420"`).
    ///
    /// Invalid or non-finite inputs fall back to `30%`.
    pub fn parse(raw: &str) -> Self {
        let trimmed = raw.trim();
        if let Some(pct) = trimmed.strip_suffix('%') {
            if let Ok(val) = pct.trim().parse::<f32>()
                && val.is_finite()
            {
                return Self::Percent(val.clamp(0.0, 100.0));
            }
            return Self::default();
        }
        let num = trimmed.strip_suffix("px").unwrap_or(trimmed).trim();
        if let Ok(val) = num.parse::<f32>()
            && val.is_finite()
        {
            return Self::Px(val.max(0.0));
        }
        Self::default()
    }

    /// Resolves this size into logical points against `axis_span`.
    pub fn resolve(self, axis_span: f32) -> f32 {
        let span = if axis_span.is_finite() && axis_span > 0.0 {
            axis_span
        } else {
            FALLBACK_VIEWPORT_WIDTH
        };
        match self {
            Self::Percent(p) => {
                let pct = if p.is_finite() { p.clamp(0.0, 100.0) } else { 30.0 };
                span * (pct / 100.0)
            }
            Self::Px(px) => {
                if px.is_finite() {
                    px.max(0.0)
                } else {
                    span * (DEFAULT_DRAWER_SIZE_PERCENT / 100.0)
                }
            }
        }
    }
}

impl From<f32> for DrawerSize {
    fn from(value: f32) -> Self {
        Self::Px(value.max(0.0))
    }
}

impl From<i32> for DrawerSize {
    fn from(value: i32) -> Self {
        Self::Px((value.max(0)) as f32)
    }
}

impl From<u32> for DrawerSize {
    fn from(value: u32) -> Self {
        Self::Px(value as f32)
    }
}

impl From<&str> for DrawerSize {
    fn from(value: &str) -> Self {
        Self::parse(value)
    }
}

impl From<String> for DrawerSize {
    fn from(value: String) -> Self {
        Self::parse(&value)
    }
}

/// Resizing configuration matching Element Plus `DrawerProps['resizable']`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DrawerResizable {
    #[default]
    Disabled,
    Enabled {
        min_size: Option<DrawerSize>,
        max_size: Option<DrawerSize>,
    },
}

/// Semantic sub-parts of [`Drawer`] customizable via [`PartModifiers<DrawerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawerPart {
    Overlay,
    Panel,
    Header,
    Title,
    Close,
    Body,
    Footer,
    Dragger,
}

type HeaderRenderFn = Rc<dyn Fn(&UiCtx, TxHandler) -> El>;
type ResizeFn = Rc<dyn Fn(f32, &mut Tx)>;

#[derive(Clone, Debug)]
struct DrawerInternalState {
    open: bool,
    size_px: Option<f32>,
    last_direction: DrawerPlacement,
    last_size_spec: DrawerSize,
    is_dragging: bool,
}

impl Default for DrawerInternalState {
    fn default() -> Self {
        Self {
            open: false,
            size_px: None,
            last_direction: DrawerPlacement::Right,
            last_size_spec: DrawerSize::default(),
            is_dragging: false,
        }
    }
}

/// Element Plus `2.14.10` `Drawer` builder (`<el-drawer>`).
///
/// Emits its backdrop and edge-sliding panel onto `cx.push_modal(...)` when open, reusing
/// [`MotionPrimitives::drawer_transition`], [`CloseIconButton`], and [`DragSession`].
pub struct Drawer {
    key: Option<String>,
    open: Option<bool>,
    default_open: bool,
    title: Option<String>,
    direction: DrawerPlacement,
    size: DrawerSize,
    with_header: bool,
    show_close: bool,
    modal: bool,
    modal_fade: bool,
    modal_penetrable: bool,
    close_on_click_modal: bool,
    close_on_press_escape: bool,
    resizable: DrawerResizable,
    header_aria_level: u32,
    focus_return: Option<String>,
    close_label: Option<String>,
    header_slot: Option<Slot>,
    header_render: Option<HeaderRenderFn>,
    body: Option<Slot>,
    footer: Option<Slot>,
    close_handlers: Vec<TxHandler>,
    resize_handlers: Vec<ResizeFn>,
    parts: PartModifiers<DrawerPart>,
}

impl Default for Drawer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drawer {
    /// Creates a new `Drawer` with official Element Plus defaults:
    /// `direction = Right`, `size = "30%"`, `with_header = true`, `show_close = true`,
    /// `modal = true`, `modal_fade = true`, `close_on_click_modal = true`,
    /// `close_on_press_escape = true`.
    pub fn new() -> Self {
        Self {
            key: None,
            open: None,
            default_open: false,
            title: None,
            direction: DrawerPlacement::Right,
            size: DrawerSize::default(),
            with_header: true,
            show_close: true,
            modal: true,
            modal_fade: true,
            modal_penetrable: false,
            close_on_click_modal: true,
            close_on_press_escape: true,
            resizable: DrawerResizable::Disabled,
            header_aria_level: 2,
            focus_return: None,
            close_label: None,
            header_slot: None,
            header_render: None,
            body: None,
            footer: None,
            close_handlers: Vec::new(),
            resize_handlers: Vec::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key prefix (the panel itself carries `key`).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets controlled open state (`modelValue`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets the initial open state when `open` is omitted (uncontrolled mode).
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Sets the drawer header title text.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the edge from which the drawer opens (`Right`, `Left`, `Top`, `Bottom`).
    pub fn direction(mut self, direction: DrawerPlacement) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the drawer panel width (horizontal) or height (vertical), e.g. `"30%"` or `360.0`.
    pub fn size(mut self, size: impl Into<DrawerSize>) -> Self {
        self.size = size.into();
        self
    }

    /// Controls whether the header bar (title + close button) is displayed (`true` by default).
    pub fn with_header(mut self, with_header: bool) -> Self {
        self.with_header = with_header;
        self
    }

    /// Controls whether the header close button is displayed (`true` by default).
    pub fn show_close(mut self, show_close: bool) -> Self {
        self.show_close = show_close;
        self
    }

    /// Controls whether a dimmed backdrop mask is shown (`true` by default).
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Controls whether the backdrop mask fades in and out (`true` by default).
    pub fn modal_fade(mut self, modal_fade: bool) -> Self {
        self.modal_fade = modal_fade;
        self
    }

    /// Allows pointer events to pass through the overlay area when `modal(false)`.
    pub fn modal_penetrable(mut self, penetrable: bool) -> Self {
        self.modal_penetrable = penetrable;
        self
    }

    /// Controls whether clicking the backdrop closes the drawer (`true` by default).
    pub fn close_on_click_modal(mut self, close: bool) -> Self {
        self.close_on_click_modal = close;
        self
    }

    /// Controls whether pressing `Escape` closes the drawer (`true` by default).
    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    /// Enables or disables edge-drag resizing with default bounds.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = if resizable {
            DrawerResizable::Enabled {
                min_size: None,
                max_size: None,
            }
        } else {
            DrawerResizable::Disabled
        };
        self
    }

    /// Enables edge-drag resizing constrained between `min_size` and `max_size`.
    pub fn resizable_bounds(
        mut self,
        min_size: impl Into<DrawerSize>,
        max_size: impl Into<DrawerSize>,
    ) -> Self {
        self.resizable = DrawerResizable::Enabled {
            min_size: Some(min_size.into()),
            max_size: Some(max_size.into()),
        };
        self
    }

    /// Sets the semantic heading level for the default title (`2` by default).
    pub fn header_aria_level(mut self, level: u32) -> Self {
        self.header_aria_level = level.clamp(1, 6);
        self
    }

    /// Restores keyboard focus to `key` when the drawer closes.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.focus_return = Some(key.into());
        self
    }

    /// Overrides the close button accessible label (defaults lazily to `cx.locale().drawer.close`).
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Replaces the default header title with a static or context-rendered [`Slot`].
    pub fn header(mut self, slot: impl Into<Slot>) -> Self {
        self.header_slot = Some(slot.into());
        self.header_render = None;
        self
    }

    /// Replaces the default header title with a render closure receiving `(cx, close_handler)`.
    pub fn header_with(mut self, f: impl Fn(&UiCtx, TxHandler) -> El + 'static) -> Self {
        self.header_render = Some(Rc::new(f));
        self.header_slot = None;
        self
    }

    /// Sets the main scrollable body content slot.
    pub fn body(mut self, slot: impl Into<Slot>) -> Self {
        self.body = Some(slot.into());
        self
    }

    /// Sets the optional bottom footer slot (right-aligned).
    pub fn footer(mut self, slot: impl Into<Slot>) -> Self {
        self.footer = Some(slot.into());
        self
    }

    /// Registers a typed callback invoked when the drawer requests to close.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction callback invoked when the drawer requests to close.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased callback invoked when the drawer requests to close.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the drawer requests to close.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.close_handlers.push(handler);
        self
    }

    /// Registers a state-erased callback receiving the resized pixel extent during edge drags.
    pub fn on_resize_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.resize_handlers.push(Rc::new(f));
        self
    }

    /// Attaches semantic [`PartModifiers<DrawerPart>`] hooks.
    pub fn parts(mut self, parts: PartModifiers<DrawerPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Builds the drawer anchor marker and pushes the modal overlay to `cx.push_modal(...)`
    /// while open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let base_key = self.key.unwrap_or_else(|| "ep-drawer".to_owned());
        let state_key = format!("{base_key}:state");
        let default_open = self.default_open;
        let direction = self.direction;
        let size_spec = self.size;
        let is_controlled = self.open.is_some();

        let controlled_snapshot = self.open.map(|open| {
            // Keep store synced with controlled open while preserving current drag/size state.
            let mut cur = store
                .get::<DrawerInternalState>(&scope, &state_key)
                .unwrap_or_else(|| DrawerInternalState {
                    open,
                    size_px: None,
                    last_direction: direction,
                    last_size_spec: size_spec,
                    is_dragging: false,
                });
            cur.open = open;
            cur
        });
        let mut internal = store.resolve_state(
            &scope,
            &state_key,
            controlled_snapshot.as_ref(),
            || DrawerInternalState {
                open: default_open,
                size_px: None,
                last_direction: direction,
                last_size_spec: size_spec,
                is_dragging: false,
            },
        );

        // Reset custom dragged size if the caller switched drawer direction or base size prop.
        if internal.last_direction != direction || internal.last_size_spec != size_spec {
            internal.last_direction = direction;
            internal.last_size_spec = size_spec;
            internal.size_px = None;
            internal.is_dragging = false;
            store.set_silent(&scope, &state_key, internal.clone());
        }

        let anchor = el()
            .key(format!("{base_key}/anchor"))
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden();

        if !internal.open {
            return anchor;
        }

        let is_horizontal = matches!(direction, DrawerPlacement::Left | DrawerPlacement::Right);
        let axis_span = if is_horizontal {
            if theme.viewport_width.is_finite() && theme.viewport_width > 0.0 {
                theme.viewport_width
            } else {
                FALLBACK_VIEWPORT_WIDTH
            }
        } else if theme.viewport_height.is_finite() && theme.viewport_height > 0.0 {
            theme.viewport_height
        } else {
            FALLBACK_VIEWPORT_HEIGHT
        };

        let base_size_px = size_spec.resolve(axis_span);
        let (min_px, max_px) = resolve_resize_bounds(self.resizable, axis_span);
        let panel_size_px = match self.resizable {
            DrawerResizable::Enabled { .. } => {
                internal.size_px.unwrap_or(base_size_px).clamp(min_px, max_px)
            }
            DrawerResizable::Disabled => base_size_px.clamp(0.0, axis_span),
        };

        let close_handlers = self.close_handlers;
        let close_store = store.clone();
        let close_scope = scope.clone();
        let close_state_key = state_key.clone();
        let close_handler = TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
            if !is_controlled {
                close_store.update(
                    &close_scope,
                    &close_state_key,
                    DrawerInternalState::default,
                    |entry| {
                        entry.open = false;
                        entry.is_dragging = false;
                    },
                );
            }
            for h in &close_handlers {
                h.call(s.reborrow(), tx);
            }
        });

        let tr = MotionPrimitives::drawer_transition(direction, theme);
        let parts = &self.parts;
        let penetrable = self.modal_penetrable && !self.modal;

        let mut panel = col()
            .key(base_key.clone())
            .role("dialog")
            .fill(theme.bg_color_overlay)
            .clip_soft(0.0)
            .frame_motion(Anim::INSTANT)
            .hit()
            .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));

        if let Some(ref t) = self.title
            && !t.is_empty()
        {
            panel = panel.label(t.clone());
        }

        // Subtle inward-edge divider improves separation on dark surfaces alongside box-shadow-dark.
        let edge_border = if theme.dark {
            theme.border_color_lighter
        } else {
            theme.border_color_extra_light
        };
        panel = match direction {
            DrawerPlacement::Right => panel
                .w(panel_size_px)
                .h_full()
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .border_sides([0.0, 0.0, 0.0, 1.0], edge_border),
            DrawerPlacement::Left => panel
                .w(panel_size_px)
                .h_full()
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                .border_sides([0.0, 1.0, 0.0, 0.0], edge_border),
            DrawerPlacement::Top => panel
                .w_full()
                .h(panel_size_px)
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .border_sides([0.0, 0.0, 1.0, 0.0], edge_border),
            DrawerPlacement::Bottom => panel
                .w_full()
                .h(panel_size_px)
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .border_sides([1.0, 0.0, 0.0, 0.0], edge_border),
        };

        panel = theme.apply_shadow(panel, &theme.box_shadow_dark);

        if self.with_header {
            let header_content = if let Some(render_fn) = self.header_render {
                row()
                    .grow(1.0)
                    .min_w(0.0)
                    .center_y()
                    .child(render_fn(cx, close_handler.clone()))
            } else if let Some(slot) = self.header_slot {
                row().grow(1.0).min_w(0.0).center_y().child(slot.render_styled(
                    cx,
                    theme.heading(self.header_aria_level.min(4) as u8),
                    theme.text_color_primary,
                ))
            } else {
                let title_str = self.title.unwrap_or_default();
                let title_el = text(title_str)
                    .key(format!("{base_key}/title"))
                    .grow(1.0)
                    .min_w(0.0)
                    .font(theme.font_md())
                    .color(theme.text_color_primary)
                    .wrap();
                parts.apply_part(DrawerPart::Title, title_el, theme)
            };

            let mut header_row = row()
                .key(format!("{base_key}/header"))
                .w_full()
                .min_w(0.0)
                .pt(DRAWER_PADDING_PRIMARY)
                .px(DRAWER_PADDING_PRIMARY)
                .pb(DRAWER_HEADER_MARGIN_BOTTOM)
                .gap(12.0)
                .center_y()
                .shrink_by(0.0)
                .child(header_content);

            if self.show_close {
                let close_aria = self
                    .close_label
                    .unwrap_or_else(|| cx.locale().drawer.close.clone());
                let close_btn = CloseIconButton::new()
                    .key(format!("{base_key}/close"))
                    .label(close_aria)
                    .size(28.0)
                    .icon_size(theme.font_size_extra_large.min(18.0))
                    .icon_color(theme.text_color_secondary)
                    .hover_icon_color(theme.primary.base)
                    .no_hover_fill()
                    .on_press(close_handler.clone())
                    .build(cx);
                let close_btn = parts.apply_part(DrawerPart::Close, close_btn, theme);
                header_row = header_row.child(close_btn);
            }

            let header_row = parts.apply_part(DrawerPart::Header, header_row, theme);
            panel = panel.child(header_row);
        }

        let body_inner = self
            .body
            .map(|slot| slot.render_styled(cx, theme.font_base(), theme.text_color_regular))
            .unwrap_or_else(el);
        let body_el = col()
            .key(format!("{base_key}/body"))
            .w_full()
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .padding(DRAWER_PADDING_PRIMARY)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(body_inner);
        let body_el = parts.apply_part(DrawerPart::Body, body_el, theme);
        panel = panel.child(body_el);

        if let Some(footer_slot) = self.footer {
            let footer_inner =
                footer_slot.render_styled(cx, theme.font_base(), theme.text_color_regular);
            let footer_el = row()
                .key(format!("{base_key}/footer"))
                .w_full()
                .min_w(0.0)
                .px(DRAWER_PADDING_PRIMARY)
                .pt(10.0)
                .pb(DRAWER_PADDING_PRIMARY)
                .justify_end()
                .center_y()
                .shrink_by(0.0)
                .child(footer_inner);
            let footer_el = parts.apply_part(DrawerPart::Footer, footer_el, theme);
            panel = panel.child(footer_el);
        }

        if matches!(self.resizable, DrawerResizable::Enabled { .. }) {
            let dragger = build_dragger(
                &base_key,
                direction,
                min_px,
                max_px,
                panel_size_px,
                internal.is_dragging,
                store,
                scope,
                state_key,
                self.resize_handlers,
                theme,
            );
            let dragger = parts.apply_part(DrawerPart::Dragger, dragger, theme);
            panel = panel.child(dragger);
        }

        let panel = parts.apply_part(DrawerPart::Panel, panel, theme);
        let panel = tr.apply_panel(panel);

        if penetrable {
            // `modal(false)` + `modal_penetrable(true)`: emit just the edge panel so background
            // controls keep full hover, cursor, scroll, and single-click pass-through.
            let mut floating_panel = panel;
            if let Some(ret) = self.focus_return {
                floating_panel = floating_panel.focus_return(ret);
            }
            if self.close_on_press_escape {
                floating_panel = floating_panel.on_escape_handler(close_handler);
            }
            cx.push_modal(floating_panel);
            return anchor;
        }

        if !self.modal && !self.close_on_click_modal {
            // Non-modal, non-dismissing backdrop: mount only the panel so outside UI remains live.
            let mut floating_panel = panel;
            if let Some(ret) = self.focus_return {
                floating_panel = floating_panel.focus_return(ret);
            }
            if self.close_on_press_escape {
                floating_panel = floating_panel.on_escape_handler(close_handler);
            }
            cx.push_modal(floating_panel);
            return anchor;
        }

        let overlay_fill = if self.modal {
            theme.overlay_color_lighter
        } else {
            Color::TRANSPARENT
        };

        let mut overlay = el()
            .key(format!("{base_key}/overlay"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(overlay_fill)
            .cursor(Cursor::Default);

        if self.close_on_click_modal {
            overlay = overlay.on_press(close_handler.clone());
        } else {
            overlay = overlay
                .hit()
                .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        }

        if let Some(ret) = self.focus_return {
            overlay = overlay.focus_return(ret);
        }
        if self.close_on_press_escape {
            overlay = overlay.on_escape_handler(close_handler);
        }

        let overlay = parts.apply_part(DrawerPart::Overlay, overlay, theme);
        let overlay = if self.modal_fade && self.modal {
            tr.apply_scrim(overlay)
        } else {
            overlay
                .transition(Transition::none())
                .transition_motion(Anim::INSTANT, Anim::INSTANT)
        };

        cx.push_modal(overlay.child(panel));
        anchor
    }
}

fn resolve_resize_bounds(resizable: DrawerResizable, axis_span: f32) -> (f32, f32) {
    let default_min = DEFAULT_MIN_RESIZE_PX.min(axis_span);
    match resizable {
        DrawerResizable::Disabled => (0.0, axis_span),
        DrawerResizable::Enabled { min_size, max_size } => {
            let min_px = min_size
                .map(|s| s.resolve(axis_span).clamp(0.0, axis_span))
                .unwrap_or(default_min);
            let max_px = max_size
                .map(|s| s.resolve(axis_span).clamp(min_px, axis_span))
                .unwrap_or(axis_span);
            (min_px, max_px)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_dragger(
    base_key: &str,
    direction: DrawerPlacement,
    min_px: f32,
    max_px: f32,
    current_size_px: f32,
    is_dragging: bool,
    store: ep_primitives::store::WidgetStore,
    scope: String,
    state_key: String,
    resize_handlers: Vec<ResizeFn>,
    theme: &ep_tokens::theme::ElTheme,
) -> El {
    let (session, cursor, mut handle, mut indicator) = match direction {
        DrawerPlacement::Right => (
            DragSession::horizontal()
                .reversed(true)
                .range(min_px, max_px),
            Cursor::ResizeColumn,
            el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w(DRAWER_DRAGGER_SIZE)
                .h_full(),
            el().pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w(DRAWER_DRAGGER_BAR_THICKNESS)
                .h_full(),
        ),
        DrawerPlacement::Left => (
            DragSession::horizontal()
                .reversed(false)
                .range(min_px, max_px),
            Cursor::ResizeColumn,
            el().pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(DRAWER_DRAGGER_SIZE)
                .h_full(),
            el().pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(DRAWER_DRAGGER_BAR_THICKNESS)
                .h_full(),
        ),
        DrawerPlacement::Top => (
            DragSession::vertical()
                .reversed(false)
                .range(min_px, max_px),
            Cursor::ResizeRow,
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .w_full()
                .h(DRAWER_DRAGGER_SIZE),
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .w_full()
                .h(DRAWER_DRAGGER_BAR_THICKNESS),
        ),
        DrawerPlacement::Bottom => (
            DragSession::vertical()
                .reversed(true)
                .range(min_px, max_px),
            Cursor::ResizeRow,
            el().pin(Some(0.0), Some(0.0), Some(0.0), None)
                .w_full()
                .h(DRAWER_DRAGGER_SIZE),
            el().pin(Some(0.0), Some(0.0), Some(0.0), None)
                .w_full()
                .h(DRAWER_DRAGGER_BAR_THICKNESS),
        ),
    };

    indicator = indicator.fill(theme.primary.base).inert().a11y_hidden();
    indicator = if is_dragging {
        indicator.opacity(1.0)
    } else {
        indicator.group_opacity(0.0, 1.0)
    };

    handle = handle
        .key(format!("{base_key}/dragger"))
        .role("separator")
        .hover_group_pointer()
        .cursor(cursor)
        .on_drag_handler(DragHandler::from_erased(
            move |_: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                let start = if d.phase == Phase::Down {
                    store
                        .get::<DrawerInternalState>(&scope, &state_key)
                        .and_then(|st| st.size_px)
                        .unwrap_or(current_size_px)
                } else {
                    d.data
                };
                let outcome = session.step_delta(d, start, 1.0);
                let next_px = outcome.value();
                let dragging_now = outcome.is_live();
                store.update(
                    &scope,
                    &state_key,
                    DrawerInternalState::default,
                    |entry| {
                        entry.size_px = Some(next_px);
                        entry.is_dragging = dragging_now;
                    },
                );
                for cb in &resize_handlers {
                    cb(next_px, tx);
                }
            },
        ))
        .child(indicator);

    handle
}

#[cfg(test)]
mod tests {
    use rune::{Key, col, el, row, text};

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    fn rect_of<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> [f32; 4] {
        h.presented(key)
            .unwrap_or_else(|| panic!("expected element `{key}` to be presented"))
            .0
    }

    fn find_live_el<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> Option<rune::ElementInfo> {
        h.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn harness_with_motion<S: 'static>(
        state: S,
        view: impl Fn(&S, &mut rune::Cx<S>, &UiCtx) -> El + 'static,
        viewport: (f32, f32),
        motion: bool,
    ) -> RuneTestHarness<S> {
        let mut h = RuneTestHarness::with_cx_and_config(
            state,
            view,
            viewport,
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.set_motion(motion);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h
    }

    #[test]
    fn drawer_size_parses_percent_and_px_matching_element_plus() {
        assert_eq!(DrawerSize::parse("30%"), DrawerSize::Percent(30.0));
        assert_eq!(DrawerSize::parse(" 50 % "), DrawerSize::Percent(50.0));
        assert_eq!(DrawerSize::parse("360px"), DrawerSize::Px(360.0));
        assert_eq!(DrawerSize::parse("420"), DrawerSize::Px(420.0));
        assert_eq!(DrawerSize::parse("bad"), DrawerSize::Percent(30.0));
        assert!((DrawerSize::Percent(30.0).resolve(1000.0) - 300.0).abs() < 0.01);
        assert!((DrawerSize::Px(280.0).resolve(1000.0) - 280.0).abs() < 0.01);
    }

    #[test]
    fn drawer_opens_closes_via_locale_close_button_and_stays_idle() {
        struct State {
            open: bool,
            closes: usize,
        }

        let mut h = harness_with_motion(
            State {
                open: true,
                closes: 0,
            },
            |s, _, cx| {
                let drawer = Drawer::new()
                    .key("drv")
                    .open(s.open)
                    .title("I am the title")
                    .body("Hi, there!")
                    .on_close(|st: &mut State| {
                        st.open = false;
                        st.closes += 1;
                    })
                    .build(cx);
                col().w_full().h_full().child(drawer)
            },
            (800.0, 600.0),
            false,
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        // Default Right placement, 30% of 800 = 240px wide, full 600px tall.
        let r = rect_of(&h, "drv");
        assert!((r[0] - 560.0).abs() < 1.0, "right drawer x={}", r[0]);
        assert!((r[1] - 0.0).abs() < 1.0, "right drawer y={}", r[1]);
        assert!((r[2] - 240.0).abs() < 1.0, "right drawer w={}", r[2]);
        assert!((r[3] - 600.0).abs() < 1.0, "right drawer h={}", r[3]);

        // Lazy locale close button label (`en-US` -> `zh-CN`).
        let en_label = find_live_el(&h, "drv/close").and_then(|e| e.label);
        assert_eq!(en_label.as_deref(), Some("Close this dialog"));
        h.set_locale(ElLocale::zh_cn());
        let zh_label = find_live_el(&h, "drv/close").and_then(|e| e.label);
        assert_eq!(zh_label.as_deref(), Some("关闭此对话框"));

        // Idle check while open.
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        // Clicking close button dismisses cleanly with no sticky mouse focus.
        h.click_key("drv/close");
        assert!(!h.state().open);
        assert_eq!(h.state().closes, 1);
        assert!(find_live_el(&h, "drv").is_none());
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn drawer_all_four_directions_anchor_to_exact_edges() {
        for (dir, expected) in [
            (DrawerPlacement::Right, [560.0, 0.0, 240.0, 600.0]),
            (DrawerPlacement::Left, [0.0, 0.0, 240.0, 600.0]),
            (DrawerPlacement::Top, [0.0, 0.0, 800.0, 180.0]),
            (DrawerPlacement::Bottom, [0.0, 420.0, 800.0, 180.0]),
        ] {
            let h = harness_with_motion(
                dir,
                |&d, _, cx| {
                    Drawer::new()
                        .key("dir-drv")
                        .open(true)
                        .direction(d)
                        .title("Direction")
                        .body("Edge check")
                        .build(cx)
                },
                (800.0, 600.0),
                false,
            );
            h.assert_no_duplicate_keys();
            let got = rect_of(&h, "dir-drv");
            for i in 0..4 {
                assert!(
                    (got[i] - expected[i]).abs() < 1.0,
                    "{dir:?} rect[{i}]: expected {}, got {got:?}",
                    expected[i]
                );
            }
        }
    }

    #[test]
    fn drawer_escape_dismisses_returns_focus_and_respects_flag() {
        struct State {
            open: bool,
            allow_esc: bool,
        }

        let mut h = harness_with_motion(
            State {
                open: false,
                allow_esc: true,
            },
            |s, _, cx| {
                let trigger = el()
                    .key("open-drawer")
                    .role("button")
                    .w(120.0)
                    .h(32.0)
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .on_press(|st: &mut State| st.open = true)
                    .child(text("Open"));
                let drv = Drawer::new()
                    .key("esc-drv")
                    .open(s.open)
                    .close_on_press_escape(s.allow_esc)
                    .focus_return("open-drawer")
                    .title("Escape Test")
                    .body("Body")
                    .on_close(|st: &mut State| st.open = false)
                    .build(cx);
                col().w_full().h_full().padding(20.0).child(trigger).child(drv)
            },
            (640.0, 480.0),
            false,
        );

        // Open via keyboard so trigger owns focus.
        h.press_key(Key::Tab);
        assert_eq!(h.runtime().presented_focus_key(), Some("open-drawer"));
        h.press_key(Key::Enter);
        assert!(h.state().open);

        // Escape closes and returns focus to trigger.
        h.press_key(Key::Escape);
        assert!(!h.state().open);
        h.assert_focus_returned("open-drawer");

        // With `close_on_press_escape(false)`, Escape does not close.
        h.state_mut().allow_esc = false;
        h.state_mut().open = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.press_key(Key::Escape);
        assert!(h.state().open);
    }

    #[test]
    fn drawer_scrim_click_respects_flag_and_panel_swallows_press() {
        struct State {
            open: bool,
            allow_modal_click: bool,
        }

        let mut h = harness_with_motion(
            State {
                open: true,
                allow_modal_click: false,
            },
            |s, _, cx| {
                Drawer::new()
                    .key("scrim-drv")
                    .open(s.open)
                    .close_on_click_modal(s.allow_modal_click)
                    .title("Modal Click")
                    .body("Inside body")
                    .on_close(|st: &mut State| st.open = false)
                    .build(cx)
            },
            (800.0, 600.0),
            false,
        );

        // Clicking scrim with `close_on_click_modal(false)` keeps drawer open.
        h.click_at(100.0, 300.0);
        assert!(h.state().open);

        // Enable modal click, but clicking inside the panel still swallows the press.
        h.state_mut().allow_modal_click = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.click_key("scrim-drv/body");
        assert!(h.state().open);

        // Clicking outside on scrim now closes drawer.
        h.click_at(100.0, 300.0);
        assert!(!h.state().open);
    }

    #[test]
    fn drawer_uncontrolled_nested_and_custom_header_work() {
        struct NestedState {
            outer_open: bool,
            inner_open: bool,
            custom_closed: bool,
        }

        let mut h = harness_with_motion(
            NestedState {
                outer_open: true,
                inner_open: true,
                custom_closed: false,
            },
            |s, _, cx| {
                let unctrl = Drawer::new()
                    .key("unctrl-drv")
                    .default_open(true)
                    .size(200.0)
                    .direction(DrawerPlacement::Left)
                    .with_header(false)
                    .body("No header")
                    .build(cx);

                let outer = Drawer::new()
                    .key("outer-drv")
                    .open(s.outer_open)
                    .size("50%")
                    .title("Outer")
                    .body("Outer body")
                    .on_close(|st: &mut NestedState| st.outer_open = false)
                    .build(cx);

                let inner = Drawer::new()
                    .key("inner-drv")
                    .open(s.inner_open)
                    .show_close(false)
                    .header_with(|_, close| {
                        row()
                            .w_full()
                            .justify_between()
                            .center_y()
                            .child(text("Custom Header"))
                            .child(
                                el().key("custom-close-btn")
                                    .role("button")
                                    .w(64.0)
                                    .h(24.0)
                                    .on_press(close)
                                    .child(text("Close")),
                            )
                    })
                    .body("Inner body")
                    .on_close(|st: &mut NestedState| {
                        st.inner_open = false;
                        st.custom_closed = true;
                    })
                    .build(cx);

                col().w_full().h_full().child(unctrl).child(outer).child(inner)
            },
            (800.0, 600.0),
            false,
        );
        h.assert_no_duplicate_keys();
        assert!(find_live_el(&h, "unctrl-drv/header").is_none());
        assert!(find_live_el(&h, "inner-drv/close").is_none());

        // Custom header close button closes inner drawer without closing outer.
        h.click_key("custom-close-btn");
        assert!(!h.state().inner_open);
        assert!(h.state().custom_closed);
        assert!(h.state().outer_open);
        assert!(find_live_el(&h, "outer-drv").is_some());
    }

    #[test]
    fn drawer_modal_penetrable_allows_background_clicks() {
        struct State {
            open: bool,
            bg_clicks: usize,
        }

        let mut h = harness_with_motion(
            State {
                open: true,
                bg_clicks: 0,
            },
            |s, _, cx| {
                let bg_btn = el()
                    .key("bg-btn")
                    .role("button")
                    .w(120.0)
                    .h(36.0)
                    .on_press(|st: &mut State| st.bg_clicks += 1)
                    .child(text("Background"));
                let drv = Drawer::new()
                    .key("pen-drv")
                    .open(s.open)
                    .modal(false)
                    .modal_penetrable(true)
                    .title("Penetrable")
                    .body("Still interactive behind")
                    .on_close(|st: &mut State| st.open = false)
                    .build(cx);
                col().w_full().h_full().padding(20.0).child(bg_btn).child(drv)
            },
            (800.0, 600.0),
            false,
        );

        assert!(find_live_el(&h, "pen-drv/overlay").is_none());
        h.click_key("bg-btn");
        assert_eq!(h.state().bg_clicks, 1);
        assert!(h.state().open);
    }

    #[test]
    fn drawer_resizable_drag_clamps_commits_and_rolls_back_on_escape() {
        let mut h = harness_with_motion(
            true,
            |&open, _, cx| {
                Drawer::new()
                    .key("rz-drv")
                    .open(open)
                    .direction(DrawerPlacement::Right)
                    .size("30%")
                    .resizable_bounds("20%", "80%")
                    .title("Resizable")
                    .body("Drag left edge")
                    .on_close(|st: &mut bool| *st = false)
                    .build(cx)
            },
            (1000.0, 600.0),
            false,
        );
        h.assert_no_duplicate_keys();

        // Start width = 30% of 1000 = 300px (x = 700..1000).
        assert!((rect_of(&h, "rz-drv")[2] - 300.0).abs() < 1.0);
        let handle = rect_of(&h, "rz-drv/dragger");
        let hx = handle[0] + handle[2] * 0.5;
        let hy = handle[1] + handle[3] * 0.5;

        // Drag left by 150px -> width grows to 450px.
        h.runtime_mut().pointer_down(hx, hy);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.runtime_mut().pointer_move(hx - 150.0, hy);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert!(
            (rect_of(&h, "rz-drv")[2] - 450.0).abs() < 2.0,
            "expected ~450, got {}",
            rect_of(&h, "rz-drv")[2]
        );

        // Drag past max (80% = 800px) -> clamped to 800px.
        h.runtime_mut().pointer_move(50.0, hy);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert!(
            (rect_of(&h, "rz-drv")[2] - 800.0).abs() < 2.0,
            "expected clamp 800, got {}",
            rect_of(&h, "rz-drv")[2]
        );

        // Release at 500px -> commits 500px.
        h.runtime_mut().pointer_move(hx - 200.0, hy);
        h.runtime_mut().pointer_up(hx - 200.0, hy);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert!(
            (rect_of(&h, "rz-drv")[2] - 500.0).abs() < 2.0,
            "expected commit 500, got {}",
            rect_of(&h, "rz-drv")[2]
        );

        // Start a second drag and press Escape -> restores exact 500px snapshot without closing drawer!
        let handle2 = rect_of(&h, "rz-drv/dragger");
        let h2x = handle2[0] + handle2[2] * 0.5;
        let h2y = handle2[1] + handle2[3] * 0.5;
        h.runtime_mut().pointer_down(h2x, h2y);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.runtime_mut().pointer_move(h2x - 180.0, h2y);
        h.pump_rendered_frames(1, 1.0 / 60.0);
        assert!(rect_of(&h, "rz-drv")[2] > 600.0);

        h.press_key(Key::Escape);
        assert!(*h.state(), "Escape cancelling resize drag must not close drawer");
        assert!(
            (rect_of(&h, "rz-drv")[2] - 500.0).abs() < 2.0,
            "expected rollback to 500, got {}",
            rect_of(&h, "rz-drv")[2]
        );
    }

    #[test]
    fn drawer_motion_and_reduced_motion_exit_cleanly() {
        let mut h = harness_with_motion(
            true,
            |&open, _, cx| {
                Drawer::new()
                    .key("mot-drv")
                    .open(open)
                    .title("Motion")
                    .body("Animated drawer")
                    .build(cx)
            },
            (800.0, 600.0),
            true,
        );
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());

        *h.state_mut() = false;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        let exiting = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("mot-drv"));
        assert!(
            exiting.as_ref().is_some_and(|e| e.exiting),
            "motion=true should retain exiting drawer during slide-out"
        );

        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(find_live_el(&h, "mot-drv").is_none());
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        // Reduced motion (`motion = false`) unmounts immediately.
        let mut h_off = harness_with_motion(
            true,
            |&open, _, cx| {
                Drawer::new()
                    .key("mot-off-drv")
                    .open(open)
                    .title("No Motion")
                    .body("Instant")
                    .build(cx)
            },
            (800.0, 600.0),
            false,
        );
        *h_off.state_mut() = false;
        h_off.pump_rendered_frames(1, 1.0 / 60.0);
        assert!(
            h_off
                .elements()
                .into_iter()
                .all(|e| e.key.as_deref() != Some("mot-off-drv"))
        );
        assert!(!h_off.animating());
        assert!(h_off.next_wake().is_none());
    }
}
