# Contributing to Element Plus Rune (`element-plus-rune`)

Thank you for your interest in contributing to **Element Plus Rune**! Whether you are refining Element Plus `2.14.10` visual parity, fixing a layout or interaction edge case, improving WebGPU/WASM support, adding localization (`en-US` / `zh-CN`), or reporting an issue, your contributions are very welcome.

## Development Setup

### Prerequisites
- **Rust** (stable toolchain, Rust 2024 edition)
- For Web (WASM / WebGPU) builds:
  ```bash
  rustup target add wasm32-unknown-unknown
  # Match the wasm-bindgen version pinned in Cargo.lock
  cargo install wasm-bindgen-cli --version 0.2.131 --locked
  ```
- Optional, for official Element Plus `2.14.10` parity checks (`tools/parity`):
  - Python `>= 3.11` with `uv` (or the virtualenv in `tools/parity/.venv`) and `pnpm`

### Running the Gallery Locally

```powershell
# Interactive 83-route gallery with live seed-token dev-knobs panel (Windows PowerShell 5.1)
cargo run --profile test-quick -p ep-gallery --features dev-knobs

# Local Web (WASM / WebGPU) preview
python tools/build_web.py --dev --serve
```

## Workspace Architecture & Engineering Rules

`element-plus-rune` enforces a strictly acyclic 4-crate Cargo DAG:

```text
ep-tokens -> ep-primitives -> ep-widgets -> element-plus-rune -> examples/ep-gallery
```

Before opening a pull request, please ensure your changes preserve these invariants:

1. **100% Safe Rust & Zero Warnings**: `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`, and zero compiler warnings across all targets and feature flags.
2. **No Global Mutable / `thread_local!` Caches**: Persist internal widget state in `UiCtx::store()` (`WidgetStore`) so independent app instances stay isolated.
3. **Strict `0 FPS` Idle**: Static widgets and resting animations must never wake the render loop continuously.
4. **Canonical Primitive Reuse**: Reuse `FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard` / `MenuRow` / `MenuFocusState`, `CheckIndicator`, `OverlayScrollbar`, `ConcentricRing`, and `CircularArc` from `crates/ep-primitives/src/primitives/`.
5. **Lazy Bilingual Copy**: Store customizable labels as `Option<String>` and resolve defaults lazily from `cx.locale()` inside `.build(cx)`.
6. **Official SVG Assets Only**: Never hand-author approximate Element Plus icon paths — sync from `@element-plus/icons-vue` via `tools/sync_ep_icons.py`.
7. **Interactive Demos Only**: Every gallery demo should remain genuinely interactive with uncontrolled fallback state.

## Verification Checklist

```powershell
# Type-check workspace & feature matrix (0 warnings)
cargo check --workspace --all-targets
cargo check -p element-plus-rune --no-default-features
cargo check -p element-plus-rune --all-features
cargo check -p element-plus-rune --no-default-features --features form
cargo check -p element-plus-rune --no-default-features --features data
cargo check -p ep-gallery --target wasm32-unknown-unknown

# Run headless tests (RuneTestHarness)
cargo test --profile test-quick --workspace

# Optional: parity tool tests & baseline check
.\tools\parity\.venv\Scripts\python.exe -m pytest tools/parity/tests -q
.\tools\parity\.venv\Scripts\python.exe -m parity check
```

## Opening Issues & Pull Requests

- **Bug reports**: Please include your OS, GPU backend (DX12 / Metal / Vulkan / WebGPU / Web CPU fallback), reproduction steps, and screenshots if visual.
- **Feature requests**: Check existing [Issues](https://github.com/Teasuk/element-plus-rune/issues) first and describe your use case.
- **Pull requests**: Keep PRs focused, include headless `RuneTestHarness` tests for interaction changes, and attach before/after screenshots for visual changes.
