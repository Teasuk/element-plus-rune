//! Element Plus `2.14.10` seed tokens, component overrides, and theme configuration.

use rune::Color;

use super::component_config::ComponentConfig;
use super::density::DensityProfile;
use super::ext::{CustomToken, ThemeExtensionRegistry};
use crate::types::{ComponentSize, hex};

/// Top-level design seeds matching Element Plus `theme-chalk/src/common/var.scss`.
#[derive(Clone, Debug, PartialEq)]
pub struct ElSeedToken {
    pub color_primary: Color,
    pub color_success: Color,
    pub color_warning: Color,
    pub color_danger: Color,
    pub color_error: Color,
    pub color_info: Color,
    pub color_white: Color,
    pub color_black: Color,
    pub color_bg_base: Option<Color>,
    pub color_bg_page: Option<Color>,
    pub color_bg_overlay: Option<Color>,
    pub font_size: f32,
    pub border_radius_base: f32,
    pub border_radius_small: f32,
    pub border_radius_round: f32,
    pub control_height: f32,
    pub wireframe: bool,
    pub motion: bool,
}

impl Default for ElSeedToken {
    fn default() -> Self {
        Self {
            color_primary: hex(0x409EFF),
            color_success: hex(0x67C23A),
            color_warning: hex(0xE6A23C),
            color_danger: hex(0xF56C6C),
            color_error: hex(0xF56C6C),
            color_info: hex(0x909399),
            color_white: hex(0xFFFFFF),
            color_black: hex(0x000000),
            color_bg_base: None,
            color_bg_page: None,
            color_bg_overlay: None,
            font_size: 14.0,
            border_radius_base: 4.0,
            border_radius_small: 2.0,
            border_radius_round: 20.0,
            control_height: 32.0,
            wireframe: false,
            motion: true,
        }
    }
}

/// Optional per-component token overrides mirroring Element Plus CSS variables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentTokenOverrides {
    pub button_font_weight: Option<f32>,
    pub button_border_color: Option<Color>,
    pub button_bg_color: Option<Color>,
    pub button_text_color: Option<Color>,
    pub button_disabled_text_color: Option<Color>,
    pub button_disabled_bg_color: Option<Color>,
    pub button_disabled_border_color: Option<Color>,
    pub input_bg_color: Option<Color>,
    pub input_text_color: Option<Color>,
    pub input_border_color: Option<Color>,
    pub select_option_height: Option<f32>,
    pub select_dropdown_max_height: Option<f32>,
    pub table_header_bg_color: Option<Color>,
    pub table_row_hover_bg_color: Option<Color>,
    pub card_bg_color: Option<Color>,
    pub card_padding: Option<f32>,
    pub dialog_bg_color: Option<Color>,
    pub menu_item_height: Option<f32>,
    pub header_height: Option<f32>,
    pub footer_height: Option<f32>,
    pub main_padding: Option<f32>,
    pub message_padding_vertical: Option<f32>,
    pub message_padding_horizontal: Option<f32>,
    pub notification_width: Option<f32>,
    pub notification_radius: Option<f32>,
    pub messagebox_width: Option<f32>,
}

/// Full theme configuration input consumed by [`ConfigProvider`](super::ConfigProvider) or
/// [`ElTheme::from_config`](super::ElTheme::from_config).
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeConfig {
    pub seed: ElSeedToken,
    pub dark: bool,
    pub compact: bool,
    pub components: ComponentTokenOverrides,
    pub component_size: ComponentSize,
    pub density: Option<DensityProfile>,
    pub component_config: ComponentConfig,
    pub extensions: ThemeExtensionRegistry,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            seed: ElSeedToken::default(),
            dark: false,
            compact: false,
            components: ComponentTokenOverrides::default(),
            component_size: ComponentSize::Default,
            density: None,
            component_config: ComponentConfig::default(),
            extensions: ThemeExtensionRegistry::default(),
        }
    }
}

impl ThemeConfig {
    /// Registers a [`CustomToken`] deriver on this theme configuration.
    pub fn register_token<T: CustomToken + 'static>(mut self) -> Self {
        self.extensions.register::<T>();
        self
    }

    /// Mutable variant of [`ThemeConfig::register_token`].
    pub fn register_token_mut<T: CustomToken + 'static>(&mut self) -> &mut Self {
        self.extensions.register::<T>();
        self
    }

    /// Sets an explicit [`DensityProfile`] on this theme configuration.
    pub fn with_density(mut self, density: DensityProfile) -> Self {
        self.density = Some(density);
        self
    }

    /// Enables or disables dark mode on this theme configuration.
    pub fn with_dark(mut self, dark: bool) -> Self {
        self.dark = dark;
        self
    }
}
