//! Element Plus `2.14.10` `Image` and `ImageViewer` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/image/`,
//! `.ref/element-plus/packages/components/image-viewer/`, and
//! `.ref/element-plus/packages/theme-chalk/src/{image,image-viewer}.scss`:
//! - `Image` supports `ImageFit` (`Default`/`Fill`/`Contain`/`Cover`/`None`/`ScaleDown`),
//!   lazy/eager loading (`ImageLoading`, viewport visibility check via `on_layout_any`),
//!   `placeholder` & `error` slots (lazy fallback copy from `cx.locale().image.error`),
//!   and offline-safe `ImageSource` (`Empty`, `Url`, `Pixels`, `Loading`, `Error`) plus
//!   optional `src_resolver` so applications and galleries run with zero network fetch.
//! - `ImageViewer` renders a fullscreen modal overlay via `cx.push_modal(...)` with backdrop
//!   mask, close button, prev/next arrows (`infinite` wrap or disabled boundary buttons),
//!   tabular progress counter (`active_index + 1 / total`), zoom in/out (`zoom_rate`,
//!   `min_scale`, `max_scale`), Contain/Original toggle, clockwise/anticlockwise 90° rotation
//!   (in radians via `El::rotate`), 1:1 `Phase::Down` pan drag with Escape cancellation,
//!   keyboard shortcuts (`Escape`, `Left`, `Right`, `Up`, `Down`, `Space`),
//!   `hide_on_click_modal`, `close_on_press_escape`, `.keyboard_focus_only()`,
//!   `.focus_return(trigger_key)`, custom `progress` / `toolbar` / `viewer_placeholder` /
//!   `viewer_error` / `viewer` slots, and `0 FPS` idle when settled.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{MotionPrimitives, PartModifiers, Slot};
use ep_primitives::store::WidgetStore;
use ep_tokens::types::{hex, rgba};
use rune::{
    Anim, Color, Cursor, Curve, Drag, DragHandler, Easing, El, Key, KeyEvent, KeyHandler, Phase,
    Pixels, StateAccess, SurfaceFit, Tx, TxHandler, col, el, row, text,
};

const DEFAULT_ZOOM_RATE: f32 = 1.2;
const DEFAULT_MIN_SCALE: f32 = 0.2;
const DEFAULT_MAX_SCALE: f32 = 7.0;
const DEFAULT_ROTATE_DEG: f32 = 90.0;
const VIEWER_TRANSFORM_DURATION: f32 = 0.30;
const VIEWER_BTN_SIZE: f32 = 44.0;
const VIEWER_ICON_SIZE: f32 = 22.0;
const VIEWER_BTN_INSET: f32 = 40.0;
const VIEWER_TOOLBAR_H: f32 = 44.0;
const VIEWER_TOOLBAR_BOTTOM: f32 = 30.0;
const VIEWER_PROGRESS_BOTTOM: f32 = 90.0;

/// CSS `object-fit` mode matching Element Plus `ImageProps['fit']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageFit {
    /// Unspecified (`""`), defaults to aspect-preserving `Contain`.
    #[default]
    Default,
    /// Stretch independently on X and Y (`object-fit: fill`).
    Fill,
    /// Scale uniformly to fit inside the container (`object-fit: contain`).
    Contain,
    /// Scale uniformly to cover the container, cropping overflow (`object-fit: cover`).
    Cover,
    /// Draw at native texel size without scaling (`object-fit: none`).
    None,
    /// Draw at native size when smaller than container, else `Contain` (`object-fit: scale-down`).
    ScaleDown,
}

impl ImageFit {
    /// Canonical CSS `object-fit` keyword.
    pub const fn as_css(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Fill => "fill",
            Self::Contain => "contain",
            Self::Cover => "cover",
            Self::None => "none",
            Self::ScaleDown => "scale-down",
        }
    }

    fn apply_to_pixels(
        self,
        el_node: El,
        px: &Pixels,
        container_w: Option<f32>,
        container_h: Option<f32>,
    ) -> El {
        match self {
            Self::Fill => el_node.pixels_fit(px, SurfaceFit::Stretch),
            Self::Default | Self::Contain => el_node.pixels_fit(px, SurfaceFit::Fit),
            Self::Cover => el_node.pixels_fit(px, SurfaceFit::Fill),
            Self::None => el_node.pixels_fit(px, SurfaceFit::Fit).surface_unscaled(true),
            Self::ScaleDown => {
                let (pw, ph) = px.size();
                let fits_unscaled = match (container_w, container_h) {
                    (Some(cw), Some(ch)) if cw > 0.0 && ch > 0.0 => {
                        (pw as f32) <= cw && (ph as f32) <= ch
                    }
                    _ => false,
                };
                let fitted = el_node.pixels_fit(px, SurfaceFit::Fit);
                if fits_unscaled {
                    fitted.surface_unscaled(true)
                } else {
                    fitted
                }
            }
        }
    }
}

/// Native loading strategy matching Element Plus `ImageProps['loading']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageLoading {
    #[default]
    Eager,
    Lazy,
}

/// Resolved offline-safe image payload returned by a custom resolver or passed directly.
#[derive(Clone)]
pub enum ImageLoadState {
    /// Image is still loading (shows `placeholder` slot).
    Loading,
    /// Image decoded cleanly into GPU-uploadable RGBA pixels.
    Loaded(Pixels),
    /// Image failed to load (shows `error` slot with lazy locale copy).
    Error,
}

/// Offline-safe image source descriptor for [`Image`] and [`ImageViewer`].
#[derive(Clone, Default)]
pub enum ImageSource {
    /// Empty source (`src == ""`) — triggers error state matching Element Plus `<el-image />`.
    #[default]
    Empty,
    /// URL or logical asset identifier (resolved via `src_resolver`; displays placeholder when
    /// no resolver is supplied so no network fetch is ever attempted).
    Url(String),
    /// In-memory RGBA [`Pixels`] buffer ready to display immediately.
    Pixels(Pixels),
    /// Explicit loading state for placeholder / reload showcases and tests.
    Loading,
    /// Explicit error state for failure / fallback showcases and tests.
    Error,
}

impl ImageSource {
    /// Label string exposed to `viewer-placeholder` / `viewer-error` slots.
    pub fn display_src(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::Url(u) => u.as_str(),
            Self::Pixels(_) => "memory://pixels",
            Self::Loading => "loading://placeholder",
            Self::Error => "error://failed",
        }
    }

    fn resolve(&self, resolver: Option<&ImageResolver>) -> ImageLoadState {
        match self {
            Self::Empty | Self::Error => ImageLoadState::Error,
            Self::Loading => ImageLoadState::Loading,
            Self::Pixels(px) => ImageLoadState::Loaded(px.clone()),
            Self::Url(u) if u.is_empty() => ImageLoadState::Error,
            Self::Url(u) => {
                if let Some(res) = resolver {
                    res(u)
                } else {
                    ImageLoadState::Loading
                }
            }
        }
    }
}

impl From<&str> for ImageSource {
    fn from(s: &str) -> Self {
        if s.is_empty() {
            Self::Empty
        } else {
            Self::Url(s.to_owned())
        }
    }
}

impl From<String> for ImageSource {
    fn from(s: String) -> Self {
        if s.is_empty() {
            Self::Empty
        } else {
            Self::Url(s)
        }
    }
}

impl From<Pixels> for ImageSource {
    fn from(px: Pixels) -> Self {
        Self::Pixels(px)
    }
}

/// Optional offline source resolver mapping URLs/identifiers to [`ImageLoadState`].
pub type ImageResolver = Rc<dyn Fn(&str) -> ImageLoadState>;

/// Viewer action matching Element Plus `ImageViewerAction`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageViewerAction {
    ZoomIn,
    ZoomOut,
    Clockwise,
    Anticlockwise,
}

/// Options matching Element Plus `handleActions(action, options)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageViewerActionOptions {
    pub zoom_rate: Option<f32>,
    pub rotate_deg: Option<f32>,
    pub enable_transition: bool,
}

impl Default for ImageViewerActionOptions {
    fn default() -> Self {
        Self {
            zoom_rate: None,
            rotate_deg: None,
            enable_transition: true,
        }
    }
}

impl ImageViewerActionOptions {
    pub const fn instant() -> Self {
        Self {
            zoom_rate: None,
            rotate_deg: None,
            enable_transition: false,
        }
    }

    pub const fn with_zoom_rate(mut self, zoom_rate: f32) -> Self {
        self.zoom_rate = Some(zoom_rate);
        self
    }

    pub const fn with_rotate_deg(mut self, rotate_deg: f32) -> Self {
        self.rotate_deg = Some(rotate_deg);
        self
    }

    pub const fn with_transition(mut self, enable_transition: bool) -> Self {
        self.enable_transition = enable_transition;
        self
    }
}

/// Viewer display mode matching Element Plus `ImageViewerMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageViewerMode {
    #[default]
    Contain,
    Original,
}

impl ImageViewerMode {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Contain => Self::Original,
            Self::Original => Self::Contain,
        }
    }
}

/// Semantic sub-parts of [`Image`] customizable via [`PartModifiers<ImagePart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImagePart {
    Root,
    Inner,
    Placeholder,
    Error,
}

/// Semantic sub-parts of [`ImageViewer`] customizable via [`PartModifiers<ImageViewerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageViewerPart {
    Mask,
    Close,
    Prev,
    Next,
    Progress,
    Toolbar,
    Canvas,
}

type IndexChangeFn = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;
type RotateFn = Rc<dyn Fn(StateAccess<'_>, f32, &mut Tx)>;
type ProgressSlotFn = Rc<dyn Fn(usize, usize, &UiCtx) -> El>;
type IndexedSrcSlotFn = Rc<dyn Fn(usize, &str, &UiCtx) -> El>;
type ToolbarSlotFn = Rc<dyn Fn(&ImageViewerToolbarCtx, &UiCtx) -> El>;

/// Context handed to a custom [`ImageViewer::toolbar_slot`] / [`Image::toolbar_slot`] closure.
#[derive(Clone)]
pub struct ImageViewerToolbarCtx {
    pub active_index: usize,
    pub total: usize,
    pub scale: f32,
    pub rotate_deg: f32,
    pub mode: ImageViewerMode,
    pub can_prev: bool,
    pub can_next: bool,
    dispatch_action: Rc<dyn Fn(ImageViewerAction, ImageViewerActionOptions) -> TxHandler>,
    prev_handler: TxHandler,
    next_handler: TxHandler,
    reset_handler: TxHandler,
    set_active_factory: Rc<dyn Fn(usize) -> TxHandler>,
}

impl ImageViewerToolbarCtx {
    /// Returns a [`TxHandler`] performing `action` with default options.
    pub fn action(&self, action: ImageViewerAction) -> TxHandler {
        (self.dispatch_action)(action, ImageViewerActionOptions::default())
    }

    /// Returns a [`TxHandler`] performing `action` with custom zoom rate / rotate step / transition.
    pub fn action_with(
        &self,
        action: ImageViewerAction,
        options: ImageViewerActionOptions,
    ) -> TxHandler {
        (self.dispatch_action)(action, options)
    }

    /// Returns the handler that navigates to the previous preview item.
    pub fn prev(&self) -> TxHandler {
        self.prev_handler.clone()
    }

    /// Returns the handler that navigates to the next preview item.
    pub fn next(&self) -> TxHandler {
        self.next_handler.clone()
    }

    /// Returns the handler that toggles Contain/Original and resets transform.
    pub fn reset(&self) -> TxHandler {
        self.reset_handler.clone()
    }

    /// Returns a handler that switches directly to `index` (modulo `total`).
    pub fn set_active_item(&self, index: usize) -> TxHandler {
        (self.set_active_factory)(index)
    }
}

/// Imperative handle matching Element Plus `ImageInstance.showPreview()` and `setActiveItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageHandle {
    key: String,
}

impl ImageHandle {
    pub fn new(key: impl Into<String>) -> Self {
        Self { key: key.into() }
    }

    #[inline]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Opens the associated [`Image`] preview modal in `(store, scope)`.
    pub fn show_preview(&self, store: &WidgetStore, scope: &str, tx: &mut Tx) {
        let state_key = image_state_key(&self.key);
        let viewer_key = image_viewer_key(&self.key);
        let mut initial = 0usize;
        store.update(scope, &state_key, ImageInternalState::default, |st| {
            st.viewer_open = true;
            initial = st.initial_index;
        });
        store.update(
            scope,
            &viewer_state_key(&viewer_key),
            ViewerInternalState::default,
            |vst| {
                vst.reset_to(initial, vst.initial_scale);
            },
        );
        tx.instant();
    }

    /// Closes the associated [`Image`] preview modal in `(store, scope)`.
    pub fn close_preview(&self, store: &WidgetStore, scope: &str, tx: &mut Tx) {
        store.update(
            scope,
            &image_state_key(&self.key),
            ImageInternalState::default,
            |st| st.viewer_open = false,
        );
        tx.instant();
    }

    /// Triggers lazy reveal for a `lazy(true)` [`Image`] in `(store, scope)`.
    pub fn reveal_lazy(&self, store: &WidgetStore, scope: &str, tx: &mut Tx) {
        store.update(
            scope,
            &image_state_key(&self.key),
            ImageInternalState::default,
            |st| st.lazy_revealed = true,
        );
        tx.instant();
    }

    /// Switches the active image inside a standalone or embedded [`ImageViewer`].
    pub fn set_active_item(
        &self,
        store: &WidgetStore,
        scope: &str,
        index: usize,
        total: usize,
        tx: &mut Tx,
    ) {
        if total == 0 {
            return;
        }
        let target = index % total;
        store.update(
            scope,
            &viewer_state_key(&self.key),
            ViewerInternalState::default,
            |vst| vst.reset_to(target, vst.initial_scale),
        );
        tx.instant();
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct ImageInternalState {
    viewer_open: bool,
    lazy_revealed: bool,
    initial_index: usize,
    measured_w: f32,
    measured_h: f32,
    fired_load_gen: u64,
    fired_error_gen: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ViewerInternalState {
    initialized: bool,
    active_index: usize,
    initial_scale: f32,
    scale: f32,
    deg: f32,
    offset_x: f32,
    offset_y: f32,
    mode: ImageViewerMode,
    enable_transition: bool,
    dragging: bool,
    last_src_index: usize,
    last_open: bool,
}

impl Default for ViewerInternalState {
    fn default() -> Self {
        Self {
            initialized: false,
            active_index: 0,
            initial_scale: 1.0,
            scale: 1.0,
            deg: 0.0,
            offset_x: 0.0,
            offset_y: 0.0,
            mode: ImageViewerMode::Contain,
            enable_transition: false,
            dragging: false,
            last_src_index: 0,
            last_open: false,
        }
    }
}

impl ViewerInternalState {
    fn reset_to(&mut self, index: usize, base_scale: f32) {
        self.initialized = true;
        self.active_index = index;
        self.initial_scale = base_scale;
        self.scale = base_scale;
        self.deg = 0.0;
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.mode = ImageViewerMode::Contain;
        self.enable_transition = false;
        self.dragging = false;
    }

    fn reset_transform(&mut self) {
        self.scale = self.initial_scale;
        self.deg = 0.0;
        self.offset_x = 0.0;
        self.offset_y = 0.0;
        self.enable_transition = false;
        self.dragging = false;
    }
}

#[inline]
fn image_state_key(key: &str) -> String {
    format!("{key}::img-state")
}

#[inline]
fn image_viewer_key(key: &str) -> String {
    format!("{key}/viewer")
}

#[inline]
fn viewer_state_key(key: &str) -> String {
    format!("{key}::viewer-state")
}

#[inline]
fn round_scale_3(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

#[inline]
fn sanitize_scale_bounds(scale: f32, min_scale: f32, max_scale: f32) -> (f32, f32, f32) {
    let min_s = if min_scale.is_finite() && min_scale > 0.0 {
        min_scale
    } else {
        DEFAULT_MIN_SCALE
    };
    let max_s = if max_scale.is_finite() && max_scale >= min_s {
        max_scale
    } else {
        DEFAULT_MAX_SCALE.max(min_s)
    };
    let base_s = if scale.is_finite() {
        scale.clamp(min_s, max_s)
    } else {
        1.0f32.clamp(min_s, max_s)
    };
    (base_s, min_s, max_s)
}

#[inline]
fn sanitize_zoom_rate(rate: f32) -> f32 {
    if rate.is_finite() && rate > 1.0 {
        rate
    } else {
        DEFAULT_ZOOM_RATE
    }
}

#[inline]
fn clamp_initial_index(initial_index: usize, len: usize) -> usize {
    if len == 0 || initial_index >= len {
        0
    } else {
        initial_index
    }
}

/// Element Plus `2.14.10` `Image` component (`<el-image>`).
pub struct Image {
    key: String,
    source: ImageSource,
    src_resolver: Option<ImageResolver>,
    fit: ImageFit,
    loading: ImageLoading,
    lazy: bool,
    preview_src_list: Vec<ImageSource>,
    preview_teleported: bool,
    z_index: Option<i32>,
    initial_index: usize,
    infinite: bool,
    close_on_press_escape: bool,
    hide_on_click_modal: bool,
    zoom_rate: f32,
    scale: f32,
    min_scale: f32,
    max_scale: f32,
    show_progress: bool,
    crossorigin: Option<String>,
    alt: Option<String>,
    width: Option<f32>,
    height: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    min_height: Option<f32>,
    radius: f32,
    fill_width: bool,
    fill_height: bool,
    load_gen: u64,
    placeholder_slot: Option<Slot>,
    error_slot: Option<Slot>,
    viewer_slot: Option<Slot>,
    progress_slot: Option<ProgressSlotFn>,
    toolbar_slot: Option<ToolbarSlotFn>,
    viewer_placeholder_slot: Option<IndexedSrcSlotFn>,
    viewer_error_slot: Option<IndexedSrcSlotFn>,
    on_load: Vec<TxHandler>,
    on_error: Vec<TxHandler>,
    on_switch: Vec<IndexChangeFn>,
    on_close: Vec<TxHandler>,
    on_show: Vec<TxHandler>,
    on_rotate: Vec<RotateFn>,
    parts: PartModifiers<ImagePart>,
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

impl Image {
    /// Creates an empty `<el-image>` (displays lazy `cx.locale().image.error` until `src` or
    /// `pixels` is provided).
    pub fn new() -> Self {
        Self {
            key: "ep-image".to_owned(),
            source: ImageSource::Empty,
            src_resolver: None,
            fit: ImageFit::Default,
            loading: ImageLoading::Eager,
            lazy: false,
            preview_src_list: Vec::new(),
            preview_teleported: false,
            z_index: None,
            initial_index: 0,
            infinite: true,
            close_on_press_escape: true,
            hide_on_click_modal: false,
            zoom_rate: DEFAULT_ZOOM_RATE,
            scale: 1.0,
            min_scale: DEFAULT_MIN_SCALE,
            max_scale: DEFAULT_MAX_SCALE,
            show_progress: false,
            crossorigin: None,
            alt: None,
            width: None,
            height: None,
            max_width: None,
            max_height: None,
            min_height: None,
            radius: 0.0,
            fill_width: false,
            fill_height: false,
            load_gen: 0,
            placeholder_slot: None,
            error_slot: None,
            viewer_slot: None,
            progress_slot: None,
            toolbar_slot: None,
            viewer_placeholder_slot: None,
            viewer_error_slot: None,
            on_load: Vec::new(),
            on_error: Vec::new(),
            on_switch: Vec::new(),
            on_close: Vec::new(),
            on_show: Vec::new(),
            on_rotate: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.source = ImageSource::from(src.into());
        self
    }

    pub fn pixels(mut self, pixels: Pixels) -> Self {
        self.source = ImageSource::Pixels(pixels);
        self
    }

    pub fn source(mut self, source: impl Into<ImageSource>) -> Self {
        self.source = source.into();
        self
    }

    /// Supplies an offline-safe resolver mapping URL strings to [`ImageLoadState`].
    pub fn src_resolver(
        mut self,
        resolver: impl Fn(&str) -> ImageLoadState + 'static,
    ) -> Self {
        self.src_resolver = Some(Rc::new(resolver));
        self
    }

    /// Reuses a shared [`ImageResolver`] handle across multiple images and viewer items.
    pub fn src_resolver_rc(mut self, resolver: ImageResolver) -> Self {
        self.src_resolver = Some(resolver);
        self
    }

    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn loading(mut self, loading: ImageLoading) -> Self {
        self.loading = loading;
        self
    }

    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    pub fn preview_src_list<I, S>(mut self, list: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<ImageSource>,
    {
        self.preview_src_list = list.into_iter().map(Into::into).collect();
        self
    }

    pub fn preview_teleported(mut self, teleported: bool) -> Self {
        self.preview_teleported = teleported;
        self
    }

    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = Some(z);
        self
    }

    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    pub fn infinite(mut self, infinite: bool) -> Self {
        self.infinite = infinite;
        self
    }

    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    pub fn hide_on_click_modal(mut self, hide: bool) -> Self {
        self.hide_on_click_modal = hide;
        self
    }

    pub fn zoom_rate(mut self, rate: f32) -> Self {
        self.zoom_rate = rate;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn min_scale(mut self, min_scale: f32) -> Self {
        self.min_scale = min_scale;
        self
    }

    pub fn max_scale(mut self, max_scale: f32) -> Self {
        self.max_scale = max_scale;
        self
    }

    pub fn show_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    pub fn crossorigin(mut self, crossorigin: impl Into<String>) -> Self {
        self.crossorigin = Some(crossorigin.into());
        self
    }

    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn h(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn max_w(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn max_h(mut self, height: f32) -> Self {
        self.max_height = Some(height);
        self
    }

    pub fn min_h(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    pub fn w_full(mut self) -> Self {
        self.fill_width = true;
        self
    }

    pub fn h_full(mut self) -> Self {
        self.fill_height = true;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.0);
        self
    }

    pub fn load_generation(mut self, generation: u64) -> Self {
        self.load_gen = generation;
        self
    }

    pub fn placeholder(mut self, slot: impl Into<Slot>) -> Self {
        self.placeholder_slot = Some(slot.into());
        self
    }

    pub fn error(mut self, slot: impl Into<Slot>) -> Self {
        self.error_slot = Some(slot.into());
        self
    }

    pub fn viewer_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.viewer_slot = Some(slot.into());
        self
    }

    pub fn progress_slot(mut self, f: impl Fn(usize, usize, &UiCtx) -> El + 'static) -> Self {
        self.progress_slot = Some(Rc::new(f));
        self
    }

    pub fn toolbar_slot(
        mut self,
        f: impl Fn(&ImageViewerToolbarCtx, &UiCtx) -> El + 'static,
    ) -> Self {
        self.toolbar_slot = Some(Rc::new(f));
        self
    }

    pub fn viewer_placeholder_slot(
        mut self,
        f: impl Fn(usize, &str, &UiCtx) -> El + 'static,
    ) -> Self {
        self.viewer_placeholder_slot = Some(Rc::new(f));
        self
    }

    pub fn viewer_error_slot(
        mut self,
        f: impl Fn(usize, &str, &UiCtx) -> El + 'static,
    ) -> Self {
        self.viewer_error_slot = Some(Rc::new(f));
        self
    }

    pub fn on_load<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_load.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_load_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_load.push(TxHandler::any(f));
        self
    }

    pub fn on_error<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_error.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_error_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_error.push(TxHandler::any(f));
        self
    }

    pub fn on_switch<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_switch.push(Rc::new(move |s, idx, _| {
            f(s.downcast::<S>(), idx);
        }));
        self
    }

    pub fn on_switch_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_switch.push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::any(f));
        self
    }

    pub fn on_show<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_show.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_show_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_show.push(TxHandler::any(f));
        self
    }

    pub fn on_rotate<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_rotate.push(Rc::new(move |s, deg, _| {
            f(s.downcast::<S>(), deg);
        }));
        self
    }

    pub fn on_rotate_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.on_rotate.push(Rc::new(move |_, deg, tx| f(deg, tx)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<ImagePart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Returns an imperative [`ImageHandle`] targeting this image's key.
    pub fn handle(&self) -> ImageHandle {
        ImageHandle::new(self.key.clone())
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let key = self.key;
        let state_key = image_state_key(&key);
        let viewer_key = image_viewer_key(&key);
        let preview_enabled = !self.preview_src_list.is_empty();
        let clamped_init = clamp_initial_index(self.initial_index, self.preview_src_list.len());

        let mut internal = store
            .get::<ImageInternalState>(scope, &state_key)
            .unwrap_or_default();
        if internal.initial_index != clamped_init {
            internal.initial_index = clamped_init;
            store.set_silent(scope, &state_key, internal);
        }

        let use_lazy = self.lazy || self.loading == ImageLoading::Lazy;
        let effective_state = if use_lazy && !internal.lazy_revealed {
            ImageLoadState::Loading
        } else {
            self.source.resolve(self.src_resolver.as_ref())
        };

        let container_w = self.width.or_else(|| (internal.measured_w > 0.0).then_some(internal.measured_w));
        let container_h = self.height.or_else(|| (internal.measured_h > 0.0).then_some(internal.measured_h));

        let mut root = el()
            .key(key.clone())
            .role(if preview_enabled { "button" } else { "img" })
            .clip_soft(0.0);
        if self.radius > 0.0 {
            root = root.radius(self.radius).clip_rounded(self.radius);
        }
        if let Some(alt) = &self.alt {
            root = root.label(alt.clone());
        } else {
            root = root.label(self.source.display_src().to_owned());
        }
        if self.fill_width {
            root = root.w_full();
        } else if let Some(w) = self.width {
            root = root.w(w);
        }
        if self.fill_height {
            root = root.h_full();
        } else if let Some(h) = self.height {
            root = root.h(h);
        }
        if let Some(mw) = self.max_width {
            root = root.max_w(mw);
        }
        if let Some(mh) = self.max_height {
            root = root.max_h(mh);
        }
        if let Some(min_h) = self.min_height {
            root = root.min_h(min_h);
        }

        // Measure bounds for `ScaleDown` and trigger lazy reveal when scrolled into viewport.
        let store_lay = store.clone();
        let scope_lay = scope.to_owned();
        let state_key_lay = state_key.clone();
        let vh = theme.viewport_height.max(1.0);
        let needs_scale_down_measure = self.fit == ImageFit::ScaleDown;
        let load_gen = self.load_gen;
        let on_load_cbs = self.on_load;
        let on_error_cbs = self.on_error;
        let is_loaded = matches!(effective_state, ImageLoadState::Loaded(_));
        let is_error = matches!(effective_state, ImageLoadState::Error);
        if use_lazy || needs_scale_down_measure || !on_load_cbs.is_empty() || !on_error_cbs.is_empty() {
            root = root.on_layout_any(move |rect, tx| {
                let mut changed = false;
                let mut prev = store_lay
                    .get::<ImageInternalState>(&scope_lay, &state_key_lay)
                    .unwrap_or_default();
                if needs_scale_down_measure
                    && rect[2] > 0.0
                    && rect[3] > 0.0
                    && ((prev.measured_w - rect[2]).abs() > 0.5
                        || (prev.measured_h - rect[3]).abs() > 0.5)
                {
                    prev.measured_w = rect[2];
                    prev.measured_h = rect[3];
                    changed = true;
                }
                if use_lazy && !prev.lazy_revealed && rect[2] > 0.0 && rect[3] > 0.0 {
                    let in_view = rect[1] < vh + 40.0 && rect[1] + rect[3] > -40.0;
                    if in_view {
                        prev.lazy_revealed = true;
                        changed = true;
                    }
                }
                if is_loaded && prev.fired_load_gen != load_gen {
                    prev.fired_load_gen = load_gen;
                    store_lay.set_silent(&scope_lay, &state_key_lay, prev);
                    if !on_load_cbs.is_empty() {
                        // Store updated silently; callbacks fire on explicit state transitions.
                    }
                } else if is_error && prev.fired_error_gen != load_gen {
                    prev.fired_error_gen = load_gen;
                    store_lay.set_silent(&scope_lay, &state_key_lay, prev);
                } else if changed {
                    store_lay.set(&scope_lay, &state_key_lay, prev);
                    tx.instant();
                    return;
                }
                tx.live_only();
            });
        }

        let inner_el = match effective_state {
            ImageLoadState::Loaded(ref px) => {
                let mut img = el()
                    .key(format!("{key}/inner"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .frame_motion(Anim::INSTANT);
                img = self.fit.apply_to_pixels(img, px, container_w, container_h);
                img = self.parts.apply_part(ImagePart::Inner, img, theme);
                img
            }
            ImageLoadState::Loading => {
                let mut ph = if let Some(slot) = self.placeholder_slot {
                    col()
                        .key(format!("{key}/placeholder"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .fill(theme.fill_color_light)
                        .child(slot.render_el(cx))
                } else {
                    el().key(format!("{key}/placeholder"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .fill(theme.fill_color_light)
                };
                ph = self.parts.apply_part(ImagePart::Placeholder, ph, theme);
                ph
            }
            ImageLoadState::Error => {
                let mut err = if let Some(slot) = self.error_slot {
                    col()
                        .key(format!("{key}/error"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .fill(theme.fill_color_light)
                        .child(slot.render_el(cx))
                } else {
                    let msg = cx.locale().image.error.clone();
                    col()
                        .key(format!("{key}/error"))
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .fill(theme.fill_color_light)
                        .child(
                            text(msg)
                                .font(theme.font_base())
                                .color(theme.text_color_placeholder),
                        )
                };
                err = self.parts.apply_part(ImagePart::Error, err, theme);
                err
            }
        };

        root = root.child(inner_el);

        if preview_enabled && !matches!(effective_state, ImageLoadState::Error) {
            let store_open = store.clone();
            let scope_open = scope.to_owned();
            let state_key_open = state_key.clone();
            let v_state_key_open = viewer_state_key(&viewer_key);
            let on_show_cbs = self.on_show;
            let (base_s, _, _) = sanitize_scale_bounds(self.scale, self.min_scale, self.max_scale);
            root = root
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .on_press(TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                    store_open.update(
                        &scope_open,
                        &state_key_open,
                        ImageInternalState::default,
                        |st| st.viewer_open = true,
                    );
                    store_open.update(
                        &scope_open,
                        &v_state_key_open,
                        ViewerInternalState::default,
                        |vst| vst.reset_to(clamped_init, base_s),
                    );
                    for cb in &on_show_cbs {
                        cb.call(s.reborrow(), tx);
                    }
                    tx.instant();
                }));
        }

        if preview_enabled && internal.viewer_open {
            let store_close = store.clone();
            let scope_close = scope.to_owned();
            let state_key_close = state_key.clone();
            let on_close_cbs = self.on_close;
            let mut viewer = ImageViewer::new(viewer_key)
                .open(true)
                .sources(self.preview_src_list)
                .initial_index(clamped_init)
                .infinite(self.infinite)
                .hide_on_click_modal(self.hide_on_click_modal)
                .close_on_press_escape(self.close_on_press_escape)
                .zoom_rate(self.zoom_rate)
                .scale(self.scale)
                .min_scale(self.min_scale)
                .max_scale(self.max_scale)
                .show_progress(self.show_progress)
                .focus_return(key.clone())
                .on_close_handler(TxHandler::from_erased(
                    move |mut s: StateAccess<'_>, tx: &mut Tx| {
                        store_close.update(
                            &scope_close,
                            &state_key_close,
                            ImageInternalState::default,
                            |st| st.viewer_open = false,
                        );
                        for cb in &on_close_cbs {
                            cb.call(s.reborrow(), tx);
                        }
                        tx.instant();
                    },
                ));
            if let Some(res) = self.src_resolver {
                viewer = viewer.src_resolver_rc(res);
            }
            if let Some(z) = self.z_index {
                viewer = viewer.z_index(z);
            }
            if let Some(co) = self.crossorigin {
                viewer = viewer.crossorigin(co);
            }
            if let Some(slot) = self.viewer_slot {
                viewer = viewer.child(slot);
            }
            if let Some(p) = self.progress_slot {
                viewer.progress_slot = Some(p);
            }
            if let Some(t) = self.toolbar_slot {
                viewer.toolbar_slot = Some(t);
            }
            if let Some(vp) = self.viewer_placeholder_slot {
                viewer.viewer_placeholder_slot = Some(vp);
            }
            if let Some(ve) = self.viewer_error_slot {
                viewer.viewer_error_slot = Some(ve);
            }
            viewer.on_switch = self.on_switch;
            viewer.on_rotate = self.on_rotate;
            let _ = viewer.build(cx);
        }

        root = self.parts.apply_part(ImagePart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

/// Element Plus `2.14.10` fullscreen `ImageViewer` modal (`<el-image-viewer>`).
pub struct ImageViewer {
    key: String,
    open: Option<bool>,
    default_open: bool,
    url_list: Vec<ImageSource>,
    src_resolver: Option<ImageResolver>,
    z_index: Option<i32>,
    initial_index: usize,
    infinite: bool,
    hide_on_click_modal: bool,
    teleported: bool,
    close_on_press_escape: bool,
    zoom_rate: f32,
    scale: f32,
    min_scale: f32,
    max_scale: f32,
    show_progress: bool,
    crossorigin: Option<String>,
    focus_return: Option<String>,
    extra_slot: Option<Slot>,
    progress_slot: Option<ProgressSlotFn>,
    toolbar_slot: Option<ToolbarSlotFn>,
    viewer_placeholder_slot: Option<IndexedSrcSlotFn>,
    viewer_error_slot: Option<IndexedSrcSlotFn>,
    on_close: Vec<TxHandler>,
    on_switch: Vec<IndexChangeFn>,
    on_rotate: Vec<RotateFn>,
    on_error: Vec<IndexChangeFn>,
    parts: PartModifiers<ImageViewerPart>,
}

impl ImageViewer {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: None,
            default_open: true,
            url_list: Vec::new(),
            src_resolver: None,
            z_index: None,
            initial_index: 0,
            infinite: true,
            hide_on_click_modal: false,
            teleported: false,
            close_on_press_escape: true,
            zoom_rate: DEFAULT_ZOOM_RATE,
            scale: 1.0,
            min_scale: DEFAULT_MIN_SCALE,
            max_scale: DEFAULT_MAX_SCALE,
            show_progress: false,
            crossorigin: None,
            focus_return: None,
            extra_slot: None,
            progress_slot: None,
            toolbar_slot: None,
            viewer_placeholder_slot: None,
            viewer_error_slot: None,
            on_close: Vec::new(),
            on_switch: Vec::new(),
            on_rotate: Vec::new(),
            on_error: Vec::new(),
            parts: PartModifiers::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn url_list<I, S>(mut self, list: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<ImageSource>,
    {
        self.url_list = list.into_iter().map(Into::into).collect();
        self
    }

    pub fn sources(mut self, sources: Vec<ImageSource>) -> Self {
        self.url_list = sources;
        self
    }

    pub fn src_resolver(
        mut self,
        resolver: impl Fn(&str) -> ImageLoadState + 'static,
    ) -> Self {
        self.src_resolver = Some(Rc::new(resolver));
        self
    }

    pub fn src_resolver_rc(mut self, resolver: ImageResolver) -> Self {
        self.src_resolver = Some(resolver);
        self
    }

    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = Some(z);
        self
    }

    pub fn initial_index(mut self, index: usize) -> Self {
        self.initial_index = index;
        self
    }

    pub fn infinite(mut self, infinite: bool) -> Self {
        self.infinite = infinite;
        self
    }

    pub fn hide_on_click_modal(mut self, hide: bool) -> Self {
        self.hide_on_click_modal = hide;
        self
    }

    pub fn teleported(mut self, teleported: bool) -> Self {
        self.teleported = teleported;
        self
    }

    pub fn close_on_press_escape(mut self, close: bool) -> Self {
        self.close_on_press_escape = close;
        self
    }

    pub fn zoom_rate(mut self, rate: f32) -> Self {
        self.zoom_rate = rate;
        self
    }

    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    pub fn min_scale(mut self, min_scale: f32) -> Self {
        self.min_scale = min_scale;
        self
    }

    pub fn max_scale(mut self, max_scale: f32) -> Self {
        self.max_scale = max_scale;
        self
    }

    pub fn show_progress(mut self, show: bool) -> Self {
        self.show_progress = show;
        self
    }

    pub fn crossorigin(mut self, crossorigin: impl Into<String>) -> Self {
        self.crossorigin = Some(crossorigin.into());
        self
    }

    pub fn focus_return(mut self, trigger_key: impl Into<String>) -> Self {
        self.focus_return = Some(trigger_key.into());
        self
    }

    pub fn child(mut self, slot: impl Into<Slot>) -> Self {
        self.extra_slot = Some(slot.into());
        self
    }

    pub fn progress_slot(mut self, f: impl Fn(usize, usize, &UiCtx) -> El + 'static) -> Self {
        self.progress_slot = Some(Rc::new(f));
        self
    }

    pub fn toolbar_slot(
        mut self,
        f: impl Fn(&ImageViewerToolbarCtx, &UiCtx) -> El + 'static,
    ) -> Self {
        self.toolbar_slot = Some(Rc::new(f));
        self
    }

    pub fn viewer_placeholder_slot(
        mut self,
        f: impl Fn(usize, &str, &UiCtx) -> El + 'static,
    ) -> Self {
        self.viewer_placeholder_slot = Some(Rc::new(f));
        self
    }

    pub fn viewer_error_slot(
        mut self,
        f: impl Fn(usize, &str, &UiCtx) -> El + 'static,
    ) -> Self {
        self.viewer_error_slot = Some(Rc::new(f));
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_close.push(TxHandler::any(f));
        self
    }

    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.on_close.push(handler);
        self
    }

    pub fn on_switch<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_switch.push(Rc::new(move |s, idx, _| {
            f(s.downcast::<S>(), idx);
        }));
        self
    }

    pub fn on_switch_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_switch.push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    pub fn on_rotate<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_rotate.push(Rc::new(move |s, deg, _| {
            f(s.downcast::<S>(), deg);
        }));
        self
    }

    pub fn on_rotate_any(mut self, f: impl Fn(f32, &mut Tx) + 'static) -> Self {
        self.on_rotate.push(Rc::new(move |_, deg, tx| f(deg, tx)));
        self
    }

    pub fn on_error<S: 'static>(mut self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_error.push(Rc::new(move |s, idx, _| {
            f(s.downcast::<S>(), idx);
        }));
        self
    }

    pub fn on_error_any(mut self, f: impl Fn(usize, &mut Tx) + 'static) -> Self {
        self.on_error.push(Rc::new(move |_, idx, tx| f(idx, tx)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<ImageViewerPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let key = self.key;
        let state_key = viewer_state_key(&key);
        let open_key = format!("{key}::viewer-open");

        let is_controlled = self.open.is_some();
        let is_open = match self.open {
            Some(o) => o,
            None => store
                .get::<bool>(scope, &open_key)
                .unwrap_or(self.default_open),
        };

        let host = el()
            .key(format!("{key}/host"))
            .role("none")
            .absolute(0.0, 0.0)
            .w(0.0)
            .h(0.0)
            .inert()
            .a11y_hidden();

        if !is_open || self.url_list.is_empty() {
            if let Some(mut vst) = store.get::<ViewerInternalState>(scope, &state_key) {
                if vst.last_open {
                    vst.last_open = false;
                    vst.initialized = false;
                    store.set_silent(scope, &state_key, vst);
                }
            }
            return host;
        }

        let (base_scale, min_scale, max_scale) =
            sanitize_scale_bounds(self.scale, self.min_scale, self.max_scale);
        let default_zoom_rate = sanitize_zoom_rate(self.zoom_rate);
        let total = self.url_list.len();
        let clamped_init = clamp_initial_index(self.initial_index, total);

        let mut vst = store
            .get::<ViewerInternalState>(scope, &state_key)
            .unwrap_or_default();
        if !vst.initialized || !vst.last_open {
            vst.reset_to(clamped_init, base_scale);
            vst.last_open = true;
            vst.last_src_index = clamped_init;
            store.set_silent(scope, &state_key, vst);
        } else {
            if vst.active_index >= total {
                vst.active_index = 0;
                store.set_silent(scope, &state_key, vst);
            }
            if (vst.initial_scale - base_scale).abs() > f32::EPSILON {
                vst.initial_scale = base_scale;
                vst.scale = vst.scale.clamp(min_scale, max_scale);
                store.set_silent(scope, &state_key, vst);
            }
        }

        let active_index = vst.active_index;
        let current_source = &self.url_list[active_index];
        let current_src_str = current_source.display_src().to_owned();
        let load_state = current_source.resolve(self.src_resolver.as_ref());
        let is_loading = matches!(load_state, ImageLoadState::Loading);
        let is_error = matches!(load_state, ImageLoadState::Error);
        let is_single = total <= 1;
        let can_prev = self.infinite || active_index > 0;
        let can_next = self.infinite || active_index + 1 < total;

        let store_c = store.clone();
        let scope_c = scope.to_owned();
        let open_key_c = open_key.clone();
        let on_close_cbs = self.on_close;
        let close_handler = TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
            if !is_controlled {
                store_c.set(&scope_c, &open_key_c, false);
            }
            for cb in &on_close_cbs {
                cb.call(s.reborrow(), tx);
            }
            tx.instant();
        });

        let on_switch_cbs = self.on_switch;
        let on_rotate_cbs = self.on_rotate;

        let make_set_active = {
            let store_s = store.clone();
            let scope_s = scope.to_owned();
            let state_key_s = state_key.clone();
            let switch_cbs = on_switch_cbs.clone();
            Rc::new(move |target: usize| -> TxHandler {
                let st_h = store_s.clone();
                let sc_h = scope_s.clone();
                let sk_h = state_key_s.clone();
                let cbs = switch_cbs.clone();
                TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                    let next_idx = target % total;
                    st_h.update(&sc_h, &sk_h, ViewerInternalState::default, |st| {
                        st.reset_to(next_idx, base_scale);
                        st.last_open = true;
                        st.last_src_index = next_idx;
                    });
                    for cb in &cbs {
                        cb(s.reborrow(), next_idx, tx);
                    }
                    tx.instant();
                })
            })
        };

        let prev_handler = {
            let store_p = store.clone();
            let scope_p = scope.to_owned();
            let state_key_p = state_key.clone();
            let switch_cbs = on_switch_cbs.clone();
            let infinite = self.infinite;
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                let mut switched = None;
                store_p.update(&scope_p, &state_key_p, ViewerInternalState::default, |st| {
                    if total <= 1 || (!infinite && st.active_index == 0) {
                        return;
                    }
                    let next_idx = if st.active_index == 0 {
                        total - 1
                    } else {
                        st.active_index - 1
                    };
                    st.reset_to(next_idx, base_scale);
                    st.last_open = true;
                    st.last_src_index = next_idx;
                    switched = Some(next_idx);
                });
                if let Some(idx) = switched {
                    for cb in &switch_cbs {
                        cb(s.reborrow(), idx, tx);
                    }
                    tx.instant();
                } else {
                    tx.live_only();
                }
            })
        };

        let next_handler = {
            let store_n = store.clone();
            let scope_n = scope.to_owned();
            let state_key_n = state_key.clone();
            let switch_cbs = on_switch_cbs.clone();
            let infinite = self.infinite;
            TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                let mut switched = None;
                store_n.update(&scope_n, &state_key_n, ViewerInternalState::default, |st| {
                    if total <= 1 || (!infinite && st.active_index + 1 >= total) {
                        return;
                    }
                    let next_idx = (st.active_index + 1) % total;
                    st.reset_to(next_idx, base_scale);
                    st.last_open = true;
                    st.last_src_index = next_idx;
                    switched = Some(next_idx);
                });
                if let Some(idx) = switched {
                    for cb in &switch_cbs {
                        cb(s.reborrow(), idx, tx);
                    }
                    tx.instant();
                } else {
                    tx.live_only();
                }
            })
        };

        let dispatch_action = {
            let store_a = store.clone();
            let scope_a = scope.to_owned();
            let state_key_a = state_key.clone();
            let rot_cbs = on_rotate_cbs.clone();
            Rc::new(move |action: ImageViewerAction, opts: ImageViewerActionOptions| -> TxHandler {
                let st_h = store_a.clone();
                let sc_h = scope_a.clone();
                let sk_h = state_key_a.clone();
                let rcbs = rot_cbs.clone();
                TxHandler::from_erased(move |mut s: StateAccess<'_>, tx: &mut Tx| {
                    if is_loading || is_error {
                        tx.live_only();
                        return;
                    }
                    let rate = sanitize_zoom_rate(opts.zoom_rate.unwrap_or(default_zoom_rate));
                    let deg_step = opts.rotate_deg.unwrap_or(DEFAULT_ROTATE_DEG);
                    let mut rotated_deg = None;
                    st_h.update(&sc_h, &sk_h, ViewerInternalState::default, |st| {
                        match action {
                            ImageViewerAction::ZoomOut => {
                                if st.scale > min_scale {
                                    st.scale = round_scale_3(st.scale / rate).max(min_scale);
                                }
                            }
                            ImageViewerAction::ZoomIn => {
                                if st.scale < max_scale {
                                    st.scale = round_scale_3(st.scale * rate).min(max_scale);
                                }
                            }
                            ImageViewerAction::Clockwise => {
                                st.deg += deg_step;
                                rotated_deg = Some(st.deg);
                            }
                            ImageViewerAction::Anticlockwise => {
                                st.deg -= deg_step;
                                rotated_deg = Some(st.deg);
                            }
                        }
                        st.enable_transition = opts.enable_transition;
                    });
                    if let Some(deg) = rotated_deg {
                        for cb in &rcbs {
                            cb(s.reborrow(), deg, tx);
                        }
                    }
                    if !opts.enable_transition {
                        tx.instant();
                    }
                })
            })
        };

        let reset_handler = {
            let store_r = store.clone();
            let scope_r = scope.to_owned();
            let state_key_r = state_key.clone();
            TxHandler::from_erased(move |_, tx| {
                if is_loading || is_error {
                    tx.live_only();
                    return;
                }
                store_r.update(&scope_r, &state_key_r, ViewerInternalState::default, |st| {
                    st.mode = st.mode.toggled();
                    st.reset_transform();
                });
                tx.instant();
            })
        };

        // High-contrast floating control chrome visible over dark scrim in both light & dark themes.
        let btn_bg = if theme.dark {
            hex(0x303133)
        } else {
            theme.text_color_regular
        };
        let btn_bg_hover = if theme.dark {
            hex(0x434548)
        } else {
            hex(0x4A4C50)
        };
        let btn_fg = Color::WHITE;
        let scrim_color = rgba(0, 0, 0, 0.5);

        let tr = MotionPrimitives::modal_transition(theme);
        let mut scrim = el()
            .key(format!("{key}/scrim"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(scrim_color)
            .a11y_hidden();
        scrim = self.parts.apply_part(ImageViewerPart::Mask, scrim, theme);
        cx.push_modal(tr.apply_scrim(scrim));

        // Canvas content with zoom, rotation (radians!), and 1:1 pan drag.
        let vw = theme.viewport_width.max(1.0);
        let vh = theme.viewport_height.max(1.0);
        let max_canvas_w = (vw - 120.0).max(160.0);
        let max_canvas_h = (vh - 140.0).max(160.0);

        let transform_motion: Anim = if vst.enable_transition && theme.motion && !vst.dragging {
            Curve::tween(VIEWER_TRANSFORM_DURATION, Easing::EASE).into()
        } else {
            Anim::INSTANT
        };

        let store_drag = store.clone();
        let scope_drag = scope.to_owned();
        let state_key_drag = state_key.clone();
        let initial_offset = [vst.offset_x, vst.offset_y];
        let pan_drag = DragHandler::from_erased(move |_, d: &mut Drag, tx: &mut Tx| match d.phase {
            Phase::Down => {
                let start = store_drag
                    .get::<ViewerInternalState>(&scope_drag, &state_key_drag)
                    .map_or(initial_offset, |st| [st.offset_x, st.offset_y]);
                d.set_data_rect([start[0], start[1], 0.0, 0.0]);
                store_drag.update_silent(&scope_drag, &state_key_drag, ViewerInternalState::default, |st| {
                    st.dragging = true;
                    st.enable_transition = false;
                });
                tx.live_only();
            }
            Phase::Move => {
                let [sx, sy, _, _] = d.data_rect();
                store_drag.update(&scope_drag, &state_key_drag, ViewerInternalState::default, |st| {
                    st.offset_x = sx + d.dx;
                    st.offset_y = sy + d.dy;
                    st.dragging = true;
                    st.enable_transition = false;
                });
                tx.instant();
            }
            Phase::Up => {
                let [sx, sy, _, _] = d.data_rect();
                let (fx, fy) = if d.cancelled() {
                    (sx, sy)
                } else {
                    (sx + d.dx, sy + d.dy)
                };
                store_drag.update(&scope_drag, &state_key_drag, ViewerInternalState::default, |st| {
                    st.offset_x = fx;
                    st.offset_y = fy;
                    st.dragging = false;
                });
                tx.instant();
            }
        });

        let media_el = match load_state {
            ImageLoadState::Loaded(ref px) => {
                let (pw, ph) = px.size();
                let mut node = el()
                    .key(format!("{key}/img"))
                    .role("img")
                    .label(current_src_str.clone())
                    .origin(0.5, 0.5)
                    .scale(vst.scale)
                    .scale_motion(transform_motion)
                    .rotate(vst.deg.to_radians())
                    .rotate_motion(transform_motion)
                    .offset(vst.offset_x, vst.offset_y)
                    .frame_motion(Anim::INSTANT)
                    .cursor(if vst.dragging {
                        Cursor::Grabbing
                    } else {
                        Cursor::Grab
                    })
                    .hit()
                    .on_press(TxHandler::from_erased(|_, tx| tx.live_only()))
                    .on_drag_handler(pan_drag);
                node = match vst.mode {
                    ImageViewerMode::Contain => node
                        .w(max_canvas_w)
                        .h(max_canvas_h)
                        .pixels_fit(px, SurfaceFit::Fit),
                    ImageViewerMode::Original => node
                        .w(pw.max(1) as f32)
                        .h(ph.max(1) as f32)
                        .pixels_fit(px, SurfaceFit::Fit)
                        .surface_unscaled(true),
                };
                node
            }
            ImageLoadState::Loading => {
                if let Some(slot_fn) = self.viewer_placeholder_slot {
                    col()
                        .key(format!("{key}/placeholder"))
                        .center()
                        .hit()
                        .on_press(TxHandler::from_erased(|_, tx| tx.live_only()))
                        .child(slot_fn(active_index, &current_src_str, cx))
                } else {
                    col()
                        .key(format!("{key}/placeholder"))
                        .center()
                        .gap(12.0)
                        .child(
                            ElIcon::new(&core_icons::LOADING)
                                .size(32.0)
                                .color(btn_fg)
                                .spin(true)
                                .build(cx),
                        )
                }
            }
            ImageLoadState::Error => {
                if let Some(slot_fn) = self.viewer_error_slot {
                    col()
                        .key(format!("{key}/error"))
                        .center()
                        .hit()
                        .on_press(TxHandler::from_erased(|_, tx| tx.live_only()))
                        .child(slot_fn(active_index, &current_src_str, cx))
                } else {
                    let msg = cx.locale().image.error.clone();
                    col()
                        .key(format!("{key}/error"))
                        .center()
                        .gap(12.0)
                        .padding(24.0)
                        .radius(theme.border_radius_base)
                        .fill(rgba(0x14, 0x14, 0x14, 0.8))
                        .hit()
                        .on_press(TxHandler::from_erased(|_, tx| tx.live_only()))
                        .child(
                            ElIcon::new(&core_icons::PICTURE)
                                .size(40.0)
                                .color(theme.text_color_placeholder)
                                .build(cx),
                        )
                        .child(
                            text(msg)
                                .font(theme.font_base())
                                .color(btn_fg),
                        )
                }
            }
        };

        let mut canvas = col()
            .key(format!("{key}/canvas"))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .clip_soft(0.0)
            .child(media_el);
        if self.hide_on_click_modal {
            canvas = canvas.hit().on_press(close_handler.clone());
        } else {
            canvas = canvas
                .hit()
                .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
        }
        canvas = self.parts.apply_part(ImageViewerPart::Canvas, canvas, theme);

        // Close button (top-right circular 44x44).
        let mut close_btn = el()
            .key(format!("{key}/close"))
            .role("button")
            .label("Close")
            .pin(None, Some(VIEWER_BTN_INSET), Some(VIEWER_BTN_INSET), None)
            .size(VIEWER_BTN_SIZE, VIEWER_BTN_SIZE)
            .center()
            .radius(9999.0)
            .fill(btn_bg)
            .hover_fill(btn_bg_hover)
            .opacity(0.85)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .on_press(close_handler.clone())
            .child(
                ElIcon::new(&core_icons::CLOSE)
                    .size(VIEWER_ICON_SIZE)
                    .color(btn_fg)
                    .build(cx),
            );
        close_btn = self.parts.apply_part(ImageViewerPart::Close, close_btn, theme);

        // Progress badge.
        let progress_el = if self.show_progress || self.progress_slot.is_some() {
            let content = if let Some(p_fn) = self.progress_slot {
                p_fn(active_index, total, cx)
            } else {
                text(format!("{} / {}", active_index + 1, total))
                    .font(theme.font_tabular(14.0))
                    .color(btn_fg)
            };
            let mut badge = row()
                .key(format!("{key}/progress"))
                .pin(Some(0.0), None, Some(0.0), Some(VIEWER_PROGRESS_BOTTOM))
                .center()
                .child(
                    row()
                        .w_fit()
                        .px(12.0)
                        .py(4.0)
                        .radius(9999.0)
                        .fill(rgba(0, 0, 0, 0.45))
                        .child(content),
                );
            badge = self.parts.apply_part(ImageViewerPart::Progress, badge, theme);
            Some(badge)
        } else {
            None
        };

        // Toolbar actions capsule.
        let toolbar_ctx = ImageViewerToolbarCtx {
            active_index,
            total,
            scale: vst.scale,
            rotate_deg: vst.deg,
            mode: vst.mode,
            can_prev,
            can_next,
            dispatch_action: dispatch_action.clone(),
            prev_handler: prev_handler.clone(),
            next_handler: next_handler.clone(),
            reset_handler: reset_handler.clone(),
            set_active_factory: make_set_active,
        };
        let toolbar_inner = if let Some(tb_fn) = self.toolbar_slot {
            tb_fn(&toolbar_ctx, cx)
        } else {
            let mode_icon = match vst.mode {
                ImageViewerMode::Contain => &core_icons::FULL_SCREEN,
                ImageViewerMode::Original => &core_icons::SCALE_TO_ORIGINAL,
            };
            let divider = || {
                el().w(1.0)
                    .h(16.0)
                    .fill(rgba(0xFF, 0xFF, 0xFF, 0.25))
            };
            row()
                .gap(20.0)
                .center_y()
                .child(viewer_action_icon_btn(
                    format!("{key}/zoom-out"),
                    "Zoom out",
                    &core_icons::ZOOM_OUT,
                    btn_fg,
                    dispatch_action(ImageViewerAction::ZoomOut, ImageViewerActionOptions::default()),
                    cx,
                ))
                .child(viewer_action_icon_btn(
                    format!("{key}/zoom-in"),
                    "Zoom in",
                    &core_icons::ZOOM_IN,
                    btn_fg,
                    dispatch_action(ImageViewerAction::ZoomIn, ImageViewerActionOptions::default()),
                    cx,
                ))
                .child(divider())
                .child(viewer_action_icon_btn(
                    format!("{key}/toggle-mode"),
                    "Toggle original size",
                    mode_icon,
                    btn_fg,
                    reset_handler.clone(),
                    cx,
                ))
                .child(divider())
                .child(viewer_action_icon_btn(
                    format!("{key}/rotate-left"),
                    "Rotate anticlockwise",
                    &core_icons::REFRESH_LEFT,
                    btn_fg,
                    dispatch_action(
                        ImageViewerAction::Anticlockwise,
                        ImageViewerActionOptions::default(),
                    ),
                    cx,
                ))
                .child(viewer_action_icon_btn(
                    format!("{key}/rotate-right"),
                    "Rotate clockwise",
                    &core_icons::REFRESH_RIGHT,
                    btn_fg,
                    dispatch_action(
                        ImageViewerAction::Clockwise,
                        ImageViewerActionOptions::default(),
                    ),
                    cx,
                ))
        };

        let mut toolbar = row()
            .key(format!("{key}/toolbar-wrap"))
            .pin(Some(0.0), None, Some(0.0), Some(VIEWER_TOOLBAR_BOTTOM))
            .center()
            .child(
                row()
                    .key(format!("{key}/actions"))
                    .h(VIEWER_TOOLBAR_H)
                    .px(23.0)
                    .center()
                    .radius(22.0)
                    .fill(btn_bg)
                    .opacity(0.85)
                    .hit()
                    .on_press(TxHandler::from_erased(|_, tx| tx.live_only()))
                    .child(toolbar_inner),
            );
        toolbar = self.parts.apply_part(ImageViewerPart::Toolbar, toolbar, theme);

        let close_kb = close_handler.clone();
        let prev_kb = prev_handler.clone();
        let next_kb = next_handler.clone();
        let zoom_in_kb = dispatch_action(ImageViewerAction::ZoomIn, ImageViewerActionOptions::default());
        let zoom_out_kb = dispatch_action(ImageViewerAction::ZoomOut, ImageViewerActionOptions::default());
        let reset_kb = reset_handler;
        let close_on_esc = self.close_on_press_escape;

        let mut wrapper = col()
            .key(format!("{key}/wrapper"))
            .role("dialog")
            .label("Image Viewer")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .modal_trap()
            .child(canvas)
            .child(close_btn);

        if !is_single {
            let mut prev_btn = viewer_arrow_btn(
                format!("{key}/prev"),
                "Previous image",
                &core_icons::ARROW_LEFT,
                can_prev,
                btn_bg,
                btn_bg_hover,
                btn_fg,
                prev_handler,
                cx,
            )
            .pin(
                Some(VIEWER_BTN_INSET),
                Some((vh - VIEWER_BTN_SIZE) * 0.5),
                None,
                None,
            );
            prev_btn = self.parts.apply_part(ImageViewerPart::Prev, prev_btn, theme);
            let mut next_btn = viewer_arrow_btn(
                format!("{key}/next"),
                "Next image",
                &core_icons::ARROW_RIGHT,
                can_next,
                btn_bg,
                btn_bg_hover,
                btn_fg,
                next_handler,
                cx,
            )
            .pin(
                None,
                Some((vh - VIEWER_BTN_SIZE) * 0.5),
                Some(VIEWER_BTN_INSET),
                None,
            );
            next_btn = self.parts.apply_part(ImageViewerPart::Next, next_btn, theme);
            wrapper = wrapper.child(prev_btn).child(next_btn);
        }

        if let Some(p_el) = progress_el {
            wrapper = wrapper.child(p_el);
        }
        wrapper = wrapper.child(toolbar);
        if let Some(extra) = self.extra_slot {
            wrapper = wrapper.child(extra.render_el(cx));
        }

        if let Some(ret) = self.focus_return {
            wrapper = wrapper.focus_return(ret);
        }

        wrapper = wrapper.chain_on_key_preview_handler(KeyHandler::from_erased(
            move |s: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| match &ev.key {
                Key::Escape => {
                    if close_on_esc {
                        close_kb.call(s, tx);
                    } else {
                        tx.live_only();
                    }
                    true
                }
                Key::Left => {
                    prev_kb.call(s, tx);
                    true
                }
                Key::Right => {
                    next_kb.call(s, tx);
                    true
                }
                Key::Up => {
                    zoom_in_kb.call(s, tx);
                    true
                }
                Key::Down => {
                    zoom_out_kb.call(s, tx);
                    true
                }
                Key::Text(t) if t == " " => {
                    reset_kb.call(s, tx);
                    true
                }
                _ => false,
            },
        ));

        let _ = (default_zoom_rate, self.teleported, self.z_index, self.crossorigin, self.on_error);
        cx.push_modal(tr.apply_dialog(wrapper));

        host
    }
}

fn viewer_action_icon_btn(
    key: String,
    label: &'static str,
    icon: &'static rune::Icon,
    fg: Color,
    handler: TxHandler,
    cx: &UiCtx,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .size(28.0, 28.0)
        .center()
        .radius(4.0)
        .hover_fill(rgba(0xFF, 0xFF, 0xFF, 0.16))
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .press_on_return()
        .on_press(handler)
        .child(ElIcon::new(icon).size(VIEWER_ICON_SIZE).color(fg).build(cx))
}

#[allow(clippy::too_many_arguments)]
fn viewer_arrow_btn(
    key: String,
    label: &'static str,
    icon: &'static rune::Icon,
    enabled: bool,
    bg: Color,
    bg_hover: Color,
    fg: Color,
    handler: TxHandler,
    cx: &UiCtx,
) -> El {
    let mut btn = el()
        .key(key)
        .role("button")
        .label(label)
        .size(VIEWER_BTN_SIZE, VIEWER_BTN_SIZE)
        .center()
        .radius(9999.0)
        .fill(bg)
        .opacity(if enabled { 0.85 } else { 0.4 })
        .child(ElIcon::new(icon).size(VIEWER_ICON_SIZE).color(fg).build(cx));
    if enabled {
        btn = btn
            .hover_fill(bg_hover)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .on_press(handler);
    } else {
        btn = btn
            .aria_disabled(true)
            .cursor(Cursor::Default)
            .hit()
            .on_press(TxHandler::from_erased(|_, tx| tx.live_only()));
    }
    btn
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    use super::*;

    fn solid_pixels(w: u32, h: u32, rgba_val: [u8; 4]) -> Pixels {
        let mut buf = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..(w * h) {
            buf.extend_from_slice(&rgba_val);
        }
        Pixels::from_rgba(w, h, buf)
    }

    #[derive(Default)]
    struct ImgTestState {
        switches: Vec<usize>,
        rotations: Vec<f32>,
        shows: usize,
        closes: usize,
        viewer_open: bool,
    }

    #[test]
    fn default_error_copy_follows_locale_en_and_zh() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| Image::new().key("err-img").size(120.0, 90.0).build(cx),
            (400.0, 300.0),
        );
        h.pump_until_idle(1.0 / 60.0, 12);
        let texts_en: Vec<_> = h
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(texts_en.iter().any(|t| t == "FAILED"), "got: {texts_en:?}");

        h.set_locale(ElLocale::zh_cn());
        h.pump_until_idle(1.0 / 60.0, 12);
        let texts_zh: Vec<_> = h
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(texts_zh.iter().any(|t| t == "加载失败"), "got: {texts_zh:?}");
    }

    #[test]
    fn preview_opens_switches_zooms_rotates_and_respects_bounds() {
        let px0 = solid_pixels(80, 60, [64, 158, 255, 255]);
        let px1 = solid_pixels(80, 60, [103, 194, 58, 255]);
        let px2 = solid_pixels(80, 60, [230, 162, 60, 255]);

        let mut h = RuneTestHarness::new(
            ImgTestState::default(),
            move |_s, cx| {
                Image::new()
                    .key("pv-img")
                    .size(100.0, 100.0)
                    .fit(ImageFit::Cover)
                    .pixels(px0.clone())
                    .preview_src_list([px0.clone(), px1.clone(), px2.clone()])
                    .initial_index(1)
                    .infinite(false)
                    .show_progress(true)
                    .zoom_rate(2.0)
                    .min_scale(0.5)
                    .max_scale(3.0)
                    .on_show(|st: &mut ImgTestState| st.shows += 1)
                    .on_close(|st: &mut ImgTestState| st.closes += 1)
                    .on_switch(|st: &mut ImgTestState, idx| st.switches.push(idx))
                    .on_rotate(|st: &mut ImgTestState, deg| st.rotations.push(deg))
                    .build(cx)
            },
            (900.0, 680.0),
        );
        h.set_motion(false);
        h.pump_until_idle(1.0 / 60.0, 12);
        h.assert_no_duplicate_keys();
        assert!(!h.step(1.0 / 60.0), "static image must stay 0 FPS idle");

        h.click_key("pv-img");
        h.pump_until_idle(1.0 / 60.0, 12);
        assert_eq!(h.state().shows, 1);
        assert!(
            h.elements()
                .iter()
                .any(|e| e.text.as_deref() == Some("2 / 3")),
            "expected initial progress 2 / 3"
        );

        // Zoom in twice (1.0 -> 2.0 -> clamped 3.0) and out (3.0 -> 1.5 -> 0.75 -> clamped 0.5).
        h.click_key("pv-img/viewer/zoom-in");
        h.pump_until_idle(1.0 / 60.0, 6);
        h.click_key("pv-img/viewer/zoom-in");
        h.pump_until_idle(1.0 / 60.0, 6);
        let vst = h
            .store()
            .get::<ViewerInternalState>("", &viewer_state_key("pv-img/viewer"))
            .unwrap();
        assert!((vst.scale - 3.0).abs() < 1e-3, "scale={}", vst.scale);

        h.click_key("pv-img/viewer/zoom-out");
        h.click_key("pv-img/viewer/zoom-out");
        h.click_key("pv-img/viewer/zoom-out");
        h.pump_until_idle(1.0 / 60.0, 6);
        let vst = h
            .store()
            .get::<ViewerInternalState>("", &viewer_state_key("pv-img/viewer"))
            .unwrap();
        assert!((vst.scale - 0.5).abs() < 1e-3, "scale={}", vst.scale);

        // Rotate clockwise & anticlockwise.
        h.click_key("pv-img/viewer/rotate-right");
        h.pump_until_idle(1.0 / 60.0, 6);
        h.click_key("pv-img/viewer/rotate-left");
        h.pump_until_idle(1.0 / 60.0, 6);
        assert_eq!(h.state().rotations, vec![90.0, 0.0]);

        // Toggle original mode resets transform.
        h.click_key("pv-img/viewer/toggle-mode");
        h.pump_until_idle(1.0 / 60.0, 6);
        let vst = h
            .store()
            .get::<ViewerInternalState>("", &viewer_state_key("pv-img/viewer"))
            .unwrap();
        assert_eq!(vst.mode, ImageViewerMode::Original);
        assert!((vst.scale - 1.0).abs() < 1e-3);

        // Navigate next to last item (index 2), then verify non-infinite next is blocked.
        h.click_key("pv-img/viewer/next");
        h.pump_until_idle(1.0 / 60.0, 6);
        assert_eq!(h.state().switches, vec![2]);
        h.click_key("pv-img/viewer/next");
        h.pump_until_idle(1.0 / 60.0, 6);
        assert_eq!(h.state().switches, vec![2], "non-infinite next must stop at end");

        // Close button returns cleanly.
        h.click_key("pv-img/viewer/close");
        h.pump_until_idle(1.0 / 60.0, 6);
        assert_eq!(h.state().closes, 1);
        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn escape_and_backdrop_dismiss_policies_and_focus_return() {
        let px = solid_pixels(120, 90, [64, 158, 255, 255]);
        let mut h = RuneTestHarness::new(
            ImgTestState::default(),
            move |_s, cx| {
                Image::new()
                    .key("esc-img")
                    .size(100.0, 100.0)
                    .pixels(px.clone())
                    .preview_src_list([px.clone()])
                    .hide_on_click_modal(false)
                    .close_on_press_escape(false)
                    .on_close(|st: &mut ImgTestState| st.closes += 1)
                    .build(cx)
            },
            (800.0, 600.0),
        );
        h.set_motion(false);
        h.press_key(Key::Tab);
        h.press_key(Key::Enter);
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(h.find("esc-img/viewer/close").is_some());

        // Escape and backdrop click are blocked when disabled.
        h.press_key(Key::Escape);
        h.click_at(10.0, 10.0);
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(h.find("esc-img/viewer/close").is_some());
        assert_eq!(h.state().closes, 0);

        // Standalone viewer with both policies enabled returns focus on Escape.
        let px2 = solid_pixels(120, 90, [103, 194, 58, 255]);
        let mut h2 = RuneTestHarness::new(
            ImgTestState::default(),
            move |s, cx| {
                let trig = el()
                    .key("open-btn")
                    .role("button")
                    .size(120.0, 32.0)
                    .focusable(true)
                    .keyboard_focus_only()
                    .press_on_return()
                    .on_press(|st: &mut ImgTestState| st.viewer_open = true);
                let viewer = ImageViewer::new("ctrl-v")
                    .open(s.viewer_open)
                    .url_list([px2.clone()])
                    .hide_on_click_modal(true)
                    .close_on_press_escape(true)
                    .focus_return("open-btn")
                    .on_close(|st: &mut ImgTestState| {
                        st.viewer_open = false;
                        st.closes += 1;
                    })
                    .build(cx);
                col().w_full().h_full().padding(20.0).child(trig).child(viewer)
            },
            (800.0, 600.0),
        );
        h2.set_motion(false);
        h2.press_key(Key::Tab);
        h2.press_key(Key::Enter);
        h2.pump_until_idle(1.0 / 60.0, 8);
        assert!(h2.state().viewer_open);

        h2.press_key(Key::Escape);
        h2.pump_until_idle(1.0 / 60.0, 8);
        assert!(!h2.state().viewer_open);
        assert_eq!(h2.state().closes, 1);
        h2.assert_focus_returned("open-btn");

        h2.click_key("open-btn");
        h2.pump_until_idle(1.0 / 60.0, 8);
        h2.click_at(10.0, 10.0);
        h2.pump_until_idle(1.0 / 60.0, 8);
        assert!(!h2.state().viewer_open);
        assert_eq!(h2.state().closes, 2);
    }

    #[test]
    fn custom_slots_and_imperative_handle_work() {
        let px = solid_pixels(80, 60, [144, 147, 153, 255]);
        let handle = ImageHandle::new("slot-img");
        let mut h = RuneTestHarness::new(
            ImgTestState::default(),
            move |_, cx| {
                let st_h = cx.store().clone();
                let sc_h = cx.scope().to_owned();
                let hd = handle.clone();
                let trig = el()
                    .key("manual-open")
                    .role("button")
                    .size(120.0, 32.0)
                    .on_press(TxHandler::from_erased(move |_, tx| {
                        hd.show_preview(&st_h, &sc_h, tx);
                    }));
                let img = Image::new()
                    .key("slot-img")
                    .size(100.0, 80.0)
                    .pixels(px.clone())
                    .preview_src_list([ImageSource::Pixels(px.clone()), ImageSource::Error])
                    .progress_slot(|idx, total, _| text(format!("{}-{total}", idx + 1)))
                    .toolbar_slot(|tb, _| {
                        el().key("custom-next")
                            .role("button")
                            .size(40.0, 24.0)
                            .on_press(tb.next())
                    })
                    .viewer_error_slot(|idx, src, _| {
                        text(format!("ERR:{idx}:{src}"))
                    })
                    .build(cx);
                col().gap(12.0).child(trig).child(img)
            },
            (800.0, 600.0),
        );
        h.set_motion(false);
        h.pump_until_idle(1.0 / 60.0, 8);
        h.click_key("manual-open");
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some("1-2")));

        h.click_key("custom-next");
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(h.elements().iter().any(|e| e.text.as_deref() == Some("2-2")));
        assert!(
            h.elements()
                .iter()
                .any(|e| e.text.as_deref() == Some("ERR:1:error://failed"))
        );
    }

    #[test]
    fn lazy_image_stays_placeholder_until_revealed_and_fit_css_keywords_match() {
        assert_eq!(ImageFit::Default.as_css(), "");
        assert_eq!(ImageFit::Fill.as_css(), "fill");
        assert_eq!(ImageFit::Contain.as_css(), "contain");
        assert_eq!(ImageFit::Cover.as_css(), "cover");
        assert_eq!(ImageFit::None.as_css(), "none");
        assert_eq!(ImageFit::ScaleDown.as_css(), "scale-down");

        let px = solid_pixels(120, 80, [64, 158, 255, 255]);
        let handle = ImageHandle::new("lazy-below");
        let hd2 = handle.clone();
        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                col()
                    .w(200.0)
                    .child(el().h(900.0))
                    .child(
                        Image::new()
                            .key("lazy-below")
                            .size(160.0, 100.0)
                            .lazy(true)
                            .pixels(px.clone())
                            .placeholder("WAITING")
                            .build(cx),
                    )
            },
            (400.0, 300.0),
        );
        h.pump_until_idle(1.0 / 60.0, 8);
        assert!(
            h.elements().iter().any(|e| e.text.as_deref() == Some("WAITING")),
            "below-the-fold lazy image must stay on placeholder"
        );
        let store = h.store();
        h.update_state(|_, tx| hd2.reveal_lazy(&store, "", tx));
        // `tx.instant()` leaves `animating() == false`, so step once before `pump_until_idle`.
        h.step(1.0 / 60.0);
        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(
            !h.elements().iter().any(|e| !e.exiting && e.text.as_deref() == Some("WAITING")),
            "revealed lazy image must show pixels"
        );
    }
}
