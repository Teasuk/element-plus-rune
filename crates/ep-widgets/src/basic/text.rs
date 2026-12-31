//! Element Plus `2.14.10` `Text` (`Basic`).
//!
//! Mirrors `.ref/element-plus/packages/components/text/` and
//! `.ref/element-plus/packages/theme-chalk/src/text.scss`.
//!
//! Font sizes follow `$text-font-size` in `packages/theme-chalk/src/common/var.scss`:
//! `large` -> `--el-font-size-medium` (`16px` in Standard),
//! `default` -> `--el-font-size-base` (`14px` in Standard),
//! `small` -> `--el-font-size-extra-small` (`12px` in Standard).

use rune::tok::Family;
use rune::{Color, El, SpanBox, TextDecoration, TextStyle, row, text};

use ep_primitives::context::UiCtx;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::ComponentSize;

/// Semantic text type matching Element Plus `TextProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextType {
    #[default]
    Default,
    Primary,
    Success,
    Warning,
    Danger,
    Info,
}

impl TextType {
    /// Canonical Element Plus type keyword (`""` for [`Self::Default`]).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Info => "info",
        }
    }
}

/// Semantic HTML tag variants matching Element Plus `TextProps['tag']` override examples
/// (`span`, `p`, `b`, `i`, `sub`, `sup`, `small`, `ins`, `del`, `mark`, `code`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextTag {
    #[default]
    Span,
    P,
    Bold,
    Italic,
    Sub,
    Sup,
    Small,
    Ins,
    Del,
    Mark,
    Code,
}

impl TextTag {
    /// Canonical HTML tag name for this variant.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Span => "span",
            Self::P => "p",
            Self::Bold => "b",
            Self::Italic => "i",
            Self::Sub => "sub",
            Self::Sup => "sup",
            Self::Small => "small",
            Self::Ins => "ins",
            Self::Del => "del",
            Self::Mark => "mark",
            Self::Code => "code",
        }
    }
}

/// Element Plus `Text` builder (`<el-text>`).
pub struct Text {
    key: Option<String>,
    content: String,
    text_type: TextType,
    size: Option<ComponentSize>,
    truncated: bool,
    line_clamp: Option<u32>,
    tag: TextTag,
    selectable: bool,
    tooltip: Option<String>,
    width: Option<f32>,
    max_width: Option<f32>,
    children: Vec<El>,
}

impl Text {
    /// Creates a text element with string content.
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            key: None,
            content: content.into(),
            text_type: TextType::Default,
            size: None,
            truncated: false,
            line_clamp: None,
            tag: TextTag::Span,
            selectable: false,
            tooltip: None,
            width: None,
            max_width: None,
            children: Vec::new(),
        }
    }

    /// Creates an empty text container intended for mixed child elements (icons, nested `Text`,
    /// buttons, etc.).
    pub fn empty() -> Self {
        Self::new(String::new())
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic text color type (`type`).
    pub fn text_type(mut self, text_type: TextType) -> Self {
        self.text_type = text_type;
        self
    }

    /// Shorthand for `.text_type(TextType::Primary)`.
    pub fn primary(self) -> Self {
        self.text_type(TextType::Primary)
    }

    /// Shorthand for `.text_type(TextType::Success)`.
    pub fn success(self) -> Self {
        self.text_type(TextType::Success)
    }

    /// Shorthand for `.text_type(TextType::Warning)`.
    pub fn warning(self) -> Self {
        self.text_type(TextType::Warning)
    }

    /// Shorthand for `.text_type(TextType::Danger)`.
    pub fn danger(self) -> Self {
        self.text_type(TextType::Danger)
    }

    /// Shorthand for `.text_type(TextType::Info)`.
    pub fn info(self) -> Self {
        self.text_type(TextType::Info)
    }

    /// Sets the text size (`Large` = 16px, `Default` = 14px, `Small` = 12px in Standard density).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Enables single-line ellipsis truncation (`is-truncated`).
    ///
    /// Unless an explicit [`Self::tooltip`] override is provided (including `""` to suppress),
    /// hovering shows the full text only while truncated.
    pub fn truncated(mut self, truncated: bool) -> Self {
        self.truncated = truncated;
        self
    }

    /// Clamps wrapped text to at most `lines` lines with ellipsis (`is-line-clamp`).
    /// Passing `0` clears the clamp and shows every line.
    pub fn line_clamp(mut self, lines: u32) -> Self {
        self.line_clamp = (lines > 0).then_some(lines);
        self
    }

    /// Sets the semantic tag variant (`tag`).
    pub fn tag(mut self, tag: TextTag) -> Self {
        self.tag = tag;
        self
    }

    /// Shorthand for `.tag(TextTag::Bold)`.
    pub fn bold(self) -> Self {
        self.tag(TextTag::Bold)
    }

    /// Shorthand for `.tag(TextTag::Italic)`.
    pub fn italic(self) -> Self {
        self.tag(TextTag::Italic)
    }

    /// Shorthand for `.tag(TextTag::Ins)`.
    pub fn ins(self) -> Self {
        self.tag(TextTag::Ins)
    }

    /// Shorthand for `.tag(TextTag::Del)`.
    pub fn del(self) -> Self {
        self.tag(TextTag::Del)
    }

    /// Shorthand for `.tag(TextTag::Mark)`.
    pub fn mark(self) -> Self {
        self.tag(TextTag::Mark)
    }

    /// Shorthand for `.tag(TextTag::Sub)`.
    pub fn sub(self) -> Self {
        self.tag(TextTag::Sub)
    }

    /// Shorthand for `.tag(TextTag::Sup)`.
    pub fn sup(self) -> Self {
        self.tag(TextTag::Sup)
    }

    /// Shorthand for `.tag(TextTag::Code)`.
    pub fn code(self) -> Self {
        self.tag(TextTag::Code)
    }

    /// Enables or disables read-only text selection and copy (I-beam cursor).
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Sets an explicit hover tooltip (`title`), overriding the automatic overflow tooltip when
    /// truncated or line-clamped. Pass `""` to suppress the automatic overflow tooltip.
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    /// Sets an explicit width in logical points (useful for `truncated` demos).
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets a maximum width in logical points.
    pub fn max_w(mut self, width: f32) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Appends a child element to render inline alongside the text (icons, nested `Text`,
    /// buttons, etc., matching Element Plus `text/mixed.vue`).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child elements to render inline alongside the text.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// Builds the text element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let fg = resolve_text_color(theme, self.text_type, self.tag);
        let style = resolve_text_style(theme, self.size, self.tag);
        let is_mixed = !self.children.is_empty();
        let has_overflow = self.truncated || self.line_clamp.is_some();

        if !is_mixed {
            let mut el = build_text_node(
                &self.content,
                theme,
                fg,
                style,
                self.tag,
                self.truncated,
                self.line_clamp,
                self.selectable,
            );
            if let Some(w) = self.width {
                el = el.w(w);
            }
            if let Some(mw) = self.max_width {
                el = el.max_w(mw);
            }
            if let Some(key) = self.key {
                el = el.key(key);
            }
            el = apply_tooltip(el, self.tooltip.as_deref(), has_overflow, &self.content);
            return el;
        }

        let mut container = row().gap(4.0).center_y().color(fg);
        if self.tag == TextTag::P && !has_overflow {
            container = container.flex_wrap();
        }
        if self.tag == TextTag::Mark {
            container = container
                .fill(theme.warning.light_8)
                .px(3.0)
                .py(1.0)
                .radius(theme.border_radius_small);
        } else if self.tag == TextTag::Code {
            container = container
                .fill(theme.fill_color_light)
                .border(1.0, theme.border_color_lighter)
                .border_layout()
                .px(4.0)
                .py(1.0)
                .radius(theme.border_radius_small);
        }
        if self.truncated {
            container = container.clip_x().shrink().min_w(0.0);
        }
        if let Some(w) = self.width {
            container = container.w(w);
        }
        if let Some(mw) = self.max_width {
            container = container.max_w(mw);
        }
        if let Some(key) = self.key {
            container = container.key(key);
        }
        if !self.content.is_empty() {
            // In mixed mode, Mark/Code surface sits on the outer row so avoid double-boxing the text node.
            let inner_tag = match self.tag {
                TextTag::Mark | TextTag::Code => TextTag::Span,
                other => other,
            };
            let mut inner = build_text_node(
                &self.content,
                theme,
                fg,
                style,
                inner_tag,
                self.truncated,
                self.line_clamp,
                self.selectable,
            );
            if self.tooltip.is_none() && has_overflow {
                inner = inner.help_when_truncated(self.content.clone());
            }
            container = container.child(inner);
        }
        if let Some(tip) = self.tooltip.as_deref().filter(|s| !s.is_empty()) {
            container = container.help(tip.to_owned());
        }
        container.children(self.children)
    }
}

fn resolve_text_color(theme: &ElTheme, text_type: TextType, tag: TextTag) -> Color {
    match text_type {
        TextType::Default => {
            if tag == TextTag::Mark {
                theme.text_color_primary
            } else {
                theme.text_color_regular
            }
        }
        TextType::Primary => theme.primary.base,
        TextType::Success => theme.success.base,
        TextType::Warning => theme.warning.base,
        TextType::Danger => theme.danger.base,
        TextType::Info => theme.info.base,
    }
}

/// Resolves Element Plus `el-text` typography from `$text-font-size` in `common/var.scss`.
///
/// `large` maps to `font-size-medium` (`16px`), `default` to `font-size-base` (`14px`),
/// and `small` to `font-size-extra-small` (`12px`) in Standard density.
fn resolve_text_style(theme: &ElTheme, size: Option<ComponentSize>, tag: TextTag) -> TextStyle {
    let mut style = match size {
        Some(ComponentSize::Large) => theme.font_md(),
        Some(ComponentSize::Default) => theme.font_base(),
        Some(ComponentSize::Small) => theme.font_extra_small(),
        None => match tag {
            TextTag::Small => theme.font_extra_small(),
            TextTag::Sub | TextTag::Sup => {
                let sz = (theme.font_size_base * 0.78).round().max(10.0);
                TextStyle::new(sz, 400.0).lh(theme.line_height_sm)
            }
            _ => theme.font_base(),
        },
    };
    match tag {
        TextTag::Bold => {
            style.weight = theme.font_weight_bold;
        }
        TextTag::Italic => {
            style = style.italic();
        }
        TextTag::Code => {
            let sz = (style.size - 1.0).max(11.0);
            style = TextStyle::new(sz, style.weight)
                .lh(style.line_height)
                .family(Family::SystemMono);
        }
        _ => {}
    }
    style
}

#[allow(clippy::too_many_arguments)]
fn build_text_node(
    content: &str,
    theme: &ElTheme,
    fg: Color,
    style: TextStyle,
    tag: TextTag,
    truncated: bool,
    line_clamp: Option<u32>,
    selectable: bool,
) -> El {
    let mut el = text(content.to_owned()).font(style).color(fg);
    let len = content.len();
    if len > 0 {
        el = match tag {
            TextTag::Ins => el.text_decoration(TextDecoration::underline(0..len)),
            TextTag::Del => el.text_decoration(TextDecoration::strikethrough(0..len)),
            TextTag::Mark => el.span_box(
                0..len,
                SpanBox::new()
                    .bg(theme.warning.light_8)
                    .pad_x(3.0, 3.0)
                    .pad_y(1.0, 1.0)
                    .radius(theme.border_radius_small),
            ),
            TextTag::Code => el.span_box(
                0..len,
                SpanBox::new()
                    .bg(theme.fill_color_light)
                    .pad_x(4.0, 4.0)
                    .pad_y(1.0, 1.0)
                    .radius(theme.border_radius_small)
                    .border(theme.border_color_lighter, 1.0),
            ),
            TextTag::Sub => el.span_baseline_offset(0..len, -(style.size * 0.25).round().max(2.0)),
            TextTag::Sup => el.span_baseline_offset(0..len, (style.size * 0.35).round().max(3.0)),
            _ => el,
        };
    }

    if truncated {
        el = el.truncate();
    } else if let Some(lines) = line_clamp {
        el = el.max_lines(lines as usize).shrink().min_w(0.0);
    } else if tag == TextTag::P {
        el = el.wrap();
    }

    if selectable {
        el = el.selectable(true);
    }
    el
}

fn apply_tooltip(el: El, explicit: Option<&str>, has_overflow: bool, content: &str) -> El {
    match explicit {
        Some("") => el,
        Some(tip) => el.help(tip.to_owned()),
        None if has_overflow && !content.is_empty() => el.help_when_truncated(content.to_owned()),
        None => el,
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, Env, Runtime, el};

    use super::*;
    use ep_tokens::types::to_hex;

    #[test]
    fn text_colors_match_element_plus_2_14_10_light_and_dark() {
        let light = ElTheme::light();
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Default, TextTag::Span)), "#606266");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Default, TextTag::Mark)), "#303133");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Primary, TextTag::Span)), "#409EFF");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Success, TextTag::Span)), "#67C23A");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Warning, TextTag::Span)), "#E6A23C");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Danger, TextTag::Span)), "#F56C6C");
        assert_eq!(to_hex(resolve_text_color(&light, TextType::Info, TextTag::Span)), "#909399");

        let dark = ElTheme::dark();
        assert_eq!(
            resolve_text_color(&dark, TextType::Default, TextTag::Span),
            dark.text_color_regular
        );
        assert_eq!(
            resolve_text_color(&dark, TextType::Default, TextTag::Mark),
            dark.text_color_primary
        );
        assert_eq!(to_hex(resolve_text_color(&dark, TextType::Primary, TextTag::Span)), "#409EFF");
        assert_eq!(to_hex(resolve_text_color(&dark, TextType::Danger, TextTag::Span)), "#F56C6C");
    }

    #[test]
    fn text_sizes_match_element_plus_var_scss_and_tags() {
        let light = ElTheme::light();
        assert_eq!(resolve_text_style(&light, Some(ComponentSize::Large), TextTag::Span).size, 16.0);
        assert_eq!(
            resolve_text_style(&light, Some(ComponentSize::Default), TextTag::Span).size,
            14.0
        );
        assert_eq!(resolve_text_style(&light, None, TextTag::Span).size, 14.0);
        assert_eq!(resolve_text_style(&light, Some(ComponentSize::Small), TextTag::Span).size, 12.0);
        assert_eq!(resolve_text_style(&light, None, TextTag::Small).size, 12.0);
        assert!(resolve_text_style(&light, None, TextTag::Sub).size < 14.0);
        assert!(resolve_text_style(&light, None, TextTag::Sup).size < 14.0);
        assert_eq!(resolve_text_style(&light, Some(ComponentSize::Small), TextTag::Sub).size, 12.0);

        let bold = resolve_text_style(&light, None, TextTag::Bold);
        assert_eq!(bold.weight, light.font_weight_bold);
        assert!(resolve_text_style(&light, None, TextTag::Italic).italic);
        let code = resolve_text_style(&light, None, TextTag::Code);
        assert_eq!(code.family, Family::SystemMono);
        assert_eq!(code.size, 13.0);

        let ide = ElTheme::ide_dense();
        assert_eq!(resolve_text_style(&ide, None, TextTag::Span).size, ide.font_size_base);
        assert_eq!(
            resolve_text_style(&ide, Some(ComponentSize::Large), TextTag::Span).size,
            ide.font_size_medium
        );
    }

    #[test]
    fn text_tags_truncated_line_clamp_selectable_and_mixed_build_cleanly() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            row()
                .size(800.0, 200.0)
                .gap(8.0)
                .child(Text::new("span").key("t-span").build(&cx))
                .child(Text::new("paragraph").tag(TextTag::P).w(120.0).key("t-p").build(&cx))
                .child(Text::new("bold").bold().key("t-b").build(&cx))
                .child(Text::new("italic").italic().key("t-i").build(&cx))
                .child(Text::new("sub").sub().key("t-sub").build(&cx))
                .child(Text::new("sup").sup().key("t-sup").build(&cx))
                .child(Text::new("small").tag(TextTag::Small).key("t-small").build(&cx))
                .child(Text::new("ins").ins().key("t-ins").build(&cx))
                .child(Text::new("del").del().key("t-del").build(&cx))
                .child(Text::new("mark").mark().key("t-mark").build(&cx))
                .child(Text::new("code").code().selectable(true).key("t-code").build(&cx))
                .child(
                    Text::new("Very long text truncated to fit container")
                        .w(100.0)
                        .truncated(true)
                        .key("t-trunc")
                        .build(&cx),
                )
                .child(
                    Text::new("Line one two three four five six seven eight nine")
                        .w(100.0)
                        .line_clamp(2)
                        .key("t-clamp")
                        .build(&cx),
                )
                .child(
                    Text::new("Mixed")
                        .primary()
                        .child(el().size(12.0, 12.0).key("t-mixed-icon"))
                        .key("t-mixed")
                        .build(&cx),
                )
        }

        let mut rt = Runtime::new(St, view, (800.0, 200.0), Env::new(true, 1.0));
        rt.frame(0.0);
        assert!(rt.duplicate_keys().is_empty());
        let els = rt.elements();
        for k in [
            "t-span",
            "t-p",
            "t-b",
            "t-i",
            "t-sub",
            "t-sup",
            "t-small",
            "t-ins",
            "t-del",
            "t-mark",
            "t-code",
            "t-trunc",
            "t-clamp",
            "t-mixed",
            "t-mixed-icon",
        ] {
            assert!(
                els.iter().any(|e| e.key.as_deref() == Some(k)),
                "missing element with key {k}"
            );
        }
        let trunc_rect = els.iter().find(|e| e.key.as_deref() == Some("t-trunc")).unwrap().rect;
        assert!(trunc_rect[2] <= 100.5, "truncated text exceeded width: {}", trunc_rect[2]);
    }

    #[test]
    fn text_tooltip_override_and_line_clamp_zero() {
        struct St;
        fn view(_: &St, _: &mut Cx<St>) -> El {
            let cx = UiCtx::standalone(&ElTheme::light());
            row()
                .size(600.0, 80.0)
                .child(
                    Text::new("overflowing long text")
                        .w(20.0)
                        .truncated(true)
                        .key("auto")
                        .build(&cx),
                )
                .child(
                    Text::new("overflowing long text")
                        .w(20.0)
                        .truncated(true)
                        .tooltip("")
                        .key("suppressed")
                        .build(&cx),
                )
                .child(Text::new("overflow").tooltip("Custom tip").key("custom").build(&cx))
                .child(Text::new("plain").line_clamp(0).key("unclamped").build(&cx))
        }

        let mut rt = Runtime::new(St, view, (600.0, 80.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let els = rt.elements();
        let help_of = |k: &str| {
            els.iter()
                .find(|e| e.key.as_deref() == Some(k))
                .and_then(|e| e.help.as_deref())
        };
        assert_eq!(help_of("auto"), Some("overflowing long text"));
        assert_eq!(help_of("suppressed"), None);
        assert_eq!(help_of("custom"), Some("Custom tip"));
        assert_eq!(help_of("unclamped"), None);
    }
}
