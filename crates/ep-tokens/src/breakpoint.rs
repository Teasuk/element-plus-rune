//! Official Element Plus 2.14.10 responsive breakpoints (`Breakpoint`, `ScreenMap`, `active_breakpoints`).
//!
//! Matches `packages/theme-chalk/src/common/var.scss`:
//! - `xs`: `< 768px`
//! - `sm`: `>= 768px`
//! - `md`: `>= 992px`
//! - `lg`: `>= 1200px`
//! - `xl`: `>= 1920px`

/// Returns the active responsive [`ScreenMap`] for a logical viewport width in points.
#[inline]
pub fn active_breakpoints(width: f32) -> ScreenMap {
    ScreenMap::from_width(width)
}

/// Official Element Plus responsive breakpoints (`xs`, `sm`, `md`, `lg`, `xl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Breakpoint {
    /// `< 768px` (extra small / mobile)
    Xs,
    /// `>= 768px` (small / tablet portrait)
    Sm,
    /// `>= 992px` (medium / compact desktop)
    Md,
    /// `>= 1200px` (large / desktop)
    Lg,
    /// `>= 1920px` (extra large / wide desktop)
    Xl,
}

impl Breakpoint {
    pub const SM_PX: f32 = 768.0;
    pub const MD_PX: f32 = 992.0;
    pub const LG_PX: f32 = 1200.0;
    pub const XL_PX: f32 = 1920.0;

    /// Classifies a logical viewport width in points into its active Element Plus breakpoint.
    #[inline]
    pub fn from_width(width: f32) -> Self {
        if width >= Self::XL_PX {
            Self::Xl
        } else if width >= Self::LG_PX {
            Self::Lg
        } else if width >= Self::MD_PX {
            Self::Md
        } else if width >= Self::SM_PX {
            Self::Sm
        } else {
            Self::Xs
        }
    }

    /// Inclusive lower bound in logical pixels for this breakpoint.
    #[inline]
    pub const fn min_width(self) -> f32 {
        match self {
            Self::Xs => 0.0,
            Self::Sm => Self::SM_PX,
            Self::Md => Self::MD_PX,
            Self::Lg => Self::LG_PX,
            Self::Xl => Self::XL_PX,
        }
    }

    /// Canonical Element Plus breakpoint name (`"xs"`, `"sm"`, `"md"`, `"lg"`, `"xl"`).
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
}

/// Active responsive screen flags matching Element Plus `$breakpoints` (`var.scss`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenMap {
    pub width: f32,
    pub breakpoint: Breakpoint,
    pub xs: bool,
    pub sm: bool,
    pub md: bool,
    pub lg: bool,
    pub xl: bool,
}

impl ScreenMap {
    /// Computes active Element Plus breakpoint flags for a logical viewport width.
    /// Non-finite or non-positive widths fall back to `1280.0`.
    #[inline]
    pub fn from_width(width: f32) -> Self {
        let width = if width.is_finite() && width > 0.0 { width } else { 1280.0 };
        let breakpoint = Breakpoint::from_width(width);
        Self {
            width,
            breakpoint,
            xs: width < Breakpoint::SM_PX,
            sm: width >= Breakpoint::SM_PX,
            md: width >= Breakpoint::MD_PX,
            lg: width >= Breakpoint::LG_PX,
            xl: width >= Breakpoint::XL_PX,
        }
    }

    /// Element Plus mobile threshold (`< 768px`, i.e. `xs-only`).
    #[inline]
    pub const fn is_mobile(self) -> bool {
        !self.sm
    }

    /// Returns `true` when the active breakpoint is at least `bp`.
    #[inline]
    pub fn at_least(self, bp: Breakpoint) -> bool {
        self.breakpoint >= bp
    }

    /// Returns `true` when the active breakpoint is strictly `bp` (matches `$breakpoints-spec` `*-only`).
    #[inline]
    pub fn is_only(self, bp: Breakpoint) -> bool {
        self.breakpoint == bp
    }

    /// Returns `("xs".."xl", active)` flags matching `$breakpoints`.
    #[inline]
    pub const fn tags(self) -> [(&'static str, bool); 5] {
        [
            ("xs", self.xs),
            ("sm", self.sm),
            ("md", self.md),
            ("lg", self.lg),
            ("xl", self.xl),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_map_matches_element_plus_breakpoints() {
        let xs = active_breakpoints(480.0);
        assert_eq!(xs.breakpoint, Breakpoint::Xs);
        assert!(xs.is_mobile());
        assert!(xs.xs && !xs.sm && !xs.md && !xs.lg && !xs.xl);

        let just_below_sm = active_breakpoints(767.0);
        assert_eq!(just_below_sm.breakpoint, Breakpoint::Xs);
        assert!(just_below_sm.is_mobile());

        let sm = active_breakpoints(768.0);
        assert_eq!(sm.breakpoint, Breakpoint::Sm);
        assert!(!sm.is_mobile());
        assert!(!sm.xs && sm.sm && !sm.md && !sm.lg && !sm.xl);

        let md = active_breakpoints(992.0);
        assert_eq!(md.breakpoint, Breakpoint::Md);
        assert!(md.sm && md.md && !md.lg && !md.xl);
        assert!(md.at_least(Breakpoint::Sm));
        assert!(md.is_only(Breakpoint::Md));
        assert!(!md.at_least(Breakpoint::Lg));

        let lg = active_breakpoints(1200.0);
        assert_eq!(lg.breakpoint, Breakpoint::Lg);
        assert!(lg.sm && lg.md && lg.lg && !lg.xl);

        let xl = active_breakpoints(1920.0);
        assert_eq!(xl.breakpoint, Breakpoint::Xl);
        assert!(!xl.xs && xl.sm && xl.md && xl.lg && xl.xl);
        assert_eq!(
            xl.tags(),
            [("xs", false), ("sm", true), ("md", true), ("lg", true), ("xl", true)]
        );
    }

    #[test]
    fn invalid_widths_fall_back_to_desktop_default() {
        for bad in [0.0, -100.0, f32::NAN, f32::INFINITY] {
            let s = active_breakpoints(bad);
            assert_eq!(s.width, 1280.0);
            assert_eq!(s.breakpoint, Breakpoint::Lg);
        }
    }

    #[test]
    fn breakpoint_min_width_and_name_match_var_scss() {
        assert_eq!(Breakpoint::Xs.min_width(), 0.0);
        assert_eq!(Breakpoint::Sm.min_width(), 768.0);
        assert_eq!(Breakpoint::Md.min_width(), 992.0);
        assert_eq!(Breakpoint::Lg.min_width(), 1200.0);
        assert_eq!(Breakpoint::Xl.min_width(), 1920.0);
        assert_eq!(Breakpoint::Lg.as_str(), "lg");
    }
}
