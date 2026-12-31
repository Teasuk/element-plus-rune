# Changelog

All notable changes to **Element Plus Rune** (`element-plus-rune`) are documented in this file.

The crate version (`0.1.0`) is independent of the upstream **Element Plus `2.14.10`** design and behavior parity target.

## [0.1.0] - 2026-12-31

### Scope A Complete — Full Element Plus `2.14.10` Parity Release

#### Architecture & Foundations
- Strictly acyclic 4-crate Cargo DAG: `ep-tokens` → `ep-primitives` → `ep-widgets` → `element-plus-rune`, plus `examples/ep-gallery` (`cdylib` + `rlib`, desktop DX12/Metal/Vulkan & `wasm32-unknown-unknown` WebGPU).
- Workspace-enforced `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, and `0` compiler warnings across `--all-targets`, all `12/12` Cargo feature matrix combinations, and `wasm32-unknown-unknown`.
- Authentic Element Plus `theme-chalk` light/dark generator (`ElSeedToken`, `ElTheme`, `ComponentConfig`, `ComponentSize`, `DensityProfile`, `CustomToken`, sRGB `color-mix` & `mix_overlay_color`).
- Unified `&UiCtx` build protocol, 4-tier `OverlayCollector` (`popups -> modals -> notifications -> messages`), zero-`thread_local!` `WidgetStore` with frame-epoch GC, and pure-Rust `DesktopHost` (optional `native-host` feature).
- Lazy bilingual `ElLocale` (`en-US` / `zh-CN`) with `CustomLocale` extension support, plus `RuneTestHarness` (`testing` feature) with multi-frame drivers, invariant assertions, 8-way `run_matrix`, and `ScriptBuilder`.
- Reusable GPU-native primitives: `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `MenuSurfaceCard` / `MenuRow`, `CheckIndicator`, `OverlayScrollbar`, even-parity `ConcentricRing`, and WGSL 4× RGSS `CircularArc` (`clock = false`, `0 FPS` idle).

#### Component & Icon Coverage
- **83/83 live gallery routes**: `Overview` + 79 official interactive components + 3 design token pages (`Border`, `Color`, `Typography`).
- **605/605 (`100.0%`)** official Element Plus `2.14.10` visible demos mapped (`622` total Rune demos, `missing = 0`, `skipped = 0`).
- **293 official SVG icons** synced from `@element-plus/icons-vue` `v2.3.2` (`98` core icons built into `ep-primitives`, full `293` behind `full-icons`).
- Virtualized `V2` components: `SelectV2`, `TreeV2`, and `TableV2` (with `AutoResizer`) rendering in `O(visible)` with `0 FPS` idle when static.

#### 1:1 Style Parity & Verification
- Completed full Playwright (Element Plus `2.14.10`) vs Rune DX12 comparison across all **81** official directories and froze **81 baseline files** in `tools/parity/baselines/`.
- Eliminated all `97` Rune layout overflow warnings (`97 -> 0`), kept `0` `interaction-broken` regressions, raised clean zero-finding demos from `2/605` to `53/605`, and improved `avg_pct_delta_e_gt_8` from `2.207%` to `1.943%`.
- Zero-copy `Rc` data sources for `TableV2` (`TableV2Data<T>` + `DisplayOrder::Identity`), `SelectV2` (`options_shared` + `Weak`-guarded `SelectV2FlatCache`), and `TreeV2` (`Rc<Vec<TreeV2Node>>` + `Weak`-guarded `TreeV2FlatMetaCache`), cutting `TableV2` 100k-row scroll from `38.8 ms` to **`1.24 ms` P50** (**31.3× faster**).
- Slimmed `[profile.release]` (`opt-level = "s"`, `lto = "thin"`, `strip = "symbols"`), shrinking standalone `ep-gallery.exe` from `69.16 MiB` to **`56.43 MiB` (`-18.4%`)**.
- Verified **582/582** Rust tests and **43/43** `tools/parity` `pytest` tests passing.

#### Open-Source Release Tooling
- Added `LICENSE` (MIT), `CONTRIBUTING.md`, `CHANGELOG.md`, `docs/PERFORMANCE.md`, and reproducible `examples/ep-gallery/tests/perf_bench.rs` benchmarks.
- Added `tools/build_web.py` (WASM/WebGPU builder with bilingual Element Plus loading screen) and `tools/capture_readme_snaps.py` (headless DX12 showcase + 82-component snapshot generator + social preview banner).
- Added GitHub Actions workflows: `ci.yml`, `deploy-pages.yml` (GitHub Pages WebGPU/WASM demo), and `release-demo.yml` (4-platform Windows/macOS/Linux/WASM release artifacts).
- Added automatic browser language detection (`navigator.language`) fallback on `wasm32` targets in `ep-gallery`.
