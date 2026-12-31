//! Element Plus `Form` category components (Wave 3 + Wave 5: all 25 interactive form widgets).

pub mod autocomplete;
pub mod cascader;
pub mod checkbox;
pub mod color_picker;
pub mod color_picker_panel;
pub mod date_picker;
pub mod date_picker_panel;
pub mod datetime_picker;
pub mod form;
pub mod input;
pub mod input_number;
pub mod input_otp;
pub mod input_tag;
pub mod mention;
pub mod radio;
pub mod rate;
pub mod select;
pub mod select_v2;
pub mod slider;
pub mod switch;
pub mod time_picker;
pub mod time_select;
pub mod transfer;
pub mod tree_select;
pub mod upload;

pub use autocomplete::{
    AUTOCOMPLETE_ITEM_HEIGHT, AUTOCOMPLETE_LOADING_HEIGHT, AUTOCOMPLETE_MAX_HEIGHT,
    AUTOCOMPLETE_WRAP_PAD_Y, Autocomplete, AutocompleteItemRenderer, AutocompleteOpenChangeFn,
    AutocompletePart, AutocompleteSelectFn, AutocompleteSuggestion, AutocompleteTextFn,
    FetchSuggestionsFn,
};
pub use cascader::{
    CASCADER_DEFAULT_OVERSCAN, CASCADER_DEFAULT_SEPARATOR, CASCADER_ITEM_HEIGHT,
    CASCADER_MENU_HEIGHT, CASCADER_MENU_MIN_WIDTH, Cascader, CascaderChangeFn,
    CascaderCheckedStrategy, CascaderExpandTrigger, CascaderFilterFn, CascaderLabelFn,
    CascaderLazyLoadFn, CascaderLazyResolve, CascaderMultiChangeFn, CascaderNode, CascaderPanel,
    CascaderPart, CascaderSuggestionItem, CascaderSuggestionItemFn, CascaderTagFn,
    CascaderTagItem, compute_cascader_window,
};
pub use checkbox::{
    Checkbox, CheckboxButton, CheckboxChangeFn, CheckboxGroup, CheckboxGroupChangeFn,
    CheckboxGroupType, CheckboxOption,
};
pub use color_picker::{
    ColorPicker, ColorPickerActiveChangeFn, ColorPickerChangeFn, ColorPickerFormat,
    ColorPickerOpenChangeFn, ColorPickerPart,
};
pub use color_picker_panel::{
    COLOR_PICKER_ALPHA_HEIGHT, COLOR_PICKER_ALPHA_WIDTH, COLOR_PICKER_HUE_HEIGHT,
    COLOR_PICKER_HUE_WIDTH, COLOR_PICKER_PANEL_PADDING, COLOR_PICKER_PANEL_WIDTH,
    COLOR_PICKER_SV_HEIGHT, COLOR_PICKER_SV_WIDTH, COLOR_PICKER_SWATCH_GAP,
    COLOR_PICKER_SWATCH_SIZE, ColorFormat, ColorPickerPanel, ColorPickerPanelChangeFn,
    ColorPickerPanelFormatFn, ColorPickerPanelPart, HsvaColor, parse_color_str,
};
pub use date_picker::{
    DatePicker, DatePickerCellInfo, DatePickerCellRendererFn, DatePickerChangeFn,
    DatePickerClearFn, DatePickerDisabledDateFn, DatePickerOpenChangeFn, DatePickerPart,
    DatePickerShortcut, DatePickerType, DatePickerValue, format_date_with_value_format,
};
// `date_picker_panel::build_date_grid` stays module-scoped to avoid collisions.
pub use date_picker_panel::{
    DATE_PICKER_PANEL_WIDTH, DATE_PICKER_RANGE_PANEL_WIDTH, DATE_PICKER_SIDEBAR_WIDTH,
    DatePickerPanel, DatePickerPanelChangeFn, DatePickerPanelDisabledFn, DatePickerPanelPart,
    DatePickerPanelShortcut, DatePickerPanelType, DatePickerPanelValue,
};
// `datetime_picker::DEFAULT_TIME_FORMAT` stays module-scoped to avoid colliding with `time_picker`.
pub use datetime_picker::{
    DEFAULT_DATE_FORMAT, DEFAULT_DATETIME_FORMAT, DEFAULT_DATETIME_WIDTH,
    DEFAULT_DATETIMERANGE_WIDTH, DateTimeChangeFn, DateTimeDisabledDateFn,
    DateTimeFormattedChangeFn, DateTimeOpenChangeFn, DateTimePicker, DateTimePickerMode,
    DateTimePickerPart, DateTimeRange, DateTimeRangeChangeFn, DateTimeRangeFormattedChangeFn,
    DateTimeShortcut, DateTimeShortcutValue, DateTimeValue, format_datetime, parse_datetime,
};
pub use form::{
    FORM_INLINE_ITEM_GAP, FORM_ITEM_ASTERISK_GAP, FORM_ITEM_ERROR_INLINE_GAP,
    FORM_ITEM_LABEL_PADDING_RIGHT, FORM_ITEM_STATUS_ICON_SIZE, Form, FormAsteriskPosition,
    FormCustomValidator, FormItem, FormItemPart, FormLabelPosition, FormLabelWidth, FormPart,
    FormRule, FormState, FormValidateFn, clear_field_error_handler,
};
pub use input::{
    Input, InputAutoSize, InputCountFn, InputFormatFn, InputPart, InputType, InputValueFn,
    PasswordIconFn, WordLimitPosition,
};
pub use input_number::{
    InputNumber, InputNumberAlign, InputNumberChangeHandler, InputNumberControlsPosition,
    InputNumberFormatterFn, InputNumberInputHandler, InputNumberParserFn, InputNumberPart,
    InputNumberValueOnClear,
};
pub use input_otp::{InputOtp, InputOtpPart, InputOtpType};
pub use input_tag::{InputTag, InputTagDelimiter, InputTagEffect, InputTagTrigger, InputTagType};
pub use mention::{
    Mention, MentionChangeFn, MentionCheckWholeFn, MentionCtx, MentionFilterFn,
    MentionLabelRenderFn, MentionOption, MentionPart, MentionSearchFn, MentionSelectFn,
    MentionType, MentionWholeRemoveFn, apply_mention_selection, default_filter_option,
    get_mention_ctx, try_whole_remove,
};
pub use radio::{
    RADIO_HEIGHT_DEFAULT, RADIO_HEIGHT_LARGE, RADIO_HEIGHT_SMALL, Radio, RadioButton, RadioGroup,
    RadioGroupType, RadioOption,
};
pub use rate::{
    DEFAULT_RATE_FILL_COLOR_HEX, DEFAULT_RATE_HIGH_THRESHOLD, DEFAULT_RATE_ICON_MARGIN,
    DEFAULT_RATE_ICON_SIZE, DEFAULT_RATE_LOW_THRESHOLD, DEFAULT_RATE_MAX,
    DEFAULT_RATE_SCORE_TEMPLATE, Rate, RateChangeHandler, RateLevels, RatePart,
    SMALL_RATE_ICON_SIZE,
};
pub use select::{
    DEFAULT_SELECT_MAX_HEIGHT, Select, SelectChangeFn, SelectCreateFn, SelectFilterFn,
    SelectMultiChangeFn, SelectOpenChangeFn, SelectOption, SelectOptionGroup, SelectOptionRenderFn,
    SelectPart, SelectSelectedRenderFn,
};
pub use select_v2::{
    DEFAULT_SELECT_V2_HEIGHT, DEFAULT_SELECT_V2_ITEM_HEIGHT, DEFAULT_SELECT_V2_OVERSCAN, SelectV2,
    SelectV2ChangeFn, SelectV2CreateFn, SelectV2FilterFn, SelectV2FitWidth, SelectV2Group,
    SelectV2LoadingRenderFn, SelectV2MultiChangeFn, SelectV2OpenChangeFn, SelectV2Option,
    SelectV2OptionRenderFn, SelectV2Part, SelectV2Props, SelectV2SelectedRenderFn,
    compute_virtual_window,
};
pub use slider::{Slider, SliderMark, SliderStep, SliderValue};
pub use switch::{Switch, SwitchBeforeChangeFn, SwitchChangeFn, SwitchPart, SwitchValue};
// `time_picker::DEFAULT_TIME_FORMAT` stays module-scoped to avoid colliding with `datetime_picker`.
pub use time_picker::{
    DEFAULT_RANGE_SEPARATOR, DisabledHoursFn, DisabledMinutesFn, DisabledSecondsFn,
    TIME_PANEL_FOOTER_HEIGHT, TIME_PANEL_WIDTH, TIME_PICKER_RANGE_WIDTH, TIME_PICKER_WIDTH,
    TIME_RANGE_PANEL_WIDTH, TIME_SPINNER_ITEM_HEIGHT, TIME_SPINNER_MAX_HEIGHT, TIME_SPINNER_PAD_Y,
    TimeChangeFn, TimeOpenChangeFn, TimePicker, TimePickerPart, TimePickerRole, TimeRangeChangeFn,
    format_time_value, parse_time_value,
};
pub use time_select::{
    DEFAULT_TIME_SELECT_END, DEFAULT_TIME_SELECT_FORMAT, DEFAULT_TIME_SELECT_MAX_HEIGHT,
    DEFAULT_TIME_SELECT_START, DEFAULT_TIME_SELECT_STEP, TimeSelect, TimeSelectChangeFn,
    TimeSelectFocusFn, TimeSelectOpenChangeFn, TimeSelectOption, TimeSelectPart,
    format_time_select_value, generate_time_select_options, parse_time_hm,
};
pub use transfer::{
    DEFAULT_FILTER_HEIGHT, DEFAULT_ITEM_SIZE, DEFAULT_PANEL_BODY_HEIGHT, DEFAULT_PANEL_WIDTH,
    TRANSFER_FOOTER_HEIGHT, TRANSFER_HEADER_HEIGHT, Transfer, TransferDirection, TransferFormat,
    TransferItem, TransferKey, TransferPart, TransferTargetOrder,
};
pub use tree_select::{
    DEFAULT_TREE_SELECT_INDENT, DEFAULT_TREE_SELECT_MAX_HEIGHT, DEFAULT_TREE_SELECT_NODE_HEIGHT,
    TreeSelect, TreeSelectChangeFn, TreeSelectFilterFn, TreeSelectFilterNodeFn, TreeSelectLoadFn,
    TreeSelectMultiChangeFn, TreeSelectNode, TreeSelectNodeContext, TreeSelectOpenChangeFn,
    TreeSelectPart, TreeSelectRenderContentFn, TreeSelectTagRenderFn,
};
pub use upload::{
    Upload, UploadBeforeRemoveHook, UploadBeforeUploadHook, UploadController, UploadExceedHook,
    UploadFile, UploadFileListHook, UploadFileRenderer, UploadListType, UploadPart,
    UploadPreviewHook, UploadStatus, gen_file_id, parse_accept_extensions,
};
