//! `element-plus-rune`: Native GPU-rendered Element Plus 2.14.10 component library for Rune.

#![forbid(unsafe_code)]

pub mod app_root {
    //! `ElApp` and root window/font configuration re-exports.

    pub use ep_primitives::app_root::{
        ElApp, configure_cx, default_font_families, default_font_smoothing,
    };
}

#[cfg(feature = "basic")]
pub use ep_widgets::basic;
#[cfg(feature = "configuration")]
pub use ep_widgets::configuration;
#[cfg(feature = "data")]
pub use ep_widgets::data;
#[cfg(feature = "feedback")]
pub use ep_widgets::feedback;
#[cfg(feature = "form")]
pub use ep_widgets::form;
/// Unified icon namespace combining core Element Plus icons and, when `full-icons` is enabled,
/// the full synced 293-icon catalog from `@element-plus/icons-vue` v2.3.2.
pub mod icons {
    #[cfg(not(feature = "__widgets"))]
    pub use ep_primitives::icons::*;
    #[cfg(feature = "__widgets")]
    pub use ep_widgets::icons::*;
}
#[cfg(feature = "navigation")]
pub use ep_widgets::navigation;
#[cfg(feature = "others")]
pub use ep_widgets::others;

pub use ep_primitives::{
    circular_arc, context, core_icons, dnd, drawer, host, ime, motion, overlay, primitives, store,
    wave,
};
#[cfg(any(test, feature = "testing"))]
pub use ep_primitives::testing;
pub use ep_tokens::{breakpoint, calendar, locale, types};

pub mod theme {
    //! Element Plus 2.14.10 design tokens and context/element extension traits (`ElThemeExt`,
    //! `ConfigProviderCtxExt`, `RenderEmptyHook`).

    pub use ep_primitives::theme_ext::{ConfigProviderCtxExt, ElThemeExt, RenderEmptyHook};
    pub use ep_tokens::theme::*;
}

pub mod prelude;

pub use app_root::{ElApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "basic")]
pub use basic::*;
#[cfg(feature = "configuration")]
pub use configuration::*;
pub use context::{FieldScope, UiCtx, WindowChromeState};
#[cfg(feature = "data")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use data::*;
pub use dnd::*;
pub use drawer::DrawerPlacement;
pub use ep_tokens::{Breakpoint, CalendarDate, ScreenMap, TimeValue, active_breakpoints};
#[cfg(feature = "feedback")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use feedback::*;
#[cfg(feature = "form")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use form::*;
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
pub use locale::{CustomLocale, ElLocale, LocaleExtensions, is_zh_cn_tag};
pub use motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
#[cfg(feature = "navigation")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use navigation::*;
#[cfg(feature = "others")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use others::*;
pub use overlay::{OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
pub use primitives::*;
pub use store::WidgetStore;
pub use theme::{
    ComponentTokenOverrides, ConfigProvider, ConfigProviderCtxExt, CustomToken, DensityMetrics,
    DensityProfile, ElColorRamp, ElSeedToken, ElTheme, ElThemeExt, OpaqueHook, RenderEmptyHook,
    ResolvedComponentTokens, ThemeConfig, ThemeExtensionRegistry, ThemeExtensions,
};
pub use types::{
    ComponentSize, Effect, Placement, SRGB_U8_TO_LINEAR, ValidateStatus, Variant, alpha_over,
    contrast_ratio, ep_color_mix_level, hex, hsv_to_rgb, linear_to_srgb, mix, mix_overlay_color,
    parse_hex, relative_luminance, rgb_to_hsv, rgba, srgb_to_linear, to_hex,
};

/// Returns all custom WGSL [`rune::ShaderSpec`]s used across `ep-primitives` and enabled
/// `ep-widgets` features, deduplicated by `content_hash()`.
pub fn builtin_shaders() -> Vec<rune::ShaderSpec> {
    #[cfg_attr(not(feature = "__widgets"), allow(unused_mut))]
    let mut out = ep_primitives::builtin_shaders();
    #[cfg(feature = "__widgets")]
    for spec in ep_widgets::builtin_shaders() {
        if !out
            .iter()
            .any(|s: &rune::ShaderSpec| s.content_hash() == spec.content_hash())
        {
            out.push(spec);
        }
    }
    out
}
