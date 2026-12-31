# ui-render-context-and-store Specification

## Purpose

Define the unified `&UiCtx` build contract, four-tier overlay collection with `cx.memo` replay, instance-isolated zero-`thread_local!` `WidgetStore` with frame-epoch garbage collection, and pure-Rust `DesktopHost` abstraction.

## ADDED Requirements

### Requirement: Single `&UiCtx` build contract and four-tier overlay z-order
Every component MUST expose a single `pub fn build(self, cx: &UiCtx) -> El` terminal method. Widgets MUST emit floating layers through `cx.push_popup`, `cx.push_modal`, `cx.push_notification`, and `cx.push_message`, and `ElApp::new(body).build(&cx)` MUST drain them in strict `popups -> modals -> notifications -> messages` z-order.

#### Scenario: Overlay emitted from a deeply nested Table cell
- **WHEN** a `Table` custom cell callback builds an open `Popover` or `Select` using the provided `cx`
- **THEN** the trigger lays out inside the cell while its popper renders in the root `popups` layer without intermediate containers passing overlay vectors

#### Scenario: Memoized subtree replays active overlays on cache hit
- **WHEN** a subtree wrapped in `cx.memo(key, deps, |sub_cx| ...)` hits cache on the next frame while holding an active overlay
- **THEN** the cached `OverlaySlice` is replayed into the current frame's `OverlayCollector` so the overlay remains visible

### Requirement: Instance-isolated WidgetStore with zero thread_local caches
Workspace crates under `crates/*/src/` MUST NOT introduce production `thread_local!` widget caches or global `OnceLock<Mutex<...>>` state maps. `WidgetStore` (`Rc<RefCell<...>>`) SHALL key entries by `(cx.scope(), key, TypeId)`, keep controlled props strictly authoritative via `store.resolve_state(...)`, and reclaim unmounted entries after `DEFAULT_GRACE_EPOCHS` (`4` frames) on `finish_frame()` unless protected by `preserve_scope`.

#### Scenario: Two windows render identical widget keys independently
- **WHEN** two independent app instances render widgets sharing the same string key with separate `WidgetStore` handles
- **THEN** state mutations in one window never affect the other

#### Scenario: Unmounted dynamic view reclaims WidgetStore memory
- **WHEN** a dynamic tab or route unmounts for more than 4 committed frames without `preserve_scope`
- **THEN** its orphaned entries are swept from `WidgetStore` cleanly

### Requirement: Pure-Rust DesktopHost with optional native-host boundary
All file/folder dialogs, clipboard operations, and `WindowAction` dispatches MUST route through `cx.host()` (`DesktopHost = FileDialogProvider + ClipboardProvider + WindowControlProvider`), defaulting to `NoopHost` or scriptable `HeadlessHost`. Default builds MUST NOT link blocking OS dialog crates; native OS adapters MUST be gated behind optional `native-host` while preserving `#![forbid(unsafe_code)]`.

#### Scenario: Headless test drives Upload through HeadlessHost
- **WHEN** a headless test queues files on `HeadlessHost` and clicks an `Upload` trigger
- **THEN** `Upload` receives the queued files deterministically with zero native OS dialog popup
