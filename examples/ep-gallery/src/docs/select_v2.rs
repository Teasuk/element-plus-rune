//! Interactive Element Plus `2.14.10` `SelectV2` (Virtualized Select) documentation page.
//!
//! Covers all 20 official demos in `.ref/element-plus/docs/examples/select-v2/`:
//! `basic-usage`, `disabled`, `clearable`, `multiple`, `hide-extra-tags`, `grouping`,
//! `filterable`, `allow-create`, `remote-search`, `customized-option`, `custom-header`,
//! `custom-footer`, `custom-loading`, `custom-tag`, `custom-label`, `custom-width`,
//! `empty-values`, `props`, `size`, `use-valueKey`.

use std::rc::Rc;

use element_plus_rune::basic::Button;
use element_plus_rune::form::select_v2::{
    DEFAULT_SELECT_V2_HEIGHT, DEFAULT_SELECT_V2_ITEM_HEIGHT, SelectV2, SelectV2FitWidth,
    SelectV2Group, SelectV2Option, SelectV2Props,
};
use element_plus_rune::form::{Checkbox, Input};
use element_plus_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::{Category, RouteMeta, Wave, find_route};

const LOG_KEY: &str = "ep-doc-select-v2/log";
const HEADER_KEY: &str = "ep-doc-select-v2/header-values";
const FOOTER_KEY: &str = "ep-doc-select-v2/footer-state";
const REMOTE_KEY: &str = "ep-doc-select-v2/remote-query";
const EMPTY_INFO_KEY: &str = "ep-doc-select-v2/empty-info";

const INITIALS: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];

const US_STATES: &[&str] = &[
    "Alabama",
    "Alaska",
    "Arizona",
    "Arkansas",
    "California",
    "Colorado",
    "Connecticut",
    "Delaware",
    "Florida",
    "Georgia",
    "Hawaii",
    "Idaho",
    "Illinois",
    "Indiana",
    "Iowa",
    "Kansas",
    "Kentucky",
    "Louisiana",
    "Maine",
    "Maryland",
    "Massachusetts",
    "Michigan",
    "Minnesota",
    "Mississippi",
    "Missouri",
    "Montana",
    "Nebraska",
    "Nevada",
    "New Hampshire",
    "New Jersey",
    "New Mexico",
    "New York",
    "North Carolina",
    "North Dakota",
    "Ohio",
    "Oklahoma",
    "Oregon",
    "Pennsylvania",
    "Rhode Island",
    "South Carolina",
    "South Dakota",
    "Tennessee",
    "Texas",
    "Utah",
    "Vermont",
    "Virginia",
    "Washington",
    "West Virginia",
    "Wisconsin",
    "Wyoming",
];

static FALLBACK_ROUTE: RouteMeta = RouteMeta {
    slug: "select-v2",
    en: "Virtualized Select",
    zh: "虚拟化选择器",
    category: Category::Form,
    wave: Wave::Wave5,
    since: None,
};

#[derive(Clone, Debug, Default)]
struct SelectV2DemoLog {
    last_value: Option<String>,
    clear_count: usize,
    created_count: usize,
}

#[derive(Clone, Debug, Default)]
struct FooterState {
    adding: bool,
    draft: String,
    custom_options: Vec<String>,
}

#[derive(Clone)]
struct CachedSelectV2Opts(Rc<Vec<SelectV2Option>>);

fn cached_options(cx: &UiCtx, count: usize) -> Rc<Vec<SelectV2Option>> {
    let key = format!("sv2-doc-opts-{count}");
    cx.store()
        .get_or_insert_with(cx.scope(), &key, || {
            CachedSelectV2Opts(Rc::new(make_options(count)))
        })
        .0
}

fn cached_grouped_options(cx: &UiCtx) -> Rc<Vec<SelectV2Option>> {
    cx.store()
        .get_or_insert_with(cx.scope(), "sv2-doc-opts-grouped", || {
            CachedSelectV2Opts(Rc::new(make_grouped_options()))
        })
        .0
}

fn make_options(count: usize) -> Vec<SelectV2Option> {
    (0..count)
        .map(|idx| {
            SelectV2Option::new(
                format!("Option {}", idx + 1),
                format!("{}{idx}", INITIALS[idx % 10]),
            )
        })
        .collect()
}

fn make_disabled_options(count: usize) -> Vec<SelectV2Option> {
    (0..count)
        .map(|idx| {
            SelectV2Option::new(
                format!("Option{}", idx + 1),
                format!("{}{idx}", INITIALS[idx % 10]),
            )
            .disabled(idx % 10 == 0)
        })
        .collect()
}

fn make_grouped_options() -> Vec<SelectV2Option> {
    (0..10)
        .map(|g| {
            let group_no = g + 1;
            let children = (0..100).map(move |idx| {
                let n = idx + 1 + 100 * g;
                SelectV2Option::new(
                    format!("Option {n}"),
                    format!("{}{n}", INITIALS[idx % 10]),
                )
            });
            SelectV2Group::new(format!("Group {group_no}"), children)
        })
        .collect()
}

fn make_color_options() -> Vec<SelectV2Option> {
    [
        ("#E63415", "red"),
        ("#FF6600", "orange"),
        ("#FFDE0A", "yellow"),
        ("#1EC79D", "green"),
        ("#14CCCC", "cyan"),
        ("#4167F0", "blue"),
        ("#6222C9", "purple"),
    ]
    .into_iter()
    .map(|(h, lbl)| {
        let raw = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0x409EFF);
        SelectV2Option::new(h, lbl).tag_color(hex(raw))
    })
    .collect()
}

fn record_single(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val: &str, _| {
        store.update(&scope, LOG_KEY, SelectV2DemoLog::default, |log| {
            log.last_value = Some(if val.is_empty() {
                "(empty)".into()
            } else {
                val.to_owned()
            });
        });
    }
}

fn record_multi(cx: &UiCtx) -> impl Fn(&[String], &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |vals: &[String], _| {
        store.update(&scope, LOG_KEY, SelectV2DemoLog::default, |log| {
            log.last_value = Some(format!("[{} selected]", vals.len()));
        });
    }
}

fn record_clear(cx: &UiCtx) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        store.update(&scope, LOG_KEY, SelectV2DemoLog::default, |log| {
            log.clear_count += 1;
            log.last_value = Some("(cleared)".into());
        });
    }
}

fn record_create(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val: &str, _| {
        store.update(&scope, LOG_KEY, SelectV2DemoLog::default, |log| {
            log.created_count += 1;
            log.last_value = Some(format!("created:{val}"));
        });
    }
}

/// Renders one standalone `select-v2` demo by official `.vue` filename stem.
pub fn render_demo(demo_id: &str, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "disabled" => build_disabled(cx),
        "clearable" => build_clearable(cx),
        "multiple" => build_multiple(cx),
        "hide-extra-tags" => build_hide_extra_tags(cx),
        "grouping" => build_grouping(cx),
        "filterable" => build_filterable(cx),
        "allow-create" => build_allow_create(cx),
        "remote-search" => build_remote_search(cx),
        "customized-option" => build_customized_option(cx),
        "custom-header" => build_custom_header(cx),
        "custom-footer" => build_custom_footer(cx),
        "custom-loading" => build_custom_loading(cx),
        "custom-tag" => build_custom_tag(cx),
        "custom-label" => build_custom_label(cx),
        "custom-width" => build_custom_width(cx),
        "empty-values" => build_empty_values(cx),
        "props" => build_props(cx),
        "size" => build_size(cx),
        "use-valueKey" => build_use_value_key(cx),
        _ => return None,
    })
}

/// Renders the complete `SelectV2` documentation page covering all 20 official demos.
pub fn page(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let route = find_route("select-v2").unwrap_or(&FALLBACK_ROUTE);
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<SelectV2DemoLog>(cx.scope(), LOG_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "虚拟化选择器仅渲染可视区域内的选项行与上下占位块，轻松承载 1,000–5,000+ 条数据，支持多选折叠标签、筛选、创建、远程搜索、分组、自定义模板与滚动条常驻。"
    } else {
        "Virtualized select renders only the visible slice plus overscan spacers so lists with 1,000–5,000+ options stay fast and smooth while supporting multi-select, filtering, allow-create, remote search, grouping, custom renderers, and always-on scrollbars."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "清空次数" } else { "Clears" },
                log.clear_count
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "创建条目" } else { "Created" },
                log.created_count
            ),
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        ))
        .child(
            text(format!(
                "{}: {}",
                if is_zh { "最近选择" } else { "Last value" },
                log.last_value
                    .as_deref()
                    .unwrap_or(if is_zh { "暂无" } else { "None" })
            ))
            .font(theme.font_sm())
            .color(theme.text_color_secondary),
        );

    col()
        .key("ep-doc-select-v2")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "sv2-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Virtualized dropdown with 5,000 options and O(visible rows) rendering.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "1,000 filterable multi-select options with every 10th disabled, plus a disabled control.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-clearable",
            if is_zh { "可清空 (clearable)" } else { "Clearable" },
            "Multiple and single virtualized selects with `FieldClearButton`.",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-multiple",
            if is_zh { "基础多选 (multiple)" } else { "Multiple select" },
            "Select multiple entries across 1,000 virtualized options.",
            build_multiple(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-hide-extra-tags",
            if is_zh { "折叠多余标签 (hide-extra-tags)" } else { "Hide extra tags" },
            "Demonstrates `collapse_tags`, `collapse_tags_tooltip`, and `max_collapse_tags(3)`.",
            build_hide_extra_tags(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-grouping",
            if is_zh { "选项分组 (grouping)" } else { "Grouping" },
            "10 virtualized groups × 100 options (1,000 total) with keyboard skipping of group headers.",
            build_grouping(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-filterable",
            if is_zh { "可筛选 (filterable)" } else { "Filterable" },
            "Live filtering over 2,000 options with instant scroll reset to top.",
            build_filterable(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-allow-create",
            if is_zh { "创建条目 (allow-create)" } else { "Allow create" },
            "Multiple, single, and `reserve_keyword(false)` over 1,000 options.",
            build_allow_create(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-remote-search",
            if is_zh { "远程搜索 (remote-search)" } else { "Remote search" },
            "Remote filtering mode with default and `remote_show_suffix(true)` variants.",
            build_remote_search(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-customized-option",
            if is_zh { "自定义选项 (customized-option)" } else { "Customized option" },
            "Custom `option_renderer` displaying label + secondary value metadata across 1,000 options.",
            build_customized_option(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-header",
            if is_zh { "自定义头部 (custom-header)" } else { "Custom header" },
            "Header `Checkbox` supporting Select All / indeterminate across 1,000 options.",
            build_custom_header(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-footer",
            if is_zh { "自定义底部 (custom-footer)" } else { "Custom footer" },
            "Inline option creation footer with automatic `SelectV2::scroll_to_index`.",
            build_custom_footer(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-loading",
            if is_zh { "自定义加载 (custom-loading)" } else { "Custom loading" },
            "Built-in `CircularArc` spinner and custom 4-dot `loading_renderer` slot.",
            build_custom_loading(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-tag",
            if is_zh { "自定义标签 (custom-tag)" } else { "Custom tag" },
            "Color swatch options rendered with custom colored square tags.",
            build_custom_tag(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-label",
            if is_zh { "自定义标签文本 (custom-label)" } else { "Custom label" },
            "Custom `label_renderer` inside both single and multiple triggers over 1,000 options.",
            build_custom_label(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-custom-width",
            if is_zh { "自定义下拉宽度 (custom-width)" } else { "Custom width" },
            "Compares `SelectV2FitWidth::Off`, `MatchTrigger`, and `Fixed(440.0)` with long labels.",
            build_custom_width(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-empty-values",
            if is_zh { "空值配置 (empty-values)" } else { "Empty values" },
            "Treats empty string `\"\"` (`All`) as a valid option using `empty_values(vec![])`.",
            build_empty_values(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-props",
            if is_zh { "字段映射 (props)" } else { "Custom props mapping" },
            "Configures `SelectV2Props::new(\"id\", \"name\")` descriptor across 1,000 options.",
            build_props(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-size",
            if is_zh { "不同尺寸 (size)" } else { "Sizes" },
            "Official sizes `Large` (40px), `Default` (32px), and `Small` (24px) over 1,000 options.",
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "sv2-demo-use-valueKey",
            if is_zh { "对象键 (use-valueKey)" } else { "Value key" },
            "Uses `value_key(\"name\")` for structured object options across 1,000 items.",
            build_use_value_key(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "SelectV2 属性" } else { "SelectV2 Attributes" },
            SELECT_V2_API_ROWS,
            cx,
        ))
}

fn build_basic_usage(cx: &UiCtx) -> El {
    SelectV2::new("sv2-basic")
        .width(240.0)
        .scrollbar_always_on(true)
        .options_shared(cached_options(cx, 5000))
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    let opts = make_disabled_options(1000);
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .child(
            SelectV2::new("sv2-dis-opts")
                .width(240.0)
                .filterable(true)
                .multiple(true)
                .options(opts.clone())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-dis-all")
                .width(240.0)
                .disabled(true)
                .filterable(true)
                .multiple(true)
                .options(opts)
                .build(cx),
        )
}

fn build_clearable(cx: &UiCtx) -> El {
    let opts = make_options(1000);
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .child(
            SelectV2::new("sv2-clr-multi")
                .width(240.0)
                .multiple(true)
                .clearable(true)
                .default_values(["Option 1".into(), "Option 2".into()])
                .options(opts.clone())
                .on_multi_change_any(record_multi(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-clr-single")
                .width(240.0)
                .clearable(true)
                .default_value("Option 3")
                .options(opts)
                .on_change_any(record_single(cx))
                .on_clear_any(record_clear(cx))
                .build(cx),
        )
}

fn build_multiple(cx: &UiCtx) -> El {
    SelectV2::new("sv2-multi")
        .width(240.0)
        .multiple(true)
        .default_values(["Option 1".into(), "Option 2".into()])
        .options_shared(cached_options(cx, 1000))
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_hide_extra_tags(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = make_options(1000);
    let labeled = |title: &'static str, child: El| {
        col()
            .gap(6.0)
            .child(
                text(title)
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            )
            .child(child)
    };
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(labeled(
            "use collapse-tags",
            SelectV2::new("sv2-hide-collapse")
                .width(240.0)
                .multiple(true)
                .collapse_tags(true)
                .options(opts.clone())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
        .child(labeled(
            "use collapse-tags-tooltip",
            SelectV2::new("sv2-hide-tip")
                .width(240.0)
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .options(opts.clone())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
        .child(labeled(
            "use max-collapse-tags",
            SelectV2::new("sv2-hide-max3")
                .width(240.0)
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .max_collapse_tags(3)
                .options(opts)
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
}

fn build_grouping(cx: &UiCtx) -> El {
    SelectV2::new("sv2-grouping")
        .width(240.0)
        .filterable(true)
        .multiple(true)
        .options_shared(cached_grouped_options(cx))
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_filterable(cx: &UiCtx) -> El {
    SelectV2::new("sv2-filterable")
        .width(240.0)
        .filterable(true)
        .multiple(true)
        .options_shared(cached_options(cx, 2000))
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_allow_create(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = make_options(1000);
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .child(
                    SelectV2::new("sv2-create-multi")
                        .width(240.0)
                        .allow_create(true)
                        .default_first_option(true)
                        .filterable(true)
                        .multiple(true)
                        .clearable(true)
                        .options(opts.clone())
                        .on_create_any(record_create(cx))
                        .on_multi_change_any(record_multi(cx))
                        .build(cx),
                )
                .child(
                    SelectV2::new("sv2-create-single")
                        .width(240.0)
                        .allow_create(true)
                        .default_first_option(true)
                        .filterable(true)
                        .clearable(true)
                        .options(opts.clone())
                        .on_create_any(record_create(cx))
                        .on_change_any(record_single(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("set reserve-keyword false")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    SelectV2::new("sv2-create-no-reserve")
                        .width(240.0)
                        .allow_create(true)
                        .default_first_option(true)
                        .filterable(true)
                        .multiple(true)
                        .clearable(true)
                        .reserve_keyword(false)
                        .options(opts)
                        .on_create_any(record_create(cx))
                        .on_multi_change_any(record_multi(cx))
                        .build(cx),
                ),
        )
}

fn build_remote_search(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let query = store
        .get::<String>(&scope, REMOTE_KEY)
        .unwrap_or_default();
    let q_lower = query.trim().to_lowercase();
    let filtered: Vec<SelectV2Option> = if q_lower.is_empty() {
        Vec::new()
    } else {
        US_STATES
            .iter()
            .filter(|s| s.to_lowercase().contains(&q_lower))
            .map(|s| SelectV2Option::new(format!("value:{s}"), format!("label:{s}")))
            .collect()
    };

    let theme = cx.theme();
    let st1 = store.clone();
    let sc1 = scope.clone();
    let st2 = store;
    let sc2 = scope;
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("default")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    SelectV2::new("sv2-remote-default")
                        .width(240.0)
                        .multiple(true)
                        .filterable(true)
                        .remote(true)
                        .clearable(true)
                        .placeholder("Please enter a keyword")
                        .options(filtered.clone())
                        .on_filter_any(move |q, _| {
                            st1.set(&sc1, REMOTE_KEY, q.to_owned());
                        })
                        .on_multi_change_any(record_multi(cx))
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("use remote-show-suffix")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    SelectV2::new("sv2-remote-suffix")
                        .width(240.0)
                        .multiple(true)
                        .filterable(true)
                        .remote(true)
                        .remote_show_suffix(true)
                        .clearable(true)
                        .placeholder("Please enter a keyword")
                        .options(filtered)
                        .on_filter_any(move |q, _| {
                            st2.set(&sc2, REMOTE_KEY, q.to_owned());
                        })
                        .on_multi_change_any(record_multi(cx))
                        .build(cx),
                ),
        )
}

fn build_customized_option(cx: &UiCtx) -> El {
    SelectV2::new("sv2-custom-opt")
        .width(240.0)
        .filterable(true)
        .multiple(true)
        .options_shared(cached_options(cx, 1000))
        .option_renderer(|inner_cx, opt, _| {
            let th = inner_cx.theme();
            row()
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text(opt.label.clone())
                        .font(th.font_base())
                        .color(th.text_color_primary),
                )
                .child(
                    text(opt.value.clone())
                        .font(th.font_sm())
                        .color(th.text_color_secondary)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x(),
                )
        })
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_custom_header(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let opts = make_options(1000);
    let selected = store
        .get::<Vec<String>>(&scope, HEADER_KEY)
        .unwrap_or_default();
    let check_all = !selected.is_empty() && selected.len() == opts.len();
    let indeterminate = !selected.is_empty() && selected.len() < opts.len();

    let all_values: Vec<String> = opts.iter().map(|o| o.value.clone()).collect();
    let st_hdr = store.clone();
    let sc_hdr = scope.clone();
    let header = Checkbox::new("All")
        .key("sv2-hdr-check-all")
        .checked(check_all)
        .indeterminate(indeterminate)
        .on_change_any(move |_, checked, _| {
            let next = if checked {
                all_values.clone()
            } else {
                Vec::new()
            };
            st_hdr.set(&sc_hdr, HEADER_KEY, next);
        })
        .build(cx);

    let st_chg = store.clone();
    let sc_chg = scope.clone();
    let st_clr = store;
    let sc_clr = scope;
    SelectV2::new("sv2-custom-header")
        .width(240.0)
        .multiple(true)
        .clearable(true)
        .collapse_tags(true)
        .max_collapse_tags(1)
        .placeholder("Select")
        .values(selected)
        .header(header)
        .options(opts)
        .on_multi_change_any(move |vals, _| {
            st_chg.set(&sc_chg, HEADER_KEY, vals.to_vec());
        })
        .on_clear_any(move |_| {
            st_clr.set(&sc_clr, HEADER_KEY, Vec::<String>::new());
        })
        .build(cx)
}

fn build_custom_footer(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let fstate = store
        .get::<FooterState>(&scope, FOOTER_KEY)
        .unwrap_or_default();

    let mut opts = make_options(1000);
    for custom in &fstate.custom_options {
        opts.push(SelectV2Option::new(custom.clone(), custom.clone()));
    }
    let total_len = opts.len();

    let footer = if !fstate.adding {
        let st_open = store.clone();
        let sc_open = scope.clone();
        Button::new("Add an option")
            .key("sv2-ftr-add")
            .size(ComponentSize::Small)
            .text(true)
            .bg(true)
            .on_press_any(move |_| {
                st_open.update(&sc_open, FOOTER_KEY, FooterState::default, |fs| {
                    fs.adding = true;
                });
            })
            .build(cx)
    } else {
        let st_inp = store.clone();
        let sc_inp = scope.clone();
        let st_ok = store.clone();
        let sc_ok = scope.clone();
        let st_cancel = store;
        let sc_cancel = scope;
        col()
            .w_full()
            .gap(8.0)
            .child(
                Input::new("sv2-ftr-input")
                    .size(ComponentSize::Small)
                    .placeholder("input option name")
                    .value(fstate.draft.clone())
                    .on_input_handler(Rc::new(move |_, text_val, _| {
                        st_inp.update(&sc_inp, FOOTER_KEY, FooterState::default, |fs| {
                            fs.draft = text_val.to_owned();
                        });
                    }))
                    .build(cx),
            )
            .child(
                row()
                    .gap(6.0)
                    .child(
                        Button::new("confirm")
                            .key("sv2-ftr-confirm")
                            .size(ComponentSize::Small)
                            .primary()
                            .on_press_any(move |_| {
                                let mut created_idx = None;
                                st_ok.update(&sc_ok, FOOTER_KEY, FooterState::default, |fs| {
                                    let name = fs.draft.trim();
                                    let label = if name.is_empty() {
                                        format!("Custom {}", fs.custom_options.len() + 1)
                                    } else {
                                        name.to_owned()
                                    };
                                    fs.custom_options.push(label);
                                    fs.draft.clear();
                                    fs.adding = false;
                                    created_idx = Some(total_len);
                                });
                                if let Some(idx) = created_idx {
                                    SelectV2::scroll_to_index(
                                        &st_ok,
                                        &sc_ok,
                                        "sv2-custom-footer",
                                        idx,
                                        DEFAULT_SELECT_V2_ITEM_HEIGHT,
                                        DEFAULT_SELECT_V2_HEIGHT,
                                    );
                                }
                            })
                            .build(cx),
                    )
                    .child(
                        Button::new("cancel")
                            .key("sv2-ftr-cancel")
                            .size(ComponentSize::Small)
                            .on_press_any(move |_| {
                                st_cancel.update(
                                    &sc_cancel,
                                    FOOTER_KEY,
                                    FooterState::default,
                                    |fs| {
                                        fs.draft.clear();
                                        fs.adding = false;
                                    },
                                );
                            })
                            .build(cx),
                    ),
            )
    };

    SelectV2::new("sv2-custom-footer")
        .width(240.0)
        .placeholder("Select")
        .footer(footer)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_custom_loading(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let opts = make_options(100);
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(
            col()
                .gap(6.0)
                .child(
                    text("loading icon 1 (CircularArc)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    SelectV2::new("sv2-loading-1")
                        .width(240.0)
                        .multiple(true)
                        .filterable(true)
                        .remote(true)
                        .loading(true)
                        .placeholder("Please enter a keyword")
                        .options(opts.clone())
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(6.0)
                .child(
                    text("loading icon 2 (custom 4-dot slot)")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    SelectV2::new("sv2-loading-2")
                        .width(240.0)
                        .multiple(true)
                        .filterable(true)
                        .remote(true)
                        .loading(true)
                        .placeholder("Please enter a keyword")
                        .loading_renderer(|inner_cx| {
                            let c = inner_cx.theme().primary.base;
                            let dot = |alpha: f32| {
                                el().w(6.0).h(6.0).radius(3.0).fill(c.alpha(alpha))
                            };
                            col()
                                .gap(4.0)
                                .center()
                                .child(row().gap(4.0).child(dot(0.35)).child(dot(0.6)))
                                .child(row().gap(4.0).child(dot(0.85)).child(dot(1.0)))
                        })
                        .options(opts)
                        .build(cx),
                ),
        )
}

fn build_custom_tag(cx: &UiCtx) -> El {
    let colors = make_color_options();
    let defaults: Vec<String> = colors.iter().map(|c| c.value.clone()).collect();
    SelectV2::new("sv2-custom-tag")
        .width(260.0)
        .multiple(true)
        .placeholder("Select")
        .default_values(defaults)
        .options(colors)
        .option_renderer(|inner_cx, opt, _| {
            let swatch = opt.tag_color.unwrap_or(Color::TRANSPARENT);
            row()
                .gap(8.0)
                .center_y()
                .child(el().w(14.0).h(14.0).radius(3.0).fill(swatch))
                .child(
                    text(opt.label.clone())
                        .font(inner_cx.theme().font_base())
                        .color(swatch),
                )
        })
        .tag_renderer(|_, opt| {
            let swatch = opt.tag_color.unwrap_or(Color::TRANSPARENT);
            el().w(18.0).h(18.0).radius(4.0).fill(swatch)
        })
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn render_custom_label(inner_cx: &UiCtx, opt: &SelectV2Option) -> El {
    let th = inner_cx.theme();
    row()
        .gap(4.0)
        .center_y()
        .child(
            text(format!("{}:", opt.label))
                .font(th.font_sm())
                .color(th.text_color_regular),
        )
        .child(
            text(opt.value.clone())
                .font(TextStyle::new(th.font_size_small, 700.0))
                .color(th.text_color_primary),
        )
}

fn build_custom_label(cx: &UiCtx) -> El {
    let opts = make_options(1000);
    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(
            SelectV2::new("sv2-custom-label-single")
                .width(240.0)
                .clearable(true)
                .placeholder("Select")
                .default_value("Option 1")
                .options(opts.clone())
                .label_renderer(render_custom_label)
                .on_change_any(record_single(cx))
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-custom-label-multi")
                .width(260.0)
                .clearable(true)
                .multiple(true)
                .placeholder("Select")
                .default_values(["Option 1".into()])
                .options(opts)
                .label_renderer(render_custom_label)
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        )
}

fn build_custom_width(cx: &UiCtx) -> El {
    let opts: Vec<SelectV2Option> = (0..1000)
        .map(|idx| {
            let dashes = "-".repeat((idx + 24) / 25);
            SelectV2Option::new(
                format!("Option {}", idx + 1),
                format!("{}{idx}{dashes}", INITIALS[idx % 10]),
            )
        })
        .collect();
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .child(
            SelectV2::new("sv2-width-off")
                .width(240.0)
                .fit_input_width(SelectV2FitWidth::Off)
                .options(opts.clone())
                .on_change_any(record_single(cx))
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-width-match")
                .width(240.0)
                .fit_input_width(SelectV2FitWidth::MatchTrigger)
                .options(opts.clone())
                .on_change_any(record_single(cx))
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-width-440")
                .width(240.0)
                .fit_input_width_px(440.0)
                .options(opts)
                .option_renderer(|inner_cx, opt, _| {
                    text(format!("{}{}", opt.value, opt.label))
                        .font(inner_cx.theme().font_base())
                        .color(inner_cx.theme().text_color_regular)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x()
                })
                .on_change_any(record_single(cx))
                .build(cx),
        )
}

fn build_empty_values(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let info = store.get::<String>(&scope, EMPTY_INFO_KEY).unwrap_or_default();

    let mut opts = Vec::with_capacity(1001);
    opts.push(SelectV2Option::new("", "All"));
    opts.extend(make_options(1000));

    let st_clr = store;
    let sc_clr = scope;
    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            SelectV2::new("sv2-empty-values")
                .width(240.0)
                .empty_values(Vec::new())
                .value_on_clear(None)
                .clearable(true)
                .default_value("")
                .placeholder("Select")
                .options(opts)
                .on_change_any(record_single(cx))
                .on_clear_any(move |_| {
                    st_clr.set(&sc_clr, EMPTY_INFO_KEY, "The clear value is: None".to_owned());
                })
                .build(cx),
        )
        .child(
            text(info)
                .font(cx.theme().font_sm())
                .color(cx.theme().text_color_secondary),
        )
}

fn build_props(cx: &UiCtx) -> El {
    let props = SelectV2Props::new("id", "name");
    let raw_items: Vec<(&str, String, String)> = (0..1000)
        .map(|idx| {
            (
                "item",
                format!("Option {}", idx + 1),
                format!("{}{idx}", INITIALS[idx % 10]),
            )
        })
        .collect();
    let opts = raw_items
        .into_iter()
        .map(|(_, id, name)| SelectV2Option::new(id, name))
        .collect::<Vec<_>>();
    SelectV2::new("sv2-props")
        .width(240.0)
        .filterable(true)
        .multiple(true)
        .props(props)
        .options(opts)
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_size(cx: &UiCtx) -> El {
    let opts = make_options(1000);
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            SelectV2::new("sv2-size-lg")
                .width(240.0)
                .size(ComponentSize::Large)
                .options(opts.clone())
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-size-def")
                .width(240.0)
                .size(ComponentSize::Default)
                .options(opts.clone())
                .build(cx),
        )
        .child(
            SelectV2::new("sv2-size-sm")
                .width(240.0)
                .size(ComponentSize::Small)
                .options(opts)
                .build(cx),
        )
}

fn build_use_value_key(cx: &UiCtx) -> El {
    let opts: Vec<SelectV2Option> = (0..1000)
        .map(|idx| {
            let name = format!("Option {}", idx + 1);
            let test = format!("test {}", idx % 3);
            SelectV2Option::new(name.clone(), format!("{}{idx}", INITIALS[idx % 10]))
                .value_key(name)
                .description(test)
        })
        .collect();
    SelectV2::new("sv2-value-key")
        .width(240.0)
        .value_key("name")
        .default_value("Option 1")
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

const SELECT_V2_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "options", desc: "Flat or grouped option list rendered via O(visible rows) virtualization.", ty: "Vec<SelectV2Option>", default: "[]" },
    ApiRow { name: "height", desc: "Virtual dropdown viewport height in logical points.", ty: "f32", default: "274.0" },
    ApiRow { name: "item_height", desc: "Uniform virtual row height in logical points.", ty: "f32", default: "34.0" },
    ApiRow { name: "overscan", desc: "Extra rows rendered above and below the viewport.", ty: "usize", default: "4" },
    ApiRow { name: "scrollbar_always_on", desc: "Keep overlay scrollbar visible whenever list overflows.", ty: "bool", default: "false" },
    ApiRow { name: "multiple / multiple_limit", desc: "Enable multi-select tags with optional max count.", ty: "bool / usize", default: "false / 0" },
    ApiRow { name: "collapse_tags / max_collapse_tags", desc: "Collapse overflow tags into +N pill with optional Tooltip.", ty: "bool / usize", default: "false / 1" },
    ApiRow { name: "clearable", desc: "Display FieldClearButton when a non-empty value exists.", ty: "bool", default: "false" },
    ApiRow { name: "filterable / allow_create", desc: "Inline PopupSearchBox filtering and dynamic item creation.", ty: "bool", default: "false" },
    ApiRow { name: "remote / remote_show_suffix / loading", desc: "Remote search mode with CircularArc or custom loading slot.", ty: "bool", default: "false" },
    ApiRow { name: "fit_input_width", desc: "Dropdown width mode: Off, MatchTrigger, or Fixed(f32).", ty: "SelectV2FitWidth", default: "Off" },
    ApiRow { name: "empty_values / value_on_clear", desc: "Configure values treated as empty and value emitted on clear.", ty: "Vec<String> / Option<String>", default: "[\"\"] / None" },
    ApiRow { name: "props / value_key", desc: "Field alias descriptor and object identity key name.", ty: "SelectV2Props / String", default: "default / None" },
    ApiRow { name: "header / footer / prefix", desc: "Custom slot elements inside popup or trigger.", ty: "El", default: "None" },
    ApiRow { name: "option_renderer / label_renderer / tag_renderer / loading_renderer", desc: "Custom body, label, tag, and loading renderers.", ty: "Fn(...) -> El", default: "None" },
];
