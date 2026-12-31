//! Public headless interaction primitives, visual shells, fixed-topology motion primitives,
//! elevated popper frames, anti-aliased ring/arc primitives, and three-tier customization
//! contracts (`IconSource`, `Slot`, `PartModifiers`) for `element-plus-rune`.

pub mod check_indicator;
pub mod close_button;
pub mod drag;
pub mod field_chrome;
pub mod field_clear;
pub mod icon_source;
pub mod menu;
pub mod motion;
pub mod overlay_scrollbar;
pub mod parts;
pub mod popup_arrow;
pub mod popup_dismiss;
pub mod popup_frame;
pub mod popup_search;
pub mod popup_surface;
pub mod popup_trigger;
pub mod rings;
pub mod selection;
pub mod selection_tag;
pub mod slot;

pub use check_indicator::{CheckIndicator, CheckIndicatorHover, CheckIndicatorState};
pub use close_button::CloseIconButton;
pub use drag::{DragAxis, DragOutcome, DragSession};
pub use field_chrome::{FieldChrome, FieldChromePalette};
pub use field_clear::FieldClearButton;
pub use icon_source::IconSource;
pub use menu::{
    MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, MenuRow, MenuRowPalette,
    MenuSurfaceCard, attach_menu_kb_pointer_exit, find_interactive_item, first_enabled_id,
    handle_menu_key, items_at_path, menu_divider, menu_group_header, step_active_id,
};
pub use motion::{
    DISCLOSURE_DURATION, DRAWER_ENTER_DURATION, DRAWER_EXIT_DURATION, DrawerEdge,
    DrawerTransition, EASE_IN_QUINT, EASE_OUT_QUINT, MODAL_ENTER_DURATION, MODAL_EXIT_DURATION,
    ModalTransition, MotionPrimitives, PICKER_ENTER_ROTATE_X, PICKER_ENTER_SCALE_Y_MS,
    POPUP_EXIT_DURATION, POPUP_SLIDE_DURATION, RANGE_BAR_DURATION, SLIDE_DURATION, SLIDE_EASING,
};
pub use overlay_scrollbar::{
    BAR_SIZE as OVERLAY_SCROLLBAR_SIZE, OverlayScrollBarHandles, OverlayScrollBarInsets,
    OverlayScrollBarStyle, ScrollBarConfig, ScrollBarVisibility,
    build_scrollbar_track as build_overlay_scrollbar_track,
    get_or_init_handles as get_or_init_overlay_scrollbar_handles,
};
pub use parts::{PartModifierFn, PartModifiers};
pub use popup_arrow::{POPUP_ARROW_ALONG_PT, POPUP_ARROW_OUT_EXT_PT, PopupArrow};
pub use popup_dismiss::PopupDismiss;
pub use popup_frame::{PopperFrame, PopupFrame, PopupWidthMode};
pub use popup_search::PopupSearchBox;
pub use popup_surface::{POPUP_SURFACE_APRON_PT, PopupSurface, resolve_popup_arrow_cross_offset};
pub use popup_trigger::{
    OpenChangeFn, PopupTriggerController, PopupTriggerMode, PopupTriggerState,
};
pub use rings::{CircularArc, CircularArcCap, ConcentricRing};
pub use selection::{SelectionKeyOutcome, SelectionMode, SelectionModel};
pub use selection_tag::{SelectionOverflowTag, SelectionTag};
pub use slot::Slot;
