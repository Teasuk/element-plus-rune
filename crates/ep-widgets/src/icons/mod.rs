//! Official Element Plus SVG icon catalog (`@element-plus/icons-svg` v2.3.2).
//!
//! Core UI icons and the [`ElIcon`] builder are always available via `ep_primitives::icons`.
//! Enable the `full-icons` Cargo feature to compile the complete 293-icon [`catalog`] module.

#[cfg(feature = "full-icons")]
pub mod catalog;

pub use ep_primitives::icons::*;

#[cfg(feature = "full-icons")]
pub use catalog::{ALL_ICONS, EpIconMeta, ICON_COUNT, find_icon};

#[cfg(all(test, feature = "full-icons"))]
mod tests {
    use super::*;

    #[test]
    fn catalog_contains_all_293_icons_with_exact_core_identity() {
        assert_eq!(ALL_ICONS.len(), ICON_COUNT);
        assert_eq!(ALL_ICONS.len(), 293);
        assert!(std::ptr::eq(&PLUS, &ep_primitives::core_icons::PLUS));
        assert!(std::ptr::eq(
            &CIRCLE_CLOSE_FILLED,
            &ep_primitives::core_icons::CIRCLE_CLOSE_FILLED
        ));
        let found = find_icon("arrow-down").expect("arrow-down icon");
        assert_eq!(found.component, "ArrowDown");
        assert!(std::ptr::eq(found.icon, &ep_primitives::core_icons::ARROW_DOWN));
        let found_pascal = find_icon("ElementPlus").expect("ElementPlus icon");
        assert_eq!(found_pascal.name, "element-plus");
        let found_prefixed = find_icon("el-icon-loading").expect("el-icon-loading icon");
        assert!(std::ptr::eq(
            found_prefixed.icon,
            &ep_primitives::core_icons::LOADING
        ));
    }
}
