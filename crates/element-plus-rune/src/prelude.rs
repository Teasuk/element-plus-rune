//! Convenience prelude for `element-plus-rune`.

pub use crate::app_root::{ElApp, configure_cx, default_font_families, default_font_smoothing};
#[cfg(feature = "basic")]
pub use crate::basic::*;
#[cfg(feature = "configuration")]
pub use crate::configuration::*;
pub use crate::context::{FieldScope, UiCtx, WindowChromeState};
#[cfg(feature = "data")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use crate::data::*;
pub use crate::dnd::*;
pub use crate::drawer::DrawerPlacement;
#[cfg(feature = "feedback")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use crate::feedback::*;
#[cfg(feature = "form")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use crate::form::*;
#[cfg(feature = "native-host")]
pub use crate::host::native::{NativeHost, RuneNativeHost};
pub use crate::host::{
    ClipboardData, ClipboardProvider, DesktopHost, FileDialogOptions, FileDialogProvider,
    FileDropHooks, FileFilter, HeadlessHost, HostState, NoopHost, WindowAction,
    WindowControlProvider,
};
pub use crate::icons::{self, DEFAULT_STROKE_WIDTH, ElIcon, IconSizePreset};
pub use crate::ime::{
    ImeCommitFn, TextEditPool, active_app_ime_preedit, clear_app_ime_preedit, handle_ime,
    is_app_ime_focused, mirror_slot_edit, mirror_slot_text, read_slot_text, set_app_ime_focus,
    sync_app_ime_target, write_slot_edit, write_slot_text,
};
pub use crate::locale::{CustomLocale, ElLocale, LocaleExtensions, is_zh_cn_tag};
pub use crate::motion::{SLIDE_DURATION, SLIDE_EASING, slide_anim};
#[cfg(feature = "navigation")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use crate::navigation::*;
#[cfg(feature = "others")]
#[allow(unused_imports)] // Empty until Waves 1–5
pub use crate::others::*;
pub use crate::overlay::{OverlayCollector, OverlayLayer, OverlaySink, OverlaySlice, OverlayTier};
pub use crate::primitives::*;
pub use crate::store::WidgetStore;
pub use crate::theme::{
    ConfigProvider, ConfigProviderCtxExt, CustomToken, DensityProfile, ElColorRamp, ElSeedToken,
    ElTheme, ElThemeExt, RenderEmptyHook, ThemeConfig, ThemeExtensions,
};
pub use crate::types::{
    ComponentSize, Effect, Placement, ValidateStatus, Variant, alpha_over, ep_color_mix_level, hex,
    mix, mix_overlay_color, rgba,
};
pub use crate::{Breakpoint, CalendarDate, ScreenMap, TimeValue, active_breakpoints};
