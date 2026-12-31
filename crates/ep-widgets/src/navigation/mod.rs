//! Element Plus `Navigation` category components (`Affix`, `Anchor`, `Backtop`, `Breadcrumb`,
//! `Dropdown`, `Menu`, `PageHeader`, `Steps`, `Tabs`).

pub mod affix;
pub mod anchor;
pub mod backtop;
pub mod breadcrumb;
pub mod dropdown;
pub mod menu;
pub mod page_header;
pub mod steps;
pub mod tabs;

pub use affix::{
    Affix, AffixChangeFn, AffixPosition, AffixScrollEvent, AffixScrollFn, DEFAULT_AFFIX_OFFSET,
    DEFAULT_AFFIX_Z_INDEX,
};
pub use anchor::{
    ANCHOR_FONT_SIZE, ANCHOR_HORIZONTAL_GAP, ANCHOR_HORIZONTAL_PADDING_BOTTOM, ANCHOR_LINE_HEIGHT,
    ANCHOR_LINK_PADDING_Y, ANCHOR_LINK_ROW_HEIGHT, ANCHOR_MARKER_HEIGHT, ANCHOR_MARKER_RADIUS,
    ANCHOR_MARKER_WIDTH, ANCHOR_PADDING_INDENT, ANCHOR_UNDERLINE_THICKNESS, Anchor, AnchorChangeFn,
    AnchorClickFn, AnchorDirection, AnchorLink, AnchorType, DEFAULT_ANCHOR_BOUND,
    DEFAULT_ANCHOR_DURATION_MS, resolve_active_href,
};
pub use backtop::{
    BACKTOP_ICON_SIZE, BACKTOP_SIZE, Backtop, BacktopHandle, BacktopPart, DEFAULT_BACKTOP_BOTTOM,
    DEFAULT_BACKTOP_RIGHT, DEFAULT_BACKTOP_VISIBILITY_HEIGHT,
};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, DEFAULT_SEPARATOR};
pub use dropdown::{
    CommandHandler, Dropdown, DropdownItem, DropdownMenu, DropdownPart, DropdownTrigger,
};
pub use menu::{Menu, MenuItem, MenuItemGroup, MenuMode, MenuNode, MenuTrigger, SubMenu};
pub use page_header::PageHeader;
pub use steps::{Step, StepSpace, StepStatus, Steps, StepsDirection};
pub use tabs::{
    TABS_HEADER_HEIGHT, TABS_INK_THICKNESS, TABS_ITEM_PADDING_X, TabPane, TabPosition, Tabs,
    TabsAddFn, TabsEditAction, TabsEditFn, TabsNameFn, TabsType,
};
