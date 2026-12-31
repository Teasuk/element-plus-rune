# shared-primitives-and-invariants Specification

## Purpose

Establish canonical reusable primitives under `crates/ep-primitives/src/primitives/` and enforce battle-tested Rune GPU rendering, interaction, motion, and anti-aliasing invariants across all widgets.

## ADDED Requirements

### Requirement: Canonical reusable primitives in ep-primitives
`ep-primitives` MUST expose reusable building blocks reused by `ep-widgets` (and future extension crates) without duplicating parallel local copies: `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard`, `MenuRow`, `MenuRowPalette`, `MenuFocusState`, `CheckIndicator`, `MotionPrimitives`, `ConcentricRing`, `CircularArc`, `OverlayScrollbar`, `SelectionModel`, `DragSession`, `IconSource`, `Slot`, and `PartModifiers<P>`.

#### Scenario: Custom input reuses FieldChrome and FieldClearButton
- **WHEN** an `ep-widgets` field or external custom widget builds a clearable input with `FieldChrome` and `FieldClearButton`
- **THEN** hover/focus/disabled/error borders and clear button behavior remain uniform without parallel local chrome helpers

#### Scenario: Dual-axis OverlayScrollbar drags with Escape rollback
- **WHEN** a user drags an `OverlayScrollbar` thumb inside `Scrollbar` or `TableV2` and presses `Escape` before releasing
- **THEN** the scroll offset reverts exactly to its `Phase::Down` start value without incremental drift

### Requirement: Focus hygiene and zero-drift drag invariants
App views MUST call `configure_cx(cx, &theme)` and attach `.keyboard_focus_only()` to clickable controls so mouse clicks never leave sticky focus rings. Draggable controls MUST snapshot start state on `Phase::Down` and revert on `d.cancelled()`.

#### Scenario: Clicking button and cancelling drag with Escape
- **WHEN** a user clicks a `Button` with the mouse, or drags a `Slider` and presses `Escape`
- **THEN** the button shows no sticky focus ring and the slider reverts to its exact `Phase::Down` start value

### Requirement: Popper menu dismissal and Anim::INSTANT hover invariants
Floating menus/listboxes MUST pair `PopperFrame` (`role("menu" | "listbox" | "tree")`) with `MenuRow`, `Anim::INSTANT` hover/press, `PopupDismiss`, `.on_escape_handler(...)`, `.focus_return(trigger_key)`, and mutually exclusive hover/keyboard state via `update_in_place_silent` + `tx.live_only()`.

#### Scenario: Sweeping pointer across dropdown menu items
- **WHEN** the pointer moves rapidly across `Dropdown` or `Select` options and leaves the popup
- **THEN** hover highlights switch instantaneously with zero trailing ghost fade and clear completely on exit without stealing window focus

### Requirement: Fixed-topology motion and zero-FPS idle
Widgets MUST NOT toggle DOM tree depth across states; indicators and overlays MUST animate fixed keyed layers with non-overshooting `Curve::tween(...)` / `motion::slide_anim` (and instant fallback when motion is disabled). Static views MUST settle to `0 FPS` idle, and soft shadows MUST use `blur > 0.0` with `.shadow_outside()`.

#### Scenario: Settled widget page reaches zero-FPS idle
- **WHEN** an interactive page completes an animation transition and receives no further input
- **THEN** no `AppSpec::poll` timer or shader clock wakes the renderer, maintaining `0 FPS` idle

### Requirement: Anti-aliased concentric circles and WGSL progress arcs
Circular rings (`Radio`, `Slider`, `ColorPicker`, `Timeline`) MUST use concentric borderless disks matching the enclosing surface token rather than circular `.border(...)`. Circular progress arcs (`Progress`, `Loading`, `Countdown`) MUST reuse `CircularArc` (WGSL 4× RGSS `sd_arc`, `clock = false`).

#### Scenario: Rendering circular Radio indicator and Progress arc
- **WHEN** rendering a checked `Radio` or a circular `Progress` ring on DX12
- **THEN** both render smoothly without aliased `.border(...)` stair-stepping or idle shader ticks
