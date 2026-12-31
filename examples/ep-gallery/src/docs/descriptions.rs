//! Interactive Element Plus `2.14.10` `Descriptions` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/descriptions/{basic-usage,customized-style,rowspan,sizes,vertical-list}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::data::{
    Descriptions, DescriptionsAlign, DescriptionsDirection, DescriptionsItem,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, Icon, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SIZES_SIZE: &str = "ep-doc-descriptions-sizes-size";
const STORE_VERTICAL_SIZE: &str = "ep-doc-descriptions-vertical-size";
const STORE_OP_CLICKS: &str = "ep-doc-descriptions-op-clicks";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "列表形式展示多个字段，完整对齐 Element Plus 2.14.10 的水平/垂直方向、边框、列数、尺寸、title/extra 插槽、span/rowspan、宽度、对齐与自定义样式。"
    } else {
        "Display multiple fields in a list matching Element Plus 2.14.10 horizontal/vertical directions, borders, columns, sizes, title/extra slots, span/rowspan, width, alignment, and custom styling."
    };

    col()
        .key("ep-doc-descriptions")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "desc-demo-basic-usage",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            "Default 3-column horizontal description list with title, remark badge, and selectable values.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "desc-demo-sizes",
            if is_zh { "不同尺寸 (sizes)" } else { "Sizes" },
            "Switch interactively between `Large`, `Default`, and `Small` sizes across bordered (with icon labels) and borderless lists.",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "desc-demo-vertical-list",
            if is_zh { "垂直列表 (vertical-list)" } else { "Vertical List" },
            "4-column vertical lists with `span = 2` on Place and interactive size control.",
            build_vertical_list(cx),
            cx,
        ))
        .child(demo_card(
            "desc-demo-rowspan",
            if is_zh { "跨行列表 (rowspan)" } else { "Rowspan" },
            "Horizontal and vertical bordered lists featuring a `rowspan = 2`, `width = 140` Photo cell.",
            build_rowspan(cx),
            cx,
        ))
        .child(demo_card(
            "desc-demo-customized-style",
            if is_zh { "自定义样式 (customized-style)" } else { "Customized style" },
            "Override label/content alignment, width, and background colors (`label_bg`, `content_bg`).",
            build_customized_style(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Descriptions 属性" } else { "Descriptions Attributes" },
            DESCRIPTIONS_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "DescriptionsItem 属性" } else { "DescriptionsItem Attributes" },
            DESCRIPTIONS_ITEM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "sizes" => build_sizes(cx),
        "vertical-list" => build_vertical_list(cx),
        "rowspan" => build_rowspan(cx),
        "customized-style" => build_customized_style(cx),
        _ => return None,
    })
}

fn school_badge_slot() -> Slot {
    Slot::render(|cx| {
        let theme = cx.theme();
        pill_badge(
            "School",
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_8),
            cx,
        )
    })
}

fn photo_placeholder_slot() -> Slot {
    Slot::render(|cx| {
        let theme = cx.theme();
        col()
            .w(100.0)
            .h(100.0)
            .radius(theme.border_radius_base)
            .fill(theme.fill_color_light)
            .border(1.0, theme.border_color_lighter)
            .center()
            .gap(4.0)
            .child(
                ElIcon::new(&icons::PICTURE)
                    .size(28.0)
                    .color(theme.text_color_placeholder)
                    .build(cx),
            )
            .child(
                text("100 × 100")
                    .font(theme.font_extra_small())
                    .color(theme.text_color_secondary),
            )
    })
}

fn icon_label_slot(icon: &'static Icon, label: &'static str, gap: f32) -> Slot {
    Slot::render(move |cx| {
        let theme = cx.theme();
        row()
            .items_center()
            .gap(gap)
            .child(
                ElIcon::new(icon)
                    .size(14.0)
                    .color(theme.text_color_regular)
                    .build(cx),
            )
            .child(
                text(label)
                    .font(theme.font_strong())
                    .color(theme.text_color_regular),
            )
    })
}

fn size_from_idx(idx: u8) -> ComponentSize {
    match idx {
        0 => ComponentSize::Large,
        2 => ComponentSize::Small,
        _ => ComponentSize::Default,
    }
}

fn build_size_selector(store_key: &'static str, key_prefix: &str, active_idx: u8, cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let opts = [(0_u8, "Large"), (1_u8, "Default"), (2_u8, "Small")];

    row()
        .key(format!("{key_prefix}-size-bar"))
        .flex_wrap()
        .gap(8.0)
        .items_center()
        .children(opts.into_iter().map(|(idx, lbl)| {
            let store = store.clone();
            let scope = scope.clone();
            let is_active = idx == active_idx;
            Button::new(lbl)
                .key(format!("{key_prefix}-size-{lbl}"))
                .size(ComponentSize::Small)
                .primary()
                .plain(!is_active)
                .on_press_any(move |_| store.set(&scope, store_key, idx))
                .build(cx)
        }))
}

fn build_basic_usage(cx: &UiCtx) -> El {
    Descriptions::new()
        .key("desc-basic-usage")
        .title("User Info")
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou"))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx)
}

fn build_sizes(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let size_idx = store.get_or_insert_with(&scope, STORE_SIZES_SIZE, || 1_u8);
    let op_clicks = store.get_or_insert_with(&scope, STORE_OP_CLICKS, || 0_u32);
    let size = size_from_idx(size_idx);

    let icon_gap = match size {
        ComponentSize::Large => 8.0,
        ComponentSize::Default => 6.0,
        ComponentSize::Small => 4.0,
    };
    let block_gap = match size {
        ComponentSize::Large => 32.0,
        ComponentSize::Default => 28.0,
        ComponentSize::Small => 24.0,
    };

    let make_extra = |btn_key: &'static str| {
        let store = store.clone();
        let scope = scope.clone();
        Slot::render(move |inner_cx| {
            let store = store.clone();
            let scope = scope.clone();
            Button::new("Operation")
                .key(btn_key)
                .primary()
                .size(size)
                .on_press_any(move |_| {
                    store.update(&scope, STORE_OP_CLICKS, || 0_u32, |c| {
                        *c = c.saturating_add(1);
                    });
                })
                .build(inner_cx)
        })
    };

    let header_bar = row()
        .w_full()
        .flex_wrap()
        .justify_between()
        .items_center()
        .gap(8.0)
        .child(build_size_selector(STORE_SIZES_SIZE, "desc-sz", size_idx, cx))
        .child(
            pill_badge(
                &format!("Operations: {op_clicks}"),
                theme.fill_color_light,
                theme.text_color_regular,
                Some(theme.border_color_lighter),
                cx,
            ),
        );

    let bordered = Descriptions::new()
        .key("desc-sizes-bordered")
        .title("With border")
        .column(3)
        .size(size)
        .border(true)
        .extra(make_extra("desc-sizes-op-1"))
        .item(DescriptionsItem::new(
            icon_label_slot(&icons::USER, "Username", icon_gap),
            "kooriookami",
        ))
        .item(DescriptionsItem::new(
            icon_label_slot(&icons::catalog::IPHONE, "Telephone", icon_gap),
            "18100000000",
        ))
        .item(DescriptionsItem::new(
            icon_label_slot(&icons::catalog::LOCATION, "Place", icon_gap),
            "Suzhou",
        ))
        .item(DescriptionsItem::new(
            icon_label_slot(&icons::catalog::TICKETS, "Remarks", icon_gap),
            school_badge_slot(),
        ))
        .item(DescriptionsItem::new(
            icon_label_slot(&icons::catalog::OFFICE_BUILDING, "Address", icon_gap),
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    let borderless = Descriptions::new()
        .key("desc-sizes-plain")
        .title("Without border")
        .column(3)
        .size(size)
        .extra(make_extra("desc-sizes-op-2"))
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou"))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(block_gap)
        .child(header_bar)
        .child(bordered)
        .child(borderless)
}

fn build_vertical_list(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let size_idx = store.get_or_insert_with(&scope, STORE_VERTICAL_SIZE, || 1_u8);
    let size = size_from_idx(size_idx);
    let block_gap = match size {
        ComponentSize::Large => 32.0,
        ComponentSize::Default => 28.0,
        ComponentSize::Small => 24.0,
    };

    let bordered = Descriptions::new()
        .key("desc-vertical-bordered")
        .title("Vertical list with border")
        .direction(DescriptionsDirection::Vertical)
        .column(4)
        .size(size)
        .border(true)
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou").span(2))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    let borderless = Descriptions::new()
        .key("desc-vertical-plain")
        .title("Vertical list without border")
        .direction(DescriptionsDirection::Vertical)
        .column(4)
        .size(size)
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou").span(2))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(block_gap)
        .child(build_size_selector(STORE_VERTICAL_SIZE, "desc-vert", size_idx, cx))
        .child(bordered)
        .child(borderless)
}

fn build_rowspan(cx: &UiCtx) -> El {
    let horiz = Descriptions::new()
        .key("desc-rowspan-horiz")
        .title("Width horizontal list")
        .border(true)
        .column(3)
        .item(
            DescriptionsItem::new("Photo", photo_placeholder_slot())
                .rowspan(2)
                .width(140.0)
                .align(DescriptionsAlign::Center),
        )
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou"))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    let vert = Descriptions::new()
        .key("desc-rowspan-vert")
        .title("Width vertical list")
        .direction(DescriptionsDirection::Vertical)
        .border(true)
        .column(3)
        .item(
            DescriptionsItem::new("Photo", photo_placeholder_slot())
                .rowspan(2)
                .width(140.0)
                .align(DescriptionsAlign::Center),
        )
        .item(DescriptionsItem::new("Username", "kooriookami"))
        .item(DescriptionsItem::new("Telephone", "18100000000"))
        .item(DescriptionsItem::new("Place", "Suzhou"))
        .item(DescriptionsItem::new("Remarks", school_badge_slot()))
        .item(DescriptionsItem::new(
            "Address",
            "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
        ))
        .build(cx);

    col()
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(horiz)
        .child(vert)
}

fn build_customized_style(cx: &UiCtx) -> El {
    let theme = cx.theme();
    Descriptions::new()
        .key("desc-customized-style")
        .title("Customized style list")
        .column(3)
        .border(true)
        .item(
            DescriptionsItem::new("Username", "kooriookami")
                .label_align(DescriptionsAlign::Right)
                .align(DescriptionsAlign::Center)
                .label_bg(theme.success.light_9)
                .content_bg(theme.danger.light_9)
                .label_class_name("my-label")
                .class_name("my-content")
                .width(150.0),
        )
        .item(
            DescriptionsItem::new("Telephone", "18100000000")
                .label_align(DescriptionsAlign::Right)
                .align(DescriptionsAlign::Center),
        )
        .item(
            DescriptionsItem::new("Place", "Suzhou")
                .label_align(DescriptionsAlign::Right)
                .align(DescriptionsAlign::Center),
        )
        .item(
            DescriptionsItem::new("Remarks", school_badge_slot())
                .label_align(DescriptionsAlign::Right)
                .align(DescriptionsAlign::Center),
        )
        .item(
            DescriptionsItem::new(
                "Address",
                "No.1188, Wuzhong Avenue, Wuzhong District, Suzhou, Jiangsu Province",
            )
            .label_align(DescriptionsAlign::Right)
            .align(DescriptionsAlign::Center),
        )
        .build(cx)
}

const DESCRIPTIONS_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "border", desc: "With or without table border", ty: "bool", default: "false" },
    ApiRow { name: "column", desc: "Number of items in one row", ty: "usize", default: "3" },
    ApiRow { name: "direction", desc: "Direction of list layout", ty: "DescriptionsDirection", default: "Horizontal" },
    ApiRow { name: "size", desc: "Size of list spacing and title", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "title", desc: "Title text or slot (top left)", ty: "Slot", default: "None" },
    ApiRow { name: "extra", desc: "Extra text or slot (top right)", ty: "Slot", default: "None" },
    ApiRow { name: "label_width", desc: "Width of every label column (px)", ty: "f32", default: "None" },
    ApiRow { name: "selectable", desc: "Enable text selection on cells", ty: "bool", default: "true" },
];

const DESCRIPTIONS_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "label", desc: "Label text or custom slot", ty: "Slot", default: "None" },
    ApiRow { name: "content", desc: "Content text or custom slot", ty: "Slot", default: "None" },
    ApiRow { name: "span", desc: "Number of columns to span", ty: "usize", default: "1" },
    ApiRow { name: "rowspan", desc: "Number of rows to span", ty: "usize", default: "1" },
    ApiRow { name: "width", desc: "Column width (px)", ty: "f32", default: "None" },
    ApiRow { name: "min_width", desc: "Minimum column width (px)", ty: "f32", default: "None" },
    ApiRow { name: "label_width", desc: "Override label width (px)", ty: "f32", default: "None" },
    ApiRow { name: "align", desc: "Content alignment (and fallback label)", ty: "DescriptionsAlign", default: "Left" },
    ApiRow { name: "label_align", desc: "Label alignment override", ty: "DescriptionsAlign", default: "None" },
    ApiRow { name: "label_bg", desc: "Custom label cell background", ty: "Color", default: "None" },
    ApiRow { name: "content_bg", desc: "Custom content cell background", ty: "Color", default: "None" },
    ApiRow { name: "label_class_name", desc: "Label semantic class metadata", ty: "String", default: "None" },
    ApiRow { name: "class_name", desc: "Content semantic class metadata", ty: "String", default: "None" },
];
