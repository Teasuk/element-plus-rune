# element-plus-tokens-and-theme Specification

## Purpose

Implement Element Plus `2.14.10`'s authentic `theme-chalk` design token derivation, linear-sRGB GPU color pipeline, `ComponentSize` and desktop `DensityProfile` scaling, tabular numerals, and `TypeId`-keyed custom token extensibility.

## ADDED Requirements

### Requirement: Authentic Element Plus light color-mix derivation
`ep-tokens` MUST derive semantic scales (`primary #409EFF`, `success #67C23A`, `warning #E6A23C`, `danger`/`error #F56C6C`, `info #909399`) via rounded sRGB linear mix matching `.ref/element-plus/packages/theme-chalk/src/mixins/function.scss`: light mode mixes `light-1..9` toward `#FFFFFF` and `dark-2` toward `#000000`.

#### Scenario: Deriving primary light and dark shades in light mode
- **WHEN** resolving `ElTheme` with default `ElSeedToken` (`#409EFF`) in light mode
- **THEN** `primary.light_1` through `primary.light_9` and `primary.dark_2` match Element Plus `getColorMixLevel` outputs within ±1 sRGB channel rounding (e.g., `light-3` `#79BBFF`, `light-5` `#A0CFFF`, `light-7` `#C6E2FF`, `light-8` `#D9ECFF`, `light-9` `#ECF5FF`, `dark-2` `#337ECC`)

### Requirement: Authentic Element Plus dark color-mix derivation
In dark mode (`bg-color: #141414`, `bg-color-page: #0A0A0A`, `bg-color-overlay: #1D1E1F`), `ep-tokens` MUST mix `light-1..9` toward `#141414`, `dark-2` toward `#FFFFFF`, and flatten translucent neutral scales via `mix-overlay-color` against `#141414`.

#### Scenario: Switching to dark mode
- **WHEN** resolving `ElTheme` with dark mode enabled
- **THEN** `bg_color` resolves to `#141414`, `bg_color_page` to `#0A0A0A`, `bg_color_overlay` to `#1D1E1F`, and `primary.light_9` mixes 90% toward `#141414` rather than white

### Requirement: Linear-sRGB GPU color pipeline
`ep-tokens` SHALL convert sRGB values to linear-sRGB using a 256-entry `const fn` IEC 61966-2-1 LUT once at color construction, without double-applying gamma conversion to Rune `.linear_gradient()` / `.gradient()` stops.

#### Scenario: Preventing double-gamma dark crush in gradients
- **WHEN** a gradient uses theme color stops created via `hex()` or `rgba()`
- **THEN** stops are passed directly without manual extra `srgb_to_linear` pre-conversion

### Requirement: Authentic sizing, radii, desktop density, and tabular numerals
`ElTheme` MUST encode Element Plus radii (`base 4px`, `small 2px`, `round 20px`, `circle 100%`), `font-size` (`20/18/16/14/13/12px`), `ComponentSize` (`Large 40px` / `Default 32px` / `Small 24px`), optional desktop `DensityProfile` (`Standard 32px`, `Compact 28px`, `DesktopCompact 26px`, `IdeDense 24px`), and `font_tabular(size)` (`'tnum' 1`).

#### Scenario: Applying desktop-dense profile and tabular numerals
- **WHEN** a user configures `DensityProfile::IdeDense` and requests `theme.font_tabular(14.0)`
- **THEN** control heights scale to `24px` with proportional paddings and returned text styles enable tabular numeral spacing (`'tnum' 1`)

### Requirement: Type-safe extensible custom token registry
`ElTheme` SHALL support `CustomToken::derive(&ElTheme)` pre-registered via `ThemeConfig::register_token::<T>()` / `ConfigProvider::register_token::<T>()` and queried via `theme.ext::<T>()` / `cx.theme_ext::<T>()`.

#### Scenario: Reading a registered or unregistered custom token
- **WHEN** a custom widget reads `cx.theme_ext::<MyToken>()` under light or dark themes
- **THEN** pre-registered tokens return the cached derived instance and unregistered tokens deterministically derive from the active `ElTheme` without panicking
