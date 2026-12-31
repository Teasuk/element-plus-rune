//! Type-safe open extension tokens (`CustomToken`, `ThemeExtensions`) for downstream crates
//! and custom widgets.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use super::token::ElTheme;

/// Open extension token trait enabling downstream crates and custom widgets to derive
/// typed design tokens from any resolved [`ElTheme`].
///
/// Registering a `CustomToken` via [`ThemeConfig::register_token`](super::ThemeConfig::register_token)
/// or [`ConfigProvider::register_token`](super::ConfigProvider::register_token) pre-computes
/// the derived token once per theme resolution and caches it in [`ThemeExtensions`]. Querying
/// an unregistered token via [`ElTheme::ext`] safely falls back to calling `T::derive(theme)`.
pub trait CustomToken: 'static {
    /// Derives this custom token value from the resolved `theme`.
    fn derive(theme: &ElTheme) -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
struct RegisteredExtension {
    id: TypeId,
    type_name: &'static str,
    derive_fn: fn(&ElTheme) -> Rc<dyn Any>,
}

/// Ordered registry of [`CustomToken`] derivers stored on [`ThemeConfig`](super::ThemeConfig).
#[derive(Clone, Default)]
pub struct ThemeExtensionRegistry {
    entries: Vec<RegisteredExtension>,
}

impl fmt::Debug for ThemeExtensionRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<&'static str> = self.entries.iter().map(|e| e.type_name).collect();
        f.debug_struct("ThemeExtensionRegistry")
            .field("types", &names)
            .finish()
    }
}

impl PartialEq for ThemeExtensionRegistry {
    fn eq(&self, other: &Self) -> bool {
        self.entries.len() == other.entries.len()
            && self
                .entries
                .iter()
                .all(|a| other.entries.iter().any(|b| b.id == a.id))
    }
}

impl ThemeExtensionRegistry {
    /// Creates an empty extension registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of registered custom token types.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no custom token types are registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns `true` if `T` is registered.
    pub fn contains<T: CustomToken>(&self) -> bool {
        let id = TypeId::of::<T>();
        self.entries.iter().any(|e| e.id == id)
    }

    /// Registers `T` to be pre-derived whenever a [`ThemeConfig`](super::ThemeConfig) is resolved.
    ///
    /// Re-registering the same type is idempotent.
    pub fn register<T: CustomToken>(&mut self) {
        fn derive_erased<T: CustomToken>(theme: &ElTheme) -> Rc<dyn Any> {
            Rc::new(T::derive(theme))
        }

        let id = TypeId::of::<T>();
        if self.entries.iter().any(|e| e.id == id) {
            return;
        }
        self.entries.push(RegisteredExtension {
            id,
            type_name: std::any::type_name::<T>(),
            derive_fn: derive_erased::<T>,
        });
    }

    /// Derives all registered tokens in registration order into `theme.extensions`.
    pub(crate) fn derive_into(&self, theme: &mut ElTheme) {
        for entry in &self.entries {
            let value = (entry.derive_fn)(theme);
            theme.extensions.insert_erased(entry.id, value);
        }
    }
}

/// Type-keyed registry of pre-derived [`CustomToken`] instances stored on [`ElTheme`].
#[derive(Clone, Default)]
pub struct ThemeExtensions {
    entries: HashMap<TypeId, Rc<dyn Any>>,
    registry: ThemeExtensionRegistry,
}

impl fmt::Debug for ThemeExtensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThemeExtensions")
            .field("count", &self.entries.len())
            .field("registry", &self.registry)
            .finish()
    }
}

impl ThemeExtensions {
    /// Creates an empty extension container.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an extension container preserving `registry` for downstream `from_theme` inheritance.
    pub(crate) fn from_registry(registry: &ThemeExtensionRegistry) -> Self {
        Self {
            entries: HashMap::with_capacity(registry.len()),
            registry: registry.clone(),
        }
    }

    /// Returns the number of pre-derived extension entries stored in this theme.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no pre-derived extension entries are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns `true` if a pre-derived instance of `T` is present.
    pub fn contains<T: CustomToken>(&self) -> bool {
        self.entries.contains_key(&TypeId::of::<T>())
    }

    /// Inserts or replaces a concrete custom token instance `T`.
    pub fn insert<T: CustomToken>(&mut self, value: T) {
        self.entries.insert(TypeId::of::<T>(), Rc::new(value));
    }

    /// Looks up a pre-derived instance of `T`, returning `None` if `T` was not registered.
    pub fn get<T: CustomToken>(&self) -> Option<Rc<T>> {
        let any_rc = self.entries.get(&TypeId::of::<T>())?;
        Rc::downcast::<T>(Rc::clone(any_rc)).ok()
    }

    pub(crate) fn insert_erased(&mut self, id: TypeId, value: Rc<dyn Any>) {
        self.entries.insert(id, value);
    }

    pub(crate) fn registry(&self) -> &ThemeExtensionRegistry {
        &self.registry
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use rune::Color;

    use super::*;
    use crate::theme::{ConfigProvider, DensityProfile, ElSeedToken, ThemeConfig};
    use crate::types::{hex, to_hex};

    static DERIVE_CALLS: AtomicUsize = AtomicUsize::new(0);

    #[derive(Clone, Debug, PartialEq)]
    struct WorkbenchTokens {
        sidebar_bg: Color,
        accent: Color,
        accent_soft: Color,
        row_height: f32,
        dark: bool,
    }

    impl CustomToken for WorkbenchTokens {
        fn derive(theme: &ElTheme) -> Self {
            DERIVE_CALLS.fetch_add(1, Ordering::Relaxed);
            Self {
                sidebar_bg: if theme.dark {
                    theme.bg_color_overlay
                } else {
                    theme.fill_color_light
                },
                accent: theme.primary.base,
                accent_soft: theme.primary.light_9,
                row_height: theme.control_height_sm,
                dark: theme.dark,
            }
        }
    }

    #[derive(Clone, Debug, PartialEq)]
    struct UnregisteredTokens {
        surface: Color,
        pad: f32,
    }

    impl CustomToken for UnregisteredTokens {
        fn derive(theme: &ElTheme) -> Self {
            Self {
                surface: theme.bg_color,
                pad: theme.padding_sm,
            }
        }
    }

    #[test]
    fn registered_tokens_cache_and_rederive_across_themes() {
        let before = DERIVE_CALLS.load(Ordering::Relaxed);

        let cfg = ThemeConfig::default()
            .register_token::<WorkbenchTokens>()
            .register_token::<WorkbenchTokens>();
        assert_eq!(cfg.extensions.len(), 1);

        let light = ElTheme::from_config(&cfg);
        assert_eq!(DERIVE_CALLS.load(Ordering::Relaxed), before + 1);
        let a = light.ext::<WorkbenchTokens>();
        let b = light.ext::<WorkbenchTokens>();
        assert!(Rc::ptr_eq(&a, &b));
        assert_eq!(DERIVE_CALLS.load(Ordering::Relaxed), before + 1);
        assert_eq!(to_hex(a.sidebar_bg), "#F5F7FA");
        assert_eq!(to_hex(a.accent), "#409EFF");
        assert_eq!(to_hex(a.accent_soft), "#ECF5FF");

        let dark = ElTheme::from_config(
            &ThemeConfig {
                seed: ElSeedToken {
                    color_primary: hex(0x67C23A),
                    ..ElSeedToken::default()
                },
                dark: true,
                density: Some(DensityProfile::IdeDense),
                ..ThemeConfig::default()
            }
            .register_token::<WorkbenchTokens>(),
        );
        let wb_dark = dark.ext::<WorkbenchTokens>();
        assert!(wb_dark.dark);
        assert_eq!(to_hex(wb_dark.sidebar_bg), "#1D1E1F");
        assert_eq!(to_hex(wb_dark.accent), "#67C23A");
        assert_eq!(wb_dark.row_height, 18.0);

        let inherited = ConfigProvider::from_theme(&light)
            .dark(true)
            .primary(hex(0x67C23A))
            .density(DensityProfile::IdeDense)
            .resolve();
        assert_eq!(*inherited.ext::<WorkbenchTokens>(), *wb_dark);
    }

    #[test]
    fn unregistered_tokens_fall_back_without_panic() {
        let light = ElTheme::light();
        assert!(!light.extensions.contains::<UnregisteredTokens>());
        assert!(light.extensions.get::<UnregisteredTokens>().is_none());

        let u = light.ext::<UnregisteredTokens>();
        assert_eq!(u.surface, light.bg_color);
        assert_eq!(u.pad, light.padding_sm);
    }
}
