# Design

## Context

`element-plus-rune` is a greenfield native GPU UI library targeting Element Plus `2.14.10` (`.ref/element-plus`, commit `e81168f14443995ef5650c3163d7ccc4c7d686e3`) and `@element-plus/icons-vue` `v2.3.2` (`.ref/element-plus-icons`, commit `70f4518da60a339e142ce91440581a7868c48c41`). Local verification confirmed:
- Official sidebar taxonomy (`docs/.vitepress/crowdin/en-US/pages/component.json`): **7 categories, 82 docs pages** (`79` interactive component pages + `3` design token pages: `Border`, `Color`, `Typography`) + `Overview` = **83 gallery routes**.
- Official examples (`.ref/element-plus/docs/examples/`): **81 directories / 605 `.vue` demos** (`transitions` has a directory; `color` and `icon` are documented outside `docs/examples/`).
- Official icons (`.ref/element-plus-icons/packages/svg/`): **293 `.svg` files**.
- Official locale & theme sources: `packages/locale/lang/{en,zh-cn}.ts`, `packages/theme-chalk/src/{common,dark}/var.scss`, and `packages/theme-chalk/src/mixins/function.scss`.
- Host environment: Windows 11 PowerShell 5.1, `rustc 1.100.0` / `cargo 1.100.0`, `node`/`npm`, `python` (`D:\Python\python.exe`), `openspec 2.4.0`. `uv` and `pnpm` are not installed on `PATH`.

## Goals / Non-Goals

**Goals:**
- Enforce clean physical layering from Day 1 via Cargo's dependency DAG with zero `unsafe`, zero production `thread_local!`, zero warnings across all feature subsets, and zero-overhead clean implementations written specifically with Element Plus naming.
- Match Element Plus `2.14.10` visually and behaviorally across colors (`color-mix` sRGB linear blending), radii (`4px` base), sizes (`large 40px` / `default 32px` / `small 24px`), icons (`293` official SVGs), locales (`en-US` / `zh-CN`), and interactive states.
- Deliver Wave 0 as a thin, end-to-end vertical slice (`ep-tokens -> ep-primitives -> ep-widgets[Button/Icon/ConfigProvider] -> element-plus-rune -> ep-gallery -> tools/parity`) before fanning out Waves 1–5.
- Reserve clean zero-breaking extension points (`CustomToken`, `CustomLocale`, `DesktopHost`, `ep-primitives/testing`, `tier2-desktop` parity track) for future `ep-desktop` and `ep-pro-kit` crates.

**Non-Goals:**
- Creating empty stub crates for `ep-desktop` or `ep-pro-kit` in Scope A.
- Sharing crates directly with `rune-antd-kit` (independent, clean Element Plus-named implementation as requested).
- Hand-authoring approximate icon paths or static non-interactive stubs.

## Decisions

### Decision 1: Acyclic 4-Crate Workspace & Feature-Gated Facade
```text
ep-tokens -> ep-primitives -> ep-widgets -> element-plus-rune
                                                └── examples/ep-gallery
```
- **`ep-tokens`**: Zero Rune UI node dependency; linear-sRGB color LUT, Element Plus `theme-chalk` color-mix engine, `ElSeedToken`, `ElTheme`, `ComponentSize`, `DensityProfile`, `CustomToken`, `ElLocale`, `CustomLocale`, calendar/time value models.
- **`ep-primitives`**: `UiCtx`, 4-tier `OverlayCollector`, `ElApp`, `configure_cx`, `WidgetStore` (Epoch GC), `DesktopHost` (+ optional `native-host`), `ElIcon` core subset, `primitives/*`, `dnd/*`, `motion/*`, `ime/*`, and optional `testing` feature (`RuneTestHarness`).
- **`ep-widgets`**: All 7 official categories gated by Cargo features: `basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`, `widgets-full`, and `full-icons` (all 293 synced SVGs).
- **`element-plus-rune`**: Umbrella facade with `default = ["widgets-full", "full-icons"]`, forwarding `native-host` and `testing`, exposing category modules and `element_plus_rune::prelude::*`.
- **Naming safety**: Never expose a struct named `El` (collides with `rune::El`). Prefix core Element Plus domain types as `ElSeedToken`, `ElTheme`, `ElLocale`, `ElIcon`, `ElApp`, `ElThemeExt`.

### Decision 2: Authentic Element Plus `2.14.10` Color-Mix & Token Pipeline
Verified directly from `packages/theme-chalk/src/mixins/function.scss` and `{common,dark}/var.scss`:
- `getColorMixLevel(base, number, mix_color)` performs **sRGB linear channel interpolation** (`round(mix * t + base * (1 - t))`, `t = number / 10.0`), **NOT** Ant Design's HSV palette rotation.
- **Base colors**: `primary #409EFF`, `success #67C23A`, `warning #E6A23C`, `danger`/`error #F56C6C`, `info #909399`.
- **Light mode**: `light-1..9` mix toward `#FFFFFF`; `dark-2` mixes toward `#000000` (`20%`). Neutrals: `text` (`#303133`/`#606266`/`#909399`/`#A8ABB2`/`#C0C4CC`), `border` (`#CDD0D6`/`#D4D7DE`/`#DCDFE6`/`#E4E7ED`/`#EBEEF5`/`#F2F6FC`), `fill` (`#E6E8EB`/`#EBEDF0`/`#F0F2F5`/`#F5F7FA`/`#FAFAFA`/`#FAFCFF`/`#FFFFFF`), `bg` (`#FFFFFF` / page `#F2F3F5` / overlay `#FFFFFF`).
- **Dark mode**: `bg` (`#141414` / page `#0A0A0A` / overlay `#1D1E1F`); `light-1..9` mix toward `#141414`; `dark-2` mixes toward `#FFFFFF` (`20%`); translucent `text`/`border`/`fill` alpha scales flatten against `#141414` via `mix-overlay-color`.
- **WGPU rendering**: Convert sRGB colors into linear-sRGB via a 256-entry `const fn` IEC 61966-2-1 LUT **once** at color construction; never pre-linearize `.linear_gradient()` / `.gradient()` stops (avoids double-gamma crush).
- **Dimensions**: `ComponentSize` (`Large 40px` / `Default 32px` / `Small 24px`) matches Element Plus `$common-component-size`; `DensityProfile` (`Standard 32px`, `Compact 28px`, `DesktopCompact 26px`, `IdeDense 24px`) adds optional desktop-dense scaling; `border-radius` uses `base 4px`, `small 2px`, `round 20px`, `circle 100%`; `font-size` uses `20/18/16/14/13/12px`.

### Decision 3: `&UiCtx`, Zero-`thread_local!` `WidgetStore`, `ElLocale`, and `DesktopHost`
- `UiCtx` is a cheaply cloneable handle bundling `Rc<ElTheme>`, `Rc<ElLocale>`, `Rc<RefCell<OverlayCollector>>`, `WidgetStore`, `Rc<dyn DesktopHost>`, and `scope: Rc<str>`. Every widget implements strictly `pub fn build(self, cx: &UiCtx) -> El`.
- Overlays emit into 4 fixed tiers drained by `ElApp::new(body).build(&cx)` in `popups -> modals -> notifications -> messages` order.
- `cx.memo(key, deps, |sub_cx| ...)` captures emitted `OverlaySlice` entries inside `WidgetStore` and replays them on cache hits so active popovers/dropdowns never vanish.
- `WidgetStore` (`Rc<RefCell<WidgetStoreInner>>`) keys entries by `(scope, key, TypeId)` with `DEFAULT_GRACE_EPOCHS = 4` sweep on `finish_frame()` and opt-in `preserve_scope(prefix)` / `release_scope(prefix)`. `resolve_state(...)` enforces controlled-prop authority.
- `ElLocale` mirrors `packages/locale/lang/{en,zh-cn}.ts` with `Option<String>` widget fields resolved lazily in `.build(cx)`, plus `LocaleExtensions` (`TypeId` -> `CustomLocale::for_locale(lang_tag)`).
- `DesktopHost` bundles `FileDialogProvider + ClipboardProvider + WindowControlProvider` defaulting to `NoopHost` / scriptable `HeadlessHost`, keeping OS dialog crates strictly behind optional `native-host`.

### Decision 4: Canonical Primitives (`ep-primitives/src/primitives/`)
All widgets reuse canonical primitives rather than building parallel local copies:
- **Inputs & Chrome**: `FieldChrome` (default bordered, focused primary border `#409EFF`, hover border `#C0C4CC`, error/warning/success status colors, flat/borderless variants), `FieldClearButton`.
- **Overlays & Menus**: `PopperFrame` (Element Plus arrow + offset + box-shadow, `role("menu" | "listbox" | "tree")` automatic `Anim::INSTANT` hover), `PopupDismiss` (`push` and `attach_outside_press`), `PopupTriggerController` (hover delay bridge), `MenuSurfaceCard`, `MenuRow` / `MenuRowPalette` / `MenuFocusState` (`update_in_place_silent` + `tx.live_only()`).
- **Visual, Shader & Motion**: `CheckIndicator` (tri-state checkbox), `ConcentricRing` (even-parity borderless disks matching enclosing surface), `CircularArc` (`OnceLock<ShaderSpec>` WGSL 4× RGSS `sd_arc`, `clock = false`), `OverlayScrollbar` (zero-commit dual-axis thumb drag with Escape rollback), `MotionPrimitives` (fixed-topology `Curve::tween`, zero-overshoot `slide_anim`, disclosure box, `reduced_motion` instant fallback).
- **Interaction & Extensibility**: `SelectionModel` (single/multi/Shift-range/Ctrl-toggle/typeahead), `DragSession` (`Phase::Down` start snapshot + `Escape` cancel rollback), `IconSource`, `Slot`, `PartModifiers<P>`.

### Decision 5: Wave 0–5 Delivery & Official Icon Sync
- `tools/sync_ep_icons.py` generates typed icon tables and metadata directly from `.ref/element-plus-icons/packages/svg/` (293 SVGs). Core UI icons live in `ep-primitives` so minimal builds never compile the full 293-icon catalog; `full-icons` enables all 293 in `ep-widgets`.
- Wave sequencing maximizes reuse and minimizes rework:
  - **Wave 0**: Workspace skeleton, `ep-tokens`, `ep-primitives` (+ `testing` + `custom_widget_contract.rs`), `tools/sync_ep_icons.py`, `ep-widgets` vertical slice (`Button`/`Icon`/`ConfigProvider`), `element-plus-rune` facade, `ep-gallery` shell, `tools/parity` Vue 3 + Playwright scaffold.
  - **Wave 1 (Basic, Configuration, Others — 15 pages)**: foundational layout, typography, container, splitter, scrollbar, watermark.
  - **Wave 2 (Feedback & Navigation — 19 pages)**: `Popper` / `Tooltip` / `Popover` / `Popconfirm` / `Dialog` / `Drawer` / `Message` / `MessageBox` / `Notification` / `Loading` / `Alert`, plus `Menu` / `Dropdown` / `Tabs` / `Steps` / `Breadcrumb` / `Anchor` / `Affix` / `Backtop` / `PageHeader`.
  - **Wave 3 (Form Core — 16 pages)**: `Input` / `InputNumber` / `InputTag` / `InputOtp` / `Checkbox` / `Radio` / `Switch` / `Slider` / `Rate` / `Select` / `Autocomplete` / `Mention` / `Form` / `Upload` / `Transfer` / `Cascader`.
  - **Wave 4 (Data Core — 20 pages)**: `Avatar` / `Badge` / `Card` / `Carousel` / `Collapse` / `Descriptions` / `Empty` / `Image` / `InfiniteScroll` / `Pagination` / `Progress` / `Result` / `Skeleton` / `Statistic` / `Segmented` / `Tag` / `Timeline` / `Tour` / `Tree` / `Table`.
  - **Wave 5 (Advanced Pickers, V2 Virtualized & Release Gate — 12 pages)**: `ColorPickerPanel` / `ColorPicker` / `DatePickerPanel` / `DatePicker` / `DateTimePicker` / `TimePicker` / `TimeSelect` / `Calendar` / `TreeSelect` / `SelectV2` / `TableV2` / `TreeV2`, full 83-route verification, perf/GC audit, WASM check, and parity baseline lock.

### Decision 6: `RuneTestHarness` & Vue 3 Dual-Track `tools/parity`
- `ep-primitives/testing` exposes `RuneTestHarness<S>`, multi-frame `drivers`, invariant/motion/0-FPS/GC `assertions`, 8-way `run_matrix` (`Light/Dark × Standard/IdeDense × en-US/zh-CN`), and BOM-free `ScriptBuilder`.
- Because `uv` and `pnpm` are not installed on `PATH`, `tools/parity` uses standard Python venv (`tools/parity/.venv` via `python -m venv` + `pip`) and `npm` for `tools/parity/web/` (Vue 3 + `element-plus@2.14.10` + Playwright), remaining compatible with `uv run` if installed later.
- Dual-track governance enforces zero Tier-1 spoofing: `tier1-official` tracks all 81 `.ref/element-plus/docs/examples/` dirs (`skip = "no-css-class-model"` only), while `tier2-desktop` is strictly reserved for future native-desktop extensions (`verify = "headless+dx12"`).

## Risks / Trade-offs

- **Element Plus vs Ant Design visual divergence** → *Mitigation*: Never copy Ant Design palette/radius/button formulas. Always verify `theme-chalk/src/*.scss` (e.g., `4px` base radius, sRGB linear `color-mix`, `plain`/`text`/`bg`/`link` button variants, Element Plus `Popper` arrow spacing, `Form` inline/label-position behavior).
- **Large component count (79 interactive components)** → *Mitigation*: Strict Wave 0–5 vertical slicing with per-wave `cargo check`, `RuneTestHarness` tests, DX12 `--snap`, and `tools/parity` baseline locking so regressions never pile up.
- **High-density virtualized official components (`TableV2`, `TreeV2`, `SelectV2`)** → *Mitigation*: Build Wave 5 V2 widgets directly on shared `OverlayScrollbar`, `SelectionModel`, and viewport-windowed row virtualization targeting `O(visible rows)` element count and `0-FPS` idle.
- **Target directory & Windows dev ergonomics** → *Mitigation*: Resolve target directory dynamically (`$env:CARGO_TARGET_DIR` defaulting to `target`), configure `dev.debug = "line-tables-only"` and `profile.test-quick` in workspace `Cargo.toml` to prevent multi-GB PDB link spikes on Windows.
- **Upstream `rune` API evolution** → *Mitigation*: Pin `anomalyco/rune` to rev `1bdd76cff6eb87317b854ca6e9db1b7e2a9671db` matching `rune-antd-kit`.
