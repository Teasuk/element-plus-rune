# layered-workspace-crates Specification

## Purpose

Establish a strict acyclic Cargo workspace DAG, feature-gated umbrella facade, uniform safety/lint guardrails, and clean third-party extension authoring contract for `element-plus-rune` (Scope A).

## ADDED Requirements

### Requirement: Acyclic four-crate Scope-A Cargo DAG
The workspace MUST organize its library crates as `ep-tokens -> ep-primitives -> ep-widgets -> element-plus-rune` (plus `examples/ep-gallery`), reserving future sibling/downstream slots for optional `ep-desktop` and `ep-pro-kit` crates without creating empty stub crates or allowing upward dependencies.

#### Scenario: Compiling foundation crates independently of widget suites
- **WHEN** a downstream crate depends only on `ep-tokens` and `ep-primitives`
- **THEN** compilation succeeds with zero warnings without pulling in or compiling `ep-widgets` or the full 293-icon catalog

### Requirement: Feature-gated umbrella facade and collision-free naming
The `element-plus-rune` facade crate MUST expose `default = ["widgets-full", "full-icons"]`, granular category flags (`basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`), `native-host`, and `testing`, re-exporting enabled APIs through `element_plus_rune::prelude::*`, and MUST NOT expose any struct named `El` (using `ElSeedToken`, `ElTheme`, `ElLocale`, `ElIcon`, `ElApp`, and `ElThemeExt` instead).

#### Scenario: Building minimal subset with default features disabled
- **WHEN** checking `element-plus-rune` with `--no-default-features` or any single category feature enabled
- **THEN** every subset compiles cleanly with zero errors and zero warnings

### Requirement: Uniform safety, lint, and external extension contract
Every workspace crate MUST enforce `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, and zero compiler warnings under `cargo check --workspace --all-targets`. Core modules SHOULD follow cohesive Rust boundaries (~800–1200 lines soft readability heuristic) without `*_extra`/`*_part2` overflow fragments or artificial visibility inflation.

#### Scenario: External widget builds cleanly without internal crate access
- **WHEN** `crates/ep-primitives/tests/custom_widget_contract.rs` compiles and executes using only public `ep-tokens` and `ep-primitives` APIs
- **THEN** the custom widget integrates `CustomToken`, `CustomLocale`, `FieldChrome`, `PopperFrame`, `WidgetStore`, and `RuneTestHarness` with zero warnings and all assertions passing
