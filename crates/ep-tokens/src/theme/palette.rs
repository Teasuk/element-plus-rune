//! Element Plus `2.14.10` semantic color ramp derivation (`light-1..9`, `dark-2`).
//!
//! Mirrors `.ref/element-plus/packages/theme-chalk/src/mixins/function.scss` (`getColorMixLevel`):
//! - Light mode: `light-1..9` mix toward `#FFFFFF` (`10%..90%`), `dark-2` mixes toward `#000000` (`20%`).
//! - Dark mode: `light-1..9` mix toward dark `bg-color` (`#141414`, `10%..90%`), `dark-2` mixes
//!   toward `#FFFFFF` (`20%`).

use rune::Color;

use crate::types::{ep_color_mix_level, hex};
pub use crate::types::{hsv_to_rgb, rgb_to_hsv};

/// Canonical Element Plus dark-mode base background (`--el-bg-color: #141414`).
pub const DARK_BG_COLOR_HEX: u32 = 0x141414;

/// Named semantic color ramp matching Element Plus `--el-color-<type>-*` CSS variables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElColorRamp {
    /// `--el-color-<type>` (`base`).
    pub base: Color,
    /// `--el-color-<type>-light-1` (`10%` mix).
    pub light_1: Color,
    /// `--el-color-<type>-light-2` (`20%` mix).
    pub light_2: Color,
    /// `--el-color-<type>-light-3` (`30%` mix).
    pub light_3: Color,
    /// `--el-color-<type>-light-4` (`40%` mix).
    pub light_4: Color,
    /// `--el-color-<type>-light-5` (`50%` mix).
    pub light_5: Color,
    /// `--el-color-<type>-light-6` (`60%` mix).
    pub light_6: Color,
    /// `--el-color-<type>-light-7` (`70%` mix).
    pub light_7: Color,
    /// `--el-color-<type>-light-8` (`80%` mix).
    pub light_8: Color,
    /// `--el-color-<type>-light-9` (`90%` mix).
    pub light_9: Color,
    /// `--el-color-<type>-dark-2` (`20%` mix toward black in light mode, white in dark mode).
    pub dark_2: Color,
}

impl ElColorRamp {
    /// Returns `light-<n>` for `n` in `1..=9`, `base` for `0`, and clamps `> 9` to `light_9`.
    pub const fn light(&self, n: u8) -> Color {
        match n {
            0 => self.base,
            1 => self.light_1,
            2 => self.light_2,
            3 => self.light_3,
            4 => self.light_4,
            5 => self.light_5,
            6 => self.light_6,
            7 => self.light_7,
            8 => self.light_8,
            _ => self.light_9,
        }
    }

    /// Derives a ramp from `base` using explicit `light_mix` (for `light-1..9`) and
    /// `dark_mix` (for `dark-2`).
    pub fn from_base_with_mix(base: Color, light_mix: Color, dark_mix: Color) -> Self {
        let base = Color { a: 1.0, ..base };
        Self {
            base,
            light_1: ep_color_mix_level(base, 1, light_mix),
            light_2: ep_color_mix_level(base, 2, light_mix),
            light_3: ep_color_mix_level(base, 3, light_mix),
            light_4: ep_color_mix_level(base, 4, light_mix),
            light_5: ep_color_mix_level(base, 5, light_mix),
            light_6: ep_color_mix_level(base, 6, light_mix),
            light_7: ep_color_mix_level(base, 7, light_mix),
            light_8: ep_color_mix_level(base, 8, light_mix),
            light_9: ep_color_mix_level(base, 9, light_mix),
            dark_2: ep_color_mix_level(base, 2, dark_mix),
        }
    }

    /// Derives a ramp for light or dark mode, using `dark_bg` (`#141414` by default) in dark mode.
    pub fn from_base(base: Color, dark: bool, dark_bg: Color) -> Self {
        if dark {
            derive_dark_color_ramp(base, dark_bg)
        } else {
            derive_light_color_ramp(base)
        }
    }

    /// Returns all 9 light shades `[light_1 ..= light_9]`.
    pub const fn light_steps(&self) -> [Color; 9] {
        [
            self.light_1,
            self.light_2,
            self.light_3,
            self.light_4,
            self.light_5,
            self.light_6,
            self.light_7,
            self.light_8,
            self.light_9,
        ]
    }
}

/// Derives an Element Plus light-mode color ramp (`light-1..9` -> `#FFFFFF`, `dark-2` -> `#000000`).
pub fn derive_light_color_ramp(base: Color) -> ElColorRamp {
    ElColorRamp::from_base_with_mix(base, hex(0xFFFFFF), hex(0x000000))
}

/// Derives an Element Plus dark-mode color ramp (`light-1..9` -> `bg_color`, `dark-2` -> `#FFFFFF`).
pub fn derive_dark_color_ramp(base: Color, bg_color: Color) -> ElColorRamp {
    ElColorRamp::from_base_with_mix(base, bg_color, hex(0xFFFFFF))
}

/// Derives an Element Plus color ramp for either light or dark mode.
pub fn derive_color_ramp(base: Color, dark: bool, dark_bg: Option<Color>) -> ElColorRamp {
    if dark {
        derive_dark_color_ramp(base, dark_bg.unwrap_or_else(|| hex(DARK_BG_COLOR_HEX)))
    } else {
        derive_light_color_ramp(base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::to_hex;

    #[test]
    fn primary_light_ramp_matches_element_plus_var_scss() {
        let ramp = derive_light_color_ramp(hex(0x409EFF));
        assert_eq!(to_hex(ramp.base), "#409EFF");
        assert_eq!(to_hex(ramp.light_1), "#53A8FF");
        assert_eq!(to_hex(ramp.light_2), "#66B1FF");
        assert_eq!(to_hex(ramp.light_3), "#79BBFF");
        assert_eq!(to_hex(ramp.light_4), "#8CC5FF");
        assert_eq!(to_hex(ramp.light_5), "#A0CFFF");
        assert_eq!(to_hex(ramp.light_6), "#B3D8FF");
        assert_eq!(to_hex(ramp.light_7), "#C6E2FF");
        assert_eq!(to_hex(ramp.light_8), "#D9ECFF");
        assert_eq!(to_hex(ramp.light_9), "#ECF5FF");
        assert_eq!(to_hex(ramp.dark_2), "#337ECC");

        assert_eq!(ramp.light(0), ramp.base);
        assert_eq!(ramp.light(3), ramp.light_3);
        assert_eq!(ramp.light(5), ramp.light_5);
        assert_eq!(ramp.light(7), ramp.light_7);
        assert_eq!(ramp.light(8), ramp.light_8);
        assert_eq!(ramp.light(9), ramp.light_9);
        assert_eq!(ramp.light(99), ramp.light_9);
    }

    #[test]
    fn primary_dark_ramp_mixes_toward_141414_and_white() {
        let ramp = derive_dark_color_ramp(hex(0x409EFF), hex(0x141414));
        // 409EFF = (64, 158, 255), 141414 = (20, 20, 20)
        // light-3 (30%): (50.8->51=0x33, 116.6->117=0x75, 184.5->185=0xB9) = #3375B9
        // light-5 (50%): (42=0x2A, 89=0x59, 137.5->138=0x8A) = #2A598A
        // light-7 (70%): (33.2->33=0x21, 61.4->61=0x3D, 90.5->91=0x5B) = #213D5B
        // light-8 (80%): (28.8->29=0x1D, 47.6->48=0x30, 67=0x43) = #1D3043
        // light-9 (90%): (24.4->24=0x18, 33.8->34=0x22, 43.5->44=0x2C) = #18222C
        // dark-2 (20% toward #FFFFFF): (102.2->102=0x66, 177.4->177=0xB1, 255=0xFF) = #66B1FF
        assert_eq!(to_hex(ramp.base), "#409EFF");
        assert_eq!(to_hex(ramp.light_3), "#3375B9");
        assert_eq!(to_hex(ramp.light_5), "#2A598A");
        assert_eq!(to_hex(ramp.light_7), "#213D5B");
        assert_eq!(to_hex(ramp.light_8), "#1D3043");
        assert_eq!(to_hex(ramp.light_9), "#18222C");
        assert_eq!(to_hex(ramp.dark_2), "#66B1FF");
    }

    #[test]
    fn semantic_bases_derive_consistent_ramps() {
        for base_hex in [0x409EFF, 0x67C23A, 0xE6A23C, 0xF56C6C, 0x909399] {
            let light = derive_color_ramp(hex(base_hex), false, None);
            let dark = derive_color_ramp(hex(base_hex), true, None);
            assert_eq!(to_hex(light.base), to_hex(hex(base_hex)));
            assert_eq!(to_hex(dark.base), to_hex(hex(base_hex)));
            assert_ne!(to_hex(light.light_9), to_hex(dark.light_9));
        }
    }
}
