//! Element Plus `2.14.10` `Anchor` and `AnchorLink` (`Navigation`).
//!
//! Mirrors `.ref/element-plus/packages/components/anchor/`,
//! `.ref/element-plus/packages/theme-chalk/src/anchor.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/anchor-link.scss`.

use std::collections::HashMap;
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, Easing, El, ScrollGlide, ScrollPos, ScrollSource, Spring,
    StateAccess, TextStyle, Tx, TxHandler, col, el, row, text,
};

use ep_primitives::context::UiCtx;
use ep_primitives::motion::slide_anim;
use ep_primitives::primitives::Slot;
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::rgba;

/// Horizontal indent applied to vertical anchor lists (`$anchor-padding-indent`).
pub const ANCHOR_PADDING_INDENT: f32 = 14.0;
/// Link font size (`$anchor-font-size`).
pub const ANCHOR_FONT_SIZE: f32 = 12.0;
/// Link line height (`$anchor-line-height`).
pub const ANCHOR_LINE_HEIGHT: f32 = 22.0;
/// Vertical padding above and below each link (`anchor-link.scss`).
pub const ANCHOR_LINK_PADDING_Y: f32 = 4.0;
/// Deterministic single-row height for frame-0 vertical marker placement (`22 + 4 + 4`).
pub const ANCHOR_LINK_ROW_HEIGHT: f32 = ANCHOR_LINE_HEIGHT + ANCHOR_LINK_PADDING_Y * 2.0;
/// Spacing between items in horizontal mode (`anchor.scss`).
pub const ANCHOR_HORIZONTAL_GAP: f32 = 16.0;
/// Bottom padding under horizontal anchor lists (`anchor.scss`).
pub const ANCHOR_HORIZONTAL_PADDING_BOTTOM: f32 = 4.0;
/// Vertical marker width for `AnchorType::Default`.
pub const ANCHOR_MARKER_WIDTH: f32 = 4.0;
/// Vertical marker height (`anchor.scss`).
pub const ANCHOR_MARKER_HEIGHT: f32 = 14.0;
/// Underline track and marker thickness (`anchor.scss`).
pub const ANCHOR_UNDERLINE_THICKNESS: f32 = 2.0;
/// Default marker corner radius (`anchor.scss`).
pub const ANCHOR_MARKER_RADIUS: f32 = 4.0;
/// Default scroll-spy trigger bound (`AnchorProps['bound']`).
pub const DEFAULT_ANCHOR_BOUND: f32 = 15.0;
/// Default scroll glide duration in milliseconds (`AnchorProps['duration']`).
pub const DEFAULT_ANCHOR_DURATION_MS: u64 = 300;
/// Fallback horizontal marker width when no link measurement exists yet (`anchor.scss`).
const DEFAULT_HORIZONTAL_MARKER_WIDTH: f32 = 20.0;
/// Vertical marker fade duration (`anchor.scss`: `opacity 0.25s`).
const MARKER_FADE_DURATION: f32 = 0.25;
/// Deadband for layout measurement updates to keep idle pages at 0 FPS.
const GEOM_EPS: f32 = 0.5;
/// Arrival threshold for clearing programmatic glide suppression during scroll-spy.
const GLIDE_ARRIVAL_EPS: f32 = 2.0;

/// Layout orientation matching Element Plus `AnchorProps['direction']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnchorDirection {
    /// Stacked vertical anchor links with nested `sub-link` support (default).
    #[default]
    Vertical,
    /// Inline horizontal anchor links (nested `sub-link` slots are omitted).
    Horizontal,
}

/// Visual indicator style matching Element Plus `AnchorProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnchorType {
    /// Rounded pill marker beside/below active link (default).
    #[default]
    Default,
    /// Continuous `2px` neutral track with sharp `2px` active indicator bar.
    Underline,
}

/// Type-erased change callback fired when the active anchor `href` changes.
pub type AnchorChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

/// Type-erased click callback fired when an anchor link is activated.
pub type AnchorClickFn = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct AnchorActiveState {
    href: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct AnchorScrollState {
    scroll_top: f32,
    content_origin_y: Option<f32>,
    targets: HashMap<String, f32>,
    glide_target_y: Option<f32>,
    last_notified_href: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct AnchorLayoutState {
    root_origin: Option<[f32; 2]>,
    link_window_rects: HashMap<String, [f32; 4]>,
    link_rel_rects: HashMap<String, [f32; 4]>,
    active_marker_measured: bool,
}

fn scroll_store_key(anchor_key: &str) -> String {
    format!("{anchor_key}/__scroll")
}

fn layout_store_key(anchor_key: &str) -> String {
    format!("{anchor_key}/__layout")
}

/// Single anchor link descriptor matching Element Plus `<el-anchor-link>`.
#[derive(Clone)]
pub struct AnchorLink {
    href: String,
    title: Option<Slot>,
    key: Option<String>,
    target_offset: Option<f32>,
    sub_links: Vec<AnchorLink>,
}

impl AnchorLink {
    /// Creates an anchor link targeting `href` with visible `title` content.
    pub fn new(href: impl Into<String>, title: impl Into<Slot>) -> Self {
        Self {
            href: href.into(),
            title: Some(title.into()),
            key: None,
            target_offset: None,
            sub_links: Vec::new(),
        }
    }

    /// Creates an anchor link with only an `href` (call [`Self::title`] to set label content).
    pub fn from_href(href: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            title: None,
            key: None,
            target_offset: None,
            sub_links: Vec::new(),
        }
    }

    /// Sets the link content slot (text or custom element renderer).
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets an explicit Rune element key for this link item.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the target element's content-space vertical offset (logical points) for smooth
    /// scrolling and bidirectional scroll-spy.
    pub fn target_offset(mut self, y: f32) -> Self {
        self.target_offset = Some(if y.is_finite() { y.max(0.0) } else { 0.0 });
        self
    }

    /// Appends a nested child link (`#sub-link`, rendered only in [`AnchorDirection::Vertical`]).
    pub fn sub_link(mut self, link: AnchorLink) -> Self {
        self.sub_links.push(link);
        self
    }

    /// Appends multiple nested child links (`#sub-link`).
    pub fn sub_links(mut self, links: impl IntoIterator<Item = AnchorLink>) -> Self {
        self.sub_links.extend(links);
        self
    }

    /// Returns this link's `href`.
    pub fn href(&self) -> &str {
        &self.href
    }

    /// Returns the explicit content-space target offset if configured.
    pub fn resolved_target_offset(&self) -> Option<f32> {
        self.target_offset
    }

    /// Returns the nested child links.
    pub fn children(&self) -> &[AnchorLink] {
        &self.sub_links
    }
}

/// Element Plus `2.14.10` `Anchor` navigation builder (`<el-anchor>`).
pub struct Anchor {
    key: String,
    direction: AnchorDirection,
    anchor_type: AnchorType,
    offset: f32,
    bound: f32,
    duration_ms: u64,
    marker: bool,
    select_scroll_top: bool,
    scroll_key: Option<String>,
    active_href: Option<String>,
    default_href: Option<String>,
    links: Vec<AnchorLink>,
    on_change: Option<AnchorChangeFn>,
    on_click: Option<AnchorClickFn>,
}

impl Default for Anchor {
    fn default() -> Self {
        Self::new()
    }
}

impl Anchor {
    /// Creates a vertical default [`Anchor`] with `marker = true`, `offset = 0`, `bound = 15`,
    /// and `duration_ms = 300`.
    pub fn new() -> Self {
        Self {
            key: String::from("el-anchor"),
            direction: AnchorDirection::Vertical,
            anchor_type: AnchorType::Default,
            offset: 0.0,
            bound: DEFAULT_ANCHOR_BOUND,
            duration_ms: DEFAULT_ANCHOR_DURATION_MS,
            marker: true,
            select_scroll_top: false,
            scroll_key: None,
            active_href: None,
            default_href: None,
            links: Vec::new(),
            on_change: None,
            on_click: None,
        }
    }

    /// Sets the stable element key and `WidgetStore` identity for this anchor.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets the layout direction (`Vertical` or `Horizontal`).
    pub fn direction(mut self, direction: AnchorDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Sets the visual style (`Default` or `Underline`).
    pub fn anchor_type(mut self, anchor_type: AnchorType) -> Self {
        self.anchor_type = anchor_type;
        self
    }

    /// Convenience setter toggling [`AnchorType::Underline`] vs [`AnchorType::Default`].
    pub fn underline(mut self, underline: bool) -> Self {
        self.anchor_type = if underline {
            AnchorType::Underline
        } else {
            AnchorType::Default
        };
        self
    }

    /// Sets the scroll target offset (`AnchorProps['offset']`), default `0.0`.
    pub fn offset(mut self, offset: f32) -> Self {
        self.offset = if offset.is_finite() { offset } else { 0.0 };
        self
    }

    /// Sets the scroll-spy activation bound (`AnchorProps['bound']`), default `15.0`.
    pub fn bound(mut self, bound: f32) -> Self {
        self.bound = if bound.is_finite() { bound } else { 0.0 };
        self
    }

    /// Sets the smooth glide scroll duration in milliseconds (`AnchorProps['duration']`),
    /// default `300`.
    pub fn duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = duration_ms;
        self
    }

    /// Controls visibility of the sliding active marker (`AnchorProps['marker']`), default `true`.
    pub fn marker(mut self, marker: bool) -> Self {
        self.marker = marker;
        self
    }

    /// Whether the first link is selected when `scrollTop == 0` (`select-scroll-top`).
    pub fn select_scroll_top(mut self, select: bool) -> Self {
        self.select_scroll_top = select;
        self
    }

    /// Sets the target scroll viewport key scrolled via `tx.scroll_to_glide(...)` on link click.
    pub fn scroll_key(mut self, key: impl Into<String>) -> Self {
        self.scroll_key = Some(key.into());
        self
    }

    /// Sets a controlled active `href` (overrides internal `WidgetStore` state when set).
    pub fn active_href(mut self, href: impl Into<String>) -> Self {
        self.active_href = Some(href.into());
        self
    }

    /// Sets the initial active `href` when running uncontrolled (`active_href` is `None`).
    pub fn default_href(mut self, href: impl Into<String>) -> Self {
        self.default_href = Some(href.into());
        self
    }

    /// Appends one [`AnchorLink`].
    pub fn link(mut self, link: AnchorLink) -> Self {
        self.links.push(link);
        self
    }

    /// Appends multiple [`AnchorLink`] entries.
    pub fn links(mut self, links: impl IntoIterator<Item = AnchorLink>) -> Self {
        self.links.extend(links);
        self
    }

    /// Registers a typed callback fired when the active anchor `href` changes.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, href, _| {
            f(s.downcast::<S>(), href);
        }));
        self
    }

    /// Registers a typed callback with [`Tx`] fired when the active anchor `href` changes.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &str, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, href, tx| {
            f(s.downcast::<S>(), href, tx);
        }));
        self
    }

    /// Registers a state-erased callback fired when the active anchor `href` changes.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, href, tx| f(href, tx)));
        self
    }

    /// Registers a typed click callback fired when a link is clicked.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.on_click = Some(Rc::new(move |s, href, _| {
            f(s.downcast::<S>(), href);
        }));
        self
    }

    /// Registers a typed click callback with [`Tx`] fired when a link is clicked.
    pub fn on_click_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<&str>, &mut Tx) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(move |s, href, tx| {
            f(s.downcast::<S>(), href, tx);
        }));
        self
    }

    /// Registers a state-erased click callback fired when a link is clicked.
    pub fn on_click_any(mut self, f: impl Fn(Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_click = Some(Rc::new(move |_, href, tx| f(href, tx)));
        self
    }

    /// Imperatively scrolls to `href` (mirrors Element Plus `anchorRef.scrollTo(href)`).
    pub fn scroll_to(&self, href: &str, cx: &UiCtx, tx: &mut Tx) {
        let store = cx.store();
        let scope = cx.scope();
        let scroll_key_entry = scroll_store_key(&self.key);
        let static_offsets = self.collect_static_offsets();
        let target_y = static_offsets.get(href).copied().or_else(|| {
            store
                .get::<AnchorScrollState>(scope, &scroll_key_entry)
                .and_then(|st| st.targets.get(href).copied())
        });
        let controlled = self.active_href.is_some();
        let prev = store
            .get::<AnchorActiveState>(scope, &self.key)
            .map(|st| st.href)
            .unwrap_or_default();
        if !controlled {
            store.set_silent(
                scope,
                &self.key,
                AnchorActiveState {
                    href: href.to_owned(),
                },
            );
            if cx.theme().motion {
                tx.animated();
            } else {
                tx.instant();
            }
        }
        if prev != href {
            store.update_in_place_silent::<AnchorScrollState>(
                scope,
                &scroll_key_entry,
                AnchorScrollState::default,
                |st| st.last_notified_href = href.to_owned(),
            );
        }
        if let (Some(sk), Some(raw_y)) = (self.scroll_key.as_deref(), target_y) {
            let dest_y = (raw_y - self.offset).max(0.0);
            store.update_in_place_silent::<AnchorScrollState>(
                scope,
                &scroll_key_entry,
                AnchorScrollState::default,
                |st| st.glide_target_y = Some(dest_y),
            );
            dispatch_glide(tx, sk, dest_y, self.duration_ms, cx.theme().motion);
        }
    }

    /// Attaches bidirectional scroll-spy observation to a scroll viewport element without
    /// overwriting any existing `on_scroll_offset` or `on_layout_any` handler (safe to wrap
    /// either a raw `.scroll(...)` container or a `Scrollbar` viewport).
    pub fn bind_viewport(&self, viewport: El, cx: &UiCtx) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let anchor_key = self.key.clone();
        let scroll_entry_key = scroll_store_key(&self.key);
        let static_targets = self.collect_static_offsets();
        let offset = self.offset;
        let bound = self.bound;
        let select_scroll_top = self.select_scroll_top;
        let controlled = self.active_href.clone();
        let motion = cx.theme().motion;
        let on_change = self.on_change.clone();

        viewport.on_scroll_offset_handler(move |s, pos: ScrollPos, tx: &mut Tx| {
            let scroll_top = pos.offset[1].max(0.0);
            let mut suppress_spy = false;
            let mut combined_targets = static_targets.clone();
            let mut prev_notified = String::new();

            store.update_in_place_silent::<AnchorScrollState>(
                &scope,
                &scroll_entry_key,
                AnchorScrollState::default,
                |st| {
                    st.scroll_top = scroll_top;
                    if matches!(pos.source, ScrollSource::Direct | ScrollSource::Momentum) {
                        st.glide_target_y = None;
                    }
                    if let Some(target_y) = st.glide_target_y {
                        let effective_target = target_y.min(pos.max[1].max(0.0));
                        if (scroll_top - effective_target).abs() <= GLIDE_ARRIVAL_EPS {
                            st.glide_target_y = None;
                        } else {
                            suppress_spy = true;
                        }
                    }
                    for (href, y) in &st.targets {
                        combined_targets.entry(href.clone()).or_insert(*y);
                    }
                    prev_notified = st.last_notified_href.clone();
                },
            );

            if suppress_spy {
                tx.live_only();
                return;
            }

            let target_list: Vec<(&str, f32)> = combined_targets
                .iter()
                .map(|(h, y)| (h.as_str(), *y))
                .collect();
            let Some(next_href) =
                resolve_active_href(&target_list, scroll_top, offset, bound, select_scroll_top)
            else {
                tx.live_only();
                return;
            };

            let current_active = controlled.clone().unwrap_or_else(|| {
                store
                    .get::<AnchorActiveState>(&scope, &anchor_key)
                    .map(|st| st.href)
                    .unwrap_or_default()
            });

            let changed_active = controlled.is_none() && current_active != next_href;
            let changed_notify = prev_notified != next_href;

            if changed_active {
                store.set_silent(
                    &scope,
                    &anchor_key,
                    AnchorActiveState {
                        href: next_href.to_owned(),
                    },
                );
                if motion {
                    tx.animated();
                } else {
                    tx.instant();
                }
            }

            if changed_notify {
                store.update_in_place_silent::<AnchorScrollState>(
                    &scope,
                    &scroll_entry_key,
                    AnchorScrollState::default,
                    |st| st.last_notified_href = next_href.to_owned(),
                );
                if let Some(cb) = &on_change {
                    cb(s, next_href, tx);
                }
            } else if !changed_active {
                tx.live_only();
            }
        })
    }

    /// Tracks the scroll content root origin so [`Self::bind_target`] computes scroll-invariant
    /// content-space offsets without touching the viewport's own `on_layout_any`.
    pub fn bind_content(&self, content: El, cx: &UiCtx) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let scroll_entry_key = scroll_store_key(&self.key);
        content.on_layout_any(move |rect, tx| {
            store.update_in_place_silent::<AnchorScrollState>(
                &scope,
                &scroll_entry_key,
                AnchorScrollState::default,
                |st| {
                    st.content_origin_y = Some(rect[1]);
                },
            );
            tx.live_only();
        })
    }

    /// Measures a section target's vertical offset relative to [`Self::bind_content`] so links
    /// without an explicit [`AnchorLink::target_offset`] participate in scrolling and scroll-spy.
    pub fn bind_target(&self, href: impl Into<String>, target: El, cx: &UiCtx) -> El {
        let href = href.into();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let scroll_entry_key = scroll_store_key(&self.key);
        target.on_layout_any(move |rect, tx| {
            store.update_in_place_silent::<AnchorScrollState>(
                &scope,
                &scroll_entry_key,
                AnchorScrollState::default,
                |st| {
                    if let Some(origin_y) = st.content_origin_y {
                        let rel_y = (rect[1] - origin_y).max(0.0);
                        let changed = st
                            .targets
                            .get(&href)
                            .is_none_or(|prev| (*prev - rel_y).abs() > GEOM_EPS);
                        if changed {
                            st.targets.insert(href.clone(), rel_y);
                        }
                    }
                },
            );
            tx.live_only();
        })
    }

    /// Builds the `Anchor` element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let root_key = self.key.clone();
        let scroll_entry_key = scroll_store_key(&root_key);
        let layout_entry_key = layout_store_key(&root_key);

        let default_href = self.default_href.clone().or_else(|| {
            if self.select_scroll_top {
                self.links.first().map(|l| l.href.clone())
            } else {
                None
            }
        });
        let controlled_state = self
            .active_href
            .as_ref()
            .map(|h| AnchorActiveState { href: h.clone() });
        let active_state = store.resolve_state(
            &scope,
            &root_key,
            controlled_state.as_ref(),
            || AnchorActiveState {
                href: default_href.unwrap_or_default(),
            },
        );
        let active_href = active_state.href;
        let has_active = !active_href.is_empty();

        // Sync initial notified href so first change event fires accurately.
        store.get_or_insert_with(&scope, &scroll_entry_key, AnchorScrollState::default);
        let static_offsets = self.collect_static_offsets();
        let layout_state =
            store.get_or_insert_with(&scope, &layout_entry_key, AnchorLayoutState::default);

        let link_font = TextStyle::new(ANCHOR_FONT_SIZE, theme.font_weight_primary)
            .lh(ANCHOR_LINE_HEIGHT);
        let link_color = theme.text_color_secondary;
        let hover_color = theme.text_color_regular;
        let active_color = theme.primary.base;
        let marker_bg = theme.primary.base;
        let track_color = if theme.dark {
            theme.color_white.alpha(0.10)
        } else {
            rgba(5, 5, 5, 0.06)
        };
        let is_horizontal = self.direction == AnchorDirection::Horizontal;
        let is_underline = self.anchor_type == AnchorType::Underline;

        // Deterministic row index fallback for frame-0 vertical marker positioning.
        let mut flat_row_index: usize = 0;
        let mut active_fallback_row: Option<usize> = None;
        let mut item_els = Vec::with_capacity(self.links.len());

        let click_ctx = LinkClickCtx {
            store: store.clone(),
            scope: scope.clone(),
            anchor_key: root_key.clone(),
            scroll_entry_key: scroll_entry_key.clone(),
            scroll_key: self.scroll_key.clone(),
            static_offsets: Rc::new(static_offsets),
            offset: self.offset,
            duration_ms: self.duration_ms,
            controlled: self.active_href.is_some(),
            motion: theme.motion,
            on_change: self.on_change.clone(),
            on_click: self.on_click.clone(),
        };

        for (i, link) in self.links.iter().enumerate() {
            item_els.push(build_link_item(
                link,
                &format!("{root_key}/item-{i}"),
                is_horizontal,
                &active_href,
                link_font,
                link_color,
                hover_color,
                active_color,
                theme,
                &click_ctx,
                &layout_entry_key,
                &mut flat_row_index,
                &mut active_fallback_row,
                cx,
            ));
        }

        let list = if is_horizontal {
            row()
                .key(format!("{root_key}/list"))
                .w_fit()
                .gap(ANCHOR_HORIZONTAL_GAP)
                .pb(ANCHOR_HORIZONTAL_PADDING_BOTTOM)
                .children(item_els)
        } else {
            col()
                .key(format!("{root_key}/list"))
                .w_full()
                .min_w(0.0)
                .pl(ANCHOR_PADDING_INDENT)
                .children(item_els)
        };

        let mut root = if is_horizontal {
            row().w_fit()
        } else {
            col().w_full().min_w(0.0)
        }
        .key(root_key.clone())
        .role("navigation")
        .label("Anchor")
        .fill(theme.bg_color);

        // Track anchor root origin silently so link measurements convert to local coordinates
        // without triggering rebuilds when the enclosing page scrolls.
        {
            let st_handle = store.clone();
            let sc = scope.clone();
            let lk = layout_entry_key.clone();
            root = root.on_layout_any(move |rect, tx| {
                let next_origin = [rect[0], rect[1]];
                st_handle.update_in_place_silent::<AnchorLayoutState>(
                    &sc,
                    &lk,
                    AnchorLayoutState::default,
                    |st| {
                        st.root_origin = Some(next_origin);
                        let mut updated = Vec::with_capacity(st.link_window_rects.len());
                        for (href, wrect) in &st.link_window_rects {
                            updated.push((
                                href.clone(),
                                [
                                    wrect[0] - next_origin[0],
                                    wrect[1] - next_origin[1],
                                    wrect[2],
                                    wrect[3],
                                ],
                            ));
                        }
                        for (href, rel) in updated {
                            st.link_rel_rects.insert(href, rel);
                        }
                    },
                );
                tx.live_only();
            });
        }

        // Fixed-topology underline rail (always same tree slot when `type == Underline`).
        if is_underline {
            let track = if is_horizontal {
                el().key(format!("{root_key}/track"))
                    .pin(Some(0.0), None, Some(0.0), Some(0.0))
                    .h(ANCHOR_UNDERLINE_THICKNESS)
                    .fill(track_color)
            } else {
                el().key(format!("{root_key}/track"))
                    .pin(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(ANCHOR_UNDERLINE_THICKNESS)
                    .fill(track_color)
            };
            root = root.child(track);
        }

        // Fixed-topology sliding ink marker (`slide_anim`, zero overshoot, 0 FPS idle at rest).
        if self.marker {
            let slide = slide_anim(theme);
            let fade: Anim = if theme.motion {
                Curve::tween(MARKER_FADE_DURATION, Easing::EASE_IN_OUT).into()
            } else {
                Anim::INSTANT
            };
            let radius = if is_underline {
                0.0
            } else {
                ANCHOR_MARKER_RADIUS
            };
            let measured = has_active
                .then(|| layout_state.link_rel_rects.get(&active_href).copied())
                .flatten();

            let mut marker_el = if is_horizontal {
                let (marker_x, marker_w) = measured
                    .map(|r| (r[0].max(0.0), r[2].max(8.0)))
                    .unwrap_or((0.0, DEFAULT_HORIZONTAL_MARKER_WIDTH));
                el().key(format!("{root_key}/marker"))
                    .pin(Some(marker_x), None, None, Some(0.0))
                    .w(marker_w)
                    .h(ANCHOR_UNDERLINE_THICKNESS)
                    .radius(radius)
                    .fill(marker_bg)
                    .opacity(if has_active { 1.0 } else { 0.0 })
            } else {
                let marker_w = if is_underline {
                    ANCHOR_UNDERLINE_THICKNESS
                } else {
                    ANCHOR_MARKER_WIDTH
                };
                let fallback_y = active_fallback_row
                    .map(|idx| {
                        idx as f32 * ANCHOR_LINK_ROW_HEIGHT
                            + (ANCHOR_LINK_ROW_HEIGHT - ANCHOR_MARKER_HEIGHT) * 0.5
                    })
                    .unwrap_or(8.0);
                let marker_y = measured
                    .map(|r| r[1] + (r[3] - ANCHOR_MARKER_HEIGHT) * 0.5)
                    .unwrap_or(fallback_y)
                    .max(0.0);
                el().key(format!("{root_key}/marker"))
                    .pin(Some(0.0), Some(marker_y), None, None)
                    .w(marker_w)
                    .h(ANCHOR_MARKER_HEIGHT)
                    .radius(radius)
                    .fill(marker_bg)
                    .opacity(if has_active { 1.0 } else { 0.0 })
            };

            marker_el = if theme.motion {
                marker_el
                    .animated_changes()
                    .frame_motion(slide)
                    .opacity_motion(fade)
            } else {
                marker_el
                    .instant_changes()
                    .frame_motion(Anim::INSTANT)
                    .opacity_motion(Anim::INSTANT)
            };
            root = root.child(marker_el);
        }

        root.child(list)
    }

    fn collect_static_offsets(&self) -> HashMap<String, f32> {
        let mut out = HashMap::new();
        collect_offsets_recursive(&self.links, &mut out);
        out
    }
}

fn collect_offsets_recursive(links: &[AnchorLink], out: &mut HashMap<String, f32>) {
    for link in links {
        if let Some(y) = link.target_offset {
            out.insert(link.href.clone(), y);
        }
        collect_offsets_recursive(&link.sub_links, out);
    }
}

#[derive(Clone)]
struct LinkClickCtx {
    store: WidgetStore,
    scope: String,
    anchor_key: String,
    scroll_entry_key: String,
    scroll_key: Option<String>,
    static_offsets: Rc<HashMap<String, f32>>,
    offset: f32,
    duration_ms: u64,
    controlled: bool,
    motion: bool,
    on_change: Option<AnchorChangeFn>,
    on_click: Option<AnchorClickFn>,
}

#[allow(clippy::too_many_arguments)]
fn build_link_item(
    link: &AnchorLink,
    item_key: &str,
    is_horizontal: bool,
    active_href: &str,
    font: TextStyle,
    link_color: Color,
    hover_color: Color,
    active_color: Color,
    theme: &ElTheme,
    click_ctx: &LinkClickCtx,
    layout_entry_key: &str,
    flat_row_index: &mut usize,
    active_fallback_row: &mut Option<usize>,
    cx: &UiCtx,
) -> El {
    let is_active = !active_href.is_empty() && active_href == link.href;
    let this_row = *flat_row_index;
    *flat_row_index += 1;
    if is_active {
        *active_fallback_row = Some(this_row);
    }

    let base_fg = if is_active { active_color } else { link_color };
    let label_text = link
        .title
        .as_ref()
        .and_then(Slot::search_text)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(link.href.as_str())
        .to_owned();

    let content_el = match &link.title {
        Some(slot) => slot.render_text_with(cx, |txt, _| {
            let mut t = text(txt.to_owned())
                .font(font)
                .color(base_fg)
                .truncate();
            if !is_active {
                t = t.group_color(hover_color);
            }
            if theme.motion {
                let ease = Curve::tween(0.15, Easing::EASE_IN_OUT);
                t = t.text_color_motion(ease);
            } else {
                t = t.text_color_motion(Anim::INSTANT);
            }
            t
        }),
        None => {
            let mut t = text(link.href.clone())
                .font(font)
                .color(base_fg)
                .truncate();
            if !is_active {
                t = t.group_color(hover_color);
            }
            t
        }
    };

    let link_key = link
        .key
        .clone()
        .unwrap_or_else(|| format!("{item_key}/link"));

    let mut link_el = row()
        .key(link_key)
        .role("link")
        .label(label_text);
    link_el = if is_horizontal {
        link_el.w_fit()
    } else {
        link_el.w_full().min_w(0.0)
    };
    link_el = link_el
        .py(ANCHOR_LINK_PADDING_Y)
        .clip_x()
        .shrink_by(0.0)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only()
        .focus_ring(2.0, 1.0, theme.primary.base)
        .radius(theme.border_radius_base)
        .hover_group_pointer()
        .press_on_return()
        .child(content_el);

    // Measure link bounds relative to anchor root so horizontal width/left and custom-slot
    // vertical positions stay exact with zero idle rebuilds.
    {
        let st_handle = click_ctx.store.clone();
        let sc = click_ctx.scope.clone();
        let lk = layout_entry_key.to_owned();
        let href = link.href.clone();
        let is_active_link = is_active;
        let motion = click_ctx.motion;
        link_el = link_el.on_layout_any(move |rect, tx| {
            let mut should_commit = false;
            let mut first_measure = false;
            st_handle.update_in_place_silent::<AnchorLayoutState>(
                &sc,
                &lk,
                AnchorLayoutState::default,
                |st| {
                    st.link_window_rects.insert(href.clone(), rect);
                    if let Some(origin) = st.root_origin {
                        let rel = [
                            rect[0] - origin[0],
                            rect[1] - origin[1],
                            rect[2],
                            rect[3],
                        ];
                        let prev = st.link_rel_rects.insert(href.clone(), rel);
                        let changed = prev.is_none_or(|p| {
                            (p[0] - rel[0]).abs() > GEOM_EPS
                                || (p[1] - rel[1]).abs() > GEOM_EPS
                                || (p[2] - rel[2]).abs() > GEOM_EPS
                                || (p[3] - rel[3]).abs() > GEOM_EPS
                        });
                        if is_active_link && changed && rect[2] > 0.0 && rect[3] > 0.0 {
                            first_measure = !st.active_marker_measured;
                            st.active_marker_measured = true;
                            should_commit = true;
                        }
                    }
                },
            );
            if should_commit {
                if first_measure || !motion {
                    tx.instant();
                }
            } else {
                tx.live_only();
            }
        });
    }

    // Wire press handler: update active state, fire `on_click`/`on_change`, glide scroll viewport.
    {
        let c = click_ctx.clone();
        let href = link.href.clone();
        link_el = link_el.on_press(TxHandler::from_erased(move |mut s, tx| {
            if let Some(on_click) = &c.on_click {
                on_click(s.reborrow(), Some(href.as_str()), tx);
            }

            let prev = c
                .store
                .get::<AnchorActiveState>(&c.scope, &c.anchor_key)
                .map(|st| st.href)
                .unwrap_or_default();
            let changed = prev != href;

            if !c.controlled {
                c.store.set_silent(
                    &c.scope,
                    &c.anchor_key,
                    AnchorActiveState { href: href.clone() },
                );
                if c.motion {
                    tx.animated();
                } else {
                    tx.instant();
                }
            }

            if changed {
                c.store.update_in_place_silent::<AnchorScrollState>(
                    &c.scope,
                    &c.scroll_entry_key,
                    AnchorScrollState::default,
                    |st| st.last_notified_href = href.clone(),
                );
                if let Some(on_change) = &c.on_change {
                    on_change(s, href.as_str(), tx);
                }
            } else if c.controlled {
                tx.live_only();
            }

            if let Some(sk) = &c.scroll_key {
                let target_y = c.static_offsets.get(&href).copied().or_else(|| {
                    c.store
                        .get::<AnchorScrollState>(&c.scope, &c.scroll_entry_key)
                        .and_then(|st| st.targets.get(&href).copied())
                });
                if let Some(raw_y) = target_y {
                    let dest_y = (raw_y - c.offset).max(0.0);
                    c.store.update_in_place_silent::<AnchorScrollState>(
                        &c.scope,
                        &c.scroll_entry_key,
                        AnchorScrollState::default,
                        |st| st.glide_target_y = Some(dest_y),
                    );
                    dispatch_glide(tx, sk, dest_y, c.duration_ms, c.motion);
                }
            }
        }));
    }

    if is_horizontal || link.sub_links.is_empty() {
        let item_col = col().key(item_key.to_owned());
        let item_col = if is_horizontal {
            item_col.w_fit()
        } else {
            item_col.w_full().min_w(0.0)
        };
        return item_col.child(link_el);
    }

    let mut sub_els = Vec::with_capacity(link.sub_links.len());
    for (j, sub) in link.sub_links.iter().enumerate() {
        sub_els.push(build_link_item(
            sub,
            &format!("{item_key}/sub-{j}"),
            false,
            active_href,
            font,
            link_color,
            hover_color,
            active_color,
            theme,
            click_ctx,
            layout_entry_key,
            flat_row_index,
            active_fallback_row,
            cx,
        ));
    }

    col()
        .key(item_key.to_owned())
        .w_full()
        .min_w(0.0)
        .child(link_el)
        .child(
            col()
                .key(format!("{item_key}/sub-list"))
                .w_full()
                .min_w(0.0)
                .pl(ANCHOR_PADDING_INDENT)
                .children(sub_els),
        )
}

fn dispatch_glide(tx: &mut Tx, scroll_key: &str, dest_y: f32, duration_ms: u64, motion: bool) {
    if !motion {
        tx.scroll_to_instant(scroll_key, 0.0, dest_y);
        return;
    }
    let dur_secs = (duration_ms as f32 / 1000.0).clamp(0.05, 2.0);
    let spring = Spring::new(dur_secs, 0.0);
    tx.scroll_to_glide(
        scroll_key,
        0.0,
        dest_y,
        ScrollGlide::new().spring(spring).pre_jump(false),
    );
}

/// Resolves the active anchor `href` for `scroll_top` using the exact Element Plus `2.14.10`
/// `getCurrentHref` algorithm from `packages/components/anchor/src/anchor.vue`.
pub fn resolve_active_href<'a>(
    targets: &[(&'a str, f32)],
    scroll_top: f32,
    offset: f32,
    bound: f32,
    select_scroll_top: bool,
) -> Option<&'a str> {
    if targets.is_empty() {
        return None;
    }
    let mut sorted: Vec<(&'a str, f32)> = targets
        .iter()
        .map(|&(href, distance)| (href, distance - offset - bound))
        .collect();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));

    for (i, &(href, top)) in sorted.iter().enumerate() {
        let next = sorted.get(i + 1);
        if i == 0 && scroll_top <= 0.0 {
            return Some(if select_scroll_top { href } else { "" });
        }
        if top <= scroll_top && next.is_none_or(|n| n.1 > scroll_top) {
            return Some(href);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, ScrollSpec, col, el, text};

    use super::*;
    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::testing::assertions::{assert_no_duplicate_keys, assert_no_sticky_mouse_focus};
    use ep_primitives::testing::drivers::click_key;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;

    fn find_el<S: 'static>(rt: &Runtime<S>, key: &str) -> Option<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
    }

    #[test]
    fn resolve_active_href_matches_element_plus_algorithm() {
        let targets = [("#part3", 690.0), ("#part1", 30.0), ("#part2", 360.0)];

        // At scrollTop == 0: empty unless select_scroll_top is true.
        assert_eq!(
            resolve_active_href(&targets, 0.0, 30.0, 15.0, false),
            Some("")
        );
        assert_eq!(
            resolve_active_href(&targets, 0.0, 30.0, 15.0, true),
            Some("#part1")
        );

        // Thresholds: part1 = -15, part2 = 315, part3 = 645.
        assert_eq!(
            resolve_active_href(&targets, 10.0, 30.0, 15.0, false),
            Some("#part1")
        );
        assert_eq!(
            resolve_active_href(&targets, 314.9, 30.0, 15.0, false),
            Some("#part1")
        );
        assert_eq!(
            resolve_active_href(&targets, 315.0, 30.0, 15.0, false),
            Some("#part2")
        );
        assert_eq!(
            resolve_active_href(&targets, 645.0, 30.0, 15.0, false),
            Some("#part3")
        );
        assert_eq!(
            resolve_active_href(&targets, 999.0, 30.0, 15.0, false),
            Some("#part3")
        );
    }

    #[test]
    fn vertical_anchor_clicks_update_active_slide_marker_and_settle_idle() {
        struct State {
            store: WidgetStore,
            changes: Vec<String>,
            motion: bool,
        }

        fn view(st: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(st.motion).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                st.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let anchor = Anchor::new()
                .key("anc")
                .marker(true)
                .link(AnchorLink::new("#s1", "Section 1").key("link-s1"))
                .link(
                    AnchorLink::new("#s2", "Section 2")
                        .key("link-s2")
                        .sub_link(AnchorLink::new("#s2-a", "Sub A").key("link-s2a")),
                )
                .on_change(|s: &mut State, href| s.changes.push(href.to_owned()))
                .build(&ui_cx);
            ElApp::new(col().w(260.0).h(200.0).child(anchor)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                changes: Vec::new(),
                motion: true,
            },
            view,
            (300.0, 240.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert_no_sticky_mouse_focus(&rt);
        assert!(find_el(&rt, "anc/marker").is_some());
        assert_eq!(find_el(&rt, "anc/marker").expect("marker").opacity, 0.0);

        // Click first link -> active, marker fades in at top row.
        click_key(&mut rt, "link-s1");
        rt.frame(0.016);
        assert_eq!(rt.state.changes, vec!["#s1"]);
        let m1_y = rt.presented("anc/marker").expect("marker").0[1];

        // Settle initial fade.
        for _ in 0..30 {
            rt.frame(0.02);
        }
        assert!((find_el(&rt, "anc/marker").expect("marker").opacity - 1.0).abs() <= 0.05);

        // Click nested sub-link -> marker slides downward without overshoot and settles idle.
        click_key(&mut rt, "link-s2a");
        rt.frame(0.016);
        rt.frame(0.04);
        assert_eq!(rt.state.changes, vec!["#s1", "#s2-a"]);
        let mid_y = rt.presented("anc/marker").expect("marker mid").0[1];
        assert!(
            mid_y > m1_y + 1.0,
            "marker must slide down from {m1_y}, got {mid_y}"
        );

        let mut max_y = mid_y;
        let mut animating = true;
        for _ in 0..30 {
            animating = rt.frame(0.02);
            max_y = max_y.max(rt.presented("anc/marker").expect("marker").0[1]);
        }
        let end_y = rt.presented("anc/marker").expect("marker end").0[1];
        assert!(end_y > m1_y + 40.0, "expected sub-link y below first row, got {end_y}");
        assert!(
            max_y <= end_y + 0.5,
            "marker must not overshoot: max_y={max_y}, end_y={end_y}"
        );
        assert!(!animating, "marker must settle to 0-FPS idle");
        assert_no_sticky_mouse_focus(&rt);
    }

    #[test]
    fn horizontal_anchor_omits_sublinks_and_snaps_without_motion() {
        struct State {
            store: WidgetStore,
            active_log: Vec<String>,
        }

        fn view(st: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                st.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let anchor = Anchor::new()
                .key("h-anc")
                .direction(AnchorDirection::Horizontal)
                .anchor_type(AnchorType::Underline)
                .default_href("#a")
                .link(
                    AnchorLink::new("#a", "Alpha")
                        .key("h-a")
                        .sub_link(AnchorLink::new("#sub", "HiddenSub").key("h-sub")),
                )
                .link(AnchorLink::new("#b", "Beta").key("h-b"))
                .on_change(|s: &mut State, href| s.active_log.push(href.to_owned()))
                .build(&ui_cx);
            ElApp::new(col().w(320.0).h(80.0).child(anchor)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                active_log: Vec::new(),
            },
            view,
            (340.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        // Horizontal mode omits sub-link slots.
        assert!(find_el(&rt, "h-sub").is_none());
        assert!(find_el(&rt, "h-anc/track").is_some());

        let x_a = rt.presented("h-anc/marker").expect("marker a").0[0];
        click_key(&mut rt, "h-b");
        let anim = rt.frame(0.016);
        let x_b = rt.presented("h-anc/marker").expect("marker b").0[0];
        assert!(x_b > x_a, "marker should jump right to Beta: {x_a} -> {x_b}");
        assert!(!anim, "motion=false marker must snap immediately");
        assert_eq!(rt.state.active_log, vec!["#b"]);
    }

    #[test]
    fn controlled_active_href_wins_over_clicks_while_firing_on_change() {
        struct State {
            store: WidgetStore,
            selected: String,
            changes: Vec<String>,
        }

        fn view(st: &State, cx: &mut Cx<State>) -> El {
            let theme = ElTheme::light();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                st.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let anchor = Anchor::new()
                .key("ctrl-anc")
                .active_href(st.selected.clone())
                .link(AnchorLink::new("#one", "One").key("ctrl-1"))
                .link(AnchorLink::new("#two", "Two").key("ctrl-2"))
                .on_change(|s: &mut State, href| s.changes.push(href.to_owned()))
                .build(&ui_cx);
            ElApp::new(col().w(240.0).h(120.0).child(anchor)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                selected: String::from("#one"),
                changes: Vec::new(),
            },
            view,
            (260.0, 140.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let y_one = rt.presented("ctrl-anc/marker").expect("marker").0[1];
        click_key(&mut rt, "ctrl-2");
        rt.frame(0.016);
        assert_eq!(rt.state.changes, vec!["#two"]);
        let y_after = rt.presented("ctrl-anc/marker").expect("marker").0[1];
        assert!(
            (y_after - y_one).abs() <= 0.5,
            "controlled prop must remain authoritative"
        );
    }

    #[test]
    fn scroll_key_and_bind_viewport_glide_and_spy_bidirectionally() {
        struct State {
            store: WidgetStore,
            changes: Vec<String>,
        }

        fn view(st: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(true).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                st.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let anchor_builder = Anchor::new()
                .key("sp-anc")
                .scroll_key("sp-vp")
                .offset(30.0)
                .bound(15.0)
                .link(AnchorLink::new("#p1", "part1").key("sp-l1").target_offset(30.0))
                .link(AnchorLink::new("#p2", "part2").key("sp-l2").target_offset(360.0))
                .link(AnchorLink::new("#p3", "part3").key("sp-l3").target_offset(690.0))
                .on_change(|s: &mut State, href| s.changes.push(href.to_owned()));

            let raw_vp = col()
                .key("sp-vp")
                .w(240.0)
                .h(300.0)
                .scroll(ScrollSpec::default())
                .child(el().w_full().h(30.0))
                .child(el().w_full().h(300.0).child(text("p1")))
                .child(el().w_full().h(30.0))
                .child(el().w_full().h(300.0).child(text("p2")))
                .child(el().w_full().h(30.0))
                .child(el().w_full().h(300.0).child(text("p3")));

            let vp = anchor_builder.bind_viewport(raw_vp, &ui_cx);
            let nav = anchor_builder.build(&ui_cx);
            ElApp::new(row().w(400.0).h(320.0).child(vp).child(nav)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
                changes: Vec::new(),
            },
            view,
            (420.0, 340.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);

        // Click part3 -> smooth glide toward 690 - 30 = 660 without flickering part2.
        click_key(&mut rt, "sp-l3");
        rt.frame(0.016);
        let y_mid = rt.scroll_offset_f64("sp-vp").expect("vp").1;
        assert!(y_mid >= 0.0 && y_mid < 660.0);
        for _ in 0..45 {
            rt.frame(0.02);
        }
        let y_end = rt.scroll_offset_f64("sp-vp").expect("vp").1;
        assert!(
            (y_end - 660.0).abs() <= 2.0,
            "expected glide to settle near 660, got {y_end}"
        );
        assert_eq!(rt.state.changes, vec!["#p3"]);

        // Programmatic scroll jump back to part2 region -> scroll-spy updates active anchor.
        rt.update(|_, tx| tx.scroll_to_instant("sp-vp", 0.0, 330.0));
        rt.frame(0.016);
        rt.frame(0.016);
        assert_eq!(rt.state.changes.last().map(String::as_str), Some("#p2"));
    }

    #[test]
    fn dark_underline_mode_and_store_isolation() {
        let store_a = WidgetStore::new();
        let store_b = WidgetStore::new();
        let theme = ElTheme::dark();
        let cx_a = UiCtx::new(
            theme.clone(),
            ElLocale::en_us(),
            store_a.clone(),
            Rc::new(HeadlessHost::new()),
        );
        let cx_b = UiCtx::new(
            theme,
            ElLocale::en_us(),
            store_b.clone(),
            Rc::new(HeadlessHost::new()),
        );
        store_a.set_silent(
            cx_a.scope(),
            "iso-anc",
            AnchorActiveState {
                href: String::from("#x"),
            },
        );
        assert!(store_b.get::<AnchorActiveState>(cx_b.scope(), "iso-anc").is_none());

        struct State {
            store: WidgetStore,
        }
        fn view(st: &State, cx: &mut Cx<State>) -> El {
            let theme = ElTheme::dark();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                st.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let anchor = Anchor::new()
                .key("dark-anc")
                .anchor_type(AnchorType::Underline)
                .default_href("#d1")
                .link(AnchorLink::new("#d1", "Dark 1"))
                .link(AnchorLink::new("#d2", "Dark 2"))
                .build(&ui_cx);
            ElApp::new(col().w(220.0).h(120.0).child(anchor)).build(&ui_cx)
        }
        let mut rt = Runtime::new(
            State { store: store_a },
            view,
            (240.0, 140.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert_no_duplicate_keys(&rt);
        assert!(find_el(&rt, "dark-anc/track").is_some());
        assert!(find_el(&rt, "dark-anc/marker").is_some());
    }
}
