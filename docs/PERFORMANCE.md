# Element Plus Rune `v0.1.1` — Performance, Memory & Parity Benchmark Report

This document records reproducible, **apples-to-apples** quantitative benchmarks for **Element Plus Rune (`v0.1.1`)** vs official **Element Plus `2.14.10`** (`vue@3.5.13` + Playwright Chromium).

Every comparison row pairs **strictly identical metrics on strictly identical datasets**:
- **Memory vs Memory** (`MiB` full OS process-tree Working Set & Private Bytes)
- **Speed vs Speed** (`ms` mount & 60-step scroll latency without a 60 Hz VSync floor, verified row advancement)
- **Nodes vs Nodes** (live DOM elements / CDP nodes vs live Rune elements)
- **Internal Rune optimizations** (`v0.1.0` → `v0.1.1`) are reported separately in Section 3 so they never mix with the upstream comparison.

All numbers below were measured directly on the hardware listed below — no synthetic estimates or extrapolations are presented as measured results.

## Test Environment & Reproduction

- **OS**: Microsoft Windows 11 专业工作站版
- **CPU**: AMD Ryzen 9 9950X3D 16-Core Processor
- **GPU**: AMD Radeon RX 9070 XT (DirectX 12 native backend for live GUI runs)
- **Rust Toolchain**: `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- **Official Web Reference**: `element-plus@2.14.10` (`index.full.min.mjs` + `index.css`), `vue@3.5.13` (`vue.esm-browser.prod.js`), served locally over HTTP to a **fresh Playwright Chromium** browser (`headless=True`, `1280×820`) per workload; scroll latency measures `nextTick()` + forced layout (`getBoundingClientRect()`) with zero console errors and asserted visible row advancement (`Item #000000 → Item #000250`, `Option #00000 → Option #00315`, `Root 0 → Branch 3-3`).
- **Rune Benchmark Profiles**:
  - Headless benchmarks: `--profile test-quick` (`[optimized]`, `debug_assertions = true`, `opt-level = 1` on `ep-widgets`), each benchmark executed in a clean isolated OS process via `--exact`.
  - Live DX12 GUI memory & binary size: `--release` (`opt-level = "s"`, `lto = "thin"`, `strip = "symbols"`), `target/release/ep-gallery.exe` settled for 5 seconds on AMD Radeon RX 9070 XT.
- **Rune Target**: [`examples/ep-gallery/tests/perf_bench.rs`](../examples/ep-gallery/tests/perf_bench.rs) (`#![forbid(unsafe_code)]`, marked `#[ignore]` in default sweeps)
- **Interactive Frame Budget**: `<= 16.6 ms` (60 FPS P95)

Reproduce:

```powershell
# Run each Rune benchmark in an isolated OS process (matches reported numbers)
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

## 1. Full OS Process-Tree Memory Comparison (`MiB` vs `MiB`)

Measured on the same Windows 11 workstation at `1280×820`. **Both sides report full OS process-tree memory** (`WorkingSet64` and `PrivateMemorySize64` summed across every spawned Chromium child process vs the single native Rune process).

| Workload | Official Element Plus `2.14.10` (4 Chromium Procs) | Rune `v0.1.1` Headless (`test-quick`, 1 Proc) | Rune `v0.1.1` Live DX12 GUI (`--release`, 1 Proc) |
| --- | ---: | ---: | ---: |
| **Baseline** (`ElButton` group / `overview` light & dark) | **221.44 MiB** WS / **95.11 MiB** Priv *(JS heap `3.90 / 6.96`)* | **29.21 MiB** WS (**7.6×** lower) / **10.42 MiB** Priv (**9.1×** lower) | **107.68–110.86 MiB** WS (**2.0×–2.1×** lower) / **92.38–100.37 MiB** Priv *(PeakWS `129.10–134.93`)* |
| **`TableV2` (`100,000 × 6` rows)** | **307.08 MiB** WS / **165.84 MiB** Priv *(JS heap `21.63 / 57.59`)* | **60.55 MiB** WS (**5.1×** lower) / **42.20 MiB** Priv (**3.9×** lower) | **129.38 MiB** WS (**2.4×** lower) / **112.07 MiB** Priv (**1.5×** lower) *(full doc page)* |
| **`SelectV2` (`10,000` options, open)** | **247.59 MiB** WS / **116.27 MiB** Priv *(JS heap `9.43 / 18.06`)* | **31.40 MiB** WS (**7.9×** lower) / **12.28 MiB** Priv (**9.5×** lower) | **116.60 MiB** WS (**2.1×** lower) / **99.73 MiB** Priv (**1.2×** lower) *(full doc page)* |
| **`TreeV2` (`11,100` nodes, ~2,200 expanded)** | **257.23 MiB** WS / **126.67 MiB** Priv *(JS heap `15.36 / 29.68`)* | **27.82 MiB** WS (**9.2×** lower) / **8.70 MiB** Priv (**14.6×** lower) | **121.14 MiB** WS (**2.1×** lower) / **104.34 MiB** Priv (**1.2×** lower) *(full doc page)* |
| **Multi-view / Post-sweep** (12-view SPA / `83×3` + 20 toggles) | **281.93 MiB** WS / **142.45 MiB** Priv *(JS heap `7.57 / 35.71`)* | **87.80 MiB** WS (**3.2×** lower) / **50.85 MiB** Priv (**2.8×** lower) | — *(see Section 5 for GC audit)* |

> **Honest methodology notes:**
> - **Why V8 `JSHeapUsedSize` (`3.90–21.63 MiB`) is never compared directly against native `WorkingSet64`:** V8 heap omits Chromium's browser/renderer/GPU/utility processes, Blink DOM trees, and Skia/ANGLE buffers — understating real OS footprint (`221–307 MiB` WS) by ~`14×–56×`.
> - **Why Live DX12 GUI Private Bytes (`92–112 MiB`) exceed Headless (`8.7–42.2 MiB`):** Opening a live DX12 swapchain on AMD Radeon RX 9070 XT allocates GPU driver heaps, WGSL pipelines, and font/SVG atlases once at startup — yet total OS Working Set still stays **`2.0×–2.4×` lower** than Chromium's 4-process tree.

---

## 2. Same-Dataset Response Speed & Live Nodes Comparison (`ms` vs `ms`, `nodes` vs `nodes`)

Measured on the **exact same datasets** and scroll steps (all 60-step scroll runs verified visible row advancement). Official Element Plus ran production ESM bundles in Chromium; Element Plus Rune ran `--profile test-quick` (`debug_assertions = true`, `opt-level = 1` on `ep-widgets`).

| Workload (Identical Dataset) | Metric | Official Element Plus `2.14.10` (`vue@3.5.13`) | Element Plus Rune `v0.1.1` (`test-quick`) | Comparison |
| --- | --- | ---: | ---: | --- |
| **`TableV2`** (`100,000 × 6` rows, `1080×480`, fixed) | First Mount | `19.90 ms` *(>16.6 ms)* | **`1.71 ms`** | **11.7× faster** |
| | 60f Scroll (`P50 / P95 / Max`) | `1.40 / 2.90 / 4.90 ms` | **`1.15 / 1.48 / 1.51 ms`** | **1.2× P50 · 2.0× P95 · 3.3× Max** |
| | Live Elements / Nodes | `178–204` DOM (`957` CDP) | **`184`** elements | Both `O(visible)` |
| **`SelectV2`** (`10,000` options, open) | Open Mount | `36.50 ms` *(>16.6 ms)* | **`1.25 ms`** | **29.2× faster** |
| | 60f Scroll (`P50 / P95 / Max`) | `0.60 / 1.00 / 1.80 ms` | **`0.66 / 0.77 / 1.01 ms`** | **~Parity P50 · 1.3× P95 · 1.8× Max** |
| | Live Elements / Nodes | `53–57` DOM (`2,723` CDP) | **`55`** elements | Both `O(visible)` |
| **`TreeV2`** (`11,100` nodes, ~2,200 expanded, `h=320`) | First Mount | `19.60 ms` *(>16.6 ms)* | **`1.27 ms`** | **15.4× faster** |
| | 60f Scroll (`P50 / P95 / Max`) | `0.90 / 2.00 / 3.30 ms` | **`0.69 / 0.87 / 1.22 ms`** | **1.3× P50 · 2.3× P95 · 2.7× Max** |
| | Live Elements / Nodes | `107–119` DOM (`5,440` CDP) | **`80`** elements | Both `O(visible)` |

**Scroll verification (real virtualized DOM/state advance):**
- `TableV2` (`+240 / +180 px` alternating): `Item #000000` → `Item #000250` (`scrollToTop`)
- `SelectV2` (`+180 px`): `Option #00000 — Element Plus` → `Option #00315 — Element Plus` (`.el-vl__window`)
- `TreeV2` (`+160 px`): `Root 0` → `Branch 3-3` (`.el-vl__window`)

**In-App View Switching (honest scope note):**
- Official Vue 3 SPA switching between **12 single-demo views** (no page reload, 36 warm switches): **`1.20 ms P50 / 10.40 ms P95 / 13.20 ms Max`** (mean `2.79 ms`, at `281.93 MiB` WS).
- Element Plus Rune full **83-route multi-demo gallery** (mounting 5–20+ live demos + API/Token tables per page, `622` total demos): **`4.08 ms P50 / 13.69 ms P95`** hot and **`4.74 ms P50 / 15.72 ms P95`** cold (see Section 4).

---

## 3. Element Plus Rune Internal Optimization (`v0.1.0` `Vec<T>` → `v0.1.1` Zero-Copy `Rc` / `Weak`)

Reported separately from the upstream comparison. Refactoring `TableV2` (`TableV2Data<T>` with `Rc<[T]>` / `Rc<Vec<T>>` + zero-alloc `DisplayOrder::Identity`), `SelectV2` (`options_shared` + `Weak`-guarded `SelectV2FlatCache`), and `TreeV2` (`Rc<Vec<TreeV2Node>>` + `Weak`-guarded `TreeV2FlatMetaCache`) eliminated per-frame cloning:

| Workload | Mount (`v0.1.0` → **`v0.1.1`**) | Scroll 60f P50 (`v0.1.0` → **`v0.1.1`**) | Scroll 60f P95 (`v0.1.0` → **`v0.1.1`**) | Scroll Max | 60 FPS Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | :---: |
| **`TableV2` (100k × 6 rows)** | `41.751` → **`1.706 ms`** (**24.5×**) | `38.828` → **`1.145 ms`** (**33.9×**) | `41.266` → **`1.484 ms`** (**27.8×**) | `1.507 ms` | **PASS (`8.9%`)** |
| **`SelectV2` (10k options open)** | `10.792` → **`1.251 ms`** (**8.6×**) | `4.994` → **`0.663 ms`** (**7.5×**) | `5.608` → **`0.773 ms`** (**7.3×**) | `1.009 ms` | **PASS (`4.7%`)** |
| **`TreeV2` (11.1k nodes, 2.2k+ expanded)** | `2.301` → **`1.269 ms`** (**1.8×**) | `1.492` → **`0.690 ms`** (**2.2×**) | `1.812` → **`0.868 ms`** (**2.1×**) | `1.223 ms` | **PASS (`5.2%`)** |

---

## 4. All 83 Routes — Cold Mount vs Hot Revisit (`1280×820`)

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

## 5. Core Interactive Routes — Dark / Density / Locale Toggle (24 Frames Each)

| Route | P50 (ms) | P95 (ms) | Max (ms) | Mean (ms) | Budget (`<=16.6 ms`) |
| --- | ---: | ---: | ---: | ---: | :---: |
| `tabs` | **4.312** | **9.518** | 14.092 | 5.074 | **PASS** |
| `color-picker-panel` | **5.249** | **10.110** | 20.451 | 6.284 | **PASS** |
| `slider` | **4.819** | **10.158** | 14.372 | 5.452 | **PASS** |
| `form` | **8.685** | **13.928** | 21.098 | 8.873 | **PASS** |
| `date-picker` | **6.999** | **16.387** | 16.471 | 7.387 | **PASS** |
| `table` (multi-demo doc page) | 18.512 | 30.617 | 32.324 | 18.885 | Full doc rebuild in `test-quick` |

---

## 6. Isolated Memory RSS, `WidgetStore` GC, `TextEditPool` GC & `0-FPS` Idle Audit (`83×3` + 20 Toggles)

Run in a clean, isolated OS process (`--exact`, zero residue from `bench_02` 100k rows).

| Checkpoint | Working Set (MiB) | Private Bytes (MiB) | `WidgetStore` Active (Peak) | `TextEditPool` |
| --- | ---: | ---: | ---: | ---: |
| Baseline (`overview`) | **29.21 MiB** | **10.42 MiB** | **0** | 0 |
| After Round 1 (`83×1`) | 84.44 MiB | 48.54 MiB | **0** (peak `273`) | **0** |
| After Round 2 (`83×2`) | 92.34 MiB | 58.73 MiB | **0** (peak `273`) | **0** |
| After Round 3 (`83×3`) | 93.70 MiB | 58.96 MiB | **0** (peak `273`) | **0** |
| After 20 Rapid Toggles | **87.80 MiB** | **50.85 MiB** | **0** (peak `273`) | **0** |
| **Delta Round 1 → Round 3** | **+9.26 MiB** | **+10.43 MiB** | **Flat peak `273`, 0 leaks** | **0 leaks** |

- **Round 1 top Private memory deltas (one-time caches & runtime atlases)**: `cascader (+23.2 MiB)`, `table-v2 (+22.1 MiB)`, `select-v2 (+6.1 MiB)`, `tree-v2 (+5.8 MiB)`, `image (+5.3 MiB)` (procedural offline `360×240` RGBA bitmaps).
- **`WidgetStore` & `TextEditPool` Reclamation**: Both returned to **`0`** after every single round and after all 20 toggles (`open_route` invokes `text_edits.gc_stale(&store)` with zero polling).
- **`0-FPS` Idle Audit**: **`Non-idle static pages (0): []`** across all 75 static routes (excluding the 8 routes that intentionally mount continuous spinners/striped-flow bars on initial load: `button`, `icon`, `loading`, `progress`, `select`, `select-v2`, `switch`, `table-v2`).

---

## 7. Binary & Asset Footprint (Before vs After `[profile.release]` Slimming)

| Artifact | Size | Contents |
| --- | ---: | --- |
| Official `element-plus@2.14.10` `dist` | `1.02 MiB` min JS + `0.35 MiB` CSS (`3.52 MiB` parity harness `dist`) | Requires a separate browser or Electron (~`100–200+ MiB`) to ship as desktop app |
| `ep-gallery.exe` (`--release`, default profile) | `69.16 MiB` (`72,523,776 B`) | Unstripped single-file native executable |
| **`ep-gallery.exe` (`--release`, `opt-level = "s"`, `lto = "thin"`, `strip = "symbols"`)** | **`56.43 MiB` (`59,170,816 B`, `-18.4%` / `-12.73 MiB`)** | Self-contained single native binary: all 83 routes, 622 demos, fonts, WGSL shaders, 293 icons, zero browser runtime |

---

## 8. Honest Trade-Offs — When to Choose Which

- **Choose Element Plus Rune** for native desktop applications, embedded/tooling GUIs, high-density consoles, Rust apps wanting zero Electron/WebView overhead (`2.0×–2.4×` lower live DX12 OS WS, `5.1×–9.2×` lower headless WS than Chromium), `11.7×–29.2×` faster initial mount & tighter scroll P95/Max tail latency on 10k–100k virtualized datasets, strict `0 FPS` idle battery/CPU efficiency, and single-binary deployment (`56.43 MiB`).
- **Choose official Element Plus `2.14.10` (Vue 3)** for SEO-indexed public websites, tiny initial browser downloads on slow mobile networks (where a browser is already installed), rapid prototyping with the vast npm/Vue ecosystem, or teams without Rust experience.
