//! Element Plus `2.14.10` `Avatar` and `AvatarGroup` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/avatar/`,
//! `.ref/element-plus/packages/theme-chalk/src/avatar.scss`, and
//! `.ref/element-plus/packages/theme-chalk/src/avatar-group.scss`.
//!
//! Official SCSS defaults from `packages/theme-chalk/src/common/var.scss`:
//! - `avatar.text-color`: `--el-color-white` (`theme.color_white`)
//! - `avatar.bg-color`: `--el-text-color-disabled` (`theme.text_color_disabled`)
//! - `avatar.text-size`: `14px`
//! - `avatar.icon-size`: `18px`
//! - `avatar.border-radius`: `--el-border-radius-base` (`4px`)
//! - `avatar-size`: `large = 56px`, `default = 40px`, `small = 24px`
//! - `avatar-group.item-gap`: `-8px`
//! - `avatar-group.collapse-item-gap`: `4px`
//!
//! Strictly depends only on `ep_primitives`, `ep_tokens`, and `rune` (`data = ["basic"]`).

use ep_primitives::context::UiCtx;
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{IconSource, PopperFrame, PopupTriggerController, PopupTriggerMode};
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Effect, Placement};
use rune::{Color, El, Pixels, SurfaceFit, TextStyle, el, row, text};

/// Official Element Plus `large` avatar diameter (`56px`).
pub const AVATAR_SIZE_LARGE: f32 = 56.0;
/// Official Element Plus `default` avatar diameter (`40px`).
pub const AVATAR_SIZE_DEFAULT: f32 = 40.0;
/// Official Element Plus `small` avatar diameter (`24px`).
pub const AVATAR_SIZE_SMALL: f32 = 24.0;
/// Official Element Plus avatar text font size (`14px`).
pub const AVATAR_TEXT_SIZE: f32 = 14.0;
/// Official Element Plus avatar icon font size (`18px`).
pub const AVATAR_ICON_SIZE: f32 = 18.0;
/// Official Element Plus `avatar-group` horizontal overlap gap (`-8px`).
pub const AVATAR_GROUP_ITEM_GAP: f32 = -8.0;
/// Official Element Plus `avatar-group__collapse-avatars` tooltip item gap (`4px`).
pub const AVATAR_GROUP_COLLAPSE_ITEM_GAP: f32 = 4.0;

/// Avatar silhouette matching Element Plus `AvatarProps['shape']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarShape {
    /// Circular avatar (`border-radius: 50%`).
    #[default]
    Circle,
    /// Rounded square avatar (`border-radius: --el-border-radius-base`).
    Square,
}

impl AvatarShape {
    /// Canonical Element Plus shape keyword (`"circle"` or `"square"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Square => "square",
        }
    }
}

/// Avatar size matching Element Plus `AvatarProps['size']` (`number | ComponentSize`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AvatarSize {
    /// `56px` (`$avatar-size.large`).
    Large,
    /// `40px` (`$avatar-size.default`).
    #[default]
    Default,
    /// `24px` (`$avatar-size.small`).
    Small,
    /// Explicit diameter in logical pixels.
    Px(f32),
}

impl AvatarSize {
    /// Resolves this size to logical pixels (non-finite or negative `Px` values safely clamp).
    pub fn px(self) -> f32 {
        match self {
            Self::Large => AVATAR_SIZE_LARGE,
            Self::Default => AVATAR_SIZE_DEFAULT,
            Self::Small => AVATAR_SIZE_SMALL,
            Self::Px(v) if v.is_finite() => v.max(0.0),
            Self::Px(_) => AVATAR_SIZE_DEFAULT,
        }
    }
}

impl From<ComponentSize> for AvatarSize {
    fn from(size: ComponentSize) -> Self {
        match size {
            ComponentSize::Large => Self::Large,
            ComponentSize::Default => Self::Default,
            ComponentSize::Small => Self::Small,
        }
    }
}

impl From<f32> for AvatarSize {
    fn from(px: f32) -> Self {
        Self::Px(px)
    }
}

impl From<u32> for AvatarSize {
    fn from(px: u32) -> Self {
        Self::Px(px as f32)
    }
}

/// Image object-fit policy matching Element Plus `AvatarProps['fit']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarFit {
    /// Stretches each axis independently to fill the container (`object-fit: fill`).
    Fill,
    /// Scales uniformly so the whole image is visible (`object-fit: contain`).
    Contain,
    /// Scales uniformly to cover the container, cropping overflow (`object-fit: cover`).
    #[default]
    Cover,
    /// Draws the image at its intrinsic 1:1 pixel size (`object-fit: none`).
    None,
    /// Like `Contain` when larger than the box, otherwise `None` (`object-fit: scale-down`).
    ScaleDown,
}

impl AvatarFit {
    /// Canonical CSS `object-fit` keyword.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Contain => "contain",
            Self::Cover => "cover",
            Self::None => "none",
            Self::ScaleDown => "scale-down",
        }
    }

    /// Converts to Rune `(SurfaceFit, unscaled)` for an image of `image_size` inside a square
    /// box of `box_size` logical pixels.
    pub fn to_surface_fit(self, image_size: Option<(u32, u32)>, box_size: f32) -> (SurfaceFit, bool) {
        match self {
            Self::Fill => (SurfaceFit::Stretch, false),
            Self::Contain => (SurfaceFit::Fit, false),
            Self::Cover => (SurfaceFit::Fill, false),
            Self::None => (SurfaceFit::Fit, true),
            Self::ScaleDown => {
                let fits_unscaled = image_size.is_some_and(|(w, h)| {
                    (w as f32) <= box_size && (h as f32) <= box_size
                });
                (SurfaceFit::Fit, fits_unscaled)
            }
        }
    }
}

/// Per-key load-error state stored in [`ep_primitives::store::WidgetStore`] so changing `src` or
/// `src_set` automatically clears a prior load failure (matching `avatar.vue`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct AvatarLoadState {
    last_src: String,
    last_src_set: String,
    failed: bool,
}

/// Element Plus `Avatar` builder (`<el-avatar>`).
pub struct Avatar {
    key: Option<String>,
    size: Option<AvatarSize>,
    shape: Option<AvatarShape>,
    icon: Option<IconSource>,
    src: String,
    src_set: String,
    alt: Option<String>,
    fit: AvatarFit,
    pixels: Option<Pixels>,
    bg_color: Option<Color>,
    text_color: Option<Color>,
    text_size: Option<f32>,
    icon_size: Option<f32>,
    label: Option<String>,
    content_text: Option<String>,
    fallback_child: Option<El>,
    load_error: Option<bool>,
    group_border_color: Option<Color>,
}

impl Default for Avatar {
    fn default() -> Self {
        Self::new()
    }
}

impl Avatar {
    /// Creates a default empty [`Avatar`] (`40px` `Circle`, `Cover` fit).
    pub fn new() -> Self {
        Self {
            key: None,
            size: None,
            shape: None,
            icon: None,
            src: String::new(),
            src_set: String::new(),
            alt: None,
            fit: AvatarFit::Cover,
            pixels: None,
            bg_color: None,
            text_color: None,
            text_size: None,
            icon_size: None,
            label: None,
            content_text: None,
            fallback_child: None,
            load_error: None,
            group_border_color: None,
        }
    }

    /// Sets the stable element key (also scopes `WidgetStore` load-error tracking).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the avatar size (`Large`, `Default`, `Small`, or `Px(f32)`).
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Convenience shortcut for [`AvatarSize::Px`].
    pub fn size_px(self, px: f32) -> Self {
        self.size(AvatarSize::Px(px))
    }

    /// Sets the avatar silhouette (`Circle` or `Square`).
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Sets the icon representation (rendered when no valid image is active).
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the image URL source (`AvatarProps['src']`).
    pub fn src(mut self, src: impl Into<String>) -> Self {
        self.src = src.into();
        self
    }

    /// Sets the native `srcSet` attribute string (`AvatarProps['srcSet']`).
    pub fn src_set(mut self, src_set: impl Into<String>) -> Self {
        self.src_set = src_set.into();
        self
    }

    /// Sets the image `alt` text / accessible label (`AvatarProps['alt']`).
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// Sets how an image fits its avatar container (`AvatarProps['fit']`).
    pub fn fit(mut self, fit: AvatarFit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets an in-memory GPU [`Pixels`] buffer for native image rendering.
    pub fn pixels(mut self, pixels: Pixels) -> Self {
        self.pixels = Some(pixels);
        self
    }

    /// Overrides the avatar background fill (`--el-avatar-bg-color`).
    pub fn bg_color(mut self, color: Color) -> Self {
        self.bg_color = Some(color);
        self
    }

    /// Overrides the avatar icon/text foreground color (`--el-avatar-text-color`).
    pub fn text_color(mut self, color: Color) -> Self {
        self.text_color = Some(color);
        self
    }

    /// Overrides text font size in logical pixels (default `14px`).
    pub fn text_size(mut self, size: f32) -> Self {
        self.text_size = Some(size.max(1.0));
        self
    }

    /// Overrides icon size in logical pixels (default `18px`).
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = Some(size.max(1.0));
        self
    }

    /// Overrides the accessible label on the outer avatar element.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets text content rendered when no image or icon is displayed.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.content_text = Some(text.into());
        self
    }

    /// Sets a custom fallback slot element (rendered when image fails or is absent and no icon
    /// is provided, mirroring `<el-avatar><img ... /></el-avatar>`).
    pub fn child(mut self, child: El) -> Self {
        self.fallback_child = Some(child);
        self
    }

    /// Explicitly controls image load-error fallback state (`Some(true)` shows fallback content;
    /// `Some(false)` keeps the primary image active; `None` uses `WidgetStore` state keyed by
    /// `self.key`).
    pub fn load_error(mut self, failed: bool) -> Self {
        self.load_error = Some(failed);
        self
    }

    /// Marks the keyed avatar's image load state as failed or recovered inside [`UiCtx::store()`].
    pub fn set_load_error(cx: &UiCtx, key: &str, failed: bool) {
        cx.store()
            .update(cx.scope(), key, AvatarLoadState::default, |st| {
                st.failed = failed;
            });
    }

    /// Returns whether the keyed avatar is currently marked as failed in [`UiCtx::store()`].
    pub fn is_load_error(cx: &UiCtx, key: &str) -> bool {
        cx.store()
            .get::<AvatarLoadState>(cx.scope(), key)
            .is_some_and(|st| st.failed)
    }

    fn resolve_load_error(&self, cx: &UiCtx) -> bool {
        let Some(ref key) = self.key else {
            return self.load_error.unwrap_or(false);
        };
        let store = cx.store();
        let scope = cx.scope();
        let prev = store.get::<AvatarLoadState>(scope, key);
        let source_changed = prev
            .as_ref()
            .is_some_and(|st| st.last_src != self.src || st.last_src_set != self.src_set);

        let effective_failed = if let Some(explicit) = self.load_error {
            explicit
        } else if source_changed {
            false
        } else {
            prev.as_ref().is_some_and(|st| st.failed)
        };

        let needs_write = match prev {
            None => self.load_error.is_some() || !self.src.is_empty() || !self.src_set.is_empty(),
            Some(ref st) => source_changed || st.failed != effective_failed,
        };
        if needs_write {
            store.set(
                scope,
                key,
                AvatarLoadState {
                    last_src: self.src.clone(),
                    last_src_set: self.src_set.clone(),
                    failed: effective_failed,
                },
            );
        }
        effective_failed
    }

    fn build_with_defaults(
        mut self,
        cx: &UiCtx,
        default_size: Option<AvatarSize>,
        default_shape: Option<AvatarShape>,
        group_border: Option<Color>,
    ) -> El {
        if self.size.is_none() {
            self.size = default_size;
        }
        if self.shape.is_none() {
            self.shape = default_shape;
        }
        if self.group_border_color.is_none() {
            self.group_border_color = group_border;
        }
        self.build(cx)
    }

    /// Builds the avatar element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self.size.unwrap_or_default().px();
        let shape = self.shape.unwrap_or_default();
        let bg = self.bg_color.unwrap_or(theme.text_color_disabled);
        let fg = self.text_color.unwrap_or(theme.color_white);
        let has_error = self.resolve_load_error(cx);
        let has_src = !self.src.is_empty() || !self.src_set.is_empty();
        let show_image = (self.pixels.is_some() || has_src) && !has_error;

        let border_color = self.group_border_color;
        let is_ring_circle = shape == AvatarShape::Circle && border_color.is_some();
        let ring_w = if is_ring_circle {
            1.0_f32.min(size * 0.25)
        } else {
            0.0
        };
        let inner_size = (size - ring_w * 2.0).max(0.0);
        let outer_radius = resolve_radius(shape, size, theme);
        let inner_radius = resolve_radius(shape, inner_size, theme);

        let a11y_label = self
            .label
            .clone()
            .or_else(|| self.alt.clone())
            .or_else(|| self.content_text.clone());
        let outer_key = self.key;
        let content = build_avatar_content(
            cx,
            show_image,
            inner_size,
            inner_radius,
            fg,
            self.fit,
            self.pixels,
            self.src,
            self.src_set,
            self.icon,
            self.icon_size,
            self.fallback_child,
            self.content_text,
            self.text_size,
        );

        let mut outer = if let (true, Some(bc)) = (is_ring_circle, border_color) {
            // Even-parity concentric borderless disks avoid circular border aliasing in Rune.
            let inner = el()
                .size(inner_size, inner_size)
                .radius(inner_radius)
                .fill(bg)
                .center()
                .clip_x()
                .clip_y()
                .child(content);
            el().size(size, size)
                .radius(outer_radius)
                .fill(bc)
                .center()
                .shrink_by(0.0)
                .child(inner)
        } else {
            let mut node = el()
                .size(size, size)
                .radius(outer_radius)
                .fill(bg)
                .center()
                .shrink_by(0.0)
                .clip_x()
                .clip_y();
            if let Some(bc) = border_color {
                node = node.border(1.0, bc).border_layout();
            }
            node.child(content)
        };

        if show_image {
            outer = outer.role("img");
        }
        if let Some(lbl) = a11y_label {
            outer = outer.label(lbl);
        }
        if let Some(key) = outer_key {
            outer = outer.key(key);
        }
        outer
    }
}

#[allow(clippy::too_many_arguments)]
fn build_avatar_content(
    cx: &UiCtx,
    show_image: bool,
    inner_size: f32,
    inner_radius: f32,
    fg: Color,
    fit: AvatarFit,
    pixels: Option<Pixels>,
    src: String,
    src_set: String,
    icon: Option<IconSource>,
    icon_size: Option<f32>,
    fallback_child: Option<El>,
    content_text: Option<String>,
    text_size: Option<f32>,
) -> El {
    let theme = cx.theme();
    if show_image {
        let img_size = pixels.as_ref().map(Pixels::size);
        let (surface_fit, unscaled) = fit.to_surface_fit(img_size, inner_size);
        if let Some(ref px) = pixels {
            return el()
                .size(inner_size, inner_size)
                .radius(inner_radius)
                .pixels_fit(px, surface_fit)
                .surface_unscaled(unscaled);
        }
        let url = if !src.is_empty() { src } else { src_set };
        return el()
            .size(inner_size, inner_size)
            .radius(inner_radius)
            .web_image_fit(url, surface_fit)
            .surface_unscaled(unscaled);
    }

    if let Some(icon_src) = icon {
        let icon_sz = icon_size.unwrap_or(AVATAR_ICON_SIZE);
        return ElIcon::new(icon_src).size(icon_sz).color(fg).build(cx);
    }

    if let Some(child) = fallback_child {
        return child;
    }

    if let Some(txt) = content_text {
        let txt_sz = text_size.unwrap_or(AVATAR_TEXT_SIZE);
        let lh_px = (txt_sz * 1.25).round().max(12.0);
        return text(txt)
            .font(TextStyle::new(txt_sz, theme.font_weight_primary).lh(lh_px))
            .color(fg)
            .truncate();
    }

    el().size(0.0, 0.0)
}

fn resolve_radius(shape: AvatarShape, size: f32, theme: &ElTheme) -> f32 {
    match shape {
        AvatarShape::Circle => (size * 0.5).max(0.0),
        AvatarShape::Square => theme.border_radius_base,
    }
}

/// Element Plus `AvatarGroup` builder (`<el-avatar-group>`).
pub struct AvatarGroup {
    key: Option<String>,
    size: Option<AvatarSize>,
    shape: Option<AvatarShape>,
    collapse_avatars: bool,
    collapse_avatars_tooltip: bool,
    max_collapse_avatars: usize,
    effect: Effect,
    placement: Placement,
    collapse_bg_color: Option<Color>,
    collapse_text_color: Option<Color>,
    collapse_border_color: Option<Color>,
    item_gap: f32,
    collapse_item_gap: f32,
    avatars: Vec<Avatar>,
    children: Vec<El>,
}

impl Default for AvatarGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl AvatarGroup {
    /// Creates an empty [`AvatarGroup`] with official defaults (`max_collapse_avatars = 1`,
    /// `effect = Light`, `placement = Top`, `item_gap = -8px`, `collapse_item_gap = 4px`).
    pub fn new() -> Self {
        Self {
            key: None,
            size: None,
            shape: None,
            collapse_avatars: false,
            collapse_avatars_tooltip: false,
            max_collapse_avatars: 1,
            effect: Effect::Light,
            placement: Placement::Top,
            collapse_bg_color: None,
            collapse_text_color: None,
            collapse_border_color: None,
            item_gap: AVATAR_GROUP_ITEM_GAP,
            collapse_item_gap: AVATAR_GROUP_COLLAPSE_ITEM_GAP,
            avatars: Vec::new(),
            children: Vec::new(),
        }
    }

    /// Sets the stable element key (also scopes hover tooltip state in [`UiCtx::store()`]).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Controls default size for avatars in this group.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Controls default shape for avatars in this group.
    pub fn shape(mut self, shape: AvatarShape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// Enables collapsing excess avatars into a `+ N` summary avatar.
    pub fn collapse_avatars(mut self, collapse: bool) -> Self {
        self.collapse_avatars = collapse;
        self
    }

    /// Shows collapsed avatars inside a hover tooltip when `collapse_avatars` is enabled.
    pub fn collapse_avatars_tooltip(mut self, show_tooltip: bool) -> Self {
        self.collapse_avatars_tooltip = show_tooltip;
        self
    }

    /// Maximum number of visible avatars before collapsing (official default `1`).
    pub fn max_collapse_avatars(mut self, max: usize) -> Self {
        self.max_collapse_avatars = max;
        self
    }

    /// Tooltip theme (`Effect::Light` default or `Effect::Dark`).
    pub fn effect(mut self, effect: Effect) -> Self {
        self.effect = effect;
        self
    }

    /// Tooltip placement relative to the collapse avatar (default `Placement::Top`).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Custom background color for the `+ N` collapse avatar (maps `collapse-style`).
    pub fn collapse_bg_color(mut self, color: Color) -> Self {
        self.collapse_bg_color = Some(color);
        self
    }

    /// Custom text color for the `+ N` collapse avatar (maps `collapse-class`).
    pub fn collapse_text_color(mut self, color: Color) -> Self {
        self.collapse_text_color = Some(color);
        self
    }

    /// Custom border color for the `+ N` collapse avatar.
    pub fn collapse_border_color(mut self, color: Color) -> Self {
        self.collapse_border_color = Some(color);
        self
    }

    /// Horizontal gap between adjacent avatars in the group (default `-8px`).
    pub fn item_gap(mut self, gap: f32) -> Self {
        self.item_gap = if gap.is_finite() { gap } else { AVATAR_GROUP_ITEM_GAP };
        self
    }

    /// Horizontal gap between avatars inside the collapse tooltip (default `4px`).
    pub fn collapse_item_gap(mut self, gap: f32) -> Self {
        self.collapse_item_gap = if gap.is_finite() {
            gap.max(0.0)
        } else {
            AVATAR_GROUP_COLLAPSE_ITEM_GAP
        };
        self
    }

    /// Appends an [`Avatar`] builder that inherits the group's `size`, `shape`, and border ring.
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// Appends multiple [`Avatar`] builders that inherit the group's defaults.
    pub fn avatars(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// Appends a pre-built child element.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple pre-built child elements.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the avatar group using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let group_border = theme.border_color_extra_light;
        let group_key = self.key.clone().unwrap_or_else(|| "ep-avatar-group".to_owned());

        let use_avatars = !self.avatars.is_empty();
        let total = if use_avatars {
            self.avatars.len() + self.children.len()
        } else {
            self.children.len()
        };
        let should_collapse = self.collapse_avatars && total > self.max_collapse_avatars;

        let mut visible_els: Vec<El> = Vec::new();
        let mut hidden_els: Vec<El> = Vec::new();

        if use_avatars {
            for (idx, av) in self.avatars.into_iter().enumerate() {
                let built = av.build_with_defaults(cx, self.size, self.shape, Some(group_border));
                if should_collapse && idx >= self.max_collapse_avatars {
                    hidden_els.push(built);
                } else {
                    visible_els.push(built);
                }
            }
            for raw in self.children {
                let idx = visible_els.len() + hidden_els.len();
                if should_collapse && idx >= self.max_collapse_avatars {
                    hidden_els.push(raw);
                } else {
                    visible_els.push(raw);
                }
            }
        } else {
            for (idx, raw) in self.children.into_iter().enumerate() {
                if should_collapse && idx >= self.max_collapse_avatars {
                    hidden_els.push(raw);
                } else {
                    visible_els.push(raw);
                }
            }
        }

        let mut ordered_visible: Vec<El> = Vec::with_capacity(visible_els.len() + usize::from(should_collapse));
        for (i, item) in visible_els.into_iter().enumerate() {
            ordered_visible.push(if i > 0 { item.ml(self.item_gap) } else { item });
        }

        if should_collapse {
            let hidden_count = hidden_els.len();
            let trigger_key = format!("{group_key}/collapse-trigger");
            let mut collapse_av = Avatar::new()
                .text(format!("+ {hidden_count}"))
                .label(format!("+ {hidden_count}"));
            if self.collapse_avatars_tooltip {
                collapse_av = collapse_av.key(trigger_key.clone());
            }
            if let Some(bg) = self.collapse_bg_color {
                collapse_av = collapse_av.bg_color(bg);
            }
            if let Some(fg) = self.collapse_text_color {
                collapse_av = collapse_av.text_color(fg);
            }
            let mut collapse_el = collapse_av.build_with_defaults(
                cx,
                self.size,
                self.shape,
                Some(self.collapse_border_color.unwrap_or(group_border)),
            );

            if self.collapse_avatars_tooltip && !hidden_els.is_empty() {
                let ctrl = PopupTriggerController::new(trigger_key.clone())
                    .mode(PopupTriggerMode::Hover)
                    .mouse_enter_delay(0.08)
                    .mouse_leave_delay(0.10);
                let is_open = ctrl.is_open(cx, None);
                collapse_el = ctrl.attach_trigger(cx, collapse_el, is_open, false);

                if is_open {
                    let (tip_bg, tip_border) = match self.effect {
                        Effect::Dark => (theme.text_color_primary, theme.text_color_primary),
                        Effect::Light => (theme.bg_color_overlay, theme.border_color_light),
                    };
                    let tip_body = row()
                        .gap(self.collapse_item_gap)
                        .center_y()
                        .children(hidden_els);
                    let card = PopperFrame::new(
                        format!("{group_key}/collapse-tooltip"),
                        trigger_key.clone(),
                    )
                    .role("tooltip")
                    .placement(self.placement)
                    .gap(8.0)
                    .padding(8.0)
                    .bg(tip_bg)
                    .border(1.0, tip_border)
                    .arrow(true)
                    .anchored(false)
                    .no_focus_return()
                    .child(tip_body)
                    .build(cx);
                    let (side, align) = self.placement.to_side_align();
                    let bridged = ctrl.wrap_popup_hover_bridge(
                        cx,
                        format!("{group_key}/collapse-bridge"),
                        trigger_key,
                        side,
                        align,
                        8.0,
                        false,
                        card,
                    );
                    cx.push_popup(bridged);
                }
            }

            if !ordered_visible.is_empty() {
                collapse_el = collapse_el.ml(self.item_gap);
            }
            ordered_visible.push(collapse_el);
        }

        let mut container = row()
            .w_fit()
            .center_y()
            .role("group")
            .children(ordered_visible);
        if let Some(key) = self.key {
            container = container.key(key);
        }
        container
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use ep_primitives::app_root::{ElApp, configure_cx};
    use ep_primitives::core_icons::USER_FILLED;
    use ep_primitives::host::HeadlessHost;
    use ep_primitives::store::WidgetStore;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ConfigProvider;
    use ep_tokens::types::hex;
    use rune::{Cx, Env, Runtime, col};

    use super::*;

    fn sample_pixels(w: u32, h: u32) -> Pixels {
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                rgba.push(((x * 255) / w.max(1)) as u8);
                rgba.push(((y * 255) / h.max(1)) as u8);
                rgba.push(180);
                rgba.push(255);
            }
        }
        Pixels::from_rgba(w, h, rgba)
    }

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .rect
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements()
            .into_iter()
            .any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
        let steps = ((total_secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(total_secs) / (steps as f64);
        for _ in 0..steps {
            rt.frame(dt);
        }
    }

    #[test]
    fn avatar_sizes_shapes_and_fit_mappings() {
        assert_eq!(AvatarSize::Large.px(), 56.0);
        assert_eq!(AvatarSize::Default.px(), 40.0);
        assert_eq!(AvatarSize::Small.px(), 24.0);
        assert_eq!(AvatarSize::Px(50.0).px(), 50.0);
        assert_eq!(AvatarSize::Px(-10.0).px(), 0.0);
        assert_eq!(AvatarSize::Px(f32::NAN).px(), AVATAR_SIZE_DEFAULT);

        assert_eq!(AvatarFit::Fill.to_surface_fit(None, 100.0), (SurfaceFit::Stretch, false));
        assert_eq!(AvatarFit::Contain.to_surface_fit(None, 100.0), (SurfaceFit::Fit, false));
        assert_eq!(AvatarFit::Cover.to_surface_fit(None, 100.0), (SurfaceFit::Fill, false));
        assert_eq!(AvatarFit::None.to_surface_fit(None, 100.0), (SurfaceFit::Fit, true));
        assert_eq!(
            AvatarFit::ScaleDown.to_surface_fit(Some((64, 64)), 100.0),
            (SurfaceFit::Fit, true)
        );
        assert_eq!(
            AvatarFit::ScaleDown.to_surface_fit(Some((160, 100)), 100.0),
            (SurfaceFit::Fit, false)
        );

        struct State {
            store: WidgetStore,
        }
        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let px = sample_pixels(32, 32);
            let body = col()
                .padding(12.0)
                .gap(8.0)
                .child(Avatar::new().key("av-default").text("user").build(&ui_cx))
                .child(Avatar::new().key("av-small").size(AvatarSize::Small).icon(&USER_FILLED).build(&ui_cx))
                .child(
                    Avatar::new()
                        .key("av-large-sq")
                        .size(AvatarSize::Large)
                        .shape(AvatarShape::Square)
                        .pixels(px)
                        .build(&ui_cx),
                )
                .child(Avatar::new().key("av-50").size_px(50.0).build(&ui_cx));
            ElApp::new(body).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (320.0, 280.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert_eq!(rect_of(&rt, "av-default")[2], 40.0);
        assert_eq!(rect_of(&rt, "av-default")[3], 40.0);
        assert_eq!(rect_of(&rt, "av-small")[2], 24.0);
        assert_eq!(rect_of(&rt, "av-large-sq")[2], 56.0);
        assert_eq!(rect_of(&rt, "av-50")[2], 50.0);
    }

    #[test]
    fn avatar_fallback_resets_when_src_changes() {
        struct State {
            src: &'static str,
            store: WidgetStore,
        }
        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let av = Avatar::new()
                .key("av-err")
                .size_px(60.0)
                .src(s.src)
                .text("fallback")
                .build(&ui_cx);
            ElApp::new(col().padding(12.0).child(av)).build(&ui_cx)
        }

        let store = WidgetStore::new();
        let mut rt = Runtime::new(
            State {
                src: "https://empty",
                store: store.clone(),
            },
            view,
            (200.0, 120.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        rt.update(|_, tx| {
            store.update("", "av-err", AvatarLoadState::default, |st| {
                st.failed = true;
            });
            tx.instant();
        });
        rt.frame(0.016);
        assert!(
            rt.elements()
                .iter()
                .any(|e| !e.exiting && e.text.as_deref() == Some("fallback"))
        );

        rt.update(|s, _| s.src = "https://example.com/ok.png");
        rt.frame(0.016);
        let st = store
            .get::<AvatarLoadState>("", "av-err")
            .expect("load state present");
        assert!(!st.failed);
        assert_eq!(st.last_src, "https://example.com/ok.png");
    }

    #[test]
    fn avatar_group_collapse_and_hover_tooltip() {
        struct State {
            store: WidgetStore,
        }
        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let theme = ConfigProvider::new().motion(false).resolve();
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let group = AvatarGroup::new()
                .key("grp")
                .collapse_avatars(true)
                .max_collapse_avatars(2)
                .collapse_avatars_tooltip(true)
                .collapse_bg_color(hex(0xD9ECFF))
                .collapse_text_color(hex(0x409EFF))
                .avatars((0..5).map(|i| Avatar::new().key(format!("grp-av-{i}")).text(format!("U{i}"))))
                .build(&ui_cx);
            ElApp::new(col().padding(80.0).child(group)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State {
                store: WidgetStore::new(),
            },
            view,
            (400.0, 260.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert!(has_key(&rt, "grp-av-0"));
        assert!(has_key(&rt, "grp-av-1"));
        assert!(!has_key(&rt, "grp-av-2"));
        assert!(has_key(&rt, "grp/collapse-trigger"));

        let r0 = rect_of(&rt, "grp-av-0");
        let r1 = rect_of(&rt, "grp-av-1");
        assert!(
            r1[0] < r0[0] + r0[2],
            "expected -8px overlap: r0={r0:?}, r1={r1:?}"
        );

        let rt_trig = rect_of(&rt, "grp/collapse-trigger");
        rt.pointer_move(rt_trig[0] + rt_trig[2] * 0.5, rt_trig[1] + rt_trig[3] * 0.5);
        step_time(&mut rt, 0.14);
        assert!(has_key(&rt, "grp/collapse-tooltip"));
        assert!(has_key(&rt, "grp-av-2"));
        assert!(has_key(&rt, "grp-av-4"));

        rt.pointer_move(10.0, 10.0);
        step_time(&mut rt, 0.16);
        assert!(!has_key(&rt, "grp/collapse-tooltip"));
    }
}
