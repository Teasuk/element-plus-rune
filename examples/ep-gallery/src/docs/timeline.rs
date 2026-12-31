//! Interactive Element Plus `2.14.10` `Timeline` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/timeline/{basic,custom-node,custom-timestamp,center,mode,reverse}.vue`.

use element_plus_rune::data::timeline::{
    Timeline, TimelineItem, TimelineMode, TimelineNodeSize, TimelineNodeType, TimelinePlacement,
};
use element_plus_rune::form::{RadioButton, RadioGroup, Switch, SwitchValue};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_MODE: &str = "timeline-doc-mode";
const KEY_REVERSE: &str = "timeline-doc-reverse";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "可视化地呈现时间流信息，完整对齐 Element Plus 2.14.10 的自定义节点、空心 ConcentricRing、时间戳位置、居中对齐、4 种布局模式与倒序排列。"
    } else {
        "Visually display timeline information matching Element Plus 2.14.10 custom nodes, anti-aliased hollow ConcentricRing dots, timestamp placement, vertical centering, 4 layout modes, and reverse ordering."
    };

    col()
        .key("ep-doc-timeline")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "timeline-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            if is_zh {
                "Timeline 可拆分成多个按照时间戳正序或倒序排列的 activity。"
            } else {
                "Basic timeline displaying activities with bottom timestamps."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "timeline-demo-custom-node",
            if is_zh { "自定义节点样式 (custom-node)" } else { "Custom node" },
            if is_zh {
                "可根据实际场景自定义节点图标、颜色、尺寸（Normal/Large）以及空心样式（ConcentricRing）。"
            } else {
                "Customize node size, color, official icon, semantic type, and hollow ring style (`ConcentricRing`)."
            },
            build_custom_node(cx),
            cx,
        ))
        .child(demo_card(
            "timeline-demo-custom-timestamp",
            if is_zh { "自定义时间戳 (custom-timestamp)" } else { "Custom timestamp" },
            if is_zh {
                "当内容在垂直方向上过高时，可将时间戳置于内容之上（`placement: Top`）。"
            } else {
                "Place timestamps above tall card content using `TimelinePlacement::Top`."
            },
            build_custom_timestamp(cx),
            cx,
        ))
        .child(demo_card(
            "timeline-demo-center",
            if is_zh { "垂直居中 (center)" } else { "Center" },
            if is_zh {
                "设置 `center(true)` 可使节点与内容在垂直方向上居中对齐。"
            } else {
                "Vertically center selected timeline nodes against tall cards or compact rows."
            },
            build_center(cx),
            cx,
        ))
        .child(demo_card(
            "timeline-demo-mode",
            if is_zh { "排列模式 (mode)" } else { "Mode" },
            if is_zh {
                "通过单选按钮组在 `start`、`alternate`、`alternate-reverse`、`end` 四种模式间切换。"
            } else {
                "Switch interactively between `start`, `alternate`, `alternate-reverse`, and `end` axis layouts."
            },
            build_mode(cx),
            cx,
        ))
        .child(demo_card(
            "timeline-demo-reverse",
            if is_zh { "倒序排列 (reverse)" } else { "Reverse" },
            if is_zh {
                "通过 `Switch` 动态切换时间轴的显示顺序（默认倒序）。"
            } else {
                "Toggle timeline ordering dynamically via `Switch` (defaults to reversed, matching official docs)."
            },
            build_reverse(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Timeline 属性" } else { "Timeline Attributes" },
            TIMELINE_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "TimelineItem 属性" } else { "TimelineItem Attributes" },
            TIMELINE_ITEM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "custom-node" => build_custom_node(cx),
        "custom-timestamp" => build_custom_timestamp(cx),
        "center" => build_center(cx),
        "mode" => build_mode(cx),
        "reverse" => build_reverse(cx),
        _ => return None,
    })
}

fn demo_activity_card(title: &str, body: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let card = col()
        .w_full()
        .min_w(0.0)
        .padding(20.0)
        .gap(0.0)
        .radius(theme.border_radius_base)
        .fill(theme.bg_color_overlay)
        .border(1.0, theme.border_color_light)
        .child(
            text(title.to_owned())
                .w_full()
                .min_w(0.0)
                .pt(18.0)
                .pb(18.0)
                .font(rune::TextStyle::new(theme.font_size_base, 700.0).lh(21.0))
                .color(theme.text_color_primary)
                .wrap(),
        )
        .child(
            text(body.to_owned())
                .w_full()
                .min_w(0.0)
                .pb(14.0)
                .font(rune::TextStyle::new(theme.font_size_base, 400.0).lh(21.0))
                .color(theme.text_color_regular)
                .wrap(),
        );
    theme.apply_shadow(card, &theme.box_shadow_light).shadow_outside()
}

fn build_basic(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).min_w(0.0).child(
        Timeline::new()
            .key("tl-doc-basic")
            .item(TimelineItem::new("Event start").timestamp("2018-04-15"))
            .item(TimelineItem::new("Approved").timestamp("2018-04-13"))
            .item(TimelineItem::new("Success").timestamp("2018-04-11"))
            .build(cx),
    )
}

fn build_custom_node(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).min_w(0.0).child(
        Timeline::new()
            .key("tl-doc-custom-node")
            .item(
                TimelineItem::new("Custom icon")
                    .timestamp("2018-04-12 20:46")
                    .size(TimelineNodeSize::Large)
                    .node_type(TimelineNodeType::Primary)
                    .icon(&icons::MORE_FILLED),
            )
            .item(
                TimelineItem::new("Custom color")
                    .timestamp("2018-04-03 20:46")
                    .color(hex(0x0BBD87)),
            )
            .item(
                TimelineItem::new("Custom size")
                    .timestamp("2018-04-03 20:46")
                    .size(TimelineNodeSize::Large),
            )
            .item(
                TimelineItem::new("Custom hollow")
                    .timestamp("2018-04-03 20:46")
                    .node_type(TimelineNodeType::Primary)
                    .hollow(true),
            )
            .item(TimelineItem::new("Default node").timestamp("2018-04-03 20:46"))
            .build(cx),
    )
}

fn build_custom_timestamp(cx: &UiCtx) -> El {
    col().w_full().min_w(0.0).child(
        Timeline::new()
            .key("tl-doc-custom-ts")
            .item(
                TimelineItem::new(demo_activity_card(
                    "Update Github template",
                    "Tom committed 2018/4/12 20:46",
                    cx,
                ))
                .timestamp("2018/4/12")
                .placement(TimelinePlacement::Top),
            )
            .item(
                TimelineItem::new(demo_activity_card(
                    "Update Github template",
                    "Tom committed 2018/4/3 20:46",
                    cx,
                ))
                .timestamp("2018/4/3")
                .placement(TimelinePlacement::Top),
            )
            .item(
                TimelineItem::new(demo_activity_card(
                    "Update Github template",
                    "Tom committed 2018/4/2 20:46",
                    cx,
                ))
                .timestamp("2018/4/2")
                .placement(TimelinePlacement::Top),
            )
            .build(cx),
    )
}

fn build_center(cx: &UiCtx) -> El {
    col().w_full().max_w(600.0).min_w(0.0).child(
        Timeline::new()
            .key("tl-doc-center")
            .item(
                TimelineItem::new(demo_activity_card(
                    "Update Github template",
                    "Tom committed 2018/4/12 20:46",
                    cx,
                ))
                .center(true)
                .timestamp("2018/4/12")
                .placement(TimelinePlacement::Top),
            )
            .item(
                TimelineItem::new(demo_activity_card(
                    "Update Github template",
                    "Tom committed 2018/4/3 20:46",
                    cx,
                ))
                .timestamp("2018/4/3")
                .placement(TimelinePlacement::Top),
            )
            .item(
                TimelineItem::new("Event start")
                    .center(true)
                    .timestamp("2018/4/2")
                    .placement(TimelinePlacement::Top),
            )
            .item(
                TimelineItem::new("Event end")
                    .timestamp("2018/4/2")
                    .placement(TimelinePlacement::Top),
            )
            .build(cx),
    )
}

fn build_mode(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let current = store.get_or_insert_with(scope, KEY_MODE, || "start".to_owned());
    let mode = match current.as_str() {
        "alternate" => TimelineMode::Alternate,
        "alternate-reverse" => TimelineMode::AlternateReverse,
        "end" => TimelineMode::End,
        _ => TimelineMode::Start,
    };

    let store_cb = store.clone();
    let scope_cb = scope.to_owned();
    let modes = ["start", "alternate", "alternate-reverse", "end"];

    let mut group = RadioGroup::new()
        .key("tl-doc-mode-group")
        .model_value(current)
        .on_change_any(move |_, next, _| {
            store_cb.set(&scope_cb, KEY_MODE, next.to_owned());
        });
    for m in modes {
        group = group.button(RadioButton::new(m).key(format!("tl-doc-mode-{m}")).value(m));
    }

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(16.0)
        .child(row().w_full().flex_wrap().child(group.build(cx)))
        .child(
            Timeline::new()
                .key("tl-doc-mode")
                .mode(mode)
                .item(TimelineItem::new("Event start").timestamp("2018-04-15"))
                .item(TimelineItem::new("Approved").timestamp("2018-04-13"))
                .item(TimelineItem::new("Success").timestamp("2018-04-11"))
                .build(cx),
        )
}

fn build_reverse(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let reverse = store.get_or_insert_with(scope, KEY_REVERSE, || true);

    let store_cb = store.clone();
    let scope_cb = scope.to_owned();

    col()
        .w_full()
        .max_w(600.0)
        .min_w(0.0)
        .gap(12.0)
        .child(
            Switch::new()
                .key("tl-doc-reverse-switch")
                .checked(reverse)
                .active_text("reverse")
                .on_change_handler(move |next: SwitchValue, _tx: &mut rune::Tx| {
                    store_cb.set(&scope_cb, KEY_REVERSE, next.as_bool().unwrap_or(false));
                })
                .build(cx),
        )
        .child(
            Timeline::new()
                .key("tl-doc-reverse")
                .reverse(reverse)
                .item(TimelineItem::new("Event start").timestamp("2018-04-15"))
                .item(TimelineItem::new("Approved").timestamp("2018-04-13"))
                .item(TimelineItem::new("Success").timestamp("2018-04-11"))
                .build(cx),
        )
}

const TIMELINE_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "mode",
        desc: "Relative position of timeline axis and content",
        ty: "TimelineMode",
        default: "Start",
    },
    ApiRow {
        name: "reverse",
        desc: "Whether to reverse the display order of items",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "surface",
        desc: "Enclosing surface fill for hollow ConcentricRing inner disks",
        ty: "Color",
        default: "theme.bg_color",
    },
];

const TIMELINE_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "content",
        desc: "Item body text or custom Slot element",
        ty: "Slot",
        default: "\"\"",
    },
    ApiRow {
        name: "timestamp",
        desc: "Timestamp label displayed above or below content",
        ty: "String",
        default: "\"\"",
    },
    ApiRow {
        name: "hide_timestamp",
        desc: "Whether to hide the timestamp",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "center",
        desc: "Whether node and content are vertically centered",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "placement",
        desc: "Position of timestamp relative to content (Top / Bottom)",
        ty: "TimelinePlacement",
        default: "Bottom",
    },
    ApiRow {
        name: "node_type",
        desc: "Semantic node color type (Default / Primary / Success / Warning / Danger / Info)",
        ty: "TimelineNodeType",
        default: "Default",
    },
    ApiRow {
        name: "color",
        desc: "Custom node color overriding node_type",
        ty: "Option<Color>",
        default: "None",
    },
    ApiRow {
        name: "size",
        desc: "Node size preset (Normal 12px / Large 14px)",
        ty: "TimelineNodeSize",
        default: "Normal",
    },
    ApiRow {
        name: "icon",
        desc: "Custom icon rendered inside the node",
        ty: "Option<IconSource>",
        default: "None",
    },
    ApiRow {
        name: "hollow",
        desc: "Render node as an anti-aliased hollow ConcentricRing",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "dot",
        desc: "Custom dot slot replacing the default node",
        ty: "Option<Slot>",
        default: "None",
    },
    ApiRow {
        name: "surface",
        desc: "Per-item surface override for hollow ConcentricRing inner disk",
        ty: "Option<Color>",
        default: "None",
    },
];
