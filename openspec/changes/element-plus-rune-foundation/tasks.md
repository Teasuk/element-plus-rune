# Tasks

## Wave 0 — Foundation Crates, Tooling & Vertical Slice

- [x] 0.1 Create workspace `Cargo.toml` (Rust 2024, pinned `anomalyco/rune` rev `1bdd76cff6eb87317b854ca6e9db1b7e2a9671db`, `profile.dev`/`test`/`test-quick`, `#![forbid(unsafe_code)]`, `unused_must_use = "deny"`).
- [x] 0.2 Implement `crates/ep-tokens`: IEC 61966-2-1 sRGB LUT, authentic Element Plus `2.14.10` `color-mix` light/dark generator (`#409EFF`/`#67C23A`/`#E6A23C`/`#F56C6C`/`#909399`, dark `#141414` + `mix-overlay-color`), `ElSeedToken`, `ElTheme`, `ComponentSize`, `DensityProfile`, `font_tabular`, `CustomToken`, `ElLocale` (`en-US` & `zh-CN` matching `.ref/element-plus/packages/locale/lang/{en,zh-cn}.ts`), `CustomLocale`, calendar/time value types, and unit tests.
- [x] 0.3 Implement `crates/ep-primitives`: `UiCtx`, 4-tier `OverlayCollector`, `ElApp`, `configure_cx`, `cx.memo` overlay replay, zero-`thread_local!` `WidgetStore` (4-frame Epoch GC + `preserve_scope`), `DesktopHost` (`NoopHost`/`HeadlessHost`, optional `native-host`), core `ElIcon` subset, `ime`, `motion`, `dnd`, and canonical `primitives/*` (`FieldChrome`, `FieldClearButton`, `PopperFrame`, `PopupDismiss`, `PopupTriggerController`, `MenuSurfaceCard`, `MenuRow`, `MenuRowPalette`, `MenuFocusState`, `CheckIndicator`, `ConcentricRing`, `CircularArc`, `OverlayScrollbar`, `SelectionModel`, `DragSession`, `IconSource`, `Slot`, `PartModifiers<P>`).
- [x] 0.4 Implement `ep-primitives/testing` (`RuneTestHarness`, multi-frame `drivers`, invariant/motion/0-FPS/GC `assertions`, 8-way `run_matrix`, BOM-free `ScriptBuilder`) and black-box `crates/ep-primitives/tests/custom_widget_contract.rs` (+ doc-tests).
- [x] 0.5 Create `tools/sync_ep_icons.py` to sync official `@element-plus/icons-vue` `v2.3.2` SVGs (`293` `.svg` files) from `.ref/element-plus-icons/packages/svg/` into `crates/ep-widgets/src/icons/` without hand-authored paths.
- [x] 0.6 Create `crates/ep-widgets` scaffold with category Cargo features (`basic`, `configuration`, `form`, `data`, `navigation`, `feedback`, `others`, `widgets-full`, `full-icons`) and initial vertical slice (`Button`/`ButtonGroup`, `Icon`, `ConfigProvider`).
- [x] 0.7 Create `crates/element-plus-rune` umbrella facade + `prelude` and verify zero warnings across `--no-default-features`, `--all-features`, and individual category feature flags.
- [x] 0.8 Create `examples/ep-gallery` shell (`Overview`, 7-category sidebar collapsing to `Drawer` below `768px`, live Light/Dark/Primary/Size/Density/Locale controls, selectable docs prose, `--scene`/`--component`/`--demo`/`--dark`/`--snap`/`--script`/`--strip` CLI flags).
- [x] 0.9 Scaffold `tools/parity` (Python venv + `pytest` unit tests + Vue 3 `element-plus@2.14.10` Playwright runner + `mapping.toml` + dual-track `tier1-official`/`tier2-desktop` validator enforcing zero Tier-1 spoofing).
- [x] 0.10 Wave 0 verification gate: `cargo check --workspace --all-targets`, `cargo test --profile test-quick --workspace`, DX12 `--snap` visual check of `Button`/`Icon`/`ConfigProvider` (light & dark), and `tools/parity` unit tests passing.

## Wave 1 — Basic, Configuration & Others (15 Docs Pages)

- [x] 1.1 Finalize `Button` / `ButtonGroup` (all types, `plain`/`text`/`bg`/`link`/`round`/`circle`/`loading`/`disabled`, `size`, `PartModifiers`) and `Icon` (official 293 synced icons, spinning loading, `IconSource`).
- [x] 1.2 Implement design token gallery pages: `Border`, `Color` (live `light-1..9` & `dark-2` swatches in light/dark), `Typography` (scale, CJK/Latin/emoji fallback, `font_tabular`).
- [x] 1.3 Implement `Container` (`Header`/`Aside`/`Main`/`Footer`), `Layout` (`Row`/`Col` 24-col responsive grid), `Space`, and `Scrollbar` (reusing `OverlayScrollbar`).
- [x] 1.4 Implement `Link`, `Text`, `Splitter` (`SplitterPanel`, zero-drift drag + Escape cancel + `.frame_motion(Anim::INSTANT)`), `ConfigProvider`, `Divider`, and `Watermark`.
- [x] 1.5 Wire interactive `ep-gallery` pages, `RuneTestHarness` tests, DX12 `--snap` inspection (incl. `480px`/`720px`/`1024px` reflow), and `tools/parity` baselines for Wave 1.

## Wave 2 — Feedback & Navigation (19 Docs Pages)

- [x] 2.1 Build shared `Popper` positioning/arrow engine over `PopperFrame`, then implement `Tooltip`, `Popover`, and `Popconfirm` (hover delay bridge, Escape dismiss, focus return, lazy locale copy).
- [x] 2.2 Implement `Alert`, `Dialog`, `Drawer`, `Loading` (fullscreen/directive-style overlay with `CircularArc`), `Message`, `MessageBox`, and `Notification` (4-tier z-order draining).
- [x] 2.3 Implement `Affix`, `Anchor` (`AnchorLink`, `scroll_to_glide` + bidirectional scroll-spy), `Backtop`, `Breadcrumb` (`BreadcrumbItem`), and `PageHeader`.
- [x] 2.4 Implement `Dropdown` (`DropdownMenu`/`DropdownItem`), `Menu` (`MenuItem`/`MenuItemGroup`/`SubMenu`, collapse mode, `Anim::INSTANT` hover), `Steps` (`Step`), and `Tabs` (`TabPane`, fixed-topology sliding ink bar, editable/closable tabs).
- [x] 2.5 Wire interactive `ep-gallery` pages, `RuneTestHarness` tests (multi-frame hold/Escape/hover sweep/0-FPS idle), DX12 `--snap`/`--strip` captures, and `tools/parity` baselines for Wave 2.

## Wave 3 — Form Core (16 Docs Pages)

- [x] 3.1 Implement `Input` (textarea/autosize/password/clearable/count/`EditLens`/`PartModifiers`), `InputNumber`, `InputTag`, and `InputOtp` (focused-cell-only highlight).
- [x] 3.2 Implement `Checkbox` (`CheckboxGroup`/`CheckboxButton`), `Radio` (`RadioGroup`/`RadioButton`, concentric borderless rings), `Switch` (fixed-topology thumb motion), `Slider` (zero-drift drag + range + stops), and `Rate`.
- [x] 3.3 Implement `Select` (`Option`/`OptionGroup`, filterable/multiple/clearable/`Anim::INSTANT` listbox), `Autocomplete`, and `Mention`.
- [x] 3.4 Implement `Form` (`FormItem`, validation rules, label positions, inline/size inheritance), `Upload` (wired through `DesktopHost::pick_files` + drag-and-drop), `Transfer` (lazy locale, search, selection), and `Cascader` (+ `CascaderPanel`).
- [x] 3.5 Wire interactive `ep-gallery` pages, `RuneTestHarness` tests (form validation, Escape drag rollback, controlled clearable, focus retention), DX12 captures, and `tools/parity` baselines for Wave 3.

## Wave 4 — Data Core (20 Docs Pages)

- [x] 4.1 Implement `Avatar` (`AvatarGroup`), `Badge`, `Card`, `Descriptions` (`DescriptionsItem`), `Empty`, `Result`, `Skeleton` (`SkeletonItem`), `Statistic` (`Countdown`, `font_tabular`), `Tag` (`CheckTag`), and `Timeline` (`TimelineItem`).
- [x] 4.2 Implement `Carousel` (`CarouselItem`, indicator/arrow motion), `Collapse` (`CollapseItem`/`CollapseTransition`, fixed-topology disclosure), `Progress` (line/circle/dashboard using WGSL `CircularArc`), `Segmented` (non-overshooting sliding thumb), and `Tour` (`TourStep`).
- [x] 4.3 Implement `Image` (`ImageViewer` overlay zoom/rotate/keyboard), `InfiniteScroll`, `Pagination` (jumper/sizes/lazy locale), `Tree` (`aria_disabled` rows with clickable expand chevrons, checkboxes, filter/drag), and `Table` (`TableColumn`, sort/filter/selection/fixed cols/expandable rows/nested overlay cells).
- [x] 4.4 Wire interactive `ep-gallery` pages, `RuneTestHarness` tests (nested cell popovers, memo replay, tree keyboard/mouse exclusivity), DX12 captures, and `tools/parity` baselines for Wave 4.

## Wave 5 — Advanced Pickers, Virtualized V2 & Release Gate (12 Docs Pages)

- [ ] 5.1 Implement `ColorPickerPanel` and `ColorPicker` (2D SV layer without double-gamma crush, hue/alpha sliders, presets, formats).
- [ ] 5.2 Implement `TimeSelect`, `TimePicker`, `DatePickerPanel`, `DatePicker` (single/range/month/year/shortcuts), `DateTimePicker`, and `Calendar` (respecting `ElLocale` weekday/month/`first_day_of_week`).
- [ ] 5.3 Implement `TreeSelect` and official virtualized components: `SelectV2`, `TreeV2`, and `TableV2` (`AutoResizer`, `O(visible rows)` virtualization, dual-axis `OverlayScrollbar`, `0-FPS` idle).
- [ ] 5.4 Complete all 83 `ep-gallery` routes with full interactive demos, API & Token tables, and `mapping.toml` accounting across all 81 `.ref/element-plus/docs/examples/` dirs (`605` `.vue` demos).
- [ ] 5.5 Full workspace release gate: `cargo check --workspace --all-targets`, all `element-plus-rune` Cargo feature subsets (0 warnings), `cargo test --workspace`, 8-way matrix + `WidgetStore` GC sweep across all 83 routes (`Non-idle static pages == 0`), WASM/WebGPU check (`cargo check -p ep-gallery --target wasm32-unknown-unknown` if target installed), DX12 visual audit, and `tools/parity check` exiting `0`.
