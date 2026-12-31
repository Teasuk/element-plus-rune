//! Element Plus `2.14.10` `Result` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/result/` and
//! `.ref/element-plus/packages/theme-chalk/src/result.scss`.

use rune::{Align, Color, El, Icon, TextStyle, col, row};

use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CIRCLE_CHECK_FILLED, CIRCLE_CLOSE_FILLED, INFO_FILLED, WARNING_FILLED,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::Slot;
use ep_tokens::theme::ElTheme;

/// Horizontal padding matching Element Plus `$result.padding` (`40px 30px`).
const RESULT_PADDING_X: f32 = 30.0;
/// Vertical padding matching Element Plus `$result.padding` (`40px 30px`).
const RESULT_PADDING_Y: f32 = 40.0;
/// Default icon size matching Element Plus `$result.icon-font-size` (`64px`).
const ICON_SIZE: f32 = 64.0;
/// Top spacing above title matching Element Plus `$result.title-margin-top` (`20px`).
const TITLE_MARGIN_TOP: f32 = 20.0;
/// Top spacing above subtitle matching Element Plus `$result.subtitle-margin-top` (`10px`).
const SUBTITLE_MARGIN_TOP: f32 = 10.0;
/// Top spacing above extra actions matching Element Plus `$result.extra-margin-top` (`30px`).
const EXTRA_MARGIN_TOP: f32 = 30.0;
/// Shared line-height multiplier for title and subtitle (`line-height: 1.3`).
const TEXT_LINE_HEIGHT_RATIO: f32 = 1.3;
/// Spacing between multiple inline elements placed in the `extra` slot.
const EXTRA_GAP: f32 = 8.0;

/// Semantic icon type matching Element Plus `ResultProps['icon']` (`IconMap`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResultIcon {
    /// Primary informational icon (`InfoFilled`, `color-primary`).
    Primary,
    /// Success icon (`CircleCheckFilled`, `color-success`).
    Success,
    /// Warning icon (`WarningFilled`, `color-warning`).
    Warning,
    /// Default informational icon (`InfoFilled`, `color-info`).
    #[default]
    Info,
    /// Error icon (`CircleCloseFilled`, `color-danger`).
    Error,
}

impl ResultIcon {
    /// Canonical Element Plus icon type keyword (`"primary"`, `"success"`, `"warning"`, `"info"`, `"error"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Error => "error",
        }
    }

    /// Official Element Plus default icon from `IconComponentMap` in `result.ts`.
    pub fn default_icon(self) -> &'static Icon {
        match self {
            Self::Primary | Self::Info => &INFO_FILLED,
            Self::Success => &CIRCLE_CHECK_FILLED,
            Self::Warning => &WARNING_FILLED,
            Self::Error => &CIRCLE_CLOSE_FILLED,
        }
    }

    /// Semantic icon foreground color matching `.icon-#{$type}` in `result.scss`.
    pub fn color(self, theme: &ElTheme) -> Color {
        match self {
            Self::Primary => theme.primary.base,
            Self::Success => theme.success.base,
            Self::Warning => theme.warning.base,
            Self::Info => theme.info.base,
            Self::Error => theme.danger.base,
        }
    }
}

/// Element Plus `Result` builder (`<el-result>`).
///
/// Displays feedback on the results of user operations or access exceptions with a centered
/// semantic (or custom) icon, title, subtitle, and optional extra action area.
#[derive(Clone, Debug, Default)]
pub struct Result {
    key: Option<String>,
    icon_type: ResultIcon,
    icon: Option<Slot>,
    title: Option<Slot>,
    sub_title: Option<Slot>,
    extra: Option<Slot>,
}

impl Result {
    /// Creates a [`Result`] with Element Plus default props (`icon_type = ResultIcon::Info`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the stable element key on the root node (deriving `{key}/icon`, `{key}/title`,
    /// `{key}/subtitle`, and `{key}/extra` for child sections).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`ResultIcon`] (defaults to [`ResultIcon::Info`]).
    pub fn icon_type(mut self, icon_type: ResultIcon) -> Self {
        self.icon_type = icon_type;
        self
    }

    /// Shorthand for [`ResultIcon::Primary`].
    pub fn primary(mut self) -> Self {
        self.icon_type = ResultIcon::Primary;
        self
    }

    /// Shorthand for [`ResultIcon::Success`].
    pub fn success(mut self) -> Self {
        self.icon_type = ResultIcon::Success;
        self
    }

    /// Shorthand for [`ResultIcon::Warning`].
    pub fn warning(mut self) -> Self {
        self.icon_type = ResultIcon::Warning;
        self
    }

    /// Shorthand for [`ResultIcon::Info`].
    pub fn info(mut self) -> Self {
        self.icon_type = ResultIcon::Info;
        self
    }

    /// Shorthand for [`ResultIcon::Error`].
    pub fn error(mut self) -> Self {
        self.icon_type = ResultIcon::Error;
        self
    }

    /// Overrides the default semantic icon with a custom [`Slot`] (`<template #icon>`).
    ///
    /// Empty plain-text slots fall back to the default [`ResultIcon`] artwork.
    pub fn icon(mut self, icon: impl Into<Slot>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets the result title content (`title` prop or `<template #title>` slot).
    ///
    /// Empty plain-text slots are omitted to match `v-if="title || $slots.title"`.
    pub fn title(mut self, title: impl Into<Slot>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the result subtitle content (`sub-title` prop or `<template #sub-title>` slot).
    ///
    /// Empty plain-text slots are omitted to match `v-if="subTitle || $slots['sub-title']"`.
    pub fn sub_title(mut self, sub_title: impl Into<Slot>) -> Self {
        self.sub_title = Some(sub_title.into());
        self
    }

    /// Sets the extra action area content (`<template #extra>` slot).
    ///
    /// Empty plain-text slots are omitted to match `v-if="$slots.extra"`.
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    /// Builds the result element using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let icon_slot = self.icon.filter(slot_is_non_empty);
        let title_slot = self.title.filter(slot_is_non_empty);
        let sub_title_slot = self.sub_title.filter(slot_is_non_empty);
        let extra_slot = self.extra.filter(slot_is_non_empty);

        let accessible_label = title_slot
            .as_ref()
            .and_then(Slot::search_text)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                sub_title_slot
                    .as_ref()
                    .and_then(Slot::search_text)
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or("Result")
            .to_owned();

        let mut root = col()
            .role("status")
            .label(accessible_label)
            .w_full()
            .min_w(0.0)
            .justify_center()
            .items_center()
            .px(RESULT_PADDING_X)
            .py(RESULT_PADDING_Y);

        if let Some(ref k) = self.key {
            root = root.key(k.clone());
        }

        let icon_content = match icon_slot {
            Some(slot) => slot.render_el(cx),
            None => ElIcon::new(self.icon_type.default_icon())
                .size(ICON_SIZE)
                .color(self.icon_type.color(theme))
                .build(cx),
        };
        let mut icon_wrap = row().center().shrink_by(0.0).child(icon_content);
        if let Some(ref k) = self.key {
            icon_wrap = icon_wrap.key(format!("{k}/icon"));
        }
        root = root.child(icon_wrap);

        if let Some(slot) = title_slot {
            let title_font = TextStyle::new(theme.font_size_extra_large, 400.0)
                .lh((theme.font_size_extra_large * TEXT_LINE_HEIGHT_RATIO).round());
            let title_el = slot.render_text_with(cx, |txt, _| {
                rune::text(txt.to_owned())
                    .w_full()
                    .min_w(0.0)
                    .font(title_font)
                    .color(theme.text_color_primary)
                    .align(Align::Center)
                    .wrap()
            });
            let mut title_wrap = row()
                .w_full()
                .min_w(0.0)
                .mt(TITLE_MARGIN_TOP)
                .justify_center()
                .child(title_el);
            if let Some(ref k) = self.key {
                title_wrap = title_wrap.key(format!("{k}/title"));
            }
            root = root.child(title_wrap);
        }

        if let Some(slot) = sub_title_slot {
            let sub_font = TextStyle::new(theme.font_size_base, 400.0)
                .lh((theme.font_size_base * TEXT_LINE_HEIGHT_RATIO).round());
            let sub_el = slot.render_text_with(cx, |txt, _| {
                rune::text(txt.to_owned())
                    .w_full()
                    .min_w(0.0)
                    .font(sub_font)
                    .color(theme.text_color_regular)
                    .align(Align::Center)
                    .wrap()
            });
            let mut sub_wrap = row()
                .w_full()
                .min_w(0.0)
                .mt(SUBTITLE_MARGIN_TOP)
                .justify_center()
                .child(sub_el);
            if let Some(ref k) = self.key {
                sub_wrap = sub_wrap.key(format!("{k}/subtitle"));
            }
            root = root.child(sub_wrap);
        }

        if let Some(slot) = extra_slot {
            let extra_el = slot.render_el(cx);
            let mut extra_wrap = row()
                .w_full()
                .min_w(0.0)
                .mt(EXTRA_MARGIN_TOP)
                .flex_wrap()
                .justify_center()
                .center_y()
                .gap(EXTRA_GAP)
                .child(extra_el);
            if let Some(ref k) = self.key {
                extra_wrap = extra_wrap.key(format!("{k}/extra"));
            }
            root = root.child(extra_wrap);
        }

        root
    }
}

#[inline]
fn slot_is_non_empty(slot: &Slot) -> bool {
    slot.as_text().is_none_or(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use rune::{col, el, text};

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::types::to_hex;

    #[test]
    fn result_icon_map_and_colors_match_element_plus() {
        assert_eq!(ResultIcon::default(), ResultIcon::Info);
        assert_eq!(ResultIcon::Primary.as_str(), "primary");
        assert_eq!(ResultIcon::Success.as_str(), "success");
        assert_eq!(ResultIcon::Warning.as_str(), "warning");
        assert_eq!(ResultIcon::Info.as_str(), "info");
        assert_eq!(ResultIcon::Error.as_str(), "error");

        assert_eq!(ResultIcon::Primary.default_icon().name, "el-icon-info-filled");
        assert_eq!(
            ResultIcon::Success.default_icon().name,
            "el-icon-circle-check-filled"
        );
        assert_eq!(
            ResultIcon::Warning.default_icon().name,
            "el-icon-warning-filled"
        );
        assert_eq!(ResultIcon::Info.default_icon().name, "el-icon-info-filled");
        assert_eq!(
            ResultIcon::Error.default_icon().name,
            "el-icon-circle-close-filled"
        );

        for theme in [ElTheme::light(), ElTheme::dark()] {
            assert_eq!(to_hex(ResultIcon::Primary.color(&theme)), to_hex(theme.primary.base));
            assert_eq!(to_hex(ResultIcon::Success.color(&theme)), to_hex(theme.success.base));
            assert_eq!(to_hex(ResultIcon::Warning.color(&theme)), to_hex(theme.warning.base));
            assert_eq!(to_hex(ResultIcon::Info.color(&theme)), to_hex(theme.info.base));
            assert_eq!(to_hex(ResultIcon::Error.color(&theme)), to_hex(theme.danger.base));
        }
    }

    #[test]
    fn result_renders_default_icon_and_omits_empty_sections() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| col().w_full().child(Result::new().key("bare").build(cx)),
            (400.0, 240.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let els = h.elements();
        let root = els
            .iter()
            .find(|e| e.key.as_deref() == Some("bare"))
            .expect("result root");
        assert_eq!(root.role, "status");
        assert!(els.iter().any(|e| e.key.as_deref() == Some("bare/icon")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("bare/title")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("bare/subtitle")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("bare/extra")));
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        let icon_rect = h.presented("bare/icon").expect("icon visible").0;
        assert!((icon_rect[2] - ICON_SIZE).abs() < 0.5);
        assert!((icon_rect[3] - ICON_SIZE).abs() < 0.5);
    }

    #[test]
    fn result_renders_title_subtitle_and_omits_empty_text_slots() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col()
                    .w_full()
                    .child(
                        Result::new()
                            .key("full")
                            .success()
                            .title("Success Tip")
                            .sub_title("Please follow the instructions")
                            .extra(text("Back").key("full-back"))
                            .build(cx),
                    )
                    .child(
                        Result::new()
                            .key("empty-text")
                            .warning()
                            .title("")
                            .sub_title("")
                            .extra("")
                            .build(cx),
                    )
            },
            (480.0, 520.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let els = h.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full/title")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full/subtitle")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full/extra")));
        assert!(els.iter().any(|e| e.text.as_deref() == Some("Success Tip")));
        assert!(
            els.iter()
                .any(|e| e.text.as_deref() == Some("Please follow the instructions"))
        );
        assert!(els.iter().any(|e| e.key.as_deref() == Some("full-back")));

        // Verify exact vertical spacing relative to Element Plus CSS vars (20px / 10px / 30px).
        let icon = h.presented("full/icon").expect("icon rect").0;
        let title = h.presented("full/title").expect("title rect").0;
        let subtitle = h.presented("full/subtitle").expect("subtitle rect").0;
        let extra = h.presented("full/extra").expect("extra rect").0;
        let icon_to_title = title[1] - (icon[1] + icon[3]);
        let title_to_sub = subtitle[1] - (title[1] + title[3]);
        let sub_to_extra = extra[1] - (subtitle[1] + subtitle[3]);
        assert!((icon_to_title - TITLE_MARGIN_TOP).abs() < 1.0, "got {icon_to_title}");
        assert!((title_to_sub - SUBTITLE_MARGIN_TOP).abs() < 1.0, "got {title_to_sub}");
        assert!((sub_to_extra - EXTRA_MARGIN_TOP).abs() < 1.0, "got {sub_to_extra}");

        assert!(!els.iter().any(|e| e.key.as_deref() == Some("empty-text/title")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("empty-text/subtitle")));
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("empty-text/extra")));
    }

    #[test]
    fn result_custom_slots_override_defaults_and_stay_idle() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    Result::new()
                        .key("custom")
                        .error()
                        .icon(Slot::render(|_| el().key("custom-icon").size(80.0, 80.0)))
                        .title(Slot::render(|_| text("404").key("custom-title")))
                        .sub_title(Slot::render(|_| {
                            text("Using slot as subtitle").key("custom-sub")
                        }))
                        .extra(Slot::render(|_| text("Retry").key("custom-extra")))
                        .build(cx),
                )
            },
            (480.0, 360.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let els = h.elements();
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-icon")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-title")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-sub")));
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-extra")));

        let icon = h.presented("custom-icon").expect("custom icon").0;
        assert!((icon[2] - 80.0).abs() < 0.5);
        assert!((icon[3] - 80.0).abs() < 0.5);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn result_empty_icon_text_falls_back_to_default_icon() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                col().w_full().child(
                    Result::new()
                        .key("fallback")
                        .info()
                        .icon("")
                        .title("Info Tip")
                        .build(cx),
                )
            },
            (400.0, 260.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let icon_rect = h.presented("fallback/icon").expect("fallback icon").0;
        assert!((icon_rect[2] - ICON_SIZE).abs() < 0.5);
        assert!((icon_rect[3] - ICON_SIZE).abs() < 0.5);
    }
}
