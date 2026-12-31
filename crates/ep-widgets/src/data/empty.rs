//! Element Plus `2.14.10` `Empty` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/empty/{src/empty.vue,src/img-empty.vue}`,
//! `.ref/element-plus/packages/theme-chalk/src/empty.scss`, and the `$empty` tokens in
//! `.ref/element-plus/packages/theme-chalk/src/{common,dark}/var.scss`.

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::Slot;
use ep_tokens::types::hex;
use rune::{Align, Color, El, Shape, ShapeGradient, col, el, text};

/// Official `$empty['padding']` (`40px 0`) vertical padding in points.
pub const DEFAULT_PADDING_Y: f32 = 40.0;
/// Official `$empty['image-width']` (`160px`) default width in points.
pub const DEFAULT_IMAGE_WIDTH: f32 = 160.0;
/// Official `$empty['description-margin-top']` / `$empty['bottom-margin-top']` (`20px`).
pub const DEFAULT_SECTION_GAP: f32 = 20.0;
/// Intrinsic SVG `viewBox` width of `img-empty.vue`.
const ILLUSTRATION_VIEW_W: f32 = 79.0;
/// Intrinsic SVG `viewBox` height of `img-empty.vue`.
const ILLUSTRATION_VIEW_H: f32 = 86.0;
/// Ground shadow path verbatim from `img-empty.vue`.
const GROUND_SHADOW_PATH: &str = "M39.5,86 C61.3152476,86 79,83.9106622 79,81.3333333 C79,78.7560045 57.3152476,78 35.5,78 C13.6847524,78 0,78.7560045 0,81.3333333 C0,83.9106622 17.6847524,86 39.5,86 Z";

/// Resolved `$empty['fill-color-1..9']` palette matching Element Plus `theme-chalk`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct EmptyPalette {
    fill_1: Color,
    fill_2: Color,
    fill_3: Color,
    fill_4: Color,
    fill_5: Color,
    fill_6: Color,
    fill_7: Color,
    fill_8: Color,
    fill_9: Color,
}

impl EmptyPalette {
    fn for_theme(dark: bool) -> Self {
        if dark {
            // .ref/element-plus/packages/theme-chalk/src/dark/var.scss ($empty)
            Self {
                fill_1: hex(0x4b4b52),
                fill_2: hex(0x36383d),
                fill_3: hex(0x1e1e20),
                fill_4: hex(0x262629),
                fill_5: hex(0x202124),
                fill_6: hex(0x212224),
                fill_7: hex(0x1b1c1f),
                fill_8: hex(0x1c1d1f),
                fill_9: hex(0x18181a),
            }
        } else {
            // .ref/element-plus/packages/theme-chalk/src/common/var.scss ($empty)
            Self {
                fill_1: hex(0xfcfcfd),
                fill_2: hex(0xf8f9fb),
                fill_3: hex(0xf7f8fc),
                fill_4: hex(0xeeeff3),
                fill_5: hex(0xedeef2),
                fill_6: hex(0xe9ebef),
                fill_7: hex(0xe5e7e9),
                fill_8: hex(0xe0e3e9),
                fill_9: hex(0xd5d7de),
            }
        }
    }
}

/// Applies the `img-empty.vue` tilted-card `<g>` transform:
/// `translate(34.5, 31.5) scale(-1, 1) rotate(-25) translate(-34.5, -31.5) translate(7, 10)`.
#[inline]
fn card_transform(p: [f32; 2]) -> [f32; 2] {
    let rad = (-25.0_f32).to_radians();
    let (sin, cos) = rad.sin_cos();
    let x = p[0] + 7.0 - 34.5;
    let y = p[1] + 10.0 - 31.5;
    let rx = x * cos - y * sin;
    let ry = x * sin + y * cos;
    [-rx + 34.5, ry + 31.5]
}

/// Builds the official Element Plus `2.14.10` `img-empty.vue` vector illustration as a pure
/// static [`Shape`] (`0 FPS` idle) tinted with the light or dark `$empty` palette.
pub fn empty_illustration_shape(dark: bool) -> Shape {
    let p = EmptyPalette::for_theme(dark);

    // 2. Back flap: flip Y around y=51.5 (y' = 103 - y).
    let back_flap = [[13.0, 45.0], [53.0, 45.0], [42.0, 58.0], [2.0, 58.0]];

    // 3a. Card top-left flap: flip Y around y=5 (y' = 10 - y), then card_transform.
    let card_left_flap = [
        [0.0, 7.0],
        [18.0, 7.0],
        [23.0, 3.0],
        [5.0, 3.0],
    ]
    .map(card_transform);

    // 3b. Card front face.
    let card_front = [[0.0, 7.0], [38.0, 7.0], [38.0, 43.0], [0.0, 43.0]].map(card_transform);

    // 3c. Card side face: rect (38, 7, 17, 36), flip X around x=46.5 (x' = 93 - x), then card_transform.
    // Because both flip and card_transform are orthogonal/isometric, transforming gradient stops
    // directly preserves exact SVG linearGradient-1 direction and iso-lines.
    let card_side = [[55.0, 7.0], [38.0, 7.0], [38.0, 43.0], [55.0, 43.0]].map(card_transform);
    let g1_start = card_transform([93.0 - (38.0 + 0.388_503_1 * 17.0), 7.0]);
    let g1_end = card_transform([93.0 - (38.0 + 0.611_496_9 * 17.0), 43.0]);
    let g1 = ShapeGradient::linear(g1_start, g1_end, [(0.0, p.fill_1), (1.0, p.fill_4)]);

    // 3d. Card top-right flap: flip X around x=39.5 (x' = 79 - x), then card_transform.
    let card_top_flap = [
        [55.0, 7.0],
        [38.0, 7.0],
        [24.0, 0.0],
        [41.0, 0.0],
    ]
    .map(card_transform);

    // 4. Main box front face with linearGradient-2.
    let g2 = ShapeGradient::linear(
        [13.0, 45.0 + 0.095 * 36.0],
        [53.0, 45.0 + 0.905 * 36.0],
        [(0.0, p.fill_1), (1.0, p.fill_6)],
    );

    // 5b. Right side inner shadow polygon (translated by (53, 45) after flip X around x=12).
    let box_side_shadow = [[70.0, 45.0], [53.0, 45.0], [57.0, 63.0], [70.0, 61.5]];

    // 6. Right front flap: flip X around x=66 (x' = 132 - x).
    let front_right_flap = [[70.0, 45.0], [53.0, 45.0], [62.0, 58.0], [79.0, 58.0]];

    Shape::new()
        .view_box(ILLUSTRATION_VIEW_W, ILLUSTRATION_VIEW_H)
        .fill_svg(GROUND_SHADOW_PATH, p.fill_3)
        .fill(back_flap, p.fill_7)
        .fill(card_left_flap, p.fill_7)
        .fill(card_front, p.fill_5)
        .fill_gradient(card_side, g1)
        .fill(card_top_flap, p.fill_2)
        .rect_gradient([13.0, 45.0, 40.0, 36.0], g2)
        .rect([53.0, 45.0, 17.0, 36.0], p.fill_8)
        .fill(box_side_shadow, p.fill_9)
        .fill(front_right_flap, p.fill_2)
}

/// Element Plus `2.14.10` `Empty` placeholder component (`<el-empty>`).
///
/// Renders a centered illustration (or custom `image` slot), a lazily localized description
/// (`cx.locale().empty.description` by default), and an optional footer `child` slot.
#[derive(Clone, Debug, Default)]
pub struct Empty {
    key: Option<String>,
    description: Option<String>,
    description_slot: Option<Slot>,
    image: Option<Slot>,
    image_size: Option<f32>,
    child: Option<Slot>,
    padding_y: Option<f32>,
}

impl Empty {
    /// Creates a default [`Empty`] placeholder using the active locale's empty description and
    /// `160px` vector box illustration.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the stable element key on the root container.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Overrides the description text. Passing `None` (default) or an empty string falls back
    /// lazily to `cx.locale().empty.description` in [`Self::build`].
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Overrides the description area with a custom `#description` [`Slot`].
    pub fn description_slot(mut self, slot: impl Into<Slot>) -> Self {
        self.description_slot = Some(slot.into());
        self
    }

    /// Replaces the default vector box illustration with a custom `#image` [`Slot`].
    pub fn image(mut self, image: impl Into<Slot>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Sets the image width in points (default `160.0` matching `$empty['image-width']`).
    ///
    /// Non-finite or negative values are clamped to `0.0`.
    pub fn image_size(mut self, size: f32) -> Self {
        self.image_size = Some(if size.is_finite() { size.max(0.0) } else { 0.0 });
        self
    }

    /// Sets optional bottom footer content (`.el-empty__bottom`, `margin-top: 20px`).
    ///
    /// Accepts an [`El`], plain string, or [`Slot::render`] closure via `Into<Slot>`.
    pub fn child(mut self, content: impl Into<Slot>) -> Self {
        self.child = Some(content.into());
        self
    }

    /// Overrides the vertical outer padding (default `40.0`, matching `$empty['padding']`).
    pub fn padding_y(mut self, padding_y: f32) -> Self {
        self.padding_y = Some(if padding_y.is_finite() {
            padding_y.max(0.0)
        } else {
            0.0
        });
        self
    }

    /// Resolves theme tokens, lazy locale copy, and slots into a static `0 FPS` [`El`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let pad_y = self.padding_y.unwrap_or(DEFAULT_PADDING_Y);
        let img_w = self.image_size.unwrap_or(DEFAULT_IMAGE_WIDTH);

        let mut root = col()
            .w_full()
            .min_w(0.0)
            .py(pad_y)
            .gap(DEFAULT_SECTION_GAP)
            .center()
            .role("status");

        let desc_key = self.key.as_deref().map(|k| format!("{k}-description"));
        let img_key = self.key.as_deref().map(|k| format!("{k}-image"));
        let bottom_key = self.key.as_deref().map(|k| format!("{k}-bottom"));
        if let Some(k) = self.key {
            root = root.key(k);
        }

        // Image area (.el-empty__image)
        let mut image_el = match self.image {
            Some(slot) => el()
                .w(img_w)
                .center()
                .child(slot.render_styled(cx, theme.font_base(), theme.text_color_secondary)),
            None => {
                let img_h = img_w * (ILLUSTRATION_VIEW_H / ILLUSTRATION_VIEW_W);
                el().w(img_w)
                    .h(img_h)
                    .shrink_by(0.0)
                    .inert()
                    .shape(empty_illustration_shape(theme.dark))
            }
        };
        if let Some(k) = img_key {
            image_el = image_el.key(k);
        }
        root = root.child(image_el);

        // Description area (.el-empty__description)
        let mut desc_wrap = match self.description_slot {
            Some(slot) => col().w_full().min_w(0.0).items_center().child(slot.render_styled(
                cx,
                theme.font_base(),
                theme.text_color_secondary,
            )),
            None => {
                let resolved = match self.description.as_deref() {
                    Some(s) if !s.is_empty() => s.to_owned(),
                    _ => cx.locale().empty.description.clone(),
                };
                col().w_full().min_w(0.0).items_center().child(
                    text(resolved)
                        .font(theme.font_base())
                        .color(theme.text_color_secondary)
                        .wrap()
                        .align(Align::Center),
                )
            }
        };
        if let Some(k) = desc_key {
            desc_wrap = desc_wrap.key(k);
        }
        root = root.child(desc_wrap);

        // Optional footer slot (.el-empty__bottom)
        if let Some(footer_slot) = self.child {
            let mut footer = col()
                .w_full()
                .min_w(0.0)
                .items_center()
                .child(footer_slot.render_el(cx));
            if let Some(k) = bottom_key {
                footer = footer.key(k);
            }
            root = root.child(footer);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    use super::*;

    #[test]
    fn default_illustration_respects_light_and_dark_empty_palettes() {
        let light_palette = EmptyPalette::for_theme(false);
        let dark_palette = EmptyPalette::for_theme(true);
        assert_eq!(light_palette.fill_1, hex(0xfcfcfd));
        assert_eq!(light_palette.fill_9, hex(0xd5d7de));
        assert_eq!(dark_palette.fill_1, hex(0x4b4b52));
        assert_eq!(dark_palette.fill_9, hex(0x18181a));
        assert_ne!(light_palette, dark_palette);

        let light_shape = empty_illustration_shape(false);
        let dark_shape = empty_illustration_shape(true);
        assert!(!light_shape.is_empty());
        assert!(!dark_shape.is_empty());
        assert_eq!(light_shape.view_box, Some([79.0, 86.0]));
        assert_eq!(dark_shape.view_box, Some([79.0, 86.0]));
        assert_ne!(light_shape, dark_shape);
    }

    #[test]
    fn lazy_locale_description_and_explicit_override_work() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| {
                col()
                    .key("empty-locale-host")
                    .w_full()
                    .child(Empty::new().key("empty-default").build(ui))
                    .child(Empty::new().key("empty-blank").description("").build(ui))
                    .child(
                        Empty::new()
                            .key("empty-custom")
                            .description("Custom copy")
                            .build(ui),
                    )
            },
            (480.0, 800.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert_eq!(h.next_wake(), None, "Empty must remain 0 FPS idle");
        assert!(!h.animating(), "Empty must not schedule animations");

        let has_text = |harness: &RuneTestHarness<()>, expected: &str| {
            harness
                .elements()
                .iter()
                .filter(|e| e.text.as_deref() == Some(expected))
                .count()
        };
        assert_eq!(has_text(&h, "No Data"), 2);
        assert_eq!(has_text(&h, "Custom copy"), 1);

        h.set_locale(ElLocale::zh_cn());
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(has_text(&h, "暂无数据"), 2);
        assert_eq!(has_text(&h, "No Data"), 0);
        assert_eq!(has_text(&h, "Custom copy"), 1);
    }

    #[test]
    fn image_size_custom_image_description_slot_and_footer_work() {
        let mut h = RuneTestHarness::new(
            0usize,
            |clicks, ui| {
                col()
                    .key("empty-slots-host")
                    .w_full()
                    .child(Empty::new().key("empty-sized").image_size(200.0).build(ui))
                    .child(Empty::new().key("empty-neg").image_size(-12.0).build(ui))
                    .child(
                        Empty::new()
                            .key("empty-custom-img")
                            .image(el().key("custom-img-node").size(80.0, 80.0))
                            .description_slot(text("Slot description").key("custom-desc-node"))
                            .child(
                                el().key("footer-action")
                                    .size(100.0, 32.0)
                                    .on_press(|c: &mut usize| *c += 1)
                                    .child(text(format!("Clicks: {clicks}")).key("footer-lbl")),
                            )
                            .build(ui),
                    )
            },
            (480.0, 900.0),
        );
        h.pump_frames(2, 1.0 / 60.0);
        h.assert_no_duplicate_keys();
        assert_eq!(h.next_wake(), None);

        let sized = h
            .presented("empty-sized-image")
            .expect("sized image container must exist")
            .0;
        assert!((sized[2] - 200.0).abs() < 0.5);
        assert!((sized[3] - 200.0 * (86.0 / 79.0)).abs() < 0.5);

        let neg = h
            .presented("empty-neg-image")
            .expect("negative-clamped image container must exist")
            .0;
        assert!(neg[2].abs() < 0.5);
        assert!(neg[3].abs() < 0.5);

        assert!(h.find("custom-img-node").is_some());
        assert_eq!(
            h.elements()
                .iter()
                .find(|e| e.key.as_deref() == Some("custom-desc-node"))
                .and_then(|e| e.text.as_deref()),
            Some("Slot description")
        );
        assert!(h.find("empty-custom-img-bottom").is_some());

        h.click_key("footer-action");
        h.pump_frames(2, 1.0 / 60.0);
        assert_eq!(*h.state(), 1);
        assert_eq!(
            h.elements()
                .iter()
                .find(|e| e.key.as_deref() == Some("footer-lbl"))
                .and_then(|e| e.text.as_deref()),
            Some("Clicks: 1")
        );
    }

    #[test]
    fn dark_theme_renders_cleanly_at_zero_fps_idle() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| Empty::new().key("empty-dark").build(ui),
            (400.0, 360.0),
        );
        h.set_dark(true);
        h.pump_until_idle(1.0 / 60.0, 30);
        h.assert_no_duplicate_keys();
        assert!(h.theme().dark);
        assert!(h.find("empty-dark-image").is_some());
        assert!(h.find("empty-dark-description").is_some());
        assert_eq!(h.next_wake(), None);
        assert!(!h.animating());
    }
}
