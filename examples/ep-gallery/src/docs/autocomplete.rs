//! Interactive Element Plus `2.14.10` `Autocomplete` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/autocomplete/{autocomplete,autocomplete-template,custom-header-footer,custom-loading,remote-search}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::form::autocomplete::{Autocomplete, AutocompleteSuggestion};
use element_plus_rune::icons;
use element_plus_rune::ime::write_slot_text;
use element_plus_rune::prelude::*;
use rune::{El, LoopSpec, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const AUTOCOMPLETE_DOC_SCOPE: &str = "ep-doc-autocomplete";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct AutocompleteDocState {
    last_selected: Option<String>,
    loading_demo: bool,
    remote_loading: bool,
    remote_highlight_first: bool,
    remote_top_placement: bool,
}

fn official_links() -> Vec<AutocompleteSuggestion> {
    vec![
        AutocompleteSuggestion::with_link("vue", "https://github.com/vuejs/vue"),
        AutocompleteSuggestion::with_link("element", "https://github.com/ElemeFE/element"),
        AutocompleteSuggestion::with_link("cooking", "https://github.com/ElemeFE/cooking"),
        AutocompleteSuggestion::with_link("mint-ui", "https://github.com/ElemeFE/mint-ui"),
        AutocompleteSuggestion::with_link("vuex", "https://github.com/vuejs/vuex"),
        AutocompleteSuggestion::with_link("vue-router", "https://github.com/vuejs/vue-router"),
        AutocompleteSuggestion::with_link("babel", "https://github.com/babel/babel"),
    ]
}

fn load_doc_state(cx: &UiCtx) -> AutocompleteDocState {
    cx.store()
        .get_or_insert_with(AUTOCOMPLETE_DOC_SCOPE, "state", AutocompleteDocState::default)
}

fn select_recorder(cx: &UiCtx) -> element_plus_rune::form::autocomplete::AutocompleteSelectFn {
    let store = cx.store().clone();
    std::rc::Rc::new(move |_, item: &AutocompleteSuggestion, tx| {
        let label = match &item.link {
            Some(link) => format!("{} ({link})", item.value),
            None => item.value.clone(),
        };
        store.update(
            AUTOCOMPLETE_DOC_SCOPE,
            "state",
            AutocompleteDocState::default,
            |s| s.last_selected = Some(label),
        );
        tx.instant();
    })
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let doc_state = load_doc_state(cx);
    let subtitle = if is_zh {
        "根据输入内容提供对应的输入建议，完整对齐 Element Plus 2.14.10 的聚焦触发、输入触发、自定义模板、头尾插槽、自定义加载动画与远程搜索。"
    } else {
        "Get input suggestions based on typed text, matching Element Plus 2.14.10 trigger-on-focus, custom templates, header/footer slots, custom loading indicators, and remote search."
    };

    let selected_badge = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "已选建议" } else { "Selected" },
                doc_state.last_selected.as_deref().unwrap_or("—")
            ),
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ));

    col()
        .key("ep-doc-autocomplete")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(selected_badge)
        .child(demo_card(
            "ac-demo-autocomplete",
            if is_zh { "基础用法 (autocomplete)" } else { "Basic usage" },
            "Compare `trigger_on_focus(true)` (list suggestions when activated) and `trigger_on_focus(false)` (list suggestions on input) with clearable buttons.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "ac-demo-template",
            if is_zh { "自定义模板 (autocomplete-template)" } else { "Custom template" },
            "Render multi-line suggestion rows (`value` + secondary `link`) with a trailing edit icon.",
            build_template(cx),
            cx,
        ))
        .child(demo_card(
            "ac-demo-header-footer",
            if is_zh { "自定义头尾内容 (custom-header-footer)" } else { "Custom header and footer" },
            "Attach header text above or an interactive Clear link button below the suggestion list.",
            build_header_footer(cx),
            cx,
        ))
        .child(demo_card(
            "ac-demo-loading",
            if is_zh { "自定义加载图标 (custom-loading)" } else { "Custom loading" },
            "Preview the default circular spinner and a custom 4-dot loading slot. Resting state stays 0 FPS idle.",
            build_custom_loading(cx),
            cx,
        ))
        .child(demo_card(
            "ac-demo-remote",
            if is_zh { "远程搜索与交互选项 (remote-search)" } else { "Remote search" },
            "Interactive prefix filtering with toggles for `loading`, `highlight_first_item`, and `placement` (`bottom-start` / `top-start`).",
            build_remote_search(cx),
            cx,
        ))
        .child(demo_card(
            "ac-demo-sizes",
            if is_zh { "尺寸与禁用状态" } else { "Sizes & disabled" },
            "Official Element Plus heights (`Large` 40px, `Default` 32px, `Small` 24px) and disabled field state.",
            build_sizes(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Autocomplete 属性" } else { "Autocomplete Attributes" },
            AUTOCOMPLETE_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "autocomplete" => build_basic(cx),
        "autocomplete-template" => build_template(cx),
        "custom-header-footer" => build_header_footer(cx),
        "custom-loading" => build_custom_loading(cx),
        "remote-search" => build_remote_search(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let on_sel = select_recorder(cx);
    row()
        .w_full()
        .flex_wrap()
        .gap(28.0)
        .child(
            col()
                .gap(8.0)
                .child(
                    text("list suggestions when activated")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Autocomplete::new()
                        .key("ep-ac-basic-focus")
                        .suggestions(official_links())
                        .clearable(true)
                        .placeholder("Please Input")
                        .width(220.0)
                        .on_select_handler(on_sel.clone())
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    text("list suggestions on input")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Autocomplete::new()
                        .key("ep-ac-basic-input")
                        .suggestions(official_links())
                        .trigger_on_focus(false)
                        .clearable(true)
                        .placeholder("Please Input")
                        .width(220.0)
                        .on_select_handler(on_sel)
                        .build(cx),
                ),
        )
}

fn build_template(cx: &UiCtx) -> El {
    let on_sel = select_recorder(cx);
    let suffix_icon = ElIcon::new(&icons::EDIT)
        .size(14.0)
        .build(cx);

    Autocomplete::new()
        .key("ep-ac-template")
        .suggestions(official_links())
        .placeholder("Please input")
        .suffix(suffix_icon)
        .width(260.0)
        .item_renderer(|item, _highlighted, cx| {
            let t = cx.theme();
            col()
                .w_full()
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(item.value.clone())
                        .w_full()
                        .min_w(0.0)
                        .truncate()
                        .clip_x()
                        .font(t.font_base())
                        .color(t.text_color_regular),
                )
                .child(
                    text(item.link.clone().unwrap_or_default())
                        .w_full()
                        .min_w(0.0)
                        .truncate()
                        .clip_x()
                        .font(t.font_extra_small())
                        .color(t.text_color_secondary),
                )
        })
        .on_select_handler(on_sel)
        .build(cx)
}

fn build_header_footer(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let on_sel = select_recorder(cx);
    let store_clear = cx.store().clone();
    let scope_clear = cx.scope().to_owned();

    let footer_slot = Slot::render(move |inner_cx| {
        let st = store_clear.clone();
        let sc = scope_clear.clone();
        Button::new("Clear")
            .key("ep-ac-footer-clear-btn")
            .link(true)
            .size(ComponentSize::Small)
            .on_press_handler(TxHandler::any(move |tx| {
                write_slot_text(&st, &sc, "ep-ac-footer", "");
                tx.instant();
            }))
            .build(inner_cx)
    });

    row()
        .w_full()
        .flex_wrap()
        .gap(24.0)
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Custom header content")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Autocomplete::new()
                        .key("ep-ac-header")
                        .suggestions(official_links())
                        .header(Slot::text("header content"))
                        .placeholder("Please input")
                        .width(240.0)
                        .on_select_handler(on_sel.clone())
                        .build(cx),
                ),
        )
        .child(
            el().w(1.0)
                .h(60.0)
                .fill(theme.border_color_lighter),
        )
        .child(
            col()
                .gap(8.0)
                .child(
                    text("Custom footer content")
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Autocomplete::new()
                        .key("ep-ac-footer")
                        .suggestions(official_links())
                        .footer(footer_slot)
                        .placeholder("Please input")
                        .width(240.0)
                        .on_select_handler(on_sel)
                        .build(cx),
                ),
        )
}

fn build_custom_loading(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let doc_state = load_doc_state(cx);
    let loading = doc_state.loading_demo;
    let on_sel = select_recorder(cx);
    let st_toggle = cx.store().clone();

    let dots_slot = Slot::render(move |inner_cx| {
        let t = inner_cx.theme();
        let dot = |alpha: f32| {
            el().size(6.5, 6.5)
                .radius(3.25)
                .fill(t.primary.base.alpha(alpha))
        };
        let mut grid = col()
            .size(20.0, 20.0)
            .gap(3.0)
            .center()
            .origin(0.5, 0.5)
            .child(row().gap(3.0).child(dot(0.35)).child(dot(0.60)))
            .child(row().gap(3.0).child(dot(0.85)).child(dot(1.0)));
        if loading && t.motion {
            grid = grid.looping(LoopSpec::rotation(1.6));
        }
        grid
    });

    col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(if loading { "Stop loading" } else { "Simulate loading" })
                        .key("ep-ac-loading-toggle")
                        .primary()
                        .plain(true)
                        .size(ComponentSize::Small)
                        .on_press_handler(TxHandler::any(move |tx| {
                            st_toggle.update(
                                AUTOCOMPLETE_DOC_SCOPE,
                                "state",
                                AutocompleteDocState::default,
                                |s| s.loading_demo = !s.loading_demo,
                            );
                            tx.instant();
                        }))
                        .build(cx),
                )
                .child(
                    text(if loading {
                        "Click either input below to inspect its loading indicator."
                    } else {
                        "Idle at 0 FPS; toggle on to preview CircularArc and 4-dot loaders."
                    })
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(28.0)
                .child(
                    col()
                        .gap(8.0)
                        .child(
                            text("loading icon1 (CircularArc)")
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Autocomplete::new()
                                .key("ep-ac-loading-1")
                                .suggestions(official_links())
                                .loading(loading)
                                .placeholder("Please input")
                                .width(220.0)
                                .on_select_handler(on_sel.clone())
                                .build(cx),
                        ),
                )
                .child(
                    col()
                        .gap(8.0)
                        .child(
                            text("loading icon2 (custom 4-dot)")
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Autocomplete::new()
                                .key("ep-ac-loading-2")
                                .suggestions(official_links())
                                .loading(loading)
                                .loading_slot(dots_slot)
                                .placeholder("Please input")
                                .width(220.0)
                                .on_select_handler(on_sel)
                                .build(cx),
                        ),
                ),
        )
}

fn build_remote_search(cx: &UiCtx) -> El {
    let doc_state = load_doc_state(cx);
    let on_sel = select_recorder(cx);
    let st_l = cx.store().clone();
    let st_h = cx.store().clone();
    let st_p = cx.store().clone();
    let search_icon = ElIcon::new(&icons::SEARCH).size(14.0).build(cx);

    let placement = if doc_state.remote_top_placement {
        Placement::TopStart
    } else {
        Placement::BottomStart
    };

    col()
        .w_full()
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if doc_state.remote_loading {
                        "Loading: ON"
                    } else {
                        "Loading: OFF"
                    })
                    .key("ep-ac-remote-loading-btn")
                    .plain(!doc_state.remote_loading)
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::any(move |tx| {
                        st_l.update(
                            AUTOCOMPLETE_DOC_SCOPE,
                            "state",
                            AutocompleteDocState::default,
                            |s| s.remote_loading = !s.remote_loading,
                        );
                        tx.instant();
                    }))
                    .build(cx),
                )
                .child(
                    Button::new(if doc_state.remote_highlight_first {
                        "Highlight first: ON"
                    } else {
                        "Highlight first: OFF"
                    })
                    .key("ep-ac-remote-hl-btn")
                    .plain(!doc_state.remote_highlight_first)
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::any(move |tx| {
                        st_h.update(
                            AUTOCOMPLETE_DOC_SCOPE,
                            "state",
                            AutocompleteDocState::default,
                            |s| s.remote_highlight_first = !s.remote_highlight_first,
                        );
                        tx.instant();
                    }))
                    .build(cx),
                )
                .child(
                    Button::new(if doc_state.remote_top_placement {
                        "Placement: top-start"
                    } else {
                        "Placement: bottom-start"
                    })
                    .key("ep-ac-remote-place-btn")
                    .plain(true)
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::any(move |tx| {
                        st_p.update(
                            AUTOCOMPLETE_DOC_SCOPE,
                            "state",
                            AutocompleteDocState::default,
                            |s| s.remote_top_placement = !s.remote_top_placement,
                        );
                        tx.instant();
                    }))
                    .build(cx),
                ),
        )
        .child(
            Autocomplete::new()
                .key("ep-ac-remote")
                .fetch_suggestions(|query| {
                    let all = official_links();
                    if query.is_empty() {
                        all
                    } else {
                        all.into_iter().filter(|it| it.prefix_match(query)).collect()
                    }
                })
                .prefix(search_icon)
                .clearable(true)
                .loading(doc_state.remote_loading)
                .highlight_first_item(doc_state.remote_highlight_first)
                .placement(placement)
                .placeholder("Please input")
                .width(260.0)
                .on_select_handler(on_sel)
                .build(cx),
        )
}

fn build_sizes(cx: &UiCtx) -> El {
    let on_sel = select_recorder(cx);
    row()
        .w_full()
        .flex_wrap()
        .gap(16.0)
        .center_y()
        .child(
            Autocomplete::new()
                .key("ep-ac-size-lg")
                .suggestions(official_links())
                .size(ComponentSize::Large)
                .placeholder("Large (40px)")
                .width(180.0)
                .on_select_handler(on_sel.clone())
                .build(cx),
        )
        .child(
            Autocomplete::new()
                .key("ep-ac-size-md")
                .suggestions(official_links())
                .size(ComponentSize::Default)
                .placeholder("Default (32px)")
                .width(180.0)
                .on_select_handler(on_sel.clone())
                .build(cx),
        )
        .child(
            Autocomplete::new()
                .key("ep-ac-size-sm")
                .suggestions(official_links())
                .size(ComponentSize::Small)
                .placeholder("Small (24px)")
                .width(180.0)
                .on_select_handler(on_sel)
                .build(cx),
        )
        .child(
            Autocomplete::new()
                .key("ep-ac-disabled")
                .suggestions(official_links())
                .default_value("element")
                .disabled(true)
                .placeholder("Disabled")
                .width(180.0)
                .build(cx),
        )
}

const AUTOCOMPLETE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value / edit", desc: "Controlled string value or Rune TextEdit + EditLens", ty: "String / EditLens", default: "None" },
    ApiRow { name: "suggestions", desc: "Static suggestion list filtered by prefix match", ty: "Vec<AutocompleteSuggestion>", default: "[]" },
    ApiRow { name: "fetch_suggestions", desc: "Dynamic suggestion resolver callback", ty: "Fn(&str) -> Vec<AutocompleteSuggestion>", default: "None" },
    ApiRow { name: "placeholder", desc: "Lazy input placeholder text", ty: "Option<String>", default: "None" },
    ApiRow { name: "size", desc: "Control height (Large 40 / Default 32 / Small 24)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "clearable", desc: "Show FieldClearButton when non-empty", ty: "bool", default: "false" },
    ApiRow { name: "trigger_on_focus", desc: "Show suggestions immediately on focus", ty: "bool", default: "true" },
    ApiRow { name: "highlight_first_item", desc: "Highlight first enabled suggestion by default", ty: "bool", default: "false" },
    ApiRow { name: "select_when_unmatched", desc: "Emit on_select with raw query on Enter when unmatched", ty: "bool", default: "false" },
    ApiRow { name: "fit_input_width", desc: "Match dropdown width exactly to input width", ty: "bool", default: "false" },
    ApiRow { name: "loop_navigation", desc: "Wrap ArrowUp/ArrowDown across list ends", ty: "bool", default: "true" },
    ApiRow { name: "placement", desc: "Popup placement direction", ty: "Placement", default: "BottomStart" },
    ApiRow { name: "show_arrow", desc: "Display S-curve popper pointer arrow", ty: "bool", default: "true" },
    ApiRow { name: "loading", desc: "Show loading spinner in popup", ty: "bool", default: "false" },
    ApiRow { name: "hide_loading", desc: "Suppress loading icon while loading", ty: "bool", default: "false" },
    ApiRow { name: "header / footer", desc: "Custom slots above/below suggestion list", ty: "Slot", default: "None" },
    ApiRow { name: "loading_slot", desc: "Custom loading indicator slot", ty: "Slot", default: "CircularArc" },
    ApiRow { name: "item_renderer", desc: "Custom suggestion row template closure", ty: "Fn(&AutocompleteSuggestion, bool, &UiCtx) -> El", default: "None" },
];
