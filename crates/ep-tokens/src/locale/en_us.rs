//! Built-in English (`en-US`) Element Plus `2.14.10` locale pack.
//!
//! Ground truth: `.ref/element-plus/packages/locale/lang/en.ts`.

use super::{
    BreadcrumbLocale, CarouselLocale, CascaderLocale, ColorpickerLocale, CommonLocale,
    DatepickerLocale, DialogLocale, DrawerLocale, DropdownLocale, ElLocale, EmptyLocale,
    FormLocale, ImageLocale, InputLocale, InputNumberLocale, InputOtpLocale, LocaleExtensions,
    MentionLocale, MessageBoxLocale, PageHeaderLocale, PaginationLocale, PopconfirmLocale,
    SelectLocale, SliderLocale, TableLocale, TagLocale, TourLocale, TransferLocale, TreeLocale,
    UploadLocale,
};

pub(crate) fn datepicker_en_us() -> DatepickerLocale {
    DatepickerLocale {
        first_day_of_week: 0,
        month_before_year: true,
        now: "Now".into(),
        today: "Today".into(),
        cancel: "Cancel".into(),
        clear: "Clear".into(),
        confirm: "OK".into(),
        date_table_prompt: "Use the arrow keys and enter to select the day of the month".into(),
        month_table_prompt: "Use the arrow keys and enter to select the month".into(),
        quarter_table_prompt: "Use the arrow keys and enter to select the quarter".into(),
        year_table_prompt: "Use the arrow keys and enter to select the year".into(),
        selected_date: "Selected date".into(),
        select_date: "Select date".into(),
        select_time: "Select time".into(),
        start_date: "Start Date".into(),
        start_time: "Start Time".into(),
        end_date: "End Date".into(),
        end_time: "End Time".into(),
        prev_year: "Previous Year".into(),
        next_year: "Next Year".into(),
        prev_month: "Previous Month".into(),
        next_month: "Next Month".into(),
        year: String::new(),
        month_labels: [
            "January".into(),
            "February".into(),
            "March".into(),
            "April".into(),
            "May".into(),
            "June".into(),
            "July".into(),
            "August".into(),
            "September".into(),
            "October".into(),
            "November".into(),
            "December".into(),
        ],
        weeks: [
            "Sun".into(),
            "Mon".into(),
            "Tue".into(),
            "Wed".into(),
            "Thu".into(),
            "Fri".into(),
            "Sat".into(),
        ],
        weeks_full: [
            "Sunday".into(),
            "Monday".into(),
            "Tuesday".into(),
            "Wednesday".into(),
            "Thursday".into(),
            "Friday".into(),
            "Saturday".into(),
        ],
        short_months: [
            "Jan".into(),
            "Feb".into(),
            "Mar".into(),
            "Apr".into(),
            "May".into(),
            "Jun".into(),
            "Jul".into(),
            "Aug".into(),
            "Sep".into(),
            "Oct".into(),
            "Nov".into(),
            "Dec".into(),
        ],
    }
}

/// Builds the official Element Plus `2.14.10` `en-US` locale pack.
pub fn en_us() -> ElLocale {
    ElLocale {
        lang_tag: "en-US".into(),
        common: CommonLocale {
            ok: "OK".into(),
            cancel: "Cancel".into(),
            yes: "Yes".into(),
            no: "No".into(),
            confirm: "Confirm".into(),
            close: "Close".into(),
            reset: "Reset".into(),
            clear: "Clear".into(),
            search: "Search".into(),
            select_all: "Select all".into(),
            loading: "Loading".into(),
            more: "More".into(),
        },
        breadcrumb: BreadcrumbLocale {
            label: "Breadcrumb".into(),
        },
        colorpicker: ColorpickerLocale {
            confirm: "OK".into(),
            clear: "Clear".into(),
            default_label: "color picker".into(),
            description: "current color is {color}. press enter to select a new color.".into(),
            alpha_label: "pick alpha value".into(),
            alpha_description: "alpha {alpha}, current color is {color}".into(),
            hue_label: "pick hue value".into(),
            hue_description: "hue {hue}, current color is {color}".into(),
            sv_label: "pick saturation and brightness value".into(),
            sv_description:
                "saturation {saturation}, brightness {brightness}, current color is {color}".into(),
            predefine_description: "select {value} as the color".into(),
        },
        datepicker: datepicker_en_us(),
        input: InputLocale {
            characters: "{count} / {max} characters".into(),
        },
        input_number: InputNumberLocale {
            decrease: "decrease number".into(),
            increase: "increase number".into(),
        },
        select: SelectLocale {
            loading: "Loading".into(),
            no_match: "No matching data".into(),
            no_data: "No data".into(),
            placeholder: "Select".into(),
        },
        mention: MentionLocale {
            loading: "Loading".into(),
        },
        dropdown: DropdownLocale {
            toggle_dropdown: "Toggle Dropdown".into(),
        },
        cascader: CascaderLocale {
            no_match: "No matching data".into(),
            loading: "Loading".into(),
            placeholder: "Select".into(),
            no_data: "No data".into(),
        },
        pagination: PaginationLocale {
            goto: "Go to".into(),
            pagesize: "/page".into(),
            total: "Total {total}".into(),
            page_classifier: String::new(),
            page: "Page".into(),
            prev: "Go to previous page".into(),
            next: "Go to next page".into(),
            current_page: "page {pager}".into(),
            prev_pages: "Previous {pager} pages".into(),
            next_pages: "Next {pager} pages".into(),
            deprecation_warning:
                "Deprecated usages detected, please refer to the el-pagination documentation for more details"
                    .into(),
        },
        dialog: DialogLocale {
            close: "Close this dialog".into(),
        },
        drawer: DrawerLocale {
            close: "Close this dialog".into(),
        },
        messagebox: MessageBoxLocale {
            title: "Message".into(),
            confirm: "OK".into(),
            cancel: "Cancel".into(),
            error: "Illegal input".into(),
            close: "Close this dialog".into(),
        },
        upload: UploadLocale {
            delete_tip: "press delete to remove".into(),
            delete: "Delete".into(),
            preview: "Preview".into(),
            continue_text: "Continue".into(),
        },
        slider: SliderLocale {
            default_label: "slider between {min} and {max}".into(),
            default_range_start_label: "pick start value".into(),
            default_range_end_label: "pick end value".into(),
        },
        table: TableLocale {
            empty_text: "No Data".into(),
            confirm_filter: "Confirm".into(),
            reset_filter: "Reset".into(),
            clear_filter: "All".into(),
            sum_text: "Sum".into(),
            select_all_label: "Select all rows".into(),
            select_row_label: "Select this row".into(),
            expand_row_label: "Expand this row".into(),
            collapse_row_label: "Collapse this row".into(),
            sort_label: "Sort by {column}".into(),
            filter_label: "Filter by {column}".into(),
        },
        tag: TagLocale {
            close: "Close this tag".into(),
        },
        tour: TourLocale {
            next: "Next".into(),
            previous: "Previous".into(),
            finish: "Finish".into(),
            close: "Close this dialog".into(),
        },
        tree: TreeLocale {
            empty_text: "No Data".into(),
        },
        transfer: TransferLocale {
            no_match: "No matching data".into(),
            no_data: "No data".into(),
            titles: ["List 1".into(), "List 2".into()],
            filter_placeholder: "Enter keyword".into(),
            no_checked_format: "{total} items".into(),
            has_checked_format: "{checked}/{total} checked".into(),
        },
        empty: EmptyLocale {
            description: "No Data".into(),
        },
        image: ImageLocale {
            error: "FAILED".into(),
        },
        page_header: PageHeaderLocale {
            title: "Back".into(),
        },
        popconfirm: PopconfirmLocale {
            confirm_button_text: "Yes".into(),
            cancel_button_text: "No".into(),
        },
        carousel: CarouselLocale {
            left_arrow: "Carousel arrow left".into(),
            right_arrow: "Carousel arrow right".into(),
            indicator: "Carousel switch to index {index}".into(),
        },
        input_otp: InputOtpLocale {
            group_label: "OTP Input".into(),
            default_label: "Please enter OTP character {index}".into(),
        },
        form: FormLocale {
            optional: "(optional)".into(),
            default_validate_required: "Please enter {label}".into(),
        },
        extensions: LocaleExtensions::new(),
    }
}
