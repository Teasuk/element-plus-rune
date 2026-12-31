# official-component-matrix Specification

## Purpose

Enumerate and track the complete Element Plus `2.14.10` official component matrix (7 categories, 82 docs pages = 79 interactive components + 3 design token pages) and official `@element-plus/icons-vue` `v2.3.2` SVG icon sync.

## ADDED Requirements

### Requirement: Complete seven-category Element Plus 2.14.10 component inventory
`ep-widgets` and `ep-gallery` SHALL cover all 7 official Element Plus `2.14.10` sidebar categories verified from `.ref/element-plus` (**82 docs pages** = 79 interactive components + 3 design pages, backed by **81** `docs/examples/` directories and **605** `.vue` demos).

#### Scenario: Category coverage matches official sidebar taxonomy
- **WHEN** auditing `ep-widgets` and `ep-gallery` routes against `.ref/element-plus/docs/.vitepress/crowdin/en-US/pages/component.json`
- **THEN** all 7 categories are present: Basic (`12`: `Button`/`ButtonGroup`, `Border`*, `Color`*, `Container`/`Header`/`Aside`/`Main`/`Footer`, `Icon`, `Layout`/`Row`/`Col`, `Link`, `Text`, `Scrollbar`, `Space`, `Splitter`/`SplitterPanel`, `Typography`*), Configuration (`1`: `ConfigProvider`), Form (`25`), Data (`23`), Navigation (`9`), Feedback (`10`), and Others (`2`: `Divider`, `Watermark`)

#### Scenario: Form, Data, Navigation, and Feedback sub-inventories are complete
- **WHEN** verifying individual component pages in Form, Data, Navigation, and Feedback
- **THEN** Form covers `Autocomplete`, `Cascader`/`CascaderPanel`, `Checkbox`, `ColorPickerPanel`, `ColorPicker`, `DatePickerPanel`, `DatePicker`, `DateTimePicker`, `Form`, `Input`, `InputNumber`, `InputTag`, `InputOtp`, `Mention`, `Radio`, `Rate`, `Select`, `SelectV2`, `Slider`, `Switch`, `TimePicker`, `TimeSelect`, `Transfer`, `TreeSelect`, `Upload`; Data covers `Avatar`, `Badge`, `Calendar`, `Card`, `Carousel`, `Collapse`, `Descriptions`, `Empty`, `Image`, `InfiniteScroll`, `Pagination`, `Progress`, `Result`, `Skeleton`, `Table`, `TableV2`/`AutoResizer`, `Tag`/`CheckTag`, `Timeline`, `Tour`, `Tree`, `TreeV2`, `Statistic`/`Countdown`, `Segmented`; Navigation covers `Affix`, `Anchor`, `Backtop`, `Breadcrumb`, `Dropdown`, `Menu`, `PageHeader`, `Steps`, `Tabs`; Feedback covers `Alert`, `Dialog`, `Drawer`, `Loading`, `Message`, `MessageBox`, `Notification`, `Popconfirm`, `Popover`, `Tooltip`/`Popper`

#### Scenario: Every component and demo provides genuine interactivity
- **WHEN** any of the 79 interactive components or their `ep-gallery` demos is mounted with optional controlled callbacks omitted
- **THEN** uncontrolled fallback state in `WidgetStore` enables full real pointer and keyboard interactivity with zero static stubs

### Requirement: Official SVG icon catalog synced via generator script
`tools/sync_ep_icons.py` MUST generate icon definitions directly from `.ref/element-plus-icons/packages/svg/` (`v2.3.2`, **293** `.svg` files). Hand-authored approximate SVG paths for Element Plus icons MUST NOT be introduced. `ep-primitives` SHALL bundle only the minimal core icon subset; `full-icons` enables all 293 icons in `ep-widgets`.

#### Scenario: Syncing official icons reproducibly
- **WHEN** running `tools/sync_ep_icons.py` against `.ref/element-plus-icons` (`v2.3.2`)
- **THEN** generated Rust icon tables cover all 293 official SVGs deterministically and compile with zero warnings under `--features full-icons`

### Requirement: Official virtualized components maintain O(visible rows) rendering
`SelectV2`, `TreeV2`, and `TableV2` (`AutoResizer`) MUST virtualize their visible viewport windows using shared `OverlayScrollbar` and `SelectionModel` primitives so large datasets keep element counts `O(visible rows)` and settle to `0 FPS` idle.

#### Scenario: Scrolling a large TableV2 or SelectV2 dataset
- **WHEN** `TableV2` or `SelectV2` renders thousands of rows/items and scrolls rapidly
- **THEN** only visible windowed rows are emitted into the Rune tree and idle frames drop to `0 FPS` once scrolling stops
