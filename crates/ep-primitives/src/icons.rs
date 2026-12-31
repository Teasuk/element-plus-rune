//! Core Element Plus icon component (`ElIcon`), size presets, and core icon statics.

pub use crate::core_icons::*;

use ep_tokens::types::relative_luminance;
use rune::{AnimPlayback, Color, El, LoopSpec, el};

use crate::context::UiCtx;
use crate::primitives::IconSource;

/// Baseline stroke width (in SVG viewBox units) for `stroke_width` scaling on `24×24` stroke icons.
pub const DEFAULT_STROKE_WIDTH: f32 = 2.0;

/// Named icon size presets for [`ElIcon`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconSizePreset {
    /// `14px`
    Small,
    /// `20px`
    Middle,
    /// `24px`
    Large,
}

impl IconSizePreset {
    /// Logical pixel size for this preset.
    #[inline]
    pub const fn px(self) -> f32 {
        match self {
            Self::Small => 14.0,
            Self::Middle => 20.0,
            Self::Large => 24.0,
        }
    }
}

/// Shape of an [`ElIcon`] avatar badge (`Circle` default, `Square` rounded-square).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconAvatarShape {
    #[default]
    Circle,
    Square,
}

fn is_auto_spin_icon(source: &IconSource) -> bool {
    matches!(source.name(), Some("el-icon-loading" | "loading"))
}

fn is_color_svg(source: &IconSource) -> bool {
    source.body().is_some_and(|b| {
        b.contains("fill=\"#")
            || b.contains("stroke=\"#")
            || b.contains("stop-color=\"#")
            || b.contains("fill=\"url(")
    })
}

fn may_be_smil_animated(source: &IconSource) -> bool {
    source.body().is_some_and(|b| b.contains("<animate"))
}

/// Renders an official Element Plus SVG icon, runtime [`rune::OwnedIcon`]/`Arc<rune::Icon>`, or
/// custom [`IconSource`] with theme-aware tinting, hover-group tinting, optional GPU-driven spin
/// animation (`LoopSpec::rotation(1.0)`), and monochrome SMIL playback controls.
///
/// Matches Element Plus `ElIcon` + `@element-plus/icons-vue`: `Loading` (`el-icon-loading` /
/// `loading`) spins automatically unless `.spin(false)` is passed, and spinning respects
/// `cx.theme().motion`.
pub struct ElIcon {
    source: IconSource,
    size: f32,
    color: Option<Color>,
    group_color: Option<Color>,
    preserve_colors: bool,
    spin: Option<bool>,
    rotate_deg: Option<f32>,
    stroke_scale: Option<f32>,
    playback: Option<AnimPlayback>,
    anim_fps: Option<f32>,
    avatar_bg: Option<Color>,
    avatar_shape: IconAvatarShape,
    avatar_icon_scale: f32,
    avatar_bordered: Option<bool>,
    label: Option<String>,
}

impl ElIcon {
    pub fn new(source: impl Into<IconSource>) -> Self {
        Self {
            source: source.into(),
            size: 16.0,
            color: None,
            group_color: None,
            preserve_colors: false,
            spin: None,
            rotate_deg: None,
            stroke_scale: None,
            playback: None,
            anim_fps: None,
            avatar_bg: None,
            avatar_shape: IconAvatarShape::Circle,
            avatar_icon_scale: 0.65,
            avatar_bordered: None,
            label: None,
        }
    }

    /// Creates a multi-color icon builder that preserves explicit SVG fill colors instead of
    /// overriding them with monochrome `.color(...)`.
    pub fn multicolor(source: impl Into<IconSource>) -> Self {
        Self {
            preserve_colors: true,
            ..Self::new(source)
        }
    }

    /// Explicitly toggles preserving native multi-color / gradient SVG fills.
    pub fn preserve_colors(mut self, preserve: bool) -> Self {
        self.preserve_colors = preserve;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Sets icon size from a named [`IconSizePreset`] (`Small` 14px / `Middle` 20px / `Large` 24px).
    pub fn size_preset(mut self, preset: IconSizePreset) -> Self {
        self.size = preset.px();
        self
    }

    /// Convenience shortcut for [`IconSizePreset::Small`] (`14px`).
    pub fn small(self) -> Self {
        self.size_preset(IconSizePreset::Small)
    }

    /// Convenience shortcut for [`IconSizePreset::Middle`] (`20px`).
    pub fn middle(self) -> Self {
        self.size_preset(IconSizePreset::Middle)
    }

    /// Convenience shortcut for [`IconSizePreset::Large`] (`24px`).
    pub fn large(self) -> Self {
        self.size_preset(IconSizePreset::Large)
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Icon foreground color while its nearest ancestor `.hover_group_pointer()` is hovered.
    pub fn group_color(mut self, color: Color) -> Self {
        self.group_color = Some(color);
        self
    }

    /// Controls smooth `1.0s` continuous GPU rotation (matching Element Plus `.is-loading`).
    ///
    /// When omitted, `Loading` (`el-icon-loading` / `loading`) spins automatically; pass
    /// `.spin(false)` to disable auto-spin. Respects `cx.theme().motion`.
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = Some(spin);
        self
    }

    /// Static clockwise rotation in degrees.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate_deg = Some(degrees);
        self
    }

    /// Sets stroke width relative to the `2.0` default baseline (`stroke_scale(sw / 2.0)`).
    /// Non-finite or non-positive values are ignored.
    pub fn stroke_width(mut self, stroke_width: f32) -> Self {
        if stroke_width.is_finite() && stroke_width > 0.0 {
            self.stroke_scale = Some(stroke_width / DEFAULT_STROKE_WIDTH);
        }
        self
    }

    /// Multiplies SVG `stroke-width` on the inner vector icon leaf (`El::icon_stroke_scale`).
    /// Non-finite or non-positive values are ignored.
    pub fn stroke_scale(mut self, scale: f32) -> Self {
        self.stroke_scale = Some(scale);
        self
    }

    /// Configures playback (`play`, `paused`, `progress`, `seconds`, etc.) for monochrome SMIL
    /// animated SVG icons (`El::icon_playback`).
    pub fn playback(mut self, playback: AnimPlayback) -> Self {
        self.playback = Some(playback);
        self
    }

    /// Sets the sampling rate in Hz for monochrome SMIL animated SVG icons (`El::icon_anim_fps`).
    pub fn anim_fps(mut self, fps: f32) -> Self {
        self.anim_fps = Some(fps);
        self
    }

    /// Wraps this icon in an avatar badge container filled with `background`.
    pub fn avatar(mut self, background: Color) -> Self {
        self.avatar_bg = Some(background);
        self
    }

    /// Selects `Circle` (default) or rounded `Square` shape for avatar badge mode.
    pub fn avatar_shape(mut self, shape: IconAvatarShape) -> Self {
        self.avatar_shape = shape;
        self
    }

    /// Sets the inner glyph size ratio inside avatar badge mode (clamped to `0.25..=1.0`).
    pub fn avatar_icon_scale(mut self, scale: f32) -> Self {
        self.avatar_icon_scale = scale.clamp(0.25, 1.0);
        self
    }

    /// Explicitly shows or hides the perimeter ring/border in avatar badge mode.
    ///
    /// When omitted, a subtle `border_color_light` ring is added automatically whenever the
    /// avatar background luminance is within `0.08` of `bg_color`.
    pub fn avatar_bordered(mut self, bordered: bool) -> Self {
        self.avatar_bordered = Some(bordered);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let motion_on = theme.motion;
        let wants_spin = self.spin.unwrap_or_else(|| is_auto_spin_icon(&self.source));
        let effective_spin = motion_on && wants_spin;
        let is_custom = self.source.is_custom();
        let is_color = !is_custom && is_color_svg(&self.source);
        let is_smil = !is_custom && !is_color && may_be_smil_animated(&self.source);

        let glyph_size = if self.avatar_bg.is_some() {
            (self.size * self.avatar_icon_scale).max(8.0)
        } else {
            self.size
        };

        let mut glyph = if self.preserve_colors && self.color.is_none() {
            match &self.source {
                IconSource::Static(ic) => rune::icon(*ic, glyph_size),
                IconSource::Dynamic(ow) => rune::icon(ow.clone(), glyph_size),
                IconSource::Custom(_) => self.source.render(cx, glyph_size, theme.text_color_primary),
            }
        } else {
            let color = self.color.unwrap_or(theme.text_color_primary);
            self.source
                .render_with_group_color(cx, glyph_size, color, self.group_color)
        };

        if !is_custom {
            if let Some(scale) = self.stroke_scale
                && scale.is_finite()
                && scale > 0.0
            {
                glyph = glyph.icon_stroke_scale(scale);
            }
            if let Some(fps) = self.anim_fps {
                glyph = glyph.icon_anim_fps(fps);
            }
            if let Some(pb) = self.playback {
                glyph = glyph.icon_playback(pb);
            } else if !motion_on && is_smil {
                glyph = glyph.icon_playback(AnimPlayback::progress(0.0));
            }
        }

        if (is_custom || is_color)
            && (self.spin.is_some() || self.rotate_deg.is_some() || wants_spin)
        {
            let mut wrap = el().size(glyph_size, glyph_size).center().child(glyph);
            if let Some(deg) = self.rotate_deg {
                wrap = wrap.rotate(deg.to_radians());
            }
            if effective_spin {
                wrap = wrap.looping(LoopSpec::rotation(1.0));
            }
            glyph = wrap;
        } else if !is_custom {
            if let Some(deg) = self.rotate_deg {
                glyph = glyph.icon_rotation(deg.to_radians());
            }
            if effective_spin {
                glyph = glyph.looping(LoopSpec::rotation(1.0));
            }
        }

        let mut out = if let Some(bg) = self.avatar_bg {
            let box_sz = self.size.max(12.0);
            let radius = match self.avatar_shape {
                IconAvatarShape::Circle => box_sz * 0.5,
                IconAvatarShape::Square => (box_sz * 0.25).round().max(4.0),
            };
            let needs_ring = self.avatar_bordered.unwrap_or_else(|| {
                (relative_luminance(bg) - relative_luminance(theme.bg_color)).abs() < 0.08
            });
            match (self.avatar_shape, needs_ring) {
                // Circular bordered avatar: concentric borderless disks avoid SDF circle aliasing.
                (IconAvatarShape::Circle, true) => {
                    let inner_sz = (box_sz - 2.0).max(4.0);
                    el().size(box_sz, box_sz)
                        .radius(radius)
                        .fill(theme.border_color_light)
                        .center()
                        .child(
                            el().size(inner_sz, inner_sz)
                                .radius(inner_sz * 0.5)
                                .fill(bg)
                                .center()
                                .child(glyph),
                        )
                }
                (IconAvatarShape::Square, true) => el()
                    .size(box_sz, box_sz)
                    .radius(radius)
                    .fill(bg)
                    .border(1.0, theme.border_color_light)
                    .center()
                    .child(glyph),
                (_, false) => el()
                    .size(box_sz, box_sz)
                    .radius(radius)
                    .fill(bg)
                    .center()
                    .child(glyph),
            }
        } else {
            glyph
        };

        if let Some(label) = self.label {
            out = out.role("img").label(label);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ep_tokens::theme::ElTheme;
    use ep_tokens::types::hex;
    use rune::{Cx, Env, Icon, Runtime, row};

    use super::*;

    #[test]
    fn el_icon_renders_static_dynamic_and_custom_icon_sources() {
        struct IconViewState {
            cx: UiCtx,
            dyn_src: IconSource,
            custom_src: IconSource,
        }
        fn view(st: &IconViewState, _: &mut Cx<IconViewState>) -> El {
            row()
                .key("icons-row")
                .size(120.0, 40.0)
                .child(
                    ElIcon::new(&CLOSE)
                        .size(18.0)
                        .color(st.cx.theme().primary.base)
                        .group_color(st.cx.theme().primary.light_3)
                        .rotate(90.0)
                        .label("Close icon")
                        .build(&st.cx)
                        .key("ic-static"),
                )
                .child(
                    ElIcon::new(st.dyn_src.clone())
                        .size(18.0)
                        .spin(true)
                        .build(&st.cx)
                        .key("ic-dynamic"),
                )
                .child(
                    ElIcon::new(st.custom_src.clone())
                        .size(20.0)
                        .build(&st.cx),
                )
        }

        let theme = ElTheme::light();
        let cx = UiCtx::standalone(&theme);
        let dyn_src: IconSource = Arc::new(Icon {
            name: "runtime-badge",
            view: 16.0,
            body: r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"#,
        })
        .into();
        let custom_src = IconSource::custom(|ctx, sz, _| {
            rune::el()
                .key("ic-custom")
                .size(sz, sz)
                .fill(ctx.theme().success.base)
        });

        let mut rt = Runtime::new(
            IconViewState {
                cx,
                dyn_src,
                custom_src,
            },
            view,
            (160.0, 60.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        let static_el = els
            .iter()
            .find(|e| e.key.as_deref() == Some("ic-static"))
            .unwrap();
        let dyn_el = els
            .iter()
            .find(|e| e.key.as_deref() == Some("ic-dynamic"))
            .unwrap();
        let custom_el = els
            .iter()
            .find(|e| e.key.as_deref() == Some("ic-custom"))
            .unwrap();
        assert_eq!((static_el.rect[2], static_el.rect[3]), (18.0, 18.0));
        assert_eq!((dyn_el.rect[2], dyn_el.rect[3]), (18.0, 18.0));
        assert_eq!((custom_el.rect[2], custom_el.rect[3]), (20.0, 20.0));
    }

    fn first_glyph_angle<S: 'static>(rt: &Runtime<S>) -> Option<f32> {
        rt.instances
            .iter()
            .find(|i| i.kind() == Some(rune::render::Kind::Glyph))
            .map(|i| i.params[0])
    }

    #[test]
    fn loading_icon_auto_spins_and_respects_override_and_theme_motion() {
        use std::f32::consts::FRAC_PI_2;

        #[derive(Clone)]
        struct St {
            icon: &'static Icon,
            spin_override: Option<bool>,
            motion: bool,
        }
        fn view(st: &St, _: &mut Cx<St>) -> El {
            let mut theme = ElTheme::light();
            theme.motion = st.motion;
            let cx = UiCtx::standalone(&theme);
            let mut builder = ElIcon::new(st.icon).size(18.0);
            if let Some(sp) = st.spin_override {
                builder = builder.spin(sp);
            }
            row().size(64.0, 40.0).child(builder.build(&cx).key("ic"))
        }

        // 1. Official LOADING auto-spins.
        let mut rt = Runtime::new(
            St {
                icon: &LOADING,
                spin_override: None,
                motion: true,
            },
            view,
            (64.0, 40.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        let a0 = first_glyph_angle(&rt).expect("glyph at t=0");
        assert!(rt.animating(), "expected LOADING to auto-spin");
        rt.frame(0.25);
        let a1 = first_glyph_angle(&rt).expect("glyph at t=0.25");
        assert!(
            (a1 - a0 - FRAC_PI_2).abs() < 0.2,
            "expected ~PI/2 advance, got a0={a0}, a1={a1}"
        );

        // 2. Explicit .spin(false) disables auto-spin and reaches 0-FPS idle.
        let mut rt_off = Runtime::new(
            St {
                icon: &LOADING,
                spin_override: Some(false),
                motion: true,
            },
            view,
            (64.0, 40.0),
            Env::new(true, 1.0),
        );
        rt_off.frame(0.0);
        assert!(!rt_off.animating());
        assert!(rt_off.next_wake().is_none());

        // 3. theme.motion = false disables auto-spin and reaches 0-FPS idle.
        let mut rt_reduced = Runtime::new(
            St {
                icon: &LOADING,
                spin_override: None,
                motion: false,
            },
            view,
            (64.0, 40.0),
            Env::new(true, 1.0),
        );
        rt_reduced.frame(0.0);
        assert!(!rt_reduced.animating());
        assert!(rt_reduced.next_wake().is_none());
    }

    #[test]
    fn el_icon_supports_presets_stroke_width_and_avatar() {
        static STROKE_ICON: Icon = Icon {
            name: "test-stroke",
            view: 24.0,
            body: r#"<path d="M4 12H20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
        };

        fn view(_: &(), _: &mut Cx<()>) -> El {
            let theme = ElTheme::light();
            let cx = UiCtx::standalone(&theme);
            row()
                .size(260.0, 60.0)
                .gap(8.0)
                .child(
                    ElIcon::new(&STROKE_ICON)
                        .small()
                        .stroke_width(1.5)
                        .build(&cx)
                        .key("sz-sm"),
                )
                .child(
                    ElIcon::new(&STROKE_ICON)
                        .middle()
                        .stroke_width(2.0)
                        .build(&cx)
                        .key("sz-md"),
                )
                .child(
                    ElIcon::new(&STROKE_ICON)
                        .large()
                        .stroke_width(2.5)
                        .build(&cx)
                        .key("sz-lg"),
                )
                .child(
                    ElIcon::new(&PLUS)
                        .size(32.0)
                        .avatar(theme.primary.base)
                        .avatar_icon_scale(0.6)
                        .color(hex(0xFFFFFF))
                        .label("Add Avatar")
                        .build(&cx)
                        .key("av-circle"),
                )
                .child(
                    ElIcon::new(&CHECK)
                        .size(36.0)
                        .avatar(theme.bg_color)
                        .avatar_shape(IconAvatarShape::Square)
                        .avatar_bordered(true)
                        .build(&cx)
                        .key("av-sq"),
                )
        }

        let mut rt = Runtime::new((), view, (280.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        assert_eq!(rt.presented("sz-sm").unwrap().0[2], 14.0);
        assert_eq!(rt.presented("sz-md").unwrap().0[2], 20.0);
        assert_eq!(rt.presented("sz-lg").unwrap().0[2], 24.0);
        assert_eq!(rt.presented("av-circle").unwrap().0[2], 32.0);
        assert_eq!(rt.presented("av-sq").unwrap().0[2], 36.0);
        assert!(!rt.animating());
    }
}
