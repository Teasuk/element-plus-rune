//! Cross-crate stateless Element Plus `2.14.10` tri-state checkbox indicator (`Unchecked`,
//! `Checked`, `Indeterminate`) shared across `Checkbox`, `Cascader`, `Table`, and `Tree`.

use rune::{El, el};

use crate::context::UiCtx;
use crate::core_icons::CHECK;
use crate::icons::ElIcon;

/// Visual state of an Element Plus tri-state checkbox box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckIndicatorState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

impl CheckIndicatorState {
    /// Derives the indicator state from `(checked, indeterminate)` flags, matching Element Plus
    /// where `indeterminate` takes visual precedence over `checked`.
    pub const fn from_flags(checked: bool, indeterminate: bool) -> Self {
        if indeterminate {
            Self::Indeterminate
        } else if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// Hover tinting mode applied to an enabled [`CheckIndicator`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckIndicatorHover {
    /// No hover styling attached directly to the box.
    #[default]
    None,
    /// Reacts to an enclosing `.hover_group_pointer()` container (`Checkbox` label row).
    Group,
    /// Reacts to pointer hover directly on the box (`InlineCheckbox` without label row).
    Direct,
}

/// Stateless visual primitive rendering the Element Plus `2.14.10` checkbox square indicator
/// (`theme-chalk/src/common/var.scss`):
/// - Default size `14x14`, radius `2px` (`border-radius-small`).
/// - `Checked`: `primary.base` fill/border with white `CHECK` glyph.
/// - `Indeterminate`: `primary.base` fill/border with centered white horizontal bar.
/// - `Unchecked`: `fill_color_blank` fill and `border_color` (`#DCDFE6`) border.
pub struct CheckIndicator {
    state: CheckIndicatorState,
    size: f32,
    radius: Option<f32>,
    disabled: bool,
    hover: CheckIndicatorHover,
    mark_key_prefix: Option<String>,
}

impl CheckIndicator {
    /// Creates a new [`CheckIndicator`] defaulting to Element Plus standard `14x14` sizing.
    pub fn new(state: CheckIndicatorState) -> Self {
        Self {
            state,
            size: 14.0,
            radius: None,
            disabled: false,
            hover: CheckIndicatorHover::None,
            mark_key_prefix: None,
        }
    }

    /// Toggles between compact `12x12` (`true`) and Element Plus default `14x14` (`false`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.size = if compact { 12.0 } else { 14.0 };
        self
    }

    /// Sets explicit square dimension in logical points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(8.0);
        self
    }

    /// Overrides corner radius (defaults to `theme.border_radius_small = 2px`).
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Renders disabled surface and mark tokens and suppresses hover styling.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Selects how hover border/fill transitions attach (`None`, `Group`, or `Direct`).
    pub fn hover(mut self, hover: CheckIndicatorHover) -> Self {
        self.hover = hover;
        self
    }

    /// Optional key prefix attached as `"{prefix}-check"` / `"{prefix}-mixed"` on inner marks.
    pub fn mark_key_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.mark_key_prefix = Some(prefix.into());
        self
    }

    /// Builds the checkbox indicator element styled from `cx.theme()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let compact = self.size <= 12.5;
        let radius = self.radius.unwrap_or(theme.border_radius_small);
        let tick_sz = if compact { 8.0 } else { 10.0 };
        let (bar_w, bar_h) = if compact { (6.0, 2.0) } else { (8.0, 2.0) };
        let filled = matches!(
            self.state,
            CheckIndicatorState::Checked | CheckIndicatorState::Indeterminate
        );

        let (bg, border) = if self.disabled {
            if filled {
                (theme.border_color_extra_light, theme.border_color)
            } else {
                (theme.disabled_bg_color, theme.border_color)
            }
        } else if filled {
            (theme.primary.base, theme.primary.base)
        } else {
            (theme.fill_color_blank, theme.border_color)
        };

        let mut box_el = el()
            .size(self.size, self.size)
            .shrink_by(0.0)
            .radius(radius)
            .fill(bg)
            .border(1.0, border)
            .border_layout()
            .center();

        if !self.disabled {
            match (self.hover, filled) {
                (CheckIndicatorHover::Group, true) => {
                    box_el = box_el
                        .group_fill(theme.primary.light_3)
                        .group_border(theme.primary.light_3);
                }
                (CheckIndicatorHover::Group, false) => {
                    box_el = box_el.group_border(theme.primary.base);
                }
                (CheckIndicatorHover::Direct, true) => {
                    box_el = box_el
                        .hover_fill(theme.primary.light_3)
                        .hover_border(theme.primary.light_3);
                }
                (CheckIndicatorHover::Direct, false) => {
                    box_el = box_el.hover_border(theme.primary.base);
                }
                (CheckIndicatorHover::None, _) => {}
            }
        }

        let mark_color = if self.disabled {
            theme.text_color_placeholder
        } else {
            theme.color_white
        };

        match self.state {
            CheckIndicatorState::Checked => {
                let mut tick = ElIcon::new(&CHECK).size(tick_sz).color(mark_color).build(cx);
                if let Some(prefix) = self.mark_key_prefix {
                    tick = tick.key(format!("{prefix}-check"));
                }
                box_el = box_el.child(tick);
            }
            CheckIndicatorState::Indeterminate => {
                let mut bar = el()
                    .w(bar_w)
                    .h(bar_h)
                    .radius(1.0)
                    .fill(mark_color);
                if let Some(prefix) = self.mark_key_prefix {
                    bar = bar.key(format!("{prefix}-mixed"));
                }
                box_el = box_el.child(bar);
            }
            CheckIndicatorState::Unchecked => {}
        }

        box_el
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, row};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::{ConfigProvider, ElLocale, ElTheme};

    fn info_of<S: 'static>(rt: &Runtime<S>, key: &str) -> rune::ElementInfo {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
    }

    #[test]
    fn check_indicator_renders_tri_state_disabled_compact_and_mark_keys() {
        #[derive(Default)]
        struct State {
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );
            let body = row()
                .padding(12.0)
                .gap(8.0)
                .child(
                    CheckIndicator::new(CheckIndicatorState::Unchecked)
                        .build(&ui_cx)
                        .key("cb-u"),
                )
                .child(
                    CheckIndicator::new(CheckIndicatorState::Checked)
                        .mark_key_prefix("cb-c")
                        .build(&ui_cx)
                        .key("cb-c"),
                )
                .child(
                    CheckIndicator::new(CheckIndicatorState::from_flags(true, true))
                        .mark_key_prefix("cb-i")
                        .build(&ui_cx)
                        .key("cb-i"),
                )
                .child(
                    CheckIndicator::new(CheckIndicatorState::Indeterminate)
                        .compact(true)
                        .disabled(true)
                        .mark_key_prefix("cb-cd")
                        .build(&ui_cx)
                        .key("cb-cd"),
                );
            ElApp::new(body).build(&ui_cx)
        }

        let theme = ElTheme::light();
        let mut rt = Runtime::new(State::default(), view, (240.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);

        let u = info_of(&rt, "cb-u");
        assert_eq!(u.fill, theme.fill_color_blank);
        assert_eq!(u.rect[2], 14.0);

        let c = info_of(&rt, "cb-c");
        assert_eq!(c.fill, theme.primary.base);
        assert!(rt.elements().iter().any(|e| e.key.as_deref() == Some("cb-c-check")));

        let i = info_of(&rt, "cb-i");
        assert_eq!(i.fill, theme.primary.base);
        let i_mark = info_of(&rt, "cb-i-mixed");
        assert_eq!(i_mark.rect[2], 8.0);
        assert_eq!(i_mark.rect[3], 2.0);
        assert_eq!(i_mark.fill, theme.color_white);

        let cd = info_of(&rt, "cb-cd");
        assert_eq!(cd.fill, theme.border_color_extra_light);
        assert_eq!(cd.rect[2], 12.0);
        let cd_mark = info_of(&rt, "cb-cd-mixed");
        assert_eq!(cd_mark.rect[2], 6.0);
        assert_eq!(cd_mark.rect[3], 2.0);
        assert_eq!(cd_mark.fill, theme.text_color_placeholder);
    }
}
