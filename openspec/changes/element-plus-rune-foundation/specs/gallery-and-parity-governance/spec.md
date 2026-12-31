# gallery-and-parity-governance Specification

## Purpose

Deliver the interactive 83-route `ep-gallery` documentation/showcase app and enforce strict dual-track parity governance (`tier1-official` vs future `tier2-desktop`) using Vue 3 + Element Plus `2.14.10` Playwright comparisons against Rune DX12 snapshots.

## ADDED Requirements

### Requirement: Interactive 83-route ep-gallery with live theme controls
`examples/ep-gallery` MUST expose **83 routes** (`Overview` + 82 official Element Plus `2.14.10` docs pages across 7 categories), branded as **`Element Plus Rune`** with version derived from `env!("CARGO_PKG_VERSION")`, live Light/Dark, Primary, `ComponentSize`/`DensityProfile`, and `en-US`/`zh-CN` controls, and selectable API/Token tables and prose.

#### Scenario: Rendering Overview and switching theme/locale live
- **WHEN** a user opens `ep-gallery` and toggles Dark mode and `zh-CN`
- **THEN** all gallery chrome, active component demos, and emitted popups update cleanly in the same frame

### Requirement: Responsive gallery navigation and deterministic CLI snapshots
`examples/ep-gallery` MUST reflow cleanly down to `480px` (collapsing sidebar navigation into a `Drawer` below `768px`) and support deterministic CLI flags (`--scene`, `--component`, `--demo`, `--dark`, `--snap`, `--script`, `--strip`, `--crop`, `--size`).

#### Scenario: Narrow viewport collapses sidebar into Drawer
- **WHEN** `ep-gallery` renders at `480x860` or `720x860`
- **THEN** the left navigation collapses into a toggleable `Drawer` and doc prose/rows wrap cleanly without horizontal clipping

#### Scenario: Headless DX12 snapshot invocation
- **WHEN** invoking `ep-gallery.exe --size 1280x900 --snap <out.png> -- --component button --dark`
- **THEN** the app renders the dark-mode `Button` page deterministically and saves a valid PNG snapshot

### Requirement: Dual-track parity governance with zero Tier-1 spoofing
`tools/parity` MUST separate `tier1-official` (all 81 `.ref/element-plus/docs/examples/` directories / `605` `.vue` demos; only `skip = "no-css-class-model"` allowed for pure CSS-class demos) from `tier2-desktop` (strictly reserved for future native desktop-only extensions with `verify = "headless+dx12"`). `manifest` and `check` MUST exit non-zero if any Tier-1 official component or demo is marked as `tier2-desktop` or uses an unauthorized skip reason.

#### Scenario: Rejecting Tier-1 spoofing inside mapping.toml
- **WHEN** a contributor mistakenly places an official component such as `button` or `select` under `[tier2-desktop.*]` or assigns `skip = "tier2-desktop"`
- **THEN** `tools/parity` governance validation fails with a non-zero exit code and reports the offending entry

#### Scenario: Windows Python venv compatibility
- **WHEN** running `tools/parity` on a machine without `uv` or `pnpm` installed
- **THEN** `tools/parity` executes cleanly via `tools/parity/.venv/Scripts/python.exe -m parity` (and `pytest`) with `tools/parity/web` managed via `npm` + Playwright (Vue 3 + `element-plus@2.14.10`)
