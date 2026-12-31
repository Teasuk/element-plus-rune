//! Shared zero-commit `Live`-driven dual-axis overlay scrollbars for `ep-widgets` (`Scrollbar`,
//! `Table`, `Select`), high-density desktop grids, and application viewports.
//!
//! Features `8px` pill thumbs, `ScrollBarVisibility::{Optional, Always, Never}`, 3s scroll reveal,
//! four-side track insets (clearing sticky headers and pinned left/right columns), track-click
//! jump without drag, persistent drag-active thumb fill, zero `view()` rebuilds (`tx.live_only()`),
//! `Escape` rollback, and 0-FPS idle settle.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use rune::time::Instant;
use rune::{
    Anim, Color, Cursor, Curve, Direction, Drag, Easing, El, Live, Phase, ScrollPos, Spring, Tx,
    el,
};
use rune_headless::scroll_bar::{
    ThumbGeometry, TrackPressAction, classify_track_press, thumb_along, track_length,
};

use crate::store::WidgetStore;
use ep_tokens::theme::ElTheme;

/// Default overlay scrollbar track & pill thumb cross-axis thickness in logical points.
pub const BAR_SIZE: f32 = 8.0;
const MIN_THUMB: f32 = 20.0;
const AUTO_HIDE_HOLD: Duration = Duration::from_secs(3);

/// Visibility policy for custom overlay scrollbars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollBarVisibility {
    /// Reveals on container hover and holds for 3 s after scroll, fading out when idle.
    #[default]
    Optional,
    /// Remains visible whenever the corresponding axis overflows (`max > 0.5`).
    Always,
    /// Suppresses custom overlay scrollbars.
    Never,
}

impl From<bool> for ScrollBarVisibility {
    fn from(show: bool) -> Self {
        if show { Self::Always } else { Self::Never }
    }
}

/// Four-side inset clearance in logical points so scrollbar tracks avoid sticky headers,
/// pinned top/bottom summary rows, and pinned left/right columns.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverlayScrollBarInsets {
    /// Vertical track top clearance (e.g., sticky header + floating filter + pinned top rows).
    pub top: f32,
    /// Vertical & horizontal track bottom clearance (e.g., pinned bottom summary rows).
    pub bottom: f32,
    /// Horizontal track left clearance (e.g., total width of left-pinned columns).
    pub left: f32,
    /// Horizontal track right clearance (e.g., total width of right-pinned columns).
    pub right: f32,
}

impl OverlayScrollBarInsets {
    pub const ZERO: Self = Self {
        top: 0.0,
        bottom: 0.0,
        left: 0.0,
        right: 0.0,
    };

    fn approx_eq(self, other: Self) -> bool {
        (self.top - other.top).abs() <= 0.1
            && (self.bottom - other.bottom).abs() <= 0.1
            && (self.left - other.left).abs() <= 0.1
            && (self.right - other.right).abs() <= 0.1
    }
}

/// Token-driven palette for overlay scrollbar tracks and thumbs.
#[derive(Clone, Copy, Debug)]
pub struct OverlayScrollBarStyle {
    pub thumb_fill: Color,
    pub thumb_hover: Color,
    pub thumb_active: Color,
    pub track_hover: Color,
}

impl Default for OverlayScrollBarStyle {
    fn default() -> Self {
        Self {
            thumb_fill: Color::TRANSPARENT,
            thumb_hover: Color::TRANSPARENT,
            thumb_active: Color::TRANSPARENT,
            track_hover: Color::TRANSPARENT,
        }
    }
}

impl OverlayScrollBarStyle {
    /// Element Plus virtual list / `Scrollbar` subtle thumb palette.
    pub fn listy(theme: &ElTheme) -> Self {
        Self {
            thumb_fill: theme.border_color_lighter,
            thumb_hover: theme.text_color_placeholder,
            thumb_active: theme.text_color_secondary,
            track_hover: theme.fill_color_lighter,
        }
    }

    /// Element Plus virtual `Table` (`table-v2`) scrollbar palette.
    pub fn table_virtual(theme: &ElTheme) -> Self {
        Self {
            thumb_fill: theme.border_color_lighter,
            thumb_hover: theme.text_color_placeholder,
            thumb_active: theme.text_color_secondary,
            track_hover: theme.fill_color_lighter,
        }
    }

    /// Element Plus standard / sticky `Table` scrollbar palette.
    pub fn table(theme: &ElTheme) -> Self {
        Self {
            thumb_fill: theme.text_color_placeholder,
            thumb_hover: theme.text_color_secondary,
            thumb_active: theme.text_color_primary,
            track_hover: theme.fill_color_lighter,
        }
    }

    /// High-density desktop data grid / panel scrollbars with crisp grab contrast.
    pub fn desktop_grid(theme: &ElTheme) -> Self {
        Self {
            thumb_fill: theme.text_color_placeholder,
            thumb_hover: theme.text_color_secondary,
            thumb_active: theme.text_color_primary,
            track_hover: theme.fill_color_lighter,
        }
    }
}

#[derive(Clone, Copy)]
pub struct ScrollBarConfig {
    pub visibility: ScrollBarVisibility,
    pub allow_v: bool,
    pub allow_h: bool,
    pub split_axes: bool,
    pub gutter_h: bool,
    pub insets: OverlayScrollBarInsets,
    pub style: OverlayScrollBarStyle,
}

impl Default for ScrollBarConfig {
    fn default() -> Self {
        Self {
            visibility: ScrollBarVisibility::Optional,
            allow_v: false,
            allow_h: false,
            split_axes: false,
            gutter_h: false,
            insets: OverlayScrollBarInsets::ZERO,
            style: OverlayScrollBarStyle::default(),
        }
    }
}

pub struct OverlayScrollBarHandles {
    cfg: Cell<ScrollBarConfig>,
    configured: Cell<bool>,
    pos_v: Cell<ScrollPos>,
    pos_h: Cell<ScrollPos>,
    init_v: Cell<bool>,
    init_h: Cell<bool>,
    last_off_v: Cell<f32>,
    last_off_h: Cell<f32>,
    area_rect: Cell<[f32; 4]>,
    body_rect: Cell<[f32; 4]>,
    area_hovered: Cell<bool>,
    v_track: Live<[f32; 4]>,
    v_thumb: Live<[f32; 4]>,
    v_op: Live<f32>,
    v_thumb_fill: Live<Color>,
    v_track_fill: Live<Color>,
    last_v_track: Cell<[f32; 4]>,
    last_v_thumb: Cell<[f32; 4]>,
    last_v_op: Cell<Option<f32>>,
    v_pulse_wall: Cell<Option<Instant>>,
    v_pulse_ticks: Cell<u32>,
    v_ok: Cell<bool>,
    v_avail: Cell<f32>,
    v_corner: Cell<f32>,
    v_hovered: Cell<bool>,
    v_dragging: Cell<bool>,
    h_track: Live<[f32; 4]>,
    h_thumb: Live<[f32; 4]>,
    h_op: Live<f32>,
    h_thumb_fill: Live<Color>,
    h_track_fill: Live<Color>,
    last_h_track: Cell<[f32; 4]>,
    last_h_thumb: Cell<[f32; 4]>,
    last_h_op: Cell<Option<f32>>,
    h_pulse_wall: Cell<Option<Instant>>,
    h_pulse_ticks: Cell<u32>,
    last_h_gutter_h: Cell<f32>,
    h_ok: Cell<bool>,
    h_avail: Cell<f32>,
    h_corner: Cell<f32>,
    h_hovered: Cell<bool>,
    h_dragging: Cell<bool>,
    pub h_gutter_h: Live<f32>,
}

#[derive(Clone)]
struct OverlayScrollBarStore(Rc<OverlayScrollBarHandles>);

impl Default for OverlayScrollBarStore {
    fn default() -> Self {
        Self(Rc::new(OverlayScrollBarHandles {
            cfg: Cell::new(ScrollBarConfig::default()),
            configured: Cell::new(false),
            pos_v: Cell::new(ScrollPos::default()),
            pos_h: Cell::new(ScrollPos::default()),
            init_v: Cell::new(false),
            init_h: Cell::new(false),
            last_off_v: Cell::new(0.0),
            last_off_h: Cell::new(0.0),
            area_rect: Cell::new([0.0; 4]),
            body_rect: Cell::new([0.0; 4]),
            area_hovered: Cell::new(false),
            v_track: Live::new([0.0; 4]),
            v_thumb: Live::new([0.0; 4]),
            v_op: Live::new(0.0),
            v_thumb_fill: Live::new(Color::TRANSPARENT),
            v_track_fill: Live::new(Color::TRANSPARENT),
            last_v_track: Cell::new([0.0; 4]),
            last_v_thumb: Cell::new([0.0; 4]),
            last_v_op: Cell::new(Some(0.0)),
            v_pulse_wall: Cell::new(None),
            v_pulse_ticks: Cell::new(0),
            v_ok: Cell::new(false),
            v_avail: Cell::new(0.0),
            v_corner: Cell::new(0.0),
            v_hovered: Cell::new(false),
            v_dragging: Cell::new(false),
            h_track: Live::new([0.0; 4]),
            h_thumb: Live::new([0.0; 4]),
            h_op: Live::new(0.0),
            h_thumb_fill: Live::new(Color::TRANSPARENT),
            h_track_fill: Live::new(Color::TRANSPARENT),
            last_h_track: Cell::new([0.0; 4]),
            last_h_thumb: Cell::new([0.0; 4]),
            last_h_op: Cell::new(Some(0.0)),
            h_pulse_wall: Cell::new(None),
            h_pulse_ticks: Cell::new(0),
            last_h_gutter_h: Cell::new(0.0),
            h_ok: Cell::new(false),
            h_avail: Cell::new(0.0),
            h_corner: Cell::new(0.0),
            h_hovered: Cell::new(false),
            h_dragging: Cell::new(false),
            h_gutter_h: Live::new(0.0),
        }))
    }
}

fn normalize_pos(mut pos: ScrollPos) -> ScrollPos {
    if pos.drawn[0] > 0.0 {
        pos.viewport[0] = pos.drawn[0];
    }
    if pos.drawn[1] > 0.0 {
        pos.viewport[1] = pos.drawn[1];
    }
    pos
}

fn thumb_target(style: OverlayScrollBarStyle, hovered: bool, dragging: bool) -> Color {
    if dragging {
        style.thumb_active
    } else if hovered {
        style.thumb_hover
    } else {
        style.thumb_fill
    }
}

fn track_target(style: OverlayScrollBarStyle, hovered: bool) -> Color {
    if hovered {
        style.track_hover
    } else {
        Color::TRANSPARENT
    }
}

fn color_changed(a: Color, b: Color) -> bool {
    (a.r - b.r).abs() > 1e-4
        || (a.g - b.g).abs() > 1e-4
        || (a.b - b.b).abs() > 1e-4
        || (a.a - b.a).abs() > 1e-4
}

impl OverlayScrollBarHandles {
    /// Updates scrollbar configuration and recomputes `Live` track/thumb geometries.
    pub fn configure(&self, cfg: ScrollBarConfig) {
        let prev = self.cfg.replace(cfg);
        let first = !self.configured.replace(true);
        if first || color_changed(prev.style.thumb_fill, cfg.style.thumb_fill) {
            self.v_thumb_fill.snap(thumb_target(
                cfg.style,
                self.v_hovered.get(),
                self.v_dragging.get(),
            ));
            self.h_thumb_fill.snap(thumb_target(
                cfg.style,
                self.h_hovered.get(),
                self.h_dragging.get(),
            ));
        }
        if first || color_changed(prev.style.track_hover, cfg.style.track_hover) {
            self.v_track_fill
                .snap(track_target(cfg.style, self.v_hovered.get()));
            self.h_track_fill
                .snap(track_target(cfg.style, self.h_hovered.get()));
        }
        if prev.visibility != cfg.visibility
            && cfg.visibility == ScrollBarVisibility::Optional
            && !self.area_hovered.get()
        {
            if !self.v_hovered.get() && !self.v_dragging.get() {
                self.v_pulse_wall.set(None);
                self.v_pulse_ticks.set(0);
                Self::snap_f32(&self.v_op, &self.last_v_op, 0.0);
            }
            if !self.h_hovered.get() && !self.h_dragging.get() {
                self.h_pulse_wall.set(None);
                self.h_pulse_ticks.set(0);
                Self::snap_f32(&self.h_op, &self.last_h_op, 0.0);
            }
        }
        if first
            || prev.visibility != cfg.visibility
            || !prev.insets.approx_eq(cfg.insets)
            || prev.allow_v != cfg.allow_v
            || prev.allow_h != cfg.allow_h
            || prev.split_axes != cfg.split_axes
            || prev.gutter_h != cfg.gutter_h
        {
            self.recompute(false, false);
        }
    }

    #[inline]
    fn snap_rect(live: &Live<[f32; 4]>, cache: &Cell<[f32; 4]>, next: [f32; 4]) {
        if cache.get() != next {
            cache.set(next);
            live.snap(next);
        }
    }

    #[inline]
    fn snap_f32(live: &Live<f32>, cache: &Cell<Option<f32>>, next: f32) {
        if cache.get() != Some(next) {
            cache.set(Some(next));
            live.snap(next);
        }
    }

    #[inline]
    fn snap_scalar(live: &Live<f32>, cache: &Cell<f32>, next: f32) {
        if cache.get() != next {
            cache.set(next);
            live.snap(next);
        }
    }

    /// Synchronizes both vertical and horizontal axes from a single `scroll_xy` viewport.
    pub fn sync(&self, pos: ScrollPos) {
        let pos = normalize_pos(pos);
        let scrolled_v = if !self.init_v.replace(true) {
            self.last_off_v.set(pos.offset[1]);
            false
        } else {
            let prev = self.last_off_v.replace(pos.offset[1]);
            (pos.offset[1] - prev).abs() > 0.5
        };
        let scrolled_h = if !self.init_h.replace(true) {
            self.last_off_h.set(pos.offset[0]);
            false
        } else {
            let prev = self.last_off_h.replace(pos.offset[0]);
            (pos.offset[0] - prev).abs() > 0.5
        };
        self.pos_v.set(pos);
        self.pos_h.set(pos);
        self.recompute(scrolled_v, scrolled_h);
    }

    /// Synchronizes only the vertical axis (used when vertical and horizontal viewports are split).
    pub fn sync_v(&self, pos: ScrollPos) {
        let pos = normalize_pos(pos);
        let scrolled = if !self.init_v.replace(true) {
            self.last_off_v.set(pos.offset[1]);
            false
        } else {
            let prev = self.last_off_v.replace(pos.offset[1]);
            (pos.offset[1] - prev).abs() > 0.5
        };
        self.pos_v.set(pos);
        self.recompute(scrolled, false);
    }

    /// Synchronizes only the horizontal axis (used when vertical and horizontal viewports are split).
    pub fn sync_h(&self, pos: ScrollPos) {
        let pos = normalize_pos(pos);
        let scrolled = if !self.init_h.replace(true) {
            self.last_off_h.set(pos.offset[0]);
            false
        } else {
            let prev = self.last_off_h.replace(pos.offset[0]);
            (pos.offset[0] - prev).abs() > 0.5
        };
        self.pos_h.set(pos);
        self.recompute(false, scrolled);
    }

    /// Updates outer scroll-area bounds for split-axis layouts.
    pub fn set_area_rect(&self, rect: [f32; 4]) {
        if !self.cfg.get().split_axes {
            return;
        }
        let prev = self.area_rect.replace(rect);
        if (0..4).any(|i| (prev[i] - rect[i]).abs() > 0.1) {
            self.recompute(false, false);
        }
    }

    /// Updates inner vertical body bounds for split-axis layouts.
    pub fn set_body_rect(&self, rect: [f32; 4]) {
        if !self.cfg.get().split_axes {
            return;
        }
        let prev = self.body_rect.replace(rect);
        if (0..4).any(|i| (prev[i] - rect[i]).abs() > 0.1) {
            self.recompute(false, false);
        }
    }

    /// Updates hover state on the enclosing scroll area (`ScrollBarVisibility::Optional`).
    pub fn set_area_hovered(&self, hovered: bool) {
        self.area_hovered.set(hovered);
        let cfg = self.cfg.get();
        if cfg.visibility != ScrollBarVisibility::Optional {
            return;
        }
        if self.v_ok.get() {
            self.v_pulse_wall.set(None);
            self.v_pulse_ticks.set(0);
            if hovered || self.v_hovered.get() || self.v_dragging.get() {
                self.last_v_op.set(None);
                self.v_op.set(1.0);
            } else {
                self.last_v_op.set(None);
                self.v_op.set(0.0);
            }
        }
        if self.h_ok.get() {
            self.h_pulse_wall.set(None);
            self.h_pulse_ticks.set(0);
            if hovered || self.h_hovered.get() || self.h_dragging.get() {
                self.last_h_op.set(None);
                self.h_op.set(1.0);
            } else {
                self.last_h_op.set(None);
                self.h_op.set(0.0);
            }
        }
    }

    /// Last observed `ScrollPos` on axis (`0` = horizontal, `1` = vertical).
    pub fn scroll_pos(&self, axis: usize) -> ScrollPos {
        if axis == 1 {
            self.pos_v.get()
        } else {
            self.pos_h.get()
        }
    }

    fn set_track_hovered(&self, axis: usize, hovered: bool) {
        let cfg = self.cfg.get();
        let (hov_cell, drag_cell, fill_live, op_live, op_cache, ok_cell, pw, pt) =
            self.axis_refs(axis);
        hov_cell.set(hovered);
        fill_live.set(thumb_target(cfg.style, hovered, drag_cell.get()));
        let track_fill_live = if axis == 1 {
            &self.v_track_fill
        } else {
            &self.h_track_fill
        };
        track_fill_live.set(track_target(cfg.style, hovered));
        if cfg.visibility == ScrollBarVisibility::Optional && ok_cell.get() {
            op_cache.set(None);
            pw.set(None);
            pt.set(0);
            if hovered || self.area_hovered.get() || drag_cell.get() {
                op_live.set(1.0);
            } else {
                op_live.set(0.0);
            }
        }
    }

    fn set_dragging(&self, axis: usize, dragging: bool) {
        let cfg = self.cfg.get();
        let (hov_cell, drag_cell, fill_live, op_live, op_cache, ok_cell, pw, pt) =
            self.axis_refs(axis);
        drag_cell.set(dragging);
        fill_live.set(thumb_target(cfg.style, hov_cell.get(), dragging));
        if cfg.visibility == ScrollBarVisibility::Optional && ok_cell.get() {
            op_cache.set(None);
            if dragging || self.area_hovered.get() || hov_cell.get() {
                pw.set(None);
                pt.set(0);
                op_live.set(1.0);
            } else {
                pw.set(Some(rune::time::now()));
                pt.set(0);
                op_live.pulse(1.0, 0.0, AUTO_HIDE_HOLD);
            }
        }
    }

    fn pulse_axis(&self, axis: usize) {
        let cfg = self.cfg.get();
        let (hov_cell, drag_cell, _, op_live, op_cache, ok_cell, pw, pt) = self.axis_refs(axis);
        if cfg.visibility == ScrollBarVisibility::Optional
            && ok_cell.get()
            && !self.area_hovered.get()
            && !hov_cell.get()
            && !drag_cell.get()
        {
            op_cache.set(None);
            pw.set(Some(rune::time::now()));
            pt.set(0);
            op_live.pulse(1.0, 0.0, AUTO_HIDE_HOLD);
        }
    }

    #[allow(clippy::type_complexity)]
    fn axis_refs(
        &self,
        axis: usize,
    ) -> (
        &Cell<bool>,
        &Cell<bool>,
        &Live<Color>,
        &Live<f32>,
        &Cell<Option<f32>>,
        &Cell<bool>,
        &Cell<Option<Instant>>,
        &Cell<u32>,
    ) {
        if axis == 1 {
            (
                &self.v_hovered,
                &self.v_dragging,
                &self.v_thumb_fill,
                &self.v_op,
                &self.last_v_op,
                &self.v_ok,
                &self.v_pulse_wall,
                &self.v_pulse_ticks,
            )
        } else {
            (
                &self.h_hovered,
                &self.h_dragging,
                &self.h_thumb_fill,
                &self.h_op,
                &self.last_h_op,
                &self.h_ok,
                &self.h_pulse_wall,
                &self.h_pulse_ticks,
            )
        }
    }

    fn recompute(&self, scrolled_v: bool, scrolled_h: bool) {
        let cfg = self.cfg.get();
        if cfg.visibility == ScrollBarVisibility::Never || (!cfg.allow_v && !cfg.allow_h) {
            self.v_ok.set(false);
            self.h_ok.set(false);
            Self::snap_rect(&self.v_track, &self.last_v_track, [0.0; 4]);
            Self::snap_rect(&self.v_thumb, &self.last_v_thumb, [0.0; 4]);
            Self::snap_rect(&self.h_track, &self.last_h_track, [0.0; 4]);
            Self::snap_rect(&self.h_thumb, &self.last_h_thumb, [0.0; 4]);
            Self::snap_f32(&self.v_op, &self.last_v_op, 0.0);
            Self::snap_f32(&self.h_op, &self.last_h_op, 0.0);
            Self::snap_scalar(&self.h_gutter_h, &self.last_h_gutter_h, 0.0);
            return;
        }

        let pos_v = self.pos_v.get();
        let pos_h = self.pos_h.get();
        let rtl_v = pos_v.direction == Direction::Rtl;
        let rtl_h = pos_h.direction == Direction::Rtl;
        let ins = cfg.insets;
        let top_ins = ins.top.max(0.0);
        let bot_ins = ins.bottom.max(0.0);
        let left_ins = ins.left.max(0.0);
        let right_ins = ins.right.max(0.0);

        let (v_avail, h_avail, body_top, area_w, area_h, gutter_h) = if cfg.split_axes {
            let area = self.area_rect.get();
            let body = self.body_rect.get();
            let area_w = if area[2] > 0.0 {
                area[2]
            } else if cfg.allow_h && pos_h.viewport[0] > 0.0 {
                pos_h.viewport[0]
            } else {
                pos_v.viewport[0]
            }
            .max(0.0);
            let vp_h = if pos_v.viewport[1] > 0.0 {
                pos_v.viewport[1]
            } else if body[3] > 0.0 {
                body[3]
            } else {
                area[3].max(0.0)
            };
            let vp_w = if pos_h.viewport[0] > 0.0 {
                pos_h.viewport[0]
            } else {
                area_w
            };
            let top = if area[3] > 0.0 && body[3] > 0.0 {
                (body[1] - area[1]).max(0.0)
            } else {
                0.0
            };
            (
                (vp_h - top_ins - bot_ins).max(0.0),
                (vp_w - left_ins - right_ins).max(0.0),
                top + top_ins,
                area_w,
                top + vp_h,
                cfg.gutter_h && cfg.allow_h,
            )
        } else {
            let vp_w = pos_v.viewport[0].max(0.0);
            let vp_h = pos_v.viewport[1].max(0.0);
            (
                (vp_h - top_ins - bot_ins).max(0.0),
                (vp_w - left_ins - right_ins).max(0.0),
                top_ins,
                vp_w,
                vp_h,
                cfg.gutter_h && cfg.allow_h,
            )
        };

        let show_v = cfg.allow_v && pos_v.max[1] > 0.5 && v_avail >= MIN_THUMB;
        let show_h = cfg.allow_h && pos_h.max[0] > 0.5 && h_avail >= MIN_THUMB;
        let v_corner = if show_v && show_h && !gutter_h {
            BAR_SIZE
        } else {
            0.0
        };
        let h_corner = if show_v && show_h && !gutter_h {
            (BAR_SIZE - right_ins).max(0.0)
        } else {
            0.0
        };
        self.v_avail.set(v_avail);
        self.h_avail.set(h_avail);
        self.v_corner.set(v_corner);
        self.h_corner.set(h_corner);

        let (v_len, v_ok) = track_length(v_avail, pos_v.max[1], 0.0, 0.0, v_corner, 0.0, MIN_THUMB);
        self.v_ok.set(cfg.allow_v && v_ok);
        if cfg.allow_v && v_ok {
            let (thumb_off, thumb_len) = snap_thumb_geometry(pos_v, v_len, 1);
            let x = if rtl_v {
                0.0
            } else {
                (area_w - BAR_SIZE).max(0.0)
            };
            Self::snap_rect(
                &self.v_track,
                &self.last_v_track,
                [x, body_top, BAR_SIZE, v_len],
            );
            Self::snap_rect(
                &self.v_thumb,
                &self.last_v_thumb,
                [0.0, thumb_off, BAR_SIZE, thumb_len],
            );
            self.apply_op(
                &self.v_op,
                &self.last_v_op,
                &self.v_pulse_wall,
                &self.v_pulse_ticks,
                cfg.visibility,
                scrolled_v,
                self.v_hovered.get(),
                self.v_dragging.get(),
            );
        } else {
            self.v_pulse_wall.set(None);
            self.v_pulse_ticks.set(0);
            Self::snap_rect(&self.v_track, &self.last_v_track, [0.0; 4]);
            Self::snap_rect(&self.v_thumb, &self.last_v_thumb, [0.0; 4]);
            Self::snap_f32(&self.v_op, &self.last_v_op, 0.0);
        }

        if cfg.allow_h {
            let (h_len, h_ok) =
                track_length(h_avail, pos_h.max[0], 0.0, 0.0, h_corner, 0.0, MIN_THUMB);
            self.h_ok.set(h_ok);
            if h_ok {
                let (thumb_off, thumb_len) = snap_thumb_geometry(pos_h, h_len, 0);
                let left = if rtl_h {
                    right_ins + h_corner
                } else {
                    left_ins
                };
                let y = if gutter_h {
                    0.0
                } else {
                    (area_h - bot_ins - BAR_SIZE).max(body_top)
                };
                let thumb_x = if rtl_h {
                    (h_len - thumb_off - thumb_len).max(0.0)
                } else {
                    thumb_off
                };
                Self::snap_rect(
                    &self.h_track,
                    &self.last_h_track,
                    [left, y, h_len, BAR_SIZE],
                );
                Self::snap_rect(
                    &self.h_thumb,
                    &self.last_h_thumb,
                    [thumb_x, 0.0, thumb_len, BAR_SIZE],
                );
                Self::snap_scalar(
                    &self.h_gutter_h,
                    &self.last_h_gutter_h,
                    if gutter_h { BAR_SIZE } else { 0.0 },
                );
                self.apply_op(
                    &self.h_op,
                    &self.last_h_op,
                    &self.h_pulse_wall,
                    &self.h_pulse_ticks,
                    cfg.visibility,
                    scrolled_h,
                    self.h_hovered.get(),
                    self.h_dragging.get(),
                );
            } else {
                self.h_pulse_wall.set(None);
                self.h_pulse_ticks.set(0);
                Self::snap_rect(&self.h_track, &self.last_h_track, [0.0; 4]);
                Self::snap_rect(&self.h_thumb, &self.last_h_thumb, [0.0; 4]);
                Self::snap_scalar(&self.h_gutter_h, &self.last_h_gutter_h, 0.0);
                Self::snap_f32(&self.h_op, &self.last_h_op, 0.0);
            }
        } else if self.h_ok.replace(false)
            || self.last_h_track.get() != [0.0; 4]
            || self.last_h_op.get() != Some(0.0)
        {
            self.h_pulse_wall.set(None);
            self.h_pulse_ticks.set(0);
            Self::snap_rect(&self.h_track, &self.last_h_track, [0.0; 4]);
            Self::snap_rect(&self.h_thumb, &self.last_h_thumb, [0.0; 4]);
            Self::snap_scalar(&self.h_gutter_h, &self.last_h_gutter_h, 0.0);
            Self::snap_f32(&self.h_op, &self.last_h_op, 0.0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_op(
        &self,
        op: &Live<f32>,
        cache: &Cell<Option<f32>>,
        pulse_wall: &Cell<Option<Instant>>,
        pulse_ticks: &Cell<u32>,
        vis: ScrollBarVisibility,
        scrolled: bool,
        track_hovered: bool,
        dragging: bool,
    ) {
        match vis {
            ScrollBarVisibility::Always => {
                pulse_wall.set(None);
                pulse_ticks.set(0);
                Self::snap_f32(op, cache, 1.0);
            }
            ScrollBarVisibility::Optional => {
                if self.area_hovered.get() || track_hovered || dragging {
                    cache.set(None);
                    pulse_wall.set(None);
                    pulse_ticks.set(0);
                    op.set(1.0);
                } else if scrolled {
                    // Refresh `op.pulse` sparingly (every >=300ms wall or 24 scroll ticks vs 3s
                    // hold) so consecutive scroll ticks keep `node_tracks_fingerprint` stable and
                    // hit Rune's `try_spatial_pure_scroll` fast path.
                    let ticks = pulse_ticks.get();
                    let due = match pulse_wall.get() {
                        None => true,
                        Some(w) => ticks >= 24 || w.elapsed() >= Duration::from_millis(300),
                    };
                    if due {
                        cache.set(None);
                        pulse_wall.set(Some(rune::time::now()));
                        pulse_ticks.set(0);
                        op.pulse(1.0, 0.0, AUTO_HIDE_HOLD);
                    } else {
                        pulse_ticks.set(ticks + 1);
                    }
                }
            }
            ScrollBarVisibility::Never => {
                pulse_wall.set(None);
                pulse_ticks.set(0);
                Self::snap_f32(op, cache, 0.0);
            }
        }
    }
}

/// Retrieves or initializes persistent `Live` scrollbar handles in `store` under `(scope, sb_key)`.
pub fn get_or_init_handles(
    store: &WidgetStore,
    scope: &str,
    sb_key: &str,
) -> Rc<OverlayScrollBarHandles> {
    store
        .get_or_insert_with::<OverlayScrollBarStore>(scope, sb_key, OverlayScrollBarStore::default)
        .0
}

/// Snaps thumb length to a multiple of `4.0` logical points (`>= MIN_THUMB`) whenever the
/// track has headroom, so `len * scale` is an exact integer at `1.0x`, `1.25x`, `1.5x`,
/// `1.75x`, `2.0x`, `2.5x`, and `3.0x` DPI. This keeps Rune's `SpatialKind::LiveRect`
/// `snap_box_px` extent invariant across all thumb offsets so `try_spatial_pure_scroll` hits.
fn snap_thumb_geometry(pos: ScrollPos, track_len: f32, axis: usize) -> (f32, f32) {
    let g = thumb_along(pos, track_len, MIN_THUMB, axis, 0.0);
    let max_q = (track_len / 4.0).floor() * 4.0;
    let len = if max_q >= MIN_THUMB {
        ((g.length / 4.0).round() * 4.0).clamp(MIN_THUMB, max_q)
    } else {
        g.length.min(track_len).max(0.0)
    };
    let travel = (track_len - len).max(0.0);
    let offset = if pos.max[axis] > 0.0 && travel > 0.0 {
        travel * (pos.offset[axis] / pos.max[axis]).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (offset, len)
}

fn snap_scroll_offset(pos: ScrollPos, track_len: f32, thumb_offset: f32, axis: usize) -> f32 {
    let (_, len) = snap_thumb_geometry(pos, track_len, axis);
    let travel = (track_len - len).max(0.0);
    if travel <= 0.0 || !thumb_offset.is_finite() {
        return pos.offset[axis].clamp(0.0, pos.max[axis].max(0.0));
    }
    ((thumb_offset / travel) * pos.max[axis]).clamp(0.0, pos.max[axis].max(0.0))
}

fn scroll_axis_to(tx: &mut Tx, vp_key: &str, axis: usize, val: f32, other: f32) {
    if axis == 0 {
        tx.scroll_bar_to(vp_key, val, other);
    } else {
        tx.scroll_bar_to(vp_key, other, val);
    }
}

/// Builds a `Live`-positioned overlay scrollbar track + draggable pill thumb for `axis` (`0` = X, `1` = Y).
pub fn build_scrollbar_track(
    handles: Rc<OverlayScrollBarHandles>,
    axis: usize,
    bar_prefix: &str,
    vp_key: String,
    visibility: ScrollBarVisibility,
    _style: OverlayScrollBarStyle,
) -> El {
    let (track_key, thumb_key, track_live, thumb_live, op_live, fill_live, track_fill_live) =
        if axis == 1 {
            (
                format!("{bar_prefix}/v-scrollbar"),
                format!("{bar_prefix}/v-scrollbar-thumb"),
                &handles.v_track,
                &handles.v_thumb,
                &handles.v_op,
                &handles.v_thumb_fill,
                &handles.v_track_fill,
            )
        } else {
            (
                format!("{bar_prefix}/h-scrollbar"),
                format!("{bar_prefix}/h-scrollbar-thumb"),
                &handles.h_track,
                &handles.h_thumb,
                &handles.h_op,
                &handles.h_thumb_fill,
                &handles.h_track_fill,
            )
        };

    let thumb = el()
        .key(thumb_key)
        .absolute(0.0, 0.0)
        .live_rect(thumb_live.smooth(Spring::NONE))
        .radius(BAR_SIZE * 0.5)
        .live_fill(fill_live.smooth_with(Curve::tween(0.15, Easing::EASE_OUT)));

    let op_prop = match visibility {
        ScrollBarVisibility::Optional => op_live
            .smooth_with(Anim::INSTANT)
            .rest_with(Curve::tween(0.24, Easing::EASE_OUT)),
        ScrollBarVisibility::Always | ScrollBarVisibility::Never => {
            op_live.smooth_with(Anim::INSTANT).rest_with(Anim::INSTANT)
        }
    };

    let h_hov = Rc::clone(&handles);
    let vpk = vp_key.clone();
    el().key(track_key)
        .absolute(0.0, 0.0)
        .live_rect(track_live.smooth(Spring::NONE))
        .live_opacity(op_prop)
        .a11y_hidden()
        .wheel_scrolls(vp_key)
        .cursor(Cursor::Pointer)
        .live_fill(track_fill_live.smooth_with(Curve::tween(0.15, Easing::EASE_OUT)))
        .on_hover_change_any(move |hovered: bool, tx: &mut Tx| {
            tx.live_only();
            h_hov.set_track_hovered(axis, hovered);
        })
        .on_drag_any(move |d: &mut Drag, tx: &mut Tx| {
            tx.live_only();
            let at = if axis == 1 {
                handles.pos_v.get()
            } else {
                handles.pos_h.get()
            };
            let avail = if axis == 1 {
                handles.v_avail.get()
            } else {
                handles.h_avail.get()
            };
            let corner = if axis == 1 {
                handles.v_corner.get()
            } else {
                handles.h_corner.get()
            };
            let rtl = at.direction == Direction::Rtl;
            let (track_len, ok) =
                track_length(avail, at.max[axis], 0.0, 0.0, corner, 0.0, MIN_THUMB);
            if !ok {
                return;
            }
            let local_pos = if axis == 1 {
                d.y
            } else if rtl {
                (track_len - d.x).clamp(0.0, track_len)
            } else {
                d.x
            };
            match d.phase {
                Phase::Down => {
                    let (offset, length) = snap_thumb_geometry(at, track_len, axis);
                    let g = ThumbGeometry { offset, length };
                    let action = classify_track_press(local_pos, g, true, |off| {
                        snap_scroll_offset(at, track_len, off, axis)
                    });
                    match action {
                        TrackPressAction::GrabThumb { grab, .. } => {
                            handles.set_dragging(axis, true);
                            d.set_data_xy([1.0, 0.0]);
                            d.set_data_rect([at.offset[axis], grab, track_len, at.offset[1 - axis]]);
                        }
                        TrackPressAction::Jump { offset, .. } => {
                            d.set_data_xy([0.0, 0.0]);
                            d.set_data_rect([at.offset[axis], 0.0, track_len, at.offset[1 - axis]]);
                            handles.pulse_axis(axis);
                            scroll_axis_to(tx, &vpk, axis, offset, at.offset[1 - axis]);
                        }
                        TrackPressAction::Page { toward } => {
                            let step = at.viewport[axis].max(0.0) * toward as f32;
                            let offset = (at.offset[axis] + step).clamp(0.0, at.max[axis]);
                            d.set_data_xy([0.0, 0.0]);
                            d.set_data_rect([at.offset[axis], 0.0, track_len, at.offset[1 - axis]]);
                            handles.pulse_axis(axis);
                            scroll_axis_to(tx, &vpk, axis, offset, at.offset[1 - axis]);
                        }
                    }
                }
                Phase::Move => {
                    if d.data_xy()[0] < 0.5 {
                        return;
                    }
                    let [_, grab, saved_len, _] = d.data_rect();
                    let next = snap_scroll_offset(at, saved_len, local_pos - grab, axis);
                    scroll_axis_to(tx, &vpk, axis, next, at.offset[1 - axis]);
                }
                Phase::Up => {
                    if d.data_xy()[0] >= 0.5 {
                        handles.set_dragging(axis, false);
                        if d.cancelled() {
                            let [orig_axis, _, _, orig_other] = d.data_rect();
                            scroll_axis_to(tx, &vpk, axis, orig_axis, orig_other);
                        }
                    }
                }
            }
        })
        .child(thumb)
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Key, ScrollPos, ScrollSpec, col, el};

    use crate::primitives::overlay_scrollbar::{
        BAR_SIZE, OverlayScrollBarInsets, OverlayScrollBarStyle, ScrollBarConfig,
        ScrollBarVisibility, build_scrollbar_track, get_or_init_handles,
    };
    use crate::testing::RuneTestHarness;

    #[test]
    fn overlay_scrollbar_respects_insets_drags_with_zero_rebuilds_and_escape_rollback() {
        let insets = OverlayScrollBarInsets {
            top: 36.0,
            bottom: 28.0,
            left: 90.0,
            right: 80.0,
        };

        let mut h = RuneTestHarness::new(
            (),
            move |_, cx| {
                let theme = cx.theme();
                let handles = get_or_init_handles(cx.store(), cx.scope(), "demo/sb");
                let style = OverlayScrollBarStyle::desktop_grid(theme);
                handles.configure(ScrollBarConfig {
                    visibility: ScrollBarVisibility::Always,
                    allow_v: true,
                    allow_h: true,
                    split_axes: false,
                    gutter_h: false,
                    insets,
                    style,
                });
                let h_sync = Rc::clone(&handles);
                let vp = col()
                    .key("demo-vp")
                    .size(400.0, 240.0)
                    .scroll(ScrollSpec {
                        stick_bottom: false,
                    })
                    .scroll_xy()
                    .chain_scroll_offset(move |pos: ScrollPos| h_sync.sync(pos))
                    .child(el().size(1200.0, 2400.0));

                el().key("demo-area")
                    .size(400.0, 240.0)
                    .child(vp)
                    .child(build_scrollbar_track(
                        Rc::clone(&handles),
                        1,
                        "demo",
                        "demo-vp".into(),
                        ScrollBarVisibility::Always,
                        style,
                    ))
                    .child(build_scrollbar_track(
                        handles,
                        0,
                        "demo",
                        "demo-vp".into(),
                        ScrollBarVisibility::Always,
                        style,
                    ))
            },
            (440.0, 280.0),
        );
        h.pump_frames(3, 1.0 / 60.0);

        let area = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("demo-area"))
            .unwrap()
            .rect;
        let v_track = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("demo/v-scrollbar"))
            .unwrap()
            .rect;
        let h_track = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("demo/h-scrollbar"))
            .unwrap()
            .rect;
        let v_thumb = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("demo/v-scrollbar-thumb"))
            .unwrap()
            .rect;

        // 1. Vertical track starts below header inset (`top=36`) and leaves bottom inset + horizontal bar corner.
        assert!(
            (v_track[1] - (area[1] + 36.0)).abs() < 1.0,
            "v_track={v_track:?}, area={area:?}"
        );
        assert!(
            (v_track[3] - (240.0 - 36.0 - 28.0 - BAR_SIZE)).abs() < 1.0,
            "v_track={v_track:?}"
        );
        // 2. Horizontal track aligns strictly between left (`90`) and right (`80`) pinned columns.
        assert!(
            (h_track[0] - (area[0] + 90.0)).abs() < 1.0,
            "h_track={h_track:?}, area={area:?}"
        );
        assert!(
            (h_track[2] - (400.0 - 90.0 - 80.0)).abs() < 1.0,
            "h_track={h_track:?}"
        );
        assert!(
            (h_track[1] - (area[1] + 240.0 - 28.0 - BAR_SIZE)).abs() < 1.0,
            "h_track={h_track:?}"
        );

        // 3. Drag vertical thumb with zero view rebuilds, then Escape rolls back scroll offset to 0.
        let rebuilds0 = h.runtime().stats.rebuilds;
        let tx = v_thumb[0] + v_thumb[2] * 0.5;
        let ty = v_thumb[1] + v_thumb[3] * 0.5;
        h.runtime_mut().pointer_move(tx, ty);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_down(tx, ty);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_move(tx, ty + 80.0);
        h.pump_frames(2, 1.0 / 60.0);

        let handles = get_or_init_handles(&h.store(), "", "demo/sb");
        assert!(
            handles.scroll_pos(1).offset[1] > 400.0,
            "thumb drag must scrub viewport"
        );
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "scrollbar drag must cause 0 view rebuilds"
        );

        h.press_key(Key::Escape);
        h.step(1.0 / 60.0);
        h.runtime_mut().pointer_up(tx, ty + 80.0);
        h.pump_frames(3, 1.0 / 60.0);
        assert!(
            handles.scroll_pos(1).offset[1].abs() < 1.0,
            "Escape must restore original scroll offset"
        );
        assert_eq!(
            h.runtime().stats.rebuilds,
            rebuilds0,
            "Escape rollback must cause 0 view rebuilds"
        );
        assert!(
            h.next_wake().is_none(),
            "scrollbar must settle to 0-FPS idle"
        );
    }

    #[test]
    fn snap_thumb_geometry_preserves_device_pixel_extent_across_dpi_and_offsets() {
        use super::snap_thumb_geometry;
        let max = 6200.0_f32;
        let track_len = 836.0_f32;
        for step in 0..=50 {
            let mut pos = ScrollPos::default();
            pos.viewport = [1200.0, 836.0];
            pos.max = [0.0, max];
            pos.offset = [0.0, max * (step as f32 / 50.0)];
            let (off, len) = snap_thumb_geometry(pos, track_len, 1);
            assert!(
                (len % 4.0).abs() < 1e-4,
                "thumb len {len} must be a multiple of 4.0 pt"
            );
            assert!(
                off >= -1e-4 && off + len <= track_len + 1e-4,
                "out of bounds: off={off}, len={len}"
            );
            for s in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
                let want = (len * s).round();
                let got = ((off + len) * s).round() - (off * s).round();
                assert!(
                    (got - want).abs() < 1e-4,
                    "DPI extent drift at scale={s} step={step}: off={off}, len={len}, got={got}, want={want}"
                );
            }
        }
    }
}
