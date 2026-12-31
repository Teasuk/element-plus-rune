//! Multi-tier density profiles (`Standard`, `Compact`, `DesktopCompact`, `IdeDense`)
//! and proportional metric scaling for `ElTheme`.

use super::seed::ElSeedToken;

/// Multi-tier layout density profiles ranging from Element Plus web standard (`32px`)
/// to high-density desktop/IDE layouts (`24px`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DensityProfile {
    /// Default Element Plus web spacing (`controlHeight: 32px`, `fontSize: 14px`).
    #[default]
    Standard,
    /// Compact desktop spacing (`controlHeight: 28px`, `fontSize: 13px`).
    Compact,
    /// Desktop-first compact spacing (`controlHeight: 26px`, `fontSize: 13px`).
    DesktopCompact,
    /// High-density IDE/workbench spacing (`controlHeight: 24px`, `fontSize: 12px`).
    IdeDense,
}

/// Resolved typography, radius, spacing, and control-height metrics derived from a
/// [`DensityProfile`] and [`ElSeedToken`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityMetrics {
    pub font_size_extra_large: f32,
    pub font_size_large: f32,
    pub font_size_medium: f32,
    pub font_size_base: f32,
    pub font_size_small: f32,
    pub font_size_extra_small: f32,
    pub line_height_base: f32,
    pub line_height_sm: f32,
    pub line_height_lg: f32,
    pub border_radius_base: f32,
    pub border_radius_small: f32,
    pub border_radius_round: f32,
    pub border_radius_circle: f32,
    pub padding_xs: f32,
    pub padding_sm: f32,
    pub padding: f32,
    pub padding_md: f32,
    pub padding_lg: f32,
    pub padding_xl: f32,
    pub control_height_xs: f32,
    pub control_height_sm: f32,
    pub control_height: f32,
    pub control_height_lg: f32,
    pub menu_item_height: f32,
    pub header_height: f32,
    pub footer_height: f32,
    pub main_padding: f32,
}

impl DensityProfile {
    /// Canonical base `controlHeight` in pixels for this density tier (`32 / 28 / 26 / 24`).
    pub const fn base_control_height(self) -> f32 {
        match self {
            Self::Standard => 32.0,
            Self::Compact => 28.0,
            Self::DesktopCompact => 26.0,
            Self::IdeDense => 24.0,
        }
    }

    /// Returns `true` for any density tighter than [`DensityProfile::Standard`].
    pub const fn is_compact(self) -> bool {
        !matches!(self, Self::Standard)
    }

    /// Resolves the active density profile from an optional explicit profile and a compact flag.
    ///
    /// An explicit `Some(profile)` always takes precedence; otherwise `compact == true`
    /// maps to [`DensityProfile::Compact`].
    pub const fn resolve(explicit: Option<Self>, compact: bool) -> Self {
        match explicit {
            Some(profile) => profile,
            None if compact => Self::Compact,
            None => Self::Standard,
        }
    }

    /// Derives proportionally scaled metrics for this density tier from `seed`.
    pub fn resolve_metrics(self, seed: &ElSeedToken) -> DensityMetrics {
        let (font_delta, lh_pad, min_font) = match self {
            Self::Standard => (0.0, 10.0, 10.0),
            Self::Compact => (-1.0, 8.0, 12.0),
            Self::DesktopCompact => (-1.0, 7.0, 12.0),
            Self::IdeDense => (-2.0, 6.0, 11.0),
        };
        let font_size_base = if matches!(self, Self::Standard) {
            seed.font_size
        } else {
            (seed.font_size + font_delta).max(min_font)
        };
        let font_size_extra_small = (font_size_base - 2.0).max(10.0);
        let font_size_small = (font_size_base - 1.0).max(11.0);
        let font_size_medium = font_size_base + 2.0;
        let font_size_large = font_size_base + 4.0;
        let font_size_extra_large = font_size_base + 6.0;

        let line_height_base = (font_size_base + lh_pad).round();
        let line_height_sm = (font_size_extra_small + (lh_pad - 2.0).max(4.0)).round();
        let line_height_lg = (font_size_medium + lh_pad).round();

        let (border_radius_base, border_radius_small, border_radius_round) =
            resolve_radii(self, seed);

        let (padding_xs, padding_sm, padding, padding_md, padding_lg, padding_xl) =
            resolve_spacings(self);

        let (control_height, min_ctrl) = match self {
            Self::Standard => (seed.control_height, 16.0),
            Self::Compact => ((seed.control_height * (28.0 / 32.0)).round(), 24.0),
            Self::DesktopCompact => ((seed.control_height * (26.0 / 32.0)).round(), 22.0),
            Self::IdeDense => ((seed.control_height * (24.0 / 32.0)).round(), 20.0),
        };
        let control_height = if matches!(self, Self::Standard) {
            control_height
        } else {
            control_height.max(min_ctrl)
        };
        let control_height_sm = (control_height * 0.75).round().max(16.0);
        let control_height_xs = (control_height * 0.5).round().max(12.0);
        let control_height_lg = (control_height * 1.25).round();

        let height_scale = (control_height / self.base_control_height()).max(0.5);
        let (base_menu_h, base_header_h, base_footer_h, base_main_pad) = match self {
            Self::Standard => (40.0, 60.0, 60.0, 20.0),
            Self::Compact => (32.0, 48.0, 48.0, 16.0),
            Self::DesktopCompact => (28.0, 42.0, 42.0, 12.0),
            Self::IdeDense => (24.0, 36.0, 36.0, 8.0),
        };

        DensityMetrics {
            font_size_extra_large,
            font_size_large,
            font_size_medium,
            font_size_base,
            font_size_small,
            font_size_extra_small,
            line_height_base,
            line_height_sm,
            line_height_lg,
            border_radius_base,
            border_radius_small,
            border_radius_round,
            border_radius_circle: 9999.0,
            padding_xs,
            padding_sm,
            padding,
            padding_md,
            padding_lg,
            padding_xl,
            control_height_xs,
            control_height_sm,
            control_height,
            control_height_lg,
            menu_item_height: (base_menu_h * height_scale).round().max(20.0),
            header_height: (base_header_h * height_scale).round().max(28.0),
            footer_height: (base_footer_h * height_scale).round().max(28.0),
            main_padding: (base_main_pad * height_scale).round().max(4.0),
        }
    }
}

fn resolve_radii(profile: DensityProfile, seed: &ElSeedToken) -> (f32, f32, f32) {
    if seed.wireframe {
        return (0.0, 0.0, 0.0);
    }
    let base = seed.border_radius_base.max(0.0);
    if base <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let small = seed.border_radius_small.max(0.0);
    let round = seed.border_radius_round.max(0.0);
    match profile {
        DensityProfile::Standard | DensityProfile::Compact => (base, small, round),
        DensityProfile::DesktopCompact => {
            let b = (base * 0.75).round().max(2.0_f32.min(base));
            let s = (small * 0.75).round().max(1.0_f32.min(small));
            let r = (round * 0.8).round();
            (b, s, r)
        }
        DensityProfile::IdeDense => {
            let b = (base * 0.75).round().max(2.0_f32.min(base));
            let s = (small * 0.5).round().max(1.0_f32.min(small));
            let r = (round * 0.6).round();
            (b, s, r)
        }
    }
}

fn resolve_spacings(profile: DensityProfile) -> (f32, f32, f32, f32, f32, f32) {
    match profile {
        DensityProfile::Standard => (4.0, 8.0, 12.0, 16.0, 20.0, 24.0),
        DensityProfile::Compact => (4.0, 6.0, 10.0, 12.0, 16.0, 20.0),
        DensityProfile::DesktopCompact => (3.0, 5.0, 8.0, 10.0, 14.0, 16.0),
        DensityProfile::IdeDense => (2.0, 4.0, 6.0, 8.0, 10.0, 12.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{ConfigProvider, ElTheme};
    use crate::types::{hex, to_hex};

    #[test]
    fn all_four_density_profiles_scale_heights_and_typography() {
        let standard = ConfigProvider::new().density(DensityProfile::Standard).resolve();
        let compact = ConfigProvider::new().density(DensityProfile::Compact).resolve();
        let desktop = ConfigProvider::new().density(DensityProfile::DesktopCompact).resolve();
        let ide = ConfigProvider::new().density(DensityProfile::IdeDense).resolve();

        assert_eq!(standard.control_height, 32.0);
        assert_eq!(compact.control_height, 28.0);
        assert_eq!(desktop.control_height, 26.0);
        assert_eq!(ide.control_height, 24.0);

        assert!(!standard.compact);
        assert!(compact.compact);
        assert!(desktop.compact);
        assert!(ide.compact);

        assert_eq!(
            (standard.control_height_sm, standard.control_height, standard.control_height_lg),
            (24.0, 32.0, 40.0)
        );
        assert_eq!(
            (ide.control_height_sm, ide.control_height, ide.control_height_lg),
            (18.0, 24.0, 30.0)
        );
        assert_eq!(
            (standard.font_size_base, compact.font_size_base, ide.font_size_base),
            (14.0, 13.0, 12.0)
        );
        assert_eq!(standard.border_radius_base, 4.0);
        assert_eq!(standard.border_radius_small, 2.0);
        assert_eq!(standard.border_radius_round, 20.0);
        assert_eq!(standard.border_radius_circle, 9999.0);
    }

    #[test]
    fn ide_dense_composes_with_dark_mode_and_wireframe() {
        let dark_ide = ConfigProvider::new()
            .dark(true)
            .density(DensityProfile::IdeDense)
            .primary(hex(0x409EFF))
            .resolve();

        assert!(dark_ide.dark);
        assert!(dark_ide.compact);
        assert_eq!(dark_ide.density, DensityProfile::IdeDense);
        assert_eq!(to_hex(dark_ide.bg_color), "#141414");
        assert_eq!(to_hex(dark_ide.bg_color_page), "#0A0A0A");
        assert_eq!(to_hex(dark_ide.bg_color_overlay), "#1D1E1F");
        assert_eq!(dark_ide.control_height, 24.0);

        let wf = ConfigProvider::new()
            .wireframe(true)
            .density(DensityProfile::IdeDense)
            .resolve();
        assert_eq!(
            (wf.border_radius_base, wf.border_radius_small, wf.border_radius_round),
            (0.0, 0.0, 0.0)
        );

        let reverted = ConfigProvider::from_theme(&ElTheme::compact())
            .compact(false)
            .resolve();
        assert_eq!(reverted.density, DensityProfile::Standard);
        assert_eq!(reverted.control_height, 32.0);
    }
}
