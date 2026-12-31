---
name: element-plus-rune-component-workflow
description: >-
  Step-by-step workflow to build, fix, test, and visually verify Element Plus 2.14.10
  components and gallery documentation pages in the element-plus-rune Rust/Rune workspace.
  Use when implementing a new element-plus-rune component, fixing visual/interaction bugs,
  updating responsive layouts, or verifying DX12 rendered output against official Element Plus.
---

# element-plus-rune Component Development & Verification Workflow

Follow this end-to-end procedure whenever creating, refactoring, or fixing any component in `crates/ep-widgets` (or `crates/ep-primitives`) and documentation pages in `examples/ep-gallery`.

## Step 0: Run Parity Baseline & Read Backlog
Before editing a component `<component>`:

```powershell
cargo build -p ep-gallery --profile test-quick
if ($LASTEXITCODE -eq 0) {
  $py = if (Test-Path "tools/parity/.venv/Scripts/python.exe") { "tools/parity/.venv/Scripts/python.exe" } else { "python" }
  & $py -m parity run --component <component>
}
```

Inspect `reports/parity/<latest>/backlog.json`, `summary.md`, and `index.html` (if parity tooling is initialized for that component) for missing demos, broken interactions, structural/style deltas, and motion mismatches before planning fixes.

## Step 1: Audit Official Element Plus Reference
1. Inspect the official Vue 3 component source under `.ref/element-plus/packages/components/<component>/`, its SCSS under `.ref/element-plus/packages/theme-chalk/src/<component>.scss`, locale keys under `.ref/element-plus/packages/locale/lang/{en,zh-cn}.ts`, and all demos under `.ref/element-plus/docs/examples/<component>/`.
2. Confirm exact CSS variables, `color-mix` light/dark derivations, `large`/`default`/`small` metrics, hover/active/focus/disabled states, keyboard behavior (`Arrow*`/`Enter`/`Space`/`Backspace`/`Escape` and focus return), and uncontrolled defaults.
3. If an official icon is missing from `crates/ep-widgets/src/icons/`, sync it from `.ref/element-plus-icons/packages/svg/` using `tools/sync_ep_icons.py` instead of hand-coding SVG paths.

## Step 2: Implement or Refactor in `crates/ep-widgets`
1. Place component code under the matching category module in `crates/ep-widgets/src/<category>/` (`basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`), keeping cohesive Rust modules (~800–1200 lines soft readability heuristic; never inflate `pub(super)` visibility or create `*_extra`/`*_part2` overflow fragments).
2. **Audit `crates/ep-primitives/src/primitives/` before coding**: Reuse or extend `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard`/`MenuRow`/`MenuRowPalette`/`MenuFocusState`, `CheckIndicator`, `MotionPrimitives`, `ConcentricRing`, `CircularArc`, `OverlayScrollbar`, `SelectionModel`, `DragSession`, `IconSource`, `Slot`, and `PartModifiers<P>`.
3. Apply Rune interaction invariants:
   - Single build contract: `pub fn build(self, cx: &UiCtx) -> El`.
   - Zero `thread_local!`: store uncontrolled state & layout caches in `cx.store()` (`WidgetStore`).
   - Lazy i18n: default copy as `Option<String>` (`None`), resolved in `.build(cx)` via `cx.locale()`.
   - Clickable controls: `.keyboard_focus_only()` (never sticky focus on mouse click).
   - Poppers & menus: `.w_fit()` trigger + `PopperFrame` (`role("menu" | "listbox" | "tree")` with `Anim::INSTANT` hover) + `MenuRow` + `PopupDismiss` + `.on_escape_handler(...)` + `.focus_return(...)`.
   - Draggable parts: store start state on `Phase::Down`, compute absolute targets, revert on `d.cancelled()`.
   - Fixed-topology motion & anti-bounce: keyed layers, non-overshooting `Curve::tween(...)` / `motion::slide_anim`, `.frame_motion(Anim::INSTANT)` on inner resizing wrappers, concentric borderless circles, WGSL `CircularArc` (`clock = false`), and `0-FPS` idle.
   - Handlers & focus retention: `*_any` / `from_erased`, `EditLens` for controlled `clearable`, `.preserve_focus_on_press(true)` only on popup rows/clear/search buttons, `.aria_disabled(true)` on disabled tree rows with clickable chevrons.

## Step 3: Wire Interactive Gallery Demos & Scene Hook
1. Implement the component doc page under `examples/ep-gallery/src/docs/` mapping every official `.ref/element-plus/docs/examples/<component>/` demo 1:1 in `tools/parity/mapping.toml` (every demo genuinely interactive, with API & Token tables).
2. Add or reuse `--scene <scene-name>`, `--component <component>`, `--demo <component>/<demo-id>`, and `--dark` hooks in `examples/ep-gallery` for deterministic DX12 snapshots.

## Step 4: Write Headless `Runtime` / `RuneTestHarness` Interaction Tests
Add or extend tests covering:
1. Multi-frame pointer interactions (`press_hold_release`, `drag_and_cancel_with_escape`, `hover_bridge`) and keyboard events (`Escape`, text entry, arrows, backspace, Tab).
2. Geometry assertions (`.w_fit()` trigger width, zero-drift popper alignment, responsive reflow at `480px` / `720px` / `1024px`).
3. Motion & edge cases: constant node count, monotonic non-overshooting interpolation, rapid mid-flight reversal, Escape drag rollback without closing popups, zero sticky focus, `WidgetStore` GC clean, and 0-FPS idle after settling.
4. Fast iteration with `--profile test-quick`. When asserting 0-commit hover sweeps on `tx.live_only()` rows, temporarily disable `rt.check_live_only(false)`, sweep, re-enable `rt.check_live_only(true)`, trigger one hover, and assert `rt.live_only_warnings().is_empty()`. Assert hover colors on `effective_fill`.

## Step 5: Capture & Visually Inspect Real DX12 Snapshots
Always inspect a real GPU screenshot for visual, gradient, clipping, or responsive changes:

```powershell
cargo build -p ep-gallery --profile test-quick --features dev-knobs
if ($LASTEXITCODE -eq 0) {
  $targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "target" }
  $exe = Join-Path $targetDir "test-quick\ep-gallery.exe"
  & $exe --size 1280x900 --snap "<artifact-dir>\snaps\<scene-name>.png" -- --component <component>
}
```

1. Open the captured PNG with `read_file` and verify colors, borders, radii (`4px` base), shadows (`blur > 0.0`), typography, and alignment pixel-by-pixel.
2. For responsive changes, capture and inspect `480x860`, `720x860`, and `1024x860`.
3. For motion filmstrips, generate BOM-free UTF-8 `{"events": [...]}` from a `.py` script in `<scratch>` and pass `--script` + `--strip` + `--crop` to `ep-gallery.exe`.

## Step 6: Final Verification Gate
Run the PowerShell 5.1 verification gate before reporting completion:

```powershell
cargo check --workspace --all-targets; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo test --profile test-quick --workspace; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo build -p ep-gallery --profile test-quick --features dev-knobs; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
# Once tools/parity is active:
$py = if (Test-Path "tools/parity/.venv/Scripts/python.exe") { "tools/parity/.venv/Scripts/python.exe" } else { "python" }
& $py -m pytest tools/parity/tests -q; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $py -m parity manifest; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $py -m parity run --component <component>; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $py -m parity check
```

Confirm zero compiler warnings, zero `unsafe`, 100% passing tests, cohesive module structure, and `parity check` exit `0` (update `tools/parity/baselines/<component>.json` once verified).
