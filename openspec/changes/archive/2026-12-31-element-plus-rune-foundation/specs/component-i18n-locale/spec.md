# component-i18n-locale Specification

## Purpose

Provide built-in bilingual localization (`en-US` and `zh-CN`) mirroring official Element Plus `2.14.10` language packs, lazy build-time default copy resolution, scoped subtree overrides, and `TypeId`-keyed custom locale extensions.

## ADDED Requirements

### Requirement: Built-in Element Plus locale packs with calendar rules
`ep-tokens` MUST provide `ElLocale::en_us()` and `ElLocale::zh_cn()` mirroring `.ref/element-plus/packages/locale/lang/{en,zh-cn}.ts`, covering all interactive widget copy, calendar weekday/month labels, `first_day_of_week`, and dynamic count/pagination formatters.

#### Scenario: Switching locale between English and Simplified Chinese
- **WHEN** `ConfigProvider` switches the active locale from `ElLocale::en_us()` to `ElLocale::zh_cn()`
- **THEN** built-in widget copy (e.g., `Select` placeholder, `MessageBox` OK/Cancel, `Empty` description, `Pagination` total/goto labels) and calendar weekday/month headers update on the same frame

### Requirement: Lazy build-time resolution with explicit prop precedence
Widget builders MUST store overridable default copy as `Option<String>` (`None` by default) and resolve lazily inside `.build(cx)` from `cx.locale()` instead of hardcoding language strings in `::new()`. Explicit caller-provided strings MUST override locale defaults.

#### Scenario: Explicit placeholder overrides active locale
- **WHEN** a `Select` with default `placeholder = None` and a `Select` with explicit `.placeholder("Pick item")` are both built under `ElLocale::zh_cn()`
- **THEN** the first renders the Chinese locale placeholder while the second preserves `"Pick item"`

### Requirement: Scoped locale overrides and extensible CustomLocale
`UiCtx::with_locale(...)` SHALL override locale for a subtree and all overlays it emits without mutating parent context. `ElLocale` SHALL expose `LocaleExtensions` supporting `CustomLocale::for_locale(lang_tag)` queried via `cx.locale_ext::<T>()`.

#### Scenario: English preview card inside a Chinese gallery page
- **WHEN** a `zh-CN` gallery page wraps a demo card and its emitted popup in `cx.with_locale(ElLocale::en_us())`
- **THEN** both inline controls and emitted popups inside that subtree render in English while sibling page chrome remains in Chinese
