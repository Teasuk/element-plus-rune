//! Element Plus `2.14.10` `ColorPicker` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/color-picker/` and
//! `.ref/element-plus/packages/theme-chalk/src/{color-picker,color-picker-panel}.scss`.
//!
//! Built self-contained on `ep_primitives` and `ep_tokens` (zero dependency on
//! `color_picker_panel` or `crate::data::*`):
//! - Swatch trigger (`.w_fit()`, `ComponentSize` Large 40 / Default 32 / Small 24, disabled,
//!   checkerboard alpha preview, official `ARROW_DOWN` / `CLOSE` icons, `.keyboard_focus_only()`).
//! - Anchored floating panel via [`PopperFrame`] + `cx.push_popup`, paired with
//!   [`PopupDismiss::attach_outside_press`], `.on_escape_handler(...)`, and `.focus_return(...)`.
//! - 3-layer 2D SV palette (`pure_hue` + white `FRAC_PI_2` + black `0.0`, no manual
//!   `srgb_to_linear` on stops), vertical Hue slider (`PI`, 7 stops), horizontal Alpha slider
//!   (`FRAC_PI_2`), 1:1 [`DragSession`] drag math with full `[h, s, v, a]` snapshot rollback on
//!   `d.cancelled()` (`Escape` mid-drag restores without dismissing popper), and borderless
//!   [`ConcentricRing`] thumb indicators (zero circular `.border(...)`).
//! - Predefine swatches, editable footer color input (`rune::text_input` when `TextEditPool` is
//!   attached, or store-backed editable textbox fallback), and lazy-localized `Clear` / `Confirm`
//!   buttons from `cx.locale().colorpicker`.

use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use rune::{
    Align, BoolHandler, Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Live,
    Phase, Shadow, StateAccess, TextEdit, Tx, TxHandler, el, row, text, text_input,
};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{ARROW_DOWN, CLOSE};
use ep_primitives::icons::ElIcon;
use ep_primitives::ime::write_slot_text;
use ep_primitives::primitives::{
    ConcentricRing, DragSession, FieldChrome, PartModifiers, PopperFrame, PopupDismiss,
    PopupWidthMode,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{
    ComponentSize, Placement, Variant, hex, hsv_to_rgb, linear_to_srgb, rgb_to_hsv, rgba,
};

use crate::basic::Button;

// Official Element Plus `color-picker-panel.scss` layout metrics (logical px).
const SV_WIDTH: f32 = 280.0;
const SV_HEIGHT: f32 = 180.0;
const SLIDER_WRAPPER_GAP: f32 = 8.0;
const HUE_WIDTH: f32 = 12.0;
const PANEL_CONTENT_WIDTH: f32 = SV_WIDTH + SLIDER_WRAPPER_GAP + HUE_WIDTH; // 300px
const PANEL_PADDING: f32 = 12.0;
const PANEL_GAP: f32 = 8.0;
const POPUP_GAP: f32 = 0.0;
const ALPHA_HEIGHT: f32 = 12.0;
const THUMB_OUTER_SIZE: f32 = 12.0;
const THUMB_STROKE_PX: f32 = 2.0;
const SLIDER_THUMB_THICKNESS: f32 = 4.0;
const SLIDER_THUMB_RADIUS: f32 = 1.0;
const PREDEFINE_SWATCH_SIZE: f32 = 20.0;
const PREDEFINE_GAP: f32 = 8.0;
const FOOTER_INPUT_WIDTH: f32 = 160.0;
const FOOTER_INPUT_HEIGHT: f32 = 24.0;
const CHECKER_PANEL_CELL: f32 = 6.0;
const CHECKER_SWATCH_CELL: f32 = 5.0;
const DEFAULT_FALLBACK_HSVA: HsvaColor = HsvaColor {
    h: 0.0,
    s: 1.0,
    v: 1.0,
    a: 1.0,
};

/// Output color format matching Element Plus `colorFormat` (`hex`, `rgb`, `hsl`, `hsv`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorPickerFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsv,
}

impl ColorPickerFormat {
    /// Canonical Element Plus format keyword.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
            Self::Hsv => "hsv",
        }
    }

    /// Parses a format keyword case-insensitively (`hex`, `rgb`, `rgba`, `hsl`, `hsla`, `hsv`, `hsva`).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "hex" | "hex8" => Some(Self::Hex),
            "rgb" | "rgba" => Some(Self::Rgb),
            "hsl" | "hsla" => Some(Self::Hsl),
            "hsv" | "hsva" => Some(Self::Hsv),
            _ => None,
        }
    }
}

/// Semantic sub-parts of [`ColorPicker`] customizable via [`PartModifiers<ColorPickerPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerPart {
    Root,
    Trigger,
    Color,
    Icon,
    Panel,
    SvPanel,
    HueSlider,
    AlphaSlider,
    Predefine,
    Footer,
    Input,
    ClearButton,
    ConfirmButton,
}

/// Type-erased callback invoked when the committed color value changes (`None` when cleared).
pub type ColorPickerChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;
/// Type-erased callback invoked whenever the active draft color changes while picking.
pub type ColorPickerActiveChangeFn = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;
/// Type-erased callback invoked when the popper open state changes.
pub type ColorPickerOpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

#[derive(Clone, Copy, Debug, PartialEq)]
struct HsvaColor {
    h: f32, // [0.0, 360.0)
    s: f32, // [0.0, 1.0]
    v: f32, // [0.0, 1.0]
    a: f32, // [0.0, 1.0]
}

impl HsvaColor {
    fn new(h: f32, s: f32, v: f32, a: f32) -> Self {
        Self {
            h: if h.is_finite() {
                h.rem_euclid(360.0)
            } else {
                0.0
            },
            s: if s.is_finite() {
                s.clamp(0.0, 1.0)
            } else {
                0.0
            },
            v: if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            },
            a: if a.is_finite() {
                a.clamp(0.0, 1.0)
            } else {
                1.0
            },
        }
    }

    fn pure_hue(self) -> Color {
        hsv_to_rgb(self.h, 1.0, 1.0)
    }

    fn to_opaque_color(self) -> Color {
        hsv_to_rgb(self.h, self.s, self.v)
    }

    fn to_rune_color(self) -> Color {
        hsv_to_rgb(self.h, self.s, self.v).alpha(self.a)
    }

    fn to_rgb_u8(self) -> (u8, u8, u8) {
        let c = self.to_opaque_color();
        let r = (linear_to_srgb(c.r).clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (linear_to_srgb(c.g).clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (linear_to_srgb(c.b).clamp(0.0, 1.0) * 255.0).round() as u8;
        (r, g, b)
    }

    fn to_hsl(self) -> (f32, f32, f32) {
        let l = self.v * (1.0 - self.s * 0.5);
        let s = if l <= 1e-6 || (1.0 - l) <= 1e-6 {
            0.0
        } else {
            (self.v - l) / l.min(1.0 - l)
        };
        (self.h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
    }

    fn from_hsl(h: f32, s: f32, l: f32, a: f32) -> Self {
        let s = s.clamp(0.0, 1.0);
        let l = l.clamp(0.0, 1.0);
        let v = l + s * l.min(1.0 - l);
        let sv = if v <= 1e-6 { 0.0 } else { 2.0 * (1.0 - l / v) };
        Self::new(h, sv, v, a)
    }

    fn from_rune_color(c: Color) -> Self {
        let (h, s, v) = rgb_to_hsv(c);
        Self::new(h, s, v, c.a)
    }

    fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim();
        if s.is_empty() {
            return None;
        }
        if let Some(hex_body) = s.strip_prefix('#') {
            return parse_hex_hsva(hex_body);
        }
        let lower = s.to_ascii_lowercase();
        if let Some(args) = strip_func(&lower, "rgba(").or_else(|| strip_func(&lower, "rgb(")) {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 || parts.len() == 4 {
                let r = parse_rgb_channel(parts[0])?;
                let g = parse_rgb_channel(parts[1])?;
                let b = parse_rgb_channel(parts[2])?;
                let a = if parts.len() == 4 {
                    parse_alpha(parts[3])?
                } else {
                    1.0
                };
                return Some(Self::from_rune_color(rgba(r, g, b, a)));
            }
            return None;
        }
        if let Some(args) = strip_func(&lower, "hsla(").or_else(|| strip_func(&lower, "hsl(")) {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 || parts.len() == 4 {
                let h = parse_hue_deg(parts[0])?;
                let sat = parse_percent_or_unit(parts[1])?;
                let light = parse_percent_or_unit(parts[2])?;
                let a = if parts.len() == 4 {
                    parse_alpha(parts[3])?
                } else {
                    1.0
                };
                return Some(Self::from_hsl(h, sat, light, a));
            }
            return None;
        }
        if let Some(args) = strip_func(&lower, "hsva(").or_else(|| strip_func(&lower, "hsv(")) {
            let parts: Vec<&str> = args.split(',').map(str::trim).collect();
            if parts.len() == 3 || parts.len() == 4 {
                let h = parse_hue_deg(parts[0])?;
                let sat = parse_percent_or_unit(parts[1])?;
                let val = parse_percent_or_unit(parts[2])?;
                let a = if parts.len() == 4 {
                    parse_alpha(parts[3])?
                } else {
                    1.0
                };
                return Some(Self::new(h, sat, val, a));
            }
            return None;
        }
        // Fallback: allow bare 3/4/6/8-digit hex strings without leading '#'.
        if matches!(s.len(), 3 | 4 | 6 | 8) && s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return parse_hex_hsva(s);
        }
        None
    }

    fn format(self, format: Option<ColorPickerFormat>, show_alpha: bool) -> String {
        let effective_fmt = format.unwrap_or(if show_alpha {
            ColorPickerFormat::Rgb
        } else {
            ColorPickerFormat::Hex
        });
        let a = if show_alpha {
            self.a.clamp(0.0, 1.0)
        } else {
            1.0
        };
        match effective_fmt {
            ColorPickerFormat::Hex => {
                let (r, g, b) = self.to_rgb_u8();
                if show_alpha {
                    let au = (a * 255.0).round().clamp(0.0, 255.0) as u8;
                    format!("#{r:02x}{g:02x}{b:02x}{au:02x}")
                } else {
                    format!("#{r:02x}{g:02x}{b:02x}")
                }
            }
            ColorPickerFormat::Rgb => {
                let (r, g, b) = self.to_rgb_u8();
                if show_alpha {
                    format!("rgba({r}, {g}, {b}, {})", format_alpha(a))
                } else {
                    format!("rgb({r}, {g}, {b})")
                }
            }
            ColorPickerFormat::Hsl => {
                let (h, s, l) = self.to_hsl();
                let hi = h.round() as i32 % 360;
                let si = (s * 100.0).round() as i32;
                let li = (l * 100.0).round() as i32;
                if show_alpha {
                    format!("hsla({hi}, {si}%, {li}%, {})", format_alpha(a))
                } else {
                    format!("hsl({hi}, {si}%, {li}%)")
                }
            }
            ColorPickerFormat::Hsv => {
                let hi = self.h.round() as i32 % 360;
                let si = (self.s * 100.0).round() as i32;
                let vi = (self.v * 100.0).round() as i32;
                if show_alpha {
                    format!("hsva({hi}, {si}%, {vi}%, {})", format_alpha(a))
                } else {
                    format!("hsv({hi}, {si}%, {vi}%)")
                }
            }
        }
    }

    fn approx_eq(self, other: Self, show_alpha: bool) -> bool {
        let (r1, g1, b1) = self.to_rgb_u8();
        let (r2, g2, b2) = other.to_rgb_u8();
        let rgb_match = r1.abs_diff(r2) <= 1 && g1.abs_diff(g2) <= 1 && b1.abs_diff(b2) <= 1;
        if show_alpha {
            rgb_match && (self.a - other.a).abs() <= 0.015
        } else {
            rgb_match
        }
    }
}

fn strip_func<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    s.strip_prefix(prefix)?.strip_suffix(')')
}

fn parse_hex_hsva(body: &str) -> Option<HsvaColor> {
    let bytes = body.as_bytes();
    let (r, g, b, a) = match bytes.len() {
        3 => {
            let r = u8::from_str_radix(&body[0..1], 16).ok()?;
            let g = u8::from_str_radix(&body[1..2], 16).ok()?;
            let b = u8::from_str_radix(&body[2..3], 16).ok()?;
            (r * 17, g * 17, b * 17, 1.0)
        }
        4 => {
            let r = u8::from_str_radix(&body[0..1], 16).ok()?;
            let g = u8::from_str_radix(&body[1..2], 16).ok()?;
            let b = u8::from_str_radix(&body[2..3], 16).ok()?;
            let a = u8::from_str_radix(&body[3..4], 16).ok()?;
            (r * 17, g * 17, b * 17, (a * 17) as f32 / 255.0)
        }
        6 => {
            let r = u8::from_str_radix(&body[0..2], 16).ok()?;
            let g = u8::from_str_radix(&body[2..4], 16).ok()?;
            let b = u8::from_str_radix(&body[4..6], 16).ok()?;
            (r, g, b, 1.0)
        }
        8 => {
            let r = u8::from_str_radix(&body[0..2], 16).ok()?;
            let g = u8::from_str_radix(&body[2..4], 16).ok()?;
            let b = u8::from_str_radix(&body[4..6], 16).ok()?;
            let a = u8::from_str_radix(&body[6..8], 16).ok()?;
            (r, g, b, a as f32 / 255.0)
        }
        _ => return None,
    };
    Some(HsvaColor::from_rune_color(rgba(r, g, b, a)))
}

fn parse_rgb_channel(s: &str) -> Option<u8> {
    if let Some(pct) = s.strip_suffix('%') {
        let v: f32 = pct.trim().parse().ok()?;
        Some(((v / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8)
    } else {
        let v: f32 = s.parse().ok()?;
        Some(v.round().clamp(0.0, 255.0) as u8)
    }
}

fn parse_hue_deg(s: &str) -> Option<f32> {
    let cleaned = s.strip_suffix("deg").unwrap_or(s).trim();
    let v: f32 = cleaned.parse().ok()?;
    v.is_finite().then(|| v.rem_euclid(360.0))
}

fn parse_percent_or_unit(s: &str) -> Option<f32> {
    if let Some(pct) = s.strip_suffix('%') {
        let v: f32 = pct.trim().parse().ok()?;
        v.is_finite().then(|| (v / 100.0).clamp(0.0, 1.0))
    } else {
        let v: f32 = s.parse().ok()?;
        if !v.is_finite() {
            return None;
        }
        // Match Element Plus `predefined-color.vue` (`hsv(51, 100, 98)` uses 0..100 without '%').
        let norm = if v > 1.0 { v / 100.0 } else { v };
        Some(norm.clamp(0.0, 1.0))
    }
}

fn parse_alpha(s: &str) -> Option<f32> {
    if let Some(pct) = s.strip_suffix('%') {
        let v: f32 = pct.trim().parse().ok()?;
        v.is_finite().then(|| (v / 100.0).clamp(0.0, 1.0))
    } else {
        let v: f32 = s.parse().ok()?;
        v.is_finite().then(|| v.clamp(0.0, 1.0))
    }
}

fn format_alpha(a: f32) -> String {
    let rounded = (a.clamp(0.0, 1.0) * 100.0).round() / 100.0;
    let s = format!("{rounded:.2}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[derive(Clone, Debug)]
struct ColorPickerStoreState {
    initialized: bool,
    value: Option<String>,
    open: bool,
    was_open: bool,
    last_committed: Option<String>,
    draft_hsva: Option<HsvaColor>,
    draft_text: String,
    input_editing: bool,
    dragging: bool,
    trigger_rect: Live<[f32; 4]>,
}

impl Default for ColorPickerStoreState {
    fn default() -> Self {
        Self {
            initialized: false,
            value: None,
            open: false,
            was_open: false,
            last_committed: None,
            draft_hsva: None,
            draft_text: String::new(),
            input_editing: false,
            dragging: false,
            trigger_rect: Live::new([0.0; 4]),
        }
    }
}

#[derive(Clone)]
struct PickerActionCfg {
    store: WidgetStore,
    scope: String,
    key: String,
    input_key: String,
    trigger_key: String,
    show_alpha: bool,
    color_format: Option<ColorPickerFormat>,
    value_controlled: bool,
    open_controlled: bool,
    use_pooled_input: bool,
    on_change: Option<ColorPickerChangeFn>,
    on_active_change: Option<ColorPickerActiveChangeFn>,
    on_clear: Option<TxHandler>,
    on_open_change: Option<ColorPickerOpenChangeFn>,
}

impl PickerActionCfg {
    fn sync_input_text(&self, formatted: &str) {
        if self.use_pooled_input {
            write_slot_text(&self.store, &self.scope, &self.input_key, formatted);
        }
    }

    fn apply_draft_hsva(&self, mut sa: StateAccess<'_>, hsva: HsvaColor, tx: &mut Tx) {
        let formatted = hsva.format(self.color_format, self.show_alpha);
        self.store
            .update::<ColorPickerStoreState>(&self.scope, &self.key, ColorPickerStoreState::default, |st| {
                st.draft_hsva = Some(hsva);
                st.draft_text = formatted.clone();
                st.input_editing = false;
            });
        self.sync_input_text(&formatted);
        if let Some(ref cb) = self.on_active_change {
            cb(sa.reborrow(), Some(&formatted), tx);
        }
        tx.instant();
    }

    fn reset_draft_to_committed(&self, committed: Option<&str>) {
        let next_hsva = committed.and_then(HsvaColor::parse);
        let next_text = next_hsva
            .map(|c| c.format(self.color_format, self.show_alpha))
            .unwrap_or_default();
        self.store
            .update::<ColorPickerStoreState>(&self.scope, &self.key, ColorPickerStoreState::default, |st| {
                st.draft_hsva = next_hsva;
                st.draft_text = next_text.clone();
                st.input_editing = false;
                st.dragging = false;
            });
        self.sync_input_text(&next_text);
    }

    fn close_and_reset(&self, mut sa: StateAccess<'_>, tx: &mut Tx, current_committed: Option<&str>) {
        let next_hsva = current_committed.and_then(HsvaColor::parse);
        let next_text = next_hsva
            .map(|c| c.format(self.color_format, self.show_alpha))
            .unwrap_or_default();
        self.store
            .update::<ColorPickerStoreState>(&self.scope, &self.key, ColorPickerStoreState::default, |st| {
                if !self.open_controlled {
                    st.open = false;
                }
                st.dragging = false;
                st.input_editing = false;
                st.draft_hsva = next_hsva;
                st.draft_text = next_text.clone();
            });
        self.sync_input_text(&next_text);
        if let Some(ref cb) = self.on_open_change {
            cb(sa.reborrow(), false, tx);
        }
        tx.instant();
    }

    fn confirm_current(
        &self,
        mut sa: StateAccess<'_>,
        tx: &mut Tx,
        typed_text_override: Option<String>,
    ) {
        let snap = self
            .store
            .get_or_insert_with(&self.scope, &self.key, ColorPickerStoreState::default);
        let raw_text = typed_text_override.unwrap_or_else(|| snap.draft_text.clone());
        let resolved_hsva = if snap.input_editing && !raw_text.trim().is_empty() {
            HsvaColor::parse(&raw_text).or(snap.draft_hsva)
        } else if raw_text.trim().is_empty() {
            None
        } else {
            snap.draft_hsva.or_else(|| HsvaColor::parse(&raw_text))
        };
        let next_val = resolved_hsva.map(|c| c.format(self.color_format, self.show_alpha));
        self.store
            .update::<ColorPickerStoreState>(&self.scope, &self.key, ColorPickerStoreState::default, |st| {
                st.initialized = true;
                if !self.value_controlled {
                    st.value = next_val.clone();
                }
                if !self.open_controlled {
                    st.open = false;
                }
                st.dragging = false;
                st.input_editing = false;
                st.draft_hsva = resolved_hsva;
                st.draft_text = next_val.clone().unwrap_or_default();
                st.last_committed = next_val.clone();
            });
        self.sync_input_text(next_val.as_deref().unwrap_or(""));
        if let Some(ref cb) = self.on_change {
            cb(sa.reborrow(), next_val.as_deref(), tx);
        }
        if let Some(ref cb) = self.on_open_change {
            cb(sa.reborrow(), false, tx);
        }
        tx.focus(&self.trigger_key, false);
        tx.instant();
    }

    fn clear_current(&self, mut sa: StateAccess<'_>, tx: &mut Tx) {
        self.store
            .update::<ColorPickerStoreState>(&self.scope, &self.key, ColorPickerStoreState::default, |st| {
                st.initialized = true;
                if !self.value_controlled {
                    st.value = None;
                }
                if !self.open_controlled {
                    st.open = false;
                }
                st.dragging = false;
                st.input_editing = false;
                st.draft_hsva = None;
                st.draft_text.clear();
                st.last_committed = None;
            });
        self.sync_input_text("");
        if let Some(ref cb) = self.on_change {
            cb(sa.reborrow(), None, tx);
        }
        if let Some(ref cb) = self.on_clear {
            cb.call(sa.reborrow(), tx);
        }
        if let Some(ref cb) = self.on_open_change {
            cb(sa.reborrow(), false, tx);
        }
        tx.focus(&self.trigger_key, false);
        tx.instant();
    }
}

/// Element Plus `2.14.10` `ColorPicker` widget (`<el-color-picker>`).
pub struct ColorPicker {
    key: String,
    value: Option<Option<String>>,
    default_value: Option<String>,
    open: Option<bool>,
    show_alpha: bool,
    color_format: Option<ColorPickerFormat>,
    size: Option<ComponentSize>,
    disabled: Option<bool>,
    clearable: bool,
    placement: Placement,
    predefine: Vec<String>,
    aria_label: Option<String>,
    on_change: Option<ColorPickerChangeFn>,
    on_active_change: Option<ColorPickerActiveChangeFn>,
    on_clear: Option<TxHandler>,
    on_open_change: Option<ColorPickerOpenChangeFn>,
    parts: PartModifiers<ColorPickerPart>,
}

impl ColorPicker {
    /// Creates a new [`ColorPicker`] builder keyed at `key`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: None,
            default_value: None,
            open: None,
            show_alpha: false,
            color_format: None,
            size: None,
            disabled: None,
            clearable: true,
            placement: Placement::Bottom,
            predefine: Vec::new(),
            aria_label: None,
            on_change: None,
            on_active_change: None,
            on_clear: None,
            on_open_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Overrides the element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    /// Sets a controlled color value (`Some(Some("#409EFF"))` or `Some(None)` for empty).
    pub fn value(mut self, value: Option<impl Into<String>>) -> Self {
        self.value = Some(value.map(Into::into));
        self
    }

    /// Sets an uncontrolled initial color value.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Sets controlled open state for the floating picker panel.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Enables or disables the alpha transparency slider and checkerboard preview.
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    /// Sets the emitted/displayed color format (`hex`, `rgb`, `hsl`, `hsv`).
    pub fn color_format(mut self, format: ColorPickerFormat) -> Self {
        self.color_format = Some(format);
        self
    }

    /// Sets the trigger swatch size (`Large` 40px, `Default` 32px, `Small` 24px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Disables interaction (inherits enclosing `Form` scope when omitted).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Shows or hides the footer `Clear` button (default `true`).
    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// Sets the floating panel [`Placement`] (default `Bottom`, matching Element Plus tooltip).
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Configures predefined color swatches shown inside the panel.
    pub fn predefine<I, S>(mut self, colors: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.predefine = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Overrides the accessible trigger label (defaults lazily to `cx.locale().colorpicker.default_label`).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Typed callback fired when a color is confirmed or cleared (`None`).
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<&str>) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |sa: StateAccess<'_>, val, _| {
            f(sa.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased `on_change` callback variant.
    pub fn on_change_any(mut self, f: impl Fn(Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed callback fired when the active draft color changes while dragging/selecting.
    pub fn on_active_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Option<&str>) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(move |sa: StateAccess<'_>, val, _| {
            f(sa.downcast::<S>(), val);
        }));
        self
    }

    /// State-erased `on_active_change` callback variant.
    pub fn on_active_change_any(mut self, f: impl Fn(Option<&str>, &mut Tx) + 'static) -> Self {
        self.on_active_change = Some(Rc::new(move |_, val, tx| f(val, tx)));
        self
    }

    /// Typed callback fired when the `Clear` button is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// State-erased `on_clear` callback variant.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::any(f));
        self
    }

    /// Typed callback fired when open state changes.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open_change = Some(Rc::new(move |sa: StateAccess<'_>, open, _| {
            f(sa.downcast::<S>(), open);
        }));
        self
    }

    /// Attaches a [`PartModifiers<ColorPickerPart>`] collection.
    pub fn parts(mut self, parts: PartModifiers<ColorPickerPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Appends a modifier targeting a specific [`ColorPickerPart`].
    pub fn map_part(
        mut self,
        part: ColorPickerPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Builds the `ColorPicker` trigger and pushes its floating panel into `cx.push_popup(...)`
    /// when open.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let locale = &cx.locale().colorpicker;

        let key = self.key;
        let trigger_key = format!("{key}/trigger");
        let popup_key = format!("{key}/panel");
        let input_key = format!("{key}/input");

        let size = self
            .size
            .or_else(|| cx.field_size())
            .unwrap_or(theme.component_size);
        let disabled = self.disabled.unwrap_or(false) || cx.field_disabled();
        let trigger_dim = size.height();
        let inner_dim = (trigger_dim - 8.0).max(8.0);
        let value_controlled = self.value.is_some();
        let open_controlled = self.open.is_some();

        let mut st = store.get_or_insert_with(&scope, &key, ColorPickerStoreState::default);
        let committed_value: Option<String> = match &self.value {
            Some(v) => v.clone(),
            None => {
                if st.initialized {
                    st.value.clone()
                } else {
                    self.default_value.clone()
                }
            }
        };
        let committed_hsva = committed_value.as_deref().and_then(HsvaColor::parse);
        let is_open = !disabled && self.open.unwrap_or(st.open);

        // Keep draft synchronized when closed, newly opened, or when controlled value changed.
        if !st.dragging && (st.last_committed != committed_value || (is_open && !st.was_open) || !is_open) {
            let formatted = committed_hsva
                .map(|c| c.format(self.color_format, self.show_alpha))
                .unwrap_or_default();
            st.last_committed = committed_value.clone();
            st.draft_hsva = committed_hsva;
            st.draft_text = formatted.clone();
            st.input_editing = false;
            st.was_open = is_open;
            store.set_silent(&scope, &key, st.clone());
        } else if st.was_open != is_open {
            st.was_open = is_open;
            store.set_silent(&scope, &key, st.clone());
        }

        let active_hsva = if is_open {
            st.draft_hsva.unwrap_or(DEFAULT_FALLBACK_HSVA)
        } else {
            committed_hsva.unwrap_or(DEFAULT_FALLBACK_HSVA)
        };
        let has_displayed_color = if is_open {
            st.draft_hsva.is_some() || committed_hsva.is_some()
        } else {
            committed_hsva.is_some()
        };
        let displayed_color = if has_displayed_color {
            let c = active_hsva.to_rune_color();
            if self.show_alpha {
                c
            } else {
                c.alpha(1.0)
            }
        } else {
            Color::TRANSPARENT
        };

        let trigger_rect_live = st.trigger_rect.clone();
        let use_pooled_input = cx.has_text_edit_pool();
        let cfg = PickerActionCfg {
            store: store.clone(),
            scope: scope.clone(),
            key: key.clone(),
            input_key: input_key.clone(),
            trigger_key: trigger_key.clone(),
            show_alpha: self.show_alpha,
            color_format: self.color_format,
            value_controlled,
            open_controlled,
            use_pooled_input,
            on_change: self.on_change,
            on_active_change: self.on_active_change,
            on_clear: self.on_clear,
            on_open_change: self.on_open_change,
        };

        // --- Trigger swatch ---
        let aria_label = self
            .aria_label
            .unwrap_or_else(|| locale.default_label.clone());
        let trigger_icon = if has_displayed_color {
            let icon_sz = if size == ComponentSize::Small {
                10.0
            } else {
                12.0
            };
            ElIcon::new(&ARROW_DOWN)
                .size(icon_sz)
                .color(Color::WHITE)
                .build(cx)
        } else {
            let icon_sz = if size == ComponentSize::Small {
                10.0
            } else {
                12.0
            };
            ElIcon::new(&CLOSE)
                .size(icon_sz)
                .color(theme.text_color_secondary)
                .build(cx)
        };
        let trigger_icon = self.parts.apply_part(ColorPickerPart::Icon, trigger_icon, theme);

        let mut swatch_inner = el()
            .key(format!("{key}/color"))
            .size(inner_dim, inner_dim)
            .radius(theme.border_radius_small)
            .border(1.0, theme.text_color_secondary)
            .border_layout()
            .clip_rounded(theme.border_radius_small);
        if self.show_alpha {
            swatch_inner = swatch_inner.child(checkerboard_layer(
                &format!("{key}/color-alpha-bg"),
                inner_dim,
                inner_dim,
                CHECKER_SWATCH_CELL,
                theme.dark,
            ));
        }
        swatch_inner = swatch_inner
            .child(
                el().key(format!("{key}/color-fill"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(displayed_color)
                    .inert()
                    .a11y_hidden(),
            )
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .inert()
                    .a11y_hidden()
                    .child(trigger_icon),
            );
        if disabled {
            swatch_inner = swatch_inner.opacity(0.3);
        }
        let swatch_inner = self.parts.apply_part(ColorPickerPart::Color, swatch_inner, theme);

        let mut trigger = el()
            .key(trigger_key.clone())
            .role("button")
            .label(aria_label)
            .size(trigger_dim, trigger_dim)
            .padding(4.0)
            .radius(theme.border_radius_base)
            .border(
                1.0,
                if is_open {
                    theme.primary.base
                } else {
                    theme.border_color
                },
            )
            .border_layout()
            .fill(if disabled {
                theme.fill_color_light
            } else {
                theme.bg_color
            })
            .center()
            .child(swatch_inner);

        if disabled {
            trigger = trigger
                .disabled(true)
                .aria_disabled(true)
                .cursor(Cursor::NotAllowed);
        } else {
            let obs_rect = trigger_rect_live.clone();
            let toggle_cfg = cfg.clone();
            let toggle_committed = committed_value.clone();
            let key_cfg = cfg.clone();
            let key_committed = committed_value.clone();

            trigger = trigger
                .cursor(Cursor::Pointer)
                .hover_border(if is_open {
                    theme.primary.base
                } else {
                    theme.border_color_hover
                })
                .focusable(true)
                .keyboard_focus_only()
                .on_layout_any(move |rect, tx| {
                    obs_rect.set(rect);
                    tx.live_only();
                })
                .on_press(TxHandler::from_erased(move |mut sa, tx| {
                    let cur = toggle_cfg
                        .store
                        .get::<ColorPickerStoreState>(&toggle_cfg.scope, &toggle_cfg.key)
                        .is_some_and(|s| s.open);
                    let next_open = if toggle_cfg.open_controlled {
                        !is_open
                    } else {
                        !cur
                    };
                    if next_open {
                        toggle_cfg.reset_draft_to_committed(toggle_committed.as_deref());
                        toggle_cfg.store.update::<ColorPickerStoreState>(
                            &toggle_cfg.scope,
                            &toggle_cfg.key,
                            ColorPickerStoreState::default,
                            |s| {
                                if !toggle_cfg.open_controlled {
                                    s.open = true;
                                }
                                s.was_open = true;
                            },
                        );
                        if let Some(ref cb) = toggle_cfg.on_open_change {
                            cb(sa.reborrow(), true, tx);
                        }
                        tx.focus(&toggle_cfg.input_key, false);
                        tx.instant();
                    } else {
                        toggle_cfg.close_and_reset(sa, tx, toggle_committed.as_deref());
                    }
                }))
                .on_key_handler(KeyHandler::from_erased(move |mut sa, ev: &KeyEvent, tx| {
                    if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                        return false;
                    }
                    let is_activate = matches!(ev.key, Key::Enter)
                        || matches!(&ev.key, Key::Text(t) if t == " ");
                    if is_activate && !is_open {
                        key_cfg.reset_draft_to_committed(key_committed.as_deref());
                        key_cfg.store.update::<ColorPickerStoreState>(
                            &key_cfg.scope,
                            &key_cfg.key,
                            ColorPickerStoreState::default,
                            |s| {
                                if !key_cfg.open_controlled {
                                    s.open = true;
                                }
                                s.was_open = true;
                            },
                        );
                        if let Some(ref cb) = key_cfg.on_open_change {
                            cb(sa.reborrow(), true, tx);
                        }
                        tx.focus(&key_cfg.input_key, false);
                        tx.instant();
                        return true;
                    }
                    if ev.key == Key::Escape && is_open {
                        let dragging = key_cfg
                            .store
                            .get::<ColorPickerStoreState>(&key_cfg.scope, &key_cfg.key)
                            .is_some_and(|s| s.dragging);
                        if !dragging {
                            key_cfg.close_and_reset(sa, tx, key_committed.as_deref());
                            return true;
                        }
                    }
                    false
                }));
        }
        let trigger = self.parts.apply_part(ColorPickerPart::Trigger, trigger, theme);

        // --- Floating picker panel ---
        if is_open {
            let mut panel_children: Vec<El> = Vec::with_capacity(4);

            // Top row: 2D SV panel + vertical Hue slider
            let sv_el = build_sv_panel(active_hsva, &cfg, &self.parts, cx);
            let hue_el = build_hue_slider(active_hsva, &cfg, &self.parts, cx);
            panel_children.push(
                row()
                    .w(PANEL_CONTENT_WIDTH)
                    .gap(SLIDER_WRAPPER_GAP)
                    .center_y()
                    .child(sv_el)
                    .child(hue_el),
            );

            // Optional horizontal Alpha slider
            if self.show_alpha {
                panel_children.push(build_alpha_slider(active_hsva, &cfg, &self.parts, cx));
            }

            // Optional predefined swatches
            if !self.predefine.is_empty() {
                panel_children.push(build_predefine_grid(
                    &self.predefine,
                    st.draft_hsva,
                    self.show_alpha,
                    &cfg,
                    &self.parts,
                    cx,
                ));
            }

            // Footer: editable color input + Clear + Confirm
            let footer_el = build_footer(
                &st.draft_text,
                self.clearable,
                &cfg,
                &self.parts,
                cx,
            );
            panel_children.push(footer_el);

            // Outside press dismissal handler (no sticky focus return on outside click)
            let outside_close = {
                let c = cfg.clone();
                let comm = committed_value.clone();
                TxHandler::from_erased(move |sa, tx| {
                    c.close_and_reset(sa, tx, comm.as_deref());
                })
            };

            // Escape dismissal handler (defensive dragging guard + focus return to trigger)
            let escape_close = {
                let c = cfg.clone();
                let comm = committed_value.clone();
                let ret_key = trigger_key.clone();
                TxHandler::from_erased(move |sa, tx| {
                    let dragging = c
                        .store
                        .get::<ColorPickerStoreState>(&c.scope, &c.key)
                        .is_some_and(|s| s.dragging);
                    if dragging {
                        tx.live_only();
                        return;
                    }
                    c.close_and_reset(sa, tx, comm.as_deref());
                    tx.focus(&ret_key, false);
                })
            };

            let card = PopperFrame::new(popup_key, trigger_key)
                .placement(self.placement)
                .gap(POPUP_GAP)
                .width_mode(PopupWidthMode::Fixed(
                    PANEL_CONTENT_WIDTH + PANEL_PADDING * 2.0 + 2.0,
                ))
                .padding(PANEL_PADDING)
                .child_gap(PANEL_GAP)
                .role("dialog")
                .label(locale.default_label.clone())
                .border(1.0, theme.border_color_lighter)
                .swallow_press(true)
                .focus_return(cfg.trigger_key.clone())
                .on_close(escape_close)
                .children(panel_children)
                .build(cx);

            let card = self.parts.apply_part(ColorPickerPart::Panel, card, theme);
            let popup = PopupDismiss::attach_outside_press(
                card,
                move || {
                    let r = trigger_rect_live.get();
                    (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                },
                outside_close,
            );
            cx.push_popup(popup);
        }

        let root = row().key(format!("{key}/root")).w_fit().child(trigger);
        self.parts.apply_part(ColorPickerPart::Root, root, theme)
    }
}

/// Renders a crisp vector checkerboard grid (no bitmap/data URI) for alpha preview.
fn checkerboard_layer(key: &str, width: f32, height: f32, cell: f32, dark: bool) -> El {
    let cell = cell.max(2.0);
    let cols = (width / cell).ceil() as usize;
    let rows = (height / cell).ceil() as usize;
    let fill_a = if dark { hex(0x333333) } else { hex(0xCCCCCC) };
    let mut layer = el()
        .key(key.to_owned())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(if dark { hex(0x141414) } else { Color::WHITE })
        .clip_x()
        .clip_y()
        .inert()
        .a11y_hidden();
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                layer = layer.child(
                    el().absolute(c as f32 * cell, r as f32 * cell)
                        .size(cell, cell)
                        .fill(fill_a)
                        .inert()
                        .a11y_hidden(),
                );
            }
        }
    }
    layer
}

/// Renders an anti-aliased borderless [`ConcentricRing`] thumb with a soft outer shadow
/// (used for the circular SV cursor).
fn picker_thumb(key: String, inner_color: Color) -> El {
    let ring = ConcentricRing::new(THUMB_OUTER_SIZE, THUMB_STROKE_PX, Color::WHITE, inner_color)
        .key(key)
        .build();
    ring.box_shadow(Shadow {
        blur: 3.0,
        spread: 0.0,
        color: Color::BLACK.alpha(0.45),
        ..Shadow::default()
    })
    .shadow_outside()
    .inert()
    .a11y_hidden()
}

/// Renders a rectangular white bar slider thumb matching `color-picker-panel.scss`
/// (`border-radius: 1px`, `#FFF`, `1px solid border-color-lighter`, `0 0 2px rgba(0, 0, 0, 0.6)`).
fn slider_bar_thumb(key: String, width: f32, height: f32, theme: &ElTheme) -> El {
    el().key(key)
        .size(width, height)
        .radius(SLIDER_THUMB_RADIUS)
        .fill(Color::WHITE)
        .border(1.0, theme.border_color_lighter)
        .border_layout()
        .box_shadow(Shadow {
            blur: 2.0,
            spread: 0.0,
            color: Color::BLACK.alpha(0.6),
            ..Shadow::default()
        })
        .shadow_outside()
        .inert()
        .a11y_hidden()
}

/// 3-layer 2D SV palette (`pure_hue` + white horizontal + black vertical, no manual srgb_to_linear).
fn build_sv_panel(
    active: HsvaColor,
    cfg: &PickerActionCfg,
    parts: &PartModifiers<ColorPickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let key = format!("{}/sv-panel", cfg.key);
    let pure_hue = active.pure_hue();
    let thumb_x = (active.s * SV_WIDTH - THUMB_OUTER_SIZE * 0.5)
        .clamp(-THUMB_OUTER_SIZE * 0.5, SV_WIDTH - THUMB_OUTER_SIZE * 0.5);
    let thumb_y = ((1.0 - active.v) * SV_HEIGHT - THUMB_OUTER_SIZE * 0.5)
        .clamp(-THUMB_OUTER_SIZE * 0.5, SV_HEIGHT - THUMB_OUTER_SIZE * 0.5);

    let bg_stack = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(2.0)
        .fill(pure_hue)
        .clip_rounded(2.0)
        .inert()
        .a11y_hidden()
        .child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .linear_gradient(
                    FRAC_PI_2,
                    [(0.0, Color::WHITE), (1.0, Color::WHITE.alpha(0.0))],
                )
                .inert()
                .a11y_hidden(),
        )
        .child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .linear_gradient(
                    0.0,
                    [(0.0, Color::BLACK), (1.0, Color::BLACK.alpha(0.0))],
                )
                .inert()
                .a11y_hidden(),
        );

    let drag_cfg = cfg.clone();
    let sv_drag = DragHandler::from_erased(move |sa, d: &mut Drag, tx| {
        let [nx, ny] = DragSession::normalized_xy(d);
        match d.phase {
            Phase::Down => {
                let start = drag_cfg
                    .store
                    .get::<ColorPickerStoreState>(&drag_cfg.scope, &drag_cfg.key)
                    .and_then(|s| s.draft_hsva)
                    .unwrap_or(active);
                d.set_data_rect([start.h, start.s, start.v, start.a]);
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = true,
                );
                let next = HsvaColor::new(start.h, nx, 1.0 - ny, start.a);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Move => {
                let [sh, _, _, sa_alpha] = d.data_rect();
                let next = HsvaColor::new(sh, nx, 1.0 - ny, sa_alpha);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Up => {
                let [sh, ss, sv, sa_alpha] = d.data_rect();
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = false,
                );
                let next = if d.cancelled() {
                    HsvaColor::new(sh, ss, sv, sa_alpha)
                } else {
                    HsvaColor::new(sh, nx, 1.0 - ny, sa_alpha)
                };
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
        }
    });

    let panel = el()
        .key(key.clone())
        .role("slider")
        .label(cx.locale().colorpicker.sv_label.clone())
        .size(SV_WIDTH, SV_HEIGHT)
        .cursor(Cursor::Crosshair)
        .on_drag_handler(sv_drag)
        .child(bg_stack)
        .child(
            el().absolute(thumb_x, thumb_y)
                .size(THUMB_OUTER_SIZE, THUMB_OUTER_SIZE)
                .inert()
                .a11y_hidden()
                .child(picker_thumb(
                    format!("{key}/thumb"),
                    active.to_opaque_color(),
                )),
        );
    parts.apply_part(ColorPickerPart::SvPanel, panel, theme)
}

/// Vertical Hue slider (`12x180`, CSS 7-stop rainbow gradient `PI`).
fn build_hue_slider(
    active: HsvaColor,
    cfg: &PickerActionCfg,
    parts: &PartModifiers<ColorPickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let key = format!("{}/hue-slider", cfg.key);
    let thumb_y = ((active.h / 360.0) * SV_HEIGHT - SLIDER_THUMB_THICKNESS * 0.5)
        .clamp(0.0, SV_HEIGHT - SLIDER_THUMB_THICKNESS);

    let bar = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(1.0)
        .clip_rounded(1.0)
        .linear_gradient(
            PI,
            [
                (0.0, hex(0xFF0000)),
                (1.0 / 6.0, hex(0xFFFF00)),
                (2.0 / 6.0, hex(0x00FF00)),
                (3.0 / 6.0, hex(0x00FFFF)),
                (4.0 / 6.0, hex(0x0000FF)),
                (5.0 / 6.0, hex(0xFF00FF)),
                (1.0, hex(0xFF0000)),
            ],
        )
        .inert()
        .a11y_hidden();

    let drag_cfg = cfg.clone();
    let hue_drag = DragHandler::from_erased(move |sa, d: &mut Drag, tx| {
        let ny = DragSession::normalized_y(d);
        let h_from_ptr = (ny * 360.0).clamp(0.0, 359.99);
        match d.phase {
            Phase::Down => {
                let start = drag_cfg
                    .store
                    .get::<ColorPickerStoreState>(&drag_cfg.scope, &drag_cfg.key)
                    .and_then(|s| s.draft_hsva)
                    .unwrap_or(active);
                d.set_data_rect([start.h, start.s, start.v, start.a]);
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = true,
                );
                let next = HsvaColor::new(h_from_ptr, start.s, start.v, start.a);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Move => {
                let [_, ss, sv, sa_alpha] = d.data_rect();
                let next = HsvaColor::new(h_from_ptr, ss, sv, sa_alpha);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Up => {
                let [sh, ss, sv, sa_alpha] = d.data_rect();
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = false,
                );
                let next = if d.cancelled() {
                    HsvaColor::new(sh, ss, sv, sa_alpha)
                } else {
                    HsvaColor::new(h_from_ptr, ss, sv, sa_alpha)
                };
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
        }
    });

    let slider = el()
        .key(key.clone())
        .role("slider")
        .label(cx.locale().colorpicker.hue_label.clone())
        .size(HUE_WIDTH, SV_HEIGHT)
        .cursor(Cursor::Pointer)
        .on_drag_handler(hue_drag)
        .child(bar)
        .child(
            el().absolute(0.0, thumb_y)
                .size(HUE_WIDTH, SLIDER_THUMB_THICKNESS)
                .inert()
                .a11y_hidden()
                .child(slider_bar_thumb(
                    format!("{key}/thumb"),
                    HUE_WIDTH,
                    SLIDER_THUMB_THICKNESS,
                    theme,
                )),
        );
    parts.apply_part(ColorPickerPart::HueSlider, slider, theme)
}

/// Horizontal Alpha slider (`280x12`) with checkerboard background and alpha gradient overlay.
fn build_alpha_slider(
    active: HsvaColor,
    cfg: &PickerActionCfg,
    parts: &PartModifiers<ColorPickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let key = format!("{}/alpha-slider", cfg.key);
    let opaque = active.to_opaque_color();
    let thumb_x = (active.a * SV_WIDTH - SLIDER_THUMB_THICKNESS * 0.5)
        .clamp(0.0, SV_WIDTH - SLIDER_THUMB_THICKNESS);

    let bg = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radius(1.0)
        .clip_rounded(1.0)
        .inert()
        .a11y_hidden()
        .child(checkerboard_layer(
            &format!("{key}/checker"),
            SV_WIDTH,
            ALPHA_HEIGHT,
            CHECKER_PANEL_CELL,
            theme.dark,
        ))
        .child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .linear_gradient(
                    FRAC_PI_2,
                    [(0.0, opaque.alpha(0.0)), (1.0, opaque)],
                )
                .inert()
                .a11y_hidden(),
        );

    let drag_cfg = cfg.clone();
    let alpha_drag = DragHandler::from_erased(move |sa, d: &mut Drag, tx| {
        let nx = DragSession::normalized_x(d);
        match d.phase {
            Phase::Down => {
                let start = drag_cfg
                    .store
                    .get::<ColorPickerStoreState>(&drag_cfg.scope, &drag_cfg.key)
                    .and_then(|s| s.draft_hsva)
                    .unwrap_or(active);
                d.set_data_rect([start.h, start.s, start.v, start.a]);
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = true,
                );
                let next = HsvaColor::new(start.h, start.s, start.v, nx);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Move => {
                let [sh, ss, sv, _] = d.data_rect();
                let next = HsvaColor::new(sh, ss, sv, nx);
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
            Phase::Up => {
                let [sh, ss, sv, sa_alpha] = d.data_rect();
                drag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                    &drag_cfg.scope,
                    &drag_cfg.key,
                    ColorPickerStoreState::default,
                    |s| s.dragging = false,
                );
                let next = if d.cancelled() {
                    HsvaColor::new(sh, ss, sv, sa_alpha)
                } else {
                    HsvaColor::new(sh, ss, sv, nx)
                };
                drag_cfg.apply_draft_hsva(sa, next, tx);
            }
        }
    });

    let slider = el()
        .key(key.clone())
        .role("slider")
        .label(cx.locale().colorpicker.alpha_label.clone())
        .size(SV_WIDTH, ALPHA_HEIGHT)
        .cursor(Cursor::Pointer)
        .on_drag_handler(alpha_drag)
        .child(bg)
        .child(
            el().absolute(thumb_x, 0.0)
                .size(SLIDER_THUMB_THICKNESS, ALPHA_HEIGHT)
                .inert()
                .a11y_hidden()
                .child(slider_bar_thumb(
                    format!("{key}/thumb"),
                    SLIDER_THUMB_THICKNESS,
                    ALPHA_HEIGHT,
                    theme,
                )),
        );
    parts.apply_part(ColorPickerPart::AlphaSlider, slider, theme)
}

/// Predefined swatch grid (`20x20`, `8px` gap, checkerboard alpha preview when translucent).
fn build_predefine_grid(
    predefine: &[String],
    current: Option<HsvaColor>,
    show_alpha: bool,
    cfg: &PickerActionCfg,
    parts: &PartModifiers<ColorPickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let locale = &cx.locale().colorpicker;
    let mut grid = row()
        .key(format!("{}/predefine", cfg.key))
        .w(SV_WIDTH)
        .gap(PREDEFINE_GAP)
        .flex_wrap();

    for (idx, raw) in predefine.iter().enumerate() {
        let Some(parsed) = HsvaColor::parse(raw) else {
            continue;
        };
        let selected = current.is_some_and(|c| c.approx_eq(parsed, show_alpha));
        let swatch_key = format!("{}/predefine-{idx}", cfg.key);
        let fill_color = if show_alpha {
            parsed.to_rune_color()
        } else {
            parsed.to_opaque_color()
        };

        let mut swatch = el()
            .key(swatch_key)
            .role("button")
            .label(locale.format_predefine_description(raw))
            .size(PREDEFINE_SWATCH_SIZE, PREDEFINE_SWATCH_SIZE)
            .radius(theme.border_radius_base)
            .clip_rounded(theme.border_radius_base)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only();
        if selected {
            swatch = swatch
                .box_shadow(Shadow {
                    spread: 2.0,
                    blur: 2.0,
                    color: theme.primary.base,
                    ..Shadow::default()
                })
                .shadow_outside();
        }
        if show_alpha && parsed.a < 0.999 {
            swatch = swatch.child(checkerboard_layer(
                &format!("{}/predefine-{idx}-bg", cfg.key),
                PREDEFINE_SWATCH_SIZE,
                PREDEFINE_SWATCH_SIZE,
                CHECKER_SWATCH_CELL,
                theme.dark,
            ));
        }
        let press_cfg = cfg.clone();
        swatch = swatch
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(fill_color)
                    .inert()
                    .a11y_hidden(),
            )
            .on_press(TxHandler::from_erased(move |sa, tx| {
                press_cfg.apply_draft_hsva(sa, parsed, tx);
            }));
        grid = grid.child(swatch);
    }

    parts.apply_part(ColorPickerPart::Predefine, grid, theme)
}

/// Footer containing editable color input + lazy-localized `Clear` and `Confirm` buttons.
fn build_footer(
    draft_text: &str,
    clearable: bool,
    cfg: &PickerActionCfg,
    parts: &PartModifiers<ColorPickerPart>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let locale = &cx.locale().colorpicker;
    let font = rune::TextStyle::new(theme.font_size_extra_small, 400.0).lh(14.0);

    let (input_inner, pooled_text) = build_footer_input(draft_text, font, cfg, cx);
    let input_shell = FieldChrome::new(&cfg.input_key)
        .variant(Variant::Outlined)
        .size(ComponentSize::Small)
        .width(FOOTER_INPUT_WIDTH)
        .padding_x(7.0)
        .shell(input_inner, cx);
    let input_shell = parts.apply_part(ColorPickerPart::Input, input_shell, theme);

    let mut actions = row().gap(6.0).center_y().shrink_by(0.0);
    if clearable {
        let clr_cfg = cfg.clone();
        let clr_btn = Button::new(locale.clear.clone())
            .key(format!("{}/clear", cfg.key))
            .text(true)
            .size(ComponentSize::Small)
            .on_press_handler(TxHandler::from_erased(move |sa, tx| {
                clr_cfg.clear_current(sa, tx);
            }))
            .build(cx);
        let clr_btn = parts.apply_part(ColorPickerPart::ClearButton, clr_btn, theme);
        actions = actions.child(clr_btn);
    }

    let ok_cfg = cfg.clone();
    let ok_btn = Button::new(locale.confirm.clone())
        .key(format!("{}/confirm", cfg.key))
        .plain(true)
        .size(ComponentSize::Small)
        .on_press_handler(TxHandler::from_erased(move |sa, tx| {
            ok_cfg.confirm_current(sa, tx, pooled_text.clone());
        }))
        .build(cx);
    let ok_btn = parts.apply_part(ColorPickerPart::ConfirmButton, ok_btn, theme);
    actions = actions.child(ok_btn);

    let footer = row()
        .key(format!("{}/footer", cfg.key))
        .w(PANEL_CONTENT_WIDTH)
        .pt(4.0)
        .justify_between()
        .center_y()
        .gap(8.0)
        .child(input_shell)
        .child(actions);
    parts.apply_part(ColorPickerPart::Footer, footer, theme)
}

fn build_footer_input(
    draft_text: &str,
    font: rune::TextStyle,
    cfg: &PickerActionCfg,
    cx: &UiCtx,
) -> (El, Option<String>) {
    let theme = cx.theme();
    let input_label = cx.locale().colorpicker.default_label.clone();

    if cfg.use_pooled_input {
        let seed = TextEdit::new(draft_text.to_owned());
        let ed = cx.resolve_pooled_text_edit(&cfg.input_key, &seed);
        if let Some(lens) = cx.pooled_text_edit_lens(&cfg.input_key, seed) {
            let live_text = ed.text.clone();
            let enter_text = live_text.clone();
            let blur_text = live_text.clone();
            let key_cfg = cfg.clone();
            let edit_flag_cfg = cfg.clone();
            let blur_cfg = cfg.clone();
            let input_el = text_input(&ed, font)
                .key(cfg.input_key.clone())
                .role("textbox")
                .label(input_label)
                .single_line()
                .h_full()
                .align_y(Align::Center)
                .color(theme.text_color_regular)
                .caret(theme.text_color_regular, theme.primary.base.alpha(0.22))
                .on_edit_handler(lens)
                .chain_on_focus_change_handler(BoolHandler::from_erased(move |sa, focused, tx| {
                    if !focused {
                        let editing = blur_cfg
                            .store
                            .get::<ColorPickerStoreState>(&blur_cfg.scope, &blur_cfg.key)
                            .is_some_and(|s| s.input_editing);
                        if !editing {
                            tx.live_only();
                            return;
                        }
                        if let Some(parsed) = HsvaColor::parse(&blur_text) {
                            blur_cfg.apply_draft_hsva(sa, parsed, tx);
                        } else {
                            let fallback = blur_cfg
                                .store
                                .get::<ColorPickerStoreState>(&blur_cfg.scope, &blur_cfg.key)
                                .and_then(|s| s.draft_hsva)
                                .map(|c| c.format(blur_cfg.color_format, blur_cfg.show_alpha))
                                .unwrap_or_default();
                            blur_cfg.sync_input_text(&fallback);
                            blur_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                                &blur_cfg.scope,
                                &blur_cfg.key,
                                ColorPickerStoreState::default,
                                |s| {
                                    s.draft_text = fallback;
                                    s.input_editing = false;
                                },
                            );
                            tx.live_only();
                        }
                    } else {
                        tx.live_only();
                    }
                }))
                .chain_on_key_preview_handler(KeyHandler::from_erased(
                    move |sa, ev: &KeyEvent, tx| {
                        if ev.key == Key::Enter {
                            if let Some(parsed) = HsvaColor::parse(&enter_text) {
                                key_cfg.apply_draft_hsva(sa, parsed, tx);
                            }
                            return true;
                        }
                        if matches!(ev.key, Key::Backspace | Key::Delete | Key::Text(_)) {
                            edit_flag_cfg.store.update_in_place_silent::<ColorPickerStoreState>(
                                &edit_flag_cfg.scope,
                                &edit_flag_cfg.key,
                                ColorPickerStoreState::default,
                                |s| s.input_editing = true,
                            );
                        }
                        false
                    },
                ));
            return (input_el, Some(live_text));
        }
    }

    // Store-backed fallback editable textbox (used when no TextEditPool is mounted, e.g. unit tests).
    let focus_target = cfg.input_key.clone();
    let key_cfg = cfg.clone();
    let fb = row()
        .key(cfg.input_key.clone())
        .role("textbox")
        .label(input_label)
        .w_full()
        .h(FOOTER_INPUT_HEIGHT)
        .center_y()
        .clip_x()
        .cursor(Cursor::Text)
        .focusable(true)
        .focus_on_press()
        .on_press(TxHandler::any(move |tx| {
            tx.focus(&focus_target, false);
        }))
        .on_key_handler(KeyHandler::from_erased(move |sa, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Text(ch) => {
                    key_cfg.store.update::<ColorPickerStoreState>(
                        &key_cfg.scope,
                        &key_cfg.key,
                        ColorPickerStoreState::default,
                        |s| {
                            s.draft_text.push_str(ch);
                            s.input_editing = true;
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Backspace => {
                    key_cfg.store.update::<ColorPickerStoreState>(
                        &key_cfg.scope,
                        &key_cfg.key,
                        ColorPickerStoreState::default,
                        |s| {
                            s.draft_text.pop();
                            s.input_editing = true;
                        },
                    );
                    tx.instant();
                    true
                }
                Key::Enter => {
                    let raw = key_cfg
                        .store
                        .get::<ColorPickerStoreState>(&key_cfg.scope, &key_cfg.key)
                        .map(|s| s.draft_text)
                        .unwrap_or_default();
                    if let Some(parsed) = HsvaColor::parse(&raw) {
                        key_cfg.apply_draft_hsva(sa, parsed, tx);
                    }
                    true
                }
                _ => false,
            }
        }))
        .child(
            text(draft_text.to_owned())
                .w_full()
                .min_w(0.0)
                .truncate()
                .font(font)
                .color(theme.text_color_regular),
        );
    (fb, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::col;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;

    #[test]
    fn color_picker_parses_all_official_predefine_formats_and_formats_output() {
        let samples = [
            "#ff4500",
            "#ff8c00",
            "#ffd700",
            "#90ee90",
            "#00ced1",
            "#1e90ff",
            "#c71585",
            "rgba(255, 69, 0, 0.68)",
            "rgb(255, 120, 0)",
            "hsv(51, 100, 98)",
            "hsva(120, 40, 94, 0.5)",
            "hsl(181, 100%, 37%)",
            "hsla(209, 100%, 56%, 0.73)",
            "#c7158577",
        ];
        for s in samples {
            assert!(
                HsvaColor::parse(s).is_some(),
                "expected official color sample `{s}` to parse"
            );
        }

        let primary = HsvaColor::parse("#409EFF").expect("primary");
        assert_eq!(primary.format(Some(ColorPickerFormat::Hex), false), "#409eff");
        assert!(primary.format(Some(ColorPickerFormat::Rgb), false).starts_with("rgb("));
        assert!(primary.format(Some(ColorPickerFormat::Hsl), false).starts_with("hsl("));
        assert!(primary.format(Some(ColorPickerFormat::Hsv), false).starts_with("hsv("));

        let semi = HsvaColor::parse("rgba(19, 206, 102, 0.8)").expect("rgba");
        assert_eq!(semi.format(Some(ColorPickerFormat::Rgb), true), "rgba(19, 206, 102, 0.8)");
        assert_eq!(semi.format(Some(ColorPickerFormat::Hex), true), "#13ce66cc");
    }

    #[test]
    fn color_picker_open_select_predefine_clear_and_confirm() {
        #[derive(Default)]
        struct State {
            committed: Option<String>,
            clears: usize,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, ui| {
                col().w_full().padding(24.0).child(
                    ColorPicker::new("cp")
                        .default_value("#409EFF")
                        .show_alpha(true)
                        .color_format(ColorPickerFormat::Hex)
                        .predefine(["#FF4500", "rgba(19, 206, 102, 0.8)"])
                        .on_change(|st: &mut State, val| st.committed = val.map(str::to_owned))
                        .on_clear(|st: &mut State| st.clears += 1)
                        .build(ui),
                )
            },
            (600.0, 520.0),
        );

        h.pump_until_idle(1.0 / 60.0, 20);
        assert!(!h.animating() && h.next_wake().is_none(), "closed picker must be 0-FPS idle");
        h.click_key("cp/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp/panel").is_some(), "panel must open on trigger click");
        h.assert_no_duplicate_keys();

        // Select predefined swatch and confirm.
        h.click_key("cp/predefine-0");
        h.click_key("cp/confirm");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp/panel").is_none(), "panel must close on confirm");
        assert_eq!(h.state().committed.as_deref(), Some("#ff4500ff"));

        // Reopen and clear.
        h.click_key("cp/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        h.click_key("cp/clear");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp/panel").is_none(), "panel must close on clear");
        assert_eq!(h.state().committed, None);
        assert_eq!(h.state().clears, 1);
    }

    #[test]
    fn color_picker_mid_drag_escape_rolls_back_without_closing_popper() {
        #[derive(Default)]
        struct State {
            active_changes: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, ui| {
                col().w_full().padding(24.0).child(
                    ColorPicker::new("cp-drag")
                        .default_value("#409EFF")
                        .show_alpha(true)
                        .color_format(ColorPickerFormat::Hex)
                        .on_active_change(|st: &mut State, val| {
                            if let Some(v) = val {
                                st.active_changes.push(v.to_owned());
                            }
                        })
                        .build(ui),
                )
            },
            (600.0, 520.0),
        );

        h.click_key("cp-drag/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp-drag/panel").is_some());

        // Mid-drag Escape on SV panel rolls back without closing popper.
        h.drag_and_cancel_with_escape("cp-drag/sv-panel", (-80.0, 60.0), 4);
        assert!(
            h.find("cp-drag/panel").is_some(),
            "Escape mid-drag on SV panel must NOT dismiss popper"
        );
        assert_eq!(
            h.state().active_changes.last().map(String::as_str),
            Some("#409effff"),
            "Escape mid-drag on SV panel must restore start color"
        );

        // Mid-drag Escape on Hue slider rolls back without closing popper.
        h.drag_and_cancel_with_escape("cp-drag/hue-slider", (0.0, 50.0), 4);
        assert!(
            h.find("cp-drag/panel").is_some(),
            "Escape mid-drag on Hue slider must NOT dismiss popper"
        );
        assert_eq!(
            h.state().active_changes.last().map(String::as_str),
            Some("#409effff"),
            "Escape mid-drag on Hue slider must restore start color"
        );

        // Mid-drag Escape on Alpha slider rolls back without closing popper.
        h.drag_and_cancel_with_escape("cp-drag/alpha-slider", (-100.0, 0.0), 4);
        assert!(
            h.find("cp-drag/panel").is_some(),
            "Escape mid-drag on Alpha slider must NOT dismiss popper"
        );
        assert_eq!(
            h.state().active_changes.last().map(String::as_str),
            Some("#409effff"),
            "Escape mid-drag on Alpha slider must restore start color"
        );
    }

    #[test]
    fn color_picker_idle_escape_closes_popper_and_returns_focus() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| {
                col().w_full().padding(24.0).child(
                    ColorPicker::new("cp-esc")
                        .default_value("#409EFF")
                        .build(ui),
                )
            },
            (600.0, 520.0),
        );

        h.click_key("cp-esc/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp-esc/panel").is_some());

        h.press_key(Key::Escape);
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp-esc/panel").is_none(), "idle Escape must close popper");
        h.assert_focus_returned("cp-esc/trigger");
    }

    #[test]
    fn color_picker_footer_input_edits_and_confirms_color() {
        #[derive(Default)]
        struct State {
            committed: Option<String>,
        }

        let mut h = RuneTestHarness::new(
            State::default(),
            |_, ui| {
                col().w_full().padding(24.0).child(
                    ColorPicker::new("cp-in")
                        .default_value("#409EFF")
                        .color_format(ColorPickerFormat::Hex)
                        .on_change(|st: &mut State, val| st.committed = val.map(str::to_owned))
                        .build(ui),
                )
            },
            (600.0, 520.0),
        );

        h.click_key("cp-in/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        h.click_key("cp-in/input");
        for _ in 0..7 {
            h.press_key(Key::Backspace);
        }
        h.type_text("#FF0000");
        h.press_key(Key::Enter);
        h.click_key("cp-in/confirm");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert_eq!(h.state().committed.as_deref(), Some("#ff0000"));
    }

    #[test]
    fn color_picker_disabled_and_lazy_locale_and_zero_fps_idle() {
        let mut h = RuneTestHarness::new(
            (),
            |_, ui| {
                col().w_full().padding(24.0).gap(16.0).child(
                    ColorPicker::new("cp-dis")
                        .default_value("#409EFF")
                        .disabled(true)
                        .build(ui),
                ).child(
                    ColorPicker::new("cp-loc")
                        .default_value("#409EFF")
                        .build(ui),
                )
            },
            (600.0, 520.0),
        );

        h.click_key("cp-dis/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        assert!(h.find("cp-dis/panel").is_none(), "disabled picker must stay closed");
        h.assert_no_sticky_mouse_focus();

        // Lazy locale switching updates Clear / Confirm copy without mutating builder.
        h.set_locale(ElLocale::zh_cn());
        h.click_key("cp-loc/trigger");
        h.pump_until_idle(1.0 / 60.0, 40);
        let texts: Vec<String> = h
            .elements()
            .into_iter()
            .filter_map(|e| e.text)
            .collect();
        assert!(texts.iter().any(|t| t == "清空"), "expected zh-CN Clear label, got {texts:?}");
        assert!(texts.iter().any(|t| t == "确定"), "expected zh-CN Confirm label, got {texts:?}");
        assert!(
            !h.animating() && h.next_wake().is_none(),
            "settled open picker must remain 0-FPS idle"
        );
    }
}
