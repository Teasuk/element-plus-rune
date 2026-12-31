//! Element Plus `Icon` component wrapping [`ep_primitives::icons::ElIcon`].
//!
//! Re-exports [`ElIcon`], [`IconSizePreset`], and [`DEFAULT_STROKE_WIDTH`] from
//! `ep_primitives::icons` and provides the [`Icon`] alias matching Element Plus
//! `<el-icon>` (never named `El`, which collides with `rune::El`).

pub use ep_primitives::icons::{DEFAULT_STROKE_WIDTH, ElIcon, IconSizePreset};

/// Canonical Element Plus icon builder alias (`<el-icon>`).
pub type Icon = ElIcon;

/// Returns the logical pixel size for an [`IconSizePreset`].
#[inline]
pub const fn icon_size_px(preset: IconSizePreset) -> f32 {
    preset.px()
}
