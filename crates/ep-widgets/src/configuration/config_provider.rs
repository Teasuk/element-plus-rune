//! Element Plus `2.14.10` `ConfigProvider` widget wrapper (`Configuration`).
//!
//! Provides scoped subtree overrides for theme mode, primary color, component size,
//! density profile, locale, motion preference, and registered [`CustomToken`] extensions
//! via [`UiCtx::with_theme`] and [`UiCtx::with_locale`].

use rune::{Color, El, el};

use ep_primitives::context::UiCtx;
use ep_tokens::locale::ElLocale;
use ep_tokens::theme::{
    ButtonConfig, CardConfig, ComponentConfig, ConfigProvider as ThemeConfigProvider, CustomToken,
    DensityProfile, DialogConfig, ElTheme, EmptyValuesConfig, LinkConfig, MessageConfig,
    TableConfig,
};
use ep_tokens::types::ComponentSize;

type TokenRegistrar = fn(ThemeConfigProvider) -> ThemeConfigProvider;
type ChildBuilder = Box<dyn FnOnce(&UiCtx) -> El>;

/// Scoped Element Plus configuration wrapper (`<el-config-provider>`).
pub struct ConfigProvider {
    base_theme: Option<ElTheme>,
    dark: Option<bool>,
    primary: Option<Color>,
    success: Option<Color>,
    warning: Option<Color>,
    danger: Option<Color>,
    info: Option<Color>,
    size: Option<ComponentSize>,
    density: Option<DensityProfile>,
    locale: Option<ElLocale>,
    motion: Option<bool>,
    border_radius: Option<f32>,
    font_size: Option<f32>,
    component_config: ComponentConfig,
    token_registrars: Vec<TokenRegistrar>,
    child: Option<ChildBuilder>,
}

impl Default for ConfigProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl ConfigProvider {
    /// Creates an empty [`ConfigProvider`] that inherits everything from its parent [`UiCtx`].
    pub fn new() -> Self {
        Self {
            base_theme: None,
            dark: None,
            primary: None,
            success: None,
            warning: None,
            danger: None,
            info: None,
            size: None,
            density: None,
            locale: None,
            motion: None,
            border_radius: None,
            font_size: None,
            component_config: ComponentConfig::new(),
            token_registrars: Vec::new(),
            child: None,
        }
    }

    /// Replaces the inherited base [`ElTheme`] for this subtree.
    pub fn theme(mut self, theme: ElTheme) -> Self {
        self.base_theme = Some(theme);
        self
    }

    /// Overrides dark/light mode for this subtree.
    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    /// Overrides the semantic `primary` seed color for this subtree.
    pub fn primary(mut self, color: Color) -> Self {
        self.primary = Some(color);
        self
    }

    /// Overrides the semantic `success` seed color for this subtree.
    pub fn success(mut self, color: Color) -> Self {
        self.success = Some(color);
        self
    }

    /// Overrides the semantic `warning` seed color for this subtree.
    pub fn warning(mut self, color: Color) -> Self {
        self.warning = Some(color);
        self
    }

    /// Overrides the semantic `danger` seed color for this subtree.
    pub fn danger(mut self, color: Color) -> Self {
        self.danger = Some(color);
        self
    }

    /// Overrides the semantic `info` seed color for this subtree.
    pub fn info(mut self, color: Color) -> Self {
        self.info = Some(color);
        self
    }

    /// Overrides the default [`ComponentSize`] for this subtree.
    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Overrides the [`DensityProfile`] (`Standard`, `Compact`, `DesktopCompact`, `IdeDense`).
    pub fn density(mut self, density: DensityProfile) -> Self {
        self.density = Some(density);
        self
    }

    /// Overrides the active [`ElLocale`] (`ElLocale::en_us()`, `ElLocale::zh_cn()`, etc.).
    pub fn locale(mut self, locale: ElLocale) -> Self {
        self.locale = Some(locale);
        self
    }

    /// Enables or disables component motion / transitions for this subtree.
    pub fn motion(mut self, motion: bool) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Overrides the base corner radius (`--el-border-radius-base`).
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(radius);
        self
    }

    /// Overrides the base font size (`--el-font-size-base`).
    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = Some(font_size);
        self
    }

    /// Merges global `<el-button>` defaults (`auto_insert_space`, `plain`, `text`, `round`).
    pub fn button(mut self, config: ButtonConfig) -> Self {
        self.component_config.button.merge_from(&config);
        self
    }

    /// Merges global `<el-card>` defaults (`shadow`).
    pub fn card(mut self, config: CardConfig) -> Self {
        self.component_config.card.merge_from(&config);
        self
    }

    /// Merges global `<el-dialog>` defaults (`draggable`, `overflow`, `transition`, `align_center`).
    pub fn dialog(mut self, config: DialogConfig) -> Self {
        self.component_config.dialog.merge_from(&config);
        self
    }

    /// Merges global `<el-link>` defaults (`type_name`, `underline`).
    pub fn link(mut self, config: LinkConfig) -> Self {
        self.component_config.link.merge_from(&config);
        self
    }

    /// Merges global `Message` defaults (`max`, `grouping`, `duration_ms`, `offset`, `show_close`, `plain`).
    pub fn message(mut self, config: MessageConfig) -> Self {
        self.component_config.message.merge_from(&config);
        self
    }

    /// Merges global `<el-table>` defaults (`show_overflow_tooltip`).
    pub fn table(mut self, config: TableConfig) -> Self {
        self.component_config.table.merge_from(&config);
        self
    }

    /// Merges global empty-value semantics (`empty_values` & `value_on_clear`).
    pub fn empty_values_config(mut self, config: EmptyValuesConfig) -> Self {
        self.component_config.empty_values.merge_from(&config);
        self
    }

    /// Overrides the global list of values treated as empty (`emptyValues`).
    pub fn empty_values(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.component_config.empty_values.empty_values =
            Some(values.into_iter().map(Into::into).collect());
        self
    }

    /// Overrides the global value emitted when clearing a form field (`valueOnClear`).
    pub fn value_on_clear(mut self, value: Option<impl Into<String>>) -> Self {
        self.component_config.empty_values.value_on_clear = Some(value.map(Into::into));
        self
    }

    /// Merges a full [`ComponentConfig`] bundle into this provider.
    pub fn component_config(mut self, config: ComponentConfig) -> Self {
        self.component_config.merge_from(&config);
        self
    }

    /// Registers a [`CustomToken`] extension to be pre-derived on the scoped theme.
    pub fn register_token<T: CustomToken + 'static>(mut self) -> Self {
        fn register_one<T: CustomToken + 'static>(
            provider: ThemeConfigProvider,
        ) -> ThemeConfigProvider {
            provider.register_token::<T>()
        }
        self.token_registrars.push(register_one::<T>);
        self
    }

    /// Sets the child subtree closure rendered with the scoped [`UiCtx`].
    pub fn child(mut self, f: impl FnOnce(&UiCtx) -> El + 'static) -> Self {
        self.child = Some(Box::new(f));
        self
    }

    fn has_theme_override(&self) -> bool {
        self.base_theme.is_some()
            || self.dark.is_some()
            || self.primary.is_some()
            || self.success.is_some()
            || self.warning.is_some()
            || self.danger.is_some()
            || self.info.is_some()
            || self.size.is_some()
            || self.density.is_some()
            || self.motion.is_some()
            || self.border_radius.is_some()
            || self.font_size.is_some()
            || !self.component_config.is_empty()
            || !self.token_registrars.is_empty()
    }

    /// Derives the scoped [`UiCtx`] from `cx` by applying only the overrides configured here.
    pub fn apply_to_ctx(&self, cx: &UiCtx) -> UiCtx {
        let mut out = if self.has_theme_override() {
            let parent_theme = self.base_theme.as_ref().unwrap_or_else(|| cx.theme());
            let mut provider = ThemeConfigProvider::from_theme(parent_theme);
            if let Some(dark) = self.dark {
                provider = provider.dark(dark);
            }
            if let Some(c) = self.primary {
                provider = provider.primary(c);
            }
            if let Some(c) = self.success {
                provider = provider.success(c);
            }
            if let Some(c) = self.warning {
                provider = provider.warning(c);
            }
            if let Some(c) = self.danger {
                provider = provider.danger(c);
            }
            if let Some(c) = self.info {
                provider = provider.info(c);
            }
            if let Some(size) = self.size {
                provider = provider.component_size(size);
            }
            if let Some(density) = self.density {
                provider = provider.density(density);
            }
            if let Some(motion) = self.motion {
                provider = provider.motion(motion);
            }
            if let Some(r) = self.border_radius {
                provider = provider.border_radius(r);
            }
            if let Some(fs) = self.font_size {
                provider = provider.font_size(fs);
            }
            if !self.component_config.is_empty() {
                provider = provider.component_config(self.component_config.clone());
            }
            for reg in &self.token_registrars {
                provider = reg(provider);
            }
            let resolved = provider
                .resolve()
                .with_viewport_size(cx.theme().viewport_width, cx.theme().viewport_height);
            cx.with_theme(resolved)
        } else {
            cx.clone()
        };

        if let Some(locale) = &self.locale {
            out = out.with_locale(locale.clone());
        }
        out
    }

    /// Renders `f(&scoped_cx)` inside the derived configuration scope.
    pub fn render<T>(self, cx: &UiCtx, f: impl FnOnce(&UiCtx) -> T) -> T {
        let scoped = self.apply_to_ctx(cx);
        f(&scoped)
    }

    /// Builds the configured child subtree using `cx`.
    pub fn build(self, cx: &UiCtx) -> El {
        let scoped = self.apply_to_ctx(cx);
        match self.child {
            Some(f) => f(&scoped),
            None => el(),
        }
    }
}

#[cfg(test)]
mod tests {
    use ep_tokens::types::{hex, to_hex};
    use rune::text;

    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct AccentToken(Color);

    impl CustomToken for AccentToken {
        fn derive(theme: &ElTheme) -> Self {
            Self(theme.primary.light_5)
        }
    }

    #[test]
    fn config_provider_merges_component_config_without_wiping_siblings() {
        use ep_tokens::theme::{CardShadowConfig, LinkTypeConfig, LinkUnderlineConfig};

        let root_cx = UiCtx::standalone_with(&ElTheme::light(), &ElLocale::en_us());
        let outer = ConfigProvider::new()
            .button(ButtonConfig::new().auto_insert_space(true).plain(true))
            .card(CardConfig::new().shadow(CardShadowConfig::Hover))
            .dialog(
                DialogConfig::new()
                    .draggable(true)
                    .align_center(true)
                    .transition("dialog-bounce"),
            )
            .link(
                LinkConfig::new()
                    .link_type(LinkTypeConfig::Success)
                    .underline(LinkUnderlineConfig::Always),
            )
            .message(MessageConfig::new().max(3).plain(true).duration_ms(4500))
            .table(TableConfig::new().show_overflow_tooltip(true))
            .empty_values(["", "N/A"])
            .value_on_clear(Some("cleared"))
            .apply_to_ctx(&root_cx);

        let inner = ConfigProvider::new()
            .button(ButtonConfig::new().round(true))
            .card(CardConfig::new().shadow(CardShadowConfig::Never))
            .dialog(DialogConfig::new().overflow(true))
            .link(LinkConfig::new().underline(LinkUnderlineConfig::Never))
            .message(MessageConfig::new().grouping(true))
            .value_on_clear(None::<&str>)
            .apply_to_ctx(&outer);

        assert!(root_cx.theme().component_config.is_empty());
        let cfg = &inner.theme().component_config;
        assert_eq!(cfg.button.auto_insert_space, Some(true));
        assert_eq!(cfg.button.plain, Some(true));
        assert_eq!(cfg.button.round, Some(true));
        assert_eq!(cfg.card.shadow, Some(CardShadowConfig::Never));
        assert_eq!(cfg.dialog.draggable, Some(true));
        assert_eq!(cfg.dialog.align_center, Some(true));
        assert_eq!(cfg.dialog.overflow, Some(true));
        assert_eq!(cfg.dialog.transition.as_deref(), Some("dialog-bounce"));
        assert_eq!(cfg.link.type_name, Some(LinkTypeConfig::Success));
        assert_eq!(cfg.link.underline, Some(LinkUnderlineConfig::Never));
        assert_eq!(cfg.message.max, Some(3));
        assert_eq!(cfg.message.plain, Some(true));
        assert_eq!(cfg.message.grouping, Some(true));
        assert_eq!(cfg.message.duration_ms, Some(4500));
        assert_eq!(cfg.table.show_overflow_tooltip, Some(true));
        assert_eq!(
            cfg.empty_values.empty_values,
            Some(vec![String::from(""), String::from("N/A")])
        );
        assert_eq!(cfg.empty_values.value_on_clear, Some(None));
    }

    #[test]
    fn config_provider_scopes_nested_overrides_without_mutating_parent() {
        let root_theme = ElTheme::light().with_viewport(1024.0);
        let root_cx = UiCtx::standalone_with(&root_theme, &ElLocale::en_us());

        let scoped = ConfigProvider::new()
            .dark(true)
            .primary(hex(0x67C23A))
            .size(ComponentSize::Small)
            .density(DensityProfile::IdeDense)
            .locale(ElLocale::zh_cn())
            .motion(false)
            .register_token::<AccentToken>()
            .apply_to_ctx(&root_cx);

        assert!(!root_cx.theme().dark);
        assert_eq!(root_cx.locale().lang_tag(), "en-US");
        assert!(scoped.theme().dark);
        assert_eq!(to_hex(scoped.theme().primary.base), "#67C23A");
        assert_eq!(scoped.theme().component_size, ComponentSize::Small);
        assert_eq!(scoped.theme().density, DensityProfile::IdeDense);
        assert_eq!(scoped.theme().viewport_width, 1024.0);
        assert_eq!(scoped.locale().lang_tag(), "zh-CN");
        assert!(!scoped.theme().motion);
        assert!(scoped.theme().extensions.contains::<AccentToken>());

        let _built = ConfigProvider::new()
            .dark(true)
            .child(|inner| text(inner.locale().lang_tag().to_owned()))
            .build(&root_cx);
    }
}
