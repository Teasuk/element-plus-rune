//! Built-in Simplified Chinese (`zh-CN`) Element Plus `2.14.10` locale pack.
//!
//! Ground truth: `.ref/element-plus/packages/locale/lang/zh-cn.ts`.

use super::{
    BreadcrumbLocale, CarouselLocale, CascaderLocale, ColorpickerLocale, CommonLocale,
    DatepickerLocale, DialogLocale, DrawerLocale, DropdownLocale, ElLocale, EmptyLocale,
    FormLocale, ImageLocale, InputLocale, InputNumberLocale, InputOtpLocale, LocaleExtensions,
    MentionLocale, MessageBoxLocale, PageHeaderLocale, PaginationLocale, PopconfirmLocale,
    SelectLocale, SliderLocale, TableLocale, TagLocale, TourLocale, TransferLocale, TreeLocale,
    UploadLocale,
};

pub(crate) fn datepicker_zh_cn() -> DatepickerLocale {
    DatepickerLocale {
        first_day_of_week: 1,
        month_before_year: false,
        now: "此刻".into(),
        today: "今天".into(),
        cancel: "取消".into(),
        clear: "清空".into(),
        confirm: "确定".into(),
        date_table_prompt: "使用方向键与 Enter 键可选择日期".into(),
        month_table_prompt: "使用方向键与 Enter 键可选择月份".into(),
        quarter_table_prompt: "使用方向键与 Enter 键可选择季度".into(),
        year_table_prompt: "使用方向键与 Enter 键可选择年份".into(),
        selected_date: "已选日期".into(),
        select_date: "选择日期".into(),
        select_time: "选择时间".into(),
        start_date: "开始日期".into(),
        start_time: "开始时间".into(),
        end_date: "结束日期".into(),
        end_time: "结束时间".into(),
        prev_year: "前一年".into(),
        next_year: "后一年".into(),
        prev_month: "上个月".into(),
        next_month: "下个月".into(),
        year: "年".into(),
        month_labels: [
            "1 月".into(),
            "2 月".into(),
            "3 月".into(),
            "4 月".into(),
            "5 月".into(),
            "6 月".into(),
            "7 月".into(),
            "8 月".into(),
            "9 月".into(),
            "10 月".into(),
            "11 月".into(),
            "12 月".into(),
        ],
        weeks: [
            "日".into(),
            "一".into(),
            "二".into(),
            "三".into(),
            "四".into(),
            "五".into(),
            "六".into(),
        ],
        weeks_full: [
            "星期日".into(),
            "星期一".into(),
            "星期二".into(),
            "星期三".into(),
            "星期四".into(),
            "星期五".into(),
            "星期六".into(),
        ],
        short_months: [
            "一月".into(),
            "二月".into(),
            "三月".into(),
            "四月".into(),
            "五月".into(),
            "六月".into(),
            "七月".into(),
            "八月".into(),
            "九月".into(),
            "十月".into(),
            "十一月".into(),
            "十二月".into(),
        ],
    }
}

/// Builds the official Element Plus `2.14.10` `zh-CN` locale pack.
pub fn zh_cn() -> ElLocale {
    ElLocale {
        lang_tag: "zh-CN".into(),
        common: CommonLocale {
            ok: "确定".into(),
            cancel: "取消".into(),
            yes: "是".into(),
            no: "否".into(),
            confirm: "确定".into(),
            close: "关闭".into(),
            reset: "重置".into(),
            clear: "清空".into(),
            search: "搜索".into(),
            select_all: "全选".into(),
            loading: "加载中".into(),
            more: "更多".into(),
        },
        breadcrumb: BreadcrumbLocale {
            label: "面包屑".into(),
        },
        colorpicker: ColorpickerLocale {
            confirm: "确定".into(),
            clear: "清空".into(),
            default_label: "颜色选择器".into(),
            description: "当前颜色 {color}，按 Enter 键选择新颜色".into(),
            alpha_label: "选择透明度的值".into(),
            alpha_description: "透明度 {alpha}, 当前颜色 {color}".into(),
            hue_label: "选择色相值".into(),
            hue_description: "色相 {hue}, 当前颜色 {color}".into(),
            sv_label: "选择饱和度与明度的值".into(),
            sv_description: "饱和度 {saturation}, 明度 {brightness}, 当前颜色 {color}".into(),
            predefine_description: "选择 {value} 作为颜色".into(),
        },
        datepicker: datepicker_zh_cn(),
        input: InputLocale {
            characters: "{count} / {max} 个字符".into(),
        },
        input_number: InputNumberLocale {
            decrease: "减少数值".into(),
            increase: "增加数值".into(),
        },
        select: SelectLocale {
            loading: "加载中".into(),
            no_match: "无匹配数据".into(),
            no_data: "无数据".into(),
            placeholder: "请选择".into(),
        },
        mention: MentionLocale {
            loading: "加载中".into(),
        },
        dropdown: DropdownLocale {
            toggle_dropdown: "切换下拉选项".into(),
        },
        cascader: CascaderLocale {
            no_match: "无匹配数据".into(),
            loading: "加载中".into(),
            placeholder: "请选择".into(),
            no_data: "暂无数据".into(),
        },
        pagination: PaginationLocale {
            goto: "前往".into(),
            pagesize: "条/页".into(),
            total: "共 {total} 条".into(),
            page_classifier: "页".into(),
            page: "页".into(),
            prev: "上一页".into(),
            next: "下一页".into(),
            current_page: "第 {pager} 页".into(),
            prev_pages: "向前 {pager} 页".into(),
            next_pages: "向后 {pager} 页".into(),
            deprecation_warning:
                "你使用了一些已被废弃的用法，请参考 el-pagination 的官方文档".into(),
        },
        dialog: DialogLocale {
            close: "关闭此对话框".into(),
        },
        drawer: DrawerLocale {
            close: "关闭此对话框".into(),
        },
        messagebox: MessageBoxLocale {
            title: "提示".into(),
            confirm: "确定".into(),
            cancel: "取消".into(),
            error: "输入的数据不合法!".into(),
            close: "关闭此对话框".into(),
        },
        upload: UploadLocale {
            delete_tip: "按 Delete 键可删除".into(),
            delete: "删除".into(),
            preview: "查看图片".into(),
            continue_text: "继续上传".into(),
        },
        slider: SliderLocale {
            default_label: "滑块介于 {min} 至 {max}".into(),
            default_range_start_label: "选择起始值".into(),
            default_range_end_label: "选择结束值".into(),
        },
        table: TableLocale {
            empty_text: "暂无数据".into(),
            confirm_filter: "筛选".into(),
            reset_filter: "重置".into(),
            clear_filter: "全部".into(),
            sum_text: "合计".into(),
            select_all_label: "选择所有行".into(),
            select_row_label: "选择当前行".into(),
            expand_row_label: "展开当前行".into(),
            collapse_row_label: "收起当前行".into(),
            sort_label: "按 {column} 排序".into(),
            filter_label: "按 {column} 过滤".into(),
        },
        tag: TagLocale {
            close: "关闭此标签".into(),
        },
        tour: TourLocale {
            next: "下一步".into(),
            previous: "上一步".into(),
            finish: "结束导览".into(),
            close: "关闭此对话框".into(),
        },
        tree: TreeLocale {
            empty_text: "暂无数据".into(),
        },
        transfer: TransferLocale {
            no_match: "无匹配数据".into(),
            no_data: "无数据".into(),
            titles: ["列表 1".into(), "列表 2".into()],
            filter_placeholder: "请输入搜索内容".into(),
            no_checked_format: "共 {total} 项".into(),
            has_checked_format: "已选 {checked}/{total} 项".into(),
        },
        empty: EmptyLocale {
            description: "暂无数据".into(),
        },
        image: ImageLocale {
            error: "加载失败".into(),
        },
        page_header: PageHeaderLocale {
            title: "返回".into(),
        },
        popconfirm: PopconfirmLocale {
            confirm_button_text: "确定".into(),
            cancel_button_text: "取消".into(),
        },
        carousel: CarouselLocale {
            left_arrow: "上一张幻灯片".into(),
            right_arrow: "下一张幻灯片".into(),
            indicator: "幻灯片切换至索引 {index}".into(),
        },
        input_otp: InputOtpLocale {
            group_label: "一次性密码输入框".into(),
            default_label: "请输入第 {index} 位 OTP 字符".into(),
        },
        form: FormLocale {
            optional: "（可选）".into(),
            default_validate_required: "请输入{label}".into(),
        },
        extensions: LocaleExtensions::new(),
    }
}
