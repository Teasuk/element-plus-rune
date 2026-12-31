//! Documentation pages and shared doc chrome helpers for `ep-gallery`.

pub mod affix;
pub mod alert;
pub mod anchor;
pub mod autocomplete;
pub mod avatar;
pub mod backtop;
pub mod badge;
pub mod border;
pub mod breadcrumb;
pub mod button;
pub mod calendar;
pub mod card;
pub mod carousel;
pub mod cascader;
pub mod checkbox;
pub mod collapse;
pub mod color;
pub mod color_picker;
pub mod color_picker_panel;
pub mod config_provider;
pub mod container;
pub mod date_picker;
pub mod date_picker_panel;
pub mod datetime_picker;
pub mod descriptions;
pub mod dialog;
pub mod divider;
pub mod drawer;
pub mod dropdown;
pub mod empty;
pub mod form;
pub mod icon;
pub mod image;
pub mod infinite_scroll;
pub mod input;
pub mod input_number;
pub mod input_otp;
pub mod input_tag;
pub mod layout;
pub mod link;
pub mod loading;
pub mod mention;
pub mod menu;
pub mod message;
pub mod message_box;
pub mod notification;
pub mod overview;
pub mod page_header;
pub mod pagination;
pub mod popconfirm;
pub mod popover;
pub mod progress;
pub mod radio;
pub mod rate;
pub mod result;
pub mod scrollbar;
pub mod segmented;
pub mod select;
pub mod select_v2;
pub mod skeleton;
pub mod slider;
pub mod space;
pub mod splitter;
pub mod statistic;
pub mod steps;
pub mod switch;
pub mod table;
pub mod table_v2;
pub mod tabs;
pub mod tag;
pub mod text;
pub mod time_picker;
pub mod time_select;
pub mod timeline;
pub mod tooltip;
pub mod tour;
pub mod transfer;
pub mod transitions;
pub mod tree;
pub mod tree_select;
pub mod tree_v2;
pub mod typography;
pub mod upload;
pub mod watermark;

use element_plus_rune::basic::Button;
use element_plus_rune::prelude::*;
use rune::{El, Family, TextStyle, col, el, row, text as rune_text};

use crate::routes::{RouteMeta, find_route};
use crate::state::{GalleryShellLocale, GalleryState};

/// Static list of Wave 0 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE0_DEMOS: &[(&str, &str, &str)] = &[
    // Button (10 official Element Plus 2.14.10 examples)
    ("button", "basic", "Basic usage"),
    ("button", "disabled", "Disabled state"),
    ("button", "link", "Link button"),
    ("button", "text", "Text button"),
    ("button", "icon", "Icon button"),
    ("button", "group", "Button Group"),
    ("button", "loading", "Loading button"),
    ("button", "size", "Sizes"),
    ("button", "tag", "Tag & autoInsertSpace"),
    ("button", "custom", "Custom Color"),
    // Icon
    ("icon", "usage", "Icon sizing & spin"),
    ("icon", "catalog", "Searchable icon catalog"),
    // ConfigProvider (10 demos: 4 core + 6 official component config demos)
    ("config-provider", "usage", "Scoped Locale"),
    ("config-provider", "theme", "Nested Theme & Primary Seed"),
    ("config-provider", "size-density", "Size & DensityProfile"),
    ("config-provider", "button-config", "Scoped Button Config"),
    ("config-provider", "card", "Scoped Card Config"),
    ("config-provider", "dialog", "Scoped Dialog Config"),
    ("config-provider", "empty-values", "Global Empty Values"),
    ("config-provider", "link", "Scoped Link Config"),
    ("config-provider", "message", "Scoped Message Config"),
    ("config-provider", "table", "Scoped Table Config"),
];

/// Static list of Wave 1 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE1_DEMOS: &[(&str, &str, &str)] = &[
    // Border (3 official Element Plus 2.14.10 examples)
    ("border", "border", "Border styles"),
    ("border", "radius", "Border radius"),
    ("border", "shadow", "Shadow"),
    // Color (design token showcase)
    ("color", "main", "Main Color"),
    ("color", "secondary", "Secondary Color"),
    ("color", "neutral", "Neutral Color"),
    // Typography (3 official + 3 extended token demos)
    ("typography", "font", "Font family"),
    ("typography", "convention", "Font convention"),
    ("typography", "weights", "Font weights"),
    ("typography", "line-height", "Line height"),
    ("typography", "tabular", "Tabular numerals"),
    ("typography", "prose", "Selectable prose"),
    // Container (8 official Element Plus 2.14.10 examples)
    ("container", "layout-hm", "Header + Main"),
    ("container", "layout-hmf", "Header + Main + Footer"),
    ("container", "layout-am", "Aside + Main"),
    ("container", "layout-ham", "Header + Aside + Main"),
    ("container", "layout-hamf", "Header + Aside + Main + Footer"),
    ("container", "layout-ahm", "Aside + Header + Main"),
    ("container", "layout-ahmf", "Aside + Header + Main + Footer"),
    ("container", "example", "Example app shell"),
    // Layout (6 official Element Plus 2.14.10 examples)
    ("layout", "basic-layout", "Basic layout"),
    ("layout", "column-spacing", "Column spacing"),
    ("layout", "hybrid-layout", "Hybrid layout"),
    ("layout", "column-offset", "Column offset"),
    ("layout", "alignment", "Alignment"),
    ("layout", "responsive-layout", "Responsive layout"),
    // Link (4 official Element Plus 2.14.10 examples)
    ("link", "basic", "Basic usage"),
    ("link", "disabled", "Disabled"),
    ("link", "underline", "Underline"),
    ("link", "with-icon", "With icon"),
    // Text (5 official + 1 extended demo)
    ("text", "basic", "Basic usage"),
    ("text", "sizes", "Sizes"),
    ("text", "truncated", "Truncated"),
    ("text", "line-clamp", "Line clamp"),
    ("text", "override", "Override tag"),
    ("text", "mixed", "Mixed content"),
    // Scrollbar (6 official + 1 extended demo)
    ("scrollbar", "basic-usage", "Basic usage"),
    ("scrollbar", "max-height", "Max height"),
    ("scrollbar", "horizontal-scroll", "Horizontal scroll"),
    ("scrollbar", "always", "Always show"),
    ("scrollbar", "manual-scroll", "Manual scroll"),
    ("scrollbar", "infinite-scroll", "Infinite scroll"),
    ("scrollbar", "scroll-mask", "Scroll mask"),
    // Space (10 official Element Plus 2.14.10 examples)
    ("space", "basic", "Basic usage"),
    ("space", "vertical-layout", "Vertical layout"),
    ("space", "control-size", "Control the size"),
    ("space", "customized-size", "Customized size"),
    ("space", "auto-wrapping", "Auto wrapping"),
    ("space", "literal-type-spacer", "Literal type spacer"),
    ("space", "vnode-type-spacer", "VNode type spacer"),
    ("space", "alignment", "Alignment"),
    ("space", "fill", "Fill the container"),
    ("space", "fill-ratio", "Fill ratio"),
    // Splitter (6 official + 1 extended demo)
    ("splitter", "basic", "Basic usage"),
    ("splitter", "vertical", "Vertical layout"),
    ("splitter", "collapsible", "Collapsible"),
    ("splitter", "disable-drag", "Disable drag"),
    ("splitter", "size", "Initial size"),
    ("splitter", "nested", "Nested splitters"),
    ("splitter", "lazy", "Lazy resize"),
    // Divider (4 official Element Plus 2.14.10 examples)
    ("divider", "basic-usage", "Basic usage"),
    ("divider", "custom-content", "Custom content"),
    ("divider", "line-dashed", "Dashed line"),
    ("divider", "vertical-divider", "Vertical divider"),
    // Watermark (4 official Element Plus 2.14.10 examples)
    ("watermark", "basic", "Basic usage"),
    ("watermark", "multi-line", "Multi-line watermark"),
    ("watermark", "image", "Image watermark"),
    ("watermark", "custom", "Custom configuration"),
];

/// Static list of Wave 2 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE2_DEMOS: &[(&str, &str, &str)] = &[
    // Alert (7 official Element Plus 2.14.10 examples)
    ("alert", "basic", "Basic usage"),
    ("alert", "theme", "Theme"),
    ("alert", "close-button", "Close button"),
    ("alert", "icon", "With icon"),
    ("alert", "center", "Centered text"),
    ("alert", "description", "With description"),
    ("alert", "icon-description", "With icon and description"),
    // Dialog (12 official Element Plus 2.14.10 examples)
    ("dialog", "basic-usage", "Basic usage"),
    ("dialog", "customization-content", "Customized content"),
    ("dialog", "customization-header", "Customized header"),
    ("dialog", "nested-dialog", "Nested dialog"),
    ("dialog", "centered-content", "Centered content"),
    ("dialog", "align-center", "Align center"),
    ("dialog", "destroy-on-close", "Destroy on close"),
    ("dialog", "draggable-dialog", "Draggable dialog"),
    ("dialog", "fullscreen", "Fullscreen"),
    ("dialog", "modal", "Modal"),
    ("dialog", "events", "Events"),
    ("dialog", "custom-animation", "Custom animation"),
    // Drawer (7 official Element Plus 2.14.10 examples)
    ("drawer", "basic-usage", "Basic usage"),
    ("drawer", "no-title", "No title"),
    ("drawer", "nested-drawer", "Nested drawer"),
    ("drawer", "customization-header", "Customized header"),
    ("drawer", "customization-content", "Customized content"),
    ("drawer", "modal", "Modal"),
    ("drawer", "resizable", "Resizable"),
    // Loading (3 official Element Plus 2.14.10 examples)
    ("loading", "basic", "Basic usage"),
    ("loading", "customization", "Customization"),
    ("loading", "fullscreen", "Fullscreen"),
    // Message (7 official + 1 extended demo)
    ("message", "basic", "Basic usage"),
    ("message", "types", "Different types"),
    ("message", "closable", "Closable"),
    ("message", "plain", "Plain"),
    ("message", "grouping", "Grouping"),
    ("message", "raw-html", "Use HTML string"),
    ("message", "centered", "Centered text"),
    ("message", "placement", "Placement"),
    // MessageBox (10 official + 1 alias demo)
    ("message-box", "alert", "Alert"),
    ("message-box", "confirm", "Confirm"),
    ("message-box", "prompt", "Prompt"),
    ("message-box", "center", "Centered content"),
    ("message-box", "draggable", "Draggable"),
    ("message-box", "customized", "Customization"),
    ("message-box", "customized-icon", "Customized icon"),
    ("message-box", "distinguishable-close-cancel", "Distinguishable close and cancel"),
    ("message-box", "use-html", "Use HTML string"),
    ("message-box", "use-vnode", "Use VNode"),
    ("message-box", "use-vnode-with-action-handlers", "Use VNode with action handlers"),
    // Notification (8 official Element Plus 2.14.10 examples)
    ("notification", "basic", "Basic usage"),
    ("notification", "different-types", "Different types"),
    ("notification", "positioning", "Global positioning"),
    ("notification", "offsetting", "With offset"),
    ("notification", "no-close", "Hide close button"),
    ("notification", "progress-bar", "Progress bar"),
    ("notification", "raw-html", "Use HTML string"),
    ("notification", "use-vnode", "Use VNode"),
    // Popconfirm (4 official Element Plus 2.14.10 examples)
    ("popconfirm", "basic-usage", "Basic usage"),
    ("popconfirm", "customize", "Customize"),
    ("popconfirm", "placement", "Placement"),
    ("popconfirm", "trigger-event", "Trigger event"),
    // Popover (6 official + 1 extended demo)
    ("popover", "basic-usage", "Basic usage"),
    ("popover", "placement", "Placement"),
    ("popover", "virtual-triggering", "Virtual triggering"),
    ("popover", "nested-information", "Nested information"),
    ("popover", "nested-operation", "Nested operation"),
    ("popover", "directive-usage", "Directive usage"),
    ("popover", "effect", "Effect"),
    // Tooltip (10 official Element Plus 2.14.10 examples)
    ("tooltip", "basic", "Basic usage"),
    ("tooltip", "theme", "Theme"),
    ("tooltip", "rich-content", "Rich content"),
    ("tooltip", "html-content", "HTML content"),
    ("tooltip", "advanced-usage", "Advanced usage"),
    ("tooltip", "controlled", "Controlled"),
    ("tooltip", "animations", "Animations"),
    ("tooltip", "append-to", "Append to"),
    ("tooltip", "singleton", "Singleton"),
    ("tooltip", "virtual-trigger", "Virtual trigger"),
    // Affix (3 official Element Plus 2.14.10 examples)
    ("affix", "basic", "Basic usage"),
    ("affix", "fixed", "Fixed position"),
    ("affix", "target", "Target container"),
    // Anchor (6 official Element Plus 2.14.10 examples)
    ("anchor", "basic", "Basic usage"),
    ("anchor", "horizontal", "Horizontal mode"),
    ("anchor", "scroll", "Scroll mode"),
    ("anchor", "change", "Change event"),
    ("anchor", "underline", "Underline mode"),
    ("anchor", "affix", "Affix mode"),
    // Backtop (3 official Element Plus 2.14.10 examples)
    ("backtop", "basic", "Basic usage"),
    ("backtop", "custom", "Customizations"),
    ("backtop", "target-element", "Target element"),
    // Breadcrumb (2 official Element Plus 2.14.10 examples)
    ("breadcrumb", "basic", "Basic usage"),
    ("breadcrumb", "icon", "Icon separator"),
    // Dropdown (9 official Element Plus 2.14.10 examples)
    ("dropdown", "basic-usage", "Basic usage"),
    ("dropdown", "triggering-element", "Triggering element"),
    ("dropdown", "how-to-trigger", "How to trigger"),
    ("dropdown", "menu-hiding-behavior", "Menu hiding behavior"),
    ("dropdown", "command-event", "Command event"),
    ("dropdown", "dropdown-methods", "Dropdown methods"),
    ("dropdown", "sizes", "Sizes"),
    ("dropdown", "placements", "Placements"),
    ("dropdown", "virtual-trigger", "Virtual trigger"),
    // Menu (5 official Element Plus 2.14.10 examples)
    ("menu", "basic", "Basic usage"),
    ("menu", "left-and-right", "Left and right"),
    ("menu", "vertical", "Vertical"),
    ("menu", "collapse", "Collapse"),
    ("menu", "popper-offset", "Popper offset"),
    // PageHeader (7 official Element Plus 2.14.10 examples)
    ("page-header", "basic", "Basic usage"),
    ("page-header", "custom-icon", "Custom icon"),
    ("page-header", "no-icon", "No icon"),
    ("page-header", "breadcrumb", "Breadcrumb"),
    ("page-header", "additional-sections", "Additional sections"),
    ("page-header", "main-content", "Main content"),
    ("page-header", "complete", "Complete example"),
    // Steps (7 official Element Plus 2.14.10 examples)
    ("steps", "basic", "Basic usage"),
    ("steps", "with-status", "Step bar with status"),
    ("steps", "centered", "Center"),
    ("steps", "with-description", "With description"),
    ("steps", "with-icon", "With icon"),
    ("steps", "vertical", "Vertical step bar"),
    ("steps", "simple", "Simple step bar"),
    // Tabs (9 official Element Plus 2.14.10 examples)
    ("tabs", "basic", "Basic usage"),
    ("tabs", "card-style", "Card style"),
    ("tabs", "border-card", "Border card"),
    ("tabs", "tab-position", "Tab position"),
    ("tabs", "custom-tab", "Custom tab"),
    ("tabs", "dynamic-tabs", "Dynamic tabs"),
    ("tabs", "customized-trigger", "Customized trigger"),
    ("tabs", "customized-add-button-icon", "Customized add button icon"),
    ("tabs", "default-value", "Default value"),
];

/// Static list of Wave 3 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE3_DEMOS: &[(&str, &str, &str)] = &[
    // Autocomplete (5 official Element Plus 2.14.10 examples)
    ("autocomplete", "autocomplete", "Basic usage"),
    ("autocomplete", "autocomplete-template", "Custom template"),
    ("autocomplete", "custom-header-footer", "Custom header and footer"),
    ("autocomplete", "custom-loading", "Custom loading"),
    ("autocomplete", "remote-search", "Remote search"),
    // Cascader (18 official Element Plus 2.14.10 examples)
    ("cascader", "basic", "Basic usage"),
    ("cascader", "option-disabling", "Disabled option"),
    ("cascader", "clearable", "Clearable"),
    ("cascader", "last-level", "Display only the last level"),
    ("cascader", "multiple-selection", "Multiple selection"),
    ("cascader", "any-level", "Select any level of options"),
    ("cascader", "filterable", "Filterable"),
    ("cascader", "custom-content", "Custom option content"),
    ("cascader", "custom-suggestion-item", "Custom suggestion item"),
    ("cascader", "custom-tag", "Custom tag"),
    ("cascader", "dynamic-loading", "Dynamic loading"),
    ("cascader", "virtual-scroll", "Virtual scroll"),
    ("cascader", "panel", "Cascader panel"),
    ("cascader", "clear-icon", "Custom clear icon"),
    ("cascader", "show-checked-strategy", "Show checked strategy"),
    ("cascader", "check-on-click-node", "Check on click node"),
    ("cascader", "custom-header-footer", "Custom header and footer"),
    ("cascader", "fit-input-width", "Fit input width"),
    // Checkbox (8 official Element Plus 2.14.10 examples)
    ("checkbox", "basic", "Basic usage"),
    ("checkbox", "disabled", "Disabled state"),
    ("checkbox", "grouping", "Checkbox group"),
    ("checkbox", "intermediate", "Indeterminate"),
    ("checkbox", "limitation", "Minimum / Maximum items checked"),
    ("checkbox", "button-style", "Button style"),
    ("checkbox", "with-border", "With borders"),
    ("checkbox", "options", "Options prop"),
    // Form (9 official Element Plus 2.14.10 examples)
    ("form", "basic-form", "Basic form"),
    ("form", "inline-form", "Inline form"),
    ("form", "alignment", "Alignment"),
    ("form", "size-control", "Size control"),
    ("form", "validation", "Validation"),
    ("form", "custom-validation", "Custom validation rules"),
    ("form", "form-items", "Delete or add form items dynamically"),
    ("form", "number-validate", "Number validate"),
    ("form", "accessibility", "Accessibility"),
    // Input (13 official Element Plus 2.14.10 examples)
    ("input", "basic", "Basic usage"),
    ("input", "disabled", "Disabled"),
    ("input", "clearable", "Clearable"),
    ("input", "clear-icon", "Custom clear icon"),
    ("input", "formatter", "Formatter"),
    ("input", "password", "Password box"),
    ("input", "with-icon", "Input with icon"),
    ("input", "textarea", "Textarea"),
    ("input", "auto-sizing-textarea", "Autosize textarea"),
    ("input", "mixed-input", "Mixed input"),
    ("input", "various-size", "Sizes"),
    ("input", "length-limiting", "Limit length"),
    ("input", "count-graphemes", "Count graphemes"),
    // InputNumber (10 official Element Plus 2.14.10 examples)
    ("input-number", "basic", "Basic usage"),
    ("input-number", "disabled", "Disabled"),
    ("input-number", "steps", "Steps"),
    ("input-number", "step-strictly", "Step strictly"),
    ("input-number", "precision", "Precision"),
    ("input-number", "size", "Size"),
    ("input-number", "controlled", "Controls position"),
    ("input-number", "custom", "Custom icons"),
    ("input-number", "formatter", "Formatter"),
    ("input-number", "with-prefix-suffix", "With prefix and suffix"),
    // InputOtp (8 official Element Plus 2.14.10 examples)
    ("input-otp", "basic", "Basic usage"),
    ("input-otp", "custom-length", "Custom length"),
    ("input-otp", "types", "Types"),
    ("input-otp", "sizes", "Sizes"),
    ("input-otp", "disabled", "Disabled"),
    ("input-otp", "mask", "Mask"),
    ("input-otp", "separator", "Separator"),
    ("input-otp", "validator", "Validator"),
    // InputTag (12 official Element Plus 2.14.10 examples)
    ("input-tag", "basic", "Basic usage"),
    ("input-tag", "max", "Maximum tags"),
    ("input-tag", "tag", "Custom tag"),
    ("input-tag", "draggable", "Draggable"),
    ("input-tag", "delimiter", "Delimiter"),
    ("input-tag", "trigger", "Trigger"),
    ("input-tag", "size", "Size"),
    ("input-tag", "disabled", "Disabled"),
    ("input-tag", "clearable", "Clearable"),
    ("input-tag", "clear-icon", "Custom clear icon"),
    ("input-tag", "prefix-suffix", "Prefix and suffix"),
    ("input-tag", "collapse", "Collapse tags"),
    // Mention (8 official Element Plus 2.14.10 examples)
    ("mention", "basic", "Basic usage"),
    ("mention", "textarea", "Textarea"),
    ("mention", "prefix", "Custom trigger prefix"),
    ("mention", "whole", "Whole"),
    ("mention", "label", "Custom label"),
    ("mention", "loading", "Loading"),
    ("mention", "form", "Form"),
    ("mention", "props", "Props"),
    // Radio (6 official Element Plus 2.14.10 examples)
    ("radio", "basic-usage", "Basic usage"),
    ("radio", "disabled", "Disabled"),
    ("radio", "radio-group", "Radio button group"),
    ("radio", "radio-button", "Button style"),
    ("radio", "with-borders", "With borders"),
    ("radio", "options", "Options prop"),
    // Rate (7 official Element Plus 2.14.10 examples)
    ("rate", "basic-usage", "Basic usage"),
    ("rate", "sizes", "Sizes"),
    ("rate", "allow-half", "Allow half"),
    ("rate", "text", "With text"),
    ("rate", "clearable", "Clearable"),
    ("rate", "more-icons", "More icons"),
    ("rate", "readonly", "Read-only"),
    // Select (19 official Element Plus 2.14.10 examples)
    ("select", "basic-usage", "Basic usage"),
    ("select", "disabled-option", "Disabled option"),
    ("select", "disabled", "Disabled"),
    ("select", "clearable", "Clearable"),
    ("select", "multiple", "Multiple"),
    ("select", "custom-template", "Custom template"),
    ("select", "custom-header", "Custom header"),
    ("select", "custom-footer", "Custom footer"),
    ("select", "grouping", "Grouping"),
    ("select", "filterable", "Filterable"),
    ("select", "allow-create", "Allow create"),
    ("select", "remote-search", "Remote search"),
    ("select", "custom-loading", "Custom loading"),
    ("select", "custom-tag", "Custom tag"),
    ("select", "custom-label", "Custom label"),
    ("select", "empty-values", "Empty values"),
    ("select", "value-key", "Value key"),
    ("select", "size", "Size"),
    ("select", "options", "Options prop"),
    // Slider (9 official Element Plus 2.14.10 examples)
    ("slider", "basic-usage", "Basic usage"),
    ("slider", "discrete-values", "Discrete values"),
    ("slider", "slider-with-input-box", "Slider with input box"),
    ("slider", "range-selection", "Range selection"),
    ("slider", "vertical-mode", "Vertical mode"),
    ("slider", "show-marks", "Show marks"),
    ("slider", "placement", "Tooltip placement"),
    ("slider", "sizes", "Sizes"),
    ("slider", "restrict-value", "Restrict value"),
    // Switch (10 official Element Plus 2.14.10 examples)
    ("switch", "basic", "Basic usage"),
    ("switch", "sizes", "Sizes"),
    ("switch", "text-description", "Text description"),
    ("switch", "custom-icons", "Custom icons"),
    ("switch", "extended-value-types", "Extended value types"),
    ("switch", "disabled", "Disabled"),
    ("switch", "loading", "Loading"),
    ("switch", "prevent-switching", "Prevent switching"),
    ("switch", "custom-action-icon", "Custom action icon"),
    ("switch", "custom-action-slot", "Custom action slot"),
    // Transfer (6 official + 1 extended demo)
    ("transfer", "basic", "Basic usage"),
    ("transfer", "filterable", "Filterable"),
    ("transfer", "customizable", "Customizable"),
    ("transfer", "empty-content", "Empty content"),
    ("transfer", "prop-alias", "Prop alias"),
    ("transfer", "target-order", "Target order"),
    ("transfer", "virtual-scroll", "Virtual scroll"),
    // Upload (10 official Element Plus 2.14.10 examples)
    ("upload", "basic", "Basic usage"),
    ("upload", "limit-cover", "Limit and cover"),
    ("upload", "avatar", "Avatar"),
    ("upload", "photo-wall", "Photo wall"),
    ("upload", "custom-thumbnail", "Custom thumbnail"),
    ("upload", "file-list-with-thumbnail", "File list with thumbnail"),
    ("upload", "file-list", "File list"),
    ("upload", "drag-and-drop", "Drag and drop"),
    ("upload", "manual", "Manual upload"),
    ("upload", "directory", "Directory upload"),
];

/// Static list of Wave 4 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE4_DEMOS: &[(&str, &str, &str)] = &[
    // Avatar (5 official Element Plus 2.14.10 examples)
    ("avatar", "basic", "Basic usage"),
    ("avatar", "types", "Types"),
    ("avatar", "fit", "How the image fit its container"),
    ("avatar", "fallback", "Fallback"),
    ("avatar", "group", "Avatar Group"),
    // Badge (5 official Element Plus 2.14.10 examples)
    ("badge", "basic", "Basic usage"),
    ("badge", "max", "Max value"),
    ("badge", "customize", "Customizations"),
    ("badge", "dot", "Little red dot"),
    ("badge", "offset", "Offset"),
    // Card (4 official Element Plus 2.14.10 examples)
    ("card", "basic", "Basic usage"),
    ("card", "simple", "Simple card"),
    ("card", "with-images", "With images"),
    ("card", "shadow", "Shadow"),
    // Carousel (7 official Element Plus 2.14.10 examples)
    ("carousel", "basic", "Basic usage"),
    ("carousel", "arrows", "Arrows"),
    ("carousel", "indicator", "Indicator"),
    ("carousel", "card", "Card mode"),
    ("carousel", "vertical", "Vertical layout"),
    ("carousel", "motion-blur", "Motion blur"),
    ("carousel", "auto-height", "Auto height"),
    // Collapse (6 official Element Plus 2.14.10 examples)
    ("collapse", "basic", "Basic usage"),
    ("collapse", "accordion", "Accordion"),
    ("collapse", "custom-icon-position", "Custom icon position"),
    ("collapse", "custom-icon", "Custom icon"),
    ("collapse", "customization", "Custom title"),
    ("collapse", "prevent-collapsing", "Prevent collapsing"),
    // Descriptions (5 official Element Plus 2.14.10 examples)
    ("descriptions", "basic-usage", "Basic usage"),
    ("descriptions", "sizes", "Sizes"),
    ("descriptions", "vertical-list", "Vertical list"),
    ("descriptions", "rowspan", "Rowspan"),
    ("descriptions", "customized-style", "Customized style"),
    // Empty (4 official Element Plus 2.14.10 examples)
    ("empty", "basic-usage", "Basic usage"),
    ("empty", "custom-image", "Custom image"),
    ("empty", "image-size", "Image size"),
    ("empty", "bottom-content", "Bottom content"),
    // Image (9 official Element Plus 2.14.10 examples)
    ("image", "basic-usage", "Basic usage"),
    ("image", "placeholder", "Placeholder"),
    ("image", "load-failed", "Load failed"),
    ("image", "lazy-load", "Lazy load"),
    ("image", "image-preview", "Image preview"),
    ("image", "manually-preview", "Manually preview"),
    ("image", "custom-progress", "Custom progress"),
    ("image", "custom-toolbar", "Custom toolbar"),
    ("image", "viewer-placeholder", "Viewer placeholder"),
    // InfiniteScroll (2 official Element Plus 2.14.10 examples)
    ("infinite-scroll", "basic", "Basic usage"),
    ("infinite-scroll", "disable-loading", "Disable loading"),
    // Pagination (6 official Element Plus 2.14.10 examples)
    ("pagination", "basic-usage", "Basic usage"),
    ("pagination", "number-of-pagers", "Number of pagers"),
    ("pagination", "background-color", "Buttons with background color"),
    ("pagination", "small-pagination", "Small pagination"),
    ("pagination", "auto-hide-pagination", "Hide pagination when there is only one page"),
    ("pagination", "more-elements", "More elements"),
    // Progress (8 official Element Plus 2.14.10 examples)
    ("progress", "linear-progress-bar", "Linear progress bar"),
    ("progress", "internal-percentage", "Internal percentage"),
    ("progress", "custom-color", "Custom color"),
    ("progress", "circular-progress-bar", "Circular progress bar"),
    ("progress", "dashboard-progress-bar", "Dashboard progress bar"),
    ("progress", "customized-content", "Customized content"),
    ("progress", "indeterminate-progress", "Indeterminate progress"),
    ("progress", "striped-progress", "Striped progress"),
    // Result (2 official Element Plus 2.14.10 examples)
    ("result", "basic-usage", "Basic usage"),
    ("result", "customized-content", "Customized content"),
    // Segmented (7 official Element Plus 2.14.10 examples)
    ("segmented", "basic", "Basic usage"),
    ("segmented", "disabled", "Disabled"),
    ("segmented", "block", "Block segmented"),
    ("segmented", "custom-content", "Custom content"),
    ("segmented", "custom-direction", "Custom direction"),
    ("segmented", "custom-style", "Custom style"),
    ("segmented", "props", "Props"),
    // Skeleton (9 official Element Plus 2.14.10 examples)
    ("skeleton", "basic-usage", "Basic usage"),
    ("skeleton", "configurable-rows", "Configurable rows"),
    ("skeleton", "animation", "Animation"),
    ("skeleton", "customized-template", "Customized template"),
    ("skeleton", "loading-state", "Loading state"),
    ("skeleton", "rendering-with-data", "Rendering with data"),
    ("skeleton", "avoiding-rendering-bouncing", "Avoiding rendering bouncing"),
    ("skeleton", "initial-rendering-loading", "Initial rendering loading"),
    ("skeleton", "leading-trailing-without-bouncing", "Leading & trailing without bouncing"),
    // Statistic (3 official + 1 extended demo)
    ("statistic", "basic", "Basic usage"),
    ("statistic", "countdown", "Countdown"),
    ("statistic", "card", "Statistic card"),
    ("statistic", "formatting", "Formatting"),
    // Table (25 official Element Plus 2.14.10 examples)
    ("table", "basic", "Basic table"),
    ("table", "striped", "Table with striped rows"),
    ("table", "with-border", "Table with border"),
    ("table", "with-status", "Table with status"),
    ("table", "fixed-header", "Table with fixed header"),
    ("table", "fixed-column", "Table with fixed column"),
    ("table", "fixed-column-and-header", "Fixed columns and header"),
    ("table", "fixed-header-with-fluid-header", "Fluid height"),
    ("table", "grouping-header", "Grouping table head"),
    ("table", "fixed-column-and-group-header", "Fixed column and group header"),
    ("table", "single-select", "Single select"),
    ("table", "multi-select", "Multiple select"),
    ("table", "sort", "Sorting"),
    ("table", "filter", "Filter"),
    ("table", "custom-column", "Custom column template"),
    ("table", "custom-header", "Table with custom header"),
    ("table", "expandable-row", "Expandable row"),
    ("table", "tree-and-lazy", "Tree data and lazy mode"),
    ("table", "check-strictly", "Check strictly"),
    ("table", "summary", "Summary row"),
    ("table", "rowspan-and-colspan", "Rowspan and colspan"),
    ("table", "custom-index", "Custom index"),
    ("table", "show-overflow-tooltip", "Show overflow tooltip"),
    ("table", "tooltip-formatter", "Tooltip formatter"),
    ("table", "table-layout", "Table layout"),
    // Tag (7 official Element Plus 2.14.10 examples)
    ("tag", "basic", "Basic usage"),
    ("tag", "removable", "Removable tag"),
    ("tag", "editable", "Edit dynamically"),
    ("tag", "theme", "Theme"),
    ("tag", "sizes", "Sizes"),
    ("tag", "rounded", "Rounded"),
    ("tag", "checkable", "Checkable tag"),
    // Timeline (6 official Element Plus 2.14.10 examples)
    ("timeline", "basic", "Basic usage"),
    ("timeline", "custom-node", "Custom node"),
    ("timeline", "custom-timestamp", "Custom timestamp"),
    ("timeline", "center", "Centered"),
    ("timeline", "mode", "Mode"),
    ("timeline", "reverse", "Reverse"),
    // Tour (6 official Element Plus 2.14.10 examples)
    ("tour", "basic", "Basic usage"),
    ("tour", "non-modal", "Non-modal"),
    ("tour", "placement", "Placement"),
    ("tour", "mask", "Mask"),
    ("tour", "indicator", "Indicator"),
    ("tour", "target", "Target"),
    // Tree (12 official Element Plus 2.14.10 examples)
    ("tree", "basic", "Basic usage"),
    ("tree", "selectable", "Selectable"),
    ("tree", "custom-leaf", "Custom leaf"),
    ("tree", "multiple-times-load", "Multiple times load"),
    ("tree", "disabled", "Disabled"),
    ("tree", "default-state", "Default expanded and default checked"),
    ("tree", "checking-tree", "Checking tree"),
    ("tree", "customized-node", "Customized node content"),
    ("tree", "custom-node-class", "Custom node class"),
    ("tree", "filtering", "Filtering"),
    ("tree", "accordion", "Accordion"),
    ("tree", "draggable", "Draggable"),
];

/// Static list of Wave 5 interactive demos `(slug, demo_id, title)` for `--list-demos` & `--demo`.
pub const WAVE5_DEMOS: &[(&str, &str, &str)] = &[
    // Calendar (5 official Element Plus 2.14.10 examples)
    ("calendar", "basic", "Basic"),
    ("calendar", "customize", "Custom Content"),
    ("calendar", "range", "Range"),
    ("calendar", "header", "Custom Header"),
    ("calendar", "controller-type", "Controller Type"),
    // ColorPickerPanel (5 official Element Plus 2.14.10 examples)
    ("color-picker-panel", "basic", "Basic usage"),
    ("color-picker-panel", "alpha", "Alpha"),
    ("color-picker-panel", "predefined-color", "Predefined colors"),
    ("color-picker-panel", "disabled", "Disabled"),
    ("color-picker-panel", "border", "No border"),
    // ColorPicker (4 official Element Plus 2.14.10 examples)
    ("color-picker", "basic", "Basic usage"),
    ("color-picker", "alpha", "Alpha"),
    ("color-picker", "predefined-color", "Predefined colors"),
    ("color-picker", "sizes", "Sizes"),
    // DatePickerPanel (4 official Element Plus 2.14.10 examples)
    ("date-picker-panel", "basic", "Basic usage"),
    ("date-picker-panel", "all-types", "All types"),
    ("date-picker-panel", "border", "No border"),
    ("date-picker-panel", "disabled", "Disabled"),
    // DatePicker (13 official Element Plus 2.14.10 examples)
    ("date-picker", "enter-date", "Enter Date"),
    ("date-picker", "other-measurements", "Other measurements"),
    ("date-picker", "date-range", "Date Range"),
    ("date-picker", "single-panel", "Single panel"),
    ("date-picker", "month-range", "Month Range"),
    ("date-picker", "quarter-range", "Quarter Range"),
    ("date-picker", "year-range", "Year Range"),
    ("date-picker", "default-value", "Default Value"),
    ("date-picker", "date-formats", "Date Formats"),
    ("date-picker", "custom-content", "Custom content"),
    ("date-picker", "default-time", "Default Time"),
    ("date-picker", "custom-prefix-icon", "Custom prefix icon"),
    ("date-picker", "custom-icon", "Custom icon"),
    // DateTimePicker (7 official Element Plus 2.14.10 examples)
    ("datetime-picker", "date-and-time", "Date and time"),
    ("datetime-picker", "date-and-time-range", "Date and time range"),
    ("datetime-picker", "single-panel", "Single panel"),
    ("datetime-picker", "default-time", "Default time"),
    ("datetime-picker", "date-and-time-formats", "Date and time formats"),
    ("datetime-picker", "date-and-time-formats-panel", "Date and time formats panel"),
    ("datetime-picker", "custom-icon", "Custom icon"),
    // SelectV2 (20 official Element Plus 2.14.10 examples)
    ("select-v2", "basic-usage", "Basic usage"),
    ("select-v2", "disabled", "Disabled"),
    ("select-v2", "clearable", "Clearable"),
    ("select-v2", "multiple", "Multiple"),
    ("select-v2", "hide-extra-tags", "Hide extra tags"),
    ("select-v2", "grouping", "Grouping"),
    ("select-v2", "filterable", "Filterable"),
    ("select-v2", "allow-create", "Allow create"),
    ("select-v2", "remote-search", "Remote search"),
    ("select-v2", "customized-option", "Customized option"),
    ("select-v2", "custom-header", "Custom header"),
    ("select-v2", "custom-footer", "Custom footer"),
    ("select-v2", "custom-loading", "Custom loading"),
    ("select-v2", "custom-tag", "Custom tag"),
    ("select-v2", "custom-label", "Custom label"),
    ("select-v2", "custom-width", "Custom width"),
    ("select-v2", "empty-values", "Empty values"),
    ("select-v2", "props", "Props"),
    ("select-v2", "size", "Size"),
    ("select-v2", "use-valueKey", "Use valueKey"),
    // TableV2 (23 official Element Plus 2.14.10 examples)
    ("table-v2", "basic", "Basic"),
    ("table-v2", "auto-resizer", "AutoResizer"),
    ("table-v2", "fixed-columns", "Fixed columns"),
    ("table-v2", "grouping-header", "Grouping header"),
    ("table-v2", "filter", "Filter"),
    ("table-v2", "sort", "Sort"),
    ("table-v2", "controlled-sort", "Controlled sort"),
    ("table-v2", "selection", "Selection"),
    ("table-v2", "inline-editing", "Inline editing"),
    ("table-v2", "cell-templating", "Cell templating"),
    ("table-v2", "row-class", "Row class"),
    ("table-v2", "colspan", "Colspan"),
    ("table-v2", "rowspan", "Rowspan"),
    ("table-v2", "spans", "Spans"),
    ("table-v2", "sticky-rows", "Sticky rows"),
    ("table-v2", "tree-data", "Tree data"),
    ("table-v2", "detailed-view", "Detailed view"),
    ("table-v2", "dynamic-height", "Dynamic height"),
    ("table-v2", "footer", "Footer"),
    ("table-v2", "empty", "Empty"),
    ("table-v2", "overlay", "Overlay"),
    ("table-v2", "manual-scroll", "Manual scroll"),
    ("table-v2", "cross-hovering", "Cross hovering"),
    // TimePicker (3 official Element Plus 2.14.10 examples)
    ("time-picker", "basic", "Arbitrary time picker"),
    ("time-picker", "limit-range", "Limit the time range"),
    ("time-picker", "range", "Arbitrary time range"),
    // TimeSelect (3 official Element Plus 2.14.10 examples)
    ("time-select", "basic", "Time select"),
    ("time-select", "time-formats", "Time formats"),
    ("time-select", "time-range", "Time range"),
    // TreeSelect (8 official Element Plus 2.14.10 examples)
    ("tree-select", "basic", "Basic usage"),
    ("tree-select", "check-strictly", "Check strictly"),
    ("tree-select", "disabled", "Disabled"),
    ("tree-select", "filterable", "Filterable"),
    ("tree-select", "lazy", "Lazy"),
    ("tree-select", "multiple", "Multiple"),
    ("tree-select", "node-key", "Node key"),
    ("tree-select", "slots", "Slots"),
    // TreeV2 (8 official Element Plus 2.14.10 examples)
    ("tree-v2", "basic", "Basic usage"),
    ("tree-v2", "selectable", "Selectable"),
    ("tree-v2", "disabled", "Disabled"),
    ("tree-v2", "default-state", "Default state"),
    ("tree-v2", "custom-node", "Custom node"),
    ("tree-v2", "custom-icon", "Custom icon"),
    ("tree-v2", "custom-node-class", "Custom node class"),
    ("tree-v2", "filter", "Filter"),
];

/// Official Element Plus `2.14.10` `transitions` demos (isolated parity targets; not a nav route).
pub const TRANSITIONS_DEMOS: &[(&str, &str, &str)] = &[
    ("transitions", "collapse", "Collapse transition"),
    ("transitions", "fade", "Fade transition"),
    ("transitions", "zoom", "Zoom transition"),
];

/// Returns all `(slug, id, title)` demo descriptors.
pub fn collect_all_demos() -> Vec<(String, String, String)> {
    WAVE0_DEMOS
        .iter()
        .chain(WAVE1_DEMOS.iter())
        .chain(WAVE2_DEMOS.iter())
        .chain(WAVE3_DEMOS.iter())
        .chain(WAVE4_DEMOS.iter())
        .chain(WAVE5_DEMOS.iter())
        .chain(TRANSITIONS_DEMOS.iter())
        .map(|&(slug, id, title)| (slug.to_owned(), id.to_owned(), title.to_owned()))
        .collect()
}

/// Finds the component slug owning `target_id` without rendering any widget tree.
pub fn find_demo_slug(target_id: &str) -> Option<String> {
    if let Some((slug, _)) = target_id.split_once('/') {
        if slug.eq_ignore_ascii_case("transitions") {
            return Some("transitions".to_owned());
        }
        return find_route(slug).map(|r| r.slug.to_owned());
    }
    WAVE0_DEMOS
        .iter()
        .chain(WAVE1_DEMOS.iter())
        .chain(WAVE2_DEMOS.iter())
        .chain(WAVE3_DEMOS.iter())
        .chain(WAVE4_DEMOS.iter())
        .chain(WAVE5_DEMOS.iter())
        .chain(TRANSITIONS_DEMOS.iter())
        .find(|&&(_, id, _)| id.eq_ignore_ascii_case(target_id))
        .map(|&(slug, _, _)| slug.to_owned())
}

/// Dispatches the active route to its interactive Wave 0–5 page or scheduled roadmap status card.
pub fn render_route(s: &GalleryState, cx: &UiCtx) -> El {
    let route = find_route(&s.active_route).unwrap_or(&crate::routes::ALL_ROUTES[0]);
    if let Some(target_id) = s.isolate_demo.as_deref() {
        if s.isolate_slug.as_deref() == Some("transitions") {
            return render_isolated_transitions(target_id, cx);
        }
        return render_isolated_demo(route, target_id, s, cx);
    }
    match route.slug {
        "overview" => overview::render(s, cx),
        "button" => button::render(route, s, cx),
        "border" => border::render(route, s, cx),
        "color" => color::render(route, s, cx),
        "typography" => typography::render(route, s, cx),
        "container" => container::render(route, s, cx),
        "layout" => layout::render(route, s, cx),
        "link" => link::render(route, s, cx),
        "text" => text::render(route, s, cx),
        "scrollbar" => scrollbar::render(route, s, cx),
        "space" => space::render(route, s, cx),
        "splitter" => splitter::render(route, s, cx),
        "divider" => divider::render(route, s, cx),
        "watermark" => watermark::render(route, s, cx),
        "icon" => icon::render(route, s, cx),
        "config-provider" => config_provider::render(route, s, cx),
        "alert" => alert::render(route, s, cx),
        "dialog" => dialog::render(route, s, cx),
        "drawer" => drawer::render(route, s, cx),
        "loading" => loading::render(route, s, cx),
        "message" => message::render(route, s, cx),
        "message-box" => message_box::render(route, s, cx),
        "notification" => notification::render(route, s, cx),
        "popconfirm" => popconfirm::render(route, s, cx),
        "popover" => popover::render(route, s, cx),
        "tooltip" => tooltip::render(route, s, cx),
        "affix" => affix::render(route, s, cx),
        "anchor" => anchor::render(route, s, cx),
        "backtop" => backtop::render(route, s, cx),
        "breadcrumb" => breadcrumb::render(route, s, cx),
        "dropdown" => dropdown::render(route, s, cx),
        "menu" => menu::render(route, s, cx),
        "page-header" => page_header::render(route, s, cx),
        "steps" => steps::render(route, s, cx),
        "tabs" => tabs::render(route, s, cx),
        "autocomplete" => autocomplete::render(route, s, cx),
        "cascader" => cascader::render(route, s, cx),
        "checkbox" => checkbox::render(route, s, cx),
        "form" => form::render(route, s, cx),
        "input" => input::render(route, s, cx),
        "input-number" => input_number::render(route, s, cx),
        "input-tag" => input_tag::render(route, s, cx),
        "input-otp" => input_otp::render(route, s, cx),
        "mention" => mention::render(route, s, cx),
        "radio" => radio::render(route, s, cx),
        "rate" => rate::render(route, s, cx),
        "select" => select::render(route, s, cx),
        "slider" => slider::render(route, s, cx),
        "switch" => switch::render(route, s, cx),
        "transfer" => transfer::render(route, s, cx),
        "upload" => upload::render(route, s, cx),
        "avatar" => avatar::render(route, s, cx),
        "badge" => badge::render(route, s, cx),
        "card" => card::render(route, s, cx),
        "carousel" => carousel::render(route, s, cx),
        "collapse" => collapse::render(route, s, cx),
        "descriptions" => descriptions::render(route, s, cx),
        "empty" => empty::render(route, s, cx),
        "image" => image::render(route, s, cx),
        "infinite-scroll" => infinite_scroll::render(route, s, cx),
        "pagination" => pagination::render(route, s, cx),
        "progress" => progress::render(route, s, cx),
        "result" => result::render(route, s, cx),
        "segmented" => segmented::render(route, s, cx),
        "skeleton" => skeleton::render(route, s, cx),
        "statistic" => statistic::render(route, s, cx),
        "table" => table::render(route, s, cx),
        "tag" => tag::render(route, s, cx),
        "timeline" => timeline::render(route, s, cx),
        "tour" => tour::render(route, s, cx),
        "tree" => tree::render(route, s, cx),
        "calendar" => calendar::page(cx),
        "color-picker" => color_picker::page(cx),
        "color-picker-panel" => color_picker_panel::page(cx),
        "date-picker" => date_picker::page(cx),
        "date-picker-panel" => date_picker_panel::render(route, s, cx),
        "datetime-picker" => datetime_picker::page(cx),
        "select-v2" => select_v2::page(cx),
        "table-v2" => table_v2::page(cx),
        "time-picker" => time_picker::page(cx),
        "time-select" => time_select::page(cx),
        "tree-select" => tree_select::page(cx),
        "tree-v2" => tree_v2::page(cx),
        _ => render_planned_page(route, cx),
    }
}

fn render_isolated_transitions(demo_id: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let content = transitions::render_demo(demo_id, cx).unwrap_or_else(|| {
        render_planned_page(&crate::routes::ALL_ROUTES[0], cx)
    });
    col()
        .key("parity-root")
        .w_full()
        .min_w(0.0)
        .padding(24.0)
        .fill(theme.bg_color)
        .child(content)
}

fn render_isolated_demo(route: &RouteMeta, demo_id: &str, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let content = match route.slug {
        "button" => button::render_demo(demo_id, s, cx),
        "border" => border::render_demo(demo_id, s, cx),
        "color" => color::render_demo(demo_id, s, cx),
        "typography" => typography::render_demo(demo_id, s, cx),
        "container" => container::render_demo(demo_id, s, cx),
        "layout" => layout::render_demo(demo_id, s, cx),
        "link" => link::render_demo(demo_id, s, cx),
        "text" => text::render_demo(demo_id, s, cx),
        "scrollbar" => scrollbar::render_demo(demo_id, s, cx),
        "space" => space::render_demo(demo_id, s, cx),
        "splitter" => splitter::render_demo(demo_id, s, cx),
        "divider" => divider::render_demo(demo_id, s, cx),
        "watermark" => watermark::render_demo(demo_id, s, cx),
        "icon" => icon::render_demo(demo_id, s, cx),
        "config-provider" => config_provider::render_demo(demo_id, s, cx),
        "alert" => alert::render_demo(demo_id, s, cx),
        "dialog" => dialog::render_demo(demo_id, s, cx),
        "drawer" => drawer::render_demo(demo_id, s, cx),
        "loading" => loading::render_demo(demo_id, s, cx),
        "message" => message::render_demo(demo_id, s, cx),
        "message-box" => message_box::render_demo(demo_id, s, cx),
        "notification" => notification::render_demo(demo_id, s, cx),
        "popconfirm" => popconfirm::render_demo(demo_id, s, cx),
        "popover" => popover::render_demo(demo_id, s, cx),
        "tooltip" => tooltip::render_demo(demo_id, s, cx),
        "affix" => affix::render_demo(demo_id, s, cx),
        "anchor" => anchor::render_demo(demo_id, s, cx),
        "backtop" => backtop::render_demo(demo_id, s, cx),
        "breadcrumb" => breadcrumb::render_demo(demo_id, s, cx),
        "dropdown" => dropdown::render_demo(demo_id, s, cx),
        "menu" => menu::render_demo(demo_id, s, cx),
        "page-header" => page_header::render_demo(demo_id, s, cx),
        "steps" => steps::render_demo(demo_id, s, cx),
        "tabs" => tabs::render_demo(demo_id, s, cx),
        "autocomplete" => autocomplete::render_demo(demo_id, s, cx),
        "cascader" => cascader::render_demo(demo_id, s, cx),
        "checkbox" => checkbox::render_demo(demo_id, s, cx),
        "form" => form::render_demo(demo_id, s, cx),
        "input" => input::render_demo(demo_id, s, cx),
        "input-number" => input_number::render_demo(demo_id, s, cx),
        "input-tag" => input_tag::render_demo(demo_id, s, cx),
        "input-otp" => input_otp::render_demo(demo_id, s, cx),
        "mention" => mention::render_demo(demo_id, s, cx),
        "radio" => radio::render_demo(demo_id, s, cx),
        "rate" => rate::render_demo(demo_id, s, cx),
        "select" => select::render_demo(demo_id, s, cx),
        "slider" => slider::render_demo(demo_id, s, cx),
        "switch" => switch::render_demo(demo_id, s, cx),
        "transfer" => transfer::render_demo(demo_id, s, cx),
        "upload" => upload::render_demo(demo_id, s, cx),
        "avatar" => avatar::render_demo(demo_id, s, cx),
        "badge" => badge::render_demo(demo_id, s, cx),
        "card" => card::render_demo(demo_id, s, cx),
        "carousel" => carousel::render_demo(demo_id, s, cx),
        "collapse" => collapse::render_demo(demo_id, s, cx),
        "descriptions" => descriptions::render_demo(demo_id, s, cx),
        "empty" => empty::render_demo(demo_id, s, cx),
        "image" => image::render_demo(demo_id, s, cx),
        "infinite-scroll" => infinite_scroll::render_demo(demo_id, s, cx),
        "pagination" => pagination::render_demo(demo_id, s, cx),
        "progress" => progress::render_demo(demo_id, s, cx),
        "result" => result::render_demo(demo_id, s, cx),
        "segmented" => segmented::render_demo(demo_id, s, cx),
        "skeleton" => skeleton::render_demo(demo_id, s, cx),
        "statistic" => statistic::render_demo(demo_id, s, cx),
        "table" => table::render_demo(demo_id, s, cx),
        "tag" => tag::render_demo(demo_id, s, cx),
        "timeline" => timeline::render_demo(demo_id, s, cx),
        "tour" => tour::render_demo(demo_id, s, cx),
        "tree" => tree::render_demo(demo_id, s, cx),
        "calendar" => calendar::render_demo(demo_id, cx),
        "color-picker" => color_picker::render_demo(demo_id, cx),
        "color-picker-panel" => color_picker_panel::render_demo(demo_id, cx),
        "date-picker" => date_picker::render_demo(demo_id, cx),
        "date-picker-panel" => date_picker_panel::render_demo(demo_id, s, cx),
        "datetime-picker" => datetime_picker::render_demo(demo_id, cx),
        "select-v2" => select_v2::render_demo(demo_id, cx),
        "table-v2" => table_v2::render_demo(demo_id, cx),
        "time-picker" => time_picker::render_demo(demo_id, cx),
        "time-select" => time_select::render_demo(demo_id, cx),
        "tree-select" => tree_select::render_demo(demo_id, cx),
        "tree-v2" => tree_v2::render_demo(demo_id, cx),
        _ => None,
    }
    .unwrap_or_else(|| render_planned_page(route, cx));

    col()
        .key("parity-root")
        .w_full()
        .min_w(0.0)
        .padding(24.0)
        .fill(theme.bg_color)
        .child(content)
}

/// Reusable selectable documentation header for component pages.
pub fn doc_header(route: &RouteMeta, subtitle: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);
    let title = if is_zh {
        format!("{} {}", route.en, route.zh)
    } else {
        route.en.to_owned()
    };
    let mut badges = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            route.category.label(is_zh),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(pill_badge(
            route.wave.label(),
            if route.is_live() {
                theme.success.light_9
            } else {
                theme.info.light_9
            },
            if route.is_live() {
                theme.success.base
            } else {
                theme.info.base
            },
            Some(if route.is_live() {
                theme.success.light_5
            } else {
                theme.info.light_5
            }),
            cx,
        ));
    if let Some(since) = route.since {
        badges = badges.child(pill_badge(
            &format!("EP {since}+"),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));
    }

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(
                    rune_text(title)
                        .font(theme.heading(2))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(badges),
        )
        .child(
            rune_text(subtitle.to_owned())
                .w_full()
                .min_w(0.0)
                .font(theme.font_base())
                .color(theme.text_color_regular)
                .wrap()
                .selectable(true)
                .selection_color(sel_tint),
        )
}

/// Reusable compact pill badge (non-clickable indicator).
pub fn pill_badge(
    label: &str,
    bg: rune::Color,
    fg: rune::Color,
    border: Option<rune::Color>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let mut node = row()
        .w_fit()
        .h(22.0)
        .px(8.0)
        .center()
        .radius(theme.border_radius_base)
        .fill(bg)
        .child(
            rune_text(label.to_owned())
                .font(theme.font_extra_small())
                .color(fg),
        );
    if let Some(bc) = border {
        node = node.border(1.0, bc);
    }
    node
}

/// Standard Element Plus documentation demo card (`4px` radius, `1px` `border_color_lighter`).
pub fn demo_card(key: &str, title: &str, description: &str, body: El, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    col()
        .key(key.to_owned())
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(4.0)
                .selection_group(true)
                .child(
                    rune_text(title.to_owned())
                        .font(theme.heading(4))
                        .color(theme.text_color_primary)
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    rune_text(description.to_owned())
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(if theme.screens().is_mobile() { 14.0 } else { 20.0 })
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .child(body),
        )
}

/// Selectable API table row `(name, description, type_expr, default_val)`.
pub struct ApiRow {
    pub name: &'static str,
    pub desc: &'static str,
    pub ty: &'static str,
    pub default: &'static str,
}

/// Selectable Element Plus API table matching official doc table styling.
pub fn api_table(title: &str, rows: &[ApiRow], cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sel_tint = theme.primary.base.alpha(0.22);
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let headers = if is_zh {
        ["属性名", "说明", "类型", "默认值"]
    } else {
        ["Name", "Description", "Type", "Default"]
    };
    let cell_style = theme.font_sm();
    let code_style = TextStyle::new(theme.font_size_extra_small, 400.0)
        .lh(theme.line_height_sm)
        .family(Family::SystemMono);

    let header_row = row()
        .w_full()
        .min_w(520.0)
        .py(10.0)
        .px(12.0)
        .gap(12.0)
        .fill(theme.fill_color_light)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
        .child(
            el().w(188.0).shrink_by(0.0).child(
                rune_text(headers[0])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().grow(1.0).min_w(160.0).child(
                rune_text(headers[1])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(176.0).shrink_by(0.0).child(
                rune_text(headers[2])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        )
        .child(
            el().w(84.0).shrink_by(0.0).child(
                rune_text(headers[3])
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            ),
        );

    let body_rows = rows.iter().enumerate().map(|(i, r)| {
        row()
            .key(format!("api-row-{i}"))
            .w_full()
            .min_w(520.0)
            .py(10.0)
            .px(12.0)
            .gap(12.0)
            .fill(theme.bg_color)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
            .child(
                el().w(188.0).shrink_by(0.0).child(
                    rune_text(r.name)
                        .w_full()
                        .min_w(0.0)
                        .font(code_style)
                        .color(theme.text_color_primary)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().grow(1.0).min_w(160.0).child(
                    rune_text(r.desc)
                        .w_full()
                        .min_w(0.0)
                        .font(cell_style)
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(176.0).shrink_by(0.0).child(
                    rune_text(r.ty)
                        .w_full()
                        .min_w(0.0)
                        .font(code_style)
                        .color(theme.primary.base)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
            .child(
                el().w(84.0).shrink_by(0.0).child(
                    rune_text(r.default)
                        .font(code_style)
                        .color(theme.text_color_secondary)
                        .selectable(true)
                        .selection_color(sel_tint),
                ),
            )
    });

    col()
        .w_full()
        .min_w(0.0)
        .gap(10.0)
        .selection_group(true)
        .child(
            rune_text(title.to_owned())
                .font(theme.heading(3))
                .color(theme.text_color_primary)
                .selectable(true)
                .selection_color(sel_tint),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .clip_x()
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter)
                .child(header_row)
                .children(body_rows),
        )
}

/// Clean status card rendered for scheduled Wave 1–5 routes (zero dead links).
pub fn render_planned_page(route: &RouteMeta, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let loc = cx.locale_ext::<GalleryShellLocale>();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let sel_tint = theme.primary.base.alpha(0.22);

    let subtitle = if is_zh {
        format!(
            "分类：{} · 路径：/{} · 计划波次：{}",
            route.category.label(true),
            route.slug,
            route.wave.label()
        )
    } else {
        format!(
            "Category: {} · Route: /{} · Scheduled: {}",
            route.category.label(false),
            route.slug,
            route.wave.label()
        )
    };

    col()
        .key(format!("ep-planned-{}", route.slug))
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, &subtitle, cx))
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .padding(24.0)
                .gap(14.0)
                .radius(theme.border_radius_base)
                .fill(theme.bg_color)
                .border(1.0, theme.border_color_lighter)
                .child(
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(
                            ElIcon::new(&element_plus_rune::icons::CLOCK)
                                .size(22.0)
                                .color(theme.info.base)
                                .build(cx),
                        )
                        .child(
                            rune_text(loc.planned_title)
                                .font(theme.heading(4))
                                .color(theme.text_color_primary)
                                .selectable(true)
                                .selection_color(sel_tint),
                        ),
                )
                .child(
                    rune_text(loc.planned_hint)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_base())
                        .color(theme.text_color_regular)
                        .wrap()
                        .selectable(true)
                        .selection_color(sel_tint),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(10.0)
                        .center_y()
                        .child(pill_badge(
                            &format!("{} · {}", route.wave.label(), route.live_status_text(is_zh)),
                            theme.info.light_9,
                            theme.info.base,
                            Some(theme.info.light_5),
                            cx,
                        ))
                        .child(pill_badge(
                            &format!("/{}", route.slug),
                            theme.fill_color_light,
                            theme.text_color_secondary,
                            Some(theme.border_color_lighter),
                            cx,
                        )),
                )
                .child(
                    row().pt(4.0).child(
                        Button::new(loc.back_to_overview)
                            .key("ep-planned-back-btn")
                            .primary()
                            .plain(true)
                            .icon(&element_plus_rune::icons::ARROW_LEFT)
                            .on_press(|st: &mut GalleryState| st.open_route("overview"))
                            .build(cx),
                    ),
                ),
        )
}

/// Shared clean single-line search bar field built with canonical `rune::text_input`.
pub fn search_field<F>(
    key: &str,
    edit: &rune::TextEdit,
    placeholder: &str,
    on_edit: F,
    on_clear: fn(&mut GalleryState),
    cx: &UiCtx,
) -> El
where
    F: Fn(&mut GalleryState) -> &mut rune::TextEdit + 'static,
{
    let theme = cx.theme();
    let has_text = !edit.text.is_empty();
    let mut bar = row()
        .key(format!("{key}/wrap"))
        .w_full()
        .min_w(0.0)
        .h(theme.control_height)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(theme.border_radius_base)
        .fill(theme.fill_color_blank)
        .border(1.0, theme.border_color)
        .child(
            ElIcon::new(&element_plus_rune::icons::SEARCH)
                .size(14.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        )
        .child(
            rune::text_input(edit, theme.font_base())
                .key(key.to_owned())
                .label(placeholder.to_owned())
                .single_line()
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .align_y(rune::Align::Center)
                .color(theme.text_color_primary)
                .caret(theme.text_color_primary, theme.primary.base.alpha(0.22))
                .placeholder(placeholder.to_owned(), theme.text_color_placeholder)
                .on_edit(on_edit),
        );

    if has_text {
        bar = bar.child(
            el().key(format!("{key}/clear"))
                .role("button")
                .label("Clear search")
                .size(20.0, 20.0)
                .center()
                .radius(10.0)
                .cursor(rune::Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .hover_fill(theme.fill_color)
                .on_press(on_clear)
                .child(
                    ElIcon::new(&element_plus_rune::icons::CIRCLE_CLOSE)
                        .size(14.0)
                        .color(theme.text_color_secondary)
                        .build(cx),
                ),
        );
    }
    bar
}
