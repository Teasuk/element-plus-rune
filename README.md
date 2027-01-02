<p align="center"><a href="https://teasuk.github.io/element-plus-rune/?locale=en-US"><img src="docs/assets/social-preview.png" alt="Element Plus Rune — Native GPU-Rendered Element Plus 2.14.10 in 100% Safe Rust" width="100%" /></a></p>

<h1 align="center">Element Plus Rune (<code>element-plus-rune</code>)</h1>

<p align="center">
  <strong>Native GPU-rendered Element Plus <code>2.14.10</code> in 100% Safe Rust — 83 gallery routes, 605/605 official demos, 293 synced icons &amp; 81 frozen 1:1 parity baselines</strong><br />
  <sub><code>v0.1.1</code> · ~203K LOC <code>#![forbid(unsafe_code)]</code> · Zero Electron / Zero DOM / Zero WebView · Strict <code>0 FPS</code> Idle · DX12 / Metal / Vulkan / WebGPU (WASM)</sub>
</p>

<p align="center">
  <strong>English</strong> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="https://teasuk.github.io/element-plus-rune/?locale=en-US"><strong>▶ Launch Live WebGPU / WASM Demo</strong></a> ·
  <a href="https://github.com/Teasuk/element-plus-rune/releases/latest"><strong>⬇ Download Native Binaries (Win / Mac / Linux)</strong></a>
</p>

<p align="center">
  <a href="https://github.com/Teasuk/element-plus-rune/stargazers"><img src="https://img.shields.io/github/stars/Teasuk/element-plus-rune?style=flat-square&color=409EFF&logo=github" alt="GitHub Stars" /></a>
  <a href="https://teasuk.github.io/element-plus-rune/?locale=en-US"><img src="https://img.shields.io/badge/Live%20Demo-WebGPU%20%2F%20WASM-409EFF?style=flat-square&logo=webassembly&logoColor=white" alt="Live Web Demo" /></a>
  <a href="https://github.com/Teasuk/element-plus-rune/releases/latest"><img src="https://img.shields.io/badge/Release-v0.1.1-67C23A?style=flat-square" alt="Release v0.1.1" /></a>
  <a href="#-cross-platform-compilation--native-gpu-backends"><img src="https://img.shields.io/badge/GPU-DX12%20%7C%20Metal%20%7C%20Vulkan%20%7C%20WebGPU-409EFF?style=flat-square" alt="Native GPU Backends" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Safety-100%25%20Safe%20Rust-67C23A?style=flat-square" alt="100% Safe Rust" /></a>
  <a href="#-complete-component-matrix-v010"><img src="https://img.shields.io/badge/Parity-605%2F605%20Demos%20(100%25)-E6A23C?style=flat-square" alt="605/605 Official Demos" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-F56C6C?style=flat-square" alt="MIT License" /></a>
</p>

<p align="center">
  <a href="#-try-it-live-in-your-browser-zero-install">Try Live</a> ·
  <a href="#-element-plus-rune-vs-official-element-plus-21410-vue-3">vs Official Vue</a> ·
  <a href="#-cross-platform-compilation--native-gpu-backends">Cross-Platform</a> ·
  <a href="#-complete-component-matrix-v011">Component Matrix</a> ·
  <a href="#-performance--memory-highlights">Performance</a> ·
  <a href="#-live-app-previews">Previews</a> ·
  <a href="#-all-82-official-components--design-tokens-showcase">All 82 Components</a> ·
  <a href="#-workspace-architecture">Architecture</a> ·
  <a href="#-quick-start-web-preview-benchmarks--snapshots">Quick Start</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

> **Unofficial Community Port &amp; Disclaimer:** **Element Plus Rune** is an independent Rust/Rune implementation and is **not affiliated with, sponsored by, or endorsed by** Element Plus or its maintainers. "Element Plus" and related names belong to their respective owners. Crate version (`0.1.1`) comes strictly from `env!("CARGO_PKG_VERSION")`; upstream **Element Plus `2.14.10`** and **`@element-plus/icons-vue` `v2.3.2`** serve as design/behavior parity targets. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for upstream MIT notices and full license texts.

---

## ▶ Try It Live in Your Browser (Zero Install)

Experience the exact same 100% Safe Rust GPU codebase running in your browser via **WebGPU / WASM** (with automatic CPU fallback where WebGPU is unavailable) — jump straight into any page:

| Gallery Page | Highlights | 1-Click Live Web Demo |
| --- | --- | --- |
| **Full 83-Route Gallery** | All 79 interactive components, 3 design token pages, live Light/Dark, Primary, Size, Density &amp; Locale switcher | [**Open Gallery →**](https://teasuk.github.io/element-plus-rune/?locale=en-US) |
| **Dark Mode Overview** | Authentic `theme-chalk` dark palette (`#141414` base, `#0A0A0A` page, `#1D1E1F` overlay) | [**Open Dark Mode →**](https://teasuk.github.io/element-plus-rune/?scene=dark&locale=en-US) |
| **ConfigProvider Lab** | Nested theme, locale, density, `auto_insert_space` &amp; `ComponentConfig` overrides | [**Launch Lab →**](https://teasuk.github.io/element-plus-rune/?component=config-provider&locale=en-US) |
| **Form &amp; Validation** | Rules, async status, `InputOtp`, `InputTag`, `Mention`, `Cascader` &amp; `Upload` | [**Launch Form →**](https://teasuk.github.io/element-plus-rune/?component=form&dark=1&locale=en-US) |
| **ColorPickerPanel &amp; DatePicker** | 2D SV gradient, rectangular slider thumbs, hex auto-focus &amp; localized calendars | [**Launch ColorPicker →**](https://teasuk.github.io/element-plus-rune/?component=color-picker-panel&dark=1&locale=en-US) |
| **Virtualized `TableV2`** | `AutoResizer`, fixed columns, dynamic heights, grouping headers &amp; `O(visible)` scrolling | [**Launch TableV2 →**](https://teasuk.github.io/element-plus-rune/?component=table-v2&locale=en-US) |
| **293 Official SVG Icons** | Full `@element-plus/icons-vue` `v2.3.2` catalog with live search &amp; click-to-copy | [**Browse Icons →**](https://teasuk.github.io/element-plus-rune/?component=icon&locale=en-US) |

> Prefer native desktop speed? Download prebuilt **Windows (DX12)**, **macOS Apple Silicon (Metal)**, and **Linux (Vulkan)** executables from [**GitHub Releases**](https://github.com/Teasuk/element-plus-rune/releases/latest).

---

## ⚖️ Element Plus Rune vs Official Element Plus `2.14.10` (Vue 3)

Measured on the same Windows 11 workstation (`AMD Ryzen 9 9950X3D`, `AMD Radeon RX 9070 XT`, `rustc 1.100.0`, `1280×820`). Every row compares **one identical metric on the exact same dataset** — full methodology, Playwright baseline, and `v0.1.0 → v0.1.1` internal optimization history live in **[`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)**.

### A. Architecture, Full OS Process-Tree Memory & Footprint (`MiB` vs `MiB`)

| Dimension | Official Element Plus `2.14.10` (`vue@3.5.13`) | Element Plus Rune `v0.1.1` (Rust + Rune) |
| --- | --- | --- |
| **Rendering Stack** | Browser DOM + CSS + V8 GC (or Electron / WebView) | Native GPU (`DX12` / `Metal` / `Vulkan` / `WebGPU` WASM), zero DOM, zero Electron |
| **Memory Safety** | JS / TS runtime | 100% Safe Rust (`#![forbid(unsafe_code)]`, `unused_must_use = "deny"`) |
| **OS Process Count** | `4` Chromium processes | **`1` native process** |
| **Baseline OS Memory (Working Set)** | `221.44 MiB` (`ElButton` group) | Live DX12: **`107.68–110.86 MiB`** (**`2.0×–2.1×` lower**) · Headless: **`29.21 MiB`** (**`7.6×` lower**) |
| **Baseline OS Memory (Private Bytes)** | `95.11 MiB` *(JS heap only: `3.90 MiB`)* | Live DX12: `92.38–100.37 MiB` · Headless: **`10.42 MiB`** (**`9.1×` lower**) |
| **`TableV2` 100k-Row OS Memory (WS / Priv)** | `307.08 MiB` WS / `165.84 MiB` Priv | Live DX12 doc: **`129.38 / 112.07 MiB`** (**`2.4×` lower WS**) · Headless: **`60.55 / 42.20 MiB`** (**`5.1×` lower WS**) |
| **Idle Frame Rate** | Browser compositor, CSS timers, GC sweeps | **Strict `0 FPS` idle** across all 75 static routes (`Non-idle static pages: []`) |
| **Desktop Footprint** | Browser / Electron (~`100–200+ MiB`) + `1.37 MiB` JS/CSS | **`56.43 MiB`** single slimmed `--release` binary (`opt-level="s"`, `lto="thin"`, `strip="symbols"`) |
| **Density &amp; Desktop Host** | `40 / 32 / 24 px` web sizes + Electron/Tauri IPC | Adds `DensityProfile` (`32 / 28 / 26 / 24 px`) + pure-Rust `DesktopHost` |

### B. Same-Dataset Response Speed & Live Nodes (`ms` vs `ms`, `nodes` vs `nodes`)

| Workload (Identical Dataset) | Official Element Plus `2.14.10` (`Mount` / `60f Scroll P50·P95·Max` / `DOM·CDP`) | Element Plus Rune `v0.1.1` (`Mount` / `60f Scroll P50·P95·Max` / `Elements`) | Comparison |
| --- | --- | --- | --- |
| **`TableV2`** (`100,000 × 6` rows) | `19.90 ms` / `1.40 · 2.90 · 4.90 ms` / `178 DOM (957 CDP)` | **`1.71 ms`** / **`1.15 · 1.48 · 1.51 ms`** / **`184`** | **Mount `11.7×` faster · Scroll P95 `2.0×` / Max `3.3×` lower** |
| **`SelectV2`** (`10,000` options open) | `36.50 ms` / `0.60 · 1.00 · 1.80 ms` / `53 DOM (2,723 CDP)` | **`1.25 ms`** / **`0.66 · 0.77 · 1.01 ms`** / **`55`** | **Mount `29.2×` faster · P50 parity, P95 `1.3×` / Max `1.8×` lower** |
| **`TreeV2`** (`11,100` nodes, ~2,200 expanded) | `19.60 ms` / `0.90 · 2.00 · 3.30 ms` / `107 DOM (5,440 CDP)` | **`1.27 ms`** / **`0.69 · 0.87 · 1.22 ms`** / **`80`** | **Mount `15.4×` faster · Scroll P95 `2.3×` / Max `2.7×` lower** |

> Both sides measure mount/reconciliation + forced layout without a 60 Hz VSync floor, with verified row advancement (`Item #000000 → #000250`, `Option #00000 → #00315`, `Root 0 → Branch 3-3`). Official Element Plus ran production ESM bundles; Rune ran `--profile test-quick` (`debug_assertions = true`).

**When to choose which:**
- **Element Plus Rune** shines for native desktop apps, engineering tools, high-density consoles, Rust teams avoiding Electron/WebView overhead, and single-binary deployment with strict `0 FPS` idle.
- **Official Element Plus `2.14.10` (Vue 3)** remains ideal for SEO-driven public websites, tiny initial browser downloads on slow mobile connections, and teams invested in the npm/Vue ecosystem.

---

## 🌐 Cross-Platform Compilation & Native GPU Backends

| Platform | Target Triple | GPU Backend | Distribution |
| --- | --- | --- | --- |
| **Windows** | `x86_64-pc-windows-msvc` | DirectX 12 | Native `.exe` via [GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases) |
| **macOS** | `aarch64-apple-darwin` | Metal | Native Apple Silicon binary via [GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases) |
| **Linux** | `x86_64-unknown-linux-gnu` | Vulkan | Native Wayland/X11 binary via [GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases) |
| **Web (Browser)** | `wasm32-unknown-unknown` | WebGPU + auto CPU fallback | Static WASM bundle live at [GitHub Pages](https://teasuk.github.io/element-plus-rune/?locale=en-US) |

---

## 📦 Complete Component Matrix (`v0.1.1`)

**83 gallery routes** (`Overview` + **79** interactive components + **3** design token pages: `Border`, `Color`, `Typography`), **605/605 (`100.0%`)** official Element Plus `2.14.10` demos mapped (`622` total Rune demos, `missing = 0`, `skipped = 0`), and **293** synced official SVG icons (`98` core icons built into `ep-primitives`):

| Category | Feature Flag | Pages | Components &amp; Token Pages |
| --- | :---: | :---: | --- |
| [**Basic**](#basic-12) | `basic` | **12** | `Button`, `Border`, `Color`, `Layout Container`, `Icon`, `Layout`, `Link`, `Text`, `Scrollbar`, `Space`, `Splitter`, `Typography` |
| [**Configuration**](#configuration-1) | `configuration` | **1** | `Config Provider` |
| [**Form**](#form-25) | `form` | **25** | `Autocomplete`, `Cascader`, `Checkbox`, `Color Picker Panel`, `Color Picker`, `Date Picker Panel`, `Date Picker`, `DateTime Picker`, `Form`, `Input`, `Input Number`, `Input Tag`, `Input OTP`, `Mention`, `Radio`, `Rate`, `Select`, `Virtualized Select`, `Slider`, `Switch`, `Time Picker`, `Time Select`, `Transfer`, `TreeSelect`, `Upload` |
| [**Data**](#data-23) | `data` | **23** | `Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image`, `Infinite Scroll`, `Pagination`, `Progress`, `Result`, `Skeleton`, `Table`, `Virtualized Table`, `Tag`, `Timeline`, `Tour`, `Tree`, `Virtualized Tree`, `Statistic`, `Segmented` |
| [**Navigation**](#navigation-9) | `navigation` | **9** | `Affix`, `Anchor`, `Backtop`, `Breadcrumb`, `Dropdown`, `Menu`, `Page Header`, `Steps`, `Tabs` |
| [**Feedback**](#feedback-10) | `feedback` | **10** | `Alert`, `Dialog`, `Drawer`, `Loading`, `Message`, `Message Box`, `Notification`, `Popconfirm`, `Popover`, `Tooltip` |
| [**Others**](#others-2) | `others` | **2** | `Divider`, `Watermark` |

---

## ⚡ Performance & Memory Highlights

Measured headlessly in `--profile test-quick` (`[optimized]`, `examples/ep-gallery/tests/perf_bench.rs`). Full report in **[`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)**:

| Workload | P50 (ms) | P95 (ms) | Notes |
| --- | ---: | ---: | --- |
| **All 83 Routes — Cold Mount / Hot Revisit** | **4.739 / 4.075** | **15.722 / 13.692** | Full multi-demo doc pages (`test-quick`) |
| **`TableV2` 100,000 × 6 rows scroll (60f)** | **1.145** | **1.484** | **184** live elements, `60.55 / 42.20 MiB` isolated |
| **`TreeV2` 11,100 nodes (2,200+ expanded) scroll (60f)** | **0.690** | **0.868** | **80** live elements, `27.82 / 8.70 MiB` isolated |
| **`SelectV2` 10,000 options (open) scroll (60f)** | **0.663** | **0.773** | **55** live elements, `31.40 / 12.28 MiB` isolated |
| **Memory &amp; GC (isolated process, `83×3` + 20 toggles)** | — | — | Headless start **`29.21 MiB` WS / `10.42 MiB` Priv** · Live DX12 **`107.68–129.38 MiB` WS**; Store `0`, TextPool `0`, `0 FPS` idle |

---

## ✨ Key Features & Automated 1:1 Parity

- **Authentic `theme-chalk` Light/Dark Generator**: Semantic bases (`#409EFF`, `#67C23A`, `#E6A23C`, `#F56C6C`, `#909399`), exact sRGB `color-mix` `light-1..9` / `dark-2` ramps, dark-mode `mix_overlay_color` flattening (`#141414` / `#0A0A0A` / `#1D1E1F`), `ComponentSize` (`Large 40px`, `Default 32px`, `Small 24px`), `DensityProfile` (`Standard 32`, `Compact 28`, `DesktopCompact 26`, `IdeDense 24px`), `CustomToken`, and tabular numerals (`theme.font_tabular(size)`).
- **Unified `&UiCtx` + Zero-`thread_local!` `WidgetStore`**: Single `pub fn build(self, cx: &UiCtx) -> El` signature, 4-tier `OverlayCollector` (`popups -> modals -> notifications -> messages`), frame-epoch GC with 4-frame grace window, and pure-Rust `DesktopHost` (optional `native-host` feature).
- **Lazy Bilingual `ElLocale` (`en-US` / `zh-CN`) + `CustomLocale`**: Default copy resolves lazily in `.build(cx)` from `cx.locale()` (including calendar weekday/month labels and `first_day_of_week`). WASM gallery automatically detects `navigator.language` when `?locale=` is omitted.
- **GPU-Native Circles &amp; Canonical Primitives**: Even-parity borderless `ConcentricRing` disks, WGSL 4× RGSS `CircularArc` (`clock = false`), and strict reuse of `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `MenuSurfaceCard` / `MenuRow`, `CheckIndicator`, `OverlayScrollbar`, `SelectionModel`, and `DragSession`.
- **Dual-Track Automated Parity (`tools/parity`)**: Real Playwright (Element Plus `2.14.10`) vs Rune DX12 comparison across all **81 official directories** with **81 frozen baselines** in [`tools/parity/baselines/`](tools/parity/baselines/):
  - **`605/605` (`100.0%`)** official demos mapped (`Wave 0`: `18/18`, `P0`: `144/144`, `missing = 0`, `skipped = 0`)
  - **`overflow:` warnings**: `97 -> 0` · **`interaction-broken`**: `0` · Clean zero-finding demos: `2/605 -> 53/605` · `avg_pct_delta_e_gt_8`: `2.207% -> 1.943%`
  - **`parity check`**: PASSED (`81 baselined component(s)`), **`pytest`**: `43/43` passed.

---

## 🖼️ Live App Previews

All previews below are rendered directly on Windows DX12 via headless `--snap` (`tools/capture_readme_snaps.py`):

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-light.png">
        <img src="docs/assets/showcase/overview-light.png" alt="Component Overview — Light Mode" width="100%" />
      </a><br />
      <strong>Component Overview · Light Theme</strong><br />
      <sub>83 routes across 7 official Element Plus categories with instant search &amp; live theme controls</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-dark.png">
        <img src="docs/assets/showcase/overview-dark.png" alt="Component Overview — Dark Mode" width="100%" />
      </a><br />
      <strong>Component Overview · Dark Theme</strong><br />
      <sub>Authentic <code>theme-chalk</code> dark surfaces (<code>#141414</code> / <code>#0A0A0A</code> / <code>#1D1E1F</code>)</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-zh.png">
        <img src="docs/assets/showcase/overview-zh.png" alt="Component Overview — zh-CN Locale" width="100%" />
      </a><br />
      <strong>Bilingual i18n · <code>zh-CN</code> Locale</strong><br />
      <sub>Lazy <code>ElLocale::zh_cn()</code> switching across shell chrome, labels, and calendars</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-mobile.png">
        <img src="docs/assets/showcase/overview-mobile.png" alt="Responsive Mobile View 480x820" width="100%" />
      </a><br />
      <strong>Responsive Mobile Layout (480×820)</strong><br />
      <sub>Side navigation automatically collapses into a <code>Drawer</code> below <code>768px</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/color-tokens.png">
        <img src="docs/assets/showcase/color-tokens.png" alt="Color Design Tokens" width="100%" />
      </a><br />
      <strong>Design Tokens · Color Scales</strong><br />
      <sub>IEC 61966-2-1 sRGB <code>color-mix</code> ramps generated directly in Rust</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/form-dark.png">
        <img src="docs/assets/showcase/form-dark.png" alt="Form Component — Dark Mode" width="100%" />
      </a><br />
      <strong>Form &amp; Validation · Dark Theme</strong><br />
      <sub>Complete interactive forms, labels, switches, radios, and validation states</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/table-v2-light.png">
        <img src="docs/assets/showcase/table-v2-light.png" alt="TableV2 Virtualized Data Table" width="100%" />
      </a><br />
      <strong>Virtualized <code>TableV2</code> + <code>AutoResizer</code></strong><br />
      <sub><code>O(visible)</code> row rendering, fixed columns, grouping headers &amp; overlay scrollbars</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/color-picker-dark.png">
        <img src="docs/assets/showcase/color-picker-dark.png" alt="ColorPickerPanel — Dark Mode" width="100%" />
      </a><br />
      <strong><code>ColorPickerPanel</code> · Dark Theme</strong><br />
      <sub>2D SV gradient, rectangular slider thumbs, alpha checkerboard &amp; live hex input</sub>
    </td>
  </tr>
</table>

---

## 🧩 All 82 Official Components & Design Tokens Showcase

Full DX12 snapshots for every official Element Plus `2.14.10` component and design token page (`79` interactive components + `3` token pages = **`82` pages**, plus `Overview` = **`83` routes**).

<details>
<summary><strong>Click to expand all 82 DX12 Component &amp; Design Token Snapshots (Basic · Configuration · Form · Data · Navigation · Feedback · Others)</strong></summary>

### Basic (12)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/button.png">
        <img src="docs/assets/components/button.png" alt="Button (button)" width="100%" />
      </a><br />
      <strong>Button</strong><br />
      <sub><code>button</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/border.png">
        <img src="docs/assets/components/border.png" alt="Border (border)" width="100%" />
      </a><br />
      <strong>Border</strong><br />
      <sub><code>border</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color.png">
        <img src="docs/assets/components/color.png" alt="Color (color)" width="100%" />
      </a><br />
      <strong>Color</strong><br />
      <sub><code>color</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/container.png">
        <img src="docs/assets/components/container.png" alt="Layout Container (container)" width="100%" />
      </a><br />
      <strong>Layout Container</strong><br />
      <sub><code>container</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/icon.png">
        <img src="docs/assets/components/icon.png" alt="Icon (icon)" width="100%" />
      </a><br />
      <strong>Icon</strong><br />
      <sub><code>icon</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/layout.png">
        <img src="docs/assets/components/layout.png" alt="Layout (layout)" width="100%" />
      </a><br />
      <strong>Layout</strong><br />
      <sub><code>layout</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/link.png">
        <img src="docs/assets/components/link.png" alt="Link (link)" width="100%" />
      </a><br />
      <strong>Link</strong><br />
      <sub><code>link</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/text.png">
        <img src="docs/assets/components/text.png" alt="Text (text)" width="100%" />
      </a><br />
      <strong>Text</strong><br />
      <sub><code>text</code> · <code>since 2.3.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/scrollbar.png">
        <img src="docs/assets/components/scrollbar.png" alt="Scrollbar (scrollbar)" width="100%" />
      </a><br />
      <strong>Scrollbar</strong><br />
      <sub><code>scrollbar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/space.png">
        <img src="docs/assets/components/space.png" alt="Space (space)" width="100%" />
      </a><br />
      <strong>Space</strong><br />
      <sub><code>space</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/splitter.png">
        <img src="docs/assets/components/splitter.png" alt="Splitter (splitter)" width="100%" />
      </a><br />
      <strong>Splitter</strong><br />
      <sub><code>splitter</code> · <code>since 2.10.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/typography.png">
        <img src="docs/assets/components/typography.png" alt="Typography (typography)" width="100%" />
      </a><br />
      <strong>Typography</strong><br />
      <sub><code>typography</code></sub>
    </td>
  </tr>
</table>

### Configuration (1)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/config-provider.png">
        <img src="docs/assets/components/config-provider.png" alt="Config Provider (config-provider)" width="100%" />
      </a><br />
      <strong>Config Provider</strong><br />
      <sub><code>config-provider</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Form (25)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/autocomplete.png">
        <img src="docs/assets/components/autocomplete.png" alt="Autocomplete (autocomplete)" width="100%" />
      </a><br />
      <strong>Autocomplete</strong><br />
      <sub><code>autocomplete</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/cascader.png">
        <img src="docs/assets/components/cascader.png" alt="Cascader (cascader)" width="100%" />
      </a><br />
      <strong>Cascader</strong><br />
      <sub><code>cascader</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/checkbox.png">
        <img src="docs/assets/components/checkbox.png" alt="Checkbox (checkbox)" width="100%" />
      </a><br />
      <strong>Checkbox</strong><br />
      <sub><code>checkbox</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker-panel.png">
        <img src="docs/assets/components/color-picker-panel.png" alt="Color Picker Panel (color-picker-panel)" width="100%" />
      </a><br />
      <strong>Color Picker Panel</strong><br />
      <sub><code>color-picker-panel</code> · <code>since 2.11.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker.png">
        <img src="docs/assets/components/color-picker.png" alt="Color Picker (color-picker)" width="100%" />
      </a><br />
      <strong>Color Picker</strong><br />
      <sub><code>color-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker-panel.png">
        <img src="docs/assets/components/date-picker-panel.png" alt="Date Picker Panel (date-picker-panel)" width="100%" />
      </a><br />
      <strong>Date Picker Panel</strong><br />
      <sub><code>date-picker-panel</code> · <code>since 2.11.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker.png">
        <img src="docs/assets/components/date-picker.png" alt="Date Picker (date-picker)" width="100%" />
      </a><br />
      <strong>Date Picker</strong><br />
      <sub><code>date-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/datetime-picker.png">
        <img src="docs/assets/components/datetime-picker.png" alt="DateTime Picker (datetime-picker)" width="100%" />
      </a><br />
      <strong>DateTime Picker</strong><br />
      <sub><code>datetime-picker</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/form.png">
        <img src="docs/assets/components/form.png" alt="Form (form)" width="100%" />
      </a><br />
      <strong>Form</strong><br />
      <sub><code>form</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input.png">
        <img src="docs/assets/components/input.png" alt="Input (input)" width="100%" />
      </a><br />
      <strong>Input</strong><br />
      <sub><code>input</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-number.png">
        <img src="docs/assets/components/input-number.png" alt="Input Number (input-number)" width="100%" />
      </a><br />
      <strong>Input Number</strong><br />
      <sub><code>input-number</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-tag.png">
        <img src="docs/assets/components/input-tag.png" alt="Input Tag (input-tag)" width="100%" />
      </a><br />
      <strong>Input Tag</strong><br />
      <sub><code>input-tag</code> · <code>since 2.9.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-otp.png">
        <img src="docs/assets/components/input-otp.png" alt="Input OTP (input-otp)" width="100%" />
      </a><br />
      <strong>Input OTP</strong><br />
      <sub><code>input-otp</code> · <code>since 2.14.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/mention.png">
        <img src="docs/assets/components/mention.png" alt="Mention (mention)" width="100%" />
      </a><br />
      <strong>Mention</strong><br />
      <sub><code>mention</code> · <code>since 2.8.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/radio.png">
        <img src="docs/assets/components/radio.png" alt="Radio (radio)" width="100%" />
      </a><br />
      <strong>Radio</strong><br />
      <sub><code>radio</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/rate.png">
        <img src="docs/assets/components/rate.png" alt="Rate (rate)" width="100%" />
      </a><br />
      <strong>Rate</strong><br />
      <sub><code>rate</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select.png">
        <img src="docs/assets/components/select.png" alt="Select (select)" width="100%" />
      </a><br />
      <strong>Select</strong><br />
      <sub><code>select</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select-v2.png">
        <img src="docs/assets/components/select-v2.png" alt="Virtualized Select (select-v2)" width="100%" />
      </a><br />
      <strong>Virtualized Select</strong><br />
      <sub><code>select-v2</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/slider.png">
        <img src="docs/assets/components/slider.png" alt="Slider (slider)" width="100%" />
      </a><br />
      <strong>Slider</strong><br />
      <sub><code>slider</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/switch.png">
        <img src="docs/assets/components/switch.png" alt="Switch (switch)" width="100%" />
      </a><br />
      <strong>Switch</strong><br />
      <sub><code>switch</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-picker.png">
        <img src="docs/assets/components/time-picker.png" alt="Time Picker (time-picker)" width="100%" />
      </a><br />
      <strong>Time Picker</strong><br />
      <sub><code>time-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-select.png">
        <img src="docs/assets/components/time-select.png" alt="Time Select (time-select)" width="100%" />
      </a><br />
      <strong>Time Select</strong><br />
      <sub><code>time-select</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/transfer.png">
        <img src="docs/assets/components/transfer.png" alt="Transfer (transfer)" width="100%" />
      </a><br />
      <strong>Transfer</strong><br />
      <sub><code>transfer</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-select.png">
        <img src="docs/assets/components/tree-select.png" alt="TreeSelect (tree-select)" width="100%" />
      </a><br />
      <strong>TreeSelect</strong><br />
      <sub><code>tree-select</code> · <code>since 2.1.8</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/upload.png">
        <img src="docs/assets/components/upload.png" alt="Upload (upload)" width="100%" />
      </a><br />
      <strong>Upload</strong><br />
      <sub><code>upload</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Data (23)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/avatar.png">
        <img src="docs/assets/components/avatar.png" alt="Avatar (avatar)" width="100%" />
      </a><br />
      <strong>Avatar</strong><br />
      <sub><code>avatar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/badge.png">
        <img src="docs/assets/components/badge.png" alt="Badge (badge)" width="100%" />
      </a><br />
      <strong>Badge</strong><br />
      <sub><code>badge</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/calendar.png">
        <img src="docs/assets/components/calendar.png" alt="Calendar (calendar)" width="100%" />
      </a><br />
      <strong>Calendar</strong><br />
      <sub><code>calendar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/card.png">
        <img src="docs/assets/components/card.png" alt="Card (card)" width="100%" />
      </a><br />
      <strong>Card</strong><br />
      <sub><code>card</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/carousel.png">
        <img src="docs/assets/components/carousel.png" alt="Carousel (carousel)" width="100%" />
      </a><br />
      <strong>Carousel</strong><br />
      <sub><code>carousel</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/collapse.png">
        <img src="docs/assets/components/collapse.png" alt="Collapse (collapse)" width="100%" />
      </a><br />
      <strong>Collapse</strong><br />
      <sub><code>collapse</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/descriptions.png">
        <img src="docs/assets/components/descriptions.png" alt="Descriptions (descriptions)" width="100%" />
      </a><br />
      <strong>Descriptions</strong><br />
      <sub><code>descriptions</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/empty.png">
        <img src="docs/assets/components/empty.png" alt="Empty (empty)" width="100%" />
      </a><br />
      <strong>Empty</strong><br />
      <sub><code>empty</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/image.png">
        <img src="docs/assets/components/image.png" alt="Image (image)" width="100%" />
      </a><br />
      <strong>Image</strong><br />
      <sub><code>image</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/infinite-scroll.png">
        <img src="docs/assets/components/infinite-scroll.png" alt="Infinite Scroll (infinite-scroll)" width="100%" />
      </a><br />
      <strong>Infinite Scroll</strong><br />
      <sub><code>infinite-scroll</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/pagination.png">
        <img src="docs/assets/components/pagination.png" alt="Pagination (pagination)" width="100%" />
      </a><br />
      <strong>Pagination</strong><br />
      <sub><code>pagination</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/progress.png">
        <img src="docs/assets/components/progress.png" alt="Progress (progress)" width="100%" />
      </a><br />
      <strong>Progress</strong><br />
      <sub><code>progress</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/result.png">
        <img src="docs/assets/components/result.png" alt="Result (result)" width="100%" />
      </a><br />
      <strong>Result</strong><br />
      <sub><code>result</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/skeleton.png">
        <img src="docs/assets/components/skeleton.png" alt="Skeleton (skeleton)" width="100%" />
      </a><br />
      <strong>Skeleton</strong><br />
      <sub><code>skeleton</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table.png">
        <img src="docs/assets/components/table.png" alt="Table (table)" width="100%" />
      </a><br />
      <strong>Table</strong><br />
      <sub><code>table</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table-v2.png">
        <img src="docs/assets/components/table-v2.png" alt="Virtualized Table (table-v2)" width="100%" />
      </a><br />
      <strong>Virtualized Table</strong><br />
      <sub><code>table-v2</code> · <code>since 2.2.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tag.png">
        <img src="docs/assets/components/tag.png" alt="Tag (tag)" width="100%" />
      </a><br />
      <strong>Tag</strong><br />
      <sub><code>tag</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/timeline.png">
        <img src="docs/assets/components/timeline.png" alt="Timeline (timeline)" width="100%" />
      </a><br />
      <strong>Timeline</strong><br />
      <sub><code>timeline</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tour.png">
        <img src="docs/assets/components/tour.png" alt="Tour (tour)" width="100%" />
      </a><br />
      <strong>Tour</strong><br />
      <sub><code>tour</code> · <code>since 2.5.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree.png">
        <img src="docs/assets/components/tree.png" alt="Tree (tree)" width="100%" />
      </a><br />
      <strong>Tree</strong><br />
      <sub><code>tree</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-v2.png">
        <img src="docs/assets/components/tree-v2.png" alt="Virtualized Tree (tree-v2)" width="100%" />
      </a><br />
      <strong>Virtualized Tree</strong><br />
      <sub><code>tree-v2</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/statistic.png">
        <img src="docs/assets/components/statistic.png" alt="Statistic (statistic)" width="100%" />
      </a><br />
      <strong>Statistic</strong><br />
      <sub><code>statistic</code> · <code>since 2.2.30</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/segmented.png">
        <img src="docs/assets/components/segmented.png" alt="Segmented (segmented)" width="100%" />
      </a><br />
      <strong>Segmented</strong><br />
      <sub><code>segmented</code> · <code>since 2.7.0</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Navigation (9)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/affix.png">
        <img src="docs/assets/components/affix.png" alt="Affix (affix)" width="100%" />
      </a><br />
      <strong>Affix</strong><br />
      <sub><code>affix</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/anchor.png">
        <img src="docs/assets/components/anchor.png" alt="Anchor (anchor)" width="100%" />
      </a><br />
      <strong>Anchor</strong><br />
      <sub><code>anchor</code> · <code>since 2.6.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/backtop.png">
        <img src="docs/assets/components/backtop.png" alt="Backtop (backtop)" width="100%" />
      </a><br />
      <strong>Backtop</strong><br />
      <sub><code>backtop</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/breadcrumb.png">
        <img src="docs/assets/components/breadcrumb.png" alt="Breadcrumb (breadcrumb)" width="100%" />
      </a><br />
      <strong>Breadcrumb</strong><br />
      <sub><code>breadcrumb</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dropdown.png">
        <img src="docs/assets/components/dropdown.png" alt="Dropdown (dropdown)" width="100%" />
      </a><br />
      <strong>Dropdown</strong><br />
      <sub><code>dropdown</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/menu.png">
        <img src="docs/assets/components/menu.png" alt="Menu (menu)" width="100%" />
      </a><br />
      <strong>Menu</strong><br />
      <sub><code>menu</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/page-header.png">
        <img src="docs/assets/components/page-header.png" alt="Page Header (page-header)" width="100%" />
      </a><br />
      <strong>Page Header</strong><br />
      <sub><code>page-header</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/steps.png">
        <img src="docs/assets/components/steps.png" alt="Steps (steps)" width="100%" />
      </a><br />
      <strong>Steps</strong><br />
      <sub><code>steps</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tabs.png">
        <img src="docs/assets/components/tabs.png" alt="Tabs (tabs)" width="100%" />
      </a><br />
      <strong>Tabs</strong><br />
      <sub><code>tabs</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### Feedback (10)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/alert.png">
        <img src="docs/assets/components/alert.png" alt="Alert (alert)" width="100%" />
      </a><br />
      <strong>Alert</strong><br />
      <sub><code>alert</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dialog.png">
        <img src="docs/assets/components/dialog.png" alt="Dialog (dialog)" width="100%" />
      </a><br />
      <strong>Dialog</strong><br />
      <sub><code>dialog</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/drawer.png">
        <img src="docs/assets/components/drawer.png" alt="Drawer (drawer)" width="100%" />
      </a><br />
      <strong>Drawer</strong><br />
      <sub><code>drawer</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/loading.png">
        <img src="docs/assets/components/loading.png" alt="Loading (loading)" width="100%" />
      </a><br />
      <strong>Loading</strong><br />
      <sub><code>loading</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message.png">
        <img src="docs/assets/components/message.png" alt="Message (message)" width="100%" />
      </a><br />
      <strong>Message</strong><br />
      <sub><code>message</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message-box.png">
        <img src="docs/assets/components/message-box.png" alt="Message Box (message-box)" width="100%" />
      </a><br />
      <strong>Message Box</strong><br />
      <sub><code>message-box</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/notification.png">
        <img src="docs/assets/components/notification.png" alt="Notification (notification)" width="100%" />
      </a><br />
      <strong>Notification</strong><br />
      <sub><code>notification</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popconfirm.png">
        <img src="docs/assets/components/popconfirm.png" alt="Popconfirm (popconfirm)" width="100%" />
      </a><br />
      <strong>Popconfirm</strong><br />
      <sub><code>popconfirm</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popover.png">
        <img src="docs/assets/components/popover.png" alt="Popover (popover)" width="100%" />
      </a><br />
      <strong>Popover</strong><br />
      <sub><code>popover</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tooltip.png">
        <img src="docs/assets/components/tooltip.png" alt="Tooltip (tooltip)" width="100%" />
      </a><br />
      <strong>Tooltip</strong><br />
      <sub><code>tooltip</code></sub>
    </td>
  </tr>
</table>

### Others (2)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/divider.png">
        <img src="docs/assets/components/divider.png" alt="Divider (divider)" width="100%" />
      </a><br />
      <strong>Divider</strong><br />
      <sub><code>divider</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/watermark.png">
        <img src="docs/assets/components/watermark.png" alt="Watermark (watermark)" width="100%" />
      </a><br />
      <strong>Watermark</strong><br />
      <sub><code>watermark</code> · <code>since 2.4.0</code></sub>
    </td>
  </tr>
</table>

</details>

---

## 🎨 Design Tokens & Quick Example

```rust
use std::rc::Rc;
use element_plus_rune::prelude::*;

let theme = ConfigProvider::new()
    .primary(hex(0x409EFF))
    .dark(false)
    .density(DensityProfile::Standard)
    .border_radius(4.0)
    .component_size(ComponentSize::Default)
    .resolve();

let ui = UiCtx::new(theme, ElLocale::en_us(), store.clone(), Rc::new(NoopHost));
let body = Button::new("Primary Action")
    .primary()
    .on_press(|st: &mut AppState| st.clicked += 1)
    .build(&ui);

ElApp::new(body).build(&ui)
```

---

## 📦 Workspace Architecture

Strict acyclic 4-crate DAG plus the interactive gallery app:

```text
ep-tokens ──► ep-primitives ──► ep-widgets ──► element-plus-rune ──► examples/ep-gallery
```

| Crate / Path | Responsibility |
| --- | --- |
| [`crates/ep-tokens`](crates/ep-tokens) | Pure-Rust Element Plus `2.14.10` tokens, IEC 61966-2-1 sRGB `color-mix` light/dark engine, `ElSeedToken`, `ElTheme`, `ComponentSize`, `DensityProfile`, `CustomToken`, lazy `ElLocale` (`en-US` / `zh-CN`) + `CustomLocale`, breakpoints, and calendar/time math. |
| [`crates/ep-primitives`](crates/ep-primitives) | Unified `&UiCtx`, 4-tier `OverlayCollector`, `ElApp`, zero-`thread_local!` `WidgetStore` with epoch GC, `DesktopHost` (`NoopHost` / `HeadlessHost`, optional `native-host`), `98` core icons, `ime`, `motion`, `dnd`, WGSL `CircularArc`, reusable `primitives/*`, and `testing` (`RuneTestHarness`). |
| [`crates/ep-widgets`](crates/ep-widgets) | Category-gated Element Plus `2.14.10` interactive components (`basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`) and the `293`-icon catalog (`full-icons`) synced via `tools/sync_ep_icons.py`. |
| [`crates/element-plus-rune`](crates/element-plus-rune) | Public umbrella facade, `prelude`, unified `icons` module, `builtin_shaders()`, and feature matrix re-exports. |
| [`examples/ep-gallery`](examples/ep-gallery) | Interactive 83-route gallery (`cdylib` + `rlib`, desktop &amp; `wasm32`) with live theme/size/density/locale controls, `dev-knobs`, responsive `Drawer`, and `perf_bench.rs`. |
| [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) | Quantitative benchmark report comparing Element Plus Rune against official Element Plus `2.14.10` (Vue 3 / Playwright). |
| [`tools/parity`](tools/parity/pyproject.toml) | Automated Playwright vs DX12 1:1 parity suite with **81 frozen baselines**. |

### Cargo Feature Matrix (`element-plus-rune`)

| Feature | Enables | Notes |
| --- | --- | --- |
| `default` | `widgets-full`, `full-icons` | Full component library and all `293` synced official icons. |
| `widgets-full` | `basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others` | All 7 official component categories. |
| `basic` / `configuration` / `others` | Individual subsets | Minimal builds pulling only what you use. |
| `form` | `basic`, `feedback`, `ep-widgets/form` | All 25 form controls, pickers &amp; `SelectV2`. |
| `data` | `basic`, `ep-widgets/data` | All 23 data controls, `Table`/`TableV2`, `Tree`/`TreeV2`, `Calendar`. |
| `navigation` | `basic`, `ep-widgets/navigation` | All 9 navigation widgets (`Menu`, `Tabs`, `Steps`, `Dropdown`, etc.). |
| `feedback` | `basic`, `ep-widgets/feedback` | All 10 feedback widgets (`Dialog`, `Drawer`, `Message`, `Popover`, etc.). |
| `full-icons` | `ep-widgets/full-icons` | Complete `293`-icon catalog (`98` core icons remain built into `ep-primitives` without it). |
| `native-host` | `ep-primitives/native-host`, `ep-widgets?/native-host` | Opt-in OS file/clipboard adapter (`rune/native-file-dialog`, `#![forbid(unsafe_code)]`). |
| `testing` | `ep-primitives/testing`, `ep-widgets?/testing` | Exposes `element_plus_rune::testing` (`RuneTestHarness`, drivers, assertions, 8-way `run_matrix`, `ScriptBuilder`). |

```toml
# Cargo.toml — install via Git while upstream `rune` is git-pinned
element-plus-rune = { git = "https://github.com/Teasuk/element-plus-rune", tag = "v0.1.1" }

# Or opt into a lightweight subset (e.g. Form + Data without full-icons)
element-plus-rune = { git = "https://github.com/Teasuk/element-plus-rune", tag = "v0.1.1", default-features = false, features = ["form", "data"] }
```

> **Verification status**: `0` compiler warnings across `cargo check --workspace --all-targets`, all `12/12` Cargo feature matrix combinations, and `wasm32-unknown-unknown`; **582/582** Rust tests pass (incl. zero-copy `TableV2` / `SelectV2` / `TreeV2` tests), plus **43/43** `tools/parity` `pytest` tests and `parity check` (`81 baselined component(s)`).

---

## 🚀 Quick Start, Web Preview, Benchmarks & Snapshots

```powershell
# 1. Check workspace, feature matrix & WASM target
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --no-default-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --all-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p ep-gallery --target wasm32-unknown-unknown; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 2. Run headless test suite (582/582)
cargo test --profile test-quick --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 3. Run quantitative performance & memory benchmarks
cargo test --profile test-quick -p ep-gallery --test perf_bench -- --ignored --nocapture --test-threads=1

# 4. Launch the interactive 83-route gallery with live dev-knobs panel
cargo run --profile test-quick -p ep-gallery --features dev-knobs

# 5. Build & serve Web (WASM / WebGPU) bundle locally (requires wasm-bindgen-cli 0.2.131)
python tools/build_web.py --dev --serve

# 6. Re-capture all DX12 showcase (8), component (82) snapshots & hero social banner
cargo build --profile test-quick -p ep-gallery --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
.\tools\parity\.venv\Scripts\python.exe tools/capture_readme_snaps.py --jobs 4

# 7. Run official Element Plus 2.14.10 parity checks (81 frozen baselines)
.\tools\parity\.venv\Scripts\python.exe -m parity manifest
.\tools\parity\.venv\Scripts\python.exe -m parity check
```

---

## 📄 License, Contributing & Acknowledgments

- Released under the [MIT License](LICENSE).
- Third-party upstream copyright notices and full license texts (`Element Plus`, `@element-plus/icons-vue`, `Rune`) are provided in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). This project is an independent, unofficial implementation not affiliated with or endorsed by Element Plus; all referenced trademarks belong to their respective owners.
- Contributions, bug reports, and ideas are welcome — see [CONTRIBUTING.md](CONTRIBUTING.md).
- Design language, SCSS token formulas, and official SVG icons are aligned with [Element Plus `2.14.10`](https://element-plus.org) and [`@element-plus/icons-vue` `v2.3.2`](https://github.com/element-plus/element-plus-icons); native WGPU rendering and runtime are powered by [Rune](https://github.com/anomalyco/rune).
- If `element-plus-rune` is useful to you, consider giving it a **Star**!
