//! `ep-tokens`: Pure-Rust Element Plus 2.14.10 design tokens, color-mix palette engine,
//! density profiles, i18n locales, responsive breakpoints, and calendar/time value math.

#![forbid(unsafe_code)]

pub mod breakpoint;
pub mod calendar;
pub mod locale;
pub mod prelude;
pub mod theme;
pub mod types;

pub use breakpoint::{Breakpoint, ScreenMap, active_breakpoints};
pub use calendar::{CalendarDate, TimeValue};
pub use locale::{CustomLocale, ElLocale, LocaleExtensions, is_zh_cn_tag};
pub use theme::{
    ComponentTokenOverrides, ConfigProvider, CustomToken, DensityMetrics, DensityProfile,
    ElColorRamp, ElSeedToken, ElTheme, OpaqueHook, ResolvedComponentTokens, ThemeConfig,
    ThemeExtensionRegistry, ThemeExtensions,
};
pub use types::{
    ComponentSize, Effect, Placement, SRGB_U8_TO_LINEAR, ValidateStatus, Variant, alpha_over,
    contrast_ratio, ep_color_mix_level, hex, hsv_to_rgb, linear_to_srgb, mix, mix_overlay_color,
    parse_hex, relative_luminance, rgb_to_hsv, rgba, srgb_to_linear, to_hex,
};
