//! Element Plus `2.14.10` `Dialog` (`Feedback`).
//!
//! Mirrors `.ref/element-plus/packages/components/dialog/` and
//! `.ref/element-plus/packages/theme-chalk/src/dialog.scss`:
//! - Default width `50%` (px or `%`), default top margin `15vh` (px or `vh`), `16px` primary
//!   padding, `border-radius-base` (`4px`, `0px` when `fullscreen`), `dialog_bg_color`,
//!   `box_shadow`, `overlay_color_lighter` (`rgba(0, 0, 0, 0.5)`) scrim.
//! - Coordinated enter/exit transitions via [`MotionPrimitives::modal_transition`] respecting
//!   `theme.motion`, collapsing cleanly to `0 FPS` idle once settled.
//! - Header / body / footer slots (plus `header_with_close` supplying the composed close handler),
//!   lazy `CloseIconButton` aria label from `cx.locale().dialog.close`, `.keyboard_focus_only()`,
//!   `.focus_return(trigger_key)`, Escape & outside-click dismissal, optional `before_close`
//!   guard, and `modal(false)` / `modal_penetrable(true)` support.
//! - `draggable` header with **1:1 `Phase::Down` snapshot drag math** (zero drift, optional
//!   viewport clamping when `!overflow`, exact Escape rollback via `d.cancelled()` without
//!   dismissing the dialog, and fullscreen position save/restore).
//! - Overlay capture/replay around slot rendering so nested dialogs emitted inside an outer
//!   dialog's `body` / `header` / `footer` always stack strictly above the outer dialog.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{CloseIconButton, IconSource, MotionPrimitives, PartModifiers, Slot};
use ep_primitives::store::WidgetStore;
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::ElTheme;
use rune::{
    Anim, Curve, Cursor, Drag, DragHandler, Easing, El, Key, KeyHandler, Phase, ScrollSpec,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

const PADDING_PRIMARY: f32 = 16.0;
const CLOSE_BTN_SIZE: f32 = 48.0;
const CLOSE_ICON_SIZE: f32 = 16.0;
const CLOSE_CLEARANCE_RIGHT: f32 = 32.0; // padding-primary (16px) + message-close-size (16px)
/// Official `--el-dialog-font-line-height` (`--el-font-line-height-primary: 24px`).
const TITLE_LINE_HEIGHT_PX: f32 = 24.0;
/// Normal browser body line-height ratio (`~20px` at `14px` base font) matching `dialog.scss`.
const BODY_LINE_HEIGHT_RATIO: f32 = 1.4;
const DEFAULT_WIDTH_PCT: f32 = 50.0;
const DEFAULT_TOP_VH: f32 = 15.0;
const DEFAULT_VIEWPORT_W: f32 = 1024.0;
const DEFAULT_VIEWPORT_H: f32 = 768.0;
const DEFAULT_FALLBACK_TOP_PX: f32 = 96.0;
const MIN_CLAMP_SIZE: f32 = 1.0;

/// Width specification for [`Dialog`] matching Element Plus `width` (`string | number`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogWidth {
    /// Percentage of the viewport width (`0.0..=100.0`, default `50%`).
    Percent(f32),
    /// Fixed width in logical pixels (clamped to viewport width on narrow screens).
    Px(f32),
}

impl Default for DialogWidth {
    fn default() -> Self {
        Self::Percent(DEFAULT_WIDTH_PCT)
    }
}

impl From<f32> for DialogWidth {
    fn from(px: f32) -> Self {
        Self::Px(px)
    }
}

impl From<i32> for DialogWidth {
    fn from(px: i32) -> Self {
        Self::Px(px as f32)
    }
}

/// Top offset specification for [`Dialog`] matching Element Plus `top` (`margin-top`, default `15vh`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogTop {
    /// Percentage of viewport height (`vh`, default `15vh`).
    Vh(f32),
    /// Fixed distance from top edge in logical pixels.
    Px(f32),
}

impl Default for DialogTop {
    fn default() -> Self {
        Self::Vh(DEFAULT_TOP_VH)
    }
}

impl From<f32> for DialogTop {
    fn from(px: f32) -> Self {
        Self::Px(px)
    }
}

impl From<i32> for DialogTop {
    fn from(px: i32) -> Self {
        Self::Px(px as f32)
    }
}

/// Semantic sub-parts of [`Dialog`] customizable via [`PartModifiers<DialogPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DialogPart {
    Scrim,
    Root,
    Header,
    Title,
    CloseButton,
    Body,
    Footer,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct DialogDragState {
    offset: [f32; 2],
    start_offset: [f32; 2],
    dragging: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct DialogMeasuredSize {
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DialogOpenState {
    open: bool,
}

type HeaderWithCloseFn = Rc<dyn Fn(&UiCtx, TxHandler) -> El>;
type BeforeCloseFn = Rc<dyn Fn(StateAccess<'_>, &mut Tx) -> bool>;
type OpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;
type DragStyleFn = Rc<dyn Fn(El, &ElTheme) -> El>;

/// RAII guard guaranteeing `OverlayCollector::end_capture()` runs even if a slot closure unwinds.
struct CaptureGuard<'a> {
    ctx: &'a UiCtx,
    active: bool,
}

impl<'a> CaptureGuard<'a> {
    fn begin(ctx: &'a UiCtx) -> Self {
        ctx.overlays().borrow_mut().begin_capture();
        Self { ctx, active: true }
    }

    fn finish(mut self) -> ep_primitives::overlay::OverlaySlice {
        self.active = false;
        self.ctx
            .overlays()
            .borrow_mut()
            .end_capture()
            .unwrap_or_default()
    }
}

impl Drop for CaptureGuard<'_> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.ctx.overlays().borrow_mut().end_capture();
        }
    }
}

/// Element Plus `2.14.10` `Dialog` builder (`<el-dialog>`).
///
/// Emits scrim and dialog overlay layers through `cx.push_modal(...)` and returns a zero-size,
/// non-flow placeholder element so callers may embed `.build(cx)` inline inside any container
/// without affecting layout or flex gaps.
pub struct Dialog {
    key: String,
    open: Option<bool>,
    default_open: bool,
    title: Option<String>,
    width: DialogWidth,
    top: DialogTop,
    fullscreen: bool,
    modal: bool,
    modal_penetrable: bool,
    close_on_click_modal: bool,
    close_on_press_escape: bool,
    show_close: bool,
    close_icon: Option<IconSource>,
    close_label: Option<String>,
    center: bool,
    align_center: Option<bool>,
    draggable: Option<bool>,
    overflow: Option<bool>,
    transition: Option<String>,
    destroy_on_close: bool,
    focus_return: Option<String>,
    header: Option<Slot>,
    header_with_close: Option<HeaderWithCloseFn>,
    body: Option<Slot>,
    footer: Option<Slot>,
    before_close: Option<BeforeCloseFn>,
    on_close: Vec<TxHandler>,
    on_open_change: Vec<OpenChangeFn>,
    dragging_style: Option<DragStyleFn>,
    parts: PartModifiers<DialogPart>,
}

impl Dialog {
    /// Creates a new dialog builder identified by `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: None,
            default_open: false,
            title: None,
            width: DialogWidth::default(),
            top: DialogTop::default(),
            fullscreen: false,
            modal: true,
            modal_penetrable: false,
            close_on_click_modal: true,
            close_on_press_escape: true,
            show_close: true,
            close_icon: None,
            close_label: None,
            center: false,
            align_center: None,
            draggable: None,
            overflow: None,
            transition: None,
            destroy_on_close: false,
            focus_return: None,
            header: None,
            header_with_close: None,
            body: None,
            footer: None,
            before_close: None,
            on_close: Vec::new(),
            on_open_change: Vec::new(),
            dragging_style: None,
            parts: PartModifiers::new(),
        }
    }

    /// Resets any dragged position stored for dialog `(scope, key)` in `store`.
    pub fn reset_position(store: &WidgetStore, scope: &str, key: &str) {
        let drag_key = Self::drag_store_key(key);
        store.set(scope, &drag_key, DialogDragState::default());
    }

    /// Returns whether dialog `(scope, key)` is currently being dragged.
    pub fn is_dragging(store: &WidgetStore, scope: &str, key: &str) -> bool {
        let drag_key = Self::drag_store_key(key);
        store
            .get::<DialogDragState>(scope, &drag_key)
            .is_some_and(|st| st.dragging)
    }

    fn drag_store_key(key: &str) -> String {
        format!("{key}/__drag")
    }

    fn size_store_key(key: &str) -> String {
        format!("{key}/__size")
    }

    fn open_store_key(key: &str) -> String {
        format!("{key}/__open")
    }

    /// Sets controlled visibility (`v-model`). When omitted, falls back to uncontrolled
    /// `WidgetStore` state initialized from [`Self::default_open`] (`false`).
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Sets initial visibility for uncontrolled usage (when [`Self::open`] is omitted).
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Sets the dialog header title text.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the dialog width (defaults to `50%`). Accepts [`DialogWidth`], `f32` (px), or `i32` (px).
    pub fn width(mut self, width: impl Into<DialogWidth>) -> Self {
        self.width = width.into();
        self
    }

    /// Sets the dialog width in logical pixels.
    pub fn width_px(mut self, px: f32) -> Self {
        self.width = DialogWidth::Px(px);
        self
    }

    /// Sets the dialog width as a percentage of viewport width (`0.0..=100.0`).
    pub fn width_pct(mut self, pct: f32) -> Self {
        self.width = DialogWidth::Percent(pct);
        self
    }

    /// Sets the top margin offset (`margin-top`, default `15vh`). Ignored when `align_center` or
    /// `fullscreen` is enabled.
    pub fn top(mut self, top: impl Into<DialogTop>) -> Self {
        self.top = top.into();
        self
    }

    /// Sets the top margin in logical pixels.
    pub fn top_px(mut self, px: f32) -> Self {
        self.top = DialogTop::Px(px);
        self
    }

    /// Sets the top margin as a viewport-height percentage (`vh`).
    pub fn top_vh(mut self, vh: f32) -> Self {
        self.top = DialogTop::Vh(vh);
        self
    }

    /// Toggles fullscreen mode (`100% × 100%`, `border-radius: 0`, disables dragging).
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Controls whether a modal backdrop scrim is displayed and background is inert (`true` by default).
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// When `modal == false` and `!fullscreen`, keeps background pointer events penetrable.
    pub fn modal_penetrable(mut self, penetrable: bool) -> Self {
        self.modal_penetrable = penetrable;
        self
    }

    /// Controls whether clicking the backdrop scrim requests dismissal (`true` by default).
    pub fn close_on_click_modal(mut self, close: bool) -> Self {
        self.close_on_click_modal = close;
        self
    }

    /// Controls whether pressing `Escape` requests dismissal (`true` by default).
    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    /// Controls whether the top-right close button is rendered (`true` by default).
    pub fn show_close(mut self, show: bool) -> Self {
        self.show_close = show;
        self
    }

    /// Overrides the close icon glyph (defaults to official Element Plus `Close`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = Some(icon.into());
        self
    }

    /// Overrides the close button's accessible label (defaults lazily to `cx.locale().dialog.close`).
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Centers the header and footer text/actions while keeping body alignment untouched.
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Aligns the dialog vertically and horizontally in the center of the viewport.
    pub fn align_center(mut self, align_center: bool) -> Self {
        self.align_center = Some(align_center);
        self
    }

    /// Enables dragging the dialog by its header (disabled when `fullscreen` is enabled).
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = Some(draggable);
        self
    }

    /// Allows a draggable dialog to be dragged outside the viewport bounds (`false` by default).
    pub fn overflow(mut self, overflow: bool) -> Self {
        self.overflow = Some(overflow);
        self
    }

    /// Resets transient drag state when closed (`destroy-on-close`).
    pub fn destroy_on_close(mut self, destroy: bool) -> Self {
        self.destroy_on_close = destroy;
        self
    }

    /// Returns keyboard focus to `trigger_key` when the dialog closes.
    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return = Some(trigger_key.into());
        self
    }

    /// Replaces the header content with a custom [`Slot`].
    pub fn header(mut self, header: impl Into<Slot>) -> Self {
        self.header = Some(header.into());
        self.header_with_close = None;
        self
    }

    /// Replaces the header content with a closure receiving `(&UiCtx, close_handler)` matching
    /// Element Plus `#header="{ close }"`.
    pub fn header_with_close(mut self, f: impl Fn(&UiCtx, TxHandler) -> El + 'static) -> Self {
        self.header_with_close = Some(Rc::new(f));
        self.header = None;
        self
    }

    /// Sets the dialog body content (`text` or custom `Slot::render(|cx| ...)`).
    pub fn body(mut self, body: impl Into<Slot>) -> Self {
        self.body = Some(body.into());
        self
    }

    /// Sets the dialog footer content (`text` or custom `Slot::render(|cx| ...)`).
    pub fn footer(mut self, footer: impl Into<Slot>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Registers a `before-close` guard returning `true` to allow closing or `false` to block/defer it.
    pub fn before_close<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &mut Tx) -> bool + 'static,
    ) -> Self {
        self.before_close = Some(Rc::new(move |s, tx| {
            let st: &mut S = s.downcast::<S>();
            f(st, tx)
        }));
        self
    }

    /// Registers a state-erased `before-close` guard returning `true` to allow closing.
    pub fn before_close_any(mut self, f: impl Fn(&mut Tx) -> bool + 'static) -> Self {
        self.before_close = Some(Rc::new(move |_, tx| f(tx)));
        self
    }

    /// Registers a typed close callback (`close` / scrim / Escape / close button).
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed close callback with [`Tx`] access.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased close callback.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the dialog closes.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close.push(handler);
        self
    }

    /// Registers a typed visibility change callback (`update:modelValue`).
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change.push(Rc::new(move |s, open, _| {
            let st: &mut S = s.downcast::<S>();
            f(st, open);
        }));
        self
    }

    /// Registers a state-erased visibility change callback (`update:modelValue`).
    pub fn on_open_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.on_open_change.push(Rc::new(move |_, open, tx| f(open, tx)));
        self
    }

    /// Sets a named modal transition (`"dialog-fade"`, `"dialog-bounce"`, or `"none"`),
    /// overriding [`DialogConfig::transition`](ep_tokens::theme::DialogConfig::transition).
    pub fn transition(mut self, name: impl Into<String>) -> Self {
        self.transition = Some(name.into());
        self
    }

    /// Applies a custom modifier to the dialog panel while it is actively being dragged
    /// (matching Element Plus `.is-dragging` custom dragging style).
    pub fn dragging_style(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.dragging_style = Some(Rc::new(f));
        self
    }

    /// Attaches a [`PartModifiers<DialogPart>`] collection for customizing sub-parts.
    pub fn parts(mut self, parts: PartModifiers<DialogPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`DialogPart`].
    pub fn map_part(
        mut self,
        part: DialogPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Appends a modifier targeting the assembled dialog panel root element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    fn resolve_viewport(theme: &ElTheme) -> (f32, f32) {
        let vw = if theme.viewport_width.is_finite() && theme.viewport_width > 0.0 {
            theme.viewport_width
        } else {
            DEFAULT_VIEWPORT_W
        };
        let vh = if theme.viewport_height.is_finite() && theme.viewport_height > 0.0 {
            theme.viewport_height
        } else {
            DEFAULT_VIEWPORT_H
        };
        (vw, vh)
    }

    fn resolve_width_px(width: DialogWidth, vw: f32) -> f32 {
        match width {
            DialogWidth::Percent(pct) if pct.is_finite() => {
                (vw * (pct.clamp(0.0, 100.0) * 0.01)).max(MIN_CLAMP_SIZE)
            }
            DialogWidth::Px(px) if px.is_finite() => px.max(MIN_CLAMP_SIZE).min(vw.max(MIN_CLAMP_SIZE)),
            _ => (vw * (DEFAULT_WIDTH_PCT * 0.01)).max(MIN_CLAMP_SIZE),
        }
    }

    fn resolve_top_px(top: DialogTop, vh: f32) -> f32 {
        match top {
            DialogTop::Vh(pct) if pct.is_finite() => (vh * (pct.max(0.0) * 0.01)).max(0.0),
            DialogTop::Px(px) if px.is_finite() => px.max(0.0),
            _ => {
                if vh > 0.0 {
                    vh * (DEFAULT_TOP_VH * 0.01)
                } else {
                    DEFAULT_FALLBACK_TOP_PX
                }
            }
        }
    }

    fn resolve_dialog_transition(
    name: Option<&str>,
    theme: &ElTheme,
) -> ep_primitives::primitives::ModalTransition {
    use ep_primitives::primitives::ModalTransition;
    use rune::Transition;

    if !theme.motion {
        return MotionPrimitives::modal_transition(theme);
    }
    let base = MotionPrimitives::modal_transition(theme);
    match name.map(str::trim) {
        Some("none") | Some("") => ModalTransition {
            scrim: Transition::none(),
            dialog: Transition::none(),
            enter_motion: Anim::INSTANT,
            exit_motion: Anim::INSTANT,
        },
        Some("dialog-fade") => ModalTransition {
            dialog: Transition::opacity(),
            ..base
        },
        Some("dialog-scale") => ModalTransition {
            dialog: Transition::scale(0.5).combined(Transition::opacity()),
            ..base
        },
        Some("dialog-slide") => ModalTransition {
            dialog: Transition::offset(0.0, -100.0).combined(Transition::opacity()),
            ..base
        },
        Some("dialog-bounce") => ModalTransition {
            dialog: Transition::scale(0.88).combined(Transition::opacity()),
            ..base
        },
        Some("dialog-custom-object") => ModalTransition {
            dialog: Transition::scale(0.5).combined(Transition::opacity()),
            enter_motion: Curve::tween(0.5, Easing::EASE_IN_OUT).into(),
            exit_motion: Curve::tween(0.5, Easing::EASE_IN_OUT).into(),
            ..base
        },
        _ => base,
    }
}

fn clamp_drag_offset(
        raw: [f32; 2],
        base_x: f32,
        base_y: f32,
        dialog_w: f32,
        dialog_h: f32,
        vw: f32,
        vh: f32,
        overflow: bool,
    ) -> [f32; 2] {
        let rx = if raw[0].is_finite() { raw[0] } else { 0.0 };
        let ry = if raw[1].is_finite() { raw[1] } else { 0.0 };
        if overflow {
            return [rx, ry];
        }
        let min_x = -base_x;
        let max_x = (vw - dialog_w - base_x).max(min_x);
        let min_y = -base_y;
        let max_y = (vh - dialog_h - base_y).max(min_y);
        [rx.clamp(min_x, max_x), ry.clamp(min_y, max_y)]
    }

    /// Builds the dialog, emitting its modal scrim and panel layers into `cx.push_modal(...)`
    /// when open, and returns a zero-size non-flow placeholder element.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let key = self.key;
        let drag_key = Self::drag_store_key(&key);
        let size_key = Self::size_store_key(&key);
        let open_key = Self::open_store_key(&key);

        let is_open = match self.open {
            Some(controlled) => controlled,
            None => store
                .get_or_insert_with(scope, &open_key, || DialogOpenState {
                    open: self.default_open,
                })
                .open,
        };

        let host = el()
            .key(format!("{key}/host"))
            .role("none")
            .absolute(0.0, 0.0)
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden();

        if !is_open {
            if self.destroy_on_close {
                store.set_silent(scope, &drag_key, DialogDragState::default());
            }
            return host;
        }

        let is_controlled = self.open.is_some();
        let destroy_on_close = self.destroy_on_close;
        let store_done = store.clone();
        let scope_done = scope.to_owned();
        let drag_key_done = drag_key.clone();
        let open_key_done = open_key.clone();
        let on_close_cbs = self.on_close;
        let on_open_change_cbs = self.on_open_change;

        let commit_close = TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
            if destroy_on_close {
                store_done.set_silent(&scope_done, &drag_key_done, DialogDragState::default());
            }
            if !is_controlled {
                store_done.set(&scope_done, &open_key_done, DialogOpenState { open: false });
            }
            for cb in &on_close_cbs {
                cb.call(s.reborrow(), tx);
            }
            for cb in &on_open_change_cbs {
                cb(s.reborrow(), false, tx);
            }
        });

        let request_close = if let Some(before_close) = self.before_close {
            let done = commit_close.clone();
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                if before_close(s.reborrow(), tx) {
                    done.call(s, tx);
                }
            })
        } else {
            commit_close
        };

        let dlg_cfg = &theme.component_config.dialog;
        let effective_align_center = self
            .align_center
            .or(dlg_cfg.align_center)
            .unwrap_or(false);
        let cfg_draggable = self.draggable.or(dlg_cfg.draggable).unwrap_or(false);
        let effective_overflow = self.overflow.or(dlg_cfg.overflow).unwrap_or(false);

        let (vw, vh) = Self::resolve_viewport(theme);
        let dialog_w = if self.fullscreen {
            vw
        } else {
            Self::resolve_width_px(self.width, vw)
        };
        let top_px = if self.fullscreen || effective_align_center {
            0.0
        } else {
            Self::resolve_top_px(self.top, vh)
        };

        let drag_state = store.get_or_insert_with(scope, &drag_key, DialogDragState::default);
        let measured = store.get_or_insert_with(scope, &size_key, DialogMeasuredSize::default);
        let effective_draggable = cfg_draggable && !self.fullscreen;
        let active_offset = if self.fullscreen {
            [0.0, 0.0]
        } else {
            drag_state.offset
        };

        // Capture overlays emitted while building header/body/footer slots so nested dialogs
        // render strictly ABOVE this outer dialog in `OverlayLayer::modals`.
        let guard = CaptureGuard::begin(cx);

        let title_text = self.title.clone();
        let title_font = TextStyle::new(theme.font_size_large, 400.0).lh(TITLE_LINE_HEIGHT_PX);
        let body_font = TextStyle::new(theme.font_size_base, 400.0)
            .lh((theme.font_size_base * BODY_LINE_HEIGHT_RATIO).round());

        let header_content = if let Some(hdr_fn) = self.header_with_close {
            hdr_fn(cx, request_close.clone())
        } else if let Some(hdr_slot) = self.header {
            hdr_slot.render_styled(cx, title_font, theme.text_color_primary)
        } else {
            let t = title_text.clone().unwrap_or_default();
            let mut title_el = text(t)
                .key(format!("{key}/title"))
                .role("heading")
                .min_w(0.0)
                .font(title_font)
                .color(theme.text_color_primary)
                .wrap()
                .selectable(!effective_draggable);
            title_el = self.parts.apply_part(DialogPart::Title, title_el, theme);
            title_el
        };

        let mut header_el = row()
            .key(format!("{key}/header"))
            .w_full()
            .min_w(0.0)
            .pb(PADDING_PRIMARY)
            .center_y();
        if self.show_close {
            header_el = header_el.pr(CLOSE_CLEARANCE_RIGHT);
        }
        header_el = if self.center {
            header_el.justify_center()
        } else {
            header_el.justify_start()
        };
        if effective_draggable {
            let store_drag = store.clone();
            let scope_drag = scope.to_owned();
            let drag_key_d = drag_key.clone();
            let size_key_d = size_key.clone();
            let overflow = effective_overflow;
            let align_center = effective_align_center;
            let current_off = drag_state.offset;
            let fallback_w = dialog_w;
            let fallback_h = if measured.height > 0.0 {
                measured.height
            } else {
                160.0
            };

            header_el = header_el
                .cursor(Cursor::Move)
                .on_drag_handler(DragHandler::from_erased(
                    move |_s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| match d.phase {
                        Phase::Down => {
                            let start = store_drag
                                .get::<DialogDragState>(&scope_drag, &drag_key_d)
                                .map_or(current_off, |st| st.offset);
                            d.set_data_rect([start[0], start[1], 0.0, 0.0]);
                            store_drag.set(
                                &scope_drag,
                                &drag_key_d,
                                DialogDragState {
                                    offset: start,
                                    start_offset: start,
                                    dragging: true,
                                },
                            );
                            tx.instant();
                        }
                        Phase::Move => {
                            let [sx, sy, _, _] = d.data_rect();
                            let sz = store_drag
                                .get::<DialogMeasuredSize>(&scope_drag, &size_key_d)
                                .unwrap_or(DialogMeasuredSize {
                                    width: fallback_w,
                                    height: fallback_h,
                                });
                            let dw = if sz.width > 0.0 { sz.width } else { fallback_w };
                            let dh = if sz.height > 0.0 { sz.height } else { fallback_h };
                            let base_x = (vw - dw) * 0.5;
                            let base_y = if align_center {
                                (vh - dh) * 0.5
                            } else {
                                top_px
                            };
                            let next = Self::clamp_drag_offset(
                                [sx + d.dx, sy + d.dy],
                                base_x,
                                base_y,
                                dw,
                                dh,
                                vw,
                                vh,
                                overflow,
                            );
                            store_drag.set(
                                &scope_drag,
                                &drag_key_d,
                                DialogDragState {
                                    offset: next,
                                    start_offset: [sx, sy],
                                    dragging: true,
                                },
                            );
                            tx.instant();
                        }
                        Phase::Up => {
                            let [sx, sy, _, _] = d.data_rect();
                            let final_off = if d.cancelled() {
                                [sx, sy]
                            } else {
                                let sz = store_drag
                                    .get::<DialogMeasuredSize>(&scope_drag, &size_key_d)
                                    .unwrap_or(DialogMeasuredSize {
                                        width: fallback_w,
                                        height: fallback_h,
                                    });
                                let dw = if sz.width > 0.0 { sz.width } else { fallback_w };
                                let dh = if sz.height > 0.0 { sz.height } else { fallback_h };
                                let base_x = (vw - dw) * 0.5;
                                let base_y = if align_center {
                                    (vh - dh) * 0.5
                                } else {
                                    top_px
                                };
                                Self::clamp_drag_offset(
                                    [sx + d.dx, sy + d.dy],
                                    base_x,
                                    base_y,
                                    dw,
                                    dh,
                                    vw,
                                    vh,
                                    overflow,
                                )
                            };
                            store_drag.set(
                                &scope_drag,
                                &drag_key_d,
                                DialogDragState {
                                    offset: final_off,
                                    start_offset: final_off,
                                    dragging: false,
                                },
                            );
                            tx.instant();
                        }
                    },
                ));
        }
        header_el = header_el.child(header_content);
        header_el = self.parts.apply_part(DialogPart::Header, header_el, theme);

        let body_content = self.body.map(|slot| {
            slot.render_styled(cx, body_font, theme.text_color_regular)
        });
        let mut body_el = col()
            .key(format!("{key}/body"))
            .w_full()
            .min_w(0.0)
            .items_start()
            .color(theme.text_color_regular);
        if self.fullscreen {
            body_el = body_el
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec { stick_bottom: false });
        }
        if let Some(bc) = body_content {
            body_el = body_el.child(bc);
        }
        body_el = self.parts.apply_part(DialogPart::Body, body_el, theme);

        let footer_el = self.footer.map(|slot| {
            let fc = slot.render_styled(cx, theme.font_base(), theme.text_color_regular);
            let mut f = row()
                .key(format!("{key}/footer"))
                .w_full()
                .min_w(0.0)
                .pt(PADDING_PRIMARY)
                .gap(8.0)
                .center_y()
                .flex_wrap();
            f = if self.center {
                f.justify_center()
            } else {
                f.justify_end()
            };
            f = f.child(fc);
            self.parts.apply_part(DialogPart::Footer, f, theme)
        });

        let captured = guard.finish();

        // Build close button pinned at top-right (48×48) matching `.el-dialog__headerbtn`.
        let close_btn = self.show_close.then(|| {
            let close_aria = self
                .close_label
                .unwrap_or_else(|| cx.locale().dialog.close.clone());
            let mut btn_builder = CloseIconButton::new()
                .key(format!("{key}/close"))
                .label(close_aria)
                .size(CLOSE_BTN_SIZE)
                .icon_size(CLOSE_ICON_SIZE)
                .radius(0.0)
                .icon_color(theme.info.base)
                .hover_icon_color(theme.primary.base)
                .no_hover_fill()
                .on_press(request_close.clone());
            if let Some(ic) = self.close_icon {
                btn_builder = btn_builder.icon(ic);
            }
            let btn = btn_builder
                .build(cx)
                .pin(None, Some(0.0), Some(0.0), None);
            self.parts.apply_part(DialogPart::CloseButton, btn, theme)
        });

        let radius = if self.fullscreen {
            0.0
        } else {
            theme.border_radius_base
        };

        let store_sz = store.clone();
        let scope_sz = scope.to_owned();
        let size_key_sz = size_key.clone();

        let mut panel = col()
            .key(format!("{key}/panel"))
            .role("dialog")
            .padding(PADDING_PRIMARY)
            .radius(radius)
            .fill(theme.components.dialog_bg_color)
            .items_start()
            .on_layout_any(move |rect, tx| {
                if rect[2] > 0.0 && rect[3] > 0.0 {
                    let prev = store_sz.get::<DialogMeasuredSize>(&scope_sz, &size_key_sz);
                    let changed = prev.is_none_or(|p| {
                        (p.width - rect[2]).abs() > 0.5 || (p.height - rect[3]).abs() > 0.5
                    });
                    if changed {
                        store_sz.set_silent(
                            &scope_sz,
                            &size_key_sz,
                            DialogMeasuredSize {
                                width: rect[2],
                                height: rect[3],
                            },
                        );
                    }
                }
                tx.live_only();
            })
            .child(header_el)
            .child(body_el);

        if let Some(lbl) = title_text.filter(|s| !s.is_empty()) {
            panel = panel.label(lbl);
        }
        if let Some(f_el) = footer_el {
            panel = panel.child(f_el);
        }
        if let Some(cb_el) = close_btn {
            panel = panel.child(cb_el);
        }
        panel = theme.apply_shadow(panel, &theme.box_shadow);

        if self.fullscreen {
            panel = panel.w_full().h_full();
        } else {
            panel = panel.w(dialog_w).max_w_frac(1.0);
            if active_offset[0] != 0.0 || active_offset[1] != 0.0 {
                panel = panel.offset(active_offset[0], active_offset[1]);
            }
        }

        if let Some(ret) = self.focus_return {
            panel = panel.focus_return(ret);
        }

        // Prevent pointer clicks on the dialog body from leaking through to backdrop/outside.
        panel = panel
            .hit()
            .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));

        if self.modal {
            panel = match (self.close_on_press_escape, self.close_on_click_modal) {
                (true, click_outside) => panel.modal_handler(click_outside, request_close.clone()),
                (false, false) => panel.modal_trap(),
                (false, true) => panel
                    .modal_handler(true, request_close.clone())
                    .chain_on_key_preview_handler(KeyHandler::any(|ev, tx| {
                        if ev.key == Key::Escape {
                            tx.live_only();
                            true
                        } else {
                            false
                        }
                    })),
            };
        } else if self.close_on_press_escape {
            panel = panel.chain_on_escape_handler(request_close.clone());
        }

        if drag_state.dragging {
            if let Some(style_fn) = self.dragging_style {
                panel = style_fn(panel, theme);
            }
        }

        panel = self.parts.apply_part(DialogPart::Root, panel, theme);
        panel = self.parts.apply_root(panel, theme);

        let effective_transition = self
            .transition
            .as_deref()
            .or(dlg_cfg.transition.as_deref());
        let tr = Self::resolve_dialog_transition(effective_transition, theme);
        let is_instant_tr = tr.enter_motion == Anim::INSTANT && tr.dialog == rune::Transition::none();
        let mut animated_panel = tr.apply_dialog(panel);
        if is_instant_tr {
            animated_panel = animated_panel.frame_motion(Anim::INSTANT).instant_changes();
        }

        if self.modal {
            let mut scrim = el()
                .key(format!("{key}/scrim"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .fill(theme.overlay_color_lighter)
                .a11y_hidden();
            if is_instant_tr {
                scrim = scrim.frame_motion(Anim::INSTANT).instant_changes();
            }
            scrim = self.parts.apply_part(DialogPart::Scrim, scrim, theme);
            cx.push_modal(tr.apply_scrim(scrim));
        }

        let mut layer = col()
            .key(format!("{key}/layer"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
        if is_instant_tr {
            layer = layer
                .frame_motion(Anim::INSTANT)
                .transition(rune::Transition::none())
                .transition_motion(Anim::INSTANT, Anim::INSTANT)
                .instant_changes();
        } else if !self.modal && self.modal_penetrable && !self.fullscreen {
            // Non-modal penetrable wrapper keeps background controls interactive; only `panel`
            // receives pointer hits via `.hit()`.
            layer = layer.frame_motion(Anim::INSTANT);
        }
        layer = if self.fullscreen {
            layer
        } else if effective_align_center {
            layer.center()
        } else {
            layer.items_center().pt(top_px)
        };
        layer = layer.child(animated_panel);
        cx.push_modal(layer);

        // Replay nested modals/popups/notifications/messages emitted inside slots AFTER the outer
        // dialog so inner dialogs stack strictly on top.
        cx.overlays().borrow_mut().extend_layer(captured);

        host
    }
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use rune::{Key, col, row, text};

    use super::*;

    fn test_config(motion: bool) -> ThemeConfig {
        let mut cfg = ThemeConfig::default();
        cfg.seed.motion = motion;
        cfg
    }

    #[derive(Default)]
    struct TestState {
        open: bool,
        inner_open: bool,
        close_calls: usize,
        last_open_change: Option<bool>,
    }

    fn find_el<'a>(els: &'a [rune::ElementInfo], key: &str) -> Option<&'a rune::ElementInfo> {
        els.iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    #[test]
    fn basic_open_close_and_lazy_locale_close_label() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                let trigger = el()
                    .key("open-btn")
                    .role("button")
                    .size(100.0, 32.0)
                    .focusable(true)
                    .keyboard_focus_only()
                    .on_press(|st: &mut TestState| st.open = true)
                    .child(text("Open"));
                let dlg = Dialog::new("basic")
                    .open(s.open)
                    .title("Tips")
                    .width(500)
                    .focus_return("open-btn")
                    .body("This is a message")
                    .footer(
                        row()
                            .key("dlg-footer-row")
                            .child(text("Cancel").key("cancel-lbl")),
                    )
                    .on_close(|st: &mut TestState| {
                        st.open = false;
                        st.close_calls += 1;
                    })
                    .on_open_change(|st: &mut TestState, next| st.last_open_change = Some(next))
                    .build(cx);
                col().w_full().h_full().child(trigger).child(dlg)
            },
            (1024.0, 768.0),
            test_config(false),
            ElLocale::en_us(),
        );
        h.assert_no_duplicate_keys();

        let els = h.elements();
        assert!(find_el(&els, "basic/panel").is_some());
        assert_eq!(
            find_el(&els, "basic/close").and_then(|e| e.label.as_deref()),
            Some("Close this dialog")
        );
        let panel_rect = find_el(&els, "basic/panel").unwrap().rect;
        assert!((panel_rect[2] - 500.0).abs() < 1.0, "got width {}", panel_rect[2]);

        // Switching locale lazily updates the close button aria label.
        h.set_locale(ElLocale::zh_cn());
        assert_eq!(
            find_el(&h.elements(), "basic/close").and_then(|e| e.label.as_deref()),
            Some("关闭此对话框")
        );

        // Clicking close fires on_close & on_open_change(false).
        h.click_key("basic/close");
        assert!(!h.state().open);
        assert_eq!(h.state().close_calls, 1);
        assert_eq!(h.state().last_open_change, Some(false));
        assert!(find_el(&h.elements(), "basic/panel").is_none());
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn escape_and_scrim_dismiss_policies_and_focus_return() {
        let mut h = RuneTestHarness::new(
            TestState {
                open: false,
                ..TestState::default()
            },
            |s, cx| {
                let trigger = el()
                    .key("esc-trigger")
                    .role("button")
                    .size(120.0, 32.0)
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .on_press(|st: &mut TestState| st.open = true);
                let dlg = Dialog::new("esc-dlg")
                    .open(s.open)
                    .title("Confirm")
                    .focus_return("esc-trigger")
                    .body("Press Escape to close")
                    .on_close(|st: &mut TestState| {
                        st.open = false;
                        st.close_calls += 1;
                    })
                    .build(cx);
                col().w_full().h_full().padding(24.0).child(trigger).child(dlg)
            },
            (800.0, 600.0),
        );

        // Focus trigger via keyboard Tab, press Enter to open, then Escape returns focus.
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.state().open);

        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!h.state().open);
        assert_eq!(h.state().close_calls, 1);
        h.assert_focus_returned("esc-trigger");

        // Reopen and click outside scrim to dismiss.
        h.click_key("esc-trigger");
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(h.state().open);
        h.click_at(10.0, 10.0);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!h.state().open);
        assert_eq!(h.state().close_calls, 2);
    }

    #[test]
    fn disabled_escape_and_disabled_scrim_block_dismissal() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                Dialog::new("locked")
                    .open(s.open)
                    .title("Locked")
                    .close_on_press_escape(false)
                    .close_on_click_modal(false)
                    .body("Only close button closes this")
                    .on_close(|st: &mut TestState| st.open = false)
                    .build(cx)
            },
            (800.0, 600.0),
            test_config(false),
            ElLocale::en_us(),
        );
        h.press_key(Key::Escape);
        assert!(h.state().open);
        h.click_at(10.0, 10.0);
        assert!(h.state().open);
        h.click_key("locked/close");
        assert!(!h.state().open);
    }

    #[test]
    fn draggable_tracks_1_to_1_clamps_and_rolls_back_on_escape() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                Dialog::new("drag-dlg")
                    .open(s.open)
                    .title("Draggable")
                    .width(400)
                    .align_center(true)
                    .draggable(true)
                    .body("Drag the header")
                    .on_close(|st: &mut TestState| st.open = false)
                    .build(cx)
            },
            (800.0, 600.0),
            test_config(false),
            ElLocale::en_us(),
        );

        let initial = h.presented("drag-dlg/panel").unwrap().0;

        // Drag header by (+120, +60) -> panel shifts 1:1.
        h.drag_key("drag-dlg/header", (120.0, 60.0), 4);
        let moved = h.presented("drag-dlg/panel").unwrap().0;
        assert!(
            (moved[0] - (initial[0] + 120.0)).abs() < 1.5,
            "expected x={}, got {}",
            initial[0] + 120.0,
            moved[0]
        );
        assert!(
            (moved[1] - (initial[1] + 60.0)).abs() < 1.5,
            "expected y={}, got {}",
            initial[1] + 60.0,
            moved[1]
        );

        // Drag and cancel with Escape -> exact rollback AND dialog stays open!
        h.drag_and_cancel_with_escape("drag-dlg/header", (-80.0, -40.0), 4);
        let rolled_back = h.presented("drag-dlg/panel").unwrap().0;
        assert!(h.state().open, "Escape cancelling drag must not dismiss dialog");
        assert!(
            (rolled_back[0] - moved[0]).abs() < 1.0 && (rolled_back[1] - moved[1]).abs() < 1.0,
            "expected rollback to {moved:?}, got {rolled_back:?}"
        );

        // Non-overflow clamp prevents dragging beyond viewport right edge.
        h.drag_key("drag-dlg/header", (600.0, 0.0), 4);
        let clamped = h.presented("drag-dlg/panel").unwrap().0;
        assert!(
            clamped[0] + clamped[2] <= 801.0,
            "dialog exceeded viewport width: {clamped:?}"
        );
    }

    #[test]
    fn nested_dialog_stacks_above_outer_and_fullscreen_fills_viewport() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                inner_open: true,
                ..TestState::default()
            },
            |s, cx| {
                let inner_open = s.inner_open;
                Dialog::new("outer")
                    .open(s.open)
                    .title("Outer")
                    .width(600)
                    .body(Slot::render(move |inner_cx| {
                        col()
                            .child(text("Outer body"))
                            .child(
                                Dialog::new("inner")
                                    .open(inner_open)
                                    .title("Inner")
                                    .width(360)
                                    .body("Inner body")
                                    .on_close(|st: &mut TestState| st.inner_open = false)
                                    .build(inner_cx),
                            )
                    }))
                    .on_close(|st: &mut TestState| st.open = false)
                    .build(cx)
            },
            (1024.0, 768.0),
            test_config(false),
            ElLocale::en_us(),
        );
        h.assert_no_duplicate_keys();

        let els = h.elements();
        let outer_idx = els
            .iter()
            .position(|e| e.key.as_deref() == Some("outer/panel"))
            .expect("outer panel mounted");
        let inner_idx = els
            .iter()
            .position(|e| e.key.as_deref() == Some("inner/panel"))
            .expect("inner panel mounted");
        assert!(
            inner_idx > outer_idx,
            "inner dialog must render above outer dialog (outer={outer_idx}, inner={inner_idx})"
        );

        // Escape closes inner dialog first while keeping outer open.
        h.press_key(Key::Escape);
        assert!(!h.state().inner_open);
        assert!(h.state().open);

        // Fullscreen fills viewport completely and settles to 0-FPS idle.
        let mut hf = RuneTestHarness::with_config(
            (),
            |_, cx| {
                Dialog::new("fs")
                    .open(true)
                    .fullscreen(true)
                    .title("Fullscreen")
                    .body("Fills screen")
                    .build(cx)
            },
            (800.0, 600.0),
            test_config(true),
            ElLocale::en_us(),
        );
        hf.pump_until_idle(1.0 / 60.0, 40);
        let fs_rect = hf.presented("fs/panel").unwrap().0;
        assert!((fs_rect[2] - 800.0).abs() < 1.0 && (fs_rect[3] - 600.0).abs() < 1.0);
        assert!(!hf.animating());
        assert!(hf.next_wake().is_none());
    }

    #[test]
    fn header_with_close_invokes_before_close_guard() {
        let mut h = RuneTestHarness::with_config(
            (true, 0usize),
            |s, cx| {
                Dialog::new("hdr")
                    .open(s.0)
                    .show_close(false)
                    .before_close(|st: &mut (bool, usize), _| {
                        st.1 += 1;
                        st.1 >= 2
                    })
                    .header_with_close(|_cx, close| {
                        el().key("custom-close-btn")
                            .role("button")
                            .size(64.0, 28.0)
                            .on_press(close)
                            .child(text("Close"))
                    })
                    .body("Guarded close")
                    .on_close(|st: &mut (bool, usize)| st.0 = false)
                    .build(cx)
            },
            (640.0, 480.0),
            test_config(false),
            ElLocale::en_us(),
        );
        // First click blocked by before_close; second click closes.
        h.click_key("custom-close-btn");
        assert!(h.state().0);
        assert_eq!(h.state().1, 1);
        h.click_key("custom-close-btn");
        assert!(!h.state().0);
        assert_eq!(h.state().1, 2);
    }

    #[test]
    fn disabled_escape_with_enabled_scrim_closes_only_on_outside_click() {
        let mut h = RuneTestHarness::with_config(
            TestState {
                open: true,
                ..TestState::default()
            },
            |s, cx| {
                Dialog::new("scrim-only")
                    .open(s.open)
                    .title("Scrim Only")
                    .close_on_press_escape(false)
                    .close_on_click_modal(true)
                    .body("Escape blocked, scrim closes")
                    .on_close(|st: &mut TestState| st.open = false)
                    .build(cx)
            },
            (800.0, 600.0),
            test_config(false),
            ElLocale::en_us(),
        );
        h.press_key(Key::Escape);
        assert!(h.state().open, "Escape must be blocked");
        h.click_at(10.0, 10.0);
        assert!(!h.state().open, "Scrim click must close");
    }

    #[test]
    fn dialog_inherits_config_provider_defaults_unless_explicit() {
        use ep_tokens::theme::{ConfigProvider as ThemeCfg, DialogConfig};

        let themed = ThemeCfg::new()
            .dialog_config(
                DialogConfig::new()
                    .draggable(true)
                    .overflow(true)
                    .align_center(true),
            )
            .resolve();

        let mut h = RuneTestHarness::new(
            themed.clone(),
            |st, cx| {
                let scx = cx.with_theme(st.clone());
                Dialog::new("cfg-dlg")
                    .open(true)
                    .width(360)
                    .title("Configured")
                    .body("Inherited draggable + align_center + overflow")
                    .build(&scx)
            },
            (800.0, 600.0),
        );

        let before = h.presented("cfg-dlg/panel").unwrap().0;
        let expected_y = (600.0 - before[3]) * 0.5;
        assert!(
            (before[1] - expected_y).abs() < 2.0,
            "expected vertically centered y≈{expected_y}, got {}",
            before[1]
        );
        // Drag past right viewport edge: overflow=true inherited from ConfigProvider allows it.
        h.drag_key("cfg-dlg/header", (500.0, 0.0), 4);
        let after = h.presented("cfg-dlg/panel").unwrap().0;
        assert!(
            after[0] + after[2] > 805.0,
            "inherited overflow=true should permit dragging past right viewport edge, got {after:?}"
        );

        // Explicit align_center(false) and draggable(false) override ConfigProvider.
        let h2 = RuneTestHarness::new(
            themed,
            |st, cx| {
                let scx = cx.with_theme(st.clone());
                Dialog::new("exp-dlg")
                    .open(true)
                    .width(360)
                    .top_px(40.0)
                    .align_center(false)
                    .draggable(false)
                    .title("Explicit")
                    .body("Overrides")
                    .build(&scx)
            },
            (800.0, 600.0),
        );
        let p2 = h2.presented("exp-dlg/panel").unwrap().0;
        assert!(
            (p2[1] - 40.0).abs() < 2.0,
            "explicit align_center(false) + top_px(40) should position at y=40, got {}",
            p2[1]
        );
    }

    #[test]
    fn dialog_transition_inherits_config_provider_and_explicit_override() {
        let mut none_cfg = ep_tokens::ConfigProvider::new()
            .dialog_config(ep_tokens::theme::DialogConfig::new().transition("none"))
            .resolve();
        none_cfg.motion = true;
        let base_tr = MotionPrimitives::modal_transition(&none_cfg);
        assert_eq!(
            Dialog::resolve_dialog_transition(None, &none_cfg),
            base_tr,
            "unset transition should fall back to MotionPrimitives::modal_transition"
        );
        let instant_tr = Dialog::resolve_dialog_transition(Some("none"), &none_cfg);
        assert_eq!(instant_tr.dialog, rune::Transition::none());
        assert_eq!(instant_tr.scrim, rune::Transition::none());
        assert_eq!(instant_tr.enter_motion, Anim::INSTANT);
        let fade_tr = Dialog::resolve_dialog_transition(Some("dialog-fade"), &none_cfg);
        assert_eq!(fade_tr.dialog, rune::Transition::opacity());
        let bounce_tr = Dialog::resolve_dialog_transition(Some("dialog-bounce"), &none_cfg);
        assert_eq!(
            bounce_tr.dialog,
            rune::Transition::scale(0.88).combined(rune::Transition::opacity())
        );

        let mut h = RuneTestHarness::new(
            (false, none_cfg.clone()),
            |(open, th), cx| {
                let scx = cx.with_theme(th.clone());
                Dialog::new("tr-none-dlg")
                    .open(*open)
                    .title("No transition")
                    .body("Instant")
                    .build(&scx)
            },
            (800.0, 600.0),
        );
        h.pump_until_idle(1.0 / 60.0, 60);
        h.state_mut().0 = true;
        h.step(0.0);
        let (_, none_opacity_t0) = h
            .presented("tr-none-dlg/panel")
            .expect("none-transition dialog panel mounted");
        assert!(
            (none_opacity_t0 - 1.0).abs() < 0.01,
            "inherited DialogConfig::transition(\"none\") must open at opacity=1.0, got {none_opacity_t0}"
        );
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());

        let mut h_override = RuneTestHarness::new(
            (false, none_cfg),
            |(open, th), cx| {
                let scx = cx.with_theme(th.clone());
                Dialog::new("tr-fade-dlg")
                    .open(*open)
                    .transition("dialog-fade")
                    .title("Override fade")
                    .body("Animated")
                    .build(&scx)
            },
            (800.0, 600.0),
        );
        h_override.pump_until_idle(1.0 / 60.0, 60);
        h_override.state_mut().0 = true;
        h_override.step(0.0);
        let (_, fade_opacity_t0) = h_override
            .presented("tr-fade-dlg/panel")
            .expect("fade-transition dialog panel mounted");
        assert!(
            fade_opacity_t0 < 0.5,
            "explicit transition(\"dialog-fade\") must override inherited \"none\" and fade in from opacity < 0.5, got {fade_opacity_t0}"
        );
        h_override.pump_until_idle(1.0 / 60.0, 60);
        let (_, fade_opacity_done) = h_override.presented("tr-fade-dlg/panel").unwrap();
        assert!((fade_opacity_done - 1.0).abs() < 0.01 && !h_override.animating());
    }
}
