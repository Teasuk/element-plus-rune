//! `ep-primitives`: Core Rune UI context, 4-tier overlay collector, frame-GC `WidgetStore`,
//! pure-Rust `DesktopHost`, motion & wave primitives, IME helpers, DnD kit, core icon
//! primitives, reusable UI primitives, and headless testing harness for `element-plus-rune`.

#![forbid(unsafe_code)]

pub use ep_tokens::{breakpoint, calendar, locale, theme, types};

pub mod app_root;
pub mod circular_arc;
pub mod context;
pub mod core_icons;
pub mod dnd;
pub mod drawer;
pub mod host;
pub mod icons;
pub mod ime;
pub mod motion;
pub mod overlay;
pub mod prelude;
pub mod primitives;
pub mod store;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod theme_ext;
pub mod wave;

pub use app_root::{ElApp, configure_cx, default_font_families, default_font_smoothing};
pub use context::{FieldScope, UiCtx, WindowChromeState};
pub use dnd::*;
pub use drawer::DrawerPlacement;
pub use ep_tokens::{
    Breakpoint, CalendarDate, ComponentSize, ComponentTokenOverrides, ConfigProvider, CustomLocale,
    CustomToken, DensityMetrics, DensityProfile, Effect, ElColorRamp, ElLocale, ElSeedToken,
    ElTheme, LocaleExtensions, OpaqueHook, Placement, ResolvedComponentTokens, SRGB_U8_TO_LINEAR,
    ScreenMap, ThemeConfig, ThemeExtensionRegistry, ThemeExtensions, TimeValue, ValidateStatus,
    Variant, active_breakpoints, alpha_over, contrast_ratio, ep_color_mix_level, hex, hsv_to_rgb,
    is_zh_cn_tag, linear_to_srgb, mix, mix_overlay_color, parse_hex, relative_luminance,
    rgb_to_hsv, rgba, srgb_to_linear, to_hex,
};
#[cfg(feature = "native-host")]
pub use host::native::{NativeHost, RuneNativeHost};
pub use host::{
    ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
    FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
    WindowControlProvider,
};
pub use icons::{DEFAULT_STROKE_WIDTH, ElIcon, IconSizePreset};
pub use ime::{
    ImeCommitFn, TextEditPool, TextEditPoolSnap, TextEditSlotState, active_app_ime_preedit,
    clear_app_ime_preedit, handle_ime, is_app_ime_focused, mirror_slot_edit, mirror_slot_text,
    read_slot_state, read_slot_text, set_app_ime_focus, sweep_stale_app_ime, sync_app_ime_target,
    touch_text_slot_alive, write_slot_edit, write_slot_text,
};
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
pub use overlay::{OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
pub use primitives::*;
pub use store::WidgetStore;
pub use theme_ext::{ConfigProviderCtxExt, ElThemeExt, RenderEmptyHook};

pub(crate) fn builtin_shaders_slice() -> &'static [rune::ShaderSpec] {
    static SPECS: std::sync::OnceLock<Vec<rune::ShaderSpec>> = std::sync::OnceLock::new();
    SPECS.get_or_init(|| {
        let mut out = Vec::with_capacity(3);
        for spec in [
            circular_arc::shader_spec(),
            primitives::popup_arrow::shader_spec(),
            primitives::popup_surface::shader_spec(),
        ] {
            if !out
                .iter()
                .any(|s: &rune::ShaderSpec| s.content_hash() == spec.content_hash())
            {
                out.push(spec);
            }
        }
        out
    })
}

/// Returns all custom WGSL [`rune::ShaderSpec`]s used by `ep-primitives`, deduplicated by
/// `content_hash()` for `rune::App::prewarm_shaders(...)`.
pub fn builtin_shaders() -> Vec<rune::ShaderSpec> {
    builtin_shaders_slice().to_vec()
}
