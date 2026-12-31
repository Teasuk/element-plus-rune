# Element Plus Rune

[English](README.md) | **简体中文**

基于 [Rune](https://github.com/anomalyco/rune) 构建的原生 GPU 渲染 **Element Plus** 组件库，采用纯 Rust 实现（`edition = "2024"`，`#![forbid(unsafe_code)]`）。

- **Crate 版本**：`v0.1.0`（源自 [`Cargo.toml`](Cargo.toml) 的 `workspace.package.version`）
- **对标基准**：官方 **Element Plus `2.14.10`** 与 **`@element-plus/icons-vue` `v2.3.2`**
- **开源协议**：MIT
- **Scope A 范围**：83 个画廊路由（`Overview` + 79 个交互组件 + 3 个设计令牌页：`Border`、`Color`、`Typography`）、81 个上游示例目录（`tools/parity` 跟踪 `605` 个 `.vue` 示例），以及 `293` 个同步的官方 SVG 图标（其中 `98` 个核心图标内置于 `ep-primitives`）

> 库与应用界面中展示的版本号统一来自 `env!("CARGO_PKG_VERSION")`（`0.1.0`）；上游 `2.14.10` 仅作为设计与交互对标基准，绝不冒用为本仓库 crate 版本号。

## 工作区架构

严格无环的 4-crate DAG 加上交互式画廊应用：

```text
ep-tokens ──► ep-primitives ──► ep-widgets ──► element-plus-rune ──► examples/ep-gallery
```

| Crate / 应用 | 职责 |
| --- | --- |
| [`crates/ep-tokens`](crates/ep-tokens) | 纯 Rust Element Plus `2.14.10` 设计令牌、IEC 61966-2-1 sRGB 查找表与 `color-mix` 明暗色阶生成器、`ElSeedToken`、`ElTheme`、`ComponentSize`、`DensityProfile`、`CustomToken`、惰性 `ElLocale`（`en-US` / `zh-CN`）+ `CustomLocale`、断点与日历/时间值类型。 |
| [`crates/ep-primitives`](crates/ep-primitives) | 统一 `&UiCtx`、四层 `OverlayCollector`、`ElApp`、零 `thread_local!` 的帧级 Epoch GC `WidgetStore`、`DesktopHost`（`NoopHost` / `HeadlessHost`，可选 `native-host`）、`98` 个核心官方图标（`core_icons`）、`ime`、`motion`、`dnd`、WGSL `CircularArc`、可复用 `primitives/*` 以及 `testing`（`RuneTestHarness`）。 |
| [`crates/ep-widgets`](crates/ep-widgets) | 按分类 feature 门控的 Element Plus `2.14.10` 交互组件（`basic`、`configuration`、`form`、`data`、`navigation`、`feedback`、`others`），以及通过 `tools/sync_ep_icons.py` 从 `@element-plus/icons-vue` `v2.3.2` 同步的可选 `293` 图标目录（`full-icons`）。 |
| [`crates/element-plus-rune`](crates/element-plus-rune) | 对外聚合门面（umbrella facade）、`prelude`、统一 `icons` 模块、`builtin_shaders()` 及完整 feature 矩阵重导出。 |
| [`examples/ep-gallery`](examples/ep-gallery) | 83 路由交互式组件画廊（`cdylib` + `rlib`，支持桌面 DX12 与 `wasm32` 目标），内置明暗主题、主色、尺寸、密度与语言实时切换，文档文本可选中复制，宽度低于 `768px` 时侧边栏自动折叠为 `Drawer`。 |

## 核心架构亮点

- **内存安全与严格 Lint**：工作区强制 `#![forbid(unsafe_code)]` 与 `unused_must_use = "deny"`，并固定 `anomalyco/rune` 提交版本（`1bdd76cff6eb87317b854ca6e9db1b7e2a9671db`）。
- **统一 `&UiCtx` + 四层 `OverlayCollector`**：所有组件遵循单一签名 `pub fn build(self, cx: &UiCtx) -> El`。浮层通过 `cx.push_popup` / `cx.push_modal` / `cx.push_notification` / `cx.push_message` 发射，由 `ElApp::new(body).build(&cx)` 按 `popups -> modals -> notifications -> messages` 的 z-order 统一排空。子树可通过 `cx.with_theme(...)`、`cx.with_locale(...)`、`cx.with_host(...)` 与 `cx.with_scope(...)` 派生局部覆盖。
- **零 `thread_local!` 的 `WidgetStore`（Epoch GC）**：生产代码不使用 `thread_local!` 组件缓存。`WidgetStore` 句柄存放在应用状态 `S` 中，以 `(cx.scope(), key, TypeId)` 为键隔离实例；`ElApp::build(&cx)` / `cx.finish_frame()` 推进帧代次，在 4 帧宽限期后回收未挂载条目（保活容器可使用 `preserve_scope` / `release_scope`）。
- **纯 Rust `DesktopHost`（可选 `native-host`）**：文件/目录选择、剪贴板与窗口动作全部经由 `cx.host()` 调度。默认构建使用 `NoopHost` 或可脚本化的 `HeadlessHost`，不链接阻塞式 OS 对话框库；原生系统适配（`NativeHost` / `RuneNativeHost`）置于可选 `native-host` feature 后（`rune/native-file-dialog`）。
- **原汁原味的 `theme-chalk` 明暗生成 + `DensityProfile`**：
  - 语义基准色：primary `#409EFF`、success `#67C23A`、warning `#E6A23C`、danger/error `#F56C6C`、info `#909399`。
  - 浅色模式：`light-1..9` 混向 `#FFFFFF`，`dark-2` 混向 `#000000`；深色模式（基准 `#141414`、页面 `#0A0A0A`、浮层 `#1D1E1F`）：`light-1..9` 混向 `#141414`，`dark-2` 混向 `#FFFFFF`，中性半透明色阶经 `mix_overlay_color` 扁平化。
  - 支持 `ComponentSize`（`Large 40px`、`Default 32px`、`Small 24px`）与桌面端 `DensityProfile`（`Standard 32px`、`Compact 28px`、`DesktopCompact 26px`、`IdeDense 24px`），等宽数字通过 `theme.font_tabular(size)`（`'tnum' 1`）渲染。
- **惰性 `ElLocale`（`en-US` / `zh-CN`）+ `CustomLocale`**：组件默认文案保存为 `Option<String>`，在 `.build(cx)` 时按 `cx.locale()` 惰性解析（含日历星期/月份与 `first_day_of_week` 规则）。业务扩展实现 `CustomLocale::for_locale(lang_tag)` 并通过 `cx.locale_ext::<T>()` 读取。
- **GPU 原生抗锯齿圆形与圆弧**：圆形描边/选中态（`Radio`、`Slider`、`ColorPicker`、`Timeline`、色块）采用等奇偶同心无边框圆盘（`ConcentricRing`）。圆形进度/加载/倒计时圆弧复用 `CircularArc`（WGSL 4x RGSS `sd_arc` 着色器，`clock = false`，静态 0 FPS 待机）。
- **`O(visible)` 虚拟化 `V2` 组件**：`SelectV2`、`TreeV2` 与 `TableV2`（配合 `AutoResizer`）按可见行复杂度渲染，配备双轴 `OverlayScrollbar`，静态保持 0 FPS 空闲。
- **原语复用与零漂移交互**：组件统一复用 `FieldChrome`、`FieldClearButton`、`PopperFrame`、`PopupDismiss`、`PopupTriggerController`、`MenuSurfaceCard` / `MenuRow` / `MenuRowPalette` / `MenuFocusState`、`CheckIndicator`、`OverlayScrollbar`、`SelectionModel`、`DragSession`、`IconSource`、`Slot` 与 `PartModifiers<P>`。所有拖拽在 `Phase::Down` 保存起始态并支持 Escape 回滚；静态页面保持 0 FPS 待机。

## Cargo Feature 矩阵（`element-plus-rune`）

| Feature | 启用内容 | 说明 |
| --- | --- | --- |
| `default` | `widgets-full`, `full-icons` | 全量组件库与全部 `293` 个同步官方图标。 |
| `widgets-full` | `basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`, `ep-widgets/widgets-full` | 启用全部 7 个官方组件分类。 |
| `basic` | `__widgets`, `ep-widgets/basic` | 基础布局、按钮、图标、链接、滚动条、间距、分隔面板、文本与排版辅助组件。 |
| `configuration` | `__widgets`, `ep-widgets/configuration` | `ConfigProvider` 及配置相关组件。 |
| `form` | `basic`, `feedback`, `ep-widgets/form` | 输入框、选择器、表单控件、`Form`、`Upload`、`Transfer`、`Cascader`、`SelectV2`。 |
| `data` | `basic`, `ep-widgets/data` | `Table`/`TableV2`、`Tree`/`TreeV2`、`Calendar`、`Pagination`、`Progress`、`Image` 等。 |
| `navigation` | `basic`, `ep-widgets/navigation` | `Affix`、`Anchor`、`Backtop`、`Breadcrumb`、`Dropdown`、`Menu`、`PageHeader`、`Steps`、`Tabs`。 |
| `feedback` | `basic`, `ep-widgets/feedback` | `Alert`、`Dialog`、`Drawer`、`Loading`、`Message`、`MessageBox`、`Notification`、`Popconfirm`、`Popover`、`Tooltip`。 |
| `others` | `basic`, `ep-widgets/others` | `Divider`、`Watermark`。 |
| `full-icons` | `__widgets`, `ep-widgets/full-icons` | 编译完整 `293` 图标目录（`ALL_ICONS`、`find_icon`）；关闭时仍可使用 `ep-primitives::core_icons` 中的 `98` 个核心图标。 |
| `native-host` | `ep-primitives/native-host`, `ep-widgets?/native-host` | 通过 `rune/native-file-dialog` 启用 `NativeHost` / `RuneNativeHost`（保持 `#![forbid(unsafe_code)]`）。 |
| `testing` | `ep-primitives/testing`, `ep-widgets?/testing` | 导出 `element_plus_rune::testing`（`RuneTestHarness`、交互驱动、断言、8 向 `run_matrix`、`ScriptBuilder`）。 |

`examples/ep-gallery` 另提供 `dev-knobs`（启用 `rune-knobs/panel`）与 `frame-profile`（`rune/frame-profile`），并在非 `wasm32` 目标上自动启用 `element-plus-rune/native-host`。

> 使用 `--no-default-features` 时仅编译 `ep-tokens`、`ep-primitives` 与 `98` 个核心图标，保持 0 警告。

## 快速开始（PowerShell 5.1）

以下命令遵循 Windows PowerShell 5.1 语法（使用 `;` 与 `$LASTEXITCODE`）。

```powershell
# 全工作区类型检查（含全部目标）
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 运行工作区快测（使用 [profile.test-quick] 降低 Windows 调试符号与链接开销）
cargo test --profile test-quick --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Cargo feature 矩阵检查
cargo check -p element-plus-rune --no-default-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --all-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --no-default-features --features form; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 启动交互式画廊（含实时 dev-knobs 面板）
cargo run --profile test-quick -p ep-gallery --features dev-knobs
```

### 画廊 CLI 参数与快照截取

`ep-gallery` 提供确定性状态参数（`--scene`、`--component` / `--page`、`--demo`、`--dark`、`--locale`、`--zh`、`--en`、`--compact`、`--ide-dense`、`--component-size`、`--knobs`、`--list-demos`），并保留 Rune 内置截图与脚本参数（`--size`、`--snap`、`--script`、`--strip`、`--crop`）：

```powershell
# 使用 test-quick + dev-knobs 构建画廊可执行文件
cargo build --profile test-quick -p ep-gallery --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# 截取深色模式下指定组件示例的 DX12 快照
.\target\test-quick\ep-gallery.exe --component button --demo basic --dark --snap button-dark.png

# 执行无 BOM UTF-8 JSON 交互脚本并截图
.\target\test-quick\ep-gallery.exe --component select --script interaction.json --snap select-open.png

# 以 JSON 列出全部交互式示例
.\target\test-quick\ep-gallery.exe --list-demos
```

*（若设置了 `$env:CARGO_TARGET_DIR`，请改从 `$env:CARGO_TARGET_DIR\test-quick\` 启动 `ep-gallery.exe`。）*

## 使用 `RuneTestHarness` 进行测试

启用 `testing` feature 后可使用 `element_plus_rune::testing`（`ep_primitives::testing`）：

- **`RuneTestHarness<S>`**：无头多帧 Rune 运行时封装，集成 `UiCtx`、`WidgetStore` 与可脚本化的 `HeadlessHost`。
- **交互 `drivers`**：如 `press_hold_release`、`drag_and_cancel_with_escape`、`hover_bridge`。
- **不变量 `assertions`**：`assert_no_duplicate_keys`、`assert_no_sticky_mouse_focus`、`assert_focus_returned`、`assert_motion_curve_and_zero_fps_idle`、`assert_motion_and_reduced_motion`、`assert_store_gc_clean`。
- **8 向矩阵 `run_matrix`**：通过 `MatrixVariant::all_eight()` 遍历 `(Light / Dark) x (Standard / IdeDense) x (en-US / zh-CN)`。
- **`ScriptBuilder`**：生成供 `--script` 回放的无 BOM UTF-8 JSON 事件脚本。

```powershell
# 运行依赖 `testing` feature 的契约测试
cargo test --profile test-quick -p ep-primitives --features testing --test custom_widget_contract
cargo test --profile test-quick -p ep-primitives --features testing --test dnd_kit_contract
```

## 双轨一致性验证（`tools/parity`）

`tools/parity` 将 `element-plus-rune` 与官方 Element Plus `2.14.10` 示例（Vue 3 + Playwright）进行对照校验，并执行双轨治理：

- **`tier1-official`**：全部 79 个官方 Element Plus `2.14.10` 交互组件与 3 个设计令牌页。`mapping.toml` 中的每条上游示例必须归类为 `mapped`、`missing` 或 `skip = "no-css-class-model"`，严禁将 Tier-1 条目标记为 `tier2-desktop`。
- **`tier2-desktop`**：严格限定用于未来的原生桌面专属扩展（如 `IdeDense` / `DesktopCompact` 展示页或后续同级 crate），通过 `RuneTestHarness` 与 DX12 `--snap` 验收，不污染 Tier-1 覆盖率指标。

```powershell
# 使用本地 parity 虚拟环境（若已安装 uv，也可改为：uv run --project tools/parity parity <cmd>）
.\tools\parity\.venv\Scripts\python.exe -m parity manifest
.\tools\parity\.venv\Scripts\python.exe -m parity run
.\tools\parity\.venv\Scripts\python.exe -m parity baseline
.\tools\parity\.venv\Scripts\python.exe -m parity check
```

如需重新同步官方 SVG 图标（禁止手写近似 SVG 路径），请运行 `tools/sync_ep_icons.py` 从 `.ref/element-plus-icons/packages/svg/` 更新。

## 项目状态

Scope A（`element-plus-rune` `v0.1.0`）已**全部完成**，对应 OpenSpec 变更已归档至 [`openspec/changes/archive/2026-12-31-element-plus-rune-foundation/`](openspec/changes/archive/2026-12-31-element-plus-rune-foundation/)，全部 8 份主规格已同步至 [`openspec/specs/`](openspec/specs/)。

- **组件与示例覆盖**：83/83 实时画廊路由、**605/605（`100.0%`）** 官方 Element Plus `2.14.10` 可见示例完整映射（`missing = 0`、`skipped = 0`，Rune 示例共 `622` 个；Wave 0 `18/18`、P0 `144/144`），以及 `293` 个同步的官方 SVG 图标（`ep-primitives` 内置 `98` 个核心图标）。
- **构建与测试验证**：`cargo check --workspace --all-targets`、全部 `12/12` `element-plus-rune` Cargo feature 矩阵组合与 `wasm32-unknown-unknown`（`ep-gallery`）均为 `0` 警告；**579/579** Rust 测试通过（`ep-tokens` `33` + doctest `1`、`ep-primitives` `90` + `custom_widget_contract` `7` + `dnd_kit_contract` `5` + doctests `4`、`ep-widgets --all-features` `432`、`ep-gallery` `2` + `route_sweep` `5`）；**43/43** `tools/parity` `pytest` 测试通过。
- **1:1 样式对齐**：已完成全部 `81` 个官方目录的 Playwright（Element Plus `2.14.10`）vs Rune DX12 真实对照扫描，并在 [`tools/parity/baselines/`](tools/parity/baselines/) 冻结 **81 份基线**（`parity check` 通过，`0` `overflow:`、`0` `interaction-broken`，`53/605` 零问题通过场景，`avg_pct_delta_e_gt_8 = 1.943%`）。
