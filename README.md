# Element Plus Rune

**English** | [简体中文](README.zh-CN.md)

Native GPU-rendered **Element Plus** component library for [Rune](https://github.com/anomalyco/rune), written in pure Rust (`edition = "2024"`, `#![forbid(unsafe_code)]`).

- **Crate version**: `v0.1.0` (`workspace.package.version` in [`Cargo.toml`](Cargo.toml))
- **Parity target**: official **Element Plus `2.14.10`** and **`@element-plus/icons-vue` `v2.3.2`**
- **License**: MIT
- **Scope A coverage**: 83 gallery routes (`Overview` + 79 interactive components + 3 design token pages: `Border`, `Color`, `Typography`), 81 upstream example directories (`605` `.vue` demos tracked in `tools/parity`), and `293` synced official SVG icons (`98` core icons built into `ep-primitives`)

> Versions displayed by the library and gallery come from `env!("CARGO_PKG_VERSION")` (`0.1.0`). Upstream `2.14.10` is strictly the design and behavior parity target, never mirrored as the crate version.

## Workspace Architecture

Strict acyclic 4-crate DAG plus the interactive gallery app:

```text
ep-tokens ──► ep-primitives ──► ep-widgets ──► element-plus-rune ──► examples/ep-gallery
```

| Crate / App | Responsibility |
| --- | --- |
| [`crates/ep-tokens`](crates/ep-tokens) | Pure-Rust Element Plus `2.14.10` design tokens, IEC 61966-2-1 sRGB LUT & `color-mix` light/dark generator, `ElSeedToken`, `ElTheme`, `ComponentSize`, `DensityProfile`, `CustomToken`, lazy `ElLocale` (`en-US` / `zh-CN`) + `CustomLocale`, breakpoints, and calendar/time math. |
| [`crates/ep-primitives`](crates/ep-primitives) | Unified `&UiCtx`, 4-tier `OverlayCollector`, `ElApp`, zero-`thread_local!` `WidgetStore` with frame-epoch GC, `DesktopHost` (`NoopHost` / `HeadlessHost`, optional `native-host`), `98` core official icons (`core_icons`), `ime`, `motion`, `dnd`, WGSL `CircularArc`, reusable `primitives/*`, and `testing` (`RuneTestHarness`). |
| [`crates/ep-widgets`](crates/ep-widgets) | Category-gated Element Plus `2.14.10` interactive components (`basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`) and the optional `293`-icon catalog (`full-icons`) synced from `@element-plus/icons-vue` `v2.3.2` via `tools/sync_ep_icons.py`. |
| [`crates/element-plus-rune`](crates/element-plus-rune) | Public umbrella facade, `prelude`, unified `icons` module, `builtin_shaders()`, and feature matrix re-exports. |
| [`examples/ep-gallery`](examples/ep-gallery) | Interactive 83-route component explorer (`cdylib` + `rlib`, supporting desktop DX12 and `wasm32` targets) with live Light/Dark, Primary color, Size, Density, and Locale controls, selectable docs prose, and responsive sidebar-to-`Drawer` reflow below `768px`. |

## Architecture Highlights

- **Memory-safe & strict lints**: Workspace enforces `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, and pinned `anomalyco/rune` (`1bdd76cff6eb87317b854ca6e9db1b7e2a9671db`).
- **Unified `&UiCtx` + 4-tier `OverlayCollector`**: Every widget implements a single `pub fn build(self, cx: &UiCtx) -> El` signature. Overlays emit through `cx.push_popup` / `cx.push_modal` / `cx.push_notification` / `cx.push_message` and are drained by `ElApp::new(body).build(&cx)` in `popups -> modals -> notifications -> messages` z-order. Subtrees override theme, locale, host, or scope with `cx.with_theme(...)`, `cx.with_locale(...)`, `cx.with_host(...)`, and `cx.with_scope(...)`.
- **Zero-`thread_local!` `WidgetStore` with Epoch GC**: Production crates avoid `thread_local!` widget caches. A cloneable `WidgetStore` handle lives in app state `S`, keyed by `(cx.scope(), key, TypeId)`. `ElApp::build(&cx)` / `cx.finish_frame()` advances the frame epoch and sweeps unmounted entries after a 4-frame grace window (`preserve_scope` / `release_scope` supported for keep-alive containers).
- **Pure-Rust `DesktopHost` (+ optional `native-host`)**: File/folder dialogs, clipboard access, and window actions flow exclusively through `cx.host()`. Default builds use `NoopHost` or scriptable `HeadlessHost` with zero blocking OS dialog crates; native OS integration (`NativeHost` / `RuneNativeHost`) is opt-in via the `native-host` feature (`rune/native-file-dialog`).
- **Authentic `theme-chalk` light/dark generator + `DensityProfile`**:
  - Semantic bases: primary `#409EFF`, success `#67C23A`, warning `#E6A23C`, danger/error `#F56C6C`, info `#909399`.
  - Light mode mixes `light-1..9` toward `#FFFFFF` and `dark-2` toward `#000000`; dark mode (`#141414` base, `#0A0A0A` page, `#1D1E1F` overlay) mixes `light-1..9` toward `#141414`, `dark-2` toward `#FFFFFF`, and flattens neutral alpha scales with `mix_overlay_color`.
  - Built-in `ComponentSize` (`Large 40px`, `Default 32px`, `Small 24px`) and desktop `DensityProfile` (`Standard 32px`, `Compact 28px`, `DesktopCompact 26px`, `IdeDense 24px`), plus tabular numerals via `theme.font_tabular(size)` (`'tnum' 1`).
- **Lazy `ElLocale` (`en-US` / `zh-CN`) + `CustomLocale`**: Default widget copy is stored as `Option<String>` and resolved lazily in `.build(cx)` from `cx.locale()` (including calendar weekday/month labels and `first_day_of_week`). Downstream extensions implement `CustomLocale::for_locale(lang_tag)` and read via `cx.locale_ext::<T>()`.
- **GPU-native circular rendering**: Circular rings (`Radio`, `Slider`, `ColorPicker`, `Timeline`, swatches) use even-parity concentric borderless disks (`ConcentricRing`) instead of CSS-like borders. Progress/loading/countdown arcs reuse `CircularArc` (WGSL 4x RGSS `sd_arc` shader, `clock = false` for 0-FPS idle).
- **Virtualized `V2` data controls**: `SelectV2`, `TreeV2`, and `TableV2` (with `AutoResizer`) render in `O(visible rows)` with dual-axis `OverlayScrollbar` and 0-FPS idle when static.
- **Canonical primitive reuse & zero-drift interactions**: Widgets reuse `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard` / `MenuRow` / `MenuRowPalette` / `MenuFocusState`, `CheckIndicator`, `OverlayScrollbar`, `SelectionModel`, `DragSession`, `IconSource`, `Slot`, and `PartModifiers<P>`. All drags store start state on `Phase::Down` and revert cleanly on Escape; static pages stay at 0 FPS idle.

## Cargo Feature Matrix (`element-plus-rune`)

| Feature | Enables | Notes |
| --- | --- | --- |
| `default` | `widgets-full`, `full-icons` | Full component library and all `293` synced official icons. |
| `widgets-full` | `basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`, `ep-widgets/widgets-full` | All 7 official component categories. |
| `basic` | `__widgets`, `ep-widgets/basic` | Basic layout, button, icon, link, scrollbar, space, splitter, text, typography helpers. |
| `configuration` | `__widgets`, `ep-widgets/configuration` | `ConfigProvider` and configuration widgets. |
| `form` | `basic`, `feedback`, `ep-widgets/form` | Inputs, pickers, selection controls, `Form`, `Upload`, `Transfer`, `Cascader`, `SelectV2`. |
| `data` | `basic`, `ep-widgets/data` | `Table`/`TableV2`, `Tree`/`TreeV2`, `Calendar`, `Pagination`, `Progress`, `Image`, etc. |
| `navigation` | `basic`, `ep-widgets/navigation` | `Affix`, `Anchor`, `Backtop`, `Breadcrumb`, `Dropdown`, `Menu`, `PageHeader`, `Steps`, `Tabs`. |
| `feedback` | `basic`, `ep-widgets/feedback` | `Alert`, `Dialog`, `Drawer`, `Loading`, `Message`, `MessageBox`, `Notification`, `Popconfirm`, `Popover`, `Tooltip`. |
| `others` | `basic`, `ep-widgets/others` | `Divider`, `Watermark`. |
| `full-icons` | `__widgets`, `ep-widgets/full-icons` | Adds the complete `293`-icon catalog (`ALL_ICONS`, `find_icon`); without it, the `98` core icons remain available in `ep-primitives::core_icons`. |
| `native-host` | `ep-primitives/native-host`, `ep-widgets?/native-host` | Enables `NativeHost` / `RuneNativeHost` via `rune/native-file-dialog` (`#![forbid(unsafe_code)]`). |
| `testing` | `ep-primitives/testing`, `ep-widgets?/testing` | Exposes `element_plus_rune::testing` (`RuneTestHarness`, drivers, assertions, 8-way `run_matrix`, `ScriptBuilder`). |

`examples/ep-gallery` additionally defines `dev-knobs` (enables `rune-knobs/panel`) and `frame-profile` (`rune/frame-profile`), and enables `element-plus-rune/native-host` automatically on non-`wasm32` targets.

> Running with `--no-default-features` compiles only `ep-tokens`, `ep-primitives`, and the core `98` icons with zero warnings.

## Quick Start (PowerShell 5.1)

Commands use `;` and `$LASTEXITCODE` for Windows PowerShell 5.1 compatibility.

```powershell
# Type-check the whole workspace (all targets)
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Run quick workspace tests (uses [profile.test-quick] to keep Windows link/debug size small)
cargo test --profile test-quick --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Feature-matrix checks
cargo check -p element-plus-rune --no-default-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --all-features; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo check -p element-plus-rune --no-default-features --features form; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Launch the interactive gallery (with live dev-knobs panel)
cargo run --profile test-quick -p ep-gallery --features dev-knobs
```

### Gallery CLI Flags & Snapshot Captures

`ep-gallery` supports deterministic state flags (`--scene`, `--component` / `--page`, `--demo`, `--dark`, `--locale`, `--zh`, `--en`, `--compact`, `--ide-dense`, `--component-size`, `--knobs`, `--list-demos`) alongside Rune's built-in capture flags (`--size`, `--snap`, `--script`, `--strip`, `--crop`):

```powershell
# Build the gallery binary with test-quick + dev-knobs
cargo build --profile test-quick -p ep-gallery --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Capture a single component demo in dark mode
.\target\test-quick\ep-gallery.exe --component button --demo basic --dark --snap button-dark.png

# Run a scripted interaction sequence (BOM-free UTF-8 JSON script)
.\target\test-quick\ep-gallery.exe --component select --script interaction.json --snap select-open.png

# List all interactive demos as JSON
.\target\test-quick\ep-gallery.exe --list-demos
```

*(If `$env:CARGO_TARGET_DIR` is set, run `ep-gallery.exe` from `$env:CARGO_TARGET_DIR\test-quick\` instead of `.\target\test-quick\`.)*

## Testing with `RuneTestHarness`

Enable the `testing` feature to access `element_plus_rune::testing` (`ep_primitives::testing`):

- **`RuneTestHarness<S>`**: Headless multi-frame Rune runtime wrapper with `UiCtx`, `WidgetStore`, and scriptable `HeadlessHost`.
- **Interaction `drivers`**: Helpers such as `press_hold_release`, `drag_and_cancel_with_escape`, and `hover_bridge`.
- **Invariant `assertions`**: `assert_no_duplicate_keys`, `assert_no_sticky_mouse_focus`, `assert_focus_returned`, `assert_motion_curve_and_zero_fps_idle`, `assert_motion_and_reduced_motion`, and `assert_store_gc_clean`.
- **8-way `run_matrix`**: Sweeps `(Light / Dark) x (Standard / IdeDense) x (en-US / zh-CN)` via `MatrixVariant::all_eight()`.
- **`ScriptBuilder`**: Produces BOM-free UTF-8 JSON event scripts for `--script` replay.

```powershell
# Run contract tests requiring the `testing` feature
cargo test --profile test-quick -p ep-primitives --features testing --test custom_widget_contract
cargo test --profile test-quick -p ep-primitives --features testing --test dnd_kit_contract
```

## Dual-Track Parity Verification (`tools/parity`)

`tools/parity` compares `element-plus-rune` against official Element Plus `2.14.10` demos (Vue 3 + Playwright) and enforces dual-track governance:

- **`tier1-official`**: All 79 official Element Plus `2.14.10` interactive components plus the 3 design token pages. Every upstream demo in `mapping.toml` is accounted for as `mapped`, `missing`, or `skip = "no-css-class-model"`. Tier-1 items may never be reclassified as `tier2-desktop`.
- **`tier2-desktop`**: Strictly reserved for future native desktop-only extensions (such as `IdeDense` / `DesktopCompact` showcases or future sibling crates), verified via `RuneTestHarness` and DX12 `--snap` captures without distorting Tier-1 metrics.

```powershell
# Using the local parity virtualenv (or replace with: uv run --project tools/parity parity <cmd>)
.\tools\parity\.venv\Scripts\python.exe -m parity manifest
.\tools\parity\.venv\Scripts\python.exe -m parity run
.\tools\parity\.venv\Scripts\python.exe -m parity baseline
.\tools\parity\.venv\Scripts\python.exe -m parity check
```

To re-sync official SVG assets from `.ref/element-plus-icons/packages/svg/` (never hand-author icon paths), run `tools/sync_ep_icons.py`.

## Project Status

Scope A (`element-plus-rune` `v0.1.0`) is **complete**, and its OpenSpec change is archived at [`openspec/changes/archive/2026-12-31-element-plus-rune-foundation/`](openspec/changes/archive/2026-12-31-element-plus-rune-foundation/) with all 8 main specs synced under [`openspec/specs/`](openspec/specs/).

- **Component & demo coverage**: 83/83 live gallery routes, **605/605 (`100.0%`)** official Element Plus `2.14.10` visible demos mapped (`missing = 0`, `skipped = 0`, `622` total Rune demos; Wave 0 `18/18`, P0 `144/144`), and `293` synced official SVG icons (`98` core icons in `ep-primitives`).
- **Build & test verification**: `0` warnings across `cargo check --workspace --all-targets`, all `12/12` `element-plus-rune` Cargo feature matrix combinations, and `wasm32-unknown-unknown` (`ep-gallery`); **579/579** Rust tests pass (`33` `ep-tokens` + `1` doctest, `90` `ep-primitives` + `7` `custom_widget_contract` + `5` `dnd_kit_contract` + `4` doctests, `432` `ep-widgets --all-features`, `2` `ep-gallery` + `5` `route_sweep`); **43/43** `tools/parity` `pytest` tests pass.
- **1:1 style parity**: Full Playwright (Element Plus `2.14.10`) vs Rune DX12 sweep completed across all `81` official directories with **81 frozen baselines** under [`tools/parity/baselines/`](tools/parity/baselines/) (`parity check` passes with `0` `overflow:` and `0` `interaction-broken`, `53/605` clean passing scenarios, `avg_pct_delta_e_gt_8 = 1.943%`).
