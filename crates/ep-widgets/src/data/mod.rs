//! Element Plus `Data` category widgets (Wave 4: 20 interactive data display components).
//!
//! `calendar`, `table-v2`, and `tree-v2` are scheduled for Wave 5.

pub mod avatar;
pub mod badge;
pub mod card;
pub mod carousel;
pub mod collapse;
pub mod descriptions;
pub mod empty;
pub mod image;
pub mod infinite_scroll;
pub mod pagination;
pub mod progress;
pub mod result;
pub mod segmented;
pub mod skeleton;
pub mod statistic;
pub mod table;
pub mod tag;
pub mod timeline;
pub mod tour;
pub mod tree;

pub use avatar::{
    AVATAR_GROUP_COLLAPSE_ITEM_GAP, AVATAR_GROUP_ITEM_GAP, AVATAR_ICON_SIZE, AVATAR_SIZE_DEFAULT,
    AVATAR_SIZE_LARGE, AVATAR_SIZE_SMALL, AVATAR_TEXT_SIZE, Avatar, AvatarFit, AvatarGroup,
    AvatarShape, AvatarSize,
};
pub use badge::{
    BADGE_BORDER_WIDTH, BADGE_DOT_FIXED_RIGHT, BADGE_DOT_OUTER_SIZE, BADGE_DOT_SIZE,
    BADGE_FIXED_RIGHT, BADGE_FONT_SIZE, BADGE_LINE_HEIGHT, BADGE_PADDING_X, BADGE_RADIUS,
    BADGE_SIZE, Badge, BadgeType, BadgeValue,
};
pub use card::{Card, CardPart, CardShadow};
pub use carousel::{
    CAROUSEL_ARROW_FONT_SIZE, CAROUSEL_ARROW_INSET, CAROUSEL_ARROW_SIZE,
    CAROUSEL_INDICATOR_HEIGHT, CAROUSEL_INDICATOR_PAD_X, CAROUSEL_INDICATOR_PAD_Y,
    CAROUSEL_INDICATOR_WIDTH, CAROUSEL_SLIDE_DURATION, Carousel, CarouselArrow, CarouselChangeFn,
    CarouselDirection, CarouselHeight, CarouselIndicatorPosition, CarouselItem, CarouselTrigger,
    CarouselType, DEFAULT_CAROUSEL_CARD_SCALE, DEFAULT_CAROUSEL_HEIGHT,
    DEFAULT_CAROUSEL_INTERVAL_MS, calc_card_translate, process_carousel_index,
    resolve_target_index,
};
pub use collapse::{
    COLLAPSE_CONTENT_FONT_SIZE, COLLAPSE_CONTENT_LINE_HEIGHT, COLLAPSE_CONTENT_PADDING_BOTTOM,
    COLLAPSE_HEADER_FONT_SIZE, COLLAPSE_HEADER_HEIGHT, Collapse, CollapseActiveSlotFn,
    CollapseBeforeFn, CollapseChangeFn, CollapseIconPosition, CollapseItem, CollapseTransition,
};
pub use descriptions::{
    Descriptions, DescriptionsAlign, DescriptionsDirection, DescriptionsItem, DescriptionsPart,
};
pub use empty::{
    DEFAULT_IMAGE_WIDTH, DEFAULT_PADDING_Y, DEFAULT_SECTION_GAP, Empty, empty_illustration_shape,
};
pub use image::{
    Image, ImageFit, ImageHandle, ImageLoadState, ImageLoading, ImagePart, ImageResolver,
    ImageSource, ImageViewer, ImageViewerAction, ImageViewerActionOptions, ImageViewerMode,
    ImageViewerPart, ImageViewerToolbarCtx,
};
pub use infinite_scroll::{
    DEFAULT_DELAY_MS, DEFAULT_DISTANCE, DEFAULT_IMMEDIATE, InfiniteScroll, InfiniteScrollLoadFn,
    InfiniteScrollPart,
};
pub use pagination::{
    DEFAULT_LAYOUT, DEFAULT_PAGE_SIZE, DEFAULT_PAGE_SIZES, DEFAULT_PAGER_COUNT, PagerModel,
    Pagination, PaginationChangeFn, PaginationLayout, PaginationPageFn, PaginationPart,
    PaginationSizeFn, PaginationTotalFormatter, compute_pagers, effective_page_count,
    normalize_pager_count,
};
// `progress::DEFAULT_STROKE_WIDTH` stays module-scoped to avoid colliding with
// `icons::DEFAULT_STROKE_WIDTH` re-exported at the crate root.
pub use progress::{
    DASHBOARD_GAP_DEG, DEFAULT_CIRCLE_WIDTH, DEFAULT_DURATION_SECS, Progress, ProgressColorStop,
    ProgressPart, ProgressStatus, ProgressType,
};
pub use result::{Result, ResultIcon};
pub use segmented::{
    SEGMENTED_PADDING, Segmented, SegmentedChangeFn, SegmentedDirection, SegmentedOption,
    SegmentedOptionRenderFn,
};
pub use skeleton::{
    DEFAULT_BUTTON_HEIGHT, DEFAULT_BUTTON_WIDTH, DEFAULT_CIRCLE_SIZE, DEFAULT_COUNT,
    DEFAULT_IMAGE_HEIGHT, DEFAULT_IMAGE_ICON_SIZE, DEFAULT_ITEM_HEIGHT, DEFAULT_ROW_GAP,
    DEFAULT_ROWS, DEFAULT_SHIMMER_PERIOD_SECS, FIRST_LINE_WIDTH_FRAC, IMAGE_ICON_RATIO,
    LAST_LINE_WIDTH_FRAC, Skeleton, SkeletonItem, SkeletonItemPart, SkeletonPart, SkeletonThrottle,
    SkeletonVariant, resolve_throttled_loading, skeleton_shimmer_shader_spec,
};
pub use statistic::{
    Countdown, CountdownValue, DEFAULT_COUNTDOWN_FORMAT, DEFAULT_DECIMAL_SEPARATOR,
    DEFAULT_GROUP_SEPARATOR, Statistic, countdown_step_ms, current_unix_ms, format_countdown,
    format_statistic_value,
};
pub use table::{
    Table, TableCellRenderFn, TableCellTextFn, TableColumn, TableColumnAlign, TableColumnFixed,
    TableExpandRenderFn, TableFilterMatchFn, TableFilterOption, TableHeaderRenderFn,
    TableIndexFn, TableNumericFn, TablePart, TableRowBgFn, TableRowExpandableFn, TableRowKeyFn,
    TableSelectableFn, TableSortCmpFn, TableSortOrder, TableSummaryFn,
};
pub use tag::{CheckTag, CheckTagChangeFn, Tag, TagEffect, TagType};
pub use timeline::{
    Timeline, TimelineItem, TimelineMode, TimelineNodeSize, TimelineNodeType, TimelinePlacement,
};
pub use tour::{
    TOUR_CLOSE_BTN_SIZE, TOUR_CLOSE_ICON_SIZE, TOUR_DEFAULT_GAP_OFFSET, TOUR_DEFAULT_GAP_RADIUS,
    TOUR_DEFAULT_OFFSET, TOUR_DEFAULT_WIDTH, TOUR_INDICATOR_GAP, TOUR_INDICATOR_SIZE,
    TOUR_PADDING_PRIMARY, TOUR_TITLE_FONT_SIZE, TOUR_TITLE_FONT_WEIGHT, Tour, TourButtonProps,
    TourCloseFn, TourGap, TourIndicatorsFn, TourMask, TourOpenChangeFn, TourPart, TourStep,
    TourStepChangeFn, TourType,
};
pub use tree::{
    DEFAULT_EXPAND_ICON_SIZE, DEFAULT_INDENT, DEFAULT_NODE_HEIGHT, Tree, TreeAllowDragFn,
    TreeAllowDropFn, TreeCheckChangeFn, TreeCheckFn, TreeCheckedInfo, TreeCurrentChangeFn,
    TreeDropFn, TreeDropType, TreeExpandChangeFn, TreeFilterMethodFn, TreeInlineChildrenFn,
    TreeLabelColorFn, TreeLoadFn, TreeNode, TreeNodeClickFn, TreeNodeContext, TreeRenderContentFn,
};
