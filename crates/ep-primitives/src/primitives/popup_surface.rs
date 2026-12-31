//! Single-formula unified popup bubble + tangent-continuous S-curve arrow + continuous border +
//! contour-matched drop shadow WGSL SDF primitive (`PopupSurface`).
//!
//! Renders the entire rounded-rectangle popup card and its optional S-curve pointer arrow in one
//! analytic boolean-union signed distance field `d(p) = min(d_rounded_box(p), d_s_arrow(p))`:
//! - Zero separate arrow layout node (eliminates arrow lag, fly-in, or body-crossing during transitions)
//! - Exact $G^1$ tangent continuity at the concave $R = 4.0\text{pt}$ shoulder fillets ($|a_x| = 8.5\text{pt}$)
//! - Single-pass continuous `1px` border around panel + arrow tip with zero neck line
//! - Single-pass alpha for semi-transparent bubbles (`Tooltip`) with zero overlap seam
//! - Contour-matched ambient + key drop shadow clipped strictly outside the unified silhouette

use std::sync::OnceLock;

use rune::{
    Align, Anim, Color, El, ElementShader, Live, ShaderSpec, ShaderUniforms, Side, Transition,
    col, el, row,
};

use ep_tokens::theme::ElTheme;
use ep_tokens::types::{Placement, linear_to_srgb};

use super::popup_arrow::{POPUP_ARROW_ALONG_PT, POPUP_ARROW_OUT_EXT_PT};

/// Symmetric outward canvas apron (`20.0pt`) housing both the `6.015pt` S-curve arrow protrusion
/// on any of the 4 sides and the `16pt` soft drop-shadow falloff without altering card layout bounds.
pub const POPUP_SURFACE_APRON_PT: f32 = 20.0;

const POPUP_SURFACE_WGSL: &str = r#"
const HALF_BASE: f32 = 8.5;
const BASE_R: f32 = 4.0;
const TIP_R: f32 = 2.0;
const SQRT2: f32 = 1.41421356;
const FLANK_K: f32 = 6.84314575;
const TIP_CY: f32 = 4.01471863;

fn sd_arrow_profile(qx: f32, ay: f32) -> f32 {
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

fn resolve_arrow_center(
    span: f32,
    r_box: f32,
    align_code: u32,
    offset_or_inset: f32,
    fallback_off: f32,
    side_code: u32,
    live_arrow: vec4<f32>,
    live_card: vec4<f32>,
) -> f32 {
    let min_c = min(max(r_box + HALF_BASE, 13.5), span * 0.5);
    let max_c = max(span - min_c, min_c);
    var raw = span * 0.5;
    if (align_code == 0u) {
        raw = offset_or_inset;
    } else if (align_code == 2u) {
        raw = span - offset_or_inset;
    } else if (align_code == 3u) {
        raw = offset_or_inset;
    } else if (align_code == 4u) {
        if (live_card.z > 1.0 && live_card.w > 1.0 && (live_arrow.z > 0.1 || live_arrow.w > 0.1)) {
            if (side_code <= 1u) {
                raw = (live_arrow.x + live_arrow.z * 0.5) - live_card.x;
            } else {
                raw = (live_arrow.y + live_arrow.w * 0.5) - live_card.y;
            }
        } else {
            raw = fallback_off;
        }
    }
    return clamp(raw, min_c, max_c);
}

fn sd_popup_surface(
    sp: vec2<f32>,
    b_min: vec2<f32>,
    b_max: vec2<f32>,
    b_center: vec2<f32>,
    b_half: vec2<f32>,
    r_box: f32,
    has_arrow: bool,
    side_code: u32,
    arrow_c: f32,
) -> f32 {
    let q_box = abs(sp - b_center) - b_half + vec2<f32>(r_box, r_box);
    let d_box = length(max(q_box, vec2<f32>(0.0))) + min(max(q_box.x, q_box.y), 0.0) - r_box;
    if (!has_arrow) {
        return d_box;
    }

    var ax = 0.0;
    var ay = 0.0;
    if (side_code == 0u) {
        ax = sp.x - (b_min.x + arrow_c);
        ay = sp.y - b_max.y;
    } else if (side_code == 1u) {
        ax = sp.x - (b_min.x + arrow_c);
        ay = b_min.y - sp.y;
    } else if (side_code == 2u) {
        ax = sp.y - (b_min.y + arrow_c);
        ay = sp.x - b_max.x;
    } else {
        ax = sp.y - (b_min.y + arrow_c);
        ay = b_min.x - sp.x;
    }

    let qx = abs(ax);
    let min_half = min(b_half.x, b_half.y);
    if (qx <= HALF_BASE && ay > -min_half) {
        let d_prof = sd_arrow_profile(qx, ay);
        return min(d_box, d_prof);
    }
    return d_box;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let sc = max(u_rune.scale, 0.1);
    let apron_pt = u_rune.params[0u].x;
    let r_in = max(u_rune.params[0u].y, 0.0);
    let bw_pt = max(u_rune.params[0u].z, 0.0);
    let flags = u32(u_rune.params[0u].w + 0.5);
    let has_arrow = (flags & 1u) != 0u;
    let side_code = (flags >> 1u) & 3u;
    let align_code = (flags >> 3u) & 7u;

    let offset_or_inset = u_rune.params[1u].x;
    let shadow_a = u_rune.params[1u].y;
    let shadow_dy = u_rune.params[1u].z;
    let fallback_off = u_rune.params[1u].w;

    let fill_c = u_rune.params[2u];
    let border_c = u_rune.params[3u];
    let live_arrow = u_rune.params[4u];
    let live_card = u_rune.params[5u];

    let size_pt = u_rune.pixel_size / sc;
    let b_min = vec2<f32>(apron_pt, apron_pt);
    let b_max = max(size_pt - b_min, b_min + vec2<f32>(1.0, 1.0));
    let b_size = b_max - b_min;
    let b_half = b_size * 0.5;
    let b_center = (b_min + b_max) * 0.5;
    let r_box = min(r_in, min(b_half.x, b_half.y));

    var span = b_size.x;
    if (side_code >= 2u) {
        span = b_size.y;
    }
    let arrow_c = resolve_arrow_center(
        span,
        r_box,
        align_code,
        offset_or_inset,
        fallback_off,
        side_code,
        live_arrow,
        live_card,
    );

    let p_px = in.uv * u_rune.pixel_size;
    let p_pt = p_px / sc;
    let d_center = sd_popup_surface(
        p_pt,
        b_min,
        b_max,
        b_center,
        b_half,
        r_box,
        has_arrow,
        side_code,
        arrow_c,
    );

    let inner_fast_band = -(bw_pt + 1.5);
    if (d_center < inner_fast_band) {
        if (fill_c.a <= 1e-5) {
            return vec4<f32>(0.0);
        }
        return rune_from_srgb(fill_c);
    }

    var sh_a = 0.0;
    if (shadow_a > 0.001 && d_center > -1.5) {
        let d_sh1 = max(
            sd_popup_surface(
                p_pt - vec2<f32>(0.0, shadow_dy),
                b_min,
                b_max,
                b_center,
                b_half,
                r_box,
                has_arrow,
                side_code,
                arrow_c,
            ),
            0.0,
        );
        let d_sh2 = max(
            sd_popup_surface(
                p_pt - vec2<f32>(0.0, shadow_dy * 0.45),
                b_min,
                b_max,
                b_center,
                b_half,
                r_box,
                has_arrow,
                side_code,
                arrow_c,
            ),
            0.0,
        );
        sh_a = clamp(
            shadow_a * (0.60 * exp(-d_sh1 * 0.22) + 0.45 * exp(-d_sh2 * 0.55)),
            0.0,
            1.0,
        );
    }

    if (d_center > 1.5) {
        if (sh_a <= 0.0005) {
            return vec4<f32>(0.0);
        }
        return rune_from_srgb(vec4<f32>(0.0, 0.0, 0.0, sh_a));
    }

    var acc_rgb = vec3<f32>(0.0);
    var acc_a = 0.0;
    for (var s = 0u; s < 4u; s = s + 1u) {
        var off = vec2<f32>(-0.125, 0.375);
        if (s == 0u) { off = vec2<f32>(-0.375, -0.125); }
        else if (s == 1u) { off = vec2<f32>(0.125, -0.375); }
        else if (s == 2u) { off = vec2<f32>(0.375, 0.125); }

        let sp = (p_px + off) / sc;
        let d = sd_popup_surface(
            sp,
            b_min,
            b_max,
            b_center,
            b_half,
            r_box,
            has_arrow,
            side_code,
            arrow_c,
        );
        let cov_outer = clamp(0.5 - d * sc, 0.0, 1.0);
        let sub_sh = sh_a * (1.0 - cov_outer);

        var lr = vec3<f32>(0.0);
        var la = sub_sh;

        if (cov_outer > 0.0) {
            var cr = fill_c.rgb;
            var ca = fill_c.a * cov_outer;
            if (bw_pt > 0.001) {
                let cov_inner = clamp(0.5 - (d + bw_pt) * sc, 0.0, 1.0);
                cr = fill_c.rgb * cov_inner + border_c.rgb * (1.0 - cov_inner);
                ca = (fill_c.a * cov_inner + border_c.a * (1.0 - cov_inner)) * cov_outer;
            }
            let out_a = ca + sub_sh * (1.0 - ca);
            if (out_a > 1e-5) {
                lr = (cr * ca) / out_a;
                la = out_a;
            }
        }
        acc_rgb = acc_rgb + lr * la;
        acc_a = acc_a + la;
    }

    let avg_a = acc_a * 0.25;
    if (avg_a <= 1e-5) {
        return vec4<f32>(0.0);
    }
    let straight_rgb = clamp((acc_rgb * 0.25) / avg_a, vec3<f32>(0.0), vec3<f32>(1.0));
    return rune_from_srgb(vec4<f32>(straight_rgb, avg_a));
}
"#;

static POPUP_SURFACE_SHADER: OnceLock<ShaderSpec> = OnceLock::new();

/// Returns the static WGSL [`ShaderSpec`] for [`PopupSurface`] (`clock = false`, 0-FPS idle).
pub fn shader_spec() -> ShaderSpec {
    POPUP_SURFACE_SHADER
        .get_or_init(|| ShaderSpec::new(POPUP_SURFACE_WGSL))
        .clone()
}

fn surface_shader_spec() -> ShaderSpec {
    shader_spec()
}

#[inline]
fn srgb4(c: Color) -> [f32; 4] {
    [
        linear_to_srgb(c.r),
        linear_to_srgb(c.g),
        linear_to_srgb(c.b),
        c.a.clamp(0.0, 1.0),
    ]
}

#[inline]
const fn side_bits(side: Side) -> u32 {
    match side {
        Side::Top => 0,
        Side::Bottom => 1,
        Side::Left => 2,
        Side::Right => 3,
    }
}

/// Computes the cross-axis arrow center offset (in `pt` from the popup's top/left edge) so the
/// S-curve tip tracks the trigger center under viewport/boundary `shift`, narrow triggers, or
/// `arrow_point_at_center`.
pub fn resolve_popup_arrow_cross_offset(
    resolved_side: Side,
    resolved_align: Align,
    point_at_center: bool,
    trigger_rect: Option<[f32; 4]>,
    bubble_rect: Option<[f32; 4]>,
) -> Option<f32> {
    let ([tx, ty, tw, th], [bx, by, bw, bh]) = (trigger_rect?, bubble_rect?);
    if bw < 20.0 || bh < 16.0 || tw <= 0.5 || th <= 0.5 {
        return None;
    }
    let horiz = matches!(resolved_side, Side::Top | Side::Bottom);
    let (t0, ts, b0, bs, default_inset, corner_safe) = if horiz {
        (tx, tw, bx, bw, 16.5_f32, 13.5_f32)
    } else {
        (ty, th, by, bh, 14.5_f32, 12.0_f32)
    };
    let min_c = corner_safe.min(bs * 0.5);
    let max_c = (bs - min_c).max(min_c);
    let tc = t0 + ts * 0.5;

    if point_at_center || matches!(resolved_align, Align::Center) || ts <= default_inset * 2.0 {
        return Some((tc - b0).clamp(min_c, max_c));
    }

    let t1 = t0 + ts;
    let b1 = b0 + bs;
    match resolved_align {
        Align::Start => {
            if (b0 - t0).abs() > 1.0 {
                let desired = (t0 + default_inset.min(ts * 0.5)) - b0;
                Some(desired.clamp(min_c, max_c))
            } else {
                None
            }
        }
        Align::End => {
            if (b1 - t1).abs() > 1.0 {
                let desired = (t1 - default_inset.min(ts * 0.5)) - b0;
                Some(desired.clamp(min_c, max_c))
            } else {
                None
            }
        }
        _ => Some((tc - b0).clamp(min_c, max_c)),
    }
}

#[derive(Clone)]
enum LiveTrackMode {
    None,
    Rects {
        live_arrow: Live<[f32; 4]>,
        live_card: Live<[f32; 4]>,
        fallback_offset: f32,
    },
}

/// Unified single-SDF popup surface rendering rounded card + optional S-curve pointer arrow +
/// continuous border + contour-matched drop shadow in one pass.
#[derive(Clone)]
pub struct PopupSurface {
    side: Side,
    align: Align,
    arrow: bool,
    cross_offset: Option<f32>,
    edge_inset: Option<f32>,
    live_track: LiveTrackMode,
    radius: f32,
    fill: Color,
    border: Option<(f32, Color)>,
    shadow_alpha: Option<f32>,
    shadow_dy: f32,
}

impl PopupSurface {
    /// Creates a unified popup surface placed on `side` of its trigger (Element Plus `4px` base radius).
    pub fn new(side: Side, fill: Color) -> Self {
        Self {
            side,
            align: Align::Center,
            arrow: true,
            cross_offset: None,
            edge_inset: None,
            live_track: LiveTrackMode::None,
            radius: 4.0,
            fill,
            border: None,
            shadow_alpha: None,
            shadow_dy: 0.0,
        }
    }

    /// Creates a unified popup surface from a 12-way [`Placement`].
    pub fn from_placement(placement: Placement, fill: Color) -> Self {
        let (side, align) = placement.to_side_align();
        Self::new(side, fill).align(align)
    }

    /// Creates a themed Element Plus elevated popup surface (`bg_color_overlay`,
    /// `border_radius_base`, `1px border_color_light`, `#1D1E1F` in dark mode).
    pub fn elevated(side: Side, align: Align, theme: &ElTheme) -> Self {
        Self::new(side, theme.bg_color_overlay)
            .align(align)
            .radius(theme.border_radius_base)
            .border(1.0, theme.border_color_light)
            .shadow_alpha(if theme.dark { 0.34 } else { 0.12 })
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius.max(0.0);
        self
    }

    pub fn cross_offset_opt(mut self, offset_pt: Option<f32>) -> Self {
        self.cross_offset = offset_pt.filter(|v| v.is_finite());
        self
    }

    pub fn edge_inset(mut self, inset_pt: f32) -> Self {
        self.edge_inset = Some(inset_pt.max(10.0));
        self
    }

    /// Tracks a live GPU-interpolated arrow sentinel (`drawn_rect_into`) relative to `live_card`
    /// so range pickers glide the unified border arch + arrow smoothly at 60fps.
    pub fn live_arrow_rects(
        mut self,
        live_arrow: &Live<[f32; 4]>,
        live_card: &Live<[f32; 4]>,
        fallback_offset: f32,
    ) -> Self {
        self.live_track = LiveTrackMode::Rects {
            live_arrow: live_arrow.clone(),
            live_card: live_card.clone(),
            fallback_offset,
        };
        self
    }

    pub fn border(mut self, width: f32, color: Color) -> Self {
        if width > 0.0 {
            self.border = Some((width, color));
        } else {
            self.border = None;
        }
        self
    }

    pub fn border_opt(mut self, border: Option<(f32, Color)>) -> Self {
        self.border = border.filter(|(w, _)| *w > 0.0);
        self
    }

    pub fn shadow_alpha(mut self, alpha: f32) -> Self {
        self.shadow_alpha = Some(alpha.clamp(0.0, 0.65));
        self
    }

    pub fn shadow_dy(mut self, dy: f32) -> Self {
        self.shadow_dy = dy.clamp(0.0, 10.0);
        self
    }

    /// Builds the pinned `.inert()` background shader layer (`[-20pt; 4]` apron around `card`).
    pub fn build_canvas(&self) -> El {
        let (bw, bc) = self.border.unwrap_or((0.0, Color::TRANSPARENT));
        let default_inset = if matches!(self.side, Side::Top | Side::Bottom) {
            16.5
        } else {
            14.5
        };
        let (align_code, offset_or_inset, fallback_off): (u32, f32, f32) = match &self.live_track {
            LiveTrackMode::Rects {
                fallback_offset, ..
            } => (4, self.edge_inset.unwrap_or(default_inset), *fallback_offset),
            LiveTrackMode::None => {
                if let Some(off) = self.cross_offset {
                    (3, off, off)
                } else {
                    let ac = match self.align {
                        Align::Start => 0,
                        Align::End => 2,
                        _ => 1,
                    };
                    let ins = self.edge_inset.unwrap_or(default_inset);
                    (ac, ins, ins)
                }
            }
        };

        let flags = u32::from(self.arrow) | (side_bits(self.side) << 1) | (align_code << 3);
        let sh_alpha = self.shadow_alpha.unwrap_or(if bw > 0.0 { 0.16 } else { 0.12 });

        let mut uniforms = ShaderUniforms::new()
            .vec4([POPUP_SURFACE_APRON_PT, self.radius, bw, flags as f32])
            .vec4([offset_or_inset, sh_alpha, self.shadow_dy, fallback_off])
            .vec4(srgb4(self.fill))
            .vec4(srgb4(bc));

        uniforms = match &self.live_track {
            LiveTrackMode::Rects {
                live_arrow,
                live_card,
                ..
            } => uniforms.live_vec4(live_arrow).live_vec4(live_card),
            LiveTrackMode::None => uniforms.vec4([0.0; 4]).vec4([0.0; 4]),
        };

        let apr = POPUP_SURFACE_APRON_PT;
        el().pin(Some(-apr), Some(-apr), Some(-apr), Some(-apr))
            .inert()
            .a11y_hidden()
            .frame_motion(Anim::INSTANT)
            .transition(Transition::none())
            .instant_changes()
            .shader(ElementShader::new(surface_shader_spec()).uniforms(uniforms))
    }

    /// Builds a zero-pixel transparent semantic probe positioned at the arrow anchor slot for
    /// `PartModifiers<*Part::Arrow>` inspection without drawing any separate arrow geometry.
    pub fn build_arrow_probe(&self) -> El {
        let half_along = POPUP_ARROW_ALONG_PT * 0.5;
        let out_ext = POPUP_ARROW_OUT_EXT_PT;
        let probe_leaf = el()
            .w(if matches!(self.side, Side::Top | Side::Bottom) {
                POPUP_ARROW_ALONG_PT
            } else {
                out_ext
            })
            .h(if matches!(self.side, Side::Top | Side::Bottom) {
                out_ext
            } else {
                POPUP_ARROW_ALONG_PT
            })
            .fill(Color::TRANSPARENT)
            .inert()
            .a11y_hidden();

        let placed = match self.side {
            Side::Top | Side::Bottom => {
                let (top_p, bot_p) = if self.side == Side::Top {
                    (None, Some(-out_ext))
                } else {
                    (Some(-out_ext), None)
                };
                if let Some(cx_pt) = self.cross_offset {
                    probe_leaf.pin(Some(cx_pt - half_along), top_p, None, bot_p)
                } else {
                    let inset = self.edge_inset.unwrap_or(16.5);
                    let pad = (inset - half_along).max(0.0);
                    let wrap = row()
                        .pin(Some(0.0), top_p, Some(0.0), bot_p)
                        .h(out_ext)
                        .inert();
                    match self.align {
                        Align::Start => wrap.pl(pad).child(probe_leaf),
                        Align::End => wrap.justify_end().pr(pad).child(probe_leaf),
                        _ => wrap.justify_center().child(probe_leaf),
                    }
                }
            }
            Side::Left | Side::Right => {
                let (left_p, right_p) = if self.side == Side::Left {
                    (None, Some(-out_ext))
                } else {
                    (Some(-out_ext), None)
                };
                if let Some(cy_pt) = self.cross_offset {
                    probe_leaf.pin(left_p, Some(cy_pt - half_along), right_p, None)
                } else {
                    let inset = self.edge_inset.unwrap_or(14.5);
                    let pad = (inset - half_along).max(0.0);
                    let wrap = col()
                        .pin(left_p, Some(0.0), right_p, Some(0.0))
                        .w(out_ext)
                        .inert();
                    match self.align {
                        Align::Start => wrap.pt(pad).child(probe_leaf),
                        Align::End => wrap.justify_end().pb(pad).child(probe_leaf),
                        _ => wrap.justify_center().child(probe_leaf),
                    }
                }
            }
        };

        placed
            .inert()
            .a11y_hidden()
            .frame_motion(Anim::INSTANT)
            .transition(Transition::none())
            .instant_changes()
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, col, el, text};

    use super::*;

    #[test]
    fn popup_surface_single_sdf_mounts_without_shifting_card_bounds_or_animating_idle() {
        fn view(_: &(), _cx: &mut Cx<()>) -> El {
            let light = ElTheme::light();
            let dark = ElTheme::dark();
            let surf_top = PopupSurface::new(Side::Top, light.text_color_primary)
                .radius(light.border_radius_base);
            let surf_bot = PopupSurface::elevated(Side::Bottom, Align::Start, &dark)
                .cross_offset_opt(Some(44.0));
            col()
                .padding(28.0)
                .gap(28.0)
                .child(
                    el().key("surf-tip")
                        .w(140.0)
                        .h(34.0)
                        .hit()
                        .child(surf_top.build_canvas())
                        .child(text("Unified Tooltip")),
                )
                .child(
                    el().key("surf-card")
                        .w(200.0)
                        .h(80.0)
                        .hit()
                        .child(surf_bot.build_canvas())
                        .child(surf_bot.build_arrow_probe().key("surf-probe"))
                        .child(text("Unified Dark Card")),
                )
        }

        let mut rt = Runtime::new((), view, (360.0, 280.0), Env::new(true, 1.0));
        rt.frame(0.0);
        rt.frame(0.016);
        assert!(rt.duplicate_keys().is_empty());
        assert!(!rt.animating(), "static PopupSurface must remain at 0-FPS idle");

        let rect_of = |k: &str| {
            rt.elements()
                .into_iter()
                .find(|e| !e.exiting && e.key.as_deref() == Some(k))
                .unwrap_or_else(|| panic!("missing `{k}`"))
                .rect
        };
        let card = rect_of("surf-card");
        let probe = rect_of("surf-probe");
        assert!((card[2] - 200.0).abs() < 0.5 && (card[3] - 80.0).abs() < 0.5);
        assert!(probe[1] < card[1], "Side::Bottom probe must sit on top edge");
    }
}
