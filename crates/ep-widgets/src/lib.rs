//! `ep-widgets`: Official Element Plus 2.14.10 interactive components and synced SVG icon
//! catalog built on `ep-tokens` and `ep-primitives`, with acyclic category Cargo feature gating.

#![forbid(unsafe_code)]

pub use ep_primitives::{
    circular_arc, context, core_icons, drawer, host, ime, motion, overlay, primitives, store, wave,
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

pub mod app_root {
    //! `ElApp` and root window/font configuration re-exports.

    pub use ep_primitives::app_root::{
        ElApp, configure_cx, default_font_families, default_font_smoothing,
    };
}

#[cfg(feature = "basic")]
pub mod basic;
#[cfg(feature = "configuration")]
pub mod configuration;
#[cfg(feature = "data")]
pub mod data;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "form")]
pub mod form;
pub mod icons;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "others")]
pub mod others;

pub use app_root::{ElApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "basic")]
pub use basic::*;
#[cfg(feature = "configuration")]
pub use configuration::*;
pub use context::{FieldScope, UiCtx, WindowChromeState};
#[cfg(feature = "data")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use data::*;
#[cfg(feature = "feedback")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use feedback::*;
#[cfg(feature = "form")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use form::*;
pub use host::{
    ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
    FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
    WindowControlProvider,
};
pub use icons::{DEFAULT_STROKE_WIDTH, ElIcon, IconSizePreset};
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

/// Returns all custom WGSL [`rune::ShaderSpec`]s used by `ep-primitives` and the enabled
/// `ep-widgets` feature set, deduplicated by `content_hash()`.
pub fn builtin_shaders() -> Vec<rune::ShaderSpec> {
    ep_primitives::builtin_shaders()
}

pub mod prelude {
    //! Convenience prelude for `ep-widgets`.

    pub use crate::app_root::{ElApp, configure_cx, default_font_families, default_font_smoothing};
    #[cfg(feature = "basic")]
    pub use crate::basic::*;
    #[cfg(feature = "configuration")]
    pub use crate::configuration::*;
    pub use crate::context::{FieldScope, UiCtx, WindowChromeState};
    #[cfg(feature = "data")]
    #[allow(unused_imports)] // Empty until Waves 1–5
    pub use crate::data::*;
    #[cfg(feature = "feedback")]
    #[allow(unused_imports)] // Empty until Waves 1–5
    pub use crate::feedback::*;
    #[cfg(feature = "form")]
    #[allow(unused_imports)] // Empty until Waves 1–5
    pub use crate::form::*;
    pub use crate::host::{
        ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
        FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
        WindowControlProvider,
    };
    pub use crate::icons::{self, DEFAULT_STROKE_WIDTH, ElIcon, IconSizePreset};
    pub use crate::locale::{CustomLocale, ElLocale, LocaleExtensions, is_zh_cn_tag};
    pub use crate::motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
    #[cfg(feature = "navigation")]
    #[allow(unused_imports)] // Empty until Waves 1–5
    pub use crate::navigation::*;
    #[cfg(feature = "others")]
    #[allow(unused_imports)] // Empty until Waves 1–5
    pub use crate::others::*;
    pub use crate::overlay::{
        OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier,
    };
    pub use crate::primitives::*;
    pub use crate::store::WidgetStore;
    pub use crate::theme::{
        ConfigProvider, ConfigProviderCtxExt, CustomToken, DensityProfile, ElColorRamp,
        ElSeedToken, ElTheme, ElThemeExt, RenderEmptyHook, ThemeConfig, ThemeExtensions,
    };
    pub use crate::types::{
        ComponentSize, Effect, Placement, ValidateStatus, Variant, alpha_over, ep_color_mix_level,
        hex, mix, mix_overlay_color, rgba,
    };
}
