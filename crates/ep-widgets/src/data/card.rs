//! Element Plus `2.14.10` `Card` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/card/` and
//! `.ref/element-plus/packages/theme-chalk/src/card.scss`.
//!
//! Visual tokens (`theme-chalk/src/common/var.scss` & `dark/var.scss`):
//! - Background: `theme.card_bg_color` (`fill_color_blank` `#FFFFFF` light /
//!   `bg_color_overlay` `#1D1E1F` dark)
//! - Border: `1px solid theme.border_color_light` (`#E4E7ED` light / `#414243` dark)
//! - Radius: `theme.border_radius_base` (`4px`, or `0px` in wireframe mode)
//! - Padding: `theme.card_padding` (`20px` in Standard density); header and footer
//!   vertical padding is `(card_padding - 2px).max(0.0)` (`18px 20px` in Standard)
//! - Elevation: `theme.box_shadow_light` (`blur: 12.0 > 0.0`) rendered on a
//!   non-interactive pinned outer layer via `.shadow_outside()` so shadows never
//!   muddy translucent surfaces or get clipped by rounded body content.

use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{BoolHandler, Color, Curve, Easing, El, Live, Tx, col, el};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{PartModifiers, Slot};
use ep_primitives::theme_ext::ElThemeExt;
use ep_tokens::theme::{CardShadowConfig, ElTheme};

/// Transition duration (`0.30s`) matching Element Plus `--el-transition-duration`.
const CARD_SHADOW_DURATION_SECS: f32 = 0.30;
/// Header/footer vertical padding reduction relative to `card_padding`
/// (`calc(var(--el-card-padding) - 2px)` in `card.scss`).
const CARD_EDGE_INSET_DELTA: f32 = 2.0;

/// Shadow display policy matching Element Plus `CardProps['shadow']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardShadow {
    /// Always display `box_shadow_light`.
    #[default]
    Always,
    /// Display `box_shadow_light` on pointer hover or keyboard focus (`&:hover, &:focus`).
    Hover,
    /// Never display card shadow.
    Never,
}

impl CardShadow {
    /// Canonical Element Plus `shadow` prop string (`"always"`, `"hover"`, or `"never"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hover => "hover",
            Self::Never => "never",
        }
    }
}

/// Semantic sub-parts of [`Card`] customizable via [`PartModifiers<CardPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardPart {
    Root,
    Header,
    Body,
    Footer,
}

/// Persistent per-instance hover/focus shadow state stored in
/// [`ep_primitives::store::WidgetStore`] (zero `thread_local!`).
#[derive(Clone)]
struct CardHoverState {
    inner: Rc<CardHoverInner>,
}

struct CardHoverInner {
    hovered: Cell<bool>,
    focused: Cell<bool>,
    shadow_op: Live<f32>,
}

impl Default for CardHoverState {
    fn default() -> Self {
        Self {
            inner: Rc::new(CardHoverInner {
                hovered: Cell::new(false),
                focused: Cell::new(false),
                shadow_op: Live::new(0.0),
            }),
        }
    }
}

impl CardHoverState {
    fn sync_opacity(&self) {
        let active = self.inner.hovered.get() || self.inner.focused.get();
        self.inner.shadow_op.set(if active { 1.0 } else { 0.0 });
    }

    fn set_hovered(&self, hovered: bool) {
        if self.inner.hovered.get() != hovered {
            self.inner.hovered.set(hovered);
            self.sync_opacity();
        }
    }

    fn set_focused(&self, focused: bool) {
        if self.inner.focused.get() != focused {
            self.inner.focused.set(focused);
            self.sync_opacity();
        }
    }
}

fn slot_is_present(slot: &Slot) -> bool {
    match slot {
        Slot::Text(s) => !s.is_empty(),
        Slot::Custom { .. } => true,
    }
}

fn resolve_store_key(
    explicit: Option<&str>,
    header: Option<&Slot>,
    body: Option<&Slot>,
    footer: Option<&Slot>,
) -> String {
    if let Some(k) = explicit {
        return k.to_owned();
    }
    let mut hasher = DefaultHasher::new();
    "ep-card".hash(&mut hasher);
    if let Some(s) = header.and_then(Slot::search_text) {
        s.hash(&mut hasher);
    }
    if let Some(s) = body.and_then(Slot::search_text) {
        s.hash(&mut hasher);
    }
    if let Some(s) = footer.and_then(Slot::search_text) {
        s.hash(&mut hasher);
    }
    format!("ep-card-{:016x}", hasher.finish())
}

/// Element Plus `2.14.10` `Card` builder (`<el-card>`).
///
/// Supports optional `header` and `footer` slots, flexible `body` content,
/// `CardShadow::{Always, Hover, Never}` elevation modes, typed body layout
/// overrides (analogous to `body-style`), dark-mode `bg_color_overlay` surface,
/// and typed [`PartModifiers<CardPart>`] customization.
pub struct Card {
    key: Option<String>,
    header: Option<Slot>,
    footer: Option<Slot>,
    body_slot: Option<Slot>,
    children: Vec<El>,
    shadow: Option<CardShadow>,
    width: Option<f32>,
    min_width: Option<f32>,
    max_width: Option<f32>,
    height: Option<f32>,
    fill_width: bool,
    grow: Option<f32>,
    body_padding: Option<[f32; 4]>,
    body_bg: Option<Color>,
    body_gap: f32,
    focusable: bool,
    aria_label: Option<String>,
    parts: PartModifiers<CardPart>,
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl Card {
    /// Creates a new `Card` with Element Plus defaults (inherits `cx.theme().component_config.card.shadow`, defaulting to `CardShadow::Always`).
    pub fn new() -> Self {
        Self {
            key: None,
            header: None,
            footer: None,
            body_slot: None,
            children: Vec::new(),
            shadow: None,
            width: None,
            min_width: None,
            max_width: None,
            height: None,
            fill_width: false,
            grow: None,
            body_padding: None,
            body_bg: None,
            body_gap: 0.0,
            focusable: false,
            aria_label: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets a stable key for this card and its internal `WidgetStore` hover state.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the card header slot (plain text or custom `&UiCtx -> El`).
    ///
    /// Empty plain text (`""`) omits the header band, matching Element Plus
    /// `v-if="$slots.header || header"`.
    pub fn header(mut self, header: impl Into<Slot>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Sets the card footer slot (plain text or custom `&UiCtx -> El`).
    ///
    /// Empty plain text (`""`) omits the footer band, matching Element Plus
    /// `v-if="$slots.footer || footer"`.
    pub fn footer(mut self, footer: impl Into<Slot>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Sets the primary body slot (plain text or custom `&UiCtx -> El`).
    pub fn body(mut self, content: impl Into<Slot>) -> Self {
        self.body_slot = Some(content.into());
        self
    }

    /// Appends a child element to the card body column.
    pub fn child(mut self, child: impl Into<El>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Appends multiple child elements to the card body column.
    pub fn children<I, E>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<El>,
    {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// Configures when `box_shadow_light` is displayed (`Always`, `Hover`, or `Never`).
    pub fn shadow(mut self, shadow: CardShadow) -> Self {
        self.shadow = Some(shadow);
        self
    }

    /// Sets an explicit card width in logical points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Alias for [`Self::width`].
    pub fn w(self, width: f32) -> Self {
        self.width(width)
    }

    /// Sets a minimum card width in logical points.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width);
        self
    }

    /// Alias for [`Self::min_width`].
    pub fn min_w(self, min_width: f32) -> Self {
        self.min_width(min_width)
    }

    /// Sets a maximum card width in logical points.
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// Alias for [`Self::max_width`].
    pub fn max_w(self, max_width: f32) -> Self {
        self.max_width(max_width)
    }

    /// Sets an explicit card height in logical points (the body flex-grows to fill remaining height).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Alias for [`Self::height`].
    pub fn h(self, height: f32) -> Self {
        self.height(height)
    }

    /// Controls whether the card expands to fill the available width (`w_full`).
    pub fn fill_width(mut self, fill: bool) -> Self {
        self.fill_width = fill;
        self
    }

    /// Shorthand for `.fill_width(true)`.
    pub fn w_full(self) -> Self {
        self.fill_width(true)
    }

    /// Sets flex grow factor on the card root (for wrapping/equal-width card grids).
    pub fn grow(mut self, factor: f32) -> Self {
        self.grow = Some(factor);
        self
    }

    /// Overrides card body padding uniformly on all four sides (`body-style` equivalent).
    pub fn body_padding(mut self, padding: f32) -> Self {
        let p = padding.max(0.0);
        self.body_padding = Some([p, p, p, p]);
        self
    }

    /// Overrides card body horizontal and vertical padding (`body-style` equivalent).
    pub fn body_padding_xy(mut self, px: f32, py: f32) -> Self {
        let x = px.max(0.0);
        let y = py.max(0.0);
        self.body_padding = Some([y, x, y, x]);
        self
    }

    /// Overrides card body padding using CSS TRBL order `[top, right, bottom, left]`.
    pub fn body_padding_edges(mut self, edges: [f32; 4]) -> Self {
        self.body_padding = Some(edges.map(|v| v.max(0.0)));
        self
    }

    /// Removes default body padding (useful for full-bleed images inside a card).
    pub fn body_no_padding(self) -> Self {
        self.body_padding(0.0)
    }

    /// Sets a custom background fill on the card body region (`body-style` equivalent).
    pub fn body_bg(mut self, color: Color) -> Self {
        self.body_bg = Some(color);
        self
    }

    /// Sets vertical gap between multiple body children.
    pub fn body_gap(mut self, gap: f32) -> Self {
        self.body_gap = gap.max(0.0);
        self
    }

    /// Allows the card root to receive keyboard focus (with `.keyboard_focus_only()` focus ring).
    ///
    /// Pair with [`CardShadow::Hover`] to mirror Element Plus `&:hover, &:focus` elevation.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Sets an accessible label on the card root element.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Registers a modifier on the card root element.
    pub fn modify_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Registers a modifier on a named [`CardPart`].
    pub fn modify_part(mut self, part: CardPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Registers a modifier on the card header element (`header-class` equivalent).
    pub fn modify_header(self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.modify_part(CardPart::Header, f)
    }

    /// Registers a modifier on the card body element (`body-class` equivalent).
    pub fn modify_body(self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.modify_part(CardPart::Body, f)
    }

    /// Registers a modifier on the card footer element (`footer-class` equivalent).
    pub fn modify_footer(self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.modify_part(CardPart::Footer, f)
    }

    /// Builds the `Card` element using the unified `&UiCtx` build protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let root_key = resolve_store_key(
            self.key.as_deref(),
            self.header.as_ref(),
            self.body_slot.as_ref(),
            self.footer.as_ref(),
        );

        let bg = theme.components.card_bg_color;
        let border_c = theme.border_color_light;
        let radius = theme.border_radius_base;
        let pad = theme.components.card_padding;
        let edge_py = (pad - CARD_EDGE_INSET_DELTA).max(0.0);
        let edge_px = pad;

        let [pt, pr, pb, pl] = self.body_padding.unwrap_or([pad, pad, pad, pad]);

        let mut surface = col()
            .key(format!("{root_key}/surface"))
            .w_full()
            .min_w(0.0)
            .min_h(0.0)
            .radius(radius)
            .fill(bg)
            .border(1.0, border_c)
            .color(theme.text_color_primary)
            .clip_x()
            .clip_y();
        if self.height.is_some() {
            surface = surface.grow(1.0);
        }

        if let Some(header_slot) = self.header.filter(slot_is_present) {
            let header_el = el()
                .key(format!("{root_key}/header"))
                .w_full()
                .min_w(0.0)
                .px(edge_px)
                .py(edge_py)
                .border_sides([0.0, 0.0, 1.0, 0.0], border_c)
                .child(header_slot.render_styled(cx, theme.font_base(), theme.text_color_primary));
            surface = surface.child(self.parts.apply_part(CardPart::Header, header_el, theme));
        }

        let mut body_el = col()
            .key(format!("{root_key}/body"))
            .w_full()
            .grow(1.0)
            .min_w(0.0)
            .min_h(0.0)
            .gap(self.body_gap)
            .pt(pt)
            .pr(pr)
            .pb(pb)
            .pl(pl)
            .clip_x()
            .clip_y();
        if let Some(body_bg) = self.body_bg {
            body_el = body_el.fill(body_bg);
        }
        if let Some(body_slot) = self.body_slot {
            body_el = body_el.child(body_slot.render_styled(
                cx,
                theme.font_base(),
                theme.text_color_primary,
            ));
        }
        if !self.children.is_empty() {
            body_el = body_el.children(self.children);
        }
        surface = surface.child(self.parts.apply_part(CardPart::Body, body_el, theme));

        if let Some(footer_slot) = self.footer.filter(slot_is_present) {
            let footer_el = el()
                .key(format!("{root_key}/footer"))
                .w_full()
                .min_w(0.0)
                .px(edge_px)
                .py(edge_py)
                .border_sides([1.0, 0.0, 0.0, 0.0], border_c)
                .child(footer_slot.render_styled(cx, theme.font_base(), theme.text_color_primary));
            surface = surface.child(self.parts.apply_part(CardPart::Footer, footer_el, theme));
        }

        let mut root = col().key(root_key.clone()).min_w(0.0).min_h(0.0);
        if self.fill_width {
            root = root.w_full();
        }
        if let Some(w) = self.width {
            root = root.w(w);
        }
        if let Some(min_w) = self.min_width {
            root = root.min_w(min_w);
        }
        if let Some(max_w) = self.max_width {
            root = root.max_w(max_w);
        }
        if let Some(h) = self.height {
            root = root.h(h);
        }
        if let Some(g) = self.grow {
            root = root.grow(g);
        }
        if let Some(label) = self.aria_label {
            root = root.label(label);
        }
        if self.focusable {
            root = root
                .focusable(true)
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.light_5);
        }

        // Fixed-topology unclipped outer wrapper so `.shadow_outside()` halos radiate cleanly
        // outside the rounded clipped card surface without muddying translucent fills.
        let effective_shadow = self
            .shadow
            .unwrap_or_else(|| match theme.component_config.card.shadow {
                Some(CardShadowConfig::Always) | None => CardShadow::Always,
                Some(CardShadowConfig::Hover) => CardShadow::Hover,
                Some(CardShadowConfig::Never) => CardShadow::Never,
            });
        match effective_shadow {
            CardShadow::Always => {
                let shadow_layer = el()
                    .key(format!("{root_key}/shadow"))
                    .inert()
                    .a11y_hidden()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radius)
                    .shadow_outside();
                let shadow_layer = theme.apply_shadow(shadow_layer, &theme.box_shadow_light);
                root = root.child(shadow_layer).child(surface);
            }
            CardShadow::Hover => {
                let hover_state = cx.store().get_or_insert_with(
                    cx.scope(),
                    &root_key,
                    CardHoverState::default,
                );
                let shadow_curve = if theme.motion {
                    Curve::tween(CARD_SHADOW_DURATION_SECS, Easing::EASE_IN_OUT)
                } else {
                    Curve::tween(0.0, Easing::EASE_IN_OUT)
                };
                let shadow_layer = el()
                    .key(format!("{root_key}/shadow"))
                    .inert()
                    .a11y_hidden()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .radius(radius)
                    .shadow_outside()
                    .live_opacity(hover_state.inner.shadow_op.smooth_with(shadow_curve));
                let shadow_layer = theme.apply_shadow(shadow_layer, &theme.box_shadow_light);

                let st_h = cx.store().clone();
                let sc_h = cx.scope().to_owned();
                let k_h = root_key.clone();
                root = root.on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
                    st_h.update_in_place_silent(&sc_h, &k_h, CardHoverState::default, |s| {
                        s.set_hovered(hovered);
                    });
                    tx.live_only();
                });

                let st_f = cx.store().clone();
                let sc_f = cx.scope().to_owned();
                let k_f = root_key;
                root = root.on_focus_change_handler(BoolHandler::from_erased(
                    move |_, focused: bool, tx: &mut Tx| {
                        st_f.update_in_place_silent(&sc_f, &k_f, CardHoverState::default, |s| {
                            s.set_focused(focused);
                        });
                        tx.live_only();
                    },
                ));

                root = root.child(shadow_layer).child(surface);
            }
            CardShadow::Never => {
                root = root.child(surface);
            }
        }

        let root = self.parts.apply_part(CardPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

#[cfg(test)]
mod tests {
    use rune::{Key, col, text};

    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::theme::{CardConfig, CardShadowConfig, ConfigProvider as ThemeCfg, ElTheme};
    use ep_tokens::types::to_hex;

    use super::*;

    #[test]
    fn card_tokens_match_light_and_dark_specs_with_blur_shadows() {
        assert_eq!(CardShadow::default(), CardShadow::Always);
        assert_eq!(CardShadow::Always.as_str(), "always");
        assert_eq!(CardShadow::Hover.as_str(), "hover");
        assert_eq!(CardShadow::Never.as_str(), "never");

        let light = ElTheme::light();
        let dark = ElTheme::dark();

        assert_eq!(
            to_hex(light.components.card_bg_color),
            to_hex(light.fill_color_blank)
        );
        assert_eq!(
            to_hex(dark.components.card_bg_color),
            to_hex(dark.bg_color_overlay)
        );
        assert_eq!(light.components.card_padding, 20.0);
        assert_eq!(dark.components.card_padding, 20.0);
        assert_eq!(light.border_radius_base, 4.0);
        assert!(
            light.box_shadow_light.iter().all(|s| s.blur > 0.0),
            "light box_shadow_light must use blur > 0.0"
        );
        assert!(
            dark.box_shadow_light.iter().all(|s| s.blur > 0.0),
            "dark box_shadow_light must use blur > 0.0"
        );
    }

    #[test]
    fn card_renders_slots_and_omits_empty_header_and_footer() {
        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .w_full()
                    .gap(16.0)
                    .padding(16.0)
                    .child(
                        Card::new()
                            .key("full-card")
                            .max_w(480.0)
                            .header("Card name")
                            .child(text("List item 1"))
                            .child(text("List item 2"))
                            .footer("Footer content")
                            .build(cx),
                    )
                    .child(
                        Card::new()
                            .key("simple-card")
                            .header("")
                            .footer("")
                            .shadow(CardShadow::Never)
                            .body("Simple body")
                            .build(cx),
                    )
            },
            (600.0, 500.0),
        );

        h.assert_no_duplicate_keys();
        let els = h.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full-card/shadow")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full-card/header")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full-card/body")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full-card/footer")));

        assert!(!els.iter().any(|e| e.key.as_deref() == Some("simple-card/shadow")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("simple-card/header")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("simple-card/body")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("simple-card/footer")));
    }

    #[test]
    fn card_hover_shadow_tracks_pointer_silently_and_idles_at_zero_fps() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(24.0).child(
                    Card::new()
                        .key("hover-card")
                        .width(260.0)
                        .shadow(CardShadow::Hover)
                        .body("Hover me")
                        .build(cx),
                )
            },
            (400.0, 240.0),
        );

        h.assert_no_duplicate_keys();
        let _ = h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!h.animating(), "unhovered card must stay at 0 FPS idle");

        let store = h.store();
        let st = store
            .get::<CardHoverState>("", "hover-card")
            .expect("hover card state stored in WidgetStore");
        assert_eq!(st.inner.shadow_op.get(), 0.0);

        let (cx_pt, cy_pt) = h.find("hover-card").expect("hover-card laid out");
        h.move_to(cx_pt, cy_pt);
        let _ = h.pump_frames(2, 1.0 / 60.0);
        assert!(st.inner.hovered.get());
        assert_eq!(st.inner.shadow_op.get(), 1.0);

        let _ = h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating(), "hovered card must settle back to 0 FPS idle");

        h.move_to(390.0, 230.0);
        let _ = h.pump_frames(2, 1.0 / 60.0);
        assert!(!st.inner.hovered.get());
        assert_eq!(st.inner.shadow_op.get(), 0.0);

        let _ = h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating(), "unhovered card must settle back to 0 FPS idle");
    }

    #[test]
    fn card_focusable_hover_shadow_avoids_sticky_mouse_focus_and_respects_reduced_motion() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().padding(24.0).child(
                    Card::new()
                        .key("focus-card")
                        .width(240.0)
                        .shadow(CardShadow::Hover)
                        .focusable(true)
                        .body("Focus or hover")
                        .build(cx),
                )
            },
            (360.0, 200.0),
        );
        h.set_motion(false);
        h.assert_no_duplicate_keys();

        h.click_key("focus-card");
        h.assert_no_sticky_mouse_focus();

        h.move_to(350.0, 190.0);
        let _ = h.pump_frames(2, 1.0 / 60.0);

        h.press_key(Key::Tab);
        let _ = h.pump_frames(2, 1.0 / 60.0);
        let st = h
            .store()
            .get::<CardHoverState>("", "focus-card")
            .expect("focus card state stored in WidgetStore");
        if st.inner.focused.get() {
            assert_eq!(st.inner.shadow_op.get(), 1.0);
        }
        let _ = h.pump_until_idle(1.0 / 60.0, 10);
        assert!(!h.animating(), "reduced-motion card must settle cleanly");
    }

    #[test]
    fn card_unkeyed_hover_cards_do_not_collide_and_modifiers_apply() {
        let a = Slot::text("Card A");
        let b = Slot::text("Card B");
        let k1 = resolve_store_key(None, Some(&a), None, None);
        let k2 = resolve_store_key(None, Some(&b), None, None);
        assert_ne!(k1, k2);

        let h = RuneTestHarness::new(
            (),
            |_, cx| {
                let dark_cx = cx.with_theme(ElTheme::dark());
                col().w_full().padding(16.0).child(
                    Card::new()
                        .key("mod-card")
                        .w(300.0)
                        .body_no_padding()
                        .body_gap(8.0)
                        .body_bg(dark_cx.theme().fill_color_light)
                        .modify_header(|el, _| el.key("mod-card/custom-hdr"))
                        .modify_body(|el, _| el.key("mod-card/custom-body"))
                        .modify_footer(|el, _| el.key("mod-card/custom-ftr"))
                        .header("Header")
                        .body("Body")
                        .footer("Footer")
                        .build(&dark_cx),
                )
            },
            (400.0, 300.0),
        );
        h.assert_no_duplicate_keys();
        let els = h.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("mod-card/custom-hdr")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("mod-card/custom-body")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("mod-card/custom-ftr")));
    }

    #[test]
    fn card_inherits_config_provider_shadow_unless_explicit() {
        let themed = ThemeCfg::new()
            .card_config(CardConfig::new().shadow(CardShadowConfig::Never))
            .resolve();

        let h = RuneTestHarness::new(
            themed,
            |st, cx| {
                let scx = cx.with_theme(st.clone());
                col()
                    .w_full()
                    .gap(12.0)
                    .child(Card::new().key("inh-card").body("Inherited").build(&scx))
                    .child(
                        Card::new()
                            .key("exp-card")
                            .shadow(CardShadow::Always)
                            .body("Explicit")
                            .build(&scx),
                    )
            },
            (400.0, 260.0),
        );
        let els = h.elements();
        assert!(
            els.iter().all(|e| e.key.as_deref() != Some("inh-card/shadow")),
            "Card without explicit shadow must inherit CardShadowConfig::Never"
        );
        assert!(
            els.iter().any(|e| e.key.as_deref() == Some("exp-card/shadow")),
            "Explicit CardShadow::Always must override ConfigProvider"
        );
    }
}
