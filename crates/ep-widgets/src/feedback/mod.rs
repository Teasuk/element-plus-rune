//! Element Plus `Feedback` category components (`Alert`, `Dialog`, `Drawer`, `Loading`,
//! `Message`, `MessageBox`, `Notification`, `Popconfirm`, `Popover`, `Tooltip`).

pub mod alert;
pub mod dialog;
pub mod drawer;
pub mod loading;
pub mod message;
pub mod message_box;
pub mod notification;
pub mod popconfirm;
pub mod popover;
pub mod tooltip;

pub use alert::{Alert, AlertType};
pub use dialog::{Dialog, DialogPart, DialogTop, DialogWidth};
pub use drawer::{
    DEFAULT_DRAWER_SIZE_PERCENT, DRAWER_DRAGGER_SIZE, DRAWER_HEADER_MARGIN_BOTTOM,
    DRAWER_PADDING_PRIMARY, Drawer, DrawerPart, DrawerPlacement, DrawerResizable, DrawerSize,
};
pub use loading::{
    DEFAULT_FULLSCREEN_SPINNER_SIZE, DEFAULT_ROTATE_PERIOD_SECS, DEFAULT_SPINNER_ARC_FRAC,
    DEFAULT_SPINNER_SIZE, DEFAULT_SPINNER_STROKE_WIDTH, LOADING_FADE_DURATION, Loading,
    LoadingPart,
};
pub use message::{
    DEFAULT_MESSAGE_DURATION_MS, DEFAULT_MESSAGE_OFFSET, MESSAGE_STACK_GAP, Message,
    MessageController, MessageItem, MessagePart, MessagePlacement, MessageType,
};
pub use message_box::{
    MessageBox, MessageBoxAction, MessageBoxActionHandlers, MessageBoxMode, MessageBoxPart,
    MessageBoxType,
};
pub use notification::{
    DEFAULT_NOTIFICATION_DURATION_MS, DEFAULT_NOTIFICATION_EDGE_OFFSET, DEFAULT_NOTIFICATION_GAP,
    DEFAULT_NOTIFICATION_PROGRESS_HEIGHT, DEFAULT_NOTIFICATION_WIDTH, Notification,
    NotificationController, NotificationOptions, NotificationPart, NotificationPosition,
    NotificationProgressStop, NotificationType,
};
pub use popconfirm::{
    POPCONFIRM_DEFAULT_ICON_COLOR, POPCONFIRM_DEFAULT_OFFSET, POPCONFIRM_DEFAULT_WIDTH, Popconfirm,
    PopconfirmActionsFn, PopconfirmPart,
};
pub use popover::{
    DEFAULT_POPOVER_HIDE_AFTER, DEFAULT_POPOVER_OFFSET, DEFAULT_POPOVER_SHOW_AFTER,
    DEFAULT_POPOVER_WIDTH, Popover,
};
pub use tooltip::{
    DEFAULT_TOOLTIP_HIDE_AFTER, DEFAULT_TOOLTIP_LINE_HEIGHT, DEFAULT_TOOLTIP_OFFSET,
    DEFAULT_TOOLTIP_PAD_X, DEFAULT_TOOLTIP_PAD_Y, DEFAULT_TOOLTIP_SHOW_AFTER, Tooltip,
};
