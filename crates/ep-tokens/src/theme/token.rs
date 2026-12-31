//! Resolved Element Plus `2.14.10` theme (`ElTheme`) and [`ConfigProvider`] builder.

use std::any::Any;
use std::rc::Rc;

use rune::{Color, Shadow, TextStyle};

use super::component_config::{
    ButtonConfig, CardConfig, ComponentConfig, DialogConfig, EmptyValuesConfig, LinkConfig,
    MessageConfig, TableConfig,
};
use super::density::DensityProfile;
use super::ext::{CustomToken, ThemeExtensions};
use super::palette::{DARK_BG_COLOR_HEX, ElColorRamp, derive_color_ramp};
use super::seed::{ComponentTokenOverrides, ElSeedToken, ThemeConfig};
use crate::breakpoint::{Breakpoint, ScreenMap, active_breakpoints};
use crate::locale::ElLocale;
use crate::types::{ComponentSize, hex, mix_overlay_color, rgba};

/// Opaque, type-erased render-empty hook slot stored on [`ElTheme`] / [`ConfigProvider`]
/// so `ep-tokens` stays free of element/context dependencies.
#[derive(Clone)]
pub struct OpaqueHook(Rc<dyn Any>);

impl std::fmt::Debug for OpaqueHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OpaqueHook(..)")
    }
}

impl OpaqueHook {
    /// Wraps a `'static` hook value in an opaque handle.
    pub fn new<T: 'static>(hook: T) -> Self {
        Self(Rc::new(hook))
    }

    /// Downcasts the wrapped hook when the concrete type matches `T`.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> {
        self.0.downcast_ref::<T>()
    }
}

/// Component-specific resolved tokens mirroring Element Plus `theme-chalk/src/common/var.scss`.
#[derive(Clone, Debug)]
pub struct ResolvedComponentTokens {
    pub button_font_weight: f32,
    pub button_border_color: Color,
    pub button_bg_color: Color,
    pub button_text_color: Color,
    pub button_disabled_text_color: Color,
    pub button_disabled_bg_color: Color,
    pub button_disabled_border_color: Color,
    pub input_bg_color: Color,
    pub input_text_color: Color,
    pub input_border_color: Color,
    pub select_option_height: f32,
    pub select_dropdown_max_height: f32,
    pub table_header_bg_color: Color,
    pub table_row_hover_bg_color: Color,
    pub card_bg_color: Color,
    pub card_padding: f32,
    pub dialog_bg_color: Color,
    pub menu_item_height: f32,
    pub header_height: f32,
    pub footer_height: f32,
    pub main_padding: f32,
    pub message_padding_vertical: f32,
    pub message_padding_horizontal: f32,
    pub notification_width: f32,
    pub notification_radius: f32,
    pub messagebox_width: f32,
}

/// Resolved Element Plus `2.14.10` design tokens ready for every component `.build(cx)`.
#[derive(Clone, Debug)]
pub struct ElTheme {
    pub dark: bool,
    pub compact: bool,
    pub density: DensityProfile,
    pub wireframe: bool,
    pub motion: bool,
    pub component_size: ComponentSize,
    pub viewport_width: f32,
    pub viewport_height: f32,
    pub seed: ElSeedToken,

    // Pure white / black
    pub color_white: Color,
    pub color_black: Color,

    // Semantic color ramps (`--el-color-<type>-*`)
    pub primary: ElColorRamp,
    pub success: ElColorRamp,
    pub warning: ElColorRamp,
    pub danger: ElColorRamp,
    pub error: ElColorRamp,
    pub info: ElColorRamp,

    // Surfaces (`--el-bg-color-*`)
    pub bg_color: Color,
    pub bg_color_page: Color,
    pub bg_color_overlay: Color,

    // Text colors (`--el-text-color-*`)
    pub text_color_primary: Color,
    pub text_color_regular: Color,
    pub text_color_secondary: Color,
    pub text_color_placeholder: Color,
    pub text_color_disabled: Color,

    // Border colors (`--el-border-color-*`)
    pub border_color: Color,
    pub border_color_light: Color,
    pub border_color_lighter: Color,
    pub border_color_extra_light: Color,
    pub border_color_dark: Color,
    pub border_color_darker: Color,
    pub border_color_hover: Color,

    // Fill colors (`--el-fill-color-*`)
    pub fill_color: Color,
    pub fill_color_light: Color,
    pub fill_color_lighter: Color,
    pub fill_color_extra_light: Color,
    pub fill_color_dark: Color,
    pub fill_color_darker: Color,
    pub fill_color_blank: Color,

    // Overlay & mask (`--el-overlay-color-*`, `--el-mask-color-*`)
    pub overlay_color: Color,
    pub overlay_color_light: Color,
    pub overlay_color_lighter: Color,
    pub mask_color: Color,
    pub mask_color_extra_light: Color,

    // Disabled defaults (`--el-disabled-*`)
    pub disabled_bg_color: Color,
    pub disabled_text_color: Color,
    pub disabled_border_color: Color,

    // Border width & radii (`--el-border-width`, `--el-border-radius-*`)
    pub border_width: f32,
    pub border_radius_base: f32,
    pub border_radius_small: f32,
    pub border_radius_round: f32,
    pub border_radius_circle: f32,

    // Typography (`--el-font-size-*`, `--el-font-weight-*`, `--el-font-line-height-primary`)
    pub font_size_extra_large: f32,
    pub font_size_large: f32,
    pub font_size_medium: f32,
    pub font_size_base: f32,
    pub font_size_small: f32,
    pub font_size_extra_small: f32,
    pub font_weight_primary: f32,
    pub font_weight_bold: f32,
    pub font_line_height_primary: f32,
    pub line_height_base: f32,
    pub line_height_sm: f32,
    pub line_height_lg: f32,

    // Component sizes (`--el-component-size-*`)
    pub control_height_xs: f32,
    pub control_height_sm: f32,
    pub control_height: f32,
    pub control_height_lg: f32,

    // Spacing
    pub padding_xs: f32,
    pub padding_sm: f32,
    pub padding: f32,
    pub padding_md: f32,
    pub padding_lg: f32,
    pub padding_xl: f32,

    // Z-index tiers (`--el-index-*`)
    pub z_index_normal: i32,
    pub z_index_top: i32,
    pub z_index_popper: i32,

    // Shadows (`--el-box-shadow-*`)
    pub box_shadow: Vec<Shadow>,
    pub box_shadow_light: Vec<Shadow>,
    pub box_shadow_lighter: Vec<Shadow>,
    pub box_shadow_dark: Vec<Shadow>,

    // Component-level resolved tokens
    pub components: ResolvedComponentTokens,

    // Global component configuration defaults (`<el-config-provider>`)
    pub component_config: ComponentConfig,

    // Open custom extension tokens
    pub extensions: ThemeExtensions,

    // ConfigProvider render-empty hook
    pub render_empty: Option<OpaqueHook>,
}

impl Default for ElTheme {
    fn default() -> Self {
        Self::light()
    }
}

impl ElTheme {
    /// Default Element Plus `2.14.10` light theme (`#409EFF`, 4px radius, 14px base font).
    pub fn light() -> Self {
        Self::from_config(&ThemeConfig::default())
    }

    /// Default Element Plus `2.14.10` dark theme (`#141414` bg, `#0A0A0A` page, `#1D1E1F` overlay).
    pub fn dark() -> Self {
        Self::from_config(&ThemeConfig {
            dark: true,
            ..ThemeConfig::default()
        })
    }

    /// Compact light theme (`control_height: 28px`, `font_size_base: 13px`).
    pub fn compact() -> Self {
        Self::from_config(&ThemeConfig {
            compact: true,
            ..ThemeConfig::default()
        })
    }

    /// Compact dark theme (`dark + compact`).
    pub fn dark_compact() -> Self {
        Self::from_config(&ThemeConfig {
            dark: true,
            compact: true,
            ..ThemeConfig::default()
        })
    }

    /// Desktop-first compact light theme (`control_height: 26px`, `font_size_base: 13px`).
    pub fn desktop_compact() -> Self {
        Self::from_config(&ThemeConfig {
            density: Some(DensityProfile::DesktopCompact),
            ..ThemeConfig::default()
        })
    }

    /// High-density IDE/workbench light theme (`control_height: 24px`, `font_size_base: 12px`).
    pub fn ide_dense() -> Self {
        Self::from_config(&ThemeConfig {
            density: Some(DensityProfile::IdeDense),
            ..ThemeConfig::default()
        })
    }

    /// Resolves a full [`ElTheme`] from a [`ThemeConfig`].
    pub fn from_config(cfg: &ThemeConfig) -> Self {
        let dark = cfg.dark;
        let density = DensityProfile::resolve(cfg.density, cfg.compact);
        let compact = density.is_compact();
        let seed = cfg.seed.clone();

        let (bg_color, bg_color_page, bg_color_overlay) = if dark {
            (
                seed.color_bg_base.unwrap_or_else(|| hex(DARK_BG_COLOR_HEX)),
                seed.color_bg_page.unwrap_or_else(|| hex(0x0A0A0A)),
                seed.color_bg_overlay.unwrap_or_else(|| hex(0x1D1E1F)),
            )
        } else {
            (
                seed.color_bg_base.unwrap_or_else(|| hex(0xFFFFFF)),
                seed.color_bg_page.unwrap_or_else(|| hex(0xF2F3F5)),
                seed.color_bg_overlay.unwrap_or_else(|| hex(0xFFFFFF)),
            )
        };

        let dark_bg_opt = Some(bg_color);
        let primary = derive_color_ramp(seed.color_primary, dark, dark_bg_opt);
        let success = derive_color_ramp(seed.color_success, dark, dark_bg_opt);
        let warning = derive_color_ramp(seed.color_warning, dark, dark_bg_opt);
        let danger = derive_color_ramp(seed.color_danger, dark, dark_bg_opt);
        let error = derive_color_ramp(seed.color_error, dark, dark_bg_opt);
        let info = derive_color_ramp(seed.color_info, dark, dark_bg_opt);

        let neutrals = derive_neutrals(dark, bg_color);
        let m = density.resolve_metrics(&seed);
        let (box_shadow, box_shadow_light, box_shadow_lighter, box_shadow_dark) =
            derive_shadows(dark);

        let ov = &cfg.components;
        let components = ResolvedComponentTokens {
            button_font_weight: ov.button_font_weight.unwrap_or(500.0),
            button_border_color: ov.button_border_color.unwrap_or(neutrals.border_color),
            button_bg_color: ov.button_bg_color.unwrap_or(neutrals.fill_color_blank),
            button_text_color: ov.button_text_color.unwrap_or(neutrals.text_color_regular),
            button_disabled_text_color: ov.button_disabled_text_color.unwrap_or(if dark {
                rgba(255, 255, 255, 0.5)
            } else {
                neutrals.text_color_placeholder
            }),
            button_disabled_bg_color: ov
                .button_disabled_bg_color
                .unwrap_or(neutrals.fill_color_blank),
            button_disabled_border_color: ov
                .button_disabled_border_color
                .unwrap_or(neutrals.border_color_light),
            input_bg_color: ov.input_bg_color.unwrap_or(neutrals.fill_color_blank),
            input_text_color: ov.input_text_color.unwrap_or(neutrals.text_color_regular),
            input_border_color: ov.input_border_color.unwrap_or(neutrals.border_color),
            select_option_height: ov.select_option_height.unwrap_or(if compact {
                (m.control_height + 2.0).round()
            } else {
                34.0
            }),
            select_dropdown_max_height: ov.select_dropdown_max_height.unwrap_or(274.0),
            table_header_bg_color: ov.table_header_bg_color.unwrap_or(neutrals.fill_color_blank),
            table_row_hover_bg_color: ov
                .table_row_hover_bg_color
                .unwrap_or(neutrals.fill_color_light),
            card_bg_color: ov.card_bg_color.unwrap_or(if dark {
                bg_color_overlay
            } else {
                neutrals.fill_color_blank
            }),
            card_padding: ov.card_padding.unwrap_or(m.padding_lg),
            dialog_bg_color: ov.dialog_bg_color.unwrap_or(bg_color_overlay),
            menu_item_height: ov.menu_item_height.unwrap_or(m.menu_item_height),
            header_height: ov.header_height.unwrap_or(m.header_height),
            footer_height: ov.footer_height.unwrap_or(m.footer_height),
            main_padding: ov.main_padding.unwrap_or(m.main_padding),
            message_padding_vertical: ov.message_padding_vertical.unwrap_or(11.0),
            message_padding_horizontal: ov.message_padding_horizontal.unwrap_or(15.0),
            notification_width: ov.notification_width.unwrap_or(330.0),
            notification_radius: ov.notification_radius.unwrap_or(if seed.wireframe {
                0.0
            } else {
                8.0
            }),
            messagebox_width: ov.messagebox_width.unwrap_or(420.0),
        };

        let mut theme = Self {
            dark,
            compact,
            density,
            wireframe: seed.wireframe,
            motion: seed.motion,
            component_size: cfg.component_size,
            viewport_width: 1280.0,
            viewport_height: 800.0,
            color_white: seed.color_white,
            color_black: seed.color_black,
            seed,
            primary,
            success,
            warning,
            danger,
            error,
            info,
            bg_color,
            bg_color_page,
            bg_color_overlay,
            text_color_primary: neutrals.text_color_primary,
            text_color_regular: neutrals.text_color_regular,
            text_color_secondary: neutrals.text_color_secondary,
            text_color_placeholder: neutrals.text_color_placeholder,
            text_color_disabled: neutrals.text_color_disabled,
            border_color: neutrals.border_color,
            border_color_light: neutrals.border_color_light,
            border_color_lighter: neutrals.border_color_lighter,
            border_color_extra_light: neutrals.border_color_extra_light,
            border_color_dark: neutrals.border_color_dark,
            border_color_darker: neutrals.border_color_darker,
            border_color_hover: neutrals.text_color_disabled,
            fill_color: neutrals.fill_color,
            fill_color_light: neutrals.fill_color_light,
            fill_color_lighter: neutrals.fill_color_lighter,
            fill_color_extra_light: neutrals.fill_color_extra_light,
            fill_color_dark: neutrals.fill_color_dark,
            fill_color_darker: neutrals.fill_color_darker,
            fill_color_blank: neutrals.fill_color_blank,
            overlay_color: rgba(0, 0, 0, 0.8),
            overlay_color_light: rgba(0, 0, 0, 0.7),
            overlay_color_lighter: rgba(0, 0, 0, 0.5),
            mask_color: if dark {
                rgba(0, 0, 0, 0.8)
            } else {
                rgba(255, 255, 255, 0.9)
            },
            mask_color_extra_light: if dark {
                rgba(0, 0, 0, 0.3)
            } else {
                rgba(255, 255, 255, 0.3)
            },
            disabled_bg_color: neutrals.fill_color_light,
            disabled_text_color: neutrals.text_color_placeholder,
            disabled_border_color: neutrals.border_color_light,
            border_width: 1.0,
            border_radius_base: m.border_radius_base,
            border_radius_small: m.border_radius_small,
            border_radius_round: m.border_radius_round,
            border_radius_circle: m.border_radius_circle,
            font_size_extra_large: m.font_size_extra_large,
            font_size_large: m.font_size_large,
            font_size_medium: m.font_size_medium,
            font_size_base: m.font_size_base,
            font_size_small: m.font_size_small,
            font_size_extra_small: m.font_size_extra_small,
            font_weight_primary: 500.0,
            font_weight_bold: 700.0,
            font_line_height_primary: 24.0,
            line_height_base: m.line_height_base,
            line_height_sm: m.line_height_sm,
            line_height_lg: m.line_height_lg,
            control_height_xs: m.control_height_xs,
            control_height_sm: m.control_height_sm,
            control_height: m.control_height,
            control_height_lg: m.control_height_lg,
            padding_xs: m.padding_xs,
            padding_sm: m.padding_sm,
            padding: m.padding,
            padding_md: m.padding_md,
            padding_lg: m.padding_lg,
            padding_xl: m.padding_xl,
            z_index_normal: 1,
            z_index_top: 1000,
            z_index_popper: 2000,
            box_shadow,
            box_shadow_light,
            box_shadow_lighter,
            box_shadow_dark,
            components,
            component_config: cfg.component_config.clone(),
            extensions: ThemeExtensions::from_registry(&cfg.extensions),
            render_empty: None,
        };
        cfg.extensions.derive_into(&mut theme);
        theme
    }

    /// Attaches live window width (`cx.window_size().0`) for responsive layouts.
    pub fn with_viewport(mut self, width: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.viewport_width = width;
        }
        self
    }

    /// Attaches live window `(width, height)` (`cx.window_size()`) for responsive layouts.
    pub fn with_viewport_size(mut self, width: f32, height: f32) -> Self {
        if width.is_finite() && width > 0.0 {
            self.viewport_width = width;
        }
        if height.is_finite() && height > 0.0 {
            self.viewport_height = height;
        }
        self
    }

    /// Active Element Plus responsive breakpoint for `self.viewport_width`.
    pub fn breakpoint(&self) -> Breakpoint {
        Breakpoint::from_width(self.viewport_width)
    }

    /// Active breakpoint flags map for `self.viewport_width`.
    pub fn screens(&self) -> ScreenMap {
        active_breakpoints(self.viewport_width)
    }

    /// Resolves control height for a [`ComponentSize`] (`Large 40 / Default 32 / Small 24` in Standard).
    pub fn size_height(&self, size: ComponentSize) -> f32 {
        match size {
            ComponentSize::Small => self.control_height_sm,
            ComponentSize::Default => self.control_height,
            ComponentSize::Large => self.control_height_lg,
        }
    }

    /// Resolves text style for a [`ComponentSize`].
    pub fn size_font(&self, size: ComponentSize) -> TextStyle {
        match size {
            ComponentSize::Small => self.font_extra_small(),
            ComponentSize::Default => self.font_base(),
            ComponentSize::Large => self.font_base(),
        }
    }

    /// Extra-small (`12px` in Standard) text style (`400` weight).
    pub fn font_extra_small(&self) -> TextStyle {
        TextStyle::new(self.font_size_extra_small, 400.0).lh(self.line_height_sm)
    }

    /// Small (`13px` in Standard) text style (`400` weight).
    pub fn font_sm(&self) -> TextStyle {
        let lh = (self.font_size_small + (self.line_height_base - self.font_size_base).max(6.0))
            .round();
        TextStyle::new(self.font_size_small, 400.0).lh(lh)
    }

    /// Base (`14px` in Standard) text style (`400` weight).
    pub fn font_base(&self) -> TextStyle {
        TextStyle::new(self.font_size_base, 400.0).lh(self.line_height_base)
    }

    /// Medium (`16px` in Standard) text style (`400` weight).
    pub fn font_md(&self) -> TextStyle {
        TextStyle::new(self.font_size_medium, 400.0).lh(self.line_height_lg)
    }

    /// Large (`18px` in Standard) text style (`400` weight).
    pub fn font_lg(&self) -> TextStyle {
        TextStyle::new(self.font_size_large, 400.0).lh((self.font_size_large + 8.0).round())
    }

    /// Extra-large (`20px` in Standard) text style (`400` weight).
    pub fn font_xl(&self) -> TextStyle {
        TextStyle::new(self.font_size_extra_large, 400.0)
            .lh((self.font_size_extra_large + 8.0).round())
    }

    /// Strong (`500` weight primary) text style at `font_size_base`.
    pub fn font_strong(&self) -> TextStyle {
        TextStyle::new(self.font_size_base, self.font_weight_primary).lh(self.line_height_base)
    }

    /// Monospace code text style (`13px` in Standard).
    pub fn font_code(&self) -> TextStyle {
        TextStyle::new((self.font_size_base - 1.0).max(11.0), 400.0)
            .lh(self.line_height_sm)
            .family(rune::tok::Family::SystemMono)
    }

    /// Tabular-numeral (`'tnum' 1`) text style at `size` px (`400` weight) for jitter-free
    /// counters, table numbers, sliders, and status bars.
    pub fn font_tabular(&self, size: f32) -> TextStyle {
        let sz = if size.is_finite() && size > 0.0 {
            size
        } else {
            self.font_size_base
        };
        let lh_pad = (self.line_height_base - self.font_size_base).max(4.0);
        TextStyle::new(sz, 400.0)
            .lh((sz + lh_pad).round())
            .features("'tnum' 1")
    }

    /// Heading typography for levels `1..=5` (`600` weight).
    pub fn heading(&self, level: u8) -> TextStyle {
        let (size, lh) = match level {
            1 => (32.0, 40.0),
            2 => (26.0, 34.0),
            3 => (22.0, 30.0),
            4 => (self.font_size_extra_large, 28.0),
            _ => (self.font_size_medium, 24.0),
        };
        TextStyle::new(size, 600.0).lh(lh)
    }

    /// Soft focus ring shadow (`2px` spread halo).
    pub fn focus_ring(&self, color: Color) -> Shadow {
        Shadow {
            spread: 2.0,
            color: color.alpha(0.20),
            ..Shadow::default()
        }
    }

    /// Returns the pre-derived `Rc<T>` from [`ThemeExtensions`] if registered, or deterministically
    /// derives `T::derive(self)` on demand without panicking.
    pub fn ext<T: CustomToken + 'static>(&self) -> Rc<T> {
        self.extensions
            .get::<T>()
            .unwrap_or_else(|| Rc::new(T::derive(self)))
    }
}

struct NeutralTokens {
    text_color_primary: Color,
    text_color_regular: Color,
    text_color_secondary: Color,
    text_color_placeholder: Color,
    text_color_disabled: Color,
    border_color: Color,
    border_color_light: Color,
    border_color_lighter: Color,
    border_color_extra_light: Color,
    border_color_dark: Color,
    border_color_darker: Color,
    fill_color: Color,
    fill_color_light: Color,
    fill_color_lighter: Color,
    fill_color_extra_light: Color,
    fill_color_dark: Color,
    fill_color_darker: Color,
    fill_color_blank: Color,
}

fn derive_neutrals(dark: bool, bg_color: Color) -> NeutralTokens {
    if dark {
        // Mirrors `.ref/element-plus/packages/theme-chalk/src/dark/var.scss`.
        let text_base = (0xF0, 0xF5, 0xFF);
        let border_base = (0xF5, 0xF8, 0xFF);
        let fill_base = (0xFA, 0xFC, 0xFF);
        NeutralTokens {
            text_color_primary: mix_overlay_color(
                rgba(text_base.0, text_base.1, text_base.2, 0.95),
                bg_color,
            ),
            text_color_regular: mix_overlay_color(
                rgba(text_base.0, text_base.1, text_base.2, 0.85),
                bg_color,
            ),
            text_color_secondary: mix_overlay_color(
                rgba(text_base.0, text_base.1, text_base.2, 0.65),
                bg_color,
            ),
            text_color_placeholder: mix_overlay_color(
                rgba(text_base.0, text_base.1, text_base.2, 0.55),
                bg_color,
            ),
            text_color_disabled: mix_overlay_color(
                rgba(text_base.0, text_base.1, text_base.2, 0.40),
                bg_color,
            ),
            border_color_darker: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.35),
                bg_color,
            ),
            border_color_dark: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.30),
                bg_color,
            ),
            border_color: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.25),
                bg_color,
            ),
            border_color_light: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.20),
                bg_color,
            ),
            border_color_lighter: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.15),
                bg_color,
            ),
            border_color_extra_light: mix_overlay_color(
                rgba(border_base.0, border_base.1, border_base.2, 0.10),
                bg_color,
            ),
            fill_color_darker: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.20),
                bg_color,
            ),
            fill_color_dark: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.16),
                bg_color,
            ),
            fill_color: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.12),
                bg_color,
            ),
            fill_color_light: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.08),
                bg_color,
            ),
            fill_color_lighter: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.04),
                bg_color,
            ),
            fill_color_extra_light: mix_overlay_color(
                rgba(fill_base.0, fill_base.1, fill_base.2, 0.02),
                bg_color,
            ),
            fill_color_blank: bg_color,
        }
    } else {
        // Mirrors `.ref/element-plus/packages/theme-chalk/src/common/var.scss`.
        NeutralTokens {
            text_color_primary: hex(0x303133),
            text_color_regular: hex(0x606266),
            text_color_secondary: hex(0x909399),
            text_color_placeholder: hex(0xA8ABB2),
            text_color_disabled: hex(0xC0C4CC),
            border_color: hex(0xDCDFE6),
            border_color_light: hex(0xE4E7ED),
            border_color_lighter: hex(0xEBEEF5),
            border_color_extra_light: hex(0xF2F6FC),
            border_color_dark: hex(0xD4D7DE),
            border_color_darker: hex(0xCDD0D6),
            fill_color: hex(0xF0F2F5),
            fill_color_light: hex(0xF5F7FA),
            fill_color_lighter: hex(0xFAFAFA),
            fill_color_extra_light: hex(0xFAFCFF),
            fill_color_dark: hex(0xEBEDF0),
            fill_color_darker: hex(0xE6E8EB),
            fill_color_blank: hex(0xFFFFFF),
        }
    }
}

fn derive_shadows(dark: bool) -> (Vec<Shadow>, Vec<Shadow>, Vec<Shadow>, Vec<Shadow>) {
    if dark {
        // Mirrors `.ref/element-plus/packages/theme-chalk/src/dark/var.scss`.
        let box_shadow = vec![
            Shadow { y: 12.0, blur: 32.0, spread: 4.0, color: rgba(0, 0, 0, 0.36), ..Shadow::default() },
            Shadow { y: 8.0, blur: 20.0, color: rgba(0, 0, 0, 0.72), ..Shadow::default() },
        ];
        let box_shadow_light = vec![
            Shadow { blur: 12.0, color: rgba(0, 0, 0, 0.72), ..Shadow::default() },
        ];
        let box_shadow_lighter = vec![
            Shadow { blur: 6.0, color: rgba(0, 0, 0, 0.72), ..Shadow::default() },
        ];
        let box_shadow_dark = vec![
            Shadow { y: 16.0, blur: 48.0, spread: 16.0, color: rgba(0, 0, 0, 0.72), ..Shadow::default() },
            Shadow { y: 12.0, blur: 32.0, color: hex(0x000000), ..Shadow::default() },
            Shadow { y: 8.0, blur: 16.0, spread: -8.0, color: hex(0x000000), ..Shadow::default() },
        ];
        (box_shadow, box_shadow_light, box_shadow_lighter, box_shadow_dark)
    } else {
        // Mirrors `.ref/element-plus/packages/theme-chalk/src/common/var.scss`.
        let box_shadow = vec![
            Shadow { y: 12.0, blur: 32.0, spread: 4.0, color: rgba(0, 0, 0, 0.04), ..Shadow::default() },
            Shadow { y: 8.0, blur: 20.0, color: rgba(0, 0, 0, 0.08), ..Shadow::default() },
        ];
        let box_shadow_light = vec![
            Shadow { blur: 12.0, color: rgba(0, 0, 0, 0.12), ..Shadow::default() },
        ];
        let box_shadow_lighter = vec![
            Shadow { blur: 6.0, color: rgba(0, 0, 0, 0.12), ..Shadow::default() },
        ];
        let box_shadow_dark = vec![
            Shadow { y: 16.0, blur: 48.0, spread: 16.0, color: rgba(0, 0, 0, 0.08), ..Shadow::default() },
            Shadow { y: 12.0, blur: 32.0, color: rgba(0, 0, 0, 0.12), ..Shadow::default() },
            Shadow { y: 8.0, blur: 16.0, spread: -8.0, color: rgba(0, 0, 0, 0.16), ..Shadow::default() },
        ];
        (box_shadow, box_shadow_light, box_shadow_lighter, box_shadow_dark)
    }
}

/// Scoped theme and locale builder mirroring Element Plus `<el-config-provider>`.
#[derive(Clone, Debug)]
pub struct ConfigProvider {
    config: ThemeConfig,
    locale: Option<ElLocale>,
    theme_overridden: bool,
    render_empty: Option<Option<OpaqueHook>>,
}

impl Default for ConfigProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigProvider {
    /// Starts a fresh `ConfigProvider` from default light tokens and no locale override.
    pub fn new() -> Self {
        Self {
            config: ThemeConfig::default(),
            locale: None,
            theme_overridden: false,
            render_empty: None,
        }
    }

    /// Inherits seed, dark/density flags, render-empty hook, and registered extension derivers.
    pub fn from_theme(theme: &ElTheme) -> Self {
        let density = match theme.density {
            DensityProfile::Standard | DensityProfile::Compact => None,
            other => Some(other),
        };
        Self {
            config: ThemeConfig {
                seed: theme.seed.clone(),
                dark: theme.dark,
                compact: theme.density == DensityProfile::Compact,
                components: ComponentTokenOverrides::default(),
                component_size: theme.component_size,
                density,
                component_config: theme.component_config.clone(),
                extensions: theme.extensions.registry().clone(),
            },
            locale: None,
            theme_overridden: true,
            render_empty: theme.render_empty.as_ref().map(|h| Some(h.clone())),
        }
    }

    /// Inherits theme configuration and `locale` without marking theme tokens overridden.
    #[doc(hidden)]
    pub fn inherit_from_theme_and_locale(theme: &ElTheme, locale: ElLocale) -> Self {
        let mut out = Self::from_theme(theme);
        out.locale = Some(locale);
        out.theme_overridden = false;
        out
    }

    /// Sets or clears the opaque `render_empty` slot while marking the theme overridden.
    #[doc(hidden)]
    pub fn with_render_empty_slot(mut self, hook: Option<OpaqueHook>) -> Self {
        self.render_empty = Some(hook);
        self.theme_overridden = true;
        self
    }

    /// Returns whether any theme token or hook was modified on this provider.
    #[doc(hidden)]
    pub fn is_theme_overridden(&self) -> bool {
        self.theme_overridden
    }

    pub fn primary(mut self, color: Color) -> Self {
        self.config.seed.color_primary = color;
        self.theme_overridden = true;
        self
    }

    pub fn success(mut self, color: Color) -> Self {
        self.config.seed.color_success = color;
        self.theme_overridden = true;
        self
    }

    pub fn warning(mut self, color: Color) -> Self {
        self.config.seed.color_warning = color;
        self.theme_overridden = true;
        self
    }

    pub fn danger(mut self, color: Color) -> Self {
        self.config.seed.color_danger = color;
        self.config.seed.color_error = color;
        self.theme_overridden = true;
        self
    }

    pub fn error(mut self, color: Color) -> Self {
        self.config.seed.color_error = color;
        self.config.seed.color_danger = color;
        self.theme_overridden = true;
        self
    }

    pub fn info(mut self, color: Color) -> Self {
        self.config.seed.color_info = color;
        self.theme_overridden = true;
        self
    }

    pub fn bg_color(mut self, color: Color) -> Self {
        self.config.seed.color_bg_base = Some(color);
        self.theme_overridden = true;
        self
    }

    pub fn bg_color_page(mut self, color: Color) -> Self {
        self.config.seed.color_bg_page = Some(color);
        self.theme_overridden = true;
        self
    }

    pub fn bg_color_overlay(mut self, color: Color) -> Self {
        self.config.seed.color_bg_overlay = Some(color);
        self.theme_overridden = true;
        self
    }

    pub fn motion(mut self, motion: bool) -> Self {
        self.config.seed.motion = motion;
        self.theme_overridden = true;
        self
    }

    pub fn dark(mut self, dark: bool) -> Self {
        self.config.dark = dark;
        self.theme_overridden = true;
        self
    }

    pub fn compact(mut self, compact: bool) -> Self {
        self.config.compact = compact;
        if !compact && self.config.density == Some(DensityProfile::Compact) {
            self.config.density = None;
        }
        self.theme_overridden = true;
        self
    }

    /// Selects a multi-tier [`DensityProfile`] (takes precedence over `compact`).
    pub fn density(mut self, density: DensityProfile) -> Self {
        self.config.density = Some(density);
        self.theme_overridden = true;
        self
    }

    /// Sets the locale pack (`ElLocale::en_us()`, `ElLocale::zh_cn()`, or custom pack).
    pub fn locale(mut self, locale: ElLocale) -> Self {
        self.locale = Some(locale);
        self
    }

    /// Registers a [`CustomToken`] deriver to be pre-computed when resolving the theme.
    pub fn register_token<T: CustomToken + 'static>(mut self) -> Self {
        self.config.extensions.register::<T>();
        self.theme_overridden = true;
        self
    }

    /// Mutable variant of [`ConfigProvider::register_token`].
    pub fn register_token_mut<T: CustomToken + 'static>(&mut self) -> &mut Self {
        self.config.extensions.register::<T>();
        self.theme_overridden = true;
        self
    }

    pub fn border_radius(mut self, radius: f32) -> Self {
        self.config.seed.border_radius_base = radius;
        self.theme_overridden = true;
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.config.seed.font_size = font_size;
        self.theme_overridden = true;
        self
    }

    pub fn control_height(mut self, height: f32) -> Self {
        self.config.seed.control_height = height;
        self.theme_overridden = true;
        self
    }

    pub fn wireframe(mut self, wireframe: bool) -> Self {
        self.config.seed.wireframe = wireframe;
        self.theme_overridden = true;
        self
    }

    pub fn component_size(mut self, size: ComponentSize) -> Self {
        self.config.component_size = size;
        self.theme_overridden = true;
        self
    }

    pub fn components(mut self, f: impl FnOnce(&mut ComponentTokenOverrides)) -> Self {
        f(&mut self.config.components);
        self.theme_overridden = true;
        self
    }

    /// Merges global `<el-button>` defaults into `component_config`.
    pub fn button_config(mut self, config: ButtonConfig) -> Self {
        self.config.component_config.button.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global `<el-card>` defaults into `component_config`.
    pub fn card_config(mut self, config: CardConfig) -> Self {
        self.config.component_config.card.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global `<el-dialog>` defaults into `component_config`.
    pub fn dialog_config(mut self, config: DialogConfig) -> Self {
        self.config.component_config.dialog.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global `<el-link>` defaults into `component_config`.
    pub fn link_config(mut self, config: LinkConfig) -> Self {
        self.config.component_config.link.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global `Message` defaults into `component_config`.
    pub fn message_config(mut self, config: MessageConfig) -> Self {
        self.config.component_config.message.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global `<el-table>` defaults into `component_config`.
    pub fn table_config(mut self, config: TableConfig) -> Self {
        self.config.component_config.table.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Merges global empty-value semantics into `component_config`.
    pub fn empty_values_config(mut self, config: EmptyValuesConfig) -> Self {
        self.config.component_config.empty_values.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Overrides global `emptyValues` on `component_config`.
    pub fn empty_values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.config.component_config.empty_values.empty_values =
            Some(values.into_iter().map(Into::into).collect());
        self.theme_overridden = true;
        self
    }

    /// Overrides global `valueOnClear` on `component_config`.
    pub fn value_on_clear(mut self, value: Option<impl Into<String>>) -> Self {
        self.config.component_config.empty_values.value_on_clear = Some(value.map(Into::into));
        self.theme_overridden = true;
        self
    }

    /// Merges an aggregated [`ComponentConfig`] bundle into `component_config`.
    pub fn component_config(mut self, config: ComponentConfig) -> Self {
        self.config.component_config.merge_from(&config);
        self.theme_overridden = true;
        self
    }

    /// Resolves the configured [`ElTheme`].
    pub fn resolve(&self) -> ElTheme {
        let mut theme = ElTheme::from_config(&self.config);
        if let Some(ref hook_opt) = self.render_empty {
            theme.render_empty = hook_opt.clone();
        }
        theme
    }

    /// Returns the configured locale override if one was set on this provider.
    pub fn configured_locale(&self) -> Option<&ElLocale> {
        self.locale.as_ref()
    }

    /// Resolves the configured [`ElLocale`], defaulting to [`ElLocale::en_us`].
    pub fn resolve_locale(&self) -> ElLocale {
        self.locale.clone().unwrap_or_default()
    }

    /// Resolves both theme tokens and locale pack as owned parts.
    pub fn into_ctx_parts(&self) -> (ElTheme, ElLocale) {
        (self.resolve(), self.resolve_locale())
    }

    /// Runs `build(&scoped_theme)` with the resolved theme.
    pub fn render<T>(&self, build: impl FnOnce(&ElTheme) -> T) -> T {
        let theme = self.resolve();
        build(&theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::to_hex;

    #[test]
    fn default_light_tokens_match_element_plus_2_14_10() {
        let light = ElTheme::light();
        assert!(!light.dark);
        assert_eq!(to_hex(light.primary.base), "#409EFF");
        assert_eq!(to_hex(light.primary.light_3), "#79BBFF");
        assert_eq!(to_hex(light.primary.light_5), "#A0CFFF");
        assert_eq!(to_hex(light.primary.light_7), "#C6E2FF");
        assert_eq!(to_hex(light.primary.light_8), "#D9ECFF");
        assert_eq!(to_hex(light.primary.light_9), "#ECF5FF");
        assert_eq!(to_hex(light.primary.dark_2), "#337ECC");

        assert_eq!(to_hex(light.success.base), "#67C23A");
        assert_eq!(to_hex(light.warning.base), "#E6A23C");
        assert_eq!(to_hex(light.danger.base), "#F56C6C");
        assert_eq!(to_hex(light.error.base), "#F56C6C");
        assert_eq!(to_hex(light.info.base), "#909399");

        assert_eq!(to_hex(light.bg_color), "#FFFFFF");
        assert_eq!(to_hex(light.bg_color_page), "#F2F3F5");
        assert_eq!(to_hex(light.bg_color_overlay), "#FFFFFF");

        assert_eq!(to_hex(light.text_color_primary), "#303133");
        assert_eq!(to_hex(light.text_color_regular), "#606266");
        assert_eq!(to_hex(light.text_color_secondary), "#909399");
        assert_eq!(to_hex(light.text_color_placeholder), "#A8ABB2");
        assert_eq!(to_hex(light.text_color_disabled), "#C0C4CC");

        assert_eq!(to_hex(light.border_color), "#DCDFE6");
        assert_eq!(to_hex(light.border_color_light), "#E4E7ED");
        assert_eq!(to_hex(light.border_color_lighter), "#EBEEF5");
        assert_eq!(to_hex(light.border_color_extra_light), "#F2F6FC");
        assert_eq!(to_hex(light.border_color_dark), "#D4D7DE");
        assert_eq!(to_hex(light.border_color_darker), "#CDD0D6");

        assert_eq!(to_hex(light.fill_color), "#F0F2F5");
        assert_eq!(to_hex(light.fill_color_light), "#F5F7FA");
        assert_eq!(to_hex(light.fill_color_lighter), "#FAFAFA");
        assert_eq!(to_hex(light.fill_color_extra_light), "#FAFCFF");
        assert_eq!(to_hex(light.fill_color_dark), "#EBEDF0");
        assert_eq!(to_hex(light.fill_color_darker), "#E6E8EB");
        assert_eq!(to_hex(light.fill_color_blank), "#FFFFFF");

        assert_eq!(light.border_radius_base, 4.0);
        assert_eq!(light.border_radius_small, 2.0);
        assert_eq!(light.border_radius_round, 20.0);
        assert_eq!(light.border_radius_circle, 9999.0);

        assert_eq!(light.control_height_lg, 40.0);
        assert_eq!(light.control_height, 32.0);
        assert_eq!(light.control_height_sm, 24.0);

        assert_eq!(
            (
                light.font_size_extra_large,
                light.font_size_large,
                light.font_size_medium,
                light.font_size_base,
                light.font_size_small,
                light.font_size_extra_small,
            ),
            (20.0, 18.0, 16.0, 14.0, 13.0, 12.0)
        );
        assert_eq!(light.box_shadow.len(), 2);
        assert_eq!(light.box_shadow_light.len(), 1);
        assert_eq!(light.box_shadow_lighter.len(), 1);
        assert_eq!(light.box_shadow_dark.len(), 3);
    }

    #[test]
    fn default_dark_tokens_flatten_overlays_against_141414() {
        let dark = ElTheme::dark();
        assert!(dark.dark);
        assert_eq!(to_hex(dark.bg_color), "#141414");
        assert_eq!(to_hex(dark.bg_color_page), "#0A0A0A");
        assert_eq!(to_hex(dark.bg_color_overlay), "#1D1E1F");
        assert_eq!(to_hex(dark.fill_color_blank), "#141414");

        // Primary mixes toward #141414 in dark mode and #FFFFFF for dark-2
        assert_eq!(to_hex(dark.primary.light_3), "#3375B9");
        assert_eq!(to_hex(dark.primary.light_5), "#2A598A");
        assert_eq!(to_hex(dark.primary.light_9), "#18222C");
        assert_eq!(to_hex(dark.primary.dark_2), "#66B1FF");

        // Neutral overlay flattening matches mix_overlay_color(rgba(base, alpha), #141414)
        let expected_text_primary = mix_overlay_color(rgba(0xF0, 0xF5, 0xFF, 0.95), hex(0x141414));
        let expected_border = mix_overlay_color(rgba(0xF5, 0xF8, 0xFF, 0.25), hex(0x141414));
        let expected_fill = mix_overlay_color(rgba(0xFA, 0xFC, 0xFF, 0.12), hex(0x141414));
        assert_eq!(to_hex(dark.text_color_primary), to_hex(expected_text_primary));
        assert_eq!(to_hex(dark.border_color), to_hex(expected_border));
        assert_eq!(to_hex(dark.fill_color), to_hex(expected_fill));

        assert_eq!(dark.box_shadow.len(), 2);
        assert_eq!(dark.box_shadow_light.len(), 1);
        assert_eq!(dark.box_shadow_lighter.len(), 1);
        assert_eq!(dark.box_shadow_dark.len(), 3);
    }

    #[test]
    fn helpers_font_tabular_viewport_and_config_provider() {
        let theme = ElTheme::light().with_viewport(640.0);
        assert_eq!(theme.breakpoint(), Breakpoint::Xs);
        assert!(theme.screens().xs);
        assert!(!theme.screens().sm);

        let wide = theme.with_viewport(1280.0);
        assert_eq!(wide.breakpoint(), Breakpoint::Lg);
        assert!(wide.screens().lg);

        let tab = wide.font_tabular(14.0);
        assert_eq!(tab.size, 14.0);
        assert_eq!(tab.features, "'tnum' 1");

        let custom = ConfigProvider::new()
            .primary(hex(0x67C23A))
            .dark(true)
            .density(DensityProfile::IdeDense)
            .locale(ElLocale::zh_cn())
            .components(|c| {
                c.table_header_bg_color = Some(hex(0x262626));
            })
            .resolve();
        assert!(custom.dark && custom.compact);
        assert_eq!(custom.control_height, 24.0);
        assert_eq!(to_hex(custom.primary.base), "#67C23A");
        assert_eq!(to_hex(custom.components.table_header_bg_color), "#262626");
    }

    #[test]
    fn from_theme_preserves_and_merges_component_config() {
        use super::super::component_config::{CardShadowConfig, LinkTypeConfig};

        let base = ConfigProvider::new()
            .button_config(ButtonConfig::new().auto_insert_space(true).plain(true))
            .card_config(CardConfig::new().shadow(CardShadowConfig::Hover))
            .dialog_config(DialogConfig::new().draggable(true).transition("dialog-bounce"))
            .link_config(LinkConfig::new().link_type(LinkTypeConfig::Success))
            .message_config(MessageConfig::new().max(3).plain(true))
            .table_config(TableConfig::new().show_overflow_tooltip(true))
            .empty_values(["", "N/A"])
            .value_on_clear(Some("fallback"))
            .resolve();

        let nested = ConfigProvider::from_theme(&base)
            .dark(true)
            .button_config(ButtonConfig::new().round(true))
            .value_on_clear(None::<&str>)
            .resolve();

        assert!(nested.dark);
        let cfg = &nested.component_config;
        assert_eq!(cfg.button.auto_insert_space, Some(true));
        assert_eq!(cfg.button.plain, Some(true));
        assert_eq!(cfg.button.round, Some(true));
        assert_eq!(cfg.card.shadow, Some(CardShadowConfig::Hover));
        assert_eq!(cfg.dialog.draggable, Some(true));
        assert_eq!(cfg.dialog.transition.as_deref(), Some("dialog-bounce"));
        assert_eq!(cfg.link.type_name, Some(LinkTypeConfig::Success));
        assert_eq!(cfg.message.max, Some(3));
        assert_eq!(cfg.message.plain, Some(true));
        assert_eq!(cfg.table.show_overflow_tooltip, Some(true));
        assert_eq!(
            cfg.empty_values.empty_values,
            Some(vec![String::from(""), String::from("N/A")])
        );
        assert_eq!(cfg.empty_values.value_on_clear, Some(None));
    }
}
