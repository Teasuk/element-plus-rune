//! Element Plus `2.14.10` `ColorPickerPanel` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/color-picker-panel/` and
//! `.ref/element-plus/packages/theme-chalk/src/color-picker-panel.scss`:
//! - Inline 2D SV saturation/value palette built from 3 stacked borderless layers:
//!   solid `pure_hue` base + horizontal `WHITE -> WHITE.alpha(0.0)` + vertical
//!   `BLACK.alpha(0.0) -> BLACK` (without manually pre-applying `srgb_to_linear` to stops).
//! - Vertical hue slider (`12px × 180px`) and optional horizontal alpha slider (`280px × 12px`)
//!   over a crisp tiled checkerboard backdrop.
//! - Anti-aliased circular cursor and slider thumbs built from even-parity borderless
//!   [`ConcentricRing`] primitives (zero circular `.border(...)`).
//! - 1:1 zero-drift drag math via [`DragSession`] coordinate normalization, snapshotting the
//!   exact `Phase::Down` `(h, s, v, a)` state into `d.set_data_rect(...)` and restoring it verbatim
//!   when `d.cancelled()` (`Key::Escape`).
//! - Predefined swatches (`predefine`), color format switcher (`hex`/`rgb`/`hsl`/`hsv`),
//!   editable color input via [`FieldChrome`], `disabled`, `border`, optional footer actions,
//!   and lazy `cx.locale().colorpicker.*` accessibility and action copy.
//! - Instance-isolated controlled/uncontrolled fallback via `cx.store()` + `WidgetStore`
//!   (zero `thread_local!`), settling cleanly to `0 FPS` idle.

use std::f32::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{ConcentricRing, DragSession, FieldChrome, PartModifiers, Slot};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{
    ComponentSize, Variant, hex, hsv_to_rgb, linear_to_srgb, rgb_to_hsv, rgba,
};
use rune::{
    BoolHandler, Color, Cursor, Drag, DragHandler, El, Key, KeyEvent, KeyHandler, Phase, Shadow,
    StateAccess, Tx, TxHandler, col, el, row, text,
};

use crate::basic::{Button, ButtonType};

/// Official Element Plus `color-picker-panel.scss` content width (`300px`).
pub const COLOR_PICKER_PANEL_WIDTH: f32 = 300.0;
/// Official inner padding (`12px`), matching `box-sizing: content-box`.
pub const COLOR_PICKER_PANEL_PADDING: f32 = 12.0;
/// Official SV saturation/value palette dimensions (`280px × 180px`).
pub const COLOR_PICKER_SV_WIDTH: f32 = 280.0;
pub const COLOR_PICKER_SV_HEIGHT: f32 = 180.0;
/// Official vertical hue slider dimensions (`12px × 180px`).
pub const COLOR_PICKER_HUE_WIDTH: f32 = 12.0;
pub const COLOR_PICKER_HUE_HEIGHT: f32 = 180.0;
/// Official horizontal alpha slider dimensions (`280px × 12px`).
pub const COLOR_PICKER_ALPHA_WIDTH: f32 = 280.0;
pub const COLOR_PICKER_ALPHA_HEIGHT: f32 = 12.0;
/// Official predefined swatch dimensions (`20px × 20px`) and gap (`8px`).
pub const COLOR_PICKER_SWATCH_SIZE: f32 = 20.0;
pub const COLOR_PICKER_SWATCH_GAP: f32 = 8.0;

const SV_CURSOR_OUTER: f32 = 12.0;
const SV_CURSOR_RING: f32 = 10.0;
const SLIDER_THUMB_THICKNESS: f32 = 4.0;
const SLIDER_THUMB_RADIUS: f32 = 1.0;
const CURSOR_MARGIN: f32 = SV_CURSOR_OUTER * 0.5;
const RING_STROKE_PX: f32 = 2.0;
const DISABLED_OPACITY: f32 = 0.3;
const CHECKER_TILE_PX: f32 = 6.0;
const SWATCH_CHECKER_TILE_PX: f32 = 5.0;
const INPUT_WIDTH: f32 = 160.0;
const FORMAT_BTN_WIDTH: f32 = 54.0;
const DEFAULT_INITIAL_HEX: &str = "#409eff";
const COLOR_EPS: f32 = 1e-4;

/// Output string format for [`ColorPickerPanel`] (matching Element Plus `colorFormat`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
    Hsv,
}

impl ColorFormat {
    /// All supported formats in switcher cycle order.
    pub const ALL: [Self; 4] = [Self::Hex, Self::Rgb, Self::Hsl, Self::Hsv];

    /// Lowercase Element Plus format keyword (`"hex"`, `"rgb"`, `"hsl"`, `"hsv"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hex => "hex",
            Self::Rgb => "rgb",
            Self::Hsl => "hsl",
            Self::Hsv => "hsv",
        }
    }

    /// Uppercase compact label shown on the format switcher button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hsv => "HSV",
        }
    }

    /// Cycles to the next format (`Hex -> Rgb -> Hsl -> Hsv -> Hex`).
    pub const fn next(self) -> Self {
        match self {
            Self::Hex => Self::Rgb,
            Self::Rgb => Self::Hsl,
            Self::Hsl => Self::Hsv,
            Self::Hsv => Self::Hex,
        }
    }
}

/// Semantic sub-parts of [`ColorPickerPanel`] customizable via [`PartModifiers`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorPickerPanelPart {
    Root,
    SvPanel,
    HueSlider,
    AlphaSlider,
    Predefine,
    Input,
    Footer,
}

/// State-erased value callback invoked for color changes and confirmations.
pub type ColorPickerPanelChangeFn = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
/// State-erased format switcher callback.
pub type ColorPickerPanelFormatFn = Rc<dyn Fn(StateAccess<'_>, ColorFormat, &mut Tx)>;

/// Internal HSVA color representation keeping full precision across edge drags (`s = 0` / `v = 0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HsvaColor {
    /// Hue in `[0.0, 360.0)`.
    pub h: f32,
    /// Saturation in `[0.0, 1.0]`.
    pub s: f32,
    /// Value (brightness) in `[0.0, 1.0]`.
    pub v: f32,
    /// Alpha opacity in `[0.0, 1.0]`.
    pub a: f32,
}

impl Default for HsvaColor {
    fn default() -> Self {
        Self::from_color(hex(0x409EFF))
    }
}

impl HsvaColor {
    /// Creates a clamped [`HsvaColor`] from `(h, s, v, a)`.
    pub fn new(h: f32, s: f32, v: f32, a: f32) -> Self {
        let h = if h.is_finite() {
            h.rem_euclid(360.0)
        } else {
            0.0
        };
        let s = if s.is_finite() { s.clamp(0.0, 1.0) } else { 0.0 };
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        let a = if a.is_finite() { a.clamp(0.0, 1.0) } else { 1.0 };
        Self { h, s, v, a }
    }

    /// Converts a linear-sRGB [`Color`] into [`HsvaColor`].
    pub fn from_color(c: Color) -> Self {
        let (h, s, v) = rgb_to_hsv(c);
        Self::new(h, s, v, c.a)
    }

    /// Converts to an opaque linear-sRGB [`Color`] (ignoring alpha).
    pub fn to_opaque_color(self) -> Color {
        hsv_to_rgb(self.h, self.s, self.v)
    }

    /// Converts to a linear-sRGB [`Color`] with alpha applied.
    pub fn to_color(self) -> Color {
        self.to_opaque_color().alpha(self.a)
    }

    /// Returns rounded sRGB byte channels `(r, g, b)` and alpha `a`.
    pub fn to_rgba_u8(self) -> (u8, u8, u8, f32) {
        let c = self.to_opaque_color();
        let r = (linear_to_srgb(c.r).clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (linear_to_srgb(c.g).clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (linear_to_srgb(c.b).clamp(0.0, 1.0) * 255.0).round() as u8;
        (r, g, b, self.a.clamp(0.0, 1.0))
    }

    /// Converts `(h, s, v)` to HSL `(h_deg, s_pct, l_pct)` with `s_pct`/`l_pct` in `[0.0, 1.0]`.
    pub fn to_hsl(self) -> (f32, f32, f32) {
        let l = self.v * (1.0 - self.s * 0.5);
        let s = if l <= COLOR_EPS || (1.0 - l) <= COLOR_EPS {
            0.0
        } else {
            (self.v - l) / l.min(1.0 - l)
        };
        (self.h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
    }

    /// Returns `true` when two colors match visually in 8-bit sRGB + rounded alpha.
    pub fn approx_eq_rgba(self, other: Self) -> bool {
        let (r1, g1, b1, a1) = self.to_rgba_u8();
        let (r2, g2, b2, a2) = other.to_rgba_u8();
        r1 == r2 && g1 == g2 && b1 == b2 && (a1 - a2).abs() <= 0.005
    }

    /// Formats this color according to `format` and `show_alpha`.
    ///
    /// Matches Element Plus `utils/color.ts` semantics:
    /// - `Hex`: `#RRGGBB` when `!show_alpha`, `#RRGGBBAA` when `show_alpha`.
    /// - `Rgb`: `rgb(r, g, b)` when opaque, `rgba(r, g, b, a)` when translucent.
    /// - `Hsl`: `hsl(h, s%, l%)` when opaque, `hsla(h, s%, l%, a)` when translucent.
    /// - `Hsv`: `hsv(h, s%, v%)` when opaque, `hsva(h, s%, v%, a)` when translucent.
    pub fn format(self, format: ColorFormat, show_alpha: bool) -> String {
        let eff_alpha = if show_alpha {
            self.a.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (r, g, b, _) = self.to_rgba_u8();
        let is_opaque = eff_alpha >= 0.995;

        match format {
            ColorFormat::Hex => {
                if show_alpha {
                    let a_u8 = (eff_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
                    format!("#{r:02x}{g:02x}{b:02x}{a_u8:02x}")
                } else {
                    format!("#{r:02x}{g:02x}{b:02x}")
                }
            }
            ColorFormat::Rgb => {
                if is_opaque {
                    format!("rgb({r}, {g}, {b})")
                } else {
                    format!("rgba({r}, {g}, {b}, {})", fmt_alpha(eff_alpha))
                }
            }
            ColorFormat::Hsl => {
                let (h, s, l) = self.to_hsl();
                let hi = h.round() as i32 % 360;
                let si = (s * 100.0).round() as i32;
                let li = (l * 100.0).round() as i32;
                if is_opaque {
                    format!("hsl({hi}, {si}%, {li}%)")
                } else {
                    format!("hsla({hi}, {si}%, {li}%, {})", fmt_alpha(eff_alpha))
                }
            }
            ColorFormat::Hsv => {
                let hi = self.h.round() as i32 % 360;
                let si = (self.s * 100.0).round() as i32;
                let vi = (self.v * 100.0).round() as i32;
                if is_opaque {
                    format!("hsv({hi}, {si}%, {vi}%)")
                } else {
                    format!("hsva({hi}, {si}%, {vi}%, {})", fmt_alpha(eff_alpha))
                }
            }
        }
    }
}

fn fmt_alpha(a: f32) -> String {
    let rounded = (a.clamp(0.0, 1.0) * 100.0).round() / 100.0;
    let raw = format!("{rounded:.2}");
    let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        String::from("0")
    } else {
        trimmed.to_owned()
    }
}

/// Parses `#RGB`, `#RGBA`, `#RRGGBB`, `#RRGGBBAA`, `rgb()`, `rgba()`, `hsl()`, `hsla()`,
/// `hsv()`, `hsva()`, and basic CSS named colors into [`HsvaColor`].
pub fn parse_color_str(input: &str) -> Option<HsvaColor> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_ascii_lowercase();

    match lower.as_str() {
        "transparent" => return Some(HsvaColor::new(0.0, 0.0, 0.0, 0.0)),
        "black" => return Some(HsvaColor::new(0.0, 0.0, 0.0, 1.0)),
        "white" => return Some(HsvaColor::new(0.0, 0.0, 1.0, 1.0)),
        "red" => return Some(HsvaColor::new(0.0, 1.0, 1.0, 1.0)),
        "green" => return Some(HsvaColor::from_color(hex(0x008000))),
        "blue" => return Some(HsvaColor::new(240.0, 1.0, 1.0, 1.0)),
        _ => {}
    }

    if let Some(rest) = lower
        .strip_prefix("rgba(")
        .or_else(|| lower.strip_prefix("rgb("))
    {
        return parse_rgb_fn(rest.strip_suffix(')')?);
    }
    if let Some(rest) = lower
        .strip_prefix("hsla(")
        .or_else(|| lower.strip_prefix("hsl("))
    {
        return parse_hsl_fn(rest.strip_suffix(')')?);
    }
    if let Some(rest) = lower
        .strip_prefix("hsva(")
        .or_else(|| lower.strip_prefix("hsv("))
    {
        return parse_hsv_fn(rest.strip_suffix(')')?);
    }

    parse_hex_hsva(s)
}

fn parse_hex_hsva(input: &str) -> Option<HsvaColor> {
    let h = input.trim().strip_prefix('#').unwrap_or(input.trim());
    if !h.is_ascii() {
        return None;
    }
    let (r, g, b, a) = match h.len() {
        3 => {
            let r = u8::from_str_radix(&h[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&h[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&h[2..3], 16).ok()? * 17;
            (r, g, b, 1.0)
        }
        4 => {
            let r = u8::from_str_radix(&h[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&h[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&h[2..3], 16).ok()? * 17;
            let a = (u8::from_str_radix(&h[3..4], 16).ok()? * 17) as f32 / 255.0;
            (r, g, b, a)
        }
        6 => {
            let r = u8::from_str_radix(&h[0..2], 16).ok()?;
            let g = u8::from_str_radix(&h[2..4], 16).ok()?;
            let b = u8::from_str_radix(&h[4..6], 16).ok()?;
            (r, g, b, 1.0)
        }
        8 => {
            let r = u8::from_str_radix(&h[0..2], 16).ok()?;
            let g = u8::from_str_radix(&h[2..4], 16).ok()?;
            let b = u8::from_str_radix(&h[4..6], 16).ok()?;
            let a = u8::from_str_radix(&h[6..8], 16).ok()? as f32 / 255.0;
            (r, g, b, a)
        }
        _ => return None,
    };
    Some(HsvaColor::from_color(rgba(r, g, b, a)))
}

fn split_fn_tokens(inner: &str) -> Vec<String> {
    if inner.contains(',') {
        inner
            .split(',')
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect()
    } else {
        inner
            .split([' ', '\t', '/'])
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect()
    }
}

fn parse_alpha_token(tok: &str) -> Option<f32> {
    if let Some(pct) = tok.strip_suffix('%') {
        Some((pct.trim().parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0))
    } else {
        Some(tok.parse::<f32>().ok()?.clamp(0.0, 1.0))
    }
}

fn parse_rgb_channel(tok: &str) -> Option<u8> {
    if let Some(pct) = tok.strip_suffix('%') {
        let v = (pct.trim().parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0);
        Some((v * 255.0).round() as u8)
    } else {
        let v = tok.parse::<f32>().ok()?.clamp(0.0, 255.0);
        Some(v.round() as u8)
    }
}

fn parse_pct_or_unit(tok: &str) -> Option<f32> {
    if let Some(pct) = tok.strip_suffix('%') {
        Some((pct.trim().parse::<f32>().ok()? / 100.0).clamp(0.0, 1.0))
    } else {
        let v = tok.parse::<f32>().ok()?;
        let norm = if v > 1.0 { v / 100.0 } else { v };
        Some(norm.clamp(0.0, 1.0))
    }
}

fn parse_hue_deg(tok: &str) -> Option<f32> {
    let trimmed = tok
        .strip_suffix("deg")
        .map(str::trim)
        .unwrap_or(tok);
    let v = trimmed.parse::<f32>().ok()?;
    if !v.is_finite() {
        return None;
    }
    Some(v.rem_euclid(360.0))
}

fn parse_rgb_fn(inner: &str) -> Option<HsvaColor> {
    let parts = split_fn_tokens(inner);
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let r = parse_rgb_channel(&parts[0])?;
    let g = parse_rgb_channel(&parts[1])?;
    let b = parse_rgb_channel(&parts[2])?;
    let a = if parts.len() == 4 {
        parse_alpha_token(&parts[3])?
    } else {
        1.0
    };
    Some(HsvaColor::from_color(rgba(r, g, b, a)))
}

fn parse_hsl_fn(inner: &str) -> Option<HsvaColor> {
    let parts = split_fn_tokens(inner);
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let h = parse_hue_deg(&parts[0])?;
    let s_hsl = parse_pct_or_unit(&parts[1])?;
    let l = parse_pct_or_unit(&parts[2])?;
    let a = if parts.len() == 4 {
        parse_alpha_token(&parts[3])?
    } else {
        1.0
    };
    // HSL -> HSV exact conversion.
    let v = l + s_hsl * l.min(1.0 - l);
    let s_hsv = if v <= COLOR_EPS {
        0.0
    } else {
        2.0 * (1.0 - l / v)
    };
    Some(HsvaColor::new(h, s_hsv, v, a))
}

fn parse_hsv_fn(inner: &str) -> Option<HsvaColor> {
    let parts = split_fn_tokens(inner);
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let h = parse_hue_deg(&parts[0])?;
    let s = parse_pct_or_unit(&parts[1])?;
    let v = parse_pct_or_unit(&parts[2])?;
    let a = if parts.len() == 4 {
        parse_alpha_token(&parts[3])?
    } else {
        1.0
    };
    Some(HsvaColor::new(h, s, v, a))
}

/// Per-instance persistent runtime state stored in [`WidgetStore`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct ColorPanelRuntimeState {
    has_color: bool,
    hsva: HsvaColor,
    format: ColorFormat,
}

impl Default for ColorPanelRuntimeState {
    fn default() -> Self {
        Self {
            has_color: true,
            hsva: HsvaColor::default(),
            format: ColorFormat::Hex,
        }
    }
}

/// Per-instance draft text state for the editable color input box.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct ColorInputDraft {
    focused: bool,
    buffer: String,
}

/// Shared immutable context captured by interaction closures inside one build pass.
#[derive(Clone)]
struct PanelCtx {
    root_key: String,
    scope: String,
    store: WidgetStore,
    controlled: bool,
    show_alpha: bool,
    format_controlled: bool,
    active_format: ColorFormat,
    current_hsva: HsvaColor,
    has_color: bool,
    on_change: Option<ColorPickerPanelChangeFn>,
    on_active_change: Option<ColorPickerPanelChangeFn>,
    on_format_change: Option<ColorPickerPanelFormatFn>,
}

impl PanelCtx {
    fn current_color(&self) -> (HsvaColor, bool) {
        self.store
            .get::<ColorPanelRuntimeState>(&self.scope, &self.root_key)
            .map_or((self.current_hsva, self.has_color), |st| {
                (st.hsva, st.has_color)
            })
    }

    fn current_format(&self) -> ColorFormat {
        if self.format_controlled {
            self.active_format
        } else {
            self.store
                .get::<ColorPanelRuntimeState>(&self.scope, &self.root_key)
                .map_or(self.active_format, |st| st.format)
        }
    }

    fn apply_color(
        &self,
        mut s: StateAccess<'_>,
        hsva: HsvaColor,
        commit: bool,
        tx: &mut Tx,
    ) {
        let clamped = HsvaColor::new(hsva.h, hsva.s, hsva.v, hsva.a);
        let fmt = self.current_format();
        let formatted = clamped.format(fmt, self.show_alpha);

        self.store.update(
            &self.scope,
            &self.root_key,
            ColorPanelRuntimeState::default,
            |st| {
                st.has_color = true;
                // Always retain the latest dragged HSV so `s = 0` / `v = 0` edges never
                // lose hue when a controlled parent round-trips the formatted string back.
                st.hsva = clamped;
            },
        );
        self.store.remove::<ColorInputDraft>(&self.scope, &input_draft_key(&self.root_key));

        if let Some(cb) = &self.on_active_change {
            cb(s.reborrow(), &formatted, tx);
        }
        if commit && let Some(cb) = &self.on_change {
            cb(s, &formatted, tx);
        }
    }

    fn clear_color(&self, s: StateAccess<'_>, tx: &mut Tx) {
        let controlled = self.controlled;
        self.store.update(
            &self.scope,
            &self.root_key,
            ColorPanelRuntimeState::default,
            |st| {
                if !controlled {
                    st.has_color = false;
                }
            },
        );
        self.store.remove::<ColorInputDraft>(&self.scope, &input_draft_key(&self.root_key));
        if let Some(cb) = &self.on_change {
            cb(s, "", tx);
        }
    }
}

fn input_draft_key(root_key: &str) -> String {
    format!("{root_key}/input/draft")
}

/// Element Plus `2.14.10` `ColorPickerPanel` builder (`<el-color-picker-panel>`).
pub struct ColorPickerPanel {
    key: Option<String>,
    value: Option<String>,
    default_value: Option<String>,
    border: bool,
    show_alpha: bool,
    color_format: Option<ColorFormat>,
    disabled: Option<bool>,
    predefine: Vec<String>,
    show_format_switcher: bool,
    show_actions: bool,
    clear_text: Option<String>,
    confirm_text: Option<String>,
    footer: Option<Slot>,
    on_change: Option<ColorPickerPanelChangeFn>,
    on_active_change: Option<ColorPickerPanelChangeFn>,
    on_format_change: Option<ColorPickerPanelFormatFn>,
    on_clear: Option<TxHandler>,
    on_confirm: Option<ColorPickerPanelChangeFn>,
    parts: PartModifiers<ColorPickerPanelPart>,
}

impl Default for ColorPickerPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorPickerPanel {
    /// Creates a new [`ColorPickerPanel`] with Element Plus `2.14.10` defaults.
    pub fn new() -> Self {
        Self {
            key: None,
            value: None,
            default_value: None,
            border: true,
            show_alpha: false,
            color_format: None,
            disabled: None,
            predefine: Vec::new(),
            show_format_switcher: false,
            show_actions: false,
            clear_text: None,
            confirm_text: None,
            footer: None,
            on_change: None,
            on_active_change: None,
            on_format_change: None,
            on_clear: None,
            on_confirm: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element and `WidgetStore` key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Binds a controlled color string value (authoritative over internal store state).
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Alias for [`Self::value`] matching Element Plus `v-model` naming.
    pub fn model_value(self, value: impl Into<String>) -> Self {
        self.value(value)
    }

    /// Optionally binds a controlled color value (`None` switches to uncontrolled mode).
    pub fn value_opt(mut self, value: Option<String>) -> Self {
        self.value = value;
        self
    }

    /// Sets the initial color string for uncontrolled `WidgetStore` mode.
    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Shows or hides the outer `1px` `border_color_lighter` border (default `true`).
    pub fn border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Displays the horizontal alpha slider and enables translucent swatches/formatting.
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = show;
        self
    }

    /// Explicitly sets the active output color format (overrides uncontrolled switcher state).
    pub fn color_format(mut self, format: ColorFormat) -> Self {
        self.color_format = Some(format);
        self
    }

    /// Disables all panel interactions (inherits enclosing `FieldScope::disabled` monotonically).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Configures predefined color swatch strings (supports hex, rgb/rgba, hsl/hsla, hsv/hsva).
    pub fn predefine(mut self, colors: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.predefine = colors.into_iter().map(Into::into).collect();
        self
    }

    /// Shows or hides the compact `HEX`/`RGB`/`HSL`/`HSV` format switcher button (default `false`).
    pub fn show_format_switcher(mut self, show: bool) -> Self {
        self.show_format_switcher = show;
        self
    }

    /// Shows or hides footer `Clear` / `OK` action buttons using lazy `cx.locale().colorpicker` copy.
    pub fn show_actions(mut self, show: bool) -> Self {
        self.show_actions = show;
        self
    }

    /// Overrides the `Clear` action label (defaults lazily to `cx.locale().colorpicker.clear`).
    pub fn clear_text(mut self, text: impl Into<String>) -> Self {
        self.clear_text = Some(text.into());
        self
    }

    /// Overrides the `OK` action label (defaults lazily to `cx.locale().colorpicker.confirm`).
    pub fn confirm_text(mut self, text: impl Into<String>) -> Self {
        self.confirm_text = Some(text.into());
        self
    }

    /// Adds a custom `#footer` slot rendered on the right side of the footer row.
    pub fn footer(mut self, slot: impl Into<Slot>) -> Self {
        self.footer = Some(slot.into());
        self
    }

    /// Typed callback fired when a color change commits (release, swatch click, key, input, clear).
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// State-erased callback fired when a color change commits.
    pub fn on_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Pre-erased callback fired when a color change commits.
    pub fn on_change_handler(mut self, handler: ColorPickerPanelChangeFn) -> Self {
        self.on_change = Some(handler);
        self
    }

    /// Typed callback fired continuously while dragging SV, hue, or alpha (and on Escape rollback).
    pub fn on_active_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_active_change = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// State-erased callback fired continuously while dragging SV, hue, or alpha.
    pub fn on_active_change_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_active_change = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Pre-erased callback fired continuously while dragging.
    pub fn on_active_change_handler(mut self, handler: ColorPickerPanelChangeFn) -> Self {
        self.on_active_change = Some(handler);
        self
    }

    /// Typed callback fired when the format switcher button cycles format.
    pub fn on_format_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, ColorFormat) + 'static,
    ) -> Self {
        self.on_format_change = Some(Rc::new(move |s, fmt, _| f(s.downcast::<S>(), fmt)));
        self
    }

    /// State-erased callback fired when the format switcher button cycles format.
    pub fn on_format_change_any(mut self, f: impl Fn(ColorFormat, &mut Tx) + 'static) -> Self {
        self.on_format_change = Some(Rc::new(move |_, fmt, tx| f(fmt, tx)));
        self
    }

    /// Typed callback fired when the optional `Clear` footer action is pressed.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_clear = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// State-erased callback fired when the optional `Clear` footer action is pressed.
    pub fn on_clear_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.on_clear = Some(TxHandler::any(f));
        self
    }

    /// Typed callback fired when the optional `OK` footer action is pressed.
    pub fn on_confirm<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(move |s, v, _| f(s.downcast::<S>(), v)));
        self
    }

    /// State-erased callback fired when the optional `OK` footer action is pressed.
    pub fn on_confirm_any(mut self, f: impl Fn(&str, &mut Tx) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(move |_, v, tx| f(v, tx)));
        self
    }

    /// Customizes a semantic sub-part of the panel.
    pub fn part(
        mut self,
        part: ColorPickerPanelPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Customizes the root panel element.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Merges an existing [`PartModifiers<ColorPickerPanelPart>`] bundle.
    pub fn parts(mut self, parts: PartModifiers<ColorPickerPanelPart>) -> Self {
        self.parts.extend_from(parts);
        self
    }

    /// Builds the interactive [`ColorPickerPanel`] using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let root_key = self
            .key
            .clone()
            .unwrap_or_else(|| String::from("ep-color-picker-panel"));
        let scope = cx.scope().to_owned();
        let store = cx.store().clone();
        let disabled = cx.field_disabled() || self.disabled.unwrap_or(false);
        let controlled = self.value.is_some();
        let format_controlled = self.color_format.is_some();
        let default_format = self.color_format.unwrap_or(if self.show_alpha {
            ColorFormat::Rgb
        } else {
            ColorFormat::Hex
        });

        let seed_str = self
            .default_value
            .as_deref()
            .unwrap_or(DEFAULT_INITIAL_HEX);
        let seed_parsed = parse_color_str(seed_str);
        let seed_state = ColorPanelRuntimeState {
            has_color: seed_parsed.is_some(),
            hsva: seed_parsed.unwrap_or_default(),
            format: default_format,
        };

        let stored = store.get_or_insert_with(&scope, &root_key, || seed_state);
        let (hsva, has_color) = if let Some(ref val_str) = self.value {
            if val_str.trim().is_empty() {
                (stored.hsva, false)
            } else if let Some(parsed) = parse_color_str(val_str) {
                // Keep stored HSV when RGBA matches so dragging along black/white edges never
                // snaps hue back to 0.
                let eff = if stored.hsva.approx_eq_rgba(parsed) {
                    stored.hsva
                } else {
                    parsed
                };
                (eff, true)
            } else {
                (stored.hsva, false)
            }
        } else {
            (stored.hsva, stored.has_color)
        };

        let active_format = self.color_format.unwrap_or(stored.format);
        let formatted_value = if has_color {
            hsva.format(active_format, self.show_alpha)
        } else {
            String::new()
        };

        let pctx = Rc::new(PanelCtx {
            root_key: root_key.clone(),
            scope: scope.clone(),
            store: store.clone(),
            controlled,
            show_alpha: self.show_alpha,
            format_controlled,
            active_format,
            current_hsva: hsva,
            has_color,
            on_change: self.on_change.clone(),
            on_active_change: self.on_active_change.clone(),
            on_format_change: self.on_format_change.clone(),
        });

        let (sv_el, sv_cursor) = self.build_sv_panel(&pctx, hsva, &formatted_value, disabled, cx);
        let (hue_el, hue_thumb) =
            self.build_hue_slider(&pctx, hsva, &formatted_value, disabled, cx);
        let hue_left = CURSOR_MARGIN + COLOR_PICKER_PANEL_WIDTH - COLOR_PICKER_HUE_WIDTH;
        let top_area = el()
            .key(format!("{root_key}/wrapper"))
            .w(COLOR_PICKER_PANEL_WIDTH + CURSOR_MARGIN * 2.0)
            .h(COLOR_PICKER_SV_HEIGHT + CURSOR_MARGIN * 2.0)
            .child(sv_el.pin(Some(CURSOR_MARGIN), Some(CURSOR_MARGIN), None, None))
            .child(hue_el.pin(Some(hue_left), Some(CURSOR_MARGIN), None, None))
            .child(sv_cursor)
            .child(hue_thumb);

        let mut panel = col()
            .key(root_key.clone())
            .w(COLOR_PICKER_PANEL_WIDTH + COLOR_PICKER_PANEL_PADDING * 2.0)
            .pt(COLOR_PICKER_PANEL_PADDING - CURSOR_MARGIN)
            .px(COLOR_PICKER_PANEL_PADDING - CURSOR_MARGIN)
            .pb(COLOR_PICKER_PANEL_PADDING)
            .gap(0.0)
            .fill(theme.bg_color_overlay)
            .role("group")
            .label(format!(
                "{}: {}",
                locale.default_label,
                locale.format_description(&formatted_value)
            ))
            .child(top_area);

        if self.border {
            panel = panel
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter);
        }

        if self.show_alpha {
            let (alpha_el, alpha_thumb) =
                self.build_alpha_slider(&pctx, hsva, &formatted_value, disabled, cx);
            let alpha_area = el()
                .key(format!("{root_key}/alpha/wrap"))
                .w(COLOR_PICKER_PANEL_WIDTH + CURSOR_MARGIN * 2.0)
                .h(COLOR_PICKER_ALPHA_HEIGHT)
                .child(alpha_el.pin(Some(CURSOR_MARGIN), Some(0.0), None, None))
                .child(alpha_thumb);
            panel = panel.child(alpha_area);
        }

        let mut bottom_area = col()
            .key(format!("{root_key}/bottom"))
            .w_full()
            .px(CURSOR_MARGIN)
            .pt(if self.show_alpha { 6.0 } else { 0.0 })
            .gap(6.0);

        if !self.predefine.is_empty() {
            let predefine_el = self.build_predefine(&pctx, hsva, has_color, disabled, cx);
            bottom_area = bottom_area.child(predefine_el);
        }

        let footer_el = self.build_footer(&pctx, &formatted_value, active_format, disabled, cx);
        bottom_area = bottom_area.child(footer_el);
        panel = panel.child(bottom_area);

        if disabled {
            panel = panel.aria_disabled(true);
        }

        let panel = self.parts.apply_part(ColorPickerPanelPart::Root, panel, theme);
        self.parts.apply_root(panel, theme)
    }

    fn build_sv_panel(
        &self,
        pctx: &Rc<PanelCtx>,
        hsva: HsvaColor,
        formatted: &str,
        disabled: bool,
        cx: &UiCtx,
    ) -> (El, El) {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let pure_hue = hsv_to_rgb(hsva.h, 1.0, 1.0);
        let cur_opaque = hsva.to_opaque_color();
        let sat_pct = (hsva.s * 100.0).round() as i32;
        let val_pct = (hsva.v * 100.0).round() as i32;

        // 3 stacked borderless layers: solid pure hue + horizontal white->transparent
        // + vertical transparent->black (zero manual srgb_to_linear on gradient stops).
        let layer_hue = el()
            .key(format!("{}/sv/hue-base", pctx.root_key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .fill(pure_hue)
            .inert()
            .a11y_hidden();
        let layer_white = el()
            .key(format!("{}/sv/white-grad", pctx.root_key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .linear_gradient(
                FRAC_PI_2,
                [(0.0, Color::WHITE), (1.0, Color::WHITE.alpha(0.0))],
            )
            .inert()
            .a11y_hidden();
        let layer_black = el()
            .key(format!("{}/sv/black-grad", pctx.root_key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .linear_gradient(
                PI,
                [(0.0, Color::BLACK.alpha(0.0)), (1.0, Color::BLACK)],
            )
            .inert()
            .a11y_hidden();

        let cursor_ring = ConcentricRing::new(
            SV_CURSOR_RING,
            RING_STROKE_PX,
            Color::WHITE,
            cur_opaque,
        )
        .key(format!("{}/sv/ring", pctx.root_key))
        .build();

        // Positioned in the enclosing `top_area` (`CURSOR_MARGIN` padding around `sv`) so the
        // ring center sits directly on palette edges/corners without clipping or layout overflow.
        let cursor_left = (hsva.s * COLOR_PICKER_SV_WIDTH).clamp(0.0, COLOR_PICKER_SV_WIDTH);
        let cursor_top =
            ((1.0 - hsva.v) * COLOR_PICKER_SV_HEIGHT).clamp(0.0, COLOR_PICKER_SV_HEIGHT);

        let mut cursor = el()
            .key(format!("{}/sv/cursor", pctx.root_key))
            .pin(Some(cursor_left), Some(cursor_top), None, None)
            .size(SV_CURSOR_OUTER, SV_CURSOR_OUTER)
            .radius(SV_CURSOR_OUTER * 0.5)
            .fill(rgba(0, 0, 0, 0.35))
            .center()
            .inert()
            .child(cursor_ring);

        let mut sv = el()
            .key(format!("{}/sv", pctx.root_key))
            .size(COLOR_PICKER_SV_WIDTH, COLOR_PICKER_SV_HEIGHT)
            .radius(2.0)
            .clip_rounded(2.0)
            .role("slider")
            .label(locale.sv_label.clone())
            .a11y_value(locale.format_sv_description(
                &sat_pct.to_string(),
                &val_pct.to_string(),
                formatted,
            ))
            .range_value(sat_pct as f64, 0.0, 100.0)
            .range_step(1.0)
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .focusable(!disabled)
            .child(layer_hue)
            .child(layer_white)
            .child(layer_black);

        if disabled {
            sv = sv.opacity(DISABLED_OPACITY).aria_disabled(true);
            cursor = cursor.opacity(DISABLED_OPACITY);
        } else {
            sv = sv
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.base);

            let pctx_d = Rc::clone(pctx);
            sv = sv.on_drag_handler(DragHandler::from_erased(
                move |s, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        let (start, _) = pctx_d.current_color();
                        d.set_data_rect([start.h, start.s, start.v, start.a]);
                        let [nx, ny] = DragSession::normalized_xy(d);
                        let next = HsvaColor::new(start.h, nx, 1.0 - ny, start.a);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Move => {
                        let [sh, _, _, sa] = d.data_rect();
                        let [nx, ny] = DragSession::normalized_xy(d);
                        let next = HsvaColor::new(sh, nx, 1.0 - ny, sa);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Up => {
                        let [sh, ss, sv_val, sa] = d.data_rect();
                        if d.cancelled() {
                            let rollback = HsvaColor::new(sh, ss, sv_val, sa);
                            pctx_d.apply_color(s, rollback, false, tx);
                        } else {
                            let [nx, ny] = DragSession::normalized_xy(d);
                            let next = HsvaColor::new(sh, nx, 1.0 - ny, sa);
                            pctx_d.apply_color(s, next, true, tx);
                        }
                        tx.instant();
                    }
                },
            ));

            let pctx_k = Rc::clone(pctx);
            sv = sv.on_key_handler(KeyHandler::from_erased(
                move |s, ev: &KeyEvent, tx: &mut Tx| {
                    let step = if ev.mods.shift { 0.10 } else { 0.01 };
                    let (cur, _) = pctx_k.current_color();
                    let next = match ev.key {
                        Key::Left => HsvaColor::new(cur.h, cur.s - step, cur.v, cur.a),
                        Key::Right => HsvaColor::new(cur.h, cur.s + step, cur.v, cur.a),
                        Key::Up => HsvaColor::new(cur.h, cur.s, cur.v + step, cur.a),
                        Key::Down => HsvaColor::new(cur.h, cur.s, cur.v - step, cur.a),
                        _ => return false,
                    };
                    pctx_k.apply_color(s, next, true, tx);
                    tx.instant();
                    true
                },
            ));
        }

        (
            self.parts.apply_part(ColorPickerPanelPart::SvPanel, sv, theme),
            cursor,
        )
    }

    fn build_hue_slider(
        &self,
        pctx: &Rc<PanelCtx>,
        hsva: HsvaColor,
        formatted: &str,
        disabled: bool,
        cx: &UiCtx,
    ) -> (El, El) {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let hue_deg = hsva.h.round() as i32;

        let bar = el()
            .key(format!("{}/hue/bar", pctx.root_key))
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

        // Official `color-picker-panel.scss`: vertical rectangular white bar thumb (100% × 4px).
        let thumb_y = CURSOR_MARGIN
            + ((hsva.h / 360.0) * COLOR_PICKER_HUE_HEIGHT - SLIDER_THUMB_THICKNESS * 0.5)
                .clamp(0.0, COLOR_PICKER_HUE_HEIGHT - SLIDER_THUMB_THICKNESS);
        let thumb_x = CURSOR_MARGIN + COLOR_PICKER_PANEL_WIDTH - COLOR_PICKER_HUE_WIDTH;

        let mut thumb = build_slider_bar_thumb(
            format!("{}/hue/thumb", pctx.root_key),
            COLOR_PICKER_HUE_WIDTH,
            SLIDER_THUMB_THICKNESS,
            thumb_x,
            thumb_y,
            theme,
        );

        let mut hue = el()
            .key(format!("{}/hue", pctx.root_key))
            .size(COLOR_PICKER_HUE_WIDTH, COLOR_PICKER_HUE_HEIGHT)
            .role("slider")
            .label(locale.hue_label.clone())
            .a11y_value(locale.format_hue_description(&hue_deg.to_string(), formatted))
            .range_value(hue_deg as f64, 0.0, 360.0)
            .range_step(1.0)
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .focusable(!disabled)
            .child(bar);

        if disabled {
            hue = hue.opacity(DISABLED_OPACITY).aria_disabled(true);
            thumb = thumb.opacity(DISABLED_OPACITY);
        } else {
            hue = hue
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.base);

            let pctx_d = Rc::clone(pctx);
            hue = hue.on_drag_handler(DragHandler::from_erased(
                move |s, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        let (start, _) = pctx_d.current_color();
                        d.set_data_rect([start.h, start.s, start.v, start.a]);
                        let ny = DragSession::normalized_y(d);
                        let next = HsvaColor::new(ny * 360.0, start.s, start.v, start.a);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Move => {
                        let [_, ss, sv_val, sa] = d.data_rect();
                        let ny = DragSession::normalized_y(d);
                        let next = HsvaColor::new(ny * 360.0, ss, sv_val, sa);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Up => {
                        let [sh, ss, sv_val, sa] = d.data_rect();
                        if d.cancelled() {
                            let rollback = HsvaColor::new(sh, ss, sv_val, sa);
                            pctx_d.apply_color(s, rollback, false, tx);
                        } else {
                            let ny = DragSession::normalized_y(d);
                            let next = HsvaColor::new(ny * 360.0, ss, sv_val, sa);
                            pctx_d.apply_color(s, next, true, tx);
                        }
                        tx.instant();
                    }
                },
            ));

            let pctx_k = Rc::clone(pctx);
            hue = hue.on_key_handler(KeyHandler::from_erased(
                move |s, ev: &KeyEvent, tx: &mut Tx| {
                    let step = if ev.mods.shift { 10.0 } else { 1.0 };
                    let (cur, _) = pctx_k.current_color();
                    let next_h = match ev.key {
                        Key::Up | Key::Left => (cur.h - step).clamp(0.0, 359.99),
                        Key::Down | Key::Right => (cur.h + step).clamp(0.0, 359.99),
                        Key::Home => 0.0,
                        Key::End => 359.99,
                        _ => return false,
                    };
                    pctx_k.apply_color(s, HsvaColor::new(next_h, cur.s, cur.v, cur.a), true, tx);
                    tx.instant();
                    true
                },
            ));
        }

        (
            self.parts
                .apply_part(ColorPickerPanelPart::HueSlider, hue, theme),
            thumb,
        )
    }

    fn build_alpha_slider(
        &self,
        pctx: &Rc<PanelCtx>,
        hsva: HsvaColor,
        formatted: &str,
        disabled: bool,
        cx: &UiCtx,
    ) -> (El, El) {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let alpha_pct = (hsva.a * 100.0).round() as i32;
        let opaque = hsva.to_opaque_color();

        let checker = build_checkerboard(
            &format!("{}/alpha/checker", pctx.root_key),
            COLOR_PICKER_ALPHA_WIDTH,
            COLOR_PICKER_ALPHA_HEIGHT,
            CHECKER_TILE_PX,
            theme,
        )
        .radius(1.0)
        .clip_rounded(1.0);

        let grad = el()
            .key(format!("{}/alpha/grad", pctx.root_key))
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(1.0)
            .clip_rounded(1.0)
            .linear_gradient(
                FRAC_PI_2,
                [(0.0, opaque.alpha(0.0)), (1.0, opaque.alpha(1.0))],
            )
            .inert()
            .a11y_hidden();

        // Official `color-picker-panel.scss`: horizontal rectangular white bar thumb (4px × 100%).
        let thumb_x = CURSOR_MARGIN
            + (hsva.a * COLOR_PICKER_ALPHA_WIDTH - SLIDER_THUMB_THICKNESS * 0.5)
                .clamp(0.0, COLOR_PICKER_ALPHA_WIDTH - SLIDER_THUMB_THICKNESS);

        let mut thumb = build_slider_bar_thumb(
            format!("{}/alpha/thumb", pctx.root_key),
            SLIDER_THUMB_THICKNESS,
            COLOR_PICKER_ALPHA_HEIGHT,
            thumb_x,
            0.0,
            theme,
        );

        let mut alpha = el()
            .key(format!("{}/alpha", pctx.root_key))
            .size(COLOR_PICKER_ALPHA_WIDTH, COLOR_PICKER_ALPHA_HEIGHT)
            .role("slider")
            .label(locale.alpha_label.clone())
            .a11y_value(locale.format_alpha_description(&alpha_pct.to_string(), formatted))
            .range_value(alpha_pct as f64, 0.0, 100.0)
            .range_step(1.0)
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .focusable(!disabled)
            .child(checker)
            .child(grad);

        if disabled {
            alpha = alpha.opacity(DISABLED_OPACITY).aria_disabled(true);
            thumb = thumb.opacity(DISABLED_OPACITY);
        } else {
            alpha = alpha
                .keyboard_focus_only()
                .focus_ring(2.0, 1.0, theme.primary.base);

            let pctx_d = Rc::clone(pctx);
            alpha = alpha.on_drag_handler(DragHandler::from_erased(
                move |s, d: &mut Drag, tx: &mut Tx| match d.phase {
                    Phase::Down => {
                        let (start, _) = pctx_d.current_color();
                        d.set_data_rect([start.h, start.s, start.v, start.a]);
                        let nx = DragSession::normalized_x(d);
                        let next = HsvaColor::new(start.h, start.s, start.v, nx);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Move => {
                        let [sh, ss, sv_val, _] = d.data_rect();
                        let nx = DragSession::normalized_x(d);
                        let next = HsvaColor::new(sh, ss, sv_val, nx);
                        pctx_d.apply_color(s, next, false, tx);
                        tx.instant();
                    }
                    Phase::Up => {
                        let [sh, ss, sv_val, sa] = d.data_rect();
                        if d.cancelled() {
                            let rollback = HsvaColor::new(sh, ss, sv_val, sa);
                            pctx_d.apply_color(s, rollback, false, tx);
                        } else {
                            let nx = DragSession::normalized_x(d);
                            let next = HsvaColor::new(sh, ss, sv_val, nx);
                            pctx_d.apply_color(s, next, true, tx);
                        }
                        tx.instant();
                    }
                },
            ));

            let pctx_k = Rc::clone(pctx);
            alpha = alpha.on_key_handler(KeyHandler::from_erased(
                move |s, ev: &KeyEvent, tx: &mut Tx| {
                    let step = if ev.mods.shift { 0.10 } else { 0.01 };
                    let (cur, _) = pctx_k.current_color();
                    let next_a = match ev.key {
                        Key::Left | Key::Down => (cur.a - step).clamp(0.0, 1.0),
                        Key::Right | Key::Up => (cur.a + step).clamp(0.0, 1.0),
                        Key::Home => 0.0,
                        Key::End => 1.0,
                        _ => return false,
                    };
                    pctx_k.apply_color(s, HsvaColor::new(cur.h, cur.s, cur.v, next_a), true, tx);
                    tx.instant();
                    true
                },
            ));
        }

        (
            self.parts
                .apply_part(ColorPickerPanelPart::AlphaSlider, alpha, theme),
            thumb,
        )
    }

    fn build_predefine(
        &self,
        pctx: &Rc<PanelCtx>,
        hsva: HsvaColor,
        has_color: bool,
        disabled: bool,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let radius = theme.border_radius_base;

        let swatches: Vec<El> = self
            .predefine
            .iter()
            .enumerate()
            .map(|(idx, raw)| {
                let parsed = parse_color_str(raw);
                let fill_color = parsed
                    .map(HsvaColor::to_color)
                    .unwrap_or(Color::TRANSPARENT);
                let is_translucent = parsed.is_some_and(|c| c.a < 0.995);
                let selected = has_color
                    && parsed.is_some_and(|p| p.approx_eq_rgba(hsva));

                let mut inner = el()
                    .size(COLOR_PICKER_SWATCH_SIZE, COLOR_PICKER_SWATCH_SIZE)
                    .radius(radius)
                    .clip_rounded(radius);

                if self.show_alpha && is_translucent {
                    inner = inner.child(build_checkerboard(
                        &format!("{}/predefine/{idx}/checker", pctx.root_key),
                        COLOR_PICKER_SWATCH_SIZE,
                        COLOR_PICKER_SWATCH_SIZE,
                        SWATCH_CHECKER_TILE_PX,
                        theme,
                    ));
                }

                inner = inner.child(
                    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .fill(fill_color)
                        .inert()
                        .a11y_hidden(),
                );

                let mut btn = el()
                    .key(format!("{}/predefine/{idx}", pctx.root_key))
                    .size(COLOR_PICKER_SWATCH_SIZE, COLOR_PICKER_SWATCH_SIZE)
                    .radius(radius)
                    .role("button")
                    .label(locale.format_predefine_description(raw))
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
                    .focusable(!disabled)
                    .child(inner);

                if selected {
                    btn = btn
                        .box_shadow(Shadow {
                            blur: 3.0,
                            spread: 2.0,
                            color: theme.primary.base,
                            ..Shadow::default()
                        })
                        .shadow_outside();
                }

                if disabled {
                    btn = btn.opacity(DISABLED_OPACITY).aria_disabled(true);
                } else {
                    btn = btn
                        .keyboard_focus_only()
                        .focus_ring(2.0, 2.0, theme.primary.base);
                    if let Some(target_color) = parsed {
                        let pctx_p = Rc::clone(pctx);
                        btn = btn.on_press(TxHandler::from_erased(move |s, tx| {
                            let next = if pctx_p.show_alpha {
                                target_color
                            } else {
                                HsvaColor::new(
                                    target_color.h,
                                    target_color.s,
                                    target_color.v,
                                    1.0,
                                )
                            };
                            pctx_p.apply_color(s, next, true, tx);
                            tx.instant();
                        }));
                    }
                }
                btn
            })
            .collect();

        let container = row()
            .key(format!("{}/predefine", pctx.root_key))
            .w(COLOR_PICKER_SV_WIDTH)
            .pt(2.0)
            .flex_wrap()
            .gap(COLOR_PICKER_SWATCH_GAP)
            .children(swatches);

        self.parts
            .apply_part(ColorPickerPanelPart::Predefine, container, theme)
    }

    fn build_footer(
        &self,
        pctx: &Rc<PanelCtx>,
        formatted: &str,
        active_format: ColorFormat,
        disabled: bool,
        cx: &UiCtx,
    ) -> El {
        let theme = cx.theme();
        let locale = &cx.locale().colorpicker;
        let draft_key = input_draft_key(&pctx.root_key);
        let draft = pctx
            .store
            .get::<ColorInputDraft>(&pctx.scope, &draft_key)
            .unwrap_or_default();
        let display_text = if draft.focused {
            draft.buffer.clone()
        } else {
            formatted.to_owned()
        };

        let input_key = format!("{}/input", pctx.root_key);
        let focus_target = input_key.clone();
        let mut field_inner = row()
            .key(input_key.clone())
            .role("textbox")
            .label(locale.default_label.clone())
            .w(INPUT_WIDTH)
            .min_w(0.0)
            .h(theme.size_height(ComponentSize::Small))
            .px(8.0)
            .center_y()
            .clip_x()
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Text
            })
            .focusable(!disabled)
            .focus_on_press()
            .disabled(disabled)
            .child(
                text(display_text)
                    .w_full()
                    .min_w(0.0)
                    .truncate()
                    .font(theme.font_tabular(theme.font_size_extra_small))
                    .color(if disabled {
                        theme.disabled_text_color
                    } else {
                        theme.text_color_regular
                    }),
            );

        if !disabled {
            let pctx_f = Rc::clone(pctx);
            let dk_f = draft_key.clone();
            let cur_fmt = formatted.to_owned();
            field_inner = field_inner
                .on_press(TxHandler::any(move |tx: &mut Tx| {
                    tx.focus(&focus_target, false);
                }))
                .on_focus_change_handler(BoolHandler::from_erased(move |s, focused, tx| {
                    if focused {
                        pctx_f.store.set(
                            &pctx_f.scope,
                            &dk_f,
                            ColorInputDraft {
                                focused: true,
                                buffer: cur_fmt.clone(),
                            },
                        );
                    } else if let Some(prev) =
                        pctx_f.store.get::<ColorInputDraft>(&pctx_f.scope, &dk_f)
                    {
                        if let Some(parsed) = parse_color_str(&prev.buffer) {
                            let next = if pctx_f.show_alpha {
                                parsed
                            } else {
                                HsvaColor::new(parsed.h, parsed.s, parsed.v, 1.0)
                            };
                            pctx_f.apply_color(s, next, true, tx);
                        } else {
                            pctx_f.store.remove::<ColorInputDraft>(&pctx_f.scope, &dk_f);
                        }
                    }
                }))
                .on_key_handler({
                    let pctx_k = Rc::clone(pctx);
                    let dk_k = draft_key.clone();
                    KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                        if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                            return false;
                        }
                        match &ev.key {
                            Key::Text(ch)
                                if ch.chars().all(|c| {
                                    c.is_ascii_alphanumeric() || "#(),.% -".contains(c)
                                }) =>
                            {
                                pctx_k.store.update(
                                    &pctx_k.scope,
                                    &dk_k,
                                    ColorInputDraft::default,
                                    |d| {
                                        d.focused = true;
                                        d.buffer.push_str(ch);
                                    },
                                );
                                true
                            }
                            Key::Backspace => {
                                pctx_k.store.update(
                                    &pctx_k.scope,
                                    &dk_k,
                                    ColorInputDraft::default,
                                    |d| {
                                        d.focused = true;
                                        d.buffer.pop();
                                    },
                                );
                                true
                            }
                            Key::Enter => {
                                if let Some(d) =
                                    pctx_k.store.get::<ColorInputDraft>(&pctx_k.scope, &dk_k)
                                {
                                    if let Some(parsed) = parse_color_str(&d.buffer) {
                                        let next = if pctx_k.show_alpha {
                                            parsed
                                        } else {
                                            HsvaColor::new(parsed.h, parsed.s, parsed.v, 1.0)
                                        };
                                        let normalized =
                                            next.format(pctx_k.current_format(), pctx_k.show_alpha);
                                        pctx_k.apply_color(s, next, true, tx);
                                        pctx_k.store.set(
                                            &pctx_k.scope,
                                            &dk_k,
                                            ColorInputDraft {
                                                focused: true,
                                                buffer: normalized,
                                            },
                                        );
                                    } else {
                                        let (cur, has_c) = pctx_k.current_color();
                                        let reset = if has_c {
                                            cur.format(pctx_k.current_format(), pctx_k.show_alpha)
                                        } else {
                                            String::new()
                                        };
                                        pctx_k.store.set(
                                            &pctx_k.scope,
                                            &dk_k,
                                            ColorInputDraft {
                                                focused: true,
                                                buffer: reset,
                                            },
                                        );
                                    }
                                }
                                tx.instant();
                                true
                            }
                            Key::Escape => {
                                let (cur, has_c) = pctx_k.current_color();
                                let reset = if has_c {
                                    cur.format(pctx_k.current_format(), pctx_k.show_alpha)
                                } else {
                                    String::new()
                                };
                                pctx_k.store.set(
                                    &pctx_k.scope,
                                    &dk_k,
                                    ColorInputDraft {
                                        focused: true,
                                        buffer: reset,
                                    },
                                );
                                true
                            }
                            _ => false,
                        }
                    })
                });
        }

        let input_chrome = FieldChrome::new(&input_key)
            .variant(Variant::Outlined)
            .size(ComponentSize::Small)
            .disabled(disabled)
            .width(INPUT_WIDTH)
            .apply(field_inner, cx);
        let input_el = self
            .parts
            .apply_part(ColorPickerPanelPart::Input, input_chrome, theme);

        let mut right_row = row().gap(6.0).center_y().shrink_by(0.0);
        if self.show_format_switcher {
            let pctx_fmt = Rc::clone(pctx);
            let fmt_btn = Button::new(active_format.label())
                .key(format!("{}/format", pctx.root_key))
                .size(ComponentSize::Small)
                .plain(true)
                .disabled(disabled)
                .map_root(|e, _| e.w(FORMAT_BTN_WIDTH))
                .on_press_handler(TxHandler::from_erased(move |s, tx| {
                    let next_fmt = pctx_fmt.current_format().next();
                    if !pctx_fmt.format_controlled {
                        pctx_fmt.store.update(
                            &pctx_fmt.scope,
                            &pctx_fmt.root_key,
                            ColorPanelRuntimeState::default,
                            |st| {
                                st.format = next_fmt;
                            },
                        );
                    }
                    pctx_fmt
                        .store
                        .remove::<ColorInputDraft>(&pctx_fmt.scope, &input_draft_key(&pctx_fmt.root_key));
                    if let Some(cb) = &pctx_fmt.on_format_change {
                        cb(s, next_fmt, tx);
                    }
                    tx.instant();
                }))
                .build(cx);
            right_row = right_row.child(fmt_btn);
        }
        if let Some(slot) = &self.footer {
            right_row = right_row.child(slot.render_el(cx));
        }

        let mut main_footer = row()
            .key(format!("{}/footer", pctx.root_key))
            .w(COLOR_PICKER_PANEL_WIDTH)
            .pt(6.0)
            .justify_between()
            .center_y()
            .gap(8.0)
            .child(input_el);
        if self.show_format_switcher || self.footer.is_some() {
            main_footer = main_footer.child(right_row);
        }

        let footer_node = if self.show_actions {
            let clear_label = self
                .clear_text
                .clone()
                .unwrap_or_else(|| locale.clear.clone());
            let confirm_label = self
                .confirm_text
                .clone()
                .unwrap_or_else(|| locale.confirm.clone());

            let pctx_clr = Rc::clone(pctx);
            let on_clear_cb = self.on_clear.clone();
            let clear_btn = Button::new(clear_label)
                .key(format!("{}/clear", pctx.root_key))
                .size(ComponentSize::Small)
                .text(true)
                .disabled(disabled)
                .on_press_handler(TxHandler::from_erased(move |mut s, tx| {
                    pctx_clr.clear_color(s.reborrow(), tx);
                    if let Some(cb) = &on_clear_cb {
                        cb.call(s, tx);
                    }
                    tx.instant();
                }))
                .build(cx);

            let pctx_ok = Rc::clone(pctx);
            let on_confirm_cb = self.on_confirm.clone();
            let confirm_btn = Button::new(confirm_label)
                .key(format!("{}/confirm", pctx.root_key))
                .size(ComponentSize::Small)
                .button_type(ButtonType::Primary)
                .plain(true)
                .disabled(disabled)
                .on_press_handler(TxHandler::from_erased(move |mut s, tx| {
                    let (cur, has_c) = pctx_ok.current_color();
                    let val = if has_c {
                        cur.format(pctx_ok.current_format(), pctx_ok.show_alpha)
                    } else {
                        String::new()
                    };
                    if let Some(cb) = &pctx_ok.on_change {
                        cb(s.reborrow(), &val, tx);
                    }
                    if let Some(cb) = &on_confirm_cb {
                        cb(s, &val, tx);
                    }
                    tx.instant();
                }))
                .build(cx);

            col()
                .w(COLOR_PICKER_PANEL_WIDTH)
                .gap(8.0)
                .child(main_footer)
                .child(
                    row()
                        .w_full()
                        .justify_end()
                        .center_y()
                        .gap(6.0)
                        .child(clear_btn)
                        .child(confirm_btn),
                )
        } else {
            main_footer
        };

        self.parts
            .apply_part(ColorPickerPanelPart::Footer, footer_node, theme)
    }
}

/// Builds a rectangular white bar slider thumb matching `color-picker-panel.scss`
/// (`border-radius: 1px`, `#FFF`, `1px solid border-color-lighter`, `0 0 2px rgba(0, 0, 0, 0.6)`).
fn build_slider_bar_thumb(
    key: String,
    w: f32,
    h: f32,
    left: f32,
    top: f32,
    theme: &ElTheme,
) -> El {
    el().key(key)
        .pin(Some(left), Some(top), None, None)
        .size(w, h)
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

/// Builds a crisp tiled checkerboard backdrop matching `color-picker-panel.scss` (`#CCC` light /
/// `#333333` dark over transparent base).
fn build_checkerboard(key: &str, w: f32, h: f32, tile: f32, theme: &ElTheme) -> El {
    let color_a = if theme.dark {
        hex(0x333333)
    } else {
        hex(0xCCCCCC)
    };
    let cols = (w / tile).ceil() as usize;
    let rows = (h / tile).ceil() as usize;

    let mut tiles = Vec::with_capacity((cols * rows).div_ceil(2));
    for r in 0..rows {
        let y = r as f32 * tile;
        let th = (h - y).min(tile);
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                let x = c as f32 * tile;
                let tw = (w - x).min(tile);
                tiles.push(
                    el().pin(Some(x), Some(y), None, None)
                        .size(tw, th)
                        .fill(color_a)
                        .inert()
                        .a11y_hidden(),
                );
            }
        }
    }

    el().key(key.to_owned())
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(theme.bg_color_overlay)
        .clip_x()
        .clip_y()
        .inert()
        .a11y_hidden()
        .children(tiles)
}

#[cfg(test)]
mod tests {
    use rune::{Key, col};

    use ep_primitives::testing::{RuneTestHarness, run_matrix};
    use ep_tokens::locale::ElLocale;

    use super::*;

    #[test]
    fn parse_and_format_roundtrip_all_official_predefine_formats() {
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
            "#409EFF",
            "#fff",
            "rgba(19, 206, 102, 0.8)",
        ];
        for s in samples {
            let parsed = parse_color_str(s).unwrap_or_else(|| panic!("failed to parse {s}"));
            let hex8 = parsed.format(ColorFormat::Hex, true);
            let re_hex = parse_color_str(&hex8).expect("reparse hex8");
            assert!(
                parsed.approx_eq_rgba(re_hex),
                "hex8 mismatch for {s}: {hex8}"
            );

            let rgb_s = parsed.format(ColorFormat::Rgb, true);
            let re_rgb = parse_color_str(&rgb_s).expect("reparse rgb/rgba");
            assert!(
                parsed.approx_eq_rgba(re_rgb),
                "rgb mismatch for {s}: {rgb_s}"
            );

            let hsl_s = parsed.format(ColorFormat::Hsl, true);
            let re_hsl = parse_color_str(&hsl_s).expect("reparse hsl/hsla");
            let (r1, g1, b1, a1) = parsed.to_rgba_u8();
            let (r2, g2, b2, a2) = re_hsl.to_rgba_u8();
            assert!(
                (r1 as i32 - r2 as i32).abs() <= 4
                    && (g1 as i32 - g2 as i32).abs() <= 4
                    && (b1 as i32 - b2 as i32).abs() <= 4
                    && (a1 - a2).abs() <= 0.02,
                "hsl mismatch for {s}: {hsl_s}"
            );

            let hsv_s = parsed.format(ColorFormat::Hsv, true);
            let re_hsv = parse_color_str(&hsv_s).expect("reparse hsv/hsva");
            let (hr1, hg1, hb1, ha1) = parsed.to_rgba_u8();
            let (hr2, hg2, hb2, ha2) = re_hsv.to_rgba_u8();
            assert!(
                (hr1 as i32 - hr2 as i32).abs() <= 4
                    && (hg1 as i32 - hg2 as i32).abs() <= 4
                    && (hb1 as i32 - hb2 as i32).abs() <= 4
                    && (ha1 - ha2).abs() <= 0.02,
                "hsv mismatch for {s}: {hsv_s}"
            );
        }

        assert_eq!(
            parse_color_str("#409EFF")
                .unwrap()
                .format(ColorFormat::Hex, false),
            "#409eff"
        );
        assert!(parse_color_str("not-a-color").is_none());
        assert!(parse_color_str("#12").is_none());
    }

    #[test]
    fn sv_hue_alpha_drag_and_escape_rollback() {
        #[derive(Default)]
        struct St {
            active: Vec<String>,
            committed: Vec<String>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col().w_full().padding(8.0).child(
                    ColorPickerPanel::new()
                        .key("cp")
                        .default_value("rgba(255, 0, 0, 0.5)")
                        .show_alpha(true)
                        .color_format(ColorFormat::Hex)
                        .on_active_change(|st: &mut St, v| st.active.push(v.to_owned()))
                        .on_change(|st: &mut St, v| st.committed.push(v.to_owned()))
                        .build(cx),
                )
            },
            (420.0, 360.0),
        );

        h.assert_no_duplicate_keys();
        assert!(!h.runtime().animating(), "static panel must idle at 0 FPS");

        // Escape during SV drag restores exact initial snapshot without committing.
        h.drag_and_cancel_with_escape("cp/sv", (-60.0, 50.0), 4);
        assert!(h.state().committed.is_empty(), "cancelled drag must not commit");
        let last_active = h.state().active.last().expect("rollback emitted");
        assert!(
            last_active.starts_with("#ff0000"),
            "expected exact rollback to red, got {last_active}"
        );

        // Normal drag on SV commits a new value.
        h.drag_key("cp/sv", (-40.0, 30.0), 3);
        assert_eq!(h.state().committed.len(), 1);

        // Escape during Hue drag restores exact pre-drag color.
        let before_hue = h.state().committed.last().unwrap().clone();
        h.drag_and_cancel_with_escape("cp/hue", (0.0, 40.0), 3);
        assert_eq!(h.state().committed.len(), 1);
        assert_eq!(h.state().active.last().unwrap(), &before_hue);

        // Normal drag on Alpha commits.
        h.drag_key("cp/alpha", (50.0, 0.0), 3);
        assert_eq!(h.state().committed.len(), 2);

        h.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn predefine_format_switcher_and_actions_work() {
        #[derive(Default)]
        struct St {
            last_color: String,
            last_format: Option<ColorFormat>,
            cleared: bool,
            confirmed: Option<String>,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col().w_full().padding(8.0).child(
                    ColorPickerPanel::new()
                        .key("cp2")
                        .default_value("#409eff")
                        .show_alpha(true)
                        .show_format_switcher(true)
                        .show_actions(true)
                        .predefine(["#ff4500", "#1e90ff", "rgba(19, 206, 102, 0.8)"])
                        .on_change(|st: &mut St, v| st.last_color = v.to_owned())
                        .on_format_change(|st: &mut St, f| st.last_format = Some(f))
                        .on_clear(|st: &mut St| st.cleared = true)
                        .on_confirm(|st: &mut St, v| st.confirmed = Some(v.to_owned()))
                        .build(cx),
                )
            },
            (420.0, 400.0),
        );

        h.assert_no_duplicate_keys();
        // Default format with show_alpha is Rgb -> click cycles to Hsl.
        h.click_key("cp2/format");
        assert_eq!(h.state().last_format, Some(ColorFormat::Hsl));

        // Click first predefined swatch (#ff4500).
        h.click_key("cp2/predefine/0");
        assert!(
            h.state().last_color.starts_with("hsl("),
            "expected hsl formatted color, got {}",
            h.state().last_color
        );

        // Confirm emits current value.
        h.click_key("cp2/confirm");
        assert!(h.state().confirmed.is_some());

        // Clear fires clear callback and empties value.
        h.click_key("cp2/clear");
        assert!(h.state().cleared);
        assert_eq!(h.state().last_color, "");
    }

    #[test]
    fn disabled_panel_blocks_all_interactions_and_border_toggles() {
        #[derive(Default)]
        struct St {
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col().w_full().padding(8.0).child(
                    ColorPickerPanel::new()
                        .key("cp-dis")
                        .default_value("#ff6900")
                        .disabled(true)
                        .show_alpha(true)
                        .show_format_switcher(true)
                        .border(false)
                        .predefine(["#ff4500", "#1e90ff"])
                        .on_change(|st: &mut St, _| st.changes += 1)
                        .build(cx),
                )
            },
            (420.0, 360.0),
        );

        assert!(h.presented("cp-dis").is_some());
        h.click_key("cp-dis/predefine/0");
        h.drag_key("cp-dis/sv", (20.0, 20.0), 2);
        h.drag_key("cp-dis/hue", (0.0, 20.0), 2);
        h.drag_key("cp-dis/alpha", (20.0, 0.0), 2);
        h.click_key("cp-dis/format");
        assert_eq!(h.state().changes, 0);
        assert!(!h.runtime().animating());
    }

    #[test]
    fn editable_input_commits_valid_color_and_locale_switches() {
        #[derive(Default)]
        struct St {
            last: String,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                col().w_full().padding(8.0).child(
                    ColorPickerPanel::new()
                        .key("cp-in")
                        .default_value("#409EFF")
                        .show_actions(true)
                        .on_change(|st: &mut St, v| st.last = v.to_owned())
                        .build(cx),
                )
            },
            (420.0, 380.0),
        );

        h.set_locale(ElLocale::zh_cn());
        h.pump_frames(1, 1.0 / 60.0);
        assert!(h.presented("cp-in/clear").is_some());
        assert!(h.presented("cp-in/confirm").is_some());

        h.click_key("cp-in/input");
        for _ in 0..8 {
            h.press_key(Key::Backspace);
        }
        h.type_text("#00FF88");
        h.press_key(Key::Enter);
        assert_eq!(h.state().last, "#00ff88");
    }

    #[test]
    fn matrix_smoke_all_eight_variants_clean_and_zero_fps_idle() {
        let report = run_matrix(
            (420.0, 400.0),
            || (),
            |_, cx| {
                col().w_full().padding(12.0).child(
                    ColorPickerPanel::new()
                        .key("cp-mx")
                        .default_value("rgba(255, 69, 0, 0.68)")
                        .show_alpha(true)
                        .show_actions(true)
                        .predefine(["#ff4500", "#ffd700", "rgba(19, 206, 102, 0.8)"])
                        .build(cx),
                )
            },
            |h, _variant| {
                assert!(!h.runtime().animating(), "panel must stay 0-FPS idle");
                h.assert_no_duplicate_keys();
            },
        );
        assert_eq!(report.variants.len(), 8);
    }
}
