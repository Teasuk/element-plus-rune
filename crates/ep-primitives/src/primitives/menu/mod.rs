//! Shared root menu primitives (`MenuFocusState`, `MenuRow`, `MenuSurfaceCard`) used by
//! `ContextMenu`, `Dropdown`, `Menu` popups, and `Transfer` so all floating menus share
//! Element Plus-aligned focus/active semantics and zero-ghosting instant hovers.

pub mod focus;
pub mod surface;

pub use focus::{
    MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, attach_menu_kb_pointer_exit,
    find_interactive_item, first_enabled_id, handle_menu_key, items_at_path, step_active_id,
};
pub use surface::{MenuRow, MenuRowPalette, MenuSurfaceCard, menu_divider, menu_group_header};
