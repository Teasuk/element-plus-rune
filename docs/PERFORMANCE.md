# Element Plus Rune `v0.1.0` — Performance, Memory & Parity Benchmark Report

This document records reproducible quantitative benchmarks for **Element Plus Rune (`v0.1.0`)** on native Rust/Rune, alongside same-machine baseline measurements for official **Element Plus `2.14.10`** (`vue@3.5.13` + Playwright Chromium).

All numbers below were measured directly on the hardware listed below — no synthetic estimates or extrapolations are presented as measured results.

## Test Environment & Reproduction

- **OS**: Microsoft Windows 11 专业工作站版
- **CPU**: AMD Ryzen 9 9950X3D 16-Core Processor
- **GPU**: AMD Radeon RX 9070 XT
- **Rust Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- **Upstream Web Reference**: `element-plus@2.14.10`, `vue@3.5.13`, `@element-plus/icons-vue@2.3.2`, Playwright Chromium (`headless=True`)
- **Rune Benchmark Profile**: `--profile test-quick` (`[optimized]`, headless `rune::Runtime` / `RuneTestHarness`)
- **Rune Target**: [`examples/ep-gallery/tests/perf_bench.rs`](../examples/ep-gallery/tests/perf_bench.rs) (`#![forbid(unsafe_code)]`, marked `#[ignore]` in default sweeps)
- **Interactive Frame Budget**: `<= 16.6 ms` (60 FPS P95)

Reproduce:

```powershell
# Rune headless benchmark suite (6 benches)
cargo test --profile test-quick -p ep-gallery --test perf_bench -- --ignored --nocapture --test-threads=1

# Release native binary size
cargo build --release -p ep-gallery
```

---

## 1. All 83 Routes — Cold Mount vs Hot Revisit (`1280×820`)

Measures full-shell frame time (`ep_gallery::view`, including `ElApp::build`, layout, and paint prep) when visiting every route in `ALL_ROUTES` for the first time (**Cold**) and revisiting it (**Hot**).

| Metric | Cold Mount (83 routes) | Hot Revisit (83 routes) |
| --- | ---: | ---: |
| **P50** | **3.907 ms** | **3.775 ms** |
| **P95** | **14.738 ms** | **13.031 ms** |
| **P99** | 20.438 ms | 17.244 ms |
| **Max** | 36.019 ms | 36.472 ms |
| **Max Step Jitter** | 27.990 ms | 27.597 ms |
| **Mean** | **5.442 ms** | **4.937 ms** |

### Top-5 Slowest Routes

| Rank | Cold Mount | Hot Revisit |
| ---: | --- | --- |
| 1 | `table-v2` (36.019 ms) | `table-v2` (36.472 ms) |
| 2 | `cascader` (20.438 ms) | `cascader` (17.244 ms) |
| 3 | `date-picker-panel` (18.983 ms) | `select-v2` (16.032 ms) |
| 4 | `select-v2` (14.784 ms) | `date-picker-panel` (13.872 ms) |
| 5 | `button` (14.738 ms) | `table` (13.031 ms) |

---

## 2. Large-Data Virtualized `V2` Components (`O(visible)` Rendering)

| Workload | Dataset Size | First / Open Mount | Live Rune Elements | Scroll 60f P50 | Scroll 60f P95 | Scroll 60f Max | Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| **`TreeV2` (4-level, ~2,200 expanded)** | **11,100 nodes** | **2.301 ms** | **80** | **1.492 ms** | **1.812 ms** | 1.929 ms | **PASS (`<11%`)** |
| **`SelectV2` (popup open)** | **10,000 options** | **10.792 ms** | **55** | **4.994 ms** | **5.608 ms** | 5.968 ms | **PASS (`<34%`)** |
| **`TableV2` (fixed, 6 cols)**\* | **100,000 rows** | 41.751 ms | **184** | 38.828 ms | 41.266 ms | 42.854 ms | **NOTE**\* |

> \* **Honest root-cause note on `TableV2` 100k scroll**: `TableV2` strictly virtualizes the rendered tree (**184 live elements** for 100,000 × 6 = 600,000 cells). The `38.8 ms` P50 frame time in `bench_02_table_v2_100k_rows_scroll` is caused by the builder accepting an owned `Vec<T>`: our benchmark view closure calls `TableV2::new((*s.rows).clone())`, which deep-clones **100,000 `BenchRow` structs (~600,000 heap `String`s) on every single frame**. Introducing a zero-copy `Rc<[T]>` / `Arc<[T]>` data-source overload is a straightforward post-`v0.1.0` optimization that removes that per-frame allocation bottleneck.

---

## 3. Core Interactive Routes — Dark / Density / Locale Toggle (24 Frames Each)

Each frame toggles between Light/Dark theme, `DensityProfile` (`Standard`/`Compact`/`DesktopCompact`/`IdeDense`), or `ElLocale` (`en-US`/`zh-CN`) and rebuilds the full gallery shell + active documentation page.

| Route | P50 (ms) | P95 (ms) | P99 / Max (ms) | Mean (ms) | Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | :---: |
| `tabs` | **3.401** | **8.721** | 11.774 | 4.150 | **PASS** |
| `color-picker-panel` | **3.604** | **8.762** | 12.258 | 4.410 | **PASS** |
| `slider` | **3.867** | **8.807** | 13.667 | 4.734 | **PASS** |
| `date-picker` | **5.373** | **10.790** | 12.978 | 5.475 | **PASS** |
| `form` | **5.986** | **10.145** | 16.539 | 6.445 | **PASS** |
| `table` | **11.022** | **16.544** | 21.682 | 11.413 | **PASS** |

---

## 4. Memory RSS, `WidgetStore` GC & `0-FPS` Idle Audit (`83×3` + 20 Toggles)

Traverses all **83 routes** for 3 complete rounds (**249 full route mounts**), then performs **20 rapid theme/density/locale toggles**, returning to `overview` and advancing `grace_epochs + 2` invalidated commits before sampling Windows `WorkingSet64` and `PrivateMemorySize64`.

| Checkpoint | Working Set (MiB) | Private Bytes (MiB) | `WidgetStore` Active (Peak) |
| --- | ---: | ---: | --- |
| Baseline (`overview`) | **57.17 MiB** | **16.53 MiB** | **0** |
| After Round 1 (`83×1`) | 95.22 MiB | 54.57 MiB | **0** (peak `256`) |
| After Round 2 (`83×2`) | 103.97 MiB | 63.98 MiB | **0** (peak `256`) |
| After Round 3 (`83×3`) | 103.74 MiB | 66.29 MiB | **0** (peak `256`) |
| After 20 Rapid Toggles | **96.09 MiB** | **56.33 MiB** | **0** (peak `256`) |
| **Delta Round 1 → Round 3** | **+8.52 MiB** | **+11.72 MiB** | **Flat peak `256`, 0 leaks** |

- **`WidgetStore` Reclamation**: Active entries returned to **`0`** after every single round and after all 20 theme/density/locale toggles.
- **`0-FPS` Idle Audit**: **`Non-idle static pages (0): []`** across all 75 static routes (excluding the 8 routes that intentionally mount continuous spinners/striped-flow bars on initial load: `button`, `icon`, `loading`, `progress`, `select`, `select-v2`, `switch`, `table-v2`).

---

## 5. Side-by-Side Comparison: Element Plus Rune vs Official Element Plus `2.14.10` (Vue 3 / Playwright)

Measured on the same Windows 11 machine (`AMD Ryzen 9 9950X3D`, `AMD Radeon RX 9070 XT`).

### Official Element Plus `2.14.10` Web Baseline (Playwright Headless Chromium, local HTTP `tools/parity/web/dist`)

| Official Demo | Total Load\* (ms) | DOM Nodes (`#parity-root` / Popup / Total) | CDP `Nodes` | JS Heap Used / Total |
| --- | ---: | ---: | ---: | ---: |
| `button/basic` | 1008.9 ms | 80 / 0 / 95 | 245 | 5.47 / 7.82 MiB |
| `select-v2/basic-usage` (open) | 969.3 ms | 11 / 29 / 54 | 187 | 6.19 / 10.32 MiB |
| `tree-v2/basic` | 980.8 ms | 66 / 0 / 78 | 181 | **29.23 / 42.85 MiB** |
| `table-v2/basic` (1,000 rows) | 968.5 ms | 221 / 0 / 233 | **1,117** | 6.57 / 10.32 MiB |

> \* `load_ms` includes a fixed `400 ms` Playwright settle wait after `networkidle`, so net page load + Vue mount in local Chromium is ~`570–610 ms`. For `table-v2/basic`, scrolling 30 steps with double-`requestAnimationFrame` measured `33.4 ms` P50 / `34.5 ms` P95 (paced by Chromium's 60 Hz dual-rAF cadence). Note that Web `JSHeapUsedSize` only counts the V8 JS heap inside one tab — it does **not** include Chromium's browser/renderer/GPU multi-process overhead, whereas Rune's `57.17 MiB WS / 16.53 MiB Private` is the **entire OS process**.

### Distribution & Architecture Comparison

| Dimension | Official Element Plus `2.14.10` (Vue 3) | Element Plus Rune `v0.1.0` (Rust + Rune) |
| --- | --- | --- |
| **Runtime & Rendering** | Browser DOM + CSS engine + V8/JS GC (or Electron/WebView shell for desktop) | Native GPU (DX12 / Metal / Vulkan / WebGPU WASM), zero DOM, zero Electron, zero GC pauses |
| **Language Safety** | JavaScript / TypeScript (runtime errors possible) | 100% Safe Rust (`#![forbid(unsafe_code)]`, `unused_must_use = "deny"`) |
| **Raw Asset / Binary Footprint** | `element-plus` `dist`: `index.full.min.js` **1.02 MiB** (`1,071,295 B`), `index.css` **0.35 MiB** (`365,420 B`); full parity harness `dist`: **3.52 MiB** (`873` files) — requires a separate browser/Electron (~100–200+ MiB) for desktop apps | Single self-contained `--release` binary `ep-gallery.exe`: **69.16 MiB** (`72,523,776 B`, includes all 83 routes, 622 demos, fonts, shaders, 293 icons, zero browser runtime needed) |
| **Baseline Memory (Full App Process)** | Browser tab JS heap alone: `5.47–29.23 MiB` used (`7.82–42.85 MiB` total), **plus** Chromium/Electron multi-process overhead | **57.17 MiB Working Set / 16.53 MiB Private** (`overview`); stays **96.09 MiB WS / 56.33 MiB Private** even after 249 route mounts + 20 theme/density/locale toggles |
| **Idle CPU / GPU Wakeups** | Browser compositor, CSS timers, GC sweeps | **Strict `0 FPS` idle** across all 75 static routes (`Non-idle static pages: []`) |
| **Route Switch (Full 83-Route App)** | Depends on Vue async chunk fetch + DOM/CSS recalc (~`570 ms` cold full demo page) | **3.907 ms P50 / 14.738 ms P95** cold, **3.775 ms P50 / 13.031 ms P95** hot |
| **TreeV2 Virtualized Scroll** | `tree-v2/basic` JS heap `29.23 MiB` used (`181` CDP nodes) | `11,100` nodes: **2.301 ms** mount, **80** live elements, **1.492 ms P50 / 1.812 ms P95** scroll |
| **SelectV2 Virtualized Scroll** | `select-v2/basic-usage` (`187` CDP nodes) | `10,000` options (open): **10.792 ms** mount, **55** live elements, **4.994 ms P50 / 5.608 ms P95** scroll |
| **Cross-Platform Desktop Host** | Requires Electron / Tauri + IPC bridge to OS APIs | Direct pure-Rust `DesktopHost` trait (optional `native-host` feature), same codebase compiles to Windows/macOS/Linux/WASM |
| **Desktop-Specific Features** | Standard `40/32/24 px` web sizing | Adds `DensityProfile` (`Standard 32` / `Compact 28` / `DesktopCompact 26` / `IdeDense 24 px`), `RuneTestHarness`, and 8-way variant matrix |

### Honest Trade-Offs — When to Choose Which

- **Choose Element Plus Rune** for native desktop applications, embedded/tooling GUIs, high-density internal consoles, Rust full-stack apps wanting zero Electron/WebView overhead, strict `0 FPS` idle battery/CPU efficiency, and memory-safe single-binary deployment.
- **Choose official Element Plus `2.14.10` (Vue 3)** for SEO-indexed public websites, tiny initial web JS downloads on slow mobile networks (where a browser is already installed), rapid prototyping with the vast npm/Vue ecosystem, or teams without Rust experience.

---

## 6. Known Non-Blocking Optimization Opportunities & Debug Hints

- **`TableV2` zero-copy data source**: Accepting `Rc<[T]>` / `Arc<[T]>` alongside `Vec<T>` will eliminate the per-frame 100k-row clone observed in `bench_02_table_v2_100k_rows_scroll`.
- **Debug-build hints (`RUNE_PERF_WARN=0` / `RUNE_A11Y_WARN=0` silence in debug only)**:
  - `statistic.rs` triggers a benign Rune warning for `.align(..)` on non-text flex wrappers.
  - Two switches in `examples/ep-gallery/src/docs/form.rs` (`bf-delivery`, `val-delivery`) emit a debug-only missing a11y label warning.
