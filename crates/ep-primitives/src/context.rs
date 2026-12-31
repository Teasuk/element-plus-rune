//! Unified rendering context (`UiCtx`) carrying active theme, locale, 4-tier overlay sink,
//! instance-isolated widget state store, desktop host, hierarchical scope, and memoized
//! overlay capture/replay (`UiCtx::memo`).

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{El, IntoMemoKey, ShaderSpec, ShaderStatus, Tx};

use ep_tokens::locale::{CustomLocale, ElLocale};
use ep_tokens::theme::{CustomToken, ElTheme};
use ep_tokens::types::{ComponentSize, ValidateStatus};

use crate::host::{ClipboardData, DesktopHost, HostState, NoopHost};
use crate::ime::{TextEditPool, TextEditPoolCtx, TextEditSlotState, read_slot_state};
use crate::overlay::{
    CaptureFrame, OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier,
};
use crate::store::WidgetStore;

pub type PasteTargetFn = Rc<dyn Fn(HostState<'_>, &ClipboardData, &mut Tx)>;
pub type WindowFocusFn = Rc<dyn Fn(rune::StateAccess<'_>, bool, &mut Tx) -> bool>;

/// Form / Space / Field-group inherited control defaults carried across [`UiCtx`] boundaries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldScope {
    /// Inherited validation status override (for example from `FormItem::status`).
    pub status: Option<ValidateStatus>,
    /// Inherited disabled state (monotonic: once disabled by an ancestor, descendants stay disabled).
    pub disabled: bool,
    /// Inherited control size override (for example from `Form::size` or `ButtonGroup::size`).
    pub size: Option<ComponentSize>,
}

impl FieldScope {
    fn merge(parent: Self, child: Self) -> Self {
        Self {
            status: child.status.or(parent.status),
            disabled: parent.disabled || child.disabled,
            size: child.size.or(parent.size),
        }
    }
}

#[derive(Clone, Default)]
struct MemoOverlayCache {
    slice: OverlaySlice,
    nested_keys: Vec<(Rc<str>, String)>,
}

struct CaptureGuard {
    overlays: Rc<RefCell<OverlayCollector>>,
    active: bool,
}

impl CaptureGuard {
    fn begin(overlays: Rc<RefCell<OverlayCollector>>, memo_path: String) -> Self {
        overlays.borrow_mut().begin_capture_with_path(memo_path);
        Self {
            overlays,
            active: true,
        }
    }

    fn finish(mut self) -> CaptureFrame {
        self.active = false;
        self.overlays
            .borrow_mut()
            .end_capture_frame()
            .unwrap_or_default()
    }
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = self.overlays.borrow_mut().end_capture_frame();
        }
    }
}

/// Refreshes `last_seen_epoch` in `WidgetStore` for every cached descendant memo subtree
/// while an ancestor `cx.memo` hits cache, mirroring `rune::memo`'s `keep_nested_rows` so
/// Epoch GC never reclaims nested overlay caches prematurely.
fn touch_nested_memo_entries(store: &WidgetStore, root_nested: &[(Rc<str>, String)]) {
    let mut stack: Vec<(Rc<str>, String)> = root_nested.to_vec();
    let mut visited: Vec<(Rc<str>, String)> = Vec::new();
    while let Some((scope, key)) = stack.pop() {
        if visited
            .iter()
            .any(|(s, k)| s.as_ref() == scope.as_ref() && k == &key)
        {
            continue;
        }
        if let Some(entry) = store.get::<MemoOverlayCache>(scope.as_ref(), &key) {
            for child in entry.nested_keys {
                stack.push(child);
            }
        }
        visited.push((scope, key));
    }
}

/// Snapshot of Rune's live window-chrome metrics synced from [`rune::Cx`] via
/// [`UiCtx::with_rune_window`] or [`UiCtx::with_window_chrome`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowChromeState {
    pub insets: rune::ChromeInsets,
    pub focused: bool,
    pub maximized: bool,
    pub full_screen: bool,
    pub decoration_mode: rune::DecorationMode,
    pub tiled_edges: Option<rune::TiledEdges>,
    pub window_actions: rune::WindowActions,
}

impl Default for WindowChromeState {
    fn default() -> Self {
        Self {
            insets: rune::ChromeInsets::default(),
            focused: true,
            maximized: false,
            full_screen: false,
            decoration_mode: rune::DecorationMode::default(),
            tiled_edges: None,
            window_actions: rune::WindowActions::default(),
        }
    }
}

impl WindowChromeState {
    /// Captures live window-chrome metrics and WM state from Rune's view context `cx`.
    pub fn from_cx<S: 'static>(cx: &rune::Cx<S>) -> Self {
        Self {
            insets: cx.chrome_insets(),
            focused: cx.window_focused(),
            maximized: cx.is_maximized(),
            full_screen: cx.is_full_screen(),
            decoration_mode: cx.decoration_mode(),
            tiled_edges: cx.tiled_edges(),
            window_actions: cx.window_actions(),
        }
    }

    /// Returns `true` when the OS/Rune draws leading or trailing caption controls in the titlebar.
    pub fn has_native_controls(&self) -> bool {
        self.insets.leading > 0.0 || self.insets.trailing > 0.0
    }

    /// Returns `true` when Rune (`App::titlebar`) or the window manager owns the outer frame.
    pub fn has_os_managed_frame(&self) -> bool {
        self.insets.height > 0.0 || self.decoration_mode == rune::DecorationMode::Server
    }
}

/// Lightweight, single-thread render context shared across every component build call.
///
/// Cloning or deriving scoped sub-contexts via [`Self::with_theme`], [`Self::with_locale`],
/// [`Self::with_host`], or [`Self::with_scope`] shares the same underlying [`OverlayCollector`]
/// and [`WidgetStore`], so nested widgets and callbacks can emit overlays styled/localized with
/// their innermost enclosing scope without threading separate overlay parameters.
#[derive(Clone)]
pub struct UiCtx {
    theme: Rc<ElTheme>,
    locale: Rc<ElLocale>,
    overlays: Rc<RefCell<OverlayCollector>>,
    paste_handlers: Rc<RefCell<Vec<PasteTargetFn>>>,
    window_focus_handlers: Rc<RefCell<Vec<WindowFocusFn>>>,
    store: WidgetStore,
    host: Rc<dyn DesktopHost>,
    scope: Rc<str>,
    window_key: Option<Rc<str>>,
    window_chrome: Option<WindowChromeState>,
    popup_boundary: Option<Rc<str>>,
    field_scope: FieldScope,
    shader_statuses: Option<Rc<[(u64, ShaderStatus)]>>,
    shader_status_fingerprint: u64,
    text_pool: Option<TextEditPoolCtx>,
}

impl fmt::Debug for UiCtx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UiCtx")
            .field("scope", &self.scope)
            .field("window_key", &self.window_key)
            .field("window_chrome", &self.window_chrome)
            .field("dark", &self.theme.dark)
            .field("density", &self.theme.density)
            .field("lang_tag", &self.locale.lang_tag())
            .field("field_scope", &self.field_scope)
            .field("overlays", &*self.overlays.borrow())
            .field("store", &self.store)
            .finish()
    }
}

impl Default for UiCtx {
    fn default() -> Self {
        Self::standalone(&ElTheme::light())
    }
}

impl UiCtx {
    /// Creates a root [`UiCtx`] with a fresh [`OverlayCollector`] and root (`""`) scope.
    pub fn new(
        theme: ElTheme,
        locale: ElLocale,
        store: WidgetStore,
        host: Rc<dyn DesktopHost>,
    ) -> Self {
        Self {
            theme: Rc::new(theme),
            locale: Rc::new(locale),
            overlays: Rc::new(RefCell::new(OverlayCollector::new())),
            paste_handlers: Rc::new(RefCell::new(Vec::new())),
            window_focus_handlers: Rc::new(RefCell::new(Vec::new())),
            store,
            host,
            scope: Rc::from(""),
            window_key: None,
            window_chrome: None,
            popup_boundary: None,
            field_scope: FieldScope::default(),
            shader_statuses: None,
            shader_status_fingerprint: 0,
            text_pool: None,
        }
    }

    /// Constructs a [`UiCtx`] from explicit shared handles (for restoring or custom hosts).
    pub fn from_parts(
        theme: Rc<ElTheme>,
        locale: Rc<ElLocale>,
        overlays: Rc<RefCell<OverlayCollector>>,
        store: WidgetStore,
        host: Rc<dyn DesktopHost>,
        scope: impl Into<Rc<str>>,
    ) -> Self {
        Self {
            theme,
            locale,
            overlays,
            paste_handlers: Rc::new(RefCell::new(Vec::new())),
            window_focus_handlers: Rc::new(RefCell::new(Vec::new())),
            store,
            host,
            scope: scope.into(),
            window_key: None,
            window_chrome: None,
            popup_boundary: None,
            field_scope: FieldScope::default(),
            shader_statuses: None,
            shader_status_fingerprint: 0,
            text_pool: None,
        }
    }

    /// Creates an isolated ephemeral [`UiCtx`] for static snapshots and standalone widget tests.
    pub fn standalone(theme: &ElTheme) -> Self {
        Self::standalone_with(theme, &ElLocale::en_us())
    }

    /// Creates an isolated ephemeral [`UiCtx`] with explicit `theme` and `locale`.
    pub fn standalone_with(theme: &ElTheme, locale: &ElLocale) -> Self {
        Self::new(
            theme.clone(),
            locale.clone(),
            WidgetStore::new(),
            Rc::new(NoopHost),
        )
    }

    /// Active [`ElTheme`] for the current scope.
    pub fn theme(&self) -> &ElTheme {
        &self.theme
    }

    /// Shared `Rc<ElTheme>` for cheap zero-copy context derivations.
    pub fn theme_rc(&self) -> &Rc<ElTheme> {
        &self.theme
    }

    /// Active [`ElLocale`] for the current scope.
    pub fn locale(&self) -> &ElLocale {
        &self.locale
    }

    /// Shared `Rc<ElLocale>` for cheap zero-copy context derivations.
    pub fn locale_rc(&self) -> &Rc<ElLocale> {
        &self.locale
    }

    /// Resolves a registered [`CustomToken`] extension or falls back to `T::derive(self.theme())`.
    pub fn theme_ext<T: CustomToken + 'static>(&self) -> Rc<T> {
        self.theme.ext::<T>()
    }

    /// Resolves a registered [`CustomLocale`] extension or derives `T::for_locale(lang_tag)`.
    pub fn locale_ext<T: CustomLocale + 'static>(&self) -> Rc<T> {
        self.locale.ext::<T>()
    }

    /// Instance-isolated [`WidgetStore`] shared across this window/app tree.
    pub fn store(&self) -> &WidgetStore {
        &self.store
    }

    /// Desktop host capability handle (`FileDialogProvider`, `ClipboardProvider`, `WindowControlProvider`).
    pub fn host(&self) -> &Rc<dyn DesktopHost> {
        &self.host
    }

    /// Shared 4-tier [`OverlayCollector`] for the current frame.
    pub fn overlays(&self) -> &Rc<RefCell<OverlayCollector>> {
        &self.overlays
    }

    /// Returns a lightweight cloneable [`OverlaySink`] handle backed by this context's collector.
    pub fn overlay_sink(&self) -> OverlaySink {
        OverlaySink::from_rc(Rc::clone(&self.overlays))
    }

    /// Active hierarchical scope path (empty `""` at root, `"a/b"` inside nested scopes).
    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// Joins `local` onto [`Self::scope`] using `'/'` separators.
    pub fn scoped_key(&self, local: &str) -> String {
        let base = self.scope.trim_matches('/');
        let leaf = local.trim_start_matches('/');
        match (base.is_empty(), leaf.is_empty()) {
            (true, true) => String::new(),
            (true, false) => leaf.to_owned(),
            (false, true) => base.to_owned(),
            (false, false) => format!("{base}/{leaf}"),
        }
    }

    /// Derives a child [`UiCtx`] with a new [`ElTheme`] while sharing `overlays`, `store`, and `host`.
    pub fn with_theme(&self, theme: ElTheme) -> Self {
        self.with_theme_rc(Rc::new(theme))
    }

    /// Zero-copy variant of [`Self::with_theme`] sharing an existing `Rc<ElTheme>`.
    pub fn with_theme_rc(&self, theme: Rc<ElTheme>) -> Self {
        Self {
            theme,
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Derives a child [`UiCtx`] with a new [`ElLocale`] while sharing `overlays`, `store`, and `host`.
    pub fn with_locale(&self, locale: ElLocale) -> Self {
        self.with_locale_rc(Rc::new(locale))
    }

    /// Zero-copy variant of [`Self::with_locale`] sharing an existing `Rc<ElLocale>`.
    pub fn with_locale_rc(&self, locale: Rc<ElLocale>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale,
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Derives a child [`UiCtx`] with a replaced [`DesktopHost`] while sharing `overlays` and `store`.
    pub fn with_host(&self, host: Rc<dyn DesktopHost>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host,
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Derives a child [`UiCtx`] appending `segment` to [`Self::scope`] while sharing `overlays`,
    /// `store`, and `host`.
    pub fn with_scope(&self, segment: &str) -> Self {
        let seg = segment.trim_matches('/');
        if seg.is_empty() {
            return self.clone();
        }
        let next_scope: Rc<str> = if self.scope.is_empty() {
            Rc::from(seg)
        } else {
            Rc::from(format!("{}/{seg}", self.scope.trim_end_matches('/')))
        };
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: next_scope,
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Active window key (`None` for ephemeral standalone contexts or primary default,
    /// `Some("main")` or `Some("secondary")` inside live/multi-window apps).
    pub fn window_key(&self) -> Option<&str> {
        self.window_key.as_deref()
    }

    /// Derives a child [`UiCtx`] bound to `key` while sharing `overlays`, `store`, and `host`.
    pub fn with_window_key(&self, key: impl Into<Rc<str>>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: Some(key.into()),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Derives a child [`UiCtx`] with an optional `window_key` (`None` clears any inherited key).
    pub fn with_window_key_opt(&self, key: Option<&str>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: key.map(Rc::from),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Active popup flip/fit boundary element key (passed into `El::anchored_in`), keeping
    /// anchored popovers clear of sticky top headers and shells.
    pub fn popup_boundary(&self) -> Option<&str> {
        self.popup_boundary.as_deref()
    }

    /// Derives a child [`UiCtx`] confining anchored popups inside the element keyed `boundary_key`.
    pub fn with_popup_boundary(&self, boundary_key: impl Into<Rc<str>>) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: Some(boundary_key.into()),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Active Rune window-chrome metrics when synced via [`Self::with_rune_window`] or
    /// [`Self::with_window_chrome`].
    pub fn window_chrome(&self) -> Option<WindowChromeState> {
        self.window_chrome
    }

    /// Active frameless custom titlebar top inset in logical points (`0.0` when native OS chrome is used).
    pub fn titlebar_top_inset(&self) -> f32 {
        self.window_chrome
            .map(|wc| wc.insets.height.max(0.0))
            .filter(|h| h.is_finite())
            .unwrap_or(0.0)
    }

    /// Derives a child [`UiCtx`] carrying an explicit [`WindowChromeState`].
    pub fn with_window_chrome(&self, chrome: WindowChromeState) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: Some(chrome),
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Derives a child [`UiCtx`] with `window_chrome` cleared, for embedded mock window previews
    /// rendered inside a native-chrome host window.
    pub fn without_window_chrome(&self) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: None,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Queries Rune's reactive element-shader compilation status for each spec in `specs`
    /// (deduplicated by `content_hash()`), registering lazy dependencies on `cx` so async
    /// `Pending -> Ready` completion forces a view rebuild and invalidates `UiCtx::memo`.
    pub fn with_rune_shader_statuses<S: 'static>(
        &self,
        cx: &rune::Cx<S>,
        specs: &[ShaderSpec],
    ) -> Self {
        let mut entries: Vec<(u64, ShaderStatus)> = self
            .shader_statuses
            .as_deref()
            .map(<[(u64, ShaderStatus)]>::to_vec)
            .unwrap_or_default();
        for spec in specs {
            let h = spec.content_hash();
            let status = cx.shader_status(spec);
            if let Some(slot) = entries.iter_mut().find(|(k, _)| *k == h) {
                slot.1 = status;
            } else {
                entries.push((h, status));
            }
        }
        let mut hasher = DefaultHasher::new();
        for (h, st) in &entries {
            h.hash(&mut hasher);
            let code = match st {
                ShaderStatus::Pending => 0u8,
                ShaderStatus::Ready => 1u8,
                ShaderStatus::Failed => 2u8,
            };
            code.hash(&mut hasher);
        }
        let fingerprint = hasher.finish();
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: Some(Rc::from(entries)),
            shader_status_fingerprint: fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Returns the synced [`ShaderStatus`] for `spec`, or `None` when shader statuses have not
    /// been synced from a live `rune::Cx`.
    pub fn shader_status(&self, spec: &ShaderSpec) -> Option<ShaderStatus> {
        let target = spec.content_hash();
        self.shader_statuses
            .as_deref()
            .and_then(|list| list.iter().find_map(|&(h, st)| (h == target).then_some(st)))
    }

    /// Syncs caption symbol colour, `window_key`, live [`WindowChromeState`], and core primitive
    /// element-shader statuses from Rune's `cx`.
    pub fn with_rune_window<S: 'static>(&self, cx: &mut rune::Cx<S>) -> Self {
        cx.caption_color(self.theme.text_color_primary);
        let chrome = WindowChromeState::from_cx(cx);
        let window_key = cx
            .window_key()
            .map(Rc::from)
            .or_else(|| self.window_key.clone());
        let base = Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key,
            window_chrome: Some(chrome),
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        };
        if base.shader_statuses.is_none() {
            base.with_rune_shader_statuses(cx, crate::builtin_shaders_slice())
        } else {
            base
        }
    }

    /// Syncs Rune's custom titlebar height (when finite and positive) and delegates to
    /// [`Self::with_rune_window`].
    pub fn with_rune_window_titlebar_height<S: 'static>(
        &self,
        cx: &mut rune::Cx<S>,
        height: f32,
    ) -> Self {
        if height.is_finite() && height > 0.0 {
            cx.titlebar_height(height);
        }
        self.with_rune_window(cx)
    }

    /// Derives a child [`UiCtx`] merging inherited form/field constraints (`status`, `disabled`,
    /// `size`) with `self`'s active [`FieldScope`].
    pub fn with_field_context(&self, scope: FieldScope) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: FieldScope::merge(self.field_scope, scope),
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: self.text_pool.clone(),
        }
    }

    /// Attaches an app-owned [`TextEditPool`] so uncontrolled `rune::text_input` widgets bind
    /// genuine [`rune::EditLens`] projections (`WebImeTarget::Field`) for native Web & Desktop IME.
    pub fn with_text_edit_pool<S: 'static>(
        &self,
        pool: &TextEditPool,
        proj: fn(&mut S) -> &mut TextEditPool,
    ) -> Self {
        Self {
            theme: Rc::clone(&self.theme),
            locale: Rc::clone(&self.locale),
            overlays: Rc::clone(&self.overlays),
            paste_handlers: Rc::clone(&self.paste_handlers),
            window_focus_handlers: Rc::clone(&self.window_focus_handlers),
            store: self.store.clone(),
            host: Rc::clone(&self.host),
            scope: Rc::clone(&self.scope),
            window_key: self.window_key.clone(),
            window_chrome: self.window_chrome,
            popup_boundary: self.popup_boundary.clone(),
            field_scope: self.field_scope,
            shader_statuses: self.shader_statuses.clone(),
            shader_status_fingerprint: self.shader_status_fingerprint,
            text_pool: Some(TextEditPoolCtx::new(pool.snapshot(), proj)),
        }
    }

    /// Returns `true` when the root app attached a [`TextEditPool`].
    pub fn has_text_edit_pool(&self) -> bool {
        self.text_pool.is_some()
    }

    /// Resolves the live [`rune::TextEdit`] for an uncontrolled slot keyed by `(self.scope(), key)`,
    /// honoring explicit programmatic overrides (`write_slot_text` / `write_slot_edit`) over pooled
    /// edits while keeping live IME preedit and selection intact.
    pub fn resolve_pooled_text_edit(&self, key: &str, seed: &rune::TextEdit) -> rune::TextEdit {
        let store_slot: Option<TextEditSlotState> = read_slot_state(&self.store, self.scope(), key);
        if let Some(pool) = &self.text_pool
            && let Some(pooled) = pool.read_entry(self.scope(), key)
        {
            if let Some(st) = store_slot
                && st.write_gen != pooled.synced_gen
            {
                return st.edit;
            }
            return pooled.edit;
        }
        store_slot.map_or_else(|| seed.clone(), |st| st.edit)
    }

    /// Returns an [`rune::EditLens`] backed by the app's [`TextEditPool`] for `(self.scope(), key)`
    /// (and marks the slot alive for GC), or `None` when no [`TextEditPool`] is attached.
    pub fn pooled_text_edit_lens(&self, key: &str, seed: rune::TextEdit) -> Option<rune::EditLens> {
        self.text_pool
            .as_ref()
            .map(|pool| pool.lens(&self.store, self.scope(), key, seed))
    }

    /// Drops the view-time [`TextEditPool`] snapshot so `Rc::make_mut` stays O(1) during events.
    pub(crate) fn release_text_pool_snap(&self) {
        if let Some(pool) = &self.text_pool {
            pool.release_snap();
        }
    }

    /// Effective inherited validation status from enclosing [`Self::with_field_context`] scopes.
    pub fn field_status(&self) -> Option<ValidateStatus> {
        self.field_scope.status
    }

    /// Effective inherited disabled state from enclosing [`Self::with_field_context`] scopes.
    pub fn field_disabled(&self) -> bool {
        self.field_scope.disabled
    }

    /// Effective inherited component size from enclosing [`Self::with_field_context`] scopes.
    pub fn field_size(&self) -> Option<ComponentSize> {
        self.field_scope.size
    }

    /// Emits a popup overlay (`Select`, `Dropdown`, `Tooltip`, `Popover`, `DatePicker`, etc.).
    pub fn push_popup(&self, el: El) {
        self.overlays.borrow_mut().push_popup(el);
    }

    /// Emits a modal/drawer overlay above popups.
    pub fn push_modal(&self, el: El) {
        self.overlays.borrow_mut().push_modal(el);
    }

    /// Emits a notification overlay above modals.
    pub fn push_notification(&self, el: El) {
        self.overlays.borrow_mut().push_notification(el);
    }

    /// Emits a global message toast overlay at the top z-order tier.
    pub fn push_message(&self, el: El) {
        self.overlays.borrow_mut().push_message(el);
    }

    /// Emits an overlay into an explicit [`OverlayTier`].
    pub fn push_overlay(&self, tier: OverlayTier, el: El) {
        self.overlays.borrow_mut().push(tier, el);
    }

    /// Moves all 4 tiers from an [`OverlayLayer`] into this context's active sink/capture frame.
    pub fn extend_overlays(&self, layer: OverlayLayer) {
        self.overlays.borrow_mut().extend_layer(layer);
    }

    /// Drains all collected overlays from the root collector in [`OverlayLayer`] form.
    pub fn drain_overlays(&self) -> OverlayLayer {
        self.overlays.borrow_mut().drain_layer()
    }

    /// Drains all collected overlays flattened in `popups -> modals -> notifications -> messages` order.
    pub fn drain_overlay_elements(&self) -> Vec<El> {
        self.overlays.borrow_mut().drain_elements()
    }

    /// Snapshots the currently collected root overlays without draining them.
    pub fn snapshot_overlays(&self) -> OverlayLayer {
        self.overlays.borrow().snapshot_layer()
    }

    /// Registers a frame-scoped root paste observer invoked when no text input is focused.
    pub fn register_paste_handler(
        &self,
        f: impl Fn(HostState<'_>, &ClipboardData, &mut Tx) + 'static,
    ) {
        self.paste_handlers.borrow_mut().push(Rc::new(f));
    }

    /// Drains all registered root paste handlers for the current frame.
    pub fn drain_paste_handlers(&self) -> Vec<PasteTargetFn> {
        std::mem::take(&mut *self.paste_handlers.borrow_mut())
    }

    /// Registers a frame-scoped window focus observer attached to the root [`ElApp`] element
    /// (Rune delivers `Action::WindowFocus` exclusively to `app_root()`).
    pub fn register_window_focus_handler(
        &self,
        f: impl Fn(rune::StateAccess<'_>, bool, &mut Tx) -> bool + 'static,
    ) {
        self.window_focus_handlers.borrow_mut().push(Rc::new(f));
    }

    /// Drains all registered window focus handlers for the current frame.
    pub fn drain_window_focus_handlers(&self) -> Vec<WindowFocusFn> {
        std::mem::take(&mut *self.window_focus_handlers.borrow_mut())
    }

    /// Advances the [`WidgetStore`] frame epoch and sweeps expired unmounted entries.
    pub fn finish_frame(&self) -> usize {
        crate::ime::sweep_stale_app_ime(&self.store);
        self.store.finish_frame()
    }

    /// Memoizes a subtree via [`rune::memo`] while intercepting, caching, and replaying any
    /// overlays emitted by `build` so cache hits never drop active popups, modals, notifications,
    /// or messages (and `verify_memo_hit` never double-emits).
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn memo<D: Hash>(
        &self,
        id: impl IntoMemoKey,
        deps: D,
        build: impl FnOnce(&UiCtx) -> El,
    ) -> El {
        let local_id = id.memo_key_str();
        let scope_str = self.scope();
        let rune_key: Cow<'_, str> = if scope_str.is_empty() {
            Cow::Borrowed(local_id)
        } else {
            Cow::Owned(self.scoped_key(local_id))
        };
        let store_key = self.overlays.borrow().child_memo_store_key(local_id);

        let mut captured: Option<CaptureFrame> = None;
        let el = rune::memo(rune_key.as_ref(), (deps, self.shader_status_fingerprint), || {
            let guard = CaptureGuard::begin(Rc::clone(&self.overlays), store_key.clone());
            let _rev_guard = self.store.suppress_rev_bumps();
            let built = build(self);
            captured = Some(guard.finish());
            built
        });

        match captured {
            Some(frame) => {
                // Closure executed (cache miss, PrepStep::Plain, or debug `verify_memo_hit`).
                // Record the captured slice & emit it ONCE into the enclosing collector target.
                let has_overlays = !frame.slice.is_empty();
                if has_overlays || !frame.nested_keys.is_empty() {
                    self.store.set_silent(
                        scope_str,
                        &store_key,
                        MemoOverlayCache {
                            slice: frame.slice.clone(),
                            nested_keys: frame.nested_keys,
                        },
                    );
                } else {
                    self.store
                        .remove_silent::<MemoOverlayCache>(scope_str, &store_key);
                }
                let mut collector = self.overlays.borrow_mut();
                collector.record_nested_memo_key(Rc::clone(&self.scope), store_key);
                if has_overlays {
                    collector.push_slice(&frame.slice);
                }
            }
            None => {
                // `rune::memo` skipped the closure on cache hit: replay cached overlays and keep
                // both this cache entry and any nested memo caches alive across frame epochs.
                if let Some(cached) = self.store.get::<MemoOverlayCache>(scope_str, &store_key) {
                    if !cached.nested_keys.is_empty() {
                        touch_nested_memo_entries(&self.store, &cached.nested_keys);
                    }
                    let mut collector = self.overlays.borrow_mut();
                    collector.record_nested_memo_key(Rc::clone(&self.scope), store_key);
                    if !cached.slice.is_empty() {
                        collector.push_slice(&cached.slice);
                    }
                } else {
                    self.overlays
                        .borrow_mut()
                        .record_nested_memo_key(Rc::clone(&self.scope), store_key);
                }
            }
        }

        el
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use ep_tokens::locale::is_zh_cn_tag;
    use ep_tokens::theme::{ConfigProvider, DensityProfile};
    use ep_tokens::types::hex;
    use rune::memo::MemoVerifyMode;
    use rune::{Color, Cx, Env, Runtime, col, el, text};

    use super::*;
    use crate::app_root::ElApp;
    use crate::host::HeadlessHost;
    use crate::theme_ext::ConfigProviderCtxExt;

    #[derive(Clone, Debug, PartialEq)]
    struct PanelSurfaceToken {
        surface: Color,
    }

    impl CustomToken for PanelSurfaceToken {
        fn derive(theme: &ElTheme) -> Self {
            Self {
                surface: theme.bg_color_overlay,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct PanelCopyLocale {
        badge: &'static str,
    }

    impl CustomLocale for PanelCopyLocale {
        fn for_locale(lang_tag: &str) -> Self {
            if is_zh_cn_tag(lang_tag) {
                Self {
                    badge: "深色面板",
                }
            } else {
                Self {
                    badge: "Light Panel",
                }
            }
        }
    }

    #[test]
    fn nested_with_theme_and_with_locale_overlays_preserve_outer_context() {
        let host = HeadlessHost::new().with_clipboard_text("copied");
        let outer_theme = ElTheme::light();
        let outer_cx = UiCtx::new(
            outer_theme.clone(),
            ElLocale::en_us(),
            WidgetStore::new(),
            Rc::new(host),
        );

        let inner_cx = outer_cx
            .with_theme(ElTheme::dark())
            .with_locale(ElLocale::zh_cn())
            .with_scope("sidebar")
            .with_scope("nav");

        assert_eq!(outer_cx.scope(), "");
        assert_eq!(inner_cx.scope(), "sidebar/nav");
        assert_eq!(inner_cx.scoped_key("menu"), "sidebar/nav/menu");
        assert!(Rc::ptr_eq(outer_cx.overlays(), inner_cx.overlays()));
        assert!(!outer_cx.theme().dark);
        assert_eq!(outer_cx.locale().lang_tag(), "en-US");
        assert!(inner_cx.theme().dark);
        assert_eq!(inner_cx.locale().lang_tag(), "zh-CN");
        assert_eq!(
            inner_cx.theme_ext::<PanelSurfaceToken>().surface,
            inner_cx.theme().bg_color_overlay
        );
        assert_eq!(
            outer_cx.theme_ext::<PanelSurfaceToken>().surface,
            outer_cx.theme().bg_color_overlay
        );
        assert_eq!(inner_cx.locale_ext::<PanelCopyLocale>().badge, "深色面板");
        assert_eq!(outer_cx.locale_ext::<PanelCopyLocale>().badge, "Light Panel");
        assert_eq!(
            inner_cx.host().read_clipboard_text().as_deref(),
            Some("copied")
        );

        fn scoped_view(outer_cx: &UiCtx, _: &mut Cx<UiCtx>) -> El {
            let inner_cx = outer_cx
                .with_theme(ElTheme::dark())
                .with_locale(ElLocale::zh_cn())
                .with_scope("sidebar");
            inner_cx.push_popup(
                col()
                    .key("inner-popup")
                    .fill(inner_cx.theme().bg_color_overlay)
                    .child(
                        text(inner_cx.locale().messagebox.confirm.clone())
                            .key("inner-popup-label"),
                    ),
            );
            outer_cx.push_popup(
                col()
                    .key("outer-popup")
                    .fill(outer_cx.theme().bg_color_overlay)
                    .child(
                        text(outer_cx.locale().messagebox.confirm.clone())
                            .key("outer-popup-label"),
                    ),
            );
            // Outer context tokens & locale remain untouched after deriving & emitting from inner_cx.
            assert!(!outer_cx.theme().dark);
            assert_eq!(outer_cx.locale().lang_tag(), "en-US");
            ElApp::new(el().key("body").size(200.0, 200.0)).build(outer_cx)
        }

        let mut rt = Runtime::new(outer_cx, scoped_view, (400.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let by_key = |k: &str| els.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
        assert_eq!(by_key("inner-popup").fill, ElTheme::dark().bg_color_overlay);
        assert_eq!(by_key("inner-popup-label").text.as_deref(), Some("确定"));
        assert_eq!(by_key("outer-popup").fill, outer_theme.bg_color_overlay);
        assert_eq!(by_key("outer-popup-label").text.as_deref(), Some("OK"));
    }

    #[test]
    fn four_tier_z_order_popups_modals_notifications_messages() {
        fn tier_view(cx: &UiCtx, _: &mut Cx<UiCtx>) -> El {
            let box_at = |k: &'static str| {
                el().key(k)
                    .pin(Some(20.0), Some(20.0), None, None)
                    .size(120.0, 80.0)
            };
            cx.push_message(box_at("tier-msg"));
            cx.push_notification(box_at("tier-notif"));
            cx.push_modal(box_at("tier-modal-1"));
            cx.push_popup(box_at("tier-popup-1"));
            cx.push_popup(box_at("tier-popup-2"));
            cx.push_modal(box_at("tier-modal-2"));
            ElApp::new(el().key("tier-body").size(300.0, 200.0)).build(cx)
        }

        let store = WidgetStore::new();
        let cx = UiCtx::new(
            ElTheme::light(),
            ElLocale::en_us(),
            store.clone(),
            Rc::new(HeadlessHost::new()),
        );
        assert_eq!(store.current_epoch(), 0);

        let mut rt = Runtime::new(cx, tier_view, (300.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert_eq!(store.current_epoch(), 1);

        let ordered: Vec<String> = rt
            .elements()
            .into_iter()
            .filter_map(|e| e.key.filter(|k| k.starts_with("tier-")))
            .collect();
        assert_eq!(
            ordered,
            vec![
                "tier-body",
                "tier-popup-1",
                "tier-popup-2",
                "tier-modal-1",
                "tier-modal-2",
                "tier-notif",
                "tier-msg",
            ]
        );

        let hit_stack: Vec<String> = rt
            .elements_at(50.0, 50.0)
            .into_iter()
            .filter_map(|p| p.key().map(str::to_owned))
            .collect();
        assert_eq!(
            hit_stack,
            vec![
                "tier-msg",
                "tier-notif",
                "tier-modal-2",
                "tier-modal-1",
                "tier-popup-2",
                "tier-popup-1",
                "tier-body",
                "ep-app-root",
            ]
        );
    }

    #[derive(Clone)]
    struct MemoRuntimeState {
        mount_memo: bool,
        outer_deps: u32,
        inner_deps: u32,
        redraw_nonce: u32,
        outer_builds: Rc<Cell<usize>>,
        inner_builds: Rc<Cell<usize>>,
        store: WidgetStore,
        host: Rc<dyn DesktopHost>,
    }

    fn memo_test_view(s: &MemoRuntimeState, _: &mut Cx<MemoRuntimeState>) -> El {
        let mut theme = ElTheme::light();
        theme.motion = false;
        let cx = UiCtx::new(theme, ElLocale::en_us(), s.store.clone(), Rc::clone(&s.host));

        let content = if s.mount_memo {
            cx.memo("outer-memo", s.outer_deps, |sub_cx| {
                s.outer_builds.set(s.outer_builds.get() + 1);
                sub_cx.push_popup(
                    el().key("memo-popup")
                        .pin(Some(10.0), Some(10.0), None, None)
                        .size(80.0, 32.0)
                        .child(text("Popup from memo").key("memo-popup-txt")),
                );
                let inner = sub_cx
                    .with_scope("nested")
                    .memo("inner-memo", s.inner_deps, |inner_cx| {
                        s.inner_builds.set(s.inner_builds.get() + 1);
                        inner_cx.push_modal(
                            el().key("memo-modal")
                                .pin(Some(20.0), Some(50.0), None, None)
                                .size(100.0, 40.0)
                                .child(text("Modal from nested memo").key("memo-modal-txt")),
                        );
                        el().size(100.0, 30.0)
                    });
                col().gap(4.0).child(inner)
            })
        } else {
            el().key(format!("unmounted-body-{}", s.redraw_nonce))
                .size(100.0, 30.0)
        };

        ElApp::new(content).build(&cx)
    }

    #[test]
    fn memo_cache_hit_replays_overlays_and_avoids_duplicate_emit_under_verification() {
        let outer_builds = Rc::new(Cell::new(0));
        let inner_builds = Rc::new(Cell::new(0));
        let store = WidgetStore::new();
        let state = MemoRuntimeState {
            mount_memo: true,
            outer_deps: 1,
            inner_deps: 1,
            redraw_nonce: 0,
            outer_builds: Rc::clone(&outer_builds),
            inner_builds: Rc::clone(&inner_builds),
            store: store.clone(),
            host: Rc::new(HeadlessHost::new()),
        };
        let mut rt = Runtime::new(state, memo_test_view, (320.0, 240.0), Env::new(true, 1.0));
        let count_key = |rt: &Runtime<MemoRuntimeState>, k: &str| {
            rt.elements()
                .into_iter()
                .filter(|e| e.key.as_deref() == Some(k))
                .count()
        };

        rt.verify_memos(MemoVerifyMode::OFF);
        rt.frame(0.0);
        assert_eq!((outer_builds.get(), inner_builds.get()), (1, 1));
        assert!(rt.duplicate_keys().is_empty());
        assert_eq!(
            (count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")),
            (1, 1)
        );

        // Frames 2..=8 (> DEFAULT_GRACE_EPOCHS): force view re-runs with unchanged memo deps so
        // `rune::memo` hits cache and skips closures, yet `cx.memo` replays both overlays and
        // preserves nested `WidgetStore` entries across frame epochs.
        for n in 1..=7 {
            rt.update(|st, _| st.redraw_nonce = n);
            rt.frame(0.016);
            assert_eq!((outer_builds.get(), inner_builds.get()), (1, 1));
            assert_eq!(
                (count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")),
                (1, 1)
            );
        }

        // Invalidate outer only: outer rebuilds while inner hits cache and keeps `memo-modal`.
        rt.update(|st, _| st.outer_deps = 2);
        rt.frame(0.016);
        assert_eq!((outer_builds.get(), inner_builds.get()), (2, 1));
        assert_eq!(
            (count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")),
            (1, 1)
        );

        // Strict verification re-runs closure on hit: must neither miss nor double-emit overlays.
        rt.verify_memos(MemoVerifyMode::STRICT);
        rt.update(|st, _| st.redraw_nonce += 1);
        rt.frame(0.016);
        assert!(
            rt.stale_memo_reuses().is_empty(),
            "{:?}",
            rt.stale_memo_reuses()
        );
        assert!(rt.duplicate_keys().is_empty());
        assert_eq!(
            (count_key(&rt, "memo-popup"), count_key(&rt, "memo-modal")),
            (1, 1)
        );

        // Unmount memo subtree and advance past grace window -> WidgetStore reclaims cached slices.
        rt.verify_memos(MemoVerifyMode::OFF);
        rt.update(|st, _| st.mount_memo = false);
        for _ in 0..=crate::store::DEFAULT_GRACE_EPOCHS + 1 {
            rt.update(|st, _| st.redraw_nonce += 1);
            rt.frame(0.016);
        }
        assert_eq!(store.active_entry_count(), 0);
    }

    #[test]
    fn config_provider_locale_and_app_feedback_lazy_resolution() {
        let purple = hex(0x9B59B6);
        let teal = hex(0x13C2C2);
        let provider = ConfigProvider::new()
            .primary(purple)
            .density(DensityProfile::DesktopCompact)
            .locale(ElLocale::zh_cn());
        assert_eq!(
            provider.configured_locale().map(ElLocale::lang_tag),
            Some("zh-CN")
        );
        let (theme, locale) = provider.into_ctx_parts();
        assert_eq!(theme.primary.base, purple);
        assert_eq!(theme.density, DensityProfile::DesktopCompact);
        assert_eq!(locale.lang_tag(), "zh-CN");

        let dark_en = UiCtx::standalone(&ElTheme::dark().with_viewport(960.0));
        let dark_zh = ConfigProvider::new()
            .locale(ElLocale::zh_cn())
            .apply_to_ctx(&dark_en);
        assert!(dark_zh.theme().dark);
        assert_eq!(dark_zh.theme().viewport_width, 960.0);
        assert_eq!(dark_zh.locale().lang_tag(), "zh-CN");

        let inherited = ConfigProvider::from_ctx(&dark_zh)
            .primary(teal)
            .apply_to_ctx(&dark_zh);
        assert!(inherited.theme().dark);
        assert_eq!(inherited.theme().seed.color_primary, teal);
        assert_ne!(inherited.theme().primary.base, dark_zh.theme().primary.base);
        assert_eq!(inherited.locale().lang_tag(), "zh-CN");
    }

    #[test]
    fn nested_field_context_merges_and_preserves_outer_scope() {
        let root = UiCtx::standalone(&ElTheme::light());
        assert_eq!(root.field_status(), None);
        assert!(!root.field_disabled());
        assert_eq!(root.field_size(), None);

        let outer = root.with_field_context(FieldScope {
            status: Some(ValidateStatus::Warning),
            disabled: false,
            size: Some(ComponentSize::Small),
        });
        assert_eq!(outer.field_status(), Some(ValidateStatus::Warning));
        assert!(!outer.field_disabled());
        assert_eq!(outer.field_size(), Some(ComponentSize::Small));
        assert_eq!(root.field_status(), None);

        // Child overrides `status`, leaves `size` inheriting from parent, and flips `disabled` on.
        let disabled_child = outer.with_field_context(FieldScope {
            status: Some(ValidateStatus::Error),
            disabled: true,
            size: None,
        });
        assert_eq!(disabled_child.field_status(), Some(ValidateStatus::Error));
        assert!(disabled_child.field_disabled());
        assert_eq!(disabled_child.field_size(), Some(ComponentSize::Small));

        // Monotonic disabled inheritance: nested `disabled: false` cannot re-enable a disabled parent.
        let inner = disabled_child
            .with_field_context(FieldScope {
                status: None,
                disabled: false,
                size: Some(ComponentSize::Large),
            })
            .with_theme(ElTheme::dark())
            .with_locale(ElLocale::zh_cn())
            .with_scope("field");
        assert_eq!(inner.field_status(), Some(ValidateStatus::Error));
        assert!(inner.field_disabled());
        assert_eq!(inner.field_size(), Some(ComponentSize::Large));
        assert_eq!(outer.field_status(), Some(ValidateStatus::Warning));
        assert!(!outer.field_disabled());
        assert_eq!(outer.field_size(), Some(ComponentSize::Small));
    }

    #[test]
    fn window_key_is_none_by_default_and_preserved_across_derivations() {
        let root = UiCtx::standalone(&ElTheme::light());
        assert_eq!(root.window_key(), None);

        let win2 = root.with_window_key("win-2");
        assert_eq!(win2.window_key(), Some("win-2"));
        assert_eq!(root.window_key(), None);
        assert!(Rc::ptr_eq(root.overlays(), win2.overlays()));

        let derived = win2
            .with_theme(ElTheme::dark())
            .with_locale(ElLocale::zh_cn())
            .with_host(Rc::new(HeadlessHost::new()))
            .with_scope("sub")
            .with_field_context(FieldScope {
                status: Some(ValidateStatus::Success),
                disabled: false,
                size: Some(ComponentSize::Small),
            });
        assert_eq!(derived.window_key(), Some("win-2"));

        let cleared = derived.with_window_key_opt(None);
        assert_eq!(cleared.window_key(), None);
        assert_eq!(derived.window_key(), Some("win-2"));
    }

    #[test]
    fn with_rune_window_captures_chrome_state_propagates_and_clears() {
        #[derive(Default)]
        struct CaptureState {
            captured: Rc<RefCell<Option<WindowChromeState>>>,
            derived_key: Rc<RefCell<Option<String>>>,
            cleared_is_none: Rc<Cell<bool>>,
            derived_kept: Rc<Cell<bool>>,
        }

        fn capture_view(s: &CaptureState, cx: &mut Cx<CaptureState>) -> El {
            let base = UiCtx::new(
                ElTheme::dark(),
                ElLocale::en_us(),
                WidgetStore::new(),
                Rc::new(HeadlessHost::new()),
            );
            let synced = base.with_rune_window_titlebar_height(cx, 44.0);
            let derived = synced
                .with_scope("shell")
                .with_theme(ElTheme::light())
                .with_locale(ElLocale::zh_cn());
            let cleared = derived.without_window_chrome();

            *s.captured.borrow_mut() = derived.window_chrome();
            *s.derived_key.borrow_mut() = derived.window_key().map(str::to_owned);
            s.derived_kept
                .set(derived.window_chrome() == synced.window_chrome());
            s.cleared_is_none.set(cleared.window_chrome().is_none());
            el().key("root").size(100.0, 40.0)
        }

        let mut rt = Runtime::new(
            CaptureState::default(),
            capture_view,
            (640.0, 360.0),
            Env::new(true, 1.0),
        );
        rt.set_window_key(Some("workspace-main"));
        let mut insets = rune::ChromeInsets::default();
        insets.leading = 78.0;
        insets.trailing = 138.0;
        insets.height = 44.0;
        insets = insets.with_top(24.0);
        rt.set_chrome_insets(insets);
        rt.window_focus(true);
        rt.set_maximized(true);
        rt.set_full_screen(true);
        rt.set_window_manager_state(
            rune::WindowManagerState::default()
                .with_decoration_mode(rune::DecorationMode::Server)
                .with_tiled_edges(Some(rune::TiledEdges::new(true, false, false, true)))
                .with_actions(rune::WindowActions::default().with_maximize(Some(false))),
        );
        rt.invalidate();
        rt.frame(0.0);

        let got = rt
            .state
            .captured
            .borrow()
            .expect("with_rune_window must populate window_chrome");
        assert_eq!(got.insets, insets);
        assert!(got.focused);
        assert!(got.maximized);
        assert!(got.full_screen);
        assert_eq!(got.decoration_mode, rune::DecorationMode::Server);
        assert_eq!(
            got.tiled_edges,
            Some(rune::TiledEdges::new(true, false, false, true))
        );
        assert_eq!(got.window_actions.maximize, Some(false));
        assert!(got.has_native_controls());
        assert!(got.has_os_managed_frame());
        assert_eq!(
            rt.state.derived_key.borrow().as_deref(),
            Some("workspace-main")
        );
        assert!(rt.state.derived_kept.get());
        assert!(rt.state.cleared_is_none.get());
    }
}
