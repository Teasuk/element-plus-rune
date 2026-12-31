//! Interactive Element Plus `2.14.10` `Select` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/select/{basic-usage,disabled-option,disabled,clearable,multiple,custom-template,custom-header,custom-footer,grouping,filterable,allow-create,remote-search,custom-loading,custom-tag,custom-label,empty-values,value-key,size,options}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::form::{Select, SelectOption, SelectOptionGroup};
use element_plus_rune::prelude::*;
use rune::{Color, El, TextStyle, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_LOG_KEY: &str = "ep-doc-select/log";
const HEADER_STATE_KEY: &str = "ep-doc-select/header-values";
const FOOTER_STATE_KEY: &str = "ep-doc-select/footer-state";
const REMOTE_STATE_KEY: &str = "ep-doc-select/remote-query";

#[derive(Clone, Debug, Default)]
struct SelectDemoLog {
    last_value: Option<String>,
    clear_count: usize,
    created_count: usize,
}

#[derive(Clone, Debug, Default)]
struct FooterDemoState {
    adding: bool,
    draft: String,
    custom_cities: Vec<String>,
}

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
];

fn basic_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("Option1", "Option1"),
        SelectOption::new("Option2", "Option2"),
        SelectOption::new("Option3", "Option3"),
        SelectOption::new("Option4", "Option4"),
        SelectOption::new("Option5", "Option5"),
    ]
}

fn city_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("Beijing", "Beijing"),
        SelectOption::new("Shanghai", "Shanghai"),
        SelectOption::new("Nanjing", "Nanjing"),
        SelectOption::new("Chengdu", "Chengdu"),
        SelectOption::new("Shenzhen", "Shenzhen"),
        SelectOption::new("Guangzhou", "Guangzhou"),
    ]
}

fn color_options() -> Vec<SelectOption> {
    let entries = [
        ("#E63415", "red"),
        ("#FF6600", "orange"),
        ("#FFDE0A", "yellow"),
        ("#1EC79D", "green"),
        ("#14CCCC", "cyan"),
        ("#4167F0", "blue"),
        ("#6222C9", "purple"),
    ];
    entries
        .into_iter()
        .map(|(h, lbl)| {
            let raw = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0x409EFF);
            SelectOption::new(h, lbl).tag_color(hex(raw))
        })
        .collect()
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let log = cx
        .store()
        .get::<SelectDemoLog>(cx.scope(), DEMO_LOG_KEY)
        .unwrap_or_default();

    let subtitle = if is_zh {
        "当选项过多时，使用下拉菜单展示并选择内容，对齐 Element Plus 2.14.10 的多选折叠标签、可清空、筛选、创建条目、分组、自定义模板与加载状态。"
    } else {
        "When there are plenty of options, use a drop-down menu to display and select desired ones, matching Element Plus 2.14.10 multi-select collapse tags, clearable, filtering, allow-create, grouping, custom templates, and loading states."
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
        .key("ep-doc-select")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "sel-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Widely used basic single-selection dropdown.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-disabled-option",
            if is_zh { "有禁用选项 (disabled-option)" } else { "Disabled option" },
            "Set `disabled(true)` on individual options to skip selection and keyboard navigation.",
            build_disabled_option(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled select" },
            "Disable the whole component cleanly with muted tokens and `NotAllowed` cursor.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-clearable",
            if is_zh { "可清空单选 (clearable)" } else { "Clearable single select" },
            "Use `FieldClearButton` to reset the selected value without reopening the dropdown.",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-multiple",
            if is_zh { "基础多选 (multiple)" } else { "Basic multiple select" },
            "Default multi-select, `collapse_tags`, `collapse_tags_tooltip`, and `max_collapse_tags(3)`.",
            build_multiple(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-template",
            if is_zh { "自定义模板 (custom-template)" } else { "Custom template" },
            "Show secondary right-aligned metadata alongside each option label.",
            build_custom_template(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-header",
            if is_zh { "自定义下拉头部 (custom-header)" } else { "Custom header" },
            "Header action bar with one-click Select All / Clear All controls.",
            build_custom_header(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-footer",
            if is_zh { "自定义下拉底部 (custom-footer)" } else { "Custom footer" },
            "Footer slot allowing inline creation of new city options.",
            build_custom_footer(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-grouping",
            if is_zh { "备选项分组 (grouping)" } else { "Grouping" },
            "Display options grouped under non-interactive `SelectOptionGroup` headings.",
            build_grouping(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-filterable",
            if is_zh { "筛选选项 (filterable)" } else { "Option filtering" },
            "Filter options interactively via the embedded `PopupSearchBox`.",
            build_filterable(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-allow-create",
            if is_zh { "创建条目 (allow-create)" } else { "Create new items" },
            "Combine `filterable` and `allow_create` to add custom tags on the fly.",
            build_allow_create(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-remote-search",
            if is_zh { "远程搜索 (remote-search)" } else { "Remote Search" },
            "Remote-style filtering with optional `remote_show_suffix(true)`.",
            build_remote_search(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-loading",
            if is_zh { "自定义加载状态 (custom-loading)" } else { "Custom loading" },
            "Anti-aliased WGSL `CircularArc` spinner in both trigger suffix and popup list.",
            build_custom_loading(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-tag",
            if is_zh { "自定义标签 (custom-tag)" } else { "Custom tag" },
            "Render custom colored swatch chips via `tag_renderer` and option swatches.",
            build_custom_tag(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-custom-label",
            if is_zh { "自定义选中值显示 (custom-label)" } else { "Custom label" },
            "Customize how selected values render inside single and multiple triggers.",
            build_custom_label(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-empty-values",
            if is_zh { "空值配置 (empty-values)" } else { "Empty values" },
            "Support explicit empty-string option (`All`) alongside `clearable`.",
            build_empty_values(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-value-key",
            if is_zh { "对象唯一标识 (value-key)" } else { "Value key" },
            "Distinguish options with duplicate labels using distinct unique value keys.",
            build_value_key(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-size",
            if is_zh { "不同尺寸 (size)" } else { "Sizes" },
            "Official Element Plus sizes: Large (40px), Default (32px), and Small (24px).",
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "sel-demo-options",
            if is_zh { "配置式选项 (options)" } else { "Options prop" },
            "Construct options declaratively from data slices with mixed disabled entries.",
            build_options_prop(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Select 属性" } else { "Select Attributes" },
            SELECT_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "SelectOption 属性"
            } else {
                "SelectOption Attributes"
            },
            OPTION_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "SelectOptionGroup 属性"
            } else {
                "SelectOptionGroup Attributes"
            },
            GROUP_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "disabled-option" => build_disabled_option(cx),
        "disabled" => build_disabled(cx),
        "clearable" => build_clearable(cx),
        "multiple" => build_multiple(cx),
        "custom-template" => build_custom_template(cx),
        "custom-header" => build_custom_header(cx),
        "custom-footer" => build_custom_footer(cx),
        "grouping" => build_grouping(cx),
        "filterable" => build_filterable(cx),
        "allow-create" => build_allow_create(cx),
        "remote-search" => build_remote_search(cx),
        "custom-loading" => build_custom_loading(cx),
        "custom-tag" => build_custom_tag(cx),
        "custom-label" => build_custom_label(cx),
        "empty-values" => build_empty_values(cx),
        "value-key" => build_value_key(cx),
        "size" => build_size(cx),
        "options" => build_options_prop(cx),
        _ => return None,
    })
}

fn record_single(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val: &str, _| {
        store.update(&scope, DEMO_LOG_KEY, SelectDemoLog::default, |log| {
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
        store.update(&scope, DEMO_LOG_KEY, SelectDemoLog::default, |log| {
            log.last_value = Some(format!("[{}]", vals.join(", ")));
        });
    }
}

fn record_clear(cx: &UiCtx) -> impl Fn(&mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |_| {
        store.update(&scope, DEMO_LOG_KEY, SelectDemoLog::default, |log| {
            log.clear_count += 1;
            log.last_value = Some("(cleared)".into());
        });
    }
}

fn record_create(cx: &UiCtx) -> impl Fn(&str, &mut rune::Tx) + 'static {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    move |val: &str, _| {
        store.update(&scope, DEMO_LOG_KEY, SelectDemoLog::default, |log| {
            log.created_count += 1;
            log.last_value = Some(format!("created:{val}"));
        });
    }
}

fn build_basic_usage(cx: &UiCtx) -> El {
    Select::new("sel-basic")
        .width(240.0)
        .options(basic_options())
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_disabled_option(cx: &UiCtx) -> El {
    let opts = vec![
        SelectOption::new("Option1", "Option1"),
        SelectOption::new("Option2", "Option2").disabled(true),
        SelectOption::new("Option3", "Option3"),
        SelectOption::new("Option4", "Option4"),
        SelectOption::new("Option5", "Option5"),
    ];
    Select::new("sel-dis-opt")
        .width(240.0)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_disabled(cx: &UiCtx) -> El {
    Select::new("sel-disabled")
        .width(240.0)
        .disabled(true)
        .options(basic_options())
        .build(cx)
}

fn build_clearable(cx: &UiCtx) -> El {
    Select::new("sel-clearable")
        .width(240.0)
        .clearable(true)
        .default_value("Option2")
        .options(basic_options())
        .on_change_any(record_single(cx))
        .on_clear_any(record_clear(cx))
        .build(cx)
}

fn build_multiple(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let labeled = |title: &'static str, el: El| {
        col()
            .gap(6.0)
            .child(
                text(title)
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
            )
            .child(el)
    };

    row()
        .w_full()
        .flex_wrap()
        .gap(20.0)
        .child(labeled(
            "default",
            Select::new("sel-multi-default")
                .width(240.0)
                .multiple(true)
                .default_values(["Option1".into(), "Option2".into()])
                .options(basic_options())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
        .child(labeled(
            "use collapse-tags",
            Select::new("sel-multi-collapse")
                .width(240.0)
                .multiple(true)
                .collapse_tags(true)
                .default_values(["Option1".into(), "Option2".into(), "Option3".into()])
                .options(basic_options())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
        .child(labeled(
            "use collapse-tags-tooltip",
            Select::new("sel-multi-tip")
                .width(240.0)
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .default_values(["Option1".into(), "Option2".into(), "Option3".into()])
                .options(basic_options())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
        .child(labeled(
            "use max-collapse-tags (3)",
            Select::new("sel-multi-max3")
                .width(260.0)
                .multiple(true)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .max_collapse_tags(3)
                .default_values([
                    "Option1".into(),
                    "Option2".into(),
                    "Option3".into(),
                    "Option4".into(),
                ])
                .options(basic_options())
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        ))
}

fn build_custom_template(cx: &UiCtx) -> El {
    let opts = city_options()
        .into_iter()
        .map(|o| {
            let v = o.value.clone();
            o.description(v)
        })
        .collect::<Vec<_>>();
    Select::new("sel-template")
        .width(240.0)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_custom_header(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let selected = store
        .get::<Vec<String>>(&scope, HEADER_STATE_KEY)
        .unwrap_or_default();

    let all_cities: Vec<String> = city_options().into_iter().map(|o| o.value).collect();
    let st_all = store.clone();
    let sc_all = scope.clone();
    let all_vals = all_cities.clone();
    let st_none = store.clone();
    let sc_none = scope.clone();

    let header = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(
            Button::new("Select all")
                .key("sel-hdr-all")
                .size(ComponentSize::Small)
                .text(true)
                .bg(true)
                .on_press_any(move |_| {
                    st_all.set(&sc_all, HEADER_STATE_KEY, all_vals.clone());
                })
                .build(cx),
        )
        .child(
            Button::new("Clear")
                .key("sel-hdr-clear")
                .size(ComponentSize::Small)
                .text(true)
                .on_press_any(move |_| {
                    st_none.set(&sc_none, HEADER_STATE_KEY, Vec::<String>::new());
                })
                .build(cx),
        );

    let st_chg = store.clone();
    let sc_chg = scope.clone();
    let st_clr = store;
    let sc_clr = scope;
    Select::new("sel-header")
        .width(260.0)
        .multiple(true)
        .clearable(true)
        .collapse_tags(true)
        .max_collapse_tags(1)
        .values(selected)
        .header(header)
        .options(city_options())
        .on_multi_change_any(move |vals, _| {
            st_chg.set(&sc_chg, HEADER_STATE_KEY, vals.to_vec());
        })
        .on_clear_any(move |_| {
            st_clr.set(&sc_clr, HEADER_STATE_KEY, Vec::<String>::new());
        })
        .build(cx)
}

fn build_custom_footer(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let fstate = store
        .get::<FooterDemoState>(&scope, FOOTER_STATE_KEY)
        .unwrap_or_default();

    let mut opts = city_options();
    for custom in &fstate.custom_cities {
        opts.push(SelectOption::new(custom.clone(), custom.clone()));
    }

    let footer = if !fstate.adding {
        let st_open = store.clone();
        let sc_open = scope.clone();
        Button::new("Add an option")
            .key("sel-ftr-add")
            .size(ComponentSize::Small)
            .text(true)
            .bg(true)
            .on_press_any(move |_| {
                st_open.update(&sc_open, FOOTER_STATE_KEY, FooterDemoState::default, |fs| {
                    fs.adding = true;
                });
            })
            .build(cx)
    } else {
        let st_ok = store.clone();
        let sc_ok = scope.clone();
        let st_cancel = store;
        let sc_cancel = scope;
        row()
            .w_full()
            .gap(6.0)
            .center_y()
            .child(
                Button::new("Add \"Suzhou\"")
                    .key("sel-ftr-confirm")
                    .size(ComponentSize::Small)
                    .primary()
                    .on_press_any(move |_| {
                        st_ok.update(&sc_ok, FOOTER_STATE_KEY, FooterDemoState::default, |fs| {
                            let name = format!("Suzhou {}", fs.custom_cities.len() + 1);
                            fs.custom_cities.push(name);
                            fs.adding = false;
                            fs.draft.clear();
                        });
                    })
                    .build(cx),
            )
            .child(
                Button::new("Cancel")
                    .key("sel-ftr-cancel")
                    .size(ComponentSize::Small)
                    .on_press_any(move |_| {
                        st_cancel.update(
                            &sc_cancel,
                            FOOTER_STATE_KEY,
                            FooterDemoState::default,
                            |fs| {
                                fs.adding = false;
                            },
                        );
                    })
                    .build(cx),
            )
    };

    Select::new("sel-footer")
        .width(240.0)
        .footer(footer)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_grouping(cx: &UiCtx) -> El {
    Select::new("sel-grouping")
        .width(240.0)
        .group(
            SelectOptionGroup::new("Popular cities")
                .option(SelectOption::new("Shanghai", "Shanghai"))
                .option(SelectOption::new("Beijing", "Beijing")),
        )
        .group(
            SelectOptionGroup::new("City name")
                .option(SelectOption::new("Chengdu", "Chengdu"))
                .option(SelectOption::new("Shenzhen", "Shenzhen"))
                .option(SelectOption::new("Guangzhou", "Guangzhou"))
                .option(SelectOption::new("Dalian", "Dalian")),
        )
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_filterable(cx: &UiCtx) -> El {
    Select::new("sel-filterable")
        .width(240.0)
        .filterable(true)
        .options(basic_options())
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_allow_create(cx: &UiCtx) -> El {
    let opts = vec![
        SelectOption::new("HTML", "HTML"),
        SelectOption::new("CSS", "CSS"),
        SelectOption::new("JavaScript", "JavaScript"),
    ];
    Select::new("sel-allow-create")
        .width(260.0)
        .multiple(true)
        .filterable(true)
        .allow_create(true)
        .default_first_option(true)
        .reserve_keyword(false)
        .placeholder("Choose tags for your article")
        .options(opts)
        .on_create_any(record_create(cx))
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_remote_search(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let query = store
        .get::<String>(&scope, REMOTE_STATE_KEY)
        .unwrap_or_default();
    let q_lower = query.trim().to_lowercase();
    let filtered: Vec<SelectOption> = if q_lower.is_empty() {
        Vec::new()
    } else {
        US_STATES
            .iter()
            .filter(|s| s.to_lowercase().contains(&q_lower))
            .map(|s| SelectOption::new(format!("value:{s}"), format!("label:{s}")))
            .collect()
    };

    let st1 = store.clone();
    let sc1 = scope.clone();
    let st2 = store;
    let sc2 = scope;
    row()
        .flex_wrap()
        .gap(20.0)
        .child(
            Select::new("sel-remote-default")
                .width(240.0)
                .multiple(true)
                .filterable(true)
                .remote(true)
                .placeholder("Please enter a keyword")
                .options(filtered.clone())
                .on_filter_any(move |q, _| {
                    st1.set(&sc1, REMOTE_STATE_KEY, q.to_owned());
                })
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        )
        .child(
            Select::new("sel-remote-suffix")
                .width(240.0)
                .multiple(true)
                .filterable(true)
                .remote(true)
                .remote_show_suffix(true)
                .placeholder("Remote with suffix")
                .options(filtered)
                .on_filter_any(move |q, _| {
                    st2.set(&sc2, REMOTE_STATE_KEY, q.to_owned());
                })
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        )
}

fn build_custom_loading(cx: &UiCtx) -> El {
    Select::new("sel-loading")
        .width(240.0)
        .loading(true)
        .placeholder("Loading remote options...")
        .options(basic_options())
        .build(cx)
}

fn build_custom_tag(cx: &UiCtx) -> El {
    Select::new("sel-custom-tag")
        .width(280.0)
        .multiple(true)
        .default_values(["#E63415".into(), "#1EC79D".into(), "#4167F0".into()])
        .options(color_options())
        .tag_renderer(|_cx, opt| {
            let swatch = opt.tag_color.unwrap_or(Color::TRANSPARENT);
            el().w(16.0)
                .h(16.0)
                .radius(4.0)
                .fill(swatch)
        })
        .on_multi_change_any(record_multi(cx))
        .build(cx)
}

fn build_custom_label(cx: &UiCtx) -> El {
    let opts = vec![
        SelectOption::new("Option1", "Label1"),
        SelectOption::new("Option2", "Label2"),
        SelectOption::new("Option3", "Label3"),
        SelectOption::new("Option4", "Label4"),
        SelectOption::new("Option5", "Label5"),
    ];
    row()
        .flex_wrap()
        .gap(20.0)
        .child(
            Select::new("sel-custom-label-single")
                .width(240.0)
                .clearable(true)
                .default_value("Option1")
                .options(opts.clone())
                .label_renderer(|inner_cx, opt| {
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
                })
                .on_change_any(record_single(cx))
                .build(cx),
        )
        .child(
            Select::new("sel-custom-label-multi")
                .width(260.0)
                .multiple(true)
                .clearable(true)
                .default_values(["Option1".into()])
                .options(opts)
                .tag_renderer(|inner_cx, opt| {
                    let th = inner_cx.theme();
                    row()
                        .px(6.0)
                        .h(20.0)
                        .gap(4.0)
                        .center_y()
                        .radius(th.border_radius_base)
                        .fill(th.fill_color)
                        .child(
                            text(format!("{}: {}", opt.label, opt.value))
                                .font(th.font_extra_small())
                                .color(th.text_color_primary),
                        )
                })
                .on_multi_change_any(record_multi(cx))
                .build(cx),
        )
}

fn build_empty_values(cx: &UiCtx) -> El {
    let mut opts = vec![SelectOption::new("", "All")];
    opts.extend(basic_options());
    Select::new("sel-empty-values")
        .width(240.0)
        .clearable(true)
        .allow_empty_value(true)
        .default_value("")
        .options(opts)
        .on_change_any(record_single(cx))
        .on_clear_any(record_clear(cx))
        .build(cx)
}

fn build_value_key(cx: &UiCtx) -> El {
    let opts = vec![
        SelectOption::new("1", "Option A").description("Option A - 230506"),
        SelectOption::new("2", "Option B").description("Option B - 230506"),
        SelectOption::new("3", "Option C").description("Option C - 230506"),
        SelectOption::new("4", "Option A").description("Option A - 230507"),
    ];
    Select::new("sel-value-key")
        .width(240.0)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

fn build_size(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Select::new("sel-size-lg")
                .width(220.0)
                .size(ComponentSize::Large)
                .options(basic_options())
                .build(cx),
        )
        .child(
            Select::new("sel-size-def")
                .width(220.0)
                .size(ComponentSize::Default)
                .options(basic_options())
                .build(cx),
        )
        .child(
            Select::new("sel-size-sm")
                .width(220.0)
                .size(ComponentSize::Small)
                .options(basic_options())
                .build(cx),
        )
}

fn build_options_prop(cx: &UiCtx) -> El {
    let opts = vec![
        SelectOption::new("Option1", "Option1"),
        SelectOption::new("Option2", "Option2").disabled(true),
        SelectOption::new("Option3", "Option3"),
        SelectOption::new("Option4", "Option4").disabled(true),
        SelectOption::new("Option5", "Option5"),
    ];
    Select::new("sel-options-prop")
        .width(240.0)
        .options(opts)
        .on_change_any(record_single(cx))
        .build(cx)
}

const SELECT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value / values", desc: "Controlled single or multiple selected value(s).", ty: "String / Vec<String>", default: "None" },
    ApiRow { name: "default_value / default_values", desc: "Initial uncontrolled value(s) stored in WidgetStore.", ty: "String / Vec<String>", default: "None / []" },
    ApiRow { name: "multiple", desc: "Enable multi-selection mode with SelectionTag chips.", ty: "bool", default: "false" },
    ApiRow { name: "multiple_limit", desc: "Maximum selectable items in multiple mode (0 = unlimited).", ty: "usize", default: "0" },
    ApiRow { name: "collapse_tags", desc: "Collapse overflow multi-select tags into +N pill.", ty: "bool", default: "false" },
    ApiRow { name: "collapse_tags_tooltip", desc: "Show Tooltip listing collapsed tags on hover.", ty: "bool", default: "false" },
    ApiRow { name: "max_collapse_tags", desc: "Max visible tags before collapsing.", ty: "usize", default: "1" },
    ApiRow { name: "clearable", desc: "Display FieldClearButton when a value is selected.", ty: "bool", default: "false" },
    ApiRow { name: "filterable", desc: "Embed PopupSearchBox for live option filtering.", ty: "bool", default: "false" },
    ApiRow { name: "allow_create", desc: "Allow creating new options from the filter query.", ty: "bool", default: "false" },
    ApiRow { name: "default_first_option", desc: "Highlight first matching option while filtering.", ty: "bool", default: "false" },
    ApiRow { name: "reserve_keyword", desc: "Keep search query after selecting an option.", ty: "bool", default: "true" },
    ApiRow { name: "remote / remote_show_suffix", desc: "Disable local filtering for caller-supplied remote options.", ty: "bool", default: "false" },
    ApiRow { name: "loading", desc: "Show WGSL CircularArc loading spinner in trigger & popup.", ty: "bool", default: "false" },
    ApiRow { name: "placeholder", desc: "Custom placeholder text (lazy fallback: cx.locale().select.placeholder).", ty: "Option<String>", default: "None" },
    ApiRow { name: "size", desc: "Control height: Large (40px), Default (32px), Small (24px).", ty: "ComponentSize", default: "inherited" },
    ApiRow { name: "disabled", desc: "Disable trigger and dropdown interactions.", ty: "bool", default: "false" },
    ApiRow { name: "width / fit_input_width", desc: "Explicit trigger width and popup width sync mode.", ty: "f32 / bool", default: "w_fit / false" },
    ApiRow { name: "header / footer / prefix", desc: "Custom slot elements inside popup or trigger chrome.", ty: "El", default: "None" },
    ApiRow { name: "label_renderer / tag_renderer", desc: "Custom renderers for selected single labels and multi tags.", ty: "Fn(&UiCtx, &SelectOption) -> El", default: "None" },
];

const OPTION_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Unique option value identifier.", ty: "String", default: "required" },
    ApiRow { name: "label", desc: "Displayed label text (truncated cleanly).", ty: "String", default: "required" },
    ApiRow { name: "disabled", desc: "Skip option in pointer clicks and keyboard navigation.", ty: "bool", default: "false" },
    ApiRow { name: "description", desc: "Optional right-aligned secondary metadata text.", ty: "Option<String>", default: "None" },
    ApiRow { name: "tag_color", desc: "Optional color swatch rendered next to the label.", ty: "Option<Color>", default: "None" },
    ApiRow { name: "content_renderer", desc: "Custom option row body renderer.", ty: "Fn(&UiCtx, &SelectOption, bool) -> El", default: "None" },
];

const GROUP_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "label", desc: "Non-interactive group heading label.", ty: "String", default: "required" },
    ApiRow { name: "disabled", desc: "Disable every option within this group.", ty: "bool", default: "false" },
    ApiRow { name: "options", desc: "Child SelectOption entries belonging to this group.", ty: "Vec<SelectOption>", default: "[]" },
];
