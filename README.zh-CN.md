<p align="center"><a href="https://teasuk.github.io/element-plus-rune/?locale=zh-CN"><img src="docs/assets/social-preview.png" alt="Element Plus Rune — 100% Safe Rust 原生 GPU 渲染 Element Plus 2.14.10" width="100%" /></a></p>

<h1 align="center">Element Plus Rune (<code>element-plus-rune</code>)</h1>

<p align="center">
  <strong>100% Safe Rust 原生 GPU 渲染 Element Plus <code>2.14.10</code> — 83 个画廊路由、605/605 官方示例全覆盖、293 枚同步图标与 81 份 1:1 冻结基线</strong><br />
  <sub><code>v0.1.1</code> · ~20.3 万行 <code>#![forbid(unsafe_code)]</code> · 零 Electron / 零 DOM / 零 WebView · 严格 <code>0 FPS</code> 静止 · DX12 / Metal / Vulkan / WebGPU (WASM)</sub>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <strong>简体中文</strong> ·
  <a href="https://teasuk.github.io/element-plus-rune/?locale=zh-CN"><strong>▶ 打开在线 WebGPU / WASM 演示</strong></a> ·
  <a href="https://github.com/Teasuk/element-plus-rune/releases/latest"><strong>⬇ 下载三端原生二进制 (Win / Mac / Linux)</strong></a>
</p>

<p align="center">
  <a href="https://github.com/Teasuk/element-plus-rune/stargazers"><img src="https://img.shields.io/github/stars/Teasuk/element-plus-rune?style=flat-square&color=409EFF&logo=github" alt="GitHub Stars" /></a>
  <a href="https://teasuk.github.io/element-plus-rune/?locale=zh-CN"><img src="https://img.shields.io/badge/在线体验-WebGPU%20%2F%20WASM-409EFF?style=flat-square&logo=webassembly&logoColor=white" alt="在线 Web Demo" /></a>
  <a href="https://github.com/Teasuk/element-plus-rune/releases/latest"><img src="https://img.shields.io/badge/Release-v0.1.1-67C23A?style=flat-square" alt="Release v0.1.1" /></a>
  <a href="#-一套代码跨平台交叉编译与原生-gpu-渲染"><img src="https://img.shields.io/badge/GPU-DX12%20%7C%20Metal%20%7C%20Vulkan%20%7C%20WebGPU-409EFF?style=flat-square" alt="原生 GPU 后端" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-2024%20Edition-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024" /></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Safety-100%25%20Safe%20Rust-67C23A?style=flat-square" alt="100% Safe Rust" /></a>
  <a href="#-完整组件矩阵v010"><img src="https://img.shields.io/badge/覆盖率-605%2F605%20官方示例%20(100%25)-E6A23C?style=flat-square" alt="605/605 官方示例" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-F56C6C?style=flat-square" alt="MIT License" /></a>
</p>

<p align="center">
  <a href="#-零安装在线试玩浏览器直连-webgpu--wasm">在线试玩</a> ·
  <a href="#-对比官方-element-plus-21410vue-3">对比原版</a> ·
  <a href="#-一套代码跨平台交叉编译与原生-gpu-渲染">跨平台</a> ·
  <a href="#-完整组件矩阵v011">组件矩阵</a> ·
  <a href="#-性能与内存亮点">性能摘要</a> ·
  <a href="#-应用与主题实机预览">实机预览</a> ·
  <a href="#-全部-82-个官方组件与设计令牌页快照">82 个组件</a> ·
  <a href="#-工作区架构">工作区架构</a> ·
  <a href="#-快速开始web-预览基准与快照">快速开始</a> ·
  <a href="CHANGELOG.md">更新日志</a>
</p>

> **非官方社区实现与商标免责声明：** **Element Plus Rune** 是基于 Rust / Rune 的独立社区实现，**与 Element Plus 团队及其维护者无任何隶属、赞助或官方背书关系**；"Element Plus" 及相关名称均为各自所有者的商标。库与应用界面展示的版本号统一来自 `env!("CARGO_PKG_VERSION")`（`0.1.1`），上游 **Element Plus `2.14.10`** 与 **`@element-plus/icons-vue` `v2.3.2`** 仅作为设计与行为对标基准。上游 MIT 版权与完整许可原文见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

---

## ▶ 零安装在线试玩（浏览器直连 WebGPU / WASM）

同一套 100% Safe Rust GPU 代码直接编译到浏览器 **WebGPU / WASM**（不支持 WebGPU 时自动无感回退 CPU），点击即可直达对应交互页面：

| 画廊页面 | 核心亮点 | 一键在线体验 |
| --- | --- | --- |
| **83 路由完整画廊** | 79 个交互组件、3 个设计令牌页，实时切换明暗主题、主色、尺寸、密度与语言 | [**打开完整画廊 →**](https://teasuk.github.io/element-plus-rune/?locale=zh-CN) |
| **暗色主题总览** | 原汁原味 `theme-chalk` 深色表面（基准 `#141414`、页面 `#0A0A0A`、浮层 `#1D1E1F`） | [**直达暗色模式 →**](https://teasuk.github.io/element-plus-rune/?scene=dark&locale=zh-CN) |
| **ConfigProvider 实验室** | 嵌套主题、语言、密度、`auto_insert_space` 与 `ComponentConfig` 覆盖 | [**打开实验室 →**](https://teasuk.github.io/element-plus-rune/?component=config-provider&locale=zh-CN) |
| **表单与校验 (Form)** | 规则校验、开关/单选、`InputOtp`、`InputTag`、`Mention`、`Cascader` 与 `Upload` | [**打开表单页 →**](https://teasuk.github.io/element-plus-rune/?component=form&dark=1&locale=zh-CN) |
| **取色器面板 (ColorPickerPanel)** | 二维 SV 渐变、矩形滑块游标、Hex 自动聚焦与透明度棋盘格 | [**打开取色器 →**](https://teasuk.github.io/element-plus-rune/?component=color-picker-panel&dark=1&locale=zh-CN) |
| **虚拟化表格 (`TableV2`)** | `AutoResizer`、固定列、动态行高、分组表头与 `O(可见行)` 虚拟滚动 | [**打开 TableV2 →**](https://teasuk.github.io/element-plus-rune/?component=table-v2&locale=zh-CN) |
| **293 枚官方 SVG 图标** | 完整 `@element-plus/icons-vue` `v2.3.2` 目录，支持搜索与点击复制名称 | [**浏览图标 →**](https://teasuk.github.io/element-plus-rune/?component=icon&locale=zh-CN) |

> 想体验满血原生帧率？前往 [**GitHub Releases**](https://github.com/Teasuk/element-plus-rune/releases/latest) 直接下载 **Windows (DX12)**、**macOS Apple Silicon (Metal)** 与 **Linux (Vulkan)** 预编译可执行文件。

---

## ⚖️ 对比官方 Element Plus `2.14.10`（Vue 3）

以下数据均在同一台 Windows 11 机器实测（`AMD Ryzen 9 9950X3D`、`AMD Radeon RX 9070 XT`、`rustc 1.100.0`、`1280×820`）。每行严格对齐**同一指标、同一数据集** —— 完整测试方法、Playwright 基线与 `v0.1.0 → v0.1.1` 内部优化记录详见 **[`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)**。

### A. 架构、完整 OS 进程树内存与分发体积（`MiB` 对 `MiB`）

| 对比维度 | 官方 Element Plus `2.14.10`（`vue@3.5.13`） | Element Plus Rune `v0.1.1`（Rust + Rune） |
| --- | --- | --- |
| **渲染架构** | 浏览器 DOM + CSS + V8 GC（桌面端依赖 Electron / WebView） | 原生 GPU（`DX12` / `Metal` / `Vulkan` / `WebGPU` WASM），零 DOM、零 Electron |
| **内存安全** | JS / TS 运行时 | 100% Safe Rust（`#![forbid(unsafe_code)]`、`unused_must_use = "deny"`） |
| **OS 进程数** | `4` 个 Chromium 进程 | **`1` 个原生进程** |
| **基线 OS 内存（Working Set）** | `221.44 MiB`（`ElButton` 组） | 实机 DX12：**`107.68–110.86 MiB`**（**低 `2.0×–2.1×`**）· 无头：**`29.21 MiB`**（**低 `7.6×`**） |
| **基线 OS 内存（Private Bytes）** | `95.11 MiB`（*仅 JS 堆：`3.90 MiB`*） | 实机 DX12：`92.38–100.37 MiB` · 无头：**`10.42 MiB`**（**低 `9.1×`**） |
| **`TableV2` 10 万行 OS 内存（WS / Priv）** | `307.08 MiB` WS / `165.84 MiB` Priv | 实机 DX12 文档页：**`129.38 / 112.07 MiB`**（**WS 低 `2.4×`**）· 无头：**`60.55 / 42.20 MiB`**（**WS 低 `5.1×`**） |
| **静态空闲帧率** | 浏览器合成器、CSS 定时器与 GC 回收 | 全部 75 个静态路由严格 **`0 FPS` 静止**（`Non-idle static pages: []`） |
| **桌面分发体积** | 浏览器 / Electron（~`100–200+ MiB`）+ `1.37 MiB` JS/CSS | **`56.43 MiB`** 单个瘦身 `--release` 二进制（`opt-level="s"`、`lto="thin"`、`strip="symbols"`） |
| **密度与宿主能力** | `40 / 32 / 24 px` 标准尺寸 + Electron/Tauri IPC | 新增 `DensityProfile`（`32 / 28 / 26 / 24 px`）+ 纯 Rust `DesktopHost` |

### B. 同数据集响应速度与活跃节点对比（`ms` 对 `ms`，`节点` 对 `节点`）

| 基准负载（完全相同的数据集） | 官方 Element Plus `2.14.10`（挂载 / 60f 滚动 `P50·P95·Max` / 节点） | Element Plus Rune `v0.1.1`（挂载 / 60f 滚动 `P50·P95·Max` / 元素） | 对比结论 |
| --- | --- | --- | --- |
| **`TableV2`**（`100,000 × 6` 行） | `19.90 ms` / `1.40 · 2.90 · 4.90 ms` / `178 DOM (957 CDP)` | **`1.71 ms`** / **`1.15 · 1.48 · 1.51 ms`** / **`184`** | **挂载快 `11.7×` · 滚动 P95 低 `2.0×` / Max 低 `3.3×`** |
| **`SelectV2`**（`10,000` 选项展开态） | `36.50 ms` / `0.60 · 1.00 · 1.80 ms` / `53 DOM (2,723 CDP)` | **`1.25 ms`** / **`0.66 · 0.77 · 1.01 ms`** / **`55`** | **挂载快 `29.2×` · P50 持平，P95 低 `1.3×` / Max 低 `1.8×`** |
| **`TreeV2`**（`11,100` 节点，约 2,200 展开） | `19.60 ms` / `0.90 · 2.00 · 3.30 ms` / `107 DOM (5,440 CDP)` | **`1.27 ms`** / **`0.69 · 0.87 · 1.22 ms`** / **`80`** | **挂载快 `15.4×` · 滚动 P95 低 `2.3×` / Max 低 `2.7×`** |

> 双方均测量框架挂载/更新 + 强制布局（不含 60 Hz VSync 等待），并校验了虚拟滚动后首行文本真实前进（`Item #000000 → #000250`、`Option #00000 → #00315`、`Root 0 → Branch 3-3`）。官方 Element Plus 使用生产 ESM 包，Rune 使用 `--profile test-quick`（开启 `debug_assertions`）。

**客观选型建议：**
- **选 Element Plus Rune**：原生桌面工具、高密度控制台/IDE、需要零 Electron/WebView 与严格 `0 FPS` 休眠的 Rust 工程、单二进制安全分发场景。
- **选官方 Element Plus `2.14.10`（Vue 3）**：需要 SEO 的公开网页、弱网移动浏览器超小首屏包体积、以及深度依赖 npm/Vue 生态的 Web 团队。

---

## 🌐 一套代码跨平台交叉编译与原生 GPU 渲染

| 平台 | 目标三元组 | GPU 后端 | 分发方式 |
| --- | --- | --- | --- |
| **Windows** | `x86_64-pc-windows-msvc` | DirectX 12 | 原生 `.exe`（[GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases)） |
| **macOS** | `aarch64-apple-darwin` | Metal | 原生 Apple Silicon 二进制（[GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases)） |
| **Linux** | `x86_64-unknown-linux-gnu` | Vulkan | 原生 Wayland/X11 二进制（[GitHub Releases](https://github.com/Teasuk/element-plus-rune/releases)） |
| **Web（浏览器）** | `wasm32-unknown-unknown` | WebGPU + 自动 CPU 回退 | 静态 WASM 产物（[GitHub Pages](https://teasuk.github.io/element-plus-rune/?locale=zh-CN)） |

---

## 📦 完整组件矩阵（`v0.1.1`）

共 **83 个画廊路由**（`Overview` + **79** 个交互组件 + **3** 个设计令牌页：`Border`、`Color`、`Typography`）、**605/605（`100.0%`）** 官方 Element Plus `2.14.10` 可见示例完整映射（Rune 示例共 `622` 个，`missing = 0`、`skipped = 0`），以及 **293** 枚同步的官方 SVG 图标（`ep-primitives` 内置 `98` 个核心图标）：

| 分类 | Feature Flag | 页面数 | 包含组件与设计令牌页 |
| --- | :---: | :---: | --- |
| [**基础组件 (Basic)**](#基础组件-12) | `basic` | **12** | `Button`, `Border`, `Color`, `Layout Container`, `Icon`, `Layout`, `Link`, `Text`, `Scrollbar`, `Space`, `Splitter`, `Typography` |
| [**配置组件 (Configuration)**](#配置组件-1) | `configuration` | **1** | `Config Provider` |
| [**表单组件 (Form)**](#表单组件-25) | `form` | **25** | `Autocomplete`, `Cascader`, `Checkbox`, `Color Picker Panel`, `Color Picker`, `Date Picker Panel`, `Date Picker`, `DateTime Picker`, `Form`, `Input`, `Input Number`, `Input Tag`, `Input OTP`, `Mention`, `Radio`, `Rate`, `Select`, `Virtualized Select`, `Slider`, `Switch`, `Time Picker`, `Time Select`, `Transfer`, `TreeSelect`, `Upload` |
| [**数据展示 (Data)**](#数据展示-23) | `data` | **23** | `Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image`, `Infinite Scroll`, `Pagination`, `Progress`, `Result`, `Skeleton`, `Table`, `Virtualized Table`, `Tag`, `Timeline`, `Tour`, `Tree`, `Virtualized Tree`, `Statistic`, `Segmented` |
| [**导航组件 (Navigation)**](#导航组件-9) | `navigation` | **9** | `Affix`, `Anchor`, `Backtop`, `Breadcrumb`, `Dropdown`, `Menu`, `Page Header`, `Steps`, `Tabs` |
| [**反馈组件 (Feedback)**](#反馈组件-10) | `feedback` | **10** | `Alert`, `Dialog`, `Drawer`, `Loading`, `Message`, `Message Box`, `Notification`, `Popconfirm`, `Popover`, `Tooltip` |
| [**其他组件 (Others)**](#其他组件-2) | `others` | **2** | `Divider`, `Watermark` |

---

## ⚡ 性能与内存亮点

使用 `--profile test-quick`（`[optimized]`）在 `examples/ep-gallery/tests/perf_bench.rs` 中无头实测，完整报告见 **[`docs/PERFORMANCE.md`](docs/PERFORMANCE.md)**：

| 基准负载 | P50 (ms) | P95 (ms) | 说明 |
| --- | ---: | ---: | --- |
| **全部 83 路由 — 冷挂载 / 热切换** | **4.739 / 4.075** | **15.722 / 13.692** | 多示例完整文档页（`test-quick`） |
| **`TableV2` 100,000 × 6 行滚动（60f）** | **1.145** | **1.484** | 仅 **184** 个活跃元素，隔离内存 `60.55 / 42.20 MiB` |
| **`TreeV2` 11,100 节点（2,200+ 展开）滚动（60f）** | **0.690** | **0.868** | 仅 **80** 个活跃元素，隔离内存 `27.82 / 8.70 MiB` |
| **`SelectV2` 10,000 选项（展开态）滚动（60f）** | **0.663** | **0.773** | 仅 **55** 个活跃元素，隔离内存 `31.40 / 12.28 MiB` |
| **内存与 GC（独立干净进程，`83×3` + 20 切换）** | — | — | 无头启动 **`29.21 MiB` WS / `10.42 MiB` Priv** · 实机 DX12 **`107.68–129.38 MiB` WS**；Store `0`、TextPool `0`、`0 FPS` 静止 |

---

## ✨ 核心特性与 1:1 自动化对照

- **原汁原味 `theme-chalk` 明暗生成引擎**：语义色（`#409EFF`、`#67C23A`、`#E6A23C`、`#F56C6C`、`#909399`）、精确 sRGB `color-mix` `light-1..9` / `dark-2` 色阶、暗色 `mix_overlay_color` 扁平化（`#141414` / `#0A0A0A` / `#1D1E1F`）、`ComponentSize`（`40 / 32 / 24 px`）、`DensityProfile`（`Standard 32` / `Compact 28` / `DesktopCompact 26` / `IdeDense 24 px`）、`CustomToken` 与等宽数字 `theme.font_tabular(size)`。
- **统一 `&UiCtx` + 零 `thread_local!` `WidgetStore`**：全组件统一 `pub fn build(self, cx: &UiCtx) -> El`，四层 `OverlayCollector`（`popups -> modals -> notifications -> messages`），4 帧宽限期 Epoch GC，纯 Rust `DesktopHost`（原生 OS 能力置于可选 `native-host`）。
- **惰性双语 `ElLocale`（`en-US` / `zh-CN`）+ `CustomLocale`**：默认文案在 `.build(cx)` 时从 `cx.locale()` 惰性解析（含日历星期/月份与 `first_day_of_week`）；WASM 版在未传 `?locale=` 时自动识别浏览器语言 `navigator.language`。
- **GPU 原生抗锯齿与原语复用**：等奇偶同心圆环 `ConcentricRing`、WGSL 4× RGSS `CircularArc`（`clock = false`），统一复用 `FieldChrome`、`FieldClearButton`、`PopperFrame`、`PopupDismiss`、`MenuSurfaceCard` / `MenuRow`、`CheckIndicator`、`OverlayScrollbar`、`SelectionModel` 与 `DragSession`。
- **双轨一致性治理（`tools/parity`）**：已完成全部 **81 个官方目录**的 Playwright（Element Plus `2.14.10`）vs Rune DX12 真实对照扫描并在 [`tools/parity/baselines/`](tools/parity/baselines/) 冻结 **81 份基线**：
  - **`605/605`（`100.0%`）** 官方示例映射（`Wave 0`: `18/18`、`P0`: `144/144`、`missing = 0`、`skipped = 0`）
  - **`overflow:` 警告**：`97 -> 0` · **`interaction-broken`**：`0` · 零问题通过场景：`2/605 -> 53/605` · `avg_pct_delta_e_gt_8`：`2.207% -> 1.943%`
  - **`parity check`**：PASSED（`81 baselined component(s)`），**`pytest`**：`43/43` 通过。

---

## 🖼️ 应用与主题实机预览

以下画面均由 Windows DX12 后端通过 `tools/capture_readme_snaps.py` 无头实机渲染截取：

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-light.png">
        <img src="docs/assets/showcase/overview-light.png" alt="组件总览 · 浅色主题" width="100%" />
      </a><br />
      <strong>组件总览 · 浅色主题 (Light)</strong><br />
      <sub>覆盖 7 大官方分类共 83 个路由，支持实时搜索与顶部全局主题切换</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-dark.png">
        <img src="docs/assets/showcase/overview-dark.png" alt="组件总览 · 深色主题" width="100%" />
      </a><br />
      <strong>组件总览 · 深色主题 (Dark)</strong><br />
      <sub>精确复刻 <code>theme-chalk</code> 暗色表面（<code>#141414</code> / <code>#0A0A0A</code> / <code>#1D1E1F</code>）</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-zh.png">
        <img src="docs/assets/showcase/overview-zh.png" alt="组件总览 · 简体中文" width="100%" />
      </a><br />
      <strong>双语国际化 · <code>zh-CN</code> 界面</strong><br />
      <sub>基于 <code>ElLocale::zh_cn()</code> 的惰性文案切换，覆盖壳层、表单与日历规则</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/overview-mobile.png">
        <img src="docs/assets/showcase/overview-mobile.png" alt="响应式窄屏视图 480x820" width="100%" />
      </a><br />
      <strong>响应式窄屏重构 (480×820)</strong><br />
      <sub>低于 <code>768px</code> 时侧边导航自动折叠为 <code>Drawer</code> 抽屉</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/color-tokens.png">
        <img src="docs/assets/showcase/color-tokens.png" alt="色彩设计令牌页" width="100%" />
      </a><br />
      <strong>设计令牌 · Color 色彩梯度</strong><br />
      <sub>纯 Rust IEC 61966-2-1 sRGB <code>color-mix</code> 明暗色阶实时生成</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/form-dark.png">
        <img src="docs/assets/showcase/form-dark.png" alt="Form 表单 · 暗色主题" width="100%" />
      </a><br />
      <strong>表单与校验 (Form) · 深色主题</strong><br />
      <sub>完整交互表单、对齐布局、开关/单选与校验提示</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/table-v2-light.png">
        <img src="docs/assets/showcase/table-v2-light.png" alt="TableV2 虚拟化表格" width="100%" />
      </a><br />
      <strong>虚拟化表格 <code>TableV2</code> + <code>AutoResizer</code></strong><br />
      <sub><code>O(visible)</code> 行渲染、固定列、分组表头与悬浮滚动条</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/showcase/color-picker-dark.png">
        <img src="docs/assets/showcase/color-picker-dark.png" alt="ColorPickerPanel · 暗色主题" width="100%" />
      </a><br />
      <strong>取色器面板 <code>ColorPickerPanel</code> · 深色主题</strong><br />
      <sub>二维 SV 渐变、矩形滑块游标、透明度棋盘格与实时 Hex 编辑</sub>
    </td>
  </tr>
</table>

---

## 🧩 全部 82 个官方组件与设计令牌页快照

收录全部 79 个 Element Plus `2.14.10` 官方交互组件与 3 个设计令牌页的 Windows DX12 实机渲染快照（加 `Overview` 共 **`83` 个路由**）。

<details>
<summary><strong>点击展开全部 82 张 DX12 组件与设计令牌快照（基础 · 配置 · 表单 · 数据 · 导航 · 反馈 · 其他）</strong></summary>

### 基础组件 (12)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/button.png">
        <img src="docs/assets/components/button.png" alt="Button (button)" width="100%" />
      </a><br />
      <strong>按钮</strong><br />
      <sub>Button · <code>button</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/border.png">
        <img src="docs/assets/components/border.png" alt="Border (border)" width="100%" />
      </a><br />
      <strong>边框</strong><br />
      <sub>Border · <code>border</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color.png">
        <img src="docs/assets/components/color.png" alt="Color (color)" width="100%" />
      </a><br />
      <strong>色彩</strong><br />
      <sub>Color · <code>color</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/container.png">
        <img src="docs/assets/components/container.png" alt="Layout Container (container)" width="100%" />
      </a><br />
      <strong>布局容器</strong><br />
      <sub>Layout Container · <code>container</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/icon.png">
        <img src="docs/assets/components/icon.png" alt="Icon (icon)" width="100%" />
      </a><br />
      <strong>图标</strong><br />
      <sub>Icon · <code>icon</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/layout.png">
        <img src="docs/assets/components/layout.png" alt="Layout (layout)" width="100%" />
      </a><br />
      <strong>布局</strong><br />
      <sub>Layout · <code>layout</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/link.png">
        <img src="docs/assets/components/link.png" alt="Link (link)" width="100%" />
      </a><br />
      <strong>链接</strong><br />
      <sub>Link · <code>link</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/text.png">
        <img src="docs/assets/components/text.png" alt="Text (text)" width="100%" />
      </a><br />
      <strong>文本</strong><br />
      <sub>Text · <code>text</code> · <code>since 2.3.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/scrollbar.png">
        <img src="docs/assets/components/scrollbar.png" alt="Scrollbar (scrollbar)" width="100%" />
      </a><br />
      <strong>滚动条</strong><br />
      <sub>Scrollbar · <code>scrollbar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/space.png">
        <img src="docs/assets/components/space.png" alt="Space (space)" width="100%" />
      </a><br />
      <strong>间距</strong><br />
      <sub>Space · <code>space</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/splitter.png">
        <img src="docs/assets/components/splitter.png" alt="Splitter (splitter)" width="100%" />
      </a><br />
      <strong>分隔面板</strong><br />
      <sub>Splitter · <code>splitter</code> · <code>since 2.10.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/typography.png">
        <img src="docs/assets/components/typography.png" alt="Typography (typography)" width="100%" />
      </a><br />
      <strong>排版</strong><br />
      <sub>Typography · <code>typography</code></sub>
    </td>
  </tr>
</table>

### 配置组件 (1)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/config-provider.png">
        <img src="docs/assets/components/config-provider.png" alt="Config Provider (config-provider)" width="100%" />
      </a><br />
      <strong>全局配置</strong><br />
      <sub>Config Provider · <code>config-provider</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 表单组件 (25)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/autocomplete.png">
        <img src="docs/assets/components/autocomplete.png" alt="Autocomplete (autocomplete)" width="100%" />
      </a><br />
      <strong>自动补全</strong><br />
      <sub>Autocomplete · <code>autocomplete</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/cascader.png">
        <img src="docs/assets/components/cascader.png" alt="Cascader (cascader)" width="100%" />
      </a><br />
      <strong>级联选择器</strong><br />
      <sub>Cascader · <code>cascader</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/checkbox.png">
        <img src="docs/assets/components/checkbox.png" alt="Checkbox (checkbox)" width="100%" />
      </a><br />
      <strong>多选框</strong><br />
      <sub>Checkbox · <code>checkbox</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker-panel.png">
        <img src="docs/assets/components/color-picker-panel.png" alt="Color Picker Panel (color-picker-panel)" width="100%" />
      </a><br />
      <strong>取色器面板</strong><br />
      <sub>Color Picker Panel · <code>color-picker-panel</code> · <code>since 2.11.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/color-picker.png">
        <img src="docs/assets/components/color-picker.png" alt="Color Picker (color-picker)" width="100%" />
      </a><br />
      <strong>取色器</strong><br />
      <sub>Color Picker · <code>color-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker-panel.png">
        <img src="docs/assets/components/date-picker-panel.png" alt="Date Picker Panel (date-picker-panel)" width="100%" />
      </a><br />
      <strong>日期选择器面板</strong><br />
      <sub>Date Picker Panel · <code>date-picker-panel</code> · <code>since 2.11.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/date-picker.png">
        <img src="docs/assets/components/date-picker.png" alt="Date Picker (date-picker)" width="100%" />
      </a><br />
      <strong>日期选择器</strong><br />
      <sub>Date Picker · <code>date-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/datetime-picker.png">
        <img src="docs/assets/components/datetime-picker.png" alt="DateTime Picker (datetime-picker)" width="100%" />
      </a><br />
      <strong>日期时间选择器</strong><br />
      <sub>DateTime Picker · <code>datetime-picker</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/form.png">
        <img src="docs/assets/components/form.png" alt="Form (form)" width="100%" />
      </a><br />
      <strong>表单</strong><br />
      <sub>Form · <code>form</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input.png">
        <img src="docs/assets/components/input.png" alt="Input (input)" width="100%" />
      </a><br />
      <strong>输入框</strong><br />
      <sub>Input · <code>input</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-number.png">
        <img src="docs/assets/components/input-number.png" alt="Input Number (input-number)" width="100%" />
      </a><br />
      <strong>数字输入框</strong><br />
      <sub>Input Number · <code>input-number</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-tag.png">
        <img src="docs/assets/components/input-tag.png" alt="Input Tag (input-tag)" width="100%" />
      </a><br />
      <strong>标签输入框</strong><br />
      <sub>Input Tag · <code>input-tag</code> · <code>since 2.9.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/input-otp.png">
        <img src="docs/assets/components/input-otp.png" alt="Input OTP (input-otp)" width="100%" />
      </a><br />
      <strong>验证码输入框</strong><br />
      <sub>Input OTP · <code>input-otp</code> · <code>since 2.14.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/mention.png">
        <img src="docs/assets/components/mention.png" alt="Mention (mention)" width="100%" />
      </a><br />
      <strong>提及</strong><br />
      <sub>Mention · <code>mention</code> · <code>since 2.8.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/radio.png">
        <img src="docs/assets/components/radio.png" alt="Radio (radio)" width="100%" />
      </a><br />
      <strong>单选框</strong><br />
      <sub>Radio · <code>radio</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/rate.png">
        <img src="docs/assets/components/rate.png" alt="Rate (rate)" width="100%" />
      </a><br />
      <strong>评分</strong><br />
      <sub>Rate · <code>rate</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select.png">
        <img src="docs/assets/components/select.png" alt="Select (select)" width="100%" />
      </a><br />
      <strong>选择器</strong><br />
      <sub>Select · <code>select</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/select-v2.png">
        <img src="docs/assets/components/select-v2.png" alt="Virtualized Select (select-v2)" width="100%" />
      </a><br />
      <strong>虚拟化选择器</strong><br />
      <sub>Virtualized Select · <code>select-v2</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/slider.png">
        <img src="docs/assets/components/slider.png" alt="Slider (slider)" width="100%" />
      </a><br />
      <strong>滑块</strong><br />
      <sub>Slider · <code>slider</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/switch.png">
        <img src="docs/assets/components/switch.png" alt="Switch (switch)" width="100%" />
      </a><br />
      <strong>开关</strong><br />
      <sub>Switch · <code>switch</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-picker.png">
        <img src="docs/assets/components/time-picker.png" alt="Time Picker (time-picker)" width="100%" />
      </a><br />
      <strong>时间选择器</strong><br />
      <sub>Time Picker · <code>time-picker</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/time-select.png">
        <img src="docs/assets/components/time-select.png" alt="Time Select (time-select)" width="100%" />
      </a><br />
      <strong>时间选择</strong><br />
      <sub>Time Select · <code>time-select</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/transfer.png">
        <img src="docs/assets/components/transfer.png" alt="Transfer (transfer)" width="100%" />
      </a><br />
      <strong>穿梭框</strong><br />
      <sub>Transfer · <code>transfer</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-select.png">
        <img src="docs/assets/components/tree-select.png" alt="TreeSelect (tree-select)" width="100%" />
      </a><br />
      <strong>树形选择</strong><br />
      <sub>TreeSelect · <code>tree-select</code> · <code>since 2.1.8</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/upload.png">
        <img src="docs/assets/components/upload.png" alt="Upload (upload)" width="100%" />
      </a><br />
      <strong>上传</strong><br />
      <sub>Upload · <code>upload</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 数据展示 (23)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/avatar.png">
        <img src="docs/assets/components/avatar.png" alt="Avatar (avatar)" width="100%" />
      </a><br />
      <strong>头像</strong><br />
      <sub>Avatar · <code>avatar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/badge.png">
        <img src="docs/assets/components/badge.png" alt="Badge (badge)" width="100%" />
      </a><br />
      <strong>徽章</strong><br />
      <sub>Badge · <code>badge</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/calendar.png">
        <img src="docs/assets/components/calendar.png" alt="Calendar (calendar)" width="100%" />
      </a><br />
      <strong>日历</strong><br />
      <sub>Calendar · <code>calendar</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/card.png">
        <img src="docs/assets/components/card.png" alt="Card (card)" width="100%" />
      </a><br />
      <strong>卡片</strong><br />
      <sub>Card · <code>card</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/carousel.png">
        <img src="docs/assets/components/carousel.png" alt="Carousel (carousel)" width="100%" />
      </a><br />
      <strong>走马灯</strong><br />
      <sub>Carousel · <code>carousel</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/collapse.png">
        <img src="docs/assets/components/collapse.png" alt="Collapse (collapse)" width="100%" />
      </a><br />
      <strong>折叠面板</strong><br />
      <sub>Collapse · <code>collapse</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/descriptions.png">
        <img src="docs/assets/components/descriptions.png" alt="Descriptions (descriptions)" width="100%" />
      </a><br />
      <strong>描述列表</strong><br />
      <sub>Descriptions · <code>descriptions</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/empty.png">
        <img src="docs/assets/components/empty.png" alt="Empty (empty)" width="100%" />
      </a><br />
      <strong>空状态</strong><br />
      <sub>Empty · <code>empty</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/image.png">
        <img src="docs/assets/components/image.png" alt="Image (image)" width="100%" />
      </a><br />
      <strong>图片</strong><br />
      <sub>Image · <code>image</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/infinite-scroll.png">
        <img src="docs/assets/components/infinite-scroll.png" alt="Infinite Scroll (infinite-scroll)" width="100%" />
      </a><br />
      <strong>无限滚动</strong><br />
      <sub>Infinite Scroll · <code>infinite-scroll</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/pagination.png">
        <img src="docs/assets/components/pagination.png" alt="Pagination (pagination)" width="100%" />
      </a><br />
      <strong>分页</strong><br />
      <sub>Pagination · <code>pagination</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/progress.png">
        <img src="docs/assets/components/progress.png" alt="Progress (progress)" width="100%" />
      </a><br />
      <strong>进度条</strong><br />
      <sub>Progress · <code>progress</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/result.png">
        <img src="docs/assets/components/result.png" alt="Result (result)" width="100%" />
      </a><br />
      <strong>结果</strong><br />
      <sub>Result · <code>result</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/skeleton.png">
        <img src="docs/assets/components/skeleton.png" alt="Skeleton (skeleton)" width="100%" />
      </a><br />
      <strong>骨架屏</strong><br />
      <sub>Skeleton · <code>skeleton</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table.png">
        <img src="docs/assets/components/table.png" alt="Table (table)" width="100%" />
      </a><br />
      <strong>表格</strong><br />
      <sub>Table · <code>table</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/table-v2.png">
        <img src="docs/assets/components/table-v2.png" alt="Virtualized Table (table-v2)" width="100%" />
      </a><br />
      <strong>虚拟化表格</strong><br />
      <sub>Virtualized Table · <code>table-v2</code> · <code>since 2.2.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tag.png">
        <img src="docs/assets/components/tag.png" alt="Tag (tag)" width="100%" />
      </a><br />
      <strong>标签</strong><br />
      <sub>Tag · <code>tag</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/timeline.png">
        <img src="docs/assets/components/timeline.png" alt="Timeline (timeline)" width="100%" />
      </a><br />
      <strong>时间线</strong><br />
      <sub>Timeline · <code>timeline</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tour.png">
        <img src="docs/assets/components/tour.png" alt="Tour (tour)" width="100%" />
      </a><br />
      <strong>漫游式引导</strong><br />
      <sub>Tour · <code>tour</code> · <code>since 2.5.0</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree.png">
        <img src="docs/assets/components/tree.png" alt="Tree (tree)" width="100%" />
      </a><br />
      <strong>树形控件</strong><br />
      <sub>Tree · <code>tree</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tree-v2.png">
        <img src="docs/assets/components/tree-v2.png" alt="Virtualized Tree (tree-v2)" width="100%" />
      </a><br />
      <strong>虚拟化树形控件</strong><br />
      <sub>Virtualized Tree · <code>tree-v2</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/statistic.png">
        <img src="docs/assets/components/statistic.png" alt="Statistic (statistic)" width="100%" />
      </a><br />
      <strong>统计数值</strong><br />
      <sub>Statistic · <code>statistic</code> · <code>since 2.2.30</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/segmented.png">
        <img src="docs/assets/components/segmented.png" alt="Segmented (segmented)" width="100%" />
      </a><br />
      <strong>分段控制器</strong><br />
      <sub>Segmented · <code>segmented</code> · <code>since 2.7.0</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 导航组件 (9)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/affix.png">
        <img src="docs/assets/components/affix.png" alt="Affix (affix)" width="100%" />
      </a><br />
      <strong>固钉</strong><br />
      <sub>Affix · <code>affix</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/anchor.png">
        <img src="docs/assets/components/anchor.png" alt="Anchor (anchor)" width="100%" />
      </a><br />
      <strong>锚点</strong><br />
      <sub>Anchor · <code>anchor</code> · <code>since 2.6.0</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/backtop.png">
        <img src="docs/assets/components/backtop.png" alt="Backtop (backtop)" width="100%" />
      </a><br />
      <strong>回到顶部</strong><br />
      <sub>Backtop · <code>backtop</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/breadcrumb.png">
        <img src="docs/assets/components/breadcrumb.png" alt="Breadcrumb (breadcrumb)" width="100%" />
      </a><br />
      <strong>面包屑</strong><br />
      <sub>Breadcrumb · <code>breadcrumb</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dropdown.png">
        <img src="docs/assets/components/dropdown.png" alt="Dropdown (dropdown)" width="100%" />
      </a><br />
      <strong>下拉菜单</strong><br />
      <sub>Dropdown · <code>dropdown</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/menu.png">
        <img src="docs/assets/components/menu.png" alt="Menu (menu)" width="100%" />
      </a><br />
      <strong>菜单</strong><br />
      <sub>Menu · <code>menu</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/page-header.png">
        <img src="docs/assets/components/page-header.png" alt="Page Header (page-header)" width="100%" />
      </a><br />
      <strong>页头</strong><br />
      <sub>Page Header · <code>page-header</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/steps.png">
        <img src="docs/assets/components/steps.png" alt="Steps (steps)" width="100%" />
      </a><br />
      <strong>步骤条</strong><br />
      <sub>Steps · <code>steps</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tabs.png">
        <img src="docs/assets/components/tabs.png" alt="Tabs (tabs)" width="100%" />
      </a><br />
      <strong>标签页</strong><br />
      <sub>Tabs · <code>tabs</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

### 反馈组件 (10)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/alert.png">
        <img src="docs/assets/components/alert.png" alt="Alert (alert)" width="100%" />
      </a><br />
      <strong>提示</strong><br />
      <sub>Alert · <code>alert</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/dialog.png">
        <img src="docs/assets/components/dialog.png" alt="Dialog (dialog)" width="100%" />
      </a><br />
      <strong>对话框</strong><br />
      <sub>Dialog · <code>dialog</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/drawer.png">
        <img src="docs/assets/components/drawer.png" alt="Drawer (drawer)" width="100%" />
      </a><br />
      <strong>抽屉</strong><br />
      <sub>Drawer · <code>drawer</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/loading.png">
        <img src="docs/assets/components/loading.png" alt="Loading (loading)" width="100%" />
      </a><br />
      <strong>加载</strong><br />
      <sub>Loading · <code>loading</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message.png">
        <img src="docs/assets/components/message.png" alt="Message (message)" width="100%" />
      </a><br />
      <strong>消息提示</strong><br />
      <sub>Message · <code>message</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/message-box.png">
        <img src="docs/assets/components/message-box.png" alt="Message Box (message-box)" width="100%" />
      </a><br />
      <strong>消息弹出框</strong><br />
      <sub>Message Box · <code>message-box</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/notification.png">
        <img src="docs/assets/components/notification.png" alt="Notification (notification)" width="100%" />
      </a><br />
      <strong>通知</strong><br />
      <sub>Notification · <code>notification</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popconfirm.png">
        <img src="docs/assets/components/popconfirm.png" alt="Popconfirm (popconfirm)" width="100%" />
      </a><br />
      <strong>气泡确认框</strong><br />
      <sub>Popconfirm · <code>popconfirm</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/popover.png">
        <img src="docs/assets/components/popover.png" alt="Popover (popover)" width="100%" />
      </a><br />
      <strong>气泡卡片</strong><br />
      <sub>Popover · <code>popover</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/tooltip.png">
        <img src="docs/assets/components/tooltip.png" alt="Tooltip (tooltip)" width="100%" />
      </a><br />
      <strong>文字提示</strong><br />
      <sub>Tooltip · <code>tooltip</code></sub>
    </td>
  </tr>
</table>

### 其他组件 (2)

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/components/divider.png">
        <img src="docs/assets/components/divider.png" alt="Divider (divider)" width="100%" />
      </a><br />
      <strong>分割线</strong><br />
      <sub>Divider · <code>divider</code></sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/components/watermark.png">
        <img src="docs/assets/components/watermark.png" alt="Watermark (watermark)" width="100%" />
      </a><br />
      <strong>水印</strong><br />
      <sub>Watermark · <code>watermark</code> · <code>since 2.4.0</code></sub>
    </td>
  </tr>
</table>

</details>

---

## 🎨 Design Token 与快速示例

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

let ui = UiCtx::new(theme, ElLocale::zh_cn(), store.clone(), Rc::new(NoopHost));
let body = Button::new("主要按钮")
    .primary()
    .on_press(|st: &mut AppState| st.clicked += 1)
    .build(&ui);

ElApp::new(body).build(&ui)
```

---

## 📦 工作区架构

严格无环的 4-crate DAG 加上交互式画廊应用：

```text
ep-tokens ──► ep-primitives ──► ep-widgets ──► element-plus-rune ──► examples/ep-gallery
```

| Crate / 路径 | 职责 |
| --- | --- |
| [`crates/ep-tokens`](crates/ep-tokens) | 纯 Rust Element Plus `2.14.10` 令牌、IEC 61966-2-1 sRGB `color-mix` 明暗生成器、`ElSeedToken`、`ElTheme`、`ComponentSize`、`DensityProfile`、`CustomToken`、惰性 `ElLocale`（`en-US` / `zh-CN`）+ `CustomLocale`、断点与日历/时间值类型。 |
| [`crates/ep-primitives`](crates/ep-primitives) | 统一 `&UiCtx`、四层 `OverlayCollector`、`ElApp`、零 `thread_local!` 的帧级 GC `WidgetStore`、`DesktopHost`（`NoopHost` / `HeadlessHost`，可选 `native-host`）、`98` 核心图标、`ime`、`motion`、`dnd`、WGSL `CircularArc`、可复用 `primitives/*` 与 `testing`（`RuneTestHarness`）。 |
| [`crates/ep-widgets`](crates/ep-widgets) | 按分类 feature 门控的 Element Plus `2.14.10` 组件（`basic`、`configuration`、`form`、`data`、`navigation`、`feedback`、`others`）与通过 `tools/sync_ep_icons.py` 同步的 `293` 图标目录（`full-icons`）。 |
| [`crates/element-plus-rune`](crates/element-plus-rune) | 对外聚合门面、`prelude`、统一 `icons` 模块、`builtin_shaders()` 及 feature 矩阵重导出。 |
| [`examples/ep-gallery`](examples/ep-gallery) | 83 路由交互式组件画廊（`cdylib` + `rlib`，支持桌面与 `wasm32`），内置主题/尺寸/密度/语言控制、`dev-knobs`、响应式 `Drawer` 与 `perf_bench.rs`。 |
| [`docs/PERFORMANCE.md`](docs/PERFORMANCE.md) | 对比官方 Element Plus `2.14.10`（Vue 3 / Playwright）的量化性能与内存实测报告。 |
| [`tools/parity`](tools/parity/pyproject.toml) | Playwright vs DX12 1:1 自动化对照套件，含 **81 份冻结基线**。 |

### Cargo Feature 矩阵（`element-plus-rune`）

| Feature | 启用内容 | 说明 |
| --- | --- | --- |
| `default` | `widgets-full`, `full-icons` | 全量组件库与全部 `293` 枚同步官方图标。 |
| `widgets-full` | `basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others` | 启用全部 7 个官方组件分类。 |
| `basic` / `configuration` / `others` | 独立最小子集 | 按需裁剪依赖。 |
| `form` | `basic`, `feedback`, `ep-widgets/form` | 全部 25 个表单与选择器控件（含 `SelectV2`）。 |
| `data` | `basic`, `ep-widgets/data` | 全部 23 个数据展示控件（含 `Table`/`TableV2`、`Tree`/`TreeV2`、`Calendar`）。 |
| `navigation` | `basic`, `ep-widgets/navigation` | 全部 9 个导航组件（`Menu`、`Tabs`、`Steps`、`Dropdown` 等）。 |
| `feedback` | `basic`, `ep-widgets/feedback` | 全部 10 个反馈组件（`Dialog`、`Drawer`、`Message`、`Popover` 等）。 |
| `full-icons` | `ep-widgets/full-icons` | 完整 `293` 图标目录（关闭时仍内置 `98` 核心图标于 `ep-primitives`）。 |
| `native-host` | `ep-primitives/native-host`, `ep-widgets?/native-host` | 可选原生文件对话框/剪贴板适配器（`rune/native-file-dialog`，`#![forbid(unsafe_code)]`）。 |
| `testing` | `ep-primitives/testing`, `ep-widgets?/testing` | 导出 `element_plus_rune::testing`（`RuneTestHarness`、交互驱动、断言、8 向 `run_matrix`、`ScriptBuilder`）。 |

```toml
# Cargo.toml — 上游 `rune` 固定 Git 提交期间通过 Git 引入
element-plus-rune = { git = "https://github.com/Teasuk/element-plus-rune", tag = "v0.1.1" }

# 按需裁剪（如仅启用 Form + Data，不带 full-icons）
element-plus-rune = { git = "https://github.com/Teasuk/element-plus-rune", tag = "v0.1.1", default-features = false, features = ["form", "data"] }
```

> **终版验证状态**：`cargo check --workspace --all-targets`、全部 `12/12` Cargo feature 矩阵与 `wasm32-unknown-unknown` 均为 **`0` 警告**；**582/582** Rust 测试通过（含零拷贝 `TableV2` / `SelectV2` / `TreeV2` 回归测试），另有 **43/43** `tools/parity` `pytest` 测试与 `parity check`（`81 baselined component(s)`）全部通过。

---

## 🚀 快速开始、Web 预览、基准与快照

```powershell
# 1. 检查工作区、feature 矩阵与 WASM 目标
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --no-default-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --all-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p ep-gallery --target wasm32-unknown-unknown; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 2. 运行无头测试集（582/582）
cargo test --profile test-quick --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 3. 运行量化性能与内存基准
cargo test --profile test-quick -p ep-gallery --test perf_bench -- --ignored --nocapture --test-threads=1

# 4. 启动 83 路由交互画廊（含实时 dev-knobs 面板）
cargo run --profile test-quick -p ep-gallery --features dev-knobs

# 5. 本地构建并预览 Web（WASM / WebGPU）版（需安装 wasm-bindgen-cli 0.2.131）
python tools/build_web.py --dev --serve

# 6. 重新截取 8 张预览图、全部 82 张组件快照与顶部 Banner
cargo build --profile test-quick -p ep-gallery --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
.\tools\parity\.venv\Scripts\python.exe tools/capture_readme_snaps.py --jobs 4

# 7. 运行官方 Element Plus 2.14.10 对照校验（81 份冻结基线）
.\tools\parity\.venv\Scripts\python.exe -m parity manifest
.\tools\parity\.venv\Scripts\python.exe -m parity check
```

---

## 📄 开源协议、参与贡献与致谢

- 本项目基于 [MIT License](LICENSE) 开源。
- 第三方上游版权声明与完整许可原文（`Element Plus`、`@element-plus/icons-vue`、`Rune`）详见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。本项目为独立非官方实现，与 Element Plus 团队无隶属或背书关系，文中涉及的商标均归各自所有者所有。
- 欢迎提交 Issue 与 Pull Request — 详见 [CONTRIBUTING.md](CONTRIBUTING.md)。
- 设计语言、SCSS 令牌公式与官方 SVG 图标对齐 [Element Plus `2.14.10`](https://element-plus.org) 与 [`@element-plus/icons-vue` `v2.3.2`](https://github.com/element-plus/element-plus-icons)；原生 WGPU 渲染与运行时由 [Rune](https://github.com/anomalyco/rune) 驱动。
- 如果 `element-plus-rune` 对你有帮助，欢迎点亮一个 **Star**！
