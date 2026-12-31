//! Complete 83-route catalog matching Element Plus `2.14.10` (`Overview` + 82 docs pages).
//!
//! Ground truth: `.ref/element-plus/docs/.vitepress/crowdin/en-US/pages/component.json`.

/// Official Element Plus `2.14.10` documentation category.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Overview,
    Basic,
    Configuration,
    Form,
    Data,
    Navigation,
    Feedback,
    Others,
}

impl Category {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Basic => "basic",
            Self::Configuration => "configuration",
            Self::Form => "form",
            Self::Data => "data",
            Self::Navigation => "navigation",
            Self::Feedback => "feedback",
            Self::Others => "others",
        }
    }

    pub const fn label(self, is_zh: bool) -> &'static str {
        match (self, is_zh) {
            (Self::Overview, true) => "总览",
            (Self::Overview, false) => "Overview",
            (Self::Basic, true) => "基础组件",
            (Self::Basic, false) => "Basic",
            (Self::Configuration, true) => "配置组件",
            (Self::Configuration, false) => "Configuration",
            (Self::Form, true) => "表单组件",
            (Self::Form, false) => "Form",
            (Self::Data, true) => "数据展示",
            (Self::Data, false) => "Data",
            (Self::Navigation, true) => "导航组件",
            (Self::Navigation, false) => "Navigation",
            (Self::Feedback, true) => "反馈组件",
            (Self::Feedback, false) => "Feedback",
            (Self::Others, true) => "其他组件",
            (Self::Others, false) => "Others",
        }
    }
}

/// The 7 official Element Plus component categories (excluding `Overview`).
pub const COMPONENT_CATEGORIES: &[Category] = &[
    Category::Basic,
    Category::Configuration,
    Category::Form,
    Category::Data,
    Category::Navigation,
    Category::Feedback,
    Category::Others,
];

/// Planned delivery wave for each route in `element-plus-rune`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Wave {
    Wave0,
    Wave1,
    Wave2,
    Wave3,
    Wave4,
    Wave5,
}

impl Wave {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Wave0 => "Wave 0",
            Self::Wave1 => "Wave 1",
            Self::Wave2 => "Wave 2",
            Self::Wave3 => "Wave 3",
            Self::Wave4 => "Wave 4",
            Self::Wave5 => "Wave 5",
        }
    }

    pub const fn status_text(self, is_zh: bool) -> &'static str {
        match (self, is_zh) {
            (
                Self::Wave0
                | Self::Wave1
                | Self::Wave2
                | Self::Wave3
                | Self::Wave4
                | Self::Wave5,
                true,
            ) => "已完成",
            (
                Self::Wave0
                | Self::Wave1
                | Self::Wave2
                | Self::Wave3
                | Self::Wave4
                | Self::Wave5,
                false,
            ) => "Available",
        }
    }

    pub const fn is_available(self) -> bool {
        matches!(
            self,
            Self::Wave0 | Self::Wave1 | Self::Wave2 | Self::Wave3 | Self::Wave4 | Self::Wave5
        )
    }
}

/// Metadata entry for one documentation route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteMeta {
    pub slug: &'static str,
    pub en: &'static str,
    pub zh: &'static str,
    pub category: Category,
    pub wave: Wave,
    pub since: Option<&'static str>,
}

impl RouteMeta {
    pub const fn title(self, is_zh: bool) -> &'static str {
        if is_zh { self.zh } else { self.en }
    }

    /// Returns `true` only when this route has a live interactive page implemented.
    pub fn is_live(self) -> bool {
        self.wave.is_available()
            && matches!(
                self.slug,
                "overview"
                    | "button"
                    | "border"
                    | "color"
                    | "container"
                    | "icon"
                    | "layout"
                    | "link"
                    | "text"
                    | "scrollbar"
                    | "space"
                    | "splitter"
                    | "typography"
                    | "config-provider"
                    | "divider"
                    | "watermark"
                    | "alert"
                    | "dialog"
                    | "drawer"
                    | "loading"
                    | "message"
                    | "message-box"
                    | "notification"
                    | "popconfirm"
                    | "popover"
                    | "tooltip"
                    | "affix"
                    | "anchor"
                    | "backtop"
                    | "breadcrumb"
                    | "dropdown"
                    | "menu"
                    | "page-header"
                    | "steps"
                    | "tabs"
                    | "autocomplete"
                    | "cascader"
                    | "checkbox"
                    | "form"
                    | "input"
                    | "input-number"
                    | "input-tag"
                    | "input-otp"
                    | "mention"
                    | "radio"
                    | "rate"
                    | "select"
                    | "slider"
                    | "switch"
                    | "transfer"
                    | "upload"
                    | "avatar"
                    | "badge"
                    | "card"
                    | "carousel"
                    | "collapse"
                    | "descriptions"
                    | "empty"
                    | "image"
                    | "infinite-scroll"
                    | "pagination"
                    | "progress"
                    | "result"
                    | "segmented"
                    | "skeleton"
                    | "statistic"
                    | "table"
                    | "tag"
                    | "timeline"
                    | "tour"
                    | "tree"
                    | "calendar"
                    | "color-picker"
                    | "color-picker-panel"
                    | "date-picker"
                    | "date-picker-panel"
                    | "datetime-picker"
                    | "select-v2"
                    | "table-v2"
                    | "time-picker"
                    | "time-select"
                    | "tree-select"
                    | "tree-v2"
            )
    }

    /// Display status label reflecting actual live implementation state.
    pub fn live_status_text(self, is_zh: bool) -> &'static str {
        match (self.is_live(), is_zh) {
            (true, true) => "已完成",
            (true, false) => "Available",
            (false, true) => "规划中",
            (false, false) => "Planned",
        }
    }
}

/// All 83 routes: `Overview` (1) + 7 official Element Plus `2.14.10` categories (82 pages).
/// Counts: Basic 12, Configuration 1, Form 25, Data 23, Navigation 9, Feedback 10, Others 2.
pub const ALL_ROUTES: &[RouteMeta] = &[
    // Overview (1)
    RouteMeta { slug: "overview", en: "Overview", zh: "总览", category: Category::Overview, wave: Wave::Wave0, since: None },

    // Basic (12)
    RouteMeta { slug: "button", en: "Button", zh: "按钮", category: Category::Basic, wave: Wave::Wave0, since: None },
    RouteMeta { slug: "border", en: "Border", zh: "边框", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "color", en: "Color", zh: "色彩", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "container", en: "Layout Container", zh: "布局容器", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "icon", en: "Icon", zh: "图标", category: Category::Basic, wave: Wave::Wave0, since: None },
    RouteMeta { slug: "layout", en: "Layout", zh: "布局", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "link", en: "Link", zh: "链接", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "text", en: "Text", zh: "文本", category: Category::Basic, wave: Wave::Wave1, since: Some("2.3.0") },
    RouteMeta { slug: "scrollbar", en: "Scrollbar", zh: "滚动条", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "space", en: "Space", zh: "间距", category: Category::Basic, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "splitter", en: "Splitter", zh: "分隔面板", category: Category::Basic, wave: Wave::Wave1, since: Some("2.10.0") },
    RouteMeta { slug: "typography", en: "Typography", zh: "排版", category: Category::Basic, wave: Wave::Wave1, since: None },

    // Configuration (1)
    RouteMeta { slug: "config-provider", en: "Config Provider", zh: "全局配置", category: Category::Configuration, wave: Wave::Wave0, since: None },

    // Form (25)
    RouteMeta { slug: "autocomplete", en: "Autocomplete", zh: "自动补全", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "cascader", en: "Cascader", zh: "级联选择器", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "checkbox", en: "Checkbox", zh: "多选框", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "color-picker-panel", en: "Color Picker Panel", zh: "取色器面板", category: Category::Form, wave: Wave::Wave5, since: Some("2.11.0") },
    RouteMeta { slug: "color-picker", en: "Color Picker", zh: "取色器", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "date-picker-panel", en: "Date Picker Panel", zh: "日期选择器面板", category: Category::Form, wave: Wave::Wave5, since: Some("2.11.0") },
    RouteMeta { slug: "date-picker", en: "Date Picker", zh: "日期选择器", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "datetime-picker", en: "DateTime Picker", zh: "日期时间选择器", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "form", en: "Form", zh: "表单", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "input", en: "Input", zh: "输入框", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "input-number", en: "Input Number", zh: "数字输入框", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "input-tag", en: "Input Tag", zh: "标签输入框", category: Category::Form, wave: Wave::Wave3, since: Some("2.9.0") },
    RouteMeta { slug: "input-otp", en: "Input OTP", zh: "验证码输入框", category: Category::Form, wave: Wave::Wave3, since: Some("2.14.0") },
    RouteMeta { slug: "mention", en: "Mention", zh: "提及", category: Category::Form, wave: Wave::Wave3, since: Some("2.8.0") },
    RouteMeta { slug: "radio", en: "Radio", zh: "单选框", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "rate", en: "Rate", zh: "评分", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "select", en: "Select", zh: "选择器", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "select-v2", en: "Virtualized Select", zh: "虚拟化选择器", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "slider", en: "Slider", zh: "滑块", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "switch", en: "Switch", zh: "开关", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "time-picker", en: "Time Picker", zh: "时间选择器", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "time-select", en: "Time Select", zh: "时间选择", category: Category::Form, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "transfer", en: "Transfer", zh: "穿梭框", category: Category::Form, wave: Wave::Wave3, since: None },
    RouteMeta { slug: "tree-select", en: "TreeSelect", zh: "树形选择", category: Category::Form, wave: Wave::Wave5, since: Some("2.1.8") },
    RouteMeta { slug: "upload", en: "Upload", zh: "上传", category: Category::Form, wave: Wave::Wave3, since: None },

    // Data (23)
    RouteMeta { slug: "avatar", en: "Avatar", zh: "头像", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "badge", en: "Badge", zh: "徽章", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "calendar", en: "Calendar", zh: "日历", category: Category::Data, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "card", en: "Card", zh: "卡片", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "carousel", en: "Carousel", zh: "走马灯", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "collapse", en: "Collapse", zh: "折叠面板", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "descriptions", en: "Descriptions", zh: "描述列表", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "empty", en: "Empty", zh: "空状态", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "image", en: "Image", zh: "图片", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "infinite-scroll", en: "Infinite Scroll", zh: "无限滚动", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "pagination", en: "Pagination", zh: "分页", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "progress", en: "Progress", zh: "进度条", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "result", en: "Result", zh: "结果", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "skeleton", en: "Skeleton", zh: "骨架屏", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "table", en: "Table", zh: "表格", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "table-v2", en: "Virtualized Table", zh: "虚拟化表格", category: Category::Data, wave: Wave::Wave5, since: Some("2.2.0") },
    RouteMeta { slug: "tag", en: "Tag", zh: "标签", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "timeline", en: "Timeline", zh: "时间线", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "tour", en: "Tour", zh: "漫游式引导", category: Category::Data, wave: Wave::Wave4, since: Some("2.5.0") },
    RouteMeta { slug: "tree", en: "Tree", zh: "树形控件", category: Category::Data, wave: Wave::Wave4, since: None },
    RouteMeta { slug: "tree-v2", en: "Virtualized Tree", zh: "虚拟化树形控件", category: Category::Data, wave: Wave::Wave5, since: None },
    RouteMeta { slug: "statistic", en: "Statistic", zh: "统计数值", category: Category::Data, wave: Wave::Wave4, since: Some("2.2.30") },
    RouteMeta { slug: "segmented", en: "Segmented", zh: "分段控制器", category: Category::Data, wave: Wave::Wave4, since: Some("2.7.0") },

    // Navigation (9)
    RouteMeta { slug: "affix", en: "Affix", zh: "固钉", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "anchor", en: "Anchor", zh: "锚点", category: Category::Navigation, wave: Wave::Wave2, since: Some("2.6.0") },
    RouteMeta { slug: "backtop", en: "Backtop", zh: "回到顶部", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "breadcrumb", en: "Breadcrumb", zh: "面包屑", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "dropdown", en: "Dropdown", zh: "下拉菜单", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "menu", en: "Menu", zh: "菜单", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "page-header", en: "Page Header", zh: "页头", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "steps", en: "Steps", zh: "步骤条", category: Category::Navigation, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "tabs", en: "Tabs", zh: "标签页", category: Category::Navigation, wave: Wave::Wave2, since: None },

    // Feedback (10)
    RouteMeta { slug: "alert", en: "Alert", zh: "提示", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "dialog", en: "Dialog", zh: "对话框", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "drawer", en: "Drawer", zh: "抽屉", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "loading", en: "Loading", zh: "加载", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "message", en: "Message", zh: "消息提示", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "message-box", en: "Message Box", zh: "消息弹出框", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "notification", en: "Notification", zh: "通知", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "popconfirm", en: "Popconfirm", zh: "气泡确认框", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "popover", en: "Popover", zh: "气泡卡片", category: Category::Feedback, wave: Wave::Wave2, since: None },
    RouteMeta { slug: "tooltip", en: "Tooltip", zh: "文字提示", category: Category::Feedback, wave: Wave::Wave2, since: None },

    // Others (2)
    RouteMeta { slug: "divider", en: "Divider", zh: "分割线", category: Category::Others, wave: Wave::Wave1, since: None },
    RouteMeta { slug: "watermark", en: "Watermark", zh: "水印", category: Category::Others, wave: Wave::Wave1, since: Some("2.4.0") },
];

/// Looks up a route by slug (case-insensitive, trims leading `/`).
pub fn find_route(slug: &str) -> Option<&'static RouteMeta> {
    let trimmed = slug.trim().trim_start_matches('/');
    ALL_ROUTES
        .iter()
        .find(|r| r.slug.eq_ignore_ascii_case(trimmed))
}

/// Returns all routes belonging to `category`.
pub fn routes_in_category(category: Category) -> impl Iterator<Item = &'static RouteMeta> {
    ALL_ROUTES.iter().filter(move |r| r.category == category)
}

/// Counts routes belonging to `category`.
pub fn count_in_category(category: Category) -> usize {
    routes_in_category(category).count()
}

/// Counts routes currently implemented and live in the gallery.
pub fn available_route_count() -> usize {
    ALL_ROUTES.iter().filter(|r| r.is_live()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_catalog_matches_official_element_plus_2_14_10_counts() {
        assert_eq!(ALL_ROUTES.len(), 83);
        assert_eq!(count_in_category(Category::Overview), 1);
        assert_eq!(count_in_category(Category::Basic), 12);
        assert_eq!(count_in_category(Category::Configuration), 1);
        assert_eq!(count_in_category(Category::Form), 25);
        assert_eq!(count_in_category(Category::Data), 23);
        assert_eq!(count_in_category(Category::Navigation), 9);
        assert_eq!(count_in_category(Category::Feedback), 10);
        assert_eq!(count_in_category(Category::Others), 2);
        assert_eq!(
            COMPONENT_CATEGORIES
                .iter()
                .map(|c| count_in_category(*c))
                .sum::<usize>(),
            82
        );
    }

    #[test]
    fn all_slugs_are_unique_and_wave0_routes_exist() {
        let mut seen = std::collections::HashSet::new();
        for r in ALL_ROUTES {
            assert!(seen.insert(r.slug), "duplicate route slug: {}", r.slug);
        }
        for slug in ["overview", "button", "icon", "config-provider"] {
            let route = find_route(slug).expect("wave 0 route must exist");
            assert_eq!(route.wave, Wave::Wave0);
            assert!(route.is_live());
        }
        for slug in [
            "border",
            "color",
            "container",
            "layout",
            "link",
            "text",
            "scrollbar",
            "space",
            "splitter",
            "typography",
            "divider",
            "watermark",
        ] {
            let route = find_route(slug).expect("wave 1 route must exist");
            assert_eq!(route.wave, Wave::Wave1);
            assert!(route.is_live());
        }
        for slug in [
            "alert",
            "dialog",
            "drawer",
            "loading",
            "message",
            "message-box",
            "notification",
            "popconfirm",
            "popover",
            "tooltip",
            "affix",
            "anchor",
            "backtop",
            "breadcrumb",
            "dropdown",
            "menu",
            "page-header",
            "steps",
            "tabs",
        ] {
            let route = find_route(slug).expect("wave 2 route must exist");
            assert_eq!(route.wave, Wave::Wave2);
            assert!(route.is_live());
        }
        for slug in [
            "autocomplete",
            "cascader",
            "checkbox",
            "form",
            "input",
            "input-number",
            "input-tag",
            "input-otp",
            "mention",
            "radio",
            "rate",
            "select",
            "slider",
            "switch",
            "transfer",
            "upload",
        ] {
            let route = find_route(slug).expect("wave 3 route must exist");
            assert_eq!(route.wave, Wave::Wave3);
            assert!(route.is_live());
        }
        for slug in [
            "avatar",
            "badge",
            "card",
            "carousel",
            "collapse",
            "descriptions",
            "empty",
            "image",
            "infinite-scroll",
            "pagination",
            "progress",
            "result",
            "segmented",
            "skeleton",
            "statistic",
            "table",
            "tag",
            "timeline",
            "tour",
            "tree",
        ] {
            let route = find_route(slug).expect("wave 4 route must exist");
            assert_eq!(route.wave, Wave::Wave4);
            assert!(route.is_live());
        }
        for slug in [
            "color-picker-panel",
            "color-picker",
            "date-picker-panel",
            "date-picker",
            "datetime-picker",
            "time-picker",
            "time-select",
            "calendar",
            "tree-select",
            "select-v2",
            "table-v2",
            "tree-v2",
        ] {
            let route = find_route(slug).expect("wave 5 route must exist");
            assert_eq!(route.wave, Wave::Wave5);
            assert!(route.is_live());
        }
        assert_eq!(available_route_count(), 83);
    }
}
