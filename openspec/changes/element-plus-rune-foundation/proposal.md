# Proposal

## Why

Teams familiar with Vue 3 and Element Plus currently lack a pure Safe Rust, native GPU component library with zero Electron/WebView/DOM overhead. Building **`Element Plus Rune`** (`element-plus-rune`) on Rune from scratch gives us the opportunity to adopt every battle-tested architectural invariant proven in `rune-antd-kit` from Day 1 — acyclic Cargo layering, unified `&UiCtx` build contract, zero `thread_local!` caches with frame-epoch GC, canonical reusable primitives, pure-Rust `DesktopHost`, `0-FPS` idle GPU rendering, and automated headless/parity verification — while faithfully implementing Element Plus `2.14.10`'s own `theme-chalk` design system, `@element-plus/icons-vue` `v2.3.2` vector icons, component semantics, and bilingual `zh-CN`/`en-US` locale rules.

## What Changes

- **Acyclic 4-crate Scope-A workspace** (`ep-tokens -> ep-primitives -> ep-widgets -> element-plus-rune`) plus interactive `examples/ep-gallery`, with `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, 0 warnings across every Cargo feature subset, and clean extension slots reserved for future optional `ep-desktop` and `ep-pro-kit` crates (no empty stub crates in Scope A).
- **Authentic Element Plus `2.14.10` token & theme engine (`ep-tokens`)**: exact `theme-chalk` sRGB linear `color-mix` algorithm (`light-1..9`, `dark-2`, dark-mode `mix-overlay-color` against `#141414`), IEC 61966-2-1 linear-sRGB conversion LUT, `ComponentSize` (`Large 40px` / `Default 32px` / `Small 24px`) + desktop `DensityProfile` (`Standard`/`Compact`/`DesktopCompact`/`IdeDense`), `theme.font_tabular(size)`, and `TypeId`-keyed `CustomToken` extensibility.
- **Lazy bilingual i18n engine (`ep-tokens`)**: `ElLocale::en_us()` and `ElLocale::zh_cn()` derived from `.ref/element-plus/packages/locale/lang/{en,zh-cn}.ts` (including calendar weekday/month/`first_day_of_week` rules and count formatters), `Option<String>` default copy resolved lazily in `.build(cx)`, and `TypeId`-keyed `CustomLocale` extensibility.
- **Unified `&UiCtx`, `WidgetStore`, 4-tier `OverlayCollector`, and `DesktopHost` (`ep-primitives`)**: single `pub fn build(self, cx: &UiCtx) -> El` contract, `popups -> modals -> notifications -> messages` z-order, `cx.with_theme`/`with_locale`/`with_host`/`with_scope`, `cx.memo` overlay replay, zero-`thread_local!` instance-isolated `WidgetStore` with 4-frame grace Epoch GC and `preserve_scope`, and pure-Rust `DesktopHost` (`NoopHost`/`HeadlessHost`, optional `native-host` feature).
- **Canonical reusable primitives & Rune GPU invariants (`ep-primitives`)**: `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard`/`MenuRow`/`MenuRowPalette`/`MenuFocusState`, `CheckIndicator`, `MotionPrimitives`, `ConcentricRing`, `CircularArc` (WGSL 4× RGSS `sd_arc`, `clock = false`), `OverlayScrollbar`, `SelectionModel`, `DragSession`, `IconSource`, `Slot`, and `PartModifiers<P>`.
- **Full official Element Plus `2.14.10` component matrix (`ep-widgets`)**: all 7 official sidebar categories covering **82 docs pages** (`79` interactive component pages + `3` design token pages `Border`, `Color`, `Typography`, backed by `.ref/element-plus` `81` example directories / `605` `.vue` demos) and official icon sync from `.ref/element-plus-icons` (`v2.3.2`, `293` `.svg` files) via `tools/sync_ep_icons.py`.
- **Umbrella facade (`element-plus-rune`)**: feature-gated re-exports (`default`, `widgets-full`, category flags, `full-icons`, `native-host`, `testing`) and ergonomic `element_plus_rune::prelude::*`, avoiding any struct named `El` (using `ElSeedToken`, `ElTheme`, `ElLocale`, `ElIcon`, `ElApp`, `ElThemeExt`).
- **Automated testing & dual-track parity toolchain**: `RuneTestHarness` (`ep-primitives/testing`) with multi-frame drivers, invariant/motion/0-FPS assertions, 8-way matrix runner, and BOM-free `ScriptBuilder`; `examples/ep-gallery` (83 routes including `Overview`, live Theme/Dark/Size/Locale switcher, `--scene`/`--component`/`--demo`/`--snap`/`--script`/`--strip`); and `tools/parity` (Vue 3 + Element Plus Playwright vs Rune DX12) with strict `tier1-official` vs future `tier2-desktop` governance.

## Out of Scope (Scope A Boundary)

- Native desktop-only heavy suites are **deferred** out of Scope A: `BlocklyWorkspace`, `FlowCanvas`/NodeGraph, GPU Charts, Signal/DSP suite, Industrial SCADA, 5-pane DevTools IDE, AI Workbench, 100k custom finance `VirtualDataGrid` extensions, and `ep-pro-kit` (`SchemaForm`/`CrudToolbar`).
- Note: Element Plus's own official virtualized and desktop-friendly components — **`TableV2` (`AutoResizer`), `TreeV2`, `SelectV2`, `Splitter`, and `Scrollbar`** — ARE **in scope** as Tier-1 official components.
- Default builds will NOT link blocking OS dialog crates (native adapters sit behind optional `native-host`).
- `crates.io` publication is out of scope while upstream `rune` is pinned to a Git revision.

## Capabilities

### New Capabilities
- `layered-workspace-crates`: Strict acyclic 4-crate DAG, Cargo feature-gating matrix, facade ergonomics, `#![forbid(unsafe_code)]`, and external extension authoring contract.
- `element-plus-tokens-and-theme`: Authentic Element Plus `2.14.10` `theme-chalk` light/dark color-mix derivation, linear-sRGB LUT, `ComponentSize` + `DensityProfile`, tabular numerals, and `CustomToken` registry.
- `component-i18n-locale`: Built-in `en-US` and `zh-CN` locale packs mirroring official Element Plus lang files, lazy build-time resolution, scoped `with_locale`, and `CustomLocale` extension registry.
- `ui-render-context-and-store`: Unified `&UiCtx` build contract, 4-tier `OverlayCollector`, `cx.memo` overlay replay, instance-isolated zero-`thread_local!` `WidgetStore` with Epoch GC, and pure-Rust `DesktopHost`.
- `shared-primitives-and-invariants`: Reusable visual/shader/motion/interaction primitives and Rune GPU invariants (no sticky focus, zero-drift drag, `Anim::INSTANT` hover, concentric circles, WGSL `sd_arc`, 0-FPS idle, gradient math).
- `official-component-matrix`: Complete 7-category Element Plus `2.14.10` inventory (79 interactive components + 3 design pages, Wave 0–5 delivery roadmap) and official SVG icon sync (`293` SVGs).
- `rune-automated-test-harness`: Multi-frame `RuneTestHarness`, motion/0-FPS/GC assertions, 8-way theme/density/locale matrix runner, and BOM-free `--script` / `--strip` DX12 filmstrip automation.
- `gallery-and-parity-governance`: 83-route responsive `ep-gallery` showcase with live token/locale controls and dual-track `tools/parity` (`tier1-official` vs future `tier2-desktop`, zero Tier-1 spoofing).

### Modified Capabilities
- None (greenfield repository).

## Impact

- **Repository layout**: New Cargo workspace root (`Cargo.toml`), `crates/{ep-tokens,ep-primitives,ep-widgets,element-plus-rune}`, `examples/ep-gallery`, `tools/sync_ep_icons.py`, and `tools/parity/`.
- **Local truth sources (gitignored)**: `.ref/element-plus` (`2.14.10`, commit `e81168f14443995ef5650c3163d7ccc4c7d686e3`) and `.ref/element-plus-icons` (`v2.3.2`, commit `70f4518da60a339e142ce91440581a7868c48c41`).
- **Pinned dependencies**: `anomalyco/rune` (`1bdd76cff6eb87317b854ca6e9db1b7e2a9671db`), `serde`, `serde_json`, `wasm-bindgen` (for WebGPU/WASM parity build verification).
- **Risk surface**: Clean greenfield implementation with zero legacy migration; primary complexity is Element Plus `2.14.10` component breadth (79 interactive components across 5 waves) and maintaining 0 warnings / 0 `thread_local!` / strict primitive reuse throughout.
