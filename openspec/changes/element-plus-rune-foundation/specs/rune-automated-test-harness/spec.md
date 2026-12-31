# rune-automated-test-harness Specification

## Purpose

Provide a reusable headless multi-frame interaction, motion, `0-FPS` idle, 8-way matrix, `WidgetStore` GC, and BOM-free DX12 `--script`/`--strip` testing harness under `ep-primitives/testing`.

## ADDED Requirements

### Requirement: Multi-frame interaction drivers and invariant assertions
Under the optional `testing` feature, `ep-primitives/testing` (re-exported via `element_plus_rune::testing`) MUST expose `RuneTestHarness<S>` bundling `Runtime<S>`, `WidgetStore`, and `HeadlessHost`, with multi-frame `drivers` (`press_hold_release`, `drag_and_cancel_with_escape`, `hover_bridge`) and invariant `assertions`.

#### Scenario: Detecting sticky focus and Escape drag rollback
- **WHEN** a test executes `press_hold_release` on a clickable button and `drag_and_cancel_with_escape` on a `Slider` or `Splitter`
- **THEN** assertions (`assert_no_duplicate_keys`, `assert_no_sticky_mouse_focus`, `assert_focus_returned`, `assert_motion_curve_and_zero_fps_idle`, `assert_motion_and_reduced_motion`, `assert_store_gc_clean`) verify zero duplicate keys, zero sticky focus, exact Escape rollback, and `0 FPS` idle after settling

### Requirement: Eight-way theme, density, and locale matrix runner
`RuneTestHarness` SHALL provide `run_matrix` executing a view across all 8 combinations of `Light/Dark × Standard/IdeDense × en-US/zh-CN` to catch untranslated copy, contrast regressions, layout overflows, and `WidgetStore` leaks.

#### Scenario: Running 8-way matrix against a composite widget
- **WHEN** `run_matrix` renders a form or picker across all 8 configurations
- **THEN** every configuration renders with zero duplicate keys, switches locale copy accurately, and passes GC reclamation assertions after unmounting

### Requirement: BOM-free ScriptBuilder for DX12 snapshot and filmstrip automation
`ep-primitives/testing` SHALL provide `ScriptBuilder` emitting BOM-free UTF-8 JSON (`{"events": [...]}`) compatible with `ep-gallery --script` / `--strip` / `--crop` for real GPU motion filmstrip verification.

#### Scenario: Generating a motion filmstrip script
- **WHEN** `ScriptBuilder` writes an interaction sequence to disk and `ep-gallery.exe` runs with `--script` and `--strip`
- **THEN** the JSON parses without UTF-8 BOM errors and produces a valid cropped DX12 PNG filmstrip
