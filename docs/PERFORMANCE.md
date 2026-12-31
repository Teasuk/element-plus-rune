# Element Plus Rune `v0.1.1` — Performance, Memory & Parity Benchmark Report

This document records reproducible quantitative benchmarks for **Element Plus Rune (`v0.1.1`)** after the zero-copy `Rc` V2 data-source refactor and `[profile.release]` slimming, alongside **same-scale OS-process-tree measurements** for official **Element Plus `2.14.10`** (`vue@3.5.13` + Playwright Chromium).

All numbers below were measured directly on the hardware listed below — no synthetic estimates or extrapolations are presented as measured results.

## Test Environment & Reproduction

- **OS**: Microsoft Windows 11 专业工作站版
- **CPU**: AMD Ryzen 9 9950X3D 16-Core Processor
- **GPU**: AMD Radeon RX 9070 XT
- **Rust Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- **Upstream Web Reference**: `element-plus@2.14.10`, `vue@3.5.13`, `@element-plus/icons-vue@2.3.2`, Playwright Chromium (`headless=True`)
- **Rune Benchmark Profile**: `--profile test-quick` (`[optimized]`, headless `rune::Runtime` / `RuneTestHarness`), each benchmark executed in a clean isolated OS process via `--exact`
- **Rune Target**: [`examples/ep-gallery/tests/perf_bench.rs`](../examples/ep-gallery/tests/perf_bench.rs) (`#![forbid(unsafe_code)]`, marked `#[ignore]` in default sweeps)
- **Interactive Frame Budget**: `<= 16.6 ms` (60 FPS P95)

Reproduce:

```powershell
# Run each benchmark in an isolated process (matches reported numbers)
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_01_all_83_routes_cold_and_hot -- --ignored --nocapture --exact
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_02_table_v2_100k_rows_scroll -- --ignored --nocapture --exact
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_03_select_v2_10k_options_scroll -- --ignored --nocapture --exact
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_04_tree_v2_10k_nodes_scroll -- --ignored --nocapture --exact
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_05_core_routes_theme_and_resize_frames -- --ignored --nocapture --exact
cargo test --profile test-quick -p ep-gallery --test perf_bench bench_06_memory_store_gc_and_zero_fps_idle -- --ignored --nocapture --exact

# Slimmed release binary (opt-level = "s", lto = "thin", strip = "symbols")
cargo build --release -p ep-gallery
```

---

## 1. Same-Scale Comparison: Full OS Process Tree (Official Element Plus `2.14.10` vs Element Plus Rune)

Measured on the same Windows 11 workstation. **Both sides report full OS process-tree memory** (`WorkingSet64` and `PrivateMemorySize64` summed across all child processes for Chromium vs the single native Rune process).

| Runtime / Workload | OS Processes | Total Working Set (MiB) | Total Private Bytes (MiB) | Note |
| --- | ---: | ---: | ---: | --- |
| Official Element Plus `2.14.10` · `button/basic` | 4 | **227.43 MiB** | **98.81 MiB** | Browser + Renderer + GPU + utility |
| Official Element Plus `2.14.10` · `select-v2/basic-usage` | 4 | **237.66 MiB** | **108.54 MiB** | Single official demo page |
| Official Element Plus `2.14.10` · `table-v2/basic` (1,000 rows) | 4 | **252.36 MiB** | **117.62 MiB** | `1,117` CDP nodes, double-rAF scroll `33.4 ms` |
| Official Element Plus `2.14.10` · `tree-v2/basic` | 4 | **308.06 MiB** | **171.53 MiB** | JS heap alone `29.23 / 42.85 MiB` |
| **Element Plus Rune `v0.1.1` · `overview` (clean isolated)** | **1** | **29.18 MiB (`7.8×–10.6×` lower)** | **10.53 MiB (`9.4×–16.3×` lower)** | Full 83-route gallery ready |
| **Element Plus Rune `v0.1.1` · after `83×3` mounts + 20 toggles** | **1** | **88.42 MiB (`2.6×–3.5×` lower)** | **53.28 MiB (`1.9×–3.2×` lower)** | Includes font/CJK/293-SVG atlases & cached demos |

> Note: Single-tab V8 `JSHeapUsedSize` (`5.47–29.23 MiB`) excludes Chromium's multi-process browser/GPU/Blink/Skia overhead, which is why the earlier comparison underestimated the native gap. Measuring full OS process-tree memory compares apples to apples.

---

## 2. Zero-Copy `V2` Virtualization Benchmarks (`O(visible)` Rendering)

After refactoring `TableV2` (`TableV2Data<T>` with `Rc<[T]>` / `Rc<Vec<T>>` + zero-alloc `DisplayOrder::Identity`), `SelectV2` (`options_shared` + `Weak`-guarded `SelectV2FlatCache`), and `TreeV2` (`Rc<Vec<TreeV2Node>>` + `Weak`-guarded `TreeV2FlatMetaCache`):

| Workload | Dataset | Mount (Before → **After**) | Live Elements | Scroll 60f P50 (Before → **After**) | Scroll 60f P95 (Before → **After**) | Scroll Max | 60 FPS Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| **`TableV2` (fixed, 6 cols)** | **100,000 rows** (600k cells) | `41.751` → **`1.774 ms`** (**23.5×**) | **184** | `38.828` → **`1.242 ms`** (**31.3×**) | `41.266` → **`1.527 ms`** (**27.0×**) | `1.767 ms` | **PASS (`9.2%`)** |
| **`SelectV2` (popup open)** | **10,000 options** | `10.792` → **`1.534 ms`** (**7.0×**) | **55** | `4.994` → **`0.698 ms`** (**7.2×**) | `5.608` → **`0.935 ms`** (**6.0×**) | `1.100 ms` | **PASS (`5.6%`)** |
| **`TreeV2` (4-level, ~2,200 expanded)** | **11,100 nodes** | `2.301` → **`1.394 ms`** (**1.65×**) | **80** | `1.492` → **`0.823 ms`** (**1.81×**) | `1.812` → **`1.106 ms`** (**1.64×**) | `1.219 ms` | **PASS (`6.7%`)** |

---

## 3. All 83 Routes — Cold Mount vs Hot Revisit (`1280×820`)

Measures full-shell frame time (`ep_gallery::view`, including `ElApp::build`, layout, and paint prep) in `--profile test-quick` (`debug_assertions = true`, `opt-level = 1` on `ep-widgets`).

| Metric | Cold Mount (83 routes) | Hot Revisit (83 routes) |
| --- | ---: | ---: |
| **P50** | **4.739 ms** | **4.075 ms** |
| **P95** | **15.722 ms** | **13.692 ms** |
| **P99** | 29.671 ms | 19.992 ms |
| **Max** | 50.937 ms | 44.156 ms |
| **Max Step Jitter** | 38.203 ms | 31.748 ms |
| **Mean** | **7.081 ms** | **5.559 ms** |

Top-5 slowest routes (full gallery doc pages with 15–20+ live interactive demos mounted simultaneously):
- **Cold**: `table-v2` (`50.937 ms`), `cascader` (`29.671 ms`), `date-picker-panel` (`26.268 ms`), `image` (`16.126 ms`), `table` (`15.722 ms`)
- **Hot**: `table-v2` (`44.156 ms`), `cascader` (`19.992 ms`), `date-picker-panel` (`14.965 ms`), `table` (`14.812 ms`), `tree-v2` (`13.692 ms`)

---

## 4. Core Interactive Routes — Dark / Density / Locale Toggle (24 Frames Each)

| Route | P50 (ms) | P95 (ms) | Max (ms) | Mean (ms) | Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | :---: |
| `tabs` | **4.312** | **9.518** | 14.092 | 5.074 | **PASS** |
| `color-picker-panel` | **5.249** | **10.110** | 20.451 | 6.284 | **PASS** |
| `slider` | **4.819** | **10.158** | 14.372 | 5.452 | **PASS** |
| `form` | **8.685** | **13.928** | 21.098 | 8.873 | **PASS** |
| `date-picker` | **6.999** | **16.387** | 16.471 | 7.387 | **PASS** |
| `table` (multi-demo doc page) | 18.512 | 30.617 | 32.324 | 18.885 | Full doc rebuild in `test-quick` |

---

## 5. Isolated Memory RSS, `WidgetStore` GC, `TextEditPool` GC & `0-FPS` Idle Audit (`83×3` + 20 Toggles)

Run in a clean, isolated OS process (`--exact`, zero residue from `bench_02` 100k rows).

| Checkpoint | Working Set (MiB) | Private Bytes (MiB) | `WidgetStore` Active (Peak) | `TextEditPool` |
| --- | ---: | ---: | --- | ---: |
| Baseline (`overview`) | **29.18 MiB** | **10.53 MiB** | **0** | 0 |
| After Round 1 (`83×1`) | 83.69 MiB | 48.15 MiB | **0** (peak `273`) | **0** |
| After Round 2 (`83×2`) | 91.79 MiB | 59.59 MiB | **0** (peak `273`) | **0** |
| After Round 3 (`83×3`) | 94.32 MiB | 60.34 MiB | **0** (peak `273`) | **0** |
| After 20 Rapid Toggles | **88.42 MiB** | **53.28 MiB** | **0** (peak `273`) | **0** |
| **Delta Round 1 → Round 3** | **+10.63 MiB** | **+12.19 MiB** | **Flat peak `273`, 0 leaks** | **0 leaks** |

- **Round 1 top Private memory deltas (one-time caches & runtime atlases)**: `cascader (+23.3 MiB)`, `table-v2 (+22.1 MiB)`, `tree-v2 (+5.6 MiB)`, `image (+4.7 MiB)` (procedural offline `360×240` RGBA bitmaps), `button (+4.6 MiB)`.
- **`WidgetStore` & `TextEditPool` Reclamation**: Both returned to **`0`** after every single round and after all 20 toggles (`open_route` invokes `text_edits.gc_stale(&store)` with zero polling).
- **`0-FPS` Idle Audit**: **`Non-idle static pages (0): []`** across all 75 static routes (excluding the 8 routes that intentionally mount continuous spinners/striped-flow bars on initial load: `button`, `icon`, `loading`, `progress`, `select`, `select-v2`, `switch`, `table-v2`).

---

## 6. Binary & Asset Footprint (Before vs After `[profile.release]` Slimming)

| Artifact | Size | Contents |
| --- | ---: | --- |
| Official `element-plus@2.14.10` `dist` | `1.02 MiB` min JS + `0.35 MiB` CSS (`3.52 MiB` parity harness `dist`) | Requires a separate browser or Electron (~`100–200+ MiB`) to ship as desktop app |
| `ep-gallery.exe` (`--release`, default profile) | `69.16 MiB` (`72,523,776 B`) | Unstripped single-file native executable |
| **`ep-gallery.exe` (`--release`, `opt-level = "s"`, `lto = "thin"`, `strip = "symbols"`)** | **`56.43 MiB` (`59,170,816 B`, `-18.4%` / `-12.73 MiB`)** | Self-contained single native binary: all 83 routes, 622 demos, fonts, WGSL shaders, 293 icons, zero browser runtime |

---

## 7. Honest Trade-Offs — When to Choose Which

- **Choose Element Plus Rune** for native desktop applications, embedded/tooling GUIs, high-density consoles, Rust apps wanting zero Electron/WebView overhead (`7.8×–10.6×` lower OS WS than Chromium), sub-2ms 100k-row `TableV2` / 10k-option `SelectV2` / 11.1k-node `TreeV2` scrolling, strict `0 FPS` idle battery/CPU efficiency, and single-binary deployment (`56.43 MiB`).
- **Choose official Element Plus `2.14.10` (Vue 3)** for SEO-indexed public websites, tiny initial browser downloads on slow mobile networks (where a browser is already installed), rapid prototyping with the vast npm/Vue ecosystem, or teams without Rust experience.
