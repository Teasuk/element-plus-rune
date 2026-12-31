//! Element Plus `Data` category widgets (Wave 4 + Wave 5: all 23 interactive data display components).

pub mod avatar;
pub mod badge;
pub mod calendar;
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
pub mod table_v2;
pub mod tag;
pub mod timeline;
pub mod tour;
pub mod tree;
pub mod tree_v2;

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
pub use calendar::{
    CALENDAR_CELL_HEIGHT, Calendar, CalendarCellFn, CalendarCellType, CalendarChangeFn,
    CalendarControllerType, CalendarDateCellData, CalendarDateType, CalendarFormatterFn,
    CalendarFormatterType, CalendarHeaderCtx, CalendarHeaderFn, CalendarPart,
    compute_validated_range,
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
    TableExpandRenderFn, TableFilterMatchFn, TableFilterOption, TableHasChildrenFn,
    TableHeaderRenderFn, TableIndexFn, TableLayout, TableLoadFn, TableNumericFn, TablePart,
    TableRowBgFn, TableRowExpandableFn, TableRowKeyFn, TableSelectableFn, TableSortCmpFn,
    TableSortOrder, TableSpan, TableSpanFn, TableSummaryFn, TableTooltipData,
    TableTooltipFormatterFn, TableTreeChildrenFn, TableTreeProps,
};
// `table_v2::{compute_virtual_window_fixed, compute_prefix_sums, compute_virtual_window_prefix}`
// stay module-scoped under `data::table_v2`.
pub use table_v2::{
    AutoResizer, TABLE_V2_DEFAULT_COL_WIDTH, TABLE_V2_DEFAULT_EXPAND_INDENT,
    TABLE_V2_DEFAULT_EXPAND_ROW_HEIGHT, TABLE_V2_DEFAULT_HEADER_HEIGHT,
    TABLE_V2_DEFAULT_MIN_COL_WIDTH, TABLE_V2_DEFAULT_OVERSCAN, TABLE_V2_DEFAULT_ROW_HEIGHT,
    TABLE_V2_DEFAULT_SELECTION_WIDTH, TableV2, TableV2Align, TableV2CellRenderFn,
    TableV2CellTextFn, TableV2ChildrenFn, TableV2Column, TableV2Data, TableV2DetailPredFn,
    TableV2ExpandRenderFn, TableV2ExpandedRowsChangeFn, TableV2FilterChangeFn,
    TableV2FilterMatchFn, TableV2FilterOption, TableV2FixedDir, TableV2Handle, TableV2HeaderGroup,
    TableV2HeaderRenderFn, TableV2HeaderStyleFn, TableV2Part, TableV2RowBgFn, TableV2RowClassFn,
    TableV2RowClassStyleFn, TableV2RowClickFn, TableV2RowEvent, TableV2RowExpandFn,
    TableV2RowExpandableFn, TableV2RowHeightFn, TableV2RowKeyFn, TableV2ScrollEvent,
    TableV2ScrollFn, TableV2ScrollTarget, TableV2SelectableFn, TableV2SelectionChangeFn,
    TableV2Size, TableV2SortBy, TableV2SortChangeFn, TableV2SortCmpFn, TableV2SortOrder,
    TableV2SortStateChangeFn, TableV2SpanBgFn, TableV2SpanFn, TableV2Window,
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
pub use tree_v2::{
    DEFAULT_TREE_V2_EXPAND_ICON_SIZE, DEFAULT_TREE_V2_HEIGHT, DEFAULT_TREE_V2_INDENT,
    DEFAULT_TREE_V2_ITEM_SIZE, DEFAULT_TREE_V2_OVERSCAN, TreeV2, TreeV2CheckChangeFn,
    TreeV2CheckFn, TreeV2CheckedInfo, TreeV2CurrentChangeFn, TreeV2ExpandChangeFn,
    TreeV2FilterMethodFn, TreeV2FlatNode, TreeV2LabelColorFn, TreeV2Node, TreeV2NodeClassFn,
    TreeV2NodeClickFn, TreeV2NodeContext, TreeV2Props, TreeV2RenderContentFn,
    TreeV2ScrollAlignment, TreeV2Window, compute_tree_v2_window,
};
