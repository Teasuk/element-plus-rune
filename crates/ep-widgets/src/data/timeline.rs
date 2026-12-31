//! Element Plus `2.14.10` `Timeline` and `TimelineItem` data display components (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/timeline/src/{timeline.ts,timeline-item.ts,timeline-item.vue}`
//! and `.ref/element-plus/packages/theme-chalk/src/{timeline.scss,timeline-item.scss}`.
//!
//! Hollow timeline nodes are rendered via [`ConcentricRing`] (even-parity borderless disks
//! matching the enclosing surface token) rather than circular `.border(...)`, avoiding thin-ring
//! SDF aliasing in both light and dark modes.

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{ConcentricRing, IconSource, Slot};
use ep_tokens::theme::ElTheme;
use rune::{Align, Color, El, TextStyle, col, el, row, text};

/// Normal node diameter matching `$timeline['node-size-normal']` (`12px`).
const NODE_SIZE_NORMAL: f32 = 12.0;
/// Large node diameter matching `$timeline['node-size-large']` (`14px`).
const NODE_SIZE_LARGE: f32 = 14.0;
/// Hollow node stroke width matching `.el-timeline-item__node.is-hollow` (`2px`).
const NODE_HOLLOW_STROKE: f32 = 2.0;
/// Vertical tail line thickness matching `border-left: 2px solid` (`2px`).
const TAIL_WIDTH: f32 = 2.0;
/// Vertical spacing between consecutive items matching `padding-bottom: 20px`.
const ITEM_GAP_BOTTOM: f32 = 20.0;
/// Axis column width matching the largest standard node (`14px`).
const AXIS_WIDTH: f32 = NODE_SIZE_LARGE;
/// Horizontal distance from axis column edge to content wrapper (`28 - 5 - 7 = 16px` matches
/// `timeline-item.scss` axis-center `5px` + wrapper `padding-left: 28px`).
const WRAPPER_GAP: f32 = 16.0;
/// Outer side padding for `Start`/`End` modes (`38 + 7 = 45px`, matching CSS `40 + 5 = 45px`).
const TIMELINE_SIDE_PADDING: f32 = 38.0;
/// Outer horizontal padding for `Alternate`/`AlternateReverse` modes (`timeline.scss`: `20px`).
const TIMELINE_ALTERNATE_PADDING: f32 = 20.0;
/// Shared vertical center of non-centered normal/large nodes relative to the item top edge.
const NODE_AXIS_CENTER_Y: f32 = 8.0;
/// Gap between timestamp and item content (`timeline-item.scss`: `8px`).
const TIMESTAMP_GAP: f32 = 8.0;
/// Top padding for `placement: Top` timestamps (`timeline-item.scss`: `4px`).
const TIMESTAMP_TOP_PT: f32 = 4.0;
/// Icon glyph size inside a normal (`12px`) solid/hollow node.
const ICON_SIZE_NORMAL: f32 = 9.0;
/// Icon glyph size inside a large (`14px`) solid/hollow node.
const ICON_SIZE_LARGE: f32 = 11.0;

/// Relative position of timeline axis and item content, matching Element Plus
/// `TimelineProps['mode']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineMode {
    /// Axis on the left, content on the right (default).
    #[default]
    Start,
    /// Items alternate starting on the right (odd) and left (even).
    Alternate,
    /// Items alternate starting on the left (odd) and right (even).
    AlternateReverse,
    /// Axis on the right, content right-aligned on the left.
    End,
}

impl TimelineMode {
    /// Returns the official Element Plus mode string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Alternate => "alternate",
            Self::AlternateReverse => "alternate-reverse",
            Self::End => "end",
        }
    }
}

/// Position of the timestamp relative to item content, matching `TimelineItemProps['placement']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelinePlacement {
    /// Timestamp appears above item content.
    Top,
    /// Timestamp appears below item content (default).
    #[default]
    Bottom,
}

impl TimelinePlacement {
    /// Returns the official Element Plus placement string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Semantic color type of a timeline node, matching `TimelineItemProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineNodeType {
    /// Neutral node using `theme.border_color_light` (`--el-timeline-node-color`).
    #[default]
    Default,
    /// Primary accent node (`theme.primary.base`).
    Primary,
    /// Success accent node (`theme.success.base`).
    Success,
    /// Warning accent node (`theme.warning.base`).
    Warning,
    /// Danger accent node (`theme.danger.base`).
    Danger,
    /// Info accent node (`theme.info.base`).
    Info,
}

impl TimelineNodeType {
    /// Resolves this semantic node type to its Element Plus theme color.
    pub fn color(self, theme: &ElTheme) -> Color {
        match self {
            Self::Default => theme.border_color_light,
            Self::Primary => theme.primary.base,
            Self::Success => theme.success.base,
            Self::Warning => theme.warning.base,
            Self::Danger => theme.danger.base,
            Self::Info => theme.info.base,
        }
    }

    /// Returns the official Element Plus type string (`""` for default).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Size preset for a timeline node, matching `TimelineItemProps['size']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimelineNodeSize {
    /// Normal `12px` circular node (default).
    #[default]
    Normal,
    /// Large `14px` circular node.
    Large,
}

impl TimelineNodeSize {
    /// Outer diameter in logical points.
    pub const fn px(self) -> f32 {
        match self {
            Self::Normal => NODE_SIZE_NORMAL,
            Self::Large => NODE_SIZE_LARGE,
        }
    }

    /// Inner icon size fitted inside this node diameter.
    pub const fn icon_px(self) -> f32 {
        match self {
            Self::Normal => ICON_SIZE_NORMAL,
            Self::Large => ICON_SIZE_LARGE,
        }
    }

    /// Returns the official Element Plus size string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Large => "large",
        }
    }
}

/// Single entry inside a [`Timeline`], matching Element Plus `<el-timeline-item>`.
#[derive(Clone, Debug)]
pub struct TimelineItem {
    key: Option<String>,
    content: Slot,
    timestamp: String,
    hide_timestamp: bool,
    center: bool,
    placement: TimelinePlacement,
    node_type: TimelineNodeType,
    color: Option<Color>,
    size: TimelineNodeSize,
    icon: Option<IconSource>,
    hollow: bool,
    dot: Option<Slot>,
    surface: Option<Color>,
}

impl TimelineItem {
    /// Creates a new [`TimelineItem`] with the given body content slot.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            key: None,
            content: content.into(),
            timestamp: String::new(),
            hide_timestamp: false,
            center: false,
            placement: TimelinePlacement::Bottom,
            node_type: TimelineNodeType::Default,
            color: None,
            size: TimelineNodeSize::Normal,
            icon: None,
            hollow: false,
            dot: None,
            surface: None,
        }
    }

    /// Creates a [`TimelineItem`] with empty body content (useful when only timestamp/dot is shown).
    pub fn empty() -> Self {
        Self::new(Slot::Text(String::new()))
    }

    /// Sets an explicit stable element key for this item.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Replaces the body content slot.
    pub fn content(mut self, content: impl Into<Slot>) -> Self {
        self.content = content.into();
        self
    }

    /// Sets the timestamp label displayed above or below content.
    pub fn timestamp(mut self, timestamp: impl Into<String>) -> Self {
        self.timestamp = timestamp.into();
        self
    }

    /// Controls whether the timestamp label is hidden (`hide-timestamp`).
    pub fn hide_timestamp(mut self, hide: bool) -> Self {
        self.hide_timestamp = hide;
        self
    }

    /// Vertically centers the node and axis alignment against the item content (`center`).
    pub fn center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }

    /// Places the timestamp above (`Top`) or below (`Bottom`) item content.
    pub fn placement(mut self, placement: TimelinePlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Sets the semantic node color type (`Primary`, `Success`, `Warning`, `Danger`, `Info`).
    pub fn node_type(mut self, node_type: TimelineNodeType) -> Self {
        self.node_type = node_type;
        self
    }

    /// Overrides the node color directly (`color` prop takes precedence over `node_type`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Optional variant of [`Self::color`].
    pub fn color_opt(mut self, color: Option<Color>) -> Self {
        self.color = color;
        self
    }

    /// Sets the node diameter preset (`Normal` `12px` or `Large` `14px`).
    pub fn size(mut self, size: TimelineNodeSize) -> Self {
        self.size = size;
        self
    }

    /// Renders an icon inside the node (white on solid nodes, `node_color` on hollow nodes).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Renders the node as an anti-aliased hollow ring via [`ConcentricRing`].
    pub fn hollow(mut self, hollow: bool) -> Self {
        self.hollow = hollow;
        self
    }

    /// Replaces the default circular node with a custom dot slot (`#dot`).
    pub fn dot(mut self, dot: impl Into<Slot>) -> Self {
        self.dot = Some(dot.into());
        self
    }

    /// Overrides the enclosing surface color used by hollow [`ConcentricRing`] inner disks.
    pub fn surface(mut self, surface: Color) -> Self {
        self.surface = Some(surface);
        self
    }
}

/// Element Plus `2.14.10` `Timeline` container (`<el-timeline>`).
#[derive(Clone, Debug, Default)]
pub struct Timeline {
    key: Option<String>,
    mode: TimelineMode,
    reverse: bool,
    surface: Option<Color>,
    items: Vec<TimelineItem>,
}

impl Timeline {
    /// Creates an empty [`Timeline`] with `Start` mode and ascending order.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets an explicit stable element key on the timeline root.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the axis/content layout mode (`Start`, `Alternate`, `AlternateReverse`, `End`).
    pub fn mode(mut self, mode: TimelineMode) -> Self {
        self.mode = mode;
        self
    }

    /// Reverses the displayed order of items (`reverse` prop).
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Sets the enclosing surface color used for hollow [`ConcentricRing`] inner disks
    /// (defaults to `cx.theme().bg_color`).
    pub fn surface(mut self, surface: Color) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Appends a single [`TimelineItem`].
    pub fn item(mut self, item: TimelineItem) -> Self {
        self.items.push(item);
        self
    }

    /// Appends multiple [`TimelineItem`] entries.
    pub fn items(mut self, items: impl IntoIterator<Item = TimelineItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Builds the timeline element tree (`0 FPS` static idle).
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let default_surface = self.surface.unwrap_or(theme.bg_color);
        let tail_color = theme.border_color_light;
        let root_key = self.key;

        let mut indexed: Vec<(usize, TimelineItem)> = self.items.into_iter().enumerate().collect();
        if self.reverse {
            indexed.reverse();
        }
        let count = indexed.len();

        let mut root = col().w_full().min_w(0.0).role("list");
        root = match self.mode {
            TimelineMode::Start => root.pl(TIMELINE_SIDE_PADDING),
            TimelineMode::End => root.pr(TIMELINE_SIDE_PADDING),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => {
                root.px(TIMELINE_ALTERNATE_PADDING)
            }
        };
        if let Some(ref k) = root_key {
            root = root.key(k.clone());
        }

        for (display_idx, (orig_idx, item)) in indexed.into_iter().enumerate() {
            let item_key = item
                .key
                .clone()
                .or_else(|| root_key.as_deref().map(|rk| format!("{rk}/item-{orig_idx}")));
            let is_first = display_idx == 0;
            let is_last = display_idx + 1 == count;
            let surface = item.surface.unwrap_or(default_surface);
            let el_item = build_timeline_item(
                item,
                display_idx,
                count,
                is_first,
                is_last,
                self.mode,
                tail_color,
                surface,
                item_key,
                cx,
            );
            root = root.child(el_item);
        }

        root
    }
}

fn build_node(item: &TimelineItem, surface: Color, item_key: Option<&str>, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let node_key = item_key.map(|k| format!("{k}/node"));

    if let Some(ref dot_slot) = item.dot {
        let mut dot = row().center().shrink_by(0.0).child(dot_slot.render_el(cx));
        if let Some(k) = item_key {
            dot = dot.key(format!("{k}/dot"));
        }
        return dot;
    }

    let diameter = item.size.px();
    let node_color = item
        .color
        .unwrap_or_else(|| item.node_type.color(theme));
    let icon_size = item.size.icon_px();

    if item.hollow {
        let mut ring = ConcentricRing::new(diameter, NODE_HOLLOW_STROKE, node_color, surface);
        if let Some(k) = node_key {
            ring = ring.key(k);
        }
        if let Some(ref ic) = item.icon {
            ring = ring.child(ElIcon::new(ic.clone()).size(icon_size).color(node_color).build(cx));
        }
        return ring.build().shrink_by(0.0);
    }

    let mut disk = el()
        .w(diameter)
        .h(diameter)
        .radius(diameter * 0.5)
        .fill(node_color)
        .center()
        .shrink_by(0.0);
    if let Some(k) = node_key {
        disk = disk.key(k);
    }
    if let Some(ref ic) = item.icon {
        disk = disk.child(
            ElIcon::new(ic.clone())
                .size(icon_size)
                .color(theme.color_white)
                .build(cx),
        );
    }
    disk
}

fn build_wrapper(
    item: &TimelineItem,
    text_align: Align,
    item_key: Option<&str>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let content_font = theme.font_base();
    let ts_font = TextStyle::new(theme.font_size_extra_small, 400.0).lh(theme.font_size_extra_small);
    let show_timestamp = !item.hide_timestamp && !item.timestamp.is_empty();

    let mut wrapper = col().w_full().min_w(0.0).gap(TIMESTAMP_GAP);
    wrapper = match text_align {
        Align::End => wrapper.items_end(),
        Align::Center => wrapper.items_center(),
        _ => wrapper.items_start(),
    };

    let build_ts = |is_top: bool| {
        let mut ts = text(item.timestamp.clone())
            .w_full()
            .min_w(0.0)
            .font(ts_font)
            .color(theme.text_color_secondary)
            .align(text_align)
            .wrap();
        if is_top {
            ts = ts.pt(TIMESTAMP_TOP_PT);
        }
        if let Some(k) = item_key {
            ts = ts.key(format!("{k}/timestamp"));
        }
        ts
    };

    if show_timestamp && item.placement == TimelinePlacement::Top {
        wrapper = wrapper.child(build_ts(true));
    }

    let mut content_el = item.content.render_text_with(cx, |s, _| {
        text(s.to_owned())
            .w_full()
            .min_w(0.0)
            .font(content_font)
            .color(theme.text_color_primary)
            .align(text_align)
            .wrap()
    });
    if item.content.is_custom() {
        let mut holder = col().w_full().min_w(0.0);
        if text_align == Align::End {
            holder = holder.items_end();
        }
        content_el = holder.child(content_el);
    }
    if let Some(k) = item_key {
        content_el = content_el.key(format!("{k}/content"));
    }
    wrapper = wrapper.child(content_el);

    if show_timestamp && item.placement == TimelinePlacement::Bottom {
        wrapper = wrapper.child(build_ts(false));
    }

    wrapper
}

fn build_content_tail(
    count: usize,
    is_first: bool,
    is_last: bool,
    center: bool,
    tail_color: Color,
    item_key: Option<&str>,
) -> Option<El> {
    if count <= 1 {
        return None;
    }

    let mut tail_col = if center {
        if is_first {
            col()
                .w(TAIL_WIDTH)
                .h_full()
                .child(el().grow(1.0).w_full())
                .child(el().grow(1.0).w_full().fill(tail_color))
        } else if is_last {
            col()
                .w(TAIL_WIDTH)
                .h_full()
                .child(el().grow(1.0).w_full().fill(tail_color))
                .child(el().grow(1.0).w_full())
        } else {
            el().w(TAIL_WIDTH).h_full().fill(tail_color)
        }
    } else if is_first {
        col()
            .w(TAIL_WIDTH)
            .h_full()
            .pt(NODE_AXIS_CENTER_Y)
            .child(el().grow(1.0).w_full().fill(tail_color))
    } else if is_last {
        col()
            .w(TAIL_WIDTH)
            .h_full()
            .child(el().w_full().h(NODE_AXIS_CENTER_Y).fill(tail_color))
    } else {
        el().w(TAIL_WIDTH).h_full().fill(tail_color)
    };

    if let Some(k) = item_key {
        tail_col = tail_col.key(format!("{k}/tail"));
    }
    Some(tail_col)
}

#[allow(clippy::too_many_arguments)]
fn build_timeline_item(
    item: TimelineItem,
    display_idx: usize,
    count: usize,
    is_first: bool,
    is_last: bool,
    mode: TimelineMode,
    tail_color: Color,
    surface: Color,
    item_key: Option<String>,
    cx: &UiCtx,
) -> El {
    let key_ref = item_key.as_deref();
    let center = item.center;
    let node_el = build_node(&item, surface, key_ref, cx);
    let node_top = if center || item.dot.is_some() {
        0.0
    } else {
        (NODE_AXIS_CENTER_Y - item.size.px() * 0.5).max(0.0)
    };

    let mut axis_slot = row()
        .w(AXIS_WIDTH)
        .shrink_by(0.0)
        .justify_center()
        .child(node_el);
    if node_top > 0.0 {
        axis_slot = axis_slot.pt(node_top);
    }

    let tail_col = build_content_tail(count, is_first, is_last, center, tail_color, key_ref);

    let mut content_row = row().w_full().min_w(0.0);
    content_row = if center {
        content_row.items_center()
    } else {
        content_row.items_start()
    };

    // Place the tail overlay FIRST so solid and hollow nodes always paint above the connector line.
    if let Some(tail) = tail_col {
        let tail_overlay = match mode {
            TimelineMode::Start => row()
                .pin(Some(0.0), Some(0.0), None, Some(0.0))
                .w(AXIS_WIDTH)
                .justify_center()
                .child(tail),
            TimelineMode::End => row()
                .pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(AXIS_WIDTH)
                .justify_center()
                .child(tail),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => row()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .justify_center()
                .child(tail),
        };
        content_row = content_row.child(tail_overlay);
    }

    match mode {
        TimelineMode::Start => {
            let wrapper = build_wrapper(&item, Align::Start, key_ref, cx);
            content_row = content_row
                .child(axis_slot)
                .child(el().grow(1.0).min_w(0.0).pl(WRAPPER_GAP).child(wrapper));
        }
        TimelineMode::End => {
            let wrapper = build_wrapper(&item, Align::End, key_ref, cx);
            content_row = content_row
                .child(el().grow(1.0).min_w(0.0).pr(WRAPPER_GAP).child(wrapper))
                .child(axis_slot);
        }
        TimelineMode::Alternate | TimelineMode::AlternateReverse => {
            let place_right = match mode {
                TimelineMode::Alternate => display_idx % 2 == 0,
                TimelineMode::AlternateReverse => display_idx % 2 == 1,
                _ => unreachable!(),
            };
            let (left_child, right_child) = if place_right {
                (
                    el().grow(1.0).min_w(0.0),
                    el().grow(1.0)
                        .min_w(0.0)
                        .pl(WRAPPER_GAP)
                        .child(build_wrapper(&item, Align::Start, key_ref, cx)),
                )
            } else {
                (
                    el().grow(1.0)
                        .min_w(0.0)
                        .pr(WRAPPER_GAP)
                        .child(build_wrapper(&item, Align::End, key_ref, cx)),
                    el().grow(1.0).min_w(0.0),
                )
            };
            content_row = content_row
                .child(left_child)
                .child(axis_slot)
                .child(right_child);
        }
    }

    let mut item_root = col()
        .w_full()
        .min_w(0.0)
        .role("listitem")
        .child(content_row);

    if !is_last {
        let mut spacer_bar = el().w(TAIL_WIDTH).h_full().fill(tail_color);
        if let Some(k) = key_ref {
            spacer_bar = spacer_bar.key(format!("{k}/spacer-tail"));
        }
        let spacer = match mode {
            TimelineMode::Start => row().w_full().h(ITEM_GAP_BOTTOM).child(
                row()
                    .w(AXIS_WIDTH)
                    .h_full()
                    .justify_center()
                    .child(spacer_bar),
            ),
            TimelineMode::End => row().w_full().h(ITEM_GAP_BOTTOM).justify_end().child(
                row()
                    .w(AXIS_WIDTH)
                    .h_full()
                    .justify_center()
                    .child(spacer_bar),
            ),
            TimelineMode::Alternate | TimelineMode::AlternateReverse => row()
                .w_full()
                .h(ITEM_GAP_BOTTOM)
                .justify_center()
                .child(spacer_bar),
        };
        item_root = item_root.child(spacer);
    }

    if let Some(k) = item_key {
        item_root = item_root.key(k);
    }

    item_root
}

#[cfg(test)]
mod tests {
    use ep_primitives::core_icons;
    use ep_tokens::types::hex;
    use rune::{Cx, Env, Runtime};

    use super::*;

    #[test]
    fn hollow_node_uses_concentric_ring_without_circular_border() {
        fn view(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let cx = UiCtx::standalone(&theme);
            Timeline::new()
                .key("tl-hollow")
                .item(
                    TimelineItem::new("Hollow primary")
                        .timestamp("2018-04-03")
                        .node_type(TimelineNodeType::Primary)
                        .hollow(true),
                )
                .item(
                    TimelineItem::new("Hollow large icon")
                        .timestamp("2018-04-04")
                        .size(TimelineNodeSize::Large)
                        .color(hex(0x0BBD87))
                        .icon(&core_icons::CHECK)
                        .hollow(true),
                )
                .item(TimelineItem::new("Default solid").timestamp("2018-04-05"))
                .build(&cx)
        }

        let mut rt = Runtime::new((), view, (420.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let outer0 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-hollow/item-0/node"))
            .expect("hollow normal outer ring");
        let inner0 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-hollow/item-0/node/inner"))
            .expect("hollow normal inner disk");
        assert_eq!(outer0.rect[2], NODE_SIZE_NORMAL);
        assert_eq!(inner0.rect[2], NODE_SIZE_NORMAL - 2.0 * NODE_HOLLOW_STROKE);
        assert_eq!((outer0.rect[2] - inner0.rect[2]).round() as i32 % 2, 0);
        assert!(outer0.border_color.is_none(), "never use circular .border()");
        assert!(inner0.border_color.is_none(), "never use circular .border()");

        let outer1 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-hollow/item-1/node"))
            .expect("hollow large outer ring");
        let inner1 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-hollow/item-1/node/inner"))
            .expect("hollow large inner disk");
        assert_eq!(outer1.rect[2], NODE_SIZE_LARGE);
        assert_eq!(inner1.rect[2], NODE_SIZE_LARGE - 2.0 * NODE_HOLLOW_STROKE);
        assert!(outer1.border_color.is_none());
        assert!(inner1.border_color.is_none());

        let solid2 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-hollow/item-2/node"))
            .expect("default solid node");
        assert_eq!(solid2.rect[2], NODE_SIZE_NORMAL);
        assert!(solid2.border_color.is_none());
        assert!(!rt.animating());
        assert!(rt.next_wake().is_none());
    }

    #[test]
    fn reverse_and_hide_timestamp_and_placement_work() {
        fn view(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let cx = UiCtx::standalone(&theme);
            Timeline::new()
                .key("tl-rev")
                .reverse(true)
                .item(
                    TimelineItem::new("First")
                        .timestamp("2018-04-11")
                        .placement(TimelinePlacement::Top),
                )
                .item(
                    TimelineItem::new("HiddenTS")
                        .timestamp("2018-04-13")
                        .hide_timestamp(true),
                )
                .item(TimelineItem::new("Third").timestamp("2018-04-15"))
                .build(&cx)
        }

        let mut rt = Runtime::new((), view, (420.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());

        let els = rt.elements();
        let c0 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-rev/item-0/content"))
            .expect("item-0 content");
        let c2 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-rev/item-2/content"))
            .expect("item-2 content");
        assert!(
            c2.rect[1] < c0.rect[1],
            "reverse(true) must display item-2 above item-0"
        );

        let ts0 = els
            .iter()
            .find(|e| e.key.as_deref() == Some("tl-rev/item-0/timestamp"))
            .expect("item-0 top timestamp");
        assert!(
            ts0.rect[1] < c0.rect[1],
            "placement Top must render timestamp above content"
        );

        assert!(
            els.iter()
                .all(|e| e.key.as_deref() != Some("tl-rev/item-1/timestamp")),
            "hide_timestamp(true) must suppress timestamp element"
        );
    }

    #[test]
    fn all_four_modes_center_and_custom_dot_stay_zero_fps_idle() {
        for dark in [false, true] {
            let mut rt = Runtime::new(
                dark,
                |is_dark: &bool, _: &mut Cx<bool>| {
                    let theme = if *is_dark {
                        ElTheme::dark()
                    } else {
                        ElTheme::light()
                    };
                    let cx = UiCtx::standalone(&theme);
                    let mut root = col().w_full().gap(16.0);
                    for mode in [
                        TimelineMode::Start,
                        TimelineMode::Alternate,
                        TimelineMode::AlternateReverse,
                        TimelineMode::End,
                    ] {
                        root = root.child(
                            Timeline::new()
                                .key(format!("tl-{}", mode.as_str()))
                                .mode(mode)
                                .item(
                                    TimelineItem::new("Start event")
                                        .timestamp("2018/4/12")
                                        .center(true)
                                        .placement(TimelinePlacement::Top)
                                        .icon(&core_icons::MORE_FILLED)
                                        .size(TimelineNodeSize::Large)
                                        .node_type(TimelineNodeType::Primary),
                                )
                                .item(
                                    TimelineItem::new("Custom dot")
                                        .timestamp("2018/4/13")
                                        .dot(
                                            el().w(12.0)
                                                .h(12.0)
                                                .radius(3.0)
                                                .fill(theme.success.base),
                                        ),
                                )
                                .item(
                                    TimelineItem::new("End event")
                                        .timestamp("2018/4/14")
                                        .center(true)
                                        .hollow(true)
                                        .node_type(TimelineNodeType::Warning),
                                )
                                .build(&cx),
                        );
                    }
                    root
                },
                (640.0, 900.0),
                Env::new(true, 1.0),
            );
            rt.frame(0.0);
            assert!(rt.duplicate_keys().is_empty());
            assert!(rt.elements().iter().any(|e| {
                e.key
                    .as_deref()
                    .is_some_and(|k| k.ends_with("/item-1/dot"))
            }));
            assert!(!rt.animating(), "Timeline must stay 0 FPS idle (dark={dark})");
            assert!(rt.next_wake().is_none());
        }
    }
}
