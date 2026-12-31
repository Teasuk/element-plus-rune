//! Element Plus `2.14.10` `Tag` and `CheckTag` (`Data`).
//!
//! Mirrors `.ref/element-plus/packages/components/{tag,check-tag}/` and
//! `.ref/element-plus/packages/theme-chalk/src/{tag,check-tag}.scss`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::{
    Anim, Color, Cursor, Curve, Easing, El, StateAccess, TextStyle, Transition, Tx, TxHandler, el,
    row,
};

use ep_primitives::context::UiCtx;
use ep_primitives::primitives::{CloseIconButton, Slot};
use ep_tokens::theme::{ElColorRamp, ElTheme};
use ep_tokens::types::ComponentSize;

const TAG_BORDER_WIDTH: f32 = 1.0;
const TAG_TRANSITION_DURATION: f32 = 0.15;

// Element Plus `common/var.scss` `$tag-height`, `$tag-padding`, `$tag-icon-size`,
// and `tag.scss` `$tag-icon-span-gap`.
const TAG_HEIGHT_LARGE: f32 = 32.0;
const TAG_HEIGHT_DEFAULT: f32 = 24.0;
const TAG_HEIGHT_SMALL: f32 = 20.0;

const TAG_PAD_LARGE: f32 = 12.0;
const TAG_PAD_DEFAULT: f32 = 10.0;
const TAG_PAD_SMALL: f32 = 8.0;

const TAG_ICON_BOX_LARGE: f32 = 16.0;
const TAG_ICON_BOX_DEFAULT: f32 = 14.0;
const TAG_ICON_BOX_SMALL: f32 = 12.0;

const TAG_ICON_SPAN_GAP_LARGE: f32 = 8.0;
const TAG_ICON_SPAN_GAP_DEFAULT: f32 = 6.0;
const TAG_ICON_SPAN_GAP_SMALL: f32 = 4.0;

// Element Plus `check-tag.scss`: `padding: 7px 15px; font-size: 14px; line-height: 14px;`.
const CHECK_TAG_PAD_X: f32 = 15.0;
const CHECK_TAG_PAD_Y: f32 = 7.0;
const CHECK_TAG_FONT_WEIGHT: f32 = 700.0;

/// Private wrappers preventing `TypeId` collisions inside [`ep_primitives::store::WidgetStore`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TagVisible(bool);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CheckTagChecked(bool);

/// State-erased callback invoked when a [`CheckTag`] toggles.
pub type CheckTagChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Semantic tag color type matching Element Plus `TagProps['type']` / `CheckTagProps['type']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TagType {
    #[default]
    Primary,
    Success,
    Info,
    Warning,
    Danger,
}

impl TagType {
    /// Canonical Element Plus type keyword.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Danger => "danger",
        }
    }

    /// Resolves the matching [`ElColorRamp`] from `theme`.
    pub const fn ramp(self, theme: &ElTheme) -> ElColorRamp {
        match self {
            Self::Primary => theme.primary,
            Self::Success => theme.success,
            Self::Info => theme.info,
            Self::Warning => theme.warning,
            Self::Danger => theme.error,
        }
    }
}

/// Visual theme variant matching Element Plus `TagProps['effect']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TagEffect {
    Dark,
    #[default]
    Light,
    Plain,
}

impl TagEffect {
    /// Canonical Element Plus effect keyword.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::Plain => "plain",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct TagMetrics {
    height: f32,
    pad_left: f32,
    pad_right: f32,
    close_box: f32,
    close_icon: f32,
    close_gap: f32,
}

fn tag_metrics(size: ComponentSize, closable: bool) -> TagMetrics {
    let (height, pad, close_box, close_gap, close_icon) = match size {
        ComponentSize::Large => (
            TAG_HEIGHT_LARGE,
            TAG_PAD_LARGE,
            TAG_ICON_BOX_LARGE,
            TAG_ICON_SPAN_GAP_LARGE,
            TAG_ICON_BOX_LARGE - 2.0,
        ),
        ComponentSize::Default => (
            TAG_HEIGHT_DEFAULT,
            TAG_PAD_DEFAULT,
            TAG_ICON_BOX_DEFAULT,
            TAG_ICON_SPAN_GAP_DEFAULT,
            TAG_ICON_BOX_DEFAULT - 2.0,
        ),
        ComponentSize::Small => (
            TAG_HEIGHT_SMALL,
            TAG_PAD_SMALL,
            TAG_ICON_BOX_SMALL,
            TAG_ICON_SPAN_GAP_SMALL,
            // Element Plus `.el-tag--small .el-icon-close { transform: scale(0.8); }`.
            (TAG_ICON_BOX_SMALL - 2.0) * 0.8,
        ),
    };
    let pad_left = (pad - TAG_BORDER_WIDTH).max(0.0);
    let pad_right = if closable {
        (close_gap - TAG_BORDER_WIDTH).max(0.0)
    } else {
        pad_left
    };
    TagMetrics {
        height,
        pad_left,
        pad_right,
        close_box,
        close_icon,
        close_gap,
    }
}

#[derive(Clone, Copy, Debug)]
struct TagColors {
    bg: Color,
    fg: Color,
    border: Color,
    close_hover_bg: Color,
    close_hover_fg: Color,
}

fn resolve_tag_colors(
    theme: &ElTheme,
    ty: TagType,
    effect: TagEffect,
    hit: bool,
    custom_color: Option<Color>,
) -> TagColors {
    let ramp = ty.ramp(theme);
    let (default_bg, default_border, fg, close_hover_bg) = match effect {
        TagEffect::Light => (ramp.light_9, ramp.light_8, ramp.base, ramp.base),
        TagEffect::Dark => (ramp.base, ramp.base, theme.color_white, ramp.light_3),
        TagEffect::Plain => (
            theme.fill_color_blank,
            ramp.light_5,
            ramp.base,
            ramp.base,
        ),
    };
    TagColors {
        bg: custom_color.unwrap_or(default_bg),
        fg,
        border: if hit { ramp.base } else { default_border },
        close_hover_bg,
        close_hover_fg: theme.color_white,
    }
}

#[derive(Clone, Copy, Debug)]
struct CheckTagColors {
    bg: Color,
    fg: Color,
    hover_bg: Color,
}

fn resolve_check_tag_colors(
    theme: &ElTheme,
    ty: TagType,
    checked: bool,
    disabled: bool,
) -> CheckTagColors {
    let ramp = ty.ramp(theme);
    if checked {
        let fg = if disabled {
            theme.text_color_disabled
        } else {
            ramp.base
        };
        let hover_bg = if disabled { ramp.light_8 } else { ramp.light_7 };
        CheckTagColors {
            bg: ramp.light_8,
            fg,
            hover_bg,
        }
    } else if disabled {
        // Matches `check-tag.scss`: `primary` disabled unchecked falls back to `info-light-9`.
        let bg = if ty == TagType::Primary {
            theme.info.light_9
        } else {
            ramp.light_9
        };
        CheckTagColors {
            bg,
            fg: theme.text_color_disabled,
            hover_bg: bg,
        }
    } else {
        CheckTagColors {
            bg: theme.info.light_9,
            fg: theme.info.base,
            hover_bg: theme.info.light_7,
        }
    }
}

fn resolve_tag_store_key(
    explicit_key: Option<&str>,
    ty: TagType,
    effect: TagEffect,
    content: &Slot,
) -> String {
    if let Some(k) = explicit_key {
        return format!("el-tag/{k}");
    }
    let mut h = DefaultHasher::new();
    ty.hash(&mut h);
    effect.hash(&mut h);
    content.search_text().hash(&mut h);
    format!("el-tag/h-{:016x}", h.finish())
}

fn resolve_check_tag_store_key(
    explicit_key: Option<&str>,
    ty: TagType,
    content: &Slot,
) -> String {
    if let Some(k) = explicit_key {
        return format!("el-check-tag/{k}");
    }
    let mut h = DefaultHasher::new();
    ty.hash(&mut h);
    content.search_text().hash(&mut h);
    format!("el-check-tag/h-{:016x}", h.finish())
}

/// Element Plus `2.14.10` `Tag` builder (`<el-tag>`).
pub struct Tag {
    key: Option<String>,
    content: Slot,
    tag_type: TagType,
    effect: TagEffect,
    size: ComponentSize,
    closable: bool,
    disable_transitions: bool,
    hit: bool,
    round: bool,
    color: Option<Color>,
    visible: Option<bool>,
    close_label: Option<String>,
    close_handlers: Vec<TxHandler>,
    click_handlers: Vec<TxHandler>,
}

impl Tag {
    /// Creates a [`Tag`] with the given text or custom [`Slot`] content.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            key: None,
            content: content.into(),
            tag_type: TagType::Primary,
            effect: TagEffect::Light,
            size: ComponentSize::Default,
            closable: false,
            disable_transitions: false,
            hit: false,
            round: false,
            color: None,
            visible: None,
            close_label: None,
            close_handlers: Vec::new(),
            click_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`TagType`].
    pub fn tag_type(mut self, ty: TagType) -> Self {
        self.tag_type = ty;
        self
    }

    /// Shorthand for [`TagType::Primary`].
    pub fn primary(mut self) -> Self {
        self.tag_type = TagType::Primary;
        self
    }

    /// Shorthand for [`TagType::Success`].
    pub fn success(mut self) -> Self {
        self.tag_type = TagType::Success;
        self
    }

    /// Shorthand for [`TagType::Info`].
    pub fn info(mut self) -> Self {
        self.tag_type = TagType::Info;
        self
    }

    /// Shorthand for [`TagType::Warning`].
    pub fn warning(mut self) -> Self {
        self.tag_type = TagType::Warning;
        self
    }

    /// Shorthand for [`TagType::Danger`].
    pub fn danger(mut self) -> Self {
        self.tag_type = TagType::Danger;
        self
    }

    /// Sets the visual [`TagEffect`] (`Dark`, `Light`, or `Plain`).
    pub fn effect(mut self, effect: TagEffect) -> Self {
        self.effect = effect;
        self
    }

    /// Sets the [`ComponentSize`] (`Large` 32px, `Default` 24px, `Small` 20px).
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = size;
        self
    }

    /// Controls whether the close button is rendered.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Disables hover/visibility transitions when `true`.
    pub fn disable_transitions(mut self, disable: bool) -> Self {
        self.disable_transitions = disable;
        self
    }

    /// Applies a highlighted semantic border (`is-hit`).
    pub fn hit(mut self, hit: bool) -> Self {
        self.hit = hit;
        self
    }

    /// Uses pill-rounded corners (`is-round`).
    pub fn round(mut self, round: bool) -> Self {
        self.round = round;
        self
    }

    /// Overrides the background color directly (matching Element Plus `color` prop).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Controls tag visibility explicitly; when omitted, closing hides the tag via `cx.store()`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    /// Overrides the close button accessible label (defaults lazily to `cx.locale().tag.close`).
    pub fn close_label(mut self, label: impl Into<String>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Registers a typed state mutation handler invoked when the close button is pressed.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler invoked when the close button is pressed.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler invoked when the close button is pressed.
    pub fn on_close_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.close_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the close button is pressed.
    pub fn on_close_handler(mut self, handler: TxHandler) -> Self {
        self.close_handlers.push(handler);
        self
    }

    /// Registers a typed state mutation handler invoked when the tag body is clicked.
    pub fn on_click<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.click_handlers
            .push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Registers a typed state + transaction handler invoked when the tag body is clicked.
    pub fn on_click_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.click_handlers.push(TxHandler::new(f));
        self
    }

    /// Registers a state-erased handler invoked when the tag body is clicked.
    pub fn on_click_any(mut self, f: impl Fn(&mut Tx) + 'static) -> Self {
        self.click_handlers.push(TxHandler::any(f));
        self
    }

    /// Registers a pre-built type-erased [`TxHandler`] invoked when the tag body is clicked.
    pub fn on_click_handler(mut self, handler: TxHandler) -> Self {
        self.click_handlers.push(handler);
        self
    }

    /// Builds the tag element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let controlled = self.visible.is_some();
        let controlled_state = self.visible.map(TagVisible);
        let store_key = resolve_tag_store_key(
            self.key.as_deref(),
            self.tag_type,
            self.effect,
            &self.content,
        );
        // Touch `WidgetStore` every frame so mounted uncontrolled closed tags survive epoch GC.
        let visible = cx
            .store()
            .resolve_state(cx.scope(), &store_key, controlled_state.as_ref(), || {
                TagVisible(true)
            })
            .0;

        if !visible {
            let mut hidden = el()
                .w(0.0)
                .h(0.0)
                .clip_soft(0.0)
                .opacity(0.0)
                .frame_motion(Anim::INSTANT)
                .opacity_motion(Anim::INSTANT)
                .transition(Transition::none())
                .inert()
                .a11y_hidden();
            if let Some(k) = self.key {
                hidden = hidden.key(k);
            }
            return hidden;
        }

        let metrics = tag_metrics(self.size, self.closable);
        let colors = resolve_tag_colors(theme, self.tag_type, self.effect, self.hit, self.color);
        let radius = if self.round {
            metrics.height * 0.5
        } else {
            theme.border_radius_base
        };
        let font = TextStyle::new(theme.font_size_extra_small, 400.0)
            .lh(theme.font_size_extra_small);

        let mut tag = row()
            .w_fit()
            .h(metrics.height)
            .pl(metrics.pad_left)
            .pr(metrics.pad_right)
            .center_y()
            .justify_center()
            .radius(radius)
            .fill(colors.bg)
            .border(TAG_BORDER_WIDTH, colors.border)
            .border_layout()
            .color(colors.fg)
            .child(
                self.content
                    .render_styled(cx, font, colors.fg),
            );

        if let Some(ref k) = self.key {
            tag = tag.key(k.clone());
        }

        if self.disable_transitions || !theme.motion {
            tag = tag.transition(Transition::none());
        }

        if !self.click_handlers.is_empty() {
            let handlers = self.click_handlers;
            tag = tag
                .role("button")
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
        }

        if self.closable {
            let close_label = self
                .close_label
                .unwrap_or_else(|| cx.locale().tag.close.clone());
            let close_key = self.key.as_ref().map(|k| format!("{k}/close"));
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let handlers = self.close_handlers;
            let on_close = TxHandler::from_erased(move |mut s, tx| {
                if !controlled {
                    store.set(&scope, &store_key, TagVisible(false));
                }
                for h in &handlers {
                    h.call(s.reborrow(), tx);
                }
            });

            let close_btn = CloseIconButton::new()
                .key_opt(close_key)
                .label(close_label)
                .size(metrics.close_box)
                .icon_size(metrics.close_icon)
                .radius(metrics.close_box * 0.5)
                .icon_color(colors.fg)
                .hover_icon_color(colors.close_hover_fg)
                .hover_fill(colors.close_hover_bg)
                .on_press(on_close)
                .build(cx);

            tag = tag.child(
                el().pl(metrics.close_gap)
                    .shrink_by(0.0)
                    .center()
                    .child(close_btn),
            );
        }

        tag
    }
}

/// Element Plus `2.14.10` `CheckTag` builder (`<el-check-tag>`).
pub struct CheckTag {
    key: Option<String>,
    content: Slot,
    tag_type: TagType,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    change_handlers: Vec<CheckTagChangeFn>,
}

impl CheckTag {
    /// Creates a [`CheckTag`] with the given text or custom [`Slot`] content.
    pub fn new(content: impl Into<Slot>) -> Self {
        Self {
            key: None,
            content: content.into(),
            tag_type: TagType::Primary,
            checked: None,
            default_checked: false,
            disabled: false,
            change_handlers: Vec::new(),
        }
    }

    /// Sets the stable element key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the semantic [`TagType`].
    pub fn tag_type(mut self, ty: TagType) -> Self {
        self.tag_type = ty;
        self
    }

    /// Shorthand for [`TagType::Primary`].
    pub fn primary(mut self) -> Self {
        self.tag_type = TagType::Primary;
        self
    }

    /// Shorthand for [`TagType::Success`].
    pub fn success(mut self) -> Self {
        self.tag_type = TagType::Success;
        self
    }

    /// Shorthand for [`TagType::Info`].
    pub fn info(mut self) -> Self {
        self.tag_type = TagType::Info;
        self
    }

    /// Shorthand for [`TagType::Warning`].
    pub fn warning(mut self) -> Self {
        self.tag_type = TagType::Warning;
        self
    }

    /// Shorthand for [`TagType::Danger`].
    pub fn danger(mut self) -> Self {
        self.tag_type = TagType::Danger;
        self
    }

    /// Controls checked state explicitly (when omitted, toggles inside `cx.store()`).
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Sets the initial checked value when running uncontrolled in `cx.store()`.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Disables toggling and applies disabled tokens (`is-disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Registers a typed callback receiving the next checked boolean state.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.change_handlers
            .push(Rc::new(move |s, next, _| f(s.downcast::<S>(), next)));
        self
    }

    /// Registers a typed callback receiving the next checked boolean state and `&mut Tx`.
    pub fn on_change_tx<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.change_handlers
            .push(Rc::new(move |s, next, tx| f(s.downcast::<S>(), next, tx)));
        self
    }

    /// Registers a state-erased callback receiving the next checked boolean state.
    pub fn on_change_any(mut self, f: impl Fn(bool, &mut Tx) + 'static) -> Self {
        self.change_handlers
            .push(Rc::new(move |_, next, tx| f(next, tx)));
        self
    }

    /// Registers a pre-built state-erased [`CheckTagChangeFn`].
    pub fn on_change_handler(mut self, handler: CheckTagChangeFn) -> Self {
        self.change_handlers.push(handler);
        self
    }

    /// Builds the checkable tag element using the active [`UiCtx`].
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let controlled = self.checked.is_some();
        let controlled_state = self.checked.map(CheckTagChecked);
        let default_checked = self.default_checked;
        let store_key = resolve_check_tag_store_key(
            self.key.as_deref(),
            self.tag_type,
            &self.content,
        );
        let checked = cx
            .store()
            .resolve_state(cx.scope(), &store_key, controlled_state.as_ref(), || {
                CheckTagChecked(default_checked)
            })
            .0;

        let colors = resolve_check_tag_colors(theme, self.tag_type, checked, self.disabled);
        let font = TextStyle::new(theme.font_size_base, CHECK_TAG_FONT_WEIGHT)
            .lh(theme.font_size_base);

        let mut node = row()
            .w_fit()
            .role("checkbox")
            .checked(checked)
            .px(CHECK_TAG_PAD_X)
            .py(CHECK_TAG_PAD_Y)
            .center_y()
            .justify_center()
            .radius(theme.border_radius_base)
            .fill(colors.bg)
            .color(colors.fg)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(self.content.render_styled(cx, font, colors.fg));

        if let Some(label) = self.content.search_text() {
            node = node.label(label.to_owned());
        }
        if let Some(k) = self.key {
            node = node.key(k);
        }

        if self.disabled {
            node = node.aria_disabled(true).cursor(Cursor::NotAllowed);
        } else {
            let hover_anim: Anim = if theme.motion {
                Curve::tween(TAG_TRANSITION_DURATION, Easing::EASE_IN_OUT).into()
            } else {
                Anim::INSTANT
            };
            let store = cx.store().clone();
            let scope = cx.scope().to_owned();
            let handlers = self.change_handlers;
            node = node
                .cursor(Cursor::Pointer)
                .hover_fill(colors.hover_bg)
                .hover_motion(hover_anim, hover_anim)
                .on_press(TxHandler::from_erased(move |mut s, tx| {
                    let next = !checked;
                    if !controlled {
                        store.set(&scope, &store_key, CheckTagChecked(next));
                    }
                    for h in &handlers {
                        h(s.reborrow(), next, tx);
                    }
                }));
        }

        node
    }
}

#[cfg(test)]
mod tests {
    use rune::row;

    use super::*;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;
    use ep_tokens::types::{hex, to_hex};

    #[test]
    fn tag_color_matrix_matches_theme_chalk_light_and_dark() {
        for theme in [ElTheme::light(), ElTheme::dark()] {
            for ty in [
                TagType::Primary,
                TagType::Success,
                TagType::Info,
                TagType::Warning,
                TagType::Danger,
            ] {
                let ramp = ty.ramp(&theme);
                let light = resolve_tag_colors(&theme, ty, TagEffect::Light, false, None);
                assert_eq!(to_hex(light.bg), to_hex(ramp.light_9));
                assert_eq!(to_hex(light.border), to_hex(ramp.light_8));
                assert_eq!(to_hex(light.fg), to_hex(ramp.base));

                let dark = resolve_tag_colors(&theme, ty, TagEffect::Dark, false, None);
                assert_eq!(to_hex(dark.bg), to_hex(ramp.base));
                assert_eq!(to_hex(dark.border), to_hex(ramp.base));
                assert_eq!(to_hex(dark.fg), to_hex(theme.color_white));

                let plain = resolve_tag_colors(&theme, ty, TagEffect::Plain, false, None);
                assert_eq!(to_hex(plain.bg), to_hex(theme.fill_color_blank));
                assert_eq!(to_hex(plain.border), to_hex(ramp.light_5));
                assert_eq!(to_hex(plain.fg), to_hex(ramp.base));

                let hit = resolve_tag_colors(&theme, ty, TagEffect::Light, true, None);
                assert_eq!(to_hex(hit.border), to_hex(ramp.base));

                let custom = hex(0x626AEF);
                let custom_c = resolve_tag_colors(&theme, ty, TagEffect::Light, false, Some(custom));
                assert_eq!(to_hex(custom_c.bg), "#626AEF");
            }
        }
    }

    #[test]
    fn tag_sizes_match_official_heights_and_stay_idle() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                row()
                    .padding(12.0)
                    .gap(8.0)
                    .child(
                        Tag::new("Large")
                            .key("tag-lg")
                            .size(ComponentSize::Large)
                            .round(true)
                            .build(cx),
                    )
                    .child(Tag::new("Default").key("tag-md").build(cx))
                    .child(
                        Tag::new("Small")
                            .key("tag-sm")
                            .size(ComponentSize::Small)
                            .hit(true)
                            .build(cx),
                    )
            },
            (360.0, 100.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let lg = h.presented("tag-lg").expect("large tag").0;
        let md = h.presented("tag-md").expect("default tag").0;
        let sm = h.presented("tag-sm").expect("small tag").0;
        assert!((lg[3] - 32.0).abs() < 0.5, "large height {}", lg[3]);
        assert!((md[3] - 24.0).abs() < 0.5, "default height {}", md[3]);
        assert!((sm[3] - 20.0).abs() < 0.5, "small height {}", sm[3]);

        let hit_el = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-sm"))
            .expect("small hit tag");
        assert_eq!(hit_el.border_color, Some(ElTheme::light().primary.base));

        h.pump_until_idle(1.0 / 60.0, 30);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn tag_closable_uncontrolled_locale_and_stops_click_bubble() {
        #[derive(Default)]
        struct St {
            clicks: usize,
            closes: usize,
        }

        let mut h = RuneTestHarness::with_config(
            St::default(),
            |_, cx| {
                row().padding(12.0).child(
                    Tag::new("Removable")
                        .key("tag-rem")
                        .closable(true)
                        .disable_transitions(true)
                        .on_click(|st: &mut St| st.clicks += 1)
                        .on_close(|st: &mut St| st.closes += 1)
                        .build(cx),
                )
            },
            (280.0, 100.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        let en_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-rem/close"))
            .and_then(|e| e.label);
        assert_eq!(en_label.as_deref(), Some("Close this tag"));

        h.set_locale(ElLocale::zh_cn());
        let zh_label = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-rem/close"))
            .and_then(|e| e.label);
        assert_eq!(zh_label.as_deref(), Some("关闭此标签"));

        h.click_key("tag-rem/close");
        assert_eq!(h.state().closes, 1);
        assert_eq!(h.state().clicks, 0, "close click must not bubble to tag");
        h.assert_no_sticky_mouse_focus();

        h.pump_until_idle(1.0 / 60.0, 60);
        let collapsed = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-rem"))
            .expect("collapsed tag node");
        assert!(collapsed.rect[3] < 0.5);
        assert_eq!(collapsed.opacity, 0.0);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());

        h.pump_grace_epochs(1.0 / 60.0);
        let still_hidden = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("tag-rem"))
            .expect("closed tag persists across GC grace epochs");
        assert_eq!(still_hidden.opacity, 0.0);
    }

    #[test]
    fn check_tag_uncontrolled_toggle_disabled_and_zero_fps_idle() {
        #[derive(Default)]
        struct St {
            last: Option<bool>,
            changes: usize,
        }

        let mut h = RuneTestHarness::new(
            St::default(),
            |_, cx| {
                row()
                    .padding(12.0)
                    .gap(8.0)
                    .child(
                        CheckTag::new("Toggle")
                            .key("ct-toggle")
                            .success()
                            .on_change(|st: &mut St, next| {
                                st.last = Some(next);
                                st.changes += 1;
                            })
                            .build(cx),
                    )
                    .child(
                        CheckTag::new("Preset")
                            .key("ct-preset")
                            .primary()
                            .default_checked(true)
                            .build(cx),
                    )
                    .child(
                        CheckTag::new("Locked")
                            .key("ct-disabled")
                            .danger()
                            .default_checked(true)
                            .disabled(true)
                            .on_change(|st: &mut St, _| st.changes += 100)
                            .build(cx),
                    )
            },
            (360.0, 100.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        h.click_key("ct-toggle");
        assert_eq!(h.state().last, Some(true));
        assert_eq!(h.state().changes, 1);
        h.assert_no_sticky_mouse_focus();

        h.click_key("ct-toggle");
        assert_eq!(h.state().last, Some(false));
        assert_eq!(h.state().changes, 2);

        h.click_key("ct-disabled");
        assert_eq!(h.state().changes, 2, "disabled CheckTag must ignore clicks");

        let theme = ElTheme::light();
        let dis_primary = resolve_check_tag_colors(&theme, TagType::Primary, false, true);
        assert_eq!(to_hex(dis_primary.bg), to_hex(theme.info.light_9));
        let dis_success = resolve_check_tag_colors(&theme, TagType::Success, false, true);
        assert_eq!(to_hex(dis_success.bg), to_hex(theme.success.light_9));

        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }
}
