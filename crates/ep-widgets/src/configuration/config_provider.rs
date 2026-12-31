//! Element Plus `2.14.10` `ConfigProvider` widget wrapper (`Configuration`).
//!
//! Provides scoped subtree overrides for theme mode, primary color, component size,
//! density profile, locale, motion preference, and registered [`CustomToken`] extensions
//! via [`UiCtx::with_theme`] and [`UiCtx::with_locale`].

use rune::{Color, El, el};

use ep_primitives::context::UiCtx;
use ep_tokens::locale::ElLocale;
use ep_tokens::theme::{
    ConfigProvider as ThemeConfigProvider, CustomToken, DensityProfile, ElTheme,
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
