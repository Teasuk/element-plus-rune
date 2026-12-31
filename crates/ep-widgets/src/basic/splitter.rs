//! Element Plus `2.14.10` `Splitter` & `SplitterPanel` (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/splitter/` and
//! `.ref/element-plus/packages/theme-chalk/src/splitter.scss`:
//! - Zero-width/height `SplitBar` seam wrapper with a `16px` interactive dragger hit zone centered
//!   over a `2px` rail (`border-color-light`, hover `primary-light-5`, active `primary-light-3`).
//! - Optional `lazy` preview rail (`opacity: 0.4`) shifted via `--el-splitter-bar-offset` while
//!   dragging and committed on pointer release.
//! - Flanking `16×24` / `24×16` quick-collapse buttons (`border-radius-small` = `2px`, `opacity: 0`
//!   at rest / `1` on bar hover) with official `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown`
//!   (`12px`) icons and `.keyboard_focus_only()` focus behavior.
//! - 1:1 drag math: captures the exact pre-drag snapshot on `Phase::Down` in both Rune drag
//!   scratch (`d.data` / `d.set_data_rect`) and `WidgetStore`, computes absolute targets from
//!   `start + delta` (never incremental per-frame accumulation), and rolls back verbatim when
//!   `d.cancelled()` (`Escape`).

use std::collections::HashMap;
use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, ARROW_UP};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::Slot;
use ep_primitives::store::WidgetStore;
use rune::{
    Anim, Cursor, Drag, DragHandler, El, Phase, StateAccess, Transition, Tx, TxHandler, col, el,
    row,
};

const RAIL_PX: f32 = 2.0;
const DRAGGER_PX: f32 = 16.0;
const DRAGGER_HALF_PX: f32 = DRAGGER_PX * 0.5;
const COLLAPSE_SHORT_PX: f32 = 16.0;
const COLLAPSE_LONG_PX: f32 = 24.0;
const COLLAPSE_CENTER_OFFSET_PX: f32 = 12.0;
const COLLAPSE_ICON_PX: f32 = 12.0;
const DEFAULT_CONTAINER_FALLBACK_PX: f32 = 600.0;
const EPS: f32 = 1e-4;

/// Orientation of a [`Splitter`] container matching Element Plus `SplitterProps['layout']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitterLayout {
    #[default]
    Horizontal,
    Vertical,
}

/// Which side of a split bar triggered a collapse/expand action (`'start' | 'end'`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SplitterCollapseType {
    Start,
    End,
}

/// Size specification matching Element Plus `string | number` (`px` or `%`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SplitterSize {
    /// Logical pixels (matching numeric props or `"120px"`).
    Px(f32),
    /// Percentage in `0.0..=100.0` (matching CSS percentage strings such as `"30%"`).
    Percent(f32),
}

impl SplitterSize {
    fn to_px(self, container_size: f32) -> f32 {
        match self {
            Self::Px(px) if px.is_finite() => px.max(0.0),
            Self::Percent(pct) if pct.is_finite() => {
                (pct.clamp(0.0, 100.0) * 0.01) * container_size.max(0.0)
            }
            _ => 0.0,
        }
    }

    fn to_ratio(self, container_size: f32) -> f32 {
        match self {
            Self::Px(px) if px.is_finite() => {
                let span = container_size.max(EPS);
                (px.max(0.0) / span).max(0.0)
            }
            Self::Percent(pct) if pct.is_finite() => (pct.clamp(0.0, 100.0) * 0.01).max(0.0),
            _ => 0.0,
        }
    }
}

/// Type-erased resize callback: `(state_access, bar_index, sizes_px, tx)`.
type ResizeHandler = Rc<dyn Fn(StateAccess<'_>, usize, Vec<f32>, &mut Tx)>;
/// Type-erased collapse callback: `(state_access, bar_index, collapse_type, sizes_px, tx)`.
type CollapseHandler =
    Rc<dyn Fn(StateAccess<'_>, usize, SplitterCollapseType, Vec<f32>, &mut Tx)>;

/// Single panel inside a [`Splitter`] container (`<el-splitter-panel>`).
pub struct SplitterPanel {
    key: Option<String>,
    size: Option<SplitterSize>,
    default_size: Option<SplitterSize>,
    min: SplitterSize,
    max: Option<SplitterSize>,
    resizable: bool,
    collapsible_start: bool,
    collapsible_end: bool,
    content: Slot,
    start_collapsible_icon: Option<Slot>,
    end_collapsible_icon: Option<Slot>,
}

impl Default for SplitterPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl SplitterPanel {
    /// Creates an empty, resizable, non-collapsible panel matching Element Plus defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            size: None,
            default_size: None,
            min: SplitterSize::Px(0.0),
            max: None,
            resizable: true,
            collapsible_start: false,
            collapsible_end: false,
            content: Slot::default(),
            start_collapsible_icon: None,
            end_collapsible_icon: None,
        }
    }

    /// Sets an explicit key suffix for this panel wrapper.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Controlled size in logical pixels (`Some(px)`) or automatic fill (`None`).
    pub fn size(mut self, size: Option<f32>) -> Self {
        self.size = size.map(SplitterSize::Px);
        self
    }

    /// Controlled size specified as either pixels or percentage ([`SplitterSize`]).
    pub fn size_spec(mut self, size: SplitterSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Controlled size as a percentage in `0.0..=100.0` (e.g. `30.0` for `"30%"`).
    pub fn size_pct(mut self, pct: f32) -> Self {
        self.size = Some(SplitterSize::Percent(pct));
        self
    }

    /// Initial uncontrolled size in logical pixels.
    pub fn default_size(mut self, px: f32) -> Self {
        self.default_size = Some(SplitterSize::Px(px));
        self
    }

    /// Initial uncontrolled size as a percentage in `0.0..=100.0`.
    pub fn default_size_pct(mut self, pct: f32) -> Self {
        self.default_size = Some(SplitterSize::Percent(pct));
        self
    }

    /// Minimum allowed size in logical pixels (default `0.0`).
    pub fn min(mut self, min: f32) -> Self {
        self.min = SplitterSize::Px(min.max(0.0));
        self
    }

    /// Minimum allowed size as a percentage in `0.0..=100.0`.
    pub fn min_pct(mut self, pct: f32) -> Self {
        self.min = SplitterSize::Percent(pct);
        self
    }

    /// Maximum allowed size in logical pixels (`None` defaults to container span).
    pub fn max(mut self, max: Option<f32>) -> Self {
        self.max = max.map(|v| SplitterSize::Px(v.max(0.0)));
        self
    }

    /// Maximum allowed size as a percentage in `0.0..=100.0`.
    pub fn max_pct(mut self, pct: f32) -> Self {
        self.max = Some(SplitterSize::Percent(pct));
        self
    }

    /// Whether split bars adjacent to this panel can be dragged (default `true`).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Enables or disables quick collapse buttons on both edges (default `false`).
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible_start = collapsible;
        self.collapsible_end = collapsible;
        self
    }

    /// Controls start-edge collapse capability (default `false`).
    pub fn collapsible_start(mut self, start: bool) -> Self {
        self.collapsible_start = start;
        self
    }

    /// Controls end-edge collapse capability (default `false`).
    pub fn collapsible_end(mut self, end: bool) -> Self {
        self.collapsible_end = end;
        self
    }

    /// Sets panel content from any [`Slot`] (string, [`El`], or `Slot::render`).
    pub fn child(mut self, child: impl Into<Slot>) -> Self {
        self.content = child.into();
        self
    }

    /// Sets panel content from a pre-built [`El`].
    pub fn content(mut self, el: El) -> Self {
        self.content = Slot::el(el);
        self
    }

    /// Overrides the start-edge collapse icon slot (`#start-collapsible`).
    pub fn start_collapsible_icon(mut self, slot: impl Into<Slot>) -> Self {
        self.start_collapsible_icon = Some(slot.into());
        self
    }

    /// Overrides the end-edge collapse icon slot (`#end-collapsible`).
    pub fn end_collapsible_icon(mut self, slot: impl Into<Slot>) -> Self {
        self.end_collapsible_icon = Some(slot.into());
        self
    }
}

/// Element Plus `2.14.10` `Splitter` container (`<el-splitter>`).
pub struct Splitter {
    key: String,
    layout: SplitterLayout,
    lazy: bool,
    panels: Vec<SplitterPanel>,
    controlled_sizes: Option<Vec<f32>>,
    on_resize: Option<ResizeHandler>,
    on_resize_start: Option<ResizeHandler>,
    on_resize_end: Option<ResizeHandler>,
    on_collapse: Option<CollapseHandler>,
}

impl Splitter {
    /// Creates a horizontal, non-lazy `Splitter` keyed by `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            layout: SplitterLayout::Horizontal,
            lazy: false,
            panels: Vec::new(),
            controlled_sizes: None,
            on_resize: None,
            on_resize_start: None,
            on_resize_end: None,
            on_collapse: None,
        }
    }

    /// Sets split direction (`Horizontal` default or `Vertical`).
    pub fn layout(mut self, layout: SplitterLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Shows a translucent preview bar while dragging and commits only on release.
    pub fn lazy(mut self, lazy: bool) -> Self {
        self.lazy = lazy;
        self
    }

    /// Appends a single [`SplitterPanel`].
    pub fn panel(mut self, panel: SplitterPanel) -> Self {
        self.panels.push(panel);
        self
    }

    /// Appends multiple [`SplitterPanel`]s in order.
    pub fn panels(mut self, panels: impl IntoIterator<Item = SplitterPanel>) -> Self {
        self.panels.extend(panels);
        self
    }

    /// Sets controlled panel sizes in logical pixels (takes precedence over `WidgetStore`).
    pub fn sizes(mut self, sizes: Vec<f32>) -> Self {
        self.controlled_sizes = Some(sizes);
        self
    }

    /// Clears cached uncontrolled ratios and collapse snapshots for `key` in the current scope.
    pub fn reset_state(cx: &UiCtx, key: &str) {
        cx.store().remove::<SplitterState>(cx.scope(), key);
    }

    /// Registers a typed resize callback `(state, bar_index, sizes_px, tx)`.
    pub fn on_resize<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(move |s: StateAccess<'_>, idx, sizes, tx| {
            f(s.downcast::<S>(), idx, sizes, tx);
        }));
        self
    }

    /// Registers a type-erased resize callback `(state_access, bar_index, sizes_px, tx)`.
    pub fn on_resize_any(
        mut self,
        f: impl Fn(StateAccess<'_>, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize = Some(Rc::new(f));
        self
    }

    /// Registers a typed resize-start callback `(state, bar_index, sizes_px, tx)`.
    pub fn on_resize_start<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize_start = Some(Rc::new(move |s: StateAccess<'_>, idx, sizes, tx| {
            f(s.downcast::<S>(), idx, sizes, tx);
        }));
        self
    }

    /// Registers a type-erased resize-start callback.
    pub fn on_resize_start_any(
        mut self,
        f: impl Fn(StateAccess<'_>, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize_start = Some(Rc::new(f));
        self
    }

    /// Registers a typed resize-end callback `(state, bar_index, sizes_px, tx)`.
    pub fn on_resize_end<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize_end = Some(Rc::new(move |s: StateAccess<'_>, idx, sizes, tx| {
            f(s.downcast::<S>(), idx, sizes, tx);
        }));
        self
    }

    /// Registers a type-erased resize-end callback.
    pub fn on_resize_end_any(
        mut self,
        f: impl Fn(StateAccess<'_>, usize, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_resize_end = Some(Rc::new(f));
        self
    }

    /// Registers a typed collapse callback `(state, bar_index, collapse_type, sizes_px, tx)`.
    pub fn on_collapse<S: 'static>(
        mut self,
        f: impl Fn(&mut S, usize, SplitterCollapseType, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_collapse = Some(Rc::new(move |s: StateAccess<'_>, idx, kind, sizes, tx| {
            f(s.downcast::<S>(), idx, kind, sizes, tx);
        }));
        self
    }

    /// Registers a type-erased collapse callback.
    pub fn on_collapse_any(
        mut self,
        f: impl Fn(StateAccess<'_>, usize, SplitterCollapseType, Vec<f32>, &mut Tx) + 'static,
    ) -> Self {
        self.on_collapse = Some(Rc::new(f));
        self
    }

    /// Builds the `Splitter` element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        render_splitter(self, cx)
    }
}

#[derive(Clone, Copy, Debug)]
struct SplitterRect([f32; 4]);

#[derive(Clone, Debug)]
struct SplitterState {
    sizes_frac: Vec<f32>,
    collapsed_saved: HashMap<usize, f32>,
    dragging_bar: Option<usize>,
    drag_start_fracs: Option<Vec<f32>>,
    lazy_preview: Option<(usize, f32)>,
}

impl SplitterState {
    fn with_fracs(sizes_frac: Vec<f32>) -> Self {
        Self {
            sizes_frac,
            collapsed_saved: HashMap::new(),
            dragging_bar: None,
            drag_start_fracs: None,
            lazy_preview: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PanelLimits {
    min: SplitterSize,
    max: Option<SplitterSize>,
}

impl PanelLimits {
    fn min_px(self, container_size: f32) -> f32 {
        self.min.to_px(container_size)
    }

    fn max_px(self, container_size: f32) -> f32 {
        self.max
            .map_or(container_size.max(0.0), |m| m.to_px(container_size))
    }
}

#[derive(Clone, Copy, Debug)]
struct BarCapability {
    resizable: bool,
    start_collapsible: bool,
    end_collapsible: bool,
}

fn normalize_ratios(entries: Vec<Option<f32>>) -> Vec<f32> {
    let n = entries.len();
    if n == 0 {
        return Vec::new();
    }
    let empty_count = entries.iter().filter(|e| e.is_none()).count();
    let total_known: f32 = entries.iter().filter_map(|e| *e).sum();

    // Matches Element Plus `useSize.ts`: scale down when `total > 1` or no empty slots,
    // otherwise distribute the remaining space evenly across unspecified panels.
    let mut out = if total_known > 1.0 || empty_count == 0 {
        if total_known > EPS {
            let scale = 1.0 / total_known;
            entries
                .into_iter()
                .map(|e| e.map_or(0.0, |v| (v * scale).max(0.0)))
                .collect()
        } else {
            vec![1.0 / (n as f32); n]
        }
    } else {
        let avg_rest = (1.0 - total_known).max(0.0) / (empty_count as f32);
        entries
            .into_iter()
            .map(|e| e.unwrap_or(avg_rest).max(0.0))
            .collect()
    };

    let final_sum: f32 = out.iter().sum();
    if final_sum > EPS && (final_sum - 1.0).abs() > 1e-3 {
        let inv = 1.0 / final_sum;
        for v in &mut out {
            *v *= inv;
        }
    }
    out
}

fn resolve_default_fracs(panels: &[SplitterPanel], container_size: f32) -> Vec<f32> {
    let entries = panels
        .iter()
        .map(|p| {
            p.default_size
                .or(p.size)
                .map(|s| s.to_ratio(container_size))
        })
        .collect();
    normalize_ratios(entries)
}

fn resolve_controlled_fracs(
    panels: &[SplitterPanel],
    controlled_sizes: Option<&[f32]>,
    container_size: f32,
) -> Option<Vec<f32>> {
    if let Some(sizes) = controlled_sizes
        && sizes.len() == panels.len()
        && !sizes.is_empty()
    {
        let entries = sizes
            .iter()
            .map(|&px| Some(SplitterSize::Px(px).to_ratio(container_size)))
            .collect();
        return Some(normalize_ratios(entries));
    }
    if panels.iter().any(|p| p.size.is_some()) {
        let entries = panels
            .iter()
            .map(|p| p.size.map(|s| s.to_ratio(container_size)))
            .collect();
        return Some(normalize_ratios(entries));
    }
    None
}

fn is_collapsible(
    panel: &SplitterPanel,
    size: f32,
    next_panel: &SplitterPanel,
    next_size: f32,
) -> bool {
    if panel.collapsible_end && size > EPS {
        return true;
    }
    if next_panel.collapsible_start && next_size <= EPS && size > EPS {
        return true;
    }
    false
}

fn compute_bar_capabilities(
    panels: &[SplitterPanel],
    sizes_px: &[f32],
    limits: &[PanelLimits],
    container_size: f32,
) -> Vec<BarCapability> {
    let mut out = Vec::with_capacity(panels.len().saturating_sub(1));
    for i in 0..panels.len().saturating_sub(1) {
        let pa = &panels[i];
        let pb = &panels[i + 1];
        let sa = sizes_px[i];
        let sb = sizes_px[i + 1];
        let pa_min = limits[i].min_px(container_size);
        let pb_min = limits[i + 1].min_px(container_size);

        let resizable = pa.resizable
            && pb.resizable
            && (sa > EPS || pa_min <= EPS)
            && (sb > EPS || pb_min <= EPS);
        let start_collapsible = is_collapsible(pa, sa, pb, sb);
        let end_collapsible = is_collapsible(pb, sb, pa, sa);

        out.push(BarCapability {
            resizable,
            start_collapsible,
            end_collapsible,
        });
    }
    out
}

/// Computes resized pixel sizes from an immutable `Phase::Down` snapshot and cumulative `offset`.
///
/// Mirrors `.ref/element-plus/packages/components/splitter/src/hooks/useResize.ts`:
/// - When dragging left/up past an already-collapsed panel, finds the nearest non-zero panel.
/// - Clamps both adjacent panels against `[min, max]` in logical pixels without drift.
fn clamp_resize_pair(
    start_px: &[f32],
    bar_idx: usize,
    offset: f32,
    limits: &[PanelLimits],
    container_size: f32,
) -> (usize, f32, Vec<f32>) {
    let n = start_px.len();
    if n < 2 || bar_idx + 1 >= n {
        return (bar_idx, 0.0, start_px.to_vec());
    }

    let mut merged_idx = bar_idx;
    if offset < 0.0 && start_px[bar_idx] <= EPS {
        for i in (0..=bar_idx).rev() {
            if start_px[i] > EPS {
                merged_idx = i;
                break;
            }
        }
    }
    let next_idx = merged_idx + 1;
    let mut num_sizes = start_px.to_vec();
    let pair_sum = (num_sizes[merged_idx] + num_sizes[next_idx]).max(0.0);

    let start_min = limits[merged_idx].min_px(container_size);
    let end_min = limits[next_idx].min_px(container_size);
    let start_max = limits[merged_idx]
        .max_px(container_size)
        .max(start_min)
        .min(container_size.max(start_min));
    let end_max = limits[next_idx]
        .max_px(container_size)
        .max(end_min)
        .min(container_size.max(end_min));

    let mut merged_offset = if offset.is_finite() { offset } else { 0.0 };
    if num_sizes[merged_idx] + merged_offset < start_min {
        merged_offset = start_min - num_sizes[merged_idx];
    }
    if num_sizes[next_idx] - merged_offset < end_min {
        merged_offset = num_sizes[next_idx] - end_min;
    }
    if num_sizes[merged_idx] + merged_offset > start_max {
        merged_offset = start_max - num_sizes[merged_idx];
    }
    if num_sizes[next_idx] - merged_offset > end_max {
        merged_offset = num_sizes[next_idx] - end_max;
    }

    let clamped_cur = (num_sizes[merged_idx] + merged_offset).clamp(0.0, pair_sum);
    let applied_offset = clamped_cur - num_sizes[merged_idx];
    num_sizes[merged_idx] = clamped_cur;
    num_sizes[next_idx] = (pair_sum - clamped_cur).max(0.0);
    (merged_idx, applied_offset, num_sizes)
}

fn fracs_to_px(fracs: &[f32], container_size: f32) -> Vec<f32> {
    let span = container_size.max(0.0);
    fracs.iter().map(|f| f.max(0.0) * span).collect()
}

fn px_to_fracs(px: &[f32], container_size: f32) -> Vec<f32> {
    let total: f32 = px.iter().map(|v| v.max(0.0)).sum();
    let denom = if total > EPS {
        total
    } else {
        container_size.max(EPS)
    };
    px.iter().map(|v| (v.max(0.0) / denom).clamp(0.0, 1.0)).collect()
}

#[allow(clippy::too_many_arguments)]
fn apply_collapse(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    bar_idx: usize,
    collapse_type: SplitterCollapseType,
    limits: &[PanelLimits],
    fallback_fracs: &[f32],
    container_size: f32,
) -> Vec<f32> {
    let updated_fracs = store
        .update(
            scope,
            key,
            || SplitterState::with_fracs(fallback_fracs.to_vec()),
            |entry| {
                let mut fracs = if entry.sizes_frac.len() == fallback_fracs.len() {
                    entry.sizes_frac.clone()
                } else {
                    fallback_fracs.to_vec()
                };
                if bar_idx + 1 >= fracs.len() {
                    return;
                }
                let (cur_idx, tgt_idx) = match collapse_type {
                    SplitterCollapseType::Start => (bar_idx, bar_idx + 1),
                    SplitterCollapseType::End => (bar_idx + 1, bar_idx),
                };
                let cur_sz = fracs[cur_idx];
                let tgt_sz = fracs[tgt_idx];

                if cur_sz > EPS && tgt_sz > EPS {
                    fracs[cur_idx] = 0.0;
                    fracs[tgt_idx] = tgt_sz + cur_sz;
                    entry.collapsed_saved.insert(bar_idx, cur_sz);
                } else {
                    let total = cur_sz + tgt_sz;
                    let span = container_size.max(EPS);
                    let tgt_min = (limits[tgt_idx].min_px(span) / span).clamp(0.0, total);
                    let cached = entry.collapsed_saved.get(&bar_idx).copied();
                    let target_restore = cached
                        .filter(|&v| v > EPS)
                        .unwrap_or_else(|| if tgt_min > EPS { tgt_min } else { total * 0.5 })
                        .clamp(0.0, total);
                    fracs[tgt_idx] = target_restore;
                    fracs[cur_idx] = (total - target_restore).max(0.0);
                }
                entry.sizes_frac = fracs;
            },
        )
        .sizes_frac;
    fracs_to_px(&updated_fracs, container_size)
}

#[derive(Clone)]
struct CollapseButtonSpec {
    root_key: String,
    bar_idx: usize,
    collapse_type: SplitterCollapseType,
    horizontal: bool,
    limits: Vec<PanelLimits>,
    fallback_fracs: Vec<f32>,
    container_size: f32,
    custom_icon: Option<Slot>,
    on_collapse: Option<CollapseHandler>,
}

fn build_collapse_button(spec: CollapseButtonSpec, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_start = spec.collapse_type == SplitterCollapseType::Start;
    let (btn_w, btn_h) = if spec.horizontal {
        (COLLAPSE_SHORT_PX, COLLAPSE_LONG_PX)
    } else {
        (COLLAPSE_LONG_PX, COLLAPSE_SHORT_PX)
    };
    let icon_ref = match (spec.horizontal, is_start) {
        (true, true) => &ARROW_LEFT,
        (true, false) => &ARROW_RIGHT,
        (false, true) => &ARROW_UP,
        (false, false) => &ARROW_DOWN,
    };
    let suffix = if is_start { "start" } else { "end" };
    let aria_label = if is_start {
        "Collapse start panel"
    } else {
        "Collapse end panel"
    };

    let horizontal = spec.horizontal;
    let store_col = cx.store().clone();
    let scope_col = cx.scope().to_owned();
    let root_key = spec.root_key.clone();
    let bar_idx = spec.bar_idx;
    let collapse_type = spec.collapse_type;
    let limits = spec.limits;
    let fallback_fracs = spec.fallback_fracs;
    let container_size = spec.container_size;
    let on_collapse = spec.on_collapse;

    let icon_el = match spec.custom_icon {
        Some(slot) => slot.render_el(cx),
        None => ElIcon::new(icon_ref)
            .size(COLLAPSE_ICON_PX)
            .color(theme.text_color_regular)
            .build(cx),
    };

    let btn = el()
        .key(format!("{}/collapse-{suffix}-{}", spec.root_key, bar_idx))
        .role("button")
        .label(aria_label)
        .w(btn_w)
        .h(btn_h)
        .radius(theme.border_radius_small)
        .fill(theme.border_color_light)
        .hover_fill(theme.primary.light_5)
        .group_opacity(0.0, 1.0)
        .center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .transition(Transition::none())
        .on_press(TxHandler::from_erased(move |s, tx| {
            tx.instant();
            let live_span = store_col
                .get::<SplitterRect>(&scope_col, &root_key)
                .map(|r| if horizontal { r.0[2] } else { r.0[3] })
                .filter(|&v| v > 1.0)
                .unwrap_or(container_size);
            let next_px = apply_collapse(
                &store_col,
                &scope_col,
                &root_key,
                bar_idx,
                collapse_type,
                &limits,
                &fallback_fracs,
                live_span,
            );
            if let Some(cb) = &on_collapse {
                cb(s, bar_idx, collapse_type, next_px, tx);
            }
        }))
        .child(icon_el);

    let wrap_key = format!("{}/collapse-{suffix}-wrap-{}", spec.root_key, bar_idx);
    if spec.horizontal {
        let left_pin = if is_start {
            -COLLAPSE_CENTER_OFFSET_PX - btn_w * 0.5
        } else {
            COLLAPSE_CENTER_OFFSET_PX - btn_w * 0.5
        };
        el().key(wrap_key)
            .pin(Some(left_pin), Some(0.0), None, Some(0.0))
            .w(btn_w)
            .center()
            .transition(Transition::none())
            .child(btn)
    } else {
        let top_pin = if is_start {
            -COLLAPSE_CENTER_OFFSET_PX - btn_h * 0.5
        } else {
            COLLAPSE_CENTER_OFFSET_PX - btn_h * 0.5
        };
        el().key(wrap_key)
            .pin(Some(0.0), Some(top_pin), Some(0.0), None)
            .h(btn_h)
            .center()
            .transition(Transition::none())
            .child(btn)
    }
}

fn render_splitter(spec: Splitter, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let horizontal = spec.layout == SplitterLayout::Horizontal;
    let n = spec.panels.len();

    let measured_span = store
        .get::<SplitterRect>(scope, &spec.key)
        .map(|r| if horizontal { r.0[2] } else { r.0[3] })
        .filter(|&v| v > 1.0);
    let container_size = measured_span.unwrap_or(DEFAULT_CONTAINER_FALLBACK_PX);

    let limits: Vec<PanelLimits> = spec
        .panels
        .iter()
        .map(|p| PanelLimits {
            min: p.min,
            max: p.max,
        })
        .collect();

    let defaults = resolve_default_fracs(&spec.panels, container_size);
    let snap = store.get::<SplitterState>(scope, &spec.key);
    let controlled = resolve_controlled_fracs(
        &spec.panels,
        spec.controlled_sizes.as_deref(),
        container_size,
    );
    let live_fracs = if let Some(ctrl) = controlled {
        ctrl
    } else if let Some(st) = snap.as_ref().filter(|st| st.sizes_frac.len() == n) {
        st.sizes_frac.clone()
    } else {
        defaults
    };
    let live_px = fracs_to_px(&live_fracs, container_size);
    let dragging_bar = snap.as_ref().and_then(|st| st.dragging_bar);
    let lazy_preview = snap.as_ref().and_then(|st| st.lazy_preview);
    let caps = compute_bar_capabilities(&spec.panels, &live_px, &limits, container_size);

    let mut children = Vec::with_capacity(n.saturating_mul(2));
    let mut panels_iter = spec.panels.into_iter().peekable();
    let mut i = 0usize;

    while let Some(panel) = panels_iter.next() {
        let frac = live_fracs[i].clamp(0.0, 1.0);
        let pane_key = panel
            .key
            .unwrap_or_else(|| format!("{}/panel-{i}", spec.key));
        let inner = col()
            .w_full()
            .h_full()
            .min_w(0.0)
            .min_h(0.0)
            .clip_soft(0.0)
            .frame_motion(Anim::INSTANT)
            .child(panel.content.render_el(cx));
        let pane = if horizontal {
            col().w(0.0).min_w(0.0).h_full()
        } else {
            col().w_full().h(0.0).min_h(0.0)
        }
        .key(pane_key)
        .grow(frac)
        .shrink_by(1.0)
        .clip_soft(0.0)
        .frame_motion(Anim::INSTANT)
        .child(inner);
        children.push(pane);

        if i + 1 >= n {
            i += 1;
            continue;
        }
        let next_start_icon = panels_iter
            .peek()
            .and_then(|next_p| next_p.start_collapsible_icon.clone());
        let cap = caps[i];
        let active = dragging_bar == Some(i);

        let mut bar_slot = if horizontal {
            el().w(0.0).h_full()
        } else {
            el().w_full().h(0.0)
        }
        .key(format!("{}/bar-slot-{i}", spec.key))
        .paint_order(10)
        .hover_group()
        .child_exit(Transition::none());

        if spec.lazy
            && active
            && let Some((pv_idx, px_off)) = lazy_preview
            && pv_idx == i
            && px_off.abs() > 0.5
        {
            let pv = if horizontal {
                el().key(format!("{}/preview-{i}", spec.key))
                    .pin(Some(-RAIL_PX * 0.5), Some(0.0), None, Some(0.0))
                    .w(RAIL_PX)
                    .offset(px_off, 0.0)
            } else {
                el().key(format!("{}/preview-{i}", spec.key))
                    .pin(Some(0.0), Some(-RAIL_PX * 0.5), Some(0.0), None)
                    .h(RAIL_PX)
                    .offset(0.0, px_off)
            }
            .fill(theme.primary.light_3.alpha(0.4))
            .transition(Transition::none())
            .frame_motion(Anim::INSTANT);
            bar_slot = bar_slot.child(pv);
        }

        let mut rail = if horizontal {
            el().w(RAIL_PX).h_full()
        } else {
            el().w_full().h(RAIL_PX)
        };
        rail = if active {
            rail.fill(theme.primary.light_3)
        } else if cap.resizable {
            rail.fill(theme.border_color_light)
                .group_fill(theme.primary.light_5)
        } else {
            rail.fill(theme.border_color_light)
        };

        let mut dragger = if horizontal {
            el().pin(Some(-DRAGGER_HALF_PX), Some(0.0), None, Some(0.0))
                .w(DRAGGER_PX)
        } else {
            el().pin(Some(0.0), Some(-DRAGGER_HALF_PX), Some(0.0), None)
                .h(DRAGGER_PX)
        }
        .key(format!("{}/bar-{i}", spec.key))
        .role("separator")
        .label("Resize split panel")
        .center()
        .child(rail);

        if cap.resizable {
            dragger = dragger
                .hover_group_pointer()
                .cursor(if horizontal {
                    Cursor::ResizeColumn
                } else {
                    Cursor::ResizeRow
                });

            let store_drag = store.clone();
            let scope_drag = scope.to_owned();
            let key_drag = spec.key.clone();
            let live_for_drag = live_fracs.clone();
            let limits_d = limits.clone();
            let is_lazy = spec.lazy;
            let on_resize_d = spec.on_resize.clone();
            let on_start_d = spec.on_resize_start.clone();
            let on_end_d = spec.on_resize_end.clone();

            dragger = dragger.on_drag_handler(DragHandler::from_erased(
                move |s: StateAccess<'_>, d: &mut Drag, tx: &mut Tx| {
                    if d.phase == Phase::Down {
                        let start_fracs = live_for_drag.clone();
                        let span = store_drag
                            .get::<SplitterRect>(&scope_drag, &key_drag)
                            .map(|r| if horizontal { r.0[2] } else { r.0[3] })
                            .filter(|&v| v > 1.0)
                            .unwrap_or(container_size);
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterState::with_fracs(start_fracs.clone()),
                            |entry| {
                                entry.drag_start_fracs = Some(start_fracs.clone());
                                entry.dragging_bar = Some(i);
                                entry.lazy_preview = None;
                            },
                        );
                        d.data = start_fracs[i];
                        d.set_data_rect([start_fracs[i], span, 0.0, 0.0]);
                        if let Some(cb) = &on_start_d {
                            cb(s, i, fracs_to_px(&start_fracs, span), tx);
                        }
                        return;
                    }

                    let [_start_a, saved_span, _, _] = d.data_rect();
                    let span = if saved_span.is_finite() && saved_span > 1.0 {
                        saved_span
                    } else {
                        container_size
                    };
                    let start_fracs = store_drag
                        .get::<SplitterState>(&scope_drag, &key_drag)
                        .and_then(|st| st.drag_start_fracs)
                        .unwrap_or_else(|| live_for_drag.clone());
                    let start_px = fracs_to_px(&start_fracs, span);
                    let delta_px = if horizontal { d.dx } else { d.dy };
                    let (confirmed_idx, applied_off, next_px) =
                        clamp_resize_pair(&start_px, i, delta_px, &limits_d, span);

                    if d.phase == Phase::Move {
                        if delta_px.abs() < 0.01 {
                            return;
                        }
                        if is_lazy {
                            store_drag.update(
                                &scope_drag,
                                &key_drag,
                                || SplitterState::with_fracs(start_fracs.clone()),
                                |entry| {
                                    entry.lazy_preview = Some((i, applied_off));
                                },
                            );
                            tx.instant();
                            return;
                        }
                        let next_fracs = px_to_fracs(&next_px, span);
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterState::with_fracs(next_fracs.clone()),
                            |entry| {
                                entry.sizes_frac = next_fracs.clone();
                                entry.collapsed_saved.remove(&confirmed_idx);
                            },
                        );
                        tx.instant();
                        if let Some(cb) = &on_resize_d {
                            cb(s, confirmed_idx, next_px, tx);
                        }
                        return;
                    }

                    // Phase::Up
                    if d.cancelled() {
                        let mut restored_fracs = None;
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterState::with_fracs(start_fracs.clone()),
                            |entry| {
                                entry.dragging_bar = None;
                                entry.lazy_preview = None;
                                if let Some(orig) = entry.drag_start_fracs.take() {
                                    entry.sizes_frac = orig.clone();
                                    restored_fracs = Some(orig);
                                }
                            },
                        );
                        if let Some(orig) = restored_fracs {
                            tx.instant();
                            if let Some(cb) = &on_resize_d {
                                cb(s, i, fracs_to_px(&orig, span), tx);
                            }
                        }
                    } else if is_lazy && (d.dx.abs() > 0.5 || d.dy.abs() > 0.5) {
                        let next_fracs = px_to_fracs(&next_px, span);
                        store_drag.update(
                            &scope_drag,
                            &key_drag,
                            || SplitterState::with_fracs(next_fracs.clone()),
                            |entry| {
                                entry.dragging_bar = None;
                                entry.lazy_preview = None;
                                entry.drag_start_fracs = None;
                                entry.sizes_frac = next_fracs.clone();
                                entry.collapsed_saved.remove(&confirmed_idx);
                            },
                        );
                        tx.instant();
                        let mut s_cb = s;
                        if let Some(cb) = &on_resize_d {
                            cb(s_cb.reborrow(), confirmed_idx, next_px.clone(), tx);
                        }
                        if let Some(cb) = &on_end_d {
                            cb(s_cb, confirmed_idx, next_px, tx);
                        }
                    } else {
                        let final_fracs = store_drag
                            .update(
                                &scope_drag,
                                &key_drag,
                                || SplitterState::with_fracs(start_fracs.clone()),
                                |entry| {
                                    entry.dragging_bar = None;
                                    entry.lazy_preview = None;
                                    entry.drag_start_fracs = None;
                                },
                            )
                            .sizes_frac;
                        if let Some(cb) = &on_end_d {
                            cb(s, i, fracs_to_px(&final_fracs, span), tx);
                        }
                    }
                },
            ));
        } else if cap.start_collapsible || cap.end_collapsible {
            // Keep bar hoverable when non-resizable (e.g. collapsed pane with min > 0)
            // so flanking collapse/expand buttons can reveal on hover.
            dragger = dragger.hit();
        }

        bar_slot = bar_slot.child(dragger);

        if cap.start_collapsible {
            bar_slot = bar_slot.child(build_collapse_button(
                CollapseButtonSpec {
                    root_key: spec.key.clone(),
                    bar_idx: i,
                    collapse_type: SplitterCollapseType::Start,
                    horizontal,
                    limits: limits.clone(),
                    fallback_fracs: live_fracs.clone(),
                    container_size,
                    custom_icon: panel.end_collapsible_icon,
                    on_collapse: spec.on_collapse.clone(),
                },
                cx,
            ));
        }
        if cap.end_collapsible {
            bar_slot = bar_slot.child(build_collapse_button(
                CollapseButtonSpec {
                    root_key: spec.key.clone(),
                    bar_idx: i,
                    collapse_type: SplitterCollapseType::End,
                    horizontal,
                    limits: limits.clone(),
                    fallback_fracs: live_fracs.clone(),
                    container_size,
                    custom_icon: next_start_icon,
                    on_collapse: spec.on_collapse.clone(),
                },
                cx,
            ));
        }

        children.push(bar_slot);
        i += 1;
    }

    let store_layout = store.clone();
    let scope_layout = scope.to_owned();
    let key_layout = spec.key.clone();
    let outer = if horizontal {
        row().w_full().h_full().min_w(0.0).min_h(0.0)
    } else {
        col().w_full().h_full().min_w(0.0).min_h(0.0)
    };
    outer
        .key(spec.key)
        .on_layout_any(move |rect, tx| {
            let new_span = if horizontal { rect[2] } else { rect[3] };
            let prev_span = store_layout
                .get::<SplitterRect>(&scope_layout, &key_layout)
                .map(|r| if horizontal { r.0[2] } else { r.0[3] });
            store_layout.set_silent(&scope_layout, &key_layout, SplitterRect(rect));
            let changed = prev_span.is_none_or(|p| (p - new_span).abs() > 0.5);
            if changed && new_span > 1.0 {
                tx.instant();
            } else {
                tx.live_only();
            }
        })
        .children(children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use rune::text;

    #[test]
    fn clamp_resize_pair_respects_min_max_and_conserves_total() {
        let limits = vec![
            PanelLimits {
                min: SplitterSize::Px(80.0),
                max: Some(SplitterSize::Px(260.0)),
            },
            PanelLimits {
                min: SplitterSize::Px(100.0),
                max: Some(SplitterSize::Px(300.0)),
            },
        ];
        let start = vec![200.0, 200.0];

        // Exceeds panel 0 max (260) -> clamped to +60
        let (_, off, next) = clamp_resize_pair(&start, 0, 150.0, &limits, 400.0);
        assert!((off - 60.0).abs() < 1e-3);
        assert!((next[0] - 260.0).abs() < 1e-3);
        assert!((next[1] - 140.0).abs() < 1e-3);

        // Violates panel 0 min (80) -> clamped to -100 (panel 1 also hits max 300)
        let (_, off_min, next_min) = clamp_resize_pair(&start, 0, -200.0, &limits, 400.0);
        assert!((off_min - (-100.0)).abs() < 1e-3);
        assert!((next_min[0] - 100.0).abs() < 1e-3);
        assert!((next_min[1] - 300.0).abs() < 1e-3);
    }

    #[test]
    fn normalize_ratios_fills_auto_and_scales_overflow() {
        let filled = normalize_ratios(vec![Some(0.25), None, None]);
        assert!((filled[0] - 0.25).abs() < 1e-4);
        assert!((filled[1] - 0.375).abs() < 1e-4);
        assert!((filled[2] - 0.375).abs() < 1e-4);

        let scaled = normalize_ratios(vec![Some(0.6), Some(0.6)]);
        assert!((scaled[0] - 0.5).abs() < 1e-4);
        assert!((scaled[1] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn drag_clamps_and_escape_restores_exact_start_sizes() {
        #[derive(Clone, Default)]
        struct St {
            events: Vec<(usize, Vec<f32>)>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, ui| {
                Splitter::new("split-main")
                    .panel(
                        SplitterPanel::new()
                            .default_size_pct(50.0)
                            .min(100.0)
                            .max(Some(320.0))
                            .child(text("Left").key("lbl-left")),
                    )
                    .panel(
                        SplitterPanel::new()
                            .min(100.0)
                            .child(text("Right").key("lbl-right")),
                    )
                    .on_resize::<St>(|s, idx, sizes, _| {
                        s.events.push((idx, sizes));
                    })
                    .build(ui)
            },
            (400.0, 200.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!(h.next_wake().is_none(), "expected 0-FPS idle at rest");

        let p0_init = h.presented("split-main/panel-0").unwrap().0[2];
        assert!((p0_init - 200.0).abs() < 1.0, "got {p0_init}");

        // Drag +200px (clamped to max=300 due to right panel min=100) then Escape -> exact 200.
        h.drag_and_cancel_with_escape("split-main/bar-0", (200.0, 0.0), 5);
        h.pump_frames(2, 1.0 / 60.0);
        let p0_after_esc = h.presented("split-main/panel-0").unwrap().0[2];
        assert!(
            (p0_after_esc - 200.0).abs() < 1.0,
            "expected rollback to ~200, got {p0_after_esc}"
        );
        let last = h.state().events.last().expect("resize rollback event");
        assert!((last.1[0] - 200.0).abs() < 1.0, "emitted {:?}", last.1);

        // Normal drag +80px -> 280px exact (zero drift).
        h.drag_key("split-main/bar-0", (80.0, 0.0), 4);
        h.pump_frames(2, 1.0 / 60.0);
        let p0_dragged = h.presented("split-main/panel-0").unwrap().0[2];
        assert!((p0_dragged - 280.0).abs() < 1.5, "got {p0_dragged}");
    }

    #[test]
    fn collapse_and_expand_restore_previous_size_without_sticky_focus() {
        #[derive(Clone, Default)]
        struct St {
            collapses: Vec<(usize, SplitterCollapseType, Vec<f32>)>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, ui| {
                Splitter::new("split-col")
                    .panel(
                        SplitterPanel::new()
                            .default_size_pct(40.0)
                            .collapsible(true)
                            .child(text("A")),
                    )
                    .panel(
                        SplitterPanel::new()
                            .collapsible(true)
                            .child(text("B")),
                    )
                    .on_collapse::<St>(|s, idx, kind, sizes, _| {
                        s.collapses.push((idx, kind, sizes));
                    })
                    .build(ui)
            },
            (500.0, 200.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        assert!((h.presented("split-col/panel-0").unwrap().0[2] - 200.0).abs() < 1.0);

        // Hover bar first to reveal the collapse button (opacity 0 at rest per splitter.scss).
        let (bx, by) = ep_primitives::testing::drivers::key_center(h.runtime(), "split-col/bar-0");
        h.runtime_mut().pointer_move(bx, by);
        h.pump_secs(0.25, 1.0 / 60.0);
        // Collapse start panel (A -> 0, B -> 500).
        h.click_key("split-col/collapse-start-0");
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_sticky_mouse_focus();
        assert!(h.presented("split-col/panel-0").unwrap().0[2] < 1.0);
        assert!((h.presented("split-col/panel-1").unwrap().0[2] - 500.0).abs() < 1.0);
        assert_eq!(h.state().collapses[0].1, SplitterCollapseType::Start);

        // Hover bar again, then expand back (A -> 200, B -> 300).
        let (bx2, by2) = ep_primitives::testing::drivers::key_center(h.runtime(), "split-col/bar-0");
        h.runtime_mut().pointer_move(bx2, by2);
        h.pump_secs(0.25, 1.0 / 60.0);
        h.click_key("split-col/collapse-end-0");
        h.pump_frames(2, 1.0 / 60.0);
        assert!((h.presented("split-col/panel-0").unwrap().0[2] - 200.0).abs() < 1.5);
        assert!((h.presented("split-col/panel-1").unwrap().0[2] - 300.0).abs() < 1.5);
        assert_eq!(h.state().collapses[1].1, SplitterCollapseType::End);
    }

    #[test]
    fn lazy_mode_defers_commit_until_release_and_cancels_on_escape() {
        #[derive(Clone, Default)]
        struct St {
            resize_count: usize,
            last_sizes: Vec<f32>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, ui| {
                Splitter::new("split-lazy")
                    .lazy(true)
                    .panel(SplitterPanel::new().default_size_pct(50.0).child(text("1")))
                    .panel(SplitterPanel::new().child(text("2")))
                    .on_resize::<St>(|s, _, sizes, _| {
                        s.resize_count += 1;
                        s.last_sizes = sizes;
                    })
                    .build(ui)
            },
            (400.0, 200.0),
        );
        h.pump_frames(2, 1.0 / 60.0);

        // Press & move while lazy: panel 0 must remain at 200 and emit 0 resize events.
        let (bx, by) = ep_primitives::testing::drivers::key_center(h.runtime(), "split-lazy/bar-0");
        h.runtime_mut().pointer_move(bx, by);
        h.pump_frames(1, 1.0 / 60.0);
        h.runtime_mut().pointer_down(bx, by);
        h.pump_frames(1, 1.0 / 60.0);
        h.runtime_mut().pointer_move(bx + 80.0, by);
        h.pump_frames(1, 1.0 / 60.0);
        assert_eq!(h.state().resize_count, 0);
        assert!((h.presented("split-lazy/panel-0").unwrap().0[2] - 200.0).abs() < 1.0);

        // Release commits +80px -> 280px.
        h.runtime_mut().pointer_up(bx + 80.0, by);
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(h.state().resize_count, 1);
        assert!((h.presented("split-lazy/panel-0").unwrap().0[2] - 280.0).abs() < 1.5);

        // Escape cancels a lazy drag without committing.
        h.drag_and_cancel_with_escape("split-lazy/bar-0", (-100.0, 0.0), 4);
        h.pump_frames(2, 1.0 / 60.0);
        assert!((h.presented("split-lazy/panel-0").unwrap().0[2] - 280.0).abs() < 1.5);
    }

    #[test]
    fn controlled_sizes_override_store_and_vertical_layout_works() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| {
                Splitter::new("split-vert")
                    .layout(SplitterLayout::Vertical)
                    .sizes(vec![120.0, 280.0])
                    .panel(SplitterPanel::new().child(text("Top")))
                    .panel(SplitterPanel::new().child(text("Bottom")))
                    .build(ui)
            },
            (300.0, 400.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert!((h.presented("split-vert/panel-0").unwrap().0[3] - 120.0).abs() < 1.5);
        assert!((h.presented("split-vert/panel-1").unwrap().0[3] - 280.0).abs() < 1.5);
        assert!(h.next_wake().is_none());
    }
}
