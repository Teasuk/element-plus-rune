//! Analytic 4x RGSS WGSL S-curve popup pointer arrow (`PopupArrow`), matching tangent-continuous
//! rounded arrow geometry (`17pt` base x `6pt` apex, `4pt` concave shoulder fillets, `2pt` rounded
//! tip, continuous `1px` border merge, and zero semi-transparent seam).

use std::sync::OnceLock;

use rune::{
    Align, Anim, Color, El, ElementShader, ShaderSpec, ShaderUniforms, Side, Transition, col, el,
    row,
};

use ep_tokens::theme::ElTheme;
use ep_tokens::types::{Placement, linear_to_srgb};

/// Logical span along the panel edge (`22.0pt`: `17.0pt` S-curve base + `2.5pt` shadow/AA apron per side).
pub const POPUP_ARROW_ALONG_PT: f32 = 22.0;

/// Logical outward protrusion from the panel outer edge (`8.5pt`: `6.015pt` apex + `2.485pt` shadow/AA apron).
pub const POPUP_ARROW_OUT_EXT_PT: f32 = 8.5;

const POPUP_ARROW_WGSL: &str = r#"
const HALF_BASE: f32 = 8.5;
const BASE_R: f32 = 4.0;
const TIP_R: f32 = 2.0;
const SQRT2: f32 = 1.41421356;
// K = HALF_BASE + BASE_R - BASE_R * SQRT2
const FLANK_K: f32 = 6.84314575;
// Y2 = FLANK_K - TIP_R * SQRT2
const TIP_CY: f32 = 4.01471863;

fn sd_upper_profile(qx: f32, ay: f32) -> f32 {
    if (qx > HALF_BASE) {
        return ay;
    }
    let s = qx - ay;
    if (s <= -TIP_CY) {
        return length(vec2<f32>(qx, ay - TIP_CY)) - TIP_R;
    }
    if (s < (HALF_BASE - BASE_R)) {
        return (qx + ay - FLANK_K) / SQRT2;
    }
    return BASE_R - length(vec2<f32>(qx - HALF_BASE, ay - BASE_R));
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let neck_pt = u_rune.params[0u].z;
    let bw_pt = u_rune.params[0u].w;
    let side_code = u32(u_rune.params[1u].x + 0.5);
    let shadow_a = u_rune.params[1u].y;
    let fill_c = u_rune.params[2u];
    let border_c = u_rune.params[3u];

    let size_pt = u_rune.pixel_size / sc;
    let p_px = in.uv * u_rune.pixel_size;

    var acc_rgb = vec3<f32>(0.0);
    var acc_a = 0.0;

    // 4x Rotated Grid Supersampling (RGSS) in physical pixel space.
    for (var s = 0u; s < 4u; s = s + 1u) {
        var off = vec2<f32>(-0.125, 0.375);
        if (s == 0u) { off = vec2<f32>(-0.375, -0.125); }
        else if (s == 1u) { off = vec2<f32>(0.125, -0.375); }
        else if (s == 2u) { off = vec2<f32>(0.375, 0.125); }
        let sp = (p_px + off) / sc;

        var ax = 0.0;
        var ay = 0.0;
        if (side_code == 0u) {
            // Side::Top -> sits on bottom edge, points downward (+Y)
            ax = sp.x - size_pt.x * 0.5;
            ay = sp.y - neck_pt;
        } else if (side_code == 1u) {
            // Side::Bottom -> sits on top edge, points upward (-Y)
            ax = sp.x - size_pt.x * 0.5;
            ay = (size_pt.y - sp.y) - neck_pt;
        } else if (side_code == 2u) {
            // Side::Left -> sits on right edge, points rightward (+X)
            ax = sp.y - size_pt.y * 0.5;
            ay = sp.x - neck_pt;
        } else {
            // Side::Right -> sits on left edge, points leftward (-X)
            ax = sp.y - size_pt.y * 0.5;
            ay = (size_pt.x - sp.x) - neck_pt;
        }

        let qx = abs(ax);
        var valid = true;
        if (neck_pt <= 1e-4) {
            if (ay < 0.0) {
                valid = false;
            }
        } else {
            if (ay < -neck_pt || (ay < 0.0 && qx > HALF_BASE)) {
                valid = false;
            }
        }

        if (valid) {
            let d_pt = sd_upper_profile(qx, ay);
            var lr = vec3<f32>(0.0);
            var la = 0.0;

            // Subtle ambient micro-shadow strictly outside the panel edge, tapered to 0 at flat shoulders.
            if (shadow_a > 0.001 && ay > 0.0 && qx < HALF_BASE) {
                let sd = max(d_pt, 0.0);
                let shoulder_taper = clamp((HALF_BASE - qx) / 3.0, 0.0, 1.0);
                let edge_fade = clamp(ay * 1.4, 0.0, 1.0);
                let sa = shadow_a * exp(-sd * 1.25) * shoulder_taper * edge_fade;
                if (sa > 0.001) {
                    la = sa;
                }
            }

            let cov_outer = clamp(0.5 - d_pt * sc, 0.0, 1.0);
            if (cov_outer > 0.0) {
                var cr = fill_c.rgb;
                var ca = fill_c.a * cov_outer;
                if (bw_pt > 0.001) {
                    let cov_inner = clamp(0.5 - (d_pt + bw_pt) * sc, 0.0, 1.0);
                    cr = fill_c.rgb * cov_inner + border_c.rgb * (1.0 - cov_inner);
                    ca = (fill_c.a * cov_inner + border_c.a * (1.0 - cov_inner)) * cov_outer;
                }
                let out_a = ca + la * (1.0 - ca);
                if (out_a > 1e-5) {
                    lr = (cr * ca + lr * la * (1.0 - ca)) / out_a;
                    la = out_a;
                }
            }

            acc_rgb = acc_rgb + lr * la;
            acc_a = acc_a + la;
        }
    }

    let avg_a = acc_a * 0.25;
    if (avg_a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    let straight_rgb = clamp((acc_rgb * 0.25) / avg_a, vec3<f32>(0.0), vec3<f32>(1.0));
    return rune_from_srgb(vec4<f32>(straight_rgb, avg_a));
}
"#;

static POPUP_ARROW_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

/// Returns the static WGSL [`ShaderSpec`] for [`PopupArrow`] (`clock = false`, 0-FPS idle).
pub fn shader_spec() -> ShaderSpec {
    POPUP_ARROW_SHADER
        .get_or_init(|| ShaderSpec::new(POPUP_ARROW_WGSL))
        .clone()
}

fn arrow_shader_spec() -> ShaderSpec {
    shader_spec()
}

#[inline]
fn color_to_srgb_vec4(c: Color) -> [f32; 4] {
    [
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
        c.a.clamp(0.0, 1.0),
    ]
}

#[inline]
const fn side_to_code(side: Side) -> f32 {
    match side {
        Side::Top => 0.0,
        Side::Bottom => 1.0,
        Side::Left => 2.0,
        Side::Right => 3.0,
    }
}

/// Tangent-continuous S-curve popup arrow primitive shared across `PopperFrame`, `Tooltip`,
/// `Popover`, `Popconfirm`, `Tour`, `Dropdown`, and picker poppers.
#[derive(Clone, Debug)]
pub struct PopupArrow {
    key: Option<String>,
    side: Side,
    align: Align,
    cross_offset: Option<f32>,
    edge_inset: Option<f32>,
    fill: Color,
    border: Option<(f32, Color)>,
    shadow_alpha: Option<f32>,
}

impl PopupArrow {
    /// Creates an S-curve popup arrow for a popup placed on `side` of its trigger.
    pub fn new(side: Side, fill: Color) -> Self {
        Self {
            key: None,
            side,
            align: Align::Center,
            cross_offset: None,
            edge_inset: None,
            fill,
            border: None,
            shadow_alpha: None,
        }
    }

    /// Creates an S-curve popup arrow from a 12-way [`Placement`].
    pub fn from_placement(placement: Placement, fill: Color) -> Self {
        let (side, align) = placement.to_side_align();
        Self::new(side, fill).align(align)
    }

    /// Creates a themed elevated-card arrow (`bg_color_overlay`, `1px border_color_light`).
    pub fn elevated(placement: Placement, theme: &ElTheme) -> Self {
        Self::from_placement(placement, theme.bg_color_overlay)
            .border(1.0, theme.border_color_light)
    }

    /// Sets optional element key on the outer positioned arrow node (or glyph in [`Self::build_glyph`]).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets cross-axis alignment (`Start`, `Center`, `End`) along the popup edge.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Overrides alignment with an exact cross-axis center coordinate (in `pt` from the popup's
    /// leading/top edge) for dynamic trigger-center tracking under boundary `shift`.
    pub fn cross_offset(mut self, center_pt: f32) -> Self {
        if center_pt.is_finite() {
            self.cross_offset = Some(center_pt);
        }
        self
    }

    /// Overrides optional cross-axis center coordinate.
    pub fn cross_offset_opt(mut self, center_pt: Option<f32>) -> Self {
        self.cross_offset = center_pt.filter(|v| v.is_finite());
        self
    }

    /// Sets corner-to-arrow-center inset in `pt` for `Align::Start` / `Align::End`.
    pub fn edge_inset(mut self, inset_pt: f32) -> Self {
        self.edge_inset = Some(inset_pt.max(10.0));
        self
    }

    /// Attaches a continuous `width`-pt border stroke and erases the panel's straight border under the neck.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        if width > 0.0 {
            self.border = Some((width, color));
        } else {
            self.border = None;
        }
        self
    }

    /// Attaches an optional `(width, color)` border stroke.
    pub fn border_opt(mut self, border: Option<(f32, Color)>) -> Self {
        self.border = border.filter(|(w, _)| *w > 0.0);
        self
    }

    /// Overrides exterior ambient micro-shadow opacity (`0.0` disables shadow).
    pub fn shadow_alpha(mut self, alpha: f32) -> Self {
        self.shadow_alpha = Some(alpha.clamp(0.0, 0.5));
        self
    }

    fn resolve_metrics(&self) -> (f32, f32, f32, Color, f32) {
        let (bw, bc) = self.border.unwrap_or((0.0, Color::TRANSPARENT));
        let neck_pt = if bw > 0.0 {
            bw + 0.5
        } else if self.fill.a >= 0.999 {
            1.0
        } else {
            0.0
        };
        let depth_pt = POPUP_ARROW_OUT_EXT_PT + neck_pt;
        let default_shadow = if bw > 0.0 {
            0.16
        } else if self.fill.a >= 0.999 {
            0.10
        } else {
            0.05
        };
        let shadow = self.shadow_alpha.unwrap_or(default_shadow);
        (depth_pt, neck_pt, bw, bc, shadow)
    }

    /// Builds the raw shader glyph `(glyph_el, depth_pt, out_ext_pt)` for custom strip animations.
    pub fn build_glyph(self) -> (El, f32, f32) {
        let (depth_pt, neck_pt, bw, bc, shadow) = self.resolve_metrics();
        let horiz = matches!(self.side, Side::Top | Side::Bottom);
        let (w, h) = if horiz {
            (POPUP_ARROW_ALONG_PT, depth_pt)
        } else {
            (depth_pt, POPUP_ARROW_ALONG_PT)
        };
        let uniforms = ShaderUniforms::new()
            .vec4([POPUP_ARROW_ALONG_PT, depth_pt, neck_pt, bw])
            .vec4([side_to_code(self.side), shadow, 0.0, 0.0])
            .vec4(color_to_srgb_vec4(self.fill))
            .vec4(color_to_srgb_vec4(bc));
        let mut glyph = el()
            .w(w)
            .h(h)
            .inert()
            .a11y_hidden()
            .shader(ElementShader::new(arrow_shader_spec()).uniforms(uniforms));
        if let Some(k) = self.key {
            glyph = glyph.key(k);
        }
        (glyph, depth_pt, POPUP_ARROW_OUT_EXT_PT)
    }

    /// Builds the edge-pinned S-curve arrow element ready to mount as a child of a popup bubble/card.
    pub fn build(mut self) -> El {
        let outer_key = self.key.take();
        let side = self.side;
        let align = self.align;
        let cross_offset = self.cross_offset;
        let edge_inset = self.edge_inset;
        let (glyph, depth_pt, out_ext) = self.build_glyph();
        let half_along = POPUP_ARROW_ALONG_PT * 0.5;

        let mut placed = match side {
            Side::Top | Side::Bottom => {
                let (top_p, bot_p) = if side == Side::Top {
                    (None, Some(-out_ext))
                } else {
                    (Some(-out_ext), None)
                };
                if let Some(cx_pt) = cross_offset {
                    glyph.pin(Some(cx_pt - half_along), top_p, None, bot_p)
                } else {
                    let inset = edge_inset.unwrap_or(16.5);
                    let pad = (inset - half_along).max(0.0);
                    let wrap = row().pin(Some(0.0), top_p, Some(0.0), bot_p).h(depth_pt);
                    match align {
                        Align::Start => wrap.pl(pad).child(glyph),
                        Align::End => wrap.justify_end().pr(pad).child(glyph),
                        _ => wrap.justify_center().child(glyph),
                    }
                }
            }
            Side::Left | Side::Right => {
                let (left_p, right_p) = if side == Side::Left {
                    (None, Some(-out_ext))
                } else {
                    (Some(-out_ext), None)
                };
                if let Some(cy_pt) = cross_offset {
                    glyph.pin(left_p, Some(cy_pt - half_along), right_p, None)
                } else {
                    let inset = edge_inset.unwrap_or(14.5);
                    let pad = (inset - half_along).max(0.0);
                    let wrap = col().pin(left_p, Some(0.0), right_p, Some(0.0)).w(depth_pt);
                    match align {
                        Align::Start => wrap.pt(pad).child(glyph),
                        Align::End => wrap.justify_end().pb(pad).child(glyph),
                        _ => wrap.justify_center().child(glyph),
                    }
                }
            }
        };

        if let Some(k) = outer_key {
            placed = placed.key(k);
        }
        placed
            .inert()
            .a11y_hidden()
            .frame_motion(Anim::INSTANT)
            .transition(Transition::none())
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, el};

    use super::*;

    #[test]
    fn popup_arrow_wgsl_mounts_all_four_sides_bordered_and_offset() {
        fn view(_: &(), _cx: &mut Cx<()>) -> El {
            let light = ElTheme::light();
            let dark = ElTheme::dark();
            col()
                .padding(24.0)
                .gap(20.0)
                .child(
                    el().key("b-top")
                        .w(120.0)
                        .h(36.0)
                        .fill(light.text_color_primary)
                        .child(
                            PopupArrow::new(Side::Top, light.text_color_primary)
                                .key("arr-top")
                                .build(),
                        ),
                )
                .child(
                    el().key("b-bot")
                        .w(160.0)
                        .h(48.0)
                        .fill(dark.bg_color_overlay)
                        .border(1.0, dark.border_color_light)
                        .child(
                            PopupArrow::new(Side::Bottom, dark.bg_color_overlay)
                                .border(1.0, dark.border_color_light)
                                .cross_offset(42.0)
                                .key("arr-bot")
                                .build(),
                        ),
                )
                .child(
                    el().key("b-left")
                        .w(100.0)
                        .h(36.0)
                        .fill(light.bg_color_overlay)
                        .child(
                            PopupArrow::new(Side::Left, light.bg_color_overlay)
                                .key("arr-left")
                                .build(),
                        ),
                )
                .child(
                    el().key("b-right")
                        .w(100.0)
                        .h(36.0)
                        .fill(light.bg_color_overlay)
                        .child(
                            PopupArrow::new(Side::Right, light.bg_color_overlay)
                                .align(Align::Start)
                                .key("arr-right")
                                .build(),
                        ),
                )
        }

        let mut rt = Runtime::new((), view, (320.0, 320.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let rect_of = |k: &str| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(k))
                .unwrap_or_else(|| panic!("missing `{k}`"))
                .rect
        };
        let b_bot = rect_of("b-bot");
        let a_bot = rect_of("arr-bot");
        assert!(
            a_bot[1] < b_bot[1],
            "Side::Bottom arrow must protrude above top edge"
        );
        assert!(
            ((a_bot[0] + a_bot[2] * 0.5) - (b_bot[0] + 42.0)).abs() < 0.5,
            "cross_offset(42.0) must center arrow at +42pt from bubble left"
        );
    }
}
