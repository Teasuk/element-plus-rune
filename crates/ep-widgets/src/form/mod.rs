//! Element Plus `Form` category components (Wave 3: 16 interactive form widgets).

pub mod autocomplete;
pub mod cascader;
pub mod checkbox;
pub mod form;
pub mod input;
pub mod input_number;
pub mod input_otp;
pub mod input_tag;
pub mod mention;
pub mod radio;
pub mod rate;
pub mod select;
pub mod slider;
pub mod switch;
pub mod transfer;
pub mod upload;

pub use autocomplete::{
    AUTOCOMPLETE_ITEM_HEIGHT, AUTOCOMPLETE_LOADING_HEIGHT, AUTOCOMPLETE_MAX_HEIGHT,
    AUTOCOMPLETE_WRAP_PAD_Y, Autocomplete, AutocompleteItemRenderer, AutocompleteOpenChangeFn,
    AutocompletePart, AutocompleteSelectFn, AutocompleteSuggestion, AutocompleteTextFn,
    FetchSuggestionsFn,
};
pub use cascader::{
    CASCADER_DEFAULT_SEPARATOR, CASCADER_ITEM_HEIGHT, CASCADER_MENU_HEIGHT,
    CASCADER_MENU_MIN_WIDTH, Cascader, CascaderChangeFn, CascaderCheckedStrategy,
    CascaderExpandTrigger, CascaderFilterFn, CascaderLabelFn, CascaderMultiChangeFn,
    CascaderNode, CascaderPanel, CascaderPart,
};
pub use checkbox::{
    Checkbox, CheckboxButton, CheckboxChangeFn, CheckboxGroup, CheckboxGroupChangeFn,
    CheckboxGroupType, CheckboxOption,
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
pub use slider::{Slider, SliderMark, SliderStep, SliderValue};
pub use switch::{Switch, SwitchBeforeChangeFn, SwitchChangeFn, SwitchPart, SwitchValue};
pub use transfer::{
    DEFAULT_FILTER_HEIGHT, DEFAULT_ITEM_SIZE, DEFAULT_PANEL_BODY_HEIGHT, DEFAULT_PANEL_WIDTH,
    TRANSFER_FOOTER_HEIGHT, TRANSFER_HEADER_HEIGHT, Transfer, TransferDirection, TransferFormat,
    TransferItem, TransferKey, TransferPart, TransferTargetOrder,
};
pub use upload::{
    Upload, UploadBeforeRemoveHook, UploadBeforeUploadHook, UploadController, UploadExceedHook,
    UploadFile, UploadFileListHook, UploadFileRenderer, UploadListType, UploadPart,
    UploadPreviewHook, UploadStatus, gen_file_id, parse_accept_extensions,
};
