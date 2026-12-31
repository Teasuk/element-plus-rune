//! Element Plus `2.14.10` component internationalization ([`ElLocale`], built-in
//! `en-US` / `zh-CN` packs, and extensible [`CustomLocale`] / [`LocaleExtensions`] registry).
//!
//! Ground truth: `.ref/element-plus/packages/locale/lang/{en,zh-cn}.ts`.

pub mod en_us;
pub mod ext;
pub mod zh_cn;

use std::rc::Rc;

pub use ext::{CustomLocale, LocaleExtensions, is_zh_cn_tag};

/// Shared action and status copy across components.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommonLocale {
    pub ok: String,
    pub cancel: String,
    pub yes: String,
    pub no: String,
    pub confirm: String,
    pub close: String,
    pub reset: String,
    pub clear: String,
    pub search: String,
    pub select_all: String,
    pub loading: String,
    pub more: String,
}

impl Default for CommonLocale {
    fn default() -> Self {
        en_us::en_us().common
    }
}

/// Default copy for `Breadcrumb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreadcrumbLocale {
    pub label: String,
}

impl Default for BreadcrumbLocale {
    fn default() -> Self {
        en_us::en_us().breadcrumb
    }
}

/// Default copy and accessibility formatters for `ColorPicker`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorpickerLocale {
    pub confirm: String,
    pub clear: String,
    pub default_label: String,
    pub description: String,
    pub alpha_label: String,
    pub alpha_description: String,
    pub hue_label: String,
    pub hue_description: String,
    pub sv_label: String,
    pub sv_description: String,
    pub predefine_description: String,
}

impl Default for ColorpickerLocale {
    fn default() -> Self {
        en_us::en_us().colorpicker
    }
}

impl ColorpickerLocale {
    /// Formats `description` by replacing `{color}`.
    pub fn format_description(&self, color: &str) -> String {
        self.description.replace("{color}", color)
    }

    /// Formats `alpha_description` by replacing `{alpha}` and `{color}`.
    pub fn format_alpha_description(&self, alpha: &str, color: &str) -> String {
        self.alpha_description
            .replace("{alpha}", alpha)
            .replace("{color}", color)
    }

    /// Formats `hue_description` by replacing `{hue}` and `{color}`.
    pub fn format_hue_description(&self, hue: &str, color: &str) -> String {
        self.hue_description
            .replace("{hue}", hue)
            .replace("{color}", color)
    }

    /// Formats `sv_description` by replacing `{saturation}`, `{brightness}`, and `{color}`.
    pub fn format_sv_description(&self, saturation: &str, brightness: &str, color: &str) -> String {
        self.sv_description
            .replace("{saturation}", saturation)
            .replace("{brightness}", brightness)
            .replace("{color}", color)
    }

    /// Formats `predefine_description` by replacing `{value}`.
    pub fn format_predefine_description(&self, value: &str) -> String {
        self.predefine_description.replace("{value}", value)
    }
}

/// Calendar and date-picker localization pack (`DatePicker`, `TimePicker`, and `Calendar`).
///
/// `weeks` and `weeks_full` are stored in canonical Sunday-first order (`0 = Sun .. 6 = Sat`);
/// use [`Self::ordered_weeks`] / [`Self::ordered_weeks_full`] and [`Self::leading_weekday_offset`]
/// to display headers starting at [`Self::first_day_of_week`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatepickerLocale {
    /// Day index starting the week (`0` = Sunday, `1` = Monday, ..., `6` = Saturday).
    pub first_day_of_week: u8,
    /// When `true`, format panel header as `Month Year` (`en-US`); otherwise `YearMonth` (`zh-CN`).
    pub month_before_year: bool,
    pub now: String,
    pub today: String,
    pub cancel: String,
    pub clear: String,
    pub confirm: String,
    pub date_table_prompt: String,
    pub month_table_prompt: String,
    pub quarter_table_prompt: String,
    pub year_table_prompt: String,
    pub selected_date: String,
    pub select_date: String,
    pub select_time: String,
    pub start_date: String,
    pub start_time: String,
    pub end_date: String,
    pub end_time: String,
    pub prev_year: String,
    pub next_year: String,
    pub prev_month: String,
    pub next_month: String,
    /// Suffix appended to year labels (`""` in `en-US`, `"年"` in `zh-CN`).
    pub year: String,
    /// Corresponds to `el.datepicker.month1..month12` (`"January"`..`"December"` / `"1 月"`..`"12 月"`).
    pub month_labels: [String; 12],
    /// Corresponds to `el.datepicker.weeks.{sun..sat}` (`"Sun"`..`"Sat"` / `"日"`..`"六"`).
    pub weeks: [String; 7],
    /// Corresponds to `el.datepicker.weeksFull.{sun..sat}` (`"Sunday"`..`"Saturday"` / `"星期日"`..`"星期六"`).
    pub weeks_full: [String; 7],
    /// Corresponds to `el.datepicker.months.{jan..dec}` (`"Jan"`..`"Dec"` / `"一月"`..`"十二月"`).
    pub short_months: [String; 12],
}

impl Default for DatepickerLocale {
    fn default() -> Self {
        en_us::datepicker_en_us()
    }
}

impl DatepickerLocale {
    /// Returns the 7 short weekday labels rotated to start on `first_day_of_week`.
    pub fn ordered_weeks(&self) -> [&str; 7] {
        let start = (self.first_day_of_week % 7) as usize;
        std::array::from_fn(|i| self.weeks[(start + i) % 7].as_str())
    }

    /// Returns the 7 full weekday labels rotated to start on `first_day_of_week`.
    pub fn ordered_weeks_full(&self) -> [&str; 7] {
        let start = (self.first_day_of_week % 7) as usize;
        std::array::from_fn(|i| self.weeks_full[(start + i) % 7].as_str())
    }

    /// Looks up short weekday label by Sunday-based weekday (`0 = Sun .. 6 = Sat`).
    pub fn week(&self, weekday_sun0: u8) -> &str {
        self.weeks[(weekday_sun0 % 7) as usize].as_str()
    }

    /// Looks up full weekday label by Sunday-based weekday (`0 = Sun .. 6 = Sat`).
    pub fn week_full(&self, weekday_sun0: u8) -> &str {
        self.weeks_full[(weekday_sun0 % 7) as usize].as_str()
    }

    /// Looks up `month1..month12` label for a 1-based month (`1..=12`, clamped safely).
    pub fn month_label(&self, month_1_based: u8) -> &str {
        let idx = month_1_based.saturating_sub(1).min(11) as usize;
        self.month_labels[idx].as_str()
    }

    /// Looks up short month label (`months.jan..dec`) for a 1-based month (`1..=12`, clamped safely).
    pub fn short_month(&self, month_1_based: u8) -> &str {
        let idx = month_1_based.saturating_sub(1).min(11) as usize;
        self.short_months[idx].as_str()
    }

    /// Column offset (`0..7`) for a month's 1st day (`weekday_sun0`) relative to `first_day_of_week`.
    pub fn leading_weekday_offset(&self, first_day_weekday_sun0: u8) -> u8 {
        let start = (self.first_day_of_week % 7) as i32;
        let first = (first_day_weekday_sun0 % 7) as i32;
        (first - start).rem_euclid(7) as u8
    }

    /// Formats a year label with `year` suffix (e.g., `"2026"` or `"2026年"`).
    pub fn format_year(&self, year: i32) -> String {
        format!("{year}{}", self.year)
    }

    /// Formats a panel header title respecting `month_before_year`
    /// (e.g., `"September 2026"` vs `"2026 年 9 月"`).
    pub fn format_year_month(&self, year: i32, month_1_based: u8) -> String {
        let m = self.month_label(month_1_based);
        let y = self.format_year(year);
        if self.month_before_year {
            format!("{m} {y}")
        } else {
            format!("{y} {m}")
        }
    }
}

/// Default copy for `Input`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputLocale {
    pub characters: String,
}

impl Default for InputLocale {
    fn default() -> Self {
        en_us::en_us().input
    }
}

impl InputLocale {
    /// Formats character count using `characters` (`{count}`, `{max}`).
    pub fn format_characters(&self, count: usize, max: usize) -> String {
        self.characters
            .replace("{count}", &count.to_string())
            .replace("{max}", &max.to_string())
    }
}

/// Default copy for `InputNumber`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputNumberLocale {
    pub decrease: String,
    pub increase: String,
}

impl Default for InputNumberLocale {
    fn default() -> Self {
        en_us::en_us().input_number
    }
}

/// Default copy for `Select`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectLocale {
    pub loading: String,
    pub no_match: String,
    pub no_data: String,
    pub placeholder: String,
}

impl Default for SelectLocale {
    fn default() -> Self {
        en_us::en_us().select
    }
}

/// Default copy for `Mention`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionLocale {
    pub loading: String,
}

impl Default for MentionLocale {
    fn default() -> Self {
        en_us::en_us().mention
    }
}

/// Default copy for `Dropdown`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownLocale {
    pub toggle_dropdown: String,
}

impl Default for DropdownLocale {
    fn default() -> Self {
        en_us::en_us().dropdown
    }
}

/// Default copy for `Cascader`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CascaderLocale {
    pub no_match: String,
    pub loading: String,
    pub placeholder: String,
    pub no_data: String,
}

impl Default for CascaderLocale {
    fn default() -> Self {
        en_us::en_us().cascader
    }
}

/// Default copy and dynamic formatters for `Pagination`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaginationLocale {
    pub goto: String,
    pub pagesize: String,
    pub total: String,
    pub page_classifier: String,
    pub page: String,
    pub prev: String,
    pub next: String,
    pub current_page: String,
    pub prev_pages: String,
    pub next_pages: String,
    pub deprecation_warning: String,
}

impl Default for PaginationLocale {
    fn default() -> Self {
        en_us::en_us().pagination
    }
}

impl PaginationLocale {
    /// Formats a page-size option label (e.g., `"20/page"` or `"20条/页"`).
    pub fn format_pagesize(&self, page_size: usize) -> String {
        format!("{page_size}{}", self.pagesize)
    }

    /// Formats total item count using `total` (replacing `{total}`).
    pub fn format_total(&self, total: usize) -> String {
        self.total.replace("{total}", &total.to_string())
    }

    /// Formats accessible label for a page button (e.g., `"Page 3"` or `"页 3"`).
    pub fn format_page(&self, page: usize) -> String {
        format!("{} {page}", self.page)
    }

    /// Formats `current_page` (replacing `{pager}`).
    pub fn format_current_page(&self, pager: usize) -> String {
        self.current_page.replace("{pager}", &pager.to_string())
    }

    /// Formats `prev_pages` (replacing `{pager}`).
    pub fn format_prev_pages(&self, pager: usize) -> String {
        self.prev_pages.replace("{pager}", &pager.to_string())
    }

    /// Formats `next_pages` (replacing `{pager}`).
    pub fn format_next_pages(&self, pager: usize) -> String {
        self.next_pages.replace("{pager}", &pager.to_string())
    }
}

/// Default copy for `Dialog`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogLocale {
    pub close: String,
}

impl Default for DialogLocale {
    fn default() -> Self {
        en_us::en_us().dialog
    }
}

/// Default copy for `Drawer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawerLocale {
    pub close: String,
}

impl Default for DrawerLocale {
    fn default() -> Self {
        en_us::en_us().drawer
    }
}

/// Default copy for `MessageBox`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageBoxLocale {
    pub title: String,
    pub confirm: String,
    pub cancel: String,
    pub error: String,
    pub close: String,
}

impl Default for MessageBoxLocale {
    fn default() -> Self {
        en_us::en_us().messagebox
    }
}

/// Default copy for `Upload`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadLocale {
    pub delete_tip: String,
    pub delete: String,
    pub preview: String,
    pub continue_text: String,
}

impl Default for UploadLocale {
    fn default() -> Self {
        en_us::en_us().upload
    }
}

/// Default copy and formatter for `Slider`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SliderLocale {
    pub default_label: String,
    pub default_range_start_label: String,
    pub default_range_end_label: String,
}

impl Default for SliderLocale {
    fn default() -> Self {
        en_us::en_us().slider
    }
}

impl SliderLocale {
    /// Formats `default_label` by replacing `{min}` and `{max}`.
    pub fn format_default_label(&self, min: &str, max: &str) -> String {
        self.default_label
            .replace("{min}", min)
            .replace("{max}", max)
    }
}

/// Default copy and formatters for `Table`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLocale {
    pub empty_text: String,
    pub confirm_filter: String,
    pub reset_filter: String,
    pub clear_filter: String,
    pub sum_text: String,
    pub select_all_label: String,
    pub select_row_label: String,
    pub expand_row_label: String,
    pub collapse_row_label: String,
    pub sort_label: String,
    pub filter_label: String,
}

impl Default for TableLocale {
    fn default() -> Self {
        en_us::en_us().table
    }
}

impl TableLocale {
    /// Formats `sort_label` by replacing `{column}`.
    pub fn format_sort_label(&self, column: &str) -> String {
        self.sort_label.replace("{column}", column)
    }

    /// Formats `filter_label` by replacing `{column}`.
    pub fn format_filter_label(&self, column: &str) -> String {
        self.filter_label.replace("{column}", column)
    }
}

/// Default copy for `Tag`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagLocale {
    pub close: String,
}

impl Default for TagLocale {
    fn default() -> Self {
        en_us::en_us().tag
    }
}

/// Default copy for `Tour`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TourLocale {
    pub next: String,
    pub previous: String,
    pub finish: String,
    pub close: String,
}

impl Default for TourLocale {
    fn default() -> Self {
        en_us::en_us().tour
    }
}

/// Default copy for `Tree`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeLocale {
    pub empty_text: String,
}

impl Default for TreeLocale {
    fn default() -> Self {
        en_us::en_us().tree
    }
}

/// Default copy and count formatters for `Transfer`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferLocale {
    pub no_match: String,
    pub no_data: String,
    pub titles: [String; 2],
    pub filter_placeholder: String,
    pub no_checked_format: String,
    pub has_checked_format: String,
}

impl Default for TransferLocale {
    fn default() -> Self {
        en_us::en_us().transfer
    }
}

impl TransferLocale {
    /// Formats `no_checked_format` (replacing `{total}`).
    pub fn format_no_checked(&self, total: usize) -> String {
        self.no_checked_format.replace("{total}", &total.to_string())
    }

    /// Formats `has_checked_format` (replacing `{checked}` and `{total}`).
    pub fn format_has_checked(&self, checked: usize, total: usize) -> String {
        self.has_checked_format
            .replace("{checked}", &checked.to_string())
            .replace("{total}", &total.to_string())
    }

    /// Formats a panel header count using `has_checked_format` when `checked > 0`,
    /// otherwise `no_checked_format`.
    pub fn format_count(&self, checked: usize, total: usize) -> String {
        if checked > 0 {
            self.format_has_checked(checked, total)
        } else {
            self.format_no_checked(total)
        }
    }
}

/// Default copy for `Empty`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyLocale {
    pub description: String,
}

impl Default for EmptyLocale {
    fn default() -> Self {
        en_us::en_us().empty
    }
}

/// Default copy for `Image`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageLocale {
    pub error: String,
}

impl Default for ImageLocale {
    fn default() -> Self {
        en_us::en_us().image
    }
}

/// Default copy for `PageHeader`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageHeaderLocale {
    pub title: String,
}

impl Default for PageHeaderLocale {
    fn default() -> Self {
        en_us::en_us().page_header
    }
}

/// Default copy for `Popconfirm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopconfirmLocale {
    pub confirm_button_text: String,
    pub cancel_button_text: String,
}

impl Default for PopconfirmLocale {
    fn default() -> Self {
        en_us::en_us().popconfirm
    }
}

/// Default copy and formatter for `Carousel`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselLocale {
    pub left_arrow: String,
    pub right_arrow: String,
    pub indicator: String,
}

impl Default for CarouselLocale {
    fn default() -> Self {
        en_us::en_us().carousel
    }
}

impl CarouselLocale {
    /// Formats `indicator` by replacing `{index}`.
    pub fn format_indicator(&self, index: usize) -> String {
        self.indicator.replace("{index}", &index.to_string())
    }
}

/// Default copy and formatter for `InputOtp`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputOtpLocale {
    pub group_label: String,
    pub default_label: String,
}

impl Default for InputOtpLocale {
    fn default() -> Self {
        en_us::en_us().input_otp
    }
}

impl InputOtpLocale {
    /// Formats `default_label` by replacing `{index}`.
    pub fn format_default_label(&self, index: usize) -> String {
        self.default_label.replace("{index}", &index.to_string())
    }
}

/// Default copy and validation templates for `Form` / `FormItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormLocale {
    pub optional: String,
    pub default_validate_required: String,
}

impl Default for FormLocale {
    fn default() -> Self {
        en_us::en_us().form
    }
}

impl FormLocale {
    /// Formats `default_validate_required` by replacing `${label}` or `{label}` with `label`.
    pub fn format_required(&self, label: &str) -> String {
        self.default_validate_required
            .replace("${label}", label)
            .replace("{label}", label)
    }
}

/// Complete Element Plus `2.14.10` locale bundle with built-in packs and extensible
/// [`LocaleExtensions`].
#[derive(Clone, Debug)]
pub struct ElLocale {
    pub lang_tag: String,
    pub common: CommonLocale,
    pub breadcrumb: BreadcrumbLocale,
    pub colorpicker: ColorpickerLocale,
    pub datepicker: DatepickerLocale,
    pub input: InputLocale,
    pub input_number: InputNumberLocale,
    pub select: SelectLocale,
    pub mention: MentionLocale,
    pub dropdown: DropdownLocale,
    pub cascader: CascaderLocale,
    pub pagination: PaginationLocale,
    pub dialog: DialogLocale,
    pub drawer: DrawerLocale,
    pub messagebox: MessageBoxLocale,
    pub upload: UploadLocale,
    pub slider: SliderLocale,
    pub table: TableLocale,
    pub tag: TagLocale,
    pub tour: TourLocale,
    pub tree: TreeLocale,
    pub transfer: TransferLocale,
    pub empty: EmptyLocale,
    pub image: ImageLocale,
    pub page_header: PageHeaderLocale,
    pub popconfirm: PopconfirmLocale,
    pub carousel: CarouselLocale,
    pub input_otp: InputOtpLocale,
    pub form: FormLocale,
    pub extensions: LocaleExtensions,
}

impl Default for ElLocale {
    fn default() -> Self {
        Self::en_us()
    }
}

impl ElLocale {
    /// Official Element Plus `2.14.10` English (`en-US`) locale pack.
    pub fn en_us() -> Self {
        en_us::en_us()
    }

    /// Official Element Plus `2.14.10` Simplified Chinese (`zh-CN`) locale pack.
    pub fn zh_cn() -> Self {
        zh_cn::zh_cn()
    }

    /// Resolves a built-in pack matching `tag`, defaulting to `en-US` while preserving
    /// non-matching custom tags so [`CustomLocale::for_locale`] receives the requested tag.
    pub fn from_tag(tag: &str) -> Self {
        let trimmed = tag.trim();
        if is_zh_cn_tag(trimmed) {
            Self::zh_cn()
        } else if trimmed.eq_ignore_ascii_case("en-US")
            || trimmed.eq_ignore_ascii_case("en_US")
            || trimmed.eq_ignore_ascii_case("en")
        {
            Self::en_us()
        } else {
            Self::en_us().with_lang_tag(trimmed)
        }
    }

    /// Active BCP-47 language tag (e.g., `"en-US"`, `"zh-CN"`).
    pub fn lang_tag(&self) -> &str {
        &self.lang_tag
    }

    /// Updates the active language tag and clears any lazily cached extension derivations.
    pub fn with_lang_tag(mut self, lang_tag: impl Into<String>) -> Self {
        self.lang_tag = lang_tag.into();
        self.extensions.clear_cache();
        self
    }

    /// Registers an explicit [`CustomLocale`] override, taking precedence over automatic derivation.
    pub fn with_ext<T: CustomLocale + 'static>(mut self, value: T) -> Self {
        self.extensions.insert(value);
        self
    }

    /// Resolves `T` from registered overrides, or lazily derives & caches
    /// `T::for_locale(&self.lang_tag)`.
    pub fn ext<T: CustomLocale + 'static>(&self) -> Rc<T> {
        self.extensions.get_or_derive::<T>(&self.lang_tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_us_and_zh_cn_packs_match_element_plus_official_strings() {
        let def = ElLocale::default();
        let en = ElLocale::en_us();
        let zh = ElLocale::zh_cn();

        assert_eq!(def.lang_tag(), "en-US");
        assert_eq!(en.lang_tag(), "en-US");
        assert_eq!(zh.lang_tag(), "zh-CN");

        assert_eq!(en.breadcrumb.label, "Breadcrumb");
        assert_eq!(zh.breadcrumb.label, "面包屑");

        assert_eq!(en.colorpicker.default_label, "color picker");
        assert_eq!(zh.colorpicker.default_label, "颜色选择器");
        assert_eq!(en.colorpicker.confirm, "OK");
        assert_eq!(zh.colorpicker.confirm, "确定");
        assert_eq!(en.colorpicker.clear, "Clear");
        assert_eq!(zh.colorpicker.clear, "清空");

        assert_eq!(en.input_number.decrease, "decrease number");
        assert_eq!(zh.input_number.decrease, "减少数值");
        assert_eq!(en.input_number.increase, "increase number");
        assert_eq!(zh.input_number.increase, "增加数值");

        assert_eq!(en.select.placeholder, "Select");
        assert_eq!(zh.select.placeholder, "请选择");
        assert_eq!(en.select.no_match, "No matching data");
        assert_eq!(zh.select.no_match, "无匹配数据");
        assert_eq!(en.select.no_data, "No data");
        assert_eq!(zh.select.no_data, "无数据");
        assert_eq!(en.mention.loading, "Loading");
        assert_eq!(zh.mention.loading, "加载中");
        assert_eq!(en.dropdown.toggle_dropdown, "Toggle Dropdown");
        assert_eq!(zh.dropdown.toggle_dropdown, "切换下拉选项");
        assert_eq!(en.cascader.no_data, "No data");
        assert_eq!(zh.cascader.no_data, "暂无数据");

        assert_eq!(en.dialog.close, "Close this dialog");
        assert_eq!(zh.dialog.close, "关闭此对话框");
        assert_eq!(en.drawer.close, "Close this dialog");
        assert_eq!(zh.drawer.close, "关闭此对话框");
        assert_eq!(en.messagebox.title, "Message");
        assert_eq!(zh.messagebox.title, "提示");
        assert_eq!(en.messagebox.error, "Illegal input");
        assert_eq!(zh.messagebox.error, "输入的数据不合法!");

        assert_eq!(en.upload.delete_tip, "press delete to remove");
        assert_eq!(zh.upload.delete_tip, "按 Delete 键可删除");
        assert_eq!(en.upload.continue_text, "Continue");
        assert_eq!(zh.upload.continue_text, "继续上传");

        assert_eq!(en.table.empty_text, "No Data");
        assert_eq!(zh.table.empty_text, "暂无数据");
        assert_eq!(en.table.confirm_filter, "Confirm");
        assert_eq!(zh.table.confirm_filter, "筛选");
        assert_eq!(en.table.sum_text, "Sum");
        assert_eq!(zh.table.sum_text, "合计");

        assert_eq!(en.tag.close, "Close this tag");
        assert_eq!(zh.tag.close, "关闭此标签");
        assert_eq!(en.tour.finish, "Finish");
        assert_eq!(zh.tour.finish, "结束导览");
        assert_eq!(en.tree.empty_text, "No Data");
        assert_eq!(zh.tree.empty_text, "暂无数据");
        assert_eq!(en.empty.description, "No Data");
        assert_eq!(zh.empty.description, "暂无数据");
        assert_eq!(en.image.error, "FAILED");
        assert_eq!(zh.image.error, "加载失败");
        assert_eq!(en.page_header.title, "Back");
        assert_eq!(zh.page_header.title, "返回");
        assert_eq!(
            (
                en.popconfirm.confirm_button_text.as_str(),
                en.popconfirm.cancel_button_text.as_str()
            ),
            ("Yes", "No")
        );
        assert_eq!(
            (
                zh.popconfirm.confirm_button_text.as_str(),
                zh.popconfirm.cancel_button_text.as_str()
            ),
            ("确定", "取消")
        );
        assert_eq!(en.carousel.left_arrow, "Carousel arrow left");
        assert_eq!(zh.carousel.left_arrow, "上一张幻灯片");
        assert_eq!(en.input_otp.group_label, "OTP Input");
        assert_eq!(zh.input_otp.group_label, "一次性密码输入框");
        assert_eq!(en.form.optional, "(optional)");
        assert_eq!(zh.form.optional, "（可选）");
    }

    #[test]
    fn datepicker_first_day_of_week_ordering_and_headers() {
        let en = ElLocale::en_us();
        let zh = ElLocale::zh_cn();

        assert_eq!(en.datepicker.first_day_of_week, 0);
        assert_eq!(
            en.datepicker.ordered_weeks(),
            ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
        );
        assert_eq!(en.datepicker.leading_weekday_offset(5), 5);
        assert!(en.datepicker.month_before_year);
        assert_eq!(en.datepicker.format_year(2026), "2026");
        assert_eq!(en.datepicker.format_year_month(2026, 9), "September 2026");
        assert_eq!(en.datepicker.short_month(9), "Sep");

        assert_eq!(zh.datepicker.first_day_of_week, 1);
        assert_eq!(
            zh.datepicker.ordered_weeks(),
            ["一", "二", "三", "四", "五", "六", "日"]
        );
        assert_eq!(
            zh.datepicker.ordered_weeks_full(),
            [
                "星期一",
                "星期二",
                "星期三",
                "星期四",
                "星期五",
                "星期六",
                "星期日"
            ]
        );
        assert_eq!(zh.datepicker.leading_weekday_offset(5), 4);
        assert_eq!(zh.datepicker.leading_weekday_offset(0), 6);
        assert!(!zh.datepicker.month_before_year);
        assert_eq!(zh.datepicker.format_year(2026), "2026年");
        assert_eq!(zh.datepicker.format_year_month(2026, 9), "2026年 9 月");
        assert_eq!(zh.datepicker.short_month(9), "九月");
        assert_eq!(zh.datepicker.today, "今天");
        assert_eq!(zh.datepicker.now, "此刻");
        assert_eq!(zh.datepicker.confirm, "确定");
    }

    #[test]
    fn dynamic_formatters_for_pagination_transfer_and_components() {
        let en = ElLocale::en_us();
        let zh = ElLocale::zh_cn();

        assert_eq!(en.pagination.format_pagesize(20), "20/page");
        assert_eq!(zh.pagination.format_pagesize(20), "20条/页");
        assert_eq!(en.pagination.format_total(85), "Total 85");
        assert_eq!(zh.pagination.format_total(85), "共 85 条");
        assert_eq!(en.pagination.format_current_page(3), "page 3");
        assert_eq!(zh.pagination.format_current_page(3), "第 3 页");
        assert_eq!(en.pagination.format_prev_pages(5), "Previous 5 pages");
        assert_eq!(zh.pagination.format_prev_pages(5), "向前 5 页");
        assert_eq!(en.pagination.format_next_pages(5), "Next 5 pages");
        assert_eq!(zh.pagination.format_next_pages(5), "向后 5 页");
        assert_eq!(en.pagination.format_page(4), "Page 4");
        assert_eq!(zh.pagination.format_page(4), "页 4");

        assert_eq!(en.transfer.format_no_checked(5), "5 items");
        assert_eq!(en.transfer.format_has_checked(2, 5), "2/5 checked");
        assert_eq!(en.transfer.format_count(0, 5), "5 items");
        assert_eq!(en.transfer.format_count(2, 5), "2/5 checked");
        assert_eq!(zh.transfer.format_no_checked(5), "共 5 项");
        assert_eq!(zh.transfer.format_has_checked(2, 5), "已选 2/5 项");

        assert_eq!(en.input.format_characters(5, 20), "5 / 20 characters");
        assert_eq!(zh.input.format_characters(5, 20), "5 / 20 个字符");
        assert_eq!(en.slider.format_default_label("0", "100"), "slider between 0 and 100");
        assert_eq!(zh.slider.format_default_label("0", "100"), "滑块介于 0 至 100");
        assert_eq!(en.table.format_sort_label("Date"), "Sort by Date");
        assert_eq!(zh.table.format_sort_label("日期"), "按 日期 排序");
        assert_eq!(en.table.format_filter_label("Tag"), "Filter by Tag");
        assert_eq!(zh.table.format_filter_label("标签"), "按 标签 过滤");
        assert_eq!(en.carousel.format_indicator(2), "Carousel switch to index 2");
        assert_eq!(zh.carousel.format_indicator(2), "幻灯片切换至索引 2");
        assert_eq!(
            en.input_otp.format_default_label(1),
            "Please enter OTP character 1"
        );
        assert_eq!(
            zh.input_otp.format_default_label(1),
            "请输入第 1 位 OTP 字符"
        );
        assert_eq!(en.form.format_required("Username"), "Please enter Username");
        assert_eq!(zh.form.format_required("用户名"), "请输入用户名");
        assert_eq!(
            en.colorpicker.format_predefine_description("#409EFF"),
            "select #409EFF as the color"
        );
        assert_eq!(
            zh.colorpicker.format_predefine_description("#409EFF"),
            "选择 #409EFF 作为颜色"
        );
    }

    #[test]
    fn from_tag_resolves_builtin_and_preserves_custom_tags() {
        assert_eq!(ElLocale::from_tag("en").lang_tag(), "en-US");
        assert_eq!(ElLocale::from_tag("en_US").lang_tag(), "en-US");
        assert_eq!(ElLocale::from_tag("zh").lang_tag(), "zh-CN");
        assert_eq!(ElLocale::from_tag("zh_CN").lang_tag(), "zh-CN");
        assert_eq!(ElLocale::from_tag("zh-Hans").lang_tag(), "zh-CN");
        let custom = ElLocale::from_tag("de-DE");
        assert_eq!(custom.lang_tag(), "de-DE");
        assert_eq!(custom.pagination.total, "Total {total}");
    }
}
