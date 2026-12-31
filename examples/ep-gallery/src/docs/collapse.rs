//! Interactive Element Plus `2.14.10` `Collapse` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/collapse/{basic,accordion,custom-icon-position,custom-icon,customization,prevent-collapsing}.vue`.
//! Interactive demo controls store state inside `cx.store()` so every panel and toggle works live.

use element_plus_rune::data::collapse::{Collapse, CollapseIconPosition, CollapseItem};
use element_plus_rune::form::Switch;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const COLLAPSE_DOC_SCOPE: &str = "ep-doc-collapse";
const KEY_ICON_POS_RIGHT: &str = "icon-pos-right";
const KEY_PREVENT_ALLOW: &str = "prevent-allow";
const KEY_PREVENT_STATUS: &str = "prevent-status";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过折叠面板收纳内容区域，完整对齐 Element Plus 2.14.10 的多面板、手风琴、图标位置、自定义图标/标题与折叠前拦截。"
    } else {
        "Use Collapse to store contents, matching Element Plus 2.14.10 multi-panel, accordion mode, expand icon position, custom title/icon slots, and `before_collapse` guards."
    };

    col()
        .key("ep-doc-collapse")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "collapse-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "可同时展开多个面板，面板之间不影响。"
            } else {
                "You can expand multiple panels at the same time."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "collapse-demo-accordion",
            if is_zh { "手风琴效果 (accordion)" } else { "Accordion" },
            if is_zh {
                "每次只能展开一个面板。"
            } else {
                "In accordion mode, only one panel can be expanded at once."
            },
            build_accordion(cx),
            cx,
        ))
        .child(demo_card(
            "collapse-demo-custom-icon-position",
            if is_zh {
                "自定义图标位置 (custom-icon-position)"
            } else {
                "Custom icon position"
            },
            if is_zh {
                "通过 `expand_icon_position` 在左侧与右侧之间切换展开箭头位置。"
            } else {
                "Toggle `expand_icon_position` between `Left` and `Right`."
            },
            build_custom_icon_position(cx),
            cx,
        ))
        .child(demo_card(
            "collapse-demo-custom-icon",
            if is_zh { "自定义图标 (custom-icon)" } else { "Custom icon" },
            if is_zh {
                "支持传入自定义 `IconSource` 或使用 `icon_slot` 根据展开状态渲染内容。"
            } else {
                "Override individual panel indicators with an `IconSource` (`CaretRight`) or a dynamic `icon_slot` receiving `is_active`."
            },
            build_custom_icon(cx),
            cx,
        ))
        .child(demo_card(
            "collapse-demo-customization",
            if is_zh { "自定义面板标题 (customization)" } else { "Custom title" },
            if is_zh {
                "通过 `title_slot` 自定义面板标题内容与激活态高亮。"
            } else {
                "Use `title_slot` to render icons and active-state styling inside the panel header."
            },
            build_customization(cx),
            cx,
        ))
        .child(demo_card(
            "collapse-demo-prevent-collapsing",
            if is_zh { "阻止折叠 (prevent-collapsing)" } else { "Prevent collapsing" },
            if is_zh {
                "通过 `before_collapse` 守卫在返回 `false` 时阻止面板展开或收起。"
            } else {
                "Return `false` from `before_collapse` to veto expanding or collapsing panels."
            },
            build_prevent_collapsing(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Collapse 属性" } else { "Collapse Attributes" },
            COLLAPSE_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "CollapseItem 属性" } else { "CollapseItem Attributes" },
            COLLAPSE_ITEM_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "CollapseTransition 属性"
            } else {
                "CollapseTransition Attributes"
            },
            COLLAPSE_TRANSITION_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "accordion" => build_accordion(cx),
        "custom-icon-position" => build_custom_icon_position(cx),
        "custom-icon" => build_custom_icon(cx),
        "customization" => build_customization(cx),
        "prevent-collapsing" => build_prevent_collapsing(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    Collapse::new()
        .key("collapse-basic")
        .default_active(["1"])
        .items(standard_four_items(cx))
        .build(cx)
}

fn build_accordion(cx: &UiCtx) -> El {
    Collapse::new()
        .key("collapse-accordion")
        .accordion(true)
        .default_active_name("1")
        .items(standard_four_items(cx))
        .build(cx)
}

fn build_custom_icon_position(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let is_right = store.get_or_insert_with(COLLAPSE_DOC_SCOPE, KEY_ICON_POS_RIGHT, || false);
    let position = if is_right {
        CollapseIconPosition::Right
    } else {
        CollapseIconPosition::Left
    };
    let s_toggle = store;

    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    text("expand icon position:")
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .child(
                    Switch::new()
                        .key("collapse-pos-switch")
                        .aria_label("Expand icon position")
                        .checked(is_right)
                        .inactive_text("left")
                        .active_text("right")
                        .inactive_color(theme.primary.light_3)
                        .on_change_handler(move |val, _| {
                            s_toggle.set(
                                COLLAPSE_DOC_SCOPE,
                                KEY_ICON_POS_RIGHT,
                                val.as_bool().unwrap_or(false),
                            );
                        })
                        .build(cx),
                ),
        )
        .child(
            Collapse::new()
                .key("collapse-icon-position")
                .expand_icon_position(position)
                .items(standard_three_items(cx))
                .build(cx),
        )
}

fn build_custom_icon(cx: &UiCtx) -> El {
    Collapse::new()
        .key("collapse-custom-icon")
        .default_active(["1"])
        .item(
            CollapseItem::new("Consistency")
                .name("1")
                .icon(&icons::CARET_RIGHT)
                .children(consistency_body(cx)),
        )
        .item(
            CollapseItem::new("Feedback")
                .name("2")
                .icon_slot(|is_active, c| {
                    text(if is_active { "Expanded" } else { "Collapsed" })
                        .font(c.theme().font_sm())
                        .color(c.theme().primary.base)
                        .mr(8.0)
                })
                .children(feedback_body(cx)),
        )
        .item(
            CollapseItem::new("Efficiency")
                .name("3")
                .children(efficiency_body(cx)),
        )
        .item(
            CollapseItem::new("Controllability")
                .name("4")
                .children(controllability_body(cx)),
        )
        .build(cx)
}

fn build_customization(cx: &UiCtx) -> El {
    Collapse::new()
        .key("collapse-customization")
        .accordion(true)
        .item(
            CollapseItem::empty()
                .name("1")
                .title_slot(|is_active, c| {
                    let fg = if is_active {
                        c.theme().primary.base
                    } else {
                        c.theme().text_color_primary
                    };
                    row()
                        .gap(4.0)
                        .center_y()
                        .child(
                            text("Consistency")
                                .font(rune::TextStyle::new(13.0, 500.0).lh(20.0))
                                .color(fg),
                        )
                        .child(
                            ElIcon::new(&icons::INFO_FILLED)
                                .size(14.0)
                                .color(fg)
                                .build(c),
                        )
                })
                .children(consistency_body(cx)),
        )
        .item(
            CollapseItem::new("Feedback")
                .name("2")
                .children(feedback_body(cx)),
        )
        .item(
            CollapseItem::new("Efficiency")
                .name("3")
                .children(efficiency_body(cx)),
        )
        .item(
            CollapseItem::new("Controllability")
                .name("4")
                .children(controllability_body(cx)),
        )
        .build(cx)
}

fn build_prevent_collapsing(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let allow = store.get_or_insert_with(COLLAPSE_DOC_SCOPE, KEY_PREVENT_ALLOW, || true);
    let status = store.get_or_insert_with(COLLAPSE_DOC_SCOPE, KEY_PREVENT_STATUS, || {
        String::from("Ready")
    });
    let s_switch = store.clone();
    let s_guard = store;

    let (badge_bg, badge_fg, badge_border) = if allow {
        (theme.success.light_9, theme.success.base, theme.success.light_5)
    } else {
        (theme.danger.light_9, theme.danger.base, theme.danger.light_5)
    };

    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    text("before collapse return:")
                        .font(theme.font_base())
                        .color(theme.text_color_regular),
                )
                .child(
                    Switch::new()
                        .key("collapse-prevent-switch")
                        .aria_label("Allow collapse toggle")
                        .checked(allow)
                        .inactive_text("false")
                        .active_text("true")
                        .on_change_handler(move |val, _| {
                            s_switch.set(
                                COLLAPSE_DOC_SCOPE,
                                KEY_PREVENT_ALLOW,
                                val.as_bool().unwrap_or(false),
                            );
                        })
                        .build(cx),
                )
                .child(pill_badge(
                    &status,
                    badge_bg,
                    badge_fg,
                    Some(badge_border),
                    cx,
                )),
        )
        .child(
            Collapse::new()
                .key("collapse-prevent")
                .default_active(["1"])
                .items(standard_four_items(cx))
                .before_collapse_any(move |name, _| {
                    if allow {
                        s_guard.set(
                            COLLAPSE_DOC_SCOPE,
                            KEY_PREVENT_STATUS,
                            format!("Allowed toggle: panel {name}"),
                        );
                        true
                    } else {
                        s_guard.set(
                            COLLAPSE_DOC_SCOPE,
                            KEY_PREVENT_STATUS,
                            format!("Blocked toggle: panel {name}"),
                        );
                        false
                    }
                })
                .build(cx),
        )
}

fn body_line(content: &'static str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    text(content)
        .font(rune::TextStyle::new(13.0, 400.0).lh(23.0))
        .color(theme.text_color_primary)
        .w_full()
        .min_w(0.0)
        .wrap()
        .selectable(true)
        .selection_color(theme.primary.base.alpha(0.22))
}

fn consistency_body(cx: &UiCtx) -> Vec<El> {
    vec![
        body_line(
            "Consistent with real life: in line with the process and logic of real life, and comply with languages and habits that the users are used to;",
            cx,
        ),
        body_line(
            "Consistent within interface: all elements should be consistent, such as: design style, icons and texts, position of elements, etc.",
            cx,
        ),
    ]
}

fn feedback_body(cx: &UiCtx) -> Vec<El> {
    vec![
        body_line(
            "Operation feedback: enable the users to clearly perceive their operations by style updates and interactive effects;",
            cx,
        ),
        body_line(
            "Visual feedback: reflect current state by updating or rearranging elements of the page.",
            cx,
        ),
    ]
}

fn efficiency_body(cx: &UiCtx) -> Vec<El> {
    vec![
        body_line(
            "Simplify the process: keep operating process simple and intuitive;",
            cx,
        ),
        body_line(
            "Definite and clear: enunciate your intentions clearly so that the users can quickly understand and make decisions;",
            cx,
        ),
        body_line(
            "Easy to identify: the interface should be straightforward, which helps the users to identify and frees them from memorizing and recalling.",
            cx,
        ),
    ]
}

fn controllability_body(cx: &UiCtx) -> Vec<El> {
    vec![
        body_line(
            "Decision making: giving advice about operations is acceptable, but do not make decisions for the users;",
            cx,
        ),
        body_line(
            "Controlled consequences: users should be granted the freedom to operate, including canceling, aborting or terminating current operation.",
            cx,
        ),
    ]
}

fn standard_three_items(cx: &UiCtx) -> Vec<CollapseItem> {
    vec![
        CollapseItem::new("Consistency")
            .name("1")
            .children(consistency_body(cx)),
        CollapseItem::new("Feedback")
            .name("2")
            .children(feedback_body(cx)),
        CollapseItem::new("Efficiency")
            .name("3")
            .children(efficiency_body(cx)),
    ]
}

fn standard_four_items(cx: &UiCtx) -> Vec<CollapseItem> {
    let mut items = standard_three_items(cx);
    items.push(
        CollapseItem::new("Controllability")
            .name("4")
            .children(controllability_body(cx)),
    );
    items
}

const COLLAPSE_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "accordion",
        desc: "Whether to activate single-panel accordion mode",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "active / active_name",
        desc: "Controlled active panel name(s); overrides internal WidgetStore state",
        ty: "IntoIterator<String>",
        default: "None",
    },
    ApiRow {
        name: "default_active / default_active_name",
        desc: "Initial active panel name(s) in uncontrolled mode",
        ty: "IntoIterator<String>",
        default: "[]",
    },
    ApiRow {
        name: "expand_icon_position",
        desc: "Position of the expand indicator icon relative to the title",
        ty: "CollapseIconPosition",
        default: "Right",
    },
    ApiRow {
        name: "before_collapse",
        desc: "Synchronous guard invoked before toggling; return false to prevent change",
        ty: "Fn(&mut S, &str) -> bool",
        default: "None",
    },
    ApiRow {
        name: "on_change",
        desc: "Fired when the active panel list changes",
        ty: "Fn(&mut S, &[String])",
        default: "None",
    },
];

const COLLAPSE_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "name",
        desc: "Unique identifier of the panel (defaults to 0-based index string)",
        ty: "Option<String>",
        default: "index",
    },
    ApiRow {
        name: "title",
        desc: "Header title content slot",
        ty: "Option<Slot>",
        default: "None",
    },
    ApiRow {
        name: "title_slot",
        desc: "Dynamic title builder receiving `(is_active, &UiCtx)`",
        ty: "Fn(bool, &UiCtx) -> El",
        default: "None",
    },
    ApiRow {
        name: "icon",
        desc: "Custom indicator icon source (rotates 90 deg when active)",
        ty: "Option<IconSource>",
        default: "ArrowRight",
    },
    ApiRow {
        name: "icon_slot",
        desc: "Dynamic indicator builder receiving `(is_active, &UiCtx)` without auto-rotation",
        ty: "Fn(bool, &UiCtx) -> El",
        default: "None",
    },
    ApiRow {
        name: "disabled",
        desc: "Disable toggling interaction on this panel",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "content / child / children",
        desc: "Body content rendered inside the collapsible panel",
        ty: "Slot / El",
        default: "empty",
    },
];

const COLLAPSE_TRANSITION_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "open",
        desc: "Whether the wrapped content is expanded or collapsed",
        ty: "bool",
        default: "required",
    },
    ApiRow {
        name: "child",
        desc: "Content wrapped inside fixed-topology `MotionPrimitives::animated_disclosure_box`",
        ty: "El",
        default: "empty col",
    },
    ApiRow {
        name: "key",
        desc: "Optional stable element key for the disclosure container",
        ty: "Option<String>",
        default: "None",
    },
];
