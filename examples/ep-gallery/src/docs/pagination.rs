//! Interactive Element Plus `2.14.10` `Pagination` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/pagination/{basic-usage,number-of-pagers,background-color,small-pagination,auto-hide-pagination,more-elements}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::data::pagination::{Pagination, PaginationLayout};
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DOC_SCOPE: &str = "ep-doc-pagination";
const DOC_KEY: &str = "state";

#[derive(Clone, Debug, PartialEq, Eq)]
struct PaginationDocState {
    auto_hide: bool,
    more_size: ComponentSize,
    more_background: bool,
    more_disabled: bool,
    current_page_1: usize,
    current_page_2: usize,
    current_page_3: usize,
    current_page_4: usize,
    page_size_2: usize,
    page_size_3: usize,
    page_size_4: usize,
    last_event: String,
}

impl Default for PaginationDocState {
    fn default() -> Self {
        Self {
            auto_hide: false,
            more_size: ComponentSize::Default,
            more_background: false,
            more_disabled: false,
            current_page_1: 5,
            current_page_2: 5,
            current_page_3: 5,
            current_page_4: 4,
            page_size_2: 100,
            page_size_3: 100,
            page_size_4: 100,
            last_event: String::from("None"),
        }
    }
}

fn read_doc_state(cx: &UiCtx) -> PaginationDocState {
    cx.store()
        .get_or_insert_with(DOC_SCOPE, DOC_KEY, PaginationDocState::default)
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let doc_st = read_doc_state(cx);
    let subtitle = if is_zh {
        "当数据量过多时，使用分页分解数据；完整对齐 Element Plus 2.14.10 的页码折叠、背景色按钮、尺寸、自动隐藏、页大小选择器与跳转输入框。"
    } else {
        "If you have too much data to display in one page, use pagination with Element Plus 2.14.10 ellipsis folding, background buttons, sizes, auto-hide, page-size selector, and jumper input."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "最近事件" } else { "Last event" },
                doc_st.last_event
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    col()
        .key("ep-doc-pagination")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "pg-demo-basic-usage",
            if is_zh {
                "基础用法 (basic-usage)"
            } else {
                "Basic usage"
            },
            "Pagination with few pages and more than 7 pages (automatic ellipsis folding).",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "pg-demo-number-of-pagers",
            if is_zh {
                "设置最大页码按钮数 (number-of-pagers)"
            } else {
                "Number of pagers"
            },
            "Set `pager_count(11)` with `page_size(20)` and `total(1000)` to display up to 11 pagers before collapsing.",
            build_number_of_pagers(cx),
            cx,
        ))
        .child(demo_card(
            "pg-demo-background-color",
            if is_zh {
                "带有背景色的分页 (background-color)"
            } else {
                "Buttons with background color"
            },
            "Enable `background(true)` to render solid-filled pagination buttons.",
            build_background_color(cx),
            cx,
        ))
        .child(demo_card(
            "pg-demo-small-pagination",
            if is_zh {
                "小型分页 (small-pagination)"
            } else {
                "Small Pagination"
            },
            "Compact `ComponentSize::Small` (24px) pagination in both plain and background styles.",
            build_small_pagination(cx),
            cx,
        ))
        .child(demo_card(
            "pg-demo-auto-hide-pagination",
            if is_zh {
                "只有一页时隐藏分页 (auto-hide-pagination)"
            } else {
                "Hide pagination when there is only one page"
            },
            "Toggle `hide_on_single_page` on a 5-item dataset (1 page at default page size 10).",
            build_auto_hide_pagination(&doc_st, cx),
            cx,
        ))
        .child(demo_card(
            "pg-demo-more-elements",
            if is_zh {
                "附加功能 (more-elements)"
            } else {
                "More elements"
            },
            "Combine `total`, `sizes`, `prev`, `pager`, `next`, and `jumper` with live `size`, `background`, and `disabled` controls.",
            build_more_elements(&doc_st, s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Pagination 属性"
            } else {
                "Pagination Attributes"
            },
            PAGINATION_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let doc_st = read_doc_state(cx);
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "number-of-pagers" => build_number_of_pagers(cx),
        "background-color" => build_background_color(cx),
        "small-pagination" => build_small_pagination(cx),
        "auto-hide-pagination" => build_auto_hide_pagination(&doc_st, cx),
        "more-elements" => build_more_elements(&doc_st, s, cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(
                    text(if is_zh {
                        "页数较少时的效果"
                    } else {
                        "When you have few pages"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-basic-few")
                        .total(50)
                        .layout([
                            PaginationLayout::Prev,
                            PaginationLayout::Pager,
                            PaginationLayout::Next,
                        ])
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(10.0)
                .child(
                    text(if is_zh {
                        "大于 7 页时的效果"
                    } else {
                        "When you have more than 7 pages"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-basic-many")
                        .total(1000)
                        .layout([
                            PaginationLayout::Prev,
                            PaginationLayout::Pager,
                            PaginationLayout::Next,
                        ])
                        .build(cx),
                ),
        )
}

fn build_number_of_pagers(cx: &UiCtx) -> El {
    Pagination::new()
        .key("pg-pager-count-11")
        .page_size(20)
        .pager_count(11)
        .total(1000)
        .layout([
            PaginationLayout::Prev,
            PaginationLayout::Pager,
            PaginationLayout::Next,
        ])
        .build(cx)
}

fn build_background_color(cx: &UiCtx) -> El {
    Pagination::new()
        .key("pg-bg-1000")
        .background(true)
        .total(1000)
        .layout([
            PaginationLayout::Prev,
            PaginationLayout::Pager,
            PaginationLayout::Next,
        ])
        .build(cx)
}

fn build_small_pagination(cx: &UiCtx) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(
            Pagination::new()
                .key("pg-small-plain")
                .size(ComponentSize::Small)
                .total(50)
                .layout([
                    PaginationLayout::Prev,
                    PaginationLayout::Pager,
                    PaginationLayout::Next,
                ])
                .build(cx),
        )
        .child(
            Pagination::new()
                .key("pg-small-bg")
                .size(ComponentSize::Small)
                .background(true)
                .total(50)
                .layout([
                    PaginationLayout::Prev,
                    PaginationLayout::Pager,
                    PaginationLayout::Next,
                ])
                .build(cx),
        )
}

fn build_auto_hide_pagination(doc_st: &PaginationDocState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let store = cx.store().clone();
    let hide = doc_st.auto_hide;
    col()
        .w_full()
        .min_w(0.0)
        .gap(14.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(if hide {
                        if is_zh {
                            "hide_on_single_page: 开启"
                        } else {
                            "hide_on_single_page: ON"
                        }
                    } else if is_zh {
                        "hide_on_single_page: 关闭"
                    } else {
                        "hide_on_single_page: OFF"
                    })
                    .key("pg-auto-hide-toggle")
                    .button_type(if hide {
                        ButtonType::Primary
                    } else {
                        ButtonType::Default
                    })
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::any(move |_| {
                        store.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                            st.auto_hide = !st.auto_hide;
                            st.last_event = format!("hide_on_single_page={}", st.auto_hide);
                        });
                    }))
                    .build(cx),
                )
                .child(
                    text(if hide {
                        if is_zh {
                            "当前仅 1 页，分页器已自动隐藏"
                        } else {
                            "Only 1 page — pagination is hidden"
                        }
                    } else if is_zh {
                        "共 5 条数据（1 页）"
                    } else {
                        "5 items total (1 page)"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                ),
        )
        .child(el().w_full().h(1.0).fill(theme.border_color_lighter))
        .child(
            Pagination::new()
                .key("pg-auto-hide-target")
                .hide_on_single_page(hide)
                .total(5)
                .layout([
                    PaginationLayout::Prev,
                    PaginationLayout::Pager,
                    PaginationLayout::Next,
                ])
                .build(cx),
        )
}

fn build_more_elements(doc_st: &PaginationDocState, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let store = cx.store().clone();

    let size_btn = |sz: ComponentSize, lbl: &'static str| {
        let store_c = store.clone();
        let active = doc_st.more_size == sz;
        Button::new(lbl)
            .key(format!("pg-more-sz-{lbl}"))
            .size(ComponentSize::Small)
            .button_type(if active {
                ButtonType::Primary
            } else {
                ButtonType::Default
            })
            .plain(!active)
            .on_press_handler(TxHandler::any(move |_| {
                store_c.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                    st.more_size = sz;
                    st.last_event = format!("size={lbl}");
                });
            }))
            .build(cx)
    };

    let bg_store = store.clone();
    let dis_store = store.clone();
    let controls = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            row()
                .flex_wrap()
                .gap(6.0)
                .center_y()
                .child(size_btn(ComponentSize::Default, "default"))
                .child(size_btn(ComponentSize::Large, "large"))
                .child(size_btn(ComponentSize::Small, "small")),
        )
        .child(
            Button::new(if doc_st.more_background {
                "background: ON"
            } else {
                "background: OFF"
            })
            .key("pg-more-bg-toggle")
            .size(ComponentSize::Small)
            .button_type(if doc_st.more_background {
                ButtonType::Primary
            } else {
                ButtonType::Default
            })
            .plain(!doc_st.more_background)
            .on_press_handler(TxHandler::any(move |_| {
                bg_store.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                    st.more_background = !st.more_background;
                    st.last_event = format!("background={}", st.more_background);
                });
            }))
            .build(cx),
        )
        .child(
            Button::new(if doc_st.more_disabled {
                "disabled: ON"
            } else {
                "disabled: OFF"
            })
            .key("pg-more-dis-toggle")
            .size(ComponentSize::Small)
            .button_type(if doc_st.more_disabled {
                ButtonType::Warning
            } else {
                ButtonType::Default
            })
            .plain(!doc_st.more_disabled)
            .on_press_handler(TxHandler::any(move |_| {
                dis_store.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                    st.more_disabled = !st.more_disabled;
                    st.last_event = format!("disabled={}", st.more_disabled);
                });
            }))
            .build(cx),
        );

    let (st1, st2_p, st2_s, st3_p, st3_s, st4_p, st4_s) = (
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
        store.clone(),
    );

    col()
        .w_full()
        .min_w(0.0)
        .gap(16.0)
        .child(controls)
        .child(el().w_full().h(1.0).fill(theme.border_color_lighter))
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh { "显示总数" } else { "Total item count" })
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-more-total")
                        .current_page(doc_st.current_page_1)
                        .page_size(100)
                        .size(doc_st.more_size)
                        .background(doc_st.more_background)
                        .disabled(doc_st.more_disabled)
                        .total(1000)
                        .layout_str("total, prev, pager, next")
                        .on_current_change_any(move |page, _| {
                            st1.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.current_page_1 = page;
                                st.last_event = format!("total -> page {page}");
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh {
                        "调整每页显示条数"
                    } else {
                        "Change page size"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-more-sizes")
                        .current_page(doc_st.current_page_2)
                        .page_size(doc_st.page_size_2)
                        .page_sizes([100, 200, 300, 400])
                        .size(doc_st.more_size)
                        .background(doc_st.more_background)
                        .disabled(doc_st.more_disabled)
                        .total(1000)
                        .layout_str("sizes, prev, pager, next")
                        .on_current_change_any(move |page, _| {
                            st2_p.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.current_page_2 = page;
                                st.last_event = format!("sizes -> page {page}");
                            });
                        })
                        .on_size_change_any(move |sz, _| {
                            st2_s.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.page_size_2 = sz;
                                st.last_event = format!("sizes -> {sz}/page");
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh { "直接前往" } else { "Jump to" })
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-more-jumper")
                        .current_page(doc_st.current_page_3)
                        .page_size(doc_st.page_size_3)
                        .size(doc_st.more_size)
                        .background(doc_st.more_background)
                        .disabled(doc_st.more_disabled)
                        .total(1000)
                        .layout_str("prev, pager, next, jumper")
                        .on_current_change_any(move |page, _| {
                            st3_p.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.current_page_3 = page;
                                st.last_event = format!("jumper -> page {page}");
                            });
                        })
                        .on_size_change_any(move |sz, _| {
                            st3_s.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.page_size_3 = sz;
                                st.last_event = format!("jumper -> {sz}/page");
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .gap(8.0)
                .child(
                    text(if is_zh { "完整功能" } else { "All combined" })
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Pagination::new()
                        .key("pg-more-all")
                        .current_page(doc_st.current_page_4)
                        .page_size(doc_st.page_size_4)
                        .page_sizes([100, 200, 300, 400])
                        .size(doc_st.more_size)
                        .background(doc_st.more_background)
                        .disabled(doc_st.more_disabled)
                        .total(400)
                        .layout_str("total, sizes, prev, pager, next, jumper")
                        .on_current_change_any(move |page, _| {
                            st4_p.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.current_page_4 = page;
                                st.last_event = format!("all -> page {page}");
                            });
                        })
                        .on_size_change_any(move |sz, _| {
                            st4_s.update(DOC_SCOPE, DOC_KEY, PaginationDocState::default, |st| {
                                st.page_size_4 = sz;
                                st.last_event = format!("all -> {sz}/page");
                            });
                        })
                        .build(cx),
                ),
        )
}

const PAGINATION_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "size", desc: "Pagination control size", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "background", desc: "Whether buttons have solid background fills", ty: "bool", default: "false" },
    ApiRow { name: "page_size", desc: "Controlled item count per page", ty: "Option<usize>", default: "None" },
    ApiRow { name: "default_page_size", desc: "Initial uncontrolled page size", ty: "usize", default: "10" },
    ApiRow { name: "total", desc: "Total item count", ty: "Option<usize>", default: "None" },
    ApiRow { name: "page_count", desc: "Explicit total page count", ty: "Option<usize>", default: "None" },
    ApiRow { name: "pager_count", desc: "Max visible pagers (odd, 5..=21)", ty: "usize", default: "7" },
    ApiRow { name: "current_page", desc: "Controlled current page number", ty: "Option<usize>", default: "None" },
    ApiRow { name: "default_current_page", desc: "Initial uncontrolled current page", ty: "usize", default: "1" },
    ApiRow { name: "layout", desc: "Ordered layout items (supports `->`)", ty: "Vec<PaginationLayout>", default: "prev,pager,next,jumper,->,total" },
    ApiRow { name: "page_sizes", desc: "Choices in the page-size popper", ty: "Vec<usize>", default: "[10,20,30,40,50,100]" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FormScope)", ty: "bool", default: "false" },
    ApiRow { name: "hide_on_single_page", desc: "Hide when total pages <= 1", ty: "bool", default: "false" },
    ApiRow { name: "prev_text / next_text", desc: "Custom prev/next button text", ty: "Option<String>", default: "None" },
    ApiRow { name: "prev_icon / next_icon", desc: "Custom prev/next button icon", ty: "IconSource", default: "ArrowLeft / ArrowRight" },
];
