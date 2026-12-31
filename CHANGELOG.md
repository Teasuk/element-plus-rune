# Changelog

All notable changes to **Element Plus Rune** (`element-plus-rune`) are documented in this file.

The crate version (`0.1.1`) is independent of the upstream **Element Plus `2.14.10`** design and behavior parity target.

## [0.1.1] - 2026-12-31

### Performance, Release Slimming & Repository Cleanup
- **Zero-copy `Rc` V2 data sources & `Weak`-guarded caches**:
  - `TableV2`: added `TableV2Data<T>` (`Owned(Vec<T>)`, `Shared(Rc<[T]>)`, `SharedVec(Rc<Vec<T>>)`) and zero-alloc `DisplayOrder::Identity`; tree mode borrows root items directly without cloning. `100,000 × 6` row mount dropped from `41.751 ms` to **`1.774 ms`** (**23.5× faster**) and 60-frame scroll dropped from `38.828 / 41.266 ms` to **`1.242 / 1.527 ms` P50/P95** (**31.3× / 27.0× faster**).
  - `SelectV2`: added `options_shared(Rc<Vec<SelectV2Option>>)` and `Weak`-guarded `SelectV2FlatCache`; closed controls skip eager flattening. `10,000`-option open mount dropped from `10.792 ms` to **`1.534 ms`** and scroll dropped from `4.994 / 5.608 ms` to **`0.698 / 0.935 ms` P50/P95**.
  - `TreeV2`: switched to `Rc<Vec<TreeV2Node>>` with `Weak`-guarded `TreeV2FlatMetaCache`. `11,100`-node mount dropped from `2.301 ms` to **`1.394 ms`** and scroll dropped from `1.492 / 1.812 ms` to **`0.823 / 1.106 ms` P50/P95**.
- **Gallery caching & `TextEditPool` GC**: cached `table-v2`, `select-v2`, and `tree-v2` demo datasets in `WidgetStore`, and triggered `text_edits.gc_stale(&self.store)` on `GalleryState::open_route` with zero polling (`0 FPS` idle).
- **Release binary slimming**: added `[profile.release]` (`opt-level = "s"`, `lto = "thin"`, `strip = "symbols"`), shrinking standalone `ep-gallery.exe` from `69.16 MiB` to **`56.43 MiB` (`-18.4%`)**.
- **Same-scale benchmarks & docs**: updated `docs/PERFORMANCE.md`, `README.md`, and `README.zh-CN.md` to compare full OS process-tree memory (`29.18 MiB WS / 10.53 MiB Private` clean Rune baseline vs `227.43–308.06 MiB WS / 98.81–171.53 MiB Private` Chromium 4-process tree).
- **Public repo cleanup**: untracked `/openspec/` and `/.agents/` from Git (preserved locally via `.gitignore`) and removed dead links from published docs.
- **Verification**: `0` warnings across workspace / `--no-default-features` / `--all-features` / `wasm32-unknown-unknown`, **582/582** Rust tests passing, **6/6** isolated `perf_bench` passing, **43/43** `pytest`, `parity check` passing (81 baselines).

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
- Verified **579/579** Rust tests and **43/43** `tools/parity` `pytest` tests passing.

#### Open-Source Release Tooling
- Added `LICENSE` (MIT), `CONTRIBUTING.md`, `CHANGELOG.md`, `docs/PERFORMANCE.md`, and reproducible `examples/ep-gallery/tests/perf_bench.rs` benchmarks.
- Added `tools/build_web.py` (WASM/WebGPU builder with bilingual Element Plus loading screen) and `tools/capture_readme_snaps.py` (headless DX12 showcase + 82-component snapshot generator + social preview banner).
- Added GitHub Actions workflows: `ci.yml`, `deploy-pages.yml` (GitHub Pages WebGPU/WASM demo), and `release-demo.yml` (4-platform Windows/macOS/Linux/WASM release artifacts).
- Added automatic browser language detection (`navigator.language`) fallback on `wasm32` targets in `ep-gallery`.
